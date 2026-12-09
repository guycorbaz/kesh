// Story 55-2 (D6, AC-1, AC-16) — le lien de compte des Rapports : `href` exact (sortie de `ledgerHref`,
// inchangée à l'octet, D6), titre, classe `LINK_CLASS`, repli en texte.
//
// ⚠️ Chaque test nomme la mutation qu'il attrape.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from '@testing-library/svelte';
import { createRawSnippet, tick } from 'svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));
// Story 56-1 — le cache des exercices (`at`), lu seulement avec `at`.
const fy = vi.hoisted(() => ({ list: vi.fn() }));
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: fy.list }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { userId: '1', username: 'a', role: 'Admin' } },
}));

import AccountLink from './AccountLink.svelte';
import { LINK_CLASS, LINK_UNDERLINE_CLASS } from '$lib/shared/navigation/link-class';

const TITRE = 'Voir le détail dans le grand livre';

describe('AccountLink (55-2)', () => {
	it('rend le numéro en lien vers le grand livre du compte, sur la période donnée', () => {
		const { getByRole } = render(AccountLink, {
			accountId: 42,
			number: '1020',
			from: '2026-01-01',
			to: '2026-06-30',
			testId: 'lien-1020',
		});
		const a = getByRole('link', { name: '1020' });
		// Mutation : ordre des paramètres, ou une autre fonction que `ledgerHref` → rouge.
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=42&from=2026-01-01&to=2026-06-30');
		expect(a.getAttribute('title')).toBe(TITRE);
		// Mutation : une autre classe que `LINK_CLASS` → rouge.
		expect(a.getAttribute('class')).toBe(LINK_CLASS);
		expect(a.getAttribute('data-testid')).toBe('lien-1020');
	});

	it('la classe à l’octet : le bleu des liens (98-2, D1) et le soulignement léger au repos (D17)', () => {
		// Mutation : `LINK_CLASS` sans `underline` (le lien ne se voit plus sans la couleur) → rouge.
		expect(LINK_CLASS).toBe(
			'text-primary underline decoration-primary/40 underline-offset-2 hover:decoration-current',
		);
		expect(LINK_CLASS.split(' ')).toContain('underline');
		expect(LINK_UNDERLINE_CLASS).toBe('underline decoration-current/40 underline-offset-2 hover:decoration-current');
		expect(LINK_UNDERLINE_CLASS.split(' ')).toContain('underline');
	});

	it('sans compte (`accountId` nul) : le numéro en texte, sans lien', () => {
		const { queryByRole, getByTestId } = render(AccountLink, {
			accountId: null,
			number: '9999',
			from: '2026-01-01',
			to: '2026-12-31',
			testId: 't',
		});
		// Mutation : lien rendu quand même → rouge.
		expect(queryByRole('link')).toBeNull();
		expect(getByTestId('t').textContent).toBe('9999');
	});

	it('`linked={false}` : le numéro en texte, même avec un compte', () => {
		const { queryByRole, container } = render(AccountLink, {
			accountId: 7,
			number: '1020',
			from: '2026-01-01',
			to: '2026-12-31',
			linked: false,
		});
		expect(queryByRole('link')).toBeNull();
		expect(container.textContent).toBe('1020');
	});
});

// Story 56-1 (D1, D3, AC-3, AC-7) — les cinq propriétés ajoutées.
describe('AccountLink (56-1)', () => {
	it('`entryId` : `&entryId=` en fin, et le titre de l’écriture', () => {
		const { getByRole } = render(AccountLink, { accountId: 5, number: '1020', from: '2026-01-01', to: '2026-12-31', entryId: 42 });
		const a = getByRole('link', { name: '1020' });
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=5&from=2026-01-01&to=2026-12-31&entryId=42');
		expect(a.getAttribute('title')).toBe('Voir cette écriture dans le grand livre');
	});

	it('`label` et `linkClass` : le texte et la classe du lien', () => {
		const { getByRole } = render(AccountLink, {
			accountId: 5,
			label: '1020 Banque',
			linkClass: 'x-lien',
			from: '2026-01-01',
			to: '2026-12-31',
		});
		expect(getByRole('link', { name: '1020 Banque' }).getAttribute('class')).toBe('x-lien');
	});

	it('`at`, tant que la période n’est pas résolue : le libellé en texte ; puis le lien', async () => {
		fy.list.mockResolvedValue([{ id: 3, name: 'E', startDate: '2025-07-01', endDate: '2026-06-30' }]);
		const { queryByRole, findByRole, getByText } = render(AccountLink, { accountId: 5, number: '1020', at: { fiscalYearId: 3 } });
		expect(queryByRole('link')).toBeNull();
		expect(getByText('1020').tagName).toBe('SPAN');
		const a = await findByRole('link', { name: '1020' });
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=5&from=2025-07-01&to=2026-06-30');
	});

	it('sans `at`, le cache des exercices n’est pas lu', () => {
		fy.list.mockClear();
		render(AccountLink, { accountId: 5, number: '1020', from: '2026-01-01', to: '2026-12-31' });
		expect(fy.list).not.toHaveBeenCalled();
	});

	/** Un contenu mis en forme, comme le passerait une vue (`children`). */
	const contenu = () =>
		createRawSnippet(() => ({ render: () => '<strong data-testid="contenu">1020 Banque</strong>' }));

	it('`children` dans le lien : le contenu mis en forme, la classe et le `data-testid` du lien', () => {
		const { getByRole, getByTestId } = render(AccountLink, {
			accountId: 5,
			children: contenu(),
			linkClass: 'x-lien',
			from: '2026-01-01',
			to: '2026-12-31',
			testId: 'lien',
		});
		const a = getByRole('link', { name: '1020 Banque' });
		// Revue de code P1, R1-2. Mutation : `{text}` à la place de `children` dans `<a>` → texte vide, rouge.
		expect(a.querySelector('strong[data-testid="contenu"]')).not.toBeNull();
		expect(a.getAttribute('class')).toBe('x-lien');
		expect(a.getAttribute('data-testid')).toBe('lien');
		expect(getByTestId('lien').tagName).toBe('A');
	});

	it('`children` en repli, sans compte : le contenu mis en forme sans `<a>`, ni classe de lien', () => {
		const { queryByRole, getByTestId } = render(AccountLink, {
			accountId: null,
			children: contenu(),
			from: '2026-01-01',
			to: '2026-12-31',
			testId: 'repli',
		});
		// Mutation : le repli `{text}` à la place de `children` → contenu perdu, rouge.
		expect(queryByRole('link')).toBeNull();
		const span = getByTestId('repli');
		expect(span.tagName).toBe('SPAN');
		expect(span.getAttribute('class')).toBeNull();
		expect(span.querySelector('strong[data-testid="contenu"]')?.textContent).toBe('1020 Banque');
	});

	it('`children` en repli, `at` qui ne se résout pas : le contenu mis en forme sans `<a>`', async () => {
		fy.list.mockResolvedValue([{ id: 3, name: 'E', startDate: '2025-07-01', endDate: '2026-06-30' }]);
		const { queryByRole, getByTestId } = render(AccountLink, {
			accountId: 5,
			children: contenu(),
			at: { fiscalYearId: 99 },
			testId: 'repli',
		});
		await new Promise((r) => setTimeout(r, 0));
		await tick();
		expect(queryByRole('link')).toBeNull();
		expect(getByTestId('repli').tagName).toBe('SPAN');
		expect(getByTestId('contenu').textContent).toBe('1020 Banque');
	});

	it('`entryId` qui n’est pas un entier positif : ni écriture dans l’adresse, ni titre d’écriture', () => {
		for (const entryId of [0, -1, 1.5]) {
			const { getByRole, unmount } = render(AccountLink, {
				accountId: 5,
				number: '1020',
				from: '2026-01-01',
				to: '2026-12-31',
				entryId,
			});
			const a = getByRole('link', { name: '1020' });
			expect(a.getAttribute('href')).not.toContain('entryId');
			// Revue de code P1, R1-7. Mutation : titre choisi sur `entryId != null` → titre d'écriture, rouge.
			expect(a.getAttribute('title')).toBe(TITRE);
			unmount();
		}
	});
});

// Story 56-5 (AC-9, D14) — `hideUnresolved` : sans période résolue, en échec, ou sans compte, rien n'est rendu.
describe('AccountLink (56-5, `hideUnresolved`)', () => {
	beforeEach(async () => {
		(await import('./link-period')).resetLinkPeriodCache();
	});

	it('`hideUnresolved` : rien en repli (sans compte), ni lien ni texte', () => {
		const { container, queryByTestId } = render(AccountLink, {
			accountId: null,
			number: '1020',
			from: '2026-01-01',
			to: '2026-12-31',
			hideUnresolved: true,
			testId: 't',
		});
		expect(queryByTestId('t')).toBeNull();
		expect(container.textContent?.trim()).toBe('');
	});

	it('`hideUnresolved` : rien tant que `at` n’est pas résolu', () => {
		fy.list.mockImplementation(() => new Promise(() => {}));
		const { container } = render(AccountLink, { accountId: 5, number: '1020', at: { fiscalYearId: 3 }, hideUnresolved: true });
		expect(container.textContent?.trim()).toBe('');
	});

	it('sans `hideUnresolved` : le repli en texte d’aujourd’hui (mutation : défaut à vrai → rouge)', () => {
		const { getByTestId } = render(AccountLink, {
			accountId: null,
			number: '1020',
			from: '2026-01-01',
			to: '2026-12-31',
			testId: 't',
		});
		expect(getByTestId('t').tagName).toBe('SPAN');
		expect(getByTestId('t').textContent).toBe('1020');
	});

	it('`hideUnresolved` ne change rien au lien résolu', () => {
		const { getByRole } = render(AccountLink, {
			accountId: 5,
			number: '1020',
			from: '2026-01-01',
			to: '2026-12-31',
			hideUnresolved: true,
		});
		expect(getByRole('link', { name: '1020' }).getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=5&from=2026-01-01&to=2026-12-31',
		);
	});

	it('74-4a (AC-10) : `newTab` ajoute `target`, `rel` et la mention lue ; sans, rendu inchangé', () => {
		const { getByTestId } = render(AccountLink, {
			accountId: 5,
			label: 'Ouvrir le grand livre',
			from: '2026-01-01',
			to: '2026-06-30',
			newTab: true,
			testId: 'nt',
		});
		const a = getByTestId('nt');
		expect(a.getAttribute('target')).toBe('_blank');
		expect(a.getAttribute('rel')).toBe('noopener');
		expect(a.querySelector('.sr-only')).not.toBeNull();
		const b = render(AccountLink, { accountId: 5, number: '1020', from: '2026-01-01', to: '2026-06-30', testId: 'sans' });
		const c = b.getByTestId('sans');
		expect(c.hasAttribute('target')).toBe(false);
		expect(c.hasAttribute('rel')).toBe(false);
		expect(c.textContent).toBe('1020');
	});
});
