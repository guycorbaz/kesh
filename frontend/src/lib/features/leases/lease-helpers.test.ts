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
	LEASE_LOOKUP_LIMIT,
	LEASE_PAGE_SIZE,
	buildLeaseBody,
	emptyFormValues,
	fieldVatValue,
	findDuplicateLease,
	formValuesFromLease,
	initialCreateVat,
	isRateDisabled,
	lastPageOffset,
	proposedRentAccountId,
	refusalPlace,
	rowRateDisabled,
	showVatNotice,
	sortRents,
	syncFirstRent,
	validateLeaseForm,
	shouldNotifyVatError,
	vatChoiceMissing,
	type VatLoadState
} from './lease-helpers';
import { leaseStateTone } from './lease-status-tone';
import { LEASE_STATES, type LeaseResponse } from './leases.types';

const DOC = readFileSync('../docs/api-external.md', 'utf-8');
const SECTION = DOC.slice(DOC.indexOf('### Fiches de bail'), DOC.indexOf('### Notes du tableau des ressources'));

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

	it('le guide de l’API nomme seize codes LEASE_*', () => {
		expect(codes.length).toBe(16);
	});

	it('chaque code du guide a une place, jamais le repli par défaut', () => {
		const sansPlace = codes.filter((c) => refusalPlace(c, { field: 'remark', rentIndex: 0 }).kind === 'general');
		expect(sansPlace).toEqual([]);
	});

	it('les noms JSON de LEASE_FIELD_INVALID nommés par la 80-1a placent le refus près du champ', () => {
		const champs = [
			'objectLabel', 'objectAddress', 'dueTerms', 'terminationTerms', 'noticeMonths',
			'referenceRate', 'cpiAtSignature', 'depositAmount', 'depositBank', 'remark'
		];
		for (const f of champs) {
			expect(SECTION).toContain('`' + f + '`');
			expect(refusalPlace('LEASE_FIELD_INVALID', { field: f })).toEqual({ kind: 'field', key: f });
		}
	});

	it('un champ inconnu retombe sur le message général', () => {
		expect(refusalPlace('LEASE_FIELD_INVALID', { field: 'nimporte' }).kind).toBe('general');
		expect(refusalPlace('LEASE_FIELD_INVALID', undefined).kind).toBe('general');
		expect(refusalPlace('LEASE_FIELD_INVALID', { field: 42 }).kind).toBe('general');
	});

	it('les champs simples', () => {
		expect(refusalPlace('LEASE_END_BEFORE_START', { field: 'endDate' })).toEqual({ kind: 'field', key: 'endDate' });
		expect(refusalPlace('LEASE_FIXED_TERM_WITHOUT_END', { field: 'endDate' })).toEqual({ kind: 'field', key: 'endDate' });
		expect(refusalPlace('LEASE_DEPOSIT_INCONSISTENT', { field: 'depositHeld' })).toEqual({ kind: 'field', key: 'depositHeld' });
		expect(refusalPlace('LEASE_ACCOUNT_INVALID', { field: 'rentAccountId', reason: 'INACTIVE' })).toEqual({ kind: 'field', key: 'rentAccountId' });
		expect(refusalPlace('LEASE_VAT_RATE_INVALID', { field: 'vatRate' })).toEqual({ kind: 'field', key: 'vatRate' });
		expect(refusalPlace('LEASE_TENANT_INVALID', { field: 'contactId' })).toEqual({ kind: 'field', key: 'contactId' });
		expect(refusalPlace('LEASE_TENANT_ARCHIVED', { field: 'contactId' })).toEqual({ kind: 'field', key: 'contactId' });
		expect(refusalPlace('LEASE_RENTS_EMPTY', { field: 'rents' })).toEqual({ kind: 'field', key: 'rents' });
		expect(refusalPlace('LEASE_RENTS_TOO_MANY', { field: 'rents' })).toEqual({ kind: 'field', key: 'rents' });
	});

	it('les refus d’une ligne : la ligne désignée, ou le tableau sans rentIndex', () => {
		expect(refusalPlace('LEASE_AMOUNT_INVALID', { field: 'rentAmount', rentIndex: 2 })).toEqual({ kind: 'field', key: 'rent-2-rentAmount' });
		// La première ligne suit la date d'entrée et sa date est désactivée (Q-2) : le refus va à l'entrée (L-5).
		expect(refusalPlace('LEASE_FIRST_RENT_NOT_AT_START', { field: 'validFrom', rentIndex: 0 })).toEqual({ kind: 'field', key: 'startDate' });
		expect(refusalPlace('LEASE_RENT_AFTER_END', { field: 'validFrom', rentIndex: 0 })).toEqual({ kind: 'field', key: 'startDate' });
		expect(refusalPlace('LEASE_RENT_AFTER_END', { field: 'validFrom', rentIndex: 1 })).toEqual({ kind: 'field', key: 'rent-1-validFrom' });
		expect(refusalPlace('LEASE_RENT_DATE_DUPLICATE', { field: 'validFrom', rentIndex: 1 })).toEqual({ kind: 'field', key: 'rent-1-validFrom' });
		// Doublon refusé par la base : `{ field: "validFrom" }` seul, près du tableau.
		expect(refusalPlace('LEASE_RENT_DATE_DUPLICATE', { field: 'validFrom' })).toEqual({ kind: 'field', key: 'rents' });
	});

	it('modes de rechargement : office, invite, aucun', () => {
		expect(refusalPlace('LEASE_ARCHIVED')).toEqual({ kind: 'banner', reload: 'office' });
		expect(refusalPlace('LEASE_NOT_ARCHIVED')).toEqual({ kind: 'banner', reload: 'office' });
		expect(refusalPlace('OPTIMISTIC_LOCK_CONFLICT')).toEqual({ kind: 'banner', reload: 'invite' });
		expect(refusalPlace('INTERNAL_ERROR')).toEqual({ kind: 'general' });
		expect(refusalPlace('NOT_FOUND')).toEqual({ kind: 'notFound' });
		expect(refusalPlace('VALIDATION_ERROR')).toEqual({ kind: 'general' });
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

describe('findDuplicateLease — F16', () => {
	const fiches = [
		{ id: 1, contact: { id: 7, name: 'A' }, objectLabel: 'Appartement 3 pièces', active: true },
		{ id: 2, contact: { id: 7, name: 'A' }, objectLabel: 'Garage', active: false }
	];
	it('même contact, objet comparé sans blancs de tête et de fin et sans la casse', () => {
		expect(findDuplicateLease(fiches, 7, '  appartement 3 PIÈCES ')?.id).toBe(1);
		expect(findDuplicateLease(fiches, 7, 'Appartement 3 pièces 2')).toBeNull();
	});
	it('fiches actives seulement ; autre contact : aucune', () => {
		expect(findDuplicateLease(fiches, 7, 'garage')).toBeNull();
		expect(findDuplicateLease(fiches, 8, 'Appartement 3 pièces')).toBeNull();
		expect(findDuplicateLease(fiches, null, 'Appartement 3 pièces')).toBeNull();
		expect(findDuplicateLease(fiches, 7, '   ')).toBeNull();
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
		v.objectLabel = 'Studio';
		v.rentAccountId = 3;
		v.vatRate = '0.00';
		v.startDate = '2026-02-01';
		v.rents = [{ validFrom: '2026-01-01', rentAmount: '900.00' }];
		const body = buildLeaseBody(v);
		expect(body.rents[0].validFrom).toBe('2026-02-01');
	});
	it('sortRents trie par date et envoie dans l’ordre affiché', () => {
		const rents = [
			{ validFrom: '2026-06-01', rentAmount: '2' },
			{ validFrom: '2025-01-01', rentAmount: '1' }
		];
		expect(sortRents(rents).map((r) => r.rentAmount)).toEqual(['1', '2']);
	});
});

describe('taux de TVA désactivé — H1 (variante (b) de la 89-7)', () => {
	const actifs = ['0.00', '2.60', '8.10'];
	const prets: VatLoadState = 'ready';

	it('taux désactivé enregistré : le champ s’ouvre VIDE, jamais la première option', () => {
		expect(isRateDisabled('5.55', actifs, prets)).toBe(true);
		expect(fieldVatValue('5.55', '5.55', actifs, prets)).toBe('');
		expect(showVatNotice('5.55', '', actifs, prets)).toBe(true);
	});
	it('taux actif enregistré : conservé (comparaison par valeur, 8.1 = 8.10)', () => {
		expect(isRateDisabled('8.1', actifs, prets)).toBe(false);
		expect(fieldVatValue('8.1', '8.1', actifs, prets)).toBe('8.1');
	});
	it('pendant le chargement ou après un échec : aucun avis, aucune décision', () => {
		for (const etat of ['loading', 'error'] as VatLoadState[]) {
			expect(isRateDisabled('5.55', actifs, etat)).toBe(false);
			expect(showVatNotice('5.55', '', actifs, etat)).toBe(false);
			expect(fieldVatValue('5.55', '5.55', actifs, etat)).toBe('5.55');
		}
	});
	it('l’avis disparaît dès qu’un taux actif est choisi', () => {
		expect(showVatNotice('5.55', '2.60', actifs, prets)).toBe(false);
	});
	it('le choix d’un taux actif est exigé (taux chargés)', () => {
		expect(vatChoiceMissing('', actifs, prets)).toBe(true);
		expect(vatChoiceMissing('5.55', actifs, prets)).toBe(true);
		expect(vatChoiceMissing('8.10', actifs, prets)).toBe(false);
		expect(vatChoiceMissing('', actifs, 'loading')).toBe(false);
	});
	it('création : 0,00 proposé s’il est actif, sinon rien ne retombe sur 8,10', () => {
		expect(initialCreateVat(actifs, prets)).toBe('0.00');
		expect(initialCreateVat(['2.60', '8.10'], prets)).toBe('');
		expect(initialCreateVat(actifs, 'loading')).toBe('');
	});
	it('la marque de la liste : bail ACTIF à taux désactivé, taux chargés seulement', () => {
		expect(rowRateDisabled({ active: true, vatRate: '5.55' }, actifs, prets)).toBe(true);
		expect(rowRateDisabled({ active: false, vatRate: '5.55' }, actifs, prets)).toBe(false);
		expect(rowRateDisabled({ active: true, vatRate: '8.10' }, actifs, prets)).toBe(false);
		expect(rowRateDisabled({ active: true, vatRate: '5.55' }, actifs, 'error')).toBe(false);
	});
});

describe('corps envoyé et contrôles de l’écran', () => {
	function valide() {
		const v = emptyFormValues();
		v.contactId = 4;
		v.objectLabel = '  Appartement  ';
		v.startDate = '2026-01-01';
		v.rentAccountId = 9;
		v.vatRate = '0.00';
		v.rents = [{ validFrom: '2026-01-01', rentAmount: "1'250.50" }];
		return v;
	}
	it('décocher la garantie vide ses trois champs : rien n’est envoyé', () => {
		const v = valide();
		v.depositHeld = false;
		v.depositAmount = '5000';
		v.depositBank = 'Banque';
		v.depositDate = '2026-01-01';
		const b = buildLeaseBody(v);
		expect([b.depositAmount, b.depositBank, b.depositDate]).toEqual([null, null, null]);
		v.depositHeld = true;
		expect(buildLeaseBody(v).depositAmount).toBe('5000');
	});
	it('les champs vides partent en null ; le montant est normalisé ; la version suit', () => {
		const b = buildLeaseBody(valide(), 3);
		expect(b.objectLabel).toBe('Appartement');
		expect(b.objectAddress).toBeNull();
		expect(b.noticeMonths).toBeNull();
		expect(b.rents[0].rentAmount).toBe('1250.50');
		expect(b.version).toBe(3);
		expect(buildLeaseBody(valide()).version).toBeUndefined();
	});
	it('validateLeaseForm : valeurs complètes, aucune erreur', () => {
		expect(validateLeaseForm(valide(), ['0.00'], 'ready')).toEqual({});
	});
	it('validateLeaseForm : obligatoires, montant ambigu ou illisible, taux à choisir', () => {
		const v = emptyFormValues();
		v.rents = [
			{ validFrom: '2026-01-01', rentAmount: '1.250' },
			{ validFrom: '', rentAmount: 'abc' }
		];
		const e = validateLeaseForm(v, ['0.00'], 'ready');
		expect(e.contactId).toBe('required');
		expect(e.objectLabel).toBe('required');
		expect(e.startDate).toBe('required');
		expect(e.rentAccountId).toBe('required');
		expect(e.vatRate).toBe('choose-rate');
		expect(e['rent-0-rentAmount']).toBe('ambiguous');
		expect(e['rent-1-validFrom']).toBe('required');
		expect(e['rent-1-rentAmount']).toBe('invalid');
	});
	it('« fin avant l’entrée » n’est PAS contrôlé avant l’envoi (L7) : le refus est celui du serveur', () => {
		const v = valide();
		v.endDate = '2025-01-01';
		expect(validateLeaseForm(v, ['0.00'], 'ready')).toEqual({});
	});
	it('envoi refusé tant que les taux ne sont pas chargés', () => {
		expect(validateLeaseForm(valide(), [], 'loading').vatRate).toBe('choose-rate');
		expect(validateLeaseForm(valide(), [], 'error').vatRate).toBe('vat-unavailable');
	});
	it('préavis (M-2) : un texte qui n’est pas un entier est refusé, jamais effacé en silence', () => {
		for (const raw of ['3 mois', '2,5', 'trois', '2.5']) {
			const v = valide();
			v.noticeMonths = raw;
			expect(validateLeaseForm(v, ['0.00'], 'ready').noticeMonths, raw).toBe('invalid-notice');
		}
		// L-1 : la borne 0 à 24 annoncée par le message est contrôlée par l'écran.
		for (const raw of ['25', '-1', '100', '99999999999999999999']) {
			const v = valide();
			v.noticeMonths = raw;
			expect(validateLeaseForm(v, ['0.00'], 'ready').noticeMonths, raw).toBe('invalid-notice');
		}
		for (const raw of ['', '  ', '0', '3', ' 24 ']) {
			const v = valide();
			v.noticeMonths = raw;
			expect(validateLeaseForm(v, ['0.00'], 'ready').noticeMonths, raw).toBeUndefined();
		}
		const v = valide();
		v.noticeMonths = ' 3 ';
		expect(buildLeaseBody(v).noticeMonths).toBe(3);
	});
	it('avis des taux illisibles (L-2) : un seul, jamais en lecture seule', () => {
		const e = { vatState: 'error' as const };
		expect(shouldNotifyVatError({ ...e, listLoading: false, listFailed: false })).toBe(true);
		expect(shouldNotifyVatError({ ...e })).toBe(true); // fiche : pas de liste
		expect(shouldNotifyVatError({ ...e, listFailed: true })).toBe(false);
		expect(shouldNotifyVatError({ ...e, listLoading: true })).toBe(false);
		expect(shouldNotifyVatError({ ...e, readonly: true })).toBe(false);
		expect(shouldNotifyVatError({ vatState: 'ready' })).toBe(false);
		expect(shouldNotifyVatError({ vatState: 'loading' })).toBe(false);
	});
	it('garantie négative (L-11) : message propre, zéro admis', () => {
		const v = valide();
		v.depositHeld = true;
		v.depositAmount = '-5';
		expect(validateLeaseForm(v, ['0.00'], 'ready').depositAmount).toBe('negative-deposit');
		v.depositAmount = '0';
		expect(validateLeaseForm(v, ['0.00'], 'ready').depositAmount).toBeUndefined();
	});
});

describe('formValuesFromLease', () => {
	const lease: LeaseResponse = {
		id: 1,
		contact: { id: 4, name: 'Dupont' },
		objectLabel: 'Studio',
		objectAddress: null,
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
		rentAccountId: 9,
		vatRate: '0.00',
		rents: [
			{ validFrom: '2026-06-01', rentAmount: '1100.00' },
			{ validFrom: '2026-01-01', rentAmount: '1000.00' }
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
		expect(v.rents.map((r) => r.rentAmount)).toEqual(['1000.00', '1100.00']);
		expect(v.noticeMonths).toBe('3');
		expect(v.contactId).toBe(4);
	});
});

describe('pagination de la liste — Q-5 (décision de Guy du 2026-12-10)', () => {
	it('vingt fiches par page', () => {
		expect(LEASE_PAGE_SIZE).toBe(20);
	});
	it('lastPageOffset : l’offset de la dernière page non vide, jamais négatif', () => {
		expect(lastPageOffset(0, 20)).toBe(0);
		expect(lastPageOffset(20, 20)).toBe(0);
		expect(lastPageOffset(21, 20)).toBe(20);
		expect(lastPageOffset(40, 20)).toBe(20);
		expect(lastPageOffset(41, 20)).toBe(40);
	});
	it('la lecture de F7 et F16 reste bornée à 100 fiches (angle mort écrit)', () => {
		expect(LEASE_LOOKUP_LIMIT).toBe(100);
	});
});
