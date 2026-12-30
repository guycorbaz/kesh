//! Les constantes de droit de la TDFN et du taux forfaitaire, **en un seul endroit** (Story 86-1a,
//! choix C-0-6 de l'Epic 86).
//!
//! Chaque constante porte sa source (article, document de l'AFC), l'état lu et son unité. Celles
//! dont le point de droit n'est pas confirmé sont dites **à confirmer** dans leur documentation et
//! inscrites au registre [`CONSTANTES_A_CONFIRMER`] : la confirmation d'un point retire l'entrée du
//! registre et la mention de la documentation, ici seulement. `kesh-core` les lit (ou en dérive sa
//! forme en francs), sans second littéral.
//!
//! Les constantes que les stories suivantes ajoutent viennent ici : les chiffres du formulaire TDFN
//! depuis 2025 (86-5a1), la périodicité du taux forfaitaire (ex-86-6, epic de suite, qui ramènera
//! `PERIODICITES_TAUX_FORFAITAIRE` de `kesh-core` et [`crate::checks::PERIOD_MONTHS_FLAT_TAX_RATE`],
//! aujourd'hui divergentes, à une seule constante), les périodes et chiffres des corrections de
//! transition (ex-86-8, Epic 87).

/// Part du chiffre d'affaires imposable au-delà de laquelle une activité exige son propre taux de
/// la dette fiscale nette, en pour-cent entiers : 10 (art. 86 al. 1 OTVA, droit en vigueur dès
/// le 1er janvier 2025). Confirmée (décision Q-3-1 du décideur TVA).
pub const SEUIL_PART_ACTIVITE_PCT: u32 = 10;

/// Nombre de périodes fiscales consécutives sous le seuil [`SEUIL_PART_ACTIVITE_PCT`] après
/// lesquelles le taux propre d'une activité devient caduc : 3 — il l'est « au début de la
/// quatrième période » (art. 86 al. 4 OTVA, droit en vigueur dès le 1er janvier 2025). Unité :
/// **années civiles** — trois années civiles (la période fiscale est l'année civile, art. 34
/// al. 2 LTVA ; décision Q-3-3 du décideur TVA). Confirmée (décision Q-3-1 du décideur TVA).
pub const PERIODES_AVANT_CADUCITE: u32 = 3;

/// Seuil de chiffre d'affaires de la TDFN, en **centimes** : 502 400 000, soit 5 024 000 CHF
/// (art. 37 al. 1 LTVA).
///
/// État 2025 ; **à confirmer** pour 2026 (note de droit § 11.1).
pub const SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES: u64 = 502_400_000;

/// Seuil d'impôt de la TDFN, en **centimes** : 10 800 000, soit 108 000 CHF (art. 37 al. 1 LTVA).
///
/// État 2025 ; **à confirmer** pour 2026.
pub const SEUIL_TDFN_IMPOT_CENTIMES: u64 = 10_800_000;

/// Périodes complètes en méthode effective avant le passage à la TDFN : 3 (art. 37 al. 4 LTVA,
/// « trois ans » ; Info TVA 12 ch. 2.2.1, « trois périodes complètes »). Unité : périodes.
///
/// **À confirmer** (note de droit § 11.2 ; question Q-3-2).
pub const PERIODES_MIN_EFFECTIVE_AVANT_TDFN: u32 = 3;

/// Périodes complètes en TDFN avant le retour à l'effective : 1 (art. 37 al. 4 LTVA ; art. 81
/// al. 1 OTVA). Unité : périodes. Confirmée.
pub const PERIODES_MIN_TDFN_AVANT_EFFECTIVE: u32 = 1;

/// Périodes complètes au taux forfaitaire avant un changement : 1 (art. 98 al. 2 et 4 OTVA).
/// Unité : périodes. Confirmée.
pub const PERIODES_MIN_TAUX_FORFAITAIRE: u32 = 1;

/// Les chiffres du formulaire de décompte en **méthode simple** (TDFN et taux forfaitaire) depuis
/// 2025 que Kesh rend dans `figures`, dans l'ordre du formulaire (Story 86-5a1, AC-1) : 200, 205,
/// 220, 221, 225, 230, 235, 280, 289, 299, 415, 500, 510, 900, 910 — sans impôt préalable (ni 400,
/// 405, 410, 420 : la TDFN n'en déduit aucun, art. 37 LTVA). Le formulaire porte en outre le
/// chiffre 323 ([`CHIFFRE_PAR_ACTIVITE`]), 379 (= 299), 383 (impôt sur les acquisitions), 399
/// (total de l'impôt dû) et 479 (total du crédit d'impôt), que Kesh rend hors de `figures`, comme
/// en méthode effective. Unité : numéros de chiffre.
///
/// Confirmée : source le formulaire TDFN en ligne de l'AFC (spécimen « Prototype de décompte TVA en
/// ligne – Méthode des taux de la dette fiscale nette », trois pages) et eCH-0217 v2.0.0 (§ 5.3.6,
/// XSD `eCH-0217-2-0-0.xsd`) ; état lu le 2026-12-17.
pub const CHIFFRES_FORMULAIRE_SIMPLE: [u16; 15] = [
    200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 415, 500, 510, 900, 910,
];

/// Le chiffre de la ligne « Prestations » du formulaire TDFN (Story 86-5a1, AC-1) : une seule ligne
/// au formulaire (somme brute des chiffres d'affaires de toutes les activités, impôt, taux moyen),
/// que porte chez Kesh **chaque** ligne par activité (le détail que le portail saisit dans son
/// écran « Calcul »). Jamais écrit dans le XML, qui porte `activityID`. Unité : numéro de chiffre.
///
/// Confirmée : source le formulaire TDFN en ligne de l'AFC (même spécimen) ; état lu le 2026-12-17.
pub const CHIFFRE_PAR_ACTIVITE: u16 = 323;

/// Une diminution de la contre-prestation d'une activité (avoir, rabais, perte) est comptée au
/// chiffre 235 et déduite du chiffre de l'activité (`true`), plutôt que portée en négatif au
/// chiffre 200 (`false`) — décision Q-0-2 de l'Epic 86 (Story 86-5a1, AC-1). Unité : booléen.
///
/// **À confirmer** (note de droit § 11.5 : le 235 figure au formulaire TDFN, mais le report d'une
/// diminution d'activité n'y est pas établi) ; état lu le 2026-12-17.
pub const DIMINUTIONS_SIMPLE_AU_235: bool = true;

/// Une constante de droit dont le point n'est pas confirmé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstanteAConfirmer {
    /// Nom exact de la constante dans ce module.
    pub nom: &'static str,
    /// Sa valeur, dans l'unité de la constante (un tableau se rend par ses éléments joints par
    /// `", "`).
    pub valeur: &'static str,
    /// Sa source (article, document de l'AFC).
    pub source: &'static str,
    /// L'état lu, avec l'unité.
    pub etat: &'static str,
}

/// Les constantes **à confirmer** de ce module (conception § 11, risque 3) — une seule liste
/// vivante par constante (C-0-6) : les noms passés de `kesh-core` n'y figurent plus. La
/// confirmation d'un point de droit retire son entrée d'ici et la mention de sa documentation.
///
/// ⚠️ **Une valeur est aussi écrite en toutes lettres dans des textes**, qui ne lisent pas la
/// constante : une confirmation qui en change la valeur reprend aussi ces sites, dans les quatre
/// catalogues (`crates/kesh-i18n/locales/*/messages.ftl`), les replis de
/// `frontend/src/lib/features/vat-settings/vat-settings-labels.ts` et le manuel
/// (`docs/manual/fr/chapitres/utilisateur/tva.tex`, section *Régler la TVA de la société*) :
/// - `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` (« trois périodes ») :
///   `vat-settings-warning-net-tax-rate-too-early`, et la liste des exceptions du manuel.
pub const CONSTANTES_A_CONFIRMER: &[ConstanteAConfirmer] = &[
    ConstanteAConfirmer {
        nom: "SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES",
        valeur: "502400000",
        source: "art. 37 al. 1 LTVA",
        etat: "centimes ; 5 024 000 CHF ; état 2025, à confirmer pour 2026",
    },
    ConstanteAConfirmer {
        nom: "SEUIL_TDFN_IMPOT_CENTIMES",
        valeur: "10800000",
        source: "art. 37 al. 1 LTVA",
        etat: "centimes ; 108 000 CHF ; état 2025, à confirmer pour 2026",
    },
    ConstanteAConfirmer {
        nom: "PERIODES_MIN_EFFECTIVE_AVANT_TDFN",
        valeur: "3",
        source: "art. 37 al. 4 LTVA ; Info TVA 12 ch. 2.2.1",
        etat: "périodes complètes ; note de droit § 11.2",
    },
    ConstanteAConfirmer {
        nom: "DIMINUTIONS_SIMPLE_AU_235",
        valeur: "true",
        source: "décision Q-0-2 de l'Epic 86 ; formulaire TDFN en ligne de l'AFC",
        etat: "booléen ; note de droit § 11.5, état lu le 2026-12-17",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = include_str!("droit.rs");

    #[test]
    fn seuil_part_activite_pct() {
        assert_eq!(SEUIL_PART_ACTIVITE_PCT, 10);
    }

    #[test]
    fn periodes_avant_caducite() {
        assert_eq!(PERIODES_AVANT_CADUCITE, 3);
    }

    #[test]
    fn seuil_tdfn_chiffre_affaires_centimes() {
        assert_eq!(SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES, 502_400_000);
    }

    #[test]
    fn seuil_tdfn_impot_centimes() {
        assert_eq!(SEUIL_TDFN_IMPOT_CENTIMES, 10_800_000);
    }

    #[test]
    fn periodes_min_effective_avant_tdfn() {
        assert_eq!(PERIODES_MIN_EFFECTIVE_AVANT_TDFN, 3);
    }

    #[test]
    fn periodes_min_tdfn_avant_effective() {
        assert_eq!(PERIODES_MIN_TDFN_AVANT_EFFECTIVE, 1);
    }

    #[test]
    fn periodes_min_taux_forfaitaire() {
        assert_eq!(PERIODES_MIN_TAUX_FORFAITAIRE, 1);
    }

    // Story 86-5a1 (AC-1) — les trois constantes du formulaire en méthode simple.

    #[test]
    fn chiffres_formulaire_simple() {
        assert_eq!(
            CHIFFRES_FORMULAIRE_SIMPLE,
            [
                200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 415, 500, 510, 900, 910
            ]
        );
        assert!(CHIFFRES_FORMULAIRE_SIMPLE.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn chiffre_par_activite() {
        assert_eq!(CHIFFRE_PAR_ACTIVITE, 323);
        assert!(!CHIFFRES_FORMULAIRE_SIMPLE.contains(&CHIFFRE_PAR_ACTIVITE));
    }

    #[test]
    fn diminutions_simple_au_235() {
        assert_eq!(DIMINUTIONS_SIMPLE_AU_235.to_string(), "true");
    }

    /// Les vingt chiffres du spécimen du formulaire TDFN en ligne de l'AFC (« Prototype de
    /// décompte TVA en ligne – Méthode des taux de la dette fiscale nette », trois pages, lu le
    /// 2026-12-17) : `figures`, le chiffre par activité, et 379, 383, 399, 479 rendus à part.
    #[test]
    fn la_liste_du_formulaire_est_celle_du_specimen() {
        let mut tous: Vec<u16> = CHIFFRES_FORMULAIRE_SIMPLE.to_vec();
        tous.extend([CHIFFRE_PAR_ACTIVITE, 379, 383, 399, 479]);
        tous.sort_unstable();
        assert_eq!(
            tous,
            [
                200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 323, 379, 383, 399, 415, 479,
                500, 510, 900, 910
            ]
        );
    }

    /// La valeur, rendue comme le registre l'écrit, de chaque constante qu'il peut nommer. Une
    /// constante tableau se rend par ses éléments joints par `", "` (`[3, 12]` → `"3, 12"`).
    fn valeur_de(nom: &str) -> Option<String> {
        let v = match nom {
            "SEUIL_PART_ACTIVITE_PCT" => SEUIL_PART_ACTIVITE_PCT.to_string(),
            "PERIODES_AVANT_CADUCITE" => PERIODES_AVANT_CADUCITE.to_string(),
            "SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES" => {
                SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES.to_string()
            }
            "SEUIL_TDFN_IMPOT_CENTIMES" => SEUIL_TDFN_IMPOT_CENTIMES.to_string(),
            "PERIODES_MIN_EFFECTIVE_AVANT_TDFN" => PERIODES_MIN_EFFECTIVE_AVANT_TDFN.to_string(),
            "DIMINUTIONS_SIMPLE_AU_235" => DIMINUTIONS_SIMPLE_AU_235.to_string(),
            _ => return None,
        };
        Some(v)
    }

    /// Le bloc de doc contigu (`///`) qui précède la ligne `pos` du source.
    fn doc_contigue(pos: usize) -> String {
        let avant = &SOURCE[..pos];
        let mut lignes: Vec<&str> = Vec::new();
        for l in avant.lines().rev() {
            let t = l.trim_start();
            if t.starts_with("///") {
                lignes.push(t);
            } else if t.is_empty() && lignes.is_empty() {
                continue;
            } else {
                break;
            }
        }
        lignes.reverse();
        lignes.join("\n").to_lowercase()
    }

    #[test]
    fn le_registre_nomme_des_constantes_a_confirmer_de_ce_module() {
        assert_eq!(
            CONSTANTES_A_CONFIRMER
                .iter()
                .map(|c| c.nom)
                .collect::<Vec<_>>(),
            [
                "SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES",
                "SEUIL_TDFN_IMPOT_CENTIMES",
                "PERIODES_MIN_EFFECTIVE_AVANT_TDFN",
                "DIMINUTIONS_SIMPLE_AU_235",
            ]
        );
        for c in CONSTANTES_A_CONFIRMER {
            // Avec les deux-points : un préfixe d'un autre nom ne suffit pas.
            let pos = SOURCE
                .find(&format!("pub const {}:", c.nom))
                .unwrap_or_else(|| panic!("{} non déclarée", c.nom));
            assert!(
                doc_contigue(pos).contains("à confirmer"),
                "{} : la documentation ne dit pas « à confirmer »",
                c.nom
            );
            assert!(!c.source.is_empty() && !c.etat.is_empty(), "{}", c.nom);
        }
    }

    #[test]
    fn chaque_valeur_du_registre_est_celle_de_sa_constante() {
        for c in CONSTANTES_A_CONFIRMER {
            let v = valeur_de(c.nom)
                .unwrap_or_else(|| panic!("{} : aucune ligne dans la table du test", c.nom));
            assert_eq!(c.valeur, v, "{}", c.nom);
        }
    }

    #[test]
    fn aucune_constante_a_confirmer_n_echappe_au_registre() {
        let mut pos = 0;
        while let Some(i) = SOURCE[pos..].find("\npub const ") {
            let debut = pos + i + 1;
            let nom: String = SOURCE[debut + "pub const ".len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            // Le registre lui-même dit « à confirmer » sans désigner une constante.
            if nom != "CONSTANTES_A_CONFIRMER" && doc_contigue(debut).contains("à confirmer") {
                assert!(
                    CONSTANTES_A_CONFIRMER.iter().any(|c| c.nom == nom),
                    "{nom} est documentée « à confirmer » mais absente du registre"
                );
            }
            pos = debut;
        }
    }

    #[test]
    fn les_constantes_confirmees_ne_sont_pas_au_registre() {
        for nom in [
            "SEUIL_PART_ACTIVITE_PCT",
            "PERIODES_AVANT_CADUCITE",
            "PERIODES_MIN_TDFN_AVANT_EFFECTIVE",
            "PERIODES_MIN_TAUX_FORFAITAIRE",
            "CHIFFRES_FORMULAIRE_SIMPLE",
            "CHIFFRE_PAR_ACTIVITE",
        ] {
            assert!(!CONSTANTES_A_CONFIRMER.iter().any(|c| c.nom == nom));
            let pos = SOURCE.find(&format!("pub const {nom}:")).unwrap();
            let doc = doc_contigue(pos);
            assert!(
                doc.contains("confirmée") && !doc.contains("à confirmer"),
                "{nom}"
            );
        }
    }
}
