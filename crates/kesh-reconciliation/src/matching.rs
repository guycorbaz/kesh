//! Algorithme de matching transaction bancaire ↔ facture (Story 8-4 FR44).
//!
//! Helper pure (sans I/O) calculant des propositions de réconciliation
//! avec un score de confiance pondéré :
//!
//! - **Montant** (0.50) : `1.0` si exact ([`Decimal::normalize`]),
//!   sinon `0.0` (pas de gradient — décision conservatrice v0.1). Le montant
//!   comparé est le **montant à régler** de la facture, son **reste dû**
//!   (`TTC − avoir émis − Σ règlements`, #420, Story 25-4-c) : un virement qui
//!   solde une facture réglée en partie porte ce reste, pas le TTC — et
//!   encore moins le HT `invoice.total_amount` (#246). Le crate restant pur
//!   (pas d'accès DB), le caller fournit ce montant dans le tuple candidat.
//! - **Référence** (0.40) : sur `coalesce(reference, end_to_end_id,
//!   transaction_id)`. D'abord la **référence de l'original** d'une facture
//!   émise ailleurs (`invoice.external_payment_reference`, Story 115-5, #1609) :
//!   `1.0` si l'un de ces trois textes ou le motif libre (`details`) la cite en
//!   entier. Sinon, si la valeur lue est une **référence QR valide** (blancs retirés,
//!   27 chiffres, contrôle juste — `kesh_qrbill::validation::read_qrr`, Story
//!   72-0, #2076) : `1.0` si et seulement si c'est la QRR Kesh de type facture
//!   de **cette** facture (même société, même identifiant), `0.0` sinon —
//!   jamais de comparaison au numéro. Sinon, pour une facture **créée comme
//!   émise ailleurs** (`external_request_sha256`), son numéro dans chacun des
//!   quatre textes ([`note_du_numero_externe`]) : `1.0` s'il y est cité en mot
//!   entier, `0.5` s'il l'est à une description près, `0.0` sinon. Sinon, règle de
//!   repli, celle d'une facture de Kesh : `1.0` si
//!   containment bidirectionnel post normalisation vs
//!   `invoice.invoice_number`, `0.5` si common prefix ≥ 4 chars
//!   bidirectionnel, sinon `0.0`.
//! - **Contact** (0.10) : `1.0` si substring bidirectionnel sur
//!   `tx.counterparty_name` ↔ `contact.name` post normalisation,
//!   sinon `0.0`.
//!
//! Score final = pondération sommée ∈ `[0.0..=1.0]`. Les paires
//! avec `score.total > 0.0` sont retournées triées par
//! `score.total DESC`, puis, **à score égal**, par l'ordre d'imputation de
//! la loi (art. 87 CO, Story 29-5, #668 —
//! [`kesh_db::repositories::reconciliation::imputation_order`]) : la facture
//! échue la première passe en tête ; une facture sans échéance est tenue pour
//! échue dès sa date. Jusqu'à la v0.13.3, le plus petit `invoice_id`
//! l'emportait. Le score n'en est pas touché : une facture désignée par la
//! référence et au montant exact garde la tête devant toute facture que la
//! référence ne désigne pas aussi. Le caller (`kesh-api`) charge les `Contact`
//! correspondants en parallèle des `Invoice` candidates pour le
//! scoring contact.

//!
//! **Factures fournisseur** (Story 30-1b, #686, AC-b1) : la même fonction note
//! les deux sortes de factures, par le trait [`MatchableDocument`] — qui ne
//! fournit que la **note de référence**, propre à chaque sorte. Le montant de
//! la transaction est comparé en **valeur absolue** : un débit est stocké
//! négatif, le TTC d'une facture fournisseur est positif. Le chemin client est
//! inchangé au bit près (montants déjà positifs). ⚠️ La note ne distingue donc
//! plus le sens : la garde #482 (un débit ne règle jamais une facture client,
//! un crédit jamais une facture fournisseur) repose sur les filtres en amont
//! (`get_proposals`) et sur `refuse_wrong_direction` à l'acceptation.

use kesh_core::text::repli_de_la_base;
use kesh_db::entities::bank_transaction::BankTransaction;
use kesh_db::entities::contact::Contact;
use kesh_db::entities::invoice::Invoice;
use kesh_db::entities::supplier_invoice::SupplierInvoice;
use kesh_db::repositories::reconciliation::{PayableDocument, imputation_order};
use kesh_qrbill::validation::{KeshQrrKind, QrrReading, read_qrr};
use rust_decimal::Decimal;

/// Un document que [`propose_matches`] sait noter : une facture client ou une
/// facture fournisseur (Story 30-1b, #686, AC-b1).
///
/// Le montant et le contact se notent de la même façon pour les deux ; seule
/// la **référence** diffère :
/// - [`Invoice`] : `1.0` si un texte de la transaction, motif libre compris, cite
///   en entier la référence de paiement de l'original d'une facture émise ailleurs
///   (Story 115-5, [`reference_externe_citee`]). Sinon, si `coalesce(reference, end_to_end_id, transaction_id)` est
///   une référence QR valide (Story 72-0, #2076), `1.0` pour la seule facture
///   que désigne la QRR Kesh de type facture (société et identifiant), `0.0`
///   pour toute autre — une QRR d'un autre type, d'une autre société ou d'un
///   autre créancier ne désigne aucune facture client. Sinon, pour une facture
///   créée comme émise ailleurs, son numéro cité dans l'un de ces textes
///   ([`note_du_numero_externe`]) ; pour une facture de Kesh, la règle d'avant
///   la Story 30-1b, inchangée — containment bidirectionnel contre
///   `invoice_number`, demi-score si préfixe commun ≥ 4 ;
/// - [`SupplierInvoice`] : le **maximum de deux égalités normalisées** contre
///   la même valeur de la transaction — la référence de paiement
///   (`payment_reference`, QRR/SCOR à l'import d'un QR, texte libre à la
///   saisie) et le numéro de la facture (`supplier_invoice_number`) ; blancs
///   retirés, majuscules, des deux côtés ; une valeur de moins de **six**
///   caractères alphanumériques ne compte pas. Jamais de containment ni de
///   préfixe (C-30-1-12) : seule une désignation **entière** par le payeur
///   (art. 86 CO) fait passer une facture devant une autre de même montant ;
///   une coïncidence partielle ou une valeur courte (« 1 », « Loyer ») ne
///   départage jamais contre l'ordre d'imputation (art. 87 CO).
pub trait MatchableDocument: PayableDocument {
    /// La note de référence (`0.0`, `0.5` ou `1.0`) du document contre la
    /// transaction.
    fn reference_score(&self, tx: &BankTransaction) -> f64;
}

impl MatchableDocument for Invoice {
    fn reference_score(&self, tx: &BankTransaction) -> f64 {
        let (tx_ref, tx_eid, tx_tid) = (
            tx.reference.as_deref(),
            tx.end_to_end_id.as_deref(),
            tx.transaction_id.as_deref(),
        );
        let tx_value = reference_lue(tx);
        // Story 115-5 (#1609) : pour une facture émise ailleurs, chaque texte de la
        // transaction se juge à part, le motif libre (`details`) compris.
        let textes = [tx_ref, tx_eid, tx_tid, Some(tx.details.as_str())];
        let textes = textes.into_iter().flatten();
        // La référence de l'original d'abord — une QRR d'un autre outil est, pour
        // Kesh, celle d'un autre créancier (`ValidOther`).
        if self
            .external_payment_reference
            .as_deref()
            .is_some_and(|r| textes.clone().any(|t| reference_externe_citee(r, t)))
        {
            return 1.0;
        }
        // Story 72-0 (#2076, D2) : une QRR valide se juge par son identité,
        // jamais par containment ni préfixe — `read_qrr` retire les blancs et
        // contrôle la QRR, une seule fois.
        match read_qrr(tx_value) {
            QrrReading::NotAQrr if self.external_request_sha256.is_some() => {
                let numero = self.invoice_number.as_deref().unwrap_or("");
                textes
                    .map(|t| note_du_numero_externe(numero, t))
                    .fold(0.0, f64::max)
            }
            QrrReading::NotAQrr => {
                reference_score(tx_ref, tx_eid, tx_tid, self.invoice_number.as_deref())
            }
            QrrReading::ValidOther => 0.0,
            QrrReading::Kesh(q) => {
                if q.kind == KeshQrrKind::Invoice
                    && i64::try_from(q.company_id) == Ok(self.company_id)
                    && i64::try_from(q.document_id) == Ok(self.id)
                {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

impl MatchableDocument for SupplierInvoice {
    fn reference_score(&self, tx: &BankTransaction) -> f64 {
        let tx_value = reference_lue(tx);
        if designe_en_entier(self.payment_reference.as_deref(), tx_value)
            || designe_en_entier(self.supplier_invoice_number.as_deref(), tx_value)
        {
            1.0
        } else {
            0.0
        }
    }
}

/// Nombre minimal de caractères alphanumériques d'une référence ou d'un numéro
/// de facture pour qu'il désigne la facture (Story 30-1b, C-30-1-12 ; Story 115-5
/// pour une facture client émise ailleurs).
const DESIGNATION_MIN_ALNUM: usize = 6;

/// Normalisation d'une désignation entière : **tous** les blancs retirés, majuscules — une
/// QRR s'écrit par groupes de cinq chiffres sur la facture, d'un seul tenant
/// au relevé.
fn sans_blancs(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase()
}

/// Une valeur normalisée désigne-t-elle une facture à elle seule ? Au moins
/// [`DESIGNATION_MIN_ALNUM`] caractères alphanumériques.
fn is_whole_designation(normalized: &str) -> bool {
    normalized.chars().filter(|c| c.is_alphanumeric()).count() >= DESIGNATION_MIN_ALNUM
}

/// La valeur de la transaction désigne-t-elle la facture par `valeur` (référence
/// de paiement ou numéro) ? Égalité **entière** après [`sans_blancs`], jamais un
/// morceau ni un début commun.
fn designe_en_entier(valeur: Option<&str>, tx_value: &str) -> bool {
    let v = sans_blancs(valeur.unwrap_or(""));
    is_whole_designation(&v) && v == sans_blancs(tx_value)
}

/// Le texte cite-t-il la référence de paiement d'une facture **émise ailleurs**
/// (Story 115-5) ? En entier, seule ou comme mot entier : rien ne la précède ni ne la
/// suit qui continue le mot ([`continue_avant`], [`Suite`]). Accents et casse sont
/// repliés comme la base les compare ; les blancs sont ignorés des deux côtés, une
/// référence s'imprimant par groupes.
fn reference_externe_citee(reference: &str, texte: &str) -> bool {
    let reference: String = repli_de_la_base(reference)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let texte = repli_de_la_base(texte);
    is_whole_designation(&reference)
        && texte.char_indices().any(|(i, c)| {
            let mut suite = texte[i..].chars();
            !c.is_whitespace()
                && reference
                    .chars()
                    .all(|r| suite.find(|c| !c.is_whitespace()) == Some(r))
                && !continue_avant(&texte[..i])
                && Suite::lire(suite) == Suite::Fin
        })
}

/// La note du `numero` d'une facture **émise ailleurs** dans un texte de la
/// transaction (Story 115-5) :
///
/// - `1.0` : le texte l'égale, blancs ignorés, ou le cite comme **mot entier** ;
/// - `0.5` : le texte le cite suivi d'une description (« RE-2026118-Chaise » pour
///   RE-2026118), ou n'en cite que la [`racine`] (« RE-2026118 » pour
///   RE-2026118-Chaise). Entre deux factures de même racine et de même montant, celle
///   dont le numéro complet est cité passe ainsi devant ;
/// - `0.0` sinon : « 2026-118-2 » et « AV-2026-118 » ne sont pas la facture 2026-118.
///
/// Une suite de blancs vaut une espace. Chaque occurrence est jugée, chevauchements
/// compris. Le numéro d'un autre outil n'a pas de forme connue : par la simple
/// inclusion d'une facture de Kesh, « 12 » prendrait la note pleine au hasard.
fn note_du_numero_externe(numero: &str, texte: &str) -> f64 {
    let (numero, texte) = (mots(numero), mots(texte));
    if designe_en_entier(Some(&numero), &texte) {
        return 1.0;
    }
    if !is_whole_designation(&numero) {
        return 0.0;
    }
    let cite = |cherche: &str| {
        texte
            .char_indices()
            .filter(|(i, _)| !continue_avant(&texte[..*i]))
            .filter_map(|(i, _)| texte[i..].strip_prefix(cherche))
            .map(|suite| match Suite::lire(suite.chars()) {
                Suite::Fin => 1.0,
                Suite::Description => 0.5,
                Suite::AutrePiece => 0.0,
            })
            .fold(0.0, f64::max)
    };
    let racine_citee = || racine(&numero).is_some_and(|r| cite(r) > 0.0);
    match cite(&numero) {
        0.0 if racine_citee() => 0.5,
        note => note,
    }
}

/// Un texte replié, chaque suite de blancs réduite à une espace.
fn mots(s: &str) -> String {
    repli_de_la_base(s)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Ce qui précède continue-t-il le mot ? Une lettre ou un chiffre, même au-delà d'un
/// signe qui lie (`-`, `/`, `_`) ; le point et la virgule ne lient qu'un chiffre :
/// « Nr.2026-118 » cite la facture 2026-118.
fn continue_avant(avant: &str) -> bool {
    let mut voisins = avant.chars().rev();
    match voisins.next() {
        Some('-' | '/' | '_') => voisins.next().is_some_and(char::is_alphanumeric),
        Some('.' | ',') => voisins.next().is_some_and(char::is_numeric),
        Some(c) => c.is_alphanumeric(),
        None => false,
    }
}

/// Ce qui suit un numéro ou une référence cités dans un texte replié.
#[derive(Debug, PartialEq)]
enum Suite {
    /// Le mot s'arrête là.
    Fin,
    /// Un signe qui lie, puis une [description](est_une_description) : la même pièce.
    Description,
    /// Le mot continue : une autre pièce, une date, un montant.
    AutrePiece,
}

impl Suite {
    fn lire(mut voisins: impl Iterator<Item = char>) -> Self {
        let continue_le_mot = match voisins.next() {
            Some('-' | '/' | '_') => {
                let mot: String = voisins.take_while(|c| c.is_alphanumeric()).collect();
                if est_une_description(&mot) {
                    return Suite::Description;
                }
                !mot.is_empty()
            }
            // Un montant : « 100000.00 » et « 100000,00 » ne sont pas la facture 100000.
            Some('.' | ',') => voisins.next().is_some_and(char::is_numeric),
            Some(c) => c.is_alphanumeric(),
            None => false,
        };
        if continue_le_mot {
            Suite::AutrePiece
        } else {
            Suite::Fin
        }
    }
}

/// Un mot replié qui décrit la facture (client, produit), non un suffixe qui désigne
/// une autre pièce : il commence par trois lettres au moins, « bis » et « ter » exclus.
fn est_une_description(mot: &str) -> bool {
    let lettres: String = mot.chars().take_while(|c| c.is_alphabetic()).collect();
    lettres.chars().count() >= 3 && lettres != "bis" && lettres != "ter"
}

/// La racine d'un numéro replié : ce qui précède sa première partie faite de lettres
/// qui suit une partie à chiffres, « re-2026118 » pour « re-2026118-exemple-chaise ».
///
/// `None` si elle ne désigne pas une pièce : trop courte, elle ne finit pas par un
/// chiffre, elle finit par une année seule (« re-2026-exemple »), ou le numéro continue
/// par une séquence (« inv-2026-web-00118 »), dont « web » n'est pas une description.
/// Une dernière partie de neuf chiffres au moins, plus qu'une date, porte déjà sa
/// séquence : elle désigne une pièce, quoi qu'il suive (« re-20260211007-chaise-15 »).
///
/// L'écran la recalcule (`rootOf`, `external-invoice.ts`) ; `racines-de-numeros.json`
/// tient les deux égales sur ses cas. Ce repli va plus loin que l'écran : une ligature
/// ou un signe diacritique rare peut donner une autre racine.
fn racine(numero: &str) -> Option<&str> {
    let que_des_chiffres = |p: &str| !p.is_empty() && p.chars().all(char::is_numeric);
    let (mut debut, mut derniere) = (0, "");
    // Chaque séparateur tient sur un octet.
    let mut parties = numero.split(['-', '/', '_', '.', ' ']);
    while let Some(partie) = parties.next() {
        let r = &numero[..debut.max(1) - 1];
        if r.contains(char::is_numeric)
            && partie.chars().all(char::is_alphabetic)
            && est_une_description(partie)
        {
            let annee = derniere.len() == 4
                && derniere
                    .parse()
                    .is_ok_and(|a: u16| (1900..=2099).contains(&a));
            let porte_sa_sequence = derniere.chars().filter(|c| c.is_numeric()).count() >= 9;
            return (is_whole_designation(r)
                && r.ends_with(char::is_numeric)
                && !annee
                && (porte_sa_sequence || !parties.any(que_des_chiffres)))
            .then_some(r);
        }
        derniere = partie;
        debut += partie.len() + 1;
    }
    None
}

/// Sub-scores et score total pour une proposition de matching.
///
/// **MP3-4 Pass 3** : `rename_all = "camelCase"` explicite pour
/// produire `{ total, amountScore, referenceScore, contactScore }`
/// côté JSON (cohérent AC #44 + audit log shape).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchScore {
    pub total: f64,
    pub amount_score: f64,
    pub reference_score: f64,
    pub contact_score: f64,
}

/// Proposition de matching d'une transaction bancaire vers une facture.
///
/// `document_id` (champ interne, `invoice_id` jusqu'à la Story 30-1b) est
/// l'identifiant de la facture **client ou fournisseur** notée : la sorte se
/// lit sur le type des candidates passées à [`propose_matches`].
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchProposal {
    pub bank_transaction_id: i64,
    pub document_id: i64,
    pub score: MatchScore,
}

/// Calcule les propositions pour UNE transaction bancaire contre N
/// candidates. Retourne uniquement les paires `score.total > 0.0`,
/// triées par `score.total DESC`, puis, à score égal, par
/// [`imputation_order`] des factures (date d'exigibilité, date, `id`
/// croissants — art. 87 CO, Story 29-5). Pure (zéro I/O).
///
/// Chaque candidat est un triplet `(facture, contact, montant à régler)` — le
/// **reste dû** de la facture client (#420, Story 25-4-c), le **TTC** d'une
/// facture fournisseur (règlement binaire, Story 30-1b) —, fourni par le
/// caller (le crate reste pur) et comparé à la **valeur absolue** du montant
/// de la transaction bancaire (AC-b1).
pub fn propose_matches<D: MatchableDocument>(
    tx: &BankTransaction,
    candidates: &[(D, Option<Contact>, Decimal)],
) -> Vec<MatchProposal> {
    // La facture reste à côté de sa proposition le temps du tri (référence,
    // sans clone) : le départage la lit, `MatchProposal` n'en porte que l'id.
    let mut out: Vec<(&D, MatchProposal)> = candidates
        .iter()
        .filter_map(|(invoice, contact, amount_to_settle)| {
            // ⛔ Valeur absolue (Story 30-1b, AC-b1) : un débit est négatif.
            // Comparé signé, `amount_score` vaudrait 0 pour tout débit.
            let amount_score = amount_score(tx.amount.abs(), *amount_to_settle);
            let reference_score = invoice.reference_score(tx);
            let contact_score = contact_score(
                tx.counterparty_name.as_deref(),
                contact.as_ref().map(|c| c.name.as_str()),
            );
            let total = 0.50 * amount_score + 0.40 * reference_score + 0.10 * contact_score;
            if total > 0.0 {
                Some((
                    invoice,
                    MatchProposal {
                        bank_transaction_id: tx.id,
                        document_id: invoice.document_id(),
                        score: MatchScore {
                            total,
                            amount_score,
                            reference_score,
                            contact_score,
                        },
                    },
                ))
            } else {
                None
            }
        })
        .collect();
    // Tri par score décroissant ; à score égal, par l'ordre d'imputation
    // (art. 87 CO, Story 29-5, #668) : la facture échue la première d'abord,
    // puis la plus ancienne, puis le plus petit identifiant. L'identifiant
    // restant la dernière composante, l'ordre est total et déterministe — la
    // proposition affichée, et acceptée d'un clic, ne dépend pas de l'ordre
    // de chargement des candidates.
    out.sort_by(|(inv_a, a), (inv_b, b)| {
        b.score
            .total
            .partial_cmp(&a.score.total)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| imputation_order(*inv_a, *inv_b))
    });
    out.into_iter().map(|(_, proposal)| proposal).collect()
}

fn amount_score(tx_amount: rust_decimal::Decimal, amount_to_settle: rust_decimal::Decimal) -> f64 {
    // M4 (équivalent Story 8-3) : `Decimal::normalize()` strip trailing
    // zeros pour matcher 1.50 == 1.5 (DB peut renvoyer scale différent
    // du parser). Décision v0.1 : binaire 0/1 (pas de gradient sur
    // écart de centimes) — cf. L17.
    if tx_amount.normalize() == amount_to_settle.normalize() {
        1.0
    } else {
        0.0
    }
}

fn reference_score(
    tx_ref: Option<&str>,
    tx_eid: Option<&str>,
    tx_tid: Option<&str>,
    invoice_number: Option<&str>,
) -> f64 {
    let tx_norm = normalize(coalesce(tx_ref, tx_eid, tx_tid));
    let inv_norm = normalize(invoice_number.unwrap_or(""));
    if tx_norm.is_empty() || inv_norm.is_empty() {
        return 0.0;
    }
    if tx_norm.contains(&inv_norm) || inv_norm.contains(&tx_norm) {
        return 1.0;
    }
    // A2-1 Pass 2 : `.chars()` au lieu de `.bytes()` pour boundary
    // UTF-8 Unicode-aware (noms suisses Müller, École, René, Sàrl).
    let common_prefix = tx_norm
        .chars()
        .zip(inv_norm.chars())
        .take_while(|(a, b)| a == b)
        .count();
    if common_prefix >= 4 {
        return 0.5;
    }
    0.0
}

fn contact_score(tx_counterparty: Option<&str>, contact_name: Option<&str>) -> f64 {
    let tx_norm = normalize(tx_counterparty.unwrap_or(""));
    let contact_norm = normalize(contact_name.unwrap_or(""));
    if tx_norm.is_empty() || contact_norm.is_empty() {
        return 0.0;
    }
    // H4 Pass 1 : bidirectionnel — CAMT.053 contient souvent un nom
    // plus long (ville/forme juridique) que `contact.name`, mais
    // l'inverse est aussi possible. Trade-off documenté L28
    // (false positives entre formes juridiques courtes).
    if tx_norm.contains(&contact_norm) || contact_norm.contains(&tx_norm) {
        1.0
    } else {
        0.0
    }
}

/// `trim().to_lowercase()` — normalisation case+espace pour matching.
fn normalize(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Premier `Some(s)` non-vide de la chaîne `a → b → c`, sinon `""`.
fn coalesce<'a>(a: Option<&'a str>, b: Option<&'a str>, c: Option<&'a str>) -> &'a str {
    a.filter(|s| !s.trim().is_empty())
        .or_else(|| b.filter(|s| !s.trim().is_empty()))
        .or_else(|| c.filter(|s| !s.trim().is_empty()))
        .unwrap_or("")
}

/// La valeur de la transaction où se lit la référence d'une facture : `reference`, à
/// défaut `end_to_end_id`, à défaut `transaction_id` (un texte fait de blancs ne compte
/// pas), `""` sans aucun des trois.
///
/// Publique depuis la Story 120-1 (#2092) : la facture que désigne une référence QR se
/// cherche dans la valeur même que lit la notation ([`MatchableDocument`]).
pub fn reference_lue(tx: &BankTransaction) -> &str {
    coalesce(
        tx.reference.as_deref(),
        tx.end_to_end_id.as_deref(),
        tx.transaction_id.as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, NaiveDateTime};
    use kesh_db::entities::bank_transaction::BankTransactionStatus;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    fn make_tx(
        amount: Decimal,
        reference: Option<&str>,
        counterparty: Option<&str>,
    ) -> BankTransaction {
        BankTransaction {
            id: 1,
            company_id: 100,
            import_id: 1,
            bank_account_id: 17,
            booking_date: NaiveDate::from_ymd_opt(2026, 5, 15).unwrap(),
            value_date: None,
            amount,
            currency: "CHF".to_string(),
            reference: reference.map(String::from),
            details: String::new(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: counterparty.map(String::from),
            status: BankTransactionStatus::Pending,
            matched_entry_id: None,
            auto_match_rejected_at: None,
            version: 1,
            created_at: NaiveDateTime::default(),
            updated_at: NaiveDateTime::default(),
            counterparty_email: None,
            provider_type: None,
        }
    }

    fn make_invoice(
        id: i64,
        total: Decimal,
        invoice_number: Option<&str>,
        contact_id: i64,
    ) -> Invoice {
        Invoice {
            id,
            company_id: 100,
            contact_id,
            invoice_number: invoice_number.map(String::from),
            status: "validated".to_string(),
            date: NaiveDate::from_ymd_opt(2026, 5, 10).unwrap(),
            due_date: None,
            payment_terms: None,
            total_amount: total,
            rounding_amount: Decimal::ZERO,
            journal_entry_id: Some(999),
            paid_at: None,
            emailed_at: None,
            emailed_to: None,
            project_id: None,
            dunning_paused_at: None,
            dunning_paused_note: None,
            pdf_storage_path: None,
            pdf_sha256: None,
            pdf_frozen_at: None,
            pdf_language: None,
            pdf_origin: Default::default(),
            external_request_sha256: None,
            external_total: None,
            external_vat_total: None,
            external_payment_reference: None,
            vat_rounding: Default::default(),
            supply_country: None,
            customer_vat_number: None,
            reverse_charge: None,
            version: 1,
            created_at: NaiveDateTime::default(),
            updated_at: NaiveDateTime::default(),
        }
    }

    fn make_contact(id: i64, name: &str) -> Contact {
        Contact {
            id,
            company_id: 100,
            contact_type: kesh_db::entities::contact::ContactType::Entreprise,
            name: name.to_string(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            vat_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: kesh_db::entities::contact::Salutation::Neutre,
            active: true,
            version: 1,
            created_at: NaiveDateTime::default(),
            updated_at: NaiveDateTime::default(),
        }
    }

    /// Construit un triplet candidat `(facture, contact, montant à régler)`
    /// pour les tests (#246, #420). Ces fixtures n'ont ni lignes TVA ni
    /// règlement → le reste dû vaut le `total_amount` posé directement, ce qui
    /// préserve exactement les assertions de montant existantes.
    fn cand(invoice: Invoice, contact: Option<Contact>) -> (Invoice, Option<Contact>, Decimal) {
        let amount_to_settle = invoice.total_amount;
        (invoice, contact, amount_to_settle)
    }

    /// AC #30 — full match → score 1.0 (0.50 + 0.40 + 0.10).
    #[test]
    fn score_full_match_returns_1_0() {
        let tx = make_tx(dec!(1234.56), Some("INV-2026-001"), Some("ACME GMBH"));
        let invoice = make_invoice(101, dec!(1234.56), Some("INV-2026-001"), 50);
        let contact = make_contact(50, "ACME GMBH");
        let proposals = propose_matches(&tx, &[cand(invoice, Some(contact))]);
        assert_eq!(proposals.len(), 1);
        assert!((proposals[0].score.total - 1.0).abs() < 1e-10);
        assert!((proposals[0].score.amount_score - 1.0).abs() < 1e-10);
        assert!((proposals[0].score.reference_score - 1.0).abs() < 1e-10);
        assert!((proposals[0].score.contact_score - 1.0).abs() < 1e-10);
    }

    /// AC #31 — amount only → score 0.50.
    #[test]
    fn score_amount_only_returns_0_50() {
        let tx = make_tx(dec!(200.00), Some("RANDOM-REF"), Some("UNKNOWN COMPANY"));
        let invoice = make_invoice(101, dec!(200.00), Some("OTHER-NUM"), 50);
        let contact = make_contact(50, "Different Co");
        let proposals = propose_matches(&tx, &[cand(invoice, Some(contact))]);
        assert_eq!(proposals.len(), 1);
        assert!((proposals[0].score.total - 0.50).abs() < 1e-10);
    }

    /// AC #32 — reference common prefix ≥ 4 chars → score 0.5 → 0.20.
    #[test]
    fn score_reference_prefix_match_returns_0_5() {
        let tx = make_tx(dec!(99.00), Some("INV-2026-XYZ"), None);
        let invoice = make_invoice(101, dec!(100.00), Some("INV-2026-001"), 50);
        let proposals = propose_matches(&tx, &[cand(invoice, None)]);
        assert_eq!(proposals.len(), 1);
        // amount mismatch (0.0) + reference 0.5 (preffix 8 chars "inv-2026") + contact 0 = 0.20.
        assert!((proposals[0].score.reference_score - 0.5).abs() < 1e-10);
        assert!((proposals[0].score.total - 0.20).abs() < 1e-10);
    }

    /// AC #33 — fallback `coalesce(reference, end_to_end_id, transaction_id)`.
    #[test]
    fn score_reference_falls_back_to_end_to_end_id() {
        let mut tx = make_tx(dec!(150.00), None, None);
        tx.end_to_end_id = Some("INV-2026-042".to_string());
        let invoice = make_invoice(101, dec!(150.00), Some("INV-2026-042"), 50);
        let proposals = propose_matches(&tx, &[cand(invoice, None)]);
        assert_eq!(proposals.len(), 1);
        assert!((proposals[0].score.reference_score - 1.0).abs() < 1e-10);
    }

    /// Story 120-1 (AC-2) — la valeur lue : le premier texte non blanc, dans l'ordre
    /// référence, `end_to_end_id`, `transaction_id`.
    #[test]
    fn reference_lue_reads_the_first_non_blank_text() {
        let mut tx = make_tx(dec!(1), Some("REF"), None);
        tx.end_to_end_id = Some("E2E".to_string());
        tx.transaction_id = Some("TID".to_string());
        assert_eq!(reference_lue(&tx), "REF");
        tx.reference = Some("  ".to_string());
        assert_eq!(reference_lue(&tx), "E2E");
        tx.end_to_end_id = None;
        assert_eq!(reference_lue(&tx), "TID");
        tx.transaction_id = None;
        assert_eq!(reference_lue(&tx), "");
    }

    /// AC #34 + L28 — contact substring bidirectionnel.
    #[test]
    fn score_contact_substring_match() {
        // tx counterparty plus long que contact.name (CAMT.053 typique).
        let tx = make_tx(dec!(100.00), None, Some("ACME GMBH BERLIN"));
        let invoice = make_invoice(101, dec!(100.00), None, 50);
        let contact = make_contact(50, "ACME GMBH");
        let proposals = propose_matches(&tx, &[cand(invoice, Some(contact))]);
        // amount 0.50 + ref 0.0 + contact 1.0 (bidirectional: "acme gmbh" ⊂ "acme gmbh berlin").
        assert_eq!(proposals.len(), 1);
        assert!((proposals[0].score.contact_score - 1.0).abs() < 1e-10);
        assert!((proposals[0].score.total - 0.60).abs() < 1e-10);
    }

    /// AC #35 — score 0.0 → filtré out.
    #[test]
    fn score_zero_filters_out_proposal() {
        let tx = make_tx(dec!(100.00), Some("ABC"), Some("Random"));
        let invoice = make_invoice(101, dec!(200.00), Some("XYZ"), 50);
        let contact = make_contact(50, "Different");
        let proposals = propose_matches(&tx, &[cand(invoice, Some(contact))]);
        assert!(proposals.is_empty());
    }

    /// AC #36 — amount mismatch within repo window but score=0 amount,
    /// reference match → partial score.
    #[test]
    fn score_amount_mismatch_within_repo_window_returns_partial() {
        let tx = make_tx(dec!(100.00), Some("INV-A"), None);
        let invoice = make_invoice(101, dec!(100.03), Some("INV-A"), 50);
        let proposals = propose_matches(&tx, &[cand(invoice, None)]);
        assert_eq!(proposals.len(), 1);
        assert!((proposals[0].score.amount_score - 0.0).abs() < 1e-10);
        assert!((proposals[0].score.reference_score - 1.0).abs() < 1e-10);
        // 0.0 + 0.40 + 0.0 = 0.40
        assert!((proposals[0].score.total - 0.40).abs() < 1e-10);
    }

    /// Tri par score DESC, puis, à score égal, l'ordre d'imputation (Story
    /// 29-5) — qui se réduit ici à l'identifiant : `make_invoice` donne même
    /// date et aucune échéance à 101 et 103.
    #[test]
    fn propose_matches_returns_sorted_desc() {
        let tx = make_tx(dec!(100.00), Some("INV-2026-001"), Some("ACME"));
        let inv1 = make_invoice(101, dec!(100.00), Some("OTHER"), 50);
        let inv2 = make_invoice(102, dec!(100.00), Some("INV-2026-001"), 51);
        let inv3 = make_invoice(103, dec!(100.00), None, 52);
        let proposals =
            propose_matches(&tx, &[cand(inv1, None), cand(inv2, None), cand(inv3, None)]);
        assert_eq!(proposals.len(), 3);
        // inv2 amount + ref = 0.90, inv1 amount only = 0.50, inv3 amount only = 0.50.
        // Tri: 102 (0.90), 101 (0.50), 103 (0.50) — à score égal, ordre
        // d'imputation, ici l'id (mêmes dates, aucune échéance).
        assert_eq!(proposals[0].document_id, 102);
        assert_eq!(proposals[1].document_id, 101);
        assert_eq!(proposals[2].document_id, 103);
    }

    /// Story 29-5 (revue P1, B2 = E1) — l'égalité de score « 0,40 + 0,10
    /// contre 0,50 » entre deux clients différents, affirmée par le
    /// doc-comment d'`imputation_order`, est posée ici : la facture A est
    /// désignée par la référence et par son contact (0,40 + 0,10), mais son
    /// montant diffère ; la facture B est au montant exact seul (0,50). Les
    /// deux totaux sont égaux **au bit près**, et c'est l'ordre d'imputation
    /// qui tranche. Premier jeu : B (identifiant le plus grand) passe devant
    /// parce qu'elle est échue la première, ce que ni l'identifiant ni
    /// l'ordre de chargement n'expliquent ; second jeu : échéances permutées.
    #[test]
    fn propose_matches_ties_between_reference_plus_contact_and_exact_amount() {
        let tx = make_tx(dec!(100.00), Some("REF-A"), Some("ACME"));
        let build = |due_a: (u32, u32), due_b: (u32, u32)| {
            let mut a = make_invoice(201, dec!(90.00), Some("REF-A"), 50);
            a.due_date = NaiveDate::from_ymd_opt(2026, due_a.0, due_a.1);
            let mut b = make_invoice(202, dec!(100.00), None, 51);
            b.due_date = NaiveDate::from_ymd_opt(2026, due_b.0, due_b.1);
            [
                cand(a, Some(make_contact(50, "ACME"))),
                cand(b, Some(make_contact(51, "Autre client"))),
            ]
        };
        let proposals = propose_matches(&tx, &build((6, 30), (5, 12)));
        assert_eq!(proposals.len(), 2);
        assert_eq!(
            proposals[0].score.total, proposals[1].score.total,
            "0,40 + 0,10 et 0,50 doivent être égaux : sinon l'ordre d'imputation ne tranche plus"
        );
        assert_eq!(proposals[0].document_id, 202);
        assert_eq!(proposals[1].document_id, 201);
        let proposals = propose_matches(&tx, &build((5, 12), (6, 30)));
        assert_eq!(proposals[0].document_id, 201);
        assert_eq!(proposals[1].document_id, 202);
    }

    /// Empty candidates → empty proposals.
    #[test]
    fn propose_matches_empty_candidates_returns_empty() {
        let tx = make_tx(dec!(100.00), Some("REF"), Some("ACME"));
        let proposals = propose_matches::<Invoice>(&tx, &[]);
        assert!(proposals.is_empty());
    }

    /// E11 (Story 8-3 pattern reused) — Decimal::ZERO scale invariant.
    #[test]
    fn score_handles_zero_amount_scale_invariant() {
        let tx = make_tx(Decimal::new(0, 0), Some("REF"), None);
        let invoice = make_invoice(101, Decimal::new(0, 4), Some("REF"), 50);
        let proposals = propose_matches(&tx, &[cand(invoice, None)]);
        assert_eq!(proposals.len(), 1);
        // amount 0.0 vs 0.0 (post-normalize) → 1.0 ; ref 1.0 → total 0.90.
        assert!((proposals[0].score.amount_score - 1.0).abs() < 1e-10);
    }

    /// AC #63 perf smoke — 1000 tx × 500 candidates < 200ms (HP4-3 patch).
    /// Note : on appelle `propose_matches` 1× avec 500 candidates per tx,
    /// 1000 itérations → 500 000 score computations.
    #[test]
    fn propose_matches_handles_1000_x_500_under_200ms() {
        let tx = make_tx(dec!(100.00), Some("REF-X"), Some("ACME"));
        let candidates: Vec<(Invoice, Option<Contact>, Decimal)> = (0..500)
            .map(|i| {
                cand(
                    make_invoice(i, dec!(100.00), Some(&format!("INV-{i}")), i),
                    None,
                )
            })
            .collect();

        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let _ = propose_matches(&tx, &candidates);
        }
        let elapsed = start.elapsed();
        eprintln!("propose_matches 1000×500 = {elapsed:?}");
        // Smoke non-bloquant : warning si > 200ms (cf. AC #63 + A3-8 patch).
        if elapsed.as_millis() > 200 {
            eprintln!(
                "[L10-style perf warning] propose_matches_handles_1000_x_500: {elapsed:?} > 200ms"
            );
        }
        // M8 Pass 1 — upper bound large pour catch les régressions
        // catastrophiques (e.g. introduction d'I/O dans le helper, boucle
        // accidentelle O(N²) sur les chars). 5s = ~25× le seuil cible
        // 200ms, garde la marge pour l'overhead CI variable.
        assert!(
            elapsed < std::time::Duration::from_secs(5),
            "matching perf catastrophic regression: {elapsed:?}"
        );
    }

    /// L28 / H4 — fallback chain transaction_id si reference + eid null.
    #[test]
    fn score_reference_falls_back_to_transaction_id() {
        let mut tx = make_tx(dec!(150.00), None, None);
        tx.transaction_id = Some("TID-2026-99".to_string());
        let invoice = make_invoice(101, dec!(150.00), Some("TID-2026-99"), 50);
        let proposals = propose_matches(&tx, &[cand(invoice, None)]);
        assert_eq!(proposals.len(), 1);
        assert!((proposals[0].score.reference_score - 1.0).abs() < 1e-10);
    }

    /// L31 — contact = None (archivé/supprimé) → contact_score = 0.0.
    #[test]
    fn score_contact_none_returns_zero() {
        let tx = make_tx(dec!(100.00), Some("INV-A"), Some("ACME"));
        let invoice = make_invoice(101, dec!(100.00), Some("INV-A"), 50);
        let proposals = propose_matches(&tx, &[cand(invoice, None)]);
        assert_eq!(proposals.len(), 1);
        assert!((proposals[0].score.contact_score - 0.0).abs() < 1e-10);
        // amount 0.50 + ref 0.40 = 0.90.
        assert!((proposals[0].score.total - 0.90).abs() < 1e-10);
    }

    // -----------------------------------------------------------------------
    // Story 29-5 (#668) — à score égal, l'ordre d'imputation (art. 87 CO)
    // -----------------------------------------------------------------------

    /// Une date de 2026.
    fn d(m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, j).unwrap()
    }

    /// Une facture de 100.00 du client 50, datée `f`, d'échéance `e`, sans
    /// numéro (aucune référence ne la désigne, aucun préfixe commun).
    fn dated(id: i64, f: NaiveDate, e: Option<NaiveDate>) -> Invoice {
        let mut invoice = make_invoice(id, dec!(100.00), None, 50);
        invoice.date = f;
        invoice.due_date = e;
        invoice
    }

    /// Les identifiants proposés, dans l'ordre, pour une transaction de 100.00
    /// de « ACME » sans référence : chaque facture vaut 0,60 (montant exact et
    /// contact), le départage seul décide.
    fn tie_order(invoices: Vec<Invoice>) -> Vec<i64> {
        let tx = make_tx(dec!(100.00), None, Some("ACME"));
        let candidates: Vec<_> = invoices
            .into_iter()
            .map(|i| cand(i, Some(make_contact(50, "ACME"))))
            .collect();
        let proposals = propose_matches(&tx, &candidates);
        for p in &proposals {
            assert!((p.score.total - 0.60).abs() < 1e-10, "score égal : 0,60");
        }
        proposals.iter().map(|p| p.document_id).collect()
    }

    /// AC5 cas 1 — le cas de l'issue (ligne 1 du tableau) : A non échue, créée
    /// d'abord ; B échue le jour du paiement. B en tête.
    #[test]
    fn ties_put_the_due_invoice_before_a_not_yet_due_older_one() {
        let a = dated(101, d(5, 26), Some(d(7, 25)));
        let b = dated(102, d(6, 10), Some(d(6, 15)));
        assert_eq!(tie_order(vec![a, b]), vec![102, 101]);
    }

    /// AC5 cas 2 — ligne 2 : B, plus récente, est échue la première.
    #[test]
    fn ties_put_the_first_fallen_due_before_an_older_invoice() {
        let a = dated(101, d(5, 20), Some(d(6, 14)));
        let b = dated(102, d(5, 25), Some(d(6, 5)));
        assert_eq!(tie_order(vec![a, b]), vec![102, 101]);
    }

    /// AC5 cas 3 — ligne 3 : A sans échéance est exigible dès sa date, avant
    /// B à échéance plus tardive. B, à écarter, porte le plus petit `id`.
    #[test]
    fn ties_treat_a_missing_due_date_as_due_on_the_invoice_date() {
        let b = dated(101, d(5, 25), Some(d(6, 20)));
        let a = dated(102, d(5, 20), None);
        assert_eq!(tie_order(vec![b, a]), vec![102, 101]);
    }

    /// AC5 cas 4 — ligne 4 : même échéance, la plus ancienne (al. 2,
    /// C-29-5-5). B, la plus récente, porte le plus petit `id` (mutation M6).
    #[test]
    fn ties_on_the_same_due_date_keep_the_oldest_invoice() {
        let b = dated(101, d(5, 25), Some(d(6, 10)));
        let a = dated(102, d(5, 20), Some(d(6, 10)));
        assert_eq!(tie_order(vec![b, a]), vec![102, 101]);
    }

    /// AC5 cas 5 — ligne 5 : une échéance antérieure à la date ne compte pas
    /// (`X = F`, mutation M4) ; B sans échéance, plus ancienne, en tête.
    #[test]
    fn ties_ignore_a_due_date_before_the_invoice_date() {
        let a = dated(101, d(5, 20), Some(d(5, 10)));
        let b = dated(102, d(5, 15), None);
        assert_eq!(tie_order(vec![a, b]), vec![102, 101]);
    }

    /// AC5 cas 6 — ligne 6 : A sans échéance a ici la **plus grande** `X` ;
    /// une comparaison d'`Option` (`None` en tête) la mettrait devant
    /// (mutation M3).
    #[test]
    fn ties_put_an_earlier_due_date_before_a_later_invoice_without_due_date() {
        let a = dated(101, d(6, 1), None);
        let b = dated(102, d(5, 20), Some(d(5, 25)));
        assert_eq!(tie_order(vec![a, b]), vec![102, 101]);
    }

    /// AC5 cas 7 — mêmes dates : l'identifiant départage. Entrée 102 puis
    /// 101 : `sort_by` étant stable, une clé sans `id` garderait 102 en tête
    /// (mutation M13).
    #[test]
    fn ties_on_same_dates_fall_back_to_invoice_id() {
        let x = dated(102, d(5, 20), Some(d(6, 19)));
        let y = dated(101, d(5, 20), Some(d(6, 19)));
        assert_eq!(tie_order(vec![x, y]), vec![101, 102]);
    }

    /// AC5 cas 8 — le score reste la première clé (mutation M7). Toutes les
    /// factures sont du client « ACME », contrepartie de la transaction
    /// (contact 0,10 chacune) ; les factures non désignées n'ont pas de
    /// numéro, donc aucune demi-référence.
    #[test]
    fn score_still_beats_exigibility() {
        let acme = || Some(make_contact(50, "ACME"));
        let score = |p: &MatchProposal| p.score.total;

        // (a) Désignée au montant exact, non échue (1,0) devant une échue non
        // désignée (0,60).
        let tx = make_tx(dec!(100.00), Some("INV-2026-001"), Some("ACME"));
        let due = dated(101, d(5, 1), Some(d(5, 20)));
        let mut designated = dated(102, d(5, 10), Some(d(7, 30)));
        designated.invoice_number = Some("INV-2026-001".into());
        let p = propose_matches(&tx, &[cand(due, acme()), cand(designated, acme())]);
        assert_eq!(
            p.iter().map(|p| p.document_id).collect::<Vec<_>>(),
            [102, 101]
        );
        assert!((score(&p[0]) - 1.0).abs() < 1e-10);
        assert!((score(&p[1]) - 0.60).abs() < 1e-10);

        // (b) Sans référence : au montant exact, non échue (0,60) devant une
        // échue à 3 centimes près (0,10, contact seul).
        let tx = make_tx(dec!(100.00), None, Some("ACME"));
        let mut off = dated(101, d(5, 1), Some(d(5, 20)));
        off.total_amount = dec!(100.03);
        let exact = dated(102, d(5, 10), Some(d(7, 30)));
        let p = propose_matches(&tx, &[cand(off, acme()), cand(exact, acme())]);
        assert_eq!(
            p.iter().map(|p| p.document_id).collect::<Vec<_>>(),
            [102, 101]
        );
        assert!((score(&p[0]) - 0.60).abs() < 1e-10);
        assert!((score(&p[1]) - 0.10).abs() < 1e-10);

        // (c) La condition de montant de la désignation (AC7) : désignée par
        // le numéro mais à 3 centimes près, échue (0,50), derrière une facture
        // non désignée au montant exact, non échue (0,60).
        let tx = make_tx(dec!(100.00), Some("INV-2026-001"), Some("ACME"));
        let mut designated_off = dated(101, d(5, 1), Some(d(5, 20)));
        designated_off.invoice_number = Some("INV-2026-001".into());
        designated_off.total_amount = dec!(100.03);
        let exact = dated(102, d(5, 10), Some(d(7, 30)));
        let p = propose_matches(&tx, &[cand(designated_off, acme()), cand(exact, acme())]);
        assert_eq!(
            p.iter().map(|p| p.document_id).collect::<Vec<_>>(),
            [102, 101]
        );
        assert!((score(&p[0]) - 0.60).abs() < 1e-10);
        assert!((score(&p[1]) - 0.50).abs() < 1e-10);
    }

    // -----------------------------------------------------------------------
    // Story 30-1b (#686) — les factures fournisseur, pour un débit
    // -----------------------------------------------------------------------

    use kesh_db::entities::SupplierInvoice;

    /// Une facture fournisseur validée, non encore réglée (état `open`), de
    /// `total` (TTC), du fournisseur 60, datée du 2026-05-10 sans échéance.
    fn make_supplier_invoice(
        id: i64,
        total: Decimal,
        number: Option<&str>,
        payment_reference: Option<&str>,
    ) -> SupplierInvoice {
        SupplierInvoice {
            id,
            company_id: 100,
            contact_id: 60,
            supplier_invoice_number: number.map(String::from),
            internal_number: None,
            status: "open".to_string(),
            invoice_date: NaiveDate::from_ymd_opt(2026, 5, 10).unwrap(),
            due_date: None,
            total_amount: total,
            creditor_iban: None,
            creditor_qr_iban: None,
            payment_reference: payment_reference.map(String::from),
            expected_payment_amount: None,
            project_id: None,
            purchase_journal_entry_id: Some(999),
            settlement_type: None,
            settlement_bank_account_id: None,
            settlement_account_id: None,
            settlement_journal_entry_id: None,
            settlement_journal_entry_line_id: None,
            paid_at: None,
            prices_include_vat: false,
            version: 1,
            created_at: NaiveDateTime::default(),
            updated_at: NaiveDateTime::default(),
        }
    }

    /// Le triplet candidat d'une facture fournisseur : le montant comparé est
    /// son TTC (le règlement fournisseur est binaire, C-30-1-5).
    fn supplier_cand(invoice: SupplierInvoice) -> (SupplierInvoice, Option<Contact>, Decimal) {
        let amount = invoice.total_amount;
        (invoice, None, amount)
    }

    /// La note d'une seule facture fournisseur contre une transaction.
    fn supplier_score(tx: &BankTransaction, invoice: SupplierInvoice) -> Option<MatchScore> {
        propose_matches(tx, &[supplier_cand(invoice)])
            .first()
            .map(|p| p.score)
    }

    /// T-b1 (AC-b1) — sur une transaction **négative** (un débit), le montant
    /// se compare en valeur absolue : `amount_score = 1.0`. La référence de
    /// paiement se compare **normalisée** des deux côtés (blancs retirés,
    /// majuscules) : une QRR de 27 chiffres écrite avec ou sans blancs, une
    /// SCOR en minuscules ; la note de référence est le **maximum** des deux
    /// égalités (référence de paiement, numéro de facture).
    #[test]
    fn a_debit_scores_a_supplier_invoice_on_absolute_amount_and_normalized_reference() {
        let qrr = "21 00000 00003 13947 14300 09017";
        // QRR avec blancs côté facture, sans blancs côté transaction.
        let tx = make_tx(dec!(-1234.50), Some("210000000003139471430009017"), None);
        let s = supplier_score(
            &tx,
            make_supplier_invoice(1, dec!(1234.50), None, Some(qrr)),
        )
        .expect("proposée");
        assert!(
            (s.amount_score - 1.0).abs() < 1e-10,
            "montant en valeur absolue"
        );
        assert!((s.reference_score - 1.0).abs() < 1e-10, "QRR normalisée");
        assert!((s.total - 0.90).abs() < 1e-10);

        // Sens inverse : les blancs sont du côté de la transaction.
        let tx = make_tx(dec!(-1234.50), Some(qrr), None);
        let s = supplier_score(
            &tx,
            make_supplier_invoice(1, dec!(1234.50), None, Some("210000000003139471430009017")),
        )
        .expect("proposée");
        assert!(
            (s.reference_score - 1.0).abs() < 1e-10,
            "blancs côté transaction"
        );

        // SCOR en minuscules côté transaction.
        let tx = make_tx(dec!(-80.00), Some("rf18 5390 0754 7034"), None);
        let s = supplier_score(
            &tx,
            make_supplier_invoice(1, dec!(80.00), None, Some("RF18539007547034")),
        )
        .expect("proposée");
        assert!(
            (s.reference_score - 1.0).abs() < 1e-10,
            "SCOR en minuscules"
        );

        // Maximum des deux : la référence de paiement diffère, le numéro est égal.
        let tx = make_tx(dec!(-80.00), Some("FACT-2026-0042"), None);
        let s = supplier_score(
            &tx,
            make_supplier_invoice(
                1,
                dec!(80.00),
                Some("fact-2026-0042"),
                Some("RF18539007547034"),
            ),
        )
        .expect("proposée");
        assert!((s.reference_score - 1.0).abs() < 1e-10, "le numéro suffit");

        // Ni l'un ni l'autre : montant seul.
        let tx = make_tx(dec!(-80.00), Some("AUTRE-REF-99"), None);
        let s = supplier_score(
            &tx,
            make_supplier_invoice(
                1,
                dec!(80.00),
                Some("FACT-2026-0042"),
                Some("RF18539007547034"),
            ),
        )
        .expect("proposée au montant");
        assert!((s.reference_score - 0.0).abs() < 1e-10);
        assert!((s.total - 0.50).abs() < 1e-10);
    }

    /// T-b2 (AC-b1) — jamais de containment ni de préfixe côté fournisseur :
    /// deux QRR qui partagent un long préfixe de zéros, ou une référence de
    /// paiement **contenue** dans celle de la transaction, ne notent rien.
    #[test]
    fn a_supplier_reference_needs_equality_not_prefix_nor_containment() {
        let tx = make_tx(dec!(-50.00), Some("000000000000000000000012345"), None);
        let s = supplier_score(
            &tx,
            make_supplier_invoice(1, dec!(50.00), None, Some("000000000000000000000067890")),
        )
        .expect("proposée au montant");
        assert!(
            (s.reference_score - 0.0).abs() < 1e-10,
            "préfixe commun : 0"
        );

        let tx = make_tx(dec!(-50.00), Some("XX210000000003139471430009017YY"), None);
        let s = supplier_score(
            &tx,
            make_supplier_invoice(1, dec!(50.00), None, Some("210000000003139471430009017")),
        )
        .expect("proposée au montant");
        assert!((s.reference_score - 0.0).abs() < 1e-10, "contenue : 0");
    }

    /// T-b3 (AC-b1) — deux factures fournisseur de même montant, sans indice :
    /// l'ordre d'imputation (exigibilité, date, `id`) départage, comme pour
    /// une facture client.
    #[test]
    fn supplier_ties_follow_the_imputation_order() {
        let tx = make_tx(dec!(-100.00), None, None);
        let mut later = make_supplier_invoice(101, dec!(100.00), None, None);
        later.due_date = Some(d(7, 30));
        let mut sooner = make_supplier_invoice(102, dec!(100.00), None, None);
        sooner.due_date = Some(d(6, 10));
        let p = propose_matches(&tx, &[supplier_cand(later), supplier_cand(sooner)]);
        assert_eq!(
            p.iter().map(|p| p.document_id).collect::<Vec<_>>(),
            [102, 101],
            "la facture échue la première passe en tête"
        );
    }

    /// T-b37 (AC-b1) — le numéro **et** la référence de paiement : égal et
    /// d'au moins six caractères → 1 ; égal mais plus court → 0 ; contenu → 0.
    /// Une facture au numéro court contenu dans la référence de la transaction
    /// ne passe pas devant l'ordre d'imputation.
    #[test]
    fn a_supplier_designation_is_a_whole_value_of_at_least_six_characters() {
        let score_of = |tx_ref: &str, number: Option<&str>, pay_ref: Option<&str>| {
            let tx = make_tx(dec!(-20.00), Some(tx_ref), None);
            supplier_score(&tx, make_supplier_invoice(1, dec!(20.00), number, pay_ref))
                .expect("proposée au montant")
                .reference_score
        };
        assert_eq!(
            score_of("ABC123", Some("abc 123"), None),
            1.0,
            "numéro de 6"
        );
        assert_eq!(score_of("12345", Some("12345"), None), 0.0, "numéro de 5");
        assert_eq!(
            score_of("LOYER", None, Some("Loyer")),
            0.0,
            "référence courte"
        );
        assert_eq!(
            score_of("RF99ABCDEF", None, Some("rf99 abcdef")),
            1.0,
            "référence de 10"
        );
        assert_eq!(
            score_of("FACTURE-ABC123-X", Some("ABC123"), None),
            0.0,
            "numéro contenu"
        );
        assert_eq!(
            score_of("ABC123", None, Some("ABC1234")),
            0.0,
            "référence qui contient"
        );

        // Deux factures de même montant : A au numéro court « 1 », contenu dans
        // la référence de la transaction, échue plus tard ; B sans numéro,
        // échue plus tôt. B passe devant.
        let tx = make_tx(dec!(-20.00), Some("REF1"), None);
        let mut a = make_supplier_invoice(101, dec!(20.00), Some("1"), None);
        a.due_date = Some(d(7, 30));
        let mut b = make_supplier_invoice(102, dec!(20.00), None, None);
        b.due_date = Some(d(6, 10));
        let p = propose_matches(&tx, &[supplier_cand(a), supplier_cand(b)]);
        assert_eq!(
            p.iter().map(|p| p.document_id).collect::<Vec<_>>(),
            [102, 101]
        );
    }

    // --- Story 72-0 (#2076) : la référence QR d'une facture client ----------
    //
    // Les QRR sont des littéraux figés, recalculés indépendamment (modulo 10
    // récursif) ; le premier test les recoupe avec `build_qrr`, pour qu'aucune
    // assertion ne soit vraie par construction.

    /// QRR Kesh « facture », société 1, facture 11.
    const QRR_1_11: &str = "000000000000100000000000119";
    /// QRR Kesh « facture », société 1, facture 314.
    const QRR_1_314: &str = "000000000000100000000003146";
    /// QRR Kesh « facture », société 2, facture 314.
    const QRR_2_314: &str = "000000000000200000000003142";
    /// QRR Kesh « relevé » (`000001`), société 1, pièce 314.
    const QRR_STMT_1_314: &str = "000001000000100000000003143";
    /// QRR Kesh « relevé » (`000001`), société 1, pièce 11.
    const QRR_STMT_1_11: &str = "000001000000100000000000117";
    /// QRR Kesh « facture », société 1, facture 999 (qui n'est pas candidate).
    const QRR_1_999: &str = "000000000000100000000009990";
    /// QRR officielle de la directive SIX : préfixe inconnu.
    const QRR_SIX: &str = "210000000003139471430009017";
    /// QRR valide à société nulle.
    const QRR_COMPANY_ZERO: &str = "000000000000000000000001008";
    /// QRR valide à préfixe inconnu et société nulle.
    const QRR_UNKNOWN_COMPANY_ZERO: &str = "000002000000000000000000078";

    /// La forme imprimée d'une QRR, celle que Kesh imprime (`format_qrr`),
    /// avec `sep` pour séparateur. Jamais réécrite ici.
    fn grouped(qrr: &str, sep: char) -> String {
        kesh_qrbill::pdf::format_qrr(qrr).replace(' ', &sep.to_string())
    }

    /// Une facture client d'une société donnée, au montant de 250.00.
    fn client_invoice(company_id: i64, id: i64, number: Option<&str>) -> Invoice {
        let mut inv = make_invoice(id, dec!(250.00), number, 50);
        inv.company_id = company_id;
        inv
    }

    /// Note de référence de chaque facture, par identifiant (toutes les
    /// factures sont au montant de la transaction, donc toutes proposées).
    fn reference_scores(tx: &BankTransaction, invoices: Vec<Invoice>) -> Vec<(i64, f64)> {
        let cands: Vec<_> = invoices.into_iter().map(|i| cand(i, None)).collect();
        let mut out: Vec<(i64, f64)> = propose_matches(tx, &cands)
            .into_iter()
            .map(|p| (p.document_id, p.score.reference_score))
            .collect();
        out.sort_by_key(|(id, _)| *id);
        out
    }

    #[test]
    fn qrr_literals_agree_with_build_qrr() {
        use kesh_qrbill::validation::build_qrr;
        assert_eq!(build_qrr(1, 11).unwrap(), QRR_1_11);
        assert_eq!(build_qrr(1, 314).unwrap(), QRR_1_314);
        assert_eq!(build_qrr(2, 314).unwrap(), QRR_2_314);
        assert_eq!(build_qrr(1, 999).unwrap(), QRR_1_999);
        assert_eq!(grouped(QRR_1_11, ' '), "00 00000 00000 10000 00000 00119");
    }

    /// AC 4 — la QRR désigne la facture 11, devant la 10 du même montant
    /// (l'ordre d'imputation, à score égal, mettrait la 10 en tête).
    #[test]
    fn a_kesh_qrr_designates_its_invoice_among_equal_amounts() {
        let tx = make_tx(dec!(250.00), Some(QRR_1_11), None);
        let a = client_invoice(1, 10, Some("F-2026-010"));
        let b = client_invoice(1, 11, Some("F-2026-011"));
        let p = propose_matches(&tx, &[cand(a, None), cand(b, None)]);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].document_id, 11);
        assert!((p[0].score.reference_score - 1.0).abs() < 1e-10);
        assert_eq!(p[1].document_id, 10);
        assert_eq!(p[1].score.reference_score, 0.0);
    }

    /// AC 5 — une QRR ne note plus une facture dont le numéro figure par
    /// hasard dans ses chiffres (`{SEQ:05}`, `{SEQ}` seul), ni par préfixe.
    #[test]
    fn a_kesh_qrr_no_longer_scores_an_invoice_number_found_in_its_digits() {
        let tx = make_tx(dec!(250.00), Some(QRR_1_314), None);
        let scores = reference_scores(
            &tx,
            vec![
                client_invoice(1, 7, Some("00031")),
                client_invoice(1, 8, Some("0000-1")),
                client_invoice(1, 9, Some("1")),
                client_invoice(1, 314, Some("F-2026-314")),
            ],
        );
        assert_eq!(scores, vec![(7, 0.0), (8, 0.0), (9, 0.0), (314, 1.0)]);
    }

    /// AC 6 — une QRR valide qui n'est pas la QRR Kesh de cette facture note
    /// 0, même quand le numéro de la facture figure dans ses chiffres (sans
    /// quoi le repli sur le numéro ne se verrait pas).
    #[test]
    fn a_valid_qrr_that_is_not_this_invoice_scores_zero() {
        for (qrr, number) in [
            (QRR_2_314, "00031"),                // autre société, même identifiant
            (QRR_STMT_1_314, "00031"),           // type relevé, même société et identifiant
            (QRR_SIX, "00031"),                  // préfixe inconnu (QRR SIX)
            (QRR_COMPANY_ZERO, "00000"),         // société nulle
            (QRR_UNKNOWN_COMPANY_ZERO, "00000"), // préfixe inconnu, société nulle
        ] {
            assert!(
                qrr.contains(number),
                "décor : le numéro {number} doit figurer dans {qrr}"
            );
            let tx = make_tx(dec!(250.00), Some(qrr), None);
            let scores = reference_scores(&tx, vec![client_invoice(1, 314, Some(number))]);
            assert_eq!(scores, vec![(314, 0.0)], "QRR {qrr}");
        }
    }

    /// AC 7 — ce qui n'est pas une QRR Kesh valide garde la note d'avant : une
    /// chaîne de 27 chiffres au contrôle faux, ou une référence SCOR, se juge
    /// par le numéro de la facture (repli), non par la lecture de la QRR.
    #[test]
    fn what_is_not_a_valid_qrr_keeps_the_fallback_score() {
        // 27 chiffres, contrôle faux (le bon est 6) ; contient « 00031 ».
        let bad_check = "000000000000100000000003147";
        assert!(bad_check.contains("00031"));
        assert!(matches!(read_qrr(bad_check), QrrReading::NotAQrr));
        let tx = make_tx(dec!(250.00), Some(bad_check), None);
        assert_eq!(
            reference_scores(&tx, vec![client_invoice(1, 314, Some("00031"))]),
            vec![(314, 1.0)]
        );
        // SCOR : le numéro de la facture y figure.
        let scor = "RF18539007547034";
        assert!(matches!(read_qrr(scor), QrrReading::NotAQrr));
        let tx = make_tx(dec!(250.00), Some(scor), None);
        assert_eq!(
            reference_scores(&tx, vec![client_invoice(1, 314, Some("5390075"))]),
            vec![(314, 1.0)]
        );
    }

    /// AC 8 — la QRR se lit aussi dans `end_to_end_id` et `transaction_id`,
    /// et sous sa forme imprimée (groupes de cinq, blancs quelconques).
    #[test]
    fn a_kesh_qrr_is_read_through_the_fallbacks_and_with_blanks() {
        let invoice = || client_invoice(1, 11, Some("F-2026-011"));

        let mut in_eid = make_tx(dec!(250.00), None, None);
        in_eid.end_to_end_id = Some(QRR_1_11.to_string());
        assert_eq!(reference_scores(&in_eid, vec![invoice()]), vec![(11, 1.0)]);

        let mut in_tid = make_tx(dec!(250.00), None, None);
        in_tid.transaction_id = Some(QRR_1_11.to_string());
        assert_eq!(reference_scores(&in_tid, vec![invoice()]), vec![(11, 1.0)]);

        for sep in [' ', '\u{00A0}', '\t'] {
            let tx = make_tx(dec!(250.00), Some(&grouped(QRR_1_11, sep)), None);
            assert_eq!(
                reference_scores(&tx, vec![invoice()]),
                vec![(11, 1.0)],
                "séparateur {sep:?}"
            );
        }
    }

    /// AC 11 — test de documentation (D5) : une QRR qui ne désigne aucune
    /// candidate ne crée rien ; `propose_matches` rend les mêmes candidates,
    /// dans le même ordre, qu'avec une référence vide.
    #[test]
    fn a_qrr_designating_nothing_adds_no_candidate() {
        let invoices = || {
            vec![
                cand(client_invoice(1, 10, Some("F-2026-010")), None),
                cand(client_invoice(1, 11, Some("F-2026-011")), None),
            ]
        };
        let shape = |reference: Option<&str>| {
            let tx = make_tx(dec!(250.00), reference, None);
            propose_matches(&tx, &invoices())
                .into_iter()
                .map(|p| (p.document_id, p.score.amount_score, p.score.contact_score))
                .collect::<Vec<_>>()
        };
        let baseline = shape(None);
        assert_eq!(baseline.len(), 2);
        assert_eq!(shape(Some(QRR_STMT_1_11)), baseline);
        assert_eq!(shape(Some(QRR_1_999)), baseline);
    }

    // ------------------------------------------------------------------
    // Story 115-5 (#1609) — la facture émise ailleurs
    // ------------------------------------------------------------------

    /// Une facture créée comme émise ailleurs, au montant de 250.00.
    fn externe(id: i64, numero: &str, reference: Option<&str>) -> Invoice {
        let mut inv = client_invoice(1, id, Some(numero));
        inv.external_request_sha256 = Some("a".repeat(64));
        inv.external_payment_reference = reference.map(String::from);
        inv
    }

    fn note(reference: &str, inv: Invoice) -> f64 {
        let tx = make_tx(dec!(250.00), Some(reference), None);
        reference_scores(&tx, vec![inv])[0].1
    }

    /// AC1 — la référence de l'original, égale en entier : une QRR d'un autre outil,
    /// une référence `RF`, un texte ; blancs et casse ignorés.
    #[test]
    fn la_reference_de_l_original_designe_sa_facture() {
        for (original, recue) in [
            (QRR_SIX.to_string(), QRR_SIX.to_string()),
            (grouped(QRR_SIX, ' '), QRR_SIX.to_string()),
            (QRR_SIX.to_string(), grouped(QRR_SIX, ' ')),
            ("RF18539007547034".into(), "RF18 5390 0754 7034".into()),
            ("Commande 77-A".into(), "COMMANDE 77-a".into()),
            ("Été 2026-A".into(), "E\u{301}TE\u{301} 2026-A".into()),
        ] {
            assert_eq!(
                note(&recue, externe(1, "WEB-1", Some(&original))),
                1.0,
                "{original} / {recue}"
            );
        }
        // Les replis de la transaction, comme pour toute référence.
        let mut tx = make_tx(dec!(250.00), None, None);
        tx.end_to_end_id = Some(QRR_SIX.to_string());
        let inv = externe(1, "WEB-1", Some(QRR_SIX));
        assert_eq!(reference_scores(&tx, vec![inv]), vec![(1, 1.0)]);
    }

    /// AC3 — ni morceau, ni début commun, ni valeur de moins de six caractères.
    #[test]
    fn rien_d_approche_pour_la_reference_de_l_original() {
        for (original, recue) in [
            ("COMMANDE-77-A", "COMMANDE-77-A-2"),
            ("COMMANDE-77-A", "COMMANDE-77"),
            ("COMMANDE-77-A", "COMMANDE-78"),
            ("CMD-7", "CMD-7"),
        ] {
            assert_eq!(
                note(recue, externe(1, "WEB-1", Some(original))),
                0.0,
                "{original} / {recue}"
            );
        }
    }

    /// AC2, AC3 — à montant égal, la désignée passe devant une facture externe de
    /// numéro « 12 » échue plus tôt, dont le numéro figure dans la référence.
    #[test]
    fn la_designee_passe_devant_a_montant_egal() {
        let reference = "RF12 5390 0754 7034";
        let tx = make_tx(dec!(250.00), Some(reference), Some("Sans rapport"));
        let mut courte = externe(10, "12", None);
        courte.due_date = NaiveDate::from_ymd_opt(2026, 5, 11);
        let mut designee = externe(11, "WEB-1", Some("RF12539007547034"));
        designee.due_date = NaiveDate::from_ymd_opt(2026, 6, 30);
        let client = || Some(make_contact(50, "Client fictif SA"));
        let p = propose_matches(&tx, &[cand(courte, client()), cand(designee, client())]);
        let vues: Vec<_> = p
            .iter()
            .map(|p| (p.document_id, p.score.reference_score))
            .collect();
        assert_eq!(vues, [(11, 1.0), (10, 0.0)]);
    }

    /// AC3 — le numéro d'une externe : égal, ou mot entier.
    #[test]
    fn le_numero_d_une_externe_compte_en_mot_entier() {
        for (numero, recue, attendue) in [
            ("2026-118", "2026-118", 1.0),
            ("2026-118", "2026 - 118", 1.0),
            ("2026-118", "Facture 2026-118", 1.0),
            ("2026-118", "Paiement de la facture 2026-118.", 1.0),
            // Chaque occurrence est jugée, non la première seule.
            ("2026-118", "12026-118, 2026-118", 1.0),
            ("RE-2026-118", "facture re-2026-118", 1.0),
            ("RE 2026 118", "Facture RE  2026 118", 1.0),
            ("2026-118", "N°2026-118", 1.0),
            // Occurrences qui se chevauchent.
            ("aa aa aa", "xaa aa aa aa", 1.0),
            // Un accent en un ou deux caractères.
            ("ÉTÉ-2026", "Facture e\u{301}te\u{301}-2026", 1.0),
            // Un signe qui lie continue le mot : autre facture, date, montant.
            ("2026-118", "2026-118-2", 0.0),
            ("2026-118", "Facture 2026-118/2", 0.0),
            ("2026-118", "AV-2026-118", 0.0),
            ("2026-118", "2026-118_2", 0.0),
            ("2026-118", "lot_2026-118", 0.0),
            ("2026-12", "le 2026-12-01", 0.0),
            // Le point et la virgule ne lient qu'un chiffre.
            ("100000", "CHF 100000.00", 0.0),
            ("100000", "CHF 100000,00", 0.0),
            ("100000", "CHF 12,100000", 0.0),
            ("2026-118", "3.2026-118", 0.0),
            ("2026-118", "Nr.2026-118", 1.0),
            ("2026-118", "2026-118.Merci", 1.0),
            ("100000", "Facture 100000, merci", 1.0),
            ("2026-118", "12026-118", 0.0),
            ("2026-118", "2026-1180", 0.0),
            ("2026-118", "Facture 2026-1180", 0.0),
            ("2026-118", "Nº2026-118", 0.0),
            ("2026-118", "é2026-118", 0.0),
            // Retirer les blancs collerait le numéro à son voisin, ou à lui-même.
            ("2026118", "Facture 2026 118", 0.0),
            // Moins de six caractères alphanumériques.
            ("A-118", "Facture A-118", 0.0),
            // Ni début commun, ni numéro qui contient la référence.
            ("2026-118", "2026-119", 0.0),
            ("2026-118", "2026", 0.0),
        ] {
            assert_eq!(
                note(recue, externe(1, numero, None)),
                attendue,
                "{numero} / {recue}"
            );
        }
    }

    /// Revue P1, L1 — « 2026-118 » et « 2026-118-2 » au même montant : le paiement
    /// désigne la sienne, quelle que soit celle échue la première.
    #[test]
    fn un_numero_ne_prend_pas_le_paiement_de_sa_suite() {
        for (premiere, seconde) in [("2026-118", "2026-118-2"), ("2026-118-2", "2026-118")] {
            for recue in [premiere, seconde] {
                let tx = make_tx(dec!(250.00), Some(recue), Some("Sans rapport"));
                let mut tot = externe(10, premiere, None);
                tot.due_date = NaiveDate::from_ymd_opt(2026, 5, 11);
                let mut tard = externe(11, seconde, None);
                tard.due_date = NaiveDate::from_ymd_opt(2026, 6, 30);
                let attendue = if recue == premiere { 10 } else { 11 };
                let p = propose_matches(&tx, &[cand(tot, None), cand(tard, None)]);
                assert_eq!(
                    p[0].document_id, attendue,
                    "{recue}, {premiere} échue d'abord"
                );
                assert_eq!(p[1].score.reference_score, 0.0, "{recue}");
            }
        }
    }

    /// Les formes de numéros d'autres outils, court et long : une description ne fait
    /// pas une autre pièce, un chiffre ou un suffixe court si.
    #[test]
    fn un_numero_se_cite_court_ou_long() {
        let (court, long) = ("RE-20260211007", "RE-20260211007-Exemple-Épicéa-Chaise");
        for (numero, recue, attendue) in [
            (court, court, 1.0),
            (long, long, 1.0),
            (
                long,
                "Facture re-20260211007-exemple-epicea-chaise, merci",
                1.0,
            ),
            ("3614208", "Facture 3614208", 1.0),
            ("K7305914628840153", "k7305914628840153 du 11.02", 1.0),
            // Kesh porte le court, le payeur cite le long.
            (court, long, 0.5),
            (court, "Facture RE-20260211007/Exemple", 0.5),
            (court, "RE-20260211007-Lampe2", 0.5),
            (court, "RE-20260211007-Exemple puis RE-20260211007", 1.0),
            ("3614208", "3614208-Chaise", 0.5),
            // Un suffixe court ou un chiffre désigne une autre pièce.
            (court, "RE-20260211007-2", 0.0),
            (court, "RE-20260211007-2-Exemple", 0.0),
            (court, "RE-20260211007-A", 0.0),
            (court, "RE-20260211007/AB", 0.0),
            (court, "RE-20260211007-bis", 0.0),
            (court, "RE-20260211007_TER", 0.0),
            // Avant le numéro, rien ne change.
            (court, "Exemple-RE-20260211007", 0.0),
            // Kesh porte le long, le payeur cite la racine.
            (long, court, 0.5),
            (long, "Facture RE-20260211007 merci", 0.5),
            (long, "RE-20260211007-Exemple", 0.5),
            (long, "RE-20260211007-2", 0.0),
            (long, "AV-RE-20260211007", 0.0),
            (long, "RE-202602110071", 0.0),
            ("2026/118 Exemple", "Facture 2026/118", 0.5),
            // La racine garde le chiffre qui désigne la pièce.
            ("RE-20260211007-2-Chaise", "RE-20260211007-2", 0.5),
            ("RE-20260211007-2-Chaise", "RE-20260211007", 0.0),
            // Pas de racine : trop courte, sans chiffre avant, ou qui finit par une lettre.
            ("A-118-Chaise", "Facture A-118", 0.0),
            ("Chaise-Exemple-2026118", "Chaise", 0.0),
            // Des mots avant le premier chiffre ne coupent pas la racine.
            (
                "Chaise-Exemple-2026118-Table",
                "Chaise-Exemple-2026118",
                0.5,
            ),
            ("RE-20260211007-A-Chaise", "RE-20260211007", 0.0),
            ("RE-20260211007-A-Chaise", "RE-20260211007-A", 0.0),
            // Une séquence suit le mot : ce n'est pas une description.
            ("INV-2026-WEB-00118", "INV-2026-WEB-00118", 1.0),
            ("INV-2026-WEB-00118", "INV-2026-WEB-00119", 0.0),
            ("INV-202602-WEB-00118", "INV-202602-WEB-00119", 0.0),
            ("RE-20260211-WEB-118", "RE-20260211-WEB-119", 0.0),
            // Neuf chiffres : une date et sa séquence, quoi qu'il suive.
            ("RE-20260211007-Exemple-Chaise-15", court, 0.5),
            ("RE-20260211007-Exemple-Chaise-149.50-CHF", court, 0.5),
            ("RE-202602117-WEB-118", "RE-202602117", 0.5),
            ("RE-20260211-WEB-118", "RE-20260211", 0.0),
            // Une année seule n'est pas une pièce.
            ("RE-2026-Exemple", "RE-2026-Exemple", 1.0),
            ("RE-2026-Exemple", "RE-2026-Chaise", 0.0),
            ("RE-1900-Exemple", "RE-1900", 0.0),
            ("RE-2099-Exemple", "RE-2099", 0.0),
            ("RE-1899-Exemple", "RE-1899", 0.5),
            ("RE-2100-Exemple", "RE-2100", 0.5),
            ("RE-002026-Exemple", "RE-002026", 0.5),
            ("RE-20260211007-bis", "RE-20260211007", 0.0),
            ("RE-20260211007-Lot2", "RE-20260211007", 0.0),
        ] {
            assert_eq!(
                note(recue, externe(1, numero, None)),
                attendue,
                "{numero} / {recue}"
            );
        }
    }

    /// Story 115-6 : les cas communs avec `rootOf` (`external-invoice.ts`), dont le test
    /// Vitest lit le même fichier.
    #[test]
    fn la_racine_suit_les_cas_communs_avec_l_ecran() {
        #[derive(serde::Deserialize)]
        struct Cas {
            nom: String,
            numero: String,
            racine: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct Fichier {
            cas: Vec<Cas>,
        }
        let lu: Fichier =
            serde_json::from_str(include_str!("../tests/fixtures/racines-de-numeros.json"))
                .unwrap();
        assert!(lu.cas.len() >= 25, "fichier de cas lu à vide");
        for c in lu.cas {
            assert_eq!(
                racine(&mots(&c.numero)),
                c.racine.as_deref().map(mots).as_deref(),
                "{} : {}",
                c.nom,
                c.numero
            );
        }
    }

    /// Paires à risque, au même montant : la facture dont le numéro complet est cité
    /// passe devant, dans les deux ordres d'échéance.
    #[test]
    fn le_numero_complet_passe_devant_la_racine() {
        for (citee, autre, note_autre) in [
            ("RE-20260211007-Exemple-Chaise", "RE-20260211007", 0.5),
            ("RE-20260211007", "RE-20260211007-Exemple-Chaise", 0.5),
            (
                "RE-20260211007-Exemple-Chaise",
                "RE-20260211007-Exemple-Table",
                0.5,
            ),
            ("RE-20260211007-2", "RE-20260211007", 0.0),
            ("RE-20260211007", "RE-20260211007-2", 0.0),
            ("RE-20260211007-2", "RE-20260211007-Exemple-Chaise", 0.0),
        ] {
            for (echeance_citee, echeance_autre) in [(11, 20), (20, 11)] {
                let mut tx = make_tx(dec!(250.00), None, Some("Sans rapport"));
                tx.details = format!("Facture {citee}, merci");
                let mut a = externe(10, citee, None);
                a.due_date = NaiveDate::from_ymd_opt(2026, 5, echeance_citee);
                let mut b = externe(11, autre, None);
                b.due_date = NaiveDate::from_ymd_opt(2026, 5, echeance_autre);
                let vues: Vec<_> = propose_matches(&tx, &[cand(a, None), cand(b, None)])
                    .iter()
                    .map(|p| (p.document_id, p.score.reference_score))
                    .collect();
                assert_eq!(
                    vues,
                    [(10, 1.0), (11, note_autre)],
                    "{citee} / {autre}, échéance {echeance_citee}"
                );
            }
        }
    }

    /// Chaque texte de la transaction se juge à part, le motif libre compris ; pour
    /// une facture de Kesh, le motif libre ne compte toujours pas.
    #[test]
    fn une_externe_se_cherche_dans_chaque_texte() {
        let note_de = |tx: &BankTransaction, inv: Invoice| reference_scores(tx, vec![inv])[0].1;
        let numero = || externe(1, "RE-20260211007", None);
        let reference = || externe(1, "WEB-1", Some("RF18539007547034"));
        for (texte, inv) in [
            ("Facture RE-20260211007", numero as fn() -> Invoice),
            ("Paiement RF18 5390 0754 7034 merci", reference),
        ] {
            for champ in 0..4 {
                // Les autres champs portent des identifiants sans rapport.
                let mut tx = make_tx(dec!(250.00), Some("BANQUE-1"), None);
                tx.end_to_end_id = Some("NOTPROVIDED".into());
                tx.transaction_id = Some("BANQUE-3".into());
                tx.details = "Virement".into();
                assert_eq!(note_de(&tx, inv()), 0.0, "{texte}");
                match champ {
                    0 => tx.reference = Some(texte.into()),
                    1 => tx.end_to_end_id = Some(texte.into()),
                    2 => tx.transaction_id = Some(texte.into()),
                    _ => tx.details = texte.into(),
                }
                assert_eq!(note_de(&tx, inv()), 1.0, "{texte}, champ {champ}");
            }
        }

        // La meilleure note l'emporte, quel que soit le champ.
        let mut tx = make_tx(dec!(250.00), Some("RE-20260211007"), None);
        tx.details = "Facture RE-20260211007-Chaise".into();
        assert_eq!(note_de(&tx, externe(1, "RE-20260211007-Chaise", None)), 1.0);

        // Une QRR d'un tiers écarte le numéro, non la référence de l'original.
        let mut tx = make_tx(dec!(250.00), Some(QRR_SIX), None);
        tx.details = "Facture RE-20260211007".into();
        assert_eq!(note_de(&tx, numero()), 0.0);
        tx.details = "RF18 5390 0754 7034".into();
        assert_eq!(note_de(&tx, reference()), 1.0);

        let mut tx = make_tx(dec!(250.00), None, None);
        tx.details = "Facture RE-20260211007".into();
        assert_eq!(
            note_de(&tx, client_invoice(1, 1, Some("RE-20260211007"))),
            0.0
        );
    }

    /// La référence de l'original ne compte qu'en mot entier, dans un texte libre aussi.
    #[test]
    fn la_reference_de_l_original_se_cite_en_mot_entier() {
        for (original, recue, attendue) in [
            ("RF18539007547034", "RF18 5390 0754 7034 5", 1.0),
            ("RF18539007547034", "RF18 5390 0754 70345", 0.0),
            ("RF18539007547034", "XRF18539007547034", 0.0),
            ("COMMANDE-77-A", "Pour commande-77-a.", 1.0),
            ("COMMANDE-77-A", "Pour COMMANDE-77-A-Chaise", 0.0),
            ("COMMANDE-77-A", "Pour LOT-COMMANDE-77-A", 0.0),
            ("CMD-7", "Pour CMD-7", 0.0),
        ] {
            assert_eq!(
                note(recue, externe(1, "WEB-1", Some(original))),
                attendue,
                "{original} / {recue}"
            );
        }
    }

    /// AC5 — une facture de Kesh garde sa règle : le numéro court contenu dans la
    /// référence, le début commun. Y compris si son original est joint
    /// (`pdf_origin`), sans avoir été créée comme externe.
    #[test]
    fn une_facture_de_kesh_garde_sa_note() {
        let kesh = |numero: &str| {
            let mut inv = client_invoice(1, 1, Some(numero));
            inv.pdf_origin = kesh_db::entities::invoice::PdfOrigin::External;
            inv
        };
        assert_eq!(note("RF12539007547034", kesh("12")), 1.0);
        assert_eq!(note("12026-118", kesh("2026-118")), 1.0);
        assert_eq!(note("INV-2026-XYZ", kesh("INV-2026-001")), 0.5);
    }

    /// AC5 — un rappel de Kesh porte la QRR de Kesh, même pour une facture émise
    /// ailleurs, dont l'original a sa propre référence. Une QRR d'un tiers ne se
    /// compare pas au numéro.
    #[test]
    fn la_qrr_d_un_rappel_designe_aussi_une_externe() {
        assert_eq!(
            note(QRR_1_11, externe(11, "WEB-1", Some("RF18539007547034"))),
            1.0
        );
        assert_eq!(
            note(QRR_1_11, externe(12, "WEB-1", Some("RF18539007547034"))),
            0.0
        );
        assert_eq!(note(QRR_SIX, externe(11, QRR_1_11, None)), 0.0);
    }
}
