/**
 * Helpers purs pour les contacts (Story 4.1).
 *
 * - `formatIdeNumber` : `CHE109322551` → `CHE-109.322.551`
 * - `validateIdeFormat` : regex TS native `/^CHE[0-9]{9}$/` (format seulement,
 *   pas le checksum — la validation complète est au backend via CheNumber).
 * - `formatContactType` : traduction via i18n canonical.
 */

import { normalizeComposed } from '$lib/features/settings/company-conflict';
import type { ContactType } from './contacts.types';

/**
 * Convertit la forme normalisée (12 chars) en forme d'affichage avec séparateurs.
 * Retourne la chaîne telle quelle si elle ne matche pas le format attendu.
 */
export function formatIdeNumber(normalized: string | null | undefined): string {
	if (!normalized) return '';
	if (!/^CHE[0-9]{9}$/.test(normalized)) return normalized;
	const digits = normalized.slice(3);
	return `CHE-${digits.slice(0, 3)}.${digits.slice(3, 6)}.${digits.slice(6, 9)}`;
}

/**
 * Le suffixe d'un numéro TVA suisse, par langue de l'interface (le registre IDE admet les quatre :
 * `TVA`, `MWST`, `IVA`, `VAT`).
 */
const SUFFIXE_TVA: Record<string, string> = { fr: 'TVA', de: 'MWST', it: 'IVA', en: 'VAT' };

/**
 * Story 85-4b (AC-11) — **la seule** écriture d'un numéro TVA de contact (champ du contact, fiche
 * d'une facture validée) : la forme stockée suisse `CHE` + 9 chiffres s'affiche avec ses
 * séparateurs (`formatIdeNumber`) et le suffixe de la langue (« CHE-109.322.551 TVA ») ; un numéro
 * d'un autre pays s'affiche tel quel ; vide ou absent : `''`.
 */
export function formatVatNumber(stored: string | null | undefined, locale: string): string {
	if (!stored) return '';
	if (!/^CHE[0-9]{9}$/.test(stored)) return stored;
	const suffixe = SUFFIXE_TVA[locale.slice(0, 2).toLowerCase()] ?? SUFFIXE_TVA.fr;
	return `${formatIdeNumber(stored)} ${suffixe}`;
}

/**
 * Validation client-side du format normalisé uniquement (pas le checksum).
 * Accepte aussi la forme avec séparateurs pour l'UX temps réel.
 * Le backend valide le checksum définitivement via `CheNumber::new`.
 */
export function validateIdeFormat(input: string): boolean {
	const normalized = input.replace(/[\s\-.]/g, '').toUpperCase();
	return /^CHE[0-9]{9}$/.test(normalized);
}

/**
 * Normalise un input IDE vers la forme sans séparateurs avant envoi API.
 * Retourne `null` si vide après normalisation.
 */
export function normalizeIdeForApi(input: string | null | undefined): string | null {
	if (!input) return null;
	const normalized = input.replace(/[\s\-.]/g, '').toUpperCase();
	return normalized === '' ? null : normalized;
}

/**
 * Traduit un `ContactType` via une clé i18n (résolue par le composant appelant).
 * Retourne juste la clé ici — le caller applique `i18nMsg(key, fallback)`.
 */
export function contactTypeI18nKey(type: ContactType): string {
	switch (type) {
		case 'Personne':
			return 'contact-type-personne';
		case 'Entreprise':
			return 'contact-type-entreprise';
	}
}

/** La limite du nom complet d'un contact : celle de la QR-facture et du fichier de paiement. */
const CONTACT_NAME_MAX = 70;

/** Un nom de contact trop long : ce qu'il faut dire (selon le type), et sa longueur. */
export interface ContactNameTooLong {
	type: ContactType;
	count: number;
}

/**
 * #2297 — le nom complet dépasse-t-il 70 caractères ? Pour une personne, le prénom, l'espace et le
 * nom ensemble. Jugé comme le serveur (`validate_common`) : champs rognés, accents composés, points
 * de code. Un ancien nom trop long (`storedName`) passe tant qu'il ne change pas.
 *
 * Rend un verdict **sans texte** : chaque écran dit le sien.
 */
export function contactNameTooLong(
	type: ContactType,
	fields: { name: string; firstName: string; lastName: string },
	storedName?: string | null,
): ContactNameTooLong | null {
	const full =
		type === 'Personne'
			? `${normalizeComposed(fields.firstName)} ${normalizeComposed(fields.lastName)}`
			: normalizeComposed(fields.name);
	const count = [...full].length;
	if (count <= CONTACT_NAME_MAX || full === normalizeComposed(storedName ?? '')) return null;
	return { type, count };
}
