/**
 * Story 73-1a (#984) — les valeurs d'un compte bancaire sous la forme que compare la règle du
 * conflit de version de la 34-6 (`companyEditConflict`, `features/settings/company-conflict.ts`).
 *
 * Cette règle compare des chaînes (`CompanyFieldValue`). Un compte porte aussi un booléen
 * (« principal ») et des identifiants (compte lié, compte de frais, compte de versement) :
 * {@link bankAccountConflictValues} les range sous une **forme canonique de chaîne**
 * (`'true'`/`'false'`, l'identifiant en décimal, `null` → `''`), pour `base`, `stored` et `input`
 * à l'identique. L'affichage de ces champs ne passe jamais par cette forme : l'écran rend le
 * libellé du compte, ou « oui »/« non ».
 *
 * Les comparaisons portent sur ce que le serveur range : `trim()`, vide ⇔ `null` (règle par
 * défaut de `normalizeCompanyValue`), IBAN et QR-IBAN sans espaces et en majuscules
 * (`Iban::new`, `kesh-core/src/types/iban.rs`).
 */

import type { CompanyFieldNormalizer } from '$lib/features/settings/company-conflict';
import type { BankAccountSummary } from './bank-accounts.api';
import type { ConfigurableProvider } from './provider';

/** Les champs comparés, dans l'ordre où l'écran les affiche. */
export const BANK_ACCOUNT_CONFLICT_FIELDS = [
	'bankName',
	'description',
	'cardLast4',
	'provider',
	'providerAccount',
	'feeAccountId',
	'payoutBankAccountId',
	'iban',
	'qrIban',
	'journalAccountId',
	'isPrimary',
] as const;

/** Un champ comparé d'un compte bancaire. */
export type BankAccountConflictField = (typeof BANK_ACCOUNT_CONFLICT_FIELDS)[number];

/** Ce qu'un compte porte, du point de vue du formulaire de modification (ses champs, typés). */
export interface BankAccountEditSource {
	bankName: string;
	description: string | null;
	iban: string | null;
	qrIban: string | null;
	journalAccountId: number | null;
	isPrimary: boolean;
	cardLast4: string | null;
	provider: ConfigurableProvider | null;
	providerAccount: string | null;
	feeAccountId: number | null;
	payoutBankAccountId: number | null;
}

/**
 * Les champs du formulaire de modification d'un compte enregistré : la source commune de
 * l'ouverture du formulaire, de la copie `base` et du compte relu.
 */
export function bankAccountEditSourceOf(ba: BankAccountSummary): BankAccountEditSource {
	const provider: ConfigurableProvider | null =
		ba.provider === 'paypal' || ba.provider === 'wise' || ba.provider === 'stripe' ? ba.provider : null;
	const settings = provider !== null ? ba[provider] : null;
	return {
		bankName: ba.bankName,
		description: ba.description,
		iban: ba.iban,
		qrIban: ba.qrIban,
		journalAccountId: ba.journalAccountId,
		isPrimary: ba.isPrimary,
		cardLast4: ba.cardLast4,
		provider,
		providerAccount: settings?.account ?? null,
		feeAccountId: settings?.feeAccountId ?? null,
		payoutBankAccountId: ba.stripe?.payoutBankAccountId ?? null,
	};
}

const idOf = (id: number | null): string => (id === null ? '' : String(id));

/** Les valeurs d'un compte, une chaîne par champ comparé (forme canonique, voir l'en-tête). */
export function bankAccountConflictValues(
	source: BankAccountEditSource,
): Record<BankAccountConflictField, string> {
	return {
		bankName: source.bankName,
		description: source.description ?? '',
		cardLast4: source.cardLast4 ?? '',
		provider: source.provider ?? '',
		providerAccount: source.providerAccount ?? '',
		feeAccountId: idOf(source.feeAccountId),
		payoutBankAccountId: idOf(source.payoutBankAccountId),
		iban: source.iban ?? '',
		qrIban: source.qrIban ?? '',
		journalAccountId: idOf(source.journalAccountId),
		isPrimary: source.isPrimary ? 'true' : 'false',
	};
}

/** L'IBAN comme le serveur le range : sans espaces, en majuscules. */
function normalizeIban(value: string | null | undefined): string {
	return (value ?? '').replace(/\s+/g, '').toUpperCase();
}

/** Les normalisations propres au compte : l'IBAN et le QR-IBAN seuls diffèrent de la règle commune. */
export const BANK_ACCOUNT_CONFLICT_NORMALIZERS: Partial<
	Record<BankAccountConflictField, CompanyFieldNormalizer>
> = {
	iban: normalizeIban,
	qrIban: normalizeIban,
};
