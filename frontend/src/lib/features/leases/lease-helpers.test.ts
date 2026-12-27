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
	buildLeaseBody,
	emptyFormValues,
	findDuplicateLease,
	formValuesFromLease,
	lastPageOffset,
	leaseListSearch,
	leaseListStateFromUrl,
	leaseVatCodeHelp,
	leaseVatCodeShown,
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
import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
import type { Lecture } from '$lib/features/accounts/vat-default';
import type { VatRegistration } from '$lib/features/vat-settings/vat-settings.types';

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

	it('le guide de l’API nomme vingt et un codes LEASE_* (80-1c : le refus du taux a disparu)', () => {
		expect(codes.length).toBe(21);
		expect(codes).not.toContain('LEASE_VAT_RATE_INVALID');
	});

	it('80-1c : les trois refus du code TVA, nommés par le guide, vont sous le champ `vat-code`', () => {
		for (const c of ['VAT_CODE_NOT_FOUND', 'VAT_CODE_INACTIVE', 'VAT_SALE_CODE_EXPECTED']) {
			expect(SECTION).toContain('`' + c + '`');
			expect(refusalPlace(c, { field: 'vatCodeId', vatCodeId: 7 })).toEqual({ kind: 'field', key: 'vat-code' });
		}
		// L'ancien code de refus n'a plus de place.
		expect(refusalPlace('LEASE_VAT_RATE_INVALID', { field: 'vatRate' }).kind).toBe('general');
	});

	/** Refus nés avec la 80-4b (serveur), que l'écran ne place pas encore : liste à vider par la 80-4c-bis. */
	const SANS_PLACE_JUSQU_A_LA_80_4C_BIS = [
		'LEASE_CHARGES_REGIME_NOT_AVAILABLE',
		'LEASE_TENANT_IMMUTABLE',
		'LEASE_UNIT_ARCHIVED',
		'LEASE_UNIT_IMMUTABLE',
		'LEASE_UNIT_INVALID',
		'LEASE_UNIT_OVERLAP'
	];

	it('chaque code du guide a une place, jamais le repli par défaut, sauf les six de la 80-4b', () => {
		const sansPlace = codes.filter((c) => refusalPlace(c, { field: 'remark', rentIndex: 0 }).kind === 'general');
		expect(sansPlace.sort()).toEqual(SANS_PLACE_JUSQU_A_LA_80_4C_BIS);
	});

	it('les noms JSON de LEASE_FIELD_INVALID nommés par la 80-1a placent le refus près du champ', () => {
		const champs = [
			// `objectLabel` et `objectAddress` ont quitté le contrat (80-4b) ; l'écran les perd à la 80-4c-bis.
			'dueTerms', 'terminationTerms', 'noticeMonths',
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
			// L1 (revue, passes 1 et 2) : un texte vrai dans les deux cas qu'il couvre (option hors
			// méthode effective, code restreint à une autre méthode) : ni promesse d'un code « valide
			// pour cette méthode », ni mention de l'option, ni conseil d'un code précis.
			expect(textes[3]).toBe(
				'Ce code TVA n’est pas admis pour la méthode de décompte de l’année du prochain loyer. Choisissez un autre code : sinon, Kesh ne préparera pas la facture de ce loyer.'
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
		v.objectLabel = '  Appartement  ';
		v.startDate = '2026-01-01';
		v.rentAccountId = 9;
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
	it('validateLeaseForm : valeurs complètes, aucune erreur — le code TVA est facultatif', () => {
		expect(valide().vatCodeId).toBeNull();
		expect(validateLeaseForm(valide())).toEqual({});
	});
	it('le corps porte toujours vatCodeId, null compris (un PUT sans lui effacerait le code)', () => {
		expect(buildLeaseBody(valide())).toHaveProperty('vatCodeId', null);
		const v = valide();
		v.vatCodeId = 12;
		expect(buildLeaseBody(v).vatCodeId).toBe(12);
		expect(buildLeaseBody(v)).not.toHaveProperty('vatRate');
	});
	it('validateLeaseForm : obligatoires, montant ambigu ou illisible', () => {
		const v = emptyFormValues();
		v.rents = [
			{ validFrom: '2026-01-01', rentAmount: '1.250' },
			{ validFrom: '', rentAmount: 'abc' }
		];
		const e = validateLeaseForm(v);
		expect(e.contactId).toBe('required');
		expect(e.objectLabel).toBe('required');
		expect(e.startDate).toBe('required');
		expect(e.rentAccountId).toBe('required');
		expect(Object.keys(e).filter((k) => k.toLowerCase().includes('vat'))).toEqual([]);
		expect(e['rent-0-rentAmount']).toBe('ambiguous');
		expect(e['rent-1-validFrom']).toBe('required');
		expect(e['rent-1-rentAmount']).toBe('amount-format');
	});
	it('montant illisible (80-1d, AC 8) : « amount-format » au loyer et à la garantie', () => {
		const v = valide();
		v.rents = [{ validFrom: '2026-01-01', rentAmount: 'abc' }];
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
	});
	it('date illisible (80-1d, AC 3) : « date-format » pour chaque clé reçue, prioritaire sur « required »', () => {
		const v = valide();
		v.startDate = '';
		v.rents = [
			{ validFrom: '2026-01-01', rentAmount: '1000' },
			{ validFrom: '', rentAmount: '1100' }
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
		expect(buildLeaseBody(v).noticeMonths).toBe(3);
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
		vatCodeId: 7,
		vatCodeIssue: null,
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
		expect(v.vatCodeId).toBe(7);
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
		expect(lire('')).toEqual({ includeArchived: false, offset: 0 });
	});
	it('lit les noms de l’API', () => {
		expect(lire('includeArchived=true&offset=50')).toEqual({ includeArchived: true, offset: 50 });
	});
	it('une valeur illisible retombe sur le défaut ; un offset négatif sur 0', () => {
		expect(lire('includeArchived=oui&offset=abc')).toEqual({ includeArchived: false, offset: 0 });
		expect(lire('offset=-50')).toEqual({ includeArchived: false, offset: 0 });
		expect(lire('offset=12.5')).toEqual({ includeArchived: false, offset: 0 });
	});
	it('écrit l’adresse sans les valeurs par défaut', () => {
		expect(leaseListSearch({ includeArchived: false, offset: 0 })).toBe('');
		expect(leaseListSearch({ includeArchived: true, offset: 0 })).toBe('?includeArchived=true');
		expect(leaseListSearch({ includeArchived: false, offset: 50 })).toBe('?offset=50');
		expect(leaseListSearch({ includeArchived: true, offset: 100 })).toBe('?includeArchived=true&offset=100');
	});
});
