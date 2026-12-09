// Story 99-1 (#1370) — la règle du conflit de version d'un contact : champs, formes canoniques,
// normalisations. Tests purs ; le comportement de l'écran est dans `contacts-conflict-page.test.ts`.

import { describe, it, expect } from 'vitest';
import { companyEditConflict } from '$lib/features/settings/company-conflict';
import {
	CONTACT_CONFLICT_FIELDS,
	CONTACT_CONFLICT_NORMALIZERS,
	contactConflictValues,
	contactEditSourceOf,
} from './contact-conflict';
import type { ContactResponse } from './contacts.types';

function contact(partial: Partial<ContactResponse> = {}): ContactResponse {
	return {
		id: 1,
		companyId: 1,
		contactType: 'Entreprise',
		name: 'Boulangerie des Tilleuls',
		firstName: null,
		lastName: null,
		isClient: true,
		isSupplier: false,
		address: null,
		addressStructured: { street: 'Grand-Rue', building: '3', postalCode: '1003', city: 'Lausanne', country: 'CH' },
		addressCountryKnown: true,
		email: null,
		phone: null,
		ideNumber: null,
		clientNumber: null,
		defaultPaymentTerms: null,
		defaultPaymentTermsDays: null,
		defaultPaymentTermsLabel: null,
		language: null,
		salutation: 'Neutre',
		active: true,
		version: 1,
		createdAt: '',
		updatedAt: '',
		...partial,
	};
}

const values = (c: ContactResponse) => contactConflictValues(contactEditSourceOf(c));

describe('les champs comparés', () => {
	it('sont ceux du formulaire, dans son ordre', () => {
		expect([...CONTACT_CONFLICT_FIELDS]).toEqual([
			'contactType',
			'name',
			'firstName',
			'lastName',
			'isClient',
			'isSupplier',
			'email',
			'phone',
			'street',
			'building',
			'postalCode',
			'city',
			'country',
			'ideNumber',
			'clientNumber',
			'paymentCondition',
			'language',
			'salutation',
		]);
	});
});

describe('la forme canonique des valeurs', () => {
	it('range une entreprise : prénom, nom et civilité valent la chaîne vide (le payload les force)', () => {
		const v = values(contact({ firstName: 'Zoé', lastName: 'Blanc', salutation: 'Madame' }));
		expect(v.contactType).toBe('Entreprise');
		expect(v.name).toBe('Boulangerie des Tilleuls');
		expect(v.firstName).toBe('');
		expect(v.lastName).toBe('');
		expect(v.salutation).toBe('');
	});

	it('range une personne : la raison sociale vaut la chaîne vide, la civilité est celle du contact', () => {
		const v = values(
			contact({ contactType: 'Personne', name: 'Zoé Blanc', firstName: 'Zoé', lastName: 'Blanc', salutation: 'Madame' }),
		);
		expect(v.name).toBe('');
		expect(v.firstName).toBe('Zoé');
		expect(v.lastName).toBe('Blanc');
		expect(v.salutation).toBe('Madame');
	});

	it('range les booléens en `true`/`false`, l’absence en chaîne vide, le pays absent en CH', () => {
		const v = values(
			contact({
				isClient: false,
				isSupplier: true,
				addressStructured: { street: '', building: '', postalCode: '', city: '', country: '' },
			}),
		);
		expect(v.isClient).toBe('false');
		expect(v.isSupplier).toBe('true');
		expect(v.email).toBe('');
		expect(v.country).toBe('CH');
		expect(v.language).toBe('');
	});

	it('range l’adresse, l’IDE, le numéro de client et la langue tels que le contact les porte', () => {
		const v = values(
			contact({ ideNumber: 'CHE109322551', clientNumber: 'CLI-1', language: 'DE', email: 'a@b.ch', phone: '021 555' }),
		);
		expect([v.street, v.building, v.postalCode, v.city]).toEqual(['Grand-Rue', '3', '1003', 'Lausanne']);
		expect(v.ideNumber).toBe('CHE109322551');
		expect(v.clientNumber).toBe('CLI-1');
		expect(v.language).toBe('DE');
		expect([v.email, v.phone]).toEqual(['a@b.ch', '021 555']);
	});

	it('le délai et le texte des conditions ne font qu’un champ : le délai prime, sinon le texte, sinon vide', () => {
		expect(values(contact({ defaultPaymentTermsDays: 30 })).paymentCondition).toBe('days:30');
		expect(values(contact({ defaultPaymentTerms: '  30 jours net ' })).paymentCondition).toBe('text:30 jours net');
		expect(values(contact({ defaultPaymentTermsDays: 10, defaultPaymentTerms: 'texte' })).paymentCondition).toBe('days:10');
		expect(values(contact()).paymentCondition).toBe('');
	});
});

describe('les normalisations', () => {
	const n = CONTACT_CONFLICT_NORMALIZERS;

	it('« 030 » et « 30 » jours sont le même délai, un délai et un texte ne le sont jamais', () => {
		expect(n.paymentCondition?.('days:030')).toBe(n.paymentCondition?.('days:30'));
		expect(n.paymentCondition?.('days:30')).not.toBe(n.paymentCondition?.('text:30'));
	});

	it('l’IDE se compare sans séparateurs, en majuscules', () => {
		expect(n.ideNumber?.('CHE-109.322.551')).toBe(n.ideNumber?.('CHE109322551'));
		expect(n.ideNumber?.('che-109.322.551')).toBe('CHE109322551');
	});

	it('le pays se compare comme le serveur : majuscules, vide = CH', () => {
		expect(n.country?.('ch')).toBe('CH');
		expect(n.country?.('')).toBe('CH');
		expect(n.country?.('fr')).toBe('FR');
	});
});

describe('la règle de la 34-6 appliquée à un contact', () => {
	const jug = (base: ContactResponse, stored: ContactResponse, input: ContactResponse) =>
		companyEditConflict(values(base), values(stored), values(input), CONTACT_CONFLICT_FIELDS, CONTACT_CONFLICT_NORMALIZERS);

	it('aucun faux conflit sur les valeurs vides de la source (personne comme entreprise)', () => {
		const ent = contact();
		expect(jug(ent, ent, ent)).toMatchObject({ kind: 'unchanged', changed: [], merged: [] });
		const pers = contact({ contactType: 'Personne', name: 'Zoé Blanc', firstName: 'Zoé', lastName: 'Blanc' });
		expect(jug(pers, pers, pers)).toMatchObject({ kind: 'unchanged', changed: [], merged: [] });
	});

	it('un champ touché des deux côtés est en conflit, un champ non touché mais changé ailleurs est repris', () => {
		const base = contact();
		const stored = contact({ phone: '021 111', email: 'autre@x.ch' });
		const input = contact({ phone: '021 222' });
		expect(jug(base, stored, input)).toMatchObject({ kind: 'changed', changed: ['phone'], merged: ['email'] });
	});

	it('l’IDE saisi avec ses points ne fait pas de conflit avec le même IDE enregistré', () => {
		const base = contact({ ideNumber: null });
		const stored = contact({ ideNumber: 'CHE109322551' });
		const input = { ...contact(), ideNumber: 'CHE-109.322.551' };
		expect(jug(base, stored, input).kind).toBe('already-saved');
	});
});
