# Story 71-2a : Frontend — coque traduite, titres d'onglet, aperçu de numérotation, jointure des rappels (#1788, #1585, #1196, #1108)

Status: drafted

<!-- Fille de `71-2-textes-titres-champs-frontend.md` (découpée le 2026-12-01 : six modules, signal de splitting préventif V3/D6, la 71-2 reste dans la release du 2026-12-04 par décision du Project Lead du 2026-12-01). Épic : `planning-artifacts/epic-71-corrections-0204.md`. Clé `sprint-status.yaml` : `71-2a-textes-titres-coque`. Sœur : `71-2b-champs-coupes-montants.md` (#1337, #1338, #1339, #1020). Les décisions, critères, constats relus et remédiations de la validation P1 de la mère qui concernent ces quatre issues sont repris ici à l'identique ; le texte intégral de la validation reste dans la fiche mère. Fiche mère rédigée le 2026-11-30 (Sonnet 5.5), workflow `bmad-create-story`. Worktree `/home/gcorbaz/devel/kesh-71-2-textes-frontend`, branche `story/71-2-textes-frontend`, partie de `epic/71-corrections-0204`. Release visée : vendredi 2026-12-04. -->

**Aucune migration, aucune règle métier changée, aucun changement d'API** : frontend et catalogues i18n seuls ; aucune route du serveur ne bouge. Issues P4 toutes les quatre.

**Modules touchés en code de production : cinq** (règle des cinq atteinte, non dépassée) : la coque `routes/(app)/+layout.svelte` ; `settings` (aperçu de numérotation, trois titres) ; `reminders` ; `bank-import` (trois titres) ; `admin/mcp` (cinq titres). Les catalogues des quatre locales portent les clés neuves (comptés à part, comme à la mère).

## Story

En tant qu'utilisateur qui travaille en allemand, en italien ou en anglais, je veux une coque d'application, des titres d'onglet et des rapports de rappel dans ma langue et un aperçu de numérotation qui montre l'année courante, afin de ne plus lire de français au milieu de mon écran.

## Ce qui se lit au code (`6b05e703b`)

Les quatre défauts existent ; aucun n'est déjà corrigé. Les numéros de ligne des issues ont bougé : ceux ci-dessous sont relus.

### #1788 — la coque garde cinq textes français

`frontend/src/routes/(app)/+layout.svelte` : `{authState.currentUser?.role ?? 'Utilisateur'}` (`:338`, rôle brut `Admin`, `Comptable` ou `Consultation`, ces trois valeurs étant celles de `users/+page.svelte:16`), `<DropdownMenu.Label>Langue</DropdownMenu.Label>` (`:346`), `Mode : {…}` (`:357`, dont `mode-guided-label` et `mode-expert-label` sont déjà traduits), `Se déconnecter` (`:371`). Le test `layout-i18n.test.ts:6-8` déclare l'angle mort (« #1788 ») ; il est à lever. `layout-search-placeholder` (`messages.ftl:196`) montre le patron.

### #1585 — onze pages sans `<title>`

Relu : `grep -c '<title'` rend 0 pour chacune des onze pages `bank-import/profiles/{+page,[id]/+page,new/+page}.svelte`, `admin/mcp/{+page,sends/+page,sends/[id]/+page,prompts/+page,prompts/[id]/+page}.svelte`, `settings/{exchange-rates,dunning,vat-rates}/+page.svelte`, et aucun composant qu'elles emploient (`BankProfileList`, `BankProfileForm`, `McpServerPanel`, `McpSendsList`, `McpPromptDetail`, `ExchangeRatesScreen`) n'en porte (`grep -ln "<title" lib/features/{bank-import,mcp-*,exchange-rates}` : vide). **Toutes les clés nécessaires existent déjà** dans les quatre catalogues (aucune clé neuve pour les titres) : `bank-import-profile-labels-page-title` (`messages.ftl:1625`), `-new` (`:1626`), `-edit` (`:1627`) ; `nav-admin-mcp` (`:4080`) ; `mcp-sends-title` (`:2533`), `mcp-sends-detail-title` (`:2551`, argument `{ $id }`) ; `mcp-prompts-title` (`:2585`) ; `exchange-rates-title` (`:4314`) ; `dunning-title` et `vat-rates-title` (déjà employées par le `<h1>` des deux pages, `dunning/+page.svelte:216`, `vat-rates/+page.svelte:266`). Patron : `<svelte:head><title>{i18nMsg(…)} — Kesh</title></svelte:head>` (`contacts/+page.svelte:697`) ; `tab-title.ts` décore le nom de la comptabilité et retire la marque.

### #1196 — l'aperçu de numérotation fige 2026

`settings/invoicing/+page.svelte:215` (`previewInvoiceNumber(format, 2026, '2026', 1)`), `:229` (avoirs, même forme), `:236` (fournisseur, `'', 1`). `previewInvoiceNumber(template, year, fyName, seq)` est pure (`lib/features/invoices/invoice-number-format.ts:51`). `todayInZurich()` existe (`lib/shared/utils/local-date.ts:37`). Le test E2E `frontend/tests/e2e/supplier-internal-number.spec.ts:241` attend `KF-2026-0001`.

### #1108 — jointure « : » en dur du rapport de rappels

`lib/features/reminders/reminder-error-label.ts:61-66` : `` `${libelle} : ${message.trim()}` `` ; la limite est déclarée en doc-comment (`:52-55`). **Moitié de l'issue sortie** (voir D3) : la ligne qui mêle deux langues demande que le serveur rende sa phrase dans la langue de l'utilisateur, soit un changement de contrat de l'API : hors story.

## Décisions

- **D1 (#1788).** Clés du domaine `layout-` : `layout-user-fallback`, `layout-language-label`, `layout-mode-label` (`Mode : { $mode }`, avec l'espace insécable devant « : » en fr seulement), `layout-logout`, `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation`. Le rôle passe par **trois appels littéraux** (un `if` sur la valeur), non par une clé composée : les gardes i18n lisent des clés littérales. Une valeur de rôle inconnue s'affiche brute. Les libellés des rôles ne changent pas ailleurs (liste des utilisateurs : angle mort D5).
- **D2 (#1196).** L'année de l'aperçu est celle de `todayInZurich()` ; `fyName` reçoit la même année (chaîne). Les numéros réellement attribués portent l'année de début de l'exercice : l'aperçu reste un **exemple** (libellé « Aperçu », `settings-invoicing-format-preview`, `messages.ftl:757`) ; rien à ajouter à l'écran. Le test E2E suit : `KF-${année}-0001`, l'année tirée de `todayInZurich()` (helper de `tests/e2e/helpers/dates.ts`).
- **D3 (#1108).** Une clé de gabarit `reminders-error-pdf-with-message` (`{ $label } : { $message }` ; fr avec espace insécable avant « : », de, it et en sans). `reminderFailureText` l'emploie ; la limite du doc-comment est réécrite (la jointure est résolue, la langue du message reste celle du serveur). **L'issue se ferme sur la jointure** ; la moitié « phrase du serveur dans la langue de l'utilisateur » est reportée en une issue neuve, à ouvrir par l'orchestrateur à la clôture (« une issue par problème », sans mot-clé de fermeture dans le commit).
- **D5. Angles morts assumés, sans issue neuve (déjà couverts ou hors règle) :** rôles bruts de `users/+page.svelte` ; `Langue` reste un menu non fonctionnel (« Story 2.1 », commentaire `:345`). *(Le troisième angle mort de la mère, les textes serveur en français des refus de profil et de règle, va à la 71-2b.)*
- **D6. Signal de splitting préventif.** Déclaré au Project Lead par la mère (six modules plus les catalogues) ; **résolu par le découpage** du 2026-12-01 : cette fille touche cinq modules, la 71-2b trois. #1232 (formulaire de facture) a déjà été sorti vers la 71-4. Aucun cycle de dépendances entre les deux filles : elles ne partagent aucun fichier (`settings/` et `bank-import/` sont touchés par les deux, mais en des fichiers distincts : ici `settings/invoicing`, `dunning`, `vat-rates`, `exchange-rates` et les trois pages de profils ; là `settings/projects` et `BankProfileForm.svelte`).

## Critères d'acceptation

- **AC1 (#1788).** En de-CH, it-CH et en-CH, l'en-tête de la coque et le menu utilisateur n'ont plus aucun des cinq textes français ; le rôle s'affiche dans la langue de l'interface ; en fr-CH rien ne change de texte.
- **AC2 (#1585).** Chacune des onze pages pose un `<title>` propre, par la clé existante du tableau ; sur un chargement direct l'onglet n'affiche plus « Kesh » seul, et après navigation il ne garde plus le titre de la page précédente.
- **AC3 (#1196).** Les trois aperçus montrent l'année du jour de Zurich ; au 2027-01-01 ils montrent 2027.
- **AC4 (#1108).** La ligne d'un refus `INVOICE_NOT_PDF_READY` joint libellé et message par le gabarit de la langue de l'interface ; les autres codes sont inchangés.
- **AC7.** Les quatre catalogues portent chaque clé neuve (G9 : le repli de chaque `i18nMsg` égale le catalogue fr-CH) ; `sitesTotal` de `i18n-keys.test.ts` est recompté depuis la source avec son périmètre ; aucun fichier de migration, de route ou de crate Rust n'est touché. *(Numérotation de la mère conservée : les AC5 et AC6 sont à la 71-2b.)*
- **AC8.** Le manuel est contrôlé contre le code (voir Tâches 5).

## Tests à écrire, et la preuve du rouge

Chaque test se montre **rouge sur `6b05e703b`** avant le correctif (rapport au Dev Agent Record). Numérotation de la mère conservée (les tests 5 et 6 sont à la 71-2b).

1. `routes/(app)/layout-i18n.test.ts` (mock `i18nMsg` marqué `⟦clé⟧`, rôle `Consultation`) : le menu ouvert porte `⟦layout-language-label⟧`, `⟦layout-logout⟧`, `⟦layout-role-consultation⟧`, `⟦layout-mode-label …⟧` (administrateur) ; le commentaire d'angle mort (`:6-8`) est retiré.
2. Un test par page de titre, ou un seul test d'inventaire clos (`routes/(app)/titres-d-onglet.test.ts`) : lit le texte des onze pages et exige `<svelte:head>` et `<title` ; il liste **les pages sans `<title>` qui doivent encore en avoir un par un composant** (`admin/backup`, `admin/restore` et les deux pages de prestataires de paiement sous `reconciliation/`, relevées par l'issue) pour que l'inventaire des sites non résolus soit clos, chaque exception nommée.
3. `invoice-number-format.test.ts` ou un test de la page de réglages sous `pinClock` (`lib/shared/utils/pin-clock.test-helper.ts`) à 2027-01-01 : l'aperçu contient `2027`.
4. `reminder-error-label.test.ts` : la jointure par la clé du gabarit, fr (espace insécable) et de, it, en (sans) ; mêmes cas limites (message vide, non chaîne, autre code).

**Tests existants que la story fait changer (relevés à la validation P1, à adapter dans le même commit)** : `frontend/tests/e2e/supplier-internal-number.spec.ts:241` ; `layout-i18n.test.ts`. *(Les autres tests existants de la mère, montants de la réconciliation, sont à la 71-2b.)*

## Tâches

1. [ ] Branche déjà posée ; tests rouges (1 à 4) commités avec la preuve du rouge.
2. [ ] #1788 : clés `layout-*` dans les quatre catalogues (bloc de l'Epic 71, en queue de fichier), `+layout.svelte` (cinq sites), retrait de l'angle mort du test.
3. [ ] #1585 : onze `<svelte:head><title>` par les clés existantes ; le titre de `[id]` du profil se choisit par `-new`/`-edit` selon la page, celui de `sends/[id]` par `mcp-sends-detail-title` et l'identifiant de la route.
4. [ ] #1196 : trois appels de `previewInvoiceNumber` et le test E2E `supplier-internal-number.spec.ts:241` (non rejoué ici : l'E2E tourne une fois par story, au gate de clôture).
5. [ ] #1108 : clé de gabarit, `reminderFailureText`, doc-comment.
6. [ ] **Manuel contre le code** (PDF aplati : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`, puis `grep -F`) : relevés à la fiche : « Se déconnecter » et rôle du menu (`user-manual.tex:131`, « il affiche votre rôle » : à compléter « dans la langue de l'interface »), titre d'onglet (`:159`), reste à relire pour l'aperçu de la numérotation (administration). Mettre à jour le `.tex` FR et ses jumeaux DE, IT, EN **s'ils existent** (à la 71-1 : `docs/manual/{de,en,it}/` ne portent qu'un `README.md`, à contrôler) ; aucun PDF commité (règle des fichiers communs).
7. [ ] `sitesTotal` recompté ; propagation : `grep -rnF` des cinq textes français, de `2026` dans `settings/invoicing`.
8. [ ] Recette visuelle, gates (ci-dessous).

## Gates

Gate ciblé en cours de boucle : `cd frontend && npm run check && npm run lint-i18n-ownership && npx vitest run <fichiers touchés>` ; `cargo test -p kesh-api --test textes_coherents` (G9, G26) si un `.ftl` bouge. Gate complet (Rust, Vitest, `npm run build`) et **E2E complet** à la clôture, au dernier commit de code ; base remise à zéro avant. Aucun nom de logiciel ni d'entreprise tiers dans les fichiers (G26). Commits : `refs #1788`, `#1585`, `#1196`, `#1108`, sans mot-clé de fermeture.

## Recette visuelle

Captures de chaque état touché, thème clair, base de démonstration, hors dépôt : `kesh-gate-logs/71-2a/captures/` — menu utilisateur ouvert en de, it, en (Administrateur, puis Consultation) ; relevé de `document.title` des onze pages (tableau texte) ; réglages de facturation avec l'aperçu de l'année ; rapport d'un lot de rappels avec un PDF refusé, en fr et en de.

## Note de version

*Coque, titres d'onglet et rapports de rappels traduits ; aperçu de numérotation à l'année courante.*

## Dev Notes

- Aucune migration, aucune route, aucun crate Rust ; nouveau bloc de clés en queue des quatre `messages.ftl` (« chaque epic dans son bloc »).
- Dépendances : aucune avec 71-1, 71-3, 71-4 ni 71-2b.
- Pas de CHANGELOG ici ; aucun PDF des manuels commité.

## Validation P1 (reprise de la mère, Sonnet 5.5, 2026-11-30)

Passe P1 de la mère (complète, première passe) : trois MEDIUM et un LOW, tous remédiés ou déclarés. Reprise ici : **V3** (six modules : résolu par ce découpage, cinq modules) et **V4** (LOW : espace insécable devant « : » prescrite pour it ; corrigé, fr seul, en D1, D3 et test 4) ; **V2** pour sa part qui concerne cette fille (`supplier-internal-number.spec.ts:241` et `layout-i18n.test.ts` listés). **V1** (décompte « onze champs ») est à la 71-2b. Tous les axes exercés et non exercés de la mère valent ici pour les quatre issues : réalité de chaque symptôme au code ; issue déjà corrigée (aucune) ; règle métier, migration, API cachées ; présence des clés citées en fr, de, it, en (clés existantes des titres vérifiées dans les quatre catalogues) ; tests existants cassés ; décomptes (onze pages) ; manuel FR contre le code (relevés en tâche 6). Non exercés : manuels DE, IT, EN ; exécution ; rendu réel des onglets ; `grep` exhaustif des specs E2E sur chaque texte.

Comme la P1 de la mère a rendu des MEDIUM, la règle d'itération des revues veut une passe de plus : **la P2 (Opus, contexte frais) de cette fille est due** avant le développement.

## Change Log

- 2026-12-01 : fiche créée par découpage de la 71-2 (quatre issues, cinq modules). Contenu repris de la mère issue par issue (#1788, #1585, #1196, #1108) ; rien retiré ; seule précision ajoutée : les manuels DE, IT, EN ne se mettent à jour que s'ils existent (tâche 6). Statut `drafted`, P2 due.
