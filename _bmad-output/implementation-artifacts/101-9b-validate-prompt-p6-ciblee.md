# 101-9b — prompt de la validation P6, passe ciblée (Sonnet, contexte frais)

Dépôt : le worktree de la story (branche story/101-9-ecart-facture-seule). Lecture seule : tu n'écris que ton rapport `validation-P6-ciblee-9b.md` dans le dossier des rapports qu'on te donne. Interdits : aucune modification du dépôt, aucun commit, aucune commande git qui écrit (ni fetch), aucune commande `gh` qui écrit, ni `scripts/prepare-release.sh` ni aucun script mutant, ni npm, ni cargo, ni docker, jamais pkill/killall.

**Une seule lentille, sur le seul commit `07cdb87db`**, partie de la fiche `_bmad-output/implementation-artifacts/101-9b-ecart-facture-seule.md` : diff aplati dans le dossier des rapports, `diff-07cdb87db-9b.diff`. Lis aussi les rapports `validation-P4-9b.md` et `validation-P5-ciblee-9b.md` (les findings que ce commit remédie) et la fiche entière pour le contexte.

Lentille : **chaque correction du commit est-elle juste au code, complète dans la fiche (AC, tâches, tests, mutations, section manuel, notes de version), et sans contradiction neuve ni promesse que le code ne tiendra pas ?** Vérifie au code chaque référence que le commit ajoute ou change (`grep -nF` simple, sortie copiée ; jamais de grep avec un contexte borné obligatoire).

Pour tout finding CRITICAL ou HIGH qui affirme une absence, la preuve `grep -nF` est obligatoire. Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête ; liste des axes exercés et non exercés.

Points propres à cette passe : (a) le statut `payment-timeout` repose-t-il sur la vraie forme de l'erreur du client (`frontend/src/lib/shared/utils/api-client.ts`, `toFetchApiError`, codes `TIMEOUT` et `NETWORK_ERROR`) ; un délai à l'étape 3 ou 4 (rattachement, solde) est-il traité ? (b) le texte unique d'`invoice-changed` est-il juste pour ses trois causes ? (c) `parseUnits` (`group-settlement.ts`) accepte-t-il les deux formes à comparer (`amountDue` du `GET`, `amountDueRaw` à 4 décimales) ? (d) les mutations M46 à M48 rougiraient-elles ?
