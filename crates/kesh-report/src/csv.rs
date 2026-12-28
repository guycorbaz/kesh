//! Sérialiseur CSV des 4 rapports comptables — Story 9-2a.
//!
//! Format RFC 4180 + extensions Excel suisse :
//! - UTF-8 + BOM (`\u{FEFF}` en tête) — pour Excel CH/DE qui détecte l'encodage via BOM.
//! - Séparateur `;` (PAS la virgule — convention Excel CH/DE).
//! - Terminator `\r\n` (CRLF).
//! - Format décimal ISO point + **toujours 2 décimales**, **arrondies au centime**
//!   (`kesh_core::types::format_two_decimals` : l'équidistant loin de zéro, comme à l'écran).
//! - Dates ISO 8601 `YYYY-MM-DD` (machine-readable).
//! - Escaping automatique (RFC 4180) géré par `csv 1.3`.
//!
//! Cas rapport vide (T3.5 + Pass 1 ECH-M1) : **écrit uniquement la ligne d'en-tête**
//! sans data rows. Le frontend détecte le cas vide via le nombre de lignes du blob.

use std::io::Write;

use kesh_core::csv::csv_sanitize;
use kesh_core::types::format_two_decimals;
use rust_decimal::Decimal;

use crate::aged_receivables::AgedReceivables;
use crate::balance_sheet::{AccountBalance, BalanceSheet};
use crate::errors::ReportError;
use crate::general_ledger::{FiscalYearBreak, GeneralLedger};
use crate::groupes::{
    AvecGroupes, GenreLigne, Grouping, LigneBalanceGroupee, LigneGroupeeAffichee, LigneRapport,
    PositionSousTotal, SUFFIXE_COMPTES_SEULS, SectionsBilan, SectionsResultat,
};
use crate::income_statement::IncomeStatement;
use crate::journal_report::JournalReport;
use crate::pdf::format_exchange_rate;
use crate::trial_balance::TrialBalance;

/// Octets UTF-8 du BOM (`\u{FEFF}`).
const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// Une cellule **texte** passée par l'échappement commun des CSV
/// ([`kesh_core::csv::csv_sanitize`], Story 37-5) : libellés d'écriture, noms
/// et numéros de compte, noms de contact et de projet, nom d'exercice. Jamais
/// un montant : `-12.50` doit rester un nombre pour le tableur.
fn txt(s: &str) -> String {
    csv_sanitize(s.to_owned())
}

/// Helper interne — construit un `csv::Writer` configuré (séparateur `;`, terminator CRLF).
fn make_writer<W: Write>(writer: W) -> csv::Writer<W> {
    csv::WriterBuilder::new()
        .delimiter(b';')
        .terminator(csv::Terminator::CRLF)
        .from_writer(writer)
}

/// Formate un Decimal au format ISO décimal point, **toujours 2 décimales** (T3.6 +
/// Pass 1 ECH-H5 — sinon Excel auto-type colonne mixte casse), **arrondies au
/// centime** loin de zéro (`10.0050` → `10.01`, Story 48-11, #1245).
fn format_amount_iso(amount: Decimal) -> String {
    format_two_decimals(amount)
}

/// Montant **en devise** (Story 37-4, AC-5) : la somme exacte (4 décimales
/// stockées), au format des colonnes CHF (point décimal, sans séparateur de
/// milliers : un tableur ne relit pas `1'233.57`) ; l'arrondi est celui de
/// [`format_amount_iso`].
fn format_currency_amount_iso(amount: Decimal) -> String {
    format_amount_iso(amount)
}

/// Écrit un enregistrement : les colonnes de base, puis, si le rapport contient
/// un compte en devise, ses colonnes en devise (Story 37-4, AC-5). Sans
/// colonnes en devise, l'enregistrement est celui d'avant, octet pour octet.
fn write_fx_record<W: Write>(
    wtr: &mut csv::Writer<W>,
    base: &[&str],
    extra: Option<Vec<String>>,
) -> Result<(), ReportError> {
    let mut rec: Vec<&str> = base.to_vec();
    if let Some(extra) = &extra {
        rec.extend(extra.iter().map(String::as_str));
    }
    wtr.write_record(&rec).map_err(map_csv_err)
}

/// En-têtes en devise du bilan et du compte de résultat (`None` sans compte en
/// devise dans le rapport).
fn balance_header_extra(fx: bool) -> Option<Vec<String>> {
    fx.then(|| vec!["Devise".to_string(), "SoldeDevise".to_string()])
}

/// Colonnes en devise d'une ligne du bilan ou du compte de résultat : la devise
/// et le solde d'un compte en devise, vides pour un compte CHF ou une ligne de
/// total (`ab = None`), absentes sans compte en devise dans le rapport.
fn balance_row_extra(ab: Option<&AccountBalance>, fx: bool) -> Option<Vec<String>> {
    fx.then(
        || match ab.and_then(|a| a.currency.as_ref().map(|c| (a, c))) {
            Some((a, cur)) => vec![
                cur.clone(),
                a.balance_currency
                    .map(format_currency_amount_iso)
                    .unwrap_or_default(),
            ],
            None => vec![String::new(); 2],
        },
    )
}

/// Une ligne de compte du bilan ou du compte de résultat.
fn write_account_balance<W: Write>(
    wtr: &mut csv::Writer<W>,
    section: &str,
    ab: &AccountBalance,
    fx: bool,
) -> Result<(), ReportError> {
    write_fx_record(
        wtr,
        &[
            section,
            &txt(&ab.account_number),
            &txt(&ab.account_name),
            &format_amount_iso(ab.balance),
        ],
        balance_row_extra(Some(ab), fx),
    )
}

/// Helper : écrit le BOM en tête puis renvoie le writer prêt à recevoir des records.
///
/// Pass 1 code-review H1 : mappe vers `CsvGeneration` (pas `PdfGeneration` —
/// sinon un échec d'écriture du BOM lors d'un export CSV apparaissait à tort
/// comme un « Échec génération PDF » côté UI).
fn write_bom<W: Write>(writer: &mut W) -> Result<(), ReportError> {
    writer
        .write_all(UTF8_BOM)
        .map_err(|e| ReportError::CsvGeneration(format!("csv BOM write: {e}")))
}

/// Génère le CSV du bilan (AC #12).
///
/// Colonnes : `Section;NumeroCompte;NomCompte;Solde` où
/// `Section ∈ {Actifs, Passifs, CapitauxPropres}`. La section `CapitauxPropres`
/// (Story 14-3c) liste d'abord les **comptes physiques de fonds propres**, dans
/// l'ordre par rôle fixé en backend (**sans en-têtes de groupe** — le format linéaire
/// une-ligne-par-compte porte le regroupement par l'ordre), puis **deux lignes
/// calculées** distinctes (Story 14-1) : « Résultat reporté (calculé) »
/// (`retained_earnings`, **omise quand elle est nulle** — correctif
/// fix-bilan-resultat-reporte) + « Résultat de l'exercice » (`equity_result`), enfin
/// `Total capitaux propres`. Les comptes de rôle equity **ne figurent plus** dans
/// `Passifs` (partition D2) — `Total passifs` = dettes réelles seules. Libellés
/// **hardcodés FR-CH** (i18n sérialiseurs déférée, limitation L1/L4/L11 — D3).
pub fn render_balance_sheet_csv<W: Write>(bs: &BalanceSheet, writer: W) -> Result<(), ReportError> {
    rendre_bilan_csv(bs, None, writer)
}

/// Génère le CSV du bilan **tel que l'écran le groupe** (Story 46-3, AC-5) :
/// avec `groupedRows` (46-1), deux colonnes après `Section` — `Niveau` (la
/// profondeur) et `TypeLigne` (`groupe`, `compte`, `propre`, `soustotal`) —
/// et une ligne par ligne groupée ; montants arrondis au centime
/// ([`kesh_core::types::format_two_decimals`], AC-6). Dans la section
/// `CapitauxPropres`, la cellule `NomCompte` d'une ligne qui porte le montant
/// d'un groupe se lit « `<nom> (comptes seuls)` » (Story 74-3). Sans
/// `groupedRows`, c'est [`render_balance_sheet_csv`], à l'octet (AC-2).
pub fn render_grouped_balance_sheet_csv<W: Write>(
    report: &AvecGroupes<BalanceSheet, SectionsBilan>,
    writer: W,
) -> Result<(), ReportError> {
    rendre_bilan_csv(
        &report.rapport,
        report.grouping.as_ref().zip(report.grouped_rows.as_ref()),
        writer,
    )
}

/// La disposition des colonnes d'un CSV du bilan ou du compte de résultat :
/// groupé ou non (colonnes `Niveau;TypeLigne`), en devise ou non (colonnes
/// `Devise;SoldeDevise`).
struct Disposition {
    /// Colonnes `Niveau;TypeLigne` (Story 46-3).
    groupe: bool,
    /// Colonnes `Devise;SoldeDevise` (Story 37-4).
    fx: bool,
}

impl Disposition {
    /// La ligne d'en-tête.
    fn entete<W: Write>(&self, wtr: &mut csv::Writer<W>) -> Result<(), ReportError> {
        self.ecrire(
            wtr,
            "Section",
            Some(["Niveau", "TypeLigne"]),
            ["NumeroCompte", "NomCompte", "Solde"],
            balance_header_extra(self.fx),
        )
    }

    /// Un enregistrement : `section`, puis, en mode groupé, les deux cellules
    /// `groupe` (vides si `None`), puis `reste`, puis les colonnes en devise.
    fn ecrire<W: Write>(
        &self,
        wtr: &mut csv::Writer<W>,
        section: &str,
        groupe: Option<[&str; 2]>,
        reste: [&str; 3],
        extra: Option<Vec<String>>,
    ) -> Result<(), ReportError> {
        let mut base: Vec<&str> = vec![section];
        if self.groupe {
            base.extend(groupe.unwrap_or(["", ""]));
        }
        base.extend(reste);
        write_fx_record(wtr, &base, extra)
    }

    /// Une ligne de total, ou une ligne calculée : `nom` dans `NomCompte`.
    fn total<W: Write>(
        &self,
        wtr: &mut csv::Writer<W>,
        section: &str,
        nom: &str,
        montant: Decimal,
    ) -> Result<(), ReportError> {
        self.ecrire(
            wtr,
            section,
            None,
            ["", nom, &format_amount_iso(montant)],
            balance_row_extra(None, self.fx),
        )
    }
}

/// `TypeLigne` d'une ligne groupée (Story 46-3, AC-5).
fn type_ligne(kind: GenreLigne) -> &'static str {
    match kind {
        GenreLigne::Groupe => "groupe",
        GenreLigne::Compte => "compte",
        GenreLigne::Propre => "propre",
        GenreLigne::SousTotal => "soustotal",
    }
}

/// Les cellules d'une ligne groupée, communes au bilan, au compte de résultat
/// (Story 46-3, AC-5) et à la balance (Story 46-6b).
struct CellulesGroupees {
    /// `Niveau` (la profondeur) et `TypeLigne`.
    groupe: [String; 2],
    /// Numéro et nom, neutralisés par `txt`.
    texte: [String; 2],
    /// Les montants arrondis, ou vides sur le titre d'un groupe ouvert dont le
    /// sous-total est en pied (sa ligne `soustotal` les porte).
    montants: Vec<String>,
    /// Les colonnes en devise, si le rapport en a (`fx`) : la devise et les
    /// montants en devise de la ligne qui en porte et écrit ses montants,
    /// vides sinon.
    devise: Option<Vec<String>>,
}

/// Les cellules de la ligne groupée `l` (règle de rendu de la 46-1,
/// [`LigneGroupeeAffichee::porte_montant`]), montants écrits par
/// [`format_amount_iso`] (arrondis au centime, comme à plat).
fn cellules_groupees<L: LigneGroupeeAffichee>(
    l: &L,
    position: PositionSousTotal,
    fx: bool,
) -> CellulesGroupees {
    let montant = l.porte_montant(position);
    let montants: Vec<String> = l
        .montants()
        .into_iter()
        .map(|v| {
            if montant {
                format_amount_iso(v)
            } else {
                String::new()
            }
        })
        .collect();
    let devise = fx.then(|| match l.devise() {
        Some((cur, en_devise)) if montant => std::iter::once(cur.to_string())
            .chain(en_devise.into_iter().map(format_amount_iso))
            .collect(),
        _ => vec![String::new(); montants.len() + 1],
    });
    CellulesGroupees {
        groupe: [
            l.profondeur().to_string(),
            type_ligne(l.genre()).to_string(),
        ],
        texte: [txt(l.numero()), txt(l.nom())],
        montants,
        devise,
    }
}

/// Les lignes groupées d'une section du bilan ou du compte de résultat
/// ([`cellules_groupees`]) : niveau, type, numéro, nom, solde, puis la devise
/// et le solde en devise.
///
/// `comptes_seuls` (Story 74-3, la seule section `CapitauxPropres` du bilan) :
/// la cellule `NomCompte` d'une ligne qui porte le montant d'un groupe
/// ([`LigneGroupeeAffichee::porte_montant_de_groupe`]) se lit « <nom> (comptes
/// seuls) » ([`SUFFIXE_COMPTES_SEULS`]).
fn write_grouped_rows<W: Write>(
    wtr: &mut csv::Writer<W>,
    d: &Disposition,
    section: &str,
    lignes: &[LigneRapport],
    position: PositionSousTotal,
    comptes_seuls: bool,
) -> Result<(), ReportError> {
    for l in lignes {
        let mut c = cellules_groupees(l, position, d.fx);
        if comptes_seuls && l.porte_montant_de_groupe(position) {
            c.texte[1] = txt(&format!("{} {SUFFIXE_COMPTES_SEULS}", l.nom()));
        }
        let [niveau, type_l] = &c.groupe;
        let [numero, nom] = &c.texte;
        d.ecrire(
            wtr,
            section,
            Some([niveau, type_l]),
            [numero, nom, &c.montants[0]],
            c.devise,
        )?;
    }
    Ok(())
}

/// La disposition d'un CSV du bilan ou du compte de résultat, à plat ou
/// groupé ; `fx` : une ligne (un compte à plat, une ligne groupée) porte une
/// devise.
fn disposition(groupe: bool, fx: bool) -> Disposition {
    Disposition { groupe, fx }
}

/// Le corps d'une section : à plat, une ligne par compte ; groupé, les lignes
/// groupées.
fn write_section_body<W: Write>(
    wtr: &mut csv::Writer<W>,
    d: &Disposition,
    section: &str,
    comptes: &[AccountBalance],
    groupes: Option<(&[LigneRapport], PositionSousTotal)>,
    comptes_seuls: bool,
) -> Result<(), ReportError> {
    match groupes {
        None => {
            for ab in comptes {
                write_account_balance(wtr, section, ab, d.fx)?;
            }
            Ok(())
        }
        Some((lignes, position)) => {
            write_grouped_rows(wtr, d, section, lignes, position, comptes_seuls)
        }
    }
}

/// Le bilan, à plat (`groupes = None`) ou par groupes : un seul rendu, dont
/// seul le corps des sections diffère (Story 46-3, T4).
fn rendre_bilan_csv<W: Write>(
    bs: &BalanceSheet,
    groupes: Option<(&Grouping, &SectionsBilan)>,
    mut writer: W,
) -> Result<(), ReportError> {
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);

    // Story 37-4, AC-5 : `Devise;SoldeDevise` seulement si un compte en devise
    // figure dans le rapport (groupé : si une ligne groupée en porte une) ; les
    // totaux restent en devise principale.
    let fx = match groupes {
        None => bs
            .assets
            .iter()
            .chain(&bs.liabilities)
            .chain(&bs.equity)
            .any(|a| a.currency.is_some()),
        Some((_, s)) => s
            .assets
            .iter()
            .chain(&s.liabilities)
            .chain(&s.equity)
            .any(|l| l.currency.is_some()),
    };
    let d = disposition(groupes.is_some(), fx);
    let section = |f: fn(&SectionsBilan) -> &[LigneRapport]| {
        groupes.map(|(g, s)| (f(s), g.subtotal_position))
    };
    d.entete(&mut wtr)?;

    // Cas rapport vide : header seul, pas de data rows (Pass 1 ECH-M1). Garde
    // centralisée `BalanceSheet::is_empty()` (Story 14-3c P1-F1) — inclut `equity` :
    // un reclassement pur entre comptes de fonds propres (section equity non vide,
    // actifs/passifs/virtuels nuls) n'est PAS vide, sinon on masquerait la section
    // Capitaux propres réellement peuplée.
    if bs.is_empty() {
        wtr.flush().map_err(map_io_err)?;
        return Ok(());
    }

    // Pass 1 code-review M6 (ECH1-M1) : guard chaque section indépendamment
    // — sinon un BS partiel (actifs vides mais passifs présents, ou inverse)
    // affiche un « Total actifs;;;0.00 » phantom alors qu'aucune ligne actif
    // n'a été émise. Idem section Passifs. Une section groupée est vide si et
    // seulement si sa section à plat l'est.
    if !bs.assets.is_empty() {
        write_section_body(
            &mut wtr,
            &d,
            "Actifs",
            &bs.assets,
            section(|s| &s.assets),
            false,
        )?;
        d.total(&mut wtr, "Total actifs", "", bs.total_assets)?;
    }

    if !bs.liabilities.is_empty() {
        write_section_body(
            &mut wtr,
            &d,
            "Passifs",
            &bs.liabilities,
            section(|s| &s.liabilities),
            false,
        )?;
        d.total(&mut wtr, "Total passifs", "", bs.total_liabilities)?;
    }

    // Section Capitaux propres — présentation par rôle (Story 14-3c). D'abord les
    // comptes physiques de fonds propres, dans l'ordre par rôle fixé en backend
    // (une ligne par compte, l'ordre porte le regroupement — pas d'en-tête de groupe
    // dans le format linéaire CSV, AC-C) ; groupé, l'ordre de l'arbre (Story 46-3).
    // Puis les deux lignes **calculées** distinctes
    // (« Résultat reporté (calculé) » marquée calculée pour la distinguer d'un compte
    // physique de rôle RetainedEarnings — collision D1). Le report à-nouveau DOIT figurer
    // dès qu'il est non nul, sinon le bilan exporté est déséquilibré ; nul, il est omis
    // comme au PDF et à l'écran (`shows_retained_earnings_line`, correctif
    // fix-bilan-resultat-reporte) — sans effet sur le total ni l'équation.
    write_section_body(
        &mut wtr,
        &d,
        "CapitauxPropres",
        &bs.equity,
        section(|s| &s.equity),
        true,
    )?;
    if bs.shows_retained_earnings_line() {
        // Arrondie comme la règle qui la montre (revue P1, LOW-1).
        d.total(
            &mut wtr,
            "CapitauxPropres",
            "Résultat reporté (calculé)",
            bs.retained_earnings,
        )?;
    }
    d.total(
        &mut wtr,
        "CapitauxPropres",
        "Résultat de l'exercice",
        bs.equity_result,
    )?;

    // Total capitaux propres = comptes physiques + 2 lignes calculées.
    let total_equity_all = bs.total_equity + bs.retained_earnings + bs.equity_result;
    d.total(&mut wtr, "Total capitaux propres", "", total_equity_all)?;

    // Ligne finale : somme passifs (dettes) + capitaux propres — invariant restructuré
    // (14-3c) : `total_liabilities + total_equity + retained_earnings + equity_result`
    // = ancien total passifs + fonds propres.
    let total_liab_eq = bs.total_liabilities + total_equity_all;
    d.total(
        &mut wtr,
        "Total passifs + capitaux propres",
        "",
        total_liab_eq,
    )?;

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

/// Génère le CSV du compte de résultat (AC #13).
///
/// Colonnes : `Section;NumeroCompte;NomCompte;Solde` où
/// `Section ∈ {Produits, Charges}`. Ligne finale `ResultatNet;;;<somme>`.
pub fn render_income_statement_csv<W: Write>(
    is_: &IncomeStatement,
    writer: W,
) -> Result<(), ReportError> {
    rendre_resultat_csv(is_, None, writer)
}

/// Génère le CSV du compte de résultat tel que l'écran le groupe (Story 46-3,
/// AC-5) : même régime que [`render_grouped_balance_sheet_csv`].
pub fn render_grouped_income_statement_csv<W: Write>(
    report: &AvecGroupes<IncomeStatement, SectionsResultat>,
    writer: W,
) -> Result<(), ReportError> {
    rendre_resultat_csv(
        &report.rapport,
        report.grouping.as_ref().zip(report.grouped_rows.as_ref()),
        writer,
    )
}

/// Le compte de résultat, à plat ou par groupes (Story 46-3, T4).
fn rendre_resultat_csv<W: Write>(
    is_: &IncomeStatement,
    groupes: Option<(&Grouping, &SectionsResultat)>,
    mut writer: W,
) -> Result<(), ReportError> {
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);

    // Story 37-4, AC-5 : même règle de colonnes que le bilan.
    let fx = match groupes {
        None => is_
            .revenues
            .iter()
            .chain(&is_.expenses)
            .any(|a| a.currency.is_some()),
        Some((_, s)) => s
            .revenues
            .iter()
            .chain(&s.expenses)
            .any(|l| l.currency.is_some()),
    };
    let d = disposition(groupes.is_some(), fx);
    let section = |f: fn(&SectionsResultat) -> &[LigneRapport]| {
        groupes.map(|(g, s)| (f(s), g.subtotal_position))
    };
    d.entete(&mut wtr)?;

    if is_.revenues.is_empty() && is_.expenses.is_empty() {
        wtr.flush().map_err(map_io_err)?;
        return Ok(());
    }

    // Pass 1 code-review M6 (ECH1-M1) : guard chaque section indépendamment
    // pour éviter un « Total produits;;;0.00 » / « Total charges;;;0.00 »
    // phantom quand une seule des deux sections est non-vide.
    if !is_.revenues.is_empty() {
        write_section_body(
            &mut wtr,
            &d,
            "Produits",
            &is_.revenues,
            section(|s| &s.revenues),
            false,
        )?;
        d.total(&mut wtr, "Total produits", "", is_.total_revenues)?;
    }

    if !is_.expenses.is_empty() {
        write_section_body(
            &mut wtr,
            &d,
            "Charges",
            &is_.expenses,
            section(|s| &s.expenses),
            false,
        )?;
        d.total(&mut wtr, "Total charges", "", is_.total_expenses)?;
    }

    // Résultat net : utile même si une section est vide (= total_revenues -
    // total_expenses, donc reflète le rapport réel).
    d.total(&mut wtr, "ResultatNet", "", is_.net_result)?;

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

/// Génère le CSV de la balance des comptes (AC #14).
///
/// Colonnes : `NumeroCompte;NomCompte;SoldeOuverture;TotalDebit;TotalCredit;SoldeCloture`
/// — Story 25-5-b (#385) : la colonne `Solde` (net des mouvements, pris pour un
/// solde de compte) est **remplacée** par l'ouverture et la clôture. Après les
/// comptes, la ligne calculée du résultat reporté (numéro vide, comme au bilan),
/// puis la ligne `Total` (mouvements ; ouverture et clôture vides).
pub fn render_trial_balance_csv<W: Write>(tb: &TrialBalance, writer: W) -> Result<(), ReportError> {
    rendre_balance_csv(tb, None, writer)
}

/// Génère le CSV de la balance **telle que l'écran la groupe** (Story 46-6b,
/// AC-2) : avec `groupedRows` (46-6a), deux colonnes en **tête** — `Niveau` et
/// `TypeLigne`, là où se placerait une colonne `Section`, que la balance n'a
/// pas — et une ligne par ligne groupée, aux mêmes valeurs et à la même règle
/// de rendu que le bilan ([`cellules_groupees`]) ; montants arrondis au
/// centime ([`kesh_core::types::format_two_decimals`]). Les colonnes en devise
/// paraissent si une ligne groupée porte une devise ; un groupe en devise
/// unique les remplit comme un compte. Les lignes du résultat reporté et
/// `Total` restent ce qu'elles sont, `Niveau;TypeLigne` vides. Sans
/// `groupedRows`, c'est [`render_trial_balance_csv`], à l'octet (AC-3).
pub fn render_grouped_trial_balance_csv<W: Write>(
    report: &AvecGroupes<TrialBalance, Vec<LigneBalanceGroupee>>,
    writer: W,
) -> Result<(), ReportError> {
    rendre_balance_csv(
        &report.rapport,
        report.grouping.as_ref().zip(report.grouped_rows.as_deref()),
        writer,
    )
}

/// Un enregistrement de la balance : en mode groupé (`groupe`), les deux
/// cellules `tete` (`Niveau`, `TypeLigne`) d'abord ; puis `base` et les
/// colonnes en devise. À plat, l'enregistrement d'avant la Story 46-6b.
fn write_tb_record<W: Write>(
    wtr: &mut csv::Writer<W>,
    groupe: bool,
    tete: [&str; 2],
    base: &[&str],
    extra: Option<Vec<String>>,
) -> Result<(), ReportError> {
    let mut rec: Vec<&str> = Vec::with_capacity(base.len() + 2);
    if groupe {
        rec.extend(tete);
    }
    rec.extend_from_slice(base);
    write_fx_record(wtr, &rec, extra)
}

/// La balance, à plat (`groupes = None`) ou par groupes : un seul rendu, dont
/// seuls les colonnes de tête, le corps et l'arrondi diffèrent (Story 46-6b).
fn rendre_balance_csv<W: Write>(
    tb: &TrialBalance,
    groupes: Option<(&Grouping, &[LigneBalanceGroupee])>,
    mut writer: W,
) -> Result<(), ReportError> {
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);
    let groupe = groupes.is_some();

    // Story 37-4, AC-5 : colonnes en devise seulement si un compte en devise
    // figure dans le rapport (groupé : si une ligne groupée en porte une, comme
    // au bilan) ; aucune ligne de total en devise (devises mêlées).
    let fx = match groupes {
        None => tb.rows.iter().any(|r| r.currency.is_some()),
        Some((_, lignes)) => lignes.iter().any(|l| l.currency.is_some()),
    };
    let vides = || fx.then(|| vec![String::new(); 5]);
    write_tb_record(
        &mut wtr,
        groupe,
        ["Niveau", "TypeLigne"],
        &[
            "NumeroCompte",
            "NomCompte",
            "SoldeOuverture",
            "TotalDebit",
            "TotalCredit",
            "SoldeCloture",
        ],
        fx.then(|| {
            [
                "Devise",
                "SoldeOuvertureDevise",
                "TotalDebitDevise",
                "TotalCreditDevise",
                "SoldeClotureDevise",
            ]
            .map(String::from)
            .to_vec()
        }),
    )?;

    // Cas rapport vide : en-tête seul, à plat comme groupé.
    if tb.rows.is_empty() {
        wtr.flush().map_err(map_io_err)?;
        return Ok(());
    }

    match groupes {
        None => {
            for row in &tb.rows {
                let extra = match &row.currency {
                    Some(cur) if fx => Some(vec![
                        cur.clone(),
                        row.opening_currency
                            .map(format_currency_amount_iso)
                            .unwrap_or_default(),
                        row.total_debit_currency
                            .map(format_currency_amount_iso)
                            .unwrap_or_default(),
                        row.total_credit_currency
                            .map(format_currency_amount_iso)
                            .unwrap_or_default(),
                        row.closing_currency
                            .map(format_currency_amount_iso)
                            .unwrap_or_default(),
                    ]),
                    _ => vides(),
                };
                write_fx_record(
                    &mut wtr,
                    &[
                        &txt(&row.account_number),
                        &txt(&row.account_name),
                        &format_amount_iso(row.opening_balance),
                        &format_amount_iso(row.total_debit),
                        &format_amount_iso(row.total_credit),
                        &format_amount_iso(row.closing_balance),
                    ],
                    extra,
                )?;
            }
        }
        Some((g, lignes)) => {
            for l in lignes {
                let c = cellules_groupees(l, g.subtotal_position, fx);
                let mut base: Vec<&str> = c.groupe.iter().map(String::as_str).collect();
                base.extend(c.texte.iter().map(String::as_str));
                base.extend(c.montants.iter().map(String::as_str));
                write_fx_record(&mut wtr, &base, c.devise)?;
            }
        }
    }

    // Ligne calculée : libellé fixe, comme au CSV du bilan.
    let retained = format_amount_iso(tb.retained_earnings);
    write_tb_record(
        &mut wtr,
        groupe,
        ["", ""],
        &[
            "",
            "Résultat reporté (calculé)",
            &retained,
            "",
            "",
            &retained,
        ],
        vides(),
    )?;

    write_tb_record(
        &mut wtr,
        groupe,
        ["", ""],
        &[
            "Total",
            "",
            "",
            &format_amount_iso(tb.total_debit),
            &format_amount_iso(tb.total_credit),
            "",
        ],
        vides(),
    )?;

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

/// Génère le CSV des journaux (AC #15, #16).
///
/// Colonnes : `Journal;DateEcriture;NumeroEcriture;Description;NumeroCompte;NomCompte;Debit;Credit`.
/// Une ligne par `journal_entry_line`. Ordre déterminé par
/// `Journal ASC, entry_date ASC, journal_entry_id ASC, line_order ASC`
/// (déjà appliqué côté SQL Story 9-1).
pub fn render_journal_report_csv<W: Write>(
    jr: &JournalReport,
    mut writer: W,
) -> Result<(), ReportError> {
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);

    wtr.write_record([
        "Journal",
        "DateEcriture",
        "NumeroEcriture",
        "Description",
        "NumeroCompte",
        "NomCompte",
        "Debit",
        "Credit",
    ])
    .map_err(map_csv_err)?;

    let is_empty = jr.journals.iter().all(|s| s.entries.is_empty());
    if is_empty {
        wtr.flush().map_err(map_io_err)?;
        return Ok(());
    }

    for section in &jr.journals {
        for entry in &section.entries {
            for line in &entry.lines {
                wtr.write_record([
                    section.journal.as_str(),
                    &entry.entry_date.format("%Y-%m-%d").to_string(),
                    &entry.entry_number.to_string(),
                    &txt(&entry.description),
                    &txt(&line.account_number),
                    &txt(&line.account_name),
                    &format_amount_iso(line.debit),
                    &format_amount_iso(line.credit),
                ])
                .map_err(map_csv_err)?;
            }
        }
    }

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Mappers d'erreur internes
// ---------------------------------------------------------------------------

/// Génère le CSV de la balance âgée des créances clients (Story 21-7, AC 6).
///
/// Colonnes : `Contact;Non échu;1-30;31-60;61-90;90+;Total`. Une ligne par
/// contact, puis une ligne « Total général » (les `totals`). En-têtes **français
/// en dur** (patron des `render_*_csv`, dont `render_vat_form_csv` : aucun n'a de
/// paramètre locale, i18n exports déférée v0.2). Rapport vide → en-tête seul.
pub fn render_aged_receivables_csv<W: Write>(
    report: &AgedReceivables,
    mut writer: W,
) -> Result<(), ReportError> {
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);

    wtr.write_record([
        "Contact",
        "Non échu",
        "1-30",
        "31-60",
        "61-90",
        "90+",
        "Total",
    ])
    .map_err(map_csv_err)?;

    // Cas rapport vide : header seul, pas de data rows (pattern par renderer).
    if report.rows.is_empty() {
        wtr.flush().map_err(map_io_err)?;
        return Ok(());
    }

    for row in &report.rows {
        wtr.write_record([
            &txt(&row.contact_name),
            &format_amount_iso(row.buckets.not_due),
            &format_amount_iso(row.buckets.days_1_to_30),
            &format_amount_iso(row.buckets.days_31_to_60),
            &format_amount_iso(row.buckets.days_61_to_90),
            &format_amount_iso(row.buckets.days_over_90),
            &format_amount_iso(row.buckets.total),
        ])
        .map_err(map_csv_err)?;
    }

    // Ligne « Total général » (les totaux sommés en Rust).
    wtr.write_record([
        "Total général",
        &format_amount_iso(report.totals.not_due),
        &format_amount_iso(report.totals.days_1_to_30),
        &format_amount_iso(report.totals.days_31_to_60),
        &format_amount_iso(report.totals.days_61_to_90),
        &format_amount_iso(report.totals.days_over_90),
        &format_amount_iso(report.totals.total),
    ])
    .map_err(map_csv_err)?;

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

/// Génère le CSV du rapport « Dépenses par projet » (Story 19-6a).
///
/// Colonnes : `Projet;SousProjet;NumeroCompte;NomCompte;Montant`. Une ligne par
/// (section, compte), un sous-total par section, un total général. Le drill-down
/// (écritures) n'est PAS exporté en CSV (réservé à l'affichage/JSON).
pub fn render_project_expenses_csv<W: Write>(
    report: &crate::project_report::ProjectExpensesReport,
    mut writer: W,
) -> Result<(), ReportError> {
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);

    wtr.write_record([
        "Projet",
        "SousProjet",
        "NumeroCompte",
        "NomCompte",
        "Montant",
    ])
    .map_err(map_csv_err)?;

    let root_label = txt(&format!(
        "{} — {}",
        report.project.code, report.project.name
    ));

    for section in &report.sections {
        let sub_label = if section.is_root {
            String::new()
        } else {
            txt(&format!(
                "{} — {}",
                section.project.code, section.project.name
            ))
        };
        for row in &section.rows {
            wtr.write_record([
                &root_label,
                &sub_label,
                &txt(&row.account_number),
                &txt(&row.account_name),
                &format_amount_iso(row.amount),
            ])
            .map_err(map_csv_err)?;
        }
        wtr.write_record([
            &root_label,
            &sub_label,
            "",
            "Sous-total",
            &format_amount_iso(section.subtotal),
        ])
        .map_err(map_csv_err)?;
    }

    wtr.write_record([
        &root_label,
        "",
        "",
        "Total dépenses",
        &format_amount_iso(report.grand_total),
    ])
    .map_err(map_csv_err)?;

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

/// Formate un rendement `Option<Decimal>` en `"xx.xx%"` ou `"—"` (Story 19-6b).
fn format_rendement(pct: Option<Decimal>) -> String {
    match pct {
        Some(p) => format!("{}%", format_two_decimals(p)),
        None => "—".to_string(),
    }
}

/// Génère le CSV du rapport « Rendement par projet » (Story 19-6b).
///
/// Colonnes : `Projet;SousProjet;CoutInvesti;Revenus;ResultatNet;RendementPct`.
/// Une ligne par section + une ligne total.
pub fn render_project_return_csv<W: Write>(
    report: &crate::project_report::ProjectReturnReport,
    mut writer: W,
) -> Result<(), ReportError> {
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);

    wtr.write_record([
        "Projet",
        "SousProjet",
        "CoutInvesti",
        "Revenus",
        "ResultatNet",
        "RendementPct",
    ])
    .map_err(map_csv_err)?;

    let root_label = txt(&format!(
        "{} — {}",
        report.project.code, report.project.name
    ));
    for section in &report.sections {
        let sub_label = if section.is_root {
            String::new()
        } else {
            txt(&format!(
                "{} — {}",
                section.project.code, section.project.name
            ))
        };
        wtr.write_record([
            &root_label,
            &sub_label,
            &format_amount_iso(section.cout_investi),
            &format_amount_iso(section.revenus),
            &format_amount_iso(section.resultat_net),
            &format_rendement(section.rendement_pct),
        ])
        .map_err(map_csv_err)?;
    }
    wtr.write_record([
        &root_label,
        "Total",
        &format_amount_iso(report.totals.cout_investi),
        &format_amount_iso(report.totals.revenus),
        &format_amount_iso(report.totals.resultat_net),
        &format_rendement(report.totals.rendement_pct),
    ])
    .map_err(map_csv_err)?;

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

/// Pass 1 code-review H1 : mappent vers `CsvGeneration` (pas `PdfGeneration`).
/// Cf. commentaire `write_bom` ci-dessus pour le contexte.
fn map_csv_err(e: csv::Error) -> ReportError {
    ReportError::CsvGeneration(format!("csv write: {e}"))
}

fn map_io_err(e: std::io::Error) -> ReportError {
    ReportError::CsvGeneration(format!("csv io flush: {e}"))
}

/// Rend le grand livre en CSV.
///
/// ⚠️ **L'ouverture et la clôture sont des LIGNES, pas des métadonnées hors
/// tableau** : un CSV doit rester réconciliable dans un tableur, où l'on
/// additionne une colonne. Une ouverture reléguée en en-tête obligerait à la
/// ressaisir à la main. Les **ruptures d'exercice** aussi, sans débit ni
/// crédit : sur un compte de résultat dont la période franchit une fin
/// d'exercice, la clôture est l'ouverture plus les mouvements **moins** le solde
/// de chaque exercice clos (#778).
///
/// Une section par compte, séparée par une ligne vide — le compte est répété sur
/// chaque ligne pour que le fichier reste filtrable et triable.
pub fn render_general_ledger_csv<W: Write>(
    ledger: &GeneralLedger,
    mut writer: W,
) -> Result<(), ReportError> {
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);

    // Story 37-4, AC-5 : six colonnes en devise, seulement si le rapport contient
    // un compte en devise — sinon la sortie reste celle d'avant, octet pour octet.
    let fx = ledger.sections.iter().any(|s| s.currency.is_some());
    write_fx_record(
        &mut wtr,
        &[
            "NumeroCompte",
            "NomCompte",
            "Date",
            "Piece",
            "Exercice",
            "Journal",
            "Libelle",
            "Contrepartie",
            "Debit",
            "Credit",
            "SoldeProgressif",
        ],
        fx.then(|| {
            [
                "Devise",
                "DebitDevise",
                "CreditDevise",
                "Cours",
                "SoldeProgressifDevise",
                "MentionDevise",
            ]
            .map(String::from)
            .to_vec()
        }),
    )?;

    for section in &ledger.sections {
        // Colonnes en devise d'une ligne de la section : vides pour un compte
        // CHF (dans un rapport qui en contient un en devise), absentes s'il n'y
        // en a aucun. `cols` = [débit, crédit, cours, solde, mention].
        let extra = |cols: [String; 5]| -> Option<Vec<String>> {
            fx.then(|| match &section.currency {
                Some(cur) => std::iter::once(cur.clone()).chain(cols).collect(),
                None => vec![String::new(); 6],
            })
        };
        let solde_fx = |v: Option<Decimal>| v.map(format_currency_amount_iso).unwrap_or_default();
        let vide = String::new;

        // Ligne d'ouverture — le report d'entrée de période.
        write_fx_record(
            &mut wtr,
            &[
                &txt(&section.account_number),
                &txt(&section.account_name),
                &ledger.period.from.format("%Y-%m-%d").to_string(),
                "",
                "",
                "",
                "Solde d'ouverture",
                "",
                "",
                "",
                &format_amount_iso(section.opening),
            ],
            extra([
                vide(),
                vide(),
                vide(),
                solde_fx(section.opening_currency),
                vide(),
            ]),
        )?;

        // Rupture d'exercice : une ligne sans débit ni crédit, qui porte le solde
        // de l'exercice clos. Sans elle, le solde progressif d'un compte de
        // résultat retomberait à zéro sans explication, et la clôture ne
        // s'expliquerait plus par l'ouverture et les mouvements (#777, #778).
        let write_break = |wtr: &mut csv::Writer<W>, brk: &FiscalYearBreak| {
            write_fx_record(
                wtr,
                &[
                    &txt(&section.account_number),
                    &txt(&section.account_name),
                    &brk.date.format("%Y-%m-%d").to_string(),
                    "",
                    "",
                    "",
                    "Clôture de l'exercice — le solde repart de zéro",
                    "",
                    "",
                    "",
                    &format_amount_iso(brk.closing_balance),
                ],
                extra([
                    vide(),
                    vide(),
                    vide(),
                    solde_fx(brk.closing_balance_currency),
                    vide(),
                ]),
            )
        };

        for (idx, line) in section.lines.iter().enumerate() {
            if let Some(brk) = section.break_before(idx) {
                write_break(&mut wtr, brk)?;
            }
            let cours = line.exchange_rate.map(format_exchange_rate);
            // Une réévaluation se lit « Réévaluation au cours X », sans montant
            // en devise (AC-2) — libellé littéral, comme les autres du CSV.
            let (debit_fx, credit_fx, mention) = if line.is_revaluation() {
                (
                    vide(),
                    vide(),
                    format!(
                        "Réévaluation au cours {}",
                        cours.clone().unwrap_or_default()
                    ),
                )
            } else {
                (
                    solde_fx(line.debit_currency),
                    solde_fx(line.credit_currency),
                    vide(),
                )
            };
            write_fx_record(
                &mut wtr,
                &[
                    &txt(&section.account_number),
                    &txt(&section.account_name),
                    &line.entry_date.format("%Y-%m-%d").to_string(),
                    &line.entry_number.to_string(),
                    &txt(&line.fiscal_year_name),
                    &line.journal,
                    &txt(&line.description),
                    &txt(&line.counterpart.join(" ")),
                    &format_amount_iso(line.debit),
                    &format_amount_iso(line.credit),
                    &format_amount_iso(line.running_balance),
                ],
                extra([
                    debit_fx,
                    credit_fx,
                    cours.unwrap_or_default(),
                    solde_fx(line.running_balance_currency),
                    mention,
                ]),
            )?;
        }
        for brk in section.trailing_breaks() {
            write_break(&mut wtr, brk)?;
        }

        // Total des mouvements, puis clôture.
        write_fx_record(
            &mut wtr,
            &[
                &txt(&section.account_number),
                &txt(&section.account_name),
                "",
                "",
                "",
                "",
                "Total des mouvements",
                "",
                &format_amount_iso(section.total_debit),
                &format_amount_iso(section.total_credit),
                "",
            ],
            extra([
                solde_fx(section.total_debit_currency),
                solde_fx(section.total_credit_currency),
                vide(),
                vide(),
                vide(),
            ]),
        )?;

        write_fx_record(
            &mut wtr,
            &[
                &txt(&section.account_number),
                &txt(&section.account_name),
                &ledger.period.to.format("%Y-%m-%d").to_string(),
                "",
                "",
                "",
                "Solde de clôture",
                "",
                "",
                "",
                &format_amount_iso(section.closing),
            ],
            extra([
                vide(),
                vide(),
                vide(),
                solde_fx(section.closing_currency),
                vide(),
            ]),
        )?;
    }

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

/// Génère le CSV du plan comptable (Story 100-1, #2056).
///
/// Colonnes **fixes**, qui ne changent pas avec la langue (décision de Guy du
/// 2026-12-11, Q6) : `Niveau;NumeroCompte;NomCompte;Type;Etat`. `Niveau` = la
/// profondeur dans l'arbre (0 = racine), les lignes dans l'ordre d'arbre ;
/// `Type` = `actif | passif | produit | charge` ; `Etat` = `ouvert | archive`.
/// Les noms de comptes sortent tels que saisis, par `txt()`. Plan vide : l'en-tête
/// seul.
pub fn render_plan_comptable_csv<W: Write>(
    lignes: &[crate::plan_comptable::LignePlan],
    mut writer: W,
) -> Result<(), ReportError> {
    use kesh_db::entities::AccountType;
    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);
    wtr.write_record(["Niveau", "NumeroCompte", "NomCompte", "Type", "Etat"])
        .map_err(map_csv_err)?;
    for l in lignes {
        let type_compte = match l.account_type {
            AccountType::Asset => "actif",
            AccountType::Liability => "passif",
            AccountType::Revenue => "produit",
            AccountType::Expense => "charge",
        };
        wtr.write_record([
            l.niveau.to_string().as_str(),
            txt(&l.numero).as_str(),
            txt(&l.nom).as_str(),
            type_compte,
            if l.archive { "archive" } else { "ouvert" },
        ])
        .map_err(map_csv_err)?;
    }
    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

// ============================================================================
// Story 83-2a — le formulaire de décompte de la TVA : les lignes comptées
// ============================================================================

/// En-tête du CSV du formulaire de décompte, en français comme tous les CSV.
/// Story 86-5b (AC-19, C-5b-7) : `Activité` ajoutée **en dernière position**
/// (un lecteur qui lit les colonnes par rang ne casse pas).
const EN_TETE_FORMULAIRE_TVA: [&str; 20] = [
    "Chiffre",
    "Taux",
    "Partie",
    "Montant",
    "Date",
    "Écriture",
    "Journal",
    "Compte",
    "Intitulé",
    "Code TVA",
    "Rôle",
    "Groupe",
    "Débit",
    "Crédit",
    "Base déclarée",
    "Libellé",
    "Avertissement",
    "ID ligne",
    "ID écriture",
    "Activité",
];

/// Un montant **exact** (C-2-20) : notation ISO, deux décimales au moins et
/// autant que la valeur en porte (au plus quatre, `DECIMAL(19,4)`), **sans
/// arrondi** — le CSV est l'instrument de contrôle « Σ des lignes = chiffre »,
/// qu'un arrondi au centime de chaque ligne fausserait. Seule aide de ce
/// format.
fn format_montant_exact(montant: Decimal) -> String {
    let mut m = montant.normalize();
    if m.is_zero() {
        m = Decimal::ZERO;
    }
    if m.scale() < 2 {
        m.rescale(2);
    }
    m.to_string()
}

/// Le rang d'un chiffre dans l'ordre du formulaire : celui de `figures` (la
/// liste de la méthode du formulaire, `chiffres_de_la_methode`, Story 86-5b
/// AC-19), les chiffres par taux ou par activité (3xx, 38x) à leur rang
/// numérique, avant le premier chiffre du formulaire qui les suit.
fn rang_du_chiffre(chiffres: &[u16], chiffre: u16) -> (usize, u16) {
    let rang = chiffres
        .iter()
        .position(|c| *c >= chiffre)
        .unwrap_or(chiffres.len());
    (rang, chiffre)
}

/// Génère le CSV des lignes comptées du formulaire de décompte (Story 83-2a,
/// AC-6) : **un enregistrement par contribution** d'une ligne (une ligne qui
/// contribue à deux chiffres en donne deux), dans l'ordre du formulaire (par
/// chiffre, rang de l'activité dans `suppliesPerActivity` — une contribution
/// sans activité au rang 0 —, taux décroissant, puis ordre de `lines`), puis un
/// enregistrement par ligne **sans contribution** (`Chiffre`, `Taux`, `Partie`,
/// `Montant` vides).
///
/// Story 86-5b (AC-19) — `Activité` porte le numéro de l'activité d'une
/// contribution d'activité (celui de la ligne par activité désignée par
/// `activityId`), vide pour toute autre contribution, pour une activité absente
/// de `suppliesPerActivity` et pour un enregistrement sans contribution.
///
/// `Avertissement` porte, sur chaque enregistrement d'une ligne, les codes de
/// tous les avertissements qui la nomment (`lineId`), dans l'ordre de
/// `CodeAvertissementFormulaire::ALL`, séparés par `, `. Un avertissement sans
/// ligne, ou dont la ligne n'est pas à `lines`, n'a pas d'enregistrement.
/// Montants exacts ; cellules texte neutralisées par [`txt`]. Aucune ligne de
/// total. Formulaire sans ligne → en-tête seul.
pub fn render_vat_form_csv<W: Write>(
    form: &kesh_core::accounting::vat_form::FormulaireTva,
    mut writer: W,
) -> Result<(), ReportError> {
    use kesh_core::accounting::vat_form::{CodeAvertissementFormulaire, chiffres_de_la_methode};
    use std::collections::HashMap;

    let chiffres = chiffres_de_la_methode(form.method);
    let activites = form.supplies_per_activity.as_deref().unwrap_or_default();
    // Le rang (1 + position) et le numéro d'une activité, par son identifiant.
    let activite = |id: Option<i64>| {
        id.and_then(|id| {
            activites
                .iter()
                .position(|a| a.activity_id == id)
                .map(|i| (i + 1, activites[i].activity_number.as_str()))
        })
    };

    write_bom(&mut writer)?;
    let mut wtr = make_writer(writer);
    wtr.write_record(EN_TETE_FORMULAIRE_TVA)
        .map_err(map_csv_err)?;

    let rang_du_code = |c: &CodeAvertissementFormulaire| {
        CodeAvertissementFormulaire::ALL
            .iter()
            .position(|x| x == c)
            .unwrap_or(usize::MAX)
    };
    let mut codes: HashMap<i64, Vec<CodeAvertissementFormulaire>> = HashMap::new();
    for w in &form.warnings {
        if let Some(id) = w.line_id {
            codes.entry(id).or_default().push(w.code);
        }
    }
    let codes: HashMap<i64, String> = codes
        .into_iter()
        .map(|(id, mut v)| {
            v.sort_by_key(rang_du_code);
            v.dedup();
            let texte: Vec<&str> = v.iter().map(|c| c.as_str()).collect();
            (id, texte.join(", "))
        })
        .collect();

    let mut contributions: Vec<(usize, usize)> = form
        .lines
        .iter()
        .enumerate()
        .flat_map(|(i, l)| (0..l.contributions.len()).map(move |j| (i, j)))
        .collect();
    contributions.sort_by_key(|&(i, j)| {
        let c = &form.lines[i].contributions[j];
        (
            rang_du_chiffre(chiffres, c.chiffre),
            activite(c.activity_id).map_or(0, |(rang, _)| rang),
            std::cmp::Reverse(c.rate),
            i,
            j,
        )
    });

    let ecrire = |wtr: &mut csv::Writer<W>,
                  l: &kesh_core::accounting::vat_form::LigneDuFormulaire,
                  tete: [String; 4],
                  numero_d_activite: &str|
     -> Result<(), ReportError> {
        let [chiffre, taux, partie, montant] = tete;
        wtr.write_record([
            chiffre,
            taux,
            partie,
            montant,
            l.entry_date.format("%Y-%m-%d").to_string(),
            l.entry_number.to_string(),
            txt(l.journal.as_str()),
            txt(&l.account_number),
            txt(&l.account_name),
            txt(&l.vat_code),
            l.vat_role.as_str().to_string(),
            l.vat_group.to_string(),
            format_montant_exact(l.debit),
            format_montant_exact(l.credit),
            l.declared_base
                .map(format_montant_exact)
                .unwrap_or_default(),
            txt(&l.description),
            txt(codes.get(&l.line_id).map_or("", String::as_str)),
            l.line_id.to_string(),
            l.entry_id.to_string(),
            txt(numero_d_activite),
        ])
        .map_err(map_csv_err)
    };

    for (i, j) in contributions {
        let l = &form.lines[i];
        let c = &l.contributions[j];
        let partie = match c.part {
            kesh_core::accounting::vat_form::PartContribution::Base => "base",
            kesh_core::accounting::vat_form::PartContribution::Tax => "tax",
        };
        ecrire(
            &mut wtr,
            l,
            [
                c.chiffre.to_string(),
                c.rate.map(format_amount_iso).unwrap_or_default(),
                partie.to_string(),
                format_montant_exact(c.amount),
            ],
            activite(c.activity_id).map_or("", |(_, numero)| numero),
        )?;
    }
    for l in form.lines.iter().filter(|l| l.contributions.is_empty()) {
        ecrire(&mut wtr, l, Default::default(), "")?;
    }

    wtr.flush().map_err(map_io_err)?;
    Ok(())
}

// ============================================================================
// Tests unit (T10.1)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::balance_sheet::AccountBalance;
    use crate::journal_report::{JournalEntryLineRow, JournalEntryRow, JournalSection};
    use crate::period::ReportPeriod;
    use crate::trial_balance::TrialBalanceRow;
    use chrono::NaiveDate;
    use kesh_db::entities::AccountType;
    use kesh_db::entities::journal_entry::Journal;
    use rust_decimal_macros::dec;

    fn period() -> ReportPeriod {
        ReportPeriod {
            fiscal_year_id: 1,
            start_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            end_date: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        }
    }

    // --- T10.1(b) : BOM + ; + CRLF pour les 4 CSV ---

    #[test]
    fn balance_sheet_csv_starts_with_bom() {
        let bs = BalanceSheet {
            period: period(),
            assets: vec![],
            liabilities: vec![],
            equity: vec![],
            total_assets: Decimal::ZERO,
            total_liabilities: Decimal::ZERO,
            total_equity: Decimal::ZERO,
            retained_earnings: Decimal::ZERO,
            equity_result: Decimal::ZERO,
            equation_holds: true,
        };
        let mut buf = Vec::new();
        render_balance_sheet_csv(&bs, &mut buf).unwrap();
        assert_eq!(&buf[..3], UTF8_BOM, "CSV must start with UTF-8 BOM");
    }

    #[test]
    fn balance_sheet_csv_uses_semicolon_delimiter() {
        let bs = BalanceSheet {
            period: period(),
            assets: vec![AccountBalance {
                account_id: 1,
                account_number: "1000".into(),
                account_name: "Caisse".into(),
                account_type: AccountType::Asset,
                active: true,
                balance: dec!(100),
                role: None,
                currency: None,
                balance_currency: None,
                mirror_of: Vec::new(),
            }],
            liabilities: vec![],
            equity: vec![],
            total_assets: dec!(100),
            total_liabilities: Decimal::ZERO,
            total_equity: Decimal::ZERO,
            retained_earnings: Decimal::ZERO,
            equity_result: dec!(100),
            equation_holds: true,
        };
        let mut buf = Vec::new();
        render_balance_sheet_csv(&bs, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let header = body.lines().next().unwrap();
        assert!(
            header.contains(';'),
            "CSV header must use `;` delimiter, got: {header}"
        );
        assert!(
            !header.contains(','),
            "CSV header must NOT use `,` (Excel CH/DE convention), got: {header}"
        );
    }

    #[test]
    fn income_statement_csv_uses_crlf_terminator() {
        let is_ = IncomeStatement {
            period: period(),
            revenues: vec![],
            expenses: vec![],
            total_revenues: Decimal::ZERO,
            total_expenses: Decimal::ZERO,
            net_result: Decimal::ZERO,
        };
        let mut buf = Vec::new();
        render_income_statement_csv(&is_, &mut buf).unwrap();
        // Vérifier qu'il existe au moins une ligne se terminant par \r\n
        let s = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert!(
            s.contains("\r\n"),
            "CSV must use CRLF terminator (RFC 4180), got first 50 bytes: {:?}",
            s.chars().take(50).collect::<String>()
        );
    }

    #[test]
    fn trial_balance_csv_bom_and_delimiters() {
        let tb = TrialBalance {
            period: period(),
            rows: vec![],
            total_debit: Decimal::ZERO,
            total_credit: Decimal::ZERO,
            balanced: true,
            retained_earnings: Decimal::ZERO,
            opening_balanced: true,
        };
        let mut buf = Vec::new();
        render_trial_balance_csv(&tb, &mut buf).unwrap();
        assert_eq!(&buf[..3], UTF8_BOM);
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert!(body.contains(';'));
        assert!(body.contains("\r\n"));
    }

    // --- T10.1(c) : escaping RFC 4180 — séparateur, quote, retour-ligne ---

    /// Pass 1 ECH-L4 (a) : nom contenant `;` doit être quoté.
    /// Pass 1 ECH-L4 (b) : nom contenant `"` doit doubler la quote → `""`.
    /// Pass 1 ECH-L4 (c) : nom contenant `\n` doit être quoté.
    #[test]
    fn csv_escapes_special_characters_per_rfc_4180() {
        let bs = BalanceSheet {
            period: period(),
            assets: vec![
                AccountBalance {
                    account_id: 1,
                    account_number: "1000".into(),
                    account_name: "Caisse; intérimaire".into(),
                    account_type: AccountType::Asset,
                    active: true,
                    balance: dec!(100),
                    role: None,
                    currency: None,
                    balance_currency: None,
                    mirror_of: Vec::new(),
                },
                AccountBalance {
                    account_id: 2,
                    account_number: "1001".into(),
                    account_name: r#"Nom avec "guillemets""#.into(),
                    account_type: AccountType::Asset,
                    active: true,
                    balance: dec!(50),
                    role: None,
                    currency: None,
                    balance_currency: None,
                    mirror_of: Vec::new(),
                },
                AccountBalance {
                    account_id: 3,
                    account_number: "1002".into(),
                    account_name: "Ligne 1\nLigne 2".into(),
                    account_type: AccountType::Asset,
                    active: true,
                    balance: dec!(25),
                    role: None,
                    currency: None,
                    balance_currency: None,
                    mirror_of: Vec::new(),
                },
            ],
            liabilities: vec![],
            equity: vec![],
            total_assets: dec!(175),
            total_liabilities: Decimal::ZERO,
            total_equity: Decimal::ZERO,
            retained_earnings: Decimal::ZERO,
            equity_result: dec!(175),
            equation_holds: true,
        };
        let mut buf = Vec::new();
        render_balance_sheet_csv(&bs, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        // (a) ; → quoté
        assert!(
            body.contains(r#""Caisse; intérimaire""#),
            "name containing `;` must be quoted, body:\n{body}"
        );
        // (b) " → doublé
        assert!(
            body.contains(r#""Nom avec ""guillemets""""#),
            "name containing `\"` must double-escape, body:\n{body}"
        );
        // (c) \n → une espace : l'échappement commun des cellules texte
        // (`kesh_core::csv::csv_sanitize`, Story 37-5) remplace CR, LF et TAB,
        // comme dans les autres exports CSV du produit.
        assert!(
            body.contains(";Ligne 1 Ligne 2;"),
            "name containing newline must come out on one line, body:\n{body}"
        );
    }

    // --- AC #17 + T3.5 : rapport vide = uniquement ligne d'en-tête ---

    #[test]
    fn empty_balance_sheet_csv_has_header_only() {
        let bs = BalanceSheet {
            period: period(),
            assets: vec![],
            liabilities: vec![],
            equity: vec![],
            total_assets: Decimal::ZERO,
            total_liabilities: Decimal::ZERO,
            total_equity: Decimal::ZERO,
            retained_earnings: Decimal::ZERO,
            equity_result: Decimal::ZERO,
            equation_holds: true,
        };
        let mut buf = Vec::new();
        render_balance_sheet_csv(&bs, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        // 1 ligne header + 0 data rows = exactement 1 CRLF terminé → 1 ligne effective
        let lines: Vec<&str> = body.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(
            lines.len(),
            1,
            "empty CSV must have only header line, got: {lines:?}"
        );
        assert_eq!(lines[0], "Section;NumeroCompte;NomCompte;Solde");
    }

    /// Review Pass 1 — actif/passif vides mais report/résultat non nuls et opposés
    /// (bénéfice N entièrement dépensé en N+1) : la section fonds propres NE DOIT PAS
    /// être masquée (sinon bilan exporté déséquilibré). Régression du finding HIGH.
    #[test]
    fn balance_sheet_csv_shows_equity_when_assets_liabilities_net_to_zero() {
        let bs = BalanceSheet {
            period: period(),
            assets: vec![],
            liabilities: vec![],
            equity: vec![],
            total_assets: Decimal::ZERO,
            total_liabilities: Decimal::ZERO,
            total_equity: Decimal::ZERO,
            retained_earnings: dec!(1000),
            equity_result: dec!(-1000),
            equation_holds: true,
        };
        let mut buf = Vec::new();
        render_balance_sheet_csv(&bs, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert!(
            body.contains("Résultat reporté"),
            "la ligne « Résultat reporté » doit figurer, body:\n{body}"
        );
        assert!(
            body.contains("Résultat de l'exercice"),
            "la ligne « Résultat de l'exercice » doit figurer, body:\n{body}"
        );
        // Total passifs + capitaux propres = 0 + 1000 + (-1000) = 0 (équilibré, présent)
        assert!(
            body.contains("Total passifs + capitaux propres"),
            "le total fonds propres doit figurer, body:\n{body}"
        );
    }

    /// Story 14-3c — la section CapitauxPropres itemise les comptes physiques de fonds
    /// propres (dans l'ordre reçu), la ligne calculée est marquée « (calculé) » (D1), et
    /// les comptes de fonds propres ne figurent PAS dans les lignes Passifs (partition D2).
    #[test]
    fn balance_sheet_csv_equity_section_by_role() {
        let equity = |number: &str, name: &str, bal, role| AccountBalance {
            account_id: 1,
            account_number: number.into(),
            account_name: name.into(),
            account_type: AccountType::Liability,
            active: true,
            balance: bal,
            role: Some(role),
            currency: None,
            balance_currency: None,
            mirror_of: Vec::new(),
        };
        let bs = BalanceSheet {
            period: period(),
            assets: vec![AccountBalance {
                account_id: 9,
                account_number: "1000".into(),
                account_name: "Banque".into(),
                account_type: AccountType::Asset,
                active: true,
                balance: dec!(3000),
                role: None,
                currency: None,
                balance_currency: None,
                mirror_of: Vec::new(),
            }],
            liabilities: vec![AccountBalance {
                account_id: 8,
                account_number: "2000".into(),
                account_name: "Fournisseurs".into(),
                account_type: AccountType::Liability,
                active: true,
                balance: dec!(500),
                role: Some(kesh_db::entities::AccountRole::Payable),
                currency: None,
                balance_currency: None,
                mirror_of: Vec::new(),
            }],
            equity: vec![
                equity(
                    "2800",
                    "Capital",
                    dec!(2000),
                    kesh_db::entities::AccountRole::EquityCapital,
                ),
                equity(
                    "2970",
                    "Bénéfice reporté",
                    dec!(500),
                    kesh_db::entities::AccountRole::RetainedEarnings,
                ),
            ],
            total_assets: dec!(3000),
            total_liabilities: dec!(500),
            total_equity: dec!(2500),
            retained_earnings: dec!(0),
            equity_result: dec!(0),
            equation_holds: true,
        };
        let mut buf = Vec::new();
        render_balance_sheet_csv(&bs, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        // Comptes physiques itemisés dans la section CapitauxPropres.
        assert!(
            body.contains("CapitauxPropres;2800;Capital;2000.00"),
            "{body}"
        );
        assert!(
            body.contains("CapitauxPropres;2970;Bénéfice reporté;500.00"),
            "{body}"
        );
        // Ligne calculée nulle : omise (correctif fix-bilan-resultat-reporte) — seul le
        // compte physique 2970 porte le report, sans ligne « (calculé) » à 0.00 à côté.
        assert!(!body.contains("Résultat reporté (calculé)"), "{body}");
        assert!(body.contains("Total capitaux propres;;;2500.00"), "{body}");
        // Le capital NE figure PAS dans une ligne Passifs (partition D2).
        assert!(
            !body.contains("Passifs;2800"),
            "capital absent des passifs\n{body}"
        );
        // La dette réelle reste bien dans Passifs.
        assert!(body.contains("Passifs;2000;Fournisseurs;500.00"), "{body}");
        assert!(body.contains("Total passifs;;;500.00"), "{body}");

        // Même bilan, report calculé NON nul (collision D1 active) : la ligne calculée
        // est marquée « (calculé) », distincte du compte physique 2970, juste après les
        // comptes et avant « Résultat de l'exercice », et comptée au total.
        let mut bs = bs;
        bs.retained_earnings = dec!(300);
        bs.total_assets = dec!(3300);
        let mut buf = Vec::new();
        render_balance_sheet_csv(&bs, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert!(
            body.contains(
                "CapitauxPropres;2970;Bénéfice reporté;500.00\r\n\
                 CapitauxPropres;;Résultat reporté (calculé);300.00\r\n\
                 CapitauxPropres;;Résultat de l'exercice;0.00\r\n"
            ),
            "{body}"
        );
        assert!(body.contains("Total capitaux propres;;;2800.00"), "{body}");
        assert!(
            body.contains("Total passifs + capitaux propres;;;3300.00"),
            "{body}"
        );

        // Revue P1, LOW-1 : la règle juge la valeur arrondie au centime. Sous le
        // demi-centime, la ligne est omise (ni « 0.00 » ni « -0.00 ») ; au
        // demi-centime, elle paraît, arrondie loin de zéro.
        for (retained, line) in [
            (dec!(0.004), None),
            (dec!(-0.004), None),
            (
                dec!(0.005),
                Some("CapitauxPropres;;Résultat reporté (calculé);0.01\r\n"),
            ),
            (
                dec!(-0.005),
                Some("CapitauxPropres;;Résultat reporté (calculé);-0.01\r\n"),
            ),
        ] {
            let mut bs = bs.clone();
            bs.retained_earnings = retained;
            let mut buf = Vec::new();
            render_balance_sheet_csv(&bs, &mut buf).unwrap();
            let body = String::from_utf8(buf[3..].to_vec()).unwrap();
            match line {
                Some(l) => assert!(body.contains(l), "{retained} : {body}"),
                None => assert!(!body.contains("Résultat reporté"), "{retained} : {body}"),
            }
            assert!(!body.contains(";-0.00"), "{retained} : {body}");
        }
    }

    #[test]
    fn empty_journal_report_csv_has_header_only() {
        let jr = JournalReport {
            period: period(),
            journals: vec![JournalSection {
                journal: Journal::Achats,
                entries: vec![],
                section_total_debit: Decimal::ZERO,
                section_total_credit: Decimal::ZERO,
            }],
            grand_total_debit: Decimal::ZERO,
            grand_total_credit: Decimal::ZERO,
        };
        let mut buf = Vec::new();
        render_journal_report_csv(&jr, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lines: Vec<&str> = body.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.len(), 1, "empty journals CSV must have only header");
    }

    // --- T3.6 : format décimal toujours 2 décimales ---

    #[test]
    fn format_amount_iso_always_two_decimals() {
        assert_eq!(format_amount_iso(Decimal::ZERO), "0.00");
        assert_eq!(format_amount_iso(dec!(1234.5)), "1234.50");
        assert_eq!(format_amount_iso(dec!(-1234.56)), "-1234.56");
        assert_eq!(format_amount_iso(dec!(1000000)), "1000000.00");
    }

    // --- AC #15 : journals CSV contient toutes les colonnes attendues ---

    #[test]
    fn journal_report_csv_has_8_columns() {
        let jr = JournalReport {
            period: period(),
            journals: vec![JournalSection {
                journal: Journal::Ventes,
                entries: vec![JournalEntryRow {
                    entry_id: 1,
                    has_documents: false,
                    entry_number: 42,
                    entry_date: NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(),
                    description: "Test".into(),
                    lines: vec![JournalEntryLineRow {
                        account_id: 1,
                        account_number: "1000".into(),
                        account_name: "Caisse".into(),
                        debit: dec!(100),
                        credit: dec!(0),
                        line_order: 0,
                        currency: None,
                        amount_currency: None,
                        exchange_rate: None,
                        rate_source: None,
                        vat_code: None,
                    }],
                }],
                section_total_debit: dec!(100),
                section_total_credit: Decimal::ZERO,
            }],
            grand_total_debit: dec!(100),
            grand_total_credit: Decimal::ZERO,
        };
        let mut buf = Vec::new();
        render_journal_report_csv(&jr, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lines: Vec<&str> = body.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert!(lines.len() >= 2);
        // Header : 8 colonnes
        let header_cols: Vec<&str> = lines[0].split(';').collect();
        assert_eq!(
            header_cols.len(),
            8,
            "journals CSV header must have 8 columns"
        );
        // Data row : 8 colonnes, date ISO, journal name
        let data_cols: Vec<&str> = lines[1].split(';').collect();
        assert_eq!(data_cols.len(), 8);
        assert_eq!(data_cols[0], "Ventes");
        assert_eq!(data_cols[1], "2026-05-15");
        assert_eq!(data_cols[2], "42");
    }

    // --- AC #14 : trial balance CSV header + total row ---

    #[test]
    fn trial_balance_csv_header_and_total_row() {
        let tb = TrialBalance {
            period: period(),
            rows: vec![TrialBalanceRow {
                account_id: 1,
                account_number: "1000".into(),
                account_name: "Caisse".into(),
                account_type: AccountType::Asset,
                active: true,
                opening_balance: dec!(1000),
                total_debit: dec!(200),
                total_credit: dec!(50),
                balance: dec!(150),
                closing_balance: dec!(1150),
                currency: None,
                opening_currency: None,
                total_debit_currency: None,
                total_credit_currency: None,
                balance_currency: None,
                closing_currency: None,
            }],
            total_debit: dec!(200),
            total_credit: dec!(50),
            balanced: true,
            retained_earnings: dec!(-600),
            opening_balanced: true,
        };
        let mut buf = Vec::new();
        render_trial_balance_csv(&tb, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lines: Vec<&str> = body.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(
            lines.len(),
            4,
            "1 header + 1 row + résultat reporté + 1 total = 4 lines"
        );
        assert_eq!(
            lines[0],
            "NumeroCompte;NomCompte;SoldeOuverture;TotalDebit;TotalCredit;SoldeCloture"
        );
        // Story 25-5-b — l'ouverture et la clôture dans l'ordre des colonnes.
        assert_eq!(lines[1], "1000;Caisse;1000.00;200.00;50.00;1150.00");
        assert_eq!(lines[2], ";Résultat reporté (calculé);-600.00;;;-600.00");
        assert_eq!(lines[3], "Total;;;200.00;50.00;");
    }

    // Story 21-7 — CSV balance âgée.
    use crate::aged_receivables::{AgedBucket, AgedReceivables, AgedReceivablesRow};

    fn aged_bucket() -> AgedBucket {
        AgedBucket {
            not_due: dec!(110),
            days_1_to_30: dec!(205),
            days_31_to_60: dec!(307),
            days_61_to_90: dec!(409),
            days_over_90: dec!(1581),
            total: dec!(2612),
        }
    }

    #[test]
    fn aged_receivables_csv_bom_header_rows_total() {
        let report = AgedReceivables {
            as_of: chrono::NaiveDate::from_ymd_opt(2026, 7, 20).unwrap(),
            rows: vec![AgedReceivablesRow {
                contact_id: 1,
                contact_name: "Alpha SA".into(),
                buckets: aged_bucket(),
            }],
            totals: aged_bucket(),
        };
        let mut buf = Vec::new();
        render_aged_receivables_csv(&report, &mut buf).unwrap();

        // BOM UTF-8 en tête.
        assert_eq!(&buf[..3], &[0xEF, 0xBB, 0xBF]);
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lines: Vec<&str> = body.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.len(), 3, "1 header + 1 contact + 1 total");
        assert_eq!(lines[0], "Contact;Non échu;1-30;31-60;61-90;90+;Total");
        assert_eq!(
            lines[1],
            "Alpha SA;110.00;205.00;307.00;409.00;1581.00;2612.00"
        );
        assert!(lines[2].starts_with("Total général;"));
        assert!(lines[2].ends_with(";2612.00"));
    }

    #[test]
    fn aged_receivables_csv_empty_is_header_only() {
        let report = AgedReceivables {
            as_of: chrono::NaiveDate::from_ymd_opt(2026, 7, 20).unwrap(),
            rows: vec![],
            totals: AgedBucket {
                not_due: Decimal::ZERO,
                days_1_to_30: Decimal::ZERO,
                days_31_to_60: Decimal::ZERO,
                days_61_to_90: Decimal::ZERO,
                days_over_90: Decimal::ZERO,
                total: Decimal::ZERO,
            },
        };
        let mut buf = Vec::new();
        render_aged_receivables_csv(&report, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lines: Vec<&str> = body.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.len(), 1, "rapport vide = en-tête seul");
        assert_eq!(lines[0], "Contact;Non échu;1-30;31-60;61-90;90+;Total");
    }

    // ------------------------------------------------------------------
    // Story 24-1 — grand livre
    // ------------------------------------------------------------------

    fn ledger_fixture() -> GeneralLedger {
        use crate::general_ledger::{GeneralLedger, LedgerLine, LedgerPeriod, LedgerSection};
        GeneralLedger {
            period: LedgerPeriod {
                from: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
                to: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
            },
            sections: vec![LedgerSection {
                account_id: 7,
                account_number: "1020".into(),
                account_name: "Banque".into(),
                account_type: AccountType::Asset,
                active: true,
                balance_side: "debit",
                opening: dec!(500.00),
                lines: vec![LedgerLine {
                    line_id: 1,
                    entry_id: 1,
                    entry_date: NaiveDate::from_ymd_opt(2026, 3, 4).unwrap(),
                    fiscal_year_id: 3,
                    fiscal_year_name: "Exercice 2026".into(),
                    entry_number: 12,
                    journal: "Banque".into(),
                    description: "Loyer mars".into(),
                    counterpart: vec!["6000".into()],
                    debit: dec!(1200.00),
                    credit: dec!(0),
                    running_balance: dec!(1700.00),
                    // Lettrée : l'export CSV n'en écrit pas la colonne (AC6 de
                    // la 15-1b) — les colonnes restent celles d'avant.
                    lettering_code: Some("AB".into()),
                    debit_currency: None,
                    credit_currency: None,
                    exchange_rate: None,
                    rate_source: None,
                    running_balance_currency: None,
                    has_documents: false,
                    vat_code: None,
                }],
                total_debit: dec!(1200.00),
                total_credit: dec!(0),
                closing: dec!(1700.00),
                unnatural_balance: false,
                fiscal_year_breaks: vec![],
                line_count: 1,
                offset: 0,
                currency: None,
                opening_currency: None,
                total_debit_currency: None,
                total_credit_currency: None,
                closing_currency: None,
            }],
        }
    }

    /// ⚠️ Ouverture et clôture sont des **lignes du tableau**, pas des
    /// métadonnées d'en-tête : c'est ce qui rend le fichier réconciliable dans
    /// un tableur, où l'on additionne une colonne.
    #[test]
    fn general_ledger_csv_writes_opening_and_closing_as_rows() {
        let mut buf = Vec::new();
        render_general_ledger_csv(&ledger_fixture(), &mut buf).expect("csv");
        let out = String::from_utf8(buf).expect("utf-8");
        let lines: Vec<&str> = out.lines().collect();

        assert!(lines[0].starts_with('\u{feff}') || lines[0].contains("NumeroCompte"));
        let corps = out.replace('\u{feff}', "");
        let l: Vec<&str> = corps.lines().collect();
        assert!(l[1].contains("Solde d'ouverture"), "ligne 1 = {}", l[1]);
        assert!(l[1].ends_with("500.00"));
        assert!(l[2].contains("Loyer mars"));
        assert!(l[3].contains("Total des mouvements"));
        assert!(l[4].contains("Solde de clôture"));
        assert!(l[4].ends_with("1700.00"));
    }

    /// #777 / #778 — les ruptures d'exercice sont des lignes du tableau : celle
    /// qui précède la première ligne (l'ouverture appartient à l'exercice
    /// précédent), et celle qu'aucune ligne ne suit. Données synthétiques.
    #[test]
    fn general_ledger_csv_writes_fiscal_year_breaks_as_rows() {
        use crate::general_ledger::FiscalYearBreak;
        let mut gl = ledger_fixture();
        let s = &mut gl.sections[0];
        s.fiscal_year_breaks = vec![
            FiscalYearBreak {
                date: NaiveDate::from_ymd_opt(2026, 3, 4).unwrap(),
                closing_fiscal_year_id: 2,
                closing_balance: dec!(500.00),
                closing_balance_currency: None,
            },
            FiscalYearBreak {
                date: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
                closing_fiscal_year_id: 3,
                closing_balance: dec!(1200.00),
                closing_balance_currency: None,
            },
        ];
        s.lines[0].running_balance = dec!(1200.00);
        s.closing = dec!(0);
        let mut buf = Vec::new();
        render_general_ledger_csv(&gl, &mut buf).expect("csv");
        let corps = String::from_utf8(buf)
            .expect("utf-8")
            .replace('\u{feff}', "");
        let l: Vec<&str> = corps.lines().collect();
        assert!(l[1].contains("Solde d'ouverture"), "{}", l[1]);
        assert!(
            l[2].contains("2026-03-04"),
            "rupture avant la ligne : {}",
            l[2]
        );
        assert!(l[2].contains("Clôture de l'exercice"), "{}", l[2]);
        assert!(l[2].ends_with("500.00"), "{}", l[2]);
        assert!(l[3].contains("Loyer mars"), "{}", l[3]);
        assert!(l[4].contains("2027-01-01"), "rupture finale : {}", l[4]);
        assert!(l[4].ends_with("1200.00"), "{}", l[4]);
        assert!(l[5].contains("Total des mouvements"), "{}", l[5]);
        assert!(l[6].contains("Solde de clôture"), "{}", l[6]);
        assert!(l[6].ends_with(";0.00"), "{}", l[6]);
    }

    /// La colonne « Exercice » porte le **nom** de l'exercice, jamais son id —
    /// un identifiant de base de données ne dit rien à qui lit le fichier, et
    /// c'est pourtant ce qui désambiguïse le numéro de pièce.
    #[test]
    fn general_ledger_csv_names_the_fiscal_year_instead_of_its_id() {
        let mut buf = Vec::new();
        render_general_ledger_csv(&ledger_fixture(), &mut buf).expect("csv");
        let out = String::from_utf8(buf).expect("utf-8");
        assert!(out.contains("Exercice 2026"), "le nom manque : {out}");
        // L'id (3) ne doit pas s'être glissé dans la colonne Exercice.
        assert!(!out.contains(";12;3;"), "l'id d'exercice est rendu : {out}");
    }

    // ------------------------------------------------------------------
    // Story 37-5 — échappement commun des cellules texte
    // ------------------------------------------------------------------

    /// Les cellules texte du journal (libellé, numéro et nom de compte)
    /// sortent échappées ; les montants, même négatifs, restent des nombres.
    #[test]
    fn journal_csv_echappe_les_cellules_texte_pas_les_montants() {
        let ligne = |id: i64, num: &str, nom: &str, debit, credit| JournalEntryLineRow {
            account_id: id,
            account_number: num.into(),
            account_name: nom.into(),
            debit,
            credit,
            line_order: 0,
            currency: None,
            amount_currency: None,
            exchange_rate: None,
            rate_source: None,
            vat_code: None,
        };
        let jr = JournalReport {
            period: period(),
            journals: vec![JournalSection {
                journal: Journal::OD,
                entries: vec![JournalEntryRow {
                    entry_id: 1,
                    has_documents: false,
                    entry_number: 7,
                    entry_date: NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(),
                    description: "=HYPERLINK(\"x\")".into(),
                    lines: vec![
                        ligne(1, "1000", "+Caisse", dec!(-12.50), Decimal::ZERO),
                        ligne(2, "2000", "@Fournisseur", Decimal::ZERO, dec!(-12.50)),
                        ligne(3, "3000", "\tTab", Decimal::ZERO, Decimal::ZERO),
                        ligne(4, "4000", "\rRetour", Decimal::ZERO, Decimal::ZERO),
                        ligne(5, "5000", "-Moins", Decimal::ZERO, Decimal::ZERO),
                    ],
                }],
                section_total_debit: dec!(-12.50),
                section_total_credit: dec!(-12.50),
            }],
            grand_total_debit: dec!(-12.50),
            grand_total_credit: dec!(-12.50),
        };
        let mut buf = Vec::new();
        render_journal_report_csv(&jr, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lignes: Vec<Vec<&str>> = body
            .split("\r\n")
            .filter(|l| !l.is_empty())
            .skip(1)
            .map(|l| l.split(';').collect())
            .collect();
        assert_eq!(lignes.len(), 5, "{body}");
        assert_eq!(lignes[0][3], "\"'=HYPERLINK(\"\"x\"\")\"", "{body}");
        assert_eq!(lignes[0][5], "'+Caisse");
        assert_eq!(lignes[1][5], "'@Fournisseur");
        assert_eq!(lignes[2][5], " Tab", "la tabulation de tête tombe");
        assert_eq!(lignes[3][5], " Retour", "le retour chariot de tête tombe");
        assert_eq!(lignes[4][5], "'-Moins");
        // Montants négatifs : des nombres, sans apostrophe.
        assert_eq!(lignes[0][6], "-12.50");
        assert_eq!(lignes[1][7], "-12.50");
    }

    /// Bilan, balance et grand livre : noms de compte, libellé, exercice et
    /// contrepartie échappés ; soldes négatifs intacts.
    #[test]
    fn bilan_balance_et_grand_livre_echappent_les_cellules_texte() {
        let bs = BalanceSheet {
            period: period(),
            assets: vec![AccountBalance {
                account_id: 1,
                account_number: "1000".into(),
                account_name: "=Caisse".into(),
                account_type: AccountType::Asset,
                active: true,
                balance: dec!(-5.00),
                role: None,
                currency: None,
                balance_currency: None,
                mirror_of: Vec::new(),
            }],
            liabilities: vec![],
            equity: vec![],
            total_assets: dec!(-5.00),
            total_liabilities: Decimal::ZERO,
            total_equity: Decimal::ZERO,
            retained_earnings: Decimal::ZERO,
            equity_result: dec!(-5.00),
            equation_holds: true,
        };
        let mut buf = Vec::new();
        render_balance_sheet_csv(&bs, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert!(body.contains(";1000;'=Caisse;-5.00"), "{body}");

        let tb = TrialBalance {
            period: period(),
            rows: vec![TrialBalanceRow {
                account_id: 1,
                account_number: "1000".into(),
                account_name: "-Caisse".into(),
                account_type: AccountType::Asset,
                active: true,
                opening_balance: dec!(-10),
                total_debit: dec!(0),
                total_credit: dec!(0),
                balance: dec!(0),
                closing_balance: dec!(-10),
                currency: None,
                opening_currency: None,
                total_debit_currency: None,
                total_credit_currency: None,
                balance_currency: None,
                closing_currency: None,
            }],
            total_debit: dec!(0),
            total_credit: dec!(0),
            balanced: true,
            retained_earnings: Decimal::ZERO,
            opening_balanced: true,
        };
        let mut buf = Vec::new();
        render_trial_balance_csv(&tb, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert!(
            body.contains("1000;'-Caisse;-10.00;0.00;0.00;-10.00"),
            "{body}"
        );

        let mut gl = ledger_fixture();
        gl.sections[0].account_name = "+Banque".into();
        gl.sections[0].lines[0].description = "@Loyer".into();
        gl.sections[0].lines[0].fiscal_year_name = "-2026".into();
        gl.sections[0].lines[0].counterpart = vec!["=6000".into()];
        gl.sections[0].lines[0].running_balance = dec!(-1.00);
        let mut buf = Vec::new();
        render_general_ledger_csv(&gl, &mut buf).unwrap();
        let out = String::from_utf8(buf).unwrap().replace('\u{feff}', "");
        let l: Vec<&str> = out.lines().collect();
        assert!(l[2].starts_with("1020;'+Banque;"), "{}", l[2]);
        assert!(l[2].contains(";'-2026;"), "{}", l[2]);
        assert!(l[2].contains(";'@Loyer;'=6000;"), "{}", l[2]);
        assert!(l[2].ends_with(";-1.00"), "{}", l[2]);
    }

    /// Balance âgée : le nom du contact sort échappé (formule neutralisée,
    /// retour à la ligne et tabulation remplacés par une espace) ; les
    /// montants, même négatifs, restent des nombres.
    #[test]
    fn balance_agee_echappe_le_nom_du_contact_pas_les_montants() {
        let negatif = AgedBucket {
            not_due: dec!(-12.50),
            days_1_to_30: Decimal::ZERO,
            days_31_to_60: Decimal::ZERO,
            days_61_to_90: Decimal::ZERO,
            days_over_90: Decimal::ZERO,
            total: dec!(-12.50),
        };
        let contact = |id: i64, nom: &str| AgedReceivablesRow {
            contact_id: id,
            contact_name: nom.into(),
            buckets: negatif.clone(),
        };
        let report = AgedReceivables {
            as_of: NaiveDate::from_ymd_opt(2026, 7, 20).unwrap(),
            rows: vec![
                contact(1, "=HYPERLINK(\"x\")"),
                contact(2, "+Alpha"),
                contact(3, "-Beta"),
                contact(4, "@Gamma"),
                contact(5, "Delta\nSA\tSàrl"),
                contact(6, " =Espace"),
            ],
            totals: negatif.clone(),
        };
        let mut buf = Vec::new();
        render_aged_receivables_csv(&report, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lignes: Vec<&str> = body.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(lignes.len(), 8, "en-tête + 6 contacts + total : {body}");
        assert!(
            lignes[1].starts_with("\"'=HYPERLINK(\"\"x\"\")\";"),
            "{}",
            lignes[1]
        );
        assert!(lignes[2].starts_with("'+Alpha;"), "{}", lignes[2]);
        assert!(lignes[3].starts_with("'-Beta;"), "{}", lignes[3]);
        assert!(lignes[4].starts_with("'@Gamma;"), "{}", lignes[4]);
        assert!(lignes[5].starts_with("Delta SA Sàrl;"), "{}", lignes[5]);
        assert!(lignes[6].starts_with("' =Espace;"), "{}", lignes[6]);
        for l in &lignes[1..] {
            assert!(l.ends_with(";-12.50"), "montant négatif intact : {l}");
        }
    }

    fn projet(id: i64, code: &str, nom: &str) -> crate::project_report::ProjectInfo {
        crate::project_report::ProjectInfo {
            id,
            code: code.into(),
            name: nom.into(),
        }
    }

    /// Dépenses par projet : libellés de projet et de sous-projet, numéro et
    /// nom de compte échappés ; montants négatifs intacts.
    #[test]
    fn depenses_par_projet_echappent_les_cellules_texte() {
        use crate::project_report::{
            ExpenseAccountRow, ProjectExpenseSection, ProjectExpensesReport,
        };
        let ligne = |id: i64, num: &str, nom: &str| ExpenseAccountRow {
            account_id: id,
            account_number: num.into(),
            account_name: nom.into(),
            amount: dec!(-7.25),
            entries: vec![],
        };
        let report = ProjectExpensesReport {
            report_type: "expenses".into(),
            project: projet(1, "=P1", "Racine"),
            mode: "fiscal_year".into(),
            period_label: "2026".into(),
            sections: vec![
                ProjectExpenseSection {
                    project: projet(1, "=P1", "Racine"),
                    is_root: true,
                    rows: vec![ligne(10, "+6000", "Loyer\nbureau")],
                    subtotal: dec!(-7.25),
                },
                ProjectExpenseSection {
                    project: projet(2, "@S1", "Sous\tprojet"),
                    is_root: false,
                    rows: vec![ligne(11, "6100", "-Frais")],
                    subtotal: dec!(-7.25),
                },
            ],
            grand_total: dec!(-14.50),
        };
        let mut buf = Vec::new();
        render_project_expenses_csv(&report, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lignes: Vec<Vec<&str>> = body
            .split("\r\n")
            .filter(|l| !l.is_empty())
            .skip(1)
            .map(|l| l.split(';').collect())
            .collect();
        assert_eq!(
            lignes.len(),
            5,
            "2 comptes, 2 sous-totaux, 1 total : {body}"
        );
        assert_eq!(
            lignes[0],
            ["'=P1 — Racine", "", "'+6000", "Loyer bureau", "-7.25"]
        );
        assert_eq!(lignes[1][3], "Sous-total");
        assert_eq!(
            lignes[2],
            [
                "'=P1 — Racine",
                "'@S1 — Sous projet",
                "6100",
                "'-Frais",
                "-7.25"
            ]
        );
        assert_eq!(
            lignes[4],
            ["'=P1 — Racine", "", "", "Total dépenses", "-14.50"]
        );
    }

    /// Rendement par projet : libellés échappés ; montants négatifs et
    /// pourcentages intacts.
    #[test]
    fn rendement_par_projet_echappe_les_libelles() {
        use crate::project_report::{
            ProjectReturnReport, ProjectReturnSection, ProjectReturnTotals,
        };
        let section = |p, is_root| ProjectReturnSection {
            project: p,
            is_root,
            cout_investi: dec!(100),
            revenus: dec!(40),
            resultat_net: dec!(-60),
            rendement_pct: Some(dec!(-60)),
        };
        let report = ProjectReturnReport {
            report_type: "return".into(),
            project: projet(1, "-P1", "Racine\r\nlongue"),
            mode: "fiscal_year".into(),
            period_label: "2026".into(),
            sections: vec![
                section(projet(1, "-P1", "Racine\r\nlongue"), true),
                section(projet(2, "+S1", "Sous-projet"), false),
            ],
            totals: ProjectReturnTotals {
                cout_investi: dec!(200),
                revenus: dec!(80),
                resultat_net: dec!(-120),
                rendement_pct: Some(dec!(-60)),
            },
        };
        let mut buf = Vec::new();
        render_project_return_csv(&report, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lignes: Vec<Vec<&str>> = body
            .split("\r\n")
            .filter(|l| !l.is_empty())
            .skip(1)
            .map(|l| l.split(';').collect())
            .collect();
        assert_eq!(lignes.len(), 3, "{body}");
        assert_eq!(
            lignes[0],
            [
                "'-P1 — Racine  longue",
                "",
                "100.00",
                "40.00",
                "-60.00",
                "-60.00%"
            ]
        );
        assert_eq!(lignes[1][1], "'+S1 — Sous-projet");
        assert_eq!(
            lignes[2],
            [
                "'-P1 — Racine  longue",
                "Total",
                "200.00",
                "80.00",
                "-120.00",
                "-60.00%"
            ]
        );
    }

    // ------------------------------------------------------------------
    // Story 46-3 — CSV par groupes
    // ------------------------------------------------------------------

    use crate::essai_groupes::{
        ab, bilan, bilan_essai, bilan_essai_groupe, noeud, options, resultat, resultat_essai, usd,
    };
    use crate::groupes::{ArbreComptes, AvecGroupes, NiveauDetail, PositionSousTotal};

    /// Le CSV groupé du bilan d'essai, sans BOM, en lignes.
    fn csv_bilan_groupe(o: &crate::groupes::OptionsGroupes) -> Vec<String> {
        let mut buf = Vec::new();
        render_grouped_balance_sheet_csv(&bilan_essai_groupe(o), &mut buf).unwrap();
        String::from_utf8(buf[3..].to_vec())
            .unwrap()
            .split("\r\n")
            .map(String::from)
            .collect()
    }

    /// AC-5, AC-6 — en `header` : `Niveau;TypeLigne` après `Section`, une ligne
    /// par ligne groupée, montants arrondis au centime (sous-total 16.011 →
    /// 16.01) ; totaux et lignes calculées avec deux cellules vides de plus.
    #[test]
    fn bilan_csv_groupe_header() {
        let l = csv_bilan_groupe(&options(
            NiveauDetail::Tous,
            PositionSousTotal::Titre,
            &[],
            &[],
        ));
        assert_eq!(
            l[..9],
            [
                "Section;Niveau;TypeLigne;NumeroCompte;NomCompte;Solde",
                "Actifs;1;groupe;10;Actifs circulants;16.01",
                "Actifs;2;groupe;100;Liquidités;16.01",
                "Actifs;3;propre;100;Liquidités;1.00",
                "Actifs;3;compte;1000;Caisse;10.01",
                "Actifs;3;compte;1020;Banque;5.01",
                "Actifs;1;groupe;14;Immobilisations;300.00",
                "Actifs;2;compte;1500;Machines;300.00",
                "Total actifs;;;;;316.01",
            ]
        );
        assert!(l.contains(&"CapitauxPropres;;;;Résultat de l'exercice;0.00".to_string()));
        assert!(l.contains(&"Total passifs + capitaux propres;;;;;316.01".to_string()));
    }

    /// AC-6 — au CSV groupé, totaux et lignes calculées arrondis au centime
    /// (10.005 → 10.01) ; le CSV à plat aussi, depuis la Story 48-11 (#1245).
    #[test]
    fn bilan_csv_groupe_totaux_arrondis_au_centime() {
        let mut bs = bilan(vec![crate::essai_groupes::ab(
            1000,
            "Caisse",
            dec!(10.005),
            AccountType::Asset,
        )]);
        bs.equity_result = dec!(0.005);
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]);
        let env = AvecGroupes::bilan(bs.clone(), &crate::essai_groupes::arbre(), &o);
        let mut buf = Vec::new();
        render_grouped_balance_sheet_csv(&env, &mut buf).unwrap();
        let s = String::from_utf8(buf).unwrap();
        for attendu in [
            "\r\nTotal actifs;;;;;10.01\r\n",
            "\r\nCapitauxPropres;;;;Résultat de l'exercice;0.01\r\n",
            "\r\nTotal passifs + capitaux propres;;;;;10.01\r\n",
        ] {
            assert!(s.contains(attendu), "{attendu:?} absent de {s:?}");
        }
        let mut plat = Vec::new();
        render_balance_sheet_csv(&bs, &mut plat).unwrap();
        assert!(
            String::from_utf8(plat)
                .unwrap()
                .contains("\r\nTotal actifs;;;10.01\r\n")
        );
    }

    /// AC-5 — en `footer` : titre d'un groupe ouvert sans montant, sa ligne
    /// `soustotal` après sa descendance ; un groupe fermé à la main porte son
    /// montant et n'a pas de comptes.
    #[test]
    fn bilan_csv_groupe_footer_et_ferme() {
        let l = csv_bilan_groupe(&options(
            NiveauDetail::Niveau(2),
            PositionSousTotal::Pied,
            &[],
            &[14],
        ));
        assert_eq!(
            l[1..5],
            [
                "Actifs;1;groupe;10;Actifs circulants;",
                "Actifs;2;groupe;100;Liquidités;16.01",
                "Actifs;1;soustotal;10;Actifs circulants;16.01",
                "Actifs;1;groupe;14;Immobilisations;300.00",
            ]
        );
    }

    /// AC-5 — colonnes en devise si une ligne groupée en porte : la devise et le
    /// solde en devise arrondi, sur le groupe comme sur ses comptes.
    #[test]
    fn bilan_csv_groupe_devise() {
        let arbre = ArbreComptes::depuis_noeuds(vec![
            noeud(102, "Banques USD", None),
            noeud(1025, "Banque USD", Some(102)),
        ]);
        let bs = bilan(vec![usd(1025, "Banque USD", dec!(9.005), dec!(10.005))]);
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]);
        let mut buf = Vec::new();
        render_grouped_balance_sheet_csv(&AvecGroupes::bilan(bs, &arbre, &o), &mut buf).unwrap();
        let s = String::from_utf8(buf[3..].to_vec()).unwrap();
        let l: Vec<&str> = s.split("\r\n").collect();
        assert_eq!(
            l[..4],
            [
                "Section;Niveau;TypeLigne;NumeroCompte;NomCompte;Solde;Devise;SoldeDevise",
                "Actifs;1;groupe;102;Banques USD;9.01;USD;10.01",
                "Actifs;2;compte;1025;Banque USD;9.01;USD;10.01",
                "Total actifs;;;;;9.01;;",
            ]
        );
    }

    /// AC-5 — en `footer`, le titre ouvert d'un groupe en devise laisse vides
    /// le solde, la devise et le solde en devise ; son sous-total les porte.
    #[test]
    fn bilan_csv_groupe_devise_footer() {
        let arbre = ArbreComptes::depuis_noeuds(vec![
            noeud(102, "Banques USD", None),
            noeud(1025, "Banque USD", Some(102)),
        ]);
        let bs = bilan(vec![usd(1025, "Banque USD", dec!(9.005), dec!(10.005))]);
        let o = options(NiveauDetail::Tous, PositionSousTotal::Pied, &[], &[]);
        let mut buf = Vec::new();
        render_grouped_balance_sheet_csv(&AvecGroupes::bilan(bs, &arbre, &o), &mut buf).unwrap();
        let s = String::from_utf8(buf[3..].to_vec()).unwrap();
        let l: Vec<&str> = s.split("\r\n").collect();
        assert_eq!(
            l[1..4],
            [
                "Actifs;1;groupe;102;Banques USD;;;",
                "Actifs;2;compte;1025;Banque USD;9.01;USD;10.01",
                "Actifs;1;soustotal;102;Banques USD;9.01;USD;10.01",
            ]
        );
    }

    /// AC-5 — les cellules texte du CSV groupé (numéro et nom, d'un groupe
    /// comme d'un compte) sont neutralisées comme à plat : une cellule qui
    /// commence par `=`, `+`, `-` ou `@` prend une apostrophe ; le montant, non.
    #[test]
    fn bilan_csv_groupe_echappe_les_cellules_texte() {
        let arbre = ArbreComptes::depuis_noeuds(vec![
            crate::groupes::NoeudCompte {
                numero: "-10".into(),
                ..noeud(10, "=1+1", None)
            },
            crate::groupes::NoeudCompte {
                numero: "+1000".into(),
                ..noeud(1000, "@x", Some(10))
            },
        ]);
        let mut compte = crate::essai_groupes::ab(1000, "@x", dec!(-5), AccountType::Asset);
        compte.account_number = "+1000".into();
        let bs = bilan(vec![compte]);
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]);
        let mut buf = Vec::new();
        render_grouped_balance_sheet_csv(&AvecGroupes::bilan(bs, &arbre, &o), &mut buf).unwrap();
        let s = String::from_utf8(buf[3..].to_vec()).unwrap();
        let l: Vec<&str> = s.split("\r\n").collect();
        assert_eq!(
            l[1..3],
            [
                "Actifs;1;groupe;'-10;'=1+1;-5.00",
                "Actifs;2;compte;'+1000;'@x;-5.00",
            ]
        );
    }

    /// AC-5 (revue P2, L1) — chaque section du CSV groupé du bilan porte ses
    /// **propres** lignes : actifs, passifs et capitaux propres de soldes
    /// distincts, chacun sous son groupe ; une section remplacée par une autre
    /// (même nombre de lignes) ou une ligne fausse rougit ici, ce que ne voit
    /// pas le décompte de lignes de `export_pdf_groupe_fidele_au_json`.
    #[test]
    fn bilan_csv_groupe_chaque_section_porte_ses_lignes() {
        let arbre = ArbreComptes::depuis_noeuds(vec![
            noeud(10, "Actifs circulants", None),
            noeud(1000, "Caisse", Some(10)),
            noeud(20, "Dettes", None),
            noeud(2000, "Fournisseurs", Some(20)),
            noeud(28, "Fonds propres", None),
            noeud(2800, "Capital", Some(28)),
        ]);
        let mut bs = bilan(vec![ab(1000, "Caisse", dec!(10), AccountType::Asset)]);
        bs.liabilities = vec![ab(2000, "Fournisseurs", dec!(4), AccountType::Liability)];
        bs.equity = vec![ab(2800, "Capital", dec!(6), AccountType::Liability)];
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]);
        let mut buf = Vec::new();
        render_grouped_balance_sheet_csv(&AvecGroupes::bilan(bs, &arbre, &o), &mut buf).unwrap();
        let s = String::from_utf8(buf[3..].to_vec()).unwrap();
        let l: Vec<&str> = s.split("\r\n").collect();
        for attendu in [
            "Actifs;1;groupe;10;Actifs circulants;10.00",
            "Actifs;2;compte;1000;Caisse;10.00",
            "Passifs;1;groupe;20;Dettes;4.00",
            "Passifs;2;compte;2000;Fournisseurs;4.00",
            // Story 74-3 : le montant d'un groupe des fonds propres se qualifie.
            "CapitauxPropres;1;groupe;28;Fonds propres (comptes seuls);6.00",
            "CapitauxPropres;2;compte;2800;Capital;6.00",
        ] {
            assert!(l.contains(&attendu), "{attendu:?} absent de {l:?}");
        }
        // Et rien d'autre dans les sections : une ligne par ligne groupée.
        for (section, n) in [("Actifs;", 2), ("Passifs;", 2), ("CapitauxPropres;", 3)] {
            let vues = l.iter().filter(|x| x.starts_with(section)).count();
            assert_eq!(vues, n, "{section} dans {l:?}");
        }
    }

    /// Story 74-3 (#1827), AC-6 — CSV groupé du bilan : dans la section
    /// `CapitauxPropres`, la cellule `NomCompte` d'une ligne qui porte le
    /// montant d'un groupe se lit « <nom> (comptes seuls) » — sous-total en
    /// pied, titre sur le titre ou groupe fermé, à toute profondeur (sans
    /// dette, `2 Passifs` est la racine des fonds propres) ; le titre ouvert en
    /// pied, les comptes et les autres sections restent nus ; colonnes et
    /// montants inchangés.
    #[test]
    fn bilan_csv_groupe_fonds_propres_comptes_seuls() {
        use crate::essai_groupes::bilan_fonds_propres;
        let csv = |dette, o: &crate::groupes::OptionsGroupes| {
            let mut buf = Vec::new();
            render_grouped_balance_sheet_csv(
                &bilan_fonds_propres(dette, "Capitaux propres", o),
                &mut buf,
            )
            .unwrap();
            String::from_utf8(buf[3..].to_vec()).unwrap()
        };
        let lignes = |s: &str| -> Vec<String> {
            s.split("\r\n")
                .filter(|l| l.starts_with("CapitauxPropres;") || l.starts_with("Passifs;"))
                .map(String::from)
                .collect()
        };
        let pied = options(NiveauDetail::Tous, PositionSousTotal::Pied, &[], &[]);
        assert_eq!(
            lignes(&csv(true, &pied)),
            [
                "Passifs;1;groupe;20;Dettes;",
                "Passifs;2;compte;2000;Fournisseurs;40.00",
                "Passifs;1;soustotal;20;Dettes;40.00",
                "CapitauxPropres;1;groupe;28;Capitaux propres;",
                "CapitauxPropres;2;compte;2800;Capital social;100.00",
                "CapitauxPropres;2;compte;2970;Report;10.00",
                "CapitauxPropres;1;soustotal;28;Capitaux propres (comptes seuls);110.00",
                "CapitauxPropres;;;;Résultat reporté (calculé);5.00",
                "CapitauxPropres;;;;Résultat de l'exercice;-3.00",
            ]
        );
        for o in [
            options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]),
            options(NiveauDetail::Tous, PositionSousTotal::Pied, &[], &[28]),
        ] {
            let l = lignes(&csv(true, &o));
            assert!(
                l.contains(
                    &"CapitauxPropres;1;groupe;28;Capitaux propres (comptes seuls);110.00"
                        .to_string()
                ),
                "{o:?} : {l:?}"
            );
            assert!(
                !l.iter()
                    .any(|x| x.starts_with("Passifs;") && x.contains("comptes seuls")),
                "{l:?}"
            );
        }
        let sans_dette = lignes(&csv(false, &pied));
        for attendu in [
            "CapitauxPropres;1;groupe;2;Passifs;",
            "CapitauxPropres;2;soustotal;28;Capitaux propres (comptes seuls);110.00",
            "CapitauxPropres;1;soustotal;2;Passifs (comptes seuls);110.00",
        ] {
            assert!(
                sans_dette.contains(&attendu.to_string()),
                "{attendu} : {sans_dette:?}"
            );
        }
    }

    /// AC-5 (revue P2, L1) — le compte de résultat groupé en CSV : produits et
    /// charges sous leurs groupes, `Total produits`, `Total charges` et
    /// `ResultatNet` (arrondi au centime) avec deux cellules vides de plus.
    #[test]
    fn compte_de_resultat_csv_groupe() {
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]);
        let env = AvecGroupes::compte_de_resultat(
            resultat_essai(),
            &crate::essai_groupes::arbre_resultat(),
            &o,
        );
        let mut buf = Vec::new();
        render_grouped_income_statement_csv(&env, &mut buf).unwrap();
        let s = String::from_utf8(buf[3..].to_vec()).unwrap();
        let l: Vec<&str> = s.split("\r\n").collect();
        assert_eq!(
            l[..9],
            [
                "Section;Niveau;TypeLigne;NumeroCompte;NomCompte;Solde",
                "Produits;1;groupe;3;Produits d'exploitation;150.00",
                "Produits;2;compte;3000;Ventes;100.00",
                "Produits;2;compte;3200;Services;50.00",
                "Total produits;;;;;150.00",
                "Charges;1;compte;4000;Achats;40.00",
                "Total charges;;;;;40.00",
                "ResultatNet;;;;;110.00",
                "",
            ]
        );
    }

    /// AC-5 (revue P2, L2) — la colonne en devise du CSV groupé suit les
    /// **lignes groupées**, non les comptes : un compte en USD replié dans un
    /// groupe fermé de devises mélangées ne la fait pas paraître.
    #[test]
    fn bilan_csv_groupe_ferme_en_devises_melangees_sans_colonne_en_devise() {
        let arbre = ArbreComptes::depuis_noeuds(vec![
            noeud(10, "Liquidités", None),
            noeud(1000, "Caisse", Some(10)),
            noeud(1025, "Banque USD", Some(10)),
        ]);
        let bs = bilan(vec![
            ab(1000, "Caisse", dec!(10), AccountType::Asset),
            usd(1025, "Banque USD", dec!(9), dec!(10)),
        ]);
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[10]);
        let mut buf = Vec::new();
        render_grouped_balance_sheet_csv(&AvecGroupes::bilan(bs, &arbre, &o), &mut buf).unwrap();
        let s = String::from_utf8(buf[3..].to_vec()).unwrap();
        let l: Vec<&str> = s.split("\r\n").collect();
        assert_eq!(
            l[..3],
            [
                "Section;Niveau;TypeLigne;NumeroCompte;NomCompte;Solde",
                "Actifs;1;groupe;10;Liquidités;19.00",
                "Total actifs;;;;;19.00",
            ]
        );
    }

    /// AC-2 — sans groupes, le CSV « groupé » est le CSV à plat, à l'octet.
    #[test]
    fn csv_groupe_sans_groupes_est_le_csv_a_plat() {
        let bs = bilan_essai();
        let (mut a, mut b) = (Vec::new(), Vec::new());
        render_grouped_balance_sheet_csv(&AvecGroupes::sans_groupes(bs.clone()), &mut a).unwrap();
        render_balance_sheet_csv(&bs, &mut b).unwrap();
        assert_eq!(a, b);
        let is_ = resultat_essai();
        let (mut a, mut b) = (Vec::new(), Vec::new());
        render_grouped_income_statement_csv(&AvecGroupes::sans_groupes(is_.clone()), &mut a)
            .unwrap();
        render_income_statement_csv(&is_, &mut b).unwrap();
        assert_eq!(a, b);
    }

    /// AC-3 — rapport vide groupé : la ligne d'en-tête seule.
    #[test]
    fn csv_groupe_vide_n_a_que_l_en_tete() {
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]);
        let vide = ArbreComptes::depuis_noeuds(vec![]);
        let mut buf = Vec::new();
        render_grouped_income_statement_csv(
            &AvecGroupes::compte_de_resultat(resultat(vec![], vec![]), &vide, &o),
            &mut buf,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(buf[3..].to_vec()).unwrap(),
            "Section;Niveau;TypeLigne;NumeroCompte;NomCompte;Solde\r\n"
        );
    }

    // ------------------------------------------------------------------
    // Story 46-6b — CSV de la balance par groupes
    // ------------------------------------------------------------------

    use crate::essai_groupes::{
        balance, balance_essai, balance_essai_groupee, balance_usd_groupee,
    };

    /// Les lignes du CSV d'une balance groupée (sans le BOM).
    fn csv_balance(
        env: &AvecGroupes<TrialBalance, Vec<crate::LigneBalanceGroupee>>,
    ) -> Vec<String> {
        let mut buf = Vec::new();
        render_grouped_trial_balance_csv(env, &mut buf).unwrap();
        assert_eq!(&buf[..3], UTF8_BOM);
        String::from_utf8(buf[3..].to_vec())
            .unwrap()
            .split("\r\n")
            .map(String::from)
            .collect()
    }

    /// AC-2, AC-4 — `Niveau;TypeLigne` en tête, une ligne par ligne groupée,
    /// quatre montants arrondis au centime (débit exact de `10` : 10.011 →
    /// 10.01) ; résultat reporté et `Total` avec deux cellules vides en tête.
    #[test]
    fn balance_csv_groupee_header() {
        let l = csv_balance(&balance_essai_groupee(&options(
            NiveauDetail::Tous,
            PositionSousTotal::Titre,
            &[],
            &[],
        )));
        assert_eq!(
            l,
            vec![
                "Niveau;TypeLigne;NumeroCompte;NomCompte;SoldeOuverture;TotalDebit;TotalCredit;SoldeCloture",
                "1;groupe;10;Actifs circulants;5.00;10.01;0.00;15.01",
                "2;groupe;100;Liquidités;5.00;10.01;0.00;15.01",
                "3;compte;1000;Caisse;0.00;10.01;0.00;10.01",
                "3;compte;1020;Banque;5.00;0.01;0.00;5.01",
                "1;groupe;14;Immobilisations;300.00;0.00;0.00;300.00",
                "2;compte;1500;Machines;300.00;0.00;0.00;300.00",
                "1;compte;2000;Fournisseurs;305.00;0.00;10.01;315.01",
                ";;;Résultat reporté (calculé);0.00;;;0.00",
                ";;Total;;;10.01;10.01;",
                "",
            ]
        );
    }

    /// AC-2 — en pied : le titre d'un groupe ouvert a ses montants vides, sa
    /// ligne `soustotal` les porte ; un groupe fermé les porte sur son titre.
    #[test]
    fn balance_csv_groupee_footer_et_groupe_ferme() {
        let l = csv_balance(&balance_essai_groupee(&options(
            NiveauDetail::Niveau(2),
            PositionSousTotal::Pied,
            &[],
            &[14],
        )));
        for attendu in [
            "1;groupe;10;Actifs circulants;;;;",
            "2;groupe;100;Liquidités;5.00;10.01;0.00;15.01",
            "1;soustotal;10;Actifs circulants;5.00;10.01;0.00;15.01",
            "1;groupe;14;Immobilisations;300.00;0.00;0.00;300.00",
        ] {
            assert!(
                l.contains(&attendu.to_string()),
                "{attendu:?} absent de {l:?}"
            );
        }
        assert!(!l.iter().any(|x| x.contains(";1500;")), "{l:?}");
    }

    /// AC-2 — colonnes en devise : un groupe en devise unique les remplit
    /// comme un compte (montants en devise arrondis), une ligne sans devise et
    /// les lignes calculées les laissent vides.
    #[test]
    fn balance_csv_groupee_devise() {
        let l = csv_balance(&balance_usd_groupee(&options(
            NiveauDetail::Tous,
            PositionSousTotal::Titre,
            &[],
            &[],
        )));
        assert_eq!(
            l[0],
            "Niveau;TypeLigne;NumeroCompte;NomCompte;SoldeOuverture;TotalDebit;TotalCredit;SoldeCloture;Devise;SoldeOuvertureDevise;TotalDebitDevise;TotalCreditDevise;SoldeClotureDevise"
        );
        for attendu in [
            "1;groupe;10;Devises;90.00;9.45;0.00;99.45;USD;100.00;10.51;0.00;110.51",
            "2;compte;1000;Caisse USD;0.00;0.45;0.00;0.45;USD;0.00;0.51;0.00;0.51",
            "1;compte;2000;Fournisseurs;90.00;0.00;9.45;99.45;;;;;",
            ";;Total;;;9.45;9.45;;;;;;",
        ] {
            assert!(
                l.contains(&attendu.to_string()),
                "{attendu:?} absent de {l:?}"
            );
        }
        // En pied, le titre ouvert laisse aussi ses colonnes en devise vides.
        let l = csv_balance(&balance_usd_groupee(&options(
            NiveauDetail::Tous,
            PositionSousTotal::Pied,
            &[],
            &[],
        )));
        assert!(
            l.contains(&"1;groupe;10;Devises;;;;;;;;;".to_string()),
            "{l:?}"
        );
        assert!(
            l.contains(
                &"1;soustotal;10;Devises;90.00;9.45;0.00;99.45;USD;100.00;10.51;0.00;110.51"
                    .to_string()
            ),
            "{l:?}"
        );
    }

    /// AC-2 — balance vide groupée : l'en-tête seul, comme à plat.
    #[test]
    fn balance_csv_groupee_vide() {
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]);
        let env = AvecGroupes::balance(balance(vec![]), &crate::essai_groupes::arbre(), &o);
        assert_eq!(
            csv_balance(&env),
            vec![
                "Niveau;TypeLigne;NumeroCompte;NomCompte;SoldeOuverture;TotalDebit;TotalCredit;SoldeCloture",
                "",
            ]
        );
    }

    /// AC-3 — sans `grouping`, le CSV groupé est celui d'avant, à l'octet.
    #[test]
    fn balance_csv_sans_groupes_est_le_rendu_a_plat() {
        let tb = balance_essai();
        let (mut a, mut b) = (Vec::new(), Vec::new());
        render_trial_balance_csv(&tb, &mut a).unwrap();
        render_grouped_trial_balance_csv(&AvecGroupes::sans_groupes(tb), &mut b).unwrap();
        assert_eq!(a, b);
    }

    /// Une cellule de texte d'une ligne groupée de la balance est neutralisée
    /// comme à plat (Story 37-5) ; un montant négatif reste un nombre.
    #[test]
    fn balance_csv_groupee_neutralise_le_texte() {
        let arbre = ArbreComptes::depuis_noeuds(vec![
            noeud(10, "=Groupe", None),
            noeud(1000, "@Caisse", Some(10)),
        ]);
        let tb = balance(vec![crate::essai_groupes::tb_ligne(
            1000,
            "@Caisse",
            AccountType::Asset,
            [dec!(-1), dec!(0), dec!(0), dec!(-1)],
        )]);
        let o = options(NiveauDetail::Tous, PositionSousTotal::Titre, &[], &[]);
        let l = csv_balance(&AvecGroupes::balance(tb, &arbre, &o));
        assert!(
            l.contains(&"1;groupe;10;'=Groupe;-1.00;0.00;0.00;-1.00".to_string()),
            "{l:?}"
        );
        assert!(
            l.contains(&"2;compte;1000;'@Caisse;-1.00;0.00;0.00;-1.00".to_string()),
            "{l:?}"
        );
    }
    // --- Story 48-11 (#1245) : les montants s'arrondissent au centime ---

    #[test]
    fn format_amount_iso_arrondit_au_centime() {
        assert_eq!(format_amount_iso(dec!(10.0050)), "10.01");
        assert_eq!(format_amount_iso(dec!(5.0060)), "5.01");
        assert_eq!(format_amount_iso(dec!(-0.0040)), "0.00");
        assert_eq!(format_amount_iso(dec!(-10.0050)), "-10.01");
    }

    /// Prouve le **formateur** seul. En production, `project_report.rs` arrondit
    /// déjà le rendement à deux décimales, de la même façon (arrondi commercial,
    /// #1442) : un rendement exact de 12.345 s'affiche `12.35%`.
    #[test]
    fn format_rendement_arrondit() {
        assert_eq!(format_rendement(Some(dec!(12.345))), "12.35%");
    }

    #[test]
    fn la_balance_csv_arrondit_la_fraction_de_centime() {
        let tb = TrialBalance {
            period: period(),
            rows: vec![TrialBalanceRow {
                account_id: 1,
                account_number: "1000".into(),
                account_name: "Caisse".into(),
                account_type: AccountType::Asset,
                active: true,
                opening_balance: dec!(0),
                total_debit: dec!(10.0050),
                total_credit: dec!(0),
                balance: dec!(10.0050),
                closing_balance: dec!(10.0050),
                currency: None,
                opening_currency: None,
                total_debit_currency: None,
                total_credit_currency: None,
                balance_currency: None,
                closing_currency: None,
            }],
            total_debit: dec!(10.0050),
            total_credit: dec!(0),
            balanced: true,
            retained_earnings: dec!(0),
            opening_balanced: true,
        };
        let mut buf = Vec::new();
        render_trial_balance_csv(&tb, &mut buf).unwrap();
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert!(body.contains("10.01"), "{body}");
        assert!(!body.contains("10.00"), "{body}");
    }

    // ------------------------------------------------------------------
    // Story 100-1 — CSV du plan comptable
    // ------------------------------------------------------------------

    fn ligne_plan(
        niveau: u32,
        numero: &str,
        nom: &str,
        t: AccountType,
        archive: bool,
    ) -> crate::plan_comptable::LignePlan {
        crate::plan_comptable::LignePlan {
            niveau,
            numero: numero.into(),
            nom: nom.into(),
            account_type: t,
            archive,
            a_des_sous_comptes: false,
        }
    }

    fn plan_csv(lignes: &[crate::plan_comptable::LignePlan]) -> Vec<u8> {
        let mut buf = Vec::new();
        render_plan_comptable_csv(lignes, &mut buf).unwrap();
        buf
    }

    #[test]
    fn plan_comptable_csv_colonnes_bom_separateur_crlf() {
        let buf = plan_csv(&[
            ligne_plan(0, "1", "Actifs", AccountType::Asset, false),
            ligne_plan(1, "2000", "Dettes; \"x\"", AccountType::Liability, true),
            ligne_plan(1, "3000", "Ventes", AccountType::Revenue, false),
            ligne_plan(1, "4000", "Achats", AccountType::Expense, false),
        ]);
        assert_eq!(&buf[..3], UTF8_BOM);
        let body = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert_eq!(
            body,
            "Niveau;NumeroCompte;NomCompte;Type;Etat\r\n\
             0;1;Actifs;actif;ouvert\r\n\
             1;2000;\"Dettes; \"\"x\"\"\";passif;archive\r\n\
             1;3000;Ventes;produit;ouvert\r\n\
             1;4000;Achats;charge;ouvert\r\n"
        );
    }

    #[test]
    fn plan_comptable_csv_vide_en_tete_seul() {
        let body = String::from_utf8(plan_csv(&[])[3..].to_vec()).unwrap();
        assert_eq!(body, "Niveau;NumeroCompte;NomCompte;Type;Etat\r\n");
    }

    #[test]
    fn plan_comptable_csv_neutralise_les_formules() {
        let body = String::from_utf8(
            plan_csv(&[ligne_plan(0, "1", "=2+3", AccountType::Asset, false)])[3..].to_vec(),
        )
        .unwrap();
        assert!(body.contains("'=2+3"), "{body}");
        assert!(!body.contains(";=2+3"), "{body}");
    }
}

/// Story 83-2a (AC-6) — le CSV des lignes comptées du formulaire de décompte.
#[cfg(test)]
mod tests_formulaire_tva {
    use std::collections::BTreeMap;

    use kesh_core::accounting::vat_chiffres::{
        CHIFFRE_ACQUISITION_2024, CHIFFRE_VENTE_NORMAL_2024,
    };
    use kesh_core::accounting::vat_form::{
        AvertissementFormulaire, CHIFFRE_CONTRE_PRESTATIONS, CHIFFRE_DIMINUTIONS,
        CHIFFRE_EXONEREES, CHIFFRE_PREALABLE_CHARGES, CHIFFRE_SUBVENTIONS,
        CodeAvertissementFormulaire, FormulaireTva, PartContribution,
    };
    use kesh_core::accounting::vat_lines::VatLineRole;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::vat_form_fixture::{contribution, formulaire_depuis_les_lignes, ligne};

    const BASE: PartContribution = PartContribution::Base;
    const TAX: PartContribution = PartContribution::Tax;

    /// Une fixture à plusieurs genres : vente (200 et chiffre de vente, base et
    /// impôt), diminution (235), exportation à quatre décimales (220),
    /// acquisition des deux côtés (38x, 400), achat (base sans contribution
    /// admise, impôt au 400), hors champ (900) ; une ligne sans contribution
    /// avertie (bloquant), une ligne comptée avertie, une ligne à deux codes, et
    /// un avertissement sans ligne.
    fn fixture() -> FormulaireTva {
        let v = CHIFFRE_VENTE_NORMAL_2024;
        let a = CHIFFRE_ACQUISITION_2024;
        let t = Some(dec!(8.10));
        let lines = vec![
            // Vente : la base contribue au 200 et au chiffre de vente.
            ligne(
                1,
                "3000",
                VatLineRole::Base,
                (Decimal::ZERO, dec!(1000)),
                vec![
                    contribution(CHIFFRE_CONTRE_PRESTATIONS, None, BASE, dec!(1000)),
                    contribution(v, t, BASE, dec!(1000)),
                ],
            ),
            ligne(
                2,
                "2200",
                VatLineRole::Tax,
                (Decimal::ZERO, dec!(81)),
                vec![contribution(v, t, TAX, dec!(81))],
            ),
            // Diminution de la contre-prestation.
            ligne(
                3,
                "3800",
                VatLineRole::Base,
                (dec!(50), Decimal::ZERO),
                vec![contribution(CHIFFRE_DIMINUTIONS, None, BASE, dec!(50))],
            ),
            // Exportation à quatre décimales.
            ligne(
                4,
                "3200",
                VatLineRole::Base,
                (Decimal::ZERO, dec!(12.3456)),
                vec![
                    contribution(CHIFFRE_CONTRE_PRESTATIONS, None, BASE, dec!(12.3456)),
                    contribution(CHIFFRE_EXONEREES, None, BASE, dec!(12.3456)),
                ],
            ),
            // Acquisition : base, impôt préalable, impôt dû.
            ligne(
                5,
                "4000",
                VatLineRole::Base,
                (dec!(100), Decimal::ZERO),
                vec![contribution(a, t, BASE, dec!(100))],
            ),
            ligne(
                6,
                "1170",
                VatLineRole::Tax,
                (dec!(8.10), Decimal::ZERO),
                vec![contribution(
                    CHIFFRE_PREALABLE_CHARGES,
                    None,
                    TAX,
                    dec!(8.10),
                )],
            ),
            ligne(
                7,
                "2200",
                VatLineRole::Tax,
                (Decimal::ZERO, dec!(8.10)),
                vec![contribution(a, t, TAX, dec!(8.10))],
            ),
            // Achat : la base ne contribue pas (admise), l'impôt au 400.
            ligne(
                8,
                "4200",
                VatLineRole::Base,
                (dec!(200), Decimal::ZERO),
                vec![],
            ),
            ligne(
                9,
                "1170",
                VatLineRole::Tax,
                (dec!(16.20), Decimal::ZERO),
                vec![contribution(
                    CHIFFRE_PREALABLE_CHARGES,
                    None,
                    TAX,
                    dec!(16.20),
                )],
            ),
            // Hors champ.
            ligne(
                10,
                "3900",
                VatLineRole::Base,
                (Decimal::ZERO, dec!(30)),
                vec![contribution(CHIFFRE_SUBVENTIONS, None, BASE, dec!(30))],
            ),
            // Ligne de TVA hors des jours inscrits : sans contribution, avertie.
            ligne(
                11,
                "2200",
                VatLineRole::Tax,
                (Decimal::ZERO, dec!(5)),
                vec![],
            ),
        ];
        let warnings = vec![
            AvertissementFormulaire::de_ligne(
                CodeAvertissementFormulaire::LineOutsideRegistration,
                11,
            ),
            AvertissementFormulaire::de_ligne(CodeAvertissementFormulaire::DeclaredBaseIgnored, 2),
            // Deux codes sur la ligne 9, donnés dans le désordre de `ALL`.
            AvertissementFormulaire::de_ligne(CodeAvertissementFormulaire::TaxOnUntaxedCode, 9),
            AvertissementFormulaire::de_ligne(CodeAvertissementFormulaire::DeclaredBaseIgnored, 9),
            // Sans ligne : aucun enregistrement.
            AvertissementFormulaire::nouveau(CodeAvertissementFormulaire::BoxUnresolved),
            // Ligne absente de `lines` (ligne étrangère) : aucun enregistrement.
            AvertissementFormulaire::de_ligne(CodeAvertissementFormulaire::ForeignLineIgnored, 99),
        ];
        formulaire_depuis_les_lignes(lines, warnings)
    }

    /// Les enregistrements du CSV (BOM retiré), en-tête compris.
    fn lire(form: &FormulaireTva) -> (Vec<u8>, Vec<Vec<String>>) {
        let mut buf = Vec::new();
        render_vat_form_csv(form, &mut buf).unwrap();
        let mut r = csv::ReaderBuilder::new()
            .delimiter(b';')
            .has_headers(false)
            .from_reader(&buf[3..]);
        let recs = r
            .records()
            .map(|r| r.unwrap().iter().map(str::to_string).collect())
            .collect();
        (buf, recs)
    }

    #[test]
    fn en_tete_bom_et_separateur() {
        let (buf, recs) = lire(&fixture());
        assert_eq!(&buf[..3], UTF8_BOM);
        assert_eq!(recs[0], EN_TETE_FORMULAIRE_TVA);
        let texte = String::from_utf8(buf[3..].to_vec()).unwrap();
        assert!(
            texte.starts_with("Chiffre;Taux;Partie;Montant;Date;"),
            "{texte}"
        );
        assert!(texte.contains("\r\n"));
    }

    #[test]
    fn un_formulaire_sans_ligne_rend_l_en_tete_seul() {
        let form = formulaire_depuis_les_lignes(Vec::new(), Vec::new());
        let (_, recs) = lire(&form);
        assert_eq!(recs.len(), 1);
    }

    /// Σ des `Montant` par (`Chiffre`, `Taux`, `Partie`) = le chiffre du
    /// formulaire (ou la base, l'impôt de sa ligne par taux), pour chaque chiffre
    /// hors totaux ; la ligne à quatre décimales s'écrit sans arrondi.
    #[test]
    fn les_sommes_par_chiffre_sont_celles_du_formulaire() {
        let form = fixture();
        let (_, recs) = lire(&form);
        let mut sommes: BTreeMap<(String, String, String), Decimal> = BTreeMap::new();
        for r in recs.iter().skip(1).filter(|r| !r[0].is_empty()) {
            *sommes
                .entry((r[0].clone(), r[1].clone(), r[2].clone()))
                .or_default() += r[3].parse::<Decimal>().unwrap();
        }
        assert!(sommes.len() >= 8, "{sommes:?}");
        for ((chiffre, taux, partie), somme) in &sommes {
            let c: u16 = chiffre.parse().unwrap();
            let attendu = if taux.is_empty() {
                form.chiffre(c).expect("chiffre de figures")
            } else {
                let t: Decimal = taux.parse().unwrap();
                let l = form
                    .supplies_per_rate
                    .iter()
                    .chain(&form.acquisitions)
                    .find(|l| l.chiffre == c && l.rate == t)
                    .expect("ligne par taux");
                if partie == "base" { l.base } else { l.tax }
            };
            assert_eq!(*somme, attendu, "{chiffre} {taux} {partie}");
        }
        // Chaque chiffre non nul de `figures` qui n'est pas un total a ses lignes.
        let couverts: Vec<u16> = sommes.keys().map(|k| k.0.parse().unwrap()).collect();
        for c in [
            CHIFFRE_CONTRE_PRESTATIONS,
            CHIFFRE_DIMINUTIONS,
            CHIFFRE_EXONEREES,
            CHIFFRE_PREALABLE_CHARGES,
            CHIFFRE_SUBVENTIONS,
        ] {
            assert!(couverts.contains(&c), "{c}");
        }
        assert!(
            recs.iter().any(|r| r[3] == "12.3456"),
            "montant exact à quatre décimales"
        );
        assert!(
            recs.iter().any(|r| r[3] == "1000.00"),
            "deux décimales au moins"
        );
        assert!(recs.iter().any(|r| r[1] == "8.10"), "taux à deux décimales");
    }

    /// Une ligne à deux contributions donne deux enregistrements ; l'ordre est
    /// celui du formulaire (200 avant le chiffre de vente, avant 400, avant 900),
    /// les lignes sans contribution à la fin, `Chiffre` à `Montant` vides.
    #[test]
    fn un_enregistrement_par_contribution_dans_l_ordre_du_formulaire() {
        let (_, recs) = lire(&fixture());
        let corps = &recs[1..];
        let de_la_ligne = |id: &str| corps.iter().filter(|r| r[17] == id).count();
        assert_eq!(de_la_ligne("1"), 2);
        assert_eq!(de_la_ligne("4"), 2);
        let chiffres: Vec<&str> = corps.iter().map(|r| r[0].as_str()).collect();
        let premier = |c: u16| chiffres.iter().position(|x| *x == c.to_string()).unwrap();
        assert!(premier(CHIFFRE_CONTRE_PRESTATIONS) < premier(CHIFFRE_VENTE_NORMAL_2024));
        assert!(premier(CHIFFRE_VENTE_NORMAL_2024) < premier(CHIFFRE_ACQUISITION_2024));
        assert!(premier(CHIFFRE_ACQUISITION_2024) < premier(CHIFFRE_PREALABLE_CHARGES));
        assert!(premier(CHIFFRE_PREALABLE_CHARGES) < premier(CHIFFRE_SUBVENTIONS));
        // Les deux lignes sans contribution, à la fin.
        let fin = &corps[corps.len() - 2..];
        assert!(
            fin.iter().all(|r| r[..4].iter().all(String::is_empty)),
            "{fin:?}"
        );
        let ids: Vec<&str> = fin.iter().map(|r| r[17].as_str()).collect();
        assert_eq!(ids, ["8", "11"]);
        // Colonnes de la ligne 2.
        let l2 = corps.iter().find(|r| r[17] == "2").unwrap();
        assert_eq!(l2[2], "tax");
        assert_eq!(l2[4], "2025-05-02");
        assert_eq!(l2[5], "502");
        assert_eq!(l2[6], "OD");
        assert_eq!(l2[7], "2200");
        assert_eq!(l2[9], "CODE");
        assert_eq!(l2[10], "tax");
        assert_eq!(l2[11], "1");
        assert_eq!((l2[12].as_str(), l2[13].as_str()), ("0.00", "81.00"));
        assert_eq!(l2[14], "");
        assert_eq!(l2[15], "Ecriture 2");
        assert_eq!(l2[18], "1002");
    }

    /// `Avertissement` : rempli sur une ligne sans contribution avertie, sur
    /// **chaque** enregistrement d'une ligne comptée avertie, deux codes dans
    /// l'ordre de `ALL` ; vide pour une ligne qu'aucun avertissement ne nomme ;
    /// aucun enregistrement pour un avertissement sans ligne ou d'une ligne
    /// absente.
    #[test]
    fn la_colonne_des_avertissements() {
        let (_, recs) = lire(&fixture());
        let corps = &recs[1..];
        let codes = |id: &str| -> Vec<&str> {
            corps
                .iter()
                .filter(|r| r[17] == id)
                .map(|r| r[16].as_str())
                .collect()
        };
        assert_eq!(codes("11"), ["VAT_FORM_LINE_OUTSIDE_REGISTRATION"]);
        assert_eq!(codes("2"), ["VAT_FORM_DECLARED_BASE_IGNORED"]);
        assert_eq!(
            codes("9"),
            ["VAT_FORM_DECLARED_BASE_IGNORED, VAT_TAX_ON_UNTAXED_CODE"]
        );
        assert_eq!(codes("8"), [""]);
        assert!(codes("1").iter().all(|c| c.is_empty()));
        assert!(codes("99").is_empty());
        assert!(
            !corps
                .iter()
                .any(|r| r[16].contains("VAT_FORM_BOX_UNRESOLVED"))
        );
    }

    /// Injection de formule neutralisée sur les cellules texte (libellé, compte,
    /// intitulé, code TVA), jamais sur les montants.
    #[test]
    fn les_cellules_texte_sont_neutralisees() {
        let mut form = fixture();
        let l = &mut form.lines[0];
        l.description = "=SUM(A1)".into();
        l.account_number = "=1+1".into();
        l.account_name = "+Nom".into();
        l.vat_code = "=CODE".into();
        form.lines[1].debit = dec!(-12.50);
        let (_, recs) = lire(&form);
        let l1 = recs.iter().find(|r| r[17] == "1").unwrap();
        assert_eq!(l1[15], "'=SUM(A1)");
        assert_eq!(l1[7], "'=1+1");
        assert_eq!(l1[8], "'+Nom");
        assert_eq!(l1[9], "'=CODE");
        let l2 = recs.iter().find(|r| r[17] == "2").unwrap();
        assert_eq!(l2[12], "-12.50", "un montant négatif reste un nombre");
    }

    /// Story 83-3b (AC-11) — rien à ajouter au CSV : une ligne contributive à un
    /// chiffre de correction porte le libellé de son écriture, qui est le motif
    /// de la correction.
    #[test]
    fn le_motif_d_une_correction_se_lit_au_csv() {
        use kesh_core::accounting::vat_form::CHIFFRE_CORRECTION_PREALABLE;
        let mut l = ligne(
            1,
            "1170",
            VatLineRole::Tax,
            (Decimal::ZERO, dec!(8.10)),
            vec![contribution(
                CHIFFRE_CORRECTION_PREALABLE,
                None,
                TAX,
                dec!(-8.10),
            )],
        );
        l.description = "Part privée du véhicule, art. 31 LTVA".into();
        let (_, recs) = lire(&formulaire_depuis_les_lignes(vec![l], Vec::new()));
        let r = recs.iter().find(|r| r[17] == "1").expect("ligne 1");
        assert_eq!(r[0], CHIFFRE_CORRECTION_PREALABLE.to_string());
        assert_eq!(r[3], "-8.10");
        assert_eq!(r[15], "Part privée du véhicule, art. 31 LTVA");
    }

    #[test]
    fn format_montant_exact_sans_arrondi() {
        assert_eq!(format_montant_exact(dec!(10)), "10.00");
        assert_eq!(format_montant_exact(dec!(10.5)), "10.50");
        assert_eq!(format_montant_exact(dec!(10.0050)), "10.005");
        assert_eq!(format_montant_exact(dec!(-0.1234)), "-0.1234");
        assert_eq!(format_montant_exact(dec!(-0.00)), "0.00");
        assert_eq!(format_montant_exact(dec!(1000.0000)), "1000.00");
    }

    // -----------------------------------------------------------------------
    // Story 86-5b (AC-19) — la colonne `Activité` et l'ordre d'un formulaire TDFN
    // -----------------------------------------------------------------------

    use crate::vat_form_fixture::formulaire_tdfn;
    use kesh_core::accounting::vat_form::{CHIFFRE_CORRECTION_PREALABLE, CHIFFRE_PAR_ACTIVITE};

    /// Colonne de l'activité : la dernière (M8).
    const ACTIVITE: usize = 19;

    /// Vingt colonnes, `Activité` en dernier ; l'en-tête d'avant garde ses
    /// dix-neuf premières colonnes à leur rang (M8).
    #[test]
    fn vingt_colonnes_activite_en_dernier() {
        assert_eq!(EN_TETE_FORMULAIRE_TVA.len(), 20);
        assert_eq!(EN_TETE_FORMULAIRE_TVA[ACTIVITE], "Activité");
        assert_eq!(EN_TETE_FORMULAIRE_TVA[17], "ID ligne");
        assert_eq!(EN_TETE_FORMULAIRE_TVA[18], "ID écriture");
        let (_, recs) = lire(&formulaire_tdfn());
        assert!(recs.iter().all(|r| r.len() == 20), "{recs:?}");
    }

    /// Le numéro de l'activité sur ses contributions d'activité ; vide sur une
    /// contribution sans activité (200, acquisition, 415) et en méthode effective
    /// (M8).
    #[test]
    fn la_colonne_activite_porte_le_numero_de_l_activite() {
        let (_, recs) = lire(&formulaire_tdfn());
        let corps = &recs[1..];
        let activites = |id: &str| -> Vec<(&str, &str)> {
            corps
                .iter()
                .filter(|r| r[17] == id)
                .map(|r| (r[0].as_str(), r[ACTIVITE].as_str()))
                .collect()
        };
        let c = CHIFFRE_PAR_ACTIVITE.to_string();
        let a = activites("1");
        assert!(a.contains(&(c.as_str(), "12345")), "{a:?}");
        assert!(
            a.contains(&(CHIFFRE_CONTRE_PRESTATIONS.to_string().as_str(), "")),
            "{a:?}"
        );
        assert!(activites("2").contains(&(c.as_str(), "20000")));
        assert!(activites("4").contains(&(c.as_str(), "30000")));
        assert!(activites("5").iter().all(|(_, n)| n.is_empty()));
        assert!(activites("6").iter().all(|(_, n)| n.is_empty()));
        // Effective : la colonne existe, vide partout.
        let (_, recs) = lire(&fixture());
        assert!(recs[1..].iter().all(|r| r[ACTIVITE].is_empty()));
        // Une activité absente de `suppliesPerActivity` : vide.
        let mut form = formulaire_tdfn();
        form.supplies_per_activity = Some(Vec::new());
        let (_, recs) = lire(&form);
        assert!(recs[1..].iter().all(|r| r[ACTIVITE].is_empty()));
    }

    /// Deux activités au même chiffre et au même taux : leurs enregistrements se
    /// groupent par activité, dans l'ordre de `suppliesPerActivity` (A sur les
    /// lignes 1 et 3, puis B sur la ligne 2), non dans l'ordre des lignes (M9).
    #[test]
    fn les_enregistrements_d_activite_se_groupent_par_activite() {
        let (_, recs) = lire(&formulaire_tdfn());
        let c = CHIFFRE_PAR_ACTIVITE.to_string();
        let ordre: Vec<(&str, &str)> = recs[1..]
            .iter()
            .filter(|r| r[0] == c)
            .map(|r| (r[ACTIVITE].as_str(), r[17].as_str()))
            .collect();
        assert_eq!(
            ordre,
            [
                ("12345", "1"),
                ("12345", "3"),
                ("20000", "2"),
                ("30000", "4")
            ]
        );
    }

    /// Ordre TDFN : 200, puis les 323 des activités et le 383 des acquisitions,
    /// avant le 415 (M17) ; la somme des `Montant` par chiffre, activité et partie
    /// redonne la base de chaque ligne par activité.
    #[test]
    fn l_ordre_tdfn_et_la_somme_par_activite() {
        let form = formulaire_tdfn();
        let (_, recs) = lire(&form);
        let chiffres: Vec<&str> = recs[1..].iter().map(|r| r[0].as_str()).collect();
        let premier = |c: u16| chiffres.iter().position(|x| *x == c.to_string()).unwrap();
        assert!(premier(CHIFFRE_CONTRE_PRESTATIONS) < premier(CHIFFRE_PAR_ACTIVITE));
        assert!(premier(CHIFFRE_PAR_ACTIVITE) < premier(CHIFFRE_ACQUISITION_2024));
        assert!(premier(CHIFFRE_ACQUISITION_2024) < premier(CHIFFRE_CORRECTION_PREALABLE));
        let mut sommes: BTreeMap<String, Decimal> = BTreeMap::new();
        for r in recs[1..]
            .iter()
            .filter(|r| r[0] == CHIFFRE_PAR_ACTIVITE.to_string())
        {
            assert_eq!(r[2], "base");
            *sommes.entry(r[ACTIVITE].clone()).or_default() += r[3].parse::<Decimal>().unwrap();
        }
        for a in form.supplies_per_activity.as_ref().unwrap() {
            assert_eq!(sommes[&a.activity_number], a.base, "{}", a.activity_number);
        }
    }

    /// `rang_du_chiffre` sur la liste de la méthode : en TDFN, le 323 et le 383 se
    /// rangent avant le 415, premier chiffre de la section II. Seul l'**ordre
    /// observable** est asserté (revue P1, L4) : la liste simple est une sous-suite
    /// ordonnée de la liste effective, si bien que la mutation M17 (lire la liste
    /// effective) est équivalente en sortie ; aucun rang interne n'est épinglé.
    #[test]
    fn rang_du_chiffre_range_les_activites_avant_le_415() {
        use kesh_core::accounting::vat_codes::VatMethod;
        use kesh_core::accounting::vat_form::chiffres_de_la_methode;
        let simple = chiffres_de_la_methode(VatMethod::NetTaxRate);
        let rang_415 = rang_du_chiffre(simple, CHIFFRE_CORRECTION_PREALABLE);
        assert!(rang_du_chiffre(simple, CHIFFRE_PAR_ACTIVITE) < rang_415);
        assert!(rang_du_chiffre(simple, CHIFFRE_ACQUISITION_2024) < rang_415);
        assert!(
            rang_du_chiffre(simple, CHIFFRE_CONTRE_PRESTATIONS)
                < rang_du_chiffre(simple, CHIFFRE_PAR_ACTIVITE)
        );
    }

    /// Revue P1 (L2) — la colonne `Taux` d'un enregistrement d'activité porte le
    /// taux net de l'activité (vide pour une activité sans taux net) ; celle d'un
    /// chiffre fixe (200, 415) est vide.
    #[test]
    fn la_colonne_taux_porte_le_taux_net_d_une_activite() {
        let (_, recs) = lire(&formulaire_tdfn());
        let c = CHIFFRE_PAR_ACTIVITE.to_string();
        let taux = |numero: &str| -> Vec<String> {
            recs[1..]
                .iter()
                .filter(|r| r[0] == c && r[ACTIVITE] == numero)
                .map(|r| r[1].clone())
                .collect()
        };
        assert_eq!(taux("12345"), ["6.20", "6.20"]);
        assert_eq!(taux("30000"), [""]);
        for r in recs[1..].iter().filter(|r| {
            r[0] == CHIFFRE_CONTRE_PRESTATIONS.to_string()
                || r[0] == CHIFFRE_CORRECTION_PREALABLE.to_string()
        }) {
            assert_eq!(r[1], "", "{r:?}");
        }
    }
}
