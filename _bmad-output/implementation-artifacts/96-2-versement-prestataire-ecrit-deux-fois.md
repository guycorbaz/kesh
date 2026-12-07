# Story 96-2-versement-prestataire-ecrit-deux-fois : l'acceptation d'une proposition d'un prestataire refuse d'écrire quand la réception du même montant est déjà comptabilisée

Status: drafted

*Fiche rédigée le 2026-12-07 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur), reprise le même jour après la décision de Guy. Workflow `bmad-create-story`, sans développement. Worktree `/home/gcorbaz/devel/kesh-e96`, branche `epic/96-corrections-p2` (la story se développera sur `story/96-2-versement-prestataire-ecrit-deux-fois`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1850 (P2, `bug`, milestone v0.26.0)**. Ex-89-3. Modèle de forme : `96-1-lot-reglement-arrondi.md`.*

**Décision de Guy du 2026-12-07 : refuser l'acceptation du versement si une réception du même montant est déjà comptabilisée, à cinq jours près, en sachant qu'une recette sans rapport, du même montant et aux mêmes dates, bloquera aussi** (remède A de la première rédaction). **Choix de l'orchestrateur** : pas de signal supplémentaire dans la revue Stripe (variante A' écartée) ; l'issue reste P2 tant que Guy n'a pas dit s'il utilise un prestataire.

## Story

En tant que comptable qui reçoit ses versements Stripe, ses retraits PayPal ou ses virements Wise sur son compte bancaire, je veux que **l'acceptation d'une proposition d'un prestataire refuse d'écrire quand la réception du même montant est déjà passée aux livres par la réconciliation bancaire**, pour que le même argent n'entre jamais deux fois au compte de la banque, et que Kesh me dise quelle écriture fait déjà le travail et comment en sortir.

## Qui est réellement touché

Établi au code, par lecture (T1 écrit les tests).

**Les gestes ordinaires qui produisent le défaut** (tous nécessaires) :

1. Un compte **Stripe, PayPal ou Wise** est tenu dans Kesh (depuis la **v0.20.0**, 2026-11-27) ; une proposition qui **débite un compte bancaire ordinaire** y est `pending` : le versement Stripe (`accept_payout`, `crates/kesh-api/src/routes/stripe.rs:377`), le retrait PayPal (`accept_withdrawal`, `provider_accept.rs:1985`), ou une règle d'affectation dont la contrepartie est un compte de banque (`accept_rule`, `provider_accept.rs:1856`, le chemin d'un virement Wise vers une banque).
2. Sa **réception** arrive par l'import bancaire ordinaire (CAMT) et l'utilisateur la **comptabilise par la réconciliation générique avant** d'avoir accepté la proposition du prestataire (règle, *Accepter*, *Écriture manuelle*, *Éclater*). La garde de la 74-2 (#1596, v0.24.0) ne joue que dans l'**autre** ordre (`refuse_if_posted_by_provider`).
3. L'écriture passée sur la réception **ne touche pas le compte du plan du solde du prestataire** (par exemple `D banque / C produit`, `D banque / C compte d'attente`). Quand elle le touche (`D banque / C solde du prestataire`), la revue la voit déjà (voir ci-dessous) : **ce cas est couvert depuis la 0.20.0 et n'est pas le défaut.**
4. L'utilisateur accepte ensuite la proposition : elle écrit `D banque / C solde du prestataire` : **la banque est débitée deux fois** pour une seule entrée d'argent.

**Qui.** Les utilisateurs de comptes de prestataire (le contributeur ; **Guy** n'a pas déclaré de compte de prestataire d'après `usage-reel-guy`, la production n'a pas été lue : Q1). Date de la 0.20.0 ; **resté** après la 74-2 (0.24.0), qui n'a fermé que l'autre ordre. **La saisie actuelle le permet encore** : rien ne signale à la page générique qu'un crédit est probablement un versement en attente, rien ne regarde à l'acceptation une réception déjà passée.

**Après coup.** Pour Stripe seulement, le contrôle de fin de période (`GAP_PAYOUT_WITHOUT_RECEIPT`, `crates/kesh-reconciliation/src/stripe.rs:99`) liste un versement dont l'écriture n'est pointée par aucune transaction d'un autre compte : l'état laissé ; il dit « sans réception », non « réception déjà comptabilisée par l'écriture N ». **Vérifié pour PayPal et Wise : ils n'ont aucun contrôle équivalent** (leurs écarts sont `sale_without_receipt` pour PayPal, `conversion_half_missing`, `fee_without_origin` et `balance_gap` pour Wise : `grep GAP_` de `kesh-reconciliation/src/{paypal,wise}.rs`). Le solde de la banque au grand livre dépasse alors le relevé du montant ; l'erreur se corrige par une écriture.

**Gravité.** Fausse les livres (un montant compté deux fois) sur une suite de gestes précise ; P2, à requalifier P1 si un cas réel se présente. Le refus est le plus petit remède qui ferme le chemin.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (`epic/96-corrections-p2`) le 2026-12-07. `gh issue view 1850` : ouverte, `bug`, `P2`, milestone `v0.26.0`, aucun commentaire. **Le défaut est présent, mais plus étroit que l'issue** (« n'est vue par aucune revue ») : `already_posted_in_review` (`provider_accept.rs:350`) et `rejudge_writing` (`:1236`) appellent `reconciliation_link::find_posted_elsewhere(…, ledger du prestataire, …)` (`reconciliation_link.rs:1146`, mode `PostedElsewhere`) : une écriture vivante, hors règlement, **dont le mouvement sur le compte du plan du prestataire égale `t.amount`** et rapprochée de l'autre côté. Une écriture `D banque / C solde du prestataire` y répond (refus `PROVIDER_TRANSACTION_ALREADY_POSTED`, `:1277-1291`). Le défaut subsiste dès que la contrepartie de l'écriture de la réception est **un autre compte**. Le manuel l'écrit déjà comme une limite (`reconciliation-bancaire.tex` l. 117 : « l'**ordre inverse** … la revue ne la voit pas ») ; la 74-2 l'a noté (angle mort L6) ; #1850 en est l'issue.

## Ce qui se lit au code

1. **Un seul site d'écriture commun** : `write_provider_entry` (`provider_accept.rs:1513`), appelé quatre fois : frais (`:1826`), règle (`:1910`), retrait PayPal (`:2007`), versement Stripe (`stripe.rs:466`). Wise n'a ni versement ni retrait propres : son virement vers une banque passe par une règle (`accept_rule`, contrepartie « active, imputable »). **Un autre site écrit sans passer par là** : `accept_card_group` (`wise.rs:1159`, `journal_entries::create_in_tx`, contrepartie `CounterpartyRule::Rule`) : un paiement par carte débite une charge, non une banque ; **angle mort déclaré, non codé**. La conversion (`create_provider_conversion_in_tx`) lie deux soldes de prestataire : sans banque ordinaire ; #1660 couvre Wise.
2. **La garde se place dans `write_provider_entry`**, avant l'écriture, et **ne vaut que pour une écriture qui débite la banque** (`t.amount < 0` sur le solde du prestataire : le solde est crédité, la contrepartie `L` débitée). Une règle qui **crédite** la banque (approvisionnement d'un solde Wise) n'est pas gardée : « réception » y serait impropre. Si aucun compte bancaire n'est lié à `L` (frais, règle vers une charge), la lecture est vide.
3. **Revue et acceptation** : `first_naming_entry` (`kesh-reconciliation/src/provider_review.rs:1064`) reste la seule décision « déjà comptabilisée » de la revue **et** de `rejudge_writing` ; **la garde neuve n'est pas lue par la revue** (A' écartée) : la proposition s'affiche encore, le refus vient à l'acceptation. Le code neuf **ne passe pas par `kesh-reconciliation`** : la constante de `PROVIDER_TRANSACTION_ALREADY_POSTED` y vit (`provider_review.rs:109`, `FAILED_ALREADY_POSTED`) parce que la revue la lit ; la neuve vit dans `provider_accept.rs`, que la revue ne lit pas. **`kesh-api/src/errors.rs` n'est pas touché** (ce code n'y figure pas ; il se pose dans `failed[]`).
4. **Verrous.** `accept_payout` tient le verrou nommé du compte de versement (`stripe.rs:361-375`) ; PayPal et Wise ne verrouillent pas la banque de leur contrepartie (`prepare_accept(…, &[])`, `provider_accept.rs:830-835` ; angle mort L5 de la 74-2, non traité ici). **La lecture de la garde est ordinaire, non verrouillante, dans la transaction du lot** : pas d'interblocage neuf (comme `find_posted_elsewhere`).
5. **Dates.** `kesh-db/src/repositories/reconciliation.rs:303` et `provider_review.rs:624` définissent deux `payment_date` (date de valeur à défaut comptable ; date comptable). **La fenêtre vaut sur la date comptable (`booking_date`) de `R` comme de `t`** : c'est celle que l'index borne (`idx_bank_transactions_company_account_date (company_id, bank_account_id, booking_date)`, `20260504000001_bank_imports.sql:86`) ; le versement Stripe n'a pas de date de valeur (`stripe_imports.rs:274`). **Aucune migration attendue** (EXPLAIN à confirmer, T2 ; sinon release `b`).
6. **Signe.** `R.amount = -t.amount` (la réception est positive, le versement négatif), même devise que `t`.

## Le critère final (une lecture)

Au moment d'écrire, pour une écriture qui **débite** la banque (`t.amount < 0`) de contrepartie `L` : il existe une transaction `R` qui (a) est sur **un compte bancaire autre que celui de `t`** dont le compte du plan est `L` (prestataire ou ordinaire, **Wise compris**) ; (b) a pour montant `-t.amount`, même devise ; (c) a une date comptable à **cinq jours au plus** de celle de `t` ; (d) est rapprochée d'une écriture **vivante** (ni contre-passée, ni contre-passation) ; (e) est **la seule transaction liée à cette écriture**. Refus. **Aucune exclusion de règlement** : une réception qui a réglé une facture compte aussi (règlement simple, par *Accepter* ; règlement groupé).
- (e) exclut d'elle-même l'écriture d'un autre versement du même montant (liée à son côté prestataire **et** à sa réception : deux liens), et le **virement entre deux comptes ordinaires** rapproché des deux côtés (son origine est prouvée) ;
- (a) couvre le cas où le compte de versement Stripe est un **compte Wise** : une réception Wise passée `D Wise / C produit` bloque aussi.
- **Une seule lecture SQL** (un `SELECT` sur `bank_transactions`, `bank_accounts`, `journal_entries`, avec un `COUNT(*)` corrélé pour (e)), **aucune fonction de décision à part, aucun module neuf** : le texte `ENTRY_NOT_REVERSED_NOR_SETTLEMENT` (`reconciliation_link.rs:1001`), qui exclut un règlement client, **n'est pas réutilisé** : la lecture écrit sa propre condition (d).

## Les deux sorties du blocage : elles existent (prouvées au code, rôle Comptable)

Toutes les routes ci-dessous sont dans `comptable_routes` (`crates/kesh-api/src/lib.rs:634-1264`, couche `require_comptable_role`, `:1264`) : le rôle **Comptable** suffit ; Consultation est refusé en 403. Routes : annulation `…/reconciliation/transactions/{id}/cancel` (`:1148`) ; acceptation `/stripe|paypal|wise/accept` (`:1077-1089`) ; rattachement à une écriture `…/link-entry` (`:1182`) ; rattachement à un règlement `…/link` (`:1167`) ; écriture au journal `POST /journal-entries` (`:681`) ; règlement d'une facture client `POST /invoices/{id}/settlements` (`:911`).

**Sortie 1 — la réception bloquante est celle du versement** :
1. *Annuler le rapprochement* de la réception (détail de l'import bancaire ; `reconciliation_cancel.rs`, `matched_entry_id = NULL, status = 'pending'` `:867`, `:908`, puis contre-passation de l'écriture propre) ;
2. accepter de nouveau la proposition ;
3. rattacher la réception à l'écriture du prestataire (*Rattacher à une écriture existante*, `link_entry_in_tx`).

**Sortie 2 — la recette sans rapport** (le faux positif accepté par Guy). Deux cas :
- **2a, la vraie réception du versement est déjà importée** (le plus court) : (1) annuler le rapprochement de la recette (si elle avait réglé une facture, le règlement s'annule et la facture redevient à régler) ; (2) accepter le versement ; (3) rattacher la **vraie** réception à l'écriture du versement : l'écriture est alors liée de ses **deux** côtés et n'est plus candidate au refus de la 74-2 (`linkable_side`, `COUNT(*) <= 1`, `reconciliation_link.rs:847-855`) ; (4) **accepter de nouveau la recette, normalement** (*Accepter* sur la facture, ou règle, ou écriture manuelle).
- **2b, la vraie réception n'est pas encore importée** : après (1) et (2), la recette est refusée par la 74-2 (écriture du versement à un seul lien) jusqu'à l'arrivée de la vraie réception, qui se rattache alors comme en 2a. **Sans attendre**, pour une recette **sans facture** : passer son écriture au journal puis y **rattacher la recette** (`link-entry`, qui accepte une écriture non rapprochée) ; pour une recette **de facture client** : enregistrer le **règlement depuis la fiche de la facture** (une écriture manuelle ne règle aucune facture, manuel `reconciliation-bancaire.tex` l. 139), puis **rattacher la recette à ce règlement** (`…/link`, resté ouvert par la 74-2, D4).
**Chaque sortie est couverte par un test e2e** (AC 10 et 11) ; l'e2e joue les gestes sous un **utilisateur Comptable**.

**Où la sortie ne marche pas** (angles morts écrits) : l'écriture de la réception dans un **exercice clôturé** (l'annulation du rapprochement y est refusée, manuel l. 62-64, 167) ou une période **verrouillée** : un administrateur rouvre l'exercice ou recule le verrou, ou l'on n'accepte pas la proposition.

## Les remèdes

**A (retenu par Guy). Refuser dans `write_provider_entry`** quand le critère final est vrai : `PROVIDER_RECEPTION_ALREADY_POSTED`, `details: { bankTransactionId, journalEntryId, entryNumber, bookingDate, bankAccountId, bankAccountLabel }`, **rien n'est écrit**, le lot continue (`failed[]`, 200, pattern *FailedProposal*). Coût : la lecture, un appel, un code et son libellé (`frontend/src/lib/features/provider/provider-labels.ts`, `PROVIDER_COMMON_FAILED_CODES`), le manuel. Faux positifs : acceptés par Guy ; sorties ci-dessus.
**A' (signal dans la revue Stripe)**, **B (signal à la page générique)**, **C (ne rien coder)**, **D (rattacher d'office)** : écartés (A' par l'orchestrateur ; C : le défaut fausse les comptes ; D : « un appariement automatique propose, il ne crée jamais »).

## Décisions

- **D1 (Guy, 2026-12-07)** : refus à l'acceptation, cinq jours, faux positifs acceptés.
- **D2 (orchestrateur)** : pas de signal dans la revue (A' écartée) ; P2 gardée ; critère final ci-dessus (réception sur tout autre compte lié à `L`, seule liée à son écriture, règlements compris) ; garde limitée aux débits de la banque.
- **D3** : la garde est unique, dans `write_provider_entry` ; code `PROVIDER_RECEPTION_ALREADY_POSTED` posé dans `provider_accept.rs`, distinct de `PROVIDER_TRANSACTION_ALREADY_POSTED` (prioritaire si les deux s'appliquent : `rejudge_writing` passe avant `write_provider_entry`).
- **D4** : ajout (`c`) mais refus qu'une requête acceptée auparavant n'avait pas : ⚠️ aux notes de version.

**Texte du refus (arrêté, court, il n'affirme que ce que Kesh sait ; `{ $date }` = `bookingDate`, `{ $account }` = `bankAccountLabel`, `{ $entry }` = `entryNumber`)** :

> FR : Une réception du même montant, du { $date } sur { $account }, est déjà comptabilisée (écriture n° { $entry }) : rien n'a été écrit. Si c'est celle de ce versement, annulez son rapprochement, acceptez de nouveau, puis rattachez-la. Sinon, voyez le manuel (réconciliation bancaire).
> DE : Ein Eingang desselben Betrags vom { $date } auf { $account } ist bereits verbucht (Buchung Nr. { $entry }): Es wurde nichts geschrieben. Ist es der Eingang dieser Auszahlung, heben Sie seinen Abgleich auf, akzeptieren Sie erneut und ordnen Sie ihn dann zu. Andernfalls siehe Handbuch (Bankabstimmung).
> IT : Un accredito dello stesso importo, del { $date } su { $account }, è già contabilizzato (scrittura n. { $entry }): nulla è stato scritto. Se è quello di questo versamento, annullate la sua riconciliazione, accettate di nuovo, poi associatelo. Altrimenti consultate il manuale (riconciliazione bancaria).
> EN : A receipt of the same amount, dated { $date } on { $account }, is already booked (entry no. { $entry }): nothing was written. If it is this payout's receipt, cancel its reconciliation, accept again, then link it. Otherwise see the manual (bank reconciliation).

Clé : `provider-failed-reception-already-posted`, écrite en toutes lettres.

**Question restante à Guy.** **Q1.** Avez-vous des comptes Stripe, PayPal ou Wise dans vos livres, et un versement a-t-il déjà été compté deux fois (alors P1) ? *(La production n'a pas été lue.)*

## Critères d'acceptation

1. **Le défaut, rouge sur `main`.** Versement Stripe de 100.00, réception `+100.00` sur le compte de versement, comptabilisée `D banque / C produit` : acceptation **refusée** `PROVIDER_RECEPTION_ALREADY_POSTED`, `details` complets, **aucune écriture**, le versement reste `pending`.
2. **Réception qui a réglé une facture client** (règlement simple par *Accepter*) : refus. **Règlement groupé** : refus. (Rouge sur `main`.)
3. **Retrait PayPal** : refus. **Règle Wise vers une banque** : refus ; **règle vers une charge** : écrit comme aujourd'hui.
4. **Compte de versement Stripe = compte Wise** : réception Wise passée `D Wise / C produit` : refus.
5. **Virement entre deux comptes ordinaires** rapproché des deux côtés, du même montant : **ne bloque pas**. **Écriture d'un autre versement du même montant** (deux liens) : ne bloque pas.
6. **Règle qui crédite la banque** (`t.amount > 0`) : non gardée, écrit.
7. **Lot** : une proposition refusée, une acceptée : 200, `accepted` et `failed`, identifiants métier.
8. **Bornes : -6, -5, +5, +6 jours** : refus à -5 et +5, écrit à -6 et +6.
9. **Réception `pending`, autre montant, autre devise, autre compte du plan** : écrit comme aujourd'hui. **Contrepartie = solde du prestataire** : refus `PROVIDER_TRANSACTION_ALREADY_POSTED` **inchangé**, prioritaire. **Écriture saisie au journal sans transaction rapprochée** : non refusée (angle mort).
10. **Sortie 1** (e2e, utilisateur Comptable) : refus → annulation du rapprochement de la réception → acceptation → rattachement.
11. **Sortie 2** (e2e, utilisateur Comptable) : **2a** recette de facture client puis vraie réception importée (annulation, acceptation, rattachement de la vraie réception, recette acceptée de nouveau) ; **2b** vraie réception non importée : recette sans facture par écriture au journal et rattachement, recette de facture par règlement depuis la fiche puis `…/link`.
12. **Mutations nommées, chacune rougit** : signe (`R.amount = t.amount`) ; devise ; fenêtre (6 au lieu de 5, ou 4) ; lien unique (e) retiré ; écriture vivante (d) retirée ; exclusion de règlement réintroduite ; `t.amount < 0` retiré.
13. **Manuel** : § T5. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord, commités rouges.*

- **T0.** Rebaser `story/96-2-…` sur l'epic. **Signaler à l'agent du contributeur (Epics 81 à 88) que `provider_accept.rs` sera touché**, avant le développement.
- **T1. Tests rouges.** e2e dans `crates/kesh-api/tests/` (patron de `reconciliation_versement_deja_passe_e2e.rs` et `stripe_reconciliation_e2e.rs`) : AC 1 à 11 ; test de la lecture dans `kesh-db` (bornes, signe, devise, lien unique, règlements) ; AC 12 par mutations nommées. AC 9 (solde du prestataire) est une preuve de la vérification préalable.
- **T2. Correctif.** La lecture (`kesh-db`, `reconciliation_link.rs`), son appel dans `write_provider_entry`, le code et son rendu dans `provider_accept.rs`, EXPLAIN de la lecture ; quatre catalogues i18n ; `provider-labels.ts` (`PROVIDER_COMMON_FAILED_CODES`, `case`) ; **listes de codes en dur à reprendre** : `frontend/src/lib/features/provider/provider-labels.test.ts:52`, `paypal-labels.test.ts:120` (et `stripe-labels.test.ts` si besoin).
- **T3. Propagation.** Greper `PROVIDER_TRANSACTION_ALREADY_POSTED`, `ordre inverse`, `la revue ne la voit pas`, `already_posted` : code, fiches, quatre locales, manuels, et **`docs/api-external.md` l. 974** (« l'ordre inverse… que la revue du prestataire ne voit pas »).
- **T4. Contrat de l'API** : `docs/api-external.md` : le code neuf, ses `details`, la forme `failed[]` de `/stripe/accept`, `/paypal/accept`, `/wise/accept`, et la correction de la l. 974.
- **T5. Manuel** (`reconciliation-bancaire.tex` l. 117 réécrite, chapitres Stripe, PayPal, Wise) : chaque règle visible : le refus et ses conditions (réception d'un autre compte lié au même compte du plan, même montant et devise, **cinq jours sur la date comptable**, écriture vivante, seule transaction liée ; règlements compris) ; **rien n'est écrit**, le reste du lot passe ; **les deux sorties pas à pas** (1, 2a, 2b), chacune avec ses gestes et le **rôle requis (Comptable)** ; que la revue **propose encore** la proposition ; **ce qui n'est pas refusé** (autre montant, autre devise, autre compte du plan, hors fenêtre, virement entre deux de vos comptes, règle qui crédite la banque, **écriture saisie au journal sans transaction rapprochée**, paiement par carte Wise, deux gestes simultanés) ; l'exercice clôturé ou la période verrouillée. PDF aplati avant de greper ; DE/IT/EN plus tard ; aucun PDF commité.
- **T6. Notes de version** (ci-dessous). **T7. Gates** : ciblé entre deux passes ; gate complet avant tout push (repository de `kesh-db`) ; Vitest ; E2E complet ; **recette visuelle** : une capture du refus dans les *Échecs partiels* (base de démonstration, thème clair, hors dépôt). **T8. Validation** et revue de code (*Review Iteration Rule*), prompts qui nomment le manuel, PDF compris.

## Notes de version (pour le CHANGELOG, v0.26.0)

> ⚠️ **Comptes de prestataire : une proposition dont la réception est déjà comptabilisée n'est plus écrite une seconde fois** ([#1850](https://github.com/guycorbaz/kesh/issues/1850)). L'acceptation d'un versement Stripe, d'un retrait PayPal ou d'une règle qui débite une banque est **refusée** (`PROVIDER_RECEPTION_ALREADY_POSTED`, dans les échecs partiels) quand une réception du même montant, à cinq jours près, est déjà comptabilisée sur un compte lié au même compte du plan, et qu'elle est seule à son écriture ; rien n'est écrit. Annulez le rapprochement de cette réception, acceptez de nouveau, puis rattachez-la. Une recette sans rapport du même montant aux mêmes dates est refusée aussi : le manuel donne les deux sorties. Les versements déjà comptés deux fois ne sont pas corrigés : une écriture en double se contre-passe.

*Aucune migration attendue (à confirmer par EXPLAIN) ; un code d'erreur neuf.*

## Angles morts assumés (cas rares écrits, non codés)

- **Deux gestes simultanés** (PayPal et Wise ne verrouillent pas la banque de leur contrepartie) : la garde ne ferme que le cas séquentiel (L5 de la 74-2).
- **Paiement par carte Wise** (`accept_card_group`, `wise.rs:1159`) : n'entre pas dans la garde (il débite une charge).
- **Écriture saisie au journal sans transaction rapprochée** (réception `pending` ou non importée) : non refusée.
- **Versements déjà comptés deux fois** avant cette version : non corrigés. **Autre montant, autre devise, autre compte du plan, hors des cinq jours** : non reconnue.
- **Faux positif** : accepté par Guy. **Exercice clôturé ou période verrouillée** : sorties refusées ; réouverture par un administrateur.
- **La revue propose encore** la proposition refusée.

## Fichiers touchés (prévus)

Production : `crates/kesh-api/src/routes/provider_accept.rs` (`write_provider_entry`, le code) — **recoupe la liste de fichiers communs du contributeur (Epics 81 à 88, TVA) : à signaler** ; `crates/kesh-db/src/repositories/reconciliation_link.rs` (la lecture) ; catalogues i18n des quatre locales ; `frontend/src/lib/features/provider/provider-labels.ts` et les tests de libellés ; `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` et les chapitres des prestataires. **Plus touchés** : `kesh-api/src/errors.rs`, `stripe.rs`, `kesh-reconciliation`. **Modules de production : `kesh-db`, `kesh-api`, `kesh-i18n`, frontend `provider`** (quatre, sous la borne). Les changements de la validation P1 n'ajoutent **aucun module** et gardent **une seule lecture**. Aucune migration attendue.

## Questions au Project Lead

Q1 seulement (votre usage des prestataires).

## Change Log

- 2026-12-07 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted` : défaut vérifié présent mais plus étroit que l'issue ; remède A, questions Q1 à Q5.
- 2026-12-07 — **Décision de Guy : remède A, cinq jours, faux positifs acceptés** ; **choix de l'orchestrateur** : A' écartée, P2 gardée. Fiche reprise : garde dans `write_provider_entry`, `stripe.rs` non touché ; non vérifié levé pour PayPal et Wise ; sortie du blocage prouvée ; texte du refus en quatre langues ; Q1 restante.
- 2026-12-07 — **Validation P1 (Opus 5.5, 0/1/3/8)**, remédiée ; chaque prémisse relue au code. **H1 vraie** (la fiche écrivait « hors règlement ») : exclusion retirée, la lecture écrit sa propre condition d'écriture vivante ; règlements simple et groupé en AC 2. **M1 vraie** (`stripe.rs:693`, « un compte Wise reste une destination » ; virement interne lié des deux côtés) : critère remplacé par « tout autre compte bancaire lié au compte du plan, seule transaction liée à son écriture » ; AC 4 et 5. **M2 vraie** (manuel l. 139 : une écriture manuelle ne règle aucune facture ; `/accept` refusé pour les six genres, `reconciliation.rs:~2242`) : deux sorties (1, 2a, 2b) écrites, prouvées au code (routes de `comptable_routes`, `lib.rs:634-1264`, `:1264`), un e2e chacune sous un Comptable (AC 10, 11). **M3 vraie** : message avec date, compte et numéro d'écriture, sans rien affirmer d'inconnu. L1 vraie (`wise.rs:1159`, angle mort) ; L2 vraie (`FAILED_ALREADY_POSTED` vit dans `provider_review.rs:109`, `errors.rs` non touché : module `kesh-reconciliation` retiré) ; L3 vraie (date comptable, celle de l'index) ; L4 (lecture non verrouillante) ; L5 (bornes -6, -5, +5, +6, sept mutations nommées) ; L6 (débits de la banque seulement) ; L7 (écriture saisie au journal, angle mort) ; L8 (`api-external.md` l. 974, `provider-labels.test.ts:52`, `paypal-labels.test.ts:120`) : tous appliqués. **Aucun finding écarté.** Une seule lecture, aucun module ajouté (quatre au lieu de cinq).
