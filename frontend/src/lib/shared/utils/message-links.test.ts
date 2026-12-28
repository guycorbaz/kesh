import { describe, it, expect } from 'vitest';
import { linkMarker, messageSegments, type MessageLink } from './message-links';

const a: MessageLink = { marker: linkMarker(0), href: '/a', label: 'A' };
const b: MessageLink = { marker: linkMarker(1), href: '/b', label: 'B' };

describe('messageSegments', () => {
	it('pose chaque lien à la place de son marqueur, dans l’ordre du texte', () => {
		expect(messageSegments(`x ${b.marker}, ${a.marker}.`, [a, b])).toEqual([
			{ text: 'x ' },
			{ link: b },
			{ text: ', ' },
			{ link: a },
			{ text: '.' }
		]);
	});
	it('un lien dont le marqueur manque va à la fin', () => {
		expect(messageSegments('sans variable', [a])).toEqual([{ text: 'sans variable' }, { text: ' ' }, { link: a }]);
	});
	it('un texte sans lien reste entier', () => {
		expect(messageSegments('rien', [])).toEqual([{ text: 'rien' }]);
	});
});
