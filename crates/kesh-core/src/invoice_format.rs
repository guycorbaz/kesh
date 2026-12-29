//! Format de numérotation des factures (Story 5.2 — FR35).
//!
//! Helper pur (zéro I/O) pour rendre et valider les templates de numéro
//! de facture. Utilisé par [`kesh_db::repositories::invoices::validate_invoice`]
//! (rendu) et par les handlers `PUT /company/invoice-settings` (validation).
//!
//! # Placeholders supportés
//!
//! - `{YEAR}` : année du fiscal_year (i32).
//! - `{FY}` : nom littéral du fiscal_year (ex. « 2026 » ou « 2025/2026 »).
//! - `{SEQ}` : numéro séquentiel sans padding.
//! - `{SEQ:NN}` : numéro avec padding zéros. NN ∈ [1, 10].
//!
//! # Règles de validation (`validate_template`)
//!
//! - Caractères autorisés : lettres ASCII, chiffres, `- _ / . # : { }`, espace, tabulation.
//! - Longueur du template ≤ 64 octets.
//! - Au moins 1 placeholder reconnu présent.
//! - Pour chaque `{SEQ:NN}` : 1 ≤ NN ≤ 10.
//! - Longueur du rendu maximal ≤ 64 octets (pire cas : `max(NN, 19)` chiffres par compteur,
//!   les 19 chiffres d'un `i64`).
//! - Un compteur, `{SEQ}` ou `{SEQ:NN}` (Story 35-1, #932) — testé en dernier.

use std::fmt;

use crate::text::repli_de_la_base;

/// Longueur max du template, en **octets** (`template.len()`).
pub const MAX_TEMPLATE_LEN: usize = 64;
/// Longueur max du rendu final, en **octets** (`String::len`). La colonne `VARCHAR(64)`
/// compte des caractères : la borne est plus stricte, jamais plus lâche — un choix de
/// prudence (#1122), non une exigence de la QR-facture, dont le message est tronqué à
/// 140 caractères et la charge gardée à part.
pub const MAX_RENDERED_LEN: usize = 64;
/// Borne haute du padding `{SEQ:NN}`.
pub const MAX_SEQ_PADDING: u32 = 10;

/// Erreur de format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    Empty,
    TemplateTooLong(usize),
    IllegalCharacter(char),
    UnknownPlaceholder(String),
    InvalidSeqPadding(u32),
    /// Numéro séquentiel invalide (< 1). Review Q4 (pass 2) : variant
    /// dédié pour distinguer d'une erreur de padding.
    InvalidSeq(i64),
    NoPlaceholder,
    /// Le format de facture ou d'avoir n'a pas de compteur (`{SEQ}` ou
    /// `{SEQ:NN}`) : toutes les pièces d'un exercice y recevraient le même
    /// numéro (Story 35-1, #932, D1). Testé **en dernier** par
    /// [`validate_template`] : tout autre refus prime.
    NoSeq,
    /// Le nom de l'exercice porte une accolade, et le format le reprend
    /// (`{FY}`) : le numéro serait trompeur. Émis par [`render`] seulement
    /// (Story 35-1, #948 : distinct d'[`FormatError::IllegalCharacter`], qui vient
    /// du format lui-même).
    FiscalYearNameBrace(char),
    RenderedTooLong(usize),
    UnmatchedBrace,
    /// Le format n'a pas la forme d'un format de numérotation
    /// `<préfixe>{YEAR}<séparateur>{SEQ}` — cf. [`validate_numbering_template`].
    NotNumberingShape,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "Le format de numérotation est vide"),
            Self::TemplateTooLong(n) => write!(
                f,
                "Le format de numérotation dépasse {MAX_TEMPLATE_LEN} caractères (actuel : {n})"
            ),
            Self::IllegalCharacter(c) => {
                write!(f, "Caractère non autorisé dans le format : '{c}'")
            }
            Self::UnknownPlaceholder(p) => {
                write!(f, "Placeholder inconnu : {{{p}}}")
            }
            Self::InvalidSeqPadding(n) => write!(
                f,
                "Padding {{SEQ:{n}}} invalide — doit être entre 1 et {MAX_SEQ_PADDING}"
            ),
            Self::InvalidSeq(n) => write!(f, "Numéro séquentiel invalide : {n} (doit être ≥ 1)"),
            Self::NoPlaceholder => write!(
                f,
                "Le format doit contenir au moins un placeholder reconnu ({{YEAR}}, {{FY}}, {{SEQ}}, {{SEQ:NN}})"
            ),
            Self::NoSeq => write!(
                f,
                "Le format doit contenir un compteur ({{SEQ}} ou {{SEQ:NN}}) : sans lui, toutes les pièces d'un exercice auraient le même numéro"
            ),
            Self::FiscalYearNameBrace(c) => write!(
                f,
                "Le nom de l'exercice contient une accolade ('{c}'), que le format reprendrait dans le numéro"
            ),
            Self::RenderedTooLong(n) => write!(
                f,
                "Le format générerait un numéro de {n} octets (max {MAX_RENDERED_LEN})"
            ),
            Self::UnmatchedBrace => write!(f, "Accolade non appariée dans le format"),
            Self::NotNumberingShape => write!(
                f,
                "Le format doit s'écrire : un préfixe libre, {{YEAR}}, un séparateur sans chiffre, \
                 puis {{SEQ}} ou {{SEQ:NN}}, rien après (exemple : FF-{{YEAR}}-{{SEQ:03}})"
            ),
        }
    }
}

impl std::error::Error for FormatError {}

fn is_allowed_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            '-' | '_' | '/' | '.' | '#' | '{' | '}' | ':' | ' ' | '\t'
        )
}

/// Token intermédiaire parsé.
enum Token<'a> {
    Literal(&'a str),
    Year,
    Fy,
    Seq(Option<u32>),
}

fn parse(template: &str) -> Result<Vec<Token<'_>>, FormatError> {
    let bytes = template.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut literal_start = 0;

    while i < bytes.len() {
        let c = template[i..].chars().next().unwrap();
        if !is_allowed_char(c) {
            return Err(FormatError::IllegalCharacter(c));
        }
        if c == '{' {
            if literal_start < i {
                tokens.push(Token::Literal(&template[literal_start..i]));
            }
            // Chercher la '}' fermante.
            let close = template[i + 1..]
                .find('}')
                .ok_or(FormatError::UnmatchedBrace)?;
            let inner = &template[i + 1..i + 1 + close];
            let token = match inner {
                "YEAR" => Token::Year,
                "FY" => Token::Fy,
                "SEQ" => Token::Seq(None),
                s if s.starts_with("SEQ:") => {
                    let n_str = &s[4..];
                    let n: u32 = n_str
                        .parse()
                        .map_err(|_| FormatError::InvalidSeqPadding(0))?;
                    if !(1..=MAX_SEQ_PADDING).contains(&n) {
                        return Err(FormatError::InvalidSeqPadding(n));
                    }
                    Token::Seq(Some(n))
                }
                other => return Err(FormatError::UnknownPlaceholder(other.to_string())),
            };
            tokens.push(token);
            i += 1 + close + 1;
            literal_start = i;
        } else if c == '}' {
            return Err(FormatError::UnmatchedBrace);
        } else {
            i += c.len_utf8();
        }
    }

    if literal_start < bytes.len() {
        tokens.push(Token::Literal(&template[literal_start..]));
    }

    Ok(tokens)
}

/// Valide un format de numéro de **facture ou d'avoir** sans le rendre : les
/// règles de [`validate_template_rules`], puis le **compteur obligatoire**
/// (`{SEQ}` ou `{SEQ:NN}`, Story 35-1, #932, D1) — testé en dernier, si bien qu'un
/// [`FormatError::NoSeq`] dit que tout le reste est valide.
///
/// ⚠️ Un compteur ne suffit pas à rendre un numéro unique : il repart à chaque
/// exercice, et l'unicité vaut pour la société. Un format sans `{YEAR}` ni `{FY}`
/// (`FACT{SEQ}`) heurte l'unicité au deuxième exercice — refusé à l'usage
/// (`NUMBER_FORMAT_UNRENDERABLE`, cause `duplicate`), non ici (#1058).
pub fn validate_template(template: &str) -> Result<(), FormatError> {
    let tokens = validate_template_rules(template)?;
    if !tokens.iter().any(|t| matches!(t, Token::Seq(_))) {
        return Err(FormatError::NoSeq);
    }
    Ok(())
}

/// Juge un format **à l'enregistrement des réglages** (Story 35-1, #932, D2) :
/// [`validate_template`], sauf qu'un format **inchangé** (`template ==
/// stored`) sans compteur est toléré — un format enregistré avant la 0.17.7 ne
/// bloque pas l'enregistrement d'autre chose. Tout autre refus reste
/// inconditionnel.
pub fn validate_template_change(template: &str, stored: &str) -> Result<(), FormatError> {
    match validate_template(template) {
        Err(FormatError::NoSeq) if template == stored => Ok(()),
        other => other,
    }
}

/// Les règles communes aux formats de facture, d'avoir et de numéro interne :
/// non vide, ≤ 64 octets, caractères et placeholders reconnus, au moins un
/// placeholder, rendu au pire ≤ 64. Rend les jetons, pour les contrôles propres
/// à chaque format.
fn validate_template_rules(template: &str) -> Result<Vec<Token<'_>>, FormatError> {
    if template.trim().is_empty() {
        return Err(FormatError::Empty);
    }
    if template.len() > MAX_TEMPLATE_LEN {
        return Err(FormatError::TemplateTooLong(template.len()));
    }
    let tokens = parse(template)?;

    let mut has_placeholder = false;
    let mut worst_case_len = 0usize;
    for tok in &tokens {
        match tok {
            Token::Literal(s) => worst_case_len += s.len(),
            Token::Year => {
                has_placeholder = true;
                worst_case_len += 4; // année 4 chiffres max raisonnable
            }
            Token::Fy => {
                has_placeholder = true;
                // Nom fy peut être « 2025/2026 » → 9 chars ; on borne à 16 pour la vérif worst-case.
                worst_case_len += 16;
            }
            Token::Seq(None) => {
                has_placeholder = true;
                // seq est `i64` (BIGINT en DB, CHECK next_number ≥ 1). Worst case
                // i64::MAX = 19 chiffres. Review P2 : la borne précédente
                // (MAX_SEQ_PADDING=10) sous-estimait la taille maximale rendue.
                worst_case_len += 19;
            }
            Token::Seq(Some(n)) => {
                has_placeholder = true;
                // Le padding garantit au moins `n` chiffres, mais le numéro peut
                // dépasser `10^n - 1` → prendre max(n, 19) pour couvrir le worst
                // case i64 (review P2).
                worst_case_len += std::cmp::max(*n as usize, 19);
            }
        }
    }

    if !has_placeholder {
        return Err(FormatError::NoPlaceholder);
    }
    if worst_case_len > MAX_RENDERED_LEN {
        return Err(FormatError::RenderedTooLong(worst_case_len));
    }
    Ok(tokens)
}

/// Valide un **format de numérotation interne** (Story 33-1a, #926 ; C-e331-16) :
/// [`validate_template`], puis la forme `<préfixe>{YEAR}<séparateur>{SEQ}` ou
/// `{SEQ:NN}` — un seul `{YEAR}` suivi d'un seul compteur, préfixe libre (vide
/// admis), séparateur non vide et sans chiffre, rien après le compteur, aucun
/// `{FY}`, ni blanc en tête ni tabulation : invisibles sur le papier, ils rendraient
/// un numéro impossible à recopier.
///
/// Cette forme est ce qui rend un numéro **injectif**, pour une année écrite sur
/// quatre chiffres : le rang est la suite de chiffres finale, le séparateur ce qui
/// la précède sans chiffre, l'année les quatre chiffres d'avant. Deux formats ne
/// rendent donc la même chaîne que pour la même année et le même rang, si bien
/// qu'un changement de format ne fait revenir aucun numéro. Les formats client et
/// avoir gardent [`validate_template`].
///
/// Story 35-1 : elle part des règles communes, **sans** le compteur obligatoire
/// de [`validate_template`] — sa forme l'exige déjà, et un format sans compteur
/// garde ici son refus de forme ([`FormatError::NotNumberingShape`]).
pub fn validate_numbering_template(template: &str) -> Result<(), FormatError> {
    let tokens = validate_template_rules(template)?;
    if template.starts_with(char::is_whitespace) || template.contains('\t') {
        return Err(FormatError::NotNumberingShape);
    }
    let sans_prefixe = match tokens.as_slice() {
        [Token::Literal(_), reste @ ..] => reste,
        tous => tous,
    };
    match sans_prefixe {
        [Token::Year, Token::Literal(separateur), Token::Seq(_)]
            if !separateur.chars().any(|c| c.is_ascii_digit()) =>
        {
            Ok(())
        }
        _ => Err(FormatError::NotNumberingShape),
    }
}

/// Le numéro sans ses blancs de bord ; vide ou blanc, il vaut absent (règle de K8,
/// `closing_checks`). ⚠️ Trois définitions du blanc, non un miroir : `str::trim` retire
/// tout `White_Space` Unicode, `TRIM` de MariaDB l'espace ASCII seule, `trim` de
/// JavaScript le `White_Space` et U+FEFF. Elles ne s'écartent que sur un numéro saisi
/// avec une tabulation, un saut de ligne, une espace insécable ou un BOM.
fn non_blank(numero: Option<&str>) -> Option<&str> {
    numero.map(str::trim).filter(|n| !n.is_empty())
}

/// La forme **courte** du libellé d'une facture fournisseur, celle qui la nomme
/// dans une phrase : le numéro interne, à défaut celui du fournisseur. Un numéro
/// vide ou blanc vaut absent ; `None` si aucun des deux n'existe, à l'appelant de
/// dire `#<id>` (Story 33-1a, #926 ; C-e331-20).
pub fn supplier_invoice_short_label(
    interne: Option<&str>,
    fournisseur: Option<&str>,
) -> Option<String> {
    non_blank(interne)
        .or(non_blank(fournisseur))
        .map(str::to_string)
}

/// La forme **longue** du libellé d'une facture fournisseur, celle qui sert à
/// reconnaître la pièce : `FF-2026-001 (ABC-123)`, le numéro interne seul si le
/// fournisseur n'en a pas donné, celui du fournisseur seul si la facture n'a pas de
/// numéro interne. Un numéro vide ou blanc vaut absent ; `None` si aucun des deux
/// n'existe, à l'appelant de dire `#<id>` (Story 33-1a, #926 ; C-e331-10).
pub fn supplier_invoice_long_label(
    interne: Option<&str>,
    fournisseur: Option<&str>,
) -> Option<String> {
    match (non_blank(interne), non_blank(fournisseur)) {
        (Some(i), Some(f)) => Some(format!("{i} ({f})")),
        (Some(n), None) | (None, Some(n)) => Some(n.to_string()),
        (None, None) => None,
    }
}

/// Rend un template avec les valeurs données.
///
/// N'appelle **pas** [`validate_template`] : un format enregistré sans compteur
/// (toléré par [`validate_template_change`], Story 35-1) se rend tel quel. Erreurs
/// possibles, que `kesh-db` (`NumberFormatCause::from_render_error`) convertit en
/// refus typé ou en invariant :
/// - [`FormatError::InvalidSeq`] : `seq` < 1 (interdit par la base) ;
/// - les erreurs de `parse` (accolade isolée, placeholder inconnu, caractère
///   interdit, padding invalide) : un format posé hors de la route ;
/// - [`FormatError::FiscalYearNameBrace`] : le nom de l'exercice porte une
///   accolade et le format le reprend (`{FY}`) ;
/// - [`FormatError::RenderedTooLong`] : le rendu dépasse
///   [`MAX_RENDERED_LEN`] **octets** — borne en octets, non en caractères, par
///   prudence (C-e351-7) : plus stricte que la colonne `VARCHAR(64)`, qui compte des
///   caractères, jamais plus lâche. Ce n'est pas la QR-facture qui l'impose : son
///   message non structuré est tronqué à 140 caractères et sa charge est gardée
///   par un contrôle à part. Un nom d'exercice à lettres accentuées (deux octets),
///   « – » ou « € » (trois) l'atteint avant 64 caractères.
pub fn render(template: &str, year: i32, fy_name: &str, seq: i64) -> Result<String, FormatError> {
    // Review P14 : DB CHECK `next_number >= 1` devrait garantir seq ≥ 1,
    // mais défense en profondeur si un caller contourne le repository.
    if seq < 1 {
        return Err(FormatError::InvalidSeq(seq));
    }
    let tokens = parse(template)?;
    // Review Q2 (pass 2) : fy.name est admin-controlled à la création de
    // l'exercice. Un nom contenant '{' ou '}' pourrait produire un numéro
    // visuellement trompeur. Refuser côté render (défense en profondeur).
    // Story 35-1 (#948, C-e351-2) : seulement si le format reprend le nom
    // (`{FY}`) — sinon le nom n'entre pas dans le numéro, et un exercice à
    // accolade bloquait toute validation, au format par défaut compris.
    if tokens.iter().any(|t| matches!(t, Token::Fy))
        && let Some(c) = fy_name.chars().find(|c| *c == '{' || *c == '}')
    {
        return Err(FormatError::FiscalYearNameBrace(c));
    }
    let seq_str = seq.to_string();

    let mut out = String::with_capacity(template.len() + 16);
    for tok in tokens {
        match tok {
            Token::Literal(s) => out.push_str(s),
            Token::Year => out.push_str(&year.to_string()),
            Token::Fy => out.push_str(fy_name),
            Token::Seq(None) => out.push_str(&seq_str),
            Token::Seq(Some(n)) => {
                let width = n as usize;
                if seq_str.len() < width {
                    out.push_str(&"0".repeat(width - seq_str.len()));
                }
                out.push_str(&seq_str);
            }
        }
    }

    // ⚠️ Octets (`String::len`), délibérément : cf. le doc-comment (C-e351-7).
    if out.len() > MAX_RENDERED_LEN {
        return Err(FormatError::RenderedTooLong(out.len()));
    }
    Ok(out)
}

/// Le format rend-il `number`, pour cet exercice, au rang `next_seq` ou à un rang
/// plus grand (Story 115-3b) ? Alors Kesh l'attribuera un jour.
///
/// Les chiffres qui suivent le début du numéro donnent un rang candidat, à chaque
/// longueur possible (`{SEQ}{YEAR}`) ; le format rendu avec ce rang tranche. Un
/// format sans compteur (toléré, [`validate_template_change`]) se compare tel quel.
/// La casse, les accents et l'espace final ne comptent pas, comme pour la base
/// ([`repli_de_la_base`]). Un format
/// illisible, ou un rendu refusé, ne donnera aucun numéro : `false`.
pub fn renders_from(template: &str, year: i32, fy_name: &str, next_seq: i64, number: &str) -> bool {
    let number = repli_de_la_base(number);
    let rend = |seq: i64| {
        render(template, year, fy_name, seq)
            .is_ok_and(|r| repli_de_la_base(r.trim_end_matches(' ')) == number)
    };
    let Ok(tokens) = parse(template) else {
        return false;
    };
    let mut avant_le_compteur = 0usize;
    let mut compteur = false;
    for tok in &tokens {
        avant_le_compteur += match tok {
            Token::Literal(s) => s.chars().count(),
            Token::Year => year.to_string().chars().count(),
            Token::Fy => repli_de_la_base(fy_name).chars().count(),
            Token::Seq(_) => {
                compteur = true;
                break;
            }
        };
    }
    if !compteur {
        return rend(next_seq.max(1));
    }
    let chiffres: String = number
        .chars()
        .skip(avant_le_compteur)
        .take_while(char::is_ascii_digit)
        .collect();
    (1..=chiffres.len()).any(|n| {
        chiffres[..n]
            .parse::<i64>()
            .is_ok_and(|seq| seq >= next_seq.max(1) && rend(seq))
    })
}

/// Rend le template de libellé d'écriture comptable.
///
/// Placeholders : `{YEAR}`, `{INVOICE_NUMBER}`, `{CONTACT_NAME}`.
/// Longueur max 128 (aligne `company_invoice_settings.journal_entry_description_template`).
pub fn render_journal_entry_description(
    template: &str,
    year: i32,
    invoice_number: &str,
    contact_name: &str,
) -> String {
    template
        .replace("{YEAR}", &year.to_string())
        .replace("{INVOICE_NUMBER}", invoice_number)
        .replace("{CONTACT_NAME}", contact_name)
}

/// Valide un template de libellé (longueur + présence d'au moins 1
/// placeholder reconnu + pas de `{...}` inconnu).
pub fn validate_description_template(template: &str) -> Result<(), FormatError> {
    const MAX: usize = 128;
    if template.trim().is_empty() {
        return Err(FormatError::Empty);
    }
    // Review P17 : longueur en caractères (pas bytes) pour gérer l'UTF-8.
    let char_count = template.chars().count();
    if char_count > MAX {
        return Err(FormatError::TemplateTooLong(char_count));
    }
    // Review P11 : rejeter les caractères de contrôle (< 0x20 hors tab).
    for c in template.chars() {
        let cp = c as u32;
        if cp < 0x20 && cp != 0x09 {
            return Err(FormatError::IllegalCharacter(c));
        }
    }

    // Vérifier que toutes les accolades forment des placeholders connus.
    let mut i = 0;
    let bytes = template.as_bytes();
    let mut has_placeholder = false;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let close = template[i + 1..]
                .find('}')
                .ok_or(FormatError::UnmatchedBrace)?;
            let inner = &template[i + 1..i + 1 + close];
            match inner {
                "YEAR" | "INVOICE_NUMBER" | "CONTACT_NAME" => has_placeholder = true,
                other => return Err(FormatError::UnknownPlaceholder(other.to_string())),
            }
            i += 1 + close + 1;
        } else if bytes[i] == b'}' {
            return Err(FormatError::UnmatchedBrace);
        } else {
            i += 1;
        }
    }

    if !has_placeholder {
        return Err(FormatError::NoPlaceholder);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_f_year_seq04() {
        assert_eq!(
            render("F-{YEAR}-{SEQ:04}", 2026, "2026", 42).unwrap(),
            "F-2026-0042"
        );
    }

    #[test]
    fn renders_fact_seq() {
        assert_eq!(render("FACT{SEQ}", 2026, "2026", 1).unwrap(), "FACT1");
    }

    #[test]
    fn renders_fy_seq06() {
        assert_eq!(
            render("{FY}/{SEQ:06}", 2026, "2025/2026", 42).unwrap(),
            "2025/2026/000042"
        );
    }

    #[test]
    fn renders_seq_over_padding_keeps_full_number() {
        // seq > 10^NN - 1 : le numéro n'est pas tronqué (comportement attendu,
        // mais validate_template aura refusé si worst-case > 64).
        assert_eq!(render("{SEQ:03}", 2026, "2026", 12345).unwrap(), "12345");
    }

    #[test]
    fn validates_template_ok_simple() {
        assert!(validate_template("F-{YEAR}-{SEQ:04}").is_ok());
    }

    #[test]
    fn validates_template_empty_rejected() {
        assert_eq!(validate_template("   "), Err(FormatError::Empty));
    }

    #[test]
    fn validates_template_no_placeholder_rejected() {
        assert_eq!(validate_template("FACT"), Err(FormatError::NoPlaceholder));
    }

    #[test]
    fn validates_template_unknown_placeholder_rejected() {
        assert!(matches!(
            validate_template("{INVALID}"),
            Err(FormatError::UnknownPlaceholder(_))
        ));
    }

    #[test]
    fn validates_template_illegal_char_rejected() {
        assert!(matches!(
            validate_template("F-{YEAR}-{SEQ:04}!"),
            Err(FormatError::IllegalCharacter('!'))
        ));
    }

    /// Story 58-1 (#1120) — seuls l'espace et la tabulation sont des blancs admis ;
    /// l'écran (`invoice-number-format.ts`) juge de même.
    #[test]
    fn validates_template_only_space_and_tab_are_blanks() {
        for blank in ['\u{a0}', '\u{2003}', '\n'] {
            assert_eq!(
                validate_template(&format!("F-{{YEAR}}-{{SEQ}}{blank}x")),
                Err(FormatError::IllegalCharacter(blank)),
                "{blank:?}"
            );
        }
        assert!(validate_template("F-{YEAR}\t-{SEQ}").is_ok());
        assert!(validate_template("F-{YEAR} -{SEQ}").is_ok());
    }

    /// Story 58-1 (#1119) — le serveur admet `{SEQ:+4}` (`u32::from_str` accepte un
    /// `+`), que l'écran refuse par « caractères non autorisés » : l'écart est connu
    /// et fixé des deux côtés. Si ce test rougit parce que le serveur se resserre, le
    /// miroir TypeScript (`invoice-number-format.ts`, `ALLOWED_CHAR_RE`) est à mettre à
    /// jour.
    #[test]
    fn validates_template_signed_padding_is_accepted_by_the_server() {
        assert!(validate_template("F-{SEQ:+4}").is_ok());
        assert_eq!(render("F-{SEQ:+4}", 2026, "2026", 42).unwrap(), "F-0042");
    }

    /// Story 58-1 (#1118) — la borne se compte en octets : le message le dit.
    #[test]
    fn rendered_too_long_display_speaks_of_bytes() {
        let msg = FormatError::RenderedTooLong(65).to_string();
        assert!(msg.contains("octets"), "{msg}");
        assert!(!msg.contains("caractères"), "{msg}");
        assert!(msg.contains("65"), "{msg}");
    }

    #[test]
    fn test_padding_nn_zero_rejected() {
        assert_eq!(
            validate_template("{SEQ:0}"),
            Err(FormatError::InvalidSeqPadding(0))
        );
    }

    #[test]
    fn test_padding_nn_above_10_rejected() {
        assert_eq!(
            validate_template("{SEQ:11}"),
            Err(FormatError::InvalidSeqPadding(11))
        );
    }

    #[test]
    fn test_max_padding_within_varchar64() {
        // {SEQ:10} → worst case 10 chars, + année 4 chars + "F-" = 16 chars, OK.
        assert!(validate_template("F-{YEAR}-{SEQ:10}").is_ok());
    }

    #[test]
    fn validates_template_too_long_rejected() {
        let t = "a".repeat(65);
        assert!(matches!(
            validate_template(&t),
            Err(FormatError::TemplateTooLong(_))
        ));
    }

    #[test]
    fn description_template_render_all_placeholders() {
        assert_eq!(
            render_journal_entry_description(
                "{YEAR}-{INVOICE_NUMBER} - {CONTACT_NAME}",
                2026,
                "F-2026-0042",
                "Acme SA"
            ),
            "2026-F-2026-0042 - Acme SA"
        );
    }

    #[test]
    fn description_template_default_rendered() {
        assert_eq!(
            render_journal_entry_description("{YEAR}-{INVOICE_NUMBER}", 2026, "F-2026-0001", "X"),
            "2026-F-2026-0001"
        );
    }

    #[test]
    fn description_template_validation_ok() {
        assert!(validate_description_template("{YEAR}-{INVOICE_NUMBER}").is_ok());
    }

    #[test]
    fn description_template_validation_unknown_rejected() {
        assert!(matches!(
            validate_description_template("{FOO}"),
            Err(FormatError::UnknownPlaceholder(_))
        ));
    }

    // Story 35-1 (#932, AC1, D1) — un format de facture ou d'avoir porte un
    // compteur : sans lui, toutes les pièces d'un exercice auraient le même numéro.
    #[test]
    fn template_without_counter_is_refused() {
        assert_eq!(validate_template("F-{YEAR}"), Err(FormatError::NoSeq));
        assert_eq!(validate_template("{YEAR}"), Err(FormatError::NoSeq));
        assert_eq!(validate_template("AV-{FY}"), Err(FormatError::NoSeq));
        // Sans aucun placeholder : `NoPlaceholder`, testé d'abord.
        assert_eq!(
            validate_template("FACTURE"),
            Err(FormatError::NoPlaceholder)
        );
        // Les autres refus priment : `NoSeq` ne vient qu'en dernier.
        assert_eq!(
            validate_template("F-{YEAR}!"),
            Err(FormatError::IllegalCharacter('!'))
        );
    }

    #[test]
    fn template_with_counter_is_accepted() {
        for ok in [
            "F-{YEAR}-{SEQ:04}",
            "FACT{SEQ}",
            "{FY}/{SEQ:06}",
            "{FY}{SEQ}",
        ] {
            assert_eq!(validate_template(ok), Ok(()), "{ok}");
        }
    }

    // Story 35-1 (#932, D2) — un format n'est jugé sur son compteur que s'il
    // change ; tout autre refus reste inconditionnel.
    #[test]
    fn unchanged_template_without_counter_is_tolerated() {
        assert_eq!(validate_template_change("F-{YEAR}", "F-{YEAR}"), Ok(()));
        assert_eq!(
            validate_template_change("F-{YEAR}", "F-{YEAR}-{SEQ:04}"),
            Err(FormatError::NoSeq)
        );
        assert_eq!(
            validate_template_change("FACT", "FACT"),
            Err(FormatError::NoPlaceholder)
        );
        assert_eq!(validate_template_change("FACT{SEQ}", "F-{YEAR}"), Ok(()));
    }

    // Story 35-1 (#948, D4) — un nom d'exercice à accolade ne bloque le rendu que
    // si le format le reprend (`{FY}`).
    #[test]
    fn brace_in_fiscal_year_name_matters_only_with_fy() {
        assert_eq!(
            render("F-{FY}-{SEQ:04}", 2026, "Ex {2026}", 1),
            Err(FormatError::FiscalYearNameBrace('{'))
        );
        assert_eq!(
            render("F-{YEAR}-{SEQ:04}", 2026, "Ex {2026}", 1),
            Ok("F-2026-0001".to_string())
        );
    }

    // Story 33-1a (#926) — le format de numérotation interne (AC16).
    #[test]
    fn numbering_template_accepts_the_numbering_shape() {
        for ok in [
            "FF-{YEAR}-{SEQ:03}",
            "KF-{YEAR}-{SEQ:04}",
            "{YEAR}/{SEQ}",
            "F1-{YEAR}-{SEQ}",
        ] {
            assert_eq!(validate_numbering_template(ok), Ok(()), "{ok}");
        }
    }

    #[test]
    fn numbering_template_refuses_every_other_shape() {
        for ko in [
            "FF-{YEAR}",
            "FF-{SEQ:03}",
            "FF-{FY}-{SEQ}",
            "FF-{FY}-{YEAR}-{SEQ}",
            "{YEAR}-{YEAR}-{SEQ}",
            "{SEQ}-{YEAR}",
            "FF-{YEAR}{SEQ}",
            "FF-{YEAR}-1{SEQ}",
            "FF-{YEAR}-{SEQ}-X",
            " FF-{YEAR}-{SEQ}",
            "\tFF-{YEAR}-{SEQ}",
            "FF\t-{YEAR}-{SEQ}",
            "FF-{YEAR}\t{SEQ}",
        ] {
            assert_eq!(
                validate_numbering_template(ko),
                Err(FormatError::NotNumberingShape),
                "{ko}"
            );
        }
        assert_eq!(validate_numbering_template(""), Err(FormatError::Empty));
        assert_eq!(validate_numbering_template("   "), Err(FormatError::Empty));
        assert_eq!(
            validate_numbering_template("FF-{YEAR}-{SEQ:11}"),
            Err(FormatError::InvalidSeqPadding(11))
        );
    }

    // Story 33-1a (#926) — les libellés d'une facture fournisseur (AC15).
    #[test]
    fn supplier_invoice_labels_prefer_the_internal_number() {
        type Numero<'a> = Option<&'a str>;
        let cas: [(Numero, Numero, Numero, Numero); 8] = [
            (
                Some("FF-2026-001"),
                Some("ABC-123"),
                Some("FF-2026-001"),
                Some("FF-2026-001 (ABC-123)"),
            ),
            (
                Some("FF-2026-001"),
                None,
                Some("FF-2026-001"),
                Some("FF-2026-001"),
            ),
            (
                Some("FF-2026-001"),
                Some("   "),
                Some("FF-2026-001"),
                Some("FF-2026-001"),
            ),
            (None, Some("ABC-123"), Some("ABC-123"), Some("ABC-123")),
            (
                Some("  "),
                Some("ABC-123"),
                Some("ABC-123"),
                Some("ABC-123"),
            ),
            (None, None, None, None),
            (Some(""), Some(" "), None, None),
            (
                Some(" FF-2026-001 "),
                Some(" ABC "),
                Some("FF-2026-001"),
                Some("FF-2026-001 (ABC)"),
            ),
        ];
        for (interne, fournisseur, courte, longue) in cas {
            assert_eq!(
                supplier_invoice_short_label(interne, fournisseur).as_deref(),
                courte,
                "courte : {interne:?}, {fournisseur:?}"
            );
            assert_eq!(
                supplier_invoice_long_label(interne, fournisseur).as_deref(),
                longue,
                "longue : {interne:?}, {fournisseur:?}"
            );
        }
    }

    /// Story 115-3b — les numéros que le format rendra encore, et les autres.
    #[test]
    fn renders_from_dit_ce_que_le_format_rendra_encore() {
        for (format, fy, rang, numero, attendu) in [
            ("F-{YEAR}-{SEQ:04}", "2026", 12, "F-2026-0012", true),
            ("F-{YEAR}-{SEQ:04}", "2026", 12, "F-2026-0011", false),
            ("F-{YEAR}-{SEQ:04}", "2026", 12, "F-2026-0900", true),
            ("F-{YEAR}-{SEQ:04}", "2026", 12, "f-2026-0012", true),
            ("F-{YEAR}-{SEQ:04}", "2026", 1, "F-2026-12345", true),
            ("F-{YEAR}-{SEQ:04}", "2026", 1, "F-2026-012", false),
            ("F-{YEAR}-{SEQ:04}", "2026", 1, "F-2025-0012", false),
            ("F-{YEAR}-{SEQ:04}", "2026", 1, "X-2026-0012", false),
            ("F-{YEAR}-{SEQ:04}", "2026", 1, "F-2026-0012-B", false),
            ("{YEAR}{SEQ}", "2026", 7, "20267", true),
            ("{YEAR}{SEQ}", "2026", 7, "20266", false),
            ("{SEQ}{YEAR}", "2026", 7, "72026", true),
            ("{SEQ}{YEAR}", "2026", 7, "202026", true),
            ("{SEQ}{YEAR}", "2026", 7, "62026", false),
            ("{FY}/{SEQ}", "Été 2026", 1, "Été 2026/3", true),
            // Ce que la base tient pour égal : accents, pleine chasse, ß.
            ("{FY}/{SEQ}", "Été 2026", 1, "ete 2026/3", true),
            ("{FY}/{SEQ}", "Straße", 1, "STRASSE/3", true),
            ("F-{YEAR}-{SEQ:04}", "2026", 1, "Ｆ-2026-0012", true),
            ("F-{YEAR}-{SEQ:04}", "2026", 1, "É-2026-0012", false),
            ("{FY}/{SEQ}", "2025/2026", 1, "2025/2026/3", true),
            ("{SEQ}-{SEQ:03}", "2026", 1, "5-005", true),
            ("{SEQ}-{SEQ:03}", "2026", 1, "5-006", false),
            ("F-{SEQ} ", "2026", 1, "F-3", true),
            ("FACT-{YEAR}", "2026", 1, "fact-2026", true),
            ("FACT-{YEAR}", "2026", 1, "FACT-2027", false),
            ("{FY}-{SEQ}", "20{26", 1, "20{26-3", false),
            ("{INCONNU}", "2026", 1, "{INCONNU}", false),
            ("F-{SEQ}", "2026", 1, "F-99999999999999999999", false),
            ("F-{SEQ}", "2026", 1, "F-", false),
        ] {
            assert_eq!(
                renders_from(format, 2026, fy, rang, numero),
                attendu,
                "{format} dès {rang} : {numero}"
            );
        }
    }
}
