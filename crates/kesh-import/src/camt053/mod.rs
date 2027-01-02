//! Parseur CAMT.053 ISO 20022 (versions `.04` et `.08`).
//!
//! Le point d'entrée [`parse`] détecte la version via le namespace racine
//! `<Document>` et délègue à [`v04::parse`] ou [`v08::parse`]. Les deux
//! versions partagent la même logique de parsing (les sous-modules sont
//! des wrappers minces autour de [`parse_with_version`]) — le delta v04 → v08
//! au niveau des tags effectivement extraits par le parseur Kesh est
//! limité au wrapping `<Pty>` autour de `<Cdtr>` / `<Dbtr>` dans
//! `<RltdPties>`, pris en charge par le matching de chemin.
//!
//! La stratégie est pull-based : `quick_xml::NsReader` produit un flux
//! d'événements `Start` / `Text` / `End` que le parseur consomme en
//! maintenant une pile de chemin (`path: Vec<String>`) et des builders
//! pour les éléments composites (`<Stmt>`, `<Bal>`, `<Ntry>`, `<TxDtls>`).
//! Les builders sont initialisés sur l'`Event::Start` de leur tag
//! d'ancrage et finalisés sur l'`Event::End` correspondant ; les
//! événements `Text` sont dispatchés au builder actif selon le contexte
//! (bal, ntry, tx-dtls ou stmt).
//!
//! Les types autonomes [`crate::types::ImportedStatement`] et
//! [`crate::types::ImportedTransaction`] ne portent **pas** les clés
//! étrangères (`bank_account_id`, `import_id`, `company_id`) — celles-ci
//! sont injectées par `kesh-core::bank_imports::from_imported`. Le
//! parseur reste ainsi publiable indépendamment (décision archi #7).

pub mod v04;
pub mod v08;

use std::str::FromStr;

use chrono::NaiveDate;
use quick_xml::NsReader;
use quick_xml::events::{BytesStart, Event};
use quick_xml::name::{Namespace, ResolveResult};
use rust_decimal::{Decimal, RoundingStrategy};

use crate::csv::state::{SetAsideRow, SetAsideRows, not_done, shown_state};
use crate::error::CamtError;
use crate::types::{ImportedStatement, ImportedTransaction, SourceFormat};

/// Namespace XML de la version `camt.053.001.04`.
pub const NS_V04: &str = "urn:iso:std:iso:20022:tech:xsd:camt.053.001.04";

/// Namespace XML de la version `camt.053.001.08`.
pub const NS_V08: &str = "urn:iso:std:iso:20022:tech:xsd:camt.053.001.08";

/// Le nombre de lignes qu'un fichier compte au plus, tous relevés réunis. Chaque détail
/// (`<TxDtls>`) d'une écriture est une ligne, une écriture sans détail aussi, qu'elle
/// soit comptabilisée ou non.
pub const MAX_CAMT_LINES: usize = 20_000;

/// Parse un document CAMT.053 et retourne tous les `<Stmt>` qu'il contient.
///
/// La version (v04 ou v08) est détectée à partir du namespace racine du
/// tag `<Document>`, indépendamment du préfixe utilisé (forme par défaut
/// `<Document xmlns="...">` ou préfixée `<ns:Document xmlns:ns="...">`).
///
/// # Erreurs
///
/// - [`CamtError::MalformedXml`] : XML invalide ou tronqué.
/// - [`CamtError::UnsupportedVersion`] : namespace `<Document>` autre que
///   `camt.053.001.04` ou `camt.053.001.08`.
/// - [`CamtError::MissingRequiredField`] : un champ requis pour construire
///   un `ImportedStatement` ou une `ImportedTransaction` est absent.
/// - [`CamtError::InvalidAmount`] / [`CamtError::InvalidDate`] : valeur
///   non parseable dans un `<Amt>` ou un élément date.
/// - [`CamtError::TooManyLines`] : plus de [`MAX_CAMT_LINES`] lignes ; la lecture
///   s'arrête à la première de trop.
///
/// # Texte d'un élément (depuis la 0.17.4, #819)
///
/// Le texte d'un élément se lit **en entier** : les références d'entité
/// prédéfinies (`&amp;`, `&lt;`…), les références de caractère (`&#xE9;`,
/// `&#233;`) et les sections CDATA s'ajoutent au texte qui les entoure, blancs
/// intérieurs compris ; seuls les blancs extérieurs tombent. Une référence
/// d'entité inconnue rend [`CamtError::MalformedXml`]. Un commentaire ou une
/// instruction de traitement coupe le texte comme avant (le dernier morceau
/// l'emporte).
pub fn parse(xml: &[u8]) -> Result<Vec<ImportedStatement>, CamtError> {
    let mut reader = reader_for(xml, TextMode::Joined);
    match detect_version(&mut reader)? {
        Version::V04 => v04::parse(&mut reader),
        Version::V08 => v08::parse(&mut reader),
    }
}

/// Lecture **héritée** de la 0.17.3 — réservée à Kesh, hors de l'API publique
/// du crate.
///
/// Elle lit un document exactement comme le lisait la 0.17.3 : le texte d'un
/// élément est distribué morceau par morceau (le dernier l'emporte), les
/// références d'entité et les sections CDATA sont ignorées. `kesh-api` s'en sert
/// pour recalculer la clé de doublon qu'une ligne déjà importée porte en base
/// (#819) ; elle ne doit servir à rien d'autre. Même détection de version et
/// mêmes erreurs que [`parse`], sauf l'entité inconnue, ignorée. Les lignes et
/// leurs montants suivent la lecture corrigée ([`montants_des_details`]) : sans les
/// mêmes lignes des deux côtés, `kesh-api` refuserait le relevé. **Aucune borne
/// d'année** : une borne sur les dates reçues se pose à la lecture corrigée, sans
/// quoi un relevé que lisait la 0.17.3 serait refusé à tort (33-2, C-e332-22).
#[doc(hidden)]
pub fn parse_legacy_0173(xml: &[u8]) -> Result<Vec<ImportedStatement>, CamtError> {
    let mut reader = reader_for(xml, TextMode::Legacy0173);
    let version = match detect_version(&mut reader)? {
        Version::V04 => "001.04",
        Version::V08 => "001.08",
    };
    let lus = parse_with_version(&mut reader, version, TextMode::Legacy0173, false)?;
    Ok(releves(lus))
}

/// Par relevé, puis par ligne que rend [`parse`] : les lignes que la 0.33.0 en
/// enregistrait, réservées à Kesh comme [`parse_legacy_0173`].
///
/// Jusqu'à la 0.33.0, un détail entrait avec son montant d'origine, en devise
/// étrangère ou hors frais, et un groupe sans montant par détail autant de fois que
/// de détails, au total. `kesh-api` reconnaît ainsi une ligne déjà importée dont le
/// montant ou le découpage a changé. Chaque ligne a une ou deux **lectures** : celle
/// du texte entier, puis, si elle diffère, celle de la 0.17.3. Une écriture sans
/// détail, que rien n'a changée, n'en a pas.
#[doc(hidden)]
pub fn lignes_de_la_0330(xml: &[u8]) -> Result<Vec<Vec<LecturesAnciennes>>, CamtError> {
    let lire = |mode| {
        let mut reader = reader_for(xml, mode);
        let version = match detect_version(&mut reader)? {
            Version::V04 => "001.04",
            Version::V08 => "001.08",
        };
        let lus = parse_with_version(&mut reader, version, mode, true)?;
        let lignes = lus.into_iter().map(|(_, lignes)| lignes);
        Ok::<Vec<_>, CamtError>(lignes.collect())
    };
    let heritee = lire(TextMode::Legacy0173).unwrap_or_default();
    let releves = lire(TextMode::Joined)?.into_iter().enumerate();
    Ok(releves
        .map(|(s, lignes)| {
            // Deux lectures qui n'ont pas les mêmes lignes ne se comparent pas.
            let autres = heritee.get(s).filter(|l| l.len() == lignes.len());
            let avec_l_autre = |(i, ligne): (usize, LigneDAutrefois)| {
                let autre = autres.map(|l| &l[i].0).filter(|l| **l != ligne.0).cloned();
                let lectures = [Some(ligne.0), autre].into_iter().flatten();
                LecturesAnciennes {
                    lectures: lectures.filter(|l| !l.is_empty()).collect(),
                    groupe: ligne.1,
                }
            };
            lignes.into_iter().enumerate().map(avec_l_autre).collect()
        })
        .collect())
}

/// Ce que les versions antérieures enregistraient d'une ligne.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub struct LecturesAnciennes {
    /// Chaque lecture, les lignes qu'elle donnait.
    pub lectures: Vec<Vec<ImportedTransaction>>,
    pub groupe: Groupe,
}

/// La ligne est-elle un groupe réduit au montant de l'écriture ? Ses champs ne portent
/// alors plus les références de ses détails : seul son libellé les cite.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Groupe {
    #[default]
    Non,
    /// Le libellé cite tous les détails.
    Entier,
    /// Des détails n'y sont pas, ou pas en entier : il est coupé, ou ils n'ont pas de texte.
    Coupe,
}

/// Les lignes que la 0.33.0 enregistrait d'une transaction, et ce qu'elle est.
type LigneDAutrefois = (Vec<ImportedTransaction>, Groupe);

/// Un relevé, avec ses transactions ou, à leur place, ce que chacune était autrefois.
type ReleveLu = (ImportedStatement, Vec<LigneDAutrefois>);

fn releves(lus: Vec<ReleveLu>) -> Vec<ImportedStatement> {
    lus.into_iter().map(|(releve, _)| releve).collect()
}

/// La lecture corrigée : le texte entier, et les années que la base sait tenir
/// (Story 33-4, C-e334-26).
///
/// ⛔ **La borne vit ici, et non dans [`parse_date`] ni dans
/// [`parse_with_version`]**, communs à [`parse_legacy_0173`] : la lecture héritée
/// recalcule la clé de doublon d'une ligne déjà importée, elle doit rester celle
/// de la 0.17.3. Elle ne rencontre d'ailleurs jamais une date hors plage dans un
/// import : la lecture corrigée passe avant et refuse le relevé.
pub(crate) fn parse_corrige<R: std::io::BufRead>(
    reader: &mut NsReader<R>,
    version: &str,
) -> Result<Vec<ImportedStatement>, CamtError> {
    let stmts = releves(parse_with_version(
        reader,
        version,
        TextMode::Joined,
        false,
    )?);
    refuser_annees_hors_plage(&stmts)?;
    refuser_montants_hors_plage(&stmts)?;
    Ok(stmts)
}

/// Les montants et les soldes que la base sait tenir : `DECIMAL(18,2)`, moins de dix
/// millions de milliards. Comme pour les années, la borne ne vaut qu'à la lecture
/// corrigée.
fn refuser_montants_hors_plage(stmts: &[ImportedStatement]) -> Result<(), CamtError> {
    let limite = Decimal::from(10_000_000_000_000_000_i64);
    let montants = stmts.iter().flat_map(|s| {
        let soldes = [s.opening_balance, s.closing_balance].into_iter().flatten();
        soldes.chain(s.transactions.iter().map(|t| t.amount))
    });
    for montant in montants {
        // La base arrondit au centime, demi au plus loin de zéro.
        let arrondi = montant.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
        if arrondi.abs() >= limite {
            return Err(CamtError::InvalidAmount(montant.to_string()));
        }
    }
    Ok(())
}

/// Toute date du relevé rendu : la période, la comptabilisation et la valeur.
fn refuser_annees_hors_plage(stmts: &[ImportedStatement]) -> Result<(), CamtError> {
    let dates = stmts.iter().flat_map(|s| {
        [Some(s.period_from), Some(s.period_to)]
            .into_iter()
            .chain(
                s.transactions
                    .iter()
                    .flat_map(|t| [Some(t.booking_date), t.value_date]),
            )
            .flatten()
    });
    for date in dates {
        if !crate::annee_recevable(date) {
            return Err(CamtError::InvalidDate(date.to_string()));
        }
    }
    Ok(())
}

/// Façon de lire le texte d'un élément (#819, C-v0174c-5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TextMode {
    /// Lecture de la 0.17.4 : le texte, les entités et les CDATA d'un élément
    /// s'accumulent, puis se distribuent une fois, rognés.
    Joined,
    /// Lecture de la 0.17.3, à l'identique : chaque morceau de texte se
    /// distribue seul ; entités et CDATA sont ignorés. Sauf pour l'état d'une
    /// écriture, que la 0.17.3 ne lisait pas.
    Legacy0173,
}

/// Les deux versions de CAMT.053 reconnues.
enum Version {
    V04,
    V08,
}

/// Un lecteur configuré pour le mode. La lecture corrigée ne rogne pas le texte
/// au lecteur : quick-xml rognerait chaque morceau, si bien que « Dupont &amp;
/// Fils » donnerait « Dupont&Fils » (C-v0174c-21) ; le rognage se fait une fois,
/// sur le texte entier. La lecture héritée garde la configuration de la 0.17.3.
fn reader_for(xml: &[u8], mode: TextMode) -> NsReader<&[u8]> {
    let mut reader = NsReader::from_reader(xml);
    let cfg = reader.config_mut();
    cfg.trim_text(mode == TextMode::Legacy0173);
    // Defense-in-depth : explicite, indépendant du défaut quick-xml.
    // Sans ça, un futur bump du crate qui flippe le défaut désynchroniserait
    // silencieusement la pile de chemin et corromprait le parsing.
    cfg.check_end_names = true;
    reader
}

/// Avance le lecteur jusqu'au `<Document>` ouvrant et rend sa version, lue sur
/// le namespace (préfixé ou non).
fn detect_version(reader: &mut NsReader<&[u8]>) -> Result<Version, CamtError> {
    let mut buf = Vec::new();

    loop {
        match reader.read_resolved_event_into(&mut buf) {
            Err(e) => return Err(CamtError::MalformedXml(e.to_string())),
            Ok((_, Event::Eof)) => {
                return Err(CamtError::MalformedXml(
                    "élément racine <Document> introuvable".into(),
                ));
            }
            Ok((ns, Event::Start(start))) if start.local_name().as_ref() == "Document" => {
                // Depuis quick-xml 0.42, l'URI et le préfixe sont déjà du texte :
                // le lecteur valide l'UTF-8 de toute l'entrée.
                let uri = match ns {
                    ResolveResult::Bound(Namespace(uri)) => uri.to_owned(),
                    ResolveResult::Unbound => String::new(),
                    ResolveResult::Unknown(prefix) => {
                        return Err(CamtError::MalformedXml(format!(
                            "préfixe namespace non lié : {}",
                            prefix
                        )));
                    }
                };
                buf.clear();
                return match uri.as_str() {
                    NS_V04 => Ok(Version::V04),
                    NS_V08 => Ok(Version::V08),
                    other => Err(CamtError::UnsupportedVersion(other.to_string())),
                };
            }
            _ => {}
        }
        buf.clear();
    }
}

/// Logique de parsing partagée par v04 et v08, paramétrée par le suffixe
/// de version inscrit dans [`SourceFormat::Camt053`] (`"001.04"` ou
/// `"001.08"`).
///
/// Le reader doit avoir consommé le tag `<Document>` ouvrant ; le parseur
/// continue à partir de `<BkToCstmrStmt>` jusqu'à `</Document>`.
///
/// En [`TextMode::Joined`], le texte, les références d'entité et les CDATA
/// s'accumulent dans un tampon, vidé **avant** tout autre événement — le chemin
/// est alors encore celui de l'élément qui porte le texte. Un élément sans entité
/// ni CDATA donne exactement les appels de la lecture héritée.
///
/// `autrefois` : donner les lignes que la 0.33.0 enregistrait, pour
/// [`lignes_de_la_0330`], à la place des transactions.
pub(crate) fn parse_with_version<R: std::io::BufRead>(
    reader: &mut NsReader<R>,
    version: &str,
    mode: TextMode,
    autrefois: bool,
) -> Result<Vec<ReleveLu>, CamtError> {
    let mut buf = Vec::new();
    // Texte de l'élément courant, en attente de distribution (mode `Joined`).
    let mut pending = String::new();
    let mut path: Vec<String> = Vec::new();
    let mut stmts: Vec<ReleveLu> = Vec::new();
    let mut sb: Option<StmtBuilder> = None;
    // Compteurs de localisation pour enrichir les erreurs
    // `MissingRequiredField` avec un dot-path indexé style
    // `stmt[2].ntry[5].amount` — voir doc de [`CamtError::MissingRequiredField`].
    let mut stmt_index: usize = 0;
    let mut ntry_index: usize = 0;
    let mut lignes = 0;

    loop {
        // L'état d'une écriture se lit en entier dans les deux modes : il décide si
        // elle est une ligne, et les deux lectures doivent avoir les mêmes.
        let entier = mode == TextMode::Joined || dans_l_etat(&path);
        reader.config_mut().trim_text(!entier);
        let event = match reader.read_event_into(&mut buf) {
            Err(e) => return Err(CamtError::MalformedXml(e.to_string())),
            Ok(event) => event,
        };
        if entier
            && !matches!(
                event,
                Event::Text(_) | Event::GeneralRef(_) | Event::CData(_)
            )
        {
            flush_pending(&mut pending, sb.as_mut(), &path)?;
        }
        match event {
            Event::Eof => {
                // Tags non fermés à EOF : XML tronqué. quick-xml peut
                // renvoyer Eof sans erreur quand la fin du fichier est
                // atteinte au milieu d'un élément, donc on contrôle ici
                // que la pile de chemin est bien vide et que tous les
                // builders sont fermés.
                if !path.is_empty() || sb.is_some() {
                    return Err(CamtError::MalformedXml(format!(
                        "fin de fichier inattendue, éléments non fermés : {}",
                        path.join(" > ")
                    )));
                }
                break;
            }
            Event::Start(start) => {
                let local = local_name(start.local_name().as_ref().as_bytes())?;

                match local.as_str() {
                    "Stmt" => {
                        sb = Some(StmtBuilder::default());
                        ntry_index = 0;
                    }
                    "Bal" => {
                        if let Some(s) = sb.as_mut() {
                            s.bal = Some(BalBuilder::default());
                        }
                    }
                    "Ntry" => {
                        if let Some(s) = sb.as_mut() {
                            compter_une_ligne(&mut lignes)?;
                            s.ntry = Some(NtryBuilder::default());
                        }
                    }
                    "TxDtls" => {
                        if let Some(n) = sb.as_mut().and_then(|s| s.ntry.as_mut()) {
                            // Le premier détail est déjà compté avec son écriture.
                            if !n.txdtls.is_empty() {
                                compter_une_ligne(&mut lignes)?;
                            }
                            n.current_txdtls = Some(TxDtlsBuilder::default());
                        }
                    }
                    "Amt" => {
                        // La devise d'un montant se lit sur l'élément qui porte
                        // CE montant (Story 27-2, AC19) : `TxDtls/Amt` et
                        // `Ntry/Amt`, les deux seuls ancrages du montant
                        // (`handle_txdtls_text`, `handle_ntry_text` — à ne pas
                        // laisser diverger). Les montants d'information
                        // (`AmtDtls/InstdAmt/Amt`, `Chrgs/Rcrd/Amt`,
                        // `Intrst`…) portent la devise d'origine : ignorés ici.
                        // `AmtDtls/TxAmt/Amt` est gardé à part : il ne sert qu'à
                        // détailler un groupe (`montants_des_details`).
                        // À l'ouverture, `Amt` n'est pas encore poussé sur
                        // `path` : `path.last()` est son parent.
                        let parent = path.last().map(String::as_str);
                        if let Some(ccy) = attr_string(&start, "Ccy")?
                            && let Some(s) = sb.as_mut()
                            && let Some(n) = s.ntry.as_mut()
                        {
                            match (parent, n.current_txdtls.as_mut()) {
                                (Some("TxDtls"), Some(t)) => t.currency = Some(ccy),
                                (Some("TxAmt"), Some(t))
                                    if ends_with(&path, &["TxDtls", "AmtDtls", "TxAmt"]) =>
                                {
                                    t.tx_amt_currency = Some(ccy)
                                }
                                (Some("Ntry"), None) => n.currency = Some(ccy),
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }

                path.push(local);
            }
            Event::End(end) => {
                let local = local_name(end.local_name().as_ref().as_bytes())?;

                match local.as_str() {
                    "Bal" => {
                        if let Some(s) = sb.as_mut()
                            && let Some(b) = s.bal.take()
                        {
                            apply_balance(s, b, stmt_index)?;
                        }
                    }
                    "TxDtls" => {
                        if let Some(n) = sb.as_mut().and_then(|s| s.ntry.as_mut())
                            && let Some(t) = n.current_txdtls.take()
                        {
                            n.txdtls.push(t);
                        }
                    }
                    "Ntry" => {
                        if let Some(s) = sb.as_mut()
                            && let Some(n) = s.ntry.take()
                        {
                            let titulaire = s.titulaire.as_deref();
                            if n.etat.as_deref().is_some_and(non_comptabilisee) {
                                let lignes = lignes_ecartees(n, titulaire, mode, ntry_index);
                                s.ecartees.push(lignes);
                            } else {
                                let lieu = (stmt_index, ntry_index);
                                let txs = emit_transactions(n, titulaire, mode, autrefois, lieu)?;
                                for (ligne, anciennes) in txs {
                                    if autrefois {
                                        s.anciennes.push(anciennes);
                                    } else {
                                        s.transactions.push(ligne);
                                    }
                                }
                            }
                            ntry_index += 1;
                        }
                    }
                    "Stmt" => {
                        if let Some(mut b) = sb.take() {
                            let anciennes = std::mem::take(&mut b.anciennes);
                            stmts.push((finalize_statement(b, version, stmt_index)?, anciennes));
                            stmt_index += 1;
                        }
                    }
                    _ => {}
                }

                path.pop();
            }
            Event::Text(t) => {
                // Le texte tel que lu, SANS normalisation des fins de ligne
                // (`into_inner`, l'équivalent de l'ancien `decode()` de
                // quick-xml 0.39) : `xml10_content()` normaliserait un CRLF
                // intérieur, et changerait la sortie d'un relevé déjà importé
                // (Story v017-1, AC9). Le lecteur a déjà validé l'UTF-8.
                let raw = t.into_inner();
                let unescaped = quick_xml::escape::unescape(&raw)
                    .map_err(|e| CamtError::MalformedXml(e.to_string()))?;
                let txt = unescaped.trim();
                if entier {
                    pending.push_str(&unescaped);
                } else if !txt.is_empty()
                    && let Some(s) = sb.as_mut()
                {
                    handle_text(s, &path, txt)?;
                }
            }
            // Référence d'entité ou de caractère, émise à part depuis
            // quick-xml 0.39 (#819) : résolue, elle rejoint le texte.
            Event::GeneralRef(r) if entier => {
                match r
                    .resolve_char_ref()
                    .map_err(|e| CamtError::MalformedXml(e.to_string()))?
                {
                    Some(ch) => pending.push(ch),
                    None => match quick_xml::escape::resolve_xml_entity(&r) {
                        Some(s) => pending.push_str(s),
                        None => {
                            return Err(CamtError::MalformedXml(format!(
                                "référence d'entité inconnue : {}",
                                &*r
                            )));
                        }
                    },
                }
            }
            // Section CDATA, telle quelle, sans normalisation des fins de
            // ligne, comme le texte (#819).
            Event::CData(c) if entier => pending.push_str(&c.into_inner()),
            _ => {}
        }
        buf.clear();
    }

    Ok(stmts)
}

/// Compte une ligne de plus, ou refuse celle qui passe [`MAX_CAMT_LINES`].
fn compter_une_ligne(lignes: &mut usize) -> Result<(), CamtError> {
    *lignes += 1;
    if *lignes > MAX_CAMT_LINES {
        return Err(CamtError::TooManyLines(MAX_CAMT_LINES));
    }
    Ok(())
}

/// Le texte courant est-il l'état d'une écriture : `Sts` (001.04), `Sts/Cd` ou
/// `Sts/Prtry` (001.08) ?
fn dans_l_etat(path: &[String]) -> bool {
    ends_with(path, &["Ntry", "Sts"])
        || ends_with(path, &["Ntry", "Sts", "Cd"])
        || ends_with(path, &["Ntry", "Sts", "Prtry"])
}

/// Vide le tampon de texte (mode [`TextMode::Joined`], et l'état d'une écriture dans
/// les deux) : le texte entier de l'élément, rogné de ses blancs extérieurs, est distribué s'il n'est pas vide
/// — exactement comme un morceau de texte l'est en lecture héritée.
fn flush_pending(
    pending: &mut String,
    sb: Option<&mut StmtBuilder>,
    path: &[String],
) -> Result<(), CamtError> {
    if pending.is_empty() {
        return Ok(());
    }
    let txt = pending.trim();
    let result = match sb {
        Some(s) if !txt.is_empty() => handle_text(s, path, txt),
        _ => Ok(()),
    };
    pending.clear();
    result
}

#[derive(Default)]
struct StmtBuilder {
    statement_id: Option<String>,
    account_iban: Option<String>,
    /// `account_iban` tel que [`Party::owns`] le compare, préparé une fois par relevé.
    titulaire: Option<String>,
    currency: Option<String>,
    period_from: Option<NaiveDate>,
    period_to: Option<NaiveDate>,
    opening_balance: Option<Decimal>,
    closing_balance: Option<Decimal>,
    transactions: Vec<ImportedTransaction>,
    /// Pour chaque transaction, les lignes de la 0.33.0 ; vide si elles ne sont pas
    /// demandées, et alors seules les `transactions` se remplissent.
    anciennes: Vec<LigneDAutrefois>,
    /// Les écritures qui ne sont pas comptabilisées.
    ecartees: SetAsideRows,

    bal: Option<BalBuilder>,
    ntry: Option<NtryBuilder>,
}

#[derive(Default)]
struct BalBuilder {
    code: Option<String>,
    amount: Option<Decimal>,
    sign: Option<String>,
}

#[derive(Default)]
struct NtryBuilder {
    booking_date: Option<NaiveDate>,
    value_date: Option<NaiveDate>,
    amount: Option<Decimal>,
    sign: Option<String>,
    currency: Option<String>,
    reference: Option<String>,
    transaction_id: Option<String>,
    addtl_ntry_inf: Option<String>,
    /// `RvslInd` : l'écriture annule une opération d'origine.
    extourne: bool,
    /// `Sts` (001.04), `Sts/Cd` ou `Sts/Prtry` (001.08) ; `None` s'il manque.
    etat: Option<String>,
    /// Somme des `Btch/NbOfTxs` : le nombre d'opérations que l'écriture réunit.
    annoncees: u64,

    txdtls: Vec<TxDtlsBuilder>,
    current_txdtls: Option<TxDtlsBuilder>,
}

#[derive(Clone, Default)]
struct TxDtlsBuilder {
    end_to_end_id: Option<String>,
    transaction_id: Option<String>,
    amount: Option<Decimal>,
    sign: Option<String>,
    currency: Option<String>,
    cdtr_ref: Option<String>,
    ustrd_parts: Vec<String>,
    /// `AmtDtls/TxAmt/Amt` et sa devise ; un montant illisible y est ignoré.
    tx_amt: Option<Decimal>,
    tx_amt_currency: Option<String>,
    debtor: Party,
    creditor: Party,
    /// La contrepartie de la 0.17.3 : le dernier nom et le dernier IBAN lus, de
    /// quelque partie qu'ils viennent. Une ligne déjà importée les porte en base.
    last_party: Party,
}

/// Une partie d'une opération (`<Dbtr>` ou `<Cdtr>`, avec son compte).
#[derive(Clone, Default)]
struct Party {
    name: Option<String>,
    iban: Option<String>,
}

impl Party {
    fn is_empty(&self) -> bool {
        self.name.is_none() && self.iban.is_none()
    }

    /// `titulaire` : l'IBAN du relevé, déjà passé par [`iban_compact`].
    fn owns(&self, titulaire: Option<&str>) -> bool {
        matches!((&self.iban, titulaire), (Some(i), Some(t)) if iban_compact(i) == t)
    }
}

/// Un IBAN sans blancs, en majuscules.
fn iban_compact(iban: &str) -> String {
    iban.split_whitespace().collect::<String>().to_uppercase()
}

/// La contrepartie d'une opération. Quand la banque nomme les deux parties, celle
/// dont l'IBAN est celui du relevé est le titulaire ; à défaut, le sens **de
/// l'opération d'origine** tranche : un crédit vient du débiteur, un débit va au
/// créancier. Une partie seule est gardée, sauf si son IBAN est celui du relevé.
fn contrepartie(t: &TxDtlsBuilder, origine: CdtDbtSign, titulaire: Option<&str>) -> Party {
    let (debtor, creditor) = (&t.debtor, &t.creditor);
    let choisie = match (debtor.owns(titulaire), creditor.owns(titulaire), origine) {
        (true, false, _) => creditor,
        (false, true, _) => debtor,
        _ if debtor.is_empty() => creditor,
        _ if creditor.is_empty() => debtor,
        (_, _, CdtDbtSign::Credit) => debtor,
        (_, _, CdtDbtSign::Debit) => creditor,
    };
    if choisie.owns(titulaire) {
        return Party::default();
    }
    choisie.clone()
}

fn handle_text(stmt: &mut StmtBuilder, path: &[String], txt: &str) -> Result<(), CamtError> {
    if let Some(n) = stmt.ntry.as_mut() {
        if let Some(t) = n.current_txdtls.as_mut() {
            return handle_txdtls_text(t, path, txt);
        }
        return handle_ntry_text(n, path, txt);
    }
    if let Some(b) = stmt.bal.as_mut() {
        return handle_bal_text(b, path, txt);
    }
    handle_stmt_text(stmt, path, txt)
}

fn handle_stmt_text(stmt: &mut StmtBuilder, path: &[String], txt: &str) -> Result<(), CamtError> {
    // Tous les matchers anchorent le suffix complet du chemin via
    // `ends_with(...)` pour rester robustes aux extensions vendor qui
    // pourraient introduire un autre `<Id>` / `<FrDtTm>` à un niveau
    // imbriqué (review code Pass 1, finding F7 — alignement avec les
    // matchers Acct/Id/IBAN, Acct/Ccy).
    let leaf = path.last().map(String::as_str).unwrap_or("");
    match leaf {
        "Id" => {
            if ends_with(path, &["Stmt", "Id"]) {
                stmt.statement_id = Some(txt.to_string());
            }
        }
        "IBAN" => {
            if ends_with(path, &["Acct", "Id", "IBAN"]) {
                stmt.account_iban = Some(txt.to_string());
                stmt.titulaire = Some(iban_compact(txt));
            }
        }
        "Ccy" => {
            if ends_with(path, &["Acct", "Ccy"]) {
                stmt.currency = Some(txt.to_string());
            }
        }
        "FrDtTm" => {
            if ends_with(path, &["FrToDt", "FrDtTm"]) {
                stmt.period_from = Some(parse_date(txt)?);
            }
        }
        "ToDtTm" if ends_with(path, &["FrToDt", "ToDtTm"]) => {
            stmt.period_to = Some(parse_date(txt)?);
        }
        _ => {}
    }
    Ok(())
}

fn handle_bal_text(bal: &mut BalBuilder, path: &[String], txt: &str) -> Result<(), CamtError> {
    let leaf = path.last().map(String::as_str).unwrap_or("");
    match leaf {
        "Cd" => {
            // <Bal><Tp><CdOrPrtry><Cd>OPBD|CLBD</Cd>...</CdOrPrtry></Tp>
            if ends_with(path, &["Tp", "CdOrPrtry", "Cd"]) {
                bal.code = Some(txt.to_string());
            }
        }
        "Amt" => {
            if ends_with(path, &["Bal", "Amt"]) {
                bal.amount = Some(
                    Decimal::from_str(txt)
                        .map_err(|_| CamtError::InvalidAmount(txt.to_string()))?,
                );
            }
        }
        "CdtDbtInd" if ends_with(path, &["Bal", "CdtDbtInd"]) => {
            bal.sign = Some(txt.to_string());
        }
        _ => {}
    }
    Ok(())
}

fn handle_ntry_text(ntry: &mut NtryBuilder, path: &[String], txt: &str) -> Result<(), CamtError> {
    let leaf = path.last().map(String::as_str).unwrap_or("");
    match leaf {
        "Amt" => {
            if ends_with(path, &["Ntry", "Amt"]) {
                ntry.amount = Some(
                    Decimal::from_str(txt)
                        .map_err(|_| CamtError::InvalidAmount(txt.to_string()))?,
                );
            }
        }
        "CdtDbtInd" => {
            if ends_with(path, &["Ntry", "CdtDbtInd"]) {
                ntry.sign = Some(txt.to_string());
            }
        }
        "Dt" | "DtTm" => {
            // Matchers anchored sur le tail complet (review code Pass 2
            // finding F14, alignement avec F7) : un futur `<XxxDt><Dt>`
            // imbriqué ailleurs dans le subtree Ntry n'écrasera pas
            // silencieusement booking_date / value_date.
            if ends_with(path, &["BookgDt", "Dt"]) || ends_with(path, &["BookgDt", "DtTm"]) {
                ntry.booking_date = Some(parse_date(txt)?);
            } else if ends_with(path, &["ValDt", "Dt"]) || ends_with(path, &["ValDt", "DtTm"]) {
                ntry.value_date = Some(parse_date(txt)?);
            }
        }
        "NtryRef" => {
            if ends_with(path, &["Ntry", "NtryRef"]) {
                ntry.reference = Some(txt.to_string());
            }
        }
        "AcctSvcrRef" => {
            if ends_with(path, &["Ntry", "AcctSvcrRef"]) {
                ntry.transaction_id = Some(txt.to_string());
            }
        }
        "RvslInd" if ends_with(path, &["Ntry", "RvslInd"]) => {
            ntry.extourne = matches!(txt, "true" | "1");
        }
        "Sts" | "Cd" | "Prtry" if dans_l_etat(path) => {
            ntry.etat = Some(txt.to_string());
        }
        "NbOfTxs" if ends_with(path, &["NtryDtls", "Btch", "NbOfTxs"]) => {
            ntry.annoncees = ntry.annoncees.saturating_add(txt.parse().unwrap_or(0));
        }
        "AddtlNtryInf" if ends_with(path, &["Ntry", "AddtlNtryInf"]) => {
            ntry.addtl_ntry_inf = Some(txt.to_string());
        }
        _ => {}
    }
    Ok(())
}

fn handle_txdtls_text(t: &mut TxDtlsBuilder, path: &[String], txt: &str) -> Result<(), CamtError> {
    let leaf = path.last().map(String::as_str).unwrap_or("");
    match leaf {
        "EndToEndId" => {
            if ends_with(path, &["TxDtls", "Refs", "EndToEndId"]) {
                t.end_to_end_id = Some(txt.to_string());
            }
        }
        "AcctSvcrRef" => {
            if ends_with(path, &["TxDtls", "Refs", "AcctSvcrRef"]) {
                t.transaction_id = Some(txt.to_string());
            }
        }
        "Amt" => {
            if ends_with(path, &["TxDtls", "Amt"]) {
                t.amount = Some(
                    Decimal::from_str(txt)
                        .map_err(|_| CamtError::InvalidAmount(txt.to_string()))?,
                );
            } else if ends_with(path, &["TxDtls", "AmtDtls", "TxAmt", "Amt"]) {
                t.tx_amt = Decimal::from_str(txt).ok();
            }
        }
        "CdtDbtInd" => {
            if ends_with(path, &["TxDtls", "CdtDbtInd"]) {
                t.sign = Some(txt.to_string());
            }
        }
        "Ustrd" => {
            if ends_with(path, &["TxDtls", "RmtInf", "Ustrd"]) {
                t.ustrd_parts.push(txt.to_string());
            }
        }
        "Ref" => {
            if ends_with(path, &["TxDtls", "RmtInf", "Strd", "CdtrRefInf", "Ref"]) {
                t.cdtr_ref = Some(txt.to_string());
            }
        }
        "Nm" => {
            // v04 : RltdPties > (Cdtr|Dbtr) > Nm — parent in {Cdtr, Dbtr}.
            // v08 : RltdPties > (Cdtr|Dbtr) > Pty > Nm — parent = Pty,
            // grand-parent in {Cdtr, Dbtr}.
            //
            // `RltdPties` juste au-dessus (finding F21) : on ne capture pas un `<Nm>`
            // Cdtr/Dbtr d'un autre sous-arbre (`<RltdAgts>`, extension d'une banque).
            let partie = |p: &str| {
                ends_with(path, &["RltdPties", p, "Nm"])
                    || ends_with(path, &["RltdPties", p, "Pty", "Nm"])
            };
            let party = if partie("Dbtr") {
                &mut t.debtor
            } else if partie("Cdtr") {
                &mut t.creditor
            } else {
                return Ok(());
            };
            party.name = Some(txt.to_string());
            t.last_party.name = Some(txt.to_string());
        }
        "IBAN"
            if (ends_with(path, &["CdtrAcct", "Id", "IBAN"])
                || ends_with(path, &["DbtrAcct", "Id", "IBAN"])) =>
        {
            if ends_with(path, &["DbtrAcct", "Id", "IBAN"]) {
                t.debtor.iban = Some(txt.to_string());
            } else {
                t.creditor.iban = Some(txt.to_string());
            }
            t.last_party.iban = Some(txt.to_string());
        }
        _ => {}
    }
    Ok(())
}

/// Indicateur Crédit/Débit (`<CdtDbtInd>`) — interne au parseur.
///
/// CAMT.053 n'autorise que `CRDT` ou `DBIT`. Toute autre valeur est
/// strictement rejetée par `parse_sign` plutôt que silencieusement
/// traitée comme positif (qui inverserait silencieusement un débit en
/// crédit sur un fichier malformé — corruption comptable directe).
#[derive(Clone, Copy, PartialEq, Eq)]
enum CdtDbtSign {
    Credit,
    Debit,
}

impl CdtDbtSign {
    fn apply(self, amount: Decimal) -> Decimal {
        match self {
            Self::Credit => amount,
            Self::Debit => -amount,
        }
    }

    fn inverse(self) -> Self {
        match self {
            Self::Credit => Self::Debit,
            Self::Debit => Self::Credit,
        }
    }
}

fn parse_sign(raw: &str, location: &str) -> Result<CdtDbtSign, CamtError> {
    match raw {
        "CRDT" => Ok(CdtDbtSign::Credit),
        "DBIT" => Ok(CdtDbtSign::Debit),
        other => Err(CamtError::MalformedXml(format!(
            "{location}.CdtDbtInd inattendu : {other:?} (attendu CRDT ou DBIT)"
        ))),
    }
}

/// Applique un bloc `<Bal>` au `StmtBuilder`.
///
/// Sémantique stricte (issue de la review code Pass 1, finding F1+F2) :
///
/// - Si `code` (Tp/CdOrPrtry/Cd) absent → skip silencieux : on ne sait
///   pas comment classifier le solde (peut être une extension vendor ou
///   un code non-OPBD/CLBD comme PRCD, ITBD).
/// - Si `code` présent mais `amount` absent → erreur (CAMT.053 schéma
///   exige `<Amt>`).
/// - Si `code` présent mais `sign` (`CdtDbtInd`) absent → erreur (idem).
/// - Si `sign` présent mais valeur ≠ `CRDT`/`DBIT` → erreur explicite
///   (refus de traiter un sign inconnu comme positif silencieusement).
/// - Codes `OPBD` / `CLBD` → assigne `opening_balance` / `closing_balance`.
/// - Autres codes (PRCD, ITBD, OPAV, CLAV, etc.) → silencieusement
///   ignorés (informationnels, hors périmètre v0.1 + CR-010 #62).
fn apply_balance(
    stmt: &mut StmtBuilder,
    b: BalBuilder,
    stmt_index: usize,
) -> Result<(), CamtError> {
    let Some(code) = b.code.as_deref() else {
        return Ok(());
    };
    let amount = b.amount.ok_or_else(|| {
        CamtError::MissingRequiredField(format!("stmt[{stmt_index}].bal[{code}].amount"))
    })?;
    let sign_raw = b.sign.as_deref().ok_or_else(|| {
        CamtError::MissingRequiredField(format!("stmt[{stmt_index}].bal[{code}].cdt_dbt_ind"))
    })?;
    let sign = parse_sign(sign_raw, &format!("stmt[{stmt_index}].bal[{code}]"))?;
    let signed = sign.apply(amount);
    match code {
        "OPBD" => stmt.opening_balance = Some(signed),
        "CLBD" => stmt.closing_balance = Some(signed),
        _ => {}
    }
    Ok(())
}

/// Longueur du libellé composé des détails d'un groupe, mention des détails omis comprise.
const LIBELLE_GROUPE_MAX_CHARS: usize = 2000;

/// Le début d'un texte, `max` caractères au plus.
fn debut(texte: &str, max: usize) -> &str {
    let fin = texte.char_indices().nth(max);
    fin.map_or(texte, |(fin, _)| &texte[..fin])
}

/// Le texte d'une écriture, tel que le reprend chacun de ses `details` : 65 535 octets au
/// plus, ce que tient la colonne, s'il est seul, et 2000 s'ils sont plusieurs. Les 500
/// caractères que la norme permet à `AddtlNtryInf` y sont toujours.
fn texte_partage(texte: &str, details: usize) -> &str {
    let part = if details > 1 { 2_000 } else { 65_535 };
    &texte[..texte.floor_char_boundary(part)]
}

/// Les montants signés des détails d'une écriture, ou `None` si l'écriture doit
/// rester **une seule** ligne, à son propre montant. Leur somme est le montant de
/// l'écriture, `total`, signé par `sens` quand l'écriture en porte un.
///
/// - un détail : le montant de l'écriture, celui qui a touché le compte ; le détail
///   peut porter le montant d'origine, en devise étrangère ou hors frais. Sauf si
///   l'écriture annonce plusieurs opérations (`annoncees`) : il n'en est qu'une, à
///   moins de porter déjà tout le montant ;
/// - plusieurs : leurs `Amt`, sinon leurs `AmtDtls/TxAmt`, si chacun en a un dans la
///   devise de l'écriture et que la somme est juste. Sans signe à l'écriture, `total`
///   peut être le net des détails ou leur brut (60 reçus et 40 payés : 20 ou 100) ;
/// - sinon rien ne dit la part de chacun.
fn montants_des_details(
    details: &[TxDtlsBuilder],
    signes: &[Option<CdtDbtSign>],
    total: Decimal,
    sens: Option<CdtDbtSign>,
    devise: &str,
    annoncees: u64,
) -> Option<Vec<Decimal>> {
    if let [t] = details {
        let signe = sens.or(signes[0])?;
        let entier = t.amount == Some(total) && t.currency.as_deref().is_none_or(|c| c == devise);
        return (annoncees <= 1 || entier).then(|| vec![signe.apply(total)]);
    }
    let montants = |lire: fn(&TxDtlsBuilder) -> (Option<Decimal>, &Option<String>)| {
        let signes_et_montants = details.iter().zip(signes).map(|(t, signe)| {
            let (montant, ccy) = lire(t);
            let montant = montant.filter(|_| ccy.as_deref().is_none_or(|c| c == devise))?;
            Some(signe.or(sens)?.apply(montant))
        });
        let montants = signes_et_montants.collect::<Option<Vec<Decimal>>>()?;
        let (mut somme, mut brut) = (Decimal::ZERO, Decimal::ZERO);
        for m in &montants {
            somme = somme.checked_add(*m)?;
            brut = brut.checked_add(m.abs())?;
        }
        let juste = match sens {
            Some(s) => somme == s.apply(total),
            None => somme.abs() == total.abs() || brut == total.abs(),
        };
        juste.then_some(montants)
    };
    montants(|t| (t.amount, &t.currency)).or_else(|| montants(|t| (t.tx_amt, &t.tx_amt_currency)))
}

/// `NOTPROVIDED`, que la norme fait écrire faute d'identifiant, n'en est pas un, quels
/// que soient sa casse et ses blancs : la règle de `kesh-core` pour les doublons.
fn est_un_identifiant(end_to_end_id: &str) -> bool {
    !end_to_end_id.trim().eq_ignore_ascii_case("NOTPROVIDED")
}

/// Les textes des détails d'un groupe : pour chacun, le nom de la contrepartie, ses
/// références, le montant s'il en a un, puis le motif. Au-delà de
/// [`LIBELLE_GROUPE_MAX_CHARS`], le libellé garde des détails entiers et finit par
/// `… (+n)`, le nombre de ceux qu'il n'a pas cités. Le second résultat dit s'il est
/// entier.
fn libelle_du_groupe(
    entete: Option<&str>,
    details: &[TxDtlsBuilder],
    nom: impl Fn(&TxDtlsBuilder) -> Option<String>,
) -> (String, Groupe) {
    let un_detail = |t: &TxDtlsBuilder| {
        let identifiant = t.end_to_end_id.as_ref().filter(|s| est_un_identifiant(s));
        let identifiant = identifiant.filter(|s| Some(*s) != t.cdtr_ref.as_ref());
        // Faute d'un autre identifiant, celui que la banque donne au détail.
        let de_la_banque = t.transaction_id.as_ref().filter(|_| t.cdtr_ref.is_none());
        let identifiant = identifiant.or(de_la_banque);
        let montant = t.amount.zip(t.currency.as_ref());
        [
            nom(t),
            t.cdtr_ref.clone(),
            identifiant.cloned(),
            montant.map(|(m, ccy)| format!("{m} {ccy}")),
            Some(t.ustrd_parts.join(" ")),
        ]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
    };
    let textes: Vec<String> = details
        .iter()
        .map(un_detail)
        .filter(|s| !s.is_empty())
        .collect();
    let long = |s: &str| s.chars().count();
    let couper = |s: &str, max: usize| match s.char_indices().nth(max) {
        Some((fin, _)) => format!("{}…", &s[..fin]),
        None => s.to_string(),
    };
    // La place de la mention finale, « ; … (+n) ».
    let place = LIBELLE_GROUPE_MAX_CHARS - 20;
    let mut libelle = couper(entete.unwrap_or_default(), place / 2);
    // Un détail sans aucun texte n'est pas cité : deux groupes différents se liraient de même.
    let tous_cites = textes.len() == details.len();
    let mut groupe = if tous_cites {
        Groupe::Entier
    } else {
        Groupe::Coupe
    };
    let mut cites = 0;
    for texte in &textes {
        let lien = match (cites, libelle.is_empty()) {
            (0, true) => "",
            (0, false) => " : ",
            _ => " ; ",
        };
        let reste = place.saturating_sub(long(&libelle) + lien.len());
        if long(texte) > reste {
            groupe = Groupe::Coupe;
            // Un premier détail trop long à lui seul se coupe ; un suivant se compte.
            if cites == 0 {
                libelle = format!("{libelle}{lien}{}", couper(texte, reste));
                cites = 1;
            }
            break;
        }
        libelle = format!("{libelle}{lien}{texte}");
        cites += 1;
    }
    let libelle = match (textes.len() - cites, libelle.ends_with('…')) {
        (0, _) => libelle,
        (n, true) => format!("{libelle} (+{n})"),
        (n, false) => format!("{libelle} ; … (+{n})"),
    };
    (libelle, groupe)
}

/// L'état d'une écriture (`Sts`) qui n'a pas touché le compte : en attente (`PDNG`),
/// pour information (`INFO`), à venir (`FUTR`), ou un mot de la banque qui le dit. Sans
/// état, ou d'un état inconnu, l'écriture s'importe, comme jusqu'à la 0.33.0.
fn non_comptabilisee(etat: &str) -> bool {
    ["PDNG", "INFO", "FUTR"]
        .iter()
        .any(|code| etat.eq_ignore_ascii_case(code))
        || not_done(etat)
}

/// Une écriture qui n'est pas comptabilisée, telle que l'aperçu la montre : les lignes
/// qu'elle aurait données. Un champ qui manque ne refuse pas le relevé, puisque rien
/// n'en est importé. La date est celle de comptabilisation, à défaut celle de valeur.
fn lignes_ecartees(
    mut n: NtryBuilder,
    titulaire: Option<&str>,
    mode: TextMode,
    ntry_index: usize,
) -> Vec<SetAsideRow> {
    let date = n.booking_date.or(n.value_date);
    n.booking_date = date.or(Some(NaiveDate::MIN));
    let state = shown_state(n.etat.as_deref().unwrap_or_default());
    let sens = n.sign.as_deref().and_then(|s| parse_sign(s, "").ok());
    let montant = n.amount.zip(sens).map(|(m, sens)| sens.apply(m));
    let ligne = |amount, details, reference| SetAsideRow {
        line: ntry_index + 1,
        state: state.clone(),
        date: date.map(|d| d.to_string()),
        booking_date: date.filter(|d| crate::annee_recevable(*d)),
        amount,
        details,
        reference,
    };
    let seule = ligne(montant, n.addtl_ntry_inf.clone().unwrap_or_default(), None);
    let Ok(txs) = emit_transactions(n, titulaire, mode, false, (0, ntry_index)) else {
        return vec![seule];
    };
    txs.into_iter()
        .map(|(t, _)| {
            let textes = [t.counterparty_name, Some(t.details)];
            let textes: Vec<String> = textes.into_iter().flatten().collect();
            let textes: Vec<&str> = textes
                .iter()
                .map(String::as_str)
                .filter(|s| !s.is_empty())
                .collect();
            // La référence que `kesh-core` prend pour reconnaître un doublon.
            let identifiant = t.end_to_end_id.filter(|s| est_un_identifiant(s));
            let reference = t.reference.or(identifiant).or(t.transaction_id);
            ligne(Some(t.amount), textes.join(", "), reference)
        })
        .collect()
}

/// Les lignes d'une écriture, chacune avec ce qu'elle était autrefois
/// ([`lignes_de_la_0330`]).
fn emit_transactions(
    n: NtryBuilder,
    titulaire: Option<&str>,
    mode: TextMode,
    autrefois: bool,
    (stmt_index, ntry_index): (usize, usize),
) -> Result<Vec<(ImportedTransaction, LigneDAutrefois)>, CamtError> {
    let location = |suffix: &str| format!("stmt[{stmt_index}].ntry[{ntry_index}].{suffix}");

    let booking_date = n
        .booking_date
        .ok_or_else(|| CamtError::MissingRequiredField(location("booking_date")))?;
    let ntry_amount = n
        .amount
        .ok_or_else(|| CamtError::MissingRequiredField(location("amount")))?;
    // Le sign Ntry est optionnel ici : certains exporters bancaires
    // omettent `<CdtDbtInd>` au niveau `<Ntry>` quand chaque
    // `<TxDtls>` porte le sien. On ne lève l'erreur que si le sign
    // n'est ni présent au niveau Ntry ni au niveau TxDtls
    // correspondant — voir review code Pass 2 finding F13.
    let ntry_sign: Option<CdtDbtSign> = match n.sign.as_deref() {
        Some(raw) => Some(parse_sign(
            raw,
            &format!("stmt[{stmt_index}].ntry[{ntry_index}]"),
        )?),
        None => None,
    };
    let ntry_currency = n
        .currency
        .as_deref()
        .map(|c| debut(c, 255).to_string())
        .ok_or_else(|| CamtError::MissingRequiredField(location("currency")))?;
    let ntry_details = n.addtl_ntry_inf.clone().unwrap_or_default();

    // La ligne de l'écriture elle-même, sans détail. Un signe est alors obligatoire au
    // niveau de l'écriture, sans quoi son montant n'a pas de sens.
    let ligne_de_l_ecriture = |sign: Option<CdtDbtSign>, details: String| {
        let sign = sign.ok_or_else(|| CamtError::MissingRequiredField(location("cdt_dbt_ind")))?;
        Ok(ImportedTransaction {
            booking_date,
            value_date: n.value_date,
            amount: sign.apply(ntry_amount),
            currency: ntry_currency.clone(),
            reference: n.reference.clone(),
            details,
            end_to_end_id: None,
            transaction_id: n.transaction_id.clone(),
            counterparty_iban: None,
            counterparty_name: None,
        })
    };
    if n.txdtls.is_empty() {
        return Ok(vec![(
            ligne_de_l_ecriture(ntry_sign, ntry_details.clone())?,
            LigneDAutrefois::default(),
        )]);
    }

    let signes = n
        .txdtls
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let loc = format!("stmt[{stmt_index}].ntry[{ntry_index}].txdtls[{i}]");
            t.sign.as_deref().map(|s| parse_sign(s, &loc)).transpose()
        })
        .collect::<Result<Vec<_>, _>>()?;

    // Les textes de l'écriture vont à chacun de ses détails.
    let texte_commun = texte_partage(&ntry_details, n.txdtls.len());
    let commune = |s: &Option<String>| s.as_deref().map(|s| debut(s, 255).to_string());
    let ligne_du_detail = |t: &TxDtlsBuilder, amount, currency, partie: Party| {
        let details = if t.ustrd_parts.is_empty() {
            texte_commun.to_string()
        } else {
            t.ustrd_parts.join(" ")
        };
        ImportedTransaction {
            booking_date,
            value_date: n.value_date,
            amount,
            currency,
            reference: t.cdtr_ref.clone().or_else(|| commune(&n.reference)),
            details,
            end_to_end_id: t.end_to_end_id.clone(),
            transaction_id: t
                .transaction_id
                .clone()
                .or_else(|| commune(&n.transaction_id)),
            counterparty_iban: partie.iban,
            counterparty_name: partie.name,
        }
    };
    let devise_du_detail = |t: &TxDtlsBuilder| t.currency.clone().unwrap_or(ntry_currency.clone());

    // La 0.33.0 : une ligne par détail, à son montant ou, à défaut, à celui de
    // l'écriture. Un détail sans aucun signe faisait refuser le relevé.
    let mut anciennes: Vec<ImportedTransaction> = Vec::new();
    for (t, signe) in n.txdtls.iter().zip(&signes).filter(|_| autrefois) {
        if let Some(signe) = signe.or(ntry_sign) {
            let montant = signe.apply(t.amount.unwrap_or(ntry_amount));
            anciennes.push(ligne_du_detail(
                t,
                montant,
                devise_du_detail(t),
                t.last_party.clone(),
            ));
        }
    }

    // Une extourne (`RvslInd`) porte le signe du mouvement réel, mais les parties de
    // l'opération qu'elle annule.
    let partie = |t: &TxDtlsBuilder, montant: CdtDbtSign| match mode {
        TextMode::Joined => {
            let origine = if n.extourne {
                montant.inverse()
            } else {
                montant
            };
            contrepartie(t, origine, titulaire)
        }
        TextMode::Legacy0173 => t.last_party.clone(),
    };

    let Some(montants) = montants_des_details(
        &n.txdtls,
        &signes,
        ntry_amount,
        ntry_sign,
        &ntry_currency,
        n.annoncees,
    ) else {
        // Une ligne au montant de l'écriture. Sans signe à l'écriture, celui que les
        // détails ont tous en commun ; sinon aucun montant n'est juste : refus.
        let commun = signes[0].filter(|s| signes.iter().all(|t| *t == Some(*s)));
        let sens = ntry_sign.or(commun);
        let entete = n.addtl_ntry_inf.as_deref();
        let (libelle, groupe) = libelle_du_groupe(entete, &n.txdtls, |t| partie(t, sens?).name);
        let ligne = ligne_de_l_ecriture(sens, libelle)?;
        return Ok(vec![(ligne, (anciennes, groupe))]);
    };

    let mut out = Vec::with_capacity(n.txdtls.len());
    let mut anciennes = anciennes.into_iter();
    for ((t, montant), propre) in n.txdtls.iter().zip(montants).zip(signes) {
        // Un détail seul prend le signe de l'écriture, dont il prend le montant ;
        // plusieurs, chacun le sien ; à défaut, l'autre niveau.
        let sign = if n.txdtls.len() == 1 {
            ntry_sign.or(propre)
        } else {
            propre.or(ntry_sign)
        }
        .ok_or_else(|| CamtError::MissingRequiredField(location("cdt_dbt_ind")))?;
        // Le montant est celui de l'écriture, ou dans sa devise. Un code qui n'en est
        // pas un se garde tel qu'il est lu, sans être caché par celui de l'écriture.
        let (etrangere, illisible) = match &t.currency {
            Some(c) if c.len() != 3 || !c.bytes().all(|b| b.is_ascii_alphabetic()) => {
                (None, Some(c))
            }
            Some(c) if *c != ntry_currency => (Some(c), None),
            _ => (None, None),
        };
        let currency = illisible.unwrap_or(&ntry_currency).clone();
        let mut ligne = ligne_du_detail(t, montant, currency, partie(t, sign));
        // Le montant d'origine reste lisible au libellé dès qu'il diffère : autre devise,
        // ou frais retenus.
        if mode == TextMode::Joined
            && let Some(m) = t.amount
            && (etrangere.is_some() || m.abs() != montant.abs())
        {
            let ccy = t.currency.as_ref().unwrap_or(&ntry_currency);
            ligne.details = format!("{} ({m} {ccy})", ligne.details).trim_start().into();
        }
        // Sans signe, la 0.33.0 refusait : rien à comparer.
        let ancienne = anciennes.next().into_iter().collect();
        out.push((ligne, (ancienne, Groupe::Non)));
    }
    Ok(out)
}

fn finalize_statement(
    b: StmtBuilder,
    version: &str,
    stmt_index: usize,
) -> Result<ImportedStatement, CamtError> {
    let location = |suffix: &str| format!("stmt[{stmt_index}].{suffix}");
    let account_iban = b
        .account_iban
        .ok_or_else(|| CamtError::MissingRequiredField(location("account_iban")))?;
    let currency = b
        .currency
        .ok_or_else(|| CamtError::MissingRequiredField(location("currency")))?;
    let period_from = b
        .period_from
        .ok_or_else(|| CamtError::MissingRequiredField(location("period_from")))?;
    let period_to = b
        .period_to
        .ok_or_else(|| CamtError::MissingRequiredField(location("period_to")))?;

    Ok(ImportedStatement {
        statement_id: b.statement_id,
        set_aside: b.ecartees,
        account_iban,
        currency,
        opening_balance: b.opening_balance,
        closing_balance: b.closing_balance,
        period_from,
        period_to,
        transactions: b.transactions,
        source_format: SourceFormat::Camt053 {
            version: version.to_string(),
        },
        unread_fee_columns: Vec::new(),
        all_fees_negative: false,
        unread_state_columns: Vec::new(),
    })
}

/// Nom local d'un élément, en `String`.
///
/// Depuis quick-xml 0.42, le lecteur valide l'UTF-8 de toute l'entrée avant
/// de rendre un événement : un nom non UTF-8 n'arrive plus jusqu'ici, et la
/// branche d'erreur est une défense qui ne se déclenche pas. Elle reste, avec
/// son message, tant que le parseur reçoit des octets (Story v017-1).
fn local_name(bytes: &[u8]) -> Result<String, CamtError> {
    std::str::from_utf8(bytes)
        .map(String::from)
        .map_err(|e| CamtError::MalformedXml(format!("nom de tag non UTF-8 : {e}")))
}

/// Valeur du premier attribut de nom local `name`, dés-échappée (entités
/// prédéfinies et références de caractère) **sans** normalisation des blancs.
///
/// `quick_xml::escape::unescape` sur la valeur brute reproduit exactement
/// l'ancien `unescape_value` de quick-xml 0.39 ; `normalized_value`, qui le
/// remplace en 0.42, changerait un `\t`, `\r` ou `\n` littéral en espace — et
/// la devise d'une transaction déjà importée (Story v017-1, AC9, C-v017-1-11).
fn attr_string(start: &BytesStart, name: &str) -> Result<Option<String>, CamtError> {
    for attr in start.attributes() {
        match attr {
            Ok(attr) => {
                if attr.key.local_name().as_ref() == name {
                    let value = quick_xml::escape::unescape(&attr.value)
                        .map_err(|e| CamtError::MalformedXml(e.to_string()))?
                        .into_owned();
                    return Ok(Some(value));
                }
            }
            Err(e) => return Err(CamtError::MalformedXml(e.to_string())),
        }
    }
    Ok(None)
}

fn ends_with(path: &[String], suffix: &[&str]) -> bool {
    if path.len() < suffix.len() {
        return false;
    }
    let start = path.len() - suffix.len();
    path[start..]
        .iter()
        .zip(suffix.iter())
        .all(|(a, b)| a.as_str() == *b)
}

fn parse_date(s: &str) -> Result<NaiveDate, CamtError> {
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Ok(d);
    }
    if let Some((date_part, _)) = s.split_once('T')
        && let Ok(d) = NaiveDate::parse_from_str(date_part, "%Y-%m-%d")
    {
        return Ok(d);
    }
    // Une date XML (`xsd:date`) peut porter son fuseau : `2026-04-01Z`,
    // `2026-04-01+02:00`. Le jour écrit est celui de la banque.
    if let Some((jour, fuseau)) = s.split_at_checked(10)
        && est_un_fuseau(fuseau)
        && let Ok(d) = NaiveDate::parse_from_str(jour, "%Y-%m-%d")
    {
        return Ok(d);
    }
    Err(CamtError::InvalidDate(s.to_string()))
}

/// `Z`, `+hh:mm` ou `-hh:mm`.
fn est_un_fuseau(s: &str) -> bool {
    match s.as_bytes() {
        b"Z" => true,
        [b'+' | b'-', h1, h2, b':', m1, m2] => [h1, h2, m1, m2].iter().all(|c| c.is_ascii_digit()),
        _ => false,
    }
}
