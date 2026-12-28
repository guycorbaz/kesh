import { describe, expect, it } from 'vitest';
import { isolateName, retirerLaDirection } from './isolate-name';

describe('isolateName (Story 41-5)', () => {
	it('un nom ordinaire est rendu tel quel, accents et espaces compris', () => {
		for (const nom of ['', 'ticket.pdf', 'Reçu n° 12 — été.pdf', '« a » 日本.png']) expect(isolateName(nom)).toBe(nom);
	});

	it('Story 120-7a (#2284) : une marque de direction est retirée, le nom se lit dans l’ordre de ses caractères', () => {
		expect(isolateName('a\u202Efdp.exe')).toBe('afdp.exe');
	});

	it('des lettres de droite à gauche : le nom est isolé, une seconde fois sans effet', () => {
		const isole = isolateName('\u05D0\u202E\u05D1 12.pdf');
		expect(isole).toBe('\u2068\u05D0\u05D1 12.pdf\u2069');
		expect(isolateName(isole)).toBe(isole);
		expect(isolateName('\u05D0\u05D1 12.pdf')).toBe('\u2068\u05D0\u05D1 12.pdf\u2069');
	});

	it('un isolat dans le nom ne ferme pas le nôtre', () => {
		expect(isolateName('\u05D0\u2069\u05D1.pdf')).toBe('\u2068\u05D0\u05D1.pdf\u2069');
	});
});

describe('retirerLaDirection (Story 120-7a, #2284)', () => {
	it('retire chaque contrôle de direction, et lui seul', () => {
		for (const c of [0x061c, 0x200e, 0x200f, 0x202a, 0x202b, 0x202c, 0x202d, 0x202e, 0x2066, 0x2067, 0x2068, 0x2069]) {
			expect(retirerLaDirection(`a${String.fromCodePoint(c)}b.pdf`), c.toString(16)).toBe('ab.pdf');
		}
		for (const nom of ['', 'Reçu n° 12 — été.pdf', '\u05D0\u05D1.pdf', 'a\u200Db.png']) {
			expect(retirerLaDirection(nom)).toBe(nom);
		}
	});
});
