/**
 * Correctif 1828 — à la modification d'un brouillon, une réponse perdue n'est plus un échec (AC 1 à 12) :
 * l'avis, le conflit de version jugé sur la facture relue, la fenêtre qui n'écrase rien, le gel et le curseur.
 */
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : fallback,
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: vi.fn(async () => [
		{ id: 3000, number: '3000', name: 'Ventes', companyId: 1, accountType: 'Revenue', active: true, role: null, postable: true, parentId: null, version: 1, createdAt: '', updatedAt: '' },
	]),
}));
const api = vi.hoisted(() => ({ settings: vi.fn(), get: vi.fn(), create: vi.fn(), update: vi.fn() }));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: () => api.settings(),
	getInvoice: (...a: unknown[]) => api.get(...a),
	createInvoice: (r: unknown) => api.create(r),
	updateInvoice: (id: number, r: unknown) => api.update(id, r),
	attachOriginalPdf: vi.fn(),
}));
const contacts = vi.hoisted(() => ({ list: vi.fn() }));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: vi.fn(async (id: number) => ({ id, name: id === 1 ? 'Client' : 'Autre client' })),
	listContacts: (q: unknown) => contacts.list(q),
}));
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: vi.fn(async () => [{ rate: '8.10' }, { rate: '2.60' }]),
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: vi.fn(async () => []) }));
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: vi.fn(async () => ({ items: [], total: 0, limit: 20, offset: 0 })),
}));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: vi.fn(async () => ({ subject: false, reason: 'not_registered', setting: null })),
}));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: vi.fn(async () => []),
	proposeVatCode: vi.fn(async () => ({ vatCodeId: null, source: null, method: null })),
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));

import InvoiceForm from './InvoiceForm.svelte';
import { goto } from '$app/navigation';
import { getContact } from '$lib/features/contacts/contacts.api';
import { notifyError, notifySuccess } from '$lib/shared/utils/notify';

const REGLAGES = { defaultReceivableAccountId: 1100, defaultRevenueAccountId: 3000, roundTo5Centimes: false };
const erreur = (code: string, status: number, details?: Record<string, unknown>) => ({
	code,
	status,
	message: `message ${code}`,
	...(details ? { details } : {}),
});
const CONFLIT = erreur('OPTIMISTIC_LOCK_CONFLICT', 409);
const ILLEGAL = erreur('ILLEGAL_STATE_TRANSITION', 409);
const PERDUE = erreur('NETWORK_ERROR', 0);

const ligne = (position: number, over: Record<string, unknown> = {}) => ({
	id: position,
	invoiceId: 7,
	position,
	lineType: 'priced',
	description: `Prestation ${position}`,
	quantity: '1.0000',
	unitPrice: '100.0000',
	vatRate: '8.10',
	lineTotal: '100.00',
	revenueAccountId: null,
	vatCodeId: null,
	priceType: 'net',
	createdAt: '',
	...over,
});
const facture = (over: Record<string, unknown> = {}) =>
	({
		id: 7,
		companyId: 1,
		contactId: 1,
		invoiceNumber: null,
		status: 'draft',
		date: '2026-06-15',
		dueDate: '2026-07-15',
		paymentTerms: '30 jours net',
		projectId: null,
		reverseCharge: null,
		reverseChargeProposed: false,
		totalAmount: '200.00',
		version: 1,
		vatRounding: 'per_rate',
		lines: [ligne(1), ligne(2)],
		...over,
	}) as unknown as InvoiceResponse;

const settle = () => new Promise((r) => setTimeout(r, 60));
const el = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const conditions = () => document.querySelector('#invoice-payment-terms') as HTMLInputElement;
const bouton = () => el('create-invoice-button') as HTMLButtonElement;
const gele = (x: Element) => x.matches(':disabled');
const fenetre = () => document.querySelector<HTMLElement>('[role="dialog"]');
const champsNommes = () => el('invoice-conflict-fields')?.textContent?.trim() ?? null;

async function monter(over: Record<string, unknown> = {}) {
	const r = render(InvoiceForm, { invoice: facture(over) });
	await settle();
	return r;
}
async function saisir(valeur: string) {
	await fireEvent.input(conditions(), { target: { value: valeur } });
}
async function enregistrer() {
	await fireEvent.submit(document.querySelector('form')!);
	await settle();
}
async function dansLaFenetre(texte: string) {
	const b = [...fenetre()!.querySelectorAll('button')].find((x) => x.textContent?.trim() === texte)!;
	await fireEvent.click(b);
	await settle();
}
/** Une promesse que le test résout lui-même. */
function enAttente<T = unknown>() {
	let resoudre!: (v: T) => void;
	let rejeter!: (e: unknown) => void;
	const promesse = new Promise<T>((a, b) => {
		resoudre = a;
		rejeter = b;
	});
	return { promesse, resoudre, rejeter };
}

beforeEach(() => {
	vi.resetAllMocks();
	api.settings.mockResolvedValue(REGLAGES);
	contacts.list.mockResolvedValue({ items: [], total: 0, offset: 0, limit: 50 });
});

describe('la réponse perdue (AC 1 à 4)', () => {
	it.each<[string, unknown]>([
		['500', erreur('INTERNAL_ERROR', 500)],
		['502', erreur('BAD_GATEWAY', 502)],
		['503', erreur('SERVICE_UNAVAILABLE', 503)],
		['504', erreur('GATEWAY_TIMEOUT', 504)],
		['délai', erreur('TIMEOUT', 0)],
		['coupure', PERDUE],
		['erreur brute', new Error('boum')],
	])('AC1 — %s : l’avis, aucun échec, saisie intacte, bouton actif (mutation : garde `!invoice`)', async (_nom, rejet) => {
		api.update.mockRejectedValueOnce(rejet);
		await monter();
		await saisir('10 jours');
		await enregistrer();

		expect(el('invoice-edit-lost-reply-text')?.textContent).toBe(
			'La réponse de Kesh n’est pas arrivée. Votre modification est peut-être enregistrée. Enregistrez de nouveau, avant de changer autre chose : Kesh vous dira si elle l’est.',
		);
		expect(el('invoice-form-error')).toBeNull();
		expect(el('invoice-unknown-outcome'), 'l’avis de la création').toBeNull();
		expect(notifyError).not.toHaveBeenCalled();
		expect(api.get, 'aucune relecture').not.toHaveBeenCalled();
		expect(conditions().value).toBe('10 jours');
		expect(gele(conditions())).toBe(false);
		expect(gele(bouton())).toBe(false);
		expect(document.activeElement).toBe(el('invoice-edit-notice'));
	});

	it.each<[string, unknown, string | null]>([
		['500 de Kesh', erreur('INTERNAL_ERROR', 500), 'message INTERNAL_ERROR'],
		['503 de Kesh', erreur('SERVICE_UNAVAILABLE', 503), 'message SERVICE_UNAVAILABLE'],
		['504 d’un proxy', erreur('GATEWAY_TIMEOUT', 504), null],
		['coupure', PERDUE, null],
		['erreur brute', new Error('boum'), null],
	])('%s : le message du serveur suit l’avis, s’il y en a un', async (_nom, rejet, attendu) => {
		api.update.mockRejectedValueOnce(rejet);
		await monter();
		await enregistrer();
		expect(el('invoice-edit-lost-reply')).not.toBeNull();
		expect(el('invoice-edit-lost-reply-server')?.textContent ?? null).toBe(attendu);
	});

	it('AC2 — renvoyer : « déjà enregistrée », lien, formulaire figé, un seul PUT de plus, aucune fenêtre', async () => {
		api.update.mockRejectedValueOnce(PERDUE).mockRejectedValueOnce(CONFLIT);
		await monter();
		await saisir(' 10 jours ');
		await enregistrer();
		api.get.mockResolvedValue(facture({ version: 2, paymentTerms: '10 jours' }));
		await enregistrer();

		expect(el('invoice-edit-lost-reply'), 'l’avis précédent s’efface').toBeNull();
		expect(el('invoice-edit-already-saved-text')?.textContent).toBe(
			'La facture porte déjà ces valeurs : votre modification est enregistrée.',
		);
		const lien = el('invoice-edit-already-saved-link')!;
		expect([lien.getAttribute('href'), lien.getAttribute('target'), lien.getAttribute('rel')]).toEqual([
			'/invoices/7',
			'_blank',
			'noopener',
		]);
		expect(fenetre()).toBeNull();
		expect(notifyError).not.toHaveBeenCalled();
		expect(gele(conditions())).toBe(true);
		expect(gele(bouton())).toBe(true);
		expect(document.activeElement).toBe(el('invoice-edit-notice'));
		expect(api.get.mock.calls, 'la relecture ne se rejoue pas').toEqual([[7, { retry: false }]]);

		// Entrée dans un formulaire figé (mutation : gel sans garde d'`onSubmit`).
		await enregistrer();
		expect(api.update).toHaveBeenCalledTimes(2);
	});

	it('AC3 — perdue avant l’écriture : le second envoi passe comme un enregistrement ordinaire', async () => {
		api.update.mockRejectedValueOnce(PERDUE).mockResolvedValueOnce({ id: 7 });
		await monter();
		await saisir('10 jours');
		await enregistrer();
		await enregistrer();
		expect(api.update.mock.calls[1]).toEqual(api.update.mock.calls[0]);
		expect(el('invoice-edit-lost-reply')).toBeNull();
		expect(api.get).not.toHaveBeenCalled();
		expect(goto).toHaveBeenCalledWith('/invoices/7');
		expect(notifySuccess).toHaveBeenCalledWith('Facture modifiée');
	});

	it('AC4 — saisie retouchée après la perte : la fenêtre nomme le champ ; *Annuler* garde la saisie', async () => {
		api.update.mockRejectedValueOnce(PERDUE).mockRejectedValueOnce(CONFLIT);
		await monter();
		await saisir('10 jours');
		await enregistrer();
		await saisir('20 jours');
		api.get.mockResolvedValue(facture({ version: 2, paymentTerms: '10 jours' }));
		await enregistrer();
		expect(fenetre()).not.toBeNull();
		expect(champsNommes()).toBe('Champs qui diffèrent de votre saisie : Conditions de paiement.');
		await dansLaFenetre('Annuler');
		expect(fenetre()).toBeNull();
		expect(conditions().value).toBe('20 jours');
		expect(gele(conditions())).toBe(false);
	});

	it('un refus du client après la perte laisse l’avis : rien n’est parti', async () => {
		api.update.mockRejectedValueOnce(PERDUE);
		await monter();
		await enregistrer();
		await fireEvent.input(document.querySelector('#invoice-due-date')!, { target: { value: '2020-01-01' } });
		await enregistrer();
		expect(api.update).toHaveBeenCalledTimes(1);
		expect(el('invoice-form-error')).not.toBeNull();
		expect(el('invoice-edit-lost-reply')).not.toBeNull();
	});
});

describe('la facture changée par un autre (AC 5, 8)', () => {
	const AUTRE = () =>
		facture({
			version: 2,
			contactId: 2,
			dueDate: '2026-08-01',
			projectId: 4,
			reverseCharge: true,
			lines: [ligne(1), ligne(2, { quantity: '3.0000' })],
		});

	it('la fenêtre dit ce que fait chaque geste et nomme les champs, jamais les valeurs', async () => {
		api.update.mockRejectedValue(CONFLIT);
		api.get.mockResolvedValue(AUTRE());
		await monter();
		await enregistrer();
		const texte = fenetre()!.textContent!;
		expect(texte).toContain(
			'La facture enregistrée a changé depuis que vous l’avez ouverte, par quelqu’un d’autre ou par votre propre enregistrement. « Recharger » remplace votre saisie par la facture enregistrée. « Annuler » garde votre saisie à l’écran, mais Kesh refusera de l’enregistrer tant que vous n’aurez pas rechargé.',
		);
		expect(champsNommes()).toBe(
			'Champs qui diffèrent de votre saisie : Contact, Échéance, Autoliquidation par le preneur, Compte analytique, Ligne 2.',
		);
		expect(texte).not.toContain('2026-08-01');
	});

	it('plusieurs lignes : leurs rangs ; un autre nombre de lignes : « Lignes »', async () => {
		api.update.mockRejectedValue(CONFLIT);
		const cinq = [1, 2, 3, 4, 5].map((p) => ligne(p));
		api.get.mockResolvedValue(
			facture({ version: 2, lines: cinq.map((l, i) => (i === 1 || i === 4 ? { ...l, description: 'x' } : l)) }),
		);
		await monter({ lines: cinq });
		await enregistrer();
		expect(champsNommes()).toBe('Champs qui diffèrent de votre saisie : Lignes 2 et 5.');
		await dansLaFenetre('Annuler');
		api.get.mockResolvedValue(facture({ version: 3, lines: cinq.slice(0, 3) }));
		await enregistrer();
		expect(champsNommes()).toBe('Champs qui diffèrent de votre saisie : Lignes.');
	});

	it('*Annuler* puis *Enregistrer*, autant de fois qu’on veut : l’ancienne version repart, toujours refusée (mutation : version relue adoptée)', async () => {
		api.update.mockRejectedValue(CONFLIT);
		api.get.mockResolvedValue(AUTRE());
		await monter();
		await saisir('10 jours');
		for (let n = 1; n <= 3; n++) {
			await enregistrer();
			expect(api.update).toHaveBeenCalledTimes(n);
			expect(api.update.mock.calls[n - 1][1]).toMatchObject({ version: 1, contactId: 1, paymentTerms: '10 jours' });
			await dansLaFenetre('Annuler');
			expect(conditions().value).toBe('10 jours');
			expect(gele(bouton())).toBe(false);
		}
	});

	it('seul *Recharger* en sort : la saisie est remplacée, la version relue repart', async () => {
		api.update.mockRejectedValueOnce(CONFLIT).mockResolvedValueOnce({ id: 7 });
		api.get.mockResolvedValue(AUTRE());
		await monter();
		await saisir('10 jours');
		await enregistrer();
		await dansLaFenetre('Recharger');
		expect(fenetre()).toBeNull();
		expect(conditions().value).toBe('30 jours net');
		await enregistrer();
		expect(api.update.mock.calls[1][1]).toMatchObject({ version: 2, contactId: 2, paymentTerms: '30 jours net' });
	});

	it('*Recharger* en cours : la fenêtre ne se ferme pas et rien ne part ; jamais l’ancien client à la version fraîche', async () => {
		api.update.mockRejectedValueOnce(CONFLIT).mockResolvedValueOnce({ id: 7 });
		api.get.mockResolvedValue(AUTRE());
		await monter();
		await enregistrer();
		const client = enAttente<Awaited<ReturnType<typeof getContact>>>();
		vi.mocked(getContact).mockReturnValueOnce(client.promesse);
		await dansLaFenetre('Recharger');
		expect(gele(el('invoice-conflict-cancel')!), '*Annuler* inactif').toBe(true);
		// `.click()`, comme un vrai clic : `fireEvent` atteindrait l'écouteur d'un bouton inactif.
		el('invoice-conflict-cancel')!.click();
		await settle();
		expect(fenetre()).not.toBeNull();
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		await settle();
		expect(fenetre(), 'Échap sans effet').not.toBeNull();
		expect(document.querySelector('[data-slot="dialog-close"]'), 'pas de croix').toBeNull();
		expect([...fenetre()!.querySelectorAll('button')].filter((b) => !gele(b))).toEqual([]);
		await enregistrer();
		expect(api.update).toHaveBeenCalledTimes(1);

		client.resoudre({ id: 2, name: 'Autre client' } as Awaited<ReturnType<typeof getContact>>);
		await settle();
		expect(fenetre()).toBeNull();
		await enregistrer();
		expect(api.update.mock.calls[1][1]).toMatchObject({ version: 2, contactId: 2 });
	});

	it('*Recharger* en échec : le motif dans la fenêtre, *Annuler* de nouveau actif, saisie intacte, l’ancienne version repart', async () => {
		api.update.mockRejectedValue(CONFLIT);
		api.get.mockResolvedValueOnce(AUTRE()).mockRejectedValueOnce(PERDUE).mockResolvedValue(AUTRE());
		await monter();
		await saisir('10 jours');
		await enregistrer();
		await dansLaFenetre('Recharger');
		expect(fenetre()?.textContent).toContain('message NETWORK_ERROR');
		expect(gele(el('invoice-conflict-cancel')!)).toBe(false);
		expect(gele(el('invoice-conflict-reload')!)).toBe(false);
		el('invoice-conflict-cancel')!.click();
		await settle();
		expect(fenetre()).toBeNull();
		expect(conditions().value).toBe('10 jours');
		await enregistrer();
		expect(api.update).toHaveBeenCalledTimes(2);
		expect(api.update.mock.calls[1][1]).toMatchObject({ version: 1, contactId: 1, paymentTerms: '10 jours' });
	});

	it('*Recharger* en cours, fenêtre fermée malgré tout : *Enregistrer* n’envoie rien (seconde garde)', async () => {
		api.update.mockRejectedValue(CONFLIT);
		api.get.mockResolvedValue(AUTRE());
		await monter();
		await enregistrer();
		vi.mocked(getContact).mockReturnValueOnce(enAttente<Awaited<ReturnType<typeof getContact>>>().promesse);
		await dansLaFenetre('Recharger');
		// `fireEvent` atteint l'écouteur d'un bouton inactif : la seule façon d'arriver ici.
		await fireEvent.click(el('invoice-conflict-cancel')!);
		await settle();
		expect(fenetre()).toBeNull();
		await enregistrer();
		expect(api.update).toHaveBeenCalledTimes(1);
		expect(vi.mocked(notifyError).mock.calls).toEqual([
			["Veuillez d'abord résoudre le conflit de version avant de ré-enregistrer"],
		]);
	});

	it.each<[string, () => Promise<unknown>]>([
		['*Annuler*', () => dansLaFenetre('Annuler')],
		['Échap', async () => {
			await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
			await settle();
		}],
		['*Recharger*', () => dansLaFenetre('Recharger')],
	])('la fenêtre fermée par %s rend le curseur à *Enregistrer*', async (_nom, fermer) => {
		api.update.mockRejectedValue(CONFLIT);
		api.get.mockResolvedValue(AUTRE());
		await monter();
		await enregistrer();
		await fermer();
		expect(fenetre()).toBeNull();
		expect(document.activeElement).toBe(bouton());
	});

	it('AC8 — relecture en échec : la fenêtre sans noms, saisie intacte ; ceux du conflit précédent ne restent pas', async () => {
		api.update.mockRejectedValue(CONFLIT);
		api.get.mockResolvedValueOnce(AUTRE()).mockRejectedValueOnce(PERDUE);
		await monter();
		await saisir('10 jours');
		await enregistrer();
		expect(champsNommes()).not.toBeNull();
		await dansLaFenetre('Annuler');
		await enregistrer();
		expect(fenetre()).not.toBeNull();
		expect(champsNommes()).toBeNull();
		expect([...fenetre()!.querySelectorAll('button')].map((b) => b.textContent?.trim())).toEqual(
			expect.arrayContaining(['Annuler', 'Recharger']),
		);
		await dansLaFenetre('Annuler');
		expect(conditions().value).toBe('10 jours');
		expect(gele(conditions())).toBe(false);
	});
});

describe('la facture n’est plus un brouillon (AC 6)', () => {
	it.each([
		['conflit de version, validée', CONFLIT, 'validated'],
		['conflit de version, annulée', CONFLIT, 'cancelled'],
		['transition refusée, validée', ILLEGAL, 'validated'],
	])('%s : l’avis et le lien, même à valeurs égales ; plus aucun envoi', async (_nom, rejet, status) => {
		api.update.mockRejectedValue(rejet);
		api.get.mockResolvedValue(facture({ version: 2, status }));
		await monter();
		await enregistrer();
		expect(el('invoice-edit-not-draft-text')?.textContent).toBe(
			'Cette facture n’est plus un brouillon : elle ne se modifie plus ici.',
		);
		expect(el('invoice-edit-not-draft-link')?.getAttribute('href')).toBe('/invoices/7');
		expect(el('invoice-edit-already-saved')).toBeNull();
		expect(el('invoice-form-error')).toBeNull();
		expect(fenetre()).toBeNull();
		expect(notifyError).not.toHaveBeenCalled();
		expect(api.get.mock.calls).toEqual([[7, { retry: false }]]);
		expect(gele(conditions())).toBe(true);
		expect(gele(bouton())).toBe(true);
		await enregistrer();
		expect(api.update).toHaveBeenCalledTimes(1);
	});

	it('figé, aucun geste n’écrit la saisie', async () => {
		api.update.mockRejectedValue(ILLEGAL);
		api.get.mockResolvedValue(facture({ status: 'validated' }));
		const { getByRole, getByTestId } = await monter();
		await enregistrer();
		const rangs = () => document.querySelectorAll('[data-testid="invoice-lines-table"] tbody > tr').length;
		for (const b of [
			getByRole('button', { name: 'Supprimer la ligne 1' }),
			getByRole('button', { name: 'Ligne libre' }),
			getByTestId('invoice-add-comment-line'),
		])
			await fireEvent.click(b);
		await fireEvent.click(getByTestId('invoice-reverse-charge'));
		expect((getByTestId('invoice-reverse-charge') as HTMLInputElement).checked).toBe(false);
		await choisirAutreClient();
		expect(rangs()).toBe(2);
		expect((document.querySelector('#invoice-contact') as HTMLInputElement).value).toBe('Client');
	});
});

/** Le choix d'un autre client, sans frappe : le `focus` simulé atteint un champ inactif. */
async function choisirAutreClient() {
	contacts.list.mockResolvedValue({ items: [{ id: 2, name: 'Autre client' }], total: 1, offset: 0, limit: 50 });
	await fireEvent.focus(document.querySelector('#invoice-contact')!);
	await settle();
	const option = document.querySelector('[role="option"]');
	if (option) await fireEvent.mouseDown(option);
	await settle();
}

describe('un refus expliqué reste un refus (AC 11)', () => {
	it('compte analytique archivé : même code, facture encore en brouillon ; ni gel ni fenêtre, curseur au bandeau après la relecture', async () => {
		api.update.mockRejectedValue(ILLEGAL);
		const relecture = enAttente<InvoiceResponse>();
		api.get.mockReturnValue(relecture.promesse);
		await monter();
		await saisir('10 jours');
		await enregistrer();
		expect(gele(conditions()), 'figé pendant la relecture').toBe(true);
		expect(el('invoice-form-error')).toBeNull();
		relecture.resoudre(facture({ version: 1 }));
		await settle();
		expect(el('invoice-form-error')?.textContent).toContain('message ILLEGAL_STATE_TRANSITION');
		expect(document.activeElement).toBe(el('invoice-form-error'));
		expect(fenetre()).toBeNull();
		expect(el('invoice-edit-not-draft')).toBeNull();
		expect(gele(conditions())).toBe(false);
		expect(gele(bouton())).toBe(false);
		expect(conditions().value).toBe('10 jours');
	});

	it('transition refusée, relecture en échec : le refus, sans gel ni fenêtre', async () => {
		api.update.mockRejectedValue(ILLEGAL);
		api.get.mockRejectedValue(PERDUE);
		await monter();
		await enregistrer();
		expect(el('invoice-form-error')?.textContent).toContain('message ILLEGAL_STATE_TRANSITION');
		expect(fenetre()).toBeNull();
		expect(gele(conditions())).toBe(false);
		expect(document.activeElement).toBe(el('invoice-form-error'));
	});

	it('un refus ordinaire ne relit rien ; curseur au bandeau', async () => {
		api.update.mockRejectedValue(erreur('VALIDATION_ERROR', 400));
		await monter();
		await enregistrer();
		expect(el('invoice-form-error')?.textContent).toContain('message VALIDATION_ERROR');
		expect(document.activeElement).toBe(el('invoice-form-error'));
		expect(api.get).not.toHaveBeenCalled();
		expect(gele(conditions())).toBe(false);
	});

	it('réglages illisibles, refus d’avant l’envoi : curseur au bandeau, rien n’est parti', async () => {
		await monter();
		api.settings.mockRejectedValue(erreur('VALIDATION_ERROR', 400));
		await enregistrer();
		expect(api.update).not.toHaveBeenCalled();
		expect(gele(conditions())).toBe(false);
		expect(document.activeElement).toBe(el('invoice-form-error'));
	});
});

describe('pendant l’envoi et la relecture (AC 12)', () => {
	it('champs figés, un second envoi est impossible (mutation : champs laissés ouverts)', async () => {
		const envoi = enAttente();
		const relecture = enAttente<InvoiceResponse>();
		api.update.mockReturnValue(envoi.promesse);
		api.get.mockReturnValue(relecture.promesse);
		await monter();
		await enregistrer();
		expect(gele(conditions())).toBe(true);
		await choisirAutreClient();
		expect((document.querySelector('#invoice-contact') as HTMLInputElement).value).toBe('Client');
		await enregistrer();
		envoi.rejeter(CONFLIT);
		await settle();
		expect(gele(conditions()), 'figé pendant la relecture').toBe(true);
		expect(gele(bouton())).toBe(true);
		await enregistrer();
		expect(api.update).toHaveBeenCalledTimes(1);
		relecture.resoudre(facture({ version: 2, paymentTerms: 'autre' }));
		await settle();
		expect(gele(conditions())).toBe(false);
	});

	it('le bouton et la zone de statut disent l’enregistrement, relecture comprise', async () => {
		const envoi = enAttente();
		const relecture = enAttente<InvoiceResponse>();
		api.update.mockReturnValue(envoi.promesse);
		api.get.mockReturnValue(relecture.promesse);
		await monter();
		const dit = () => [bouton().textContent?.trim(), el('invoice-form-sending-status')?.textContent];
		expect(dit()).toEqual(['Enregistrer', '']);
		await enregistrer();
		expect(dit()).toEqual(['Enregistrement…', 'Enregistrement…']);
		envoi.rejeter(CONFLIT);
		await settle();
		expect(dit()).toEqual(['Enregistrement…', 'Enregistrement…']);
		relecture.resoudre(facture({ version: 2, paymentTerms: 'autre' }));
		await settle();
		expect(dit()).toEqual(['Enregistrer', '']);
	});
});

describe('page quittée pendant l’envoi (AC 12) : le résultat s’annonce, sans retour forcé', () => {
	const PERDUE_AILLEURS =
		'La réponse de Kesh n’est pas arrivée : la modification de la facture est peut-être enregistrée. Ouvrez la facture pour le vérifier.';

	it.each<[string, unknown, string]>([
		['un refus', erreur('VALIDATION_ERROR', 400), 'message VALIDATION_ERROR'],
		['un conflit', CONFLIT, 'message OPTIMISTIC_LOCK_CONFLICT'],
		['une coupure', PERDUE, PERDUE_AILLEURS],
		['une erreur 500', erreur('INTERNAL_ERROR', 500), PERDUE_AILLEURS],
	])('puis %s : une notification, aucune relecture', async (_nom, rejet, message) => {
		const envoi = enAttente();
		api.update.mockReturnValue(envoi.promesse);
		const { unmount } = await monter();
		await enregistrer();
		unmount();
		envoi.rejeter(rejet);
		await settle();
		expect(vi.mocked(notifyError).mock.calls).toEqual([[message]]);
		expect(api.get).not.toHaveBeenCalled();
		expect(goto).not.toHaveBeenCalled();
	});

	it('pendant la relecture : le refus s’annonce', async () => {
		const relecture = enAttente<InvoiceResponse>();
		api.update.mockRejectedValue(ILLEGAL);
		api.get.mockReturnValue(relecture.promesse);
		const { unmount } = await monter();
		await enregistrer();
		unmount();
		relecture.resoudre(facture());
		await settle();
		expect(vi.mocked(notifyError).mock.calls).toEqual([['message ILLEGAL_STATE_TRANSITION']]);
	});

	it('avant l’envoi, réglages illisibles : le refus s’annonce, rien n’est parti', async () => {
		const reglages = enAttente();
		const { unmount } = await monter();
		api.settings.mockReturnValue(reglages.promesse);
		await enregistrer();
		unmount();
		reglages.rejeter(erreur('VALIDATION_ERROR', 400));
		await settle();
		expect(notifyError).toHaveBeenCalledTimes(1);
		expect(vi.mocked(notifyError).mock.calls[0][0]).toContain('Impossible de valider les paramètres de facturation');
		expect(api.update).not.toHaveBeenCalled();
	});

	it('puis succès : « Facture modifiée », sans retour à la facture', async () => {
		const envoi = enAttente();
		api.update.mockReturnValue(envoi.promesse);
		const { unmount } = await monter();
		await enregistrer();
		unmount();
		envoi.resoudre({ id: 7 });
		await settle();
		expect(vi.mocked(notifySuccess).mock.calls).toEqual([['Facture modifiée']]);
		expect(goto).not.toHaveBeenCalled();
	});
});

describe('les autres brouillons (AC 9)', () => {
	it.each<[string, Record<string, unknown>]>([
		['de loyer', { leaseId: 3, leaseKind: 'rent', leasePeriodStart: '2026-06-01', leasePeriodEnd: '2026-06-30' }],
		[
			'émis ailleurs',
			{
				invoiceNumber: 'EXT-1',
				external: { totalInclVat: '216.20', vatTotal: '16.20', paymentReference: null, totalDifference: '0', vatDifference: '0' },
			},
		],
	])('un brouillon %s suit le même chemin', async (_nom, over) => {
		api.update.mockRejectedValueOnce(PERDUE).mockRejectedValueOnce(CONFLIT);
		api.get.mockResolvedValue(facture({ ...over, version: 2 }));
		await monter(over);
		await enregistrer();
		expect(el('invoice-edit-lost-reply')).not.toBeNull();
		await enregistrer();
		expect(el('invoice-edit-already-saved')).not.toBeNull();
		expect(gele(bouton())).toBe(true);
	});
});
