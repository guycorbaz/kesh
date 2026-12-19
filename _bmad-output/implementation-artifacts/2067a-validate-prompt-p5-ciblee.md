# 2067a — validation de la fiche, P5 ciblée (Haiku, contexte frais, une lentille)

Lentille unique : **la remédiation `47d36b907` de la P4 a-t-elle fermé ses constats sans en créer ?** Lis la fiche `_bmad-output/implementation-artifacts/2067a-rester-connecte-serveur.md` (worktree `/home/gcorbaz/devel/kesh-2067`, branche `story/2067-rester-connecte`), le diff aplati de cette seule remédiation `/home/gcorbaz/devel/kesh-gate-logs/s2067/diff-2067a-P4-remediation.diff`, et le rapport `/home/gcorbaz/devel/kesh-gate-logs/s2067/validation-2067a-P4.md` (M1, M2, L1-L10).

Pour chaque constat de la P4 : fermé / en partie / non, ligne de la fiche citée. Puis ce que la remédiation a introduit, en priorité : (1) M1 — plus aucune phrase destinée au manuel ou aux notes de version ne promet une coupure « immédiate » ou « aussitôt » des sessions (les trois occurrences restantes sont-elles bien hors texte destiné au manuel ?), et la durée de validité d'un jeton déjà émis est-elle juste (`crates/kesh-api/src/config.rs` vers 739-756, lu au code) ? (2) M2 — le test T-17c `coupure_atomique` à panne injectée : le motif cité (`crates/kesh-api/tests/auth_audit_e2e.rs` vers 257 et 497, lu au code) est-il réellement transposable, le test rougit-il sous M16 (révocation hors transaction) dans ses deux cas, et le trigger est-il retiré ou isolé par la base éphémère du test ? (3) L5/L6 — la 2067a ne nomme plus la case (#2073).

Garde-fou : toute affirmation d'absence ou de présence se prouve par `grep -nF "<chaîne>" <fichier>` copié ; sinon, le constat ne compte pas.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

Classe CRITICAL / HIGH / MEDIUM / LOW. Déclare les axes exercés et non exercés. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/s2067/validation-2067a-P5.md`. Réponse finale : bilan en huit lignes.
