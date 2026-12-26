// Story 87-5b (T-1, T-2 pour le remplacement du panneau, M-1, M-3, M-4, M-8, M-9) — l'écran
// *Acomptes TVA* : statuts servis (libellés et tons de l'Epic 104, valeur inconnue brute), phrase du
// retard aux dates **servies**, lien vers l'écriture de paiement, notices sous la ligne, attendus non
// saisis, résumé, révocation, année non annuelle, Lecteur, `highlight`, liste vide, un seul panneau.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { arriverSur, naviguer, rechercheCourante } from '$lib/features/vat-form/vat-form-page.test-helper.svelte';
import { acompte, anneeDAcomptes } from './vat-instalments.test-helper';
import type { VatInstalmentsOfYear } from './vat-instalments.types';

const m = vi.hoisted(() => ({
	listVatInstalments: vi.fn(),
	createVatInstalment: vi.fn(),
	updateVatInstalment: vi.fn(),
	deleteVatInstalment: vi.fn(),
	getVatSettings: vi.fn(),
	goto: vi.fn(),
	notifySuccess: vi.fn(),
	/** Les rappels `beforeNavigate` posés (garde commune du panneau, revue de code P1, M-1). */
	before: [] as Array<(n: unknown) => void>,
}));

vi.mock('$app/state', async () => {
	const h = await import('$lib/features/vat-form/vat-form-page.test-helper.svelte');
	return { page: h.pageState };
});
vi.mock('$app/navigation', () => ({
	goto: m.goto,
	beforeNavigate: (fn: (n: unknown) => void) => m.before.push(fn),
	afterNavigate: () => {},
}));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatSettings: m.getVatSettings }));
vi.mock('./vat-instalments.api', () => ({
	listVatInstalments: m.listVatInstalments,
	createVatInstalment: m.createVatInstalment,
	updateVatInstalment: m.updateVatInstalment,
	deleteVatInstalment: m.deleteVatInstalment,
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifySuccess: m.notifySuccess, notifyError: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string, args?: Record<string, string | number>) => {
		const texte = args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k) => String(args[k] ?? '')) : fallback;
		return key === 'vat-returns-payment-entry-link' ? `[${key}] ${texte}` : texte;
	},
	i18nLocale: () => 'fr-CH',
}));

import VatInstalmentsScreen from './VatInstalmentsScreen.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { stayOnPage, unsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';

/** Une navigation simulée passée aux gardes ; rend vrai si aucune ne l'a retenue. */
function passe(type: string, href: string, delta?: number): boolean {
	let annulee = false;
	const n = { type, to: { url: new URL(href, 'http://localhost') }, delta, cancel: () => (annulee = true) };
	for (const fn of [...m.before]) fn(n);
	return !annulee;
}

beforeEach(() => {
	for (const f of Object.values(m)) if (typeof f === 'function') f.mockReset();
	m.before.length = 0;
	stayOnPage();
	authState.login({ userId: '1', username: 'u', role: 'Comptable', expiresIn: 3600 }, { broadcast: false });
	m.getVatSettings.mockResolvedValue({ years: [{ year: 2026 }, { year: 2027 }] });
	// `goto` simulé : les gardes posées d'abord, comme SvelteKit, puis la navigation si rien ne la retient.
	m.goto.mockImplementation(async (href: string) => {
		if (passe('goto', href)) naviguer(href);
	});
	arriverSur('/vat/instalments?year=2027');
});

async function monter(d: VatInstalmentsOfYear, canWrite = true): Promise<void> {
	m.listVatInstalments.mockResolvedValue(d);
	render(VatInstalmentsScreen, { canWrite });
	await screen.findByTestId('vat-instalments-content');
}

function ligne(sequence: number): HTMLElement {
	return screen.getAllByTestId('vat-instalment-row').find((e) => e.dataset.sequence === String(sequence))!;
}

const TROIS = anneeDAcomptes({
	instalments: [
		acompte({ id: 7, sequence: 1, status: 'paid', paymentEntryId: 340, paidAmount: '1500.00' }),
		// `interestFrom` servi n'est PAS `dueDate + 1` : l'écran ne le recalcule pas (M-1).
		acompte({ id: 8, sequence: 2, dueDate: '2027-08-30', status: 'overdue', interestFrom: '2027-09-03', rfReference: 'RF18539007547034' }),
		acompte({ id: 9, sequence: 3, dueDate: '2027-11-30', status: 'mystere' }),
	],
});

describe('T-1 — la liste', () => {
	it('lit l’année de l’adresse', async () => {
		await monter(TROIS);
		expect(m.listVatInstalments).toHaveBeenCalledWith(2027);
		expect(screen.getByTestId('vat-instalments-setting').textContent).toContain('Annuel');
	});

	it('statuts servis : « Payé », « En retard », valeur inconnue brute ; data-status servi', async () => {
		await monter(TROIS);
		expect(within(ligne(1)).getByTestId('vat-instalment-status').textContent).toContain('Payé');
		expect(within(ligne(2)).getByTestId('vat-instalment-status').textContent).toContain('En retard');
		expect(within(ligne(3)).getByTestId('vat-instalment-status').textContent).toContain('mystere');
		expect(ligne(3).dataset.status).toBe('mystere');
		expect(ligne(1).dataset.status).toBe('paid');
	});

	it('« Ouvert » pour un acompte ouvert', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte()] }));
		expect(within(ligne(1)).getByTestId('vat-instalment-status').textContent).toContain('Ouvert');
		expect(within(ligne(1)).queryByTestId('vat-instalment-interest')).toBeNull();
	});

	it('phrase du retard aux dates servies (M-1)', async () => {
		await monter(TROIS);
		const p = within(ligne(2)).getByTestId('vat-instalment-interest').textContent ?? '';
		expect(p).toContain('L’échéance du 30.08.2027 est passée');
		expect(p).toContain('depuis le 03.09.2027');
		expect(p).not.toContain('31.08.2027');
	});

	it('acompte payé : lien vers l’écriture, clé réemployée ; aucune suppression (M-3)', async () => {
		await monter(TROIS);
		const lien = within(ligne(1)).getByTestId('vat-instalment-payment-entry');
		expect(lien.getAttribute('href')).toBe('/journal-entries/340');
		expect(lien.textContent).toContain('[vat-returns-payment-entry-link] Voir l’écriture de paiement');
		expect(within(ligne(1)).queryByTestId('vat-instalment-delete')).toBeNull();
		expect(within(ligne(1)).getByTestId('vat-instalment-edit')).toBeTruthy();
		expect(within(ligne(2)).getByTestId('vat-instalment-delete')).toBeTruthy();
	});

	it('montant formaté, RF groupée avec la valeur entière en data-value', async () => {
		await monter(TROIS);
		expect(ligne(1).textContent).toContain('1’500.00');
		const rf = within(ligne(2)).getByTestId('vat-instalment-rf-cell');
		expect(rf.textContent?.trim()).toBe('RF18 5390 0754 7034');
		expect(rf.dataset.value).toBe('RF18539007547034');
	});

	it('notices servies sous la ligne de leur acompte', async () => {
		await monter(
			anneeDAcomptes({
				instalments: [
					acompte({
						notices: [{ code: 'VAT_INSTALMENT_DUE_DATE_UNEXPECTED', params: {}, message: 'Échéance inattendue (servi).' }],
					}),
				],
			}),
		);
		const rang = screen.getByTestId('vat-instalment-notices-row');
		expect(rang.dataset.sequence).toBe('1');
		expect(within(rang).getByTestId('vat-instalment-notice').textContent).toContain('Échéance inattendue (servi).');
		expect(ligne(1).nextElementSibling).toBe(rang);
	});

	it('attendus non saisis : lignes grisées « Attendu », *Saisir* seulement', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte()] }));
		const attendus = screen.getAllByTestId('vat-instalment-expected-row');
		expect(attendus.map((e) => e.dataset.sequence)).toEqual(['2', '3']);
		expect(attendus[0].dataset.status).toBe('expected');
		expect(attendus[0].textContent).toContain('Attendu');
		expect(attendus[0].textContent).toContain('Échéance légale — non saisi');
		expect(within(attendus[0]).getAllByRole('button').map((b) => b.dataset.testid)).toEqual(['vat-instalment-expected-create']);
	});

	it('résumé sans décompte déposé : totaux et phrase d’attente', async () => {
		await monter(anneeDAcomptes({ summary: { invoicedTotal: '3000.00', paidTotal: '1500.00', annualReturnId: null, annualTax: null, remainingToPay: null } }));
		const r = screen.getByTestId('vat-instalments-summary');
		expect(r.textContent).toContain('3’000.00');
		expect(r.textContent).toContain('1’500.00');
		expect(within(r).getByTestId('vat-instalments-remaining-pending').textContent).toContain(
			'Le reste à payer s’affiche une fois le décompte annuel déposé.',
		);
		expect(within(r).queryByTestId('vat-instalments-remaining')).toBeNull();
	});

	it('résumé avec décompte déposé : impôt, reste (à payer, à recevoir), lien vers le décompte', async () => {
		await monter(anneeDAcomptes({ summary: { invoicedTotal: '4500.00', paidTotal: '4500.00', annualReturnId: 31, annualTax: '12000.00', remainingToPay: '7500.00' } }));
		expect(screen.getByTestId('vat-instalments-remaining').textContent).toContain('7’500.00 à payer à l’AFC');
		expect(screen.getByTestId('vat-instalments-annual-return-link').getAttribute('href')).toBe('/vat?returnId=31');
	});

	it('reste négatif : « à recevoir de l’AFC »', async () => {
		await monter(anneeDAcomptes({ summary: { invoicedTotal: '4500.00', paidTotal: '4500.00', annualReturnId: 31, annualTax: '4000.00', remainingToPay: '-500.00' } }));
		expect(screen.getByTestId('vat-instalments-remaining').textContent).toContain('500.00 à recevoir de l’AFC');
	});

	it('révocation : la notice servie en avertissement', async () => {
		await monter(anneeDAcomptes({ notices: [{ code: 'VAT_INSTALMENTS_TOO_LOW', params: {}, message: 'Acomptes trop bas (servi).' }] }));
		const n = screen.getByTestId('vat-instalments-notice');
		expect(n.dataset.code).toBe('VAT_INSTALMENTS_TOO_LOW');
		expect(n.className).toContain('border-warning');
		expect(n.textContent).toContain('Acomptes trop bas (servi).');
	});

	it('année non annuelle : avis, saisie offerte', async () => {
		await monter(anneeDAcomptes({ setting: { method: 'effective', periodicity: 'quarterly' }, expected: [] }));
		expect(screen.getByTestId('vat-instalments-not-yearly').textContent).toContain('art. 86a LTVA');
		expect(screen.getByTestId('vat-instalments-create')).toBeTruthy();
	});

	it('année sans réglage : « Année sans réglage TVA » et l’avis', async () => {
		await monter(anneeDAcomptes({ setting: null, expected: [] }));
		expect(screen.getByTestId('vat-instalments-setting').textContent).toContain('Année sans réglage TVA');
		expect(screen.getByTestId('vat-instalments-not-yearly')).toBeTruthy();
	});

	it('année annuelle : aucun avis', async () => {
		await monter(TROIS);
		expect(screen.queryByTestId('vat-instalments-not-yearly')).toBeNull();
	});

	it('Lecteur : aucun bouton (M-4 : le Comptable, lui, les voit — rôle passé par la page)', async () => {
		await monter(TROIS, false);
		expect(screen.queryByTestId('vat-instalments-create')).toBeNull();
		expect(screen.queryAllByTestId('vat-instalment-edit')).toHaveLength(0);
		expect(screen.queryAllByTestId('vat-instalment-delete')).toHaveLength(0);
		expect(screen.getByTestId('vat-instalments-table').querySelectorAll('button')).toHaveLength(0);
	});

	it('?highlight=<id> met la ligne en évidence', async () => {
		arriverSur('/vat/instalments?year=2027&highlight=8');
		await monter(TROIS);
		expect(ligne(2).dataset.highlighted).toBe('true');
		expect(ligne(1).dataset.highlighted).toBeUndefined();
	});

	it('liste vide (année non annuelle, rien de saisi) : EmptyState et bouton pour un rôle d’écriture', async () => {
		await monter(anneeDAcomptes({ setting: { method: 'effective', periodicity: 'quarterly' }, expected: [] }));
		expect(screen.getByTestId('vat-instalments-empty').textContent).toContain('Aucun acompte saisi pour 2027.');
		expect(screen.getByTestId('vat-instalments-empty-create')).toBeTruthy();
		expect(screen.queryByTestId('vat-instalments-table')).toBeNull();
	});

	it('liste vide, Lecteur : EmptyState sans bouton', async () => {
		await monter(anneeDAcomptes({ setting: null, expected: [] }), false);
		expect(screen.getByTestId('vat-instalments-empty')).toBeTruthy();
		expect(screen.queryByTestId('vat-instalments-empty-create')).toBeNull();
	});

	it('aucun saisi mais des attendus : les lignes attendues, pas d’EmptyState', async () => {
		await monter(anneeDAcomptes());
		expect(screen.queryByTestId('vat-instalments-empty')).toBeNull();
		expect(screen.getAllByTestId('vat-instalment-expected-row')).toHaveLength(3);
	});

	it('changer d’année pousse une entrée d’historique et relit', async () => {
		await monter(TROIS);
		await fireEvent.change(screen.getByTestId('vat-instalments-year-select'), { target: { value: '2026' } });
		await waitFor(() => expect(m.listVatInstalments).toHaveBeenCalledWith(2026));
		expect(rechercheCourante()).toBe('year=2026');
	});
});

describe('T-2 — le panneau dans la page (M-8, M-9, C-5b-11)', () => {
	it('*Saisir un acompte* ouvre le panneau dans la page, aucune fenêtre ; la première séquence libre', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte()] }));
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		const panneau = await screen.findByTestId('vat-instalment-panel');
		expect(panneau.closest('[role="dialog"]')).toBeNull();
		expect(document.querySelector('[role="dialog"]')).toBeNull();
		expect((screen.getByTestId('vat-instalment-sequence') as HTMLSelectElement).value).toBe('2');
		expect((screen.getByTestId('vat-instalment-due-date') as HTMLInputElement).value).toBe('30.08.2027');
		// Le tableau reste monté autour du panneau.
		expect(screen.getByTestId('vat-instalments-table')).toBeTruthy();
	});

	it('*Saisir* d’une ligne attendue pré-remplit séquence et échéance', async () => {
		await monter(anneeDAcomptes());
		await fireEvent.click(screen.getAllByTestId('vat-instalment-expected-create')[2]);
		expect((await screen.findByTestId('vat-instalment-sequence') as HTMLSelectElement).value).toBe('3');
		expect((screen.getByTestId('vat-instalment-due-date') as HTMLInputElement).value).toBe('30.11.2027');
	});

	it('un seul panneau ; sur les seules valeurs proposées, le remplacement est immédiat', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte()] }));
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await screen.findByTestId('vat-instalment-panel');
		await fireEvent.click(screen.getByTestId('vat-instalment-edit'));
		expect(screen.queryByTestId('vat-instalment-abandon-dialog')).toBeNull();
		expect(screen.getAllByTestId('vat-instalment-panel')).toHaveLength(1);
		expect(screen.getByTestId('vat-instalment-sequence-readonly').textContent).toBe('1');
	});

	it('saisie non enregistrée : confirmation avant de remplacer ; Annuler garde la saisie', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte()] }));
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await fireEvent.input(await screen.findByTestId('vat-instalment-amount'), { target: { value: '1500' } });
		await fireEvent.click(screen.getByTestId('vat-instalment-edit'));
		expect(await screen.findByTestId('vat-instalment-abandon-dialog')).toBeTruthy();
		await fireEvent.click(screen.getByTestId('vat-instalment-dialog-cancel'));
		await waitFor(() => expect(screen.queryByTestId('vat-instalment-abandon-dialog')).toBeNull());
		expect((screen.getByTestId('vat-instalment-amount') as HTMLInputElement).value).toBe('1500');
	});

	it('saisie non enregistrée, abandon confirmé : le panneau est remplacé', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte()] }));
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await fireEvent.input(await screen.findByTestId('vat-instalment-amount'), { target: { value: '1500' } });
		await fireEvent.click(screen.getByTestId('vat-instalment-edit'));
		await fireEvent.click(await screen.findByTestId('vat-instalment-dialog-confirm'));
		await waitFor(() => expect(screen.getByTestId('vat-instalment-sequence-readonly')).toBeTruthy());
	});

	// Revue de code P1 (M-1, FO11) — la garde commune retient le changement d'année, *Retour* et un lien.
	it('changer d’année sur une saisie non enregistrée : la garde commune retient la navigation', async () => {
		await monter(anneeDAcomptes());
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await fireEvent.input(await screen.findByTestId('vat-instalment-note'), { target: { value: 'facture AFC' } });
		await fireEvent.change(screen.getByTestId('vat-instalments-year-select'), { target: { value: '2026' } });
		await waitFor(() => expect(m.goto).toHaveBeenCalledWith('?year=2026', expect.anything()));
		expect(unsavedChanges.pending).toMatchObject({ type: 'goto' });
		expect(rechercheCourante()).toBe('year=2027');
		expect((screen.getByTestId('vat-instalments-year-select') as HTMLSelectElement).value).toBe('2027');
		expect(m.listVatInstalments).not.toHaveBeenCalledWith(2026);
		expect(screen.getByTestId('vat-instalment-panel')).toBeTruthy();
		expect(screen.queryByTestId('vat-instalment-abandon-dialog')).toBeNull();
	});

	it('saisie non enregistrée : *Retour* (popstate) et un lien du menu sont retenus', async () => {
		await monter(anneeDAcomptes());
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await fireEvent.input(await screen.findByTestId('vat-instalment-amount'), { target: { value: '12' } });
		expect(passe('popstate', '/vat/calendar', -1)).toBe(false);
		expect(unsavedChanges.pending).toEqual({ type: 'popstate', delta: -1 });
		stayOnPage();
		expect(passe('link', '/vat/calendar')).toBe(false);
	});

	it('sur les seules valeurs proposées, la garde laisse partir', async () => {
		await monter(anneeDAcomptes());
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await screen.findByTestId('vat-instalment-panel');
		expect(passe('link', '/vat/calendar')).toBe(true);
		expect(unsavedChanges.pending).toBeNull();
	});

	it('changer d’année sur les seules valeurs proposées : aucune confirmation, le panneau se ferme', async () => {
		await monter(anneeDAcomptes());
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await screen.findByTestId('vat-instalment-panel');
		await fireEvent.change(screen.getByTestId('vat-instalments-year-select'), { target: { value: '2026' } });
		expect(screen.queryByTestId('vat-instalment-abandon-dialog')).toBeNull();
		await waitFor(() => expect(screen.queryByTestId('vat-instalment-panel')).toBeNull());
	});

	it('Échap ferme le panneau sans confirmation', async () => {
		await monter(anneeDAcomptes());
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		const panneau = await screen.findByTestId('vat-instalment-panel');
		await fireEvent.input(screen.getByTestId('vat-instalment-amount'), { target: { value: '12' } });
		await fireEvent.keyDown(panneau, { key: 'Escape' });
		await waitFor(() => expect(screen.queryByTestId('vat-instalment-panel')).toBeNull());
		expect(screen.queryByTestId('vat-instalment-abandon-dialog')).toBeNull();
	});

	it('enregistré : toast, relecture, la ligne enregistrée mise en évidence', async () => {
		const apres = anneeDAcomptes({ instalments: [acompte({ id: 21, sequence: 1 })] });
		m.listVatInstalments.mockResolvedValueOnce(anneeDAcomptes()).mockResolvedValue(apres);
		render(VatInstalmentsScreen, { canWrite: true });
		await screen.findByTestId('vat-instalments-content');
		m.createVatInstalment.mockResolvedValue(acompte({ id: 21 }));
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await fireEvent.input(await screen.findByTestId('vat-instalment-amount'), { target: { value: '1500' } });
		await fireEvent.submit(screen.getByTestId('vat-instalment-form'));
		await waitFor(() => expect(m.notifySuccess).toHaveBeenCalledWith('Acompte enregistré.'));
		await waitFor(() => expect(ligne(1).dataset.highlighted).toBe('true'));
		expect(screen.queryByTestId('vat-instalment-panel')).toBeNull();
		expect(m.listVatInstalments).toHaveBeenCalledTimes(2);
	});

	it('issue inconnue : relecture et phrase', async () => {
		await monter(anneeDAcomptes());
		m.createVatInstalment.mockRejectedValue({ status: 0, code: 'NETWORK_ERROR', message: 'coupé' });
		await fireEvent.click(screen.getByTestId('vat-instalments-create'));
		await fireEvent.input(await screen.findByTestId('vat-instalment-amount'), { target: { value: '1500' } });
		await fireEvent.submit(screen.getByTestId('vat-instalment-form'));
		expect((await screen.findByTestId('vat-instalments-message')).textContent).toContain(
			'Vérifiez la liste : l’acompte a peut-être été enregistré.',
		);
		expect(m.listVatInstalments).toHaveBeenCalledTimes(2);
		expect(screen.queryByTestId('vat-instalment-panel')).toBeNull();
	});

	it('conflit de version à la modification : relecture et phrase de conflit', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte()] }));
		m.updateVatInstalment.mockRejectedValue({ status: 409, code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'conflit' });
		await fireEvent.click(screen.getByTestId('vat-instalment-edit'));
		await fireEvent.submit(await screen.findByTestId('vat-instalment-form'));
		expect((await screen.findByTestId('vat-instalments-message')).textContent).toContain('L’acompte a changé depuis l’ouverture');
		expect(m.listVatInstalments).toHaveBeenCalledTimes(2);
	});

	it('acompte payé en modification (409 VAT_INSTALMENT_PAID) : relecture et message servi', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte()] }));
		m.updateVatInstalment.mockRejectedValue({ status: 409, code: 'VAT_INSTALMENT_PAID', message: 'Déjà payé (servi).' });
		await fireEvent.click(screen.getByTestId('vat-instalment-edit'));
		await fireEvent.submit(await screen.findByTestId('vat-instalment-form'));
		expect((await screen.findByTestId('vat-instalments-message')).textContent).toContain('Déjà payé (servi).');
	});
});

describe('T-3 (écran) — supprimer', () => {
	it('confirmation, DELETE avec la version, puis relecture', async () => {
		await monter(anneeDAcomptes({ instalments: [acompte({ version: 4 })] }));
		m.deleteVatInstalment.mockResolvedValue(undefined);
		await fireEvent.click(screen.getByTestId('vat-instalment-delete'));
		await fireEvent.click(await screen.findByTestId('vat-instalment-dialog-confirm'));
		await waitFor(() => expect(m.deleteVatInstalment).toHaveBeenCalledWith(7, 4));
		await waitFor(() => expect(m.listVatInstalments).toHaveBeenCalledTimes(2));
	});
});
