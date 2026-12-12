# Story 56-1 — revue de code P1 (complète, trois lentilles)

Contexte frais. **Lecture seule** : n'écris, ne modifie, ne commite rien dans le dépôt ; n'exécute aucun script mutant
(`scripts/prepare-release.sh`, `npm install`, `git commit`, `git stash`…), ni `gh` ; ne lance ni serveur ni base. Tu peux
lancer des lectures (`git diff`, `git show`, `grep`, `Read`). Ton seul fichier écrit est ton rapport :
`$GATE_LOGS/s56-dev2/revue-56-1/rapport-p<N>.md`.

Dépôt : `le worktree de l'epic (donné par l'orchestrateur)`. Diff de la story (aplati) :
`git diff <BASE> <HEAD> -- . ':(exclude)_bmad-output'` (bornes données par l'orchestrateur). La fiche :
`_bmad-output/implementation-artifacts/56-1-grand-livre-surligne-l-ecriture.md` (critères, Dev Agent Record) ; le fichier
d'epic : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md` (D1 à D4, D11). Règles : `CLAUDE.md`.

## Trois lentilles

1. **Chasseur aveugle** : le diff seul, sans la fiche — défauts de code, régressions, erreurs de bord, concurrence (réponses
   en vol, `navigating`, effets Svelte 5), sécurité (paramètres d'URL, entiers), SQL (position de l'écriture, `offset`).
2. **Chasseur des cas limites** : chaque branche et borne — `focusEntryId` absent, invalide, hors compte, hors période,
   plusieurs comptes ; `offset` 0, au bout ; boutons « précédentes/suivantes » qui disparaissent ; solde progressif ;
   ruptures d'exercice ; clé d'URL vs clé de requête ; rapport périmé à l'écran ; `prefers-reduced-motion`.
3. **Auditeur des critères** : chaque AC (AC-1 à AC-14, AC-S1 à AC-S5 ; AC-15 est renvoyée à la 56-5) contre le code et
   ses tests : est-il fait, et le test tue-t-il la mutation qu'il nomme ? Le **manuel** (`docs/manual/fr/user-manual.tex`,
   § *Grand livre*) et `docs/api-external.md` disent-ils vrai contre le code ? (Le PDF n'est pas régénéré dans cette
   branche : contrôle le `.tex`.) Le Dev Agent Record affirme-t-il seulement ce qui a tourné ?

Vérifie toute affirmation « absent » ou « présent » par `grep -nF` avant de la rapporter.

## Rapport

Pour chaque finding : identifiant (R1-n), sévérité (CRITICAL, HIGH, MEDIUM, LOW), lentille, `fichier:ligne`, constat,
extrait lu, correctif proposé, et s'il touche la production. Puis la liste des axes **exercés** et **non exercés** par
lentille. Un « 0 » sans cette liste ne compte pas. Décompte C/H/M/L à la fin.
