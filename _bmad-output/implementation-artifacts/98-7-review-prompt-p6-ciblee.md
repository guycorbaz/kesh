# 98-7 — prompt de la revue de code P6, passe ciblée (Sonnet, contexte frais)

Dépôt : le worktree de la story (branche story/98-7-erreurs-qui-restent). Lecture seule : tu n'écris que ton rapport `review-P6-ciblee.md` dans le dossier des rapports qu'on te donne. Interdits : aucune modification du dépôt, aucun commit, aucune commande git qui écrit (ni fetch), aucune commande `gh` qui écrit, ni `scripts/prepare-release.sh` ni aucun script mutant, ni docker ; tu peux lancer `npx vitest run src/lib/shared/utils/` depuis `frontend/` sous `scripts/mem-guard.sh` pour éprouver une hypothèse, rien d'autre ; jamais pkill/killall.

Contexte : la revue de code s'était close à `c4aaada5e`. Guy a décidé ensuite (Q7, variante A, 2026-12-11) qu'un toast d'erreur durable s'efface au **prochain clic sur un bouton**, hors boutons du toaster. Remédiation à relire, **une seule lentille**, diff aplati `c4aaada5e..0cd07277b` dans le dossier des rapports (`diff-q7-c4aaada5e-0cd07277b.diff`) ; commits de production : `7e2911567` (écouteur `click` en capture, remplace l'écouteur `submit` de `2b9663ba1`) et `ce2a1e45b` (`id` neuf par génération de clic, pour qu'une même erreur réémise après le clic s'affiche). Fiche : `_bmad-output/implementation-artifacts/98-7-erreurs-qui-restent.md` (décision Q7, AC1, AC12, angles morts, C-3). Lis le code de svelte-sonner 1.1.0 dans `frontend/node_modules/svelte-sonner` avant tout constat sur son comportement.

Lentille : **le mécanisme « effacer au clic » est-il juste et sans effet de bord ?** En particulier :
1. Quels clics effacent : `closest('button, [role="button"], input[type="submit"], input[type="button"]')` hors `[data-sonner-toaster]` — un clic dans un dialogue, un menu, une liste déroulante native, un lien stylé en bouton, un bouton désactivé (un `disabled` reçoit-il le clic ?), un clic de souris qui sélectionne du texte du toast.
2. Ordre : une erreur émise par le gestionnaire du même clic reste-t-elle (capture avant le gestionnaire, y compris pour un gestionnaire asynchrone) ? Entrée dans un `<form>` (clic synthétique sur le bouton d'envoi) : un seul effacement ?
3. `generationClic` : la déduplication d'un toast encore affiché tient-elle ; peut-elle produire deux toasts identiques visibles ; fuite ou débordement ; une erreur fermée par sa propre croix (angle mort C-3) est-elle correctement décrite ?
4. Tests : chacun rougirait-il sans le code qu'il garde (mutation mentale ou réelle sur copie hors arbre) ; aucun test vrai par construction.
5. Manuel (`docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex`, PDF compris s'il existe dans le dépôt, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible écrite, aucune promesse que le code ne tient pas ; fiche cohérente avec le code.

Pour tout finding CRITICAL ou HIGH qui affirme une absence, preuve `grep -nF` obligatoire. Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête ; liste des axes exercés et non exercés.

## Cette passe (P6)

**Le seul commit à relire est `3eaa819b5`** (remédiation de la P5 par l'orchestrateur ; diff aplati `diff-3eaa819b5.diff` dans le dossier des rapports ; rapports des P4 et P5 : `review-P4-ciblee.md`, `review-P5-ciblee.md`). Il ne touche aucun code de production : manuel (puce R5), C-6 de la fiche, un doc-comment. Lentille : chaque correction est-elle juste, complète (grep du symptôme sur le dépôt), et le test neuf rougirait-il sans `closest` ? Les axes 1 à 5 ci-dessus ne se rejouent que dans la mesure où ce commit les touche.
