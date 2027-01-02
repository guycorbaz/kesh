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
//!   jamais de comparaison au numéro, et la communication n'est pas lue.
//!   Sinon, pour une facture **créée comme émise ailleurs**
//!   (`external_request_sha256`), son numéro dans chacun des quatre textes
//!   ([`note_du_numero_externe`]) : `1.0` s'il y est cité en mot entier, `0.5`
//!   s'il l'est à une description près, `0.0` sinon. Sinon, pour une facture de
//!   Kesh (Story 116-5, #223), `1.0` si le **numéro complet et bordé** de la
//!   facture ([`cites_number`]) figure dans cette référence, ou — s'il porte
//!   une lettre et six lettres ou chiffres — dans la communication
//!   (`details`) ou l'un des champs que `coalesce` laisse de côté ; `0.5` pour
//!   un fragment dans la référence (containment dans un sens ou dans l'autre,
//!   ou common prefix ≥ 4 chars), sinon `0.0`.
//! - **Contact** (0.10) : `tx.counterparty_name` comparé à `contact.name`.
//!   Fournisseur : `1.0` si l'un contient l'autre (minuscules, sans blancs de
//!   bord), sinon `0.0`. Facture **client** (Story 116-6, #223,
//!   `payer_name_score`) : `1.0` si l'un contient l'autre en mots entiers, ou
//!   pour exactement les mêmes mots ; `0.5` s'il le contient à l'intérieur
//!   d'un mot, ou si tous les mots du nom le plus court, deux au moins,
//!   figurent dans l'autre ; sinon `0.0`.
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
//! les deux sortes de factures, par le trait [`MatchableDocument`] — qui
//! fournit la **note de référence** et la **note de contact**, propres à
//! chaque sorte. Le montant de
//! la transaction est comparé en **valeur absolue** : un débit est stocké
//! négatif, le TTC d'une facture fournisseur est positif. Le chemin client est
//! inchangé au bit près (montants déjà positifs). ⚠️ La note ne distingue donc
//! plus le sens : la garde #482 (un débit ne règle jamais une facture client,
//! un crédit jamais une facture fournisseur) repose sur les filtres en amont
//! (`get_proposals`) et sur `refuse_wrong_direction` à l'acceptation.

use kesh_core::text::{repli_de_la_base, strip_accents};
use kesh_db::entities::bank_transaction::BankTransaction;
use kesh_db::entities::contact::Contact;
use kesh_db::entities::invoice::Invoice;
use kesh_db::entities::supplier_invoice::SupplierInvoice;
use kesh_db::repositories::reconciliation::{PayableDocument, imputation_order};
use kesh_qrbill::validation::{KeshQrrKind, QrrReading, read_qrr};
use rust_decimal::Decimal;
use std::borrow::Cow;
use std::collections::BTreeMap;

/// Un document que [`propose_matches`] sait noter : une facture client ou une
/// facture fournisseur (Story 30-1b, #686, AC-b1).
///
/// Le montant se note de la même façon pour les deux. Le **contact** se note par
/// contenance pour les deux, et en plus par mots pour une facture client (Story
/// 116-6, AC-10). La **référence** diffère :
/// - [`Invoice`] : `1.0` si un texte de la transaction, communication comprise, cite
///   en entier la référence de paiement de l'original d'une facture émise ailleurs
///   (Story 115-5, [`reference_externe_citee`]). Sinon, si
///   `coalesce(reference, end_to_end_id, transaction_id)` est
///   une référence QR valide (Story 72-0, #2076), `1.0` pour la seule facture
///   que désigne la QRR Kesh de type facture (société et identifiant), `0.0`
///   pour toute autre — une QRR d'un autre type, d'une autre société ou d'un
///   autre créancier ne désigne aucune facture client. Sinon, pour une facture
///   créée comme émise ailleurs, son numéro cité dans l'un de ces textes
///   ([`note_du_numero_externe`]) ; pour une facture de Kesh (Story 116-5),
///   `1.0` pour le numéro **complet** de la facture, dans cette référence, dans
///   la communication ou dans les champs que `coalesce` laisse de côté, et
///   `0.5` pour un fragment dans la référence ;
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
    /// La note de référence (`0.0`, `0.5` ou `1.0`) du document contre les
    /// textes de la transaction.
    fn reference_score(&self, payment: &PaymentTexts) -> f64;

    /// La note de contact (`0.0`, `0.5` ou `1.0`) de `contact_name` contre le
    /// nom du payeur : la contenance seule, sauf pour une facture client.
    fn contact_score(&self, payment: &PaymentTexts, contact_name: &str) -> f64 {
        containment_score(&payment.payer.normalized, &normalize(contact_name))
    }
}

/// Les textes d'une transaction où se lit la référence d'un document, préparés
/// **une fois** par transaction, non une fois par candidate (Story 116-5).
pub struct PaymentTexts<'a> {
    /// `coalesce(reference, end_to_end_id, transaction_id)`.
    retained: &'a str,
    /// La communication, puis les trois champs de `coalesce`, tels quels et chacun
    /// pour soi : une facture émise ailleurs les replie à sa façon (Story 115-5).
    texts: [&'a str; 4],
    /// La lecture de `retained` comme référence QR (Story 72-0).
    qrr: QrrReading,
    /// `retained`, sous la forme que [`cites`] parcourt.
    retained_searchable: String,
    /// La communication, puis les trois champs de `coalesce`, **chacun pour
    /// soi**, sous la même forme (AC-3). Le champ retenu y est relu sans
    /// dommage : la condition de [`is_searchable_number`] est plus stricte que
    /// celle de la référence.
    free_texts: [String; 4],
    /// Le nom du payeur.
    payer: PreparedName,
}

impl<'a> PaymentTexts<'a> {
    /// Prépare les textes de `tx` : lit la QRR du champ retenu et normalise les
    /// autres, à faire une fois avant de noter les candidates.
    pub fn of(tx: &'a BankTransaction) -> Self {
        let retained = reference_lue(tx);
        let texts = [
            tx.details.as_str(),
            tx.reference.as_deref().unwrap_or(""),
            tx.end_to_end_id.as_deref().unwrap_or(""),
            tx.transaction_id.as_deref().unwrap_or(""),
        ];
        Self {
            retained,
            texts,
            // `read_qrr` retire les blancs et contrôle la QRR.
            qrr: read_qrr(retained),
            retained_searchable: searchable(retained),
            free_texts: texts.map(searchable),
            payer: PreparedName::of(tx.counterparty_name.as_deref().unwrap_or("")),
        }
    }
}

impl MatchableDocument for Invoice {
    fn reference_score(&self, payment: &PaymentTexts) -> f64 {
        // Story 115-5 (#1609) : la référence de l'original d'une facture émise
        // ailleurs d'abord — une QRR d'un autre outil est, pour Kesh, celle d'un
        // autre créancier (`ValidOther`). Chaque texte se juge à part.
        if self
            .external_payment_reference
            .as_deref()
            .is_some_and(|r| payment.texts.iter().any(|t| reference_externe_citee(r, t)))
        {
            return 1.0;
        }
        // Story 72-0 (#2076, D2) : une QRR valide se juge par son identité,
        // jamais par containment ni préfixe ; elle juge seule, la communication
        // n'est pas lue (Story 116-5, AC-4).
        match &payment.qrr {
            QrrReading::NotAQrr if self.external_request_sha256.is_some() => {
                let numero = self.invoice_number.as_deref().unwrap_or("");
                payment
                    .texts
                    .iter()
                    .map(|t| note_du_numero_externe(numero, t))
                    .fold(0.0, f64::max)
            }
            QrrReading::NotAQrr => {
                let number = searchable(self.invoice_number.as_deref().unwrap_or(""));
                if cites(&payment.retained_searchable, &number)
                    || (is_searchable_number(&number)
                        && payment.free_texts.iter().any(|text| cites(text, &number)))
                {
                    1.0
                } else {
                    fragment_score(&payment.retained_searchable, &number)
                }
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

    fn contact_score(&self, payment: &PaymentTexts, contact_name: &str) -> f64 {
        payer_name_score(payment, contact_name)
    }
}

impl MatchableDocument for SupplierInvoice {
    fn reference_score(&self, payment: &PaymentTexts) -> f64 {
        if designe_en_entier(self.payment_reference.as_deref(), payment.retained)
            || designe_en_entier(self.supplier_invoice_number.as_deref(), payment.retained)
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
    let payment = PaymentTexts::of(tx);
    // La facture reste à côté de sa proposition le temps du tri (référence,
    // sans clone) : le départage la lit, `MatchProposal` n'en porte que l'id.
    let mut out: Vec<(&D, MatchProposal)> = candidates
        .iter()
        .filter_map(|(invoice, contact, amount_to_settle)| {
            // ⛔ Valeur absolue (Story 30-1b, AC-b1) : un débit est négatif.
            // Comparé signé, `amount_score` vaudrait 0 pour tout débit.
            let amount_score = amount_score(tx.amount.abs(), *amount_to_settle);
            let reference_score = invoice.reference_score(&payment);
            let contact_score = contact
                .as_ref()
                .map_or(0.0, |c| invoice.contact_score(&payment, &c.name));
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

/// Story 116-2a (#223) — la référence retenue de la transaction est-elle une **référence
/// QR de Kesh** valide ? Le débiteur a alors désigné ce qu'il paie : une facture dont la
/// note de référence n'est pas `1.0` n'est pas celle-là, ce que la note `0.0`, qui vaut
/// aussi pour l'absence de référence, ne dit pas.
pub fn carries_kesh_qrr(tx: &BankTransaction) -> bool {
    matches!(read_qrr(reference_lue(tx)), QrrReading::Kesh(_))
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

/// La note d'un **fragment** du numéro d'une facture client dans la référence
/// retenue (Story 116-5, AC-9), qui ne vaut jamais la note pleine : contenance
/// dans un sens ou dans l'autre, ou quatre premiers caractères communs. Les
/// deux textes sont passés par [`searchable`].
fn fragment_score(reference: &str, number: &str) -> f64 {
    if reference.is_empty() || number.is_empty() {
        return 0.0;
    }
    if reference.contains(number) || number.contains(reference) {
        return 0.5;
    }
    // A2-1 Pass 2 : `.chars()` au lieu de `.bytes()` pour boundary
    // UTF-8 Unicode-aware (noms suisses Müller, École, René, Sàrl).
    let common_prefix = reference
        .chars()
        .zip(number.chars())
        .take_while(|(a, b)| a == b)
        .count();
    if common_prefix >= 4 { 0.5 } else { 0.0 }
}

/// Un nom préparé pour la comparaison : ses formes se calculent une fois, non à
/// chaque nom qu'on lui compare.
#[derive(Debug, Clone)]
pub struct PreparedName {
    /// Le nom, sous la forme de [`normalize`].
    normalized: String,
    /// Ses mots ([`name_words`]).
    words: Vec<String>,
}

impl PreparedName {
    pub fn of(name: &str) -> Self {
        Self {
            normalized: normalize(name),
            words: name_words(name),
        }
    }
}

/// La contenance, dans un sens ou dans l'autre, du nom du payeur et de celui du
/// contact, tous deux sous la forme de [`normalize`].
fn containment_score(tx_norm: &str, contact_norm: &str) -> f64 {
    if tx_norm.is_empty() || contact_norm.is_empty() {
        return 0.0;
    }
    // H4 Pass 1 : bidirectionnel — CAMT.053 contient souvent un nom
    // plus long (ville/forme juridique) que `contact.name`, mais
    // l'inverse est aussi possible. Trade-off documenté L28
    // (false positives entre formes juridiques courtes).
    if tx_norm.contains(contact_norm) || contact_norm.contains(tx_norm) {
        1.0
    } else {
        0.0
    }
}

/// La note du nom du payeur pour une facture client (Story 116-6, AC-2). Ferme
/// (`1.0`) : l'un des deux noms contient l'autre en mots entiers, ou ils ont les
/// mêmes mots ([`name_words`]), répétitions comprises. Douteux (`0.5`), l'écran
/// fait confirmer : l'un contient l'autre à l'intérieur d'un mot, ou tous les
/// mots du nom le plus court, deux au moins, sont dans l'autre. Sinon, ou si un
/// nom est vide : `0.0`.
fn payer_name_score(payment: &PaymentTexts, contact_name: &str) -> f64 {
    prepared_name_score(&payment.payer, &normalize(contact_name), || {
        Cow::Owned(name_words(contact_name))
    })
}

/// Le noyau de [`payer_name_score`], sur des noms préparés. `contact_words` n'est
/// appelée que si la contenance en mots entiers ne suffit pas.
fn prepared_name_score<'c>(
    payer: &PreparedName,
    contact_norm: &str,
    contact_words: impl FnOnce() -> Cow<'c, [String]>,
) -> f64 {
    if payer.normalized.is_empty() || contact_norm.is_empty() {
        return 0.0;
    }
    if contains_whole(&payer.normalized, contact_norm)
        || contains_whole(contact_norm, &payer.normalized)
    {
        return 1.0;
    }
    let contact_words: &[String] = &contact_words();
    let (short, long) = if payer.words.len() <= contact_words.len() {
        (payer.words.as_slice(), contact_words)
    } else {
        (contact_words, payer.words.as_slice())
    };
    let included = !short.is_empty() && includes_words(long, short);
    if included && short.len() == long.len() {
        1.0
    } else if (included && short.len() >= DOUBTFUL_NAME_MIN_WORDS)
        || containment_score(&payer.normalized, contact_norm) > 0.0
    {
        0.5
    } else {
        0.0
    }
}

/// Un contact dont le nom se compare à celui du payeur d'un loyer ([`rent_payer`]).
#[derive(Debug, Clone)]
pub struct KnownContact {
    name: String,
    /// Coché *Client*, actif ou archivé.
    is_customer: bool,
    prepared: PreparedName,
}

impl KnownContact {
    pub fn new(name: String, is_customer: bool) -> Self {
        Self {
            prepared: PreparedName::of(&name),
            name,
            is_customer,
        }
    }
}

/// Qui paie un loyer, d'après le nom du payeur ([`rent_payer`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RentPayer {
    /// Ni quelqu'un au bail, ni un autre client.
    Unknown,
    /// Le locataire, ou une personne du bail.
    OnLease,
    /// Le client de ce nom, étranger au bail.
    OtherCustomer(String),
}

/// Le nom d'un contact, comparé à celui du payeur.
struct ComparedName<'a> {
    contact: &'a KnownContact,
    /// La note de [`payer_name_score`].
    score: f64,
    /// Les mots communs avec le payeur, répétitions comprises.
    common: usize,
}

impl<'a> ComparedName<'a> {
    /// `None` si la note est nulle : les mots communs ne se comptent pas.
    fn of(payer: &PreparedName, contact: &'a KnownContact) -> Option<Self> {
        let PreparedName { normalized, words } = &contact.prepared;
        let score = prepared_name_score(payer, normalized, || Cow::Borrowed(words));
        (score > 0.0).then(|| Self {
            contact,
            score,
            common: common_words(&payer.words, words),
        })
    }

    /// Reconnu avec certitude ?
    fn is_firm(&self) -> bool {
        self.score == 1.0
    }

    /// Les mots du nom que le payeur n'a pas.
    fn extra(&self) -> usize {
        self.contact.prepared.words.len() - self.common
    }
}

/// Qui paie le loyer du locataire `tenant`, d'après le nom du payeur ? (Story 116-2c,
/// AC-1 : la règle complète, et la table des noms qu'éprouve `nom_le_plus_precis`.)
///
/// `parties` : les personnes notées dans le bail ; `contacts` : les clients de la société,
/// le locataire et ces personnes. Un contact du bail ne compte jamais parmi les clients
/// absents, même coché *Client*.
///
/// - Quelqu'un au bail est reconnu : lui, sauf si un client absent a **plus** de mots
///   communs avec le payeur, ou autant s'il est reconnu et qu'aucun de ces noms du bail
///   n'est en entier chez le payeur ;
/// - sinon, le nom du locataire est douteux : [`RentPayer::Unknown`] ;
/// - sinon, un client absent, reconnu ou douteux ; à défaut, [`RentPayer::Unknown`].
pub fn rent_payer(
    payer: &PreparedName,
    tenant: i64,
    parties: &[i64],
    contacts: &BTreeMap<i64, KnownContact>,
) -> RentPayer {
    let compared = |id: &i64| ComparedName::of(payer, contacts.get(id)?);
    let tenant_name = compared(&tenant);
    let tenant_is_doubtful = tenant_name.as_ref().is_some_and(|c| !c.is_firm());
    let recognised: Vec<_> = tenant_name
        .into_iter()
        .chain(parties.iter().filter_map(compared))
        .filter(ComparedName::is_firm)
        .collect();
    // Le client absent à nommer : les mots communs, la note, le moins de mots en trop, le
    // plus petit identifiant.
    let absent = contacts
        .iter()
        .filter(|(id, c)| c.is_customer && **id != tenant && !parties.contains(id))
        .filter_map(|(id, c)| Some((id, ComparedName::of(payer, c)?)))
        .max_by(|(id_a, a), (id_b, b)| {
            a.common
                .cmp(&b.common)
                .then_with(|| a.score.total_cmp(&b.score))
                .then_with(|| b.extra().cmp(&a.extra()))
                .then_with(|| id_b.cmp(id_a))
        })
        .map(|(_, c)| c);
    let other = |c: ComparedName| RentPayer::OtherCustomer(c.contact.name.clone());

    let Some(best) = recognised.iter().map(|c| c.common).max() else {
        return match absent {
            Some(c) if !tenant_is_doubtful => other(c),
            _ => RentPayer::Unknown,
        };
    };
    let lease_name_is_whole = recognised
        .iter()
        .any(|c| c.common == best && includes_words(&payer.words, &c.contact.prepared.words));
    match absent {
        Some(c) if c.common > best || (c.common == best && c.is_firm() && !lease_name_is_whole) => {
            other(c)
        }
        _ => RentPayer::OnLease,
    }
}

/// `long` contient-il `short` en mots entiers (Story 116-6, AC-2.2) ? Une au
/// moins de ses occurrences ne coupe aucun mot : à chaque bord, `short` ou ce
/// qui le touche n'est ni lettre ni chiffre. Un accent écrit à part (forme
/// décomposée) fait partie de sa lettre.
fn contains_whole(long: &str, short: &str) -> bool {
    let part_of_word = |c: char| c.is_alphanumeric() || strip_accents(&c.to_string()).is_empty();
    let alnum = |c: Option<char>| c.is_some_and(part_of_word);
    let (first, last) = (
        alnum(short.chars().next()),
        alnum(short.chars().next_back()),
    );
    long.char_indices().any(|(at, _)| {
        long[at..].strip_prefix(short).is_some_and(|after| {
            !(first && alnum(long[..at].chars().next_back()))
                && !(last && alnum(after.chars().next()))
        })
    })
}

/// Nombre minimal de mots communs d'un nom douteux (Story 116-6, AC-2).
const DOUBTFUL_NAME_MIN_WORDS: usize = 2;

/// Tous les mots de `short`, répétitions comprises, sont-ils dans `long` ?
fn includes_words(long: &[String], short: &[String]) -> bool {
    short.iter().all(|word| {
        let count = |words: &[String]| words.iter().filter(|w| *w == word).count();
        count(short) <= count(long)
    })
}

/// Combien de mots les deux noms ont-ils en commun, répétitions comprises ?
fn common_words(payer: &[String], name: &[String]) -> usize {
    let mut left: Vec<&String> = payer.iter().collect();
    name.iter()
        .filter(|word| {
            let at = left.iter().position(|w| w == word);
            at.map(|i| left.swap_remove(i)).is_some()
        })
        .count()
}

/// Compte les découpes de noms, pour les tests qui bornent leur nombre
/// (Stories 116-6 et 116-2c). Hors des tests, ne fait rien.
#[cfg(test)]
fn count_name_words_call() {
    tests::NAME_WORDS_CALLS.with(|n| n.set(n.get() + 1));
}

#[cfg(not(test))]
fn count_name_words_call() {}

/// Les mots d'un nom (Story 116-6, AC-1) : accents retirés, minuscules, `ß`
/// devenu `ss`, `œ` `oe`, `æ` `ae`, puis `ae`, `oe`, `ue` ramenés à `a`, `o`,
/// `u` — « Müller », « Mueller » et « Muller » donnent le même mot. Tout ce qui
/// n'est ni lettre ni chiffre sépare.
fn name_words(name: &str) -> Vec<String> {
    count_name_words_call();
    let mut words = Vec::new();
    let mut word = String::new();
    let mut previous = ' ';
    let letters = strip_accents(name).to_lowercase();
    let expanded = letters.chars().flat_map(|c| match c {
        'ß' => ['s', 's'].into_iter().take(2),
        'œ' => ['o', 'e'].into_iter().take(2),
        'æ' => ['a', 'e'].into_iter().take(2),
        _ => [c, c].into_iter().take(1),
    });
    for c in expanded {
        if !c.is_alphanumeric() {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        } else if !(c == 'e' && matches!(previous, 'a' | 'o' | 'u')) {
            word.push(c);
        }
        previous = c;
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// Nombre minimal de lettres et de chiffres d'un numéro de facture client
/// cherché dans un texte libre (Story 116-5, AC-2).
const CITED_NUMBER_MIN_ALNUM: usize = 6;

/// Les séparateurs qu'un numéro de facture peut contenir : suivis d'une lettre
/// ou d'un chiffre, ils prolongent le numéro (Story 116-5, AC-1) ; le point,
/// d'un chiffre seulement ([`is_border`]).
const NUMBER_SEPARATORS: [char; 5] = ['-', '_', '/', '.', '#'];

/// Un numéro de facture se cherche-t-il dans un texte libre (AC-2) ? Il lui
/// faut une lettre, et [`CITED_NUMBER_MIN_ALNUM`] lettres ou chiffres en tout :
/// « 2026-12 » est aussi un mois, « 20260112 » une date, « F1 » peut être
/// n'importe quoi. La référence retenue par `coalesce` n'exige rien de tel.
fn is_searchable_number(number: &str) -> bool {
    number.chars().any(char::is_alphabetic)
        && number.chars().filter(|c| c.is_alphanumeric()).count() >= CITED_NUMBER_MIN_ALNUM
}

/// Le texte cite-t-il ce numéro de facture, **complet et bordé** (Story 116-5,
/// AC-1) ? Casse indifférente, suites de blancs ramenées à une espace.
///
/// Vrai si au moins une occurrence entière est telle que, avant comme après,
/// le caractère voisin n'est ni une lettre ni un chiffre, et, si ce voisin est
/// un séparateur de numéro (`- _ / . #`), que le caractère suivant dans la même
/// direction n'en est pas un non plus ; après un point, seul un chiffre compte.
/// « F-2026-1. », « Nr.F-2026-1 » et « F-2026-1.Merci » citent F-2026-1 ;
/// « F-2026-12 », « F-2026-1/2 », « F-2026-1.2 » et « AF-2026-1 » non.
pub fn cites_number(text: &str, number: &str) -> bool {
    cites(&searchable(text), &searchable(number))
}

/// [`cites_number`] sur deux textes déjà passés par [`searchable`].
fn cites(text: &str, number: &str) -> bool {
    let Some(first) = number.chars().next() else {
        return false;
    };
    let mut from = 0;
    while let Some(found) = text[from..].find(number) {
        let start = from + found;
        if is_border(text[..start].chars().rev()) && is_border(text[start + number.len()..].chars())
        {
            return true;
        }
        // Un caractère plus loin, non après l'occurrence : deux peuvent se
        // chevaucher.
        from = start + first.len_utf8();
    }
    false
}

/// Les caractères qui suivent un numéro, dans une direction, le bordent-ils ?
/// Un point devant une lettre borde : il finit une abréviation ou une phrase.
fn is_border(mut outward: impl Iterator<Item = char>) -> bool {
    match outward.next() {
        None => true,
        Some(c) if c.is_alphanumeric() => false,
        Some('.') => outward.next().is_none_or(|c| !c.is_numeric()),
        Some(c) if NUMBER_SEPARATORS.contains(&c) => {
            outward.next().is_none_or(|c| !c.is_alphanumeric())
        }
        Some(_) => true,
    }
}

/// Minuscules, suites de blancs ramenées à une espace, celles des extrémités
/// retirées.
fn searchable(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for word in s.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.extend(word.chars().flat_map(char::to_lowercase));
    }
    out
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
            lease_id: None,
            lease_kind: None,
            lease_period_start: None,
            lease_period_end: None,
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
        let mut tx = make_tx(dec!(100.00), Some("REF-X"), Some("ACME"));
        // Story 116-5 — une communication longue (140 caractères, la borne d'un
        // `Ustrd`), qui ne cite aucune candidate : le pire cas de la recherche.
        tx.details = "Paiement INV-2026 du mois, merci. ".repeat(5)[..140].to_string();
        let candidates: Vec<(Invoice, Option<Contact>, Decimal)> = (0..500)
            .map(|i| {
                cand(
                    make_invoice(i, dec!(100.00), Some(&format!("INV-2026-{i:04}")), i),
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

    /// AC 7 — ce qui n'est pas une QRR Kesh valide se juge par le numéro de la
    /// facture (repli), non par la lecture de la QRR : une chaîne de 27
    /// chiffres au contrôle faux, ou une référence SCOR. Le numéro n'y est
    /// qu'un fragment : la demi-note, depuis la Story 116-5 (AC-9).
    #[test]
    fn what_is_not_a_valid_qrr_is_judged_by_the_number() {
        // 27 chiffres, contrôle faux (le bon est 6) ; contient « 00031 ».
        let bad_check = "000000000000100000000003147";
        assert!(bad_check.contains("00031"));
        assert!(matches!(read_qrr(bad_check), QrrReading::NotAQrr));
        let tx = make_tx(dec!(250.00), Some(bad_check), None);
        assert_eq!(
            reference_scores(&tx, vec![client_invoice(1, 314, Some("00031"))]),
            vec![(314, 0.5)]
        );
        // SCOR : le numéro de la facture y figure.
        let scor = "RF18539007547034";
        assert!(matches!(read_qrr(scor), QrrReading::NotAQrr));
        let tx = make_tx(dec!(250.00), Some(scor), None);
        assert_eq!(
            reference_scores(&tx, vec![client_invoice(1, 314, Some("5390075"))]),
            vec![(314, 0.5)]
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
    /// une facture de Kesh, le motif libre compte s'il porte le numéro complet (116-5).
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
            1.0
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

    /// AC5 — une facture de Kesh garde sa règle, celle de la Story 116-5 : numéro
    /// complet, sinon morceau ou début commun à 0.5. Y compris si son original est joint
    /// (`pdf_origin`), sans avoir été créée comme externe.
    #[test]
    fn une_facture_de_kesh_garde_sa_note() {
        let kesh = |numero: &str| {
            let mut inv = client_invoice(1, 1, Some(numero));
            inv.pdf_origin = kesh_db::entities::invoice::PdfOrigin::External;
            inv
        };
        assert_eq!(note("Facture 2026-118", kesh("2026-118")), 1.0);
        assert_eq!(note("RF12539007547034", kesh("12")), 0.5);
        assert_eq!(note("12026-118", kesh("2026-118")), 0.5);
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

    // -----------------------------------------------------------------------
    // Story 116-5 (#223) — le numéro de facture dans la communication
    // -----------------------------------------------------------------------

    /// Une transaction de 250.00 sans référence, qui porte `details`.
    fn tx_with_details(details: &str) -> BankTransaction {
        let mut tx = make_tx(dec!(250.00), None, None);
        tx.details = details.to_string();
        tx
    }

    /// La note de référence d'une facture client numérotée `number`.
    fn score_of(tx: &BankTransaction, number: &str) -> f64 {
        client_invoice(1, 11, Some(number)).reference_score(&PaymentTexts::of(tx))
    }

    /// AC-1, AC-3 — la communication « Facture F-… » que Kesh imprime lui-même
    /// désigne la facture.
    #[test]
    fn numero_complet_dans_la_communication() {
        for details in [
            "Facture F-2026-0012",
            "F-2026-0012",
            "Loyer, F-2026-0012, merci",
            "(F-2026-0012)",
        ] {
            assert!(cites_number(details, "F-2026-0012"), "{details}");
            assert_eq!(
                score_of(&tx_with_details(details), "F-2026-0012"),
                1.0,
                "{details}"
            );
        }
        assert_eq!(score_of(&tx_with_details(""), "F-2026-0012"), 0.0);
        assert!(
            !cites_number("Facture", ""),
            "un numéro vide n'est jamais cité"
        );
        assert!(!cites_number("Facture", "  "));
    }

    /// AC-1 — ni fragment, ni numéro plus long, des deux côtés.
    #[test]
    fn numero_plus_long_non_reconnu() {
        for (details, number) in [
            ("Facture F-2026-12", "F-2026-1"),
            ("Facture F-2026-1", "F-2026-12"),
            ("Facture AF-2026-1", "F-2026-1"),
            ("Facture A-F-2026-1", "F-2026-1"),
            ("Facture F-2026-1a", "F-2026-1"),
            ("Facture F-2026-1-3", "F-2026-1"),
        ] {
            assert!(!cites_number(details, number), "{details} / {number}");
            assert_eq!(
                score_of(&tx_with_details(details), number),
                0.0,
                "{details} / {number}"
            );
        }
    }

    /// AC-1 — un séparateur que rien ne suit ne fait pas partie du numéro.
    #[test]
    fn ponctuation_de_fin_admise() {
        for details in [
            "Facture F-2026-1.",
            "Facture F-2026-1. Merci",
            "Facture F-2026-1/",
            "Facture F-2026-1 / mai",
            "#F-2026-1",
            "- F-2026-1 -",
            "Facture F-2026-1, F-2026-3",
            "Facture:F-2026-1;",
        ] {
            // « #F » : le « # » n'est précédé de rien.
            assert_eq!(
                score_of(&tx_with_details(details), "F-2026-1"),
                1.0,
                "{details}"
            );
        }
    }

    /// AC-1 — un séparateur suivi d'une lettre ou d'un chiffre prolonge le
    /// numéro, avant comme après.
    #[test]
    fn suffixe_apres_barre_refuse() {
        for details in [
            "F-2026-1/2",
            "F-2026-1-b",
            "F-2026-1.2",
            "F-2026-1_2",
            "F-2026-1#2",
            "INV/F-2026-1",
            "F-2026-1/F-2026-2",
        ] {
            assert_eq!(
                score_of(&tx_with_details(details), "F-2026-1"),
                0.0,
                "{details}"
            );
        }
    }

    /// AC-1 — un point ne prolonge le numéro que devant un chiffre : une
    /// abréviation ou une phrase collée le laisse reconnaître. Les autres
    /// séparateurs prolongent devant une lettre comme devant un chiffre.
    #[test]
    fn point_devant_une_lettre_ne_prolonge_pas() {
        let score = |details: &str| score_of(&tx_with_details(details), "F-2026-118");
        for details in ["Nr.F-2026-118", "F-2026-118.Merci", "Nr.F-2026-118.Merci"] {
            assert_eq!(score(details), 1.0, "{details}");
        }
        for details in [
            "F-2026-118.2",
            "5.F-2026-118",
            "Nr-F-2026-118",
            "F-2026-118-b",
            "F-2026-118/b",
            "F-2026-118_b",
            "F-2026-118#b",
        ] {
            assert_eq!(score(details), 0.0, "{details}");
        }
    }

    /// AC-2 — un numéro sans lettre peut être un mois ou une date : il n'est
    /// pas cherché dans un texte libre, ni dans un champ que `coalesce` écarte.
    #[test]
    fn numero_sans_lettre_non_cherche() {
        for number in ["2026-0012", "20260112"] {
            assert!(cites_number(&format!("Facture {number}"), number));
            let mut tx = tx_with_details(&format!("Facture {number}"));
            assert_eq!(score_of(&tx, number), 0.0, "{number}");
            tx.reference = Some("NOTPROVIDED".into());
            tx.end_to_end_id = Some(number.into());
            assert_eq!(score_of(&tx, number), 0.0, "{number}, champ écarté");
        }
    }

    /// AC-2 — six lettres ou chiffres au moins, séparateurs non comptés.
    #[test]
    fn numero_court_non_cherche() {
        for number in ["F1", "F-1234", "F-20/26"] {
            assert_eq!(
                score_of(&tx_with_details(&format!("Facture {number}")), number),
                0.0,
                "{number}"
            );
        }
        assert_eq!(
            score_of(&tx_with_details("Facture F-12345"), "F-12345"),
            1.0
        );
    }

    /// AC-1 — la casse et les suites de blancs ne comptent pas, des deux côtés.
    #[test]
    fn casse_et_blancs_indifferents() {
        assert_eq!(
            score_of(&tx_with_details("facture f-2026-0012"), "F-2026-0012"),
            1.0
        );
        assert_eq!(
            score_of(&tx_with_details("FACTURE F-2026-0012"), "f-2026-0012"),
            1.0
        );
        for details in ["Loyer 2026 0012", "loyer  2026\u{00A0}\t0012 merci"] {
            assert_eq!(
                score_of(&tx_with_details(details), "Loyer  2026 0012"),
                1.0,
                "{details:?}"
            );
        }
        // Un blanc absent n'est pas un blanc de trop.
        assert_eq!(
            score_of(&tx_with_details("Loyer20260012"), "Loyer 2026 0012"),
            0.0
        );
    }

    /// AC-1 — le voisinage se lit par caractères, jamais par octets.
    #[test]
    fn texte_non_ascii_autour_du_numero() {
        for (details, attendu) in [
            ("Loyer à régler – F-2026-0012 – été", 1.0),
            ("«F-2026-0012»", 1.0),
            ("éF-2026-0012", 0.0),
            ("F-2026-0012é", 0.0),
            ("İ F-2026-0012", 1.0),
        ] {
            assert_eq!(
                score_of(&tx_with_details(details), "F-2026-0012"),
                attendu,
                "{details}"
            );
        }
        assert_eq!(
            score_of(&tx_with_details("Reçu ÉTÉ-2026-7"), "été-2026-7"),
            1.0
        );
        // Une première occurrence refusée, puis la bonne : la recherche repart
        // après un caractère entier, ici de deux octets.
        assert_eq!(
            score_of(&tx_with_details("été-2026-71 été-2026-7"), "été-2026-7"),
            1.0
        );
    }

    /// AC-3, AC-5 — une référence sans rapport ne masque ni la communication,
    /// ni les champs que `coalesce` laisse de côté.
    #[test]
    fn reference_sans_rapport_ne_masque_plus() {
        for unrelated in ["NOTPROVIDED", "ZKB-998877-2026", "F-2026-9999"] {
            let mut in_details = tx_with_details("Facture F-2026-0012");
            in_details.reference = Some(unrelated.into());
            assert_eq!(score_of(&in_details, "F-2026-0012"), 1.0, "{unrelated}");

            let mut in_eid = make_tx(dec!(250.00), Some(unrelated), None);
            in_eid.end_to_end_id = Some("F-2026-0012".into());
            assert_eq!(score_of(&in_eid, "F-2026-0012"), 1.0, "{unrelated}");

            let mut in_tid = make_tx(dec!(250.00), Some(unrelated), None);
            in_tid.transaction_id = Some("F-2026-0012".into());
            assert_eq!(score_of(&in_tid, "F-2026-0012"), 1.0, "{unrelated}");
        }
        // Chaque champ pour soi : un numéro ne se reconstitue pas de deux champs.
        let mut split = tx_with_details("0012");
        split.reference = Some("NOTPROVIDED".into());
        split.end_to_end_id = Some("F-2026".into());
        assert_eq!(score_of(&split, "F-2026 0012"), 0.0);
    }

    /// AC-4 — une QRR valide juge seule : la communication n'est pas lue, que
    /// la QRR désigne une autre facture ou un autre créancier.
    #[test]
    fn qrr_d_une_autre_facture_prime() {
        for qrr in [QRR_1_314, QRR_1_999, QRR_2_314, QRR_SIX] {
            let mut tx = tx_with_details("Facture F-2026-0012");
            tx.reference = Some(qrr.into());
            assert_eq!(score_of(&tx, "F-2026-0012"), 0.0, "{qrr}");
        }
        let mut tx = tx_with_details("Facture F-2026-0099");
        tx.reference = Some(QRR_1_11.into());
        assert_eq!(score_of(&tx, "F-2026-0012"), 1.0, "la QRR de la facture");
    }

    /// AC-6 — chaque facture citée reçoit la note pleine ; le montant départage,
    /// puis l'ordre d'imputation. « F-2026-12 F-2026-1 » cite les deux : la
    /// première rencontre de « F-2026-1 » est un fragment, la seconde non.
    #[test]
    fn deux_numeros_cites() {
        let tx = tx_with_details("F-2026-12 F-2026-1");
        assert_eq!(score_of(&tx, "F-2026-12"), 1.0);
        assert_eq!(score_of(&tx, "F-2026-1"), 1.0);

        let mut other_amount = client_invoice(1, 10, Some("F-2026-12"));
        other_amount.total_amount = dec!(249.97);
        let p = propose_matches(
            &tx,
            &[
                cand(other_amount, None),
                cand(client_invoice(1, 11, Some("F-2026-1")), None),
                cand(client_invoice(1, 12, Some("F-2026-3")), None),
            ],
        );
        assert_eq!(
            p.iter()
                .map(|p| (p.document_id, p.score.reference_score))
                .collect::<Vec<_>>(),
            vec![(11, 1.0), (12, 0.0), (10, 1.0)],
            "le montant exact d'abord ; la note pleine à chaque facture citée"
        );
    }

    /// AC-8 — les factures fournisseur gardent leurs règles : ni la
    /// communication, ni un champ écarté, ni un numéro bordé dans la référence.
    #[test]
    fn fournisseur_inchange() {
        let supplier = || make_supplier_invoice(70, dec!(250.00), Some("RE-2026-0012"), None);
        let mut tx = tx_with_details("Paiement RE-2026-0012");
        tx.amount = dec!(-250.00);
        assert_eq!(
            supplier().reference_score(&PaymentTexts::of(&tx)),
            0.0,
            "communication"
        );
        tx.reference = Some("NOTPROVIDED".into());
        tx.end_to_end_id = Some("RE-2026-0012".into());
        assert_eq!(
            supplier().reference_score(&PaymentTexts::of(&tx)),
            0.0,
            "champ écarté"
        );
        tx.reference = Some("Paiement RE-2026-0012".into());
        assert_eq!(
            supplier().reference_score(&PaymentTexts::of(&tx)),
            0.0,
            "numéro bordé"
        );
        tx.reference = Some("re-2026-0012".into());
        assert_eq!(
            supplier().reference_score(&PaymentTexts::of(&tx)),
            1.0,
            "égalité, comme avant"
        );
    }

    /// AC-9 — un fragment dans la référence, dans un sens ou dans l'autre, ne
    /// vaut plus que la demi-note, comme un début commun de quatre caractères.
    #[test]
    fn fragment_dans_la_reference_demi_note() {
        for (reference, number, attendu) in [
            ("F-2026-12", "F-2026-1", 0.5),  // la référence contient le numéro
            ("F-2026-1", "F-2026-12", 0.5),  // le numéro contient la référence
            ("2026", "F-2026-0001", 0.5),    // l'année seule
            ("1", "F-2026-0001", 0.5),       // un chiffre
            ("XF-2026-1", "F-2026-1", 0.5),  // collé à une lettre
            ("F-2026-XYZ", "F-2026-1", 0.5), // début commun
            ("ABC", "F-2026-1", 0.0),
        ] {
            let tx = make_tx(dec!(250.00), Some(reference), None);
            assert_eq!(score_of(&tx, number), attendu, "{reference} / {number}");
        }
    }

    /// AC-9 — dans la référence retenue, le numéro complet suffit, sans lettre
    /// ni longueur exigées, où que `coalesce` l'ait trouvée.
    #[test]
    fn numero_complet_sans_lettre_dans_la_reference_note_pleine() {
        for number in ["20260012", "2026-0012", "12", "F1", "F-2026-0012"] {
            for reference in [
                number.to_string(),
                format!("Paiement {number}"),
                format!(" {number}. "),
            ] {
                let tx = make_tx(dec!(250.00), Some(&reference), None);
                assert_eq!(score_of(&tx, number), 1.0, "{reference:?}");
            }
            let mut tx = make_tx(dec!(250.00), None, None);
            tx.end_to_end_id = Some(number.into());
            assert_eq!(score_of(&tx, number), 1.0, "{number}, end_to_end_id retenu");
        }
    }
    // -----------------------------------------------------------------------
    // Story 116-6 (#223) — le nom du payeur
    // -----------------------------------------------------------------------

    /// La note de contact du client `contact` pour un paiement de `payer`.
    fn name_score(payer: &str, contact: &str) -> f64 {
        let tx = make_tx(dec!(1.00), None, Some(payer));
        let invoice = make_invoice(1, dec!(2.00), None, 50);
        // Une note nulle partout écarte la facture : pas de proposition.
        propose_matches(&tx, &[cand(invoice, Some(make_contact(50, contact)))])
            .first()
            .map_or(0.0, |p| p.score.contact_score)
    }

    /// AC-2.4 — les mêmes mots, dans un autre ordre ou sans accents : ferme.
    #[test]
    fn ordre_des_mots_indifferent() {
        for payer in ["Müller Anna", "Muller Anna", "MUELLER, ANNA", "anna-muller"] {
            assert_eq!(name_score(payer, "Anna Müller"), 1.0, "{payer}");
        }
        // Répétitions comprises : « Anna Anna Rossi » n'a pas les mots de « Rossi Anna ».
        assert_eq!(name_score("Rossi Anna Anna", "Anna Rossi"), 0.5);
    }

    /// AC-2.5 — tous les mots du plus court, deux au moins : douteux, dans les
    /// deux sens.
    #[test]
    fn mot_en_plus_ou_en_moins_douteux() {
        for (payer, contact) in [
            ("Müller Anna, Rossi Marc", "Anna Müller"),
            ("Muller Anna", "Anna Maria Müller"),
        ] {
            assert_eq!(name_score(payer, contact), 0.5, "{payer} / {contact}");
            assert_eq!(name_score(contact, payer), 0.5, "{contact} / {payer}");
        }
    }

    /// AC-1 — « u » suivi d'un tréma combinant vaut « ü ».
    #[test]
    fn lettre_decomposee_equivalente() {
        assert_eq!(name_score("Mu\u{0308}ller Anna", "Anna Müller"), 1.0);
        assert_eq!(name_score("Anna Mu\u{0308}ller", "Anna Müller"), 1.0);
    }

    /// AC-1 — les lettres équivalentes, accents retirés.
    #[test]
    fn muller_mueller_muller_equivalents() {
        for name in ["Müller", "Mueller", "Muller", "MÜLLER"] {
            assert_eq!(name_score(name, "Müller"), 1.0, "{name}");
            assert_eq!(name_score("Mueller", name), 1.0, "{name}");
        }
        assert_eq!(name_score("Strauss Jorg", "Jörg Strauß"), 1.0);
        assert_eq!(name_score("Coeur Leon", "Léon Cœur"), 1.0);
        assert_eq!(name_score("Laetitia Rey", "Rey Lætitia"), 1.0);
    }

    /// Les deux sens de [`name_score`].
    fn both_ways(a: &str, b: &str) -> [f64; 2] {
        [name_score(a, b), name_score(b, a)]
    }

    /// AC-2.2 — un nom contenu en mots entiers reste ferme : ni lettre ni
    /// chiffre ne le prolonge.
    #[test]
    fn contenance_en_mots_entiers_ferme() {
        for (a, b) in [
            ("Herr Peter Muster", "Peter Muster"),
            ("Martin", "Martin Dupont"),
            ("Dupont", "Jean-Pierre Dupont"),
            ("Jean", "Jean-Pierre Dupont"),
            ("Anna Rossi", "Anna Rossi-Weber"),
            ("Brien", "Pat O'Brien"),
            ("Brien", "Pat O’Brien"),
            ("Élodie", "Élodie Müller"),
            ("Müller SA", "Müller SA, Vevey"),
            ("Müller S.A", "Müller S.A."),
            // Une occurrence dans un mot n'efface pas l'occurrence entière.
            ("Anna", "Joanna Anna"),
        ] {
            assert_eq!(both_ways(a, b), [1.0, 1.0], "{a} / {b}");
        }
    }

    /// AC-2.5 (D5) — contenu seulement à l'intérieur d'un mot : douteux, jamais
    /// nul. Les noms collés ou coupés par la banque en sont.
    #[test]
    fn contenance_dans_un_mot_douteuse() {
        for (a, b) in [
            ("Joanna Rossi", "Anna Rossi"),
            ("Anna Rossi", "Anna Rossini"),
            ("Anna", "Joanna"),
            ("Lodie Rey", "Élodie Rey"),
            ("Éric", "Frédéric-Éricsson"),
            ("Rossi SA", "Rossi Sanitaire"),
            ("Garage 1", "Garage 12"),
            // Un tréma écrit à part (U+0308) fait partie de sa lettre.
            ("Andre Mu", "Andre Mu\u{308}ller"),
            ("DUPONTMARTIN", "Dupont"),
            ("DUPONTMARTIN", "Martin"),
            ("Anna Maria Mül", "Anna Maria Müller"),
            ("Transports Rossi & Fi", "Transports Rossi & Fils SA"),
        ] {
            assert_eq!(both_ways(a, b), [0.5, 0.5], "{a} / {b}");
        }
    }

    /// AC-2.4 avant AC-2.5 — les mêmes mots restent fermes, la contenance
    /// tombât-elle dans un mot.
    #[test]
    fn memes_mots_fermes_malgre_la_contenance_dans_un_mot() {
        assert_eq!(both_ways("Anna Mü", "Anna Müe"), [1.0, 1.0]);
    }

    /// D5 — un nom douteux ne retire pas la facture des propositions, même
    /// quand le montant ne compte pas ; le fournisseur garde sa contenance.
    #[test]
    fn nom_dans_un_mot_reste_propose() {
        let tx = make_tx(dec!(100.02), None, Some("Joanna Rossi"));
        let contact = || Some(make_contact(1, "Anna Rossi"));
        let client = [cand(make_invoice(1, dec!(100.00), None, 1), contact())];
        assert_eq!(propose_matches(&tx, &client)[0].score.contact_score, 0.5);
        let supplier = make_supplier_invoice(1, dec!(100.00), None, None);
        let score = supplier.contact_score(&PaymentTexts::of(&tx), "Anna Rossi");
        assert_eq!(score, 1.0);
    }

    /// AC-2.6 — un seul mot commun ne suffit pas.
    #[test]
    fn un_seul_mot_commun_non_reconnu() {
        for payer in ["Müller Marc", "Muller"] {
            assert_eq!(name_score(payer, "Anna Müller"), 0.0, "{payer}");
        }
    }

    /// AC-2.5 — en mots entiers.
    #[test]
    fn mot_partiel_non_reconnu() {
        assert_eq!(name_score("Müller Annabelle", "Anna Müller"), 0.0);
    }

    /// AC-2.6 — deux mots communs, mais aucun nom n'inclut l'autre.
    #[test]
    fn deux_mots_communs_sans_inclusion_non_reconnu() {
        assert_eq!(name_score("Rossi Jean Müller", "Anna Müller Rossi"), 0.0);
    }

    /// AC-2.1, AC-2.3 — un nom vide ou sans aucun mot n'égale rien.
    #[test]
    fn noms_sans_mot_jamais_egaux() {
        for (payer, contact) in [("-", "..."), ("-", "Anna Rossi"), ("", "Anna Rossi")] {
            assert_eq!(name_score(payer, contact), 0.0, "{payer} / {contact}");
            assert_eq!(name_score(contact, payer), 0.0, "{contact} / {payer}");
        }
    }

    /// AC-2.4 — un contact d'un seul mot est ferme ou inconnu, jamais douteux.
    #[test]
    fn contact_d_un_seul_mot_jamais_douteux() {
        assert_eq!(name_score("Muller", "Müller"), 1.0);
        assert_eq!(name_score("Muller Anna", "Müller"), 0.0);
    }

    /// AC-3 — la forme juridique compte.
    #[test]
    fn entreprise_forme_juridique_exigee() {
        assert_eq!(name_score("Muller Sarl", "Müller Sàrl"), 1.0);
        assert_eq!(name_score("Muller Sarl", "Müller SA"), 0.0);
    }

    /// AC-10 — les factures fournisseur gardent la contenance seule.
    #[test]
    fn nom_fournisseur_inchange() {
        let score = |payer: &str| {
            let mut tx = make_tx(dec!(-250.00), None, Some(payer));
            tx.reference = Some("SANS-RAPPORT".into());
            propose_matches(
                &tx,
                &[(
                    make_supplier_invoice(70, dec!(250.00), None, None),
                    Some(make_contact(50, "Anna Müller")),
                    dec!(250.00),
                )],
            )[0]
            .score
            .contact_score
        };
        assert_eq!(score("Müller Anna"), 0.0);
        assert_eq!(score("Müller Anna, Rossi Marc"), 0.0);
        assert_eq!(score("Frau Anna Müller"), 1.0);
    }

    thread_local! {
        /// Les appels de [`name_words`] dans ce fil : le coût des noms, sans horloge.
        pub(super) static NAME_WORDS_CALLS: std::cell::Cell<usize> =
            const { std::cell::Cell::new(0) };
    }

    /// Story 116-6 — le coût des noms ne croît qu'avec les candidates : le nom du
    /// payeur se découpe une fois par transaction, celui d'un client une fois par
    /// candidate, et jamais quand la contenance suffit. Compté, non mesuré : une
    /// machine chargée n'y change rien.
    #[test]
    fn noms_decoupes_une_fois() {
        let calls = |payer: &str| {
            let tx = make_tx(dec!(100.00), None, Some(payer));
            let candidates: Vec<_> = (0..500)
                .map(|i| {
                    cand(
                        make_invoice(i, dec!(100.00), None, i),
                        Some(make_contact(i, &format!("Hélène Müller {i:04}"))),
                    )
                })
                .collect();
            NAME_WORDS_CALLS.with(|n| n.set(0));
            assert_eq!(propose_matches(&tx, &candidates).len(), 500);
            NAME_WORDS_CALLS.with(std::cell::Cell::get)
        };
        assert_eq!(calls("Müller Anna-Maria, Zürich"), 1 + 500);
        assert_eq!(calls("Hélène Müller"), 1);
    }

    // ----- Story 116-2c (#223) — qui paie un loyer -----

    /// Le locataire, puis les personnes du bail.
    const AU_BAIL: i64 = 1;
    /// Les clients absents du bail.
    const ABSENTS: i64 = 100;

    /// Le verdict pour `payer` : `au_bail`, locataire d'abord, dont `clients_au_bail` dit s'ils
    /// sont cochés *Client* ; `absents`, clients étrangers au bail.
    fn verdict(
        payer: &str,
        au_bail: &[&str],
        clients_au_bail: bool,
        absents: &[&str],
    ) -> RentPayer {
        let bail = (AU_BAIL..).zip(au_bail).map(|(id, n)| {
            let client = clients_au_bail || id == AU_BAIL;
            (id, KnownContact::new(n.to_string(), client))
        });
        let autres = (ABSENTS..)
            .zip(absents)
            .map(|(id, n)| (id, KnownContact::new(n.to_string(), true)));
        let contacts = bail.chain(autres).collect();
        let personnes: Vec<i64> = (AU_BAIL..).take(au_bail.len()).skip(1).collect();
        rent_payer(&PreparedName::of(payer), AU_BAIL, &personnes, &contacts)
    }

    fn autre(nom: &str) -> RentPayer {
        RentPayer::OtherCustomer(nom.to_string())
    }

    /// La table des noms de la fiche, ligne par ligne.
    #[test]
    fn nom_le_plus_precis() {
        enum Attendu {
            Rien,
            Confirmation,
            Douteux,
        }
        use Attendu::*;
        let table: [(&str, &[&str], &[&str], Attendu); 24] = [
            ("Muller", &["Muller"], &["Muller Sàrl"], Rien),
            ("Muller, 1003 Lausanne", &["Muller"], &["Muller Sàrl"], Rien),
            ("Muller Sàrl", &["Muller"], &["Muller Sàrl"], Confirmation),
            (
                "Muller Sàrl, 1003 Lausanne",
                &["Muller"],
                &["Muller Sàrl"],
                Confirmation,
            ),
            ("Muller", &["Muller Sàrl"], &["Muller"], Confirmation),
            (
                "Muller, 1003 Lausanne",
                &["Muller Sàrl"],
                &["Muller"],
                Confirmation,
            ),
            ("Muller Sàrl", &["Muller Sàrl"], &["Muller"], Rien),
            (
                "Muller Sàrl, 1003 Lausanne",
                &["Muller Sàrl"],
                &["Muller"],
                Rien,
            ),
            ("Muller", &["Muller Sàrl"], &["Muller SA"], Confirmation),
            (
                "Muller",
                &["Muller Sàrl"],
                &["Muller Sàrl Lausanne"],
                Confirmation,
            ),
            (
                "Anna Muster",
                &["Hans und Anna Muster"],
                &["Anna Muster"],
                Confirmation,
            ),
            (
                "Muster Hans und Anna",
                &["Hans und Anna Muster"],
                &["Anna Muster"],
                Rien,
            ),
            (
                "Muster Hans und Anna",
                &["Hans Muster", "Anna Muster"],
                &[],
                Douteux,
            ),
            (
                "Hans und Anna Muster",
                &["Hans Muster", "Anna Muster"],
                &[],
                Rien,
            ),
            (
                "Hans Muster, Bahnhofstrasse 1, 8001 Zürich",
                &["Hans Muster"],
                &["Anna Muster"],
                Rien,
            ),
            ("Hans Muster", &["Hans Muster"], &["Hans Muster"], Rien),
            (
                "Joanna Rossi",
                &["Duval", "Anna Rossi"],
                &["Joanna Rossi"],
                Confirmation,
            ),
            ("Joanna Rossi", &["Anna Rossi"], &["Joanna Rossi"], Douteux),
            (
                "Muller SARL Lausanne",
                &["Muller"],
                &["Muller Sàrl"],
                Confirmation,
            ),
            (
                "Regie Dupont SA Geneve",
                &["Dupont"],
                &["Régie Dupont SA"],
                Confirmation,
            ),
            (
                "Rossi Marco Lausanne",
                &["Rossi"],
                &["Marco Rossi"],
                Confirmation,
            ),
            ("MUSTER HANS", &["Hans Muster"], &["Hans Muster"], Rien),
            ("Hans Mueller", &["Hans Müller"], &["Hans Müller"], Rien),
            (
                "Anna Muller",
                &["Hans und Anna Muller"],
                &["Anna Maria Muller"],
                Rien,
            ),
        ];
        for (payer, au_bail, absents, attendu) in table {
            let attendu = match attendu {
                Rien => RentPayer::OnLease,
                Confirmation => autre(absents[0]),
                Douteux => {
                    // `doubtful_name` se pose sur le locataire au nom douteux.
                    assert_eq!(name_score(payer, au_bail[0]), 0.5, "{payer}");
                    RentPayer::Unknown
                }
            };
            assert_eq!(
                verdict(payer, au_bail, false, absents),
                attendu,
                "{payer} / {au_bail:?} / {absents:?}"
            );
        }
    }

    /// D2 — une personne du bail reconnue lève le doute sur le nom du locataire.
    #[test]
    fn personne_du_bail_reconnue() {
        let bail = ["Anna Rossi", "Joanna Rossi"];
        assert_eq!(name_score("Joanna Rossi", bail[0]), 0.5);
        for cliente in [false, true] {
            assert_eq!(
                verdict("Joanna Rossi", &bail, cliente, &[]),
                RentPayer::OnLease
            );
        }
    }

    /// AC-1 b — le locataire au nom douteux passe avant un client absent, même reconnu.
    #[test]
    fn locataire_douteux_inconnu() {
        for absent in ["Joanna Rossi", "Rossi Joanna Maria"] {
            assert!(name_score("Joanna Rossi", absent) > 0.0);
            assert_eq!(
                verdict("Joanna Rossi", &["Anna Rossi"], false, &[absent]),
                RentPayer::Unknown,
                "{absent}"
            );
        }
    }

    /// AC-1 c — un client absent au nom douteux suffit, qu'une personne du bail soit
    /// douteuse elle aussi ou non.
    #[test]
    fn client_absent_au_nom_douteux() {
        let (payer, absent) = ("Rossi Marco", "Marco Rossi Genève");
        assert_eq!(name_score(payer, absent), 0.5);
        assert_eq!(verdict(payer, &["Duval"], false, &[absent]), autre(absent));
        let personne = "Marco Antonio Rossi";
        assert_eq!(name_score(payer, personne), 0.5);
        assert_eq!(
            verdict(payer, &["Duval", personne], false, &[absent]),
            autre(absent)
        );
    }

    /// O5 — une personne du bail au nom douteux n'est pas reconnue.
    #[test]
    fn personne_du_bail_douteuse_ne_dispense_pas() {
        let bail = ["Duval", "Marco Rossi"];
        assert_eq!(name_score("Rossi Marco Lausanne", bail[1]), 0.5);
        assert_eq!(name_score("Rossi Marco Lausanne", bail[0]), 0.0);
        assert_eq!(
            verdict("Rossi Marco Lausanne", &bail, false, &[]),
            RentPayer::Unknown
        );
    }

    /// O2 — cochée *Client*, une personne du bail compte au bail, non parmi les absents.
    #[test]
    fn personne_du_bail_douteuse_et_cliente_n_est_pas_un_tiers() {
        assert_eq!(
            verdict("Rossi Marco Lausanne", &["Duval", "Marco Rossi"], true, &[]),
            RentPayer::Unknown
        );
    }

    /// Le client nommé : les mots communs, la note, les mots en trop, l'identifiant. Dans
    /// chaque cas, le perdant l'emporterait sur le critère suivant.
    #[test]
    fn client_retenu() {
        for (payer, absents, retenu, critere) in [
            (
                "Rossi Marco Lausanne",
                ["Rossi", "Marco Rossi"],
                "Marco Rossi",
                "mots communs",
            ),
            (
                "Anna Muller Rossi",
                ["Muller Anna", "Anna Muller"],
                "Anna Muller",
                "note",
            ),
            (
                "Anna Muller",
                ["Anna Muller Genève", "Anna Muller"],
                "Anna Muller",
                "mots en trop",
            ),
            (
                "Anna Muller",
                ["ANNA MULLER", "Anna Muller"],
                "ANNA MULLER",
                "identifiant",
            ),
        ] {
            assert_eq!(
                verdict(payer, &["Duval"], false, &absents),
                autre(retenu),
                "{critere}"
            );
        }
    }

    #[test]
    fn nom_vide_inconnu() {
        for payer in ["", "  "] {
            assert_eq!(
                verdict(payer, &["Duval", ""], true, &["", "Marco Rossi"]),
                RentPayer::Unknown
            );
        }
    }

    /// AC-5 — un nom de contact se découpe une fois pour la page, celui du payeur une fois
    /// par transaction.
    #[test]
    fn noms_des_contacts_prepares_une_fois() {
        NAME_WORDS_CALLS.with(|n| n.set(0));
        let contacts: BTreeMap<i64, KnownContact> = (1..=40)
            .map(|id| (id, KnownContact::new(format!("Client {id}"), true)))
            .collect();
        for i in 0..10 {
            let payer = PreparedName::of(&format!("Payeur {i} Client"));
            rent_payer(&payer, 1, &[2, 3], &contacts);
        }
        assert_eq!(NAME_WORDS_CALLS.with(std::cell::Cell::get), 40 + 10);
    }
}
