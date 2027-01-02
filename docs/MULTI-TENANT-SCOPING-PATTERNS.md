# Multi-Tenant Scoping Verification Patterns

**Document:** Internal patterns guide for multi-tenant access control  
**Updated:** 2026-04-24 (KF-002 audit)  
**Status:** Production v0.1 Reference

---

## Table of Contents

1. [Overview](#overview)
2. [Pattern 1: Middleware-Based Tenant Extraction](#pattern-1-middleware-based-tenant-extraction)
3. [Pattern 2: JWT-Embedded Tenant ID](#pattern-2-jwt-embedded-tenant-id)
4. [Pattern 3: Repository-Level Filtering](#pattern-3-repository-level-filtering)
5. [Pattern 4: Defensive Validation](#pattern-4-defensive-validation)
6. [Pattern 5: Lock Ordering for Multi-Statement Transactions](#pattern-5-lock-ordering-for-multi-statement-transactions)
7. [Anti-Patterns to Avoid](#anti-patterns-to-avoid)
8. [Testing Multi-Tenant Scoping](#testing-multi-tenant-scoping)
9. [Automation Opportunities](#automation-opportunities)

---

## Overview

**Tenant Context:** `company_id` in Kesh application

**Tenant Lifecycle:**
```
User created → assigned to company → JWT includes company_id
    ↓
API request arrives with JWT
    ↓
Middleware extracts company_id from JWT
    ↓
Handler receives Extension(current_user) with company_id
    ↓
All database queries filtered by company_id
    ↓
Response contains only authorized company's data
```

**Key Principle:** Tenant ID is **immutable and externally verified** for each request.

---

## Pattern 1: Middleware-Based Tenant Extraction

**File:** `crates/kesh-api/src/middleware/auth.rs`

### How It Works

```rust
// Step 1: Define CurrentUser struct with tenant info
#[derive(Clone, Debug)]
pub struct CurrentUser {
    pub user_id: i64,
    pub company_id: i64,  // ← TENANT ID
    pub role: UserRole,
}

// Step 2: Middleware extracts from JWT
pub async fn auth_middleware(
    req: Request,
    next: Next,
) -> Result<Request, AppError> {
    let token = extract_token_from_header(&req)?;
    let claims = verify_and_decode_jwt(token)?;  // Validates signature
    
    let current_user = CurrentUser {
        user_id: claims.sub,
        company_id: claims.company_id,
        role: claims.role,
    };
    
    // Step 3: Add to request extensions
    request.extensions_mut().insert(current_user);
    Ok(request)
}

// Step 4: Handlers extract from extensions
pub async fn handler(
    Extension(current_user): Extension<CurrentUser>,
    // ...
) -> Result {
    // current_user.company_id is now available
}
```

### Invariant

- **JWT is signed with secret:** Prevents forgery
- **Tenant ID cannot be modified:** Only backend can issue JWT
- **Every request validated:** Middleware runs before handler

### When to Use

✅ Use this pattern when:
- Handler needs to know which company owns the request
- Database operations require company scoping
- User permissions are per-company

❌ Don't use when:
- Endpoint is truly public (health check, i18n)
- Endpoint handles user authentication (login endpoint)

---

## Pattern 2: JWT-Embedded Tenant ID

**File:** `crates/kesh-api/src/auth/jwt.rs`

### How It Works

```rust
// At login time
pub fn encode(
    user_id: i64,
    role: UserRole,
    company_id: i64,  // ← Embed company_id in JWT
    secret: &[u8],
    expiry: Duration,
) -> Result<String, AppError> {
    let claims = Claims {
        sub: user_id,
        company_id,  // ← Stored in JWT
        role,
        iat: Utc::now(),
        exp: Utc::now() + expiry,
    };
    
    encode_and_sign(claims, secret)
}

// At request time, middleware decodes
let claims = decode_and_verify(token, secret)?;
let company_id = claims.company_id;  // ← Extracted and used
```

### Invariant

- **Tenant ID immutable during request:** Same company for all database operations
- **Signed JWT prevents tampering:** Cannot change company_id without signature
- **Expires after duration:** Default 15 minutes (see config)

### Staleness Window

**Issue:** If user is reassigned to a different company during an active session, the JWT will still contain the old company_id until token expires or is refreshed.

**Mitigation:** 
- JWT expiry: 15 minutes default
- Refresh token: Database-backed with revocation support
- Defensive check: `get_company_for()` verifies company still exists

**Example timeline:**
```
13:00 — User logs in with company_id=42 (JWT issued)
13:05 — Admin reassigns user to company_id=99
13:07 — User makes API request with JWT from 13:00 (company_id=42)
        ↓ Middleware extracts company_id=42 from JWT
        ↓ `get_company_for()` validates company exists
        ↓ User can still see company 42's data (stale for 8 minutes)
13:15 — JWT expires, user must refresh (database check detects new company)
```

**Risk Level:** LOW — 15 minute window acceptable for typical SaaS

---

## Pattern 3: Repository-Level Filtering

**File:** `crates/kesh-db/src/repositories/*.rs`

### How It Works

```rust
// CORRECT: Always include company_id in WHERE clause
pub async fn find_invoice_by_id(
    pool: &MySqlPool,
    company_id: i64,  // ← Explicit parameter
    invoice_id: i64,
) -> Result<Option<Invoice>, DbError> {
    sqlx::query_as::<_, Invoice>(
        "SELECT * FROM invoices WHERE company_id = ? AND id = ?"
    )
    .bind(company_id)
    .bind(invoice_id)
    .fetch_optional(pool)
    .await
}

// WRONG: Missing company_id filter
pub async fn find_invoice_by_id_broken(
    pool: &MySqlPool,
    invoice_id: i64,
) -> Result<Option<Invoice>, DbError> {
    sqlx::query_as::<_, Invoice>(
        "SELECT * FROM invoices WHERE id = ?"  // ← No company_id!
    )
    .bind(invoice_id)
    .fetch_optional(pool)
    .await
}

// CORRECT USAGE: Handler passes company_id
pub async fn get_invoice_handler(
    Extension(current_user): Extension<CurrentUser>,
    Path(invoice_id): Path<i64>,
) -> Result {
    invoices::find_invoice_by_id(
        &state.pool,
        current_user.company_id,  // ← Always passed
        invoice_id,
    )
    .await?
}
```

### Invariant

- **company_id is explicit parameter:** Cannot be forgotten
- **Repository functions never access global state:** Avoids "current company" gotchas
- **Queries are stateless:** Same function works in any context

### When to Use

✅ Use this pattern:
- All SELECT queries on company data
- All UPDATE/DELETE queries on company data
- JOIN queries involving company-scoped tables

❌ Don't use for:
- Global metadata (VAT rates, system config)
- User-unrelated tables

---

## Pattern 4: Defensive Validation

**File:** `crates/kesh-api/src/helpers.rs`

### How It Works

```rust
pub async fn get_company_for(
    current_user: &CurrentUser,
    pool: &MySqlPool,
) -> Result<Company, AppError> {
    // Defensive check: verify company exists
    // This catch cases where:
    // 1. Company was deleted during user's session
    // 2. User was reassigned between companies
    // 3. JWT is stale or tampered
    
    companies::find_by_id(pool, current_user.company_id)
        .await?
        .ok_or(AppError::Forbidden)  // ← Clear error semantics
}

// Usage in handler
pub async fn list_invoices(
    Extension(current_user): Extension<CurrentUser>,
) -> Result {
    // Defensive: verify company exists before querying invoices
    let company = get_company_for(&current_user, &state.pool).await?;
    
    // Now safe to query invoices with company.id
    invoices::list_by_company(&state.pool, company.id).await?
}
```

### Invariant

- **Every handler validates company exists** — Catches edge cases. *(Story 32-3 : for the reads migrated to the
  service layer — `GET /api/v1/accounts` first — the check runs in the service, through
  `helpers::company_for_ids`, to which `get_company_for` delegates; see the module doc-comment of
  `crates/kesh-api/src/services/mod.rs`. Story 32-4a adds five reads: `GET /api/v1/journal-entries`,
  `GET /api/v1/journal-entries/{id}`, `GET /api/v1/accounts/{id}/open-items`, `GET /api/v1/contacts` and
  `GET /api/v1/contacts/{id}`. ⚠️ **Exception, unchanged by the move:** the journal-entry list
  (`services::ecritures::lister`) does **not** read the company — it passes the context's `company_id` to the
  repository, which filters by it, so an orphaned token yields an empty page rather than an error.
  `GET /api/v1/contacts/{id}` reads the contact first (404 if absent or foreign), then the company.
  Story 32-4b adds six reads: `GET /api/v1/invoices`, `GET /api/v1/invoices/{id}`,
  `GET /api/v1/invoices/due-dates`, `GET /api/v1/invoices/{id}/settlements`, `GET /api/v1/supplier-invoices` and
  `GET /api/v1/supplier-invoices/{id}` (`services::{factures, factures_fournisseur}`). ⚠️ **Two more exceptions,
  unchanged by the move:** `GET /api/v1/invoices/{id}` (`factures::detail`) and `GET /api/v1/invoices/due-dates`
  (`factures::echeances`) do **not** read the company — the invoice is read under the context's `company_id`
  (404 for an orphaned token), and the due-date page and summary are filtered by it (an empty page and a zero
  summary). Story 72-1 adds `GET /api/v1/contacts/{id}/account` (`services::comptes_clients::compte`), which
  does **not** read the company either: the contact is read under the context's `company_id` first (404 if absent,
  foreign, or for an orphaned token), and every later read is scoped by company **and** contact.)*
- **Fast failure:** If company missing, error returned immediately
- **Clear error:** `Forbidden` indicates permission issue, not data absence

### Benefits

1. **Catches stale JWT:** If company deleted, request fails clearly
2. **Catches reassignment:** If user moved to different company, doesn't get stale data
3. **Explicit not implicit:** Handler code clearly shows the validation

---

## Pattern 5: Lock Ordering for Multi-Statement Transactions

**Files:** `crates/kesh-api/src/routes/onboarding.rs`, any handler taking multiple `SELECT FOR UPDATE` locks

### Why Lock Ordering Matters

When a transaction holds multiple row-level locks (`SELECT ... FOR UPDATE`), two concurrent transactions acquiring the same locks **in reverse order** form a deadlock cycle. InnoDB **detects** such a cycle at wait time, whether it spans one table or several (`innodb_deadlock_detect = ON`, the default — measured `1` on MariaDB 10.11.16), and immediately rolls back a victim transaction, which receives error 1213 (`ER_LOCK_DEADLOCK`) without waiting for `innodb_lock_wait_timeout`. Without a replay, that victim is a 500 for the user. **The defence is the replay of the route** (`kesh_db::retry`, `kesh_api::retry`, Story 15-5e1); a consistent lock order only **reduces the frequency** of such cycles. The canonical lock orders are written in the doc-comments of `invoices::validate_invoice` and `supplier_invoices::create_draft_in_tx` (`create_in_tx` until Story 48-12a, which found the name stale); the module doc of `crates/kesh-db/src/retry.rs` describes what InnoDB does (and does not: a cycle through a `GET_LOCK` named lock is not detected).

### Global Lock Order — a frequency convention, not a guarantee

**Transactions that lock more than one row SHOULD acquire locks in this order:**

```
1. onboarding_state  (singleton row, taken first)
2. companies         (target company row — sentinel `SELECT id FROM companies WHERE id=? FOR UPDATE`)
3. projects          (analytical project rows for the target company — Epic 19, Story 19-3)
4–5. accounts / company_invoice_settings  (account rows and settings row for the target company;
                    no precedence between them: the order depends on the flow, see the note below)
6. bank_accounts     (bank account rows for the target company — Story 15-7a2; after the settings
                    row, in every flow listed below that takes both)
```

**Accounts and settings: the order depends on the flow.** Two families, given as examples (not a closed set: `accounts::create`, `accounts::reactivate`, `companies::update_currency_settings` and the settings `PUT` belong to the first one too):

- **settings → accounts** (the settings row in share mode, before the account it designates): `PUT /accounts/{id}`, `POST /accounts/groups`, `POST /accounts/vat-defaults` (rows below), `invoices::validate_invoice` (steps (2) then (2 bis')), the bank account routes (`routes/bank_accounts.rs`, order `companies` → settings → `accounts` → `bank_accounts`);
- **accounts → settings** (candidate accounts `FOR UPDATE` before the settings row): `POST /onboarding/finalize`, `kesh_seed::seed_demo` (rows below), `company_invoice_settings::lock_vat_role_accounts_in_tx`.

Every flow listed here that takes both takes the settings row **before** the bank accounts (item 6). The closed set of flows that take both the settings row and a bank account is not inventoried.

Rationale: this matches the natural dependency direction (state machine → tenant → tenant data and settings → bank accounts), and following it **reduces the frequency** of deadlocks. It **cannot exclude** them (Story 15-5e1, choice C54), for three reasons:

- **Shared locks taken at insertion.** Every flow that writes to the journal takes, when it inserts the entry and its lines, **shared** locks through the foreign keys — `fk_journal_entries_company` on the `companies` row, `fk_jel_account` on each account written, `fk_jel_project` on each project tagged — **after** the fiscal year lock. No "accounts before fiscal year" order holds end to end.
- **Flows that take the fiscal year first.** The rule batch proposal (`accept_one_rule`: fiscal year, then the `companies` sentinel and the rule's project through `validate_taggable_in_tx`), the split batch proposal (`accept_one_split`: fiscal year, then step 0 of `create_in_tx` on the lines' projects), the manual match with a project (`post_manual`: fiscal year at step 6, then sentinel and project at step 6bis) and the split match (`post_split`: fiscal year, then step 0 of `create_in_tx`) all take **fiscal year, then sentinel and projects** — the reverse of `journal_entries::create` (step 0, then step 1), of `create_opening_entry` (sentinel, then fiscal year) and of the supplier invoice with a project.
- **No ordinary read before the fiscal year on the manual entry (Story 53-1a, #1355).** `journal_entries::create` (step 0 locks, then step 1 the fiscal year) takes **no ordinary read** before the fiscal year lock: the `companies.books_locked_through` read (step 0-bis) comes **after** it, so that the `REPEATABLE READ` snapshot is born after the wait and the duplicate check (step 3-bis) sees every entry committed by a concurrent entry of the same fiscal year. Same idiom as `update` (entry first, no ordinary read before it). An ordinary read added before step 1 reopens the race (test `une_saisie_concurrente_attend_l_exercice_puis_voit_l_ecriture`).
- **Flows that lock their own row first.** The `PUT` and `DELETE` of journal entries lock the entry before anything else (see their rows below).

**The defence is the replay.** Every route that writes to the journal is replayed on deadlock by an envelope — `kesh_db::retry::retry_on_deadlock` (error `DbError`) or `kesh_api::retry::retry_app_on_deadlock` (error `AppError`) —, and the route registry (`crates/kesh-api/tests/audit_route_registry.rs`) keeps the closed list of those routes and checks that each one calls an envelope.

### Where This Applies

| Endpoint | Lock sequence | File |
|----------|---------------|------|
| `POST /onboarding/finalize` | onboarding_state → company (`FOR UPDATE`, `lock_company`; `complete_default_accounts_in_tx` reads it again in share mode for the multi-currency setting, Story 37-1 — no new wait) → accounts (role and chart candidates, `FOR UPDATE`) → settings (`INSERT IGNORE`, then the row `FOR UPDATE`, Story 36-19) → accounts already designated as receivable or revenue (`LOCK IN SHARE MODE`, after the row — the order of `invoices::validate_invoice`), the candidates re-read (`FOR UPDATE`, already held) with their currency (`LOCK IN SHARE MODE`), and, for the revenue candidate only, the shared index locks of `accounts::fx_designations_of_in_tx` (`idx_accounts_fx_gain`, then `idx_accounts_fx_loss`: the foreign-currency accounts that designate it as their own FX account) — Story 37-1, rule shared with the settings `PUT` (`accounts::designation_refusal_in_tx`) → bank_accounts (`LOCK IN SHARE MODE`, `first_active_bank_account_linked_to`; settings before bank accounts, as in Story 15-6c) → vat_rates (the four 2024 rates, `seed_default_swiss_rates_in_tx`) → vat_codes → vat_rates (the Swiss set of VAT codes and the 2018-2023 rates, `vat_codes::install_swiss_set_in_tx`, Story 81-1a; the company is already held) → audit_log → fiscal_years (auto-create via `create_if_absent_in_tx`). Accounts before settings, settings before bank accounts: see the note on accounts and settings under the Global Lock Order | `routes/onboarding.rs` finalize, `company_invoice_settings::complete_default_accounts_in_tx` |
| `POST /onboarding/language` | onboarding_state → company (one transaction, Story 15-7a2) | `routes/onboarding.rs` |
| `POST /onboarding/mode`, `/start-production`, `/skip-bank` | onboarding_state only (one transaction, Story 15-7a2) | same |
| `POST /onboarding/org-type`, `/coordinates` | onboarding_state → company (one transaction, Story 15-7a2) | same |
| `POST /onboarding/accounting-language` | onboarding_state → company → accounts (the "no account" guard is read inside the transaction, after the state lock — Story 15-7a2) | same |
| `POST /onboarding/bank-account` | onboarding_state → company → bank_accounts (one transaction, Story 15-7a2) | same |
| `kesh_seed::reset_demo` (`POST /onboarding/reset`, Story 15-7b2) | **One transaction per attempt**: **onboarding_state → companies → audit_log → the tables of `reset_cleared_tables()` (order of `TABLES_TO_TRUNCATE`, children → parents) → users → api_keys → mcp_keys** (MCP keys since Story 32-5d, preserved like the API keys; state lock first and the three guards under it; `companies FOR UPDATE` — inserting the stub on a base without company; locking read of `audit_log`; the `DELETE`s; `reset_to_stub_in_tx`; `reattach_orphan_principals_in_tx`; `reset_state_in_tx`; `installation.reset` last). **Exception to the Global Lock Order** — see the note below. Replayed on deadlock (1213) by `kesh_db::retry::retry_with`, predicate `kesh_seed::is_seed_retryable` | `kesh-seed/src/lib.rs` |
| `companies::repair_installation_in_tx` (startup in `ensure_admin_user`; import, step 5-quater of `run_backup_and_restore`, Story 15-7b3) | **companies (`FOR UPDATE`) → the tables of `company_referencing_columns` (plain `EXISTS` reads) → `DELETE FROM companies` under `SAVEPOINT repair_stub` (startup only) → users → api_keys → mcp_keys (`reattach_orphan_principals_in_tx`; `mcp_keys` since Story 32-5d) → audit_log**. At import, the caller already holds `_kesh_version FOR UPDATE` and has emptied and reinserted `companies`, `users`, `api_keys`, `mcp_keys`: no new lock. At startup the installation lock is **not** taken (before the port opens; a concurrent import is an accepted blind spot). Not replayed on deadlock | `kesh-db/src/repositories/companies.rs` |
| `kesh_seed::seed_demo` (`POST /onboarding/seed-demo`) | **First four steps**, each in its own transaction (lock-and-release, see Known Risk below): companies (count-validation only — released before `companies::update`), then `companies::update`, `bulk_create_from_chart`, `create_for_seed`. **Last transaction** (Story 15-7b1): **onboarding_state → companies → accounts (VAT, then the role and chart candidates of `insert_with_defaults_in_tx`) → company_invoice_settings (`INSERT IGNORE`, then the row `FOR UPDATE`, Story 36-19) → accounts already designated (`LOCK IN SHARE MODE`) → bank_accounts (`LOCK IN SHARE MODE`) → vat_rates → vat_codes → vat_rates → audit_log** (the Swiss set of VAT codes and the 2018-2023 rates after the 2024 rates, Story 81-1a; a deadlock with `finalize` is excluded by the company lock each holds until its end; state lock first, step re-checked under it; `clear_stub_in_tx`; `lock_vat_role_accounts_in_tx` — three point locking reads `singleton_role = ? FOR UPDATE`, in code order `VatRecoverable`, `VatPayable`, `VatSettlement`, Story 31-5 #707 —; `insert_with_defaults_in_tx` — the envelope of `complete_default_accounts_in_tx` (Story 36-19): locking reads of the role and chart accounts, then the settings row, the designated accounts and the bank accounts, as for `finalize` —; `designate_vat_accounts_in_tx` on the freshly created row only (or, since the Story 36-19 code review, on a blank row it has just completed) — one `UPDATE … COALESCE`, no account read —; then `seed_default_swiss_rates_in_tx`, the order of `finalize`; `update_step_in_tx`; `installation.demo_seeded` then `installation.step_completed`). Replayed on deadlock (1213) by `kesh_db::retry::retry_with`, predicate `kesh_seed::is_seed_retryable` | `kesh-seed/src/lib.rs` |
| `POST /supplier-invoices` (create), `POST /imported-supplier-invoices/{id}/complete`, `PUT /supplier-invoices/{id}` | see the canonical doc-comments of `supplier_invoices::create_draft_in_tx` (« Verrous »), `lock_draft_and_supplier_in_tx` and `unvalidate_in_tx` (« Ordre des verrous ») — the order is written there only. Since Story 48-12a (#975, duplicate refusal): **supplier first** (`contacts FOR UPDATE`, `lock_supplier_in_tx`) before any plain read for the creation; staging → supplier for the completion; invoice → supplier for the `PUT`; invoice → … → fiscal years → supplier for the unvalidation of a cancelled invoice. The supplier is then held exclusively while the `INSERT` asks `companies` and the project in share mode: cycle with `POST /invoices` and `PUT /invoices/{id}` (companies sentinel → project → contact), resolved by **replaying both client-invoice routes** (Pattern 5). Second cycle: two unvalidations of cancelled invoices of the same supplier in **different** fiscal years (the first holds its fiscal year then asks the supplier; the second holds the supplier then reads the later fiscal year, `find_later_closed_in_tx`) — not piloted, resolved by the replay of the route (`retry_on_deadlock("supplier_invoices::unvalidate", …)`) | `repositories/supplier_invoices.rs::create_draft_in_tx_with_policy` (Story 19-3, 15-5e1, 48-12a) |
| `POST /projects/*` (create/update/archive/unarchive) | companies (sentinel) → projects | `routes/projects.rs` (Story 19-1) |
| `POST /vat-codes`, `PUT /vat-codes/{id}`, `DELETE /vat-codes/{id}`, `POST /vat-codes/swiss-set` | companies (sentinel, `acquire_company_sentinel_lock`) → vat_codes → vat_code_equivalences → vat_rates (the 2018-2023 rates of the Swiss set, `install_swiss_set_in_tx`; plain reads of the categories otherwise) → audit_log. Since Story 86-1b, `controler_en_base` also reads the code's activity (`vat_activities`, plain read filtered by company, `find_by_id_for_company`) | `routes/vat_codes.rs`, `repositories/vat_codes.rs` (Story 81-1a) |
| `POST /vat-activities`, `PUT`/`DELETE /vat-activities/{id}`, `PUT`/`DELETE /vat-activities/{id}/net-rates/{year}` (Story 86-1b) | companies (sentinel, `acquire_company_sentinel_lock`) → vat_activities (the activity read by the route, then `FOR UPDATE` in the repository) → vat_net_rates → audit_log. The `PUT …/net-rates/{year}` also reads `vat_years` (plain read) for the method warning; the `PUT /vat-activities/{id}` counts the activity's uses in `vat_codes` (plain read, company filter) and, when the number changes, reads its `vat_net_rates` (plain read, technical rate); the `POST /vat-activities`, after the `INSERT`, reads what the code proposal needs (plain reads: `vat_rates` categories, `vat_codes`, `vat_code_equivalences`, `companies.org_type`); the `DELETE` of an activity counts its uses in `vat_codes` (plain read, company filter) before deleting its net rates then the activity. Not replayed on deadlock (every writer of `vat_activities`, `vat_net_rates` and `vat_codes.activity_id` takes the company sentinel); the `DELETE` translates the 1451 of a use posed meanwhile into `409 VAT_ACTIVITY_IN_USE` | `routes/vat_activities.rs`, `repositories/vat_activities.rs`, `repositories/vat_net_rates.rs` |
| `POST /vat-activities/{id}/codes` (Story 86-1b) | companies (sentinel) → vat_activities (plain read) → vat_rates (categories, plain read) → vat_codes (creation; the sale codes that receive an equivalence `FOR UPDATE`, `add_equivalences_in_tx`) → vat_code_equivalences → audit_log. One transaction, all or nothing | `routes/vat_activities.rs`, `repositories/vat_codes.rs` |
| `POST /vat-settings/registrations`, `PUT`/`DELETE /vat-settings/registrations/{id}`, `PUT`/`DELETE /vat-settings/years/{year}` (real and `dryRun`) | companies (sentinel, `acquire_company_sentinel_lock`) → the mutated row (plain read) → vat_registrations and vat_years (plain reads of the whole company state) → companies (`org_type`, plain read) → the write (vat_registrations or vat_years) → audit_log. A `dryRun` stops before the write and rolls back | `routes/vat_settings.rs`, `repositories/vat_settings.rs` (Story 81-3) |
| `fiscal_years::create / update_name / close / find_*_locked` | fiscal_years only (single table, internal tx). **`close`** (Story 15-12a, #543) : exercices antérieurs lus sans verrou puis verrouillés **un par un par clé primaire** (`start_date` croissant — ordre fixé par le code), puis l'exercice, puis relecture verrouillante des antérieurs ouverts ; **`create`** : pré-contrôles (chevauchement, nom) puis exercices postérieurs clos (`find_later_closed_in_tx`) ; **`update_name`** : l'exercice puis son homonyme ; **`find_open_covering_date`** : parcours, ordre du plan. ⚠️ Cycles **clôture / contre-passation** et **création / contre-passation** (et les quatre annulations qui portent la contre-passation) : celle-ci tient l'exercice d'une origine puis parcourt depuis le premier exercice — résolus par le **rejeu des deux côtés** (Pattern 5 : l'ordre réduit la fréquence, le rejeu est la défense ; `create_fiscal_year` et `close_fiscal_year` sont rejouées depuis la 15-12a). | `kesh-db/src/repositories/fiscal_years.rs` |
| `PUT /accounts/{id}` | see the doc-comment of `accounts::update` (« Verrous ») — companies (share, or `FOR UPDATE` when the own FX accounts change) → company_invoice_settings (share) → the account `FOR UPDATE` → its designations and lines (locking reads). **When `parentId` changes** (fix `fix-api-parent-compte`): then the new parent `FOR UPDATE` (it becomes non-postable, as in `accounts::create`), then each of its ancestors `LOCK IN SHARE MODE`, walking up, for the cycle check (`guard_parent_change_in_tx`). Two accounts rows are thus taken in the order of the gesture, not by id: two crossed moves (A under B, B under A) can deadlock; InnoDB rolls one back, the route replays it (`retry_app_on_deadlock`, `"accounts::update"`), and the replay sees the cycle and refuses it (reasoned, not provoked by a test). Tested: a move that waits on the locking read of an ancestor sees the concurrent change and refuses the cycle, `course_un_cycle_ferme_par_un_ancetre_concurrent_est_vu` (`kesh-db/tests/account_parent_change.rs`) | `repositories/accounts.rs::update` |
| `POST /accounts/groups` | see the doc-comment of `accounts::apply_groups` (« Verrous ») — companies (share) → company_invoice_settings (share) → **every** account of the request (members and attach/reuse targets) `FOR UPDATE` in one pass, by ascending id, through the primary key and filtered by company (Story 46-5a) → the numbers of the groups to create `FOR UPDATE` (a gap lock for an absent number) → the parent of a created group `FOR UPDATE`, its designations and lines (locking reads) → for each member, the locks of `PUT /accounts/{id}` (its new parent `FOR UPDATE`, its ancestors in share mode). The head pass makes crossed requests deadlock less; what remains (neighbouring numbers, crossed moves) is replayed, the whole transaction each time (`retry_app_on_deadlock`, `"accounts::apply_groups"`) — reasoned, not provoked by a test | `repositories/accounts.rs::apply_groups` |
| `POST /accounts/vat-defaults` | one transaction, in **`READ COMMITTED`** (`kesh_db::pool::begin_read_committed` — review P1, M-2: under `REPEATABLE READ` the first non-locking read froze the view of the whole batch, and a later element judged its children count and its default code on the state before the batch), the elements by ascending `accountId`, a `SAVEPOINT sp_<rank>` each (Story 82-3a) : the account read without lock (company filter, version compared to the element's) → the locks of `PUT /accounts/{id}` through `accounts::set_default_vat_code_in_tx` (the body of `update_in_tx`, the change built from the row locked `FOR UPDATE` — review P2, L-3) : companies (share) → company_invoice_settings (share) → the account `FOR UPDATE` → the default code read without lock (`check_default_vat_code_in_tx`). A deadlock raised in an element goes up before any `ROLLBACK TO SAVEPOINT` and the whole batch is replayed (`retry_app_on_deadlock`, `"accounts::apply_vat_defaults"`) — provoked by `interblocage_rejoue`, `account_vat_defaults_e2e.rs` | `routes/accounts.rs::apply_vat_defaults` |
| `invoices::validate_invoice` | see the canonical doc-comment of `invoices::validate_invoice` (« Ordre des locks ») — the order is written there only | `kesh-db/src/repositories/invoices.rs` |
| `POST /credit-notes` | see the doc-comment of `credit_notes::create_credit_note` (« Ordre des locks ») — the order is written there only; all the accounts the credit note writes are locked **in share mode, by id, before the fiscal year** (Story 15-6a); replayed on deadlock (Story 15-5e2) | `repositories/credit_notes.rs::create_credit_note` |
| `POST /reconciliation/accept` (`accept_batch`) | **Per proposal**: rounding account (`rounding_account_for_write`), then fiscal year (`find_open_covering_date`) for an invoice proposal (`accept_one_invoice`); fiscal year, then sentinel and projects for a rule or split proposal (`accept_one_rule`, `accept_one_split`). **Between proposals**, in the same transaction (one savepoint per proposal): the fiscal year held by proposal *n* precedes the rounding account, the sentinel or the projects of proposal *n+1* — **fiscal year → rounding account** at the batch level, the reverse of `invoices::validate_invoice`: that is the cycle of #536, closed by replaying both sides | `routes/reconciliation.rs` |
| `PUT /api/v1/journal-entries/{id}` (Story 15-8a, #532) | **journal_entries → [companies → projects] → fiscal_years (the entry's year, then later years by `start_date`) → accounts (shared, `LOCK IN SHARE MODE`: the new lines' accounts at step 6, then the accounts of the **old and new** lines, by id, at step 6-ter — the freeze bounds, Story 88-1b) → journal_entry_lines (step 7-bis, `FOR UPDATE`, the lettering guard — Story 15-1a-ii) → (accounts, shared, via the FKs of the line `INSERT`)** | `repositories/journal_entries.rs::update` |
| `DELETE /api/v1/journal-entries/{id}` (Story 15-8b, #532) | **journal_entries + fiscal_years (the entry and its year, one joined `FOR UPDATE`) → fiscal_years (later years by `start_date`) → accounts (the entry's accounts, shared, `LOCK IN SHARE MODE`, by id, step 3-ter-bis — the freeze bounds, Story 88-1b) → journal_entry_lines (step 3-quinquies, `FOR UPDATE`, the lettering guard — Story 15-1a-ii) → (FK checks of the `DELETE` on the rows that reference the entry)**, no `INSERT` but the audit row | `repositories/journal_entries.rs::delete_in_tx` |
| `POST /api/v1/journal-entries/{id}/reverse` and the four cancellations that carry the reversal (`POST /reconciliation/transactions/{id}/cancel`, `/supplier-invoices/{id}/cancel`, `/supplier-invoices/{id}/settlement/cancel`, `/invoices/{id}/settlements/{settlement_id}/cancel`) | see the doc-comment of `journal_entries::reverse_in_tx_inner` (« Ordre des verrous et cycles ») — the order is written there only. Since Story 15-1a-ii, step (2) reads the origin's **lines `FOR UPDATE` after its header**, then R6 letters each free line with its mirror (lettering primitive, System mode) | `repositories/journal_entries.rs::reverse_in_tx_inner` |
| `POST /api/v1/letterings`, `DELETE /api/v1/letterings/{key}` (Story 15-1a-i, #518) | **journal_entry_lines + journal_entries (lines and headers, one joined `FOR UPDATE` — the first act: by line id for the creation, by `idx_jel_lettering` for the dissolution) → fiscal_years (manual mode only: the group's years, read without lock, then locked one by one by primary key in `start_date` order — order fixed by the code) → accounts (manual mode only, Story 88-1b: the accounts of **every** line of the group's entries, shared, `LOCK IN SHARE MODE`, by id — the freeze bounds, rank 4 ter of the creation, last step of the dissolution) → (the `UPDATE` of the lines already held)**; the "later year closed" check and the period lock are read without lock. System mode (reversal, documents) locks no fiscal year and reads no freeze bound: the caller already holds an open one | `repositories/letterings.rs` (module doc-comment « Séquence ») |
| `POST /api/v1/invoices/{id}/reassign-project` (Story 36-16a, #1167) | see the module doc-comment of `project_reassignment` (« Ordre des verrous et des refus ») — **companies (sentinel `FOR UPDATE`) → invoices → invoice_settlements, credit_notes → journal_entries then journal_entry_lines (`FOR UPDATE`, by id) → [projects] → fiscal_years (by `start_date`, then later years) → accounts (shared, `LOCK IN SHARE MODE`, by id: the accounts of every line of the entries that would change — the freeze guard `refuse_if_frozen`, Story 88-1b) → the `UPDATE`s, audit**. Replayed on deadlock (`retry_on_deadlock`, `"invoices::reassign_project"`) | `repositories/project_reassignment.rs::reassign_invoice` |
| `PATCH /api/v1/journal-entries/{id}/line-attributes` (Story 82-2a) | see the module doc-comment of `line_attributes` (« Ordre des verrous et des refus ») — **companies (sentinel `FOR UPDATE`, taken by the caller) → journal_entries then journal_entry_lines (`FOR UPDATE`, by id, lines without join) → [projects, the new ones only] → fiscal_years (by `start_date`, then later closed years) → accounts (shared, `LOCK IN SHARE MODE`, by id: the freeze bounds of every line, then — only when a VAT attribute changes — their role and type, `accounts::roles_types_by_ids`) → the `UPDATE`s in place, audit**. Known cycles (fiscal year ↔ companies, lines ↔ entry with lettering act 1, shared account ↔ freeze, entry ↔ sentinel with the `PUT`, the reversal and any entry creation, lines ↔ account with an account change) are bounded by the replay (`retry_on_deadlock`, `"journal_entries::patch_line_attributes"`); the `version` makes it safe. The batch recoding (82-3) calls `line_attributes::apply_in_tx` one entry per savepoint and replays the whole batch | `repositories/line_attributes.rs::apply_in_tx` |
| `POST /api/v1/vat-recoding/apply` (Story 82-3b) | one transaction in **`READ COMMITTED`** (`kesh_db::pool::begin_read_committed`, as the batch of 82-3a: each element judges the last committed state, as the gesture alone; no guard of the path relies on a gap lock) — **companies (sentinel `FOR UPDATE`, once for the batch; the VAT settings read under it) → then, entry by entry, by ascending `entryId`, each in a `SAVEPOINT sp_<rank>`: journal_entries then journal_entry_lines `FOR UPDATE` (`line_attributes::lock_full_in_tx`, to assign the groups on the locked state) → the roles of the accounts read **without** lock (`Lecture::Conseil`, so that no shared lock precedes the fiscal years of the gesture) → the sequence of `PATCH …/line-attributes` (`apply_in_tx`: the same rows again, already held, then fiscal_years, accounts shared, `UPDATE`s, audit)**. The global order is therefore **not** the one of the analytic reassignment (36-16a: all entries, then the fiscal years by `start_date`): each entry takes its fiscal years after its own lines, so a cycle with a reassignment, a closing or another batch on overlapping entries is possible — bounded by the replay of the whole batch (`retry_app_on_deadlock`, `"vat_recoding::apply"`, in the handler body; a deadlock is recognised **before** any `ROLLBACK TO SAVEPOINT`, never an element refusal) — provoked by `interblocage_rejoue`, `vat_recoding_e2e.rs`. The locks of a refused element stay held until the `COMMIT` (InnoDB does not release them at `ROLLBACK TO SAVEPOINT`). The read `GET /vat-recoding/lines` takes no lock (one read transaction, `Lecture::Conseil`) | `routes/vat_recoding.rs::apply_recoding`, `repositories/vat_recoding.rs::apply_entry_in_tx` |
| `POST /api/v1/vat-recoding/pairings/apply` (Story 82-4a) | **the same sequence as `POST /vat-recoding/apply` above** (same `READ COMMITTED` transaction, same sentinel, same loop `appliquer_lot`, one `SAVEPOINT sp_<rank>` per entry), with `apply_pairing_in_tx` per entry: journal_entries then journal_entry_lines `FOR UPDATE` (`lock_full_in_tx`), the `version` judged first, then the **recalculation** of the pairing on the locked state — VAT settings, codes, equivalences and rates by ordinary reads, roles and types of the accounts **without** lock (`Lecture::Conseil`), defaults by an ordinary read: no shared lock precedes the fiscal years of the gesture — then `apply_in_tx` (fiscal_years, accounts shared, `UPDATE`s, audit). Replay of the whole batch (`retry_app_on_deadlock`, `"vat_recoding::apply_pairings"`, in the handler body) — provoked by `interblocage_rejoue`, `vat_pairing_e2e.rs`. The read `GET /vat-recoding/pairings` takes no lock (one read transaction) | `routes/vat_recoding.rs::apply_pairings`, `repositories/vat_recoding.rs::apply_pairing_in_tx` |
| `POST /api/v1/admin/mcp/sends/{id}/decision` (Story 32-8b, refs #723) | **mcp_sends (the send of the company, `SELECT … FOR UPDATE`, its expiry read in the same statement — the first act) → (the `UPDATE` of that row; `users`, shared, via `fk_mcp_sends_decided_by` when it sets `decided_by_user_id`) → audit_log (`INSERT` of `mcp_send.approved` / `.refused`)**, one transaction; the detail returned afterwards is read outside it. **Not replayed** (C-32-8-58) | `routes/mcp_envois.rs::decider_envoi`, `repositories/mcp_sends.rs::decider_in_tx` |
| `tools/call` under an MCP key whose validation is required (`EcritureEnvois::deposer`, Story 32-8b) | **mcp_sends (plain `COUNT(*)` of the key's live pending sends — consistent read, no lock: the cap is soft, C-32-8-13) → mcp_sends (`INSERT`; `mcp_keys` and `companies`, shared, via the FKs) → audit_log (`INSERT` of the call's `mcp.tool_called` entry, same transaction)**; the purge of the company's expired sends runs **before**, in its own statement outside it (`services/envois_mcp.rs::deposer`). **Not replayed** (C-32-8-58) | `services/poignees.rs::EcritureEnvois::deposer`, `repositories/mcp_sends.rs::deposer_in_tx` |
| Writes of the MCP prompts (`kesh_db::repositories::mcp_prompts` : the six `*_in_tx` writes and `amorcer_standards`, Story 32-10a-i, refs #723) | **companies (`SELECT id FROM companies WHERE id = ? FOR UPDATE` — the first act of **every** write, seeding included, choices C-32-10a-28 and C-32-10a-32) → mcp_prompts (the prompt, `FOR UPDATE`; `MAX(number) + 1` under it) → the version insert (and, from Story 32-10a-iii, the audit entry in the same transaction)**. What is refused without reading the base — a non-conforming or `kesh` name, an out-of-bounds content — is refused **before** the company lock. The proposals' ceiling is counted under the company lock (atomic) — **on one condition** (Story 32-10a-iii, #783 point 1): under `REPEATABLE READ`, the ceiling (`COUNT`) and the numbering (`MAX(number) + 1`, `MAX(number)` of the approval) are **plain** reads taken under the lock, and InnoDB fixes a transaction's read view at its **first plain read**; they are right only if the caller has read **nothing** in its transaction before the first repository call (whose first act, the company `FOR UPDATE`, is a locking read and fixes no view). `EcriturePrompts::proposer` and `routes/mcp_prompts.rs` call the repository first and read the history on the pool, outside the transaction; proven by `plafond_juste_apres_l_attente_du_verrou` (`kesh-api/tests/mcp_prompts_e2e.rs`). `reset_demo` takes `companies` before it empties : a prompt write and a reset serialise on the company, **no cycle**. Seeding runs one transaction per company, **after** the transaction that created it. Not replayed on deadlock | `kesh-db/src/repositories/mcp_prompts.rs` |

**Notes:**

- **`PUT /journal-entries/{id}`** — The entry's `FOR UPDATE` must be the **first act** of the transaction: under `REPEATABLE READ`, any plain read before it would freeze a read view older than the wait, and the guard would miss a reversal committed meanwhile (`journal_entries::update`, doc-comment « Sérialisation »). Locking the entry before `companies → projects` reverses the order of creation (a frequency convention, cf. Global Lock Order). Three **inherited** cycles remain, each also valid for every later fiscal year the PUT locks: **fiscal year ↔ account** (customer settlement, opening complement; since Story 88-1b the PUT also takes the accounts of its **old** lines in share mode, step 6-ter, and a concurrent freeze or unfreeze holds an account `FOR UPDATE` — both replayed), **fiscal year ↔ companies** (creation / reversal / settlement inserting a header), **project ↔ fiscal year** (reversal of an entry of the same year carrying the project). A fourth, **not inherited**: **lines ↔ entry** (Story 15-1a-ii) — lettering act 1 locks a line then its entry; the PUT holds the entry, then locks its lines at step 7-bis (the lettering guard). Mitigation: replayed (`retry_on_deadlock`, `"journal_entries::update"`) — the repository opens and closes its own transaction, the deadlock rolled it back, and the `version` check refuses a second pass. ⚠️ A cycle InnoDB does not detect ends in `innodb_lock_wait_timeout` (1205, **not** retried) → 500. Tested: `update_and_a_reversal_of_the_same_year_can_deadlock` (`kesh-db/tests/journal_entries_modification.rs`).
- **`POST /journal-entries/{id}/reverse`** (and the four cancellations) — Cycles **fiscal year ↔ close** and **fiscal year ↔ creation** (Story 15-12a), and since Story 15-1a-ii **lines ↔ entry**: the reversal holds the origin's header then locks its lines (step 2), lettering act 1 locks a line then its entry. Mitigation: replayed on both sides — the reversal route and the four cancellation routes are `Rejouee`, and so are the lettering routes. Tested: `lettering_and_put_interleaved_never_answer_500` covers the same cycle on the `PUT` side; the reversal side relies on the same replay.
- **`DELETE /journal-entries/{id}`** — Same first-act rule as the `PUT`: the joined `FOR UPDATE` comes before any plain read, so the guard sees a reversal or a later-year close committed while it waited (`journal_entries::delete_in_tx`, doc-comment « Sérialisation »). It takes neither the `companies` sentinel nor a project; since Story 88-1b it takes the **entry's accounts** in share mode (`LOCK IN SHARE MODE`, by id, step 3-ter-bis — the freeze bounds), after the entry and its year: the inherited **fiscal year ↔ account** cycle with the customer settlement and the opening complement (which hold an account `FOR UPDATE` then the year), and a wait on a concurrent freeze; all replayed (`journal_entries::delete`, `invoices::unvalidate`, `supplier_invoices::unvalidate`). **One known cycle** (Story 15-1a-ii): lettering act 1 (line then entry) ↔ DELETE (entry then lines, step 3-quinquies, the lettering guard). Mitigation: replayed (`retry_on_deadlock`, `"journal_entries::delete"`) — first by uniformity with the `PUT` (Story 15-8b), and against this cycle since Story 15-1a-ii; the transaction is replayed whole and the deadlock rolled it back. Tested: `delete_waits_for_a_concurrent_reversal_then_refuses`, `delete_waits_for_a_concurrent_close_of_a_later_year_then_refuses` (`kesh-db/tests/journal_entries_modification.rs`). Story 15-12b (#543): `delete_in_tx` is also the second half of `POST /invoices/{id}/unvalidate`, which now reads the later years **under lock** too (it did not before). That path holds the invoice first, then the entry and its year: against a close of a later year — which locks its earlier years one by one, the entry's year included — no cycle under the index plan; under another plan one is possible, and both routes are replayed (`unvalidate_invoice_handler`, `close_fiscal_year`).

- **`POST /onboarding/reset` — exception to the Global Lock Order (Story 15-7b2, choice C-15-7-22).** After its two head locks (`onboarding_state`, `companies`), `reset_demo` empties the company tables in the order of the canonical list `TABLES_TO_TRUNCATE` — **children → parents**: `company_invoice_settings` and `bank_accounts` before `accounts`, the sequences and `journal_entries` before `fiscal_years` —, the reverse of the order above for `bank_accounts` and `accounts` and of `invoices::validate_invoice` (fiscal year before sequences and entries). The order is imposed by the canonical list, from which the emptying is derived (#279). Mitigation: the two head locks serialize every flow that follows this pattern before it reaches the reversed tables; a cycle is possible only with a transaction that does not take `companies` (`invoices::validate_invoice`, an audit writer already holding a business row, `users::update_role_and_active_in_tx`); the victim chosen by InnoDB is rolled back **whole** — nothing erased — and replayed by `retry_with`. Tested: `reset_replays_a_deadlocked_attempt` (a 1213 raised once by a trigger), `is_seed_retryable_on_a_real_deadlock` (`kesh-api/tests/onboarding_audit_e2e.rs`). Not provoked: a natural deadlock inside `reset_demo`'s body.

- **`POST` / `DELETE /letterings`** — Same first-act rule: the joined `FOR UPDATE` on lines and headers comes before any plain read. Residual cycles, named in the story (R7): with `update_in_tx` / `delete_in_tx` on a shared entry (header then lines, against a line then its header), with the reversal (its origin's year, then the years from the first), and — measured in T0 of Story 15-1a-i — with **any insertion of a journal line** while the group with the **smallest key** is being dissolved (the gap before it in `idx_jel_lettering` is where open lines are inserted, every company included). Measured too: the `UPDATE` that writes a new key does **not** wait on the gap held by the dissolution of the largest key. Since Story 88-1b, manual mode also takes the accounts of the group's entries in share mode after the years (the freeze bounds): a further wait on a concurrent freeze (which holds the account `FOR UPDATE`, replayed on its side). Mitigation: both routes replayed (`retry_on_deadlock`, `"letterings::create"`, `"letterings::delete"`). Tested: `lettering_locks_fiscal_years_in_date_order_not_id_order`, `dissolution_serializes_with_the_closing_of_its_year` (`kesh-db/tests/letterings.rs`), `two_simultaneous_posts_sharing_a_line` (`kesh-api/tests/letterings_e2e.rs`).

- **MCP sends — the decision and the deposit against the reset (Story 32-8b, choice C-32-8-58; written here by Story 32-8c).** Both take **mcp_sends, then audit_log**; `reset_demo` takes **audit_log** (locking read) **before** the tables of `reset_cleared_tables()`, `mcp_sends` among them — the reverse order, so a cycle is possible when an administrator decides a send, or an agent deposits one, while the same installation is being reset. InnoDB rolls back one victim (1213). The reset is replayed (`is_seed_retryable`) ; **the decision and the deposit are not**: caught in the cycle, the decision answers **500** without writing anything (its transaction is rolled back, and the reset that goes on erases the send), and the deposit **fails closed** (the agent receives the fixed internal-error text, no send, no entry). Accepted: a reset is an exceptional gesture of the operator, and a replay envelope on these two paths was judged not worth its complexity. Untested (no concurrent test pins the cycle).

### Known Risk — KF-002-H-002 (resolved 2026-05-03)

**Issue:** `seed_demo` (for its **first four steps** — count-validation, `companies::update`, `bulk_create_from_chart`, `create_for_seed`; its last transaction is one, Story 15-7b1) uses a **lock-and-release** pattern: it acquires `FOR UPDATE` only for count-validation, then **commits before** the sub-operations run (`companies::update`, `bulk_create_from_chart`, `create_for_seed`). `reset` no longer does (Story 15-7b2): its guards are evaluated under the lock of the very transaction that erases. For `seed_demo`, a failure of the last transaction leaves the renamed company, the chart and the fiscal year committed, and a new `seed-demo` fails until a reset — tracked by **#538** (not #43, closed, which carried the deadlock replay of `finalize`). The lock therefore serializes only the precondition check, NOT the side-effect. A concurrent endpoint running between commit and side-effect can leave inconsistent state visible (handled via `DbError::NotFound`/`OptimisticLockConflict` retries today). Additionally, if a future endpoint takes locks in `accounts → company → onboarding_state` order (reverse), it can deadlock against `finalize`.

**Mitigation:** the lock order above is a convention that reduces the frequency of deadlocks; the defence is the replay. Every route that writes to the journal is replayed by an envelope, and the route registry (`crates/kesh-api/tests/audit_route_registry.rs`) holds the closed list of those routes, checks that each one calls an envelope, and forbids a direct call to the `retry_with` primitive in `src/routes/` outside `post_accept`. A new route that writes to the journal is added to the registry, replayed.

**Resolution status:**

- ✅ **Deadlock-retry envelopes** (`crates/kesh-db/src/retry.rs`, `crates/kesh-api/src/retry.rs`) — catch `ER_LOCK_DEADLOCK` (1213, **not** 1205 `lock_wait_timeout`) and retry with exponential backoff (50 → 100 ms between attempts 1↔2 and 2↔3; max 3 attempts → ≈ 150 ms added latency worst case): `retry_on_deadlock` for a route whose write is one repository function, `retry_app_on_deadlock` for a route whose transaction is opened in the handler (`finalize` among them). The route registry lists the replayed routes. [Fix issue #43; Stories 15-5e1, 15-5e2]

**How to use the retry helper for new endpoints:**

```rust
// Route whose transaction is opened in the handler (`Result<_, AppError>`):
kesh_api::retry::retry_app_on_deadlock("module::operation", || {
    let pool = state.pool.clone();
    async move { handler_inner(&pool, /* args */).await }
})
.await

// Route whose write is one repository function (`Result<_, DbError>`):
kesh_db::retry::retry_on_deadlock("module::operation", || {
    let new = new.clone();
    async move { repository::create(&pool, new).await }
})
.await

// Generic form — the first argument names the operation, carried by the
// `warn!` (target `kesh_db::retry`) emitted before each new attempt:
kesh_db::retry::retry_with(
    "module::operation",
    kesh_db::retry::DEFAULT_MAX_DEADLOCK_ATTEMPTS,
    kesh_api::retry::is_app_deadlock,
    || { /* … */ },
).await
```

Required: a deadlock (1213) rolls back the **whole** victim transaction — counters and audit rows included —, so replaying it is safe **as long as every write lives in that transaction**. The rule that makes an attempt replayable lives in the doc-comment of `kesh_db::retry::retry_on_deadlock` and in the module doc-comment of `kesh_api::retry` (Story 15-5e1) — read it there; Pattern 5 does not restate it, so that no third copy has to be kept true. ⚠️ The generic `retry_with` form above is the primitive the envelopes call: in `src/routes/`, only `post_accept` (predicate widened to 1305) may call it directly — the route registry fails otherwise.

### When to Use

✅ **The envelope applies to every route that writes to the journal** — whatever the number of tables it locks; the route registry checks it.

✅ **The lock order remains a frequency convention** for any transaction that:
- Calls `SELECT ... FOR UPDATE` on more than one table
- Calls a helper function that itself locks (transitive locking)
- Calls a repository fn whose internal locks are not documented (audit it before extending)

❌ Single-row locks don't need the order — but document the lock acquisition site so reviewers can spot it later.

### Code Reference

```rust
// CORRECT: lock in documented order (reduces the frequency of deadlocks)
async fn finalize() -> Result<...> {
    let mut tx = pool.begin().await?;
    let state = sqlx::query_as!("SELECT ... FROM onboarding_state ... FOR UPDATE")  // 1st
        .fetch_one(&mut *tx).await?;
    let company = sqlx::query_as!("SELECT ... FROM companies ORDER BY id LIMIT 1 FOR UPDATE")  // 2nd
        .fetch_one(&mut *tx).await?;
    insert_with_defaults_in_tx(&mut tx, company.id).await?;  // 3rd: locks accounts internally
    tx.commit().await?;
}
```

```rust
// WRONG: reverse order makes a deadlock against finalize far more likely
async fn bad_handler() -> Result<...> {
    let mut tx = pool.begin().await?;
    let accounts = sqlx::query!("SELECT ... FROM accounts WHERE ... FOR UPDATE")  // accounts FIRST
        .fetch_all(&mut *tx).await?;
    let state = sqlx::query!("SELECT ... FROM onboarding_state ... FOR UPDATE")  // onboarding_state SECOND
        .fetch_one(&mut *tx).await?;
    // Deadlock cycle: this tx holds accounts, finalize() holds onboarding_state, both wait —
    // InnoDB rolls back one of them (1213); only a replay hides it from the user
}
```

---

## Anti-Patterns to Avoid

### ❌ Anti-Pattern 1: Global Company Context

```rust
// WRONG: Implicit global state
thread_local! {
    static CURRENT_COMPANY: RefCell<Option<i64>> = RefCell::new(None);
}

pub async fn list_invoices() -> Result {
    let company_id = CURRENT_COMPANY.with(|c| c.borrow().clone())?;
    // ↓ Easy to forget to set CURRENT_COMPANY
    // ↓ Concurrency issues in async
    invoices::list_by_company(&pool, company_id).await
}
```

**Why bad:**
- Hidden dependency in code
- Easy to miss initialization
- Not thread-safe with async
- Impossible to test in isolation

**Correct approach:**
```rust
pub async fn list_invoices(
    Extension(current_user): Extension<CurrentUser>,
) -> Result {
    // ✅ Explicit tenant parameter
    invoices::list_by_company(&pool, current_user.company_id).await
}
```

### ❌ Anti-Pattern 2: SQL Concatenation

```rust
// WRONG: String concatenation (SQL injection risk)
let query = format!(
    "SELECT * FROM invoices WHERE company_id = {}",
    company_id  // ← Not parameterized!
);
sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(query)).fetch_one(pool).await
```

**Why bad:**
- SQL injection vulnerability
- No type safety
- Sqlx compile-time checks bypassed

**Correct approach:**
```rust
// ✅ Parameterized query
sqlx::query_as::<_, Invoice>(
    "SELECT * FROM invoices WHERE company_id = ?"
)
.bind(company_id)
.fetch_one(pool)
.await
```

### ❌ Anti-Pattern 3: Trusting User Input

```rust
// WRONG: Using company_id from query parameter
#[derive(Deserialize)]
pub struct ListRequest {
    company_id: i64,  // ← User-provided!
}

pub async fn list_invoices(
    Json(req): Json<ListRequest>,
) -> Result {
    // What if user provides company_id=999 (not their company)?
    invoices::list_by_company(&pool, req.company_id).await
}
```

**Why bad:**
- User can query ANY company
- No authentication check
- IDOR vulnerability

**Correct approach:**
```rust
pub async fn list_invoices(
    Extension(current_user): Extension<CurrentUser>,  // ← From JWT
) -> Result {
    // company_id comes from authenticated JWT, not user input
    invoices::list_by_company(&pool, current_user.company_id).await
}
```

### ❌ Anti-Pattern 4: Inconsistent Error Handling

```rust
// WRONG: Different error types leak information
let invoice = invoices::find_by_id(&pool, company_id, invoice_id).await?;
if invoice.company_id != current_user.company_id {
    return Err(AppError::Forbidden);  // ← Reveals it exists
}
```

**Why bad:**
- Attacker learns whether resource exists
- Different error codes for "not found" vs "forbidden"
- Enables enumeration attacks

**Correct approach:**
```rust
// ✅ Repository handles filtering, handler doesn't need check
let invoice = invoices::find_by_id(
    &pool,
    current_user.company_id,  // ← Filter at DB level
    invoice_id,
).await?
.ok_or(AppError::NotFound)?  // ← Same error for both cases
```

---

## Testing Multi-Tenant Scoping

### Unit Test Pattern

```rust
#[tokio::test]
async fn test_invoice_list_scoped_by_company() {
    let pool = setup_test_db().await;
    
    // Setup: Create two companies with invoices
    let company_1 = create_test_company(&pool, "Company A").await;
    let company_2 = create_test_company(&pool, "Company B").await;
    
    let invoice_1 = create_test_invoice(&pool, company_1.id, "INV-001").await;
    let invoice_2 = create_test_invoice(&pool, company_2.id, "INV-002").await;
    
    // Test: List invoices for company_1 should NOT include company_2's invoices
    let results = invoices::list_by_company(&pool, company_1.id).await.unwrap();
    
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, invoice_1.id);
    assert!(!results.iter().any(|i| i.id == invoice_2.id));  // ← Verify isolation
}
```

### Integration Test Pattern

```rust
#[tokio::test]
async fn test_api_endpoint_returns_only_authorized_company_data() {
    // Setup: Create test app with two companies
    let app = create_test_app().await;
    let company_1 = app.create_company("Company A").await;
    let company_2 = app.create_company("Company B").await;
    
    let user_1 = app.create_user("user1", company_1.id).await;
    let user_2 = app.create_user("user2", company_2.id).await;
    
    let invoice_1 = app.create_invoice(company_1.id, "INV-001").await;
    let invoice_2 = app.create_invoice(company_2.id, "INV-002").await;
    
    // Test: user_1 (company_1) cannot see company_2's invoices
    let response = app
        .get_as_user("/api/v1/invoices", user_1)
        .await;
    
    assert_eq!(response.status(), 200);
    let body: ListResponse = serde_json::from_str(&response.body()).unwrap();
    
    // ← Verify tenant isolation
    assert_eq!(body.items.len(), 1);
    assert_eq!(body.items[0].id, invoice_1.id);
}
```

---

## Automation Opportunities

### Opportunity 1: Query Builder with Automatic Scoping

**Current state:** Developers must remember `WHERE company_id = ?`

**Proposed:** Compile-time-enforced scoping

```rust
// Instead of raw SQL:
sqlx::query("SELECT * FROM invoices WHERE company_id = ? AND status = ?")
    .bind(company_id)
    .bind("draft")

// Could use builder pattern:
Query::new("invoices")
    .for_company(company_id)  // ← Compiler-enforced
    .where_eq("status", "draft")
    .fetch_all(&pool)
    .await
```

**Benefit:** Impossible to forget company scoping

### Opportunity 2: Automatic Repository Generation

**Current state:** Each repository manually implements company filtering

**Proposed:** Derive macros that auto-generate scoped queries

```rust
#[derive(Repository)]
#[repository(table = "invoices", company_scoped = true)]
struct InvoiceRepository;

// Generates:
// - find_by_id(pool, company_id, id)
// - list(pool, company_id)
// - create(pool, company_id, new_invoice)
// - update(pool, company_id, id, changes)
// - delete(pool, company_id, id)
```

**Benefit:** Consistent scoping across all repositories

### Opportunity 3: Middleware Assertion

**Current state:** Developers trust that company_id is correct

**Proposed:** Runtime assertions that verify scoping

```rust
#[derive(ScopedQuery)]
#[assert_company_id = true]  // Middleware enforces WHERE company_id = ?
async fn find_invoice(
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result {
    let invoice = invoices::find_by_id(&pool, current_user.company_id, id).await?;
    // ↑ Middleware verifies that company_id was actually used
}
```

**Benefit:** Catches missing scoping at runtime

---

## Conclusion

**Multi-tenant scoping in Kesh follows these core principles:**

1. **Tenant ID from JWT** — Immutable, verified by signature
2. **Explicit parameter passing** — Developers cannot forget
3. **Repository-level filtering** — Database always includes WHERE company_id
4. **Defensive validation** — Every handler double-checks company exists
5. **Clear error semantics** — 403 Forbidden for access denial

**For future stories:**
- Consider automation opportunities (query builder, macros)
- Keep patterns documented in this file
- Audit new endpoints against these patterns
- Add integration tests for multi-tenant scoping

---

**Document Version:** 1.0  
**Last Updated:** 2026-04-24  
**Next Review:** After v0.1 release
