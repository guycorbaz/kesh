//! Garde des acteurs du journal d'audit — Story 35-8a1 (#431, #892 item 11 ;
//! C-e350-40, C-e350-49, C-e350-52).
//!
//! # Ce qu'elle établit
//!
//! ✅ Que **chaque site de production qui écrit ou construit un acteur sans clé
//! d'API** est inventorié, **site par site**, avec sa raison. Un dépôt qui
//! reçoit un `user_id: i64` nu ne peut pas savoir qu'une clé agit : il écrit
//! `NewAuditLogEntry::user`, et l'action d'une intégration est journalisée comme
//! celle d'une personne (#431). Cette garde fait rougir l'ajout, le retrait ou le
//! déplacement d'un site **sous l'une des cinq formes ci-dessous** ; et, pour les
//! sites d'une raison finale, l'ajout d'une **référence** à la fonction qui les
//! porte ou à un maillon de sa chaîne jusqu'à la route ([`REFERENCES`]). Ce qui lui
//! échappe est écrit plus bas (*Angles morts*).
//!
//! # L'inventaire des sites NON RÉSOLUS (D4-ter du `CLAUDE.md`)
//!
//! On n'énumère pas les formes qui attribuent la clé ; on inventorie l'ensemble
//! clos de ce qui ne l'attribue pas. **Cinq motifs** (et un sixième, par
//! signature : voir plus bas), cherchés sur la source
//! assainie **jointe** (blancs et retours à la ligne tolérés entre le nom et sa
//! parenthèse, et entre les arguments) :
//!
//! 1. `NewAuditLogEntry::user(` — la trace écrite sans clé ;
//! 2. `Acteur::utilisateur(` — l'acteur construit sans clé ;
//! 3. `api_key_id: None` — `actor_api_key_id: None` compris : un acteur ou une
//!    entrée littéralement sans clé (`letterings::Actor { …, api_key_id: None }`) ;
//! 4. `for_actor(<user_id>, None, …)` — la forme threadée, clé jetée ;
//! 5. `delete_in_tx(…, None, …)` — le `None` **positionnel** de la suppression
//!    d'une écriture (C-e350-52). **Forme morte depuis la Story 35-8a2** :
//!    `delete_in_tx` prend l'`Acteur` entier, un `None` à sa place ne compile
//!    plus, et la forme qui jetterait la clé est désormais
//!    `Acteur::utilisateur(…)` (motif 2). Le motif reste, avec sa sonde (h),
//!    par prudence contre un retour de l'ancienne signature.
//!
//! 6. **Par signature** (Story 110-2, #431) : une fonction de production dont un
//!    paramètre est un `i64` nommé comme un utilisateur (`*user_id`, `uid`,
//!    `*_uid`, `actor_id`, `*_actor_id`, `actor_*_id`, `acting_user`, `*_by`),
//!    sans `Acteur`, `Actor`, `CurrentUser` ni `*api_key_id`, et dont le corps
//!    écrit une trace ou construit un acteur, doit figurer dans [`SITES`] sous
//!    une raison finale (ou dans [`ECRIVAINS_NUS_COMPLEMENT`], vide). Ce motif
//!    ne rougit pas sur une forme inconnue : angles morts écrits plus bas.
//!
//! # Sa clé : le SITE, non le fichier
//!
//! La table [`SITES`] est close : `(fichier, fonction englobante, motif) →
//! (nombre, raison, appelant)`. Tout écart rougit en nommant fichier, fonction et
//! motif — un site neuf, un site converti sans que la table suive, un site qui
//! change de fonction. ⚠️ Un compte **par fichier** resterait vert quand on
//! ajoute un `::user` dans `lock_books` en convertissant `unlock_books`.
//!
//! La fonction englobante d'un site est le dernier `fn <nom>` ouvert avant lui,
//! par balayage textuel à profondeur d'accolades suivie (pas `syn` : un site dans
//! une macro y serait invisible). Deux fonctions homonymes d'un même fichier
//! partagent une entrée.
//!
//! # Les raisons
//!
//! Chaque site compté en a une ([`Raison`]) et cite l'appelant qui l'établit.
//! Une fonction atteinte aussi par une route comptable n'entre dans aucune raison
//! finale : elle reçoit l'acteur (Story 110-2 : la raison `AConvertir` n'existe
//! plus, la garde échoue fermée).
//!
//! ⚠️ **Une raison finale repose sur l'ensemble des appelants** (revue P1, B1 =
//! E1) : le texte du site ne bouge pas quand une route comptable se met à appeler
//! sa fonction. D'où [`REFERENCES`] : pour chaque fonction qui porte un site de
//! raison finale (hors [`Raison::Definition`]), et pour chaque maillon jusqu'à la
//! route, la liste close de ses références — appels qualifiés, pointeurs de
//! fonction de `lib.rs`, appels nus dans le fichier de définition ou par import.
//! Un appel ou une route de plus fait rougir la garde en nommant fichier et
//! fonction ; la personne qui l'ajoute doit alors dire si une clé l'atteint.
//! **Les colonnes `Raison` et `appelant` de [`SITES`] sont lues** : la raison
//! choisit les sites qui exigent une liste de références
//! (`chaque_site_de_raison_finale_a_sa_liste_de_references`), et l'appelant doit être
//! non vide (`chaque_entree_cite_son_appelant`). **Ce qui n'est pas contrôlé, c'est
//! leur vérité** : elle tient à la liste close, à la relecture et à la date de la
//! table (un renommage d'appelant y dérive en silence).
//!
//! # Angles morts, écrits
//!
//! 1. Le `None` positionnel passé à une fonction **autre que** `delete_in_tx` qui
//!    prend `actor_api_key_id: Option<i64>` : relevé à neuf à la Story 110-2 sur les
//!    fonctions de production à paramètre `*api_key_id: Option<i64>` (hors `for_actor`),
//!    appels cherchés avec un `None` à une position d'argument : **aucun** en
//!    production (angle mort 10). Reste `kesh-seed/src/pieges.rs`
//!    (`invoices::mark_emailed`, fixture). Un `None` à une position d'argument
//!    de plus ne serait pas vu des cinq premiers motifs.
//! 2. Un fichier de `src` **entièrement** sous `#[cfg(test)]` par un `mod x;` ou
//!    un `#[path]` de son parent (`pre_upgrade_backup/tests.rs`,
//!    `kesh-core/src/bank_imports/manual_tests.rs`,
//!    `kesh-api/src/qr_decode_synthetique.rs`) est lu comme de la production :
//!    aucun site aujourd'hui, mais un site futur y serait compté (faux rouge, non
//!    faux vert).
//! 3. Les limites de `source_assainie` (`common/source_assainie.rs`, écrites à son
//!    doc-comment) : un `//` dans une chaîne tronque la ligne — et l'accolade
//!    perdue fausse la profondeur, donc l'attribution, **de toute la suite du
//!    fichier** (`mcp/reseau.rs` : `"://"`, `"http://{hote}"`, aucun site
//!    aujourd'hui) ; les commentaires de bloc ne sont pas retirés ; les chaînes
//!    brutes ne sont pas comprises ; un `#[cfg(test)]` posé sur un **champ** ou un
//!    **bras** (item sans accolade ni `;`) masque jusqu'à la première ligne qui
//!    ouvre une accolade après la fermeture (faux vert possible ; aucun cas en
//!    production, revue P1, E4).
//! 4. Le motif 4 ne voit pas un premier argument qui porte une parenthèse ou une
//!    virgule (`for_actor(u.id(), None, …)`).
//! 5. Un `#[cfg(test)]` qui n'est pas seul sur sa ligne n'est pas masqué : le site
//!    qu'il garde est compté (faux rouge).
//! 6. **Les formes non qualifiées ou renommées** : `Self::user(` et
//!    `Self::for_actor(…, None, …)` dans `impl NewAuditLogEntry`
//!    (`entities/audit_log.rs` : le corps de `for_actor` ; une réécriture de `par`
//!    en `Self::user` — mutation M2 — n'est vue que par le test d'AC3) ; un import
//!    renommé (`use … NewAuditLogEntry as E;` puis `E::user(`) ; un `None` porté
//!    par une variable, un champ abrégé (`Acteur { user_id, api_key_id }` après
//!    `let api_key_id = None;`) ou écrit `Option::None`.
//! 7. **`fonctions_par_ligne`** lit les `fn <nom>` **dans les chaînes** (un
//!    `"… fn x …"` met `x` en attente, et la prochaine accolade ouvre une fausse
//!    fonction ; les cas présents sont tous dans des `mod tests` masqués), et
//!    l'état « dans une chaîne » de `accolades_hors_chaines` repart de zéro à
//!    chaque ligne : une chaîne sur plusieurs lignes peut fausser la profondeur.
//! 8. **[`REFERENCES`]** compte le **texte** du chemin qualifié, chaînes comprises
//!    (le libellé de rejeu `retry_on_deadlock("company_invoice_settings::update",
//!    …)` compte pour une référence) ; un appel nu n'est vu que dans le fichier de
//!    définition ou dans un fichier dont un `use` nomme le module puis la
//!    fonction — un appel par un alias, par un glob (`use …::module::*;`) ou par un
//!    import sans le nom du module (`use super::verrou;`) lui échappe ; échappent
//!    aussi (#1133) un appel `self::<nom>(` dans le fichier de définition (le
//!    filtre des chemins écarte ce qui suit `:`) et un pointeur de fonction **nu**
//!    après un import à accolades (`post(unlock_company_books)`, sans parenthèse
//!    d'appel) — aucun cas au code de la 0.29.0 (greps rejoués sur `kesh-api/src`
//!    et `kesh-db/src`, Story 114-2) ; toutes les
//!    routes s'enregistrent dans `build_router_avec_registre` : une route de plus
//!    vers un même handler, quel que soit son routeur, ne se voit qu'à son compte
//!    (1 → 2) — ce qui suffit à rougir, sans dire lequel des routeurs.
//!    Le **déplacement** d'un handler d'`admin_routes` vers `comptable_routes` garde son
//!    compte à 1 : c'est `admin_pat_denied_e2e::block_declares_exactly_the_listed_couples`
//!    qui le voit (le bloc admin compte un constructeur de méthode de moins que
//!    `ADMIN_COUPLES` ; mutation jouée le 2026-12-21, #1137). Cela vaut pour un
//!    **déplacement simple** : l'**échange** de deux handlers de même méthode entre les deux
//!    routeurs laisse tous ces comptes intacts ; seule la partie HTTP du même fichier (chaque
//!    couple de `ADMIN_COUPLES` attendu en 403 sous PAT) le verrait, **non éprouvée par
//!    mutation** (angle mort assumé).
//! 9. **La chaîne de `Mcp` s'arrête au premier maillon** (`entree_appel`,
//!    `entree_prompt` et leurs appelants directs, des outils du serveur MCP) :
//!    une clé MCP n'est pas une clé REST (#1057).
//! 10. **Le motif 6 (par signature)** ne voit ni un autre nom que ceux de la
//!     Story 110-2, ni un autre type (`Option<i64>`, `&i64`, `u64` :
//!     `invoice_email.rs` porte un `actor_user_id: Option<i64>`), ni un
//!     identifiant porté par un champ de structure, une variante d'énumération ou
//!     un n-uplet (`LinkRequest`, `RepairTrigger::Restore { actor_user_id, … }`,
//!     `DemoFacts.actor`), ni un paramètre de closure, ni un appel par un import
//!     renommé (`E::for_actor`). Une entrée construite par l'appelant et passée
//!     toute faite est vue là où elle se construit, par les motifs 1 à 5.
//!     Le `None` positionnel (angle mort 1), relevé à neuf à la Story 110-2 sur
//!     les fonctions à `*api_key_id: Option<i64>` : aucun en production ;
//!     `kesh-seed/src/pieges.rs` (`invoices::mark_emailed`, fixture) reste seul.

#[path = "common/source_assainie.rs"]
mod assainissement;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use assainissement::{
    accolades_hors_chaines, args_de, fichiers_de_production, racine_crates, source_assainie,
};
use regex::Regex;

/// Les cinq motifs d'un acteur sans clé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Motif {
    /// `NewAuditLogEntry::user(`
    User,
    /// `Acteur::utilisateur(`
    Utilisateur,
    /// `api_key_id: None` (`actor_api_key_id: None` compris)
    ApiKeyNone,
    /// `for_actor(<user_id>, None, …)`
    ForActorNone,
    /// `delete_in_tx(…, None, …)`
    DeleteInTxNone,
}

/// Pourquoi un site écrit ou construit un acteur sans clé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Raison {
    /// Avant toute authentification : aucune clé ne peut agir.
    PreAuth,
    /// Le démarrage ou un geste sans requête ; l'acteur est choisi par l'appelant.
    Systeme,
    /// La restauration d'une sauvegarde signe par l'administrateur du jeu
    /// restauré (`audit_uid`), délibérément ; route sous `require_not_pat`.
    Restauration,
    /// Ce qui construit un acteur sans être une trace (corps d'un constructeur).
    Definition,
    /// Le serveur MCP : une clé MCP n'est pas une clé REST (suivi à #1057).
    Mcp,
    /// Atteint seulement par `admin_routes` sous `require_not_pat`, ou par un
    /// handler qui refuse une clé (`ensure_not_pat`).
    AdminSansCle,
    /// Une fixture (`kesh-seed/src/pieges.rs`, derrière la fonctionnalité
    /// `pieges`) : pas de requête, pas de clé (Story 35-8a2).
    Fixture,
}

use Motif::{ApiKeyNone, User, Utilisateur};
use Raison::{AdminSansCle, Definition, Fixture, Mcp, PreAuth, Restauration, Systeme};

/// **La table close des sites.** `(fichier, fonction englobante, motif, nombre,
/// raison, appelant qui établit la raison)` — l'appelant se nomme par sa fonction, sans numéro de ligne ;
/// une route comptable
/// (`comptable_routes`) est atteinte par une clé `read-write`.
///
/// Recomptée depuis la source à la Story 35-8a1, puis à la Story 35-8a2 : les
/// écritures des routes du journal, des rapprochements et du dé-rapprochement
/// d'une écriture seule reçoivent l'acteur ; **aucune** entrée `Utilisateur` pour
/// `routes/reconciliation.rs`, `routes/journal_entries.rs` ni
/// `repositories/reconciliation_cancel.rs` (AC5b) ; le cinquième motif
/// (`delete_in_tx(…, None, …)`) tombe à zéro : `delete_in_tx` prend l'acteur.
/// Puis à la Story 36-4 (#1131) : les deux `cancel_settlement_in_tx` (règlement
/// client, paiement fournisseur) prennent l'acteur, que leurs routes et le
/// dé-rapprochement leur passent — leurs six entrées `AConvertir` sortent de la
/// table (93 entrées et 98 sites → 87 et 92).
///
/// Puis à la Story 110-2 (#431) : les quarante-sept entrées `AConvertir` (cinquante
/// sites, quatorze dépôts) reçoivent l'acteur et sortent de la table, et la
/// raison `AConvertir` disparaît ; la table dit **44 entrées** (30 `AdminSansCle`,
/// 5 `PreAuth`, 3 `Definition`, 2 `Systeme`, 2 `Mcp`, 1 `Restauration`,
/// 1 `Fixture`) et **59 sites** (recomptés depuis le tableau ; `semer` de
/// `kesh-seed` porte les dix appels de la fixture).
///
/// Puis à la reprise de main (v0.29.0) dans l'Epic 70 : `products::remove_price`
/// (Story 70-1c, `admin_routes`) entre en `AdminSansCle`, `products::add_price`
/// reçoit l'acteur — **45 entrées** (31 `AdminSansCle`) et **60 sites**.
#[rustfmt::skip]
const SITES: &[(&str, &str, Motif, usize, Raison, &str)] = &[
    // ── kesh-api ────────────────────────────────────────────────────────────
    ("crates/kesh-api/src/auth/bootstrap.rs", "ensure_admin_user", User, 2, Systeme,
        "démarrage (`main.rs` → `auth::bootstrap`), sans requête"),
    ("crates/kesh-api/src/middleware/auth.rs", "require_auth", ApiKeyNone, 1, Definition,
        "le `CurrentUser` d'une session JWT"),
    // Story 88-1a (AC-2 bis) : 2 → 3, l'entrée `account.freeze_restored`.
    ("crates/kesh-api/src/routes/admin.rs", "run_backup_and_restore", User, 3, Restauration,
        "`full_import` (`POST /api/v1/admin/full-import`, `require_not_pat` ; `ensure_not_pat` admin.rs:207) — `user_id = audit_uid`"),
    ("crates/kesh-api/src/routes/api_keys.rs", "create", User, 1, AdminSansCle,
        "`POST /api/v1/settings/api-keys`, `ensure_not_pat` (api_keys.rs:122)"),
    ("crates/kesh-api/src/routes/api_keys.rs", "revoke", User, 1, AdminSansCle,
        "`DELETE /api/v1/settings/api-keys/{id}`, `ensure_not_pat` (api_keys.rs:222)"),
    ("crates/kesh-api/src/routes/auth.rs", "change_password_with", User, 1, AdminSansCle,
        "`PUT /api/v1/auth/password`, `change_password` refuse une clé (auth.rs:635)"),
    ("crates/kesh-api/src/routes/auth.rs", "process_forgot_password_match", User, 1, PreAuth,
        "`forgot_password`, sans session"),
    ("crates/kesh-api/src/routes/auth.rs", "reset_password", User, 1, PreAuth,
        "`POST` de fin de réinitialisation, sans session"),
    ("crates/kesh-api/src/routes/auth.rs", "tracer_vol_de_jeton", User, 1, PreAuth,
        "`refresh` : vol de session détecté, sans jeton d'accès"),
    ("crates/kesh-api/src/routes/auth.rs", "tracer_connexion_marquee", User, 1, PreAuth,
        "`login` : la connexion « rester connecté » s'inscrit, avant toute session (2067a)"),
    ("crates/kesh-api/src/routes/companies.rs", "update_company_address", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/companies.rs", "update_company_contact_details", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/companies.rs", "update_company_email", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/companies.rs", "update_company_name", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/companies.rs", "update_company_ide", User, 1, AdminSansCle,
        "`admin_routes` (lib.rs, à côté de `/name`), `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_envois.rs", "decider_envoi", User, 2, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_keys.rs", "create_mcp_key", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_keys.rs", "revoke_mcp_key", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_keys.rs", "set_mcp_key_send_validation", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_prompts.rs", "ajouter_version", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_prompts.rs", "approuver_version", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_prompts.rs", "creer_prompt", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_prompts.rs", "refuser_version", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_prompts.rs", "revenir_au_standard", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/mcp_server_settings.rs", "update_mcp_server_settings", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/setup.rs", "create_admin", User, 1, PreAuth,
        "`POST /api/v1/setup/admin`, avant tout compte"),
    ("crates/kesh-api/src/routes/users.rs", "create_user", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/users.rs", "disable_user", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/users.rs", "reset_password", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/routes/users.rs", "update_user", User, 1, AdminSansCle,
        "`admin_routes`, `require_not_pat`"),
    ("crates/kesh-api/src/services/serveur_mcp.rs", "entree_appel", User, 1, Mcp,
        "le serveur MCP (`serveur_mcp.rs:230`, `envois_mcp.rs:231`, `prompts_mcp.rs:590`), clé MCP — #1057"),
    ("crates/kesh-api/src/services/serveur_mcp.rs", "entree_prompt", User, 1, Mcp,
        "le serveur MCP (`serveur_mcp.rs:327`), clé MCP — #1057"),
    // ── kesh-db ─────────────────────────────────────────────────────────────
    ("crates/kesh-db/src/entities/audit_log.rs", "user", ApiKeyNone, 1, Definition,
        "corps de `NewAuditLogEntry::user`"),
    ("crates/kesh-db/src/entities/audit_log.rs", "utilisateur", ApiKeyNone, 1, Definition,
        "corps d'`Acteur::utilisateur`"),
    ("crates/kesh-db/src/repositories/backup_schedule.rs", "update_settings", User, 1, AdminSansCle,
        "`PUT /api/v1/admin/backup-schedule`, `require_not_pat`"),
    ("crates/kesh-db/src/repositories/companies.rs", "repair_installation_in_tx", User, 1, Systeme,
        "démarrage (`bootstrap.rs:411`) et restauration (`admin.rs:553`, `require_not_pat`) ; acteur choisi par l'appelant"),
    ("crates/kesh-db/src/repositories/companies.rs", "unlock_books", User, 1, AdminSansCle,
        "`unlock_company_books`, `require_not_pat`"),
    ("crates/kesh-db/src/repositories/companies.rs", "update_currency_settings", User, 1, AdminSansCle,
        "`update_currency_settings`, `require_not_pat` — Story 37-1"),
    ("crates/kesh-db/src/repositories/companies.rs", "update_leases_settings", User, 1, AdminSansCle,
        "`update_leases_settings`, `require_not_pat` — Story 80-6"),
    ("crates/kesh-db/src/repositories/company_dunning_settings.rs", "update", User, 1, AdminSansCle,
        "`update_dunning_settings`, `require_not_pat`"),
    ("crates/kesh-db/src/repositories/company_invoice_settings.rs", "update", User, 1, AdminSansCle,
        "`update_invoice_settings`, `require_not_pat`"),
    ("crates/kesh-db/src/repositories/installation_settings.rs", "update_settings", User, 2, AdminSansCle,
        "`update_session_settings`, `require_not_pat` ; deux sites : `admin.session_settings_updated` et, à la coupure de la fonction « rester connecté », `admin.remember_device_disabled` (2067a)"),
    ("crates/kesh-db/src/repositories/invoices.rs", "delete", User, 1, AdminSansCle,
        "`delete_invoice`, `require_not_pat`"),
    // Story 70-1c (#1832, F1) : le retrait d'un prix daté est une route d'administration
    // (`admin_routes`, `require_not_pat`) ; l'ajout reçoit l'acteur (reprise de main v0.29.0).
    ("crates/kesh-db/src/repositories/products.rs", "remove_price", User, 1, AdminSansCle,
        "`remove_product_price` (`admin_routes`, `DELETE /api/v1/products/{id}/prices/{price_id}`, `require_not_pat`)"),
    ("crates/kesh-db/src/repositories/supplier_invoices.rs", "delete_draft_in_tx", User, 2, AdminSansCle,
        "`delete_supplier_invoice`, `require_not_pat`"),
    // ── kesh-seed ───────────────────────────────────────────────────────────
    ("crates/kesh-seed/src/pieges.rs", "semer", Utilisateur, 10, Fixture,
        "fixture des pièges (fonctionnalité `pieges`) : seuls des tests l'appellent (`tests/common/mcp_pieges.rs`) — 35-8a2"),
];

/// Une référence déclarée : `(fichier, fonction englobante, nombre)`.
type Reference = (&'static str, &'static str, usize);

/// **Les références closes des fonctions de raison finale**, et de chaque maillon
/// jusqu'à la route (revue P1, B1 = E1 ; C-e358a1-3) : `(chemin qualifié,
/// fichier de définition, [(fichier, fonction englobante, nombre)])`. Recomptées
/// depuis la source (Change Log de la fiche).
#[rustfmt::skip]
const REFERENCES: &[(&str, &str, &[Reference])] = &[
    // ── Systeme ──
    ("bootstrap::ensure_admin_user", "crates/kesh-api/src/auth/bootstrap.rs",
        &[("crates/kesh-api/src/main.rs", "main", 1)]),
    ("companies::repair_installation_in_tx", "crates/kesh-db/src/repositories/companies.rs",
        &[("crates/kesh-api/src/auth/bootstrap.rs", "repair_installation_at_startup", 1),
          ("crates/kesh-api/src/routes/admin.rs", "run_backup_and_restore", 1)]),
    ("bootstrap::repair_installation_at_startup", "crates/kesh-api/src/auth/bootstrap.rs",
        &[("crates/kesh-api/src/auth/bootstrap.rs", "ensure_admin_user", 1)]),
    // ── Restauration ──
    ("admin::run_backup_and_restore", "crates/kesh-api/src/routes/admin.rs",
        &[("crates/kesh-api/src/routes/admin.rs", "full_import", 1)]),
    ("routes::admin::full_import", "crates/kesh-api/src/routes/admin.rs", &[(LIB, ROUTEUR, 1)]),
    // ── PreAuth ──
    ("routes::setup::create_admin", "crates/kesh-api/src/routes/setup.rs", &[(LIB, ROUTEUR, 1)]),
    ("auth::process_forgot_password_match", "crates/kesh-api/src/routes/auth.rs",
        &[("crates/kesh-api/src/routes/auth.rs", "process_forgot_password_request", 1)]),
    ("auth::process_forgot_password_request", "crates/kesh-api/src/routes/auth.rs",
        &[("crates/kesh-api/src/routes/auth.rs", "forgot_password", 1)]),
    ("routes::auth::forgot_password", "crates/kesh-api/src/routes/auth.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::auth::reset_password", "crates/kesh-api/src/routes/auth.rs", &[(LIB, ROUTEUR, 1)]),
    ("auth::tracer_vol_de_jeton", "crates/kesh-api/src/routes/auth.rs",
        &[("crates/kesh-api/src/routes/auth.rs", "refresh", 1)]),
    ("routes::auth::refresh", "crates/kesh-api/src/routes/auth.rs", &[(LIB, ROUTEUR, 1)]),
    ("auth::tracer_connexion_marquee", "crates/kesh-api/src/routes/auth.rs",
        &[("crates/kesh-api/src/routes/auth.rs", "login", 1)]),
    ("routes::auth::login", "crates/kesh-api/src/routes/auth.rs", &[(LIB, ROUTEUR, 1)]),
    // ── AdminSansCle : handlers ──
    ("routes::api_keys::create", "crates/kesh-api/src/routes/api_keys.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::api_keys::revoke", "crates/kesh-api/src/routes/api_keys.rs", &[(LIB, ROUTEUR, 1)]),
    ("auth::change_password_with", "crates/kesh-api/src/routes/auth.rs",
        &[("crates/kesh-api/src/routes/auth.rs", "change_password", 1)]),
    ("routes::auth::change_password", "crates/kesh-api/src/routes/auth.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::companies::update_company_address", "crates/kesh-api/src/routes/companies.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::companies::update_company_contact_details", "crates/kesh-api/src/routes/companies.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::companies::update_company_email", "crates/kesh-api/src/routes/companies.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::companies::update_company_name", "crates/kesh-api/src/routes/companies.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::companies::update_company_ide", "crates/kesh-api/src/routes/companies.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_envois::decider_envoi", "crates/kesh-api/src/routes/mcp_envois.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_keys::create_mcp_key", "crates/kesh-api/src/routes/mcp_keys.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_keys::revoke_mcp_key", "crates/kesh-api/src/routes/mcp_keys.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_keys::set_mcp_key_send_validation", "crates/kesh-api/src/routes/mcp_keys.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_prompts::ajouter_version", "crates/kesh-api/src/routes/mcp_prompts.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_prompts::approuver_version", "crates/kesh-api/src/routes/mcp_prompts.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_prompts::creer_prompt", "crates/kesh-api/src/routes/mcp_prompts.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_prompts::refuser_version", "crates/kesh-api/src/routes/mcp_prompts.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_prompts::revenir_au_standard", "crates/kesh-api/src/routes/mcp_prompts.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::mcp_server_settings::update_mcp_server_settings", "crates/kesh-api/src/routes/mcp_server_settings.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::users::create_user", "crates/kesh-api/src/routes/users.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::users::disable_user", "crates/kesh-api/src/routes/users.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::users::reset_password", "crates/kesh-api/src/routes/users.rs", &[(LIB, ROUTEUR, 1)]),
    ("routes::users::update_user", "crates/kesh-api/src/routes/users.rs", &[(LIB, ROUTEUR, 1)]),
    // ── AdminSansCle : dépôts, puis leur handler ──
    ("backup_schedule::update_settings", "crates/kesh-db/src/repositories/backup_schedule.rs",
        &[("crates/kesh-api/src/routes/backup_schedule.rs", "update_backup_schedule", 1)]),
    ("routes::backup_schedule::update_backup_schedule", "crates/kesh-api/src/routes/backup_schedule.rs", &[(LIB, ROUTEUR, 1)]),
    ("companies::unlock_books", "crates/kesh-db/src/repositories/companies.rs",
        &[("crates/kesh-api/src/routes/companies.rs", "unlock_company_books", 1)]),
    ("routes::companies::unlock_company_books", "crates/kesh-api/src/routes/companies.rs", &[(LIB, ROUTEUR, 1)]),
    // Deux : l'appel, et le libellé du rejeu (`retry_on_deadlock("companies::update_currency_settings", …)`).
    // Plus le routeur : le handler porte le même nom, et le texte
    // `routes::companies::update_currency_settings` de `lib.rs` contient le chemin du dépôt.
    ("companies::update_currency_settings", "crates/kesh-db/src/repositories/companies.rs",
        &[("crates/kesh-api/src/routes/companies.rs", "update_currency_settings", 2),
          (LIB, ROUTEUR, 1)]),
    ("routes::companies::update_currency_settings", "crates/kesh-api/src/routes/companies.rs", &[(LIB, ROUTEUR, 1)]),
    // De même : l'appel, le libellé du rejeu, et le routeur (handler du même nom).
    ("companies::update_leases_settings", "crates/kesh-db/src/repositories/companies.rs",
        &[("crates/kesh-api/src/routes/companies.rs", "update_leases_settings", 2),
          (LIB, ROUTEUR, 1)]),
    ("routes::companies::update_leases_settings", "crates/kesh-api/src/routes/companies.rs", &[(LIB, ROUTEUR, 1)]),
    ("company_dunning_settings::update", "crates/kesh-db/src/repositories/company_dunning_settings.rs",
        &[("crates/kesh-api/src/routes/company_dunning_settings.rs", "update_dunning_settings", 1)]),
    ("routes::company_dunning_settings::update_dunning_settings", "crates/kesh-api/src/routes/company_dunning_settings.rs", &[(LIB, ROUTEUR, 1)]),
    // Deux : l'appel, et le libellé du rejeu (`retry_on_deadlock("company_invoice_settings::update", …)`).
    ("company_invoice_settings::update", "crates/kesh-db/src/repositories/company_invoice_settings.rs",
        &[("crates/kesh-api/src/routes/company_invoice_settings.rs", "update_invoice_settings", 2)]),
    ("routes::company_invoice_settings::update_invoice_settings", "crates/kesh-api/src/routes/company_invoice_settings.rs", &[(LIB, ROUTEUR, 1)]),
    ("installation_settings::update_settings", "crates/kesh-db/src/repositories/installation_settings.rs",
        &[("crates/kesh-api/src/routes/session_settings.rs", "update_session_settings", 1)]),
    ("routes::session_settings::update_session_settings", "crates/kesh-api/src/routes/session_settings.rs", &[(LIB, ROUTEUR, 1)]),
    ("invoices::delete", "crates/kesh-db/src/repositories/invoices.rs",
        &[("crates/kesh-api/src/routes/invoices.rs", "delete_invoice", 1)]),
    ("routes::invoices::delete_invoice", "crates/kesh-api/src/routes/invoices.rs", &[(LIB, ROUTEUR, 1)]),
    ("products::remove_price", "crates/kesh-db/src/repositories/products.rs",
        &[("crates/kesh-api/src/routes/products.rs", "remove_product_price", 1)]),
    ("routes::products::remove_product_price", "crates/kesh-api/src/routes/products.rs", &[(LIB, ROUTEUR, 1)]),
    ("supplier_invoices::delete_draft_in_tx", "crates/kesh-db/src/repositories/supplier_invoices.rs",
        &[("crates/kesh-db/src/repositories/supplier_invoices.rs", "delete_draft", 1)]),
    ("supplier_invoices::delete_draft", "crates/kesh-db/src/repositories/supplier_invoices.rs",
        &[("crates/kesh-api/src/routes/supplier_invoices.rs", "delete_supplier_invoice", 1)]),
    ("routes::supplier_invoices::delete_supplier_invoice", "crates/kesh-api/src/routes/supplier_invoices.rs", &[(LIB, ROUTEUR, 1)]),
    // ── Mcp : le premier maillon seulement (angle mort 9) ──
    ("serveur_mcp::entree_appel", "crates/kesh-api/src/services/serveur_mcp.rs",
        &[("crates/kesh-api/src/services/envois_mcp.rs", "deposer", 1),
          ("crates/kesh-api/src/services/prompts_mcp.rs", "proposer", 1),
          ("crates/kesh-api/src/services/serveur_mcp.rs", "journaliser_appel", 1)]),
    ("serveur_mcp::entree_prompt", "crates/kesh-api/src/services/serveur_mcp.rs",
        &[("crates/kesh-api/src/services/serveur_mcp.rs", "journaliser_prompt", 1)]),
    // ── Fixture (Story 35-8a2) : aucune référence de production ──
    ("pieges::semer", "crates/kesh-seed/src/pieges.rs", &[]),
];

/// Le routeur : toutes les routes s'enregistrent dans cette fonction de `lib.rs`
/// — `admin_routes` (sous `require_not_pat`), `comptable_routes` et les routes
/// publiques. Une référence de plus à un handler, quel que soit le routeur qui
/// l'ajoute, fait passer son compte de 1 à 2.
const LIB: &str = "crates/kesh-api/src/lib.rs";
const ROUTEUR: &str = "build_router_avec_registre";

// ---------------------------------------------------------------------------
// Le relevé
// ---------------------------------------------------------------------------

static RE_USER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"NewAuditLogEntry::user\s*\(").unwrap());
static RE_UTILISATEUR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Acteur::utilisateur\s*\(").unwrap());
static RE_API_KEY_NONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"api_key_id:\s*None\b").unwrap());
static RE_FOR_ACTOR_NONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"for_actor\s*\(\s*[^,()]+,\s*None\b").unwrap());
static RE_DELETE_IN_TX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"delete_in_tx\s*\(").unwrap());
static RE_FN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)").unwrap());

/// Hors de toute fonction (constante, statique, `impl` sans méthode…).
const HORS_FONCTION: &str = "<hors fonction>";

/// La fonction englobante de chaque ligne d'une source assainie : le dernier
/// `fn <nom>` dont le corps est ouvert à cette ligne.
///
/// Une signature peut courir sur plusieurs lignes : le nom attend la première
/// accolade ouvrante qui suit ; une déclaration sans corps (`fn f(&self);`, dans
/// un trait) l'abandonne à son `;`.
fn fonctions_par_ligne(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut pile: Vec<(String, i32)> = Vec::new();
    let mut en_attente: Option<String> = None;
    let mut profondeur = 0i32;
    for ligne in source.lines() {
        if let Some(c) = RE_FN.captures_iter(ligne).last() {
            en_attente = Some(c[1].to_string());
        }
        let (o, f) = accolades_hors_chaines(ligne);
        if o > 0
            && let Some(nom) = en_attente.take()
        {
            pile.push((nom, profondeur + 1));
        }
        out.push(
            pile.last()
                .map_or(HORS_FONCTION.to_string(), |(n, _)| n.clone()),
        );
        profondeur += o - f;
        while pile.last().is_some_and(|(_, p)| profondeur < *p) {
            pile.pop();
        }
        if en_attente.is_some() && o == 0 && ligne.trim_end().ends_with(';') {
            en_attente = None;
        }
    }
    out
}

/// Les sites d'une source **brute** : `(fonction englobante, motif)`, un par
/// occurrence. La source passe par `source_assainie` (commentaires retirés,
/// items `#[cfg(test)]` masqués).
fn sites_de(brut: &str) -> Vec<(String, Motif)> {
    let source = source_assainie(brut);
    let fonctions = fonctions_par_ligne(&source);
    let ligne_de = |pos: usize| source[..pos].matches('\n').count();
    let mut out = Vec::new();
    let mut noter = |pos: usize, motif: Motif| {
        let f = fonctions
            .get(ligne_de(pos))
            .cloned()
            .unwrap_or_else(|| HORS_FONCTION.to_string());
        out.push((f, motif));
    };
    for (re, motif) in [
        (&*RE_USER, Motif::User),
        (&*RE_UTILISATEUR, Motif::Utilisateur),
        (&*RE_API_KEY_NONE, Motif::ApiKeyNone),
        (&*RE_FOR_ACTOR_NONE, Motif::ForActorNone),
    ] {
        for m in re.find_iter(&source) {
            noter(m.start(), motif);
        }
    }
    for m in RE_DELETE_IN_TX.find_iter(&source) {
        // La définition porte le même nom : `fn delete_in_tx(`.
        if source[..m.start()].trim_end().ends_with("fn") {
            continue;
        }
        let Some(args) = args_de(&source[m.end()..]) else {
            continue;
        };
        if args.iter().any(|a| a.trim() == "None") {
            noter(m.start(), Motif::DeleteInTxNone);
        }
    }
    out
}

/// Le relevé d'un ensemble de sources : `(fichier, fonction, motif) → nombre`.
type Releve = BTreeMap<(String, String, Motif), usize>;

fn relever<'a>(sources: impl IntoIterator<Item = (String, &'a str)>) -> Releve {
    let mut r = Releve::new();
    for (fichier, brut) in sources {
        for (fonction, motif) in sites_de(brut) {
            *r.entry((fichier.clone(), fonction, motif)).or_default() += 1;
        }
    }
    r
}

/// Les sources de production du dépôt : `(chemin relatif, texte brut)` de tout
/// `crates/*/src/**/*.rs`.
fn sources_du_depot() -> Vec<(String, String)> {
    let racine = racine_crates();
    fichiers_de_production()
        .into_iter()
        .map(|chemin| {
            let relatif = format!(
                "crates/{}",
                chemin
                    .strip_prefix(&racine)
                    .expect("sous crates/")
                    .to_string_lossy()
            );
            let brut = std::fs::read_to_string(&chemin).expect("lire un fichier source");
            (relatif, brut)
        })
        .collect()
}

/// Le relevé du dépôt : tout `crates/*/src/**/*.rs`.
fn releve_du_depot() -> Releve {
    let fichiers = sources_du_depot();
    relever(fichiers.iter().map(|(f, b)| (f.clone(), b.as_str())))
}

// ---------------------------------------------------------------------------
// Les références d'une fonction de raison finale (revue P1, B1 = E1 ; C-e358a1-3)
// ---------------------------------------------------------------------------

/// Les références d'une fonction, par `(fichier, fonction englobante)`.
type References = BTreeMap<(String, String), usize>;

/// Une source de production lue **une fois** : le texte brut assaini
/// ([`source_assainie`]) et la fonction englobante de chaque ligne
/// ([`fonctions_par_ligne`]). [`references_de`] la relit pour chaque entrée de
/// [`REFERENCES`] : l'assainir à chaque fois coûtait 57 passes sur les 188 fichiers (#1136).
struct SourceLue {
    fichier: String,
    assainie: String,
    fonctions: Vec<String>,
}

impl SourceLue {
    fn lire(fichier: &str, brut: &str) -> Self {
        let assainie = source_assainie(brut);
        let fonctions = fonctions_par_ligne(&assainie);
        Self {
            fichier: fichier.to_string(),
            assainie,
            fonctions,
        }
    }
}

/// Les références de la fonction `qualifie` (chemin qualifié, `module::nom` au
/// moins) définie dans `fichier_def`, sur des sources **brutes** assainies :
///
/// - toute occurrence du chemin qualifié (`\b<qualifie>\b`) — appel, pointeur de
///   fonction (`post(routes::x::f)`), import ;
/// - tout appel **nu** `<nom>(` (ni `::`, ni `.`, ni `fn` devant) dans le fichier
///   de définition et dans les fichiers dont une instruction `use` nomme le
///   module de la fonction puis `<nom>` (`use …::module::{…, nom, …};`).
///
/// La définition (`fn <nom>`) n'est pas une référence.
fn references_de(qualifie: &str, fichier_def: &str, sources: &[SourceLue]) -> References {
    let mut segments = qualifie.rsplit("::");
    let nom = segments.next().expect("un chemin a un dernier segment");
    let module = segments.next().expect("un chemin qualifié a un module");
    let re_qualifie = Regex::new(&format!(r"\b{}\b", regex::escape(qualifie))).unwrap();
    let re_nu = Regex::new(&format!(r"\b{}\s*\(", regex::escape(nom))).unwrap();
    let re_use = Regex::new(&format!(
        r"\buse\b[^;]*\b{}\b[^;]*\b{}\b[^;]*;",
        regex::escape(module),
        regex::escape(nom)
    ))
    .unwrap();
    let mut r = References::new();
    for lue in sources {
        let fichier = &lue.fichier;
        let source = &lue.assainie;
        let fonctions = &lue.fonctions;
        let mut noter = |pos: usize| {
            let ligne = source[..pos].matches('\n').count();
            let f = fonctions
                .get(ligne)
                .cloned()
                .unwrap_or_else(|| HORS_FONCTION.to_string());
            *r.entry((fichier.clone(), f)).or_default() += 1;
        };
        for m in re_qualifie.find_iter(source) {
            noter(m.start());
        }
        if fichier == fichier_def || re_use.is_match(source) {
            for m in re_nu.find_iter(source) {
                let avant = source[..m.start()].trim_end();
                if avant.ends_with(':') || avant.ends_with('.') || avant.ends_with("fn") {
                    continue;
                }
                noter(m.start());
            }
        }
    }
    r
}

/// Les écarts entre les références relevées et la liste déclarée.
fn ecarts_references(qualifie: &str, code: &References, liste: &References) -> Vec<String> {
    let mut out = Vec::new();
    for (cle, n) in code {
        match liste.get(cle) {
            None => out.push(format!(
                "{qualifie} : référence NON DÉCLARÉE dans {} / fn {} × {n}",
                cle.0, cle.1
            )),
            Some(m) if m != n => out.push(format!(
                "{qualifie} : compte faux dans {} / fn {} — code {n}, liste {m}",
                cle.0, cle.1
            )),
            Some(_) => {}
        }
    }
    for (cle, m) in liste {
        if !code.contains_key(cle) {
            out.push(format!(
                "{qualifie} : référence ÉVANOUIE dans {} / fn {} — liste {m}, code 0",
                cle.0, cle.1
            ));
        }
    }
    out
}

/// La table, en relevé.
fn releve_declare(table: &[(&str, &str, Motif, usize, Raison, &str)]) -> Releve {
    let mut r = Releve::new();
    for (fichier, fonction, motif, nombre, _, _) in table {
        let ancien = r.insert(
            ((*fichier).to_string(), (*fonction).to_string(), *motif),
            *nombre,
        );
        assert!(
            ancien.is_none(),
            "⛔ entrée en double dans SITES : {fichier} / {fonction} / {motif:?}"
        );
    }
    r
}

/// Les écarts entre le code et la table, chacun nommant fichier, fonction et
/// motif. Vide si et seulement si la table dit exactement le code.
fn ecarts(code: &Releve, table: &Releve) -> Vec<String> {
    let mut out = Vec::new();
    for (cle, n) in code {
        match table.get(cle) {
            None => out.push(format!(
                "site NON INVENTORIÉ : {} / fn {} / {:?} × {n}",
                cle.0, cle.1, cle.2
            )),
            Some(m) if m != n => out.push(format!(
                "compte faux : {} / fn {} / {:?} — code {n}, table {m}",
                cle.0, cle.1, cle.2
            )),
            Some(_) => {}
        }
    }
    for (cle, m) in table {
        if !code.contains_key(cle) {
            out.push(format!(
                "entrée ÉVANOUIE (site converti ou déplacé) : {} / fn {} / {:?} — table {m}, code 0",
                cle.0, cle.1, cle.2
            ));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// La garde
// ---------------------------------------------------------------------------

#[test]
fn chaque_acteur_sans_cle_de_la_production_est_inventorie_site_par_site() {
    let code = releve_du_depot();
    let table = releve_declare(SITES);
    let e = ecarts(&code, &table);
    assert!(
        e.is_empty(),
        "⛔ La table SITES de `audit_acteur_garde.rs` ne dit plus le code :\n  {}\n\n\
         Un site NEUF : passer l'acteur (`Acteur`, `NewAuditLogEntry::par`, \
         `Acteur::from(&current_user)`) plutôt qu'un `user_id` nu ; à défaut, \
         l'inscrire avec sa raison et l'appelant qui l'établit. Un site CONVERTI : \
         retirer ou décrémenter son entrée. ⚠️ Ne pas élargir une entrée pour \
         faire passer un site d'une autre fonction.",
        e.join("\n  ")
    );
}

/// B1 = E1 de la revue P1 : la raison finale d'un site n'est vraie que si la
/// fonction qui le porte n'est atteinte par aucune route comptable. Chaque
/// fonction de [`REFERENCES`] a sa liste close de références ; un appel ajouté,
/// retiré ou déplacé rougit en le nommant.
#[test]
fn chaque_fonction_de_raison_finale_a_ses_references_closes() {
    let sources: Vec<SourceLue> = sources_du_depot()
        .iter()
        .map(|(f, b)| SourceLue::lire(f, b))
        .collect();
    let mut e = Vec::new();
    for (qualifie, fichier_def, liste) in REFERENCES {
        let code = references_de(qualifie, fichier_def, &sources);
        let declare: References = liste
            .iter()
            .map(|(f, g, n)| (((*f).to_string(), (*g).to_string()), *n))
            .collect();
        e.extend(ecarts_references(qualifie, &code, &declare));
    }
    assert!(
        e.is_empty(),
        "⛔ Les références d'une fonction de raison finale ne sont plus celles de \
         REFERENCES :\n  {}\n\n\
         Une référence NEUVE (une route, un appelant) : vérifier qu'aucune clé \
         `read-write` ne l'atteint — sinon la raison n'est plus finale, le site passe \
         doit recevoir l'acteur ; puis inscrire la référence.",
        e.join("\n  ")
    );
}

/// Chaque site de raison finale (hors `Definition`) a sa fonction dans
/// [`REFERENCES`] : la raison ne se déclare pas sans ses appelants.
#[test]
fn chaque_site_de_raison_finale_a_sa_liste_de_references() {
    let sans = sites_sans_liste(SITES, REFERENCES);
    assert!(sans.is_empty(), "{}", sans.join("\n"));
}

/// Les sites de raison finale (hors `Definition`) dont la fonction n'a aucune entrée de
/// `references` : un écart par site, en clair. Fonction pure, pour que la sonde
/// ([`sonde_p_un_site_de_raison_finale_sans_liste_rougit`]) l'éprouve sur une table fabriquée.
fn sites_sans_liste(
    sites: &[(&str, &str, Motif, usize, Raison, &str)],
    references: &[(&str, &str, &[Reference])],
) -> Vec<String> {
    sites
        .iter()
        .filter(|(_, _, _, _, raison, _)| !matches!(raison, Definition))
        .filter(|(fichier, fonction, ..)| {
            !references
                .iter()
                .any(|(q, f, _)| f == fichier && q.rsplit("::").next() == Some(*fonction))
        })
        .map(|(fichier, fonction, motif, _, raison, _)| {
            format!(
                "⛔ {fichier} / fn {fonction} / {motif:?} ({raison:?}) : aucune entrée de \
                 REFERENCES ne déclare les appelants de cette fonction"
            )
        })
        .collect()
}

#[test]
fn chaque_entree_cite_son_appelant() {
    for (fichier, fonction, motif, nombre, _, appelant) in SITES {
        assert!(
            *nombre > 0,
            "{fichier} / {fonction} / {motif:?} : un nombre nul n'est pas une entrée"
        );
        assert!(
            !appelant.trim().is_empty(),
            "{fichier} / {fonction} / {motif:?} : l'appelant qui établit la raison manque"
        );
    }
}

// ---------------------------------------------------------------------------
// Les sondes (AC5) — chacune un rouge attendu sur une source synthétique
// ---------------------------------------------------------------------------

fn un(fichier: &str, fonction: &str, motif: Motif, n: usize) -> ((String, String, Motif), usize) {
    ((fichier.to_string(), fonction.to_string(), motif), n)
}

/// (a) Un `NewAuditLogEntry::user(` ajouté dans une fonction non listée rougit,
/// en la nommant.
#[test]
fn sonde_a_un_site_neuf_rougit() {
    let table: Releve = [un("x.rs", "connue", Motif::User, 1)].into();
    let code = relever([(
        "x.rs".to_string(),
        "fn connue() { NewAuditLogEntry::user(1, \"a.b\", \"a\", 1, None); }\n\
         fn neuve() {\n    NewAuditLogEntry::user(1, \"a.c\", \"a\", 1, None);\n}\n",
    )]);
    let e = ecarts(&code, &table);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(
        e[0].contains("NON INVENTORIÉ") && e[0].contains("fn neuve"),
        "{e:?}"
    );
}

/// (b) Un site converti sans que la table suive rougit (entrée évanouie).
#[test]
fn sonde_b_un_site_converti_sans_la_table_rougit() {
    let table: Releve = [un("x.rs", "f", Motif::User, 1)].into();
    let code = relever([(
        "x.rs".to_string(),
        "fn f(a: Acteur) {\n    NewAuditLogEntry::par(a, \"a.b\", \"a\", 1, None);\n}\n",
    )]);
    let e = ecarts(&code, &table);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("ÉVANOUIE") && e[0].contains("fn f"), "{e:?}");
}

/// (c) La forme coupée sur deux lignes est comptée.
#[test]
fn sonde_c_la_forme_coupee_est_comptee() {
    let s =
        sites_de("fn f() {\n    NewAuditLogEntry::user\n    (1, \"a.b\", \"a\", 1, None);\n}\n");
    assert_eq!(s, [("f".to_string(), Motif::User)]);
}

/// (d) Un `#[cfg(test)] mod …;` qui précède la production (modèle
/// `auth/bootstrap.rs`) ne cache pas le site qui le suit.
#[test]
fn sonde_d_un_mod_de_test_en_tete_ne_cache_pas_la_production() {
    let s = sites_de(
        "#[cfg(test)]\nmod tests;\n\nfn f() {\n    NewAuditLogEntry::user(1, \"a.b\", \"a\", 1, None);\n}\n\
         #[cfg(test)]\nmod t {\n    fn g() { NewAuditLogEntry::user(1, \"a.b\", \"a\", 1, None); }\n}\n",
    );
    assert_eq!(
        s,
        [("f".to_string(), Motif::User)],
        "le site de test est masqué, celui de f non"
    );
}

/// (e) L'échange — un site ajouté dans `lock_books`, un autre retiré de
/// `unlock_books` — rougit des deux côtés, alors qu'un compte par fichier
/// resterait vert.
#[test]
fn sonde_e_l_echange_entre_deux_fonctions_rougit() {
    let table: Releve = [un("c.rs", "unlock_books", Motif::User, 1)].into();
    let code = relever([(
        "c.rs".to_string(),
        "fn lock_books() {\n    NewAuditLogEntry::user(1, \"a.b\", \"a\", 1, None);\n}\n\
         fn unlock_books(a: Acteur) {\n    NewAuditLogEntry::par(a, \"a.c\", \"a\", 1, None);\n}\n",
    )]);
    let e = ecarts(&code, &table);
    assert_eq!(e.len(), 2, "{e:?}");
    assert!(e.iter().any(|x| x.contains("fn lock_books")), "{e:?}");
    assert!(e.iter().any(|x| x.contains("fn unlock_books")), "{e:?}");
}

/// (f) `for_actor(user_id, None, …)` est compté — la clé jetée par la forme
/// threadée.
#[test]
fn sonde_f_for_actor_sans_cle_est_compte() {
    let s = sites_de(
        "fn f(user_id: i64) {\n    NewAuditLogEntry::for_actor(\n        user_id,\n        None,\n        \"a.b\", \"a\", 1, None);\n}\n\
         fn g(user_id: i64, k: Option<i64>) {\n    NewAuditLogEntry::for_actor(user_id, k, \"a.b\", \"a\", 1, None);\n}\n",
    );
    assert_eq!(s, [("f".to_string(), Motif::ForActorNone)]);
}

/// (g) Un site sous `#[cfg(not(test))]` (modèle `config.rs`) **reste compté** :
/// c'est de la production.
#[test]
fn sonde_g_cfg_not_test_reste_compte() {
    let s = sites_de(
        "#[cfg(not(test))]\nfn f() {\n    NewAuditLogEntry::user(1, \"a.b\", \"a\", 1, None);\n}\n",
    );
    assert_eq!(s, [("f".to_string(), Motif::User)]);
}

/// (h) Un `delete_in_tx(…, None, …)` ajouté dans une fonction non listée est
/// compté ; la clé passée ne l'est pas, ni la définition. `f` garde la forme de
/// l'ancienne signature (celle que le motif 5 guette, morte depuis la 35-8a2) ;
/// `g`, la signature d'aujourd'hui, l'`Acteur` entier.
#[test]
fn sonde_h_delete_in_tx_sans_cle_est_compte() {
    // La définition porte un paramètre écrit `None` (revue P1, E5) : sans le saut
    // de la définition, elle serait comptée.
    let s = sites_de(
        "pub(crate) async fn delete_in_tx(tx: T, None) {}\n\
         fn f(tx: T) {\n    super::journal_entries::delete_in_tx(\n        tx, 1, 2, None, false,\n    )\n    .await;\n}\n\
         fn g(tx: T, acteur: Acteur) {\n    delete_in_tx(tx, 1, acteur, false).await;\n}\n",
    );
    assert_eq!(s, [("f".to_string(), Motif::DeleteInTxNone)]);
}

/// Les motifs 2 et 3 : `Acteur::utilisateur(` et `api_key_id: None`
/// (`actor_api_key_id: None` compris), à leur fonction ; une signature sur
/// plusieurs lignes et une déclaration de trait sans corps ne trompent pas
/// l'attribution.
#[test]
fn sonde_motifs_2_et_3_et_signatures() {
    let s = sites_de(
        "trait T {\n    fn decl(&self);\n}\n\
         pub async fn longue(\n    a: i64,\n) -> Result<(), E> {\n    let x = Acteur::utilisateur(a);\n    let y = Actor {\n        user_id: a,\n        api_key_id: None,\n    };\n}\n\
         fn h() -> E {\n    E { actor_api_key_id: None }\n}\n",
    );
    assert_eq!(
        s,
        [
            ("longue".to_string(), Motif::Utilisateur),
            ("longue".to_string(), Motif::ApiKeyNone),
            ("h".to_string(), Motif::ApiKeyNone),
        ]
    );
}

/// Revue P1, B3 — une fonction imbriquée reçoit son site ; une fermeture laisse
/// le site à la fonction qui l'écrit ; après la fonction imbriquée, la suite
/// revient à la fonction englobante. Le motif 4 tolère un blanc avant la
/// parenthèse (B2, E3).
#[test]
fn sonde_fonction_imbriquee_fermeture_et_motif_4_espace() {
    let s = sites_de(
        "fn externe() {\n    fn interne() {\n        NewAuditLogEntry::user(1, \"a.b\", \"a\", 1, None);\n    }\n\
         \x20   let c = || {\n        NewAuditLogEntry::user(1, \"a.b\", \"a\", 1, None);\n    };\n\
         \x20   NewAuditLogEntry::for_actor (u, None, \"a.b\", \"a\", 1, None);\n}\n",
    );
    assert_eq!(
        s,
        [
            ("interne".to_string(), Motif::User),
            ("externe".to_string(), Motif::User),
            ("externe".to_string(), Motif::ForActorNone),
        ]
    );
}

/// Les sources fabriquées d'une sonde, passées par le même constructeur que celles du dépôt.
fn lues(sources: &[(&String, &str)]) -> Vec<SourceLue> {
    sources.iter().map(|(f, b)| SourceLue::lire(f, b)).collect()
}

/// Revue P1, B1 = E1 — **sonde positive du contrôle des références** : la liste
/// d'une fonction de raison finale rougit dès qu'un appel, un pointeur de
/// fonction (une route de plus) ou un appel nu par import s'ajoute, en nommant
/// fichier et fonction ; la définition et les homonymes d'un autre module ne
/// comptent pas.
#[test]
fn sonde_i_une_reference_ajoutee_a_une_fonction_de_raison_finale_rougit() {
    let def = (
        "crates/kesh-db/src/repositories/cibles.rs".to_string(),
        "pub async fn verrou(x: i64) {}\nfn interne() { verrou(1); autre::verrou(2); x.verrou(3); }\n",
    );
    let liste: References = [
        (
            (
                "crates/kesh-db/src/repositories/cibles.rs".to_string(),
                "interne".to_string(),
            ),
            1,
        ),
        (("lib.rs".to_string(), "routeur".to_string()), 1),
    ]
    .into();
    let routeur_admin = (
        "lib.rs".to_string(),
        "fn routeur() {\n    r.route(\"/a\", post(routes::cibles::verrou));\n}\n",
    );
    let code = references_de(
        "cibles::verrou",
        &def.0,
        &lues(&[(&def.0, def.1), (&routeur_admin.0, routeur_admin.1)]),
    );
    assert!(
        ecarts_references("cibles::verrou", &code, &liste).is_empty(),
        "{code:?}"
    );

    // Une route comptable de plus vers la même fonction.
    let routeur_double = (
        "lib.rs".to_string(),
        "fn routeur() {\n    r.route(\"/a\", post(routes::cibles::verrou));\n    c.route(\"/b\", post(routes::cibles::verrou));\n}\n",
    );
    let code = references_de(
        "cibles::verrou",
        &def.0,
        &lues(&[(&def.0, def.1), (&routeur_double.0, routeur_double.1)]),
    );
    let e = ecarts_references("cibles::verrou", &code, &liste);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(
        e[0].contains("compte faux") && e[0].contains("fn routeur"),
        "{e:?}"
    );

    // Un appel nu, dans un fichier qui importe la fonction.
    let importe = (
        "crates/kesh-api/src/routes/autre.rs".to_string(),
        "use kesh_db::repositories::cibles::{self, verrou};\nfn handler() {\n    verrou(4);\n}\n",
    );
    let code = references_de(
        "cibles::verrou",
        &def.0,
        &lues(&[
            (&def.0, def.1),
            (&routeur_admin.0, routeur_admin.1),
            (&importe.0, importe.1),
        ]),
    );
    let e = ecarts_references("cibles::verrou", &code, &liste);
    assert!(
        e.iter()
            .any(|x| x.contains("NON DÉCLARÉE") && x.contains("fn handler")),
        "{e:?}"
    );
}

/// #1134 (b) — une référence **évanouie** (déclarée, que le code ne relève plus) rougit en la
/// nommant : sans cette branche de [`ecarts_references`], une route retirée resterait déclarée.
#[test]
fn sonde_q_une_reference_evanouie_rougit() {
    let liste: References = [(("autre.rs".to_string(), "f".to_string()), 1)].into();
    let code = References::new();
    let e = ecarts_references("cibles::verrou", &code, &liste);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(
        e[0].contains("référence ÉVANOUIE")
            && e[0].contains("autre.rs / fn f")
            && e[0].contains("liste 1, code 0"),
        "{e:?}"
    );
}

/// #1134 (a) — un site de raison finale (`Systeme`) sans entrée de `REFERENCES` rougit ; un site
/// `Definition` sans entrée, non (la définition n'a pas d'appelants à lister).
#[test]
fn sonde_p_un_site_de_raison_finale_sans_liste_rougit() {
    let sites: &[(&str, &str, Motif, usize, Raison, &str)] = &[
        ("x.rs", "orpheline", Motif::User, 1, Systeme, "main"),
        ("x.rs", "definie", Motif::User, 1, Definition, "main"),
        ("x.rs", "listee", Motif::User, 1, Systeme, "main"),
    ];
    let references: &[(&str, &str, &[Reference])] =
        &[("x::listee", "x.rs", &[("lib.rs", "routeur", 1)])];
    let e = sites_sans_liste(sites, references);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("fn orpheline"), "{e:?}");
}

// ---------------------------------------------------------------------------
// Motif 6 — par signature (Story 110-2, #431)
// ---------------------------------------------------------------------------

/// Un paramètre `i64` qui nomme un utilisateur : `*user_id`, `uid`, `*_uid`,
/// `actor_id`, `*_actor_id`, `actor_*_id`, `acting_user`, `*_by`.
static RE_ID_UTILISATEUR_NU: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(\w*user_id|(?:\w+_)?uid|(?:\w+_)?actor(?:_\w+)?_id|acting_user|\w+_by)\s*:\s*i64",
    )
    .unwrap()
});
/// Ce qui dit qu'une fonction reçoit déjà une clé ou un acteur.
static RE_PARAMETRE_ACTEUR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(Acteur|Actor|CurrentUser)\b|\w*api_key_id").unwrap());
/// Ce que le corps fait quand il écrit une trace ou construit un acteur.
static RE_CORPS_ECRIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"NewAuditLogEntry::|audit_log::insert|build_audit_entry\s*\(|Acteur::utilisateur\s*\(|\bActeur\s*\{|\bActor\s*\{",
    )
    .unwrap()
});

/// `(nom, paramètres, corps)` de chaque `fn` à corps d'une source assainie.
/// Les génériques (`<…>`) sont sautés ; une déclaration sans corps (`;`) est
/// ignorée. Une fonction imbriquée figure à part, et son texte reste dans le
/// corps de l'englobante (angle mort écrit à l'en-tête).
fn fonctions_avec_corps(source: &str) -> Vec<(String, String, String)> {
    let octets = source.as_bytes();
    let mut out = Vec::new();
    for c in RE_FN.captures_iter(source) {
        let nom = c[1].to_string();
        let mut i = c.get(0).unwrap().end();
        let saute_blancs = |mut i: usize| {
            while i < octets.len() && octets[i].is_ascii_whitespace() {
                i += 1;
            }
            i
        };
        i = saute_blancs(i);
        if octets.get(i) == Some(&b'<') {
            let mut profondeur = 0i32;
            while i < octets.len() {
                match octets[i] {
                    b'<' => profondeur += 1,
                    b'>' if i == 0 || octets[i - 1] != b'-' => {
                        profondeur -= 1;
                        if profondeur == 0 {
                            i += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            i = saute_blancs(i);
        }
        if octets.get(i) != Some(&b'(') {
            continue;
        }
        let debut_params = i + 1;
        let mut profondeur = 0i32;
        while i < octets.len() {
            match octets[i] {
                b'(' => profondeur += 1,
                b')' => {
                    profondeur -= 1;
                    if profondeur == 0 {
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        let params = source[debut_params..i.min(source.len())].to_string();
        // Jusqu'au `{` du corps, ou au `;` d'une déclaration sans corps.
        let mut j = i;
        while j < octets.len() && octets[j] != b'{' && octets[j] != b';' {
            j += 1;
        }
        if octets.get(j) != Some(&b'{') {
            continue;
        }
        let mut profondeur = 0i32;
        let mut fin = source.len();
        let mut debut_ligne = j;
        'lignes: for ligne in source[j..].split_inclusive('\n') {
            let (o, f) = accolades_hors_chaines(ligne);
            profondeur += o - f;
            debut_ligne += ligne.len();
            if profondeur <= 0 {
                fin = debut_ligne;
                break 'lignes;
            }
        }
        out.push((nom, params, source[j..fin].to_string()));
    }
    out
}

/// Les fonctions de production d'une source **brute** qui prennent l'identifiant
/// d'un utilisateur nu (sans acteur, sans clé) et écrivent une trace ou
/// construisent un acteur.
fn ecrivains_a_identifiant_nu(brut: &str) -> Vec<String> {
    let source = source_assainie(brut);
    fonctions_avec_corps(&source)
        .into_iter()
        .filter(|(_, params, corps)| {
            RE_ID_UTILISATEUR_NU.is_match(params)
                && !RE_PARAMETRE_ACTEUR.is_match(params)
                && RE_CORPS_ECRIT.is_match(corps)
        })
        .map(|(nom, _, _)| nom)
        .collect()
}

/// Les écrivains à identifiant nu **non admis** : ni une entrée de `table`
/// (toutes de raison finale depuis la suppression d'`AConvertir`), ni la table
/// complémentaire `complement`.
fn ecrivains_nus_non_admis(
    sources: &[(String, String)],
    table: &[(&str, &str, Motif, usize, Raison, &str)],
    complement: &[(&str, &str, Raison, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    for (fichier, brut) in sources {
        for nom in ecrivains_a_identifiant_nu(brut) {
            let admis = table.iter().any(|(f, g, ..)| f == fichier && *g == nom)
                || complement
                    .iter()
                    .any(|(f, g, ..)| f == fichier && *g == nom);
            if !admis {
                out.push(format!("{fichier} / fn {nom}"));
            }
        }
    }
    out
}

/// **Les écrivains à identifiant nu sans entrée de `SITES`** — ceux que les cinq
/// motifs ne voient pas (variable `None`, import renommé). Vide à la Story
/// 110-2 : les onze fonctions qui restent sans clé ont déjà leur entrée de
/// raison finale dans [`SITES`].
#[rustfmt::skip]
const ECRIVAINS_NUS_COMPLEMENT: &[(&str, &str, Raison, &str)] = &[];

#[test]
fn aucun_ecrivain_a_identifiant_nu_hors_des_raisons_finales() {
    let e = ecrivains_nus_non_admis(&sources_du_depot(), SITES, ECRIVAINS_NUS_COMPLEMENT);
    assert!(
        e.is_empty(),
        "⛔ Un écrivain de production ne prend qu'un identifiant d'utilisateur \
         (`user_id: i64`) :\n  {}\n\n\
         Une clé d'API qui l'atteint serait journalisée comme une personne (#431). \
         Lui passer l'acteur (`acteur: Acteur`, `NewAuditLogEntry::par`, \
         `current_user.acteur()` à la route) ; si aucune clé ne peut l'atteindre \
         (route sous `require_not_pat`, pré-authentification, démarrage), \
         l'inscrire dans `SITES` avec sa raison finale et ses références.",
        e.join("\n  ")
    );
}

/// (j) Un écrivain neuf à `user_id: i64` seul rougit, en nommant fichier et fonction.
#[test]
fn sonde_j_un_ecrivain_a_user_id_seul_rougit() {
    let sources = [(
        "crates/x/src/neuf.rs".to_string(),
        "pub async fn ecrit(tx: &mut Tx, user_id: i64) {\n    NewAuditLogEntry::for_actor(user_id, cle_locale, \"a.b\", \"a\", 1, None);\n}\n"
            .to_string(),
    )];
    let e = ecrivains_nus_non_admis(&sources, &[], &[]);
    assert_eq!(e, ["crates/x/src/neuf.rs / fn ecrit"], "{e:?}");
}

/// (k) Le même écrivain, avec un paramètre `api_key_id: Option<i64>` (ou un
/// `Acteur`, ou un `CurrentUser`), ne rougit pas.
#[test]
fn sonde_k_un_ecrivain_qui_recoit_la_cle_ne_rougit_pas() {
    for params in [
        "tx: &mut Tx, user_id: i64, api_key_id: Option<i64>",
        "tx: &mut Tx, user_id: i64, actor_api_key_id: Option<i64>",
        "tx: &mut Tx, acteur: Acteur, user_id: i64",
        "tx: &mut Tx, u: &CurrentUser, user_id: i64",
    ] {
        let brut = format!(
            "pub async fn ecrit({params}) {{\n    NewAuditLogEntry::for_actor(user_id, None, \"a.b\", \"a\", 1, None);\n}}\n"
        );
        assert!(ecrivains_a_identifiant_nu(&brut).is_empty(), "{params}");
    }
}

/// (l) Un écrivain dans un `mod tests` ne compte pas.
#[test]
fn sonde_l_un_ecrivain_de_test_ne_compte_pas() {
    let brut = "#[cfg(test)]\nmod tests {\n    fn ecrit(user_id: i64) {\n        NewAuditLogEntry::user(user_id, \"a.b\", \"a\", 1, None);\n    }\n}\n";
    assert!(ecrivains_a_identifiant_nu(brut).is_empty());
}

/// (m) Le même écrivain à `uid: i64` (et les autres noms de la Décision 6)
/// rougit ; `company_id`, `invoice_id`, `contractor_id` et `guid` ne comptent pas.
#[test]
fn sonde_m_les_noms_d_utilisateur_de_la_decision_6() {
    for nom in [
        "user_id",
        "uid",
        "audit_uid",
        "actor_id",
        "actor_user_id",
        "acting_user",
        "created_by",
        "cancelled_by",
    ] {
        let brut = format!(
            "fn ecrit(tx: &mut Tx, {nom}: i64) {{\n    NewAuditLogEntry::user({nom}, \"a.b\", \"a\", 1, None);\n}}\n"
        );
        assert_eq!(ecrivains_a_identifiant_nu(&brut), ["ecrit"], "{nom}");
    }
    for nom in [
        "company_id",
        "invoice_id",
        "contractor_id",
        "factor_id",
        "guid",
    ] {
        let brut = format!(
            "fn ecrit(tx: &mut Tx, {nom}: i64) {{\n    NewAuditLogEntry::user(1, \"a.b\", \"a\", 1, None);\n}}\n"
        );
        assert!(ecrivains_a_identifiant_nu(&brut).is_empty(), "{nom}");
    }
}

/// (n) Un écrivain dont `SITES` porte déjà une entrée de raison finale ne rougit
/// pas ; un homonyme d'un autre fichier, si.
#[test]
fn sonde_n_un_ecrivain_deja_inscrit_ne_rougit_pas() {
    let brut = "fn ecrit(user_id: i64) {\n    NewAuditLogEntry::user(user_id, \"a.b\", \"a\", 1, None);\n}\n"
        .to_string();
    let sources = [
        ("crates/x/src/connu.rs".to_string(), brut.clone()),
        ("crates/x/src/autre.rs".to_string(), brut),
    ];
    let table = [(
        "crates/x/src/connu.rs",
        "ecrit",
        Motif::User,
        1,
        AdminSansCle,
        "route sous `require_not_pat`",
    )];
    let e = ecrivains_nus_non_admis(&sources, &table, &[]);
    assert_eq!(e, ["crates/x/src/autre.rs / fn ecrit"], "{e:?}");
}

/// Une fonction qui écrit sans clé mais par une forme que les cinq motifs ne
/// voient pas (variable `None`) est attrapée par la signature seule.
#[test]
fn sonde_o_la_forme_invisible_aux_cinq_motifs_est_vue_par_la_signature() {
    let brut = "fn ecrit(tx: &mut Tx, user_id: i64) {\n    let cle = None;\n    NewAuditLogEntry::for_actor(user_id, cle, \"a.b\", \"a\", 1, None);\n}\n";
    assert!(
        sites_de(brut).is_empty(),
        "les cinq motifs ne voient pas cette forme"
    );
    assert_eq!(ecrivains_a_identifiant_nu(brut), ["ecrit"]);
}
