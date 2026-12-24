# 77-19a — validation de la fiche, P5 ciblée (Haiku, contexte frais, une lentille)

Lentille unique : **le lot de LOW de la P4, corrigé en `9a9f81758`, est-il fermé sans rien casser ?** La P4 (Sonnet) a rendu 0 CRITICAL, 0 HIGH, 0 MEDIUM, 9 LOW. Lis la fiche `_bmad-output/implementation-artifacts/77-19a-admin-premier-acces.md` et son inventaire `77-19a-inventaire-regles.md` (worktree `/home/gcorbaz/devel/kesh-77-19`, branche `story/77-19-admin-premier-demarrage`), le diff aplati de cette seule remédiation `/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/diff-P4-remediation.diff`, et le rapport `/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/validation-P4.md` (L1-L9).

Pour chaque LOW : fermé / en partie / non, ligne de la fiche citée. Puis ce que la remédiation a introduit, en priorité : la scission de S12 en S12 « Les trois rôles » et S12b « Gérer les utilisateurs » (étiquette `sec:gerer-utilisateurs`, marqueurs R1510, R1515, R1516, R1518-R1526 : aucune règle perdue ni dupliquée, chaque marqueur attribué à une seule section, AC et compte des sections cohérents) ; les trois verbes Admin ajoutés au tableau des rôles (routes `crates/kesh-api/src/lib.rs` vers 435, 540, 599, sous `require_admin_role` : lis-les) ; la libération de R1517 et le repli du jeton à T5 ; les décomptes écrits (75 lignes, 61 D, 14 O, 15 omises, 37 marqueurs, 39 lignes « garde ») recomptés depuis l'inventaire.

Garde-fou : toute affirmation d'absence ou de présence se prouve par `grep -nF "<chaîne>" <fichier>` copié ; sinon, le constat ne compte pas.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni `make`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

Classe CRITICAL / HIGH / MEDIUM / LOW. Déclare les axes exercés et non exercés. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/validation-P5.md`. Réponse finale : bilan en huit lignes.
