// @vitest-environment node
/**
 * Story 85-5 (AC-11 a, b, C-5-15) — les phrases des dialogues de l'avoir et du solde, lues dans
 * les quatre catalogues et dans le code :
 *
 * - la phrase de l'avoir (`invoice-credit-note-vat-note`, clé `credit-notes-confirm-vat-note`)
 *   est, en français, celle de l'AC-11 (a) mot pour mot (apostrophes typographiques du
 *   catalogue) ; elle est rendue sans condition dans le dialogue de confirmation ;
 * - chaque clé neuve de la story existe dans les quatre locales, sans numéro d'epic ;
 * - le dialogue de l'avoir ne gagne aucun champ (C-5-11).
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ici = dirname(fileURLToPath(import.meta.url));
const RACINE_FTL = resolve(ici, '../../../../../crates/kesh-i18n/locales');
const PAGE_FACTURE = resolve(ici, '../../../routes/(app)/invoices/[id]/+page.svelte');
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;

function catalogue(locale: string): Map<string, string> {
	const m = new Map<string, string>();
	for (const ligne of readFileSync(join(RACINE_FTL, locale, 'messages.ftl'), 'utf-8').split('\n')) {
		const r = /^([a-z0-9-]+) = (.*)$/.exec(ligne);
		if (r) m.set(r[1], r[2]);
	}
	return m;
}

const CLES = [
	'credit-notes-confirm-vat-note',
	'credit-notes-col-vat-code',
	'invoices-write-off-vat-note',
	'invoices-settlements-vat-share',
	'invoices-not-coded-origin-not-coded',
	'invoices-not-coded-code-unusable-code',
	'invoices-not-coded-code-unusable-expense',
	'invoices-not-coded-code-unusable-account',
	'invoices-not-coded-untaxed-part',
	// Story 86-4b (AC-3, AC-4, AC-5, AC-10) — la phrase et l'aide du solde d'une vente en TDFN, les
	// raisons neuves de l'avoir et du solde, l'avis de méthode du dialogue d'avoir.
	'invoices-write-off-vat-note-tdfn',
	'invoices-write-off-help-tdfn',
	'invoices-not-coded-sale-method-differs',
	'invoices-not-coded-sale-method-differs-tdfn',
	'invoices-not-coded-sale-method-differs-separate-vat',
	'invoices-not-coded-expense-nature-account',
	'vat-settings-notice-credit-note',
];

describe('textes des diminutions codées (85-5)', () => {
	it('la phrase de l’avoir, mot pour mot en français (mutation : « reprend les codes » sans condition)', () => {
		expect(catalogue('fr-CH').get('credit-notes-confirm-vat-note')).toBe(
			'L’avoir reprend la vente à l’identique, codes et taux compris, quand la facture est codée et que la date le permet ; sinon il s’écrit sans code, et Kesh le signale après l’émission quand c’est à vérifier.',
		);
	});

	it('chaque clé neuve dans les quatre locales, sans numéro d’epic (mutation : clé manquante)', () => {
		for (const locale of LOCALES) {
			const c = catalogue(locale);
			for (const cle of CLES) {
				const texte = c.get(cle);
				expect(texte, `${locale} ${cle}`).toBeTruthy();
				expect(texte).not.toMatch(/epic|\b8[5-7]-\d/i);
			}
			// Revue de code P1 (M2, L5) : ni constante technique ni chiffre du formulaire en dur.
			for (const cle of CLES.filter((k) => /code-unusable|untaxed-part/.test(k))) {
				expect(c.get(cle), `${locale} ${cle}`).not.toMatch(/VAT_[A-Z_]+|\$refusal|\b2[1-3]\d\b/);
			}
			expect(c.get('invoices-not-coded-untaxed-part')).toContain('{ $codes }');
			// Revue de code P2 (L-1) : le chiffre 200 est nommé, trop élevé, et la correction dite.
			expect(c.get('invoices-not-coded-untaxed-part')).toMatch(/\b200\b/);
		}
	});

	it('le dialogue de l’avoir : la phrase rendue, aucun champ (mutation : champ ajouté)', () => {
		const page = readFileSync(PAGE_FACTURE, 'utf-8');
		const debut = page.indexOf('open={creditNoteOpen}');
		const fin = page.indexOf('</Dialog.Root>', debut);
		const dialogue = page.slice(debut, fin);
		expect(dialogue).toContain('data-testid="invoice-credit-note-vat-note"');
		expect(dialogue).toContain("'credit-notes-confirm-vat-note'");
		expect(dialogue).not.toMatch(/<(Input|input|select|textarea)\b/);
	});
});
