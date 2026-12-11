# 98-5 — prompt de la validation P5, passe ciblée (Haiku)

Passe ciblée, contexte frais, en français, sur le **seul commit `0447a05f3`** (`git show 0447a05f3`), qui corrige les quatre LOW de la validation P4 (rapport `validation-P4.md` dans le dossier des rapports, à lire APRÈS le diff). Fiche : `_bmad-output/implementation-artifacts/98-5-formulaire-qui-dit-ou-corriger.md`. Lis `CLAUDE.md` § Review Iteration Rule avant.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `npm`, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall.

## Lentille unique : le focus et Échap

Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ :
1. Échap : écouteur sur le `<form>` du panneau, sans effet hors du panneau ; AC8, test, angle mort et les deux lignes du manuel disent la même chose.
2. Retour du focus après Annuler et Échap au bouton d'origine (`event.currentTarget` retenu dans `openCreate`/`openEdit`, repli sur « Nouveau ») ; après un enregistrement réussi, toujours « Nouveau » (décision Q6) : aucune contradiction entre ces deux règles dans la fiche ; tests et mutations qui les prouvent.
3. Écart FO10 déclaré, cohérent avec NA7 et Q6.
4. Tâche du manuel : R002 (l. 31), l. 56, replis `i18nMsg` (`+page.svelte:209, 213` : relis-les au code).

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `validation-P5-ciblee.md` dans le dossier des rapports. Réponse finale : le bilan en cinq lignes.
