// Story 33-3b (#918) — le calcul pur des graphiques de l'accueil.
import { readFileSync } from 'node:fs';
import { describe, it, expect, vi } from 'vitest';
import Big from 'big.js';
import { contrastRatio } from '../../../../tests/e2e/helpers/contrast';
import {
	BAR_EXPENSE,
	BAR_REVENUE,
	CENTER_FONT_MAX,
	CENTER_FONT_MIN,
	MIN_SLICE_ANGLE,
	OTHERS_STYLE,
	PIE_GEOMETRY,
	PIE_PALETTE,
	SEPARATOR_WIDTH,
	axisLabels,
	axisTicks,
	centerFontSize,
	centerLines,
	chartAmount,
	chartWidth,
	centerSizes,
	differentAmounts,
	followMark,
	fullRing,
	markHref,
	monthHref,
	monthLabel,
	monthlyBars,
	pieSeparators,
	pieSlices,
	postStyle,
	tickLabel,
	totalBars,
} from './homepage-charts';
import type { MonthSummary } from './homepage-summary.api';

/** Des mois consécutifs à zéro, à partir de `start` (`AAAA-MM`). */
function months(n: number, start: string): MonthSummary[] {
	const [y0, m0] = start.split('-').map(Number);
	return Array.from({ length: n }, (_, i) => {
		const total = y0 * 12 + (m0 - 1) + i;
		const y = Math.floor(total / 12);
		const m = String((total % 12) + 1).padStart(2, '0');
		return {
			month: `${y}-${m}`,
			from: `${y}-${m}-01`,
			to: `${y}-${m}-28`,
			revenues: '0',
			expenses: '0',
		};
	});
}

function withAmounts(list: Array<[string, string]>): MonthSummary[] {
	return months(list.length, '2026-01').map((m, i) => ({
		...m,
		revenues: list[i][0],
		expenses: list[i][1],
	}));
}

const opts = { width: 720, height: 320, marginTop: 10, marginBottom: 40, marginLeft: 60, marginRight: 10 };

describe('monthlyBars', () => {
	it('positifs : les hauteurs sont proportionnelles, un groupe par mois', () => {
		const r = monthlyBars(withAmounts([['1000', '500'], ['250', '0']]), opts);
		expect(r.groups).toHaveLength(2);
		const a = r.groups[0];
		expect(a.revenue!.height / a.expense!.height).toBeCloseTo(2, 6);
		expect(a.revenue!.height / r.groups[1].revenue!.height).toBeCloseTo(4, 6);
		expect(r.groups[1].expense, 'un montant nul : aucune barre').toBeNull();
		expect(a.revenue!.y + a.revenue!.height).toBeCloseTo(r.zeroY, 6);
	});

	it('négatifs : la barre part sous l’axe du zéro, sa hauteur reste positive et proportionnelle', () => {
		const r = monthlyBars(withAmounts([['100', '-50']]), opts);
		const g = r.groups[0];
		expect(g.expense!.height).toBeGreaterThan(0);
		expect(g.expense!.y).toBeCloseTo(r.zeroY, 6);
		expect(g.revenue!.height / g.expense!.height).toBeCloseTo(2, 6);
		expect(g.expense!.y + g.expense!.height).toBeLessThanOrEqual(opts.height - opts.marginBottom + 1e-6);
		expect(g.revenue!.y).toBeGreaterThanOrEqual(opts.marginTop - 1e-6);
	});

	it('un mois seulement négatif : l’axe du zéro reste dans le cadre', () => {
		const r = monthlyBars(withAmounts([['-100', '0']]), opts);
		expect(r.zeroY).toBeCloseTo(opts.marginTop, 6);
		expect(r.groups[0].revenue!.height).toBeCloseTo(opts.height - opts.marginBottom - opts.marginTop, 6);
	});

	it('tout à zéro : aucune division par zéro, aucune barre, le cadre reste', () => {
		const r = monthlyBars(months(12, '2026-01'), opts);
		expect(r.groups).toHaveLength(12);
		expect(r.groups.every((g) => g.revenue === null && g.expense === null)).toBe(true);
		expect(Number.isFinite(r.zeroY)).toBe(true);
		expect(r.isEmpty).toBe(true);
	});

	it('un montant à quatre décimales passe par big.js, sans perte sur le grand montant', () => {
		const r = monthlyBars(withAmounts([['99999999999999.9999', '99999999999999.9998']]), opts);
		const g = r.groups[0];
		expect(g.revenue!.height).toBeGreaterThan(0);
		expect(g.expense!.height).toBeLessThanOrEqual(g.revenue!.height);
	});

	it('AC2-bis : n groupes de largeur égale, dans le cadre, quel que soit n', () => {
		for (const start of ['2026-01', '2026-03']) {
			for (const n of [1, 12, 13, 36, 37, 132]) {
				const r = monthlyBars(months(n, start), { ...opts, width: chartWidth(n) });
				expect(r.groups).toHaveLength(n);
				const w = r.groups[0].width;
				expect(r.groups.every((g) => Math.abs(g.width - w) < 1e-6)).toBe(true);
				const last = r.groups[n - 1];
				expect(last.x + last.width).toBeLessThanOrEqual(chartWidth(n) - opts.marginRight + 1e-6);
			}
		}
	});
});

describe('chartWidth', () => {
	it('720 jusqu’à 12 mois, 1200 au-delà', () => {
		expect(chartWidth(12)).toBe(720);
		expect(chartWidth(13)).toBe(1200);
	});
});

describe('axisLabels (AC2, tiré du mois rendu)', () => {
	const indices = (n: number, start: string) => axisLabels(months(n, start), 'fr-CH').map((l) => l.index);
	const textes = (n: number, start: string) => axisLabels(months(n, start), 'fr-CH').map((l) => l.text);

	it('jusqu’à 12 mois : chaque mois', () => {
		expect(indices(1, '2026-03')).toEqual([0]);
		expect(indices(12, '2026-03')).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
		expect(textes(12, '2026-01')[0]).toMatch(/^janv/);
	});

	it('de 13 à 36 mois : janvier, avril, juillet, octobre, quel que soit le départ', () => {
		// Départ en janvier : 0, 3, 6…
		expect(indices(13, '2026-01')).toEqual([0, 3, 6, 9, 12]);
		// Départ en mars : avril est l'indice 1, pas un multiple de 3.
		expect(indices(13, '2026-03')).toEqual([1, 4, 7, 10]);
		expect(textes(13, '2026-03')[0]).toMatch(/^avr.* 26$/);
		expect(indices(36, '2026-03').length).toBe(12);
	});

	it('au-delà de 36 mois : chaque janvier, l’année seule', () => {
		// Départ en mars : janvier 2027 est l'indice 10.
		expect(indices(37, '2026-03')).toEqual([10, 22, 34]);
		expect(textes(37, '2026-03')).toEqual(['2027', '2028', '2029']);
		expect(indices(132, '2020-01').length).toBe(11);
		expect(textes(132, '2020-01')[0]).toBe('2020');
	});

	// AC2-bis, les douze combinaisons : le premier et le dernier mois étiquetés, et leur
	// nombre, écrits à la main depuis le calendrier.
	it.each([
		[1, '2026-01', 1, '2026-01', '2026-01'],
		[1, '2026-03', 1, '2026-03', '2026-03'],
		[12, '2026-01', 12, '2026-01', '2026-12'],
		[12, '2026-03', 12, '2026-03', '2027-02'],
		[13, '2026-01', 5, '2026-01', '2027-01'],
		[13, '2026-03', 4, '2026-04', '2027-01'],
		[36, '2026-01', 12, '2026-01', '2028-10'],
		[36, '2026-03', 12, '2026-04', '2029-01'],
		[37, '2026-01', 4, '2026-01', '2029-01'],
		[37, '2026-03', 3, '2027-01', '2029-01'],
		[132, '2020-01', 11, '2020-01', '2030-01'],
		[132, '2020-03', 11, '2021-01', '2031-01'],
	])('%i mois depuis %s : %i étiquettes, de %s à %s', (n, start, count, first, last) => {
		const list = months(n, start);
		const labels = axisLabels(list, 'fr-CH');
		expect(labels).toHaveLength(count);
		expect(list[labels[0].index].month).toBe(first);
		expect(list[labels[count - 1].index].month).toBe(last);
	});
});

describe('axisTicks et tickLabel (AC20)', () => {
	it('tickLabel : sans décimales si la valeur est ronde, à deux sinon', () => {
		expect(tickLabel(new Big('1000'))).toBe('1’000');
		expect(tickLabel(new Big('1250.5'))).toBe('1’250.50');
		expect(tickLabel(new Big('0'))).toBe('0');
		expect(tickLabel(new Big('-2500'))).toBe('-2’500');
	});

	it('des graduations rondes, et le zéro y figure toujours', () => {
		const t = axisTicks(new Big('1234'), new Big('0'));
		expect(t.some((v) => v.eq(0))).toBe(true);
		expect(t.some((v) => v.gte('1234')), 'le maximum est couvert').toBe(true);
		const n = axisTicks(new Big('1000'), new Big('300'));
		expect(n.some((v) => v.lt(0))).toBe(true);
		expect(axisTicks(new Big(0), new Big(0)).map((v) => v.toString())).toEqual(['0']);
	});

	it('un très petit montant ne donne pas une infinité de graduations', () => {
		const t = axisTicks(new Big('0.01'), new Big('0'));
		expect(t.length).toBeLessThan(10);
		expect(t.some((v) => v.gte('0.01'))).toBe(true);
	});

	it('sous dix centimes, aucun pas de 0,025 : chaque graduation est un nombre de centimes', () => {
		const t = axisTicks(new Big('0.10'), new Big('0'));
		expect(t.map((v) => v.toString())).toEqual(['0', '0.05', '0.1']);
		// Au-dessus, le pas de 2,5 reste : 25 centimes s'écrivent.
		expect(axisTicks(new Big('1'), new Big('0')).map((v) => v.toString())).toContain('0.25');
	});
});

describe('chartAmount (E-2)', () => {
	it('deux décimales, quatre seulement pour une fraction de centime', () => {
		expect(chartAmount('1000')).toBe('1’000.00');
		expect(chartAmount('1250.5000')).toBe('1’250.50');
		expect(chartAmount('0.0040')).toBe('0.0040');
		expect(chartAmount('-12.3456')).toBe('-12.3456');
	});
});

describe('pieSlices', () => {
	const post = (accountId: number, amount: string, share: string) => ({
		accountId,
		number: String(accountId),
		name: `Compte ${accountId}`,
		amount,
		share,
	});
	const geo = { cx: 100, cy: 100, r: 90, innerR: 54 };

	it('trois parts : sens horaire depuis midi, angles depuis amount / base et non depuis share', () => {
		// 1/3 : `share` vaut 33.3, ce qui donnerait 119,88° ; le vrai angle est 120°.
		const r = pieSlices(
			[post(1, '100', '33.3'), post(2, '100', '33.3'), post(3, '100', '33.3')],
			null,
			'300',
			geo,
		);
		expect(r).toHaveLength(3);
		expect(r[0].startAngle).toBeCloseTo(0, 6);
		expect(r[0].endAngle).toBeCloseTo((2 * Math.PI) / 3, 6);
		expect(r[2].endAngle).toBeCloseTo(2 * Math.PI, 6);
		// Secteur d'anneau (34-10, AC-3) : arc extérieur depuis midi, segment, arc intérieur
		// à rebours, refermé sur le point intérieur de midi.
		expect(r[0].path).toMatch(
			/^M100 10 A90 90 0 0 1 [\d.]+ [\d.]+ L[\d.]+ [\d.]+ A54 54 0 0 0 100 46 Z$/,
		);
		expect(r.map((s) => s.rank)).toEqual([1, 2, 3]);
	});

	it('un anneau, non un camembert : aucune part ne passe par le centre (34-10, AC-3)', () => {
		const r = pieSlices([post(1, '75', '75.0'), post(2, '25', '25.0')], null, '100', geo);
		for (const s of r) {
			expect(s.path).not.toContain('100 100');
			expect(s.path).toContain('A54 54 ');
		}
	});

	it('la géométrie de l’accueil : rayon intérieur à 60 % du rayon extérieur (AC-3)', () => {
		expect(PIE_GEOMETRY.innerR / PIE_GEOMETRY.r).toBeCloseTo(0.6, 6);
		expect(PIE_GEOMETRY.innerR).toBeGreaterThan(0);
	});

	it('la part pleine : un cercle au rayon médian, trait de l’épaisseur de l’anneau (AC-3)', () => {
		expect(fullRing(geo)).toEqual({ r: 72, width: 36 });
	});

	it('« Autres » vient en dernier, sans compte', () => {
		const r = pieSlices(
			[post(1, '50', '50.0')],
			{ amount: '50', share: '50.0', accountCount: 2 },
			'100',
			geo,
		);
		expect(r).toHaveLength(2);
		expect(r[1].accountId).toBeNull();
		expect(r[1].rank).toBe(2);
		expect(r[0].accountId).toBe(1);
	});

	it('une part de plus de la moitié porte le grand arc', () => {
		const r = pieSlices([post(1, '75', '75.0'), post(2, '25', '25.0')], null, '100', geo);
		expect(r[0].path).toContain('A90 90 0 1 1 ');
		expect(r[0].path).toContain('A54 54 0 1 0 ');
		expect(r[1].path).toContain('A90 90 0 0 1 ');
		expect(r[1].path).toContain('A54 54 0 0 0 ');
	});

	it('une part à 100 % : un cercle, aucun arc de 360°', () => {
		const r = pieSlices([post(1, '42.5', '100.0')], null, '42.5', geo);
		expect(r).toHaveLength(1);
		expect(r[0].full).toBe(true);
		expect(r[0].path).toBeNull();
	});

	/** Les deux extrémités d'un arc du `path` (extérieur ou intérieur), et leur corde. */
	const chord = (path: string | null, which: 'outer' | 'inner'): number => {
		const re =
			which === 'outer'
				? /^M(-?[\d.]+) (-?[\d.]+) A[\d.]+ [\d.]+ 0 [01] 1 (-?[\d.]+) (-?[\d.]+) L/
				: /L(-?[\d.]+) (-?[\d.]+) A[\d.]+ [\d.]+ 0 [01] 0 (-?[\d.]+) (-?[\d.]+) Z$/;
		const m = re.exec(path ?? '');
		expect(m, path ?? 'path nul').not.toBeNull();
		const [x1, y1, x2, y2] = m!.slice(1).map(Number);
		return Math.hypot(x2 - x1, y2 - y1);
	};

	/** La largeur qui reste visible d'une part, à l'arc intérieur, une fois ses deux séparateurs posés. */
	const visibleInner = (path: string | null): number => chord(path, 'inner') - SEPARATOR_WIDTH;

	it('une part minuscule reste VISIBLE entre ses deux séparateurs (revues P1 B1-1, P2 B2-1)', () => {
		const r = pieSlices([post(1, '999999', '100.0'), post(2, '0.0001', '0.0')], null, '999999.0001', PIE_GEOMETRY);
		expect(r).toHaveLength(2);
		// Les angles vrais restent ceux du montant ; seuls les angles dessinés changent.
		expect(r[1].endAngle).toBeCloseTo(2 * Math.PI, 6);
		expect(r[1].displayEnd - r[1].displayStart).toBeCloseTo(MIN_SLICE_ANGLE, 9);
		expect(r[0].displayEnd - r[0].displayStart).toBeCloseTo(2 * Math.PI - MIN_SLICE_ANGLE, 9);
		// Plus de cercle ni de rayon blanc dégénéré (E1-3) : deux vrais secteurs.
		expect(r[0].full).toBe(false);
		expect(r[1].full).toBe(false);
		// Visible : au moins une unité de `viewBox` à l'arc intérieur, le plus étroit, une fois
		// retirés les deux demi-séparateurs qui mordent sur elle.
		expect(visibleInner(r[1].path)).toBeGreaterThanOrEqual(1);
	});

	it('un séparateur à chaque limite, deux parts étroites voisines comprises (revue P2, B2-1)', () => {
		const r = pieSlices(
			[post(1, '900', '99.4'), post(2, '2', '0.2'), post(3, '1.5', '0.2')],
			{ amount: '1', share: '0.1', accountCount: 2 },
			'904.5',
			PIE_GEOMETRY,
		);
		const lines = pieSeparators(r, PIE_GEOMETRY);
		// Une limite par part : à son début (celle de midi ferme aussi la dernière).
		expect(lines).toHaveLength(4);
		expect(lines.map((l) => l.angle)).toEqual(r.map((s) => s.displayStart));
		// La limite entre les deux parts étroites voisines (rangs 2 et 3) est marquée.
		expect(lines.some((l) => Math.abs(l.angle - r[2].displayStart) < 1e-12)).toBe(true);
		expect(r[1].displayEnd).toBeCloseTo(r[2].displayStart, 12);
		// Chaque séparateur traverse tout l'anneau, du trou au bord.
		for (const l of lines) {
			expect(Math.hypot(l.x1 - 100, l.y1 - 100)).toBeCloseTo(PIE_GEOMETRY.innerR, 2);
			expect(Math.hypot(l.x2 - 100, l.y2 - 100)).toBeCloseTo(PIE_GEOMETRY.r, 2);
		}
		// Et chacune des trois parts étroites reste visible entre ses deux séparateurs.
		for (const s of r.slice(1)) expect(visibleInner(s.path)).toBeGreaterThanOrEqual(1);
	});

	it('le rayon intérieur de l’accueil s’écrit 57.6 dans le `d`, sans bruit du flottant (revue P3, B3-2)', () => {
		expect(PIE_GEOMETRY.innerR).toBe(57.6);
		const r = pieSlices([post(1, '75', '75.0'), post(2, '25', '25.0')], null, '100', PIE_GEOMETRY);
		for (const s of r) {
			expect(s.path).toContain('A57.6 57.6 0 ');
			expect(s.path).not.toMatch(/\d{7,}/);
		}
	});

	it('une part de montant nul ou négatif n’est ni dessinée ni élargie ; rangs et couleurs restent ceux du tableau (revue P3, E3-1)', () => {
		const r = pieSlices(
			[post(1, '900', '90.0'), post(2, '0', '0.0'), post(3, '-5', '0.0'), post(4, '100', '10.0')],
			{ amount: '0.00', share: '0.0', accountCount: 2 },
			'1000',
			PIE_GEOMETRY,
		);
		expect(r.map((s) => s.rank)).toEqual([1, 4]);
		expect(r.map((s) => s.accountId)).toEqual([1, 4]);
		expect(r[1].style).toBe(postStyle(3));
		// Rien n'a été cédé : les angles dessinés sont les vrais.
		expect(r[0].displayEnd - r[0].displayStart).toBeCloseTo((900 / 1000) * 2 * Math.PI, 9);
		expect(r[r.length - 1].displayEnd).toBe(2 * Math.PI);
		expect(pieSeparators(r, PIE_GEOMETRY)).toHaveLength(2);
	});

	it('une seule part : aucun séparateur', () => {
		const r = pieSlices([post(1, '42.5', '100.0')], null, '42.5', PIE_GEOMETRY);
		expect(pieSeparators(r, PIE_GEOMETRY)).toEqual([]);
	});

	it('plusieurs parts minuscules : chacune élargie, la plus grande cède la SOMME des écarts (revue P2, B2-2)', () => {
		const amounts = ['5000', '3', '2', '1', '0.5'];
		const base = '5006.9';
		const r = pieSlices(
			amounts.map((a, i) => post(i + 1, a, '0')),
			{ amount: '0.4', share: '0', accountCount: 3 },
			base,
			PIE_GEOMETRY,
		);
		const turn = 2 * Math.PI;
		const realSpans = [...amounts, '0.4'].map((a) => (Number(a) / Number(base)) * turn);
		const deficit = realSpans.slice(1).reduce((acc, s) => acc + Math.max(0, MIN_SLICE_ANGLE - s), 0);
		expect(realSpans.slice(1).every((s) => s < MIN_SLICE_ANGLE), 'montage : cinq parts sous le seuil').toBe(true);
		for (const s of r) expect(s.displayEnd - s.displayStart).toBeGreaterThanOrEqual(MIN_SLICE_ANGLE - 1e-12);
		for (let i = 1; i < r.length; i++) expect(r[i].displayStart).toBeCloseTo(r[i - 1].displayEnd, 12);
		expect(r[0].displayStart).toBe(0);
		expect(r[r.length - 1].displayEnd).toBe(turn);
		expect(r[0].displayEnd - r[0].displayStart).toBeCloseTo(realSpans[0] - deficit, 9);
		for (const s of r.slice(1)) expect(visibleInner(s.path)).toBeGreaterThanOrEqual(1);
	});

	it('frontière de MIN_SLICE_ANGLE : juste dessous, élargie ; juste dessus, inchangée (revue P2, E2-2)', () => {
		const turn = 2 * Math.PI;
		const at = (ratio: number) => ((ratio * MIN_SLICE_ANGLE) / turn * 1000).toFixed(9);
		for (const [ratio, widened] of [
			[0.99, true],
			[1.01, false],
		] as const) {
			const tiny = at(ratio);
			const base = (1000 + Number(tiny)).toFixed(9);
			const r = pieSlices([post(1, '1000', '0'), post(2, tiny, '0')], null, base, PIE_GEOMETRY);
			const span = r[1].displayEnd - r[1].displayStart;
			const real = r[1].endAngle - r[1].startAngle;
			if (widened) expect(span).toBeCloseTo(MIN_SLICE_ANGLE, 12);
			else expect(span).toBeCloseTo(real, 9);
		}
	});

	it('l’angle minimal dépasse la largeur des deux demi-séparateurs d’au moins une unité', () => {
		expect(MIN_SLICE_ANGLE * PIE_GEOMETRY.innerR - SEPARATOR_WIDTH).toBeGreaterThanOrEqual(1);
	});

	it('20’000.00 et 0.01 : la grande part n’est plus un cercle, la petite se voit (E1-3)', () => {
		const r = pieSlices([post(1, '20000.00', '100.0'), post(2, '0.01', '0.0')], null, '20000.01', geo);
		expect(r[0].full).toBe(false);
		expect(r[0].path).not.toBeNull();
		expect(chord(r[1].path, 'inner')).toBeGreaterThanOrEqual(1);
	});

	it('aucun arc intérieur aux extrémités confondues : le trou n’est jamais rempli (E1-2)', () => {
		// Un reste de 2e-12 du tour : sans angle minimal, les extrémités se confondraient. Toute
		// part non nulle fait au moins MIN_SLICE_ANGLE, si bien que les deux arcs de chaque
		// part ont des extrémités distinctes, l'intérieur compris.
		const r = pieSlices([post(1, '1000000', '100.0'), post(2, '0.000002', '0.0')], null, '1000000.000002', geo);
		for (const s of r) {
			expect(s.full).toBe(false);
			expect(chord(s.path, 'inner')).toBeGreaterThanOrEqual(1);
			expect(chord(s.path, 'outer')).toBeGreaterThanOrEqual(1);
		}
	});

	it('99,9 % : un vrai arc, grand, aux extrémités distinctes', () => {
		const r = pieSlices([post(1, '999', '99.9'), post(2, '1', '0.1')], null, '1000', geo);
		expect(r[0].full).toBe(false);
		const m = /^M([\d.]+ [\d.]+) A90 90 0 1 1 ([\d.]+ [\d.]+) L/.exec(r[0].path ?? '');
		expect(m, r[0].path ?? '').not.toBeNull();
		expect(m![1]).not.toBe(m![2]);
	});


	it('aucune part : aucun dessin, et une base nulle ne divise pas', () => {
		expect(pieSlices([], null, '0', geo)).toEqual([]);
	});
});

describe('monthHref, monthLabel, markHref', () => {
	it('monthHref porte les deux bornes rendues par l’API', () => {
		expect(monthHref({ from: '2026-03-15', to: '2026-03-31' })).toBe(
			'/journal-entries?dateFrom=2026-03-15&dateTo=2026-03-31',
		);
	});

	it('monthLabel : le 1er janvier ne glisse pas en décembre, sous aucun fuseau', () => {
		expect(monthLabel('2026-01', 'fr-CH')).toMatch(/^janv/);
		expect(monthLabel('2026-01', 'en-CH')).toMatch(/^Jan/);
		// À l'ouest de Greenwich, minuit UTC du 1er janvier est encore le 31 décembre.
		const before = process.env.TZ;
		process.env.TZ = 'America/New_York';
		try {
			expect(new Date(Date.UTC(2026, 0, 1)).getDate(), 'sonde : le fuseau a pris').toBe(31);
			expect(monthLabel('2026-01', 'fr-CH')).toMatch(/^janv/);
		} finally {
			if (before === undefined) delete process.env.TZ;
			else process.env.TZ = before;
		}
	});

	it('followMark navigue vers la marque, et ne fait rien hors d’une marque', () => {
		const navigate = vi.fn();
		const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
		g.setAttribute('data-href', '/x');
		g.dispatchEvent(new Event('click'));
		g.addEventListener('click', (e) => followMark(e, navigate));
		g.dispatchEvent(new Event('click'));
		expect(navigate).toHaveBeenCalledWith('/x');
		navigate.mockClear();
		const bare = document.createElementNS('http://www.w3.org/2000/svg', 'g');
		bare.addEventListener('click', (e) => followMark(e, navigate));
		bare.dispatchEvent(new Event('click'));
		expect(navigate).not.toHaveBeenCalled();
	});

	it('markHref lit le data-href de la marque la plus proche, et rien hors d’une marque', () => {
		const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
		const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
		g.setAttribute('data-href', '/x');
		const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
		g.appendChild(rect);
		svg.appendChild(g);
		expect(markHref(rect)).toBe('/x');
		expect(markHref(svg)).toBeNull();
		expect(markHref(null)).toBeNull();
	});
});

describe('jetons des graphiques (34-10, AC-1)', () => {
	const css = readFileSync('src/app.css', 'utf-8');
	/** La valeur hexadécimale d'un jeton, `undefined` s'il est absent ou écrit en alias. */
	const tokenValue = (name: string): string | undefined =>
		new RegExp(`${name}:\\s*(#[0-9a-f]{6});`, 'i').exec(css)?.[1];

	it('chaque constante égale son jeton, nom par nom, en hexadécimal', () => {
		expect(BAR_REVENUE.token).toBe('--color-chart-revenue');
		expect(BAR_EXPENSE.token).toBe('--color-chart-expense');
		expect(PIE_PALETTE.map((s) => s.token)).toEqual([
			'--color-chart-1',
			'--color-chart-2',
			'--color-chart-3',
			'--color-chart-4',
			'--color-chart-5',
		]);
		expect(OTHERS_STYLE.token).toBe('--color-text-muted');
		for (const s of [BAR_REVENUE, BAR_EXPENSE, ...PIE_PALETTE, OTHERS_STYLE]) {
			expect(css, s.token).toContain(`${s.token}: ${s.color};`);
		}
	});

	it('revenus = succès, dépenses = destructif ; postes rouge, vert, bleu, violet, cyan', () => {
		expect(tokenValue('--color-chart-revenue')).toBe(tokenValue('--color-success'));
		expect(tokenValue('--color-chart-expense')).toBe(tokenValue('--color-destructive'));
		expect(BAR_REVENUE.color).toBe('#16a34a');
		expect(BAR_EXPENSE.color).toBe('#b91c1c');
		expect(PIE_PALETTE.map((s) => s.color)).toEqual(['#b91c1c', '#16a34a', '#1e40af', '#7c3aed', '#0891b2']);
		expect(OTHERS_STYLE.color).toBe('#64748b');
	});
});

describe('palette (34-10, AC-7)', () => {
	const white = '#ffffff';

	it('postStyle : la palette par rang, « Autres » au-delà', () => {
		expect(postStyle(0)).toBe(PIE_PALETTE[0]);
		expect(postStyle(5)).toBe(OTHERS_STYLE);
	});

	it('chaque couleur a un contraste d’au moins 3:1 sur blanc', () => {
		for (const s of [BAR_REVENUE, BAR_EXPENSE, OTHERS_STYLE, ...PIE_PALETTE]) {
			expect(contrastRatio(s.color, white), s.color).toBeGreaterThanOrEqual(3);
		}
	});

	it('revenus et dépenses : deux couleurs, d’au moins 1,5:1 entre elles (la clarté les sépare)', () => {
		expect(BAR_REVENUE.color).not.toBe(BAR_EXPENSE.color);
		expect(contrastRatio(BAR_REVENUE.color, BAR_EXPENSE.color)).toBeGreaterThanOrEqual(1.5);
	});

	it('six couleurs distinctes à l’anneau, « Autres » en gris comprise', () => {
		const all = [...PIE_PALETTE, OTHERS_STYLE];
		expect(PIE_PALETTE).toHaveLength(5);
		expect(new Set(all.map((s) => s.color)).size).toBe(6);
	});

	it('aucun motif dans le module : couleurs unies seulement', () => {
		const source = readFileSync('src/lib/features/homepage/homepage-charts.ts', 'utf-8');
		expect(source).not.toMatch(/ChartPattern|chartFill|patternId|pattern/i);
	});
});

describe('centerFontSize (34-10, AC-4, C-e342-24)', () => {
	const hole = 2 * PIE_GEOMETRY.innerR;

	it('décroît avec la longueur du texte, bornée par un plancher et un plafond', () => {
		const short = centerFontSize('1.00', hole);
		const long = centerFontSize('999’999’999.99', hole);
		expect(short).toBeLessThanOrEqual(CENTER_FONT_MAX);
		expect(long).toBeLessThan(short);
		expect(long).toBeGreaterThanOrEqual(CENTER_FONT_MIN);
		expect(CENTER_FONT_MIN).toBeGreaterThan(0);
	});

	it('le plus long montant plausible reste au-dessus du plancher ; au-delà, le plancher tient (revue P1, B1-2)', () => {
		// La règle (0,6 em, 85 % du trou) n'est pas recopiée ici : ce qui se vérifie sans mise
		// en page, c'est que le montant plausible le plus long n'est PAS écrasé au plancher
		// — la règle s'applique, elle n'est pas bornée — et qu'un texte hors de toute plausibilité
		// (trente caractères) reste au plancher : son débordement est assumé, non silencieux.
		expect(centerFontSize('-999’999’999.9999', hole)).toBeGreaterThan(CENTER_FONT_MIN);
		expect(centerFontSize('x'.repeat(30), hole)).toBe(CENTER_FONT_MIN);
		// Le plafond est atteint par un montant court : il n'y a pas de croissance sans fin.
		expect(centerFontSize('0.00', hole)).toBe(CENTER_FONT_MAX);
	});
});

describe('centerLines (revue P1, B1-4)', () => {
	it('l’écart entre le libellé et le montant suit la taille du libellé', () => {
		const small = centerLines(100, 8, 11);
		const big = centerLines(100, 22, 22);
		// La ligne de base du libellé laisse au moins ses jambages (≈ 0,25 em) et une unité
		// avant le haut du montant (`hanging`).
		for (const [lines, label] of [
			[small, 8],
			[big, 22],
		] as const) {
			expect(lines.amountY - lines.labelY).toBeGreaterThanOrEqual(0.25 * label + 1);
		}
		expect(big.amountY - big.labelY).toBeGreaterThan(small.amountY - small.labelY);
	});

	it('centerSizes : le libellé n’est jamais plus grand que le montant (revue P2, E2-5)', () => {
		const hole = 2 * PIE_GEOMETRY.innerR;
		for (const [label, amount] of [
			['Gesamtaufwand', '-12’345’678.90'],
			['Total expenses', '1’234’567.8901'],
			['Total des dépenses', '0.00'],
			['Totale delle uscite', '999’999’999.99'],
		]) {
			const { labelSize, amountSize } = centerSizes(label, amount, hole);
			expect(amountSize, amount).toBe(centerFontSize(amount, hole));
			expect(labelSize, `${label} / ${amount}`).toBeLessThanOrEqual(amountSize);
			expect(labelSize).toBeGreaterThanOrEqual(CENTER_FONT_MIN);
		}
		// Sans contrainte du montant, le libellé garde sa propre taille.
		expect(centerSizes('Total des dépenses', '0.00', hole).labelSize).toBe(
			centerFontSize('Total des dépenses', hole),
		);
	});

	it('le bloc des deux lignes est centré sur le centre de l’anneau, au modèle de centerLines (0,75 em)', () => {
		for (const [label, amount] of [
			[9, 12],
			[22, 22],
			[8, 8],
		]) {
			const { labelY, amountY } = centerLines(100, label, amount);
			const top = labelY - 0.75 * label;
			const bottom = amountY + 0.75 * amount;
			expect((top + bottom) / 2).toBeCloseTo(100, 6);
		}
	});
});

describe('differentAmounts (34-10, AC-4, P7-F2)', () => {
	it('compare des valeurs, non des chaînes', () => {
		expect(differentAmounts('30', '30.00')).toBe(false);
		expect(differentAmounts('-50', '30')).toBe(true);
		expect(differentAmounts('300.0000', '300')).toBe(false);
	});
});

// Story 95-6 (#1273) — les deux colonnes du total de l'exercice, sur leur propre échelle.
describe('totalBars (95-6, AC3 et AC6)', () => {
	const box = { width: 224, height: 320, marginTop: 28, marginBottom: 28 };
	const plotH = box.height - box.marginTop - box.marginBottom;

	it('deux totaux positifs : la plus grande colonne à hauteur pleine, l’autre au prorata', () => {
		const r = totalBars('1000', '250', box);
		expect(r.revenue.bar!.height).toBeCloseTo(plotH, 6);
		expect(r.expense.bar!.height).toBeCloseTo(plotH / 4, 6);
		expect(r.zeroY).toBeCloseTo(box.height - box.marginBottom, 6);
		expect(r.revenue.bar!.y + r.revenue.bar!.height).toBeCloseTo(r.zeroY, 6);
		expect(r.revenue.below).toBe(false);
		expect(r.isEmpty).toBe(false);
	});

	it('les dépenses plus grandes que les revenus : c’est elles qui ont la pleine hauteur', () => {
		const r = totalBars('100', '400', box);
		expect(r.expense.bar!.height).toBeCloseTo(plotH, 6);
		expect(r.revenue.bar!.height).toBeCloseTo(plotH / 4, 6);
	});

	it('signes opposés : la ligne du zéro entre les deux, chaque hauteur au prorata de l’étendue', () => {
		const r = totalBars('300', '-100', box);
		expect(r.revenue.bar!.height).toBeCloseTo((plotH * 3) / 4, 6);
		expect(r.expense.bar!.height).toBeCloseTo(plotH / 4, 6);
		expect(r.zeroY).toBeCloseTo(box.marginTop + (plotH * 3) / 4, 6);
		expect(r.expense.bar!.y).toBeCloseTo(r.zeroY, 6);
		expect(r.expense.below, 'le montant d’une colonne négative s’écrit sous elle').toBe(true);
		expect(r.revenue.bar!.y + r.revenue.bar!.height).toBeCloseTo(r.zeroY, 6);
	});

	it('deux totaux négatifs : le zéro en haut, les colonnes descendent', () => {
		const r = totalBars('-50', '-200', box);
		expect(r.zeroY).toBeCloseTo(box.marginTop, 6);
		expect(r.expense.bar!.height).toBeCloseTo(plotH, 6);
		expect(r.revenue.bar!.height).toBeCloseTo(plotH / 4, 6);
		expect(r.revenue.below && r.expense.below).toBe(true);
	});

	it('tout à zéro : aucune colonne, aucun quotient par zéro, deux étiquettes au-dessus du zéro', () => {
		const r = totalBars('0', '0.00', box);
		expect(r.revenue.bar).toBeNull();
		expect(r.expense.bar).toBeNull();
		expect(r.isEmpty).toBe(true);
		for (const v of [r.zeroY, r.revenue.labelY, r.expense.labelY]) expect(Number.isFinite(v)).toBe(true);
		expect(r.revenue.labelY).toBeLessThan(r.zeroY);
	});

	it('un seul total nul : pas de colonne de ce côté, l’autre à pleine hauteur', () => {
		const r = totalBars('0', '80', box);
		expect(r.revenue.bar).toBeNull();
		expect(r.expense.bar!.height).toBeCloseTo(plotH, 6);
	});

	it('une fraction de centime et un grand montant passent par big.js', () => {
		const r = totalBars('0.0040', '99999999999999.9999', box);
		expect(r.revenue.bar!.height).toBeGreaterThan(0);
		expect(r.revenue.bar!.height).toBeLessThan(1e-9 * plotH + 1e-6);
		expect(r.expense.bar!.height).toBeCloseTo(plotH, 6);
	});

	it('les deux colonnes tiennent côte à côte dans la largeur, revenus à gauche', () => {
		const r = totalBars('10', '20', box);
		expect(r.revenue.x + r.revenue.width).toBeLessThanOrEqual(r.expense.x + 1e-6);
		expect(r.expense.x + r.expense.width).toBeLessThanOrEqual(box.width + 1e-6);
		expect(r.revenue.x).toBeGreaterThanOrEqual(0);
	});
});
