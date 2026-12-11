# Story 98.6 — Un champ de date à la forme suisse : saisi et affiché 04.12.2026

Status: drafted

Epic 100 « Socle de l'interface, suite » (story sortie de l'Epic 98 ; fichier de l'epic d'origine : `planning-artifacts/epic-98-socle-interface.md`, § *Stories*), release visée : v0.27.0 (numéro provisoire). Issue : **#1978** (N9, P4, milestone v0.27.0, `enhancement`). **#1897** (« Champs de date : saisie au format du navigateur… », autres écrans) **garde le déploiement** : elle n'est pas traitée ici. Aucune migration, aucun changement d'API, aucune règle comptable. **Deux libellés neufs**, dans les quatre langues (§ *i18n*).

## Story

En tant que **personne qui tient ses comptes dans Kesh**,
je veux **saisir et lire une date à la forme suisse, `04.12.2026`, quelle que soit la langue de mon navigateur, et pouvoir taper « 4.12.2026 » sans les zéros**,
afin de **ne plus voir un gabarit anglais (« dd/mm/yyyy ») au milieu d'un écran qui écrit partout les dates à la suisse**.

## Vérification préalable

À refaire à l'étape 0 sur la tête de `epic/100-socle-interface-suite` (la fiche est rédigée sur `4747f8aa6`, 98-7 fusionnée, le 2026-12-11).

- **#1978 est ouverte et vraie au code.** Les champs de date des deux écrans pilotes sont des `<input type="date">` du navigateur, habillés par `Input` :
  - Comptes analytiques : `frontend/src/routes/(app)/settings/projects/+page.svelte:382-389` (`project-start`) et `:393-400` (`project-end`), dans un `FormField` (98-5) ;
  - filtres des Factures : `frontend/src/routes/(app)/invoices/+page.svelte:384-397` (`#invoice-date-from`) et `:398-411` (`#invoice-date-to`), sans `FormField`, avec `saisieDeFiltre` et `sortieDeFiltre`.
- **Aucun composant de date n'existe** : `frontend/src/lib/components/ui/` ne porte ni `date-input` ni rien de voisin. `grep -rn 'type="date"' frontend/src --include=*.svelte` (hors tests) : **46 lignes dans 29 fichiers** au 2026-12-11 (`grep -rnF 'type="date"' frontend/src --include=*.svelte | grep -v '\.test\.'` ; dont un **commentaire**, `onboarding/+page.svelte:546`, et la démonstration de `/design-system`, `:244` ; sur tout `frontend/src` : 49 lignes dans 32 fichiers hors tests, les trois fichiers de plus étant des `.ts` dont les occurrences sont des commentaires : `premier-exercice.ts:100`, `date-filtre.ts:4`, `invoice-helpers.ts:116`) ; la garde recomptera **par l'arbre syntaxique**, non par ce `grep`.
- **L'affichage suisse existe déjà** : `formatSwissDate(iso)` (`frontend/src/lib/shared/utils/swiss-date.ts`, rend `JJ.MM.AAAA` d'une date pure `AAAA-MM-JJ` sans fuseau, d'un horodatage à Zurich, le reste tel quel) ; côté serveur `format_swiss_date` (`crates/kesh-report/src/pdf.rs:411`, PDF seulement : **sans objet** ici). Il n'existe **aucune lecture** de `JJ.MM.AAAA` côté frontend (`grep -rn "split('\.')" frontend/src/lib/shared/utils` ne trouve rien de tel) : **l'analyse de la date est à écrire**.
- **Utilitaires de date réutilisés** (`todayLocal()` n'est plus employé : l'année se tape toujours en entier) : `estDateStockable(s)`, **que `swiss-date-parse.ts` importe** (DRY : un seul contrôle de date réelle et de plage d'année, non réécrit), (`date-filtre.ts`, date réelle `AAAA-MM-JJ`, année de 1000 à 9999, plage du serveur) ; `filtreDeLAdresse(brut)` (`date-filtre.ts`, la valeur d'un filtre lue à l'adresse).
- **Doublons écartés** (`gh issue list --state all --search`, « champ de date », « type=date », « date suisse », à relancer à l'étape 0) : **#1897** (le déploiement ; milestone « Plus tard » au 2026-12-11, `gh issue view 1897`), **#950** (un refus de date par le serveur affiché « Erreur serveur (422) », même page des projets, autre comportement : **hors de cette story** ; milestone v0.27.0 : elle est **portée dans la release par une story de correction à part**, à nommer par l'orchestrateur au kickoff, non par la 98-6 ; l'erreur de format posée ici le rend plus rare), **#606** et **#1789**/**#871** (fermées : l'année tapée au clavier et l'affichage de l'heure ; leurs tests restent à garder, voir *Tests*).
- La **charte** (`charte-interface.md`, branche `docs/charte-interface`) : **FO6** « saisie et affichage au format suisse `04.12.2026` ; jamais le champ de date natif du navigateur », composant `DateInput` (98-6) ; **FO5** « un message d'erreur dit quoi faire : *Saisissez une date au format 04.12.2026*, non *Date invalide* » ; **FO3** (valider à l'envoi, puis à la sortie d'un champ déjà signalé).

## Ce que les sources décident

- **Périmètre** (fichier d'epic) : composant `DateInput` ; employé sur **Comptes analytiques** (Début, Fin) et sur **les deux filtres des Factures** (Depuis, Jusqu'à) ; une garde qui recense les `type="date"` restants ; `/design-system` montre la brique ; tâche « manuel ».
- **Première à sortir** si l'échéance du 18 décembre ne tient pas (« la plus risquée : la saisie d'une date au clavier »).
- **Aucun autre écran** : les 26 autres fichiers à `type="date"` restent natifs, **listés par la garde avec leur motif** (« à la story de déploiement de #1897 » ; les fichiers de la TVA et des formulaires du contributeur — `settings/vat-rates`, `InvoiceForm`, `JournalEntryForm`, `SupplierInvoiceForm` — gardent le motif « TVA, epic du contributeur », comme `formulaires-inventory.test.ts:43-45`), et se **migrent un à un** en retirant leur ligne de la table.

## Décisions de cette fiche (à juger comme telles ; les points de produit sont en *Questions*)

- **C-1. Le composant garde la valeur au format de l'API.** `DateInput` expose `value` (**liée**, `$bindable`), **toujours** `AAAA-MM-JJ` ou `''` : rien ne change pour les pages (charges utiles, `validateProjectForm`, comparaison de chaînes ISO, adresse des filtres `dateFrom`/`dateTo`). Le texte tapé est un état **interne** du composant.
- **C-2. Un champ texte, pas un champ natif.** `<input type="text">` (classes `INPUT_CLASSES` de `ui/input/input-classes.ts`, pour que le bord et la hauteur restent ceux des autres champs : `theme-couleurs.spec.ts:71` contrôle le bord de `#invoice-date-from`), `autocomplete="off"`, `inputmode="numeric"` **non posé** (le clavier numérique de certains téléphones n'a pas le point), une **indication** « JJ.MM.AAAA » en `placeholder` (clé neuve). L'accessibilité du nom reste celle du libellé (`FormField` ou `<label for>`), le `placeholder` ne le remplace pas.
- **C-3. On lit à la sortie du champ et à Entrée, jamais à la frappe.** À chaque frappe, rien ne change hors du texte ; à `blur` et à `Enter`, le texte est lu (§ *Analyse*) : valide, `value` reçoit l'ISO, **le texte se réécrit à la forme suisse complète** (« 4.12.2026 » devient « 04.12.2026 ») ; vide, `value = ''` ; **illisible, `value` garde sa dernière valeur** et le composant lève `invalide` (C-4). *Motif* : lire à la frappe signalerait « illisible » pendant toute la saisie de « 4.12.2026 » (message qui clignote, filtre rappelé pour rien) ; la lecture complète du `blur` règle aussi **#606** (l'année `0002`, `0020`… n'existe plus, le champ natif et ses segments aussi).
- **C-4. `invalide` est un état lié, la page le dit.** `DateInput` expose `invalide` (`$bindable`, booléen) : vrai quand le texte du champ n'est pas une date (ni vide). **Le composant ne porte pas de message** : la page le pose, comme pour tout champ (`FormField error={…}` ; un filtre pose le sien sous le champ). **Le composant ne pose pas `aria-invalid`** : sinon, `invalide` devenant vrai à la sortie du champ (C-3), le bord rouge (`INPUT_CLASSES`, `aria-invalid:border-destructive`) apparaîtrait **avant** tout message, contre FO3 et la règle du manuel R055 (« rien n'est signalé avant Enregistrer »). C'est la **page** qui pose `aria-invalid` **en même temps que son message** : par `FormField error={…}` pour les projets ; à la main, avec `aria-describedby` vers l'`id` du message, pour un filtre (AC6). Entre la sortie du champ et l'envoi, un texte illisible n'a donc **aucun** signe visible sur la page des projets (état à capturer, § *Recette visuelle*).
- **C-5. Valider le champ à l'envoi.** Dans la page des projets, `validateProjectForm` reçoit deux drapeaux (`startInvalide`, `endInvalide`) et rend, **avant** « Début postérieur à Fin », `errors.start` / `errors.end` = « Saisissez une date au format 04.12.2026. » (clé neuve, FO5). **Là où le texte est illisible, la comparaison « postérieure » est sautée** (si `startInvalide` ou `endInvalide` est vrai : voir M4 de la validation P1) : le message de format prend la place. La revalidation FO3 (`revalider`) se déclenche à la **sortie** du champ, **après** que `DateInput` a lu son texte : `DateInput` appelle l'`onblur` reçu **après** sa lecture ; **`revalider('start')` revalide `start` ET `end`** (aujourd'hui `settings/projects/+page.svelte:90`, `champ === 'start' ? 'end' : champ`, ne revalide que Fin : le message de format sous Début ne disparaîtrait plus à la sortie du champ corrigé, contre R056) (l'affectation d'une prop liée est synchrone en Svelte 5 ; **un test le prouve**, § *Tests*).
- **C-6. Un clic sur Enregistrer ne passe pas par `blur`.** Les boutons du pied font `preventDefault` sur `mousedown` (`settings/projects/+page.svelte:404-425`) : le focus ne quitte pas le champ : la date tapée **mais non quittée** serait perdue. `DateInput` **exporte aussi `reset()`** (texte vidé, `invalide` à faux : `resetForm` l'appelle sur ses deux champs, car `openCreate`/`openEdit` ne repassent pas par `mode: none` et que `value = ''` réaffecté à `''` ne réécrirait rien) ; il **exporte `commit()`** (lit le texte, comme à la sortie) ; l'envoi de la page l'appelle sur ses deux champs, **avant** `validateProjectForm`. Sans cela, le défaut est silencieux (l'ancienne valeur part) : c'est la mutation M3.
- **C-7. Les filtres des Factures** : `onchange(iso)` du composant appelle ce que fait aujourd'hui `saisieDeFiltre` (poser le filtre, `offset = 0`) **seulement pour une date lue ou un champ vidé** ; un texte illisible **ne touche pas au filtre** (il garde sa dernière valeur, donc la dernière requête) et le champ se signale par `invalide` + un message sous le champ (Q2). `saisieDeFiltre` et `sortieDeFiltre` **restent** : trois autres écrans les emploient (`journal-entries`, `audit-log`, `invoices/due-dates` ; `grep -rlE 'saisieDeFiltre|sortieDeFiltre' frontend/src | grep -v test`) ; la page des Factures ne les importe plus, mais garde `filtreDeLAdresse`. « Réinitialiser » vide `dateFromFilter`/`dateToFilter` : le champ **doit suivre** (le texte se réécrit à partir de `value` quand elle change de l'extérieur).
- **C-8. Rien d'autre dans le composant** : ni calendrier déroulant (Q1), ni `min`/`max` (aucun des deux écrans n'en pose ; `ManualReminderDialog` pose `max` : il viendra avec son déploiement), ni saisie de l'heure. Un `max` se grefferait sur l'ISO de `value`.

## Analyse de la date (fonction pure, `frontend/src/lib/shared/utils/swiss-date-parse.ts`, neuf)

`lireDateSuisse(texte: string): { sorte: 'vide' } | { sorte: 'ok'; iso: string } | { sorte: 'invalide' }`. **Fichier à part** : l'en-tête de `swiss-date.ts` le déclare « le formateur de date suisse » et n'importe rien ; l'analyse n'importe que `estDateStockable` (`date-filtre.ts`, pur, sans horloge : l'année se tape toujours en entier). Règles (rien de plus, **tout au manuel**) :

1. **Vide** : `texte.trim() === ''` → `vide` (aucune date, le champ est facultatif ou vide).
2. **Forme** : le texte rogné est `J`, `M` et `A`, séparés par **un même séparateur**, point `.`, barre `/` ou tiret `-` (`4.12.2026`, `4/12/2026`, `4-12-2026`). Un **séparateur mêlé** (`4.12/2026`), une **espace** au milieu, un séparateur de fin (`4.12.`), des lettres, des chiffres non ASCII → `invalide`. Les espaces **autour** du texte sont retirées.
3. **Jour et mois** : un ou deux chiffres (`4` ou `04`) ; hors 1–31 et 1–12 → `invalide`.
4. **Année** : **toujours en entier, sur quatre chiffres** (`2026`), « afin d'éviter les confusions en fin et début d'année » (Q3, décision de Guy) ; **un, deux ou trois** chiffres (`4.12.26`) et **absente** (`4.12`) → `invalide`, sans année implicite ni règle `20AA`. Année **de 1000 à 9999** (`estDateStockable`, plage du serveur) : `0026` et `0999` → `invalide`.
5. **Forme ISO** : `AAAA-MM-JJ` (quatre chiffres, deux, deux, tirets) est **acceptée** telle quelle (collage depuis un export ; Q4).
6. **Date réelle** : `31.04.2026`, `30.02.2026`, `29.02.2027` → `invalide` ; `29.02.2028` (bissextile) et `29.02.2000` valides, **`29.02.2100` invalide** (siècle non bissextile). Le contrôle passe par le calendrier (`Date.UTC` relu, comme `estDateStockable`), non par une table de mois.
7. **Rien d'autre n'est deviné** : `04122026` (huit chiffres collés), `4.12.26`, `4.12`, `4 décembre 2026`, `aujourd'hui` → `invalide` (angle mort assumé, § *Angles morts*).

## Critères d'acceptation

1. **AC1 — `DateInput`.** `frontend/src/lib/components/ui/date-input/` (`date-input.svelte`, `index.ts` qui exporte `DateInput` et `Root`, comme `ui/input/index.ts`) : `value` lié (ISO ou `''`), `invalide` lié, `onchange(iso)`, `commit()`, `reset()`, tout attribut HTML d'un `<input>` étalé (`id`, `aria-*`, `data-testid`, `onblur`, `disabled`, `class`). Commentaire de composant à la forme de `form-field.svelte` : *À employer*, *À ne pas employer*, exemple.
2. **AC2 — Affichage.** Une `value` ISO s'affiche `JJ.MM.AAAA` (`formatSwissDate`) ; une `value` qui **change de l'extérieur** (ouverture du panneau « Modifier », « Réinitialiser », `resetForm`) **réécrit** le texte et remet `invalide` à faux ; le texte tapé n'est **jamais** réécrit pendant la frappe.
3. **AC3 — Lecture.** À `blur` et à `Enter` : `lireDateSuisse` ; `ok` → `value`, texte réécrit à la forme complète, `onchange` si la valeur a changé ; `vide` → `value = ''`, `onchange('')` si elle a changé ; `invalide` → `value` inchangée, `invalide = true`, texte laissé tel que tapé, `onchange` **non** appelé ; le composant ne pose **pas** `aria-invalid` (C-4). Un texte qui redevient lisible remet `invalide` à faux. `Enter` lit **sans** empêcher l'envoi du formulaire.
4. **AC4 — Analyse.** Les sept règles de § *Analyse*, par `lireDateSuisse`, fonction pure testée aux bornes (§ *Tests*).
5. **AC5 — Comptes analytiques.** Début et Fin sont des `DateInput` dans leur `FormField` (libellés « (facultatif) » inchangés) ; texte illisible : message « Saisissez une date au format 04.12.2026. » **sous le champ**, `aria-invalid` posé **avec** le message (et non à la sortie du champ : C-4), focus au premier champ fautif (98-5) ; l'envoi bloque ; la date lue, lisible ou non, **ne change ni la charge utile ni les autres refus** (« La date de début est postérieure à la date de fin. » sous Fin, doublon sous Code…) ; l'ordre des erreurs reste celui de l'écran ; **un clic direct sur *Enregistrer* après la frappe** envoie la date tapée (C-6).
6. **AC6 — Factures.** « Depuis » et « Jusqu'à » sont des `DateInput` ; la date tapée complète et quittée pose le filtre et rafraîchit la liste (adresse `?dateFrom=2026-12-04` **inchangée**, relue par `filtreDeLAdresse`) ; « 4.12.2026 » quitté filtre à `2026-12-04` et le champ le **montre** réécrit `04.12.2026` ; un texte illisible (année sur deux chiffres ou absente comprise) **ne change pas** le filtre ni la liste et se signale (Q2) : `aria-invalid` et `aria-describedby` (l'`id` du message) posés par la page **en même temps** que le message « Saisissez une date au format 04.12.2026. » sous le champ, dont **la place est réservée** (la liste ne bouge pas à son apparition : Q2) ; l'erreur existante « La date « Depuis » doit être antérieure ou égale à « Jusqu'à » » reste ; « Réinitialiser » vide les deux champs ; un rechargement de la page avec `?dateFrom=2026-12-04` affiche `04.12.2026`.
7. **AC7 — Garde.** `frontend/src/lib/components/ui/dates-inventory.test.ts` (neuf), sur le modèle de `formulaires-inventory.test.ts` : l'ensemble clos des fichiers `.svelte` (hors tests) qui écrivent un `<input type="date">` ou un `<Input type="date">` ; une **table** fichier → motif ; **elle ne fait que raccourcir** (une entrée neuve, un fichier qui ne le fait plus, un fichier absent de la table : ÉCHEC). La page des projets et celle des Factures n'y figurent pas ; `/design-system` n'y figure pas (sa démonstration passe à `DateInput`). **Sites non résolus** (CLAUDE.md, *Inventorier les sites NON RÉSOLUS*) : un `type={…}` dynamique sur `input` ou `Input` est **un échec** de la garde sauf s'il se résout en littéraux ; l'ensemble des non résolus est **vide** au relevé (aucun aujourd'hui : un seul `type={` du dépôt, `data-entity-type`, n'est pas un `<input>`), la sonde positive le prouve ; `ui/input/input.svelte` (qui reçoit `type`) est la seule exemption, nommée.
8. **AC8 — Les autres écrans ne bougent pas.** Les 26 autres fichiers gardent leur champ natif et leurs tests ; `saisieDeFiltre`, `sortieDeFiltre`, `estDateStockable` et leurs tests (`date-filtre.test.ts`) **inchangés**.
9. **AC9 — i18n.** Deux clés neuves, quatre langues (§ *i18n*) ; aucune chaîne en dur ; `npm run lint-i18n-ownership` vert ; **les compteurs sont relus** : `sitesTotal` (`frontend/src/lib/shared/i18n-keys.test.ts`, exact, bouge avec les sites ajoutés — composant, `project-form.ts`, page des Factures — et retirés) et `CLES_RELEVEES` (`frontend/src/lib/shared/i18n-un-repli-par-cle.test.ts:324`, 533 à la rédaction) ; le **repli** de `common-err-date-format` est **identique** dans tous ses sites.
10. **AC10 — `/design-system`** montre la brique : la section « Champ de formulaire » (`routes/design-system/+page.svelte:209`) remplace son `<Input type="date" value="2026-01-01">` (`:244`) par un `DateInput` ; une ligne de la section décrit la saisie acceptée.
11. **AC11 — Manuel.** Les règles visibles de § *Manuel*, écrites ; le PDF relu aplati.

## Tâches

Les tests rouges d'abord, **commités rouges** (règle de l'epic).

- [ ] **T1 — Étape 0.** Relire au code les lignes citées, recompter `type="date"` (arbre syntaxique), relire les numéros `% Rnnn` des deux chapitres, relancer les recherches d'issues. (AC tous)
- [ ] **T2 — Analyse** `swiss-date-parse.ts` et ses tests (§ *Tests*, rouges d'abord). (AC4)
- [ ] **T3 — Composant** `ui/date-input/` : texte interne, lecture au `blur`/`Enter`, `commit()`, `value` et `invalide` liés, réécriture externe ; tests de composant. (AC1-AC3)
- [ ] **T4 — Comptes analytiques** : `Input type="date"` → `DateInput` (×2), `validateProjectForm` (drapeaux, message, ordre), `commit()` à l'envoi, `revalider` ; `projects-page.test.ts` et `projects.spec.ts` adaptés. (AC5)
- [ ] **T5 — Filtres des Factures** : deux `DateInput`, message sous le champ (Q2), `invoices-list-page.test.ts` (le bloc « une date en cours de frappe », Story 33-4) et `date-filtre-frappe.spec.ts` (factures) réécrits pour la nouvelle saisie. (AC6)
- [ ] **T6 — Garde** `dates-inventory.test.ts` et ses sondes positives. (AC7)
- [ ] **T7 — i18n** : `date-input-placeholder`, `common-err-date-format`, quatre langues ; recompter `sitesTotal` et `CLES_RELEVEES` (valeurs exactes, depuis la source) ; repli identique. (AC9)
- [ ] **T8 — `/design-system`.** (AC10)
- [ ] **T9 — Manuel** (§ *Manuel*), PDF régénéré ; la brochure et le site : rien à changer (contrôle par `grep`). (AC11)
- [ ] **T10 — Recette visuelle** (§ *Recette visuelle*) : captures avant et après, hors du dépôt.
- [ ] **T11 — Mutations** (§ *Mutations*), journal dans `kesh-gate-logs/e100/98-6/`.
- [ ] **T12 — Gates** : `scripts/test-fast.sh` (fmt, clippy, nextest : aucun code Rust ne change, le gate complet reste de règle avant `done`), `cd frontend && npm run check && npm run lint-i18n-ownership && npm run test:unit && npm run build`, E2E complet au dernier commit de code (montage de `docs/testing.md`, `LANG=fr_CH.UTF-8`) ; **base remise à zéro avant le gate complet**.

## Tests

### Vitest — `swiss-date-parse.test.ts` (fonction pure, sans horloge)

Chaque ligne : texte → résultat attendu.

- **Valides** : `04.12.2026` → `2026-12-04` ; `4.12.2026` → idem ; `4.1.2026` → `2026-01-04` ; `4/12/2026` et `4-12-2026` → idem ; `  4.12.2026  ` → idem ; `31.12.2026`, `01.01.1000`, `31.12.9999` (bornes de l'année).
- **Année abrégée ou absente, refusée** (Q3) : `4.12.26`, `4.12.00`, `4.12.99` → `invalide` (deux chiffres, aucune règle `20AA`) ; `4.12`, `29.02`, `04.12` → `invalide` (aucune année implicite).
- **Bissextile** : `29.02.2028` ok ; `29.02.2027` invalide ; `29.02.2000` ok ; `29.02.2100` **invalide** ; `28.02.2100` ok.
- **Mois courts** : `31.04.2026`, `31.06.2026`, `31.09.2026`, `31.11.2026`, `30.02.2026` invalides ; `30.04.2026`, `31.01.2026` valides.
- **Longueur du jour et du mois** : `004.12.2026`, `4.012.2026`, `004.012.2026` invalides (au plus deux chiffres).
- **Bornes de champs** : `00.12.2026`, `32.12.2026`, `4.00.2026`, `4.13.2026` invalides.
- **Année invalide** : `4.12.2`, `4.12.26`, `4.12.202` (un, deux et trois chiffres), `4.12.20266`, `4.12.0026`, `4.12.0999` invalides.
- **Séparateurs** : `4.12/2026`, `4.12-2026` (mêlés), `4 12 2026`, `4,12,2026`, `4..12.2026`, `4.12.`, `.4.12`, `4.12.2026.`, `4.12.2026 x` invalides.
- **Vide** : `''`, `'   '` → `vide`.
- **ISO** : `2026-12-04` ok ; `2026-4-12` (non strict) **invalide** ; `2026-02-30` invalide ; `0026-12-04` invalide.
- **Caractères** : `４.12.2026` (chiffre pleine chasse), `4.12.２０２６`, `٤.12.2026` invalides (lecture ASCII seulement) ; `abc`, `aujourd'hui`, `04122026` invalides.
- **Aller-retour** (propriété) : pour **chaque** jour de 1999 à 2101, `lireDateSuisse(formatSwissDate(iso))` rend `iso` (pas un échantillon : 37 000 dates, sans coût).

### Vitest — `date-input.test.ts` (composant, avec un hôte `DateInputHost.test.svelte` comme `FormFieldHost`)

- une `value` ISO s'affiche `04.12.2026` ; `value=''` : champ vide, `placeholder` posé ;
- **frappe sans lecture** : `4.12.2026` tapé, `value` **inchangée** et `onchange` **non** appelé avant `blur` ; `blur` : `value='2026-12-04'` et le champ montre **`04.12.2026`** ; `4.12` et `4.12.26` quittés : `invalide`, `value` gardée ;
- `Enter` lit comme `blur` **et** laisse l'événement `submit` partir (un `<form>` hôte et son `onsubmit`) ;
- texte illisible puis `blur` : `value` **gardée**, `invalide` vrai, **pas** d'`aria-invalid` posé par le composant (C-4), texte tel que tapé, `onchange` non appelé ; puis corrigé et `blur` : `invalide` faux ;
- champ vidé puis `blur` : `value=''`, `onchange('')` ;
- **`value` change de l'extérieur** (prop réécrite) : le texte suit, `invalide` retombe ; **la même valeur réaffectée ne réécrit pas un texte en cours de frappe** ;
- `commit()` lit le texte courant sans `blur` ;
- l'`onblur` de la page est appelé **après** la lecture : la page y lit `value` **déjà à jour** (preuve de C-5) ;
- `disabled`, `id`, `data-testid`, `aria-describedby` atteignent l'`<input>` (dont `aria-invalid` posé par l'hôte, qui l'étale) ; `reset()` vide le texte et remet `invalide` à faux, même si `value` valait déjà `''`.

### Vitest — pages

- `projects-page.test.ts` : le helper `saisir` tape désormais `31.12.2026` et `01.01.2026` (année toujours complète) ; **conserver** les tests existants de 98-5 (liste des champs en erreur, ordre, focus au premier champ fautif, revalidation à la sortie, doublon sous Code…). **Neufs** : texte illisible dans Début → message « Saisissez une date au format 04.12.2026. » **sous Début**, `aria-invalid`, rien n'est envoyé ; **Début et Fin illisibles ensemble** → deux messages, focus sur Début ; Début valide et Fin illisible → message sous Fin **et pas** « postérieure » ; Début après Fin avec deux dates lisibles → le message existant sous Fin ; **date tapée puis clic direct sur Enregistrer sans `blur`** → `createProject` appelé avec `startDate: '2026-12-04'` ; « Modifier » sur un compte daté affiche `04.12.2026` ; ouvrir « Nouveau » après un texte illisible (**panneau resté ouvert**, `value` déjà `''`) : champs vides, `invalide` faux et sans erreur, et l'envoi suivant ne bloque pas ; même cas par « Modifier » **sur le même compte** ; **Début illisible puis corrigé et quitté → le message sous Début disparaît** (`revalider('start')`, M1 de la validation) ; **texte illisible quitté, envoi non encore tenté : ni `aria-invalid` ni message** (C-4) ; **Début illisible avec une ancienne valeur gardée** (« Modifier » d'un compte daté du 01.06.2026, Début retapé illisible, Fin = 01.03.2026) : message de format sous Début, **pas** « postérieure » sous Fin (la comparaison est sautée).
- `invoices-list-page.test.ts` : le bloc « une date en cours de frappe (Story 33-4) » **se réécrit** : `0002-11-06`, `0020-11-06`, `0202-11-06` n'ont plus de sens (le champ est du texte) ; **l'invariant gardé** : taper `4.12.20`, `4.12.202` ne lance **aucune** requête, `listInvoices` n'est rappelé qu'après `blur` ou `Enter` de `04.12.2026`, avec `dateFrom: '2026-12-04'` ; texte illisible (dont `4.12.26` et `4.12`) : aucun rappel, pas de `notifyError`, la liste reste, message sous le champ **et `aria-describedby` du champ égal à l'`id` du message** (lecture de l'attribut, comme `erreurDe` de `projects-page.test.ts:127`), `aria-invalid` posé ; adresse `?dateFrom=2026-12-04` → champ `04.12.2026` ; « Réinitialiser » vide les champs.
- Les tests de `projects-page.test.ts` et d'`invoices-list-page.test.ts` qui lisent aujourd'hui `input.value` au format ISO se relisent : la valeur du champ est **`04.12.2026`**.

### Vitest — garde

`dates-inventory.test.ts` avec ses **sondes positives** : un `<input type="date">` dans `{#if}`, `{#each}`, un snippet, enfant d'un composant est compté ; la même chaîne en commentaire (cas d'`onboarding/+page.svelte:546`) ne l'est pas ; `<Input type="date">` est compté ; `type="text"` ne l'est pas ; `type={x}` non résolu **échoue** ; `ui/input/input.svelte` est exempté. Les totaux de la table se **recomptent depuis la source**, avec leur périmètre (de quelle borne à quelle borne).

### Playwright (`tests/e2e/`, données uniques ; jamais `fill` seul pour la frappe : `pressSequentially`, comme `date-filtre-frappe.spec.ts`)

- `projects.spec.ts` (étendu) : les `fill('2026-12-31')` deviennent `fill('31.12.2026')` ; le test « date à moitié saisie » (`:228-235`, `validity.badInput` du champ natif) est **remplacé** : `4.12.20` quitté → refusé (message, pas de requête) et ensuite `4.12.2026` accepté ; **parcours** : Début `4.12.2026` et Fin `31.12.2026`, *Enregistrer*, la liste montre le compte, « Modifier » rend `04.12.2026` et `31.12.2026` ; **année abrégée** : `4.12.26` et `4.12` refusés avec le message ; **texte illisible** : message sous le champ, rien d'enregistré, focus sur le champ ; correction et enregistrement.
- `date-filtre-frappe.spec.ts` : les deux lignes « factures » (`:77-78`) **partagent aujourd'hui les objets `de`/`a`** (`attendueIncomplete: '0202-01-01'`, `01.01.2020`, `31.12.9999`…) **et la boucle** des autres écrans : elles se **séparent** (une branche, ou un second jeu d'objets propre aux factures) au lieu de se retoucher ; la branche des factures tape `06.11.2026` caractère par caractère puis `Tab` ; **aucune requête avant la sortie du champ** (c'est l'invariant de #606) ; la requête partie porte `dateFrom=2026-11-06`. Les lignes des autres écrans **inchangées**.
- `theme-couleurs.spec.ts:71` : `#invoice-date-from` garde le bord des champs.
- **Parcours des Factures** : `Depuis` = `01.01.2026`, `Jusqu'à` = `31.12.2026`, la liste se filtre, l'adresse porte les dates ISO, le rechargement les remontre à la suisse ; `Jusqu'à` antérieur à `Depuis` : l'erreur existante.
- **Langue du navigateur** : le contexte Playwright `locale: 'en-US'` (champ natif en « mm/dd/yyyy ») : les deux écrans montrent **`04.12.2026`** (c'est le défaut de #1978).

## Mutations à jouer (rouges sur assertion, jamais sur compilation)

Pour chacune : appliquer, vérifier que **le test nommé** rougit, `git checkout --` puis **`touch`** du fichier (le binaire muté survit sinon). Journal dans `kesh-gate-logs/e100/98-6/mutations-1.log`.

| N° | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `lireDateSuisse` : `29.02.2100` accepté (année bissextile par `% 4` seul) | borne du siècle |
| M2 | `lireDateSuisse` : mois à 31 jours pour tous (plus de contrôle par le calendrier) | `31.04.2026` |
| M3 | l'envoi des projets n'appelle plus `commit()` | clic direct sur *Enregistrer* |
| M4 | `DateInput` lit à chaque frappe (`oninput`) au lieu du `blur` | « aucune requête avant la sortie » (Vitest et E2E) |
| M5 | texte illisible : `value = ''` au lieu de la garder | filtre qui garde sa dernière valeur ; test du composant |
| M6 | année sur deux chiffres acceptée (lue `20AA`) | `4.12.26` refusé |
| M7 | année absente acceptée (année du jour) | `4.12` refusé |
| M8 | `DateInput` appelle l'`onblur` de la page **avant** sa lecture | test d'ordre (C-5) |
| M9 | `validateProjectForm` : le message de format passe **après** « postérieure » | cas Début valide, Fin illisible |
| M10 | « Réinitialiser » ne vide plus les champs (le texte ne suit pas `value`) | test d'AC6 |
| M11 | la garde accepte un `type={…}` non résolu | sonde positive de la garde |
| M13 | `revalider('start')` ne revalide que `end` (état actuel) | « Début illisible puis corrigé » |
| M14 | `resetForm` n'appelle plus `reset()` des champs | « Nouveau » après un texte illisible, et « Modifier » sur le même compte |
| M15 | `validateProjectForm` compare « postérieure » même si un drapeau est vrai | « Début illisible avec ancienne valeur gardée » |
| M16 | `lireDateSuisse` : jour ou mois `\d+` au lieu de `\d{1,2}` | `004.12.2026`, `4.012.2026` |
| M17 | la garde ne signale plus un fichier neuf absent de la table | garde (fichier neuf à `type="date"` absent de la table) |
| M12 | une entrée de la table de la garde dont le fichier a migré n'échoue plus | garde (ligne orpheline) |

## Garde

`dates-inventory.test.ts` (AC7) : **ensemble clos**, lu par `svelte/compiler` (`parse`, parcours du `fragment`), tests exclus ; la table **ne fait que raccourcir** ; chaque ligne porte son motif : « à la story de déploiement de #1897 », sauf les fichiers de la TVA et des formulaires du contributeur (`settings/vat-rates`, `InvoiceForm`, `JournalEntryForm`, `SupplierInvoiceForm`), qui portent « TVA, epic du contributeur » (comme `formulaires-inventory.test.ts:43-45`) ; relevé de départ **par l'extracteur** (attendu : 29 fichiers du `grep`, moins la page des Factures, celle des projets et `/design-system`, soit **26** : à recompter par l'extracteur ; le `grep` voit 29 fichiers (dont `onboarding`, qui porte un commentaire et de vrais champs)). **Ce qu'elle ne voit pas** (angles morts assumés) : un **second** champ de date ajouté dans un fichier **déjà inscrit** à la table (la table est **par fichier**, non par champ ; la story de déploiement retire le fichier entier) ; un champ de date écrit par `<svelte:element this="input">`, un `type` posé par un attribut étalé (`{...rest}`), un `<input type="date">` hors de `src/` (aucun), un composant de date tiers.

## Recette visuelle

Captures **avant et après**, mêmes données inventées (base de démonstration jetable), 1440 px et 1280 px, thème clair, hors du dépôt dans `kesh-gate-logs/e100/98-6/captures/{avant,apres}/` :

- Comptes analytiques : panneau « Nouveau » **vide** (indication « JJ.MM.AAAA ») ; Début et Fin **remplis** ; avec « Début après Fin » ; avec **texte illisible** dans Début (message sous le champ) ; panneau « Modifier » d'un compte daté ; **champ au focus** ; **la saisie sans zéros** avant et après la sortie du champ (`4.12.2026` puis `04.12.2026`) ; **année sur deux chiffres** (`4.12.26`) refusée avec son message.
- Factures : barre de filtres **vide** ; avec les deux dates ; avec **texte illisible** (message, filtre inchangé) ; « Depuis » postérieur à « Jusqu'à » (erreur existante) ; champ au focus.
- **En allemand** à 1280 px : le panneau des projets avec une erreur de format (indication « TT.MM.JJJJ »).
- **Navigateur réglé en anglais américain** (`en-US`) : le champ montre `04.12.2026`, non « mm/dd/yyyy » — la capture qui **prouve #1978**.
- `/design-system`, section « Champ de formulaire ».

À l'œil : le champ se distingue-t-il d'un champ texte ordinaire ? l'indication est-elle assez lisible sans l'être trop ? le message d'erreur de la barre de filtres décale-t-il la liste, malgré sa place réservée (Q2) ? l'absence de calendrier se sent-elle (Q1) ?

## Manuel

Manuel utilisateur : `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex` (R006 : tableau des refus ; l. 37 : la règle de la date à moitié saisie, `% R058`, **à réécrire** : il n'y a plus de bulle du navigateur) et `facturation.tex` (filtres de la liste, où **rien ne décrit aujourd'hui** « Depuis » et « Jusqu'à » : à écrire ; l. 87, `% R014`, parle des filtres). Numéros `% Rnnn` **numérotés par chapitre** : `comptabilite-analytique.tex` finit à **R061**, `facturation.tex` à **R474** (relevé du 2026-12-11 ; à relire à l'étape 0 : une autre story peut en avoir pris). **Troisième fichier : `ecritures-comptables.tex`** (l. ~413-417, « Taper une date dans un filtre ») : la phrase annonce que, « ici comme dans la liste des factures », un champ incomplet « revient à la date du filtre » ; après cette story, le champ des Factures **garde le texte et affiche un message** : **retirer « la liste des factures »** de la phrase (et le « Depuis la version~0.17.5 » du corps, contraire à la règle des manuels), dire que les filtres de la liste des factures sont décrits au chapitre Facturation ; le PDF de `ecritures-comptables` porte la même phrase (« il revient à la date du filtre »). DE, IT et EN suivront (traductions à venir). **Règles visibles à écrire** (chacune au chapitre de l'écran, la règle générale au **chapitre « comptabilité analytique », section de la saisie des dates** : `grep -rniE "champs? de (saisie|formulaire)" docs/manual/fr/chapitres/utilisateur/*.tex` ne trouve **aucun** chapitre général des champs au 2026-12-11 ; la ligne « Les autres écrans » s'écrit donc dans `comptabilite-analytique.tex` et se **répète en une phrase** dans `facturation.tex` ; l'orchestrateur peut décider d'un chapitre général plus tard) :

| Règle | Où |
|---|---|
| Les dates se **saisissent et s'affichent** `04.12.2026` (jour, mois, année), **quelle que soit la langue du navigateur** | les deux chapitres |
| **Séparateurs acceptés** : le point, la barre oblique, le tiret (`4.12.2026`, `4/12/2026`, `4-12-2026`), **le même deux fois** ; l'espace, la virgule, un séparateur mêlé sont refusés | idem |
| **Zéros facultatifs** (`4.1.2026`) ; **année toujours en entier, sur quatre chiffres** (pour éviter les confusions en fin et début d'année) : `4.12.26` et `4.12` sont refusés ; la forme `2026-12-04` est acceptée | idem |
| **Ce qui est refusé** : un jour ou un mois hors calendrier (`31.04.2026`, `30.02.2026`, `29.02.2027`), une année d'un, de deux ou de trois chiffres, **une année absente** (`4.12`), une année avant 1000, **huit chiffres collés** (`04122026`), du texte (« aujourd'hui ») | idem |
| **Quand Kesh lit la date** : en quittant le champ ou en appuyant sur *Entrée* ; il **réécrit alors la date complète** (« 4.12.2026 » devient « 04.12.2026 ») ; rien n'est lu à la frappe | idem |
| **Date illisible** : Comptes analytiques, le message « Saisissez une date au format 04.12.2026. » apparaît sous le champ, **l'enregistrement est refusé**, le curseur se place sur le champ ; Factures, le filtre **garde sa dernière date** et le même message apparaît sous le champ (selon Q2) | R006 et l. 37 ; filtres des factures |
| **Début et Fin** : le message « La date de début est postérieure à la date de fin. » ne vient qu'une fois les deux dates lisibles | R006 |
| **Champ vidé** : Début et Fin sont facultatifs, un champ vidé veut dire « pas de date » ; un filtre vidé retire le filtre | idem |
| **Pas de calendrier** : le champ n'a pas de calendrier, la date se saisit au clavier (Q1 ; un calendrier viendra plus tard, #2057) | les deux chapitres |
| **Les autres écrans** gardent le champ de date de leur navigateur pour l'instant : la forme affichée y dépend de la langue du navigateur (déploiement à venir, #1897) | `comptabilite-analytique.tex` et `facturation.tex` (aucun chapitre général des champs) |

Le PDF se relit **aplati**, **après régénération locale** (`make fr` dans `docs/manual/`) : le PDF du dépôt ne porte pas encore la nouvelle règle R058 (`grep "moitié saisie"` sur le PDF aplati : vide), un contrôle sur lui seul ne vaut rien (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, motifs « 04.12.2026 », « Saisissez une date », « quatre chiffres », « Entrée », « calendrier ») ; la phrase de R058 sur la bulle du navigateur ne doit **plus** y figurer, ni aucune mention d'une année « en cours » ou sur deux chiffres. **Les mots du manuel suivent l'écran** : « Depuis », « Jusqu'à », « Début », « Fin ». Manuel d'administration, brochure, fiche technique, site : rien à changer (contrôle par `grep` sur « date »).

## Recoupements

- **#1897** garde le déploiement aux autres écrans : cette story ne la ferme pas ; **à la clôture, une issue de déploiement par lot d'écrans est à ouvrir** (« on trace toujours »), sur la table de la garde, ou #1897 est mise à jour.
- **#950** (refus de date du serveur affiché « Erreur serveur (422) » sur la page des projets) : non traitée ; **avant l'ouverture, vérifier qu'elle n'est pas devenue sans objet** (le client contrôle désormais le format).
- **Epic 99 / TVA / 94-3b** : la TVA et les écritures touchent `type="date"` (`settings/vat-rates`, `journal-entries`) : **aucun de ces fichiers n'est modifié** ici, il n'y a donc pas de conflit ; leurs lignes restent à la table de la garde.
- **98-5** (fusionnée) : `FormField` et `validateProjectForm` sont repris tels quels ; la **limite assumée** de 98-5 sur le pied (mousedown) est le motif de C-6.

## Angles morts assumés

- **Un seul calendrier de lecture** : la date saisie est lue au calendrier grégorien proleptique ; **pas de contrôle des jours fériés** ou des dates hors exercice (un compte analytique peut dater n'importe quand).
- **Aucun calendrier déroulant** (Q1 ; calendrier bâti sur `bits-ui` à venir, #2057, milestone « Plus tard ») : au clavier ou à la souris, la date se tape ; pas de flèches haut/bas pour changer le jour.
- **Huit chiffres collés** (`04122026`), les mois en lettres, l'**année sur deux chiffres** et l'**année absente** sont refusés (décision de Guy, Q3).
- **Un texte illisible n'efface pas la dernière date valide** (`value` gardée, C-3) : tant que le champ est signalé, l'écran ne l'envoie pas (projets) ou ne filtre pas (Factures) ; **l'utilisateur voit le texte tapé et le message**, non l'ancienne date. Un test le tient ; l'interaction avec un lecteur d'écran qui lirait l'ancienne valeur n'est pas éprouvée.
- **Pas de copier-coller enrichi** : coller `2026-12-04` marche, coller « jeudi 4 décembre 2026 » non.
- **Un champ à valeur `''` et texte vide, réaffecté à `''` depuis l'extérieur pendant que le texte est illisible** : la valeur ne change pas, rien ne se réécrit ; le panneau des projets n'est **pas** recréé (`{#if mode.kind !== 'none'}`, `+page.svelte:279` ; `openCreate`/`openEdit` passent de `create` à `edit` sans repasser par `none`, et les boutons restent actifs panneau ouvert) : `resetForm` appelle donc `reset()` (AC1), et « Réinitialiser » des Factures vide aussi `value` depuis une date : cas couvert par un test, le cas d'un filtre déjà vide et illisible est **un angle mort** (le message reste jusqu'à ce que l'on retape).
- **Les 26 autres écrans** gardent le champ natif ; **la garde ne borne que `type="date"`** : un champ de date écrit en `type="text"` ne la touche pas (hors périmètre).
- **Cas rares non codés** (décision du 2026-12-04) : changement de langue pendant que le champ est ouvert (l'indication se retraduit, le texte tapé ne bouge pas).

## Écarts à la charte

Les écrans pilotes passent **FO6** et **FO5** ; restent, hors de cette story : **FO3** pour les **filtres** (pas de validation à l'envoi, qui n'existe pas : le message vient à la sortie du champ, comme FO3 le veut pour un champ déjà signalé) ; les titres, tableaux et boutons des deux écrans (98-3, 98-4, 98-5 et 98-1) sont déjà passés. Le `FilterBar` (TA10, « à créer ») n'existe pas : le message d'un filtre se pose **à la main** sous le champ, dans la barre actuelle ; il se reprendra dans `FilterBar`.

## Splitting

**Six modules de production** (recompte de la validation P1, selon CLAUDE.md : un crate ou un domaine du frontend dont le code de production change ; `components/ui` et `shared/utils` comptent chacun ; tests, fiche et manuel ne comptent pas) :

1. `frontend/src/lib/components/ui` (`date-input/`) ;
2. `frontend/src/lib/shared/utils` (`swiss-date-parse.ts`) ;
3. `frontend/src/lib/features/projects` (`project-form.ts`) et sa page `settings/projects/+page.svelte`, comptées pour **un** domaine ;
4. domaine des factures : `routes/(app)/invoices/+page.svelte` (filtres) ;
5. `routes/design-system/+page.svelte` ;
6. crate `kesh-i18n` (catalogues).

Sur la lecture stricte (un module = crate ou `features/<domaine>`, les routes non comptées), on obtient 4 ; sur celle où chaque écran touché est compté avec son domaine, **6, au-dessus de la borne de cinq**. Le **signal est déclaré au Project Lead** (Change Log) ; **la fiche n'est pas découpée par l'agent** : voir la proposition ci-dessous. Aucun cycle de dépendance. Si la validation **recycle** aussi, le découpage est de règle.

### Découpage proposé au Project Lead

- **Variante simple (recommandée)** : **98-6a** — composant `DateInput` (`ui`), analyse (`shared/utils`), garde, i18n, `/design-system`, **et l'écran des projets** (le pilote, `features/projects`), avec leur manuel (`comptabilite-analytique.tex`) ; **98-6b** — les filtres des Factures (message sous le champ, `aria-describedby`, `invoices-list-page.test.ts`, `date-filtre-frappe.spec.ts`), le manuel `facturation.tex` et `ecritures-comptables.tex`. 98-6a se livre et se teste seule ; 98-6b en dépend (pas de cycle). Si l'échéance du 18 décembre ne tient pas, **98-6b sort la première** (c'est elle qui porte Q2, la plus coûteuse en cas limites).
- **Dérogation possible** (« Dérogation règle de splitting », à décider par Guy) : garder la story unique, **raison** : les deux écrans pilotes **valident le composant ensemble** (un champ avec `FormField`, un sans), la scission retarderait la preuve du second usage, et le composant, l'analyse et la garde sont mécaniques ; les six modules ne forment qu'un lot de la même brique, sans cycle ni fusion intermédiaire intestable.

## Notes de version

- Comptes analytiques et filtres de la liste des Factures : les dates se saisissent et s'affichent maintenant à la forme suisse, `04.12.2026`, quelle que soit la langue du navigateur. On peut taper `4.12.2026`, `4/12/2026` ou `4-12-2026` (zéros facultatifs) ; l'année s'écrit toujours en entier, sur quatre chiffres (`4.12.26` et `4.12` sont refusés) ; Kesh lit la date quand on quitte le champ ou qu'on appuie sur *Entrée* et la réécrit en entier. Une date qui n'existe pas (`31.04.2026`) ou qui n'est pas lisible est signalée sous le champ : « Saisissez une date au format 04.12.2026. » Les autres écrans gardent pour l'instant le champ de date du navigateur. Aucune migration, aucun changement d'API.

## Fichiers touchés

- **Neufs** : `frontend/src/lib/components/ui/date-input/{date-input.svelte,index.ts,date-input.test.ts,DateInputHost.test.svelte}` ; `frontend/src/lib/shared/utils/{swiss-date-parse.ts,swiss-date-parse.test.ts}` ; `frontend/src/lib/components/ui/dates-inventory.test.ts`.
- **Modifiés** : `frontend/src/routes/(app)/settings/projects/+page.svelte` et `projects-page.test.ts` ; `frontend/src/lib/features/projects/project-form.ts` et `project-form.test.ts` ; `frontend/src/routes/(app)/invoices/+page.svelte` et `invoices-list-page.test.ts` ; `frontend/src/routes/design-system/+page.svelte` ; `frontend/tests/e2e/{projects,date-filtre-frappe}.spec.ts` (et `theme-couleurs.spec.ts` si le sélecteur bouge) ; `crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/{comptabilite-analytique,facturation,ecritures-comptables}.tex` (et les PDF à la release, jamais dans une branche de story).
- **Ne pas toucher** : `date-filtre.ts` et son test, `swiss-date.ts`, les 26 autres écrans, le serveur.

### i18n — deux clés neuves, quatre langues

| Clé | fr-CH | de-CH | en-CH | it-CH |
|---|---|---|---|---|
| `date-input-placeholder` | JJ.MM.AAAA | TT.MM.JJJJ | DD.MM.YYYY | GG.MM.AAAA |
| `common-err-date-format` | Saisissez une date au format 04.12.2026. | Geben Sie ein Datum im Format 04.12.2026 ein. | Enter a date in the format 04.12.2026. | Inserisca una data nel formato 04.12.2026. |

À poser **dans le bloc de la story** de chaque catalogue (un conflit de fusion se résout en gardant les deux côtés), en suivant le tutoiement/vouvoiement déjà en usage de chaque fichier (vérifier une clé voisine : `projects-err-dates`, `common-optional`). Les clés `invoice-filter-date-*` et `projects-field-*` ne changent pas.

## À tracer par l'orchestrateur

- **Aucune issue à ouvrir tout de suite.** À la clôture : l'issue (ou la mise à jour de #1897) qui tient **le déploiement du composant** aux 26 écrans, avec la table de la garde comme liste de départ ; vérifier d'abord que #1897 ne la couvre pas déjà (si elle la couvre, **la mettre à jour**, non un doublon).
- **#1978 au milestone v0.27.0** ; fermeture par le titre ou le corps de la PR, **jamais** par un message de commit.

## Questions au Project Lead (Guy)

Tranchées par Guy le 2026-12-11.

- **Q1. Un calendrier déroulant ?** **Réponse (2026-12-11)** : pas de calendrier dans la 98-6, **saisie au clavier seule**. Un calendrier déroulant construit sur `bits-ui` viendra plus tard : issue **#2057** (milestone « Plus tard »). Le manuel dit que le champ n'a pas de calendrier et se saisit au clavier.
- **Q2. Un texte illisible dans un filtre de Factures.** **Réponse (2026-12-11)** : recommandation acceptée. Le filtre **garde sa dernière date**, le champ se signale et le message « Saisissez une date au format 04.12.2026. » s'affiche **sous le champ** jusqu'à correction (il réserve sa place).
- **Q3. Année.** **Réponse (2026-12-11), contraire à la recommandation** : l'année se saisit **toujours en entier, sur quatre chiffres**, « afin d'éviter les confusions en fin et début d'année ». `4.12.26` (deux chiffres) et `4.12` (année absente) sont **refusés** (`invalide`, même message) ; ni règle `20AA`, ni année implicite. Le jour et le mois restent sur un ou deux chiffres (`4.12.2026` valide).
- **Q4. Formes acceptées en plus de `JJ.MM.AAAA`.** **Réponse (2026-12-11)** : recommandation acceptée. Le point, la barre oblique, le tiret, et la forme ISO collée `2026-12-04` ; ni huit chiffres collés, ni mois en lettres.
- **Q5. Plage des années.** **Réponse (2026-12-11)** : **de 1000 à 9999**, acceptée.

## Dev Agent Record

(à remplir au développement : étape 0 des prémisses relues, choix de l'agent, mutations jouées, captures, chiffres des gates.)

## Change Log

- 2026-12-11 — Fiche rédigée (`bmad-create-story`, Opus 5.5), sur la tête `4747f8aa6` de `epic/100-socle-interface-suite`. Aucune passe de validation encore : la boucle de revue (CLAUDE.md, *Review Iteration Rule*) reste à lancer, première passe en contexte frais.
- 2026-12-11 — Décisions de Guy Q1 à Q5 appliquées (Q3 contraire à la recommandation : année complète, sur quatre chiffres ; plus de règle `20AA` ni d'année implicite, `lireDateSuisse` sans paramètre d'horloge) ; Q1 : calendrier renvoyé à #2057. Contenu neuf déclaré, la boucle de validation commence à la P1.
- 2026-12-11 — **Validation P1 (Opus 5.5) : 0 CRITICAL / 0 HIGH / 6 MEDIUM / 12 LOW** (rapport `kesh-gate-logs/e100/98-6/validation-P1.md`), tous corrigés en un lot, chaque prémisse relue au code. **M1** (corrigé) : `settings/projects/+page.svelte:90` lu, `const cible: ChampCompte = champ === 'start' ? 'end' : champ;` : `revalider('start')` revalide Début **et** Fin (C-5, test, M13). **M2** (corrigé) : `+page.svelte:279` lu, `{#if mode.kind !== 'none'}` ; `openCreate`/`openEdit` appellent `resetForm()` sans passer par `none` : l'angle mort « recréé » est faux, `DateInput` exporte `reset()` (AC1, C-6), tests « Nouveau » et « Modifier » sur le même compte, M14. **M3** (corrigé, variante simple, sans Guy) : `input-classes.ts:7` lu, `aria-invalid:border-destructive aria-invalid:ring-3` ; le composant ne pose plus `aria-invalid`, la page le pose avec son message (C-4, AC3, AC5, AC6, tests) ; cohérent avec R055 et FO3. **M4** (corrigé) : `project-form.ts:53` lu, `v.startDate && v.endDate && v.startDate > v.endDate` ; la comparaison est sautée si un drapeau est vrai (C-5), test et M15. **M5** (corrigé) : `ecritures-comptables.tex:413-417` lu ; ajouté à § Manuel et § Fichiers touchés, avec la phrase nouvelle (retrait de « la liste des factures » et du « Depuis la version~0.17.5 »). **M6** (corrigé) : AC6 et tests écrivent `aria-describedby` (l'`id` du message) posé avec le message. **L1** : recompté, 46 lignes (29 fichiers), 49/32 sur tout `src`. **L2** : `grep -rlE 'saisieDeFiltre|sortieDeFiltre'` lu, trois autres écrans (`journal-entries`, `audit-log`, `invoices/due-dates`), non `reports`. **L3** : `estDateStockable` réutilisé, contradiction levée. **L4** : motif « TVA, epic du contributeur » repris (`formulaires-inventory.test.ts:43-45` lu). **L5** : `sitesTotal` (`i18n-keys.test.ts`) et `CLES_RELEVEES` (`i18n-un-repli-par-cle.test.ts:324`, lu : 533) nommés en AC9/T7 ; repli identique. **L6** : « place réservée » écrit en AC6. **L7** : M17 et angle mort « par fichier ». **L8** : tests `004.12.2026`, `4.012.2026`, M16. **L9** : séparation des lignes factures de `date-filtre-frappe.spec.ts`. **L10** : six modules listés, signal déclaré, section « Découpage proposé au Project Lead » (arbitrage de Guy, pas de découpage par l'agent). **L11** : #1897 « Plus tard », #950 v0.27.0 portée par une story de correction à part. **L12** : lieu nommé (aucun chapitre général : `comptabilite-analytique.tex` + une phrase dans `facturation.tex`), PDF relu après régénération locale. Aucun finding écarté. Tendance : P1 = 0/0/6/12. Modèle : Opus ; **passe suivante : P2 complète, Sonnet**, contexte frais.
