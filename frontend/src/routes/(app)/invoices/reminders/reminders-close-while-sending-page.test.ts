/**
 * Story 118-2 (#2155) : la fenêtre d'envoi d'un rappel et celle du rappel manuel ne se ferment pas
 * tant que la réponse n'est pas là ; un refus s'y lit, et les boutons des lignes rouvrent ensuite.
 *
 * Avant la story, Échap fermait la fenêtre pendant l'envoi (la bibliothèque ferme AVANT d'appeler
 * `onOpenChange`) : le refus était posé dans une fenêtre fermée, et plus aucune ligne ne s'ouvrait.
 *
 * Le mock d'`i18nMsg` rend le **repli français**. Chaque test nomme la mutation de la fiche qu'il
 * attrape. Le clic hors de la fenêtre se prouve en Playwright (`reminders.spec.ts`) : la bibliothèque
 * le lit par des événements de pointeur que jsdom rend mal.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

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
	listReminders: vi.fn(),
	getReminderPreview: vi.fn(),
	sendReminder: vi.fn(),
	sendReminderBatch: vi.fn(),
	recordManualReminder: vi.fn(),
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
	lastReminderAt: '2026-04-15T08:00:00',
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

interface Fenetre {
	nom: string;
	appel: ReturnType<typeof vi.fn>;
	ouvreur: string;
	confirm: string;
	erreur: string;
	/** Le champ où l'on tape, et ce qu'on y tape : doit survivre au refus. */
	champ: () => HTMLTextAreaElement;
	refus: { code: string; message: string; status: number };
	/** Une saisie que la fenêtre refuse elle-même, et ce qu'elle en dit. */
	invalide: { champ: () => HTMLInputElement; message: string };
}
const fenetres: Fenetre[] = [
	{
		nom: 'envoi',
		appel: api.sendReminder,
		ouvreur: 'reminder-send-open',
		confirm: 'reminder-send-confirm',
		erreur: 'reminder-send-error',
		champ: () => document.querySelector('textarea[id$="-body"]') as HTMLTextAreaElement,
		refus: {
			code: 'REMINDER_AMOUNTS_CHANGED',
			message: 'Les montants ont changé depuis l’aperçu.',
			status: 409,
		},
		invalide: {
			champ: () => document.querySelector('input[id$="-subject"]') as HTMLInputElement,
			message: "L'objet et le corps ne peuvent pas être vides.",
		},
	},
	{
		nom: 'rappel manuel',
		appel: api.recordManualReminder,
		ouvreur: 'reminder-manual-open',
		confirm: 'manual-reminder-confirm',
		erreur: 'manual-reminder-error',
		champ: () => document.querySelector('textarea[id$="-note"]') as HTMLTextAreaElement,
		refus: {
			code: 'REMINDER_SENT_BEFORE_LAST',
			message: 'Un rappel de niveau 2 a déjà été enregistré le 20.11.2026.',
			status: 422,
		},
		invalide: {
			champ: () => document.querySelector('input[id$="-date"]') as HTMLInputElement,
			message: "Date d'envoi obligatoire",
		},
	},
];

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const bouton = (id: string, ligne = 0) =>
	document.querySelectorAll<HTMLButtonElement>(`[data-testid="${id}"]`)[ligne];
const settle = () => new Promise((r) => setTimeout(r, 30));
const croix = (f: Fenetre) =>
	tid(f.confirm)
		?.closest('[data-slot="dialog-content"]')
		?.querySelector<HTMLElement>('[data-slot="dialog-close"]') ?? null;
const echap = () => fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
const fermee = (f: Fenetre) => waitFor(() => expect(tid(f.confirm)).toBeNull());

async function ouvrir(f: Fenetre, ligne = 0) {
	await waitFor(() => expect(bouton(f.ouvreur, ligne)?.disabled).toBe(false));
	await fireEvent.click(bouton(f.ouvreur, ligne));
	await waitFor(() => expect(bouton(f.confirm)?.disabled).toBe(false));
}
/** Lance l'opération et la laisse en vol ; rend de quoi la refuser. */
async function lancer(f: Fenetre) {
	let refuser!: (e: unknown) => void;
	f.appel.mockReturnValueOnce(new Promise((_res, rej) => (refuser = rej)));
	await fireEvent.click(tid(f.confirm)!);
	await waitFor(() => expect(f.appel).toHaveBeenCalledTimes(1));
	await waitFor(() => expect(bouton(f.confirm)?.disabled).toBe(true));
	return () => refuser(f.refus);
}
/** Ouvre, lance, refuse, et attend que le refus soit lisible. */
async function refusee(f: Fenetre) {
	render(Page);
	await ouvrir(f);
	(await lancer(f))();
	await waitFor(() => expect(document.body.textContent).toContain(f.refus.message));
	await waitFor(() => expect(bouton(f.confirm)?.disabled).toBe(false));
}

beforeEach(() => {
	vi.resetAllMocks();
	api.listReminders.mockResolvedValue({
		groups: [
			{ contactId: 1, contactName: 'Client Démo SA', hasEmail: true, invoices: [inv(5), inv(6)] },
		],
	});
	api.getReminderPreview.mockResolvedValue(apercu);
});
afterEach(() => cleanup());

describe.each(fenetres)('rappels — fenêtre « $nom » pendant l’opération (118-2, #2155)', (f) => {
	it("Échap pendant l'opération ne ferme pas, le refus se lit, la saisie reste (M1, M2)", async () => {
		render(Page);
		await ouvrir(f);
		await fireEvent.input(f.champ(), { target: { value: 'Ma saisie' } });
		const refuser = await lancer(f);
		await echap();
		await settle();
		expect(tid(f.confirm)).not.toBeNull();
		refuser();
		await waitFor(() => expect(document.body.textContent).toContain(f.refus.message));
		expect(f.champ().value).toBe('Ma saisie');
	});

	it("la croix disparaît pendant l'opération et revient après le refus (M3, M4, M5)", async () => {
		render(Page);
		await ouvrir(f);
		expect(croix(f)).not.toBeNull();
		const refuser = await lancer(f);
		expect(croix(f)).toBeNull();
		refuser();
		await waitFor(() => expect(croix(f)).not.toBeNull());
		await fireEvent.click(croix(f)!);
		await fermee(f);
	});

	it("après le refus, Échap ferme et une autre ligne rouvre sans l'ancien message (M6)", async () => {
		await refusee(f);
		await echap();
		await fermee(f);
		for (const ligne of [1, 0]) {
			await ouvrir(f, ligne);
			expect(document.body.textContent).toContain(`— F-2026-00${5 + ligne}`);
			expect(document.body.textContent).not.toContain(f.refus.message);
			await echap();
			await fermee(f);
		}
	});

	it("hors de l'opération, Échap et la croix ferment (M5, M6)", async () => {
		render(Page);
		await ouvrir(f);
		await echap();
		await fermee(f);
		await ouvrir(f);
		await fireEvent.click(croix(f)!);
		await fermee(f);
	});

	it('le refus est annoncé (M7)', async () => {
		await refusee(f);
		const bloc = tid(f.erreur);
		expect(bloc?.getAttribute('role')).toBe('alert');
		expect(bloc?.textContent).toContain(f.refus.message);
	});

	it('une saisie invalide est annoncée aussi (revue P1, L6)', async () => {
		render(Page);
		await ouvrir(f);
		await fireEvent.input(f.invalide.champ(), { target: { value: '' } });
		await waitFor(() => expect(document.body.textContent).toContain(f.invalide.message));
		const annonces = [...document.querySelectorAll('[role="alert"]')].map((e) => e.textContent?.trim());
		expect(annonces).toContain(f.invalide.message);
	});
});

// Story 120-6a (#2291) : ce que la fenêtre montre pendant l'enregistrement est ce qui part.
describe('rappel manuel — la saisie est figée pendant l’enregistrement (120-6a, #2291)', () => {
	const manuel = fenetres[1];
	type Champ = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement;
	const champs = (): Record<string, Champ> => ({
		niveau: tid('manual-reminder-level') as HTMLSelectElement,
		frais: tid('manual-reminder-fee') as HTMLInputElement,
		date: document.querySelector('input[id$="-date"]') as HTMLInputElement,
		note: document.querySelector('textarea[id$="-note"]') as HTMLTextAreaElement,
	});
	const inactifs = () =>
		Object.fromEntries(Object.entries(champs()).map(([nom, c]) => [nom, c.disabled]));

	it('les quatre champs sont inactifs, puis se réactivent après un refus, valeurs gardées', async () => {
		render(Page);
		await ouvrir(manuel);
		expect(inactifs()).toEqual({ niveau: false, frais: false, date: false, note: false });
		await fireEvent.input(champs().frais, { target: { value: '5.00' } });
		await fireEvent.input(champs().date, { target: { value: '2026-04-20' } });
		await fireEvent.input(champs().note, { target: { value: 'Recommandé' } });

		const refuser = await lancer(manuel);
		expect(inactifs()).toEqual({ niveau: true, frais: true, date: true, note: true });

		refuser();
		await waitFor(() => expect(document.body.textContent).toContain(manuel.refus.message));
		await waitFor(() =>
			expect(inactifs()).toEqual({ niveau: false, frais: false, date: false, note: false }),
		);
		const c = champs();
		expect([c.niveau.value, c.frais.value, c.date.value, c.note.value]).toEqual([
			'2',
			'5.00',
			'2026-04-20',
			'Recommandé',
		]);
	});
});
