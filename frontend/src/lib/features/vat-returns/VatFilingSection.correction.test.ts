// Story 84-4b (AC-4, AC-9, AC-12, AC-13, AC-14) — la section et la version lue (`returnId`) :
// version courante ou brouillon → vue de la période et `returnId` retiré (`replaceState`) ; version
// remplacée → vue de la version en lecture seule (chiffres de l'instantané, écart, aucun geste,
// *Retour à la période*) ; introuvable → phrase et retour à la période ; l'historique monté dès
// qu'une version est déposée, relu après un geste ; le badge « Rouverte » de 84-3b vu après relecture.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	listVatReturns: vi.fn(),
	listVatReturnsOfPeriod: vi.fn(),
	getVatReturn: vi.fn(),
	createVatReturn: vi.fn(),
	fileVatReturn: vi.fn(),
	deleteVatReturn: vi.fn(),
	downloadVatReturnXml: vi.fn(),
	reopenVatReturn: vi.fn(),
	createVatReturnCorrection: vi.fn(),
	// Intégration 84-5 : la section monte la concordance annuelle de l'année.
	getAnnualReconciliation: vi.fn(),
	createAnnualReconciliation: vi.fn(),
}));

vi.mock('./vat-returns.api', () => m);
// Story 84-6b (AC-1) — le panneau des pièces monté dans la vue d'une version : aucune pièce.
vi.mock('./vat-return-documents.api', () => ({
	listVatReturnDocuments: vi.fn(async () => []),
	addVatReturnDocument: vi.fn(),
	downloadVatReturnDocument: vi.fn(),
}));
// Story tva4b-5 — les panneaux de comptabilisation et de paiement : rien à comptabiliser ni à payer.
const s = vi.hoisted(() => ({ getVatSettlement: vi.fn(), readVatReturnPayment: vi.fn() }));
vi.mock('./vat-return-settlement.api', () => ({
	getVatSettlement: s.getVatSettlement,
	settleVatReturn: vi.fn(),
	cancelVatSettlement: vi.fn(),
	getVatPaymentProposal: vi.fn(),
	setVatReturnPayment: vi.fn(),
	readVatReturnPayment: s.readVatReturnPayment,
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('svelte-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: h.traduireAvec({}), i18nLocale: () => 'fr-CH' };
});

import { authState } from '$lib/app/stores/auth.svelte';
import VatFilingSection from './VatFilingSection.svelte';
import {
	annee,
	concordanceAnnuelle,
	decompte,
	deltaServi,
	depose,
	erreur,
	formServi,
	resume,
	vueComptabilisee,
	vueProposee,
} from './vat-returns.test-helper';
import type { VatReturnsOfYear } from './vat-returns.types';

function connecter(role: 'Admin' | 'Comptable' | 'Consultation') {
	authState.login({ userId: '1', username: 'u', role, expiresIn: 3600 }, { broadcast: false });
}

/** T2 2025 : v1 (id 8) remplacée, v2 (id 9) rectificatif déposé, qui fait foi. */
function anneeRectifiee(): VatReturnsOfYear {
	return {
		...annee(2025, 'quarterly', { 2: { status: 'filed', currentReturnId: 9, revision: 2, filedAt: '2025-08-01T10:00:00' } }),
		returns: [
			resume({ id: 8, status: 'superseded', supersededById: 9 }),
			resume({ id: 9, revision: 2, kind: 'correction', status: 'filed', supersedesId: 8, filedAt: '2025-08-01T10:00:00' }),
		],
	};
}

const V1 = depose({ id: 8, status: 'superseded', figures: [{ box: 200, amount: '4321.00' }] });
const V2 = depose({
	id: 9,
	revision: 2,
	kind: 'correction',
	status: 'filed',
	supersedesId: 8,
	figures: [{ box: 200, amount: '4821.00' }],
	delta: deltaServi(),
});

const onReturnIdChange = vi.fn();

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
	onReturnIdChange.mockReset();
	connecter('Admin');
	m.listVatReturns.mockResolvedValue(anneeRectifiee());
	m.listVatReturnsOfPeriod.mockResolvedValue(anneeRectifiee());
	m.getVatReturn.mockImplementation(async (id: number) => (id === 8 ? V1 : V2));
	m.getAnnualReconciliation.mockImplementation(async (year: number) => concordanceAnnuelle({ year, ready: false }));
	s.getVatSettlement.mockReset().mockResolvedValue(vueProposee({ nothingToPost: true }));
	s.readVatReturnPayment.mockReset().mockResolvedValue(depose({ paymentStatus: 'nothing_due' }));
});

describe('Story tva4b-5 (C-5-2 (c), C-5-13) — la vue d’une version passée', () => {
	it('comptabilisation en lecture seule (lien, sans Annuler), paiement modifiable', async () => {
		s.getVatSettlement.mockResolvedValue(vueComptabilisee());
		s.readVatReturnPayment.mockResolvedValue(depose({ id: 8, status: 'superseded', paymentStatus: 'open', paymentDueDate: '2025-08-29' }));
		rendre(8);
		await screen.findByTestId('vat-return-version');
		await waitFor(() => expect(s.getVatSettlement).toHaveBeenCalledWith(8));
		expect(await screen.findByTestId('vat-return-settlement-entry')).toBeTruthy();
		expect(screen.queryByTestId('vat-return-settlement-cancel')).toBeNull();
		expect(await screen.findByTestId('vat-return-payment-edit')).toBeTruthy();
	});
});

// Story 87-5b (AC-8, T-11, M-6) — la vue d'une version passée : le panneau des acomptes en lecture
// seule, après le panneau Paiement, seulement quand le détail porte `instalments` (initiale remplacée).
describe('Story 87-5b (AC-8) — les acomptes dans la vue d’une version passée', () => {
	const ACOMPTES = { invoicedTotal: '4500.00', paidTotal: '3000.00', remainingToPay: '7500.00', count: 3, notices: [] };

	it('initiale remplacée portant `instalments` : le panneau, sans `annualTax` la ligne d’impôt omise', async () => {
		m.getVatReturn.mockImplementation(async (id: number) => (id === 8 ? { ...V1, instalments: ACOMPTES } : V2));
		rendre(8);
		await screen.findByTestId('vat-return-version');
		const panneau = await screen.findByTestId('vat-return-instalments');
		const paiement = screen.getByTestId('vat-return-payment');
		expect(paiement.compareDocumentPosition(panneau) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(screen.queryByTestId('vat-return-instalments-annual-tax')).toBeNull();
		expect(screen.getByTestId('vat-return-instalments-link').getAttribute('href')).toBe('/vat/instalments?year=2025');
		// Story 87-6a2 (AC-6) — le statut passé : l'initiale remplacée dit que le delta se paie à part.
		// Mutation : `status={version.status}` retiré de `VatFilingSection`.
		expect(screen.getByTestId('vat-return-instalments-superseded-note').textContent).toContain(
			'la différence du rectificatif se paie à part',
		);
	});

	it('version sans `instalments` : aucun panneau des acomptes', async () => {
		rendre(8);
		await screen.findByTestId('vat-return-version');
		expect(screen.queryByTestId('vat-return-instalments')).toBeNull();
	});
});

function rendre(returnId: number | null, period: number | null = 2) {
	return render(VatFilingSection, { year: 2025, period, formState: formServi(), returnId, onReturnIdChange });
}

describe('AC-14 — la version désignée par returnId', () => {
	it('version courante : vue de la période, returnId retiré sans entrée d’historique', async () => {
		rendre(9);
		await screen.findByTestId('vat-returns-panel');
		await waitFor(() => expect(onReturnIdChange).toHaveBeenCalledWith(null, true));
		expect(screen.queryByTestId('vat-return-version')).toBeNull();
	});

	it('brouillon de la période : vue de la période, returnId retiré', async () => {
		m.listVatReturns.mockResolvedValue({
			...annee(2025, 'quarterly', { 2: { status: 'draft', draftId: 7 } }),
			returns: [resume({ id: 7, status: 'draft', filedAt: null })],
		});
		m.getVatReturn.mockResolvedValue(decompte({ id: 7 }));
		rendre(7);
		await screen.findByTestId('vat-returns-panel');
		await waitFor(() => expect(onReturnIdChange).toHaveBeenCalledWith(null, true));
	});

	it('version remplacée : vue de la version, chiffres de l’instantané, aucun geste, Retour', async () => {
		rendre(8);
		const vue = await screen.findByTestId('vat-return-version');
		expect(vue.textContent).toContain('Version 1 — Remplacée');
		await waitFor(() => expect(screen.getByTestId('vat-returns-filed-view')).toBeTruthy());
		expect(screen.getByTestId('vat-returns-filed-view').getAttribute('data-status')).toBe('superseded');
		for (const t of ['vat-return-reopen', 'vat-returns-file', 'vat-returns-delete', 'vat-return-prepare-correction']) {
			expect(screen.queryByTestId(t)).toBeNull();
		}
		expect(screen.queryByTestId('vat-returns-panel')).toBeNull();
		expect(onReturnIdChange).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByTestId('vat-return-version-back'));
		expect(onReturnIdChange).toHaveBeenCalledWith(null, false);
	});

	it('revue P2 (L-4) : pendant la vue d’une version passée, Lire sur la version courante ramène à la période', async () => {
		rendre(8);
		await screen.findByTestId('vat-return-version');
		await fireEvent.click(await screen.findByTestId('vat-return-history-open-9'));
		expect(onReturnIdChange).toHaveBeenCalledWith(null, false);
	});

	it('un rectificatif déposé lu comme version : l’écart s’affiche', async () => {
		m.listVatReturns.mockResolvedValue({
			...anneeRectifiee(),
			periods: annee(2025, 'quarterly', { 2: { status: 'reopened', currentReturnId: 10, revision: 3 } }).periods,
		});
		m.getVatReturn.mockResolvedValue({ ...V2, status: 'superseded' });
		rendre(9);
		await screen.findByTestId('vat-return-version');
		expect(await screen.findByTestId('vat-return-delta')).toBeTruthy();
	});

	it('une version initiale lue comme version : pas d’écart', async () => {
		rendre(8);
		await screen.findByTestId('vat-returns-filed-view');
		expect(screen.queryByTestId('vat-return-delta')).toBeNull();
	});

	it('introuvable (404) : phrase et retour à la période', async () => {
		m.getVatReturn.mockImplementation(async (id: number) => {
			if (id === 77) throw erreur(404, 'VAT_RETURN_NOT_FOUND', { vatReturnId: 77 });
			return V2;
		});
		rendre(77);
		expect((await screen.findByTestId('vat-returns-version-not-found')).textContent).toContain('introuvable');
		await waitFor(() => expect(onReturnIdChange).toHaveBeenCalledWith(null, true));
	});

	it('concordance (période 0) sans période choisie : vue de la version', async () => {
		m.listVatReturns.mockResolvedValue({
			...anneeRectifiee(),
			returns: [...anneeRectifiee().returns, resume({ id: 30, period: 0, kind: 'annual', status: 'filed' })],
		});
		m.getVatReturn.mockResolvedValue(depose({ id: 30, period: 0, kind: 'annual' }));
		rendre(30, null);
		expect((await screen.findByTestId('vat-return-version')).textContent).toContain('Version 1');
	});
});

describe('AC-12 — l’historique sous le panneau', () => {
	it('monté dès qu’une version est déposée ; Lire écrit returnId (entrée d’historique)', async () => {
		rendre(null);
		await screen.findByTestId('vat-returns-panel');
		await fireEvent.click(await screen.findByTestId('vat-return-history-open-8'));
		expect(onReturnIdChange).toHaveBeenCalledWith(8, false);
	});

	it('absent sans version déposée', async () => {
		m.listVatReturns.mockResolvedValue(annee(2025, 'quarterly', { 2: { status: 'draft', draftId: 7 } }));
		m.getVatReturn.mockResolvedValue(decompte({ id: 7 }));
		rendre(null);
		await screen.findByTestId('vat-returns-draft');
		expect(screen.queryByTestId('vat-return-history')).toBeNull();
		expect(m.listVatReturnsOfPeriod).not.toHaveBeenCalled();
	});
});

describe('AC-4, AC-9 — relecture après un geste', () => {
	it('réouverture réussie : la liste relue montre le badge et la ligne « Rouverte » de 84-3b', async () => {
		m.listVatReturns.mockResolvedValueOnce({
			...annee(2025, 'quarterly', { 2: { status: 'filed', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' } }),
			returns: [resume({ id: 8 })],
		});
		m.listVatReturns.mockResolvedValue({
			...annee(2025, 'quarterly', { 2: { status: 'reopened', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' } }),
			returns: [resume({ id: 8, status: 'reopened', reopenedAt: '2025-08-01T10:00:00', reopenedByLabel: 'admin', reopenReason: 'Oubli' })],
		});
		const rouverte = depose({ status: 'reopened', reopenedAt: '2025-08-01T10:00:00', reopenedByLabel: 'admin', reopenReason: 'Oubli' });
		let rouvert = false;
		m.getVatReturn.mockImplementation(async () => (rouvert ? rouverte : depose()));
		m.reopenVatReturn.mockImplementation(async () => {
			rouvert = true;
			return { ...rouverte, notices: [] };
		});
		m.listVatReturnsOfPeriod.mockResolvedValue({ ...annee(2025), returns: [resume({ id: 8 })] });
		rendre(null);
		await fireEvent.click(await screen.findByTestId('vat-return-reopen'));
		await fireEvent.input(await screen.findByTestId('vat-return-reopen-motif'), { target: { value: 'Oubli' } });
		await waitFor(() => expect((screen.getByTestId('vat-return-reopen-confirm') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		await waitFor(() =>
			expect(screen.getByTestId('vat-returns-reopened-by').textContent).toMatch(/Rouverte le 01\.08\.2025 \d\d:\d\d par admin : Oubli/),
		);
		expect(m.listVatReturns).toHaveBeenCalledTimes(2);
		await waitFor(() => expect(m.listVatReturnsOfPeriod).toHaveBeenCalledTimes(2));
	});

	it('revue P2 (L-1) — après la réouverture, l’ancien détail « déposé » n’est jamais rendu sous le statut « rouverte »', async () => {
		const avant = {
			...annee(2025, 'quarterly', { 2: { status: 'filed', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' } }),
			returns: [resume({ id: 8 })],
		};
		const apres = {
			...annee(2025, 'quarterly', { 2: { status: 'reopened', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' } }),
			returns: [resume({ id: 8, status: 'reopened', reopenedAt: '2025-08-01T10:00:00', reopenReason: 'Oubli' })],
		};
		m.listVatReturns.mockResolvedValueOnce(avant).mockResolvedValue(apres);
		m.listVatReturnsOfPeriod.mockResolvedValue(avant);
		let lectures = 0;
		let rendreRouverte: (v: unknown) => void = () => {};
		m.getVatReturn.mockImplementation(() => {
			lectures += 1;
			// Le détail relu après la réouverture n'arrive qu'à la demande du test.
			return lectures <= 2 ? Promise.resolve(depose()) : new Promise((r) => (rendreRouverte = r));
		});
		m.reopenVatReturn.mockResolvedValue({ ...depose({ status: 'reopened' }), notices: [] });
		rendre(null);
		await fireEvent.click(await screen.findByTestId('vat-return-reopen'));
		await fireEvent.input(await screen.findByTestId('vat-return-reopen-motif'), { target: { value: 'Oubli' } });
		await waitFor(() => expect((screen.getByTestId('vat-return-reopen-confirm') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		await waitFor(() => expect(m.listVatReturns).toHaveBeenCalledTimes(2));
		await new Promise((x) => setTimeout(x, 20));
		expect(screen.queryByTestId('vat-returns-reopened-by')).toBeNull();
		rendreRouverte(
			depose({ status: 'reopened', reopenedAt: '2025-08-01T10:00:00', reopenedByLabel: 'admin', reopenReason: 'Oubli' }),
		);
		await waitFor(() => expect(screen.getByTestId('vat-returns-reopened-by').textContent).toContain('par admin : Oubli'));
	});

	it('revue P1 (M2) — conflit de version : la section relit, le dialogue reste ouvert et garde le motif', async () => {
		const deposee = {
			...annee(2025, 'quarterly', { 2: { status: 'filed', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' } }),
			returns: [resume({ id: 8 })],
		};
		m.listVatReturns.mockResolvedValue(deposee);
		m.listVatReturnsOfPeriod.mockResolvedValue(deposee);
		// Relecture du détail asynchrone : la réponse arrive après un tour de boucle.
		m.getVatReturn.mockImplementation(() => new Promise((r) => setTimeout(() => r(depose({ version: 2 })), 5)));
		m.reopenVatReturn.mockRejectedValue(erreur(409, 'OPTIMISTIC_LOCK_CONFLICT', undefined, 'Conflit.'));
		rendre(null);
		await fireEvent.click(await screen.findByTestId('vat-return-reopen'));
		await waitFor(() => expect((screen.getByTestId('vat-return-reopen-motif') as HTMLTextAreaElement).disabled).toBe(false));
		await fireEvent.input(screen.getByTestId('vat-return-reopen-motif'), { target: { value: 'Mon motif' } });
		await waitFor(() => expect((screen.getByTestId('vat-return-reopen-confirm') as HTMLButtonElement).disabled).toBe(false));
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		await screen.findByTestId('vat-return-reopen-info');
		await waitFor(() => expect(m.listVatReturns).toHaveBeenCalledTimes(2));
		await new Promise((r) => setTimeout(r, 30));
		expect((screen.getByTestId('vat-return-reopen-motif') as HTMLTextAreaElement).value).toBe('Mon motif');
		expect(screen.getByTestId('vat-return-reopen-info').textContent).toContain('il a été relu');
	});
});
