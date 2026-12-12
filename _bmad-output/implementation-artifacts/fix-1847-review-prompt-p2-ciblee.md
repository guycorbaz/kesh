# fix-1847 — revue de code, P2 ciblée (Haiku, contexte frais, une lentille)

Lentille unique : **la remédiation de la revue P1 (`ac05f2594` et `cdead5876`) ferme-t-elle L1 et L2 sans rien casser ?** Lis le rapport `/home/gcorbaz/devel/kesh-gate-logs/fix1847/review-P1.md`, le diff aplati `/home/gcorbaz/devel/kesh-gate-logs/fix1847/diff-P1-remediation.diff` (de `0ad094472` à `cdead5876`) et la fiche `_bmad-output/implementation-artifacts/fix-1847-nom-sauvegarde.md` (worktree `/home/gcorbaz/devel/kesh-fix1847`).

Points : (1) `nom_societe_ou_repli` (`crates/kesh-api/src/routes/admin.rs`) a-t-il exactement le comportement de l'ancien `match` (mêmes cas, même repli `installation`, mêmes `tracing::warn!`), et l'export ne peut-il toujours pas échouer à cause de la lecture du nom ? L'ordre verrou → lecture → `remplir` est-il intact ? (2) Le test `nom_societe_ou_repli_trois_issues` couvre-t-il les quatre cas annoncés, et la mutation M10 (`mutations.log`) est-elle crédible ? (3) R1264 de `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex` (chemin à vérifier) dit-il juste, comparé au code de `slugify_max`, sur les tirets finaux et le tiret initial ?

Garde-fou : toute affirmation d'absence ou de présence se prouve par `grep -nF "<chaîne>" <fichier>` copié ; sinon, le constat ne compte pas.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni `cargo`, ni `npm`, ni docker, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

Classe CRITICAL / HIGH / MEDIUM / LOW. Déclare les axes exercés et non exercés. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/fix1847/review-P2.md`. Réponse finale : bilan en huit lignes.
