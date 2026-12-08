# Prompt — validation P2 ciblée de la fiche `95-2-validation-facture-immuable` (#1877)

Tu relis, **en lecture seule**, le **seul commit de la remédiation de la passe P1** de la fiche 95-2 de Kesh (comptabilité suisse ;
Rust/Axum, MariaDB, SvelteKit 5 runes), Epic 95, v0.26.0 provisoire. Story de **textes** : le dialogue de validation d'une facture
cesse de promettre une facture « immuable » ; aucune migration, aucun changement d'API ni de règle de dévalidation. Décision D2 de Guy
(2026-12-08) : « Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir,
envoi, clôture…). » Q2, Q3, Q4 sont des choix de l'orchestrateur.

- **Modèle : Sonnet** (la passe P1 était Opus ; deux passes de suite changent de modèle ; Haiku est exclu : le patch touche plusieurs
  règles). **Contexte frais. Passe ciblée** : une seule lentille, la **fidélité de la remédiation**, sur le seul commit
  `git log -1 --format=%h -- _bmad-output/implementation-artifacts/95-2-validation-prompt-p2-ciblee.md` (le commit qui ajoute ce fichier ;
  diff : `git show <hash>`). Donne-toi un diff unique aplati. Langue du rapport : français.
- Worktree : `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord`. Fiche :
  `/home/gcorbaz/devel/kesh-e95/_bmad-output/implementation-artifacts/95-2-validation-facture-immuable.md`. Rapport P1 (les findings
  V1-1 à V1-10 et leur remède) : `/home/gcorbaz/devel/kesh-gate-logs/s95-2/validation-p1.md`.
- Lis d'abord le `CLAUDE.md` du worktree (Review Iteration Rule, passe ciblée, Propagation post-patch, Inventorier les sites NON
  RÉSOLUS, « Toute règle visible s'écrit au manuel », « Une promesse fausse dans la documentation »).

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. Tu ne lances **ni** `cargo`, **ni** `npm` / `npx`, **ni** `make`, **ni** aucun
`scripts/*` (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`,
`scripts/recette-montee.sh`, `scripts/install-hooks.sh`), **ni** `docker`, **ni** `mariadb` / `sqlx`, **ni** `curl` / `wget`, **ni**
`git commit`, `git add`, `git checkout`, `git stash`, `git restore`, `git reset`, `git push`, `git worktree`, **ni** `gh` en écriture
(`issue create|edit|comment|close`, `pr …`, `label`, `api -X`), **ni** `sed -i`, `perl -pi`, `tee`, `>`, `>>` ou toute redirection vers
un fichier, **ni** `pkill`, `killall`, `kill` par motif, **ni** `python3` ou tout interpréteur. Rien sous `~/kesh/`. Permis : `git log`,
`git show`, `git diff`, `git grep`, `grep`, `sed -n`, `cat`, `ls`, `wc`, `pdftotext … -` (en tube), `gh … view|list`.

Rapport : **`/home/gcorbaz/devel/kesh-gate-logs/s95-2/validation-p2.md`** (le seul fichier que tu écris, par l'outil d'écriture).

## Axes (chacun exercé, ou déclaré non exercé avec sa raison)

1. **Chaque finding P1 est-il corrigé comme demandé, sans régression ?** Pour V1-1 à V1-10, relis la ligne de la fiche corrigée.
   V1-8 : les deux issues proposées ont-elles chacune un titre et un texte prêts, et rien n'est-il ouvert (`gh issue list --state all
   --search "menu Plus Dévalider"` ne doit rendre que #1877) ?
2. **Motifs de l'AC3 (V1-1).** Relis `fr-CH/messages.ftl:761`, `de-CH:3108`, `it-CH:3109`, `en-CH:3115` : chacun des quatre motifs
   (`dévalidation`, `Freigabe`, `annullamento della convalida`, `unvalidation`) est-il **absent** de l'ancien texte de sa langue et
   **présent** dans le texte proposé à T2 ? Le motif français « dévalidation » apparaît-il bien dans la phrase de D2 ? Les périmètres
   `invoice-` (V1-2) : un ensemble non vide, et la clé `invoice-validate-confirm-body` en fait partie ; une autre valeur de clé
   `invoice-…` porte-t-elle l'un des quatre mots (`grep -n "^invoice-.*\(immuable\|immutable\|unveränderlich\|immutabile\)"` sur les
   quatre catalogues) ?
3. **Garde G13 (V1-3).** `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` : `REPLIS_A_SITE_UNIQUE` existe-t-elle, le repli
   de la page `invoices/[id]` est-il bien le **seul** repli de la clé, et le nombre cité en commentaire (« quatre-vingt-seize ») est-il
   celui qu'il faut recompter ? Le test et l'E2E nommés par la fiche (`invoice_unvalidate_e2e.rs`, `invoice_delete_e2e.rs`,
   `invoice-unvalidate.spec.ts:134`) existent-ils ?
4. **Textes DE, IT, EN (V1-5).** La ponctuation « Abschluss… » de la fiche est-elle conforme au catalogue DE (`de-CH:34`, `35`, `2118`) ;
   le texte DE reste-t-il de la syntaxe Fluent valide ?
5. **Glossaire (V1-6).** `docs/i18n-glossaire.md:141` : la fiche annote-t-elle la ligne sans la retirer, selon les lignes 147 et 148 ;
   le compte « 84 entrées » (l. 244) reste-t-il juste ; la l. 232 reste-t-elle vraie ?
6. **Manuel, PDF compris (V1-7, V1-10).** `docs/manual/fr/chapitres/utilisateur/facturation.tex` (l. 16, 226-232, 1147-1182), `annexes.tex:68`
   **et** `docs/manual/fr/user-manual.pdf`, aplati avant de greper : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`.
   La règle du dialogue est-elle demandée à *Valider une facture*, avec renvoi à `sec:suppression-facture` (le label existe-t-il en
   `facturation.tex:1147`) ? Les deux sites historiques inventoriés (`docs/kesh-specifications.txt:3006`,
   `_bmad-output/planning-artifacts/epics.md:955`) existent-ils aux lignes citées ?
7. **Propagation post-patch.** Greper le symptôme corrigé sur tout le dépôt, la valeur et non la formulation : `dévalid` (motif), `convalida`,
   `quatre-vingt-seize`, `84`, `immuable`, `-success-body`. Un site de la fiche ou de l'épique dit-il encore l'ancienne version
   (« tant qu'aucun règlement ni rappel », « radical », « Q1 ouverte », « retire le terme du glossaire », « test Vitest du repli de la
   page »), dans la fiche, le fichier d'epic ou `sprint-status.yaml` ?
8. **Documents de suivi.** Entrée du Change Log de la fiche : décompte recompté depuis le rapport P1 (0/0/1/9), modèle, corrigé ou écarté ;
   `sprint-status.yaml` (clé `95-2-validation-facture-immuable`) et fichier d'epic cohérents ; aucun mot-clé de fermeture dans le commit
   (`git log -1 --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'`).

## Rapport

Pour chaque finding : identifiant `V2-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), axe, constat **avec la ligne lue citée** (`chemin:ligne`
et l'extrait), conséquence, remède. Pour tout CRITICAL ou HIGH qui affirme l'absence d'un code ou la présence d'un anti-pattern, la
commande `grep -nF` qui le prouve et sa sortie. En fin de rapport : décompte **CRITICAL / HIGH / MEDIUM / LOW** recompté depuis tes
findings ; la liste des **axes exercés** et **non exercés** (avec la raison) ; les commandes lancées. Un « 0 finding » sans cette liste
ne compte pas comme passe.
