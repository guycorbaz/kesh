// Story 15-5c (AC1, AC2, #492) — libellés des refus d'un lot de rapprochement.
//
// ⚠️ La liste des codes est ÉCRITE EN DUR, et non lue depuis le module : un test qui
// itérerait sur la table de production serait vert par construction (fiche, § « Tests — ce qui
// rendrait un test vert sans rien prouver »). Relevé : les 28 littéraux de
// `crates/kesh-api/src/routes/reconciliation.rs` + les deux codes de `DbError::error_code()` :
// `ACCOUNT_NOT_POSTABLE` et `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (Story 15-6b) — 30 codes.
// Story 15-12b : `LATER_FISCAL_YEAR_CLOSED` est l'un des 28 littéraux ; Story 27-4 :
// `RECONCILIATION_ALREADY_REJECTED` aussi ; Story 28-6 : `RECONCILIATION_TRANSACTION_NOT_CREDIT`
// aussi. Story 28-4b (#642, AC13) : `BANK_ACCOUNT_CLOSED` (pré-vols R1 et R2 de la 28-4a) —
// 29 littéraux, recomptés par `grep -oE 'error_code: "[A-Z_]+"' … | sort -u | wc -l` ; 31 codes.
// Story 30-1b (#686) : cinq littéraux neufs — `RECONCILIATION_TRANSACTION_NOT_DEBIT`,
// `SUPPLIER_INVOICE_NOT_FOUND`, `RECONCILIATION_AMOUNT_MISMATCH`,
// `RECONCILIATION_SUPPLIER_PAYMENT_HOLD`, `RECONCILIATION_RULE_MASKED` (34, recomptés par la même
// commande) — et un troisième code de `DbError::error_code()`, `INACTIVE_OR_INVALID_ACCOUNTS` :
// 37 codes.
// Story 43-3 (#823, AC4) : le règlement groupé (Story 43-2) pose ses refus dans
// `crates/kesh-api/src/routes/reconciliation_group.rs` ; la recette s'y étend — union des
// littéraux de ses refus (`grep -oE '"[A-Z][A-Z_]{4,}"'` sur `group_refusal_to_failed_proposal`,
// les codes y étant écrits sur une ligne à part après `fail(`) et de ceux de `reconciliation.rs`.
// Deux codes neufs, `RECONCILIATION_GROUP_INVALID` et `RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE`
// (relevé sur la branche de la 43-2, commit `70f74f964`) : 39 codes. Depuis la fusion de l'Epic 37
// (43-2 `d20095425`) : **48** — les huit codes de `fx_failed_proposal` (Story 37-3b) et
// `ACCOUNT_IN_FOREIGN_CURRENCY`, que le groupe pose pour le compte de l'écart.
// Story 74-2 (#1596, D7) : **50** — `BANK_ACCOUNT_IS_PROVIDER` (posé dans `failed[]` depuis la
// 38-11b, par `provider_account_refusal` depuis la 74-1, sans libellé jusqu'ici) et
// `RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (la réception d'un versement de prestataire déjà
// comptabilisée), deux littéraux de `reconciliation.rs` ; le relevé
// `grep -ohE 'error_code: "[A-Z_]+"' crates/kesh-api/src/routes/reconciliation.rs | sort -u`
// y rend 37 littéraux (36 avant cette story).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/** La valeur fr-CH d'une clé sur une seule ligne du catalogue (patron d'`invoice-cancel.test.ts`). */
function valeurFr(cle: string): string | undefined {
	const texte = readFileSync(join('../crates/kesh-i18n/locales', 'fr-CH', 'messages.ftl'), 'utf-8');
	const prefixe = `${cle} = `;
	return texte
		.split('\n')
		.find((l) => l.startsWith(prefixe))
		?.slice(prefixe.length);
}

const calls: string[] = [];
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) => {
		calls.push(key);
		return args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? ''))
			: fallback;
	},
}));

import {
	failedProposalLabel,
	failureReason,
	fiscalYearName,
	isDifferenceAccountRefusal,
	rejectedAccountNumbers,
} from './failed-proposal-label';

/** Code → clé lue (réutilisée `error-*` / `reconciliation-*`, ou neuve), choix C37. */
const EXPECTED_KEYS: Record<string, string> = {
	ACCOUNT_NOT_FOUND: 'reconciliation-failed-account-not-found',
	ACCOUNT_NOT_POSTABLE: 'reconciliation-failed-account-not-postable-generic',
	BANK_ACCOUNT_CLOSED: 'reconciliation-failed-bank-account-closed',
	// Story 111-9 (#1033) — la carte de crédit, refusée à la réconciliation d'une facture client.
	SETTLEMENT_ACCOUNT_IS_CREDIT_CARD: 'reconciliation-failed-settlement-account-is-credit-card',
	BANK_ACCOUNT_NOT_CONFIGURED: 'reconciliation-failed-bank-account-not-configured',
	BANK_ACCOUNT_NOT_FOUND: 'reconciliation-failed-bank-account-not-found',
	BANK_TRANSACTION_NOT_FOUND: 'reconciliation-failed-bank-transaction-not-found',
	DATABASE_ERROR: 'reconciliation-failed-database-error',
	FISCAL_YEAR_INVALID: 'error-fiscal-year-invalid',
	INACTIVE_OR_INVALID_ACCOUNTS: 'error-inactive-accounts',
	INTERNAL_ERROR: 'error-internal',
	INVOICE_NOT_FOUND: 'reconciliation-failed-invoice-not-found',
	INVOICE_SALE_ENTRY_MALFORMED: 'reconciliation-failed-invoice-sale-entry-malformed',
	LATER_FISCAL_YEAR_CLOSED: 'reconciliation-failed-later-fiscal-year-closed-generic',
	PERIOD_LOCKED: 'reconciliation-failed-period-locked',
	PROJECT_ARCHIVED: 'reconciliation-failed-project-archived',
	PROJECT_NOT_FOUND: 'reconciliation-failed-project-not-found',
	RECONCILIATION_ALREADY_RECONCILED: 'reconciliation-errors-already-reconciled',
	RECONCILIATION_AMOUNT_MISMATCH: 'reconciliation-failed-amount-mismatch',
	RECONCILIATION_ALREADY_REJECTED: 'reconciliation-failed-already-rejected',
	RECONCILIATION_CURRENCY_MISMATCH: 'reconciliation-failed-currency-mismatch',
	RECONCILIATION_FISCAL_YEAR_CLOSED: 'error-fiscal-year-invalid',
	RECONCILIATION_INVOICE_NOT_ELIGIBLE: 'reconciliation-errors-invoice-not-eligible',
	RECONCILIATION_OVERPAYMENT: 'reconciliation-failed-overpayment',
	RECONCILIATION_RULE_MASKED: 'reconciliation-failed-rule-masked',
	RECONCILIATION_RULE_MISMATCH: 'reconciliation-failed-rule-mismatch',
	RECONCILIATION_RULE_NO_LONGER_MATCHES: 'reconciliation-failed-rule-no-longer-matches',
	RECONCILIATION_RULE_NOT_FOUND: 'reconciliation-failed-rule-not-found',
	RECONCILIATION_SCORE_TOO_LOW: 'reconciliation-failed-score-too-low',
	RECONCILIATION_SPLIT_IMBALANCE: 'reconciliation-split-error-imbalance',
	RECONCILIATION_SUPPLIER_PAYMENT_HOLD: 'reconciliation-failed-supplier-payment-hold',
	RECONCILIATION_TRANSACTION_NOT_CREDIT: 'reconciliation-failed-transaction-not-credit',
	RECONCILIATION_TRANSACTION_NOT_DEBIT: 'reconciliation-failed-transaction-not-debit',
	RECONCILIATION_TRANSACTION_NOT_PENDING: 'reconciliation-failed-transaction-not-pending',
	ROUNDING_ACCOUNT_NOT_CONFIGURED: 'error-rounding-account-not-configured',
	SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT: 'reconciliation-failed-counterparty-is-claim-account',
	SUPPLIER_INVOICE_NOT_FOUND: 'reconciliation-failed-invoice-not-found',
	VALIDATION_ERROR: 'error-validation',
	// Story 43-3 — les deux codes neufs de la 43-2 (sans `details` : leur forme générique).
	RECONCILIATION_GROUP_INVALID: 'reconciliation-failed-group-invalid',
	RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE: 'reconciliation-failed-group-difference-too-large-generic',
	// Epic 37 dans le règlement groupé (43-2, `reconciliation_group.rs`) : le compte de l'écart en
	// devise ; sans discriminant, la clé globale.
	ACCOUNT_IN_FOREIGN_CURRENCY: 'error-account-in-foreign-currency',
	// Story 37-3b — les huit codes de `fx_failed_proposal` (37-3a, AC-5).
	ACCOUNT_REQUIRES_CURRENCY: 'reconciliation-failed-account-requires-currency',
	FX_MULTIPLE_CURRENCIES: 'reconciliation-failed-fx-multiple-currencies',
	ENTRY_IS_FX_REVALUATION: 'reconciliation-failed-fx-revaluation',
	MULTI_CURRENCY_DISABLED: 'error-fx-screen-multi-currency-company',
	RATE_UNAVAILABLE: 'error-fx-screen-rate-unavailable',
	FX_ACCOUNT_IN_CHF: 'error-fx-screen-account-in-chf',
	FX_CURRENCY_MISMATCH: 'error-fx-screen-currency-mismatch',
	FX_RATE_NOT_AFC: 'error-fx-screen-rate-not-afc-manual',
	// #1294 — la partie en devise d'une ligne, rejugée par le dépôt (`DbError::FxLine`).
	FX_LINE_ROUNDS_TO_ZERO: 'journal-entries-fx-rounds-to-zero',
	FX_VALUE_OUT_OF_RANGE: 'journal-entries-fx-value-out-of-range',
	FX_AMOUNT_MISMATCH: 'journal-entries-fx-chf-no-rate',
	// Story 88-1b (AC-9, AC-13) — le gel de compte, posé par `DbError::error_code()` (forme
	// non littérale) dans les quatre voies du lot et par le refus de groupe ; sans `details`, la
	// forme générique.
	ACCOUNT_FROZEN: 'reconciliation-failed-account-frozen-generic',
	// Story 67-1b (#401) — les deux littéraux neufs de la 67-1a dans `reconciliation.rs`
	// (relevé : 36 → 38), le second aussi posé par le groupe.
	RECONCILIATION_FEE_AMOUNT_NOT_EXACT: 'reconciliation-failed-fee-amount-not-exact',
	DUNNING_FEE_ACCOUNT_NOT_CONFIGURED: 'reconciliation-failed-dunning-fee-account-not-configured',
	// Story 74-2 (#1596, D7) — le compte de prestataire (74-1) et la réception d'un versement
	// déjà comptabilisée.
	BANK_ACCOUNT_IS_PROVIDER: 'reconciliation-failed-bank-account-is-provider',
	RECONCILIATION_ALREADY_POSTED_BY_PROVIDER: 'reconciliation-failed-already-posted-by-provider',
	// #2370 — une écriture semblable que la demande ne nomme pas.
	RECONCILIATION_POSSIBLY_ALREADY_BOOKED: 'reconciliation-failed-possibly-already-booked',
	// Story 82-5b (AC-4) — les refus du code TVA d'une acceptation (82-5a AC-6, `contrepartie_tva.rs`)
	// et les onze refus de fond d'une écriture codée (81-4b, rang 6 bis de 81-1c compris ;
	// `vat_line_db_refusal`, `errors.rs`), sans `details` : la forme générique.
	// `CONFIGURATION_REQUIRED` n'y est pas : sans `details` de TVA reconnus, il garde le repli.
	VAT_RATE_MISSING_AT_DATE: 'reconciliation-failed-vat-rate-missing-generic',
	VAT_CODE_KIND_NOT_AUTOMATED: 'reconciliation-failed-vat-kind-not-automated-generic',
	VAT_CODE_NOT_FOUND: 'reconciliation-failed-vat-code-not-found',
	VAT_CODE_INACTIVE: 'reconciliation-failed-vat-code-inactive',
	VAT_CODE_NOT_REGISTERED: 'reconciliation-failed-vat-code-not-registered',
	VAT_CODE_NOT_VALID_FOR_METHOD: 'reconciliation-failed-vat-code-not-valid-for-method',
	VAT_TAX_LINE_NOT_ALLOWED: 'reconciliation-failed-vat-tax-line-not-allowed',
	VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT: 'reconciliation-failed-vat-tax-line-not-on-vat-account',
	VAT_TAX_LINE_JURISDICTION_MISMATCH: 'reconciliation-failed-vat-tax-line-jurisdiction-mismatch',
	VAT_BASE_LINE_ON_VAT_ACCOUNT: 'reconciliation-failed-vat-base-line-on-vat-account',
	VAT_SALE_CODE_ON_EXPENSE_DEBIT: 'reconciliation-failed-vat-sale-code-on-expense-debit',
	VAT_GROUP_MIXED_CODES: 'reconciliation-failed-vat-group-mixed-codes',
	VAT_TAX_LINE_WITHOUT_BASE: 'reconciliation-failed-vat-tax-line-without-base',
	// Story 84-2 (AC-8) — les deux gels d'un décompte de TVA déposé, posés par
	// `vat_freeze_failed_proposal` ; sans `details`, la forme générique.
	VAT_PERIOD_FILED: 'reconciliation-failed-vat-period-filed-generic',
	VAT_RETURN_FROZEN: 'reconciliation-failed-vat-return-frozen-generic',
	// Story 87-7c (AC-2) — la date d'avant la transition TVA de la facture.
	VAT_TRANSITION_POSTED_FOR_PIECE: 'reconciliation-failed-before-vat-transition-generic',
	// Story tva4b-6 (AC-5) — les sept refus d'une proposition `vat_liability` (tva4b-4, C-4-22),
	// sans `details` : la forme générique ; deux textes serveur réemployés (`error-*`).
	VAT_RETURN_NOT_FOUND: 'error-vat-return-not-found',
	VAT_RETURN_NOT_FILED: 'reconciliation-failed-vat-return-not-filed-generic',
	VAT_PAYMENT_NOT_CONFIRMED: 'reconciliation-failed-vat-payment-not-confirmed-generic',
	VAT_RETURN_NOTHING_DUE: 'reconciliation-failed-vat-return-nothing-due-generic',
	VAT_RETURN_PAID: 'reconciliation-failed-vat-return-paid-generic',
	VAT_LIABILITY_NO_LONGER_MATCHES: 'reconciliation-failed-vat-liability-no-longer-matches-neutral',
	VAT_SETTLEMENT_ACCOUNT_MISSING: 'error-vat-settlement-account-missing',
	// Story 87-5b (AC-7) — les deux refus propres à la cible acompte (87-5a).
	VAT_INSTALMENT_NOT_FOUND: 'reconciliation-failed-vat-instalment-not-found',
	VAT_INSTALMENT_PAID: 'reconciliation-failed-vat-instalment-paid',
	// Story 87-2a (AC-18) — le différé de TVA incohérent et le compte désigné retypé ; sans
	// `details`, le code et le compte sont remplacés par « ? ».
	VAT_DEFERRED_BALANCE_INCONSISTENT: 'reconciliation-failed-vat-deferred-inconsistent',
	DESIGNATED_ACCOUNT_WRONG_TYPE: 'reconciliation-failed-designated-account-wrong-type',
};

describe('failedProposalLabel', () => {
	beforeEach(() => {
		calls.length = 0;
	});

	it('couvre les 85 codes à libellé sans `details` (41 littéraux de `reconciliation.rs` : 36, + deux de la 67-1a, + un de la 74-2, + deux de la 84-2, + trois codes sans littéral, + deux du règlement groupé, Stories 43-2 et 43-3, + les huit de `fx_failed_proposal`, Story 37-3b, + le gel de compte, Story 88-1b, + les treize de la TVA, Story 82-5b, + les sept de `reconciliation_vat.rs`, Story tva4b-6, + les deux de la cible acompte, Story 87-5b, + les deux du transfert, Story 87-2a, + la carte de crédit, Story 111-9, à la reprise de la v0.29.0, + la date d’avant la transition, Story 87-7c, + les trois de #1294, + l’écriture semblable, #2370) ; `CONFIGURATION_REQUIRED`, 86ᵉ code, ne se libelle qu’avec ses `details`', () => {
		expect(Object.keys(EXPECTED_KEYS)).toHaveLength(85);
	});

	// Story 87-2a (AC-18) — les refus du transfert d'un règlement en contre-prestations reçues.
	describe('refus du transfert de la TVA différée (Story 87-2a)', () => {
		it('VAT_DEFERRED_BALANCE_INCONSISTENT nomme le code (`details.vatCode`), repli = fr-CH ; motif inconnu → texte général', () => {
			const label = failedProposalLabel('VAT_DEFERRED_BALANCE_INCONSISTENT', {
				invoiceId: 12,
				vatCodeId: 4,
				vatCode: 'VN',
				taxRemaining: '0.10',
				baseRemaining: '0',
				reason: 'motif_futur',
			});
			expect(calls).toEqual(['reconciliation-failed-vat-deferred-inconsistent']);
			expect(label).toBe(
				valeurFr('reconciliation-failed-vat-deferred-inconsistent')?.replace('{ $code }', 'VN')
			);
			expect(label).toContain('(code VN)');
		});

		// Le règlement d'une pièce en attente dans une année en TDFN : même phrase pour les deux codes que
		// le serveur rend alors ; sans la raison, chacun garde son texte. Mutation : l'une des deux
		// conditions retirée.
		it.each([
			['VAT_CODE_NOT_VALID_FOR_METHOD', 'reconciliation-failed-vat-code-not-valid-for-method'],
			['VAT_TAX_LINE_NOT_ALLOWED', 'reconciliation-failed-vat-tax-line-not-allowed'],
		])('%s d’une pièce en attente : la marche à suivre, non le choix d’un code', (code, ordinaire) => {
			calls.length = 0;
			const label = failedProposalLabel(code, { line: 3, reason: 'deferred_document' });
			expect(calls).toEqual(['reconciliation-failed-vat-deferred-document']);
			expect(label).toBe(valeurFr('reconciliation-failed-vat-deferred-document'));
			expect(label).toContain('dernier jour de la dernière année en méthode effective');
			calls.length = 0;
			failedProposalLabel(code, { line: 3 });
			expect(calls).toEqual([ordinaire]);
		});

		// Story 87-2b (revue d'intégration, M-1) — une facture fournisseur (`details.supplierInvoiceId`) :
		// le remède « payer », sans le rapprochement groupé, propre au client. Mutation : branche retirée
		// (le texte client rendu) ou clé fournisseur rendue pour une facture client.
		it('VAT_DEFERRED_BALANCE_INCONSISTENT d’une facture fournisseur : le remède « payer », sans le rapprochement groupé ; la facture client garde le sien', () => {
			const label = failedProposalLabel('VAT_DEFERRED_BALANCE_INCONSISTENT', {
				supplierInvoiceId: 9,
				vatCodeId: 4,
				vatCode: 'AN',
				taxRemaining: '8.10',
				baseRemaining: '0',
				reason: 'grouped_settlement',
			});
			expect(calls).toEqual(['reconciliation-failed-supplier-vat-deferred-inconsistent']);
			expect(label).toBe(
				valeurFr('reconciliation-failed-supplier-vat-deferred-inconsistent')?.replace('{ $code }', 'AN')
			);
			expect(label).toContain('avant de la payer');
			expect(label).not.toContain('rapprochement groupé');
			calls.length = 0;
			failedProposalLabel('VAT_DEFERRED_BALANCE_INCONSISTENT', { invoiceId: 12, vatCode: 'VN' });
			expect(calls).toEqual(['reconciliation-failed-vat-deferred-inconsistent']);
		});

		// Story 87-6a2 (AC-1) — le remède par pièce et par motif (`details.reason`), comme le serveur
		// (87-6a1, AC-1). Mutation : un `case` retiré (texte général rendu), ou deux motifs permutés.
		const PAR_MOTIF: [string, 'invoiceId' | 'supplierInvoiceId', string, string][] = [
			['negative_remaining', 'invoiceId', 'reconciliation-failed-vat-deferred-inconsistent-negative-remaining', 'est négatif'],
			['tax_without_base', 'invoiceId', 'reconciliation-failed-vat-deferred-inconsistent-tax-without-base', 'sans base différée'],
			['base_without_tax', 'invoiceId', 'reconciliation-failed-vat-deferred-inconsistent-base-without-tax', 'sans TVA différée'],
			['several_deferred_accounts', 'invoiceId', 'reconciliation-failed-vat-deferred-inconsistent-several-deferred-accounts', 'plusieurs comptes qui ont le rôle'],
			['wrong_side', 'invoiceId', 'reconciliation-failed-vat-deferred-inconsistent-wrong-side', 'dans le Plan comptable'],
			['grouped_settlement', 'invoiceId', 'reconciliation-failed-vat-deferred-inconsistent-grouped-settlement', 'plusieurs factures'],
			['negative_remaining', 'supplierInvoiceId', 'reconciliation-failed-supplier-vat-deferred-inconsistent-negative-remaining', 'est négatif'],
			['tax_without_base', 'supplierInvoiceId', 'reconciliation-failed-supplier-vat-deferred-inconsistent-tax-without-base', 'sans base différée'],
			['base_without_tax', 'supplierInvoiceId', 'reconciliation-failed-supplier-vat-deferred-inconsistent-base-without-tax', 'sans impôt préalable différé'],
			['several_deferred_accounts', 'supplierInvoiceId', 'reconciliation-failed-supplier-vat-deferred-inconsistent-several-deferred-accounts', 'plusieurs comptes qui ont le rôle'],
		];
		it.each(PAR_MOTIF)('VAT_DEFERRED_BALANCE_INCONSISTENT, motif %s, pièce %s → sa clé, repli = fr-CH', (reason, piece, cle, extrait) => {
			calls.length = 0;
			const label = failedProposalLabel('VAT_DEFERRED_BALANCE_INCONSISTENT', { [piece]: 12, vatCodeId: 4, vatCode: 'VN', reason });
			expect(calls).toEqual([cle]);
			expect(label).toBe(valeurFr(cle)?.replace('{ $code }', 'VN'));
			expect(label).toContain('(code VN)');
			expect(label).toContain(extrait);
			expect(label).not.toContain('rapprochement groupé');
			// Revue de code P1 (M-1) : aucun motif ne renvoie plus aux attributs de ligne, geste impossible
			// sur une ligne différée.
			expect(label).not.toContain('attributs de ligne');
			if (piece === 'supplierInvoiceId') expect(label).toContain('avant de la payer');
		});

		it('`wrong_side` et `grouped_settlement` d’une facture fournisseur → le texte général fournisseur (C-2b-13)', () => {
			for (const reason of ['wrong_side', 'grouped_settlement']) {
				calls.length = 0;
				failedProposalLabel('VAT_DEFERRED_BALANCE_INCONSISTENT', { supplierInvoiceId: 9, vatCode: 'AN', reason });
				expect(calls).toEqual(['reconciliation-failed-supplier-vat-deferred-inconsistent']);
			}
		});

		it('le texte général client ne parle plus de « rapprochement groupé » ni des attributs de ligne (fr-CH)', () => {
			expect(valeurFr('reconciliation-failed-vat-deferred-inconsistent')).toContain('dévalidez-la puis revalidez-la');
			expect(valeurFr('reconciliation-failed-vat-deferred-inconsistent')).not.toContain('rapprochement groupé');
			expect(valeurFr('reconciliation-failed-vat-deferred-inconsistent')).not.toContain('attributs de ligne');
		});

		it('CONFIGURATION_REQUIRED à `context: vat_transfer` : sans « choisissez « Aucune » », par rôle ; sans `context`, le texte de 82-5a', () => {
			const payable = failedProposalLabel('CONFIGURATION_REQUIRED', {
				role: 'VatPayable',
				context: 'vat_transfer',
			});
			expect(calls).toEqual(['reconciliation-failed-vat-transfer-account-payable']);
			expect(payable).toBe(valeurFr('reconciliation-failed-vat-transfer-account-payable'));
			expect(payable).not.toContain('Aucune');
			calls.length = 0;
			const recoverable = failedProposalLabel('CONFIGURATION_REQUIRED', {
				role: 'VatRecoverable',
				context: 'vat_transfer',
			});
			expect(calls).toEqual(['reconciliation-failed-vat-transfer-account-recoverable']);
			expect(recoverable).toBe(valeurFr('reconciliation-failed-vat-transfer-account-recoverable'));
			calls.length = 0;
			// Non-régression : la forme de 82-5a, sans `context`.
			const sans = failedProposalLabel('CONFIGURATION_REQUIRED', { role: 'VatPayable' });
			expect(calls).not.toContain('reconciliation-failed-vat-transfer-account-payable');
			expect(sans).toContain('Aucune');
		});

		it('DESIGNATED_ACCOUNT_WRONG_TYPE nomme le compte ; un refus de rôle a sa clé ; plus de repli', () => {
			const rejet = {
				accountId: 5,
				accountNumber: '2200',
				setting: 'vatPayable',
				expectedType: 'Liability',
				actualType: 'Asset',
			};
			const type = failedProposalLabel('DESIGNATED_ACCOUNT_WRONG_TYPE', { rejected: [rejet] });
			expect(calls).toEqual(['reconciliation-failed-designated-account-wrong-type']);
			expect(type).toBe(
				valeurFr('reconciliation-failed-designated-account-wrong-type')?.replace(
					'{ $account }',
					'2200'
				)
			);
			calls.length = 0;
			const role = failedProposalLabel('DESIGNATED_ACCOUNT_WRONG_TYPE', {
				rejected: [{ ...rejet, actualType: 'Liability', expectedRole: 'VatPayable', actualRole: null }],
			});
			expect(calls).toEqual(['reconciliation-failed-designated-account-wrong-role']);
			expect(role).toContain('2200');
			expect(role).not.toBe(failedProposalLabel('__CODE_INCONNU__'));
		});

		it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT `{ claim: receivable, role: vat_payable }` → la TVA due désignée ; `counterparty` garde son libellé', () => {
			const label = failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
				accountId: 7,
				accountNumber: '1100',
				claim: 'receivable',
				role: 'vat_payable',
			});
			expect(calls).toEqual(['reconciliation-failed-vat-payable-account-is-claim-account']);
			expect(label).toBe(valeurFr('reconciliation-failed-vat-payable-account-is-claim-account'));
			expect(label).not.toContain('Aucune');
			calls.length = 0;
			failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
				claim: 'receivable',
				role: 'counterparty',
			});
			expect(calls).toEqual(['reconciliation-failed-counterparty-is-claim-account']);
		});

		it('au groupe, `vat_payable` n’est pas un refus du compte de l’écart : le libellé général', () => {
			const details = { accountId: 6940, claim: 'receivable', role: 'vat_payable' };
			expect(isDifferenceAccountRefusal('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, 6940)).toBe(
				false
			);
			failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, {
				group: true,
				differenceAccountId: 6940,
			});
			expect(calls).toContain('reconciliation-failed-vat-payable-account-is-claim-account');
		});

		// Story 87-2b (AC-15, C-2b-12) — les comptes de TVA du transfert d'un paiement fournisseur,
		// égaux au compte créanciers. Mutations : M11 (branche `vat_recoverable` retirée → « reliez le
		// compte bancaire »), M11-bis (`claim === 'payable'` retiré de la branche `vat_payable` → le cas
		// client de 87-2a capté).
		it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT `{ claim: payable, role: vat_recoverable }` → l’impôt préalable désigné, mot pour mot le FTL fr-CH', () => {
			const label = failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
				accountId: 7,
				accountNumber: '2000',
				claim: 'payable',
				role: 'vat_recoverable',
			});
			expect(calls).toEqual(['reconciliation-failed-vat-recoverable-account-is-payable-account']);
			expect(label).toBe(valeurFr('reconciliation-failed-vat-recoverable-account-is-payable-account'));
			expect(label).not.toContain('compte de banque');
		});

		it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT `{ claim: payable, role: vat_payable }` → la TVA due désignée côté créanciers ; `counterparty` garde son libellé ; `receivable` reste celui de 87-2a', () => {
			const label = failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
				accountId: 7,
				accountNumber: '2000',
				claim: 'payable',
				role: 'vat_payable',
			});
			expect(calls).toEqual(['reconciliation-failed-vat-payable-account-is-payable-account']);
			expect(label).toBe(valeurFr('reconciliation-failed-vat-payable-account-is-payable-account'));
			calls.length = 0;
			failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
				claim: 'payable',
				role: 'counterparty',
			});
			expect(calls).toEqual(['reconciliation-failed-counterparty-is-payable-account']);
			calls.length = 0;
			failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
				claim: 'receivable',
				role: 'vat_payable',
			});
			expect(calls).toEqual(['reconciliation-failed-vat-payable-account-is-claim-account']);
		});

		it('au groupe, `vat_recoverable` et `vat_payable` côté créanciers ne sont pas des refus du compte de l’écart : le libellé général', () => {
			for (const [role, cle] of [
				['vat_recoverable', 'reconciliation-failed-vat-recoverable-account-is-payable-account'],
				['vat_payable', 'reconciliation-failed-vat-payable-account-is-payable-account'],
			] as const) {
				calls.length = 0;
				const details = { accountId: 2000, claim: 'payable', role };
				expect(
					isDifferenceAccountRefusal('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, 2000)
				).toBe(false);
				failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, {
					group: true,
					differenceAccountId: 2000,
				});
				expect(calls).toContain(cle);
			}
		});
	});

	// Story tva4b-6 (AC-5) — les refus d'une proposition `vat_liability`, lus sur leurs `details`.
	describe('refus du paiement de TVA (Story tva4b-6)', () => {
		it.each([
			['VAT_RETURN_NOT_FILED', 'reconciliation-failed-vat-return-not-filed', 'pas déposé'],
			['VAT_PAYMENT_NOT_CONFIRMED', 'reconciliation-failed-vat-payment-not-confirmed', 'confirm'],
			['VAT_RETURN_NOTHING_DUE', 'reconciliation-failed-vat-return-nothing-due', 'rien'],
		])('%s + details.vatReturnId → le décompte nommé', (code, key, mot) => {
			const label = failedProposalLabel(code, { vatReturnId: 12 });
			expect(calls).toEqual([key]);
			expect(label).toBe(valeurFr(key)?.replace('{ $id }', '12'));
			expect(label).toContain('n° 12');
			expect(label).toContain(mot);
		});

		it('VAT_RETURN_PAID + details → le décompte et l’écriture du paiement', () => {
			const label = failedProposalLabel('VAT_RETURN_PAID', { vatReturnId: 12, paymentEntryId: 340 });
			expect(calls).toEqual(['reconciliation-failed-vat-return-paid']);
			expect(label).toContain('n° 12');
			expect(label).toContain('340');
		});

		it('VAT_LIABILITY_NO_LONGER_MATCHES, cible vat_return : « du décompte TVA n° id »', () => {
			const label = failedProposalLabel('VAT_LIABILITY_NO_LONGER_MATCHES', {
				target: { kind: 'vat_return', id: 12 },
				rfReference: 'RF18539007547034',
				amountDue: '1250',
			});
			expect(calls).toContain('reconciliation-failed-vat-liability-no-longer-matches');
			expect(label).toContain('du décompte TVA n° 12');
		});

		// Story 87-5b (T-9) — `vat_instalment` est désormais connu : le genre inconnu passe à `vat_future`.
		it('VAT_LIABILITY_NO_LONGER_MATCHES, cible inconnue : aucun « décompte »', () => {
			const label = failedProposalLabel('VAT_LIABILITY_NO_LONGER_MATCHES', {
				target: { kind: 'vat_future', id: 7 },
			});
			expect(calls).toEqual(['reconciliation-failed-vat-liability-no-longer-matches-neutral']);
			expect(label).not.toMatch(/décompte/i);
			expect(label).toContain('la dette de TVA');
		});

		// Story 87-5b (AC-7, T-9) — la cible acompte : la phrase de l'acompte, « n° id » (`details`
		// ne porte ni `vatReturn` ni `vatInstalment`), jamais « décompte ».
		it('VAT_LIABILITY_NO_LONGER_MATCHES, cible vat_instalment : « de l’acompte TVA n° id »', () => {
			const label = failedProposalLabel('VAT_LIABILITY_NO_LONGER_MATCHES', {
				target: { kind: 'vat_instalment', id: 7 },
				rfReference: null,
				amountDue: '1500.00',
			});
			expect(calls).toContain('reconciliation-vat-liability-instalment-no-longer-matches');
			expect(label).toContain('de l’acompte TVA n° 7');
			expect(label).not.toMatch(/décompte/i);
		});

		it('VAT_INSTALMENT_NOT_FOUND (details null) et VAT_INSTALMENT_PAID (details { vatInstalmentId, paymentEntryId })', () => {
			expect(failedProposalLabel('VAT_INSTALMENT_NOT_FOUND', null)).toBe('L’acompte de TVA n’existe plus.');
			expect(failedProposalLabel('VAT_INSTALMENT_PAID', { vatInstalmentId: 7, paymentEntryId: 340 })).toBe(
				'Cet acompte de TVA est déjà payé.',
			);
			expect(calls).toEqual(['reconciliation-failed-vat-instalment-not-found', 'reconciliation-failed-vat-instalment-paid']);
		});

		// Revue de code P1 (L4 b) — une cible mal formée (`id` non entier, `kind` non chaîne) prend
		// la variante neutre (mutation : le contrôle de l'entier ou du `kind` retiré de `detailTarget`).
		it.each([
			[{ kind: 'vat_return', id: 12.5 }],
			[{ kind: 'vat_return', id: '12' }],
			[{ kind: 3, id: 12 }],
		])('VAT_LIABILITY_NO_LONGER_MATCHES, cible mal formée %o : la variante neutre', (target) => {
			const label = failedProposalLabel('VAT_LIABILITY_NO_LONGER_MATCHES', { target });
			expect(calls).toEqual(['reconciliation-failed-vat-liability-no-longer-matches-neutral']);
			expect(label).not.toMatch(/décompte/i);
		});

		// Revue de code P1 (L7) — le serveur ne refuse que l'absence de montant : la phrase parle du
		// montant, non de la référence RF (facultative).
		it('VAT_PAYMENT_NOT_CONFIRMED : la phrase parle du montant seul', () => {
			for (const details of [{ vatReturnId: 12 }, null]) {
				const label = failedProposalLabel('VAT_PAYMENT_NOT_CONFIRMED', details);
				expect(label).toMatch(/montant/);
				expect(label).not.toMatch(/référence/i);
			}
		});

		it('VAT_SETTLEMENT_ACCOUNT_MISSING (details null) : le texte serveur réemployé', () => {
			const label = failedProposalLabel('VAT_SETTLEMENT_ACCOUNT_MISSING', null);
			expect(calls).toEqual(['error-vat-settlement-account-missing']);
			expect(label).toBe(valeurFr('error-vat-settlement-account-missing'));
		});
	});

	// Story 87-7c (AC-2) — la facture et la date de la transition, en date suisse.
	it('VAT_TRANSITION_POSTED_FOR_PIECE + details → la facture nommée et la date de la transition', () => {
		const label = failedProposalLabel('VAT_TRANSITION_POSTED_FOR_PIECE', {
			pieceKind: 'invoice',
			pieceId: 12,
			pieceLabel: 'F-2026-012',
			journalEntryIds: [77],
			notBefore: '2027-01-01',
		});
		expect(label).toContain('F-2026-012');
		expect(label).toContain('01.01.2027');
		expect(label).not.toContain('VAT_TRANSITION');
	});

	// Story 84-2 (AC-8, AC-10) — un décompte de TVA déposé : la période en date suisse.
	it.each([
		['VAT_PERIOD_FILED', 'reconciliation-failed-vat-period-filed', 'est déposée'],
		['VAT_RETURN_FROZEN', 'reconciliation-failed-vat-return-frozen', 'comptée'],
	])('%s + details → la période en date suisse', (code, key, mot) => {
		const label = failedProposalLabel(code, {
			vatReturnId: 5,
			periodStart: '2026-01-01',
			periodEnd: '2026-03-31',
			attempted: '2026-02-15',
		});
		expect(calls).toEqual([key]);
		expect(label).toContain('01.01.2026');
		expect(label).toContain('31.03.2026');
		expect(label).toContain(mot);
	});

	// Story 82-5b (AC-4) — les refus du code TVA d'une acceptation.
	describe('refus de la TVA (Story 82-5b)', () => {
		it.each([
			['VatPayable', 'not_configured', 'reconciliation-failed-vat-account-payable-not-configured', 'TVA due'],
			['VatPayable', 'wrong_role', 'reconciliation-failed-vat-account-payable-wrong-role', 'rôle'],
			['VatPayable', 'account_unusable', 'reconciliation-failed-vat-account-payable-unusable', 'archivé'],
			['VatPayable', undefined, 'reconciliation-failed-vat-account-payable', 'TVA due'],
			['VatPayable', 'autre', 'reconciliation-failed-vat-account-payable', 'TVA due'],
			['VatRecoverable', 'not_configured', 'reconciliation-failed-vat-account-recoverable-not-configured', 'impôt préalable'],
			['VatRecoverable', 'wrong_role', 'reconciliation-failed-vat-account-recoverable-wrong-role', 'rôle'],
			['VatRecoverable', 'account_unusable', 'reconciliation-failed-vat-account-recoverable-unusable', 'archivé'],
			['VatRecoverable', undefined, 'reconciliation-failed-vat-account-recoverable', 'impôt préalable'],
		])('CONFIGURATION_REQUIRED, rôle %s, motif %s → %s', (role, reason, key, mot) => {
			const label = failedProposalLabel('CONFIGURATION_REQUIRED', reason === undefined ? { role } : { role, reason });
			expect(calls).toEqual([key]);
			expect(label).toBe(valeurFr(key));
			expect(label).toContain(mot);
			expect(label).toContain('Administration → Facturation');
			expect(label).toContain('« Aucune »');
		});

		it('CONFIGURATION_REQUIRED sans `details` de TVA reconnus : le repli inchangé', () => {
			failedProposalLabel('CONFIGURATION_REQUIRED');
			expect(calls).toEqual(['reconciliation-failed-unknown']);
			calls.length = 0;
			failedProposalLabel('CONFIGURATION_REQUIRED', { role: 'Rounding', reason: 'not_configured' });
			expect(calls).toEqual(['reconciliation-failed-unknown']);
		});

		it('VAT_RATE_MISSING_AT_DATE avec `category` : la catégorie ; VAT_CODE_KIND_NOT_AUTOMATED avec `kind` : le genre', () => {
			const taux = failedProposalLabel('VAT_RATE_MISSING_AT_DATE', { vatCodeId: 3, category: 'reduced', date: '2026-03-10' });
			// La catégorie passe par `vatCategoryLabel` (clé `vat-category-<catégorie>`).
			expect(calls).toEqual(['vat-category-reduced', 'reconciliation-failed-vat-rate-missing']);
			expect(taux).toContain('reduced');
			expect(taux).toContain('« Aucune »');
			calls.length = 0;
			const genre = failedProposalLabel('VAT_CODE_KIND_NOT_AUTOMATED', { vatCodeId: 3, kind: 'acquisition' });
			expect(calls[calls.length - 1]).toBe('reconciliation-failed-vat-kind-not-automated');
			// Revue Pt2p3 (M1) : une acquisition ou une correction sans code sort du décompte ; le texte le dit.
			expect(genre).not.toContain('« Aucune »');
			expect(genre).toContain('Une écriture sans code ne compte pas au décompte.');
		});

		it('VALIDATION_ERROR de raison `vat_code_on_foreign_counterparty` : le remède ; toute autre raison : « Erreur de validation »', () => {
			const label = failedProposalLabel('VALIDATION_ERROR', { reason: 'vat_code_on_foreign_counterparty', vatCodeId: 3 });
			expect(calls).toEqual(['reconciliation-failed-vat-code-on-foreign-counterparty']);
			expect(label).toBe(valeurFr('reconciliation-failed-vat-code-on-foreign-counterparty'));
			expect(label).toContain('tenu en devise');
			expect(label).toContain('« Aucune » ne convient qu’à une opération sans TVA');
			calls.length = 0;
			failedProposalLabel('VALIDATION_ERROR', { reason: 'counterparty_equals_bank_ledger' });
			expect(calls).toEqual(['error-validation']);
		});

		// Story 86-9 (revue P1 du point bloquant, M2) — sans code, une vente sort du décompte sans que rien le
		// signale : « Aucune » ne se conseille que pour une opération sans TVA. Inventaire, dans les quatre
		// catalogues, des messages qui la nomment sans le dire : chacun est hors du cas d'une vente au compte de
		// produits, ou dirige d'abord la vente vers le code de son activité.
		it('M2 — « Aucune » jamais conseillée pour une vente, dans les quatre langues', () => {
			const AUCUNE = { 'fr-CH': '« Aucune »', 'de-CH': '«Keine»', 'it-CH': '«Nessuna»', 'en-CH': '“None”' };
			const SANS_TVA = {
				'fr-CH': 'opération sans TVA',
				'de-CH': 'Vorgang ohne MWST',
				'it-CH': 'operazione senza IVA',
				'en-CH': 'transaction without VAT',
			};
			const ACTIVITE = {
				'fr-CH': /pour une vente( en TDFN ou au taux forfaitaire)?, choisissez le code de son activité/i,
				'de-CH': /für einen Verkauf( mit Saldo- oder Pauschalsteuersatz)? wählen Sie den Code seiner Tätigkeit/i,
				'it-CH': /per una vendita( con aliquota saldo o forfettaria)? scegliete il codice della sua attività/i,
				'en-CH': /for a sale( under the net tax rate or flat rate method)?, choose the code of its activity/i,
			};
			for (const l of ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const) {
				const texte = readFileSync(join('../crates/kesh-i18n/locales', l, 'messages.ftl'), 'utf-8');
				const sansReserve = [...texte.matchAll(/^((?:reconciliation-failed-vat|provider-vat)-[a-z-]+) = (.*)$/gm)]
					.filter(([, , v]) => v.includes(AUCUNE[l]) && !v.includes(SANS_TVA[l]) && !ACTIVITE[l].test(v))
					.map(([, cle]) => cle)
					.sort();
				// Revue Pt2p3 (M1) : l'acquisition, la correction et la ligne de TVA sans base ne nomment plus « Aucune » ;
				// L5 : l'achat sans compte d'impôt préalable la borne à un achat dont l'impôt préalable ne se déduit pas.
				expect(sansReserve, l).toEqual([
					'provider-vat-account-missing-recoverable', // achat, réserve propre
					'reconciliation-failed-vat-base-line-on-vat-account', // compte de TVA
					'reconciliation-failed-vat-code-not-registered', // date sans assujettissement
					'reconciliation-failed-vat-sale-code-on-expense-debit', // charge
				]);
				for (const cle of ['kind-not-automated', 'kind-not-automated-generic', 'tax-line-without-base']) {
					const v = texte.match(new RegExp(`^reconciliation-failed-vat-${cle} = (.*)$`, 'm'))?.[1] ?? '';
					expect(v, `${l} ${cle}`).not.toContain(AUCUNE[l]);
				}
				for (const cle of ['code-not-valid-for-method', 'tax-line-not-allowed']) {
					const v = texte.match(new RegExp(`^reconciliation-failed-vat-${cle} = (.*)$`, 'm'))?.[1] ?? '';
					expect(v, `${l} ${cle}`).toMatch(ACTIVITE[l]);
				}
			}
		});

		it('« Aucune », jamais « Sans code », dans les phrases de refus de la TVA', () => {
			for (const code of Object.keys(EXPECTED_KEYS).filter((c) => c.startsWith('VAT_'))) {
				expect(failedProposalLabel(code)).not.toContain('Sans code');
			}
		});
	});

	// Story 67-1b (#401, AC 3) — les frais de rappel.
	it('DUNNING_FEE_ACCOUNT_NOT_CONFIGURED au groupe : cite `details.fees` et renvoie aux réglages des rappels', () => {
		const label = failedProposalLabel('DUNNING_FEE_ACCOUNT_NOT_CONFIGURED', { fees: '20.00' });
		expect(calls).toEqual(['reconciliation-failed-dunning-fee-account-not-configured-fees']);
		expect(label).toContain('20.00');
		expect(label).toContain('Rappels débiteurs');
	});

	it('RECONCILIATION_FEE_AMOUNT_NOT_EXACT renvoie au règlement depuis la fiche de la facture', () => {
		const label = failedProposalLabel('RECONCILIATION_FEE_AMOUNT_NOT_EXACT', {
			amountDue: '100.00',
			dunningFees: '20.00',
			transactionAmount: '110.00',
		});
		expect(label).toContain('fiche de la facture');
	});

	it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT, rôle `dunning_fee_income` : renvoi aux réglages des rappels ; rôle inconnu : repli', () => {
		const label = failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
			role: 'dunning_fee_income',
		});
		expect(calls).toEqual(['reconciliation-failed-dunning-fee-account-is-claim-account']);
		expect(label).toContain('Rappels débiteurs');
		calls.length = 0;
		failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', { role: 'inconnu' });
		expect(calls).toEqual(['reconciliation-failed-counterparty-is-claim-account']);
	});

	// Story 74-2 (#1596, D7) — les deux libellés neufs, repli égal mot pour mot à la valeur fr-CH.
	it('RECONCILIATION_ALREADY_POSTED_BY_PROVIDER → dit de rattacher la transaction, repli = fr-CH', () => {
		const label = failedProposalLabel('RECONCILIATION_ALREADY_POSTED_BY_PROVIDER', {
			journalEntryId: 42,
		});
		expect(calls).toEqual(['reconciliation-failed-already-posted-by-provider']);
		expect(label).toBe(valeurFr('reconciliation-failed-already-posted-by-provider'));
		expect(label).toContain('« Rattacher à une écriture existante »');
	});

	it('RECONCILIATION_POSSIBLY_ALREADY_BOOKED → rattacher, ou refaire et confirmer, repli = fr-CH (#2370)', () => {
		const label = failedProposalLabel('RECONCILIATION_POSSIBLY_ALREADY_BOOKED', {
			journalEntryIds: [31, 30],
		});
		expect(calls).toEqual(['reconciliation-failed-possibly-already-booked']);
		expect(label).toBe(valeurFr('reconciliation-failed-possibly-already-booked'));
		expect(label).toContain('« Rattacher à une écriture existante »');
	});

	it('BANK_ACCOUNT_IS_PROVIDER → le compte est le solde d’un prestataire, repli = fr-CH', () => {
		const label = failedProposalLabel('BANK_ACCOUNT_IS_PROVIDER', { bankAccountId: 7 });
		expect(calls).toEqual(['reconciliation-failed-bank-account-is-provider']);
		expect(label).toBe(valeurFr('reconciliation-failed-bank-account-is-provider'));
		expect(label).toContain('prestataire');
	});

	// Story 88-1b (AC-13) — le refus d'un compte gelé nomme le compte et la borne, en date
	// suisse ; le niveau n'y change rien (une création est refusée aux deux niveaux).
	it('ACCOUNT_FROZEN + details → le compte et la borne en date suisse', () => {
		const label = failedProposalLabel('ACCOUNT_FROZEN', {
			accountId: 4,
			accountNumber: '1020',
			level: 'amounts',
			frozenThrough: '2026-06-30',
			attempted: '2026-06-20',
		});
		expect(calls).toEqual(['reconciliation-failed-account-frozen']);
		expect(label).toContain('1020');
		expect(label).toContain('30.06.2026');
	});

	// Story 28-4b (#642, AC13) — le refus d'un compte clos (compte clos dans un autre
	// onglet pendant l'examen des propositions) dit le geste qui le lève.
	it('BANK_ACCOUNT_CLOSED → le compte est clos, « rouvrez d’abord le compte » (C-28-4-27)', () => {
		const label = failedProposalLabel('BANK_ACCOUNT_CLOSED', { bankAccountId: 7 });
		expect(calls).toEqual(['reconciliation-failed-bank-account-closed']);
		expect(label).toContain('clos');
		expect(label).toContain('rouvrez d’abord le compte');
	});

	// Story 27-4 (#634, C-27-4-8) — `race_during_update` : la transaction a changé pendant le
	// traitement, peut-être supprimée ; le libellé ne dit plus « déjà réconciliée ».
	it('RECONCILIATION_ALREADY_RECONCILED + race_during_update → libellé « modifiée pendant le traitement »', () => {
		const label = failedProposalLabel('RECONCILIATION_ALREADY_RECONCILED', {
			reason: 'race_during_update',
		});
		expect(calls).toEqual(['reconciliation-failed-changed-during-batch']);
		expect(label).toContain('modifiée pendant le traitement');
		expect(label).not.toContain('déjà réconciliée');
	});

	// Story 28-5b (#526, AC7 b, V6, C-28-5-21) — le refus d'un lot dit où annuler le rejet, et son
	// repli égale mot pour mot la valeur fr-CH (apostrophe `’` comprise).
	it('RECONCILIATION_ALREADY_REJECTED → libellé qui dit où annuler le rejet, repli = fr-CH', () => {
		const label = failedProposalLabel('RECONCILIATION_ALREADY_REJECTED');
		expect(calls).toEqual(['reconciliation-failed-already-rejected']);
		const attendu = valeurFr('reconciliation-failed-already-rejected');
		expect(attendu).toBeDefined();
		expect(label).toBe(attendu);
		expect(label).toContain('Son rejet s’annule depuis le détail de son import (Importer des relevés).');
	});

	it('RECONCILIATION_ALREADY_RECONCILED avec une autre raison → libellé générique', () => {
		failedProposalLabel('RECONCILIATION_ALREADY_RECONCILED', { reason: 'other_reason' });
		expect(calls).toEqual(['reconciliation-errors-already-reconciled']);
	});

	it('RECONCILIATION_ALREADY_RECONCILED sans details → libellé générique', () => {
		const label = failedProposalLabel('RECONCILIATION_ALREADY_RECONCILED');
		expect(calls).toEqual(['reconciliation-errors-already-reconciled']);
		expect(label).toContain('déjà réconciliée');
	});

	for (const [code, key] of Object.entries(EXPECTED_KEYS)) {
		it(`${code} → ${key}, libellé distinct du repli`, () => {
			const label = failedProposalLabel(code);
			expect(calls).toEqual([key]);
			// Le repli cite le code brut : un libellé traduit ne le cite pas.
			expect(label).not.toContain(code);
			expect(label).not.toBe(failedProposalLabel('__CODE_INCONNU__'));
			expect(label.trim().length).toBeGreaterThan(0);
		});
	}

	it('un code inconnu rend le repli, avec le code brut', () => {
		const label = failedProposalLabel('NEW_SERVER_CODE');
		expect(calls).toEqual(['reconciliation-failed-unknown']);
		expect(label).toContain('NEW_SERVER_CODE');
	});

	it('ACCOUNT_NOT_POSTABLE nomme les numéros de details.rejected', () => {
		const label = failedProposalLabel('ACCOUNT_NOT_POSTABLE', {
			rejected: [
				{ accountId: 1, accountNumber: '1000' },
				{ accountId: 2, accountNumber: '3000' },
			],
		});
		expect(calls).toEqual(['reconciliation-failed-account-not-postable']);
		expect(label).toContain('1000, 3000');
		expect(label).not.toContain('undefined');
	});

	it.each([
		['absent', undefined],
		['null', null],
		['une chaîne', 'rejected'],
		['un objet sans rejected', { lockedThrough: '2026-01-31' }],
		['rejected non tableau', { rejected: 'x' }],
		['rejected vide', { rejected: [] }],
		['entrées sans accountNumber chaîne', { rejected: [null, 3, { accountId: 1 }, { accountNumber: 42 }] }],
	])('ACCOUNT_NOT_POSTABLE, details %s → libellé sans numéros, sans exception', (_, details) => {
		const label = failedProposalLabel('ACCOUNT_NOT_POSTABLE', details);
		expect(calls).toEqual(['reconciliation-failed-account-not-postable-generic']);
		expect(label).not.toContain('undefined');
		expect(label).not.toContain('null');
	});

	// Story 15-12b (#543, AC 11) — le filet sous un bilan clos : l'exercice nommé.
	it('LATER_FISCAL_YEAR_CLOSED nomme l’exercice de details.fiscalYearName', () => {
		const label = failedProposalLabel('LATER_FISCAL_YEAR_CLOSED', {
			fiscalYearId: 7,
			fiscalYearName: 'Exercice 2027',
		});
		expect(calls).toEqual(['reconciliation-failed-later-fiscal-year-closed']);
		expect(label).toContain('« Exercice 2027 »');
		expect(label).not.toContain('LATER_FISCAL_YEAR_CLOSED');
	});

	it.each([
		['absent', undefined],
		['null', null],
		['sans fiscalYearName', { fiscalYearId: 7 }],
		['nom non chaîne', { fiscalYearName: 2027 }],
		['nom vide', { fiscalYearName: '  ' }],
	])('LATER_FISCAL_YEAR_CLOSED, details %s → repli sans nom', (_cas, details) => {
		const label = failedProposalLabel('LATER_FISCAL_YEAR_CLOSED', details);
		expect(calls).toEqual(['reconciliation-failed-later-fiscal-year-closed-generic']);
		expect(label).not.toContain('undefined');
		expect(label).not.toContain('«');
	});

	it('PERIOD_LOCKED ne lit pas son details (limite assumée, C32)', () => {
		const label = failedProposalLabel('PERIOD_LOCKED', {
			lockedThrough: '2026-03-31',
			attempted: '2026-03-15',
		});
		expect(label).not.toContain('2026-03-31');
	});

	// Revue de code P1 (E1, choix C-15-5c-3) : cette raison-là a son libellé. Depuis la
	// Story 28-7 (#548), la proposition et l'acceptation partagent la même fenêtre de dates :
	// la raison ne se rencontre plus que par une facture redatée entre-temps ou un appel
	// d'API, et le libellé ne parle plus d'une facture « proposée ».
	it('RECONCILIATION_INVOICE_NOT_ELIGIBLE : libellé dédié au paiement antérieur à la facture', () => {
		const label = failedProposalLabel('RECONCILIATION_INVOICE_NOT_ELIGIBLE', {
			reason: 'payment_date_before_invoice_date',
		});
		expect(calls).toEqual(['reconciliation-failed-payment-before-invoice']);
		// Story 30-1b : le nombre de jours est lu sur `details.tolerance_days`, repli 1 (ici
		// absent : un refus d'avant le champ).
		// Story 116-1 : ce libellé ne nomme plus de durée, un jour ou un mois pour un loyer.
		expect(label).toContain('daté trop tôt avant la facture');
		expect(label).not.toContain('proposée');
	});

	// Story 15-6b (#474, AC7) — deux remèdes selon `details.role`.
	it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT, role counterparty : relier le compte bancaire', () => {
		const label = failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
			bankAccountId: 3,
			accountId: 7,
			accountNumber: '1100',
			claim: 'receivable',
			role: 'counterparty',
		});
		expect(calls).toEqual(['reconciliation-failed-counterparty-is-claim-account']);
		expect(label).toContain('propre compte de banque');
	});

	it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT, role rounding : renvoi aux réglages (mutation : rôle ignoré)', () => {
		const label = failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
			accountId: 7,
			accountNumber: '1100',
			claim: 'receivable',
			role: 'rounding',
		});
		expect(calls).toEqual(['reconciliation-failed-rounding-account-is-claim-account']);
		expect(label).toContain('Administration → Facturation');
	});

	it.each([
		['role non chaîne', { role: 1 }],
		['details absent', null],
	])('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT (%s) → libellé du compte bancaire', (_cas, details) => {
		failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details);
		expect(calls).toEqual(['reconciliation-failed-counterparty-is-claim-account']);
	});

	it.each([
		['invoice_already_paid', { reason: 'invoice_already_paid' }],
		['payment_date_outside_window', { reason: 'payment_date_outside_window', window_days: 30 }],
		['raison non chaîne', { reason: 1 }],
		['details absent', null],
	])('RECONCILIATION_INVOICE_NOT_ELIGIBLE (%s) garde le libellé générique', (_cas, details) => {
		failedProposalLabel('RECONCILIATION_INVOICE_NOT_ELIGIBLE', details);
		expect(calls).toEqual(['reconciliation-errors-invoice-not-eligible']);
	});

	it('RECONCILIATION_INVOICE_NOT_ELIGIBLE + race_during_update → modifiée, recommencez (87-9)', () => {
		const label = failedProposalLabel('RECONCILIATION_INVOICE_NOT_ELIGIBLE', { reason: 'race_during_update' });
		expect(calls).toEqual(['reconciliation-failed-invoice-changed']);
		expect(label).toBe(valeurFr('reconciliation-failed-invoice-changed'));
		expect(label).toContain('Recommencez.');
	});

	it('la même raison, en règlement groupé : la facture est à rajouter (87-9)', () => {
		const label = failedProposalLabel(
			'RECONCILIATION_INVOICE_NOT_ELIGIBLE',
			{ reason: 'race_during_update' },
			{ group: true, differenceAccountId: null },
		);
		expect(calls).toEqual(['reconciliation-failed-invoice-changed-group']);
		expect(label).toBe(valeurFr('reconciliation-failed-invoice-changed-group'));
		expect(label).toContain('Ajoutez-la de nouveau');
	});

	// ---------------------------------------------------------------------------------------
	// Story 30-1b (#686) — T-b28 (libellés neufs) et T-b38 (libellés lus sur `details`)
	// ---------------------------------------------------------------------------------------

	it('T-b38 — payment_date_before_invoice_date lit tolerance_days : 7 pour un fournisseur', () => {
		const label = failedProposalLabel('RECONCILIATION_INVOICE_NOT_ELIGIBLE', {
			reason: 'payment_date_before_invoice_date',
			tolerance_days: 7,
		});
		expect(calls).toEqual(['reconciliation-failed-payment-before-invoice-days']);
		expect(label).toContain('plus de 7 jours avant la facture');
	});

	it('T-b38 — tolerance_days 1 explicite ⇒ le libellé sans nombre', () => {
		const label = failedProposalLabel('RECONCILIATION_INVOICE_NOT_ELIGIBLE', {
			reason: 'payment_date_before_invoice_date',
			tolerance_days: 1,
		});
		expect(calls).toEqual(['reconciliation-failed-payment-before-invoice']);
		expect(label).toBe(valeurFr('reconciliation-failed-payment-before-invoice'));
	});

	it.each([
		['absent', { reason: 'payment_date_before_invoice_date' }],
		['non entier', { reason: 'payment_date_before_invoice_date', tolerance_days: 1.5 }],
		['chaîne', { reason: 'payment_date_before_invoice_date', tolerance_days: '7' }],
		['nul ou négatif', { reason: 'payment_date_before_invoice_date', tolerance_days: 0 }],
	])('T-b38 — tolerance_days %s ⇒ repli 1', (_cas, details) => {
		expect(failedProposalLabel('RECONCILIATION_INVOICE_NOT_ELIGIBLE', details)).toContain(
			'trop tôt',
		);
	});

	it('T-b38 — SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT, claim payable : le compte créanciers', () => {
		const label = failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
			bankAccountId: 3,
			accountId: 9,
			accountNumber: '2000',
			claim: 'payable',
			role: 'counterparty',
		});
		expect(calls).toEqual(['reconciliation-failed-counterparty-is-payable-account']);
		expect(label).toContain('créanciers');
		expect(label).not.toContain('débiteurs');
	});

	it('T-b38 — claim receivable : le compte débiteurs, comme avant', () => {
		failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', {
			claim: 'receivable',
			role: 'counterparty',
		});
		expect(calls).toEqual(['reconciliation-failed-counterparty-is-claim-account']);
	});

	it('T-b28 — supplier_invoice_in_payment_batch : une mise en garde et le manuel, aucun geste (fix-2348)', () => {
		const label = failedProposalLabel('RECONCILIATION_INVOICE_NOT_ELIGIBLE', {
			reason: 'supplier_invoice_in_payment_batch',
			paymentBatchId: 4,
		});
		expect(calls).toEqual(['reconciliation-failed-supplier-invoice-in-batch']);
		expect(label).toContain('elle serait payée deux fois');
		expect(label).toContain('« Quel geste pour quel paiement »');
		expect(label.toLowerCase()).not.toMatch(/annul|confirm|écriture manuelle/);
	});

	// Revue de code P1 de la 30-1b (INFO de la lentille A) : le geste juste est de traiter la
	// facture ; « Écriture manuelle » (geste rebaptisé par la 34-3) n'est conseillée que sous
	// condition, sans quoi elle compterait la charge ou le produit deux fois (encadré L1 du manuel).
	it.each([
		// Story v017-4b (#849, décision Q4) : l'état `open` se nomme « validée ».
		['invoice_candidate', 'reconciliation-failed-rule-masked-invoice-candidate', 'facture fournisseur validée', 'acceptez la facture proposée'],
		[undefined, 'reconciliation-failed-rule-masked', 'une facture correspond', 'traitez la facture'],
	])('T-b28 — RECONCILIATION_RULE_MASKED (%s) ⇒ %s', (reason, key, contenu, geste) => {
		const label = failedProposalLabel(
			'RECONCILIATION_RULE_MASKED',
			reason === undefined ? undefined : { reason },
		);
		expect(calls).toEqual([key]);
		expect(label).toContain(contenu);
		expect(label).toContain(geste);
		expect(label).toContain('N’utilisez « Écriture manuelle » que si');
		expect(label.toLowerCase()).not.toContain('confirm');
	});

	// fix-2348 (#2348) — ces deux raisons ne conseillent plus de geste : elles renvoient au manuel.
	it.each([
		['payment_batch', 'reconciliation-failed-rule-masked-payment-batch', 'lot de paiement'],
		['invoice_slightly_overpaid', 'reconciliation-failed-rule-masked-overpaid', 'quelques centimes'],
	])('fix-2348 — RECONCILIATION_RULE_MASKED (%s) renvoie au manuel', (reason, key, contenu) => {
		const label = failedProposalLabel('RECONCILIATION_RULE_MASKED', { reason });
		expect(calls).toEqual([key]);
		expect(label).toContain(contenu);
		expect(label).toContain('« Quel geste pour quel paiement »');
		expect(label).not.toContain('Écriture manuelle');
	});

	// Story 120-1 (#2092) — la référence QR du paiement désigne une facture : le libellé la nomme
	// (à défaut de numéro, `#id`) sans conseiller de geste, que donne le manuel.
	it.each([
		[{ invoiceId: 88, invoiceNumber: 'F-2026-0088' }, 'facture F-2026-0088.'],
		[{ invoiceId: 88, invoiceNumber: null }, 'facture #88.'],
	])('120-1 — RECONCILIATION_RULE_MASKED (invoice_designated_by_reference) %o', (facture, contenu) => {
		const label = failedProposalLabel('RECONCILIATION_RULE_MASKED', {
			reason: 'invoice_designated_by_reference',
			invoiceState: 'open',
			...facture,
		});
		expect(calls).toEqual(['reconciliation-failed-rule-masked-designated']);
		expect(label).toContain(contenu);
		expect(label).toContain('Rechargez la page');
		expect(label).toBe(
			valeurFr(calls[0])?.replace('{ $invoice }', facture.invoiceNumber ?? `#${facture.invoiceId}`),
		);
	});

	it.each([
		['RECONCILIATION_TRANSACTION_NOT_DEBIT', 'facture fournisseur'],
		['RECONCILIATION_AMOUNT_MISMATCH', 'total exact'],
		['RECONCILIATION_SUPPLIER_PAYMENT_HOLD', 'Une autre facture fournisseur de ce montant'],
	])('T-b28 — %s : libellé dédié', (code, contenu) => {
		expect(failedProposalLabel(code)).toContain(contenu);
	});

	it('T-b28 — les replis des clés neuves égalent le catalogue fr-CH', () => {
		const cas: [string, unknown, Record<string, string>?][] = [
			['RECONCILIATION_TRANSACTION_NOT_DEBIT', undefined],
			['RECONCILIATION_AMOUNT_MISMATCH', undefined],
			['RECONCILIATION_SUPPLIER_PAYMENT_HOLD', undefined],
			['RECONCILIATION_RULE_MASKED', { reason: 'payment_batch' }],
			['RECONCILIATION_RULE_MASKED', { reason: 'invoice_candidate' }],
			['RECONCILIATION_RULE_MASKED', { reason: 'invoice_slightly_overpaid' }],
			['RECONCILIATION_RULE_MASKED', undefined],
			['RECONCILIATION_INVOICE_NOT_ELIGIBLE', { reason: 'supplier_invoice_in_payment_batch' }],
			['SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', { claim: 'payable' }],
			['INACTIVE_OR_INVALID_ACCOUNTS', undefined],
		];
		for (const [code, details] of cas) {
			calls.length = 0;
			const label = failedProposalLabel(code, details);
			const attendu = valeurFr(calls[0]);
			expect(attendu, calls[0]).toBeDefined();
			expect(label, code).toBe(attendu);
		}
		calls.length = 0;
		const label = failedProposalLabel('RECONCILIATION_INVOICE_NOT_ELIGIBLE', {
			reason: 'payment_date_before_invoice_date',
			tolerance_days: 7,
		});
		expect(label).toBe(valeurFr(calls[0])?.replace('{ $days }', '7'));
	});
});

// Story 43-3 (#823, AC4, D5) — les deux codes neufs, par raison, et le discriminant `group` :
// chaque forme et chaque cause, avec et sans discriminant.
describe('failedProposalLabel — règlement groupé (Story 43-3)', () => {
	const GROUP = { group: true, differenceAccountId: 6940 } as const;

	beforeEach(() => {
		calls.length = 0;
	});

	it.each([
		['too_few', 'reconciliation-failed-group-too-few'],
		['too_many', 'reconciliation-failed-group-too-many'],
		['duplicate', 'reconciliation-failed-group-duplicate'],
		['difference_account_required', 'reconciliation-failed-group-difference-account-required'],
		['autre', 'reconciliation-failed-group-invalid'],
	])('RECONCILIATION_GROUP_INVALID, reason %s → %s', (reason, key) => {
		failedProposalLabel('RECONCILIATION_GROUP_INVALID', { reason });
		expect(calls).toEqual([key]);
	});

	it('RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE nomme le plafond lu dans details', () => {
		const label = failedProposalLabel('RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE', {
			gap: '-6.00',
			maxDifference: '5.00',
		});
		expect(calls).toEqual(['reconciliation-failed-group-difference-too-large']);
		expect(label).toContain('(5.00)');
	});

	it('ROUNDING_ACCOUNT_NOT_CONFIGURED : la forme du groupe avec le discriminant, celle de l’unitaire sans', () => {
		failedProposalLabel('ROUNDING_ACCOUNT_NOT_CONFIGURED', null, GROUP);
		expect(calls).toEqual(['reconciliation-failed-group-rounding-not-configured']);
		calls.length = 0;
		const unitaire = failedProposalLabel('ROUNDING_ACCOUNT_NOT_CONFIGURED', null);
		expect(calls).toEqual(['error-rounding-account-not-configured']);
		// Story 102-2 (#1924) : le repli égale le catalogue fr-CH (mutation M4).
		expect(unitaire).toBe(valeurFr('error-rounding-account-not-configured'));
	});

	it.each([
		['VALIDATION_ERROR', { reason: 'counterparty_equals_bank_ledger' }, 'reconciliation-failed-group-account-is-bank', 'error-validation'],
		['ACCOUNT_NOT_FOUND', { missingAccountIds: [6940] }, 'reconciliation-failed-group-account-not-found', 'reconciliation-failed-account-not-found'],
		[
			'ACCOUNT_NOT_POSTABLE',
			{ rejected: [{ accountId: 6940, accountNumber: '6940' }] },
			'reconciliation-failed-group-account-not-postable',
			'reconciliation-failed-account-not-postable',
		],
		['ACCOUNT_NOT_POSTABLE', {}, 'reconciliation-failed-group-account-not-postable-generic', 'reconciliation-failed-account-not-postable-generic'],
		[
			'ACCOUNT_IN_FOREIGN_CURRENCY',
			{ accountId: 6940, currency: 'EUR' },
			'reconciliation-failed-group-account-foreign-currency',
			'error-account-in-foreign-currency',
		],
		[
			'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT',
			{ accountId: 6940, accountNumber: '6940', claim: 'receivable', role: 'counterparty' },
			'reconciliation-failed-group-account-is-claim',
			'reconciliation-failed-counterparty-is-claim-account',
		],
	])('%s : compte de l’écart avec le discriminant, libellé de l’unitaire sans', (code, details, groupKey, unitKey) => {
		failedProposalLabel(code, details, GROUP);
		expect(calls).toEqual([groupKey]);
		expect(isDifferenceAccountRefusal(code, details, 6940)).toBe(true);
		calls.length = 0;
		failedProposalLabel(code, details);
		expect(calls).toEqual([unitKey]);
	});

	it('VALIDATION_ERROR d’une autre raison : libellé générique, même avec le discriminant', () => {
		failedProposalLabel('VALIDATION_ERROR', { reason: 'splits_count_out_of_range' }, GROUP);
		expect(calls).toEqual(['error-validation']);
		expect(isDifferenceAccountRefusal('VALIDATION_ERROR', { reason: 'x' }, 6940)).toBe(false);
	});

	it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT avec bankAccountId (configuration) : libellé existant, hors sélecteur', () => {
		const details = {
			accountId: 1100,
			accountNumber: '1100',
			claim: 'receivable',
			role: 'counterparty',
			bankAccountId: 3,
		};
		failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, GROUP);
		expect(calls).toEqual(['reconciliation-failed-counterparty-is-claim-account']);
		expect(isDifferenceAccountRefusal('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, 6940)).toBe(false);
	});

	it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT dont accountId n’est pas le compte envoyé : hors sélecteur', () => {
		const details = { accountId: 1100, claim: 'receivable', role: 'counterparty' };
		failedProposalLabel('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, GROUP);
		expect(calls).toEqual(['reconciliation-failed-counterparty-is-claim-account']);
		expect(isDifferenceAccountRefusal('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, 6940)).toBe(false);
		// Aucun compte envoyé : jamais la cause « compte de l'écart ».
		expect(isDifferenceAccountRefusal('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', details, null)).toBe(false);
	});

	it('SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT, role rounding : renvoi aux réglages, même avec le discriminant', () => {
		failedProposalLabel(
			'SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT',
			{ accountId: 6960, role: 'rounding', claim: 'receivable' },
			GROUP,
		);
		expect(calls).toEqual(['reconciliation-failed-rounding-account-is-claim-account']);
	});

	it('difference_account_required est une cause du compte de l’écart ; too_few ne l’est pas', () => {
		expect(
			isDifferenceAccountRefusal('RECONCILIATION_GROUP_INVALID', { reason: 'difference_account_required' }, null),
		).toBe(true);
		expect(isDifferenceAccountRefusal('RECONCILIATION_GROUP_INVALID', { reason: 'too_few' }, 6940)).toBe(false);
		expect(isDifferenceAccountRefusal('PERIOD_LOCKED', null, 6940)).toBe(false);
	});

	it('les replis des clés neuves égalent le catalogue fr-CH', () => {
		const cas: [string, unknown, typeof GROUP | undefined][] = [
			['RECONCILIATION_GROUP_INVALID', { reason: 'too_few' }, undefined],
			['RECONCILIATION_GROUP_INVALID', { reason: 'duplicate' }, undefined],
			['RECONCILIATION_GROUP_INVALID', { reason: 'difference_account_required' }, undefined],
			['RECONCILIATION_GROUP_INVALID', {}, undefined],
			['RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE', {}, undefined],
			['ROUNDING_ACCOUNT_NOT_CONFIGURED', null, GROUP],
			['VALIDATION_ERROR', { reason: 'counterparty_equals_bank_ledger' }, GROUP],
			['ACCOUNT_NOT_FOUND', {}, GROUP],
			['ACCOUNT_NOT_POSTABLE', {}, GROUP],
			['SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT', { accountId: 6940, role: 'counterparty' }, GROUP],
		];
		for (const [code, details, group] of cas) {
			calls.length = 0;
			const label = failedProposalLabel(code, details, group);
			const attendu = valeurFr(calls[0]);
			expect(attendu, calls[0]).toBeDefined();
			expect(label, code).toBe(attendu);
		}
		calls.length = 0;
		const max = failedProposalLabel('RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE', { maxDifference: '5.00' });
		expect(max).toBe(valeurFr(calls[0])?.replace('{ $max }', '5.00'));
		// Revue P1 (B-L9) : le plafond de 50 n'est plus écrit en dur dans le libellé.
		calls.length = 0;
		const trop = failedProposalLabel('RECONCILIATION_GROUP_INVALID', { reason: 'too_many' });
		expect(valeurFr(calls[0])).toContain('{ $max }');
		expect(trop).toBe(valeurFr(calls[0])?.replace('{ $max }', '50'));
		calls.length = 0;
		const num = failedProposalLabel('ACCOUNT_NOT_POSTABLE', { rejected: [{ accountNumber: '6900' }] }, GROUP);
		expect(num).toBe(valeurFr(calls[0])?.replace('{ $numbers }', '6900'));
	});
});

describe('fiscalYearName', () => {
	it('ne rend qu’un nom chaîne non vide', () => {
		expect(fiscalYearName({ fiscalYearName: 'FY 2027' })).toBe('FY 2027');
		expect(fiscalYearName({ fiscalYearName: '' })).toBeNull();
		expect(fiscalYearName({})).toBeNull();
		expect(fiscalYearName('x')).toBeNull();
	});
});

describe('failureReason', () => {
	it('ne rend que la raison chaîne d’un objet', () => {
		expect(failureReason({ reason: 'x' })).toBe('x');
		expect(failureReason({ reason: 3 })).toBeNull();
		expect(failureReason('x')).toBeNull();
		expect(failureReason(null)).toBeNull();
		expect(failureReason([])).toBeNull();
	});
});

describe('rejectedAccountNumbers', () => {
	it('garde les seules entrées de la forme attendue', () => {
		expect(
			rejectedAccountNumbers({
				rejected: [{ accountNumber: '1000' }, { accountNumber: '' }, { accountNumber: 7 }, 'x'],
			}),
		).toEqual(['1000']);
	});
});
