# Story 71-2b : Frontend — champs qui coupent en silence, montants de la réconciliation à deux décimales (#1337, #1338, #1339, #1020)

Status: drafted

<!-- Fille de `71-2-textes-titres-champs-frontend.md` (découpée le 2026-12-01 : six modules, signal de splitting préventif V3/D6, la 71-2 reste dans la release du 2026-12-04 par décision du Project Lead du 2026-12-01). Épic : `planning-artifacts/epic-71-corrections-0204.md`. Clé `sprint-status.yaml` : `71-2b-champs-coupes-montants`. Sœur : `71-2a-textes-titres-coque.md` (#1788, #1585, #1196, #1108). Les décisions, critères, constats relus et remédiations de la validation P1 de la mère qui concernent ces quatre issues sont repris ici à l'identique ; le texte intégral de la validation reste dans la fiche mère. Fiche mère rédigée le 2026-11-30 (Sonnet 5.5), workflow `bmad-create-story`. Worktree de cette fille : `/home/gcorbaz/devel/kesh-71-2b`, branche `story/71-2b-champs-coupes-montants`, partie de `epic/71-corrections-0204` (celui de la mère, `kesh-71-2-textes-frontend` / `story/71-2-textes-frontend`, ne sert plus). Release visée : vendredi 2026-12-04. -->

**Aucune migration, aucune règle métier changée, aucun changement d'API** : frontend seul ; aucune route du serveur ne bouge, **aucune clé i18n neuve** (le compteur `sitesTotal` de `i18n-keys.test.ts` ne bouge pas). Issues P4 toutes les quatre ; plus #1179 (P4, `technical-debt`), que la story corrige parce qu'elle l'expose (D7).

**Modules touchés en code de production : trois** : `settings` (`settings/projects/+page.svelte`) ; `reconciliation` (`RuleFormModal`, `ManualMatchModal`, `TransactionSplitModal`, `LinkSettlementModal`, `GroupSettlementModal`, `ReconciliationProposals`, `already-booked.ts`) ; `bank-import` (`BankProfileForm.svelte`).

## Story

En tant qu'utilisateur qui colle un texte long dans un champ ou qui rapproche une ligne de relevé, je veux que les champs ne coupent plus mon texte en silence et que les montants du rapprochement s'affichent à deux décimales, afin de ne perdre aucun texte sans le savoir et de lire des montants justes.

## Ce qui se lit au code (`6b05e703b`)

Les quatre défauts existent ; aucun n'est déjà corrigé. Les numéros de ligne des issues ont bougé : ceux ci-dessous sont relus.

### #1337, #1338, #1339 — `maxlength` qui coupe en silence (refus serveur vérifié champ par champ)

| Champ | Site (relu) | Refus serveur explicite |
|---|---|---|
| code de projet (32), nom (150) | `settings/projects/+page.svelte:199`, `:203` | `routes/projects.rs:111-124` (« dépasse 32/150 caractères ») |
| libellé de règle (120), valeur (255) | `reconciliation/rules/RuleFormModal.svelte:176`, `:226` | `routes/reconciliation_rules.rs:212-227` (`label`/`matchValue trop long`) |
| type prestataire (64), e-mail (254) du même formulaire | `:251`, `:274` | `reconciliation_rules.rs:246-267` : même défaut, **inclus** (même fichier, même cause) |
| description (200) du rapprochement manuel et de l'éclatement | `ManualMatchModal.svelte:205`, `TransactionSplitModal.svelte:423` | serveur : écriture manuelle `reconciliation.rs:5190-5193` (`post_manual`) ; éclatement `:1817` (`post_accept`), `:3801` (`accept_one_split`, en `FailedProposal`), `:5629` (`post_split`) ; **client** : le message « description trop longue » existe déjà (`ManualMatchModal.svelte:122-127`, `TransactionSplitModal.svelte:273-278`) mais ne se déclenche jamais, le `maxlength` coupant avant — et celui de `ManualMatchModal` est appelé **sans son argument `max`** (#1179, voir D7) |
| nom de banque (100), motif de fichier (200), format de date (50) | `bank-import/BankProfileForm.svelte:139`, `:157`, `:170` | `kesh-import/src/csv/profile.rs:211` (nom, en caractères), `:311` (motif, **borne en octets**), `:256` (format, borne en octets) ; mappés en `BankCsvProfileValidation` (`bank_profiles.rs:173-178`) |

Les trois issues sont donc de pur frontend : le remède de l'issue (« retirer le `maxlength` quand un refus serveur explicite existe ») s'applique partout, aucune borne serveur à ajouter. Le message du serveur pour le profil et les règles est en français technique (`bank_name length 150 doit être 1..=100`) : il s'affiche déjà aujourd'hui pour les autres refus ; sa traduction est hors story (angle mort, D5).

**Inventaire clos des `maxlength` (validation P2, `grep -rn maxlength frontend/src` à `1298891bf`)** : soixante-quatorze lignes : trente-six dans des `*.test.ts`, treize commentaires hors tests, et **vingt-cinq attributs** (`grep -rn maxlength frontend/src | grep -v '\.test\.ts:' | grep -c 'maxlength='`) = onze retenus ci-dessus + cinq (#1340) + trois (#1005) + cinq (#1335) + un non tracé. Chaque ligne non retenue :
- **commentaires** (rien à faire) : `settings/+page.svelte:351`, `:550`, `:824`, `:911`, `:971` ; `products/+page.svelte:346` ; `contacts/+page.svelte:488`, `:946`, `:1046` ; `bank-accounts/+page.svelte:1343` ; `onboarding/+page.svelte:751` ; `SupplierCreatePanel.svelte:210` ; `bank-accounts/format.ts:88` (doc-comment) ; **tests** : ils asserent l'absence de l'attribut sur des champs déjà traités, ou sa présence sur les champs de #1005 ;
- **portés par #1340** (P4, ouverte, hors Epic 71) : `settings/api-keys/+page.svelte:320`, `products/+page.svelte:707`, `supplier-invoices/+page.svelte:284`, `reminders/DunningPauseDialog.svelte:81`, `settings/fiscal-years/+page.svelte:881` ;
- **portés par #1005** (P4, milestone du 2026-12-11) : description du compte bancaire `bank-accounts/+page.svelte:1337`, `:1622`, `onboarding/+page.svelte:814` (les tests `bank-accounts-page.test.ts:264`, `:276` et `onboarding-bank-step.test.ts:325` asserent `maxlength = 60` à dessein) ;
- **portés par #1335** (P4, milestone du 2026-12-11) : `contacts/ContactPersonsManager.svelte:148-152` (cinq champs) ;
- **non tracé** : `bank-accounts/+page.svelte:1160` (`PROVIDER_ACCOUNT_MAX_CHARS`, compte PayPal/Stripe/Wise, venu avec l'Epic 40 après l'ouverture de #1340) — hors des modules de la story ; **issue à ouvrir par l'orchestrateur** (cette passe n'écrit pas sur GitHub), après la recherche de couverture d'usage.

### #1020 — montants de réconciliation sans deux décimales

Le serveur normalise (`tx.amount.normalize()`, `reconciliation.rs:1598` : `-1450`, `-612.3` ; de même `invoice_amount` et `invoice_total_ttc`, `:1464-1532`) ; l'écran affiche la chaîne brute. **Inventaire clos (validation P2, `grep` des interpolations `amount`/`gap` dans `lib/features/reconciliation/*.svelte` et `*.ts` hors tests)** :
- **ligne de transaction** (`ReconciliationProposals.svelte`) : cellule Montant `:750` ; nom accessible de la case à cocher `:731`, `:741` (argument `amount` des clés `reconciliation-labels-select-transaction*`) ; montant de la candidate `:814` (fournisseur), `:819` (client) et total d'origine `:822` (`invoiceTotalTtc`, argument `total` de `reconciliation-labels-amount-due-of`) ;
- **bilan d'un lot et confirmation** : `already-booked.ts:119` (`describeTransaction`), lue par `describeTx` (`ReconciliationProposals.svelte:155-160`, le bilan d'un lot) et par `AlreadyBookedConfirmDialog.svelte:78` (la confirmation « déjà comptabilisée ») ; `failed-proposal-label.ts:421` (`reconciliation-failed-amount-mismatch`) ne rend **aucun** montant — le « bilan d'un lot » de l'issue est donc entièrement `describeTransaction` ;
- **même cause, fenêtres du rapprochement** : `ManualMatchModal.svelte:179`, `TransactionSplitModal.svelte:369`, `LinkSettlementModal.svelte:213` (transaction), `:299` (`c.amount`), `:300` (`c.gap`), `:361` (`e.amount`), `:380` (argument `gap` de `reconciliation-link-gap-warning`) ;
- **`GroupSettlementModal.svelte:915`** : repli brut quand `decompose` rend `null` ; **traité à part (D8)**.
- **Hors inventaire, déjà formatés** : `GroupSettlementModal.svelte:714` (`displayDue`), `:915` branche `formatUnits`, `:938`, `:944` (`formatSignedUnits`), `CancelReconciliationDialog.svelte:257` (`displayDue`). Les montants saisis (`TransactionSplitModal.svelte:415`, `bind:value`) ne sont pas des affichages.

Fonction commune existante : `formatAmountString` (`lib/features/open-items/open-items-labels.ts:96`, via `formatAmount` `:24` et `formatSwissAmount`, `journal-entries/balance.ts:244` : séparateur des milliers **U+2019** (’), deux décimales, quatre pour une fraction de centime, chaîne illisible rendue telle quelle). Elle s'**importe** depuis `open-items` sans y être modifiée ni déplacée (déplacer la fonction ajouterait un module).

## Décisions

- **D4 (#1337-#1339, #1338).** Retrait des `maxlength` des onze champs du tableau ; le message client existant de `ManualMatchModal` et `TransactionSplitModal` devient atteignable. Pas de compteur de caractères neuf (hors périmètre).
- **D5. Angle mort assumé, sans issue neuve (déjà couvert) :** textes serveur en français technique des refus de profil et de règle (`bank_name length … doit être 1..=100`, `label trop long (max 120 chars)`) — couverts par **#710** (ouverte : les refus `AppError::Validation` écrits en dur dans les routes). *(Les deux autres angles morts de la mère, rôles bruts de `users/+page.svelte` et menu `Langue`, vont à la 71-2a.)*
- **D7 (#1179, validation P2).** Retirer le `maxlength` de `ManualMatchModal.svelte:205` rend atteignable le message `reconciliation-manual-error-description-too-long`, appelé sans son argument `max` (`:123-126`) : avec le catalogue chargé, `i18nMsg` rend la valeur sans substitution, la limite disparaît du texte. La story **corrige ce qu'elle expose** : l'appel passe `{ max: MAX_DESCRIPTION_LEN }` et son repli s'écrit `Description trop longue (max { $max } caractères)` (la valeur fr-CH, `messages.ftl:1775`) ; aucune clé neuve. Commits : `refs #1179`. *Rattacher #1179 à la release (et la fermer par la PR) reste une décision du Project Lead ; à défaut, le correctif voyage tout de même, l'issue se ferme à la release suivante preuve à l'appui.*
- **D8 (#1020, `GroupSettlementModal.svelte:915`).** La fenêtre du règlement groupé a sa propre convention (`displayDue`/`formatUnits`, sans séparateur des milliers : `:714`, `:915`, test `GroupSettlementModal.test.ts:351` « 799.60 »). Le repli `:915` passe par **`displayDue(proposal.transaction.amount)`** (déjà importé, `:61`), comme l'en-tête `:714`, et non par `formatAmountString` : la même cellule ne doit pas changer de notation selon la branche. L'écart de convention entre cette fenêtre et le reste du rapprochement (séparateur des milliers) est un angle mort déclaré, hors #1020. La version de la 71-4 (`60cf40c78`) est déjà dans la branche ; `:915` n'a pas bougé.
- **D9 (#1020, notation).** Le séparateur des milliers est **U+2019** (’), celui de `formatSwissAmount` ; l'issue écrit `-1'450.00` en ASCII par commodité. Tests et AC écrivent `-1’450.00` (ou `'-1’450.00'`).
- **D6. Signal de splitting préventif.** Déclaré au Project Lead par la mère (six modules plus les catalogues) ; **résolu par le découpage** du 2026-12-01 : cette fille touche trois modules, la 71-2a cinq. Aucun cycle de dépendances entre les deux filles : elles ne partagent aucun fichier.

## Critères d'acceptation

*(Numérotation de la mère conservée : les AC1 à AC4 sont à la 71-2a.)*

- **AC5 (#1337-#1339, #1179).** Un texte collé plus long que la borne se lit en entier dans chacun des champs listés, et le refus (serveur ou message client existant) s'affiche ; plus aucun `maxlength` sur ces onze champs. Le message client de l'écriture manuelle dit la limite (« max 200 caractères ») avec le catalogue chargé (D7).
- **AC6 (#1020).** `-1450` s'affiche `-1’450.00` (U+2019, D9), `-612.3` s'affiche `-612.30`, `0.0050` reste à quatre décimales, une chaîne illisible reste telle quelle, sur chaque site de l'inventaire ci-dessus, noms accessibles et arguments de message compris ; `GroupSettlementModal.svelte:915` suit la convention de sa fenêtre (`displayDue`, D8).
- **AC7.** Aucune clé neuve ; aucun fichier de migration, de route ou de crate Rust n'est touché.
- **AC8.** Le manuel est contrôlé contre le code (voir Tâches 3).

## Tests à écrire, et la preuve du rouge

Chaque test se montre **rouge sur `6b05e703b`** avant le correctif (rapport au Dev Agent Record). Numérotation de la mère conservée (les tests 1 à 4 sont à la 71-2a).

5. Tests de composant `settings/projects` (**fichier neuf** : la route n'a aucun test), `RuleFormModal`, `ManualMatchModal`, `TransactionSplitModal`, `BankProfileForm` : **l'attribut est absent** (`expect(champ.hasAttribute('maxlength')).toBe(false)`, après une sonde positive qui trouve le champ par son `data-testid`), un champ par `it` — patron de `contacts-page.test.ts:996-1009` et `settings-page.test.ts:1620-1673`. ⚠️ Une assertion `input.value.length === 201` ne serait **pas rouge** sur la base : dans jsdom, `maxlength` ne contraint pas une valeur posée par programme (commentaire de `contacts-page.test.ts:1003-1004`). Pour les deux modales, le message « trop longue » s'affiche une fois les champs qui le précèdent remplis (contrepartie choisie pour `ManualMatchModal`, `:116-122` ; compte et montant lisible pour `TransactionSplitModal`, `:240-272`) ; pour `ManualMatchModal` (D7), le test lit le message avec un `i18nMsg` mocké qui rend la valeur fr-CH du catalogue et y substitue les arguments (ou qui expose les arguments reçus) : il est rouge tant que `max` manque.
6. `already-booked.test.ts` (**fichier neuf** : `describeTransaction` n'a pas de test direct) et `ReconciliationProposals.test.ts` : `-1450` → `-1’450.00 CHF`, `-612.3` → `-612.30 CHF` ; une fraction de centime et une chaîne illisible (les cas de `formatAmountString`) ; dans `ReconciliationProposals.test.ts`, aussi le nom accessible de la case (`:731`) et la candidate (`600` → `600.00`, `1000` → `1’000.00`). `LinkSettlementModal.test.ts` : `c.amount`, `c.gap`, `e.amount` d'une valeur à plus de trois chiffres.

**Tests existants que la story fait changer (relevés aux validations P1, V2, et P2, à adapter dans le même commit)** : `frontend/tests/e2e/reconciliation-already-booked.spec.ts:153` (`${-Number(amount)} CHF` : « 612.3 CHF » devient « 612.30 CHF ») ; `frontend/tests/e2e/reconciliation-amount-due.spec.ts:171-174` (`normalized(dueCents)` et `normalized(TTC_CENTS)` : la candidate passe à deux décimales) ; `ReconciliationProposals.test.ts:197` (« (600, reste dû sur 1000) » devient « (600.00, reste dû sur 1’000.00) »). **Restent verts, vérifiés** : le bloc de la 58-5 (`ReconciliationProposals.test.ts:1381` et suivantes, qui n'assertent que des classes `pr-4` ; seul son commentaire cite « -1450 CHF », à mettre à jour) ; `ReconciliationProposals.test.ts:1296-1310` (noms accessibles à `100.00` et `50.00`, inchangés par le format) ; `LinkSettlementModal.test.ts:131` (`100.03`) et `:155` (`0.03 CHF`) ; `GroupSettlementModal.test.ts:351` (`799.60`, branche `formatUnits` intouchée, D8) ; `tests/e2e/reconciliation-link.spec.ts:192` (`0.03 CHF`). Le `grep -rn "CHF" frontend/tests/e2e/reconciliation*.spec.ts` ne ramène, outre ceux-là, que des gabarits CAMT (`<Amt Ccy="CHF">`).

## Tâches

1. [ ] Branche déjà posée ; tests rouges (5 et 6) commités avec la preuve du rouge.
2. [ ] #1337-#1339, #1020, #1179 : retraits d'attributs ; argument `max` (D7) ; `formatAmountString` sur chaque site de l'inventaire, `displayDue` à `GroupSettlementModal.svelte:915` (D8). Le « bilan d'un lot » est situé (`describeTransaction`).
3. [ ] **Manuel contre le code** — relu à la validation P2 (PDF aplati, `user-manual.pdf` 0.22.0) : aucune borne des onze champs n'y figure (`grep -F` de « 32 caractères », « 150 », « 120 », « 200 », « 100 », « 50 », « 254 caractères » : vide), rien à corriger pour #1337-#1339. Pour #1020, **un site** : `docs/manual/fr/user-manual.tex:4034` (PDF : « par exemple « 600, reste dû sur 1000 » ») devient « 600.00, reste dû sur 1’000.00 ». `docs/manual/{de,en,it}/` ne portent qu'un `README.md` (contrôlé) : rien à y faire. Aucun PDF commité (règle des fichiers communs).
4. [ ] Propagation : `grep -rn 'maxlength=' frontend/src | grep -v '\.test\.ts:' | wc -l` passe de 25 à **14** ; `grep -rnE '\{[a-zA-Z.\[\]0-9]*\.(amount|gap|invoiceAmount|invoiceTotalTtc)\}' frontend/src/lib/features/reconciliation --include=*.svelte` ne ramène plus que des sites hors inventaire ; arguments `amount:`/`gap:`/`total:` des `i18nMsg` du rapprochement relus.
5. [ ] Recette visuelle, gates (ci-dessous).

## Gates

Gate ciblé en cours de boucle : `cd frontend && npm run check && npm run lint-i18n-ownership && npx vitest run <fichiers touchés>`. Gate complet (Rust, Vitest, `npm run build`) et **E2E complet** à la clôture, au dernier commit de code ; base remise à zéro avant. Commits : `refs #1337`, `#1338`, `#1339`, `#1020`, sans mot-clé de fermeture.

## Recette visuelle

Captures de chaque état touché, thème clair, base de démonstration, hors dépôt : `kesh-gate-logs/71-2b/captures/` — chacun des champs coupés avec un texte collé de 201 caractères et le refus ; ligne de transaction (montant et candidate), confirmation « déjà comptabilisée », bilan de lot, fenêtres d'écriture manuelle, d'éclatement et de rattachement avec `-1’450.00` ; message « Description trop longue (max 200 caractères) ».

## Note de version

*Champs qui ne coupent plus un texte collé ; montants du rapprochement à deux décimales.*

## Dev Notes

- Aucune migration, aucune route, aucun crate Rust, aucune clé i18n neuve.
- Dépendances : aucune avec 71-1, 71-3 ni 71-2a ; **71-4** (close) a touché `reconciliation/GroupSettlementModal.svelte` (#1419, `:929-946`) : sa version (`60cf40c78`) est **déjà dans cette branche** (vérifié : `origin/epic/71-corrections-0204` est ancêtre de `1298891bf`) ; `:915` n'en est pas touché. Si l'epic avance encore, reprendre sa tête avant de modifier ce fichier.
- Pas de CHANGELOG ici ; aucun PDF des manuels commité.

## Validation P1 (reprise de la mère, Sonnet 5.5, 2026-11-30)

Passe P1 de la mère (complète, première passe) : trois MEDIUM et un LOW, tous remédiés ou déclarés. Reprise ici : **V1** (le décompte « quatorze champs » était faux ; recompté depuis le tableau : 2 projets + 4 règles + 1 rapprochement manuel + 1 éclatement + 3 profil = **onze** ; réécrit « onze » aux sites d'AC5 et de D4) ; **V2** (tests existants cassés par #1020, paragraphe ci-dessus) ; **V3** (six modules : résolu par ce découpage, trois modules). **V4** (LOW, espace insécable) est à la 71-2a. Axes exercés de la mère valant ici : réalité de chaque symptôme au code (lignes relues) ; issue déjà corrigée (aucune) ; règle métier, migration, API cachées (refus serveur vérifié champ par champ pour les onze `maxlength`) ; tests existants cassés (grep des montants dans `tests/e2e` et Vitest) ; décomptes (onze champs) ; manuel FR contre le code (tâche 3) ; recette visuelle. Non exercés : manuels DE, IT, EN ; exécution ; `grep` exhaustif des specs E2E sur chaque texte (renvoyé à la tâche 4).

Comme la P1 de la mère a rendu des MEDIUM, la règle d'itération des revues veut une passe de plus : **la P2 (Opus, contexte frais) de cette fille est due** avant le développement.

## Validation P2 (Opus 5.5, contexte frais, 2026-12-01)

Passe complète, au code de `1298891bf` (qui contient `6b05e703b` et la 71-4, `60cf40c78`). **Décompte : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 8 LOW** — tous remédiés dans la fiche ; aucun code de production touché.

| # | Sév. | Constat (lu au code) | Remédiation |
|---|---|---|---|
| P2-1 | MEDIUM | Retirer le `maxlength` de `ManualMatchModal.svelte:205` rend atteignable `reconciliation-manual-error-description-too-long`, appelé sans `max` (`:123-126`) alors que le catalogue l'attend (`fr-CH/messages.ftl:1775`, `{ $max }`) ; `i18nMsg` sans `args` rend la valeur telle quelle (`i18n.svelte.ts:21`) : la story exposerait un message sans sa limite (#1179, ouverte, hors Epic 71). Un test sur le repli serait vert à tort. | D7 : la story passe `{ max }` et aligne le repli ; test 5 sur la valeur du catalogue ; `refs #1179` ; rattachement de #1179 à la release au Project Lead. |
| P2-2 | MEDIUM | Inventaire de #1020 non clos : manquaient le nom accessible de la case (`ReconciliationProposals.svelte:731`, `:741`), la candidate de la ligne (`:814`, `:819`, `:822` — `invoice_amount`/`invoice_total_ttc` normalisés au serveur, `reconciliation.rs:1464-1532`), `LinkSettlementModal.svelte:300` (`c.gap`) et `:380` (argument `gap`) ; et, par suite, le manuel (`user-manual.tex:4034`, « 600, reste dû sur 1000 ») et deux tests existants (`ReconciliationProposals.test.ts:197`, `reconciliation-amount-due.spec.ts:171-174`). | Inventaire réécrit en ensemble clos (sites retenus, sites hors inventaire déjà formatés) ; tâche 3 nomme le site du manuel ; tests à adapter complétés ; grep de propagation avec sonde positive (tâche 4). |
| P2-3 | MEDIUM | Le test 5 prévu (`input.value.length === 201`) ne peut pas être rouge sur la base : jsdom n'applique pas `maxlength` à une valeur posée par programme (`contacts-page.test.ts:1003-1004`) — la « preuve du rouge » exigée serait impossible. | Test 5 réécrit sur l'absence de l'attribut, après sonde positive, au patron des stories 48-13/48-15 ; ordre des contrôles client noté pour les modales. |
| P2-4 | MEDIUM | AC6 et test 6 écrivent `-1'450.00` (apostrophe ASCII) ; `formatSwissAmount` émet U+2019 (`balance.ts:252`) : le test serait rouge après correctif, ou pousserait à changer le formateur commun. | D9 ; AC6, test 6 et recette visuelle écrivent `-1’450.00`. |
| P2-5 | LOW | Refus serveur de l'écriture manuelle mal cité (`:1817`, `:3801`, `:5629` sont l'éclatement) ; le vrai site est `reconciliation.rs:5190-5193` (`post_manual`). | Tableau corrigé. |
| P2-6 | LOW | Le motif de fichier est borné en octets (`profile.rs:311`, `pat.len()`), non seulement le format de date. | Tableau corrigé. |
| P2-7 | LOW | D5 disait « déjà couvert » sans nommer l'issue : c'est #710 (ouverte). | D5 la cite. |
| P2-8 | LOW | `GroupSettlementModal.svelte:915` : `formatAmountString` donnerait à la même cellule deux notations (`formatUnits`, sans séparateur des milliers, sur l'autre branche ; test `:351`). | D8 : `displayDue`, convention de la fenêtre ; écart de convention déclaré angle mort. |
| P2-9 | LOW | Les quatorze attributs et treize commentaires `maxlength` non retenus n'étaient pas justifiés ; `bank-accounts/+page.svelte:1160` (`PROVIDER_ACCOUNT_MAX_CHARS`) n'est couvert par aucune issue. | Inventaire clos des vingt-cinq attributs ; **issue à ouvrir par l'orchestrateur** pour `:1160` (hors modules de la story). |
| P2-10 | LOW | Le « bilan d'un lot » restait à situer au développement. | Situé : `describeTx` → `describeTransaction` ; `failed-proposal-label.ts:421` sans montant. |
| P2-11 | LOW | `already-booked.test.ts` et un test de `settings/projects` n'existent pas ; le bloc 58-5 (`:1381`) était donné comme à adapter alors qu'il n'asserte que des classes. | Fichiers neufs nommés ; 58-5 classé « reste vert » (commentaire seul à reprendre). |
| P2-12 | LOW | L'en-tête nommait le worktree et la branche de la mère ; la note sur la 71-4 demandait de reprendre une version déjà présente. | En-tête et Dev Notes corrigés. |

**Modules en code de production : toujours trois** (`settings`, `reconciliation`, `bank-import`) ; `formatAmountString` s'importe d'`open-items` sans le modifier, #1179 est dans `reconciliation`. Aucune clé neuve, aucune migration, aucune route.

**Axes exercés** : chaque ligne citée relue au code (onze `maxlength`, sites de #1020, lignes des tests) ; refus serveur des onze champs relus, appelants compris (création et modification : `projects.rs:220`, `:273` ; `reconciliation_rules.rs:366-372`, `:487-501`) ; affichage du refus serveur dans chaque formulaire (`formError`, `errorMessageOf`, `errorMessage`) ; inventaire clos `grep -rn maxlength frontend/src` (74 lignes, 25 attributs) et couverture des non-retenus par #1340, #1005, #1335 (lues sur GitHub) ; inventaire clos des montants bruts de `lib/features/reconciliation` (sonde positive du grep) et sérialisation serveur des champs (`normalize`) ; fonction de formatage et son séparateur ; version de `GroupSettlementModal.svelte` après la 71-4 ; tests prévus (rouge possible ?) et tests existants (Vitest et E2E, `grep "CHF"` et par `data-testid`) ; manuel FR, PDF aplati et `.tex`, et présence des manuels DE/IT/EN ; nombre de modules ; dépendances et fichiers communs ; issues déjà couvertes (#1179, #710).
**Axes non exercés** : exécution (aucun test lancé : passe de lecture) ; manuel d'administration et brochure (non concernés : aucun écran d'administration touché) ; comportement réel de Playwright `fill` face à `maxlength` (sans objet une fois l'attribut retiré) ; rendu visuel.

Comme cette passe rend des MEDIUM, **une passe P3 est due** (Sonnet, contexte frais ; complète plutôt que ciblée, D7 ajoutant #1179 au périmètre). Statut laissé `drafted`.

## Change Log

- 2026-12-01 : fiche créée par découpage de la 71-2 (quatre issues, trois modules). Contenu repris de la mère issue par issue (#1337, #1338, #1339, #1020). Statut `drafted`, P2 due.
- 2026-12-01 : validation P2 (Opus 5.5, complète) 0/0/4/8, tous remédiés dans la fiche (P2-1 à P2-12) : #1179 intégrée (D7), inventaire de #1020 clos (sept sites de plus, un site du manuel, deux tests existants), test 5 réécrit pour pouvoir rougir, séparateur U+2019 (D9), repli de `GroupSettlementModal` par `displayDue` (D8), inventaire clos des 25 `maxlength`. Une issue à ouvrir par l'orchestrateur (`bank-accounts/+page.svelte:1160`). Statut `drafted`, P3 due (Sonnet).
