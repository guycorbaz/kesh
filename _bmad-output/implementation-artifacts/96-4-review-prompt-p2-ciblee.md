# Prompt — revue de code P2 de la story 96-4, passe ciblée

Passe ciblée, contexte frais, en français, sur la seule remédiation de la P1 : `git diff 481c6c2a9..b9f97e1e1`. La P1 (Opus) a rendu 0/0/0/6 ; son rapport est dans `kesh-gate-logs/e96/96-4/revue-P1.md`, à lire **après** ta propre lecture du diff.

## Axes, chacun à déclarer exercé ou non exercé

1. Le diff de `frontend/src/routes/(app)/bank-accounts/+page.svelte` ne change-t-il que des commentaires ? Disent-ils vrai au code (`reloadSeq`, `toggleAndReload`, deux bascules cliquées de suite) ?
2. Les tests : le clic natif `b.click()` et l'assertion « aucune lecture n'est partie » prouvent-ils quelque chose de plus que l'attribut `disabled` ? Le test retiré était-il couvert par M9 ?
3. Décomptes de la fiche : recompte les tests du fichier `bank-accounts-conflict-page.test.ts` avant et après (`it.each` compris).
4. Manuel : le paragraphe de `comptes-bancaires.tex` est-il vrai pour les six gestes, clair, sans mention de version ? Le PDF `user-manual.pdf`, aplati par `pdftotext f - | tr '\n' ' ' | tr -s ' '`, n'est pas régénéré sur la branche : vérifie seulement qu'aucun autre passage ne le contredit.
5. Captures `kesh-gate-logs/e96/96-4/capture/` : regarde-les ; les deux boutons sont-ils visiblement inactifs ?

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, axes exercés ou non.
