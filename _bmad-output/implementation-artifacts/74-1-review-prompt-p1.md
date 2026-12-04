# Prompt — revue de code P1 de la story 74-1 (#1468), passe complète, trois lentilles

Tu relis, en **première passe complète** de `bmad-code-review`, la story **74-1-garde-compte-prestataire** de Kesh
(comptabilité suisse ; Rust/Axum, MariaDB 10.11, SvelteKit 5). Kesh tient des **livres réels** : un rapprochement écrit
deux fois fausse un solde sans que rien ne le signale. **Aucune migration.** Contexte frais. Langue du rapport : français.

La passe a **trois lentilles**, chacune lancée séparément, chacune avec son rapport. Ton prompt d'appel te dit laquelle
tu es (**B**, **E** ou **A**) ; lis tout ce fichier, mais n'exerce que les axes de ta lentille (tu peux signaler un
défaut hors de tes axes s'il te saute aux yeux).

## Ce que la story fait (rappel)

Un compte bancaire de prestataire (`bank_accounts.provider` posé : PayPal, Stripe, Wise) ne se rapproche que par la revue
de son prestataire. La réconciliation générique le refuse désormais côté serveur :

- **pré-vols** sur le pool : `GET /reconciliation/proposals` → `409 BANK_ACCOUNT_IS_PROVIDER` (après « archivé ») ;
  `POST /reconciliation/accept` → `200`, chaque proposition en `failed[]` de ce code (après « archivé » et « clos ») ;
  `POST /reconciliation/manual` et `/split` → `409` (après « clos ») ; `link_preflight` rend `LinkPreflight`
  (`is_provider`) : `POST …/link` et `GET …/group-candidates` → `409`, `GET …/link-candidates` → `200` liste vide,
  `…/entry-candidates` et `…/link-entry` restent ouverts (le remède) ;
- **rejugement sous verrou** : `bank_accounts::recheck_not_provider_locked_in_tx`
  (`SELECT provider FROM bank_accounts WHERE id = ? AND company_id = ? LOCK IN SHARE MODE`), dernière acquisition de
  verrou de quatre transactions d'écriture : fin de lot d'`accept_once` (le bras `BankAccountIsProvider` défait le lot
  et rend `failed[]` pour tout le sous-lot éligible), `post_manual_once` et `post_split_once` (après l'`UPDATE`, avant
  l'audit), `link_once` (après un `link_in_tx` réussi) ;
- le bras `DbError::BankAccountIsProvider` du mapper `supplier_payment_error_to_failed_proposal` devient **défensif** ;
  le cas **mixte** de la course (lot `rule` + `supplier_invoice`, refus par proposition de `pay_in_tx_as` pendant que
  `rule` a écrit) n'a **pas de test** (angle mort déclaré, D2) ;
- documentation : `docs/api-external.md` (§ *Compte de prestataire*, marques provisoires *(depuis la v0.24.0)*),
  `docs/manual/fr/user-manual.tex`, doc-comments, deux commentaires du frontend ; *Notes de version* de la fiche.

**Décision du mainteneur, prise après le développement** : la story est une **correction d'un comportement contraire au
contrat de l'API**. L'avertissement des *Notes de version* va **en tête**, et `docs/api-external.md` doit porter un
**avertissement explicite de changement de contrat** (forme des précédents du guide : « ⚠️ **Changement de contrat** »),
le numéro de version restant à fixer au tag (marque provisoire admise).

## Ce que tu lis

Worktree `<worktree>` (donné par ton prompt d'appel), branche `story/74-1-garde-compte-prestataire`.

1. **Le diff de la story, aplati** : `git -C <worktree> diff 5f61054f7 4a43aa653` (base = kickoff de l'epic ; code :
   `52967788f`, `ff81d1a13`, `5ff85834d`, `3a46b9238` ; les autres commits ne portent que la fiche, le registre, le
   `sprint-status.yaml` et un prompt). Lentille **B** : ce diff **seul**, sans la fiche ni le reste du dépôt.
2. Lentilles **E** et **A** : le code autour (`crates/kesh-api/src/routes/reconciliation.rs`,
   `reconciliation_group.rs`, `routes/bank_accounts.rs`, `crates/kesh-db/src/repositories/bank_accounts.rs`,
   `grouped_settlements.rs`, `supplier_invoices.rs`, `reconciliation_link.rs`, `kesh-reconciliation/src/mutex.rs`,
   `crates/kesh-api/src/retry.rs`, `errors.rs`), et le test neuf
   `crates/kesh-api/tests/reconciliation_compte_prestataire_e2e.rs`.
3. Lentille **A** : la fiche `_bmad-output/implementation-artifacts/74-1-garde-compte-prestataire.md` en entier
   (Constat, D1 à D11, inventaire clos, AC1 à AC11, tâches, Notes de version, Change Log, Dev Agent Record), le registre
   `epic-74-choix-autonomes.md` (entrées `C-741-*`), et les journaux sous `$GATE_LOGS` (donné par ton prompt d'appel) :
   `rouge-*.log`, `prevols.log`, `cible-*.log`, `mut-*.log`, `mutations.py` (à **lire**), `full-nextest.log`,
   `front-full/`, `e2e-partiel/`.

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. **Aucun fichier temporaire**, nulle
  part ; **aucune redirection** (`>`, `>>`, `tee`, `2>`, `&>`, `> /dev/null` compris). Un fichier créé par erreur se
  déclare au rapport ; il ne se supprime pas.
- Aucun `rm`, `kill`, `pkill`, `killall`.
- Aucun `git` qui écrit (`checkout`, `switch`, `restore`, `stash`, `commit`, `reset`, `merge`, `rebase`, `push`).
- **Rien qui compile ou exécute** : ni `python3`, `perl`, `node`, `npm`, `npx`, `bash -c`, `sh -c`, `jq`, `cargo`,
  `docker`, `mariadb`, `sqlx`, `curl`, `make`, `latexmk`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun
  script du dépôt ou de `$GATE_LOGS` (ils se **lisent**).
- Aucune commande `gh`, aucun accès réseau.
- Permis : `git diff`, `git show`, `git log`, `git grep`, `git ls-files`, `git cat-file -e`, `/usr/bin/grep`, `sed -n`,
  `awk` (sans redirection ni `system()`), `cat`, `ls`, `find` (sans `-exec`/`-delete`), `wc`, `sort`, `uniq`.
- ⚠️ `grep` est une fonction vers un autre outil : emploie `/usr/bin/grep` ou `git grep`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Lentille B — chasseur à l'aveugle (le diff seul)

1. Chaque hunk de production : erreur de logique, branche oubliée, `?` qui sort par le mauvais chemin, valeur rendue
   fausse, effet de bord (lecture du compte faite deux fois, réponse qui ment).
2. Le bras `Err(ReconciliationError::Db(DbError::BankAccountIsProvider { .. }))` d'`accept_once` : sa place parmi les
   bras du `match`, ce qu'il rend, ce qui arrive à `tx_outer`, à la réunion avec les refus du pré-vol.
3. Les tests neufs : peuvent-ils rougir ? témoin présent ? « rien d'écrit » mesuré vraiment ? sonde de l'AC8 qui
   pourrait réussir sans attente réelle ?
4. Documentation du diff (guide, manuel `.tex`, doc-comments) : phrase qui contredit le code du même diff.

## Lentille E — cas limites, verrous et courses (code autour compris)

**Axes prioritaires du mainteneur** :

1. **Verrous et interblocages du rejugement sous le verrou du compte**, site par site (`accept_once`,
   `post_manual_once`, `post_split_once`, `link_once`). Pour chacun : est-ce vraiment la **dernière acquisition de
   verrou** de la transaction (lis ce qui suit : audit, `conclude_locked_attempt`, commit, `RELEASE_LOCK` du verrou
   nommé) ? Une insertion après lui (audit, `audit_log` et ses clés étrangères — `users`, `companies` ?) prend-elle un
   verrou dans un ordre qui ferme un cycle avec `PUT /bank-accounts/{id}` (sentinelle `companies` en exclusif, puis
   ligne du compte `FOR UPDATE`, puis `count_transactions_locked`), avec la clôture et la réouverture d'un compte
   (`close_in_tx`, `reopen`), avec l'archivage, avec `settle_invoice`/`pay_in_tx_as`, avec les annulations
   (`reconciliation_cancel.rs`, `grouped_settlements.rs`) ? Un `1213` est-il bien rejoué (chemin de l'erreur jusqu'à
   `is_app_deadlock`, par `conclude_locked_attempt` et par le bras `Db` d'`accept_once`) ? Un `1205` (attente de verrou
   dépassée) : que rend chaque route ? Le rattachement qui « ne doit pas faire attendre une clôture d'exercice »
   (C-29-8-21, doc de `link_in_tx`) : la nouvelle demande partagée sur `bank_accounts` fait-elle attendre une clôture de
   **compte** ou d'exercice, et est-ce dit ?
2. **Le bras défensif du mapper** (`supplier_payment_error_to_failed_proposal`, `DbError::BankAccountIsProvider`) :
   est-il vraiment inatteignable ? Si un futur refactor déplaçait le rejugement, rendrait-il ce qu'il prétend ? Le bras
   `DbError::NotFound` du helper : quelle réponse sort par chacun des quatre sites, et est-ce une erreur globale
   acceptable au sens du § *Pattern batch* ?
3. **La course mixte non testée** (lot `rule` + `supplier_invoice` sur un compte converti pendant le lot) : suis le
   chemin au code — `pay_in_tx_as` en `FOR UPDATE` attend-il l'exclusif du `PUT`, refuse-t-il par proposition, le point
   de sauvegarde est-il défait, `rule` a-t-il écrit, le rejugement de fin de lot voit-il `provider`, la réponse est-elle
   juste (tout le sous-lot en `failed[]`, rien d'écrit) ? Et l'ordre inverse (`supplier_invoice` d'abord) ? Le défaut
   est-il réel ou l'angle mort seulement non mesuré ? Un test dédié est-il faisable à coût raisonnable (sonde sur
   `… FROM bank_accounts … FOR UPDATE`) ?
4. Cas limites : lot vide, lot dont toutes les propositions sont refusées par le pré-vol de classement (le rejugement
   tourne-t-il ? sur quoi ?), proposition de groupe, compte archivé puis converti, compte d'une autre société, compte
   en devise, transaction déjà rapprochée, rejeu d'une tentative après interblocage (les `eligible_ids` sont-ils
   recalculés ?), `link_in_tx` qui rend `Ok(Err(_))`.
5. Les tests AC8 : la sonde `PROCESSLIST` vise-t-elle la bonne instruction, peut-elle voir une autre connexion, le test
   peut-il passer sans que le rejugement ait attendu ?

## Lentille A — critères d'acceptation, documentation, contrat

1. **Chaque AC (AC1 à AC11) et chaque décision (D1 à D11)** contre le code et les tests : tenu, testé (test qui peut
   rougir), ou écart déclaré au Dev Agent Record ? L'inventaire clos des routes `/reconciliation/*` : une route oubliée ?
2. **Contrat de l'API (décision du mainteneur)** : les *Notes de version* de la fiche portent-elles l'avertissement **en
   tête**, et disent-elles la décision (correction d'un comportement contraire au contrat) au lieu d'une « lecture
   proposée, à confirmer » ? `docs/api-external.md` porte-t-il un **avertissement explicite de changement de contrat**,
   dans la forme des précédents du guide (`git grep -n "Changement de contrat" docs/api-external.md`), avec la marque de
   version provisoire ? Les six familles, l'ordre des refus, la liste vide de `link-candidates`, ce qui reste ouvert,
   l'angle mort restant (#1476), la table des codes : exacts contre le code ?
3. **Le manuel** `docs/manual/fr/user-manual.tex` (`.tex` seulement ; les PDF ne se régénèrent pas dans une branche
   d'epic) : PayPal, Wise, Stripe, fenêtre de rattachement — chaque phrase neuve dit-elle exactement ce que fait le
   code, sans promesse de trop ni restriction de devise ? Reste-t-il un « angle mort » ou un « ne refuse pas » faux ?
4. **Les doc-comments** touchés et ceux qui devraient l'être (greppe le symptôme : « angle mort », « ne refuse pas »,
   « unreachable », « jamais … `bank_accounts` », « celui de `get_link_candidates` ») sur tout le dépôt.
5. **La fiche dit-elle vrai** : Dev Agent Record, Change Log, décomptes (tests ajoutés, codes du relevé, marques
   `depuis la v0.24.0`, migrations 99) recomptés depuis la source ; mutations M1 à M14 tuées pour la bonne raison
   (journaux) ; gates déclarés contre leurs journaux.

## Rapport

Un seul fichier : `$GATE_LOGS/741-review-p1-<B|E|A>.md` (ta lentille). Verdict chiffré en tête (C / H / M / L). Pour
chaque finding : identifiant (`P1-B1`, `P1-E1`, `P1-A1`…), sévérité (CRITICAL, HIGH, MEDIUM, LOW), fichier et ligne,
extrait cité, scénario, correctif proposé, et **dans le périmètre de la story ou hors périmètre** (un défaut préexistant
que la story ne touche pas est hors périmètre). **Liste des axes exercés ET non exercés** : un « 0 finding » sans elle
ne compte pas.
