// Story 56-1 (D4, D11 ; AC-4, AC-5, AC-6, AC-12) — la vue du grand livre : la ligne surlignée (fond qui
// s'estompe, bordure, `aria-current`, `data-scroll-target`), son centrage au premier rendu d'une clé après la
// fin de la navigation, l'avis d'une écriture absente, les boutons « Charger ». Chaque test nomme sa mutation.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import { tick } from 'svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(args?.[k] ?? '')),
}));
vi.mock('$app/state', () => ({ navigating: navigatingState }));

import { navigatingState } from './navigating.test-helper.svelte';
import GeneralLedgerView from './GeneralLedgerView.svelte';
import { HIGHLIGHT_CLASSES } from '$lib/shared/navigation/highlight';
import type { GeneralLedgerDto, LedgerLine, LedgerSection } from './reports.types';

function line(id: number, entryId = id, over: Partial<LedgerLine> = {}): LedgerLine {
	return {
		lineId: id,
		entryId,
		entryDate: '2026-03-04',
		fiscalYearId: 1,
		fiscalYearName: 'Exercice 2026',
		entryNumber: entryId,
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
const frame = () => new Promise((r) => setTimeout(r, 150));
const pause = () => new Promise((r) => setTimeout(r, 0));

let scroll: ReturnType<typeof vi.fn>;
beforeEach(() => {
	navigatingState.type = null;
	scroll = vi.fn();
	(Element.prototype as unknown as { scrollIntoView: unknown }).scrollIntoView = scroll;
});
afterEach(() => {
	delete (Element.prototype as unknown as { scrollIntoView?: unknown }).scrollIntoView;
});

describe('56-1 — surlignage (AC-4)', () => {
	it('toutes les lignes de l’écriture : `aria-current`, `data-scroll-target`, bordure ; aucune autre', () => {
		const r = render(GeneralLedgerView, { dto: dto([section([line(1), line(2, 9), line(3, 9), line(4)])]), highlightEntryId: 9 });
		const hl = r.getAllByTestId('ledger-line-highlighted');
		expect(hl).toHaveLength(2);
		for (const tr of hl) {
			expect(tr.getAttribute('aria-current')).toBe('true');
			expect(tr.hasAttribute('data-scroll-target')).toBe(true);
			expect(tr.querySelector('td')?.className).toContain(HIGHLIGHT_CLASSES.firstCell);
		}
		// Mutation : attribut posé partout (ou retiré) → rouge.
		expect(r.container.querySelectorAll('[data-scroll-target]')).toHaveLength(2);
		expect(r.container.querySelectorAll('[aria-current]')).toHaveLength(2);
	});

	it('`highlightEntryId` nul : aucun `aria-current`, aucun avis', () => {
		const r = render(GeneralLedgerView, { dto: dto([section([line(1)])]), highlightEntryId: null });
		expect(r.container.querySelector('[aria-current]')).toBeNull();
		expect(r.queryByTestId('ledger-entry-not-shown')).toBeNull();
	});

	it('compte en devise : la seconde ligne prend les mêmes classes et `aria-current`', () => {
		const fx = line(1, 9, { debitCurrency: '1.00', creditCurrency: '0.00', exchangeRate: '0.9', runningBalanceCurrency: '1.00', rateSource: 'manual' } as Partial<LedgerLine>);
		const r = render(GeneralLedgerView, { dto: dto([section([fx], { currency: 'EUR' })]), highlightEntryId: 9 });
		const second = r.getByTestId('ledger-fx-1');
		expect(second.getAttribute('aria-current')).toBe('true');
		expect(second.className).toContain('bg-amber-');
	});

	it('estompage : fond soutenu au premier rendu, fond pâle un cadre plus tard ; transition coupée sous `reduced-motion`', async () => {
		const r = render(GeneralLedgerView, { dto: dto([section([line(1, 9)])]), highlightEntryId: 9 });
		const tr = r.getByTestId('ledger-line-highlighted');
		expect(tr.className).toContain('bg-amber-200');
		await frame();
		await tick();
		expect(tr.className).toContain('bg-amber-50');
		expect(tr.className).not.toContain('bg-amber-200');
		expect(tr.className).toContain('motion-reduce:transition-none');
	});

	it('estompage : le fond pâle attend DEUX cadres (le premier est peint avec le fond soutenu)', async () => {
		const cadres: FrameRequestCallback[] = [];
		vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => cadres.push(cb));
		vi.stubGlobal('cancelAnimationFrame', () => {});
		try {
			const r = render(GeneralLedgerView, { dto: dto([section([line(1, 9)])]), highlightEntryId: 9 });
			const tr = r.getByTestId('ledger-line-highlighted');
			const cadre = async () => {
				cadres.splice(0).forEach((cb) => cb(0));
				await tick();
			};
			await cadre();
			// Revue de code P1, R1-3. Mutation : un seul `requestAnimationFrame` → fond pâle dès le premier
			// cadre, avant toute peinture du fond soutenu, rouge.
			expect(tr.className).toContain('bg-amber-200');
			await cadre();
			expect(tr.className).toContain('bg-amber-50');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('autre écriture déjà chargée (même instance) : ses lignes se rendent d’abord en fond soutenu', async () => {
		const d = dto([section([line(1, 9), line(2, 8)])]);
		const r = render(GeneralLedgerView, { dto: d, highlightEntryId: 9 });
		await frame();
		await tick();
		const tr = r.container.querySelector<HTMLElement>('tr[data-line-id="2"]')!;
		const valeurs: string[] = [];
		const obs = new MutationObserver((recs) => recs.forEach((x) => valeurs.push(x.oldValue ?? '')));
		obs.observe(tr, { attributes: true, attributeFilter: ['class'], attributeOldValue: true });
		await r.rerender({ dto: d, highlightEntryId: 8 });
		await frame();
		await tick();
		obs.disconnect();
		valeurs.push(tr.className);
		const premiere = valeurs.findIndex((v) => v.includes('bg-amber-'));
		// Revue de code P1, R1-3. Mutation : `faded` booléen remis à faux dans l'effet → la ligne neuve se
		// rend d'abord en fond pâle, puis bascule au soutenu, rouge.
		expect(valeurs[premiere]).toContain('bg-amber-200');
		expect(valeurs.at(-1)).toContain('bg-amber-50');
	});
});

describe('56-1 — amenée à l’écran (AC-5)', () => {
	it('centre la première ligne surlignée une fois par clé, et lui donne le focus', async () => {
		const d = dto([section([line(1), line(2, 9), line(3, 9)])]);
		const r = render(GeneralLedgerView, { dto: d, highlightEntryId: 9 });
		await pause();
		expect(scroll).toHaveBeenCalledTimes(1);
		expect(scroll).toHaveBeenCalledWith({ block: 'center' });
		const first = r.getAllByTestId('ledger-line-highlighted')[0];
		expect(scroll.mock.contexts[0]).toBe(first);
		// Story 56-5 (AC-8) — le focus va au lien de la pièce de cette ligne, et non plus à la ligne.
		expect(document.activeElement).toBe(first.querySelector('[data-testid^="ledger-piece-link-"]'));
		// Même clé : aucun second appel. Autre écriture : un appel.
		await r.rerender({ dto: { ...d }, highlightEntryId: 9 });
		await pause();
		expect(scroll).toHaveBeenCalledTimes(1);
		await r.rerender({ dto: d, highlightEntryId: 1 });
		await pause();
		expect(scroll).toHaveBeenCalledTimes(2);
	});

	it('attend la fin de la navigation : aucun appel tant que `navigating.type` n’est pas nul', async () => {
		navigatingState.type = 'link';
		render(GeneralLedgerView, { dto: dto([section([line(1, 9)])]), highlightEntryId: 9 });
		await pause();
		// Mutation : retirer l'attente de `navigating.type` → appel immédiat, rouge.
		expect(scroll).not.toHaveBeenCalled();
		navigatingState.type = null;
		await tick();
		await pause();
		expect(scroll).toHaveBeenCalledTimes(1);
	});

	it('sans surlignage, rien n’est centré et rien ne prend le focus ; une vue remontée centre de nouveau', async () => {
		const d = dto([section([line(1, 9)])]);
		const a = render(GeneralLedgerView, { dto: d, highlightEntryId: null });
		await pause();
		expect(scroll).not.toHaveBeenCalled();
		expect(document.activeElement).toBe(document.body);
		a.unmount();
	});

	it('une vue remontée centre de nouveau : exactement un appel par montage', async () => {
		const d = dto([section([line(1, 9)])]);
		const premier = render(GeneralLedgerView, { dto: d, highlightEntryId: 9 });
		await pause();
		expect(scroll).toHaveBeenCalledTimes(1);
		premier.unmount();
		render(GeneralLedgerView, { dto: d, highlightEntryId: 9 });
		await pause();
		// Revue de code P1, R1-8. Mutation : `centered` au niveau du module → un seul appel, rouge.
		expect(scroll).toHaveBeenCalledTimes(2);
	});
});

describe('56-1 — écriture absente (AC-6)', () => {
	it('section sans ligne de l’écriture : l’avis « absente »', () => {
		const r = render(GeneralLedgerView, { dto: dto([section([line(1)])]), highlightEntryId: 9 });
		expect(r.getByTestId('ledger-entry-not-shown').textContent).toContain("n'a pas de ligne sur ce compte");
	});
	it('section sans aucune ligne : l’avis aussi', () => {
		const r = render(GeneralLedgerView, { dto: dto([section([])]), highlightEntryId: 9 });
		expect(r.getByTestId('ledger-entry-not-shown')).toBeTruthy();
	});
	it('aucune section : l’état vide seul, sans avis d’écriture', () => {
		const r = render(GeneralLedgerView, { dto: dto([]), highlightEntryId: 9 });
		expect(r.queryByTestId('ledger-entry-not-shown')).toBeNull();
		expect(r.container.textContent).toContain('Aucun compte à afficher');
	});
});

describe('56-1 — charger les lignes (AC-12)', () => {
	const lignes = (from: number, n: number) => Array.from({ length: n }, (_, i) => line(from + i));

	it('boutons selon `offset` et `lineCount` ; texte de la fenêtre', () => {
		const onLoadMore = vi.fn(async () => {});
		const r = render(GeneralLedgerView, { dto: dto([section(lignes(151, 3), { offset: 150, lineCount: 620 })]), onLoadMore });
		expect(r.getByTestId('ledger-load-previous-7').textContent).toContain('Charger les 150 précédentes');
		expect(r.getByTestId('ledger-load-next-7').textContent).toContain('Charger les 250 suivantes');
		expect(r.getByTestId('ledger-window-range-7').textContent).toContain('Lignes 151 à 153 sur 620');
		const sans = render(GeneralLedgerView, { dto: dto([section(lignes(1, 3))]), onLoadMore });
		expect(sans.container.querySelector('[data-testid="ledger-load-previous-7"]')).toBeNull();
		expect(sans.container.querySelector('[data-testid="ledger-window-range-7"]')).toBeNull();
	});

	it('pendant la requête, le bouton porte `aria-disabled` et garde le focus ; un second clic est ignoré', async () => {
		let liberer!: () => void;
		const onLoadMore = vi.fn(() => new Promise<void>((res) => (liberer = res)));
		const r = render(GeneralLedgerView, { dto: dto([section(lignes(1, 3), { lineCount: 600 })]), onLoadMore });
		const b = r.getByTestId('ledger-load-next-7');
		b.focus();
		await fireEvent.click(b);
		await tick();
		// Mutation : `disabled` au lieu d'`aria-disabled` → le focus est perdu, rouge.
		expect(b.getAttribute('aria-disabled')).toBe('true');
		expect(b.hasAttribute('disabled')).toBe(false);
		await fireEvent.click(b);
		expect(onLoadMore).toHaveBeenCalledTimes(1);
		expect(onLoadMore).toHaveBeenCalledWith(7, 'next');
		liberer();
		await pause();
		expect(document.activeElement).toBe(r.getByTestId('ledger-load-next-7'));
	});

	it('pendant le chargement d’une section, les boutons des AUTRES sections portent aussi `aria-disabled`', async () => {
		let liberer!: () => void;
		const onLoadMore = vi.fn(() => new Promise<void>((res) => (liberer = res)));
		const autre = section(lignes(10, 3), { accountId: 8, accountNumber: '1030', lineCount: 600 });
		const r = render(GeneralLedgerView, { dto: dto([section(lignes(1, 3), { lineCount: 600 }), autre]), onLoadMore });
		await fireEvent.click(r.getByTestId('ledger-load-next-7'));
		await tick();
		// Revue de code P1, R1-5. Mutation : `aria-disabled` sur la seule section en cours → le bouton de
		// l'autre section paraît actif alors que son clic est ignoré, rouge.
		expect(r.getByTestId('ledger-load-next-8').getAttribute('aria-disabled')).toBe('true');
		await fireEvent.click(r.getByTestId('ledger-load-next-8'));
		expect(onLoadMore).toHaveBeenCalledTimes(1);
		liberer();
		await pause();
		expect(r.getByTestId('ledger-load-next-8').hasAttribute('aria-disabled')).toBe(false);
	});

	it('quand le bouton disparaît, tout étant chargé, le focus va à la première ligne chargée', async () => {
		const d0 = dto([section(lignes(151, 3), { offset: 150, lineCount: 153 })]);
		const suite = { rerender: async (_p: object): Promise<void> => {} };
		const onLoadMore = vi.fn(async () => {
			await suite.rerender({ dto: dto([section(lignes(1, 153), { offset: 0, lineCount: 153 })]), onLoadMore });
		});
		const r = render(GeneralLedgerView, { dto: d0, onLoadMore });
		suite.rerender = (p) => r.rerender(p);
		await fireEvent.click(r.getByTestId('ledger-load-previous-7'));
		await pause();
		expect(r.queryByTestId('ledger-load-previous-7')).toBeNull();
		expect((document.activeElement as HTMLElement).getAttribute('data-line-id')).toBe('1');
	});
});
