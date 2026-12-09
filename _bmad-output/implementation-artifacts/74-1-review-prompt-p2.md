# Prompt — revue de code P2 de la story 74-1 (#1468), passe complète, une lentille

Tu relis, en **seconde passe complète** de `bmad-code-review`, la story **74-1-garde-compte-prestataire** de Kesh
(comptabilité suisse ; Rust/Axum, MariaDB 10.11, SvelteKit 5). Kesh tient des **livres réels**. **Aucune migration.**
Contexte frais, **une seule lentille** qui couvre les trois angles (code à l'aveugle, cas limites et verrous, critères
d'acceptation et documentation). Langue du rapport : français.

La passe est complète (et non ciblée) parce que la remédiation de la P1 touche le code de production (doc-comments de
`reconciliation.rs` et de `kesh-db/src/repositories/bank_accounts.rs`), les tests, le guide de l'API et la fiche.

## Ce que la story fait (rappel)

Un compte bancaire de prestataire (`bank_accounts.provider` posé : PayPal, Stripe, Wise) ne se rapproche que par la revue
de son prestataire. La réconciliation générique le refuse côté serveur : pré-vols sur le pool (`GET …/proposals` `409` ;
`POST …/accept` `200` avec chaque proposition en `failed[]` `BANK_ACCOUNT_IS_PROVIDER` ; `POST …/manual` et `/split`
`409` ; `POST …/link` et `GET …/group-candidates` `409` ; `GET …/link-candidates` liste vide ; `…/entry-candidates` et
`…/link-entry` ouverts), puis **rejugement sous verrou partagé** (`recheck_not_provider_locked_in_tx`, `LOCK IN SHARE
MODE` sur la clé primaire) en dernière acquisition de verrou de quatre transactions d'écriture (`accept_once`,
`post_manual_once`, `post_split_once`, `link_once`). **Décision du mainteneur** : correction d'un comportement contraire
au contrat de l'API — avertissement en tête des *Notes de version*, avertissement explicite de changement de contrat dans
`docs/api-external.md`, numéro de version provisoire (*depuis la v0.24.0*) à fixer au tag.

## Ce que la remédiation P1 a changé (commit `5e8ad3373`)

P1 (trois lentilles, rapports `$GATE_LOGS/741-review-p1-{B,E,A}.md`) : 0/0/4/9 après fusion des doublons. Remédiés : la
ligne « compte converti » de la table des refus de `POST …/link` déplacée en dernier ; l'avertissement « ⚠️ Changement de
contrat » posé en tête du § *Compte de prestataire* du guide ; la phrase « précède tout autre refus » resserrée ; la
fiche (en-tête, *Notes de version*, angle mort #1476) ; trois cas d'ordre neufs dans les tests AC3, AC4, AC5 (transaction
déjà rapprochée d'un compte de prestataire → `409 BANK_ACCOUNT_IS_PROVIDER`, témoin `404 NOT_PENDING`) ; témoin de la
course d'acceptation (`le_meme_lot_passe_sur_un_compte_ordinaire`) ; **test neuf de la course mixte**
`ac8_une_course_mixte_defait_tout_le_lot` (lot `rule` + `supplier_invoice`, sonde sur
`BANK_SETTLEMENT_ACCOUNT_LOCK_MARKER`) ; `course` généralisée en `course_vue_sur` ; doc-comments « Ordre de
validation » de `post_manual` et `post_split` ; doc du helper (rejeu du rattachement). Non retenus, avec motif : B6 et
E2 (voir le Change Log de la fiche).

## Ce que tu lis

Worktree `<worktree>`, branche `story/74-1-garde-compte-prestataire`.

1. **D'abord le commit de remédiation** : `git -C <worktree> show 5e8ad3373`.
2. **Puis tout le diff de la story, aplati** : `git -C <worktree> diff 5f61054f7 5e8ad3373` (base = kickoff de l'epic).
   Les commits suivants ne portent que la fiche et les prompts : vérifie-le par
   `git -C <worktree> diff --stat 5e8ad3373 HEAD`.
3. La fiche `_bmad-output/implementation-artifacts/74-1-garde-compte-prestataire.md` (Constat, D1 à D11, inventaire,
   AC1 à AC11, Notes de version, Change Log dont l'entrée « Revue de code P1 », Dev Agent Record) ; les rapports P1.
4. Le code autour : `reconciliation.rs`, `reconciliation_group.rs`, `routes/bank_accounts.rs`, `retry.rs`,
   `kesh-db/src/repositories/{bank_accounts,supplier_invoices,grouped_settlements,reconciliation_link}.rs`,
   `kesh-db/src/test_fixtures.rs`, `kesh-reconciliation/src/mutex.rs`.
5. Journaux en lecture seule sous `$GATE_LOGS` : `p1-cible.log`, `clippy-p1.log`, `mut-p1-M{2,3,4,7}.log`,
   `mut-p1.sh`, `mutations.py` (à **lire**).

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucun fichier temporaire ; **aucune
  redirection** (`>`, `>>`, `tee`, `2>`, `&>`, `> /dev/null` compris). Un fichier créé par erreur se déclare au rapport.
- Aucun `rm`, `kill`, `pkill`, `killall` ; aucun `git` qui écrit.
- **Rien qui compile ou exécute** : ni `python3`, `perl`, `node`, `npm`, `npx`, `bash -c`, `sh -c`, `jq`, `cargo`,
  `docker`, `mariadb`, `sqlx`, `curl`, `make`, `latexmk`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun
  script du dépôt ou de `$GATE_LOGS` (ils se **lisent**).
- Aucune commande `gh`, aucun accès réseau.
- Permis : `git diff`, `git show`, `git log`, `git grep`, `git ls-files`, `git cat-file -e`, `/usr/bin/grep`, `sed -n`,
  `awk` (sans redirection ni `system()`), `cat`, `ls`, `find` (sans `-exec`/`-delete`), `wc`, `sort`, `uniq`.
- ⚠️ `grep` est une fonction vers un autre outil : emploie `/usr/bin/grep` ou `git grep`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Les axes obligatoires

1. **Le commit de remédiation, d'abord.** Les cas d'ordre neufs d'AC3, AC4, AC5 : le refus attendu vient-il bien du
   **pré-vol** (et non du rejugement) — suis `post_manual`, `post_split`, `post_link_transaction` sans le pré-vol : que
   rendrait chaque route sur une transaction déjà rapprochée ? Le témoin `404 NOT_PENDING` est-il le vrai refus de la
   route ? Le témoin de course (`le_meme_lot_passe_sur_un_compte_ordinaire`) : la remise à `NULL` de `provider` et
   `provider_account` respecte-t-elle `chk_bank_accounts_provider` ; le lot rejoué peut-il échouer ou passer pour une
   autre raison ? **La course mixte** : la sonde `LIKE '%<marqueur>%'` (le marqueur contient `?` et `_`) voit-elle bien
   la lecture `FOR UPDATE` de `pay_in_tx_as` attendant l'exclusif de la conversion tenue, et elle seule ? La proposition
   `rule` a-t-elle vraiment écrit avant (ordre de `accept_batch`) ? Le test peut-il passer si le rejugement de fin de lot
   manque (mutation M7) ? Le guide resserré (« précède les refus de la transaction et de l'opération… ») et la ligne
   déplacée : exacts contre le code, ordre compris ? L'avertissement de contrat : forme des précédents du guide
   (`git grep -n "Changement de contrat" docs/api-external.md`) ?
2. **Verrous et interblocages** du rejugement aux quatre sites (axe prioritaire du mainteneur) : dernière acquisition de
   verrou, cycles avec `PUT /bank-accounts/{id}`, la clôture et la réouverture d'un compte, `settle_invoice`,
   `pay_in_tx_as`, les annulations ; rejeu d'un `1213` ; réponse sur `1205`.
3. **Le bras défensif du mapper** (`supplier_payment_error_to_failed_proposal`) et le bras `NotFound` du helper : la
   décision de ne pas retenir E2 tient-elle ?
4. **Les AC et décisions** (AC1 à AC11, D1 à D11) contre le code et les tests ; l'inventaire clos des routes.
5. **Le manuel** `docs/manual/fr/user-manual.tex` (`.tex` seulement ; les PDF ne se régénèrent pas dans une branche
   d'epic) et le guide : chaque phrase neuve dit-elle ce que fait le code ?
6. **La fiche dit-elle vrai** : Change Log P1 (décomptes, commits, journaux), *Notes de version* (avertissement en tête,
   décision du mainteneur, angle mort #1476), Dev Agent Record.

## Rapport

Un seul fichier : `$GATE_LOGS/741-review-p2.md`. Verdict chiffré en tête (C / H / M / L). Pour chaque finding :
identifiant (`P2-1`…), sévérité, fichier et ligne, extrait cité, scénario, correctif proposé, **dans le périmètre ou hors
périmètre**. **Liste des axes exercés ET non exercés** : un « 0 finding » sans elle ne compte pas.
