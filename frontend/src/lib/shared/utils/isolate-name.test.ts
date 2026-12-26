import { describe, expect, it } from 'vitest';
import { isolateName } from './isolate-name';

describe('isolateName (Story 41-5)', () => {
	it('un nom ordinaire est rendu tel quel, accents et espaces compris', () => {
		for (const nom of ['', 'ticket.pdf', 'Reçu n° 12 — été.pdf', '« a » 日本.png']) expect(isolateName(nom)).toBe(nom);
	});

	it('une marque de direction, ou des lettres de droite à gauche : le nom est isolé', () => {
		expect(isolateName('a\u202Efdp.exe')).toBe('\u2068a\u202Efdp.exe\u2069');
		expect(isolateName('\u05D0\u05D1 12.pdf')).toBe('\u2068\u05D0\u05D1 12.pdf\u2069');
	});

	it('un isolat dans le nom ne ferme pas le nôtre', () => {
		expect(isolateName('a\u2069\u202Efdp.exe')).toBe('\u2068a\u202Efdp.exe\u2069');
	});
});
