# Story 107-2 : saisie d'écriture — les champs Débit et Crédit portent un nom, et un montant refusé est annoncé (#1891, #1892)

Status: drafted

<!-- Fiche rédigée le 2026-12-16 (Opus 5.5) avec `bmad-create-story`, depuis `epic/107-nettoyage-0270` (partie de `origin/main` à `9d8340f3d`). Epic : `planning-artifacts/epic-107-nettoyage-0270.md`. Clé `sprint-status.yaml` : `107-2-saisie-ecriture-accessibilite`. Toutes les lignes citées sont lues dans ce worktree. Aucun code écrit. Validation adversariale à suivre, par un autre agent. -->

## Story

En tant qu'utilisateur d'un lecteur d'écran qui saisit une écriture, je veux que chaque champ de montant dise s'il est le débit ou le crédit de quelle ligne, et qu'un montant que Kesh refuse soit annoncé avec son message, pour ne pas saisir à l'aveugle sur l'écran central de l'application.

- Issues : [#1891](https://github.com/guycorbaz/kesh/issues/1891) et [#1892](https://github.com/guycorbaz/kesh/issues/1892) (`bug`, **P3** chacune). **Aucune migration, aucun changement de l'API, aucune règle comptable.**
- Modules de production touchés : **deux** (`frontend/src/lib/features/journal-entries`, `kesh-i18n`) ; le manuel ne compte pas. La règle de splitting (plus de cinq) n'est pas atteinte.

## Question ouverte pour le Project Lead

- **Une story ou deux ?** La règle « une issue de comportement par story » voudrait deux stories. Je propose **une seule** : les deux défauts tiennent aux mêmes lignes (les deux `<Input>` de montant), au même fichier de test et à la même recette visuelle ; deux stories se recouvriraient ligne pour ligne. **Seul changement visible** : le champ en erreur garde son alignement à droite (cosmétique, sans effet sur les comptes). *Recommandation* : une story. Si le Project Lead préfère la règle à la lettre : 107-2a = #1891 (AC1 à AC3), 107-2b = #1892 (AC4 à AC6), la 107-2b après la 107-2a (même fichier).

## Le constat, relu au code de `main`

Fichier : `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`.

**#1891 : vraie.**
- `:1103-1128` (branche `{:else}` d'une ligne sans devise étrangère) : les deux `<Input type="text" inputmode="decimal">` de montant (`data-testid="journal-entry-line-debit-{i}"` `:1110`, `journal-entry-line-credit-{i}` `:1121`) n'ont ni `<label>` ni `aria-label` ni `aria-labelledby`. Un lecteur d'écran dit « champ de saisie, 0.00 ». Le composant `Input` transmet les attributs (`frontend/src/lib/components/ui/input/input.svelte` : `...restProps`).
- `:1086-1100` (branche `line.foreign`, boucle `{#each ['debit', 'credit'] as side}`) : l'`aria-label` existe (`:1092-1096`, clé `journal-entries-fx-amount-label` : « Montant ({ $currency }) ») mais **il est identique pour les deux sens** : deux champs « Montant (USD) » par ligne, sans le sens. **Même classe de défaut que #1891, hors du texte de l'issue** (qui dit que les champs en devise « en ont un ») : traité ici, voir AC3.
- `<th>` : `:1016` (Compte), `:1019` (Débit), `:1027` (Crédit), `:1036` (Compte analytique, si `showProjectColumn`), `:1040` (colonne vide des boutons « Retirer »). Aucun n'a `scope` (`grep -n 'scope=' JournalEntryForm.svelte` : aucune occurrence).
- Clés i18n des en-têtes : `journal-entry-form-col-debit` et `-credit` (`crates/kesh-i18n/locales/fr-CH/messages.ftl:336-337` ; `de-CH`, `it-CH`, `en-CH` aux mêmes lignes : Soll/Haben, Dare/Avere, Debit/Credit).

**#1892 : vraie pour l'attribut, inexacte pour le texte.**
- `:1115` et `:1127` : `class={amountFlagged(line.debit) ? 'border-destructive' : 'tabular-nums text-right'}`. Le champ refusé prend la bordure rouge **et perd** `tabular-nums text-right` (le texte saisi saute à gauche) ; aucun `aria-invalid`, aucun `aria-describedby`. `amountFlagged` (`:639-642`) : tout ce qui n'est ni vide ni lisible (`'ambiguous'` ou `'unreadable'`).
- **Un texte existe déjà** (l'issue dit « ni texte » : inexact) : la ligne sous la rangée, `:1279-1304`, affiche « Montant ambigu : … » (`data-testid="journal-entry-line-amount-ambiguous"`) ou « Montant illisible : … » (`journal-entry-line-amount-unreadable`), en `text-destructive`, calculée par `lineProblems` (`:637`, `lineAmountProblem` de `balance.ts:128-136`, qui regarde les deux montants de la ligne). Posée par les Stories 36-3 et 71-4. **Ce qui manque est le lien** entre le champ et ce message, et l'état « invalide » du champ.
- Le message est **un par ligne**, pour le débit comme pour le crédit : `aria-describedby` du champ refusé pointe vers lui ; l'autre champ de la ligne, s'il est lisible, ne pointe pas.
- Le motif du dépôt existe : `frontend/src/routes/(app)/products/+page.svelte:788-789` (`aria-invalid={!!priceMessage}`, `aria-describedby={priceMessage ? 'form-price-error' : undefined}`).

**Hors de ces deux issues, constaté et non traité ici** : le champ de compte (#1168), le montant d'une ligne en devise étrangère refusé (`fx-lines.ts`, `foreignLineProblem` : autre message, autres champs ; voir *Angles morts*).

## Décisions de la fiche (toutes de portée S ; aucune ne change une règle métier)

- **D1 — Pas de message neuf** : le texte de `:1279-1304` est celui que les lecteurs d'écran liront ; on lui **donne un `id`** et on le relie. *Écartée* : le « message court » de l'issue (« Montant invalide : 12x4 ») : il dupliquerait un message qui existe, plus long, et le manuel le décrit déjà (`ecritures-comptables.tex:21`).
- **D2 — Pas d'icône** : le message est un texte rouge sous la ligne ; la couleur n'est plus le seul signal (WCAG 1.4.1).
- **D3 — Le nom accessible** : `Débit, ligne { $line }` et `Crédit, ligne { $line }` (`line` = `i + 1`), deux clés neuves, quatre locales. Pour une ligne en devise : **une troisième clé** `journal-entry-form-line-fx-label` = « { $side }, ligne { $line } ({ $currency }) », où `side` est l'intitulé de colonne existant (`journal-entry-form-col-debit` ou `-credit`) ; la clé `journal-entries-fx-amount-label` n'est plus employée à cet endroit (à vérifier par grep : si plus aucun emploi, la retirer des quatre catalogues et recompter `sitesTotal`).
- **D4 — `scope="col"`** sur les quatre `<th>` à intitulé ; **la cellule vide `:1040` n'en prend pas** (aucun intitulé à rattacher) ; son nom accessible éventuel est hors périmètre.
- **D5 — Alignement** : `tabular-nums text-right` **toujours** ; `border-destructive` s'y **ajoute** quand le champ est refusé.

## Critères d'acceptation

1. **AC1** — Chaque champ Débit (resp. Crédit) d'une ligne en CHF a pour nom accessible « Débit, ligne N » (resp. « Crédit, ligne N »), N = indice + 1 ; texte localisé dans les quatre locales (FR, DE, IT, EN).
2. **AC2** — Les `<th>` Compte, Débit, Crédit et Compte analytique portent `scope="col"` ; la cellule vide des boutons n'en porte pas.
3. **AC3** — Les deux champs d'une ligne en devise étrangère portent des noms **distincts** : le sens, la ligne et la devise (« Débit, ligne N (USD) » et « Crédit, ligne N (USD) »).
4. **AC4** — Un champ de montant refusé (`amountFlagged`) porte `aria-invalid="true"` ; un champ lisible ou vide ne porte pas l'attribut (absent ou `"false"`, un seul parti pris, testé).
5. **AC5** — Un champ refusé porte `aria-describedby` désignant l'`id` du message de la ligne (`journal-entry-line-amount-problem-{i}`, posé sur la cellule `data-testid="journal-entry-line-amount-ambiguous"` ou `-unreadable`) ; l'`id` existe dans le document ; le champ lisible de la même ligne ne le désigne pas.
6. **AC6** — Un champ refusé **garde** `tabular-nums` et `text-right` et **ajoute** `border-destructive` ; un champ lisible n'a pas `border-destructive`.
7. **AC7** — Rien d'autre ne change : `data-testid` inchangés, `placeholder="0.00"` conservé (des tests existants y cherchent les champs), aucune clé i18n existante modifiée, la règle d'ambiguïté et les messages inchangés.

## Tâches (tests d'abord)

1. **Étape 0** : brancher depuis `epic/107-nettoyage-0270` (`story/107-2-saisie-ecriture-accessibilite`) ; **relire `origin/pr-1997`** (`git diff origin/main...origin/pr-1997 -- frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`) : la PR de Beat touche ce fichier en une vingtaine de blocs, dont les lignes d'écriture (`withUid`) ; noter si elle est dans `main` et relire les numéros de cette fiche ; `grep -rn 'getByLabelText\|getByRole\|getAllByLabelText' frontend/src/lib/features/journal-entries frontend/tests/e2e/journal-entries.spec.ts` pour repérer un test qui chercherait les champs par un nom (aucun n'est attendu : ils sont trouvés par `data-testid` ou `placeholder`).
2. **Test d'abord** : `frontend/src/lib/features/journal-entries/JournalEntryForm.a11y.test.ts`, sur le modèle de `JournalEntryForm.partial-line.test.ts` (mêmes `vi.mock`, mais un `i18nMsg` qui **interpole** `args`, comme `JournalEntryForm.fx.test.ts:16`) : AC1 (`getByLabelText('Débit, ligne 1')` rend le champ `journal-entry-line-debit-0`), AC2, AC3 (avec une ligne en devise : `JournalEntryForm.fx.test.ts` donne le montage), AC4 à AC6 (saisie `1.234`, `abc`, puis `12x4` ; relecture après correction : l'attribut disparaît). **Rouge d'abord**, journalisé.
3. **i18n** : trois clés (`journal-entry-form-line-debit-label`, `journal-entry-form-line-credit-label`, `journal-entry-form-line-fx-label`, à côté de `journal-entry-form-col-debit`, `messages.ftl:336`) dans les quatre locales ; **recompter `sitesTotal`** (`frontend/src/lib/shared/i18n-keys.test.ts:1498` à `9d8340f3d`) depuis la source, après avoir repris `main`.
4. **Svelte** : `aria-label` des deux champs (`:1110`, `:1121`) et des deux champs en devise (`:1094`) ; `scope="col"` aux quatre `<th>` ; `aria-invalid` et `aria-describedby` des deux champs CHF ; `id` sur les deux cellules de message (`:1281`, `:1294`) ; la classe `tabular-nums text-right` hors du ternaire, `border-destructive` seul dans la branche refusée.
5. **Manuel** : voir ci-dessous.
6. **Recette visuelle** (CLAUDE.md : toute story qui modifie un contrôle visible) : captures, thème clair, base de démonstration, **hors dépôt** (`/home/gcorbaz/devel/kesh-gate-logs/e107/`), des états touchés : ligne vide ; montant `1.234` (ambigu) ; montant `12x4` (illisible) ; montant corrigé ; ligne en devise ; `scope` (sans capture : lecture de l'arbre d'accessibilité du navigateur, copie dans le journal). Joindre les captures au Dev Agent Record et au prompt de la revue.
7. **Gates** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`, puis (la suite Rust lit les catalogues) `scripts/test-fast.sh` ; E2E complet à l'heure réelle au dernier commit de code (`docs/testing.md` § *Prérequis Playwright local*), `LANG=fr_CH.UTF-8` ; la spec `journal-entries.spec.ts` cible par `data-testid` (garde `e2e-selecteurs-traduits.test.ts`).

## Mutations (doivent faire rougir `JournalEntryForm.a11y.test.ts`)

- **M1** : retirer l'`aria-label` du champ Débit CHF → AC1 rouge.
- **M2** : intervertir les deux clés (le champ Débit dit « Crédit ») → AC1 rouge.
- **M3** : `N = i` au lieu de `i + 1` → AC1 rouge (ligne 0).
- **M4** : retirer `scope="col"` d'un `<th>` → AC2 rouge.
- **M5** : même nom pour les deux champs en devise (la clé de `:1094` reprise) → AC3 rouge.
- **M6** : retirer `aria-invalid` → AC4 rouge ; **M6'** : le poser sur tous les champs → AC4 rouge (un champ lisible).
- **M7** : `aria-describedby` vers un `id` absent ou mal orthographié → AC5 rouge (l'`id` doit exister).
- **M8** : remettre le ternaire d'origine (`border-destructive` **ou** `tabular-nums text-right`) → AC6 rouge.

## Manuel

Règle visible à écrire **une seule fois**, au chapitre *Écritures comptables*, à l'endroit qui décrit déjà le montant refusé (`docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex:21`, la puce « Montant ») : (a) **un champ de montant refusé** prend une bordure rouge, reste aligné à droite, est annoncé « invalide » par un lecteur d'écran et lit le message affiché sous la ligne ; (b) **chaque champ de montant est annoncé « Débit, ligne N » ou « Crédit, ligne N »**. Une phrase, sans répéter le texte des messages (déjà là). Aucune autre règle neuve : le comportement fonctionnel (refus, bornes, ambiguïté) est inchangé. `.tex` seulement ; les PDF se régénèrent à la release. Vérifier le manuel **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : aucun passage ne décrit « la bordure rouge » comme seul signal. Consigne de Guy du 2026-12-15 : pas de répétition (le chapitre des factures, qui n'a pas ce champ, ne reçoit rien).

## Angles morts assumés

- **Le montant d'une ligne en devise refusé** (`foreignLineProblem`, `fx-lines.ts`) : même famille, autre mécanisme (message de ligne `lineRefusals[i]`, `:1253-1275`) ; **non traité**, à tracer en issue si la recette le montre (« on trace toujours »).
- **La cellule vide des boutons** (`:1040`) : sans intitulé, hors périmètre.
- **L'annonce à la frappe** : `aria-describedby` ne se relit qu'au passage du focus ; aucune région vive n'est ajoutée (pas de lecture automatique à chaque frappe, jugée gênante).
- **Un seul message par ligne** pour le débit et le crédit : l'utilisateur n'entend pas lequel des deux champs est en cause si les deux le sont ; le message de la ligne est celui du premier mal lu (`lineAmountProblem`, ambigu prioritaire). Inchangé.

## Notes de version

*Corrigé* — Saisie d'écriture : les champs de montant sont annoncés « Débit, ligne N » et « Crédit, ligne N » par un lecteur d'écran, un montant refusé est signalé comme invalide avec son message, et le champ garde son alignement à droite. (refs #1891, #1892)

## Dev Notes

- **Recoupement** : `JournalEntryForm.svelte` est aussi touché par la PR #1997 (`origin/pr-1997`) ; le second arrivé dans `main` résout, en gardant les deux intentions ; relire la branche de release avant de poser le patch.
- **Axes de la revue (à nommer dans chaque prompt de passe)** : chaque attribut contre sa mutation ; la propagation (`grep -n "'0.00'\|0\.00" frontend/src` des champs de montant d'autres écrans : hors périmètre, mais à lister) ; **le manuel** (`docs/manual/`, PDF compris, aplati) ; les quatre locales ; axes exercés et non exercés déclarés.

## Change Log

- 2026-12-16 — Fiche rédigée (Opus 5.5) ; #1892 : le message existe déjà (`:1279-1304`), seul le lien manque ; #1891 : les champs en devise portent un nom identique pour les deux sens (même défaut, traité à l'AC3) ; une story proposée pour les deux issues.
