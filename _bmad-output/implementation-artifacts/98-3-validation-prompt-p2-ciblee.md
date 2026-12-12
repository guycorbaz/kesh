# Prompt — validation P2 de la fiche `98-3-gabarit-de-page`, passe ciblée

Tu valides, **en lecture seule**, le **seul commit de remédiation de la P1** de la fiche 98-3 de Kesh (SvelteKit 5, Tailwind 4) : le dernier commit non-fusion de la branche `story/98-3-gabarit-de-page`, donné par l'orchestrateur. Il ne touche que la fiche, ce prompt, `sprint-status.yaml` et le fichier d'epic 98.

- **Modèle : Sonnet**, contexte frais, une seule lentille. La P1 était complète, par Opus (0/0/3/5). Sonnet et non Haiku : la remédiation change plusieurs règles (plage au-delà d'une page, repli de la dernière page des Factures, garde lue par `svelte/compiler`, deux libellés neufs).
- **Worktree** : donné par l'orchestrateur, en chemin absolu. Rapport en français, aucun sous-agent.
- **Lis d'abord** : `CLAUDE.md`, § *Review Iteration Rule* (passe ciblée, grep ground-truth, ensemble clos, cas rares) ; la fiche entière ; le diff du commit (`git show <commit>`) ; la règle 8 de D1 au fichier d'epic ; `frontend/src/routes/(app)/audit-log/+page.svelte` (`audit-log-range`).

## Interdits

Aucun fichier écrit hors de ton rapport. Ni `cargo`, ni `npm` / `npx`, ni `make`, ni aucun `scripts/*` (dont `scripts/prepare-release.sh`), ni `docker`, `mariadb`, `sqlx`, `curl`, `wget` ; ni `git add`, `commit`, `checkout`, `stash`, `restore`, `reset`, `push`, `worktree` ; ni `gh` en écriture ; ni `sed -i`, `perl -pi`, `tee`, `>`, `>>` vers un fichier ; ni `pkill`, `killall`. Permis : `git log|show|diff|grep`, `grep`, `sed -n`, `cat`, `pdftotext … -` en tube, `python3 -c`.

## Lentille : la remédiation dit-elle vrai, et ne casse-t-elle rien ?

1. **La plage (V1-1)** : C-2, C-3, AC3, AC4, AC7, T2, manuel, notes de version, *Ce qui change à l'écran* et *Angles morts* disent-ils la même chose ? La clé `common-pagination-range` est-elle libre dans les quatre catalogues (`grep -n "^common-pagination"`) ? `audit-log-range` est-il bien son modèle (quatre langues) ? La condition de masquage `offset === 0 && total <= limit` est-elle la même partout ? Reste-t-il « Q1 », « non posée » ou « un seul libellé neuf » ?
2. **Le repli des Factures (V1-2)** : relis `routes/(app)/invoices/+page.svelte` (`load`, `confirmDelete`, l'effet qui rappelle `load` quand `offset` change) : le repli décrit en AC5 peut-il boucler (`offset` change, l'effet relance `load`) ? Le modèle des Factures fournisseurs (`:190-195`) est-il bien cité ? AC9, T3, T5, notes de version et *Fichiers touchés* suivent-ils ?
3. **L'en-tête (V1-3)** : plus aucun `flex-wrap` ni « passe sous le titre » dans la fiche ; la recette nomme-t-elle 1280 px en français et en allemand ?
4. **La garde (V1-6, V1-7, V1-4)** : AC8 écrit-elle les exemptions (`page-header.svelte`, `pagination.svelte`, `/design-system` avec son motif) et le comptage par fichier ? Le modèle `pastilles.test-helper.ts` existe-t-il et lit-il bien le balisage ? La ligne de `link-class.test.ts` à retirer existe-t-elle (`grep -nF "supplier-invoices/+page.svelte text-primary-foreground"`) ?
5. **Recoupements (V1-5) et décompte (V1-8)** : tableau cohérent avec le fichier d'epic ; « neuf fichiers » recompté par une méthode à toi (`grep -rln "common-previous"` et texte nu) ; due-dates rattaché à la 94-3 ; #1983 et la capture reprise une fois après 98-5 et 98-6.
6. **Manuel, PDF compris** : les phrases prévues (plage, boutons masqués, retour à la dernière page) sont-elles dans T8 et la section *Manuel* ? Lis `facturation.tex` et `factures-fournisseurs-et-paiements.tex` et le PDF aplati (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`) : une phrase actuelle devient-elle fausse ?
7. **Formes** : `sprint-status.yaml` lu par un parseur YAML (clé `98-3-gabarit-de-page`, statut `drafted`) ; fichier d'epic cohérent ; aucun chemin personnel ; aucun mot-clé de fermeture dans les commits (`git log origin/main..HEAD --format=%B`).

## Rapport

Au chemin donné par l'orchestrateur. Par finding : identifiant `V2-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), axe, constat **avec la ligne lue citée**, conséquence, remède. Tout finding qui affirme une absence porte sa commande `grep -nF` et sa sortie. Un cas rare sans effet sur les comptes ni les données se propose en angle mort.

En fin de rapport : décompte par sévérité, recompté ; **axes exercés et non exercés**, avec la raison ; commandes lancées. Un « 0 finding » sans cette liste ne compte pas comme passe.
