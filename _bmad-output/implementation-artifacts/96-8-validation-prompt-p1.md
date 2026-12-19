# Prompt : validation P1 de la fiche `96-8-cout-investi` (#1981), passe complète

Tu relis, **en lecture seule et en contexte frais**, la fiche de story `96-8-cout-investi` de Kesh (Epic 96, release visée v0.26.0, P2, aucune migration attendue). **Passe complète, première de la boucle : jamais ciblée.** Langue du rapport : français.

- **Modèle : Opus.** (Règle d'alternance : la passe suivante sera Sonnet.)
- **Entrée** : `_bmad-output/implementation-artifacts/96-8-cout-investi.md` ; l'issue (`gh issue view 1981`, lecture seule) ; `CLAUDE.md` ; la ligne `96-8-cout-investi:` de `sprint-status.yaml` ; le fichier d'epic `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`.
- **Code à lire pour vérifier** : `crates/kesh-report/src/project_report.rs` (`generate_project_return`), `crates/kesh-report/tests/project_return.rs`, `crates/kesh-api/tests/project_reports_e2e.rs`, `crates/kesh-report/src/pdf.rs` et `csv.rs` (rendu du rapport), `crates/kesh-db/src/entities/account.rs` (`AccountRole`), `crates/kesh-core/assets/charts/*.json` (les trois plans), `crates/kesh-api/src/routes/accounts.rs` (forme d'un numéro), `crates/kesh-report/src/balance_sheet.rs`, `crates/kesh-report/src/groupes.rs`.
- **Branche voisine** : `origin/story/77-13-analytique-exports` (lecture par `git show` / `git grep`) pour R045 ; `origin/epic/92-rapports-multi-exercices` pour la 92-4.

## Question centrale

**La règle retenue (voie A : un compte `Asset` dont le numéro commence par 14 à 18) est-elle la plus simple qui soit juste, et la fiche dit-elle vrai de tout ce qu'elle affirme ?** Cherche ce qui la contredit : un plan livré qui range une immobilisation hors de 14 à 18, un circulant dans 14 à 18, un cas d'amortissement mal décrit, un compte miroir, un numéro non numérique, une autre voie que la fiche aurait dû comparer.

## Axes à exercer

1. **Exactitude de l'état actuel** : la formule, les lignes citées, le test qui fige 1100 (valeurs 450 / 44,44), l'origine DC8 (fiches `19-6`, `19-6b`).
2. **Les trois plans** : chaque compte `Asset` de chacun, classé immobilisé ou non, au regard de la règle ; aucun oublié.
3. **L'exemple chiffré** : refaire les sommes (26 465, 25 000, 3,78 %, 4,00 %), le signe de chaque ligne, l'effet de l'amortissement (deux lignes taguées, une seule).
4. **Cas particuliers** : compte personnalisé, plan importé, soldes créditeurs, acompte, total négatif, section omise ; le comportement « avant » de chacun est-il bien celui de `main` ?
5. **Double compte** : une charge d'amortissement compte-t-elle en plus de l'immobilisation ? La fiche répond-elle juste ?
6. **Critères d'acceptation** : vérifiables, avec valeurs, chacun rouge ou vert comme annoncé sur `main` ; aucun test « vrai par construction » ; les tests existants que la fiche dit inchangés le sont vraiment.
7. **Mutations** : chacune fait-elle réellement rougir un test nommé ? Une mutation manque-t-elle ?
8. **Manuel, PDF compris** : le chapitre `comptabilite-analytique.tex` de `main` **et** celui de la branche 77-13, contre le code ; le PDF **aplati avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, en lecture ; si l'outil est refusé, le dire) ; la phrase neuve de R045 est-elle vraie au mot près ? **Toute règle visible** (refus, bornes, ce qui est compté ou non) figure-t-elle au manuel, et pas seulement : le manuel ne contredit-il pas ? Les manuels DE, IT, EN, la brochure, la fiche technique, `website/` et `README.md` : greper le coût investi.
9. **Second arrivé** : la description de ce que change la 96-8 selon que la 77-13 entre avant ou après est-elle exacte au vu de la branche ?
10. **Recoupements** : Epic 92 (92-4, `project_report.rs`), Epic 69, Epic 98, TVA du contributeur, Epic 91 ; la fiche nomme-t-elle ce qu'il faut ? Inventorier l'ensemble clos des sites qui **ne résolvent pas** (consommateurs de `cout_investi` : API, PDF, CSV, écran, tests), non seulement ceux que la fiche cite.
11. **Propagation du symptôme** : greper sur tout le dépôt `NOT LIKE '10%'`, `10xx`, `DC8`, `coût investi`, `coutInvesti`, `cout_investi`, `actifs immobilisés` (code, tests, fiches, quatre locales, fallbacks Svelte, manuels). Greper la **valeur**, pas la formulation. Un grep vide sur un symptôme connu éveille le soupçon.
12. **Hors périmètre** : #1442 (arrondi) et toute autre formule : la fiche les laisse-t-elle intacts et le dit-elle ?
13. **Règles du dépôt** : priorité P2, aucune migration (§ *Migration breaking policy* sans objet : à confirmer au code), règle des cas rares (écrits, non codés), règle de splitting, notes de version sans CHANGELOG ni PDF, aucun chemin de la station ni aucune donnée réelle dans la fiche, aucun mot-clé de fermeture dans les messages de commit prévus.
14. **Question Q1** : posée en une phrase simple, avec recommandation, sans bloquer.

## Garde-fou `grep -nF` (obligatoire)

Pour **tout** finding CRITICAL ou HIGH qui affirme l'absence d'un texte attendu ou la présence d'un défaut, donne la commande `grep -nF "<chaîne>" <fichier>` (`-F` obligatoire) et sa sortie copiée ; un finding sans cette preuve est écarté. Un MEDIUM qui reproche à la fiche l'absence d'un livrable qu'elle **prescrit** pour le développement (code, test, capture) est une erreur de catégorie. Cite toujours `chemin:ligne`.

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. Tu ne lances **ni** `cargo`, **ni** `npm` / `npx`, **ni** `make`, **ni** aucun `scripts/*` (dont `scripts/prepare-release.sh`), **ni** `docker`, `mariadb`, `sqlx`, `curl`, `wget`, **ni** `git commit`, `checkout`, `stash`, `restore`, `reset`, `merge`, `rebase`, `fetch`, `push`, `worktree`, **ni** `gh` en écriture, **ni** `sed -i`, `perl -pi`, `tee`, `>`, `>>` ou toute redirection vers un fichier, **ni** `pkill`, `killall`, `kill` par motif, **ni** un interpréteur (`python3`…). Rien sous `~/kesh/`. Permis : `cat`, `grep`, `git show`, `git grep`, `git log`, `git diff`, `ls`, `pdftotext` vers la sortie standard, `gh issue view`. Si une commande t'est refusée, ne la contourne pas : dis-le.

## Rapport attendu

1. **Findings** classés CRITICAL / HIGH / MEDIUM / LOW, chacun avec `chemin:ligne`, la preuve, la correction proposée. Un finding reclassé ou écarté (faux positif) est nommé avec sa raison.
2. **Les décomptes** (tests, mutations, sites) **recomptés** depuis la source, avec leur périmètre.
3. **Axes exercés et axes non exercés** : liste numérotée de 1 à 14, chacun marqué *exercé* ou *non exercé* avec sa raison. **Un « 0 finding » sans cette liste ne compte pas comme passe.** L'orchestrateur reprend lui-même les axes déclarés non exercés.
4. **Verdict** : fiche prête (aucun finding au-dessus de LOW) ou passe de plus.
