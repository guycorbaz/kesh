// Story 8-4, récrit par la 116-4b (#2278) — le score se juge sur le composant RENDU : le ton de la pastille
// (`StatusBadge`) et le pourcentage lu. L'ancienne version recopiait les seuils et serait restée verte si
// ceux du composant avaient bougé. Seuils : 90 % et plus en vert, de 70 à 89 % en orange, au-dessous en rouge.

import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import ScoreBadge from './ScoreBadge.svelte';

afterEach(() => cleanup());

describe('ScoreBadge — le ton de chaque score, au composant rendu', () => {
	it.each([
		[1.0, '100%', 'high', 'success'],
		[0.9, '90%', 'high', 'success'],
		[0.89, '89%', 'medium', 'warning'],
		[0.7, '70%', 'medium', 'warning'],
		[0.69, '69%', 'low', 'danger'],
		[0.0, '0%', 'low', 'danger'],
	])('score %f : « %s », palier %s, ton %s', (score, texte, palier, ton) => {
		const pastille = render(ScoreBadge, { score }).getByTestId('score-badge');
		expect(pastille.textContent).toBe(texte);
		expect(pastille.getAttribute('data-score-tier')).toBe(palier);
		expect([...pastille.classList].filter((c) => c.includes('badge-')).sort()).toEqual(
			[`bg-badge-${ton}`, `text-badge-${ton}-text`].sort(),
		);
	});
});
