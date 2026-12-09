/**
 * Story 99-1 (#1370) — squelette : l'API du module du conflit de version d'un contact, sans
 * sa règle. Les tests de `contact-conflict.test.ts` et de la page rougissent sur lui ; le
 * correctif le remplace.
 */

import type { CompanyFieldNormalizer } from '$lib/features/settings/company-conflict';
import type { ContactResponse } from './contacts.types';

/** Les champs comparés, dans l'ordre où le formulaire les affiche. */
export const CONTACT_CONFLICT_FIELDS = [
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
] as const;

export type ContactConflictField = (typeof CONTACT_CONFLICT_FIELDS)[number];

export interface ContactEditSource {
	contactType: string;
	name: string;
	firstName: string;
	lastName: string;
	isClient: boolean;
	isSupplier: boolean;
	email: string;
	phone: string;
	street: string;
	building: string;
	postalCode: string;
	city: string;
	country: string;
	ideNumber: string;
	clientNumber: string;
	paymentTermsDays: string;
	paymentTerms: string;
	language: string;
	salutation: string;
}

export function contactEditSourceOf(_c: ContactResponse): ContactEditSource {
	return {
		contactType: '',
		name: '',
		firstName: '',
		lastName: '',
		isClient: false,
		isSupplier: false,
		email: '',
		phone: '',
		street: '',
		building: '',
		postalCode: '',
		city: '',
		country: '',
		ideNumber: '',
		clientNumber: '',
		paymentTermsDays: '',
		paymentTerms: '',
		language: '',
		salutation: '',
	};
}

export function contactConflictValues(_s: ContactEditSource): Record<ContactConflictField, string> {
	return Object.fromEntries(CONTACT_CONFLICT_FIELDS.map((f) => [f, ''])) as Record<
		ContactConflictField,
		string
	>;
}

export const CONTACT_CONFLICT_NORMALIZERS: Partial<Record<ContactConflictField, CompanyFieldNormalizer>> = {};
