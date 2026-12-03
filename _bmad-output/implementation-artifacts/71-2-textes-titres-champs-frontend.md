# Story 71-2 : Frontend — coque traduite, titres d'onglet, aperçu de numérotation, rappels, champs coupés, montants de la réconciliation (#1788, #1585, #1196, #1108, #1337, #1338, #1339, #1020)

Status: split

<!-- FICHE MÈRE, statut `split` (2026-12-01) : découpée en `71-2a-textes-titres-coque.md` (#1788, #1585, #1196, #1108) et `71-2b-champs-coupes-montants.md` (#1337, #1338, #1339, #1020) sur le signal de splitting préventif (six modules, V3/D6), décision du Project Lead du 2026-12-01 : la 71-2 reste dans la release du 2026-12-04. Seules les filles se développent ; ce texte reste pour l'historique. -->

*Fiche rédigée le 2026-11-30 (Sonnet 5.5, en autonomie), workflow `bmad-create-story`. Worktree `/home/gcorbaz/devel/kesh-71-2-textes-frontend`, branche `story/71-2-textes-frontend` (clé de `sprint-status.yaml` : `71-2-textes-titres-champs-frontend`), partie de `epic/71-corrections-0204` = `6b05e703b`. Fichier d'epic : `_bmad-output/planning-artifacts/epic-71-corrections-0204.md`. Release visée : vendredi 2026-12-04. **Aucune migration, aucune règle métier changée, aucun changement d'API** : frontend et catalogues i18n seuls ; aucune route du serveur ne bouge. Issues P4 toutes les huit.*

## Story

En tant qu'utilisateur qui travaille en allemand, en italien ou en anglais, je veux une coque d'application, des titres d'onglet et des rapports de rappel dans ma langue, un aperçu de numérotation qui montre l'année courante, des champs qui ne coupent plus mon texte en silence et des montants de rapprochement à deux décimales, afin de ne plus lire de français au milieu de mon écran ni de perdre un texte collé sans le savoir.

## Ce qui se lit au code (`6b05e703b`)

Les huit défauts existent ; aucun n'est déjà corrigé. Les numéros de ligne des issues ont bougé : ceux ci-dessous sont relus.

### #1788 — la coque garde cinq textes français

`frontend/src/routes/(app)/+layout.svelte` : `{authState.currentUser?.role ?? 'Utilisateur'}` (`:338`, rôle brut `Admin`, `Comptable` ou `Consultation`, ces trois valeurs étant celles de `users/+page.svelte:16`), `<DropdownMenu.Label>Langue</DropdownMenu.Label>` (`:346`), `Mode : {…}` (`:357`, dont `mode-guided-label` et `mode-expert-label` sont déjà traduits), `Se déconnecter` (`:371`). Le test `layout-i18n.test.ts:6-8` déclare l'angle mort (« #1788 ») ; il est à lever. `layout-search-placeholder` (`messages.ftl:196`) montre le patron.

### #1585 — onze pages sans `<title>`

Relu : `grep -c '<title'` rend 0 pour chacune des onze pages `bank-import/profiles/{+page,[id]/+page,new/+page}.svelte`, `admin/mcp/{+page,sends/+page,sends/[id]/+page,prompts/+page,prompts/[id]/+page}.svelte`, `settings/{exchange-rates,dunning,vat-rates}/+page.svelte`, et aucun composant qu'elles emploient (`BankProfileList`, `BankProfileForm`, `McpServerPanel`, `McpSendsList`, `McpPromptDetail`, `ExchangeRatesScreen`) n'en porte (`grep -ln "<title" lib/features/{bank-import,mcp-*,exchange-rates}` : vide). **Toutes les clés nécessaires existent déjà** dans les quatre catalogues (aucune clé neuve pour les titres) : `bank-import-profile-labels-page-title` (`messages.ftl:1625`), `-new` (`:1626`), `-edit` (`:1627`) ; `nav-admin-mcp` (`:4080`) ; `mcp-sends-title` (`:2533`), `mcp-sends-detail-title` (`:2551`, argument `{ $id }`) ; `mcp-prompts-title` (`:2585`) ; `exchange-rates-title` (`:4314`) ; `dunning-title` et `vat-rates-title` (déjà employées par le `<h1>` des deux pages, `dunning/+page.svelte:216`, `vat-rates/+page.svelte:266`). Patron : `<svelte:head><title>{i18nMsg(…)} — Kesh</title></svelte:head>` (`contacts/+page.svelte:697`) ; `tab-title.ts` décore le nom de la comptabilité et retire la marque.

### #1196 — l'aperçu de numérotation fige 2026

`settings/invoicing/+page.svelte:215` (`previewInvoiceNumber(format, 2026, '2026', 1)`), `:229` (avoirs, même forme), `:236` (fournisseur, `'', 1`). `previewInvoiceNumber(template, year, fyName, seq)` est pure (`lib/features/invoices/invoice-number-format.ts:51`). `todayInZurich()` existe (`lib/shared/utils/local-date.ts:37`). Le test E2E `frontend/tests/e2e/supplier-internal-number.spec.ts:241` attend `KF-2026-0001`.

### #1108 — jointure « : » en dur du rapport de rappels

`lib/features/reminders/reminder-error-label.ts:61-66` : `` `${libelle} : ${message.trim()}` `` ; la limite est déclarée en doc-comment (`:52-55`). **Moitié de l'issue sortie** (voir D3) : la ligne qui mêle deux langues demande que le serveur rende sa phrase dans la langue de l'utilisateur, soit un changement de contrat de l'API : hors story.

### #1337, #1338, #1339 — `maxlength` qui coupe en silence (refus serveur vérifié champ par champ)

| Champ | Site (relu) | Refus serveur explicite |
|---|---|---|
| code de projet (32), nom (150) | `settings/projects/+page.svelte:199`, `:203` | `routes/projects.rs:111-124` (« dépasse 32/150 caractères ») |
| libellé de règle (120), valeur (255) | `reconciliation/rules/RuleFormModal.svelte:176`, `:226` | `routes/reconciliation_rules.rs:212-227` (`label`/`matchValue trop long`) |
| type prestataire (64), e-mail (254) du même formulaire | `:251`, `:274` | `reconciliation_rules.rs:246-267` : même défaut, **inclus** (même fichier, même cause) |
| description (200) du rapprochement manuel et de l'éclatement | `ManualMatchModal.svelte:205`, `TransactionSplitModal.svelte:423` | serveur : `reconciliation.rs:1817`, `:3801`, `:5629` ; **client** : le message « description trop longue » existe déjà (`ManualMatchModal.svelte:123`, `TransactionSplitModal.svelte:273`) mais ne se déclenche jamais, le `maxlength` coupant avant |
| nom de banque (100), motif de fichier (200), format de date (50) | `bank-import/BankProfileForm.svelte:139`, `:157`, `:170` | `kesh-import/src/csv/profile.rs:211` (nom), `:311` (motif), `:256` (format, borne en octets) ; mappés en `BankCsvProfileValidation` (`bank_profiles.rs:173-178`) |

Les trois issues sont donc de pur frontend : le remède de l'issue (« retirer le `maxlength` quand un refus serveur explicite existe ») s'applique partout, aucune borne serveur à ajouter. Le message du serveur pour le profil et les règles est en français technique (`bank_name length 150 doit être 1..=100`) : il s'affiche déjà aujourd'hui pour les autres refus ; sa traduction est hors story (angle mort, D5).

### #1020 — montants de réconciliation sans deux décimales

Le serveur normalise (`-1450`, `-612.3`) ; l'écran affiche la chaîne brute : `ReconciliationProposals.svelte:750` (ligne de transaction), `already-booked.ts:119` (`describeTransaction`, partagée par l'avertissement de ligne et par `AlreadyBookedConfirmDialog.svelte:78`, la confirmation « déjà comptabilisée »), et, par la même cause, `ManualMatchModal.svelte:179`, `TransactionSplitModal.svelte:369`, `LinkSettlementModal.svelte:213`, `:299`, `:361`, `GroupSettlementModal.svelte:915` (repli brut). Fonction commune existante : `formatAmountString` (`lib/features/open-items/open-items-labels.ts:96`, notation suisse, deux décimales, quatre pour une fraction de centime, chaîne illisible rendue telle quelle). Le « bilan d'un lot » de l'issue : à situer par `grep -n "amount" failed-proposal-label.ts` (`:421`, `reconciliation-failed-amount-mismatch`) et le résumé de lot de `ReconciliationProposals.svelte` ; si un site de bilan ne rend aucun montant brut, l'écrire au Dev Agent Record.

## Décisions

- **D1 (#1788).** Clés du domaine `layout-` : `layout-user-fallback`, `layout-language-label`, `layout-mode-label` (`Mode : { $mode }`, avec l'espace insécable devant « : » en fr seulement), `layout-logout`, `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation`. Le rôle passe par **trois appels littéraux** (un `if` sur la valeur), non par une clé composée : les gardes i18n lisent des clés littérales. Une valeur de rôle inconnue s'affiche brute. Les libellés des rôles ne changent pas ailleurs (liste des utilisateurs : angle mort D5).
- **D2 (#1196).** L'année de l'aperçu est celle de `todayInZurich()` ; `fyName` reçoit la même année (chaîne). Les numéros réellement attribués portent l'année de début de l'exercice : l'aperçu reste un **exemple** (libellé « Aperçu », `settings-invoicing-format-preview`, `messages.ftl:757`) ; rien à ajouter à l'écran. Le test E2E suit : `KF-${année}-0001`, l'année tirée de `todayInZurich()` (helper de `tests/e2e/helpers/dates.ts`).
- **D3 (#1108).** Une clé de gabarit `reminders-error-pdf-with-message` (`{ $label } : { $message }` ; fr avec espace insécable avant « : », de, it et en sans). `reminderFailureText` l'emploie ; la limite du doc-comment est réécrite (la jointure est résolue, la langue du message reste celle du serveur). **L'issue se ferme sur la jointure** ; la moitié « phrase du serveur dans la langue de l'utilisateur » est reportée en une issue neuve, à ouvrir par l'orchestrateur à la clôture (« une issue par problème », sans mot-clé de fermeture dans le commit).
- **D4 (#1337-#1339, #1338).** Retrait des `maxlength` des onze champs du tableau ; le message client existant de `ManualMatchModal` et `TransactionSplitModal` devient atteignable. Pas de compteur de caractères neuf (hors périmètre).
- **D5. Angles morts assumés, sans issue neuve (déjà couverts ou hors règle) :** rôles bruts de `users/+page.svelte` ; textes serveur en français des refus de profil et de règle ; `Langue` reste un menu non fonctionnel (« Story 2.1 », commentaire `:345`).
- **D6. Signal de splitting préventif, déclaré au Project Lead.** Les modules touchés en code de production sont **six** (coque `(app)/+layout`, `settings` [aperçu, projets, trois titres], `reminders`, `reconciliation`, `bank-import`, `admin/mcp` [titres]) plus les catalogues : au-dessus de la règle des cinq. #1232 (formulaire de facture) a déjà été sorti vers la 71-4 pour tenir ce nombre. Aucun cycle de dépendances ne s'oppose à un découpage 71-2a (#1788, #1585, #1196) / 71-2b (#1108, #1337-#1339, #1020) si le Project Lead l'ordonne ; sinon **dérogation** : chaque site est mécanique (une ligne, une clé existante ou un attribut retiré), revu fichier par fichier. *À arbitrer avant `bmad-dev-story`.*

## Critères d'acceptation

- **AC1 (#1788).** En de-CH, it-CH et en-CH, l'en-tête de la coque et le menu utilisateur n'ont plus aucun des cinq textes français ; le rôle s'affiche dans la langue de l'interface ; en fr-CH rien ne change de texte.
- **AC2 (#1585).** Chacune des onze pages pose un `<title>` propre, par la clé existante du tableau ; sur un chargement direct l'onglet n'affiche plus « Kesh » seul, et après navigation il ne garde plus le titre de la page précédente.
- **AC3 (#1196).** Les trois aperçus montrent l'année du jour de Zurich ; au 2027-01-01 ils montrent 2027.
- **AC4 (#1108).** La ligne d'un refus `INVOICE_NOT_PDF_READY` joint libellé et message par le gabarit de la langue de l'interface ; les autres codes sont inchangés.
- **AC5 (#1337-#1339).** Un texte collé plus long que la borne se lit en entier dans chacun des champs listés, et le refus (serveur ou message client existant) s'affiche ; plus aucun `maxlength` sur ces onze champs.
- **AC6 (#1020).** `-1450` s'affiche `-1'450.00`, `-612.3` s'affiche `-612.30`, `0.0050` reste à quatre décimales, une chaîne illisible reste telle quelle, sur chaque site de l'inventaire ci-dessus.
- **AC7.** Les quatre catalogues portent chaque clé neuve (G9 : le repli de chaque `i18nMsg` égale le catalogue fr-CH) ; `sitesTotal` de `i18n-keys.test.ts` est recompté depuis la source avec son périmètre ; aucun fichier de migration, de route ou de crate Rust n'est touché.
- **AC8.** Le manuel est contrôlé contre le code (voir Tâches 7).

## Tests à écrire, et la preuve du rouge

Chaque test se montre **rouge sur `6b05e703b`** avant le correctif (rapport au Dev Agent Record).

1. `routes/(app)/layout-i18n.test.ts` (mock `i18nMsg` marqué `⟦clé⟧`, rôle `Consultation`) : le menu ouvert porte `⟦layout-language-label⟧`, `⟦layout-logout⟧`, `⟦layout-role-consultation⟧`, `⟦layout-mode-label …⟧` (administrateur) ; le commentaire d'angle mort (`:6-8`) est retiré.
2. Un test par page de titre, ou un seul test d'inventaire clos (`routes/(app)/titres-d-onglet.test.ts`) : lit le texte des onze pages et exige `<svelte:head>` et `<title` ; il liste **les pages sans `<title>` qui doivent encore en avoir un par un composant** (`admin/backup`, `admin/restore` et les deux pages de prestataires de paiement sous `reconciliation/`, relevées par l'issue) pour que l'inventaire des sites non résolus soit clos, chaque exception nommée.
3. `invoice-number-format.test.ts` ou un test de la page de réglages sous `pinClock` (`lib/shared/utils/pin-clock.test-helper.ts`) à 2027-01-01 : l'aperçu contient `2027`.
4. `reminder-error-label.test.ts` : la jointure par la clé du gabarit, fr (espace insécable) et de, it, en (sans) ; mêmes cas limites (message vide, non chaîne, autre code).
5. Tests de composant `settings/projects`, `RuleFormModal`, `ManualMatchModal`, `TransactionSplitModal`, `BankProfileForm` : un texte de 201 caractères saisi ne se coupe pas (`input.value.length === 201`) ; pour les deux modales, le message « trop longue » s'affiche.
6. `already-booked.test.ts` et `ReconciliationProposals.test.ts` : `-1450` → `-1'450.00 CHF`, `-612.3` → `-612.30 CHF` ; une fraction de centime et une chaîne illisible (les cas de `formatAmountString`).

**Tests existants que la story fait changer (relevés à la validation P1, à adapter dans le même commit)** : `frontend/tests/e2e/reconciliation-already-booked.spec.ts:153` (`${-Number(amount)} CHF` : « 612.3 CHF » devient « 612.30 CHF ») ; `frontend/tests/e2e/supplier-internal-number.spec.ts:241` ; `ReconciliationProposals.test.ts` (cellule de montant, dont le cas de la 58-5, `:1381`) et `LinkSettlementModal.test.ts` (`:155`, vérifier qu'il ne vise pas une cellule modifiée) ; `layout-i18n.test.ts`. Un `grep -rn "CHF" frontend/tests/e2e/reconciliation*.spec.ts` sur les montants bruts clôt l'inventaire.

## Tâches

1. [ ] Branche déjà posée ; tests rouges (1 à 6) commités avec la preuve du rouge.
2. [ ] #1788 : clés `layout-*` dans les quatre catalogues (bloc de l'Epic 71, en queue de fichier), `+layout.svelte` (cinq sites), retrait de l'angle mort du test.
3. [ ] #1585 : onze `<svelte:head><title>` par les clés existantes ; le titre de `[id]` du profil se choisit par `-new`/`-edit` selon la page, celui de `sends/[id]` par `mcp-sends-detail-title` et l'identifiant de la route.
4. [ ] #1196 : trois appels de `previewInvoiceNumber` et le test E2E `supplier-internal-number.spec.ts:241` (non rejoué ici : l'E2E tourne une fois par story, au gate de clôture).
5. [ ] #1108 : clé de gabarit, `reminderFailureText`, doc-comment.
6. [ ] #1337-#1339, #1020 : retraits d'attributs ; `formatAmountString` sur chaque site de l'inventaire ; situer le « bilan d'un lot ».
7. [ ] **Manuel contre le code** (PDF aplati : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`, puis `grep -F`) : relevés à la fiche : « Se déconnecter » et rôle du menu (`user-manual.tex:131`, « il affiche votre rôle » : à compléter « dans la langue de l'interface »), titre d'onglet (`:159`), reste à relire pour `maxlength` / « coupé » (profils, règles, comptes analytiques), l'aperçu de la numérotation (administration), les montants de la réconciliation. Mettre à jour le `.tex` FR et ses jumeaux DE, IT, EN ; aucun PDF commité (règle des fichiers communs).
8. [ ] `sitesTotal` recompté ; propagation : `grep -rnF` des cinq textes français, de `2026` dans `settings/invoicing`, de `maxlength=` sur les onze sites.
9. [ ] Recette visuelle, gates (ci-dessous).

## Gates

Gate ciblé en cours de boucle : `cd frontend && npm run check && npm run lint-i18n-ownership && npx vitest run <fichiers touchés>` ; `cargo test -p kesh-api --test textes_coherents` (G9, G26) si un `.ftl` bouge. Gate complet (Rust, Vitest, `npm run build`) et **E2E complet** à la clôture, au dernier commit de code ; base remise à zéro avant. Aucun nom de logiciel ni d'entreprise tiers dans les fichiers (G26).

## Recette visuelle

Captures de chaque état touché, thème clair, base de démonstration, hors dépôt : `kesh-gate-logs/71-2/captures/` — menu utilisateur ouvert en de, it, en (Administrateur, puis Consultation) ; relevé de `document.title` des onze pages (tableau texte) ; réglages de facturation avec l'aperçu de l'année ; rapport d'un lot de rappels avec un PDF refusé, en fr et en de ; chacun des champs coupés avec un texte collé de 201 caractères et le refus ; ligne de transaction, confirmation « déjà comptabilisée » et bilan de lot avec `-1'450.00`.

## Note de version

*Coque, titres d'onglet et rapports de rappels traduits ; aperçu de numérotation à l'année courante ; champs qui ne coupent plus un texte collé ; montants du rapprochement à deux décimales.*

## Dev Notes

- Aucune migration, aucune route, aucun crate Rust ; nouveau bloc de clés en queue des quatre `messages.ftl` (« chaque epic dans son bloc »).
- Dépendances : aucune avec 71-1, 71-3 ; **71-4** touche `reconciliation/GroupSettlementModal.svelte` (#1419) comme #1020 (`:915`) : arbitrage de fusion au second arrivé, qui garde les deux intentions.
- Pas de CHANGELOG ici ; aucun PDF des manuels commité.

## Validation P1

Passe P1 (Sonnet 5.5, contexte de rédaction, complète, première passe), 2026-11-30. **Trois findings au-dessus de LOW (0 CRITICAL, 0 HIGH, 3 MEDIUM), un LOW ; tous remédiés ou déclarés dans cette fiche.**

| # | Sév. | Finding | Remédiation |
|---|---|---|---|
| V1 | MEDIUM | Le décompte « quatorze champs » (D4, AC5, tâche 8) est faux : recompté depuis le tableau, 2 (projets) + 4 (règles : 120, 255, 64, 254) + 1 (rapprochement manuel) + 1 (éclatement) + 3 (profil) = **onze**. | Réécrit « onze » aux quatre sites ; grep de la valeur `quatorze` : seule cette ligne. |
| V2 | MEDIUM | Des tests existants cassent avec #1020 et n'étaient pas listés (E2E `reconciliation-already-booked.spec.ts:153` attend `612.3 CHF`). | Paragraphe « Tests existants que la story fait changer » ajouté. |
| V3 | MEDIUM | Six modules de production : au-dessus de la règle des cinq. | Déclaré au Project Lead (D6), découpage 71-2a/71-2b chiffré ; arbitrage requis avant le développement. |
| V4 | LOW | Espace insécable devant « : » prescrite pour it : seule la typographie française la veut. | Corrigé (fr seul) en D1, D3 et test 4. |

**Axes exercés** : réalité de chaque symptôme au code (lignes relues, pas celles des issues) ; issue déjà corrigée (aucune) ; règle métier, migration, API cachées (refus serveur vérifié champ par champ pour les onze `maxlength`, clés existantes vérifiées dans les quatre catalogues pour les titres) ; présence des clés citées en fr, de, it, en (11 clés, 4 catalogues chacune) ; tests existants cassés (grep des textes et des montants dans `tests/e2e` et Vitest) ; décomptes recomptés (onze pages, onze champs, huit issues) ; manuel FR contre le code (PDF aplati puis `.tex`, relevés en tâche 7) ; recette visuelle ; règle des cinq modules ; interdits (aucun nom tiers, aucune commande qui écrit sur GitHub). **Axes non exercés** : manuels DE, IT, EN (jumeaux du FR, à relire à la tâche 7) ; exécution (aucun build, aucun test, par consigne) ; rendu réel des onglets ; `grep` exhaustif des specs E2E sur chaque texte (renvoyé à l'inventaire de la tâche 8).

## Change Log

- 2026-12-01 : **signal de splitting préventif déclaré au Project Lead** (six modules de production, V3/D6) ; **découpée en 71-2a (cinq modules : coque, `settings`, `reminders`, `bank-import`, `admin/mcp`) et 71-2b (trois modules : `settings`, `reconciliation`, `bank-import`)**, la 71-2 restant dans la release du 2026-12-04 (décision du Project Lead du 2026-12-01). Les décisions, AC, tests, constats et remédiations de la validation P1 sont repris à l'identique dans les filles (répartition issue par issue) ; statut `split`. Chaque fille reçoit sa propre passe P2 (Opus), la P1 ayant rendu des MEDIUM.
- 2026-11-30 : validation P1 (Sonnet 5.5) 0/0/3/1, remédiée (V1 à V4) ; V3 reste à arbitrer par le Project Lead. Fiche créée (Sonnet 5.5). Neuf issues retenues par l'epic ; **#1232 sortie vers la 71-4** (même fichier que #1191, `InvoiceForm.svelte`) ; **#1108 retenue pour sa seule jointure** (D3).
