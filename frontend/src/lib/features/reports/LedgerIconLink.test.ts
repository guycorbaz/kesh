// Story 56-5 (AC-9, D14) — l'icône « Grand livre » à côté d'un champ : un `AccountLink` dont le contenu est
// l'icône et un texte `sr-only`, rien tant que la période n'est pas résolue, en échec, ou sans compte.
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from '@testing-library/svelte';
import { tick } from 'svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
const fy = vi.hoisted(() => ({ list: vi.fn() }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: fy.list }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Admin' } },
}));

const api = vi.hoisted(() => ({ getAccountSummary: vi.fn() }));
vi.mock('./reports.api', async (importOriginal) => {
	const orig = await importOriginal<typeof import('./reports.api')>();
	return { ...orig, getAccountSummary: api.getAccountSummary };
});

import LedgerIconLink from './LedgerIconLink.svelte';
import { resetLinkPeriodCache } from './link-period';

const NOM = 'Voir le détail dans le grand livre';
/** Les icônes hors du bouton de la bulle « i » (74-4a). */
const iconesHorsBulle = (c: HTMLElement) => [...c.querySelectorAll('svg')].filter((n) => !n.closest('button')).length;

const pause = async () => {
	await new Promise((r) => setTimeout(r, 0));
	await tick();
};

beforeEach(() => {
	resetLinkPeriodCache();
	fy.list.mockReset();
});

describe('LedgerIconLink (56-5, AC-9)', () => {
	it('`from`/`to` : le lien du grand livre du compte, nom accessible par le texte `sr-only`, icône cachée', () => {
		const { getByRole, getByTestId } = render(LedgerIconLink, {
			accountId: 42,
			from: '2026-01-01',
			to: '2026-06-30',
			testId: 'icone',
		});
		const a = getByRole('link', { name: NOM });
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=42&from=2026-01-01&to=2026-06-30');
		expect(getByTestId('icone')).toBe(a);
		// Le `title` d'`AccountLink`, inchangé.
		expect(a.getAttribute('title')).toBe(NOM);
		const sr = a.querySelector('.sr-only');
		expect(sr?.textContent).toBe(NOM);
		const svg = a.querySelector('svg');
		// Mutation : icône sans `aria-hidden` → rouge.
		expect(svg?.getAttribute('aria-hidden')).toBe('true');
		// Cible de 24 × 24 px au moins, anneau de focus visible (WCAG 2.5.8, 2.4.7).
		const cls = a.getAttribute('class') ?? '';
		for (const c of ['inline-flex', 'h-6', 'w-6', 'focus-visible:ring-2']) expect(cls.split(' ')).toContain(c);
	});

	it('`at` : rien avant la résolution, puis le lien sur l’exercice résolu', async () => {
		let resolve: (v: unknown) => void = () => {};
		fy.list.mockImplementation(() => new Promise((r) => (resolve = r)));
		const { container, findByRole } = render(LedgerIconLink, { accountId: 5, at: { fiscalYearId: 3 } });
		// Mutation : `hideUnresolved` non passé → l'icône inerte en `<span>`, rouge.
		expect(container.querySelector('a')).toBeNull();
		// 74-4a : la seule icône rendue est celle de la bulle « i », dans son bouton ; l'icône « Grand livre »
		// n'est pas rendue inerte.
		expect(iconesHorsBulle(container)).toBe(0);
		expect(container.textContent?.trim()).toBe('');
		resolve([{ id: 3, name: 'E', startDate: '2025-07-01', endDate: '2026-06-30' }]);
		const a = await findByRole('link', { name: NOM });
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=5&from=2025-07-01&to=2026-06-30');
	});

	it('`at` en échec ou non résolu : rien', async () => {
		fy.list.mockResolvedValue([{ id: 3, name: 'E', startDate: '2025-07-01', endDate: '2026-06-30' }]);
		const { container } = render(LedgerIconLink, { accountId: 5, at: { fiscalYearId: 99 } });
		await pause();
		await pause();
		expect(container.querySelector('a')).toBeNull();
		expect(iconesHorsBulle(container)).toBe(0);
	});

	it('sans compte (`null`, `undefined`) : rien, même avec une période', () => {
		for (const accountId of [null, undefined]) {
			const { container, unmount } = render(LedgerIconLink, { accountId, from: '2026-01-01', to: '2026-12-31' });
			// Mutation : `accountId ?? 0` → un lien vers le compte 0, rouge.
			expect(container.querySelector('a')).toBeNull();
			expect(container.querySelector('svg')).toBeNull();
			unmount();
		}
	});

	describe('74-4a (AC-11) — la bulle « i » suit l’icône', () => {
		const ouvrir = async (testId: string) => {
			api.getAccountSummary.mockReset();
			api.getAccountSummary.mockRejectedValue(new Error('hors sujet'));
			const { getByTestId } = await import('@testing-library/svelte').then((m) => m.screen);
			const btn = getByTestId(testId);
			btn.click();
			await pause();
			return btn;
		};

		it('`from`/`to` : la « i » après le lien, date = `to`, survol générique (écart C-744-11)', async () => {
			const { container } = render(LedgerIconLink, { accountId: 42, from: '2026-01-01', to: '2026-06-30', testId: 'ic' });
			const btn = await ouvrir('ic-info');
			expect(container.querySelector('a')?.nextElementSibling).toBe(btn);
			expect(btn.getAttribute('title')).toBe('Informations sur le compte');
			// Mutation : date = début de la période → rouge.
			expect(api.getAccountSummary).toHaveBeenLastCalledWith(42, '2026-06-30');
		});

		it('`at: { date }` : cette date ; `at: { today }` : le jour (aucune date envoyée)', async () => {
			fy.list.mockResolvedValue([]);
			render(LedgerIconLink, { accountId: 7, at: { date: '2026-03-15' }, testId: 'd' });
			await ouvrir('d-info');
			expect(api.getAccountSummary).toHaveBeenLastCalledWith(7, '2026-03-15');
			render(LedgerIconLink, { accountId: 8, at: { today: true }, testId: 't' });
			await ouvrir('t-info');
			expect(api.getAccountSummary).toHaveBeenLastCalledWith(8, undefined);
		});

		it('sans compte : aucune « i »', () => {
			// Mutation : « i » rendue sans compte → rouge.
			const { container } = render(LedgerIconLink, { accountId: null, from: '2026-01-01', to: '2026-06-30' });
			expect(container.querySelector('button')).toBeNull();
		});
	});
});
