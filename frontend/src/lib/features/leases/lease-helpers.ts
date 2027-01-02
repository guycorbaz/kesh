/**
 * Fonctions pures de la fiche de bail (Story 80-1b, AC-1 « lease-helpers.ts et ses tests (M6) »).
 *
 * Rien ici ne touche au DOM ni au réseau : l'écran (`LeaseForm.svelte`, les trois pages) n'y met
 * que du balisage.
 *
 * - (a) `proposedRentAccountId` — le compte proposé (F7) ;
 * - (b) la périodicité et les montants datés (Story 80-4c-bis) ;
 * - (c) `syncFirstRent` — la première ligne suit l'entrée (M15, Q-2) ;
 * - (d) `refusalPlace` — la table « refus du serveur → place à l'écran » (M4), contre les codes
 *   `LEASE_*` du guide et les trois refus du code TVA ;
 * - (e) le code TVA du bail (Story 80-1c) : proposition, affichage du champ, valeur envoyée,
 *   texte des avertissements, loyer TVA comprise ;
 * - (f) `leaseStateTone` (`lease-status-tone.ts`).
 */

import Big from 'big.js';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { integerOf } from '$lib/shared/utils/number-input';
import { parsePositiveSafeInt } from '$lib/shared/navigation/positive-int';
import type { UnitResponse } from '$lib/features/buildings/buildings.types';
// Couplage transverse assumé (fiche 80-1b) : la grammaire d'un montant saisi est celle de
// l'article (48-10, `classifyPriceInput`), importée telle quelle, jamais recopiée.
import { classifyPriceInput, normalizePriceInput } from '$lib/features/products/product-helpers';
import { formatAmountInput } from '$lib/shared/utils/amount-reading';
import { vatDefaultShown, type Lecture } from '$lib/features/accounts/vat-default';
import { JURIDICTION_SUISSE, codesDeVente, juridictionDe } from '$lib/features/vat-codes/vat-code-select';
import type { VatCodeResponse, VatMethod } from '$lib/features/vat-codes/vat-codes.types';
import type { VatSettingsResponse } from '$lib/features/vat-settings/vat-settings.types';
import type {
	BillingMonths,
	ChargesRegime,
	LeaseAmount,
	LeaseBuildingRef,
	LeaseCreateBody,
	LeaseFieldsBody,
	LeasePartyRole,
	LeaseListItem,
	LeaseResponse,
	LeaseUnitRef,
	LeaseUpdateBody,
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
	/** Les filtres de la liste des baux (Story 80-4c-bis) ; `null` ou absent : aucun. */
	buildingId?: number | null;
	unitId?: number | null;
}

/**
 * Lit la vue de la liste dans l'adresse : `includeArchived=true` affiche les archives, `offset` un
 * entier positif ou nul, `buildingId` et `unitId` des entiers positifs. Une valeur illisible retombe
 * sur le défaut (archives masquées, page 1, aucun filtre) ; un identifiant inconnu est gardé.
 */
export function leaseListStateFromUrl(params: URLSearchParams): LeaseListState {
	const brut = params.get('offset') ?? '';
	const offset = /^\d+$/.test(brut) ? Number(brut) : 0;
	return {
		includeArchived: params.get('includeArchived') === 'true',
		offset: Number.isSafeInteger(offset) ? offset : 0,
		buildingId: parsePositiveSafeInt(params.get('buildingId')),
		unitId: parsePositiveSafeInt(params.get('unitId'))
	};
}

/** La partie `?…` de l'adresse d'une vue ; les valeurs par défaut ne s'écrivent pas (`''` sinon). */
export function leaseListSearch(s: LeaseListState): string {
	const p = new URLSearchParams();
	if (s.buildingId) p.set('buildingId', String(s.buildingId));
	if (s.unitId) p.set('unitId', String(s.unitId));
	if (s.includeArchived) p.set('includeArchived', 'true');
	if (s.offset > 0) p.set('offset', String(s.offset));
	const q = p.toString();
	return q === '' ? '' : `?${q}`;
}

/** Lecture du formulaire pour F7 (compte du loyer proposé) : la route donne au plus 100 fiches. */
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
// (b) Objet, périodicité et charges — Story 80-4c-bis
// ---------------------------------------------------------------------------------------------

/** L'objet d'un bail à l'écran : « immeuble, objet ». */
export function leaseUnitText(l: { building: Pick<LeaseBuildingRef, 'name'>; unit: Pick<LeaseUnitRef, 'label'> }): string {
	return `${l.building.name}, ${l.unit.label}`;
}

/** Les immeubles des objets lus, une fois chacun, dans l'ordre reçu (nom de l'immeuble, puis libellé). */
export function buildingsOf(units: readonly UnitResponse[]): UnitResponse['building'][] {
	return [...new Map(units.map((u) => [u.building.id, u.building])).values()];
}

/** Les mois (1 à 12, croissants) où Kesh facture : le mois d'ancrage, puis tous les `billingMonths`. */
export function moisFactures(billingMonths: BillingMonths, anchor: number): number[] {
	return Array.from({ length: 12 }, (_, i) => i + 1).filter((m) => (m - anchor + 12) % billingMonths === 0);
}

/** Le nom d'un mois (1 à 12) dans la langue de l'interface. */
export function monthName(month: number, locale: string): string {
	return new Intl.DateTimeFormat(locale, { month: 'long', timeZone: 'UTC' }).format(new Date(Date.UTC(2026, month - 1, 1)));
}

/** « janvier, avril, juillet et octobre » : les mois facturés, joints à la manière de la langue. */
export function billedMonthsText(billingMonths: BillingMonths, anchor: number, locale: string): string {
	return new Intl.ListFormat(locale, { type: 'conjunction' }).format(
		moisFactures(billingMonths, anchor).map((m) => monthName(m, locale))
	);
}

/** Le mot d'une périodicité. */
export function periodicityLabel(m: BillingMonths): string {
	switch (m) {
		case 1:
			return i18nMsg('leases-periodicity-1', 'Mensuelle');
		case 3:
			return i18nMsg('leases-periodicity-3', 'Trimestrielle');
		case 6:
			return i18nMsg('leases-periodicity-6', 'Semestrielle');
		case 12:
			return i18nMsg('leases-periodicity-12', 'Annuelle');
	}
}

/** Le mot d'un régime de charges, et sa phrase ; un régime que l'écran n'offre pas s'affiche tel quel. */
export function chargesRegimeText(r: ChargesRegime): { label: string; help: string } {
	switch (r) {
		case 'included':
			return {
				label: i18nMsg('leases-charges-included', 'Comprises dans le loyer'),
				help: i18nMsg('leases-charges-included-help', 'Rien n’est facturé à part : les charges sont dans le loyer.')
			};
		case 'statement':
			return {
				label: i18nMsg('leases-charges-statement', 'Au décompte, sans acompte'),
				help: i18nMsg(
					'leases-charges-statement-help',
					'Rien ne s’ajoute au loyer ; le locataire paie sa part une fois les frais connus. Kesh n’établit pas encore ce décompte.'
				)
			};
		default:
			return { label: r, help: '' };
	}
}

/**
 * Une ligne ajoutée à l'historique : elle reprend le régime de la ligne la plus récente. Une ligne pas
 * encore datée vient d'être ajoutée : elle compte pour la plus récente (la première, elle, suit l'entrée).
 */
export function nextAmount(amounts: readonly LeaseAmount[]): LeaseAmount {
	const rang = (a: LeaseAmount): string => a.validFrom || '9999';
	const [premiere, ...suivantes] = amounts;
	const recente = suivantes.length === 0 ? premiere : suivantes.reduce((r, a) => (rang(a) >= rang(r) ? a : r));
	return { validFrom: '', rentAmount: '', chargesRegime: recente?.chargesRegime ?? 'included' };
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
				'Ce code TVA n’est pas admis pour la méthode de décompte de l’année du prochain loyer, ou il lui manque une activité. Choisissez un autre code, au besoin un code d’activité ; s’il manque, un administrateur le crée. Avec le code actuel, Kesh ne préparera pas la facture de ce loyer.'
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

/** Les noms JSON que `LEASE_FIELD_INVALID` peut nommer, hors les champs d'une ligne (80-1a, 80-4b). */
const FIELD_INVALID_FIELDS: readonly string[] = [
	'amounts',
	'parties',
	'billingMonths',
	'billingAnchorMonth',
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
function rentPlace(
	name: 'rentAmount' | 'validFrom' | 'chargesRegime',
	details?: Record<string, unknown>
): RefusalPlace {
	const i = details?.rentIndex;
	if (typeof i !== 'number' || !Number.isInteger(i) || i < 0) return field('amounts');
	// La date de la première ligne suit l'entrée et son champ est désactivé : le refus va à l'entrée.
	if (i === 0 && name === 'validFrom') return field('startDate');
	return field(`rent-${i}-${name}`);
}

/** Le refus d'une personne : sa ligne, ou la section sans `partyIndex` (trop de personnes). */
function partyPlace(name: 'contact' | 'role', details?: Record<string, unknown>): RefusalPlace {
	const i = details?.partyIndex;
	if (typeof i !== 'number' || !Number.isInteger(i) || i < 0) return field('parties');
	return field(`party-${i}-${name}`);
}

/**
 * Table close des refus : les codes `LEASE_*` du guide, les trois refus du code TVA (Story 80-1c), plus
 * `NOT_FOUND`, `OPTIMISTIC_LOCK_CONFLICT` et le repli. Un code ou un `field` absent retombe sur le
 * message général.
 *
 * `creation` : le locataire et l'objet n'ont un champ qu'à la création. Ensuite, leur refus va à
 * l'avis de la fiche, sans rechargement ; un chevauchement peut y venir de l'entrée comme de la fin.
 */
export function refusalPlace(
	code: string,
	details: Record<string, unknown> | undefined,
	creation: boolean
): RefusalPlace {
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
			return field('amounts');
		case 'LEASE_CHARGES_REGIME_NOT_AVAILABLE':
			return rentPlace('chargesRegime', details);
		// Envoyé quand la périodicité change ailleurs qu'à la fin d'une période facturée.
		case 'LEASE_PERIODICITY_NOT_AT_BOUNDARY':
			return field('billingMonths');
		case 'LEASE_FIELD_INVALID': {
			const f = details?.field;
			if (f === 'role') return partyPlace('role', details);
			if (f === 'chargesAmount' || f === 'chargesRegime') return rentPlace('chargesRegime', details);
			return typeof f === 'string' && FIELD_INVALID_FIELDS.includes(f) ? field(f) : { kind: 'general' };
		}
		case 'LEASE_PARTY_INVALID':
		case 'LEASE_PARTY_ARCHIVED':
		case 'LEASE_PARTY_DUPLICATE':
		case 'LEASE_PARTY_IS_TENANT':
			return partyPlace('contact', details);
		case 'LEASE_PARTY_TOO_MANY':
			return field('parties');
		// Le champ du code est rendu par `VatCodeSelect` : son `id` est `lease-f-vat-code`.
		case 'VAT_CODE_NOT_FOUND':
		case 'VAT_CODE_INACTIVE':
		case 'VAT_SALE_CODE_EXPECTED':
			return field('vat-code');
		case 'LEASE_TENANT_INVALID':
		case 'LEASE_TENANT_ARCHIVED':
			return creation ? field('contactId') : { kind: 'general' };
		case 'LEASE_UNIT_INVALID':
		case 'LEASE_UNIT_ARCHIVED':
		case 'LEASE_UNIT_OVERLAP':
			return creation ? field('unitId') : { kind: 'banner', reload: 'aucun' };
		// Inatteignables par l'écran, qui n'envoie ni l'un ni l'autre au `PUT`.
		case 'LEASE_TENANT_IMMUTABLE':
		case 'LEASE_UNIT_IMMUTABLE':
			return { kind: 'general' };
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

/** Le libellé d'un rôle ; un rôle ajouté au type sans libellé ici ne compile pas. */
export function partyRoleLabel(role: LeasePartyRole): string {
	switch (role) {
		case 'tenant':
			return i18nMsg('leases-party-role-tenant', 'Cotitulaire');
		case 'spouse':
			return i18nMsg('leases-party-role-spouse', 'Conjoint ou partenaire');
		case 'guarantor':
			return i18nMsg('leases-party-role-guarantor', 'Garant');
		case 'occupant':
			return i18nMsg('leases-party-role-occupant', 'Occupant');
		default: {
			const _exhaustif: never = role;
			return _exhaustif;
		}
	}
}

/** Une réponse perdue ne se dit pas en échec : la fiche a pu être enregistrée. */
export function leaseUnknownOutcomeText(): string {
	return i18nMsg(
		'leases-unknown-outcome',
		'La réponse du serveur n’est pas parvenue : la fiche a peut-être été enregistrée. Vérifiez avant de recommencer.'
	);
}

/** Le bail avec lequel un refus de chevauchement est en conflit ; `null` pour tout autre refus. */
export function overlapLeaseId(code: string, details?: Record<string, unknown>): number | null {
	const id = details?.leaseId;
	return code === 'LEASE_UNIT_OVERLAP' && typeof id === 'number' ? id : null;
}

// ---------------------------------------------------------------------------------------------
// Formulaire : valeurs, contrôles de l'écran, corps envoyé
// ---------------------------------------------------------------------------------------------

/** Une ligne de « Personnes du bail » (Story 116-3) ; `contact` : `null` tant que rien n'est choisi. */
export interface LeasePartyRow {
	contact: { id: number; name: string; active: boolean } | null;
	role: LeasePartyRole;
}

/** Les valeurs saisies : des chaînes, comme les champs. */
export interface LeaseFormValues {
	contactId: number | null;
	/** L'immeuble choisi : il borne la liste des objets, et ne part pas au serveur. */
	buildingId: number | null;
	unitId: number | null;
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
	billingMonths: BillingMonths;
	/** Premier mois d'une période, 1 à 12 ; sans effet pour un bail mensuel, mais gardé. */
	billingAnchorMonth: number;
	standingOrder: boolean;
	rentAccountId: number | null;
	/** Le code TVA choisi ; `null` : aucun. */
	vatCodeId: number | null;
	parties: LeasePartyRow[];
	familyHome: boolean;
	/** `null` : non renseigné. */
	jointLiability: boolean | null;
	amounts: LeaseAmount[];
}

/** Une fiche vide : une ligne d'historique, datée de l'entrée (encore vide). */
export function emptyFormValues(): LeaseFormValues {
	return {
		contactId: null,
		buildingId: null,
		unitId: null,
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
		billingMonths: 1,
		billingAnchorMonth: 1,
		standingOrder: false,
		rentAccountId: null,
		vatCodeId: null,
		parties: [],
		familyHome: false,
		jointLiability: null,
		amounts: [{ validFrom: '', rentAmount: '', chargesRegime: 'included' }]
	};
}

/**
 * Les valeurs d'une fiche lue : historique trié par date, nombres en chaînes. Les montants prennent la
 * forme que leur donne la sortie du champ (`AmountInput`, Story 80-3) : traverser un champ sans rien
 * changer ne doit pas « modifier » la fiche.
 */
export function formValuesFromLease(l: LeaseResponse): LeaseFormValues {
	return {
		contactId: l.contact.id,
		buildingId: l.building.id,
		unitId: l.unit.id,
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
		depositAmount: formatAmountInput(l.depositAmount ?? ''),
		depositBank: l.depositBank ?? '',
		depositDate: l.depositDate ?? '',
		remark: l.remark ?? '',
		billingMonths: l.billingMonths,
		billingAnchorMonth: l.billingAnchorMonth,
		standingOrder: l.standingOrder,
		rentAccountId: l.rentAccountId,
		vatCodeId: l.vatCodeId,
		parties: l.parties.map((p) => ({
			contact: { id: p.contactId, name: p.name, active: p.active },
			role: p.role
		})),
		familyHome: l.familyHome,
		jointLiability: l.jointLiability,
		amounts: sortRents(l.amounts).map((a) => ({
			validFrom: a.validFrom,
			rentAmount: formatAmountInput(a.rentAmount),
			chargesRegime: a.chargesRegime
		}))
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
	if (v.buildingId === null) e.building = 'required';
	if (v.unitId === null) e.unitId = 'required';
	if (v.startDate === '') e.startDate = 'required';
	if (v.rentAccountId === null) e.rentAccountId = 'required';
	v.parties.forEach((p, i) => {
		if (p.contact === null) e[`party-${i}-contact`] = 'required';
	});
	v.amounts.forEach((r, i) => {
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
 * Les champs communs aux deux corps. La plus ancienne ligne d'historique reprend la date d'entrée
 * (M15) ; les lignes et les personnes partent **dans l'ordre affiché** (`rentIndex` et `partyIndex` du
 * serveur en dépendent) ; décocher la
 * garantie vide ses trois champs, qui ne sont pas envoyés (sinon `LEASE_DEPOSIT_INCONSISTENT` sur des
 * champs invisibles). `vatCodeId` part toujours : l'appelant y a mis la valeur de `vatCodeIdToSend`.
 */
function fieldsBody(v: LeaseFormValues): LeaseFieldsBody {
	return {
		startDate: v.startDate,
		fixedTerm: v.fixedTerm,
		endDate: dateOrNull(v.endDate),
		dueTerms: textOrNull(v.dueTerms),
		noticeMonths: integerOf(v.noticeMonths),
		terminationTerms: textOrNull(v.terminationTerms),
		referenceRate: textOrNull(v.referenceRate)?.replace(',', '.') ?? null,
		cpiAtSignature: textOrNull(v.cpiAtSignature),
		lastAdjustmentDate: dateOrNull(v.lastAdjustmentDate),
		depositHeld: v.depositHeld,
		depositAmount: v.depositHeld ? amountOrNull(v.depositAmount) : null,
		depositBank: v.depositHeld ? textOrNull(v.depositBank) : null,
		depositDate: v.depositHeld ? dateOrNull(v.depositDate) : null,
		remark: textOrNull(v.remark),
		billingMonths: v.billingMonths,
		billingAnchorMonth: v.billingAnchorMonth,
		standingOrder: v.standingOrder,
		rentAccountId: v.rentAccountId as number,
		vatCodeId: v.vatCodeId,
		parties: v.parties.map((p) => ({ contactId: p.contact?.id as number, role: p.role })),
		familyHome: v.familyHome,
		jointLiability: v.jointLiability,
		amounts: syncFirstRent(v.amounts, v.startDate).map((r) => ({
			validFrom: r.validFrom,
			rentAmount: amountOrNull(r.rentAmount) ?? '',
			chargesRegime: r.chargesRegime
		}))
	};
}

/** Le corps du `POST` ; le locataire et l'objet doivent être choisis (contrôlés avant l'appel). */
export function buildLeaseCreateBody(v: LeaseFormValues): LeaseCreateBody {
	return { contactId: v.contactId as number, unitId: v.unitId as number, ...fieldsBody(v) };
}

/** Le corps du `PUT` : sans le locataire ni l'objet, qui ne se changent pas. */
export function buildLeaseUpdateBody(v: LeaseFormValues, version: number): LeaseUpdateBody {
	return { ...fieldsBody(v), version };
}
