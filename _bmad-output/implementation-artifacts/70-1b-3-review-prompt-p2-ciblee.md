# 70-1b-3 — prompt de la revue de code P2, passe ciblée (Sonnet)

Passe ciblée, contexte frais, en français, sur le **seul commit `4bea0edc0`** (`git show 4bea0edc0`), remédiation de la revue P1 (Opus, 0/0/1/5 ; rapport `review-P1.md` dans le dossier des rapports que l'orchestrateur te donne, à lire APRÈS ta lecture du diff). Lis `CLAUDE.md` § Review Iteration Rule avant.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `npm`, ni Playwright, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall.

## Lentille unique : la remédiation ne change rien d'autre que ce qu'elle dit

Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ :
1. `formulaireOccupe` : l'expression dérivée est exactement `submitting || conflictOpen || reloading || saisieGelee` ; les quatre sites qui l'emploient avaient bien cette condition avant (compare au diff), et aucun autre site n'a changé de sens.
2. Test de la couleur (L1) : rougit-il vraiment sans `messageCatalogueEchec` (mutations du Dev Agent Record) ; aucune assertion existante affaiblie.
3. E2E (L2, L3) : la route retenue est toujours libérée (même si `axe` échoue : `finally` ou équivalent), pas de délai fixe restant, l'assertion du `fieldset` est juste.
4. Manuel (L5) : l'exemple réécrit de `facturation.tex` dit que le prix dépend de la date de la facture, et rien d'autre du manuel ne dit le contraire.
5. Capture 07 (M1) : elle montre le bouton d'enregistrement grisé et « lecture des prix… ».

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `review-P2-ciblee.md` dans le dossier des rapports. Réponse finale : le bilan en cinq lignes.
