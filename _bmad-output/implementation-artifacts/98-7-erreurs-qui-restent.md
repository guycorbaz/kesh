# Story 98.7 — Un message d'erreur reste à l'écran jusqu'à ce qu'on le ferme

Status: ready-for-dev

Epic 100 « Socle de l'interface, suite » (clé de story héritée de l'Epic 98 ; `planning-artifacts/epic-98-socle-interface.md`, ligne 109), release visée : v0.27.0 (numéro provisoire ; milestone de l'issue). Issue : **#1893** (P3, bug ; audit A-13, WCAG 4.1.3, 2.2.1, 3.3.1). Aucune migration, aucun changement d'API, aucune règle comptable. **Un libellé neuf** (`common-error-label`, « Erreur : »), dans les quatre langues ; `common-close` (livré par la 94-1) est réutilisé.

## Story

En tant que **personne qui tient ses comptes dans Kesh**, lente à lire, ou qui travaille au lecteur d'écran,
je veux **qu'un message d'erreur reste affiché tant que je ne l'ai pas fermé, et qu'il me dise que c'est une erreur**,
afin de **ne jamais perdre la cause d'un refus (« Les données ont été modifiées. Rechargez la page. »)**.

## Vérification préalable

Faite le 2026-12-10 sur `36f47269c` (tête de `epic/100-socle-interface-suite`, 98-4 comprise). L'issue est ouverte et vraie au code ; l'Epic 94 est dans `main` (v0.26.0) et a livré ce dont la story dépendait : `common-close` et `common-notifications`, et `containerAriaLabel={i18nMsg('common-notifications', …)}` sur le `<Toaster>` de `routes/+layout.svelte` (94-1, #1727 ; test `routes/root-layout-toaster.test.ts`). **#969** (fermée) est le cas voisin d'un message inaperçu à l'import : il ne chevauche pas ; à ne pas rouvrir. Aucune autre issue ne couvre le sujet (`gh issue list --state all --search`, « toast erreur disparaît », « notifyError », « closeButton »).

**Étape 0 du développement** : rejouer l'inventaire ci-dessous ; contrôler les recoupements (§ *Recoupements*) ; **essayer la prémisse du point unique** (T1) avant d'écrire le reste.

## Ce que le Project Lead a décidé

- **Q4 (fichier d'epic, ligne 218)** : « les messages d'erreur doivent-ils rester à l'écran jusqu'à ce qu'on les ferme ? Recommandation : oui pour les erreurs ; les confirmations de réussite continuent de s'effacer seules après quelques secondes. » Guy a approuvé l'audit en entier le 2026-12-05, Q4 comprise (`memory/epic-98-socle-interface.md`) ; la liste du 2026-12-09 a retenu toutes les recommandations. **Q4 est donc tranchée dans le sens de la recommandation.**
- Ce qui n'est **pas** tranché par Guy et que cette fiche écrit comme choix de l'orchestration : voir *Choix* (C-1 à C-5).

## Ce qui se lit au code

Chemins relatifs à `frontend/src`, relevé du 2026-12-10, fichiers `.test.` exclus.

| Point | Constat |
|---|---|
| `components/ui/sonner/sonner.svelte` | enveloppe de `svelte-sonner` (1.1.0) : `closeButton` à faux, `duration` par défaut de la bibliothèque (4 s), icônes sans texte. **Aucun `closeButtonAriaLabel`** : le bouton de fermeture, s'il était activé, s'appellerait « Close toast » (anglais) |
| `routes/+layout.svelte:120` | `<Toaster theme="light" containerAriaLabel={…} />`, qui **n'emploie pas** l'enveloppe `ui/sonner` |
| `shared/utils/notify.ts` | `notifyError` : 6000 ms ; `notifyMissingFiscalYearOrFallback` : `toast.error(…, { duration: 6000, action })` ; `notifySuccess` et `notifyInfo` : 4000 ms ; `notifyWarning` : 6000 ms. Le fichier dit lui-même que « les call sites existants continuent d'utiliser `toast.*` directement » |
| Appels directs `toast.error` | **63** (dont 2 dans `notify.ts` et 1 dans `/design-system`), **60 hors ces trois**, dans **20 fichiers** : `onboarding/+page` 12, `users/+page` 12, `accounts/+page` 9, `JournalEntryForm` 7, `settings/dunning` 4, `settings/api-keys` 3, `journal-entries/[id]` 2, et 13 fichiers à 1. **Sans durée** : ils prennent les 4 s de la bibliothèque |
| Appels directs `toast.warning`/`info`/`success`/`message` | 47 : hors périmètre, ils gardent leur comportement |
| `notifyError`, `notifyWarning` (appels) | 129 : couverts par le réglage de `notify.ts` |
| `svelte-sonner` 1.1.0, `Toast.svelte` | `duration = toast.duration ?? durationDuToaster` ; une durée `Number.POSITIVE_INFINITY` désactive la minuterie (ligne 134) ; `closeButton` se règle **par toast** ; `important: true` met `aria-live="assertive"` sur le toast (ligne 344, sinon `polite`) ; l'icône de type est rendue **avant** le titre, dans un `<div data-icon>` ; **le `Toaster` n'a pas de durée par type** : une durée globale touche aussi les 47 autres appels directs. Un toast de même `id` **remplace** le précédent |
| `accounts/+page.svelte:518` | l'exemple de l'issue : `toast.error(i18nMsg('accounts-error-stale', …))` à l'archivage |

**Deux pièges.**

- **Une durée infinie empile.** Dix erreurs identiques (onboarding, 12 sites ; un échec réseau répété) feraient dix messages qui ne partent jamais. La bibliothèque n'en montre que trois à la fois (`visibleToasts`), les autres attendent derrière : l'utilisateur ferme le premier et en voit un nouveau, sans comprendre. D'où C-3 (un message identique remplace le précédent).
- **Le réglage ne peut pas se mettre au `Toaster`** : sa `duration` s'applique à tous les types. Le « point unique » doit donc se placer sur l'appel `toast.error`, non sur le composant (C-1).

## Choix de la fiche (C-1 à C-5, au registre de l'epic)

Aucun ne change ce que Guy a décidé ; chacun est réversible.

- **C-1 — Un point unique : `toast.error` lui-même.** La promesse de l'epic est « les 63 `toast.error` directs, *si le réglage ne peut se faire en un point* ». Il le peut : une fonction `configurerToastErreur()` (dans `notify.ts`) enveloppe `toast.error` de la bibliothèque pour poser, **sauf si l'appelant les a déjà posés**, `duration: Infinity`, `closeButton: true`, `important: true` et un `id` (C-3). Elle est appelée **une fois**, au chargement de `routes/+layout.svelte`. Ainsi les 63 sites, les 129 `notifyError` et tout appel futur sont couverts sans en toucher un seul. *Écartées* : migrer 60 sites vers `notifyError` (20 fichiers, une dizaine de domaines : plus de cinq modules, la règle de splitting imposerait pilote + déploiement, et l'issue serait fermée en deux releases, contre « une issue, une release ») ; une durée globale au `Toaster` (touche 47 appels qui ne sont pas des erreurs). *Si T1 montre que l'enveloppe est impossible* (objet gelé, appels qui contournent l'enveloppe) : **retour au développement avec la variante pilote + déploiement**, déclarée au Change Log ; on ne la code pas d'office.
- **C-2 — Seules les erreurs restent.** Avertissements (6 s), informations et réussites (4 s) ne changent pas, conformément à Q4. Les avertissements sont un angle mort assumé, écrit au manuel d'une phrase (cas à reprendre si Guy le demande).
- **C-3 — Un message identique remplace le précédent.** `id` = empreinte stable du texte (message + description) : redéclencher la même erreur met le toast existant à jour au lieu d'en empiler un second. Deux messages différents coexistent.
- **C-4 — Le lecteur d'écran entend « Erreur : »** par un texte masqué visuellement (`sr-only`) placé dans l'icône d'erreur (rendue avant le titre), clé `common-error-label`. `important: true` rend l'annonce immédiate (`aria-live="assertive"`). Les confirmations de réussite restent en `polite`.
- **C-5 — Le bouton de fermeture** est le `closeButton` de la bibliothèque, nommé par `closeButtonAriaLabel` = `common-close` (« Fermer »), au `<Toaster>` de la racine (l'enveloppe `ui/sonner/sonner.svelte`, non employée, ne change pas : ne pas la brancher ici). Pas de « tout fermer », pas de fermeture à Échap (Alt+T donne le focus au conteneur, Tab atteint le bouton : c'est le geste de la bibliothèque, dit au manuel).

## Ce qui ne change pas

Durées et apparence des réussites, informations et avertissements ; les textes d'erreur eux-mêmes ; l'API ; les 47 appels directs non-erreur ; `notifyMissingFiscalYearOrFallback` garde son bouton d'action (« Ouvrir Paramètres ») et devient lui aussi durable, par le même point.

## Critères d'acceptation

1. **AC1 (#1893)** — un `toast.error` ne s'efface pas : après 60 s simulées, il est toujours dans le document. Vrai pour `notifyError`, pour un appel direct `toast.error` (échantillon : `accounts-error-stale`), et pour `notifyMissingFiscalYearOrFallback`.
2. **AC2** — il porte un bouton de fermeture, nommé « Fermer » (`common-close`) dans la langue de l'interface, atteignable au clavier (Alt+T puis Tab) ; l'activer retire ce toast, et lui seul.
3. **AC3 (WCAG 4.1.3, 3.3.1)** — l'icône d'erreur contient « Erreur : » (`common-error-label`) masqué visuellement ; le toast est annoncé en `aria-live="assertive"`. Une réussite n'a ni l'un ni l'autre.
4. **AC4** — les réussites et informations disparaissent encore seules après 4 s, les avertissements après 6 s (inchangé, test de non-régression).
5. **AC5 (C-3)** — deux appels `toast.error` au même texte produisent **un** toast ; deux textes différents, deux toasts.
6. **AC6** — un appelant qui passe sa propre `duration`, son `closeButton` ou son `id` à `toast.error` est respecté (le réglage ne fait que combler les manques).
7. **AC7** — `configurerToastErreur()` est idempotent : l'appeler deux fois (rechargement à chaud, test) n'enveloppe pas deux fois (un seul niveau, `id` non recalculé).
8. **AC8** — aucun texte en dur : `common-error-label` et `common-close` existent dans les **quatre** catalogues (fr, de, en, it), avec repli français dans le code.
9. **AC9 (manuel)** — chaque règle de la tâche T8 figure au manuel, dans le PDF aussi.
10. **AC10** — gates : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`, `cargo test` (tests i18n des catalogues) verts ; E2E complet au dernier commit de code, seuls les échecs attendus de `docs/testing.md` § *Les échecs attendus*.

## Tâches

- [ ] **T1 — Prémisse (étape 0).** Dans un test sans `vi.mock('svelte-sonner')`, vérifier que `toast.error` est une propriété enveloppable de l'objet exporté (`Object.getOwnPropertyDescriptor`), que le toast réellement monté (`render(Toaster)`) garde une durée infinie, un bouton, et que l'`id` remplace. **Mutation à voir rouge** : retirer `duration: Infinity` → le toast part après 6 s simulées. Si impossible : C-1, dernière phrase.
- [ ] **T2 — `notify.ts`** : `configurerToastErreur()` (idempotent, AC7) ; `notifyError` et `notifyMissingFiscalYearOrFallback` y passent sans durée propre (la constante `ERROR_DURATION` ne sert plus qu'à l'avertissement : la renommer `WARNING_DURATION`) ; doc-comment réécrit (le commentaire d'en-tête qui promet « pas de refactor forcé » dit désormais pourquoi les appels directs sont couverts).
- [ ] **T3 — `routes/+layout.svelte`** : appel de `configurerToastErreur()` au chargement ; `closeButtonAriaLabel={i18nMsg('common-close', 'Fermer')}` ; `errorIcon` en snippet (icône + `<span class="sr-only">{i18nMsg('common-error-label', 'Erreur :')}</span>`), d'après l'enveloppe `ui/sonner` (mêmes icônes `octagon-x`). **Vérifier au code** que le `<Toaster>` de la racine accepte `errorIcon` (propriété `errorIcon` du composant, vue à la ligne 76 de `Toaster.svelte`).
- [ ] **T4 — i18n** : `common-error-label` dans fr-CH (« Erreur : »), de-CH (« Fehler: »), en-CH (« Error: »), it-CH (« Errore: ») ; recomptage de `sitesTotal` de `shared/i18n-keys.test.ts` depuis la source (+1 site `common-error-label`, +1 `common-close` : **recompter**, ne pas additionner) ; tests de repli (`i18n-un-repli-par-cle`, `i18n-repli-divergent-actif`).
- [ ] **T5 — Tests unitaires** : `notify.test.ts` (AC1, 5, 6, 7 ; non-régression AC4 avec des durées exactes) ; nouveau `notify-erreur-reel.test.ts` (T1, vraie bibliothèque, minuteries simulées) ; `root-layout-toaster.test.ts` étendu (nom du bouton traduit, texte masqué « Fehler: » en de, `aria-live`).
- [ ] **T6 — E2E Playwright** : nouveau `frontend/tests/e2e/toast-erreur-persistante.spec.ts` (voir *Tests E2E*).
- [ ] **T7 — Garde** : test statique qui échoue si un fichier de production **réaffecte** `toast.error` hors `notify.ts` (angle mort écrit : un `toast` importé sous un autre nom).
- [ ] **T8 — Manuel** (FR ; DE, IT, EN viendront plus tard) : voir *Manuel*. Pas de PDF commité dans la branche de story.
- [ ] **T9 — Captures** (*Recette visuelle*).
- [ ] **T10 — Notes de version** (fiche) et fiche à jour. CHANGELOG non touché (assemblé à l'intégration).
- [ ] **T11 — Gates** : ciblé entre les passes ; complet et **E2E complet** au dernier commit de code, base remise à zéro avant.

## Tests unitaires (détail)

| Test | Prouve |
|---|---|
| `notify.test.ts` | AC1 : `toast.error` appelé avec `duration: Infinity`, `closeButton: true`, `important: true`, `id` ; AC4 : réussite 4000, info 4000, avertissement 6000 ; AC6 ; AC7 |
| `notify-erreur-reel.test.ts` | vraie bibliothèque : après `vi.advanceTimersByTime(60_000)`, le toast d'erreur reste, la réussite est partie ; AC5 |
| `root-layout-toaster.test.ts` | AC2, AC3, AC8 en langue allemande simulée |
| garde de T7 | aucun `toast.error =` ni re-export hors `notify.ts` |

**À adapter, risques connus** : tout test qui attend la **disparition** d'un toast d'erreur par minuterie (chercher `advanceTimers` / `toast.error` dans `*.test.ts`) ; `notify.test.ts` fige aujourd'hui `duration: 6000` pour `notifyError` (à réécrire, non à relâcher : l'assertion devient `Infinity`).

## Tests E2E

`frontend/tests/e2e/toast-erreur-persistante.spec.ts`, `KESH_TEST_MODE=true`, `LANG=fr_CH.UTF-8` (montage : `docs/testing.md` § *Prérequis Playwright local*) :

1. **Archivage d'un compte, conflit de version** (l'exemple de l'issue) : la requête d'archivage est interceptée (`page.route`) et répond 409 de conflit de version ; le texte « Les données ont été modifiées. Rechargez la page. » apparaît ; **après 9 s réelles** il est toujours visible ; il porte un bouton « Fermer » ; un clic le retire.
2. **Une réussite s'efface** : créer un compte (ou l'archivage réussi sur un autre compte) ; le toast de succès a disparu après 6 s.
3. **Au clavier** : Alt+T, Tab jusqu'au bouton, Entrée : le toast part.
4. **Même erreur deux fois** : un seul toast.

**Risque pour l'E2E existant** : une erreur qui ne s'efface plus peut **recouvrir un bouton** (coin bas droit) dans un parcours existant. L'E2E complet le dira ; un test qui rougit sur ce point **ferme le toast** (geste d'utilisateur) plutôt qu'il n'attend sa fin, et ne se classe pas « échec attendu » sans preuve sur `main`. Les specs qui lisent un toast d'erreur (`grep -l toast tests/e2e`, une trentaine) restent vertes sans changement : le message est toujours là.

## Recoupements (voisinage au 2026-12-10)

- **Epic 99** (`origin/epic/99-listes-et-contacts`) : ne touche ni `routes/+layout.svelte`, ni `shared/utils/notify.ts`, ni `ui/sonner`. **Recoupe seulement** les quatre `messages.ftl` et `shared/i18n-keys.test.ts` / `i18n-repli-*` (comptage de sites) : **l'Epic 99 entre d'abord** (P1) ; à son entrée, **recompter `sitesTotal`** (règle des compteurs, § *Fusions et fichiers communs*) et résoudre les catalogues en gardant les deux côtés.
- **Epic 70, 80-1a** : seulement `messages.ftl` (ajout en fin de bloc) ; conflit textuel possible, sans interaction.
- **Story 98-5** (formulaires, en rédaction) : touche `components/ui` et `settings/projects` ; **aucun fichier commun** avec celle-ci ; à vérifier à l'étape 0 si la 98-5 déclare un message d'erreur de champ (les erreurs de champ restent à l'écran, elles ne sont pas des toasts : pas de recouvrement de rôle).
- **PR #1997** (Beat, > 300 fichiers : liste obtenue par l'API) : seul recoupement, `shared/i18n-keys.test.ts` (compteur). Même règle : recompter après sa fusion.
- **Epic 94** : dans `main` (v0.26.0). `+layout.svelte` : la ligne du `<Toaster>` est celle de la 94-1.

## Règle de splitting

Modules de production changés : `shared/utils` (`notify.ts`), `routes` (`+layout.svelte`), `kesh-i18n` (catalogues) : **trois**, sous la borne de cinq. Les 20 fichiers qui appellent `toast.error` **ne sont pas touchés** (C-1) : c'est précisément ce qui évite le découpage. Pas de dérogation. **Signal de recyclage à surveiller** : si la validation recycle ses défauts sur la persistance (empilement, focus), proposer au Project Lead la variante simple (durée infinie seulement, sans `id` ni dédoublonnage), au premier recyclage.

## Manuel (T8) — chaque règle visible

Où : `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex` (paragraphe neuf « Les messages qui s'affichent en bas à droite ») ; une phrase de renvoi dans `plan-comptable.tex` à l'archivage (cas de la fiche). Rien au manuel d'administration (aucun réglage). Le corps décrit la dernière version, sans « depuis la version ».

Règles à écrire, **chacune** :

1. Un message d'**erreur** reste affiché tant qu'on ne le ferme pas ; il porte un bouton **Fermer**.
2. Les messages de **réussite** et d'**information** s'effacent seuls après quelques secondes (4 s) ; les **avertissements** après 6 s (ils ne restent pas : l'écrire, c'est l'angle mort assumé C-2).
3. Une **même erreur répétée** n'apparaît qu'une fois ; des erreurs **différentes** s'empilent, trois visibles à la fois, les autres attendent derrière.
4. Un message d'erreur **ne disparaît pas** quand on change d'écran : il reste jusqu'à fermeture.
5. **Au clavier** : Alt+T place le focus sur la zone des notifications, Tab atteint le bouton Fermer, Entrée ferme. Échap ne ferme pas.
6. **Lecteur d'écran** : l'erreur est annoncée tout de suite, précédée de « Erreur : » ; les réussites sont annoncées sans interrompre.
7. L'erreur ne dit **pas** si l'opération a eu lieu : l'écran concerné (journal, liste) reste la preuve (renvoi aux avis « la conversion a peut-être été passée » déjà au manuel).

Contrôle : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` sur le **PDF régénéré à la release** (pas dans la branche de story) ; et `grep` du `.tex` pour chaque règle.

## Recette visuelle

Captures **thème clair**, 1440 px, sur base de démonstration, jointes au Dev Agent Record et au prompt de revue, rangées dans `kesh-gate-logs/` (hors du dépôt) :

1. archivage en conflit : le toast d'erreur **après 9 s**, bouton Fermer visible, icône ;
2. deux erreurs différentes empilées ;
3. le même toast au clavier (focus visible sur Fermer) ;
4. une réussite à l'instant 0, puis la page à 6 s (disparue) ;
5. l'erreur en allemand (bouton « Schliessen »), avec une vue des outils de développement montrant le texte masqué « Fehler: ».

Question de lisibilité à relever : le bord et le contraste du toast d'erreur sur la page (palette de la 98-2).

## Notes de version (à reprendre au CHANGELOG)

> **Les messages d'erreur restent à l'écran.** Un message d'erreur (par exemple « Les données ont été modifiées. Rechargez la page. ») ne s'efface plus seul : il reste affiché jusqu'à ce que vous le fermiez, avec un bouton **Fermer**. Une même erreur répétée n'apparaît qu'une fois. Au lecteur d'écran, l'erreur est annoncée tout de suite, précédée de « Erreur : ». Les confirmations de réussite continuent de s'effacer seules après quelques secondes. (#1893)

## Questions au Project Lead

Aucune ne bloque la fiche ; elles se tranchent à la validation ou à la recette.

- **QL-1.** Les **avertissements** (toasts jaunes, 6 s) doivent-ils aussi rester ? *Recommandation : non, pas dans cette story (Q4 ne vise que les erreurs) ; une issue si l'usage le montre.*
- **QL-2.** Une erreur doit-elle se fermer **seule au changement d'écran** (elle parle d'un écran qu'on quitte) ? *Recommandation : non, elle reste (la règle 4 du manuel) : une erreur de sauvegarde qu'on quitte justement mérite d'être lue.*

## À tracer (sans issue ouverte par cette fiche)

Aucun. Aucun défaut voisin trouvé : les erreurs de **champ** (sous un formulaire) relèvent de la 98-5, non d'un toast.

## Dev Agent Record

*(à remplir au développement : commits, gates réellement exécutés, captures, choix consignés)*

## Change Log

- 2026-12-10 — fiche rédigée (`bmad-create-story`, Sonnet 5.5) ; validation à lancer (première passe : modèle complet, jamais ciblée).
