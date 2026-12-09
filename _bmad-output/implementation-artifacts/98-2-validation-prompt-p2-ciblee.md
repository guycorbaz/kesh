# Prompt — validation P2 de la fiche `98-2-couleurs-filets-et-contrastes`, passe ciblée

Tu valides, **en lecture seule**, le **seul commit de remédiation de la P1** de la fiche 98-2 de Kesh (SvelteKit 5, Tailwind 4.2.2) : le dernier commit non-fusion de la branche `story/98-2-couleurs-filets-et-contrastes`, donné par l'orchestrateur. Il ne touche que la fiche, ce prompt, `sprint-status.yaml` et le fichier d'epic 98.

- **Modèle : Haiku**, contexte frais, une seule lentille. La P1 était complète, par Sonnet (0/0/1/4). Le patch est local : une règle de base d'`app.css` ajoutée à C-5, le reste est du texte ; aucune règle métier, aucun module de production de plus.
- **Worktree** : donné par l'orchestrateur, en chemin absolu. Rapport en français, aucun sous-agent.
- **Lis d'abord** : `CLAUDE.md`, § *Review Iteration Rule* (passe ciblée, grep ground-truth, ensemble clos, cas rares) ; la fiche entière ; le diff du commit (`git show <commit>`) ; `frontend/src/app.css`.

## Interdits

Aucun fichier écrit hors de ton rapport. Ni `cargo`, ni `npm` / `npx`, ni `make`, ni aucun `scripts/*` (dont `scripts/prepare-release.sh`), ni `docker`, `mariadb`, `sqlx`, `curl`, `wget` ; ni `git add`, `commit`, `checkout`, `stash`, `restore`, `reset`, `push`, `worktree` ; ni `gh` en écriture ; ni `sed -i`, `perl -pi`, `tee`, `>`, `>>` vers un fichier ; ni `pkill`, `killall`. Permis : `git log|show|diff|grep`, `grep`, `sed -n`, `cat`, `pdftotext … -` en tube, `python3 -c`, et `node --input-type=module -e` sans écriture, sur un `node_modules` déjà présent.

## Lentille : la remédiation dit-elle vrai, et ne casse-t-elle rien ?

1. **La règle des contours colorés** (C-5) : `:where(button, a):is(.text-primary, .text-destructive) { border-color: currentColor; }`, couche `base`. Bat-elle la règle du gris (`*`) ? Cède-t-elle à `border-border`, `border-transparent`, `border-warning`, `focus-visible:border-ring` ? Cherche le cas où elle agit à tort.
2. **L'inventaire clos** : recompte par une méthode à toi les `<button>` et `<a>` qui portent `text-primary` ou `text-destructive` en mot entier (94, dont 13 à bordure sans couleur : 7 bleus, 6 rouges). Une balise tient souvent sur plusieurs lignes : un `grep` d'une ligne ne suffit pas. Relis les 13 lignes citées. Cherche les sites **non résolus** : constante de classe, `class:`, `linkClass`, `buttonVariants`, `<Button class=…>`.
3. **Cohérence de la fiche** : C-5, AC2, AC9, les deux tableaux d'effets, T2 et T7 disent-ils la même chose ? Reste-t-il une phrase qui fait passer ces treize contours au gris ? Le test d'AC9 rougit-il bien si l'on retire la règle ? La vue du lot de paiement est-elle réalisable (états du lot, rôle) ?
4. **Les points écartés de V1-2** : aucune branche de l'Epic 95 ne modifie `invoice-helpers.ts` ; les Epics 89 et 90 sont déjà dans `main`. Vérifie par `git diff --name-only origin/main...<branche>` et `git diff origin/main <branche> -- <fichier>`. Les recoupements ajoutés (Epics 80 et 96) sont-ils exacts ?
5. **Les LOW** : angle mort « Partiellement payée », raison de C-6 (recalcule 5,69, 1,12 et 1,25), `placeholder:` (5,94), `jetonDans`, titre de test de T5, commande de l'étape 0.
6. **Manuel, PDF compris** : une phrase de `docs/manual/fr/chapitres/utilisateur/` ou du PDF aplati (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`) parle-t-elle du contour ou de la couleur des boutons d'un lot de paiement ou d'une facture fournisseur ? La remédiation la contredit-elle ?
7. **Formes** : clé et statut de `sprint-status.yaml` par un parseur YAML ; fichier d'epic cohérent ; aucun chemin personnel ; aucun mot-clé de fermeture dans les commits.

## Rapport

Au chemin donné par l'orchestrateur. Par finding : identifiant `V2-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), axe, constat **avec la ligne lue citée**, conséquence, remède. Tout finding qui affirme une absence porte sa commande `grep -nF` et sa sortie. Un cas rare sans effet sur les comptes ni les données se propose en angle mort.

En fin de rapport : décompte par sévérité, recompté ; **axes exercés et non exercés**, avec la raison ; commandes lancées. Un « 0 finding » sans cette liste ne compte pas comme passe.
