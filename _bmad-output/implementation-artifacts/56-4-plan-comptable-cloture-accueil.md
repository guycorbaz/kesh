# Story 56-4 : plan comptable, clôture, réévaluation, accueil — le compte ouvre le grand livre de la période de la page

Status: done

Epic : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`, décisions D1, D3, D5, D6 et D7. Sites de
l'inventaire : **P1**, **X1**, **X3** et **H1**, tous **sans surlignage**, et, depuis le 2026-11-28, **S1**, **S5**, **S6**
et **S7** (groupe A des décisions du mainteneur : l'icône de D14). Issue : #À-VENIR (a). Release : celle de
l'epic. **Frontend seulement.**

Cette story suit la 56-2, pour le rendu du défilement, la 56-3, pour `splitAroundPlaceholder` et `guardUnsavedChanges`,
et, **depuis le 2026-11-28, la 56-5**, pour `LedgerIconLink` (D14) : elle se développe **après la 56-5** (ordre changé
au fichier d'epic, § *Décisions du mainteneur du 2026-11-28*).

**Décisions du mainteneur du 2026-11-28**, versées ici le même jour :
- **S1, S5, S6 et S7** reçoivent l'icône « Grand livre » à côté de leur sélecteur (AC-9) ;
- la **garde** devient un **dialogue de confirmation** (D12 récrite) : l'AC-8 (réévaluation) est récrite, et les deux
  pages de réglages qui portent l'icône sont gardées (AC-9) ;
- **X3** passe à `AccountLink` (AC-4, inchangé) ;
- **Q4** (surligner les réévaluations passées) **non soumis** : hors du périmètre, la story n'en a pas besoin ;
- la contrepartie d'une réévaluation (**X4**, groupe B) reste du texte, sans coupe.

## Story

En tant que comptable,
je veux que le libellé de quatre sortes de comptes ouvre le grand livre de ce compte sur la période naturelle de la page,
par le même composant :
- un compte du plan comptable ;
- un compte en devise non réévalué (*Préparer la clôture*) ;
- une ligne de réévaluation ;
- un poste de charge de l'accueil ;
- un compte de change ou de TVA désigné des réglages, par une icône à côté de son sélecteur,

afin de passer de la liste ou du contrôle au détail des mouvements, puis de revenir par *Retour*.

## Modules touchés (règle de splitting préventif)

**Six modules** depuis le 2026-11-28 (quatre avant), comptés selon la règle du fichier d'epic (D10). ⚠️ **Signal de
splitting déclaré au mainteneur** (fichier d'epic, Q16) ; *repli* s'il le refuse : S1 et S5 à S7 sortent vers une issue, la
story revient à quatre modules.
- `accounts` : `routes/(app)/accounts/+page.svelte` ;
- `fiscal-years` : `FiscalYearChecks.svelte`, `closing-checks-labels.ts`, `RevaluationPanel.svelte` ;
- `homepage` : `ExpensePieCard.svelte` ;
- `settings` (feature) : `lib/features/settings/CurrencySettingsSection.svelte` (S1, garde) et
  `SessionIdleSection.svelte` (garde de la durée de session) ;
- `settings` (route) : `routes/(app)/settings/+page.svelte` (gardes des blocs de la société et du verrou) et
  `routes/(app)/settings/invoicing/+page.svelte` (S5 à S7, garde) ;
- `docs/manual/fr/user-manual.tex`.

`LedgerIconLink` (56-5), `guardUnsavedChanges` (56-3) et `splitAroundPlaceholder` (56-3) sont lus par import et ne comptent
pas.

S'y ajoute `frontend/tests/e2e`. **Aucune clé i18n neuve** : les messages K9 sont coupés sur un marqueur (D7), l'icône
reprend le titre de la 55-2 et le dialogue de la garde ses trois clés de la 56-3. Les
fichiers de test ne comptent pas (D10). Le compteur de `lib/shared/i18n-libelle-en-dur.test.ts` ne devrait pas bouger,
la story ne créant aucune fonction `…Label` ou `…Text`. S'il bouge, la garde le dit, et la valeur relevée va au Change
Log.

## Ce qui se lit au code

Relevé à `origin/main` `fbfa64a27`, et `epic/47-comptes-miroirs` pour le plan comptable.

- **P1 — le plan comptable.**
  - `routes/(app)/accounts/+page.svelte:589-590` rend le numéro (`account-row-{n}-number`) et le nom de chaque ligne.
  - `showArchived` est un `$state` (`:89`), hors de l'URL.
  - `loadAccounts()` lit `showArchived` (`accounts = await fetchAccounts(showArchived)`, `:218-222`). Elle est appelée par
    le `$effect` de chargement (`:546-552`) et par l'`onchange` de la case (`:563`).
  - Les actions sont réservées à `canModify` (`:541-544`).
  - Tests : `accounts-page.test.ts` et `accounts-currency.test.ts`. Ils simulent `accounts.api` (`:39`, `:26`), mais pas
    `fiscal-years.api`.
  - L'Epic 47 ajoute les comptes miroirs (`AccountMirrorField`).
- **X1 — le contrôle K9.**
  - `FiscalYearChecks.svelte:360-364` rend `<li>{notRevaluedText(a)}</li>`.
  - `notRevaluedText` (`closing-checks-labels.ts:95-120`) compose quatre messages qui commencent par « { $account } : »
    en français et par « { $account }: » dans les autres locales (`fr-CH:1159-1162`, `de-CH`, `en-CH` et
    `it-CH:1090-1093`), avec `account = ${a.number} ${a.name}`.
  - Les quatre messages sont `fiscal-years-checks-k9-not-postable`, `-no-rate`, `-out-of-range` et `-delta`.
  - Tests : `FiscalYearChecks.k9.test.ts:58-60`, qui lit le `textContent`.
  - La garde `i18n-libelle-en-dur.test.ts:383` nomme `notRevaluedText`.
  - La période est `checks.startDate` / `checks.endDate` (`:136`).
  - Le dialogue des contrôles (`fiscal-years/+page.svelte:796`) monte `FiscalYearChecks`, qui monte la réévaluation en mode
    `notice`, cours en lecture (`FiscalYearChecks.svelte:369`).
- **X3 — la réévaluation.**
  - `RevaluationPanel.svelte:355-361` est **déjà un lien** :
    `<a class="underline" href={ledgerHref(line.accountId, preview.startDate, preview.endDate)}
    data-testid="revaluation-ledger-{id}">{line.accountNumber} {line.accountName}</a>`, sans `title`.
  - En mode `full` (`fiscal-years/+page.svelte:823-836`, `RevaluationPanel.svelte:75`), le panneau a des champs de cours
    (`:224-231`) et des cases (`:341-350`).
  - Le manuel dit « numéro et nom (lien vers son grand livre) » (`user-manual.tex:1292` à `origin/main`, `:1285` sur la
    base de la branche).
- **H1 — l'accueil.**
  - `ExpensePieCard.svelte:202` : `<a class="text-primary underline" href={postHref(post.accountId)}
    data-testid="homepage-chart-post-link">{post.number} {post.name}</a>`, sans `title`.
  - `postHref` (`:63-64`, sur `ledgerHref`) sert aussi la marque de chaque part du graphique (`data-href`, `:128` ; suivie
    par `followMark`, `:91`).
  - Tests : `HomepageCharts.test.ts:135` (`textContent` qui contient « Loyer »), et `homepage-charts.spec.ts:129` (clic
    sur l'arc).

## Critères d'acceptation

1. **AC-1 — Plan comptable (P1).**
   - Chaque ligne devient un `AccountLink` à `children`, sans `label` (les deux sont exclusifs, 56-1), avec
     `accountId = account.id` et `at = { today: true }` : le grand livre de l'exercice en cours, sinon du plus récent (D3).
   - La mise en forme d'aujourd'hui est gardée par la propriété `children` (56-1). Les deux `<span>` d'aujourd'hui
     deviennent le contenu du lien, avec leurs classes et leurs `data-testid` : `account-row-{n}-number`, et
     `account-row-{n}-name`, que lit `accounts.spec.ts:136`.
   - `linkClass` vaut `flex items-center gap-3 min-w-0` plus la classe du lien. Le lien reprend ainsi le `gap-3` de `:588`,
     et la troncature `truncate` du nom (`:590`) reste possible.
   - **Le repli**, avant la résolution de la période, rend les mêmes `children` **sans `<a>`** (56-1). Les `data-testid` et
     la mise en forme sont donc présents dès le premier rendu.
   - **Tous les comptes sont liés** : archivés, non imputables (un compte devenu non imputable peut porter un solde,
     manuel `:978` sur la base de la branche, « non imputable qui porte encore un solde ») et miroirs de l'Epic 47. Un grand livre vide est un résultat juste.
   - *Constat* : Vitest de la page.
     - Cas :
       - `href` ;
       - compte archivé ;
       - compte non imputable ;
       - avant résolution, les `data-testid` sont présents, sans `<a>`.
     - `accounts-page.test.ts`, `accounts-currency.test.ts` et `accounts-mirror.test.ts` (Epic 47, s'il est repris)
       simulent `listFiscalYears` par `vi.mock` de `fiscal-years.api` (qui ne rend que `{ listFiscalYears }`, aucun autre
       export n'étant lu, `provider-review.ts:7` n'en important qu'un type). Ils appellent `resetLinkPeriodCache()` avant
       chaque test, et déjà `authState.login`.
     - « Avant résolution » : `listFiscalYears` rend une promesse tenue en suspens, puis résolue.
2. **AC-2 — Le filtre du plan comptable revient au *Retour*.**
   - La page pose un `snapshot` : `capture` rend `{ showArchived }`, `restore` le remet. Le rechargement suit le
     `$effect` existant, qui dépend de `showArchived` (`:546-552`). Cette dépendance est voulue, et elle est écrite en
     commentaire.
   - Une réponse arrivée avec un `showArchived` périmé est ignorée, par un numéro de séquence comme ailleurs dans le dépôt.
   - SvelteKit rétablit aussi le `snapshot` **au rechargement** (`client.js:742`, `:2662-2665`). Le filtre survit donc à
     un rechargement de la page, ce qui est voulu, car c'est le même onglet.
   - *Constat* :
     - Vitest : après `restore({ showArchived: true })`, la liste chargée contient la ligne archivée ; une réponse `false`
       arrivée après est ignorée ;
     - E2E (AC-6) : une **ligne archivée est visible** après *Retour*, et après `page.reload()`.
3. **AC-3 — Contrôle K9 (X1).**
   - `notRevaluedText(a, account = \`${a.number} ${a.name}\`)` gagne un second paramètre, facultatif. Le `<li>` l'appelle
     avec le marqueur de `splitAroundPlaceholder` (56-3), puis coupe le texte. Les quatre branches ne sont pas recopiées.
     Si la coupe échoue (`null`), le message ordinaire est rendu, le compte en texte.
   - Le compte est un `AccountLink`, avec `label` = « numéro nom », `accountId = a.accountId`, la période de l'exercice
     contrôlé (`from = checks.startDate`, `to = checks.endDate`) et `testId = fiscal-year-checks-k9-link-{accountId}`. Le
     Vitest K9 le cible par ce `data-testid`.
   - **Aucune clé neuve.** La ponctuation de chaque locale est celle du message.
   - Le clic quitte la page, donc ferme le dialogue (D6).
   - *Constat* :
     - `FiscalYearChecks.k9.test.ts` : `href` du lien neuf, et `textContent` identique à aujourd'hui (`:58-60`), pour les
       motifs de ses données ; le quatrième motif (`out-of-range`) est couvert par un cas de Vitest ajouté ;
     - le compteur de `i18n-libelle-en-dur.test.ts` est relevé de la garde, non additionné, et sa nouvelle valeur va au
       Change Log.
4. **AC-4 — Réévaluation (X3) et accueil (H1).**
   - Les deux liens passent par `AccountLink`, avec :
     - `label` = « numéro nom », le texte d'aujourd'hui ;
     - `linkClass` = la classe d'aujourd'hui : `underline` pour X3, `text-primary underline` pour H1 ;
     - le `data-testid` d'aujourd'hui ;
     - la période d'aujourd'hui, celle que le code construit déjà.
   - **Seul changement visible** : le titre de la 55-2 (« Voir le détail dans le grand livre ») apparaît au survol. Il
     est dit au Change Log et capturé.
   - **H1, une source pour deux URL.** `postHref` reste la source de l'URL de la marque du graphique. Le lien du tableau
     rend un `AccountLink` dont le `href` doit lui être égal.
   - **La garde DRY** : `grep -rn "ledgerHref(" frontend/src --include=*.svelte` ne rend que `AccountLink.svelte` et
     la fonction `postHref` d'`ExpensePieCard.svelte`, qui sert la marque. La sortie va au Change Log.
   - **X3 en mode `full` est une saisie** (D6). Le lien existe déjà, et la perte des cours modifiés au clic est un
     comportement d'aujourd'hui. Il reste inchangé, et le manuel le dit (AC-7). *(Remplacé par D12, 2026-11-26 au soir :
     des cours ou des cases modifiés retiennent le lien, AC-8 ; le lien reste.)*
   - Le surlignage des réévaluations passées est **hors de la story** (Q4).
   - *Constat* :
     - `HomepageCharts.test.ts` et `RevaluationPanel.test.ts` passent sans changement d'assertion de texte ;
     - Vitest : le titre neuf sur H1 et sur X3 ;
     - Vitest, **filet** déclaré tel (vert avant le correctif) : `href` du lien du tableau égal au `data-href` de la
       marque.
5. **AC-5 — Rien d'autre ne bouge.**
   - Aucun lien dans les dialogues de création, de modification ou d'archivage d'un compte (P2 à P9), ni dans les cases de
     la réévaluation (X2).
   - Les droits sont inchangés.
   - `axe` sans violation, sur le plan comptable et sur le dialogue *Préparer la clôture*, dans les blocs E2E de l'AC-6.
   - Les Vitest existants passent, et les adaptations sont nommées au Change Log : `FiscalYearChecks.k9.test.ts`,
     `accounts-page.test.ts`, `accounts-currency.test.ts`, `HomepageCharts.test.ts`, `RevaluationPanel.test.ts`, et
     `accounts-mirror.test.ts` si l'Epic 47 est repris.
6. **AC-6 — E2E du *Retour*.** `frontend/tests/e2e/account-links.spec.ts`, bloc `56-4`, fenêtre basse (56-2, AC-7), page
   défilée à la main.
   - **Plan comptable** :
     1. un compte archivé par l'API ;
     2. cocher « archivés », défiler, cliquer sur un compte : le grand livre de l'exercice courant s'ouvre ;
     3. revenir par *Retour* : `/accounts`, la case est cochée, la ligne archivée est visible, et `window.scrollY` est
        rendu à ±2 px.
   - **Préparer la clôture**, dans un fichier à part, `account-links-k9.spec.ts`, qui a sa propre mise en place :
     1. le montage de `fx-revaluation.spec.ts` : preset `with-company-no-fy` et réensemencement (`:40-42`), activation du
        multi-devises (`:114`), exercice (`:131`), puis un compte en devise non réévalué. Les helpers locaux de ce fichier
        (`:48-76`) et le montage du corps du test (`:107-140` : activation, compte USD, exercice, cours, écriture) sont
        **extraits** dans `helpers/api-fixtures.ts`, sous une fonction `mountFxRevaluation(ctx)` (DRY), et non recopiés.
        `login` est importé de `helpers/bank-import-fixtures.ts:26`, où il existe déjà ;
     2. défiler, ouvrir le dialogue, puis cliquer sur le lien K9 (`data-testid="fiscal-year-checks-k9-link-{accountId}"`, pour
        ne pas le confondre avec le lien X3 du même compte, dans le panneau) : le grand livre de l'exercice
        contrôlé s'ouvre ;
     3. revenir par *Retour* : `/settings/fiscal-years`, le dialogue est fermé, et le `body` n'a gardé ni
        `pointer-events: none` ni blocage du défilement, et `window.scrollY`, lu avant l'ouverture du dialogue, est rendu à
        ±2 px.
   - Sans le correctif, le test rougit : aucun lien sur le plan comptable, aucun sur K9.
7. **AC-7 — Manuel.** Les lignes sont relevées au T0, sur la base de la branche.
   - § *Plan comptable*, *Visualisation* (vers `:429-432`) : une phrase sur le lien et l'exercice courant.
   - § *Préparer la clôture*, item K9 (vers `:963-978`) : une phrase sur le lien.
   - § *La réévaluation de fin d'exercice*, *L'aperçu* (`\paragraph{L'aperçu.}`, `:1292` à `origin/main`, `:1285` sur la base
     de la branche) : la phrase reste vraie, puisque le nom reste dans
     le lien. S'y ajoute une phrase : des cours ou des cases ayant été modifiés, Kesh demande confirmation avant de suivre
     le lien — *Rester sur la page* ou *Quitter sans enregistrer* (D12, récrite le 2026-11-28).
   - § *Réglages* (comptes de change, relevé au T0) et § des comptes de TVA désignés de la facturation (relevé au T0) :
     une phrase sur l'icône « Grand livre » à côté du sélecteur, et sur la confirmation demandée si des réglages modifiés
     ne sont pas enregistrés ; et la limite de D12 (Q18, **défaut proposé, la question restant ouverte** ; la phrase suit
     la réponse du mainteneur) : la déconnexion volontaire n'est pas retenue.
   - § *Revenus, dépenses et principaux postes* (vers `:276`) : rien, la phrase restant vraie.

   Le PDF aplati est contrôlé, par `pdftotext` puis `grep -F`, et la phrase est citée. `.tex` seul.

8. **AC-8 — La réévaluation modifiée demande confirmation** (D12, *récrite le 2026-11-28 par la décision du mainteneur*).
   - `RevaluationPanel.svelte`, en mode `full` seulement, appelle `guardUnsavedChanges` (56-3, AC-9, lu par import :
     aucun module de plus) : `isDirty` est vrai quand un cours ou une case **diffère de l'aperçu chargé** (`fetchRates`,
     cases d'aujourd'hui) ; remettre la valeur d'origine le remet à faux ; la réévaluation passée (`onPosted`) le fait
     tomber. Le mode `notice` (K9, lecture) n'a pas de garde.
   - Le lien X3, le menu, un onglet et le *Retour* du navigateur font paraître le dialogue de la 56-3 (« Vous avez des
     modifications non enregistrées », *Rester sur la page* par défaut, *Quitter sans enregistrer*) ; la fermeture de
     l'onglet, l'avertissement du navigateur. La fermeture du dialogue de réévaluation par son bouton n'est pas une
     navigation : elle reste celle d'aujourd'hui (hors de la décision ; issue h).
   - Aucune clé neuve.
   - *Constat* : Vitest de `RevaluationPanel` — cours modifié : `cancel` au lien, dialogue demandé ; cours remis à sa
     valeur : le lien part ; mode `notice` : aucune garde. E2E, bloc `56-4` : cours changé dans le dialogue, clic sur X3 →
     l'URL ne change pas, le dialogue de confirmation paraît ; *Rester* (et, dans un second passage, Échap) → le dialogue
     de confirmation se ferme, **le dialogue de réévaluation reste ouvert**, le cours saisi est toujours là, le focus
     revient au lien X3 ; *Quitter sans enregistrer* → le grand livre.
9. **AC-9 — L'icône « Grand livre » des réglages (S1, S5, S6, S7)** (groupe A des décisions du mainteneur du 2026-11-28,
   D14).
   - **S1** — `CurrencySettingsSection.svelte`, à côté de chacun des trois sélecteurs (gain, perte, conversion ;
     `:237-293` à la base de la branche, relevés au T0) : un `LedgerIconLink` (56-5), `accountId` = la valeur courante du
     sélecteur (`gainId`, `lossId`, `transitId`), `at = { today: true }`, `testId = settings-fx-{gain|loss|transit}-ledger`.
     Visible pour tout rôle, le sélecteur fût-il désactivé (lecture pour qui n'est pas Administrateur) ; rien sans compte
     choisi.
   - **S5, S6, S7** — `routes/(app)/settings/invoicing/+page.svelte`, à côté des sélecteurs du compte de TVA due, du
     compte de TVA récupérable et du compte de décompte de TVA (sélecteurs `:624`, `:639`, `:654` à `ec93c63a2`) : un `LedgerIconLink`, `accountId` =
     `vatPayableId`, `vatRecoverableId`, `vatDecompteId`, `at = { today: true }`,
     `testId = settings-invoicing-vat-{payable|recoverable|decompte}-ledger`. Les autres sélecteurs (S2 à S4, S8, S9)
     restent sans icône.
   - **Même motif** : l'icône suit le sélecteur sur la même ligne (`flex items-center gap-2`, le sélecteur gardant sa
     largeur utile) ; libellés, `id`, `for` et `data-testid` existants inchangés.
   - **La garde** (D12) : les deux pages de réglages sont des pages d'édition que l'icône fait quitter ; la garde couvre
     **toute la page**, non la seule section de l'icône (validation ciblée du 2026-11-28, V-2).
     - `/settings` : **chaque section modifiable** porte sa garde, sur sa propre référence (la valeur lue, la base
       d'édition d'un bloc de la société, l'état vide du verrou ; détail ci-dessous). La section des devises
       (S1) : `CurrencySettingsSection` appelle `guardUnsavedChanges({ isDirty: () => dirty })`, sur son `dirty` existant
       (`:113-119`), qui compare déjà aux valeurs chargées (`company`) ; l'enregistrement réussi met `company` à jour
       (`onSaved`), et la garde tombe. Les **sept hôtes** de garde de la page, ensemble clos relevé à `ec93c63a2` (les
       sections banque, clés d'API et utilisateurs n'ont aucun champ) :
       1. à 4. les **quatre blocs de la société** de `routes/(app)/settings/+page.svelte` — nom, courriel, contact
          (téléphone, site), adresse : chacun en édition (`nameEditing`, `emailEditing`, `contactEditing`,
          `addressEditing`) garde sa saisie sur la **référence qu'il tient déjà**, `nameBase`, `emailBase`, `contactBase`,
          `addressBase` (`:174-194`), par `sameBlockValues` (avec `ADDRESS_NORMALIZERS` pour l'adresse) : sale si un bloc en
          édition diffère de sa base ; fermer ou enregistrer le bloc lève sa garde ;
       5. la **section des devises** (S1), ci-dessus ;
       6. le **verrou des livres** (`:1155-1184`) : ses champs commencent vides, donc « modifié » veut dire « non vide »
          (différent de l'état chargé), **pour les seuls champs visibles** : la date du verrou (`lockThrough`) toujours, la
          date et le motif de déverrouillage (`unlockThrough`, `unlockMotif`) seulement quand leur panneau est ouvert (replier le panneau, `:1164`, ne
          laisse pas de garde sur un champ caché). La pose réussie vide `lockThrough` (`:713`) et lève la garde ; la levée
          réussie vide `unlockThrough` et `unlockMotif` (`submitUnlock`, `:736-738`) et la lève de même ; une date de
          déverrouillage saisie seule suffit à garder (cas Vitest) ;
       7. la **durée de session** (`lib/features/settings/SessionIdleSection.svelte`, module `lib/features/settings`
          déjà compté) : sale si la valeur saisie diffère de la valeur lue ; l'enregistrement réussi la fait tomber.

       Plusieurs gardes, un seul dialogue (56-3, AC-9). Le nombre de modules ne change pas.
     - `/settings/invoicing` (S5 à S7) : la page relève, au chargement, après chaque enregistrement réussi (`save`,
       `:291`) **et après le rechargement sur conflit 409** (`:366-385`), les valeurs de ses champs ; `isDirty` compare les
       valeurs courantes à ce relevé (tous les champs du formulaire, non les seuls comptes de TVA).
   - *Constat* : Vitest de `CurrencySettingsSection` et de la page de facturation : `href` de chaque icône (exercice
     courant), rien sans compte, icône présente pour un rôle en lecture (S1), icône qui suit le compte choisi ; garde :
     un champ changé retient le lien de l'icône, remis à sa valeur il part, après enregistrement il part, après le
     rechargement sur 409 il part ; sur `/settings`, **chacun des sept hôtes** modifié retient le lien de S1 et redevient
     propre à sa valeur d'origine (un cas par hôte ; mutation : garde d'un hôte retirée → son cas rougit). E2E, bloc
     `56-4` : sur `/settings/invoicing`, clic sur l'icône du compte de TVA due → grand livre de ce compte → *Retour* →
     `/settings/invoicing`, `window.scrollY` rendu ; un champ changé, clic sur l'icône → dialogue → *Rester*. `axe` sans
     violation sur les deux pages.

## Tests à écrire, et la preuve du rouge

- **Rouges sans le correctif** :
  - le Vitest de la page du plan comptable ;
  - `FiscalYearChecks.k9.test.ts`, pour le lien ;
  - le test du titre neuf de H1 et de X3 ;
  - *(2026-11-28)* `CurrencySettingsSection.test.ts`, `SessionIdleSection.test.ts`, `settings-page.test.ts` (existant), la
    page de facturation (`routes/(app)/settings/invoicing/settings-invoicing-page.test.ts`) et `RevaluationPanel.test.ts`, pour l'icône et la garde (AC-8, AC-9) ;
- **Filets de non-régression**, déclarés tels (verts avant le correctif) :
  - le texte de `HomepageCharts.test.ts` et de `RevaluationPanel.test.ts` ;
  - l'égalité `href` / `data-href` ;
  - un Vitest qui lit les quatre `messages.ftl` et vérifie que chacune des quatre clés visées porte un et un seul
    `{ $account }` : `fiscal-years-checks-k9-not-postable`, `-no-rate`, `-out-of-range` et `-delta`. Une traduction qui
    perdrait le marqueur retomberait sinon en texte, sans signal.
- Journal : `kesh-gate-logs/s56-4/vitest-rouge-avant.log`.

## Recette visuelle

Captures en thème clair, dans `kesh-gate-logs/s56-4/` :
- le plan comptable ;
- le dialogue *Préparer la clôture*, K9 ;
- la réévaluation, avec le titre au survol ;
- l'accueil, avec le titre au survol ;
- les réglages des devises (S1) et de la facturation (S5 à S7), avec l'icône, et le dialogue de confirmation ;
- la réévaluation modifiée, dialogue de confirmation ouvert.

## Tâches

- [x] **T0** — Relever les lignes sur la branche, après la reprise de l'Epic 47 si elle a eu lieu. Prouver que
      `page.reload()` garde le `snapshot` (`persist_state` à `beforeunload`).
- [x] **T1** — Écrire les tests rouges.
- [x] **T2** — P1 et le `snapshot` de la page.
- [x] **T3** — X1.
- [x] **T4** — X3 et H1 sur `AccountLink`.
- [x] **T4bis** — La garde sur la réévaluation (AC-8), après la 56-3.
- [x] **T4ter** — L'icône et la garde des réglages (AC-9), après la 56-5.
- [x] **T5** — Manuel, E2E et captures.
- [x] **T6** — Gates.

## Gates

- **Frontend** : les quatre commandes.
- **E2E** : `account-links.spec.ts`, `homepage-charts.spec.ts`, `fx-revaluation.spec.ts`,
  `fiscal-year-closing-journey.spec.ts`, `account-links-k9.spec.ts`, `accounts.spec.ts` et, depuis le 2026-11-28, les specs
  des réglages (devises, facturation ; relevées au T0).
- **À la clôture** : `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'`, le manuel changeant. Le test des
  catalogues K9 est un Vitest, lancé par `npm run test:unit`.

## Note de version

*Plan comptable, clôture, accueil* : un compte du plan comptable ouvre son grand livre de l'exercice en cours (ou du plus
récent), et un compte
en devise non réévalué celui de l'exercice à clore. *Retour* ramène à la liste, filtre « archivés » compris. Dans les
réglages, une icône « Grand livre » à côté des comptes de change et des comptes de TVA désignés ouvre leur grand livre ;
des réglages ou des cours de réévaluation modifiés demandent confirmation avant de quitter la page. (refs
#À-VENIR)

## Dev Notes

### Choix et écarts

- **C-56-4-1 — L'exercice en cours, sinon le plus récent, pour le plan comptable.** La page n'a pas de période, et l'exercice du jour est la
  question la plus fréquente.
- **C-56-4-2 — K9 coupé sur un marqueur.** Il n'y a ni clé neuve ni concaténation.
- **C-56-4-3 — H1 et X3 gardent leur texte et leur classe.** Seul le titre s'ajoute.

### References

- `epic-56-liens-de-compte.md`, D1, D3, D5, D6 et D7.
- Inventaire : P1, X1, X3 et H1.

## Dev Agent Record

### Agent Model Used

Opus 5.5 (agent de développement), 2026-11-30.

### Completion Notes List

- **Commits** (sur `epic/56-liens-de-compte-v2`) : `a5a3cddd3` T0 ; `977380994` tests rouges ; `cb44c52a6` code (et la
  correction des quatre tests du plan comptable, voir plus bas) ; `16a7a64f7` manuel ; `5b6ba1be0` E2E ; puis ce record.
- **Gates** (journaux sous `$GATE_LOGS/s56-dev2/56-4/`) :
  - frontend complet, au commit `cb44c52a6` (`front-1/`) : `check` 0, `lint-i18n-ownership` 0, `test:unit` **360
    fichiers, 6417 tests verts** (gardes `sitesTotal` et `CANDIDATES_ATTENDUES` comprises, inchangées), `build` 0 ;
  - `cargo fmt --check` 0 et `clippy --workspace --all-targets -D warnings` 0 (`clippy/`) ;
  - nextest `-p kesh-i18n` **43/43** (`nextest-i18n.log`), `-p kesh-api -E 'binary(textes_coherents)'` **38/38**, G26
    comprise (`nextest-textes.log`) ;
  - E2E de la story, au commit `5b6ba1be0` (`e2e-2/`) : `account-links-k9.spec.ts` (3), `account-links.spec.ts`
    **entier** (19, blocs 56-1 à 56-5) et `fx-revaluation.spec.ts` (2), **24/24** ; un premier passage (`e2e-1/`) avait
    rendu 2 échecs, tous deux de mes tests (voir E6 et E7) ;
  - E2E des écrans voisins (`e2e-voisins/`) : `accounts`, `homepage-charts`, `fiscal-year-closing-journey`,
    `fiscal-years`, `multi-currency`, `company-address`, `company-contact-details`, `company-name`, `settings-email-test`,
    `settings-rounding-account`, `invoice-settings-write-off-accounts`, `invoice-minimum-amount`, `homepage-settings` :
    **60/60** ;
  - pas de suite E2E complète (fin d'epic).
- **Captures** (thème clair, `$GATE_LOGS/s56-dev2/captures/`) : `56-4-1-plan-comptable-compte-archive`,
  `-2-accueil-poste-titre`, `-3-facturation-icone-tva-due`, `-4-facturation-dialogue-modifications`,
  `-5-k9-lien-du-compte`, `-6-reevaluation-titre-du-lien`, `-7-reevaluation-dialogue-modifications`,
  `-8-devises-icones`, `-9-devises-dialogue-modifications`. Le titre au survol n'est pas rendu par une capture
  (infobulle du navigateur) : le survol est fait, et l'attribut `title` est vérifié par Vitest et par l'E2E. Au plan
  comptable, le numéro garde sa couleur atténuée et le nom celle du texte (classes des `<span>` d'aujourd'hui) : le
  soulignement léger du lien seul signale le lien.
- **Rouge constaté** (`$GATE_LOGS/s56-dev2/56-4/vitest-rouge-avant.log`, avant tout code) : 10 fichiers, **33 rouges**,
  278 verts — chacun des cas nommés « rouges sans le correctif » ; les filets déclarés tels restaient verts (catalogues
  K9, 16 cas ; égalité `href` / `data-href` de H1 ; mode `notice` sans garde ; « rien sans compte » des icônes).
- **Après le code** : `vitest-vert-1.log` 12 fichiers, 359 verts, 4 rouges — les quatre cas AC-1 du plan comptable, faute
  du **test** et non du code (diagnostic écrit dans le document : le lien était rendu ; le test gardait l'élément `<span>`
  du repli, remplacé par celui du lien à la résolution de l'exercice, et le relisait détaché). Les tests relisent
  l'élément ; `vitest-vert-2.log` 2 fichiers, 34 verts.
- **P1 (AC-1, AC-2)** : `AccountLink` à `children` (les deux `<span>` d'aujourd'hui, leurs classes et `data-testid`),
  `at = { today: true }`, `linkClass = flex items-center gap-3 min-w-0` + `LINK_CLASS` importée ; tous les comptes liés.
  `snapshot { showArchived }` ; le rechargement suit l'`$effect` existant (dépendance écrite en commentaire) ; numéro de
  séquence `loadSeq` dans `loadAccounts()`.
- **X1 (AC-3)** : `notRevaluedText(a, account = …)` ; `k9Line()` passe `MARKER`, coupe par `splitAroundPlaceholder`, rend
  `AccountLink` (`label`, `from`/`to` de l'exercice contrôlé, `testId = fiscal-year-checks-k9-link-{id}`) ; `null` → le
  message en texte, compte remis. Aucune clé neuve ; **compteurs inchangés** : `sitesTotal` et `CANDIDATES_ATTENDUES`
  n'ont pas bougé (garde verte au gate frontend, aucune valeur à relever).
- **X3, H1 (AC-4)** : `AccountLink`, texte, classe (`underline`, `text-primary underline`), `data-testid` et période
  d'aujourd'hui ; le titre « Voir le détail dans le grand livre » s'ajoute (seul changement visible, capturé).
  **Garde DRY** après : `grep -rn "ledgerHref(" frontend/src --include=*.svelte` →
  `ExpensePieCard.svelte:69` (`postHref`, la marque du graphique) et `AccountLink.svelte:5,102` (commentaire et lien) ;
  `RevaluationPanel.svelte` n'appelle plus `ledgerHref`.
- **AC-8** : `RevaluationPanel`, mode `full` seulement, `guardUnsavedChanges` : sale si un cours est modifié
  (`modified`, d'aujourd'hui) ou si les cases diffèrent de la présélection chargée (`loadedSelection`, relevée par
  `apply(…, false)`) ; la passation réussie remet la référence avant `onPosted`. Le mode `notice` ne pose aucun
  `beforeNavigate`.
- **AC-9** : `LedgerIconLink` à côté de S1 (`settings-fx-{gain|loss|transit}-ledger`) et de S5 à S7
  (`settings-invoicing-vat-{payable|recoverable|decompte}-ledger`), même ligne (`flex items-center gap-2`, sélecteur
  `min-w-0 flex-1`) ; gardes : S1 sur `dirty` ; session sur la valeur lue ; `/settings` : les quatre blocs de la société
  (sur leur `*Base`, par `sameBlockValues`, `ADDRESS_NORMALIZERS` pour l'adresse) et le verrou (champs non vides, ceux du
  panneau seulement s'il est ouvert) ; `/settings/invoicing` : relevé `loadedForm` de tous les champs au chargement,
  après l'enregistrement et après le rechargement sur 409.
- **Fichiers de test adaptés** (AC-5) : `accounts-page.test.ts` (simulation de `fetchAccounts` qui transmet son
  argument ; `listFiscalYears` simulée ; cache vidé), `accounts-currency.test.ts` (`listFiscalYears` simulée vide, cache
  vidé : aucune assertion changée), `FiscalYearChecks.k9.test.ts` (simulation d'`i18nMsg` pilotable pour le repli),
  `RevaluationPanel.test.ts`, `CurrencySettingsSection.test.ts`, `SessionIdleSection.test.ts`, `settings-page.test.ts`
  et `settings-invoicing-page.test.ts` (simulation de `$app/navigation`, et des exercices pour les trois derniers) ;
  `HomepageCharts.test.ts` sans changement de simulation. Aucune assertion existante modifiée ; `accounts-mirror.test.ts`
  sans objet (Epic 47 non repris).
- **E2E** : `mountFxRevaluation(ctx)` extrait dans `helpers/api-fixtures.ts` avec `createAccountViaApi`,
  `accountIdViaApi`, `writeUsdViaApi` ; `fx-revaluation.spec.ts` s'en sert et importe `login` de
  `helpers/bank-import-fixtures.ts`.

- **Revue de code P1 remédiée** (2026-11-30 ; journaux sous `$GATE_LOGS/s56-dev2/56-4/remed-p1/`) — voir le Change
  Log. Gates : Vitest rouge (`vitest-rouge.log` 1 rouge / 22 ; `vitest-rouge-plan.log` 2 rouges / 21 ;
  `vitest-rouge-z.log` 1 rouge / 6), vert (`vitest-vert.log` 2 fichiers, 46 verts) ; mutation R1-2 exécutée
  (`vitest-mutation-r1-2.log` : lignes de reprise retirées de `submit`, le cas rougit) ; frontend complet au dernier
  commit (`front-3/`, à `4c1a24177`) : `check` 0 erreur (5565 fichiers), `lint-i18n-ownership` 0, `test:unit` **360
  fichiers, 6421 verts**, `build` 0 — `npm run check` type donc aussi les specs E2E (R1-4) ; E2E (`e2e-2/`, à
  `86c7aeee0`, dernier commit de production) : `account-links.spec.ts` entier, `account-links-k9.spec.ts`,
  `fx-revaluation.spec.ts`, `reconciliation-group.spec.ts` (aides élargies) : **39 passés, 1 rouge** (axe de
  `/settings`, E9) ; `account-links-k9.spec.ts` rejoué au dernier commit (`e2e-3/`) : **3/3**. Manuel inchangé :
  `textes_coherents` non rejoué.

### Écarts à la fiche

- **E1 — Une garde pour la page `/settings`, non une par bloc** : un seul `guardUnsavedChanges` de la page, dont
  `isDirty` est la disjonction des clauses des quatre blocs et du verrou, chacune sur sa propre référence ; S1 et la
  session gardent dans leur composant. Comportement identique (un seul dialogue), et chaque clause a son cas Vitest.
- **E2 — PDF du manuel non compilé** : `.tex` seul (consigne commune), comme la 56-3 (E3) ; `textes_coherents` a
  tourné. Les phrases écrites sont dans le `.tex`, d'un seul paragraphe chacune (pas de coupure qui trompe un `grep`).
- **E3 — Le bloc E2E de l'AC-8 (réévaluation gardée) et la capture de S1 sont dans `account-links-k9.spec.ts`**, non
  dans `account-links.spec.ts` : ils demandent une société multi-devises, activation irréversible que ce fichier isole
  (même raison que pour K9). Le bloc s'y appelle aussi `56-4`.
- **E4 — `axe` du plan comptable avant de cocher « archivés »** : une ligne archivée est atténuée (`opacity-50`,
  antérieure à la story), comme la ligne close de la 56-3, dont l'atténuation échouait au contraste ; par précaution,
  l'axe est contrôlé sur la liste sans archivés (le contraste de la ligne archivée n'a pas été mesuré).
- **E5 — Repli du plan comptable** : avant la résolution de l'exercice (premier affichage, cache vide), le repli
  d'`AccountLink` est un `<span>` sans classe, sans l'écart `gap-3` ; et si la lecture des exercices échoue,
  `resolveLinkPeriod` rend `null` et le repli reste jusqu'à la navigation suivante (revue P1, R1-5 : plus qu'« le temps
  d'une lecture »). Une espace entre les deux `<span>` du snippet sépare numéro et nom dans ce repli (« 6500 Frais de
  bureau ») et dans le nom accessible du lien ; entre les éléments flexibles du lien, elle n'est pas rendue.
  `AccountLink` (56-1) n'est pas touché (module hors de la story).
- **E6 — `axe` du dialogue *Préparer la clôture* borné à la ligne K9** : le dialogue entier rend des violations
  antérieures à la story (`e2e-1/e2e.log`) : contraste de « Rien à signaler » (`text-success`, `#16a34a` sur blanc,
  3.29 pour 4.5, trois nœuds) et `nested-interactive` / `no-focusable-content` du bouton *Fermer* (`Button` dans
  `Dialog.Close`). Aucune ne porte sur le lien neuf ; issues ci-dessous.
- **E7 — défilement du plan comptable** : le plan du preset `with-company` est court ; la page défile de quelques
  dizaines de pixels (34 px mesurés), et l'E2E exige un défilement non nul, comme `defilerBas` du bloc 56-3.
- **Q16 et Q18** : non tranchées à ce jour ; défauts de la fiche appliqués (six modules ; la déconnexion volontaire
  n'est pas retenue, dit au manuel).

- **E8 — Section « E-mail d'essai » de `/settings` hors de la garde** (revue P1, R1-6, décision écrite sans code) :
  la section (66-1b), arrivée par la fusion de la 0.22.0 après l'ensemble clos des « sept hôtes », porte deux champs
  (`settings-email-test-to`, `settings-email-test-language`). Ce ne sont pas des réglages : rien ne s'y enregistre, le
  bouton envoie un e-mail d'essai et l'adresse saisie n'est retenue nulle part. Partir en les laissant remplis ne perd
  aucune donnée de la société ; les garder retiendrait l'utilisateur pour une saisie jetable. Ils restent donc hors de
  la garde, comme la fermeture du dialogue de réévaluation par son bouton (issue h de l'epic). Le manuel, qui énumère
  les saisies gardées, ne les nomme pas et reste juste.
- **E9 — `axe` de `/settings` sur `main`** (revue P1, R1-3) : l'AC-9 contrôlée sur la page entière, non plus sur la
  seule section des devises. Une violation antérieure à l'epic : `definition-list` sur le `<dl>` de la section
  Organisation (`settings/+page.svelte:791`, balise de 2026-04, aucune balise de cette section touchée par la story ;
  `e2e-2/e2e.log`). La seule règle `definition-list` est écartée sur cette page (le reste de la section reste
  contrôlé) ; issue ci-dessous.
- **E10 — Confirmation sous la réévaluation** (trouvé en remédiant R1-1, hors du rapport) : arrivé sur
  `/settings/fiscal-years` par le menu, *Retour* depuis la réévaluation modifiée faisait bien paraître la
  confirmation, mais sous le dialogue de réévaluation (`unsaved-changes-stay` couvert, `e2e/e2e.log`). Le portail de
  bits-ui (2.16.5, `utilities/portal/portal.svelte`) se place dans le `body` au montage de son composant : la page,
  montée après le layout par la navigation, place son dialogue plus loin, et à `z-50` égal il passe devant. L'E2E
  d'avant arrivait par `page.goto`, d'où le vert. Correctif : `UnsavedChangesDialog` (56-3) en `z-[60]`, comme
  `SessionIdleWarning` ; cas Vitest, et l'E2E arrive désormais par le menu.
### Issues à ouvrir

- **LOW** — `frontend/src/lib/features/fiscal-years/FiscalYearChecks.svelte` (« Rien à signaler », `text-success`) :
  « Le statut « Rien à signaler » du panneau *Préparer la clôture* manque de contraste (3.29 pour 4.5, WCAG 1.4.3) ».
  Epic 56, story 56-4 (relevé par `axe`, antérieur).
- **LOW** — `frontend/src/routes/(app)/settings/fiscal-years/+page.svelte` (bouton *Fermer* des dialogues
  *Préparer la clôture* et *Réévaluer les devises*, `Button` dans `Dialog.Close`) : « Bouton imbriqué dans un bouton
  (`nested-interactive`, `no-focusable-content` d'axe) ». Epic 56, story 56-4 (relevé par `axe`, antérieur ; à
  rapprocher de toute issue déjà ouverte sur le motif `Dialog.Close` + `Button`).
- **LOW** — `frontend/src/routes/(app)/settings/+page.svelte:791` (`<dl class="grid grid-cols-2 …">` de la section
  Organisation) : « Le `<dl>` de la section Organisation des paramètres enfreint la règle `definition-list` d'axe
  (WCAG 1.3.1) ». Epic 56, story 56-4 (relevé par `axe` à la revue P1, antérieur à l'epic ; la règle est écartée de
  l'axe de `/settings` dans `account-links-k9.spec.ts`).
- La fermeture du dialogue de réévaluation par son bouton, non gardée, relève de l'issue h) de l'epic (déjà prévue).
- *(Revue P1 : les deux premières issues de cette liste sont soldées dans la story — numéro et nom accolés, R1-5 ; la
  double lecture de la case des archivés, corrigée avec son test.)*

- **LOW** (revue de code P2, R2-5, antérieur) — `frontend/src/lib/features/fiscal-years/RevaluationPanel.svelte` (`differsFromDefault`) : un cours effacé sans être retapé ne retient pas le *Retour* (un champ vide n'est pas « différent du défaut »). Epic 56, story 56-4. *(Annoté le 2026-11-30 : corrigé dans la story, voir le Change Log ; plus à ouvrir.)*
### File List

- `frontend/src/routes/(app)/accounts/+page.svelte`, `accounts-page.test.ts`, `accounts-currency.test.ts`
- `frontend/src/lib/features/fiscal-years/FiscalYearChecks.svelte`, `closing-checks-labels.ts`,
  `RevaluationPanel.svelte`, `FiscalYearChecks.k9.test.ts`, `RevaluationPanel.test.ts`, `k9-catalogues.test.ts` (neuf)
- `frontend/src/lib/features/homepage/ExpensePieCard.svelte`, `HomepageCharts.test.ts`
- `frontend/src/lib/features/settings/CurrencySettingsSection.svelte`, `SessionIdleSection.svelte`,
  `CurrencySettingsSection.test.ts`, `SessionIdleSection.test.ts`
- `frontend/src/routes/(app)/settings/+page.svelte`, `settings-page.test.ts`
- `frontend/src/routes/(app)/settings/invoicing/+page.svelte`, `settings-invoicing-page.test.ts`
- `frontend/src/lib/shared/navigation/UnsavedChangesDialog.svelte`, `UnsavedChangesDialog.test.ts` (revue P1, E10)
- `frontend/tests/e2e/account-links.spec.ts`, `account-links-k9.spec.ts` (neuf), `fx-revaluation.spec.ts`,
  `helpers/api-fixtures.ts`
- `docs/manual/fr/user-manual.tex`
- `_bmad-output/implementation-artifacts/56-4-plan-comptable-cloture-accueil.md`, `sprint-status.yaml` (bloc de l'Epic 56)

## Change Log

- 2026-11-26 : fiche créée au kickoff de l'Epic 56.
- 2026-11-26 : validation P1 (Sonnet) 0/1/6/5, remédiée et récrite.
  - V1-1 : `AccountLink` gagne `label` et `linkClass` (56-1), ce qui garde le texte et la classe de H1 et X3.
  - V1-2 : exception `postHref`, et test d'égalité.
  - V1-3 : tous les comptes sont liés.
  - V1-4 : `restore` recharge explicitement, et le test porte sur une ligne archivée.
  - V1-5 : coupe sur marqueur, ponctuation des locales gardée.
  - V1-6 : X3 en mode `full` est une saisie, comportement d'aujourd'hui, dit au manuel.
  - V1-7 : tests existants nommés.
  - LOW V1-8 à V1-12 repris : lignes du manuel, miroirs de l'Epic 47, dialogue fermé, données de K9, rédaction.
- 2026-11-26 : validation P2 (Opus) 0/0/4/7, remédiée.
  - V2-1 : `children` d'`AccountLink`, qui garde les deux `<span>` et leurs `data-testid`.
  - V2-2 : le rechargement garde le filtre, voulu et constaté.
  - V2-3 : un fichier E2E à part pour K9, avec le montage nommé.
  - V2-4 : la 56-4 après la 56-3, dans le fichier d'epic.
  - LOW V2-5 à V2-11 repris :
    - cache lu seulement avec `at` ;
    - `accounts-mirror.test.ts` ;
    - `href` neuf et motifs ;
    - dépendance de l'effet écrite ;
    - signature de `notRevaluedText` ;
    - filet et titre ;
    - rédaction.
- 2026-11-26 : validation P3 (Sonnet) 0/0/2/8, remédiée.
  - V3-1 : `label` et `children` exclusifs, repli sans `<a>` qui garde les `data-testid` (56-1).
  - V3-2 : cache de 60 s (56-1, D3), qui couvre un exercice créé dans la session.
  - LOW repris :
    - simulation de `listFiscalYears` ;
    - lignes du manuel, des deux bases ;
    - filets et test du titre ;
    - spec K9 aux gates ;
    - compteur hors comptage ;
    - helpers K9 extraits, et `testId` du lien K9 ;
    - rédaction ;
    - `linkClass` en `flex` ;
    - `axe` nommé ;
    - `reload` prouvé au T0 ;
    - garde des catalogues K9.
- 2026-11-26 : validation P4 ciblée (Opus) 0/0/1/6, et P4 du fichier d'epic (V4-7), remédiées : garde des catalogues K9 rangée parmi les filets, et retirée de la ligne `nextest` (V4-1) ; les quatre clés nommées (V4-2) ; renvoi au manuel `:978` rétabli (V4-3) ; raison de la simulation et promesse en suspens (V4-4) ; `testId` du lien K9 à l'AC-3 (V4-5) ; extraction `mountFxRevaluation` et import de `login` (V4-6) ; V4-7 à la 56-2.
- 2026-11-26 : validation P5 ciblée (Sonnet) 0/0/0/4 — **validation terminée**. Tendance : P1 Sonnet 0/1/6/5 → P2 Opus 0/0/4/7 → P3 Sonnet 0/0/2/8 → P4 ciblée Opus 0/0/1/6 → P5 ciblée Sonnet 0/0/0/4. Les quatre LOW se reprennent au **T0**, ligne lue citée au Change Log : V5-1 (`mountFxRevaluation(ctx)` rend `{ fyId, usdId, capitalId }`, rangés dans les `let` de `fx-revaluation.spec.ts`, dont les deux tests restent verts), V5-2 (citation `provider-review.ts:7` retirée : « `link-period.ts` ne lit que `listFiscalYears` »), V5-3 (fichier de la garde K9 nommé, lecture des `.ftl` par `fs` depuis `crates/kesh-i18n/locales/`, comme la garde « entre locales »), V5-4 (clauses de D10 rappelées dans la 56-6).
- 2026-11-26 (soir) : **D12 versée** (décision de l'utilisateur et avis UX) — la réévaluation modifiée retient le lien X3,
  le menu, les onglets et le *Retour* (AC-8, T4bis ; AC-4 et AC-7 annotés) ; dépend de la 56-3 pour le module. Sans passe
  de remédiation : une passe ciblée hors décompte la relit, ses points au-dessus de LOW vont au T0.
- 2026-11-28 : **décisions du mainteneur versées** (fichier d'epic, § *Décisions du mainteneur du 2026-11-28*) : AC-8
  récrite (dialogue de confirmation) ; AC-9 neuve (S1, S5 à S7 : icône de D14 et garde) ; story après la 56-5 ; six
  modules, signal déclaré (Q16) ; Q4 non soumis, hors périmètre. Passe ciblée de validation sur le versement
  (`kesh-gate-logs/s56-dev2/validation-decisions/`).
- 2026-11-28 : remédiation de la passe ciblée P1 (Opus) 0/1/3/8 : V-2 (garde sur toute la page `/settings`, une par
  section), V-5 (relevé après le 409), V-7 (dialogues empilés : *Rester* et Échap gardent la réévaluation ouverte),
  V-11 (phrase du manuel périmée retirée), V-12 (lignes).
- 2026-11-28 : remédiation de la passe ciblée P2 (Sonnet) 0/0/3/3 : W-3 (sept hôtes de garde, ensemble clos, références
  existantes des blocs de la société, verrou à vide, session dans `lib/features/settings`, un cas par hôte) ; W-6 (limite
  de la déconnexion volontaire au manuel).
- 2026-11-28 : remédiation de la passe ciblée P3 (Opus) 0/0/1/5 : X-1 (fichiers des gardes de `/settings` nommés dans les
  modules et les tests), X-2 (verrou : champs visibles seuls), X-4 (référence de chaque hôte).
- 2026-11-28 : remédiation de la passe ciblée P4 (Sonnet) 0/0/1/3 : V-1 (`unlockThrough` dans la garde du verrou), V-2
  (Q18 dite ouverte), V-4 (fichier de test nommé).
- 2026-11-28 : passe ciblée P5 (Opus) 0/0/0/3, validation du versement terminée ; au **T0** : deux cas Vitest pour le verrou,
  mutation « `unlockThrough` retiré de la garde » nommée (P5 V-2) ; la pose réussie lève la garde de `lockThrough` seul,
  le panneau de déverrouillage gardant la sienne (P5 V-3).
- 2026-11-30 : **T0 du développement** (branche `epic/56-liens-de-compte-v2`, tête `1e25c09b8` ; lignes lues
  dans le worktree, non recopiées de la fiche).
  - **Epic 47 non repris** : `grep -rln "AccountMirrorField\|accounts-mirror" frontend/src` ne rend rien ;
    `accounts-mirror.test.ts` n'existe pas. Les cas « miroir » de l'AC-1 et de l'AC-5 sont donc sans objet.
  - **P1** : `accounts/+page.svelte:89` `let showArchived = $state(false);` ; `:219-232` `loadAccounts()`, qui lit
    `showArchived` avant son premier `await` (`accounts = await fetchAccounts(showArchived)`, `:222`) — d'où la
    dépendance de l'`$effect` `:547-553` (`if (authState.isAuthenticated) { loadAccounts(); void loadCompany(); }`) ;
    `:564` l'`onchange={() => loadAccounts()}` de la case ; `:594` `<div class="flex items-center gap-3 min-w-0">`,
    `:595` le numéro (`account-row-{n}-number`), `:596` le nom (`account-row-{n}-name`, `truncate`).
  - **X1** : `closing-checks-labels.ts:95` `export function notRevaluedText(a: NotRevaluedAccount): string {`, quatre
    branches jusqu'à `:120` ; `FiscalYearChecks.svelte:367` `<li>{notRevaluedText(a)}</li>` ; `:372-377` la réévaluation
    en mode `notice`. Catalogues : `fr-CH:1201-1204` (« { $account } : »), `de-CH`, `it-CH`, `en-CH:1132-1135`
    (« { $account }: »), un seul `{ $account }` chacune. `FiscalYearChecks.k9.test.ts:19-22` simule
    `./fiscal-years.api` sans `listFiscalYears` : sans incidence, K9 passe `from`/`to`, non `at`.
  - **X3** : `RevaluationPanel.svelte:355-361` (`<a class="underline" href={ledgerHref(line.accountId,
    preview.startDate, preview.endDate)} data-testid="revaluation-ledger-{id}">`, sans `title`) ; les cours
    `:224-231` (`onchange` → `changeRate`, `:133-137`, qui tient `modified[currency] = differsFromDefault(…)`) ; les
    cases `:341-350` (`toggle`, `:124-131`) ; la passation `submit`, `:167-184` (`modified = {}` puis `load()`).
  - **H1** : `ExpensePieCard.svelte:63-65` `postHref` sur `ledgerHref`, `:202` le lien du tableau (`text-primary
    underline`, `homepage-chart-post-link`, sans `title`).
  - **Garde DRY avant** : `grep -rn "ledgerHref(" frontend/src --include=*.svelte` rend `ExpensePieCard.svelte:64`,
    `RevaluationPanel.svelte:357` et `AccountLink.svelte:5,102`.
  - **S1** : `CurrencySettingsSection.svelte:113-119` `dirty` (comparé à `company`) ; sélecteurs `:237-300`
    (`settings-currency-gain`, `-loss`, `-transit`), sous `{#if enabled}`, `disabled={!editable}`.
  - **S5 à S7** : `settings/invoicing/+page.svelte:610-665` (sélecteurs `:624`, `:639`, `:654`, sans `data-testid`) ;
    chargement `onMount` `:242-289` ; `save()` `:291-396`, succès `:357-360`, rechargement sur 409 `:364-385`.
  - **Sept hôtes de `/settings`** : `+page.svelte` `nameEditing`/`nameBase` `:355-380`, `emailEditing`/`emailBase`
    `:249-272`, `contactEditing`/`contactBase` `:455-480`, `addressEditing`/`addressBase` `:555-578` (chaque
    enregistrement réussi ferme le bloc, p. ex. `closeEmailEdit()` `:293`) ; S1 `:1057-1061` ; verrou `:696-745`
    (`submitLock` vide `lockThrough` `:714`, `submitUnlock` vide `unlockThrough` et `unlockMotif` `:737-739`),
    panneau `:1173-1197`, bascule `:1165` ; session `SessionIdleSection.svelte` (valeur lue `apply`, `:29-32`).
  - **Manuel** (`docs/manual/fr/user-manual.tex`) : *Visualisation* `:453-457` ; K9 `:1186` (item *Comptes en devise à
    réévaluer*) ; *L'aperçu* `:1493` ; comptes de change `:1319-1333` ; comptes de TVA `:265` (aucune section des
    réglages de facturation n'existe : la phrase va à côté de la mention des comptes de TVA) ; accueil `:299`, inchangé.
  - **`page.reload()` garde le `snapshot`** : `@sveltejs/kit` 2.70.3, `src/runtime/client/client.js:2662-2665`
    (`addEventListener('beforeunload', …) { … persist_state(); …`), `:521-527` (`persist_state` → `capture_snapshot`
    puis `storage.set(SNAPSHOT_KEY, snapshots)`), `:742` (`restore_snapshot(current_navigation_index)` au démarrage).
  - **LOW de la validation P5 (2026-11-26)** : V5-1 suivi — `mountFxRevaluation(ctx)` rend `{ fyId, usdId, capitalId }`,
    rangés dans les `let` de `fx-revaluation.spec.ts` (`:99-101`) ; V5-2 suivi — `link-period.ts` ne lit que
    `listFiscalYears` (`:18`), les simulations ne rendent que lui ; V5-3 suivi — la garde des catalogues K9 est
    `lib/features/fiscal-years/k9-catalogues.test.ts`, qui lit les `.ftl` par `fs` depuis
    `../crates/kesh-i18n/locales/` (comme `lib/shared/i18n-entrees-a-variables.test.ts:34`) ; V5-4 hors de cette story
    (56-6).
  - **LOW de la passe ciblée P5 du versement (2026-11-28)** : P5 V-2 — deux cas Vitest pour le verrou (`lockThrough` ;
    panneau ouvert, `unlockThrough` seul) et un troisième, panneau replié avec une date saisie, propre ; P5 V-3 — la pose
    réussie lève la garde de `lockThrough` seul.
  - **Questions ouvertes, défauts appliqués** : Q16 (six modules) non tranchée par le mainteneur à ce jour — la
    recommandation de la fiche est suivie (S1, S5 à S7 dans la story) ; Q18 — défaut : la déconnexion volontaire n'est
    pas retenue, et le manuel le dit.
- 2026-11-30 : **développée** (T0 à T6) — AC-1 à AC-9 ; rouge 33 avant le code ; gates : frontend complet vert (6417
  Vitest), fmt et clippy, nextest i18n 43/43 et `textes_coherents` 38/38, E2E de la story 24/24 et des écrans voisins
  60/60 ; écarts E1 à E7 et issues au Dev Agent Record ; statut `review`, revue de code à faire.
- 2026-11-30 : **revue de code P1** (Opus, trois lentilles) 0/0/3/6, remédiée (`$GATE_LOGS/s56-dev2/56-4/remed-p1/`).
  - R1-1 (MEDIUM, production) : la garde de la réévaluation tient le cours à chaque frappe (`oninput` → `typeRate`),
    la relecture restant au `change` ; cas Vitest `fireEvent.input` sans `change` (rouge avant), E2E sans `Tab` avec
    *Retour* retenu — `ff4b78991`, `43972d96d`, `6dabcc722`.
  - R1-2 (MEDIUM) : le cas de la passation fait échouer la relecture qui suit, la garde ne tombe alors que par la
    reprise dans `submit` ; mutation exécutée, le cas rougit — `ff4b78991`.
  - R1-3 (MEDIUM) : `axe` sur `main` de `/settings` ; `definition-list` antérieure écartée, déclarée (E9) — `6dabcc722`,
    `4c1a24177`.
  - R1-4 (LOW) : `front.sh` complet au dernier commit (`front-3/`).
  - R1-5 (LOW, production) : espace entre les deux `<span>` du snippet ; Vitest (repli et lien), nom accessible vérifié
    par l'E2E ; E5 récrit ; issue 1 retirée — `ff4b78991`, `43972d96d`, `6dabcc722`.
  - R1-6 (LOW) : décision écrite, section « E-mail d'essai » hors garde (E8), sans code.
  - R1-7 (LOW) : focus au lien après Échap vérifié par l'E2E — `6dabcc722`.
  - R1-8 (LOW) : `expenseAccount` (préfixe, `version` rendue) et `setDesignatedAccountsViaApi` (compte de TVA due,
    champs facultatifs) réutilisés ; `compteNeuf` et le `PUT` en ligne retirés — `6dabcc722`.
  - R1-9 (LOW, production) : une seule remise à zéro de `modified` dans `submit`, commentaires réunis — `43972d96d`.
  - LOW de la liste *Issues à ouvrir*, n° 2 : la case « Afficher les archivés » perd son `onchange`, l'`$effect` seul
    relit ; cas Vitest (une lecture) rouge avant — `ff4b78991`, `43972d96d`.
  - Trouvé en remédiant (E10, production, module de la 56-3) : la confirmation passait sous la réévaluation quand la
    page était atteinte par le menu ; `UnsavedChangesDialog` en `z-[60]` — `aec8de0df` (rouge), `86c7aeee0`.
  - Gates au Dev Agent Record. Statut laissé à `review`.
- 2026-11-30 : **revue de code P2** (Sonnet, trois lentilles sur la remédiation, `…-revue-prompt-p2.md`) **0/0/0/5**, LOW en
  un lot (orchestrateur) : R2-1 (production) la confirmation des modifications non enregistrées passe en `z-[55]`,
  au-dessus des dialogues `z-50` et SOUS l'avis de fin de session `z-[60]`, qui garde sa préséance (C-v0174s-13) ; R2-2
  (production) la société lue par son propre effet, plus à chaque coche de « Afficher les archivés » (rouge d'abord sur
  la page d'avant : `56-4/remed-p2/vitest-rouge-r2-2.log`, « expected 2 to be 1 ») ; R2-3 `axe` de `/settings` : le seul
  `dl.grid-cols-2` exclu au lieu de la règle `definition-list` sur toute la page ; R2-4 titre du test ; R2-5 (cours
  effacé non retenu, `differsFromDefault`, antérieur) → *Issues à ouvrir*. Commits `072d315f7` (tests), `7b71738ca`
  (code). Vitest ciblé 158/158 (`56-4/remed-p2/vitest-vert.log`) ; E2E `account-links.spec.ts`,
  `account-links-k9.spec.ts`, `fx-revaluation.spec.ts`, `session-idle-warning.spec.ts`, `accounts.spec.ts` : **40 passés**
  (`56-4/remed-p2/e2e/`, avis de fin de session au-dessus d'un dialogue compris).
- 2026-11-30 : **revue de code P3 ciblée** (Haiku, `…-revue-prompt-p3.md`) **0/0/0/3** : commentaire de
  `SessionIdleWarning.svelte`, titre du test d'empilement, commentaire de l'exclusion `axe` (qui sort le sous-arbre de
  toutes les règles) ; corrigés en commentaires et titre seuls (`ae25b0f32`), aucune ligne de comportement. Aucun finding
  au-dessus de LOW : **revue de code terminée**. Tendance : P1 Opus 0/0/3/6 → P2 Sonnet 0/0/0/5 → P3 Haiku 0/0/0/3.
  Statut `done` ; la suite E2E complète se joue à la tête de l'epic.
- 2026-11-30 : **revue de code P2, R2-5, corrigé dans la story** (règle du mainteneur du 2026-11-27). Un cours effacé est
  une saisie (`rateEdited`) : il retient tout départ comme un cours tapé, et la relecture de l'aperçu ne le remplit plus
  du cours par défaut — ce qu'elle faisait, constaté par le test rouge. *Passer les écritures* reste désactivé tant
  qu'une devise d'un compte coché a son champ vide (`missingSelectedRate`) : la passation partirait au cours retenu par
  la société, que le champ ne montre pas. Vitest : deux cas d'aide et deux cas du panneau, rouges avant le correctif ;
  E2E : `account-links-k9.spec.ts`, cours effacé, *Retour*, relecture, passation désactivée. Manuel (§ *L'aperçu* de la
  réévaluation) complété.
- 2026-11-30 : **passe ciblée des suites 8 et 9** (Sonnet, contexte frais, prompt
  `56-5-liens-vers-l-ecriture-revue-prompt-suite-8-9.md`) : 0/0/2/3. S89-1 (MEDIUM, E2E : la relecture attendue après
  son départ) et S89-2 (MEDIUM : un champ vidé ne reprenait plus le cours récupéré) corrigés ; LOW corrigés dans le même
  lot : S89-3 (avis du cours vide, clé `fiscal-years-revaluation-rate-empty` dans les quatre locales, `sitesTotal`
  4080 → 4081 relevé par la garde), S89-4 et S89-5 (côté 56-5). Le correctif touche la production : passe ciblée de
  plus.
- 2026-11-30 : **passe ciblée P2 des suites** (Sonnet, prompt `56-5-liens-vers-l-ecriture-revue-prompt-suite-8-9-p2.md`)
  sur `a7d603d81` : 0/0/0/4. Corrigés en un lot : S89b-1 (l'avis du cours vide seulement si un compte coché a cette
  devise), S89b-2 (le manuel ne promet la récupération que quand le bouton est proposé), S89b-3 (it-CH au *tu* comme
  l'écran ; en-CH « Empty rate »). S89b-4 consigné sans correctif : une relecture en échec après une récupération laisse
  le champ vide non retenu par la garde, la passation restant désactivée et l'avis visible. Le lot touche la production :
  passe ciblée P3.
- 2026-11-30 : **passe ciblée P3 des suites** (Sonnet, prompt `56-5-liens-vers-l-ecriture-revue-prompt-suite-8-9-p3.md`)
  sur `5bcd91090` : 0/0/0/0 — **revue des suites 8 et 9 terminée**. Tendance : P1 0/0/2/3 → P2 0/0/0/4 → P3 0/0/0/0.
  La garde `textes_coherents` a relevé ensuite un chemin de station dans les prompts des passes : retiré.

