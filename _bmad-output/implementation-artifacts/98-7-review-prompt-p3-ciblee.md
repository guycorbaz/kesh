# 98-7 — prompt de la revue de code P3, passe ciblée (Haiku)

Passe ciblée, contexte frais, en français, sur le **seul commit `ef73e9f3a`** (`git show ef73e9f3a`) : variante simple décidée par Guy le 2026-12-11 pour le M1 de la revue P2 (bouton de fermeture des toasts revenu à 20 px, écart AC9 déclaré). Rapport P2 : `review-P2.md` dans le dossier des rapports, à lire APRÈS le diff. Lis `CLAUDE.md` § Review Iteration Rule avant.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `npm`, ni Playwright, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall.

## Lentille unique : le retour à 20 px ne laisse rien derrière lui

Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ :
1. `frontend/src/app.css` : la règle retirée était la seule qui agrandissait le bouton de fermeture ; rien d'autre du fichier n'a changé ; aucune autre règle ne vise encore ce bouton (`grep -nF "close-button"`, `data-close-button`, `--kesh-target-min-height`).
2. Fiche : AC9 déclaré dans « Écarts à la charte » avec sa raison ; L4 écrit sans objet ; aucune autre phrase de la fiche ne promet encore 32 ou 44 px (greppe `32 px`, `44 px`, `target-min`).
3. Manuel (`docs/manual/fr/`) : aucune phrase sur la taille du bouton.
4. Captures (dossier des captures) : 1b, 2, 3 montrent la croix de 20 px et l'icône d'erreur dégagée.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `review-P3-ciblee.md` dans le dossier des rapports. Réponse finale : le bilan en cinq lignes.
