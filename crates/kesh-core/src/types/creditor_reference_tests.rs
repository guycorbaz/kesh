//! Story tva4b-3 — tests de la référence RF (ISO 11649) et du MOD-97 partagé
//! (T1 à T4 de la fiche). Références fictives, chiffres de contrôle calculés
//! ici par `98 − reste`, jamais recopiés d'un document réel.

use super::*;
use crate::types::mod97::reste_mod97;

/// La référence RF de `corps`, ses chiffres de contrôle calculés (`98 − reste`
/// de `corps` + `RF00`).
fn avec_controle(corps: &str) -> String {
    let reste = reste_mod97(&format!("{corps}RF00")).unwrap();
    format!("RF{:02}{corps}", 98 - reste)
}

/// Un corps dont les chiffres de contrôle calculés valent `voulus`.
fn corps_de_controle(voulus: u32) -> String {
    (1u32..100_000)
        .map(|n| n.to_string())
        .find(|c| avec_controle(c) == format!("RF{voulus:02}{c}"))
        .expect("un corps de chiffres de contrôle voulus")
}

// ---------------------------------------------------------------------------
// T1 — acceptée, normalisée, imprimée
// ---------------------------------------------------------------------------

#[test]
fn t1_parse_normalise_et_imprime() {
    for brut in [
        "RF18539007547034",
        "rf18 5390 0754 7034",
        "RF18 5390\u{00A0}0754 7034",
        "RF18\u{202F}5390\t0754 7034",
    ] {
        let r = CreditorReference::parse(brut).unwrap_or_else(|e| panic!("{brut} : {e:?}"));
        assert_eq!(r.as_str(), "RF18539007547034", "{brut}");
        assert_eq!(r.formatted(), "RF18 5390 0754 7034", "{brut}");
        assert_eq!(r.to_string(), "RF18539007547034");
    }
    let r: CreditorReference = "RF18539007547034".parse().unwrap();
    assert_eq!(r.as_str(), "RF18539007547034");
}

#[test]
fn t1_longueurs_extremes() {
    let courte = avec_controle("7");
    assert_eq!(courte.len(), 5);
    assert_eq!(CreditorReference::parse(&courte).unwrap().as_str(), courte);
    let longue = avec_controle("ABCDEFGHIJ0123456789Z");
    assert_eq!(longue.len(), 25);
    assert_eq!(CreditorReference::parse(&longue).unwrap().as_str(), longue);
}

// ---------------------------------------------------------------------------
// T2 — refus et raison
// ---------------------------------------------------------------------------

fn raison(brut: &str) -> &'static str {
    CreditorReference::parse(brut)
        .map(|r| panic!("{brut} accepté : {r}"))
        .unwrap_err()
        .as_str()
}

#[test]
fn t2_refus_et_raisons() {
    assert_eq!(raison("RF19539007547034"), "checksum");
    assert_eq!(raison("RF18"), "length");
    assert_eq!(raison(&format!("RF18{}", "1".repeat(22))), "length");
    assert_eq!(raison(""), "format");
    for f in [
        "RX18539007547034",
        "RF1A539007547034",
        "RF18É39007547034",
        "RF18-5390",
    ] {
        assert_eq!(raison(f), "format", "{f}");
    }
}

#[test]
fn t2_chiffres_de_controle_hors_de_02_a_98() {
    // `00` alias de 97, `01` alias de 98, `99` alias de 02 : le MOD-97 passe.
    for (alias, vrais) in [(0u32, 97u32), (1, 98), (99, 2)] {
        let corps = corps_de_controle(vrais);
        let r = format!("RF{alias:02}{corps}");
        assert_eq!(
            reste_mod97(&format!("{corps}{}", &r[..4])),
            Some(1),
            "{r} passe le MOD-97"
        );
        assert_eq!(raison(&r), "check_digits", "{r}");
    }
}

// ---------------------------------------------------------------------------
// T3 — un seul MOD-97
// ---------------------------------------------------------------------------

#[test]
fn t3_reste_mod97_connu() {
    // IBAN CH93 0076 2011 6238 5295 7 réarrangé : reste 1.
    assert_eq!(reste_mod97("00762011623852957CH93"), Some(1));
    assert_eq!(reste_mod97("539007547034RF18"), Some(1));
    assert_eq!(reste_mod97("539007547034RF19"), Some(2));
    assert_eq!(reste_mod97("53É9"), None);
    assert_eq!(reste_mod97("53-9"), None);
}

// ---------------------------------------------------------------------------
// T4 — trouver dans un texte
// ---------------------------------------------------------------------------

fn trouvees(texte: &str) -> Vec<String> {
    CreditorReference::trouver_dans(texte)
        .into_iter()
        .map(|r| r.as_str().to_string())
        .collect()
}

#[test]
fn t4_trouver_dans() {
    let a = "RF18539007547034";
    let b = avec_controle("1234567");
    assert_eq!(
        trouvees("Référence RF18 5390 0754 7034 Montant"),
        vec![a.to_string()]
    );
    assert_eq!(
        trouvees(&format!("{a} puis {b}")),
        vec![a.to_string(), b.clone()]
    );
    assert_eq!(trouvees(&format!("{a} et {a}")), vec![a.to_string()]);
    assert!(trouvees("PERFRF18539007547034").is_empty());
    assert!(trouvees("RF18 5390\n0754 7034").is_empty());
    assert_eq!(trouvees("rf18 5390 0754 7034"), vec![a.to_string()]);
    assert!(trouvees("RFC 1234").is_empty());
    assert!(trouvees("RF19 5390 0754 7034").is_empty());
    assert!(trouvees("RF18539007547034CHF").is_empty());
    // Deux blancs séparent deux groupes : la lecture s'arrête.
    assert!(trouvees("RF18 5390  0754 7034").is_empty());
}

#[test]
fn t4_candidats_imbriques_tous_rendus() {
    // Un groupe de chiffres qui, concaténé, valide aussi.
    let a = "RF18539007547034";
    let suite = (1000u32..10_000)
        .map(|n| n.to_string())
        .find(|g| CreditorReference::parse(&format!("{a}{g}")).is_ok())
        .expect("un groupe qui prolonge la référence");
    let texte = format!("RF18 5390 0754 7034 {suite} CHF");
    assert_eq!(trouvees(&texte), vec![a.to_string(), format!("{a}{suite}")]);
}

#[test]
fn t4_deux_references_collees_sur_une_ligne() {
    // Revue de code P1, L3 : la seconde référence, imprimée par groupes juste
    // après la première, est lue comme groupes de la première ; elle doit
    // être essayée à son tour, et les deux rendues.
    let a = "RF18539007547034";
    let b = CreditorReference::parse(&avec_controle("1234567")).unwrap();
    let texte = format!("RF18 5390 0754 7034 {}", b.formatted());
    assert_eq!(
        trouvees(&texte),
        vec![a.to_string(), b.as_str().to_string()]
    );
}

#[test]
fn t4_groupe_au_dela_de_25_non_lu() {
    // 16 + 4 = 20, puis un groupe de 6 porterait à 26 : non lu, la référence
    // de 16 caractères reste trouvée.
    assert_eq!(
        trouvees("RF18 5390 0754 7034 1234 567890"),
        vec!["RF18539007547034".to_string()]
    );
}
