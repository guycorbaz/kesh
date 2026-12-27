//! L'ensemble des **blancs d'une saisie de facture fournisseur** — coordonnées de
//! paiement (Story 30-2b, AC12-bis) et numéro de facture du fournisseur (Story
//! 48-12a, #975) — et ses normalisations : **une seule définition** côté serveur.
//!
//! L'ensemble est : les caractères `White_Space` d'Unicode (`char::is_whitespace`
//! — espace, tabulation, U+00A0, U+202F, U+0085… compris), plus U+200B (espace de
//! largeur nulle) et U+FEFF (BOM). `kesh-api` l'importe (validation des
//! coordonnées de paiement), `kesh-db` s'en sert (comparaison des numéros de
//! facture du refus de doublon) ; ni l'un ni l'autre n'en porte de copie. La
//! comparaison des numéros retire **davantage** que cet ensemble : tout invisible
//! ([`normalize_supplier_invoice_number`], #1415).
//!
//! ⚠️ **Ce n'est pas [`crate::text::is_invisible`].** Ce dernier est plus large
//! (caractères de contrôle, U+00AD, U+200C à U+200F, U+2060 à U+2064) et sert à
//! un autre usage : dire qu'une valeur ne *marque* rien à l'écran (nom de
//! contact, champ obligatoire vide). Ici, l'ensemble est **écrit** par l'AC12-bis
//! et tenu à l'identique côté écran (`normalizeIban`,
//! `frontend/src/lib/shared/utils/iban.ts`) : un test de chaque côté porte les
//! mêmes sept caractères (U+0020, U+0009, U+00A0, U+202F, U+0085, U+200B,
//! U+FEFF). Aucun troisième sens de « blanc » ne doit naître : un besoin neuf
//! choisit l'un des deux, en le nommant.

use unicode_normalization::UnicodeNormalization;
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

use crate::text::{is_hidden_format, is_invisible};

/// Un caractère de l'ensemble des blancs de l'AC12-bis : `White_Space` d'Unicode,
/// plus U+200B et U+FEFF.
pub fn is_payment_blank(c: char) -> bool {
    c.is_whitespace() || c == '\u{200B}' || c == '\u{FEFF}'
}

/// Retire d'une coordonnée de paiement **tous** les blancs de l'ensemble
/// ([`is_payment_blank`]), où qu'ils soient.
///
/// `Iban::new` n'ôte que l'espace ASCII et refuse tout non-ASCII : sans cette
/// normalisation, un IBAN collé depuis un PDF (avec des insécables) serait
/// refusé.
pub fn normalize_payment_field(raw: &str) -> String {
    raw.chars().filter(|c| !is_payment_blank(*c)).collect()
}

/// Un caractère qui ne distingue pas deux numéros de facture (#1415).
fn is_invisible_in_number(c: char) -> bool {
    let sans_sens_convenu = matches!(
        c.general_category(),
        GeneralCategory::PrivateUse | GeneralCategory::Unassigned
    );
    !sans_sens_convenu && (is_invisible(c) || is_hidden_format(c))
}

/// Le signe ordinaire d'un signe pleine chasse (U+FF01 à U+FF5E) ou d'un tiret
/// typographique (#1416) ; tout autre caractère tel quel.
fn ordinary_form(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
        _ => c,
    }
}

/// La forme **comparable** d'un numéro de facture du fournisseur (Story 48-12a,
/// D2) : blancs et caractères invisibles retirés, signes pleine chasse et tirets
/// typographiques ramenés à leur forme ordinaire, accents composés (NFC), puis
/// `to_lowercase()`. L'ordre compte : un invisible ou une lettre pleine chasse
/// devant un accent empêcherait de le composer. Rend
/// `None` quand rien ne reste — un numéro vide, fait de blancs ou d'invisibles
/// vaut **absent**.
///
/// Un invisible est ce que retiennent [`is_invisible`] et [`is_hidden_format`]
/// (#1415), **sauf l'usage privé et le non attribué** : un PDF à la police mal
/// encodée se copie en usage privé, un caractère différent par chiffre, et les
/// retirer confondrait deux vraies factures. Le refus étant sans appel, le doute
/// ne rapproche pas. Pour la même raison, **pas de NFKC** (#1416) : « A² » n'est
/// pas « A2 ».
///
/// `"FA 2026-1"`, `"fa2026-1"`, `"FA\u{A0}2026-1"` et `" FA2026-1\u{200B}"` ont
/// la même forme comparable, `"fa2026-1"`.
pub fn normalize_supplier_invoice_number(raw: Option<&str>) -> Option<String> {
    let normalized = raw?
        .chars()
        .filter(|c| !is_invisible_in_number(*c))
        .map(ordinary_form)
        .nfc()
        .collect::<String>()
        .to_lowercase();
    (!normalized.is_empty()).then_some(normalized)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les sept blancs de l'ensemble écrit, par points de code (un caractère
    /// invisible littéral pourrait disparaître sous un formateur) — la même liste
    /// que `iban.test.ts` côté écran.
    const SEPT_BLANCS: [char; 7] = [
        '\u{0020}', '\u{0009}', '\u{00A0}', '\u{202F}', '\u{0085}', '\u{200B}', '\u{FEFF}',
    ];

    #[test]
    fn les_sept_blancs_de_l_ensemble_ecrit() {
        for b in SEPT_BLANCS {
            assert!(is_payment_blank(b), "U+{:04X} doit être un blanc", b as u32);
            assert_eq!(
                normalize_payment_field(&format!("{b}CH93{b}0076{b}")),
                "CH930076",
                "U+{:04X} doit être retiré",
                b as u32
            );
        }
    }

    #[test]
    fn hors_de_l_ensemble_rien_n_est_retire() {
        // U+00AD et U+2060 sont « invisibles » pour `text::is_invisible`, pas des
        // blancs ici : l'écart entre les deux notions est voulu.
        for c in ['a', '-', '\u{00AD}', '\u{2060}', '\u{200C}'] {
            assert!(!is_payment_blank(c), "U+{:04X}", c as u32);
        }
    }

    #[test]
    fn numeros_egaux_apres_normalisation() {
        let attendu = Some("fa2026-1".to_string());
        for raw in [
            "FA 2026-1",
            "fa2026-1",
            "FA\u{A0}2026-1",
            " FA2026-1\u{200B}",
            "\u{FEFF}Fa\u{202F}2026-1\u{0085}",
        ] {
            assert_eq!(
                normalize_supplier_invoice_number(Some(raw)),
                attendu,
                "{raw:?}"
            );
        }
        for b in SEPT_BLANCS {
            assert_eq!(
                normalize_supplier_invoice_number(Some(&format!("FA{b}2026-1"))),
                attendu,
                "U+{:04X}",
                b as u32
            );
        }
    }

    /// #1415 — un signe par famille d'invisibles : les quatre de l'issue, puis les
    /// marques de direction, les isolats, et les invisibles isolés des listes.
    const INVISIBLES_D_UN_NUMERO: [char; 11] = [
        '\u{00AD}', '\u{2060}', '\u{200C}', '\u{200D}', '\u{202A}', '\u{202E}', '\u{2066}',
        '\u{2069}', '\u{180E}', '\u{034F}', '\u{3164}',
    ];

    /// #1415 — un invisible collé depuis un PDF ne distingue pas deux numéros.
    #[test]
    fn un_invisible_ne_distingue_pas_deux_numeros_1415() {
        for c in INVISIBLES_D_UN_NUMERO {
            assert_eq!(
                normalize_supplier_invoice_number(Some(&format!("FA{c}2026-1"))),
                Some("fa2026-1".to_string()),
                "U+{:04X}",
                c as u32
            );
            assert_eq!(
                normalize_supplier_invoice_number(Some(&c.to_string())),
                None,
                "U+{:04X} seul vaut « sans numéro »",
                c as u32
            );
        }
    }

    /// #1415, contre-preuve — un PDF dont la police est mal encodée se copie en
    /// caractères d'usage privé, un par chiffre : les retirer ferait de deux
    /// factures un faux doublon, refusé sans appel. Ils restent, seuls compris.
    #[test]
    fn l_usage_prive_et_le_non_attribue_restent_distincts_1415() {
        for (a, b) in [
            ("FA-\u{F031}", "FA-\u{F032}"),
            ("\u{F031}\u{F032}", "\u{F031}\u{F033}"),
            ("FA-\u{0378}", "FA-\u{0379}"),
        ] {
            assert_ne!(
                normalize_supplier_invoice_number(Some(a)),
                normalize_supplier_invoice_number(Some(b)),
                "{a:?} et {b:?}"
            );
        }
        assert_eq!(
            normalize_supplier_invoice_number(Some("\u{F031}\u{F032}")),
            Some("\u{F031}\u{F032}".to_string()),
            "un numéro d'usage privé n'est pas « sans numéro »"
        );
    }

    /// #1416 — un tiret typographique, un signe pleine chasse ou un accent
    /// décomposé n'y changent rien, seuls ou derrière un invisible.
    #[test]
    fn tirets_pleine_chasse_et_accents_rapproches_1416() {
        for (raw, attendu) in [
            ("FA\u{2010}12", "fa-12"),
            ("FA\u{2011}12", "fa-12"),
            ("FA\u{2012}12", "fa-12"),
            ("FA\u{2013}12", "fa-12"),
            ("FA\u{2014}12", "fa-12"),
            ("FA\u{2015}12", "fa-12"),
            ("FA\u{2212}12", "fa-12"),
            ("ＦＡ－１２", "fa-12"),
            ("\u{FF01}\u{FF5E}", "!~"),
            ("\u{C9}1", "\u{E9}1"),
            ("E\u{301}1", "\u{E9}1"),
            // L'ordre : ni un invisible ni la pleine chasse n'empêchent de composer.
            ("E\u{200D}\u{301}1", "\u{E9}1"),
            ("\u{FF25}\u{301}1", "\u{E9}1"),
        ] {
            assert_eq!(
                normalize_supplier_invoice_number(Some(raw)).as_deref(),
                Some(attendu),
                "{raw:?}"
            );
        }
    }

    /// #1416, contre-preuves — pas de NFKC : un exposant, une ligature ou un
    /// chiffre encerclé distinguent toujours deux numéros.
    #[test]
    fn les_signes_de_compatibilite_restent_distincts_1416() {
        for (a, b) in [
            ("A\u{B2}", "A2"),
            ("\u{2116}1", "No1"),
            ("\u{FB01}1", "fi1"),
            ("\u{2460}", "1"),
            ("15-b", "15b"),
        ] {
            assert_ne!(
                normalize_supplier_invoice_number(Some(a)),
                normalize_supplier_invoice_number(Some(b)),
                "{a:?} et {b:?}"
            );
        }
    }

    #[test]
    fn numero_vide_ou_blanc_vaut_absent() {
        assert_eq!(normalize_supplier_invoice_number(None), None);
        assert_eq!(normalize_supplier_invoice_number(Some("")), None);
        let que_des_blancs: String = SEPT_BLANCS.iter().collect();
        assert_eq!(
            normalize_supplier_invoice_number(Some(&que_des_blancs)),
            None
        );
    }

    #[test]
    fn la_casse_est_ignoree_mais_pas_les_autres_signes() {
        // La casse (revue P1, A10 : sans majuscule, le test ne la tenait pas).
        assert_eq!(
            normalize_supplier_invoice_number(Some("Fa-1")),
            normalize_supplier_invoice_number(Some("fA-1"))
        );
        assert_eq!(
            normalize_supplier_invoice_number(Some("15")),
            normalize_supplier_invoice_number(Some(" 15 "))
        );
        assert_ne!(
            normalize_supplier_invoice_number(Some("15")),
            normalize_supplier_invoice_number(Some("15-b"))
        );
        // Les autres signes restent : « 15-b » n'est pas « 15b ».
        assert_ne!(
            normalize_supplier_invoice_number(Some("15-b")),
            normalize_supplier_invoice_number(Some("15b"))
        );
    }
}
