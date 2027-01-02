//! Backfill Rust du parc existant — Story 22-1 (#294/#295), décision **D6**.
//!
//! La migration `20260814000001` est du DDL pur : MariaDB ne sait ni
//! normaliser NFKC ni retirer un jeu ouvert de caractères invisibles, le
//! remplissage de `contacts.client_number_canonical` se fait donc ici, en
//! Rust, par [`backfill_client_number_canonical`] et sa variante tolérante, appelées
//! à **deux** endroits, les seuls où du Rust s'exécute :
//!
//! - au **boot** (`kesh-api/src/main.rs`, juste après `MIGRATOR.run`), par la
//!   variante **tolérante** [`reconcile_client_numbers_tolerant`] (Story
//!   106-1, #2049) : Kesh **démarre** malgré des fiches fautives, réconcilie
//!   les fiches saines et rend le rapport nominatif, que le démarrage journalise
//!   et que `GET /api/v1/admin/client-number-issues` relit à chaque appel
//!   ([`scan_client_numbers`]) ;
//! - en fin d'**import d'installation** (`admin.rs`, après
//!   `replay_post_restore_backfills`), par la version **stricte**
//!   [`backfill_client_number_canonical`] — un `.keshbackup` antérieur à la
//!   story arrive avec la colonne vide ; c'est l'esprit du garde-fou **P7**,
//!   tenu sans entrée au registre SQL. Un backup qui porte une fiche **active**
//!   en collision ou trop longue est refusé en `400` nominatif ; un contact
//!   **archivé** dont la forme normalisée dépasse 50 caractères est, lui,
//!   **sauté** partout (Story 106-1, #2133) : hors de l'unicité et incorrigible
//!   dans Kesh, il ne doit ni bloquer le démarrage ni faire refuser une
//!   sauvegarde.
//!
//! Depuis la passe 1 de revue, la fonction est une **réconciliation**, pas un
//! simple remplissage : elle recalcule la canonique de CHAQUE ligne porteuse
//! d'un numéro et répare toute valeur stockée divergente — une canonique
//! périmée (un `client_number` modifié par SQL direct sans sa canonique)
//! rouvrirait #294 en silence, l'index d'unicité ne comparant que la valeur
//! STOCKÉE. Idempotente : sur une base saine, zéro écriture.
//!
//! ⚠️ **Aucune écriture n'est auditée dans `audit_log`** — c'est la convention
//! des backfills du registre P7 (`post_restore.rs`), qui n'auditent pas non
//! plus : ce sont des opérations de MAINTENANCE DE SCHÉMA, pas des actions
//! utilisateur, et le boot n'a d'ailleurs aucun acteur à inscrire. *(Relevé en
//! passe 1 de revue, classé conforme à la convention — documenté ici pour que
//! la question ne se repose pas.)*

use kesh_core::text::{CLIENT_NUMBER_MAX_CHARS, canonical_key};
use sqlx::MySqlConnection;
use std::collections::{HashMap, HashSet};
use std::fmt;

/// Un groupe de contacts **actifs** d'une même société dont les numéros de
/// client, distincts à l'octet, partagent la même forme canonique.
#[derive(Debug)]
pub struct ClientNumberCollision {
    pub company_id: i64,
    pub canonical: String,
    /// `(contact_id, valeur affichée)` — le rapport EST l'outil de réparation :
    /// il doit permettre de retrouver chaque fiche sans requête supplémentaire.
    pub contacts: Vec<(i64, String)>,
}

/// Un contact **actif** (les archivés en sont exclus, Story 106-1) dont la
/// forme canonique du numéro DÉPASSE la colonne qui doit la
/// recevoir — NFKC et le repli de casse peuvent ALLONGER (`ﬁ` → `fi`, `İ` →
/// `i`+U+0307) : 50 caractères saisis peuvent en canoniser 100. Sans cette
/// catégorie, la ligne échouerait en erreur SQL `1406` brute, sans nommer la
/// fiche — un boot en boucle au message inutilisable. *(Relevé en passe 1 de
/// revue, prouvé par exécution.)*
#[derive(Debug)]
pub struct OverlongClientNumber {
    pub company_id: i64,
    pub contact_id: i64,
    pub displayed: String,
    pub canonical_chars: usize,
}

/// Rapport des fiches fautives : collisions et/ou canoniques trop longues.
/// Pour la version stricte (import), c'est un refus et **rien n'a été écrit** ;
/// pour la variante tolérante (démarrage), les fiches saines ont été
/// réconciliées et seules les fautives restent telles quelles. Le `Display`
/// est le message que voient l'exploitant (journal du démarrage) et l'appelant
/// de l'import (`details.report`) — les valeurs y sont
/// rendues en `{:?}`, ce qui ESCAPE les invisibles : on ne répare pas ce qu'on
/// ne voit pas.
#[derive(Debug, Default)]
pub struct ClientNumberBackfillRefusal {
    pub collisions: Vec<ClientNumberCollision>,
    pub overlong: Vec<OverlongClientNumber>,
}

impl ClientNumberBackfillRefusal {
    /// Aucune fiche fautive.
    pub fn is_empty(&self) -> bool {
        self.collisions.is_empty() && self.overlong.is_empty()
    }
}

impl fmt::Display for ClientNumberBackfillRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "numéros de client à corriger (collision entre fiches actives ou forme normalisée trop longue) :"
        )?;
        if !self.collisions.is_empty() {
            writeln!(
                f,
                "  {} groupe(s) en collision canonique :",
                self.collisions.len()
            )?;
            for c in &self.collisions {
                let details: Vec<String> = c
                    .contacts
                    .iter()
                    .map(|(id, v)| format!("contact {id} : {v:?}"))
                    .collect();
                writeln!(
                    f,
                    "    société {} — canonique {:?} : {}",
                    c.company_id,
                    c.canonical,
                    details.join(" / ")
                )?;
            }
        }
        if !self.overlong.is_empty() {
            writeln!(
                f,
                "  {} numéro(s) dont la forme normalisée dépasse {} caractères \
                 (les accents et ligatures décomposés comptent) :",
                self.overlong.len(),
                CLIENT_NUMBER_MAX_CHARS
            )?;
            for o in &self.overlong {
                writeln!(
                    f,
                    "    société {} — contact {} : {:?} ({} caractères normalisés)",
                    o.company_id, o.contact_id, o.displayed, o.canonical_chars
                )?;
            }
        }
        Ok(())
    }
}

impl std::error::Error for ClientNumberBackfillRefusal {}

/// Erreurs du backfill : la base est injoignable, ou le parc est irrecevable
/// (auquel cas **rien** n'a été écrit).
#[derive(Debug)]
pub enum BackfillError {
    Db(sqlx::Error),
    Refused(ClientNumberBackfillRefusal),
}

impl fmt::Display for BackfillError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackfillError::Db(e) => write!(f, "backfill client_number_canonical : {e}"),
            BackfillError::Refused(r) => write!(f, "{r}"),
        }
    }
}

impl std::error::Error for BackfillError {}

impl From<sqlx::Error> for BackfillError {
    fn from(e: sqlx::Error) -> Self {
        BackfillError::Db(e)
    }
}

/// Une ligne lue : `(id, company_id, active, client_number, canonique stockée)`.
type ClientRow = (i64, i64, bool, String, Option<String>);

/// Charge les contacts porteurs d'un numéro (`company_id` : une société, ou
/// `None` pour tout le parc). Le parc se compte en centaines de fiches sur une
/// installation Kesh — tout tenir en mémoire est le cas nominal. Le
/// `CAST(... AS CHAR)` est nécessaire : la colonne porte `utf8mb4_bin`, que
/// sqlx expose sinon comme VARBINARY.
async fn load_rows(
    conn: &mut MySqlConnection,
    company_id: Option<i64>,
) -> Result<Vec<ClientRow>, sqlx::Error> {
    let mut sql = String::from(
        "SELECT id, company_id, active, client_number, \
         CAST(client_number_canonical AS CHAR) \
         FROM contacts WHERE client_number IS NOT NULL",
    );
    if company_id.is_some() {
        sql.push_str(" AND company_id = ?");
    }
    let mut q = sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str()));
    if let Some(c) = company_id {
        q = q.bind(c);
    }
    q.fetch_all(&mut *conn).await
}

/// Un archivé dont la canonique dépasse la colonne : hors de l'unicité et
/// incorrigible dans Kesh, il est **sauté** (ni signalé, ni écrit) — Story
/// 106-1, décision de Guy du 2026-12-16 (#2133).
fn is_archived_overlong(active: bool, canonical: &str) -> bool {
    !active && canonical.chars().count() > CLIENT_NUMBER_MAX_CHARS
}

/// Pré-scan **en lecture seule** : rapport des fiches fautives.
fn scan_rows(rows: &[ClientRow]) -> ClientNumberBackfillRefusal {
    let mut refusal = ClientNumberBackfillRefusal::default();
    let mut by_key: HashMap<(i64, String), Vec<(i64, String)>> = HashMap::new();
    for (id, company_id, active, displayed, _) in rows {
        let canonical = canonical_key(displayed);
        if canonical.is_empty() {
            continue; // vacuité : sort de l'unicité, ramené à NULL plus bas
        }
        if is_archived_overlong(*active, &canonical) {
            continue; // sauté partout (Q1), ni signalé ni mis en collision
        }
        if canonical.chars().count() > CLIENT_NUMBER_MAX_CHARS {
            refusal.overlong.push(OverlongClientNumber {
                company_id: *company_id,
                contact_id: *id,
                displayed: displayed.clone(),
                canonical_chars: canonical.chars().count(),
            });
            continue; // irrecevable — inutile de la mettre en collision
        }
        if !active {
            continue; // hors contrainte, mais réconcilié plus bas
        }
        by_key
            .entry((*company_id, canonical))
            .or_default()
            .push((*id, displayed.clone()));
    }
    let mut collisions: Vec<ClientNumberCollision> = by_key
        .into_iter()
        .filter(|(_, contacts)| contacts.len() > 1)
        .map(|((company_id, canonical), mut contacts)| {
            contacts.sort();
            ClientNumberCollision {
                company_id,
                canonical,
                contacts,
            }
        })
        .collect();
    collisions.sort_by_key(|c| (c.company_id, c.canonical.clone()));
    refusal.collisions = collisions;
    refusal
        .overlong
        .sort_by_key(|o| (o.company_id, o.contact_id));
    refusal
}

/// Ids des fiches fautives d'un rapport.
fn faulty_ids(refusal: &ClientNumberBackfillRefusal) -> HashSet<i64> {
    let mut ids: HashSet<i64> = refusal.overlong.iter().map(|o| o.contact_id).collect();
    for c in &refusal.collisions {
        ids.extend(c.contacts.iter().map(|(id, _)| *id));
    }
    ids
}

/// Scan **en lecture seule** des numéros de client (Story 106-1) : le rapport
/// des fiches **actives** en collision ou à forme normalisée trop longue. Un
/// archivé trop long n'y figure pas. `company_id` ne choisit que la société
/// lue (`None` : tout le parc) ; la règle est la même pour tous les appelants.
pub async fn scan_client_numbers(
    conn: &mut MySqlConnection,
    company_id: Option<i64>,
) -> Result<ClientNumberBackfillRefusal, sqlx::Error> {
    let rows = load_rows(conn, company_id).await?;
    Ok(scan_rows(&rows))
}

/// Écrit la réconciliation de toutes les lignes sauf celles de `skip` et les
/// archivés trop longs. N'écrit que là où la canonique stockée diverge de la
/// canonique recalculée (idempotence : base saine = zéro écriture). Si
/// `tolerate_unique` est vrai, une violation d'unicité (1062) laisse la fiche
/// telle quelle (journal) ; toute autre erreur remonte.
async fn write_reconciliation(
    conn: &mut MySqlConnection,
    rows: &[ClientRow],
    skip: &HashSet<i64>,
    tolerate_unique: bool,
) -> Result<u64, sqlx::Error> {
    let mut written = 0u64;
    for (id, _, active, displayed, stored) in rows {
        if skip.contains(id) {
            continue;
        }
        let canonical = canonical_key(displayed);
        if is_archived_overlong(*active, &canonical) {
            continue;
        }
        let result = if canonical.is_empty() {
            // Vacuité D2 : les deux colonnes à NULL. `client_number IS NOT
            // NULL` dans le WHERE rend l'écriture auto-idempotente.
            sqlx::query(
                "UPDATE contacts SET client_number = NULL, client_number_canonical = NULL \
                 WHERE id = ? AND client_number IS NOT NULL",
            )
            .bind(id)
            .execute(&mut *conn)
            .await
        } else if stored.as_deref() != Some(canonical.as_str()) {
            sqlx::query("UPDATE contacts SET client_number_canonical = ? WHERE id = ?")
                .bind(&canonical)
                .bind(id)
                .execute(&mut *conn)
                .await
        } else {
            continue;
        };
        match result {
            Ok(r) => written += r.rows_affected(),
            Err(e) if tolerate_unique && is_unique_violation(&e) => {
                tracing::warn!(
                    contact_id = id,
                    "Backfill client_number_canonical : fiche laissée telle quelle \
                     (violation d'unicité, retentée au prochain démarrage)"
                );
            }
            Err(e) => return Err(e),
        }
    }
    Ok(written)
}

/// Violation d'unicité MariaDB (code 1062) ?
fn is_unique_violation(e: &sqlx::Error) -> bool {
    e.as_database_error()
        .and_then(|d| d.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
        .is_some_and(|m| m.number() == 1062)
}

/// Résultat de la réconciliation tolérante du démarrage.
#[derive(Debug)]
pub struct ToleranceOutcome {
    /// Lignes écrites (fiches saines remplies ou réparées).
    pub written: u64,
    /// Fiches fautives, laissées telles quelles.
    pub faulty: ClientNumberBackfillRefusal,
}

/// Variante **tolérante** du démarrage (Story 106-1, #2049) : réconcilie
/// toutes les fiches saines (mêmes écritures que la version stricte) et ne
/// touche à aucune fiche fautive (membres d'une collision, actifs trop longs) ;
/// un archivé trop long est sauté. Ne rend `Err` que sur une panne de base :
/// des fiches fautives donnent `Ok` avec le rapport. Une 1062 sur une fiche
/// saine (canonique périmée d'une fautive) la laisse telle quelle.
pub async fn reconcile_client_numbers_tolerant(
    conn: &mut MySqlConnection,
) -> Result<ToleranceOutcome, sqlx::Error> {
    let rows = load_rows(conn, None).await?;
    let faulty = scan_rows(&rows);
    let skip = faulty_ids(&faulty);
    let written = write_reconciliation(conn, &rows, &skip, true).await?;
    Ok(ToleranceOutcome { written, faulty })
}

/// Réconcilie `contacts.client_number_canonical` avec le parc, ou refuse en
/// nommant **tout** ce qui est irrecevable, sans rien écrire (D5/D6, 22-1).
///
/// Quatre propriétés, chacune tenue par un test :
///
/// - **fail-loud d'abord** : le pré-scan porte sur l'ensemble des contacts
///   porteurs d'un numéro et rend le rapport COMPLET (collisions entre actifs
///   + canoniques trop longues d'actifs) avant la moindre écriture ;
/// - **réconciliation, pas remplissage** : toute canonique stockée divergente
///   de la canonique RECALCULÉE est réparée — y compris une valeur périmée
///   laissée par une modification SQL directe de `client_number` ;
/// - **idempotente** : sur une base saine, zéro écriture ;
/// - **la vacuité de D2 s'applique au parc** : une valeur dont la canonique
///   est vide est ramenée à `NULL` sur **les deux** colonnes.
///
/// Les contacts **archivés** sont réconciliés aussi (cohérence du parc) mais
/// ne participent pas aux collisions : la colonne générée les exclut de la
/// contrainte, et `contacts::reactivate` recalcule la canonique avant de les y
/// remettre (#2304). Un archivé dont la canonique est trop longue est **sauté** (Story 106-1,
/// #2133) : ni refusé, ni écrit, sa canonique stockée garde sa valeur.
///
/// Retourne le nombre de lignes écrites.
pub async fn backfill_client_number_canonical(
    conn: &mut MySqlConnection,
) -> Result<u64, BackfillError> {
    let rows = load_rows(conn, None).await?;
    let refusal = scan_rows(&rows);
    if !refusal.is_empty() {
        return Err(BackfillError::Refused(refusal));
    }
    Ok(write_reconciliation(conn, &rows, &HashSet::new(), false).await?)
}
