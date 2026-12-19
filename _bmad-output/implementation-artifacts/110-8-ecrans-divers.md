# Story 110-8-ecrans-divers : cinq défauts d'écran sans règle métier (bilan, dialogue de clôture, interlocuteurs, réconciliation sur écran étroit, bulles d'aide)

Status: drafted

*Fiche rédigée le 2026-12-19 (Opus 5.5, pour l'orchestrateur), workflow `bmad-create-story`, sans développement. Tête de l'Epic 110 : `b82b2b769` (contient l'Epic 108). Branche de développement prévue : `story/110-8-ecrans-divers`. Fichier d'epic : `_bmad-output/planning-artifacts/epic-110-corrections-0271.md`. Release visée : **v0.27.1**, **sans migration**. Issues (toutes milestone v0.27.1) : **#1890** (P3, `technical-debt`), **#1963** (P4, `bug`), **#1335** (P4, `bug`), **#1192** (P4, `bug`), **#2105** (P3, `technical-debt`). Lot **sans risque** (§ *Cadence*) : aucune règle métier changée, aucune migration, aucun changement de contrat de l'API ; une issue qui révélerait en cours de route un vrai défaut sort du lot et suit son propre chemin.*

**Décision de Guy du 2026-12-19 (Q1)** : l'Epic 110 part de la branche de l'Epic 108, ce qui lève l'attente sur #2105 (`ReconciliationProposals.svelte`, touché par la 108-3).

## Story

En tant que comptable, je veux que le bilan écrive son total « passifs et capitaux propres », que le dialogue « Préparer la clôture » tienne dans son cadre, que le formulaire des interlocuteurs d'un contact ne coupe plus en silence un texte collé trop long, et que le manuel dise honnêtement quel écran Kesh demande, afin que l'affichage ne soit plus un doute ; et, en tant que développeur, que la lenteur de la liste des propositions soit mesurée dans un vrai navigateur avant d'être corrigée.

## Règle de splitting (à lire d'abord)

Modules de production touchés, comptés selon CLAUDE.md (crate, ou domaine du frontend) : frontend `reports` (#1890), frontend `fiscal-years` (#1963), frontend `contacts` (#1335), `kesh-api` (#1335, un message de refus), `kesh-i18n` (catalogues de #1890), et **frontend `reconciliation` seulement si la mesure de #2105 révèle une lenteur réelle**. **Cinq, six si #2105 se corrige** : **au-dessus de cinq, la règle demande de scinder**. Décision de la fiche : **#2105 se mesure d'abord (T4) et, si la lenteur est réelle et demande du code, sort vers une story à part (110-8b)** ; la 110-8 reste alors à cinq. Si la mesure ne montre rien dans un vrai navigateur, #2105 se ferme avec la preuve et reste à cinq aussi. **Signal déclaré au Project Lead** (§ *Questions*).

## Ce qui se lit au code (`b82b2b769`)

| Issue | État au code | Décision |
|---|---|---|
| **#1890** (bilan) | `frontend/src/lib/features/reports/BalanceSheetView.svelte` : trois totaux, « Total actifs » (`:179`), « Total passifs » (`:223`), « Total capitaux propres » (`:297`, `totalEquityAll = totalEquity + retainedEarnings + equityResult`, `:61-70`), aucune somme. La grille a deux colonnes (`lg:grid-cols-2`, `:142`) : actifs, passifs, puis une section Capitaux propres sur toute la largeur (`lg:col-span-2`, `:~232`). **Les exports ont déjà la ligne** : CSV `Total passifs + capitaux propres` (`crates/kesh-report/src/csv.rs:473`, à plat ; les variantes groupées aux tests `:2576`, `:2598`) et PDF (`pdf.rs:1098-1108`, libellé composé des deux étiquettes de la locale). **Le défaut est l'écran seul.** | **retenue** (frontend seulement) |
| **#1963** (dialogue) | `routes/(app)/settings/fiscal-years/+page.svelte:822` : `<Dialog.Content class="max-h-[85vh] overflow-y-auto sm:max-w-2xl" data-testid="fiscal-year-checks-dialog">` ; `dialog-content.svelte` pose `grid … w-full sm:max-w-sm` : l'enfant d'une grille a `min-width: auto`, le tableau de `RevaluationPanel.svelte:373-374` (`overflow-x-auto` autour de `<table class="w-full text-xs">`) élargit la colonne. **Cause probable de l'issue, non essayée** : à mesurer (T2). | **retenue**, correction **locale** à ce dialogue (D2) |
| **#1335** (interlocuteurs) | `features/contacts/ContactPersonsManager.svelte:148-152` : `maxlength` 70 / 70 / 100 / 320 / 50 sur prénom, nom, fonction, email, téléphone du seul formulaire d'ajout. Le serveur borne les cinq (`crates/kesh-api/src/routes/contact_persons.rs:23-26`, validation `:~93-130`) : prénom et nom `Prénom / nom : maximum 70 caractères`, fonction `Fonction : maximum 100 caractères`, téléphone `Téléphone : maximum 50 caractères` ; **l'email trop long est refusé avec « Format d'email invalide »** (`:108-111`) : **le message ne dit pas le maximum**. L'écran affiche le motif du serveur (`errorMessageOf`, `ContactPersonsManager.svelte:74-76`). Le manuel promet pour le carnet d'adresses : « plus longs, même collés, ils sont refusés, jamais coupés, le message dit le maximum » (`carnet-d-adresses.tex:18`). | **retenue** : retirer les cinq `maxlength` **et** corriger le message de l'email (D3) |
| **#1192** (réconciliation sur téléphone) | **Ce n'est pas la page de réconciliation** : la coque de toute l'application impose `min-w-[1280px]` (`routes/(app)/+layout.svelte:322`, depuis la première story d'interface, `8a7592313`). Aucune page sous `(app)` ne tient sur 390 px. Le manuel ne dit nulle part que Kesh demande un écran large (`grep "1280\|écran large"` vide dans `docs/manual/fr`). | **retenue**, variante « le manuel le dit » (D4) ; aucun code |
| **#2105** (bulle par ligne) | `ReconciliationProposals.svelte:1315-1349` : une `Tooltip.Root` + `Trigger` + `Content` par ligne qui porte *Régler des factures…* (`{#if canGroup(p)}`, Story 101-9b). Le test « V4 — au plafond » rend 500 lignes dans jsdom (`ReconciliationProposals.test.ts:1228-1241`, délai porté à 30 s par la 101-9c). **Mesure dans un vrai navigateur : jamais faite.** | **retenue pour la mesure** (T4), la correction se décide sur les chiffres (D5) |

## Décisions

**Prises par l'orchestrateur à la rédaction (Guy les défait s'il le veut)**
- **D1 — #1890 : place et texte.** Une dernière ligne **sous la section Capitaux propres**, sur toute la largeur, au même gabarit que « Total capitaux propres » (`border-t font-semibold`), libellée **« Total passifs et capitaux propres »** (texte de l'issue), valeur `totalLiabilities + totalEquityAll` (`Big`, comme `totalEquityAll`), **rendue dans les deux vues** (à plat et par groupes) et **jamais pour un bilan vide** (même condition que les autres totaux). Clé neuve `reports-total-liabilities-and-equity`, quatre locales (FR « Total passifs et capitaux propres », DE « Total Passiven und Eigenkapital », IT « Totale passivi e patrimonio netto », EN « Total liabilities and equity »). **Les exports ne changent pas** (déjà la ligne, « + » au lieu de « et » : formulation différente, **acceptée** : sans effet sur les nombres ; si Guy veut l'uniformiser, c'est une story à part). L'équation rompue (`equationHolds` faux) garde son avertissement rouge existant (`:~304`) : la ligne montre alors un total différent de « Total actifs », ce qui est exact.
- **D2 — #1963 : correction locale.** `grid-cols-[minmax(0,1fr)]` (ou `min-w-0` sur l'enfant) **sur ce dialogue seulement**, pas dans `dialog-content.svelte` : ce composant sert une dizaine de dialogues dont la mise en page n'est pas mesurée ; le changer commun est une story de socle. **À mesurer d'abord** (T2) : si la piste ne corrige pas, la cause se cherche (le tableau du panneau de réévaluation, la largeur de `FiscalYearChecks`).
- **D3 — #1335 : refus clair, borne au serveur d'abord.** Les cinq `maxlength` partent ; le serveur borne déjà chaque champ. **Le message de l'email trop long dit le maximum** (« Email : maximum 320 caractères », séparé de « Format d'email invalide », qui reste pour le format) : seul changement de `kesh-api` de la story, **un message**, sans changement de code d'erreur ni de contrat. Le texte collé reste à l'écran, le motif s'affiche sous le titre « Personnes de contact » (comportement existant).
- **D4 — #1192 : le manuel, non le code.** Rendre l'application utilisable sur 390 px est un chantier de coque (menu, tableaux, dialogues : toutes les pages), hors d'un lot sans risque ; l'issue offre elle-même « ou le manuel dit qu'elle demande un écran large ». **Une phrase** au manuel (chapitre *Premiers pas* ou *Bienvenue*), et la **consigne de largeur** (1280 px) y est écrite : « Kesh est conçu pour un écran d'ordinateur d'au moins 1280 pixels de large ; sur un téléphone, la page défile horizontalement. » **L'issue #1192 se ferme avec cette phrase**, ou se retitre « Application : utilisable sur écran étroit » (CR, hors lot) si Guy veut le chantier : c'est une décision de produit, **Q1**.
- **D5 — #2105 : mesurer, puis trancher.** Mesure dans Chromium (Playwright, base de démonstration à 500 lignes avec *Régler des factures…* sur chacune, `performance.now()` autour du rendu de la liste, trois essais, avant/après une variante sans bulle par ligne) ; **seuil de décision** : si le rendu de la liste dépasse **300 ms** de plus qu'une ligne sans bulle, une **bulle partagée** (une `Tooltip.Root`, déplacée sur le survol et le focus) est écrite dans la 110-8b ; sinon l'issue **se ferme avec les chiffres** et la fiche note le résultat. Dans les deux cas, le délai de 30 s du test jsdom reste (ne pas y toucher).

## Critères d'acceptation

1. **#1890** : bilan non vide, à plat et par groupes : une ligne « Total passifs et capitaux propres » sous les capitaux propres, valeur = total passifs + total capitaux propres (comptes physiques + résultat reporté + résultat de l'exercice) ; **égale à « Total actifs »** quand l'équation tient ; bilan vide : aucune ligne ; équation rompue : la ligne diffère et l'avertissement rouge reste. Quatre locales ; exports inchangés (CSV et PDF, tests existants verts).
2. **#1963** : à 1440 px, dialogue « Préparer la clôture » d'un exercice qui porte des comptes en devise à réévaluer : le texte d'aide du contrôle « Relevés bancaires de fin d'exercice » est lisible en entier, le bouton entier, aucun défilement horizontal du dialogue (`scrollWidth <= clientWidth` mesuré). Les autres dialogues de la page ne bougent pas.
3. **#1335** : un texte de 71 caractères collé dans *Prénom* est conservé à l'écran, **refusé** par le serveur avec « Prénom / nom : maximum 70 caractères », affiché, sans rien couper ; même chose pour la fonction (101), le téléphone (51) ; **l'email de 321 caractères** : « Email : maximum 320 caractères » (neuf) ; un email de forme invalide garde « Format d'email invalide ».
4. **#1192** : la phrase est au manuel (§ T5) ; `grep "1280"` du manuel la trouve ; aucune ligne de code de présentation changée.
5. **#2105** : la mesure est écrite au Dev Agent Record (trois essais, ms, navigateur, version) ; la décision de D5 appliquée (issue fermée avec les chiffres, ou 110-8b ouverte).
6. **Manuel** : § T5. **Recette visuelle** : § T6. **Notes de version** : ci-dessous.

## Tâches

*Tests rouges d'abord, commités rouges, quand il y a un test à écrire.*

- **T0 (étape 0).** Reprendre l'Epic 110 ; relire chaque ligne citée contre l'arbre fusionné (108-2 touche `contacts/+page.svelte`, 108-3 `ReconciliationProposals.svelte`) ; consigner au Dev Agent Record.
- **T1. #1890** : test Vitest de `BalanceSheetView` (`BalanceSheetView.test.ts`) rouge (ligne absente), puis la ligne et la clé i18n × 4 ; **décomptes i18n** (`sitesTotal` de `i18n-keys.test.ts`, gardes) relevés par le gate, non additionnés ; `npm run lint-i18n-ownership`.
- **T2. #1963** : **mesurer d'abord** dans Chromium (`scrollWidth` du dialogue avant), puis la correction locale (D2), puis la mesure après ; test Vitest de présence de la classe si le patron existe (`gabarit-inventory.test.ts`, `tableaux-inventory.test.ts` à relire : ils inventorient peut-être les dialogues) ; captures.
- **T3. #1335** : test Vitest de `ContactPersonsManager` (aucun `maxlength` sur les cinq champs) et test `contact_persons_e2e.rs` (l'email de 321 caractères rend le message du maximum, le format invalide garde le sien) rouges, puis le code ; chercher `maxlength` dans le même fichier ET le reste de `features/contacts/` (`grep -n maxlength`) : un site oublié est un finding.
- **T4. #2105** : la mesure de D5 (script jetable dans `kesh-gate-logs/e110/s110-8/`, rien de commité), consignée ; décision appliquée.
- **T5. Manuel** (tâche « manuel » : **chaque règle visible**, une fois). (1) `rapports-comptables.tex` § Bilan (`:41-60`, la phrase « avec les totaux Actifs, Passifs et Capitaux propres », `:46`, se complète) : le bilan se termine par la ligne **Total passifs et capitaux propres**, égale au total des actifs quand les comptes tiennent, et **ne dit pas** que l'écran la porte seule (les exports l'ont déjà : le dire une fois) ; (2) `carnet-d-adresses.tex:18` et `:64-72` : les personnes de contact suivent les mêmes bornes (prénom et nom 70, fonction 100, email 320, téléphone 50), **refusées, jamais coupées, le message dit le maximum** ; (3) `premiers-pas.tex` (ou `bienvenue-dans-kesh.tex`) : l'écran demandé (1280 px au moins) ; (4) `exercices-comptables.tex:26-44` : rien à changer si le dialogue seul se corrige (à confirmer à la lecture). **PDF aplati avant de greper** ; aucun PDF commité.
- **T6. Recette visuelle** (contrôles visibles changés) : captures dans `kesh-gate-logs/e110/s110-8/` (`avant-apres.html`), thème clair, base de démonstration, 1440 px : le bilan (à plat, par groupes, équation rompue si une base le permet), le dialogue de clôture avant/après, le formulaire d'ajout d'une personne avec un texte trop long et le refus affiché.
- **T7. Gates** : ciblé entre deux passes (`npm run check`, Vitest ciblé, `cargo nextest run -E 'binary(contact_persons_e2e)'`, `binary(textes_coherents)` pour le manuel) ; gate complet au push ; E2E complet au dernier commit de code. **T8. Validation** (*Review Iteration Rule* ; prompts qui nomment le manuel, PDF compris) et revue de code.

## Notes de version (pour le CHANGELOG, v0.27.1)

> **Écrans** : le bilan affiche désormais une ligne **Total passifs et capitaux propres** ([#1890](https://github.com/guycorbaz/kesh/issues/1890)) ; le dialogue *Préparer la clôture* ne coupe plus son contenu à droite ([#1963](https://github.com/guycorbaz/kesh/issues/1963)) ; le formulaire des personnes de contact ne coupe plus en silence un texte trop long : il le refuse en disant le maximum ([#1335](https://github.com/guycorbaz/kesh/issues/1335)). Le manuel dit que Kesh demande un écran d'au moins 1280 pixels de large ([#1192](https://github.com/guycorbaz/kesh/issues/1192)).

*Aucune migration, aucun code d'erreur neuf, un message de refus précisé : `c`, sans ⚠️. #2105 : interne.*

## Angles morts assumés (cas rares écrits, non codés)

- Les exports du bilan écrivent « Total passifs + capitaux propres » (signe plus), l'écran « Total passifs et capitaux propres » : même nombre, deux formulations.
- #1963 : un exercice à très nombreux comptes en devise garde un tableau qui défile horizontalement **dans** le dialogue (`overflow-x-auto`) : voulu.
- #1192 : l'application n'est pas utilisable sur téléphone ; le manuel le dit, rien n'y change.

## Fichiers touchés (prévus)

Production : `frontend/src/lib/features/reports/BalanceSheetView.svelte` ; `frontend/src/routes/(app)/settings/fiscal-years/+page.svelte` ; `frontend/src/lib/features/contacts/ContactPersonsManager.svelte` ; `crates/kesh-api/src/routes/contact_persons.rs` (un message) ; catalogues i18n des quatre locales ; **si D5 le décide : `ReconciliationProposals.svelte` (110-8b)**. Tests : `BalanceSheetView.test.ts`, `ContactPersonsManager.test.ts`, `crates/kesh-api/tests/contact_persons_e2e.rs`, `i18n-keys.test.ts` (décompte). Manuel : `rapports-comptables.tex`, `carnet-d-adresses.tex`, `premiers-pas.tex`. **Aucun** fichier de `kesh-report` (exports inchangés). Aucune migration.

## Dépendances

Epic 108 (dans la branche de départ) : 108-2 touche `contacts/+page.svelte` (autre fichier que `ContactPersonsManager.svelte`), 108-3 `ReconciliationProposals.svelte`, tous deux déjà intégrés. **Epic 55** (navigation, contributeur) cite `BalanceSheet` : à signaler à l'agent de Beat (une ligne de plus au bilan). **110-2** : `contact_persons.rs` écrit au journal, la 110-2 en change la signature d'acteur ; le message de D3 est une autre ligne du même fichier, **à reprendre à la fusion** (garder les deux).

## Questions au Project Lead

- **Q1 (#1192).** L'écran étroit : je recommande **la phrase au manuel** (D4) et la fermeture de l'issue, la coque entière n'étant pas utilisable sur téléphone (`min-w-[1280px]`, `(app)/+layout.svelte:322`) ; si tu veux que Kesh se lise sur un téléphone, c'est un chantier de coque à ouvrir en demande de changement, hors de cette release. La fiche suit la recommandation sauf avis contraire ; elle ne retient pas le départ de la story.
- **Q2 (règle de splitting).** Six modules possibles (§ *Règle de splitting*) : la fiche sort #2105 vers une 110-8b **seulement si** la mesure l'exige. Une 110-8b ajouterait une story à l'epic (onze au lieu de dix, au-dessus de la borne de huit à dix) : à ta décision si le cas se présente.

## Change Log

- 2026-12-19 — Fiche rédigée (Opus 5.5). Prémisses lues au code : **#1890 : l'écran seul manque la ligne**, CSV et PDF l'ont déjà (le kickoff laissait « si l'export suit » ouvert) ; **#1192 n'est pas un défaut de la réconciliation mais de la coque** (`min-w-[1280px]`) ; **#1335 : l'email trop long reçoit un message qui ne dit pas le maximum**, contre ce que promet le manuel (`carnet-d-adresses.tex:18`) : un message à corriger dans `kesh-api` (le kickoff ne prévoyait que le frontend) ; **#2105 jamais mesuré hors jsdom**. Modules : cinq, six si #2105 demande du code (D5, Q2). **Boucle de validation neuve** : aucune passe n'a tourné. Statut `drafted`.

## Dev Agent Record

### Agent Model Used

*(à remplir)*

### Debug Log References

*(à remplir : journaux dans `kesh-gate-logs/e110/s110-8/`)*

### Completion Notes List

*(à remplir)*

### File List

*(à remplir)*
