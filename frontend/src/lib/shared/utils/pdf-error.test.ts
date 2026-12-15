/**
 * `pdfErrorMessage` — Story 25-6-b, revue P2.
 *
 * ⚠️ Le mock d'`i18nMsg` honore un CATALOGUE résolu sans arguments, comme le
 * vrai : une clé connue l'emporte sur le repli. Un mock qui rendrait toujours
 * le repli (`err.message`) cacherait exactement le défaut que ce module ferme.
 */
import { describe, it, expect, vi } from 'vitest';

const CATALOGUE: Record<string, string> = {
	// Distinct du message du serveur, pour qu'une résolution par le catalogue se voie.
	'error-invoice-too-many-lines-for-pdf': 'Une ligne est trop longue (catalogue).',
	'error-invoice-pdf-gone': 'Le fichier ⁨{ $sha256 }⁩.pdf manque.',
	'invoice-pdf-error-invoice-not-pdf-ready': 'Facture pas prête pour le PDF.',
	'invoice-pdf-error-invoice-not-validated': 'Facture non validée.',
	'invoice-pdf-error-generic': 'Erreur PDF.',
};
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string) => CATALOGUE[k] ?? fallback,
}));

import { pdfErrorMessage } from './pdf-error';

const err = (code: string, message: string) => ({ code, message, status: 400 });

describe('pdfErrorMessage', () => {
	it('« ligne plus haute qu\'une page » : le message du serveur, sans argument, repris tel quel (mutation : clé du catalogue)', () => {
		const neutre =
			'Une ligne de ce document est trop longue pour tenir sur une page ; le PDF ne peut pas être produit.';
		const msg = pdfErrorMessage(err('INVOICE_TOO_MANY_LINES_FOR_PDF', neutre));
		expect(msg).toBe(neutre);
	});

	it('410 : le message du serveur, qui nomme le fichier', () => {
		const msg = pdfErrorMessage(err('INVOICE_PDF_GONE', 'Le fichier abc.pdf manque.'));
		expect(msg).toBe('Le fichier abc.pdf manque.');
	});

	it('un code sans variable : la clé du catalogue', () => {
		expect(pdfErrorMessage(err('INVOICE_NOT_VALIDATED', 'serveur'))).toBe(
			'Facture non validée.',
		);
	});

	// Story 35-2a (#955, AC7) — le serveur résout le message, qui nomme le champ
	// et le caractère ; la phrase fixe le tairait (mutation M1 : bras retiré).
	it('« pas prête » : le message du serveur, qui nomme le champ', () => {
		const serveur = 'La localité du client contient un caractère refusé : « – » (U+2013).';
		expect(pdfErrorMessage(err('INVOICE_NOT_PDF_READY', serveur))).toBe(serveur);
	});

	it('« pas prête » au message vide ou blanc : la clé du catalogue', () => {
		for (const vide of ['', '   ']) {
			expect(pdfErrorMessage(err('INVOICE_NOT_PDF_READY', vide))).toBe(
				'Facture pas prête pour le PDF.',
			);
		}
	});

	it('un code inconnu : le générique', () => {
		expect(pdfErrorMessage(err('SOMETHING_NEW', 'serveur'))).toBe('Erreur PDF.');
	});

	it('une erreur qui n’est pas une erreur d’API : le générique', () => {
		expect(pdfErrorMessage(new Error('réseau'))).toBe('Erreur PDF.');
	});

	// Story 74-5 (#1725) — le repli de l'appelant (la visionneuse des justificatifs, qui affiche et ne
	// télécharge pas) : il remplace le générique, jamais le message d'un code nommé.
	describe('avec un repli de l’appelant', () => {
		const REPLI = 'Le document n’a pas pu être affiché.';
		it('un code inconnu : le repli (mutation : second argument ignoré)', () => {
			expect(pdfErrorMessage(err('SOMETHING_NEW', 'serveur'), REPLI)).toBe(REPLI);
		});
		it('une erreur qui n’est pas une erreur d’API : le repli', () => {
			expect(pdfErrorMessage(new Error('réseau'), REPLI)).toBe(REPLI);
		});
		it('les codes nommés gardent leur message (mutation : repli appliqué à tous les codes)', () => {
			expect(pdfErrorMessage(err('INVOICE_NOT_VALIDATED', 'serveur'), REPLI)).toBe('Facture non validée.');
			expect(pdfErrorMessage(err('INVOICE_PDF_GONE', 'Le fichier abc.pdf manque.'), REPLI)).toBe(
				'Le fichier abc.pdf manque.',
			);
			expect(pdfErrorMessage(err('INVOICE_NOT_PDF_READY', 'Champ X.'), REPLI)).toBe('Champ X.');
		});
	});
});
