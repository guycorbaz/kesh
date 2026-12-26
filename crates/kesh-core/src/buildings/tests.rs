//! Story 80-4a (AC-6) — les règles de saisie d'un immeuble et d'un objet.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;

fn objet(
    label: &str,
    usage: Option<&str>,
    floor_area: Option<Decimal>,
    volume: Option<Decimal>,
) -> Result<BuildingUnitFields, BuildingRuleError> {
    BuildingUnitFields::new(label, usage, None, floor_area, volume)
}

const LIBELLE: BuildingRuleError = BuildingRuleError::Unit { field: "label" };

#[test]
fn nom_vide_ou_blanc_refuse() {
    for nom in ["", "   ", "\t\n", "\u{a0}"] {
        let e = BuildingFields::new(nom, None).unwrap_err();
        assert_eq!(
            (e.code(), e.field()),
            ("BUILDING_FIELD_INVALID", "name"),
            "{nom:?}"
        );
        assert_eq!(objet(nom, None, None, None), Err(LIBELLE), "{nom:?}");
    }
    assert_eq!(LIBELLE.code(), "BUILDING_UNIT_FIELD_INVALID");
}

/// Un nom qui ne montre rien à l'écran est refusé, même si `trim` le garde.
#[test]
fn nom_de_seuls_caracteres_invisibles_refuse() {
    for nom in [
        "\u{200b}",
        "\u{feff}",
        "\u{2060}\u{ad}",
        " \u{200b} \u{200b} ",
    ] {
        assert_eq!(
            BuildingFields::new(nom, None).unwrap_err().field(),
            "name",
            "{nom:?}"
        );
        assert_eq!(objet(nom, None, None, None), Err(LIBELLE), "{nom:?}");
    }
    // Un seul caractère visible suffit.
    assert!(BuildingFields::new("\u{200b}A", None).is_ok());
}

#[test]
fn nom_de_151_caracteres_refuse_150_accepte() {
    // Des caractères, non des octets ; les blancs de bord ne comptent pas.
    let juste = "é".repeat(150);
    let long = "é".repeat(151);
    assert_eq!(
        BuildingFields::new(&format!("  {juste} "), None)
            .unwrap()
            .name,
        juste
    );
    assert!(BuildingFields::new(&long, None).is_err());
    assert_eq!(objet(&juste, None, None, None).unwrap().label, juste);
    assert_eq!(objet(&long, None, None, None), Err(LIBELLE));
}

#[test]
fn textes_facultatifs_vides_absents_et_bornes_a_500() {
    let juste = "a".repeat(500);
    let long = "a".repeat(501);
    let adresse = |a| BuildingFields::new("Lac", a).map(|b| b.address);
    let description = |d| BuildingUnitFields::new("A1", None, d, None, None).map(|u| u.description);
    assert_eq!(adresse(Some("  ")), Ok(None));
    assert_eq!(adresse(Some(" Rue 1 ")), Ok(Some("Rue 1".into())));
    assert_eq!(adresse(Some(&juste)), Ok(Some(juste.clone())));
    assert_eq!(adresse(Some(&long)).unwrap_err().field(), "address");
    assert_eq!(description(Some("")), Ok(None));
    assert_eq!(description(Some(&juste)), Ok(Some(juste.clone())));
    assert_eq!(description(Some(&long)).unwrap_err().field(), "description");
}

#[test]
fn surface_nulle_negative_ou_a_trois_decimales_refusee() {
    for v in [dec!(0), dec!(-1), dec!(85.505), dec!(10000000)] {
        assert_eq!(
            objet("A1", None, Some(v), None),
            Err(BuildingRuleError::Unit { field: "floorArea" }),
            "{v}"
        );
    }
    // `85.500` vaut deux décimales au plus ; la borne est comprise.
    for v in [dec!(0.01), dec!(85.500), dec!(9999999.99)] {
        assert!(objet("A1", None, Some(v), None).is_ok(), "{v}");
    }
}

#[test]
fn volume_hors_bornes_refuse() {
    for v in [dec!(0), dec!(-0.01), dec!(1.001), dec!(100000000)] {
        assert_eq!(
            objet("A1", None, None, Some(v)),
            Err(BuildingRuleError::Unit { field: "volume" }),
            "{v}"
        );
    }
    for v in [dec!(0.01), dec!(10000000), dec!(99999999.99)] {
        assert!(objet("A1", None, None, Some(v)).is_ok(), "{v}");
    }
}

#[test]
fn usage_inconnu_refuse() {
    for u in ["", "Dwelling", "logement", "dwelling "] {
        assert_eq!(
            objet("A1", Some(u), None, None),
            Err(BuildingRuleError::Unit { field: "usage" }),
            "{u:?}"
        );
    }
    for u in ["dwelling", "commercial", "annex", "other"] {
        assert_eq!(objet("A1", Some(u), None, None).unwrap().usage.as_str(), u);
    }
    assert_eq!(
        objet("A1", None, None, None).unwrap().usage,
        UnitUsage::Dwelling
    );
}
