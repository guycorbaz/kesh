/**
 * Story 105-4 (#2118) : la page des rappels qui ne se charge pas affiche un avis d'erreur avec
 * *Réessayer*, jamais « Aucune facture à rappeler. », et sans barre d'envoi par lot ; la page est
 * « occupée » (rien d'autre ne se lance) tant qu'un envoi, un aperçu ou une relecture est en cours.
 *
 * Le mock d'`i18nMsg` rend le **repli français**. Chaque test nomme la mutation de la fiche qu'il attrape.
 * Les étapes « inactif » lisent `disabled` (la propriété) : dans jsdom un clic sur un bouton inactif appelle
 * quand même le gestionnaire délégué, d'où les `fireEvent.click` qui prouvent la garde de tête.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback
}));
const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (...a: unknown[]) => notifyErrorMock(...a),
	notifySuccess: vi.fn()
}));
const auth = vi.hoisted(() => ({ role: 'Comptable' }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		get currentUser() {
			return { role: auth.role, username: 'c', userId: '1' };
		}
	}
}));
vi.mock('$lib/features/dunning/dunning.api', () => ({
	listDunningLevels: vi.fn(async () => [
		{ id: 1, levelNumber: 1, delayDays: 10, feeAmount: '10.00', version: 1 },
		{ id: 2, levelNumber: 2, delayDays: 10, feeAmount: '20.00', version: 1 }
	])
}));
const api = vi.hoisted(() => ({
	listReminders: vi.fn(),
	getReminderPreview: vi.fn(),
	sendReminder: vi.fn(),
	sendReminderBatch: vi.fn(),
	recordManualReminder: vi.fn()
}));
vi.mock('$lib/features/reminders/reminders.api', () => api);

import Page from './+page.svelte';

const inv = (invoiceId: number) => ({
	invoiceId,
	invoiceNumber: `F-2026-00${invoiceId}`,
	dueDate: '2026-03-31',
	currentLevel: 1,
	nextLevel: 2,
	terminal: false,
	lastReminderAt: '2026-04-15T08:00:00'
});
const liste = (...ids: number[]) => ({
	groups: [
		{ contactId: 1, contactName: 'Client Démo SA', hasEmail: true, invoices: ids.map(inv) }
	]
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
	feeAmount: '20.00'
};
const apiError = (message: string, status = 503) => ({ code: 'SERVICE_UNAVAILABLE', message, status });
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
const nom = (n: string) => document.body.textContent?.includes(n) ?? false;
const vide = () => tid('reminders-empty') !== null || nom('Aucune facture à rappeler.');
const settle = () => new Promise((r) => setTimeout(r, 30));
const barre = () => tid('reminder-batch-send') as HTMLButtonElement | null;
/** Coche les deux factures. */
async function cocherDeux() {
	for (const c of document.querySelectorAll<HTMLInputElement>('[data-testid="reminder-batch-checkbox"]'))
		await fireEvent.click(c);
	await waitFor(() => expect(tid('reminder-selected-count')?.textContent).toContain('2 sélectionnée(s)'));
}

beforeEach(() => {
	vi.clearAllMocks();
	auth.role = 'Comptable';
	api.listReminders.mockResolvedValue(liste(5, 6));
	api.getReminderPreview.mockResolvedValue(apercu);
	api.sendReminder.mockResolvedValue({ id: 9 });
	api.recordManualReminder.mockResolvedValue({ id: 9 });
	api.sendReminderBatch.mockResolvedValue({ accepted: [], failed: [] });
});
afterEach(() => cleanup());

describe('rappels — erreur de chargement (105-4, #2118)', () => {
	it('AC1 : une ApiError montre l’avis et Réessayer ; ni vide, ni liste, ni barre d’envoi, ni toast (M2, M7, M12)', async () => {
		api.listReminders.mockRejectedValue(apiError('Service indisponible'));
		render(Page);
		await waitFor(() => expect(tid('reminders-load-error')).not.toBeNull());
		const avis = tid('reminders-load-error')!;
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('Service indisponible');
		expect(tid('reminders-retry')).not.toBeNull();
		expect(vide()).toBe(false);
		expect(tid('reminders-list')).toBeNull();
		expect(tid('reminder-batch-send')).toBeNull();
		expect(tid('reminder-selected-count')).toBeNull();
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	it('AC2 : une exception ordinaire, ou un message vide, montre le texte de repli (M11)', async () => {
		api.listReminders.mockRejectedValue(new Error('boom'));
		render(Page);
		await waitFor(() => expect(tid('reminders-load-error')).not.toBeNull());
		expect(tid('reminders-load-error')!.textContent).toContain("Les rappels n'ont pas pu être chargés.");
		expect(tid('reminders-load-error')!.textContent).not.toContain('boom');
		cleanup();
		api.listReminders.mockRejectedValue(apiError(''));
		render(Page);
		await waitFor(() => expect(tid('reminders-load-error')).not.toBeNull());
		expect(tid('reminders-load-error')!.textContent).toContain("Les rappels n'ont pas pu être chargés.");
		expect(vide()).toBe(false);
	});

	it('AC3 : Réessayer relit UNE fois ; la sélection de deux factures faite avant l’échec est intacte (M1, M13)', async () => {
		render(Page);
		await waitFor(() => expect(tids('reminder-row').length).toBe(2));
		await cocherDeux();
		// Un envoi unitaire réussi, dont la relecture échoue.
		await fireEvent.click(tids('reminder-send-open')[0]);
		await waitFor(() => expect(tid('reminder-send-confirm')).not.toBeNull());
		await waitFor(() => expect((tid('reminder-send-confirm') as HTMLButtonElement).disabled).toBe(false));
		api.listReminders.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(tid('reminder-send-confirm')!);
		await waitFor(() => expect(tid('reminders-load-error')).not.toBeNull());
		expect(tid('reminder-batch-send')).toBeNull();
		const avant = api.listReminders.mock.calls.length;
		await fireEvent.click(tid('reminders-retry')!);
		await waitFor(() => expect(tid('reminders-load-error')).toBeNull());
		expect(api.listReminders.mock.calls.length).toBe(avant + 1);
		await waitFor(() => expect(tid('reminder-selected-count')?.textContent).toContain('2 sélectionnée(s)'));
		await waitFor(() => expect(barre()!.disabled).toBe(false));
		// Un échec rend l'avis.
		api.listReminders.mockRejectedValueOnce(apiError('Encore'));
		await fireEvent.click(tids('reminder-manual-open')[0]);
		await waitFor(() => expect(tid('manual-reminder-confirm')).not.toBeNull());
		await fireEvent.click(tid('manual-reminder-confirm')!);
		await waitFor(() => expect(tid('reminders-load-error')?.textContent).toContain('Encore'));
	});

	it('AC4 : Réessayer en attente montre « Chargement… » seul, sans barre ; la barre revient avec la sélection (M12 sans `!loading`)', async () => {
		render(Page);
		await waitFor(() => expect(tids('reminder-row').length).toBe(2));
		await cocherDeux();
		await fireEvent.click(tids('reminder-manual-open')[0]);
		await waitFor(() => expect(tid('manual-reminder-confirm')).not.toBeNull());
		api.listReminders.mockRejectedValueOnce(apiError('Panne'));
		await fireEvent.click(tid('manual-reminder-confirm')!);
		await waitFor(() => expect(tid('reminders-load-error')).not.toBeNull());
		const d = deferred<ReturnType<typeof liste>>();
		api.listReminders.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('reminders-retry')!);
		await waitFor(() => expect(tid('reminders-load-error')).toBeNull());
		expect(nom('Chargement…')).toBe(true);
		expect(vide()).toBe(false);
		expect(tid('reminders-list')).toBeNull();
		expect(tid('reminder-batch-send')).toBeNull();
		expect(tid('reminder-selected-count')).toBeNull();
		d.resolve(liste(5, 6));
		await waitFor(() => expect(tid('reminder-selected-count')?.textContent).toContain('2 sélectionnée(s)'));
		await waitFor(() => expect(barre()!.disabled).toBe(false));
	});

	it('AC5 : une réponse sans groupe reste « Aucune facture à rappeler. », barre présente', async () => {
		api.listReminders.mockResolvedValue({ groups: [] });
		render(Page);
		await waitFor(() => expect(tid('reminders-empty')).not.toBeNull());
		expect(tid('reminders-empty')!.textContent?.trim()).toBe('Aucune facture à rappeler.');
		expect(tid('reminders-load-error')).toBeNull();
		expect(tid('reminder-batch-send')).not.toBeNull();
	});

	it('AC11 : à l’ouverture, avant toute réponse, ni « Aucune facture à rappeler. » ni barre (garde ; M10 non observable)', () => {
		api.listReminders.mockReturnValue(new Promise(() => {}));
		render(Page);
		// Assertion synchrone, avant tout `await`.
		expect(vide()).toBe(false);
		expect(tid('reminder-batch-send')).toBeNull();
		expect(nom('Chargement…')).toBe(true);
	});

	it('108-4 : le rôle Consultation ne lit aucun avis, ni « Chargement… », ni lecture (M12, M13a, M13b)', async () => {
		auth.role = 'Consultation';
		render(Page);
		await settle();
		expect(document.body.querySelector('h1')).not.toBeNull();
		expect(nom('Accès réservé')).toBe(false);
		expect(tid('reminder-batch-send')).toBeNull();
		expect(nom('Chargement…')).toBe(false);
		expect(api.listReminders).not.toHaveBeenCalled();
	});
});

describe('rappels — la page occupée (105-4, AC14)', () => {
	async function prete() {
		render(Page);
		await waitFor(() => expect(tids('reminder-row').length).toBe(2));
	}
	const inactifs = (v: boolean, ...ids: string[]) =>
		ids.flatMap((i) => tids(i)).forEach((b) => expect(b.disabled).toBe(v));

	it('(a) envoi groupé en attente : barre et boutons de ligne inactifs, aucun départ ; ensuite les lignes redeviennent actives (M22, M23, M24 batchSending)', async () => {
		await prete();
		await cocherDeux();
		const d = deferred<{ accepted: unknown[]; failed: unknown[] }>();
		api.sendReminderBatch.mockReturnValueOnce(d.promise);
		await fireEvent.click(barre()!);
		await waitFor(() => expect(api.sendReminderBatch).toHaveBeenCalledTimes(1));
		expect(barre()!.disabled).toBe(true);
		inactifs(true, 'reminder-send-open', 'reminder-manual-open');
		// Le scénario du double e-mail : aucun aperçu, aucun dialogue.
		await fireEvent.click(tids('reminder-send-open')[0]);
		await fireEvent.click(tids('reminder-manual-open')[0]);
		await settle();
		expect(api.getReminderPreview).not.toHaveBeenCalled();
		expect(tid('reminder-send-confirm')).toBeNull();
		expect(tid('manual-reminder-confirm')).toBeNull();
		await fireEvent.click(barre()!);
		expect(api.sendReminderBatch).toHaveBeenCalledTimes(1);
		d.resolve({ accepted: [], failed: [] });
		await waitFor(() => expect(tids('reminder-send-open')[0]?.disabled).toBe(false));
		inactifs(false, 'reminder-send-open', 'reminder-manual-open');
		// L'envoi groupé a vidé la sélection : la barre reste inactive.
		expect(barre()!.disabled).toBe(true);
	});

	it('(b) aperçu en attente : barre et autres lignes inactives, un seul aperçu (M23, M24 previewLoading)', async () => {
		await prete();
		await cocherDeux();
		const d = deferred<typeof apercu>();
		api.getReminderPreview.mockReturnValueOnce(d.promise);
		await fireEvent.click(tids('reminder-send-open')[0]);
		await waitFor(() => expect(api.getReminderPreview).toHaveBeenCalledTimes(1));
		expect(barre()!.disabled).toBe(true);
		inactifs(true, 'reminder-send-open', 'reminder-manual-open');
		await fireEvent.click(tids('reminder-send-open')[1]);
		expect(api.getReminderPreview).toHaveBeenCalledTimes(1);
		await fireEvent.click(barre()!);
		expect(api.sendReminderBatch).not.toHaveBeenCalled();
		d.resolve(apercu);
		await waitFor(() => expect(tid('reminder-send-confirm')).not.toBeNull());
	});

	it('(c) envoi unitaire en attente : barre (deux factures cochées) et boutons de ligne inactifs (M22 barre, M24 sendingUnit)', async () => {
		await prete();
		await cocherDeux();
		await fireEvent.click(tids('reminder-send-open')[0]);
		await waitFor(() => expect((tid('reminder-send-confirm') as HTMLButtonElement)?.disabled).toBe(false));
		const d = deferred<{ id: number }>();
		api.sendReminder.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('reminder-send-confirm')!);
		await waitFor(() => expect(api.sendReminder).toHaveBeenCalledTimes(1));
		expect(tid('reminder-selected-count')?.textContent).toContain('2 sélectionnée(s)');
		expect(barre()!.disabled).toBe(true);
		inactifs(true, 'reminder-send-open', 'reminder-manual-open');
		await fireEvent.click(barre()!);
		expect(api.sendReminderBatch).not.toHaveBeenCalled();
		d.resolve({ id: 9 });
		await waitFor(() => expect(barre()?.disabled).toBe(false));
	});

	it('(d) rappel manuel en attente : barre et boutons de ligne inactifs (M24 savingManual)', async () => {
		await prete();
		await cocherDeux();
		await fireEvent.click(tids('reminder-manual-open')[0]);
		await waitFor(() => expect(tid('manual-reminder-confirm')).not.toBeNull());
		const d = deferred<{ id: number }>();
		api.recordManualReminder.mockReturnValueOnce(d.promise);
		await fireEvent.click(tid('manual-reminder-confirm')!);
		await waitFor(() => expect(api.recordManualReminder).toHaveBeenCalledTimes(1));
		expect(barre()!.disabled).toBe(true);
		inactifs(true, 'reminder-send-open', 'reminder-manual-open');
		await fireEvent.click(barre()!);
		expect(api.sendReminderBatch).not.toHaveBeenCalled();
		d.resolve({ id: 9 });
		await waitFor(() => expect(barre()?.disabled).toBe(false));
	});
});
