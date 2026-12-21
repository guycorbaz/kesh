# Story 112-2 : documentation du dépôt, commentaires, gardes de textes (lot sans risque ; #1137 sans objet, #1943 sortie du lot)

Status: done

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, pour l'Epic 112 (`epic/112-nettoyage`). Le code se lit sur la branche de la 0.28.0 (`kesh-rel0280`, tête `ad81a4500`), le développement part de `main` après l'entrée de la 0.28.0. Étape 0 faite : les treize issues (douze après la sortie de #1943, voir *Sorties du lot*) et leurs commentaires relus (`gh api`, lecture seule), chaque prémisse cherchée au code **actuel** (`audit_acteur_garde.rs` est celui de la 110-2, tête `05182f80c`). Rien n'a été compilé ni exécuté pour cette fiche (`cargo` interdit) : aucune des mutations ci-dessous n'a encore été vue rouge, et la durée de 12,8 s de #1136 n'est pas remesurée. Lot **sans risque** : aucun code de production fonctionnel, aucune migration, aucun changement de contrat ; commentaires, planning, guide de l'API, tests et gardes.*

## Sorties du lot

- **#1943 sort du lot** (décision de l'orchestrateur du 2026-12-21, à confirmer par Guy). *Motif* : l'issue réunit des gardes (faisables sans décision) et deux points qui attendent Guy : commiter les PDF anglais de la brochure et de la fiche technique (`questions-guy.md`, **Q4**), écrire `make fr brochure-en datasheet-en` au point 4-bis de `CLAUDE.md` (**Q5**). La règle « une issue, une release » interdit de la résoudre par morceaux sur deux releases : elle ne se fait **ni en partie ni ici** tant que Guy n'a pas répondu aux questions 4 et 5 ; elle reste ouverte, intacte, et suit un chemin à part (story de correction ou reprise dans une release ultérieure, une fois les réponses connues). Le § 7 de cette fiche, sa tâche et son critère d'acceptation sont retirés ; les relevés de l'étape 0 qu'il portait sont gardés en note au § 7 pour la story qui reprendra l'issue.
- **#1137** reste au lot : fermée par la preuve de M4 (§ 10).

*Nombre d'issues de la fiche après la sortie : 12.*

## Story

En tant que mainteneur de Kesh,
je veux que la documentation du dépôt et les commentaires disent ce que le code fait, que les gardes de textes lisent les fichiers qu'elles prétendent lire, et que la garde des acteurs du journal d'audit éprouve ses deux sens,
afin qu'aucune phrase fausse ni aucune garde muette ne subsiste dans les fichiers qui servent de référence.

## Ce qui se lit au code (`ad81a4500`)

| Issue | Prio | État au code | Décision |
|---|---|---|---|
| **#1274** | P4 | Les 16 sites de l'issue **ont disparu** (`git grep -nE '\bStor(y|ies) [0-9]+[-.][0-9]+' docs/api-external.md docs/manual` ne rend plus ceux de 2026-11-18). Restent **16 sites neufs** (numéros de ligne relevés sur la branche de release, décalés de deux lignes sur `main` ; ventilation identique : à rejouer à l'étape 0) (15 sur une ligne, un coupé sur deux) dans `docs/api-external.md`, de la même classe : `Story 81-1c` ×8 (`:1996, :2369, :2396, :2401, :2412, :2451, :2578` et une autre), `Story 81-6` (`:2419`), `Story 83-3b` (`:2707`), `Story 83-4a` ×4 (`:2414, :2444, :2502, :2651`, plus `:2638` coupé sur deux lignes), `Story 47-1` (`:1983`). Les commentaires `.tex` (`mise-a-jour-de-kesh.tex:304, :328`, `comptes-bancaires.tex:73`, `reconciliation-bancaire.tex:128`) ne sont pas dans le PDF. | **retenue**, sites réactualisés (§ 1) |
| **#1427** | P3 | Faux, à corriger : `architecture.md:274`, les deux schémas (`:91-100`, `:675-682`), `:719` et `:778` ; `epics.md:275` (ARCH-11) et `:973`. `architecture.md:271-272` (graphe) est juste sur `kesh-qrbill` mais incomplet sur `kesh-report` (§ 2). **Pas des défauts** : `epic-8.md:24` (« kesh-import (publishable, zero internal deps) » : `kesh-import` n'a aucune dépendance interne, `Cargo.toml`), `epics.md:1056` et `:1281` (import, payment : vrai), `CLAUDE.md:39` (import seul), `README.md` (aucune phrase). | **retenue**, sites corrigés (§ 2) |
| **#1794** | P4 | Quatre sites vivants, lignes dérivées : `i18n-literal-reader.test.ts:80, :127`, `i18n-literal-reader.js:275`, `i18n-keys.test.ts:2219` (**et non** `:1456`). Les symboles existent : `navGroups` (`routes/(app)/+layout.svelte:100`), `navTestid` (`:314-315`, qui porte le `href.replace`). | **retenue** (§ 3) |
| **#1139** | P3 | La phrase est à `invoice.rs:41-42` et se **vérifie** : à la Story 5.4 (commit `8b1e479a1`), `mark_invoice_paid_handler` posait `paid_at = req.paid_at.unwrap_or_else(\|\| chrono::Utc::now().naive_utc())` (`routes/invoices.rs:820-822` à ce commit) : sans date du client, **l'instant UTC courant**, heure comprise. Aujourd'hui, les trois écrivains posent minuit. | **retenue** : reformuler avec la preuve (§ 4) |
| **#1384** | P4 | `amount-entry-centimes.ts:12-14` cite « 10.01000 » comme refusé par le client « même quand le serveur l'accepterait ». Faux pour les frais de rappel : `validate_fee` appelle `scale_within(fee, 2)` (`dunning_levels.rs:82-88`, `limits.rs:36-38` : `value.scale() <= max_scale`), et « 10.01000 » garde l'échelle 5. Le module sert aussi `settings/dunning/+page.svelte`, `reminder-fee.ts` et `settings/invoicing/+page.svelte`. | **retenue** (§ 5) |
| **#1942** | P3 | G19 (`textes_coherents.rs:2222-2271`) ne lit que `raw.githubusercontent.com`. Site : **41** `releases/download/v0.28.0/` (10 fichiers), **2** `blob/v0.28.0/` (`website/issues.html`, `website/en/issues.html`), **2** `gcorbaz/kesh:0.28.0` (`website/installer.html:77`, `website/en/install.html:77`) ; tous égaux à `\keshVersion` (`kesh-style.sty:76`, `0.28.0`) aujourd'hui. | **retenue** (§ 6) |
| **#1943** | P3 | **Sortie du lot** (voir *Sorties du lot* ; Q4 et Q5 de `questions-guy.md`). Constats de l'étape 0 conservés au § 7. | **sortie** |
| **#2044** | P3 | `MULTI_SOCIETE` (`textes_coherents.rs:1851-1869`) n'a pas « deux sociétés » (la ligne `(?:autre|seconde|deuxième) société` ne le couvre pas). **Deux occurrences légitimes** à assumer : `lettrage-et-postes-ouverts.tex:115` et `carnet-d-adresses.tex:42` (« deux sociétés d'un même groupe », des contacts, non une promesse de plusieurs sociétés). Total actuel `MULTI_SOCIETE_TOTAL = 15` (`:1973`). | **retenue** (§ 8) |
| **#1995** | P4 | Prémisse vraie : `i18n-libelle-en-dur.test.ts` (1 519 lignes) ne cite pas `sr-only` ; son en-tête dit déjà qu'elle ne voit ni nœud de texte de balisage ni tableau. **Aucun** texte `sr-only` en dur aujourd'hui (relevé à rejouer). | **retenue, variante simple** : écrire la limite (§ 9) |
| **#1134** | P4 | Vraie : `sonde_i` (`audit_acteur_garde.rs:933`) éprouve l'**ajout** (`compte faux`, `NON DÉCLARÉE`) ; la branche « référence ÉVANOUIE » (`ecarts_references`, `:632-637`) n'a **aucune** sonde (`grep -n ÉVANOUIE` : `:634`, `:678`, `:806` ; seule la dernière est éprouvée, par `sonde_b`, et pour `SITES`). `chaque_site_de_raison_finale_a_sa_liste_de_references` (`:740-754`) n'a ni sonde ni mutation. | **retenue** (§ 10) |
| **#1135** | P4 | Vraie : en-tête `:72-74` (« les colonnes `Raison` et `appelant` … ne sont pas lues par une assertion »). La raison choisit les sites qui exigent une liste (`:743-745`), et `chaque_entree_cite_son_appelant` (`:757-770`) vérifie l'appelant non vide. Ce qui n'est pas contrôlé : leur **vérité**. | **retenue** (§ 10) |
| **#1136** | P4 | Vraie au code : `references_de` rappelle `source_assainie(brut)` et `fonctions_par_ligne` **pour chaque entrée** (`:589-590`), 57 entrées de `REFERENCES` (`:317-411`) sur toutes les sources de production (188 fichiers `*.rs` sous `crates/*/src`). **12,8 s non remesurées ici.** | **retenue** (§ 10) |
| **#1137** | P4 | **Sans objet par preuve** : `admin_pat_denied_e2e::block_declares_exactly_the_listed_couples` (`admin_pat_denied_e2e.rs:310-350`) compte les constructeurs de méthode **dans le bloc `admin_routes`** (borné par `MARKER_BEGIN`/`MARKER_END`, `admin_block()` `:201-211`) et exige `total == ADMIN_COUPLES.len()` : déplacer un handler hors du bloc fait passer le total de 1 en dessous de la liste. `REFERENCES` garde un compte de 1 (une seule fonction de routeur, `LIB`/`ROUTEUR` `:416-417`) et ne voit pas ce déplacement : c'est la seconde garde qui le voit. | **fermée par preuve** : une mutation et une phrase (§ 10, tâche 10d) |

## § 1 — #1274 : numéros de story du guide de l'API

Le défaut est le même que celui de l'issue (la règle du `CLAUDE.md` : les documents de l'intégrateur ne nomment que des numéros de release), mais les sites ont changé. À l'étape 0 : `grep -nE '\bStor(y|ies)\s*$|\bStor(y|ies) [0-9]+[-.][0-9]+' docs/api-external.md` (le `\s*$` attrape `Story` en fin de ligne, `:2638`, dont le numéro suit à la ligne). Pour chaque site : **retirer** la mention quand la release est déjà écrite à côté (« *depuis la v0.27.0, Story 83-4a* » devient « *depuis la v0.27.0* »), sinon la remplacer par la release qui a livré le comportement, **établie** par `git log -S"<fragment>" --oneline -- docs/api-external.md` puis `git tag --contains <commit>` (jamais devinée ; une release non encore taguée s'écrit avec son numéro provisoire, à ajuster à la release). Attention : `git tag --contains` et `merge-base --is-ancestor` ne prouvent rien ici, la release entre dans `main` par squash ; comparer le **contenu** (`git grep <fragment> v0.27.0 -- docs/api-external.md`). Vérifié le 2026-12-20 : `git diff v0.27.0 origin/main` est vide, les Epics 81 à 84 et 104 sont dans la 0.27.0.

Garde (« si c'est raisonnable », issue) : dans `textes_coherents.rs`, un test refuse `\bStor(?:y|ies)\s+\d+[-.]\d+` dans `docs/api-external.md` et dans les chapitres `.tex` **hors commentaires** (`manuel::sans_commentaires`) ; sonde sur texte fabriqué (avec, sans, sur deux lignes, dans un commentaire `%`). Les commentaires `.tex` ne sont pas touchés (non publiés dans le PDF : angle mort écrit). Compte avant : 16 ; après : 0.

## § 2 — #1427 : « zéro dépendance interne » ne vaut que pour `kesh-import` et `kesh-payment`

Faits : `kesh-qrbill` dépend de `kesh-core` (`crates/kesh-qrbill/Cargo.toml:12`, Story 22-1) ; `kesh-report` dépend de `kesh-core`, `kesh-db`, `kesh-qrbill`, `kesh-vat` (`kesh-report/Cargo.toml:8-15`) ; `kesh-import` et `kesh-payment` n'ont aucune dépendance `kesh-*`. `kesh-qrbill/README.md` et `lib.rs:3` le disent déjà.

Sites à corriger, **un par un, lus avant d'écrire** : `_bmad-output/planning-artifacts/architecture.md:274` (« Crates publiables (`kesh-import`, `kesh-payment`, `kesh-qrbill`) : zéro dépendance interne » : séparer `kesh-import` et `kesh-payment` (aucune dépendance interne) de `kesh-qrbill` (`kesh-core` seul) ; le texte voisin `:270` « Dépendances croisées » donne déjà la source), les deux schémas `:91-100` et `:675-682` (sortir `kesh-qrbill` du cadre « indépendants » ou l'annoter), `:719` et `:778` (« indépendantes (zéro dépendance vérifiée) »), `_bmad-output/planning-artifacts/epics.md:275` (ARCH-11), `:479` (« kesh-qrbill (crate publiable indépendante) ») et `:973` (« zéro dépendance sur kesh-core »). **`architecture.md:271`**, dit « déjà juste » ci-dessus, est **incomplet** : il donne `kesh-report` dépendant de `kesh-core` et `kesh-db` seulement ; `:272` dit déjà que `kesh-report` dépend aussi de `kesh-qrbill`, mais `kesh-vat` manque (`crates/kesh-report/Cargo.toml:15`) : **ajouter `kesh-vat`** (non `kesh-qrbill`) dans le même geste. **Les décisions d'origine** `architecture.md:78-79` (décisions 6 et 7, « crates autonomes ») ne se réécrivent pas : ce sont des décisions datées ; une note d'une ligne les renvoie à `:270-274`. Contrôle : `grep -rniE "zéro dépendance|zero internal|publiable ind" _bmad-output/planning-artifacts README.md CLAUDE.md docs` ne laisse que des phrases **vraies** (import, payment), la liste des lignes gardées et leur raison va au Dev Agent Record.

## § 3 — #1794 : le nom du symbole remplace le numéro de ligne

Quatre commentaires : `i18n-literal-reader.test.ts:80` (« `routes/(app)/+layout.svelte:154` » → « la table `navGroups` de `routes/(app)/+layout.svelte` »), `:127` (« `…:241` écrit `href.replace(/^\\//, '')` » → « `navTestid` de `routes/(app)/+layout.svelte` écrit … »), `i18n-literal-reader.js:275` (même remplacement), `i18n-keys.test.ts:2219` (« table `i18nKey` du menu principal » : `navGroups`). Sondes de contrôle : `grep -rnE "\+layout\.svelte:[0-9]+" frontend/src frontend/tests frontend/scripts` rend **4 lignes avant, 0 après** ; `grep -n "navGroups\|function navTestid" "frontend/src/routes/(app)/+layout.svelte"` rend les deux symboles (ils n'ont pas bougé) : sinon, nommer le symbole qui existe.

## § 4 — #1139 : ce que posait la Story 5.4

`crates/kesh-db/src/entities/invoice.rs:41-42` : « Une facture marquée payée avant les lignes de règlement (Story 5.4, avant la v0.12) peut porter l'heure de l'époque. » Preuve lue : le gestionnaire de la Story 5.4 (`git show 8b1e479a1:crates/kesh-api/src/routes/invoices.rs`, `:818-823`) posait `paid_at` à `req.paid_at.unwrap_or_else(|| chrono::Utc::now().naive_utc())` : **l'instant UTC courant** quand le client n'envoyait pas de date ; le `UPDATE invoices SET paid_at = ?` est à `repositories/invoices.rs:1060` de ce commit. Réécrire la phrase en conséquence, **sans** mot « époque » ni numéro de story : « Une facture marquée payée avant l'arrivée des lignes de règlement, sans date donnée, porte l'instant UTC de ce marquage, heure comprise. » La borne « avant la v0.12 » se **vérifie** (`git tag --contains <commit des lignes de règlement>` : première release ; sinon la phrase ne porte pas de version). Un commentaire de doc : aucun test ; critère de fin : `grep -n "heure de l'époque" crates` vide.

## § 5 — #1384 : ce que le serveur accepte, et refuse

`frontend/src/lib/features/journal-entries/amount-entry-centimes.ts:12-14` : retirer « 10.01000 » de la liste des formes que le serveur accepterait. **Établir au code** (le développeur lit `Decimal::from_str` de `rust_decimal` et la grammaire du journal) quelles formes hors de `readJournalAmount` le serveur accepte réellement avant de les écrire : l'issue annonce « 1e3, .5, 5. et -0 » ; ce relevé de revue **se vérifie**, non se recopie. Le paragraphe garde sa phrase : ce que le client refuse d'avance vaut « même quand le serveur l'accepterait » **pour les seules formes établies**, et ajoute que « 10.01000 » est refusé des deux côtés (`scale_within`, `dunning_levels.rs:82-88`). Commentaire seul : `npm run test:unit` reste vert sans nouveau test.

## § 6 — #1942 : G19 contrôle les trois autres formes du site

Étendre `les_url_raw_du_depot_pointent_sur_la_version_publiee` (ou un test frère, plus lisible) à : `releases/download/(v[0-9.]+)/`, `guycorbaz/kesh/blob/(v[0-9.]+)/` et `gcorbaz/kesh:([0-9]+\.[0-9]+\.[0-9]+)` ; **périmètre** : `website/` (`.html`, `.md`) et `README.md` seulement (les manuels citent légitimement d'anciennes images, `mise-a-jour-de-kesh.tex`) ; la version attendue est `version_des_manuels()` (`:2208-2220`). **Les gabarits `kesh:X.Y.Z` de `README.md:112` et `website/README.md:28` ne sont pas des versions** : le motif exige trois nombres. Positifs : au moins 40 `releases/download`, 2 `blob`, 2 images lues (les comptes du § précédent), sinon la garde est muette. Sondes sur texte fabriqué (version juste, version périmée, gabarit `X.Y.Z`, `latest`).

## § 7 — #1943 : sortie du lot (relevés conservés pour la story qui la reprendra)

Aucune tâche dans cette story. Relevés de l'étape 0, à rejouer au moment de la reprise : `manuels_fr()` (`textes_coherents.rs:88-95`), `G4-ter` (`:699`) et `G25_DOCUMENTS` (`:3227`) ne lisent que `fr/marketing-brochure.tex` et `fr/datasheet.tex` ; G19 et G26 lisent déjà l'anglais (`:2237` ; `chemins_versionnes()` à `:3769`) ; `G25_CATALOGUES` (`:3201`) a un motif anglais ; `docs/manual/en/datasheet.tex:66-67` dit « One key per company » (à classer avant d'élargir G18). `MULTI_SOCIETE` porte déjà le motif anglais `\bcompanies\b` (`:1862`).

## § 8 — #2044 : « deux sociétés »

Ajouter à `MULTI_SOCIETE` le seul motif français `(?i)deux (?:sociétés|entreprises)`. Pas de motif anglais `\btwo companies\b` : `MULTI_SOCIETE` porte déjà `(?i)\bcompanies\b` (`:1862`), qui couvre « two companies » (le double compte fausserait `MULTI_SOCIETE_TOTAL`), et `documentation_utilisateur()` (`:1820-1841`) ne lit aucun texte anglais. Les deux sites légitimes entrent à `MULTI_SOCIETE_ASSUME` avec des fragments **distincts** (un fragment doit se trouver **une seule fois** par document, `:2000-2006`) : lire les deux phrases (`lettrage-et-postes-ouverts.tex:115`, `carnet-d-adresses.tex:42-43`) et choisir un extrait propre à chacune. `MULTI_SOCIETE_TOTAL` : **15 + 2 = 17** si aucun autre site n'apparaît (à recompter depuis le test, avec l'historique de l'en-tête `:1954-1972` prolongé d'une ligne datée). Sonde : « deux sociétés de l'installation » rougit, « deux sociétés d'un même groupe » (assumée) non.

## § 9 — #1995 : la garde des libellés en dur écrit sa limite

Variante simple (l'issue admet « ou écrire cette limite en tête de la garde »). Dans l'en-tête de `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`, tableau « Ce qu'elle voit, et ce qu'elle NE PEUT PAS voir », ajouter une ligne : « texte réservé aux lecteurs d'écran (`class="sr-only"`) écrit en dur dans le balisage | ❌ non | nœud de texte de balisage, comme `<Dialog.Title>…` : « Close » est resté en anglais dans tous les dialogues jusqu'à la v0.26.0 (#1727) » (un commentaire de code peut citer une issue ; le guide de rédaction des manuels ne vaut pas ici). Sonde que le texte neuf est vrai : `grep -rnE 'sr-only' frontend/src --include=*.svelte -A2` rejoué, chaque élément `sr-only` lu : tous portent `{i18nMsg(...)}` ; le résultat (« aucun cas ») va au Dev Agent Record. **Étendre la garde** (sonde rouge) change ce qu'elle voit : hors lot.

## § 10 — #1134 à #1137 : la garde des acteurs

Le fichier est celui de la 110-2 ; chaque prémisse a été relue contre lui (tableau ci-dessus).

- **#1134 (a)** : extraire de `chaque_site_de_raison_finale_a_sa_liste_de_references` une fonction pure `sites_sans_liste(sites, references) -> Vec<String>` ; le test la rappelle sur `SITES` et `REFERENCES`. Sonde : une table fabriquée dont un site `Systeme` n'a pas d'entrée rend un écart ; un site `Definition` sans entrée n'en rend pas (`Definition` est exempté, `:743`).
- **#1134 (b)** : sonde de la branche « référence ÉVANOUIE » : une `liste` qui déclare `("autre.rs", "f", 1)` que le `code` ne relève pas fait dire à `ecarts_references` « référence ÉVANOUIE … liste 1, code 0 ». Sonde jumelle `sonde_b` pour `SITES` existe (`:797-808`).
- **#1135** : reformuler `:72-74` en : « les colonnes `Raison` et `appelant` de [`SITES`] sont **lues** (la raison choisit les sites qui exigent une liste de références ; l'appelant doit être non vide, `chaque_entree_cite_son_appelant`) ; ce qui n'est pas contrôlé, c'est leur **vérité** : elle tient à la liste close, à la relecture et à la date de la table. »
- **#1136** : assainir chaque fichier **une fois** : une structure `SourceLue { fichier, assainie, fonctions }` bâtie une fois par `chaque_fonction_de_raison_finale_a_ses_references_closes` (et par `sonde_i`, qui passe ses sources fabriquées par le même constructeur) ; `references_de` lit cette structure. **Critère de fin** : les écarts rendus par les deux tests sont **identiques** avant et après (aucun écart sur le dépôt ; `sonde_i` inchangée, mêmes assertions) ; le temps du test, mesuré avant et après par `cargo nextest run -E 'test(chaque_fonction_de_raison_finale_a_ses_references_closes)'` (journal `kesh-gate-logs/e112-2/`), baisse **d'au moins un facteur 5** ; sinon dire pourquoi (cause lue, non devinée) et ne pas fermer l'issue.
- **#1137 (sans objet, par preuve)** : (d) mutation M4 : déplacer une ligne `.route(...)` de `admin_routes` vers `comptable_routes` dans `lib.rs` (hors des marqueurs de l'`admin_block`) ; **attendu** : `admin_pat_denied_e2e::block_declares_exactly_the_listed_couples` rougit (total un de moins que `ADMIN_COUPLES`), `audit_acteur_garde::chaque_fonction_de_raison_finale_a_ses_references_closes` reste verte (compte 1) ; les deux résultats vont au Dev Agent Record. Puis **une phrase** à l'angle mort 8 (`:116-124`) : « Le déplacement d'un handler d'`admin_routes` vers `comptable_routes` garde son compte à 1 : c'est `admin_pat_denied_e2e::block_declares_exactly_the_listed_couples` qui le voit (le bloc admin compte un constructeur de moins). » Si la mutation ne rougit **pas** le second test, la prémisse de l'issue est vraie : la fiche repasse en validation (Change Log), et le remède de l'issue (rattacher chaque référence de `lib.rs` à son routeur) est une story à part.

## Critères d'acceptation

1. **AC1 (#1274)** : `grep` du § 1 vide dans `docs/api-external.md` ; garde du § 1 verte et rouge sur sonde ; chaque release écrite est établie (preuve par `git tag --contains`, au Dev Agent Record) ; le défaut distinct, s'il existe, est ouvert en issue (non corrigé ici).
2. **AC2 (#1427)** : les sites du § 2 corrigés, les sites vrais gardés avec leur raison ; la décision 6 et 7 renvoie à `:270-274`.
3. **AC3 (#1794)** : `grep -rnE "\+layout\.svelte:[0-9]+" frontend/src frontend/tests frontend/scripts` vide ; chaque symbole nommé existe.
4. **AC4 (#1139)** : le commentaire de `invoice.rs` dit l'instant UTC du marquage, sans « époque » ; la borne de version est établie ou absente.
5. **AC5 (#1384)** : « 10.01000 » ne figure plus parmi les formes acceptées par le serveur ; chaque forme restante est établie au code.
6. **AC6 (#1942)** : G19 contrôle les trois formes sur `website/` et `README.md` ; sondes vertes ; M1 rouge.
7. **AC7** : *supprimé* (#1943 sortie du lot).
8. **AC8 (#2044)** : « deux sociétés » rougit hors des deux sites assumés ; total recompté et daté ; M2 rouge.
9. **AC9 (#1995)** : l'en-tête de la garde dit sa limite pour `sr-only`.
10. **AC10 (#1134-#1137)** : une sonde par sens (M5, M6 rouges) ; l'en-tête dit la vérité des colonnes ; test des références mesuré avant et après ; #1137 fermée par la preuve de M4 et sa phrase.
11. **AC11** : aucun code de production fonctionnel touché : `git diff --stat` ne nomme, hors `docs/` et `_bmad-output/`, que `crates/kesh-api/tests/{textes_coherents,audit_acteur_garde}.rs`, le commentaire de `crates/kesh-db/src/entities/invoice.rs`, les trois commentaires frontend du § 3 et `amount-entry-centimes.ts` (doc-comment) ; aucun PDF commité.

## Tâches (tests d'abord)

- [x] **0. Étape 0** : rejouer les greps des §§ 1 à 10 ; ils doivent redonner les tableaux ci-dessus ; sinon corriger la fiche (Change Log) avant d'écrire. Lire `git tag --contains` pour #1274 (§ 1) et #1139 (§ 4).
- [x] **1. Tests rouges d'abord** : sondes de #1134 (a) et (b) (rouges contre un `ecarts_references` dont on retire la boucle des évanouies, M5, puis contre une assertion retirée, M6) ; garde de #1274 (rouge sur les 16 sites) ; G19 étendue (rouge sur une version périmée fabriquée) ; sonde « deux sociétés ».
- [x] **2. #1274** : sites du § 1 ; garde verte.
- [x] **3. #1427** : sites du § 2 ; `grep` de contrôle.
- [x] **4. #1794** : quatre commentaires (§ 3).
- [x] **5. #1139** : commentaire de `invoice.rs` (§ 4). **#1384** : doc-comment (§ 5).
- [x] **6. #1942** : G19 étendue (§ 6).
- [x] **7.** *(supprimée : #1943 sortie du lot.)*
- [x] **8. #2044** : § 8.
- [x] **9. #1995** : ligne d'en-tête (§ 9).
- [x] **10. #1134 à #1137** : (a) et (b) de #1134 ; (c) `#1135` ; (d) #1136 ; (e) #1137 par M4.
- [x] **11. Manuel (règle « toute règle visible s'écrit au manuel »)** : aucune règle visible de l'utilisateur ne naît ni ne change ; **ce que la story écrit** : (i) la règle « le guide de l'API et les manuels ne nomment aucune story » (déjà au `CLAUDE.md` ; la garde du § 1 la tient) ; (ii) le guide de l'API ne perd aucun refus, aucune borne ni aucun code en retirant un numéro de story : relire chaque phrase retouchée contre le code. `.tex` : aucun fichier de chapitre ne change.
- [x] **12. Propagation (grep du symptôme)** : `\bStor(y|ies) [0-9]`, `zéro dépendance`, `+layout.svelte:[0-9]`, `époque`, `10.01000`, `deux sociétés` sur tout le dépôt (code, fiches, doc-comments, tests, quatre catalogues, manuels, site) ; traiter tout site de la classe.
- [x] **13. Contrôles et gate** (ci-dessous), Dev Agent Record, File List, Notes de version.

## Mutations (code de production : aucun ; gardes et sondes)

- **M1** : mettre `v0.26.1` dans un `releases/download` de `website/index.html` : G19 étendue rougit, en nommant fichier et ligne.
- **M2** : retirer `(?i)deux (?:sociétés|entreprises)` de `MULTI_SOCIETE` : la sonde (et le compte 17) rougit.
- **M3** : réintroduire `Story 81-1c` dans `docs/api-external.md` : la garde du § 1 rougit.
- **M4** : § 10, (e).
- **M5** : retirer la boucle des « références évanouies » de `ecarts_references` : la sonde #1134 (b) rougit.
- **M6** : retirer l'`assert!` de `chaque_site_de_raison_finale_a_sa_liste_de_references` (ou la fonction pure qui le porte) : la sonde #1134 (a) rougit.
- Après chaque `cp`/`mv` d'une mutation, toucher le fichier : cargo garde le binaire muté.

## Contrôles

- **Rust** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(textes_coherents) | binary(audit_acteur_garde) | binary(admin_pat_denied_e2e) | binary(configuration_transmise) | binary(mcp_matrice_manuel)'` (sous `scripts/mem-guard.sh`, verrou `flock` du gate).
- **Frontend** (trois commentaires, un doc-comment) : `cd frontend && npm run check && npm run lint-i18n-ownership && npm run test:unit && npm run build`.
- **Manuel** : aucun chapitre ne change ; le guide de l'API relu contre le code (une phrase retouchée = une lecture du code).

## Gate adapté aux fichiers touchés

- Entre deux passes : le gate ciblé de la rubrique précédente.
- Clôture : gate complet (`kesh-api` : tests de garde) ; l'E2E complet reste exigé à la clôture par le fichier d'epic (aucun écran ne change : la suite doit rester aux sept échecs attendus de la KF-029, jugés fichier par fichier). La base se remet à zéro avant le gate complet.
- **Recette visuelle** : aucun contrôle visible ; rien à capturer.

## Notes de version (numéros de release, pour le CHANGELOG)

- Pas d'effet pour l'utilisateur, aucune migration, aucun changement de contrat. **Guide de l'API** : les mentions de numéros de story sont retirées au profit des versions. Outillage interne (non à écrire au CHANGELOG) : garde du site étendue (liens de version), garde des acteurs du journal d'audit éprouvée dans ses deux sens et plus rapide.

## Angles morts assumés (les cas rares s'écrivent)

- Les commentaires `.tex` qui citent une story (`mise-a-jour-de-kesh.tex:304, :328`, `comptes-bancaires.tex:73`) ne sont pas dans le PDF : non touchés.
- G19 étendue ne lit ni les manuels (historique d'images légitime) ni les gabarits `X.Y.Z`.
- La garde « Story N-N » ne voit pas un numéro sans le mot « Story » (`83-4a` seul) : relu à la revue.
- Les gardes anglaises ne lisent que les motifs déjà écrits en anglais : G4-ter reste française.

## Hors périmètre

- #1943 (Q4 et Q5 de `questions-guy.md`), en entier. Étendre la garde des libellés à `sr-only` (§ 9). Rattacher chaque référence de `lib.rs` à son routeur (§ 10).
- Epics 70 et 80 (kickoff) touchent `textes_coherents.rs` : arbitrage à la fusion (le second arrivé reprend l'autre) ; **112-1** touche aussi ce fichier (G29 (d), garde « frais de rappel ») : 112-1 d'abord.

## Change Log

- 2026-12-20 — Fiche rédigée (Sonnet 5.5). Écarts avec les issues, lus au code : #1274 : les 16 sites de l'issue n'existent plus, 16 sites neufs de la même classe ; #1427 : trois sites de l'issue ne sont pas des défauts (`epic-8.md:24`, README, `CLAUDE.md:39`), cinq autres s'ajoutent ; #1794 : le numéro de `i18n-keys.test.ts` a dérivé (`:1456` → `:2219`) ; #1139 : la phrase se vérifie (`Utc::now()`) ; #2044 : deux sites légitimes à assumer ; #1943 : G19 et G26 lisent déjà l'anglais ; #1137 : sans objet (`admin_pat_denied_e2e` voit le déplacement), à prouver par M4 ; #1134, #1135, #1136 : prémisses vraies sur le fichier de la 110-2.
- 2026-12-21 — **Passe P1 (Opus 5.5), remédiée** (Sonnet 5.5). Décompte de la fiche : 13 → **12 issues** (#1943 sort, décision de l'orchestrateur du 2026-12-21, à confirmer par Guy : règle « une issue, une release », en attente de Q4 et Q5). Corrigés : V1-112-2-1 (sortie de #1943 : § 7, AC7, tâche 7 et Notes de version retirés) ; V1-112-2-2 (motif `\btwo companies\b` retiré : `\bcompanies\b` existe à `:1862`, `documentation_utilisateur()` ne lit pas l'anglais) ; V1-112-2-3 (`epics.md:479` ajouté ; `architecture.md:271` incomplet : `kesh-qrbill` et `kesh-vat` manquent, `Cargo.toml:15` lu) ; V1-112-2-4 (lignes : `chemins_versionnes()` `:3769`, `G25_DOCUMENTS` `:3227`, `G25_CATALOGUES` `:3201`, sites de `api-external.md` décalés de deux). Réfutés : aucun. Prémisses relues au code : `textes_coherents.rs:1851-1869`, `epics.md:479`, `architecture.md:271`, `crates/kesh-report/Cargo.toml:15`.
- 2026-12-21 — **Passe P2 (Sonnet), remédiée** (Sonnet 5.5). Décompte de la fiche inchangé : **12 issues**. Corrigés : V2-112-2-1 (version 0.28.0 au § 6 : 41, 2, 2 recomptés, `kesh-style.sty` à 0.28.0) ; V2-112-2-2 (`architecture.md:271` : seul `kesh-vat` manque, `:272` porte `kesh-qrbill`). Réfutés : aucun. Prémisses relues au code : `architecture.md:270-272`, `kesh-report/Cargo.toml:15`, `grep -rhoE "releases/download/v[0-9.]+/" website README.md`.
- **2026-12-21 — Passe P3 ciblée (Haiku) sur 5fcee5b47 : aucun finding sur cette fiche. **Validation terminée** (P1 Opus 5.5, P2 Sonnet, P3 ciblée Haiku).** Statut : ready-for-dev.

## Dev Agent Record

*Développement du 2026-12-21 (Sonnet 5.5, `bmad-dev-story`), branche `story/112-2-documentation-et-gardes` partie de `epic/112-nettoyage` à `72662c307`.*

### Étape 0

Fusion de `origin/epic/112-nettoyage` : « Déjà à jour » (sans objet). Prémisses relues : `grep` des 16 sites « Story » de `docs/api-external.md` (lignes `:540`, `:1985`, `:1998`, `:2371`, `:2398`, `:2403`, `:2414`, `:2416`, `:2421`, `:2446`, `:2453`, `:2504`, `:2580`, `:2640-2641`, `:2653`, `:2709` : mêmes sites que la fiche, mêmes décalages) ; `+layout.svelte:[0-9]` : 4 lignes (`i18n-literal-reader.js:275`, `.test.ts:80, :127`, `i18n-keys.test.ts:2219`) ; `invoice.rs:41` ; `amount-entry-centimes.ts:12-14`. Rien n'a bougé. Un écart : `MULTI_SOCIETE` voit **trois** sites « deux sociétés », non deux (le troisième, `factures-fournisseurs-et-paiements.tex:1091-1092`, est la proposition de fournisseur : deux contacts d'un même groupe) ; total **18** (15 + 3), non 17.

### Issues traitées, preuve de chacune (pour fermeture à la fusion)

- **#1274** : 16 sites « Story N-N » retirés, puis, à la revue P1 (R1-1), les 24 numéros nus restants (22 « depuis la 88-1b » → v0.27.0 ; « écarts de 84-3a » → renvoi au § « Les décomptes déposés » ; « 39-11a2 » retiré) ; la garde lit aussi la forme nue `NN-Nx` (faux positifs inventoriés à son doc-comment : classe `[0-9a-f]`, tiret collé, date ISO, plages sans lettre) ; sonde positive. Premier relevé : de `docs/api-external.md` ; garde `les_documents_de_lecteur_ne_nomment_aucune_story` (guide + chapitres `.tex` hors commentaires, `textes_coherents.rs`) et sonde `sonde_des_mentions_de_story`. Releases établies par le contenu, non par `git tag --contains` (squash) : `git grep -c "Story 81-1c\|Story 83-3b\|Story 83-4a\|Story 81-6" v0.26.1 -- docs/api-external.md` vide, `v0.27.0` : présent (toutes les mentions 81-x/83-x ont donc paru en **v0.27.0**) ; « seize colonnes » (Story 47-1) : `git grep -c mirror_account_id` absent de `v0.22.0`, présent à `v0.23.0` (**v0.23.0**). M3 (réintroduire `Story 81-1c`) : rouge, vu.
- **#1427** : `architecture.md` (`:274`, schémas `:91-100` et `:675-682`, `:719`, `:778`, graphe `kesh-report` : `kesh-vat` ajouté ; une note sous la table des décisions 6 et 7 les renvoie à « Dépendances croisées »), `epics.md` (ARCH-11, `kesh-qrbill`, critère « zéro dépendance sur kesh-core »), et la copie `docs/kesh-specifications.txt` (mêmes sites sauf le graphe `kesh-report`, dont la ligne diffère). Gardés (vrais) : `epic-8.md:24, :56, :103, :180` (`kesh-import`), `epics.md:1056, :1281` (import, payment), `CLAUDE.md:39` (import seul), `architecture.md:248-249` (« zéro dépendance externe » du frontend, autre sujet). Contrôle `grep -rniE "zéro dépendance|zero internal|publiable ind" …` : ne reste que le vrai.
- **#1794** : les 4 commentaires nomment `navGroups` / `navTestid` (`+layout.svelte:100`, `:314`, existent) ; `grep -rnE "\+layout\.svelte:[0-9]+" frontend/src frontend/tests frontend/scripts` : 4 avant, **0** après.
- **#1139** : `invoice.rs:41-43` réécrit (« avant l'arrivée des lignes de règlement (v0.12.0), sans date donnée, porte l'instant UTC de ce marquage »). Preuve : `git show 8b1e479a1:crates/kesh-api/src/routes/invoices.rs` `:818-822` (`Utc::now()`) ; les lignes de règlement (migration `20260827000001_invoice_settlements.sql`, commits `784111154`, `419ffc20e`) : `git tag --contains` donne `v0.12.0` en premier ; `git ls-tree` de `v0.11.0` : 0 fichier, de `v0.12.0` : 2. `grep -rn "heure de l'époque" crates` vide.
- **#1384** : `amount-entry-centimes.ts` : « 10.01000 » retiré des formes que le serveur lirait ; formes restantes établies au source `rust_decimal-1.43.0/src/str.rs` (version de `Cargo.lock`) : « .5 » (point sans chiffre devant, `byte_dispatch_u64`), « 5. » (`dispatch_next` sans octet restant : `handle_data` avec `HAS`), « 1e3 » (`Decimal::from_str` retombe sur `from_scientific_lossy`, `decimal.rs:2115`), signes `-` et `+` ; « 10.01000 » garde l'échelle 5 et `scale_within(fee, 2)` (`routes/dunning_levels.rs:91`, `routes/limits.rs:36`) le refuse. `npm run test:unit` vert.
- **#1942** : G19 étendue (`versions_du_site`, `les_liens_de_version_du_site_pointent_sur_la_version_publiee`, `sonde_des_liens_de_version_du_site`) sur `website/` et `README.md` ; positifs 40/2/2 ; gabarits `X.Y.Z` et `latest` non lus. M1 (`v0.26.1` dans `website/index.html:198`) : rouge, nommant fichier et ligne.
- **#2044** : motif `(?i)deux (?:sociétés|entreprises)` ajouté à `MULTI_SOCIETE`, trois fragments assumés (lettrage, carnet d'adresses, proposition de fournisseur), `MULTI_SOCIETE_TOTAL` 15 → **18** (historique de l'en-tête prolongé), sonde `sonde_deux_societes`. M2 (motif retiré) : rouge (`sonde_deux_societes`, et « 15 occurrence(s) du motif, 17 attendues » au journal : M2 a tourné avant le passage de la constante à 18 ; rejouée sur l'état final : `une_installation_une_societe` rougit de même, 15 contre 18).
- **#1995** : ligne ajoutée au tableau d'en-tête de `i18n-libelle-en-dur.test.ts`. Relevé rejoué (script sur tous les `*.svelte` : élément portant `sr-only`, texte avant la balise suivante hors `{…}`) : **37 éléments, aucun texte littéral**.
- **#1135** : en-tête de `audit_acteur_garde.rs` réécrit (colonnes lues ; ce qui n'est pas contrôlé : leur vérité).
- **#1134** : `sites_sans_liste` (fonction pure) + `sonde_p_un_site_de_raison_finale_sans_liste_rougit` ; `sonde_q_une_reference_evanouie_rougit`. M5 (boucle des évanouies neutralisée) : `sonde_q` rouge, `sonde_b` reste verte (autre garde, pour `SITES`). M6 (`sites_sans_liste` rendue vide) : `sonde_p` rouge.
- **#1136** : `SourceLue { fichier, assainie, fonctions }` bâtie une fois ; `references_de` la lit. Écarts rendus identiques (aucun sur le dépôt ; `sonde_i` inchangée dans ses assertions, ses sources passent par `SourceLue::lire`). Durée de `chaque_fonction_de_raison_finale_a_ses_references_closes` : **25,374 s avant** (`kesh-gate-logs/e112-2/avant-1136.log`) → **2,3 s après** (`apres-1.log` : 2,43 s ; reprises : 2,32-2,34 s), soit un facteur ~10 (mesures sous charge de la station, load average ~13 ; la fiche citait 12,8 s non remesurée).
- **#1137** (sans objet par preuve, M4) : `/api/v1/users/{id}/disable` déplacé de `admin_routes` vers `comptable_routes` dans `lib.rs` (restauré ensuite, `git diff` vide) : `admin_pat_denied_e2e::block_declares_exactly_the_listed_couples` **rouge** (« le bloc admin_routes déclare 71 constructeurs de méthode pour 72 couples listés »), `audit_acteur_garde::chaque_fonction_de_raison_finale_a_ses_references_closes` **verte** (2,32 s). Phrase ajoutée à l'angle mort 8. Journal : `kesh-gate-logs/e112-2/mutations.log`.

### Laissé en attente (questions de Guy)

- **#1943** : sortie du lot (Q4, Q13 ; fiche § 7), intacte. **`CLAUDE.md`** non modifié (Q5). Aucune issue du lot n'a révélé de vrai défaut de comportement. Marqueurs de manuel `R1790+` : non utilisés (aucune règle visible ne naît).

### Ce qui a tourné

- `cargo fmt --all -- --check` vert ; `cargo clippy -p kesh-api -p kesh-db --all-targets -- -D warnings` vert (deux `needless_borrow` corrigés en route) ; **gate ciblé** `cargo nextest run -p kesh-api --test textes_coherents --test audit_acteur_garde --test admin_pat_denied_e2e --test configuration_transmise --test mcp_matrice_manuel` vert (146/146) ; relancé sans les deux derniers après les derniers correctifs de clippy (109/109). Frontend : `npm run check` (0 erreur), `npm run lint-i18n-ownership`, `npm run test:unit` (583 fichiers, 10 332 tests) verts ; `npm run build` **non lancé** (commentaires seuls). **Gate complet et E2E non lancés** (l'orchestrateur).
- Propagation : `\bStor(y|ies) [0-9]` hors guide et manuels : `docs/FRONTEND-TENANT-AUDIT.md`, `docs/i18n-glossaire.md` (documents de développeur, hors de la règle de lecteur du `CLAUDE.md`, non touchés). Aucun PDF commité, aucun chapitre `.tex` modifié.

### File List

`docs/api-external.md`, `docs/kesh-specifications.txt`, `_bmad-output/planning-artifacts/{architecture,epics}.md`, `crates/kesh-api/tests/{textes_coherents,audit_acteur_garde}.rs`, `crates/kesh-db/src/entities/invoice.rs` (commentaire), `frontend/src/lib/features/journal-entries/amount-entry-centimes.ts` (doc-comment), `frontend/src/lib/shared/{i18n-literal-reader.js,i18n-literal-reader.test.ts,i18n-keys.test.ts,i18n-libelle-en-dur.test.ts}` (commentaires), cette fiche, `sprint-status.yaml`.

### Change Log (développement)

- 2026-12-21 — Développement (Sonnet 5.5). Écart à la fiche : trois sites « deux sociétés » (total 18, non 17) ; copie `docs/kesh-specifications.txt` corrigée avec `_bmad-output` (même classe).
- 2026-12-21 — **Revue P1 (Opus) : 0/0/2/8, remédiée** (Sonnet 5.5). R1-1 : 24 numéros nus du guide de l'API remplacés, garde étendue à la forme nue, sonde positive et faux positifs inventoriés (le guide et les chapitres passent sans faux positif). R1-2 : commentaire de `amount-entry-centimes.ts` distinguant frais de rappel (refusé) et montant minimal (normalisé, accepté ; `company_invoice_settings.rs:559` lu). R1-3 : midi de l'interface ajouté à `invoice.rs`. R1-4 : `docs/kesh-specifications.txt` : deux notes, `kesh-reconciliation` et `kesh-report` corrigés. R1-5 : G19 lit aussi la version du nom du PDF (sonde, plancher 40), angle mort écrit. R1-6 : vraie sonde (chaque fragment assumé vu par un motif), angle mort anglais écrit. R1-7 : angle mort de l'échange de routes de même méthode écrit. R1-8 : M2 recomptée au journal. R1-9 : majuscule. R1-10 : laissé à l'orchestrateur. Tourné : `cargo fmt --check`, `clippy -p kesh-api -p kesh-db --all-targets -D warnings` verts ; `nextest -p kesh-api --test textes_coherents --test audit_acteur_garde --test admin_pat_denied_e2e` 109/109 (`cible-r1.log`) ; `npm run check` 0 erreur ; vitest `amount-entry-centimes.test.ts` 5/5. Gate complet et E2E non lancés.
- **Issues fermables après P1** : #1274, #1384 (désormais), #1427 (R1-4 faite), #1139 (R1-3 faite), #1794, #1942, #2044, #1995, #1134, #1135, #1136, #1137 ; #1943 reste ouverte. Voir « Tableau » du rapport de passe.
- 2026-12-21 — **Revue P2 (Sonnet) : 0/0/0/2, LOW corrigés, boucle de revue close.** R2-1 : dépendances de `kesh-api` et `kesh-seed` de `docs/kesh-specifications.txt` relevées aux `Cargo.toml`. R2-2 : sonde `ab88-1b x-88-1b` ; mutations du motif (sans l'exclusion du mot, puis du tiret) : rouge deux fois, motif restauré. Tourné : `cargo fmt --check`, nextest `textes_coherents` vert.
- **2026-12-21 — Clôture.** Gate complet sur le serveur d'exécution, run `112-2`, tête 26a561541 : gate-ci 9567 passés, 0 échec, 37 ignorés ; frontend vert ; E2E 858 passés, 7 échecs, exactement les sept de la KF-029 (#97). Statut `done`.
