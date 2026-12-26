//! Tests des règles pures des documents de vente codés (Story 85-4a, AC-4,
//! AC-6, AC-8, AC-12, AC-17). Fixtures fictives.

use super::super::{EntreeProposition, Proposition, SourceProposition, proposer_code};
use super::*;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::pied::{ArrondiPied, LignePied, pied};
use crate::accounting::vat_codes::MethodSet;
use crate::accounting::vat_documents::{PriceType, VatRounding};
use crate::accounting::vat_settings::{
    Inscription, MotifNonAssujetti, ReglageAnnee, VatPeriodicity,
};
use chrono::NaiveDate;
use rust_decimal_macros::dec;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn statut(method: VatMethod, consideration: VatConsideration) -> StatutTva {
    StatutTva::Assujetti {
        inscription: Inscription {
            id: Some(1),
            du: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            au: None,
        },
        reglage: ReglageAnnee {
            year: 2024,
            method,
            periodicity: VatPeriodicity::Quarterly,
            consideration,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    }
}

fn effective() -> StatutTva {
    statut(VatMethod::Effective, VatConsideration::Agreed)
}

fn tdfn() -> StatutTva {
    statut(VatMethod::NetTaxRate, VatConsideration::Agreed)
}

fn non_assujetti() -> StatutTva {
    StatutTva::NonAssujetti {
        motif: MotifNonAssujetti::HorsInscription,
    }
}

const TDFN: MethodSet = MethodSet {
    effective: false,
    net_tax_rate: true,
    flat_rate: false,
};

fn code(
    kind: VatCodeKind,
    cat: Option<&str>,
    methods: MethodSet,
    active: bool,
    form_box: Option<u16>,
) -> CodeLu {
    CodeLu {
        kind,
        jurisdiction: Juridiction::CH,
        rate_category: cat.map(str::to_string),
        methods,
        active,
        deductible_pct: dec!(100),
        form_box,
        reverse_charge: false,
    }
}

/// Vente au taux réduit, méthode effective seulement.
fn vente_reduite() -> CodeLu {
    code(
        VatCodeKind::Sale,
        Some("reduced"),
        MethodSet::EFFECTIVE,
        true,
        Some(313),
    )
}

/// Vente au taux normal, méthode effective seulement.
fn vente_normale() -> CodeLu {
    code(
        VatCodeKind::Sale,
        Some("normal"),
        MethodSet::EFFECTIVE,
        true,
        Some(303),
    )
}

/// L'équivalent TDFN du code réduit.
fn vente_reduite_tdfn() -> CodeLu {
    code(VatCodeKind::Sale, Some("reduced"), TDFN, true, Some(321))
}

fn achat() -> CodeLu {
    code(
        VatCodeKind::Purchase,
        Some("normal"),
        MethodSet::ALL,
        true,
        Some(400),
    )
}

fn diminution() -> CodeLu {
    code(
        VatCodeKind::Sale,
        Some("normal"),
        MethodSet::ALL,
        true,
        Some(CHIFFRE_DIMINUTIONS),
    )
}

fn exportation() -> CodeLu {
    code(
        VatCodeKind::Sale,
        None,
        MethodSet::ALL,
        true,
        Some(CHIFFRE_EXONEREES),
    )
}

struct Cas<'a> {
    article: Option<(i64, &'a CodeLu)>,
    eqs_article: &'a [(VatMethod, i64, CodeLu)],
    defaut: Option<(i64, &'a CodeLu)>,
    eqs: &'a [(VatMethod, i64, CodeLu)],
    genre: Option<GenreDeDocument>,
}

fn proposer(c: &Cas<'_>, st: &StatutTva) -> Proposition {
    proposer_code(EntreeProposition {
        saisi: None,
        article: c.article,
        equivalences_article: c.eqs_article,
        defaut: c.defaut,
        equivalences: c.eqs,
        acquisitions: &[],
        statut: st,
        genre_de_document: c.genre,
        codes_a_activite: &[],
    })
}

fn p(id: i64, source: SourceProposition) -> Proposition {
    Proposition {
        code_id: Some(id),
        source: Some(source),
        acquisition: None,
    }
}

// ---------------------------------------------------------------------------
// Proposition : le rang « article » (AC-4, C-4a-9)
// ---------------------------------------------------------------------------

#[test]
fn l_article_valide_l_emporte_sur_le_compte() {
    let a = vente_reduite();
    let d = vente_normale();
    let c = Cas {
        article: Some((10, &a)),
        eqs_article: &[],
        defaut: Some((1, &d)),
        eqs: &[],
        genre: Some(GenreDeDocument::Vente),
    };
    // M1 : ignorer le code de l'article rendrait le défaut du compte.
    assert_eq!(
        proposer(&c, &effective()),
        p(10, SourceProposition::Article)
    );
}

#[test]
fn l_article_non_valide_pour_la_methode_cede_a_son_equivalent_source_article() {
    let a = vente_reduite();
    let d = vente_normale();
    let d_tdfn = code(VatCodeKind::Sale, Some("normal"), TDFN, true, Some(322));
    let eqs_article = [(VatMethod::NetTaxRate, 11, vente_reduite_tdfn())];
    let eqs = [(VatMethod::NetTaxRate, 2, d_tdfn)];
    let c = Cas {
        article: Some((10, &a)),
        eqs_article: &eqs_article,
        defaut: Some((1, &d)),
        eqs: &eqs,
        genre: Some(GenreDeDocument::Vente),
    };
    // M15 : sauter l'article sans chercher son équivalent rendrait 2 (le défaut
    // du compte au taux normal) ; M16 (source `equivalence`) rougit aussi.
    assert_eq!(proposer(&c, &tdfn()), p(11, SourceProposition::Article));
}

#[test]
fn l_article_sans_equivalent_valide_est_saute_le_compte_prend_le_relais() {
    let a = vente_reduite();
    let d = code(
        VatCodeKind::Sale,
        Some("normal"),
        MethodSet::ALL,
        true,
        Some(303),
    );
    // Équivalent inactif : pas retenu.
    let eqs_article = [(
        VatMethod::NetTaxRate,
        11,
        CodeLu {
            active: false,
            ..vente_reduite_tdfn()
        },
    )];
    let c = Cas {
        article: Some((10, &a)),
        eqs_article: &eqs_article,
        defaut: Some((1, &d)),
        eqs: &[],
        genre: Some(GenreDeDocument::Vente),
    };
    assert_eq!(proposer(&c, &tdfn()), p(1, SourceProposition::Compte));
}

#[test]
fn l_article_non_admis_hors_assujettissement_est_saute_jamais_d_equivalent() {
    let a = vente_reduite();
    let hors_champ = code(VatCodeKind::Outside, None, MethodSet::ALL, true, Some(230));
    let eqs_article = [(VatMethod::Effective, 11, hors_champ.clone())];
    let c = Cas {
        article: Some((10, &a)),
        eqs_article: &eqs_article,
        defaut: None,
        eqs: &[],
        genre: Some(GenreDeDocument::Vente),
    };
    // M16 : chercher l'équivalent hors assujettissement rendrait 11.
    assert_eq!(proposer(&c, &non_assujetti()), Proposition::AUCUNE);
    // Un code d'article admis hors assujettissement est proposé.
    let c2 = Cas {
        article: Some((12, &hors_champ)),
        ..c
    };
    assert_eq!(
        proposer(&c2, &non_assujetti()),
        p(12, SourceProposition::Article)
    );
}

#[test]
fn l_article_inactif_cede_a_son_equivalent_sinon_saute() {
    let a = CodeLu {
        active: false,
        ..code(
            VatCodeKind::Sale,
            Some("reduced"),
            MethodSet::ALL,
            true,
            Some(313),
        )
    };
    let eq = code(
        VatCodeKind::Sale,
        Some("reduced"),
        MethodSet::ALL,
        true,
        Some(312),
    );
    let eqs_article = [(VatMethod::Effective, 11, eq)];
    let d = vente_normale();
    let avec = Cas {
        article: Some((10, &a)),
        eqs_article: &eqs_article,
        defaut: Some((1, &d)),
        eqs: &[],
        genre: Some(GenreDeDocument::Vente),
    };
    assert_eq!(
        proposer(&avec, &effective()),
        p(11, SourceProposition::Article)
    );
    let sans = Cas {
        eqs_article: &[],
        ..avec
    };
    assert_eq!(
        proposer(&sans, &effective()),
        p(1, SourceProposition::Compte)
    );
}

#[test]
fn le_filtre_de_genre_saute_l_article_sans_equivalent_et_filtre_l_equivalent() {
    let d = vente_normale();
    // Article au code d'achat, avec un équivalent de vente : sauté sans équivalent.
    let a = achat();
    let eqs_article = [(VatMethod::Effective, 11, vente_reduite())];
    let c = Cas {
        article: Some((10, &a)),
        eqs_article: &eqs_article,
        defaut: Some((1, &d)),
        eqs: &[],
        genre: Some(GenreDeDocument::Vente),
    };
    assert_eq!(proposer(&c, &effective()), p(1, SourceProposition::Compte));
    // Article non valide pour la méthode dont l'équivalent est une diminution :
    // l'équivalent est filtré, le compte prend le relais.
    let a2 = vente_reduite();
    let eqs_dim = [(
        VatMethod::NetTaxRate,
        11,
        CodeLu {
            methods: TDFN,
            ..diminution()
        },
    )];
    let d2 = code(
        VatCodeKind::Sale,
        Some("normal"),
        MethodSet::ALL,
        true,
        Some(303),
    );
    let c2 = Cas {
        article: Some((10, &a2)),
        eqs_article: &eqs_dim,
        defaut: Some((1, &d2)),
        eqs: &[],
        genre: Some(GenreDeDocument::Vente),
    };
    assert_eq!(proposer(&c2, &tdfn()), p(1, SourceProposition::Compte));
}

// ---------------------------------------------------------------------------
// Proposition : le filtre de genre au rang « compte » (AC-4, C-4a-19)
// ---------------------------------------------------------------------------

#[test]
fn un_defaut_d_achat_ou_de_diminution_n_est_jamais_propose_en_vente() {
    for defaut in [achat(), diminution()] {
        let c = Cas {
            article: None,
            eqs_article: &[],
            defaut: Some((1, &defaut)),
            eqs: &[],
            genre: Some(GenreDeDocument::Vente),
        };
        // M8 : sans filtre, le défaut refusé serait proposé.
        assert_eq!(proposer(&c, &effective()), Proposition::AUCUNE);
        assert_eq!(proposer(&c, &non_assujetti()), Proposition::AUCUNE);
        // L'équivalence de vente prend le relais.
        let eqs = [(VatMethod::Effective, 5, vente_normale())];
        let c2 = Cas { eqs: &eqs, ..c };
        assert_eq!(
            proposer(&c2, &effective()),
            p(5, SourceProposition::Equivalence)
        );
        // Sans genre (écritures) : comportement de l'Epic 81, le défaut.
        let c3 = Cas { genre: None, ..c };
        assert_eq!(proposer(&c3, &effective()), p(1, SourceProposition::Compte));
    }
}

#[test]
fn une_seule_recherche_d_equivalence_pour_les_deux_rangs() {
    let eqs = [
        (
            VatMethod::NetTaxRate,
            3,
            CodeLu {
                active: false,
                ..vente_reduite_tdfn()
            },
        ),
        (VatMethod::NetTaxRate, 4, vente_reduite_tdfn()),
    ];
    let admis = |_: i64, c: &CodeLu| code_de_vente_admis(c);
    assert_eq!(
        equivalent_pour_la_methode(&eqs, VatMethod::NetTaxRate, admis).map(|(id, _)| id),
        Some(4)
    );
    // Même jeu, rang « article » et rang « équivalence » : même code.
    let a = vente_reduite();
    let par_article = proposer(
        &Cas {
            article: Some((10, &a)),
            eqs_article: &eqs,
            defaut: None,
            eqs: &[],
            genre: Some(GenreDeDocument::Vente),
        },
        &tdfn(),
    );
    let par_compte = proposer(
        &Cas {
            article: None,
            eqs_article: &[],
            defaut: Some((10, &a)),
            eqs: &eqs,
            genre: Some(GenreDeDocument::Vente),
        },
        &tdfn(),
    );
    assert_eq!(par_article.code_id, par_compte.code_id);
    assert_eq!(par_article.source, Some(SourceProposition::Article));
    assert_eq!(par_compte.source, Some(SourceProposition::Equivalence));
}

#[test]
fn le_code_saisi_n_est_jamais_remplace() {
    let a = vente_reduite();
    let r = proposer_code(EntreeProposition {
        saisi: Some(99),
        article: Some((10, &a)),
        equivalences_article: &[],
        defaut: None,
        equivalences: &[],
        acquisitions: &[],
        statut: &effective(),
        genre_de_document: Some(GenreDeDocument::Vente),
        codes_a_activite: &[],
    });
    assert_eq!(r, p(99, SourceProposition::Saisi));
}

// ---------------------------------------------------------------------------
// Contrôle de genre (AC-1)
// ---------------------------------------------------------------------------

#[test]
fn controle_de_genre_d_un_code_de_vente() {
    assert!(code_de_vente_admis(&vente_normale()));
    assert!(code_de_vente_admis(&exportation()));
    assert!(code_de_vente_admis(&code(
        VatCodeKind::Outside,
        None,
        MethodSet::ALL,
        true,
        Some(230)
    )));
    // M7 : une diminution passerait si le chiffre n'était pas lu.
    assert!(!code_de_vente_admis(&diminution()));
    assert!(!code_de_vente_admis(&achat()));
    for kind in [VatCodeKind::Acquisition, VatCodeKind::Correction] {
        assert!(!code_de_vente_admis(&code(
            kind,
            Some("normal"),
            MethodSet::ALL,
            true,
            None
        )));
    }
    let etranger = CodeLu {
        jurisdiction: "DE".parse().unwrap(),
        ..vente_normale()
    };
    assert!(!code_de_vente_admis(&etranger));
    // L'activité ne compte pas ici (jugée à la validation).
    assert!(code_de_vente_admis(&CodeLu {
        active: false,
        ..vente_normale()
    }));
}

// ---------------------------------------------------------------------------
// Le prédicat partagé (AC-8)
// ---------------------------------------------------------------------------

#[test]
fn service_documents_codes_par_statut_methode_et_mode() {
    use RaisonNonServi as R;
    use ServiceDocumentsCodes as S;
    let cas = [
        (non_assujetti(), S::NonAssujetti, false, false),
        (
            statut(VatMethod::Effective, VatConsideration::Agreed),
            S::Servi,
            true,
            true,
        ),
        // Story 87-1a (AC-8, T-c7) : la méthode effective en reçu est servie
        // (codée, puis différée par `vat_received`).
        (
            statut(VatMethod::Effective, VatConsideration::Received),
            S::Servi,
            true,
            true,
        ),
        // Story 86-4a (AC-2, test 1) : TDFN et forfait convenus sont servis.
        (
            statut(VatMethod::NetTaxRate, VatConsideration::Agreed),
            S::ServiParTdfn,
            true,
            false,
        ),
        // Le mode l'emporte : en reçu, non servi, raison portant la forme
        // (mutations 5 et 23).
        (
            statut(VatMethod::NetTaxRate, VatConsideration::Received),
            S::NonServi(R::Received { tdfn: true }),
            false,
            false,
        ),
        (
            statut(VatMethod::FlatRate, VatConsideration::Agreed),
            S::ServiParTdfn,
            true,
            false,
        ),
        (
            statut(VatMethod::FlatRate, VatConsideration::Received),
            S::NonServi(R::Received { tdfn: true }),
            false,
            false,
        ),
    ];
    for (st, attendu, servi, effectif) in cas {
        let v = service_documents_codes(&st);
        assert_eq!(v, attendu, "{st:?}");
        assert_eq!(v.est_servi(), servi, "{st:?}");
        assert_eq!(v.est_assujetti_en_methode_effective(), effectif, "{st:?}");
    }
    assert_eq!(R::Received { tdfn: false }.code(), "received");
    assert_eq!(R::Received { tdfn: true }.code(), "received");
}

/// Story 86-4a (AC-1, test 1) — le prédicat unique de méthode.
#[test]
fn impot_au_decompte_par_methode() {
    assert!(!VatMethod::Effective.impot_au_decompte());
    assert!(VatMethod::NetTaxRate.impot_au_decompte());
    assert!(VatMethod::FlatRate.impot_au_decompte());
}

// ---------------------------------------------------------------------------
// L'écriture d'un taux (AC-6)
// ---------------------------------------------------------------------------

#[test]
fn format_vat_rate_rend_les_chaines_de_l_ecran() {
    use LangueTaux::*;
    let cas: [(&str, LangueTaux, &str); 11] = [
        ("8.10", Fr, "8,1 %"),
        ("8.10", De, "8.1 %"),
        ("2.60", It, "2.6 %"),
        ("8.10", En, "8.1 %"),
        ("3.75", Fr, "3,75 %"),
        ("0.00", Fr, "0 %"),
        ("100.00", De, "100 %"),
        ("8", It, "8 %"),
        ("0", En, "0 %"),
        ("2.6", De, "2.6 %"),
        ("8.1000", Fr, "8,1 %"),
    ];
    for (taux, langue, attendu) in cas {
        let d: Decimal = taux.parse().unwrap();
        let s = format_vat_rate(&d, langue);
        assert_eq!(s, attendu, "{taux} {langue:?}");
        // Aucune espace insécable.
        assert!(!s.contains('\u{a0}') && !s.contains('\u{202f}'), "{s:?}");
    }
}

/// Story 85-9 (#2053) — une espace ordinaire avant « % » dans **chacune** des
/// quatre langues : le test rougit si elle disparaît dans l'une d'elles.
#[test]
fn format_vat_rate_met_une_espace_avant_le_signe_dans_les_quatre_langues() {
    use LangueTaux::*;
    for langue in [Fr, De, It, En] {
        for taux in ["8.10", "0", "100.00", "2.6"] {
            let d: Decimal = taux.parse().unwrap();
            let s = format_vat_rate(&d, langue);
            assert!(s.ends_with(" %"), "{langue:?} {taux} : {s:?}");
            assert_eq!(s.matches('%').count(), 1, "{s:?}");
            let nombre = &s[..s.len() - 2];
            assert!(
                nombre
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '.' || c == ','),
                "{langue:?} {taux} : {s:?}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Pays et code (AC-12)
// ---------------------------------------------------------------------------

#[test]
fn avertissement_pays_par_chiffre_et_categorie() {
    let export = exportation();
    let etranger = code(
        VatCodeKind::Sale,
        None,
        MethodSet::ALL,
        true,
        Some(CHIFFRE_A_L_ETRANGER),
    );
    let normal = vente_normale();
    // (a) client du territoire suisse, exportation ou prestation à l'étranger.
    assert_eq!(
        avertissement_pays(&export, Some("CH"), false),
        Some(CasPays::ClientDuTerritoire)
    );
    assert_eq!(
        avertissement_pays(&etranger, Some("CH"), true),
        Some(CasPays::ClientDuTerritoire)
    );
    // Liechtenstein : du territoire suisse.
    assert_eq!(
        avertissement_pays(&export, Some("LI"), false),
        Some(CasPays::ClientDuTerritoire)
    );
    assert_eq!(avertissement_pays(&normal, Some("LI"), true), None);
    // (b) client étranger avec numéro TVA, ligne imposable.
    assert_eq!(
        avertissement_pays(&normal, Some("FR"), true),
        Some(CasPays::ClientEtrangerAvecNumero)
    );
    assert_eq!(avertissement_pays(&normal, Some("FR"), false), None);
    assert_eq!(avertissement_pays(&export, Some("FR"), true), None);
    // Pays inconnu : rien (M5 : un `CH` par défaut avertirait).
    assert_eq!(avertissement_pays(&export, None, true), None);
    assert_eq!(CasPays::ClientDuTerritoire.as_str(), "domestic_customer");
    assert_eq!(
        CasPays::ClientEtrangerAvecNumero.as_str(),
        "foreign_customer_with_vat_number"
    );
}

// ---------------------------------------------------------------------------
// L'écriture codée (AC-8)
// ---------------------------------------------------------------------------

fn lp(montant: Decimal, taux: Decimal, code: i64, compte: i64) -> LignePied {
    LignePied {
        montant,
        taux,
        code_id: Some(code),
        compte_id: Some(compte),
        type_prix: PriceType::Net,
    }
}

#[test]
fn bases_par_compte_et_code_tva_par_code_groupes_par_identifiant() {
    // Trois lignes : compte 3200 code 7 (normal), compte 3400 code 7, compte
    // 3200 code 5 (exportation, 0 %).
    let lignes = [
        lp(dec!(100), dec!(8.1), 7, 3200),
        lp(dec!(50), dec!(8.1), 7, 3400),
        lp(dec!(30), dec!(0), 5, 3200),
    ];
    let pd = pied(
        &lignes,
        VatRounding::PerRate,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    let c = assembler_vente_codee(&pd, None, 2200).unwrap();
    let vue: Vec<(i64, Decimal, i64, VatLineRole, i16)> = c
        .iter()
        .map(|l| {
            (
                l.compte_id,
                l.credit,
                l.vat.code_id,
                l.vat.role,
                l.vat.group,
            )
        })
        .collect();
    assert_eq!(
        vue,
        vec![
            (3200, dec!(30), 5, VatLineRole::Base, 1),
            (3200, dec!(100), 7, VatLineRole::Base, 2),
            (3400, dec!(50), 7, VatLineRole::Base, 2),
            // M2 : par taux et non par code, la TVA ne porterait pas le groupe.
            (2200, dec!(12.15), 7, VatLineRole::Tax, 2),
        ]
    );
    // L'écriture s'équilibre avec la créance au brut du pied.
    let credits: Decimal = c.iter().map(|l| l.credit).sum();
    assert_eq!(credits, pd.brut);
}

/// Revue de code P1 (mutation M2 survivante au premier jeu) : deux codes au même
/// taux donnent deux lignes de TVA, une par code et par groupe — la TVA « par
/// taux » n'en écrirait qu'une.
#[test]
fn deux_codes_au_meme_taux_donnent_deux_lignes_de_tva() {
    let lignes = [
        lp(dec!(100), dec!(8.1), 7, 3200),
        lp(dec!(50), dec!(8.1), 9, 3200),
    ];
    let pd = pied(
        &lignes,
        VatRounding::PerRate,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    let c = assembler_vente_codee(&pd, None, 2200).unwrap();
    let impots: Vec<(i64, i16, Decimal)> = c
        .iter()
        .filter(|l| l.vat.role == VatLineRole::Tax)
        .map(|l| (l.vat.code_id, l.vat.group, l.credit))
        .collect();
    assert_eq!(impots, vec![(7, 1, dec!(8.10)), (9, 2, dec!(4.05))]);
}

#[test]
fn deux_taux_sous_un_meme_code_donnent_deux_lignes_de_tva_meme_groupe() {
    let lignes = [
        lp(dec!(100), dec!(8.1), 7, 3200),
        lp(dec!(100), dec!(7.7), 7, 3200),
    ];
    let pd = pied(
        &lignes,
        VatRounding::PerRate,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    let c = assembler_vente_codee(&pd, None, 2200).unwrap();
    assert_eq!(c.len(), 3);
    assert_eq!((c[0].credit, c[0].vat.group), (dec!(200), 1));
    assert_eq!(
        (c[1].credit, c[1].vat.role, c[1].vat.group),
        (dec!(7.70), VatLineRole::Tax, 1)
    );
    assert_eq!(
        (c[2].credit, c[2].vat.role, c[2].vat.group),
        (dec!(8.10), VatLineRole::Tax, 1)
    );
}

#[test]
fn piece_per_line_une_base_par_ligne_chiffree() {
    let lignes: Vec<LignePied> = (0..20)
        .map(|_| lp(dec!(0.15), dec!(8.1), 7, 3200))
        .collect();
    let pd = pied(
        &lignes,
        VatRounding::PerLine,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    let par_ligne: Vec<LigneDeVenteCodee> = (0..20)
        .map(|i| LigneDeVenteCodee {
            position: i,
            compte_id: 3200,
            code_id: 7,
            montant: dec!(0.15),
            tva: dec!(0.01),
        })
        .collect();
    let c = assembler_vente_codee(&pd, Some(&par_ligne), 2200).unwrap();
    // M14 : agrégées par (compte, code), une seule base.
    assert_eq!(
        c.iter().filter(|l| l.vat.role == VatLineRole::Base).count(),
        20
    );
    let credits: Decimal = c.iter().map(|l| l.credit).sum();
    assert_eq!(credits, pd.brut);
    // La même facture en `per_rate` : une base.
    let pd2 = pied(
        &lignes,
        VatRounding::PerRate,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    let c2 = assembler_vente_codee(&pd2, None, 2200).unwrap();
    assert_eq!(
        c2.iter()
            .filter(|l| l.vat.role == VatLineRole::Base)
            .count(),
        1
    );
}

#[test]
fn une_part_sans_code_est_refusee() {
    let lignes = [LignePied {
        code_id: None,
        ..lp(dec!(100), dec!(8.1), 7, 3200)
    }];
    let pd = pied(
        &lignes,
        VatRounding::PerRate,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    assert!(assembler_vente_codee(&pd, None, 2200).is_err());
}

/// Story 85-7a (AC-3, AC-6, C-7a-10) — la forme admise d'un code sur une pièce
/// fournisseur, une seule définition pour la validation et la proposition.
#[test]
fn la_forme_admise_d_un_code_d_achat() {
    let tous = MethodSet {
        effective: true,
        net_tax_rate: true,
        flat_rate: true,
    };
    let achat = code(VatCodeKind::Purchase, Some("normal"), tous, true, Some(400));
    let acq = code(
        VatCodeKind::Acquisition,
        Some("normal"),
        tous,
        true,
        Some(400),
    );
    assert_eq!(
        forme_admise_achat(&achat),
        Some(FormeAdmiseAchat::Ordinaire)
    );
    assert_eq!(
        forme_admise_achat(&acq),
        Some(FormeAdmiseAchat::Acquisition)
    );
    for kind in [
        VatCodeKind::Sale,
        VatCodeKind::Outside,
        VatCodeKind::Correction,
    ] {
        assert_eq!(
            forme_admise_achat(&code(kind, None, tous, true, None)),
            None
        );
    }
    let mut etranger = achat.clone();
    etranger.jurisdiction = "DE".parse().unwrap();
    assert_eq!(forme_admise_achat(&etranger), None);
    // La proposition d'un document d'achat ne garde que la forme ordinaire.
    assert!(GenreDeDocument::Achat.admet(&achat));
    assert!(!GenreDeDocument::Achat.admet(&acq));
    assert!(!GenreDeDocument::Achat.admet(&etranger));
}

/// Story 85-7a (C-0-17) — l'achat sans impôt préalable : reconnu par le genre,
/// la catégorie et le chiffre ; forme ordinaire, proposable ; sans exigence
/// d'assujettissement ; l'avertissement « fournisseur étranger » seulement pour
/// un pays connu hors du territoire suisse.
#[test]
fn l_achat_sans_impot_prealable() {
    let tous = MethodSet {
        effective: true,
        net_tax_rate: true,
        flat_rate: true,
    };
    let sansip = code(VatCodeKind::Purchase, None, tous, true, None);
    let ipm = code(VatCodeKind::Purchase, Some("normal"), tous, true, Some(400));
    let hors = code(VatCodeKind::Outside, None, tous, true, Some(900));
    assert!(est_sans_impot_prealable(&sansip));
    assert!(!est_sans_impot_prealable(&ipm));
    assert!(!est_sans_impot_prealable(&hors));
    let mut etranger = sansip.clone();
    etranger.jurisdiction = "DE".parse().unwrap();
    assert!(!est_sans_impot_prealable(&etranger));
    assert_eq!(
        forme_admise_achat(&sansip),
        Some(FormeAdmiseAchat::Ordinaire)
    );
    assert!(GenreDeDocument::Achat.admet(&sansip));
    // Story 85-7b (revue de code P3, MEDIUM-1) : proposé en méthode effective
    // seulement ; un code d'impôt préalable l'est en toutes méthodes. Story 85-8a2
    // (AC-6) : la règle se lit sur `offert_a_la_methode`, que `proposer_code`
    // applique à toute proposition à une date assujettie.
    assert!(offert_a_la_methode(&sansip, VatMethod::Effective));
    assert!(!offert_a_la_methode(&sansip, VatMethod::NetTaxRate));
    assert!(!offert_a_la_methode(&sansip, VatMethod::FlatRate));
    assert!(offert_a_la_methode(&ipm, VatMethod::NetTaxRate));
    assert!(!offert_a_la_methode(&sansip, VatMethod::FlatRate));
    assert!(offert_a_la_methode(&hors, VatMethod::FlatRate));
    assert!(!sansip.exige_l_assujettissement());
    assert!(ipm.exige_l_assujettissement());
    assert!(avertir_fournisseur_etranger(&sansip, Some("DE")));
    assert!(!avertir_fournisseur_etranger(&sansip, Some("CH")));
    assert!(!avertir_fournisseur_etranger(&sansip, Some("LI")));
    assert!(!avertir_fournisseur_etranger(&sansip, None));
    assert!(!avertir_fournisseur_etranger(&ipm, Some("DE")));
}

/// Story 85-8a2 (AC-6, AC-7 (g), C-8a2-2, C-8a2-3) — **la règle de méthode vaut
/// pour toute proposition à une date assujettie** : quel que soit le genre du
/// document (`None`, `Vente`, `Achat`), le défaut « sans impôt préalable »
/// (reconnu par ses attributs) n'est proposé qu'en méthode effective ; en TDFN
/// et au forfait, son équivalent pour la méthode l'est s'il existe (source
/// `equivalence`) ; hors assujettissement, il reste proposé, sauf au genre
/// `Vente`, où ce code n'est jamais admis. Un défaut d'impôt préalable ordinaire
/// est proposé en toutes méthodes (hors vente). Fixtures fictives.
#[test]
fn la_regle_de_methode_vaut_pour_toute_proposition() {
    let sansip = code(VatCodeKind::Purchase, None, MethodSet::ALL, true, None);
    let ordinaire = achat();
    assert!(est_sans_impot_prealable(&sansip));
    assert!(!est_sans_impot_prealable(&ordinaire));
    // L'équivalent pour la TDFN (et lui seul) : un impôt préalable ordinaire.
    let equivalent = code(VatCodeKind::Purchase, Some("normal"), TDFN, true, Some(400));
    let eqs = [(VatMethod::NetTaxRate, 9, equivalent)];
    let forfait = statut(VatMethod::FlatRate, VatConsideration::Agreed);
    let statuts: [(&str, StatutTva); 4] = [
        ("effective", effective()),
        ("tdfn", tdfn()),
        ("forfait", forfait),
        ("non assujettie", non_assujetti()),
    ];
    for genre in [
        None,
        Some(GenreDeDocument::Vente),
        Some(GenreDeDocument::Achat),
    ] {
        for (nom, st) in &statuts {
            let propose = |defaut: &CodeLu, eqs: &[(VatMethod, i64, CodeLu)]| {
                proposer(
                    &Cas {
                        article: None,
                        eqs_article: &[],
                        defaut: Some((1, defaut)),
                        eqs,
                        genre,
                    },
                    st,
                )
            };
            let vente = genre == Some(GenreDeDocument::Vente);
            // Le défaut « sans impôt préalable », sans équivalence.
            let attendu = match (*nom, vente) {
                (_, true) => Proposition::AUCUNE,
                ("tdfn" | "forfait", false) => Proposition::AUCUNE,
                _ => p(1, SourceProposition::Compte),
            };
            assert_eq!(
                propose(&sansip, &[]),
                attendu,
                "{genre:?}, {nom} : défaut sans impôt préalable"
            );
            // Le même, avec un équivalent pour la TDFN : proposé en TDFN seulement.
            let attendu = match (*nom, vente) {
                (_, true) => Proposition::AUCUNE,
                ("tdfn", false) => p(9, SourceProposition::Equivalence),
                ("forfait", false) => Proposition::AUCUNE,
                _ => p(1, SourceProposition::Compte),
            };
            assert_eq!(
                propose(&sansip, &eqs).code_id,
                attendu.code_id,
                "{genre:?}, {nom} : équivalent pour la méthode"
            );
            assert_eq!(
                propose(&sansip, &eqs).source,
                attendu.source,
                "{genre:?}, {nom}"
            );
            // Un défaut d'impôt préalable ordinaire, valable en toutes méthodes :
            // inchangé (proposé, sauf en vente ; hors assujettissement, il exige
            // l'assujettissement et n'est pas proposé).
            let attendu = match (*nom, vente) {
                (_, true) | ("non assujettie", _) => None,
                _ => Some(1),
            };
            assert_eq!(
                propose(&ordinaire, &[]).code_id,
                attendu,
                "{genre:?}, {nom} : défaut d'impôt préalable ordinaire"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Story 86-4a — l'écriture d'une vente en TDFN (AC-5, tests 2 à 4)
// ---------------------------------------------------------------------------

/// La ligne `per_line` telle que l'appelant la construit : TVA de la ligne par
/// `line_vat_amount`, la fonction que le pied somme.
fn ldv(
    position: i32,
    compte_id: i64,
    code_id: i64,
    montant: Decimal,
    taux: Decimal,
) -> LigneDeVenteCodee {
    LigneDeVenteCodee {
        position,
        compte_id,
        code_id,
        montant,
        tva: crate::accounting::vat::line_vat_amount(montant, taux),
    }
}

/// Test 2 (AC-5, mutations 2 et 26) — pièce `per_line` : une base par ligne
/// chiffrée, `montant + tva` de la ligne ; aucune ligne de TVA ; Σ = brut ;
/// une TVA de ligne qui ne somme pas au pied est refusée.
#[test]
fn base_tdfn_per_line_egale_le_brut() {
    let lignes = [
        lp(dec!(100.05), dec!(8.1), 7, 3200),
        lp(dec!(33.33), dec!(8.1), 7, 3200),
        lp(dec!(10.00), dec!(2.6), 9, 3400),
    ];
    let pd = pied(
        &lignes,
        VatRounding::PerLine,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    let par_ligne = [
        ldv(0, 3200, 7, dec!(100.05), dec!(8.1)),
        ldv(1, 3200, 7, dec!(33.33), dec!(8.1)),
        ldv(2, 3400, 9, dec!(10.00), dec!(2.6)),
    ];
    let c = assembler_vente_tdfn(&pd, Some(&par_ligne)).unwrap();
    let vue: Vec<(i64, Decimal, i64, VatLineRole, i16)> = c
        .iter()
        .map(|l| {
            (
                l.compte_id,
                l.credit,
                l.vat.code_id,
                l.vat.role,
                l.vat.group,
            )
        })
        .collect();
    assert_eq!(
        vue,
        vec![
            (3200, dec!(108.15), 7, VatLineRole::Base, 1),
            (3200, dec!(36.03), 7, VatLineRole::Base, 1),
            (3400, dec!(10.26), 9, VatLineRole::Base, 2),
        ]
    );
    let credits: Decimal = c.iter().map(|l| l.credit).sum();
    assert_eq!(credits, pd.brut);
    // Garde : Σ des TVA de la clé ≠ `CodePied.tva` → refus.
    let mut fausse = par_ligne;
    fausse[1].tva += dec!(0.01);
    assert!(assembler_vente_tdfn(&pd, Some(&fausse)).is_err());
}

/// Test 3 (AC-5, mutations 3, 14 et 21) — pièce `per_rate`, deux codes au même
/// taux, l'un sur trois comptes dont les parts tombent sur des demi-centimes :
/// la base de chaque (compte, code) est `net + tva` de SA part du pied, la TVA
/// que le pied a répartie (celle du PDF) ; Σ = brut.
#[test]
fn base_tdfn_per_rate_lit_le_pied() {
    let lignes = [
        lp(dec!(10.05), dec!(8.1), 7, 3200),
        lp(dec!(10.05), dec!(8.1), 7, 3300),
        lp(dec!(10.05), dec!(8.1), 7, 3400),
        lp(dec!(20.00), dec!(8.1), 9, 3200),
    ];
    let pd = pied(
        &lignes,
        VatRounding::PerRate,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    let c = assembler_vente_tdfn(&pd, None).unwrap();
    assert!(c.iter().all(|l| l.vat.role == VatLineRole::Base));
    let parts: std::collections::BTreeMap<(i64, i64), Decimal> = pd.par_taux[0]
        .par_code
        .iter()
        .map(|p| ((p.compte_id.unwrap(), p.code_id.unwrap()), p.net + p.tva))
        .collect();
    for l in &c {
        assert_eq!(
            Some(&l.credit),
            parts.get(&(l.compte_id, l.vat.code_id)),
            "{l:?}"
        );
    }
    let credits: Decimal = c.iter().map(|l| l.credit).sum();
    assert_eq!(credits, pd.brut);
    // La TVA du taux (50.15 × 8.1 % = 4.06) est répartie par le pied ; chaque
    // part arrondie seule rendrait 3 × 0.81 + 1.62 = 4.05 (mutation 3) : le
    // centime d'écart va à la première clé, (3200, 7).
    let tva_des_parts: Decimal = pd.par_taux[0].par_code.iter().map(|p| p.tva).sum();
    assert_eq!(tva_des_parts, dec!(4.06));
    assert_eq!(parts[&(3200, 7)], dec!(10.87));
    assert_eq!(parts[&(3300, 7)], dec!(10.86));
    let creances: Decimal = dec!(50.15) + dec!(4.06);
    assert_eq!(pd.brut, creances);
}

/// Test 4 (AC-6) — un code sans catégorie (exportation) : TVA nulle, base = HT.
#[test]
fn tva_comprise_code_sans_categorie() {
    let lignes = [lp(dec!(250), dec!(0), 5, 3200)];
    let pd = pied(
        &lignes,
        VatRounding::PerRate,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .unwrap();
    let c = assembler_vente_tdfn(&pd, None).unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].credit, dec!(250));
}

/// Story 86-4a (revue de code P1, MEDIUM-3) — aucun avertissement d'avant 86-3
/// n'est un avertissement du taux net : le relais de l'avoir et du solde ne
/// relaie que les deux codes de 86-3 (C-4a-14).
#[test]
fn aucun_avertissement_existant_n_est_de_taux_net() {
    use super::super::CodeAvertissementTva as C;
    for c in [
        C::AmountDeviation,
        C::RateMissingAtDate,
        C::PurchaseCodeOnRevenue,
    ] {
        assert!(!c.est_de_taux_net(), "{c:?}");
    }
}

/// Story 86-3 (C-4a-14 de 86-4a) — les deux avertissements de taux net de la
/// saisie sont relayés par un avoir ou un solde.
#[test]
fn les_avertissements_de_taux_net_sont_de_taux_net() {
    use super::super::CodeAvertissementTva as C;
    for c in [C::NetRateMissing, C::NetRateMethodMismatch] {
        assert!(c.est_de_taux_net(), "{c:?}");
    }
}
