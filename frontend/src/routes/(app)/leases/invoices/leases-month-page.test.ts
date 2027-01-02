/**
 * Story 80-5c — l'écran « Loyers du mois » : rien ne s'écrit avant un clic, ce qui part à la
 * validation (M2, M3, M4), l'envoi verrouillé, l'issue inconnue, le compte rendu et le PDF.
 *
 * Patron des `*-page.test.ts` : mocks hoistés AVANT l'import du composant ; `page` réactif.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor, within } from '@testing-library/svelte';
import type { MonthLease } from '$lib/features/leases/leases.types';

vi.mock('$app/state', async () => ({
	page: (await import('./page-state.test-helper.svelte')).pageState
}));
vi.mock('$app/navigation', () => ({
	goto: vi.fn(async (cible: string) => {
		const m = await import('./page-state.test-helper.svelte');
		m.pageState.url = new URL(cible, m.pageState.url);
	}),
	beforeNavigate: () => {},
	afterNavigate: () => {}
}));
import { pageState } from './page-state.test-helper.svelte';
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH'
}));
const auth = vi.hoisted(() => ({ currentUser: { role: 'Comptable', username: 'c', userId: '1' } }));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));

const api = vi.hoisted(() => ({
	getBlob: vi.fn(),
	get: vi.fn(),
	post: vi.fn()
}));
vi.mock('$lib/shared/utils/api-client', async (original) => ({
	...(await original<typeof import('$lib/shared/utils/api-client')>()),
	apiClient: api
}));
const telecharge = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/download', async (original) => ({
	...(await original<typeof import('$lib/shared/utils/download')>()),
	triggerDownload: telecharge
}));

import Page from './+page.svelte';
import { LONG_OPERATION_TIMEOUT_MS } from '$lib/shared/utils/api-client';
import { AUTRE, bail, facture, trimestreVuPlusTard } from '$lib/features/leases/lease-month.test-helper';

const monterLaPage = () => render(Page);
type Vue = ReturnType<typeof monterLaPage>;

const LONG = { timeoutMs: LONG_OPERATION_TIMEOUT_MS, retry: false };
const RACINE = '/api/v1/leases/invoices';
const brouillon = (id: number, over: Partial<MonthLease> = {}) => bail(id, { invoice: facture(id * 10), ...over });
const validee = (id: number, over: Partial<MonthLease> = {}) =>
	bail(id, { invoice: facture(id * 10, { status: 'validated', invoiceNumber: `F-${id}` }), ...over });

/** L'état que rend le serveur, par mois ; à défaut, celui de tous les mois. */
let etats: Record<string, MonthLease[]>;
let vatYearNotSet: boolean;
let sommaires: unknown[];

const lecturesDuMois = () => api.get.mock.calls.filter(([u]) => String(u).startsWith(`${RACINE}?month=`));

/** Les bulles de `bits-ui` observent leur taille ; jsdom n’a pas de `ResizeObserver`. */
vi.stubGlobal(
	'ResizeObserver',
	class {
		observe() {}
		unobserve() {}
		disconnect() {}
	}
);

beforeEach(() => {
	pageState.url = new URL('http://localhost/leases/invoices?month=2027-01');
	auth.currentUser.role = 'Comptable';
	etats = {};
	vatYearNotSet = false;
	sommaires = [];
	telecharge.mockReset();
	api.post.mockReset();
	api.getBlob.mockReset();
	api.get.mockReset();
	api.get.mockImplementation(async (url: string) => {
		if (url.startsWith(`${RACINE}/pdf/contents`)) return sommaires.shift();
		const month = new URL(url, 'http://x').searchParams.get('month') ?? '';
		return { month, vatYearNotSet, leases: etats[month] ?? etats['*'] ?? [] };
	});
	vi.useFakeTimers({ toFake: ['Date'], now: new Date('2027-01-15T10:00:00Z') });
});
afterEach(() => {
	cleanup();
	vi.useRealTimers();
});

async function ouvrir(baux: MonthLease[], mois = '2027-01') {
	etats[mois] = baux;
	pageState.url = new URL(`http://localhost/leases/invoices?month=${mois}`);
	const r = monterLaPage();
	await waitFor(() => expect(r.queryByTestId('month-loading')).toBeNull());
	return r;
}
const texte = (el: Element) => (el.textContent ?? '').replace(/\s+/g, ' ').trim();

describe('l’aperçu', () => {
	it('n’envoie que la lecture de l’état : ni écriture, ni sommaire du PDF', async () => {
		const r = await ouvrir([validee(1)]);
		await fireEvent.click(r.getByTestId('month-prev'));
		await waitFor(() => expect(lecturesDuMois()).toHaveLength(2));
		expect(api.get.mock.calls.map(([u]) => u)).toEqual([`${RACINE}?month=2027-01`, `${RACINE}?month=2026-12`]);
		expect(api.post).not.toHaveBeenCalled();
		expect(api.getBlob).not.toHaveBeenCalled();
	});

	it('s’ouvre sur le mois courant, sans mois ou avec un mois illisible', async () => {
		for (const q of ['', '?month=2027-13']) {
			api.get.mockClear();
			pageState.url = new URL(`http://localhost/leases/invoices${q}`);
			monterLaPage();
			await waitFor(() => expect(lecturesDuMois()[0]?.[0]).toBe(`${RACINE}?month=2027-01`));
			cleanup();
		}
	});

	it('montre l’état, le montant et le total', async () => {
		const r = await ouvrir([bail(1), brouillon(2), validee(3), bail(4, { invoice: facture(40, { status: 'cancelled' }) })]);
		expect(r.getByTestId('month-label').textContent).toBe('janvier 2027');
		const etat = (id: number) => r.getByTestId(`month-state-${id}`).textContent;
		expect([1, 2, 3, 4].map(etat)).toEqual(['À préparer', 'Brouillon', 'Validée', 'Annulée']);
		expect(texte(r.getByTestId('month-net-1'))).toBe('1’500.00');
		expect(texte(r.getByTestId('month-net-4'))).toBe('—');
		expect(texte(r.getByTestId('month-total'))).toBe('Total du mois (3) 4’500.00');
		expect(texte(r.getByTestId('month-total-draft'))).toBe('Brouillon (1) 1’500.00');
		expect(r.getByTestId('month-invoice-3').textContent?.trim()).toBe('F-3');
	});

	it('la période tient sur une ligne dès 1280 px', async () => {
		const r = await ouvrir([bail(1)]);
		const cellule = r.getByTestId('month-row-1').querySelectorAll('td')[3];
		expect(texte(cellule)).toBe('01.01.2027 – 31.01.2027');
		expect(cellule.classList.contains('xl:whitespace-nowrap')).toBe(true);
	});

	it('un trimestre vu en février : pour information, avec un lien, hors du total', async () => {
		const r = await ouvrir([{ ...trimestreVuPlusTard(1), otherInvoices: [AUTRE] }], '2027-02');
		const lien = r.getByTestId('month-other-month-1');
		expect(texte(lien)).toBe('Dans les factures de janvier 2027');
		expect(lien.getAttribute('href')).toBe('/leases/invoices?month=2027-01');
		expect(texte(r.getByTestId('month-total'))).toBe('Total du mois (0) 0.00');
		expect(r.queryByTestId('month-other-invoice-1')).toBeNull();
		expect(r.queryByTestId('month-validate')).toBeNull();
	});

	it('un loyer manqué mène au mois où sa période commence', async () => {
		const r = await ouvrir([bail(1, { due: false, netAmount: null })], '2027-02');
		expect(texte(r.getByTestId('month-missed-1'))).toBe('Non facturé depuis le 01.01.2027');
		expect(r.getByTestId('month-missed-1').getAttribute('href')).toBe('/leases/invoices?month=2027-01');
	});

	it('les pastilles, dont un lien par facture qui paie peut-être le même loyer', async () => {
		const r = await ouvrir([
			bail(1, {
				otherInvoices: [AUTRE, { id: 58, invoiceNumber: null, status: 'draft' }],
				standingOrder: true,
				archived: true,
				tenantAddressIncomplete: true,
				vatCodeIssue: 'inactive'
			})
		]);
		expect(texte(r.getByTestId('month-other-invoice-1'))).toBe(
			'Loyer peut-être déjà facturé : F-2027-0009, Brouillon'
		);
		expect(r.getByTestId('lease-month-other-invoice-1-58').getAttribute('href')).toBe('/invoices/58');
		for (const t of ['address', 'vat-issue', 'standing', 'archived']) r.getByTestId(`month-${t}-1`);
	});

	it('cinquante lignes par page, le total sur toutes ; changer de mois revient à la première', async () => {
		const r = await ouvrir(Array.from({ length: 51 }, (_, i) => bail(i + 1)));
		expect(r.getAllByTestId(/^month-row-/)).toHaveLength(50);
		await fireEvent.click(r.getByTestId('month-pagination-next'));
		await waitFor(() => expect(r.getAllByTestId(/^month-row-/)).toHaveLength(1));
		expect(pageState.url.search).toBe('?month=2027-01&offset=50');
		expect(texte(r.getByTestId('month-total'))).toContain('(51) 76’500.00');
		await fireEvent.click(r.getByTestId('month-next'));
		await waitFor(() => expect(pageState.url.search).toBe('?month=2027-02'));
	});

	it('« Mois suivant » s’éteint au mois qui suit le mois courant', async () => {
		const r = await ouvrir([bail(1)], '2027-02');
		expect((r.getByTestId('month-next') as HTMLButtonElement).disabled).toBe(true);
		r.getByTestId('month-next-disabled-wrapper');
	});

	it('un mois refusé : le refus du serveur, et le chemin du mois courant', async () => {
		api.get.mockRejectedValueOnce({ code: 'LEASE_MONTH_NOT_ALLOWED', status: 400, message: 'Mois refusé.' });
		const r = monterLaPage();
		expect(texte(await r.findByTestId('month-load-error'))).toContain('Mois refusé.');
		expect(r.getByTestId('month-current').getAttribute('href')).toBe('/leases/invoices?month=2027-01');
	});

	it('une lecture en échec n’est pas un mois vide, et se réessaie', async () => {
		api.get.mockRejectedValueOnce({ code: 'NETWORK_ERROR', status: 0, message: 'x' });
		etats['2027-01'] = [];
		const r = monterLaPage();
		await r.findByTestId('month-load-error');
		expect(r.queryByTestId('month-empty')).toBeNull();
		await fireEvent.click(r.getByTestId('month-retry'));
		await r.findByTestId('month-empty');
	});
});

describe('les gestes, selon le rôle et l’étape', () => {
	const plein = (r: Vue) =>
		['month-prepare', 'month-validate', 'month-pdf'].filter((t) => r.queryByTestId(t)?.className.includes('bg-primary'));

	it('un seul bouton plein', async () => {
		const r = await ouvrir([bail(1), brouillon(2), validee(3)]);
		expect(plein(r)).toEqual(['month-prepare']);
		expect((r.getByTestId('month-validate') as HTMLButtonElement).disabled).toBe(false);
		expect((r.getByTestId('month-pdf') as HTMLButtonElement).disabled).toBe(false);
		cleanup();
		expect(plein(await ouvrir([brouillon(2), validee(3)]))).toEqual(['month-validate']);
		cleanup();
		expect(plein(await ouvrir([validee(3)]))).toEqual(['month-pdf']);
	});

	it('Consultation : le PDF seul', async () => {
		auth.currentUser.role = 'Consultation';
		const r = await ouvrir([bail(1), brouillon(2), validee(3)]);
		expect(r.queryByTestId('month-prepare')).toBeNull();
		expect(r.queryByTestId('month-validate')).toBeNull();
		expect(plein(r)).toEqual(['month-pdf']);
	});

	it('Consultation, rien de validé : la raison du bouton éteint est écrite sous lui', async () => {
		auth.currentUser.role = 'Consultation';
		const r = await ouvrir([bail(1), brouillon(2)]);
		expect((r.getByTestId('month-pdf') as HTMLButtonElement).disabled).toBe(true);
		expect(texte(r.getByTestId('month-step-help'))).toBe('Aucune facture validée à imprimer pour ce mois.');
	});

	it('année TVA non réglée : avis, Préparer éteint, lien pour l’Administrateur seulement', async () => {
		vatYearNotSet = true;
		let r = await ouvrir([bail(1)]);
		r.getByTestId('month-vat-year');
		expect(r.queryByTestId('month-vat-year-link')).toBeNull();
		expect((r.getByTestId('month-prepare') as HTMLButtonElement).disabled).toBe(true);
		cleanup();
		auth.currentUser.role = 'Admin';
		r = await ouvrir([bail(1)]);
		expect(r.getByTestId('month-vat-year-link').getAttribute('href')).toBe('/settings/vat');
	});

	it('Valider s’éteint s’il ne reste que des brouillons signalés', async () => {
		const r = await ouvrir([brouillon(1, { otherInvoices: [AUTRE] })]);
		expect((r.getByTestId('month-validate') as HTMLButtonElement).disabled).toBe(true);
		r.getByTestId('month-validate-disabled-wrapper');
	});
});

describe('préparer', () => {
	const REPONSE = {
		month: '2027-01',
		accepted: [
			{
				leaseId: 1,
				invoiceId: 10,
				periodStart: '2027-01-01',
				periodEnd: '2027-01-31',
				totalNet: '1500.0000',
				standingOrder: false,
				warnings: [{ code: 'LEASE_OTHER_INVOICE_IN_PERIOD', details: { invoiceIds: [57] } }]
			}
		],
		failed: [
			{ leaseId: 2, errorCode: 'LEASE_TENANT_ARCHIVED', message: 'x', details: null },
			{ leaseId: 3, errorCode: 'LEASE_PERIOD_ALREADY_INVOICED', message: null, details: { invoiceId: 30 } },
			{ leaseId: 99, errorCode: 'PERIOD_LOCKED', message: 'Verrouillé.', details: null }
		],
		notDue: [{ leaseId: 4, nextPeriodStart: '2027-04-01' }]
	};

	it('sans confirmation ; tout s’éteint pendant l’envoi, puis l’état se relit et le compte rendu s’affiche', async () => {
		let rendre!: (v: unknown) => void;
		api.post.mockReturnValue(new Promise((ok) => (rendre = ok)));
		const r = await ouvrir([bail(1), bail(2), bail(3), bail(4), validee(5), brouillon(6)]);
		await fireEvent.click(r.getByTestId('month-prepare'));
		expect(api.post).toHaveBeenCalledWith(`${RACINE}/prepare`, { month: '2027-01' }, LONG);
		for (const t of ['month-prepare', 'month-validate', 'month-pdf', 'month-prev', 'month-next']) {
			expect((r.getByTestId(t) as HTMLButtonElement).disabled, t).toBe(true);
		}
		expect(texte(r.getByTestId('month-prepare'))).toBe('Préparation…');
		etats['2027-01'] = [brouillon(1, { otherInvoices: [AUTRE] }), bail(2), bail(3), bail(4)];
		rendre(REPONSE);
		const cr = await r.findByTestId('month-report-success');
		expect(texte(cr)).toBe('1 brouillon préparé.');
		expect(r.getByTestId('month-report').getAttribute('role')).toBe('status');
		expect(lecturesDuMois()).toHaveLength(2);

		const refusees = r.getByTestId('month-report-refused');
		expect(texte(refusees)).toContain('Locataire 2, Objet 2 — Le locataire est archivé');
		expect(within(refusees).getAllByRole('link')[0].getAttribute('href')).toBe(
			'/contacts?search=Locataire%202&includeArchived=true'
		);
		expect(texte(refusees)).toContain('Bail n° 99 — Verrouillé.');
		const deja = r.getByTestId('month-report-already');
		expect(within(deja).getByRole('link').getAttribute('href')).toBe('/invoices/30');
		expect(deja.innerHTML).not.toContain('text-error');
		const aControler = r.getByTestId('month-report-warnings');
		expect(texte(aControler)).not.toContain('Refusée');
		expect(within(aControler).getAllByRole('link').map((a) => a.getAttribute('href'))).toEqual([
			'/invoices/10',
			'/invoices/57'
		]);
		expect(texte(r.getByTestId('month-report-not-due'))).toContain('Prochaine période : 01.04.2027');
		expect(r.queryByTestId('month-report-aside')).toBeNull();
	});

	it('la réponse d’un mois que l’on a quitté ne s’affiche pas sous un autre', async () => {
		let rendre!: (v: unknown) => void;
		api.post.mockReturnValue(new Promise((ok) => (rendre = ok)));
		const r = await ouvrir([bail(1)]);
		await fireEvent.click(r.getByTestId('month-prepare'));
		etats['2026-12'] = [bail(1)];
		pageState.url = new URL('http://localhost/leases/invoices?month=2026-12');
		await waitFor(() => expect(r.getByTestId('month-label').textContent).toBe('décembre 2026'));
		rendre(REPONSE);
		await waitFor(() => expect((r.getByTestId('month-prev') as HTMLButtonElement).disabled).toBe(false));
		expect(texte(r.getByTestId('month-report'))).toBe('');
	});

	it('issue inconnue : aucun rejeu, l’état se relit et l’écran le dit', async () => {
		for (const err of [
			{ code: 'TIMEOUT', status: 0, message: 'x' },
			{ code: 'INTERNAL_ERROR', status: 500, message: 'x' }
		]) {
			api.post.mockReset();
			api.get.mockClear();
			api.post.mockRejectedValue(err);
			const r = await ouvrir([bail(1)]);
			await fireEvent.click(r.getByTestId('month-prepare'));
			expect(texte(await r.findByTestId('month-unknown'))).toContain('Voici l’état actuel du mois');
			expect(api.post).toHaveBeenCalledTimes(1);
			expect(lecturesDuMois()).toHaveLength(2);
			cleanup();
		}
	});

	it('issue inconnue et relecture en échec : l’avis ne montre aucun « état actuel », jusqu’à la relecture réussie', async () => {
		api.post.mockRejectedValue({ code: 'NETWORK_ERROR', status: 0, message: 'x' });
		const r = await ouvrir([bail(1)]);
		api.get.mockRejectedValueOnce({ code: 'NETWORK_ERROR', status: 0, message: 'x' });
		await fireEvent.click(r.getByTestId('month-prepare'));
		const avis = texte(await r.findByTestId('month-unknown'));
		expect(avis).toContain('n’a pas pu être relu');
		expect(avis).not.toContain('Voici');
		await fireEvent.click(r.getByTestId('month-retry'));
		await waitFor(() => expect(texte(r.getByTestId('month-unknown'))).toContain('Voici l’état actuel du mois'));
	});

	it('un refus certain se dit tel quel', async () => {
		api.post.mockRejectedValue({ code: 'FORBIDDEN', status: 403, message: 'Interdit.' });
		const r = await ouvrir([bail(1)]);
		await fireEvent.click(r.getByTestId('month-prepare'));
		expect(texte(await r.findByTestId('month-action-error'))).toContain('Interdit.');
		expect(r.queryByTestId('month-unknown')).toBeNull();
	});

	it('aucun brouillon préparé, aucune facture validée : dit sans « 0 »', async () => {
		api.post.mockResolvedValue({ month: '2027-01', accepted: [], failed: [], notDue: [] });
		const r = await ouvrir([bail(1), brouillon(2)]);
		await fireEvent.click(r.getByTestId('month-prepare'));
		expect(texte(await r.findByTestId('month-report-success'))).toBe('Aucun brouillon préparé.');
		await fireEvent.click(r.getByTestId('month-validate'));
		await fireEvent.click(await r.findByTestId('month-validate-confirm'));
		await waitFor(() => expect(texte(r.getByTestId('month-report-success'))).toBe('Aucune facture validée.'));
	});

	it('la facture annulée du mois : le compte rendu dit de la refaire à la main', async () => {
		const deja = (leaseId: number, status: string) => ({
			leaseId,
			errorCode: 'LEASE_PERIOD_ALREADY_INVOICED',
			message: null,
			details: { invoiceId: leaseId * 10, status, invoiceNumber: `F-${leaseId}` }
		});
		api.post.mockResolvedValue({
			month: '2027-01',
			accepted: [],
			failed: [deja(1, 'cancelled'), deja(2, 'validated')],
			notDue: []
		});
		const r = await ouvrir([bail(1), bail(2)]);
		await fireEvent.click(r.getByTestId('month-prepare'));
		const lignes = within(await r.findByTestId('month-report-already')).getAllByRole('listitem').map(texte);
		expect(lignes[0]).toContain('La facture de cette période est annulée : refaites-la à la main si le loyer est dû et pas encore refacturé.');
		expect(lignes[1]).toContain('Cette période a déjà sa facture.');
	});

	it('le focus perdu va au titre du compte rendu, après Préparer et après la confirmation de Valider', async () => {
		api.post.mockResolvedValue({ month: '2027-01', accepted: [], failed: [], notDue: [] });
		const r = await ouvrir([bail(1), brouillon(2)]);
		r.getByTestId('month-prepare').focus();
		await fireEvent.click(r.getByTestId('month-prepare'));
		await waitFor(() => expect(document.activeElement?.id).toBe('month-report-title'));
		r.getByTestId('month-validate').focus();
		await fireEvent.click(r.getByTestId('month-validate'));
		await fireEvent.click(await r.findByTestId('month-validate-confirm'));
		await waitFor(() => expect(texte(r.getByTestId('month-report-success'))).toContain('validée'));
		await waitFor(() => expect(document.activeElement?.id).toBe('month-report-title'));
	});

	it('le focus posé ailleurs pendant l’envoi y reste', async () => {
		let rendre!: (v: unknown) => void;
		api.post.mockReturnValue(new Promise((ok) => (rendre = ok)));
		const r = await ouvrir([bail(1)]);
		r.getByTestId('month-prepare').focus();
		await fireEvent.click(r.getByTestId('month-prepare'));
		const lien = r.getByTestId('month-lease-1');
		lien.focus();
		rendre(REPONSE);
		await r.findByTestId('month-report-success');
		await waitFor(() => expect((r.getByTestId('month-prev') as HTMLButtonElement).disabled).toBe(false));
		expect(document.activeElement).toBe(r.getByTestId('month-lease-1'));
	});

	it('changer de mois retire le compte rendu', async () => {
		api.post.mockResolvedValue(REPONSE);
		const r = await ouvrir([bail(1)]);
		await fireEvent.click(r.getByTestId('month-prepare'));
		await r.findByTestId('month-report-success');
		await fireEvent.click(r.getByTestId('month-prev'));
		await waitFor(() => expect(texte(r.getByTestId('month-report'))).toBe(''));
	});
});

describe('valider', () => {
	const envoyes = () => (api.post.mock.calls[0][1] as { invoices: { invoiceId: number; version: number }[] }).invoices;
	const confirmer = async (r: Vue) => {
		await fireEvent.click(r.getByTestId('month-validate'));
		await fireEvent.click(await r.findByTestId('month-validate-confirm'));
	};

	it('envoie les brouillons du mois à la version affichée ; le signalé n’est ni envoyé ni compté, mais nommé (M3, M4)', async () => {
		api.post.mockResolvedValue({
			accepted: [{ invoiceId: 10, invoiceNumber: 'F-1', contactMarkedClient: true, warnings: [] }],
			failed: [{ invoiceId: 30, errorCode: 'LEASE_INVOICE_SET_ASIDE', message: null, details: { invoiceIds: [58] } }]
		});
		const r = await ouvrir([
			bail(1, { invoice: facture(10, { version: 7, totalNet: '1500.0000' }) }),
			brouillon(2, { otherInvoices: [AUTRE] }),
			bail(3, { invoice: facture(30, { version: 2, totalNet: '800.5000' }) }),
			validee(4)
		]);
		expect(texte(r.getByTestId('month-validate'))).toBe('Valider 2 brouillons');
		await fireEvent.click(r.getByTestId('month-validate'));
		expect(texte(await r.findByTestId('month-validate-body'))).toContain('Total net : CHF 2’300.50.');
		expect(texte(r.getByTestId('month-validate-aside'))).toContain('Locataire 2, Objet 2');
		expect(api.post).not.toHaveBeenCalled();
		await fireEvent.click(r.getByTestId('month-validate-confirm'));
		await r.findByTestId('month-report-success');
		expect(api.post).toHaveBeenCalledWith(`${RACINE}/validate`, expect.anything(), LONG);
		expect(envoyes()).toEqual([
			{ invoiceId: 10, version: 7 },
			{ invoiceId: 30, version: 2 }
		]);
		expect(texte(r.getByTestId('month-report-marked-client'))).toContain('Locataire 1 n’était pas client');
		const deCote = r.getByTestId('month-report-aside');
		expect(within(deCote).getAllByRole('listitem')).toHaveLength(2);
		expect(within(deCote).getAllByRole('link').map((a) => a.getAttribute('href'))).toEqual([
			'/invoices/20',
			'/invoices/57',
			'/invoices/30',
			'/invoices/58'
		]);
		expect(r.queryByTestId('month-report-refused')).toBeNull();
	});

	it('n’envoie jamais le brouillon d’un autre mois (M2)', async () => {
		api.post.mockResolvedValue({ accepted: [], failed: [] });
		const fevrier = { periodStart: '2027-02-01', periodEnd: '2027-02-28' };
		const r = await ouvrir([trimestreVuPlusTard(1), bail(2, { invoice: facture(20, fevrier) })], '2027-02');
		await confirmer(r);
		await waitFor(() => expect(api.post).toHaveBeenCalled());
		expect(envoyes().map((i) => i.invoiceId)).toEqual([20]);
	});

	it('501 brouillons : 500 envoyés, et le total de la confirmation s’y limite', async () => {
		api.post.mockResolvedValue({ accepted: [], failed: [] });
		const r = await ouvrir(
			Array.from({ length: 501 }, (_, i) => bail(i + 1, { invoice: facture(i + 1, { totalNet: '1.0000' }) }))
		);
		await fireEvent.click(r.getByTestId('month-validate'));
		expect(texte(await r.findByTestId('month-validate-body'))).toContain('CHF 500.00');
		await fireEvent.click(r.getByTestId('month-validate-confirm'));
		await waitFor(() => expect(api.post).toHaveBeenCalled());
		expect(envoyes()).toHaveLength(500);
	});

	it('rien à envoyer : le bouton éteint ne compte pas « 0 brouillon »', async () => {
		const r = await ouvrir([brouillon(1, { otherInvoices: [AUTRE] })]);
		const b = r.getByTestId('month-validate') as HTMLButtonElement;
		expect([b.disabled, texte(b)]).toEqual([true, 'Aucun brouillon à valider ensemble']);
	});

	it('annuler la confirmation n’envoie rien', async () => {
		const r = await ouvrir([brouillon(1)]);
		await fireEvent.click(r.getByTestId('month-validate'));
		await fireEvent.click(await r.findByTestId('month-validate-cancel'));
		await waitFor(() => expect(r.queryByTestId('month-validate-dialog')).toBeNull());
		expect(api.post).not.toHaveBeenCalled();
	});
});

describe('le PDF', () => {
	const REPONSE_FICHIER = () => ({
		blob: async () => new Blob(['%PDF']),
		headers: new Headers({ 'Content-Disposition': 'attachment; filename="loyers-2027-01-incomplet.pdf"' })
	});
	const absente = (over: Record<string, unknown> = {}) => ({
		invoiceId: 20,
		invoiceNumber: 'F-2',
		leaseId: 2,
		reason: 'notPrintable',
		errorCode: 'INVOICE_NOT_PDF_READY',
		message: 'Adresse incomplète.',
		...over
	});
	const sommaire = (over: Record<string, unknown> = {}) => ({
		month: '2027-01',
		complete: false,
		printable: [{ invoiceId: 10, invoiceNumber: 'F-1' }],
		absent: [absente()],
		...over
	});

	it('avant le clic : les absentes connues, les brouillons à valider et ceux laissés de côté', async () => {
		const r = await ouvrir([
			validee(1),
			validee(2, { tenantAddressIncomplete: true }),
			validee(3, { standingOrder: true }),
			brouillon(4),
			brouillon(5, { otherInvoices: [AUTRE] }),
			brouillon(6, { standingOrder: true })
		]);
		expect(texte(r.getByTestId('month-pdf-absent-20'))).toMatch(
			/^Locataire 2, Objet 2 : adresse incomplète\. Complétez le contact\. ?F-2$/
		);
		expect(r.getByTestId('month-pdf-absent-contact-20').getAttribute('href')).toBe('/contacts?search=Locataire%202');
		expect(texte(r.getByTestId('month-pdf-absent-30'))).toContain('paie par ordre permanent');
		r.getByTestId('month-pdf-absent-60');
		expect(texte(r.getByTestId('month-pdf-drafts'))).toBe('1 brouillon n’y figure pas : validez-le d’abord.');
		expect(texte(r.getByTestId('month-pdf-aside'))).toMatch(/^1 brouillon laissé de côté/);
	});

	it('lit le sommaire, puis le fichier, avec un long délai et sans rejeu ; dit ce qui manque', async () => {
		sommaires = [
			sommaire({
				absent: [
					absente(),
					absente({ invoiceId: 30, invoiceNumber: 'F-3', leaseId: 3, message: 'Compte bancaire absent.' }),
					absente({ invoiceId: 40, invoiceNumber: 'F-4', leaseId: 4, reason: 'standingOrder', errorCode: null, message: null })
				]
			})
		];
		api.getBlob.mockResolvedValue(REPONSE_FICHIER());
		const r = await ouvrir([
			validee(1),
			validee(2, { tenantAddressIncomplete: true }),
			validee(3),
			validee(4, { standingOrder: true }),
			brouillon(5),
			brouillon(6, { otherInvoices: [AUTRE] })
		]);
		await fireEvent.click(r.getByTestId('month-pdf'));
		const avis = await r.findByTestId('month-pdf-incomplete');
		expect(avis.getAttribute('role')).toBe('alert');
		// L'ordre permanent est voulu : il ne compte pas dans le total.
		expect(texte(avis)).toContain('Factures imprimées : 1 sur 3.');
		expect(api.get).toHaveBeenCalledWith(`${RACINE}/pdf/contents?month=2027-01`, LONG);
		expect(api.getBlob).toHaveBeenCalledWith(`${RACINE}/pdf?month=2027-01`, LONG);
		expect(telecharge).toHaveBeenCalledWith(expect.any(Blob), 'loyers-2027-01-incomplet.pdf');
		expect(texte(r.getByTestId('month-pdf-absent-20'))).toBe('Facture F-2, Locataire 2 : Adresse incomplète.');
		expect(r.getByTestId('month-pdf-absent-contact-20').getAttribute('href')).toContain('/contacts?');
		expect(r.getByTestId('month-pdf-absent-invoice-20').getAttribute('href')).toBe('/invoices/20');
		expect(texte(r.getByTestId('month-pdf-absent-30'))).toBe('Facture F-3, Locataire 3 : Compte bancaire absent.');
		expect(r.queryByTestId('month-pdf-absent-contact-30')).toBeNull();
		expect(texte(r.getByTestId('month-pdf-absent-40'))).toContain('paie par ordre permanent');
		r.getByTestId('month-pdf-drafts');
		r.getByTestId('month-pdf-aside');
	});

	it('un brouillon validé ailleurs : nommé une fois, absent ou dans le fichier, plus jamais « à valider »', async () => {
		// L'état montre encore des brouillons ; le sommaire, lu après, connaît les factures 20, 30, 40 et 50.
		sommaires = [
			sommaire({
				printable: [
					{ invoiceId: 10, invoiceNumber: 'F-1' },
					{ invoiceId: 40, invoiceNumber: 'F-4' },
					{ invoiceId: 50, invoiceNumber: 'F-5' }
				],
				absent: [
					absente(),
					absente({ invoiceId: 30, invoiceNumber: 'F-3', leaseId: 3, reason: 'standingOrder', errorCode: null, message: null })
				]
			})
		];
		api.getBlob.mockResolvedValue(REPONSE_FICHIER());
		const r = await ouvrir([
			validee(1),
			brouillon(2, { tenantAddressIncomplete: true }),
			brouillon(3, { standingOrder: true }),
			brouillon(4),
			brouillon(5, { otherInvoices: [AUTRE] }),
			brouillon(6, { standingOrder: true }),
			brouillon(7)
		]);
		expect(texte(r.getByTestId('month-pdf-drafts'))).toMatch(/^3 brouillons/);
		await fireEvent.click(r.getByTestId('month-pdf'));
		await r.findByTestId('month-pdf-incomplete');
		expect(within(r.getByTestId('month-pdf-absent')).getAllByRole('listitem').map(texte)).toEqual([
			'Locataire 6, Objet 6 : paie par ordre permanent. Brouillon',
			'Facture F-2, Locataire 2 : Adresse incomplète.',
			'Locataire 3, Objet 3 : paie par ordre permanent. F-3'
		]);
		expect(texte(r.getByTestId('month-pdf-drafts'))).toMatch(/^1 brouillon n’y figure pas/);
		expect(r.queryByTestId('month-pdf-aside')).toBeNull();
	});

	it('un fichier complet, ordres permanents mis à part : pas d’avis', async () => {
		sommaires = [sommaire({ complete: true, absent: [] })];
		api.getBlob.mockResolvedValue(REPONSE_FICHIER());
		const r = await ouvrir([validee(1)]);
		await fireEvent.click(r.getByTestId('month-pdf'));
		await waitFor(() => expect(telecharge).toHaveBeenCalled());
		expect(r.queryByTestId('month-pdf-incomplete')).toBeNull();
	});

	it('aucune facture imprimable : l’écran s’arrête au sommaire', async () => {
		sommaires = [sommaire({ printable: [] })];
		const r = await ouvrir([validee(2)]);
		await fireEvent.click(r.getByTestId('month-pdf'));
		await r.findByTestId('month-pdf-nothing');
		r.getByTestId('month-pdf-absent-20');
		expect(api.getBlob).not.toHaveBeenCalled();
	});

	it('le fichier en échec après un sommaire incomplet : l’erreur, sans l’avis, la liste gardée', async () => {
		sommaires = [sommaire()];
		api.getBlob.mockRejectedValue({ code: 'PDF_GENERATION_FAILED', status: 500, message: 'Assemblage manqué.' });
		const r = await ouvrir([validee(1), validee(2)]);
		await fireEvent.click(r.getByTestId('month-pdf'));
		expect(texte(await r.findByTestId('month-pdf-error'))).toContain('Assemblage manqué.');
		expect(r.queryByTestId('month-pdf-incomplete')).toBeNull();
		r.getByTestId('month-pdf-absent-20');
		expect(api.getBlob).toHaveBeenCalledTimes(1);
		expect(telecharge).not.toHaveBeenCalled();
	});

	it('éteint quand l’état suffit à savoir que rien ne s’imprime', async () => {
		for (const [baux, cause] of [
			[[brouillon(2)], 'Aucune facture validée à imprimer pour ce mois.'],
			[
				[validee(1, { standingOrder: true }), validee(3, { tenantAddressIncomplete: true }), brouillon(2)],
				'Aucune facture validée ne peut s’imprimer : voyez la cause de chacune sous les boutons.'
			]
		] as const) {
			const r = await ouvrir([...baux]);
			expect((r.getByTestId('month-pdf') as HTMLButtonElement).disabled).toBe(true);
			await fireEvent.focus(r.getByTestId('month-pdf-disabled-wrapper'));
			await waitFor(() => expect(texte(document.body)).toContain(cause));
			cleanup();
		}
	});
});

describe('recto verso (Story 80-7)', () => {
	const FICHIER = () => ({ blob: async () => new Blob(['%PDF']), headers: new Headers() });
	const SOMMAIRE = () => ({
		month: '2027-01',
		complete: true,
		printable: [{ invoiceId: 10, invoiceNumber: 'F-1' }],
		absent: []
	});
	const RIEN_A_IMPRIMER = 'Aucune facture validée à imprimer pour ce mois.';
	const CASE_DECOCHEE = 'Un seul fichier, à imprimer en recto. Pour imprimer des deux côtés, cochez « Recto verso ».';
	const CASE_COCHEE = 'Un seul fichier, à imprimer en recto verso : chaque facture commence sur une nouvelle feuille, et le dos de sa section de paiement reste blanc.';
	const laCase = (r: Vue) => r.getByTestId('month-pdf-duplex') as HTMLInputElement;
	const aideDe = (r: Vue) => texte(r.getByTestId('month-step-help'));
	const decrite = (r: Vue) =>
		texte(document.getElementById(laCase(r).getAttribute('aria-describedby') as string) as HTMLElement);

	it('décochée au départ, avec son libellé et sa description', async () => {
		const r = await ouvrir([validee(1)]);
		expect(laCase(r).checked).toBe(false);
		expect(laCase(r).labels?.[0]?.textContent?.trim()).toBe('Recto verso');
		expect(decrite(r)).toBe(CASE_DECOCHEE);
	});

	it('décochée, l’adresse ne change pas ; cochée, elle porte doubleSided', async () => {
		sommaires = [SOMMAIRE(), SOMMAIRE()];
		api.getBlob.mockImplementation(async () => FICHIER());
		const r = await ouvrir([validee(1)]);
		await fireEvent.click(r.getByTestId('month-pdf'));
		await waitFor(() => expect(telecharge).toHaveBeenCalledTimes(1));
		expect(api.getBlob).toHaveBeenLastCalledWith(`${RACINE}/pdf?month=2027-01`, LONG);
		await fireEvent.click(laCase(r));
		await fireEvent.click(r.getByTestId('month-pdf'));
		await waitFor(() => expect(telecharge).toHaveBeenCalledTimes(2));
		expect(api.getBlob).toHaveBeenLastCalledWith(`${RACINE}/pdf?month=2027-01&doubleSided=true`, LONG);
		expect(api.get).toHaveBeenLastCalledWith(`${RACINE}/pdf/contents?month=2027-01`, LONG);
	});

	it('une seule phrase d’impression, celle de l’état de la case ; elle tient lieu d’aide à l’étape du PDF', async () => {
		const r = await ouvrir([validee(1)]);
		expect(aideDe(r)).toBe(CASE_DECOCHEE);
		expect(texte(r.getByTestId('month-actions'))).not.toContain(CASE_COCHEE);
		await fireEvent.click(laCase(r));
		expect(aideDe(r)).toBe(CASE_COCHEE);
		expect(decrite(r)).toBe(CASE_COCHEE);
		expect(texte(r.getByTestId('month-actions'))).not.toContain(CASE_DECOCHEE);
		cleanup();

		// À une autre étape, l'aide reste celle de l'étape, et la case garde sa description.
		const avecBrouillon = await ouvrir([validee(1), brouillon(2)]);
		expect(aideDe(avecBrouillon)).toBe('Contrôlez les brouillons, puis validez-les ensemble.');
		expect(decrite(avecBrouillon)).toBe(CASE_DECOCHEE);
		await fireEvent.click(laCase(avecBrouillon));
		expect(decrite(avecBrouillon)).toBe(CASE_COCHEE);
	});

	it('garde sa valeur d’un mois à l’autre ; un mois au bouton éteint ne la montre ni n’en parle', async () => {
		etats['2026-12'] = [bail(9, { invoice: facture(90, { status: 'cancelled' }) })];
		etats['2027-02'] = [validee(2)];
		const r = await ouvrir([validee(1)]);
		await fireEvent.click(laCase(r));
		await fireEvent.click(r.getByTestId('month-prev'));
		// Le mois de décembre lu : son bouton est éteint.
		await waitFor(() => r.getByTestId('month-pdf-disabled-wrapper'));
		expect(r.queryByTestId('month-pdf-duplex')).toBeNull();
		expect(r.getByTestId('month-actions').getAttribute('data-step')).toBe('pdf');
		// L'aide de l'étape dit pourquoi le bouton est éteint, au lieu d'expliquer l'impression.
		expect(aideDe(r)).toBe(RIEN_A_IMPRIMER);
		await fireEvent.click(r.getByTestId('month-next'));
		await fireEvent.click(r.getByTestId('month-next'));
		await waitFor(() => expect(laCase(r).checked).toBe(true));
	});

	it('éteinte pendant l’assemblage', async () => {
		sommaires = [SOMMAIRE()];
		let repondre: (v: unknown) => void = () => {};
		api.getBlob.mockReturnValue(new Promise((resolve) => (repondre = resolve)));
		const r = await ouvrir([validee(1)]);
		expect(laCase(r).disabled).toBe(false);
		await fireEvent.click(r.getByTestId('month-pdf'));
		await waitFor(() => expect(api.getBlob).toHaveBeenCalled());
		expect(laCase(r).disabled).toBe(true);
		repondre(FICHIER());
		await waitFor(() => expect(laCase(r).disabled).toBe(false));
	});
});
