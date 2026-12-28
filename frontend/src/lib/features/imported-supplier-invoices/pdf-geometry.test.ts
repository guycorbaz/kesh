// Story 41-7 (AC6, AC7) — la taille d'un canevas : nette sur écran dense, et bornée.
import { describe, expect, it } from 'vitest';
import { canvasScale, MAX_PIXELS, MAX_SIDE, ZOOMS } from './pdf-geometry';

const A4 = { width: 595, height: 842 };

describe('canvasScale', () => {
	it('à une densité de 2, le canevas est deux fois plus large que son affichage', () => {
		expect(A4.width * canvasScale(A4, 600, 1)).toBeCloseTo(600);
		expect(A4.width * canvasScale(A4, 600, 2)).toBeCloseTo(1200);
	});

	it('une page démesurée tient dans la borne de pixels', () => {
		const page = { width: 14400, height: 14400 };
		const scale = canvasScale(page, 6000, 3);
		expect(Math.floor(page.width * scale) * Math.floor(page.height * scale)).toBeLessThanOrEqual(MAX_PIXELS);
	});

	it('une page très longue tient dans la borne de côté', () => {
		const page = { width: 20, height: 14400 };
		expect(Math.floor(page.height * canvasScale(page, 900, 2))).toBeLessThanOrEqual(MAX_SIDE);
	});

	it('le zoom va de 100 à 300 %', () => {
		expect([ZOOMS[0], ZOOMS.at(-1)]).toEqual([1, 3]);
	});
});
