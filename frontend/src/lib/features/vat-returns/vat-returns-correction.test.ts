// Story 84-4b (AC-1, AC-8, AC-10, AC-16) — les gestes de correction d'une période (table statut ×
// rôle × genre), l'action qui suit un refus du serveur, l'écart signé écrit sur la chaîne.

import { describe, expect, it } from 'vitest';
import {
	correctionRefusalAction,
	formatSignedAmount,
	periodCorrectionActions,
	type PeriodCorrectionActions,
} from './vat-returns-correction';
import { filing } from './vat-returns.test-helper';
import type { VatReturnSummary } from './vat-returns.types';

function version(p: Partial<VatReturnSummary> = {}): VatReturnSummary {
	return {
		id: 8,
		period: 1,
		kind: 'initial',
		revision: 1,
		status: 'filed',
		computedAmountDue: '0.00',
		amountDue: null,
		filedAt: '2025-04-10T09:00:00',
		createdAt: '2025-04-09T09:00:00',
		version: 1,
		...p,
	};
}

const RIEN: PeriodCorrectionActions = {
	reopen: false,
	prepareCorrection: false,
	fileCorrection: false,
	askAdmin: false,
	reload: false,
};

describe('periodCorrectionActions — AC-1, AC-16 (table complète)', () => {
	const ROLES = ['Admin', 'Comptable', 'Consultation'] as const;

	it('période déposée, version initiale ou rectificative : Rouvrir pour l’Admin seul, phrase pour le Comptable', () => {
		for (const kind of ['initial', 'correction']) {
			const f = filing({ status: 'filed', currentReturnId: 8, revision: 1 });
			const c = version({ kind });
			expect(periodCorrectionActions(f, c, 'Admin')).toEqual({ ...RIEN, reopen: true });
			expect(periodCorrectionActions(f, c, 'Comptable')).toEqual({ ...RIEN, askAdmin: true });
			expect(periodCorrectionActions(f, c, 'Consultation')).toEqual(RIEN);
		}
	});

	it('une concordance annuelle n’offre jamais Rouvrir, quel que soit le rôle', () => {
		const f = filing({ status: 'filed', currentReturnId: 8 });
		for (const r of ROLES) expect(periodCorrectionActions(f, version({ kind: 'annual' }), r)).toEqual(RIEN);
	});

	it('période rouverte sans brouillon : Préparer pour Comptable et Admin', () => {
		const f = filing({ status: 'reopened', currentReturnId: 8 });
		const c = version({ status: 'reopened' });
		expect(periodCorrectionActions(f, c, 'Admin')).toEqual({ ...RIEN, prepareCorrection: true });
		expect(periodCorrectionActions(f, c, 'Comptable')).toEqual({ ...RIEN, prepareCorrection: true });
		expect(periodCorrectionActions(f, c, 'Consultation')).toEqual(RIEN);
	});

	it('période rouverte avec brouillon : déposer pour Comptable et Admin, pas de Préparer', () => {
		const f = filing({ status: 'reopened', currentReturnId: 8, draftId: 9 });
		const c = version({ status: 'reopened' });
		expect(periodCorrectionActions(f, c, 'Admin')).toEqual({ ...RIEN, fileCorrection: true });
		expect(periodCorrectionActions(f, c, 'Comptable')).toEqual({ ...RIEN, fileCorrection: true });
		expect(periodCorrectionActions(f, c, 'Consultation')).toEqual(RIEN);
	});

	it('aucun dépôt ou brouillon initial : aucun geste de correction', () => {
		for (const r of ROLES) {
			expect(periodCorrectionActions(filing({ status: 'none' }), null, r)).toEqual(RIEN);
			expect(periodCorrectionActions(filing({ status: 'draft', draftId: 9 }), null, r)).toEqual(RIEN);
		}
	});

	it('version courante introuvable alors que l’identifiant est donné : aucun geste, Relire', () => {
		const f = filing({ status: 'filed', currentReturnId: 8 });
		for (const r of ROLES) expect(periodCorrectionActions(f, null, r)).toEqual({ ...RIEN, reload: true });
	});

	it('statut inconnu (bundle périmé) : rien', () => {
		expect(periodCorrectionActions(filing({ status: 'archived', currentReturnId: 8 }), version(), 'Admin')).toEqual(RIEN);
	});
});

describe('correctionRefusalAction — AC-10', () => {
	const e = (status: number, code: string, details?: Record<string, unknown>) => ({ status, code, message: 'm', details });

	it('les quatre raisons de VAT_RETURN_NOT_REOPENABLE', () => {
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_NOT_REOPENABLE', { reason: 'superseded' }))).toEqual({
			kind: 'open-current',
		});
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_NOT_REOPENABLE', { reason: 'already_reopened' }))).toEqual({
			kind: 'reload',
			closeDialog: true,
		});
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_NOT_REOPENABLE', { reason: 'not_filed' }))).toEqual({
			kind: 'reload',
			closeDialog: false,
		});
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_NOT_REOPENABLE', { reason: 'annual_not_correctable' }))).toBeNull();
	});

	it('raison absente du tableau : aucune action, jamais d’exception', () => {
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_NOT_REOPENABLE', { reason: 'annual_reconciliation_filed' }))).toBeNull();
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_NOT_REOPENABLE'))).toBeNull();
	});

	it('brouillon existant : « Voir le brouillon » avec son identifiant', () => {
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_DRAFT_EXISTS', { existingId: 42 }))).toEqual({
			kind: 'show-draft',
			draftId: 42,
		});
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_DRAFT_EXISTS'))).toEqual({ kind: 'reload', closeDialog: true });
	});

	it('rectificatif non permis, dépôt concurrent : relecture', () => {
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_NOT_CORRECTABLE', { reason: 'not_reopened' }))).toEqual({
			kind: 'reload',
			closeDialog: true,
		});
		expect(correctionRefusalAction(e(409, 'VAT_RETURN_ALREADY_FILED', { existingId: 9, status: 'filed', revision: 2 }))).toEqual({
			kind: 'reload',
			closeDialog: true,
		});
	});

	it('conflit de version, rôle retiré, introuvable', () => {
		expect(correctionRefusalAction(e(409, 'OPTIMISTIC_LOCK_CONFLICT'))).toEqual({ kind: 'conflict' });
		expect(correctionRefusalAction(e(403, 'FORBIDDEN'))).toEqual({ kind: 'reload-user' });
		expect(correctionRefusalAction(e(404, 'VAT_RETURN_NOT_FOUND', { vatReturnId: 8 }))).toEqual({ kind: 'not-found' });
	});

	it('une erreur qui n’est pas de l’API, ou un autre code : rien', () => {
		expect(correctionRefusalAction(new Error('x'))).toBeNull();
		expect(correctionRefusalAction(null)).toBeNull();
		expect(correctionRefusalAction(e(500, 'INTERNAL_ERROR'))).toBeNull();
	});
});

describe('formatSignedAmount — AC-8', () => {
	it('positif : « + » explicite ; négatif : « − » du formateur ; nul : sans signe', () => {
		expect(formatSignedAmount('12.50')).toBe('+12.50');
		expect(formatSignedAmount('-12.50')).toBe('-12.50');
		expect(formatSignedAmount('0.00')).toBe('0.00');
		expect(formatSignedAmount('-0.00')).toBe('0.00');
		expect(formatSignedAmount('1250.00')).toBe('+1’250.00');
	});

	it('sans passer par Number : aucune perte au-delà de quinze chiffres', () => {
		expect(formatSignedAmount('12345678901234567.89')).toBe('+12’345’678’901’234’567.89');
		expect(formatSignedAmount('-12345678901234567.89')).toBe('-12’345’678’901’234’567.89');
	});
});
