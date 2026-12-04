# Story 74-1-garde-compte-prestataire : la réconciliation générique refuse un compte de prestataire (#1468)

Status: done

## Story

En tant que **comptable** qui tient un compte PayPal, Stripe ou Wise dans Kesh,
je veux que **le serveur refuse de rapprocher une transaction de ce compte par la réconciliation générique**, comme
l'écran et le manuel le disent déjà,
afin qu'**une transaction de prestataire ne soit jamais écrite par un autre chemin que la revue de son prestataire** —
une conversion, des frais ou un versement écrits deux fois faussent le solde du prestataire sans que rien ne le
signale.

- Issue : [#1468](https://github.com/guycorbaz/kesh/issues/1468) (`bug`, P2). **Epic 74**
  (`_bmad-output/planning-artifacts/epic-74-nos-defauts.md`), branche `story/74-1-garde-compte-prestataire`, partie de
  `epic/74-nos-defauts`.
- **Aucune migration** (vérifié : la colonne `bank_accounts.provider` existe depuis la Story 38-11b ; le refus se lit
  sur elle). **Aucun code d'erreur neuf** : `BANK_ACCOUNT_IS_PROVIDER` existe (`409`, `crates/kesh-api/src/errors.rs:5354`).
  **Aucune clé i18n neuve** (D9).
- ⚠️ **Refus neufs à l'API** sur des routes de la réconciliation générique (Notes de version) : **correction d'un
  comportement contraire au contrat documenté** — décidé par le mainteneur (question Q1 du fichier d'epic, réponse
  reçue après le développement, appliquée à la revue de code P1) ; avertissement de changement de contrat en tête des
  Notes de version et dans `docs/api-external.md`.
- Modules touchés (quatre, sous la borne de cinq de la règle de splitting préventif) : **kesh-api** (routes de la
  réconciliation), **kesh-db** (un helper de `repositories/bank_accounts.rs`, des commentaires : `invoice_settlements_write.rs`, `reconciliation_link.rs`, `errors.rs`, `bank_accounts.rs`), **documentation**
  (`docs/api-external.md`, `docs/manual/fr/user-manual.tex`), **frontend — deux commentaires seulement**, devenus
  faux (`frontend/src/routes/(app)/reconciliation/+page.svelte:25-27`, `reconciliation-page.test.ts:1-4` : « le
  serveur ne refuse pas toutes ses propositions génériques (angle mort …) ») ; aucun comportement de l'écran ne change
  (D4). Tests : `crates/kesh-api/tests/` (un fichier neuf), `crates/kesh-db/tests/bank_accounts_repository.rs`.

## Constat au code (2026-12-03, `5f61054f7`, branche partie de `fb291efc2`)

Les numéros de ligne sont ceux de `5f61054f7` ; le prompt de la story datait de `fb291efc2`, aucune ligne citée n'a
bougé entre les deux (le kickoff ne touche que des artefacts).

### Ce qui refuse déjà un compte de prestataire

- Le helper `refuse_provider_account(&BankAccount)` (`crates/kesh-api/src/routes/bank_imports.rs:75-85`) rend
  `AppError::Database(DbError::BankAccountIsProvider { bank_account_id })`, jugé « après archivé et clos » sur la
  ligne que le pré-vol lit déjà. Appelants : `bank_imports.rs:1076`, `:1263`, `bank_statements_manual.rs:465`.
- Dans une transaction, **sous verrou** (lecture `FOR UPDATE` de la ligne du compte) : `crates/kesh-db/src/repositories/invoice_settlements_write.rs:212-235`
  (règlement par virement), `supplier_invoices.rs:2578-2596` (`pay_in_tx_as`), `payment_batches.rs:196-197`
  (création d'un lot).
- `DbError::BankAccountIsProvider` → `409 BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId`
  (`crates/kesh-api/src/errors.rs:5352-5365`) ; message `error-bank-account-is-provider`, présent dans les quatre
  locales (`crates/kesh-i18n/locales/fr-CH/messages.ftl:1991`, `de-CH`, `it-CH`, `en-CH` `:1908`).
- Dans `POST /reconciliation/accept`, la proposition **« facture fournisseur » seule** : `pay_in_tx_as` refuse, le
  mapper `supplier_payment_error_to_failed_proposal` sort `FailedProposal` `BANK_ACCOUNT_IS_PROVIDER`
  (`reconciliation.rs:3454-3461`).
- L'écran de la réconciliation générique écarte ces comptes (`frontend/src/routes/(app)/reconciliation/+page.svelte:28`,
  `withoutProviders`).

### Ce qui ne refuse pas (les six familles de #1468)

| # | Route | Pré-vol aujourd'hui | Écriture |
|---|---|---|---|
| 1 | `GET /reconciliation/proposals` (`get_proposals`, `reconciliation.rs:1092`) | `find_by_id_for_company` sur le pool `:1112-1120` : archivé → 404 ; rien d'autre | lecture |
| 2 | `POST /reconciliation/accept` (`post_accept`, `:1712`) | `:1845-1868` : archivé → 404, clos → chaque proposition en `failed[]` `BANK_ACCOUNT_CLOSED` (`closed_account_failed`, `:7133`) | `accept_once` `:1973` : verrou nommé (`with_account_lock`), `accept_batch` `:2118` (un point de sauvegarde par proposition), `accept_one` `:2211` → `accept_one_invoice` `:2604`, `accept_one_split` `:3782`, `accept_one_rule` `:4223`, `accept_one_supplier_invoice` `:3558` (refuse déjà), `reconciliation_group::accept_one_invoice_group` `:169` → `grouped_settlements::settle_invoices_in_tx` (`grouped_settlements.rs:520`), `accept_one_supplier_invoice_group` `:193` → `pay_supplier_invoices_in_tx` (`:2289`, ne passe **pas** par `pay_in_tx_as`) ; commit `:2009-2015` |
| 3 | `POST /reconciliation/manual` (`post_manual`, `:5167`) | `:5202-5218` : archivé → 404, clos → 409 | `post_manual_once` `:5350` : écriture, `UPDATE bank_transactions` `:5461`, audit `:5501`, `conclude_locked_attempt` `:5521` |
| 4 | `POST /reconciliation/split` (`post_split`, `:5596`) | `:5662-5678` : archivé → 404, clos → 409 | `post_split_once` `:5820` : `UPDATE bank_transactions` `:5937`, audit `:5966`, `conclude_locked_attempt` `:5984` |
| 5 | `POST …/transactions/{id}/link` (`post_link_transaction`, `:6762`) et `GET …/link-candidates` (`get_link_candidates`, `:6670`) | `bank_account_of_transaction` (`:6376`) puis `link_preflight` (`:6612-6634`) : archivé → 404, clos → 409, sans compte lié → 412 | `link_once` `:6839` : `locked_link_attempt` (`:6801`), `reconciliation_link::link_in_tx` `:6850` |
| 6 | `GET …/transactions/{id}/group-candidates` (`reconciliation_group::get_group_candidates`, `reconciliation_group.rs:844`) | `bank_account_of_transaction` `:853`, `link_preflight` `:854` | lecture |

`link_preflight` sert aussi `GET …/entry-candidates` (`:6948`) et `POST …/link-entry` (`:7069`), **qui doivent rester
ouverts** : le manuel les donne pour remède (`docs/manual/fr/user-manual.tex:3951` « passez l'écriture à la main,
puis rattachez-y la transaction », `:3955`, `:4164`), et les tests des prestataires les appellent
(`paypal_reconciliation_e2e.rs:558`, `stripe_reconciliation_e2e.rs:567`, `wise_reconciliation_e2e.rs:544`, `:837`,
`:1213`). La garde **ne va donc pas dans `link_preflight` tel quel** (D6).

⚠️ **La fenêtre de dialogue de rattachement de la page d'un prestataire appelle `…/link-candidates`** :
`frontend/src/lib/features/provider/ProviderReviewPage.svelte:754` monte `LinkSettlementModal`, qui charge
`getLinkCandidates(txId)` pour tout crédit **en CHF** (`LinkSettlementModal.svelte:102-104`, `:117-120`), en
`Promise.all` avec `getEntryCandidates` : un `409` sur la première ferait échouer les deux, et la ligne CHF d'un compte
PayPal en francs ne se rattacherait plus à son écriture. C'est ce qui fixe D4.

### Les verrous en présence (établis au code)

- **Le verrou nommé du compte** : `GET_LOCK('reconcile:<base>:<société>:<compte>')` (`kesh-reconciliation/src/mutex.rs:1-30`,
  `with_account_lock` `:75`), pris par toutes les routes d'écriture de la réconciliation ; il les sérialise entre elles,
  **pas** avec les routes de gestion du compte, qui ne le prennent pas.
- **Le `PUT /bank-accounts/{id}`** prend la ligne du compte en **exclusif** (`update_for_company`,
  `kesh-db/src/repositories/bank_accounts.rs:746`, `… AND archived = FALSE FOR UPDATE`) puis juge
  `refuse_provider_change_in_use` (`routes/bank_accounts.rs:979-1004`) — qui **n'a pas d'objet pour un compte qui
  n'était pas d'un prestataire** (`let Some(previous) = before.provider_settings.settings() else { return Ok(()) }`,
  `:986-988`). D'où **#1476** (hors epic) : un compte ordinaire qui porte des transactions devient compte de prestataire
  par un `PUT`. Les routes de gestion tiennent la sentinelle `companies` en exclusif avant la ligne du compte
  (`bank_accounts.rs`, doc de `recheck_open_locked_in_tx`, `:1122` et suivantes) et sont rejouées sur interblocage
  (`retry_app_on_deadlock("bank_accounts::update", …)`, `routes/bank_accounts.rs:1916`).
- **Les revérifications sous verrou existantes** : `recheck_open_locked_in_tx` / `recheck_open_unarchived_locked_in_tx`
  (`bank_accounts.rs:1217`, `:1257`), SQL `… LOCK IN SHARE MODE` sur la clé primaire (`RECHECK_OPEN_LOCKED_SQL`,
  `:1064-1065`), avec leur **règle de position** documentée (`:1099-1121`) : ou bien la redemande d'un partagé déjà
  tenu, ou bien **la dernière acquisition de verrou** de la transaction, après la dernière écriture ; ⛔ jamais avant
  une écriture qui prend un autre verrou (le compte serait tenu avant `companies`, ordre inverse des routes de gestion).
  Les annulations s'en servent ainsi (`grouped_settlements.rs:1886`, `:2043` ; `reconciliation_cancel.rs:1019`),
  et les règlements groupés en fin de règlement (`grouped_settlements.rs:870`, client ; `:2645`, fournisseur).
- **Aucune route d'écriture de la réconciliation générique ne lit aujourd'hui le compte sous verrou**, hors la
  proposition fournisseur (`pay_in_tx_as`, `FOR UPDATE`) et les règlements groupés (`recheck_open_locked_in_tx` en fin
  de `settle_client_inner`, `grouped_settlements.rs:870`). La doc de `ensure_open_in_tx`
  (`bank_accounts.rs:977-982`) l'écrit : « sans fenêtre par invariant … les acceptations de propositions, le rejet, le
  rapprochement manuel et ventilé » — invariant de la clôture (un compte clos ne porte aucune transaction en attente),
  **sans équivalent pour un prestataire** : #1476 laisse un compte mouvementé devenir prestataire.
- **Rejeu sur interblocage** de toutes les routes d'écriture concernées : `post_accept` (`retry_with`, `:1928-1951`),
  `post_manual` (`:5331`), `post_split` (`:5802`), `post_link_transaction` (`:6790`).

## Décisions

- **D1 — Pré-vol hors verrou, puis rejugement sous verrou dans chaque transaction d'écriture.** Le pré-vol, sur le pool,
  donne la réponse rapide et l'ordre des refus (après « archivé » et « clos », comme `refuse_provider_account`). Il ne
  suffit pas : un `PUT` qui pose `provider` (#1476) peut se commettre entre lui et le commit de l'écriture. Chaque
  transaction d'écriture **rejuge** donc le compte par une **lecture verrouillante partagée** de sa ligne,
  `SELECT provider FROM bank_accounts WHERE id = ? AND company_id = ? LOCK IN SHARE MODE` — nouveau helper
  `kesh_db::repositories::bank_accounts::recheck_not_provider_locked_in_tx` (constante publique et cachée
  `RECHECK_NOT_PROVIDER_LOCKED_SQL`, sur le patron de `RECHECK_OPEN_LOCKED_SQL`), qui rend
  `DbError::BankAccountIsProvider`, ou `DbError::NotFound` (bras défensif) si la ligne manque.
  **Position** : la **dernière acquisition de verrou** de la transaction — après la dernière écriture, juste avant
  l'audit quand il suit (manuel, ventilé), ou après tout le lot (acceptation) — la règle de position des
  revérifications d'annulation (`bank_accounts.rs:1099-1121`). **Quatre sites, un par transaction d'écriture** (D2) :
  - `accept_once` (`reconciliation.rs:1988-2007`), dans la fermeture passée à `with_account_lock`, **après**
    `accept_batch` (une fois par lot, non par proposition) ;
  - `post_manual_once`, entre l'`UPDATE bank_transactions` (`:5461-5486`) et l'audit (`:5501`) ;
  - `post_split_once`, entre l'`UPDATE bank_transactions` (`:5937`) et l'audit (`:5966`) ;
  - `link_once` (`:6839`), dans la fermeture, après un `link_in_tx` **réussi** (`Ok(Ok(_))`) — la trace d'audit
    `reconciliation.linked` est écrite **dans** `link_in_tx` (étape 6), le rejugement la suit donc : admis, l'audit
    (`audit_log`, sans clé étrangère vers `bank_accounts`) ne prend aucun verrou de ligne sur le compte ; un refus
    `Ok(Err(_))` de `link_in_tx` n'a rien écrit : pas de rejugement.

  **Ce que garantit le verrou** : la lecture verrouillante lit le dernier état commité et son partagé entre en conflit
  avec l'exclusif du `PUT` (`update_for_company`, `FOR UPDATE`) : ou bien le `PUT` est commité et le rejugement voit
  `provider` → refus, tout défait ; ou bien le rejugement passe d'abord et le `PUT` attend le commit du rapprochement.
  **Aucun rapprochement générique n'est donc commité après qu'un compte est devenu compte de prestataire.**
  **Ce qu'il ne garantit pas** (angle mort assumé, celui de #1476) : un compte rapproché par la réconciliation
  générique **avant** de devenir compte de prestataire garde ses rapprochements ; le `PUT` qui le convertit n'est
  pas refusé. C'est l'objet de #1476, hors epic.

  **Interblocages** (raisonné, non mesuré) : la demande partagée neuve, prise en dernier, après `companies` et
  l'exercice (clés étrangères de l'écriture), est dans l'ordre des routes de gestion (`companies` puis compte) : pas de
  cycle avec elles. Reste le cycle **compte → exercice contre exercice → compte** avec un détenteur de l'exclusif du
  compte qui demande ensuite l'exercice (`settle_invoice`, `pay_in_tx`), déjà décrit et mesuré pour les annulations
  (T29b-3, `rejeu_interblocage_e2e.rs`) : les deux côtés sont rejoués (`invoices::settle`, `supplier_invoices::pay`, et
  les quatre routes ci-dessus). Pour une proposition « facture fournisseur » ou un règlement groupé, la ligne du compte
  est déjà tenue (en exclusif par `pay_in_tx_as`, en partagé par `recheck_open_locked_in_tx`) : la redemande passe sans
  attente. **Cycle à venir, si #1476 est corrigée** : un `PUT` qui compterait les transactions du compte avant de le
  convertir le ferait par `count_transactions_locked` (`bank_accounts.rs:1590`, `LOCK IN SHARE MODE` sur
  `bank_transactions`) en tenant l'exclusif du compte, alors que le manuel, le ventilé et le rattachement tiennent
  la ligne de la transaction (`UPDATE`/`FOR UPDATE`) avant de demander le partagé du compte : cycle transaction →
  compte contre compte → transaction, qu'InnoDB tranche (une victime) ; les quatre routes sont rejouées, le `PUT`
  l'est aussi (`retry_app_on_deadlock("bank_accounts::update", …)`). Aujourd'hui, le `PUT` qui convertit ne compte
  pas (`refuse_provider_change_in_use` est sans objet pour un compte qui n'était pas d'un prestataire, `:986-988`), et
  la clôture lit ses transactions sans verrou (`close_in_tx`, `bank_accounts.rs:1423`). ⚠️ **Mais un second `PUT`**,
  qui change le libellé ou le prestataire du compte **déjà converti** par un premier, compte (`:998`), et le cycle se
  joue dès aujourd'hui contre un **rattachement** (`link_once`) dont le pré-vol a précédé la conversion : le
  rattachement ne tient pas la sentinelle `companies` (il n'écrit rien au journal), le `PUT` la prend puis l'exclusif
  du compte, puis attend la ligne de la transaction que tient le rattachement. Le manuel, le ventilé et l'acceptation
  d'un lot qui écrit tiennent `companies` (clé étrangère de l'écriture) : le second `PUT` attend alors sur
  `companies`, sans cycle. InnoDB tranche, les deux côtés sont rejoués, le rattachement rejoué est refusé au pré-vol *(annoté le 2026-12-03, revue P1, E1 : par le rejugement — le pré-vol est hors de la tentative rejouée)* :
  sans dommage. À écrire dans la doc du helper.
  Angle mort hérité : `innodb_snapshot_isolation` (#669) — sous MariaDB ≥ 11.6, une lecture verrouillante après
  tout commit sur la ligne du compte depuis la vue rend `1020`, comme les revérifications existantes ; sans effet sous
  10.11.

  **Écartées** : (a) corriger #1476 d'abord — hors epic, et la garde serait alors un simple pré-vol ; elle reste vraie
  si #1476 est corrigée plus tard (le rejugement devient défensif, sans coût notable) ; (b) `SELECT … FOR UPDATE` du
  compte **en tête** de la transaction — le compte serait tenu avant `companies`, ordre inverse des routes de gestion :
  le cycle que la Story 28-4 a écarté (`bank_accounts.rs:1111-1121`, ⛔) ; (c) faire prendre le verrou nommé
  `reconcile:…` au `PUT` — touche `routes/bank_accounts.rs`, mélange un `GET_LOCK` et un `FOR UPDATE` dans une route de
  gestion (cycle neuf), et relève de #1476 ; (d) la garde dans chaque `accept_one_*` et dans `grouped_settlements.rs` —
  six sites au lieu d'un pour l'acceptation, et un dépôt (`grouped_settlements.rs`) que les annulations partagent ;
  (e) un pré-vol seul — la fenêtre de #1476 resterait ouverte, ce que le fichier d'epic interdit (« la garde n'est sûre
  que rejugée sous le verrou du compte »).

- **D2 — Lot d'acceptation : refus par proposition, `200` (§ *Pattern batch*).** Pré-vol (`post_accept`, après le
  compte clos `:1857-1868`, avant le classement des transactions `:1869`) : un compte de prestataire rend `200`,
  `accepted: []`, **chaque** proposition reçue dans `failed[]`, `errorCode: "BANK_ACCOUNT_IS_PROVIDER"`,
  `details: { "bankAccountId": <id> }`, sans lire les transactions ni prendre le verrou — exactement la forme de
  `closed_account_failed`. Rejugement (D1) en fin de lot : si le compte est devenu compte de prestataire, la
  transaction est **défaite en entier** (rien de ce que le lot a écrit ne reste) et **chaque proposition du sous-lot
  éligible** sort dans `failed[]` avec ce code, réunie aux refus du pré-vol par `merge_failed_in_order` ; `200`. Un
  refus du compte vaut pour tout le lot, comme le compte clos ; un lot partiellement écrit sur un compte de prestataire
  serait précisément le défaut. Le constructeur est **unique** (DRY) : `provider_account_failed(ids, bank_account_id)`,
  à côté de `closed_account_failed` (`:7133`) ; le bras
  `DbError::BankAccountIsProvider` de `supplier_payment_error_to_failed_proposal` (`:3457-3461`) passe par lui.
  `closed_account_failed` garde sa signature (`provider_accept.rs:111-114` et `stripe.rs:58` l'importent).
  ⚠️ Chacun des deux constructeurs garde son code écrit **`error_code: "…"`** : la recette du relevé des codes de
  `failed-proposal-label.test.ts` (en-tête, `grep -oE 'error_code: "[A-Z_]+"'`) lit cette forme ; un corps commun qui
  recevrait le code en paramètre ferait disparaître `BANK_ACCOUNT_CLOSED` du relevé. Un corps commun, s'il y en a un,
  ne factorise que l'itération sur les identifiants.
  ⚠️ **Le bras `DbError::BankAccountIsProvider` du mapper devient défensif et redondant, et plus aucun test ne
  l'atteint** : un refus de `pay_in_tx_as` sous verrou ne peut venir que d'un `provider` commité, que le rejugement
  de fin de lot voit aussi — il défait alors tout le lot et **remplace** `failed[]` en entier (le refus par
  proposition du mapper ne sort donc jamais). Le bras reste (le retirer renverrait un refus inconnu en
  `DATABASE_ERROR` si un futur refactor déplaçait le rejugement), son commentaire est corrigé (AC10) ; le test
  `reconciliation_e2e.rs:10953`, lui, n'exerce plus que le pré-vol. Le cas **mixte** de la course — un lot
  `rule` + `supplier_invoice`, où la proposition fournisseur est refusée par proposition au `FOR UPDATE` de
  `pay_in_tx_as` pendant que la proposition `rule` a déjà écrit — n'est tenu que par le rejugement ; il n'a pas de
  test dédié (sa sonde viserait une autre instruction, `… FROM bank_accounts … FOR UPDATE`), c'est un angle mort
  assumé, que le Dev Agent Record peut lever par un cinquième cas d'AC8. *(Annoté le 2026-12-03, revue de code P1, E3 : levé —
  test `ac8_une_course_mixte_defait_tout_le_lot`, sonde sur `BANK_SETTLEMENT_ACCOUNT_LOCK_MARKER`, commit `5e8ad3373`.)*

- **D3 — `GET /reconciliation/proposals` : `409 BANK_ACCOUNT_IS_PROVIDER`.** Placé après la garde « archivé »
  (`:1117-1120`). C'est l'entrée de la page générique elle-même ; une liste vide **mentirait** à un client de l'API (le
  compte a des transactions en attente, elles se traitent ailleurs) et tairait la cause, à l'encontre du principe de
  `link_preflight` (« ne tait pas la cause sous une liste vide », `:6602-6603`). Cohérent avec les imports génériques
  (`409` à l'aperçu, lecture). La page générique n'envoie jamais ce compte (`withoutProviders`).

- **D4 — `GET …/link-candidates` : `200` et `candidates: []`.** **Position : juste après `link_preflight`, avant la
  lecture de la transaction et le refus « déjà rapprochée »** — le même rang que le `409` du `POST …/link` (D7) et de
  `group-candidates` (D5), comme le veut le doc-comment du handler (« ordre des refus identique à celui du `POST` »,
  `reconciliation.rs:6663-6667`) : ordre des refus de la route, introuvable, archivé, clos, non lié, **prestataire
  (liste vide)**, déjà rapprochée (jamais atteint pour un prestataire : la liste est déjà rendue). Un compte de
  prestataire rend la liste vide, sans lire la transaction. Motif : la
  fenêtre de rattachement **de la page du prestataire** l'appelle pour un crédit en CHF, en `Promise.all` avec
  `entry-candidates` (Constat) ; un `409` y casserait le remède documenté. La liste vide dit vrai — aucun règlement
  n'est rattachable, `POST …/link` le refuse — et c'est la forme que la route rend déjà pour une transaction qu'elle ne
  sert pas (débit, nulle, hors CHF : `docs/api-external.md:1068`). Comportement du frontend inchangé (seuls deux commentaires changent, AC10).

- **D5 — `GET …/group-candidates` : `409 BANK_ACCOUNT_IS_PROVIDER`.** Après `link_preflight`, avant la lecture de la
  transaction (ordre : introuvable, archivé, clos, non lié, **prestataire**, déjà rapprochée). Seule la fenêtre de
  règlement groupé de la page générique l'appelle (`GroupSettlementModal`, depuis `ReconciliationProposals`), qui
  n'atteint jamais ce compte ; l'acceptation d'un groupe le refuse ; même lecture que D3.

- **D6 — `link_preflight` rend le fait, l'appelant décide.** `link_preflight` (`:6612`) rend désormais une petite
  structure (`ledger_account_id`, `currency`, `is_provider`) au lieu du couple ; ses cinq appelants : `…/link` refuse
  (`409`, D1 pour le rejugement), `…/link-candidates` rend la liste vide (D4), `…/group-candidates` refuse (D5),
  `…/entry-candidates` et `…/link-entry` **ignorent** `is_provider` (ouverts). Aucune seconde lecture du compte.

- **D7 — Les refus du pré-vol suivent « archivé » et « clos ».** `post_manual` et `post_split` appellent
  `super::bank_imports::refuse_provider_account(&bank_account)?` (réutilisé, DRY) juste après la garde du compte clos
  (`:5212-5217`, `:5672-5677`), avant `BANK_ACCOUNT_NOT_CONFIGURED` ; `…/link` juge `is_provider` juste après
  `link_preflight` (un compte de prestataire a toujours un compte du plan lié — `ProviderLedgerRequired`,
  `routes/bank_accounts.rs:861-863` —, si bien que l'ordre relatif à `412` est sans effet).

- **D8 — Restent volontairement ouverts** sur un compte de prestataire : `…/cancel` (le manuel dit qu'une transaction
  rapprochée par la page du prestataire « se dé-rapproche comme toute autre », `user-manual.tex:3946`, `:4014`) ;
  `GET …/transactions/{id}` (le dialogue d'annulation) ; `…/entry-candidates`, `…/link-entry` (le remède) ;
  `POST /reconciliation/reject` et `…/unreject` (n'écrivent rien aux livres ; la revue du prestataire reprend une
  transaction rejetée, `provider_accept.rs:1972` ; écarter une proposition de prestataire est #1483, sortie de l'epic) ;
  les règles (`/reconciliation/rules*`, sans compte bancaire, servies aussi aux prestataires).

- **D9 — Aucun message neuf.** Le message `error-bank-account-is-provider` (« … il ne reçoit ni relevé bancaire ni
  règlement de facture. Importez son relevé par sa route, et réglez la facture par un compte interne ou une écriture,
  puis rattachez la transaction. ») vaut pour les refus neufs : le rapprochement manuel ou ventilé d'un compte de
  prestataire est un règlement au sens du message, et « rattachez la transaction » est le remède du manuel. Le contrat
  est le code ; le message n'est pas changé dans les quatre locales.

- **D10 — Les tests vont dans un fichier neuf, un seul montage.** `crates/kesh-api/tests/reconciliation_compte_prestataire_e2e.rs` :
  un montage commun (un compte ordinaire **témoin** et un compte de prestataire PayPal, chacun en CHF, avec les mêmes
  transactions, factures et règlements ; plus les comptes Stripe et Wise de l'AC1 et de l'AC3, dont un **en EUR**)
  sert les six familles, la non-régression et les courses ; six montages dans six
  fichiers existants (`reconciliation_e2e.rs`, `…_manual_e2e.rs`, `…_split_e2e.rs`, `…_link_e2e.rs`,
  `…_group_e2e.rs`, `…_link_entry_e2e.rs`) dupliqueraient le même montage. Fichiers existants étendus :
  `crates/kesh-db/tests/bank_accounts_repository.rs` (T29a-1 et le helper) et le module `tests` de
  `crates/kesh-db/src/repositories/bank_accounts.rs` (T-a45 étendu, AC9). Le test existant
  `reconciliation_e2e.rs:10953` (`accepting_a_supplier_invoice_on_a_provider_account_is_refused_by_name`) garde son
  **corps inchangé** et reste vert : il passe désormais par le pré-vol (D2), même code, même `details` ; seul son
  doc-comment est corrigé (AC10).

- **D11 — L'étiquette du code à l'écran n'est pas ajoutée ici.** `BANK_ACCOUNT_IS_PROVIDER` n'a pas de libellé dans
  `frontend/src/lib/features/reconciliation/failed-proposal-label.ts` (48 codes ; le code est posé dans `failed[]`
  depuis la 38-11b, `reconciliation.rs:3459`, sans y avoir été inscrit) : la page générique montre alors le code brut
  (repli documenté). Elle n'envoie jamais un compte de prestataire ; seule une course l'atteint. Hors périmètre
  (frontend, i18n), défaut préexistant : **issue à ouvrir** (rapport final).

## Inventaire clos des routes `/api/v1/reconciliation/*`

Relevé par `grep -n "routes::reconciliation" crates/kesh-api/src/lib.rs` (lignes `:1103` à `:1166`, `:1200`, `:1204`,
`:1497`, `:1501`) : **dix-huit couples méthode-chemin** (treize routes de la réconciliation, cinq des règles),
toutes classées.

| Route (handler) | Lit le compte de la transaction | Classement |
|---|---|---|
| `GET /proposals` (`get_proposals`) | `:1112` | **à garder** — 409 (D3) |
| `POST /accept` (`post_accept`), types `invoice`, `split`, `rule`, `supplier_invoice`, `invoice_group`, `supplier_invoice_group` | `:1845` ; sous verrou : D1 | **à garder** — `failed[]` (D2) ; `supplier_invoice` **déjà gardé** (`pay_in_tx_as`), désormais par le pré-vol d'abord |
| `POST /reject` (`post_reject`) | `:4801` | **ouvert** (D8) |
| `POST /manual` (`post_manual`) | `:5202` | **à garder** — 409 (D7, D1) |
| `POST /split` (`post_split`) | `:5662` | **à garder** — 409 (D7, D1) |
| `GET /transactions/{id}` (`get_reconciliation_transaction`) | non (lecture d'une transaction et de son écriture) | **ouvert** (D8) |
| `POST /transactions/{id}/cancel` (`post_cancel_reconciliation`) | `:6298` | **ouvert** (D8) |
| `POST /transactions/{id}/unreject` (`post_unreject_transaction`) | `:6490`, `:6495` | **ouvert** (D8) |
| `GET /transactions/{id}/link-candidates` (`get_link_candidates`) | `:6676-6678` | **à garder** — liste vide (D4) |
| `GET /transactions/{id}/group-candidates` (`reconciliation_group::get_group_candidates`) | `reconciliation_group.rs:853-854` | **à garder** — 409 (D5) |
| `POST /transactions/{id}/link` (`post_link_transaction`) | `:6777-6779` | **à garder** — 409 (D7, D1) |
| `GET /transactions/{id}/entry-candidates` (`get_entry_candidates`) | `:6946-6948` | **ouvert** (D6, remède) |
| `POST /transactions/{id}/link-entry` (`post_link_entry`) | `:7067-7069` | **ouvert** (D6, remède) |
| `POST /rules`, `PATCH`/`DELETE /rules/{id}`, `GET /rules`, `GET /rules/{id}` (`reconciliation_rules`) | non (aucun compte bancaire) | **ouvert** (D8) |

Sites **internes** qui lisent le compte d'une transaction dans les chemins d'écriture, et ce que la story en fait :
`accept_one_invoice` `:2838`, `accept_one_split` `:3832`, `accept_one_rule` `:4235` (lecture du compte du plan,
`SELECT journal_account_id … LIMIT 1`, non verrouillante) — **inchangés**, couverts par le pré-vol et le rejugement de
fin de lot ; `grouped_settlements.rs:671` et `:683` (client), `:2470` (fournisseur), `:870`, `:2645` (revérification
« clos ») — **inchangés**, même couverture ; `grouped_settlements.rs:1793`, `:1886`, `:1974`, `:2043` et
`reconciliation_cancel.rs:811`, `:903`, `:1019` (annulations) — **ouverts** (D8) ; `reconciliation_link.rs:412`
(`link_in_tx`) — couvert par D1 dans `link_once` ; `reconciliation_link.rs:1675` (`link_entry_in_tx`) — **ouvert**.
Hors `/reconciliation/*`, les écrivains d'un compte bancaire refusent déjà (Constat) ; les routes des prestataires
(`/paypal|wise|stripe/review|accept`) sont la voie voulue.

## Critères d'acceptation

Chaque AC de comportement a un **témoin** : le même appel sur le compte ordinaire du montage passe (sinon le refus
pourrait venir d'une autre cause et le test passerait à vide). « Rien d'écrit » se mesure par les compteurs
`journal_entries`, `invoice_settlements`, `bank_transactions` au statut `reconciled`, `audit_log`, relevés avant et
après. Les comptes de prestataire du montage couvrent **PayPal** pour chaque famille, et **Stripe** et **Wise** au moins
pour une route de lecture et une d'écriture (la garde lit `provider IS NOT NULL`, non un prestataire nommé),
**dont un compte Wise ou Stripe en devise (EUR)** : la garde ne lit ni la devise ni le prestataire, et le guide comme
le manuel écrivaient l'angle mort « en CHF » / « en francs » — le compte en devise doit être refusé lui aussi, et le
refus de la garde précède alors tout refus de devise propre à la route.

- **AC1 — Propositions.** `GET /reconciliation/proposals?bankAccountId=<prestataire>` → `409 BANK_ACCOUNT_IS_PROVIDER`,
  `details.bankAccountId`. Témoin : `200` avec les propositions. Un compte de prestataire **archivé** rend toujours
  `404` (ordre).
- **AC2 — Acceptation, six types.** `POST /reconciliation/accept` sur le compte de prestataire avec un lot qui porte une
  proposition de **chacun** des six types (`invoice`, `split`, `rule`, `supplier_invoice`, `invoice_group`,
  `supplier_invoice_group`) et une transaction **inexistante** → `200`, `accepted: []`, six + un `failed[]` dans
  l'ordre reçu, tous `BANK_ACCOUNT_IS_PROVIDER` avec `details.bankAccountId` (le refus du compte précède le classement
  des transactions, comme le compte clos) ; rien d'écrit. Témoin : le même lot sur le compte ordinaire accepte les six
  (et refuse l'inexistante en `BANK_TRANSACTION_NOT_FOUND`). Un compte de prestataire **clos** rend
  `BANK_ACCOUNT_CLOSED` (ordre).
- **AC3 — Rapprochement manuel.** `POST /reconciliation/manual` → `409 BANK_ACCOUNT_IS_PROVIDER`, rien d'écrit ; témoin
  `200`. Clos avant prestataire (`409 BANK_ACCOUNT_CLOSED`).
- **AC4 — Éclatement.** `POST /reconciliation/split` → `409 BANK_ACCOUNT_IS_PROVIDER`, rien d'écrit ; témoin `200`.
- **AC5 — Rattachement à un règlement.** Un crédit CHF en attente et un règlement par virement que la règle de la 29-8
  rendrait rattachable (posé en SQL sur le compte de prestataire — l'API le refuse depuis la 38-11b ; sur le témoin, par
  `POST /invoices/{id}/settlements`) : `GET …/link-candidates` → `200`, `candidates: []` ; témoin : le règlement est
  listé. Ordre (D4) : sur une transaction **déjà rapprochée** du compte de prestataire, la même liste vide `200` (le
  refus du compte précède « déjà rapprochée », comme au `POST`) ; témoin : `404 RECONCILIATION_TRANSACTION_NOT_PENDING`
  sur une transaction déjà rapprochée du compte ordinaire. `POST …/link` → `409 BANK_ACCOUNT_IS_PROVIDER`, rien d'écrit, transaction toujours `pending` ; témoin `200`.
- **AC6 — Candidates d'un règlement groupé.** `GET …/group-candidates` → `409 BANK_ACCOUNT_IS_PROVIDER` ; témoin `200`
  avec au moins une facture. Ordre (D5) : sur une transaction **déjà rapprochée** du compte de prestataire, le même
  `409 BANK_ACCOUNT_IS_PROVIDER` (le refus du compte précède « déjà rapprochée ») ; témoin : `404
  RECONCILIATION_TRANSACTION_NOT_PENDING` sur une transaction déjà rapprochée du compte ordinaire.
- **AC7 — Non-régression du remède.** Sur le compte de prestataire, pour un crédit CHF et pour un débit :
  `GET …/entry-candidates` → `200` avec l'écriture passée à la main ; `POST …/link-entry` → `200`, transaction
  `reconciled` ; puis `POST …/cancel` → `200`. Les suites existantes des prestataires restent vertes
  (`paypal_reconciliation_e2e`, `stripe_reconciliation_e2e`, `wise_reconciliation_e2e`), ainsi que
  `reconciliation_e2e.rs:10953`.
- **AC8 — Rejugement sous verrou (la course de #1476).** Pour **chacun des quatre sites** de D1 (acceptation d'un lot
  `rule` + `split`, manuel, éclatement, rattachement à un règlement), sur un compte **ordinaire** (⚠️ **non principal et de type `bank`** : la
  contrainte `chk_bank_accounts_provider` exige, dès que `provider` est posé, `is_primary = 0` et `account_kind =
  'bank'` (`test-schema/0001_schema_squash.sql:240`) — sans cela l'`UPDATE` de `tenue` est refusé et la course ne se
  joue pas ; précédent : `reconciliation_e2e.rs:10968`, `SET is_primary = FALSE, provider = 'paypal', …`) : une connexion
  `tenue` joue le `PUT` de #1476 sans le commettre (`SELECT id FROM bank_accounts WHERE id = ? FOR UPDATE`, puis
  `UPDATE bank_accounts SET provider = 'paypal', provider_account = 'PayPal course' WHERE id = ?`) ; la requête est
  lancée en tâche — son pré-vol, sur le pool, voit encore un compte ordinaire ; elle est **vue en attente** sur
  `RECHECK_NOT_PROVIDER_LOCKED_SQL` (sonde `information_schema.PROCESSLIST`, `INFO LIKE '%SELECT provider FROM
  bank_accounts%LOCK IN SHARE MODE%'`, patron de `credit_card_e2e.rs:786-807`, sans le privilège `PROCESS`) ; `tenue`
  commite ; la requête rend le refus (`409`, ou `200` avec chaque proposition éligible en `failed[]`
  `BANK_ACCOUNT_IS_PROVIDER` pour l'acceptation) et **rien n'est resté écrit** (compteurs, transaction `pending`).
  Contre-épreuve dans le même test : la sonde **voit** l'attente — sans elle, le test prouverait seulement le pré-vol.
  La sonde, partagée par les quatre tests, est une fonction du fichier neuf (DRY ; les copies existantes dans d'autres
  fichiers ne sont pas déplacées). ⚠️ Le lot de la course ne porte **ni** `invoice` **ni** groupe : leur `INSERT INTO
  invoice_settlements` contrôle la clé étrangère `fk_invoice_settlements_settlement_bank` vers `bank_accounts`
  (`test-schema/0001_schema_squash.sql:870`) et attend donc l'exclusif de `tenue` **avant** le rejugement — le refus
  tomberait quand même au rejugement, mais la sonde ne verrait pas l'instruction attendue. Si le développement trouve,
  sur l'un des quatre chemins, une autre lecture verrouillante de la ligne du compte avant le rejugement, il l'écrit au
  Dev Agent Record et la sonde vise cette instruction-là (le rejugement est alors une redemande, sans attente).
- **AC9 — Forme du verrou.** `RECHECK_NOT_PROVIDER_LOCKED_SQL` est une égalité sur la clé primaire en `LOCK IN SHARE
  MODE` : ajouté à la boucle de T29a-1 (`les_reverifications_lisent_la_cle_primaire`,
  `bank_accounts_repository.rs:2717-2739`, `key = PRIMARY`, `type = const`) ; test du helper :
  compte de prestataire → `Err(BankAccountIsProvider { bank_account_id })`, compte ordinaire → `Ok(())`, compte d'une
  autre société → `Err(NotFound)`. **Le texte se contrôle aussi** : l'`EXPLAIN` seul (`const`) ne rougit pas si l'on
  écrit `FOR UPDATE` (mutation M12). Ce contrôle existe déjà pour les deux revérifications — T-a45 étendu,
  `les_reverifications_verrouillent_en_partage` (module `tests` de `kesh-db/src/repositories/bank_accounts.rs:2454-2470` :
  `LOCK IN SHARE MODE` présent, ni `FOR UPDATE` ni `FOR SHARE`) — : la constante neuve est **ajoutée à sa boucle**
  (DRY), non recontrôlée par un test neuf ; la doc de la constante le renvoie à T-a45, comme `RECHECK_OPEN_LOCKED_SQL`
  (`:1060`).
- **AC10 — Documentation.** `docs/api-external.md` : § *Compte bancaire clos* (`:854`) suivi d'un § frère *Compte de
  prestataire* (forme du refus par lot, D2) ; `:1173` (PayPal) — l'« ⚠️ Angle mort » est **retiré** et remplacé par la
  liste des refus neufs (D2 à D5) et la note de D4 (`link-candidates`, liste vide) et de D8 (ce qui reste ouvert), avec
  l'angle mort qui reste (#1476 : rapprochements faits **avant** la conversion du compte) ; `:1189` (Wise, « mêmes
  angles morts ») et `:1237` (Stripe, « les six refus ») — alignés, **sans nombre** (« les refus de PayPal valent pour
  lui ») ; `:1068` (`link-candidates`) et `:968`/`:948` (`group-candidates`) et la table des refus de `…/link`
  (`:1073-1090`) — le cas du compte de prestataire ; table des codes `:1682` — routes ajoutées. Manuel
  `docs/manual/fr/user-manual.tex` : l'angle mort PayPal (`:3955`) et Wise (`:3830`) **retiré**, remplacé par « le
  serveur refuse aussi … » ; Stripe (`:3970`) aligné ; `:4164` (fenêtre de rattachement) : sur la ligne CHF d'un compte
  de prestataire, la section des règlements reste vide. **Seulement le `.tex`**, aucun PDF ; aucun `CHANGELOG.md`.
  **Autres endroits qui décrivent la réconciliation générique ou ses refus, à aligner dans la même passe** :
  `docs/api-external.md:872` (§ « Rapprocher un compte PayPal », « ne se rapproche pas par `GET …/proposals` et
  `POST …/accept` » : ajouter que le serveur refuse ces routes pour ce compte) ; `:1014` (tableau des refus d'un
  règlement groupé : la ligne `BANK_ACCOUNT_NOT_CONFIGURED`, `BANK_ACCOUNT_NOT_FOUND`, `BANK_ACCOUNT_CLOSED` reçoit
  `BANK_ACCOUNT_IS_PROVIDER`, `bankAccountId`) ; le § frère *Compte de prestataire* couvre **les six familles**
  (proposals, accept, manual, split, link / link-candidates, group-candidates), avec l'ordre « archivé, clos,
  prestataire » ; `:866` (manuel et ventilé : refus de la contrepartie, placé **après** celui du compte). Les
  lignes de manuel cherchées : `grep -n "ne refuse pas\|Angle mort" docs/manual/fr/user-manual.tex` (deux sites
  seulement, `:3830` et `:3955`, relevés).
  **Formulation des paragraphes neufs** : la restriction « en CHF » / « en francs » de l'angle mort retiré **ne se
  reporte pas** dans les phrases neuves (la garde ne lit pas la devise, cf. AC1) ; chaque paragraphe neuf du guide
  porte une marque *(depuis la v0.24.0)* **provisoire** — la release n'est pas fixée (release visée sans migration,
  ordre des releases : § *Ordre des releases*). ⚠️ **Aucun outil ne la contrôle** (`scripts/prepare-release.sh` ne lit
  pas les marques du guide ; aucune garde de `textes_coherents.rs` non plus) : le rappel est écrit dans les *Notes de
  version* de la fiche, que l'assemblage du `CHANGELOG.md` lit à la release — corriger la marque au numéro du tag
  (`grep -n "depuis la v0.24.0" docs/api-external.md`).
  Commentaires de code alignés : le doc-comment du test `reconciliation_e2e.rs:10948-10952`
  (`accepting_a_supplier_invoice_on_a_provider_account_is_refused_by_name` : « `pay_in_tx_as` la refuse » devient
  faux, le pré-vol de D2 refuse d'abord) et le commentaire du bras `DbError::BankAccountIsProvider` du mapper
  (`reconciliation.rs:3454-3456`, même formule ; bras défensif, D2) ;
  `crates/kesh-db/src/repositories/invoice_settlements_write.rs:204-205` (« Même angle
  mort que la carte (acceptations de la réconciliation) » ne vaut plus pour le prestataire) ;
  `reconciliation_link.rs:307-311` (« Le rattachement ne prend **jamais** … `bank_accounts` » : vrai de `link_in_tx`,
  plus de la route — ajouter que `link_once` prend, **après** lui, le partagé du compte, `recheck_not_provider_locked_in_tx`) ;
  doc de `ensure_open_in_tx` (`bank_accounts.rs:977-982`, « sans fenêtre par invariant … acceptations, rapprochement
  manuel et ventilé » : l'invariant est celui de la clôture, il ne vaut pas pour un prestataire, cf. #1476) ; doc de `DbError::BankAccountIsProvider`
  (`kesh-db/src/errors.rs:2040-2049`, liste de ses lieux) ; doc de `refuse_provider_account` (`bank_imports.rs:70-74`,
  ses appelants) ; doc de `link_preflight` (D6). **Doc-comments des handlers qui énumèrent l'« ordre des refus »**, à
  compléter du refus du compte de prestataire à son rang : `get_link_candidates` (`reconciliation.rs:6664-6668` —
  liste vide, D4), `post_link_transaction` (`:6744-6755` — `409`, et le rejugement sous verrou), et
  `get_group_candidates` (`reconciliation_group.rs:831-836`, « Ordre des refus, celui de `get_link_candidates` » : ne
  vaut plus pour un compte de prestataire — le groupe rend `409` où la liste des règlements rend vide ; même remarque
  pour `docs/api-external.md:968`, « dans l'ordre de `GET …/link-candidates` »). **Frontend** : les deux commentaires
  qui disent que le serveur ne refuse pas (`frontend/src/routes/(app)/reconciliation/+page.svelte:25-27`,
  `frontend/src/routes/(app)/reconciliation/reconciliation-page.test.ts:1-4`) — le filtre `withoutProviders` reste,
  il n'est plus la seule barrière. Symptôme grepé avant de déclarer fini :
  `grep -rnIi "angle mort\|ne refuse pas" docs/api-external.md docs/manual/fr/user-manual.tex crates frontend/src | grep -iE "paypal|wise|stripe|prestataire|provider"`
  ne rend plus que des angles morts sans rapport avec la réconciliation générique.
- **AC11 — Rien d'autre ne bouge.** Aucune migration (`ls crates/kesh-db/migrations/*.sql | wc -l` inchangé : **99**,
  recompté le 2026-12-03 à `6aac48602`) ; aucune clé i18n ; les routes de D8 rendent les mêmes réponses qu'avant (couvertes par leurs suites) ;
  le littéral `"BANK_ACCOUNT_IS_PROVIDER"` reste **un seul** site de construction dans `reconciliation.rs` (le
  constructeur de D2), et `BANK_ACCOUNT_CLOSED` garde sa forme `error_code: "…"` (D2) : la recette du relevé des codes
  (en-tête de `failed-proposal-label.test.ts`), rejouée et notée au Dev Agent Record, rend le même ensemble qu'avant.

## Tâches

Tests d'abord : chaque test d'AC est écrit **et vu rouge** sur le code d'avant (sauf AC7, non-régression, et AC9 pour le
helper qui n'existe pas encore), puis le code.

1. **Montage** (`reconciliation_compte_prestataire_e2e.rs`) : société, exercice, compte ordinaire et compte de
   prestataire (PayPal CHF ; Stripe et Wise pour AC1 et AC3, dont un **en EUR**), chacun lié à un compte du plan de sa
   devise ; transactions en attente
   (crédits, débits), factures client et fournisseur validées, règle active, règlement rattachable (AC5). Poser le
   prestataire **par SQL** sur un compte déjà mouvementé est permis au montage (c'est précisément l'état de #1476) ;
   sinon `POST /bank-accounts` avec `paypal: {…}` puis transactions en SQL. ⚠️ Le compte posé prestataire par SQL (et
   le compte ordinaire de l'AC8) est **non principal** (`is_primary = FALSE`) et de type `bank` : `chk_bank_accounts_provider`
   l'exige (`reconciliation_e2e.rs:10968`). Helpers de comptage « rien d'écrit ».
2. **Tests AC1 à AC6**, chacun avec son témoin ; **vus rouges** au code d'avant (le compte de prestataire est servi ou
   écrit), journal du rouge au Dev Agent Record.
3. **Test AC7** (non-régression), vert avant et après.
4. **Helper `recheck_not_provider_locked_in_tx`** et sa constante (`kesh-db/src/repositories/bank_accounts.rs`, à côté
   de `recheck_open_locked_in_tx`, doc : contrat, position, interblocages, #669, renvoi à la doc de
   `recheck_open_locked_in_tx` plutôt que la recopier) ; tests AC9 : `EXPLAIN` et helper dans `bank_accounts_repository.rs`, texte par la boucle de T-a45 étendu (module `tests` de `bank_accounts.rs`).
5. **Tests AC8** (quatre courses), écrits ici, **vus rouges** une fois la tâche 6 faite et **avant** la tâche 7 (le
   pré-vol seul laisse passer ; avant la tâche 6 ils rougiraient pour une autre cause, le compte étant servi).
6. **Pré-vols** : `provider_account_failed` (D2) et le pré-vol de `post_accept` ; `refuse_provider_account` dans
   `post_manual` et `post_split` (D7) ; 409 de `get_proposals` (D3) ; `link_preflight` → structure (D6) et ses cinq
   appelants (D4, D5, D7).
7. **Rejugements** aux quatre sites de D1. Pour l'acceptation : la fermeture rend `ReconciliationError::Db(DbError::BankAccountIsProvider{..})`
   (ou une variante de résultat équivalente ; les identifiants éligibles se prennent **avant** que `proposals` soit déplacée dans la fermeture `async move`) ; `accept_once` la traduit, **après avoir laissé tomber `tx_outer`**
   (rollback), en `AcceptResponse { accepted: [], failed: provider_account_failed(<identifiants éligibles>) }` ; le
   commentaire du bras `ReconciliationError::Db` (`:2047-2056`, « unreachable en pratique ») est corrigé ; le bras défensif `DbError::NotFound` du helper (compte disparu) reste, lui, une `AppError` par ce même bras (cas structurel, non une erreur par proposition). Manuel,
   ventilé, rattachement : l'erreur sort par `conclude_locked_attempt` (`:6007`), qui défait et rend `409` par le
   mapping existant (`errors.rs:5354`).
8. **Mutations**, jouées et notées au Dev Agent Record (rouge attendu) : M1 retirer le pré-vol de `post_accept` →
   AC2 ; M2 retirer `refuse_provider_account` de `post_manual` → AC3 ; M3 idem `post_split` → AC4 ; M4 ignorer
   `is_provider` dans `post_link_transaction` → AC5 ; M5 rendre la liste au lieu du vide dans `link-candidates` → AC5 ;
   M6 ignorer `is_provider` dans `group-candidates` → AC6 ; M7 à M10 retirer chacun des quatre rejugements → AC8 du site ;
   M11 refuser dans `entry-candidates` → AC7 ; M12 `FOR UPDATE` au lieu de `LOCK IN SHARE MODE` dans la constante →
   AC9 (`EXPLAIN` reste `const` : c'est la boucle de T-a45 étendu, qui lit le texte, qui la tue) ;
   M13 poser le refus du compte de prestataire **avant** celui du compte clos (`post_accept`, `post_manual`) → AC2,
   AC3 (ordre) ; M14 déplacer le refus de `link-candidates` ou de `group-candidates` **après** « déjà rapprochée »
   → AC5, AC6 (ordre).
9. **Documentation** (AC10), symptôme grepé (« angle mort », « ne refuse pas », « six refus », « mêmes angles morts », « celui de `get_link_candidates` » ; `frontend/src` compris).
10. **Gates** (fichier d'epic, § *Gates*) : `cargo fmt --check`, `clippy -D warnings`, nextest du workspace au dernier
    commit de code (la story touche un dépôt `kesh-db` : gate complet même en boucle, `CLAUDE.md` § exception
    `kesh-db`) ; frontend (deux commentaires, AC10) : les quatre gates du fichier d'epic — `npm run check`,
    `lint-i18n-ownership`, `test:unit`, `build` ; E2E partiel :
    `reconciliation-link.spec.ts`, `reconciliation-link-entry.spec.ts`, `reconciliation-group.spec.ts`,
    `reconciliation-manual.spec.ts`, `reconciliation-split.spec.ts`, `reconciliation.spec.ts`, `paypal-import.spec.ts`,
    `stripe-import.spec.ts`, `wise-import.spec.ts`. Aucune capture d'écran (aucun contrôle visible touché).
    Le nextest du workspace rejoue l'inventaire clos `bank_account_closed_inventory.rs` (écrivains des sept tables,
    fenêtre de la clôture) : la story n'ajoute aucun littéral d'écriture et ne touche aucune fonction de son registre
    `FENETRE` ; s'il en rougit une, le développement classe l'entrée au lieu d'assouplir le test.

## Notes de version

⚠️ **Changement de contrat de l'API — correction d'un comportement contraire au contrat documenté** (décision du
mainteneur, Q1 du fichier d'epic). Un compte bancaire de prestataire (PayPal, Stripe, Wise) ne se rapproche
que par la revue de son prestataire. La réconciliation générique le refuse désormais côté serveur : `GET
/reconciliation/proposals`, `POST /reconciliation/manual`, `POST /reconciliation/split`, `POST
/reconciliation/transactions/{id}/link` et `GET …/group-candidates` rendent `409 BANK_ACCOUNT_IS_PROVIDER`
(`details.bankAccountId`) ; `POST /reconciliation/accept` rend `200` avec chaque proposition dans `failed[]`, même
code, rien d'écrit ; `GET …/link-candidates` rend une liste vide. Le guide de l'API et le manuel disaient ces comptes
écartés de la réconciliation générique et décrivaient ce passage comme un angle mort ; il est fermé, y compris contre
un compte converti en compte de prestataire pendant l'opération. Reste un angle mort : un compte rapproché par la
réconciliation générique **avant** d'être converti en compte de prestataire garde ses rapprochements, et rien
n'empêche encore de convertir un compte qui porte des transactions (#1476). Restent ouverts, parce qu'ils sont le remède :
rattacher une transaction à une écriture déjà passée (`…/entry-candidates`, `…/link-entry`) et annuler un
rapprochement. Aucune migration. (#1468)

*Rappel pour l'assemblage de la release (à retirer du `CHANGELOG.md`)* : les paragraphes neufs de `docs/api-external.md`
portent la marque provisoire *(depuis la v0.24.0)* ; la corriger au numéro du tag si la release en prend un autre
(`grep -nE "0\.24\.0" docs/api-external.md docs/manual/fr/user-manual.tex` : depuis la revue du code d'intégration,
les marques des 74-2, 74-3 et 74-4a ont la même forme).

## Change Log

- 2026-12-03 : fiche créée (autonomie), `ready-for-dev` ; choix C-741-1 à C-741-11 au registre
  `epic-74-choix-autonomes.md`. Validation à lancer par l'orchestrateur.
- 2026-12-03 — **Validation P1** : C/H/M/L = 0/0/4/5. Axes lus au code (lignes relues, non crues sur parole).
  - M1 : D4 ne fixait pas le rang de la liste vide de `link-candidates`, alors que le handler promet l'ordre du `POST`
    (`reconciliation.rs:6663-6667`) → rang fixé juste après `link_preflight`, avant « déjà rapprochée » ; AC5 teste cet
    ordre ; registre C-741-4 corrigé.
  - M2 : l'`UPDATE` de la course (AC8) et le compte prestataire du montage échouent à `chk_bank_accounts_provider`
    (`is_primary = 0`, `account_kind = 'bank'`, `0001_schema_squash.sql:240`) → exigé de l'AC8 et de la tâche 1
    (précédent `reconciliation_e2e.rs:10968`).
  - M3 : deux doc-comments deviennent faux (`reconciliation_link.rs:307-311`, « ne prend jamais `bank_accounts` » ;
    `ensure_open_in_tx`, `bank_accounts.rs:977-982`) → ajoutés à la liste des commentaires de l'AC10.
  - M4 : endroits documentaires omis (`api-external.md:872`, `:1014`, `:866`, couverture des six familles dans le § frère)
    → ajoutés à l'AC10 ; manuel : deux sites seulement (`:3830`, `:3955`), recomptés.
  - L1 : rang du rejugement de `link_once` précisé (après l'audit de `link_in_tx`, admis). L2 : tâche 5, ordre du rouge
    contradictoire, reformulé. L3 : identifiants éligibles à prendre avant le `async move` ; bras `NotFound` défensif
    nommé. L4 : cycle à venir si #1476 est corrigée (`count_transactions_locked`), noté à D1. L5 : chemin de
    `invoice_settlements_write.rs` (kesh-db) qualifié, liste des commentaires du module kesh-db complétée.
  - Symptôme grepé (« liste vide », « après les refus existants », « dans leur ordre », `invoice_settlements_write`) dans
    la fiche et le registre : résidus traités (registre C-741-4).
  - **Exercés** : 1 (citations de lignes : `reconciliation.rs`, `bank_imports.rs`, `errors.rs`, i18n quatre locales,
    `reconciliation_link.rs`, frontend `LinkSettlementModal`) ; 2 (dix-huit couples méthode-chemin recomptés sur
    `lib.rs` ; appelants de `reconciliation_repo`, `link_preflight` : cinq) ; 3 (verrous : `update_for_company`,
    `close_in_tx`, `count_transactions_locked`, `link_in_tx`, accept/manual/split — pas de lecture verrouillante du
    compte avant le rejugement, sonde `credit_card_e2e.rs:786-807` conforme) ; 4 ; 5 ; 6 (témoins, mutations) ; 7 ;
    8. **Non exercés** : aucune exécution (interdits : ni `cargo` ni test, la course et l'`EXPLAIN` ne sont pas
    rejoués) ; le rendu du manuel en PDF ; les suites E2E Playwright existantes (non lues une à une) ; le
    comportement sous MariaDB ≥ 11.6 (#669).
- 2026-12-03 — **Validation P2** : C/H/M/L = 0/0/2/5. Contexte frais ; lignes relues au code, remédiations de P1
  revérifiées (M1 rang de D4 conforme au doc du handler `:6664` ; M2 `chk_bank_accounts_provider` relu,
  `0001_schema_squash.sql:240` ; M3 `reconciliation_link.rs:307-311` et `bank_accounts.rs:977-982` relus ; M4 sites
  `api-external.md:866`, `:872`, `:1014` relus ; L1 audit de `link_in_tx` à l'étape 6, `reconciliation_link.rs:449-470` ;
  L3 `async move |tx_inner|` d'`accept_once`, `:1993` ; L4 `count_transactions_locked`, `bank_accounts.rs:1590-1597`) :
  aucune n'introduit de défaut.
  - M1 : deux commentaires du frontend deviennent faux et n'étaient ni à l'AC10 ni dans le grep de fin
    (`frontend/src/routes/(app)/reconciliation/+page.svelte:25-27`, `reconciliation-page.test.ts:1-4`, « le serveur ne
    refuse pas toutes ses propositions génériques (angle mort …) ») → ajoutés à l'AC10, grep étendu à `frontend/src` et
    à « ne refuse pas » ; en-tête : quatre modules (frontend : commentaires seuls) ; tâche 10 : les quatre gates
    frontend du fichier d'epic (`check`, `lint-i18n-ownership`, `test:unit`, `build`), non deux.
  - M2 : trois doc-comments de handler énumèrent l'« ordre des refus » et deviennent incomplets ou faux
    (`get_link_candidates` `reconciliation.rs:6664`, `post_link_transaction` `:6744`, `get_group_candidates`
    `reconciliation_group.rs:831` — « celui de `get_link_candidates` » ne vaut plus : `409` contre liste vide ; même
    remarque à `api-external.md:968`) → ajoutés à l'AC10.
  - L1 : le Constat rangeait `grouped_settlements.rs:870` et `:2645` parmi les annulations ; ce sont les fins de
    `settle_client_inner` et `pay_supplier_inner` → corrigé. L2 : citation du remède du manuel `:3942` → `:3951`
    (« passez l'écriture à la main, puis rattachez-y la transaction »). L3 : AC11 « 91 au moins » → **99**, recompté.
    L4 : D2 — `stripe.rs:58` importe aussi `closed_account_failed` ; un corps commun qui recevrait le code en paramètre
    ferait sortir `BANK_ACCOUNT_CLOSED` de la recette du relevé (`grep -oE 'error_code: "[A-Z_]+"'`) → chaque
    constructeur garde sa forme `error_code: "…"`, AC11 reformulé (recette rejouée au Dev Agent Record). L5 : AC5,
    témoin « sur la même transaction d'un compte ordinaire » (impossible) → « une transaction déjà rapprochée du
    compte ordinaire ».
  - Symptômes grepés dans la fiche (« non touché », `3942`, `\b91\b`, « corps privé », « même transaction d »,
    « Frontend inchangé », « annulations s'en ») : résidus traités (D4, tâche 9). Registre `epic-74-choix-autonomes.md`
    inchangé (aucun choix ne change).
  - **Exercés** : 1 (constat : `reconciliation.rs` — pré-vols `:1112`, `:1845-1868`, `:5202-5218`, `:5662-5678`,
    `link_preflight` `:6612-6633`, handlers, `conclude_locked_attempt` `:6007`, `closed_account_failed` `:7133`,
    mapper `:3457-3461` ; `bank_imports.rs:75-85` ; `errors.rs:5354` ; i18n quatre locales ; `bank_accounts.rs` dépôt et
    route ; `LinkSettlementModal.svelte:102-120`, `ProviderReviewPage.svelte:754`, `+page.svelte:25-28`) ; 2 (dix-huit
    couples recomptés sur `lib.rs:1102-1204`, `:1496-1501` ; écrivains `status = 'reconciled'` hors
    `/reconciliation/*` : `provider_review.rs`, `provider_accept.rs` — voie voulue ; `link_preflight` : cinq appelants ;
    `settle_invoices_in_tx` et `pay_supplier_invoices_in_tx` : un appelant chacun ; MCP : aucun appel) ; 3 (verrous :
    `with_account_lock`, clés étrangères vers `bank_accounts` du squash — six, dont `invoice_settlements` seule écrite
    par les chemins de la story ; position des quatre rejugements, aucune lecture verrouillante du compte avant eux sur
    manuel, ventilé, rattachement, lot `rule`+`split` ; sentinelle `companies` de `journal_entries` ; cycles avec le
    `PUT` ; rejeu d'un `1213` du rejugement par le bras `Db` d'`accept_once` et `is_app_deadlock`) ; 4 (pré-vol et
    rejugement en `failed[]`, `200`, `details.bankAccountId`, bras `NotFound` défensif) ; 5 (409 / liste vide ;
    appelants frontend de `proposals`, `link-candidates`, `group-candidates`) ; 6 (témoins, sonde
    `credit_card_e2e.rs:786-807`, boucle T29a-1 `bank_accounts_repository.rs:2718-2740` et ordre des `?`, mutations) ;
    7 (doc API et manuel relus aux lignes citées ; manuels DE/EN/IT : README seuls ; manuel d'administration : rien ;
    `website/`, `README.md` : rien) ; 8 (migrations recomptées ; gates du fichier d'epic ; nombre de modules ; tests
    existants des prestataires : n'appellent que `entry-candidates`, `link-entry`, `cancel` et `GET …/transactions/{id}`).
    **Non exercés** : aucune exécution (ni `cargo`, ni test, ni `EXPLAIN`, ni course) ; rendu PDF ; specs Playwright
    lues seulement par grep (`group-candidates`) ; MariaDB ≥ 11.6 (#669) ; l'ordre de contrôle des clés étrangères
    d'InnoDB (raisonné, comme dans la doc de `recheck_open_locked_in_tx`).

- 2026-12-03 — **Validation P3** : C/H/M/L = 0/0/1/4. Contexte frais ; remédiations de P1 et de P2 revérifiées au code
  (rang de D4, `chk_bank_accounts_provider`, doc-comments `reconciliation_link.rs:307-311` et `bank_accounts.rs:977-982`,
  deux commentaires du frontend, trois doc-comments de handler, `async move |tx_inner|` d'`accept_once` `:1993`) :
  aucune n'introduit de défaut.
  - M1 : le doc-comment du test `reconciliation_e2e.rs:10948-10952` et le commentaire du bras `BankAccountIsProvider`
    du mapper (`reconciliation.rs:3454-3456`) disent « `pay_in_tx_as` la refuse » : faux dès que le pré-vol de D2
    refuse d'abord ; et le bras devient redondant (un refus sous verrou implique un `provider` commité, que le
    rejugement voit aussi et qui remplace `failed[]` en entier), sans test qui l'atteigne → les deux commentaires
    ajoutés à l'AC10, D2 dit le bras défensif, le rôle réduit du test `:10953` et le cas mixte de course (`rule` +
    `supplier_invoice`) comme angle mort assumé.
  - L1 : AC1/AC3 ne couvraient que des comptes en CHF alors que la garde ne lit pas la devise (le guide et le manuel
    écrivaient « en CHF » / « en francs ») → un compte Wise ou Stripe en EUR à l'AC1, et la restriction n'est pas
    reportée dans les phrases neuves (AC10). L2 : l'ordre de D5 (`group-candidates` : prestataire avant « déjà
    rapprochée ») n'avait pas de test → AC6 ; mutations M13 et M14 (ordre) ajoutées à la tâche 8. L3 : AC9 ne portait
    pas la lecture du texte de la constante que la mutation M12 exige → AC9. L4 : marque de version des paragraphes
    neufs du guide non dite → *(depuis la v0.24.0)* provisoire, confirmée à la préparation de la release (AC10) ;
    l'inventaire clos `bank_account_closed_inventory.rs` (non touché : aucun littéral d'écriture neuf) nommé à la
    tâche 10.
  - Symptômes grepés (« en CHF », « en francs », « pay_in_tx_as la refuse », « M12 », `FOR UPDATE` de la sonde) dans la
    fiche : résidus traités (D2, AC1, AC9, AC10, tâche 8). Registre `epic-74-choix-autonomes.md` inchangé (aucun choix
    ne change).
  - **Exercés** : 1 (`reconciliation.rs` pré-vols `:1092-1135`, `:1840-1868`, `:5196-5225`, `link_preflight`
    `:6606-6634`, `accept_once` `:1973-2075`, `link_once` `:6795-6870`, mapper `:3436-3466` ; `bank_imports.rs:66-90` ;
    `mutex.rs:60-170` ; `reconciliation_link.rs:300-475` ; `bank_accounts.rs:1060-1070`, `:1210-1300` ; manuel
    `:3830`, `:3946`, `:3951`, `:3955`, `:4014`, `:4164` ; guide `:854`, `:872`, `:948`, `:968`, `:1014`, `:1068`,
    `:1073-1090`, `:1173`, `:1189`, `:1237`, `:1682`) ; 2 (écrivains `status = 'reconciled'` et `matched_entry_id`
    recomptés sur `crates/*/src` : tous couverts ou voie des prestataires ; appelants d'`accept_once`/`accept_batch`,
    `link_preflight`, `mark_reconciled_in_tx` ; aucun appel MCP ; tests existants des prestataires : seuls
    `…/link-entry`, `…/cancel`, `GET …/transactions/{id}`, aucune route gardée) ; 3 (`with_account_lock` : le
    `RELEASE_LOCK` ne prend aucun verrou ; `link_in_tx` crée la vue à l'étape 4.3 puis le rejugement, lecture
    verrouillante, suit — sans effet sur l'invariant « une écriture, une transaction » ; les `SELECT journal_account_id
    … FROM bank_accounts` de `accept_one_*` sont non verrouillants, la sonde ne les confond pas ; rejeu d'un 1213 du
    rejugement) ; 4 ; 5 (guide et manuel : cohérents avec les routes voisines) ; 6 (témoins, ordre, mutations, boucle
    T29a-1 `bank_accounts_repository.rs:2710-2740` : ne lit pas le texte) ; 7 (guide, manuel FR, catalogues i18n des
    quatre locales : message présent ; aucun test de `textes_coherents.rs` ne pose l'angle mort) ; 8 (nombre de
    modules, aucune migration, `bank_account_closed_inventory.rs` : registre et `FENETRE` non touchés).
    **Non exercés** : aucune exécution (ni `cargo`, ni test, ni `EXPLAIN`, ni course) ; rendu PDF ; MariaDB ≥ 11.6
    (#669) ; manuels DE/EN/IT (README seuls, relus en P2) ; specs Playwright (grep seulement).

- 2026-12-03 — **Validation P4** : C/H/M/L = 0/0/1/4. Contexte frais ; remédiations de P3 revérifiées au code : bras
  `BankAccountIsProvider` du mapper (`reconciliation.rs:3454-3462`) défensif — exact (un refus de `pay_in_tx_as` sous
  `FOR UPDATE` implique un `provider` commité que le rejugement de fin de lot voit, la ligne restant tenue) ; cas mixte
  `rule` + `supplier_invoice` — exact ; compte en EUR (AC1) — aucune garde de devise dans `get_proposals` ni
  `post_manual` avant le pré-vol, sans contradiction ; ordre de D5 (AC6) conforme à `reconciliation_group.rs:853-866` ;
  AC9 et marque de version : deux défauts ci-dessous.
  - M1 : AC10 disait la marque provisoire *(depuis la v0.24.0)* « confirmée à `scripts/prepare-release.sh` » — le
    script ne lit aucune marque du guide (`grep "depuis la" scripts/prepare-release.sh` : rien qui la concerne), ni
    aucune garde de `textes_coherents.rs` : garde-fou inexistant → AC10 le dit, rappel écrit dans les *Notes de
    version* (lues à l'assemblage du `CHANGELOG.md`), avec le `grep` de contrôle.
  - L1 : AC9 faisait écrire un contrôle de texte neuf alors que T-a45 étendu
    (`les_reverifications_verrouillent_en_partage`, `bank_accounts.rs:2454-2470`) le fait déjà pour les deux
    revérifications, `FOR SHARE` compris → la constante neuve s'ajoute à sa boucle (AC9, D10, tâches 4 et 8 M12 ;
    registre C-741-10).
  - L2 : D10 disait le test `reconciliation_e2e.rs:10953` « inchangé » alors que l'AC10 corrige son doc-comment →
    « corps inchangé, doc-comment corrigé ».
  - L3 : résidu de P3 L1 — D10 (« chacun en CHF ») et la tâche 1 ne portaient pas le compte en EUR → ajouté (compte du
    plan en EUR).
  - L4 : D1 disait le cycle `count_transactions_locked` « aujourd'hui sans objet » ; un **second** `PUT` sur un compte
    déjà converti compte (`routes/bank_accounts.rs:998`) et ferme le cycle contre un rattachement (`link_once` ne tient
    pas `companies`) ; manuel, ventilé et lot qui écrit tiennent `companies` (clé étrangère de l'écriture), sans cycle ;
    sans dommage (rejeu, puis refus au pré-vol) → D1 précisé.
  - Symptômes grepés dans la fiche (« prepare-release », « v0.24 », « inchangé », « chacun en CHF », « sans objet »,
    « T29a-1 », « lit aussi le texte ») : résidus traités ; Change Log P3 laissé tel quel (relevé daté).
  - **Exercés** : 1 (lignes relues : `reconciliation.rs` `:1092-1135`, `:1840-2080` (pré-vol, `accept_once`, bras
    `Db` `:2047-2056`), `:3430-3475`, `:5196-5300`, `:5440-5525`, `:5937`, `:5966`, `:5984`, `:6007-6060`,
    `:6590-6870`, `:7133-7145` ; `reconciliation_group.rs:827-900` ; `reconciliation_link.rs:297-330` et ses
    verrous ; `bank_imports.rs:66-86` ; `invoice_settlements_write.rs:200-210` ; `errors.rs` des deux crates ; i18n
    quatre locales ; `bank_accounts.rs` dépôt `:970-985`, `:1048-1265`, `:2370-2470`, route `:970-1004`) ; 2
    (dix-huit couples recomptés sur `lib.rs:1102-1204`, `:1496-1501` ; appelants frontend de `proposals`,
    `link-candidates`, `group-candidates` — `GroupSettlementModal` seulement depuis `ReconciliationProposals`, page
    générique sans paramètre d'URL de compte) ; 3 (rejugement après `accept_batch`, `link_in_tx`, `UPDATE` du
    manuel et du ventilé ; aucune lecture verrouillante du compte avant ; cycles avec un ou deux `PUT` ; rejeu d'un
    1213) ; 4 ; 5 ; 6 (témoins, ordre, mutations, T29a-1 et T-a45 étendu ; tests existants touchant un compte de
    prestataire et une route gardée : aucun hors `link-entry`) ; 7 (guide `:854`, `:866`, `:872`, `:948`, `:968`,
    `:1014`, `:1068`, `:1173`, `:1189`, `:1237`, `:1682` ; manuel `:3830`, `:3946`, `:3951`, `:3955`, `:3970`, `:4014`,
    `:4164` ; `README.md`, `website/` : rien) ; 8 (aucune migration, quatre modules, recette du relevé des codes
    `failed-proposal-label.test.ts`). **Non exercés** : aucune exécution (ni `cargo`, ni test, ni `EXPLAIN`, ni
    course) ; rendu PDF ; MariaDB ≥ 11.6 (#669) ; manuels DE/EN/IT ; specs Playwright (non relues).

- 2026-12-03 — **Validation P5 (ciblée, commit a6d7e7238)** : C/H/M/L = 0/0/0/1. Une lentille (chasseur de
  régressions), les hunks de P4 relus un à un contre le code ; aucune remédiation de P4 n'est fausse.
  - Affirmations neuves relues et exactes : `les_reverifications_verrouillent_en_partage`, doc et corps,
    `bank_accounts.rs:2454-2470` (boucle sur les deux constantes, `LOCK IN SHARE MODE` présent, ni `FOR UPDATE` ni
    `FOR SHARE`) ; renvoi de la doc de `RECHECK_OPEN_LOCKED_SQL` à T-a45 (`:1060`) ; boucle de T29a-1
    (`bank_accounts_repository.rs:2719-2739`, deux `?` remplacés dans l'ordre compte puis société, compatible avec la
    constante de D2) ; D1 : `PUT` qui compte au second passage (`routes/bank_accounts.rs:998`, `refuse_provider_change_in_use`
    sans objet au premier, `:986-988`), sentinelle `companies` prise par le `PUT` (`:1982`) et absente de
    `reconciliation.rs` (`link_once`, aucun `acquire_company_sentinel_lock`) ; marque de version : ni
    `scripts/prepare-release.sh` ni `textes_coherents.rs` ne lit de marque `depuis la v…` du guide (G6 ne lit que
    « Dans quelle version » et `v0.10.0`), le rappel écrit aux *Notes de version* ne promet donc aucun contrôle et dit
    de quoi faire à la main.
  - Cohérence : noms de test, de constante, mutations M12 à M14, compte en EUR, C-741-10 greppés dans la fiche et le
    registre : aucune contradiction (D10, AC9, AC10, tâches 1, 4 et 8).
  - L1 : la tâche 1 redisait « lié à un compte du plan » deux fois (résidu de P4 L3) → une fois, « du plan de sa
    devise ».
  - **Exercés** : 1, 2, 3 (lecture seule ; aucun script exécuté). **Non exercés** : toute exécution, rendu PDF,
    MariaDB ≥ 11.6 (#669), relecture complète de la fiche hors des éléments modifiés par a6d7e7238.

- 2026-12-03 — **Développement** (autonomie, `bmad-dev-story`) : tests d'abord, puis pré-vols, rejugements,
  documentation ; Status `review`. Choix C-741-12 à C-741-14 au registre. **Étape 0** (lignes citées relues au code de
  la branche) : constat conforme (`reconciliation.rs` `:1092-1120`, `:1845-1868`, `:5202-5218`, `:5662-5678`,
  `link_preflight` `:6612-6634`, `accept_once` `:1973-2075`, `link_once`, `conclude_locked_attempt`, mapper
  `:3454-3461`, `closed_account_failed` `:7133` ; `bank_imports.rs:70-85` ; `bank_accounts.rs:977-982`,
  `:1060-1274`, T-a45 `:2454-2470` ; T29a-1 `bank_accounts_repository.rs:2719-2739` ; `reconciliation_group.rs:831-866`),
  et la course de l'AC8 joue comme prévu : avant le rejugement, aucune des quatre routes ne bloque sur l'exclusif de la
  ligne du compte (rouge constaté : la requête commite pendant que `tenue` tient la ligne). **Écarts** :
  (1) le Constat et l'AC7 disaient que les tests existants des prestataires n'appellent que les routes restées ouvertes
  — faux pour `reconciliation_link_entry_e2e.rs` `s38_11c1_conversion_a_une_ecriture` (`:3829`), qui lisait
  `alreadyBooked` par `GET /reconciliation/proposals` sur un compte PayPal : rouge au gate ciblé (`cible-1`), le test
  constate désormais le `409` (le décompte de la page reste prouvé par la fonction du dépôt, juste au-dessus) ;
  (2) AC5 admettait un règlement posé en SQL sur le compte de prestataire : le montage le fait par la route avant de
  convertir le compte (C-741-14) ; (3) le cinquième cas d'AC8 (course mixte `rule` + `supplier_invoice`, D2) n'est pas
  écrit : angle mort assumé de la fiche, inchangé.

- 2026-12-03 — **Revue de code P1** (passe complète, trois lentilles en contexte frais, prompt
  `74-1-review-prompt-p1.md`, rapports `kesh-gate-logs/s741/741-review-p1-{B,E,A}.md`) : B 0/0/2/4, E 0/0/0/3,
  A 0/0/4/4 ; après fusion des doublons (B1 = A3, B2 = A1, B3 = A5, B4 = A7) : **C/H/M/L = 0/0/4/9**. Chaque prémisse
  relue au code avant remédiation (commit `5e8ad3373`).
  - M (B1, A3) : la table des refus de `POST …/link` (`docs/api-external.md`, « dans cet ordre ») plaçait le compte
    converti avant `SETTLEMENT_NOT_LINKABLE` et `OPTIMISTIC_LOCK_CONFLICT` ; or `link_once` ne rejuge qu'après un
    `link_in_tx` réussi (`if outcome.is_ok()`) → ligne déplacée en dernier, « jugé après un rattachement réussi ».
  - M (B2, A1) : aucun « ⚠️ Changement de contrat » au guide pour #1468, contre la décision du mainteneur → posé en tête
    du § *Compte de prestataire*, forme des précédents, marque provisoire *depuis la v0.24.0*.
  - M (A2) : l'en-tête de la fiche et les *Notes de version* disaient « lecture proposée, à confirmer » → la décision du
    mainteneur, avertissement de changement de contrat en tête.
  - M (A4) : M2, M3, M4 (pré-vols de `manual`, `split`, `POST …/link`) avaient été jouées dans la même passe que M8 à
    M10 ; seules, elles survivaient (le rejugement rend le même `409` sur une transaction en attente), et aucun test ne
    tenait l'ordre « prestataire avant déjà rapprochée » → AC3, AC4, AC5 étendus d'un cas d'ordre (transaction déjà
    rapprochée sur le compte de prestataire : `409 BANK_ACCOUNT_IS_PROVIDER` ; témoin `404
    RECONCILIATION_TRANSACTION_NOT_PENDING`) ; M2, M3, M4 rejouées **seules** (`mut-p1-M{2,3,4}.log`).
  - L corrigés dans la story : B3/A5 (« précède tout autre refus » : le `404` de la transaction et le `412` des routes
    `/transactions/{id}/…` le précèdent — phrase resserrée) ; B4/A7 (doc-comments « Ordre de validation » de
    `post_manual` et `post_split` : étape du compte clos puis du prestataire) ; B5 (témoin de la course d'acceptation :
    le même lot, compte rendu ordinaire, est accepté — `le_meme_lot_passe_sur_un_compte_ordinaire`) ; A6 (doc du test
    AC1 : « Tue M3 de D3 » faux → rouge au code d'avant, aucune mutation ne vise D3) ; A8 (Notes de version : l'angle
    mort restant, #1476) ; E1 (doc du helper : le rattachement rejoué est refusé par le rejugement, le pré-vol étant
    hors de la tentative rejouée ; même annotation en D1) ; **E3 (la course mixte, angle mort de D2, levé)** : test
    `ac8_une_course_mixte_defait_tout_le_lot` — lot `rule` puis `supplier_invoice` sur le témoin converti pendant
    l'acceptation, vu en attente sur la lecture `FOR UPDATE` de `pay_in_tx_as`
    (`BANK_SETTLEMENT_ACCOUNT_LOCK_MARKER`) ; `200`, les deux propositions en `failed[]` `BANK_ACCOUNT_IS_PROVIDER`,
    rien d'écrit, pas même la règle ; témoin : le même lot accepté ; tué par M7 seule (`mut-p1-M7.log`).
  - L non retenus : B6 (`s38_11c1_conversion_a_une_ecriture` ne lit plus `entryCount` par l'API sur un compte PayPal :
    la route `…/proposals` refuse désormais ce compte par construction ; le décompte reste prouvé par la fonction du
    dépôt, déjà écrit au Change Log du développement) ; E2 (le bras `NotFound` du rejugement sort en `404` global d'un
    lot, non en `500` : inatteignable — aucun `DELETE FROM bank_accounts` hors des tests —, et identique aux deux
    revérifications sœurs `recheck_open_locked_in_tx` / `recheck_open_unarchived_locked_in_tx` ; le changer seul
    romprait leur patron commun).
  - Hors périmètre, proposé en issue (rapport) : aucun neuf ; reste celui de D11 (libellé de `BANK_ACCOUNT_IS_PROVIDER`
    à l'écran).
  - Gates de la remédiation : `cargo fmt --check`, `clippy --workspace --all-targets -D warnings` verts
    (`clippy-p1.log`) ; nextest ciblé `binary(reconciliation_compte_prestataire_e2e)` : **12 exécutés, 12 verts**
    (`p1-cible.log`) ; mutations **isolées** (`mut-p1.sh`, une mutation par compilation, `git checkout -- crates` et
    `touch` après chacune, `git status` vide constaté) : **M2** tuée (AC3 rouge ; première assertion atteinte : le cas
    Wise en EUR rend `MULTI_CURRENCY_DISABLED` au lieu du `409`), **M3** tuée (AC4, cas d'ordre : `404 NOT_PENDING`),
    **M4** tuée (AC5, cas d'ordre : `404 NOT_PENDING`), **M7** tuée (course mixte : la règle **acceptée**, la
    proposition fournisseur seule refusée — le défaut même ; et la course d'acceptation) ; nextest complet (la
    remédiation touche un doc-comment de `kesh-db/src/repositories/bank_accounts.rs`) : noté à la passe suivante.

- 2026-12-03 — **Revue de code P2** (passe complète, une lentille couvrant les trois angles, contexte frais, prompt
  `74-1-review-prompt-p2.md`, rapport `kesh-gate-logs/s741/741-review-p2.md`) : **C/H/M/L = 0/0/1/3**. Remédiation au
  commit `ca3c927ab` (tests, guide, manuel ; aucun code de production).
  - M (P2-1) : le guide disait qu'un compte de prestataire **clos** rend `BANK_ACCOUNT_CLOSED` partout ; faux pour
    `GET /reconciliation/proposals`, ouverte sur un compte clos (`get_proposals` ne juge que « archivé » avant
    `refuse_provider_account`, `reconciliation.rs:1119-1126`, relu) : elle rend `409 BANK_ACCOUNT_IS_PROVIDER` → phrase
    du guide resserrée ; cas « clos » ajouté à AC1 (compte Stripe clos → `409 BANK_ACCOUNT_IS_PROVIDER`).
  - L corrigés : P2-2 (D2 annotée : la course mixte est levée ; décompte des tests du Dev Agent Record annoté : 13 à
    `5e8ad3373`) ; P2-3 (manuel, puce PayPal : le rejet, son annulation et les règles restent ouverts, comme le dit le
    guide).
  - L non retenu : P2-4 (M2 rougit d'abord sur le cas Wise en EUR, non sur le cas d'ordre neuf) — la mutation est tuée,
    le premier rouge est un refus légitime de la route sans pré-vol ; le cas d'ordre est le même que ceux d'AC4 et AC5,
    dont M3 et M4 rougissent bien sur lui. Déjà écrit au Change Log P1.
  - Gates : nextest **complet** du workspace au commit `5e8ad3373` (remédiation P1, doc-comment de
    `kesh-db/src/repositories/bank_accounts.rs`), profil `ci`, base remise à zéro, dev2 seul : **7315 exécutés, 7315
    verts, 20 ignorés** (`p1-full.log`, 1427 s) ; au commit `ca3c927ab` : `cargo fmt --check` vert, nextest ciblé
    `binary(reconciliation_compte_prestataire_e2e)` **12 exécutés, 12 verts** (`p2-cible.log`), `clippy --workspace
    --all-targets -D warnings` vert (`clippy-p2.log`).

- 2026-12-03 — **Revue de code P3** (passe **ciblée**, chasseur de régressions, sur la remédiation P2 `ca3c927ab` et la
  fiche, prompt `74-1-review-prompt-p3-ciblee.md`, rapport `kesh-gate-logs/s741/741-review-p3.md`) : **C/H/M/L =
  0/0/0/2**, aucune régression ; phrase du guide, cas neuf d'AC1 et phrase du manuel relus exacts contre le code.
  - L corrigé : P3-1 (trois annotations de la fiche sans date → datées du 2026-12-03).
  - L procédural : P3-2 (gate complet dû au dernier commit de code `ca3c927ab`) → joué, ci-dessous.
  - **Gates finaux au dernier commit de code `ca3c927ab`** (base remise à zéro, serveur dev2 seul, tête `912dcf8c3`, qui
    ne diffère de `ca3c927ab` que par la fiche et les prompts) : nextest du workspace, profil `ci` : **7315 exécutés,
    7315 verts, 20 ignorés** (`final-full.log`, 1378 s) ; frontend `check`, `lint-i18n-ownership`, `test:unit`
    (**6570 tests, 371 fichiers**), `build` : verts (`front-final/`) ; E2E partiel des 22 specs touchées
    (`e2e-specs.txt` : 18 `reconciliation*`, `paypal-import`, `stripe-import`, `wise-import`,
    `invoices-settlement-cancel`) : **82 verts, 0 échec** (`e2e-final/`) ; `cargo fmt --check` et `clippy -D warnings`
    verts (`clippy-p2.log`). Restent pour la fin de l'epic : `scripts/gate-ci.sh` et l'E2E complet.
  - **Tendance de la boucle** : P1 (complète, trois lentilles) 0/0/4/9 → P2 (complète) 0/0/1/3 → P3 (ciblée) 0/0/0/2.
    Boucle close sur une passe sans rien au-dessus de LOW ; le lot de LOW de la P3 (dates de la fiche) passe sous une
    passe ciblée P4.

- 2026-12-03 — **Revue de code P4** (passe **ciblée** sur le lot de LOW de la P3 — annotations datées, entrée P3, gates
  finaux —, prompt `74-1-review-prompt-p4-ciblee.md`, rapport `kesh-gate-logs/s741/741-review-p4.md`) : **C/H/M/L =
  0/0/0/2** ; chiffres des gates recomptés conformes dans leurs journaux, annotations sans réécriture.
  - L corrigé : P4-1 (l'entrée P3 attribuait `cargo fmt --check` à `clippy-p2.log`, qui ne porte que clippy) →
    `cargo fmt --check` rejoué et journalisé : vert (`fmt-final.log`, tête `a4e957fef`, code identique à `ca3c927ab`).
  - L sans objet pour la fiche : P4-2 (le rapport P3 comptait deux annotations sans date au lieu de trois ; la fiche
    les date toutes).
  - **Boucle close** : P1 0/0/4/9 → P2 0/0/1/3 → P3 (ciblée) 0/0/0/2 → P4 (ciblée, lot de LOW) 0/0/0/2. Les deux
    passes complètes en alternance de modèles, les ciblées sur un troisième. Story **done**.
  - Hors périmètre, à ouvrir par l'agent du mainteneur : le libellé à l'écran de `BANK_ACCOUNT_IS_PROVIDER` (D11).

## Dev Agent Record

### Agent Model Used

Agent de développement (autonomie, `bmad-dev-story`).

### Debug Log References

Journaux sous le répertoire des gates de la story (`kesh-gate-logs/s741/`) :

- `rouge-1.log`, `rouge-2.log` — les tests neufs au code d'avant (commit `52967788f`, aucun code de production
  touché) : 11 exécutés, **10 rouges**, `ac7_le_remede_reste_ouvert` vert. Les rouges sont le défaut : propositions
  servies (`200`) sur PayPal, Stripe, Wise ; le lot des six types **écrit cinq propositions** sur le compte PayPal
  (seule `supplier_invoice` refusée) ; manuel, éclatement, rattachement `200` ; `link-candidates` liste le règlement ;
  `group-candidates` `200` ; les quatre courses AC8 commitent pendant que la ligne du compte est tenue.
- `prevols.log` — pré-vols et helper, sans rejugement (tâche 6, avant la tâche 7) : 69 exécutés, 65 verts, **les quatre
  courses AC8 rouges** (« le rejugement n'a pas été vu en attente », la requête rend `200`) ; AC1 à AC7, le test du
  helper, T29a-1 et T-a45 étendus verts.
- `clippy-prevols.log`, `clippy-rejugement.log`, `clippy-final.log` — `cargo fmt --all -- --check` et `cargo clippy
  --workspace --all-targets -- -D warnings`, verts.
- `cible-1.log` — gate ciblé après les rejugements : `reconciliation_compte_prestataire_e2e`, `reconciliation_e2e`,
  `reconciliation_link_e2e`, `reconciliation_link_entry_e2e`, `reconciliation_manual_e2e`, `reconciliation_split_e2e`,
  `reconciliation_group_e2e`, `paypal_reconciliation_e2e`, `stripe_reconciliation_e2e`, `wise_reconciliation_e2e`,
  `bank_accounts_repository`, `bank_account_closed_inventory`, `bank_accounts_closed_e2e`, `audit_route_registry`,
  `rejeu_interblocage_e2e` et les tests unitaires de `kesh-db` : **1069 exécutés, 1068 verts, 1 rouge**
  (`s38_11c1_conversion_a_une_ecriture`, écart (1) du Change Log), 3 ignorés.
- `cible-2.log` — après l'adaptation de ce test (commit `5ff85834d`) : `reconciliation_link_entry_e2e`,
  `reconciliation_compte_prestataire_e2e`, `reconciliation_rules_e2e`, `dates_bornes_e2e` : **186 exécutés, 186
  verts**, 2 ignorés.
- `mut-A.log`, `mut-B.log`, `mut-C.log` — la recette des mutations (ci-dessous).

Gate complet du workspace, frontend et E2E : **non lancés ici** (lancés par l'orchestrateur après le développement).

### Completion Notes List

- **Pré-vols** (`routes/reconciliation.rs`, `reconciliation_group.rs`) : `GET /proposals` → `409` par
  `refuse_provider_account` après « archivé » ; `POST /accept` → `200`, chaque proposition reçue en `failed[]`
  `BANK_ACCOUNT_IS_PROVIDER` après « archivé » et « clos », sans lire les transactions ni prendre le verrou ;
  `POST /manual` et `/split` → `409` après « clos » ; `link_preflight` rend `LinkPreflight { ledger_account_id,
  currency, is_provider }` : `POST …/link` et `GET …/group-candidates` refusent (`refuse_provider`), `GET
  …/link-candidates` rend `candidates: []` avant la lecture de la transaction, `…/entry-candidates` et `…/link-entry`
  l'ignorent.
- **Rejugement** : `kesh_db::repositories::bank_accounts::recheck_not_provider_locked_in_tx` et
  `RECHECK_NOT_PROVIDER_LOCKED_SQL` (`SELECT provider … LOCK IN SHARE MODE`), aux quatre sites de D1 : fin de lot
  d'`accept_once` (le bras `ReconciliationError::Db(DbError::BankAccountIsProvider)` laisse tomber `tx_outer` et rend
  `failed[]` du sous-lot éligible, identifiants pris avant le `async move`), `post_manual_once` et `post_split_once`
  (après l'`UPDATE`, avant l'audit ; `409` par `conclude_locked_attempt`), `link_once` (après un `link_in_tx` réussi).
- **Constructeurs** (D2, AC11) : `provider_account_refusal` (seul site du littéral `error_code:
  "BANK_ACCOUNT_IS_PROVIDER"` dans `reconciliation.rs`) et `provider_account_failed` ; le bras du mapper fournisseur
  passe par le premier. Recette du relevé des codes (`grep -oE 'error_code: "[A-Z_]+"' … | sort -u`) rejouée sur
  `reconciliation.rs` au commit `52967788f` et à `HEAD` : **36 codes des deux côtés, ensembles identiques**
  (`BANK_ACCOUNT_CLOSED` compris).
- **AC11** : `ls crates/kesh-db/migrations/*.sql | wc -l` = **99** (inchangé) ; aucune clé i18n ; aucun littéral
  d'écriture neuf (l'inventaire `bank_account_closed_inventory` est resté vert dans `cible-1`).
- **Documentation** (AC10) : `docs/api-external.md` (§ frère *Compte de prestataire*, `:866`, `:872`, `:968`, `:1014`,
  `:1068`, table des refus de `…/link` — deux lignes —, `:1102`, PayPal, Wise, Stripe, table des codes), marque
  provisoire *(depuis la v0.24.0)* sur 12 sites (`grep -c "depuis la v0.24.0" docs/api-external.md`) ;
  `docs/manual/fr/user-manual.tex` (PayPal, Wise, Stripe, fenêtre de rattachement) — `.tex` seul, aucun PDF ni
  `latexmk` ; commentaires : `reconciliation_e2e.rs` (test `:10953`, corps inchangé), mapper, bras `Db` d'`accept_once`,
  `invoice_settlements_write.rs`, `reconciliation_link.rs`, `ensure_open_in_tx`, `DbError::BankAccountIsProvider`,
  `refuse_provider_account`, `link_preflight`, `get_link_candidates`, `post_link_transaction`, `get_group_candidates`,
  et les deux commentaires du frontend. Symptôme grepé (`angle mort|ne refuse pas` × `paypal|wise|stripe|prestataire|
  provider` sur le guide, le manuel, `crates`, `frontend/src` ; « six refus », « mêmes angles morts », « celui de
  `get_link_candidates` ») : ne restent que des angles morts sans rapport (#1534/#1539 de Stripe, règle PayPal) et
  l'angle mort neuf de #1476.
- **Tests ajoutés** (périmètre : `c02a70442`, fiche validée, → `HEAD` du développement, `4a43aa653` ; *annoté le
  2026-12-03, revue P2 : **13** à `5e8ad3373`, la course mixte de la revue P1 comprise*) : **12** — 11 `#[sqlx::test]` dans le fichier
  neuf `crates/kesh-api/tests/reconciliation_compte_prestataire_e2e.rs` (AC1 à AC7, quatre courses AC8) et 1 dans
  `crates/kesh-db/tests/bank_accounts_repository.rs` (`le_rejugement_refuse_un_compte_de_prestataire` ; 56 → 57) ;
  deux tests existants étendus (T29a-1 `les_reverifications_lisent_la_cle_primaire`, T-a45
  `les_reverifications_verrouillent_en_partage`) ; un test existant adapté (`s38_11c1_conversion_a_une_ecriture`).
- **Recette des mutations** (script hors dépôt, `kesh-gate-logs/s741/mutations.py`, worktree restauré par `git checkout
  -- crates` après chaque passe, `git status` vide constaté) — toutes **tuées** :
  - passe A (M1, M2, M3, M4, M6, M7, M8, M9, M10, M11, M12 ensemble, chacune visant un test distinct) : 12 exécutés,
    11 rouges — M1 → AC2 (le lot écrit), M2 → AC3 (`200`), M3 → AC4 (`200`), M4 → AC5 (`POST …/link` `200`), M6 → AC6
    (`200`), M7 à M10 → les quatre AC8 (rejugement non vu en attente), M11 → AC7 (`409` sur `entry-candidates`), M12 →
    T-a45 (« verrou partagé : … FOR UPDATE ») ; AC1, non visé, vert ;
  - passe B (M5, M13, M14 sur `group-candidates`) : 4 rouges — M5 → AC5 (le règlement listé), M13 → AC2 et AC3 (le
    refus du prestataire sort avant `BANK_ACCOUNT_CLOSED`), M14 → AC6 (`404 NOT_PENDING` au lieu du `409`) ;
  - passe C (M14 sur `link-candidates`) : 1 rouge — AC5 (`404 NOT_PENDING` au lieu de la liste vide).
- **Issue à ouvrir** (D11, C-741-11) : `BANK_ACCOUNT_IS_PROVIDER` n'a pas de libellé dans
  `frontend/src/lib/features/reconciliation/failed-proposal-label.ts` ; la page générique ne l'atteint que par une
  course (compte converti pendant l'acceptation) et montre alors le code brut.

### File List

- `crates/kesh-api/src/routes/reconciliation.rs` (modifié)
- `crates/kesh-api/src/routes/reconciliation_group.rs` (modifié)
- `crates/kesh-api/src/routes/bank_imports.rs` (modifié, doc-comment)
- `crates/kesh-api/tests/reconciliation_compte_prestataire_e2e.rs` (neuf)
- `crates/kesh-api/tests/reconciliation_e2e.rs` (modifié, doc-comment)
- `crates/kesh-api/tests/reconciliation_link_entry_e2e.rs` (modifié, un test adapté)
- `crates/kesh-db/src/repositories/bank_accounts.rs` (modifié)
- `crates/kesh-db/src/repositories/invoice_settlements_write.rs` (modifié, commentaire)
- `crates/kesh-db/src/repositories/reconciliation_link.rs` (modifié, doc-comment)
- `crates/kesh-db/src/errors.rs` (modifié, doc-comment)
- `crates/kesh-db/tests/bank_accounts_repository.rs` (modifié)
- `docs/api-external.md` (modifié)
- `docs/manual/fr/user-manual.tex` (modifié)
- `frontend/src/routes/(app)/reconciliation/+page.svelte` (modifié, commentaire)
- `frontend/src/routes/(app)/reconciliation/reconciliation-page.test.ts` (modifié, commentaire)
- `_bmad-output/implementation-artifacts/epic-74-choix-autonomes.md` (C-741-12 à C-741-14)
- `_bmad-output/implementation-artifacts/sprint-status.yaml` (ligne 74-1)
- `_bmad-output/implementation-artifacts/74-1-garde-compte-prestataire.md` (cette fiche)

### Gates de la story (orchestrateur, 2026-12-03, tête `f1df4cc8c`, dernier commit de code Rust `5ff85834d`)

- nextest du workspace, profil `ci`, base remise à zéro (serveur de dev seul, une place) : **7314 exécutés, 7314 verts, 20 ignorés** (1328 s).
  Un premier run, partagé avec un autre run sur le même serveur, a saturé son tmpfs ; il est écarté et ne compte pas.
- frontend : `check`, `lint-i18n-ownership`, `test:unit` (**6570 tests, 371 fichiers**), `build` : verts.
- E2E partiel des specs touchées (22 specs : 18 `reconciliation*`, `paypal-import`, `stripe-import`, `wise-import`,
  `invoices-settlement-cancel`) : **82 verts, 0 échec**.
- Restent pour la fin de l'epic : `scripts/gate-ci.sh` et l'E2E complet. Boucle de revue de code : en attente de
  l'accord du mainteneur.
