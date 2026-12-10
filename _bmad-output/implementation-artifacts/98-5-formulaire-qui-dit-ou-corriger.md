# Story 98.5 — Un formulaire qui dit où corriger : l'erreur sous le champ, le curseur dessus

Status: ready-for-dev

Epic 100 « Socle de l'interface, suite » (story sortie de l'Epic 98 ; fichier de l'epic d'origine : `planning-artifacts/epic-98-socle-interface.md`), release visée : v0.27.0 (numéro provisoire). Issue : **#1977** (N8, P3, milestone v0.27.0). Aucune migration, aucun changement d'API, aucune règle comptable. **Cinq libellés neufs**, dans les quatre langues (§ *i18n*).

## Story

En tant que **personne qui tient ses comptes dans Kesh**,
je veux **que, lorsqu'un formulaire est refusé, l'erreur s'affiche sous le champ à corriger et que le curseur s'y place**,
afin de **corriger sans chercher, et sans souris**.

## Vérification préalable

Faite le 2026-12-10 sur `36f47269c` (tête de `epic/100-socle-interface-suite`, 98-4 comprise).

- **#1977 est ouverte et vraie au code** : `settings/projects/+page.svelte` affiche **un seul** `<p class="text-sm text-destructive" data-testid="project-form-error">` sous les six champs (lignes 235-237), sans lien avec le champ, sans focus ; un `<label>` enveloppe chaque champ, sans `id` ni `aria-describedby` ni `aria-invalid`.
- Aucune autre issue ne couvre le sujet (`gh issue list --state all --search`, « formulaire erreur champ », « FormField », « aria-invalid »). **#1369** (conflit de version qui reboucle) et **#950** (date refusée affichée « Erreur serveur (422) ») portent sur la **même page** mais sur un autre comportement : **hors de cette story** (voir *Recoupements*).
- **Aucun composant de champ de formulaire n'existe** : `components/ui/` a `input` (qui porte déjà le style `aria-invalid:*`) et `select` (bits-ui, 7 fichiers) ; `FormField`, `field-error` n'existent nulle part. Des erreurs reliées à la main existent pourtant : `aria-describedby` dans une vingtaine de `.svelte` hors tests (`settings/invoicing`, `settings/dunning`, `products`, `journal-entries`, `SettleInvoiceDialog`, `CurrencySettingsSection`, `ReminderSendDialog`, `SetupForm`…), `aria-invalid` à la main dans au moins 13 sites ; relevé à rejouer à l'étape 0 par `grep -rlE "aria-(describedby|invalid)" frontend/src --include=*.svelte | grep -v components/ui | grep -v '\.test\.'`. **45 fichiers `.svelte`** (tests exclus) écrivent un `<select>` natif à la main ; la page des Comptes analytiques écrit un `<select>` et deux `<input type="date">` bruts, avec `class="mt-1 w-full rounded border px-2 py-1"`, d'une allure différente de `Input`.
- Le **serveur** ne dit pas le champ : `routes/projects.rs` rend `AppError::Validation(message)`, code figé `VALIDATION_ERROR`, sans `details` (lignes 107-182). Un changement d'API est exclu (règle de l'epic) : **c'est le client qui nomme le champ** (C-4).

**Étape 0 du développement** : rejouer ces relevés (dont les 45 fichiers à `<select>`) ; relire `git diff --name-only origin/main...<branche>` pour les recoupements ci-dessous ; contrôler que la branche porte la 98-4 (`4b0df5c34`) ; lire le dernier numéro `% Rnnn` des manuels sur toutes les branches.

## Ce que le Project Lead a décidé

- **C1 et N8** (audit du 2026-12-05, approuvés en entier) : « formulaires qui disent quel champ corriger » ; **attendu de #1977** : l'erreur sous le champ fautif, reliée à lui pour les lecteurs d'écran, le curseur sur le premier champ à corriger. Règles **D1** (un composant par geste, gardé par un test) et **I2** (écrans agréables à voir) ; **C12** (pas de téléphone).
- **D2** (audit du 2026-12-05, approuvée) : « Moins de six champs : dans un dialogue ; au-delà : une page. **Boutons « Annuler » puis l'action, à droite.** » Le formulaire a six champs, ni « moins de six » ni « au-delà » : c'est ce qui laisse Q1 ouverte ; l'ordre des boutons, lui, est fixé (C-1 ; les Contacts, `contacts/+page.svelte:1229-1242`, le suivent).
- **Q1** (2026-12-08) : Comptes analytiques est un écran pilote ; **Q5** a autorisé #1977.
- **Q3 du fichier d'epic : fenêtre, page ou panneau ?** Pas de réponse écrite de Guy trouvée ; la recommandation (**une fenêtre, comme pour les contacts**) est retenue **par défaut** et déclarée en *Questions au Project Lead* ; son coût de reprise est faible (C-1).

## Ce qui se lit au code

Chemins relatifs à `frontend/src`.

1. **Le formulaire** (`routes/(app)/settings/projects/+page.svelte`, 309 lignes) : un panneau dans la page (`{#if mode.kind !== 'none'}`), six champs (Code, Nom, Description, Parent, Début, Fin), `formError` unique. `submit()` vérifie Code et Nom vides, puis envoie ; toute erreur de l'API tombe dans `formError` (le `message` du serveur). Le test existant `projects-page.test.ts` (75 lignes) lit `project-code`, `project-name` (**sans `maxlength`**, #1337) et le gabarit de page (98-3) ; `tests/e2e/projects.spec.ts` ouvre le formulaire, remplit `project-code` et `project-name`, et choisit le parent par **`page.locator('select')`** (un seul `<select>` sur la page : à garder tel).
2. **Ce que le serveur refuse** (`routes/projects.rs`), onze messages, tous `400 VALIDATION_ERROR` (`AppError::Validation` → `StatusCode::BAD_REQUEST`, `crates/kesh-api/src/errors.rs:2846` ; `crates/kesh-api/tests/projects_e2e.rs:194, 427, 502, 522` assertent 400) sauf le doublon. Les seuls 422 de ces routes sont les refus **en texte** de l'extracteur `Json` (date illisible), que `api-client.ts` rend en `UNKNOWN_ERROR` : c'est #950, hors périmètre ; l'écran les affiche comme tout refus non classé, en tête de la fenêtre : code ou nom vide ; code > 32 ou nom > 150 caractères (`chars().count()`) ; début > fin ; **parent** : soi-même, introuvable, déjà sous-compte, archivé, ou compte qui a des sous-comptes (cinq messages). Le doublon de code (même archivé, sans égard à la casse ni aux accents) est un `409 RESOURCE_CONFLICT` « Ressource déjà existante ». Les archivages refusés (sous-comptes actifs, parent archivé) sont des `toast.error`, **hors formulaire**.
3. **Le dialogue** : `ui/dialog` sert 37 fichiers ; les Contacts ouvrent leur formulaire dans `Dialog.Content class="max-h-[90vh] max-w-lg overflow-y-auto"`. Le focus à l'ouverture est celui de bits-ui (premier élément focalisable) ; Échap et le clic sur le fond ferment.
4. **Les listes déroulantes** : 45 `<select>` natifs, 7 composants bits-ui. Un `<select>` natif est lisible au clavier et par les lecteurs d'écran sans travail ; le composant bits-ui change la sémantique et casse `selectOption` de Playwright (`projects.spec.ts`).

## Décisions

### Choix de l'orchestration (à juger comme tels)

- **C-1. Une fenêtre**, pour la création **et** la modification (Q3 par défaut). Le formulaire quitte le panneau de la page et entre dans `Dialog.Root` / `Dialog.Content class="max-h-[90vh] max-w-lg overflow-y-auto"`, comme les Contacts. À l'ouverture, **le focus va sur Code** (création comme modification) : explicite, non laissé à bits-ui. Pied de fenêtre en `flex justify-end`, **« Annuler » puis « Enregistrer »** (D2 ; aujourd'hui Enregistrer est à gauche, `+page.svelte:238-245`). Échap, « Annuler » et le fond ferment **sans enregistrer** et remettent le formulaire à zéro (comportement d'aujourd'hui pour « Annuler »). La fenêtre reste ouverte après un refus ; elle se ferme après un enregistrement réussi. *Si Q3 est tranchée autrement* : le contenu (`FormField` et la validation) ne change pas, seul le conteneur change.
- **C-2. `FormField`** (`components/ui/form-field/`) : le **libellé** (`<label for>`), l'**aide** facultative, le **contrôle**, le **message d'erreur**. Props : `label` (déjà traduit), `help?`, `error?`, `required?`, `id?` (généré sinon, stable pour une instance), `children` : un *snippet* qui reçoit `{ id, describedBy, invalid, required }` et que le site **étale** sur le contrôle (`<Input {...control} />`). Il rend : `<div>` ; `<label for={id}>` ; le contrôle ; `<p id="{id}-help">` si `help` ; `<p id="{id}-error" class="text-sm text-destructive">` si `error`. `describedBy` = les ids présents, séparés par une espace (aide d'abord, erreur ensuite) ; `invalid` vaut `true` ou `undefined` (jamais la chaîne `"false"`) et se pose en `aria-invalid` ; `required` pose **`aria-required="true"`**, **jamais l'attribut natif** (le formulaire est `novalidate` : pas de bulle du navigateur, une seule voix). **Dates à moitié saisies** : sans validation native, un `type="date"` incomplet (`validity.badInput`) vaudrait `''` et partirait en `null` en silence (`+page.svelte:114-115`) ; `validateProjectForm` reçoit donc `badInputDebut` / `badInputFin` (lus par `input.validity.badInput` au clic) et rend une erreur sous le champ (réemploi de la clé de date existante du catalogue, à lire à l'étape 0 ; sinon une sixième clé neuve). Le libellé ne change pas (le « (optionnel) » du catalogue reste la convention ; pas d'astérisque). **Une classe reçue est ignorée** (même règle que `StatusBadge`, `PageHeader`) ; `data-*` transmis au conteneur. Description, sur deux colonnes, est enveloppée par un `<div class="col-span-2">` du site (`FormField` ignore la classe). L'`id` stable vient de `$props.id()` (Svelte 5.54, `package.json:35`).
- **C-3. `NativeSelect`** (`components/ui/native-select/`) : le `<select>` natif **habillé** comme `Input` (`h-8 rounded-lg border border-input bg-transparent px-2.5`, chevron `ChevronDown` aria-hidden à droite, `appearance-none`, mêmes états focus et `aria-invalid:*`), `value` liable (`bind:value`, y compris `null`), `children` = les `<option>`. *C'est la « liste déroulante habillée » de la ligne 107 du fichier d'epic.* **Pourquoi pas `ui/select` (bits-ui), relu au code** : (a) il rend un déclencheur-bouton (`Select.Trigger`, p. ex. `users/+page.svelte:402-411`), non un `<select>` : `projects.spec.ts:55` (`page.locator('select').selectOption(...)`) cesserait de passer, or il doit passer sans modification (E2E 9) ; (b) sa valeur est une chaîne : l'option « Aucun » (`null`) exigerait une valeur sentinelle ; (c) la pratique du dépôt est le `<select>` natif (45 fichiers, dont six emplois dans les Contacts, modèle du geste). **D1 (un composant par geste)** : `NativeSelect` = le choix dans une courte liste de formulaire, natif ; `ui/select` = le menu riche, laissé à ses 6 écrans actuels (`users`, `contacts`, `journal-entries`, `accounts`, `JournalEntryForm`, `VatPurchaseAssistant`), **hors garde, décision déclarée ici** ; l'en-tête `@component` de `NativeSelect` dit « à employer / à ne pas employer » face à `ui/select`. Si le Project Lead préfère un seul composant, la 98-5 change de variante (E2E modifié, sentinelle). La classe reçue par `NativeSelect` est **fusionnée** (largeur des filtres du déploiement) ; la chaîne de classes de `Input` est **exportée** et réemployée (DRY ; l'AC9 se teste sur le rendu). Le déploiement aux autres fichiers est une story à part (§ *Déploiement proposé*) ; l'ensemble clos des `<select>` bruts est **gardé** dès cette story (AC13).
- **C-4. Qui nomme le champ.** Une fonction pure, `validateProjectForm(values, ctx) → { errors: Partial<Record<Champ, string>> }` (`features/projects/project-form.ts`, sans I/O, testée seule), rend **toutes** les erreurs d'un coup, dans l'ordre de l'écran (Code, Nom, Description, Parent, Début, Fin). Elle reprend les règles que le serveur applique, **aux mots près** (les phrases des refus R004, R006 du manuel ne changent pas) :
  - Code vide → « Le code du compte analytique est requis. » (`projects-err-code`, existant) ; Nom vide → `projects-err-name` (existant) ;
  - Code de plus de **32** caractères, Nom de plus de **150** (comptés comme le serveur, par points de code, `[...s].length`, **après** `trim`) → deux clés neuves ; **le texte saisi reste, rien n'est coupé** (R003) ; **aucun `maxlength`** (test #1337 conservé) ;
  - Début après Fin → sous **Fin** (clé neuve ; mêmes mots que le serveur) ;
  - Parent : la liste proposée n'offre déjà ni sous-compte, ni compte archivé, ni le compte lui-même ; **le client ne refait pas** les cinq contrôles de hiérarchie : une course (parent archivé entre-temps) arrive du serveur.
  **Côté serveur**, `submit()` classe l'erreur reçue : `409 RESOURCE_CONFLICT` → sous **Code** (le doublon ne vient que du code) ; `400 VALIDATION_ERROR` avec **un parent choisi** → sous **Parent** (les validations de longueur, de vide et de dates sont faites avant ; ne restent que les cinq de hiérarchie) ; **tout le reste** (réseau, 500, 409 de version, 422 en texte `UNKNOWN_ERROR` de #950) → **message de formulaire** en tête de la fenêtre, comme aujourd'hui (`role="alert"`, `data-testid="project-form-error"` gardé). Aucune lecture du texte du message : le classement ne dépend que du **code** (`VALIDATION_ERROR`, jamais du seul statut : un 422 en texte de #950 avec un parent choisi ne doit pas aller sous Parent), du statut 409 pour le doublon et du parent choisi. La fonction s'appelle `classerRefusServeur(erreur, { parentChoisi })`, vit dans `project-form.ts` et rend `{ champ: 'code' | 'parent' } | { formulaire: true }` ; `ctx` de `validateProjectForm` porte `badInputDebut` et `badInputFin` (voir C-2). *Angle mort assumé* : un `400 VALIDATION_ERROR` avec parent choisi qui ne serait pas de hiérarchie (cas qui ne se produit pas aujourd'hui) s'afficherait sous Parent.
- **C-5. Quand l'erreur apparaît et disparaît.** Au **clic sur Enregistrer** seulement, pas pendant la frappe ni à la sortie du champ (pas de reproche avant la fin de la saisie). Une erreur **disparaît dès que la valeur de son champ change** ; les autres restent (l'erreur de dates, sous Fin, disparaît quand on modifie **Début ou Fin**). Un nouvel enregistrement recalcule tout. L'ouverture de la fenêtre part sans erreur.
- **C-6. Le focus.** Après un refus (côté client ou serveur), le focus va sur **le premier champ en erreur dans l'ordre de l'écran** ; s'il n'y en a pas (message de formulaire), sur le message lui-même (`tabindex="-1"`, `role="alert"`). Fonction `focusFirstInvalid(racine)` (`components/ui/form-field/focus-first-invalid.ts`) : le premier `[aria-invalid="true"]` dans l'ordre du DOM, sinon `[data-form-alert]`, après `tick()` ; elle ne fait rien si l'élément n'existe plus (fenêtre fermée). Un seul champ est focalisé, jamais plusieurs.
- **C-7. Aide sous Code et Nom.** « 32 caractères au plus. » et « 150 caractères au plus. » en aide permanente (`help`, deux clés neuves) : la borne se lit **avant** l'erreur. Les autres champs n'ont pas d'aide.
- **C-8. Les dates restent `type="date"`** (la 98-6 les remplace par `DateInput` : elle reprend `FormField` tel quel). Elles passent par `Input` (`type="date"`) pour l'allure ; **#950 n'est pas traitée ici**.
- **C-9. `/design-system`** gagne une section « Champ de formulaire » : un champ vide, avec aide, en erreur, avec `NativeSelect`, dans une `<form>` d'exemple (**les captures de la recette viennent d'ici**).

## Ce qui ne change pas

Le texte des deux refus existants (code et nom requis) et celui des trois nouveaux au caractère près du serveur ; les bornes 32 et 150 ; l'API, les routes, les droits (Comptable et Administrateur ; Consultation renvoyé à l'accueil) ; la liste (arbre à deux niveaux, boutons *Modifier* / *Archiver*, filtre des archivés, liste vide) ; les **toasts** de réussite et ceux de l'archivage (#1893 est à la 98-7) ; `+page.ts` (la garde de rôle, que l'Epic 91 modifie) ; le choix du parent par `page.locator('select')` en E2E. Les `data-testid` `project-new`, `project-form`, `project-code`, `project-name`, `project-submit`, `project-form-error`, `projects-list`, `project-row`, `project-child`, `projects-empty`. **Neufs** : `project-description`, `project-parent`, `project-start`, `project-end`, `project-cancel`.

## Critères d'acceptation

1. **AC1 — `FormField`.** Rend un `<label for>` relié au contrôle (cliquer le libellé focalise le champ) ; `describedBy` liste l'aide puis l'erreur, seulement celles qui existent ; `invalid` pose `aria-invalid="true"` **et rien** quand il n'y a pas d'erreur (pas de `"false"`) ; `required` pose `aria-required="true"` et **pas** `required` ; deux instances n'ont jamais le même `id` ; une classe reçue est ignorée.
2. **AC2 — Champ refusé à l'écran.** Enregistrer avec Code vide : « Le code du compte analytique est requis. » s'affiche **sous Code**, dans un élément dont l'id figure dans `aria-describedby` de Code ; Code porte `aria-invalid="true"` ; **les autres champs n'en portent pas**.
3. **AC3 — Toutes les erreurs d'un coup, focus sur la première.** Code et Nom vides : les deux messages s'affichent ensemble ; le focus est sur **Code** ; avec seulement Nom vide, sur **Nom** ; avec Nom vide et Début après Fin, sur **Nom** (ordre de l'écran).
4. **AC4 — Bornes.** Un code de 33 caractères (en points de code : « é » compte un, un emoji compte un) : l'erreur est sous Code, **le texte saisi reste entier**, aucun `maxlength` ; 32 caractères passent ; même règle pour 150 et 151 au nom. Les espaces de bord ne comptent pas (`trim`).
5. **AC5 — Dates.** Début après Fin : l'erreur est sous **Fin**, `aria-invalid` sur Fin seulement, focus sur Fin ; Début égal à Fin passe ; une seule date remplie passe ; une date à moitié saisie (jour et mois sans année) est refusée sous son champ, jamais envoyée en `null`.
6. **AC6 — Erreurs du serveur.** `409 RESOURCE_CONFLICT` : sous Code, focus sur Code. `400 VALIDATION_ERROR` avec un parent choisi : sous Parent, focus sur Parent. `400 VALIDATION_ERROR` sans parent, `500`, erreur réseau, `409` de version, `422` en texte (`UNKNOWN_ERROR`, #950) **même avec un parent choisi** : message de formulaire en tête de la fenêtre (`role="alert"`, `data-form-alert`), focus sur lui, **aucun champ marqué invalide**.
7. **AC7 — Quand l'erreur part.** Taper dans Code efface l'erreur de Code et laisse celle de Nom ; aucune erreur n'apparaît avant le premier clic sur Enregistrer ; un second clic recalcule tout.
8. **AC8 — La fenêtre.** « Nouveau compte analytique » et « Modifier » ouvrent une fenêtre (`role="dialog"`, titre = « Nouveau compte analytique » ou « Modifier le compte analytique ») dont le focus est sur Code ; le pied porte « Annuler » puis « Enregistrer », à droite (D2) ; Échap, « Annuler » et le clic sur le fond la ferment **sans appel d'API** ; rouverte, elle est vide (création) ou reprend le compte choisi (modification) sans trace de l'erreur précédente ; un enregistrement réussi la ferme, relit la liste et affiche le même toast qu'aujourd'hui ; un refus la laisse ouverte, saisie intacte.
9. **AC9 — Le parent.** Le sélecteur est un `NativeSelect` : même hauteur, bord, rayon et focus que `Input` ; une option « — Aucun (compte analytique racine) » (valeur `null`) ; il exclut les sous-comptes, les comptes archivés et le compte modifié ; `page.locator('select')` désigne toujours **un seul** élément de la page.
10. **AC10 — Les trois autres champs** (Description, Début, Fin) passent par `FormField` et `Input` : plus de `<label>` enveloppant, plus de `<select>` ni d'`<input>` bruts dans la page (exception : la case « Afficher les archivés », qui n'est pas un champ de formulaire ; la garde l'exempte expressément : `<input type="checkbox">` et son `<label>` enveloppant).
11. **AC11 — Accessibilité mesurée.** axe ne rend aucune violation sur la fenêtre **ouverte vide** et sur la fenêtre **avec deux erreurs affichées** ; un lecteur d'écran lit « Code, champ de saisie, invalide, 32 caractères au plus. Le code du compte analytique est requis. » (ordre de `aria-describedby`, vérifié sur l'arbre d'accessibilité de Playwright, `getByRole('textbox', { name: 'Code' })` + `toHaveAccessibleDescription`).
12. **AC12 — Quatre langues.** Les cinq clés neuves existent dans les quatre catalogues avec le même jeu de variables (aucune) ; le focus et les erreurs se vérifient en **français et en allemand** (les libellés plus longs ne cassent pas la fenêtre à 1280 px).
13. **AC13 — Garde.** § *Garde*.
14. **AC14 — Page de référence.** `/design-system` montre `FormField` (vide, aide, erreur, `NativeSelect`, `required`) et son usage.
15. **AC15 — Manuel**, **AC16 — Captures**, **AC17 — Notes de version** : sections de même nom.

## Tâches

- [ ] **T0 — Étape 0** : § *Vérification préalable* ; Q3 relue (réponse de Guy ?) avant T4 ; recoupements relus.
- [ ] **T1 — Captures « avant »** (§ *Recette visuelle*), sur base jetable, avant toute modification.
- [ ] **T2 — Tests rouges d'abord**, commités rouges, chacun pour la bonne raison :
  - `ui/form-field/form-field.test.ts` (neuf) : AC1 ; `focus-first-invalid.test.ts` (neuf) : premier invalide dans l'ordre du DOM, repli sur `[data-form-alert]`, élément disparu ;
  - `ui/native-select/native-select.test.ts` (neuf) : `bind:value` avec `null`, options, `aria-invalid`, classes de `Input`, chevron `aria-hidden` ;
  - `features/projects/project-form.test.ts` (neuf) : table de cas de `validateProjectForm` (AC2 à AC5 : vides, date à moitié saisie, 32/33, 150/151, `é`, emoji, espaces de bord, dates égales, une seule date), **ordre** des erreurs, et le classement des erreurs de l'API par `classerRefusServeur` (409 → code, `400 VALIDATION_ERROR` + parent → parent, le reste → formulaire, dont le 422 texte `UNKNOWN_ERROR` avec parent choisi), simulations en statut 400 ;
  - `settings/projects/projects-page.test.ts` (étendu) : AC6 à AC10 sur la page avec `projects.api` simulée ; le test `maxlength` (#1337) **reste vert tel quel** ;
  - E2E (voir *Tests*), écrits rouges contre la page actuelle.
- [ ] **T3 — `FormField`, `NativeSelect`, `focusFirstInvalid`** (`index.ts` et en-tête `@component` avec « à employer / à ne pas employer » et un exemple, comme `PageHeader`).
- [ ] **T4 — `features/projects/project-form.ts`** (fonction pure, doc-comments) ; les cinq clés neuves, **quatre catalogues** (près du bloc `projects-*`) ; `sitesTotal` de `i18n-keys.test.ts` recompté après la fusion.
- [ ] **T5 — La page** : fenêtre (C-1), six champs en `FormField`, `submit()` (C-4, C-5, C-6), `+page.ts` intact.
- [ ] **T6 — `/design-system`** (AC14).
- [ ] **T7 — Garde** (AC13), mutations (§ *Mutations à jouer*).
- [ ] **T8 — Manuel** (AC15).
- [ ] **T9 — Captures « après »**, relues à l'œil ; Dev Agent Record ; gate complet ; **E2E complet** au dernier commit de code.

## Tests

### Vitest

Ceux de T2 ; en plus : les messages affichés sont **ceux du catalogue** (`i18nMsg` simulé comme dans `projects-page.test.ts`, repli français) ; un `FormField` dont `error` change de valeur remet `aria-describedby` à jour ; fermer la fenêtre pendant `submitting` n'envoie rien de plus.

### Playwright (`tests/e2e/projects.spec.ts`, étendu ; données uniques par `Date.now()`)

1. **Champ vide** : ouvrir, Enregistrer sans rien saisir → `getByRole('textbox', { name: 'Code' })` est `aria-invalid`, focalisé (`toBeFocused`), et son `toHaveAccessibleDescription` contient le message ; Nom aussi est `aria-invalid` (deux erreurs) ; le message de Code est **sous** le champ (boîte englobante).
2. **Au clavier seulement** : Tab vers Enregistrer, Entrée ; corriger Code au clavier (le message de Code part, celui de Nom reste), Tab jusqu'à Nom, saisir, Entrée → la fenêtre se ferme et le compte est dans la liste.
3. **Code trop long** (33 caractères) : message sous Code, saisie intacte ; 32 caractères : créé.
4. **Dates inversées** : message sous Fin, focus sur Fin ; corrigée : créé.
5. **Doublon** : créer `X-<uniq>` deux fois → la seconde fois, « Ressource déjà existante » sous Code, focus sur Code, fenêtre ouverte.
6. **Fenêtre** : Échap la ferme sans créer ; rouverte, vide ; « Modifier » reprend le compte, Annuler ne le change pas.
7. **Allemand** à 1280 px (si la suite sait changer la langue de l'utilisateur ; sinon, la vérification se fait en vitest et en capture, déclarée au Dev Agent Record).
8. **axe** (`AxeBuilder`, comme `users.spec.ts`) sur la fenêtre vide puis avec deux erreurs : aucune violation.
9. Le test existant « créer un projet racine puis un sous-projet » passe **sans modification** (le `locator('select')` et les `data-testid` tiennent).

**Un test ne passe pas au vert sur une supposition** : chaque E2E rouge d'abord, puis vert pour la bonne raison ; les échecs attendus de la suite se jugent contre `docs/testing.md` § *Les échecs attendus*.

## Garde

`components/ui/formulaires-inventory.test.ts` (neuf), sur le modèle de `gabarit-inventory.test.ts` : par `svelte/compiler`, tests exclus, **l'ensemble clos** des fichiers `.svelte` qui écrivent un `<select>` brut (relevé du 2026-12-10 : **45 fichiers**, dont la page des Comptes analytiques et `/design-system`). Une liste `EXEMPTES` (comme `gabarit-inventory.test.ts:29-33`) : `lib/components/ui/native-select/native-select.svelte` (le composant écrit le `<select>`) et `routes/design-system/+page.svelte` (démonstration). Une **table** des autres fichiers avec le motif de chacun (« à la story de déploiement », « TVA », « Epic 91 »…) ; **la page des Comptes analytiques n'y figure pas** (elle est migrée) : **45 fichiers au relevé, 43 lignes à la table après migration** (45 moins la page migrée et `/design-system` exempté), recompté depuis la source ; tout fichier absent de la table qui écrit un `<select>` brut **échoue**, et toute ligne de la table qui n'en écrit plus **échoue aussi** (la table se vide à mesure que les écrans migrent). Et, pour la page des Comptes analytiques, **aucun `<input>`** hors `type="checkbox"`, **aucun `<select>`**, **aucun `<label>` enveloppant hors celui de la case « Afficher les archivés »**. L'extracteur est **prouvé par une sonde positive** (tests de la garde) : un `<select>` dans `{#if}`, dans `{#each}`, dans un snippet, enfant d'un composant (`Dialog.Content`) est compté ; un `<select>` en commentaire ne l'est pas. Le total de la table se **recompte depuis la source**, avec son périmètre.

## Mutations à jouer (rouges sur assertion, jamais sur compilation)

Retirer `aria-describedby` de `FormField` ; poser `aria-invalid="false"` quand il n'y a pas d'erreur ; remplacer `[...s].length` par `s.length` (l'emoji) ; ne plus faire le `trim` avant de compter ; inverser l'ordre des champs dans `validateProjectForm` ; faire focaliser le **dernier** champ invalide ; classer un `400 VALIDATION_ERROR` sans parent, ou un `422` texte avec parent, sous Parent ; ne plus effacer l'erreur à la frappe ; laisser la fenêtre ouverte après un enregistrement réussi ; ajouter un `<select>` brut dans un fichier non inscrit. Chaque mutation est rejouée, vue rouge, puis restaurée (**toucher le fichier** après restauration : le binaire ou le cache périmé masquerait un faux vert).

## Recette visuelle

Captures **avant et après**, mêmes données inventées, 1440 px et 1280 px, thème clair, base de démonstration jetable, hors du dépôt, dans `kesh-gate-logs/s98-5/{avant,apres}/` :

- Comptes analytiques : liste remplie ; **fenêtre « Nouveau compte analytique »** vide ; avec les deux erreurs (Code et Nom vides) ; avec un code de 33 caractères ; avec Début après Fin ; avec un doublon (serveur) ; avec un message de formulaire (réseau coupé simulé) ; fenêtre « Modifier » ; liste déroulante du parent **ouverte** ; **champ au focus**.
- **En allemand** à 1280 px : la fenêtre avec deux erreurs.
- `/design-system`, section « Champ de formulaire ».

À l'œil : l'erreur se lit-elle au premier coup d'œil, sans crier ? le curseur est-il visible sur le champ ? la fenêtre est-elle plus agréable que le panneau d'avant (I2) ? la liste déroulante habillée se distingue-t-elle des autres champs ?

## Manuel

Manuel utilisateur (`docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex`) ; DE, IT et EN suivront (traductions à venir). Numéros `% Rnnn`, **numérotés par chapitre** : `comptabilite-analytique.tex` finit à **R053**, le prochain est **R054** (relevé du 2026-12-10 ; aucune autre branche ne touche le chapitre : `git diff --stat` vide sur `epic/99`, `epic/70`, 80-1a, 98-7 ; R517 est dans `facturation.tex`, autre chapitre) ; relire à l'étape 0. **Règles visibles à écrire** :

| Règle | Où |
|---|---|
| Le formulaire s'ouvre dans une **fenêtre** ; Échap, *Annuler* ou un clic sur le fond la ferme sans rien enregistrer (la saisie est perdue) | étapes de § *Créer un compte analytique* ; la capture `comptes-analytiques.png` **se reprend** (fenêtre ouverte) **dans la 98-5 si la 98-6 ne part pas dans la même release** (sinon la légende décrirait un panneau disparu) ; si les deux partent ensemble, une seule fois, après la 98-6 |
| Au refus, **tous** les champs à corriger sont signalés d'un coup, chacun par son message **sous** lui ; le curseur se place sur le premier ; l'erreur d'un champ disparaît quand on le modifie | § *Créer*, liste des règles |
| Rien n'est signalé avant *Enregistrer* | idem |
| **Aide** : « 32 caractères au plus » sous Code, « 150 » sous Nom ; le texte trop long reste à l'écran, rien n'est coupé (R003 : à **réécrire**, il parle du « message » sans dire où) | R003 |
| Un doublon de code est signalé **sous Code** ; un refus de parent **sous Parent** ; tout autre refus (réseau, serveur, version modifiée par un autre) apparaît **en tête de la fenêtre**, qui reste ouverte avec la saisie | tableau des refus (R004, R005, R006, R009, R010 et le refus « un sous-compte comme parent » de `comptabilite-analytique.tex:71`, sans `% R` : à **numéroter** ; préciser **où** le message s'affiche ; les **mots** ne changent pas) |
| Début après Fin : message sous **Fin** | R006 |
| Au clavier : *Tab* parcourt les champs, *Entrée* enregistre | liste des règles |

Le PDF se relit **aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, motifs « 32 caractères », « sous le champ », « fenêtre », « Échap ») ; manuel d'administration, brochure, fiche technique, site : rien à changer (à contrôler par `grep` sur « Comptes analytiques » et « formulaire »). PDF **non commités** dans la branche (règle des branches d'epic et de story).

## Recoupements

Relevés le 2026-12-10 par `git diff --name-only origin/main...<branche>` (et `gh api repos/guycorbaz/kesh/pulls/1997/files`, le diff complet dépassant 300 fichiers).

| Branche | Fichiers communs | Conduite |
|---|---|---|
| **Epic 99** (`epic/99-listes-et-contacts`, `ready-for-release`) | les quatre `messages.ftl` ; `i18n-keys.test.ts` (`sitesTotal`), `i18n-repli-divergent-actif.test.ts`, `i18n-un-repli-par-cle.test.ts` ; **aucun** fichier de `components/ui` ni des Comptes analytiques qui lui soit propre (ses fichiers `ui/table`, `ui/icon-link`, `design-system` sont ceux de la 98-4, déjà dans la branche de l'Epic 100) ; `comptabilite-analytique.tex` : non touché | clés ajoutées **près du bloc `projects-*`**, loin de celles de l'Epic 99 ; **garder les deux côtés** ; `sitesTotal` **recompté** après la fusion ; ordre d'intégration : l'Epic 99 entre avant (déjà prêt), la 98-5 le reprend |
| **Epic 70** (`epic/70-factures-recurrentes`), **80-1a** (`story/80-1a-fiche-de-bail`) | les quatre `messages.ftl` seulement | idem ; aucun fichier de `ui/` ni de la page |
| **PR #1997 de Beat** (devises) | les quatre `messages.ftl`, `loader.rs` (non touché), `InvoiceForm.svelte` (non touché) ; **six fichiers neufs à `<select>` brut** (`features/accounts/AccountVatDefaultField.svelte`, `journal-entries/LineAttributesDialog.svelte`, `vat-codes/VatCodeDialog.svelte`, `vat-form/VatFormScreen.svelte`, `vat-recoding/VatRecodingPager.svelte`, `vat-settings/VatSettingsScreen.svelte`), plus `SupplierInvoiceForm.svelte` (déjà à la table) | idem ; **celui qui intègre en second inscrit ces fichiers à la table de la garde** avec le motif « TVA, epic du contributeur », sans toucher à leur code ; **à annoncer** à Beat dans le message de synchronisation : `FormField`, `NativeSelect` et la garde existent, `InvoiceForm` est de la TVA, **il ne les prend pas dans cette story** ; l'Epic 99 (`invoices/+page.svelte` de 3 à 2 `<select>`) est sans effet |
| **98-6** (suivante, même page) | `+page.svelte` de la page, `projects-page.test.ts`, `projects.spec.ts`, `comptabilite-analytique.tex` | **98-6 part de la 98-5 fusionnée** ; elle remplace les deux `<input type="date">` par `DateInput` **dans** `FormField` ; la capture du manuel se reprend **une fois**, après la 98-6 |
| **#1369** et **#950** (v0.27.0, sans story) | `submit()` de la même page (la version périmée ; l'erreur 422 de date) | non couvertes ici ; **Ordre : la 98-5 d'abord** (elle réécrit le `catch` de `submit()`), puis la story de #1369 (relire et adopter la version sur `OPTIMISTIC_LOCK_CONFLICT`, sur `classerRefusServeur`) ; #950 rattachée à la 98-6 ou après elle (bornes d'année du `DateInput`, piste « `min` et `max` » de l'issue) |
| **98-7** (messages d'erreur) | `routes/+layout.svelte` ; touche les `toast.error` de la page (archivage) | aucun conflit de texte attendu ; la page ne change **pas** ses toasts ici |
| **Epic 91 / 97** | `settings/projects/+page.ts` (garde de rôle) | **non touché** par la 98-5 |
| **77-13** | `comptabilite-analytique.tex`, déjà fusionnée dans la branche | relire `% Rnnn` et le chapitre à l'étape 0 |

## Angles morts assumés

- **Un seul formulaire migré** : les autres fichiers à `<select>` brut et tous les formulaires à `<label>` enveloppant ou à erreur reliée à la main gardent leur allure et leur erreur ; **seuls les `<select>` bruts sont listés par la garde**. Deux apparences coexistent jusqu'au déploiement.
- **Pas de validation à la sortie du champ** : un code trop long n'est signalé qu'à *Enregistrer* (C-5) ; le **chiffre d'aide** sous le champ prévient.
- **Le classement des erreurs du serveur** ne lit pas le message (C-4) : un refus de hiérarchie est rattaché à Parent par déduction (aucun autre refus ne survient parent choisi) ; faute de `details` du serveur, une évolution de l'API le rendra exact, sans que cette story le demande.
- **`trim` JS et `str::trim` Rust diffèrent** sur de rares caractères (U+FEFF retiré par JS seul, U+0085 par Rust seul) ; **la comparaison des dates en chaîne** n'est exacte que jusqu'à quatre chiffres d'année (`type="date"` accepte 275760). Cas rares sans effet sur les comptes : non codés (décision du 2026-12-04).
- **La garde borne les `<select>` bruts seulement** : les labels enveloppants et les erreurs reliées à la main ne sont pas bornés hors de la page migrée ; `<svelte:element this="select">` échappe à l'extracteur.
- **Les refus de l'archivage** restent des toasts (#1893, 98-7).
- **Un parent archivé d'un sous-compte à modifier** : l'option n'existe plus dans la liste, le champ s'affiche vide ; comportement d'aujourd'hui, non traité.
- **Cas rares non codés** (décision du 2026-12-04) : saisie d'un même code dans deux fenêtres en parallèle (le serveur tranche, l'erreur s'affiche sous Code) ; changement de langue pendant que la fenêtre est ouverte (les messages déjà affichés gardent la langue de leur affichage).

## Splitting

**Écran pilote : un seul** (Comptes analytiques). Modules de production : **quatre** (`components/ui`, `features/projects`, `routes/(app)/settings/projects`, `kesh-i18n`) plus la page `/design-system` : **cinq**, borne atteinte. Pas de découpage. **Si la validation recycle ses défauts**, la ligne de coupe est prête : **98-5a** `FormField`, `focusFirstInvalid` et la validation (`features/projects`), sans la fenêtre (le panneau reste) ; **98-5b** la fenêtre et `NativeSelect`. Non recommandée : mêmes pages, deux séries de captures.

### Déploiement proposé (stories de déploiement, non créées, à décider par le Project Lead)

Chaque story : un écran libre, une issue sans risque ou un défaut propre, **10 à 15 `<select>` ou champs** par story au plus, relues fichier par fichier ; la garde se raccourcit d'autant.

- **98-5-d1** — Avoirs et Paiements fournisseurs (filtres et saisie), Rappels (liste), Groupes de comptes : écrans libres de la liste « au déploiement » du fichier d'epic.
- **98-5-d2** — Articles, Clés API, Journal d'audit, Échéancier (**après** l'Epic 70 pour Articles).
- **98-5-d3** — Comptes bancaires, Plan comptable, Exercices comptables, Utilisateurs (**après** 94-1, 94-3b, 91-1a1, 95-1).
- **Hors de ces stories** : tout formulaire de TVA (`InvoiceForm`, `JournalEntryForm`, `VatPurchaseAssistant`, taux de TVA), qui passe par l'epic du contributeur ; **à annoncer** par le message de synchronisation, sans toucher à ses fichiers.

## Notes de version

- Comptes analytiques : le formulaire s'ouvre dans une fenêtre. Quand l'enregistrement est refusé, chaque champ à corriger affiche son message juste en dessous et le curseur se place sur le premier ; l'erreur d'un champ disparaît dès qu'on le modifie. Les longueurs maximales du code (32) et du nom (150) sont rappelées sous les champs. Les messages d'erreur ne changent pas.

## Fichiers touchés

Dans `frontend/src` : `lib/components/ui/{form-field,native-select}/` (neufs, avec `index.ts`, tests et `focus-first-invalid.ts`) ; `lib/components/ui/formulaires-inventory.test.ts` (neuf) ; `lib/features/projects/project-form.ts` et `project-form.test.ts` (neufs) ; `routes/(app)/settings/projects/+page.svelte` et `projects-page.test.ts` ; `routes/design-system/+page.svelte` ; `lib/shared/i18n-keys.test.ts` (compteur) ; `tests/e2e/projects.spec.ts` ; `crates/kesh-i18n/locales/{fr-CH,de-CH,en-CH,it-CH}/messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex` (sans PDF). **Pas** : `+page.ts`, `projects.api.ts`, une route ou un fichier Rust.

### i18n — cinq clés neuves, quatre langues

| Clé | fr | de | en | it |
|---|---|---|---|---|
| `projects-err-code-too-long` | Le code du compte analytique dépasse 32 caractères. | Der Code des analytischen Kontos überschreitet 32 Zeichen. | The analytical account code exceeds 32 characters. | Il codice del conto analitico supera i 32 caratteri. |
| `projects-err-name-too-long` | Le nom du compte analytique dépasse 150 caractères. | Der Name des analytischen Kontos überschreitet 150 Zeichen. | The analytical account name exceeds 150 characters. | Il nome del conto analitico supera i 150 caratteri. |
| `projects-err-dates` | La date de début est postérieure à la date de fin. | Das Startdatum liegt nach dem Enddatum. | The start date is after the end date. | La data di inizio è successiva alla data di fine. |
| `projects-help-code` | 32 caractères au plus. | Höchstens 32 Zeichen. | 32 characters at most. | Al massimo 32 caratteri. |
| `projects-help-name` | 150 caractères au plus. | Höchstens 150 Zeichen. | 150 characters at most. | Al massimo 150 caratteri. |

**Les termes de DE, IT et EN se contrôlent contre les clés `projects-*` voisines** (le catalogue dit « analytisches Konto », « analytical account », « conto analitico » : relu le 2026-12-10) avant d'écrire : le tableau n'est qu'un point de départ. Chaque clé a son repli français dans `i18nMsg`.

## À tracer par l'orchestrateur

Rien d'ouvert à ce jour pour les formulaires **à déployer** (une issue de déploiement est à ouvrir à la clôture, voir Q4) : #1977 se ferme avec la story (la story de déploiement s'ouvre, elle, en issue **une par écran** si l'orchestrateur la retient). #1369 et #950 existent déjà. **Aucune écriture sur GitHub n'a été faite pour cette fiche.**

## Questions au Project Lead

- **Q1. Fenêtre, page ou panneau ?** (Q3 du fichier d'epic, **sans réponse écrite trouvée**.) *Recommandation, retenue par défaut : une fenêtre, comme pour les contacts.* Si votre réponse diffère, seul le conteneur change. **T2 à T4 n'en dépendent pas ; T5 en dépend** (elle attend la réponse, ou part sur la fenêtre par défaut). Même question : D2 laisse six champs entre « moins de six » et « au-delà ».
  **Réponse de Guy du 2026-12-10 : un panneau de page.** Et, comme règle générale : dès qu'un formulaire saisit plus de trois ou quatre données, un panneau de page plutôt qu'une fenêtre. Cette règle remplace le seuil de D2 (« moins de six champs : dans un dialogue »). Le seuil exact (trois ou quatre) et la frontière entre panneau et page entière sont soumis à Guy le même jour ; la story prend le panneau pour Comptes analytiques (six champs) quelle que soit la réponse.
- **Q2. L'erreur apparaît-elle seulement au clic sur Enregistrer ?** *Recommandation : oui (C-5)*, plus calme ; l'alternative (à la sortie du champ) ajoute du mouvement à l'écran pour un formulaire de six champs.
- **Q3. Faut-il, plus tard, un champ `details.field` dans les erreurs de l'API ?** Il remplacerait le classement par déduction (C-4) et servirait tous les formulaires ; c'est **un ajout sans rupture** (champ facultatif, `c`, CLAUDE.md § *Versions de l'API* ; motif existant : `ValidationAtLine`, `errors.rs:2850-2857`). Seule **l'opportunité** reste à décider, **au déploiement**, pas ici.
- **Q4. Déploiement** (information : le principe est tranché par le fichier d'epic et § *Cadence*) : ordre proposé d1, puis d2 et d3 (après les epics qui touchent leurs écrans) ; d1 dans l'epic de nettoyage de la semaine suivante. **Une issue de déploiement est à ouvrir à la clôture** (« on trace toujours » ; aucune n'existe : `gh issue list --search` vide, à la différence de #1897 pour les dates et #1525 pour la pagination), une par écran si la story est retenue. Non créée ici.

## Dev Agent Record

*(à remplir au développement : modèle, tête de départ, inventaires recomptés à l'étape 0 avec leur périmètre, mutations jouées, gates, captures.)*

## Change Log

- 2026-12-10 — Fiche créée (`bmad-create-story`, Sonnet 5.5) : #1977 seule ; Q3 de l'epic prise par défaut (fenêtre), déclarée en question. Validation à lancer (étape 0 : recoupements et numéros `% Rnnn`).
- 2026-12-10 — Validation P1 (Opus 5.5) : 0 CRITICAL / 1 HIGH / 8 MEDIUM / 11 LOW. **Corrigés** : H1 (les refus de validation sont des `400 VALIDATION_ERROR`, non des 422 ; classement sur le code ; cas 422 texte de #950 ajouté à AC6 et T2 ; fonction `classerRefusServeur` nommée) ; M1 (dates à moitié saisies, `badInput` dans `ctx`, AC5) ; M2 (D2 citée, « Annuler » puis « Enregistrer » à droite, C-1 et AC8) ; M3 (liste `EXEMPTES`, 45 fichiers au relevé, 43 lignes à la table) ; M4 (case « Afficher les archivés » exemptée de la garde) ; M5 (six fichiers de #1997 en *Recoupements*, conduite d'inscription) ; M6 (relevé exact des erreurs reliées à la main, commande de grep, angle mort écrit) ; M7 (Q3 : champ facultatif = `c`, seule l'opportunité reste) ; M8 (`NativeSelect` gardé, doc « à employer / à ne pas employer », six emplois bits-ui déclarés hors garde) ; L1 à L11 en un lot (numérotation `% R` par chapitre, prochain R054 ; ordre avec #1369 : la 98-5 d'abord ; issue de déploiement à ouvrir à la clôture, etc.). **Écarté avec preuve** : la réutilisation de `ui/select` à la place de `NativeSelect` (déclencheur-bouton et non `<select>`, donc `projects.spec.ts:55` casserait ; valeur chaîne, donc sentinelle pour `null`). **Reste à Guy** : Q1 (fenêtre, page ou panneau ; T5 en dépend), Q2. Une passe P2 est due (règle d'itération).
- 2026-12-10 — décision de Guy sur Q1 : panneau de page ; règle générale « plus de trois ou quatre données : un panneau plutôt qu'une fenêtre », qui remplace le seuil de D2. T1 (conteneur) à réécrire avant la prochaine passe de validation.
