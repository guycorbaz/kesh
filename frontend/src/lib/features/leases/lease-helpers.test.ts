/**
 * Tests des fonctions pures de la fiche de bail (Story 80-1b, AC-1 a à f et AC-4).
 *
 * ⚠️ La table « refus → place » se confronte à la LISTE DES CODES ET DES NOMS JSON DE LA 80-1a,
 * lue dans `docs/api-external.md` : un test écrit contre la table de l'écran seule serait vrai
 * par construction (ses deux côtés sortiraient de la même source).
 */

import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';

import {
	CHIFFRE_LOYER_EXCLU,
	CHIFFRE_LOYER_OPTION,
	LEASE_LOOKUP_LIMIT,
	LEASE_PAGE_SIZE,
	billedMonthsText,
	buildLeaseCreateBody,
	buildLeaseUpdateBody,
	buildingsOf,
	emptyFormValues,
	formValuesFromLease,
	lastPageOffset,
	leaseListSearch,
	leaseListStateFromUrl,
	leaseVatCodeHelp,
	leaseUnitText,
	leaseVatCodeShown,
	moisFactures,
	nextAmount,
	overlapLeaseId,
	proposedLeaseVatCode,
	proposedRentAccountId,
	refusalPlace,
	rentWithVat,
	shouldNotifyVatCodesError,
	sortRents,
	syncFirstRent,
	validateLeaseForm,
	vatCodeIdToSend,
	vatCodeIssueText
} from './lease-helpers';
import { leaseStateTone } from './lease-status-tone';
import { LEASE_STATES, type LeaseResponse, type LeaseVatCodeIssue } from './leases.types';
import type { UnitResponse } from '$lib/features/buildings/buildings.types';
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { Lecture } from '$lib/features/accounts/vat-default';
import type { VatRegistration } from '$lib/features/vat-settings/vat-settings.types';

const DOC = readFileSync('../docs/api-external.md', 'utf-8');
// Bornée aux refus de la fiche : les codes du lot des loyers, qui suit, ne lui parviennent pas.
const SECTION = DOC.slice(DOC.indexOf('### Fiches de bail'), DOC.indexOf('### Préparer les factures de loyer'));

describe('leaseStateTone — les quatre états de l’API', () => {
	it('chaque état de l’API (lu au guide) a un ton, et la table n’en a pas d’autre', () => {
		for (const s of LEASE_STATES) expect(SECTION).toContain('`' + s + '`');
		expect(LEASE_STATES.map((s) => leaseStateTone(s))).toEqual(['neutral', 'info', 'neutral', 'neutral']);
	});
	it('un état inconnu retombe sur neutral', () => {
		expect(leaseStateTone('inconnu')).toBe('neutral');
	});
});

describe('refusalPlace — table « refus → place » contre la 80-1a', () => {
	const codesDuGuide = [...SECTION.matchAll(/`(LEASE_[A-Z_]+)`/g)].map((m) => m[1]);
	const codes = [...new Set(codesDuGuide)];

	it('le guide de l’API nomme vingt-sept codes LEASE_* (80-1c : le refus du taux a disparu ; 80-5a-bis : la périodicité ; 116-3 : cinq refus de personnes)', () => {
		expect(codes.length).toBe(27);
		expect(codes).toContain('LEASE_PERIODICITY_NOT_AT_BOUNDARY');
		expect(codes).not.toContain('LEASE_VAT_RATE_INVALID');
	});

	it('80-1c : les trois refus du code TVA, nommés par le guide, vont sous le champ `vat-code`', () => {
		for (const c of ['VAT_CODE_NOT_FOUND', 'VAT_CODE_INACTIVE', 'VAT_SALE_CODE_EXPECTED']) {
			expect(SECTION).toContain('`' + c + '`');
			expect(refusalPlace(c, { field: 'vatCodeId', vatCodeId: 7 }, true)).toEqual({ kind: 'field', key: 'vat-code' });
		}
		// L'ancien code de refus n'a plus de place.
		expect(refusalPlace('LEASE_VAT_RATE_INVALID', { field: 'vatRate' }, true).kind).toBe('general');
	});

	it('chaque code du guide a une place, jamais le repli par défaut, sauf les deux que l’écran ne peut provoquer', () => {
		for (const creation of [true, false]) {
			const sansPlace = codes.filter(
				(c) => refusalPlace(c, { field: 'remark', rentIndex: 0 }, creation).kind === 'general'
			);
			const inatteignables = ['LEASE_TENANT_IMMUTABLE', 'LEASE_UNIT_IMMUTABLE'];
			// Sur une fiche existante, le locataire n'a plus de champ : ses refus vont à l'avis.
			expect(sansPlace.sort()).toEqual(
				creation ? inatteignables : ['LEASE_TENANT_ARCHIVED', ...inatteignables, 'LEASE_TENANT_INVALID'].sort()
			);
		}
	});

	it('80-4c-bis : l’objet, à la création sous son champ, ensuite dans l’avis de la fiche', () => {
		for (const c of ['LEASE_UNIT_INVALID', 'LEASE_UNIT_ARCHIVED', 'LEASE_UNIT_OVERLAP']) {
			expect(codes, c).toContain(c);
			expect(refusalPlace(c, { leaseId: 4 }, true), c).toEqual({ kind: 'field', key: 'unitId' });
			expect(refusalPlace(c, { leaseId: 4 }, false), c).toEqual({ kind: 'banner', reload: 'aucun' });
		}
		expect(overlapLeaseId('LEASE_UNIT_OVERLAP', { leaseId: 4 })).toBe(4);
		expect(overlapLeaseId('LEASE_UNIT_OVERLAP', undefined)).toBeNull();
		expect(overlapLeaseId('LEASE_UNIT_ARCHIVED', { leaseId: 4 })).toBeNull();
	});

	it('80-4c-bis : charges sur la ligne, montants sur le tableau, périodicité sous son champ', () => {
		expect(refusalPlace('LEASE_CHARGES_REGIME_NOT_AVAILABLE', { rentIndex: 1 }, true)).toEqual({ kind: 'field', key: 'rent-1-chargesRegime' });
		for (const field of ['chargesAmount', 'chargesRegime']) {
			expect(refusalPlace('LEASE_FIELD_INVALID', { field, rentIndex: 0 }, false)).toEqual({ kind: 'field', key: 'rent-0-chargesRegime' });
		}
		for (const field of ['amounts', 'billingMonths', 'billingAnchorMonth']) {
			expect(refusalPlace('LEASE_FIELD_INVALID', { field }, true)).toEqual({ kind: 'field', key: field });
		}
		expect(refusalPlace('LEASE_PERIODICITY_NOT_AT_BOUNDARY', undefined, false)).toEqual({ kind: 'field', key: 'billingMonths' });
	});

	it('116-3 : le refus d’une personne va à sa ligne, celui du nombre à la section', () => {
		const contact = ['LEASE_PARTY_INVALID', 'LEASE_PARTY_ARCHIVED', 'LEASE_PARTY_DUPLICATE', 'LEASE_PARTY_IS_TENANT'];
		for (const c of contact) {
			expect(codes, c).toContain(c);
			for (const creation of [true, false]) {
				expect(refusalPlace(c, { field: 'contactId', partyIndex: 2 }, creation), c).toEqual({ kind: 'field', key: 'party-2-contact' });
			}
			expect(refusalPlace(c, { field: 'contactId' }, false), c).toEqual({ kind: 'field', key: 'parties' });
		}
		expect(refusalPlace('LEASE_FIELD_INVALID', { field: 'role', partyIndex: 0 }, false)).toEqual({ kind: 'field', key: 'party-0-role' });
		expect(refusalPlace('LEASE_FIELD_INVALID', { field: 'parties' }, false)).toEqual({ kind: 'field', key: 'parties' });
		expect(refusalPlace('LEASE_PARTY_TOO_MANY', { field: 'parties' }, false)).toEqual({ kind: 'field', key: 'parties' });
	});

	it('les noms JSON de LEASE_FIELD_INVALID nommés par la 80-1a placent le refus près du champ', () => {
		const champs = [
			'dueTerms', 'terminationTerms', 'noticeMonths',
			'referenceRate', 'cpiAtSignature', 'depositAmount', 'depositBank', 'remark'
		];
		for (const f of champs) {
			expect(SECTION).toContain('`' + f + '`');
			expect(refusalPlace('LEASE_FIELD_INVALID', { field: f }, true)).toEqual({ kind: 'field', key: f });
		}
	});

	it('un champ inconnu retombe sur le message général', () => {
		for (const parti of ['objectLabel', 'objectAddress']) {
			expect(refusalPlace('LEASE_FIELD_INVALID', { field: parti }, true).kind, parti).toBe('general');
		}
		expect(refusalPlace('LEASE_FIELD_INVALID', { field: 'nimporte' }, true).kind).toBe('general');
		expect(refusalPlace('LEASE_FIELD_INVALID', undefined, true).kind).toBe('general');
		expect(refusalPlace('LEASE_FIELD_INVALID', { field: 42 }, true).kind).toBe('general');
	});

	it('les champs simples', () => {
		expect(refusalPlace('LEASE_END_BEFORE_START', { field: 'endDate' }, true)).toEqual({ kind: 'field', key: 'endDate' });
		expect(refusalPlace('LEASE_FIXED_TERM_WITHOUT_END', { field: 'endDate' }, true)).toEqual({ kind: 'field', key: 'endDate' });
		expect(refusalPlace('LEASE_DEPOSIT_INCONSISTENT', { field: 'depositHeld' }, true)).toEqual({ kind: 'field', key: 'depositHeld' });
		expect(refusalPlace('LEASE_ACCOUNT_INVALID', { field: 'rentAccountId', reason: 'INACTIVE' }, true)).toEqual({ kind: 'field', key: 'rentAccountId' });
		expect(refusalPlace('LEASE_TENANT_INVALID', { field: 'contactId' }, true)).toEqual({ kind: 'field', key: 'contactId' });
		expect(refusalPlace('LEASE_TENANT_ARCHIVED', { field: 'contactId' }, true)).toEqual({ kind: 'field', key: 'contactId' });
		expect(refusalPlace('LEASE_RENTS_EMPTY', { field: 'amounts' }, true)).toEqual({ kind: 'field', key: 'amounts' });
		expect(refusalPlace('LEASE_RENTS_TOO_MANY', { field: 'amounts' }, true)).toEqual({ kind: 'field', key: 'amounts' });
	});

	it('les refus d’une ligne : la ligne désignée, ou le tableau sans rentIndex', () => {
		expect(refusalPlace('LEASE_AMOUNT_INVALID', { field: 'rentAmount', rentIndex: 2 }, true)).toEqual({ kind: 'field', key: 'rent-2-rentAmount' });
		// La première ligne suit la date d'entrée et sa date est désactivée (Q-2) : le refus va à l'entrée (L-5).
		expect(refusalPlace('LEASE_FIRST_RENT_NOT_AT_START', { field: 'validFrom', rentIndex: 0 }, true)).toEqual({ kind: 'field', key: 'startDate' });
		expect(refusalPlace('LEASE_RENT_AFTER_END', { field: 'validFrom', rentIndex: 0 }, true)).toEqual({ kind: 'field', key: 'startDate' });
		expect(refusalPlace('LEASE_RENT_AFTER_END', { field: 'validFrom', rentIndex: 1 }, true)).toEqual({ kind: 'field', key: 'rent-1-validFrom' });
		expect(refusalPlace('LEASE_RENT_DATE_DUPLICATE', { field: 'validFrom', rentIndex: 1 }, true)).toEqual({ kind: 'field', key: 'rent-1-validFrom' });
		// Doublon refusé par la base : `{ field: "validFrom" }` seul, près du tableau.
		expect(refusalPlace('LEASE_RENT_DATE_DUPLICATE', { field: 'validFrom' }, true)).toEqual({ kind: 'field', key: 'amounts' });
	});

	it('modes de rechargement : office, invite, aucun', () => {
		expect(refusalPlace('LEASE_ARCHIVED', undefined, true)).toEqual({ kind: 'banner', reload: 'office' });
		expect(refusalPlace('LEASE_NOT_ARCHIVED', undefined, true)).toEqual({ kind: 'banner', reload: 'office' });
		expect(refusalPlace('OPTIMISTIC_LOCK_CONFLICT', undefined, true)).toEqual({ kind: 'banner', reload: 'invite' });
		expect(refusalPlace('INTERNAL_ERROR', undefined, true)).toEqual({ kind: 'general' });
		expect(refusalPlace('NOT_FOUND', undefined, true)).toEqual({ kind: 'notFound' });
		expect(refusalPlace('VALIDATION_ERROR', undefined, true)).toEqual({ kind: 'general' });
	});
});

describe('proposedRentAccountId — F7', () => {
	const comptes = [
		{ id: 10, active: true },
		{ id: 11, active: true },
		{ id: 12, active: false }
	];
	it('la fiche la plus récente (createdAt), archivées comprises', () => {
		const fiches = [
			{ id: 1, createdAt: '2026-01-01T10:00:00', rentAccountId: 10, active: true },
			{ id: 2, createdAt: '2026-03-01T10:00:00', rentAccountId: 11, active: false }
		];
		expect(proposedRentAccountId(fiches, comptes)).toBe(11);
	});
	it('à égalité de date, l’id le plus grand', () => {
		const fiches = [
			{ id: 5, createdAt: '2026-03-01T10:00:00', rentAccountId: 10, active: true },
			{ id: 9, createdAt: '2026-03-01T10:00:00', rentAccountId: 11, active: true }
		];
		expect(proposedRentAccountId(fiches, comptes)).toBe(11);
	});
	it('aucun compte n’est proposé si celui de la fiche la plus récente est connu inactif', () => {
		const fiches = [
			{ id: 1, createdAt: '2026-01-01T10:00:00', rentAccountId: 10, active: true },
			{ id: 2, createdAt: '2026-03-01T10:00:00', rentAccountId: 12, active: true }
		];
		expect(proposedRentAccountId(fiches, comptes)).toBeNull();
	});
	it('aucune fiche : rien', () => {
		expect(proposedRentAccountId([], comptes)).toBeNull();
	});
});

describe('objet, périodicité et montants — Story 80-4c-bis', () => {
	it('moisFactures : mensuel, trimestre, semestre, année, selon le premier mois', () => {
		expect(moisFactures(1, 5)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
		expect(moisFactures(3, 1)).toEqual([1, 4, 7, 10]);
		expect(moisFactures(3, 2)).toEqual([2, 5, 8, 11]);
		expect(moisFactures(6, 7)).toEqual([1, 7]);
		expect(moisFactures(12, 10)).toEqual([10]);
	});
	it('les mois se disent dans la langue de l’interface', () => {
		expect(billedMonthsText(3, 1, 'fr-CH')).toBe('janvier, avril, juillet et octobre');
		expect(billedMonthsText(6, 7, 'de-CH')).toBe('Januar und Juli');
		expect(billedMonthsText(12, 10, 'it-CH')).toBe('ottobre');
	});
	it('une ligne ajoutée reprend le régime de la ligne la plus récente, une ligne pas encore datée comprise', () => {
		const l = (validFrom: string, chargesRegime: 'included' | 'statement') => ({ validFrom, rentAmount: '1', chargesRegime });
		expect(nextAmount([l('2026-01-01', 'statement')])).toEqual({ validFrom: '', rentAmount: '', chargesRegime: 'statement' });
		expect(nextAmount([l('', 'included'), l('2027-01-01', 'statement'), l('2026-06-01', 'included')]).chargesRegime).toBe('statement');
		expect(nextAmount([l('2026-01-01', 'included'), l('2027-01-01', 'included'), l('', 'statement')]).chargesRegime).toBe('statement');
	});
	it('« immeuble, objet » ; les immeubles une fois chacun', () => {
		expect(leaseUnitText({ building: { name: 'Tilleuls' }, unit: { label: 'Rez' } })).toBe('Tilleuls, Rez');
		const u = (id: number, b: number) => ({ id, building: { id: b, name: `I${b}`, active: true } }) as UnitResponse;
		expect(buildingsOf([u(1, 1), u(2, 1), u(3, 2)]).map((b) => b.id)).toEqual([1, 2]);
	});
	it('fiche neuve : mensuelle, janvier au premier départ de « Mensuelle » ; l’ancrage part tel quel, mensuel compris', () => {
		const v = emptyFormValues();
		expect([v.billingMonths, v.billingAnchorMonth, v.standingOrder]).toEqual([1, 1, false]);
		v.billingAnchorMonth = 7;
		expect(buildLeaseCreateBody(v)).toMatchObject({ billingMonths: 1, billingAnchorMonth: 7, standingOrder: false });
	});
	it('le POST porte le locataire et l’objet ; le PUT, ni l’un ni l’autre ; aucun n’envoie de montant de charges', () => {
		const v = { ...emptyFormValues(), contactId: 4, buildingId: 2, unitId: 6, startDate: '2026-01-01', rentAccountId: 9 };
		v.amounts = [{ validFrom: '', rentAmount: '1000', chargesRegime: 'statement' }];
		const post = buildLeaseCreateBody(v);
		expect(post).toMatchObject({ contactId: 4, unitId: 6 });
		expect(post).not.toHaveProperty('buildingId');
		expect(post).not.toHaveProperty('version');
		expect(post.amounts).toEqual([{ validFrom: '2026-01-01', rentAmount: '1000', chargesRegime: 'statement' }]);
		const put = buildLeaseUpdateBody(v, 3);
		expect(put.version).toBe(3);
		expect(put).not.toHaveProperty('contactId');
		expect(put).not.toHaveProperty('unitId');
	});
});

describe('première ligne de l’historique — M15 (Q-2)', () => {
	it('syncFirstRent : la plus ancienne ligne prend la date d’entrée', () => {
		const rents = [
			{ validFrom: '2025-01-01', rentAmount: '1000.00' },
			{ validFrom: '2026-01-01', rentAmount: '1100.00' }
		];
		expect(syncFirstRent(rents, '2025-03-01')[0]).toEqual({ validFrom: '2025-03-01', rentAmount: '1000.00' });
		expect(syncFirstRent(rents, '2025-03-01')[1].validFrom).toBe('2026-01-01');
	});
	it('M15 : le corps envoyé après un changement d’entrée date la première ligne de la nouvelle entrée', () => {
		const v = emptyFormValues();
		v.contactId = 1;
		v.unitId = 6;
		v.rentAccountId = 3;
		v.startDate = '2026-02-01';
		v.amounts = [{ validFrom: '2026-01-01', rentAmount: '900.00', chargesRegime: 'included' }];
		const body = buildLeaseCreateBody(v);
		expect(body.amounts[0].validFrom).toBe('2026-02-01');
	});
	it('sortRents trie par date et envoie dans l’ordre affiché', () => {
		const rents = [
			{ validFrom: '2026-06-01', rentAmount: '2' },
			{ validFrom: '2025-01-01', rentAmount: '1' }
		];
		expect(sortRents(rents).map((r) => r.rentAmount)).toEqual(['1', '2']);
	});
});

describe('code TVA du bail — Story 80-1c', () => {
	/** Un code de vente du jeu : actif, suisse, valable pour les trois méthodes. */
	function code(id: number, over: Partial<VatCodeResponse> = {}): VatCodeResponse {
		return {
			id,
			code: `C${id}`,
			label: `Code ${id}`,
			kind: 'sale',
			formBox: CHIFFRE_LOYER_EXCLU,
			rateCategory: null,
			methods: ['effective', 'net_tax_rate', 'flat_rate'],
			deductiblePct: '100.00',
			active: true,
			version: 1,
			inUse: false,
			equivalences: [],
			jurisdiction: 'CH',
			...over
		};
	}
	const charges = (codes: VatCodeResponse[]): Lecture<VatCodeResponse[]> => ({ etat: 'loaded', value: codes });
	const inscription: VatRegistration = {
		id: 1,
		registeredFrom: '2020-01-01',
		registeredTo: null,
		vatNumber: 'CHE123456789',
		vatNumberFormatted: 'CHE-123.456.789',
		version: 0
	};
	const inscrite: Lecture<{ registrations: VatRegistration[] }> = {
		etat: 'loaded',
		value: { registrations: [inscription] }
	};
	const sansInscription: Lecture<{ registrations: VatRegistration[] }> = {
		etat: 'loaded',
		value: { registrations: [] }
	};

	it('les chiffres du loyer exclu et de l’option', () => {
		expect([CHIFFRE_LOYER_EXCLU, CHIFFRE_LOYER_OPTION]).toEqual([230, 205]);
	});

	describe('proposedLeaseVatCode', () => {
		it('un seul code de vente actif au chiffre 230 : son identifiant', () => {
			expect(proposedLeaseVatCode([code(1, { formBox: 205, rateCategory: 'normal' }), code(2)], 'effective')).toBe(2);
		});
		it('deux codes au chiffre 230 : rien (M-proposition)', () => {
			expect(proposedLeaseVatCode([code(1), code(2)], 'effective')).toBeNull();
		});
		it('aucun code au chiffre 230, ou liste vide : rien', () => {
			expect(proposedLeaseVatCode([code(1, { formBox: 205 })], 'effective')).toBeNull();
			expect(proposedLeaseVatCode([], null)).toBeNull();
		});
		it('un code 230 désactivé, d’achat, hors champ ou étranger est ignoré', () => {
			expect(proposedLeaseVatCode([code(1, { active: false })], null)).toBeNull();
			expect(proposedLeaseVatCode([code(1, { kind: 'purchase' })], null)).toBeNull();
			expect(proposedLeaseVatCode([code(1, { kind: 'outside' })], null)).toBeNull();
			expect(proposedLeaseVatCode([code(1, { jurisdiction: 'DE' })], null)).toBeNull();
			// Les ignorés ne comptent pas : l'unique code admis est proposé.
			expect(proposedLeaseVatCode([code(1, { active: false }), code(2)], null)).toBe(2);
		});
		it('la méthode de l’année : un code qui ne la couvre pas est ignoré ; sans méthode, il est retenu (C3)', () => {
			const effectifSeul = code(1, { methods: ['effective'] });
			expect(proposedLeaseVatCode([effectifSeul], 'net_tax_rate')).toBeNull();
			expect(proposedLeaseVatCode([effectifSeul], 'effective')).toBe(1);
			expect(proposedLeaseVatCode([effectifSeul], null)).toBe(1);
		});
	});

	describe('vatCodeIdToSend (M4)', () => {
		it('champ affiché : le choix en cours, « aucun » compris', () => {
			expect(vatCodeIdToSend({ shown: true, chosen: 5, stored: 3 })).toBe(5);
			expect(vatCodeIdToSend({ shown: true, chosen: null, stored: 3 })).toBeNull();
		});
		it('champ masqué (codes en vol, illisibles, société sans inscription) : le code relu, jamais null à sa place (M-relu)', () => {
			expect(vatCodeIdToSend({ shown: false, chosen: null, stored: 3 })).toBe(3);
			expect(vatCodeIdToSend({ shown: false, chosen: 9, stored: 3 })).toBe(3);
		});
		it('création, champ masqué : null (rien n’est relu)', () => {
			expect(vatCodeIdToSend({ shown: false, chosen: null, stored: null })).toBeNull();
		});
	});

	describe('leaseVatCodeShown (M-affichage)', () => {
		it('société sans inscription, bail sans code : masqué', () => {
			expect(leaseVatCodeShown(charges([code(1)]), sansInscription, null)).toBe(false);
		});
		it('même société, bail codé : affiché', () => {
			expect(leaseVatCodeShown(charges([code(1)]), sansInscription, 1)).toBe(true);
		});
		it('société qui a une inscription (passée comprise) : affiché', () => {
			expect(leaseVatCodeShown(charges([code(1)]), inscrite, null)).toBe(true);
		});
		it('société inscrite qui n’a que des codes d’achat actifs : masqué', () => {
			expect(leaseVatCodeShown(charges([code(1, { kind: 'purchase' })]), inscrite, null)).toBe(false);
		});
		it('codes en vol ou en échec : masqué, même pour un bail codé', () => {
			expect(leaseVatCodeShown({ etat: 'pending' }, inscrite, 1)).toBe(false);
			expect(leaseVatCodeShown({ etat: 'failed' }, inscrite, 1)).toBe(false);
		});
	});

	describe('vatCodeIssueText', () => {
		it('un texte propre à chacun des cinq avertissements', () => {
			const valeurs: LeaseVatCodeIssue[] = [
				'inactive',
				'not_registered',
				'year_not_set',
				'not_valid_for_method',
				'code_required'
			];
			const textes = valeurs.map((v) => vatCodeIssueText(v));
			expect(new Set(textes).size).toBe(5);
			expect(textes[0]).toContain('désactivé');
			expect(textes[1]).toContain('ne sera pas inscrite');
			expect(textes[2]).toContain('Paramètres TVA');
			expect(textes[3]).toContain('méthode de décompte');
			// L1 (revue, passes 1 et 2) : un texte vrai dans les trois cas qu'il couvre (option hors
			// méthode effective, code restreint à une autre méthode, code imposable sans activité) : ni promesse d'un code « valide
			// pour cette méthode », ni mention de l'option, ni conseil d'un code précis.
			expect(textes[3]).toBe(
				'Ce code TVA n’est pas admis pour la méthode de décompte de l’année du prochain loyer, ou il lui manque une activité. Choisissez un autre code, au besoin un code d’activité ; s’il manque, un administrateur le crée. Avec le code actuel, Kesh ne préparera pas la facture de ce loyer.'
			);
			expect(textes[3]).not.toContain('valide pour cette méthode');
			expect(textes[3]).not.toContain('option');
			expect(textes[3]).not.toContain('loyers exclus');
			expect(textes[4]).toContain('n’a pas de code TVA');
		});
	});

	describe('rentWithVat (Q-N7)', () => {
		it('le loyer TVA comprise, au centime', () => {
			expect(rentWithVat('1000.00', '8.1', null)).toBe('1081.00');
		});
		it('le demi-centime monte (arrondi commercial)', () => {
			// 1005 × 1.081 = 1086.405
			expect(rentWithVat('1005.00', '8.10', null)).toBe('1086.41');
		});
		it('sans taux, à taux zéro, sans loyer ou sous un avertissement : rien', () => {
			expect(rentWithVat('1000.00', null, null)).toBeNull();
			expect(rentWithVat('1000.00', '0.00', null)).toBeNull();
			expect(rentWithVat(null, '8.10', null)).toBeNull();
			expect(rentWithVat('1000.00', '8.10', 'not_registered')).toBeNull();
		});
		it('une valeur illisible ne lève pas', () => {
			expect(rentWithVat('abc', '8.10', null)).toBeNull();
		});
	});

	describe('leaseVatCodeHelp', () => {
		it('l’aide suit le chiffre du code choisi, jamais son nom', () => {
			const codes = [code(1), code(2, { formBox: 205, rateCategory: 'normal' }), code(3, { formBox: null, rateCategory: 'normal' })];
			expect(leaseVatCodeHelp(1, codes)).toContain('art. 21 LTVA');
			expect(leaseVatCodeHelp(2, codes)).toContain('art. 22 LTVA');
			expect(leaseVatCodeHelp(3, codes)).toBeUndefined();
			expect(leaseVatCodeHelp(null, codes)).toBeUndefined();
			expect(leaseVatCodeHelp(99, codes)).toBeUndefined();
		});
	});

	it('avis des codes illisibles : en écriture seulement', () => {
		expect(shouldNotifyVatCodesError('failed', false)).toBe(true);
		expect(shouldNotifyVatCodesError('failed', true)).toBe(false);
		expect(shouldNotifyVatCodesError('pending', false)).toBe(false);
		expect(shouldNotifyVatCodesError('loaded', false)).toBe(false);
	});
});

describe('corps envoyé et contrôles de l’écran', () => {
	function valide() {
		const v = emptyFormValues();
		v.contactId = 4;
		v.buildingId = 2;
		v.unitId = 6;
		v.startDate = '2026-01-01';
		v.rentAccountId = 9;
		v.amounts = [{ validFrom: '2026-01-01', rentAmount: "1'250.50", chargesRegime: 'included' }];
		return v;
	}
	it('décocher la garantie vide ses trois champs : rien n’est envoyé', () => {
		const v = valide();
		v.depositHeld = false;
		v.depositAmount = '5000';
		v.depositBank = 'Banque';
		v.depositDate = '2026-01-01';
		const b = buildLeaseCreateBody(v);
		expect([b.depositAmount, b.depositBank, b.depositDate]).toEqual([null, null, null]);
		v.depositHeld = true;
		expect(buildLeaseCreateBody(v).depositAmount).toBe('5000');
	});
	it('les champs vides partent en null ; le montant est normalisé ; la version suit', () => {
		const b = buildLeaseUpdateBody(valide(), 3);
		expect(b.dueTerms).toBeNull();
		expect(b.noticeMonths).toBeNull();
		expect(b.amounts[0].rentAmount).toBe('1250.50');
		expect(b.version).toBe(3);
	});
	it('validateLeaseForm : valeurs complètes, aucune erreur — le code TVA est facultatif', () => {
		expect(valide().vatCodeId).toBeNull();
		expect(validateLeaseForm(valide())).toEqual({});
	});
	it('le corps porte toujours vatCodeId, null compris (un PUT sans lui effacerait le code)', () => {
		expect(buildLeaseCreateBody(valide())).toHaveProperty('vatCodeId', null);
		const v = valide();
		v.vatCodeId = 12;
		expect(buildLeaseCreateBody(v).vatCodeId).toBe(12);
		expect(buildLeaseCreateBody(v)).not.toHaveProperty('vatRate');
	});
	it('116-3 : les trois champs des personnes partent toujours, vides compris (le PUT refuse leur absence)', () => {
		const b = buildLeaseUpdateBody(valide(), 3);
		expect(b).toMatchObject({ parties: [], familyHome: false, jointLiability: null });
	});
	it('116-3 : une ligne sans contact choisi est refusée avant l’envoi', () => {
		const v = valide();
		v.parties = [
			{ contact: { id: 5, name: 'A', active: true }, role: 'tenant' },
			{ contact: null, role: 'spouse' }
		];
		expect(validateLeaseForm(v)).toEqual({ 'party-1-contact': 'required' });
	});
	it('validateLeaseForm : obligatoires, montant ambigu ou illisible', () => {
		const v = emptyFormValues();
		v.amounts = [
			{ validFrom: '2026-01-01', rentAmount: '1.250', chargesRegime: 'included' },
			{ validFrom: '', rentAmount: 'abc', chargesRegime: 'included' }
		];
		const e = validateLeaseForm(v);
		expect(e.contactId).toBe('required');
		expect(e.building).toBe('required');
		expect(e.unitId).toBe('required');
		expect(e.startDate).toBe('required');
		expect(e.rentAccountId).toBe('required');
		expect(Object.keys(e).filter((k) => k.toLowerCase().includes('vat'))).toEqual([]);
		expect(e['rent-0-rentAmount']).toBe('ambiguous');
		expect(e['rent-1-validFrom']).toBe('required');
		expect(e['rent-1-rentAmount']).toBe('amount-format');
	});
	it('montant illisible (80-1d, AC 8) : « amount-format » au loyer et à la garantie', () => {
		const v = valide();
		v.amounts = [{ validFrom: '2026-01-01', rentAmount: 'abc', chargesRegime: 'included' }];
		v.depositHeld = true;
		v.depositAmount = 'abc';
		const e = validateLeaseForm(v);
		expect(e['rent-0-rentAmount']).toBe('amount-format');
		expect(e.depositAmount).toBe('amount-format');
	});
	it('taux de référence illisible (80-1d, AC 8) : « rate-format »', () => {
		const v = valide();
		v.referenceRate = '1,7x';
		expect(validateLeaseForm(v).referenceRate).toBe('rate-format');
		v.referenceRate = '1,75';
		expect(validateLeaseForm(v).referenceRate).toBeUndefined();
		// La virgule passe la validation : le corps envoyé porte le point qu'attend le serveur.
		expect(buildLeaseCreateBody(v).referenceRate).toBe('1.75');
	});
	it('date illisible (80-1d, AC 3) : « date-format » pour chaque clé reçue, prioritaire sur « required »', () => {
		const v = valide();
		v.startDate = '';
		v.amounts = [
			{ validFrom: '2026-01-01', rentAmount: '1000', chargesRegime: 'included' },
			{ validFrom: '', rentAmount: '1100', chargesRegime: 'included' }
		];
		const sans = validateLeaseForm(v);
		expect(sans.startDate).toBe('required');
		expect(sans['rent-1-validFrom']).toBe('required');
		const e = validateLeaseForm(v, new Set(['startDate', 'rent-1-validFrom', 'lastAdjustmentDate']));
		expect(e.startDate).toBe('date-format');
		expect(e['rent-1-validFrom']).toBe('date-format');
		expect(e.lastAdjustmentDate).toBe('date-format');
		// Une valeur lisible ailleurs ne rend aucun refus de format.
		expect(validateLeaseForm(valide(), new Set())).toEqual({});
	});
	it('« fin avant l’entrée » n’est PAS contrôlé avant l’envoi (L7) : le refus est celui du serveur', () => {
		const v = valide();
		v.endDate = '2025-01-01';
		expect(validateLeaseForm(v)).toEqual({});
	});
	it('préavis (M-2) : un texte qui n’est pas un entier est refusé, jamais effacé en silence', () => {
		for (const raw of ['3 mois', '2,5', 'trois', '2.5']) {
			const v = valide();
			v.noticeMonths = raw;
			expect(validateLeaseForm(v).noticeMonths, raw).toBe('invalid-notice');
		}
		// L-1 : la borne 0 à 24 annoncée par le message est contrôlée par l'écran.
		for (const raw of ['25', '-1', '100', '99999999999999999999']) {
			const v = valide();
			v.noticeMonths = raw;
			expect(validateLeaseForm(v).noticeMonths, raw).toBe('invalid-notice');
		}
		for (const raw of ['', '  ', '0', '3', ' 24 ']) {
			const v = valide();
			v.noticeMonths = raw;
			expect(validateLeaseForm(v).noticeMonths, raw).toBeUndefined();
		}
		const v = valide();
		v.noticeMonths = ' 3 ';
		expect(buildLeaseCreateBody(v).noticeMonths).toBe(3);
	});
	it('garantie négative (L-11) : message propre, zéro admis', () => {
		const v = valide();
		v.depositHeld = true;
		v.depositAmount = '-5';
		expect(validateLeaseForm(v).depositAmount).toBe('negative-deposit');
		v.depositAmount = '0';
		expect(validateLeaseForm(v).depositAmount).toBeUndefined();
	});
});

describe('formValuesFromLease', () => {
	const lease: LeaseResponse = {
		id: 1,
		contact: { id: 4, name: 'Dupont' },
		unit: { id: 6, label: 'Studio' },
		building: { id: 2, name: 'Tilleuls', address: null },
		startDate: '2026-01-01',
		fixedTerm: false,
		endDate: null,
		dueTerms: null,
		noticeMonths: 3,
		terminationTerms: null,
		referenceRate: '1.25',
		cpiAtSignature: null,
		lastAdjustmentDate: null,
		depositHeld: false,
		depositAmount: null,
		depositBank: null,
		depositDate: null,
		remark: null,
		billingMonths: 1,
		billingAnchorMonth: 1,
		standingOrder: false,
		rentAccountId: 9,
		vatCodeId: 7,
		vatCodeIssue: null,
		parties: [{ contactId: 12, name: 'Garant SA', role: 'guarantor', active: false }],
		familyHome: true,
		jointLiability: false,
		amounts: [
			{ validFrom: '2026-06-01', rentAmount: '1100.00', chargesRegime: 'included' },
			{ validFrom: '2026-01-01', rentAmount: '1000.00', chargesRegime: 'included' }
		],
		state: 'current',
		currentRent: '1000.00',
		active: true,
		version: 2,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00'
	};
	it('trie l’historique par date et met les nombres en chaînes', () => {
		const v = formValuesFromLease(lease);
		expect(v.amounts.map((r) => r.rentAmount)).toEqual(['1’000.00', '1’100.00']);
		expect(v.noticeMonths).toBe('3');
		expect(v.contactId).toBe(4);
		expect(v.vatCodeId).toBe(7);
		expect([v.buildingId, v.unitId, v.billingMonths]).toEqual([2, 6, 1]);
	});
	it('80-3, D4 : loyer et garantie sous la forme du champ ; le corps envoyé reste celui de l’API', () => {
		const v = formValuesFromLease({ ...lease, depositHeld: true, depositAmount: '4500.00' });
		expect(v.depositAmount).toBe('4’500.00');
		expect(validateLeaseForm(v)).toEqual({});
		const b = buildLeaseUpdateBody(v, 2);
		expect(b.amounts.map((a) => a.rentAmount)).toEqual(['1000.00', '1100.00']);
		expect(b.depositAmount).toBe('4500.00');
		expect(formValuesFromLease(lease).depositAmount).toBe('');
	});
	it('116-3 : personnes et aide-mémoire, de la fiche lue au corps envoyé', () => {
		const v = formValuesFromLease(lease);
		expect(v.parties).toEqual([{ contact: { id: 12, name: 'Garant SA', active: false }, role: 'guarantor' }]);
		const b = buildLeaseUpdateBody(v, 2);
		expect(b.parties).toEqual([{ contactId: 12, role: 'guarantor' }]);
		expect([b.familyHome, b.jointLiability]).toEqual([true, false]);
	});
});

describe('pagination de la liste — Q-5 (décision de Guy du 2026-12-10), 50 par page (80-1d, charte TA4)', () => {
	it('cinquante fiches par page', () => {
		expect(LEASE_PAGE_SIZE).toBe(50);
	});
	it('lastPageOffset : l’offset de la dernière page non vide, jamais négatif', () => {
		expect(lastPageOffset(0, 50)).toBe(0);
		expect(lastPageOffset(50, 50)).toBe(0);
		expect(lastPageOffset(51, 50)).toBe(50);
		expect(lastPageOffset(100, 50)).toBe(50);
		expect(lastPageOffset(101, 50)).toBe(100);
	});
	it('la lecture de F7 et F16 reste bornée à 100 fiches (angle mort écrit)', () => {
		expect(LEASE_LOOKUP_LIMIT).toBe(100);
	});
});

describe('la vue de la liste dans l’adresse (80-1d, AC 12, charte TA10)', () => {
	const lire = (s: string) => leaseListStateFromUrl(new URLSearchParams(s));
	it('défauts : archives masquées, première page', () => {
		expect(lire('')).toEqual({ includeArchived: false, offset: 0, buildingId: null, unitId: null });
	});
	it('lit les noms de l’API', () => {
		expect(lire('includeArchived=true&offset=50')).toEqual({ includeArchived: true, offset: 50, buildingId: null, unitId: null });
	});
	it('une valeur illisible retombe sur le défaut ; un offset négatif sur 0', () => {
		expect(lire('includeArchived=oui&offset=abc')).toEqual({ includeArchived: false, offset: 0, buildingId: null, unitId: null });
		expect(lire('offset=-50')).toEqual({ includeArchived: false, offset: 0, buildingId: null, unitId: null });
		expect(lire('offset=12.5')).toEqual({ includeArchived: false, offset: 0, buildingId: null, unitId: null });
	});
	it('écrit l’adresse sans les valeurs par défaut', () => {
		expect(leaseListSearch({ includeArchived: false, offset: 0 })).toBe('');
		expect(leaseListSearch({ includeArchived: true, offset: 0 })).toBe('?includeArchived=true');
		expect(leaseListSearch({ includeArchived: false, offset: 50 })).toBe('?offset=50');
		expect(leaseListSearch({ includeArchived: true, offset: 100 })).toBe('?includeArchived=true&offset=100');
	});
});

describe('filtres de la liste dans l’adresse — Story 80-4c-bis (AC-7)', () => {
	const lire = (q: string) => leaseListStateFromUrl(new URLSearchParams(q));
	it('un entier positif est gardé, inconnu ou contradictoire compris ; une valeur illisible est ignorée', () => {
		expect(lire('buildingId=3&unitId=999999')).toMatchObject({ buildingId: 3, unitId: 999999 });
		for (const illisible of ['abc', '0', '-2', '1.5', '']) {
			expect(lire(`buildingId=${illisible}&unitId=${illisible}`)).toMatchObject({ buildingId: null, unitId: null });
		}
	});
	it('l’adresse porte les filtres avec la case et la page', () => {
		expect(leaseListSearch({ includeArchived: true, offset: 50, buildingId: 3, unitId: 8 })).toBe(
			'?buildingId=3&unitId=8&includeArchived=true&offset=50'
		);
		expect(leaseListSearch({ includeArchived: false, offset: 0, buildingId: null, unitId: null })).toBe('');
	});
});
