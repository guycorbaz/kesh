// Story 81-5b (AC-1, C-5-27) — le tableau de vérité du prédicat partagé.

import { describe, it, expect } from 'vitest';
import { registrationAt, showVatCodeField, type VatRegistrationState } from './vat-code-visibility';

const REGISTRATIONS: VatRegistrationState[] = ['registered', 'not_registered', 'unknown', 'pending'];

describe('showVatCodeField', () => {
	it.each(REGISTRATIONS)('code porté : affiché quelle que soit l’inscription (%s), code actif ou non', (registration) => {
		expect(showVatCodeField({ carriesCode: true, hasActiveCode: true, registration })).toBe(true);
		expect(showVatCodeField({ carriesCode: true, hasActiveCode: false, registration })).toBe(true);
	});

	it.each([
		['registered', true],
		['unknown', true],
		['not_registered', false],
		['pending', false],
	] as const)('sans code porté, avec un code actif, inscription %s → %s', (registration, attendu) => {
		expect(showVatCodeField({ carriesCode: false, hasActiveCode: true, registration })).toBe(attendu);
	});

	it.each(REGISTRATIONS)('sans code porté ni code actif : masqué (%s)', (registration) => {
		expect(showVatCodeField({ carriesCode: false, hasActiveCode: false, registration })).toBe(false);
	});
});

// Story 82-5b (AC-2, C-82-5-38) — l'inscription d'une date, tirée des inscriptions lues une fois
// (`GET /vat-settings`), par le prédicat de couverture du serveur (`status_at_on`).
describe('registrationAt', () => {
	const fermee = { registeredFrom: '2024-01-01', registeredTo: '2024-12-31' };
	const ouverte = { registeredFrom: '2026-03-01', registeredTo: null };

	it('bornes d’une inscription fermée : premier et dernier jour inscrits, la veille et le lendemain non', () => {
		expect(registrationAt([fermee], '2024-01-01')).toBe('registered');
		expect(registrationAt([fermee], '2024-12-31')).toBe('registered');
		expect(registrationAt([fermee], '2023-12-31')).toBe('not_registered');
		expect(registrationAt([fermee], '2025-01-01')).toBe('not_registered');
	});

	it('inscription ouverte : inscrite dès son premier jour, sans fin', () => {
		expect(registrationAt([ouverte], '2026-02-28')).toBe('not_registered');
		expect(registrationAt([ouverte], '2026-03-01')).toBe('registered');
		expect(registrationAt([ouverte], '2099-12-31')).toBe('registered');
	});

	it('deux inscriptions : le trou entre elles n’est pas couvert', () => {
		expect(registrationAt([fermee, ouverte], '2024-06-30')).toBe('registered');
		expect(registrationAt([fermee, ouverte], '2025-06-30')).toBe('not_registered');
		expect(registrationAt([fermee, ouverte], '2026-06-30')).toBe('registered');
	});

	it('aucune inscription : non inscrite ; lecture en échec : inconnue ; en vol : en attente', () => {
		expect(registrationAt([], '2026-01-01')).toBe('not_registered');
		expect(registrationAt('unknown', '2026-01-01')).toBe('unknown');
		expect(registrationAt('pending', '2026-01-01')).toBe('pending');
	});
});
