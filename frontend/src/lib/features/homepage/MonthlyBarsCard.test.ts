// Story 95-6 (#1273, #1155) — le total de l'exercice à droite du graphique mensuel, et le
// montant d'une barre au survol. i18nMsg est mocké pour renvoyer le fallback interpolé.
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';
import Big from 'big.js';
import { tick } from 'svelte';

const { goto } = vi.hoisted(() => ({ goto: vi.fn() }));
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_m, k) => String(args?.[k] ?? '')),
	i18nLocale: () => 'fr-CH',
}));

import MonthlyBarsCard from './MonthlyBarsCard.svelte';
import { BAR_EXPENSE, BAR_REVENUE, chartAmount } from './homepage-charts';
import type { HomepageSummary } from './homepage-summary.api';

type Open = Extract<HomepageSummary, { state: 'open' }>;

function months(amounts: Array<[string, string]>, year = 2026) {
	return amounts.map(([revenues, expenses], i) => {
		const m = String((i % 12) + 1).padStart(2, '0');
		const y = year + Math.floor(i / 12);
		return { month: `${y}-${m}`, from: `${y}-${m}-01`, to: `${y}-${m}-28`, revenues, expenses };
	});
}

function sum(amounts: Array<[string, string]>, col: 0 | 1): string {
	return amounts.reduce((acc, a) => acc.plus(a[col]), new Big(0)).toString();
}

function summaryOf(amounts: Array<[string, string]>, name = 'Exercice 2026'): Open {
	return {
		state: 'open',
		asOf: '2026-11-06',
		fiscalYear: { id: 3, name, startDate: '2026-01-01', endDate: '2026-12-31' },
		months: months(amounts),
		totalRevenues: sum(amounts, 0),
		totalExpenses: sum(amounts, 1),
		expensePosts: [],
		otherExpenses: null,
		expensePostsBase: '0',
		creditBalanceExpenseAccounts: 0,
	} as Open;
}

const sample: Array<[string, string]> = [
	['1000', '300'],
	['1200', '0'],
	['0', '-80'],
	['50', '40'],
];

const text = (id: string) => screen.getByTestId(id).textContent?.trim();
const zone = (month: string, kind: 'revenue' | 'expense') =>
	document.querySelector(`[data-testid="homepage-chart-month-mark"][data-month="${month}"] [data-zone="${kind}"]`)!;
const bar = (month: string, kind: 'revenue' | 'expense') =>
	document.querySelector(`[data-month="${month}"] [data-bar="${kind}"]`);

beforeEach(() => goto.mockReset());

describe('le total de l’exercice (#1273, AC1, AC2, AC4, AC8)', () => {
	it('AC1, AC2 : deux colonnes, revenus verts à gauche, dépenses rouges à droite, avec leurs montants', () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		const rev = screen.getByTestId('homepage-total-column-revenue');
		const exp = screen.getByTestId('homepage-total-column-expense');
		expect(rev.getAttribute('fill')).toBe(BAR_REVENUE.color);
		expect(exp.getAttribute('fill')).toBe(BAR_EXPENSE.color);
		expect(Number(rev.getAttribute('x'))).toBeLessThan(Number(exp.getAttribute('x')));
		expect(text('homepage-total-amount-revenue')).toBe('2’250.00');
		expect(text('homepage-total-amount-expense')).toBe('260.00');
		// Ces deux montants seulement : ni résultat ni différence.
		const all = screen.getByTestId('homepage-total-summary').textContent ?? '';
		expect(all).not.toContain('1’990.00');
	});

	it('AC4 : les deux montants égalent la somme des mois du tableau (un avoir, un mois à zéro)', () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		const rows = Array.from(document.querySelectorAll('tbody tr'));
		const rev = rows.reduce((a, r) => a.plus(r.getAttribute('data-revenues')!), new Big(0));
		const exp = rows.reduce((a, r) => a.plus(r.getAttribute('data-expenses')!), new Big(0));
		expect(text('homepage-total-amount-revenue')).toBe(chartAmount(rev.toString()));
		expect(text('homepage-total-amount-expense')).toBe(chartAmount(exp.toString()));
	});

	it('M1 : l’intitulé « Total de l’exercice » est écrit au-dessus des deux barres, sans être lu deux fois', () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample), fiscalYearLabel: '2026' });
		const heading = screen.getByTestId('homepage-total-heading');
		expect(heading.textContent?.trim()).toBe('Total de l’exercice');
		const svg = screen.getByTestId('homepage-total-summary');
		// L'intitulé précède l'image dans le document.
		expect(heading.compareDocumentPosition(svg) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		// Il nomme l'image et se cache aux technologies d'assistance : une seule lecture.
		expect(heading.getAttribute('aria-hidden')).toBe('true');
		expect(svg.getAttribute('aria-labelledby')).toContain(heading.id);
		// Le nom calculé, tel qu'un lecteur d'écran le reçoit : l'intitulé, puis la description, une fois chacun.
		expect(screen.getByRole('img', { name: /^Total de l’exercice 2026 : total de l’exercice, revenus .+, dépenses .+\.$/ })).toBe(svg);
		expect(svg.querySelector('title')).toBeNull();
		// Le texte n'existe qu'une fois dans le résumé (ni dans la description, ni en `<title>`).
		expect(svg.querySelector('desc')?.textContent).not.toMatch(/^Total de l’exercice$/);
	});

	it('AC8 : le résumé est une image nommée, qui porte l’exercice et les deux montants', () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample), fiscalYearLabel: '2026 (Clôturé)' });
		const svg = screen.getByTestId('homepage-total-summary');
		expect(svg.getAttribute('role')).toBe('img');
		const ids = (svg.getAttribute('aria-labelledby') ?? '').split(' ');
		expect(ids).toHaveLength(2);
		// Le nom commence par l'intitulé visible (caché aux lecteurs d'écran), puis la description.
		expect(document.getElementById(ids[0])?.getAttribute('data-testid')).toBe('homepage-total-heading');
		const desc = svg.querySelector(`[id="${ids[1]}"]`)!;
		expect(desc.tagName.toLowerCase()).toBe('desc');
		for (const part of ['2026 (Clôturé)', '2’250.00', '260.00']) expect(desc.textContent).toContain(part);
		expect(svg.querySelectorAll('a, [tabindex], button')).toHaveLength(0);
		// Les identifiants ne se confondent pas avec ceux du graphique mensuel.
		const other = document.querySelector('svg[aria-labelledby="homepage-bars-title homepage-bars-desc"]')!;
		expect(other).not.toBeNull();
		expect(ids).not.toEqual(['homepage-bars-title', 'homepage-bars-desc']);
	});

	it('AC3 : le résumé a sa propre échelle, sans rapport avec celle des barres mensuelles', () => {
		render(MonthlyBarsCard, { summary: summaryOf([['10', '5'], ['10', '5']]) });
		const rev = Number(screen.getByTestId('homepage-total-column-revenue').getAttribute('height'));
		const exp = Number(screen.getByTestId('homepage-total-column-expense').getAttribute('height'));
		expect(rev / exp).toBeCloseTo(2, 6);
		// La plus grande colonne prend toute la hauteur du résumé, quelle que soit l'échelle des barres.
		const svg = screen.getByTestId('homepage-total-summary');
		expect(Number(svg.getAttribute('viewBox')!.split(' ')[3])).toBeGreaterThan(rev);
	});

	it('AC6 : un total négatif : colonne sous le zéro, montant écrit sous elle', () => {
		render(MonthlyBarsCard, { summary: summaryOf([['100', '-50']]) });
		const exp = screen.getByTestId('homepage-total-column-expense');
		const rev = screen.getByTestId('homepage-total-column-revenue');
		expect(Number(exp.getAttribute('y'))).toBeCloseTo(
			Number(rev.getAttribute('y')) + Number(rev.getAttribute('height')),
			6,
		);
		expect(text('homepage-total-amount-expense')).toBe('-50.00');
		const label = screen.getByTestId('homepage-total-amount-expense');
		expect(Number(label.getAttribute('y'))).toBeGreaterThan(
			Number(exp.getAttribute('y')) + Number(exp.getAttribute('height')) - 1e-6,
		);
	});

	it('AC6 : tout à zéro : deux 0.00, aucune colonne', () => {
		render(MonthlyBarsCard, { summary: summaryOf([['0', '0'], ['0', '0']]) });
		expect(text('homepage-total-amount-revenue')).toBe('0.00');
		expect(text('homepage-total-amount-expense')).toBe('0.00');
		expect(screen.queryByTestId('homepage-total-column-revenue')).toBeNull();
		expect(screen.queryByTestId('homepage-total-column-expense')).toBeNull();
	});

	it('AC6 : un seul mois, une fraction de centime à quatre décimales', () => {
		render(MonthlyBarsCard, { summary: summaryOf([['0.0040', '12.5']]) });
		expect(text('homepage-total-amount-revenue')).toBe('0.0040');
		expect(text('homepage-total-amount-expense')).toBe('12.50');
	});

	it('AC6 : plus de douze mois : carte pleine largeur, le résumé reste dans la carte', () => {
		const many = Array.from({ length: 14 }, (): [string, string] => ['100', '40']);
		render(MonthlyBarsCard, { summary: summaryOf(many) });
		const card = screen.getByTestId('homepage-card-monthly-bars');
		expect(card.className).toContain('min-[1440px]:col-span-3');
		expect(card.contains(screen.getByTestId('homepage-total-summary'))).toBe(true);
		expect(text('homepage-total-amount-revenue')).toBe('1’400.00');
	});

	it('AC5 : douze mois ou moins : deux tiers de la grille à trois colonnes dès 1440 px', () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		const card = screen.getByTestId('homepage-card-monthly-bars');
		expect(card.className).toContain('min-[1440px]:col-span-2');
		expect(card.className).not.toContain('col-span-3');
	});

	it('AC7 : l’exercice affiché change, le total change avec lui (rerender sur la carte montée)', async () => {
		const r = render(MonthlyBarsCard, { summary: summaryOf(sample) });
		expect(text('homepage-total-amount-revenue')).toBe('2’250.00');
		await r.rerender({ summary: summaryOf([['5000', '10']], 'Exercice 2025') });
		expect(text('homepage-total-amount-revenue')).toBe('5’000.00');
		expect(text('homepage-total-amount-expense')).toBe('10.00');
	});
});

describe('le survol d’une barre (#1155, AC9, AC11, AC12)', () => {
	it('AC9 : viser la demi-zone des revenus accentue la barre des revenus et écrit son montant', async () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		expect(text('homepage-chart-hover-amount')).toBe('');
		await fireEvent.pointerEnter(zone('2026-01', 'revenue'));
		expect(bar('2026-01', 'revenue')!.getAttribute('data-highlighted')).toBe('true');
		expect(bar('2026-01', 'expense')!.getAttribute('data-dimmed')).toBe('true');
		expect(bar('2026-02', 'revenue')!.getAttribute('data-dimmed')).toBe('true');
		expect(document.querySelectorAll('[data-highlighted="true"]')).toHaveLength(1);
		expect(text('homepage-chart-hover-amount')).toBe('janv. 2026 : revenus 1’000.00');
	});

	it('AC9 : la demi-zone des dépenses accentue la barre des dépenses', async () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		await fireEvent.pointerEnter(zone('2026-04', 'expense'));
		expect(bar('2026-04', 'expense')!.getAttribute('data-highlighted')).toBe('true');
		expect(bar('2026-04', 'revenue')!.getAttribute('data-highlighted')).toBeNull();
		expect(text('homepage-chart-hover-amount')).toBe('avr. 2026 : dépenses 40.00');
	});

	it('AC9 : quitter la zone efface la mise en évidence et le montant', async () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		await fireEvent.pointerEnter(zone('2026-01', 'revenue'));
		await fireEvent.pointerLeave(zone('2026-01', 'revenue'));
		expect(document.querySelector('[data-highlighted]')).toBeNull();
		expect(document.querySelector('[data-dimmed]')).toBeNull();
		expect(text('homepage-chart-hover-amount')).toBe('');
	});

	it('AC9 : passer d’une demi-zone à l’autre déplace la mise en évidence', async () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		await fireEvent.pointerEnter(zone('2026-01', 'revenue'));
		await fireEvent.pointerLeave(zone('2026-01', 'revenue'));
		await fireEvent.pointerEnter(zone('2026-01', 'expense'));
		expect(document.querySelectorAll('[data-highlighted="true"]')).toHaveLength(1);
		expect(bar('2026-01', 'expense')!.getAttribute('data-highlighted')).toBe('true');
	});

	it('AC9 : un montant nul se vise, écrit 0.00, et n’accentue ni n’estompe aucune barre', async () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		expect(bar('2026-02', 'expense')).toBeNull();
		await fireEvent.pointerEnter(zone('2026-02', 'expense'));
		expect(text('homepage-chart-hover-amount')).toBe('févr. 2026 : dépenses 0.00');
		expect(document.querySelector('[data-highlighted]')).toBeNull();
		expect(document.querySelector('[data-dimmed]')).toBeNull();
	});

	it('AC9 : une barre de moins d’un pixel se vise par sa demi-zone, sur toute la hauteur du graphique', async () => {
		render(MonthlyBarsCard, { summary: summaryOf([['50', '0'], ['20000', '0']]) });
		const tiny = bar('2026-01', 'revenue')!;
		expect(Number(tiny.getAttribute('height'))).toBeLessThan(1);
		const z = zone('2026-01', 'revenue');
		const big = zone('2026-02', 'revenue');
		expect(Number(z.getAttribute('height'))).toBeGreaterThan(100);
		expect(z.getAttribute('height')).toBe(big.getAttribute('height'));
		expect(z.getAttribute('y')).toBe(big.getAttribute('y'));
		await fireEvent.pointerEnter(z);
		expect(tiny.getAttribute('data-highlighted')).toBe('true');
		expect(text('homepage-chart-hover-amount')).toBe('janv. 2026 : revenus 50.00');
	});

	it('AC9 : les deux demi-zones d’un mois se partagent sa largeur, revenus à gauche', () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		const r = zone('2026-01', 'revenue');
		const e = zone('2026-01', 'expense');
		const next = zone('2026-02', 'revenue');
		expect(Number(r.getAttribute('width'))).toBeCloseTo(Number(e.getAttribute('width')), 6);
		expect(Number(r.getAttribute('x')) + Number(r.getAttribute('width'))).toBeCloseTo(Number(e.getAttribute('x')), 6);
		expect(Number(e.getAttribute('x')) + Number(e.getAttribute('width'))).toBeCloseTo(Number(next.getAttribute('x')), 6);
	});

	it('AC9 : un clic sur la zone ouvre toujours les écritures du mois', async () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		await fireEvent.click(zone('2026-02', 'expense'));
		expect(goto).toHaveBeenCalledTimes(1);
		expect(goto.mock.calls[0][0]).toBe('/journal-entries?dateFrom=2026-02-01&dateTo=2026-02-28');
	});

	it('C-3 : le <title> natif des mois est retiré, le nom du graphique et sa description restent', () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		for (const mark of screen.getAllByTestId('homepage-chart-month-mark')) {
			expect(mark.querySelector('title')).toBeNull();
		}
		expect(document.getElementById('homepage-bars-title')).not.toBeNull();
		expect(document.getElementById('homepage-bars-desc')).not.toBeNull();
		// Un `<title>` enfant direct du svg est l'infobulle native (L2) : ni le graphique ni le résumé n'en portent.
		for (const svg of document.querySelectorAll('svg[role="img"]')) expect(svg.querySelector(':scope > title')).toBeNull();
	});

	it('AC10 : l’image n’offre toujours aucun arrêt de tabulation', () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		for (const svg of document.querySelectorAll('svg[role="img"]')) {
			expect(svg.querySelectorAll('a, [tabindex], button')).toHaveLength(0);
		}
	});

	it('AC11 : un toucher ne met rien en évidence (il ouvre le mois)', async () => {
		render(MonthlyBarsCard, { summary: summaryOf(sample) });
		const ev = new Event('pointerenter');
		Object.defineProperty(ev, 'pointerType', { value: 'touch' });
		zone('2026-01', 'revenue').dispatchEvent(ev);
		await tick();
		expect(document.querySelector('[data-highlighted]')).toBeNull();
		expect(text('homepage-chart-hover-amount')).toBe('');
		// Témoin : le même geste à la souris, lui, met la barre en évidence.
		const mouse = new Event('pointerenter');
		Object.defineProperty(mouse, 'pointerType', { value: 'mouse' });
		zone('2026-01', 'revenue').dispatchEvent(mouse);
		await tick();
		expect(document.querySelector('[data-highlighted="true"]')).not.toBeNull();
	});

	it('AC12 : quand l’exercice affiché change, rien n’est mis en évidence sur le nouveau (rerender)', async () => {
		const r = render(MonthlyBarsCard, { summary: summaryOf(sample) });
		await fireEvent.pointerEnter(zone('2026-01', 'revenue'));
		expect(document.querySelector('[data-highlighted="true"]')).not.toBeNull();
		await r.rerender({ summary: summaryOf([['700', '20'], ['30', '1']], 'Exercice 2025') });
		expect(document.querySelector('[data-highlighted]')).toBeNull();
		expect(document.querySelector('[data-dimmed]')).toBeNull();
		expect(text('homepage-chart-hover-amount')).toBe('');
	});
});
