# 98-7 — prompt de la validation P4, passe ciblée (Haiku)

Passe ciblée, contexte frais, en français, sur le **seul commit `1ea0008ae`** (remédiation de la P3 : `git show 1ea0008ae`). Dépôt : /home/gcorbaz/devel/kesh-98-7. Lis `CLAUDE.md` (§ Review Iteration Rule) avant. LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall.

Contexte : la P3 (Opus) avait rendu 0/0/1/6 (`/home/gcorbaz/devel/kesh-gate-logs/e100/98-7/validation-P3.md`, à lire **après** ta lecture du diff). M1 (retour du focus après la fermeture d'un toast au clavier) a recyclé ; Guy a retenu le 2026-12-11 la **variante simple, sans code** : Kesh ne promet plus le retour du focus.

## Lentille unique : la promesse et sa preuve

Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ :
1. Plus aucune phrase de la fiche ne promet le retour du focus (AC, tâches, E2E, règle du manuel, recette, notes de version). Preuve : `grep -nF` des formes (« focus revient », « rend le focus », « retour du focus », « revient à l'élément ») sur la fiche, sortie copiée ; les entrées passées du Change Log ne comptent pas.
2. C-5 : la cause écrite est exacte au code de `svelte-sonner` (`/home/gcorbaz/devel/kesh/frontend/node_modules/svelte-sonner/dist/Toaster.svelte`, lignes citées par la fiche).
3. AC2 et E2E 3 sont cohérents entre eux et réalisables (l'E2E constate sans exiger ; le nombre de Tab est le même partout).
4. Les six LOW de la P3 sont corrigés comme la fiche le dit (L1 à L6), sans défaut né du correctif : décomptes recomptés depuis la source (inventaire de 19 fichiers du lot 98-7b, nombre de modules).
5. Le manuel (`docs/manual/fr/`) : la règle 5 que la fiche prévoit d'écrire est exacte ; aucun texte actuel du manuel, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne promet le retour du focus.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation d'absence ou de présence : sortie `grep -nF` copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-7/validation-P4-ciblee.md` (bilan chiffré, axes exercés et non exercés, constats). Réponse finale : le bilan en cinq lignes.
