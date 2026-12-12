# fix-2074 — validation P4 ciblée (Sonnet, contexte frais, une lentille)

Lentille unique : **la remédiation `87fbfd598` de la validation P3 ferme-t-elle M-1 et L-1 à L-9 sans rien introduire de faux ?**
Lis le rapport `/home/gcorbaz/devel/kesh-gate-logs/fix2074/validation-P3.md`, le diff de ce seul commit
`/home/gcorbaz/devel/kesh-gate-logs/fix2074/diff-P3-remediation.diff`, et la fiche
`_bmad-output/implementation-artifacts/fix-2074-recherche-arobase.md` (worktree `/home/gcorbaz/devel/kesh-fix2074`).

Pour chaque constat : fermé / en partie / non. Priorité : (1) M-1 — la phrase des contacts sur l'IDE s'accorde-t-elle avec
`docs/manual/fr/…/carnet-d-adresses.tex:73-78` et avec `crates/kesh-db/src/repositories/contacts.rs:191-196` ? (2) toute
phrase de manuel neuve ou réécrite dans ce commit est-elle vraie au code (citer la ligne) et sans jargon ? (3) les témoins de
L-2 font-ils mourir la mutation de `escape_like` chez les contacts ? (4) L-7 : la phrase du rapprochement est-elle juste, et
#2076 seulement citée ? (5) L-9 : la fiche n'affirme-t-elle plus rien d'invérifié sur les préfixes courts ?

Garde-fou : toute affirmation d'absence ou de présence se prouve par `grep -nF "<chaîne>" <fichier>` copié.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni `cargo`, ni `npm`, ni docker, ni script mutant, ni `gh` qui
écrit ; jamais de pkill/killall.

Classe CRITICAL / HIGH / MEDIUM / LOW. Déclare les axes exercés et non exercés. Rapport :
`/home/gcorbaz/devel/kesh-gate-logs/fix2074/validation-P4.md`. Réponse finale : bilan en huit lignes.
