# Prompt de la passe ciblée P3 — story 99-1 (#1370)

Passe **ciblée**, **modèle Haiku**, **contexte frais**, **une seule lentille** : le test ajouté par la remédiation de la revue P2, sur **le seul commit**
`1081d3cd1` (`git show 1081d3cd1 -- frontend`). Aucun code de production n'a changé dans ce commit ; la fiche et le manuel non plus (hors fiche : angle mort L-b).

## Lentille

Le test « un refus IDE de A arrive après l'ouverture de B : l'avertissement préventif de B reste affiché (M-L3b) », dans
`frontend/src/routes/(app)/contacts/contacts-conflict-page.test.ts`, prouve-t-il vraiment ce qu'il annonce ?

1. Sonde positive : l'avertissement `contact-duplicate-ide` de B est bien affiché, avec le nom du titulaire, **avant** le rejet de l'envoi de A.
2. Le rejet porte `IDE_ALREADY_EXISTS` après l'ouverture de B (le formulaire de A est fermé, `editSeq` a changé).
3. L'assertion finale lit l'avertissement **après** `notifyError` (le rejet a été traité) ; sans la garde `editSeq` des refus (`+page.svelte`, début du `catch` de `submitForm`), `ideHolder = null` l'efface : vérifie en lisant ce code (`grep -nF "ideHolder = null" "frontend/src/routes/(app)/contacts/+page.svelte"`).
4. Le `mockImplementation` de `listContactsMock` ne déborde pas sur les tests suivants (réinitialisé par le `beforeEach` ?).
5. Mutation M-L3b (retirer la garde `if (seq !== editSeq && …)` du `catch`) : le test rougit-il ? (Le Dev Agent Record dit : 1 test rouge.)

Grep de vérification obligatoire avant tout finding CRITICAL ou HIGH affirmant une absence : `grep -nF`.

## Interdits

Lecture seule : pas de `git commit`, `add`, `merge`, `merge-tree`, `checkout`, `switch`, `stash`, `reset`, `rebase`, `push`, `worktree` ; pas de `sed -i`, de
redirection ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `vitest`, `playwright`, `docker`, `make`, `curl` ; pas de `scripts/prepare-release.sh`
ni d'autre script mutant. Aucune écriture sur GitHub. Aucun sous-agent.

## Livrable

Le décompte C / H / M / L ; chaque finding avec fichier, ligne, extrait cité et correctif ; puis la liste des axes **exercés et non exercés** (un « 0 finding » sans cette liste
ne compte pas). Le manuel n'est pas concerné par ce commit : à déclarer comme axe non exercé, avec ce motif.
