/**
 * Story 85-4b (AC-11, AC-17) — test de TYPE : le corps d'un contact porte **toujours** `vatNumber`
 * (`string | null`, non optionnel) — le `PUT` remplace tout, une clé omise effacerait le numéro
 * (85-4a AC-11). `npm run check` le vérifie ; vitest l'exécute pour que le fichier compte comme
 * une suite.
 */
import { describe, it, expect } from 'vitest';
import type { CreateContactRequest, UpdateContactRequest } from './contacts.types';

const ADRESSE = { street: '', building: '', postalCode: '', city: '', country: 'CH' };

describe('Corps d’un contact — `vatNumber` jamais omis (85-4b, AC-11)', () => {
	it('refuse en type un corps sans `vatNumber`', () => {
		// @ts-expect-error (a) une modification sans `vatNumber`
		const a: UpdateContactRequest = { contactType: 'Entreprise', name: 'x', isClient: true, isSupplier: false, addressStructured: ADRESSE, version: 1 };
		// @ts-expect-error (b) une création sans `vatNumber`
		const b: CreateContactRequest = { contactType: 'Entreprise', name: 'x', isClient: true, isSupplier: false, addressStructured: ADRESSE };
		const c: UpdateContactRequest = { contactType: 'Entreprise', name: 'x', isClient: true, isSupplier: false, addressStructured: ADRESSE, vatNumber: null, version: 1 };
		const d: CreateContactRequest = { contactType: 'Entreprise', name: 'x', isClient: true, isSupplier: false, addressStructured: ADRESSE, vatNumber: 'DE123456789' };
		expect([a, b, c, d]).toHaveLength(4);
	});
});
