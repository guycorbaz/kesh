//! Stockage des justificatifs importés (Story 12-5b — #194).
//!
//! Les copies des fichiers de factures importées sont écrites sur le filesystem
//! (`KESH_DOCUMENTS_DIR`, hors DB) sous le nom **`{sha256hex}.{ext}`** — le nom
//! d'origine n'est **jamais** utilisé pour construire un chemin (anti-traversal),
//! il n'est conservé qu'en colonne DB (affichage).
//!
//! L'orchestration (lecture inbox, idempotence, déplacement `failed/`) et le
//! mapping HTTP des erreurs (404/410 sur fichier absent) vivent en 12-5c ; ce
//! module n'expose que les primitives `store_document` / `read_document`.
//!
//! Story 31-1a (#503) — la sauvegarde complète emporte ces fichiers : elle les
//! lit par [`open_document`] (jamais par une jointure de chemin hors de ce
//! module) et les restaure par [`restore_document`], qui partage avec
//! [`store_document`] le même cœur d'écriture atomique.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use kesh_core::text::is_hidden_in_line;
use kesh_db::entities::DocumentMeta;
use sha2::{Digest, Sha256};

use crate::routes::provider_imports::{FILENAME_MAX_BYTES, truncate_bytes};

/// Compteur process-unique pour nommer les fichiers temporaires d'écriture
/// atomique (pas de `Math.random`/horloge disponibles côté config — cf. helper
/// de test). Combiné au PID, garantit l'unicité même sous appels concurrents.
static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Erreur de lecture d'un justificatif, distinguant le fichier **absent**
/// (`NotFound` — mappé 404/410 en 12-5c, jamais 500) d'une autre erreur I/O.
#[derive(Debug)]
pub enum ReadDocumentError {
    /// Le fichier n'existe pas sur disque (ex. après un restore métadonnée-seule, L1).
    NotFound,
    /// `storage_path` invalide (traversal / composant non attendu).
    InvalidPath,
    /// Autre erreur d'I/O.
    Io(std::io::Error),
}

impl std::fmt::Display for ReadDocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "justificatif non disponible (fichier absent)"),
            Self::InvalidPath => write!(f, "chemin de stockage invalide"),
            Self::Io(e) => write!(f, "erreur I/O: {e}"),
        }
    }
}

impl std::error::Error for ReadDocumentError {}

/// Type MIME canonique pour une extension de la liste blanche (Story 84-6a :
/// + `xml`).
pub fn mime_for_ext(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "xml" => "application/xml",
        _ => "application/octet-stream",
    }
}

/// L'inverse de [`mime_for_ext`] : l'extension d'un type MIME de la liste blanche.
fn ext_for_mime(mime_type: &str) -> Option<&'static str> {
    ["pdf", "png", "jpg", "xml"]
        .into_iter()
        .find(|ext| mime_for_ext(ext) == mime_type)
}

// ---------------------------------------------------------------------------
// Story 84-6a (AC-3, AC-12 a) — le type d'un contenu, reconnu à ses octets
// ---------------------------------------------------------------------------

/// Le type d'un contenu, reconnu à ses **octets** — jamais au nom du fichier ni
/// au `Content-Type` déclaré par le client. Règle partagée par l'import de la
/// boîte de réception (Story 12-5c) et les pièces d'un décompte de TVA (Story
/// 84-6a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentKind {
    /// Commence par `%PDF-`.
    Pdf,
    /// Signature PNG de huit octets.
    Png,
    /// Commence par `FF D8 FF`.
    Jpeg,
    /// XML bien formé ([`xml_bien_forme`]).
    Xml,
    /// Rien de ce qui précède.
    Unknown,
}

impl ContentKind {
    /// Le nom du type tel que le rend `details.detected` :
    /// `pdf`, `png`, `jpeg`, `xml`, `unknown`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Png => "png",
            Self::Jpeg => "jpeg",
            Self::Xml => "xml",
            Self::Unknown => "unknown",
        }
    }

    /// L'extension du fichier stocké (`{sha256}.{ext}`), `None` pour un type
    /// inconnu.
    pub fn ext(self) -> Option<&'static str> {
        match self {
            Self::Pdf => Some("pdf"),
            Self::Png => Some("png"),
            Self::Jpeg => Some("jpg"),
            Self::Xml => Some("xml"),
            Self::Unknown => None,
        }
    }

    /// Le type MIME enregistré ([`mime_for_ext`] de l'extension).
    pub fn mime(self) -> &'static str {
        self.ext().map_or("application/octet-stream", mime_for_ext)
    }
}

/// Signature d'un PDF (en-tête `%PDF-1.x`, ISO 32000).
const SIGNATURE_PDF: &[u8] = b"%PDF-";
/// Signature d'un PNG.
const SIGNATURE_PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
/// Signature d'un JPEG.
const SIGNATURE_JPEG: &[u8] = &[0xFF, 0xD8, 0xFF];
/// Marque d'ordre des octets UTF-8, tolérée en tête d'un XML.
const BOM_UTF8: &[u8] = &[0xEF, 0xBB, 0xBF];

/// Le type d'un contenu, reconnu à ses octets de tête (PDF, PNG, JPEG), puis,
/// à défaut, par la lecture complète d'un XML bien formé.
pub fn detect_content_kind(bytes: &[u8]) -> ContentKind {
    match detect_signature(bytes) {
        ContentKind::Unknown if xml_bien_forme(bytes) => ContentKind::Xml,
        autre => autre,
    }
}

/// Le type d'un contenu reconnu à ses **seuls octets de tête** (PDF, PNG,
/// JPEG), sans lire le contenu en XML : la règle de l'import de la boîte de
/// réception, qui n'admet que ces trois types (revue P1, L4).
pub fn detect_signature(bytes: &[u8]) -> ContentKind {
    if bytes.starts_with(SIGNATURE_PDF) {
        ContentKind::Pdf
    } else if bytes.starts_with(SIGNATURE_PNG) {
        ContentKind::Png
    } else if bytes.starts_with(SIGNATURE_JPEG) {
        ContentKind::Jpeg
    } else {
        ContentKind::Unknown
    }
}

/// `true` si `bytes` est un XML **bien formé** (Story 84-6a, AC-3, C-6a-17) :
///
/// - UTF-8 valide, marque d'ordre des octets tolérée ;
/// - lu jusqu'à la fin par `quick-xml`, la vérification des balises fermantes
///   posée explicitement (`check_end_names`), aucune balise fermante orpheline ;
/// - **un seul** élément racine, aucun texte ni CDATA hors de lui, une
///   déclaration XML seulement en tête (aucun blanc avant elle) ;
/// - **aucune déclaration `DOCTYPE`** (ferme aussi les bombes d'entités) ;
/// - toute erreur d'échappement ou entité non définie compte comme mal formé :
///   `quick-xml` rend textes et valeurs d'attribut bruts et ne signale une
///   entité inconnue qu'au déséchappement, appelé ici **explicitement** —
///   `quick_xml::escape::unescape` sur chaque texte (patron
///   `kesh-import/src/camt053/mod.rs`), résolution de chaque référence
///   (`Event::GeneralRef`, émise à part depuis quick-xml 0.39 : caractère, ou
///   l'une des cinq entités prédéfinies) et `Attribute::normalized_value` sur
///   chaque valeur d'attribut (`unescape_value`, dépréciée en 0.42, en est la
///   forme d'avant ; même résolution des entités prédéfinies).
pub fn xml_bien_forme(bytes: &[u8]) -> bool {
    use quick_xml::events::{BytesStart, Event};

    let sans_bom = bytes.strip_prefix(BOM_UTF8).unwrap_or(bytes);
    let Ok(texte) = std::str::from_utf8(sans_bom) else {
        return false;
    };
    // Court-circuit : un contenu qui ne commence pas par une balise n'est pas
    // lu en entier (un binaire de 10 Mio n'est pas parcouru comme du texte).
    if !texte.trim_start().starts_with('<') {
        return false;
    }

    /// Chaque attribut se lit, et sa valeur se déséchappe.
    fn attributs_lisibles(e: &BytesStart<'_>) -> bool {
        e.attributes().all(|a| {
            a.is_ok_and(|a| {
                a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                    .is_ok()
            })
        })
    }

    let mut lecteur = quick_xml::Reader::from_str(texte);
    let config = lecteur.config_mut();
    config.check_end_names = true;
    config.allow_unmatched_ends = false;
    let mut profondeur: usize = 0;
    let mut racine_vue = false;
    let mut contenu_vu = false;
    loop {
        let evenement = match lecteur.read_event() {
            Ok(e) => e,
            Err(_) => return false,
        };
        match evenement {
            Event::Eof => return racine_vue && profondeur == 0,
            Event::DocType(_) => return false,
            Event::Decl(_) => {
                if contenu_vu {
                    return false;
                }
            }
            Event::Start(e) => {
                if profondeur == 0 {
                    if racine_vue {
                        return false;
                    }
                    racine_vue = true;
                }
                if !attributs_lisibles(&e) {
                    return false;
                }
                profondeur += 1;
            }
            Event::Empty(e) => {
                if profondeur == 0 {
                    if racine_vue {
                        return false;
                    }
                    racine_vue = true;
                }
                if !attributs_lisibles(&e) {
                    return false;
                }
            }
            Event::End(_) => {
                if profondeur == 0 {
                    return false;
                }
                profondeur -= 1;
            }
            Event::Text(t) => {
                let brut = t.into_inner();
                // Des blancs hors de la racine sont permis ; ils comptent comme
                // contenu : une déclaration XML qui les suit est refusée (XML
                // 1.0 § 2.8, `XMLDecl` en tête du document ; revue P1, L1).
                if profondeur == 0 && !brut.trim().is_empty() {
                    return false;
                }
                if quick_xml::escape::unescape(&brut).is_err() {
                    return false;
                }
            }
            Event::GeneralRef(r) => {
                if profondeur == 0 {
                    return false;
                }
                match r.resolve_char_ref() {
                    Ok(Some(_)) => {}
                    Ok(None) => {
                        if quick_xml::escape::resolve_predefined_entity(&r).is_none() {
                            return false;
                        }
                    }
                    Err(_) => return false,
                }
            }
            Event::CData(_) => {
                if profondeur == 0 {
                    return false;
                }
            }
            Event::Comment(_) | Event::PI(_) => {}
        }
        contenu_vu = true;
    }
}

// ---------------------------------------------------------------------------
// Story 120-7a (#2284) — le nom d'un fichier reçu
// ---------------------------------------------------------------------------

/// Une extension plus longue n'en est pas une : le nom se coupe à sa fin.
const EXTENSION_MAX_BYTES: usize = 16;

/// Coupe un nom à [`FILENAME_MAX_BYTES`] octets, entre deux caractères, **en
/// gardant son extension**.
fn borner_le_nom(nom: String) -> String {
    if nom.len() <= FILENAME_MAX_BYTES {
        return nom;
    }
    match nom.rfind('.') {
        Some(i) if nom.len() - i - 1 <= EXTENSION_MAX_BYTES => {
            let (base, extension) = nom.split_at(i);
            truncate_bytes(base, FILENAME_MAX_BYTES - extension.len()) + extension
        }
        _ => truncate_bytes(&nom, FILENAME_MAX_BYTES),
    }
}

/// Le nom d'un fichier reçu, tel qu'il s'enregistre : caractères de contrôle,
/// invisibles et de sens d'écriture retirés ([`is_hidden_in_line`]), pour qu'il
/// se lise dans l'ordre de ses caractères, extension comprise ; `/` et `\`
/// remplacés par `_`, rogné, borné ([`borner_le_nom`]). `None` si rien ne reste,
/// ou seulement des points et des séparateurs : le repli est à l'appelant.
///
/// Jamais un chemin : ce nom ne sert qu'à l'affichage, au téléchargement et à
/// reconnaître un format ou un profil d'import.
pub(crate) fn nettoyer_le_nom(brut: &str) -> Option<String> {
    let propre: String = brut.chars().filter(|c| !is_hidden_in_line(*c)).collect();
    let propre = propre.trim();
    // Avant le remplacement : un nom de séparateurs seuls ne dit rien.
    if propre.chars().all(|c| matches!(c, '.' | '/' | '\\')) {
        return None;
    }
    Some(borner_le_nom(propre.replace(['/', '\\'], "_")))
}

/// Le nom d'une pièce : [`nettoyer_le_nom`] ; à défaut, `piece.<ext>` ; réduit à
/// une extension, `piece` la précède.
pub(crate) fn nom_de_la_piece(brut: Option<&str>, ext: &str) -> String {
    match brut.and_then(nettoyer_le_nom) {
        None => format!("piece.{ext}"),
        Some(nom) if nom.rfind('.') == Some(0) => borner_le_nom(format!("piece{nom}")),
        Some(nom) => nom,
    }
}

/// Un nom de pièce (rendu par [`nom_de_la_piece`]) qui finit par l'extension de
/// son type, `ext` : elle s'ajoute si elle manque, sans rien remplacer
/// (« quittance.2026 » devient « quittance.2026.pdf »). Points et espaces de fin
/// retirés d'abord ; ni la casse ni `jpg`/`jpeg` ne font une différence.
pub(crate) fn nom_selon_le_type(nom: &str, ext: &str) -> String {
    let nom = nom.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    let nom = match nom.rfind('.') {
        // Rien, ou une extension seule : `piece` la précède.
        None if nom.is_empty() => "piece".to_string(),
        Some(0) => format!("piece{nom}"),
        _ => nom.to_string(),
    };
    let a_son_extension = nom.rsplit_once('.').is_some_and(|(_, e)| {
        e.eq_ignore_ascii_case(ext) || (ext == "jpg" && e.eq_ignore_ascii_case("jpeg"))
    });
    borner_le_nom(if a_son_extension {
        nom
    } else {
        format!("{nom}.{ext}")
    })
}

/// Le nom d'une pièce du dépôt déjà enregistrée, tel qu'il se liste et se
/// télécharge : nettoyé, puis complété selon son type MIME
/// ([`nom_selon_le_type`]). Un type qui n'est pas de ceux que Kesh reconnaît
/// n'ajoute aucune extension.
pub(crate) fn nom_de_la_piece_enregistree(nom: &str, mime_type: &str) -> String {
    match ext_for_mime(mime_type) {
        Some(ext) => nom_selon_le_type(&nom_de_la_piece(Some(nom), ext), ext),
        None => nettoyer_le_nom(nom).unwrap_or_else(|| "piece".to_string()),
    }
}

// ---------------------------------------------------------------------------
// Story 84-6a (AC-12 b) — l'en-tête de téléchargement, partagé
// ---------------------------------------------------------------------------

/// Construit un en-tête `Content-Disposition: attachment` robuste aux noms
/// **accentués** (courant en Suisse romande : `Reçu_Müller_été.pdf`),
/// code-review 12-5c EC2/BH4. Partagé par le téléchargement d'un document
/// fournisseur (12-5c) et celui d'une pièce de décompte de TVA (84-6a).
///
/// - `filename=` : repli ASCII assaini (strip non-ASCII + guillemets/backslash/
///   contrôles) — les vieux clients le lisent.
/// - `filename*=UTF-8''<pct>` (RFC 5987) : nom complet UTF-8 percent-encodé — les
///   clients modernes le préfèrent. Sans lui, un nom accentué faisait échouer
///   `HeaderValue::from_str` (valeurs d'en-tête HTTP = ASCII only) → header omis,
///   le navigateur retombait sur le nom dérivé de l'URL.
///
/// Story 120-7a (#2284) — un nom enregistré avant [`nettoyer_le_nom`] garde en
/// base ses caractères invisibles et de sens d'écriture : retirés ici des deux
/// formes. Rien ne reste : `source-document`.
pub(crate) fn content_disposition(original_filename: &str) -> String {
    let visible: String = original_filename
        .chars()
        .filter(|c| !is_hidden_in_line(*c))
        .collect();
    let original_filename = if visible.is_empty() {
        "source-document"
    } else {
        visible.as_str()
    };
    let ascii_fallback: String = original_filename
        .chars()
        .filter(|c| c.is_ascii() && *c != '"' && *c != '\\' && !c.is_control())
        .collect();
    let ascii_fallback = if ascii_fallback.is_empty() {
        "source-document".to_string()
    } else {
        ascii_fallback
    };
    format!(
        "attachment; filename=\"{ascii_fallback}\"; filename*=UTF-8''{}",
        rfc5987_encode(original_filename)
    )
}

/// Percent-encode RFC 5987 : seuls les `attr-char` (alphanum + `!#$&+-.^_`|~`)
/// restent littéraux ; tout le reste (espace, accents UTF-8, ...) est `%HH` sur
/// chaque octet UTF-8.
fn rfc5987_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        let keep = b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'!' | b'#' | b'$' | b'&' | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~'
            );
        if keep {
            out.push(b as char);
        } else {
            out.push('%');
            out.push_str(&format!("{b:02X}"));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Story 41-1 (#235, AC3) — la réponse de téléchargement d'un document, partagée
// ---------------------------------------------------------------------------

/// Construit la réponse de téléchargement d'un document : `Content-Type` =
/// `mime_type`, `Content-Disposition: attachment` (nom d'origine, RFC 5987,
/// [`content_disposition`]) et `X-Content-Type-Options: nosniff`.
///
/// **Seul point** où l'on pose ces trois en-têtes : la lecture du fichier, le
/// contrôle d'empreinte éventuel et les codes d'erreur restent à l'appelant.
/// Employée par le document d'une facture fournisseur (`serve_document`) et par
/// la pièce d'un décompte de TVA (`get_document`). Le `nosniff` interdit au
/// navigateur de deviner un type autre que celui déclaré.
pub fn document_response(octets: Vec<u8>, mime_type: &str, original_filename: &str) -> Response {
    let mut reponse = octets.into_response();
    let en_tetes = reponse.headers_mut();
    if let Ok(ct) = HeaderValue::from_str(mime_type) {
        en_tetes.insert(header::CONTENT_TYPE, ct);
    }
    if let Ok(cd) = HeaderValue::from_str(&content_disposition(original_filename)) {
        en_tetes.insert(header::CONTENT_DISPOSITION, cd);
    }
    en_tetes.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    reponse
}

// ---------------------------------------------------------------------------
// Story 41-1 (#235, AC7) — la synchronisation du dossier des documents, partagée
// ---------------------------------------------------------------------------

/// Met sur disque les **entrées de dossier** de `documents_dir` (après un ajout
/// de fichier ou un renommage) : `fsync` du dossier lui-même, distinct du
/// `sync_all` du fichier qu'opère [`write_atomically`].
///
/// # Errors
/// L'erreur d'I/O d'ouverture ou de synchronisation (dossier absent, montage
/// réseau ou FUSE qui refuse `fsync` d'un dossier) — rendue, jamais paniquée ;
/// les appelants la journalisent sans rien refuser ([`sync_documents_dir_ou_journalise`]) ;
/// l'import du dossier garde alors le fichier déposé, sauf
/// [`synchronisation_non_prise_en_charge`] (Story 120-7c).
pub fn sync_documents_dir(documents_dir: &Path) -> std::io::Result<()> {
    File::open(documents_dir)?.sync_all()
}

/// Story 120-7c — l'échec dit-il que le système de fichiers ne **sait pas**
/// synchroniser un dossier (EINVAL, ENOTSUP ou EOPNOTSUPP, ENOSYS : certains
/// partages réseau ou FUSE), et non que le disque est en panne ? Toute autre
/// erreur (EIO, ENOSPC, EACCES…) est une panne.
pub(crate) fn synchronisation_non_prise_en_charge(e: &std::io::Error) -> bool {
    use rustix::io::Errno;
    Errno::from_io_error(e).is_some_and(|errno| {
        [Errno::INVAL, Errno::NOTSUP, Errno::OPNOTSUPP, Errno::NOSYS].contains(&errno)
    })
}

/// [`sync_documents_dir`], son échec journalisé en `warn` et **sans rien
/// refuser** : les contenus sont déjà synchronisés un à un. Message partagé par
/// [`store_document`] et l'import (`ecrire_les_pieces`). La durabilité
/// ne se teste pas (coupure de courant) ; l'appel, l'échec toléré et son
/// avertissement, si.
pub(crate) fn sync_documents_dir_ou_journalise(documents_dir: &Path) {
    if let Err(e) = sync_documents_dir(documents_dir) {
        tracing::warn!(
            dir = ?documents_dir,
            kind = ?e.kind(),
            "synchronisation du dossier des documents refusée (montage sans fsync de dossier ?) \
             — poursuivi, les contenus sont synchronisés un à un"
        );
    }
}

/// `true` si `ext` est un composant d'extension sûr (alphanumérique court, pas de
/// séparateur de chemin) — garde-fou anti-traversal sur le nommage archivé.
fn is_safe_ext(ext: &str) -> bool {
    !ext.is_empty() && ext.len() <= 8 && ext.chars().all(|c| c.is_ascii_alphanumeric())
}

/// `true` si `storage_path` est un nom de fichier simple `{hex}.{ext}` sans
/// composant de traversal (pas de `/`, `\`, `..`, ni chemin absolu).
pub(crate) fn is_safe_storage_path(storage_path: &str) -> bool {
    !storage_path.is_empty()
        && !storage_path.contains('/')
        && !storage_path.contains('\\')
        && !storage_path.contains("..")
        && Path::new(storage_path).components().count() == 1
}

/// Écrit `bytes` dans `documents_dir` sous `{sha256hex}.{ext}` et retourne les
/// métadonnées du justificatif. Crée `documents_dir` s'il n'existe pas.
///
/// Le nommage est dérivé du **hash du contenu** (jamais de `original_filename`)
/// → pas de collision, pas de traversal. Réécrire un contenu identique est
/// idempotent (même chemin).
///
/// # Errors
/// - `InvalidInput` si `ext` n'est pas une extension sûre.
/// - Toute erreur I/O de création de répertoire ou d'écriture.
pub fn store_document(
    documents_dir: &Path,
    bytes: &[u8],
    ext: &str,
    original_filename: &str,
    mime_type: &str,
) -> std::io::Result<DocumentMeta> {
    store_document_avec(
        documents_dir,
        bytes,
        ext,
        original_filename,
        mime_type,
        sync_documents_dir_ou_journalise,
    )
}

/// Story 120-7c — [`store_document`] qui **rend** le résultat de la
/// synchronisation du dossier au lieu de le journaliser : l'import en décide le
/// sort du fichier déposé. Elle n'a lieu qu'une fois, un second appel pouvant
/// réussir après une erreur déjà signalée au premier.
///
/// # Errors
/// Celles de [`store_document`] ; l'échec de la synchronisation n'en est pas une.
pub(crate) fn store_document_synchronise(
    documents_dir: &Path,
    bytes: &[u8],
    ext: &str,
    original_filename: &str,
    mime_type: &str,
) -> std::io::Result<(DocumentMeta, std::io::Result<()>)> {
    let synchronisation = std::cell::Cell::new(Ok(()));
    let meta = store_document_avec(
        documents_dir,
        bytes,
        ext,
        original_filename,
        mime_type,
        |dossier| synchronisation.set(sync_documents_dir(dossier)),
    )?;
    Ok((meta, synchronisation.into_inner()))
}

/// Le corps de [`store_document`], la synchronisation du dossier reçue en
/// paramètre : le test en constate l'appel (Story 41-1, AC7), et
/// [`store_document_synchronise`] en garde le résultat.
fn store_document_avec(
    documents_dir: &Path,
    bytes: &[u8],
    ext: &str,
    original_filename: &str,
    mime_type: &str,
    synchroniser: impl Fn(&Path),
) -> std::io::Result<DocumentMeta> {
    if !is_safe_ext(ext) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("extension non sûre: {ext:?}"),
        ));
    }
    // Un contenu vide ne porte aucun QR (le décodage échoue en amont) et
    // violerait le CHECK `byte_size > 0` côté DB → refus explicite à la primitive
    // pour un invariant cohérent (code-review Pass 3).
    if bytes.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "contenu vide (0 octet)",
        ));
    }

    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let sha256 = format!("{:x}", hasher.finalize());

    let storage_path = format!("{sha256}.{}", ext.to_ascii_lowercase());

    std::fs::create_dir_all(documents_dir)?;
    write_atomically(documents_dir, &storage_path, &sha256, |f| {
        f.write_all(bytes)
    })?;
    // Story 41-1 (AC7) — le renommage atomique a synchronisé le fichier ;
    // synchroniser le dossier met son entrée sur disque. Échec journalisé, non
    // refusé (même fonction que l'import).
    synchroniser(documents_dir);

    Ok(DocumentMeta {
        storage_path,
        original_filename: original_filename.to_string(),
        sha256,
        mime_type: mime_type.to_string(),
        byte_size: bytes.len() as i64,
    })
}

/// Lit un justificatif archivé. `storage_path` est le chemin **relatif** stocké
/// en DB (`{hex}.{ext}`). Distingue le fichier absent (`NotFound`) d'une autre
/// erreur I/O pour que 12-5c renvoie 404/410 plutôt que 500 (F7).
///
/// # Errors
/// - [`ReadDocumentError::InvalidPath`] si `storage_path` contient un composant
///   de traversal.
/// - [`ReadDocumentError::NotFound`] si le fichier n'existe pas.
/// - [`ReadDocumentError::Io`] pour toute autre erreur.
pub fn read_document(
    documents_dir: &Path,
    storage_path: &str,
) -> Result<Vec<u8>, ReadDocumentError> {
    if !is_safe_storage_path(storage_path) {
        return Err(ReadDocumentError::InvalidPath);
    }
    let full_path = documents_dir.join(storage_path);
    match std::fs::read(&full_path) {
        Ok(bytes) => Ok(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(ReadDocumentError::NotFound),
        Err(e) => Err(ReadDocumentError::Io(e)),
    }
}

/// Cœur d'écriture atomique d'un fichier du dossier des documents, commun à
/// [`store_document`] et à [`restore_document`] (Story 31-1a, C-31-1-6).
///
/// Écrit par `fill` dans un temporaire unique du même dossier
/// (`.{tag}.{pid}.{n}.tmp`), le synchronise (`sync_all`), puis le renomme en
/// `final_name` (`rename(2)`, atomique sur un même système de fichiers, et qui
/// **remplace** un fichier existant de ce nom). Un échec à n'importe quelle
/// étape supprime le temporaire au mieux : un crash ne laisse jamais un
/// contenu partiel sous un nom « valide ». Le dossier doit exister.
fn write_atomically<T, E: From<std::io::Error>>(
    documents_dir: &Path,
    final_name: &str,
    tag: &str,
    fill: impl FnOnce(&mut File) -> Result<T, E>,
) -> Result<T, E> {
    let tmp_path = documents_dir.join(format!(
        ".{tag}.{}.{}.tmp",
        std::process::id(),
        TMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| -> Result<T, E> {
        let mut f = File::create(&tmp_path)?;
        let value = fill(&mut f)?;
        f.sync_all()?;
        std::fs::rename(&tmp_path, documents_dir.join(final_name))?;
        Ok(value)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp_path); // nettoyage best-effort du tmp
    }
    result
}

/// Story 31-1a (#503, AC3) — ouvre un fichier du dossier des documents, après
/// avoir contrôlé son nom par [`is_safe_storage_path`] : **aucun** chemin venu
/// de la base n'est joint au dossier ailleurs que dans ce module.
///
/// # Errors
/// - [`ReadDocumentError::InvalidPath`] si `storage_path` n'est pas un nom
///   simple (le disque n'est pas touché) ;
/// - [`ReadDocumentError::NotFound`] si le fichier n'existe pas ;
/// - [`ReadDocumentError::Io`] pour toute autre erreur d'ouverture.
pub(crate) fn open_document(
    documents_dir: &Path,
    storage_path: &str,
) -> Result<File, ReadDocumentError> {
    if !is_safe_storage_path(storage_path) {
        return Err(ReadDocumentError::InvalidPath);
    }
    match File::open(documents_dir.join(storage_path)) {
        Ok(f) => Ok(f),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(ReadDocumentError::NotFound),
        Err(e) => Err(ReadDocumentError::Io(e)),
    }
}

/// Empreinte SHA-256 (hex) et nombre d'octets de ce que rend `source`, lu par
/// blocs de 64 Kio — jamais le fichier entier en mémoire.
pub(crate) fn sha256_of(mut source: impl Read) -> std::io::Result<(String, u64)> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = source.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((format!("{:x}", hasher.finalize()), total))
}

/// Story 31-1a (AC8, AC9) — `true` si le fichier `storage_path` existe dans le
/// dossier des documents et que son contenu a l'empreinte `sha256` déclarée.
/// Un nom hors forme, un fichier absent, illisible ou altéré rendent `false`.
pub(crate) fn document_is_intact(documents_dir: &Path, storage_path: &str, sha256: &str) -> bool {
    match open_document(documents_dir, storage_path) {
        Ok(f) => matches!(sha256_of(f), Ok((sha, _)) if sha == sha256),
        Err(_) => false,
    }
}

/// Story 31-1a (AC8) — ce qu'a fait [`restore_document`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RestoreOutcome {
    /// Le fichier, absent, a été écrit.
    Written,
    /// Un fichier de ce nom était présent mais **altéré** (ou illisible) : il
    /// a été remplacé atomiquement.
    Replaced,
    /// Un fichier de ce nom était déjà présent **et intact** : laissé tel quel.
    AlreadyIntact,
}

/// Story 31-1a (AC8) — pourquoi [`restore_document`] n'a rien écrit.
#[derive(Debug)]
pub(crate) enum RestoreDocumentError {
    /// Nom hors forme (jamais joint au dossier).
    InvalidPath,
    /// La source dépasse la taille déclarée, est plus courte, ou n'a pas
    /// l'empreinte déclarée : rien n'est renommé.
    ContentMismatch(String),
    /// Erreur d'entrée-sortie (dossier non inscriptible, disque plein…).
    Io(std::io::Error),
}

impl From<std::io::Error> for RestoreDocumentError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl std::fmt::Display for RestoreDocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPath => write!(f, "chemin de stockage invalide"),
            Self::ContentMismatch(detail) => write!(f, "contenu inattendu : {detail}"),
            Self::Io(e) => write!(f, "erreur I/O: {e}"),
        }
    }
}

/// Story 31-1a (#503, AC8) — restaure un fichier du dossier des documents
/// depuis `source` (l'entrée `files/<storage_path>` d'une sauvegarde), **en
/// flux** : la source est copiée dans le temporaire à travers
/// `take(byte_size + 1)` et un `Sha256`, puis taille et empreinte sont
/// comparées **avant** le renommage — jamais le fichier entier en mémoire.
///
/// Un fichier de même nom déjà présent et intact est laissé
/// ([`RestoreOutcome::AlreadyIntact`]) ; présent mais altéré, il est remplacé
/// atomiquement. Crée le dossier s'il manque. Le dossier lui-même n'est **pas**
/// synchronisé ici : l'appelant le fait une fois, après le dernier fichier.
pub(crate) fn restore_document(
    documents_dir: &Path,
    storage_path: &str,
    source: impl Read,
    byte_size: u64,
    expected_sha256: &str,
) -> Result<RestoreOutcome, RestoreDocumentError> {
    if !is_safe_storage_path(storage_path) {
        return Err(RestoreDocumentError::InvalidPath);
    }
    let present = match open_document(documents_dir, storage_path) {
        Ok(f) => {
            if matches!(sha256_of(f), Ok((sha, _)) if sha == expected_sha256) {
                return Ok(RestoreOutcome::AlreadyIntact);
            }
            true
        }
        Err(_) => false,
    };
    let ecrit = if present {
        RestoreOutcome::Replaced
    } else {
        RestoreOutcome::Written
    };
    std::fs::create_dir_all(documents_dir)?;
    write_atomically(documents_dir, storage_path, expected_sha256, |f| {
        let mut hasher = Sha256::new();
        let mut borne = source.take(byte_size.saturating_add(1));
        let mut buf = vec![0u8; 64 * 1024];
        let mut total = 0u64;
        loop {
            let n = borne.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            f.write_all(&buf[..n])?;
            total += n as u64;
        }
        if total != byte_size {
            return Err(RestoreDocumentError::ContentMismatch(format!(
                "{total} octets lus, {byte_size} déclarés"
            )));
        }
        if format!("{:x}", hasher.finalize()) != expected_sha256 {
            return Err(RestoreDocumentError::ContentMismatch(
                "empreinte SHA-256 différente".into(),
            ));
        }
        Ok(ecrit)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un répertoire temporaire propre au test (#1111) : unique par exécution,
    /// effacé à la chute du [`tempfile::TempDir`]. Le sous-chemin `docs`
    /// n'existe pas encore : `store_document` le crée.
    fn temp_dir() -> (tempfile::TempDir, std::path::PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let docs = tmp.path().join("docs");
        (tmp, docs)
    }

    /// Story 41-1 (AC3, M1) — la réponse de téléchargement pose le type,
    /// `attachment` (nom accentué RFC 5987) et `nosniff`.
    #[test]
    fn document_response_pose_les_en_tetes() {
        let resp = document_response(
            b"%PDF-1.4 x".to_vec(),
            "application/pdf",
            "Re\u{e7}u \u{e9}t\u{e9}.pdf",
        );
        let h = resp.headers();
        assert_eq!(h.get("content-type").unwrap(), "application/pdf");
        assert_eq!(h.get("x-content-type-options").unwrap(), "nosniff");
        let cd = h.get("content-disposition").unwrap().to_str().unwrap();
        assert!(cd.starts_with("attachment;"), "{cd}");
        assert!(
            cd.contains("filename*=UTF-8''Re%C3%A7u%20%C3%A9t%C3%A9.pdf"),
            "{cd}"
        );
    }

    /// Story 41-1 (AC7) — la synchronisation d'un dossier absent rend une erreur
    /// sans paniquer.
    #[test]
    fn sync_documents_dir_absent_rend_une_erreur() {
        let (_tmp, dossier) = temp_dir();
        let dir = dossier.join("inexistant");
        assert!(sync_documents_dir(&dir).is_err());
    }

    /// Story 41-1 (AC7) — l'archivage synchronise le dossier, une fois, le
    /// fichier déjà écrit ; et `store_document` fournit la synchronisation réelle
    /// (lu à la source : son effet ne s'observe pas).
    #[test]
    fn store_document_synchronise_le_dossier() {
        let (_tmp, dir) = temp_dir();
        let vus = std::cell::RefCell::new(Vec::new());
        store_document_avec(&dir, b"octets", "pdf", "a.pdf", "application/pdf", |d| {
            let fichiers = std::fs::read_dir(d).unwrap().count();
            vus.borrow_mut().push((d.to_path_buf(), fichiers));
        })
        .expect("archivé");
        assert_eq!(vus.into_inner(), vec![(dir, 1)]);

        let corps = include_str!("document_storage.rs")
            .split("pub fn store_document(")
            .nth(1)
            .and_then(|s| s.split("\n}\n").next())
            .expect("assertion de montage : le corps de store_document");
        assert!(
            corps.contains("sync_documents_dir_ou_journalise,"),
            "{corps}"
        );
    }

    #[test]
    fn store_then_read_roundtrip() {
        let (_tmp, dir) = temp_dir();
        let bytes = b"%PDF-1.4 fake content";
        let meta = store_document(&dir, bytes, "pdf", "facture.pdf", "application/pdf").unwrap();

        // Nommage = {sha256}.pdf, pas le nom d'origine.
        assert!(meta.storage_path.ends_with(".pdf"));
        assert_eq!(meta.storage_path.len(), 64 + 4); // 64 hex + ".pdf"
        assert_eq!(meta.original_filename, "facture.pdf");
        assert_eq!(meta.byte_size, bytes.len() as i64);
        assert_eq!(meta.sha256.len(), 64);

        let read = read_document(&dir, &meta.storage_path).unwrap();
        assert_eq!(read, bytes);
    }

    #[test]
    fn same_content_yields_same_path() {
        let (_tmp, dir) = temp_dir();
        let a = store_document(&dir, b"abc", "png", "a.png", "image/png").unwrap();
        let b = store_document(&dir, b"abc", "png", "b.png", "image/png").unwrap();
        assert_eq!(a.storage_path, b.storage_path);
        assert_eq!(a.sha256, b.sha256);
    }

    #[test]
    fn read_missing_file_yields_not_found() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let err = read_document(dir, "deadbeef.pdf").unwrap_err();
        assert!(matches!(err, ReadDocumentError::NotFound));
    }

    #[test]
    fn read_rejects_traversal() {
        let (_tmp, dir) = temp_dir();
        assert!(matches!(
            read_document(&dir, "../etc/passwd"),
            Err(ReadDocumentError::InvalidPath)
        ));
        assert!(matches!(
            read_document(&dir, "sub/file.pdf"),
            Err(ReadDocumentError::InvalidPath)
        ));
    }

    #[test]
    fn store_rejects_unsafe_ext() {
        let (_tmp, dir) = temp_dir();
        assert!(store_document(&dir, b"x", "../p", "x", "x").is_err());
        assert!(store_document(&dir, b"x", "", "x", "x").is_err());
    }

    #[test]
    fn store_rejects_empty_content() {
        let (_tmp, dir) = temp_dir();
        let err = store_document(&dir, b"", "pdf", "vide.pdf", "application/pdf").unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }

    #[test]
    fn mime_for_ext_maps_known() {
        assert_eq!(mime_for_ext("pdf"), "application/pdf");
        assert_eq!(mime_for_ext("PNG"), "image/png");
        assert_eq!(mime_for_ext("jpeg"), "image/jpeg");
        assert_eq!(mime_for_ext("xml"), "application/xml");
        assert_eq!(mime_for_ext("xyz"), "application/octet-stream");
    }

    // =======================================================================
    // Story 84-6a (AC-3, AC-12) — type reconnu aux octets, XML bien formé
    // =======================================================================

    /// AC-12 a — la règle des octets de tête : PDF, PNG, JPEG ; le nom n'y est
    /// pour rien (la fonction ne le reçoit pas).
    #[test]
    fn detect_content_kind_par_les_octets_de_tete() {
        assert_eq!(detect_content_kind(b"%PDF-1.7\n..."), ContentKind::Pdf);
        assert_eq!(
            detect_content_kind(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1]),
            ContentKind::Png
        );
        assert_eq!(
            detect_content_kind(&[0xFF, 0xD8, 0xFF, 0xE0]),
            ContentKind::Jpeg
        );
        assert_eq!(detect_content_kind(b"<a>texte</a>"), ContentKind::Xml);
        // Revue P1, L4 : les signatures seules ne lisent pas le XML.
        assert_eq!(detect_signature(b"<a>texte</a>"), ContentKind::Unknown);
        assert_eq!(detect_signature(b"%PDF-1.7"), ContentKind::Pdf);
        assert_eq!(detect_content_kind(b"texte brut"), ContentKind::Unknown);
        assert_eq!(detect_content_kind(b""), ContentKind::Unknown);
        assert_eq!(ContentKind::Jpeg.ext(), Some("jpg"));
        assert_eq!(ContentKind::Xml.mime(), "application/xml");
        assert_eq!(ContentKind::Unknown.ext(), None);
        assert_eq!(ContentKind::Unknown.as_str(), "unknown");
    }

    /// AC-3 — ce qui est un XML bien formé.
    #[test]
    fn xml_bien_forme_accepte() {
        for xml in [
            &b"<racine/>"[..],
            b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<r a=\"x &amp; y\">t &lt; u &#233; &#x41;</r>\n",
            b"\xEF\xBB\xBF<?xml version=\"1.0\"?><r><![CDATA[<pas une balise>]]></r>",
            b"\n  <r><!-- commentaire --><e/><?pi donnee?></r>  \n",
        ] {
            assert!(xml_bien_forme(xml), "{}", String::from_utf8_lossy(xml));
        }
    }

    /// AC-3, mutation 7 — ce qui ne l'est pas : entité non définie (dans un
    /// texte et dans un attribut), `DOCTYPE`, balise non fermée ou mal fermée,
    /// deux racines, texte hors de la racine, UTF-8 invalide, déclaration
    /// tardive.
    #[test]
    fn xml_bien_forme_refuse() {
        for xml in [
            &b"<r>&inconnue;</r>"[..],
            b"<r a=\"&inconnue;\"/>",
            b"<r>&amp</r>",
            b"<!DOCTYPE r [<!ENTITY e \"x\">]><r>&e;</r>",
            b"<!DOCTYPE r><r/>",
            b"<r><e></r>",
            b"<r>",
            b"<r></s>",
            b"</r>",
            b"<r/><s/>",
            b"<r/>texte",
            b"texte<r/>",
            b"<r>\xFF</r>",
            b"<r/><?xml version=\"1.0\"?>",
            // Revue P1, L1 : un blanc avant la déclaration.
            b"\n<?xml version=\"1.0\"?><r/>",
            b"",
        ] {
            assert!(!xml_bien_forme(xml), "{}", String::from_utf8_lossy(xml));
        }
    }

    /// AC-12 b — l'en-tête partagé : repli ASCII et `filename*` RFC 5987.
    #[test]
    fn content_disposition_nom_accentue() {
        assert_eq!(
            content_disposition("Reçu été.pdf"),
            "attachment; filename=\"Reu t.pdf\"; filename*=UTF-8''Re%C3%A7u%20%C3%A9t%C3%A9.pdf"
        );
        assert_eq!(
            content_disposition("éè"),
            "attachment; filename=\"source-document\"; filename*=UTF-8''%C3%A9%C3%A8"
        );
    }

    /// Story 120-7a (#2284) — un nom enregistré avant la règle garde ses
    /// caractères de sens d'écriture en base : aucune des deux formes de
    /// l'en-tête ne les porte ; un nom qui n'a que des invisibles prend le repli.
    #[test]
    fn content_disposition_retire_le_sens_d_ecriture() {
        assert_eq!(
            content_disposition("facture\u{202E}fdp.exe"),
            "attachment; filename=\"facturefdp.exe\"; filename*=UTF-8''facturefdp.exe"
        );
        assert_eq!(
            content_disposition("\u{202E}\u{200B}"),
            "attachment; filename=\"source-document\"; filename*=UTF-8''source-document"
        );
    }

    /// AC3 — le nom : contrôles retirés, 255 octets au plus, extension gardée,
    /// coupé entre deux caractères, repli. Tue M4 (`truncate_bytes` sur le nom
    /// entier).
    #[test]
    fn le_nom_garde_son_extension_et_ne_depasse_pas_255_octets() {
        assert_eq!(nom_de_la_piece(Some("re\u{7}çu\n.pdf"), "pdf"), "reçu.pdf");
        assert_eq!(nom_de_la_piece(Some("  reçu.pdf  "), "pdf"), "reçu.pdf");
        assert_eq!(nom_de_la_piece(None, "bin"), "piece.bin");
        for vide in [
            "",
            "   ",
            "\t\t",
            "\u{1}\u{2}",
            " \u{a0}\t",
            "\u{200B}",
            ".",
            " .. ",
        ] {
            assert_eq!(nom_de_la_piece(Some(vide), "png"), "piece.png", "{vide:?}");
        }

        // Rien que l'extension.
        assert_eq!(nom_de_la_piece(Some("\u{200B}.pdf"), "pdf"), "piece.pdf");
        assert_eq!(nom_de_la_piece(Some("  .pdf"), "bin"), "piece.pdf");

        // Sens d'écriture et invisibles : le nom affiché dit la vraie extension.
        assert_eq!(
            nom_de_la_piece(Some("facture\u{202E}fdp\u{2066}.\u{200B}exe"), "bin"),
            "facturefdp.exe"
        );

        // Séparateurs de chemin : le nom n'en porte aucun, où qu'ils soient.
        for (brut, attendu) in [
            ("../dossier/reçu.pdf", ".._dossier_reçu.pdf"),
            (r"C:\scans\reçu.pdf", "C:_scans_reçu.pdf"),
            ("reçu.pdf/", "reçu.pdf_"),
            ("/", "piece.pdf"),
            (r"\\", "piece.pdf"),
            ("../", "piece.pdf"),
        ] {
            assert_eq!(nom_de_la_piece(Some(brut), "pdf"), attendu, "{brut:?}");
        }

        // 300 octets accentués : 148 « é » (296 octets) et « .pdf ».
        let long = format!("{}.pdf", "é".repeat(148));
        assert_eq!(long.len(), 300);
        let coupe = nom_de_la_piece(Some(&long), "pdf");
        // 251 octets restent au nom : 125 « é », coupés entre deux caractères.
        assert_eq!(coupe, format!("{}.pdf", "é".repeat(125)));

        // Ce qui suit le point dépasse 16 octets : pas une extension.
        let sans = format!("a.{}", "b".repeat(300));
        let coupe = nom_de_la_piece(Some(&sans), "bin");
        assert_eq!(coupe, format!("a.{}", "b".repeat(253)));
        assert_eq!(coupe.len(), FILENAME_MAX_BYTES);

        // Les deux côtés de la borne de 16 octets.
        let seize = format!("{}.{}", "n".repeat(300), "x".repeat(16));
        assert!(nom_de_la_piece(Some(&seize), "bin").ends_with(&format!(".{}", "x".repeat(16))));
        let dix_sept = format!("{}.{}", "n".repeat(300), "x".repeat(17));
        assert_eq!(nom_de_la_piece(Some(&dix_sept), "bin"), "n".repeat(255));

        // À la borne, le nom reste entier.
        let juste = format!("{}.pdf", "n".repeat(251));
        assert_eq!(nom_de_la_piece(Some(&juste), "pdf"), juste);
    }

    /// L'extension du type s'ajoute quand elle manque, et seulement alors.
    #[test]
    fn nom_selon_le_type_complete_l_extension() {
        for (nom, ext, attendu) in [
            ("quittance.txt", "pdf", "quittance.txt.pdf"),
            ("Décompte.PDF", "pdf", "Décompte.PDF"),
            ("scan.jpeg", "jpg", "scan.jpeg"),
            ("scan.JPG", "jpg", "scan.JPG"),
            ("scan.jpeg", "png", "scan.jpeg.png"),
            ("quittance", "pdf", "quittance.pdf"),
            ("quittance.", "pdf", "quittance.pdf"),
            ("quittance. ", "pdf", "quittance.pdf"),
            ("quittance.2026", "pdf", "quittance.2026.pdf"),
            ("x.pdf.", "pdf", "x.pdf"),
            ("pdf", "pdf", "pdf.pdf"),
            (". .", "pdf", "piece.pdf"),
            (".pdf.", "pdf", "piece.pdf"),
            ("", "xml", "piece.xml"),
        ] {
            assert_eq!(nom_selon_le_type(nom, ext), attendu, "{nom:?}");
            let recu = nom_de_la_piece(Some(nom), ext);
            assert_eq!(nom_selon_le_type(&recu, ext), attendu, "{nom:?} reçu");
        }
        // 255 octets au plus, l'extension du type toujours entière.
        for long in [
            "n".repeat(255),
            format!("{}.txt", "n".repeat(251)),
            format!("a.{}", "b".repeat(253)),
        ] {
            let nom = nom_selon_le_type(&long, "pdf");
            assert_eq!(nom, format!("{}.pdf", &long[..251]));
        }
    }

    #[test]
    fn nom_de_la_piece_enregistree_suit_son_type_mime() {
        for (nom, mime, attendu) in [
            ("a.txt", "application/pdf", "a.txt.pdf"),
            ("a.txt", "image/png", "a.txt.png"),
            ("a.txt", "image/jpeg", "a.txt.jpg"),
            ("a.txt", "application/xml", "a.txt.xml"),
            ("a.txt", "application/octet-stream", "a.txt"),
            ("\u{200B}", "text/plain", "piece"),
            ("x.pdf\u{200B}", "application/pdf", "x.pdf"),
        ] {
            assert_eq!(nom_de_la_piece_enregistree(nom, mime), attendu, "{nom:?}");
        }
    }

    /// Story 120-7a (#2284) — sans repli : `None` quand rien ne se lit ; un nom
    /// ordinaire, accents, espaces et ponctuation compris, ne change pas.
    #[test]
    fn nettoyer_le_nom_rend_none_ou_le_nom_lisible() {
        for vide in ["", "  ", "\u{200B}", "\u{202E}.\u{2066}", "..", "/", r".\/"] {
            assert_eq!(nettoyer_le_nom(vide), None, "{vide:?}");
        }
        for nom in [
            "Relevé n° 12 — été (2).xml",
            "« a » 日本.png",
            "\u{05D0}\u{05D1} 12.pdf",
            "camt053_2026-01-31.XML",
        ] {
            assert_eq!(nettoyer_le_nom(nom).as_deref(), Some(nom));
        }
        // Tous les contrôles de direction, un à un.
        for c in "\u{061C}\u{200E}\u{200F}\u{202A}\u{202B}\u{202C}\u{202D}\u{202E}\u{2066}\u{2067}\u{2068}\u{2069}"
            .chars()
        {
            assert_eq!(
                nettoyer_le_nom(&format!("a{c}fdp.exe")).as_deref(),
                Some("afdp.exe"),
                "{c:?}"
            );
        }
        // Une extension seule reste telle : `piece` ne la précède que chez l'appelant.
        assert_eq!(nettoyer_le_nom(".pdf").as_deref(), Some(".pdf"));
        let long = format!("{}.xml", "n".repeat(300));
        assert_eq!(
            nettoyer_le_nom(&long),
            Some(format!("{}.xml", "n".repeat(251)))
        );
    }

    // =======================================================================
    // Story 31-1a (#503) — lecture et restauration pour la sauvegarde
    // =======================================================================

    fn sha(bytes: &[u8]) -> String {
        format!("{:x}", Sha256::digest(bytes))
    }

    /// Les fichiers du dossier (temporaires compris).
    fn contenu_du_dossier(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        v.sort();
        v
    }

    /// AC3 (M-a12) — `open_document` refuse tout nom qui n'est pas simple,
    /// **sans toucher au disque** : le dossier passé n'existe même pas, et
    /// `/etc/hostname` existe sur le poste.
    #[test]
    fn open_document_refuse_les_chemins_hors_forme() {
        let absent = Path::new("/nonexistent-kesh-31-1a");
        for chemin in ["../x", "/etc/hostname", "a/b", ""] {
            assert!(
                matches!(
                    open_document(absent, chemin),
                    Err(ReadDocumentError::InvalidPath)
                ),
                "{chemin:?} doit être refusé"
            );
        }
        assert!(matches!(
            open_document(absent, "abc.pdf"),
            Err(ReadDocumentError::NotFound)
        ));
    }

    /// AC8 — restauration en flux : écrit, puis laisse un fichier intact.
    #[test]
    fn restore_document_ecrit_puis_laisse_l_intact() {
        let dir = tempfile::tempdir().unwrap();
        let docs = dir.path().join("docs");
        let contenu = b"piece restauree";
        let nom = format!("{}.pdf", sha(contenu));
        let issue = restore_document(
            &docs,
            &nom,
            &contenu[..],
            contenu.len() as u64,
            &sha(contenu),
        )
        .unwrap();
        assert_eq!(issue, RestoreOutcome::Written);
        assert_eq!(std::fs::read(docs.join(&nom)).unwrap(), contenu);
        let issue = restore_document(
            &docs,
            &nom,
            &contenu[..],
            contenu.len() as u64,
            &sha(contenu),
        )
        .unwrap();
        assert_eq!(issue, RestoreOutcome::AlreadyIntact);
        assert_eq!(contenu_du_dossier(&docs), vec![nom]);
    }

    /// AC8 — un fichier présent mais altéré est remplacé.
    #[test]
    fn restore_document_remplace_un_fichier_altere() {
        let dir = tempfile::tempdir().unwrap();
        let contenu = b"bonne version";
        let nom = format!("{}.pdf", sha(contenu));
        std::fs::write(dir.path().join(&nom), b"version alteree").unwrap();
        let issue = restore_document(
            dir.path(),
            &nom,
            &contenu[..],
            contenu.len() as u64,
            &sha(contenu),
        )
        .unwrap();
        assert_eq!(issue, RestoreOutcome::Replaced);
        assert_eq!(std::fs::read(dir.path().join(&nom)).unwrap(), contenu);
    }

    /// AC8 — une source plus longue que sa taille déclarée (lecture bornée à
    /// `byte_size + 1`), plus courte, ou d'une autre empreinte : rien n'est
    /// renommé, aucun temporaire ne reste.
    #[test]
    fn restore_document_refuse_un_contenu_inattendu() {
        let dir = tempfile::tempdir().unwrap();
        let contenu = b"contenu declare";
        let nom = format!("{}.pdf", sha(contenu));
        for (source, taille) in [
            (&b"contenu declare et davantage"[..], contenu.len() as u64),
            (&b"contenu"[..], contenu.len() as u64),
            (&b"autre contenu!!"[..], contenu.len() as u64),
        ] {
            let err = restore_document(dir.path(), &nom, source, taille, &sha(contenu))
                .expect_err("contenu inattendu");
            assert!(
                matches!(err, RestoreDocumentError::ContentMismatch(_)),
                "{err}"
            );
        }
        assert!(contenu_du_dossier(dir.path()).is_empty());
        assert!(matches!(
            restore_document(dir.path(), "../x.pdf", &b"x"[..], 1, &sha(b"x")),
            Err(RestoreDocumentError::InvalidPath)
        ));
    }

    /// AC8 — un dossier des documents non inscriptible (ici, un fichier) rend
    /// une erreur d'entrée-sortie.
    #[test]
    fn restore_document_dossier_inutilisable() {
        let fichier = tempfile::NamedTempFile::new().unwrap();
        let contenu = b"x";
        let nom = format!("{}.pdf", sha(contenu));
        assert!(matches!(
            restore_document(fichier.path(), &nom, &contenu[..], 1, &sha(contenu)),
            Err(RestoreDocumentError::Io(_))
        ));
    }

    /// AC9 — `document_is_intact` : présent et intact seulement.
    #[test]
    fn document_is_intact_distingue_les_cas() {
        let dir = tempfile::tempdir().unwrap();
        let contenu = b"intact";
        let nom = format!("{}.pdf", sha(contenu));
        assert!(!document_is_intact(dir.path(), &nom, &sha(contenu)));
        std::fs::write(dir.path().join(&nom), contenu).unwrap();
        assert!(document_is_intact(dir.path(), &nom, &sha(contenu)));
        assert!(!document_is_intact(dir.path(), &nom, &sha(b"autre")));
        assert!(!document_is_intact(dir.path(), "../x.pdf", &sha(contenu)));
    }

    /// Fichiers `.rs` d'un dossier, récursivement.
    fn sources_rust(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for entree in std::fs::read_dir(dir).unwrap() {
            let p = entree.unwrap().path();
            if p.is_dir() {
                sources_rust(&p, out);
            } else if p.extension().is_some_and(|e| e == "rs") {
                out.push(p);
            }
        }
    }

    /// Story 120-7c — seules les erreurs « non pris en charge » sont tolérées.
    #[test]
    fn synchronisation_non_prise_en_charge_classe_les_erreurs() {
        use std::io::{Error, ErrorKind};
        for (nom, code, attendu) in [
            ("EINVAL", 22, true),
            ("EOPNOTSUPP", 95, true),
            ("ENOSYS", 38, true),
            ("EIO", 5, false),
            ("ENOSPC", 28, false),
            ("EACCES", 13, false),
            ("ENOENT", 2, false),
            ("EROFS", 30, false),
        ] {
            assert_eq!(
                synchronisation_non_prise_en_charge(&Error::from_raw_os_error(code)),
                attendu,
                "{nom}"
            );
        }
        // Sans numéro du système, rien ne prouve l'absence de prise en charge.
        assert!(!synchronisation_non_prise_en_charge(&Error::from(
            ErrorKind::Unsupported
        )));
    }

    /// AC2 — inventaire clos des **écrivains** du dossier des documents : dans
    /// le code de production de tous les crates (`src/`, avant la première
    /// ligne `#[cfg(test)]`, lignes `//` écartées), les appelants de
    /// `store_document(` (ou `store_document_synchronise(`), ou de `ecrire_le_fichier(` qui l'enveloppe pour les pièces
    /// d'une écriture et le PDF d'origine d'une facture, sont exactement `inbox_import.rs`, depuis la Story 115-1
    /// `routes/invoice_original_pdf.rs`, `routes/issued_invoice_pdf.rs`, depuis la Story 84-6a
    /// `routes/vat_return_documents.rs` et, depuis la Story 41-4a,
    /// `routes/journal_entry_documents.rs`. Un appelant neuf écrit une pièce que la
    /// sauvegarde doit connaître : mettre à jour l'AC1 de la Story 31-1 (la
    /// lecture des fichiers référencés, `kesh_db::backup`), puis cette liste.
    #[test]
    fn appelants_de_store_document_inventaire_clos() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut fichiers = Vec::new();
        for c in std::fs::read_dir(crates).unwrap() {
            let src = c.unwrap().path().join("src");
            if src.is_dir() {
                sources_rust(&src, &mut fichiers);
            }
        }
        assert!(
            fichiers.len() > 50,
            "assertion de montage : les sources des crates doivent être trouvées"
        );
        // `\b` : `restore_document(` n'est pas un appel de `store_document(`.
        let appel =
            regex::Regex::new(r"\b(store_document(_synchronise)?|ecrire_le_fichier)\(").unwrap();
        let mut appelants: Vec<String> = Vec::new();
        for f in fichiers {
            let texte = std::fs::read_to_string(&f).unwrap();
            let appelle = texte
                .lines()
                .take_while(|l| l.trim() != "#[cfg(test)]")
                .filter(|l| !l.trim_start().starts_with("//"))
                .any(|l| appel.is_match(l) && !l.contains("fn "));
            if appelle {
                let rel = f
                    .strip_prefix(crates)
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                appelants.push(rel);
            }
        }
        appelants.sort();
        assert_eq!(
            appelants,
            vec![
                "kesh-api/src/inbox_import.rs".to_string(),
                // Story 115-1 — le PDF d'origine d'une facture, lu par la
                // sauvegarde comme le PDF figé (`invoices.pdf_storage_path`).
                "kesh-api/src/routes/invoice_original_pdf.rs".to_string(),
                "kesh-api/src/routes/issued_invoice_pdf.rs".to_string(),
                // Story 41-4a — les pièces jointes à une écriture, lues par la
                // sauvegarde (`journal_entry_documents.storage_path`, 41-3).
                "kesh-api/src/routes/journal_entry_documents.rs".to_string(),
                // Story 84-6a — les pièces d'un décompte de TVA déposé, lues par la
                // sauvegarde (`vat_return_documents.storage_path`, 84-1, C-1-23).
                "kesh-api/src/routes/vat_return_documents.rs".to_string(),
            ],
            "écrivain neuf du dossier des documents : mettre à jour la lecture des \
             fichiers référencés (Story 31-1a, AC1 — kesh_db::backup), puis cette liste"
        );
    }

    /// Hors du fil asynchrone : `store_document` attend le disque (`fsync`). Lu à
    /// la source, l'effet ne s'observant pas : dans `src/`, chaque appel, écrit
    /// avec ou sans son module, est **dans** les parenthèses d'un
    /// `spawn_blocking(`. Les deux écrivains qui restent à corriger sont nommés ;
    /// le jour où ils le sont, cette liste le dit.
    #[test]
    fn les_routes_ecrivent_hors_du_fil_asynchrone() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut fichiers = Vec::new();
        sources_rust(&src, &mut fichiers);
        let appel = regex::Regex::new(r"\bstore_document(_synchronise)?\(").unwrap();
        let mut vus: Vec<(String, bool)> = Vec::new();
        for f in fichiers {
            let texte = std::fs::read_to_string(&f).unwrap();
            let production: String = texte
                .lines()
                .take_while(|l| l.trim() != "#[cfg(test)]")
                .filter(|l| !l.trim_start().starts_with("//"))
                .map(|l| format!("{l}\n"))
                .collect();
            for m in appel.find_iter(&production) {
                let avant = &production[..m.start()];
                if avant.ends_with("fn ") {
                    continue;
                }
                let hors_du_fil = avant.rsplit_once("spawn_blocking(").is_some_and(|(_, d)| {
                    let mut ouvertes = 1;
                    d.chars().all(|c| {
                        ouvertes += i32::from(c == '(') - i32::from(c == ')');
                        ouvertes > 0
                    })
                });
                let nom = f.strip_prefix(&src).unwrap().to_string_lossy();
                vus.push((nom.into_owned(), hors_du_fil));
            }
        }
        vus.sort();
        let vus: Vec<_> = vus.iter().map(|(n, h)| (n.as_str(), *h)).collect();
        assert_eq!(
            vus,
            [
                ("inbox_import.rs", false),
                ("routes/issued_invoice_pdf.rs", true),
                ("routes/journal_entry_documents.rs", true),
                ("routes/vat_return_documents.rs", false),
            ],
            "appels de `store_document`, et s'ils sont hors du fil asynchrone"
        );
    }
}
