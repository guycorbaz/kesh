# Epic 94 — Nettoyage d'issues simples

*Créé le 2026-12-05, à la demande de Guy « afin de diminuer le stock » ; triage fait en lecture seule le 2026-12-05 sur `origin/main` à `fd5834709` (v0.24.1).* Branche `epic/94-nettoyage-issues-simples`, partie de `origin/main`. Release visée : **v0.25.0 si l'epic est terminé à la coupure, sinon la release suivante** (numéro **provisoire** jusqu'au tag ; l'epic n'entre dans `main` que terminé). Sans migration, sans changement du contrat de l'API ; pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

C'est un **epic de nettoyage** (§ *Cadence* du `CLAUDE.md`) : issues sans risque, P3 et P4, regroupées par module, 10 à 15 par story. Aucune issue de comportement P1 ou P2 n'y entre.

## Décompte et objectif

- **Issues ouvertes à ce jour : 798** (`gh issue list --state open --limit 1000`), dont **292 bugs** (`bug` ou `known-failure`) et 2 P1, 75 P2, 364 P3, 357 P4 (certaines issues portent deux priorités ou aucune : recompter à la rétrospective).
- **Issues ouvertes au tag précédent (v0.24.1, 2026-12-05 05:48) : 790**, reconstituées depuis `createdAt` et `closedAt`.
- **Objectif au tag : 798 − 84 = 714 au plus** (86 issues au kickoff, puis #727 sortie de la 94-5, #1527 et #1777 sorties de l'epic le 2026-12-07 : 83 ; plus #1953, placée par Guy dans la v0.26.0 le 2026-12-08 : **84**), si les neuf stories (hors solde) closent toutes leurs issues ; un objectif, non une barrière. Les issues ouvertes que la release crée en cours de route (« on trace toujours ») s'ajoutent. **28 de ces 86 portent l'étiquette `bug`** (#960, #961, #1031, #1099, #1100, #1105, #1112, #1552, #1553, #1587, #1602, #1711, #1714 à #1717, #1719 à #1723, #1727, #1812, #1819, #1825, #1838, #1864, #1914) ; les 13 issues de la réserve intégrée ne portent pas `bug`, tous mineurs : le décompte des bugs passerait de 292 à 264 (engagement n° 1 de § *Priorités des défauts*).
- **Tri** : 721 issues P3 et P4 ouvertes ; 432 après retrait des fonctionnalités (`enhancement`) et des issues citées par un fichier d'epic ouvert ou réservé ; 71 retenues après les écarts ci-dessous, puis 13 issues de la réserve intégrées le 2026-12-05 (84). Chaque issue a été lue (`gh issue view`) ; les plus anciennes passent d'abord, puis ce qui touche l'usage réel (factures, rapports, écritures).

## Stories (neuf, plus la solde 94-9, plus la 94-10 : onze)

Bornes : huit à dix stories, solde comprise (décision du 2026-12-05) ; l'epic en compte neuf depuis la validation de la 94-1, qui a sorti #1864 vers la 94-8, et **dix depuis la scission de la 94-3 en 94-3 et 94-3b (validation P1, 2026-12-07)** : la borne est atteinte ; **la 94-10 (#1953) la dépasse** sur décision de Guy du 2026-12-08 (v0.26.0), dépassement déclaré : les stories non commencées sortent de l'epic si la date de la release l'exige. Les huit stories 94-1 à 94-8 (la solde 94-9 vient après) sont indépendantes, sauf les recoupements de fichiers déclarés plus bas ; la 94-2 dépend de l'état de l'Epic 92 (voir recoupements). Les stories minces ont été complétées le 2026-12-05 depuis la **réserve** (décision de Guy, voir *Décisions*) : la 94-6 reste à 7 issues, aucune issue de la réserve n'étant de son module.

| Story | Module | Issues | Nombre |
|---|---|---|---|
| 94-1-textes-et-presentation | frontend, `kesh-i18n` | #1552, #1553, #1587, #1594, #1727, #1812, #1819, #1825, #1838, #1858, #1914, #1894, #1896 | 13 |
| 94-2-ecran-rapports | frontend, page des Rapports | #1711, #1714, #1715, #1716, #1717, #1719, #1720, #1721, #1722, #1723, #1732, #1734 | 12 |
| 94-3-frontend-dette-composants | frontend, dette de code (téléchargement, montants, instants) | #438, #1031, #1518, #1554, #1742 | 5 |
| 94-3b-frontend-textes-et-avis | frontend, textes en dur, messages de montant, avis ; **attend les Epics 81 à 83** | #1202, #1531, #1776, #1778, #1779, #1790, #1829, #1928 | 8 |
| 94-4-tests-frontend-e2e | frontend, tests seulement | #1071, #1089, #1094, #1148, #1244, #1265, #1496, #1588, #1589, #1781, #1792, #1793 | 12 |
| 94-5-crates-dette-et-gardes | `kesh-api`, `kesh-db` | #571, #829, #1099, #1100, #1105, #1524, #1533, #1760, #1452, #1927 | 10 |
| 94-6-crates-tests-manquants | `kesh-api`, `kesh-db`, `kesh-report`, tests seulement | #1402, #1403, #1586, #1652, #1705, #1708, #1737 | 7 |
| 94-7-outillage-ci-scripts | `scripts/`, CI | #960, #961, #1055, #1112, #1146, #1471, #1500, #1547, #1556, #1599, #1601, #1602, #1710, #1457, #1506 | 15 |
| 94-8-exercice-en-double | `kesh-i18n`, `kesh-api` (replis, G9, tests), frontend (replis des messages d'exercice), manuel | #1864 | 1 |
| 94-9-solde-dette-epic | — | dette des stories de l'epic | plafond proposé : 4 issues, à fixer par le Project Lead |
| 94-10-soldes-separateur-milliers | frontend (`bank-accounts/format.ts`) | #1953 (P4, v0.26.0, retenue par Guy le 2026-12-08 ; touche aussi #1031) | 1 ; **onzième story, au-dessus de la borne de dix : dépassement déclaré (décision de Guy du 2026-12-08)** (fiche `94-10-soldes-separateur-milliers.md`) |

**Manuel** (règle du 2026-12-01) : chaque fiche porte une tâche « manuel ». Pour ces stories elle vérifie que le manuel décrit ce que fait l'écran après correction ; les 94-2 (comportement de l'adresse et de l'historique des Rapports), 94-1 (textes visibles) et 94-5/94-6 (aucune règle visible) en listent le résultat. Écriture au manuel : à partir de `main` après la 77-0, ou procédure « Reporter une branche » de l'Epic 77.

## Détail des stories

### 94-1-textes-et-presentation — 13 issues

*Module : Frontend (catalogues `kesh-i18n` des quatre locales, écrans, en-tête).* Textes, libellés et cosmétique d'écran. Dont 1727, 1812, 1819, 1838 (ex-78-5, sortie de l'Epic 78 le 2026-12-03).

**#1864 est sortie de la 94-1** (validation P1, 2026-12-05, en application de la décision de Guy du 2026-12-05 : plus de trente sites) : elle forme la 94-8. **#1928 entre dans la 94-1, sous condition** *(sortie de la 94-8 le 2026-12-08 : elle est traitée entière dans la 94-3b, avec les Epics 81 à 83)* : toutes les en-têtes des deux tableaux de lignes (`frontend/src/lib/components/invoices/InvoiceForm.svelte`, `invoices/[id]/+page.svelte`) passent en i18n, « Total HT » compris, quatre locales. `InvoiceForm.svelte` étant modifié par la 90-1 (Epic 90, pas encore dans `main`), cette partie attend l'entrée de l'Epic 90 dans `main` ; sinon elle passe à la 94-8, dans une tâche distincte. *Le 2026-12-05, au développement de la 94-1, l'Epic 90 n'était pas dans `main` : #1928 est passée en bloc à la 94-8 (fiche 94-1, D11). La 94-1 est close le 2026-12-06 avec treize issues, fusionnée dans la branche d'epic en `913af67d6`.* **#1927** (modèle d'e-mail du rappel de niveau 3, « mise en demeure ») n'entre **pas** : décision de produit à portée juridique, elle attend que Guy arrête le texte du modèle dans les quatre langues ; destination alors : la 94-5 (`kesh-db`), avec le manuel `facturation.tex:895` et `:933` et la coordination avec la 80-1a.

**Liste soumise à l'agent du contributeur** le 2026-12-05 : réponse « aucun recouvrement » ; #1594 (`features/paypal/paypal-labels.ts`, domaine de l'Epic 38) reste donc dans la 94-1.

| Issue | Prio | Titre |
|---|---|---|
| #1552 | P4 | Saisie d'une écriture : en-têtes « Crédit » et « Compte analytique » collés quand la colonne analytique est affichée |
| #1553 | P4 | Fiche d'une facture : les montants du pied sont décalés de 8 px vers la droite par rapport aux totaux de ligne |
| #1587 | P4 | L'en-tête saute au chargement : « Kesh » monte et le champ de recherche glisse quand le nom de la comptabilité arrive |
| #1594 | P4 | paypal-labels.ts : le commentaire annonce des clés paypal-failed-* qui n'existent plus |
| #1727 | P4 | Dialogues : texte d'accessibilité « Close » en anglais pour tous les dialogues |
| #1812 | P4 | Rapprochement manuel : le libellé de la contrepartie n'est relié à aucun champ (for orphelin) |
| #1819 | P4 | Libellé et valeur joints par un « : » écrit en dur : espace française en DE, IT et EN (21 sites) |
| #1825 | P4 | Plan comptable, archivage : le rôle « compte des frais de rappel » s'affiche brut (dunningFeeIncome) |
| #1838 | P4 | Menu : l'entrée des factures a pour repli « Facturer », le catalogue dit « Factures » |
| #1858 | P4 | Écran de sauvegarde : « toutes les sociétés » alors qu'une instance ne tient qu'une société |
| #1914 | P4 | Libellé « Les rappels automatiques de cette facture » : aucun rappel ne part seul |
| #1894 | P4 | Fiche d'un relevé importé : le statut « pending » des transactions n'est pas traduit |
| #1896 | P4 | Restauration : le champ de fichier s'affiche en anglais (« Choose File / No file chosen ») |
| #1928 | P4 | Fiche et formulaire de facture : la colonne « Total » porte le montant HT (en-têtes des lignes écrits en français en dur) ; **sous condition** : voir ci-dessous |

### 94-8-exercice-en-double — 1 issue

*Modules (sept, dérogation de Guy du 2026-12-08) : `kesh-i18n` (catalogue `fr-CH`), `kesh-api` (replis Rust de `errors.rs`, garde G9, tests), frontend (`features/fiscal-years`, page `settings/opening-balances`, `features/reconciliation`, `features/journal-entries`, `features/reports` : replis des messages), manuel.* #1864 : « l'exercice » suivi d'un nom qui commence par « Exercice » redouble le mot. Relevé recompté à la validation de la 94-8 (2026-12-08) : **24 clés** fr-CH, **8 replis Rust** (tenus par G9, dont un absent de sa table), **18 replis du frontend**, des assertions Rust, Vitest et Playwright, et deux citations du manuel (`ecritures-comptables.tex:337`, `rapports-comptables.tex:33`). Seul le français est touché : `nom_par_defaut` écrit « Exercice AAAA » en français. Règle de Guy (2026-12-08) : l'exercice se cite par son nom seul entre guillemets. **#1928 n'est plus de cette story** : elle est traitée entière dans la 94-3b. Fiche : `94-8-exercice-en-double.md`.

### 94-2-ecran-rapports — 12 issues

*Module : Frontend, page `reports/+page.svelte` et `features/reports/` (ex-78-4).* Défauts de l'écran des Rapports, tous dans un seul fichier, sans effet sur les comptes (ex-78-4, sortie de l'Epic 78 le 2026-12-03).

| Issue | Prio | Titre |
|---|---|---|
| #1711 | P3 | Rapports : une adresse du grand livre avec début après fin part au serveur |
| #1714 | P3 | Rapports : un lien partagé ne ramène pas à l'adresse demandée après la connexion |
| #1715 | P3 | Rapports groupés : un clic sur un onglet groupé interrompt le rechargement grisé d'un autre onglet |
| #1716 | P4 | Rapports : *Rapports* du menu, cliqué sur le Bilan affiché, ajoute une entrée d'historique |
| #1717 | P4 | Rapports : l'erreur d'un export paraît au-dessus d'un autre rapport |
| #1719 | P4 | Rapports : au rechargement du grand livre filtré ou de la balance âgée, l'ancien rapport disparaît |
| #1720 | P4 | Rapports : un appui sur un onglet relâché ailleurs ne charge rien, sans message |
| #1721 | P4 | Grand livre : période invalide non recalculée, et rien ne dit pourquoi rien ne charge |
| #1722 | P4 | Rapports, écran tactile : quitter les dates par un onglet charge deux rapports |
| #1723 | P4 | Rapports : un clic sur l'onglet pendant sa propre redemande garde une vue jamais affichée |
| #1732 | P3 | Rapports : écriture de l'adresse à la réponse, asynchrone, exposée à une navigation en cours |
| #1734 | P3 | Rapports : liste des onglets écrite deux fois, onglets groupés trois fois |

### 94-3-frontend-dette-composants — 5 issues (bloc A) et 94-3b-frontend-textes-et-avis — 8 issues (bloc B)

*Module : Frontend, `lib/shared`, `lib/features`, `lib/components`.* Dette de code frontend : copies à réunir, composants à déplacer, sans changer le rendu.

| Issue | Prio | Titre |
|---|---|---|
| #438 | P3 | [DETTE] Sept copies de la logique de téléchargement d'un fichier, dont trois au comportement différent |
| #1031 | P4 | formatChfExact n'est exact que sur Intl.NumberFormat v3 |
| #1518 | P3 | Duplication : Montants : sept enveloppes format*Total identiques, fallbacks divergents |
| #1554 | P3 | Dates : déménager le formateur d'instants de reports.api.ts vers lib/shared/utils/dates.ts |
| #1742 | P4 | Factures et avoirs : lecture du PDF en `Blob` écrite deux fois |

**94-3b-frontend-textes-et-avis** (scission du 2026-12-07) : **tout ce qui touche `InvoiceForm`, `VatPurchaseAssistant`, `JournalEntryForm`** y passe, et la story **attend l'entrée des Epics 81 à 83 (TVA, contributeur) dans `main`** ; ses issues sans recoupement (#1531, #1776, #1778, #1779, #1790) peuvent se développer d'abord. **#1928** (en-têtes des lignes de facture) l'a rejointe le 2026-12-08, sortie de la 94-8 : elle modifie `InvoiceForm` et `invoices/[id]`, et ne se résout pas par morceaux.

| Issue | Prio | Titre |
|---|---|---|
| #1202 | P4 | Messages de montant ambigu : réunir sur des clés communes ceux des 36-3, 36-3b et 36-2 |
| #1531 | P4 | Duplication : « Précédent / Suivant » en dur dans trois écrans |
| #1776 | P4 | Libellés français en dur dans le formulaire de profil bancaire (BankProfileForm) |
| #1778 | P4 | Libellés français en dur dans la fiche d'écriture (en-têtes du tableau des lignes) |
| #1779 | P4 | Libellés français en dur : contacts, lots de paiement, connexion (sites isolés) |
| #1790 | P4 | Infobulle « SMTP non configuré » dupliquée : l'envoi de facture emploie la clé partagée tooltip-smtp-not-configured |
| #1829 | P4 | SupplierInvoiceNotice : composant générique rangé chez les factures fournisseur, à déplacer vers shared |

**Sorties de l'Epic 94 (2026-12-07, validation P1 de la 94-3).** **#1527** (tableaux de rapport) : **à replanifier avec l'Epic 92 (rapports)** ; le plan de la 94-3 était faux pour trois vues sur neuf, et `VatReportView` recoupe les Epics 81 à 83. **#1777** (page Utilisateurs en quatre langues, environ cinquante chaînes) : story dédiée, décision de Guy. Leurs milestones passent à « Plus tard » par l'orchestrateur (aucune écriture `gh` ici).

### 94-4-tests-frontend-e2e — 12 issues

*Module : Frontend (Vitest) et `frontend/tests/e2e/` ; tests seulement.* Tests et gardes frontend manquants ; aucun code de production, sauf #1071 (un type, sans effet visible).

| Issue | Prio | Titre |
|---|---|---|
| #1071 | P4 | Page des comptes bancaires : retour silencieux si une saisie claire arrivait sans charge (branche inatteignable, à fermer par le type) |
| #1089 | P4 | Confirmation « déjà comptabilisée » : une case cochée ou décochée derrière la modale fausse son compte (jsdom seulement) |
| #1094 | P4 | Vitest 35-4 : double clic, Échap pendant l'envoi et failed[] partiel après « Rejeter quand même » — sûrs au code, non testés |
| #1148 | P4 | Tests frontend : aucune garde ne repère une assertion qui fige une sortie d'Intl au glyphe près |
| #1244 | P4 | Nom de la société : longueur maximale (70) recopiée côté écran sans garde de cohérence |
| #1265 | P4 | gap-label.test.ts : le test « en tête de libellé » ne couvre pas la logique de casse |
| #1496 | P4 | E2E invoice-validation-pdf : le badge « Brouillon » n'est pas asserté après un refus de capacité |
| #1588 | P3 | L'E2E « lecture de la société en échec » n'est pas prouvé sensible à un toast ou à une redirection |
| #1589 | P3 | company-identity.svelte.test.ts : le test « load() appelé depuis un $effect » n'attend pas la promesse de load() |
| #1781 | P4 | E2E rappels : toContainText('1') accepte « 10 » ou « 11 » comme nombre de factures cochées |
| #1792 | P4 | E2E project-reassignment.spec.ts:281 : toContainText('2') accepte tout nombre qui contient ce chiffre |
| #1793 | P4 | E2E homepage-charts.spec.ts:228 : toContainText('3') accepte tout nombre qui contient ce chiffre |

### 94-5-crates-dette-et-gardes — 10 issues

*Module : `kesh-api`, `kesh-db` (dette de code, gardes lexicales).* Copies à réunir et gardes de tests à rendre étanches ; aucun comportement visible changé.

| Issue | Prio | Titre |
|---|---|---|
| #571 | P3 | credit_notes.rs dérive deux fois les comptes de produit (revenue_ids / sites) |
| #829 | P3 | [DETTE] Trois copies de l'extracteur de corps JSON qui rend 400 VALIDATION_ERROR (DRY) |
| #1099 | P4 | Garde AC14 (constructions de InvoiceNotPdfReady) contournable par .map_err(AppError::InvoiceNotPdfReady) |
| #1100 | P4 | adresse_complete prend la partie en chaîne, avec un bras attrape-tout vers le client |
| #1105 | P3 | Date du jour « lue une fois, avant le rejeu » : aucune garde ne la tient |
| #1524 | P3 | Duplication : Révocation de clé : api_keys ≡ mcp_keys |
| #1533 | P4 | Factures fournisseurs : le code d'erreur d'un refus de doublon est apparié à sa variante deux fois (kesh-db et kesh-api) |
| #1760 | P3 | Tests : l'outil lexique masque du code de production après un #[cfg(test)] mod x; sans accolades |
| #1452 | P3 | Garde bank_account_closed_inventory : « ensure_open_in_tx( » reconnu comme jeton nu, sans le chemin bank_accounts:: |
| #1927 | P3 | Modèle d'e-mail du rappel de niveau 3 (« mise en demeure ») : **texte arrêté par Guy le 2026-12-05**, entrée dans la 94-5 |

**#727 est sortie de la 94-5** (validation P1, 2026-12-07, décision de l'orchestrateur : un balayeur commun et un inventaire d'une vingtaine de sites ne tiennent pas dans la story) : elle reste ouverte et prendra une **story à elle, à planifier** (aucun numéro, dans un epic de nettoyage ultérieur). Point de départ : le module partagé `kesh-db/tests/lexique` (que la 94-5 complète : item sans accolades, `br"…"`, `/* */` imbriqués) et un **inventaire clos parti du symptôme**, non de la liste de l'issue : tout `include_str!` d'un `.rs`, toute lecture d'un `.rs`, tout filtre `//` ou `take_while` sur `#[cfg(test)]`, dans `src` et dans `tests/`. Sites déjà relevés à la validation (à recompter) : `kesh-api/src/{util.rs (code), document_storage.rs, admin_backup/export.rs, routes/admin.rs, services/{ecritures,factures}.rs, routes/invoice_pdf_service.rs:1236, provider_env.rs:926, auto_backup.rs:1266 et :1297}` ; `kesh-db/src/{backup.rs, repositories/closing_checks.rs, repositories/journal_entries.rs:7608}` ; `kesh-core/src/bank_imports/manual_tests.rs` ; `kesh-report/src/{pdf.rs, vat_report.rs, journal_report.rs, income_statement.rs}` ; côté `tests/` : `date_du_jour_garde`, `arrondi_centime_garde`, `services_motif`, `prompts_amorcage`, `common/{manuel,source_assainie}`, `mcp_prompts_lexical`, `payment_batch_predicates_inventory`, `mcp_gardes_lexicales`, `dates_recues_garde`, `configuration_transmise`, `audit_route_registry`, `admin_pat_denied_e2e`. Piège connu : `code()` de `util.rs` **tronque** au premier `#[cfg(test)]` à accolades (des `fn` de test au milieu de `invoice_email.rs`, `post_restore.rs`, `auth/jwt.rs`, `journal_entries.rs`) : le balayeur doit **masquer chaque item**, non couper le fichier. La 94-5 déclare l'issue sortie ; le milestone d'#727 passe à « Plus tard » par l'orchestrateur.

**#1927** (texte fr, à recopier tel quel). Objet : « Dernier rappel — facture {invoiceNumber} ». Corps : « {salutation},\n\nLa facture {invoiceNumber} de {amount}, échue le {dueDate}, demeure impayée malgré nos rappels ({daysOverdue} jours de retard).\n\nNous vous prions de régler le montant dû de {totalDue} dans les dix jours.{feeNotice} Sans paiement de votre part, nous nous réservons d'entreprendre les démarches de recouvrement.\n\n{companyName} ». À traduire en de, it et en dans le même esprit, **sans « mise en demeure » ni procédure annoncée**. Le manuel dit comment adapter un modèle déjà copié dans les réglages (tâche « manuel » de la fiche 94-5). **Recoupement** : la 80-1a (branche `story/80-1a-fiche-de-bail`) a réécrit quatre phrases du manuel (`annexes.tex:48` et `:59`, `facturation.tex:906` et `:945`) ; la 94-5 reprend leurs textes et n'ajoute que le neuf. **La 80-1b devra tenir compte de #1927** : la fiche 80-1a (`:930` et suivantes) prévoit d'y écrire que le modèle du niveau 3 « emploie le mot » mise en demeure, ce qui est faux après la 94-5.

### 94-6-crates-tests-manquants — 7 issues

*Module : `kesh-api`, `kesh-db`, `kesh-report` ; tests seulement.* Tests Rust manquants ; aucun code de production.

| Issue | Prio | Titre |
|---|---|---|
| #1402 | P4 | configuration_transmise : features_du_paquet lit une liste vide pour un paquet du registre qui porte des features |
| #1403 | P4 | configuration_transmise : s_features_du_paquet ne fige ni un chemin contenant une parenthèse ni le paquet racine |
| #1586 | P3 | Aucun test Rust n'affirme que name vaut « Prénom Nom » pour une personne physique à l'assistant |
| #1652 | P3 | Tests : Confirmed et confirmNotDuplicate posés en bloc dans des utilitaires partagés, ils masqueront une collision future |
| #1705 | P4 | Tests de la garde `ACCOUNT_PARENT_BANK_LINKED` à compléter |
| #1708 | P4 | Réactivation d'un compte : l'ordre des refus documenté n'est pas testé |
| #1737 | P3 | Justificatifs : sondes négatives et « ne fige rien » incomplètes dans les tests |

### 94-7-outillage-ci-scripts — 15 issues

*Module : `scripts/`, `.github/workflows/`, `docker-compose.dev.yml`, `docs/ci.md`, `docs/testing.md`, `sprint-status.yaml`.* Outillage de release et de CI, scripts de recette ; aucun code de l'application.

| Issue | Prio | Titre |
|---|---|---|
| #960 | P4 | Outillage de release : limites de la recette de montée et du gate en mode CI |
| #961 | P4 | Filtre de CI : un cinquième job n'est pas contrôlé par la garde |
| #1055 | P3 | CI : passer les runners de ubuntu-24.04 (épinglé) à ubuntu-26.04 |
| #1112 | P3 | recette_montee_script : ports choisis par balayage depuis des valeurs fixes, échec quand deux suites tournent en même temps |
| #1146 | P3 | CI : node-version: 22 n'est pas épinglé — un test Vitest a rougi sur la seule différence d'ICU entre la CI et le poste |
| #1471 | P4 | Squash du schéma de test : en-tête différent selon le client mariadb qui le régénère |
| #1500 | P4 | shellcheck absent de la station et de la CI : les scripts de l'outillage ne sont pas analysés |
| #1547 | P3 | recette-montee.test.sh : un refus du script sous test arrête le test sous `set -e` avant son résumé (`D=$(grep -oE 'dossier .*$' …)`) |
| #1556 | P3 | recette-montee.test.sh : branche « phases 2 et 5 » du crochet non mutée, et S18 dépend de $D posé par S17a |
| #1599 | P3 | ci-mariadb-fork.sh : le message « Tirage refusé » n'est gardé par aucun test |
| #1601 | P3 | ci-mariadb-fork.test.sh : les assertions sur docker run se font par sous-chaîne et peuvent se tromper sans rougir |
| #1602 | P3 | ci-mariadb-fork.sh : docker pull sans délai maximal, un registre muet bloque le job au lieu de passer au miroir suivant |
| #1710 | P4 | sprint-status.yaml : la ligne epic-46 garde un ancien commentaire |
| #1457 | P3 | MariaDB de dev : l'historique d'annulation hors d'ibdata1, pour que le tmpfs ne se remplisse plus d'un gate à l'autre |
| #1506 | P3 | Recette de montée : l'appartenance aux listes de comparaison (tables, lectures d'API, PDF figés) n'est protégée par rien |

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 94 : début ».*

- **Périmètre et issues** : ci-dessus (84 issues ; neuf stories, une de solde et la 94-10).
- **Modules et fichiers touchés** :
  - 94-1 : `frontend/src/routes/(app)/+layout.svelte` (menu, #1838), `frontend/src/lib/components/ui/dialog/` (#1727), `frontend/src/lib/features/reconciliation/ManualMatchModal.svelte` (#1812), `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` (#1552), `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (#1553), `frontend/src/lib/features/paypal/paypal-labels.ts` (commentaire, #1594), plan comptable (#1825), écran de sauvegarde (#1858), catalogues `crates/kesh-i18n/locales/*/messages.ftl` (#1914, #1819), `frontend/src/lib/components/invoices/InvoiceForm.svelte` (#1928, sous condition), `frontend/src/lib/shared/components/AppBrand.svelte` (#1587), `frontend/src/routes/(app)/bank-import/[id]/+page.svelte` (#1894), `frontend/src/lib/features/admin-restore/AdminRestorePanel.svelte` (#1896), les onze fichiers de #1819 (dont `settings/email-templates/`, `settings/opening-balances/`, `supplier-invoices/`, `bank-accounts/+page.svelte`, `features/{homepage,reports,supplier-invoices}/`), `frontend/src/routes/(app)/reports/+page.svelte` (repli, AC-9), `frontend/src/routes/+layout.svelte` (`Toaster`, #1727), `crates/kesh-api/tests/textes_coherents.rs` (G18-ter, #1858) et les specs E2E `reconciliation-*` (#1894).
  - 94-8 : `crates/kesh-i18n/locales/fr-CH/messages.ftl` (#1864), `crates/kesh-api/src/errors.rs` (replis), `crates/kesh-api/tests/{textes_coherents,fiscal_years_e2e,journal_entry_reversal_e2e}.rs`, frontend : `routes/(app)/journal-entries/[id]/+page.svelte`, `routes/(app)/settings/{fiscal-years,opening-balances}/+page.svelte`, `features/reconciliation/CancelReconciliationDialog.svelte`, `features/fiscal-years/FiscalYearChecks.svelte` (recoupe la 95-1, hunk `:82`, sans conflit), `features/journal-entries/blocker-messages.ts`, `features/reports/ReportPeriodHeading.svelte`, une garde Vitest neuve de `lib/shared/`, leurs tests et quatre specs Playwright, `docs/manual/fr/chapitres/utilisateur/{ecritures-comptables,rapports-comptables}.tex`. **Recoupe la 94-3b** : `routes/(app)/journal-entries/[id]/+page.svelte` est commun (94-3b : `:730-735` et `:789`, les en-têtes et le « Total » ; 94-8 : `:841`, un repli), zones disjointes, le second arrivé résout (validation P2 de la 94-8, 2026-12-08).
  - 94-2 : `frontend/src/routes/(app)/reports/+page.svelte`, `frontend/src/lib/features/reports/` (`reports-url.ts`, `reports.api.ts`), tests Vitest et specs `reports-*`.
  - 94-3 : `frontend/src/lib/features/{reports,export,admin-backup,imported-supplier-invoices,invoices,credit-notes,payment-batches,supplier-invoices,products,open-items,bank-accounts,mcp-sends}`, `frontend/src/lib/shared/utils/{download,swiss-date,amount-format}.ts`, pages `invoices/[id]`, `invoices/due-dates`, `credit-notes/[id]`, `audit-log`, `settings/api-keys` ; aucun catalogue.
  - 94-3b : `frontend/src/lib/shared/components/WarningNotice.svelte` (ex-`SupplierInvoiceNotice`), `InvoiceForm.svelte`, `VatPurchaseAssistant.svelte`, `JournalEntryForm.svelte`, `SupplierInvoiceForm.svelte`, `TransactionSplitModal.svelte`, `BankProfileForm.svelte`, pages `contacts`, `users` (deux lignes), `journal-entries/[id]`, `invoices/[id]`, catalogues des quatre locales ; **recoupe les Epics 81 à 83**. ; **#1928** (`InvoiceForm.svelte`, `invoices/[id]/+page.svelte`, `facturation.tex`).
  - 94-4 : `ReconciliationProposals.test.ts`, `gap-label.test.ts`, `company-identity.svelte.test.ts`, `frontend/tests/e2e/{invoice-validation-pdf,company-name-header}.spec.ts`, page `settings` (#1244), page `bank-accounts` (#1071, un type). **Recoupement avec la 91-1a1** (Epic 91, contrôle du 2026-12-06) : la 91-1a1 démantèle `settings/+page.svelte` en onglets ; #1244 (`settings/+page.svelte:356`) **se relit après la 91-1a1**, et `company-name-header.spec.ts` est commun aux deux.
  - 94-5 : `crates/kesh-api/src/{extractors.rs,routes/{test_endpoints,reconciliation,provider_accept,invoice_pdf_service}.rs}`, `crates/kesh-db/src/entities/email_template_defaults.rs`, `crates/kesh-db/src/repositories/{credit_notes,api_keys,mcp_keys,supplier_invoices,company_dunning_settings}.rs`, `crates/kesh-db/tests/lexique/mod.rs` et ses cinq gardes, les trois `.tex` du manuel (`facturation`, `annexes`, `premier-demarrage`), `crates/kesh-db/src/errors.rs` et `crates/kesh-api/src/errors.rs` (#1533), gardes de `crates/kesh-api/tests/` (`textes_coherents.rs`, `date_du_jour_garde.rs`) et `crates/kesh-db/tests/cancellation_dating_today_lexical.rs`.
  - 94-6 : `crates/kesh-api/tests/{configuration_transmise,onboarding…}.rs`, `crates/kesh-db/tests/`, `crates/kesh-report/tests/{documents,general_ledger}.rs`.
  - 94-7 : `scripts/` (recette de montée, `ci-mariadb-fork.sh` et ses tests), `.github/workflows/ci.yml` (`release.yml` et `codeql.yml` ne changent pas : le reste de #1055 part dans une issue neuve), `docs/ci.md`, `docs/testing.md`, `_bmad-output/implementation-artifacts/sprint-status.yaml` (#1710), `scripts/regen-test-schema.sh` (#1471 ; le schéma de test versionné ne change pas).
- **Migration** : aucune attendue ni admise. **Contrat de l'API** : aucun changement.
- **Release visée** : v0.25.0 si l'epic est terminé à la coupure, sinon la suivante. Ce qui ne tient pas sort vers l'epic de nettoyage suivant, en commençant par la 94-7, puis la 94-6.
- **Dépendances** : aucune entre ses stories. Voir les recoupements.
- **Recoupements de fichiers** (contrôle du 2026-12-05) :
  - **Epic 91** (v0.25.0, nettoyage et menu) : catalogues i18n (chaque epic dans son bloc, un conflit se résout en gardant les deux côtés) ; la 91-2 touche `AccountAutocomplete.svelte`, que `ManualMatchModal.svelte` (#1812) emploie, sans modifier la même ligne ; la 91-1a crée un composant d'onglets et migre `email-templates` : **#1532 (trois barres d'onglets à migrer) est donc écartée**, elle revient après la 91-1a.
  - **Epic 90 et Epic 95** : la 90-4 (page `invoices/[id]`, repli de textes) est passée à l'Epic 95 sous le nom **95-2** (v0.26.0, décision de Guy du 2026-12-05) ; l'Epic 94 visant la v0.25.0, **la 94-1 passe d'abord et la 95-2 résout, en second arrivé**, sur les lignes où #1553 (marge du pied) et #1742 (94-3, lecture du PDF) écrivent aussi. La 90-1 touche la page `invoices` (liste) et `InvoiceForm.svelte` : aucune issue retenue n'y écrit, sauf #1928 (94-1 sous condition de l'entrée de l'Epic 90 dans `main`, puis 94-8, puis **94-3b** depuis le 2026-12-08).
  - **94-1 et 94-4** : #1588 (94-4) réécrit le test « lecture de la société en échec » de `company-name-header.spec.ts`, que D3 de la 94-1 (`AppBrand`) touche dans ce même cas ; ordre : la 94-1 d'abord, la 94-4 relit la spec après. **94-1 et 94-3** : `invoices/[id]` est touchée par #1553 (94-1) et #1742 (94-3) ; la 94-3 relit après la 94-1.
  - **94-1 et 94-2** : `frontend/src/routes/(app)/reports/+page.svelte:1140` (repli de `reports-trial-balance`, « Balance » contre « Balance des comptes ») est corrigé par la 94-1 (AC-9, test de repli sans exception) ; la 94-2 relit ce fichier après la 94-1.
  - **Epic 91 (même release v0.25.0)** : la 91-1a déménage `settings/email-templates/` où #1819 (94-1) écrit, et touche `+layout.svelte` où écrit #1838 ; la 91-1b réécrit le reste du menu ; la 91-2 touche la page `bank-accounts` où écrit #1819.  **Epic 70 et 89-4** touchent aussi `InvoiceForm.svelte` (#1928). Le second arrivé résout.
  - **Epic 89** : la 89-4 (`InvoiceForm`) et la 89-5 (`bank-accounts`) : #1071 touche la page `bank-accounts` (un type, ligne différente de la 89-5).
  - **Epic 92** (v0.26.0, rapports sur deux exercices et comparaison) : **forte proximité avec la 94-2**, qui corrige la même page `reports/+page.svelte`. Si l'Epic 92 doit entrer avant, la 94-2 attend son entrée dans `main` ; sinon la 92 reprend `main` et résout. À arbitrer par le Project Lead. **#1738 et #1741 (coût de `hasDocuments`, côté serveur) sont écartées pour la même raison.**
  - **Epic 93** : `Cargo.lock`, CI : la 94-7 touche `.github/workflows/ci.yml` (#1146, #1055) ; l'Epic 93 touche les dépendances, non les workflows ; **#1698 et #1699 (versions d'actions) sont laissées à l'Epic 93.**
  - **Epic 77** (manuels) : aucune issue retenue n'écrit au manuel ; la tâche « manuel » des fiches passe par la 77-0.
  - **Epics TVA 81 à 88, 74, 55, 56 (contributeur)** : aucune issue retenue ne touche les codes TVA, les réglages TVA ni les lignes d'écriture ; **sont écartées par prudence #1654 (assistant TVA de la saisie d'écriture), #1651 (saisie d'écriture, projets par ligne), #1692, #1764 et #1765 (TVA)**. Les catalogues i18n et `sprint-status.yaml` sont communs : un bloc par epic.
  - **Prestataires PayPal, Wise, Stripe (Epics 38 à 40, contributeur)** : une cinquantaine d'issues P3 et P4 de ce domaine (#1470 à #1482, #1537, #1541 à #1543, #1546, #1564 à #1577, #1611 à #1633, #1661, #1673, #1851 et voisines) **ne sont pas retenues** ; à soumettre à l'agent du contributeur : veut-il les traiter dans ses epics, ou nous les confie-t-il en un lot de tests (#1574 à #1577, #1572, #1573, #1478, #1479, #1628) ?
- **Issues peu coûteuses des modules touchés** : c'est l'objet même de l'epic.
- **Story de solde** : 94-9, plafond proposé de 4 issues, à fixer par le Project Lead.

## Écartées au tri

- **Citées par un epic ouvert ou réservé** : les Epics 37 à 40, 46, 47, 55, 56, 68, 70, 72, 74, 77, 79, 80, 89, 90, 91 (91-2, 91-4, 91-5, 91-3 sortie), 92, 93 (184 numéros relevés dans leurs fichiers).
- **Au milestone « Plus tard » ou v0.26.0** (rangées par le Project Lead ; même règle que l'Epic 91) : voir la réserve.
- **Fonctionnalités et demandes de changement** (`enhancement`, 227 issues).
- **Défauts de comportement** de priorité P3 (une issue par story, § *Cadence*) : #934 à #936, #939, #950, #954, #987, #1002, #1004, #1007, #1009, #1018, #1033, #1038, #1041, #1058, #1190, #1218, #1222, #1223, #1344, #1358 à #1361, #1367 à #1370, #1380, #1443, #1465, #1590, #1591, #1759, #1811, #1813, #1834, #1835, #1842, #1878 à #1882, #1888 à #1890, #1893 et leurs semblables.
- **Duplications avec règle métier** (#1512 normalisation d'IBAN, #1514 enums miroirs, #1523 requêtes de rapport, #1529 arrondi au centime, #1513 appels directs avec comportement divergent, #1519 rendu des montants, #1515 à #1517) : risque de changer un total ou un appariement, à écrire en stories de correction.
- **Lots de LOW anciens** qui mêlent comportement et texte (#738, #765 à #794, #875, #892, #893, #919 à #923) : à scinder d'abord.
- **Promesses fausses de la documentation** (#1909, #1910, #1915 à #1919, #1921 et leurs semblables) : traitées hors issue (décision du 2026-12-05).
- **Dépendances et dates de 2027** : #1125, #1698, #1699, #1904, #1905, #790, #791 (Epic 93) ; tests sous horloge décalée #1208 à #1210.
- **Outillage hors dépôt** (`kesh-gate-logs/`) : #1502, #1503, #1504 ne se corrigent pas au dépôt.
- **Écartées après lecture** : #549 (58 copies de `forge_jwt` : un chantier, non un lot), #1670 (le filtre de CI n'exempte que `_bmad-output/` ; l'extension à `CLAUDE.md` demande l'accord du Project Lead et un cycle de CI).

## Réserve

**Intégrée le 2026-12-05** (décision de Guy, voir *Décisions*) : 13 issues rattachées aux stories (#1894 et #1896 à la 94-1 ; #1776 à #1779 et #1790 à la 94-3 ; #1781, #1792 et #1793 à la 94-4 ; #1452 à la 94-5 ; #1457 et #1506 à la 94-7), relues une à une (P3 ou P4, ni règle métier, ni migration, ni API, aucun epic ouvert ou réservé ne les porte). Les issues de la réserve ont leur milestone changé en v0.25.0 par l'orchestrateur, avec toutes celles de l'epic.

**Restent en réserve** :

- #1086 (espaces insécables autour des « » : environ 6 000 lignes de replis, sortie de la 58-4 comme « story à part » ; cité par l'Epic 65, prêt) ;
- #1132 (`pieges.rs` passe `None` à `mark_emailed`, qui prend déjà un `user_id` : le constat est à relire avant toute prise en charge ; cité par l'Epic 36, clos) ;
- #1446 et #1447 (reprise d'une migration interrompue, refus d'une sauvegarde par la version d'avant : étapes de recette de release, plus larges que le lot de la 94-7, qui atteint 15 issues) ;
- PDF et QR-facture (#1423, #1429, #1411, #1420, #1422, #1427, #1428, #1234) : un groupe de huit, qui ne fait pas une story à lui seul ; à garder pour l'epic de nettoyage suivant.

La **94-6** reste à 7 issues : aucune issue de la réserve ne relève de ses modules (tests Rust seulement).

## Décisions

- Guy, 2026-12-05 : réserve intégrée, issues au milestone v0.25.0.

## Issues déjà corrigées, à fermer (preuve à l'appui)

**Aucune n'est établie à ce jour.** Les 71 issues retenues ont toutes été lues ; le symptôme de la moitié environ (celles dont le texte se greppe : #438, #727, #829, #1099, #1100, #1146, #1500, #1531, #1547, #1553, #1594, #1727, #1812, #1838, #1858, #1914, #1244, #1071, #1554, #1829, #1710…) a été retrouvé au code de `origin/main`. Pour les autres (tests manquants, défauts d'écran des Rapports), la présence se vérifie à l'écriture de la fiche (étape 0) ; une issue trouvée corrigée alors se ferme avec sa preuve. Deux fausses pistes écartées : #1670 (le filtre `ci-seuls-artefacts.sh` n'exempte toujours que `_bmad-output/`) et #1710 (le reste « ancien commentaire » de la ligne `epic-46` est encore dans `sprint-status.yaml` : l'issue reste valable). **À contrôler par la campagne de vérification** : #1105 (`date_du_jour_garde.rs` couvre quatre familles, aucune ne vise l'appel de `aujourd_hui()` dans la fermeture de `retry_on_deadlock`, à confirmer à la fiche) et #1244 (l'écran de la société recopie encore `NAME_MAX = 70` à `settings/+page.svelte:356`, valable).

## Story de solde

94-9 : la dette des stories de l'epic, plafonnée à 4 issues (proposition), fixée par le Project Lead au kickoff.

Dette déjà connue, à reprendre à la 94-9 :
- **Garde `sr-only` (venue de la 94-1, D2, #1727)** : étendre `i18n-libelle-en-dur.test.ts` à `<span class="sr-only">…</span>`, pour qu'un libellé caché aux yeux mais lu par les lecteurs d'écran ne reste pas en dur. Non faite à la 94-1 : elle ne tenait pas en une ligne de test. Pas d'issue ouverte ; la dette vit ici.
