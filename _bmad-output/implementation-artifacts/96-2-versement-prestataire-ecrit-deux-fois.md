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

1. **Un seul site d'écriture commun** : `write_provider_entry` (`provider_accept.rs:1513`), appelé quatre fois : frais (`:1826`), règle (`:1910`), retrait PayPal (`:2007`), versement Stripe (`stripe.rs:466`). La conversion écrit par `create_provider_conversion_in_tx` (entre deux soldes de prestataire, aucune banque ordinaire ; le virement entre deux comptes Wise est traité par #1660). **Wise n'a ni versement ni retrait propres** : son virement vers une banque passe par une règle (`accept_rule`) dont la contrepartie est un compte de banque (`check_counterparty`, `CounterpartyRule::Rule`, n'exige que « actif, imputable ») ; le rattachement Wise (`accept_link_entry`) n'écrit rien. **Vérifié** : `grep write_provider_entry` ne rend que ces quatre appels ; aucun autre site de `kesh-api` n'écrit un débit de banque pour un prestataire.
2. **La garde se place donc dans `write_provider_entry`**, avant l'écriture : elle couvre les trois prestataires d'un coup. La contrepartie (`entry.counterparty_account_id`) est le compte du plan `L` que l'écriture débite (ou crédite, selon le sens de `t`). **Si aucun compte bancaire ordinaire ne porte `L`** (frais, règle vers une charge), la lecture est vide : aucun effet, aucun coût notable.
3. **Revue et acceptation** : la décision « déjà comptabilisée » d'un prestataire est la fonction `first_naming_entry` (`kesh-reconciliation/src/provider_review.rs:1064`) lue par la revue **et** par `rejudge_writing`. **La garde neuve n'est pas lue par la revue** (A' écarté) : une proposition dont la réception est déjà passée s'affiche proposée, et le refus vient à l'acceptation. Le manuel le dit.
4. **Verrous** : `accept_payout` tient le verrou nommé du compte de versement (`stripe.rs:361-375`) ; PayPal et Wise ne verrouillent pas la banque de leur contrepartie (`prepare_accept(…, &[])`, `provider_accept.rs:830-835` ; angle mort L5 de la 74-2, non traité ici).
5. **Index** : `idx_bank_transactions_company_account_date (company_id, bank_account_id, booking_date)` (`20260504000001_bank_imports.sql:86`) couvre une lecture par compte et fenêtre de dates ; **aucune migration attendue** (à confirmer par EXPLAIN, T2 ; sinon release `b`).
6. **Signe** : la réception `R` a pour montant `-t.amount` (le versement `t` est négatif sur le solde du prestataire, la réception positive ; pour une proposition qui crédite la banque, l'inverse), même devise.

## La sortie du blocage : elle existe (prouvée au code)

Le refus ne devient pas une impasse. Chemin, vérifié :

1. **Annuler le rapprochement de la réception** : depuis le détail de l'import bancaire, bouton *Annuler le rapprochement* (manuel `reconciliation-bancaire.tex` l. 267-300). `reconciliation_cancel.rs` : remet `matched_entry_id = NULL, status = 'pending'` (`:867`, `:908`) puis **contre-passe l'écriture propre** de la transaction (celle d'un rapprochement manuel, d'une règle, d'un éclatement ou d'une écriture saisie au journal et rattachée : en-tête du module, « Le lien d'abord, la contre-passation ensuite »). La réception redevient `pending`, l'écriture fautive est annulée par son inverse.
2. **Accepter de nouveau la proposition** dans la revue du prestataire : la garde ne trouve plus d'écriture vivante rapprochée ; la proposition s'écrit.
3. **Rattacher la réception à l'écriture du prestataire** (*Rattacher à une écriture existante*, `link_entry_in_tx` : l'écriture du versement est candidate, rapprochée de son seul côté prestataire : le remède de la 74-2, manuel l. 106-110).

**Quand la recette est sans rapport** (le faux positif accepté par Guy) : l'étape 1 annule le rapprochement de **cette** recette (même écran, même effet : lien retiré, écriture propre contre-passée ; si la recette avait réglé une facture, le règlement s'annule et la facture redevient à régler, ce que le manuel dit déjà l. 267-285). Après l'étape 2, la recette redevient une transaction du même montant que la réception du versement : la page générique la refuse (garde de la 74-2) tant qu'elle est « probablement la réception du versement ». **Sortie, déjà écrite au manuel (l. 121) et prouvée par `link_entry_in_tx`, qui accepte une écriture non rapprochée** : passer l'écriture de la recette au journal (*Mensuel* → *Écritures*), puis **rattacher la recette à cette écriture-là** (*Rattacher à une écriture existante*) ; la vraie réception du versement se rattache à l'écriture du versement. Aucune impasse, mais c'est **long** (trois gestes, plus une recréation de l'écriture de la recette) : le manuel le dit, et le message du refus donne la première étape.

**Où la sortie ne marche pas** (angles morts écrits, non codés) :
- l'écriture de la réception est dans un **exercice clôturé** : *Annuler le rapprochement* est refusé tant que l'exercice reste clos (manuel l. 62-64, 167) ; un administrateur rouvre l'exercice, ou l'on n'accepte pas la proposition (le solde du prestataire reste décalé) ;
- la période est verrouillée (`sec:verrou-periode`) : l'annulation est refusée, comme pour toute annulation.

## Les remèdes

**A (retenu par Guy). Refuser dans `write_provider_entry`**, avant d'écrire, quand une réception correspondante est déjà comptabilisée : il existe une transaction `R` rapprochée d'une écriture **vivante** (ni contre-passée, ni contre-passation, hors règlement), sur un compte bancaire **ordinaire** (`provider IS NULL`) dont le compte du plan est `L`, de montant `-t.amount`, même devise, de date de paiement à **cinq jours au plus** de celle de `t` (`payment_date`), et dont l'écriture **n'est liée à aucune transaction d'un compte de prestataire** (sinon c'est l'écriture d'un autre versement du même montant : pas une double écriture de celui-ci). Refus `PROVIDER_RECEPTION_ALREADY_POSTED`, `details: { bankTransactionId, journalEntryId, entryNumber }`, **rien n'écrit**, le lot continue (`failed[]`, 200, pattern *FailedProposal*).
- Coût : une lecture neuve (`kesh-db`), un appel dans `write_provider_entry`, un code d'erreur et son libellé (`frontend/src/lib/features/provider/provider-labels.ts`, `PROVIDER_COMMON_FAILED_CODES`, comparé à la source Rust par un test), le manuel.
- Faux positifs : décidés par Guy (recette sans rapport, même montant, cinq jours) ; sortie ci-dessus.

**A' (signal dans la revue Stripe)** : **écarté** par l'orchestrateur ; reprise possible en issue si l'usage le demande. **B (signal à la page générique)**, **C (ne rien coder)**, **D (rattacher d'office)** : écartés (C : le défaut fausse les comptes, la règle des cas rares ne vaut pas ; D : « un appariement automatique propose, il ne crée jamais »).

## Décisions

- **D1 (Guy, 2026-12-07)** : refus à l'acceptation, cinq jours, faux positifs acceptés.
- **D2 (orchestrateur)** : pas de signal dans la revue (A' écartée) ; priorité P2 gardée.
- **D3 (proposée)** : la garde est unique, dans `write_provider_entry`, en fonction pure de décision (testable) et une lecture ; code neuf `PROVIDER_RECEPTION_ALREADY_POSTED`, distinct de `PROVIDER_TRANSACTION_ALREADY_POSTED` (qui dit que la **transaction du prestataire** est déjà écrite) ; priorité : le code ancien, si les deux s'appliquent, passe en premier (`rejudge_writing` avant `write_provider_entry`).
- **D4 (proposée)** : ajout (`c`) mais refus qu'une requête acceptée auparavant n'avait pas : ⚠️ aux notes de version.

**Texte du refus (arrêté, simple ; `{ $entry }` = `details.entryNumber`)** :

> FR : La réception de ce montant est déjà comptabilisée par l'écriture n° { $entry } : l'écrire encore la compterait deux fois. Annulez d'abord le rapprochement de cette réception (détail de l'import bancaire), puis acceptez de nouveau.
> DE : Der Eingang dieses Betrags ist bereits mit Buchung Nr. { $entry } verbucht: ihn erneut zu buchen, würde ihn doppelt zählen. Heben Sie zuerst den Abgleich dieses Eingangs auf (Detail des Bankimports) und akzeptieren Sie dann erneut.
> IT : L'accredito di questo importo è già contabilizzato dalla scrittura n. { $entry }: registrarlo di nuovo lo conterebbe due volte. Annullate prima la riconciliazione di questo accredito (dettaglio dell'importazione bancaria), poi accettate di nuovo.
> EN : The receipt of this amount is already booked by entry no. { $entry }: booking it again would count it twice. Cancel the reconciliation of that receipt first (bank import detail), then accept again.

Clé : `provider-failed-reception-already-posted`, écrite en toutes lettres.

**Question restante à Guy.** **Q1.** Avez-vous des comptes Stripe, PayPal ou Wise dans vos livres, et un versement y a-t-il déjà été compté deux fois (alors P1) ? *(La production n'a pas été lue.)* Les anciennes Q1 à Q3 et Q5 sont tranchées ou sans objet.

## Critères d'acceptation

1. **Le défaut, rouge sur `main`.** Versement Stripe de 100.00, réception `+100.00` sur le compte de versement, comptabilisée par `D banque / C produit` ; acceptation du versement : **refusée** `PROVIDER_RECEPTION_ALREADY_POSTED`, `details` nomme la réception et l'écriture, **aucune écriture** n'est créée, le versement reste `pending`.
2. **Retrait PayPal** : même scénario, même refus.
3. **Règle Wise vers une banque** (`accept_rule`, contrepartie = compte de la banque) : même refus ; **règle sans banque** (contrepartie = compte de charge) : écrit comme aujourd'hui.
4. **Lot** : une proposition refusée et une acceptée : 200, `accepted` et `failed`, identifiants métier (jamais un index).
5. **Fenêtre** : réception à 5 jours : refus ; à 6 jours : écrit (valeurs aux deux bornes).
6. **Réception non comptabilisée** (`pending`) : écrit comme aujourd'hui, puis rattachement.
7. **Autre montant, autre devise, autre compte du plan** : écrit comme aujourd'hui (angle mort du manuel, repris).
8. **Réception d'un autre versement du même montant** (déjà rapprochée d'une écriture de prestataire) : ne bloque pas.
9. **Contrepartie = solde du prestataire** : refus `PROVIDER_TRANSACTION_ALREADY_POSTED` **inchangé**, prioritaire.
10. **La sortie** (test e2e de bout en bout) : refus → *Annuler le rapprochement* de la réception → acceptation → rattachement de la réception à l'écriture du prestataire ; **et le faux positif** : recette sans rapport, refus → annulation de son rapprochement → acceptation → écriture de la recette au journal → rattachement de la recette.
11. **Manuel** : § T5. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord, commités rouges.*

- **T0.** Rebaser `story/96-2-…` sur l'epic. **Signaler à l'agent du contributeur (Epics 81 à 88) que `provider_accept.rs` et `stripe.rs` seront touchés**, avant le développement ; attendre son avis avant la validation (une attente ne bloque pas le travail).
- **T1. Tests rouges.** Un e2e dans `crates/kesh-api/tests/` (patron de `reconciliation_versement_deja_passe_e2e.rs` et `stripe_reconciliation_e2e.rs`) : AC 1 à 10 ; un test de la lecture dans `kesh-db` ; un test pur de la décision (fenêtre, signe, exclusion d'une écriture de prestataire). AC 9 est une preuve de la vérification préalable.
- **T2. Correctif.** La lecture (`kesh-db`), la décision pure, l'appel dans `write_provider_entry`, le code d'erreur (`kesh-api` `errors.rs`), EXPLAIN de la lecture ; catalogues i18n des quatre locales ; `provider-labels.ts` (`PROVIDER_COMMON_FAILED_CODES` et le `case`) et son test de comparaison avec la source Rust.
- **T3. Propagation.** Greper `PROVIDER_TRANSACTION_ALREADY_POSTED`, `ordre inverse`, `la revue ne la voit pas`, `already_posted` : code, fiches, `docs/api-external.md`, quatre locales, manuels.
- **T4. Contrat de l'API** : `docs/api-external.md` : le code neuf, ses `details`, la forme `failed[]` des routes `/stripe/accept`, `/paypal/accept`, `/wise/accept`.
- **T5. Manuel** (`reconciliation-bancaire.tex` l. 117 réécrite, et les chapitres Stripe, PayPal, Wise) : chaque règle visible : le refus, ses conditions (réception comptabilisée sur le compte de destination, même montant et devise, **cinq jours**, écriture vivante), **rien n'est écrit**, les autres propositions du lot passent ; **la sortie pas à pas** (annuler le rapprochement de la réception, accepter, rattacher) ; **le faux positif** (recette sans rapport : même sortie, puis écriture de la recette au journal et rattachement) ; **que la revue propose encore** la proposition (le refus vient à l'acceptation) ; ce qui n'est pas refusé (autre montant, autre devise, autre compte du plan, hors fenêtre, **deux gestes simultanés**) ; l'exercice clôturé ou la période verrouillée (l'annulation est refusée : sortie par un administrateur) ; droits inchangés. PDF aplati avant de greper ; DE/IT/EN plus tard ; aucun PDF commité.
- **T6. Notes de version** (ci-dessous).
- **T7. Gates.** Ciblé entre deux passes ; **gate complet** avant tout push (repository de `kesh-db`) ; Vitest ; E2E complet au dernier commit de code ; **recette visuelle** : une capture du refus dans les *Échecs partiels* de la revue du prestataire (base de démonstration, thème clair, hors dépôt).
- **T8. Validation** de la fiche et revue de code ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> ⚠️ **Comptes de prestataire : une proposition dont la réception est déjà comptabilisée n'est plus écrite une seconde fois** ([#1850](https://github.com/guycorbaz/kesh/issues/1850)). L'acceptation d'un versement Stripe, d'un retrait PayPal ou d'une règle qui débite une banque est **refusée** (`PROVIDER_RECEPTION_ALREADY_POSTED`, dans les échecs partiels) quand une réception du même montant, à cinq jours près, est déjà comptabilisée sur le compte de destination par une autre écriture que celle d'un prestataire ; rien n'est écrit. Annulez le rapprochement de cette réception, acceptez de nouveau, puis rattachez la réception à l'écriture du prestataire. Une recette sans rapport du même montant aux mêmes dates est refusée aussi, et suit le même chemin. Les versements déjà comptés deux fois ne sont pas corrigés : une écriture en double se contre-passe.

*Aucune migration attendue (à confirmer par EXPLAIN) ; un code d'erreur neuf.*

## Angles morts assumés (cas rares écrits, non codés)

- **Deux gestes simultanés** (PayPal et Wise ne verrouillent pas la banque de leur contrepartie) : la garde ne ferme que le cas séquentiel (L5 de la 74-2).
- **Versements déjà comptés deux fois** avant cette version : non corrigés (contre-passation, au manuel).
- **Réception d'un autre montant** (frais prélevés), **d'une autre devise**, **sur un autre compte du plan**, **hors des cinq jours** : non reconnue.
- **Faux positif** : accepté par Guy ; sortie longue écrite au manuel.
- **Exercice clôturé ou période verrouillée** : l'annulation du rapprochement est refusée ; réouverture par un administrateur.
- **La revue propose encore** la proposition refusée à l'acceptation (A' écarté).

## Fichiers touchés (prévus)

Production : `crates/kesh-api/src/routes/provider_accept.rs` (`write_provider_entry`) — **recoupe la liste de fichiers communs du contributeur (Epics 81 à 88, TVA) : à signaler** ; `crates/kesh-api/src/errors.rs` ; `crates/kesh-db/src/repositories/reconciliation_link.rs` (la lecture) ; `crates/kesh-reconciliation/src/provider_review.rs` (décision pure, si elle y vit) ; catalogues i18n des quatre locales ; `frontend/src/lib/features/provider/provider-labels.ts` et son test ; `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` et les chapitres des prestataires. **`stripe.rs` n'est plus touché** (la garde est dans `write_provider_entry`). **Modules de production : `kesh-db`, `kesh-reconciliation` (selon l'emplacement de la décision), `kesh-api`, `kesh-i18n`, frontend `provider`** : cinq au plus, **à la borne de la règle de splitting** (« plus de cinq » découpe) ; si la décision pure reste dans `kesh-db`, quatre. Aucune migration attendue.

## Questions au Project Lead

Q1 seulement (votre usage des prestataires). Les autres sont tranchées (§ *Décisions*).

## Change Log

- 2026-12-07 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted` : défaut vérifié présent mais plus étroit que l'issue ; remède A recommandé, questions Q1 à Q5.
- 2026-12-07 — **Décision de Guy : remède A, cinq jours, faux positifs acceptés** ; **choix de l'orchestrateur** : A' écartée, P2 gardée. Fiche reprise : garde déplacée dans `write_provider_entry` (couvre Stripe, PayPal et Wise ; `stripe.rs` n'est plus touché) ; **non vérifié levé** pour PayPal et Wise (aucun contrôle équivalent à `payout_without_receipt` ; Wise passe par une règle vers une banque ; quatre appels de `write_provider_entry` seulement) ; **sortie du blocage prouvée au code** (annulation du rapprochement, `reconciliation_cancel.rs:867`, `:908`, puis acceptation, puis rattachement ; faux positif : écriture au journal puis rattachement, manuel l. 121) ; texte du refus arrêté en quatre langues ; critères ramenés au remède ; Q1 restante. Dépend de l'avis de l'agent du contributeur (`provider_accept.rs`). Validation à lancer.
