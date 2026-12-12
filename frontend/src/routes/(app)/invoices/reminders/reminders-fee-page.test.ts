// Story 67-1b (#401, AC 4, AC 5) — le champ « Frais de ce rappel » sur la page des rappels :
// l'envoi par e-mail relit l'aperçu aux frais saisis, et l'envoi part avec les montants de
// l'aperçu rendu à CES frais ; le rappel manuel envoie `feeAmount` et garde la saisie sur un
// refus D29. Chaque test nomme la MUTATION qu'il attrape.
import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';
import type { ReminderPreviewResponse } from '$lib/features/reminders/reminders.types';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));
vi.mock('$lib/features/dunning/dunning.api', () => ({
	listDunningLevels: vi.fn(async () => [
		{ id: 1, levelNumber: 1, delayDays: 10, feeAmount: '10.00', version: 1 },
		{ id: 2, levelNumber: 2, delayDays: 10, feeAmount: '20.00', version: 1 },
	]),
}));
const api = vi.hoisted(() => ({
	getReminderPreview: vi.fn(),
	sendReminder: vi.fn(),
	recordManualReminder: vi.fn(),
}));
vi.mock('$lib/features/reminders/reminders.api', () => ({
	listReminders: vi.fn(async () => ({
		groups: [
			{
				contactId: 1,
				contactName: 'Client Démo SA',
				hasEmail: true,
				invoices: [
					{
						invoiceId: 5,
						invoiceNumber: 'F-2026-005',
						dueDate: '2026-03-31',
						currentLevel: 1,
						nextLevel: 2,
						terminal: false,
						lastReminderAt: '2026-04-15T08:00:00',
					},
				],
			},
		],
	})),
	getReminderPreview: api.getReminderPreview,
	sendReminder: api.sendReminder,
	sendReminderBatch: vi.fn(),
	recordManualReminder: api.recordManualReminder,
}));

import Page from './+page.svelte';

function apercu(level: number, levelFee: string, feeAmount: string, fees: string): ReminderPreviewResponse {
	return {
		to: 'client@example.invalid',
		language: 'fr-CH',
		level,
		subject: `Rappel ${level} — frais ${feeAmount}`,
		body: `Total avec frais ${fees}`,
		amountDue: '100.00',
		fees,
		levelFee,
		feeAmount,
	};
}

beforeEach(() => {
	api.getReminderPreview.mockImplementation(async (_id: number, level: number, fee?: string) => {
		const levelFee = level === 1 ? '10.00' : '20.00';
		const f = fee ?? levelFee;
		return apercu(level, levelFee, f, (10 + Number(f)).toFixed(2));
	});
	api.sendReminder.mockResolvedValue({ id: 9 });
	api.recordManualReminder.mockResolvedValue({ id: 9 });
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

async function ouvrirEnvoi() {
	const r = render(Page);
	await fireEvent.click(await r.findByTestId('reminder-send-open'));
	const fee = () => r.getByTestId('reminder-send-fee') as HTMLInputElement;
	await waitFor(() => expect(fee().value).toBe('20.00'));
	return { ...r, fee };
}

describe('rappel par e-mail — frais de ce rappel', () => {
	it('frais réduits : l’aperçu est relu à ces frais, et l’envoi part avec ses montants (mutation : `expectedFees` d’un aperçu antérieur)', async () => {
		const r = await ouvrirEnvoi();
		await fireEvent.input(r.fee(), { target: { value: '12.50' } });
		await waitFor(() => expect(api.getReminderPreview).toHaveBeenLastCalledWith(5, 2, '12.50'));
		await waitFor(() =>
			expect((r.getByTestId('reminder-send-confirm') as HTMLButtonElement).disabled).toBe(false),
		);
		await fireEvent.click(r.getByTestId('reminder-send-confirm'));
		await waitFor(() => expect(api.sendReminder).toHaveBeenCalledTimes(1));
		expect(api.sendReminder.mock.calls[0][1]).toMatchObject({
			levelNumber: 2,
			feeAmount: '12.50',
			expectedAmountDue: '100.00',
			expectedFees: '22.50',
		});
	});

	it('objet et corps retouchés, frais changés : le texte retouché reste, l’aperçu change (mutation : réhydratation inconditionnelle à chaque aperçu)', async () => {
		const r = await ouvrirEnvoi();
		const objet = document.querySelector('input[id$="-subject"]') as HTMLInputElement;
		const corps = document.querySelector('textarea') as HTMLTextAreaElement;
		await fireEvent.input(objet, { target: { value: 'Mon objet' } });
		await fireEvent.input(corps, { target: { value: 'Mon texte' } });
		await fireEvent.input(r.fee(), { target: { value: '5' } });
		await waitFor(() => expect(api.getReminderPreview).toHaveBeenLastCalledWith(5, 2, '5'));
		await waitFor(() => expect(r.getByTestId('reminder-send-text-stale')).toBeTruthy());
		expect(objet.value).toBe('Mon objet');
		expect(corps.value).toBe('Mon texte');
	});

	// D36 (#401) : le QR suit les frais, le texte retouché doit dire les mêmes montants.
	const envoyer = (r: { getByTestId: (id: string) => HTMLElement }) =>
		r.getByTestId('reminder-send-confirm') as HTMLButtonElement;

	async function retoucherPuisChangerLesFrais(valeur = '5') {
		const r = await ouvrirEnvoi();
		const corps = document.querySelector('textarea') as HTMLTextAreaElement;
		await fireEvent.input(corps, { target: { value: 'Mon texte' } });
		await fireEvent.input(r.fee(), { target: { value: valeur } });
		await waitFor(() => expect(api.getReminderPreview).toHaveBeenLastCalledWith(5, 2, valeur));
		await waitFor(() => expect(r.getByTestId('reminder-send-text-stale')).toBeTruthy());
		return { ...r, corps };
	}

	it('D36 : frais changés après une retouche → avertissement, *Envoyer* retenu (mutation : blocage retiré)', async () => {
		const r = await retoucherPuisChangerLesFrais();
		expect(r.getByTestId('reminder-send-text-stale').textContent).toContain(
			'Les montants écrits dans votre texte ne correspondent plus aux frais',
		);
		expect(envoyer(r).disabled).toBe(true);
		await fireEvent.click(envoyer(r));
		expect(api.sendReminder).not.toHaveBeenCalled();
	});

	it('D36 : « Régénérer le texte » reprend l’aperçu, lève l’avertissement et l’envoi', async () => {
		const r = await retoucherPuisChangerLesFrais();
		await fireEvent.click(r.getByTestId('reminder-send-text-regenerate'));
		await waitFor(() => expect(r.corps.value).toBe('Total avec frais 15.00'));
		expect(r.queryByTestId('reminder-send-text-stale')).toBeNull();
		await waitFor(() => expect(envoyer(r).disabled).toBe(false));
		await fireEvent.click(envoyer(r));
		await waitFor(() => expect(api.sendReminder).toHaveBeenCalledTimes(1));
		expect(api.sendReminder.mock.calls[0][1]).toMatchObject({ body: 'Total avec frais 15.00' });
	});

	it('D36 : « J’ai corrigé les montants du texte » garde le texte et débloque l’envoi', async () => {
		const r = await retoucherPuisChangerLesFrais();
		await fireEvent.click(r.getByTestId('reminder-send-text-confirm'));
		expect(r.queryByTestId('reminder-send-text-stale')).toBeNull();
		expect(r.corps.value).toBe('Mon texte');
		await waitFor(() => expect(envoyer(r).disabled).toBe(false));
		await fireEvent.click(envoyer(r));
		await waitFor(() => expect(api.sendReminder).toHaveBeenCalledTimes(1));
		expect(api.sendReminder.mock.calls[0][1]).toMatchObject({ body: 'Mon texte' });
	});

	it('D36 : un nouveau changement des frais après la confirmation réarme l’avertissement (mutation : réarmement retiré)', async () => {
		const r = await retoucherPuisChangerLesFrais();
		await fireEvent.click(r.getByTestId('reminder-send-text-confirm'));
		await fireEvent.input(r.fee(), { target: { value: '8' } });
		await waitFor(() => expect(api.getReminderPreview).toHaveBeenLastCalledWith(5, 2, '8'));
		await waitFor(() => expect(r.getByTestId('reminder-send-text-stale')).toBeTruthy());
		expect(r.corps.value).toBe('Mon texte');
		expect(envoyer(r).disabled).toBe(true);
	});

	it('D36 : texte non retouché, frais changés → aucun avertissement', async () => {
		const r = await ouvrirEnvoi();
		await fireEvent.input(r.fee(), { target: { value: '5' } });
		await waitFor(() => expect(api.getReminderPreview).toHaveBeenLastCalledWith(5, 2, '5'));
		await waitFor(() => expect(envoyer(r).disabled).toBe(false));
		expect(r.queryByTestId('reminder-send-text-stale')).toBeNull();
	});

	it('D36 : texte retouché, niveau changé → texte régénéré, aucun avertissement', async () => {
		const r = await retoucherPuisChangerLesFrais();
		await fireEvent.change(r.getByTestId('reminder-send-level'), { target: { value: '1' } });
		await waitFor(() => expect(r.queryByTestId('reminder-send-text-stale')).toBeNull());
		await waitFor(() => expect(r.corps.value).toBe('Total avec frais 20.00'));
	});

	it('texte non retouché, frais changés : objet et corps du nouvel aperçu', async () => {
		const r = await ouvrirEnvoi();
		const objet = document.querySelector('input[id$="-subject"]') as HTMLInputElement;
		await fireEvent.input(r.fee(), { target: { value: '5' } });
		await waitFor(() => expect(objet.value).toBe('Rappel 2 — frais 5'));
		const corps = document.querySelector('textarea') as HTMLTextAreaElement;
		expect(corps.value).toBe('Total avec frais 15.00');
	});

	it('corps retouché, niveau changé : le corps du nouveau niveau', async () => {
		const r = await ouvrirEnvoi();
		const corps = document.querySelector('textarea') as HTMLTextAreaElement;
		await fireEvent.input(corps, { target: { value: 'Mon texte' } });
		await fireEvent.change(r.getByTestId('reminder-send-level'), { target: { value: '1' } });
		await waitFor(() => expect(corps.value).toBe('Total avec frais 20.00'));
	});

	it('réponse en vol, puis saisie vidée : *Envoyer* reste retenu, message présent (mutation : retenue levée à l’arrivée de la réponse)', async () => {
		const r = await ouvrirEnvoi();
		let resoudre: (p: ReminderPreviewResponse) => void = () => {};
		api.getReminderPreview.mockImplementationOnce(
			() => new Promise<ReminderPreviewResponse>((res) => (resoudre = res)),
		);
		await fireEvent.input(r.fee(), { target: { value: '7' } });
		await fireEvent.input(r.fee(), { target: { value: '' } });
		const envoyer = () => r.getByTestId('reminder-send-confirm') as HTMLButtonElement;
		expect(envoyer().disabled).toBe(true);
		expect(r.getByTestId('reminder-send-fee-error')).toBeTruthy();
		resoudre(apercu(2, '20.00', '7', '17.00'));
		await new Promise((res) => setTimeout(res, 20));
		expect(envoyer().disabled).toBe(true);
		expect(r.getByTestId('reminder-send-fee-error')).toBeTruthy();
	});

	it('hors bornes : aucun appel au serveur, *Envoyer* retenu', async () => {
		const r = await ouvrirEnvoi();
		const avant = api.getReminderPreview.mock.calls.length;
		await fireEvent.input(r.fee(), { target: { value: '20.01' } });
		expect(r.getByTestId('reminder-send-fee-error')).toBeTruthy();
		expect(api.getReminderPreview.mock.calls.length).toBe(avant);
		expect((r.getByTestId('reminder-send-confirm') as HTMLButtonElement).disabled).toBe(true);
	});

	it('*Envoyer* retenu tant que l’aperçu affiché n’est pas celui du champ', async () => {
		const r = await ouvrirEnvoi();
		let resoudre: (p: ReminderPreviewResponse) => void = () => {};
		api.getReminderPreview.mockImplementationOnce(
			() => new Promise<ReminderPreviewResponse>((res) => (resoudre = res)),
		);
		await fireEvent.input(r.fee(), { target: { value: '7' } });
		expect((r.getByTestId('reminder-send-confirm') as HTMLButtonElement).disabled).toBe(true);
		resoudre(apercu(2, '20.00', '7', '17.00'));
		await waitFor(() =>
			expect((r.getByTestId('reminder-send-confirm') as HTMLButtonElement).disabled).toBe(false),
		);
	});

	it('« 2 » puis « 0 », la réponse de « 2 » arrive en dernier : l’aperçu dit 20.00, *Envoyer* actif (mutation : saisie égale à l’aperçu sans relecture)', async () => {
		const r = await ouvrirEnvoi();
		let resoudre2: (p: ReminderPreviewResponse) => void = () => {};
		let resoudre20: (p: ReminderPreviewResponse) => void = () => {};
		api.getReminderPreview
			.mockImplementationOnce(() => new Promise<ReminderPreviewResponse>((res) => (resoudre2 = res)))
			.mockImplementationOnce(() => new Promise<ReminderPreviewResponse>((res) => (resoudre20 = res)));
		await fireEvent.input(r.fee(), { target: { value: '2' } });
		await fireEvent.input(r.fee(), { target: { value: '20' } });
		expect(api.getReminderPreview).toHaveBeenLastCalledWith(5, 2, '20');
		resoudre20(apercu(2, '20.00', '20.00', '30.00'));
		resoudre2(apercu(2, '20.00', '2.00', '12.00'));
		await waitFor(() =>
			expect((r.getByTestId('reminder-send-confirm') as HTMLButtonElement).disabled).toBe(false),
		);
		expect(r.fee().value).toBe('20');
		const corps = document.querySelector('textarea') as HTMLTextAreaElement;
		expect(corps.value).toBe('Total avec frais 30.00');
	});

	it('changement de niveau : le champ revient aux frais du nouveau niveau', async () => {
		const r = await ouvrirEnvoi();
		await fireEvent.input(r.fee(), { target: { value: '3' } });
		await waitFor(() => expect(api.getReminderPreview).toHaveBeenLastCalledWith(5, 2, '3'));
		await fireEvent.change(r.getByTestId('reminder-send-level'), { target: { value: '1' } });
		await waitFor(() => expect(r.fee().value).toBe('10.00'));
	});
});

describe('rappel manuel — frais et refus D29', () => {
	it('`feeAmount` envoyé ; un refus REMINDER_SENT_BEFORE_LAST reste dans le dialogue, saisie intacte', async () => {
		const message = 'Un rappel de niveau 2 a déjà été enregistré le 20.11.2026.';
		api.recordManualReminder.mockRejectedValue({
			code: 'REMINDER_SENT_BEFORE_LAST',
			message,
			status: 422,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('reminder-manual-open'));
		const fee = (await r.findByTestId('manual-reminder-fee')) as HTMLInputElement;
		await waitFor(() => expect(fee.value).toBe('20.00'));
		await fireEvent.input(fee, { target: { value: '4.00' } });
		await fireEvent.click(r.getByTestId('manual-reminder-confirm'));
		await waitFor(() => expect(api.recordManualReminder).toHaveBeenCalledTimes(1));
		expect(api.recordManualReminder.mock.calls[0][1]).toMatchObject({ levelNumber: 2, feeAmount: '4.00' });
		expect(await r.findByText(message)).toBeTruthy();
		expect((r.getByTestId('manual-reminder-fee') as HTMLInputElement).value).toBe('4.00');
		expect((r.getByTestId('manual-reminder-level') as HTMLSelectElement).value).toBe('2');
	});
});
