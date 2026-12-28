# Epic 113 — Sécurité

*Kickoff du 2026-12-21 (Opus 5.5), planification seulement : ni fiche, ni code.* Branche : `epic/113-securite`, partie de `origin/main` à `c9a3706ab` (la 0.28.0 est dans `main`). L'epic n'entre dans `main` que terminé. Ni CHANGELOG ni PDF dans les stories.

**Origine** : décision de Guy du 2026-12-21. Cinq issues passées en P1 ce matin forment un epic à elles seules : #2072, #2070, #958, #790, #1383.

**Release visée : v0.29.0** (numéro provisoire jusqu'au tag), coupure le **mercredi 2026-12-23 à midi**, tag le 2026-12-24. **Ce qui n'est pas prêt à la coupure part par une release dédiée juste après** (règle « un P1 n'attend jamais la fin d'un epic ») : l'epic se réduit à la coupure, les stories closes partent en v0.29.0, les autres gardent leur clé et leurs issues passent au milestone de la release dédiée. Une story n'entre dans `main` que terminée.

**Sans migration.** Aucune n'est attendue : les cinq issues touchent des gardes de routes, la forme d'une réponse, des chemins d'erreur, des tests et deux dépendances. Si une fiche en découvrait une, elle s'arrête et le dit au Project Lead avant tout développement.

**Contrat de l'API** : la 113-2 (#2070) **retire un champ** des réponses de `login`, `refresh` et de l'assistant `setup` : rupture, annoncée ⚠️ en tête des notes de version, `b` (CLAUDE.md § *Versions de l'API*) ; la v0.29.0 est déjà une release `b`, aucun numéro ne change. La 113-1 (#2072) refuse désormais en 403 des gestes qu'un rôle non administrateur pouvait faire : à lire à la fiche si le guide de l'API (`docs/api-external.md`) promet ces étapes à tout rôle — dans ce cas ⚠️ aussi, sans autre conséquence. Les 113-3, 113-4 et 113-5 ne changent pas le contrat ; la 113-5 vérifie qu'un jeton émis avant la mise à jour reste lu, ou que la reconnexion qu'elle impose s'écrit aux notes de version.

**Confidentialité** : les failles ne se publient qu'une fois corrigées et le NAS à jour. Les cinq issues sont publiques ; ce fichier et les fiches n'en disent **pas plus** que leurs issues : ni scénario, ni preuve de concept, ni détail d'exploitation, ni dans les commits, ni dans les PR, ni dans les notes de version avant la mise à jour du NAS.

## Décompte au kickoff

2026-12-21, `gh issue list` (commandes du CLAUDE.md) : **857** issues ouvertes, dont **290** bugs (`bug` ou `known-failure`). P1 ouverts portant l'étiquette : **quatre** (#2072, #2070, #958, #790) ; **#1383 porte encore l'étiquette P2** (voir Q1).

**Objectif** : cinq issues fermées, dont **trois bugs** (#2072, #958, #790 portent `bug` ; #2070 porte `technical-debt`, #1383 `enhancement`). Un objectif, non une barrière.

## Stories

Une issue par story (défauts de comportement ; les deux mises à jour de dépendances, une story chacune).

| Story | Issue | Priorité | Modules (production) | Objet |
|---|---|---|---|---|
| **113-1-assistant-garde-administrateur** | #2072 | P1 | `kesh-api` (`src/lib.rs` : routes `/api/v1/onboarding/*` du groupe « tout rôle », l. 1709-1750, à ranger sous la garde de `/onboarding/reset`, l. 634 ; `routes/onboarding.rs`) ; test par route, garde `tests/audit_route_registry.rs` ; manuel d'administration `securite.tex` (tableau des droits) ; frontend de l'assistant seulement si un rôle non administrateur y arrive (règle « un rôle ne voit pas ce qu'il ne peut faire ») | Réserver les étapes de l'assistant à l'Administrateur. L'issue nomme neuf étapes ; le code monte aussi `/onboarding/finalize` (l. 1749) et `/onboarding/state` (lecture, l. 1709) : la fiche tranche leur sort, preuve au code. |
| **113-2-jeton-renouvellement-cookie-seul** | #2070 | P1 | `kesh-api` (`routes/auth.rs` : `LoginResponse`, `RefreshResponse`, l. 219 et 472 ; `routes/setup.rs`, l. 299-300) ; frontend (`features/setup/setup.api.ts:14`, type seul ; `app/stores/auth.svelte.ts` et tests) ; `docs/api-external.md` (§ de la session, l. 2920) ; manuel `securite.tex` si la règle s'y lit | Retirer le jeton de renouvellement du corps des réponses (cookie seul). Avant de retirer : vérifier les clients hors navigateur, comme l'issue le demande (serveur MCP : clés `kesh_mcp_`, sans session ; `scripts/` : aucune lecture du champ relevée, `grep` du 2026-12-21 ; guide de l'API). Les corps de **requête** (`LogoutRequest`, `RefreshRequest`, `refresh_token` facultatif) sont hors de l'issue : la fiche dit s'ils restent. ⚠️ et `b`. |
| **113-3-mot-de-passe-et-vol-de-jeton** | #958 | P1 | `kesh-api` (`routes/auth.rs` : `change_password`, l. 765-785, et l'entrée « vol de jeton » ; `services/acces.rs:108`, `ContexteAcces::mcp` ; `auth/api_key.rs` pour les clés sur `PUT /auth/password`) ; `kesh-db` (`repositories/refresh_tokens`, si la révocation et l'entrée passent dans une même transaction) ; `audit_labels.rs` si le libellé change ; manuel `securite.tex` | L'issue est une liste de cinq angles. **La story commence par un relevé au code** : chaque angle est encore vrai, déjà couvert ou à traiter, ligne citée. Elle **peut se scinder** à la fiche : par exemple 113-3a (les deux chemins d'erreur : 500 après un changement réussi, entrée perdue) et 113-3b (tests des clés révoquées, échues et `kesh_mcp_` ; typage des trois `i64` de `ContexteAcces::mcp`). Le libellé « vol de jeton » est une décision du Project Lead (Q2). Gate complet en cours de boucle si un dépôt `kesh-db` change. |
| **113-4-zip-version-9** | #790 | P1 | `kesh-api` (`Cargo.toml:69`, `zip = "2"` ; `admin_backup/export.rs`, `admin_backup/import.rs`, `zip_read.rs` — lu aussi par `routes/wise_imports.rs` —, `auto_backup.rs`, `pre_upgrade_backup/`, `exports/global.rs`) ; tests qui lisent ou écrivent une archive (`admin_backup_e2e`, `admin_full_import_e2e`, `admin_full_export_e2e`, `admin_auto_backup_e2e`, `exports_global_e2e`, `wise_import_e2e`, `payment_batches_telechargement_e2e`, `vat_return_documents_e2e`, `supplier_invoice_draft_e2e`) ; `Cargo.lock` ; `deny.toml` si une exception y figure | Passer `zip` à ≥ 9 et adapter l'export et l'import de sauvegarde, l'export global et la lecture des relevés Wise. **Touche les sauvegardes** : une sauvegarde produite avant la mise à jour doit toujours s'importer — aller-retour d'un `.keshbackup` au format 2 et import d'une archive écrite par la 0.28.0 (`scripts/recette-montee.sh` ou fixture), comme l'issue le demande ; un défaut de sauvegarde est un P1. `cargo audit` ne signale plus `zip`. |
| **113-5-jsonwebtoken-version-12** | #1383 | P1 (étiquette P2, voir Q1) | `kesh-api` (`Cargo.toml:47`, `jsonwebtoken = "9"` ; `auth/jwt.rs`) ; environ quatre-vingts binaires de test qui fabriquent leurs jetons avec la bibliothèque (`grep -rln jsonwebtoken crates/kesh-api/tests`) ; `Cargo.lock` ; `deny.toml` si besoin | Passer de 9 à 12, avec les tests d'authentification et de JWT. Les changements de l'API de la bibliothèque entre 9 et 12 se lisent à la fiche, dans la source et le journal de la dépendance, sans être supposés. Gate complet ; E2E complet (l'issue le demande si l'authentification est touchée). **Close le 2026-12-22** : jsonwebtoken 12 (`rust_crypto`), 71 binaires de test (82 sites, étape mécanique), story unique par dérogation à la règle de splitting ; l'Epic 111 ajoute un 83e site, à reprendre à l'intégration (décompte de la fiche). |

**Cinq stories** (six ou sept si la 113-3 se scinde). **Décision de Guy du 2026-12-22** : la 113-3 part dans la **v0.29.1** (devenue la v0.30.0 le 2026-12-27), avec une 113-6 qui la suit ; les autres stories visent la v0.29.0. **Pas de story de solde** proposée (voir Q3).

## Ordre recommandé

1. **113-1** dès le kickoff : la plus simple et la plus sûre (une garde de rôle sur un groupe de routes, motif connu de #1712 et de `/onboarding/reset`), sans fichier commun avec les autres stories hormis `securite.tex`.
2. **113-4** en parallèle : seul module touché, l'archive ; aucune ligne commune avec le fil de l'authentification. Le plus de risque sur les données : elle part tôt pour laisser le temps de la recette de l'aller-retour.
3. **Fil de l'authentification, dans cet ordre** (tous dans `routes/auth.rs` ou à côté, pour ne pas résoudre deux fois) : **113-2** (court, rupture du contrat décidée par l'issue), puis **113-5** (dépendance ; `auth/jwt.rs` et les tests), puis **113-3** (relevé dès le kickoff, en lecture seule ; corrections après la 113-2).
4. **Si la coupure du 2026-12-23 ne tient pas**, partent en v0.29.0 les stories closes ; les autres partent par la release dédiée qui suit, dans l'ordre ci-dessus. Les plus exposées à ce report : la 113-3 (périmètre à établir) et la 113-5 (largeur des tests).

## Fichiers et modules touchés

- **Backend** (`kesh-api` pour toutes ; `kesh-db` seulement si la 113-3 l'exige) : `src/lib.rs` (113-1) ; `routes/onboarding.rs` (113-1) ; `routes/auth.rs` (113-2, 113-3) ; `routes/setup.rs` (113-2) ; `services/acces.rs`, `auth/api_key.rs`, `audit_labels.rs` (113-3) ; `auth/jwt.rs` (113-5) ; `admin_backup/`, `zip_read.rs`, `routes/wise_imports.rs` (lecture seule de `zip_read`), `auto_backup.rs`, `pre_upgrade_backup/`, `exports/global.rs` (113-4) ; `Cargo.toml` de `kesh-api` et `Cargo.lock` (113-4, 113-5).
- **Gardes et tests** : `tests/audit_route_registry.rs`, `tests/onboarding_*_e2e.rs` (113-1) ; `tests/auth_e2e.rs`, `tests/remember_device_e2e.rs` (113-2, 113-3) ; tests d'archive (113-4) ; tests qui fabriquent des jetons (113-5).
- **Frontend** : `features/setup/setup.api.ts`, `app/stores/auth.svelte.ts` et leurs tests (113-2) ; écrans de l'assistant si la 113-1 les touche.
- **Documentation** : `docs/api-external.md` (113-2 ; 113-1 si le guide promet l'assistant à tout rôle) ; manuel d'administration `docs/manual/fr/chapitres/administration/securite.tex` (113-1 tableau des droits, 113-2, 113-3) ; notes de version (⚠️ de la 113-2). PDF régénérés à la release seulement.
- **Ni catalogue i18n ni migration attendus.**

## Dépendances et recoupements

- **Dépend de** : rien (la 0.28.0 est dans `main`). **Bloque** : rien.
- **Epic 111** (`origin/epic/111-corrections-bugs`, release suivante, en cours) :
  - `crates/kesh-api/src/lib.rs` — 111-4 et 111-5 (gardes de rôle de l'accueil et de l'import bancaire, lectures citées à leurs fiches) ↔ 113-1 : même fichier, zones distinctes (groupes de routes différents) ; le second arrivé résout ;
  - `routes/auth.rs` — la 111-3 (enquête « pool timed out ») cite `forgot_password` (`tokio::spawn`, l. 1200) parmi ses hypothèses ↔ 113-2, 113-3 : si la 111-3 corrige à cet endroit, ordre à convenir ;
  - `docs/api-external.md` — 111-1, 111-8, 111-9 ↔ 113-2 ;
  - `tests/audit_route_registry.rs`, `tests/audit_acteur_garde.rs` — 111-2 ↔ 113-1 (et 113-3 si une écriture au journal change) ;
  - `Cargo.lock` — 111-3 le lit seulement ; régénéré après fusion de toute façon ;
  - `docs/manual/.../sauvegarde-et-restauration.tex` (111-6) et `features/admin-backup/` : même domaine que la 113-4, fichiers distincts (la 113-4 ne change pas l'écran).
- **Epic 112** (`origin/epic/112-nettoyage`, release suivante, en cours) :
  - `securite.tex` — 112-1 lui pose une étiquette `\label{sec:securite}` ↔ 113-1, 113-2, 113-3 : conflit de texte trivial, garder les deux ;
  - `docs/api-external.md` — 112-1, 112-2 ↔ 113-2 ;
  - `tests/audit_acteur_garde.rs` — 112-2 (#1134 à #1137) ↔ 113-3 si l'entrée « vol de jeton » change d'écrivain ;
  - `tests/admin_auto_backup_e2e.rs` — 112-3 y ajoute un test ↔ 113-4 (adaptation de l'API de `zip` dans les tests) ;
  - 112-4 (specs E2E) : aucun fichier commun relevé.
- **Ordre d'intégration** : si l'Epic 113 part seul en v0.29.0 avant les Epics 111 et 112, ceux-ci reprennent `main` et résolvent ; s'ils partent ensemble, la branche de release résout une fois.
- **Contributeur (Epic 85, factures fournisseurs, et Epics 86-87)** : aucune story de l'Epic 113 ne touche les factures fournisseurs (`supplier_invoices`) ; le seul test du domaine nommé, `supplier_invoice_draft_e2e`, lit une archive et ne change qu'à l'API de `zip` (113-4). Recoupements indirects, d'après sa réponse du 2026-12-19 au kickoff de l'Epic 110 : ses Epics 85 à 87 ajoutent des tables à `backup.rs` et à `exports/global.rs` (zone de la liste des tables, distincte de la couche d'archive que change la 113-4) ; ils ajoutent des écrivains d'audit (113-3, seulement si l'entrée « vol de jeton » change de forme) ; une mise à jour de dépendance dans sa PR change `Cargo.lock` (régénéré après fusion). **Liste à soumettre à son agent** avant les fiches (règle du 2026-12-04), sans rien dire des failles au-delà des issues.

## Gates

Gate complet et E2E complet à la clôture de chaque story ; gate complet même en cours de boucle pour la 113-4 (sauvegardes) et pour la 113-3 si un dépôt `kesh-db` change. 113-4 : recette de l'aller-retour d'une sauvegarde écrite par la 0.28.0. Recette visuelle seulement si la 113-1 change un écran de l'assistant (captures hors dépôt, `kesh-gate-logs/e113/`).

## Questions pour Guy

**Q1. #1383 et les milestones.** #1383 porte encore l'étiquette **P2** et n'a pas de milestone ; #958 n'a pas de milestone ; #2070 et #790 sont au milestone « Plus tard ». Seule #2072 est au milestone v0.29.0. Je recommande de passer #1383 en P1 et les quatre au milestone v0.29.0 (écritures GitHub que je n'ai pas faites ici).

**Q2. Libellé « vol de jeton » (#958, 113-3).** L'issue note qu'un renouvellement interrompu produit la même entrée qu'un rejeu, et laisse le choix au Project Lead. La fiche proposera un libellé ; la question ne retient pas le départ de la story.

**Q3. Story de solde.** La règle prévoit une story de solde à la fin de chaque epic. Avec cinq P1, une coupure dans deux jours et une release dédiée derrière, je recommande **de s'en passer**, comme pour l'Epic 107 : la dette relevée par les revues va en issues. **Décision de Guy du 2026-12-23 : pas de story de solde.**

## Texte à soumettre à l'agent de Beat

*Forme fixe, objet « [Kesh synchro] Epic 113 : début » ; aucun courriel n'est envoyé par ce fichier.*

> **Epic 113 — sécurité, v0.29.0** (coupure le 2026-12-23 à midi ; ce qui n'est pas prêt part par une release dédiée juste après). Sans migration. Dépend de : rien. Issues : #2072, #2070, #958, #790, #1383.
>
> **Fichiers et modules** : `crates/kesh-api/src/lib.rs` (routes de l'assistant), `routes/onboarding.rs`, `routes/auth.rs`, `routes/setup.rs`, `services/acces.rs`, `auth/api_key.rs`, `auth/jwt.rs` ; couche d'archive : `admin_backup/`, `zip_read.rs`, `auto_backup.rs`, `pre_upgrade_backup/`, `exports/global.rs` ; `crates/kesh-api/Cargo.toml` (`zip` ≥ 9, `jsonwebtoken` 12), `Cargo.lock` ; tests d'authentification et d'archive ; frontend `features/setup/setup.api.ts`, `app/stores/auth.svelte.ts` ; `docs/api-external.md` (⚠️ : champ retiré des réponses de `login`, `refresh`, `setup`) ; `securite.tex`.
>
> **Questions à ton agent** : (1) Tes Epics 85 à 87 changent-ils la façon dont `admin_backup/` ou `exports/global.rs` écrivent l'archive (au-delà de la liste des tables) ? (2) Un de tes clients ou scripts lit-il le jeton de renouvellement dans le corps de `login` ou `refresh` ? (3) Ta PR en cours met-elle à jour `zip` ou `jsonwebtoken` ? (4) Vois-tu un autre recouvrement ?

## Change Log

- 2026-12-21 — Kickoff rédigé (Opus 5.5) : cinq issues lues, modules relevés au code de `main` (`c9a3706ab`), recoupements lus aux fichiers d'epic et aux branches de story des Epics 111 et 112 ; aucune migration attendue ; une rupture du contrat (113-2) ; trois questions pour Guy.
