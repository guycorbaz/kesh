# Prompt : revue de code P1 complète de la story `96-8-cout-investi` (#1981)

Tu relis, **en lecture seule et en contexte frais**, le développement de la story `_bmad-output/implementation-artifacts/96-8-cout-investi.md` : le diff complet de la branche `story/96-8-cout-investi` contre `main` (`git diff main...HEAD`, aplati). **Première passe, complète, jamais ciblée.** Langue du rapport : français.

- **Modèle : Opus** (la validation P2 ciblée était Haiku ; la première revue de code ne va pas à Haiku).
- Lis d'abord la fiche entière (critères d'acceptation 1 à 12, § *Comment reconnaître une immobilisation*, § *Manuel*, angles morts assumés, Dev Agent Record, Change Log).

## Ce que le développement a écrit (à vérifier un à un)

1. **Le prédicat** (`crates/kesh-report/src/project_report.rs`, SQL de `generate_project_return`) : `a.account_type = 'Expense' OR (a.account_type = 'Asset' AND a.number REGEXP '^1[4-8]')`. Est-il juste sur MariaDB pour les numéros à point (`1800.1`), non numériques (`A1`), courts (`1`, `10`) ? `REGEXP` est-il sensible à la casse ou au classement (collation) d'une façon qui change le résultat sur un numéro ? Aucune autre formule n'a-t-elle changé (revenus, charges, `rendement_pct`, omission de section) ?
2. **Les tests** (`crates/kesh-report/tests/project_return.rs`, `crates/kesh-api/tests/project_reports_e2e.rs`) : chaque AC (1, 1 bis, 2, 3, 4, 6, 7, 9, 10) est-il couvert par un test dont l'assertion est discriminante (montants distincts, aucun ne masque un autre) ? Le test réécrit (AC 7 : 400, rendement 50,00) est-il fidèle ? Les tests qui devaient rester verts sans modification d'assertion le sont-ils (`rendement nul`, `rollup`, `cumulé`, `scope vide`, `coutInvesti 120.0000`, `rapports_chf_seulement.rs:206`, `project_reassignment_e2e.rs:891-914`) ? Un test vert peut-il l'être à vide ?
3. **Les mutations M1 à M8** (journal `mutations.log` de `kesh-gate-logs/s96-8/`, cité au Dev Agent Record) : chacune rougit-elle un test nommé ? Recompter. Le journal dit-il que la source a été restaurée (`git checkout`, `touch`) et l'arbre laissé propre ?
4. **Les doc-comments** : `ProjectReturnSection.cout_investi`, `generate_project_return` ; tout commentaire ou texte qui dit encore « hors 10xx » ou « DC8 » pour la formule (greper la valeur : `10xx`, `NOT LIKE`, `hors trésorerie`, `immobilis`).
5. **Le manuel** — **nomme-le** : `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex` (règles R045 et R048, conseil sur l'amortissement), contre le code, **PDF compris**, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`. Le Dev Agent Record dit si la PR #1983 (77-13) était fusionnée : si elle ne l'était pas, le manuel est **en attente** et ce n'est pas un défaut de la story ; sinon vérifier une règle par une : numéros 14 à 18, créances, TVA récupérable, trésorerie, autres actifs circulants exclus ; deux phrases d'angle mort ; R048 réécrite avec la phrase sur l'écran « Aucun mouvement tagué… ». Vérifier aussi les manuels DE, IT, EN, la brochure, la fiche technique, le site et le README : un chapitre analytique y décrit-il l'ancienne formule ?
6. **Les autres sites** : quatre locales (`reports-project-return-*`), `pdf.rs`, `ProjectReturnView.svelte`, `reports.types.ts`, `docs/api-external.md` : rien ne devait changer ; est-ce vrai ? Aucune migration, aucun changement de l'API (`coutInvesti` garde nom et type).
7. **Les angles morts assumés** (fiche) sont-ils tous écrits (fiche, manuel) et aucun cas qui fausse les comptes ou les données n'est-il laissé non codé ?
8. **Hygiène** : messages de commit (`refs #1981`, aucun mot-clé de fermeture, `Co-Authored-By`), aucun chemin de la station dans le versionné, aucun fichier hors périmètre (`git diff --name-only main...HEAD`), arbre propre, statut `review` de la fiche et de `sprint-status.yaml` (relu par un parseur YAML).

## Garde-fou `grep -nF`

Pour tout finding CRITICAL ou HIGH qui affirme une absence ou un défaut : `grep -nF "<chaîne>" <fichier>` et sa sortie copiée ; sinon le finding est écarté. Cite toujours `chemin:ligne`.

## Interdits

Aucun fichier écrit. Ni `cargo`, `npm`, `make`, `docker`, `sqlx`, `mariadb`, `curl`, `python3`, ni **aucun `scripts/*`** (dont `scripts/prepare-release.sh`), ni `git commit`, `checkout`, `stash`, `restore`, `reset`, `merge`, `rebase`, `fetch`, `push`, `worktree`, ni `gh` en écriture, ni `sed -i`, `perl -pi`, `tee`, redirection vers un fichier (pas même dans le scratchpad), ni `kill` par motif. Permis : `cat`, `grep`, `git diff`, `git log`, `git show`, `pdftotext … -` vers la sortie standard seulement.

## Rapport attendu

1. Findings CRITICAL / HIGH / MEDIUM / LOW avec `chemin:ligne`, preuve, correction.
2. Décomptes recomptés depuis la source (mutations, tests, AC, sites), avec périmètre.
3. **Axes exercés et non exercés** : liste numérotée 1 à 8, chacun *exercé* ou *non exercé* avec sa raison. Un « 0 finding » sans cette liste ne compte pas comme passe.
4. Verdict : passe de plus (si un finding dépasse LOW) ou boucle convergente.
