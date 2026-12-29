import { describe, expect, it } from 'vitest';
import {
	contactTypeI18nKey,
	formatIdeNumber,
	formatVatNumber,
	normalizeIdeForApi,
	validateIdeFormat,
	contactNameTooLong,
} from './contact-helpers';

// Story 85-4b (AC-11) — la seule écriture d'un numéro TVA de contact.
describe('formatVatNumber', () => {
	it('numéro suisse : séparateurs de l’IDE et suffixe de la langue', () => {
		expect(formatVatNumber('CHE109322551', 'fr-CH')).toBe('CHE-109.322.551 TVA');
		expect(formatVatNumber('CHE109322551', 'de-CH')).toBe('CHE-109.322.551 MWST');
		expect(formatVatNumber('CHE109322551', 'it-CH')).toBe('CHE-109.322.551 IVA');
		expect(formatVatNumber('CHE109322551', 'en-CH')).toBe('CHE-109.322.551 VAT');
	});

	it('numéro d’un autre pays : tel quel ; vide ou absent : rien', () => {
		expect(formatVatNumber('DE123456789', 'fr-CH')).toBe('DE123456789');
		expect(formatVatNumber(null, 'fr-CH')).toBe('');
		expect(formatVatNumber(undefined, 'fr-CH')).toBe('');
		expect(formatVatNumber('', 'fr-CH')).toBe('');
	});
});

describe('formatIdeNumber', () => {
	it('formate une forme normalisée standard', () => {
		expect(formatIdeNumber('CHE109322551')).toBe('CHE-109.322.551');
	});

	it('retourne une chaîne vide pour null/undefined/vide', () => {
		expect(formatIdeNumber(null)).toBe('');
		expect(formatIdeNumber(undefined)).toBe('');
		expect(formatIdeNumber('')).toBe('');
	});

	it('retourne la chaîne telle quelle si format invalide', () => {
		// Ne casse pas sur des inputs inattendus (défensif).
		expect(formatIdeNumber('not-an-ide')).toBe('not-an-ide');
		expect(formatIdeNumber('CHE12345')).toBe('CHE12345');
	});
});

describe('validateIdeFormat', () => {
	it('accepte la forme normalisée', () => {
		expect(validateIdeFormat('CHE109322551')).toBe(true);
	});

	it('accepte la forme avec séparateurs', () => {
		expect(validateIdeFormat('CHE-109.322.551')).toBe(true);
	});

	it('accepte les minuscules (normalisées en majuscules avant check)', () => {
		expect(validateIdeFormat('che-109.322.551')).toBe(true);
	});

	it('rejette format trop court', () => {
		expect(validateIdeFormat('CHE12345')).toBe(false);
	});

	it('rejette format sans CHE', () => {
		expect(validateIdeFormat('123456789')).toBe(false);
	});

	it('rejette chaîne vide', () => {
		expect(validateIdeFormat('')).toBe(false);
	});

	it('rejette chiffres invalides', () => {
		expect(validateIdeFormat('CHEABCDEFGHI')).toBe(false);
	});
});

describe('normalizeIdeForApi', () => {
	it('retire séparateurs et met en majuscules', () => {
		expect(normalizeIdeForApi('che-109.322.551')).toBe('CHE109322551');
	});

	it('retourne null pour input vide', () => {
		expect(normalizeIdeForApi('')).toBe(null);
		expect(normalizeIdeForApi(null)).toBe(null);
		expect(normalizeIdeForApi(undefined)).toBe(null);
	});

	it('préserve une forme déjà normalisée', () => {
		expect(normalizeIdeForApi('CHE109322551')).toBe('CHE109322551');
	});
});

describe('contactTypeI18nKey', () => {
	it('retourne la clé i18n pour chaque variant', () => {
		expect(contactTypeI18nKey('Personne')).toBe('contact-type-personne');
		expect(contactTypeI18nKey('Entreprise')).toBe('contact-type-entreprise');
	});
});

// #2297 — la limite de la QR-facture et de la banque, jugée comme le serveur la juge.
describe('contactNameTooLong', () => {
	const entreprise = (name: string, enregistre?: string | null) =>
		contactNameTooLong('Entreprise', { name, firstName: '', lastName: '' }, enregistre);
	const personne = (firstName: string, lastName: string, enregistre?: string | null) =>
		contactNameTooLong('Personne', { name: '', firstName, lastName }, enregistre);

	it('entreprise : 70 passent, 71 sont refusés avec leur nombre', () => {
		expect(entreprise('x'.repeat(70))).toBeNull();
		expect(entreprise('x'.repeat(71))).toEqual({ type: 'Entreprise', count: 71 });
	});

	it('personne : prénom, espace et nom comptent ensemble', () => {
		expect(personne('P'.repeat(34), 'N'.repeat(35))).toBeNull();
		expect(personne('P'.repeat(35), 'N'.repeat(35))).toEqual({ type: 'Personne', count: 71 });
	});

	it('personne : les blancs de bord de chaque champ ne comptent pas', () => {
		expect(personne(' ' + 'P'.repeat(34) + '  ', ' ' + 'N'.repeat(35))).toBeNull();
	});

	it('compte les points de code, accents composés', () => {
		expect(entreprise('e\u0301'.repeat(70))).toBeNull();
		expect(entreprise('𝔸'.repeat(70))).toBeNull();
		expect(entreprise('𝔸'.repeat(71))?.count).toBe(71);
	});

	it('un ancien nom inchangé passe, même en accents décomposés ; changé, il est refusé', () => {
		const ancien = 'e\u0301'.repeat(80);
		expect(entreprise(ancien, ancien)).toBeNull();
		expect(entreprise('é'.repeat(80), ancien)).toBeNull();
		expect(entreprise('é'.repeat(79), ancien)?.count).toBe(79);
		expect(personne('P'.repeat(70), 'N'.repeat(70), `${'P'.repeat(70)} ${'N'.repeat(70)}`)).toBeNull();
	});

	it('ne juge que les champs du type affiché', () => {
		expect(
			contactNameTooLong('Personne', { name: 'x'.repeat(80), firstName: 'Jean', lastName: 'Dupont' }),
		).toBeNull();
	});
});
