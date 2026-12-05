# Prompt — revue de code P3 de la story 74-1 (#1468), passe ciblée (chasseur de régressions)

Tu relis, en **passe ciblée**, la **seule remédiation de la P2** de la story **74-1-garde-compte-prestataire** de Kesh
(comptabilité suisse ; Rust/Axum, MariaDB 10.11). Une seule lentille : **le chasseur de régressions** — ce que la
remédiation a pu casser ou affirmer de faux. Contexte frais. Langue du rapport : français.

Pourquoi ciblée : la P2 a rendu 0/0/1/3 ; sa remédiation (commit `ca3c927ab`, plus la fiche au commit suivant) ne touche
**aucun code de production** : un test, `docs/api-external.md`, `docs/manual/fr/user-manual.tex` et la fiche.

## Ce que la remédiation P2 a changé

- **P2-1 (MEDIUM)** : `GET /reconciliation/proposals` est ouverte sur un compte **clos** (seul « archivé » précède le
  refus du compte de prestataire) ; le guide disait qu'un compte de prestataire clos rend `BANK_ACCOUNT_CLOSED` partout →
  phrase du § *Compte de prestataire* resserrée ; cas ajouté au test AC1 (compte Stripe de prestataire clos →
  `409 BANK_ACCOUNT_IS_PROVIDER`).
- **P2-3 (LOW)** : manuel, puce PayPal — le rejet, son annulation et les règles restent ouverts.
- **P2-2 (LOW)** : fiche — D2 annotée (course mixte levée en P1), décompte des tests annoté.

## Ce que tu lis

Worktree `<worktree>`, branche `story/74-1-garde-compte-prestataire`.

1. `git -C <worktree> show ca3c927ab` — le cœur.
2. `git -C <worktree> diff ca3c927ab HEAD` — la fiche (Change Log P2, annotations) et ce prompt.
3. Pour vérifier : `crates/kesh-api/src/routes/reconciliation.rs` (`get_proposals`, `post_accept`, `post_manual`,
   `post_split`, `link_preflight`), `reconciliation_group.rs` (`get_group_candidates`), `bank_imports.rs`
   (`refuse_provider_account`), le test `crates/kesh-api/tests/reconciliation_compte_prestataire_e2e.rs` (AC1, helpers
   `clore_sql`, `propositions`, `assert_prestataire`), les rapports `$GATE_LOGS/741-review-p2.md` et le journal
   `$GATE_LOGS/p2-cible.log`.

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucun fichier temporaire ; aucune
  redirection (`>`, `>>`, `tee`, `2>`, `&>`, `> /dev/null` compris).
- Aucun `rm`, `kill`, `pkill`, `killall` ; aucun `git` qui écrit.
- **Rien qui compile ou exécute** : ni `python3`, `perl`, `node`, `npm`, `npx`, `bash -c`, `sh -c`, `jq`, `cargo`,
  `docker`, `mariadb`, `sqlx`, `curl`, `make`, `latexmk`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun
  script du dépôt ou de `$GATE_LOGS`.
- Aucune commande `gh`, aucun accès réseau.
- Permis : `git diff`, `git show`, `git log`, `git grep`, `/usr/bin/grep`, `sed -n`, `cat`, `ls`, `wc`.
- ⚠️ `grep` est une fonction vers un autre outil : emploie `/usr/bin/grep` ou `git grep`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.
  Une ligne d'un diff se vérifie dans le **fichier final** (`sed -n`), non par son numéro dans le hunk.

## Les axes

1. **La phrase resserrée du guide** (`docs/api-external.md`, § *Compte de prestataire*, ligne qui commence par « Le refus
   suit « archivé » ») : exacte route par route contre le code ? Quelles routes refusent un compte clos avant le
   prestataire (`post_accept`, `post_manual`, `post_split`, `link_preflight` pour `…/link`, `…/link-candidates`,
   `…/group-candidates`), et `get_proposals` seule ne le fait pas ? Contredit-elle une autre phrase du guide (greppe
   « clos » dans le même § et au § *Compte bancaire clos*) ou la fiche (D3, AC1) ?
2. **Le cas neuf d'AC1** : le compte Stripe est-il bien de prestataire au moment du `clore_sql` ; le `409` vient-il du
   refus du prestataire et non d'un autre refus ; le test peut-il rougir si l'on jugeait « clos » avant le prestataire
   dans `get_proposals` ? L'ordre avec la ligne « archivé » qui suit (compte PayPal) reste-t-il juste ?
3. **La phrase neuve du manuel** (puce PayPal, `docs/manual/fr/user-manual.tex`) : exacte contre le code (`POST
   /reconciliation/reject`, `…/unreject`, `/reconciliation/rules*` ouverts sur un compte de prestataire) ? Syntaxe LaTeX
   (`~;`, `~:`) cohérente avec la ligne ?
4. **La fiche** : le Change Log P2 dit-il vrai (commit, décomptes, journaux cités : `p1-full.log`, `p2-cible.log`,
   `clippy-p2.log`) ; les annotations sont-elles datées et n'écrasent-elles aucune entrée passée ?

## Rapport

Un seul fichier : `$GATE_LOGS/741-review-p3.md`. Verdict chiffré en tête (C / H / M / L). Pour chaque finding :
identifiant (`P3-1`…), sévérité, fichier et ligne, extrait cité, scénario, correctif proposé, **dans le périmètre ou hors
périmètre**. **Liste des axes exercés ET non exercés.**
