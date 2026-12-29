// Story 32-1b (#711 E-7, AC-b2) — le prédicat d'issue inconnue, extrait
// d'`AdminRestorePanel.svelte` et partagé avec « Sauvegarder maintenant ».
import { describe, it, expect } from 'vitest';
import {
	isSettlementOutcomeUnknown,
	isUnknownOutcome,
	isUnknownOutcomeOrUnreadable,
} from './unknown-outcome';

// Revue P2 de la 33-6 (P2-2) : un règlement n'est pas idempotent, et un 5xx peut
// tomber à l'instant du commit.
describe('isSettlementOutcomeUnknown', () => {
	for (const err of [
		{ code: 'TIMEOUT', status: 0, message: 'délai' },
		{ code: 'NETWORK_ERROR', status: 0, message: 'coupé' },
		{ code: 'INTERNAL_ERROR', status: 500, message: 'Erreur interne' },
		{ code: 'UNKNOWN_ERROR', status: 502, message: 'Bad Gateway' },
		{ code: 'SERVICE_UNAVAILABLE', status: 503, message: 'Base injoignable' },
		{ code: 'UNKNOWN_ERROR', status: 504, message: 'Gateway Timeout' },
		new TypeError('réponse illisible'),
		undefined,
	]) {
		it(`vrai : ${JSON.stringify(err) ?? String(err)}`, () => {
			expect(isSettlementOutcomeUnknown(err)).toBe(true);
		});
	}

	for (const err of [
		{ code: 'VALIDATION_ERROR', status: 400, message: 'Trop-perçu' },
		{ code: 'FORBIDDEN', status: 403, message: 'Accès refusé' },
		{ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'Conflit' },
		{ code: 'X', status: 499, message: 'borne' },
		// Story 120-5b (#2288) : la requête a reçu un 401, rien n'a été exécuté.
		{ code: 'SESSION_RENEWAL_TIMEOUT', status: 0, message: 'délai' },
	]) {
		it(`faux, un refus certain : ${err.code} ${err.status}`, () => {
			expect(isSettlementOutcomeUnknown(err)).toBe(false);
		});
	}
});

describe('isUnknownOutcome', () => {
	for (const err of [
		{ code: 'TIMEOUT', status: 0, message: 'délai' },
		{ code: 'NETWORK_ERROR', status: 0, message: 'coupé' },
		{ code: 'UNKNOWN_ERROR', status: 502, message: 'Bad Gateway' },
		{ code: 'UNKNOWN_ERROR', status: 504, message: 'Gateway Timeout' },
	]) {
		it(`vrai : ${err.code} ${err.status}`, () => {
			expect(isUnknownOutcome(err)).toBe(true);
		});
	}

	for (const err of [
		{ code: 'INTERNAL_ERROR', status: 500, message: 'Erreur interne' },
		{ code: 'SERVICE_UNAVAILABLE', status: 503, message: 'Base injoignable' },
		{ code: 'FORBIDDEN', status: 403, message: 'Accès refusé' },
		{ code: 'BACKUP_IN_PROGRESS', status: 409, message: 'déjà en cours' },
		{ code: 'SESSION_RENEWAL_TIMEOUT', status: 0, message: 'délai' },
	]) {
		it(`faux : ${err.code} ${err.status}`, () => {
			expect(isUnknownOutcome(err)).toBe(false);
		});
	}

	it('faux pour ce qui n’est pas une ApiError', () => {
		expect(isUnknownOutcome(new TypeError('x'))).toBe(false);
		expect(isUnknownOutcome(undefined)).toBe(false);
		expect(isUnknownOutcome({ status: 504 })).toBe(false);
	});
});

// Story 120-7b (#2294) — la condition que trois écrans recopiaient (rappels, envois MCP, sauvegarde).
describe('isUnknownOutcomeOrUnreadable', () => {
	it.each([
		['une exception quelconque', new TypeError('réponse illisible')],
		['aucune erreur portée', undefined],
		['un objet sans code', { status: 409 }],
		['un délai dépassé', { code: 'TIMEOUT', status: 0, message: 'délai' }],
		['une connexion coupée', { code: 'NETWORK_ERROR', status: 0, message: 'coupé' }],
		['une passerelle', { code: 'UNKNOWN_ERROR', status: 504, message: 'Gateway Timeout' }],
	])('vrai : %s', (_quoi, err) => {
		expect(isUnknownOutcomeOrUnreadable(err)).toBe(true);
	});

	// MUTATION : `isSettlementOutcomeUnknown` à la place (tout 5xx deviendrait une issue inconnue).
	it.each([
		['un refus', { code: 'VALIDATION_ERROR', status: 400, message: 'non' }],
		['un conflit', { code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'conflit' }],
		['une erreur interne', { code: 'INTERNAL_ERROR', status: 500, message: 'interne' }],
		['une indisponibilité', { code: 'SERVICE_UNAVAILABLE', status: 503, message: 'base' }],
	])('faux : %s, une réponse de Kesh', (_quoi, err) => {
		expect(isUnknownOutcomeOrUnreadable(err)).toBe(false);
	});
});
