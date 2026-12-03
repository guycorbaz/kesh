# Story 56-1 — revue de code P2 (ciblée, une lentille : chasseur de régressions)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant, ni
serveur, ni base. Seul fichier écrit : `$GATE_LOGS/s56-dev2/revue-56-1/rapport-p<N>.md`.

Objet : **la seule remédiation de la P1** (`$GATE_LOGS/s56-dev2/revue-56-1/rapport-p1.md`, 0/0/2/8), commits donnés par
l'orchestrateur. Pour chaque finding R1-1 à R1-10 : est-il réellement corrigé, le test neuf est-il rouge sans le
correctif (raisonne la mutation), et la remédiation introduit-elle un défaut neuf — état `displayedLedgerFocus` (cycle de
vie, réinitialisation, requête en vol, `loadMore`), estompage par clé (`fadedKey`, deux `requestAnimationFrame`,
démontage, `prefers-reduced-motion`), `aria-disabled` (clics réellement ignorés ? focus ?), titre d'`AccountLink`,
phrase du manuel (`.tex`) juste contre le code ? Vérifie toute affirmation « absent/présent » par `grep -nF`.

Rapport : findings (R2-n, sévérité, `fichier:ligne`, constat, extrait lu, correctif, touche-t-il la production), axes
exercés et non exercés, décompte C/H/M/L.
