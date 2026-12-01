// Story 56-3 (D7, AC-1) — la coupe d'un message traduit autour d'un marqueur : la phrase reste entière dans
// chaque langue, et la partie variable (un compte) devient un composant entre les deux morceaux.
import { describe, it, expect } from 'vitest';
import { MARKER, splitAroundPlaceholder } from './split-around-placeholder';

describe('splitAroundPlaceholder (Story 56-3, D7)', () => {
	it('le marqueur est un caractère de la zone privée', () => {
		expect(MARKER).toBe('');
	});

	it('marqueur au milieu : les deux morceaux', () => {
		expect(splitAroundPlaceholder(`Moins-payé, passé au compte ${MARKER}, sera contre-passé.`, MARKER)).toEqual({
			before: 'Moins-payé, passé au compte ',
			after: ', sera contre-passé.',
		});
	});

	it('marqueur au début : `before` vide', () => {
		expect(splitAroundPlaceholder(`${MARKER} est le compte.`, MARKER)).toEqual({ before: '', after: ' est le compte.' });
	});

	it('marqueur à la fin : `after` vide', () => {
		expect(splitAroundPlaceholder(`Compte ${MARKER}`, MARKER)).toEqual({ before: 'Compte ', after: '' });
	});

	it('marqueur absent (traduction qui aurait perdu la variable) : null', () => {
		expect(splitAroundPlaceholder('Sans compte.', MARKER)).toBeNull();
	});

	it('marqueur présent deux fois : null', () => {
		expect(splitAroundPlaceholder(`${MARKER} puis ${MARKER}`, MARKER)).toBeNull();
	});
});
