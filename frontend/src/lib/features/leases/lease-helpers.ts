/**
 * Fonctions pures de la fiche de bail (Story 80-1b, AC-1 « lease-helpers.ts et ses tests (M6) »).
 *
 * Rien ici ne touche au DOM ni au réseau : l'écran (`LeaseForm.svelte`, les trois pages) n'y met
 * que du balisage.
 *
 * - (a) `proposedRentAccountId` — le compte proposé (F7) ;
 * - (b) `findDuplicateLease` — l'avertissement de doublon (F16) ;
 * - (c) `syncFirstRent` — la première ligne suit l'entrée (M15, Q-2) ;
 * - (d) `refusalPlace` — la table « refus du serveur → place à l'écran » (M4), contre les quinze
 *   codes `LEASE_*` du guide et les trois refus du code TVA ;
 * - (e) le code TVA du bail (Story 80-1c) : proposition, affichage du champ, valeur envoyée,
 *   texte des avertissements, loyer TVA comprise ;
 * - (f) `leaseStateTone` (`lease-status-tone.ts`).
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { integerOf } from '$lib/shared/utils/number-input';
// Couplage transverse assumé (fiche 80-1b) : la grammaire d'un montant saisi est celle de
// l'article (48-10, `classifyPriceInput`), importée telle quelle, jamais recopiée.
import { classifyPriceInput, normalizePriceInput } from '$lib/features/products/product-helpers';
import { vatDefaultShown, type Lecture } from '$lib/features/accounts/vat-default';
import { JURIDICTION_SUISSE, codesDeVente, juridictionDe } from '$lib/features/vat-codes/vat-code-select';
import type { VatCodeResponse, VatMethod } from '$lib/features/vat-codes/vat-codes.types';
import type { VatSettingsResponse } from '$lib/features/vat-settings/vat-settings.types';
import type {
	LeaseListItem,
	LeaseRent,
	LeaseRequestBody,
	LeaseResponse,
	LeaseVatCodeIssue
} from './leases.types';

// ---------------------------------------------------------------------------------------------
// Liste : pagination (Q-5, décision de Guy du 2026-12-10)
// ---------------------------------------------------------------------------------------------

/**
 * Fiches par page de la liste (charte TA4, Q8 : 50 lignes par page, baux compris ; Story 80-1d) ;
 * navigation par « Précédent » / « Suivant ». La route en accepte 1 à 100 (défaut 20) : la liste
 * envoie toujours `limit`.
 */
export const LEASE_PAGE_SIZE = 50;

/** La vue de la liste que porte l'adresse (charte TA10, Story 80-1d) : noms de l'API. */
export interface LeaseListState {
	includeArchived: boolean;
	offset: number;
}

/**
 * Lit la vue de la liste dans l'adresse : `includeArchived=true` affiche les archives, `offset` un
 * entier positif ou nul. Une valeur illisible retombe sur le défaut (archives masquées, page 1).
 */
export function leaseListStateFromUrl(params: URLSearchParams): LeaseListState {
	const brut = params.get('offset') ?? '';
	const offset = /^\d+$/.test(brut) ? Number(brut) : 0;
	return {
		includeArchived: params.get('includeArchived') === 'true',
		offset: Number.isSafeInteger(offset) ? offset : 0
	};
}

/** La partie `?…` de l'adresse d'une vue ; les valeurs par défaut ne s'écrivent pas (`''` sinon). */
export function leaseListSearch(s: LeaseListState): string {
	const p = new URLSearchParams();
	if (s.includeArchived) p.set('includeArchived', 'true');
	if (s.offset > 0) p.set('offset', String(s.offset));
	const q = p.toString();
	return q === '' ? '' : `?${q}`;
}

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
// (e) Code TVA du bail — Story 80-1c
// ---------------------------------------------------------------------------------------------

/** Le chiffre du décompte d'un loyer exclu de la TVA (art. 21 LTVA) : le code « exclu » du jeu. */
export const CHIFFRE_LOYER_EXCLU = 230;
/** Le chiffre du décompte d'un loyer imposé par option (art. 22 LTVA). */
export const CHIFFRE_LOYER_OPTION = 205;

/**
 * Le code proposé à la création : l'**unique** code actif de genre `sale` (non `outside`), suisse,
 * au chiffre 230, valable pour la méthode de l'année (`method` nul : toute méthode). Lu par le
 * genre et le chiffre, jamais par le nom. Aucun ou plusieurs : rien, le champ reste vide.
 */
export function proposedLeaseVatCode(
	codes: readonly VatCodeResponse[],
	method: VatMethod | null
): number | null {
	const candidats = codes.filter(
		(c) =>
			c.active &&
			c.kind === 'sale' &&
			juridictionDe(c) === JURIDICTION_SUISSE &&
			c.formBox === CHIFFRE_LOYER_EXCLU &&
			(method === null || c.methods.includes(method))
	);
	return candidats.length === 1 ? candidats[0].id : null;
}

/**
 * Le champ *Code TVA* s'affiche-t-il ? Le prédicat des comptes et de l'article
 * (`vatDefaultShown`), appelé sur les seuls codes **de vente** : « au moins un code actif »
 * s'entend d'un code que le bail peut porter. Codes en vol ou en échec : jamais.
 */
export function leaseVatCodeShown(
	codes: Lecture<readonly VatCodeResponse[]>,
	settings: Lecture<Pick<VatSettingsResponse, 'registrations'>>,
	stored: number | null
): boolean {
	const deVente: Lecture<readonly VatCodeResponse[]> =
		codes.etat === 'loaded' ? { etat: 'loaded', value: codesDeVente(codes.value) } : codes;
	return vatDefaultShown(deVente, settings, stored);
}

/**
 * Le `vatCodeId` du corps envoyé. Champ affiché : le choix en cours (« aucun » compris). Champ
 * masqué — société sans inscription, codes en vol ou illisibles — : **le code relu**, jamais
 * `null` à sa place (le `PUT` remplace la fiche : `null` effacerait le code du bail).
 */
export function vatCodeIdToSend(o: {
	shown: boolean;
	chosen: number | null;
	stored: number | null;
}): number | null {
	return o.shown ? o.chosen : o.stored;
}

/** Le texte d'un avertissement du code TVA (avis de la fiche, infobulle de la liste). */
export function vatCodeIssueText(issue: LeaseVatCodeIssue): string {
	switch (issue) {
		case 'inactive':
			return i18nMsg(
				'leases-vat-issue-inactive',
				'Le code TVA de ce bail est désactivé. Choisissez-en un autre : sinon, Kesh ne préparera pas la facture de ce loyer.'
			);
		case 'not_registered':
			return i18nMsg(
				'leases-vat-issue-not-registered',
				'Ce code TVA impose la TVA, mais la société ne sera pas inscrite à la TVA à la date du prochain loyer. Avec ce code, Kesh ne préparera pas la facture. Pour un bailleur non inscrit, choisissez le code des loyers exclus, ou aucun code.'
			);
		case 'year_not_set':
			return i18nMsg(
				'leases-vat-issue-year-not-set',
				'Ce code TVA impose la TVA, mais l’année TVA du prochain loyer n’est pas réglée. Réglez-la dans Paramètres TVA : sinon, Kesh ne préparera pas la facture de ce loyer.'
			);
		case 'not_valid_for_method':
			return i18nMsg(
				'leases-vat-issue-not-valid-for-method',
				'Ce code TVA n’est pas admis pour la méthode de décompte de l’année du prochain loyer. Choisissez un autre code : sinon, Kesh ne préparera pas la facture de ce loyer.'
			);
		case 'code_required':
			return i18nMsg(
				'leases-vat-issue-code-required',
				'Ce bail n’a pas de code TVA, et le compte du loyer n’a pas de code par défaut utilisable : la facture de ce loyer serait refusée à la validation. Choisissez un code TVA (pour un logement, le code des loyers exclus).'
			);
		default: {
			const _exhaustif: never = issue;
			return _exhaustif;
		}
	}
}

/**
 * Le loyer TVA comprise, à titre indicatif : `rent × (1 + rate / 100)`, arrondi au centime, le
 * demi-centime vers le haut (arrondi commercial, celui de `kesh-core`). `null` sans loyer, sans
 * taux, à taux zéro, sous un avertissement (aucune facture ne porterait ce montant) ou si une
 * valeur est illisible.
 */
export function rentWithVat(
	rent: string | null,
	rate: string | null,
	issue: LeaseVatCodeIssue | null
): string | null {
	if (rent === null || rate === null || issue !== null) return null;
	try {
		const taux = new Big(rate);
		if (taux.eq(0)) return null;
		return new Big(rent).times(taux.div(100).plus(1)).round(2, Big.roundHalfUp).toFixed(2);
	} catch {
		return null;
	}
}

/**
 * L'aide sous le champ, selon le **chiffre** du code choisi (jamais son nom) : loyer exclu
 * (230), option (205) ; rien pour un autre code, sans code, ou pour un code absent de la liste.
 */
export function leaseVatCodeHelp(
	codeId: number | null,
	codes: readonly VatCodeResponse[]
): string | undefined {
	if (codeId === null) return undefined;
	const code = codes.find((c) => c.id === codeId);
	if (code === undefined || code.kind !== 'sale') return undefined;
	if (code.formBox === CHIFFRE_LOYER_EXCLU) {
		return i18nMsg(
			'leases-vat-code-excluded-help',
			'Loyer exclu de la TVA (art. 21 LTVA) : la facture ne porte pas de TVA.'
		);
	}
	if (code.formBox === CHIFFRE_LOYER_OPTION) {
		return i18nMsg(
			'leases-vat-code-option-help',
			'Option (art. 22 LTVA) : exclue pour ce que le locataire affecte exclusivement à l’habitation. Kesh ne le vérifie pas.'
		);
	}
	return undefined;
}

/**
 * Faut-il un avis pour des codes TVA illisibles ? En écriture seulement : en lecture seule, le
 * champ n'est pas modifiable. L'enregistrement n'est pas bloqué (`vatCodeIdToSend`).
 */
export function shouldNotifyVatCodesError(etat: Lecture<unknown>['etat'], readonly: boolean): boolean {
	return etat === 'failed' && !readonly;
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
 * Table close des refus : les quinze codes `LEASE_*` du guide, les trois refus du code TVA
 * (Story 80-1c), plus `NOT_FOUND`, `OPTIMISTIC_LOCK_CONFLICT` et le repli. Un code ou un `field` absent retombe sur le message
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
		// Le champ du code est rendu par `VatCodeSelect` : son `id` est `lease-f-vat-code`.
		case 'VAT_CODE_NOT_FOUND':
		case 'VAT_CODE_INACTIVE':
		case 'VAT_SALE_CODE_EXPECTED':
			return field('vat-code');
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
	/** Le code TVA choisi ; `null` : aucun. */
	vatCodeId: number | null;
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
		vatCodeId: null,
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
		vatCodeId: l.vatCodeId,
		rents: sortRents(l.rents).map((r) => ({ ...r }))
	};
}

/** Nature d'un contrôle de l'écran ; l'écran en tire le message traduit. */
export type ClientError =
	| 'required'
	| 'ambiguous'
	| 'amount-format'
	| 'rate-format'
	| 'date-format'
	| 'negative'
	| 'negative-deposit'
	| 'invalid-notice';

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
			return 'amount-format';
	}
}

/**
 * Les contrôles de l'écran, **avant** l'envoi : obligatoires, montant ambigu (« 1.250 ») ou
 * illisible, taux de référence illisible, date illisible. Le code TVA est facultatif : rien n'est
 * exigé de lui. Les clés sont celles des `id` des champs (`lease-f-<clé>`).
 *
 * `invalidDates` : les clés des dates dont le TEXTE affiché est illisible (Story 80-1d, AC 3). Un
 * texte illisible laisse la valeur ISO telle quelle (`DateInput`) : sans cet ensemble, la fiche
 * partirait avec l'ancienne date. L'écran le recalcule à chaque envoi, sur les seuls champs montés ;
 * chacune de ces clés reçoit `'date-format'`, qui l'emporte sur `'required'`.
 *
 * **Ne contrôle PAS** « fin avant l'entrée » ni « durée fixe sans fin » (L7) : le refus est celui
 * du serveur, que l'écran montre près du champ.
 */
export function validateLeaseForm(
	v: LeaseFormValues,
	invalidDates: ReadonlySet<string> = new Set()
): Record<string, ClientError> {
	const e: Record<string, ClientError> = {};
	if (v.contactId === null) e.contactId = 'required';
	if (v.objectLabel.trim() === '') e.objectLabel = 'required';
	if (v.startDate === '') e.startDate = 'required';
	if (v.rentAccountId === null) e.rentAccountId = 'required';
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
		e.referenceRate = 'rate-format';
	}
	for (const key of invalidDates) e[key] = 'date-format';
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
 * des champs invisibles). `contactId` doit être choisi (contrôlé avant l'appel). `vatCodeId` part
 * toujours : l'appelant y a mis la valeur de `vatCodeIdToSend`.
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
		vatCodeId: v.vatCodeId,
		rents
	};
	if (version !== undefined) body.version = version;
	return body;
}
