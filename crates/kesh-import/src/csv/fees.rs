//! Frais donnés à part du montant dans un relevé CSV (#2371).
//!
//! - Colonne Frais **réglée** au profil : [`FeeRows`] tire de chaque ligne à
//!   frais non nuls une seconde transaction, toujours retranchée du compte.
//! - Colonne **non réglée** : [`UnreadFeeWatch`] signale celles dont le titre
//!   ressemble à des frais et qui portent au moins un montant non nul.

use std::collections::HashMap;

use rust_decimal::Decimal;

use crate::csv::profile::CsvProfile;
use crate::csv::unread::{UnreadColumnWatch, fold, title_at, title_words};
use crate::types::{ImportedTransaction, UnreadColumn};

/// Libellé des frais quand le fichier n'a pas de titre de colonne.
const DEFAULT_FEE_TITLE: &str = "Frais";

/// Construit les transactions de frais d'un relevé.
pub(super) struct FeeRows {
    /// Titre de la colonne Frais dans le fichier, qui ouvre chaque libellé.
    title: String,
    /// Combien de fois chaque contenu a déjà paru dans ce fichier.
    seen: HashMap<String, usize>,
    /// Combien de frais ont été lus, et combien étaient négatifs.
    read: usize,
    negative: usize,
}

impl FeeRows {
    /// `titles` : la dernière ligne ignorée du fichier, s'il y en a une.
    pub(super) fn new(titles: Option<&csv::StringRecord>, profile: &CsvProfile) -> Self {
        let title = profile
            .column_mapping
            .fee
            .and_then(|i| title_at(titles?, i))
            .unwrap_or_else(|| DEFAULT_FEE_TITLE.to_string());
        Self {
            title,
            seen: HashMap::new(),
            read: 0,
            negative: 0,
        }
    }

    /// Tous les frais sont négatifs. Un seul ne dit rien : ce peut être un
    /// remboursement (même seuil que `whole_debit_column`).
    pub(super) fn all_negative(&self) -> bool {
        self.negative >= 2 && self.negative == self.read
    }

    /// La transaction des frais `fee` (signe du fichier) de l'opération `op`.
    ///
    /// Son identifiant va dans `transaction_id`, non dans `reference`, et son
    /// libellé ne reprend de l'opération que les mots sans chiffre
    /// ([`subject`]) : le rapprochement cherche une référence de paiement dans
    /// ces trois textes, et des frais ne règlent pas la pièce qu'elle désigne.
    pub(super) fn transaction(
        &mut self,
        op: &ImportedTransaction,
        fee: Decimal,
    ) -> ImportedTransaction {
        self.read += 1;
        self.negative += usize::from(fee < Decimal::ZERO);
        let subject =
            subject(&op.details).or_else(|| subject(op.counterparty_name.as_deref().unwrap_or("")));
        let details = match subject {
            Some(subject) => format!("{} – {subject}", self.title),
            None => self.title.clone(),
        };
        ImportedTransaction {
            booking_date: op.booking_date,
            value_date: op.value_date,
            amount: -fee,
            currency: op.currency.clone(),
            reference: None,
            details,
            end_to_end_id: None,
            transaction_id: Some(self.identifier(op, fee)),
            counterparty_iban: None,
            counterparty_name: None,
        }
    }

    /// Identifiant stable des frais, tiré du **contenu** de l'opération et
    /// jamais de son numéro de ligne : un autre fichier qui la reprend, à une
    /// autre place, redonne le même.
    ///
    /// Le contenu est ce qui reconnaît déjà l'opération elle-même (date,
    /// montant, référence) et les frais. Le libellé n'y est pas : la banque
    /// peut le changer d'un export à l'autre, l'opération resterait un doublon
    /// et ses frais seraient importés deux fois. Deux contenus égaux le même
    /// jour se distinguent par leur **rang parmi leurs pareils**.
    fn identifier(&mut self, op: &ImportedTransaction, fee: Decimal) -> String {
        let content = format!(
            "{}|{}|{}|{}",
            op.booking_date,
            op.amount.normalize(),
            fee.normalize(),
            op.reference.as_deref().unwrap_or("").to_lowercase(),
        );
        let rank = self.seen.entry(content.clone()).or_default();
        *rank += 1;
        format!("frais-{}", letters(fnv1a(&format!("{rank}|{content}"))))
    }
}

/// Les mots de `text` qui n'ont **aucun chiffre** ; `None` s'il n'y reste pas de
/// lettre.
///
/// Une référence de paiement (RF, QR, SCOR) et un numéro de facture ont des
/// chiffres, même imprimés par groupes : aucun ne passe. Un groupe tout en
/// lettres peut rester, il ne désigne rien seul. Une date ou un numéro de carte
/// se perdent aussi : l'opération, juste avant, les porte.
fn subject(text: &str) -> Option<String> {
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|w| !w.contains(char::is_numeric))
        .collect();
    let subject = words.join(" ");
    let subject = subject.trim_matches(|c: char| !c.is_alphanumeric() && !"().".contains(c));
    subject
        .contains(char::is_alphabetic)
        .then(|| subject.to_string())
}

/// FNV-1a sur 64 bits : une empreinte **figée**, contrairement au hacheur de la
/// bibliothèque standard, dont l'algorithme peut changer. Elle est stockée et
/// comparée d'une version de Kesh à l'autre : ne pas la changer.
fn fnv1a(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Seize lettres de `a` à `p`, une par demi-octet. Sans aucun chiffre : le
/// rapprochement cherche les numéros de facture dans les identifiants, et une
/// écriture hexadécimale pourrait en contenir un par hasard.
fn letters(mut h: u64) -> String {
    let mut out = String::with_capacity(16);
    for _ in 0..16 {
        out.push(char::from(b'a' + (h & 0xf) as u8));
        h >>= 4;
    }
    out
}

/// Surveille les colonnes que le profil ne lit pas et dont le titre ressemble à
/// des frais.
pub(super) struct UnreadFeeWatch {
    columns: UnreadColumnWatch,
}

impl UnreadFeeWatch {
    pub(super) fn new(titles: Option<&csv::StringRecord>, profile: &CsvProfile) -> Self {
        let read: Vec<usize> = profile
            .column_mapping
            .all_indices()
            .into_iter()
            .map(|(_, i)| i)
            .collect();
        Self {
            columns: UnreadColumnWatch::new(titles, &read, looks_like_fee),
        }
    }

    /// Regarde une ligne **importée** : les frais d'une autre ne manqueront pas.
    pub(super) fn observe(&mut self, record: &csv::StringRecord) {
        self.columns.observe(record, may_hold_a_fee);
    }

    pub(super) fn into_columns(self) -> Vec<UnreadColumn> {
        self.columns.into_columns()
    }
}

/// La cellule porte-t-elle des frais ? Un chiffre non nul suffit, quelle que soit
/// l'écriture du montant (« 1.50 € », « Fr. 1.50 », « 1.50- ») : un avertissement
/// de trop gêne moins que des frais perdus. Ni une date, ni un mot suivi d'un
/// numéro (« Type 1 »).
fn may_hold_a_fee(cell: &str) -> bool {
    cell.contains(|c: char| c.is_ascii_digit() && c != '0')
        && !is_date(cell)
        && !is_numbered_word(cell)
}

/// Trois nombres d'un, deux ou quatre chiffres (« 2026-08-01 », « 1.8.26 »),
/// suivis ou non d'une heure. « 1.234.567 » est un montant.
fn is_date(cell: &str) -> bool {
    let day = cell.split([' ', 'T']).next().unwrap_or("");
    let parts: Vec<&str> = day.split(['-', '.', '/']).collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| matches!(p.len(), 1 | 2 | 4) && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Un mot de plus de trois lettres, donc pas un code de devise, puis un nombre
/// entier. « Euro 5 » est un montant.
fn is_numbered_word(cell: &str) -> bool {
    const CURRENCIES: [&str; 8] = [
        "euro", "euros", "franc", "francs", "franken", "franchi", "dollar", "dollars",
    ];
    let number = cell.trim_start_matches(|c: char| !c.is_ascii_digit());
    let word = &cell[..cell.len() - number.len()];
    let word: String = word.chars().filter(|c| c.is_alphabetic()).collect();
    word.chars().count() > 3
        && !CURRENCIES.contains(&fold(&word).as_str())
        && number.bytes().all(|b| b.is_ascii_digit())
}

/// Le titre parle-t-il de frais ? Un de ses mots, casse et accents repliés, est
/// l'un de ceux que les banques emploient ; en allemand, un mot composé suffit
/// (« Transaktionsgebühr »).
fn looks_like_fee(title: &str) -> bool {
    const WORDS: [&str; 18] = [
        "cost",
        "costs",
        "cout",
        "couts",
        "fee",
        "fees",
        "charge",
        "charges",
        "frais",
        "commission",
        "commissions",
        "commissione",
        "commissioni",
        "spese",
        "costi",
        "costo",
        "kommission",
        "kommissionen",
    ];
    const ENDINGS: [&str; 6] = [
        "gebuhr",
        "gebuhren",
        "gebuehr",
        "gebuehren",
        "spesen",
        "kosten",
    ];
    // « Date des frais », « Centro di costo » : un nombre qui n'est pas un montant.
    const OTHER: [&str; 7] = [
        "date", "datum", "data", "centre", "center", "centro", "basis",
    ];
    let mut words = title_words(title);
    // Un centre de données n'est ni une date ni un centre de coûts.
    if let Some(i) = words
        .windows(2)
        .position(|w| w[0] == "data" && w[1].starts_with("cent"))
    {
        words.drain(i..i + 2);
    }
    // « Total cost », « Coût total » : le montant, frais compris.
    let has = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
    if has(&OTHER) || (has(&["total"]) && has(&["cost", "costs", "cout", "couts"])) {
        return false;
    }
    words
        .iter()
        .any(|w| WORDS.contains(&w.as_str()) || ENDINGS.iter().any(|e| w.ends_with(e)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv::parser::{ParseCsvOutcome, parse_csv_collect};
    use crate::csv::profile::{ColumnMapping, DebitSign};
    use crate::error::{CsvError, CsvLineErrorCode};
    use crate::types::ImportedStatement;
    use rust_decimal_macros::dec;

    const TITLES: &str = "Type,Product,Started Date,Completed Date,Description,Amount,Fee,Currency";

    /// Le relevé de l'issue : date 3, montant 5, détails 4, devise 7.
    fn profile(fee: Option<usize>) -> CsvProfile {
        CsvProfile {
            bank_name: "Test".to_string(),
            filename_pattern: None,
            column_mapping: ColumnMapping {
                fee,
                ..serde_json::from_str(r#"{"date":3,"amount":5,"details":4,"currency":7}"#).unwrap()
            },
            date_format: "%Y-%m-%d %H:%M:%S".to_string(),
            decimal_separator: '.',
            field_separator: ',',
            encoding: None,
            header_row_count: 1,
            debit_sign: DebitSign::Positive,
        }
    }

    fn row(time: &str, details: &str, amount: &str, fee: &str) -> String {
        format!("X,Current,2026-08-05 08:00:00,2026-08-05 {time},{details},{amount},{fee},CHF\n")
    }

    fn read(rows: &[String], fee: Option<usize>) -> ImportedStatement {
        read_titled(TITLES, rows, fee)
    }

    fn read_titled(titles: &str, rows: &[String], fee: Option<usize>) -> ImportedStatement {
        let csv = format!("{titles}\n{}", rows.concat());
        match parse_csv_collect(csv.as_bytes(), &profile(fee)) {
            ParseCsvOutcome::AllValid(s) => s,
            other => panic!("AllValid attendu : {other:?}"),
        }
    }

    fn ids(stmt: &ImportedStatement) -> Vec<String> {
        stmt.transactions
            .iter()
            .filter_map(|t| t.transaction_id.clone())
            .collect()
    }

    /// L'exemple de l'issue : la somme rejoint le solde de la banque (38.50),
    /// et les frais suivent leur opération, dont ils portent le libellé.
    #[test]
    fn a_fee_becomes_its_own_transaction() {
        let stmt = read(
            &[
                row("12:00:00", "Top-up", "100.00", "0.00"),
                row("12:00:00", "Cash withdrawal", "-50.00", "1.50"),
                row("12:00:00", "Example shop", "-10.00", ""),
            ],
            Some(6),
        );
        let amounts: Vec<Decimal> = stmt.transactions.iter().map(|t| t.amount).collect();
        assert_eq!(
            amounts,
            [dec!(100.00), dec!(-50.00), dec!(-1.50), dec!(-10.00)]
        );
        assert_eq!(stmt.sum_transactions(), dec!(38.50));
        let fee = &stmt.transactions[2];
        assert_eq!(fee.details, "Fee – Cash withdrawal");
        assert_eq!(fee.booking_date, stmt.transactions[1].booking_date);
        assert_eq!((&fee.reference, fee.currency.as_str()), (&None, "CHF"));
        assert_eq!(ids(&stmt).len(), 1, "seuls les frais ont un identifiant");
    }

    /// Des frais sont retranchés aussi d'une entrée ; négatifs, ils sont rendus.
    #[test]
    fn fees_are_always_subtracted_and_refunds_come_in() {
        let stmt = read(
            &[
                row("12:00:00", "Top-up", "100.00", "2.00"),
                row("12:00:00", "Refund", "50.00", "-1.50"),
            ],
            Some(6),
        );
        assert_eq!(stmt.transactions[1].amount, dec!(-2.00));
        assert_eq!(stmt.transactions[3].amount, dec!(1.50));
        assert_eq!(stmt.sum_transactions(), dec!(149.50));
    }

    /// Une cellule Frais illisible refuse la ligne entière : jamais l'opération
    /// sans ses frais.
    #[test]
    fn an_unreadable_fee_is_a_line_error() {
        let csv = format!("{TITLES}\n{}", row("12:00:00", "Shop", "-10.00", "abc"));
        match parse_csv_collect(csv.as_bytes(), &profile(Some(6))) {
            ParseCsvOutcome::PartialFailure { valid, errors, .. } => {
                assert!(valid.transactions.is_empty());
                assert_eq!(errors[0].code, CsvLineErrorCode::InvalidAmount);
                assert_eq!(errors[0].value.as_deref(), Some("abc"));
            }
            other => panic!("PartialFailure attendu : {other:?}"),
        }
    }

    /// Deux frais égaux le même jour ne se confondent pas : opérations
    /// différentes, puis lignes identiques.
    #[test]
    fn equal_fees_of_the_same_day_have_distinct_identifiers() {
        let stmt = read(
            &[
                row("09:00:00", "Cash", "-50.00", "1.50"),
                row("10:00:00", "Cash", "-80.00", "1.50"),
                row("09:00:00", "Cash", "-50.00", "1.50"),
            ],
            Some(6),
        );
        let ids = ids(&stmt);
        assert_eq!(ids.len(), 3);
        assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2]);
    }

    /// Un autre fichier redonne les mêmes identifiants, quels que soient la
    /// place des lignes et les libellés ; une ligne pareille de plus n'en ajoute
    /// qu'un.
    #[test]
    fn identifiers_come_from_the_content_not_the_position() {
        let (a, b) = (
            row("09:00:00", "Cash", "-50.00", "1.50"),
            row("10:00:00", "Cash", "-80.00", "1.50"),
        );
        let first = ids(&read(&[a.clone(), b.clone()], Some(6)));
        let renamed = row("09:00:00", "Bargeld", "-50.00", "1.5");
        let second = ids(&read(&[b, renamed, a], Some(6)));
        assert_eq!(second[0], first[1]);
        assert_eq!(second[1], first[0]);
        assert!(!first.contains(&second[2]));
    }

    /// Les identifiants sont stockés et comparés d'une version à l'autre : leur
    /// valeur est figée. Aucun chiffre, pour ne contenir aucun numéro de facture.
    #[test]
    fn the_identifier_is_frozen_and_has_no_digit() {
        let ids = ids(&read(&[row("09:00:00", "Cash", "-50.00", "1.50")], Some(6)));
        assert_eq!(ids, ["frais-nbiecaaofehgfmpm"]);
        assert!(!ids[0].chars().any(|c| c.is_ascii_digit()));
    }

    /// La référence de l'opération entre dans l'identifiant : deux opérations du
    /// même jour et du même montant gardent chacune leurs frais, même dans deux
    /// fichiers. Valeur figée, comme sans référence.
    #[test]
    fn the_reference_of_the_operation_is_part_of_the_identifier() {
        let mut p = profile(Some(6));
        p.column_mapping.reference = Some(1);
        let id = |reference: &str| {
            let line = row("09:00:00", "Cash", "-50.00", "1.50").replace("Current", reference);
            let csv = format!("{TITLES}\n{line}");
            match parse_csv_collect(csv.as_bytes(), &p) {
                ParseCsvOutcome::AllValid(s) => ids(&s),
                other => panic!("AllValid attendu : {other:?}"),
            }
        };
        assert_eq!(id("R-1"), ["frais-dbnhemnppbdhfdpe"]);
        assert_eq!(id("r-1"), id("R-1"), "la casse ne compte pas");
        assert_ne!(id("R-2"), id("R-1"));
    }

    /// Sans détails, le libellé nomme la contrepartie, à défaut rien ; sans ligne
    /// de titres, « Frais ».
    #[test]
    fn the_label_names_the_operation() {
        let mut p = profile(Some(6));
        p.column_mapping.details = None;
        p.header_row_count = 0;
        let csv = row("12:00:00", "Cash", "-50.00", "1.50");
        let read = |p: &CsvProfile| match parse_csv_collect(csv.as_bytes(), p) {
            ParseCsvOutcome::AllValid(s) => s.transactions[1].details.clone(),
            other => panic!("AllValid attendu : {other:?}"),
        };
        assert_eq!(read(&p), "Frais");
        p.column_mapping.counterparty = Some(4);
        assert_eq!(read(&p), "Frais – Cash");
    }

    /// Ce que le rapprochement prend pour une référence ou un numéro de facture
    /// n'entre pas dans le libellé des frais, ni par les détails ni par la
    /// contrepartie. L'essai par la recherche elle-même est dans `kesh-api`
    /// (`reconciliation_vat_liability_e2e`).
    #[test]
    fn the_label_never_carries_a_payment_reference() {
        for (details, expected) in [
            ("Paiement TVA RF18539007547034 T3", Some("Paiement TVA")),
            (
                "Paiement RF18 5390 0754 7034, merci",
                Some("Paiement merci"),
            ),
            ("21 00000 00003 13947 14300 09017", None),
            ("Facture RE-2026118-Chaise", Some("Facture")),
            ("Achat, 12.03.2026", Some("Achat")),
            ("Exemple S.A. (Lausanne)", Some("Exemple S.A. (Lausanne)")),
            (" – ", None),
        ] {
            assert_eq!(subject(details).as_deref(), expected, "{details}");
        }
        let stmt = read(
            &[row("12:00:00", "RF18539007547034", "-81.00", "1.50")],
            Some(6),
        );
        assert_eq!(stmt.transactions[1].details, "Fee");
    }

    /// Des frais sur la seule ligne invalide ne manqueront pas à l'import.
    #[test]
    fn only_imported_rows_are_watched() {
        let csv = format!(
            "{TITLES}\n{}{}",
            row("12:00:00", "Shop", "-10.00", ""),
            row("12:00:00", "Cash", "abc", "1.50")
        );
        match parse_csv_collect(csv.as_bytes(), &profile(None)) {
            ParseCsvOutcome::PartialFailure { valid, .. } => {
                assert!(valid.unread_fee_columns.is_empty());
            }
            other => panic!("PartialFailure attendu : {other:?}"),
        }
    }

    /// Débit et crédit dans deux colonnes : les frais se lisent aussi.
    #[test]
    fn fees_are_read_next_to_separate_debit_and_credit_columns() {
        let mut p = profile(Some(3));
        p.column_mapping = serde_json::from_str(r#"{"date":0,"debit_credit_split":[1,2],"fee":3}"#)
            .expect("colonnes");
        p.date_format = "%Y-%m-%d".to_string();
        let csv = "Date,Debit,Credit,Fee\n2026-08-05,50.00,,1.50\n2026-08-06,,20.00,0.30\n";
        let ParseCsvOutcome::AllValid(stmt) = parse_csv_collect(csv.as_bytes(), &p) else {
            panic!("AllValid attendu")
        };
        let amounts: Vec<Decimal> = stmt.transactions.iter().map(|t| t.amount).collect();
        assert_eq!(
            amounts,
            [dec!(-50.00), dec!(-1.50), dec!(20.00), dec!(-0.30)]
        );
    }

    /// Un débit dont les frais sont illisibles compte encore parmi les débits
    /// lus : deux débits de signe contraire sur trois ne font pas « toute la
    /// colonne », et Kesh ne conseille pas de changer le réglage du signe.
    #[test]
    fn a_debit_with_an_unreadable_fee_still_counts_as_read() {
        let mut p = profile(Some(3));
        p.column_mapping = serde_json::from_str(r#"{"date":0,"debit_credit_split":[1,2],"fee":3}"#)
            .expect("colonnes");
        p.date_format = "%Y-%m-%d".to_string();
        let whole = |fee: &str| {
            let csv = format!(
                "Date,Debit,Credit,Fee\n2026-08-05,-50.00,,\n\
                 2026-08-06,-20.00,,\n2026-08-07,10.00,,{fee}\n"
            );
            match parse_csv_collect(csv.as_bytes(), &p) {
                ParseCsvOutcome::HardFailure(CsvError::AmountSignMismatch {
                    whole_debit_column,
                    ..
                }) => whole_debit_column,
                other => panic!("AmountSignMismatch attendu : {other:?}"),
            }
        };
        assert!(!whole("1.50"));
        assert!(!whole("illisible"));
    }

    /// Des frais sont dans la devise de leur opération.
    #[test]
    fn fees_take_the_currency_of_their_operation() {
        let rows = [row("12:00:00", "Cash", "-50.00", "1.50").replace("CHF", "EUR")];
        let stmt = read(&rows, Some(6));
        assert_eq!(stmt.transactions[1].currency, "EUR");
    }

    /// Une ligne qui n'atteint pas la colonne Frais est trop courte : l'opération
    /// n'entre pas sans ses frais.
    #[test]
    fn a_row_without_the_fee_column_is_too_short() {
        let mut p = profile(Some(8));
        p.column_mapping.currency = None;
        let csv = format!(
            "{TITLES},Extra fee\n{},1.50\n{}",
            row("12:00:00", "Cash", "-50.00", "0").trim_end(),
            row("12:00:00", "Shop", "-10.00", "0")
        );
        match parse_csv_collect(csv.as_bytes(), &p) {
            ParseCsvOutcome::PartialFailure { valid, errors, .. } => {
                assert_eq!(valid.transactions.len(), 2);
                assert_eq!(errors[0].code, CsvLineErrorCode::RowTooShort);
            }
            other => panic!("PartialFailure attendu : {other:?}"),
        }
    }

    /// Tous les frais non nuls négatifs, au moins deux : la banque les écrit
    /// peut-être ainsi. Un seul peut être un remboursement.
    #[test]
    fn fees_that_are_all_negative_are_reported() {
        for (fees, reported) in [
            (&["-3.20", "-1.50"][..], true),
            (&["-3.20", "0.00", "", "-1.50"], true),
            (&["-3.20"], false),
            (&["-3.20", "0.00"], false),
            (&["-3.20", "-1.50", "0.10"], false),
            (&["3.20", "1.50"], false),
            (&["0.00", "0.00"], false),
        ] {
            let rows: Vec<String> = fees
                .iter()
                .map(|fee| row("12:00:00", "Cash", "-50.00", fee))
                .collect();
            assert_eq!(read(&rows, Some(6)).all_fees_negative, reported, "{fees:?}");
            assert!(
                !read(&rows, None).all_fees_negative,
                "non réglée : {fees:?}"
            );
        }
    }

    /// Un montant que Kesh ne sait pas lire avertit aussi ; un zéro, non.
    #[test]
    fn an_amount_is_reported_however_it_is_written() {
        let mut wrong = Vec::new();
        for (cell, reported) in [
            ("1.50 CHF", 1),
            ("CHF 1.50", 1),
            ("1.50 €", 1),
            ("$1.50", 1),
            ("Fr. 1.50", 1),
            ("-CHF 1.50", 1),
            ("1.50-", 1),
            ("Euro 1.50", 1),
            ("Euro 5", 1),
            ("-Euro 5", 1),
            ("5 Euro", 1),
            ("EUR 5", 1),
            ("Franken 5", 1),
            ("Dollars 5", 1),
            ("1.234.567", 1),
            ("0.00 CHF", 0),
            ("0.00 €", 0),
            ("n/a", 0),
            ("Type 1", 0),
            ("Tarif 2", 0),
            ("Niveau 3", 0),
            ("2026-08-01", 0),
            ("2026-08-01 12:00:00", 0),
            ("1.8.2026", 0),
        ] {
            let stmt = read(&[row("12:00:00", "Cash", "-50.00", cell)], None);
            if stmt.unread_fee_columns.len() != reported {
                wrong.push(cell);
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// L'avertissement : titre reconnu, montant non nul, colonne non réglée.
    #[test]
    fn an_unread_fee_column_is_reported() {
        let rows = [
            row("12:00:00", "Shop", "-10.00", "0.00"),
            row("12:00:00", "Cash", "-50.00", "1.50"),
        ];
        assert_eq!(
            read(&rows, None).unread_fee_columns,
            [UnreadColumn {
                index: 6,
                title: "Fee".to_string()
            }]
        );
        assert!(read(&rows, Some(6)).unread_fee_columns.is_empty(), "réglée");
        assert!(
            read(&rows[..1], None).unread_fee_columns.is_empty(),
            "que des zéros"
        );
        let other = TITLES.replace("Fee", "Coffee");
        assert!(
            read_titled(&other, &rows, None)
                .unread_fee_columns
                .is_empty()
        );
    }

    /// Sans ligne ignorée, pas de titre, donc pas d'avertissement (dit au manuel).
    #[test]
    fn no_title_row_no_warning() {
        let mut p = profile(None);
        p.header_row_count = 0;
        let csv = row("12:00:00", "Cash", "-50.00", "1.50");
        match parse_csv_collect(csv.as_bytes(), &p) {
            ParseCsvOutcome::AllValid(s) => assert!(s.unread_fee_columns.is_empty()),
            other => panic!("AllValid attendu : {other:?}"),
        }
    }

    #[test]
    fn fee_titles_in_four_languages() {
        let mut wrong = Vec::new();
        for t in [
            "Fee",
            "FEES",
            "Total fees (CHF)",
            "Frais",
            "Frais de transaction",
            "Gebühr",
            "GEBÜHREN",
            "Gebu\u{0308}hren",
            "Gebuehr",
            "Transaktionsgebühr",
            "Commissione",
            "Commissioni",
            "Spese",
            "Spesen",
            "Bankspesen",
            "Transaktionskosten",
            "Costi",
            "Costo operazione",
            "TransactionFee",
            "Cost",
            "Costs",
            "Total fees",
            "Coût",
            "Coûts de transaction",
            "Frais du data center",
            "Data centre fees",
        ] {
            if !looks_like_fee(t) {
                wrong.push(t);
            }
        }
        for t in [
            "Amount",
            "Balance",
            "Coffee",
            "Solde",
            "Betrag",
            "Feedback",
            "Date des frais",
            "Spesendatum",
            "Data commissione",
            "Centro di costo",
            "Centre de frais",
            "Kostenstelle",
            "Cost center",
            "Cost centre code",
            "Coût, centre",
            "Data center",
            "Costa",
            "Cost basis",
            "Total cost",
            "Total costs (CHF)",
            "Coût total",
            "Fee date",
        ] {
            if looks_like_fee(t) {
                wrong.push(t);
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
}
