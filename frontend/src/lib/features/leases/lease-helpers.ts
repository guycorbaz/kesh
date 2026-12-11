/**
 * Fonctions pures de la fiche de bail (Story 80-1b, AC-1 « lease-helpers.ts et ses tests (M6) »).
 *
 * Rien ici ne touche au DOM ni au réseau : l'écran (`LeaseForm.svelte`, les trois pages) n'y met
 * que du balisage.
 *
 * - (a) `proposedRentAccountId` — le compte proposé (F7) ;
 * - (b) `findDuplicateLease` — l'avertissement de doublon (F16) ;
 * - (c) `syncFirstRent` — la première ligne suit l'entrée (M15, Q-2) ;
 * - (d) `refusalPlace` — la table « refus du serveur → place à l'écran » (M4), contre les seize
 *   codes `LEASE_*` de la 80-1a ;
 * - (e) la règle du taux de TVA désactivé (H1, variante (b) de la 89-7) ;
 * - (f) `leaseStateTone` (`lease-status-tone.ts`) et la marque « Taux désactivé » (`rowRateDisabled`).
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { integerOf } from '$lib/shared/utils/number-input';
// Couplage transverse assumé (fiche 80-1b) : la grammaire d'un montant saisi est celle de
// l'article (48-10, `classifyPriceInput`), importée telle quelle, jamais recopiée.
import { classifyPriceInput, normalizePriceInput } from '$lib/features/products/product-helpers';
import type {
	LeaseListItem,
	LeaseRent,
	LeaseRequestBody,
	LeaseResponse
} from './leases.types';

// ---------------------------------------------------------------------------------------------
// Liste : pagination (Q-5, décision de Guy du 2026-12-10)
// ---------------------------------------------------------------------------------------------

/** Fiches par page de la liste (le défaut de la route) ; navigation par « Précédent » / « Suivant ». */
export const LEASE_PAGE_SIZE = 20;

/**
 * Lecture du formulaire pour F7 (compte proposé) et F16 (doublon) : la route donne au plus 100
 * fiches. Angle mort assumé : au-delà, l'avertissement de doublon peut ne pas voir un doublon
 * (sans effet sur les comptes).
 */
export const LEASE_LOOKUP_LIMIT = 100;

/** L'`offset` de la dernière page non vide : où revenir quand la page courante s'est vidée. */
export function lastPageOffset(total: number, limit: number): number {
	return total <= 0 ? 0 : Math.floor((total - 1) / limit) * limit;
}

// ---------------------------------------------------------------------------------------------
// Libellé d'état
// ---------------------------------------------------------------------------------------------

/**
 * Le mot de l'état. Une table de clés LITTÉRALES : un gabarit `leases-state-${état}` ferait
 * rougir le test des préfixes dynamiques d'`i18n-keys.test.ts`.
 */
export function leaseStateLabel(state: string): string {
	switch (state) {
		case 'upcoming':
			return i18nMsg('leases-state-upcoming', 'À venir');
		case 'current':
			return i18nMsg('leases-state-current', 'En cours');
		case 'ended':
			return i18nMsg('leases-state-ended', 'Terminé');
		case 'archived':
			return i18nMsg('leases-state-archived', 'Archivé');
		default:
			return state;
	}
}

// ---------------------------------------------------------------------------------------------
// (a) Compte proposé — F7
// ---------------------------------------------------------------------------------------------

/**
 * Le compte du loyer proposé à la création : celui de la fiche **la plus récente** (`createdAt`
 * le plus grand, à égalité l'`id` le plus grand), archivées comprises. Il n'est **pas proposé**
 * s'il est connu inactif (le serveur le refuserait) : on ne se rabat pas sur une autre fiche.
 */
export function proposedRentAccountId(
	leases: Pick<LeaseListItem, 'id' | 'createdAt' | 'rentAccountId'>[],
	accounts: { id: number; active: boolean }[]
): number | null {
	if (leases.length === 0) return null;
	const latest = leases.reduce((best, l) => {
		if (l.createdAt !== best.createdAt) return l.createdAt > best.createdAt ? l : best;
		return l.id > best.id ? l : best;
	});
	const account = accounts.find((a) => a.id === latest.rentAccountId);
	if (account !== undefined && !account.active) return null;
	return latest.rentAccountId;
}

// ---------------------------------------------------------------------------------------------
// (b) Doublon — F16
// ---------------------------------------------------------------------------------------------

function sameObject(a: string, b: string): boolean {
	return a.trim().toLowerCase() === b.trim().toLowerCase();
}

/**
 * Une fiche ACTIVE du même contact portant le même objet (comparé sans les blancs de tête et de
 * fin, sans la casse). Avertissement non bloquant, à la création seulement : la fiche éditée n'a
 * donc pas à s'exclure. Angle mort assumé : la liste lue s'arrête à 100 fiches.
 */
export function findDuplicateLease<T extends Pick<LeaseListItem, 'contact' | 'objectLabel' | 'active'>>(
	leases: T[],
	contactId: number | null,
	objectLabel: string
): T | null {
	if (contactId === null || objectLabel.trim() === '') return null;
	return (
		leases.find(
			(l) => l.active && l.contact.id === contactId && sameObject(l.objectLabel, objectLabel)
		) ?? null
	);
}

// ---------------------------------------------------------------------------------------------
// (c) Historique du loyer — M15 (Q-2)
// ---------------------------------------------------------------------------------------------

/** Trie l'historique par date croissante (dates ISO : l'ordre des chaînes est celui du temps). */
export function sortRents<T extends { validFrom: string }>(rents: T[]): T[] {
	return [...rents].sort((a, b) => (a.validFrom < b.validFrom ? -1 : a.validFrom > b.validFrom ? 1 : 0));
}

/**
 * La ligne la plus ancienne prend toujours la date d'entrée : si l'on corrige la date d'entrée,
 * cette ligne la suit (Q-2, tranchée par Guy le 2026-12-05).
 */
export function syncFirstRent<T extends { validFrom: string }>(rents: T[], startDate: string): T[] {
	if (rents.length === 0) return rents;
	return rents.map((r, i) => (i === 0 ? { ...r, validFrom: startDate } : r));
}

// ---------------------------------------------------------------------------------------------
// (e) Taux de TVA désactivé — H1
// ---------------------------------------------------------------------------------------------

/** Chargement des taux actifs : `loading`, `ready` ou `error`. */
export type VatLoadState = 'loading' | 'ready' | 'error';

/** Égalité par valeur (« 8.1 » = « 8.10 ») : les deux côtés viennent de colonnes `DECIMAL`. */
export function sameRate(a: string, b: string): boolean {
	try {
		return new Big(a).eq(new Big(b));
	} catch {
		return a === b;
	}
}

function hasRate(options: string[], rate: string): boolean {
	return options.some((o) => sameRate(o, rate));
}

/**
 * Le taux enregistré n'est plus actif. Ne se juge qu'une fois les taux actifs chargés
 * (`ready`) : pendant le chargement ou après un échec, rien n'est décidé (patron #882).
 */
export function isRateDisabled(rate: string, options: string[], state: VatLoadState): boolean {
	return state === 'ready' && !hasRate(options, rate);
}

/**
 * La valeur que montre le champ : **vide** tant qu'il porte encore le taux désactivé enregistré —
 * jamais une option de remplacement (la première option ne se choisit pas à la place de
 * l'utilisateur).
 */
export function fieldVatValue(
	current: string,
	saved: string | null,
	options: string[],
	state: VatLoadState
): string {
	if (saved !== null && isRateDisabled(saved, options, state) && sameRate(current, saved)) return '';
	return current;
}

/** L'avis « Le taux de ce bail (X %) a été désactivé : choisissez-en un. », tant que le champ est vide. */
export function showVatNotice(
	saved: string | null,
	shown: string,
	options: string[],
	state: VatLoadState
): boolean {
	return saved !== null && isRateDisabled(saved, options, state) && shown === '';
}

/** *Enregistrer* exige une valeur parmi les taux actifs (une fois les taux chargés). */
export function vatChoiceMissing(current: string, options: string[], state: VatLoadState): boolean {
	return state === 'ready' && !hasRate(options, current);
}

/**
 * Taux proposé à la création : 0,00 s'il est actif. **Rien ne retombe sur 8,10** : sans taux 0,00
 * actif, le champ reste vide et le choix est exigé.
 */
export function initialCreateVat(options: string[], state: VatLoadState): string {
	if (state !== 'ready') return '';
	return options.find((o) => sameRate(o, '0')) ?? '';
}

/** Marque « Taux désactivé » de la liste : bail ACTIF (un archivé ne se modifie plus) à taux désactivé. */
export function rowRateDisabled(
	lease: Pick<LeaseListItem, 'active' | 'vatRate'>,
	options: string[],
	state: VatLoadState
): boolean {
	return lease.active && isRateDisabled(lease.vatRate, options, state);
}

// ---------------------------------------------------------------------------------------------
// (d) Refus du serveur → place à l'écran — M4
// ---------------------------------------------------------------------------------------------

/** Quand recharger la fiche après un refus : d'office, sur invitation (au clic) ou jamais. */
export type ReloadMode = 'office' | 'invite' | 'aucun';

/**
 * Où montrer un refus. `field` : sous le champ dont l'`id` est `lease-f-<key>` ; `banner` : le
 * bandeau de la fiche, avec son mode de rechargement ; `notFound` : la page « Fiche introuvable » ;
 * `general` : le message général (bandeau, sans rechargement).
 */
export type RefusalPlace =
	| { kind: 'field'; key: string }
	| { kind: 'banner'; reload: ReloadMode }
	| { kind: 'notFound' }
	| { kind: 'general' };

/** Les dix noms JSON que `LEASE_FIELD_INVALID` peut nommer (80-1a, AC-9). */
const FIELD_INVALID_FIELDS: readonly string[] = [
	'objectLabel',
	'objectAddress',
	'dueTerms',
	'terminationTerms',
	'noticeMonths',
	'referenceRate',
	'cpiAtSignature',
	'depositAmount',
	'depositBank',
	'remark'
];

function field(key: string): RefusalPlace {
	return { kind: 'field', key };
}

/** Le refus d'une ligne : la ligne désignée, ou le tableau sans `rentIndex` (doublon de la base). */
function rentPlace(name: 'rentAmount' | 'validFrom', details?: Record<string, unknown>): RefusalPlace {
	const i = details?.rentIndex;
	if (typeof i !== 'number' || !Number.isInteger(i) || i < 0) return field('rents');
	// La date de la première ligne suit l'entrée et son champ est désactivé : le refus va à l'entrée.
	if (i === 0 && name === 'validFrom') return field('startDate');
	return field(`rent-${i}-${name}`);
}

/**
 * Table close des refus : les seize codes `LEASE_*` de la 80-1a, plus `NOT_FOUND`,
 * `OPTIMISTIC_LOCK_CONFLICT` et le repli. Un code ou un `field` absent retombe sur le message
 * général.
 */
export function refusalPlace(code: string, details?: Record<string, unknown>): RefusalPlace {
	switch (code) {
		case 'LEASE_END_BEFORE_START':
		case 'LEASE_FIXED_TERM_WITHOUT_END':
			return field('endDate');
		case 'LEASE_DEPOSIT_INCONSISTENT':
			return field('depositHeld');
		case 'LEASE_ACCOUNT_INVALID':
			return field('rentAccountId');
		case 'LEASE_AMOUNT_INVALID':
			return rentPlace('rentAmount', details);
		case 'LEASE_RENT_DATE_DUPLICATE':
		case 'LEASE_RENT_AFTER_END':
		case 'LEASE_FIRST_RENT_NOT_AT_START':
			return rentPlace('validFrom', details);
		case 'LEASE_RENTS_EMPTY':
		case 'LEASE_RENTS_TOO_MANY':
			return field('rents');
		case 'LEASE_FIELD_INVALID': {
			const f = details?.field;
			return typeof f === 'string' && FIELD_INVALID_FIELDS.includes(f) ? field(f) : { kind: 'general' };
		}
		case 'LEASE_VAT_RATE_INVALID':
			return field('vatRate');
		case 'LEASE_TENANT_INVALID':
		case 'LEASE_TENANT_ARCHIVED':
			return field('contactId');
		case 'LEASE_ARCHIVED':
		case 'LEASE_NOT_ARCHIVED':
			return { kind: 'banner', reload: 'office' };
		case 'OPTIMISTIC_LOCK_CONFLICT':
			return { kind: 'banner', reload: 'invite' };
		case 'NOT_FOUND':
			return { kind: 'notFound' };
		default:
			return { kind: 'general' };
	}
}

// ---------------------------------------------------------------------------------------------
// Formulaire : valeurs, contrôles de l'écran, corps envoyé
// ---------------------------------------------------------------------------------------------

/** Les valeurs saisies : des chaînes, comme les champs. */
export interface LeaseFormValues {
	contactId: number | null;
	objectLabel: string;
	objectAddress: string;
	startDate: string;
	fixedTerm: boolean;
	endDate: string;
	dueTerms: string;
	noticeMonths: string;
	terminationTerms: string;
	referenceRate: string;
	cpiAtSignature: string;
	lastAdjustmentDate: string;
	depositHeld: boolean;
	depositAmount: string;
	depositBank: string;
	depositDate: string;
	remark: string;
	rentAccountId: number | null;
	vatRate: string;
	rents: LeaseRent[];
}

/** Une fiche vide : une ligne d'historique, datée de l'entrée (encore vide). */
export function emptyFormValues(): LeaseFormValues {
	return {
		contactId: null,
		objectLabel: '',
		objectAddress: '',
		startDate: '',
		fixedTerm: false,
		endDate: '',
		dueTerms: '',
		noticeMonths: '',
		terminationTerms: '',
		referenceRate: '',
		cpiAtSignature: '',
		lastAdjustmentDate: '',
		depositHeld: false,
		depositAmount: '',
		depositBank: '',
		depositDate: '',
		remark: '',
		rentAccountId: null,
		vatRate: '',
		rents: [{ validFrom: '', rentAmount: '' }]
	};
}

/** Les valeurs d'une fiche lue : historique trié par date, nombres en chaînes. */
export function formValuesFromLease(l: LeaseResponse): LeaseFormValues {
	return {
		contactId: l.contact.id,
		objectLabel: l.objectLabel,
		objectAddress: l.objectAddress ?? '',
		startDate: l.startDate,
		fixedTerm: l.fixedTerm,
		endDate: l.endDate ?? '',
		dueTerms: l.dueTerms ?? '',
		noticeMonths: l.noticeMonths === null ? '' : String(l.noticeMonths),
		terminationTerms: l.terminationTerms ?? '',
		referenceRate: l.referenceRate ?? '',
		cpiAtSignature: l.cpiAtSignature ?? '',
		lastAdjustmentDate: l.lastAdjustmentDate ?? '',
		depositHeld: l.depositHeld,
		depositAmount: l.depositAmount ?? '',
		depositBank: l.depositBank ?? '',
		depositDate: l.depositDate ?? '',
		remark: l.remark ?? '',
		rentAccountId: l.rentAccountId,
		vatRate: l.vatRate,
		rents: sortRents(l.rents).map((r) => ({ ...r }))
	};
}

/** Nature d'un contrôle de l'écran ; l'écran en tire le message traduit. */
export type ClientError =
	| 'required'
	| 'ambiguous'
	| 'invalid'
	| 'negative'
	| 'negative-deposit'
	| 'invalid-notice'
	| 'choose-rate'
	| 'vat-unavailable';

function amountError(raw: string): ClientError | null {
	switch (classifyPriceInput(raw)) {
		case 'ok':
			return null;
		case 'empty':
			return 'required';
		case 'ambiguous':
			return 'ambiguous';
		case 'negative':
			return 'negative';
		default:
			return 'invalid';
	}
}

/**
 * Faut-il un avis pour des taux de TVA illisibles ? Non en lecture seule (le champ n'est pas
 * modifiable) ; non quand la liste a elle-même échoué (son avis suffit, un rechargement répare
 * les deux) ; et seulement une fois la liste connue.
 */
export function shouldNotifyVatError(o: {
	vatState: VatLoadState;
	listLoading?: boolean;
	listFailed?: boolean;
	readonly?: boolean;
}): boolean {
	return (
		o.vatState === 'error' && !o.readonly && !(o.listLoading ?? false) && !(o.listFailed ?? false)
	);
}

/**
 * Les contrôles de l'écran, **avant** l'envoi : obligatoires, montant ambigu (« 1.250 ») ou
 * illisible, taux à choisir. Les clés sont celles des `id` des champs (`lease-f-<clé>`).
 *
 * **Ne contrôle PAS** « fin avant l'entrée » ni « durée fixe sans fin » (L7) : le refus est celui
 * du serveur, que l'écran montre près du champ.
 */
export function validateLeaseForm(
	v: LeaseFormValues,
	vatOptions: string[],
	vatState: VatLoadState
): Record<string, ClientError> {
	const e: Record<string, ClientError> = {};
	if (v.contactId === null) e.contactId = 'required';
	if (v.objectLabel.trim() === '') e.objectLabel = 'required';
	if (v.startDate === '') e.startDate = 'required';
	if (v.rentAccountId === null) e.rentAccountId = 'required';
	// Taux illisibles : le refus le dit (et non « Choisissez un taux », sur un champ qu'on ne peut pas ouvrir).
	if (vatState === 'error') e.vatRate = 'vat-unavailable';
	else if (vatState !== 'ready' || vatChoiceMissing(v.vatRate, vatOptions, vatState)) e.vatRate = 'choose-rate';
	v.rents.forEach((r, i) => {
		// La première ligne prend la date d'entrée (M15) : sa date n'est jamais saisie.
		if (i > 0 && r.validFrom === '') e[`rent-${i}-validFrom`] = 'required';
		const a = amountError(r.rentAmount);
		if (a !== null) e[`rent-${i}-rentAmount`] = a;
	});
	if (v.depositHeld && v.depositAmount.trim() !== '') {
		const a = amountError(v.depositAmount);
		// Zéro est admis pour la garantie : le refus d'un montant négatif ne dit pas « supérieur à zéro ».
		if (a !== null) e.depositAmount = a === 'negative' ? 'negative-deposit' : a;
	}
	// Un préavis qui n'est pas un entier ne s'efface pas en silence (`integerOf` le rendrait `null`).
	// Borné de 0 à 24 comme le serveur : même refus, même message (« de 0 à 24 »).
	if (v.noticeMonths.trim() !== '') {
		const n = integerOf(v.noticeMonths.trim());
		if (n === null || n < 0 || n > 24) e.noticeMonths = 'invalid-notice';
	}
	if (v.referenceRate.trim() !== '' && !/^\d+([.,]\d+)?$/.test(v.referenceRate.trim())) {
		e.referenceRate = 'invalid';
	}
	return e;
}

function textOrNull(s: string): string | null {
	const t = s.trim();
	return t === '' ? null : t;
}

function dateOrNull(s: string): string | null {
	return s === '' ? null : s;
}

function amountOrNull(s: string): string | null {
	const t = s.trim();
	if (t === '') return null;
	return normalizePriceInput(t) ?? t;
}

/**
 * Le corps du `POST`/`PUT`. La plus ancienne ligne d'historique reprend la date d'entrée (M15) ;
 * les lignes partent **dans l'ordre affiché** (`rentIndex` du serveur en dépend) ; décocher la
 * garantie vide ses trois champs, qui ne sont pas envoyés (sinon `LEASE_DEPOSIT_INCONSISTENT` sur
 * des champs invisibles). `contactId` doit être choisi (contrôlé avant l'appel).
 */
export function buildLeaseBody(v: LeaseFormValues, version?: number): LeaseRequestBody {
	const rents = syncFirstRent(v.rents, v.startDate).map((r) => ({
		validFrom: r.validFrom,
		rentAmount: amountOrNull(r.rentAmount) ?? ''
	}));
	const body: LeaseRequestBody = {
		contactId: v.contactId as number,
		objectLabel: v.objectLabel.trim(),
		objectAddress: textOrNull(v.objectAddress),
		startDate: v.startDate,
		fixedTerm: v.fixedTerm,
		endDate: dateOrNull(v.endDate),
		dueTerms: textOrNull(v.dueTerms),
		noticeMonths: integerOf(v.noticeMonths),
		terminationTerms: textOrNull(v.terminationTerms),
		referenceRate: (() => {
			const t = textOrNull(v.referenceRate);
			return t === null ? null : t.replace(',', '.');
		})(),
		cpiAtSignature: textOrNull(v.cpiAtSignature),
		lastAdjustmentDate: dateOrNull(v.lastAdjustmentDate),
		depositHeld: v.depositHeld,
		depositAmount: v.depositHeld ? amountOrNull(v.depositAmount) : null,
		depositBank: v.depositHeld ? textOrNull(v.depositBank) : null,
		depositDate: v.depositHeld ? dateOrNull(v.depositDate) : null,
		remark: textOrNull(v.remark),
		rentAccountId: v.rentAccountId as number,
		vatRate: v.vatRate,
		rents
	};
	if (version !== undefined) body.version = version;
	return body;
}
