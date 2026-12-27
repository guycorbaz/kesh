//! L'assemblage de plusieurs PDF en un seul (Story 80-5b, #223) : une copie d'impression.
//!
//! Premier emploi de `printpdf::lopdf` hors des tests. Le lecteur de `lopdf` est tolérant :
//! il **écarte sans erreur** un objet qu'il ne sait pas lire, et une page dont l'objet manque
//! disparaît de l'arbre. Or une facture absente d'un lot sans être dite n'est pas payée. Deux
//! contrôles ferment cette voie : le nombre de pages lues égale celui que le document annonce,
//! et tout objet désigné par une page existe ; à défaut, l'assemblage entier est refusé.

use std::collections::HashMap;

use printpdf::lopdf::xref::XrefType;
use printpdf::lopdf::{Dictionary, Document, Object, ObjectId};

use crate::types::QrBillError;

/// Les attributs qu'une page peut tenir de l'arbre des pages de son document.
const ATTRIBUTS_HERITES: [&[u8]; 4] = [b"Resources", b"MediaBox", b"CropBox", b"Rotate"];

/// Toutes les pages de `documents`, dans l'ordre, en un seul PDF.
///
/// Le contenu, les ressources et le format de chaque page sont recopiés tels quels. Le reste
/// du document d'origine (titre, métadonnées, profil de couleur) n'est pas repris. Un seul
/// document rend ses propres octets.
///
/// # Errors
/// [`QrBillError::PdfGeneration`] : aucun document, ou un document illisible ou incomplet ;
/// jamais un fichier auquel il manquerait une page.
pub fn assembler(documents: &[Vec<u8>], recto_verso: bool) -> Result<Vec<u8>, QrBillError> {
    let _ = recto_verso;
    match documents {
        [] => Err(echec(0, "aucun document")),
        [seul] => lire(seul)
            .map(|_| seul.clone())
            .map_err(|cause| echec(1, &cause)),
        plusieurs => {
            let mut assemblage = Assemblage::nouveau();
            for (rang, octets) in plusieurs.iter().enumerate() {
                assemblage
                    .ajouter(octets)
                    .map_err(|cause| echec(rang + 1, &cause))?;
            }
            assemblage.ecrire(plusieurs.iter().map(Vec::len).sum())
        }
    }
}

fn echec(rang: usize, cause: &str) -> QrBillError {
    QrBillError::PdfGeneration(format!("assemblage, document {rang} : {cause}"))
}

/// Un document lu et ses pages, au nombre qu'il annonce.
fn lire(octets: &[u8]) -> Result<(Document, Vec<ObjectId>), String> {
    let document = Document::load_mem(octets).map_err(|e| e.to_string())?;
    let annonce = document
        .catalog()
        .and_then(|c| c.get_deref(b"Pages", &document))
        .and_then(Object::as_dict)
        .and_then(|p| p.get_deref(b"Count", &document))
        .and_then(Object::as_i64)
        .map_err(|e| format!("arbre des pages : {e}"))?;
    let pages: Vec<ObjectId> = document.page_iter().collect();
    if pages.is_empty() || i64::try_from(pages.len()) != Ok(annonce) {
        return Err(format!("{} pages lues, {annonce} annoncées", pages.len()));
    }
    Ok((document, pages))
}

/// La valeur d'un attribut de page, prise à la page ou au premier parent qui le porte.
fn attribut(document: &Document, page: ObjectId, cle: &[u8]) -> Option<Object> {
    let mut noeud = document.get_dictionary(page).ok()?;
    // Un arbre n'a pas plus de niveaux que le document n'a d'objets : un cycle s'arrête.
    for _ in 0..=document.objects.len() {
        if let Ok(valeur) = noeud.get(cle) {
            return Some(valeur.clone());
        }
        noeud = noeud.get_deref(b"Parent", document).ok()?.as_dict().ok()?;
    }
    None
}

/// Le PDF en cours d'assemblage.
struct Assemblage {
    document: Document,
    /// La racine de l'arbre des pages.
    racine: ObjectId,
    pages: Vec<Object>,
    /// Les calques (« OCG ») des pages recopiées, que le catalogue doit nommer.
    calques: Vec<Object>,
}

impl Assemblage {
    fn nouveau() -> Self {
        // 1.5 : la version où apparaissent les calques que `printpdf` écrit.
        let mut document = Document::with_version("1.5");
        document.reference_table.cross_reference_type = XrefType::CrossReferenceTable;
        let racine = document.new_object_id();
        Self {
            document,
            racine,
            pages: Vec::new(),
            calques: Vec::new(),
        }
    }

    /// Ajoute les pages d'un document à la suite, avec tout ce qu'elles désignent.
    fn ajouter(&mut self, octets: &[u8]) -> Result<(), String> {
        let (mut source, pages) = lire(octets)?;
        // L'identifiant neuf de chaque objet recopié, et ceux qui restent à recopier.
        let mut neufs: HashMap<ObjectId, ObjectId> = HashMap::new();
        let mut a_copier = Vec::new();
        for &page in &pages {
            let herites: Vec<(&[u8], Object)> = ATTRIBUTS_HERITES
                .into_iter()
                .filter_map(|cle| attribut(&source, page, cle).map(|v| (cle, v)))
                .collect();
            let fiche = source
                .get_dictionary_mut(page)
                .map_err(|e| format!("page {} : {e}", page.0))?;
            for (cle, valeur) in herites {
                fiche.set(cle, valeur);
            }
            // Retiré, le parent n'entraîne pas la copie de l'ancien arbre.
            fiche.remove(b"Parent");
            let neuf = self.neuf(page, &mut neufs, &mut a_copier);
            self.pages.push(Object::Reference(neuf));
        }
        let calques: Vec<ObjectId> = source
            .catalog()
            .and_then(|c| c.get_deref(b"OCProperties", &source))
            .and_then(Object::as_dict)
            .and_then(|p| p.get_deref(b"OCGs", &source))
            .and_then(Object::as_array)
            .map(|liste| liste.iter().filter_map(|o| o.as_reference().ok()).collect())
            .unwrap_or_default();

        while let Some((ancien, neuf)) = a_copier.pop() {
            // Déplacé, non cloné : le lot peut porter des centaines de documents.
            let mut objet = source
                .objects
                .remove(&ancien)
                .ok_or_else(|| format!("objet {} introuvable", ancien.0))?;
            self.renvoyer(&mut objet, &mut neufs, &mut a_copier);
            if pages.contains(&ancien)
                && let Ok(fiche) = objet.as_dict_mut()
            {
                fiche.set("Parent", self.racine);
            }
            self.document.objects.insert(neuf, objet);
        }
        self.calques.extend(
            calques
                .iter()
                .filter_map(|c| neufs.get(c).map(|n| Object::Reference(*n))),
        );
        Ok(())
    }

    /// L'identifiant neuf de l'objet `ancien`, inscrit à copier s'il ne l'est pas déjà.
    fn neuf(
        &mut self,
        ancien: ObjectId,
        neufs: &mut HashMap<ObjectId, ObjectId>,
        a_copier: &mut Vec<(ObjectId, ObjectId)>,
    ) -> ObjectId {
        *neufs.entry(ancien).or_insert_with(|| {
            let neuf = self.document.new_object_id();
            a_copier.push((ancien, neuf));
            neuf
        })
    }

    /// Réécrit chaque renvoi de `objet` vers l'identifiant neuf de sa cible.
    fn renvoyer(
        &mut self,
        objet: &mut Object,
        neufs: &mut HashMap<ObjectId, ObjectId>,
        a_copier: &mut Vec<(ObjectId, ObjectId)>,
    ) {
        match objet {
            Object::Reference(cible) => *cible = self.neuf(*cible, neufs, a_copier),
            Object::Array(elements) => {
                for e in elements {
                    self.renvoyer(e, neufs, a_copier);
                }
            }
            Object::Dictionary(d) => self.renvoyer_dictionnaire(d, neufs, a_copier),
            Object::Stream(flux) => self.renvoyer_dictionnaire(&mut flux.dict, neufs, a_copier),
            _ => {}
        }
    }

    fn renvoyer_dictionnaire(
        &mut self,
        dictionnaire: &mut Dictionary,
        neufs: &mut HashMap<ObjectId, ObjectId>,
        a_copier: &mut Vec<(ObjectId, ObjectId)>,
    ) {
        for (_, valeur) in dictionnaire.iter_mut() {
            self.renvoyer(valeur, neufs, a_copier);
        }
    }

    /// Le fichier ; `taille` en réserve la place, celle des documents réunis.
    fn ecrire(mut self, taille: usize) -> Result<Vec<u8>, QrBillError> {
        let nombre = self.pages.len() as i64;
        let arbre = Dictionary::from_iter([
            ("Type", Object::from("Pages")),
            ("Count", nombre.into()),
            ("Kids", self.pages.into()),
        ]);
        self.document.set_object(self.racine, arbre);
        let mut catalogue = Dictionary::from_iter([
            ("Type", Object::from("Catalog")),
            ("Pages", self.racine.into()),
        ]);
        if !self.calques.is_empty() {
            let visibles = Dictionary::from_iter([("ON", Object::from(self.calques.clone()))]);
            catalogue.set(
                "OCProperties",
                Dictionary::from_iter([
                    ("OCGs", Object::from(self.calques)),
                    ("D", visibles.into()),
                ]),
            );
        }
        let catalogue = self.document.add_object(catalogue);
        self.document.trailer.set("Root", catalogue);
        let mut octets = Vec::with_capacity(taille);
        self.document
            .save_to(&mut octets)
            .map_err(|e| QrBillError::PdfGeneration(format!("assemblage, écriture : {e}")))?;
        Ok(octets)
    }
}
