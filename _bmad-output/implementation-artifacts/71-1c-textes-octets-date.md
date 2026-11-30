# Story 71-1c : Textes et date — « octets » du format de numéro, date du verrou en format suisse (#1769, #1789)

Status: drafted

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

## Décisions

- **D1 — #1769 : dire « octets », sans toucher au décompte.** Message : fr « … un numéro de { $len } octets (max { $max }) », de « … { $len } Bytes … », it « … { $len } byte … », en « … { $len }-byte number … » ; même texte pour le repli `invoice-number-format.ts:310`. Le texte reste juste pour le refus au rendu (`invoice_format.rs:393`, `out.len()` en octets, un nom d'exercice non ASCII étant possible). Le mot « octets » est déjà celui du message voisin `invoices-format-error-too-long` (`:654`).
- **D2 — #1789 : `formatSwissDate(data.company.booksLockedThrough)`**, comme la 58-4 pour la fiche d'écriture.

## Critères d'acceptation

1. **#1769 — texte.** Les quatre catalogues disent « octets » (ou son équivalent) pour la clé `invoices-format-error-rendered-too-long` ; le repli du frontend est identique au catalogue `fr-CH`. **Contrôle (L3 de la P3)** : `grep -n "invoices-format-error-rendered-too-long" crates/kesh-i18n/locales/*/messages.ftl` rend quatre lignes, aucune ne contient « caractères », « Zeichen », « caratteri » ni « character » ; un `grep "caractères (max"` seul ne prouve pas les quatre locales (de et en lui échappent). Aucun changement de décompte, aucune mutation prescrite pour le décompte (équivalente : M1 de la P2).
2. **#1769 — test neuf (L4 de la P3).** Aucun test existant ne cite ce message (`invoice-number-format.test.ts` ne contient que « caractères non autorisés ») : un test neuf valide un format dont le pire cas dépasse `MAX_RENDERED_LEN` (64) et vérifie que l'erreur produite contient « octets » ; un second cas couvre le **repli** quand le catalogue ne répond pas (même texte, « octets »).
3. **#1789 — date du verrou.** Avec `booksLockedThrough = '2026-03-31'` l'écran affiche « Livres verrouillés jusqu'au 31.03.2026 inclus. » ; aucune forme ISO dans ce paragraphe.
4. **Aucune régression** : pas de clé i18n neuve (le compteur `sitesTotal` de `i18n-keys.test.ts` ne bouge pas) ; aucune migration ; aucun PDF commité.

## Tâches

- [ ] **T1 — #1769, octets** (AC 1, 2) : les quatre `messages.ftl` (`fr-CH:653`, `de-CH:659`, `it-CH:659`, `en-CH:659`) et le repli `invoice-number-format.ts:310` ; test neuf dans `invoice-number-format.test.ts`.
- [ ] **T2 — #1789, date du verrou** (AC 3) : import de `formatSwissDate` et appel à `settings/+page.svelte:1138-1140` ; test dans `settings-page.test.ts`.
- [ ] **T3 — propagation** : grep du symptôme sur tout le dépôt, valeur et non formulation : `caractères`/`Zeichen`/`caratteri`/`character` près de `max`, `booksLockedThrough` (un autre affichage ISO hors du fichier : relevé en issue, jamais corrigé ici).

## Tests (récapitulatif)

| AC | Test | Fichier |
|---|---|---|
| 1, 2 | format dont le pire cas dépasse 64 : message contenant « octets » ; repli identique | `frontend/src/lib/features/invoices/invoice-number-format.test.ts` (**test neuf**, dans le fichier existant) |
| 3 | `booksLockedThrough = '2026-03-31'` → « 31.03.2026 », jamais « 2026-03-31 » dans le paragraphe | `frontend/src/routes/(app)/settings/settings-page.test.ts` (fixture `:197`) |

## Recette visuelle (thème clair, base de démonstration, captures hors dépôt dans `$GATE_LOGS/e71-1c/`)

Contrôles visibles touchés : `/settings` (verrou de période en format suisse) ; Facturation → format de numéro (message « octets »). Une capture par état, en `fr-CH` ; `de-CH` pour « Bytes ».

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
- 2026-12-01 — Découpage (sept modules) : issues #1769 et #1789 reprises de la 71-1b.
