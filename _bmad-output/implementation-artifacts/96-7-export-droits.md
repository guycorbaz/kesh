# Story 96-7-export-droits : l'export de souveraineté est réservé au Comptable et à l'Administrateur

Status: drafted

*Fiche rédigée le 2026-12-08 (agent de rédaction, Opus 5.5, pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Worktree `kesh-96-7`, branche `story/96-7-export-droits`, partie de la tête de `story/96-6-ide-de-la-societe` (`35567da1a`, qui ajoute la route `PUT /companies/current/ide` : les compteurs des registres de routes valent ceux de la 96-6). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1982 (P1, `bug`, sécurité)**, décision de Guy du 2026-12-08. Modèle de forme : `96-6-ide-de-la-societe.md`. **Aucune migration.** Une question ouverte (**Q1**, le sort des clés d'API) ; la fiche se développe dès la réponse, les deux variantes étant écrites en entier.*

## Story

En tant que gestionnaire de la société, je veux que le **rôle Consultation** et les **clés d'API en lecture** n'obtiennent plus le journal d'audit par l'export de souveraineté, pour que la restriction du journal ne se contourne plus d'un clic.

## Ce qui se lit au code

Relu sur la tête de la branche, le 2026-12-08. L'issue est **confirmée** (ouverte, `bug`, `P1`) : `GET /api/v1/exports/global.zip` est monté dans `authenticated_routes` (`crates/kesh-api/src/lib.rs:1625-1627`, commentaire « DOIT rester dans `authenticated_routes` ») et le handler ne contrôle rien d'autre que `company_id > 0` (`routes/exports.rs:41-52`). L'archive porte `audit_log.csv` (`exports/global.rs:400`, `:555`, liste `TABLES_EXPORTEES` `:155`).

**Ce que porte une clé d'API** (`auth/api_key.rs:170-219`, `middleware/auth.rs:138-146`) : `CurrentUser { role = rôle COURANT du créateur (creator_role), api_key_id = Some(id) }` et une **portée** `read` ou `read-write`. La portée `read` n'arrête que les méthodes non sûres : un `GET` passe. **Le rôle d'une clé est donc celui de son créateur, relu à chaque appel** : une clé créée par un Consultation est un Consultation ; une clé créée par un Comptable ou un Administrateur passe `require_comptable_role`.

**Inventaire clos des chemins qui rendent le journal d'audit** (`grep -rnE "FROM audit_log" crates` hors tests, puis les appelants des fonctions du dépôt `audit_log::list_*`, `find_by_entity`, `list_all_by_company`, relevé en partant du symptôme, c'est-à-dire de toute lecture de la table) :

| Chemin | Lecteur | Qui l'atteint aujourd'hui | Verdict |
|---|---|---|---|
| `GET /audit-log`, `/audit-log/vocabulary`, `/audit-log/export.csv` | `routes/audit_log.rs:318`, `:455` (`list_for_export`, `list_by_company_paginated`) | bloc `comptable_routes` (`lib.rs:1260-1271`, `require_comptable_role`) **et** `ensure_not_pat` en tête de chaque handler | **fermé** : Consultation 403, toute clé 403 `API_KEY_MANAGEMENT_FORBIDDEN` |
| **`GET /exports/global.zip`** | `exports/global.rs:400` (`list_all_by_company`), `:555` (`audit_log.csv`) | **tout rôle, toute clé, même `read`** | **la fuite de l'issue** |
| `GET /admin/full-export`, téléchargement des sauvegardes du serveur, sauvegarde automatique | `kesh-db/src/backup.rs` (liste canonique `:84`, la table est dumpée) | bloc `admin_routes` (`require_admin_role` + `require_not_pat`, `lib.rs:626-634`) ; les téléchargements ajoutent `ensure_not_pat` (`admin.rs:65`) | **fermé** à Consultation, Comptable et clés (sondé par `admin_pat_denied_e2e.rs:85`, `:922-939`) |
| serveur MCP (`/mcp`, ses outils et prompts) | `services/serveur_mcp.rs:230`, `:327` : **écritures** seulement ; aucun outil ne nomme l'export ni le journal (`mcp/outils/*`) | clés MCP, hors périmètre des clés d'API | **aucune lecture** |
| `audit_log::find_by_entity` | aucun appelant de production (appelants : tests de `kesh-db` et de `kesh-api/tests`) | — | **sans exposition** |
| `SELECT … FROM audit_log` ailleurs | `auth/bootstrap.rs`, `kesh-db/src/repositories/{accounts,invoices,products,installation_settings,grouped_settlements}.rs`, `kesh-seed/src/lib.rs:618` | tous sous `#[cfg(test)]`, sauf la remise à zéro de démonstration (`kesh-seed`, **écriture** `DELETE`, déjà Admin) | **sans exposition** |

**Un seul chemin ouvert : l'export de souveraineté.** Aucune autre route ne rend le journal. Les autres tables de l'archive (écritures, factures, contacts, banque…) sont lisibles par Consultation par leurs écrans ; seule la **piste de contrôle** fait écart. Cette équivalence est supposée pour les 30 autres tables et **n'est pas relevée table par table** : angle mort assumé (voir § plus bas).

**L'écran** (`frontend/src/routes/(app)/export/+page.svelte`, `+page.ts`) : entrée de menu *Export global* dans les `items` du groupe *Administration* (`routes/(app)/+layout.svelte:173`), visible de tous ; `+page.ts` ne porte aucune garde (`ssr = false` seulement). Les voisins réservés au Comptable ont **deux** gardes : l'entrée dans `comptableOnly` du groupe (`+layout.svelte:178-189`, `isComptablePlus` `:83`, rendu `:448`) et un `load()` qui redirige un Consultation vers `/` (`audit-log/+page.ts`, patron et test `audit-log-page.test.ts:115-131`, E2E `audit-log.spec.ts:136`). Pas de message d'explication : le Consultation ne voit rien.

**Les textes de l'écran, faux ou à simplifier** (quatre locales, catalogues `messages.ftl`, repli français dupliqué dans la page) :

- `export-global-description` : « Utilisez cet export pour archiver vos données 10 ans (CO suisse art. 958f) » : laisse croire que l'export suffit à la conservation légale ; le manuel dit le contraire (la conservation reste à l'utilisateur ; l'export ne remplace pas un archivage par un tiers). L'article se retire.
- `export-global-content-excludes` : « Les pièces justificatives (fichiers) ne sont pas encore incluses » : promet une suite que rien ne planifie dans le code (`TABLES_HORS_EXPORT` ne porte que des tables ; les fichiers des documents ne sont ni dans l'export ni dans le `.keshbackup`, qui nomme les chemins et garde l'empreinte, `backup.rs:514-532`). Le texte vrai : les fichiers (pièces, PDF figés) **n'y sont pas** ; ils se gardent avec le dossier des documents.
- `export-global-content-includes` (« 31 tables », `TABLES_EXPORTEES` en compte 31) est **vrai** : non touché ici (80-1a le recompte, voir Recoupements).

## La variante retenue (la plus simple qui ne fausse rien)

**V. Déplacer la route dans le bloc `comptable_routes`, comme le journal d'audit ; une garde de plus dans le handler selon la réponse à Q1 ; deux gardes à l'écran, comme le journal.**

1. **Route.** Le `.route("/api/v1/exports/global.zip", get(routes::exports::export_global))` passe de `authenticated_routes` au bloc `comptable_routes`, **avant** son `route_layer(require_comptable_role)` (`lib.rs:1269`), à côté des trois routes du journal. **Un déplacement, aucun contrôle écrit à la main** : le rôle se juge par la couche existante ; la garde anti-clé (variante A) est la ligne `ensure_not_pat(&current_user)?;` en tête du handler, exactement comme `audit_log.rs` (`require_not_pat` en couche est interdit à tout second consommateur : `admin_pat_denied_e2e.rs:427-503`). Le commentaire « DOIT rester dans `authenticated_routes` » est réécrit : l'anti-IDOR tient au `route_layer(require_auth)` de `protected`, que `comptable_routes` partage (`lib.rs:1631-1637`).
2. **Ordre des refus.** (1) `require_auth` : **401**, avant tout (aucune base lue au-delà de la validation du jeton ou de la clé) ; (2) la portée de la clé (`read` laisse passer un `GET`) ; (3) `require_comptable_role` : **403 `FORBIDDEN`** pour Consultation, et pour une clé **créée par un Consultation** ; (4) variante A : `ensure_not_pat` : **403 `API_KEY_MANAGEMENT_FORBIDDEN`** pour toute autre clé ; (5) la garde `company_id <= 0` : 403. **Rien n'est lu ni écrit avant un refus** : ni l'archive, ni la ligne d'audit `exports.global`. Même ordre que `/audit-log`.
3. **Écran.** (a) L'entrée de menu passe de `items` à `comptableOnly` du groupe *Administration* ; (b) `export/+page.ts` reçoit le `load()` du journal (Consultation redirigé vers `/`, commentaire : « le 403 de la route fait foi »). **Aucun message, aucune clé i18n neuve** : l'entrée disparaît et l'adresse directe ramène à l'accueil, comme pour le journal.
4. **Textes.** Les deux messages ci-dessus sont réécrits aux **quatre locales** et dans le repli de la page (voir T4).
5. **Aucune migration, aucun changement de l'archive** (mêmes 31 tables, même manifeste) pour la variante A.

*Écartées* : **(a) un contrôle de rôle dans le handler** (`if role == Consultation`) : second mécanisme, que le bloc fait déjà ; **(b) retirer `audit_log.csv` de l'archive pour tous** : l'export de souveraineté a besoin de la piste de contrôle (manuel : conservation, `audit_log.csv` « en entier ») ; **(c) filtrer l'archive selon le rôle** (Consultation reçoit l'archive sans le journal) : deux formes d'archive, un manifeste qui change, et l'issue demande l'inverse (réserver) ; **(d) un message à l'écran pour le rôle refusé** : les écrans voisins n'en ont pas.

## Décisions

- **D1 (orchestrateur, choix technique)** : variante V ci-dessus.
- **D2 (décision de Guy, 2026-12-08)** : l'export est réservé aux rôles *Comptable* et *Administrateur*. Le sort des clés d'API : **Q1**.
- **D3** : le code d'un refus de clé (variante A) est `API_KEY_MANAGEMENT_FORBIDDEN`, celui du journal ; son libellé parle de « gestion de clés » (limite documentée, `audit_log.rs:10-12`). Aucun variant d'erreur neuf.
- **D4** : le retrait d'un accès à un rôle et aux clés est une **rupture de contrat** (CLAUDE.md § *Versions de l'API* : ⚠️ en tête des notes, `b`, sans nouvelle version de l'API) ; v0.26.0 est déjà un `b` si une autre migration ou rupture y entre, sinon la release devient `b` à cause de cette story : à confirmer au tag.

## Critères d'acceptation

1. **Consultation.** Un utilisateur Consultation reçoit **403 `FORBIDDEN`** sur `GET /exports/global.zip` ; aucune ligne `exports.global` n'est écrite. Rouge sur `main` (200).
2. **Comptable et Administrateur** reçoivent 200, une archive ZIP de 31 CSV + `metadata.json`, **dont `audit_log.csv`** ; une ligne `exports.global` est écrite (sonde positive des AC 1 et 3).
3. **Non connecté** : 401 (test existant `export_global_zip_auth_401`, intact).
4. **Clés d'API, variante A (recommandée)** : toute clé, `read` ou `read-write`, créée par un Administrateur ou un Comptable, reçoit **403 `API_KEY_MANAGEMENT_FORBIDDEN`** ; une clé créée par un Consultation reçoit **403 `FORBIDDEN`** (la couche de rôle répond la première) ; **aucune ligne `exports.global`** après un refus. *Variante B* : voir § *Si Q1 = B*.
5. **Aucune autre porte** : le test d'inventaire (T1) établit que seuls `routes/audit_log.rs` et `exports/global.rs` lisent le journal en production (hors `kesh-db/backup.rs` et `kesh-seed`, nommés), et que la route de l'export vit dans `comptable_routes`.
6. **Écran.** (a) Comptable et Administrateur voient l'entrée *Export global* dans *Administration* et lancent l'export (E2E existant, intact, en Administrateur) ; (b) un Consultation ne voit **pas** l'entrée (sonde positive : une entrée du même groupe, `nav-link-settings`, est rendue avant le constat) et `/export` le **redirige** vers `/` ; (c) `load()` laisse passer Comptable et Administrateur.
7. **Textes.** Aux quatre locales et dans le repli de la page : **plus aucune** occurrence de `958f` ni de « pas encore incluses » (et équivalents `noch nicht`, `non ancora`, `not yet`) dans le texte de l'écran ; les deux messages disent : l'export est une copie lisible par d'autres logiciels, la conservation légale reste à l'utilisateur ; les fichiers des pièces et les PDF des factures n'y sont pas.
8. **Archive inchangée** (variante A) : mêmes tables, même manifeste, mêmes en-têtes ; les tests existants de contenu (`export_global_zip_contient_exactement_le_registre`, `…_metadata_shape_and_exact_values`, `…_sha256_integrity`) restent verts **tels quels**.
9. **Registres.** Aucun compteur de route mutante ne bouge (la route est un `GET`) : `audit_route_registry.rs` (175 et 162 à la 96-6) et `admin_pat_denied_e2e.rs` (60 couples) **restent à leur valeur** ; le dev le **prouve** par leur exécution ; `audit_acteur_garde.rs` n'a aucune entrée pour `routes/exports.rs` (relevé) ; les numéros de ligne de `lib.rs` cités par ses descriptions ne sont pas contrôlés.
10. **Mutations** : (M1) remettre la route dans `authenticated_routes` ; (M2) retirer `ensure_not_pat` du handler (A) ; (M3) placer `ensure_not_pat` après `build_global_export` (la ligne d'audit s'écrirait avant le refus) ; (M4) remplacer `require_comptable_role` du bloc par rien pour cette route (route montée sans la couche) ; (M5) retirer le `load()` redirigeant ; (M6) remettre l'entrée dans `items` ; (M7) restreindre à l'Administrateur seul (le test Comptable 200 rougit) ; (M8) ajouter un lecteur du journal hors des deux fichiers (le test d'inventaire rougit). Chacune est **tuée par un test nommé** au Dev Agent Record.
11. **Manuel, guide de l'API, notes de version, quatre locales** : T5, T6, T7.

## Tâches

*Tests rouges d'abord, commités rouges, puis le correctif.*

- **T0. Reprise.** Fusionner l'epic dans la story (`git merge --no-ff`, jamais de rebase) s'il a bougé. Relire `gh issue view 1982` (état, commentaires, la réponse à Q1) et `gh issue list --state all --search "export de souveraineté"` : aucune issue ne couvre déjà ce point. **Relever les appelants de `/exports/global.zip` dans les tests** (`grep -rn "exports/global.zip" crates/kesh-api/tests`) : au 2026-12-08, `exports_global_e2e.rs`, `supplier_invoice_draft_e2e.rs` (administrateur), `payment_batches_telechargement_e2e.rs` (administrateur), `jour_suisse_nuit_e2e.rs` (session administrateur), `arrondi_centime_garde.rs` (renvoi en commentaire) ; **un seul appel Consultation** (le test à remplacer). Relire les branches d'epics (§ Recoupements).
- **T1. Tests rouges (Rust).** `crates/kesh-api/tests/exports_global_e2e.rs` :
  - **remplacer** `export_global_zip_rbac_consultation_200` (`:1217`, qui fige l'accès actuel) par `export_global_zip_rbac_consultation_403` (AC 1, avec la sonde « aucune ligne `exports.global` ») ;
  - ajouter `export_global_zip_rbac_comptable_et_admin_200` (AC 2 : 200, `audit_log.csv` présent, une ligne d'audit par export) ;
  - ajouter `export_global_zip_cle_api_refusee` (AC 4, patron de `audit_log_e2e.rs:299-314` et `cle_api_read` `:241`) : clé `read` d'un Administrateur, clé `read-write` d'un Comptable (403 `API_KEY_MANAGEMENT_FORBIDDEN`), clé d'un Consultation (403 `FORBIDDEN`), chacune sans ligne d'audit ; sonde positive : la même session JWT passe ;
  - ajouter `seuls_deux_fichiers_lisent_le_journal_en_production` (AC 5, **inventaire des sites NON résolus**) : lit `crates/kesh-api/src/**/*.rs`, retire les blocs `#[cfg(test)]`, cherche les lectures du journal (`audit_log::list_`, `audit_log_repo::list_`, `audit_log::find_by_entity`, `list_all_by_company` **du dépôt d'audit**, `FROM audit_log`) ; attend exactement `routes/audit_log.rs` et `exports/global.rs`, **sonde positive** (les deux sont trouvés avant l'assertion d'absence ailleurs) ; et que le texte de `lib.rs` entre `let comptable_routes` et son `route_layer(require_comptable_role)` contient `exports/global.zip` (et **pas** dans `authenticated_routes`). Le détecteur part du symptôme (toute lecture), non de la liste.
  - Les tests existants qui téléchargent l'export en administrateur restent **intacts**.
- **T2. Serveur.** `lib.rs` : déplacer la route (3 lignes + commentaire réécrit) ; `routes/exports.rs` : (variante A) `ensure_not_pat(&current_user)?;` **première instruction** de `export_global`, doc-comment du module et de la fonction réécrits (« Comptable+ », plus « Tous rôles authentifiés (AC #11 Consultation 200) »). `emit_global_export_audit` garde son paramètre `actor_api_key_id` (toujours `None` en variante A : inoffensif, angle mort assumé).
- **T3. Écran.** `routes/(app)/+layout.svelte` : l'entrée `nav-export-global` passe dans `comptableOnly` du groupe *Administration* ; `routes/(app)/export/+page.ts` : `load()` du journal (`browser`, `authState`, redirection 302 vers `/`). Test Vitest `export/export-page.test.ts` (patron `audit-log-page.test.ts:115-131`, mutation M5 nommée : `load()` redirige Consultation, laisse passer Comptable et Administrateur). E2E : un second test dans `frontend/tests/e2e/export-global.spec.ts` (patron `audit-log.spec.ts:136`, AC 6 b) : le Consultation (`createUser(page, 'Consultation')`) ne voit pas `nav-link-export-global` (sonde `nav-link-settings` rendue avant), `/export` le ramène à `/` ; le test existant (administrateur) reste le garde de l'AC 6 a. Vérifier le `data-testid` du lien de menu (`nav-link-<clé>`) au code avant d'écrire.
- **T4. Textes (quatre locales + repli).** Réécrire `export-global-description` et `export-global-content-excludes` aux catalogues `fr-CH`, `de-CH`, `it-CH`, `en-CH` et au **repli français** de `export/+page.svelte` (deux chaînes, mot pour mot celles du catalogue : `i18n-repli-divergent-actif` le contrôle). Propositions, à relire par le validateur :
  - `export-global-description` : « Exportez votre comptabilité au format CSV dans un fichier ZIP : plan comptable, écritures, factures de vente et d'achat, avoirs, règlements, comptes analytiques, contacts, données bancaires et journal d'audit. Cette copie se lit dans un autre logiciel. Kesh n'en garde aucune ; la conservation légale de vos livres reste à votre charge. Réservé au Comptable et à l'Administrateur. »
  - `export-global-content-excludes` : « Ne contient pas, délibérément : les compteurs de numérotation (les numéros attribués figurent déjà sur les pièces), les clés d'API et les jetons de session (ce sont des secrets), le registre des utilisateurs (le journal d'audit porte le nom de son auteur au moment de l'écriture), les gabarits d'e-mail et l'état d'installation (configuration, non comptabilité). Les fichiers des pièces justificatives et les PDF des factures n'y sont pas : gardez le dossier des documents à part. »
  - **Aucune clé neuve** (`sitesTotal` de `i18n-keys.test.ts` inchangé, `parity_between_locales` inchangé) ; `vocabulaire-analytique.test.ts:51` lit `export-global-description` : le relancer. Propagation : `grep -rn "958f\|pas encore incluses\|noch nicht\|non ancora\|not yet included" crates/kesh-i18n/locales "frontend/src/routes/(app)/export"` doit rendre **zéro** ligne pour ces deux messages.
- **T5. Manuel (français ; DE/IT/EN viendront plus tard).** Règles visibles à écrire, **chacune** (CLAUDE.md : toute règle visible s'écrit au manuel) :
  1. seuls le *Comptable* et l'*Administrateur* téléchargent l'export ; le *Consultation* n'a ni l'entrée de menu ni l'accès ;
  2. aucune clé API ne le télécharge (variante A) / le sort des clés (variante B) ;
  3. l'export contient tout le journal d'audit, et les rôles qui le téléchargent sont ceux qui lisent le journal ;
  4. ce que devient une clé créée par un Consultation (variante B seulement) ;
  5. le texte de l'écran (description, exclusions) dit la même chose que le manuel.

  **Sites** (relevés sur la branche `story/77-13-analytique-exports`, qui réécrit les deux chapitres ; à relire sur `main` au T0) : `exports-de-souverainete.tex` : la règle **R001** (« Tous les rôles téléchargent l'export, *Consultation* compris. Une clé API le télécharge aussi ») et la puce qui suit (« L'export contient tout le journal d'audit, alors que l'écran du journal est fermé… ») ; `tracabilite-journal-d-audit.tex` : la puce « L'export de souveraineté contient tout le journal. Tous les rôles et toute clé API le téléchargent » (à côté de R007 et de la puce « L'API du journal est fermée aux clés API ») ; `securite.tex` : la phrase finale de la puce *Portée* (« L'export global contient tout le journal d'audit : une clé le télécharge, même en lecture seule ») **et** le compte « cinq choses s'écrivent malgré tout » dont l'**export global** fait partie (variante A : quatre ; l'export ne s'écrit plus par une clé), **et** la puce *Journal d'audit* (ajouter l'export de souveraineté aux routes fermées aux clés) ; puis par `grep` (propagation) : `sauvegarde-et-restauration.tex` (lignes 21, 732, 777 : qui télécharge l'export mensuel ; les procédures de contrôle d'une copie le font en Administrateur, à vérifier), `premier-demarrage.tex:520` (ligne du rôle Consultation), `faq-et-depannage-utilisateur.tex:65`, `conseils-d-utilisation-au-quotidien.tex:59`, `annexes.tex`. **Aucun PDF commité** (régénérés à la release).
  **Le second arrivé** : les chapitres *Export de souveraineté* et *Traçabilité* sont en cours de réécriture dans la story 77-13 (statut `review`, branche `story/77-13-analytique-exports`, qui touche les chapitres ci-dessus). Les phrases à changer ici sont **celles que la 77-13 vient d'écrire** (R001 et la puce suivante, la puce de la *Traçabilité*, la phrase de `securite.tex`) : **conflit certain sur ces lignes**, quel que soit l'ordre. Règle de CLAUDE.md : **le second arrivé résout, dans sa branche, en gardant les deux intentions** ; la 77-13 décrit l'accès actuel et deviendrait fausse en entrant seule ; si la 96-7 entre la première, la 77-13 reprend `main` et **reprend aussi** les quatre phrases (le manuel doit dire le code de la release). **Ordre recommandé** : la 96-7 **développe son manuel après l'entrée de la 77-13 dans `main`** (elle réécrit alors R001, supprime la puce suivante et corrige les deux autres sites, sans conflit) ; sinon la 96-7 pose un manuel minimal (les quatre phrases) et prévient l'orchestrateur, qui résout à la fusion. Une règle nouvelle prend le numéro suivant du chapitre (R030 sur la branche 77-13, à recompter).
- **T6. Guide de l'API** (`docs/api-external.md`) : un encadré ⚠️ sur le patron du journal d'audit (`:88`) : l'export est réservé au Comptable et à l'Administrateur ; Consultation `403 FORBIDDEN` ; variante A : toute clé `403 API_KEY_MANAGEMENT_FORBIDDEN` (§10, `:1741`, à étendre au code) ; la phrase « **à sept exceptions près, toutes sept fermées aux clés API** » (`:229`) passe à **huit** (variante A) avec l'export nommé ; §7 : une ligne pour la route. Variante B : le texte de § *Si Q1 = B*.
- **T7. Notes de version** (§ plus bas) dans la fiche ; **pas de CHANGELOG** écrit ici.
- **T8. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, base de démonstration, thème clair) : (1) menu *Administration* d'un Comptable, avec l'entrée ; (2) menu d'un Consultation, sans l'entrée ; (3) l'écran *Export* d'un Comptable avec les deux textes réécrits (français, puis une autre locale) ; (4) l'accueil où ramène `/export` pour un Consultation.
- **T9. Gates.** Gate ciblé entre passes ; **gate complet** avant `done` (le travail touche `kesh-api` et les catalogues) ; E2E complet au dernier commit de code ; contrôle `git log … | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'` vide avant la PR.

## Si Q1 = B (clé acceptée pour une sauvegarde automatique)

Le déplacement de la route suffit **sans** `ensure_not_pat` : une clé créée par un Comptable ou un Administrateur passe la couche de rôle (son rôle est celui de son créateur), une clé créée par un Consultation reçoit 403 `FORBIDDEN`. **Mais** l'archive donnerait alors `audit_log.csv` à une clé, c'est-à-dire le journal que `/audit-log*` refuse aux clés : le contournement de l'issue reviendrait par la porte des clés. La variante B n'est donc cohérente que si **`audit_log.csv` ne figure pas dans l'archive demandée par une clé**. Ce que cela change :

- `exports/global.rs` : `build_global_export` reçoit un paramètre (`avec_journal: bool`, faux quand `api_key_id.is_some()`) ; la lecture `audit_log::list_all_by_company` (`:400`) et le `push_csv!` (`:555`) sont sautés ; **le manifeste n'a pas de ligne `audit_log`** (30 tables, 30 CSV + `metadata.json`) ; la ligne d'audit `exports.global` porte `csv_count` = 30 ;
- `exports_global_e2e.rs` : un test par forme d'archive (session : 31 ; clé : 30, **sans** `audit_log.csv`, sonde positive de présence côté session) ; `export_global_zip_contient_exactement_le_registre` et les gardes de manifeste (`TABLES_EXPORTEES`, `TABLES_HORS_EXPORT`) à adapter : la table `audit_log` y devient « hors export pour une clé », avec son motif écrit ;
- manuel (T5) : deux formes d'archive à décrire (règle 2 et 4), la vérification d'intégrité par `jq` (§ *Vérifier l'intégrité*) donne 30 fichiers pour une clé ;
- guide de l'API : la forme de l'archive d'une clé ; le compte « sept exceptions » **ne change pas** ;
- `securite.tex` : « cinq choses s'écrivent malgré tout » reste vrai.

Coût : un second chemin de code, un second manifeste, deux archives à tester et à documenter ; **c'est la raison de recommander A**.

## Notes de version (pour le CHANGELOG, v0.26.0)

> ⚠️ **L'export de souveraineté est réservé au Comptable et à l'Administrateur** ([#1982](https://github.com/guycorbaz/kesh/issues/1982)) : le rôle *Consultation* n'a plus l'entrée de menu *Export global* et reçoit `403 FORBIDDEN` sur `GET /api/v1/exports/global.zip`. **Les clés d'API n'y ont plus accès** (`403 API_KEY_MANAGEMENT_FORBIDDEN`, même pour une clé en lecture créée par un Administrateur) : un script qui téléchargeait l'archive par une clé doit être remplacé par le téléchargement dans l'interface, ou par la sauvegarde complète. *(Variante A ; à réécrire si Q1 = B.)* L'archive contient tout le journal d'audit, que Consultation et les clés ne pouvaient pas consulter. Les textes de l'écran *Export global* sont corrigés : l'export ne remplace pas la conservation légale des livres, et les fichiers des pièces n'y sont pas.

*Aucune migration ; **retrait d'un accès** (rôle Consultation, clés d'API) : avis ⚠️ en tête des notes.*

## Recoupements

Établis le 2026-12-08 par `git diff main...<branche>` (lecture seule) ; le code des Epics 81 à 83 n'est dans aucune branche ni PR : il n'est connu que par le fichier d'epic et l'agent du contributeur.

- **Story 77-13** (manuels, `review`) : conflit **certain** sur cinq `.tex` (T5). Ordre recommandé : la 96-7 écrit son manuel après l'entrée de la 77-13.
- **Story 80-1a** (fiche de bail, `story/80-1a-fiche-de-bail`) : touche `exports/global.rs`, `csv_tables.rs`, `exports_global_e2e.rs` (le test des échelles décimales, 39 devient 43), `lib.rs` (routes `/leases`), `export/+page.svelte` et `export-global-content-includes` (« 31 tables » devient « 33 »). **Même fichier de page et même bloc de catalogue que la T4**, lignes voisines mais distinctes (`content-includes` pour elle, `description` et `content-excludes` pour la 96-7) ; la tête de `exports_global_e2e.rs` de la 80-1a est dans un autre test. Le second arrivé résout, dans sa branche. **Aucune dépendance** : le déplacement de route ne dépend pas du nombre de tables ; la 96-7 ne touche ni `global.rs` ni `csv_tables.rs` (variante A).
- **Epic 91** (menus, v0.26.0) : réécrit `+layout.svelte` (menu final : « Export des données » dans *Administration*, entrée renommée) et `lib.rs`, et reprend les chemins du manuel (91-1c). **Recoupement direct** sur l'entrée de menu (T3) : la 96-7 pose la garde Comptable ; l'Epic 91 la déplace ou la renomme sans la perdre (à lui signaler : l'entrée reste `comptableOnly`). Le second arrivé résout.
- **Epics 81 à 83** (TVA, contributeur) : ajoutent des routes à `lib.rs` et touchent `settings/+page.svelte` ; la 96-7 touche `lib.rs` (trois lignes déplacées, un commentaire) et aucune page Paramètres. Aucun compteur de registre ne bouge ici (route `GET`) : pas de recomptage à croiser.
- **Epic 98** (socle de l'interface) : aucun fichier commun relevé sur `epic/98-socle-interface` (relevé des chemins `exports`, `layout`, `export/`).
- **Epic 96** : la 96-6 (IDE) est la base de la branche ; aucun fichier commun hors catalogues et `sprint-status.yaml`.
- **Fichiers communs** : quatre catalogues i18n (un bloc chacun), `sprint-status.yaml`, `docs/api-external.md`.

## Angles morts assumés

- **Les 30 autres tables** de l'archive sont lisibles par un Consultation par leurs écrans ou leur API ; la fiche ne le **relève pas table par table** (contacts, IBAN, lots de paiement, imports bancaires). Si l'une d'elles est réservée au Comptable à l'écran, l'archive la rendait déjà à Consultation : sujet d'une issue **distincte** (CLAUDE.md : une issue par problème), à ouvrir par le dev s'il le constate.
- **`actor_api_key_id` de la ligne `exports.global`** devient inatteignable en variante A (toujours `None`) : paramètre conservé, aucune simplification de code.
- **Une archive déjà téléchargée** par un Consultation ou une clé reste chez son destinataire : rien à faire.
- **Le code `API_KEY_MANAGEMENT_FORBIDDEN`** parle de « gestion de clés » pour un refus d'export : limite connue du journal (`audit_log.rs:10-12`), reprise telle quelle (D3).
- **Un Consultation qui tape `/export`** est ramené à l'accueil sans explication : comme pour le journal.

## Règle de splitting

Modules de production au grain du domaine : `kesh-api` (`lib.rs`, `routes/exports.rs`), `kesh-i18n` (quatre catalogues), frontend (`routes/(app)/+layout.svelte`, `routes/(app)/export/`) : **trois**, sous la borne de cinq. Une issue, une story. Aucune dérogation. Variante B : `exports/global.rs` s'ajoute dans le même crate : toujours trois modules.

## Fichiers touchés (prévus)

Production : `crates/kesh-api/src/lib.rs` (déplacement), `crates/kesh-api/src/routes/exports.rs` (garde, doc), `frontend/src/routes/(app)/+layout.svelte`, `frontend/src/routes/(app)/export/+page.ts`, `frontend/src/routes/(app)/export/+page.svelte` (repli), quatre `messages.ftl`. Tests : `exports_global_e2e.rs`, `export/export-page.test.ts` (neuf), `tests/e2e/export-global.spec.ts`. Documentation : cinq chapitres `.tex` (T5), `docs/api-external.md`. Aucune migration, aucun PDF.

## Questions au Project Lead

**Q1 (une phrase).** Quand l'export de souveraineté devient réservé au Comptable et à l'Administrateur, une clé d'API doit-elle encore pouvoir le télécharger ?

- **Variante A : non, toute clé est refusée**, comme pour le journal d'audit. Code : le déplacement de la route et une ligne `ensure_not_pat` ; l'archive ne change pas. Un script qui téléchargeait l'export par une clé devra passer par l'interface ; la copie automatique reste assurée par la sauvegarde complète. `audit_log.csv` reste dans l'archive, que seul un humain Comptable ou Administrateur obtient.
- **Variante B : oui, une clé créée par un Comptable ou un Administrateur reste acceptée** (une clé créée par un Consultation est refusée de toute façon, son rôle étant celui de son créateur). Pour ne pas rouvrir le contournement, l'archive demandée par une clé **ne contient pas `audit_log.csv`** (30 tables, un manifeste de 30 fichiers) : un second chemin de code et deux formes d'archive à tester et à écrire au manuel.

**Recommandation : A.** C'est la plus simple (une ligne, aucune seconde forme d'archive) et la plus sûre (une clé se copie dans un script ou un fichier de réglages ; le journal reste lisible par des personnes). Seul coût : un export CSV automatisé par clé n'existe plus ; je n'ai pas vérifié si un usage réel de Guy en dépend (je n'ai interrogé aucune API de production).

## Change Log

- 2026-12-08 — Fiche rédigée (agent de rédaction, Opus 5.5), `drafted`, en attente de Q1 et de la validation (prompt `96-7-validation-prompt-p1.md`).

## Dev Agent Record

*(à remplir au développement : mutations rougies avec le test qui les tue, gates, captures `kesh-gate-logs/`, File List.)*
