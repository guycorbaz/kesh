/**
 * Story 15-5c (AC1, AC2, #492) — libellé traduit d'un refus d'acceptation ou de rejet par lot
 * (`FailedProposal` de `POST /reconciliation/accept-batch` et `/reject`).
 *
 * Les codes restent des **constantes canoniques** côté serveur — cf. la § *Pattern batch —
 * FailedProposal per-proposal* du `CLAUDE.md` ; seul leur affichage est traduit. Patron :
 * `failedItemLabel` (`payment-batches/payment-batch-helpers.ts`).
 *
 * **Les 37 codes** sont ceux que `crates/kesh-api/src/routes/reconciliation.rs` peut poser dans
 * `failed[]` : les 34 littéraux relevés par
 * `grep -ohE 'error_code: "[A-Z_]+"' crates/kesh-api/src/routes/reconciliation.rs | sort -u`,
 * plus les trois codes posés par `DbError::error_code()` (seules formes non littérales du
 * fichier) : `ACCOUNT_NOT_POSTABLE`, depuis la Story 15-6b (#474)
 * `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, et depuis la Story 30-1b (#686)
 * `INACTIVE_OR_INVALID_ACCOUNTS` (le règlement d'une facture fournisseur). Un code apparu depuis
 * retombe sur le repli, qui **montre le code brut** : mieux vaut un code qu'une case vide.
 *
 * Story 43-3 (#823, AC4) — **39 codes** à la story, **48** depuis la fusion de l'Epic 37 (les huit
 * codes de `fx_failed_proposal`, Story 37-3b, et `ACCOUNT_IN_FOREIGN_CURRENCY`, que le groupe pose
 * pour le compte de l'écart) : le règlement groupé (Story 43-2) pose ses refus dans
 * `crates/kesh-api/src/routes/reconciliation_group.rs`, par `group_refusal_to_failed_proposal`,
 * et y ajoute deux codes neufs, `RECONCILIATION_GROUP_INVALID` (par `details.reason` :
 * `too_few`, `too_many`, `duplicate`, `difference_account_required`) et
 * `RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE` ; ses autres codes sont ceux de
 * `reconciliation.rs`. Recompté par l'union des littéraux des deux fichiers — dans
 * `reconciliation_group.rs`, les chaînes de code de la fonction de traduction, écrites sur une
 * ligne à part après `fail(` : `grep -oE '"[A-Z][A-Z_]{4,}"'` sur son corps, comparé au relevé
 * de `reconciliation.rs`. Le groupe appelle la fonction avec un **discriminant**
 * (`{ group: true, differenceAccountId }`, voir `GroupLabelOptions`) : il choisit la forme
 * propre au groupe de `ROUNDING_ACCOUNT_NOT_CONFIGURED` et les libellés qui nomment le **compte
 * de l'écart** ; sans lui, les libellés restent ceux de l'unitaire.
 *
 * Story 88-1b — **49 codes** : `ACCOUNT_FROZEN` (un compte de l'écriture gelé à sa date), posé
 * par les quatre voies de `reconciliation.rs`, par le moteur des prestataires et par le refus de
 * groupe, depuis le constructeur `account_frozen_failed_proposal` (littéral unique) ; il **lit ses
 * `details`** (`accountNumber`, `frozenThrough`) — le septième code à le faire.
 * Story 67-1b (#401, AC 3) — **50 codes** : deux littéraux neufs de `reconciliation.rs`, posés
 * par la 67-1a (relevé de la commande ci-dessus : 36 → 38), `RECONCILIATION_FEE_AMOUNT_NOT_EXACT`
 * (un montant entre le reste dû et le reste dû plus les frais non encaissés) et
 * `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` (aussi posé par le groupe, avec `details.fees`, que le
 * libellé cite) ; et le rôle neuf `dunning_fee_income` de
 * `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`. `REMINDER_FEE_COLLECTED` (409 de l'annulation d'un
 * rappel) et `DUNNING_FEE_ACCOUNT_INVALID` (400 des réglages) ne sont pas des refus de `failed[]`.
 * Story 74-2 (#1596, D7) — **50 codes** (48 + 2) : un littéral **neuf** de `reconciliation.rs`,
 * `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (la réception d'un versement de prestataire déjà
 * comptabilisée, refusée avant tout refus propre à chaque genre), et un littéral **ancien** qui
 * n'avait pas de libellé, `BANK_ACCOUNT_IS_PROVIDER` (posé dans `failed[]` depuis la 38-11b, par
 * `provider_account_refusal` depuis la 74-1 ; il montrait jusqu'ici le code brut). Le relevé
 * `grep -ohE 'error_code: "[A-Z_]+"'` de `reconciliation.rs` passe de 36 à 37 littéraux, tous
 * libellés ; s'y ajoutent trois codes sans littéral dans ce fichier (`ACCOUNT_NOT_POSTABLE`,
 * `INACTIVE_OR_INVALID_ACCOUNTS`, `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`), deux du règlement
 * groupé et les huit de `fx_failed_proposal` : 37 + 3 + 2 + 8 = 50.
 * Fusion de l'Epic 74 dans release/2026-12-05 (2026-12-04), les deux côtés gardés — **52 codes** :
 * 36 littéraux de `reconciliation.rs` à la 0.23.0, + 2 de la 67-1a, + 1 de la 74-2 = **39** (relevé
 * de la commande ci-dessus, tous libellés, `BANK_ACCOUNT_IS_PROVIDER` compris), + les trois codes sans
 * littéral, + deux du règlement groupé, + les huit de `fx_failed_proposal` : 39 + 3 + 2 + 8 = 52.
 * Reprise de `main` par l'Epic 88 (2026-12-05), les deux côtés gardés — **53 codes** : les 52 ci-dessus,
 * + `ACCOUNT_FROZEN` de la Story 88-1b (49 codes sur sa branche : 48 + 1).
 * Story 82-5b (#1605, AC-4) — **67 codes** : les 53 ci-dessus, + les quatorze refus du code TVA
 * d'une acceptation, que la page commune des prestataires et le rapprochement lisent ici
 * (C-82-5-34) — trois de `contrepartie_tva.rs` (82-5a AC-6) : `CONFIGURATION_REQUIRED` (le compte
 * de TVA désigné, par côté et par motif ; libellé **seulement** sur des `details` de TVA reconnus,
 * le repli sinon), `VAT_RATE_MISSING_AT_DATE`, `VAT_CODE_KIND_NOT_AUTOMATED` ; et les onze refus de
 * fond d'une écriture codée de `vat_line_db_refusal` (`errors.rs` ; les dix de 81-4b et le rang
 * 6 bis de 81-1c, `VAT_TAX_LINE_JURISDICTION_MISMATCH`) : 53 + 3 + 11 = 67. Le test tient 66 codes
 * à libellé sans `details` (tous sauf `CONFIGURATION_REQUIRED`).
 * Story 84-2 (AC-8, AC-10) — **69 codes** : les 67 ci-dessus, + les deux littéraux neufs de
 * `reconciliation.rs` posés par `vat_freeze_failed_proposal` (relevé
 * `grep -ohE '"[A-Z][A-Z_]{4,}"'` sur son corps), `VAT_PERIOD_FILED` et `VAT_RETURN_FROZEN`, qui
 * lisent `details.periodStart` et `details.periodEnd` : 67 + 2 = 69. Le test tient 68 codes à
 * libellé sans `details`.
 * Story tva4b-6 (AC-5) — **76 codes** : les 69 ci-dessus, + les sept codes neufs du paiement d'une
 * dette de TVA (tva4b-4), posés dans `crates/kesh-api/src/routes/reconciliation_vat.rs` — relevé
 * `grep -ohE '"[A-Z][A-Z_]{4,}"' crates/kesh-api/src/routes/reconciliation_vat.rs | sort -u` :
 * douze littéraux, dont cinq déjà libellés ici (`BANK_TRANSACTION_NOT_FOUND`, `DATABASE_ERROR`,
 * `RECONCILIATION_ALREADY_RECONCILED`, `RECONCILIATION_CURRENCY_MISMATCH`,
 * `RECONCILIATION_FISCAL_YEAR_CLOSED`) et sept neufs : `VAT_RETURN_NOT_FOUND`,
 * `VAT_RETURN_NOT_FILED`, `VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_RETURN_PAID`,
 * `VAT_LIABILITY_NO_LONGER_MATCHES`, `VAT_SETTLEMENT_ACCOUNT_MISSING` ; le relevé
 * `grep -ohE 'error_code: "[A-Z_]+"'` de `reconciliation.rs` rend 40 littéraux, inchangé par
 * tva4b-4 : 69 + 7 = 76. Quatre lisent `details.vatReturnId` (C-4-22 ; `VAT_RETURN_PAID` aussi
 * `paymentEntryId`), `VAT_LIABILITY_NO_LONGER_MATCHES` lit `details.target` ; deux réemploient un
 * texte serveur (`error-vat-return-not-found`, `error-vat-settlement-account-missing`). Le test
 * tient 75 codes à libellé sans `details`.
 * Story 87-5b (AC-7) — **78 codes** : les 76 ci-dessus, + les deux codes neufs de la cible acompte
 * (87-5a), posés dans `reconciliation_vat.rs` — le même relevé y rend quatorze littéraux, dont
 * `VAT_INSTALMENT_NOT_FOUND` (`details: null`) et `VAT_INSTALMENT_PAID` (`details { vatInstalmentId,
 * paymentEntryId }`, non cités) ; `VAT_LIABILITY_NO_LONGER_MATCHES` d'une cible acompte prend la
 * phrase du bras `vat_instalment` (`details.target`) : 76 + 2 = 78. Le relevé `grep -ohE
 * 'error_code: "[A-Z_]+"' crates/kesh-api/src/routes/reconciliation*.rs | sort -u` rend 44 littéraux.
 * Le test tient 77 codes à libellé sans `details`.
 * Story 87-2a (AC-12, AC-18) — **80 codes** (reprise de l'epic : 78 de la 87-5b + 2) : les deux
 * codes que pose le transfert d'un règlement en contre-prestations reçues
 * (`vat_transfer_failed_proposal` de `reconciliation.rs`, et les refus du groupe) :
 * `VAT_DEFERRED_BALANCE_INCONSISTENT` (le code lisible `details.vatCode`) et
 * `DESIGNATED_ACCOUNT_WRONG_TYPE` (le compte de TVA retypé, `details.rejected[0]`, sa clé de rôle si
 * `expectedRole`) ; `CONFIGURATION_REQUIRED` gagne la branche `details.context === 'vat_transfer'` et
 * `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` le rôle `vat_payable`. Le test tient 79 codes à libellé
 * sans `details`.
 * #2370 — un littéral neuf de `reconciliation.rs`, `RECONCILIATION_POSSIBLY_ALREADY_BOOKED` ; le test
 * tient 85 codes à libellé sans `details`.
 *
 * Story 30-1b (#686) — cinq littéraux neufs, qui portent le compte de 29 à 34 :
 * `RECONCILIATION_TRANSACTION_NOT_DEBIT` (un crédit ou un montant nul proposé contre une facture
 * fournisseur), `SUPPLIER_INVOICE_NOT_FOUND` (même libellé que la facture client),
 * `RECONCILIATION_AMOUNT_MISMATCH` (le règlement fournisseur est du total exact),
 * `RECONCILIATION_SUPPLIER_PAYMENT_HOLD` (une autre facture du même montant dans un lot en
 * cours sur ce compte) et `RECONCILIATION_RULE_MASKED` (une facture défend la règle).
 *
 * ⚠️ **Clés réutilisées** (choix C37, étendu par C-15-5c-1) : quand un message existant convient
 * mot pour mot et sans variable, il est lu tel quel au lieu d'être recopié — `error-*` (espace
 * global) ou `reconciliation-*` (espace de cette fonctionnalité). Les autres codes ont une clé
 * neuve `reconciliation-failed-*`.
 *
 * ⚠️ **Les clés sont écrites en toutes lettres, jamais construites par gabarit** : une clé
 * statique est vue par `i18n-keys.test.ts` dès qu'elle manque d'un catalogue.
 *
 * Le littéral ajouté par la Story 27-4 (#634) (ce qui portait le compte à 27) est
 * `RECONCILIATION_ALREADY_REJECTED` : une
 * transaction rejetée refusée par le pré-vol d'un lot (auparavant, le lot entier était refusé
 * en `400`). Depuis la Story 28-5b (#526), son libellé dit où annuler le rejet : le détail de
 * l'import de la transaction. Depuis la Story 28-6 (#482), le littéral qui porte le compte à
 * 28 est `RECONCILIATION_TRANSACTION_NOT_CREDIT` : un débit ou un montant nul proposé contre une
 * facture (un seul libellé pour ses deux `details.reason`). Depuis la Story 28-4b (#642), le
 * littéral ajouté en dernier, qui porte le compte à 29, est `BANK_ACCOUNT_CLOSED` : les pré-vols
 * R1 et R2 d'un lot dont le compte bancaire est clos (Story 28-4a).
 *
 * ⚠️ **Six codes seulement lisent leur `details`** : `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`
 * (Story 15-6b), pour son `role` — le compte de banque lié au compte débiteurs et le compte
 * d'arrondi désigné qui l'est n'appellent pas le même remède — et, depuis la Story 30-1b, pour sa
 * `claim` (`payable` : le compte **créanciers** d'une facture fournisseur) ;
 * `ACCOUNT_NOT_POSTABLE` (AC2), pour nommer les comptes ; `LATER_FISCAL_YEAR_CLOSED`
 * (Story 15-12b, #543), pour nommer l'exercice postérieur clos (`details.fiscalYearName`, repli
 * sans nom si le champ manque) ; `RECONCILIATION_RULE_MASKED` (Story 30-1b), pour sa raison
 * (`payment_batch`, `invoice_candidate`, `invoice_slightly_overpaid`, et, depuis la Story 120-1,
 * `invoice_designated_by_reference`, dont le libellé nomme la facture) ; et
 * `RECONCILIATION_INVOICE_NOT_ELIGIBLE`, pour trois raisons : `payment_date_before_invoice_date`
 * (revue de code P1, E1 — choix C-15-5c-3), dont le libellé lit `details.tolerance_days`
 * depuis la Story 30-1b (1 jour client, 7 jours fournisseur ; repli 1),
 * `supplier_invoice_in_payment_batch` (Story 30-1b) et `race_during_update` (Story 87-9), dont le
 * texte du règlement groupé dit de rajouter la facture. Depuis la
 * Story 28-7 (#548), la proposition et l'acceptation partagent la même fenêtre de dates
 * (`InvoiceDateWindow`, `kesh-db`) : une facture datée trop longtemps après le paiement (plus
 * d'un jour, ou plus d'un mois pour un loyer sans TVA, Story 116-1) n'est plus proposée, et cette raison ne se rencontre plus que si la facture a été redatée
 * entre la proposition et l'acceptation, ou par un appel d'API direct. Les autres raisons
 * gardent le libellé générique. Enfin, depuis la Story 27-4 (#634, choix
 * C-27-4-8), `RECONCILIATION_ALREADY_RECONCILED`, pour la seule raison `race_during_update` : la
 * transaction a changé entre la relecture et l'écriture — rapprochée, rejetée **ou supprimée** —,
 * et « déjà réconciliée » serait faux pour une suppression. Depuis la Story 82-5b, les refus de la
 * TVA lisent aussi leurs `details` : `CONFIGURATION_REQUIRED` (`role`, `reason`),
 * `VAT_RATE_MISSING_AT_DATE` (`category`), `VAT_CODE_KIND_NOT_AUTOMATED` (`kind`), et
 * `VALIDATION_ERROR` hors groupe, pour la raison `vat_code_on_foreign_counterparty`.
 *
 * ⚠️ **Plusieurs causes sous un libellé unique — limite assumée (choix C32, C37)** :
 * - `PERIOD_LOCKED` porte `lockedThrough` et `attempted`, que le libellé ne lit pas ;
 * - `RECONCILIATION_INVOICE_NOT_ELIGIBLE` porte huit raisons dans `details.reason`
 *   (`invoice_not_validated`, `invoice_already_paid`, `invoice_journal_entry_not_set`,
 *   `payment_date_before_invoice_date`, `payment_date_outside_window`,
 *   `race_during_update`, et depuis la Story 30-1b `supplier_invoice_not_open`,
 *   `supplier_invoice_in_payment_batch`) : trois ont leur libellé, les cinq autres partagent
 *   « n'est pas éligible » ;
 * - `VALIDATION_ERROR` porte sept raisons sur neuf sites (`splits_count_out_of_range`,
 *   `split_description_too_long`, `split_amount_not_positive`, `split_amount_scale_too_high`,
 *   `counterparty_equals_bank_ledger` — sur deux sites, la proposition ventilée et, depuis la
 *   Story 15-6d (#524), la proposition par règle —, `zero_amount_transaction`, et, depuis la
 *   Story 33-4, `value_date_out_of_range`, que l'écran n'émet pas), toutes rendues
 *   « Erreur de validation » par la clé globale `error-validation` — sauf, depuis la Story 82-5b
 *   (C-82-5-41), une huitième raison, `vat_code_on_foreign_counterparty` (82-5a, un code TVA
 *   choisi sur une contrepartie tenue en devise), qui a son libellé : il dit le remède.
 * Le code brut reste en `title` de chaque refus, pour le support.
 */
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import { foreignProblemMessage, fxRefusalMessage } from '$lib/features/journal-entries/fx-refusals';
import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
import { kindLabel } from '$lib/features/vat-codes/vat-codes-labels';
import { MAX_GROUP_INVOICES } from './group-settlement';
import { vatLiabilityPhrases, type VatLiabilityRefSource } from './vat-liability-label';

/**
 * Numéros des comptes non imputables d'un `details` de la forme
 * `{ rejected: [{ accountId, accountNumber }] }` (choix C16), ou `[]` pour toute autre forme.
 *
 * `FailedProposal.details` est typé `unknown` : rien n'est supposé — objet, tableau, chaînes
 * non vides sont vérifiés un à un, et une entrée d'une autre forme est ignorée.
 */
export function rejectedAccountNumbers(details: unknown): string[] {
	if (typeof details !== 'object' || details === null) return [];
	const rejected = (details as { rejected?: unknown }).rejected;
	if (!Array.isArray(rejected)) return [];
	const numbers: string[] = [];
	for (const entry of rejected) {
		if (typeof entry !== 'object' || entry === null) continue;
		const n = (entry as { accountNumber?: unknown }).accountNumber;
		if (typeof n === 'string' && n.trim() !== '') numbers.push(n);
	}
	return numbers;
}

/**
 * Raison d'un `details` de la forme `{ reason: "<raison>" }`, ou `null` pour toute autre forme.
 * Même prudence que `rejectedAccountNumbers` : `details` est typé `unknown`.
 */
export function failureReason(details: unknown): string | null {
	if (typeof details !== 'object' || details === null) return null;
	const reason = (details as { reason?: unknown }).reason;
	return typeof reason === 'string' ? reason : null;
}

/**
 * Rôle d'un `details` de la forme `{ role: "<rôle>" }` (Story 15-6b), ou `null` pour toute autre
 * forme. Même prudence que `failureReason`.
 */
export function failureRole(details: unknown): string | null {
	if (typeof details !== 'object' || details === null) return null;
	const role = (details as { role?: unknown }).role;
	return typeof role === 'string' ? role : null;
}

/**
 * Créance d'un `details` de la forme `{ claim: "<receivable|payable>" }` (Story 15-6b, lu
 * depuis la Story 30-1b), ou `null` pour toute autre forme.
 */
export function failureClaim(details: unknown): string | null {
	if (typeof details !== 'object' || details === null) return null;
	const claim = (details as { claim?: unknown }).claim;
	return typeof claim === 'string' ? claim : null;
}

/**
 * La tolérance, en jours, d'un refus `payment_date_before_invoice_date`
 * (`details.tolerance_days`, Story 30-1b : 1 pour une facture client, 7 pour une facture
 * fournisseur) ; repli `1` — la valeur d'avant le champ.
 */
export function toleranceDays(details: unknown): number {
	if (typeof details !== 'object' || details === null) return 1;
	const days = (details as { tolerance_days?: unknown }).tolerance_days;
	return typeof days === 'number' && Number.isInteger(days) && days > 0 ? days : 1;
}

/**
 * Nom de l'exercice d'un `details` de la forme `{ fiscalYearName: "<nom>" }` (refus
 * `LATER_FISCAL_YEAR_CLOSED`, Story 15-12b), ou `null` pour toute autre forme ou un nom vide.
 * Même prudence que `rejectedAccountNumbers` : `details` est typé `unknown`.
 */
export function fiscalYearName(details: unknown): string | null {
	if (typeof details !== 'object' || details === null) return null;
	const name = (details as { fiscalYearName?: unknown }).fiscalYearName;
	return typeof name === 'string' && name.trim() !== '' ? name : null;
}

/**
 * Story 43-3 (#823, AC4) — le discriminant d'un refus de **règlement groupé**, fourni par
 * `GroupSettlementModal`, seul appelant du cas groupe. `differenceAccountId` est le compte de
 * l'écart **envoyé** (`null` si aucun) : il sépare les deux causes de
 * `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` / `role: "counterparty"` (fiche 43-2, D9).
 */
export interface GroupLabelOptions {
	group: true;
	differenceAccountId: number | null;
}

/** Un champ entier d'un `details` (`accountId`, `bankAccountId`…), ou `null`. */
function detailNumber(details: unknown, key: string): number | null {
	if (typeof details !== 'object' || details === null) return null;
	const v = (details as Record<string, unknown>)[key];
	return typeof v === 'number' && Number.isInteger(v) ? v : null;
}

/**
 * Story tva4b-6 (AC-5) — la cible d'un `details` de la forme `{ target: { kind, id } }`
 * (`VAT_LIABILITY_NO_LONGER_MATCHES`), ou `null` pour toute autre forme.
 */
function detailTarget(details: unknown): VatLiabilityRefSource | null {
	if (typeof details !== 'object' || details === null) return null;
	const t = (details as { target?: unknown }).target;
	if (typeof t !== 'object' || t === null) return null;
	const { kind, id } = t as { kind?: unknown; id?: unknown };
	if (typeof kind !== 'string' || typeof id !== 'number' || !Number.isInteger(id)) return null;
	return { target: { kind, id } };
}

/** Un champ texte non vide d'un `details`, ou `null`. */
export function detailString(details: unknown, key: string): string | null {
	if (typeof details !== 'object' || details === null) return null;
	const v = (details as Record<string, unknown>)[key];
	return typeof v === 'string' && v.trim() !== '' ? v : null;
}

/**
 * Le règlement d'une pièce en attente (écrite en contre-prestations reçues) daté d'une année en TDFN
 * ou au taux forfaitaire : `details.reason = "deferred_document"` des deux refus que le serveur rend
 * alors, selon les méthodes du code. Même texte que la réponse HTTP (`error-vat-line-deferred-document`).
 */
function pieceEnAttenteEnTdfn(): string {
	return i18nMsg(
		'reconciliation-failed-vat-deferred-document',
		'Cette facture a été écrite en contre-prestations reçues et sa TVA attend encore son règlement : Kesh ne la règle pas et ne solde pas son reste à une date d’une année au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire. Datez le règlement au plus tard du dernier jour de la dernière année en méthode effective : pour tout le reste dû, par un compte interne de bilan créé pour cela ; l’argent reçu ou payé ensuite se passe contre ce compte. Un escompte ou une perte se date de même. Une facture prise dans un lot de paiement en sort d’abord : lot annulé, ou facture libérée par un administrateur. Voir le manuel, « Limites connues des contre-prestations reçues ».',
	);
}

/**
 * Story 87-2a (AC-18) — le premier élément de `details.rejected` (refus
 * `DESIGNATED_ACCOUNT_WRONG_TYPE`), ou `null` pour toute autre forme.
 */
function firstRejected(details: unknown): unknown {
	if (typeof details !== 'object' || details === null) return null;
	const rejected = (details as { rejected?: unknown }).rejected;
	return Array.isArray(rejected) && rejected.length > 0 ? rejected[0] : null;
}

/**
 * Story 87-6a2 (AC-1) — `VAT_DEFERRED_BALANCE_INCONSISTENT` d'une facture client, par motif
 * (`details.reason`, `MotifIncoherence::as_str`) ; `code` est le code TVA lisible. Clés écrites en
 * toutes lettres (garde `i18n-keys.test.ts`).
 *
 * Revue de code P1 (M-1) — un seul jeu de textes : chaque libellé reprend **mot pour mot** celui que le
 * serveur rend pour le même refus (`invoices-settlement-vat-deferred-inconsistent-*`, et
 * `supplier-invoices-pay-vat-deferred-inconsistent-*` ci-dessous), dans les quatre locales et dans le
 * repli. `failed-proposal-label-serveur.test.ts` rougit dès qu'ils divergent.
 */
function invoiceVatDeferredInconsistentLabel(reason: string | null, code: string): string {
	switch (reason) {
		case 'negative_remaining':
			return i18nMsg(
				'reconciliation-failed-vat-deferred-inconsistent-negative-remaining',
				"Le différé de TVA de cette facture est négatif (code { $code }) : plus de TVA a été sortie du compte différé que la facture n'en portait, et Kesh ne peut pas écrire la TVA de ce règlement. Si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
				{ code }
			);
		case 'tax_without_base':
			return i18nMsg(
				'reconciliation-failed-vat-deferred-inconsistent-tax-without-base',
				"Il reste de la TVA différée sans base différée sur cette facture (code { $code }) : Kesh ne peut pas écrire la TVA de ce règlement. Si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
				{ code }
			);
		case 'base_without_tax':
			return i18nMsg(
				'reconciliation-failed-vat-deferred-inconsistent-base-without-tax',
				"Il reste une base différée sans TVA différée sur cette facture (code { $code }) : Kesh ne peut pas écrire la TVA de ce règlement. Si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
				{ code }
			);
		case 'several_deferred_accounts':
			return i18nMsg(
				'reconciliation-failed-vat-deferred-inconsistent-several-deferred-accounts',
				"La TVA différée de cette facture (code { $code }) est portée par plusieurs comptes qui ont le rôle « TVA due sur créances ouvertes » : Kesh ne sait pas lequel solder. Dans le Plan comptable (champ Rôle du compte), gardez ce rôle au compte qui porte la TVA différée de vos autres factures et retirez-le aux autres comptes ; puis, si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la et revalidez-la : Kesh réécrit ses lignes différées sur ce compte. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
				{ code }
			);
		case 'wrong_side':
			// Le rôle se rend au plan comptable (champ Rôle du compte), non aux attributs de ligne.
			return i18nMsg(
				'reconciliation-failed-vat-deferred-inconsistent-wrong-side',
				"Le compte de la TVA différée de cette facture (code { $code }) n'a plus le rôle « TVA due sur créances ouvertes » : Kesh ne peut pas écrire la TVA de ce règlement. Rendez ce rôle au compte dans le Plan comptable (champ Rôle du compte), puis réglez la facture.",
				{ code }
			);
		case 'grouped_settlement':
			return i18nMsg(
				'reconciliation-failed-vat-deferred-inconsistent-grouped-settlement',
				'Cette facture est réglée en partie par un règlement de plusieurs factures, dont Kesh ne sait pas attribuer la TVA différée (code { $code }). Défaites ce règlement de plusieurs factures avant de régler la facture.',
				{ code }
			);
		default:
			return i18nMsg(
				'reconciliation-failed-vat-deferred-inconsistent',
				"Le différé de TVA de cette facture ne se solde pas (code { $code }) : Kesh ne peut pas écrire la TVA de ce règlement. Si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
				{ code }
			);
	}
}

/**
 * Story 87-6a2 (AC-1) — `VAT_DEFERRED_BALANCE_INCONSISTENT` d'une facture fournisseur, par motif ;
 * quatre motifs (`grouped_settlement` et `wrong_side` ne s'y produisent pas, C-2b-13 : un motif
 * inattendu rend le texte général).
 */
function supplierVatDeferredInconsistentLabel(reason: string | null, code: string): string {
	switch (reason) {
		case 'negative_remaining':
			return i18nMsg(
				'reconciliation-failed-supplier-vat-deferred-inconsistent-negative-remaining',
				"Le différé de TVA de cette facture fournisseur est négatif (code { $code }) : plus d'impôt préalable a été sorti du compte différé que la facture n'en portait, et Kesh ne peut pas écrire l'impôt préalable de ce paiement. Si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
				{ code }
			);
		case 'tax_without_base':
			return i18nMsg(
				'reconciliation-failed-supplier-vat-deferred-inconsistent-tax-without-base',
				"Il reste de l'impôt préalable différé sans base différée sur cette facture fournisseur (code { $code }) : Kesh ne peut pas écrire l'impôt préalable de ce paiement. Si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
				{ code }
			);
		case 'base_without_tax':
			return i18nMsg(
				'reconciliation-failed-supplier-vat-deferred-inconsistent-base-without-tax',
				"Il reste une base différée sans impôt préalable différé sur cette facture fournisseur (code { $code }) : Kesh ne peut pas écrire l'impôt préalable de ce paiement. Si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
				{ code }
			);
		case 'several_deferred_accounts':
			return i18nMsg(
				'reconciliation-failed-supplier-vat-deferred-inconsistent-several-deferred-accounts',
				"L'impôt préalable différé de cette facture fournisseur (code { $code }) est porté par plusieurs comptes qui ont le rôle « Impôt préalable sur dettes ouvertes » : Kesh ne sait pas lequel solder. Dans le Plan comptable (champ Rôle du compte), gardez ce rôle au compte qui porte l'impôt préalable différé de vos autres factures fournisseur et retirez-le aux autres comptes ; puis, si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon et revalidez-la : Kesh réécrit ses lignes différées sur ce compte. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
				{ code }
			);
		default:
			return i18nMsg(
				'reconciliation-failed-supplier-vat-deferred-inconsistent',
				"Le différé de TVA de cette facture fournisseur ne se solde pas (code { $code }) : Kesh ne peut pas écrire l'impôt préalable de ce paiement. Si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
				{ code }
			);
	}
}

/**
 * Story 43-3 (#823, D5) — le refus porte-t-il sur le **compte de l'écart** choisi ? La modale
 * l'affiche alors sous le sélecteur, qui reste ouvert. Cinq causes, dans l'ordre des contrôles
 * de la 43-2 (D9) : le compte de la banque (`VALIDATION_ERROR`,
 * `counterparty_equals_bank_ledger`), introuvable ou archivé (`ACCOUNT_NOT_FOUND`), non
 * imputable (`ACCOUNT_NOT_POSTABLE`), compte de tiers d'une facture du groupe
 * (`SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, `role: "counterparty"`, `accountId` = le compte
 * envoyé, **sans** `bankAccountId`), et l'absence de compte (`RECONCILIATION_GROUP_INVALID`,
 * `difference_account_required`). Dans un groupe, `ACCOUNT_NOT_FOUND` et `ACCOUNT_NOT_POSTABLE`
 * ne viennent que du compte de l'écart : l'écriture se crée avec `enforce_postable = false`
 * pour le reste (43-2). Le cas de configuration (`bankAccountId` présent : le compte de créance
 * d'une facture est celui de la banque) n'en est pas : changer de compte n'y ferait rien.
 */
export function isDifferenceAccountRefusal(
	code: string,
	details: unknown,
	differenceAccountId: number | null,
): boolean {
	switch (code) {
		case 'VALIDATION_ERROR':
			return failureReason(details) === 'counterparty_equals_bank_ledger';
		case 'ACCOUNT_NOT_FOUND':
		case 'ACCOUNT_NOT_POSTABLE':
			return true;
		// Epic 37 (43-2) — le compte de l'écart tenu en devise (`details.accountId` = le compte
		// envoyé) : seul ce compte-là est contrôlé ainsi dans un groupe.
		case 'ACCOUNT_IN_FOREIGN_CURRENCY':
			return differenceAccountId !== null && detailNumber(details, 'accountId') === differenceAccountId;
		case 'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT':
			return isGroupAccountClaimRefusal(details, differenceAccountId);
		case 'RECONCILIATION_GROUP_INVALID':
			return failureReason(details) === 'difference_account_required';
		default:
			return false;
	}
}

/** `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` sur le compte de l'écart envoyé (D9). */
function isGroupAccountClaimRefusal(details: unknown, differenceAccountId: number | null): boolean {
	return (
		differenceAccountId !== null &&
		failureRole(details) === 'counterparty' &&
		detailNumber(details, 'bankAccountId') === null &&
		detailNumber(details, 'accountId') === differenceAccountId
	);
}

/**
 * Libellé traduit d'un `errorCode` de `failed[]`. `details` n'est lu que pour
 * `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, `ACCOUNT_NOT_POSTABLE`, `LATER_FISCAL_YEAR_CLOSED`,
 * `RECONCILIATION_INVOICE_NOT_ELIGIBLE`, `RECONCILIATION_ALREADY_RECONCILED`,
 * `RECONCILIATION_RULE_MASKED`, et, depuis la Story 43-3, `RECONCILIATION_GROUP_INVALID`,
 * `RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE` et, avec le discriminant `group`,
 * `VALIDATION_ERROR` ; depuis la Story 82-5b, `VALIDATION_ERROR` hors groupe (raison
 * `vat_code_on_foreign_counterparty`) et les refus de la TVA dont la branche lit `details` :
 * `CONFIGURATION_REQUIRED` (`role`, `reason`), `VAT_RATE_MISSING_AT_DATE` (`category`),
 * `VAT_CODE_KIND_NOT_AUTOMATED` (`kind`). Un code inconnu — ou un `CONFIGURATION_REQUIRED` sans
 * `details` de TVA reconnus — rend un repli qui cite le code.
 */
export function failedProposalLabel(
	code: string,
	details?: unknown,
	group?: GroupLabelOptions,
): string {
	if (group) {
		const groupLabel = groupAccountLabel(code, details, group.differenceAccountId);
		if (groupLabel !== null) return groupLabel;
	}
	switch (code) {
		case 'ACCOUNT_NOT_FOUND':
			return i18nMsg(
				'reconciliation-failed-account-not-found',
				'Un compte de contrepartie est introuvable ou archivé.'
			);
		// Epic 37, posé dans `failed[]` par le règlement groupé (43-2) : la clé globale, qui nomme
		// la devise (`details.currency`).
		case 'ACCOUNT_IN_FOREIGN_CURRENCY':
			return i18nMsg(
				'error-account-in-foreign-currency',
				'Ce compte est tenu en { $currency } : il ne peut pas servir ici, où Kesh comptabilise en CHF.',
				{ currency: detailString(details, 'currency') ?? '' }
			);
		case 'ACCOUNT_NOT_POSTABLE': {
			const numbers = rejectedAccountNumbers(details);
			if (numbers.length > 0) {
				return i18nMsg(
					'reconciliation-failed-account-not-postable',
					'Compte non imputable : { $numbers }. Un compte de regroupement, de résultat ou de clôture ne reçoit pas d’écriture : choisissez un compte imputable.',
					{ numbers: numbers.join(', ') }
				);
			}
			return i18nMsg(
				'reconciliation-failed-account-not-postable-generic',
				'Un compte de contrepartie n’est pas imputable : un compte de regroupement, de résultat ou de clôture ne reçoit pas d’écriture. Choisissez un compte imputable.'
			);
		}
		// Story 28-4b (#642, AC13) — compte clos (pré-vols R1, R2 de la 28-4a) ; atteignable
		// par une course seulement (compte clos dans un autre onglet). Texte de C-28-4-27.
		case 'BANK_ACCOUNT_CLOSED':
			return i18nMsg(
				'reconciliation-failed-bank-account-closed',
				'Le compte bancaire est clos : il est en lecture seule. Pour y enregistrer une opération, rouvrez d’abord le compte (Administration → Comptes bancaires).'
			);
		// Story 111-9 (#1033) — une facture client ne se règle pas par une transaction de carte de
		// crédit (même code que le dialogue de règlement) ; sans `details` lus.
		case 'SETTLEMENT_ACCOUNT_IS_CREDIT_CARD':
			return i18nMsg(
				'reconciliation-failed-settlement-account-is-credit-card',
				'Une facture client ne se règle pas par une transaction de carte de crédit : rapprochez ce remboursement d’une écriture manuelle.'
			);
		// Story 74-2 (#1596, D7) — un lot sur un compte de prestataire (74-1) : seule une course
		// l'atteint depuis cette page (compte converti pendant l'examen). La clé serveur
		// `error-bank-account-is-provider` parle d'imports et de règlements de facture : non
		// réutilisée (choix C37).
		case 'BANK_ACCOUNT_IS_PROVIDER':
			return i18nMsg(
				'reconciliation-failed-bank-account-is-provider',
				'Ce compte est le solde d’un prestataire de paiement (PayPal, Stripe, Wise) : ses transactions se rapprochent depuis la revue de son prestataire, non depuis cette page.'
			);
		case 'BANK_ACCOUNT_NOT_CONFIGURED':
			return i18nMsg(
				'reconciliation-failed-bank-account-not-configured',
				'Le compte bancaire n’est lié à aucun compte comptable actif : liez-en un dans Administration → Comptes bancaires.'
			);
		case 'BANK_ACCOUNT_NOT_FOUND':
			return i18nMsg('reconciliation-failed-bank-account-not-found', 'Compte bancaire introuvable.');
		case 'BANK_TRANSACTION_NOT_FOUND':
			return i18nMsg(
				'reconciliation-failed-bank-transaction-not-found',
				'Transaction introuvable : elle a été supprimée avec son import, ou n’appartient pas à ce compte bancaire.'
			);
		case 'DATABASE_ERROR':
			return i18nMsg(
				'reconciliation-failed-database-error',
				'Erreur de la base de données : réessayez ; si le problème persiste, contactez le support.'
			);
		case 'FISCAL_YEAR_INVALID':
		case 'RECONCILIATION_FISCAL_YEAR_CLOSED':
			// Les deux codes naissent du même constat — `find_open_covering_date` ne trouve
			// aucun exercice OUVERT couvrant la date —, et le message existant le dit mot pour mot.
			return i18nMsg('error-fiscal-year-invalid', 'Aucun exercice ouvert ne couvre cette date.');
		case 'INTERNAL_ERROR':
			return i18nMsg('error-internal', 'Erreur interne');
		// Story 30-1b (#686, P3 R2) — un compte de l'écriture de règlement désactivé (le compte
		// créanciers de l'achat, ou le compte du grand livre de la banque) : la clé globale.
		case 'INACTIVE_OR_INVALID_ACCOUNTS':
			return i18nMsg('error-inactive-accounts', 'Un ou plusieurs comptes sont archivés ou invalides.');
		case 'INVOICE_NOT_FOUND':
		// Story 30-1b — la facture fournisseur absente ou d'une autre société : même libellé que
		// la facture client (P2 R-L16).
		case 'SUPPLIER_INVOICE_NOT_FOUND':
			return i18nMsg('reconciliation-failed-invoice-not-found', 'Facture introuvable.');
		case 'INVOICE_SALE_ENTRY_MALFORMED':
			return i18nMsg(
				'reconciliation-failed-invoice-sale-entry-malformed',
				'L’écriture de vente de cette facture n’a pas de ligne au compte débiteurs : le règlement ne peut pas être passé.'
			);
		case 'LATER_FISCAL_YEAR_CLOSED': {
			// Story 15-12b (#543) — l'exercice de la transaction est suivi d'un exercice clos
			// (état hérité) : le bilan de celui-ci reprendrait l'écriture. La clé globale
			// `error-later-fiscal-year-closed` porte une phrase entière, trop longue pour une
			// ligne d'échec (choix C100).
			const name = fiscalYearName(details);
			if (name !== null) {
				return i18nMsg(
					'reconciliation-failed-later-fiscal-year-closed',
					'Exercice postérieur « { $name } » clôturé : aucune écriture ne peut être datée avant lui.',
					{ name }
				);
			}
			return i18nMsg(
				'reconciliation-failed-later-fiscal-year-closed-generic',
				'Un exercice postérieur est clôturé : aucune écriture ne peut être datée avant lui.'
			);
		}
		case 'PERIOD_LOCKED':
			return i18nMsg(
				'reconciliation-failed-period-locked',
				'La date de cette transaction tombe dans la période verrouillée : aucune écriture ne peut y être datée (voir le verrou de période).'
			);
		// Story 88-1b (AC-9, AC-13) — un compte de l'écriture est gelé à sa date : le compte et
		// la borne (`details.accountNumber`, `details.frozenThrough`, en date suisse) ; la création
		// est refusée aux deux niveaux, le libellé ne lit pas `level`. Repli générique sans eux.
		case 'ACCOUNT_FROZEN': {
			const account = detailString(details, 'accountNumber');
			const through = detailString(details, 'frozenThrough');
			if (account !== null && through !== null) {
				return i18nMsg(
					'reconciliation-failed-account-frozen',
					"Le compte { $account } est gelé jusqu'au { $through } : aucune écriture ne peut y être datée jusqu'à cette date.",
					{ account, through: formatSwissDate(through) }
				);
			}
			return i18nMsg(
				'reconciliation-failed-account-frozen-generic',
				"Un compte de l'écriture est gelé à la date de cette transaction : aucune écriture ne peut y être datée."
			);
		}
		// Story 84-2 (AC-8, AC-10) — un décompte de TVA déposé : la période
		// (`details.periodStart`, `details.periodEnd`, en date suisse) ; repli
		// générique sans elles. `VAT_PERIOD_FILED` est le cas réel (une
		// acceptation datée d'une période déposée), `VAT_RETURN_FROZEN` défensif.
		case 'VAT_PERIOD_FILED': {
			const start = detailString(details, 'periodStart');
			const end = detailString(details, 'periodEnd');
			if (start !== null && end !== null) {
				return i18nMsg(
					'reconciliation-failed-vat-period-filed',
					'La période de TVA du { $start } au { $end } est déposée : aucune écriture codée ne peut y être datée.',
					{ start: formatSwissDate(start), end: formatSwissDate(end) }
				);
			}
			return i18nMsg(
				'reconciliation-failed-vat-period-filed-generic',
				'Cette date tombe dans une période de TVA déposée : aucune écriture codée ne peut y être datée.'
			);
		}
		// Story 87-7c (AC-2) — une date de valeur d'avant la transition TVA de la facture : le texte du
		// serveur (`error-settlement-before-vat-transition`), par `details.pieceLabel` et `notBefore`.
		case 'VAT_TRANSITION_POSTED_FOR_PIECE': {
			const piece = detailString(details, 'pieceLabel');
			const date = detailString(details, 'notBefore');
			if (piece !== null && date !== null) {
				return i18nMsg(
					'reconciliation-failed-before-vat-transition',
					"La facture { $piece } a été reprise par la transition TVA du { $date }, et cette opération est datée d'avant. Contre-passez d'abord l'écriture de transition de cette facture, puis enregistrez l'opération à sa vraie date.",
					{ piece, date: formatSwissDate(date) }
				);
			}
			return i18nMsg(
				'reconciliation-failed-before-vat-transition-generic',
				"Une facture a été reprise par une transition TVA, et cette opération est datée d'avant. Contre-passez d'abord l'écriture de transition de cette facture, puis enregistrez l'opération à sa vraie date."
			);
		}
		case 'VAT_RETURN_FROZEN': {
			const start = detailString(details, 'periodStart');
			const end = detailString(details, 'periodEnd');
			if (start !== null && end !== null) {
				return i18nMsg(
					'reconciliation-failed-vat-return-frozen',
					'Cette écriture est comptée dans le décompte de TVA déposé du { $start } au { $end } : elle ne se modifie plus.',
					{ start: formatSwissDate(start), end: formatSwissDate(end) }
				);
			}
			return i18nMsg(
				'reconciliation-failed-vat-return-frozen-generic',
				'Cette écriture est comptée dans un décompte de TVA déposé : elle ne se modifie plus.'
			);
		}
		// Story tva4b-6 (AC-5) — les sept refus d'une proposition `vat_liability` (tva4b-4,
		// `reconciliation_vat.rs`). Les cinq propres au décompte le nomment par `details.vatReturnId`
		// (C-4-22), forme générique sans lui ; les deux communs à toute cible passent par
		// `vatLiabilityPhrases` (C-6-14) ou réemploient le texte serveur.
		case 'VAT_RETURN_NOT_FOUND':
			return i18nMsg('error-vat-return-not-found', 'Ce décompte de TVA n’existe pas.');
		case 'VAT_RETURN_NOT_FILED': {
			const id = detailNumber(details, 'vatReturnId');
			return id !== null
				? i18nMsg(
						'reconciliation-failed-vat-return-not-filed',
						'Le décompte TVA n° { $id } n’est pas déposé : seul le paiement d’un décompte déposé se rapproche.',
						{ id }
					)
				: i18nMsg(
						'reconciliation-failed-vat-return-not-filed-generic',
						'Ce décompte TVA n’est pas déposé : seul le paiement d’un décompte déposé se rapproche.'
					);
		}
		// Revue de code P1 (L7) — le serveur ne refuse que l'absence de montant (la référence RF est
		// facultative, `vat_liabilities.rs`, `eligibilite`).
		case 'VAT_PAYMENT_NOT_CONFIRMED': {
			const id = detailNumber(details, 'vatReturnId');
			return id !== null
				? i18nMsg(
						'reconciliation-failed-vat-payment-not-confirmed',
						'Le montant du décompte TVA n° { $id } n’est pas confirmé : confirmez-le depuis le décompte, puis rechargez la liste.',
						{ id }
					)
				: i18nMsg(
						'reconciliation-failed-vat-payment-not-confirmed-generic',
						'Le montant de ce décompte TVA n’est pas confirmé : confirmez-le depuis le décompte, puis rechargez la liste.'
					);
		}
		case 'VAT_RETURN_NOTHING_DUE': {
			const id = detailNumber(details, 'vatReturnId');
			return id !== null
				? i18nMsg(
						'reconciliation-failed-vat-return-nothing-due',
						'Le décompte TVA n° { $id } ne laisse rien à payer ni à recevoir : aucun paiement ne s’y rapproche.',
						{ id }
					)
				: i18nMsg(
						'reconciliation-failed-vat-return-nothing-due-generic',
						'Ce décompte TVA ne laisse rien à payer ni à recevoir : aucun paiement ne s’y rapproche.'
					);
		}
		case 'VAT_RETURN_PAID': {
			const id = detailNumber(details, 'vatReturnId');
			const entry = detailNumber(details, 'paymentEntryId');
			return id !== null && entry !== null
				? i18nMsg(
						'reconciliation-failed-vat-return-paid',
						'Le paiement du décompte TVA n° { $id } est déjà rapproché (écriture n° { $entry }) : annulez d’abord ce rapprochement.',
						{ id, entry }
					)
				: i18nMsg(
						'reconciliation-failed-vat-return-paid-generic',
						'Le paiement de ce décompte TVA est déjà rapproché : annulez d’abord ce rapprochement.'
					);
		}
		// Story 87-5b (AC-7) — les deux refus propres à un acompte (87-5a, `reconciliation_vat.rs`) :
		// `details: null` pour l'introuvable, `{ vatInstalmentId, paymentEntryId }` pour le payé, que
		// la phrase n'a pas besoin de citer.
		case 'VAT_INSTALMENT_NOT_FOUND':
			return i18nMsg('reconciliation-failed-vat-instalment-not-found', 'L’acompte de TVA n’existe plus.');
		case 'VAT_INSTALMENT_PAID':
			return i18nMsg('reconciliation-failed-vat-instalment-paid', 'Cet acompte de TVA est déjà payé.');
		case 'VAT_LIABILITY_NO_LONGER_MATCHES':
			return vatLiabilityPhrases(detailTarget(details)).noLongerMatches();
		// `details` nul (C-4-22) : le texte serveur de tva4b-1, qui nomme le rôle du compte, non la cible.
		case 'VAT_SETTLEMENT_ACCOUNT_MISSING':
			return i18nMsg(
				'error-vat-settlement-account-missing',
				'Aucun compte de décompte TVA utilisable : désignez un compte actif et imputable au rôle « Décompte TVA » dans le plan comptable.'
			);
		case 'PROJECT_ARCHIVED':
			return i18nMsg('reconciliation-failed-project-archived', 'Le compte analytique est archivé.');
		case 'PROJECT_NOT_FOUND':
			return i18nMsg('reconciliation-failed-project-not-found', 'Compte analytique introuvable.');
		case 'RECONCILIATION_ALREADY_RECONCILED':
			// Story 27-4 (C-27-4-8) — `race_during_update` : changée pendant le traitement, peut-être
			// supprimée ; « déjà réconciliée » serait faux.
			if (failureReason(details) === 'race_during_update') {
				return i18nMsg(
					'reconciliation-failed-changed-during-batch',
					'La transaction a été modifiée pendant le traitement — rapprochée, rejetée ou supprimée par une autre opération.'
				);
			}
			return i18nMsg(
				'reconciliation-errors-already-reconciled',
				'Cette transaction est déjà réconciliée.'
			);
		// Story 74-2 (#1596, D7) — la réception d'un versement de prestataire déjà comptabilisée ;
		// `details.journalEntryId` (l'écriture du versement) n'est pas lu : le remède est le même.
		case 'RECONCILIATION_ALREADY_POSTED_BY_PROVIDER':
			return i18nMsg(
				'reconciliation-failed-already-posted-by-provider',
				'La réception de ce versement est déjà comptabilisée par l’écriture de son versement, passée par la revue de son prestataire : rattachez la transaction à cette écriture (« Rattacher à une écriture existante ») au lieu d’en passer une seconde.'
			);
		// #2370 — une écriture semblable que la demande ne nommait pas ; `details.journalEntryIds` n'est
		// pas lu : la ligne relue porte l'avertissement et les montre au rattachement.
		case 'RECONCILIATION_POSSIBLY_ALREADY_BOOKED':
			return i18nMsg(
				'reconciliation-failed-possibly-already-booked',
				'Rien n’a été enregistré : une écriture qui ressemble à cette transaction existe déjà. Si c’est le même mouvement, rattachez la transaction à cette écriture (« Rattacher à une écriture existante »). Sinon, refaites le geste depuis sa ligne et confirmez.'
			);
		case 'RECONCILIATION_ALREADY_REJECTED':
			return i18nMsg(
				'reconciliation-failed-already-rejected',
				'Cette transaction a déjà été rejetée : elle n’est plus proposée. Son rejet s’annule depuis le détail de son import (Importer des relevés).'
			);
		case 'RECONCILIATION_CURRENCY_MISMATCH':
			return i18nMsg(
				'reconciliation-failed-currency-mismatch',
				'Seules les transactions en CHF peuvent être rapprochées d’une facture ou d’une règle.'
			);
		case 'RECONCILIATION_INVOICE_NOT_ELIGIBLE': {
			const reason = failureReason(details);
			if (reason === 'payment_date_before_invoice_date') {
				// Story 30-1b — la tolérance est lue sur `details.tolerance_days` (1 jour pour une
				// facture client, 7 pour une facture fournisseur) ; repli 1. Deux clés et non un
				// sélecteur Fluent : le serveur pré-résout les messages sans argument, un
				// `{ $days -> … }` n'atteindrait pas l'écran. Côté client, le libellé ne nomme
				// aucun nombre (Story 116-1) : la borne est d'un jour, d'un mois pour un loyer, et
				// `tolerance_days` ne dit que la première. Il est cité au manuel.
				const days = toleranceDays(details);
				if (days === 1) {
					return i18nMsg(
						'reconciliation-failed-payment-before-invoice',
						'Le paiement est daté trop tôt avant la facture : il ne peut pas la régler.'
					);
				}
				return i18nMsg(
					'reconciliation-failed-payment-before-invoice-days',
					'Le paiement est daté de plus de { $days } jours avant la facture : il ne peut pas la régler.',
					{ days }
				);
			}
			// Story 30-1b (#686, AC-b6) — la facture fournisseur est dans un lot de paiement en
			// cours. fix-2348 (#2348) — le geste dépend de ce que la banque a débité (une ligne par
			// facture, ou une pour tout le lot) : le libellé met en garde et renvoie au manuel.
			if (reason === 'supplier_invoice_in_payment_batch') {
				return i18nMsg(
					'reconciliation-failed-supplier-invoice-in-batch',
					"Cette facture fournisseur figure dans un lot de paiement en cours. Tant que la banque n'a pas exécuté ce lot, vérifiez que ce débit n'a pas déjà payé une de ses factures : elle serait payée deux fois. La marche à suivre est au manuel, « Quel geste pour quel paiement »."
				);
			}
			// Story 87-9 — la facture a changé pendant le traitement (une transition TVA, un autre
			// règlement) : rien n'est écrit, il suffit de refaire le geste. Le règlement groupé retire
			// la facture de sa liste (`GroupSettlementModal`, `RETIRER_SUR`) : son texte dit de la rajouter.
			if (reason === 'race_during_update') {
				if (group) {
					return i18nMsg(
						'reconciliation-failed-invoice-changed-group',
						"La facture a été modifiée pendant le traitement : rien n'a été enregistré, et elle a été retirée de la liste. Ajoutez-la de nouveau, puis recommencez."
					);
				}
				return i18nMsg(
					'reconciliation-failed-invoice-changed',
					"La facture a été modifiée pendant le traitement : la transaction n'a pas été rapprochée. Recommencez."
				);
			}
			return i18nMsg(
				'reconciliation-errors-invoice-not-eligible',
				"Cette facture n'est pas éligible à la réconciliation."
			);
		}
		// Story 30-1b (#686, AC-b6) — le règlement fournisseur est binaire : le débit doit
		// égaler le TTC de la facture.
		case 'RECONCILIATION_AMOUNT_MISMATCH':
			return i18nMsg(
				'reconciliation-failed-amount-mismatch',
				'Le montant de la transaction diffère du total de la facture fournisseur : un paiement fournisseur règle le total exact.'
			);
		// Story 30-1b (#686, AC-b6 (d)) — une AUTRE facture du même montant est dans un lot en
		// cours sur ce compte : ce débit est peut-être le paiement de ce lot. Même libellé que
		// ci-dessus : une mise en garde et le renvoi au manuel, sans geste (fix-2348).
		case 'RECONCILIATION_SUPPLIER_PAYMENT_HOLD':
			return i18nMsg(
				'reconciliation-failed-supplier-payment-hold',
				"Une autre facture fournisseur de ce montant figure dans un lot de paiement en cours sur ce compte. Tant que la banque n'a pas exécuté ce lot, vérifiez que ce débit n'a pas déjà payé une de ses factures : elle serait payée deux fois. La marche à suivre est au manuel, « Quel geste pour quel paiement »."
			);
		// Story 30-1b (#686, AC-b17) — une facture défend la règle : l'accepter compterait la
		// charge (ou le produit) deux fois. La raison dit laquelle. Pour un lot en cours et une
		// facture payée de quelques centimes en trop, le libellé renvoie au manuel (fix-2348, #2348).
		// Ailleurs, « Écriture manuelle » (geste rebaptisé par la 34-3) n'est conseillée que si la
		// transaction ne règle aucune facture saisie : elle laisserait la facture due.
		case 'RECONCILIATION_RULE_MASKED': {
			const reason = failureReason(details);
			if (reason === 'payment_batch') {
				return i18nMsg(
					'reconciliation-failed-rule-masked-payment-batch',
					"La règle n’est pas appliquée : une facture fournisseur de ce montant figure dans un lot de paiement en cours sur ce compte. Tant que la banque n'a pas exécuté ce lot, vérifiez que ce débit n'a pas déjà payé une de ses factures : elle serait payée deux fois. La marche à suivre est au manuel, « Quel geste pour quel paiement »."
				);
			}
			if (reason === 'invoice_candidate') {
				return i18nMsg(
					'reconciliation-failed-rule-masked-invoice-candidate',
					'La règle n’est pas appliquée : une facture fournisseur validée correspond à cette transaction. Rechargez la page et acceptez la facture proposée si ce débit la règle. N’utilisez « Écriture manuelle » que si ce débit ne règle aucune facture saisie.'
				);
			}
			if (reason === 'invoice_slightly_overpaid') {
				return i18nMsg(
					'reconciliation-failed-rule-masked-overpaid',
					"La règle n’est pas appliquée : une facture client que ce paiement dépasse de quelques centimes lui correspond. La marche à suivre est au manuel, « Quel geste pour quel paiement »."
				);
			}
			// Story 120-1 (#2092) — la référence QR du paiement désigne cette facture, quel que soit
			// son état : le libellé la nomme, sans conseiller de geste.
			if (reason === 'invoice_designated_by_reference') {
				return i18nMsg(
					'reconciliation-failed-rule-masked-designated',
					'La règle n’est pas appliquée : ce paiement porte la référence QR de la facture { $invoice }. Rechargez la page et vérifiez à quoi il correspond.',
					{ invoice: detailString(details, 'invoiceNumber') ?? `#${detailNumber(details, 'invoiceId') ?? ''}` }
				);
			}
			return i18nMsg(
				'reconciliation-failed-rule-masked',
				'La règle n’est pas appliquée : une facture correspond à cette transaction. Rechargez la page et traitez la facture. N’utilisez « Écriture manuelle » que si cette transaction ne règle aucune facture saisie.'
			);
		}
		case 'RECONCILIATION_OVERPAYMENT':
			return i18nMsg(
				'reconciliation-failed-overpayment',
				'Le montant de la transaction dépasse le reste dû de la facture.'
			);
		case 'RECONCILIATION_RULE_MISMATCH':
			return i18nMsg(
				'reconciliation-failed-rule-mismatch',
				'Le compte de contrepartie de la règle a changé : rechargez la page.'
			);
		case 'RECONCILIATION_RULE_NO_LONGER_MATCHES':
			return i18nMsg(
				'reconciliation-failed-rule-no-longer-matches',
				'La règle ne correspond plus à cette transaction : elle a été modifiée entre-temps.'
			);
		case 'RECONCILIATION_RULE_NOT_FOUND':
			return i18nMsg('reconciliation-failed-rule-not-found', 'Règle introuvable ou désactivée.');
		case 'RECONCILIATION_SCORE_TOO_LOW':
			return i18nMsg(
				'reconciliation-failed-score-too-low',
				'La facture ne correspond pas assez à la transaction pour être rapprochée.'
			);
		case 'RECONCILIATION_SPLIT_IMBALANCE':
			return i18nMsg(
				'reconciliation-split-error-imbalance',
				"L'éclatement n'équilibre pas le montant de la transaction."
			);
		case 'RECONCILIATION_TRANSACTION_NOT_CREDIT':
			return i18nMsg(
				'reconciliation-failed-transaction-not-credit',
				'Cette transaction n’est pas une entrée d’argent (débit ou montant nul) : elle ne peut pas régler une facture client.'
			);
		// Story 30-1b (#686, AC-b7) — le symétrique fournisseur.
		case 'RECONCILIATION_TRANSACTION_NOT_DEBIT':
			return i18nMsg(
				'reconciliation-failed-transaction-not-debit',
				'Cette transaction n’est pas une sortie d’argent (crédit ou montant nul) : elle ne peut pas régler une facture fournisseur.'
			);
		case 'RECONCILIATION_TRANSACTION_NOT_PENDING':
			return i18nMsg(
				'reconciliation-failed-transaction-not-pending',
				'Cette transaction n’est plus en attente de rapprochement.'
			);
		case 'ROUNDING_ACCOUNT_NOT_CONFIGURED':
			return i18nMsg(
				'error-rounding-account-not-configured',
				"Ce paiement solde la facture au centime, mais aucun compte de différences d'arrondi utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation."
			);
		// Story 67-1b (#401, AC 3) — les deux codes de la 67-1a (frais de rappel encaissés).
		case 'RECONCILIATION_FEE_AMOUNT_NOT_EXACT':
			return i18nMsg(
				'reconciliation-failed-fee-amount-not-exact',
				'Le montant n’est ni le reste dû de la facture, ni le reste dû plus ses frais de rappel non encaissés : enregistrez le règlement depuis la fiche de la facture.'
			);
		case 'DUNNING_FEE_ACCOUNT_NOT_CONFIGURED': {
			// Au groupe, `details.fees` (la part qui irait au produit) ; à l'unitaire, `details`
			// porte `amountDue`, `dunningFees` et `transactionAmount`, que le libellé ne lit pas.
			const fees = detailString(details, 'fees');
			if (fees !== null) {
				return i18nMsg(
					'reconciliation-failed-dunning-fee-account-not-configured-fees',
					'Ce paiement comprend { $fees } de frais de rappel, mais aucun compte de produit des frais de rappel utilisable n’est désigné : un administrateur doit en désigner un dans Paramètres → Rappels débiteurs.',
					{ fees }
				);
			}
			return i18nMsg(
				'reconciliation-failed-dunning-fee-account-not-configured',
				'Ce paiement comprend des frais de rappel, mais aucun compte de produit des frais de rappel utilisable n’est désigné : un administrateur doit en désigner un dans Paramètres → Rappels débiteurs.'
			);
		}
		case 'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT':
			// Story 15-6b (#474) : l'écriture serait `D 1100 / C 1100`. Le remède suit le compte
			// en cause : un compte désigné (`rounding`, `vat_payable` depuis la Story 87-2a,
			// `vat_recoverable` et `vat_payable` côté créanciers depuis la Story 87-2b,
			// `dunning_fee_income`) renvoie à ses réglages ; la contrepartie (`counterparty`), côté
			// créanciers (`claim: payable`) ou débiteurs, renvoie au compte de banque.
			if (failureRole(details) === 'rounding') {
				return i18nMsg(
					'reconciliation-failed-rounding-account-is-claim-account',
					'Le compte d’arrondi désigné est le compte débiteurs de la facture : un administrateur doit en désigner un autre dans Administration → Facturation.'
				);
			}
			// Story 87-2a (AC-18) — le compte de TVA due désigné, qui recevrait le transfert d'une
			// facture en contre-prestations reçues, est le compte de créance de la facture : remède
			// aux réglages de facturation (sans « choisissez « Aucune » », aucun code n'est choisi).
			if (failureRole(details) === 'vat_payable' && failureClaim(details) === 'receivable') {
				return i18nMsg(
					'reconciliation-failed-vat-payable-account-is-claim-account',
					'Le compte de TVA due désigné est le compte débiteurs de la facture : un administrateur doit en désigner un autre dans Administration → Facturation.'
				);
			}
			// Story 67-1b (#401, AC 3) — le compte de produit des frais de rappel désigné est
			// le compte de créance de la facture : remède aux réglages des rappels.
			if (failureRole(details) === 'dunning_fee_income') {
				return i18nMsg(
					'reconciliation-failed-dunning-fee-account-is-claim-account',
					'Le compte de produit des frais de rappel désigné est le compte débiteurs de la facture : un administrateur doit en désigner un autre dans Paramètres → Rappels débiteurs.'
				);
			}
			// Story 87-2b (AC-15, C-2b-12) — les comptes de TVA désignés qui recevraient le
			// transfert du paiement d'une facture fournisseur en contre-prestations reçues (l'impôt
			// préalable ; la TVA due d'une acquisition) sont le compte créanciers de la facture :
			// remède aux réglages de facturation, non au compte de banque. Avant le test
			// `claim === 'payable'`, qui ne vise plus que la contrepartie.
			if (failureRole(details) === 'vat_recoverable') {
				return i18nMsg(
					'reconciliation-failed-vat-recoverable-account-is-payable-account',
					'Le compte d’impôt préalable désigné est le compte créanciers de la facture : un administrateur doit en désigner un autre dans Administration → Facturation.'
				);
			}
			if (failureRole(details) === 'vat_payable' && failureClaim(details) === 'payable') {
				return i18nMsg(
					'reconciliation-failed-vat-payable-account-is-payable-account',
					'Le compte de TVA due désigné est le compte créanciers de la facture : un administrateur doit en désigner un autre dans Administration → Facturation.'
				);
			}
			// Story 30-1b (P1 R6) — pour une facture fournisseur, la dette est au compte
			// créanciers (`details.claim = "payable"`) ; la contrepartie (`counterparty`) seule
			// depuis la Story 87-2b.
			if (failureClaim(details) === 'payable') {
				return i18nMsg(
					'reconciliation-failed-counterparty-is-payable-account',
					'Le compte bancaire est lié au compte créanciers de la facture : reliez-le à son propre compte de banque.'
				);
			}
			return i18nMsg(
				'reconciliation-failed-counterparty-is-claim-account',
				'Le compte bancaire est lié au compte débiteurs de la facture : reliez-le à son propre compte de banque.'
			);
		case 'VALIDATION_ERROR':
			// Story 82-5b (AC-4, C-82-5-41) — un code TVA choisi sur une contrepartie tenue en devise
			// (82-5a, C-82-5-30) : le remède ; toute autre raison garde « Erreur de validation ».
			if (failureReason(details) === 'vat_code_on_foreign_counterparty') {
				return i18nMsg(
					'reconciliation-failed-vat-code-on-foreign-counterparty',
					'Ce compte de contrepartie est tenu en devise : Kesh n’y code pas la TVA. Pour une vente, choisissez un compte de contrepartie en francs, qui peut porter son code ; « Aucune » ne convient qu’à une opération sans TVA.'
				);
			}
			return i18nMsg('error-validation', 'Erreur de validation');
		// Story 82-5b (AC-4, C-82-5-34) — les refus du code TVA d'une acceptation (82-5a AC-6).
		case 'CONFIGURATION_REQUIRED': {
			// Story 87-2a (AC-12, AC-18) — le compte de TVA du transfert d'un règlement en
			// contre-prestations reçues (`details.context === 'vat_transfer'`) : aucun code n'est
			// choisi par l'utilisateur, le remède « choisissez « Aucune » » de 82-5a serait faux.
			if (detailString(details, 'context') === 'vat_transfer') {
				return failureRole(details) === 'VatRecoverable'
					? i18nMsg(
							'reconciliation-failed-vat-transfer-account-recoverable',
							'Le compte d’impôt préalable désigné est absent, archivé ou n’accepte pas d’écriture : un administrateur doit en désigner un dans Administration → Facturation.'
						)
					: i18nMsg(
							'reconciliation-failed-vat-transfer-account-payable',
							'Le compte de TVA due désigné est absent, archivé ou n’accepte pas d’écriture : un administrateur doit en désigner un dans Administration → Facturation.'
						);
			}
			const label = vatAccountLabel(failureRole(details), failureReason(details));
			if (label !== null) return label;
			break;
		}
		// Story 87-2a (AC-12, AC-18) — le différé de TVA d'une facture en contre-prestations reçues
		// ne se solde pas : le code lisible (`details.vatCode`).
		case 'VAT_DEFERRED_BALANCE_INCONSISTENT':
			// Story 87-2b (revue d'intégration, M-1) — une facture fournisseur (`details.supplierInvoiceId`) :
			// le geste est « payer », et le refus `grouped_settlement` n'existe pas de ce côté ; le remède
			// est celui du texte du serveur (`supplier-invoices-pay-vat-deferred-inconsistent`).
			// Story 87-6a2 (AC-1) — le remède suit `details.reason`, comme le texte du serveur (87-6a1,
			// AC-1, `texte_differe_incoherent`) : six motifs côté client, quatre côté fournisseur
			// (`grouped_settlement` et `wrong_side` ne s'y produisent pas) ; un motif absent ou inconnu
			// rend le texte général de la pièce.
			if (detailNumber(details, 'supplierInvoiceId') !== null) {
				return supplierVatDeferredInconsistentLabel(
					detailString(details, 'reason'),
					detailString(details, 'vatCode') ?? '?'
				);
			}
			return invoiceVatDeferredInconsistentLabel(
				detailString(details, 'reason'),
				detailString(details, 'vatCode') ?? '?'
			);
		// Story 87-2a (AC-18) — un compte désigné retypé (`details.rejected[0]`, la forme de
		// `WrongTypeDesignatedAccounts::details`) ; un refus de RÔLE porte `expectedRole`.
		case 'DESIGNATED_ACCOUNT_WRONG_TYPE': {
			const rejet = firstRejected(details);
			const account = detailString(rejet, 'accountNumber') ?? '?';
			if (detailString(rejet, 'expectedRole') !== null) {
				return i18nMsg(
					'reconciliation-failed-designated-account-wrong-role',
					'Le compte { $account } désigné dans les réglages ne porte pas le rôle de compte de TVA qu’exige son réglage : un administrateur doit le corriger dans Administration → Facturation.',
					{ account }
				);
			}
			return i18nMsg(
				'reconciliation-failed-designated-account-wrong-type',
				'Le compte { $account } désigné dans les réglages n’a plus le type que son réglage exige : un administrateur doit le corriger dans Administration → Facturation.',
				{ account }
			);
		}
		case 'VAT_RATE_MISSING_AT_DATE': {
			const category = detailString(details, 'category');
			if (category !== null) {
				return i18nMsg(
					'reconciliation-failed-vat-rate-missing',
					'Aucun taux de TVA de la catégorie { $category } à la date de la transaction : ajoutez le taux dans Paramètres → TVA, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.',
					{ category: vatCategoryLabel(category) }
				);
			}
			return i18nMsg(
				'reconciliation-failed-vat-rate-missing-generic',
				'Aucun taux de TVA de ce code à la date de la transaction : ajoutez le taux dans Paramètres → TVA, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
			);
		}
		case 'VAT_CODE_KIND_NOT_AUTOMATED': {
			const kind = detailString(details, 'kind');
			if (kind !== null) {
				return i18nMsg(
					'reconciliation-failed-vat-kind-not-automated',
					'Un code TVA du genre « { $kind } » ne s’écrit pas par une acceptation : choisissez un autre code. Une écriture sans code ne compte pas au décompte.',
					{ kind: kindLabel(kind) }
				);
			}
			return i18nMsg(
				'reconciliation-failed-vat-kind-not-automated-generic',
				'Ce code TVA (acquisition ou correction) ne s’écrit pas par une acceptation : choisissez un autre code. Une écriture sans code ne compte pas au décompte.'
			);
		}
		// Les onze refus de fond d'une écriture codée (81-4b, rang 6 bis de 81-1c compris) :
		// `details.line` / `group` n'ont pas de sens dans une proposition, ils ne sont pas lus.
		case 'VAT_CODE_NOT_FOUND':
			return i18nMsg(
				'reconciliation-failed-vat-code-not-found',
				'Le code TVA choisi est inconnu ou a été supprimé : rechargez la page et choisissez un autre code, ou « Aucune » pour une opération sans TVA.'
			);
		case 'VAT_CODE_INACTIVE':
			return i18nMsg(
				'reconciliation-failed-vat-code-inactive',
				'Le code TVA est désactivé : choisissez un autre code, ou « Aucune » pour une opération sans TVA, ou corrigez le code TVA par défaut du compte.'
			);
		case 'VAT_CODE_NOT_REGISTERED':
			return i18nMsg(
				'reconciliation-failed-vat-code-not-registered',
				'La société n’est pas assujettie à la TVA à cette date, ou l’année n’est pas réglée. Si elle est assujettie, réglez d’abord l’inscription et l’année dans Paramètres → TVA ; sinon, choisissez un code hors champ ou de vente non imposable, ou « Aucune ».'
			);
		case 'VAT_CODE_NOT_VALID_FOR_METHOD':
			if (detailString(details, 'reason') === 'deferred_document') return pieceEnAttenteEnTdfn();
			return i18nMsg(
				'reconciliation-failed-vat-code-not-valid-for-method',
				'Ce code TVA n’est pas valide pour la méthode de décompte de l’année : pour une vente en TDFN ou au taux forfaitaire, choisissez le code de son activité ; sinon, un code valide pour cette méthode, ou corrigez le code TVA par défaut du compte. « Aucune » ne convient qu’à une opération sans TVA.'
			);
		case 'VAT_TAX_LINE_NOT_ALLOWED':
			if (detailString(details, 'reason') === 'deferred_document') return pieceEnAttenteEnTdfn();
			return i18nMsg(
				'reconciliation-failed-vat-tax-line-not-allowed',
				'La méthode de décompte de l’année (TDFN ou taux forfaitaire) n’admet pas de ligne de TVA : pour une vente, choisissez le code de son activité, qui l’écrit TVA comprise ; pour un achat ordinaire, « Aucune » ; ou corrigez le code TVA par défaut du compte.'
			);
		case 'VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT':
			return i18nMsg(
				'reconciliation-failed-vat-tax-line-not-on-vat-account',
				'Le compte de TVA désigné n’est pas un compte de TVA : un administrateur doit le corriger dans Administration → Facturation, ou choisissez « Aucune » pour une opération sans TVA.'
			);
		case 'VAT_TAX_LINE_JURISDICTION_MISMATCH':
			return i18nMsg(
				'reconciliation-failed-vat-tax-line-jurisdiction-mismatch',
				'Le compte de TVA désigné est un compte de TVA étrangère : un administrateur doit désigner un compte de TVA suisse dans Administration → Facturation, ou choisissez « Aucune » pour une opération sans TVA.'
			);
		case 'VAT_BASE_LINE_ON_VAT_ACCOUNT':
			return i18nMsg(
				'reconciliation-failed-vat-base-line-on-vat-account',
				'Le compte de contrepartie est un compte de TVA : il ne porte pas de code TVA. Choisissez « Aucune ».'
			);
		case 'VAT_SALE_CODE_ON_EXPENSE_DEBIT':
			return i18nMsg(
				'reconciliation-failed-vat-sale-code-on-expense-debit',
				'Un code de vente ne s’emploie pas sur une charge : choisissez un code d’achat, ou « Aucune ».'
			);
		case 'VAT_GROUP_MIXED_CODES':
			return i18nMsg(
				'reconciliation-failed-vat-group-mixed-codes',
				'Les lignes codées de l’écriture porteraient des codes différents : choisissez un seul code, ou « Aucune » pour une opération sans TVA.'
			);
		case 'VAT_TAX_LINE_WITHOUT_BASE':
			return i18nMsg(
				'reconciliation-failed-vat-tax-line-without-base',
				'La ligne de TVA de l’écriture n’aurait pas de ligne de base : Kesh ne l’écrit pas ainsi. Une écriture sans code ne compte pas au décompte.'
			);
		// Story 43-3 (#823, AC4) — les deux codes neufs du règlement groupé (Story 43-2).
		case 'RECONCILIATION_GROUP_INVALID': {
			const reason = failureReason(details);
			if (reason === 'too_few') {
				return i18nMsg(
					'reconciliation-failed-group-too-few',
					"Une facture seule ne se règle ainsi que si le relevé en diffère. La marche à suivre est au manuel, « Quel geste pour quel paiement »."
				);
			}
			if (reason === 'too_many') {
				return i18nMsg(
					'reconciliation-failed-group-too-many',
					'Un règlement de plusieurs factures en compte au plus { $max }.',
					{ max: MAX_GROUP_INVOICES }
				);
			}
			if (reason === 'duplicate') {
				return i18nMsg(
					'reconciliation-failed-group-duplicate',
					'La même facture figure deux fois dans le règlement.'
				);
			}
			if (reason === 'difference_account_required') {
				return i18nMsg(
					'reconciliation-failed-group-difference-account-required',
					'Choisissez le compte de l’écart.'
				);
			}
			return i18nMsg(
				'reconciliation-failed-group-invalid',
				'Ce règlement de plusieurs factures n’est pas valable.'
			);
		}
		case 'RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE': {
			const max = detailString(details, 'maxDifference');
			if (max !== null) {
				return i18nMsg(
					'reconciliation-failed-group-difference-too-large',
					'L’écart entre la transaction et les factures dépasse le plafond admis ({ $max }).',
					{ max }
				);
			}
			return i18nMsg(
				'reconciliation-failed-group-difference-too-large-generic',
				'L’écart entre la transaction et les factures dépasse le plafond admis.'
			);
		}
		// Story 37-3b (reçu de la 37-3a, AC-5) — refus propres aux devises, rendus par
		// `fx_failed_proposal` : le rapprochement passe en CHF.
		case 'ACCOUNT_REQUIRES_CURRENCY':
			return i18nMsg(
				'reconciliation-failed-account-requires-currency',
				'Le compte de contrepartie est tenu en devise : un rapprochement passe en CHF. Choisissez un compte en CHF, ou passez l’écriture en devise depuis le journal.'
			);
		case 'FX_MULTIPLE_CURRENCIES':
			return i18nMsg(
				'reconciliation-failed-fx-multiple-currencies',
				'L’écriture porterait deux devises étrangères : une écriture n’en porte qu’une.'
			);
		case 'ENTRY_IS_FX_REVALUATION':
			return i18nMsg(
				'reconciliation-failed-fx-revaluation',
				'L’écriture visée est une réévaluation des comptes en devise : elle ne se modifie pas.'
			);
		case 'MULTI_CURRENCY_DISABLED':
		case 'RATE_UNAVAILABLE':
		case 'FX_ACCOUNT_IN_CHF':
		case 'FX_CURRENCY_MISMATCH':
		case 'FX_RATE_NOT_AFC':
			return fxRefusalMessage(
				code,
				details && typeof details === 'object' ? (details as Record<string, unknown>) : undefined,
				''
			);
		// #1294 : la partie en devise de la ligne, rejugée par le dépôt.
		case 'FX_LINE_ROUNDS_TO_ZERO':
		case 'FX_VALUE_OUT_OF_RANGE':
		case 'FX_AMOUNT_MISMATCH':
			return foreignProblemMessage(code);
		default:
			break;
	}
	// Le repli : un code inconnu, ou un `CONFIGURATION_REQUIRED` sans `details` de TVA reconnus.
	return i18nMsg('reconciliation-failed-unknown', 'Refus non reconnu ({ $code }).', { code });
}

/**
 * Story 82-5b (AC-4, C-82-5-35) — le refus `CONFIGURATION_REQUIRED` d'un compte de TVA (82-5a,
 * décision C-82-0-5 : le compte désigné aux réglages de facturation, contrôlé par son rôle), par
 * côté (`VatPayable` : TVA due ; `VatRecoverable` : impôt préalable) et par motif
 * (`not_configured`, `wrong_role`, `account_unusable` ; absent ou inconnu : le côté seul).
 * `null` pour tout autre rôle (aucun `details` de TVA reconnu) : le repli.
 */
function vatAccountLabel(role: string | null, reason: string | null): string | null {
	if (role === 'VatPayable') {
		switch (reason) {
			case 'not_configured':
				return i18nMsg(
					'reconciliation-failed-vat-account-payable-not-configured',
					'Aucun compte de TVA due n’est désigné : un administrateur doit le désigner dans Administration → Facturation, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
				);
			case 'wrong_role':
				return i18nMsg(
					'reconciliation-failed-vat-account-payable-wrong-role',
					'Le compte de TVA due désigné n’a pas le rôle de compte de TVA due : un administrateur doit en désigner un dans Administration → Facturation, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
				);
			case 'account_unusable':
				return i18nMsg(
					'reconciliation-failed-vat-account-payable-unusable',
					'Le compte de TVA due désigné est archivé ou n’accepte pas d’écriture : un administrateur doit en désigner un autre dans Administration → Facturation, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
				);
			default:
				return i18nMsg(
					'reconciliation-failed-vat-account-payable',
					'Le compte de TVA due n’est pas utilisable : un administrateur doit le désigner dans Administration → Facturation, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
				);
		}
	}
	if (role === 'VatRecoverable') {
		switch (reason) {
			case 'not_configured':
				return i18nMsg(
					'reconciliation-failed-vat-account-recoverable-not-configured',
					'Aucun compte d’impôt préalable n’est désigné : un administrateur doit le désigner dans Administration → Facturation, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
				);
			case 'wrong_role':
				return i18nMsg(
					'reconciliation-failed-vat-account-recoverable-wrong-role',
					'Le compte d’impôt préalable désigné n’a pas le rôle de compte d’impôt préalable : un administrateur doit en désigner un dans Administration → Facturation, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
				);
			case 'account_unusable':
				return i18nMsg(
					'reconciliation-failed-vat-account-recoverable-unusable',
					'Le compte d’impôt préalable désigné est archivé ou n’accepte pas d’écriture : un administrateur doit en désigner un autre dans Administration → Facturation, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
				);
			default:
				return i18nMsg(
					'reconciliation-failed-vat-account-recoverable',
					'Le compte d’impôt préalable n’est pas utilisable : un administrateur doit le désigner dans Administration → Facturation, ou choisissez « Aucune » comme code TVA pour une opération sans TVA.'
				);
		}
	}
	return null;
}

/**
 * Story 43-3 (#823, AC4, D5) — les formes propres au groupe : l'arrondi (un reste sous le
 * centime, et non « solde la facture au centime ») et les libellés qui nomment le **compte de
 * l'écart**, un par cause. `null` : le libellé de l'unitaire s'applique — dont le cas de
 * configuration de `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`bankAccountId` présent).
 */
function groupAccountLabel(
	code: string,
	details: unknown,
	differenceAccountId: number | null,
): string | null {
	switch (code) {
		case 'ROUNDING_ACCOUNT_NOT_CONFIGURED':
			return i18nMsg(
				'reconciliation-failed-group-rounding-not-configured',
				'Ce règlement laisse un arrondi sous le centime, mais aucun compte de différences d’arrondi utilisable n’est désigné : un administrateur doit en choisir un dans Administration → Facturation.'
			);
		case 'VALIDATION_ERROR':
			if (failureReason(details) !== 'counterparty_equals_bank_ledger') return null;
			return i18nMsg(
				'reconciliation-failed-group-account-is-bank',
				'Le compte choisi pour l’écart est le compte de la banque de cette transaction : choisissez-en un autre.'
			);
		case 'ACCOUNT_NOT_FOUND':
			return i18nMsg(
				'reconciliation-failed-group-account-not-found',
				'Le compte choisi pour l’écart est introuvable ou archivé.'
			);
		case 'ACCOUNT_IN_FOREIGN_CURRENCY':
			if (differenceAccountId === null || detailNumber(details, 'accountId') !== differenceAccountId) {
				return null;
			}
			return i18nMsg(
				'reconciliation-failed-group-account-foreign-currency',
				'Le compte choisi pour l’écart est tenu en { $currency } : choisissez un compte en CHF.',
				{ currency: detailString(details, 'currency') ?? '' }
			);
		case 'ACCOUNT_NOT_POSTABLE': {
			const numbers = rejectedAccountNumbers(details);
			if (numbers.length > 0) {
				return i18nMsg(
					'reconciliation-failed-group-account-not-postable',
					'Le compte choisi pour l’écart n’est pas imputable ({ $numbers }) : choisissez un compte imputable.',
					{ numbers: numbers.join(', ') }
				);
			}
			return i18nMsg(
				'reconciliation-failed-group-account-not-postable-generic',
				'Le compte choisi pour l’écart n’est pas imputable : choisissez un compte imputable.'
			);
		}
		case 'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT':
			if (!isGroupAccountClaimRefusal(details, differenceAccountId)) return null;
			return i18nMsg(
				'reconciliation-failed-group-account-is-claim',
				'Le compte choisi pour l’écart est le compte de créance (ou de dette) d’une facture du groupe : choisissez-en un autre.'
			);
		default:
			return null;
	}
}
