// @vitest-environment node
/**
 * Story 58-4 (#324, #1491 ; D6, D6-bis, D8) — les textes du bouton qui comptabilise une écriture.
 *
 * - le bouton de **création** (`journal-entry-form-submit`) ne retombe plus sur le mot des
 *   boutons d'enregistrement ordinaires (`common-save`) en de/it/en ;
 * - celui de la **modification** (`journal-entries-form-submit-edit`) garde « enregistrer » :
 *   « Buchen » serait faux sur une modification ;
 * - les quatre clés dont le fr dit « Passer l'écriture(s) » portent la même traduction que le
 *   bouton de création, une par langue (D6-bis) ;
 * - le libellé d'audit du doublon confirmé (D8).
 *
 * Que le composant demande la bonne clé selon le mode est l'affaire de
 * `JournalEntryForm.submit-label.test.ts`.
 */
import { describe, it, expect } from 'vitest';
import { catalogueDe } from '$lib/shared/i18n-repli-catalogue';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const CIBLES = ['de-CH', 'it-CH', 'en-CH'] as const;
type Cible = (typeof CIBLES)[number];

const CREATION: Record<Cible, string> = {
	'de-CH': 'Buchen',
	'it-CH': 'Contabilizza',
	'en-CH': 'Post entry'
};
const MODIFICATION: Record<Cible, string> = {
	'de-CH': 'Änderungen speichern',
	'it-CH': 'Salva modifiche',
	'en-CH': 'Save changes'
};
/** Singulier : bouton de création, solde d'ouverture, écriture manuelle ; pluriel : les deux assistants. */
const PASSER_ECRITURE: Record<Cible, string> = CREATION;
const PASSER_ECRITURES: Record<Cible, string> = {
	'de-CH': 'Buchen',
	'it-CH': 'Contabilizza le scritture',
	'en-CH': 'Post entries'
};
const CLES_SINGULIER = ['reconciliation-manual-submit', 'bank-accounts-opening-dialog-confirm'];
const CLES_PLURIEL = ['fiscal-years-revaluation-submit', 'journal-entries-conversion-submit'];

const AUDIT: Record<string, string> = {
	'fr-CH': 'Facture fournisseur enregistrée malgré un doublon signalé',
	'de-CH': 'Lieferantenrechnung trotz gemeldetem Duplikat erfasst',
	'it-CH': 'Fattura fornitore registrata nonostante un doppione segnalato',
	'en-CH': 'Supplier invoice recorded despite a flagged duplicate'
};

describe('Bouton d’une écriture — catalogues (Story 58-4, #324)', () => {
	it('fr-CH : « Valider » dans les deux modes (le manuel et les E2E le citent)', () => {
		const fr = catalogueDe(RACINE_FTL, 'fr-CH');
		expect(fr.get('journal-entry-form-submit')).toBe('Valider');
		expect(fr.get('journal-entries-form-submit-edit')).toBe('Valider');
	});

	it.each(CIBLES)('%s : les valeurs des deux clés', (locale) => {
		const c = catalogueDe(RACINE_FTL, locale);
		expect(c.get('journal-entry-form-submit')).toBe(CREATION[locale]);
		expect(c.get('journal-entries-form-submit-edit')).toBe(MODIFICATION[locale]);
	});

	it.each(CIBLES)('%s : la création n’égale pas « Enregistrer » (common-save)', (locale) => {
		const c = catalogueDe(RACINE_FTL, locale);
		const commun = c.get('common-save');
		expect(commun, `${locale} common-save`).toBeTruthy();
		expect(c.get('journal-entry-form-submit')).not.toBe(commun);
	});

	it.each(CIBLES)('%s : création et modification disent deux choses', (locale) => {
		const c = catalogueDe(RACINE_FTL, locale);
		expect(c.get('journal-entry-form-submit')).not.toBe(c.get('journal-entries-form-submit-edit'));
	});
});

describe('« Passer l’écriture(s) » — une traduction par langue (D6-bis)', () => {
	it.each(CIBLES)('%s : les quatre clés', (locale) => {
		const c = catalogueDe(RACINE_FTL, locale);
		for (const cle of CLES_SINGULIER) expect(c.get(cle), `${locale} ${cle}`).toBe(PASSER_ECRITURE[locale]);
		for (const cle of CLES_PLURIEL) expect(c.get(cle), `${locale} ${cle}`).toBe(PASSER_ECRITURES[locale]);
	});

	it.each(CIBLES)('%s : aucune ne retombe sur « erfassen » ni « Registra »', (locale) => {
		const c = catalogueDe(RACINE_FTL, locale);
		for (const cle of [...CLES_SINGULIER, ...CLES_PLURIEL]) {
			expect(c.get(cle), `${locale} ${cle}`).not.toMatch(/erfassen|Registra/);
		}
	});
});

describe('Libellé d’audit du doublon confirmé (Story 58-4, #1491, D8)', () => {
	it.each(Object.keys(AUDIT))('%s', (locale) => {
		const c = catalogueDe(RACINE_FTL, locale);
		expect(c.get('audit-log-action-supplier-invoice-duplicate-confirmed')).toBe(AUDIT[locale]);
	});
});
