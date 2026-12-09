//! Le chiffre daté du formulaire de l'AFC (Story 81-1c, AC-9).
//!
//! Le chiffre d'une vente imposable (`TVA`, `TVARED`, `TVAHEB`) et de l'impôt
//! sur les acquisitions (codes `APSETR*`, côté de la dette) **change avec la
//! version du formulaire** : 302, 312, 342 et 382 jusqu'au 31 décembre 2023, 303,
//! 313, 343 et 383 depuis le 1er janvier 2024 (changement des taux). Kesh ne le
//! stocke donc pas sur le code (le `form_box` d'une vente imposable reste vide,
//! celui d'une acquisition porte le chiffre de sa déduction, Story 83-4a) : il le
//! **déduit** de la date de
//! l'opération par la table « genre et catégorie → chiffre » de chaque version,
//! [`VERSIONS_DES_CHIFFRES`].
//!
//! - La version se choisit par la **date de l'opération** (celle qui choisit le
//!   taux), non par la période déclarée (choix C-1c-4, question Q-1c-3).
//! - L'impôt sur les acquisitions a **un** chiffre par version, quelle que soit la
//!   catégorie du taux (le formulaire agrège les deux taux en une ligne ; choix
//!   C-1c-21).
//! - Chaque chiffre est une **constante nommée, à confirmer** contre le
//!   formulaire de l'AFC (question Q-1c-1) : une confirmation se fait ici, en un
//!   seul endroit.
//!
//! Sans I/O.

use chrono::NaiveDate;

use crate::accounting::vat_codes::VatCodeKind;

/// Vente au taux normal, formulaire 2018 (à confirmer, Q-1c-1).
pub const CHIFFRE_VENTE_NORMAL_2018: u16 = 302;
/// Vente au taux réduit, formulaire 2018 (à confirmer, Q-1c-1).
pub const CHIFFRE_VENTE_REDUIT_2018: u16 = 312;
/// Vente au taux spécial (hébergement), formulaire 2018 (à confirmer, Q-1c-1).
pub const CHIFFRE_VENTE_SPECIAL_2018: u16 = 342;
/// Impôt sur les acquisitions, toutes catégories, formulaire 2018 (à confirmer,
/// Q-1c-1 ; agrégé en une ligne, C-1c-21).
pub const CHIFFRE_ACQUISITION_2018: u16 = 382;

/// Vente au taux normal, formulaire 2024 (à confirmer, Q-1c-1).
pub const CHIFFRE_VENTE_NORMAL_2024: u16 = 303;
/// Vente au taux réduit, formulaire 2024 (à confirmer, Q-1c-1).
pub const CHIFFRE_VENTE_REDUIT_2024: u16 = 313;
/// Vente au taux spécial (hébergement), formulaire 2024 (à confirmer, Q-1c-1).
pub const CHIFFRE_VENTE_SPECIAL_2024: u16 = 343;
/// Impôt sur les acquisitions, toutes catégories, formulaire 2024 (à confirmer,
/// Q-1c-1 ; agrégé en une ligne, C-1c-21).
pub const CHIFFRE_ACQUISITION_2024: u16 = 383;

/// Une version du formulaire : sa période (début inclus, fin exclue, `None` pour
/// la courante) et ses chiffres dérivés.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionDesChiffres {
    /// Nom de la version (année de son entrée en vigueur).
    pub nom: &'static str,
    /// Premier jour, inclus (`AAAA-MM-JJ`).
    pub du: &'static str,
    /// Jour de fin, exclu (`AAAA-MM-JJ`) ; `None` pour la version courante.
    pub au: Option<&'static str>,
    /// Vente imposable au taux normal.
    pub vente_normal: u16,
    /// Vente imposable au taux réduit.
    pub vente_reduit: u16,
    /// Vente imposable au taux spécial.
    pub vente_special: u16,
    /// Impôt sur les acquisitions, toutes catégories.
    pub acquisition: u16,
}

impl VersionDesChiffres {
    /// Premier jour de la version.
    pub fn debut(&self) -> NaiveDate {
        jour(self.du)
    }

    /// Jour de fin (exclu), ou `None`.
    pub fn fin(&self) -> Option<NaiveDate> {
        self.au.map(jour)
    }

    /// `true` si la version couvre `date`.
    pub fn couvre(&self, date: NaiveDate) -> bool {
        self.debut() <= date && self.fin().is_none_or(|f| date < f)
    }

    /// Le chiffre d'une vente imposable de la catégorie, ou `None` pour une
    /// catégorie absente de la table (catégorie propre à la société).
    pub fn chiffre_de_vente(&self, categorie: &str) -> Option<u16> {
        match categorie {
            "normal" => Some(self.vente_normal),
            "reduced" => Some(self.vente_reduit),
            "special" => Some(self.vente_special),
            _ => None,
        }
    }

    /// Les chiffres dérivés de la version (ventes puis acquisition).
    pub fn chiffres(&self) -> [u16; 4] {
        [
            self.vente_normal,
            self.vente_reduit,
            self.vente_special,
            self.acquisition,
        ]
    }
}

fn jour(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .expect("date de VERSIONS_DES_CHIFFRES bien formée (test)")
}

/// Les versions du formulaire, dans l'ordre chronologique, sans trou ni
/// chevauchement (testé).
pub const VERSIONS_DES_CHIFFRES: &[VersionDesChiffres] = &[
    VersionDesChiffres {
        nom: "2018",
        du: "2018-01-01",
        au: Some("2024-01-01"),
        vente_normal: CHIFFRE_VENTE_NORMAL_2018,
        vente_reduit: CHIFFRE_VENTE_REDUIT_2018,
        vente_special: CHIFFRE_VENTE_SPECIAL_2018,
        acquisition: CHIFFRE_ACQUISITION_2018,
    },
    VersionDesChiffres {
        nom: "2024",
        du: "2024-01-01",
        au: None,
        vente_normal: CHIFFRE_VENTE_NORMAL_2024,
        vente_reduit: CHIFFRE_VENTE_REDUIT_2024,
        vente_special: CHIFFRE_VENTE_SPECIAL_2024,
        acquisition: CHIFFRE_ACQUISITION_2024,
    },
];

/// Les chiffres de vente d'une version **antérieure** qu'une version porte
/// encore, par nom de version (Story 83-1a, décision Q-1-8) : une diminution de
/// la contre-prestation d'une vente d'une période ancienne se déclare au chiffre
/// et au taux anciens tant que le formulaire en vigueur porte ce chiffre. **À
/// confirmer** contre le formulaire de l'AFC (une confirmation se fait ici).
pub const VENTES_ANCIENNES_PORTEES: &[(&str, &[u16])] = &[(
    "2024",
    &[
        CHIFFRE_VENTE_NORMAL_2018,
        CHIFFRE_VENTE_REDUIT_2018,
        CHIFFRE_VENTE_SPECIAL_2018,
    ],
)];

impl VersionDesChiffres {
    /// `true` si la version porte encore le chiffre de vente `chiffre` d'une
    /// version antérieure ([`VENTES_ANCIENNES_PORTEES`]).
    pub fn porte_la_vente_ancienne(&self, chiffre: u16) -> bool {
        VENTES_ANCIENNES_PORTEES
            .iter()
            .any(|(nom, chiffres)| *nom == self.nom && chiffres.contains(&chiffre))
    }
}

/// La version du formulaire qui couvre `date`, ou `None` avant la première.
pub fn version_a_la_date(date: NaiveDate) -> Option<&'static VersionDesChiffres> {
    VERSIONS_DES_CHIFFRES.iter().find(|v| v.couvre(date))
}

/// Le chiffre de **déduction** d'une acquisition (Story 83-4a, AC-11, C-4a-4) :
/// le `form_box` posé s'il appartient à `VatCodeKind::Acquisition.form_boxes()`
/// (400 ou 405) ; sinon — code antérieur sans chiffre, ou à chiffre hors règle
/// (l'ancien 383 posé par SQL) — la constante
/// [`CHIFFRE_PREALABLE_DES_ACQUISITIONS`](crate::accounting::vat_form::CHIFFRE_PREALABLE_DES_ACQUISITIONS)
/// de la Story 83-1a. `None` pour un autre genre. **Seule** écriture de la
/// règle : le formulaire, la proposition et la concordance la lisent.
pub fn chiffre_de_deduction(kind: VatCodeKind, form_box: Option<u16>) -> Option<u16> {
    (kind == VatCodeKind::Acquisition).then(|| {
        form_box
            .filter(|b| kind.form_boxes().contains(b))
            .unwrap_or(crate::accounting::vat_form::CHIFFRE_PREALABLE_DES_ACQUISITIONS)
    })
}

/// Le chiffre du formulaire d'un code à la date de l'opération (AC-9) :
///
/// - le `form_box` du code s'il est posé (chiffre **fixe**), à toute date —
///   **sauf pour une acquisition**, dont le `form_box` est le chiffre de sa
///   déduction ([`chiffre_de_deduction`], Story 83-4a) ;
/// - sinon, pour `sale`, le chiffre de la catégorie dans la version qui couvre
///   `date` ;
/// - sinon, pour `acquisition`, le chiffre de la version **quelle que soit la
///   catégorie** (C-1c-21) ;
/// - `None` pour une date antérieure à la première version, une vente sans
///   catégorie ou d'une catégorie absente de la table, un autre genre sans
///   chiffre.
pub fn chiffre_du_code(
    kind: VatCodeKind,
    form_box: Option<u16>,
    rate_category: Option<&str>,
    date: NaiveDate,
) -> Option<u16> {
    // Le `form_box` d'une acquisition est le chiffre de sa déduction, jamais
    // celui de sa dette (Story 83-4a, AC-11) : il est ignoré ici.
    if kind != VatCodeKind::Acquisition && form_box.is_some() {
        return form_box;
    }
    let version = version_a_la_date(date)?;
    match kind {
        VatCodeKind::Sale => version.chiffre_de_vente(rate_category?),
        VatCodeKind::Acquisition => Some(version.acquisition),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    #[test]
    fn bornes_des_versions() {
        let v = |date| chiffre_du_code(VatCodeKind::Sale, None, Some("normal"), date);
        assert_eq!(v(d(2017, 12, 31)), None);
        assert_eq!(v(d(2018, 1, 1)), Some(302));
        assert_eq!(v(d(2023, 12, 31)), Some(302));
        assert_eq!(v(d(2024, 1, 1)), Some(303));
        assert_eq!(v(d(2099, 6, 30)), Some(303));
    }

    #[test]
    fn chaque_categorie_de_vente() {
        for (cat, avant, apres) in [
            ("normal", 302, 303),
            ("reduced", 312, 313),
            ("special", 342, 343),
        ] {
            assert_eq!(
                chiffre_du_code(VatCodeKind::Sale, None, Some(cat), d(2020, 5, 1)),
                Some(avant)
            );
            assert_eq!(
                chiffre_du_code(VatCodeKind::Sale, None, Some(cat), d(2025, 5, 1)),
                Some(apres)
            );
        }
    }

    #[test]
    fn acquisition_quelle_que_soit_la_categorie() {
        // Story 83-4a (AC-11) : le `form_box` d'une acquisition (chiffre de sa
        // déduction) n'est jamais le chiffre de la dette.
        for fb in [None, Some(400), Some(405), Some(383)] {
            for cat in [Some("normal"), Some("reduced"), Some("luxe_maison"), None] {
                assert_eq!(
                    chiffre_du_code(VatCodeKind::Acquisition, fb, cat, d(2023, 6, 30)),
                    Some(382),
                    "{fb:?} {cat:?}"
                );
                assert_eq!(
                    chiffre_du_code(VatCodeKind::Acquisition, fb, cat, d(2024, 1, 1)),
                    Some(383),
                    "{fb:?} {cat:?}"
                );
            }
        }
    }

    /// Story 83-4a (AC-11) — le chiffre de déduction d'une acquisition : le
    /// `form_box` s'il est dans la règle (400, 405), sinon la constante de 83-1a ;
    /// `None` pour les autres genres.
    #[test]
    fn chiffre_de_deduction_d_une_acquisition() {
        use crate::accounting::vat_form::CHIFFRE_PREALABLE_DES_ACQUISITIONS as REPLI;
        let a = VatCodeKind::Acquisition;
        assert_eq!(chiffre_de_deduction(a, Some(405)), Some(405));
        assert_eq!(chiffre_de_deduction(a, Some(400)), Some(400));
        assert_eq!(chiffre_de_deduction(a, None), Some(REPLI));
        assert_eq!(chiffre_de_deduction(a, Some(383)), Some(REPLI));
        assert_eq!(chiffre_de_deduction(a, Some(410)), Some(REPLI));
        for kind in [
            VatCodeKind::Sale,
            VatCodeKind::Purchase,
            VatCodeKind::Outside,
            VatCodeKind::Correction,
        ] {
            assert_eq!(chiffre_de_deduction(kind, Some(400)), None, "{kind}");
        }
    }

    #[test]
    fn chiffre_fixe_rendu_tel_quel() {
        for date in [d(2010, 1, 1), d(2020, 1, 1), d(2030, 1, 1)] {
            assert_eq!(
                chiffre_du_code(VatCodeKind::Purchase, Some(405), Some("normal"), date),
                Some(405)
            );
            assert_eq!(
                chiffre_du_code(VatCodeKind::Sale, Some(220), None, date),
                Some(220)
            );
        }
    }

    #[test]
    fn sans_chiffre_derive() {
        let date = d(2025, 1, 1);
        assert_eq!(
            chiffre_du_code(VatCodeKind::Sale, None, Some("luxe_maison"), date),
            None
        );
        assert_eq!(chiffre_du_code(VatCodeKind::Sale, None, None, date), None);
        for kind in [
            VatCodeKind::Purchase,
            VatCodeKind::Outside,
            VatCodeKind::Correction,
        ] {
            assert_eq!(chiffre_du_code(kind, None, Some("normal"), date), None);
        }
    }

    #[test]
    fn versions_sans_trou_ni_chevauchement() {
        assert!(!VERSIONS_DES_CHIFFRES.is_empty());
        for paire in VERSIONS_DES_CHIFFRES.windows(2) {
            assert_eq!(paire[0].fin(), Some(paire[1].debut()), "{}", paire[0].nom);
            assert!(paire[0].debut() < paire[1].debut());
        }
        assert_eq!(VERSIONS_DES_CHIFFRES.last().unwrap().au, None);
        for v in VERSIONS_DES_CHIFFRES {
            if let Some(f) = v.fin() {
                assert!(v.debut() < f, "{}", v.nom);
            }
        }
    }

    /// Story 83-1a (Q-1-8) — la version 2024 porte les ventes de 2018, non
    /// l'inverse ; les noms de la table désignent des versions existantes.
    #[test]
    fn ventes_anciennes_portees() {
        let v2018 = version_a_la_date(d(2020, 1, 1)).unwrap();
        let v2024 = version_a_la_date(d(2025, 1, 1)).unwrap();
        for c in [302, 312, 342] {
            assert!(v2024.porte_la_vente_ancienne(c), "{c}");
            assert!(!v2018.porte_la_vente_ancienne(c), "{c}");
        }
        for c in [303, 313, 343, 382, 383, 200] {
            assert!(!v2024.porte_la_vente_ancienne(c), "{c}");
        }
        for (nom, chiffres) in VENTES_ANCIENNES_PORTEES {
            let v = VERSIONS_DES_CHIFFRES.iter().position(|v| v.nom == *nom);
            let v = v.unwrap_or_else(|| panic!("version {nom} inconnue"));
            // Les chiffres portés sont des ventes d'une version antérieure.
            for c in chiffres.iter() {
                assert!(
                    VERSIONS_DES_CHIFFRES[..v]
                        .iter()
                        .any(|a| a.chiffres()[..3].contains(c)),
                    "{c}"
                );
            }
        }
    }

    #[test]
    fn aucun_chiffre_derive_n_est_un_chiffre_fixe() {
        for v in VERSIONS_DES_CHIFFRES {
            for c in v.chiffres() {
                for kind in VatCodeKind::ALL {
                    assert!(
                        !kind.form_boxes().contains(&c),
                        "{c} ({}) est aussi un chiffre fixe de {kind}",
                        v.nom
                    );
                }
            }
        }
    }
}
