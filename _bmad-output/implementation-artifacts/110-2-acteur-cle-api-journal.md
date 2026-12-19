# Story 110-2 : toute action faite par une clé d'API est journalisée au nom de la clé

Status: drafted

*Fiche rédigée le 2026-12-19 (Opus 5.5), `bmad-create-story`. Epic 110 (corrections de la v0.27.1), **sans migration** : les colonnes `actor_type` et `actor_api_key_id` existent depuis la Story 17-2a (`crates/kesh-db/src/entities/audit_log.rs:110-121`, champs de `NewAuditLogEntry` `:200-210`). Issue : **#431** (P2 : piste de contrôle incomplète ; usage réel du Project Lead : clé d'API REST). Reprend la **101-6** (`101-6-cle-api-journal-attribution`, `backlog`, aucune fiche écrite) ; le kickoff de l'Epic 110 la nommait `110-2-cle-api-journal-attribution`. Branche de story : `story/110-2-acteur-cle-api-journal`, depuis `epic/110-corrections-0271`. Code lu à `bb36fca58`. **`kesh-db` touché (dépôts) : gate complet même en cours de boucle.** Patron : Stories 35-8a1, 35-8a2 et 36-4 (`Acteur`, `NewAuditLogEntry::par`, garde `audit_acteur_garde.rs`, aide de test `common/audit_traces.rs`).*

**Issues** : les commits portent `refs #431` ; aucun mot-clé de fermeture dans un commit (la PR de release le porte).

## Story

En tant qu'administrateur qui relit le journal d'audit, je veux que **chaque** geste fait par une clé d'API porte la marque « clé API » et le numéro de la clé, afin de distinguer sans erreur ce qu'une intégration a fait de ce qu'une personne a fait (CO art. 957-964, OLICo art. 9).

## Contexte et preuve au code

- **Le défaut.** Un dépôt qui reçoit un `user_id: i64` nu ne sait pas qu'une clé agit ; il écrit `NewAuditLogEntry::user(user_id, …)` (`entities/audit_log.rs:216`), qui force `actor_type = User` et `actor_api_key_id = None`. Exemple vérifié : `routes/companies.rs:802-808` passe `current_user.user_id` à `companies::lock_books` (`repositories/companies.rs:1204`), route de `comptable_routes`, atteinte par une clé `read-write` ; l'entrée `books.locked` dit qu'une personne a verrouillé les livres. `require_not_pat` n'est posé qu'une fois, sur `admin_routes` (`crates/kesh-api/src/lib.rs:685`).
- **Le moyen existe** (Story 35-8a1) : `Acteur { user_id, api_key_id }` (`entities/audit_log.rs:173-187`, `Copy`), `NewAuditLogEntry::par(acteur, …)` (`:263`), `impl From<&CurrentUser> for Acteur` (`crates/kesh-api/src/audit.rs:38-45`), `NewAuditLogEntry::from_current_user` (`audit.rs:50-82`). Les écritures du journal, les rapprochements, les annulations de règlement, les rapports (`services/rapports.rs`) et les dépôts des Epics 81 à 88 et 104 l'emploient déjà : `fx_revaluation.rs:977`, `grouped_settlements.rs` (7 sites), `line_attributes.rs:787`, `project_reassignment.rs:804` par `par` ; `vat_codes.rs:688`, `vat_liabilities.rs:120`, `:138` par `for_actor(user_id, api_key_id, …)`. **Les sites des Epics 81 à 88 n'ajoutent donc aucun site à convertir** : la décision de Guy les couvre, l'inventaire les trouve déjà résolus (le seul `Acteur::utilisateur` de `vat_recoding.rs`, `:2051`, est sous `#[cfg(test)]` `:1843`).
- **L'inventaire existe** : la garde `crates/kesh-api/tests/audit_acteur_garde.rs` tient la table close `SITES` (`:197-390`) des sites de production qui écrivent ou construisent un acteur sans clé, site par site, avec leur raison. Recompté depuis la table (passe P1 de validation, `grep -cE '^    \("crates'`) : **91 entrées** (la fiche d'origine disait 94), dont **47 de raison `AConvertir`, soit 50 sites, dans 14 dépôts** de `kesh-db` (le kickoff disait « 53 mentions, 20 dépôts » : le grep comptait aussi la doc et les autres raisons). Aucun site `AConvertir` dans `kesh-api` ni `kesh-seed`.
- **Le chemin d'une clé** : `require_auth` (`middleware/auth.rs`) pose un `CurrentUser` dont `api_key_id = Some(id)` pour une clé (`:43-44`), `user_id` = créateur de la clé. Le journal garde aujourd'hui, pour les 50 sites : `actor_type = 'user'`, `actor_api_key_id = NULL`, `user_id` = créateur. Le créateur reste juste ; la clé se perd.
- **Ce que disent les manuels** : `docs/manual/fr/chapitres/administration/securite.tex:114` (point « Journal d'audit », encadré « L'attribution n'est pas encore complète », liste des gestes encore au nom de l'utilisateur, « Correction suivie à l'issue #431 ») ; `docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex:163` et `:175-180` (« Sans « (clé API) », l'opération peut aussi venir d'une clé », repère `R024`, exemples, renvoi au point du manuel d'administration). `docs/api-external.md` ne promet l'attribution qu'aux gestes qui la portent déjà (`:452`, `:690`, `:744`, `:2007`) ; `:96` motive la fermeture de `POST /accounts/vat-defaults` par « une clé y poserait jusqu'à 500 défauts tracés au nom de son créateur ».
- **Hors périmètre, écrit** : les appels d'outil du serveur MCP (`services/serveur_mcp.rs`, raison `Mcp`) — une clé MCP n'est pas une clé REST (#1057) ; le manuel dit déjà qu'un agent ne porte jamais la marque (`tracabilite-journal-d-audit.tex:177`, `le-serveur-mcp.tex:95`). Les entrées déjà écrites gardent `'user'` : elles ne se réécrivent pas (le journal est inaltérable, Story 25-1a).

## Inventaire clos des écrivains NON RÉSOLUS

Méthode (règle « Inventorier les sites NON RÉSOLUS ») : l'ensemble clos est la table `SITES` aux cinq motifs de la garde, **plus** deux relevés pour ce que ses angles morts laissent passer. Le développeur recompte tout à l'étape 0, depuis la source, et écrit l'écart au Change Log.

### A. Les 47 entrées `AConvertir` (50 sites) et le chemin qui doit passer l'acteur

Toutes reçoivent aujourd'hui un `user_id: i64`. Toutes recevront `acteur: Acteur` **à la place, à la même position**, et l'emploieront partout dans leur corps (trace par `par`, sous-gestes par `acteur`, plus aucun `Acteur::utilisateur(user_id)` ni `letterings::Actor { …, api_key_id: None }`).

| Dépôt (`crates/kesh-db/src/repositories/`) | Fonction (ligne de la signature) | Sites (motif) | Chemin qui passera l'acteur (route, `crates/kesh-api/src/routes/`) |
|---|---|---|---|
| `accounts.rs` | `create_in_tx` (`:229`) via `create` ; `update_in_tx_selon` (`:1543`, privée) via `update`, `apply_groups`, `apply_vat_defaults` ; `archive_guarded` (`:2271`) ; `reactivate` (`:2483`) | 4 (`User`) | `accounts.rs:699`, `:802`, `:1026`, `:1057` ; `apply_groups`/`apply_vat_defaults` (`:1095`, `:1124` ont déjà `Acteur::from(&current_user)`) |
| `bank_profiles.rs` | `create` (`:36`), `update` (`:218`), `delete` (`:310`) | 3 (`User`) | `bank_profiles.rs:208`, `:279`, `:306` |
| `companies.rs` | `lock_books` (`:1204`) | 1 (`User`) | `companies.rs:802` |
| `contacts.rs` | `create` (`:252`), `update` (`:524`), `archive` (`:653`) | 3 (`User`) | `contacts.rs:711`, `:777`, `:803` |
| `credit_notes.rs` | `create_credit_note` (`:396`) | 4 (2 `User`, 1 `ApiKeyNone`, 1 `Utilisateur`) | `credit_notes.rs:224` |
| `fiscal_years.rs` | `build_audit_entry` (`:304`, privée), appelée par `create`, `create_if_absent_in_tx` (`:526`), `update_name` (`:626`), `close`, `reopen` | 1 (`User`) | `fiscal_years.rs:311`, `:347`, `:526`, `:590` ; `onboarding.rs:1252` |
| `invoice_settlements_write.rs` | `settle_invoice` (`:119`), `write_off_invoice` (`:618`) | 6 (`User`, `ApiKeyNone`, `Utilisateur` chacune) | `invoices.rs:1371`, `:1450` |
| `invoices.rs` | `create` (`:777`), `update` (`:1216`), `unvalidate` (`:1647`), `validate_invoice` (`:2223`), `set_dunning_pause` (`:2748`) | 7 (5 `User`, 2 `Utilisateur`) | `invoices.rs:906`, `:975`, `:1086`, `:1035` ; `dunning_reminders.rs:230`, `:257` |
| `journal_entries.rs` | `create_opening_entry` (`:1352`) | 1 (`Utilisateur`) | `opening_balances.rs:506` |
| `opening_complement.rs` | `create_opening_complement_in_tx` (`:564`) via `create_opening_complement` | 1 (`Utilisateur`) | `opening_balances.rs:693` ; `bank_accounts.rs:1229` |
| `payment_batches.rs` | `create_batch` (`:273`), `confirm_batch` (`:770`, qui appelle `supplier_invoices::pay_in_tx` `:836`), `cancel_batch` (`:1024`) | 3 (`User`) | `payment_batches.rs:319`, `:430`, `:457` |
| `products.rs` | `create` (`:172`), `update` (`:302`), `archive` (`:427`) | 3 (`User`) | `products.rs:426`, `:517`, `:536` |
| `reconciliation_rules.rs` | `create_in_tx` (`:184`), `update_in_tx` (`:290`), `soft_delete_by_id_for_company` (`:462`) | 3 (`User`) | `reconciliation_rules.rs:407`, `:545`, `:591` |
| `supplier_invoices.rs` | `create_draft_in_tx_with_policy` (`:943`) et ses enveloppes ; `update_draft_in_tx_with_policy` (`:1134`) ; `validate_in_tx` (`:2094`) via `validate` ; `pay_in_tx` (`:2509`) via `pay` ; `cancel_in_tx` (`:3164`) via `cancel` | 10 (5 `User` dont 2×2, 2 `ApiKeyNone`, 2 `Utilisateur`) | `supplier_invoices.rs:804`, `:904`, `:959`, `:1025`, `:1056` ; `imported_supplier_invoices.rs:221` (`complete_import`) |

Total : **14 dépôts, 50 sites** ; côté production, **45 appels** dans **16 fichiers de routes** (relevé par motif qualifié, voir § Volume) et **8** dans `crates/kesh-seed/src/pieges.rs` (dont `fiscal_years::update_name` `:485`, absent du motif qualifié ; fixture : `Acteur::utilisateur(user_id)`, raison `Fixture` déjà écrite). Avec `update_name` et `create_if_absent_in_tx`, le motif rend 46 lignes dans 16 fichiers de `kesh-api/src` (recompte P1).

Le cas incohérent de #431 (`reconciliation_rule.deleted` attribué à la clé quand la règle était déjà inactive, `routes/reconciliation_rules.rs`, et à l'utilisateur quand la suppression est effective, `soft_delete_by_id_for_company`) se ferme avec la ligne `reconciliation_rules.rs` ci-dessus.

### B. Les écrivains qui ne prennent que le `user_id` (relevé par signature)

Relevé heuristique du 2026-12-19 (script de la fiche, `perl` sur les `fn` de `crates/*/src/*.rs` hors `mod tests` : paramètre `*user_id: i64`, aucun paramètre `Acteur`/`Actor`/`api_key_id`/`CurrentUser`, corps qui construit une `NewAuditLogEntry` ou appelle `build_audit_entry`) : **48 fonctions** (49 au recompte de la passe P1, `python3`, même critère, `\w*user_id`). Elles recoupent la table A, plus celles qui restent légitimement sans clé :

- **restent, raison finale** (11 : les dix de la liste, plus `repair_installation_in_tx`) : `routes/auth.rs` `tracer_vol_de_jeton`, `tracer_connexion_marquee` (`PreAuth`) ; `backup_schedule.rs::update_settings`, `companies.rs::{unlock_books, update_currency_settings}`, `company_dunning_settings.rs::update`, `company_invoice_settings.rs::update`, `installation_settings.rs::update_settings`, `invoices.rs::delete`, `supplier_invoices.rs::delete_draft_in_tx` (`AdminSansCle`, routes sous `require_not_pat`) ; `companies.rs::repair_installation_in_tx` (`Systeme`, non vue par le relevé : elle reçoit son acteur autrement — à confirmer à l'étape 0) ;
- **passent à l'acteur** : toutes les autres (table A, et `fiscal_years.rs::{create, create_if_absent_in_tx, update_name, close, reopen}` avec `build_audit_entry` ; `reopen` est une route d'administration mais partage le constructeur : elle reçoit l'acteur aussi, ce qui ne change rien pour elle).

`journal_entries::create_opening_entry`, `opening_complement::create_opening_complement_in_tx` et `supplier_invoices::pay_in_tx` n'apparaissent pas au relevé B (ils construisent un acteur, pas une entrée) : la garde neuve (T5) couvre aussi la construction d'un acteur.

### C. Le `None` positionnel (angle mort 1 de la garde)

Les 24 fonctions de production qui prennent un `*api_key_id: Option<i64>` (hors `for_actor`) ont été relevées, et leurs appels de production cherchés avec un `None` à une position d'argument : **aucun** en production (le seul relevé, `provider_imports.rs:790`, passe `current_user.api_key_id` ; le `None` y est un autre argument). Reste `crates/kesh-seed/src/pieges.rs:593-600` (`invoices::mark_emailed(…, user_id, None)`), fixture, raison `Fixture`. Relevé fait par expression régulière (les appels à parenthèses imbriquées lui échappent) : à refaire à l'étape 0, à la main sur les 24 noms.

## Décision technique

1. **Le dépôt reçoit l'acteur, à la place du `user_id`.** Chaque fonction de la table A (et ses enveloppes publiques) remplace `user_id: i64` par `acteur: Acteur`, à la même position ; son corps écrit `NewAuditLogEntry::par(acteur, …)` et passe `acteur` à ses sous-gestes (écriture, contre-passation, lettrage — `letterings::Actor` est un alias d'`Acteur`). `build_audit_entry` prend `acteur: Acteur` en premier argument (la garde des libellés lit l'action à l'index 1, inchangé). Patron déjà en place : `journal_entries::create` (`:442-448`), `invoice_settlements_write::cancel_settlement_in_tx` (`:1090-1096`).
2. **Une aide pour le cas courant (engagement pris envers l'agent de Beat).** Nouvelle méthode `CurrentUser::acteur(&self) -> Acteur`, dans `crates/kesh-api/src/audit.rs` à côté de `impl From<&CurrentUser> for Acteur`, que `From` réutilise (une seule construction). Chaque route écrit `current_user.acteur()` là où elle passait `current_user.user_id`. Les `Acteur::from(&current_user)` existants restent valides ; ils ne se réécrivent pas.
3. **Rien ne change pour les écrivains déjà résolus** : `NewAuditLogEntry::for_actor`, `::api_key`, `::par`, `from_current_user` gardent leur signature. `NewAuditLogEntry::user` et `Acteur::utilisateur` restent, réservés aux raisons finales de la garde (pré-authentification, démarrage, restauration, administration sous `require_not_pat`, fixture, tests).
4. **Les tests appellent avec `Acteur::utilisateur(uid)`.** Les tests ne sont pas comptés par la garde ; écrire l'acteur en toutes lettres y dit qu'aucune clé n'agit.
5. **Pas de conversion implicite `i64 → Acteur`.** *Variantes écartées* : `impl From<i64> for Acteur` avec `acteur: impl Into<Acteur>` (un `current_user.user_id` compilerait encore : c'est le défaut lui-même) ; une conversion réservée à la fonctionnalité `test-support` de `kesh-db` (l'unification des fonctionnalités de cargo la rendrait visible au code de production sous `cargo build --all-targets` : un défaut qui ne se verrait qu'à l'image Docker) ; des fonctions jumelles `_par(acteur)` gardant l'ancienne forme (une quarantaine de doublons, et l'ancienne forme resterait appelable).
6. **La garde échoue fermée** (T5) : la raison `AConvertir` disparaît de l'énumération `Raison` ; un site neuf sans clé ne peut plus entrer dans la table que sous une raison finale, laquelle exige sa liste close de références jusqu'à la route (`REFERENCES`, test `chaque_site_de_raison_finale_a_sa_liste_de_references`, `:824`). Un **sixième motif**, par signature, rougit sur tout écrivain neuf qui ne prendrait qu'un identifiant d'utilisateur, quelle que soit la façon dont il écrit sa trace. Le paramètre se reconnaît par son **type et son nom** : `i64` nommé `*user_id`, `uid`, `actor_id`, `acting_user` ou `created_by` (expression régulière `\b(\w*user_id|uid|\w*actor\w*_id|created_by)\s*:\s*i64`). Angles morts écrits à l'en-tête : un autre nom, ou un identifiant porté par un champ de structure (les deux `LinkRequest` portent `user_id` **et** `actor_api_key_id`, donc ne rougissent pas), et un appel par un import renommé (`E::for_actor`).
7. **Contrat de l'API** : aucune route, aucun champ, aucun code ne change. Le guide ne promettait l'attribution qu'aux gestes qui la portaient ; la correction lève une limite documentée au manuel d'administration. Selon § *Versions de l'API* : un ajout, `c`, sans ⚠️ (voir Q1). Les valeurs `actor_type = 'api_key'` existaient déjà dans le journal et l'export de souveraineté.

## Signature pour les contributeurs

*Section destinée à l'agent de Beat (Epics 85 à 87), envoyée par l'orchestrateur une fois la fiche validée.*

```rust
// ── kesh-db — inchangé ───────────────────────────────────────────────
// crates/kesh-db/src/entities/audit_log.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acteur { pub user_id: i64, pub api_key_id: Option<i64> }
impl Acteur {
    /// Sans clé : démarrage, pré-authentification, administration, fixture, tests.
    pub fn utilisateur(user_id: i64) -> Self;
}
impl NewAuditLogEntry {
    /// LA forme d'un dépôt qui écrit au journal.
    pub fn par(acteur: Acteur, action: impl Into<String>, entity_type: impl Into<String>,
               entity_id: i64, details_json: Option<serde_json::Value>) -> Self;
    /// Conservée : un dépôt qui reçoit déjà `(user_id, api_key_id)` n'a rien à changer.
    pub fn for_actor(user_id: i64, actor_api_key_id: Option<i64>, action: impl Into<String>,
                     entity_type: impl Into<String>, entity_id: i64,
                     details_json: Option<serde_json::Value>) -> Self;
    /// Réservée aux raisons finales de la garde (jamais sur un chemin qu'une clé atteint).
    pub fn user(user_id: i64, action: impl Into<String>, entity_type: impl Into<String>,
                entity_id: i64, details_json: Option<serde_json::Value>) -> Self;
}

// ── kesh-api — NOUVEAU : l'aide du cas courant ───────────────────────
// crates/kesh-api/src/audit.rs
impl CurrentUser {
    /// L'acteur de la requête : son utilisateur et, pour une clé d'API, la clé.
    pub fn acteur(&self) -> Acteur;
}
// ── kesh-api — inchangés ─────────────────────────────────────────────
impl From<&CurrentUser> for Acteur;                    // délègue à `acteur()`
NewAuditLogEntry::from_current_user(&current_user, action, entity_type, entity_id, details); // trait AuditActor
```

**La règle** : une fonction de dépôt qui écrit au journal prend `acteur: Acteur` (pas un `user_id: i64` seul) et écrit `NewAuditLogEntry::par(acteur, …)` ; la route lui passe `current_user.acteur()` ; un test lui passe `Acteur::utilisateur(uid)`.

**Fonctions dont la signature change** (`user_id: i64` → `acteur: Acteur`, même position ; liste à reconfirmer au commit final de la story) : `accounts::{create, create_in_tx, update, archive_guarded, reactivate}` ; `bank_profiles::{create, update, delete}` ; `companies::lock_books` ; `contacts::{create, update, archive}` ; `credit_notes::create_credit_note` ; `fiscal_years::{create, create_if_absent_in_tx, update_name, close, reopen}` ; `invoice_settlements_write::{settle_invoice, write_off_invoice}` ; `invoices::{create, update, unvalidate, validate_invoice, set_dunning_pause}` ; `journal_entries::create_opening_entry` ; `opening_complement::{create_opening_complement, create_opening_complement_in_tx}` ; `payment_batches::{create_batch, confirm_batch, cancel_batch}` ; `products::{create, update, archive}` ; `reconciliation_rules::{create_in_tx, update_in_tx, soft_delete_by_id_for_company}` ; `supplier_invoices::{create_draft*, update_draft*, validate, validate_in_tx, pay, pay_in_tx, cancel, cancel_in_tx}`.

**Ce que l'adaptation demande** (mécanique) : (a) un écrivain qui emploie déjà `par` ou `for_actor(user_id, api_key_id, …)` avec un paramètre de clé : **rien** ; (b) un appel de l'une des fonctions ci-dessus : `current_user.user_id` → `current_user.acteur()` en production, `uid` → `Acteur::utilisateur(uid)` en test ; (c) un écrivain neuf qui ne prendrait que `user_id: i64` : la garde `audit_acteur_garde.rs` rougit (motif 6) ; on lui donne l'acteur, ou une raison finale avec ses références si aucune clé ne peut l'atteindre. La 0.27.1 sort avant ses epics : le second arrivé résout (réponse de l'agent de Beat, Change Log du fichier d'epic, 2026-12-19).

## Critères d'acceptation

- **AC1 — chaque geste de la table A, fait par une clé `read-write`, écrit toutes ses traces au nom de la clé** : `actor_type = 'api_key'`, `actor_api_key_id` = la clé, `user_id` = son créateur ; **toutes** les entrées écrites par le geste (le geste, et ses sous-gestes : écriture, contre-passation, lettrage, délettrage, doublon confirmé), relevées par `audit_depuis` et vérifiées par `assert_toutes_a_la_cle` (liste exacte des actions, avec leur multiplicité).
- **AC2 — la session ne change pas** : le même geste fait en session écrit `actor_type = 'user'`, `actor_api_key_id = NULL`, `user_id` = l'utilisateur (`assert_toutes_a_l_utilisateur`), sur au moins un geste par dépôt de la table A.
- **AC3 — l'incohérence de #431 est fermée** : la suppression d'une règle de rapprochement active et celle d'une règle déjà inactive, faites par la même clé, écrivent `reconciliation_rule.deleted` avec le même `actor_type = 'api_key'`.
- **AC4 — la table `SITES` ne porte plus aucune entrée `AConvertir`**, et la variante `Raison::AConvertir` n'existe plus ; chaque site restant a une raison finale et sa liste close de références.
- **AC5 — garde fermée sur un écrivain neuf** : un écrivain de production qui ne prend qu'un `i64` d'utilisateur nommé `*user_id`, `uid`, `actor_id` ou `created_by` (sans `Acteur`, `Actor`, `*api_key_id`, `CurrentUser`) et qui construit une entrée d'audit ou un acteur fait rougir la garde, en nommant fichier et fonction, sauf s'il figure dans la table close des écrivains sans acteur avec une raison finale ; sondes positives à l'appui.
- **AC6 — aucun contrat ne change** : aucune route, champ ni code d'erreur ; les tests existants des routes touchées restent verts sans changer leurs assertions de réponse ; seule l'assertion d'attribution du test qui documentait la limite (`invoice_unvalidate_e2e.rs:590`) s'inverse.
- **AC7 — manuels et guide disent l'état réel** (§ Manuel) ; aucune phrase ne dit plus qu'un geste d'une clé REST est journalisé au nom d'une personne, hors serveur MCP et entrées antérieures.

## Tâches

- [ ] **T0 — Étape 0, recomptes** : recompter depuis la source la table A (`grep -E '^\s+\("crates.*AConvertir' crates/kesh-api/tests/audit_acteur_garde.rs`, nombre d'entrées et somme des sites), le relevé B (le script de la fiche, versionné dans `kesh-gate-logs/e110/110-2/`, jamais dans `/tmp`), le relevé C à la main sur les 24 noms, et le volume des appels (§ Volume). Écrire les écarts au Change Log. Confirmer que la 110-3 (`project_reassignment.rs`, déjà par `par`) est fusionnée dans l'epic avant de commencer (ordre du kickoff).
- [ ] **T1 — Tests rouges d'abord**, commités avant tout correctif, rouges par `actor_type = 'user'` (journal `kesh-gate-logs/e110/110-2/rouges.log`, avec le commit) : un binaire neuf `crates/kesh-api/tests/acteur_cle_e2e.rs` (montage commun, clé créée par `common::create_key_via_http`, aides `common::audit_traces`), **un test par route de la table A** (nom `cle_<geste>`, p. ex. `cle_verrouille_les_livres`, `cle_cree_un_contact`, `cle_valide_une_facture`, `cle_paie_une_facture_fournisseur`, `cle_confirme_un_lot_de_paiement`, `cle_supprime_une_regle_active`…), plus AC2 (un témoin de session par dépôt, vert au départ) et AC3. Le test vérifie d'abord que le montage pose ce que le geste exerce (sous-geste de lettrage présent, règle active, etc.).
- **Test existant à inverser (T1, commit rouge)** : `invoice_unvalidate_e2e.rs:590-632`, `la_validation_par_cle_ecrit_encore_l_ecriture_au_nom_du_createur`, **asserte la limite** (`("user", None, admin_id)`, doc : « le jour où ce test rougit, la limite est levée : mettre à jour le manuel et ce test »). Il devient vert-à-l'envers à la conversion de `validate_invoice` : il se renomme et s'inverse (`la_validation_par_cle_ecrit_l_ecriture_a_la_cle`, `assert_toutes_a_la_cle`) au commit de `invoices`, et `cle_valide_une_facture` le reprend (un seul test, pas deux). Recensé à la passe P1 : aucun autre test de `crates/*/tests` n'asserte une limite de #431 (grep `limite connue`, `au nom du créateur`, `"user", None` sur des gestes de clé : les autres sont des sessions ou le serveur MCP). **AC6 s'entend sans cette inversion.**
- [ ] **T2 — Aide du cas courant** : `CurrentUser::acteur()` dans `audit.rs` ; `From<&CurrentUser>` y délègue ; doc-comment `///`.
- [ ] **T3 — Pilote** (premier commit de correctif) : `companies::lock_books` et `contacts::{create, update, archive}`, routes et tests appelants ; la garde suit (entrées retirées) ; gate complet (exception `kesh-db`).
- [ ] **T4 — Déploiement, un commit par dépôt** de la table A, dans l'ordre du tableau : signature, corps (`par`, sous-gestes), routes, `kesh-seed/src/pieges.rs`, tests appelants (`Acteur::utilisateur(uid)`), entrées de la garde retirées. Chaque commit poussé ; gate ciblé entre deux (binaires touchés), **gate complet à chaque commit qui touche un dépôt** (exception `kesh-db`).
- [ ] **T5 — Garde fermée** (`audit_acteur_garde.rs`) : retirer `Raison::AConvertir` et sa documentation ; ajouter le **motif 6, par signature** (fonction de production à paramètre `i64` nommé selon l'expression de la Décision 6, sans `Acteur`/`Actor`/`*api_key_id`/`CurrentUser`, dont le corps contient `NewAuditLogEntry::`, `audit_log::insert`, `build_audit_entry(`, `Acteur {` ou `Actor {`), **sans seconde table recopiée** : une fonction est admise si `SITES` porte déjà une entrée de raison finale à son `(fichier, fonction)` (les onze fonctions restantes en ont une, et leurs références sont déjà dans `REFERENCES`) ; une fonction qui écrit sans motif des cinq (variable `None`, import renommé) n'a pas d'entrée et rougit : elle entre alors dans une courte table complémentaire `(fichier, fonction) → (raison finale, appelant)`, vide au départ ; sondes : (j) un écrivain neuf à `user_id: i64` seul rougit, (k) le même avec un paramètre `api_key_id: Option<i64>` ne rougit pas, (l) un écrivain dans un `mod tests` ne compte pas, (m) le même écrivain à `uid: i64` rougit, (n) un écrivain dont `SITES` porte déjà une raison finale ne rougit pas ; mettre à jour l'en-tête (« Ce qu'elle établit », « Angles morts » : l'angle mort 1 relevé à neuf, la date) ; recompter et écrire les totaux de la table dans son doc-comment (`:195`).
- [ ] **T6 — Garde des libellés** : `audit_label_registry.rs` vert sans changement attendu (`par` est déjà une forme lue à l'index 1, `build_audit_entry` garde l'action à l'index 1) ; si un site devient indirect, l'inscrire à `SITES_INDIRECTS`.
- [ ] **T7 — Doc-comments** : retirer les mentions de la dette #431 devenues fausses (grep `#431`, `dette #431`, `AConvertir`, `limitation « L2 »`, `au nom de l'utilisateur de la clé` sur `crates/`), p. ex. `routes/onboarding.rs:1245`, `supplier_invoices.rs` (commentaire Story 48-12a dans la garde `:369-372`), doc de `Acteur` (`entities/audit_log.rs:158-172`).
- [ ] **T8 — Manuel et guide** (§ Manuel), puis grep du symptôme (§ Propagation).
- [ ] **T9 — Mutations** (sur l'arbre commité ; script versionné sous `kesh-gate-logs/e110/110-2/mut/`, restauration par `git restore --worktree -- <fichier>` puis `touch <fichier>`) :

| Mutation | Doit être tuée par |
|---|---|
| M1 — `companies::lock_books` : trace par `NewAuditLogEntry::user(acteur.user_id, …)` | `cle_verrouille_les_livres`, la garde (motif 1) |
| M2 — `routes/contacts.rs` : `contacts::create(…, Acteur::utilisateur(current_user.user_id), …)` | `cle_cree_un_contact`, la garde (motif 2) |
| M3 — `CurrentUser::acteur()` rend `api_key_id: None` | tous les tests `cle_*`, la garde (motif 3) |
| M4 — `routes/invoices.rs` (validation) : `Acteur { api_key_id: current_user.api_key_id.filter(\|_\| false), ..current_user.acteur() }` (forme que la garde ne voit pas) | `cle_valide_une_facture` seul |
| M5 — `credit_notes::create_credit_note` : le lettrage reçoit `letterings::Actor { user_id: acteur.user_id, api_key_id: None }` | `cle_cree_un_avoir`, la garde (motif 3) |
| M6 — `fiscal_years::build_audit_entry` : `NewAuditLogEntry::par(Acteur::utilisateur(acteur.user_id), …)` | `cle_cloture_un_exercice` (ou le geste d'exercice testé), la garde (motif 2) |
| M7 — `supplier_invoices::pay_in_tx` : la contre-passation ou le lettrage sans clé (`Acteur::utilisateur` ou `api_key_id: None`) | `cle_paie_une_facture_fournisseur`, `cle_confirme_un_lot_de_paiement`, la garde (motifs 2 et 3) |
| M8 — un dépôt neuf factice `fn ecrit(tx, user_id: i64) { … NewAuditLogEntry::for_actor(user_id, cle_locale, …) }` où `cle_locale` est une variable `None` ; M8b : le même avec `uid: i64` | la garde (motif 6) seule (sondes j et m) |
| M9 — `reconciliation_rules::soft_delete_by_id_for_company` revient à `NewAuditLogEntry::user` | AC3, la garde (motif 1) |

Toute mutation survivante s'écrit au Change Log avec sa raison ; des mutations jouées ensemble se disent, chaque test tué nommé.

- [ ] **T10 — Gate complet et E2E complet** au dernier commit de code (§ Contrôles et gate) ; Notes de version ; Dev Agent Record.

## Manuel et documentation

*Une règle s'écrit une fois ; ailleurs on renvoie (décision de Guy du 2026-12-15). Le corps décrit la dernière version, sans « depuis la version X » ; l'historique va à l'annexe.*

- **`docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex`** (`:160-181`, ce qu'un administrateur lit d'une action faite par une clé) : la règle s'écrit ici. Dire : une opération faite par une clé API porte toujours « (clé API) » dans la colonne *Auteur* ; **le numéro de la clé ne se lit qu'à l'export CSV** (colonne *Clé API*, `routes/audit_log.rs:402` ; l'écran `audit-log/+page.svelte:379` n'affiche que la marque — `grep -n ApiKeyId` y est vide) : le manuel le dit, sans promettre un numéro à l'écran ; le nom affiché est celui du créateur de la clé ; un agent du serveur MCP ne porte jamais la marque (inchangé) ; les entrées écrites par une clé **avant la v0.27.1** peuvent ne pas la porter, et ne se corrigent pas. Retirer l'avertissement `R024` (« Sans « (clé API) », l'opération peut aussi venir d'une clé… ») et la liste d'exemples, et le renvoi au point « L'attribution n'est pas encore complète ». Garder la phrase sur les lots de paiement (`:180`), qui est une autre règle.
- **`docs/manual/fr/chapitres/administration/securite.tex:114`** : réduire le point « Journal d'audit » à une phrase et un renvoi à la section de traçabilité (`\S\ref{…}`) ; retirer l'encadré « L'attribution n'est pas encore complète » et sa liste de versions.
- **`docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`** : sous la section de la 0.27.1 (à créer par la première story de l'epic qui y écrit, sur le modèle de `\subsubsection{Passer à la 0.27.0}` `:79`), un paragraphe « Le journal d'audit attribue à la clé d'API tout ce qu'elle fait » (modèle `:358`), et l'annexe « Ce qui a changé, version par version » des deux manuels si l'epic y écrit l'entrée de la 0.27.1.
- **`docs/api-external.md`** : au § des clés (`:14`, « Une clé agit au nom de son créateur »), une phrase : chaque trace au journal d'audit d'un geste fait par une clé porte la clé (`actor_type = api_key`, numéro de la clé) et, comme utilisateur, son créateur ; hors serveur MCP. À `:96`, retirer le motif devenu faux (« une clé y poserait jusqu'à 500 défauts tracés au nom de son créateur ») sans rouvrir la route (Q2). Les mentions « et **la clé** qui l'a faite, quand c'est une clé » (`:452`, `:690`, `:2007`, `:3330`, `:3443`) restent vraies ; elles peuvent renvoyer à la phrase du § des clés (une règle, une fois). **Deux phrases deviennent fausses et se réécrivent** (relevé P1) : `:744` (« les autres gestes — un règlement saisi, un solde, un avoir — ne portent que l'utilisateur ([#431](…)) » : la liste des gestes sans clé et le renvoi à #431 sortent) et `:1295` (« un paiement fait par une clé depuis la fiche ou par un lot reste, lui, au nom du créateur de la clé »). `:1101` (« avant, elles portaient `'user'` (#892, #431), et celles déjà écrites le gardent ») reste vrai. Le recoupement `grep -nE "reste[a-z]* (lui |, lui, )?au nom|ne portent que l.utilisateur|#431" docs/api-external.md` se refait au commit du guide : il doit ne rendre que `:1101` et les lignes d'historique.
- **Brochure, fiche technique, site** : rien à changer (`datasheet.tex:67` « au nom de son créateur » reste vrai). Les PDF ne se commitent pas.
- **Propagation** : grep sur tout le dépôt, avant chaque passe, de `#431`, `pas encore complète`, `R024`, `au nom de son créateur`, `au nom du créateur`, `actor_type = 'user'`, `AConvertir`, `dette #431`, `L2` (doc-comments), dans le code, les fiches vivantes, les quatre catalogues i18n, les manuels `.tex` et les PDF aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Volume, et dérogation à la règle de splitting

### Volume (relevé 2026-12-19, à recompter en T0)

Motif des appels qualifiés : `git grep -cE '\b(accounts::(create|create_in_tx|update|update_in_tx|archive_guarded|archive|reactivate)|bank_profiles::(create|update|delete)|companies::lock_books|contacts::(create|update|archive)|credit_notes::create_credit_note|fiscal_years::(create|update|close|reopen)|invoice_settlements_write::(settle_invoice|write_off_invoice)|invoices::(create|update|unvalidate|validate_invoice|set_dunning_pause)|journal_entries::create_opening_entry|opening_complement::create_opening_complement(_in_tx)?|payment_batches::(create_batch|confirm_batch|cancel_batch)|products::(create|update|archive)|reconciliation_rules::(create_in_tx|update_in_tx|soft_delete_by_id_for_company)|supplier_invoices::(cancel_in_tx|cancel|create_draft(_in_tx)?(_with_policy)?|update_draft(_in_tx)?(_with_policy)?|pay(_in_tx)?|validate(_in_tx)?))\s*\('` (il manque `fiscal_years::update_name` et `create_if_absent_in_tx`, et les appels non qualifiés des `mod tests` des dépôts).

- **Production** : 61 lignes dans 22 fichiers, dont 45 appels de routes dans 16 fichiers de `kesh-api`, 7 dans `kesh-seed/src/pieges.rs`, le reste dans des `mod tests` de `kesh-db` ou des doc-comments.
- **Tests** : **≈ 1 031 appels dans 129 fichiers** (`crates/kesh-db/tests` 726, `crates/kesh-api/tests` 297, `crates/kesh-report/tests` 8), plus les appels non qualifiés des `mod tests`. Réécriture mécanique (`uid` → `Acteur::utilisateur(uid)`), guidée par le compilateur.

### Modules touchés

Code de production : **trois crates** — `kesh-db` (14 dépôts), `kesh-api` (`audit.rs`, 16 fichiers de routes), `kesh-seed` (`pieges.rs`). Les tests, la fiche, le manuel et le guide ne comptent pas comme modules (définition du CLAUDE.md, décision du Project Lead du 2026-11-21). **La borne de cinq modules n'est pas dépassée** ; le risque de taille tient au volume (≈ 50 sites, ≈ 1 100 appels de tests), non au nombre de modules.

### Dérogation règle de splitting

- **Décision de Guy du 2026-12-10** (Q2 de l'Epic 101, `_bmad-output/planning-artifacts/epic-101-corrections-0270.md`, § Décisions du Project Lead) : « **pas de scission** — fais tout d'un coup ». La story garde tous les sites, ceux des Epics 81 à 88 compris (aucun à convertir, § Contexte).
- **Ce qui tient lieu de découpage, dans la story** : un commit pilote (T3, deux dépôts) qui pose le motif, puis un commit mécanique par dépôt (T4), chacun poussé, revu fichier par fichier, la garde suivant à chaque commit ; la revue de code peut se faire par lots de dépôts.
- **Signal de recyclage** : si la validation recycle (défauts qui reviennent sous une autre forme, ou nés du correctif), l'orchestrateur le déclare à Guy et propose la variante simple (règle « Les cas rares s'écrivent… », premier recyclage), sans enchaîner les passes.

## Contrôles et gate

- Gate complet à chaque commit qui touche un dépôt (exception `kesh-db`), base remise à zéro avant ; au dernier commit : `scripts/gate-ci.sh` ou les quatre commandes du job `Backend (Rust)`, frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build` — aucun changement attendu, à faire tourner quand même au push), **E2E complet** (aucun écran ne change ; les parcours de factures, contacts, articles, lots de paiement touchent les routes modifiées). Tout sous `scripts/mem-guard.sh` et le verrou `flock`.
- Aucune recette visuelle : aucun contrôle visible ne change (la colonne *Auteur* affiche déjà « (clé API) » quand `actor_type = 'api_key'`).
- Le story file n'affirme que ce qui a tourné.

## Dev Notes

- **À préserver** : l'ordre des arguments de chaque fonction (l'acteur prend la place du `user_id`) ; les transactions et les rejeux (`retry_on_deadlock` capture l'acteur, `Copy`) ; le `user_id` de l'entrée reste celui du créateur de la clé (imputabilité, Story 17-2a) ; `company_id` de l'entrée reste posé par sous-SELECT sur `users.company_id` (Story 25-1c-zero), donc le créateur.
- **Les routes fermées aux clés** (`apply_groups`, `apply_vat_defaults`, `invoices::delete`, `delete_draft_in_tx`, routes d'administration) ne s'ouvrent pas ; leurs gardes `ensure_not_pat` / `require_not_pat` restent.
- **`AdminSansCle` qui deviendrait atteignable** : si l'étape 0 trouve qu'une fonction d'une raison finale est appelée par une route comptable, elle passe à l'acteur dans cette story (même module), sans issue.
- **Recoupements** : l'Epic 70 (v0.28.0) touche `repositories/products.rs` et `audit_acteur_garde.rs` ; la 110-2 entre la première, l'Epic 70 résout dans sa branche. Les Epics 85 à 87 de Beat (non publiés) ajoutent des écrivains d'audit : ils résolvent après la 0.27.1 (§ Signature pour les contributeurs). La 110-3 se fusionne d'abord dans l'epic.
- **Références** : fiches `35-8a1-audit-acteur-mecanisme.md`, `35-8a2-audit-acteur-ecritures.md`, `36-4-acteur-annulation-reglement.md` (tests « toutes traces », mutations de forme invisible à la garde).

## Questions pour Guy

- **Q1. ⚠️ en tête des notes de version ?** Le guide de l'API ne promettait l'attribution à la clé qu'aux gestes qui la portaient déjà, et **documentait la limite** pour les autres (`api-external.md:744`, `:1295`) : ce n'est donc pas un comportement contraire au contrat, c'est une limite documentée qu'on lève (le fichier d'epic ne demandait ⚠️ que si le guide promettait l'attribution : il ne la promet pas) ; le manuel d'administration disait la limite. Aucune route, aucun champ ne change ; seules les traces neuves d'une clé portent désormais `actor_type = 'api_key'`. Je recommande **pas de ⚠️ et pas de `b`** : une ligne sous « Corrigé », qui prévient qu'un filtre sur `actor_type = 'user'` dans un traitement de l'export de souveraineté verra moins de lignes pour les gestes d'une clé. La story ne dépend pas de la réponse.
- **Q2. Rouvrir aux clés la pose en lot des codes TVA (`POST /accounts/vat-defaults`) ?** Sa fermeture était motivée par l'attribution au créateur. Je recommande **de la laisser fermée** dans cette story (rouvrir une route est une fonctionnalité, et la route touche le domaine TVA de Beat), et de ne retirer du guide que le motif devenu faux. Si tu la veux ouverte, une issue à part.

## Notes de version (v0.27.1)

- **Corrigé** — Journal d'audit : toute opération faite par une clé d'API porte désormais la marque « clé API » (le numéro de la clé figure à l'export CSV du journal), y compris sur les factures clients et fournisseurs, les avoirs, les règlements, les comptes, les contacts, les articles, les profils bancaires, les lots de paiement, les règles de rapprochement, les exercices, le verrou de période et les soldes d'ouverture. Le nom affiché reste celui du créateur de la clé. Les entrées écrites avant cette version ne changent pas. Les appels du serveur MCP ne portent toujours pas la marque. (#431)

## Change Log

- 2026-12-19 — Fiche rédigée (Opus 5.5), statut `drafted`. Inventaire recompté : 47 entrées `AConvertir`, 50 sites, 14 dépôts (le kickoff disait 53 mentions, 20 dépôts) ; sites des Epics 81 à 88 et 104 déjà résolus ; colonne `actor_api_key_id` existante, aucune migration ; trois modules de production, dérogation écrite (décision de Guy du 2026-12-10) ; deux questions pour Guy, non bloquantes.
- 2026-12-19 — Validation P1 (Sonnet 5.5, contexte frais, rapport `kesh-gate-logs/e110/110-2-validate-p1.md`) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 5 LOW**, tous corrigés dans la fiche. MEDIUM : (1) `api-external.md:744` et `:1295` deviennent faux et n'étaient pas listés ; (2) le test `invoice_unvalidate_e2e.rs:590` asserte la limite et contredisait AC6 ; (3) le numéro de la clé ne se lit qu'à l'export CSV, non à l'écran (manuel et notes de version) ; (4) le motif 6 ne voyait que `*user_id` (AC5 sur-déclarait : nom élargi, sondes m et n, angles morts écrits). LOW : 91 entrées et non 94 ; « 13 restent » → 11 ; `pieges.rs` 8 appels (`update_name`) ; table du motif 6 recopiait `SITES` ; M7 à compléter de la garde. Recomptes confirmés : 47 entrées `AConvertir`, 50 sites, 14 dépôts ; 45/46 appels dans 16 fichiers de routes ; 1 042 appels dans 129 fichiers de tests (motif de la fiche, `update_name` compris) ; relevé B 49 fonctions ; colonne `actor_api_key_id` aux migrations `20260605000002`, `20260910000001`, `20260915000001` et au squash de test : aucune migration. Dépôts TVA de Beat (`vat_codes`, `vat_liabilities`) passent déjà la clé (`for_actor`). Statut `drafted`. Une passe P2 est requise (MEDIUM au-dessus de LOW).
