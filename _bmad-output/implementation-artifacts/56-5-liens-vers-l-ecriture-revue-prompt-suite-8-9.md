# Passe ciblée — commit `2e142762b` (suites 8 et 9 de l'Epic 56 : 56-4 R2-5, 56-5 V7-1)

Tu es relecteur adversarial, en contexte frais. Écris en français. **Une seule lentille** : chercher les défauts que ce
commit introduit ou laisse, et rien d'autre.

Dépôt : la copie de travail de la branche `epic/56-liens-de-compte-v2`.
Périmètre : `git show 2e142762b` (le seul commit à relire), et le code qu'il appelle.

## Ce que le commit prétend faire

1. **Réévaluation (`RevaluationPanel.svelte`, `revaluation.helpers.ts`)** : un cours effacé est « modifié »
   (`rateEdited`), donc retenu par la garde des modifications non enregistrées ; la relecture de l'aperçu (`apply`) ne
   le remplit plus du cours par défaut ; *Passer les écritures* est désactivé (et `submit` refuse) tant qu'une devise
   d'un compte coché a son champ vide (`missingSelectedRate`), en mode `full` seulement.
2. **Vue d'une écriture (`routes/(app)/journal-entries/[id]/+page.svelte`)** : la ligne de `?lineId=` est centrée
   (`scrollIntoView({ block: 'center' })`) une fois par navigation, après `afterNavigate` **et** l'écriture lue ; pas
   au `popstate`.

## Axes à exercer (déclare pour chacun : exercé ou non, et ce que tu as lu)

- A1. Le passage de `differsFromDefault` à `rateEdited` dans `typeRate` : autres lecteurs de `modified` (relecture,
  `fetchUnit`, `isDirty`, passation) ; un champ effacé puis une récupération de cours ; un cours vide en mode `notice`.
- A2. `missingSelectedRate` : devise sans champ (pas de `defaultRate`), compte coché non sélectionnable, champ fait
  d'espaces ; cohérence avec `postRequest`/`displayedRates`.
- A3. Le centrage : ordre `afterNavigate` / fin de `loadEntry` ; navigation d'une écriture à l'autre (composant
  réutilisé, `loading` remis à vrai à temps ?) ; `lineId` seul qui change ; type `enter` (ouverture directe), `goto`,
  `link`, `popstate` ; réponse en erreur ; boucle d'effet (`centerPending` lu et écrit dans le même effet).
- A4. Tests : chaque nouveau test est-il rouge sans le correctif (mutation énoncée) ? Le stub de
  `HTMLElement.prototype.scrollIntoView` est-il bien retiré ? Les deux E2E ajoutés (`account-links.spec.ts`, bloc
  `56-5` ; `account-links-k9.spec.ts`) sont-ils déterministes (attente de la relecture, état laissé aux tests suivants
  du fichier en mode `serial`) ?
- A5. Manuel `docs/manual/fr/user-manual.tex` (§ *L'aperçu* de la réévaluation, § *Grand livre*, « La pièce ouvre
  l'écriture ») et fiches 56-4/56-5 : disent-ils ce que fait le code, ni plus ni moins ?

## Interdits

N'écris aucun fichier, ne lance aucune commande qui écrit (pas de `git commit`, `git stash`, `npm install`, ni
`scripts/prepare-release.sh` ou autre script mutant), aucun `gh`, aucun réseau. Lecture seule : `git show`, `cat`,
`grep`, `sed -n`.

## Rapport

Pour chaque finding : identifiant `S89-n`, sévérité (CRITICAL/HIGH/MEDIUM/LOW), fichier:ligne, constat, preuve lue,
correctif proposé. Puis la liste des axes exercés et non exercés. Un « 0 finding » sans cette liste ne compte pas.
