// Story 56-5 (AC-2 BE2, AC-8 ; D4 récrite) — la pièce d'une ligne du Grand livre ouvre l'écriture sur sa
// ligne ; au clic sans modificateur, la vue remplace d'abord l'adresse par la même, `entryId` égal à
// l'écriture de cette pièce, PUIS navigue vers l'écriture ; à l'arrivée sur un Grand livre surligné, le focus
// va au lien de la pièce. ⚠️ Chaque test nomme la mutation qu'il attrape.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(args?.[k] ?? '')),
}));
const nav = vi.hoisted(() => ({
	url: new URL('http://localhost/reports?tab=general-ledger&accountId=7&from=2026-01-01&to=2026-12-31'),
	goto: vi.fn(),
}));
vi.mock('$app/state', () => ({
	navigating: navigatingState,
	page: {
		get url() {
			return nav.url;
		},
	},
}));
vi.mock('$app/navigation', () => ({ goto: nav.goto }));

import { navigatingState } from './navigating.test-helper.svelte';
import GeneralLedgerView from './GeneralLedgerView.svelte';
import type { GeneralLedgerDto, LedgerLine, LedgerSection } from './reports.types';

function line(id: number, entryId: number, over: Partial<LedgerLine> = {}): LedgerLine {
	return {
		lineId: id,
		entryId,
		entryDate: '2026-03-04',
		fiscalYearId: 1,
		fiscalYearName: 'Exercice 2026',
		entryNumber: entryId + 100,
		journal: 'OD',
		description: `Écriture ${entryId}`,
		counterpart: ['6000'],
		debit: '1.00',
		credit: '0.00',
		runningBalance: '1.00',
		letteringCode: null,
		...over,
	};
}
function section(lines: LedgerLine[], over: Partial<LedgerSection> = {}): LedgerSection {
	return {
		accountId: 7,
		accountNumber: '1020',
		accountName: 'Banque',
		accountType: 'Asset',
		active: true,
		balanceSide: 'debit',
		opening: '0.00',
		lines,
		totalDebit: '0.00',
		totalCredit: '0.00',
		closing: '0.00',
		unnaturalBalance: false,
		fiscalYearBreaks: [],
		lineCount: lines.length,
		offset: 0,
		...over,
	};
}
const dto = (sections: LedgerSection[]): GeneralLedgerDto => ({ period: { from: '2026-01-01', to: '2026-12-31' }, sections });
const pause = () => new Promise((r) => setTimeout(r, 0));
const BASE = 'tab=general-ledger&accountId=7&from=2026-01-01&to=2026-12-31';

beforeEach(() => {
	navigatingState.type = null;
	nav.url = new URL(`http://localhost/reports?${BASE}`);
	nav.goto.mockReset();
	(Element.prototype as unknown as { scrollIntoView: unknown }).scrollIntoView = vi.fn();
});

describe('56-5 — la pièce ouvre l’écriture sur sa ligne (AC-2, BE2)', () => {
	it('lien `ledger-piece-link-{lineId}` vers `/journal-entries/{entryId}?lineId={lineId}`, texte de `piece()`', () => {
		const r = render(GeneralLedgerView, { dto: dto([section([line(31, 9)])]) });
		const a = r.getByTestId('ledger-piece-link-31');
		// Mutation : `lineId` non passé → rouge.
		expect(a.getAttribute('href')).toBe('/journal-entries/9?lineId=31');
		expect(a.textContent).toBe('109');
		expect(a.closest('td')?.className).toContain('font-mono');
	});

	it('période sur deux exercices : le texte préfixé de l’exercice, l’adresse inchangée', () => {
		const s = section([line(31, 9)], {
			fiscalYearBreaks: [{ date: '2026-06-30', closingFiscalYearId: 1, closingBalance: '0.00' }] as never,
		});
		const r = render(GeneralLedgerView, { dto: dto([s]) });
		expect(r.getByTestId('ledger-piece-link-31').textContent).toBe('Exercice 2026/109');
	});
});

describe('56-5 — ouvrir une pièce : l’adresse remplacée, puis l’écriture (AC-8)', () => {
	it('clic sans modificateur : `goto` remplaçant (même adresse, `entryId` de la pièce), PUIS `goto(href)` après sa résolution', async () => {
		const ordre: string[] = [];
		let resoudre!: () => void;
		nav.goto.mockImplementation((u: string) => {
			ordre.push(`début ${u}`);
			if (ordre.length === 1) return new Promise<void>((res) => (resoudre = () => (ordre.push('fin 1'), res())));
			return Promise.resolve();
		});
		const r = render(GeneralLedgerView, { dto: dto([section([line(30, 8), line(31, 9)])]) });
		const a = r.getByTestId('ledger-piece-link-31');
		const ev = new MouseEvent('click', { bubbles: true, cancelable: true, button: 0 });
		a.dispatchEvent(ev);
		// La navigation par défaut est empêchée : c'est la vue qui navigue.
		expect(ev.defaultPrevented).toBe(true);
		await pause();
		// Mutation : les deux `goto` dans la même tâche (sans `await`) → le second part avant la fin du premier.
		expect(nav.goto).toHaveBeenCalledTimes(1);
		expect(nav.goto.mock.calls[0][0]).toBe(`/reports?${BASE}&entryId=9`);
		expect(nav.goto.mock.calls[0][1]).toEqual({ replaceState: true, keepFocus: true, noScroll: true });
		resoudre();
		await pause();
		expect(nav.goto).toHaveBeenCalledTimes(2);
		expect(ordre).toEqual([`début /reports?${BASE}&entryId=9`, 'fin 1', 'début /journal-entries/9?lineId=31']);
		// Le second : une navigation qui empile (aucune option de remplacement).
		expect(nav.goto.mock.calls[1][1]).toBeUndefined();
	});

	it('adresse déjà surlignée sur une autre écriture : seul `entryId` change, les autres paramètres gardent leur ordre', async () => {
		nav.url = new URL(`http://localhost/reports?${BASE}&includeZero=1&entryId=8`);
		nav.goto.mockResolvedValue(undefined);
		const r = render(GeneralLedgerView, { dto: dto([section([line(30, 8), line(31, 9)])]) });
		await fireEvent.click(r.getByTestId('ledger-piece-link-31'));
		await pause();
		expect(nav.goto.mock.calls[0][0]).toBe(`/reports?${BASE}&includeZero=1&entryId=9`);
	});

	it('avec un modificateur (Ctrl, Maj, Méta, Alt) ou un autre bouton : aucun `goto`, le navigateur fait ce qu’il fait d’un lien', async () => {
		const r = render(GeneralLedgerView, { dto: dto([section([line(31, 9)])]) });
		const a = r.getByTestId('ledger-piece-link-31');
		for (const init of [{ ctrlKey: true }, { shiftKey: true }, { metaKey: true }, { altKey: true }, { button: 1 }]) {
			const ev = new MouseEvent('click', { bubbles: true, cancelable: true, button: 0, ...init });
			a.dispatchEvent(ev);
			// Mutation : le test des modificateurs retiré → `preventDefault` et `goto`, rouge.
			expect(ev.defaultPrevented).toBe(false);
		}
		await pause();
		expect(nav.goto).not.toHaveBeenCalled();
	});

	// Revue de code P1 de la 56-5 (R1-7) — les deux comportements de l'écart 3.
	it('adresse déjà la bonne (`entryId` de la pièce) : pas de remplacement, seulement l’écriture (R1-7)', async () => {
		nav.url = new URL(`http://localhost/reports?${BASE}&entryId=9`);
		nav.goto.mockResolvedValue(undefined);
		const r = render(GeneralLedgerView, { dto: dto([section([line(31, 9)])]) });
		await fireEvent.click(r.getByTestId('ledger-piece-link-31'));
		await pause();
		// Mutation : la comparaison `search !== current` retirée → deux `goto`, rouge.
		expect(nav.goto).toHaveBeenCalledTimes(1);
		expect(nav.goto.mock.calls[0][0]).toBe('/journal-entries/9?lineId=31');
	});

	it('un remplacement rejeté n’empêche pas d’ouvrir l’écriture (R1-7)', async () => {
		nav.goto.mockRejectedValueOnce(new Error('remplacement abandonné')).mockResolvedValue(undefined);
		const r = render(GeneralLedgerView, { dto: dto([section([line(31, 9)])]) });
		await fireEvent.click(r.getByTestId('ledger-piece-link-31'));
		await pause();
		// Mutation : le `try/catch` du premier `goto` retiré → le second jamais appelé, rouge.
		expect(nav.goto).toHaveBeenCalledTimes(2);
		expect(nav.goto.mock.calls[1][0]).toBe('/journal-entries/9?lineId=31');
	});

	// Revue de code P1 de la 56-5 (R1-6) — le second `goto` rejeté est attrapé et tracé, sans rejet non géré.
	it('la navigation vers l’écriture rejetée : tracée, sans rejet non géré (R1-6)', async () => {
		const trace = vi.spyOn(console, 'error').mockImplementation(() => {});
		const nonGeres: unknown[] = [];
		const ecoute = (raison: unknown) => nonGeres.push(raison);
		process.on('unhandledRejection', ecoute);
		try {
			const echec = new Error('navigation abandonnée');
			nav.goto.mockResolvedValueOnce(undefined).mockRejectedValueOnce(echec);
			const r = render(GeneralLedgerView, { dto: dto([section([line(31, 9)])]) });
			await fireEvent.click(r.getByTestId('ledger-piece-link-31'));
			await new Promise((res) => setTimeout(res, 20));
			expect(nav.goto).toHaveBeenCalledTimes(2);
			// Mutation : le second `goto` sans `try/catch` → rejet non géré, aucune trace, rouge.
			expect(nonGeres).toEqual([]);
			expect(trace).toHaveBeenCalledWith('[GeneralLedgerView.openEntry]', echec);
		} finally {
			process.off('unhandledRejection', ecoute);
			trace.mockRestore();
		}
	});

	it('Grand livre de tous les comptes (sans `accountId`) : pas de remplacement, seulement l’écriture', async () => {
		const tous = 'tab=general-ledger&from=2026-01-01&to=2026-12-31';
		nav.url = new URL(`http://localhost/reports?${tous}`);
		nav.goto.mockResolvedValue(undefined);
		const r = render(GeneralLedgerView, {
			dto: dto([section([line(31, 9)]), section([line(40, 9)], { accountId: 8, accountNumber: '6000' })]),
		});
		await fireEvent.click(r.getByTestId('ledger-piece-link-31'));
		await pause();
		expect(nav.goto).toHaveBeenCalledTimes(1);
		expect(nav.goto.mock.calls[0][0]).toBe('/journal-entries/9?lineId=31');
	});
});

describe('56-5 — à l’arrivée sur un Grand livre surligné, le focus va au lien de la pièce (AC-8)', () => {
	it('le lien de la pièce de la première ligne surlignée prend le focus (non la ligne)', async () => {
		const r = render(GeneralLedgerView, { dto: dto([section([line(30, 8), line(31, 9), line(32, 9)])]), highlightEntryId: 9 });
		await pause();
		// Mutation : le focus sur la ligne (`tr`) comme à la 56-1 → rouge.
		expect(document.activeElement).toBe(r.getByTestId('ledger-piece-link-31'));
	});
});
