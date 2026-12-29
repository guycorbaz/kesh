/**
 * La fiche facture et le panneau « Enregistrer un règlement » — Story 116-4a (#2277) : les gestes éteints
 * (AC-8), le focus à la fermeture (AC-2), le changement de facture (AC-9), le départ (AC-11), le refus sans
 * notification (AC-10).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$app/environment', () => ({ browser: true }));
const nav = vi.hoisted(() => ({ before: [] as ((n: unknown) => void)[] }));
vi.mock('$app/navigation', () => ({
	goto: vi.fn(),
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
}));
vi.mock('$app/state', async () => ({
	page: (await import('./page-state.test-helper.svelte')).pageState,
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args
			? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? ''))
			: fallback,
}));
const notify = vi.hoisted(() => ({
	notifyError: vi.fn(),
	notifySuccess: vi.fn(),
	notifyWarning: vi.fn(),
	notifyMissingFiscalYearOrFallback: vi.fn(() => false),
}));
vi.mock('$lib/shared/utils/notify', () => notify);
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Admin', username: 'a', userId: '1' }, isAuthenticated: true },
}));
const api = vi.hoisted(() => ({
	getInvoice: vi.fn(),
	listInvoiceSettlements: vi.fn(),
	settleInvoice: vi.fn(),
	getBlob: vi.fn(),
}));
vi.mock('$lib/shared/utils/api-client', async (importOriginal) => {
	const real = await importOriginal<typeof import('$lib/shared/utils/api-client')>();
	return { ...real, apiClient: { ...real.apiClient, getBlob: (u: string) => api.getBlob(u) } };
});
vi.mock('$lib/features/invoices/invoices.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/invoices/invoices.api')>()),
	getInvoice: api.getInvoice,
	listInvoiceSettlements: api.listInvoiceSettlements,
	settleInvoice: api.settleInvoice,
	getInvoiceSettings: vi.fn(async () => ({})),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn(async () => [
		{ id: 1, number: '1000', name: 'Caisse', accountType: 'Asset', active: true, postable: true, role: null },
	]),
}));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({ listBankAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/reminders/reminders.api', () => ({
	listReminderHistory: vi.fn(async () => [
		{
			id: 1,
			levelNumber: 1,
			feeAmount: '10.00',
			sentAt: '2026-10-01T10:00:00',
			channel: 'manual',
			sentTo: null,
			subject: '',
			body: '',
			note: null,
			cancelledAt: null,
		},
	]),
	pauseDunning: vi.fn(),
	resumeDunning: vi.fn(),
}));
vi.mock('$lib/features/dunning/dunning.api', () => ({
	getDunningSettings: vi.fn(async () => ({ feeIncomeAccountId: null })),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));

import Page from './+page.svelte';
import { pageState } from './page-state.test-helper.svelte';
import { reglerParCompte } from '$lib/features/invoices/settle-panel.test-helper';
import { featureFlags } from '$lib/shared/utils/feature-flags.svelte';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';

const facture = (partial: Partial<InvoiceResponse> = {}): InvoiceResponse =>
	({
		id: 5,
		companyId: 1,
		contactId: 1,
		invoiceNumber: 'F-2026-005',
		status: 'validated',
		date: '2026-03-01',
		dueDate: '2026-03-31',
		paymentTerms: null,
		totalAmount: '100.00',
		totalTtc: '100.00',
		vatBreakdown: [],
		roundingAmount: '0',
		roundingIsPreview: false,
		journalEntryId: 9,
		paidAt: null,
		emailedAt: null,
		emailedTo: null,
		projectId: null,
		dunningPausedAt: null,
		dunningPausedNote: null,
		pdfFrozenAt: '2026-03-02T10:00:00',
		pdfLanguage: null,
		isOverdue: false,
		amountSettled: '0.00',
		amountDue: '100.00',
		version: 3,
		createdAt: '2026-03-01T00:00:00',
		updatedAt: '2026-03-05T00:00:00',
		lines: [],
		...partial,
	}) as unknown as InvoiceResponse;

const reglement = {
	id: 7,
	journalEntryId: 11,
	amount: '10.00',
	settledOn: '2026-03-05',
	settlementType: 'internal_account',
	writeOffNature: null,
	feeAmount: '0.00',
	cancellable: true,
	cancelBlockedBy: null,
	cancelBlockedLabel: null,
	cancelBlockedDocumentId: null,
};
const rapproche = {
	...reglement,
	id: 8,
	settlementType: 'bank_transfer',
	cancellable: false,
	cancelBlockedBy: 'MATCHED_BANK_TRANSACTION',
	cancelBlockedDocumentId: 33,
};

const RESEAU = { code: 'NETWORK_ERROR', status: 0, message: 'x' };
const CONFLIT = { code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'x' };
const REFUS = { code: 'VALIDATION_ERROR', status: 400, message: 'Trop-perçu.' };

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const bouton = (id: string) => tid(id) as HTMLButtonElement | null;
const montant = () => document.getElementById('settle-amount') as HTMLInputElement | null;
const titre = () => document.querySelector('h1');
const souffler = () => new Promise((r) => setTimeout(r, 30));

async function ouvrir() {
	await waitFor(() => expect(bouton('settle-open')?.disabled).toBe(false));
	bouton('settle-open')!.focus();
	await fireEvent.click(bouton('settle-open')!);
	await waitFor(() => expect(tid('settle-panel')).not.toBeNull());
}
/** Le règlement envoyé, sa réponse retenue. */
async function envoyer() {
	let fin!: { ok: (v: unknown) => void; ko: (e: unknown) => void };
	api.settleInvoice.mockReturnValueOnce(new Promise((ok, ko) => (fin = { ok, ko })));
	await ouvrir();
	await reglerParCompte();
	// Un vrai clic pose le curseur sur le bouton ; `fireEvent.click` non.
	bouton('settle-confirm')!.focus();
	await fireEvent.click(bouton('settle-confirm')!);
	await waitFor(() => expect(api.settleInvoice).toHaveBeenCalled());
	return fin;
}
/** Retient la prochaine relecture de la facture. */
function retenirRelecture() {
	let rendre!: (f: InvoiceResponse) => void;
	api.getInvoice.mockReturnValueOnce(new Promise((ok) => (rendre = ok)));
	return (f: InvoiceResponse) => rendre(f);
}

beforeEach(() => {
	pageState.params = { id: '5' };
	featureFlags.setSmtpConfigured(true);
	api.getInvoice.mockResolvedValue(facture());
	api.listInvoiceSettlements.mockResolvedValue([reglement, rapproche]);
	api.getBlob.mockRejectedValue({ code: 'INVOICE_PDF_GONE', status: 410, message: 'x' });
});
afterEach(() => {
	cleanup();
	nav.before.length = 0;
	resetUnsavedChangesForTests();
	vi.clearAllMocks();
	for (const m of Object.values(api)) m.mockReset();
});

describe('fiche facture — le panneau de règlement (116-4a, #2277)', () => {
	it('un panneau dans la page, sous le titre et au-dessus du contenu ; focus au premier champ (AC-1, AC-3)', async () => {
		render(Page);
		await ouvrir();
		expect(document.querySelector('[role="dialog"]')).toBeNull();
		await waitFor(() => expect(document.activeElement?.id).toBe('settle-type'));
		expect(document.querySelector('[id^="settle-"][id$="-error"]')).toBeNull();
		const suit = (a: Element, b: Element) =>
			Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
		expect(suit(titre()!, tid('settle-panel')!)).toBe(true);
		expect(suit(tid('settle-panel')!, tid('invoice-detail-date')!)).toBe(true);
	});

	/** La liste close de D2, telle que la page la montre avec toutes les conditions réunies. */
	const GESTES = [
		'settle-open',
		'write-off-open',
		'send-email-button',
		'invoice-credit-note-button',
		'invoice-unvalidate-button',
		'invoice-pdf-refreeze-button',
		'invoice-reassign-project-button',
		'invoice-settlement-cancel',
		'invoice-settlement-cancel-reconciliation',
		'reminder-history-cancel',
	];

	// MUTATION : un geste laissé actif ; le `fieldset` retiré.
	it.each([
		{ rappels: 'actifs', geste: 'dunning-pause-button', partiel: {}, original: ['replace'] },
		{
			rappels: 'suspendus',
			geste: 'dunning-resume-button',
			partiel: { dunningPausedAt: '2026-11-01T10:00:00' },
			original: ['replace'],
		},
		{
			rappels: 'actifs, facture émise ailleurs',
			geste: 'dunning-pause-button',
			partiel: { pdfOrigin: 'external' as const },
			original: ['replace', 'reattach'],
		},
	])('rappels $rappels : chaque geste s’éteint, la phrase le dit, tout revient (AC-8)', async (cas) => {
		api.getInvoice.mockResolvedValue(facture(cas.partiel));
		render(Page);
		// « Refiger » et « Joindre de nouveau » n'existent qu'après un 410 au téléchargement.
		await waitFor(() => expect(tid('invoice-download-pdf')).not.toBeNull());
		await fireEvent.click(tid('invoice-download-pdf')!);
		const attendus = [
			...GESTES.filter((g) => !('pdfOrigin' in cas.partiel) || g !== 'invoice-pdf-refreeze-button'),
			cas.geste,
			...cas.original.map((g) => `invoice-original-pdf-${g}`),
		];
		await waitFor(() => expect(attendus.filter((g) => tid(g) === null)).toEqual([]));
		const eteints = () => attendus.filter((g) => tid(g)!.matches(':disabled'));
		await waitFor(() => expect(eteints()).toEqual([]));

		await ouvrir();
		expect(eteints()).toEqual(attendus);
		expect(tid('settle-panel-open-note')?.textContent?.trim()).toBeTruthy();
		// Les lectures restent ; aucun autre bouton de l'en-tête n'écrit.
		expect(tid('invoice-download-pdf')!.matches(':disabled')).toBe(false);
		const enTete = [...tid('settle-open')!.parentElement!.querySelectorAll('button')];
		expect(enTete.filter((b) => !b.matches(':disabled')).map((b) => b.textContent?.trim())).toEqual([
			'Imprimer / Télécharger PDF',
			"Voir l'écriture comptable",
		]);
		for (const b of enTete.filter((b) => b.matches(':disabled'))) {
			expect(b.getAttribute('aria-describedby')).toBe(tid('settle-panel-open-note')!.id);
		}

		await fireEvent.click(tid('settle-cancel')!);
		await waitFor(() => expect(eteints()).toEqual([]));
		expect(tid('settle-panel-open-note')).toBeNull();
	});

	it.each([
		['*Annuler*', () => fireEvent.click(tid('settle-cancel')!)],
		['Échap', () => fireEvent.keyDown(montant()!, { key: 'Escape' })],
	])('%s : fermé, focus au bouton d’ouverture (AC-2)', async (_nom, fermer) => {
		render(Page);
		await ouvrir();
		await waitFor(() => expect(document.activeElement?.id).toBe('settle-type'));
		await fermer();
		await waitFor(() => expect(montant()).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(tid('settle-open')));
	});

	// MUTATION : focus rendu avant la relecture, ou au bouton éteint.
	it('règlement partiel : le bouton reste éteint, puis reçoit le focus, la relecture finie (AC-2)', async () => {
		render(Page);
		const fin = await envoyer();
		const apres = facture({ version: 4, amountSettled: '40.00', amountDue: '60.00' });
		const rendre = retenirRelecture();
		fin.ok({ invoice: apres, fullySettled: false });
		await waitFor(() => expect(montant()).toBeNull());
		await souffler();
		expect(bouton('settle-open')!.disabled).toBe(true);
		rendre(apres);
		await waitFor(() => expect(document.activeElement).toBe(tid('settle-open')));
	});

	// MUTATION : au bouton relu après une issue inconnue ou un conflit.
	it.each([
		['facture soldée', { ok: { invoice: facture({ paidAt: '2026-03-05', amountDue: '0.00' }), fullySettled: true } }, facture({ paidAt: '2026-03-05', amountDue: '0.00' })],
		['issue inconnue', { ko: RESEAU }, facture()],
		['conflit de version', { ko: CONFLIT }, facture({ version: 4 })],
	] as [string, { ok?: unknown; ko?: unknown }, InvoiceResponse][])(
		'%s : focus au titre, la relecture finie (AC-2)',
		async (_nom, issue, relue) => {
			render(Page);
			const fin = await envoyer();
			const rendre = retenirRelecture();
			api.getInvoice.mockResolvedValue(relue);
			if (issue.ko) fin.ko(issue.ko);
			else fin.ok(issue.ok);
			await waitFor(() => expect(montant()).toBeNull());
			rendre(relue);
			await waitFor(() => expect(document.activeElement).toBe(titre()));
			await souffler();
			expect(document.activeElement).toBe(titre());
			expect(notify.notifyError).not.toHaveBeenCalled();
		},
	);

	it('le curseur posé ailleurs pendant la relecture y reste', async () => {
		render(Page);
		const fin = await envoyer();
		const rendre = retenirRelecture();
		fin.ko(RESEAU);
		await waitFor(() => expect(montant()).toBeNull());
		tid('invoice-download-pdf')!.focus();
		rendre(facture());
		await waitFor(() => expect(bouton('settle-open')!.disabled).toBe(false));
		await souffler();
		expect(document.activeElement).toBe(tid('invoice-download-pdf'));
	});

	// MUTATION : toast remis.
	it('refus du serveur : dans le panneau, une fois, sans notification (AC-10, D4)', async () => {
		render(Page);
		const fin = await envoyer();
		fin.ko(REFUS);
		await waitFor(() => expect(tid('settle-error')?.textContent).toContain('Trop-perçu.'));
		expect(document.body.textContent?.split('Trop-perçu.')).toHaveLength(2);
		expect(notify.notifyError).not.toHaveBeenCalled();
		await waitFor(() => expect(document.activeElement).toBe(tid('settle-confirm')));
	});

	it.each([
		['l’adresse a changé', () => (pageState.params = { id: '6' })],
		['la page est quittée', () => cleanup()],
	])('refus, %s pendant l’envoi : la notification paraît, aucun panneau (D4)', async (_nom, partir) => {
		render(Page);
		const fin = await envoyer();
		partir();
		await waitFor(() => expect(montant()).toBeNull());
		fin.ko(REFUS);
		await waitFor(() => expect(notify.notifyError).toHaveBeenCalledExactlyOnceWith('Trop-perçu.'));
		expect(montant()).toBeNull();
	});

	// Revue P1, M3. MUTATION : l'issue relue en silence ; la relecture faite sur la facture d'arrivée.
	it.each([
		{ nom: 'issue inconnue, page quittée', issue: RESEAU, texte: /F-2026-005 n’est pas connue.*Ouvrez la facture/, partir: cleanup },
		{ nom: 'conflit, page quittée', issue: CONFLIT, texte: /F-2026-005 n’a pas été enregistré.*Ouvrez la facture/, partir: cleanup },
		{ nom: 'issue inconnue, autre facture', issue: RESEAU, texte: /F-2026-005 n’est pas connue/, partir: () => (pageState.params = { id: '6' }) },
		{ nom: 'conflit, autre facture', issue: CONFLIT, texte: /F-2026-005 n’a pas été enregistré/, partir: () => (pageState.params = { id: '6' }) },
	])(
		'$nom pendant l’envoi : une notification nomme la facture, rien sur la page',
		async ({ issue, texte, partir }) => {
			render(Page);
			const fin = await envoyer();
			partir();
			await waitFor(() => expect(montant()).toBeNull());
			await souffler();
			fin.ko(issue);
			await waitFor(() =>
				expect(notify.notifyError).toHaveBeenCalledExactlyOnceWith(expect.stringMatching(texte)),
			);
			await souffler();
			expect(document.body.textContent).not.toContain('F-2026-005 n’');
			expect(tid('settle-unknown-outcome') ?? tid('settle-conflict')).toBeNull();
		},
	);

	// MUTATION : panneau laissé ouvert au changement de facture.
	it('la fiche passe à une autre facture : panneau fermé, rien de repris (AC-9)', async () => {
		render(Page);
		await ouvrir();
		await fireEvent.input(montant()!, { target: { value: '12.35' } });
		pageState.params = { id: '6' };
		await waitFor(() => expect(montant()).toBeNull());
		await waitFor(() => expect(bouton('settle-open')?.disabled).toBe(false));
		await ouvrir();
		expect(montant()!.value).toBe('100.00');
		expect(api.settleInvoice).not.toHaveBeenCalled();
	});

	// MUTATION : garde retirée ; garde gardée après le règlement.
	it('départ : retenu avec une saisie ou pendant l’envoi, libre une fois le règlement enregistré (AC-11)', async () => {
		const partir = () => {
			const cancel = vi.fn();
			for (const fn of nav.before) {
				fn({ type: 'link', to: { url: new URL('http://localhost/contacts') }, cancel });
			}
			return cancel.mock.calls.length > 0;
		};
		render(Page);
		await ouvrir();
		expect(partir()).toBe(false);
		await fireEvent.click(tid('settle-cancel')!);
		await waitFor(() => expect(montant()).toBeNull());
		const fin = await envoyer();
		expect(partir()).toBe(true);
		fin.ok({ invoice: facture({ version: 4 }), fullySettled: false });
		await waitFor(() => expect(montant()).toBeNull());
		expect(partir()).toBe(false);
	});
});
