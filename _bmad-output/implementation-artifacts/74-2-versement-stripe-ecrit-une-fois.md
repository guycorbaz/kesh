# Story 74-2-versement-stripe-ecrit-une-fois : la réception d'un versement de prestataire n'est plus écrite une seconde fois (#1596)

Status: done

## Story

En tant que **comptable** qui encaisse des versements Stripe (ou des retraits PayPal, des virements Wise) sur son
compte bancaire,
je veux que **le serveur refuse de passer une seconde écriture pour la réception d'un versement dont l'écriture est
déjà passée par la revue du prestataire**,
afin qu'**une écriture passée reste la seule** : le versement ne doit jamais entrer deux fois au compte de la banque,
sur une simple confirmation.

- Issue : #1596 (`bug`, P3). **Epic 74** (`_bmad-output/planning-artifacts/epic-74-nos-defauts.md`), branche
  `story/74-2-versement-stripe-une-fois`, partie de `epic/74-nos-defauts` après la fusion de la 74-1 et de la 74-3
  (`f47be6645`).
- Comportement proposé par le responsable de l'epic, soumis au mainteneur (Q4 du fichier d'epic) : **le serveur
  refuse ou ignore le doublon ; une écriture passée reste immuable ; le contrôle de compte en fin de période est
  maintenu.** Cette fiche choisit **le refus** (D1).
- **Aucune migration.** Un **code d'erreur neuf** : `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (`409` sur les routes
  unitaires, `FailedProposal` dans un lot). Un **champ additif** : `alreadyBooked.providerPostedCount`.
- ⚠️ **Changement de contrat** (Notes de version) : `POST /reconciliation/manual`, `/split` et `/accept` refusent
  désormais une transaction que le contrat disait acceptée (« ne refusent rien de plus », `docs/api-external.md`,
  § *Déjà comptabilisée*).
- Correction jointe (même domaine, défaut laissé par la 74-1) : `BANK_ACCOUNT_IS_PROVIDER` reçoit un libellé dans
  `frontend/src/lib/features/reconciliation/failed-proposal-label.ts` (choix C-741-11 de la 74-1 : « issue demandée » ;
  traitée ici).
- Modules touchés (quatre, sous la borne de cinq) : **kesh-db** (`repositories/reconciliation_link.rs`, `errors.rs`),
  **kesh-api** (`routes/reconciliation.rs`, `errors.rs`), **frontend réconciliation** (et catalogues i18n de
  `kesh-i18n`), **documentation** (`docs/api-external.md`, `docs/manual/fr/user-manual.tex`).

## Constat au code (2026-12-03, `f47be6645`)

### Le scénario du défaut

1. La revue Stripe accepte le versement `po_…` : `accept_payout` (`crates/kesh-api/src/routes/stripe.rs:377`) écrit
   **une** écriture *E* (débit du compte du plan de la banque de versement, crédit du solde Stripe) et rapproche le
   **versement** de *E* — pas la réception de la banque.
2. La réception *R* de la banque arrive (import CAMT) : `pending`. Le geste prévu est *Rattacher à une écriture
   existante* (`POST …/transactions/{R}/link-entry`), qui lie *R* à *E* : *E* est alors rapprochée de ses deux côtés.
3. Ou bien *R* était rattachée et l'utilisateur **annule côté banque** (`…/{R}/cancel`) : la règle 34-11b ne retire que
   le lien de *R* (`transfer_other_side`, `reconciliation_link.rs:899`) ; *E* reste rapprochée du versement, *R*
   redevient `pending`.
4. Dans les deux cas, la page générique signale *R* (`alreadyBooked.matchedElsewhereCount ≥ 1`) et demande une
   **confirmation**, après quoi une règle, une écriture manuelle, un éclatement ou un règlement de facture écrivent une
   **seconde** écriture au débit de la banque : le versement est compté deux fois. Le serveur ne refuse rien
   (`routes/reconciliation.rs:124-125`, « le serveur ne refuse rien (AC-4) » ; `docs/api-external.md:920`).

La voie du prestataire, elle, refuse déjà l'inverse (`PROVIDER_TRANSACTION_ALREADY_POSTED`, #1538, #1539,
`provider_accept.rs:1277-1291`). C'est l'asymétrie que nomme #1596.

### Ce qui existe et se réutilise

- **`EntrySqlMode::MatchedElsewhere`** (`reconciliation_link.rs:646`) : les écritures candidates au rattachement de
  *t* (conditions 1 à 6 de la liste — même compte du grand livre, mouvement = `t.amount`, ni contre-passée ni
  contre-passation, hors règlement), **plus** `HAS_LINK`. La condition 4 (`linkable_side`, `:839`) n'admet qu'**un**
  lien, et **seulement** l'autre côté de *t* (`other_side_predicate`, `:791` : autre compte bancaire, montant opposé en
  même devise ou signe opposé en autre devise, hors écriture de règlement). Donc : *E* est rapprochée d'exactement une
  transaction, l'autre côté de *t*, et *t* **peut** s'y rattacher.
- `find_matched_elsewhere` (`:1099`), lu par le dialogue ; `count_already_booked_for_page` (`:1204`) et
  `page_entry_rows` (`:1334`), lus par `GET /reconciliation/proposals` (deux lectures par page), avec le test d'égalité
  `s34_4_ac8_la_lecture_par_page_egale_les_fonctions_du_dialogue`
  (`crates/kesh-api/tests/reconciliation_link_entry_e2e.rs:2450`).
- `bank_accounts.provider` (`varchar(16)`, `NULL` = compte ordinaire ; `chk_bank_accounts_provider`) distingue un compte
  de prestataire (PayPal, Wise, Stripe).
- **Le verrou nommé du compte** `reconcile:<base>:<société>:<compte>` (`kesh-reconciliation/src/mutex.rs`) : pris par
  `accept_once` (`reconciliation.rs:2014`), `post_manual_once` (`:5425`), `post_split_once` (`:5937`), les
  rattachements (`locked_link_attempt`, `:6926`) **et** l'acceptation d'un versement Stripe (`with_account_locks` sur
  le compte de versement réglé, `stripe.rs:361-375`, `prepare_accept(…, &destinations)`, `stripe.rs:534`). Il
  sérialise donc l'écriture d'un **versement Stripe** et les gestes génériques sur la banque de versement **réglée**.
  ⚠️ **Pas celle d'un retrait PayPal ni d'un virement Wise** : leurs lots ne verrouillent que les comptes de leurs
  transactions (`prepare_accept(…, &[])`, `paypal.rs:49`, `wise.rs:739` ; `extra_lock_accounts`,
  `provider_accept.rs:830-835`) — l'écriture qui débite la banque s'y passe sans le verrou du compte de la banque.
  Le verrou est rendu **avant** le commit (`mutex.rs:88-96`) : la fenêtre du commit est l'angle mort déjà écrit pour la
  règle des prestataires (`stripe.rs:361-375`).
- Les trois sites d'écriture relisent la transaction **sous le verrou** : `accept_one_*` par
  `find_strictly_pending_by_id_for_account` ou `find_pending_by_id_for_account`, `post_manual_once` (`:5434`, étape 5),
  `post_split_once` (`:5944`, étape 8). Tous les genres d'acceptation passent par **un** aiguillage, `accept_one`
  (`:2256`) : facture, facture fournisseur, éclatement, règle, groupe de factures clients ou fournisseur.
- La recette du relevé des codes est **manuelle** : l'en-tête de
  `frontend/src/lib/features/reconciliation/failed-proposal-label.test.ts` documente le relevé
  `grep -oE 'error_code: "[A-Z_]+"'` sur `reconciliation.rs` (et les littéraux de `reconciliation_group.rs`), mais le
  test ne l'exécute pas : sa table `EXPECTED_KEYS` est **écrite en dur** (« couvre les 48 codes relevés »,
  `failed-proposal-label.test.ts:119-120`). Un code neuf posé dans `failed[]` s'écrit donc **littéralement** sous
  cette forme (pour que le relevé le trouve), reçoit un libellé, **et** s'ajoute à la main à `EXPECTED_KEYS` — 48 → 50
  avec `BANK_ACCOUNT_IS_PROVIDER` et le code neuf, recompté par le relevé.
- `BANK_ACCOUNT_IS_PROVIDER` est posé dans `failed[]` par `provider_account_refusal` (`reconciliation.rs:7315`) depuis
  la 74-1, **sans libellé** dans `failed-proposal-label.ts` (repli : le code brut à l'écran).

## Décisions

- **D1 — Refuser, non ignorer.** Ignorer (succès, rien d'écrit) mentirait à l'appelant : `POST …/manual` et `/split`
  répondent par l'écriture créée (`journalEntryId`) ; il faudrait soit rendre *E* — donc rattacher *R* à *E* d'office,
  ce que la règle « un appariement automatique propose, il ne crée jamais » interdit —, soit rendre une réponse sans
  écriture que le contrat ne connaît pas. Dans un lot, un « ignoré » n'a pas de place (`accepted[]` porte l'écriture
  créée). Le refus est **explicite**, l'utilisateur garde le geste juste (le rattachement reste ouvert, D4), et il est
  symétrique de la voie du prestataire (`PROVIDER_TRANSACTION_ALREADY_POSTED`). **Compatibilité** : un code neuf dans
  `failed[]` d'un lot dont la forme ne change pas, et un `409` sur deux routes qui en rendent déjà
  (`BANK_ACCOUNT_CLOSED`, conflit de version) ; le corps des réponses réussies ne change pas. C'est la moins
  disruptive des deux voies. ⚠️ Une requête que le contrat documentait réussie échoue désormais : annoncé dans les
  Notes de version.

- **D2 — Le critère : l'écriture d'un versement de prestataire, rattachable à *t*.** *t* est refusée à l'écriture si
  **au moins une** écriture *E* satisfait les conditions de `MatchedElsewhere` (candidate au rattachement de *t* et
  rapprochée de son autre côté) **et** si la transaction rapprochée de *E* est sur un **compte de prestataire**
  (`bank_accounts.provider IS NOT NULL`). Nouveau mode `EntrySqlMode::PostedByProvider` = le texte de
  `MatchedElsewhere` + `AND EXISTS (SELECT 1 FROM bank_transactions bt JOIN bank_accounts ba ON ba.id =
  bt.bank_account_id AND ba.company_id = bt.company_id WHERE bt.matched_entry_id = e.id AND ba.provider IS NOT NULL)`
  (constante `PROVIDER_LINK`, sans paramètre). `linkable_side` garantissant que l'unique lien est l'autre côté, la
  sous-requête n'a pas à répéter `other_side_predicate`.
  - **Pourquoi `MatchedElsewhere` et non `PostedElsewhere`** : tout refus a **un remède qui marche** — *E* figure dans
    `…/entry-candidates` et `…/link-entry` l'accepte (même texte SQL, conditions 1 à 6). Une écriture déjà rapprochée
    d'une transaction du compte de *t* (*E* rapprochée de ses deux côtés, ou rattachée par erreur à une autre
    réception) ne fait **pas** refuser : *R* n'aurait aucun geste de rattachement possible.
  - **Pourquoi les seuls comptes de prestataire** : c'est l'asymétrie que nomme #1596 (la voie du prestataire refuse,
    la voie générique non). Pour un virement entre deux comptes ordinaires, aucun des deux côtés ne refuse aujourd'hui,
    et la décision de la 34-4 (confirmation) reste en vigueur : l'étendre est une question au mainteneur (Q1 de cette
    fiche), non tranchée ici.
  - **Sans fenêtre de dates** (comme `MatchedElsewhere`) : le faux positif — une recette sans rapport, de montant
    exactement égal à celui d'un versement dont la réception n'a jamais été rattachée — a un remède (passer l'écriture
    au journal, puis la rattacher : `…/link-entry` accepte une écriture non rapprochée), écrit au manuel. Refuser une
    fois de trop coûte moins qu'écrire un versement deux fois (même arbitrage que `first_naming_entry`,
    `provider_review.rs:1049-1054`).

- **D3 — Où refuser : sous le verrou du compte, à la relecture de la transaction, avant toute écriture.** Un helper
  unique, `kesh_db::repositories::reconciliation_link::refuse_if_posted_by_provider(conn, company_id,
  bank_account_id, t: &BankTransaction) -> Result<(), DbError>` : lit le compte du grand livre du compte bancaire
  (`SELECT journal_account_id FROM bank_accounts WHERE id = ? AND company_id = ?` ; absent ou `NULL` → `Ok(())`, la
  suite décide comme aujourd'hui), sa devise (`bank_ledger_currency`), puis `find_posted_by_provider` ; la première
  écriture (tri `days_apart, e.id`) → `Err(DbError::BankTransactionPostedByProvider { bank_transaction_id,
  journal_entry_id })`. Lectures ordinaires, **non verrouillantes** : le verrou nommé, tenu, sérialise ce geste avec
  l'acceptation d'un **versement Stripe** vers ce compte (non d'un retrait PayPal ni d'un virement Wise : angle mort
  (ii) ci-dessous) et avec le rattachement sur ce compte ; la vue de la transaction est prise après l'acquisition du
  verrou (le `GET_LOCK` et `DATABASE()` ne lisent aucune table, `mutex.rs:176-195` ; aucune lecture de table ne
  précède `with_account_lock` dans les trois transactions). Trois sites — le helper pour les deux routes unitaires, sa
  forme par lot pour l'acceptation :
  - `post_manual_once`, juste après la relecture de l'étape 5 (`:5434-5450`), avant l'exercice ;
  - `post_split_once`, juste après la relecture de l'étape 8 (`:5944-5951`) ;
  - le lot (`accept_batch`, sous le verrou, **avant la boucle**) : **une** lecture pour tout le lot,
    `find_posted_by_provider_for_lot(conn, company_id, bank_account_id, &transactions)` →
    `HashMap<bank_transaction_id, journal_entry_id>`, sur les transactions du lot relues sous le verrou
    (`reconciliation_repo::find_by_ids_for_account`, qui **ne filtre pas le statut** — le pré-vol de `post_accept`
    la lit « sans filtre de statut » —, puis filtre en Rust sur `status = Pending` : une transaction absente ou
    déjà rapprochée n'est pas dans la table, et l'aiguillage rend son refus habituel, `RECONCILIATION_ALREADY_RECONCILED`
    compris), par la lecture par page (`page_entry_rows`, colonne `provider_linked`, D5) :
    pour chaque *t*, la première écriture candidate, rapprochée et `provider_linked` dans l'ordre de `entry_sql`
    (jours d'écart à la date de paiement de *t*, puis identifiant — calculés en Rust comme le fait
    `posted_elsewhere_for_page`). Puis, dans `accept_one` (`:2256`), **avant l'aiguillage**, une recherche dans cette
    table : présente → `FailedProposal` `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`, `details: { "journalEntryId": <E>
    }`, par un constructeur unique `posted_by_provider_refusal(id, entry_id)` où le littéral est écrit `error_code:
    "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER"` (recette du relevé). Une `DbError` de la lecture du lot sort de
    `accept_batch` en `ReconciliationError` comme ses autres erreurs de lot (`500`, interblocage rejoué), non en
    `DATABASE_ERROR` par proposition : elle ne dépend d'aucune proposition (§ *Pattern batch*, exception « 500 »). Les
    six genres d'acceptation sont ainsi couverts, groupes compris, sans toucher `reconciliation_group.rs` ni
    `grouped_settlements.rs`. **Pourquoi une lecture par lot et non le helper par proposition** : chaque lecture de
    `entry_sql` agrège toutes les lignes du compte du grand livre (≈ 12 ms sur un historique de 20 000 écritures — la
    mesure de la 34-4, `reconciliation_link.rs`, en-tête de `count_already_booked_for_page` : 18,5 s pour 1 500
    lectures) ; un lot de 500 propositions (`MAX_IN_CLAUSE_IDS`) ajouterait ≈ 6 s **sous le verrou du compte**, au-delà
    de `LOCK_TIMEOUT_SECS = 5` (`reconciliation.rs:90`) qu'attendent l'import, le rattachement et les autres gestes
    sur ce compte (`409 RECONCILIATION_ACCOUNT_LOCKED`). **Équivalence** avec le helper : les propositions d'un lot
    n'écrivent que des écritures neuves, rapprochées de transactions **de ce compte** — aucune ne devient
    `provider_linked` ni ne retire *E* des candidates d'une autre transaction du lot ; lue une fois, la table vaut
    pour toute la boucle. Égalité table ↔ `find_posted_by_provider` testée (AC4).
  - **Écartées** : un pré-vol hors verrou (l'écriture d'un versement commitée entre lui et l'écriture passerait — c'est
    la course de l'AC7) ; la garde dans chaque `accept_one_*` (six sites au lieu d'un) ; une lecture verrouillante
    (`LOCK IN SHARE MODE` sur les transactions liées) — elle n'attendrait que des lignes existantes, l'écriture du
    versement en insère, et elle ajouterait un ordre de verrous neuf.
  - **Angles morts de concurrence** (inventaire complet en D8) : (i) **versement Stripe** — le verrou nommé est rendu
    avant le commit (le même angle mort que la règle des prestataires, `stripe.rs:361-375`) ; un geste générique qui
    l'acquiert dans cet intervalle ne voit pas encore le rapprochement du versement ; (ii) **retrait PayPal, virement
    Wise** — leur acceptation ne prend **pas** le verrou du compte de la banque (constat, `paypal.rs:49`,
    `wise.rs:739`) : un geste générique sur la réception, concurrent de l'acceptation, n'est sérialisé avec elle par
    rien, pendant tout le lot du prestataire ; la garde ne ferme que le cas **séquentiel** (acceptation commitée,
    geste générique ensuite), le seul de l'issue. Faire verrouiller par PayPal et Wise le compte de la contrepartie
    bancaire toucherait `provider_accept.rs` et ses règles, hors de cette fiche (Q3). (iii) L'**ordre inverse** (une
    écriture générique passée **avant** l'acceptation du versement) n'est pas vu par la revue d'un prestataire, qui ne lit que
    le compte du plan de **son** solde (`find_posted_elsewhere`, Stripe comme PayPal et Wise) : hors de cette fiche (Q2).

- **D4 — Ce qui reste ouvert.** `…/entry-candidates` et `…/link-entry` (le remède), `…/link` et `…/link-candidates`
  (rattacher à un règlement : n'écrivent rien), `POST /reconciliation/reject` (rejeter *R* n'écrit rien ; la
  confirmation de l'écran reste), `…/cancel`. La revue Stripe n'est pas touchée. Le **contrôle de compte en fin de
  période** (écart du solde Stripe, « versement sans réception » de la revue, `user-manual.tex:4010`) est **maintenu**
  tel quel : il continue de signaler un versement dont la réception n'est pas rattachée.

- **D5 — Le signal de la page : `alreadyBooked.providerPostedCount`.** Champ additif : parmi les écritures que compte
  `matchedElsewhereCount`, celles rapprochées d'une transaction d'un compte de prestataire
  (`providerPostedCount ≤ matchedElsewhereCount`), au plus 50. Calculé par `page_entry_rows` (une colonne de plus,
  `provider_linked`, même texte `PROVIDER_LINK`), **sans lecture de plus** ; `> 0` **si et seulement si** les gestes
  d'écriture sont refusés (même texte SQL que `find_posted_by_provider` ; égalité ajoutée au test `s34_4_ac8_…`). La
  route `GET …/proposals` ne change rien d'autre ; le commentaire « le serveur ne refuse rien (AC-4) »
  (`reconciliation.rs:124-125`) est corrigé.

- **D6 — L'écran : la confirmation devient un refus dit d'avance.** Sur une ligne où `providerPostedCount > 0` :
  - l'avertissement prend une forme propre (clé `reconciliation-labels-already-booked-provider`), à la place des formes
    (b′) et (c′) : « La réception de ce versement est déjà comptabilisée : l'écriture du versement, passée par la revue
    de son prestataire, est rapprochée de son côté prestataire. Kesh refuse d'en passer une seconde : rattachez cette
    transaction à cette écriture (« Rattacher à une écriture existante »). » ; au pluriel quand
    `providerPostedCount ≥ 2` (clé `reconciliation-labels-already-booked-provider-other`, `{ $count }` : « … { $count }
    écritures de versement … rattachez-la à celle de son versement … ») — deux clés `-one`/`-other` choisies en
    TypeScript, comme les formes existantes (pas de sélecteur Fluent, en-tête d'`already-booked.ts`) ; s'il reste des
    écritures non rapprochées (`k − m > 0`), la phrase (a) les précède comme aujourd'hui ; les écritures de virement
    entre comptes **ordinaires** (`m − providerPostedCount > 0`) ne sont pas nommées à part : la forme « versement » les
    couvre, le remède — *Rattacher à une écriture existante* — étant le même ;
  - *Écriture manuelle*, *Éclater* et *Régler plusieurs factures…* sont **désactivés** sur la ligne (attribut
    `disabled`, `title` = la même phrase) : le serveur les refuserait. Un bouton désactivé ne prend pas le focus : le
    `title` ne sert qu'à la souris ; la phrase reste lisible par tous dans l'avertissement sous la ligne
    (`aria-describedby` du bouton vers lui, s'il a un identifiant) ;
  - *Accepter* : la ligne ne figure plus dans la confirmation ; si elle est cochée, le serveur la rend dans `failed[]`
    avec le libellé du code neuf ; *Rejeter* garde sa confirmation. ⚠️ `selectedFlagged()`
    (`ReconciliationProposals.svelte:469-470`) sert **aujourd'hui** aux deux gestes (`:475` et `:483`) : il se dédouble
    (ou prend le geste en paramètre) — l'acceptation écarte `isPostedByProvider`, le rejet non ;
  - fonction `isPostedByProvider(p)` dans `already-booked.ts`, un seul critère pour les trois usages.

- **D7 — Libellés et messages.** Serveur : `error-reconciliation-already-posted-by-provider` (le message du `409`,
  `errors.rs`, quatre locales). Écran : `reconciliation-failed-already-posted-by-provider` et
  `reconciliation-failed-bank-account-is-provider` (libellés de `failed[]` ; la clé serveur
  `error-bank-account-is-provider`, `errors.rs:5354-5362`, n'est pas réutilisée — choix C37 : elle parle d'imports et
  de règlements de facture, non d'un lot de rapprochement), `reconciliation-labels-already-booked-provider` et
  `reconciliation-labels-already-booked-provider-other` (avertissement et `title`) — quatre locales chacune. Les
  compteurs d'en-tête de `failed-proposal-label.ts` (« N codes »), la table `EXPECTED_KEYS` de son test (48 → 50) et
  `sitesTotal` de `i18n-keys.test.ts` se **recomptent** depuis la source.

- **D8 — Ce que la garde ne ferme pas (inventaire des non-résolus).** Une réception est refusée **si et seulement si**
  D2 la reconnaît sous le verrou ; restent écrivables, chacune écrite au manuel (AC11) :
  1. **montant différent** de l'écriture du versement (frais bancaires prélevés à la réception, arrondi) : aucune
     candidate (condition 1) — AC6 (e) ;
  2. **autre devise** que le compte du grand livre, ou **montant nul** : `transaction_can_be_linked_to_entry` faux,
     helper `Ok(())` (comme `alreadyBooked: null`) ;
  3. **compte bancaire sans compte du grand livre** : helper `Ok(())` ; la route refuse déjà en
     `412 BANK_ACCOUNT_NOT_CONFIGURED` ;
  4. réception arrivée sur un **autre compte du grand livre** que celui que débite l'écriture du versement (compte de
     versement changé, compte relié ailleurs) : aucune candidate (même limite que #827) ;
  5. *E* **rapprochée de ses deux côtés**, le côté banque rattaché à tort à une **autre** réception : la vraie
     réception n'est pas refusée (D2 : elle n'aurait aucun geste de rattachement) ;
  6. *E* **contre-passée** : plus rien n'est passé, la réception s'écrit normalement — AC6 (d) ;
  7. **ordre inverse** (écriture générique avant l'acceptation du versement) : Q2 ;
  8. **concurrence** : fenêtre du commit (Stripe) et absence de verrou commun (PayPal, Wise) — D3, angles morts
     (i) et (ii), Q3 ;
  9. **virement entre deux comptes ordinaires** : confirmation de la 34-4 inchangée — Q1.
  Et, à l'inverse, un **faux positif** : une recette sans rapport, du montant exact d'un versement dont la réception
  n'est pas rattachée, est refusée (D2, « Sans fenêtre de dates ») ; son remède est écrit au manuel.

## Critères d'acceptation

- **AC1 — Le champ.** `GET /reconciliation/proposals` : `alreadyBooked` porte `providerPostedCount` (zéro compris)
  partout où il porte les trois autres ; `null` dans les mêmes cas qu'aujourd'hui. Sur le scénario du défaut :
  `providerPostedCount = 1`, `matchedElsewhereCount = 1`. Le test d'égalité page ↔ dialogue (`s34_4_ac8_…`) compare
  aussi `providerPostedCount` à la longueur de `find_posted_by_provider`, sur un historique où il vaut 0, 1 et plus.
- **AC2 — Écriture manuelle.** Sur *R* : `409`, `error.code = "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER"`,
  `error.details = { "bankTransactionId": R, "journalEntryId": E }`, message traduit ; aucune écriture, aucune trace
  `reconciliation.manual_matched`, *R* `pending`, sa `version` inchangée.
- **AC3 — Éclatement.** `POST /reconciliation/split` sur *R* : même refus, rien d'écrit.
- **AC4 — Lot.** `POST /reconciliation/accept` avec, dans le même lot, une proposition `rule` sur *R* et une
  proposition valide sur une autre transaction : `200`, la seconde dans `accepted[]`, *R* dans `failed[]` sous
  `{ bankTransactionId: R, errorCode: "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER", details: { journalEntryId: E } }` ;
  une seule écriture neuve. Les genres `split` et `invoice` (et un groupe de factures) sur *R* : même refus. Sonde de l'ordre des refus (D3, Notes) : une proposition `invoice` sur *R* d'une facture **introuvable** sort sous le code neuf, non sous `INVOICE_NOT_FOUND` — le test qui tue le déplacement de la recherche à l'intérieur des `accept_one_*`. La table
  du lot (`find_posted_by_provider_for_lot`) égale, pour chaque transaction, la première écriture de
  `find_posted_by_provider` (test d'égalité sur un historique à 0, 1 et 2 écritures de versement du même montant,
  dates différentes : la plus proche est nommée), et une transaction du lot sans écriture de versement n'y figure pas.
- **AC5 — Le remède.** Après le refus, `GET …/{R}/entry-candidates` liste *E* ; `POST …/{R}/link-entry` avec *E* :
  `200`, *R* `reconciled` sur *E* ; la page ne signale plus *R*.
- **AC6 — Ce qui n'est pas refusé (sondes positives).** Écriture manuelle acceptée (même statut qu'aujourd'hui)
  quand : (a) l'écriture de même montant est rapprochée de l'autre côté sur un compte **ordinaire** (virement entre deux
  comptes propres — décision 34-4 inchangée) ; (b) l'écriture est non rapprochée ; (c) *E* est rapprochée de ses deux
  côtés ; (d) *E* est contre-passée ; (e) la transaction du prestataire et la réception diffèrent de montant. Chaque cas
  vérifie `providerPostedCount = 0`.
- **AC7 — La course, sous le verrou.** Dans cet ordre, **imposé** : (1) une connexion du test prend le verrou nommé du
  compte de *R* (`GET_LOCK`, nom recopié d'`account_lock_name`, `mutex.rs:164-183`, fonction privée), *E* **non encore** rapprochée du
  versement ; (2) l'écriture manuelle sur *R* est lancée, et le test attend qu'elle **attende le verrou**
  (`attendre_une_requete_en_cours`, motif `GET_LOCK`) — son pré-vol a donc lu un état sans rapprochement ; (3) **sur la
  même connexion**, par SQL (`UPDATE bank_transactions SET status = 'reconciled', matched_entry_id = …, version = version + 1`
  sur la transaction du prestataire ; une route HTTP prendrait une autre connexion), le test rapproche le versement
  de *E* et commite, **dans les `LOCK_TIMEOUT_SECS = 5`** que la requête attend le verrou (sinon `409
  RECONCILIATION_ACCOUNT_LOCKED`, non le refus attendu) ; (4) puis rend le verrou. L'écriture manuelle est
  **refusée** `409`, rien d'écrit. Sonde : sans l'étape (3), la même séquence écrit. Mutation à tuer : le helper
  déplacé au pré-vol (hors verrou) fait passer l'écriture — elle n'est tuée **que** si l'étape (2) précède l'étape
  (3) : un test qui rapprocherait avant de lancer la requête serait vert sous la mutation. Même course pour
  `POST /reconciliation/accept` (une proposition `rule` sur *R*, refus dans `failed[]`) : mutation à tuer, la table
  du lot lue au pré-vol de `post_accept`.
- **AC8 — Le scénario de l'issue, de bout en bout (Stripe).** Dans `stripe_reconciliation_e2e.rs` : versement accepté
  par la revue, réception rattachée, annulation côté banque, puis écriture manuelle sur la réception → `409`, rien
  d'écrit ; rattachement → `200`. Et le cas « réception jamais rattachée » (versement accepté, réception importée
  ensuite) → même refus.
- **AC9 — PayPal.** Un retrait PayPal (compte `provider = 'paypal'`) dont l'écriture est rapprochée du côté PayPal :
  la réception de la banque est refusée de même (la règle est commune aux prestataires).
- **AC10 — Écran.** Vitest : forme « versement » de l'avertissement (seule, au pluriel pour `providerPostedCount ≥
  2`, et précédée de la phrase (a)) ; `isPostedByProvider` ; boutons désactivés avec `title` ; *Accepter* sans
  confirmation pour une ligne seulement « versement » ; *Rejeter* avec confirmation pour la même ligne (sonde : le
  dédoublement de `selectedFlagged` n'a pas retiré la confirmation du rejet) ; libellés de `failed[]` pour les deux
  codes, ajoutés à `EXPECTED_KEYS` (48 → 50, recompté par le relevé). Les clés dans les quatre locales ;
  `npm run lint-i18n-ownership` vert ; compteurs recomptés.
- **AC11 — Documentation.** `docs/api-external.md` : § *Déjà comptabilisée* (champ, refus — « ne refusent rien de
  plus » retiré), § des routes `manual` et `split` (le `409`), tableau des codes
  (`RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` : `409` sur `manual` et `split`, `200 failed[]` sur `accept`), mention
  « depuis » de la release de l'epic. Manuel FR (`docs/manual/fr/user-manual.tex`) : § *Une transaction qui semble
  déjà comptabilisée* (forme « versement », boutons désactivés, « Kesh ne refuse rien » corrigé pour ce cas, remède du
  faux positif, et les limites de D8), § Stripe *Annuler* (la réception détachée ne s'écrit pas une seconde fois),
  l'écart Stripe *Versement sans réception* (`user-manual.tex:4010` : la ligne de la banque est **refusée** à
  l'écriture, non seulement signalée) et § PayPal *Annuler* (`:3946`, même règle pour la réception d'un retrait dont
  le côté banque est annulé). `docs/api-external.md`, § Stripe : la phrase « La **réception** d'un versement … se
  rattache … par `…/link-entry` » dit aussi que la réconciliation générique refuse de l'écrire. Aucun PDF commité.
- **AC12 — Commentaires** devenus faux corrigés : `reconciliation.rs:124-125`, en-tête de `already-booked.ts`
  (« Rien n'est refusé »), `reconciliation.types.ts`, l'en-tête de `ReconciliationProposals.svelte` (`:48`, « Rien
  n'est refusé : *Continuer quand même* reprend le geste tel quel ») et celui d'`AlreadyBookedConfirmDialog.svelte`
  (`:15-16`, « Aucun refus : le serveur accepte le geste confirmé comme avant »).
- **AC13 — E2E Playwright.** Le seul test qui voit `providerPostedCount` traverser jusqu'à l'écran : dans
  `frontend/tests/e2e/reconciliation-already-booked.spec.ts` (ou une spec voisine), montage par l'API seule sur le
  patron de `paypal-import.spec.ts:385-430` (compte PayPal et compte de banque, retrait PayPal importé et accepté par la revue PayPal, son écriture rapprochée
  du côté PayPal, réception de la banque saisie par un relevé à la main, `POST /bank-imports/manual`) : la ligne de la réception
  porte l'avertissement « versement », *Écriture manuelle* et *Éclater* sont désactivés, *Rattacher à une écriture
  existante* rattache la ligne, qui disparaît. Sonde : une réception d'un autre montant n'a ni l'avertissement ni les
  boutons désactivés.

## Tâches

1. **Tests rouges d'abord** : nouveau fichier `crates/kesh-api/tests/reconciliation_versement_deja_passe_e2e.rs`
   (montage forgé : compte de prestataire `stripe` ou `paypal` par SQL, écriture *E* par `POST /journal-entries`,
   versement et réception par `bank_imports::create_with_transactions`, rapprochement du versement par `…/link-entry`
   — ouvert aux comptes de prestataire) pour AC1 à AC7 et AC9 ; deux tests dans `stripe_reconciliation_e2e.rs` (AC8) ;
   extension de `s34_4_ac8_…` (AC1) ; le test Playwright de l'AC13. Constater qu'ils rougissent.
2. **kesh-db** : `PROVIDER_LINK`, `EntrySqlMode::PostedByProvider`, `find_posted_by_provider`,
   `refuse_if_posted_by_provider`, `find_posted_by_provider_for_lot` (D3, AC4), colonne `provider_linked` de
   `page_entry_rows` (et du tuple que lit aussi `posted_elsewhere_for_page`), `provider_posted_count` dans
   `AlreadyBookedCounts` ; `DbError::BankTransactionPostedByProvider { bank_transaction_id, journal_entry_id }` et son
   `error_code()` ; test unitaire du texte SQL (`PostedByProvider` = `MatchedElsewhere` + `PROVIDER_LINK`, sur le
   patron de `the_matched_elsewhere_query_is_the_list_query_plus_the_link`).
3. **kesh-api** : les trois sites (D3) ; `posted_by_provider_refusal` ; mapping `409` dans `errors.rs` ; champ de
   `AlreadyBooked` ; commentaires (AC12) ; catalogues serveur.
4. **Frontend** : `reconciliation.types.ts`, `already-booked.ts`, `ReconciliationProposals.svelte`,
   `failed-proposal-label.ts` (et leurs tests) ; catalogues i18n ; recompte de `sitesTotal`.
5. **Documentation** (AC11).
6. **Gates** : ciblés pendant le travail ; au dernier commit de code : nextest du workspace (base remise à zéro),
   frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel `stripe*`, `reconciliation*`,
   `wise-import`, `paypal-import`.

## Notes de développement

- **À préserver** : l'ordre des refus existants dans chaque route (archivé → clos → prestataire du compte → … ; le
  refus neuf vient après la relecture de la transaction, donc après tous les pré-vols). ⚠️ Dans un lot, il vient en
  revanche **avant** les refus propres à chaque genre (`accept_one_*` : facture introuvable, règle qui ne reconnaît
  plus, version…) : une proposition sur *R* qui aurait été refusée pour une autre raison sort désormais sous le code
  neuf — voulu (le remède est le même rattachement), écrit au § *Déjà comptabilisée* de `docs/api-external.md` ; le
  rejugement de la 74-1
  (`recheck_not_provider_locked_in_tx`), dernière acquisition de verrou, intouché ; le comportement 34-4 pour les
  virements entre comptes ordinaires (tests `s34_4_*`, `s34_11b_*` verts sans modification d'assertion, **sauf** les trois égalités exactes sur l'objet
  `alreadyBooked` de `reconciliation_link_entry_e2e.rs` (`:2203`, `:2269`, `:3004`, `json!({ "settlementCount": …,
  "entryCount": …, "matchedElsewhereCount": … })`), qui reçoivent `"providerPostedCount": 0`). Côté écran, le champ est
  **obligatoire** dans `AlreadyBooked` (`reconciliation.types.ts`) : les deux gabarits de
  `ReconciliationProposals.test.ts` (`:1663`, `:2050`) en reçoivent un, faute de quoi `npm run check` rougit.
- **`accept_batch`** fait **une** relecture des transactions du lot et **une** lecture par page (D3), sous le verrou,
  avant la boucle ; `accept_one` reçoit la table et n'y fait qu'une recherche. Rien n'y **verrouille** (pas de
  `FOR UPDATE`) : les `accept_one_*` prennent ensuite leurs propres verrous dans leur ordre actuel. Pas de lecture
  d'`entry_sql` par proposition : ≈ 6 s sous le verrou pour un lot de 500 (D3).
- **Le nom du verrou** pour le test de course : `account_lock_name` (`kesh-reconciliation/src/mutex.rs:164-183`) est
  **privée** (et lit `DATABASE()` sur la connexion) : la recopier dans le test — `reconcile:{DATABASE()}:{société}:
  {compte}` —, avec un commentaire qui pointe la source.
- **Pas de migration, pas de PDF, pas de ligne au `CHANGELOG.md`** (règles des fichiers communs de l'epic).
- **Gates sur un seul serveur de base de dev** (le serveur dédié à cette story), cible cargo propre au worktree,
  `scripts/mem-guard.sh`, rien de lourd sous 6 Go de mémoire disponible.

## Notes de version

- ⚠️ **API — changement de contrat** : `POST /api/v1/reconciliation/manual` et `/split` rendent
  `409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (`details: { bankTransactionId, journalEntryId }`), et
  `POST /reconciliation/accept` pose ce code dans `failed[]` (`details: { journalEntryId }`), pour une transaction
  bancaire dont la réception est déjà comptabilisée par l'écriture d'un versement de prestataire (Stripe, PayPal, Wise)
  rapprochée de son côté prestataire. Ces requêtes réussissaient jusqu'ici, après la seule confirmation de l'écran. Le
  remède est le rattachement (`…/link-entry`). (#1596)
- API, ajout : `alreadyBooked.providerPostedCount` dans `GET /reconciliation/proposals`.
- Réconciliation : la réception d'un versement Stripe (ou d'un retrait PayPal, d'un virement Wise) déjà écrit n'est plus
  écrite une seconde fois ; *Écriture manuelle*, *Éclater* et *Régler plusieurs factures…* sont désactivés sur sa
  ligne, qui dit de la rattacher. (#1596)
- Réconciliation : le refus « compte de prestataire » d'un lot s'affiche en clair, et non plus par son code.

## Questions au mainteneur

- **Q1** — Étendre le refus au second côté d'un **virement entre deux comptes ordinaires** (aujourd'hui : confirmation,
  décision de la 34-4) ? La fiche ne le fait pas (D2).
- **Q2** — L'ordre inverse : une écriture générique passée sur la réception **avant** l'acceptation du versement n'est
  pas vue par la revue d'un prestataire — Stripe, PayPal ou Wise, chacune ne lit que le compte du plan de son solde (D3). Issue à ouvrir ?
- **Q3** — La concurrence PayPal et Wise : leur acceptation ne prend pas le verrou du compte de la banque qu'elle
  débite (`paypal.rs:49`, `wise.rs:739`, `prepare_accept(…, &[])`) ; un geste générique concurrent sur la réception
  n'est sérialisé avec elle par rien (D3, angle mort (ii)). Issue à ouvrir (verrouiller la contrepartie bancaire,
  comme Stripe le fait pour son compte de versement) ?

## Dev Agent Record

### Agent Model Used

Développement en autonomie, deux agents : serveur (kesh-db, kesh-api, tests Rust) ; écran, catalogues et
documentation (D5 côté écran, D6, D7, AC10 à AC13).

### Completion Notes List

- **Serveur** : `EntrySqlMode::PostedByProvider` et `PROVIDER_LINK` ; `find_posted_by_provider`,
  `refuse_if_posted_by_provider`, `find_posted_by_provider_for_lot` ; colonne `provider_linked` de `page_entry_rows` et
  `provider_posted_count` ; `DbError::BankTransactionPostedByProvider` → `409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`
  (repli fr-CH égal au catalogue). Sites : `post_manual_once` et `post_split_once` après la relecture sous verrou ;
  `accept_batch` lit la table du lot sous le verrou avant la boucle (transactions relues, filtrées `pending`), et la
  recherche précède l'aiguillage `accept_one` (constructeur `posted_by_provider_refusal`).
- **Tests Rust** : `crates/kesh-api/tests/reconciliation_versement_deja_passe_e2e.rs` (7 tests : AC1-AC3-AC5, AC4 avec
  la sonde de l'ordre, AC6 (a) à (e), AC7 manuel et lot, AC9, égalité page = dialogue = lot) ; deux tests AC8 dans
  `stripe_reconciliation_e2e.rs` ; test unitaire du texte SQL ; trois égalités exactes de
  `reconciliation_link_entry_e2e.rs` reçoivent `providerPostedCount: 0`. L'égalité de l'AC1 est tenue par le test neuf
  (`ac1_ac4_la_page_le_lot_et_le_dialogue_disent_la_meme_chose`, historique à 2, 1, 0 et 0 écritures), et non par une
  extension de `s34_4_ac8_…`.
- ⚠️ **Ordre** : les tests Rust ont été écrits après le code serveur, non avant ; leur pouvoir de détection a été établi
  par mutations, sur le fichier neuf (journaux `kesh-gate-logs/s742/mut-*.log`) : **A** garde de l'écriture manuelle
  retirée → 3 échecs (AC1-3-5, AC7 manuel, AC9) ; **B** table du lot ignorée → 3 échecs (AC4, AC7 lot, AC9) ; **D**
  `PROVIDER_LINK` retiré → 2 échecs (égalités, AC6 (a)). Mutation « garde au pré-vol » non jouée : la course de l'AC7 la
  tue par construction (requête vue en attente du `GET_LOCK` avant le rapprochement ; sonde sans rapprochement verte).
  Les tests Vitest et Playwright ont été écrits d'abord (phase rouge constatée : 22 échecs).
- **Écran** : `isPostedByProvider`, formes `-provider` et `-provider-other`, boutons *Écriture manuelle*, *Éclater* et
  *Régler plusieurs factures…* désactivés (`title`, `aria-describedby` vers l'avertissement ; les `request*` sortent aussi
  d'office — sous jsdom, un clic sur un bouton désactivé atteignait le gestionnaire délégué) ; `selectedFlagged(forAccept)`.
  Libellés de `failed[]` pour `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` et `BANK_ACCOUNT_IS_PROVIDER` ; `EXPECTED_KEYS`
  48 → 50 ; `CLES` 13 → 15 ; cinq clés dans les quatre locales ; `sitesTotal` 4116 → 4120, lu sur la garde.
  E2E neuf : `frontend/tests/e2e/reconciliation-already-booked-provider.spec.ts` (retrait PayPal importé et accepté par la
  revue, réception saisie à la main).
- **Documentation** : `docs/api-external.md` et `docs/manual/fr/user-manual.tex` (§ déjà comptabilisée, limites de D8,
  *Versement sans réception*, § *Annuler* Stripe et PayPal). La release est écrite « depuis la release de l'Epic 74 » :
  à remplacer par le numéro au tag. Aucun PDF, aucune ligne au `CHANGELOG.md`.
- **Relevé des codes** : `grep -ohE 'error_code: "[A-Z_]+"'` sur `reconciliation.rs` et `reconciliation_group.rs` rend
  39 littéraux distincts.
- **Gates, au dernier commit de code** (`0ce23d758`, base `kesh_s742_gate` remise à zéro, serveur de dev dédié) :
  `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert ; nextest du workspace, profil
  `ci` : **7330 passés, 20 ignorés** (`full-nextest.log`) ; frontend : `check`, `lint-i18n-ownership`, `test:unit`
  (**371 fichiers, 6598 tests**), `build` verts (`front-full/`) ; E2E partiel (23 specs : `stripe*`,
  `reconciliation*`, `wise-import`, `paypal-import`) : **83 passés, 1 échec, 1 ignoré** (`e2e-partiel/`) — l'échec,
  `reconciliation-group.spec.ts:641`, est une redirection vers `/login` à la connexion (`toHaveURL`), sans rapport avec la
  story ; la spec rejouée seule : **16/16** (`e2e-rejeu-groupe/`). La spec neuve de l'AC13 passe.
- **Recette visuelle** : la spec de l'AC13 prend deux captures (`e742-ligne-versement`, `e742-rattachement`), hors dépôt.

### File List

- `crates/kesh-db/src/repositories/reconciliation_link.rs`, `crates/kesh-db/src/errors.rs`
- `crates/kesh-api/src/routes/reconciliation.rs`, `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/tests/reconciliation_versement_deja_passe_e2e.rs` (neuf), `stripe_reconciliation_e2e.rs`,
  `reconciliation_link_entry_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,en-CH,it-CH}/messages.ftl`
- `frontend/src/lib/features/reconciliation/` : `reconciliation.types.ts`, `already-booked.ts`,
  `ReconciliationProposals.svelte`, `failed-proposal-label.ts`, `AlreadyBookedConfirmDialog.svelte` et les tests
  `already-booked.test.ts`, `already-booked-i18n.test.ts`, `failed-proposal-label.test.ts`,
  `ReconciliationProposals.test.ts` ; `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/reconciliation-already-booked-provider.spec.ts` (neuf)
- `docs/api-external.md`, `docs/manual/fr/user-manual.tex`

## Change Log

- 2026-12-03 — Fiche créée (autonomie) depuis le fichier d'epic, le découpage et le code de `f47be6645`.
- 2026-12-03 — **Validation P1 : C/H/M/L = 0/0/5/6.** Remédiations appliquées à la fiche seule.
  - **M1** (AC7) : la séquence de la course laissait lancer l'écriture manuelle **après** le commit du rapprochement ;
    le pré-vol de la mutation (helper hors verrou) aurait alors vu le rapprochement et refusé — test vert sous la
    mutation. Ordre imposé : verrou pris, requête en attente du `GET_LOCK`, **puis** rapprochement et commit sur la
    même connexion, puis verrou rendu ; même course pour le lot.
  - **M2** (D3, constat) : « le verrou sérialise l'écriture du versement » ne vaut que pour Stripe
    (`prepare_accept(…, &destinations)`, `stripe.rs:534`) ; PayPal et Wise ne verrouillent pas le compte de la banque
    (`prepare_accept(…, &[])`, `paypal.rs:49`, `wise.rs:739`). Angle mort (ii) écrit, Q3 ajoutée.
  - **M3** (D3) : le helper par proposition lisait `entry_sql` (agrégat de toutes les lignes du grand livre, ≈ 12 ms
    par lecture d'après la mesure de la 34-4) sous le verrou, jusqu'à 500 fois par lot — ≈ 6 s, au-delà de
    `LOCK_TIMEOUT_SECS = 5` (`reconciliation.rs:90`) ; « coût négligeable » sans fondement. Remplacé, pour le lot, par
    une lecture par page sous le verrou avant la boucle (`find_posted_by_provider_for_lot`), son équivalence motivée et
    son égalité au helper testée (AC4) ; l'erreur de cette lecture sort en erreur de lot.
  - **M4** (D8, neuf) : aucun inventaire des sites non résolus (règle « Inventorier les sites NON RÉSOLUS ») ;
    neuf cas et le faux positif inventoriés, renvoyés au manuel (AC11).
  - **M5** (AC13, neuf) : aucun test ne voyait `providerPostedCount` traverser jusqu'à l'écran (Vitest sur des
    objets forgés) ; test Playwright ajouté, montage sur le patron de `paypal-import.spec.ts:385-430` (qui ne dit que la fin du montage : compte PayPal par `POST /bank-accounts`, import du CSV par `POST /api/v1/paypal-imports` — multipart, fixture de `crates/kesh-import/tests/fixtures/` —, acceptation par `POST /api/v1/paypal/accept` ; la spec existante est **sérielle** et passe la société en multi-devises : la nouvelle spec monte sa propre société ; pour les tests Rust de l'AC9, le montage de `paypal_reconciliation_e2e.rs`).
  - **L1** : renvois de lignes décalés (`stripe.rs:376` → 377, `:645` → 646, `:787` → 791, `:1093` → 1099,
    `provider_accept.rs:1276-1290` → 1277-1291, `stripe.rs:362-367` → 361-375, `mutex.rs:170-185` → 164-183).
  - **L2** (AC12) : deux commentaires « rien n'est refusé » omis — `ReconciliationProposals.svelte:48`,
    `AlreadyBookedConfirmDialog.svelte:15-16`.
  - **L3** (D6, D7) : l'avertissement « versement » était au singulier pour `providerPostedCount ≥ 2` ; clé
    `-provider-other` ajoutée (patron `-one`/`-other` d'`already-booked.ts`).
  - **L4** (D6) : `selectedFlagged()` sert à l'acceptation **et** au rejet (`ReconciliationProposals.svelte:469-483`) :
    son dédoublement est écrit, avec sa sonde (AC10) ; `title` d'un bouton désactivé inaccessible au clavier, la phrase
    reste dans l'avertissement.
  - **L5** (constat, D7, AC10) : la recette du relevé des codes est manuelle — `EXPECTED_KEYS` est écrite en dur
    (48, `failed-proposal-label.test.ts:119-120`) et passe à 50 ; `account_lock_name` est privée ; la clé serveur
    `error-bank-account-is-provider` n'est pas réutilisée (motif écrit).
  - **L6** (AC11, notes) : sites de documentation ajoutés (`user-manual.tex:4010` *Versement sans réception*, § PayPal
    *Annuler* `:3946`, § Stripe de `api-external.md`) ; dans un lot, le refus neuf précède désormais les refus propres
    à chaque genre — écrit comme voulu.
  - **Axes exercés** : 1 (constat, lignes relues : `reconciliation_link.rs` 635-1420, `stripe.rs` 343-500,
    `provider_accept.rs` 820-1000 et 1244-1293, `mutex.rs` 75-230, `reconciliation.rs` 100-140, 1992-2400, 5300-5470,
    5930-5965, 6075-6150, 7305-7320) ; 2 (critère, faux positifs et négatifs, remède `link_entry_in_tx`) ; 3 (sites
    d'écriture : tous les `matched_entry_id = ?` de `kesh-api` et `kesh-db` relevés — `accept_one_*`, groupes par
    `accept_one` seul, `bank_statements_manual.rs` n'écrit pas d'écriture, rattachements sans écriture) ; 4 (verrous,
    vue REPEATABLE READ, course) ; 5 (pattern batch, rejugement de la 74-1 qui rend tout le sous-lot éligible en
    `failed[]`) ; 6 (refus contre ignorer, statut `409`, mapping `AppError::Database` de `conclude_locked_attempt`) ;
    7 (`already-booked.ts`, `ReconciliationProposals.svelte`, `failed-proposal-label.ts` et son test,
    `AlreadyBookedConfirmDialog.svelte`) ; 8 (tests et mutations) ; 9 (`api-external.md` 846-1020 et § Stripe,
    `user-manual.tex` 3946, 4010-4015, 4126-4136) ; 10 (règles : migration, CHANGELOG, PDF, modules).
  - **Axes non exercés** : la traduction des quatre locales (aucune clé n'existe encore) ; la mesure réelle du coût
    d'une lecture `entry_sql` (déduite de la mesure de la 34-4, non rejouée) ; l'issue #1596 elle-même (lue au fichier
    d'epic, non sur GitHub) ; le compte exact de `sitesTotal` après ajout (à recompter au développement).
- 2026-12-03 — **Validation P2 : C/H/M/L = 0/0/0/8.** Les cinq remédiations de la P1 relues au code : justes, aucun
  défaut neuf au-dessus de LOW. Remédiations appliquées à la fiche seule.
  - **Remédiations P1 vérifiées** : lecture par page du lot (`page_entry_rows`, une requête, sans `LIMIT`, tri par jours
    d'écart puis identifiant recalculé en Rust comme `posted_elsewhere_for_page` ; `accept_once` ouvre sa transaction
    puis prend le verrou avant `accept_batch`, qui lit avant la boucle ; équivalence avec le helper : aucune
    proposition n'écrit qu'une écriture neuve rapprochée d'une transaction du compte) ; séquence de la course (aucune
    lecture de table avant `with_account_lock` dans `accept_once`, `post_manual_once`, `post_split_once` ; l'étape 5 est
    une lecture simple, la vue est donc prise sous verrou ; `BEGIN` ne crée pas de vue ; aucun niveau d'isolation
    réglé hors `backup.rs`) ; angle mort PayPal et Wise (`prepare_accept(…, &[])`, `paypal.rs:49`, `wise.rs:739`, les
    comptes verrouillés étant ceux des transactions du lot) ; inventaire D8 ; test Playwright (`POST
    /bank-imports/manual`, `POST /paypal-imports` et `/paypal/accept` existent, `lib.rs`).
  - **L1** (D3) : `find_by_ids_for_account` **ne filtre pas le statut** (`kesh-db/src/repositories/reconciliation.rs:1143`
    et son pré-vol « sans filtre de statut ») : la fiche disait « `pending` seules ». Filtre `status = Pending` en
    Rust écrit ; sans lui, une transaction rapprochée entre le pré-vol et le verrou aurait perdu son refus
    `RECONCILIATION_ALREADY_RECONCILED` au profit du code neuf.
  - **L2** (AC4) : l'ordre « refus neuf avant les refus propres à chaque genre » (Notes) n'avait aucun test ; sonde
    ajoutée (facture introuvable sur *R* → code neuf).
  - **L3** (Notes) : « tests `s34_*` verts sans modification d'assertion » est faux pour trois égalités exactes sur
    l'objet `alreadyBooked` (`reconciliation_link_entry_e2e.rs:2203`, `:2269`, `:3004`) et pour les deux gabarits de
    `ReconciliationProposals.test.ts` (`:1663`, `:2050`) si le champ est obligatoire : nommés.
  - **L4** (D6) : cas mixte non dit — des écritures de virement entre comptes ordinaires à côté d'une écriture de
    versement : la forme « versement » les couvre.
  - **L5** (AC7) : l'étape (3) se fait par SQL sur la connexion qui tient le verrou, dans les 5 s du `GET_LOCK` de la
    requête (sinon `409 RECONCILIATION_ACCOUNT_LOCKED`).
  - **L6** (D3 (iii), Q2) : l'ordre inverse n'est vu par aucune revue de prestataire, non la seule Stripe
    (`find_posted_elsewhere` lit le compte du plan du solde du prestataire).
  - **L7** (constat) : `mutex.rs:90` → `:88-96` (l'appel de la fermeture et le `RELEASE_LOCK`).
  - **L8** (AC13) : le patron cité ne dit que la fin du montage ; routes, fixture et caractère sériel de la spec
    existante écrits ; montage Rust de l'AC9 : `paypal_reconciliation_e2e.rs`.
  - **Propagation** : valeurs greppées dans la fiche — `pending` seules (D3), `mutex.rs:90`, « sans modification
    d'assertion », « revue Stripe » (Q2, D3 (iii), D8 n° 7) ; aucun résidu.
  - **Axes exercés** : 1 (lignes relues : `reconciliation_link.rs` 630-720, 785-900, 983-1180, 1195-1470 ;
    `reconciliation.rs` 100-130, 1716-2420, 5403-5470, 5884-5965, 6077-6150, 7295-7330 ; `mutex.rs` 60-230 ;
    `stripe.rs` 355-380, 525-540 ; `paypal.rs` 40-56 ; `wise.rs` 730-745 ; `provider_accept.rs` 825-890, 1277-1291 ;
    `errors.rs` 5340-5372) ; 2 (critère, faux positifs et négatifs, remède) ; 3 (tous les `SET matched_entry_id`
    de `kesh-db` et `kesh-api` relevés ; routes de `lib.rs` 1103-1166) ; 4 (verrou, vue, isolation, course AC7) ;
    5 (lot, `FailedProposal`, mapping des erreurs de lot) ; 6 (refus contre ignorer, `409`) ; 7 (`already-booked.ts`,
    `ReconciliationProposals.svelte` 430-500, `failed-proposal-label.ts` et son test, gabarits de test) ;
    8 (tests existants cassés, sondes, mutations) ; 9 (`api-external.md` 920, 1030-1060 ; `user-manual.tex` 3944-4012,
    4131 ; manuels DE/EN/IT vides) ; 10 (règles, modules).
  - **Axes non exercés** : la traduction des quatre locales ; la mesure réelle du coût d'une lecture `entry_sql` ;
    l'issue #1596 sur GitHub ; le compte exact de `sitesTotal` ; la compilation (aucun `cargo`, interdit) — la
    faisabilité du `SET provider` des tests n'a pas été jouée.
- 2026-12-03 — Développement terminé : serveur, écran, catalogues, documentation ; gates au dernier commit de code
  (nextest 7330/7330, Vitest 6598, E2E partiel 83 + 1 rejoué vert) ; statut `review`. Revue de code en attente de
  l'accord du mainteneur.
- 2026-12-03 — **Revue de code P1 (complète, trois lentilles, prompt `74-2-review-prompt-p1.md`) : C/H/M/L =
  0/0/2/4.** Toutes dans le périmètre ; remédiées en un lot.
  - **P1-1 MEDIUM** (manuel) : le pluriel « N écritures de versement » était dit compter aussi une écriture de virement
    ordinaire ; le code choisit la forme sur `providerPostedCount` seul (`already-booked.ts`, `postedByProviderNotice`).
    Parenthèse du § *Une transaction qui semble déjà comptabilisée* récrite ; code inchangé.
  - **P1-2 MEDIUM** (`api-external.md`) : « Ce refus vient après tous les autres » était faux — l'exercice, le projet
    (`manual`), le conflit de version et le rejugement du compte de prestataire (74-1) viennent après la garde
    (`post_manual_once`, `post_split_once`). Ordre réel écrit.
  - **P1-3 LOW** (production) : la garde des routes unitaires relisait `journal_account_id` sous le verrou au lieu du
    compte du grand livre où la route écrit. `refuse_if_posted_by_provider` prend désormais `bank_ledger_account_id`
    (celui du pré-vol) ; ne lit plus que sa devise. La forme par lot (`find_posted_by_provider_for_lot`) garde sa
    lecture, chaque `accept_one_*` relisant lui-même le compte.
  - **P1-4 LOW** : commentaire de `post_accept` (« `accept_batch` n'émet pas ce variant ») corrigé.
  - **P1-5 LOW** : apostrophes typographiques dans la clé serveur `error-reconciliation-already-posted-by-provider`
    (fr-CH, it-CH) et son repli `REPLI_DEJA_PASSE_PAR_PRESTATAIRE`, égaux entre eux.
  - **P1-6 LOW** : ventilation des 50 codes récrite (en-tête de `failed-proposal-label.ts`, titre du test) :
    37 littéraux de `reconciliation.rs` (36 à `f47be6645`, + le code neuf), + 3 codes sans littéral, + 2 du règlement
    groupé, + 8 de `fx_failed_proposal` — recompté par le relevé.
  - **Propagation** : greppés `après tous les autres` (seul autre site : une phrase sans rapport, § factures
    fournisseur), `virement ordinaire comprise`, `37 + trois`, `bank_ledger_of` (reste l'usage du lot).
  - **Gates ciblés** : `cargo fmt --check`, `clippy --workspace -D warnings` verts ; Vitest
    `src/lib/features/reconciliation/` + `i18n-keys.test.ts` : 26 fichiers, 668 tests ; nextest complet (repository
    `kesh-db` touché) : journal `revue-p1-full.log`.
- 2026-12-03 — **Revue de code P2 (complète, trois lentilles, prompt `74-2-review-prompt-p2.md`) : C/H/M/L =
  0/0/0/1.** Les six remèdes de la P1 relus au code et jugés justes (P1-3 : la garde lit le compte du grand livre où
  écrit la route, `manual` et `split` ; la devise `NotFound` est inatteignable, clé étrangère).
  - **P2-1 LOW** (tests, `reconciliation_link.rs`) : le test unitaire neuf avait été inséré entre le commentaire de la
    34-4 et le test qu'il documente ; commentaire rendu à `the_matched_elsewhere_query_is_the_list_query_plus_the_link`,
    le test neuf documenté. Aucune ligne de production touchée ; passe ciblée sur ce lot.
  - **Axes non exercés (déclarés)** : exécution, coût de `provider_linked`, déroulé de la spec Playwright, `sitesTotal`.
- 2026-12-03 — **Revue de code P3 (ciblée, une lentille, prompt `74-2-review-prompt-p3-ciblee.md`, sur `126c64996`) :
  C/H/M/L = 0/0/0/0.** Commentaire de la 34-4 au-dessus de son test, mot pour mot ; documentation du test neuf vraie ;
  aucune ligne de production. Axes non exercés : exécution, coût de `provider_linked`, le reste de la story.
- 2026-12-03 — **Gate complet après la P3 : un rouge, venu de la remédiation P1-2.** Nextest du workspace, profil `ci`
  (base remise à zéro, serveur de dev de la story) : 7330 exécutés, **7329 passés, 1 échec**, 20 ignorés
  (`revue-final-nextest.log`) — `textes_coherents::le_vocabulaire_analytique_est_compte_analytique` (garde G25) : la
  phrase écrite par P1-2 dans `docs/api-external.md` disait « projet analytique », l'ancien mot. Récrit « compte
  analytique » ; `textes_coherents` rejoué : **40/40** (`revue-textes-coherents.log`). Grep de « projet analytique »
  dans `api-external.md` et le manuel FR : aucun résidu. Remédiation de l'orchestrateur : passe ciblée P4 sur ce commit.
- 2026-12-03 — **Revue de code P4 (ciblée, une lentille, prompt `74-2-review-prompt-p4-ciblee.md`, sur `99a5dbb3a`) :
  C/H/M/L = 0/0/0/1.** La phrase de l'ordre des refus est vraie pour la garde ; aucun « projet » restant dans
  `api-external.md` ni le manuel FR ; Change Log conforme aux journaux.
  - **P4-1 LOW** (`api-external.md`) : « compte analytique (pour `manual`) » laissait croire que `split` n'en juge
    pas ; il juge ceux de ses lignes sous le verrou, à l'étape 0 de `create_in_tx`, après la garde. Récrit « celui de
    l'écriture pour `manual`, ceux des lignes pour `split` » ; `textes_coherents` rejoué : 40/40
    (`revue-textes-coherents-p4.log`). Passe ciblée P5 sur ce lot.
- 2026-12-03 — **Revue de code P5 (ciblée, une lentille, prompt `74-2-review-prompt-p5-ciblee.md`, sur `bf8dad934`) :
  C/H/M/L = 0/0/0/0.** La phrase de l'ordre des refus est vraie pour `manual` et `split` (aucun compte analytique jugé
  au pré-vol). Axes non exercés : exécution, reste du manuel. **Boucle close.**
- 2026-12-03 — **Synthèse de la revue de code** : P1 complète 0/0/2/4 → P2 complète 0/0/0/1 → P3 ciblée 0/0/0/0 →
  (gate complet : G25 rouge, remédié) → P4 ciblée 0/0/0/1 → P5 ciblée 0/0/0/0. Rotation : deux modèles différents
  pour les passes complètes, passes ciblées en fin de boucle. Défauts réels corrigés : deux phrases fausses de la
  documentation (pluriel du manuel, ordre des refus du contrat d'API), la garde des routes unitaires alignée sur le
  compte du grand livre où la route écrit, un commentaire devenu faux, la ventilation des 50 codes. Aucun finding hors
  périmètre de la story.
- 2026-12-03 — **Gates finaux, au dernier commit de code `126c64996`** (base remise à zéro, serveur de dev de la
  story) : `cargo fmt --check` et `clippy --workspace --all-targets -D warnings` verts ; nextest du workspace, profil
  `ci` : 7330 exécutés, 7329 passés, 1 échec (G25, documentation, remédié par `99a5dbb3a` puis `bf8dad934`,
  `textes_coherents` rejoué 40/40), 20 ignorés (`revue-final-nextest.log`) ; frontend : `check`,
  `lint-i18n-ownership`, `test:unit` (**374 fichiers, 6624 tests**), `build` verts (`revue-front-final/`) ; E2E
  partiel (23 specs : `stripe*`, `reconciliation*`, `wise-import`, `paypal-import`) : **84 passés, 1 ignoré**
  (`revue-e2e-final/`). Statut `done`.
