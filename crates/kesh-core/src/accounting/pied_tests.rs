//! Tests du pied (Story 85-3, AC-1 à AC-5, AC-14).

use super::*;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::str::FromStr;

// ---------------------------------------------------------------------------
// L'oracle figé : l'ancien calcul, recopié tel qu'à la livraison de 85-2
// (`kesh-core/src/accounting/vat.rs`, `invoice_total_ttc` l. 106,
// `invoice_rounding` l. 125, `vat_breakdown_by_rate` l. 166). ⛔ Ne pas le
// remplacer par un appel au code de production : un test qui comparerait `pied`
// à `pied` serait vert par construction (AC-2).
// ---------------------------------------------------------------------------

mod ancien {
    use crate::types::Money;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;
    use std::collections::BTreeMap;

    fn line_vat_amount(base_ht: Decimal, rate_percent: Decimal) -> Decimal {
        Money::new(base_ht * rate_percent / dec!(100))
            .round_to_centimes()
            .amount()
    }

    pub fn invoice_total_ttc(lines: &[(Decimal, Decimal)]) -> Decimal {
        lines.iter().fold(Decimal::ZERO, |acc, (t, r)| {
            acc + *t + line_vat_amount(*t, *r)
        })
    }

    pub fn invoice_rounding(ttc_brut: Decimal, actif: bool) -> Decimal {
        if !actif {
            return Decimal::ZERO;
        }
        Money::new(ttc_brut).round_to_5_centimes().amount() - ttc_brut
    }

    /// (taux, base, tva), taux > 0, décroissants.
    pub fn vat_breakdown_by_rate(lines: &[(Decimal, Decimal)]) -> Vec<(Decimal, Decimal, Decimal)> {
        let mut by_rate: BTreeMap<Decimal, (Decimal, Decimal)> = BTreeMap::new();
        for (t, r) in lines {
            if *r <= Decimal::ZERO {
                continue;
            }
            let e = by_rate.entry(*r).or_insert((Decimal::ZERO, Decimal::ZERO));
            e.0 += *t;
            e.1 += line_vat_amount(*t, *r);
        }
        by_rate
            .into_iter()
            .rev()
            .map(|(r, (b, v))| (r.round_dp(2), b, v))
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Générateur déterministe (C-3-6) : congruentiel linéaire, graine fixe, partagé
// avec les tests de parité SQL de `kesh-db` (`pied_generateur`).
// ---------------------------------------------------------------------------

use crate::accounting::pied_generateur::{GRAINE, Lcg, piece};

fn paires(l: &[LignePied]) -> Vec<(Decimal, Decimal)> {
    l.iter().map(|x| (x.montant, x.taux)).collect()
}

/// AC-2 — `PerLine` donne au centime le total, l'arrondi et la ventilation de
/// l'ancien calcul (oracle figé), sur 2 000 pièces pseudo-aléatoires.
#[test]
fn per_line_identique_a_l_ancien_calcul() {
    let mut g = Lcg(GRAINE);
    let mut hors_centime = 0usize;
    let mut lignes_total = 0usize;
    for i in 0..2_000 {
        let lignes = piece(&mut g);
        lignes_total += lignes.len();
        hors_centime += lignes
            .iter()
            .filter(|l| l.montant.round_dp(2) != l.montant)
            .count();
        let p = paires(&lignes);
        for actif in [true, false] {
            let pied = pied(
                &lignes,
                VatRounding::PerLine,
                ArrondiPied::Calcule { actif },
            )
            .unwrap_or_else(|e| panic!("graine {GRAINE:#x}, pièce {i} : {e}"));
            let brut = ancien::invoice_total_ttc(&p);
            assert_eq!(pied.brut, brut, "graine {GRAINE:#x}, pièce {i} : brut");
            assert_eq!(
                pied.arrondi,
                ancien::invoice_rounding(brut, actif),
                "graine {GRAINE:#x}, pièce {i} : arrondi"
            );
            assert_eq!(pied.total, brut + pied.arrondi);
            let ventilation: Vec<(Decimal, Decimal, Decimal)> = pied
                .taux_positifs()
                .map(|t| (t.taux, t.net, t.tva))
                .collect();
            // Seul écart voulu (AC-3, C-3-16) : un taux dont toutes les lignes
            // sont de montant nul n'a pas d'entrée au pied ; l'ancien récapitulatif
            // en montrait une à 0,00.
            let ancienne: Vec<(Decimal, Decimal, Decimal)> = ancien::vat_breakdown_by_rate(&p)
                .into_iter()
                .filter(|(_, base, _)| !base.is_zero())
                .collect();
            assert_eq!(
                ventilation, ancienne,
                "graine {GRAINE:#x}, pièce {i} : ventilation"
            );
            // Forme : net et brut sommes des taux ; chaque code dans un par_code ;
            // en PerLine, aucun écart entre les codes et leur taux.
            assert_eq!(
                pied.net,
                pied.par_taux.iter().map(|t| t.net).sum::<Decimal>()
            );
            for t in &pied.par_taux {
                assert_eq!(t.tva, t.par_code.iter().map(|c| c.tva).sum::<Decimal>());
                assert_eq!(t.net, t.par_code.iter().map(|c| c.net).sum::<Decimal>());
            }
        }
    }
    assert!(
        hors_centime * 3 >= lignes_total,
        "le générateur doit tirer au moins un tiers des montants hors du centime \
         ({hors_centime}/{lignes_total})"
    );
}

/// AC-3, AC-4 — en `PerRate`, chaque taux arrondit sa TVA une fois ; les parts
/// des codes somment exactement la TVA du taux, aucune n'est négative, et
/// chacune est à au plus un centime de `line_vat_amount(net_code, taux)`.
#[test]
fn per_rate_propriete_des_taux_et_des_codes() {
    let mut g = Lcg(GRAINE ^ 0xA5A5);
    for i in 0..2_000 {
        let lignes = piece(&mut g);
        let pied = pied(
            &lignes,
            VatRounding::PerRate,
            ArrondiPied::Calcule { actif: true },
        )
        .unwrap_or_else(|e| panic!("graine {GRAINE:#x}^A5A5, pièce {i} : {e}"));
        for t in &pied.par_taux {
            assert_eq!(t.tva, line_vat_amount(t.net, t.taux), "pièce {i}");
            assert_eq!(t.brut, t.net + t.tva);
            assert_eq!(
                t.tva,
                t.par_code.iter().map(|c| c.tva).sum::<Decimal>(),
                "pièce {i}"
            );
            for c in &t.par_code {
                assert!(c.tva >= Decimal::ZERO, "pièce {i} : part négative");
                assert!(
                    (c.tva - line_vat_amount(c.net, t.taux)).abs() <= dec!(0.01),
                    "pièce {i} : code {:?} à plus d'un centime de son attendu",
                    c.code_id
                );
            }
        }
        assert_eq!(
            pied.brut,
            pied.par_taux.iter().map(|t| t.brut).sum::<Decimal>()
        );
    }
}

/// AC-3 — cas chiffrés où `PerLine` et `PerRate` diffèrent d'un centime.
#[test]
fn per_rate_chiffre_differe_de_per_line() {
    let l = [
        LignePied::net(dec!(4.9950), dec!(8.10)),
        LignePied::net(dec!(4.9950), dec!(8.10)),
    ];
    let par_ligne = pied(
        &l,
        VatRounding::PerLine,
        ArrondiPied::Calcule { actif: false },
    )
    .unwrap();
    let par_taux = pied(
        &l,
        VatRounding::PerRate,
        ArrondiPied::Calcule { actif: false },
    )
    .unwrap();
    // 0,404595 → 0,40 par ligne, deux fois : 0,80 ; 9,99 × 8,1 % = 0,80919 → 0,81.
    assert_eq!(par_ligne.par_taux[0].tva, dec!(0.80));
    assert_eq!(par_taux.par_taux[0].tva, dec!(0.81));
    assert_eq!(par_ligne.total, dec!(10.79));
    assert_eq!(par_taux.total, dec!(10.80));

    // Sous-centime cumulé : 0,05 + 0,05 à 8,1 %.
    let l = [
        LignePied::net(dec!(0.05), dec!(8.10)),
        LignePied::net(dec!(0.05), dec!(8.10)),
    ];
    assert_eq!(
        pied(
            &l,
            VatRounding::PerLine,
            ArrondiPied::Calcule { actif: false }
        )
        .unwrap()
        .par_taux[0]
            .tva,
        dec!(0.00)
    );
    assert_eq!(
        pied(
            &l,
            VatRounding::PerRate,
            ArrondiPied::Calcule { actif: false }
        )
        .unwrap()
        .par_taux[0]
            .tva,
        dec!(0.01)
    );
}

/// AC-3 — forme de `par_taux` : taux 0 compris, décroissants, `8.1` et `8.10`
/// ne font qu'un, une ligne de montant nul ne crée pas d'entrée ; arrondi figé.
#[test]
fn forme_de_par_taux_et_arrondi() {
    let l = [
        LignePied::net(dec!(30), dec!(0)),
        LignePied::net(dec!(10), dec!(8.1)),
        LignePied::net(dec!(10), dec!(8.10)),
        LignePied::net(dec!(50), dec!(2.60)),
        LignePied::net(dec!(0), dec!(3.80)),
    ];
    let p = pied(&l, VatRounding::PerRate, ArrondiPied::Fige(dec!(-0.02))).unwrap();
    let taux: Vec<String> = p.par_taux.iter().map(|t| t.taux.to_string()).collect();
    assert_eq!(taux, ["8.10", "2.60", "0.00"]);
    assert_eq!(p.par_taux[2].tva, Decimal::ZERO);
    assert_eq!(p.par_taux[2].brut, dec!(30));
    assert_eq!(p.taux_positifs().count(), 2);
    assert_eq!(p.arrondi, dec!(-0.02));
    assert_eq!(p.total, p.brut - dec!(0.02));
    // Projection croissante, TVA > 0 seulement.
    let attendue: Vec<(Decimal, Decimal)> = p.tva_attendue_par_taux().into_iter().collect();
    assert_eq!(
        attendue,
        vec![(dec!(2.60), dec!(1.30)), (dec!(8.10), dec!(1.62))]
    );
}

/// AC-5 — une ligne `gross` passe par la branche TTC, qui refuse tant que la
/// story 8.3 n'est pas livrée, quelle que soit la règle ; un pied sans ligne
/// `gross` ne l'appelle pas (il réussit).
#[test]
fn la_branche_ttc_est_refusee_jusqu_a_8_3() {
    let gross = LignePied {
        type_prix: PriceType::Gross,
        ..LignePied::net(dec!(108.10), dec!(8.10))
    };
    for regle in VatRounding::ALL {
        assert_eq!(
            pied_des_lignes_ttc(std::slice::from_ref(&gross), *regle),
            Err(RefusPied::TypeNonServi)
        );
        assert_eq!(
            pied(
                &[LignePied::net(dec!(1), dec!(8.1)), gross.clone()],
                *regle,
                ArrondiPied::Calcule { actif: true }
            ),
            Err(RefusPied::TypeNonServi)
        );
        assert!(
            pied(
                &[LignePied::net(dec!(1), dec!(8.1))],
                *regle,
                ArrondiPied::Fige(dec!(0))
            )
            .is_ok()
        );
    }
}

/// L'arrondi aux 5 centimes (ex-`invoice_rounding`, Story 25-4-c4-a), devenu
/// privé au pied : exemples et réglage inactif.
#[test]
fn arrondi_aux_5_centimes_calcule() {
    for (brut, actif, attendu) in [
        (dec!(123.44), true, dec!(0.01)),
        (dec!(234.52), true, dec!(-0.02)),
        (dec!(10.0050), true, dec!(-0.0050)),
        (dec!(108.10), true, dec!(0)),
        (dec!(123.44), false, dec!(0)),
    ] {
        let p = pied(
            &[LignePied::net(brut, dec!(0))],
            VatRounding::PerRate,
            ArrondiPied::Calcule { actif },
        )
        .unwrap();
        assert_eq!(p.arrondi, attendu, "{brut} {actif}");
        assert_eq!(p.total, brut + attendu);
    }
}

/// AC-9 — le site unique du choix de la règle d'une pièce neuve.
#[test]
fn une_piece_neuve_arrondit_par_taux() {
    assert_eq!(VatRounding::POUR_UNE_PIECE_NEUVE, VatRounding::PerRate);
}

// ---------------------------------------------------------------------------
// La répartition au plus fort reste (AC-4, C-3-13)
// ---------------------------------------------------------------------------

fn rep<K: Ord + Clone>(total: Decimal, parts: &[(K, Decimal)]) -> Vec<Decimal> {
    repartir_au_plus_fort_reste(total, parts)
        .expect("répartition")
        .into_iter()
        .map(|(_, v)| v)
        .collect()
}

#[test]
fn repartition_quatre_codes_sans_part_negative() {
    // Quatre codes de 0,05 à 10 % : parts exactes 0,005, TVA du taux 0,02 ;
    // départage par clé : les codes 1 et 2 reçoivent le centime.
    let parts: Vec<(CleCode, Decimal)> = (1..=4).map(|c| (CleCode(Some(c)), dec!(0.005))).collect();
    assert_eq!(
        rep(dec!(0.02), &parts),
        [dec!(0.01), dec!(0.01), dec!(0), dec!(0)]
    );
}

#[test]
fn repartition_none_en_dernier() {
    let parts = [
        (CleCode(None), dec!(0.005)),
        (CleCode(Some(9)), dec!(0.005)),
    ];
    assert_eq!(rep(dec!(0.01), &parts), [dec!(0), dec!(0.01)]);
    assert!(CleCode(Some(i64::MAX)) < CleCode(None));
}

#[test]
fn repartition_plus_grand_reste_avant_la_cle() {
    let parts = [
        (CleCode(Some(1)), dec!(0.004)),
        (CleCode(Some(2)), dec!(0.006)),
    ];
    assert_eq!(rep(dec!(0.01), &parts), [dec!(0), dec!(0.01)]);
}

#[test]
fn repartition_cle_composee() {
    // Clé (compte, code) : départage par compte, puis par code (None en dernier).
    let parts = [
        ((3200_i64, CleCode(None)), dec!(0.005)),
        ((3200_i64, CleCode(Some(4))), dec!(0.005)),
        ((3000_i64, CleCode(None)), dec!(0.005)),
    ];
    assert_eq!(rep(dec!(0.02), &parts), [dec!(0), dec!(0.01), dec!(0.01)]);
}

#[test]
fn repartition_code_seul_arrondi_vers_le_haut() {
    // Net 0,20 à 8,1 % : part exacte 0,0162, tronquée 0,01, TVA du taux 0,02.
    assert_eq!(
        rep(dec!(0.02), &[(CleCode(Some(5)), dec!(0.0162))]),
        [dec!(0.02)]
    );
}

#[test]
fn repartition_signes_meles() {
    // Écart −0,01, de signe contraire à `total` : deux candidates à reste
    // négatif, égales ; la première clé reçoit −0,01.
    let parts = [
        (1, dec!(1.010)),
        (2, dec!(-0.009)),
        (3, dec!(-0.009)),
        (4, dec!(0.008)),
    ];
    assert_eq!(
        rep(dec!(1.00), &parts),
        [dec!(1.01), dec!(-0.01), dec!(0), dec!(0)]
    );
}

#[test]
fn repartition_total_nul_a_ecart_non_nul() {
    // Σ exactes 0,000, total 0 : tronquées 0,01 et 0 → écart −0,01.
    let parts = [(1, dec!(0.012)), (2, dec!(-0.012))];
    assert_eq!(rep(dec!(0), &parts), [dec!(0.01), dec!(-0.01)]);
}

#[test]
fn repartition_refus() {
    // |total − Σ exactes| ≥ 0,01.
    assert_eq!(
        repartir_au_plus_fort_reste(dec!(0.03), &[(1, dec!(0.0162))]),
        Err(RefusPied::RepartitionIncoherente)
    );
    assert_eq!(
        repartir_au_plus_fort_reste(dec!(0.01), &[(1, dec!(0))]),
        Err(RefusPied::RepartitionIncoherente)
    );
    // Total hors du centime.
    assert_eq!(
        repartir_au_plus_fort_reste(dec!(0.015), &[(1, dec!(0.015))]),
        Err(RefusPied::RepartitionIncoherente)
    );
    // Une part exacte nulle ne reçoit rien.
    assert_eq!(
        rep(dec!(0.01), &[(1, dec!(0)), (2, dec!(0.008))]),
        [dec!(0), dec!(0.01)]
    );
}

/// Propriété : sur le générateur d'AC-2, en `PerRate`, Σ des parts rendues =
/// `total`, `|total − Σ exactes| < 0,01`, chaque part dans [tronquée,
/// tronquée + 0,01] (écart positif), aucun refus.
#[test]
fn repartition_propriete_sur_le_generateur() {
    let mut g = Lcg(GRAINE ^ 0x5A5A);
    for i in 0..2_000 {
        let lignes = piece(&mut g);
        let mut par_taux: BTreeMap<Decimal, BTreeMap<CleCode, Decimal>> = BTreeMap::new();
        for l in &lignes {
            *par_taux
                .entry(l.taux)
                .or_default()
                .entry(CleCode(l.code_id))
                .or_default() += l.montant;
        }
        for (taux, codes) in par_taux {
            let net: Decimal = codes.values().sum();
            let total = line_vat_amount(net, taux);
            let exactes: Vec<(CleCode, Decimal)> = codes
                .iter()
                .map(|(k, n)| (*k, *n * taux / dec!(100)))
                .collect();
            let somme_exacte: Decimal = exactes.iter().map(|(_, p)| *p).sum();
            assert!((total - somme_exacte).abs() < dec!(0.01));
            let parts = repartir_au_plus_fort_reste(total, &exactes)
                .unwrap_or_else(|e| panic!("graine {GRAINE:#x}^5A5A, pièce {i} : {e}"));
            assert_eq!(
                parts.iter().map(|(_, p)| *p).sum::<Decimal>(),
                total,
                "pièce {i}"
            );
            for ((_, p), (_, e)) in parts.iter().zip(&exactes) {
                let t = e.round_dp_with_strategy(2, rust_decimal::RoundingStrategy::ToZero);
                assert!(*p >= t && *p <= t + dec!(0.01), "pièce {i}");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// La table de vecteurs commune (AC-14), lue aussi par le miroir frontal (85-4b).
// ---------------------------------------------------------------------------

fn dec_de(v: &serde_json::Value) -> Decimal {
    Decimal::from_str(v.as_str().expect("montant en texte")).expect("décimal")
}

#[test]
fn la_table_de_vecteurs_commune() {
    let table: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/fixtures/pied-vecteurs.json"))
            .expect("vecteurs lisibles");
    let cas = table["cas"].as_array().expect("cas");
    assert!(cas.len() >= 20, "table lue à vide");
    let mut demi_centime = false;
    for c in cas {
        let nom = c["nom"].as_str().unwrap();
        let regle: VatRounding = c["regle"].as_str().unwrap().parse().unwrap();
        let arrondi = match c["arrondi"].get("fige") {
            Some(v) => ArrondiPied::Fige(dec_de(v)),
            None => ArrondiPied::Calcule {
                actif: c["arrondi"]["calcule"].as_bool().unwrap(),
            },
        };
        let lignes: Vec<LignePied> = c["lignes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| LignePied {
                montant: dec_de(&l["montant"]),
                taux: dec_de(&l["taux"]),
                code_id: l["code_id"].as_i64(),
                compte_id: l["compte_id"].as_i64(),
                type_prix: l["type_prix"].as_str().unwrap_or("net").parse().unwrap(),
            })
            .collect();
        demi_centime |= lignes.iter().any(|l| l.montant.round_dp(2) != l.montant);
        let p = pied(&lignes, regle, arrondi).unwrap_or_else(|e| panic!("{nom} : {e}"));
        let a = &c["attendu"];
        assert_eq!(p.net, dec_de(&a["net"]), "{nom} : net");
        assert_eq!(p.brut, dec_de(&a["brut"]), "{nom} : brut");
        assert_eq!(p.arrondi, dec_de(&a["arrondi"]), "{nom} : arrondi");
        assert_eq!(p.total, dec_de(&a["total"]), "{nom} : total");
        let at = a["par_taux"].as_array().unwrap();
        assert_eq!(p.par_taux.len(), at.len(), "{nom} : nombre de taux");
        for (t, e) in p.par_taux.iter().zip(at) {
            assert_eq!(t.taux, dec_de(&e["taux"]), "{nom}");
            assert_eq!(t.net, dec_de(&e["net"]), "{nom}");
            assert_eq!(t.tva, dec_de(&e["tva"]), "{nom} : tva du taux {}", t.taux);
            assert_eq!(t.brut, dec_de(&e["brut"]), "{nom}");
            let ec = e["par_code"].as_array().unwrap();
            assert_eq!(t.par_code.len(), ec.len(), "{nom}");
            for (cp, ee) in t.par_code.iter().zip(ec) {
                assert_eq!(cp.compte_id, ee["compte_id"].as_i64(), "{nom}");
                assert_eq!(cp.code_id, ee["code_id"].as_i64(), "{nom}");
                assert_eq!(cp.net, dec_de(&ee["net"]), "{nom}");
                assert_eq!(cp.tva, dec_de(&ee["tva"]), "{nom} : code {:?}", cp.code_id);
            }
        }
    }
    assert!(demi_centime, "au moins un vecteur à demi-centime (M7)");
}
