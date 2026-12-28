// Story 82-2b (AC-1, C-82-2-26) — le prédicat « bouton offert » de « Modifier les attributs »,
// partagé par la fiche et `editPermissionNotice` : une seule règle, testée ici.

import { describe, it, expect } from 'vitest';
import type {
	EditPermission,
	EditVerdict,
	FreezeCause,
	JournalEntryDetailResponse,
	ModificationBlocker,
	ReversalBlocker
} from './journal-entries.types';
import {
	hasOwnershipGuard,
	isRevaluation,
	isVatSettlementEntry,
	isVatTransitionEntry,
	lineAttributesNeedsVatStatus,
	lineAttributesOffered,
	type LineAttributesOfferInput
} from './line-attributes-offer';
import { registrationOfStatus } from '$lib/features/vat-codes/vat-code-visibility';

const verrou: FreezeCause = { code: 'PERIOD_LOCKED', label: '2026-03-31', details: { through: '2026-03-31' } };
const clos: FreezeCause = { code: 'FISCAL_YEAR_CLOSED', label: '2025', details: { fiscalYearName: '2025' } };
const complet: FreezeCause = { code: 'ACCOUNT_FROZEN_FULL', label: '1000', details: null };
const montants: FreezeCause = { code: 'ACCOUNT_FROZEN_AMOUNTS', label: '1000', details: null };

function perm(amounts: EditVerdict, vat: EditVerdict, other: EditVerdict, cause: FreezeCause | null): EditPermission {
	const v = (verdict: EditVerdict) => ({ verdict, cause: verdict === 'allowed' ? null : cause });
	return {
		amounts: v(amounts),
		vatAttributes: v(vat),
		otherAttributes: v(other),
		// Story 41-5 — sans effet sur les attributs de ligne.
		attachDocument: v('allowed'),
		deleteDocument: v('allowed'),
		freezes: cause ? [cause] : [],
	};
}

const SANS_GEL = perm('allowed', 'allowed', 'allowed', null);
const VERROU = perm('refused', 'needsAcknowledgement', 'needsAcknowledgement', verrou);
const CLOS = perm('refused', 'refused', 'needsAcknowledgement', clos);
const COMPLET = perm('refused', 'refused', 'refused', complet);
const MONTANTS = perm('refused', 'allowed', 'allowed', montants);

type Entry = LineAttributesOfferInput['entry'];

function entry(over: Partial<JournalEntryDetailResponse> = {}): Entry {
	return {
		modifiable: true,
		modificationBlockedBy: null,
		reversalBlockedBy: null,
		editPermission: SANS_GEL,
		lines: [
			{ id: 1, accountId: 10, lineOrder: 1, debit: '100.00', credit: '0.00', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null },
			{ id: 2, accountId: 11, lineOrder: 2, debit: '0.00', credit: '100.00', projectId: null, letteringKey: null, letteringCode: null, letteringOrigin: null }
		],
		...over
	};
}

const coded = (e: Entry): Entry => ({
	...e,
	lines: e.lines.map((l, i) => (i === 0 ? { ...l, vat: { codeId: 5, role: 'base' as const, group: 1 } } : l))
});

const ACTIF = [{ active: true }];

function input(e: Entry, over: Partial<LineAttributesOfferInput> = {}): LineAttributesOfferInput {
	return { entry: e, role: 'Admin', vatCodes: ACTIF, registration: 'registered', ...over };
}

const blocked = (code: ModificationBlocker, rev: ReversalBlocker | null = null, p: EditPermission = SANS_GEL) =>
	entry({ modifiable: false, modificationBlockedBy: code, reversalBlockedBy: rev, editPermission: p });

describe('lineAttributesOffered — visibilité du bouton', () => {
	it('écriture modifiable sans gel : absent (le formulaire est le seul chemin)', () => {
		expect(lineAttributesOffered(input(entry()))).toBe(false);
	});

	it('verrou de période, écriture saisie à la main : présent', () => {
		expect(lineAttributesOffered(input(blocked('PERIOD_LOCKED', null, VERROU)))).toBe(true);
	});

	it('Comptable sous verrou de période : présent (dialogue informatif)', () => {
		expect(lineAttributesOffered(input(blocked('PERIOD_LOCKED', null, VERROU), { role: 'Comptable' }))).toBe(true);
	});

	it('gel complet : absent', () => {
		expect(lineAttributesOffered(input(blocked('ACCOUNT_FROZEN_FULL', null, COMPLET)))).toBe(false);
	});

	it('gel des montants, écriture modifiable : présent, à côté de Modifier (C-82-2-21)', () => {
		expect(lineAttributesOffered(input(entry({ editPermission: MONTANTS })))).toBe(true);
	});

	it('rôle Consultation : absent', () => {
		expect(lineAttributesOffered(input(blocked('PERIOD_LOCKED', null, VERROU), { role: 'Consultation' }))).toBe(false);
		expect(lineAttributesOffered(input(blocked('PERIOD_LOCKED', null, VERROU), { role: null }))).toBe(false);
	});

	it('écriture saisie à la main d’un exercice clos : présent (libellé et projet avec accusé)', () => {
		expect(lineAttributesOffered(input(blocked('FISCAL_YEAR_CLOSED', null, CLOS)))).toBe(true);
	});

	it('écriture de facture d’un exercice clos : absent (TVA refusée, libellé et projet gardés)', () => {
		expect(lineAttributesOffered(input(blocked('FISCAL_YEAR_CLOSED', 'OWNED_BY_INVOICE', CLOS)))).toBe(false);
	});

	it('écriture de pièce d’une période verrouillée : présent (TVA avec accusé)', () => {
		expect(lineAttributesOffered(input(blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE', VERROU)))).toBe(true);
	});

	// Story 87-3b (revue P1, L-1) — l'écriture d'une transition TVA : ses codes TVA sont fermés ; le
	// bouton s'offre pour le libellé et les projets, et le statut de la date n'est jamais lu pour elle.
	// Limite écrite : sur sa contre-passation, `IS_A_REVERSAL` masque le motif (le serveur refuse).
	it('écriture de transition TVA : TVA fermée, bouton pour le libellé et les projets', () => {
		expect(isVatTransitionEntry(blocked('VAT_TRANSITION_ENTRY'))).toBe(true);
		expect(isVatTransitionEntry(blocked('PERIOD_LOCKED'))).toBe(false);
		expect(lineAttributesOffered(input(coded(blocked('VAT_TRANSITION_ENTRY', null, SANS_GEL))))).toBe(true);
		expect(lineAttributesNeedsVatStatus({ entry: blocked('VAT_TRANSITION_ENTRY', null, SANS_GEL), role: 'Admin', vatCodes: ACTIF })).toBe(false);
	});

	it('réévaluation reconnue : absent', () => {
		expect(lineAttributesOffered(input(blocked('ENTRY_IS_FX_REVALUATION', null, SANS_GEL)))).toBe(false);
		expect(lineAttributesOffered(input(blocked('ENTRY_IS_FX_REVALUATION', null, MONTANTS)))).toBe(false);
	});

	it('pièce d’une période ouverte : présent si la société est inscrite (TVA seule)', () => {
		const e = blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE');
		expect(lineAttributesOffered(input(e))).toBe(true);
	});

	it('société non inscrite, écriture de facture d’une période ouverte : absent', () => {
		const e = blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE');
		expect(lineAttributesOffered(input(e, { registration: 'not_registered' }))).toBe(false);
	});

	it('statut en attente : absent ; statut en échec : présent (le serveur juge)', () => {
		const e = blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE');
		expect(lineAttributesOffered(input(e, { registration: 'pending' }))).toBe(false);
		expect(lineAttributesOffered(input(e, { registration: 'unknown' }))).toBe(true);
	});

	it('une ligne codée montre ses cellules même pour une société non inscrite', () => {
		const e = coded(blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE'));
		expect(lineAttributesOffered(input(e, { registration: 'not_registered' }))).toBe(true);
	});

	it('aucun code actif ni ligne codée : la TVA ne compte pas', () => {
		const e = blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE');
		expect(lineAttributesOffered(input(e, { vatCodes: [{ active: false }] }))).toBe(false);
	});

	it('la garde de propriété lue sur reversalBlockedBy, même quand le motif est l’exercice clos', () => {
		expect(hasOwnershipGuard(blocked('FISCAL_YEAR_CLOSED', 'OWNED_BY_SETTLEMENT', CLOS))).toBe(true);
		expect(hasOwnershipGuard(blocked('FISCAL_YEAR_CLOSED', 'ACCOUNT_ARCHIVED', CLOS))).toBe(false);
		expect(hasOwnershipGuard(blocked('DETACHED_SUPPLIER_SETTLEMENT'))).toBe(true);
		expect(hasOwnershipGuard(blocked('MATCHED_BANK_TRANSACTION'))).toBe(true);
		expect(hasOwnershipGuard(blocked('ENTRY_LETTERED'))).toBe(false);
		expect(isRevaluation(blocked('ENTRY_IS_FX_REVALUATION'))).toBe(true);
	});

	// Story tva4b-6 (AC-10) — l'écriture de décompte d'un décompte de TVA est une garde de propriété,
	// lue sur le seul motif de modification (mutation : retirée d'`OWNERSHIP_BLOCKERS`).
	it('OWNED_BY_VAT_RETURN est une garde de propriété (motif de modification seul)', () => {
		expect(hasOwnershipGuard({ modificationBlockedBy: 'OWNED_BY_VAT_RETURN', reversalBlockedBy: null })).toBe(true);
	});

	// Story tva4b-6 (C-6-22) — aucun champ ne s'y modifie (le serveur refuse aussi la TVA) : pas de
	// bouton, même société inscrite avec un code actif (mutation : `isVatSettlementEntry` retiré).
	it('écriture de décompte (OWNED_BY_VAT_RETURN) : jamais de bouton', () => {
		const e = blocked('OWNED_BY_VAT_RETURN', 'OWNED_BY_VAT_RETURN');
		expect(lineAttributesOffered(input(e))).toBe(false);
		expect(lineAttributesOffered(input(e, { registration: 'unknown' }))).toBe(false);
		expect(isVatSettlementEntry(e)).toBe(true);
		expect(isVatSettlementEntry(blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE'))).toBe(false);
	});

	// Revue de code P1 (L4 a) — chaque côté du motif suffit seul (mutation : l'un des deux côtés
	// du `||` retiré).
	it('écriture de décompte : un seul des deux motifs suffit', () => {
		expect(isVatSettlementEntry(blocked('FISCAL_YEAR_CLOSED', 'OWNED_BY_VAT_RETURN', CLOS))).toBe(true);
		expect(isVatSettlementEntry(blocked('OWNED_BY_VAT_RETURN', null))).toBe(true);
	});

	// Revue de code P1 (M1) — la paire d'une comptabilisation annulée (écriture annulée, puis sa
	// contre-passation) : le serveur refuse tout attribut de TVA (rang 5 bis), ses motifs gardent
	// libellé et projets ; aucun bouton (mutation : `vatSettlementCancelledOf` non lu).
	it('paire d’une comptabilisation annulée : jamais de bouton', () => {
		const annulee = {
			...blocked('ALREADY_REVERSED', 'ALREADY_REVERSED'),
			vatSettlementCancelledOf: { vatReturnId: 7, role: 'cancelled' as const }
		};
		const inverse = {
			...blocked('IS_A_REVERSAL', 'IS_A_REVERSAL'),
			vatSettlementCancelledOf: { vatReturnId: 7, role: 'reversal' as const }
		};
		for (const e of [annulee, inverse]) {
			expect(isVatSettlementEntry(e)).toBe(true);
			expect(lineAttributesOffered(input(e))).toBe(false);
		}
		// Témoin : la même contre-passation hors d'un décompte garde le bouton (TVA ouverte).
		expect(lineAttributesOffered(input(blocked('IS_A_REVERSAL', 'IS_A_REVERSAL')))).toBe(true);
		expect(isVatSettlementEntry({ ...blocked('IS_A_REVERSAL', 'IS_A_REVERSAL'), vatSettlementCancelledOf: null })).toBe(false);
	});
});

describe('lineAttributesNeedsVatStatus — le statut de la date lu seulement quand il décide', () => {
	const base = { role: 'Admin', vatCodes: ACTIF };
	it('pièce d’une période ouverte, aucune ligne codée, un code actif : lu', () => {
		expect(lineAttributesNeedsVatStatus({ ...base, entry: blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE') })).toBe(true);
	});
	it('une ligne codée : non lu', () => {
		expect(lineAttributesNeedsVatStatus({ ...base, entry: coded(blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE')) })).toBe(false);
	});
	it('aucun code actif : non lu', () => {
		expect(lineAttributesNeedsVatStatus({ ...base, vatCodes: [], entry: blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE') })).toBe(false);
	});
	it('libellé et projet suffisent à offrir le bouton : non lu', () => {
		expect(lineAttributesNeedsVatStatus({ ...base, entry: blocked('PERIOD_LOCKED', null, VERROU) })).toBe(false);
	});
	it('écriture modifiable sans gel, ou Consultation, ou TVA refusée : non lu', () => {
		expect(lineAttributesNeedsVatStatus({ ...base, entry: entry() })).toBe(false);
		expect(lineAttributesNeedsVatStatus({ ...base, role: 'Consultation', entry: blocked('OWNED_BY_INVOICE', 'OWNED_BY_INVOICE') })).toBe(false);
		expect(lineAttributesNeedsVatStatus({ ...base, entry: blocked('FISCAL_YEAR_CLOSED', 'OWNED_BY_INVOICE', CLOS) })).toBe(false);
	});
});

describe('registrationOfStatus — le statut lu tel que showVatCodeField le lit', () => {
	it('assujettie ou année non réglée : inscrite ; non inscrite ; échec ; en attente', () => {
		const s = (subject: boolean, reason: 'not_registered' | 'year_not_set' | null) => ({
			date: '2026-01-01', subject, reason, registration: null, setting: null
		});
		expect(registrationOfStatus('ok', s(true, null))).toBe('registered');
		expect(registrationOfStatus('ok', s(false, 'year_not_set'))).toBe('registered');
		expect(registrationOfStatus('ok', s(false, 'not_registered'))).toBe('not_registered');
		expect(registrationOfStatus('error', null)).toBe('unknown');
		expect(registrationOfStatus('pending', null)).toBe('pending');
	});
});
