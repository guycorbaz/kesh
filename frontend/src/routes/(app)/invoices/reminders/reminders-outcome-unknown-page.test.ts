/**
 * Story 118-1 (#2270) : quand la réponse d'un envoi de rappel se perd, seul ou en lot, la page dit
 * qu'elle ne sait pas si l'e-mail est parti, nomme les factures et relit la liste ; elle ne laisse plus
 * la fenêtre ouverte (ni la sélection cochée) comme après un refus certain.
 *
 * Le mock d'`i18nMsg` rend le **repli français**. Chaque test nomme la mutation de la fiche qu'il attrape.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
const toasts = vi.hoisted(() => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => toasts);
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
	listReminders: vi.fn(),
	getReminderPreview: vi.fn(),
	sendReminder: vi.fn(),
	sendReminderBatch: vi.fn(),
	recordManualReminder: vi.fn(),
}));
vi.mock('$lib/features/reminders/reminders.api', () => api);

import Page from './+page.svelte';

const F5 = 'F-2026-005';
const F6 = 'F-2026-006';
/** La facture 7 n'a pas de numéro : la page l'appelle `#7`. */
const inv = (invoiceId: number) => ({
	invoiceId,
	invoiceNumber: invoiceId === 7 ? null : `F-2026-00${invoiceId}`,
	dueDate: '2026-03-31',
	currentLevel: 1,
	nextLevel: 2,
	terminal: false,
	lastReminderAt: '2026-04-15T08:00:00',
});
const liste = (...ids: number[]) => ({
	groups: [
		{ contactId: 1, contactName: 'Client Démo SA', hasEmail: true, invoices: ids.map(inv) },
	],
});
const apercu = {
	to: 'client@example.invalid',
	language: 'fr-CH',
	level: 2,
	subject: 'Rappel 2',
	body: 'Texte',
	amountDue: '100.00',
	fees: '20.00',
	levelFee: '20.00',
	feeAmount: '20.00',
};
const erreur = (code: string, status: number, message = `Refus ${code}`) => ({ code, message, status });

/** Les échecs qui laissent l'issue inconnue. */
const INCONNUES: [string, () => unknown][] = [
	['TIMEOUT', () => erreur('TIMEOUT', 0)],
	['NETWORK_ERROR', () => erreur('NETWORK_ERROR', 0)],
	['502', () => erreur('UNKNOWN_ERROR', 502)],
	['504', () => erreur('UNKNOWN_ERROR', 504)],
	['exception ordinaire', () => new Error('boom')],
];

function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}
const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const tids = (id: string) => [...document.querySelectorAll<HTMLButtonElement>(`[data-testid="${id}"]`)];
const bouton = (id: string) => tid(id) as HTMLButtonElement | null;
const avis = () => tid('reminders-outcome-unknown');
const settle = () => new Promise((r) => setTimeout(r, 30));
const selection = () => tid('reminder-selected-count')?.textContent ?? '';

async function prete(n = 2) {
	render(Page);
	await waitFor(() => expect(tids('reminder-row').length).toBe(n));
}
/** Ouvre la fenêtre d'envoi de la ligne `ligne` et attend que l'envoi soit possible. */
async function ouvrirEnvoi(ligne: number) {
	await waitFor(() => expect(tids('reminder-send-open')[ligne]?.disabled).toBe(false));
	await fireEvent.click(tids('reminder-send-open')[ligne]);
	await waitFor(() => expect(bouton('reminder-send-confirm')?.disabled).toBe(false));
}
async function envoyer(ligne: number) {
	await ouvrirEnvoi(ligne);
	await fireEvent.click(tid('reminder-send-confirm')!);
}
async function cocher(...lignes: number[]) {
	await waitFor(() => expect(tids('reminder-batch-checkbox').length).toBeGreaterThan(0));
	for (const l of lignes) await fireEvent.click(tids('reminder-batch-checkbox')[l]);
	await waitFor(() => expect(selection()).toContain(`${lignes.length} sélectionnée(s)`));
	await waitFor(() => expect(bouton('reminder-batch-send')?.disabled).toBe(false));
}
async function envoyerLot(...lignes: number[]) {
	await cocher(...lignes);
	await fireEvent.click(tid('reminder-batch-send')!);
}
/** La page a fini : rien n'est en vol, la liste est là. */
const repos = () => waitFor(() => expect(tids('reminder-manual-open')[0]?.disabled).toBe(false));

beforeEach(() => {
	vi.resetAllMocks();
	api.listReminders.mockResolvedValue(liste(5, 6));
	api.getReminderPreview.mockResolvedValue(apercu);
	api.sendReminder.mockResolvedValue({ id: 9 });
	api.recordManualReminder.mockResolvedValue({ id: 9 });
	api.sendReminderBatch.mockResolvedValue({ accepted: [], failed: [] });
});
afterEach(() => cleanup());

describe('rappels — envoi seul, issue inconnue (118-1, #2270)', () => {
	it.each(INCONNUES)(
		'envoi seul : %s ferme la fenêtre et nomme la facture (M1, M2, M3, M4, M5)',
		async (_cas, echec) => {
			await prete();
			api.sendReminder.mockRejectedValueOnce(echec());
			await envoyer(0);
			await waitFor(() => expect(avis()).not.toBeNull());
			await repos();
			expect(avis()!.textContent).toContain(F5);
			expect(avis()!.textContent).not.toContain(F6);
			await waitFor(() => expect(tid('reminder-send-confirm')).toBeNull());
			expect(api.listReminders).toHaveBeenCalledTimes(2);
			expect(api.sendReminder).toHaveBeenCalledTimes(1);
			expect(toasts.notifySuccess).not.toHaveBeenCalled();
			expect(toasts.notifyError).not.toHaveBeenCalled();
		},
	);

	it("l'avis est visible avant la fin de la relecture, et après son échec (M6, M7)", async () => {
		await prete();
		const relecture = deferred<ReturnType<typeof liste>>();
		api.listReminders.mockReturnValueOnce(relecture.promise);
		api.sendReminder.mockRejectedValueOnce(erreur('TIMEOUT', 0));
		await envoyer(0);
		await waitFor(() => expect(api.listReminders).toHaveBeenCalledTimes(2));
		await settle();
		expect(avis()?.textContent).toContain(F5);
		expect(tid('reminders-list')).toBeNull();
		relecture.reject(erreur('NETWORK_ERROR', 0, 'Serveur injoignable'));
		await waitFor(() => expect(tid('reminders-load-error')).not.toBeNull());
		expect(avis()?.textContent).toContain(F5);
	});

	it.each([
		['REMINDER_AMOUNTS_CHANGED', 409],
		['SMTP_SEND_FAILED', 500],
		['INTERNAL_ERROR', 500],
		// Session expirée : le 401 est rendu avant tout envoi.
		['UNAUTHENTICATED', 401],
		['SERVICE_UNAVAILABLE', 503],
	])('refus certain : la fenêtre reste, le texte retouché aussi (%s, M8)', async (code, status) => {
		await prete();
		await ouvrirEnvoi(0);
		const objet = document.querySelector('input[id$="-subject"]') as HTMLInputElement;
		const corps = document.querySelector('textarea') as HTMLTextAreaElement;
		await fireEvent.input(objet, { target: { value: 'Mon objet' } });
		await fireEvent.input(corps, { target: { value: 'Mon texte' } });
		api.sendReminder.mockRejectedValueOnce(erreur(code, status));
		await fireEvent.click(tid('reminder-send-confirm')!);
		await waitFor(() => expect(document.body.textContent).toContain(`Refus ${code}`));
		await waitFor(() => expect(bouton('reminder-send-confirm')?.disabled).toBe(false));
		expect(objet.isConnected).toBe(true);
		expect(objet.value).toBe('Mon objet');
		expect(corps.value).toBe('Mon texte');
		expect(avis()).toBeNull();
		expect(api.listReminders).toHaveBeenCalledTimes(1);
	});

	it.each(['REMINDER_SENT_BUT_INVOICE_GONE', 'REMINDER_SENT_BUT_NOT_RECORDED'])(
		'« envoyé mais non enregistré » garde son toast (%s, M9)',
		async (code) => {
			await prete();
			api.sendReminder.mockRejectedValueOnce(erreur(code, 409));
			await envoyer(0);
			await waitFor(() => expect(toasts.notifyError).toHaveBeenCalledWith(`Refus ${code}`));
			await repos();
			await waitFor(() => expect(tid('reminder-send-confirm')).toBeNull());
			expect(api.listReminders).toHaveBeenCalledTimes(2);
			expect(avis()).toBeNull();
		},
	);
});

describe('rappels — envoi par lot, issue inconnue (118-1, #2270)', () => {
	it.each([
		...INCONNUES.map(([cas, echec]) => [cas, () => Promise.reject(echec())] as const),
		['réponse vide', () => Promise.resolve(undefined)] as const,
	])(
		'lot : %s nomme toutes les factures et vide la sélection (M10, M11, M12)',
		async (_cas, reponse) => {
			api.listReminders.mockResolvedValue(liste(5, 6, 7));
			await prete(3);
			api.sendReminderBatch.mockImplementationOnce(reponse);
			await envoyerLot(0, 2);
			await waitFor(() => expect(avis()).not.toBeNull());
			await repos();
			expect(avis()!.textContent).toContain(`pour ${F5}, #7. Attendez`);
			// Un numéro ne se coupe pas à son trait d'union (revue P1, L1), et se copie tel quel.
			expect(
				[...avis()!.querySelectorAll('.whitespace-nowrap')]
					.filter((e) => e.tagName === 'SPAN')
					.map((e) => e.textContent),
			).toEqual([F5, '#7']);
			expect(avis()!.textContent).not.toContain(F6);
			expect(selection()).toContain('0 sélectionnée(s)');
			expect(api.listReminders).toHaveBeenCalledTimes(2);
			expect(api.sendReminderBatch).toHaveBeenCalledTimes(1);
			expect(tid('reminder-batch-report')).toBeNull();
			expect(toasts.notifyError).not.toHaveBeenCalled();
			expect(toasts.notifySuccess).not.toHaveBeenCalled();
		},
	);

	it.each([
		['SMTP_NOT_CONFIGURED', 412],
		['BATCH_TOO_LARGE', 422],
		['RATE_LIMITED', 429],
		['INTERNAL_ERROR', 500],
		['UNAUTHENTICATED', 401],
		['SERVICE_UNAVAILABLE', 503],
	])('lot : un refus certain garde la sélection (%s, M13)', async (code, status) => {
		await prete();
		api.sendReminderBatch.mockRejectedValueOnce(erreur(code, status));
		await envoyerLot(0, 1);
		await waitFor(() => expect(toasts.notifyError).toHaveBeenCalledWith(`Refus ${code}`));
		await repos();
		expect(selection()).toContain('2 sélectionnée(s)');
		expect(avis()).toBeNull();
		expect(api.listReminders).toHaveBeenCalledTimes(1);
	});
});

describe("rappels — la vie de l'avis (118-1, #2270)", () => {
	it("Relire relit une fois et garde l'avis (M14)", async () => {
		await prete();
		api.sendReminder.mockRejectedValueOnce(erreur('NETWORK_ERROR', 0));
		await envoyer(0);
		await waitFor(() => expect(avis()).not.toBeNull());
		await repos();
		expect(api.listReminders).toHaveBeenCalledTimes(2);
		const relire = bouton('reminders-outcome-unknown-reread')!;
		expect(relire.textContent?.trim()).toBe('Relire');
		await fireEvent.click(relire);
		await repos();
		expect(api.listReminders).toHaveBeenCalledTimes(3);
		expect(avis()?.textContent).toContain(F5);
	});

	it('deux issues inconnues se cumulent, un envoi réussi retire la sienne (M15, M16 aux deux sites)', async () => {
		await prete();
		api.sendReminder.mockRejectedValueOnce(erreur('TIMEOUT', 0));
		await envoyer(0);
		await waitFor(() => expect(avis()?.textContent).toContain(F5));
		api.sendReminder.mockRejectedValueOnce(erreur('UNKNOWN_ERROR', 504));
		await envoyer(1);
		await waitFor(() => expect(avis()?.textContent).toContain(F6));
		expect(avis()!.textContent).toContain(F5);
		// Un envoi seul réussi retire F-5, et elle seule.
		await envoyer(0);
		await waitFor(() => expect(toasts.notifySuccess).toHaveBeenCalledTimes(1));
		await repos();
		expect(avis()!.textContent).not.toContain(F5);
		expect(avis()!.textContent).toContain(F6);
		// Un lot qui accepte F-6 vide l'avis, qui disparaît.
		api.sendReminderBatch.mockResolvedValueOnce({
			accepted: [{ invoiceId: 6, reminderId: 10, levelNumber: 2 }],
			failed: [],
		});
		await envoyerLot(1);
		await waitFor(() => expect(tid('reminder-batch-report')).not.toBeNull());
		await repos();
		expect(avis()).toBeNull();
	});

	it("une facture du lot en échec reste dans l'avis (M17)", async () => {
		await prete();
		api.sendReminderBatch.mockRejectedValueOnce(erreur('TIMEOUT', 0));
		await envoyerLot(0, 1);
		await waitFor(() => expect(avis()?.textContent).toContain(`${F5}, ${F6}`));
		await repos();
		api.sendReminderBatch.mockResolvedValueOnce({
			accepted: [{ invoiceId: 5, reminderId: 10, levelNumber: 2 }],
			failed: [{ invoiceId: 6, errorCode: 'SMTP_SEND_FAILED' }],
		});
		await envoyerLot(0, 1);
		await waitFor(() => expect(tid('reminder-batch-report')).not.toBeNull());
		await repos();
		expect(avis()!.textContent).not.toContain(F5);
		expect(avis()!.textContent).toContain(F6);
	});

	it("un rappel manuel enregistré retire sa facture de l'avis, un refus l'y laisse (M18, M19)", async () => {
		await prete();
		api.sendReminder.mockRejectedValueOnce(erreur('NETWORK_ERROR', 0));
		await envoyer(0);
		await waitFor(() => expect(avis()?.textContent).toContain(F5));
		await repos();
		await fireEvent.click(tids('reminder-manual-open')[0]);
		await waitFor(() => expect(bouton('manual-reminder-confirm')?.disabled).toBe(false));
		api.recordManualReminder.mockRejectedValueOnce(erreur('REMINDER_SENT_BEFORE_LAST', 422));
		await fireEvent.click(tid('manual-reminder-confirm')!);
		await waitFor(() =>
			expect(document.body.textContent).toContain('Refus REMINDER_SENT_BEFORE_LAST'),
		);
		expect(avis()?.textContent).toContain(F5);
		await fireEvent.click(tid('manual-reminder-confirm')!);
		await waitFor(() => expect(toasts.notifySuccess).toHaveBeenCalledTimes(1));
		await repos();
		expect(avis()).toBeNull();
	});
});

// Story 120-6a (#2274) — le rappel manuel dont l'enregistrement n'a pas de réponse. La règle est la
// règle LARGE (`isSettlementOutcomeUnknown`) : le serveur accepte deux rappels du même niveau le même
// jour, et un 5xx peut suivre le `COMMIT`.
describe('rappels — rappel manuel, issue inconnue (120-6a, #2274)', () => {
	const avisManuel = () => tid('reminders-manual-outcome-unknown');
	async function enregistrer(ligne: number) {
		await waitFor(() => expect(tids('reminder-manual-open')[ligne]?.disabled).toBe(false));
		await fireEvent.click(tids('reminder-manual-open')[ligne]);
		await waitFor(() => expect(bouton('manual-reminder-confirm')?.disabled).toBe(false));
		await fireEvent.click(tid('manual-reminder-confirm')!);
	}

	it.each([
		...INCONNUES,
		['503', () => erreur('SERVICE_UNAVAILABLE', 503)] as [string, () => unknown],
		['500', () => erreur('INTERNAL_ERROR', 500)] as [string, () => unknown],
	])(
		'%s : la fenêtre se ferme, la liste est relue, l’avis lie la fiche, aucun second appel',
		async (_cas, echec) => {
			await prete();
			api.recordManualReminder.mockRejectedValueOnce(echec());
			await enregistrer(0);
			await waitFor(() => expect(avisManuel()).not.toBeNull());
			await repos();
			await waitFor(() => expect(tid('manual-reminder-confirm')).toBeNull());
			expect(avisManuel()!.textContent).toContain(`peut-être enregistré pour ${F5}. Ouvrez la fiche`);
			expect(
				[...avisManuel()!.querySelectorAll('a')].map((a) => [a.textContent, a.getAttribute('href')]),
			).toEqual([[F5, '/invoices/5']]);
			expect(api.listReminders).toHaveBeenCalledTimes(2);
			expect(api.recordManualReminder).toHaveBeenCalledTimes(1);
			// L'avis des envois parle d'un e-mail parti : il ne paraît pas.
			expect(avis()).toBeNull();
			expect(toasts.notifySuccess).not.toHaveBeenCalled();
			expect(toasts.notifyError).not.toHaveBeenCalled();
		},
	);

	it('un refus certain (422) garde la fenêtre et la saisie', async () => {
		await prete();
		await fireEvent.click(tids('reminder-manual-open')[0]);
		await waitFor(() => expect(bouton('manual-reminder-confirm')?.disabled).toBe(false));
		const note = document.querySelector('textarea[id$="-note"]') as HTMLTextAreaElement;
		await fireEvent.input(note, { target: { value: 'Recommandé' } });
		api.recordManualReminder.mockRejectedValueOnce(erreur('REMINDER_SENT_BEFORE_LAST', 422));
		await fireEvent.click(tid('manual-reminder-confirm')!);
		await waitFor(() =>
			expect(document.body.textContent).toContain('Refus REMINDER_SENT_BEFORE_LAST'),
		);
		expect(tid('manual-reminder-confirm')).not.toBeNull();
		expect(note.value).toBe('Recommandé');
		expect(avisManuel()).toBeNull();
		expect(api.listReminders).toHaveBeenCalledTimes(1);
	});

	it('l’avis survit à une relecture en échec ; Relire relit une fois et le garde', async () => {
		await prete();
		api.listReminders.mockRejectedValueOnce(erreur('NETWORK_ERROR', 0, 'Serveur injoignable'));
		api.recordManualReminder.mockRejectedValueOnce(erreur('NETWORK_ERROR', 0));
		await enregistrer(0);
		await waitFor(() => expect(tid('reminders-load-error')).not.toBeNull());
		expect(avisManuel()?.textContent).toContain(F5);
		const relire = bouton('reminders-manual-outcome-unknown-reread')!;
		expect(relire.textContent?.trim()).toBe('Relire');
		await fireEvent.click(relire);
		await repos();
		expect(api.listReminders).toHaveBeenCalledTimes(3);
		expect(avisManuel()?.textContent).toContain(F5);
	});

	it('deux factures se cumulent ; un rappel manuel réussi retire la sienne, un envoi réussi non', async () => {
		await prete();
		api.recordManualReminder.mockRejectedValueOnce(erreur('TIMEOUT', 0));
		await enregistrer(0);
		await waitFor(() => expect(avisManuel()?.textContent).toContain(F5));
		api.recordManualReminder.mockRejectedValueOnce(erreur('UNKNOWN_ERROR', 504));
		await enregistrer(1);
		await waitFor(() => expect(avisManuel()?.textContent).toContain(`${F5}, ${F6}`));
		// Un e-mail envoyé ne dit pas si le rappel manuel a été enregistré.
		await envoyer(0);
		await waitFor(() => expect(toasts.notifySuccess).toHaveBeenCalledTimes(1));
		await repos();
		expect(avisManuel()!.textContent).toContain(`${F5}, ${F6}`);
		await enregistrer(0);
		await waitFor(() => expect(toasts.notifySuccess).toHaveBeenCalledTimes(2));
		await repos();
		expect(avisManuel()!.textContent).not.toContain(F5);
		expect(avisManuel()!.textContent).toContain(F6);
		await enregistrer(1);
		await waitFor(() => expect(avisManuel()).toBeNull());
	});
});
