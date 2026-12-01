# Story 71-1c : Textes et date — « octets » du format de numéro, date du verrou en format suisse (#1769, #1789)

Status: done (close le 2026-12-01 ; revue P1 Opus 0/0/0/4, LOW de texte corrigés ; gate complet idefix vert)

<!-- Fille de `71-1-correction.md`, sortie de `71-1b-corrections-ecran.md` le 2026-12-01 (règle de splitting : sept modules, dérogation non fondée ; décision de l'orchestrateur, à déclarer au Project Lead). Épic : `planning-artifacts/epic-71-corrections-0204.md`. Clé `sprint-status.yaml` : `71-1c-textes-octets-date`. Verdict au code et décisions D4/D5 repris de la 71-1b, au code `0865ab9f7`. -->

## Story

En tant que **lecteur des écrans Format de numéro et Paramètres**,
je veux **que le message de refus d'un numéro trop long compte en octets, et que la date du verrou de période s'affiche au format suisse**,
afin de **lire des messages exacts**.

- Issues : [#1769](https://github.com/guycorbaz/kesh/issues/1769), [#1789](https://github.com/guycorbaz/kesh/issues/1789) (**P4**). **Aucune migration, aucun changement de contrat de l'API, aucune règle comptable.**
- Modules touchés : **trois** (`kesh-i18n`, frontend `features/invoices`, frontend `routes/(app)/settings`).

## Verdict au code (`0865ab9f7`, `main`)

| Issue | Réelle sur `main` ? | Décision |
|---|---|---|
| **#1769** | **Oui, pour le texte seulement (M1 de la P2).** Les quatre catalogues disent « caractères » (`invoices-format-error-rendered-too-long` : `fr-CH:653`, `de-CH:659`, `it-CH:659`, `en-CH:659`), repli compris (`invoice-number-format.ts:310`), alors que le backend compte des **octets** (`kesh-core/src/invoice_format.rs:98`). Le décompte du frontend n'est **pas** en cause : les deux côtés n'admettent que l'ASCII (`ALLOWED_CHAR_RE`, `invoice-number-format.ts:29`, contrôlé avant le décompte ; `is_allowed_char`, `invoice_format.rs:112-118`), donc `match[2].length` vaut déjà le nombre d'octets. | **Gardée, texte seul** (quatre locales + repli). Le décompte du frontend n'est pas modifié (`utf8Length` existe déjà, `:30`). |
| **#1789** | **Oui.** `settings/+page.svelte:1138-1140` passe `data.company.booksLockedThrough` brut à `settings-books-lock-current` ; `formatSwissDate` existe (`shared/utils/swiss-date.ts:67`), non importé dans ce fichier. La seconde apparition (`:1161`) n'affiche rien. | **Gardée.** |

## Validation P1

Passe complète, contexte frais (Sonnet 5.5), au code `0865ab9f7`. **Décompte : 1 MEDIUM, 3 LOW.**

- **M1 (MEDIUM) — AC 3 / T2 : le test prescrit ne peut pas passer.** `settings-page.test.ts:15-16` mocke `i18nMsg` en `(_key, fallback) => fallback`, **sans interpoler** (le fichier le dit lui-même, `:1426`) : le paragraphe rendrait `{ $date }` littéral, jamais « 31.03.2026 ». Remède : le mock du fichier interpole `{ $x }` depuis `args` ; recontrôler les assertions du fichier qui attendent un `{ $…` littéral.
- **L1 — AC 2 : le « second cas » est le même que le premier.** `invoice-number-format.test.ts` ne mocke pas `i18nMsg` ; le catalogue (`_messages`) est vide en test, donc seul le repli est exercé. Le texte des catalogues ne se prouve que par le grep de l'AC 1. Un seul test, sur le repli.
- **L2 — T3 : `kesh-qrbill/src/pdf.rs:392`** (doc-comment : « `MAX_RENDERED_LEN = 64` caractères ») est le site que l'issue #1769 désigne ; il échappe au grep prescrit et sort des trois modules (Rust, quatrième).
- **L3 — Estimation du frontend.** `{FY}` y pèse 16 « caractères » (`invoice-number-format.ts:258`) : le nombre annoncé est une estimation du pire cas, non un décompte d'octets d'un nom non ASCII. Écart antérieur, sans effet sur le texte « octets » ; non traité.

**Axes exercés** : réalité de #1769 et #1789 (aucune règle métier cachée : texte et affichage) ; « octets » dans les quatre `messages.ftl` (`fr-CH:653`, autres `:659`) et le repli (`invoice-number-format.ts:310`) ; décompte `:252` et `ALLOWED_CHAR_RE:29` (ASCII, donc exact) ; `formatSwissDate` (`swiss-date.ts:67`, rend l'entrée telle quelle si non ISO) et `settings/+page.svelte:1138-1140`, `:1161` sans affichage ; trois modules ; recette visuelle (contrôles et états suffisants) ; manuel FR et PDF (`user-manual.tex:1784` et le PDF disent déjà « plus de 64 octets » ; l'exemple « 31 mars 2026 » `:885` est cohérent ; aucun texte du manuel ne cite le message). **Non exercés** : exécution des tests (interdite), E2E, manuels DE/IT/EN.

## Validation P2 (ciblée)

Passe ciblée, contexte frais (Haiku 5.5), lentille unique : remédiation de la Validation P1 (M1, L1, L2), au commit `12d442f86`. **Décompte : 0 finding CRITICAL, HIGH ou MEDIUM ; 2 LOW.**

**Remédiation vérifiée** :

- **M1** (AC 3, T2) : la fiche prescrit le mock interpolant de `settings-page.test.ts:15-16`. Le fichier réel est `frontend/src/routes/(app)/settings/settings-page.test.ts` (la fiche ne donne pas le chemin). Lignes 15-16 : `i18nMsg: (_key: string, fallback: string) => fallback,` ; commentaire `:1426` confirmé.
- **L1** (AC 2) : un seul test, sur le repli. Vérifié : `invoice-number-format.test.ts` ne contient aucun `vi.mock` ; `i18nMsg` (`frontend/src/lib/shared/utils/i18n.svelte.ts:19`) rend le repli quand `_messages` est vide.
- **L2** (T3) : `crates/kesh-qrbill/src/pdf.rs:392` existe (« `MAX_RENDERED_LEN = 64` caractères »).

**Contrôles** (sorties de `grep -nF`, état actuel du code, T1 et T2 non encore faits) :

```
$ grep -nF "invoices-format-error-rendered-too-long" crates/kesh-i18n/locales/*/messages.ftl
en-CH/messages.ftl:659 ... "...({ $len }-character number (max { $max })"
de-CH/messages.ftl:659 ... "... mit { $len } Zeichen erzeugen (max. { $max })"
it-CH/messages.ftl:659 ... "... un numero di { $len } caratteri (max { $max })"
fr-CH/messages.ftl:653 ... "... un numéro de { $len } caractères (max { $max })"
$ grep -nF "invoices-format-error-rendered-too-long" frontend/src/lib/features/invoices/invoice-number-format.ts
invoice-number-format.ts:309 (clé) ; repli à la ligne 310 (« caractères (max »)
$ grep -nF "{ \$" "frontend/src/routes/(app)/settings/settings-page.test.ts"
(aucune sortie : aucune assertion sur un littéral à recontrôler pour T2)
$ grep -nF "64 caractères" crates/kesh-qrbill/src/pdf.rs
crates/kesh-qrbill/src/pdf.rs:3826 (voir L-B)
```

Les quatre lignes de catalogue disent encore « caractères », « Zeichen », « caratteri » ou « character » : c'est l'état attendu avant T1, non une régression. La clé n'est pas nouvelle (`sitesTotal` inchangé).

**Findings** :

- **L-A (LOW) — AC 3 au présent.** L'AC 3 écrit que le mock de `settings-page.test.ts:15-16` « interpole `{ $x }` », alors qu'il ne le fait pas encore : c'est la cible de T2. Remède textuel : « doit interpoler » ou « interpolera ». Corrigeable dans la story, sans passe de plus.
- **L-B (LOW) — second site non cité.** `crates/kesh-qrbill/src/pdf.rs:3826` porte aussi « Le numéro de facture peut atteindre 64 caractères » (doc-comment, même défaut caractères/octets). T3 et L2 ne citent que `:392`, dont le texte porte des backticks et échappe au grep littéral. Hors des trois modules : à ajouter à l'issue de propagation, non corrigé ici.

**Cohérence AC/tâches** : aucune contradiction. AC 1 ↔ T1, AC 2 ↔ T1 (test neuf), AC 3 ↔ T2, AC 4 (aucune clé neuve, aucune migration) compatible avec T1 à T3.

**Axes exercés** : textes des quatre `messages.ftl` (grep) ; repli `invoice-number-format.ts:309-310` ; `settings/+page.svelte:1138-1140` (ligne 1138 = `{#if data?.company.booksLockedThrough}`, `:1140` passe la date brute, `formatSwissDate` non importé) ; mock `i18nMsg` et mécanique d'interpolation (`i18n.svelte.ts:19`) ; `pdf.rs:392` et `:3826` ; cohérence AC/tâches ; propagation du symptôme « 64 caractères » en tant que formulation seule (`grep -nF`).

**Non exercés** : L3 de la Validation P1 (estimation `{FY}` en `invoice-number-format.ts:258`) ; propagation du symptôme par valeur sur tout le dépôt (un grep ciblé seulement) ; build, tests et E2E (interdits) ; manuels ; aucune commande `gh` d'écriture.

## Décisions

- **D1 — #1769 : dire « octets », sans toucher au décompte.** Message : fr « … un numéro de { $len } octets (max { $max }) », de « … { $len } Bytes … », it « … { $len } byte … », en « … { $len }-byte number … » ; même texte pour le repli `invoice-number-format.ts:310`. Le texte reste juste pour le refus au rendu (`invoice_format.rs:393`, `out.len()` en octets, un nom d'exercice non ASCII étant possible). Le mot « octets » est déjà celui du message voisin `invoices-format-error-too-long` (`:654`).
- **D2 — #1789 : `formatSwissDate(data.company.booksLockedThrough)`**, comme la 58-4 pour la fiche d'écriture.

## Critères d'acceptation

1. **#1769 — texte.** Les quatre catalogues disent « octets » (ou son équivalent) pour la clé `invoices-format-error-rendered-too-long` ; le repli du frontend est identique au catalogue `fr-CH`. **Contrôle (L3 de la P3)** : `grep -n "invoices-format-error-rendered-too-long" crates/kesh-i18n/locales/*/messages.ftl` rend quatre lignes, aucune ne contient « caractères », « Zeichen », « caratteri » ni « character » ; un `grep "caractères (max"` seul ne prouve pas les quatre locales (de et en lui échappent). Aucun changement de décompte, aucune mutation prescrite pour le décompte (équivalente : M1 de la P2).
2. **#1769 — test neuf (L4 de la P3).** Aucun test existant ne cite ce message (`invoice-number-format.test.ts` ne contient que « caractères non autorisés ») : un test neuf valide un format dont le pire cas dépasse `MAX_RENDERED_LEN` (64) et vérifie que l'erreur produite contient « octets » ; un seul test suffit : en test, le catalogue est vide (`_messages`), donc l'erreur est **le repli** ; le texte des quatre catalogues se prouve par le grep ci-dessus, non par Vitest (P1-L1).
3. **#1789 — date du verrou** (le mock `i18nMsg` de `settings-page.test.ts:15-16` **interpolera** `{ $x }` depuis `args` — T2 —, sans quoi le paragraphe garde `{ $date }` littéral ; assertions du fichier recontrôlées, P1-M1). Avec `booksLockedThrough = '2026-03-31'` l'écran affiche « Livres verrouillés jusqu'au 31.03.2026 inclus. » ; aucune forme ISO dans ce paragraphe.
4. **Aucune régression** : pas de clé i18n neuve (le compteur `sitesTotal` de `i18n-keys.test.ts` ne bouge pas) ; aucune migration ; aucun PDF commité.

## Tâches

- [ ] **T1 — #1769, octets** (AC 1, 2) : les quatre `messages.ftl` (`fr-CH:653`, `de-CH:659`, `it-CH:659`, `en-CH:659`) et le repli `invoice-number-format.ts:310` ; test neuf dans `invoice-number-format.test.ts`.
- [ ] **T2 — #1789, date du verrou** (AC 3) : import de `formatSwissDate` et appel à `settings/+page.svelte:1138-1140` ; mock `i18nMsg` du fichier rendu interpolant (`:15-16`), puis `grep -n '{ \$' settings-page.test.ts` pour les assertions qui attendaient le littéral ; test dans `settings-page.test.ts`.
- [ ] **T3 — propagation** : grep du symptôme sur tout le dépôt, valeur et non formulation : `caractères`/`Zeichen`/`caratteri`/`character` près de `max`, `booksLockedThrough`, et `kesh-qrbill/src/pdf.rs:392` (doc-comment « 64 caractères », hors des trois modules : relevé en issue après contrôle des doublons, non corrigé ici, P1-L2) (un autre affichage ISO hors du fichier : relevé en issue, jamais corrigé ici).

## Tests (récapitulatif)

| AC | Test | Fichier |
|---|---|---|
| 1, 2 | format dont le pire cas dépasse 64 : message contenant « octets » ; repli identique | `frontend/src/lib/features/invoices/invoice-number-format.test.ts` (**test neuf**, dans le fichier existant) |
| 3 | `booksLockedThrough = '2026-03-31'` → « 31.03.2026 », jamais « 2026-03-31 » dans le paragraphe | `frontend/src/routes/(app)/settings/settings-page.test.ts` (fixture `:197`) |

## Recette visuelle (thème clair, base de démonstration, captures hors dépôt dans `$GATE_LOGS/e71/71-1c/captures/`)

Contrôles visibles touchés : `/settings` (verrou de période en format suisse) ; Facturation → format de numéro (message « octets »). Une capture par état, en `fr-CH` ; le texte `de-CH` (« Bytes ») se prouve par le grep des catalogues (aucune capture `de-CH` prise).

## Gates et exécution

- **Entre deux passes** : gate ciblé (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, Vitest des fichiers touchés). **Gate complet** au dernier commit de code, E2E complet une fois à la revue.
- **Corps de la PR** : `Closes #1769`, `Closes #1789` (titre ou corps de la PR seulement, jamais dans un commit).

## Fichiers

`crates/kesh-i18n/locales/*/messages.ftl` ; `frontend/src/lib/features/invoices/invoice-number-format.ts` ; `frontend/src/routes/(app)/settings/+page.svelte` ; tests ci-dessus.

## Notes de version (v0.22.1 ou la release du 2026-12-04)

- **Texte.** Le refus d'un format de numéro trop long compte et dit des octets ; la date du verrou de période s'affiche au format suisse.

## Dev Agent Record / Change Log

### Change Log

- 2026-12-01 — Fiche créée par découpage de `71-1b-corrections-ecran.md` (sept modules ; décision de l'orchestrateur, signal déclaré au Project Lead). Remédie ici L3 (grep des quatre locales) et L4 (test neuf) de la Validation P3 de la 71-1b. Prochaine : validation (contexte frais, modèle différent de la P3 de la 71-1b).
- 2026-12-01 — Validation P1 (Sonnet 5.5) : 1 MEDIUM (M1, mock `i18nMsg` non interpolant : test AC 3 irréalisable), 3 LOW (L1 second cas redondant, L2 `pdf.rs:392` hors périmètre, L3 estimation `{FY}` = 16 non traitée). M1, L1, L2 remédiés dans la fiche ; L3 assumé. Reclassements : aucun. Une passe ciblée suivra (modèle différent), le patch ne touchant que la fiche.
- 2026-12-01 — Découpage (sept modules) : issues #1769 et #1789 reprises de la 71-1b.
- 2026-12-01 — Développement (Sonnet 5.5), commit de code `e10de7441`. L-A corrigée (AC 3 au futur). T1 : « octets »/« Bytes »/« byte »/« -byte » dans les quatre `messages.ftl` et le repli ; test neuf (`'A'×50 + {SEQ}` → « 69 octets (max 64) »). T2 : `formatSwissDate` à `settings/+page.svelte`, mock `i18nMsg` interpolant, test « 31.03.2026 ». T3 : `grep -rn "caractères (max\|Zeichen erzeugen\|-character number\|caratteri (max"` sur `crates`, `frontend/src`, `docs/manual` : vide ; `kesh-qrbill/src/pdf.rs:392` et `:3826` (doc-comments « 64 caractères », hors des trois modules) non corrigés, à relever en issue par l'orchestrateur (aucune commande `gh` d'écriture ici). Décompte inchangé : aucune clé neuve, aucune migration.
- Vitest ciblé (`invoice-number-format`, `settings-page`, `i18n-keys`) : 3 fichiers, 164 tests verts.
- Recette visuelle : `kesh-gate-logs/e71/71-1c/captures/` (`01-format-trop-long-octets-fr.png`, `02-verrou-date-suisse.png`), fr-CH, thème clair ; la capture de-CH (« Bytes ») n'a pas été prise (le texte se prouve par le grep des catalogues).
- Gate complet : lancé sur idefix (`gate-distant.sh story/71-1c-textes-octets-date tout`, run `20261130-235006-…-tout`), en attente du verrou de la file depuis 23 h 50 ; résultat dans `kesh-gate-logs/e71/71-1c/gate-distant.out`.
- 2026-12-01 — Gate complet idefix (run `20261130-235006`) : test-fast 7205, gate-ci et front verts, E2E = les sept KF-029 seuls. Revue de code P1 (Opus) : 0/0/0/4, LOW de texte corrigés par l'orchestrateur (commentaire de `settings-page.test.ts:1435`, T1-T3 cochées, chemin des captures, absence de capture de-CH dite) et vérifiés par grep, sans passe de plus. Statut : done.
