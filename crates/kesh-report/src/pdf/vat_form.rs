//! Story 83-2a — le PDF du formulaire de décompte de la TVA (méthode effective),
//! présenté comme le formulaire de l'AFC : en-tête, mention « provisoire »,
//! avertissements, puis les sections I (chiffre d'affaires), II (calcul de
//! l'impôt) et III (autres flux de fonds).
//!
//! Story 86-5b (AC-17) — en **méthode simple** (TDFN, taux forfaitaire), la
//! section II imprime une ligne par activité ([`dessiner_activites`], au
//! chiffre que porte chaque ligne, 323) après les lignes par taux des ventes
//! (vides en méthode simple) ; titre, en-têtes et libellés du 415 et du 479
//! suivent la méthode par les libellés que `kesh-api` résout. Les taux
//! s'impriment par le formateur serveur unique,
//! [`kesh_core::accounting::vat_lines::format_vat_rate`], dans la langue
//! [`VatFormPdfLabels::rate_language`].
//!
//! Module **enfant** de [`crate::pdf`] : il emploie `PdfBuilder`, ses champs,
//! ses méthodes et les constantes de mise en page du parent sans en changer la
//! visibilité. Aucun libellé n'est écrit ici : tous viennent de
//! [`VatFormPdfLabels`], que `kesh-api` remplit depuis `kesh-i18n` dans la
//! langue de la comptabilité (AC-5).
//!
//! **Chaque section est une fonction** (`dessiner_*`), pour qu'une story aval
//! (83-3b : corrections, part non déductible) ajoute les siennes sans réécrire
//! le rendu ; [`couper_en_lignes`] est la **seule** aide de retour à la ligne
//! du rendu, qu'elle réemploie.
//!
//! **Aucun numéro de chiffre écrit en dur** hors des deux totaux propres au
//! formulaire ([`CHIFFRE_TOTAL_IMPOT_DU`], [`CHIFFRE_TOTAL_IMPOT_PREALABLE`]) :
//! la répartition entre sections se lit dans `CHIFFRES_DU_FORMULAIRE` et les
//! constantes `CHIFFRE_*` de `kesh-core` ; les lignes par taux se lisent dans
//! le formulaire.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use kesh_core::accounting::vat_form::{
    CHIFFRE_AUTRES_FONDS, CHIFFRE_AVOIR, CHIFFRE_IMPOT_DU, CHIFFRE_PREALABLE_CHARGES,
    CHIFFRE_SUBVENTIONS, CHIFFRES_DU_FORMULAIRE, CodeAvertissementFormulaire, FormulaireTva,
    LigneParTaux,
};
use kesh_core::accounting::vat_lines::{LangueTaux, format_vat_rate};
use kesh_vat::tax::{MergedAcquisition, merge_acquisitions};
use kesh_vat::{Amount, RatedTurnover, TaxRate};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use super::{
    AMOUNT_RIGHT_MM, FONT_SIZE_PT, LINE_HEIGHT_MM, MARGIN_LEFT_MM, PdfBuilder, PdfContext,
    draw_header_with_colon, format_swiss_amount, format_swiss_date, largeur_mm,
};
use crate::errors::ReportError;

/// Le chiffre du **total de l'impôt dû** (`totals.taxDue`) : un total propre au
/// formulaire, chiffre d'aucun code ni de `figures`. Seule écriture de ce
/// nombre dans le code de production.
pub const CHIFFRE_TOTAL_IMPOT_DU: u16 = 399;

/// Le chiffre du **total de l'impôt préalable** (`totals.inputTax`) : un total
/// propre au formulaire. Seule écriture de ce nombre dans le code de production.
pub const CHIFFRE_TOTAL_IMPOT_PREALABLE: u16 = 479;

/// Ce que le formulaire ne porte pas et que l'en-tête imprime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatFormPdfEntete {
    /// Le numéro TVA de l'inscription suisse qui couvre le dernier jour assujetti
    /// de la période (C-2-7), mis en forme ; ligne omise si `None`.
    pub vat_number: Option<String>,
    /// La date d'établissement du document (jour de Zurich).
    pub established_on: NaiveDate,
}

/// Les libellés du PDF, **résolus** par `kesh-api` dans la langue de la
/// comptabilité, à partir du formulaire rendu (AC-5) : un libellé par chiffre
/// présent, par ligne par taux (même rang que `suppliesPerRate` et
/// `acquisitions`), par code d'avertissement présent, plus les libellés fixes.
/// Aucun défaut écrit ici : un libellé absent s'imprime vide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VatFormPdfLabels {
    /// Titre (« Décompte TVA — méthode effective »).
    pub title: String,
    /// Nom de la période (« Trimestre 2 de 2025 »), sous la période.
    pub period_name: String,
    /// Libellé du numéro TVA.
    pub uid: String,
    /// Libellé de la date d'établissement.
    pub established_on: String,
    /// Mention « provisoire ».
    pub provisional: String,
    /// Nombre d'avertissements bloquants et autres, variables déjà résolues.
    pub warnings_count: String,
    /// Mention d'un décompte qui laisse des lignes non comptées.
    pub not_fileable: String,
    /// Titre de la section I.
    pub section_turnover: String,
    /// Titre de la section II.
    pub section_tax: String,
    /// Titre de la section III.
    pub section_other: String,
    /// En-têtes de colonnes.
    pub column_box: String,
    pub column_rate: String,
    pub column_base: String,
    pub column_tax: String,
    pub column_amount: String,
    /// Libellé de chaque chiffre imprimé (ceux de `figures`, 399 et 479).
    pub boxes: BTreeMap<u16, String>,
    /// Libellé de chaque élément de `suppliesPerRate`, même rang.
    pub supplies: Vec<String>,
    /// Story 86-5b (AC-17) — libellé de chaque élément de
    /// `suppliesPerActivity` (« Activité 12345 — Conseil »), même rang ; vide
    /// en méthode effective.
    pub activities: Vec<String>,
    /// Libellé de chaque élément d'`acquisitions`, même rang.
    pub acquisitions: Vec<String>,
    /// Libellé de la ligne unique d'un chiffre d'acquisition à plusieurs lignes.
    pub acquisition_total: String,
    /// Mention « taux différents réunis ».
    pub acquisition_mixed_rates: String,
    /// Libellé du solde arrondi.
    pub payable_rounded: String,
    /// Titre de chaque code d'avertissement présent.
    pub warnings: BTreeMap<CodeAvertissementFormulaire, String>,
    /// Story 86-9 (revue Pt2p2, L1) — titre de la section des lignes que la méthode ne
    /// compte pas (`vat-form-pdf-lines-not-counted`).
    pub not_counted_title: String,
    /// Ce qu'est chaque ligne non comptée et ce que son omission fait au chiffre
    /// d'affaires, au rang de [`lignes_non_comptees`].
    pub not_counted: Vec<String>,
    /// Les phrases du total de ces lignes (aucune : pas de vente parmi elles).
    pub not_counted_totals: Vec<String>,
    /// Story 83-3b (AC-10) — titre de la section des corrections de l'impôt
    /// préalable (`vat-form-corrections-title`).
    pub corrections_title: String,
    /// Le mot qui précède le numéro d'écriture d'une correction
    /// (`vat-form-column-entry`).
    pub column_entry: String,
    /// Titre de la section de la part non déductible.
    pub non_deductible_title: String,
    /// Phrase « information, part déductible du code aujourd'hui ».
    pub non_deductible_note: String,
    /// Libellé de la part déductible du code (en-tête d'une entrée).
    pub non_deductible_pct: String,
    /// Libellés des cinq lignes d'une entrée de part non déductible.
    pub non_deductible_base: String,
    pub expected_tax: String,
    pub expected_deductible: String,
    pub expected_non_deductible: String,
    pub deducted_tax: String,
    /// Mention « taux inconnu à la date ».
    pub unknown_rate: String,
    /// Story 86-5b (AC-26) — la langue d'écriture des taux
    /// ([`format_vat_rate`]), celle de la comptabilité.
    pub rate_language: LangueTaux,
}

// ---------------------------------------------------------------------------
// Mise en page (mm depuis le bord gauche de la page)
// ---------------------------------------------------------------------------

/// Colonne du numéro de chiffre.
const X_CHIFFRE_MM: f32 = MARGIN_LEFT_MM;
/// Début de la colonne du libellé.
const X_LIBELLE_MM: f32 = MARGIN_LEFT_MM + 12.0;
/// Bord droit de la colonne du taux (lignes par taux).
const TAUX_DROITE_MM: f32 = 118.0;
/// Bord droit de la colonne de la base (lignes par taux).
const BASE_DROITE_MM: f32 = AMOUNT_RIGHT_MM - 35.0;
/// Fin du libellé d'une ligne à un montant : le plus long montant plausible
/// mesure 23,4 mm en gras et finit à `AMOUNT_RIGHT_MM`.
const FIN_LIBELLE_MONTANT_MM: f32 = AMOUNT_RIGHT_MM - 28.0;
/// Fin du libellé d'une ligne par taux : avant la colonne du taux.
const FIN_LIBELLE_TAUX_MM: f32 = TAUX_DROITE_MM - 16.0;

/// Coupe `texte` en lignes qui tiennent dans `largeur_max_mm` (Helvetica, ou
/// Helvetica-Bold si `gras`, au corps du texte), aux espaces ; un mot plus long
/// que la colonne se coupe **dans le mot**, en dernier recours (au moins un
/// caractère par ligne). Mesure par [`largeur_mm`]. Texte vide : aucune ligne.
///
/// **Seule** aide de retour à la ligne du rendu du formulaire (83-3b la
/// réemploie).
pub(crate) fn couper_en_lignes(texte: &str, largeur_max_mm: f32, gras: bool) -> Vec<String> {
    let tient = |s: &str| largeur_mm(s, FONT_SIZE_PT, gras) <= largeur_max_mm;
    let mut lignes = Vec::new();
    let mut courante = String::new();
    // Une espace insécable (U+00A0) lie ses deux voisins : le mot reste d'un bloc à la coupe, puis
    // s'imprime en espace ordinaire — `lopdf` retire U+00A0 et U+202F, absents de WinAnsi sous
    // un octet imprimable (`kesh_qrbill::largeurs`), et le blanc disparaîtrait au rendu.
    for mot in texte
        .split(|c: char| c.is_whitespace() && c != INSECABLE)
        .filter(|m| !m.is_empty())
    {
        // Une U+00A0 de tête ou de queue n'a pas de voisin à lier : elle ne laisse ni espace
        // parasite ni double espace (le mot réduit à ces blancs est sauté).
        let mot = mot.replace(INSECABLE, " ");
        let mot = mot.trim();
        if mot.is_empty() {
            continue;
        }
        let essai = if courante.is_empty() {
            mot.to_string()
        } else {
            format!("{courante} {mot}")
        };
        if tient(&essai) {
            courante = essai;
            continue;
        }
        if !courante.is_empty() {
            lignes.push(std::mem::take(&mut courante));
        }
        let mut reste = mot.to_string();
        while !tient(&reste) {
            let mut coupe = 0;
            for (i, c) in reste.char_indices() {
                let fin = i + c.len_utf8();
                if !tient(&reste[..fin]) {
                    break;
                }
                coupe = fin;
            }
            if coupe == 0 {
                coupe = reste.chars().next().map_or(reste.len(), char::len_utf8);
            }
            lignes.push(reste[..coupe].to_string());
            reste = reste[coupe..].to_string();
        }
        courante = reste;
    }
    if !courante.is_empty() {
        lignes.push(courante);
    }
    lignes
}

/// Une ligne du formulaire : le numéro du chiffre (s'il y en a un), le libellé
/// coupé à `fin_libelle_mm`, puis les montants `(texte, bord droit)` alignés à
/// droite **sur la dernière ligne du libellé**. Garde ensemble les lignes du
/// libellé (saut de page avant si elles ne tiennent pas).
fn ligne(
    b: &mut PdfBuilder,
    chiffre: Option<u16>,
    libelle: &str,
    fin_libelle_mm: f32,
    montants: &[(String, f32)],
    gras: bool,
) {
    let lignes = couper_en_lignes(libelle, fin_libelle_mm - X_LIBELLE_MM, gras);
    let n = lignes.len().max(1);
    b.ensure_space_for_rows(n as f32);
    if let Some(c) = chiffre {
        b.write_inline(&c.to_string(), FONT_SIZE_PT, gras, X_CHIFFRE_MM);
    }
    for (i, l) in lignes.iter().enumerate() {
        b.write_inline(l, FONT_SIZE_PT, gras, X_LIBELLE_MM);
        if i + 1 < n {
            b.cursor_y -= LINE_HEIGHT_MM;
        }
    }
    for (texte, droite) in montants {
        b.write_right(texte, FONT_SIZE_PT, gras, *droite);
    }
    b.cursor_y -= LINE_HEIGHT_MM;
}

/// Une ligne de chiffre à un montant.
fn ligne_de_chiffre(b: &mut PdfBuilder, chiffre: u16, libelle: &str, montant: Decimal, gras: bool) {
    ligne(
        b,
        Some(chiffre),
        libelle,
        FIN_LIBELLE_MONTANT_MM,
        &[(format_swiss_amount(montant), AMOUNT_RIGHT_MM)],
        gras,
    );
}

/// Une ligne par taux : chiffre, libellé, taux, base, impôt.
fn ligne_par_taux(
    b: &mut PdfBuilder,
    chiffre: u16,
    libelle: &str,
    (taux, base, impot): (Decimal, Decimal, Decimal),
    gras: bool,
    langue: LangueTaux,
) {
    ligne(
        b,
        Some(chiffre),
        libelle,
        FIN_LIBELLE_TAUX_MM,
        &[
            (format_vat_rate(&taux, langue), TAUX_DROITE_MM),
            (format_swiss_amount(base), BASE_DROITE_MM),
            (format_swiss_amount(impot), AMOUNT_RIGHT_MM),
        ],
        gras,
    );
}

/// Le titre d'une section, en gras, précédé d'un blanc.
fn titre_de_section(b: &mut PdfBuilder, titre: &str) {
    b.cursor_y -= LINE_HEIGHT_MM * 0.5;
    b.ensure_space_for_rows(2.0);
    b.write_line(titre, FONT_SIZE_PT, true, 0.0);
}

/// Le libellé d'un chiffre (vide s'il manque).
fn libelle_du_chiffre(labels: &VatFormPdfLabels, chiffre: u16) -> &str {
    labels.boxes.get(&chiffre).map_or("", String::as_str)
}

// ---------------------------------------------------------------------------
// La ligne unique d'un chiffre d'acquisition (C-2-23)
// ---------------------------------------------------------------------------

/// La ligne d'un chiffre d'acquisition **telle que la crate l'écrit**
/// ([`merge_acquisitions`], D8 de 83-5a) : au taux le plus élevé, base = impôt
/// exact total ÷ ce taux arrondie au centime, impôt = `merged_tax`. Fonction
/// pure, publique (83-5b la réemploie pour comparer la ligne du PDF à l'élément
/// du XML).
///
/// `None` si `lignes` est vide, si un taux n'est pas un entier de centièmes ou
/// une base un entier de centimes, ou sur un dépassement de la crate : la ligne
/// de total est alors omise (le XML de 83-5b refuse ce cas).
pub fn acquisition_fusionnee(lignes: &[LigneParTaux]) -> Option<MergedAcquisition> {
    let converties: Option<Vec<RatedTurnover>> = lignes
        .iter()
        .map(|l| {
            let centiemes = entier_exact(l.rate * Decimal::ONE_HUNDRED)?.to_u32()?;
            let centimes = entier_exact(l.base * Decimal::ONE_HUNDRED)?.to_i64()?;
            Some(RatedTurnover {
                tax_rate: TaxRate::from_hundredths(centiemes).ok()?,
                turnover: Amount::from_cents(centimes),
            })
        })
        .collect();
    merge_acquisitions(&converties?).ok().flatten()
}

/// `valeur` si elle est entière, sinon `None`.
fn entier_exact(valeur: Decimal) -> Option<Decimal> {
    valeur.fract().is_zero().then_some(valeur)
}

/// La ligne écrite, en `Decimal` du rendu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneFusionnee {
    /// Taux (pourcent, deux décimales).
    pub rate: Decimal,
    /// Base (francs, deux décimales).
    pub base: Decimal,
    /// Impôt exact de la ligne écrite (francs, douze décimales).
    pub tax: Decimal,
}

/// Le retour **exact** aux `Decimal` du rendu d'une ligne fusionnée : taux en
/// centièmes, base en centimes, impôt en 10⁻¹² franc (une ligne seule a un impôt
/// entier dans cette unité). `None` si la conversion de l'impôt échoue (la
/// ligne est alors omise, comme un dépassement). Publique : 83-5b la réemploie.
pub fn ligne_fusionnee_en_decimal(m: &MergedAcquisition) -> Option<LigneFusionnee> {
    let tax = Decimal::try_from_i128_with_scale(m.merged_tax.floor_units(), 12).ok()?;
    Some(LigneFusionnee {
        rate: Decimal::new(i64::from(m.line.tax_rate.hundredths()), 2),
        base: Decimal::new(m.line.turnover.cents(), 2),
        tax,
    })
}

// ---------------------------------------------------------------------------
// Sections
// ---------------------------------------------------------------------------

/// En-tête : société, titre, période aux bornes **assujetties** (repli sur les
/// bornes calendaires, jamais de `unwrap`), nom de la période, numéro TVA (s'il
/// y en a un) et date d'établissement.
fn dessiner_en_tete(
    b: &mut PdfBuilder,
    form: &FormulaireTva,
    ctx: &PdfContext,
    entete: &VatFormPdfEntete,
    labels: &VatFormPdfLabels,
) {
    let du = form.period.from.unwrap_or(form.period.calendar_from);
    let au = form.period.till.unwrap_or(form.period.calendar_till);
    draw_header_with_colon(
        b,
        ctx,
        &labels.title,
        du,
        au,
        Some(&labels.period_name),
        ":",
    );
    // `draw_header_with_colon` laisse une ligne d'espace : le numéro et la date la
    // suivent, puis une autre. Story 83-6 (solde, 83-3b L1) : « : » sans espace
    // avant, comme les sections de la 83-3b (règle au registre, C-6-8).
    b.cursor_y += LINE_HEIGHT_MM;
    if let Some(numero) = &entete.vat_number {
        b.write_line(
            &format!("{}: {numero}", labels.uid),
            FONT_SIZE_PT,
            false,
            0.0,
        );
    }
    b.write_line(
        &format!(
            "{}: {}",
            labels.established_on,
            format_swiss_date(entete.established_on)
        ),
        FONT_SIZE_PT,
        false,
        0.0,
    );
    b.cursor_y -= LINE_HEIGHT_MM;
}

/// « Provisoire » en gras sous l'en-tête, si la période n'est pas terminée.
fn dessiner_provisoire(b: &mut PdfBuilder, form: &FormulaireTva, labels: &VatFormPdfLabels) {
    if form.period.provisional {
        ligne(b, None, &labels.provisional, AMOUNT_RIGHT_MM, &[], true);
        b.cursor_y -= LINE_HEIGHT_MM * 0.5;
    }
}

/// Le bloc des avertissements, s'il y en a : le compte (bloquants, autres),
/// une ligne par code présent dans l'ordre de `CodeAvertissementFormulaire::ALL`
/// avec le **nombre d'avertissements** de ce code (non de lignes), et, si l'un
/// est bloquant, la mention d'un décompte à corriger avant le dépôt.
fn dessiner_avertissements(b: &mut PdfBuilder, form: &FormulaireTva, labels: &VatFormPdfLabels) {
    if form.warnings.is_empty() {
        return;
    }
    ligne(b, None, &labels.warnings_count, AMOUNT_RIGHT_MM, &[], true);
    for code in CodeAvertissementFormulaire::ALL {
        let nombre = form.warnings.iter().filter(|w| w.code == code).count();
        if nombre == 0 {
            continue;
        }
        let titre = labels.warnings.get(&code).map_or("", String::as_str);
        ligne(
            b,
            None,
            titre,
            FIN_LIBELLE_MONTANT_MM,
            &[(nombre.to_string(), AMOUNT_RIGHT_MM)],
            false,
        );
    }
    if form.a_un_avertissement_bloquant() {
        ligne(b, None, &labels.not_fileable, AMOUNT_RIGHT_MM, &[], true);
    }
    b.cursor_y -= LINE_HEIGHT_MM * 0.5;
}

/// Story 86-9 (revue Pt2p2, L1) — les lignes que la méthode de l'année ne compte pas,
/// dans l'ordre des avertissements : l'ordre de [`VatFormPdfLabels::not_counted`].
pub fn lignes_non_comptees(
    form: &FormulaireTva,
) -> impl Iterator<Item = &kesh_core::accounting::vat_form::AvertissementFormulaire> {
    form.warnings
        .iter()
        .filter(|w| w.code == CodeAvertissementFormulaire::LineNotServedByMethod)
}

/// Les lignes non comptées, **avant** les chiffres qu'elles faussent : l'écriture et le
/// montant de chacune, ce qu'elle est, puis les totaux en gras. Rien sans elles.
fn dessiner_lignes_non_comptees(
    b: &mut PdfBuilder,
    form: &FormulaireTva,
    labels: &VatFormPdfLabels,
) {
    if lignes_non_comptees(form).next().is_none() {
        return;
    }
    titre_de_section(b, &labels.not_counted_title);
    for (w, texte) in lignes_non_comptees(form).zip(&labels.not_counted) {
        let ecriture = w
            .entry_number
            .map_or_else(String::new, |n| format!("{} {n} — ", labels.column_entry));
        ligne(
            b,
            None,
            &format!("{ecriture}{texte}"),
            FIN_LIBELLE_MONTANT_MM,
            &[(
                w.amount.map_or_else(String::new, format_swiss_amount),
                AMOUNT_RIGHT_MM,
            )],
            false,
        );
    }
    for total in &labels.not_counted_totals {
        ligne(b, None, total, AMOUNT_RIGHT_MM, &[], true);
    }
}

/// Les chiffres de la section I : ceux qui précèdent le chiffre de l'impôt
/// préalable sur les charges dans l'ordre du formulaire.
fn chiffres_de_la_section_i() -> &'static [u16] {
    let fin = CHIFFRES_DU_FORMULAIRE
        .iter()
        .position(|c| *c == CHIFFRE_PREALABLE_CHARGES)
        .unwrap_or(CHIFFRES_DU_FORMULAIRE.len());
    &CHIFFRES_DU_FORMULAIRE[..fin]
}

/// Les chiffres de la section III.
const CHIFFRES_DE_LA_SECTION_III: [u16; 2] = [CHIFFRE_SUBVENTIONS, CHIFFRE_AUTRES_FONDS];

/// Une ligne d'en-tête de colonnes (en gras).
fn en_tete_de_colonnes(b: &mut PdfBuilder, labels: &VatFormPdfLabels, par_taux: bool) {
    // Story 86-9 (revue Pt2p4) — chaque en-tête passe à la ligne dans sa colonne, entre
    // le bord droit de la colonne précédente (plus un blanc) et le sien : « Taux net » et
    // « Chiffre d'affaires TVA comprise » se chevauchaient en TDFN.
    const BLANC_MM: f32 = 3.0;
    let montants = if par_taux {
        vec![
            (&labels.column_rate, X_LIBELLE_MM, TAUX_DROITE_MM),
            (
                &labels.column_base,
                TAUX_DROITE_MM + BLANC_MM,
                BASE_DROITE_MM,
            ),
            (
                &labels.column_tax,
                BASE_DROITE_MM + BLANC_MM,
                AMOUNT_RIGHT_MM,
            ),
        ]
    } else {
        vec![(&labels.column_amount, X_LIBELLE_MM, AMOUNT_RIGHT_MM)]
    };
    let lignes: Vec<(Vec<String>, f32)> = montants
        .iter()
        .map(|(texte, gauche, droite)| (couper_en_lignes(texte, droite - gauche, true), *droite))
        .collect();
    let rangs = lignes
        .iter()
        .map(|(l, _)| l.len())
        .max()
        .unwrap_or(0)
        .max(1);
    for rang in 0..rangs {
        b.ensure_space_for_row();
        if rang == 0 {
            b.write_inline(&labels.column_box, FONT_SIZE_PT, true, X_CHIFFRE_MM);
        }
        for (morceaux, droite) in &lignes {
            if let Some(texte) = morceaux.get(rang) {
                b.write_right(texte, FONT_SIZE_PT, true, *droite);
            }
        }
        b.cursor_y -= LINE_HEIGHT_MM;
    }
}

/// I. Chiffre d'affaires : les chiffres de la section, **dans l'ordre de
/// `figures`** (le total 299 en gras).
fn dessiner_section_chiffre_d_affaires(
    b: &mut PdfBuilder,
    form: &FormulaireTva,
    labels: &VatFormPdfLabels,
) {
    titre_de_section(b, &labels.section_turnover);
    en_tete_de_colonnes(b, labels, false);
    let section = chiffres_de_la_section_i();
    let dernier = section.last().copied();
    for f in form.figures.iter().filter(|f| section.contains(&f.chiffre)) {
        let gras = Some(f.chiffre) == dernier;
        ligne_de_chiffre(
            b,
            f.chiffre,
            libelle_du_chiffre(labels, f.chiffre),
            f.amount,
            gras,
        );
    }
}

/// II. Calcul de l'impôt : les lignes par taux des ventes, celles des
/// acquisitions (et, pour un chiffre à plusieurs lignes, sa ligne unique telle
/// que la crate l'écrit), le total de l'impôt dû, l'impôt préalable, son total,
/// puis le montant à payer ou l'avoir (et le solde arrondi si demandé).
fn dessiner_section_impot(b: &mut PdfBuilder, form: &FormulaireTva, labels: &VatFormPdfLabels) {
    titre_de_section(b, &labels.section_tax);
    en_tete_de_colonnes(b, labels, true);
    for (i, l) in form.supplies_per_rate.iter().enumerate() {
        let libelle = labels.supplies.get(i).map_or("", String::as_str);
        ligne_par_taux(
            b,
            l.chiffre,
            libelle,
            (l.rate, l.base, l.tax),
            false,
            labels.rate_language,
        );
    }
    dessiner_activites(b, form, labels);
    dessiner_acquisitions(b, form, labels);
    ligne_de_chiffre(
        b,
        CHIFFRE_TOTAL_IMPOT_DU,
        libelle_du_chiffre(labels, CHIFFRE_TOTAL_IMPOT_DU),
        form.totals.tax_due,
        true,
    );
    let section_i = chiffres_de_la_section_i();
    for f in form.figures.iter().filter(|f| {
        !section_i.contains(&f.chiffre)
            && !CHIFFRES_DE_LA_SECTION_III.contains(&f.chiffre)
            && f.chiffre != CHIFFRE_IMPOT_DU
            && f.chiffre != CHIFFRE_AVOIR
    }) {
        ligne_de_chiffre(
            b,
            f.chiffre,
            libelle_du_chiffre(labels, f.chiffre),
            f.amount,
            false,
        );
    }
    ligne_de_chiffre(
        b,
        CHIFFRE_TOTAL_IMPOT_PREALABLE,
        libelle_du_chiffre(labels, CHIFFRE_TOTAL_IMPOT_PREALABLE),
        form.totals.input_tax,
        true,
    );
    let du = form.chiffre(CHIFFRE_IMPOT_DU).unwrap_or_default();
    let avoir = form.chiffre(CHIFFRE_AVOIR).unwrap_or_default();
    let (chiffre, montant) = if avoir.is_zero() || !du.is_zero() {
        (CHIFFRE_IMPOT_DU, du)
    } else {
        (CHIFFRE_AVOIR, avoir)
    };
    ligne_de_chiffre(
        b,
        chiffre,
        libelle_du_chiffre(labels, chiffre),
        montant,
        true,
    );
    if form.round_payable_to_5ct {
        ligne(
            b,
            None,
            &labels.payable_rounded,
            FIN_LIBELLE_MONTANT_MM,
            &[(
                format_swiss_amount(form.totals.payable_rounded.abs()),
                AMOUNT_RIGHT_MM,
            )],
            false,
        );
    }
}

/// Story 86-5b (AC-17) — les lignes par activité d'une méthode simple, dans
/// l'ordre de `suppliesPerActivity` : le chiffre que porte la ligne (323, lu de
/// la ligne, jamais écrit ici), le libellé de l'activité, le taux net de l'année,
/// le chiffre d'affaires TVA comprise et l'impôt ; « — » pour un taux ou un
/// impôt absent (taux net manquant). Rien en méthode effective (`None`).
fn dessiner_activites(b: &mut PdfBuilder, form: &FormulaireTva, labels: &VatFormPdfLabels) {
    let Some(activites) = &form.supplies_per_activity else {
        return;
    };
    for (i, a) in activites.iter().enumerate() {
        let libelle = labels.activities.get(i).map_or("", String::as_str);
        let taux = a.rate.map_or_else(
            || SANS_VALEUR.to_string(),
            |r| format_vat_rate(&r, labels.rate_language),
        );
        let impot = a
            .tax
            .map_or_else(|| SANS_VALEUR.to_string(), format_swiss_amount);
        ligne(
            b,
            Some(a.chiffre),
            libelle,
            FIN_LIBELLE_TAUX_MM,
            &[
                (taux, TAUX_DROITE_MM),
                (format_swiss_amount(a.base), BASE_DROITE_MM),
                (impot, AMOUNT_RIGHT_MM),
            ],
            false,
        );
    }
}

/// La cellule d'une valeur absente (taux net manquant, impôt non calculable).
const SANS_VALEUR: &str = "—";

/// Les acquisitions, chiffre par chiffre dans l'ordre d'`acquisitions` : leurs
/// lignes par taux, puis, pour un chiffre qui en porte plusieurs, la ligne
/// unique que la crate écrit (en gras), et la mention « taux différents
/// réunis » si les taux diffèrent. Une ligne qui ne se convertit pas omet le
/// total et sa mention.
fn dessiner_acquisitions(b: &mut PdfBuilder, form: &FormulaireTva, labels: &VatFormPdfLabels) {
    let mut chiffres: Vec<u16> = Vec::new();
    for l in &form.acquisitions {
        if !chiffres.contains(&l.chiffre) {
            chiffres.push(l.chiffre);
        }
    }
    for chiffre in chiffres {
        let du_chiffre: Vec<(usize, &LigneParTaux)> = form
            .acquisitions
            .iter()
            .enumerate()
            .filter(|(_, l)| l.chiffre == chiffre)
            .collect();
        for (i, l) in &du_chiffre {
            let libelle = labels.acquisitions.get(*i).map_or("", String::as_str);
            ligne_par_taux(
                b,
                l.chiffre,
                libelle,
                (l.rate, l.base, l.tax),
                false,
                labels.rate_language,
            );
        }
        if du_chiffre.len() < 2 {
            continue;
        }
        let lignes: Vec<LigneParTaux> = du_chiffre.iter().map(|(_, l)| (*l).clone()).collect();
        let Some(fusion) = acquisition_fusionnee(&lignes) else {
            continue;
        };
        let Some(ecrite) = ligne_fusionnee_en_decimal(&fusion) else {
            continue;
        };
        ligne_par_taux(
            b,
            chiffre,
            &labels.acquisition_total,
            (ecrite.rate, ecrite.base, ecrite.tax),
            true,
            labels.rate_language,
        );
        if fusion.rates.len() > 1 {
            ligne(
                b,
                None,
                &labels.acquisition_mixed_rates,
                FIN_LIBELLE_TAUX_MM,
                &[],
                false,
            );
        }
    }
}

/// III. Autres flux de fonds : 900 et 910, dans l'ordre de `figures`.
fn dessiner_section_autres_flux(
    b: &mut PdfBuilder,
    form: &FormulaireTva,
    labels: &VatFormPdfLabels,
) {
    titre_de_section(b, &labels.section_other);
    en_tete_de_colonnes(b, labels, false);
    for f in form
        .figures
        .iter()
        .filter(|f| CHIFFRES_DE_LA_SECTION_III.contains(&f.chiffre))
    {
        ligne_de_chiffre(
            b,
            f.chiffre,
            libelle_du_chiffre(labels, f.chiffre),
            f.amount,
            false,
        );
    }
}

/// Story 83-3b (AC-10, C-3b-6) — les corrections de l'impôt préalable, après
/// les chiffres : regroupées **par chiffre des entrées** (ordre de première
/// apparition, celui de la réponse), chaque chiffre par son libellé
/// (`vat-codes-box-<n>`, aucun numéro écrit ici), puis une ligne par correction :
/// « date, écriture n, code — motif », qui passe à la ligne, et son montant à
/// droite. Le motif est un texte libre : ses sauts de ligne et tabulations
/// deviennent des espaces ([`couper_en_lignes`] coupe aux blancs). Rien sans
/// correction.
fn dessiner_corrections(b: &mut PdfBuilder, form: &FormulaireTva, labels: &VatFormPdfLabels) {
    if form.corrections.is_empty() {
        return;
    }
    titre_de_section(b, &labels.corrections_title);
    let mut chiffres: Vec<u16> = Vec::new();
    for c in &form.corrections {
        if !chiffres.contains(&c.chiffre) {
            chiffres.push(c.chiffre);
        }
    }
    for chiffre in chiffres {
        ligne(
            b,
            Some(chiffre),
            libelle_du_chiffre(labels, chiffre),
            AMOUNT_RIGHT_MM,
            &[],
            true,
        );
        for c in form.corrections.iter().filter(|c| c.chiffre == chiffre) {
            let libelle = format!(
                "{}, {} {}, {} — {}",
                format_swiss_date(c.entry_date),
                labels.column_entry,
                c.entry_number,
                c.vat_code,
                c.reason
            );
            ligne(
                b,
                None,
                &libelle,
                FIN_LIBELLE_MONTANT_MM,
                &[(format_swiss_amount(c.amount), AMOUNT_RIGHT_MM)],
                false,
            );
        }
    }
}

/// Un taux dont l'espace avant le signe est **insécable** (« 8,1 % », U+00A0) : la coupe des
/// lignes (`couper_en_lignes`) garde le taux et « % » d'un bloc, et « % » ne commence jamais
/// une ligne (revue de code P1 de 83-3b, L4 ; décision de l'espace avant « % », #2053).
/// `couper_en_lignes` rend cette espace ordinaire à l'impression : U+00A0 comme U+202F n'ont
/// pas d'octet imprimable en WinAnsi, `lopdf` les retirerait.
fn taux_colle(taux: &str) -> String {
    taux.replace(' ', INSECABLE.encode_utf8(&mut [0u8; 4]))
}

/// L'espace insécable (U+00A0) de [`taux_colle`] et de [`couper_en_lignes`] : un **marqueur
/// interne**, jamais imprimé. Elle lie un taux à son « % » pendant la coupe des lignes, puis
/// `couper_en_lignes` la rend en espace ordinaire (octet 0x20) avant tout rendu — U+00A0 n'a
/// pas d'octet imprimable pour `lopdf`. C'est le seul échappement `\u{…}` admis dans le code de
/// production du PDF : la garde #1424 l'exempte par son nom (`EXEMPTIONS_CP1252` de
/// `pdf::tests`), et le test `l_espace_entre_le_taux_et_son_signe_est_l_octet_0x20_du_flux`
/// prouve qu'il n'atteint pas le flux.
const INSECABLE: char = '\u{a0}';

/// Story 83-3b (AC-10, C-4-9, C-4-11, C-4-13) — la part non déductible
/// (information), après les corrections : la phrase d'information, puis, par
/// entrée, une ligne d'en-tête « code — taux — part déductible du code : n % »
/// et cinq lignes libellé-montant (base, TVA attendue, part déductible attendue,
/// part non déductible attendue, impôt préalable déduit). Taux inconnu : la
/// mention au lieu du taux, et au lieu des trois montants attendus (« libellé :
/// mention ») ; base et déduit restent imprimés. Rien sans entrée.
fn dessiner_part_non_deductible(
    b: &mut PdfBuilder,
    form: &FormulaireTva,
    labels: &VatFormPdfLabels,
) {
    if form.non_deductible.is_empty() {
        return;
    }
    titre_de_section(b, &labels.non_deductible_title);
    ligne(
        b,
        None,
        &labels.non_deductible_note,
        AMOUNT_RIGHT_MM,
        &[],
        false,
    );
    for e in &form.non_deductible {
        let taux = e.rate.map_or_else(
            || labels.unknown_rate.clone(),
            |r| taux_colle(&format_vat_rate(&r, labels.rate_language)),
        );
        let entete = format!(
            "{} — {} — {}: {}",
            e.vat_code,
            taux,
            labels.non_deductible_pct,
            taux_colle(&format_vat_rate(&e.deductible_pct, labels.rate_language))
        );
        ligne(b, None, &entete, AMOUNT_RIGHT_MM, &[], true);
        let montant = |b: &mut PdfBuilder, libelle: &str, v: Decimal| {
            ligne(
                b,
                None,
                libelle,
                FIN_LIBELLE_MONTANT_MM,
                &[(format_swiss_amount(v), AMOUNT_RIGHT_MM)],
                false,
            );
        };
        montant(b, &labels.non_deductible_base, e.base);
        for (libelle, valeur) in [
            (&labels.expected_tax, e.expected_tax),
            (&labels.expected_deductible, e.expected_deductible),
            (&labels.expected_non_deductible, e.expected_non_deductible),
        ] {
            match valeur {
                Some(v) => montant(b, libelle, v),
                None => ligne(
                    b,
                    None,
                    &format!("{libelle}: {}", labels.unknown_rate),
                    AMOUNT_RIGHT_MM,
                    &[],
                    false,
                ),
            }
        }
        montant(b, &labels.deducted_tax, e.deducted_tax);
    }
}

/// Le PDF du formulaire de décompte d'une période (AC-4). Un formulaire tout à
/// zéro s'imprime avec ses zéros (il se dépose) ; jamais refusé pour un
/// avertissement (C-2-6) ; les lignes du grand livre n'y sont pas (le CSV les
/// porte, Q-2-2).
pub fn render_vat_form_pdf(
    form: &FormulaireTva,
    ctx: &PdfContext,
    entete: &VatFormPdfEntete,
    labels: &VatFormPdfLabels,
) -> Result<Vec<u8>, ReportError> {
    let mut b = PdfBuilder::new(&labels.title)?;
    dessiner_en_tete(&mut b, form, ctx, entete, labels);
    dessiner_provisoire(&mut b, form, labels);
    dessiner_avertissements(&mut b, form, labels);
    dessiner_lignes_non_comptees(&mut b, form, labels);
    dessiner_section_chiffre_d_affaires(&mut b, form, labels);
    dessiner_section_impot(&mut b, form, labels);
    dessiner_section_autres_flux(&mut b, form, labels);
    dessiner_corrections(&mut b, form, labels);
    dessiner_part_non_deductible(&mut b, form, labels);
    b.finalize()
}

#[cfg(test)]
mod tests;
