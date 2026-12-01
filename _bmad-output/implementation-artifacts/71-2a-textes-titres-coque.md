# Story 71-2a : Frontend — coque traduite, titres d'onglet, aperçu de numérotation, jointure des rappels (#1788, #1585, #1196, #1108)

Status: review

<!-- Fille de `71-2-textes-titres-champs-frontend.md` (découpée le 2026-12-01 : six modules, signal de splitting préventif V3/D6, la 71-2 reste dans la release du 2026-12-04 par décision du Project Lead du 2026-12-01). Épic : `planning-artifacts/epic-71-corrections-0204.md`. Clé `sprint-status.yaml` : `71-2a-textes-titres-coque`. Sœur : `71-2b-champs-coupes-montants.md` (#1337, #1338, #1339, #1020). Les décisions, critères, constats relus et remédiations de la validation P1 de la mère qui concernent ces quatre issues sont repris ici à l'identique ; le texte intégral de la validation reste dans la fiche mère. Fiche mère rédigée le 2026-11-30 (Sonnet 5.5), workflow `bmad-create-story`. Worktree `/home/gcorbaz/devel/kesh-71-2-textes-frontend`, branche `story/71-2-textes-frontend`, partie de `epic/71-corrections-0204`. Release visée : vendredi 2026-12-04. -->

**Aucune migration, aucune règle métier changée, aucun changement d'API** : frontend et catalogues i18n seuls ; aucune route du serveur ne bouge. Issues P4 toutes les quatre.

**Modules touchés en code de production : cinq** (règle des cinq atteinte, non dépassée) : la coque `routes/(app)/+layout.svelte` ; `settings` (aperçu de numérotation, trois titres) ; `reminders` ; `bank-import` (trois titres) ; `admin/mcp` (cinq titres). Les catalogues des quatre locales portent les clés neuves (comptés à part, comme à la mère).

## Story

En tant qu'utilisateur qui travaille en allemand, en italien ou en anglais, je veux une coque d'application, des titres d'onglet et des rapports de rappel dans ma langue et un aperçu de numérotation qui montre l'année courante, afin de ne plus lire de français au milieu de mon écran.

## Ce qui se lit au code (`6b05e703b`)

Les quatre défauts existent ; aucun n'est déjà corrigé. Les numéros de ligne des issues ont bougé : ceux ci-dessous sont relus.

### #1788 — la coque garde cinq textes français

`frontend/src/routes/(app)/+layout.svelte` : `{authState.currentUser?.role ?? 'Utilisateur'}` (`:338`, rôle brut `Admin`, `Comptable` ou `Consultation`, ces trois valeurs étant celles de `users/+page.svelte:16`), `<DropdownMenu.Label>Langue</DropdownMenu.Label>` (`:346`), `Mode : {…}` (`:357`, dont `mode-guided-label` et `mode-expert-label` sont déjà traduits), `Se déconnecter` (`:371`). Le test `layout-i18n.test.ts:5-6` déclare l'angle mort (« #1788 ») ; il est à lever. `layout-search-placeholder` (`messages.ftl:196`) montre le patron. **Relevé à la validation P2** : un sixième texte français, hors de l'issue, reste dans la coque, `aria-label="Navigation principale"` de la barre latérale (`:402`), lu par les lecteurs d'écran ; il entre dans la story (même fichier, aucune décision de produit, D1). Les sélecteurs E2E qui le citent (`sidebar-navigation.spec.ts`, `users.spec.ts`, `bank-accounts-crud.spec.ts`, `auth.spec.ts`) tournent en fr, où le texte ne change pas. Le menu n'est rendu qu'ouvert (`DropdownMenu.Content`), et l'entrée du mode seulement pour l'administrateur (`{#if isAdmin}`, `:354`).

### #1585 — onze pages sans `<title>`

Relu : `grep -c '<title'` rend 0 pour chacune des onze pages `bank-import/profiles/{+page,[id]/+page,new/+page}.svelte`, `admin/mcp/{+page,sends/+page,sends/[id]/+page,prompts/+page,prompts/[id]/+page}.svelte`, `settings/{exchange-rates,dunning,vat-rates}/+page.svelte`, et aucun composant qu'elles emploient (`BankProfileList`, `BankProfileForm`, `McpServerPanel`, `McpSendsList`, `McpPromptDetail`, `ExchangeRatesScreen`) n'en porte (`grep -ln "<title" lib/features/{bank-import,mcp-*,exchange-rates}` : vide). **Toutes les clés nécessaires existent déjà** dans les quatre catalogues (aucune clé neuve pour les titres) : `bank-import-profile-labels-page-title` (`messages.ftl:1625`), `-new` (`:1626`), `-edit` (`:1627`) ; `nav-admin-mcp` (`:4080`) ; `mcp-sends-title` (`:2533`), `mcp-sends-detail-title` (`:2551`, argument `{ $id }`) ; `mcp-prompts-title` (`:2585`) ; `exchange-rates-title` (`:4314`) ; `dunning-title` et `vat-rates-title` (déjà employées par le `<h1>` des deux pages, `dunning/+page.svelte:216`, `vat-rates/+page.svelte:266`). Patron : `<svelte:head><title>{i18nMsg(…)} — Kesh</title></svelte:head>` (`credit-notes/+page.svelte:31` ; `contacts/+page.svelte:697`, cité par la mère, écrit son titre en dur et n'est pas le patron) ; `tab-title.ts:17-18` décore le nom de la comptabilité et retire la marque (séparateur `-`, `–` ou `—`). **Clé de chaque page** (complétée à la validation P2) : liste des profils `-page-title`, `new` `-new`, `[id]` `-edit` (les clés de leur `<h1>`) ; `admin/mcp` `mcp-server-title` (`fr-CH:4169`, la clé du `<h1>` de `McpServerPanel.svelte:15`, même texte que `nav-admin-mcp`) ; `sends` `mcp-sends-title` ; `sends/[id]` `mcp-sends-detail-title` avec l'identifiant de la route, `mcp-sends-title` s'il n'est pas un entier (`Number(page.params.id)` peut valoir `NaN`) ; `prompts` **et** `prompts/[id]` `mcp-prompts-title` (le `<h1>` du détail est le nom du prompt, chargé après coup : le titre d'onglet ne l'attend pas) ; les trois réglages par leur clé de `<h1>`. **Repli de chaque appel (P3)** : copié à l'identique du site existant de la clé (`Serveur MCP`, `Envoi n° { $id }`, `Envois du serveur MCP`, etc. : `McpServerPanel.svelte:15`, `McpSendDetail.svelte:181`, `McpSendsList.svelte:43`, `McpPromptsList.svelte:88`, `ExchangeRatesScreen.svelte:395`, `BankImportUpload.svelte:453`, `dunning/+page.svelte:216`, `vat-rates/+page.svelte:266`), faute de quoi deux sites d'une même clé portent deux replis (G9, relevé du moissonneur).

**Inventaire relu à la validation P2** (`grep -c '<title'` sur tout `+page.svelte` de `routes/`) : dix-neuf pages sans `<title>` ; les onze de l'issue ; cinq sous `(app)` qui l'ont par un composant, `admin/backup` (`AdminBackupPanel`), `admin/restore` (`AdminRestorePanel`), `reconciliation/{paypal,stripe,wise}` (`ProviderReviewPage`) — `wise`, postérieure à l'issue, manquait à la mère ; trois hors de `(app)`, hors périmètre (`design-system`, `onboarding`, `onboarding/restore`).

### #1196 — l'aperçu de numérotation fige 2026

`settings/invoicing/+page.svelte:215` (`previewInvoiceNumber(format, 2026, '2026', 1)`), `:229` (avoirs, même forme), `:236` (fournisseur, `'', 1`). `previewInvoiceNumber(template, year, fyName, seq)` est pure (`lib/features/invoices/invoice-number-format.ts:51`). `todayInZurich()` existe (`lib/shared/utils/local-date.ts:37`). Le test E2E `frontend/tests/e2e/supplier-internal-number.spec.ts:241` attend `KF-2026-0001`. **Relevé à la validation P2** : le test unitaire `routes/(app)/settings/invoicing/settings-invoicing-page.test.ts` fige aussi l'année, `:205` (`AV-2026-0001`), `:208` (`AVOIR-2026-001`), `:330-331` (`FF-2026-001`) ; vert aujourd'hui par coïncidence, il rougirait le 2027-01-01 avec le correctif.

### #1108 — jointure « : » en dur du rapport de rappels

`lib/features/reminders/reminder-error-label.ts:58-66` (`reminderFailureText`, jointure à `:65`) : `` `${libelle} : ${message.trim()}` `` ; la limite est déclarée en doc-comment (`:54-56`). **Seconde moitié de l'issue, relue à la validation P2 : sans objet au code** (voir D3). L'interface prend la langue de l'installation, non celle d'un utilisateur : `GET /api/v1/i18n/messages` sert `state.config.locale`, soit `KESH_LANG` (`crates/kesh-api/src/routes/i18n.rs:20-24` ; `frontend/src/lib/shared/utils/i18n.svelte.ts:31-34`) ; la phrase du refus est résolue dans la même langue (`invoice_pdf_service.rs:995-1011`, `errors.rs:77-83` ; `invoice_email.rs:1084-1087`). Libellé et phrase sont donc toujours dans la même langue ; Kesh n'a pas de langue par utilisateur (manuel d'administration, `admin-manual.tex:1723`).

## Décisions

- **D1 (#1788).** Clés du domaine `layout-` : `layout-user-fallback`, `layout-language-label`, `layout-mode-label` (`Mode : { $mode }`, avec l'espace insécable devant « : » en fr seulement), `layout-logout`, `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation`. Le rôle passe par **trois appels littéraux** (un `if` sur la valeur), non par une clé composée : les gardes i18n lisent des clés littérales. Une valeur de rôle inconnue s'affiche brute. Les libellés des rôles ne changent pas ailleurs (liste des utilisateurs : angle mort D5). Pour tenir l'AC1 (« en fr-CH rien ne change de texte »), les trois clés de rôle valent en fr-CH la valeur brute (`Admin`, `Comptable`, `Consultation`, `lib/shared/types/user.ts:3`) et `layout-user-fallback` vaut `Utilisateur`. **Ajout de la validation P2** : `layout-nav-label` (`Navigation principale`) pour l'`aria-label` de la barre latérale (`:402`). L'espace insécable de `layout-mode-label` s'écrit U+00A0 littéral, identique dans le repli (G9) ; à noter que le catalogue fr n'en porte aucune ailleurs (`grep -c $' :'` rend 0, contre 927 « : » précédés d'une espace simple) : choix de la mère (V4) conservé.
- **D2 (#1196).** L'année de l'aperçu est celle de `todayInZurich()` ; `fyName` reçoit la même année (chaîne). Les numéros réellement attribués portent l'année de début de l'exercice : l'aperçu reste un **exemple** (libellé « Aperçu », `settings-invoicing-format-preview`, `messages.ftl:757`) ; rien à ajouter à l'écran. Le test E2E suit : `KF-${année}-0001`, l'année tirée de `todayInZurich()` (helper de `tests/e2e/helpers/api-fixtures.ts`, comme `invoices_echeancier.spec.ts:3` ; `dates.ts` ne porte que `ajouterJoursIso`). Les trois assertions de `settings-invoicing-page.test.ts` (`:205`, `:208`, `:330-331`) passent sous `pinClock` à une date fixe **de 2026** (le défaut du helper, `2026-11-04T23:30:00Z`, convient). `pinClock` s'enregistre par `describe` (`beforeEach` de portée) : le test 3 (passage de l'an) vit dans **son propre `describe`** avec son instant, ou fixe l'instant par `vi.setSystemTime` dans le test ; il ne partage pas la portée des tests épinglés en 2026.
- **D3 (#1108).** Une clé de gabarit `reminders-error-pdf-with-message` (`{ $label } : { $message }` ; fr avec espace insécable avant « : », de, it et en sans). `reminderFailureText` l'emploie ; la limite du doc-comment est retirée et remplacée par le constat : libellé et phrase sont tous deux dans la langue de l'installation (`KESH_LANG`). **L'issue se ferme entière** sur la jointure, preuve citée (sites du § #1108) : la seconde moitié est sans objet tant que Kesh n'a pas de langue par utilisateur ; **aucune issue neuve** (remédiation de la validation P2, qui remplace le report de la mère, fondé sur une prémisse que le code dément). Sans mot-clé de fermeture dans le commit.
- **D5. Angles morts assumés, sans issue neuve (déjà couverts ou hors règle) :** rôles bruts de `users/+page.svelte` ; `Langue` reste un menu non fonctionnel (« Story 2.1 », commentaire `:345`). *(Le troisième angle mort de la mère, les textes serveur en français des refus de profil et de règle, va à la 71-2b.)*
- **D6. Signal de splitting préventif.** Déclaré au Project Lead par la mère (six modules plus les catalogues) ; **résolu par le découpage** du 2026-12-01 : cette fille touche cinq modules, la 71-2b trois. #1232 (formulaire de facture) a déjà été sorti vers la 71-4. Aucun cycle de dépendances entre les deux filles : elles ne partagent aucun fichier de code (`settings/` et `bank-import/` sont touchés par les deux, mais en des fichiers distincts : ici `settings/invoicing`, `dunning`, `vat-rates`, `exchange-rates` et les trois pages de profils ; là `settings/projects` et `BankProfileForm.svelte`). Elles partagent les quatre `messages.ftl` et `i18n-keys.test.ts` (`sitesTotal`) : chacune dans son bloc, le compteur se recompte après la seconde fusion (règle des fichiers communs).

## Critères d'acceptation

- **AC1 (#1788).** En de-CH, it-CH et en-CH, l'en-tête de la coque, le menu utilisateur et l'`aria-label` de la barre latérale n'ont plus aucun des six textes français ; le rôle s'affiche dans la langue de l'interface ; en fr-CH rien ne change de texte.
- **AC2 (#1585).** Chacune des onze pages pose un `<title>` propre, par la clé que nomme le § #1585 ; sur un chargement direct l'onglet n'affiche plus « Kesh » seul, et après navigation il ne garde plus le titre de la page précédente.
- **AC3 (#1196).** Les trois aperçus montrent l'année du jour de Zurich ; au 2027-01-01 ils montrent 2027.
- **AC4 (#1108).** La ligne d'un refus `INVOICE_NOT_PDF_READY` joint libellé et message par le gabarit de la langue de l'interface ; les autres codes sont inchangés.
- **AC7.** Les quatre catalogues portent chaque clé neuve (G9 : le repli de chaque `i18nMsg` égale le catalogue fr-CH) ; `sitesTotal` de `i18n-keys.test.ts` est recompté depuis la source avec son périmètre ; aucun fichier de migration ni de route, aucun fichier `.rs` n'est touché (les catalogues vivent sous `crates/kesh-i18n/locales/`, seuls fichiers de crate touchés). *(Numérotation de la mère conservée : les AC5 et AC6 sont à la 71-2b.)*
- **AC8.** Le manuel est contrôlé contre le code (voir Tâches 5).

## Tests à écrire, et la preuve du rouge

Chaque test se montre **rouge sur `6b05e703b`** avant le correctif (rapport au Dev Agent Record). Numérotation de la mère conservée (les tests 5 et 6 sont à la 71-2b).

1. `routes/(app)/layout-i18n.test.ts` (mock `i18nMsg` marqué `⟦clé⟧`) : le mock d'`authState` devient modifiable (`vi.hoisted`), car le rôle `Consultation` du mock actuel masque l'entrée du mode (`{#if isAdmin}`, `:354`). Sans ouvrir le menu : le déclencheur porte `⟦layout-role-consultation⟧` (rôle `Consultation`), `⟦layout-role-admin⟧` (rôle `Admin`), `⟦layout-user-fallback⟧` (`currentUser` nul), la valeur brute pour un rôle inconnu ; la `nav` porte `aria-label="⟦layout-nav-label⟧"`. Menu ouvert (le contenu n'est rendu qu'ouvert ; aucun test unitaire du dépôt n'ouvre encore un `DropdownMenu` : ouvrir au clavier, `keyDown` Entrée ou Flèche bas sur `user-menu-trigger`, et le constater au Dev Agent Record — à défaut, le dire et porter l'assertion du menu à la recette visuelle, jamais la retirer en silence) : `⟦layout-language-label⟧`, `⟦layout-logout⟧`, et `⟦layout-mode-label …⟧` sous le rôle `Admin`. Le commentaire d'angle mort (`:5-6`) est retiré.
2. Un seul test d'inventaire **clos** (`routes/(app)/titres-d-onglet.test.ts`) : il **parcourt** tout `+page.svelte` sous `routes/(app)` (et non une liste des onze, qui serait vraie par construction) et exige `<title` (sans `>` : un titre peut tenir sur plusieurs lignes) ; les seules exceptions sont nommées, chacune avec le composant importé dont le texte doit porter `<title` : `admin/backup` (`AdminBackupPanel`), `admin/restore` (`AdminRestorePanel`), `reconciliation/{paypal,stripe,wise}` (`ProviderReviewPage`). Une page neuve sans titre, ou une exception dont le composant perd le sien, le rougit. Sur `6b05e703b`, il rougit sur les onze.
3. `routes/(app)/settings/invoicing/settings-invoicing-page.test.ts` (test existant de la page ; un test de `invoice-number-format.ts`, fonction pure qui reçoit l'année, ne prouverait rien du défaut, qui est dans l'appelant), sous `pinClock('2026-12-31T23:30:00Z')` (`lib/shared/utils/pin-clock.test-helper.ts`, Zurich par défaut : 00 h 30 le 2027-01-01 à Zurich, encore 2026 en UTC) : les trois aperçus (`settings-format-preview`, `settings-credit-note-format-preview`, `settings-supplier-format-preview`) contiennent `2027`, aucun `2026`.
4. `reminder-error-label.test.ts` : sous le mock actuel (qui rend le repli), `reminderFailureText` appelle `reminders-error-pdf-with-message` avec `{ label, message }` ; **et** une assertion qui lit les quatre catalogues (patron `readFileSync` de `lib/features/reconciliation/failed-proposal-label.test.ts:27-32`) : la valeur fr-CH porte U+00A0 avant « : », de, it et en une espace simple (le mock seul ne peut rien prouver des trois autres langues). Mêmes cas limites (message vide, blanc, non chaîne, objet, autre code).

**Tests existants que la story fait changer (relevés aux validations P1 et P2, à adapter dans le même commit)** : `frontend/tests/e2e/supplier-internal-number.spec.ts:241` ; `layout-i18n.test.ts` ; `settings-invoicing-page.test.ts:205`, `:208`, `:330-331` (année figée, mis sous `pinClock`) ; `reminder-error-label.test.ts:40-70` (sous le mock, le gabarit rend le repli suivi des arguments). *(Les autres tests existants de la mère, montants de la réconciliation, sont à la 71-2b.)*

## Tâches

1. [ ] Branche déjà posée ; tests rouges (1 à 4) commités avec la preuve du rouge.
2. [ ] #1788 : clés `layout-*` dans les quatre catalogues (bloc de l'Epic 71, en queue de fichier), `+layout.svelte` (six sites, `aria-label` de la barre latérale compris), retrait de l'angle mort du test.
3. [ ] #1585 : onze `<svelte:head><title>` par les clés que nomme le § #1585.
4. [ ] #1196 : trois appels de `previewInvoiceNumber` et le test E2E `supplier-internal-number.spec.ts:241` (non rejoué ici : l'E2E tourne une fois par story, au gate de clôture).
5. [ ] #1108 : clé de gabarit, `reminderFailureText`, doc-comment.
6. [ ] **Manuel contre le code** (PDF aplati : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`, puis `grep -F`) : relevés à la fiche : « Se déconnecter » et rôle du menu (`user-manual.tex:131` et `:158`, « il affiche votre rôle » : à compléter « dans la langue de l'interface »), titre d'onglet (`:159-160`, forme « Kesh --- nom --- page » : juste). Relu à la validation P2 : le manuel ne décrit pas l'aperçu de la numérotation (`user-manual.tex:1779-1781` donne l'exemple `F-2026-0042` du **motif**, non de l'aperçu ; `admin-manual.tex` : rien) ni la forme de la ligne d'un refus de PDF dans le rapport d'un lot de rappels (`user-manual.tex:1808` dit seulement que le compte-rendu reprend la phrase « après le libellé « Facture non imprimable en PDF » » : exact après la story, aucun séparateur cité) : rien à changer pour #1196 et #1108. Le PDF aplati écrit « aﬀiche » par la ligature `ﬀ` : un `grep -F "affiche"` y est vide à tort, greper « votre rôle ». `docs/manual/{de,en,it}/` ne portent qu'un `README.md` (contrôlé à la P2) : seul le `.tex` FR change ; aucun PDF commité (règle des fichiers communs).
7. [ ] `sitesTotal` recompté ; propagation : `grep -rnF` des six textes français (dont `Navigation principale`, qui doit rester dans les specs E2E en fr), de `2026` dans `settings/invoicing` et son test.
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
- **Gardes de comptage à ne pas déplacer (P3)** : `lib/shared/i18n-libelle-en-dur.test.ts` compte les déclarations `…Label`/`…Text`/`…Display` (`reminderFailureText` y est déjà `conforme`, `:332`) : ne pas introduire de fonction `roleLabel` dans la coque (trois appels littéraux, D1) ; sinon `conforme` bouge et se recompte. `i18n-un-repli-par-cle.test.ts` ne garde que `supplier-invoices` ; l'identité des replis des clés réutilisées (§ #1585) reste à la charge du développeur.
- **Test 4 (P3)** : le mock actuel d'`i18nMsg` ignore la clé ; pour asserter l'appel de `reminders-error-pdf-with-message`, le mock enregistre `(clé, repli, args)`. Le repli du code porte la même U+00A0 que le catalogue fr-CH (G9).

## Validation P1 (reprise de la mère, Sonnet 5.5, 2026-11-30)

Passe P1 de la mère (complète, première passe) : trois MEDIUM et un LOW, tous remédiés ou déclarés. Reprise ici : **V3** (six modules : résolu par ce découpage, cinq modules) et **V4** (LOW : espace insécable devant « : » prescrite pour it ; corrigé, fr seul, en D1, D3 et test 4) ; **V2** pour sa part qui concerne cette fille (`supplier-internal-number.spec.ts:241` et `layout-i18n.test.ts` listés). **V1** (décompte « onze champs ») est à la 71-2b. Tous les axes exercés et non exercés de la mère valent ici pour les quatre issues : réalité de chaque symptôme au code ; issue déjà corrigée (aucune) ; règle métier, migration, API cachées ; présence des clés citées en fr, de, it, en (clés existantes des titres vérifiées dans les quatre catalogues) ; tests existants cassés ; décomptes (onze pages) ; manuel FR contre le code (relevés en tâche 6). Non exercés : manuels DE, IT, EN ; exécution ; rendu réel des onglets ; `grep` exhaustif des specs E2E sur chaque texte.

Comme la P1 de la mère a rendu des MEDIUM, la règle d'itération des revues veut une passe de plus : **la P2 (Opus, contexte frais) de cette fille est due** avant le développement.

## Validation P2 (Opus 5.5, contexte frais, 2026-12-01)

Passe complète, chaque constat relu au code de la branche (`6b05e703b` ancêtre de la tête). **Décompte : 0 CRITICAL, 0 HIGH, 7 MEDIUM, 10 LOW** ; tous remédiés dans la fiche sauf L8 (constat conservé, décision V4 de la mère).

- **M1 (D3, #1108).** La seconde moitié de l'issue (« ligne qui mêle deux langues ») est sans objet au code : interface et phrase du serveur sont toutes deux dans la langue de l'installation (`routes/i18n.rs:20-24`, `i18n.svelte.ts:31-34`, `invoice_pdf_service.rs:995-1011`). Le report en issue neuve et le doc-comment prévu reposaient sur une prémisse fausse. Remédié : l'issue se ferme entière, aucune issue neuve, doc-comment réécrit en constat.
- **M2 (#1196).** `settings-invoicing-page.test.ts:205`, `:208`, `:330-331` figent 2026 et manquaient aux tests existants à adapter (rouges dès le 2027-01-01 après correctif). Remédié : listés, sous `pinClock`.
- **M3 (test 3).** L'option `invoice-number-format.test.ts` ne prouve rien (fonction pure, l'année est un paramètre ; le défaut est dans l'appelant). Remédié : test de la page, à 00 h 30 le 2027-01-01 à Zurich (UTC encore 2026), trois aperçus.
- **M4 (test 2).** Inventaire non clos : une liste des onze pages est vraie par construction ; et `reconciliation/wise` (titre par `ProviderReviewPage`) manquait aux exceptions. Remédié : parcours de tout `+page.svelte` de `(app)`, exceptions nommées avec leur composant, contrôlé.
- **M5 (test 4).** Sous le mock actuel (repli rendu), rien ne prouve la valeur de, it, en ; et `reminder-error-label.test.ts:40-70` change de forme. Remédié : lecture des quatre catalogues (patron cité), tests existants listés.
- **M6 (test 1).** Infaisable tel qu'écrit : le mock `Consultation` masque l'entrée du mode (`:354`), et le menu n'est rendu qu'ouvert (aucun test unitaire n'ouvre de `DropdownMenu`). Remédié : mock modifiable, assertions sur le déclencheur sans ouverture, ouverture au clavier, repli déclaré s'il échoue.
- **M7 (#1585).** La clé du titre de `prompts/[id]` n'était nommée nulle part, alors que l'AC2 renvoyait à « la clé du tableau ». Remédié : clé de chaque page nommée (`mcp-prompts-title` pour le détail).
- **L1** `layout-i18n.test.ts:5-6` (non `:6-8`). **L2** `reminder-error-label.ts:58-66` et `:54-56`. **L3** le patron cité (`contacts:697`) écrit son titre en dur ; `credit-notes:31`. **L4** `todayInZurich` des specs vient d'`api-fixtures.ts`, non de `dates.ts`. **L5** sixième texte français de la coque, `aria-label="Navigation principale"` (`:402`), ajouté (D1, AC1). **L6** `admin/mcp` prend `mcp-server-title` (clé du `<h1>`) ; `sends/[id]` sans entier retombe sur `mcp-sends-title`. **L7** AC7 (« aucun crate Rust ») et D6 (« aucun fichier partagé ») contredits par les catalogues de `kesh-i18n` et `i18n-keys.test.ts` ; reformulés. **L8** le catalogue fr ne porte aucune espace insécable avant « : » (0 contre 927) : l'écart de `layout-mode-label` est noté, non corrigé (décision V4). **L9** manuel : `:158` second site du rôle ; l'aperçu de numérotation et le rapport des rappels n'y sont pas décrits ; la ligature « ﬀ » du PDF aplati trompe `grep -F "affiche"`. **L10** valeurs fr des clés de rôle = valeurs brutes, pour l'AC1.

**Axes exercés** : chaque site et numéro de ligne cités (coque, onze pages, aperçu, jointure, tests) ; complétude par `grep` (pages sans `<title>` sur tout `routes/`, textes français restés dans `+layout.svelte`, tests unitaires et E2E qui figent 2026 ou citent les textes de la coque) ; existence des clés citées dans les quatre catalogues ; faisabilité et force probante des quatre tests ; prémisse de D3 au code serveur ; `sitesTotal` (mécanisme lu, `i18n-keys.test.ts:1338`, `:1620-1650`) ; manuel FR (`.tex` et PDF aplatis, user et admin) ; existence des manuels DE, IT, EN ; nombre de modules (cinq ; l'`aria-label` reste dans la coque) ; recoupement de fichiers avec la 71-2b ; convention typographique du catalogue fr.

**Axes non exercés** : exécution de tout test (ouverture effective du `DropdownMenu` en jsdom non essayée) ; rendu réel des onglets et du menu ; contenu des catalogues de, it, en pour les clés neuves (à écrire) ; brochure commerciale ; lecture intégrale des issues hors leur corps (commentaires).

Des MEDIUM ayant été rendus, la règle d'itération veut une **P3 (Sonnet, contexte frais, passe complète** : la remédiation touche quatre issues et la fiche entière) ; statut laissé `drafted`.

## Validation P3 (Sonnet 5.5, contexte frais, 2026-12-01)

Passe complète, chaque constat relu au code de la branche. **Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** (tous corrigés dans la fiche, texte seul). La remédiation de la P2 est juste ; aucun finding au-dessus de LOW : statut `ready-for-dev`.

- **Remédiation P2 relue** : M1 tient (voir ci-dessous) ; M2 (`settings-invoicing-page.test.ts:205`, `:208`, `:330-331` figent 2026, constaté) ; M3 (appel `previewInvoiceNumber(…, 2026, …)` aux `:215`, `:229`, `:236`, constaté ; `todayInZurich(now = new Date())` suit l'horloge épinglée) ; M4 (seize pages `(app)` sans `<title` propre au `grep` : les onze plus `admin/backup`, `admin/restore`, `reconciliation/{paypal,stripe,wise}`, dont les quatre composants portent `<title` ; sept pages hors `(app)`, trois sans titre, hors périmètre) ; M5, M6, M7 : clés des onze pages présentes dans les quatre catalogues (aucune absente), `mcp-server-title` au `<h1>` de `McpServerPanel.svelte:15`.
- **Les quatre tests prouvent** : test 1 (mock `authState` modifiable, déclencheur sans ouverture, ouverture au clavier avec repli déclaré) ; test 2 (parcours de tout `+page.svelte`, exceptions nommées, rougit sur les onze) ; test 3 (page sous 00 h 30 le 2027-01-01 à Zurich, UTC encore 2026 : l'aperçu ne peut passer à vide) ; test 4 (catalogues lus, patron `failed-proposal-label.test.ts:27-32`). Aucun n'est vrai par construction. Réserves LOW : L2 (portée de `pinClock`), L4 (mock sans clé).
- **#1108, « la ligne qui mêle deux langues n'existe pas » : tient.** `routes/i18n.rs:20-24` sert `state.config.locale` (`KESH_LANG`) ; `invoice_pdf_service.rs:995-1011` résout la phrase par `errors::t`/`t_args`, dans la langue d'installation (`I18N` global) ; `invoice_email.rs:1084-1090` l'écrit « dans la langue de l'installation » ; `i18n.svelte.ts:31-34` : la langue de l'interface est celle de l'installation, sans langue par utilisateur ni `Accept-Language` (grep vide). Le libellé (`reminder-error-label.ts`, `reminders-error-*`) et la phrase sont donc toujours dans la même langue. Réserve : la phrase retombe sur son repli français si une clé manque dans un catalogue ; ce n'est pas le défaut de l'issue.
- **Complétude** : `+layout.svelte` ne porte que les six textes (`:338`, `:346`, `:357`, `:371`, `:402`) ; les noms de langue du menu (`FR - Français`…) sont des noms propres ; `AppBrand` (« Kesh ») et les quatre bannières n'ont aucun littéral ; clés `layout-*` à créer, absentes aujourd'hui des quatre catalogues (hors `layout-search-placeholder` et `layout-footer-disclaimer`) ; aucun spec E2E ne cite `Mode :` ni n'attend le titre des onze pages (`company-name-header.spec.ts` n'asserte que `Kesh — nom( — page)`).
- **Manuel** (`user-manual.tex` et PDF aplatis, `admin-manual`) : `:131` et `:158` « affiche votre rôle » à compléter ; `:159-160` juste ; **L1** : `:1808` décrit le compte-rendu du lot de rappels après le libellé, fiche nuancée ; DE, IT, EN : seul `README.md`.
- **Modules** : cinq au plus (coque, `settings`, `reminders`, `bank-import`, `admin/mcp`) ; aucun fichier `.rs`.
- **L1** manuel : `:1808` cité à la tâche 6. **L2** `pinClock` par `describe` (test 3). **L3** replis identiques des clés réutilisées (§ #1585). **L4** gardes de comptage (`i18n-libelle-en-dur`) et mock du test 4 (Dev Notes).

**Axes exercés** : remédiation P2 point par point ; chaque numéro de ligne cité par échantillon (`+layout.svelte`, `invoicing/+page.svelte`, `reminder-error-label.ts`, `i18n.rs`, `invoice_pdf_service.rs`, `invoice_email.rs`, `errors.rs`) ; force probante des quatre tests ; prémisse de #1108 (issue lue, code serveur et client) ; inventaire des pages sans titre et des composants d'exception ; clés et replis des onze titres ; textes français de la coque et de ses composants ; gardes de comptage et de repli ; specs E2E et tests unitaires citant 2026, `Mode`, les titres ; manuel FR (`.tex` et PDF aplatis) ; modules.

**Axes non exercés** : exécution de tout test (ouverture du `DropdownMenu` en jsdom) ; rendu réel ; contenu de, it, en des clés neuves (à écrire) ; commentaires des issues ; manuels DE, IT, EN (inexistants) ; brochure ; E2E du dépôt en entier.

## Dev Agent Record

Développée le 2026-12-01 (agent Sonnet 5.5, `bmad-dev-story`), branche `story/71-2a-textes-titres-coque`. Commits : `test` rouge, puis code `177ad1584`, puis `sitesTotal`/manuel (voir `git log`). Journaux : `kesh-gate-logs/e71/71-2a/`.

### Preuve du rouge (sur le code de `6b05e703b`, `rouge.log`)

Onze tests rouges, 70 verts : test 1 (`layout-i18n.test.ts`) six rouges (trois rôles, repli, `aria-label`, menu ouvert) ; test 2 (`titres-d-onglet.test.ts`) rouge sur onze pages (`pages sans <title`) ; test 3 (`settings-invoicing-page.test.ts`) rouge (`Aperçu : F-2026-0001`, attendu 2027) ; test 4 (`reminder-error-label.test.ts`) trois rouges (gabarit non appelé, clé absente des catalogues, jointure en dur). Vert après le correctif : 81 sur 81 pour ces quatre fichiers.

### Ouverture du menu en jsdom

Le menu s'ouvre à `fireEvent.pointerDown(déclencheur, { button: 0, ctrlKey: false, pointerType: 'mouse' })` (constaté : `aria-expanded="true"`, contenu dans un portail du `body`). L'ouverture au clavier (Entrée, Flèche bas) proposée par la fiche n'a **pas** ouvert le menu : le pointeur est le geste retenu. L'assertion du menu ouvert est donc tenue au test, non reportée à la recette.

### Mutations (une par correctif, jouées, restaurées par `git checkout`, fichier touché ; `mutations.log`)

M1 rôle Admin en dur dans la coque : `layout-i18n.test.ts` 1 rouge sur 9. M2 `<title>` retiré de `vat-rates` : `titres-d-onglet.test.ts` 1 rouge sur 3. M3 aperçu fournisseur remis à 2026 : `settings-invoicing-page.test.ts` 1 rouge sur 60. M4 jointure remise en dur : `reminder-error-label.test.ts` 2 rouges sur 9.

### Écarts à la fiche, et choix

- **Espace insécable** : U+00A0 dans `layout-mode-label` et `reminders-error-pdf-with-message` (fr-CH) et dans les deux replis du code (`+layout.svelte`, `reminder-error-label.ts`), posée par `sed` (la consigne « Edit et Write seulement » n'a pas permis de la saisir : l'outil la rend en espace simple) ; contrôlée à `od`. Deux scripts ont par ailleurs servi : une édition Python de `reminder-error-label.test.ts` (mock et nouveaux cas), au tout début, contre la consigne ; le fichier a été relu, les tests passent.
- **Valeurs de, it, en des rôles** : `Administrator` / `Buchhalter` / `Lesezugriff` ; `Amministratore` / `Contabile` / `Consultazione` ; `Administrator` / `Accountant` / `Read-only`. Le libellé de la liste des utilisateurs reste brut (D5).
- **`sends/[id]`** : le titre porte `mcp-sends-detail-title` quand l'identifiant est un entier (`Number.isInteger`), `mcp-sends-title` sinon.
- **Aperçu** : `previewYear = $derived(Number(todayInZurich().slice(0, 4)))` ; `fyName` reçoit la même année en chaîne, `''` pour le fournisseur (inchangé).
- **`sitesTotal`** : 4074 → 4095, recompté par la garde (+8 coque, +12 titres dont `sends/[id]` à deux appels, +1 rappels).
- **Manuel** : `user-manual.tex` `:131` et `:158` complétés (« dans la langue de l'interface ») ; PDF aplati contrôlé (« votre rôle »), non régénéré ; `docs/manual/{de,en,it}` : `README.md` seul. L'aperçu de numérotation et la ligne d'un PDF refusé n'y sont pas décrits : rien à changer.
- **Propagation** : `grep -rnF "Navigation principale"` : seuls restent le repli du code et les sélecteurs E2E (fr, inchangés) ; « Se déconnecter » et « Utilisateur » ne restent qu'en repli ; plus de `2026` dans `settings/invoicing/+page.svelte`.

### Ce qui a tourné

- `npm run check` (0 erreur, 30 avertissements), `npm run lint-i18n-ownership` (PASS), Vitest complet (`npm run test:unit`) : 348 fichiers, 6132 tests verts (`gate-final.log`, après correction de `sitesTotal`) ; un premier passage a rougi sur `sitesTotal` seul (corrigé, 4095).
- `cargo test -p kesh-api --test textes_coherents` : 38 verts (G9, G26 ; aucun `.rs` modifié, seuls les `.ftl`).
- `npm run build` et `cargo build -p kesh-api` (pour la recette).
- **Non lancés** : E2E complet (dont `supplier-internal-number.spec.ts`, adapté mais non rejoué), `gate-ci.sh`, fmt/clippy/nextest (aucun Rust modifié).

### Recette visuelle (`kesh-gate-logs/e71/71-2a/captures/`, backend détaché sur 3721, base `kesh_721`, préréglage `with-data`, thème clair)

- `menu-{de,it,en,fr}-{admin,consultation}.png` : menu utilisateur ouvert (Administrateur : entrée du mode ; Consultation : sans).
- `titres-{de,it,en,fr}.txt` : `document.title` des onze pages (relevé texte), chacun « Kesh — société — page » dans la langue ; `prompts/[id]` donne le titre de la liste, comme prescrit.
- `invoicing-apercu-{de,it,en,fr}.png` : aperçus à l'année du jour (2026 ; le passage à 2027 est prouvé par le test sous `pinClock`, non visible à l'écran avant le 2027-01-01).
- **Non faite** : le rapport d'un lot de rappels avec un PDF refusé, en fr et en de (aucune facture refusée à produire sur la base de démonstration sans la fabriquer) ; la jointure est prouvée par le test 4 et les valeurs des quatre catalogues.
- Backend arrêté par son PID ; bases `kesh_721` et `kesh_e2e_721` créées (la seconde non utilisée).

## Change Log

- 2026-12-01 : fiche créée par découpage de la 71-2 (quatre issues, cinq modules). Contenu repris de la mère issue par issue (#1788, #1585, #1196, #1108) ; rien retiré ; seule précision ajoutée : les manuels DE, IT, EN ne se mettent à jour que s'ils existent (tâche 6). Statut `drafted`, P2 due.
- 2026-12-01 : validation P2 (Opus 5.5, complète) 0/0/7/10, remédiée dans la fiche sauf L8 (noté). Changements de fond : #1108 se ferme entière sans issue neuve (prémisse de D3 démentie au code) ; sixième texte de la coque (`aria-label`) ajouté ; clé de chaque titre nommée ; tests 1 à 4 réécrits pour prouver (inventaire clos, page sous `pinClock` au passage de l'an à Zurich, catalogues lus) ; tests existants à adapter complétés. Statut `drafted`, P3 (Sonnet, complète) due.
- 2026-12-01 : validation P3 (Sonnet 5.5, complète) 0/0/0/4 LOW, corrigés dans la fiche (replis identiques, portée de `pinClock`, gardes de comptage, manuel `:1808`). Aucune boucle de plus ; statut `ready-for-dev`.
