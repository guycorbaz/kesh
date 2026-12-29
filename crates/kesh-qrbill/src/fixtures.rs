//! Story 85-6 (AC-1) — **le constructeur de test unique** de [`InvoicePdfData`], pour les
//! tests de la crate, ses tests d'intégration, son exemple de capture et les tests de
//! `kesh-api` (dev-dépendance avec `test-support`). Réservé aux tests : absent de toute
//! construction de production.
//!
//! Une pièce de test se construit par [`piece_de_test`] et s'ajuste par la mise à jour de
//! structure (`InvoicePdfData { invoice_number: …, ..piece_de_test(lignes) }`) : un champ
//! neuf d'une story voisine (88-3b : `affichage_des_prix`) s'ajoute **ici seulement**.

use chrono::NaiveDate;
use kesh_core::accounting::VatRounding;
use kesh_core::accounting::pied::{ArrondiPied, LignePied, TauxPied, pied};
use printpdf::Mm;
use printpdf::lopdf::content::{Content, Operation};
use printpdf::lopdf::{Document, Object, ObjectId};
use rust_decimal::Decimal;

use crate::empreinte::{nombre, texte_du_tj};
use crate::largeurs::largeur_mm;
use crate::types::{Currency, InvoiceLinePdf, InvoicePdfData, LinePdfKind, Pied};

/// Le pied **par ligne** (règle des pièces d'avant l'Epic 85) des lignes chiffrées, arrondi
/// aux 5 centimes figé à `arrondi` — les sommes que `kesh-api` faisait avant la Story 85-3.
/// Une ligne de test porte un code `code_id` si on le lui donne par [`pied_code`].
pub fn pied_par_ligne(lignes: &[InvoiceLinePdf], arrondi: Decimal) -> Pied {
    pied_des(lignes, arrondi, None)
}

/// [`pied_par_ligne`], **chaque** ligne chiffrée portant le code `code_id` : une pièce codée.
pub fn pied_code(lignes: &[InvoiceLinePdf], arrondi: Decimal, code_id: i64) -> Pied {
    pied_des(lignes, arrondi, Some(code_id))
}

/// Reprise de `main` (v0.27.0) dans l'Epic 85 — le pied d'une pièce de test écrite, comme
/// avant la Story 85-6, par son sous-total, sa TVA par taux `(taux, tva)`, son arrondi et son
/// total. Story 85-11 (T5) : le pied complet imprime la base de chaque taux ; elle se déduit
/// ici de la TVA, `tva ÷ taux` au centime (les références d'avant ne la lisaient pas, les
/// références `une-page-apres-85-11/` la figent).
pub fn pied_du_recapitulatif(
    net: Decimal,
    tva: impl IntoIterator<Item = (Decimal, Decimal)>,
    arrondi: Decimal,
    total: Decimal,
) -> Pied {
    let par_taux: Vec<TauxPied> = tva
        .into_iter()
        .map(|(taux, tva)| {
            let net = if taux.is_zero() {
                Decimal::ZERO
            } else {
                (tva * Decimal::ONE_HUNDRED / taux).round_dp(2)
            };
            TauxPied {
                taux,
                net,
                tva,
                brut: net + tva,
                par_code: Vec::new(),
            }
        })
        .collect();
    let somme: Decimal = par_taux.iter().map(|t| t.tva).sum();
    Pied {
        net,
        par_taux,
        brut: net + somme,
        arrondi,
        total,
    }
}

fn pied_des(lignes: &[InvoiceLinePdf], arrondi: Decimal, code_id: Option<i64>) -> Pied {
    let lignes: Vec<LignePied> = lignes
        .iter()
        .filter(|l| l.kind == LinePdfKind::Priced)
        .map(|l| LignePied {
            code_id,
            ..LignePied::net(l.line_total, l.vat_rate)
        })
        .collect();
    pied(&lignes, VatRounding::PerLine, ArrondiPied::Fige(arrondi))
        .expect("pied d'une pièce de test hors taxe")
}

/// Les libellés, dans la langue d'un rendu, des lignes dont l'oracle d'AC-3 (Story 85-6)
/// compare le montant (colonne des totaux, x = 180 mm).
pub struct LibellesDesMontants<'a> {
    /// Le mot du libellé d'une ligne de TVA (`VAT`, `TVA`…), suivi d'un taux.
    pub tva: &'a str,
    /// Les libellés du total : « TTC » d'avant et d'après, et le « Total » sans taxe d'un pied
    /// sans taux positif (revue P2 de la 85-6).
    pub total: &'a [&'a str],
    /// Les libellés exacts dont le montant se compare tel quel (arrondi, rappel…).
    pub exacts: &'a [&'a str],
    /// Les libellés de la première ligne du pied : le sous-total d'avant, le net d'après.
    pub sous_total: &'a [&'a str],
}

/// Les libellés anglais (`QrBillI18n::default()`) de l'oracle d'AC-3.
pub const LIBELLES_ANGLAIS: LibellesDesMontants<'static> = LibellesDesMontants {
    tva: "VAT",
    total: &["Total (incl. VAT)", "Total"],
    exacts: &["Rounding", "Already paid", "Amount due", "Reminder fees"],
    sous_total: &["Subtotal", "Net"],
};

/// Les libellés français de l'oracle d'AC-3.
pub const LIBELLES_FRANCAIS: LibellesDesMontants<'static> = LibellesDesMontants {
    tva: "TVA",
    total: &["Total TTC", "Total"],
    exacts: &["Arrondi", "Déjà réglé", "Reste à payer", "Frais de rappel"],
    sous_total: &["Sous-total", "Net"],
};

/// `true` pour un taux écrit (`8.10%`, `0.00%`, `8,1 %`, `0%`…) : un nombre suivi de « % ».
pub fn est_un_taux(t: &str) -> bool {
    let Some(nombre) = t.strip_suffix('%') else {
        return false;
    };
    let nombre = nombre.trim_end();
    !nombre.is_empty()
        && nombre
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
}

/// Les textes d'un rendu, chaque taux remplacé par un même jeton (Story 85-6, AC-16).
pub fn taux_normalises(textes: Vec<(f32, f32, String)>) -> Vec<(f32, f32, String)> {
    textes
        .into_iter()
        .map(|(x, y, t)| {
            if est_un_taux(&t) {
                (x, y, "<taux>".into())
            } else {
                (x, y, t)
            }
        })
        .collect()
}

/// **L'oracle d'AC-3 (Story 85-6)** — les montants d'un rendu qui ne doivent pas changer,
/// par groupe : la TVA par taux (montants seuls, triés : l'ordre et l'écriture des taux
/// changent), chaque libellé exact, le sous-total (net), et toute la section de paiement
/// (y < 105 mm : le montant de la QR ; `qr` faux pour un avoir, qui n'en a pas). Deux rendus
/// d'une même pièce, avant et après, doivent rendre la même liste.
pub fn montants_comparables(
    textes: &[(f32, f32, String)],
    l: &LibellesDesMontants<'_>,
    qr: bool,
) -> Vec<(String, Vec<String>)> {
    let montants = |libelle: &dyn Fn(&str) -> bool| -> Vec<String> {
        textes
            .iter()
            .filter(|(x, _, t)| *x < 179.0 && libelle(t))
            .map(|(_, y, _)| {
                textes
                    .iter()
                    .find(|(x, ty, _)| (x - 180.0).abs() < 0.01 && (ty - y).abs() < 0.01)
                    .map(|(_, _, t)| t.clone())
                    .unwrap_or_else(|| panic!("aucun montant à y = {y}"))
            })
            .collect()
    };
    let prefixe = format!("{} ", l.tva);
    let mut tva = montants(&|t: &str| t.starts_with(&prefixe) && t.contains('%'));
    tva.sort();
    let mut groupes = vec![
        ("TVA par taux".to_string(), tva),
        (
            "total".to_string(),
            montants(&|t: &str| l.total.contains(&t)),
        ),
    ];
    for libelle in l.exacts {
        groupes.push((libelle.to_string(), montants(&|t: &str| t == *libelle)));
    }
    groupes.push((
        "sous-total".to_string(),
        montants(&|t: &str| l.sous_total.contains(&t)),
    ));
    if qr {
        groupes.push((
            "section de paiement".to_string(),
            textes
                .iter()
                .filter(|(_, y, _)| *y < 105.0)
                .map(|(x, y, t)| format!("{x} {y} {t}"))
                .collect(),
        ));
    }
    groupes
}

/// Une pièce de test : ces lignes, leur pied par ligne sans arrondi, aucune mention, aucun
/// numéro TVA, aucun pays, en-tête et destinataire vides, CHF, ni rappel ni référence.
pub fn piece_de_test(lignes: Vec<InvoiceLinePdf>) -> InvoicePdfData {
    let pied = pied_par_ligne(&lignes, Decimal::ZERO);
    InvoicePdfData {
        invoice_number: String::new(),
        invoice_date: NaiveDate::from_ymd_opt(2026, 4, 14).expect("date"),
        due_date: None,
        payment_terms: None,
        creditor_name: String::new(),
        creditor_address_lines: Vec::new(),
        creditor_ide: None,
        creditor_phone: None,
        creditor_email: None,
        creditor_website: None,
        debtor_name: String::new(),
        debtor_address_lines: Vec::new(),
        debtor_client_number: None,
        lines: lignes,
        pied,
        mentions: Vec::new(),
        creditor_vat_number: None,
        debtor_vat_number: None,
        supply_country: None,
        currency: Currency::Chf,
        origin_reference: None,
        reminder: None,
    }
}

// ----- Story 85-11 (AC-13, C-11-8) — le classement des écarts aux références d'avant -----

/// Un texte d'un rendu : abscisse, ordonnée (mm), texte.
pub type TexteRendu = (f32, f32, String);

/// Les textes d'un PDF de plusieurs pages **empilés** sur une seule liste (Story 85-11) : la
/// dernière page à sa place, chaque page d'avant décalée de 1000 mm par rang qui la sépare de
/// la dernière. Les oracles qui lisent une seule liste (`montants_comparables` : montants à la
/// même ordonnée, section de paiement sous 105 mm) restent justes sur une pièce paginée : deux
/// pages ne se confondent plus, et seule la dernière a des textes sous 105 mm.
pub fn textes_empiles(pages: &[Vec<TexteRendu>]) -> Vec<TexteRendu> {
    let n = pages.len();
    pages
        .iter()
        .enumerate()
        .flat_map(|(i, page)| {
            let decalage = 1000.0 * (n - 1 - i) as f32;
            page.iter()
                .map(move |(x, y, t)| (*x, *y + decalage, t.clone()))
        })
        .collect()
}

/// Le résultat du classement des écarts d'un rendu à une référence d'avant (C-11-8) : les
/// écarts **admis**, chacun avec sa catégorie (1 à 9), et les écarts **non classés**, qui font
/// rougir.
#[derive(Debug, Default)]
pub struct Classement {
    /// Les écarts admis, « catégorie : avant → après ».
    pub admis: Vec<String>,
    /// Les écarts qu'aucune catégorie n'explique.
    pub non_classes: Vec<String>,
}

/// La clé de comparaison d'un texte : position au centième de mm, texte.
fn cle(x: f32, y: f32, t: &str) -> (i64, i64, String) {
    (
        (x * 100.0).round() as i64,
        (y * 100.0).round() as i64,
        t.to_string(),
    )
}

fn proche(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.011
}

/// Un multiset de textes, par clé.
fn multiset<'a>(
    textes: impl Iterator<Item = &'a TexteRendu>,
) -> std::collections::BTreeMap<(i64, i64, String), usize> {
    let mut m = std::collections::BTreeMap::new();
    for (x, y, t) in textes {
        *m.entry(cle(*x, *y, t)).or_insert(0) += 1;
    }
    m
}

/// Un taux écrit d'avant (`8.10%`, `8.1 %`, `0.00%`) réécrit par `format_vat_rate` en anglais,
/// la langue des scénarios (catégorie 2).
fn taux_reecrit(t: &str) -> Option<String> {
    if !est_un_taux(t) {
        return None;
    }
    let nombre: Decimal = t.trim_end_matches('%').trim().parse().ok()?;
    Some(kesh_core::accounting::vat_lines::format_vat_rate(
        &nombre,
        kesh_core::accounting::vat_lines::LangueTaux::En,
    ))
}

/// Le bloc de fin lu dans un rendu (une page) : le total, les lignes du pied au-dessus, les
/// conditions, les lignes du rappel au-dessous ; chaque ligne avec son montant (x = 180 mm)
/// s'il en a un.
#[derive(Debug, Default)]
struct BlocLu {
    total: Option<(TexteRendu, String)>,
    pied: Vec<(TexteRendu, String)>,
    conditions: Vec<TexteRendu>,
    mentions: Vec<TexteRendu>,
    rappel: Vec<(TexteRendu, Option<String>)>,
}

impl BlocLu {
    /// Tous les textes du bloc (libellés et montants), pour les retirer du reste de la page.
    fn textes(&self) -> Vec<TexteRendu> {
        let mut out = Vec::new();
        let montant = |y: f32, m: &str| (180.0_f32, y, m.to_string());
        if let Some((t, m)) = &self.total {
            out.push(t.clone());
            out.push(montant(t.1, m));
        }
        for (t, m) in &self.pied {
            out.push(t.clone());
            out.push(montant(t.1, m));
        }
        out.extend(self.conditions.iter().cloned());
        out.extend(self.mentions.iter().cloned());
        for (t, m) in &self.rappel {
            out.push(t.clone());
            if let Some(m) = m {
                out.push(montant(t.1, m));
            }
        }
        out
    }

    /// L'ordonnée où le bloc commence (le curseur sous la dernière rangée) : le total, plus
    /// 7 mm, plus le pied (`4,5 × n + 1`).
    fn depart(&self) -> f32 {
        let (t, _) = self.total.as_ref().expect("total");
        t.1 + 7.0
            + if self.pied.is_empty() {
                0.0
            } else {
                4.5 * self.pied.len() as f32 + 1.0
            }
    }
}

/// La mention des frais de rappel que portent les références gelées : celle du repli anglais
/// avant #1822.
const NOTE_DES_FRAIS_GELEE: &str = "Reminder fees are not included in the payment slip.";

/// Les libellés du repli, avec la mention des frais des références gelées : un rappel s'y
/// compare ainsi sans nouvelle capture (#1822).
pub fn libelles_des_references() -> crate::types::QrBillI18n {
    let mut i18n = crate::types::QrBillI18n::default();
    i18n.entries.insert(
        "invoice-pdf-reminder-fees-note",
        NOTE_DES_FRAIS_GELEE.into(),
    );
    i18n
}

/// Lit le bloc de fin d'une page (libellés anglais de `QrBillI18n::default()`).
fn lire_le_bloc(page: &[TexteRendu], plancher: f32) -> BlocLu {
    let i18n = crate::types::QrBillI18n::default();
    let totaux = [
        i18n.get("invoice-pdf-total-ttc"),
        i18n.get("invoice-pdf-total"),
    ];
    let montant_a = |y: f32| {
        page.iter()
            .find(|(x, ty, _)| proche(*x, 180.0) && proche(*ty, y))
            .map(|(_, _, t)| t.clone())
    };
    let mut bloc = BlocLu::default();
    let Some(total) = page
        .iter()
        .find(|(x, _, t)| *x > 100.0 && *x < 179.0 && totaux.contains(&t.as_str()))
        .cloned()
    else {
        return bloc;
    };
    let (x_total, y_total) = (total.0, total.1);
    // Le pied : des libellés à l'abscisse du total, de 4,5 en 4,5 mm au-dessus (le premier à
    // 5,5 mm : l'espace d'un millimètre avant le total).
    let mut y = y_total + 5.5;
    while let Some(l) = page
        .iter()
        .find(|(x, ty, t)| {
            proche(*x, x_total) && proche(*ty, y) && t.starts_with(|c: char| c.is_alphabetic())
        })
        .cloned()
    {
        let m = montant_a(y).unwrap_or_default();
        bloc.pied.push((l, m));
        y += 4.5;
    }
    bloc.pied.reverse();
    bloc.total = Some((total.clone(), montant_a(y_total).unwrap_or_default()));
    // Les conditions : la ligne qui commence par le libellé, puis les lignes à 4,5 mm sous
    // elle si elle est sur la ligne du total (forme de la 85-6), dans l'ordre.
    let libelle_conditions = format!("{}:", i18n.get("invoice-pdf-payment-terms"));
    let textes_du_rappel = [
        i18n.get("invoice-pdf-settled"),
        i18n.get("invoice-pdf-amount-due"),
        i18n.get("invoice-pdf-reminder-fees"),
    ];
    // La mention du repli, ou celle des références gelées, coupée ou non.
    let est_note_des_frais = |t: &str| {
        let t = t.trim_end_matches('…');
        i18n.get("invoice-pdf-reminder-fees-note").starts_with(t)
            || NOTE_DES_FRAIS_GELEE.starts_with(t)
    };
    let mentions: Vec<&str> = crate::types::MentionTva::ALL
        .iter()
        .map(|m| i18n.get(m.cle()))
        .collect();
    if let Some(c) = page
        .iter()
        // Où qu'elles soient : avant la Story 85-11, les conditions tassées pouvaient monter
        // au-dessus du total (`ty.max(plancher + 5)`, P05 et S2 en 0.19.0).
        .find(|(x, ty, t)| proche(*x, 20.0) && *ty > plancher && t.starts_with(&libelle_conditions))
        .cloned()
    {
        let sur_le_total = proche(c.1, y_total);
        let mut y = c.1;
        bloc.conditions.push(c);
        if sur_le_total {
            loop {
                y -= 4.5;
                match page
                    .iter()
                    .find(|(x, ty, t)| {
                        proche(*x, 20.0)
                            && proche(*ty, y)
                            && !est_note_des_frais(t)
                            && !mentions.contains(&t.as_str())
                    })
                    .cloned()
                {
                    Some(t) => bloc.conditions.push(t),
                    None => break,
                }
            }
        }
    }
    // Les mentions et le rappel, sous le total.
    let mut dessous: Vec<&TexteRendu> = page
        .iter()
        .filter(|(_, ty, _)| *ty < y_total - 0.01 && *ty > plancher)
        .collect();
    dessous.sort_by(|a, b| b.1.total_cmp(&a.1));
    for t in dessous {
        if mentions.contains(&t.2.as_str()) && proche(t.0, 20.0) {
            bloc.mentions.push(t.clone());
        } else if (proche(t.0, 130.0) && textes_du_rappel.contains(&t.2.as_str()))
            || (proche(t.0, 20.0) && est_note_des_frais(&t.2))
        {
            let m = if proche(t.0, 130.0) {
                montant_a(t.1)
            } else {
                None
            };
            bloc.rappel.push((t.clone(), m));
        }
    }
    bloc
}

/// **Le classement des écarts (Story 85-11, AC-13, C-11-8)** — un calcul, non un jugement :
/// chaque texte du rendu `apres` (ses pages) s'apparie, un à un, à un texte de la référence
/// `avant` (une page, capturée avant la story), et n'est admis que :
///
/// - **la section de paiement** (`qr`) : identique, textes et ordonnées, sur la dernière page
///   (Δ = 0, AC-12) ;
/// - **l'en-tête et les rangées** : identiques, sauf (2) un taux de la colonne *TVA* réécrit
///   par `format_vat_rate` et (9) une désignation tronquée d'avant devenue deux rangées (106-2),
///   ce qui suit descendant de 5 mm par rangée ajoutée ;
/// - **le bloc de fin** : (1) le pied (*Sous-total* → *Net*, *VAT ‹taux›* → *VAT ‹taux› on CHF
///   ‹base›* au même montant, *Gross* ajouté, abscisse 130 → 110), (3) le libellé du total
///   (*Total* sans taux positif), (5) les conditions sur la ligne du total, coupées (leur
///   concaténation, jointe par une espace, égale l'ancien texte), (4) les mentions, le rappel
///   à ses montants d'avant, chacun à l'ordonnée que la pile de `dessiner_bloc_de_fin` lui
///   donne — le Δy de chaque texte est **calculé** depuis les hauteurs connues (pied 4,5 mm,
///   mentions 3,5 mm, lignes de conditions au-delà de la première 4,5 mm), jamais libre ; le
///   départ du bloc est celui d'avant (décalé de 5 mm par rangée de la catégorie 9) sur la
///   même page, ou 249 mm sur une page de plus (8) ;
/// - (8) les textes de pagination : « Page n / N », l'en-tête court d'une page de suite.
///
/// Tout autre texte, ou un texte décalé d'un Δy hors de ce calcul, est rendu dans
/// `non_classes`.
pub fn classer_les_ecarts(avant: &[TexteRendu], apres: &[Vec<TexteRendu>], qr: bool) -> Classement {
    let mut c = Classement::default();
    let i18n = crate::types::QrBillI18n::default();
    let plancher = if qr { 105.0 } else { 0.0 };
    let derniere = apres.len() - 1;
    // La section de paiement : identique, sur la dernière page.
    if qr {
        let a = multiset(avant.iter().filter(|t| t.1 < 105.0));
        let b = multiset(apres[derniere].iter().filter(|t| t.1 < 105.0));
        if a != b {
            c.non_classes
                .push("la section de paiement diffère de la référence".into());
        }
        if derniere > 0 {
            c.admis.push(format!(
                "8 : section de paiement sur la page {}",
                derniere + 1
            ));
        }
    }
    // Le bloc de fin d'avant, et celui d'après (sur la page qui porte le total).
    let bloc_avant = lire_le_bloc(avant, plancher);
    if bloc_avant.total.is_none() {
        c.non_classes.push("référence sans total".into());
        return c;
    }
    let page_du_bloc =
        (0..apres.len()).find(|p| lire_le_bloc(&apres[*p], plancher).total.is_some());
    let Some(p) = page_du_bloc else {
        c.non_classes.push("rendu sans total".into());
        return c;
    };
    let plancher_p = if p == derniere { plancher } else { 0.0 };
    let bloc = lire_le_bloc(&apres[p], plancher_p);

    // L'en-tête et les rangées (page 1, hors bloc, hors section, hors pagination).
    let hors = |page: &[TexteRendu], retirer: &[TexteRendu], plancher: f32| -> Vec<TexteRendu> {
        let mut reste = multiset(retirer.iter());
        page.iter()
            .filter(|t| t.1 >= plancher)
            .filter(|t| {
                let k = cle(t.0, t.1, &t.2);
                match reste.get_mut(&k) {
                    Some(n) if *n > 0 => {
                        *n -= 1;
                        false
                    }
                    _ => true,
                }
            })
            .cloned()
            .collect()
    };
    let est_pagination = |t: &TexteRendu| {
        t.2.starts_with(&format!("{} ", i18n.get("invoice-pdf-page"))) && proche(t.1, 287.0)
    };
    let rangees_avant = hors(avant, &bloc_avant.textes(), plancher);
    let premiere_page_plancher = if derniere == 0 { plancher } else { 0.0 };
    let bloc_page_1 = if p == 0 { bloc.textes() } else { Vec::new() };
    let mut rangees_apres: Vec<TexteRendu> = hors(&apres[0], &bloc_page_1, premiere_page_plancher)
        .into_iter()
        .filter(|t| {
            if est_pagination(t) {
                c.admis.push(format!("8 : {}", t.2));
                false
            } else {
                true
            }
        })
        .collect();
    let mut attendus: Vec<TexteRendu> = Vec::new();
    let mut decalage = 0.0_f32;
    let mut a_trier = rangees_avant.clone();
    a_trier.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.total_cmp(&b.0)));
    let mut y_courant = f32::MAX;
    let mut decalage_ici = 0.0_f32;
    for (x, y, t) in &a_trier {
        if !proche(*y, y_courant) {
            y_courant = *y;
            decalage_ici = decalage;
        }
        // (9) une désignation tronquée d'avant, devenue deux rangées.
        if proche(*x, 20.0) && t.ends_with('…') {
            let debut = t.trim_end_matches('…');
            let y1 = y + decalage_ici;
            let r0 = rangees_apres
                .iter()
                .position(|(xx, yy, _)| proche(*xx, 20.0) && proche(*yy, y1));
            let r1 = rangees_apres
                .iter()
                .position(|(xx, yy, _)| proche(*xx, 20.0) && proche(*yy, y1 - 5.0));
            if let (Some(i0), Some(i1)) = (r0, r1) {
                let entiere = format!("{} {}", rangees_apres[i0].2, rangees_apres[i1].2);
                if entiere.starts_with(debut) {
                    c.admis
                        .push(format!("9 : « {t} » → « {entiere} » (deux rangées)"));
                    let (a, b) = (i0.max(i1), i0.min(i1));
                    rangees_apres.remove(a);
                    rangees_apres.remove(b);
                    decalage -= 5.0;
                    continue;
                }
            }
        }
        let texte = match taux_reecrit(t) {
            Some(r) if proche(*x, 160.0) => {
                if r != *t {
                    c.admis.push(format!("2 : « {t} » → « {r} »"));
                }
                r
            }
            _ => t.clone(),
        };
        if decalage_ici != 0.0 {
            c.admis.push(format!(
                "7/9 : « {t} » descend de {} mm (rangée de désignation)",
                -decalage_ici
            ));
        }
        attendus.push((*x, y + decalage_ici, texte));
    }
    let mut reste = multiset(rangees_apres.iter());
    for (x, y, t) in &attendus {
        let k = cle(*x, *y, t);
        match reste.get_mut(&k) {
            Some(n) if *n > 0 => *n -= 1,
            _ => c.non_classes.push(format!(
                "en-tête ou rangée « {t} » ({x}, {y}) absente du rendu"
            )),
        }
    }
    for (k, n) in reste {
        for _ in 0..n {
            c.non_classes.push(format!(
                "texte non classé « {} » ({}, {})",
                k.2,
                k.0 as f32 / 100.0,
                k.1 as f32 / 100.0
            ));
        }
    }

    // Les pages de plus (8) : rien que la pagination, l'en-tête court (au-dessus de 270 mm),
    // le bloc de fin et la section.
    for (i, page) in apres.iter().enumerate().skip(1) {
        let retirer = if i == p { bloc.textes() } else { Vec::new() };
        let plancher_i = if i == derniere { plancher } else { 0.0 };
        for t in hors(page, &retirer, plancher_i) {
            if est_pagination(&t) || t.1 > 270.0 {
                c.admis.push(format!("8 : page {} : « {} »", i + 1, t.2));
            } else {
                c.non_classes.push(format!(
                    "page {} : texte non classé « {} » ({}, {})",
                    i + 1,
                    t.2,
                    t.0,
                    t.1
                ));
            }
        }
    }

    // Le bloc de fin : départ, pied, total, conditions, mentions, rappel.
    let depart_attendu = if p == 0 {
        bloc_avant.depart() + decalage
    } else {
        c.admis.push(format!(
            "8 : bloc de fin déplacé entier sur la page {}",
            p + 1
        ));
        249.0
    };
    if !proche(bloc.depart(), depart_attendu) {
        c.non_classes.push(format!(
            "bloc de fin parti de {} mm, attendu {depart_attendu}",
            bloc.depart()
        ));
    }
    let net = i18n.get("invoice-pdf-net");
    let brut = i18n.get("invoice-pdf-gross");
    // Le libellé du récapitulatif d'avant la Story 85-11, lu dans les références d'avant (la clé
    // `invoice-pdf-subtotal`, sans emploi depuis le pied complet, est retirée des catalogues).
    let sous_total = "Subtotal";
    let tva = i18n.get("invoice-pdf-vat");
    let sur = i18n.get("invoice-pdf-vat-on");
    let x_pied = if bloc.pied.is_empty() { 130.0 } else { 110.0 };
    // Le pied attendu, ligne par ligne : libellé (exact, ou préfixe d'une ligne de TVA) et
    // montant (`None` : le brut ajouté, montant neuf).
    let mut pied_attendu: Vec<(String, bool, Option<String>)> = Vec::new();
    for ((_, _, l), m) in &bloc_avant.pied {
        if l == sous_total || l == net {
            pied_attendu.push((net.to_string(), false, Some(m.clone())));
            if l == sous_total {
                c.admis.push(format!("1 : « {l} » → « {net} »"));
            }
        } else if let Some(reste) = l.strip_prefix(&format!("{tva} ")) {
            let taux = reste.split(&format!(" {sur} ")).next().unwrap_or(reste);
            let Some(r) = taux_reecrit(taux) else {
                c.non_classes
                    .push(format!("ligne de TVA illisible « {l} »"));
                continue;
            };
            if l.contains(&format!(" {sur} ")) {
                pied_attendu.push((l.clone(), false, Some(m.clone())));
            } else {
                let prefixe = format!("{tva} {r} {sur} CHF ");
                c.admis
                    .push(format!("1, 2 : « {l} » → « {prefixe}‹base› »"));
                pied_attendu.push((prefixe, true, Some(m.clone())));
            }
        } else if l == brut {
            pied_attendu.push((l.clone(), false, Some(m.clone())));
        } else {
            // L'arrondi : le brut s'insère avant lui s'il manquait.
            if !pied_attendu.iter().any(|(e, _, _)| e == brut) {
                pied_attendu.push((brut.to_string(), false, None));
                c.admis.push(format!("1 : « {brut} » ajouté"));
            }
            pied_attendu.push((l.clone(), false, Some(m.clone())));
        }
    }
    if !pied_attendu.is_empty() && !pied_attendu.iter().any(|(e, _, _)| e == brut) {
        pied_attendu.push((brut.to_string(), false, None));
        c.admis.push(format!("1 : « {brut} » ajouté"));
    }
    // Les lignes de TVA d'avant peuvent avoir un autre ordre (S4 en 0.19.0 : l'ordre des
    // lignes, non celui du pied) : elles s'apparient en ensemble, par montant.
    if bloc.pied.len() != pied_attendu.len() {
        c.non_classes.push(format!(
            "pied de {} lignes, {} attendues ({pied_attendu:?})",
            bloc.pied.len(),
            pied_attendu.len()
        ));
    } else {
        let mut libres: Vec<usize> = (0..pied_attendu.len()).collect();
        for (i, ((x, y, l), m)) in bloc.pied.iter().enumerate() {
            let y_attendu = depart_attendu - 7.0 - 4.5 * i as f32;
            if !proche(*x, x_pied) || !proche(*y, y_attendu) {
                c.non_classes.push(format!(
                    "ligne du pied « {l} » à ({x}, {y}), attendue ({x_pied}, {y_attendu})"
                ));
            }
            let trouve = libres.iter().position(|j| {
                let (e, prefixe, montant) = &pied_attendu[*j];
                let libelle = if *prefixe { l.starts_with(e) } else { l == e };
                libelle && montant.as_ref().is_none_or(|a| a == m)
            });
            match trouve {
                Some(k) => {
                    libres.remove(k);
                }
                None => c
                    .non_classes
                    .push(format!("ligne du pied « {l} » {m} non appariée")),
            }
        }
        if !bloc_avant.pied.is_empty() && !proche(bloc_avant.pied[0].0.0, x_pied) {
            c.admis.push("1 : libellés du pied à 110 mm".into());
        }
    }
    // Le total.
    let ((xt, yt, lt), mt) = bloc.total.clone().expect("total");
    let ((xa, _, la), ma) = bloc_avant.total.clone().expect("total");
    let avec_taux = bloc
        .pied
        .iter()
        .any(|((_, _, l), _)| l.starts_with(&format!("{tva} ")));
    let libelle_attendu = if avec_taux {
        i18n.get("invoice-pdf-total-ttc")
    } else {
        i18n.get("invoice-pdf-total")
    };
    let y_total = depart_attendu
        - 7.0
        - if bloc.pied.is_empty() {
            0.0
        } else {
            4.5 * bloc.pied.len() as f32 + 1.0
        };
    if lt != libelle_attendu || mt != ma || !proche(xt, x_pied) || !proche(yt, y_total) {
        c.non_classes.push(format!(
            "total « {lt} » {mt} à ({xt}, {yt}), attendu « {libelle_attendu} » {ma} à ({x_pied}, {y_total})"
        ));
    }
    if lt != la {
        c.admis.push(format!("3 : « {la} » → « {lt} »"));
    }
    if !proche(xt, xa) {
        c.admis.push(format!("1 : total de {xa} à {xt} mm"));
    }
    // Les conditions : à gauche du total, sur sa ligne, puis de 4,5 en 4,5 mm (5).
    let joindre = |v: &[TexteRendu]| v.iter().map(|t| t.2.clone()).collect::<Vec<_>>().join(" ");
    if joindre(&bloc_avant.conditions) != joindre(&bloc.conditions) {
        c.non_classes.push(format!(
            "conditions « {} » au lieu de « {} »",
            joindre(&bloc.conditions),
            joindre(&bloc_avant.conditions)
        ));
    }
    for (k, (x, y, t)) in bloc.conditions.iter().enumerate() {
        if !proche(*x, 20.0) || !proche(*y, y_total - 4.5 * k as f32) {
            c.non_classes
                .push(format!("ligne de conditions « {t} » à ({x}, {y})"));
        }
    }
    if let Some(a) = bloc_avant.conditions.first()
        && !bloc.conditions.is_empty()
        && (!proche(a.1, ma_y(&bloc_avant)) || bloc.conditions.len() > 1)
    {
        c.admis
            .push("5 : conditions à gauche du total, sur sa ligne, coupées".into());
    }
    // Les mentions (4) et le rappel, sous les conditions.
    let mut y = y_total - 4.5 * bloc.conditions.len().saturating_sub(1) as f32;
    if bloc.mentions.len() != bloc_avant.mentions.len() {
        for m in &bloc.mentions {
            c.admis.push(format!("4 : mention « {} »", m.2));
        }
    }
    for (x, ym, t) in &bloc.mentions {
        y -= 3.5;
        if !proche(*x, 20.0) || !proche(*ym, y) {
            c.non_classes.push(format!("mention « {t} » à ({x}, {ym})"));
        }
    }
    if bloc.rappel.len() != bloc_avant.rappel.len() {
        c.non_classes.push(format!(
            "rappel de {} lignes, {} avant",
            bloc.rappel.len(),
            bloc_avant.rappel.len()
        ));
    }
    for (((x, yr, t), m), ((xa, ya, ta), mavant)) in bloc.rappel.iter().zip(&bloc_avant.rappel) {
        y -= 4.5;
        if t != ta || m != mavant || !proche(*x, *xa) || !proche(*yr, y) {
            c.non_classes.push(format!(
                "ligne du rappel « {t} » {m:?} à ({x}, {yr}), attendue « {ta} » {mavant:?} à ({xa}, {y})"
            ));
        } else if !proche(*yr, *ya) {
            c.admis.push(format!(
                "7 : « {t} » de {ya} à {yr} mm (pile du bloc de fin)"
            ));
        }
    }
    c
}

/// L'ordonnée du total d'un bloc lu.
fn ma_y(b: &BlocLu) -> f32 {
    b.total.as_ref().map(|(t, _)| t.1).unwrap_or_default()
}

// ----- Story 120-6b (#1423, #1399) — défaire l'alignement à droite, et lui seul -----

/// Les en-têtes *Prix unitaire* et *Total* du repli anglais (`QrBillI18n::default()`), pour
/// [`montants_ramenes_a_gauche`].
pub const EN_TETES_ANGLAIS: [&str; 2] = ["Unit price", "Total"];

/// Les en-têtes *Prix unitaire* et *Total* du français, pour [`montants_ramenes_a_gauche`].
pub const EN_TETES_FRANCAIS: [&str; 2] = ["Prix unitaire", "Total"];

/// Les deux colonnes de montants, `(abscisse de gauche d'avant, bord droit d'après)` en mm :
/// le prix unitaire, puis le total. ⛔ Écrites **en dur**, non lues aux constantes de `pdf.rs` :
/// sinon les deux côtés de la preuve viendraient de la même source.
const COLONNES_DE_MONTANTS: [(f32, f32); 2] = [(130.0, 157.0), (180.0, 190.0)];

/// Tolérance sur une abscisse, en mm.
const TOLERANCE_X: f32 = 0.01;

/// `true` pour un montant tel que le PDF l'écrit : deux décimales, milliers à l'apostrophe,
/// sous l'une des formes `1'234.50`, `-1'234.50`, `CHF 1'234.50`, `-CHF 1'234.50` (déjà réglé),
/// `CHF +0.02` et `CHF -0.02` (arrondi) ; devise CHF ou EUR. Ni un taux, ni un libellé, ni
/// « Page 1 / 2 », ni un montant de la section de paiement à espace de milliers.
pub fn est_un_montant(t: &str) -> bool {
    let nombre = match ["-CHF ", "-EUR ", "CHF ", "EUR "]
        .iter()
        .find_map(|devise| t.strip_prefix(devise))
    {
        Some(reste) => reste.strip_prefix(['+', '-']).unwrap_or(reste),
        None => t.strip_prefix('-').unwrap_or(t),
    };
    let chiffres = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    let Some((entier, decimales)) = nombre.split_once('.') else {
        return false;
    };
    let mut groupes = entier.split('\'');
    let tete = groupes.next().unwrap_or_default();
    (1..=3).contains(&tete.len())
        && chiffres(tete)
        && groupes.all(|g| g.len() == 3 && chiffres(g))
        && decimales.len() == 2
        && chiffres(decimales)
}

/// Un texte dessiné par une page : le rang de son `Td` dans les opérations, son abscisse et
/// son bord droit en mm, son texte.
struct TextePose {
    td: usize,
    x: f32,
    fin: f32,
    texte: String,
}

/// Les textes d'une page, mesurés avec leur police (`Tf`) et leur position (`Td`).
fn textes_poses(operations: &[Operation], grasses: &[Vec<u8>]) -> Vec<TextePose> {
    let mm_par_point = 25.4 / 72.0;
    let (mut taille, mut gras, mut position) = (0.0, false, None);
    let mut poses = Vec::new();
    for (i, op) in operations.iter().enumerate() {
        match op.operator.as_str() {
            "Tf" => {
                let police = op.operands[0].as_name().expect("nom de police");
                gras = grasses.iter().any(|g| g.as_slice() == police);
                taille = nombre(&op.operands[1]);
            }
            "Td" => position = Some((i, nombre(&op.operands[0]) * mm_par_point)),
            "Tj" => {
                // Un texte sans `Td` (le filigrane, posé par `Tm`) n'est pas d'une colonne.
                if let Some((td, x)) = position {
                    let texte = texte_du_tj(op);
                    let fin = x + largeur_mm(&texte, taille, gras);
                    poses.push(TextePose { td, x, fin, texte });
                }
            }
            "ET" => position = None,
            _ => {}
        }
    }
    poses
}

/// Les noms de ressource des polices grasses d'une page. `printpdf` écrit `/Resources` et son
/// `/Font` en objets indirects : ils se suivent ici.
fn polices_grasses(doc: &Document, page: ObjectId) -> Vec<Vec<u8>> {
    let dictionnaire = |o: &Object| {
        doc.dereference(o)
            .and_then(|(_, o)| o.as_dict())
            .expect("dictionnaire")
            .clone()
    };
    let page = doc.get_dictionary(page).expect("page");
    let ressources = dictionnaire(page.get(b"Resources").expect("Resources"));
    let polices = dictionnaire(ressources.get(b"Font").expect("Font"));
    polices
        .iter()
        .filter(|(_, police)| {
            dictionnaire(police)
                .get(b"BaseFont")
                .and_then(|o| o.as_name_str())
                .expect("BaseFont")
                .ends_with("-Bold")
        })
        .map(|(nom, _)| nom.clone())
        .collect()
}

/// **L'outil de preuve de la Story 120-6b** — le PDF `pdf`, ses montants et ses deux en-têtes
/// de colonne `en_tetes` (*Prix unitaire*, *Total*, dans la langue du rendu) ramenés de leur
/// alignement à droite à l'abscisse d'avant, et **rien d'autre**. Le rendu ainsi ramené doit
/// égaler, au condensat près, la référence d'avant : même texte, mêmes ordonnées, mêmes
/// polices, corps, couleurs, filets et code QR, dans le même ordre.
///
/// Un texte n'est ramené que s'il remplit **les deux** conditions :
/// - il est un montant ([`est_un_montant`]), ou l'en-tête de la colonne ;
/// - il finit au bord droit de la colonne (157 ou 190 mm), à [`TOLERANCE_X`].
///
/// « Page n / N », qui finit aussi à 190 mm, ne bouge donc pas ; un libellé aligné à droite
/// par erreur non plus, et la comparaison rougit.
///
/// **Rien n'est resté à gauche** : avant de ramener quoi que ce soit, l'outil refuse (panique)
/// un montant ou un en-tête qui part encore de l'abscisse d'avant. Un texte oublié à gauche le
/// laisserait sans effet et l'empreinte égale : c'était le seul trou de la preuve.
///
/// ⛔ Ne sert qu'à **comparer** : une capture de références écrit le vrai rendu. Ne passe
/// jamais devant un test de recouvrement ou de débord, qui doit voir le vrai rendu.
pub fn montants_ramenes_a_gauche(pdf: &[u8], en_tetes: [&str; 2]) -> Vec<u8> {
    let mut doc = Document::load_mem(pdf).expect("PDF relisible");
    let pages: Vec<ObjectId> = doc.get_pages().into_values().collect();
    for page in pages {
        let brut = doc.get_page_content(page).expect("contenu de page");
        let mut contenu = Content::decode(&brut).expect("contenu décodable");
        let poses = textes_poses(&contenu.operations, &polices_grasses(&doc, page));
        for pose in poses {
            let montant = est_un_montant(&pose.texte);
            for ((gauche, bord), en_tete) in COLONNES_DE_MONTANTS.iter().zip(en_tetes) {
                // Un texte qui part de `gauche` **et** finit au bord est bien aligné à droite.
                assert!(
                    !((montant || pose.texte == en_tete)
                        && (pose.x - gauche).abs() < TOLERANCE_X
                        && (pose.fin - bord).abs() >= TOLERANCE_X),
                    "resté à gauche : « {} » part de {gauche} mm et finit à {} mm, non à {bord}",
                    pose.texte,
                    pose.fin
                );
            }
            let colonne = COLONNES_DE_MONTANTS
                .iter()
                .zip(en_tetes)
                .find(|((_, bord), en_tete)| {
                    (montant || pose.texte == *en_tete) && (pose.fin - bord).abs() < TOLERANCE_X
                });
            if let Some(((gauche, _), _)) = colonne {
                // L'abscisse telle que `printpdf` l'écrit.
                contenu.operations[pose.td].operands[0] = Mm(*gauche).into_pt().into();
            }
        }
        doc.change_page_content(page, contenu.encode().expect("contenu encodable"))
            .expect("contenu remplacé");
    }
    let mut sortie = Vec::new();
    doc.save_to(&mut sortie).expect("PDF réécrit");
    sortie
}
