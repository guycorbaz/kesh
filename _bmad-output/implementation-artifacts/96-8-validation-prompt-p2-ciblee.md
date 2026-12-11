# Prompt : validation P2 ciblée de la fiche `96-8-cout-investi` (#1981)

Tu relis, **en lecture seule et en contexte frais**, **le seul commit de la dernière remédiation** de la fiche `_bmad-output/implementation-artifacts/96-8-cout-investi.md` (celui qui suit la tête `e0805dc6a` : `git diff e0805dc6a HEAD`, aplati). **Passe ciblée, une seule lentille.** Langue du rapport : français.

- **Modèle : Haiku** (la P1 était Opus). Ne le donne jamais à une première passe.
- **Lentille unique : ce que cette remédiation écrit est-il vrai au code et cohérent dans toute la fiche ?** Rien d'autre : pas de refonte de la voie A, pas de réouverture de l'ensemble de la fiche.

## Ce que la remédiation a écrit (à vérifier un à un)

1. Le sens de l'effet : le coût baisse le plus souvent, **monte** dans un exercice où s'encaisse une facture d'un exercice antérieur (règlement D 1020 / C 1100 tagué : `crates/kesh-api/src/routes/reconciliation.rs:3235`, `crates/kesh-db/src/repositories/grouped_settlements.rs:820`) ; exemple 3 920 sur `main`, 5 000 après. Refaire la somme ; chercher dans toute la fiche (§ Story, Effet, Exemple, AC, notes de version) une phrase qui dirait encore « baisse » sans nuance.
2. AC 1 bis : rouge sur `main` (3 920 ≠ 5 000) ?
3. L'amortissement : seule 6800 taguée 27 265 avant et 25 800 après ; seule 1509 25 665 et 24 200 ; deux lignes inchangé. Refaire les sommes à partir de 26 465 et 25 000.
4. R048 réécrite (« sans charge, produit ni immobilisation ») au regard de `crates/kesh-report/src/project_report.rs:496-498` ; le texte d'écran « Aucun mouvement tagué… » déclaré angle mort assumé : la raison tient-elle (quatre locales, `pdf.rs`, Svelte) ?
5. Groupe 18 motivé en une ligne, sans article de loi.
6. Mutations M7 (`[4-8]` → `[4-7]`, tuée par 1850) et M8 (retrait de `account_type = 'Asset'`, tuée par le compte `Liability` 14 à 18 de l'AC 4) : chacune rougit-elle bien le test annoncé ? Le décompte « M1 à M8 » est-il cohérent partout ?
7. 1609 propre au plan indépendant (`grep -nF '"1609"' crates/kesh-core/assets/charts/*.json`) ; DC8 citée entière contre `_bmad-output/implementation-artifacts/19-6-rapports-analytiques.md:45` ; AC 8 et gate ciblé : `crates/kesh-report/tests/rapports_chf_seulement.rs:206` et `crates/kesh-api/tests/project_reassignment_e2e.rs:891-914` sont-ils bien non touchés ?
8. Epic 92 : `git log main..origin/epic/92-rapports-multi-exercices -- crates/kesh-report/src/project_report.rs crates/kesh-report/tests/project_return.rs` vide ; idem Epics 91 et 98 (`git diff --name-only main...<branche>`).
9. § Manuel : la 96-8 est la **seconde arrivée** (77-13 terminée, PR #1983) ; la marche à suivre est-elle exacte au vu de `origin/story/77-13-analytique-exports` (lignes `% R045` et `% R048` du `.tex`) ? Le conseil « Portez le compte analytique sur les deux lignes de l'écriture : le coût reste alors le prix d'achat » est-il vrai (deux lignes taguées : +800 − 800) ? **Nomme le manuel** : compare au `.tex` de `main` et de la branche 77-13, et au PDF **aplati avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, sortie standard ; si l'outil est refusé, le dire).
10. Propagation : greper le symptôme corrigé (`baisse`, `monte`, `27 265`, `25 800`, `1609`, `sans mouvement`, `entre la première`, `probable`) dans toute la fiche, le fichier d'epic 96 et `sprint-status.yaml` ; **greper la valeur, pas la formulation** ; un grep vide sur un symptôme connu éveille le soupçon. Change Log : une entrée P1 et remédiation, sans empilement d'annotations. Aucun chemin de la station dans la fiche.

## Garde-fou `grep -nF`

Pour tout finding CRITICAL ou HIGH qui affirme une absence ou un défaut : `grep -nF "<chaîne>" <fichier>` et sa sortie copiée ; sinon le finding est écarté. Cite toujours `chemin:ligne`. Un MEDIUM qui reproche à la fiche l'absence d'un livrable qu'elle prescrit pour le développement est une erreur de catégorie.

## Interdits

Aucun fichier écrit. Ni `cargo`, `npm`, `make`, `docker`, `sqlx`, `mariadb`, `curl`, ni **aucun `scripts/*`** (dont `scripts/prepare-release.sh`), ni `git commit`, `checkout`, `stash`, `restore`, `reset`, `merge`, `rebase`, `fetch`, `push`, `worktree`, ni `gh` en écriture, ni `sed -i`, `perl -pi`, `tee`, redirection vers un fichier, ni `kill` par motif, ni interpréteur. Permis : `cat`, `grep`, `git show`, `git grep`, `git log`, `git diff`, `ls`, `pdftotext` vers la sortie standard. Une commande refusée ne se contourne pas : le dire.

## Rapport attendu

1. Findings CRITICAL / HIGH / MEDIUM / LOW avec `chemin:ligne`, preuve, correction.
2. Décomptes recomptés depuis la source (mutations, AC, sites), avec périmètre.
3. **Axes exercés et non exercés** : liste numérotée 1 à 10, chacun *exercé* ou *non exercé* avec sa raison. Un « 0 finding » sans cette liste ne compte pas comme passe.
4. Verdict : aucune finding au-dessus de LOW (la boucle peut se clore, la remédiation ne touchant aucun code de production) ou passe de plus.
