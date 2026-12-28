/**
 * Story 99-1 (#1370) — les valeurs d'un contact sous la forme que compare la règle du conflit
 * de version de la 34-6 (`companyEditConflict`, `features/settings/company-conflict.ts`), sur le
 * modèle de `bank-account-conflict.ts` (73-1a).
 *
 * Cette règle compare des chaînes. {@link contactConflictValues} range chaque champ sous une
 * **forme canonique de chaîne** (`'true'`/`'false'` pour les cases, `null` → `''`), pour `base`,
 * `stored` et `input` à l'identique. L'affichage ne passe jamais par cette forme : l'écran rend
 * « oui »/« non », le libellé de la civilité, l'IDE avec ses points, le délai en « N jours ».
 *
 * **Valeurs vides de la source.** Le formulaire force ce qu'une entreprise ou une personne ne
 * porte pas (`submitForm`) : la raison sociale d'une personne, le prénom, le nom et la civilité
 * d'une entreprise valent `''` côté source comme côté saisie, sans quoi chaque conflit en
 * ferait un faux.
 *
 * **Conditions de paiement : un seul champ comparé, `paymentCondition`.** Le délai et le texte
 * sont couplés (le texte part `null` dès qu'un délai est renseigné) : `days:<délai>` si le délai
 * est renseigné, sinon `text:<texte rogné>`, sinon `''`. Le délai se compare comme un nombre.
 *
 * Les comparaisons portent sur ce que le serveur range : `trim()`, vide ⇔ `null` (règle par défaut
 * de `normalizeCompanyValue`), pays comme `normalizeCountry`, IDE comme `normalizeIde`, numéro
 * TVA comme {@link normalizeVatNumber} (Story 85-11, AC-15).
 */

import {
	ADDRESS_NORMALIZERS,
	IDE_NORMALIZERS,
	normalizeCompanyValue,
	normalizeComposed,
	type CompanyFieldNormalizer,
	type CompanyFieldValue,
} from '$lib/features/settings/company-conflict';
import type { ContactLanguage, ContactResponse, ContactType, Salutation } from './contacts.types';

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
	'vatNumber',
	'clientNumber',
	'paymentCondition',
	'language',
	'salutation',
] as const;

/** Un champ comparé d'un contact. */
export type ContactConflictField = (typeof CONTACT_CONFLICT_FIELDS)[number];

/**
 * Ce qu'un contact porte, du point de vue du formulaire de modification : la source commune de
 * la copie `base`, du contact relu et de la saisie. Chaque texte absent vaut `''`.
 */
export interface ContactEditSource {
	contactType: ContactType;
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
	/** Forme normalisée du serveur (`CHE109322551`) ou saisie du formulaire ; l'affichage la formate. */
	ideNumber: string;
	/**
	 * Story 85-11 (AC-15) — le numéro TVA du contact (85-4b) : forme rangée du serveur
	 * (`CHE109322551`, ou un numéro étranger tel qu'il est rangé) ou saisie du formulaire.
	 */
	vatNumber: string;
	clientNumber: string;
	/** Délai en jours, `''` si non renseigné. */
	paymentTermsDays: string;
	/** Texte libre des conditions, `''` si non renseigné. */
	paymentTerms: string;
	language: ContactLanguage | '';
	/** `''` pour une entreprise : la civilité ne s'applique qu'aux personnes. */
	salutation: Salutation | '';
}

/** Les champs du formulaire de modification d'un contact enregistré, tels que le serveur les porte. */
export function contactEditSourceOf(c: ContactResponse): ContactEditSource {
	const personne = c.contactType === 'Personne';
	return {
		contactType: c.contactType,
		name: personne ? '' : c.name,
		firstName: personne ? (c.firstName ?? '') : '',
		lastName: personne ? (c.lastName ?? '') : '',
		isClient: c.isClient,
		isSupplier: c.isSupplier,
		email: c.email ?? '',
		phone: c.phone ?? '',
		street: c.addressStructured?.street ?? '',
		building: c.addressStructured?.building ?? '',
		postalCode: c.addressStructured?.postalCode ?? '',
		city: c.addressStructured?.city ?? '',
		country: c.addressStructured?.country || 'CH',
		ideNumber: c.ideNumber ?? '',
		vatNumber: c.vatNumber ?? '',
		clientNumber: c.clientNumber ?? '',
		paymentTermsDays: c.defaultPaymentTermsDays != null ? String(c.defaultPaymentTermsDays) : '',
		paymentTerms: c.defaultPaymentTerms ?? '',
		language: c.language ?? '',
		salutation: personne ? c.salutation : '',
	};
}

/** Les conditions de paiement sous une forme unique : `days:<délai>`, `text:<texte>` ou `''`. */
export function paymentConditionOf(source: Pick<ContactEditSource, 'paymentTermsDays' | 'paymentTerms'>): string {
	const days = source.paymentTermsDays.trim();
	if (days !== '') return `days:${days}`;
	const text = source.paymentTerms.trim();
	return text !== '' ? `text:${text}` : '';
}

/** Les valeurs d'un contact, une chaîne par champ comparé (forme canonique, voir l'en-tête). */
export function contactConflictValues(source: ContactEditSource): Record<ContactConflictField, string> {
	return {
		contactType: source.contactType,
		name: source.name,
		firstName: source.firstName,
		lastName: source.lastName,
		isClient: source.isClient ? 'true' : 'false',
		isSupplier: source.isSupplier ? 'true' : 'false',
		email: source.email,
		phone: source.phone,
		street: source.street,
		building: source.building,
		postalCode: source.postalCode,
		city: source.city,
		country: source.country,
		ideNumber: source.ideNumber,
		vatNumber: source.vatNumber,
		clientNumber: source.clientNumber,
		paymentCondition: paymentConditionOf(source),
		language: source.language,
		salutation: source.salutation,
	};
}

/** Un délai se compare comme un nombre (« 030 » = « 30 ») ; un texte comme `trim()`. */
function normalizePaymentCondition(value: CompanyFieldValue): string {
	const v = normalizeCompanyValue(value);
	if (!v.startsWith('days:')) return v;
	const days = v.slice('days:'.length).trim();
	return days !== '' && /^\d+$/.test(days) ? `days:${Number(days)}` : v;
}

/**
 * Story 85-11 (AC-15, C-11-10) — un numéro TVA de contact sous la forme que le serveur range
 * (`normaliser_numero_tva_contact`, `vat_settings.rs`) : vide ⇔ `null`, espaces, points et tirets
 * retirés, majuscules ; pour un numéro `CHE…`, le suffixe `TVA`/`MWST`/`IVA`/`VAT` retiré. Le
 * **nettoyage seul** : la forme et la clé de contrôle restent au serveur, qui valide.
 */
export function normalizeVatNumber(value: CompanyFieldValue): string {
	const brut = normalizeCompanyValue(value);
	if (brut === '') return '';
	const range = brut.replace(/[\s.\-]/g, '').toUpperCase();
	if (!range.startsWith('CHE')) return range;
	for (const suffixe of ['MWST', 'TVA', 'IVA', 'VAT']) {
		if (range.endsWith(suffixe)) return range.slice(0, -suffixe.length);
	}
	return range;
}

/**
 * Les normalisations propres au contact : les noms et l'adresse composés en NFC, le pays, l'IDE,
 * le numéro TVA et les conditions de paiement.
 */
export const CONTACT_CONFLICT_NORMALIZERS: Partial<Record<ContactConflictField, CompanyFieldNormalizer>> = {
	name: normalizeComposed,
	firstName: normalizeComposed,
	lastName: normalizeComposed,
	...ADDRESS_NORMALIZERS,
	ideNumber: IDE_NORMALIZERS.ideNumber,
	vatNumber: normalizeVatNumber,
	paymentCondition: normalizePaymentCondition,
};
