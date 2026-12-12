# Epic 103 — Modules activables

*Les décisions de Guy du 2026-12-11 (§ *Décisions du Project Lead*) font foi et l'emportent sur toute formulation de recommandation plus bas.*

*Kickoff rédigé le 2026-12-11 (Sonnet 5.5), planification seulement : aucun code, aucune écriture sur GitHub, aucun courriel.* Branche `epic/103-modules-activables` (à créer à partir de `origin/main`, v0.26.0, au démarrage de la première story ; ce kickoff vit sur `chore/epic-103-kickoff`). Issue : **#1808** (CR, P4, milestone « Plus tard » à ce jour ; cadrage validé par le Project Lead le 2026-11-30). **Release visée : v0.28.0, numéro provisoire jusqu'au tag** (décision de Guy du 2026-12-11, Q6). **Grand epic par dérogation** (décision de Guy du 2026-12-11, Q8) : voir § *Dérogation*. Il reste dans sa branche jusqu'à sa fin. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Une migration est probable** (table des modules de la société) : la release est donc une `b`, avec la sauvegarde complète d'avant la mise à jour en tête des notes (§ *Ce qu'impose la production*).

## But

Décision de Guy du 2026-12-11 : les modules activables sont le **premier des trois chantiers neufs** ; ils « deviennent indispensables au fur et à mesure que Kesh augmente en importance ». Les stocks (#221, #1899) et les salaires (#238) restent de simples CR, sans epic.

Un particulier ou une association n'a pas besoin de la moitié des menus. L'Administrateur dispose d'un écran **Modules** : une dizaine de gros modules, chacun avec un interrupteur et une phrase qui dit ce qu'il apporte. **Éteindre = masquer, jamais effacer** : menus, écrans, réglages, routes de l'API et outils MCP du module disparaissent ; les données restent, les livres et les rapports restent justes ; on rallume à tout moment. Le réglage est **par société**, jamais par utilisateur (ce qu'un utilisateur peut voir relève des rôles, #258). L'assistant de démarrage propose un jeu de modules selon le profil (particulier, association, entreprise). Une **garde** vérifie qu'un module éteint disparaît partout.

Lien avec le « mode d'interface » (Guidé/Expert, `onboarding_state.ui_mode`, Administrateur seul) : le mode règle la **densité**, les modules règlent le **périmètre**. Les deux sont indépendants.

## Périmètre : les modules (liste évolutive, Q1 close)

Liste établie le 2026-12-11 d'après le menu (`frontend/src/routes/(app)/+layout.svelte`, groupes quotidien, mensuel, administration), les routes (`crates/kesh-api/src/lib.rs` : 265 `.route(`, trois blocs `admin_routes`, `comptable_routes`, `protected`), le registre MCP (`mcp/registre.rs`, 19 outils) et `frontend/src/lib/features/` (46 domaines). **À contrôler au code à chaque story** : un module est ce que le code dit, non cette liste.

| Module | Ce qu'il porte (menus, écrans) | Routes et MCP | Dépend de |
|---|---|---|---|
| **Facturation clients** | Factures, Échéancier, Avoirs, Catalogue (`products`), réglages Facturation et E-mails | `invoices*`, `credit_notes`, `products`, `invoice_pdf`, `invoice_email`, `issued_invoice_pdf` ; MCP : `kesh_factures`, `kesh_facture`, `kesh_echeancier`, `kesh_balance_agee` | base |
| **Rappels** | Rappels, réglages Rappels (niveaux, frais, textes) | `dunning_levels`, `dunning_reminders`, `company_dunning_settings` | Facturation clients |
| **Fournisseurs et paiements** | Factures fournisseurs, import de factures fournisseurs, lots de paiement (pain.001) | `supplier_invoices`, `imported_supplier_invoices`, `payment_batches`, `provider_accept` ; MCP : `kesh_factures_fournisseur`, `kesh_facture_fournisseur` | base |
| **Banque et rapprochement** | Import bancaire, Comptes bancaires, Profils bancaires, Réconciliation, Règles d'affectation (Postes ouverts reste toujours actif, Q2 close) | `bank_accounts`, `bank_imports`, `bank_profiles`, `bank_statements_manual`, `reconciliation*`, `letterings`, `bank_import_fingerprint` | base |
| **Plateformes de paiement** | PayPal, Wise, Stripe | `paypal*`, `wise*`, `stripe*`, `provider_*` | Banque et rapprochement (à vérifier au code) |
| **Devises** | Taux de change, réévaluation, comptes en devise étrangère | `exchange_rates`, `fx_revaluation` | base |
| **Analytique** | Comptes analytiques (projets), réimputation | `projects`, `project_reassignment` | base |
| **TVA** | Taux de TVA et, avec la PR #1997, réglages par année, codes, décompte | `vat`, et les routes neuves de la PR #1997 | base ; **attend la PR #1997** |
| **API et MCP** | Clés API, Serveur MCP, Prompts, Envois | `api_keys`, `mcp*`, route `/mcp` | base |
| **Modules à venir** (budgets Epic 68, factures récurrentes Epic 70, baux Epic 80, immobilisations #408) | leurs menus | leurs routes | selon l'epic |

**Un module neuf s'inscrit au registre en entrant dans `main`** : l'epic qui l'apporte (68, 70, 80…) ajoute sa ligne ; la garde de couverture (103-1) rend toute route non classée **rouge**, ce qui force ce geste. C'est la règle d'intégration entre cet epic et ceux des autres.

**Toujours actif, sans interrupteur** (décision, Q2 ; Postes ouverts en fait partie) : tableau de bord, plan comptable, exercices, écritures, soldes d'ouverture, rapports, carnet d'adresses (les contacts servent partout), journal d'audit, utilisateurs, paramètres de la société, sauvegarde et restauration, export de souveraineté, écran Modules lui-même. *Motif : éteindre un de ces éléments casserait les livres ou l'administration, ou fermerait la porte qui permet de rallumer.*

## Ce qui n'en est pas

- **Les rôles** (#258) : ce qu'un utilisateur a le droit de voir ou de faire ne change pas ; un module éteint l'est pour tous les rôles.
- **Un réglage par utilisateur** : jamais (décision du 2026-11-30).
- **Effacer des données** : éteindre ne supprime, ne purge ni n'archive rien ; les sauvegardes, l'export de souveraineté et les rapports comptables continuent de porter les données des modules éteints.
- **Les stocks, les salaires, les bons de commande** : CR séparés (#221, #1899, #238), sans epic ; ils s'inscriront au registre le jour où ils existent.
- **Le mode Guidé/Expert** : inchangé.
- **Des licences ou des modules payants** : le mot « module » ne désigne ici qu'un périmètre d'interface et d'API.

## Stories (onze ; borne de dix levée par la dérogation)

L'epic traverse le menu, les domaines du frontend, l'API, le MCP, la base, l'assistant de démarrage et le manuel : **la règle de splitting préventif s'applique dès la fiche** (cadrage de #1808 : « une story zéro qui pose le socle avec deux ou trois modules pilotes, puis des stories de déploiement module par module »). Une story de socle sur deux pilotes, des déploiements mécaniques relus fichier par fichier. **Une dérogation de taille est possible** : la 103-6 (Facturation clients) est la plus large ; si sa fiche dépasse une journée et demie, elle se coupe (factures, puis avoirs et catalogue) sans que la borne de dix stories ne s'y oppose (§ *Dérogation*).

| Story | Objet | Modules (production) |
|---|---|---|
| **103-1-socle-registre-et-pilotes** *(story zéro)* | Le **registre des modules** (une énumération `Module` dans `kesh-core`, ses dépendances, sa phrase, **le drapeau `verrouillable`**), la table des réglages de société et son dépôt, `GET /api/v1/modules` (tout rôle) et `PUT` (Administrateur seul, verrou optimiste, audit `before`/`after`), le **refus d'une route d'un module éteint** (couche Axum sur les sous-routeurs, code constant `MODULE_DISABLED`, voir *Contrat de l'API*), le filtre du menu (`+layout.svelte`) et un magasin frontend `modules`, la **garde de couverture des routes** (toute route est classée dans un module ou déclarée « toujours active » ; sinon rouge). **Pilotes : Analytique et Rappels** (petits, un menu chacun, une dépendance entre le second et un module non encore déployé : le test de dépendance s'écrit contre le registre) | `kesh-core`, `kesh-db` (migration, dépôt, `backup.rs`, `post_restore.rs`), `kesh-api`, `kesh-i18n`, `frontend` (layout, `features/modules`), manuel : **cinq modules et plus, signal déclaré** ; le motif est le seul objet de la story |
| **103-2-ecran-modules** | L'écran **Modules** (Administrateur seul), **onglet des Paramètres** (Q6), interrupteur, phrase, **dépendances annoncées avant d'éteindre** (éteindre Facturation clients éteint Rappels, la liste se montre avant la validation), **avis sur les données vivantes** (rappels en cours, factures ouvertes, lots non exportés…, sans rien effacer ni clore), captures de chaque état | `frontend` (`features/modules`, `routes/(app)/settings`), `kesh-api` (le compte des éléments vivants par module), `kesh-i18n`, manuel d'administration |
| **103-3-deploiement-fournisseurs-et-paiements** | Menus, routes et outils MCP du module ; liens croisés (de la facture au lot de paiement, du tableau de bord) | `routes/(app)/supplier-invoices`, `payment-batches`, `kesh-api`, MCP |
| **103-4-deploiement-banque-et-rapprochement** | idem ; **valide la dépendance Plateformes de paiement → Banque** | `routes/(app)/bank-import`, `bank-accounts`, `reconciliation`, `kesh-api` |
| **103-5-deploiement-plateformes-et-devises** | PayPal, Wise, Stripe, et Devises | `features/paypal`, `wise`, `stripe`, `exchange-rates`, `kesh-api` |
| **103-6-deploiement-facturation-clients** | le module le plus entrelacé : factures, avoirs, catalogue, échéancier ; **liens vers le tableau de bord (carte des factures ouvertes), le menu Postes ouverts, les rapports** | `routes/(app)/invoices`, `credit-notes`, `products`, `features/homepage`, `kesh-api`, MCP |
| **103-7-deploiement-api-mcp-et-tva** | Clés API, Serveur MCP et ses outils (un module éteint **disparaît de `tools/list`** et se refuse à l'appel) ; **TVA, seulement après l'entrée de la PR #1997** (sinon, la TVA se déploie dans une story ajoutée à la reprise de l'epic, sans que l'epic sorte) | `kesh-api` (`mcp/`), `routes/(app)/settings`, `features/vat-rates` |
| **103-8-profil-au-demarrage** | L'assistant de démarrage propose un jeu de modules selon le profil (particulier, association, entreprise) ; l'**installation existante reste inchangée** (tout allumé) | `features/onboarding`, `kesh-api` (`routes/onboarding.rs`), `kesh-seed`, `kesh-i18n`, manuel |
| **103-9-verrou-des-modules** | **Un module se verrouille dès qu'il porte une écriture comptabilisée** et ne peut plus être désactivé (§ *Le verrou des modules*) : drapeau `verrouillable` du registre et requête « porte des écritures » par module ; **refus serveur d'éteindre un module verrouillé** (code d'erreur constant) ; l'écran (interrupteur bloqué, message « Ce module ne peut plus être désactivé : des écritures en dépendent ») ; manuel ; tests (une écriture comptabilisée verrouille ; une facture en brouillon ne verrouille pas ; la lecture d'un module non verrouillable reste éteignable) | `kesh-core` (registre), `kesh-db` (requêtes), `kesh-api` (`routes/modules.rs`, `errors.rs`), `frontend` (`features/modules`), `kesh-i18n`, manuels |
| **103-10-garde-transversale-et-recette** | La **garde de disparition** : un module éteint n'apparaît dans **aucun** menu, lien croisé, carte du tableau de bord, recherche, raccourci clavier ni outil MCP (modèle des gardes i18n : inventaire clos des sites qui ne résolvent pas) ; recette visuelle complète ; recette de montée avec la migration, **où les modules déjà utilisés restent allumés** | `frontend` (test), `kesh-api` (tests), `scripts/recette-montee.sh` |
| **103-11-solde-dette-epic** | Dette des stories de l'epic ; **plafond proposé : quatre issues** (à fixer par le Project Lead) | selon la dette |

**Chaque story porte une tâche « manuel »** (§ *Toute règle visible s'écrit au manuel*) : l'écran Modules, la liste des modules et de leurs dépendances, ce qui est comptabilisé ou non quand un module est éteint, le refus de l'API, qui peut faire quoi (Administrateur seul pour régler, tous les rôles subissent le réglage). Manuel utilisateur et manuel d'administration, FR ; DE, IT et EN viendront plus tard. **Brochure et fiche technique** : à relire à la release (fonction nouvelle).

## Migration probable

- **Une table applicative de société**, sur le modèle de `mcp_server_settings` (clé `company_id`, verrou optimiste `version`) : `company_modules (company_id, module_key, enabled, version, updated_at)`, **à lignes éparses** : l'**absence de ligne signifie « allumé »**. Conséquences voulues : aucune écriture de données dans la migration (donc rien à trier au registre `POST_RESTORE_BACKFILLS` / `EXEMPT_MIGRATIONS`, § P7 ; à confirmer à la fiche), et **les installations existantes ne changent pas** d'un octet de comportement à la mise à jour.
- **Politique** : `CREATE TABLE` d'une entité neuve = **non breaking**, pas de bump de `kesh_version_min_required` ; mais **`b` monte** (§ *Numérotation des versions*) et la sauvegarde complète d'avant la mise à jour est obligatoire. Ligne au tableau de `docs/migrations-idempotence-audit.md` (P5), inspection des sites positionnels (P6, `grep -rn "migrations.len()\|apply_migrations_up_to" crates/`).
- **Sauvegarde et restauration** : la table est **applicative** (elle suit la société, donc entre dans `.keshbackup` et dans `TABLES_TO_TRUNCATE`, comme `mcp_server_settings`), et dans le **contrôle de couverture** de l'import ; une sauvegarde antérieure doit rester restaurable (table absente de l'archive = tout allumé). **L'export de souveraineté** (#465 : trente tables) en compte une de plus ; à recompter. **Un défaut ici est un P1** (perte ou altération de données).
- **Alternative écartée** : une colonne JSON sur `companies` ; la table éparse se verrouille, s'audite et se sauvegarde comme les autres réglages. À la fiche 103-1.
- **Une seule migration pour tout l'epic**, déclarée au milestone de la release.

## Contrat de l'API

- **Ajouts** (`c` en soi) : `GET /api/v1/modules`, `PUT /api/v1/modules/{clé}` ; un code d'erreur neuf et constant **`MODULE_DISABLED`** (proposition : HTTP 403 ; corps `{ code: "MODULE_DISABLED", details: { module } }`, sans chaîne interpolée).
- **Changement de contrat à annoncer ⚠️ en tête des notes de version** : une route qui répondait toujours **peut désormais refuser** (`MODULE_DISABLED`) tant que l'Administrateur a éteint son module. Avec tout allumé par défaut, aucun client existant n'est touché à la mise à jour ; mais le contrat documenté (`docs/api-external.md`, description OpenAPI) change, et les intégrateurs doivent savoir qu'un refus de plus existe. **`b`** (déjà acquis par la migration), sans nouvelle version de l'API (`/api/v1/` jusqu'à la 1.0). Le guide de l'API et l'OpenAPI portent le code et la liste module → routes.
- **Clés d'API et MCP** : suivent l'interrupteur (cadrage 5). Une clé dont les portées visent un module éteint reste valide ; l'outil est absent de `tools/list` et se refuse (`MODULE_DISABLED`). Aucune clé n'est révoquée.
- **Données et exports** : l'API d'export, les sauvegardes et les rapports ne sont **pas** soumis à l'interrupteur (Q3).

## Fichiers et modules touchés

À déclarer au kickoff (§ *Fusions et fichiers communs*) ; le détail se corrige à chaque fiche :

- `crates/kesh-core` (énumération `Module`, dépendances) ; `crates/kesh-db` (migration neuve, dépôt `company_modules`, `backup.rs`, `post_restore.rs`, `tests/test_schema_guard.rs`, `docs/migrations-idempotence-audit.md`, `migrations.sha384`) ; `crates/kesh-api` (`lib.rs` : les sous-routeurs ; nouveau middleware ; `routes/modules.rs` ; `mcp/registre.rs`, `mcp/repartiteur.rs` ; `routes/onboarding.rs` ; `errors.rs`) ; `crates/kesh-seed` ; `crates/kesh-i18n` (quatre locales) ;
- `frontend/src/routes/(app)/+layout.svelte` (menu), `routes/(app)/settings/` (écran Modules), un domaine neuf `frontend/src/lib/features/modules/`, `features/homepage`, `features/onboarding`, et chaque domaine de module au déploiement ;
- `docs/api-external.md`, description OpenAPI ; manuels (`docs/manual/fr/` : administration et utilisateur) ; catalogues i18n, `i18n-keys.test.ts` (`sitesTotal`).

## Recoupements avec les epics en cours

Méthode : `git branch -r --merged origin/main` (aucune des branches ci-dessous n'est dans `main` à ce jour) et `git diff --name-only origin/main...origin/epic/<N>` ; la PR #1997 (Epics 81 à 83, gels de l'Epic 88, cinq migrations) n'est pas fusionnée. **Rien n'est tranché ici** ; signalé pour l'arbitrage du Project Lead.

| Epic | Recoupement | Observation |
|---|---|---|
| **91** (menus, paramètres) | **le fichier même du menu** : `+layout.svelte`, les onglets de Paramètres, le groupe Administration « final », le groupe d'attente « Référentiels » | **arbitrage à signaler** : l'Epic 91 réécrit le menu (Paramètres en sept onglets, Intégrations, Sauvegarde et restauration). Le filtre de modules et l'écran Modules doivent se poser sur **la structure finale**, non sur l'actuelle. Recommandation : **l'Epic 103 démarre après l'entrée de l'Epic 91 dans `main`** ; l'écran Modules devient un **onglet de Paramètres** (« Modules »), ou une carte d'Organisation, décidé à la 103-2 |
| **100** (socle de l'interface, suite) | tableaux communs, états d'erreur, champs de date ; `onboarding.tex` | les nouveaux écrans (103-2) emploient les composants communs de l'Epic 100 : démarrer après son entrée évite d'écrire deux fois |
| **70** (factures récurrentes), **80** (baux) | `lib.rs`, `routes/mod.rs`, `backup.rs`, `migrations.sha384`, `migrations_upgrade_path.rs`, audit d'idempotence, `onboarding_audit_e2e.rs` (80) ; chacun apporte un **module à venir** | ils **s'inscrivent au registre** en entrant : l'ordre de leur entrée fixe qui ajoute la ligne ; la **migration de l'Epic 103** s'ordonne après les leurs (horodatage ; contrôle de couverture de `backup.rs`) |
| **101** (corrections 0.27.0) | `invoices/+page.svelte`, `supplier-invoices/+page.svelte`, `backup.rs` (101-5), `audit_acteur_garde.rs` (101-6) | les stories de déploiement 103-3 et 103-6 touchent les mêmes routes des factures : après l'entrée de l'Epic 101 |
| **TVA du contributeur (PR #1997)** | `lib.rs`, `routes/`, `backup.rs`, pages `settings/vat/`, `settings/vat-codes/`, `onboarding` (à contrôler) | la 103-7 (TVA) **attend** son entrée ; le **module TVA** doit s'accorder avec le contributeur (une TVA éteinte et des écritures déjà comptabilisées avec TVA : Q4 des données vivantes). À soumettre à l'agent du contributeur avant la fiche 103-7 |
| **99** (listes et contacts) | `invoices/+page.svelte`, `supplier-invoices/+page.svelte` | le même ordre que pour l'Epic 101 |
| **102** (correctifs 0.26.1) | aucun relevé | — |
| tous | catalogues i18n, manuels, `sprint-status.yaml`, `sitesTotal`, `lib.rs` | un bloc chacun ; compteurs à recompter après chaque fusion |

## Dépendances

- **Dépend de** : l'**Epic 91** (menu et Paramètres, voir ci-dessus) ; l'**Epic 100** (composants communs) ; la **PR #1997** pour la TVA dans la 103-7 (seulement).
- **Bloque** : l'inscription des **modules à venir** (Epics 68, 70, 80, immobilisations #408), qui rejoignent le registre après la 103-1 ; **recommandation** : leurs kickoffs déclarent leur module.
- **Ne dépend pas de** : l'Epic 98 (livré), ni des Epics 92 et 95.
- **Les modules à venir** (budgets, récurrentes, baux, immobilisations…) s'inscrivent au registre en entrant dans Kesh (Q1) : la liste est évolutive.
- Relations d'issues GitHub à poser au kickoff (par le Project Lead, rattachement des issues à une release : décision du Project Lead).

## Ordre

1. 103-1 (story zéro), puis 103-2 ; les deux ouvrent la voie.
2. Déploiements 103-3, 103-4, 103-5, 103-6 : indépendants entre eux sauf les dépendances de modules (103-5 après 103-4) ; la 103-6 en dernier des gros.
3. 103-7 (API et MCP ; la TVA seulement si la PR #1997 est entrée), 103-8, puis 103-9 (verrou, après les déploiements : il lit le registre complet), 103-10 (garde transversale et recette de montée), puis 103-11.

**Le plan « si l'échéance ne tient pas » est retiré** (décision de Guy du 2026-12-11, Q8) : l'epic se réalise en un seul bloc, sans réduction par sortie de stories.

## Release visée

**v0.28.0, numéro provisoire jusqu'au tag** (décision de Guy du 2026-12-11, Q6), après l'entrée de l'Epic 91 ; migration, donc `b`. Le milestone de #1808 passe de « Plus tard » à celui de la release à l'entrée de l'epic dans la release (§ *Dérogation* : ses issues restent à « Plus tard » jusqu'alors) ; rattachement : décision du Project Lead.

## Décompte des issues (recompté depuis `gh` le 2026-12-11)

Commandes de CLAUDE.md, lecture seule : **806 issues ouvertes**, dont **301 bugs** (`bug` ou `known-failure`) et **2 P1** ouverts (#2050, #2045). Au tag v0.26.0 : 791 / 296 / 0 P1 (kickoff de l'Epic 101). Périmètre : toutes les issues ouvertes à l'instant de la commande, sans fermeture ni ouverture depuis. **Objectif de l'epic** : l'epic livre une fonctionnalité (#1808) ; il **ne fait pas monter le nombre de bugs** ; un objectif, non une barrière ; le compte du tag et l'écart s'écrivent à la PR de release et à la rétrospective. **Issues de l'epic** : #1808 seule à ce jour ; recherche `gh issue list --state all --search` sur « module », « masquer », « interrupteur » : aucun doublon ni issue déjà couverte. **Réservées par d'autres epics, non reprises** ; les **P3 et P4 peu coûteux** que l'epic peut intégrer (§ *Cadence*) se choisiront au démarrage, parmi les issues des modules touchés, sans règle métier changée.

## Décisions du Project Lead (2026-12-11)

Les huit questions du kickoff sont **closes** par les décisions de Guy du 2026-12-11. Elles font foi ; les tableaux et recommandations plus haut s'y conforment.

1. **Q1 — La liste des modules : close.** Les neuf modules du tableau, **liste évolutive** : chaque nouvelle fonctionnalité (budgets, récurrentes, baux, immobilisations…) s'inscrit au registre en entrant dans Kesh.
2. **Q2 — Les modules toujours actifs : close.** Toujours actifs comme proposé ; **Postes ouverts est toujours actif** ; la carte du tableau de bord d'un module éteint disparaît. **À la mise à jour, les modules déjà utilisés restent allumés.**
3. **Q3 — L'effet sur l'API et le MCP : close.** 403 `MODULE_DISABLED` (lecture comprise) ; outils MCP retirés de `tools/list` ; sauvegarde et export hors interrupteur ; annoncé ⚠️ aux notes de version ; `b`.
4. **Q4 — Les données vivantes : close**, en deux temps : (a) **avis avant d'éteindre**, rien ne s'efface ni ne se clôt seul ; (b) **le verrou** (§ *Le verrou des modules*), qui remplace pour ces modules la règle « jamais d'interdiction » du cadrage du 2026-11-30.
5. **Q5 — Le rôle Consultation : close.** Le réglage s'applique à tous les rôles ; Consultation lit `GET /api/v1/modules`, sans l'écran Modules.
6. **Q6 — La date et l'ordre : close.** Après l'Epic 91 ; **v0.28.0 provisoire** ; l'écran Modules est un **onglet des Paramètres**.
7. **Q7 — L'installation existante : close.** Tout allumé ; les profils ne s'appliquent qu'à une société neuve.
8. **Q8 — Dépassement de la borne : close.** **Grand epic par dérogation** (§ *Dérogation*) ; la borne de dix stories est levée ; la 103-8 (profils) reste.

## Le verrou des modules

Décision de Guy du 2026-12-11 (Q4). **Un module se verrouille dès qu'il porte une écriture comptabilisée** (non dès qu'on l'allume) et ne peut plus être désactivé ; le message : « Ce module ne peut plus être désactivé : des écritures en dépendent ». *Motif : éteindre un module dont des écritures dépendent fausserait la lecture des livres.*

| Module | Se verrouille dès… |
|---|---|
| **TVA** | une écriture comptabilisée portant de la TVA |
| **Devises** | un compte ou une écriture en monnaie étrangère |
| **Facturation clients** | une facture validée |
| **Fournisseurs et paiements** | une facture fournisseur validée |

**Ne se verrouillent pas** : Analytique, API et MCP, Banque et rapprochement, Plateformes de paiement, Rappels (ils s'éteignent toujours, après l'avis de la 103-2).

- **Pas de déverrouillage codé.** Le cas rare d'une annulation de toutes les écritures s'écrit au manuel, en une phrase ; il ne se code pas (§ *Les cas rares s'écrivent, ils ne se codent pas*).
- **Le refus est serveur** (code d'erreur constant, HTTP 409 proposé, à fixer à la fiche) : l'écran n'est qu'un reflet. La story 103-9 porte le drapeau `verrouillable` du registre et la requête « porte des écritures » de chaque module ; un module neuf déclare l'un et l'autre en s'inscrivant (Q1).
- **Définition de « écriture comptabilisée »** à fixer à la fiche 103-9 d'après le code (écriture validée du journal, hors brouillon), chaque module avec sa requête.

## Dérogation

**Grand epic par dérogation** (décision de Guy du 2026-12-11, § *Numérotation des versions*).

- **Raison.** Un Kesh où certains modules s'éteignent et d'autres non serait incohérent ; et un verrou manquant fausserait les livres. L'epic se réalise donc **en un seul bloc**, sans livraison partielle.
- **Releases estimées : deux environ.** L'epic **reste dans sa branche** `epic/103-modules-activables` **jusqu'à sa fin** ; **les releases partent sans lui**.
- **Il reprend `main` après chaque release** et rejoue ses gates (et l'E2E complet).
- **Ses issues restent au milestone « Plus tard »** jusqu'à la release qui l'accueille.
- **Sa migration ne se redate pas** : sqlx applique une migration plus ancienne arrivée après de plus récentes.
- **Équivalence du schéma à l'intégration** : une base montée dans l'ordre de `main`, une base montée dans l'ordre réel des releases, et le diff des deux schémas (`mariadb-dump --no-data`), qui doit être vide.
- **Revue du code d'intégration à l'entrée** (commits de fusion relus en diff combiné, interactions sans conflit de texte).
- **La borne de dix stories est levée** : onze stories ; la 103-8 (profils) reste. **Le plan « si l'échéance ne tient pas » est retiré.**

## Change Log

- **2026-12-11 (Sonnet 5.5)** — Décisions de Guy du 2026-12-11 intégrées : Q1 à Q8 closes ; section *Décisions du Project Lead* ; section *Le verrou des modules* (TVA, Devises, Facturation clients, Fournisseurs et paiements) et story **103-9-verrou-des-modules** ajoutée ; section *Dérogation* (grand epic, un seul bloc, deux releases environ) ; borne de dix stories levée (onze stories) ; plan « si l'échéance ne tient pas » retiré ; release v0.28.0 provisoire confirmée, écran Modules en onglet des Paramètres ; les modules déjà utilisés restent allumés à la mise à jour. Renumérotation : l'ancienne 103-9 (garde transversale et recette) devient 103-10, l'ancienne 103-10 (solde) devient 103-11 ; 103-1 à 103-8 inchangées.
- 2026-12-11 (Sonnet 5.5) — Kickoff rédigé, planification seulement.

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 103 : début » ; aucun courriel n'est envoyé par ce fichier.* **Périmètre et issues** : #1808. **Fichiers et modules** : ci-dessus. **Migration** : une, `company_modules` (table applicative de société), ordonnée après celles des Epics 70 et 80 et de la PR #1997 si elles entrent avant. **Release visée** : v0.28.0, provisoire (décision de Guy du 2026-12-11). **Dépendances** : Epics 91 et 100 ; PR #1997 pour la TVA. **À annoncer à l'agent du contributeur** : (a) l'Epic 103 ajoute un registre des modules ; les écrans, routes et outils de son module TVA devront s'y classer, sinon la garde de couverture rougit ; (b) une route de la TVA peut refuser avec `MODULE_DISABLED` quand l'Administrateur éteint le module ; (c) ses fichiers communs : `lib.rs`, `backup.rs`, les catalogues i18n, les pages `settings/vat*`, l'assistant de démarrage ; (d) le **verrou** : le module TVA se verrouille dès une écriture comptabilisée portant de la TVA et ne peut plus être désactivé (décision de Guy du 2026-12-11) ; sa requête « porte des écritures » est à accorder avec lui.
