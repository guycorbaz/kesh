// Story 15-1c-i (#518) — panneau des propositions (AC5), panneau d'un groupe
// (AC6), lien de code (AC11) ; rôles (AC10).
import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';
import { readFileSync } from 'node:fs';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));

import ProposalsPanel from './ProposalsPanel.svelte';
import LetteringGroupPanel from './LetteringGroupPanel.svelte';
import LetteringCodeLink from './LetteringCodeLink.svelte';
import { group, groupLine, proposal, proposalLine, proposals } from './open-items.test.fixtures';
import type { GroupState, ProposalsState } from './open-items.types';
import { authState } from '$lib/app/stores/auth.svelte';
import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
import { resetLinkPeriodCache } from '$lib/features/reports/link-period';
import type { FiscalYearResponse } from '$lib/features/fiscal-years/fiscal-years.types';

afterEach(() => cleanup());

function renderProposals(state: ProposalsState, canWrite = true) {
	const onAccept = vi.fn();
	const r = render(ProposalsPanel, { proposals: state, canWrite, busy: false, onAccept });
	return { ...r, onAccept };
}

describe('AC5 — le panneau des propositions (test 8)', () => {
	it('repère « contre-passation » et lignes entières, lues dans la paire', () => {
		const p = proposal({
			reversalPair: true,
			debit: proposalLine({ lineId: 41, entryId: 50, description: 'Achat' }),
			credit: proposalLine({ lineId: 42, entryId: 51, entryNumber: 14, description: 'Contre-passation n° 12' }),
		});
		const { getByTestId } = renderProposals({ status: 'ready', data: proposals([p]) });
		expect(getByTestId('proposal-reversal-41-42').textContent).toContain('contre-passation');
		const credit = getByTestId('proposal-line-42');
		expect(credit.textContent).toContain('Exercice 2026 n° 14');
		expect(credit.textContent).toContain('Contre-passation n° 12');
		// Story 56-5 (AC-3, BE12) — adaptée : le lien porte la ligne de la proposition (`?lineId=`).
		expect(credit.querySelector('a[href="/journal-entries/51?lineId=42"]')).not.toBeNull();
		expect(credit.querySelector('a')?.getAttribute('class')).toBe('text-primary underline');
	});

	it('pas de repère sans reversalPair', () => {
		const { queryByTestId } = renderProposals({ status: 'ready', data: proposals([proposal()]) });
		expect(queryByTestId('proposal-reversal-1-2')).toBeNull();
	});

	it('« Lettrer » remonte la paire (les deux lignes) — un clic, un geste', async () => {
		const p = proposal();
		const { getByTestId, onAccept } = renderProposals({ status: 'ready', data: proposals([p]) });
		expect(onAccept).not.toHaveBeenCalled();
		await fireEvent.click(getByTestId('proposal-letter-1-2'));
		expect(onAccept).toHaveBeenCalledTimes(1);
		expect(onAccept).toHaveBeenCalledWith(p);
	});

	it('total > paires affichées : « N autres » ; égal : rien', () => {
		const more = renderProposals({ status: 'ready', data: proposals([proposal()], { total: 4 }) });
		expect(more.getByTestId('open-items-proposals-more').textContent).toContain(': 3 —');
		more.unmount();
		const exact = renderProposals({ status: 'ready', data: proposals([proposal()]) });
		expect(exact.queryByTestId('open-items-proposals-more')).toBeNull();
	});

	it('l’échec s’affiche dans le panneau, par le message reçu', () => {
		const { getByTestId } = renderProposals({ status: 'error', message: 'Trop de lignes ouvertes' });
		expect(getByTestId('open-items-proposals-error').textContent).toContain('Trop de lignes ouvertes');
	});

	it('Consultation : aucun « Lettrer » (test 11)', () => {
		const { container } = renderProposals({ status: 'ready', data: proposals([proposal()]) }, false);
		expect(container.querySelector('[data-testid^="proposal-letter-"]')).toBeNull();
	});
});

function renderGroup(state: GroupState, canWrite = true) {
	const onDissolve = vi.fn();
	const onClose = vi.fn();
	const r = render(LetteringGroupPanel, { group: state, canWrite, busy: false, onDissolve, onClose });
	return { ...r, onDissolve, onClose };
}

describe('AC6 — le panneau d’un groupe (test 9)', () => {
	it('groupe manuel : origine, compte, lignes, et « Délettrer »', async () => {
		const { getByTestId, onDissolve } = renderGroup({ status: 'ready', data: group() });
		expect(getByTestId('lettering-group-origin').textContent).toContain('lettrage manuel');
		expect(getByTestId('lettering-group-account').textContent).toContain('1091');
		expect(getByTestId('lettering-group-account').textContent).toContain('Compte de passage');
		expect(getByTestId('lettering-group-line-2').textContent).toContain('Exercice 2026 n° 13');
		// Story 56-5 (AC-3, BE11) — le lien de l'écriture porte l'identifiant de LIGNE du groupe (`l.id`).
		const lien = getByTestId('lettering-group-line-2').querySelector('a[href^="/journal-entries/"]');
		// Mutation : `lineId = l.entryId` ou omis → rouge.
		expect(lien?.getAttribute('href')).toBe('/journal-entries/11?lineId=2');
		expect(lien?.getAttribute('class')).toBe('text-primary underline');
		await fireEvent.click(getByTestId('lettering-group-dissolve'));
		expect(onDissolve).toHaveBeenCalledWith('AA');
	});

	it('groupe `document` facture + avoir : « lettrage de la pièce » + numéro de la FACTURE, motif et lien, pas de bouton', () => {
		const g = group({
			origin: 'document',
			manualDissolutionBlockedBy: 'LETTERING_IS_DOCUMENT',
			lines: [
				groupLine({
					id: 1,
					document: { type: 'creditNote', id: 3, number: 'AV-1', internalNumber: null, invoiceId: null, invoiceNumber: null },
				}),
				groupLine({
					id: 2,
					document: { type: 'invoice', id: 4, number: 'F-9', internalNumber: null, invoiceId: null, invoiceNumber: null },
				}),
			],
		});
		const { getByTestId, queryByTestId } = renderGroup({ status: 'ready', data: g });
		expect(getByTestId('lettering-group-origin').textContent?.trim()).toBe('lettrage de la pièce F-9');
		expect(queryByTestId('lettering-group-dissolve')).toBeNull();
		expect(getByTestId('lettering-group-blocked').textContent).toContain(
			'il suit la pièce et ses règlements',
		);
		expect(getByTestId('lettering-group-document-link').getAttribute('href')).toBe('/invoices/4');
	});

	it('les deux autres motifs, chacun par son texte', () => {
		const owned = renderGroup({
			status: 'ready',
			data: group({ origin: 'reversal', manualDissolutionBlockedBy: 'LETTERING_LINE_OWNED_BY_DOCUMENT' }),
		});
		expect(owned.getByTestId('lettering-group-origin').textContent).toContain('contre-passation');
		expect(owned.getByTestId('lettering-group-blocked').textContent).toContain(
			'Une de ces lignes appartient à une pièce',
		);
		expect(owned.queryByTestId('lettering-group-document-link')).toBeNull();
		owned.unmount();
		const closed = renderGroup({
			status: 'ready',
			data: group({ manualDissolutionBlockedBy: 'LETTERING_ALL_LINES_IN_CLOSED_PERIODS' }),
		});
		expect(closed.getByTestId('lettering-group-blocked').textContent).toContain('période close');
		expect(closed.queryByTestId('lettering-group-dissolve')).toBeNull();
	});

	it('code inconnu : « aucun groupe ne porte ce code »', () => {
		const { getByTestId } = renderGroup({ status: 'notFound', code: 'ZZ' });
		expect(getByTestId('lettering-group-not-found').textContent).toContain(
			'Aucun groupe ne porte ce code.',
		);
	});

	it('Consultation : ni « Délettrer » ni motif (test 11)', () => {
		const a = renderGroup({ status: 'ready', data: group() }, false);
		expect(a.queryByTestId('lettering-group-dissolve')).toBeNull();
		a.unmount();
		const b = renderGroup(
			{ status: 'ready', data: group({ manualDissolutionBlockedBy: 'LETTERING_IS_DOCUMENT' }) },
			false,
		);
		expect(b.queryByTestId('lettering-group-blocked')).toBeNull();
	});
});

describe('AC11 — le lien de code (test 12)', () => {
	it('mène au groupe, avec compte et date s’ils sont donnés', () => {
		const { getByTestId } = render(LetteringCodeLink, { code: 'AB', accountId: 7, asOf: '2026-03-31' });
		expect(getByTestId('lettering-code-link-AB').getAttribute('href')).toBe(
			'/open-items?accountId=7&asOf=2026-03-31&group=AB',
		);
		expect(getByTestId('lettering-code-link-AB').textContent).toBe('AB');
	});

	it('ne lit aucune clé i18n — le code est son propre texte', () => {
		const src = readFileSync('src/lib/features/open-items/LetteringCodeLink.svelte', 'utf-8');
		expect(src).not.toMatch(/i18nMsg|i18n\.svelte/);
	});
});

// Story 56-3 (AC-2, L2) — le compte du groupe ouvre son grand livre, sur l'exercice de la DERNIÈRE écriture
// du groupe (date maximale, puis identifiant maximal à date égale), cette écriture surlignée (défaut de Q10).
vi.mock('$lib/features/fiscal-years/fiscal-years.api', async (orig) => ({
	...(await orig<typeof import('$lib/features/fiscal-years/fiscal-years.api')>()),
	listFiscalYears: vi.fn(),
}));

describe('AC-2 (56-3) — le compte du groupe ouvre le grand livre', () => {
	const exercice = (id: number, y: number): FiscalYearResponse =>
		({ id, name: String(y), startDate: `${y}-01-01`, endDate: `${y}-12-31`, status: 'Open' }) as FiscalYearResponse;

	beforeEach(() => {
		resetLinkPeriodCache();
		authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
		vi.mocked(listFiscalYears).mockResolvedValue([exercice(1, 2026), exercice(2, 2027)]);
	});
	afterEach(() => authState.clearSession({ broadcast: false }));

	async function lien(state: GroupState) {
		const r = renderGroup(state);
		await waitFor(() => expect(r.getByTestId('lettering-group-account-link').tagName).toBe('A'));
		return r.getByTestId('lettering-group-account-link');
	}

	it('href : la dernière écriture du groupe, l’exercice de sa ligne ; le numéro garde sa chasse fixe', async () => {
		const a = await lien({ status: 'ready', data: group() });
		expect(a.getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=7&from=2026-01-01&to=2026-12-31&entryId=11',
		);
		expect(a.querySelector('.font-mono')?.textContent).toBe('1091');
		expect(a.textContent?.replace(/\s+/g, ' ').trim()).toBe('1091 Compte de passage');
	});

	it('à date égale, l’identifiant d’écriture le plus grand (mutation : première ligne)', async () => {
		const g = group({
			lines: [
				groupLine({ id: 1, entryId: 30, date: '2026-05-01' }),
				groupLine({ id: 2, entryId: 31, date: '2026-05-01' }),
				groupLine({ id: 3, entryId: 29, date: '2026-05-01' }),
			],
		});
		expect((await lien({ status: 'ready', data: g })).getAttribute('href')).toMatch(/entryId=31$/);
	});

	it('groupe à deux exercices : l’exercice de la plus récente (mutation : date minimale)', async () => {
		const g = group({
			lines: [
				groupLine({ id: 1, entryId: 50, date: '2027-01-15', fiscalYearId: 2 }),
				groupLine({ id: 2, entryId: 60, date: '2026-12-20', fiscalYearId: 1 }),
			],
		});
		expect((await lien({ status: 'ready', data: g })).getAttribute('href')).toBe(
			'/reports?tab=general-ledger&accountId=7&from=2027-01-01&to=2027-12-31&entryId=50',
		);
	});
});
