// Story 99-1 (#1370) — la règle du conflit de version d'un contact : champs, formes canoniques,
// normalisations. Tests purs ; le comportement de l'écran est dans `contacts-conflict-page.test.ts`.

import { describe, it, expect } from 'vitest';
import { companyEditConflict } from '$lib/features/settings/company-conflict';
import {
	CONTACT_CONFLICT_FIELDS,
	CONTACT_CONFLICT_NORMALIZERS,
	contactConflictValues,
	contactEditSourceOf,
	normalizeVatNumber,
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
			'vatNumber',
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

// Le serveur range en NFC les noms et l'adresse d'un contact (#1358, #1411).
describe('les accents composés du serveur (NFC)', () => {
	const COMPOSES = ['name', 'firstName', 'lastName', 'street', 'building', 'postalCode', 'city'] as const;

	it('saisie décomposée, relu composé → already-saved, pour chaque champ composé', () => {
		const base = values(contact());
		for (const champ of COMPOSES) {
			const stored = { ...base, [champ]: 'Genève' };
			const input = { ...base, [champ]: 'Genève'.normalize('NFD') };
			const r = companyEditConflict(base, stored, input, [champ], CONTACT_CONFLICT_NORMALIZERS);
			expect(r.kind, champ).toBe('already-saved');
		}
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

// Story 85-11 (AC-15, #1370) — le numéro TVA de 85-4b entre dans la règle : changé ailleurs, il
// est signalé et repris ; changé des deux côtés, il fait un conflit ; il se compare comme le
// serveur le range (`normaliser_numero_tva_contact`).
describe('le numéro TVA dans la règle de la 34-6', () => {
	const jug = (base: ContactResponse, stored: ContactResponse, input: ContactResponse) =>
		companyEditConflict(values(base), values(stored), values(input), CONTACT_CONFLICT_FIELDS, CONTACT_CONFLICT_NORMALIZERS);

	it('suit l’IDE dans la liste des champs, à sa place d’affichage', () => {
		const champs = [...CONTACT_CONFLICT_FIELDS];
		expect(champs.indexOf('vatNumber')).toBe(champs.indexOf('ideNumber') + 1);
	});

	it('changé ailleurs seulement : repris et signalé, rien d’écrasé', () => {
		const r = jug(contact({ vatNumber: null }), contact({ vatNumber: 'DE123456789' }), contact({ vatNumber: null }));
		expect(r.merged).toEqual(['vatNumber']);
		expect(r.changed).toEqual([]);
		expect(r.input.vatNumber).toBe('DE123456789');
	});

	it('changé des deux côtés autrement : la saisie n’écrase pas en silence', () => {
		const r = jug(contact({ vatNumber: null }), contact({ vatNumber: 'DE111111111' }), contact({ vatNumber: 'DE222222222' }));
		expect(r.changed).toEqual(['vatNumber']);
		expect(r.kind).toBe('changed');
	});

	it('un numéro suisse saisi avec ses séparateurs et son suffixe égale le numéro rangé', () => {
		for (const saisie of ['CHE-123.456.789 TVA', 'CHE-123.456.789 MWST', 'CHE 123 456 789 VAT']) {
			const r = jug(contact({ vatNumber: 'CHE123456789' }), contact({ vatNumber: 'CHE123456789' }), contact({ vatNumber: saisie }));
			expect(r.merged, saisie).toEqual([]);
			expect(r.changed, saisie).toEqual([]);
		}
	});

	it('un numéro étranger se range comme le serveur : majuscules, sans espaces, points ni tirets', () => {
		const r = jug(contact({ vatNumber: 'DE123456789' }), contact({ vatNumber: 'DE123456789' }), contact({ vatNumber: 'de 123.456-789' }));
		expect(r.merged).toEqual([]);
		expect(r.changed).toEqual([]);
	});

	it('inchangé partout : rien', () => {
		const c = contact({ vatNumber: 'DE123456789' });
		expect(jug(c, c, c)).toMatchObject({ kind: 'unchanged', changed: [], merged: [] });
	});

	it('normalizeVatNumber : vide ⇔ null, suffixe retiré des seuls numéros CHE', () => {
		expect(normalizeVatNumber(null)).toBe('');
		expect(normalizeVatNumber('  ')).toBe('');
		expect(normalizeVatNumber('che-109.322.551 mwst')).toBe('CHE109322551');
		expect(normalizeVatNumber('ATU12345VAT')).toBe('ATU12345VAT');
	});
});
