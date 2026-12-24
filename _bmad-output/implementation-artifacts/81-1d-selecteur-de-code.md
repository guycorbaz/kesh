# Story 81-1d : Le sélecteur de code TVA

Status: done

<!-- Fiche écrite le 2026-12-05, en mode non interactif, sur la décision de conception 81-1c (§ 4, le sélecteur ; hors
     dépôt) et la conception arrêtée du même jour (liste des codes, note sur la TVA étrangère, addendum). Sœur de 81-1c,
     née de sa découpe par la règle de splitting préventif (C-0-10) : 81-1c porte le serveur, 81-1d le composant. Statut
     `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 81 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** :
`story/tva1-1d-selecteur-de-code`, partie de `epic/tva-1-codes` **après la fusion de 81-1c** (donc de 81-4b et 81-5b,
fusionnées avant 81-1c). **Issue** : refs #394. **Migration** : aucune.

**Dépend de** : **81-1c** (`GET /vat-codes?date=` et `atDate`, `jurisdiction`, noms clairs et descriptions du jeu
suisse, chiffres dérivés) ; 81-1b (écran des codes, dialogue) ; 81-2b (patron du chargeur daté `TauxALaDate`) ; 81-3
(`GET /vat-settings/status?date=`, méthode de l'année) ; **81-5b** (champ `AccountVatDefaultField`, que 81-1d fait rendre
le sélecteur). **Bloque** : 81-5a (la colonne « Code TVA » de l'écriture emploie le sélecteur), l'Epic 82 (fiches
d'écran 82-1b, 82-2b, 82-3c, 82-4b, 82-5b, adaptées par le coordinateur après la fusion de 81-1d).

**Modules touchés : deux** — `frontend`, `kesh-i18n` ; plus `docs/` (manuel `.tex`), qui ne compte pas (C-0-2). Aucun
changement serveur.

## Story

En tant qu'**utilisateur qui code ses écritures, ses comptes et ses codes TVA**,
je veux **un seul sélecteur de code TVA** qui me montre pour chaque code son nom clair, le taux et le chiffre du
formulaire **à la date de l'opération**, filtré selon le type de compte et la méthode de l'année, avec « Autres codes… »
et une recherche par nom ou par chiffre,
afin de **choisir le bon code sans connaître la numérotation de l'AFC**, partout de la même manière.

**Ce que cette story ne fait pas** : la colonne de code de la ligne d'écriture (81-5a l'écrit avec ce composant, § *Ce
que 81-5a devra reprendre*) ; aucun écran de l'Epic 82 ; aucun changement de l'API (81-1c a tout livré).

## Acceptance Criteria

**AC-1 — Les fonctions pures, testées d'abord.** `frontend/src/lib/features/vat-codes/vat-code-select.ts`, sans état ni
appel :

1. **`GENRES_PAR_TYPE_DE_COMPTE`** (C-1d-1) : `Revenue` → `sale`, `outside` ; `Expense` → `purchase`, `acquisition`,
   `correction` ; `Asset` → `purchase`, `acquisition` ; `Liability` → `outside` (les quatre valeurs d'`AccountType`,
   `accounts.types.ts:1`) ; sans type, aucun filtre.
2. **`optionsDuSelecteur(codes, { accountType, kind, method, jurisdiction, stored, value, exclude })`** rend
   `{ principales, autres }`, chacune **groupée par genre** (`{ kind, codes }[]`, en-tête `kindLabel`,
   `vat-codes-labels.ts`) *(validation P1, M-4)* :
   - `principales` = les codes **actifs**, de juridiction **`jurisdiction ?? 'CH'`** (`CH` hors de l'écran des codes ;
     celle du code édité sur l'écran des codes, sans quoi un code étranger de fixture n'aurait aucune principale ;
     *validation P3, L-4*), valides pour `method` (toutes méthodes si `method` est
     `null`), dont le genre passe le filtre : `[kind]` si `kind` est posé (genre du code édité, écran des codes), sinon
     `GENRES_PAR_TYPE_DE_COMPTE[accountType]`, sinon aucun filtre ; `autres` = les codes actifs valides pour la méthode
     hors de ce filtre, **et** les codes actifs valides pour la méthode d'une autre juridiction que celle des principales
     (C-1d-2) ;
   - `jurisdiction` (facultatif) : posé, les codes d'une **autre** juridiction ne sont offerts nulle part (écran des
     codes : une équivalence reste dans la juridiction du code édité, `CH` pour un code neuf ; angle mort de 81-1c,
     AC-13) *(validation P1, L-8)* ;
   - ordre : celui de la liste reçue (`GET /vat-codes` : genre dans l'ordre de déclaration, puis code), **jamais
     retrié** ici ; `kind` posé, le groupe de ce genre est le seul des principales, et **vient en tête de `autres`**
     s'il y reste des codes (possible seulement si `jurisdiction` est omis : posé, aucun code d'une autre juridiction n'est
     offert, et ce groupe n'a alors rien à y faire *(validation P4, L-3)*), les autres genres suivant dans l'ordre reçu (l'`ordre` de
     `candidates`, `VatCodeDialog.svelte:162-173`, devenu : son genre en principales, les autres genres sous « Autres
     codes… ») *(validation P2, L-3)* ;
   - un code non valide pour la méthode, ou inactif, n'est **jamais offert** ; `exclude` (un identifiant) est retiré des
     deux listes ;
   - **valeurs gardées** *(validation P1, M-1, M-3)* : `stored` est la valeur **enregistrée** (défaut du compte ouvert,
     cible d'équivalence relue, code de la ligne relue ; `null` à la création), `value` la valeur courante. Chacune, si
     elle n'est pas déjà offerte (inactive, hors méthode, autre juridiction), est ajoutée **en tête des principales**
     (groupe à part, sans en-tête de genre), marquée `inactive` (code désactivé) ou `horsMethode` (non valide pour la
     méthode) ; si elle est offerte, elle reste à sa place, principale ou autre. `stored` est tirée du compte ou de la
     ligne ouverts, **non de `value`** : sans quoi l'option d'un code inactif disparaîtrait au premier autre choix, sans
     retour possible (règle de 81-5b, `vat-default.ts:20-25`, que `vatDefaultOptions` tenait). `stored` égale à `value`
     ne donne **qu'une** entrée gardée *(validation P2, L-4)*. Le **prédicat d'état** d'un code (`inactive`,
     `horsMethode` pour `method`) est une fonction du module, `etatDuCode(code, method)`, lue par `optionsDuSelecteur`
     et par `texteDeValeur` : une seule source (AC-1.5) *(validation P2, M-1)*.
3. **`libelleOption(code, locale)`** — la date, le taux et le chiffre se lisent dans `code.atDate` (le paramètre
   `atDate` séparé, redondant, est retiré, comme dans `texteDeValeur` ; *validation P2, L-1*) — « nom clair, taux à la
   date (CODE · chiffre) », p. ex. « Impôt préalable
   — investissements et charges, 8,1 % (IPI · 405) » ; sans taux (code sans catégorie, ou aucun taux à la date) :
   « Exportation de biens (EXPORT · 220) » ; sans chiffre connu à la date : « Ventes au taux normal, 8,1 % (TVA) » ; un
   code d'une autre juridiction : « … (DE19 · DE) » — la juridiction à la place du chiffre, qui est celui du décompte
   suisse (C-1d-2). Le nom vient de `codeLabel` (`vat-codes-labels.ts:85`) ; le taux par une fonction
   `tauxCourt(rate, locale)` du module : le **nombre** seul, sans zéro final, séparateur décimal de la locale (« 8,1 » en
   `fr-CH`, « 8.1 » en `de-CH`) ; le signe « % » et l'espace qui le précède sont dans le **gabarit** de chaque locale
   (`Intl.NumberFormat('fr-CH', { style: 'percent' })` rend « 8,1% », sans espace, et exigerait une division par cent,
   donc un `number`) *(validation P3, L-6)* — `formatVatRate` (`features/products/product-helpers.ts:43`) rend « 8.10% »
   et ne convient pas (C-1d-6) ; `tauxCourt` formate la **chaîne décimale** reçue, sans `parseFloat` (`Intl.NumberFormat`
   v3 lit la chaîne, patron de `formatChfExact`, `features/bank-accounts/format.ts:370-379` ; limite d'un moteur sans v3,
   #1031, citée en `:355` ; note de `product-helpers.ts:9`) *(validation P1, L-6)* ; le gabarit par
   **un** message à arguments `vat-codes-select-option` (`$name`, `$rate`, `$code`, `$box`) et ses variantes
   `vat-codes-select-option-no-rate`, `-no-box`, `-no-rate-no-box`, `-foreign`, `-foreign-no-rate` (code étranger sans
   catégorie ou sans taux à la date, *validation P3, L-5*), chacune appelée par une clé **littérale**
   (un `switch`), jamais une clé fabriquée. **Code sans `atDate`** (liste lue sans date) : aucun taux, le chiffre **posé**
   (`formBox`) s'il existe — c'est celui que rend `atDate.formBox` pour un chiffre fixe —, sinon la variante sans chiffre
   *(validation P3, L-5)*. Toutes les clés neuves du module commencent par **`vat-codes-`** :
   `lint-i18n-ownership.js` n'admet, dans le dossier de feature à tiret `vat-codes`, que les clés qui commencent par son
   nom (`keyBelongsToFeature`, précédent écrit en tête de `shared/utils/vat-category-label.ts`) ; un préfixe
   `vat-code-select-` rougirait le gate *(validation P1, M-2)*.
4. **`filtrer(options, saisie)`** — par nom clair et description traduits (sans casse ni accents), par code, par chiffre
   (posé ou à la date) : « 405 » trouve `IPI`, `IPIRED`, `IPIHEB` ; « invest » les mêmes ; « ipi » les mêmes ; « 303 »
   trouve `TVA` à une date de 2024 et non à une date de 2023. **Règle de correspondance** *(validation P3, L-7)* : nom,
   description et code par **sous-chaîne** (après retrait de la casse et des accents, espaces de tête et de queue ôtés) ;
   chiffre par **début** du nombre écrit en décimal (« 40 » trouve 400 et 405, non 410 ; « 05 » ne trouve pas 405). Test : les
   deux règles, et une saisie faite d'espaces seuls qui ne filtre rien.
5. **`texteDeValeur({ value, provenance, accountDefault, codes, method })`** — le texte du champ fermé (le libellé lu dans
   `atDate` de chaque code de `codes`) *(validation P1, L-5 : le paramètre `atDates` retiré, sans objet)* : sans code,
   « Aucune » ; une valeur **proposée** (`provenance` = `account`) : « Selon compte : <libellé> » ; une valeur proposée
   par équivalence (`provenance` = `equivalence`) : « Selon compte, équivalent pour la méthode : <libellé> » ; une valeur
   **choisie** (`provenance` = `null`) égale à `accountDefault` : « <libellé> (défaut du compte) » ; sinon le libellé.
   **Marque d'état** *(validation P2, M-1)* : le texte du champ **fermé** porte, après le libellé, « (inactif) »
   (`vat-codes-inactive-mark`) ou « (hors méthode) » quand `etatDuCode(code de value, method)` le dit — le paramètre
   `method` s'ajoute à `texteDeValeur` — : c'est ce qui fait que l'**ancien défaut désactivé d'un compte** se voit à la
   fermeture (point absorbé de 81-5b, L-4 ; le dialogue actuel le montre déjà, `VatCodeDialog.test.ts:204`, option
   « inactif »), et non seulement dans la liste ouverte. Avec « (défaut du compte) », la marque se place avant :
   « <libellé> (inactif) (défaut du compte) ».
   La valeur liée reste **toujours l'identifiant réel** du code (ou `null`) : c'est lui qui part à l'enregistrement.
   **Valeur absente de `codes`** (liste périmée) *(validation P3, L-8)* : le texte est l'identifiant seul, « #<id> »
   (aucune clé, un nombre n'étant pas un libellé), sans marque d'état ni préfixe de provenance (« Selon compte : » ne se
   dit pas d'un code qu'on ne peut pas lire) *(validation P4, L-5)*, et la valeur n'est ni changée ni retirée ; test.

Tests Vitest d'abord (`vat-code-select.test.ts`) : chaque type × chaque méthode ; `kind` posé (son genre seul en
principales, son groupe en tête) ; groupes par genre dans l'ordre reçu ; « Autres codes » ; valeur enregistrée
inactive, hors méthode, exclue — **gardée après le choix d'un autre code** (`stored` ≠ `value`) ; valeur courante
offerte parmi les autres (reste sous « Autres codes ») ; code `DE` de fixture sous « Autres codes » avec son libellé,
et absent sous `jurisdiction: 'CH'`, en principales sous `jurisdiction: 'DE'` (L-4) ; libellé étranger sans taux, libellé
d'un code sans `atDate` (L-5) ; libellés avec et sans
taux, sans chiffre ; formes de recherche (nom, sans accent, code, chiffre posé, chiffre à la date) ; les cinq textes de
valeur, et leurs marques « (inactif) » et « (hors méthode) » (M-1). **Le double d'`i18nMsg` de ces tests substitue les
arguments** (`{ $name }`… par `args`) et sert les gabarits français : le modèle de `vat-codes-labels.test.ts` ignore
`args` et ne vérifierait aucun libellé à arguments ; `locale` se passe en paramètre (`i18nLocale()` n'est pas dans le
double) *(validation P2, L-7)*.

**AC-2 — Le chargeur daté `CodesALaDate`.** `frontend/src/lib/features/vat-codes/vat-codes-at-date.svelte.ts`, patron de
`TauxALaDate` (`features/vat-rates/vat-rates-at-date.svelte.ts:44-100` : un seul site d'appel, compteur de séquence
`#seq`, réponse périmée ignorée, liste affichée gardée sur échec, `charger(date)` seulement pour une date stockable,
`chargerParDefaut()`) ; il appelle `listVatCodes({ date, includeInactive: true })`
(`vat-codes.api.ts:26`, qui gagne le paramètre `date` facultatif sans changer ses appelants actuels — **sauf si 81-1c l'a
déjà ajouté**, son AC-13 lisant `GET /vat-codes?date=` : T0 le relit, et l'on reprend sa forme) et rend la liste avec
`atDate`. **Écart au patron, voulu** *(validation P1, L-3)* : `chargerParDefaut()` de `TauxALaDate` charge la liste
**sans** date (`#lancer(undefined)`, `:82`) ; celui de `CodesALaDate` charge à la date du jour de Zurich
(`todayInZurich`, `shared/utils/local-date.ts:37`), sans quoi aucun `atDate` ni taux dans le libellé. « Un seul appel par
date » : `listVatCodes` n'a pas le cache du store des taux, si bien qu'un `charger(date)` à la date de la liste chargée
ne relance rien. **`recharger()`** *(validation P3, M-1 ; revue de code P1, L-2 : la date en vol d'abord)* : relance le
chargement **à la date demandée en dernier** (celle du chargement en vol, sinon **celle de la liste affichée**, sinon la
date de Zurich si aucune liste n'est reçue), par le même site d'appel (`#lancer`, séquence comprise), même si
cette date est déjà chargée — c'est le seul moyen de relire la liste après un enregistrement (AC-4), `charger(date)` et
`chargerParDefaut()` ne relançant rien sur une liste reçue. **État** : `etat` (`loading` / `error` / `loaded`) et
`dernierEchec`, comme `TauxALaDate`. Le changement
de date ne change **jamais** la valeur choisie. Tests : réponse périmée ignorée, échec qui garde la liste, date non
stockable ignorée, un seul appel par date, `chargerParDefaut` à la date de Zurich (horloge épinglée,
`pin-clock.test-helper.ts`), `recharger()` qui relance à la date affichée et dont l'échec garde la liste
(`dernierEchec`).

**AC-3 — Le composant unique `VatCodeSelect.svelte`.** `frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`, un
**combobox** clavier (flèches, Entrée, Échap, Tab) au patron d'`AccountAutocomplete.svelte`
(`features/journal-entries/`) ; ses classes d'option (`CLASSE_LISTE`, `CLASSE_DESIGNEE`, `CLASSE_SURVOL`,
`account-autocomplete-classes.ts`) sont **importées, non recopiées** (une seule source, lue par la garde de contrastes
`account-autocomplete-classes.test.ts`) *(validation P1, L-11)* (C-1d-3). Propriétés : `value` (`$bindable`,
`number | null`), `stored` (`number | null`, la valeur enregistrée, AC-1.2), `codes` (liste du chargeur, avec `atDate`),
`accountType` (`AccountType | null`), `kind` (`VatCodeKind | null`, genre préféré, écran des codes), `method`
(`VatMethod | null`), `jurisdiction` (`string | null`), `provenance` (`'account' | 'equivalence' | null`),
`accountDefault` (`number | null`), `exclude` (`number | null`), `disabled`, `hint` (phrase sous le champ désactivé,
`aria-describedby`), `idPrefix`, `label`, `onchoose` (appelé quand l'utilisateur choisit une option ou « Aucune »).
Rendu : l'entrée « Aucune » en tête, les principales (valeurs gardées puis groupes par genre, chaque en-tête de genre
non désignable), puis une entrée **« Autres codes… »** qui déplie les autres, groupées de même (repliées par défaut,
dépliées d'office si la recherche ne trouve qu'elles, ou si la valeur courante en est une) ; la recherche se fait **dans
le champ même**, comme `AccountAutocomplete` (aucun second champ ; son nom accessible est `label`) et filtre les deux
listes (AC-1.4) ; « Aucun code ne correspond » sans résultat (région `role="status"`, patron 36-1) ; les marques
« (inactif) », « (hors méthode) ». Le libellé se recalcule quand `codes` (donc la date) change.

**Clavier et accessibilité** *(validation P1, M-7 : ce que `AccountAutocomplete` a déjà payé, 35-7 et 36-1 — pour le
clavier ; **les attributs ARIA ci-dessous sont neufs** : `AccountAutocomplete` ne porte ni `role="combobox"`, ni
`aria-controls`, ni `aria-activedescendant` (`AccountAutocomplete.svelte:528-545`, `:614-631`) et n'est pas à recopier
sur ce point ; il n'est pas modifié ici, l'écart est inscrit à la liste des issues à ouvrir de l'epic, n° 24, que
l'orchestrateur ouvre — l'agent n'ouvre aucune issue —, « on trace toujours »)* *(validation P2, L-2 ; validation P3,
L-11)* :
`role="combobox"`, `aria-expanded`, `aria-controls` vers la `role="listbox"` (`id` `{idPrefix}-vat-code-listbox`), `aria-activedescendant` sur l'option
désignée (chaque option a un `id` **dérivé d'`idPrefix`** — `{idPrefix}-vat-code-opt-<id>` pour un code, `…-opt-none` pour
« Aucune », `…-opt-others` pour « Autres codes… » *(validation P4, L-2)* —, unique sur la page : un
dialogue des codes porte jusqu'à deux sélecteurs, une écriture de 81-5a un par ligne ; *validation P3, L-9*) ;
**libellé visible** *(validation P3, L-9)* : le composant n'en rend pas, `label` devient l'`aria-label` du champ ; l'appelant
garde son texte visible **hors d'un élément `<label>` qui envelopperait le combobox** — le `<label class="grid gap-1">` du
dialogue (`VatCodeDialog.svelte:426`) devient un conteneur neutre : un clic sur une option, descendant non interactif d'un
`<label>`, serait renvoyé au champ (activation du libellé) ; les options choisissables (« Aucune », codes, valeurs gardées) sont des
`role="option"` ; les genres sont des `role="group"` à `aria-label` (= `kindLabel`) **qui enveloppent leurs options** — un `group` n'est pas
un en-tête posé à côté d'options, un enfant de `listbox` qui n'est ni option ni groupe d'options étant invalide en ARIA —
(le titre n'est jamais désignable) *(validation P4, L-2)* ; « Autres codes… »
est une entrée désignable, **`role="option"` sans `aria-expanded`** (cet attribut n'est pas celui d'une option) : son
état se dit par son **texte**, « Autres codes… » replié, « Masquer les autres codes » déplié (`vat-codes-select-others`,
`vat-codes-select-others-hide`) ; elle **déplie sans choisir** (*Entrée* ou clic la déplie et désigne le premier code
déplié, n'appelle pas `onchoose`, ne change pas `value` ; sur « Masquer… », elle replie et reste désignée).
**Échap dans un dialogue** *(validation P2, M-2)* : les deux emplois de l'epic (AC-4, AC-5) sont dans un dialogue, et
*Échap* y ferme le dialogue et perd la saisie. Liste **ouverte** : *Échap* la ferme et **consomme** l'événement
(`preventDefault` et `stopPropagation`), le dialogue reste ; liste **fermée** : l'événement passe, le dialogue se ferme
comme avant. Test du banc **dans le composant de dialogue de l'application** (le même que `VatCodeDialog`), les deux cas. *Flèche bas* depuis le champ fermé ouvre la liste et désigne la **première** option
(non la deuxième, 36-1) ; *Entrée* ne choisit **que l'option désignée** — sans option désignée, rien n'est choisi et la
liste reste ou se rouvre (36-1, #1095, #1165 : jamais le premier code d'office) ; *Échap* ferme et rend le texte de la
valeur ; *Tab* quitte sans choisir. **Champ strict** : une saisie de recherche abandonnée (champ vidé ou texte quelconque
puis sortie) **ne change pas `value`** et réaffiche `texteDeValeur` (35-7) ; seul le choix de « Aucune » donne `null`.
Survol à la souris ≠ désignation (`CLASSE_SURVOL`).

**Identifiant du champ** *(validation P4, L-1)* : l'`id` du champ est `{idPrefix}-vat-code` (égal à son `data-testid`), si bien
qu'un `<label for>` **non enveloppant** le vise (le champ du code par défaut d'un compte, AC-5). **Liste en place** *(validation P4, L-4)* : la
liste s'affiche à la suite du champ (positionnée sous lui), **jamais dans un portail** hors du dialogue — le piège de focus du
dialogue et son *Échap* (M-2) ne verraient plus la liste, et le corps du dialogue des codes défile (`overflow-y-auto`, `VatCodeDialog.svelte:324`) : une liste en position absolue y agrandit la zone défilante au lieu d'être coupée, ce que le test de souris dans le dialogue vérifie.

`data-testid` : `{idPrefix}-vat-code` (champ), `{idPrefix}-vat-code-option-{code}` (option), `{idPrefix}-vat-code-none`,
`{idPrefix}-vat-code-others` (« Autres codes… »), `{idPrefix}-vat-code-hint`. Tests (banc `VatCodeSelectHarness.svelte`
qui lie `value`) : ouverture, choix au clavier et à la souris, `onchoose`, « Aucune », « Autres codes… » déplié (sans
choix ni `onchoose`, replié par « Masquer… »), en-tête de genre non désignable, *Entrée* sans option désignée sans effet,
*Flèche bas* sur la première option, recherche abandonnée qui garde `value`, *Échap* (liste ouverte et fermée, **dans le
dialogue de l'application**, M-2), **choix d'une option à la souris dans ce même dialogue** (le `<label>` enveloppant ôté,
L-9 de la P3 ; liste en place, P4 L-4), « Aucune » offerte tant que la recherche est vide et retirée dès qu'une saisie filtre
(elle ne correspond à aucun nom) *(validation P2, L-8)*, recherche, libellé recalculé à un changement de
`codes`, valeur inchangée, valeur enregistrée inactive gardée après un autre choix, `disabled` et `hint`, attributs ARIA.

**AC-4 — Le sélecteur sur l'écran des codes.** Les `<select>` d'équivalence du dialogue (un par méthode que le code ne
couvre pas ; `VatCodeDialog.svelte:428-448`, dans le `fieldset` `:416-451`) emploient `VatCodeSelect` : `method` = la
méthode de l'équivalence, sans type de compte, `kind` = le genre choisi du code édité (`fKind` ; `null` tant qu'il est
vide), `jurisdiction` = celle du code édité (`CH` pour un code neuf), « Aucune » pour l'absence d'équivalent, `exclude` =
le code édité, `stored` = la cible relue (`code.equivalences`, `:110`), `value` = `fEq[m]`. Les fonctions `candidates`
(`:162`), `cibleHorsCandidats` (`:176`) et `optionText` (`:183`) disparaissent (DRY : `optionsDuSelecteur`). **Liste** : celle
que la page passe déjà au dialogue (`codes`, `routes/(app)/settings/vat-codes/+page.svelte:85`), que 81-1c lit à la date du
jour de Zurich pour son chiffre déduit (son AC-13) — **aucun second chargement** dans le dialogue *(validation P1, L-2)* ;
si T0 constate que la page de 81-1c ne la lit pas avec `?date=`, elle passe par `CodesALaDate.chargerParDefaut()` et la
relit après chaque enregistrement par `CodesALaDate.recharger()` (AC-2), comme `load()` aujourd'hui
(`routes/(app)/settings/vat-codes/+page.svelte:85`) *(validation P3, M-1)*. Les `data-testid` changent : le champ devient
`vat-codes-equivalence-{m}-vat-code` (`idPrefix` = `vat-codes-equivalence-{m}`) *(validation P1, L-1)* ; suivent
`VatCodeDialog.test.ts` (`:204`, `:217`, `:227`, détaillés plus bas), `vat-codes-page.test.ts` (qui ne lit aucun testid d'équivalence : rien à y changer) et
l'E2E existant `frontend/tests/e2e/vat-codes.spec.ts:136` (`selectOption` sur `vat-codes-equivalence-flat_rate`, à
remplacer par le choix d'une option du sélecteur : la cible, `220` aujourd'hui et `EXPORT` après la réécriture de 81-1c
(AC-18), est de genre **`sale`** comme le code `X1` (`crates/kesh-core/src/accounting/vat_codes.rs:396`,
`c("220", …, K::Sale, …)` ; ligne 8 du jeu de 81-1c) : elle est **parmi les principales**, sans dépliage) *(validation P2,
L-5 ; corrigé en validation P3, L-2 : la P2 la disait de genre `outside`, sous « Autres codes… »)*. **Tests existants à réécrire, un par un**
*(validation P2, M-3)* : `VatCodeDialog.test.ts:204` (lit `select.value` et `selectedOptions[0]` : le texte du champ fermé
porte « (inactif) », M-1), `:217` (lit `.options` : les `data-testid` d'option du sélecteur, la liste ouverte) et **`:227`**
— `expect(champ('vat-codes-equivalence-flat_rate')).toBeNull()`, qui n'est **pas** une lecture de `HTMLSelectElement` et
**resterait vert, à vide**, le `data-testid` ayant changé (le sélecteur resterait affiché sans que rien ne le dise) : il
passe à `vat-codes-equivalence-flat_rate-vat-code`, et chaque **assertion négative** (`toBeNull`, `toHaveCount(0)`,
`not.toBeVisible`) portant sur un `data-testid` renommé par AC-4 ou AC-5 se **greppe et se rejoue contre le nouveau**
(muet par construction sinon, § *Un gate laisse la base piégée*, test muet de la 16-1a) ; une preuve positive voisine
(le sélecteur existe avant l'action) la double.

**AC-5 — Le sélecteur au code par défaut d'un compte (reprise de 81-5b).** `AccountVatDefaultField.svelte` (81-5b) garde
son rôle (affichage par `vatDefaultShown`, désactivation et vidage quand le rôle choisi est un rôle de TVA, phrase du champ
désactivé) mais **rend `VatCodeSelect`** au lieu du `<select>` natif : `accountType` = type du compte du dialogue, `method`
= `null` (le défaut d'un compte n'est pas daté, C-5-25 de 81-5b), `stored` = le défaut du compte ouvert (la propriété
`current` du champ de 81-5b, `null` à la création, `+page.svelte:884` et `:998` sur la branche de 81-5b), `provenance` et
`accountDefault` = `null` (le champ **est** le défaut du compte : ni « Selon compte » ni « (défaut du compte) »)
*(validation P1, L-5)*, liste de `CodesALaDate` à la date du jour (`chargerParDefaut()`), **instanciée une fois par la page des comptes et passée
au champ** (`codes`) — jamais dans le champ, qui n'est rendu qu'une fois la liste chargée (`vatDefaultShown`) : un chargeur
logé dans le champ ne se lancerait jamais *(validation P2, L-6)* —, « Aucune » au lieu de *Aucun*,
`disabled` et `hint`. Sa valeur passe de chaîne (`''` / identifiant en texte) à `number | null` ;
`vatDefaultFieldForCreate` et `vatDefaultFieldForUpdate` (`features/accounts/vat-default.ts`) suivent ;
`vatDefaultOptions(codes, current)` disparaît (la valeur enregistrée inactive est tenue par le sélecteur, `stored`,
AC-1.2) avec ses tests. **L'état de chargement** *(validation P1, M-5)* : `vatDefaultShown` (`vat-default.ts:50`) lit une
`Lecture<readonly VatCodeResponse[]>` (`pending` / `loaded` / `failed`) et ne montre le champ qu'une liste **chargée**
(C-5-8 de 81-5b : liste en vol ou en échec, jamais, sans quoi un `null` pourrait partir) ; la page en dérive la `Lecture`
depuis le chargeur par une fonction pure unique, testée, de `vat-default.ts` — `loading` → `pending`, `error` →
`failed`, `loaded` → `{ etat: 'loaded', value: <liste du chargeur> }` (le champ de `Lecture` est `value`,
`vat-default.ts:18` ; *validation P3, L-3*) (un rechargement en échec sous une liste affichée, `dernierEchec`, garde
`loaded`) — au lieu de son `vatCodesLoad` (`+page.svelte:205-217` sur la branche de 81-5b), et `vatDefaultShown` ne change
pas. Le chargeur ne se lance que là où se lance aujourd'hui `loadVatCodes()` : dans l'effet gardé par
`authState.isAuthenticated && canModify()` (`+page.svelte:646-650` sur la branche de 81-5b) *(validation P3, L-10)*.
Tests : la correspondance des trois états ; champ masqué tant que le chargeur est en `loading` ou en `error`. Les `data-testid` `{idPrefix}-dialog-vat-default` et `-hint` deviennent `{idPrefix}-dialog-vat-default-vat-code`
et `-vat-code-hint` (`idPrefix` = `{account-create|account-edit}-dialog-vat-default`), et `AccountVatDefaultField.test.ts`,
`accounts-page.test.ts` et `frontend/tests/e2e/account-vat-default-reports.spec.ts` suivent ; les **assertions
négatives** de `accounts-page.test.ts` sur l'ancien `data-testid` (`:644`, `:655`, `:661`, `:729` sur la branche de 81-5b,
`queryByTestId(…-dialog-vat-default)).toBeNull()`) passent au nouveau, règle de l'AC-4 *(validation P3, L-10)*. Le `<label for="{idPrefix}-vat-default">` visible du champ (non enveloppant) vise désormais l'`id` du
sélecteur, `{idPrefix}-vat-default-vat-code` (AC-3), faute de quoi il pointerait un identifiant disparu *(validation P4, L-1)*. La clé
`accounts-vat-default-none` est retirée des quatre catalogues si plus rien ne la lit.

**AC-6 — Textes, quatre locales.** Les messages neufs, **tous préfixés `vat-codes-`** (AC-1.3, M-2) — gabarits d'option
(six messages : `vat-codes-select-option` et ses cinq variantes, le signe « % » et son espace dans chaque gabarit à taux, selon la
locale ; *validation P3, L-5, L-6*), « Aucune » (`vat-codes-select-none`), « Selon compte : … », « Selon
compte, équivalent pour la méthode : … », « (défaut du compte) », « Autres codes… » et « Masquer les autres codes » (`vat-codes-select-others`, `-others-hide`), « (hors méthode) »,
« Aucun code ne correspond », en-tête accessible des groupes si `kindLabel` n'y suffit pas, texte d'aide (`placeholder`) du champ de
recherche — dans `fr-CH`, `de-CH`, `it-CH`, `en-CH` ; **codes non traduits** ; noms clairs et descriptions lus des clés de
81-1c. **Réemplois** *(validation P1, L-4)* : « (inactif) » est la clé existante `vat-codes-inactive-mark` (lue
aujourd'hui par `VatCodeDialog.svelte:445`), non une clé neuve ; `vat-codes-equivalence-none` (« Aucune »), que plus rien ne
lit une fois le dialogue passé au sélecteur, est retirée des quatre catalogues (comme `accounts-vat-default-none`, AC-5).
Gardes : `sitesTotal` de `i18n-keys.test.ts` **recompté**, `npm run lint-i18n-ownership`, garde des libellés en dur,
`i18n-entrees-a-variables.test.ts` (gabarits à arguments).

**AC-7 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (section *Codes TVA*) : le sélecteur
— filtre par type de compte et par méthode, « Autres codes… », recherche par nom ou par chiffre, libellé « nom, taux
(CODE · chiffre) » qui suit la date — ; `plan-comptable.tex` (code TVA par défaut d'un compte, tel que 81-5b l'a écrit) :
le même sélecteur ; **les phrases du manuel que le sélecteur change** *(validation P2, L-9)* : `plan-comptable.tex:36`
(branche de 81-5b : « *Aucun*, ou le code TVA… » devient « *Aucune*… ») et le paragraphe des équivalences de
`rapports-comptables.tex` (`:608-611` : la cible désactivée depuis reste « marquée « (inactif) » », désormais dans le
champ fermé, et la recherche). Garde G1 verte ; aucun PDF commité.

**AC-8 — E2E et captures.** `frontend/tests/e2e/vat-codes.spec.ts` : dans le dialogue d'un **code neuf** de genre
`purchase` dont la seule méthode est `net_tax_rate` (le sélecteur `effective` s'affiche alors ; `IPI*` sont des codes de
la méthode effective seule, si bien qu'aucun code du jeu, tous `EFF` ou `TOUTES`, n'offrirait d'équivalence où les
chercher) *(validation P1, M-8)* — le code neuf se remplit comme le veut `VAT_CODE_RULES` : chiffre 405, catégorie
exigée, méthode `effective` décochée et `net_tax_rate` cochée (la méthode par défaut d'un code neuf est `effective`,
`VatCodeDialog.svelte:118`) *(validation P2, L-5)* —, recherche « 405 » dans le sélecteur d'`idPrefix` `vat-codes-equivalence-effective` (champ
`vat-codes-equivalence-effective-vat-code`, AC-4 ; *validation P3, L-1*) → les trois
`IPI*` et eux seuls ; avec un genre `sale`, les mêmes `IPI*` sous « Autres codes… » déplié d'office ; plus l'adaptation de
`:136` (AC-4). `account-vat-default-reports.spec.ts` (81-5b) : le
défaut d'un compte de charge choisi par le sélecteur (principales = impôt préalable, acquisitions, corrections). Captures
(thème clair, hors dépôt) : sélecteur ouvert, « Autres codes… » déplié, recherche par chiffre, champ du code par défaut
d'un compte, champ désactivé d'un compte de TVA.

## Tasks / Subtasks

- [ ] **T0 — Relecture** après la fusion de 81-1c : `atDate` et `jurisdiction` dans `vat-codes.types.ts` (81-1c les
  ajoute-t-elle au type ? sinon ici) ; le format du taux dans les autres écrans (`tauxCourt`, C-1d-6) ; `AccountAutocomplete.svelte` ; `AccountVatDefaultField.svelte` et
  `vat-default.ts` tels que 81-5b les a fusionnés (revue de code comprise) ; les tests et l'E2E de 81-5b qui lisent les
  `data-testid` ; `listVatCodes` et la page des codes tels que 81-1c les laisse (paramètre `date`, lecture à la date du
  jour, AC-2 et AC-4) ; écarts au Change Log, ligne lue citée.
- [ ] **T1 — Fonctions pures** (AC-1), tests d'abord.
- [ ] **T2 — Chargeur** (AC-2), tests d'abord.
- [ ] **T3 — Composant et banc** (AC-3), tests d'abord.
- [ ] **T4 — Écran des codes** (AC-4) ; **T5 — champ du code par défaut** (AC-5).
- [ ] **T6 — i18n** (AC-6) ; **T7 — Manuel** (AC-7) ; **T8 — E2E et captures** (AC-8).
- [ ] **T9 — Gates** au dernier commit de code : `front.sh` ; **nextest complète** (consignes de l'epic : gate du dernier
  commit de code) — aucun code Rust ne change, mais les catalogues de `kesh-i18n` sont lus par des tests Rust hors de
  tout ciblage simple : parité des locales (`crates/kesh-i18n/src/loader.rs:854`), `textes_coherents.rs`,
  `vat_codes_libelles.rs`, `audit_label_registry.rs`, `errors.rs` et d'autres *(validation P1, M-6)* ; entre deux
  passes, gate ciblé `binary(textes_coherents)`, `binary(vat_codes_libelles)` et `cargo test -p kesh-i18n` ; E2E partiel
  (`vat-codes.spec.ts`, `account-vat-default-reports.spec.ts`).

## Dev Notes

### État actuel (lu le 2026-12-05, à relire à T0)

- `vat-codes.api.ts:26` `listVatCodes()` (toujours `?includeInactive=true`) ; `vat-codes-labels.ts:85` `codeLabel` (81-1c y
  ajoute `codeDescription`) ; `VatCodeDialog.svelte:416-451` (`fieldset` des équivalences ; `<select>` natifs `:428-448`,
  `vat-codes-equivalence-{m}` ; `candidates` `:162`, groupé par genre, celui du code édité en tête ; `cibleHorsCandidats`
  `:176` ; marque `vat-codes-inactive-mark` `:445`) *(validation P1, L-10)*.
- `features/vat-rates/vat-rates-at-date.svelte.ts:44-100` (`TauxALaDate`, `#seq`, `charger`, `chargerParDefaut`).
- `features/journal-entries/AccountAutocomplete.svelte`, `account-autocomplete-classes.ts` (combobox de référence).
- 81-5b (branche `story/tva1-5b-ligne-codee-comptes-rapports`, tête `884e0ecb8`, statut `review`, revue de code en
  cours ; l'E2E a été repris par `f7022ad7e` après `f7e566cf8`, cité par la première rédaction) *(validation P1, L-7)* :
  `features/accounts/AccountVatDefaultField.svelte` (`<select>` natif, *Aucun*, `vatDefaultOptions`, effet qui vide la
  valeur sous un rôle de TVA), `features/accounts/vat-default.ts` (`vatDefaultOptions` `:26`, `vatDefaultShown` `:50`,
  `vatDefaultFieldForCreate` `:67`, `vatDefaultFieldForUpdate` `:77`), `routes/(app)/accounts/+page.svelte:881` et `:995`
  (deux emplois, création et modification), `features/vat-codes/vat-code-visibility.ts` (`showVatCodeField`).

### Ce que 81-1d change dans 81-5b

Les fichiers ci-dessus, **après leur fusion** (81-5b est fusionnée avant 81-1c, C-0-10) : le champ rend `VatCodeSelect`,
sa valeur devient numérique, `vatDefaultOptions` disparaît, les `data-testid` changent (AC-5), et les tests unitaires,
de page et l'E2E de 81-5b suivent. Rien ne change dans ce que 81-5b envoie au serveur (`defaultVatCodeId` absent, `null`
ou un identifiant), ni dans la règle d'affichage du champ (`vatDefaultShown`), ni dans `kesh-report`. La fiche de 81-5b
n'est pas modifiée (elle n'est pas sur la branche de l'epic) ; son Change Log se lit avec celui-ci.

**Le code inactif posé, marqué** *(validation P1, L-7)* : la revue P1 de 81-5b (L-4) a relevé qu'un code désactivé posé
comme défaut d'un compte s'affiche sans marque « (inactif) », et l'a laissé « à reprendre par le sélecteur de 81-1d si
possible » (liste des issues à ouvrir de l'epic, n° 20). Le sélecteur le fait (`stored` marqué `inactive`, AC-1.2,
AC-3) : 81-1d **absorbe** ce point ; si l'issue a été ouverte entre-temps, son numéro va au Change Log (`refs`), et elle se
ferme par la PR de l'epic.

### Ce que 81-5a devra reprendre

La fiche de 81-5a (branche `story/tva1-5a-ligne-codee-formulaire`), validée avant cette décision, devra, après la fusion de
81-1d (sa reprise est à l'orchestrateur) :

- **AC-1** (colonne « Code TVA ») : sa cellule de code rend `VatCodeSelect` (`idPrefix` par ligne), `accountType` = type du
  compte de la ligne, `method` = `setting.method` du statut de la date (81-3 ; `null` si la société n'est pas assujettie),
  `codes` = la liste de **`CodesALaDate`** chargée à la date de l'écriture, au lieu de `listVatCodes()` sans date ; la
  règle d'affichage de la colonne (`showVatCodeField`) ne change pas.
- **AC-2** (réglage et taux à la date) : le rebond de date recharge `CodesALaDate` en plus du statut ; le taux affiché par
  ligne se lit dans `atDate` du code, non par un second chargeur de taux.
- **AC-3** (proposition) : `value` = `vatCodeId` de la ligne ; `provenance` = la `source` rendue par
  `GET /vat-codes/proposal` **tant que la ligne n'est pas choisie** ; les textes « proposé par le compte » / « équivalent
  pour la méthode » de son AC-3 deviennent ceux du sélecteur (« Selon compte : … »), à ne pas dupliquer ; `onchoose` marque
  la ligne « choisie » ; à la relecture, `accountDefault` = le défaut du compte de la ligne, pour « (défaut du compte) »,
  et `stored` = le code relu de la ligne (gardé, marqué s'il est devenu inactif ou hors méthode, AC-1.2).
- **AC-8** (refus sous la ligne) : le onzième refus `VAT_TAX_LINE_JURISDICTION_MISMATCH` (81-1c) a son message, au même
  titre que les dix de 81-4b.
- **AC-11** (i18n) : ne recrée aucun des messages du sélecteur.
- **AC-13** (tests et E2E) : les `data-testid` de la cellule sont ceux du sélecteur.

### Epic 82

Mêmes propriétés ; le coordinateur adapte les cinq fiches d'écran (82-1b, 82-2b, 82-3c, 82-4b, 82-5b) après la fusion de
81-1d (C-0-8).

### Pièges

- **La valeur n'est jamais le texte affiché** : « Selon compte : … » et « (défaut du compte) » sont de l'affichage ; un test
  vérifie que la valeur liée reste l'identifiant.
- **Un changement de date ne change pas le choix** (AC-2) : seul le libellé se recalcule.
- **Le taux vient du serveur** (`atDate`), jamais d'un calcul côté écran : un seul site de vérité (C-1d-4).
- Un `$effect` qui charge à la date ne lit que la date (patron de `TauxALaDate`, sa note `:24-26`).

### Notes de version

- **Ajouté** — Un sélecteur de code TVA : nom clair, taux et chiffre du formulaire à la date, filtré selon le type de
  compte et la méthode de l'année, « Autres codes… », recherche par nom ou par chiffre ; il sert aux équivalences des codes
  et au code TVA par défaut d'un compte.

### Références

- Décision de conception 81-1c § 4 ; liste arrêtée des codes suisses ; fiches 81-1b (dialogue), 81-1c (AC-12, AC-13),
  81-2b (chargeur daté), 81-3 (statut), 81-5b (AC-1, AC-5), 81-5a (AC-1 à AC-3, AC-8).

## Questions produit

- **Q-1d-1** *(ex Q-1c-4)* — Un compte de passif doit-il proposer les codes hors champ en tête ? *Proposition* : oui, le
  reste sous « Autres codes… ».
- **Q-1d-2** — Le code par défaut d'un compte : filtrer par la méthode de l'année en cours plutôt que par aucune ?
  *Proposition* : aucune (le défaut n'est pas daté, C-5-25), le serveur proposant l'équivalent à la saisie.

## Dev Agent Record

### Agent Model Used

L'agent de développement de l'epic (mode non interactif, `bmad-dev-story`).

### Debug Log References

Journaux hors dépôt, sous le dossier des gates de l'epic : `tva11d/i18n-cible.log`, `tva11d/e2e-1/`,
`tva11d/final/` (gate frontend), `tva11d/final.log` (nextest complète), `tva11d/e2e-final/`. Captures (thème
clair) sous `81-1d/captures/` du même dossier.

### Completion Notes List

**Étape 0 — relecture au code (lignes lues)** :

- `vat-codes.types.ts` : 81-1c a ajouté au type `jurisdiction?: string` et `atDate?: VatCodeAtDate`
  (`{ date, rate: string | null, formBox: number | null }`) — rien à ajouter ici.
- `vat-codes.api.ts:29` : `listVatCodes(date?: string)` (paramètre **positionnel**, `?includeInactive=true&date=`),
  forme de 81-1c reprise telle quelle par `CodesALaDate` (AC-2), au lieu du `{ date, includeInactive }` de la fiche.
- `routes/(app)/settings/vat-codes/+page.svelte:88` : `codes = await listVatCodes(todayInZurich())` — la page lit
  déjà la liste à la date du jour de Zurich et la relit à chaque `load()` : le repli de l'AC-4 (`CodesALaDate`) est
  sans objet, le dialogue reçoit cette liste (aucun second chargement).
- `vat-codes-labels.ts:85` `codeLabel`, `:104` `codeDescription` (81-1c) : employés par le libellé et la recherche.
- `AccountVatDefaultField.svelte` et `vat-default.ts` de 81-5b (dans l'arbre) : `<select>` natif, *Aucun*,
  `vatDefaultOptions`, `data-testid` `{idPrefix}-dialog-vat-default`, `<label for="{idPrefix}-vat-default">` ;
  page des comptes : `loadVatCodes()` dans l'effet gardé par `canModify()`, `listVatCodes()` sans date.
- `AccountAutocomplete.svelte` : classes importées d'`account-autocomplete-classes.ts`, désignation par
  `highlightIndex`, *Entrée* qui ne choisit que l'option désignée, région `role="status"` toujours présente.
- Tests et E2E de 81-5b lisant les `data-testid` : `accounts-page.test.ts` (`:579` à `:731` d'avant), E2E
  `account-vat-default-reports.spec.ts:168, 194, 280, 287`, `vat-codes.spec.ts:176`.
- `format.ts:377` `formatChfExact` (patron de `tauxCourt`) ; `Intl` sous Node : « 8,1 » `fr-CH`, « 8.1 » `de-CH`
  **et `it-CH`** (CLDR : le point en `it-CH`, que la fiche ne disait pas).

**Ce qui est livré** : AC-1 à AC-8. Fonctions pures `vat-code-select.ts` (+ `libelleMarque`, l'option et ses
marques) ; chargeur `CodesALaDate` (avec `recharger()`) ; composant `VatCodeSelect.svelte` et son banc ; dialogue
des codes (fonctions `candidates`, `cibleHorsCandidats`, `optionText`, `onEqChange` retirées) ; champ du code par
défaut d'un compte (`vatDefaultOptions` retirée, `lectureDesCodes` ajoutée, valeur `number | null`) ; quinze clés
`vat-codes-select-*` en quatre locales, `vat-codes-equivalence-none` et `accounts-vat-default-none` retirées ;
manuel FR ; E2E. Point de la revue P1 de 81-5b (L-4, n° 20 de la liste des issues de l'epic) **absorbé** : le
défaut inactif d'un compte est marqué « (inactif) » au champ fermé et dans la liste.

**Écarts à la fiche** :

1. `texteDeValeur` reçoit aussi `locale` (C-1d-16).
2. `id` du champ du code par défaut : `account-{create|edit}-dialog-vat-default-vat-code` (= `data-testid`, règle de
   l'AC-3), non `{idPrefix}-vat-default-vat-code` (C-1d-17) ; le `<label for>` le vise.
3. Groupes `{ kind, options }` au lieu de `{ kind, codes }` (C-1d-18).
4. `listVatCodes(date)` positionnel (forme de 81-1c), non `{ date, includeInactive }`.
5. Une recherche désigne son premier code trouvé (C-1d-15, patron 36-1) ; la liste s'ouvre au clic et au clavier,
   non au focus (C-1d-20).
6. Ajouts non demandés : défilement « nearest » de la liste et de l'option désignée dans un dialogue défilant
   (constaté à la capture `02b` : la liste du dialogue des comptes paraissait coupée) ; `tabindex="-1"` sur les
   options (avertissement a11y de `svelte-check`).
7. Gardes recomptées : `sitesTotal` 4416 → 4430 ; relevé des libellés en dur 205 → 204 (`optionText` retiré),
   `conforme` 183 → 182 ; `CodesALaDate` ajoutée aux classes admises. Les fonctions de libellé du module
   (`libelleOption`, `libelleMarque`, `texteDeValeur`) n'ont aucun des suffixes que relève la garde des libellés en
   dur (`Label`, `Text`, `Display`) : elles lui échappent — angle mort signalé (issue proposée au rapport).
8. Dérogation de forme aux consignes : une modification de `vat-default.test.ts` a été faite par un script Python
   de remplacement au lieu de l'outil d'édition (contenu vérifié par les tests ; toutes les autres éditions par
   l'outil). Les mutations de contrôle (retrait du `stopPropagation`) ont été faites sur une copie, fichier
   restauré à l'identique.

**Gates réellement exécutés** (au dernier commit de code `06eeb5fba`, sauf mention) :

- `cargo fmt --all -- --check` : vert. `cargo test -p kesh-i18n` (gate ciblé, après les catalogues) : 43/43.
- Gate frontend (`front.sh 1d final`) : `check` 0 erreur (30 avertissements, tous hors du périmètre ; celui du
  sélecteur corrigé), `lint-i18n-ownership` PASS, Vitest **7266/7266** (413 fichiers), `build` vert.
- Nextest complète (`place.sh 1 nextest.sh 1d final`) au commit `06eeb5fba` : **7727/7727**, 20 ignorés
  (1458 s, `kesh-mariadb-dev2`).
- E2E partiel `vat-codes.spec.ts` + `account-vat-default-reports.spec.ts` : **9/9** au commit `75240bc4f`
  (`e2e-1`).
- `cargo clippy` non lancé seul : aucun code Rust ne change (la nextest compile tout le workspace).

**Fusion de l'epic** (consigne de l'orchestrateur : 81-1c close et fusionnée dans `epic/tva-1-codes`, `edd3d18e8`) :
fusionnée dans la branche au commit `2d75962ea`, **sans conflit** (catalogues, manuel, registre et
`sprint-status.yaml` compris : les changements de l'epic — libellé du chiffre 220, message du rang 6, « quatorze
rôles », un test d'API, la documentation — ne recouvrent aucune ligne de la branche). Rejoués après la fusion :
gate frontend (`front.sh 1d final-fusion`) : `check` 0 erreur, `lint-i18n-ownership` PASS, Vitest **7266/7266**
(413 fichiers), `build` vert — `sitesTotal` et les compteurs inchangés ; nextest **ciblée**
`binary(textes_coherents) | binary(vat_codes_libelles) | package(kesh-i18n)` : **97/97** (catalogues et manuel
touchés des deux côtés, sans conflit : ciblé, non complète) ; E2E partiel (`e2e-final`) : **9/9** au commit
`2d75962ea`. Aucune ligne de code de la story n'a changé depuis `06eeb5fba` (dernier commit de code).

**Observation** : dans la base E2E (préréglage `with-company`), les libellés des captures ne portent pas de taux
(« … (IPI · 405) ») : `atDate.rate` y est `null` à la date du jour. Le sélecteur rend alors la variante sans taux,
comme la fiche le prescrit ; les libellés à taux sont couverts par Vitest.

**Captures** (thème clair, hors dépôt) : `81-1d-01-selecteur-ouvert`, `81-1d-02-recherche-par-chiffre`,
`81-1d-03-autres-codes-deplies`, `02-champ-actif-apres-inscription` (code par défaut d'un compte de produit),
`02b-selecteur-compte-de-charge`, `05-champ-desactive-role-tva` (champ désactivé d'un compte de TVA).

### File List

- `frontend/src/lib/features/vat-codes/vat-code-select.ts` (neuf) et `vat-code-select.test.ts` (neuf)
- `frontend/src/lib/features/vat-codes/vat-codes-at-date.svelte.ts` (neuf) et `vat-codes-at-date.test.ts` (neuf)
- `frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`, `VatCodeSelectHarness.svelte`, `VatCodeSelect.test.ts`
  (neufs)
- `frontend/src/lib/features/vat-codes/jeu-suisse.test-helper.ts` (neuf, module de test)
- `frontend/src/lib/features/vat-codes/VatCodeDialog.svelte`, `VatCodeDialog.test.ts`
- `frontend/src/lib/features/accounts/AccountVatDefaultField.svelte`, `AccountVatDefaultFieldHarness.svelte`,
  `AccountVatDefaultField.test.ts`, `vat-default.ts`, `vat-default.test.ts`
- `frontend/src/routes/(app)/accounts/+page.svelte`, `accounts-page.test.ts`
- `frontend/src/routes/(app)/settings/vat-codes/vat-codes-page.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/vat-codes.spec.ts`, `account-vat-default-reports.spec.ts`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `plan-comptable.tex`
- Revue de code P1 : `crates/kesh-db/src/test_fixtures.rs`, `crates/kesh-db/src/repositories/vat_rates.rs`
  (visibilité de `DEFAULT_SWISS_RATES`)
- `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` (C-1d-15 à C-1d-21, C-1d-rp1-k),
  `sprint-status.yaml`, cette fiche

## Change Log

- 2026-12-05 — Fiche écrite (découpe de 81-1c, C-0-10) : 8 AC, choix C-1d-1 à C-1d-6, questions Q-1d-1 et Q-1d-2 ; deux
  modules (`frontend`, `kesh-i18n`) ; aucune migration ; dépend de 81-1c (et de 81-5b, dont elle remplace le `<select>`
  natif). Validation à lancer.
- 2026-12-05 — **Validation P1** (revue adversariale complète, contexte frais ; fiche lue contre la décision 81-1c § 4,
  l'addendum de la conception, la fiche 81-1c, le code de la branche et celui de 81-5b à `884e0ecb8`) : **0 CRITICAL,
  0 HIGH, 8 MEDIUM, 11 LOW**, tous remédiés dans la fiche. MEDIUM : M-1 la valeur gardée confondait valeur enregistrée et
  valeur courante (l'option d'un code inactif aurait disparu au premier autre choix, régression de la règle de
  `vatDefaultOptions`) → `stored` et `value` ; M-2 clés `vat-code-select-*` refusées par `lint-i18n-ownership` → préfixe
  `vat-codes-` ; M-3 AC-1.2 (valeur en tête des principales) contredisait AC-3 (« Autres codes… » déplié si la valeur en
  est une) → une valeur offerte reste à sa place ; M-4 groupement par genre perdu (dialogue actuel, fiche 81-1c) → groupes
  par genre et `kind` ; M-5 passage de l'état du chargeur à la `Lecture` de `vatDefaultShown` non dit (C-5-8) → fonction
  pure de correspondance ; M-6 nextest complète déclarée non requise, contre les consignes de l'epic et la parité des
  locales lue en Rust → nextest complète ; M-7 clavier et ARIA non spécifiés là où 35-7 et 36-1 ont payé → règles écrites ;
  M-8 E2E « 405 → IPI* » inatteignable sur un code du jeu → code neuf `net_tax_rate`. LOW : testid et tests existants du
  dialogue (`vat-codes.spec.ts:136`), aucun second chargement dans le dialogue, écart voulu de `chargerParDefaut` et
  `todayInZurich`, réemploi de `vat-codes-inactive-mark` et retrait de `vat-codes-equivalence-none`, `atDates` retiré et
  `accountDefault` nul au champ du compte, `tauxCourt` sans `parseFloat`, état de 81-5b et absorption du point « code
  inactif posé » (liste des issues à ouvrir, n° 20), juridiction des équivalences, recherche dans le champ même et ordre
  reçu, lignes citées du dialogue, classes importées. Choix C-1d-7 à C-1d-10 au registre. Rapport de passe hors dépôt.
- 2026-12-05 — **Validation P2** (passe complète, contexte frais ; fiche lue contre la décision 81-1c § 4, la fiche 81-1c
  (AC-12, AC-13), le code de la branche — `VatCodeDialog.svelte`, `VatCodeDialog.test.ts`, `vat-codes.spec.ts`,
  `AccountAutocomplete.svelte`, `i18n.svelte.ts`, `lint-i18n-ownership.js`, `lib.rs:1356` (RBAC de `GET /vat-codes` : tout
  rôle) — et la branche de 81-5b à `884e0ecb8`) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 9 LOW**, tous remédiés dans la fiche.
  MEDIUM : M-1 le texte du champ **fermé** ne portait aucune marque « (inactif) » / « (hors méthode) » alors que la fiche
  prétend absorber le point de 81-5b (L-4) et que le dialogue actuel le montre (`VatCodeDialog.test.ts:204`) — vient de la
  remédiation P1 (M-1, L-7), qui n'a marqué que les options → `texteDeValeur` gagne `method` et la marque, prédicat
  unique `etatDuCode` ; M-2 *Échap* dans un dialogue (les deux emplois le sont) fermait le dialogue et perdait la saisie,
  non dit → l'événement est consommé liste ouverte, passe liste fermée, testé dans le dialogue de l'application ; M-3 le
  test `VatCodeDialog.test.ts:227` (`toBeNull` sur `vat-codes-equivalence-flat_rate`, que la remédiation P1 L-1 donnait
  pour une lecture de `HTMLSelectElement`) serait resté vert **à vide** après le renommage des `data-testid` → réécriture
  nommée un par un, règle des assertions négatives sur testid renommé. LOW : L-1 `libelleOption` portait un paramètre
  `atDate` redondant avec `code.atDate` ; L-2 « ce que `AccountAutocomplete` a payé » faux pour l'ARIA (ni `role="combobox"`,
  ni `aria-controls`, ni `aria-activedescendant`), et « Autres codes… » `aria-expanded` sur une option → état par le
  texte, clés `vat-codes-select-others` et `-others-hide`, issue à ouvrir à T0 pour `AccountAutocomplete` ; L-3 l'ordre
  « genre `kind` en tête » vide de sens avec `kind` filtrant les principales ; L-4 `stored` = `value` donne une seule
  entrée gardée ; L-5 E2E `:136` (cible sous « Autres codes… ») et remplissage du code neuf `purchase` ; L-6 chargeur
  instancié par la page des comptes, non par le champ (qui n'existe qu'une fois la liste chargée) ; L-7 le double d'`i18nMsg`
  des tests doit substituer les arguments ; L-8 « Aucune » pendant une recherche ; L-9 phrases du manuel changées
  (« Aucun » → « Aucune », équivalences). Axe RBAC exercé : `GET /vat-codes` tout rôle authentifié, aucun écart. Choix
  C-1d-11 et C-1d-12 au registre. Rapport de passe hors dépôt.
- 2026-12-05 — **Validation P3** (passe complète, contexte frais ; remédiations de la P2 relues au code, puis revue
  complète contre la décision 81-1c § 4, la fiche 81-1c (AC-12, AC-13, jeu de vingt-sept codes, AC-18), le code de la
  branche — `VatCodeDialog.svelte`, `VatCodeDialog.test.ts`, `vat-codes.spec.ts`, `vat-rates-at-date.svelte.ts`,
  `routes/vat_codes.rs:440-447` (ordre du serveur), `vat_codes.rs:396`, `format.ts`, `product-helpers.ts` —, la branche de
  81-5b à `4faad13b4` (revue de code P1 comprise : seuls le manuel, deux vues de rapport, un test de page et l'E2E ont
  changé depuis `884e0ecb8`, sans toucher les sites cités), celle de 81-4b (`SourceProposition` : `account`,
  `equivalence`) et l'échappement de `bits-ui` (écouteur `keydown` du document, phase de bouillonnement : la consommation
  d'*Échap* de la P2, M-2, est réalisable)) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 11 LOW**, tous remédiés dans la fiche.
  MEDIUM : M-1 le repli de l'AC-4 (« relire la liste après chaque enregistrement » par `CodesALaDate`) était
  irréalisable avec l'API de l'AC-2, où ni `charger(date)` à la date chargée ni `chargerParDefaut()` sur une liste reçue
  ne relancent rien — vient de l'interaction de deux remédiations de la P1 (L-2, « un seul appel par date »), non de la
  P2 → `recharger()` ajouté au chargeur, testé, employé par le repli. LOW : L-1 testid de l'E2E de l'AC-8 resté à l'ancien
  nom ; L-2 la cible de l'E2E `:136` (`220`, puis `EXPORT`) est de genre `sale`, non `outside` : parmi les principales,
  sans dépliage (erreur de la remédiation P2, L-5) ; L-3 la `Lecture` chargée porte `value`, non `liste` ; L-4 principales
  de juridiction `jurisdiction ?? 'CH'` ; L-5 variante `-foreign-no-rate` et libellé d'un code sans `atDate` ; L-6
  `tauxCourt` rend le nombre, le « % » au gabarit (`Intl` en `fr-CH` rend « 8,1% » sans espace), ligne de `format.ts`
  corrigée ; L-7 règle de correspondance de la recherche (sous-chaîne, chiffre par début) ; L-8 valeur absente de
  `codes` ; L-9 identifiants d'option dérivés d'`idPrefix` et combobox hors d'un `<label>` enveloppant
  (`VatCodeDialog.svelte:426`) ; L-10 chargeur gardé par `canModify()` et assertions négatives de `accounts-page.test.ts`
  nommées ; L-11 l'écart ARIA d'`AccountAutocomplete` est à la liste des issues à ouvrir (n° 24), l'agent n'ouvre pas
  d'issue. Choix C-1d-13 et C-1d-14 au registre. Rapport de passe hors dépôt.
- 2026-12-05 — **Validation P4** (passe ciblée, une lentille : la seule remédiation de la P3, `git diff 01690ec30 e4b6005ce`,
  relue au code — `format.ts:354,363,377` (patron de `formatChfExact`), `VatCodeDialog.svelte:326-450` (le `<label class="grid
  gap-1">` enveloppant, `:426`), `vat_codes.rs:396`, `vat-default.ts:18` (`Lecture`, champ `value`) et la branche de 81-5b
  (`accounts-page.test.ts:644,655,661,729`, effet `canModify`, `<label for>` de `AccountVatDefaultField`), le jeu de vingt-sept codes
  de 81-1c, `Intl` exécuté sous Node pour « 8,1% » en `fr-CH`) : toutes les lignes citées par la P3 sont exactes ; **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 5 LOW**, aucun ne vient d'un MEDIUM ; tous remédiés. LOW : L-1 le `<label for>` visible du champ du code par
  défaut, resté sur l'ancien identifiant, et l'`id` du champ non défini ; L-2 identifiants d'« Aucune » et d'« Autres codes… »
  (`aria-activedescendant`) non dits, et `role="group"` décrit comme un en-tête, non comme l'enveloppe de ses options ; L-3 la
  clause « groupe du genre en tête de `autres` (autre juridiction) » vide de sens dès que `jurisdiction` est posé (écran des codes) ;
  L-4 liste en place et choix à la souris dans le dialogue (le corps défile, `:324`) non testés ; L-5 valeur absente de `codes` avec
  une provenance : texte non dit. Axes exercés : exactitude des lignes citées, cohérence interne de la remédiation (AC-1.2, 1.3,
  1.4, 1.5, AC-2, AC-3, AC-4, AC-5, AC-6, AC-8, registre C-1d-13 et C-1d-14), test muet, `<label>` enveloppant, numéro de la liste des
  issues (n° 24 lu). Non exercés : revue complète hors de la remédiation de la P3, manuel (AC-7) contre le PDF, droit
  (`droit-tva.md`). Rapport de passe hors dépôt.
- 2026-12-05 — **Développement** (tests d'abord, AC-1 à AC-8) : étape 0 relue au code (lignes citées au Dev Agent
  Record : `vat-codes.types.ts`, `vat-codes.api.ts:29` positionnel, page des codes `:88` déjà à la date de Zurich,
  81-5b dans l'arbre) ; commits `5e2e4429f` (fonctions pures, chargeur), `b3d1f2b17` (composant), `96479b8ab`
  (dialogue, champ du compte), `75240bc4f` (i18n, gardes, E2E), `12b0385ff` (manuel), `06eeb5fba` (défilement de
  la liste, registre C-1d-15 à C-1d-21 — dernier commit de code) ; fusion de `epic/tva-1-codes` (81-1c close)
  `2d75962ea`, sans conflit. Gates : nextest complète 7727/7727 ; Vitest 7266/7266 avant et après la fusion ;
  nextest ciblée des textes 97/97 après la fusion ; E2E partiel 9/9 avant et après la fusion. Écarts : signature
  de `texteDeValeur` (`locale`), `id` du champ du compte, forme des groupes, `listVatCodes` positionnel,
  désignation à la recherche (C-1d-15 à C-1d-21). Statut `review`.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle A ; trois lentilles, lecture seule) : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 5 LOW**. Prémisses relues au code avant toute remédiation (`test_fixtures.rs:204` et `:410` sans `category`,
  `VatCodeSelect.svelte:277` `onblur={fermer}`, `vat-codes-at-date.svelte.ts:70-72`, `rapports-comptables.tex:653`).
  **Corrigés** — M-1 : le semis E2E de `with-company` (et sa variante sans exercice) écrit la catégorie des quatre taux
  2024 par `DEFAULT_SWISS_RATES` (rendu `pub(crate)`, source unique), intégré à l'epic sur décision de l'orchestrateur
  (registre C-1d-rp1-k) ; la **juridiction n'est pas écrite** (défaut `'CH'`), un premier essai qui l'écrivait ayant rougi
  87 tests montés sur un schéma antérieur à la colonne (chemin de montée, backfills, sauvegarde d'avant mise à jour) ;
  assertion E2E d'un libellé à taux (`8,1 % (IPI · 405)`), captures refaites ; L-1 `onmousedown` écarté sur la liste
  (en-tête, bordure, barre de défilement), test ; L-2 `recharger()` relance à la date en vol, sinon à l'affichée, test ;
  L-3 la désignation suit son entrée (`domId`) quand la liste change, retombe à -1 si elle disparaît, test ; L-4 phrase du
  manuel (date du jour pour ces deux réglages, date de l'opération à venir avec 81-5a). **Rien** — L-5 (édition par
  script déclarée, aucun remède sur le code). **Renvoyé en issue** : aucun texte nouveau (l'angle mort de la garde des
  libellés en dur reste à la liste des issues déjà tenue). Note de processus : deux modifications de fichiers de
  production et de test (la visibilité de `DEFAULT_SWISS_RATES`, l'ajout de tests) ont été faites par script, contre la
  consigne d'édition par l'outil. Fichiers de production touchés : oui (`kesh-db` : `test_fixtures.rs`,
  `repositories/vat_rates.rs` ; frontend : `VatCodeSelect.svelte`, `vat-codes-at-date.svelte.ts`). Gates : `cargo fmt`
  et `clippy --workspace --all-targets -D warnings` verts ; nextest **complète** 7728/7728 (20 ignorés) ; Vitest 7269/7269
  (413 fichiers), `svelte-check`, `lint-i18n-ownership` et `npm run build` verts ; E2E partiel `vat-codes` et
  `account-vat-default-reports` 9/9. Les trois tests neufs du frontend n'ont pas été rejoués sans leur correctif (preuve
  de rougissement raisonnée au code, non exécutée). Passe ciblée de la remédiation à lancer.

### Clôture de la revue de code (2026-12-05)

P1 complète (modèle A) : 0 CRITICAL, 0 HIGH, 1 MEDIUM (préréglage E2E `with-company` sans catégorie de taux, hors périmètre de la story mais intégré à l'epic parce qu'il rendait muets les E2E de taux), 5 LOW ; remédiés en un lot (`2c4d856bb`). P2 ciblée : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW (deux commentaires de tests périmés, motif E2E propre au français — en issue —, ordre des deux effets non dit, phrase du manuel), corrigés par l'orchestrateur dans des commentaires et le manuel seulement. Boucle close. Statut `done`.
