# 101-9c — prompt de la validation P4, passe ciblée (Haiku, contexte frais)

Dépôt : le worktree de la story (branche story/101-9-ecart-facture-seule). Lecture seule : tu n'écris que ton rapport `validation-P4-ciblee-9c.md` dans le dossier des rapports qu'on te donne. Interdits : aucune modification du dépôt, aucun commit, aucune commande git qui écrit (ni fetch), aucune commande `gh` qui écrit, ni `scripts/prepare-release.sh` ni aucun script mutant, ni npm, ni cargo, ni docker, jamais pkill/killall.

**Une seule lentille, sur le seul commit `bd8eadbbf`**, partie de la fiche `_bmad-output/implementation-artifacts/101-9c-liste-propositions-ecart.md` : diff aplati dans le dossier des rapports, `diff-bd8eadbbf-9c.diff`. Lis aussi le rapport `validation-P3-9c.md` (les findings que ce commit remédie) et la fiche entière pour le contexte.

Lentille : **chaque correction du commit est-elle juste au code, complète dans la fiche (AC, tâches, tests, mutations, section manuel, notes de version), et sans contradiction neuve ni promesse que le code ne tiendra pas ?** Vérifie au code chaque référence que le commit ajoute ou change (`grep -nF` simple, sortie copiée ; jamais de grep avec un contexte borné obligatoire).

Pour tout finding CRITICAL ou HIGH qui affirme une absence, la preuve `grep -nF` est obligatoire. Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête ; liste des axes exercés et non exercés.
