//! Le PDF du plan comptable (Story 100-1, #2056).
//!
//! Enfant de [`crate::pdf`] : il emploie le [`PdfBuilder`] partagé **sans le
//! modifier** (ses champs et `new_page` sont privés au module `pdf`). Le plan n'a
//! pas de période : il écrit son propre en-tête (société, titre, « Imprimé le »,
//! ligne du filtre) et **répète lui-même l'en-tête de ses colonnes en tête de
//! chaque page**. Le pied « page X / Y » est celui de `finalize`, en français
//! comme dans tous les autres rapports (décision de Guy du 2026-12-11, Q5).
//!
//! Les libellés viennent tous de [`PlanPdfLabels`], résolu par le handler dans la
//! langue de la comptabilité de la société (Q2) ; ils sont **sans argument** : la
//! date et les numéros de page sont concaténés ici, car le chargeur Fluent
//! entoure un argument de marques d'isolation que la police intégrée ne sait pas
//! écrire.

use chrono::NaiveDate;
use kesh_db::entities::AccountType;

use super::{
    FONT_SIZE_HEADER_PT, FONT_SIZE_PT, LINE_HEIGHT_MM, MARGIN_LEFT_MM, MARGIN_RIGHT_MM,
    PAGE_WIDTH_MM, PdfBuilder, PdfContext, format_swiss_date, largeur_mm, retrait_groupe_mm,
};
use crate::errors::ReportError;
use crate::plan_comptable::LignePlan;

/// Corps du titre du document (gras).
const FONT_SIZE_TITLE_PT: f32 = 12.0;
/// Abscisse du libellé du compte, depuis la marge gauche : la colonne du numéro
/// (retrait compris, jusqu'à 20 mm) la précède.
const NOM_X_MM: f32 = MARGIN_LEFT_MM + 40.0;
/// Abscisse de la colonne du type.
const TYPE_X_MM: f32 = PAGE_WIDTH_MM - MARGIN_RIGHT_MM - 25.0;
/// Espace gardé entre la colonne du libellé et celle du type.
const ECART_COLONNES_MM: f32 = 3.0;

/// Libellés du PDF du plan comptable, dans la langue de la comptabilité de la
/// société (Story 100-1, Q2). **Aucun libellé « page »** : le pied est celui de
/// `finalize` (Q5).
#[derive(Debug, Clone)]
pub struct PlanPdfLabels {
    /// Titre du document et des propriétés du PDF.
    pub title: String,
    /// « Imprimé le » ; la date est ajoutée par le rendu.
    pub printed_on: String,
    /// Filtre : comptes actifs seulement.
    pub filter_active_only: String,
    /// Filtre : comptes actifs et archivés.
    pub filter_with_archived: String,
    /// En-tête de la colonne du numéro.
    pub col_number: String,
    /// En-tête de la colonne du libellé.
    pub col_name: String,
    /// En-tête de la colonne du type.
    pub col_type: String,
    /// Type « actif ».
    pub type_asset: String,
    /// Type « passif ».
    pub type_liability: String,
    /// Type « produit ».
    pub type_revenue: String,
    /// Type « charge ».
    pub type_expense: String,
    /// Mention d'un compte archivé, écrite après son libellé.
    pub archived_mark: String,
    /// Message d'un plan sans compte.
    pub empty_message: String,
}

impl PlanPdfLabels {
    /// Le libellé du type d'un compte.
    fn type_label(&self, t: AccountType) -> &str {
        match t {
            AccountType::Asset => &self.type_asset,
            AccountType::Liability => &self.type_liability,
            AccountType::Revenue => &self.type_revenue,
            AccountType::Expense => &self.type_expense,
        }
    }
}

/// Abrège `texte` par `…` tant que sa largeur imprimée dépasse `max_mm`
/// (mesurée par la métrique de la police, gras ou non) : un nom de 255 octets ou
/// de capitales larges ne déborde jamais sur la colonne suivante.
fn tronquer_a_la_largeur(texte: &str, taille: f32, gras: bool, max_mm: f32) -> String {
    if largeur_mm(texte, taille, gras) <= max_mm {
        return texte.to_string();
    }
    let mut coupe: Vec<char> = texte.chars().collect();
    while !coupe.is_empty() {
        coupe.pop();
        let essai: String = coupe.iter().collect::<String>() + "…";
        if largeur_mm(&essai, taille, gras) <= max_mm {
            return essai;
        }
    }
    String::from("…")
}

/// Écrit l'en-tête des colonnes (gras) à la position courante, puis avance.
fn ecrire_en_tete_colonnes(builder: &mut PdfBuilder, labels: &PlanPdfLabels) {
    builder.write_inline(&labels.col_number, FONT_SIZE_PT, true, MARGIN_LEFT_MM);
    builder.write_inline(&labels.col_name, FONT_SIZE_PT, true, NOM_X_MM);
    builder.write_inline(&labels.col_type, FONT_SIZE_PT, true, TYPE_X_MM);
    builder.cursor_y -= LINE_HEIGHT_MM;
}

/// Écrit une ligne du plan : le numéro (en retrait de son niveau), le libellé
/// (abrégé à la largeur de sa colonne, la mention « archivé » comprise), le type.
fn ecrire_ligne(
    builder: &mut PdfBuilder,
    ligne: &LignePlan,
    labels: &PlanPdfLabels,
    avec_archives: bool,
) {
    let gras = ligne.a_des_sous_comptes;
    // `retrait_groupe_mm` compte les racines au niveau 1 : le niveau 0 de l'arbre
    // s'y écrit `niveau + 1`, sans quoi racines et niveau 1 auraient le même retrait.
    let retrait = retrait_groupe_mm(ligne.niveau + 1);
    builder.write_inline(&ligne.numero, FONT_SIZE_PT, gras, MARGIN_LEFT_MM + retrait);

    let marque = (ligne.archive && avec_archives).then(|| format!(" {}", labels.archived_mark));
    let largeur_marque = marque
        .as_deref()
        .map_or(0.0, |m| largeur_mm(m, FONT_SIZE_PT, gras));
    let dispo = TYPE_X_MM - ECART_COLONNES_MM - NOM_X_MM - largeur_marque;
    let mut nom = tronquer_a_la_largeur(&ligne.nom, FONT_SIZE_PT, gras, dispo);
    if let Some(m) = marque {
        nom.push_str(&m);
    }
    builder.write_inline(&nom, FONT_SIZE_PT, gras, NOM_X_MM);
    builder.write_inline(
        labels.type_label(ligne.account_type),
        FONT_SIZE_PT,
        false,
        TYPE_X_MM,
    );
    builder.cursor_y -= LINE_HEIGHT_MM;
}

/// Génère le PDF du plan comptable (Story 100-1).
///
/// `lignes` est dans l'ordre d'arbre ([`crate::plan_comptable::ordonner_plan`]) ;
/// `date` est le jour d'impression (jour de Zurich, lu une fois par l'appelant) ;
/// `avec_archives` dit si le filtre inclut les comptes archivés (ligne du filtre,
/// mention « archivé »). Ni solde, ni montant, ni rôle : le plan n'en porte pas.
pub fn render_plan_comptable_pdf(
    lignes: &[LignePlan],
    ctx: &PdfContext,
    labels: &PlanPdfLabels,
    date: NaiveDate,
    avec_archives: bool,
) -> Result<Vec<u8>, ReportError> {
    let mut builder = PdfBuilder::new(&labels.title)?;

    builder.write_line(&ctx.company_name, FONT_SIZE_HEADER_PT, true, 0.0);
    builder.write_line(&labels.title, FONT_SIZE_TITLE_PT, true, 0.0);
    builder.write_line(
        &format!("{} {}", labels.printed_on, format_swiss_date(date)),
        FONT_SIZE_PT,
        false,
        0.0,
    );
    let filtre = if avec_archives {
        &labels.filter_with_archived
    } else {
        &labels.filter_active_only
    };
    builder.write_line(filtre, FONT_SIZE_PT, false, 0.0);
    builder.cursor_y -= LINE_HEIGHT_MM;
    ecrire_en_tete_colonnes(&mut builder, labels);

    if lignes.is_empty() {
        builder.write_line(&labels.empty_message, FONT_SIZE_PT, false, 0.0);
        return builder.finalize();
    }

    for ligne in lignes {
        let pages_avant = builder.pages.len();
        // Un titre de groupe (compte en gras) reste avec sa première ligne : jamais seul
        // en bas de page (keep-with-next du builder).
        builder.ensure_space_for_rows(if ligne.a_des_sous_comptes { 2.0 } else { 1.0 });
        if builder.pages.len() > pages_avant {
            // Page neuve : le builder n'a pas de crochet, l'en-tête est écrit ici.
            ecrire_en_tete_colonnes(&mut builder, labels);
        }
        ecrire_ligne(&mut builder, ligne, labels, avec_archives);
    }
    builder.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texte_pdf;

    fn labels() -> PlanPdfLabels {
        PlanPdfLabels {
            title: "Plan comptable".into(),
            printed_on: "Imprimé le".into(),
            filter_active_only: "Comptes actifs seulement".into(),
            filter_with_archived: "Comptes actifs et archivés".into(),
            col_number: "Numéro".into(),
            col_name: "Libellé".into(),
            col_type: "Type".into(),
            type_asset: "Actif".into(),
            type_liability: "Passif".into(),
            type_revenue: "Produit".into(),
            type_expense: "Charge".into(),
            archived_mark: "(archivé)".into(),
            empty_message: "Aucun compte.".into(),
        }
    }

    fn ligne(niveau: u32, numero: &str, nom: &str, archive: bool, sous: bool) -> LignePlan {
        LignePlan {
            niveau,
            numero: numero.into(),
            nom: nom.into(),
            account_type: AccountType::Asset,
            archive,
            a_des_sous_comptes: sous,
        }
    }

    fn jour() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 11).unwrap()
    }

    fn rendre(lignes: &[LignePlan], avec_archives: bool) -> Vec<u8> {
        render_plan_comptable_pdf(
            lignes,
            &PdfContext::fr_ch_default("Société Test SA"),
            &labels(),
            jour(),
            avec_archives,
        )
        .unwrap()
    }

    #[test]
    fn en_tete_filtre_et_lignes_sans_solde() {
        let pdf = rendre(
            &[
                ligne(0, "1", "Actifs", false, true),
                ligne(1, "1000", "Caisse", false, false),
            ],
            false,
        );
        let l = texte_pdf::lignes(&pdf);
        assert_eq!(l[0], "Société Test SA");
        assert_eq!(l[1], "Plan comptable");
        assert_eq!(l[2], "Imprimé le 11.12.2026");
        assert_eq!(l[3], "Comptes actifs seulement");
        assert_eq!(l[4], "Numéro Libellé Type");
        assert_eq!(l[5], "1 Actifs Actif");
        assert_eq!(l[6], "1000 Caisse Actif");
        assert!(
            !l[5..].iter().any(|x| x.contains('\'') || x.contains('.')),
            "ni montant ni solde : {l:?}"
        );
        assert_eq!(l.last().unwrap(), "page 1 / 1");
    }

    #[test]
    fn le_retrait_croit_avec_le_niveau_et_plafonne() {
        let lignes: Vec<LignePlan> = (0..9)
            .map(|n| ligne(n, &format!("{n}"), "x", false, false))
            .collect();
        let pdf = rendre(&lignes, false);
        let poses = texte_pdf::poses(&pdf);
        let x: Vec<f32> = poses
            .iter()
            .filter(|p| p.texte.len() == 1 && p.texte.as_bytes()[0].is_ascii_digit())
            .map(|p| p.x_pt * 25.4 / 72.0)
            .collect();
        assert_eq!(x.len(), 9);
        // La racine et le niveau 1 diffèrent ; le retrait plafonne à 20 mm.
        assert!((x[1] - x[0] - 4.0).abs() < 0.05, "{x:?}");
        assert!((x[5] - x[0] - 20.0).abs() < 0.05, "{x:?}");
        assert!((x[8] - x[5]).abs() < 0.05, "plafonné : {x:?}");
    }

    #[test]
    fn la_mention_archive_n_apparait_que_si_le_filtre_les_inclut() {
        let lignes = [ligne(0, "1000", "Caisse", true, false)];
        let avec = texte_pdf::lignes(&rendre(&lignes, true));
        assert!(
            avec.iter().any(|l| l == "1000 Caisse (archivé) Actif"),
            "{avec:?}"
        );
        assert!(avec.iter().any(|l| l == "Comptes actifs et archivés"));
        let sans = texte_pdf::lignes(&rendre(&lignes, false));
        assert!(!sans.iter().any(|l| l.contains("archivé)")), "{sans:?}");
    }

    #[test]
    fn plan_vide_en_tete_et_message() {
        let l = texte_pdf::lignes(&rendre(&[], false));
        assert!(l.iter().any(|x| x == "Numéro Libellé Type"));
        assert!(l.iter().any(|x| x == "Aucun compte."));
        assert_eq!(l.last().unwrap(), "page 1 / 1");
    }

    #[test]
    fn l_en_tete_de_colonnes_se_repete_a_chaque_page() {
        let lignes: Vec<LignePlan> = (0..300)
            .map(|n| ligne(1, &format!("{}", 1000 + n), "Compte", false, false))
            .collect();
        let l = texte_pdf::lignes(&rendre(&lignes, false));
        let pied = l.last().unwrap();
        let total: usize = pied.rsplit(' ').next().unwrap().parse().unwrap();
        assert!(
            total >= 5,
            "300 comptes tiennent sur plusieurs pages : {total}"
        );
        let en_tetes = l.iter().filter(|x| *x == "Numéro Libellé Type").count();
        assert_eq!(en_tetes, total);
        assert_eq!(l.iter().filter(|x| x.ends_with(" Actif")).count(), 300);
    }

    #[test]
    fn un_libelle_trop_long_est_abrege_a_la_largeur() {
        let long = "W".repeat(200);
        for (archive, gras) in [(false, false), (true, true)] {
            let max_nom = TYPE_X_MM - ECART_COLONNES_MM - NOM_X_MM;
            let pdf = rendre(&[ligne(8, "1000", &long, archive, gras)], true);
            let poses = texte_pdf::poses(&pdf);
            let nom = poses
                .iter()
                .find(|p| p.texte.contains('W'))
                .expect("libellé écrit");
            let texte = nom.texte.replace('\u{85}', "…");
            assert!(texte.contains('…'), "{texte}");
            let x_nom = nom.x_pt * 25.4 / 72.0;
            let fin = x_nom + largeur_mm(&texte, FONT_SIZE_PT, gras);
            assert!(
                fin <= TYPE_X_MM - ECART_COLONNES_MM + 0.01,
                "déborde : {fin}"
            );
            assert!(largeur_mm(&texte, FONT_SIZE_PT, gras) <= max_nom + 0.01);
            if archive {
                assert!(texte.ends_with("(archivé)"), "{texte}");
            }
        }
    }

    #[test]
    fn le_pied_reste_en_francais_dans_une_autre_langue() {
        let mut de = labels();
        de.title = "Kontenplan".into();
        de.empty_message = "Keine Konten.".into();
        let pdf = render_plan_comptable_pdf(
            &[],
            &PdfContext::fr_ch_default("Muster AG"),
            &de,
            jour(),
            false,
        )
        .unwrap();
        let l = texte_pdf::lignes(&pdf);
        assert_eq!(l[1], "Kontenplan");
        assert_eq!(l.last().unwrap(), "page 1 / 1");
    }

    /// Un LignePlan d'un type donné.
    fn ligne_typee(numero: &str, nom: &str, t: AccountType) -> LignePlan {
        LignePlan {
            account_type: t,
            ..ligne(0, numero, nom, false, false)
        }
    }

    /// Revue P1, M1 : chaque type s'imprime avec son libellé ; intervertir
    /// Passif et Charge (ou toute paire) rougit ce test.
    #[test]
    fn chaque_type_s_imprime_avec_son_libelle() {
        let l = texte_pdf::lignes(&rendre(
            &[
                ligne_typee("1", "A", AccountType::Asset),
                ligne_typee("2", "P", AccountType::Liability),
                ligne_typee("3", "R", AccountType::Revenue),
                ligne_typee("4", "C", AccountType::Expense),
            ],
            false,
        ));
        for attendu in ["1 A Actif", "2 P Passif", "3 R Produit", "4 C Charge"] {
            assert!(l.iter().any(|x| x == attendu), "{attendu} absent : {l:?}");
        }
    }

    /// Revue P1, L8 : le titre des propriétés du PDF est le titre du document.
    #[test]
    fn le_titre_des_proprietes_est_le_titre_du_plan() {
        let pdf = rendre(&[], false);
        let doc = lopdf::Document::load_mem(&pdf).expect("PDF lisible");
        let info = doc.trailer.get(b"Info").unwrap().as_reference().unwrap();
        let raw = doc
            .get_dictionary(info)
            .unwrap()
            .get(b"Title")
            .unwrap()
            .as_str()
            .unwrap()
            .to_vec();
        let titre = match raw.strip_prefix(&[0xFE, 0xFF]) {
            Some(u) => String::from_utf16(
                &u.chunks(2)
                    .map(|c| u16::from_be_bytes([c[0], c[1]]))
                    .collect::<Vec<_>>(),
            )
            .unwrap(),
            None => raw.iter().map(|b| char::from(*b)).collect(),
        };
        assert_eq!(titre, "Plan comptable");
    }

    /// Revue P1, L2 : un titre de groupe suivi d'un compte n'est jamais la dernière
    /// ligne d'une page. Une chaîne classe → groupe → compte n'est pas couverte
    /// (angle mort assumé de la fiche).
    #[test]
    fn un_groupe_suivi_d_un_compte_ne_finit_jamais_une_page() {
        for k in 0..130 {
            let mut lignes: Vec<LignePlan> = (0..k)
                .map(|n| ligne(1, &format!("{}", 1000 + n), "Feuille", false, false))
                .collect();
            lignes.push(ligne(0, "GRP", "GROUPE", false, true));
            lignes.push(ligne(1, "ENF", "Enfant", false, false));
            let l = texte_pdf::lignes(&rendre(&lignes, false));
            for (i, x) in l.iter().enumerate() {
                // Le pied d'une page (« page n / m ») précède le contenu de la suivante.
                if l.get(i + 1).is_some_and(|s| s.starts_with("page ")) && l.get(i + 2).is_some() {
                    assert!(!x.contains("GROUPE"), "k={k} : titre seul en bas : {x}");
                }
            }
            assert!(l.iter().any(|x| x.contains("ENF")));
        }
    }

    #[test]
    fn tronquer_ne_coupe_pas_ce_qui_tient() {
        assert_eq!(
            tronquer_a_la_largeur("Caisse", FONT_SIZE_PT, false, 100.0),
            "Caisse"
        );
    }
}
