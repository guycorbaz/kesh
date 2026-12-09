# Story 98.7 — Un message d'erreur reste à l'écran jusqu'à ce qu'on le ferme

Status: ready-for-dev

Epic 100 « Socle de l'interface, suite » (clé de story héritée de l'Epic 98 ; `planning-artifacts/epic-98-socle-interface.md`, ligne 109), release visée : v0.27.0 (numéro provisoire ; milestone de l'issue). Issue : **#1893** (P3, bug ; audit A-13, WCAG 4.1.3, 2.2.1, 3.3.1). Aucune migration, aucun changement d'API, aucune règle comptable. **Un libellé neuf** (`common-error-label`, « Erreur : »), dans les quatre langues ; `common-close` (livré par la 94-1) est réutilisé. **Périmètre** : le réglage de tous les `toast.error` (point unique) et, comme écran pilote, l'erreur d'archivage d'un compte **dans** le dialogue (C-6). Les autres dialogues sont une story de déploiement (98-7b, § *À tracer*).

## Story

En tant que **personne qui tient ses comptes dans Kesh**, lente à lire, ou qui travaille au lecteur d'écran,
je veux **qu'un message d'erreur reste affiché tant que je ne l'ai pas fermé, et qu'il me dise que c'est une erreur**,
afin de **ne jamais perdre la cause d'un refus (« Les données ont été modifiées. Rechargez la page. »)**.

## Vérification préalable

Faite le 2026-12-10 sur `36f47269c` (tête de `epic/100-socle-interface-suite`, 98-4 comprise). L'issue est ouverte et vraie au code ; l'Epic 94 est dans `main` (v0.26.0) et a livré ce dont la story dépendait : `common-close` et `common-notifications`, et `containerAriaLabel={i18nMsg('common-notifications', …)}` sur le `<Toaster>` de `routes/+layout.svelte` (94-1, #1727 ; test `routes/root-layout-toaster.test.ts`). **#969** (fermée) est le cas voisin d'un message inaperçu à l'import : il ne chevauche pas ; à ne pas rouvrir. Aucune autre issue ne couvre le sujet (`gh issue list --state all --search`, « toast erreur disparaît », « notifyError », « closeButton »).

**Étape 0 du développement** : rejouer l'inventaire ci-dessous ; contrôler les recoupements (§ *Recoupements*) ; **essayer la prémisse du point unique** (T1) avant d'écrire le reste.

## Ce que le Project Lead a décidé

- **Q4 (fichier d'epic, ligne 218)** : « les messages d'erreur doivent-ils rester à l'écran jusqu'à ce qu'on les ferme ? Recommandation : oui pour les erreurs ; les confirmations de réussite continuent de s'effacer seules après quelques secondes. » Guy a approuvé l'audit en entier le 2026-12-05, Q4 comprise (`memory/epic-98-socle-interface.md`) ; la liste du 2026-12-09 a retenu toutes les recommandations. **Q4 est donc tranchée dans le sens de la recommandation.**
- **QL-1 (les avertissements restent-ils ?)** : répondue par Q4, « oui pour les erreurs » : non, pas dans cette story ; les avertissements gardent leur durée (C-2). Une issue si l'usage le montre. Cas concret à connaître : `GroupSettlementModal.svelte:657` (avertissement « les montants ont changé avant l'enregistrement », 4 s) porte une information comptable.
- **QL-2 (l'erreur se ferme-t-elle seule au changement d'écran ?)** : choix de l'orchestration, fondé sur l'issue (« durée longue ou infinie ») et sur l'audit (« erreurs qui disparaissent », A-13, lot C1c) : **l'erreur reste** au changement d'écran. Sauf un rechargement de la page (règle 4 du manuel).
- Ce qui n'est **pas** tranché par Guy et que cette fiche écrit comme choix de l'orchestration : voir *Choix* (C-1 à C-6).

## Ce qui se lit au code

Chemins relatifs à `frontend/src`, relevé du 2026-12-10, fichiers `.test.` exclus.

| Point | Constat |
|---|---|
| `components/ui/sonner/sonner.svelte` | enveloppe de `svelte-sonner` (1.1.0) : `closeButton` à faux, `duration` par défaut de la bibliothèque (4 s), icônes sans texte. **Aucun `closeButtonAriaLabel`** : le bouton de fermeture, s'il était activé, s'appellerait « Close toast » (anglais) |
| `routes/+layout.svelte:120` | `<Toaster theme="light" containerAriaLabel={…} />`, qui **n'emploie pas** l'enveloppe `ui/sonner` |
| `shared/utils/notify.ts` | `notifyError` : 6000 ms ; `notifyMissingFiscalYearOrFallback` : `toast.error(…, { duration: 6000, action })` ; `notifySuccess` et `notifyInfo` : 4000 ms ; `notifyWarning` : 6000 ms. Le fichier dit lui-même que « les call sites existants continuent d'utiliser `toast.*` directement » |
| Appels directs `toast.error` | **62** (dont 2 dans `notify.ts` et 1 dans `/design-system`), **59 hors ces trois**, dans **19 fichiers** : `onboarding/+page` 12, `users/+page` 12, `accounts/+page` 9, `JournalEntryForm` 7, `settings/dunning` 4, `settings/api-keys` 3, `journal-entries/[id]` 2 (et `notify.ts` 2), et 11 fichiers à 1. Commande : `grep -rnoF 'toast.error(' frontend/src \| grep -v '\.test\.'` (62 lignes) ; fichiers : `grep -rlF` sur la même base (19). **Sans durée** : ils prennent les 4 s de la bibliothèque |
| Appels directs `toast.warning`/`info`/`success`/`message` | 47 : hors périmètre, ils gardent leur comportement |
| `notifyError`, `notifyWarning` (appels, hors `notify.ts`) | **106** (91 + 15) : `grep -rnoE 'notify(Error\|Warning)\(' frontend/src \| grep -v '\.test\.' \| grep -v notify.ts`. `notifyError` est couvert par le réglage de `notify.ts` ; `notifyWarning` ne change pas (C-2) |
| `svelte-sonner` 1.1.0, `Toast.svelte` | `duration = toast.duration ?? durationDuToaster` ; une durée `Number.POSITIVE_INFINITY` désactive la minuterie **à la création** (ligne 134, effet des lignes 161-171) ; **mais** l'effet des lignes 151-160, déclenché par `toast.updated`, relance `startTimer()` **sans** regarder la durée : un `setTimeout(…, Infinity)` part aussitôt (WebIDL : 0 ms) ; on n'appelle donc jamais la bibliothèque pour mettre à jour un toast d'erreur existant (C-3) ; `closeButton` se règle **par toast** ; `important: true` met `aria-live="assertive"` sur le toast (ligne 344, sinon `polite`) ; l'icône de type est rendue **avant** le titre, dans un `<div data-icon>` ; **le `Toaster` n'a pas de durée par type** : une durée globale touche aussi les 47 autres appels directs. Un toast de même `id` est **mis à jour** (`updated: true`), non recréé |
| `accounts/+page.svelte:518` | l'exemple de l'issue : `toast.error(i18nMsg('accounts-error-stale', …))` à l'archivage, **dialogue d'archivage ouvert** (`archiveOpen = false` seulement au succès, ligne 503). Précédent dans le même `catch` : `ACCOUNT_IS_MIRROR` s'affiche **dans** le dialogue, sans toast (`archiveMirrorMessage`) |
| `bits-ui` (dialogue modal) | `body-scroll-lock.svelte.js:129` pose `document.body.style.pointerEvents = "none"` ; `svelte-sonner` ne rétablit pas `pointer-events: auto` sur ses toasts (`Toaster.svelte:710` : seule règle, `none` pour les toasts invisibles) ; `focus-scope.svelte.js:100-121` ramène dans le dialogue tout `focusin` extérieur (Alt+T annulé). **Dialogue ouvert, le bouton Fermer d'un toast est inatteignable à la souris (le clic traverse sur l'overlay et ferme le dialogue) comme au clavier** |
| Accessibilité de la bibliothèque | la `<section>` du `Toaster` porte `aria-live="polite"` ; le `<li aria-live="assertive">` est inséré avec son contenu dans cette région ; le bouton de fermeture est le **premier enfant** du `<li>` (avant l'icône) ; chaque `<li>` est `tabindex=0` ; l'`<ol>` disparaît avec le dernier toast ; le bouton fait 20 × 20 px (`Toaster.svelte:610-611`) |

**Deux pièges.**

- **Une durée infinie empile.** Dix erreurs identiques (onboarding, 12 sites ; un échec réseau répété) feraient dix messages qui ne partent jamais. La bibliothèque n'en montre que trois à la fois (`visibleToasts`), les autres attendent derrière : l'utilisateur ferme le premier et en voit un nouveau, sans comprendre. D'où C-3 (un message identique n'est pas redéclenché).
- **Le réglage ne peut pas se mettre au `Toaster`** : sa `duration` s'applique à tous les types. Le « point unique » doit donc se placer sur l'appel `toast.error`, non sur le composant (C-1).

## Choix de la fiche (C-1 à C-5, au registre de l'epic)

Aucun ne change ce que Guy a décidé ; chacun est réversible.

- **C-1 — Un point unique : `toast.error` lui-même.** La promesse de l'epic est « les `toast.error` directs (62), *si le réglage ne peut se faire en un point* ». Il le peut : une fonction `configurerToastErreur()` (dans `notify.ts`) enveloppe `toast.error` de la bibliothèque pour poser, **sauf si l'appelant les a déjà posés**, `duration: Infinity`, `closeButton: true`, `important: true` et un `id` (C-3). Elle est appelée **une fois**, au chargement de `routes/+layout.svelte`. Ainsi les 62 sites, les 91 `notifyError` et tout appel futur sont couverts sans en toucher un seul. *Écartées* : migrer 60 sites vers `notifyError` (20 fichiers, une dizaine de domaines : plus de cinq modules, la règle de splitting imposerait pilote + déploiement, et l'issue serait fermée en deux releases, contre « une issue, une release ») ; une durée globale au `Toaster` (touche 47 appels qui ne sont pas des erreurs). *Si T1 montre que l'enveloppe est impossible* (objet gelé, appels qui contournent l'enveloppe) : **retour au développement avec la variante pilote + déploiement**, déclarée au Change Log ; on ne la code pas d'office.
- **C-2 — Seules les erreurs restent.** Avertissements (`notifyWarning` : 6 s ; `toast.warning` direct : 4 s), informations et réussites (4 s) ne changent pas, conformément à Q4 et QL-1. Les avertissements sont un angle mort assumé, écrit au manuel d'une phrase (cas à reprendre si Guy le demande).
- **C-3 — Un message identique n'est pas redéclenché.** `id` = empreinte stable du texte (message + description). **Si `toast.getActiveToasts()` contient déjà ce `id`, l'enveloppe ne rappelle pas la bibliothèque** et rend l'`id` : le toast existant reste tel quel (un second appel ne passe jamais par `updateToast`, qui relancerait la minuterie à `Infinity`, c'est-à-dire 0 ms : le toast disparaîtrait). Deux messages différents coexistent. **Angle mort écrit** : un toast fermé au bouton reste ~200 ms dans l'état (`TIME_BEFORE_UNMOUNT`) ; la même erreur survenue dans ces 200 ms est avalée (rare, sans effet sur les données). *Variante de repli* : pas d'`id`, donc pas de dédoublonnage.
- **C-4 — Le lecteur d'écran entend « Erreur : »** par un texte masqué visuellement (`sr-only`) placé dans l'icône d'erreur (rendue avant le titre), clé `common-error-label`. `important: true` pose `aria-live="assertive"` sur le toast ; l'annonce effective dépend du lecteur (le `<li>` est inséré avec son texte dans une région `polite` de la bibliothèque) : la fiche ne promet que l'attribut, le texte masqué et son ordre dans le DOM, **et** l'ordre de lecture « Fermer » puis « Erreur : » (le bouton est le premier enfant du `<li>`, `aria-atomic`), à relever à la recette avec NVDA ou Orca si possible. Les confirmations de réussite restent en `polite`.
- **C-5 — Le bouton de fermeture** est le `closeButton` de la bibliothèque, nommé par `closeButtonAriaLabel` = `common-close` (« Fermer »), au `<Toaster>` de la racine (l'enveloppe `ui/sonner/sonner.svelte`, non employée, ne change pas : ne pas la brancher ici). Pas de « tout fermer », pas de fermeture à Échap. Clavier : Alt+T donne le focus à l'`<ol>` ; **Tab va d'abord au toast (`tabindex=0`), un second Tab au bouton Fermer** (le plus récent d'abord ; un Tab de plus avec le bouton d'action de `notifyMissingFiscalYearOrFallback`). **Après la fermeture du dernier toast, le focus revient à l'élément qui l'avait avant Alt+T** (WCAG 2.4.3) : l'`<ol>` disparaissant, l'enveloppe du layout mémorise `document.activeElement` à l'ouverture du focus du Toaster (écoute de `focusin` sur `[data-sonner-toaster]`) et le rend après la fermeture. Alt+T ouvre le menu Outils de Firefox : angle mort écrit au manuel (Firefox : atteindre le toast à Tab). Le bouton mesure 20 × 20 px (sous les 24 px de WCAG 2.5.8 ; l'exception d'espacement s'applique sans doute) : à relever à la recette, sans le changer ici.
- **C-6 — Un dialogue ouvert verrouille les toasts : l'erreur s'affiche dans le dialogue (variante b).** *Constat au code* (table) : dialogue modal ouvert, `pointer-events: none` sur `body` et piège de focus rendent le bouton Fermer du toast inatteignable. *Variante (a) écartée* : rendre `pointer-events: auto` au Toaster **et** exclure `[data-sonner-toaster]` de `onInteractOutside` **et** du piège de focus de chaque `dialog-content` (bits-ui n'expose pas d'élément exclu du `FocusScope` : `trapFocus` est tout ou rien) ; au clavier, rien ne tient proprement ; ce serait le plus gros changement de la story, dans `components/ui`. *Variante (b) retenue* : une erreur qui survient **dialogue ouvert** s'affiche **dans le dialogue** (alerte en ligne, `role="alert"`), comme `ACCOUNT_IS_MIRROR` aujourd'hui ; le toast ne sert que hors dialogue. **Dans cette story** : l'écran pilote, l'archivage d'un compte (`accounts/+page.svelte`, le cas de l'issue). **Les autres dialogues** (inventaire § *Dialogues concernés*) : une story de déploiement 98-7b. En attendant, leur toast d'erreur reste à l'écran (il ne s'efface plus) et devient fermable dès la fermeture du dialogue : jamais pire qu'aujourd'hui, où il s'efface seul en 4 s. Règle de splitting : modules de la 98-7 = `shared/utils`, `routes`, `kesh-i18n` (trois) ; le déploiement porte les 15 autres fichiers.

## Ce qui ne change pas

Durées et apparence des réussites, informations et avertissements ; l'erreur d'archivage (`ACCOUNT_DESIGNATED_IN_SETTINGS`, `ACCOUNT_IS_MIRROR`) qui s'affiche déjà dans le dialogue ; les textes d'erreur eux-mêmes ; l'API ; les 47 appels directs non-erreur ; `notifyMissingFiscalYearOrFallback` garde son bouton d'action (« Ouvrir Paramètres ») et devient lui aussi durable, par le même point.

## Critères d'acceptation

1. **AC1 (#1893)** — un `toast.error` ne s'efface pas : après 60 s simulées, il est toujours dans le document. Vrai pour `notifyError`, pour un appel direct `toast.error` (échantillon : un site hors dialogue ; `accounts-error-stale` passe, lui, par le dialogue, AC11), et pour `notifyMissingFiscalYearOrFallback`.
2. **AC2** — il porte un bouton de fermeture, nommé « Fermer » (`common-close`) dans la langue de l'interface, atteignable au clavier (Alt+T, puis Tab jusqu'au bouton) ; l'activer retire ce toast, et lui seul ; **le focus revient à l'élément qui l'avait avant Alt+T**.
3. **AC3 (WCAG 4.1.3, 3.3.1)** — l'icône d'erreur contient « Erreur : » (`common-error-label`) masqué visuellement ; le toast porte `aria-live="assertive"` ; le texte masqué précède le titre dans le DOM. Une réussite n'a ni l'un ni l'autre. (L'annonce effective par un lecteur d'écran n'est pas promise : C-4.)
4. **AC4** — les réussites et informations disparaissent encore seules après 4 s, les avertissements de `notifyWarning` après 6 s (inchangé, test de non-régression ; le `toast.warning` direct garde ses 4 s).
5. **AC5 (C-3)** — deux appels `toast.error` au même texte produisent **un** toast, **toujours présent après `advanceTimersByTime(60_000)` qui suit le second appel** ; deux textes différents, deux toasts.
6. **AC6** — un appelant qui passe sa propre `duration`, son `closeButton` ou son `id` à `toast.error` est respecté (le réglage ne fait que combler les manques).
7. **AC7** — `configurerToastErreur()` est idempotent : l'appeler deux fois (rechargement à chaud, test) n'enveloppe pas deux fois (un seul niveau, `id` non recalculé).
8. **AC8** — aucun texte en dur : `common-error-label` et `common-close` existent dans les **quatre** catalogues (fr, de, en, it), avec repli français dans le code.
9. **AC9 (manuel)** — chaque règle de la tâche T8 figure au manuel, dans le PDF aussi.
10. **AC10** — gates : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`, `cargo test` (tests i18n des catalogues) verts ; E2E complet au dernier commit de code, seuls les échecs attendus de `docs/testing.md` § *Les échecs attendus*.
11. **AC11 (C-6)** — l'archivage d'un compte refusé par `OPTIMISTIC_LOCK_CONFLICT` (et par toute autre erreur) affiche l'erreur **dans** le dialogue d'archivage (alerte en ligne, `role="alert"`), dialogue ouvert, sans toast ; elle s'efface à la fermeture et à la nouvelle tentative.

## Tâches

- [ ] **T1 — Prémisse (étape 0).** Dans un test sans `vi.mock('svelte-sonner')`, vérifier que `toast.error` est une propriété enveloppable de l'objet exporté (`Object.getOwnPropertyDescriptor`), que le toast réellement monté (`render(Toaster)`) garde une durée infinie, un bouton, et que l'`id` remplace. **Deux mutations à voir rouges** : retirer `duration: Infinity` → le toast part après 6 s simulées ; retirer le garde « `id` actif » de C-3 → le second appel fait disparaître le toast (minuterie à `Infinity`). Si impossible : C-1, dernière phrase.
- [ ] **T2 — `notify.ts`** : `configurerToastErreur()` (idempotent, AC7 ; **ne rappelle pas la bibliothèque si un toast actif porte l'`id`**, AC5 ; le témoin d'idempotence est une **propriété de l'objet `toast` enveloppé**, non une variable du module, que le rechargement à chaud réexécute) ; `notifyError` et `notifyMissingFiscalYearOrFallback` y passent sans durée propre (la constante `ERROR_DURATION` ne sert plus qu'à l'avertissement : la renommer `WARNING_DURATION`) ; doc-comment réécrit (le commentaire d'en-tête qui promet « pas de refactor forcé » dit désormais pourquoi les appels directs sont couverts).
- [ ] **T3 — `routes/+layout.svelte`** : retour du focus après fermeture (C-5) ; appel de `configurerToastErreur()` au chargement ; `closeButtonAriaLabel={i18nMsg('common-close', 'Fermer')}` ; `errorIcon` en snippet (icône + `<span class="sr-only">{i18nMsg('common-error-label', 'Erreur :')}</span>`), d'après l'enveloppe `ui/sonner` (mêmes icônes `octagon-x`). **Vérifier au code** que le `<Toaster>` de la racine accepte `errorIcon` (propriété `errorIcon` du composant, vue à la ligne 76 de `Toaster.svelte`).
- [ ] **T4 — i18n** : `common-error-label` dans fr-CH (« Erreur : »), de-CH (« Fehler: »), en-CH (« Error: »), it-CH (« Errore: ») ; recomptage de `sitesTotal` de `shared/i18n-keys.test.ts` depuis la source (+1 site `common-error-label`, +1 `common-close` : **recompter**, ne pas additionner) ; tests de repli (`i18n-un-repli-par-cle`, `i18n-repli-divergent-actif`).
- [ ] **T5 — Tests unitaires** : `notify.test.ts` (AC1, 5, 6, 7 ; non-régression AC4 avec des durées exactes) ; nouveau `notify-erreur-reel.test.ts` (T1, vraie bibliothèque, minuteries simulées) ; `root-layout-toaster.test.ts` étendu (nom du bouton traduit, texte masqué « Fehler: » en de, `aria-live`).
- [ ] **T6 — E2E Playwright** : nouveau `frontend/tests/e2e/toast-erreur-persistante.spec.ts` (voir *Tests E2E*).
- [ ] **T7 — Garde** : test statique qui échoue si un fichier de production **réaffecte** `toast.error` hors `notify.ts`, **ou appelle `toast(` / `toast.promise(`** (deux voies qui contournent l'enveloppe en appelant `create` ; aucun site aujourd'hui : `grep -rnE "toast\(|toast\.promise"` vide hors tests). Angle mort écrit : un `toast` importé sous un autre nom.
- [ ] **T7b — Dialogue d'archivage (C-6, AC11)** : `accounts/+page.svelte` : une variable d'erreur du dialogue (sur le modèle d'`archiveMirrorMessage`) affichée en alerte en ligne pour `OPTIMISTIC_LOCK_CONFLICT`, les autres `ApiError` et l'erreur inattendue du `catch` d'archivage ; remise à zéro à l'ouverture et à la fermeture ; test de composant ; manuel.
- [ ] **T8 — Manuel** (FR ; DE, IT, EN viendront plus tard) : voir *Manuel*. Pas de PDF commité dans la branche de story.
- [ ] **T9 — Captures** (*Recette visuelle*).
- [ ] **T10 — Notes de version** (fiche) et fiche à jour. CHANGELOG non touché (assemblé à l'intégration).
- [ ] **T11 — Gates** : ciblé entre les passes ; complet et **E2E complet** au dernier commit de code, base remise à zéro avant.

## Tests unitaires (détail)

| Test | Prouve |
|---|---|
| `notify.test.ts` | AC1 : `toast.error` appelé avec `duration: Infinity`, `closeButton: true`, `important: true`, `id` ; AC4 : réussite 4000, info 4000, avertissement 6000 ; AC6 ; AC7 |
| `notify-erreur-reel.test.ts` | vraie bibliothèque : après `vi.advanceTimersByTime(60_000)`, le toast d'erreur reste, la réussite est partie ; AC5 : second appel identique, **puis** `advanceTimersByTime(60_000)`, **un** toast exactement |
| `root-layout-toaster.test.ts` | AC2, AC3, AC8 en langue allemande simulée |
| garde de T7 | aucun `toast.error =` ni re-export hors `notify.ts` ; aucun `toast(` ni `toast.promise(` |
| composant `accounts` | AC11 : conflit de version, l'alerte est dans le dialogue, aucun appel à `toast.error` |

**À adapter, risques connus** : tout test qui attend la **disparition** d'un toast d'erreur par minuterie (chercher `advanceTimers` / `toast.error` dans `*.test.ts`) ; `notify.test.ts` fige aujourd'hui `duration: 6000` pour `notifyError` (à réécrire, non à relâcher : l'assertion devient `Infinity`).

## Tests E2E

`frontend/tests/e2e/toast-erreur-persistante.spec.ts`, `KESH_TEST_MODE=true`, `LANG=fr_CH.UTF-8` (montage : `docs/testing.md` § *Prérequis Playwright local*) :

1. **Archivage d'un compte, conflit de version** (l'exemple de l'issue) : la requête d'archivage est interceptée (`page.route`) et répond 409 de conflit de version ; le texte « Les données ont été modifiées. Rechargez la page. » apparaît **dans le dialogue d'archivage resté ouvert** (alerte), **après 9 s réelles** il est toujours visible ; aucun toast. *Hors dialogue* : une erreur de la liste (par exemple le chargement des comptes interrompu par `page.route`) donne un toast d'erreur qui reste 9 s, porte un bouton « Fermer », et un clic le retire.
2. **Une réussite s'efface** : créer un compte (ou l'archivage réussi sur un autre compte) ; **écarter le pointeur** (`page.mouse.move(0, 0)` : le survol suspend la minuterie, comme `opening-balances.spec.ts:220`) ; le toast de succès a disparu après 6 s.
3. **Au clavier, hors dialogue** : Alt+T, Tab jusqu'au bouton Fermer (un ou deux Tab), Entrée : le toast part et **le focus revient à l'élément qui l'avait avant Alt+T**. Chromium seulement (Firefox : Alt+T ouvre son menu).
4. **Même erreur deux fois** : un seul toast, toujours présent après 9 s.

**Risque pour l'E2E existant** : une erreur qui ne s'efface plus peut **recouvrir un bouton** (coin bas droit) dans un parcours existant. L'E2E complet le dira ; un test qui rougit sur ce point **ferme le toast** (geste d'utilisateur) plutôt qu'il n'attend sa fin, et ne se classe pas « échec attendu » sans preuve sur `main`. **Inventaire des specs à juger** (22 fichiers nomment `sonner` ou `toast` : `grep -lE 'sonner|toast' frontend/tests/e2e/*.spec.ts`). Ceux qui lisent un message sans compter restent verts. Les sites qui **changent de sens** avec une erreur durable, chacun à juger (fermer le toast par un geste d'utilisateur, ou garder l'assertion si l'erreur ne doit pas paraître) :
  - *décomptes à zéro ou à un* qui passaient parce qu'une erreur s'effaçait avant le délai de `toHaveCount` : `date-filtre-frappe.spec.ts:110,120`, `company-name-header.spec.ts:196` (commentaire l. 192-193), `journal-entry-unknown-outcome.spec.ts:125,236`, `fx-entries.spec.ts:574`, `invoice-create-unknown-outcome.spec.ts:112`, `opening-balances.spec.ts:221` (attend la **disparition** d'un toast, `timeout: 15000`) ;
  - *erreur puis clic ailleurs* : `onboarding-motif.spec.ts:62-66` et `:82-97`, `fiscal-years.spec.ts:320-400` (toast actionnable d'erreur, désormais durable) ; classe KF-067 (#1284 : un toast en bas à droite intercepte le clic, `opening-balances.spec.ts:215-221`).
  Un rouge sur ces sites est d'abord un **défaut révélé** (une erreur qui paraissait et s'effaçait) : lire le message avant de fermer le toast pour « réparer ».

## Recoupements (voisinage au 2026-12-10)

- **Epic 99** (`origin/epic/99-listes-et-contacts`) : ne touche ni `routes/+layout.svelte`, ni `shared/utils/notify.ts`, ni `ui/sonner`. **Recoupe** les quatre `messages.ftl` et `shared/i18n-keys.test.ts` / `i18n-repli-*` (comptage de sites) : **l'Epic 99 entre d'abord** (P1) ; à son entrée, **recompter `sitesTotal`** (règle des compteurs, § *Fusions et fichiers communs*) et résoudre les catalogues en gardant les deux côtés.
- **Epic 70, 80-1a** : seulement `messages.ftl` (ajout en fin de bloc) ; conflit textuel possible, sans interaction.
- **Story 98-5** (formulaires, en rédaction) : touche `components/ui` et `settings/projects` ; **aucun fichier commun** avec celle-ci ; à vérifier à l'étape 0 si la 98-5 déclare un message d'erreur de champ (les erreurs de champ restent à l'écran, elles ne sont pas des toasts : pas de recouvrement de rôle).
- **PR #1997** (Beat, > 300 fichiers : liste obtenue par l'API) : recoupe les **quatre `messages.ftl`**, `shared/i18n-keys.test.ts` (compteur), `i18n-repli-divergent-actif.test.ts`, et des sites `toast.error`/`notifyError` (`JournalEntryForm`, `LineAttributesDialog`, `VatSettingsScreen`, `accounts/vat-defaults`, `settings/vat-codes`) ainsi que `tests/e2e/journal-entry-vat-codes.spec.ts` ; C-1 couvre ses sites sans les toucher. Même règle : recompter après sa fusion.
- **Epic 94** : dans `main` (v0.26.0). `+layout.svelte` : la ligne du `<Toaster>` est celle de la 94-1.

## Règle de splitting

Modules de production changés : `shared/utils` (`notify.ts`), `routes` (`+layout.svelte`, `accounts/+page.svelte`), `kesh-i18n` (catalogues) : **trois**, sous la borne de cinq. Les 19 fichiers qui appellent `toast.error` ne sont pas touchés, sauf l'écran pilote `accounts` (C-1, C-6) ; les autres dialogues vont à la story de déploiement 98-7b : c'est ce qui évite le découpage. Pas de dérogation. **Signal de recyclage à surveiller** : si la validation recycle ses défauts sur la persistance (empilement, focus), proposer au Project Lead la variante simple (durée infinie seulement, sans `id` ni dédoublonnage), au premier recyclage.

## Manuel (T8) — chaque règle visible

Où : `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex` (paragraphe neuf « Les messages qui s'affichent en bas à droite ») ; une phrase dans `plan-comptable.tex` à l'archivage : l'erreur s'affiche dans la fenêtre d'archivage (cas de la fiche). Rien au manuel d'administration (aucun réglage). Le corps décrit la dernière version, sans « depuis la version ».

Règles à écrire, **chacune** :

1. Un message d'**erreur** reste affiché tant qu'on ne le ferme pas ; il porte un bouton **Fermer**.
2. Les messages de **réussite**, d'**information** et d'**avertissement** s'effacent seuls après quelques secondes (ils ne restent pas : l'écrire, c'est l'angle mort assumé C-2 ; un avertissement peut donc disparaître avant d'être lu, comme celui des montants changés au règlement groupé).
3. Une **même erreur répétée** n'apparaît qu'une fois ; des erreurs **différentes** s'empilent, trois visibles à la fois, les autres attendent derrière.
4. Un message d'erreur **ne disparaît pas** quand on change d'écran : il reste jusqu'à fermeture. Exceptions : déconnexion, session expirée et inactivité rechargent la page et l'effacent.
5. **Au clavier** : Alt+T place le focus sur la zone des notifications, puis Tab (une ou deux fois) jusqu'au bouton Fermer, Entrée ferme ; le focus revient où il était. Échap ne ferme pas. Alt+T ouvre le menu Outils de Firefox : avec ce navigateur, atteindre le message à Tab. **Quand une fenêtre (dialogue) est ouverte**, le message n'est pas atteignable : les erreurs de l'archivage d'un compte s'affichent dans la fenêtre même ; pour les autres fenêtres, le message d'erreur reste à l'écran et se ferme une fois la fenêtre fermée.
6. **Lecteur d'écran** : le message d'erreur est annoncé par le lecteur d'écran, avec le mot « Erreur » ; les réussites sont annoncées sans interrompre. (Pas de promesse sur l'instant ni sur l'ordre de lecture : ils dépendent du lecteur.)
7. Un message d'erreur n'est pas une preuve : en cas de doute sur ce qui a été enregistré, l'écran concerné (journal, liste) fait foi. (Restreinte aux avis « a peut-être abouti », qui ne sont pas des toasts : renvoi à ceux déjà au manuel.)

Contrôle : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` sur le **PDF régénéré à la release** (pas dans la branche de story) ; et `grep` du `.tex` pour chaque règle.

## Recette visuelle

Captures **thème clair**, 1440 px, sur base de démonstration, jointes au Dev Agent Record et au prompt de revue, rangées dans `kesh-gate-logs/` (hors du dépôt) :

1. archivage en conflit : l'alerte **dans le dialogue** après 9 s ; puis une erreur hors dialogue : le toast **après 9 s**, bouton Fermer visible, icône ;
2. deux erreurs différentes empilées ;
3. le même toast au clavier (focus visible sur Fermer) ;
4. une réussite à l'instant 0, puis la page à 6 s (disparue) ;
5. l'erreur en allemand (bouton « Schliessen »), avec une vue des outils de développement montrant le texte masqué « Fehler: ».

Questions de lisibilité à relever : le bord et le contraste du toast d'erreur sur la page (palette de la 98-2) ; l'icône d'erreur (`octagon-x`) face aux icônes de la bibliothèque des autres types (écart de style) ; la taille de 20 × 20 px du bouton ; l'ordre de lecture au lecteur d'écran (NVDA ou Orca, si disponible).

## Notes de version (à reprendre au CHANGELOG)

> **Les messages d'erreur restent à l'écran.** Un message d'erreur (par exemple « Les données ont été modifiées. Rechargez la page. ») ne s'efface plus seul : il reste affiché jusqu'à ce que vous le fermiez, avec un bouton **Fermer**. Une même erreur répétée n'apparaît qu'une fois. Au lecteur d'écran, l'erreur porte le mot « Erreur ». L'erreur d'archivage d'un compte s'affiche dans la fenêtre d'archivage. Les confirmations de réussite continuent de s'effacer seules après quelques secondes. (#1893)

## Questions au Project Lead

Aucune. QL-1 et QL-2 sont des décisions (§ *Ce que le Project Lead a décidé*).

## À tracer (sans issue ouverte par cette fiche)

- **Story 98-7b (déploiement de C-6)**, à créer par l'orchestrateur avec son issue (une issue par problème) : afficher dans le dialogue les erreurs survenues dialogue ouvert, fichier par fichier. **Dialogues concernés** (inventaire : fichiers de production qui contiennent `toast.error(` ou `notifyError(` **et** `Dialog.Root`, `<Dialog`, `AlertDialog` ou `Modal` : `grep -rlE 'toast\.error\(|notifyError\(' frontend/src --include=*.svelte` puis `grep -E` des mots de dialogue sur chaque fichier) : 17 fichiers, dont `/design-system` (démonstration, hors périmètre) et `DemoBanner.svelte` (à juger) : `supplier-invoices/[id]`, `products`, `users`, `settings/email-templates`, `AdminRestorePanel`, `invoices`, `settings/fiscal-years`, `contacts`, `invoices/[id]`, `invoices/reminders`, `GroupSettlementModal`, `InvoiceForm`, `ProductPicker`, `JournalEntryForm` (+ `accounts`, pilote ici). Le tri « l'appel survient-il dialogue ouvert ? » se fait site par site à cette story. En attendant, leur toast reste affiché et se ferme après la fermeture du dialogue.
- Les erreurs de **champ** (sous un formulaire) relèvent de la 98-5, non d'un toast.

## Dev Agent Record

*(à remplir au développement : commits, gates réellement exécutés, captures, choix consignés)*

## Change Log

- 2026-12-10 — fiche rédigée (`bmad-create-story`, Sonnet 5.5) ; validation à lancer (première passe : modèle complet, jamais ciblée).
- 2026-12-10 — validation P1 (Opus, contexte frais) : **0 CRITICAL / 2 HIGH / 4 MEDIUM / 8 LOW** ; rapport `kesh-gate-logs/e100/98-7/validation-P1.md`. **Remédiés** (prémisses relues au code de `svelte-sonner` 1.1.0 et de `bits-ui`) : H1 (la mise à jour d'un toast `Infinity` relance `setTimeout(…, Infinity)`, 0 ms : C-3 ne rappelle plus la bibliothèque ; AC5, T1) ; H2 (dialogue modal : `pointer-events: none` et piège de focus ; **variante (b)** : l'erreur dans le dialogue, pilote `accounts`, AC11, T7b, 98-7b pour le reste ; variante (a) écartée, C-6 ; E2E 1 et 3 et règle 5 corrigés) ; M1 (promesse d'annonce ramenée à l'attribut, au texte masqué et à l'ordre du DOM ; règle 6) ; M2 (Tab deux fois, retour du focus, Firefox ; AC2, E2E 3, règle 5) ; M3 (inventaire E2E) ; M4 (règle 2 : `toast.warning` direct 4 s, `GroupSettlementModal.svelte:657`) ; LOW L1 à L8 en un lot (recomptes **62** / 19 fichiers / **106**, `notifyWarning` retiré de la ligne des appels couverts ; #1997 ; garde `toast(` et `toast.promise` ; témoin d'idempotence sur l'objet `toast` ; règles 4 et 7 ; source de Q4 ; bouton 20 px et icône ; survol en E2E 2). **Reclassés** : QL-1 et QL-2 en décisions, sans question à Guy. **Écarté** : aucun finding (toutes les prémisses vérifiées). Tendance : 0/2/4/8 ; une passe de plus due (modèle différent, Sonnet).
