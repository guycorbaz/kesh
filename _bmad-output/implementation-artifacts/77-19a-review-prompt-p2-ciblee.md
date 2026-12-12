# 77-19a — revue de code, P2 ciblée (Sonnet, contexte frais, une lentille)

Lentille unique : **la remédiation `73227cc88` de la revue P1 ferme-t-elle M1 à M4 et L1 à L8 sans rien introduire de faux ni
abîmer le texte ?** Lis le rapport `/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/revue-P1.md`, le diff aplati de la
remédiation `/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/diff-P1-remediation.diff` (de `aa6739982` à `73227cc88`) et la fiche
`_bmad-output/implementation-artifacts/77-19a-admin-premier-acces.md` (worktree `/home/gcorbaz/devel/kesh-77-19`).

Pour chaque constat : fermé / en partie / non. En priorité :
1. **Chaque phrase neuve est vraie au code**, ligne citée : changement de son mot de passe par l'administrateur (icône clé de sa
   ligne, `frontend/src/routes/(app)/…/users/+page.svelte` vers 343, `reset_password` de `crates/kesh-api/src/routes/users.rs` :
   ses sessions sont-elles bien fermées ?) ; voie d'un non-administrateur ; S3 (écriture du mot de passe et de l'audit,
   `bootstrap.rs:319-345`, rien à annuler, quoi faire après) ; R1521, R1524 ; S9 (`.env`, `localhost`).
2. **Le texte n'est pas abîmé** : une partie des `.tex` a été éditée par script et `sed`. Cherche dans le diff les lignes cassées,
   doublées, tronquées, les accolades ou environnements LaTeX déséquilibrés, les marqueurs `% R…` placés au milieu d'une phrase,
   les changements hors des sections visées (S4-S8b ne doivent pas bouger, hormis la fermeture et la réouverture du cadre en
   trois parties).
3. **M4** : la note des chapitres réécrits et le cadre en trois parties disent-ils juste ce qui est réécrit ?
4. Marqueurs : `R1309` et les autres, uniques dans le dépôt (`grep -rn`), décompte de l'inventaire juste.
5. « Cliquez sur Créer » sort deux fois dans le PDF : les deux occurrences sont-elles justes ?

Garde-fou : toute affirmation d'absence ou de présence se prouve par `grep -nF "<chaîne>" <fichier>` copié.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni `cargo`, ni `npm`, ni docker, ni script mutant, ni `gh` qui
écrit ; `make admin` seulement sur une copie de `docs/manual` sous ton répertoire temporaire ; jamais de pkill/killall.

Classe CRITICAL / HIGH / MEDIUM / LOW. Déclare les axes exercés et non exercés. Rapport :
`/home/gcorbaz/devel/kesh-gate-logs/e77/77-19a/revue-P2.md`. Réponse finale : bilan en huit lignes.
