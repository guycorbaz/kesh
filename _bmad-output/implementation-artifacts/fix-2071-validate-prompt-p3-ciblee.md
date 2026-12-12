# fix-2071 — validation de la fiche, P3 ciblée (Haiku, contexte frais, une lentille)

Lentille unique : **la remédiation `00fc164bd` de la P2 a-t-elle fermé ses constats sans en créer ?** Lis la fiche `_bmad-output/implementation-artifacts/fix-2071-suppression-niveau-rappel.md` (worktree `/home/gcorbaz/devel/kesh-fix2071`), le diff aplati de cette seule remédiation `/home/gcorbaz/devel/kesh-gate-logs/fix2071/diff-P2-remediation.diff`, et le rapport `/home/gcorbaz/devel/kesh-gate-logs/fix2071/validation-P2.md` (M1, M2, L1-L8).

Pour chaque constat de la P2 : fermé / en partie / non, ligne de la fiche citée. Puis ce que la remédiation a introduit, en priorité : (1) les jeux d'essai à historique complet (AC3, AC3-M, AC4) et la mutation (l) — chaque test rougit-il bien sous sa mutation, compte tenu de la règle close « facture validée non payée, suspendues comprises, au niveau courant c = MAX des rappels non annulés, avec K <= c < M » et « modèles des niveaux K à M » ? calcule-le à la main pour K=2, M=3 ; (2) la fenêtre de concurrence (Prémisse 10, Angles morts, R1290) contre `crates/kesh-api/src/routes/invoice_email.rs` vers 709-715, 1233, 1365-1368, lus au code : l'affirmation « aucun effet sur les frais ni les écritures » est-elle vraie ? (3) le texte que la 77-19b devra reprendre (Recoupements) est-il cohérent avec R1286-R1297 ?

Décisions closes, à ne pas rouvrir : Q1-Q5.

Garde-fou : toute affirmation d'absence ou de présence se prouve par `grep -nF "<chaîne>" <fichier>` copié ; sinon, le constat ne compte pas.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

Classe CRITICAL / HIGH / MEDIUM / LOW. Déclare les axes exercés et non exercés. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/fix2071/validation-P3.md`. Réponse finale : bilan en huit lignes.
