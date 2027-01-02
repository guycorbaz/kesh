/**
 * Story 118-7 (#2271) : la réponse d'un envoi de facture par e-mail se perd. La fenêtre se ferme, un
 * avis le dit et la facture est relue ; `emailedAt`, comparé à sa valeur d'avant l'envoi, tranche.
 * Pendant l'envoi, la fenêtre ne se ferme pas ; un refus certain s'y lit, comme avant.
 *
 * Avant la story, une réponse perdue s'affichait comme un échec, *Envoyer* actif : un second clic
 * renvoyait la facture.
 *
 * Le mock d'`i18nMsg` rend le **repli français**. Chaque test nomme la mutation de la fiche qu'il
 * attrape. Le clic hors de la fenêtre se prouve en Playwright (`invoice-send-email.spec.ts`) : la
 * bibliothèque le lit par des événements de pointeur que jsdom rend mal.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn(), beforeNavigate: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: { id: '5' }, url: new URL('http://localhost/invoices/5') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
const notify = vi.hoisted(() => ({
	notifyError: vi.fn(),
	notifyInfo: vi.fn(),
	notifySuccess: vi.fn(),
	notifyWarning: vi.fn(),
	notifyMissingFiscalYearOrFallback: vi.fn(() => false),
}));
vi.mock('$lib/shared/utils/notify', () => notify);
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
}));
vi.mock('$lib/shared/utils/feature-flags.svelte', () => ({
	featureFlags: { smtpConfigured: true, setSmtpConfigured: vi.fn() },
}));
const api = vi.hoisted(() => ({
	getInvoice: vi.fn(),
	getInvoiceEmailPreview: vi.fn(),
	sendInvoiceEmail: vi.fn(),
	listInvoiceSettlements: vi.fn(),
	getInvoiceSettings: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/invoices/invoices.api')>()),
	...api,
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: vi.fn(async () => []) }));
vi.mock('$lib/features/bank-accounts/bank-accounts.api', () => ({
	listBankAccounts: vi.fn(async () => []),
}));
vi.mock('$lib/features/reminders/reminders.api', () => ({
	listReminderHistory: vi.fn(async () => []),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
// Le jour de l'avoir est en TDFN : sans effet sur une vente dont la fiche ne porte pas cette forme.
vi.mock('$lib/features/vat-settings/vat-settings.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/vat-settings/vat-settings.api')>()),
	getVatStatus: vi.fn(async () => ({
		subject: true,
		reason: null,
		registration: null,
		setting: {
			year: 2027,
			method: 'net_tax_rate',
			periodicity: 'half_yearly',
			consideration: 'agreed',
			receivedAuthorizedOn: null,
			afcReference: null,
			pricesIncludeVat: false,
			roundPayableTo5ct: false,
		},
	})),
}));

import Page from './+page.svelte';
import { choisirCompte } from '$lib/features/invoices/settle-panel.test-helper';
import { fetchAccounts } from '$lib/features/accounts/accounts.api';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

/** Le jour d'un envoi antérieur, et deux instants du même jour : seule la microseconde les distingue. */
const AVANT = '2026-03-05T09:00:00.000001';
const APRES = '2026-03-05T09:00:00.000002';

const facture = (emailedAt: string | null): InvoiceResponse =>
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
		emailedAt,
		emailedTo: emailedAt ? 'client@example.invalid' : null,
		projectId: null,
		dunningPausedAt: null,
		dunningPausedNote: null,
		pdfFrozenAt: '2026-03-02T10:00:00.000',
		pdfLanguage: null,
		isOverdue: false,
		amountSettled: '0.00',
		amountDue: '100.00',
		version: 3,
		createdAt: '2026-03-01T00:00:00',
		updatedAt: '2026-03-05T00:00:00',
		lines: [],
	}) as unknown as InvoiceResponse;

const erreur = (code: string, status: number, message = `Message de ${code}`) => ({
	code,
	status,
	message,
});
const TIMEOUT = erreur('TIMEOUT', 0);
const REUSSITE = 'Facture envoyée par e-mail';

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const bouton = (id: string) => tid(id) as HTMLButtonElement | null;
const avis = () => tid('send-email-outcome-unknown');
const confirmer = () => bouton('send-email-confirm');
const croix = () =>
	confirmer()
		?.closest('[data-slot="dialog-content"]')
		?.querySelector<HTMLElement>('[data-slot="dialog-close"]') ?? null;
const settle = () => new Promise((r) => setTimeout(r, 30));
const echap = () => fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
const fermee = () => waitFor(() => expect(confirmer()).toBeNull());

async function ouvrir() {
	await waitFor(() => expect(bouton('send-email-button')?.disabled).toBe(false));
	await fireEvent.click(bouton('send-email-button')!);
	await waitFor(() => expect(confirmer()?.disabled).toBe(false));
}
/** Affiche la fiche (`emailedAt` d'avant l'envoi), ouvre la fenêtre et vide le compteur des lectures. */
async function preparer(avant: string | null = null) {
	api.getInvoice.mockResolvedValue(facture(avant));
	render(Page);
	await ouvrir();
	api.getInvoice.mockClear();
}
async function envoyer() {
	const n = api.sendInvoiceEmail.mock.calls.length;
	await fireEvent.click(confirmer()!);
	await waitFor(() => expect(api.sendInvoiceEmail).toHaveBeenCalledTimes(n + 1));
}
/** Un envoi dont la réponse se perd, `emailedAt` inchangé à la relecture : l'avis est affiché. */
async function reponsePerdue(avant: string | null = null) {
	await preparer(avant);
	api.sendInvoiceEmail.mockRejectedValueOnce(TIMEOUT);
	await envoyer();
	await waitFor(() => expect(avis()).not.toBeNull());
	await waitFor(() => expect(bouton('send-email-outcome-unknown-reread')?.disabled).toBe(false));
}
/** Lance l'envoi et le laisse en vol ; rend de quoi le refuser. */
async function lancer() {
	let refuser!: (e: unknown) => void;
	api.sendInvoiceEmail.mockReturnValueOnce(new Promise((_res, rej) => (refuser = rej)));
	await envoyer();
	await waitFor(() => expect(confirmer()?.disabled).toBe(true));
	return () => refuser(erreur('SMTP_SEND_FAILED', 500));
}

beforeEach(() => {
	vi.resetAllMocks();
	api.listInvoiceSettlements.mockResolvedValue([]);
	api.getInvoiceSettings.mockResolvedValue({});
	api.getInvoiceEmailPreview.mockResolvedValue({
		to: 'client@example.invalid',
		language: 'fr-CH',
		subject: 'Facture F-2026-005',
		body: 'Texte',
	});
});
afterEach(() => cleanup());

describe('fiche facture — la réponse d’un envoi par e-mail se perd (118-7, #2271)', () => {
	it.each([
		['délai dépassé', TIMEOUT],
		['connexion coupée', erreur('NETWORK_ERROR', 0)],
		['502', erreur('UNKNOWN', 502)],
		['504', erreur('UNKNOWN', 504)],
		['500 INTERNAL_ERROR', erreur('INTERNAL_ERROR', 500)],
		['503', erreur('SERVICE_UNAVAILABLE', 503)],
		['exception ordinaire', new Error('boum')],
	])('%s : la fenêtre se ferme, l’avis paraît, une relecture (M1, M2, M3)', async (_nom, err) => {
		await preparer();
		api.sendInvoiceEmail.mockRejectedValueOnce(err);
		await envoyer();
		await waitFor(() => expect(avis()).not.toBeNull());
		await fermee();
		await settle();
		expect(avis()?.textContent).toContain('la facture a peut-être été envoyée');
		expect(api.getInvoice).toHaveBeenCalledTimes(1);
		expect(api.sendInvoiceEmail).toHaveBeenCalledTimes(1);
		expect(notify.notifySuccess).not.toHaveBeenCalled();
		expect(notify.notifyError).not.toHaveBeenCalled();
	});

	it('pendant l’envoi, l’objet et le corps sont figés ; un refus certain les rend (120-6a, comme #2291)', async () => {
		await preparer();
		const champs = () => {
			const dialogue = confirmer()!.closest<HTMLElement>('[data-slot="dialog-content"]')!;
			return [...dialogue.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>('input, textarea')];
		};
		expect(champs().map((c) => c.disabled)).toEqual([false, false]);
		// Retouchés : un refus qui rechargerait l'aperçu effacerait la saisie.
		await fireEvent.input(champs()[0], { target: { value: 'Objet retouché' } });
		await fireEvent.input(champs()[1], { target: { value: 'Texte retouché' } });
		const refuser = await lancer();
		expect(champs().map((c) => c.disabled)).toEqual([true, true]);
		refuser();
		await waitFor(() => expect(champs().map((c) => c.disabled)).toEqual([false, false]));
		expect(champs().map((c) => c.value)).toEqual(['Objet retouché', 'Texte retouché']);
	});

	it('la première relecture échoue : l’avis reste, sans autre message', async () => {
		await preparer();
		api.sendInvoiceEmail.mockRejectedValueOnce(TIMEOUT);
		api.getInvoice.mockRejectedValue(erreur('NETWORK_ERROR', 0));
		await envoyer();
		await waitFor(() => expect(api.getInvoice).toHaveBeenCalledTimes(1));
		await settle();
		expect(avis()).not.toBeNull();
		expect(notify.notifyError).not.toHaveBeenCalled();
		expect(tid('invoice-detail')).not.toBeNull();
	});

	it.each([
		['premier envoi', null],
		['renvoi du même jour', AVANT],
	])('emailedAt a changé, %s : l’avis disparaît, l’envoi est annoncé (M4)', async (_nom, avant) => {
		await preparer(avant);
		api.sendInvoiceEmail.mockRejectedValueOnce(TIMEOUT);
		api.getInvoice.mockResolvedValue(facture(APRES));
		await envoyer();
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith(REUSSITE));
		await waitFor(() => expect(avis()).toBeNull());
		await fermee();
		expect(notify.notifySuccess).toHaveBeenCalledTimes(1);
		expect(tid('invoice-emailed-at')?.textContent).toContain('05.03.2026');
	});

	it('emailedAt inchangé, facture déjà envoyée une fois : l’avis reste (M5)', async () => {
		await reponsePerdue(AVANT);
		await settle();
		expect(avis()).not.toBeNull();
		expect(notify.notifySuccess).not.toHaveBeenCalled();
	});

	it('Relire tranche ; son échec s’annonce et laisse l’avis (M6)', async () => {
		await reponsePerdue(AVANT);
		const relire = () => fireEvent.click(bouton('send-email-outcome-unknown-reread')!);

		api.getInvoice.mockRejectedValueOnce(erreur('NETWORK_ERROR', 0, 'Serveur injoignable'));
		await relire();
		await waitFor(() => expect(notify.notifyError).toHaveBeenCalledWith('Serveur injoignable'));
		expect(avis()).not.toBeNull();

		// Relue inchangée : l'avis reste, sans autre message.
		await waitFor(() => expect(bouton('send-email-outcome-unknown-reread')?.disabled).toBe(false));
		await relire();
		await settle();
		expect(avis()).not.toBeNull();
		expect(notify.notifySuccess).not.toHaveBeenCalled();

		api.getInvoice.mockResolvedValue(facture(APRES));
		await relire();
		await waitFor(() => expect(avis()).toBeNull());
		expect(notify.notifySuccess).toHaveBeenCalledWith(REUSSITE);
	});

	it.each([
		erreur('SMTP_SEND_FAILED', 500),
		erreur('PDF_GENERATION_FAILED', 500),
		erreur('VALIDATION_ERROR', 422),
	])('refus certain $code : la fenêtre reste ouverte, aucun avis (M7)', async (err) => {
		await preparer();
		api.sendInvoiceEmail.mockRejectedValueOnce(err);
		await envoyer();
		await waitFor(() => expect(tid('send-email-error')?.textContent).toContain(err.message));
		expect(confirmer()?.disabled).toBe(false);
		expect(avis()).toBeNull();
		expect(api.getInvoice).not.toHaveBeenCalled();
	});

	it.each([erreur('CONTACT_ARCHIVED', 400), erreur('EMAIL_SENT_INVOICE_GONE', 409)])(
		'refus certain $code : la fenêtre se ferme comme avant, aucun avis',
		async (err) => {
			await preparer();
			api.sendInvoiceEmail.mockRejectedValueOnce(err);
			await envoyer();
			await fermee();
			expect(avis()).toBeNull();
			expect(
				[...notify.notifyError.mock.calls, ...notify.notifyWarning.mock.calls].flat(),
			).toContain(err.message);
		},
	);

	it('un nouvel envoi réussi efface l’avis, un refus le laisse (M8, M9)', async () => {
		await reponsePerdue();
		// Refus certain : l'avis de l'envoi précédent reste vrai.
		await ouvrir();
		api.sendInvoiceEmail.mockRejectedValueOnce(erreur('SMTP_SEND_FAILED', 500));
		await envoyer();
		await waitFor(() => expect(tid('send-email-error')).not.toBeNull());
		expect(avis()).not.toBeNull();

		api.sendInvoiceEmail.mockResolvedValueOnce(facture(APRES));
		api.getInvoice.mockResolvedValue(facture(APRES));
		await envoyer();
		await fermee();
		expect(avis()).toBeNull();
		expect(notify.notifySuccess).toHaveBeenCalledTimes(1);
	});

	it('200 sans corps : la fiche reste affichée, l’envoi est annoncé (M10)', async () => {
		await preparer();
		api.sendInvoiceEmail.mockResolvedValueOnce(undefined);
		// La relecture échoue : rien ne vient réparer une facture effacée.
		api.getInvoice.mockRejectedValue(erreur('NETWORK_ERROR', 0));
		await envoyer();
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith(REUSSITE));
		await fermee();
		expect(tid('invoice-detail')?.textContent).toContain('F-2026-005');
		expect(avis()).toBeNull();
	});

	it('200 : la fenêtre se ferme et l’envoi s’annonce sans attendre la relecture (M16)', async () => {
		await preparer();
		api.sendInvoiceEmail.mockResolvedValueOnce(facture(APRES));
		api.getInvoice.mockReturnValue(new Promise(() => {}));
		await envoyer();
		await fermee();
		expect(notify.notifySuccess).toHaveBeenCalledWith(REUSSITE);
		expect(api.getInvoice).toHaveBeenCalledTimes(1);
		// La fenêtre rouverte n'est pas retenue : plus aucun envoi n'est en vol.
		await ouvrir();
	});

	it('Relire attend la fin d’une relecture et d’un envoi (M17)', async () => {
		await reponsePerdue();
		const relire = () => bouton('send-email-outcome-unknown-reread');
		let rendre!: (f: InvoiceResponse) => void;
		api.getInvoice.mockReturnValueOnce(new Promise((r) => (rendre = r)));
		await fireEvent.click(relire()!);
		await waitFor(() => expect(relire()?.disabled).toBe(true));
		rendre(facture(null));
		await waitFor(() => expect(relire()?.disabled).toBe(false));

		await ouvrir();
		const refuser = await lancer();
		expect(relire()?.disabled).toBe(true);
		refuser();
		await waitFor(() => expect(relire()?.disabled).toBe(false));
	});

	it('une relecture dépassée par un nouvel envoi ne conclut pas (M18)', async () => {
		await reponsePerdue();
		let rendre!: (f: InvoiceResponse) => void;
		api.getInvoice.mockReturnValueOnce(new Promise((r) => (rendre = r)));
		await fireEvent.click(bouton('send-email-outcome-unknown-reread')!);

		// Second envoi, réponse perdue lui aussi : l'avis est désormais le sien.
		await ouvrir();
		api.sendInvoiceEmail.mockRejectedValueOnce(TIMEOUT);
		await envoyer();
		await fermee();
		await settle();
		// La relecture du premier arrive, avec un `emailedAt` neuf : elle ne dit rien du second.
		rendre(facture(APRES));
		await settle();
		expect(avis()).not.toBeNull();
		expect(notify.notifySuccess).not.toHaveBeenCalled();
	});

	it('la page passée à une autre facture : ni annonce, ni avis (M19)', async () => {
		await reponsePerdue();
		api.getInvoice.mockResolvedValue({ ...facture(APRES), id: 6 });
		await fireEvent.click(bouton('send-email-outcome-unknown-reread')!);
		await waitFor(() => expect(avis()).toBeNull());
		await settle();
		expect(notify.notifySuccess).not.toHaveBeenCalled();
	});
});

describe('fiche facture — la fenêtre d’envoi pendant l’envoi (118-7)', () => {
	it('Échap pendant l’envoi ne ferme pas ; après le refus il ferme et le bouton rouvre (M11, M12)', async () => {
		await preparer();
		const refuser = await lancer();
		await echap();
		await settle();
		expect(confirmer()).not.toBeNull();
		refuser();
		await waitFor(() => expect(tid('send-email-error')).not.toBeNull());
		await waitFor(() => expect(confirmer()?.disabled).toBe(false));
		await echap();
		await fermee();
		await ouvrir();
		expect(tid('send-email-error')).toBeNull();
	});

	it('la croix disparaît pendant l’envoi et revient après le refus (M13)', async () => {
		await preparer();
		expect(croix()).not.toBeNull();
		const refuser = await lancer();
		expect(croix()).toBeNull();
		refuser();
		await waitFor(() => expect(croix()).not.toBeNull());
		await fireEvent.click(croix()!);
		await fermee();
		await ouvrir();
	});

	it('le refus est annoncé, une saisie vide aussi (M14)', async () => {
		await preparer();
		(await lancer())();
		await waitFor(() => expect(tid('send-email-error')?.getAttribute('role')).toBe('alert'));
		await fireEvent.input(document.querySelector('input[id$="-subject"]')!, {
			target: { value: '' },
		});
		await waitFor(() =>
			expect(
				[...document.querySelectorAll('[role="alert"]')].map((e) => e.textContent?.trim()),
			).toContain("L'objet et le corps de l'e-mail ne peuvent pas être vides."),
		);
	});
});

/**
 * Revue de code P2 (M1) : une relecture lancée par l'envoi revient pendant qu'un règlement se saisit.
 * Elle ne doit rien changer à la saisie : confirmée, celle-ci devient une écriture.
 */
describe('fiche facture — un règlement saisi pendant une relecture (118-7, revue P2, M1)', () => {
	const CAISSE = {
		id: 7,
		number: '1000',
		name: 'Caisse',
		accountType: 'Asset',
		active: true,
		postable: true,
		role: null,
		currency: null,
	} as unknown as AccountResponse;
	const champ = (id: string) => document.getElementById(id) as HTMLInputElement;
	const saisie = () => ({
		montant: champ('settle-amount').value,
		date: champ('settle-date').value,
		mode: champ('settle-type').value,
		compte: champ('settle-account')?.value,
	});
	const SAISIE = { montant: '40.00', date: '2026-03-04', mode: 'internal_account', compte: '1000 — Caisse' };

	/** Retient la prochaine lecture de la facture ; rend de quoi la rendre. */
	function retenir() {
		let rendre!: (f: InvoiceResponse) => void;
		api.getInvoice.mockReturnValueOnce(new Promise((r) => (rendre = r)));
		return (f: InvoiceResponse) => rendre(f);
	}
	async function ouvrirReglement() {
		await waitFor(() => expect(bouton('settle-open')?.disabled).toBe(false));
		await fireEvent.click(bouton('settle-open')!);
		await waitFor(() => expect(champ('settle-amount')).not.toBeNull());
	}
	async function saisir() {
		await ouvrirReglement();
		await fireEvent.input(champ('settle-amount'), { target: { value: '40.00' } });
		await fireEvent.input(champ('settle-date'), { target: { value: '2026-03-04' } });
		await fireEvent.change(champ('settle-type'), { target: { value: 'internal_account' } });
		await choisirCompte();
		expect(saisie()).toEqual(SAISIE);
	}
	/** La réponse de l'envoi : le serveur n'y calcule ni le réglé, ni le reste dû, ni les frais. */
	const reponseEnvoi = () => ({
		...facture(APRES),
		amountSettled: null,
		amountDue: null,
		unpaidReminderFees: null,
	});

	beforeEach(() => {
		vi.mocked(fetchAccounts).mockResolvedValue([CAISSE]);
	});

	it('après un envoi réussi (M20)', async () => {
		await preparer();
		api.sendInvoiceEmail.mockResolvedValueOnce(reponseEnvoi());
		const rendre = retenir();
		await envoyer();
		await fermee();
		await saisir();
		rendre({ ...facture(APRES), amountDue: '100.0000' });
		await settle();
		expect(saisie()).toEqual(SAISIE);
	});

	it('après une réponse perdue (M20)', async () => {
		await preparer();
		api.sendInvoiceEmail.mockRejectedValueOnce(TIMEOUT);
		const rendre = retenir();
		await envoyer();
		await fermee();
		await saisir();
		rendre(facture(null));
		await settle();
		expect(saisie()).toEqual(SAISIE);
	});

	it('après « Relire » ; la limite suit le reste dû relu (M20)', async () => {
		await reponsePerdue();
		const rendre = retenir();
		await fireEvent.click(bouton('send-email-outcome-unknown-reread')!);
		await saisir();
		rendre({ ...facture(null), amountSettled: '70.00', amountDue: '30.00' });
		await waitFor(() => expect(document.body.textContent).toContain('70.00'));
		expect(document.body.textContent).not.toContain('Le montant dépasse ce qui reste dû');
		await fireEvent.click(bouton('settle-confirm')!);
		await waitFor(() =>
			expect(document.body.textContent).toContain('Le montant dépasse ce qui reste dû'),
		);
		expect(saisie()).toEqual(SAISIE);
	});

	it('au 200, le reste dû, le réglé et les frais affichés restent jusqu’à la relecture (M23)', async () => {
		const reglee = { ...facture(null), amountSettled: '70.00', amountDue: '30.00', unpaidReminderFees: '20.00' };
		api.getInvoice.mockResolvedValue(reglee);
		render(Page);
		await ouvrir();
		expect(tid('write-off-open')).not.toBeNull();
		// Des montants dont aucune somme affichée ne donne 70.00 : seul le réglé le porte.
		const recapitulatif = () => document.body.textContent?.includes('70.00');
		expect(recapitulatif()).toBe(true);
		api.sendInvoiceEmail.mockResolvedValueOnce(reponseEnvoi());
		retenir();
		await envoyer();
		await fermee();
		expect(tid('write-off-open')).not.toBeNull();
		expect(recapitulatif()).toBe(true);
		await ouvrirReglement();
		expect(champ('settle-amount').value).toBe('30.00');
		expect(tid('settle-unpaid-fees')?.textContent).toContain('20.00');
	});

	// Assemblage de la 0.32.0 : `sale*` ne se calcule qu'à la lecture d'une facture (Story 86-4a).
	it('au 200, la forme de la vente reste : l’avoir garde son avis de méthode TVA jusqu’à la relecture', async () => {
		const vente = { saleForm: 'tdfn', saleHasActivityCode: true, saleVatIncluded: true } as const;
		api.getInvoice.mockResolvedValue({ ...facture(null), ...vente });
		render(Page);
		await ouvrir();
		api.sendInvoiceEmail.mockResolvedValueOnce(reponseEnvoi());
		retenir();
		await envoyer();
		await fermee();
		await fireEvent.click(bouton('invoice-credit-note-button')!);
		await waitFor(() => expect(tid('vat-method-notice-credit-note')).not.toBeNull());
	});

	it('la page passée à une autre facture pendant l’envoi : ses montants ne passent pas à la première (M27)', async () => {
		await reponsePerdue();
		const rendre = retenir();
		await fireEvent.click(bouton('send-email-outcome-unknown-reread')!);
		await ouvrir();
		let accepter!: (f: InvoiceResponse) => void;
		api.sendInvoiceEmail.mockReturnValueOnce(new Promise((r) => (accepter = r)));
		await envoyer();
		rendre({ ...facture(null), id: 6, amountSettled: '70.00', amountDue: '30.00' });
		await settle();
		expect(document.body.textContent).toContain('70.00');
		retenir();
		accepter(reponseEnvoi());
		await fermee();
		expect(document.body.textContent).not.toContain('70.00');
	});

	it('la page passée à une autre facture : la saisie de la première ne lui reste pas (M24)', async () => {
		await reponsePerdue();
		const rendre = retenir();
		await fireEvent.click(bouton('send-email-outcome-unknown-reread')!);
		await saisir();
		rendre({ ...facture(null), id: 6, amountDue: '55.00' });
		// Story 116-4a (AC-9) : le panneau se ferme ; rouvert, il part de la facture affichée.
		await waitFor(() => expect(champ('settle-amount')).toBeNull());
		await ouvrirReglement();
		expect(champ('settle-amount').value).toBe('55.00');
		expect(champ('settle-type').value).toBe('bank_transfer');
	});
});
