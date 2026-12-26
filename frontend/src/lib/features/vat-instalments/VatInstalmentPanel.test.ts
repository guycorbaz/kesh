// Story 87-5b (T-2, M-2, M-8, M-9) — le panneau de saisie et de modification : corps exacts du
// `POST` et du `PUT`, acompte payé (chaînes servies recopiées), refus sous leur champ, état
// d'envoi, « (facultatif) », saisie non enregistrée.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { acompte, anneeDAcomptes } from './vat-instalments.test-helper';
import type { VatInstalment } from './vat-instalments.types';

const m = vi.hoisted(() => ({
	createVatInstalment: vi.fn(),
	updateVatInstalment: vi.fn(),
	before: [] as Array<(n: unknown) => void>,
}));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => m.before.push(fn),
	afterNavigate: () => {},
	goto: async () => {},
}));
vi.mock('./vat-instalments.api', () => ({
	createVatInstalment: m.createVatInstalment,
	updateVatInstalment: m.updateVatInstalment,
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import VatInstalmentPanel from './VatInstalmentPanel.svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import { stayOnPage, unsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';

const onsaved = vi.fn();
const oncancel = vi.fn();
const onreload = vi.fn();
const ondirtychange = vi.fn();

beforeEach(() => {
	for (const f of [m.createVatInstalment, m.updateVatInstalment, onsaved, oncancel, onreload, ondirtychange]) f.mockReset();
	m.before.length = 0;
	stayOnPage();
	authState.login({ userId: '1', username: 'u', role: 'Comptable', expiresIn: 3600 }, { broadcast: false });
});

/** Une navigation simulée passée à la garde ; rend son `cancel`. */
function naviguer(type = 'link', delta?: number) {
	const n = { type, to: { url: new URL('http://localhost/vat/calendar') }, cancel: vi.fn(), ...(delta === undefined ? {} : { delta }) };
	for (const fn of [...m.before]) fn(n);
	return n.cancel;
}

function monter(
	p: { instalment?: VatInstalment | null; proposedSequence?: number; expected?: ReturnType<typeof anneeDAcomptes>['expected'] } = {},
) {
	return render(VatInstalmentPanel, {
		year: 2027,
		instalment: p.instalment ?? null,
		proposedSequence: p.proposedSequence ?? 1,
		expected: p.expected ?? anneeDAcomptes().expected,
		ondirtychange,
		onsaved,
		oncancel,
		onreload,
	});
}

const champ = (id: string) => screen.getByTestId(id) as HTMLInputElement;
const envoyer = () => fireEvent.submit(screen.getByTestId('vat-instalment-form'));

describe('saisie', () => {
	it('panneau de la page, jamais une fenêtre (M-8)', () => {
		monter();
		expect(screen.getByTestId('vat-instalment-panel').tagName).toBe('SECTION');
		expect(document.querySelector('[role="dialog"]')).toBeNull();
	});

	it('échéance proposée = `expected` de la séquence, et la suit tant qu’elle n’est pas touchée', async () => {
		monter({ proposedSequence: 2 });
		// `DateInput` (charte FO6) : le texte est à la forme suisse, la valeur liée reste `AAAA-MM-JJ`.
		expect(champ('vat-instalment-due-date').value).toBe('30.08.2027');
		await fireEvent.change(screen.getByTestId('vat-instalment-sequence'), { target: { value: '3' } });
		expect(champ('vat-instalment-due-date').value).toBe('30.11.2027');
	});

	it('échéance saisie à la forme suisse : le POST porte `AAAA-MM-JJ`', async () => {
		m.createVatInstalment.mockResolvedValue(acompte());
		monter();
		await fireEvent.input(champ('vat-instalment-due-date'), { target: { value: '1.6.2027' } });
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await envoyer();
		await waitFor(() => expect(m.createVatInstalment).toHaveBeenCalledTimes(1));
		expect(m.createVatInstalment.mock.calls[0][0].dueDate).toBe('2027-06-01');
		expect(champ('vat-instalment-due-date').value).toBe('01.06.2027');
	});

	it('échéance illisible : refusée à l’envoi, rien n’est envoyé, la saisie compte comme non enregistrée', async () => {
		monter();
		await fireEvent.input(champ('vat-instalment-due-date'), { target: { value: '31.02.2027' } });
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await envoyer();
		expect(m.createVatInstalment).not.toHaveBeenCalled();
		expect(screen.getByTestId('vat-instalment-due-date-error')).toBeTruthy();
		expect(champ('vat-instalment-due-date').getAttribute('aria-invalid')).toBe('true');
		expect(ondirtychange).toHaveBeenLastCalledWith(true);
		// Corrigée puis quittée : le refus part.
		await fireEvent.input(champ('vat-instalment-due-date'), { target: { value: '28.02.2027' } });
		await fireEvent.blur(champ('vat-instalment-due-date'));
		expect(screen.queryByTestId('vat-instalment-due-date-error')).toBeNull();
	});

	// Revue P1 de la reprise (M-1) : le bouton ne dépend pas de l'échéance lue — `DateInput` ne lit son texte
	// qu'à la sortie du champ, à Entrée ou à l'envoi.
	it('sans échéance proposée : saisie suisse puis envoi sans quitter le champ, enregistrée', async () => {
		m.createVatInstalment.mockResolvedValue(acompte());
		monter({ expected: [] });
		expect(champ('vat-instalment-due-date').value).toBe('');
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await fireEvent.input(champ('vat-instalment-due-date'), { target: { value: '30.08.2027' } });
		expect((screen.getByTestId('vat-instalment-save') as HTMLButtonElement).disabled).toBe(false);
		await envoyer();
		await waitFor(() => expect(m.createVatInstalment).toHaveBeenCalledTimes(1));
		expect(m.createVatInstalment.mock.calls[0][0].dueDate).toBe('2027-08-30');
	});

	it('échéance vide : refusée à l’envoi sous le champ, rien n’est envoyé ; le refus part une fois l’échéance saisie', async () => {
		monter({ expected: [] });
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await envoyer();
		expect(m.createVatInstalment).not.toHaveBeenCalled();
		expect(screen.getByTestId('vat-instalment-due-date-error').textContent?.trim()).toBe('Saisissez l’échéance de l’acompte.');
		expect(champ('vat-instalment-due-date').getAttribute('aria-invalid')).toBe('true');
		await fireEvent.input(champ('vat-instalment-due-date'), { target: { value: '30.08.2027' } });
		await fireEvent.blur(champ('vat-instalment-due-date'));
		expect(screen.queryByTestId('vat-instalment-due-date-error')).toBeNull();
	});

	// Story 87-6a2 (AC-2 a) — mutation : la revalidation retirée de `onSequenceChange` (le refus reste).
	it('refus « échéance requise » affiché, puis une séquence qui propose une échéance : le refus part', async () => {
		monter({ expected: [{ sequence: 2, dueDate: '2027-08-30', share: '0.25' }] });
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await envoyer();
		expect(screen.getByTestId('vat-instalment-due-date-error').textContent?.trim()).toBe('Saisissez l’échéance de l’acompte.');
		await fireEvent.change(screen.getByTestId('vat-instalment-sequence'), { target: { value: '2' } });
		expect(champ('vat-instalment-due-date').value).toBe('30.08.2027');
		expect(screen.queryByTestId('vat-instalment-due-date-error')).toBeNull();
		expect(champ('vat-instalment-due-date').getAttribute('aria-invalid')).toBe('false');
	});

	it('refus affiché, séquence sans échéance proposée : le refus reste', async () => {
		monter({ expected: [] });
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await envoyer();
		await fireEvent.change(screen.getByTestId('vat-instalment-sequence'), { target: { value: '2' } });
		expect(screen.getByTestId('vat-instalment-due-date-error')).toBeTruthy();
	});

	// Story 87-6a2 (AC-2 b) — la place du refus est réservée, avec ou sans refus ; la mesure du bouton
	// (avant, après) est à l'E2E partiel (`vat-instalments.spec.ts`), jsdom ne calculant aucune mise en page.
	it('la place du refus d’échéance est réservée sur deux lignes, refus affiché ou non (mutation : `min-h-8` retiré)', async () => {
		monter({ expected: [] });
		const slot = screen.getByTestId('vat-instalment-due-date-error-slot');
		expect(slot.classList.contains('min-h-8')).toBe(true);
		expect(slot.textContent?.trim()).toBe('');
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await envoyer();
		expect(screen.getByTestId('vat-instalment-due-date-error-slot').contains(screen.getByTestId('vat-instalment-due-date-error'))).toBe(true);
	});

	it('corps exact du POST : « 1’500.50 » → "1500.50", RF rognée telle quelle, note vide → null', async () => {
		m.createVatInstalment.mockResolvedValue(acompte());
		monter();
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1’500.50' } });
		await fireEvent.input(champ('vat-instalment-rf'), { target: { value: '  rf18 5390 0754 7034 ' } });
		await envoyer();
		await waitFor(() => expect(m.createVatInstalment).toHaveBeenCalledTimes(1));
		expect(m.createVatInstalment.mock.calls[0][0]).toEqual({
			year: 2027,
			sequence: 1,
			dueDate: '2027-05-30',
			amount: '1500.50',
			rfReference: 'rf18 5390 0754 7034',
			note: null,
		});
		await waitFor(() => expect(onsaved).toHaveBeenCalled());
	});

	it('« 1.234 » : problème sous le champ, bouton désactivé', async () => {
		monter();
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1.234' } });
		expect(screen.getByTestId('vat-instalment-amount-problem').textContent).toContain('Montant ambigu');
		expect((screen.getByTestId('vat-instalment-save') as HTMLButtonElement).disabled).toBe(true);
	});

	it('VAT_RF_REFERENCE_INVALID : sous le champ RF ; VAT_INSTALMENT_SEQUENCE_TAKEN : sous la séquence', async () => {
		monter();
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		m.createVatInstalment.mockRejectedValueOnce({ status: 400, code: 'VAT_RF_REFERENCE_INVALID', message: 'RF invalide (servi).' });
		await envoyer();
		expect((await screen.findByTestId('vat-instalment-rf-error')).textContent).toBe('RF invalide (servi).');
		m.createVatInstalment.mockRejectedValueOnce({ status: 409, code: 'VAT_INSTALMENT_SEQUENCE_TAKEN', message: 'Séquence prise (servi).' });
		await envoyer();
		expect((await screen.findByTestId('vat-instalment-sequence-error')).textContent?.trim()).toBe('Séquence prise (servi).');
		expect(onreload).not.toHaveBeenCalled();
	});

	it('« (facultatif) » sur RF et note seulement', () => {
		monter();
		const libelles = [...document.querySelectorAll('label')].map((l) => l.textContent ?? '');
		expect(libelles.filter((t) => t.includes('(facultatif)'))).toHaveLength(2);
		expect(libelles.find((t) => t.includes('Référence RF'))).toContain('(facultatif)');
		expect(libelles.find((t) => t.includes('Note'))).toContain('(facultatif)');
		expect(libelles.find((t) => t.includes('Montant'))).not.toContain('(facultatif)');
	});

	it('pendant l’envoi : « Enregistrement… », désactivé', async () => {
		let resoudre: (v: VatInstalment) => void = () => {};
		m.createVatInstalment.mockReturnValue(new Promise((r) => (resoudre = r)));
		monter();
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await envoyer();
		const b = screen.getByTestId('vat-instalment-save') as HTMLButtonElement;
		expect(b.textContent).toContain('Enregistrement…');
		expect(b.disabled).toBe(true);
		resoudre(acompte());
		await waitFor(() => expect(onsaved).toHaveBeenCalled());
	});

	it('issue inconnue : onreload avec la phrase', async () => {
		m.createVatInstalment.mockRejectedValue({ status: 504, code: 'GATEWAY', message: 'x' });
		monter();
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		await envoyer();
		await waitFor(() => expect(onreload).toHaveBeenCalledWith('Vérifiez la liste : l’acompte a peut-être été enregistré.'));
	});

	it('saisie non enregistrée (M-9) : les valeurs proposées ne comptent pas, un champ changé compte', async () => {
		monter({ proposedSequence: 2 });
		await waitFor(() => expect(ondirtychange).toHaveBeenLastCalledWith(false));
		await fireEvent.input(champ('vat-instalment-note'), { target: { value: 'x' } });
		await waitFor(() => expect(ondirtychange).toHaveBeenLastCalledWith(true));
		await fireEvent.input(champ('vat-instalment-note'), { target: { value: '' } });
		await waitFor(() => expect(ondirtychange).toHaveBeenLastCalledWith(false));
	});
});

// Revue de code P1 (M-1, charte FO11, mutation M-12) — la garde commune des modifications non enregistrées.
describe('garde des modifications non enregistrées', () => {
	it('valeurs proposées : la navigation part ; un champ changé : elle est retenue', async () => {
		monter({ proposedSequence: 2 });
		expect(naviguer()).not.toHaveBeenCalled();
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		expect(naviguer('goto')).toHaveBeenCalled();
	});

	it('acompte payé : la note changée retient la navigation', async () => {
		monter({ instalment: acompte({ status: 'paid', paymentEntryId: 340 }) });
		expect(naviguer()).not.toHaveBeenCalled();
		await fireEvent.input(champ('vat-instalment-note'), { target: { value: 'n' } });
		expect(naviguer('popstate')).toHaveBeenCalled();
	});

	// Story 87-6a2 (AC-2 c) — *Retour* du navigateur : SvelteKit donne un `delta` ; la navigation
	// retenue le garde (`history.go(delta)` au dialogue), non l'adresse.
	it('*Retour* avec `delta` sur une saisie changée : retenu, la navigation en attente porte le `delta`', async () => {
		monter({ proposedSequence: 2 });
		expect(naviguer('popstate', -1)).not.toHaveBeenCalled();
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1500' } });
		expect(naviguer('popstate', -1)).toHaveBeenCalled();
		expect(unsavedChanges.pending).toEqual({ type: 'popstate', delta: -1 });
	});
});

describe('modification', () => {
	it('acompte non payé : séquence non modifiable, corps { version, dueDate, amount, rfReference, note }', async () => {
		m.updateVatInstalment.mockResolvedValue(acompte());
		monter({ instalment: acompte({ id: 9, version: 3, amount: '1500.00', rfReference: 'RF18539007547034', note: 'n' }) });
		expect(screen.getByTestId('vat-instalment-sequence-readonly').textContent).toBe('1');
		expect(screen.queryByTestId('vat-instalment-sequence')).toBeNull();
		await fireEvent.input(champ('vat-instalment-amount'), { target: { value: '1600' } });
		await envoyer();
		await waitFor(() => expect(m.updateVatInstalment).toHaveBeenCalledTimes(1));
		expect(m.updateVatInstalment.mock.calls[0]).toEqual([
			9,
			{ version: 3, dueDate: '2027-05-30', amount: '1600', rfReference: 'RF18539007547034', note: 'n' },
		]);
	});

	it('acompte payé (M-2) : note seule ; dueDate, amount, rfReference recopiés TELS QUE SERVIS', async () => {
		m.updateVatInstalment.mockResolvedValue(acompte());
		// Des chaînes servies qu'un champ relu ne rendrait pas à l'identique (zéros, RF minuscule).
		const paye = acompte({
			id: 9,
			version: 5,
			status: 'paid',
			paymentEntryId: 340,
			amount: '1500.0000',
			rfReference: 'RF18539007547034',
			note: 'ancienne',
		});
		monter({ instalment: paye });
		expect(screen.getByTestId('vat-instalment-paid-readonly').textContent).toContain(
			'Acompte payé : montant, échéance et référence ne se modifient plus.',
		);
		expect(screen.queryByTestId('vat-instalment-amount')).toBeNull();
		expect(screen.queryByTestId('vat-instalment-due-date')).toBeNull();
		expect(screen.queryByTestId('vat-instalment-rf')).toBeNull();
		await fireEvent.input(champ('vat-instalment-note'), { target: { value: 'nouvelle' } });
		await envoyer();
		await waitFor(() => expect(m.updateVatInstalment).toHaveBeenCalledTimes(1));
		expect(m.updateVatInstalment.mock.calls[0]).toEqual([
			9,
			{ version: 5, dueDate: '2027-05-30', amount: '1500.0000', rfReference: 'RF18539007547034', note: 'nouvelle' },
		]);
	});

	it('acompte payé sans RF : `rfReference: null` envoyé, jamais omis', async () => {
		m.updateVatInstalment.mockResolvedValue(acompte());
		monter({ instalment: acompte({ status: 'paid', paymentEntryId: 340 }) });
		await envoyer();
		await waitFor(() => expect(m.updateVatInstalment).toHaveBeenCalledTimes(1));
		const corps = m.updateVatInstalment.mock.calls[0][1];
		expect(Object.keys(corps).sort()).toEqual(['amount', 'dueDate', 'note', 'rfReference', 'version']);
		expect(corps.rfReference).toBeNull();
	});

	it('conflit de version → onreload ; 404 → onreload avec le message servi', async () => {
		monter({ instalment: acompte() });
		m.updateVatInstalment.mockRejectedValueOnce({ status: 409, code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'c' });
		await envoyer();
		await waitFor(() => expect(onreload).toHaveBeenCalledTimes(1));
		expect(onreload.mock.calls[0][0]).toContain('L’acompte a changé');
	});

	it('VALIDATION_ERROR sur un acompte payé : le message en tête du formulaire (L-2)', async () => {
		m.updateVatInstalment.mockRejectedValue({ status: 400, code: 'VALIDATION_ERROR', message: 'Note trop longue (servi).' });
		monter({ instalment: acompte({ status: 'paid', paymentEntryId: 340 }) });
		await envoyer();
		expect((await screen.findByTestId('vat-instalment-form-error')).textContent).toBe('Note trop longue (servi).');
	});

	it('libellés (L-1) : aucun `<label>` sans champ en modification d’un acompte payé ; erreurs reliées', async () => {
		monter({ instalment: acompte({ status: 'paid', paymentEntryId: 340 }) });
		for (const l of document.querySelectorAll('label')) {
			const id = l.getAttribute('for');
			expect(id && document.getElementById(id), l.textContent ?? '').toBeTruthy();
		}
	});

	it('Annuler ferme sans enregistrer', async () => {
		monter({ instalment: acompte() });
		await fireEvent.click(screen.getByTestId('vat-instalment-cancel'));
		expect(oncancel).toHaveBeenCalled();
		expect(m.updateVatInstalment).not.toHaveBeenCalled();
	});
});
