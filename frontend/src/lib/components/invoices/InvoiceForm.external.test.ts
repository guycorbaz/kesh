/**
 * Story 115-4 (#1609) — enregistrer à l'écran une facture émise ailleurs : la case et son bloc (AC1, AC2), la
 * comparaison (AC3), l'envoi en deux temps (AC4, AC5), la réponse perdue (AC6), les refus (AC7), la modification (AC8).
 */
import { readFileSync } from 'node:fs';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import type { InvoiceResponse } from '$lib/features/invoices/invoices.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nLocale: () => 'fr-CH',
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_m, k: string) => String(args[k] ?? '')) : fallback,
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: async () => [
		{ id: 3000, number: '3000', name: 'Ventes', companyId: 1, accountType: 'Revenue', active: true, role: null, postable: true, parentId: null, version: 1, createdAt: '', updatedAt: '' },
	],
}));
const api = vi.hoisted(() => ({
	createInvoice: vi.fn(),
	updateInvoice: vi.fn(),
	getInvoice: vi.fn(),
	attachOriginalPdf: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	...api,
	getInvoiceSettings: async () => ({
		defaultReceivableAccountId: 1100,
		defaultRevenueAccountId: 3000,
		roundTo5Centimes: true,
	}),
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	getContact: async () => ({ id: 1, name: 'Client' }),
	listContacts: async () => ({ items: [{ id: 1, name: 'Client' }], total: 1, offset: 0, limit: 50 }),
}));
vi.mock('$lib/features/vat-rates/vat-rates.store.svelte', () => ({
	getVatRates: async () => [{ rate: '8.10' }, { rate: '0.00' }],
}));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: async () => [] }));
vi.mock('$lib/features/products/products.api', () => ({
	listProducts: async () => ({ items: [], total: 0, limit: 20, offset: 0 }),
}));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: async () => ({ subject: false, reason: 'not_registered', setting: null }),
}));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: async () => [],
	proposeVatCode: async () => ({ vatCodeId: null, source: null, method: null }),
}));
const auth = vi.hoisted(() => ({ currentUser: { role: 'Admin' } }));
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: auth }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: vi.fn(), notifySuccess: vi.fn() }));

import InvoiceForm from './InvoiceForm.svelte';
import { goto } from '$app/navigation';
import { clePiece, prendre } from '$lib/features/invoices/invoice-warnings.svelte';
import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
import { NOM_TROMPEUR, expectNomLisible } from '$lib/shared/utils/nom-trompeur.test-helper';

const NOT_ATTACHED = 'La facture est enregistrée, mais son PDF n’a pas été joint.';
/** Le curseur va au titre de la page qui s'ouvre (relecture de #2311, LOW 7). */
const TO_TITLE = { state: { focusTitle: true } };
const PDF = new File(['%PDF-1.7 original'], 'original.pdf', { type: 'application/pdf' });
const lost = { code: 'TIMEOUT', status: 0, message: 'délai dépassé' };
const refus = (code: string, details?: Record<string, unknown>) => ({
	code,
	status: 409,
	message: `serveur : vatRounding ${code}`,
	details,
});

beforeEach(() => {
	vi.resetAllMocks();
	auth.currentUser.role = 'Admin';
	api.createInvoice.mockResolvedValue({ id: 9 });
	api.attachOriginalPdf.mockResolvedValue({ invoiceId: 9 });
});

const settle = () => new Promise((r) => setTimeout(r, 50));
const input = (el: Element, value: string) => fireEvent.input(el, { target: { value } });
const get = <T extends HTMLElement>(sel: string) => document.querySelector<T>(sel)!;
const testid = <T extends HTMLElement>(id: string) => document.querySelector<T>(`[data-testid="${id}"]`);
const text = (id: string) => testid(id)?.textContent?.trim();
const rows = () => Array.from(document.querySelectorAll<HTMLElement>('[data-testid="invoice-lines-table"] tbody > tr'));

async function fillLine(i: number, price: string) {
	await input(rows()[i].querySelector('input[type="text"]')!, `Prestation ${i + 1}`);
	await input(rows()[i].querySelectorAll('input[inputmode="decimal"]')[1], price);
}

/** Une facture neuve, client choisi, une ligne ; le bloc ouvert et rempli sauf `external: false`. */
async function mount({ external = true } = {}) {
	const r = render(InvoiceForm);
	await settle();
	await fireEvent.focus(get('input[role="combobox"]'));
	await settle();
	await fireEvent.mouseDown(get('[role="option"]'));
	await fillLine(0, '10.10');
	if (external) {
		await fireEvent.click(testid('invoice-external')!);
		await input(get('#invoice-external-number'), 'EXT-1');
		await input(get('#invoice-external-total'), '10.92');
		await input(get('#invoice-external-vat'), '0.82');
	}
	return r;
}

async function choose(file: File) {
	await fireEvent.change(testid('invoice-external-pdf-input')!, { target: { files: [file] } });
	await settle();
}

async function submit() {
	await fireEvent.submit(get('form'));
	await settle();
}

const sent = (n = 0) => api.createInvoice.mock.calls[n][0] as Record<string, unknown>;
const banner = () => text('invoice-form-error');

describe('la case (AC1)', () => {
	it('décochée, même après un bloc rempli : la demande d’aujourd’hui, sans PDF ; recochée, la saisie est là', async () => {
		const plain = await mount({ external: false });
		await submit();
		const today = sent();
		expect(today).not.toHaveProperty('external');
		plain.unmount();

		await mount();
		await choose(PDF);
		await fireEvent.click(testid('invoice-external')!);
		expect(testid('invoice-external-fields')).toBeNull();
		expect(testid('invoice-external-comparison')).toBeNull();
		await fireEvent.click(testid('invoice-external')!);
		expect(get<HTMLInputElement>('#invoice-external-number').value).toBe('EXT-1');
		expect(text('invoice-external-pdf-name')).toBe('original.pdf');
		await fireEvent.click(testid('invoice-external')!);
		await submit();
		expect(sent(1)).toEqual(today);
		expect(api.attachOriginalPdf).not.toHaveBeenCalled();
	});
});

describe('le bloc contrôlé avant l’envoi (AC2)', () => {
	it.each([
		['#invoice-external-number', ' '],
		['#invoice-external-total', ''],
		['#invoice-external-total', '1.250'],
		['#invoice-external-vat', ''],
		['#invoice-external-vat', '0.8251'],
	])('%s à « %s » : rien n’est envoyé, le curseur est sur le champ', async (sel, value) => {
		await mount();
		await input(get(sel), value);
		await submit();
		expect(api.createInvoice).not.toHaveBeenCalled();
		expect(banner()).toBeTruthy();
		expect(testid('invoice-form-error')!.getAttribute('role')).toBe('alert');
		expect(document.activeElement).toBe(get(sel));
		expect(get(sel).getAttribute('aria-invalid')).toBe('true');
	});

	// Relecture de #2311, LOW 4 — un numéro collé ne se coupe plus en silence (mutations : `maxlength` ; contrôle retiré).
	it.each([
		['#invoice-external-number', 64, 'Numéro de la facture'],
		['#invoice-external-reference', 140, 'Référence de paiement'],
	])('%s : %d caractères passent ; un de plus : le texte entier, la limite sous le champ, rien n’est envoyé', async (sel, max, label) => {
		await mount();
		const phrase = `« ${label} » dépasse la limite de ${max} caractères : raccourcissez la saisie.`;
		// Un « ö » en deux signes ne compte qu’une fois, comme au serveur.
		await input(get(sel), `${'A'.repeat(max - 1)}o\u0308 `);
		expect(document.querySelector(`${sel}-error`)).toBeNull();
		expect(get(sel).hasAttribute('maxlength')).toBe(false);
		const long = 'B'.repeat(max + 1);
		await input(get(sel), long);
		expect(document.querySelector(`${sel}-error`)?.textContent?.trim()).toBe(phrase);
		expect(get(sel).getAttribute('aria-invalid')).toBe('true');
		expect(get(sel).getAttribute('aria-describedby')).toContain(`${sel.slice(1)}-error`);
		expect(text('invoice-external-length-announcement')).toBe(phrase);
		await submit();
		expect(api.createInvoice).not.toHaveBeenCalled();
		expect(banner()).toBe(phrase);
		expect(document.activeElement).toBe(get(sel));
		expect(get<HTMLInputElement>(sel).value).toBe(long);
	});

	it('un fichier qui n’est pas un PDF : refusé sous le champ et à l’envoi ; retiré, la facture part sans lui', async () => {
		await mount();
		await choose(new File(['PK'], 'notes.pdf', { type: 'application/pdf' }));
		expect(get('#invoice-external-pdf-error').textContent).toContain('pas un PDF');
		await submit();
		expect(api.createInvoice).not.toHaveBeenCalled();
		await fireEvent.click(testid('invoice-external-pdf-remove')!);
		await submit();
		expect(api.createInvoice).toHaveBeenCalledTimes(1);
		expect(api.attachOriginalPdf).not.toHaveBeenCalled();
	});
});

describe('le nom du fichier propose le numéro et le total', () => {
	const pdf = (name: string) => new File(['%PDF-1.7'], name, { type: 'application/pdf' });
	const value = (sel: string) => get<HTMLInputElement>(sel).value;
	const help = (sel: string) => document.querySelector(`${sel}-help`)?.textContent ?? null;

	it('champs vides remplis et signalés, la TVA jamais ; un autre fichier remplace, un champ corrigé reste', async () => {
		await mount();
		await input(get('#invoice-external-number'), '');
		await input(get('#invoice-external-total'), '');
		await input(get('#invoice-external-vat'), '');
		await choose(pdf('RE-20250304002-249.90-CHF.pdf'));
		expect(value('#invoice-external-number')).toBe('RE-20250304002');
		expect(value('#invoice-external-total')).toBe('249.90');
		expect(value('#invoice-external-vat')).toBe('');
		expect(help('#invoice-external-number')).toContain('nom du fichier');
		expect(help('#invoice-external-total')).toContain('nom du fichier');

		await input(get('#invoice-external-total'), '250.00');
		expect(help('#invoice-external-total')).toBeNull();
		await choose(pdf('2503417.pdf'));
		expect(value('#invoice-external-number')).toBe('2503417');
		expect(value('#invoice-external-total')).toBe('250.00');
		await fireEvent.click(testid('invoice-external-pdf-remove')!);
		expect(value('#invoice-external-number')).toBe('');
		expect(value('#invoice-external-total')).toBe('250.00');
	});

	it('la case décochée puis recochée ne perd pas la proposition : un autre fichier la remplace (mutation : la garder au bloc)', async () => {
		await mount();
		await input(get('#invoice-external-number'), '');
		await choose(pdf('RE-20250304002-249.90-CHF.pdf'));
		await fireEvent.click(testid('invoice-external')!);
		await fireEvent.click(testid('invoice-external')!);
		expect(help('#invoice-external-number')).toContain('nom du fichier');
		await choose(pdf('2503417.pdf'));
		expect(value('#invoice-external-number')).toBe('2503417');
	});

	it('annoncé au lecteur d’écran, comme un refus du fichier (mutation : annonce vide)', async () => {
		await mount();
		await input(get('#invoice-external-number'), '');
		expect(text('invoice-external-announcement')).toBe('');
		await choose(pdf('2503417.pdf'));
		expect(text('invoice-external-announcement')).toBe('Numéro proposé d’après le nom du fichier : vérifiez-le.');
		await input(get('#invoice-external-total'), '');
		await input(get('#invoice-external-number'), '');
		await choose(pdf('RE-20250304002-249.90-CHF.pdf'));
		expect(text('invoice-external-announcement')).toBe('Numéro et total proposés d’après le nom du fichier : vérifiez-les.');
		// Corriger un champ ne redit pas l'autre.
		await input(get('#invoice-external-number'), 'EXT-2');
		expect(text('invoice-external-announcement')).toBe('Numéro et total proposés d’après le nom du fichier : vérifiez-les.');
		await input(get('#invoice-external-total'), '');
		await choose(pdf('RE-20250304002-249.90-CHF.pdf'));
		expect(text('invoice-external-announcement')).toBe('Total proposé d’après le nom du fichier : vérifiez-le.');
		await choose(new File(['PK'], 'notes.pdf', { type: 'application/pdf' }));
		expect(text('invoice-external-announcement')).toContain('pas un PDF');
		expect(testid('invoice-external-announcement')!.getAttribute('role')).toBe('status');
	});

	it('un champ déjà saisi ne change pas (mutation : toujours remplir)', async () => {
		await mount();
		await choose(pdf('RE-20250304002-249.90-CHF.pdf'));
		expect(value('#invoice-external-number')).toBe('EXT-1');
		expect(value('#invoice-external-total')).toBe('10.92');
		expect(help('#invoice-external-number')).toBeNull();
	});

	it('un fichier refusé ne propose rien (mutation : proposer avant le contrôle)', async () => {
		await mount();
		await input(get('#invoice-external-number'), '');
		await choose(new File(['PK'], '2503417.pdf', { type: 'application/pdf' }));
		expect(value('#invoice-external-number')).toBe('');
	});
});

describe('le contrôle du fichier prend du temps (AC2)', () => {
	/** Un fichier dont la lecture attend `read`. */
	function slow(name: string) {
		const file = new File(['%PDF-1.7'], name, { type: 'application/pdf' });
		let read!: (start: string) => void;
		const start = new Promise<string>((r) => (read = r));
		Object.defineProperty(file, 'slice', { value: () => ({ text: () => start }) });
		return { file, read };
	}

	it('refusé pendant l’envoi : rien ne part (mutation : second contrôle retiré)', async () => {
		await mount();
		const { file, read } = slow('notes.pdf');
		await choose(file);
		await submit();
		expect(api.createInvoice).not.toHaveBeenCalled();
		read('PK');
		await settle();
		expect(api.createInvoice).not.toHaveBeenCalled();
		expect(banner()).toContain('pas un PDF');
	});

	it('un autre fichier choisi entre-temps : le premier est ignoré (mutation : garde du dernier fichier retirée)', async () => {
		await mount();
		const first = slow('premier.pdf');
		await choose(first.file);
		await choose(PDF);
		first.read('%PDF-');
		await settle();
		expect(text('invoice-external-pdf-name')).toBe('original.pdf');
	});

	it('pas de « Retirer » avant la réponse (mutation : le fichier précédent gardé pendant le contrôle)', async () => {
		await mount();
		await choose(PDF);
		expect(testid('invoice-external-pdf-remove')).not.toBeNull();
		const { file, read } = slow('second.pdf');
		await choose(file);
		expect(testid('invoice-external-pdf-remove')).toBeNull();
		read('%PDF-');
		await settle();
		expect(testid('invoice-external-pdf-remove')).not.toBeNull();
	});
});

describe('la comparaison (AC3)', () => {
	it('suit la règle choisie, sans l’arrondi à 5 centimes de la société ; « — » sans montant ou sans calcul', async () => {
		const { getByRole } = await mount();
		for (const i of [1, 2]) {
			await fireEvent.click(getByRole('button', { name: 'Ligne libre' }));
			await fillLine(i, '10.10');
		}
		await input(get('#invoice-external-total'), '32.76');
		await input(get('#invoice-external-vat'), '2.46');
		expect(text('invoice-external-compare-vat-difference')).toBe('+0.01');
		expect(text('invoice-external-compare-total-difference')).toBe('+0.01');
		await fireEvent.change(get('#invoice-external-rounding'), { target: { value: 'per_line' } });
		expect(text('invoice-external-compare-vat-difference')).toBe('0.00');
		expect(text('invoice-external-compare-total-kesh')).toBe('32.76');
		expect(text('invoices-footer-total-amount')).toBe('32.76');

		await input(get('#invoice-external-total'), '');
		expect(text('invoice-external-compare-total-original')).toBe('—');
		expect(text('invoice-external-compare-total-difference')).toBe('—');
		await input(rows()[0].querySelectorAll('input[inputmode="decimal"]')[1], '1.250');
		expect(text('invoice-external-compare-vat-kesh')).toBe('—');
		expect(text('invoice-external-compare-vat-difference')).toBe('—');
	});
});

describe('enregistrer (AC4)', () => {
	it('la création, puis le PDF, puis la page ; deux envois rapides n’en font qu’un ; le bouton dit l’étape', async () => {
		let create!: (v: unknown) => void;
		let attach!: (v: unknown) => void;
		api.createInvoice.mockImplementation(() => new Promise((r) => (create = r)));
		api.attachOriginalPdf.mockImplementation(() => new Promise((r) => (attach = r)));
		await mount();
		await input(get('#invoice-external-reference'), 'RF18');
		await choose(PDF);
		expect(text('invoice-form-sending-status')).toBe('');
		// Envoyé depuis un champ, que l'envoi fige : le curseur passe au bouton, qui le garde (LOW 7 ; mutations :
		// bouton désactivé ; curseur laissé au champ).
		get('#invoice-external-total').focus();
		await Promise.all([fireEvent.submit(get('form')), fireEvent.submit(get('form'))]);
		await settle();
		const button = testid<HTMLButtonElement>('create-invoice-button')!;
		expect(document.activeElement).toBe(button);
		expect(button.disabled).toBe(false);
		expect(button.getAttribute('aria-disabled')).toBe('true');
		expect(testid('invoice-form-sending-status')!.getAttribute('role')).toBe('status');
		expect(testid('invoice-form-sending-status')!.closest('fieldset')).toBeNull();
		expect(text('invoice-form-sending-status')).toBe('Enregistrement…');
		expect(text('create-invoice-button')).toBe('Enregistrement…');
		// La saisie est figée dès la création : ce qui part est ce qui se voit.
		for (const id of ['#invoice-external-total', '#invoice-external-pdf', '[data-testid="invoice-external-pdf-remove"]']) {
			expect(get(id).matches(':disabled'), id).toBe(true);
		}
		expect(testid('invoice-form-cancel')!.matches(':disabled')).toBe(false);
		expect(api.attachOriginalPdf).not.toHaveBeenCalled();
		create({ id: 9 });
		await settle();
		expect(text('create-invoice-button')).toBe('Envoi du PDF…');
		expect(text('invoice-form-sending-status')).toBe('Envoi du PDF…');
		expect(document.activeElement).toBe(button);
		expect(get('#invoice-external-total').matches(':disabled')).toBe(true);
		expect(goto).not.toHaveBeenCalled();
		attach({});
		await settle();
		expect(api.createInvoice).toHaveBeenCalledTimes(1);
		expect(sent().external).toEqual({
			number: 'EXT-1',
			totalInclVat: '10.92',
			vatTotal: '0.82',
			vatRounding: 'per_rate',
			paymentReference: 'RF18',
		});
		expect(api.attachOriginalPdf).toHaveBeenCalledExactlyOnceWith(9, PDF, false);
		expect(notifySuccess).toHaveBeenCalledExactlyOnceWith('Facture créée');
		expect(goto).toHaveBeenCalledExactlyOnceWith('/invoices/9', TO_TITLE);
		await submit();
		expect(api.createInvoice).toHaveBeenCalledTimes(1);
	});

	it('les avertissements de la réponse attendent la page (mutation : `keepWarnings` retiré)', async () => {
		api.createInvoice.mockResolvedValue({ id: 9, warnings: [{ code: 'VAT_TEST', message: 'À vérifier.' }] });
		await mount();
		await submit();
		expect(prendre(clePiece('invoice', 9))).toHaveLength(1);
	});

	it('la page fermée pendant l’envoi : l’utilisateur n’est pas ramené (mutation : garde retirée)', async () => {
		let create!: (v: unknown) => void;
		api.createInvoice.mockImplementation(() => new Promise((r) => (create = r)));
		const r = await mount();
		await submit();
		r.unmount();
		create({ id: 9 });
		await settle();
		expect(goto).not.toHaveBeenCalled();
	});

	it('déjà enregistrée, avec un PDF : celui-ci n’est pas envoyé, et c’est dit', async () => {
		api.createInvoice.mockResolvedValue({ id: 5, alreadyRecorded: true, pdfFrozenAt: '2026-01-02T00:00:00' });
		await mount();
		await choose(PDF);
		await submit();
		expect(api.attachOriginalPdf).not.toHaveBeenCalled();
		expect(notifySuccess).toHaveBeenCalledExactlyOnceWith(
			'Cette facture était déjà enregistrée.',
			'Elle a déjà un PDF ; celui que vous avez choisi n’a pas été envoyé.',
		);
		expect(goto).toHaveBeenCalledWith('/invoices/5', TO_TITLE);
	});

	it('déjà enregistrée, sans PDF : le PDF choisi est envoyé', async () => {
		api.createInvoice.mockResolvedValue({ id: 5, alreadyRecorded: true, pdfFrozenAt: null });
		await mount();
		await choose(PDF);
		await submit();
		expect(api.attachOriginalPdf).toHaveBeenCalledTimes(1);
		expect(notifySuccess).toHaveBeenCalledExactlyOnceWith('Cette facture était déjà enregistrée.', undefined);
	});
});

describe('le PDF ne passe pas (AC5)', () => {
	it('refusé : une seule création, la phrase et le motif, la page s’ouvre', async () => {
		api.attachOriginalPdf.mockRejectedValue({ code: 'X', status: 400, message: 'Fichier refusé.' });
		await mount();
		await choose(PDF);
		await submit();
		expect(api.createInvoice).toHaveBeenCalledTimes(1);
		expect(notifyError).toHaveBeenCalledExactlyOnceWith(NOT_ATTACHED, 'Fichier refusé.');
		expect(notifySuccess).not.toHaveBeenCalled();
		expect(goto).toHaveBeenCalledWith('/invoices/9', TO_TITLE);
	});

	it.each([
		['arrivé', '2026-01-02T00:00:00', 0],
		['absent', null, 1],
	])('réponse perdue, PDF %s', async (_nom, pdfFrozenAt, notified) => {
		api.attachOriginalPdf.mockRejectedValue(lost);
		api.getInvoice.mockResolvedValue({ id: 9, pdfFrozenAt });
		await mount();
		await choose(PDF);
		await submit();
		expect(notifyError).toHaveBeenCalledTimes(notified);
		if (notified) expect(notifyError).toHaveBeenCalledWith(NOT_ATTACHED, undefined);
		expect(goto).toHaveBeenCalledWith('/invoices/9', TO_TITLE);
	});
});

describe('le PDF, puis la relecture, perdus (AC5)', () => {
	it('la page s’ouvre sans rien affirmer de faux (mutations : annoncer « pas joint » ; se taire)', async () => {
		api.attachOriginalPdf.mockRejectedValue(lost);
		api.getInvoice.mockRejectedValue(lost);
		await mount();
		await choose(PDF);
		await submit();
		expect(notifyError).not.toHaveBeenCalled();
		expect(notifySuccess).toHaveBeenCalledWith('Facture créée');
		expect(goto).toHaveBeenCalledWith('/invoices/9', TO_TITLE);
	});
});

describe('la création perdue (AC6)', () => {
	it('un corps illisible est une réponse perdue : « Réessayer », et la même demande (mutation : lire `saved.id` hors du `try`)', async () => {
		api.createInvoice.mockResolvedValueOnce(undefined).mockResolvedValueOnce({ id: 5, alreadyRecorded: true });
		await mount();
		await submit();
		expect(document.activeElement).toBe(testid('invoice-external-retry'));
		expect(goto).not.toHaveBeenCalled();
		await fireEvent.click(testid('invoice-external-retry')!);
		await settle();
		expect(sent(1)).toBe(sent(0));
		expect(goto).toHaveBeenCalledExactlyOnceWith('/invoices/5', TO_TITLE);
	});

	it('pendant « Réessayer » : le bouton garde le curseur et ne renvoie rien de plus ; Annuler reste offert', async () => {
		let answer!: (v: unknown) => void;
		api.createInvoice.mockRejectedValueOnce(lost).mockImplementationOnce(() => new Promise((r) => (answer = r)));
		await mount();
		await submit();
		await fireEvent.click(testid('invoice-external-retry')!);
		await fireEvent.click(testid('invoice-external-retry')!);
		await settle();
		expect(api.createInvoice).toHaveBeenCalledTimes(2);
		expect(document.activeElement).toBe(testid('invoice-external-retry'));
		expect(testid('invoice-external-retry')!.matches(':disabled')).toBe(false);
		expect(testid('invoice-external-retry')!.getAttribute('aria-disabled')).toBe('true');
		expect(testid('invoice-form-cancel')!.matches(':disabled')).toBe(false);
		answer({ id: 5 });
		await settle();
		expect(goto).toHaveBeenCalledWith('/invoices/5', TO_TITLE);
	});

	it('la saisie reste figée ; « Réessayer » renvoie la même demande, puis le PDF', async () => {
		api.createInvoice.mockRejectedValueOnce(lost).mockRejectedValueOnce(lost);
		api.createInvoice.mockResolvedValueOnce({ id: 5, alreadyRecorded: true, pdfFrozenAt: null });
		await mount();
		await choose(PDF);
		await submit();
		const first = JSON.stringify(sent(0));
		expect(text('invoice-external-unknown-outcome-text')).toContain('ne crée jamais la facture deux fois');
		expect(testid('invoice-resume-entry')).toBeNull();
		expect(testid('create-invoice-button')).toBeNull();
		expect(get('#invoice-external-number').matches(':disabled')).toBe(true);
		await submit();
		expect(api.createInvoice).toHaveBeenCalledTimes(1);

		await fireEvent.click(testid('invoice-external-retry')!);
		await settle();
		expect(testid('invoice-external-retry')).toBeTruthy();
		expect(get('#invoice-external-number').matches(':disabled')).toBe(true);
		await fireEvent.click(testid('invoice-external-retry')!);
		await settle();
		expect(sent(2)).toBe(sent(0));
		expect(JSON.stringify(sent(2))).toBe(first);
		expect(api.attachOriginalPdf).toHaveBeenCalledExactlyOnceWith(5, PDF, false);
		expect(goto).toHaveBeenCalledExactlyOnceWith('/invoices/5', TO_TITLE);
	});

	it('« Réessayer » refusé : le gel est levé, le curseur est sur le champ', async () => {
		api.createInvoice.mockRejectedValueOnce(lost);
		api.createInvoice.mockRejectedValueOnce(refus('INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE'));
		await mount();
		await submit();
		await fireEvent.click(testid('invoice-external-retry')!);
		await settle();
		expect(testid('invoice-external-unknown-outcome')).toBeNull();
		expect(document.activeElement).toBe(get('#invoice-external-number'));
		expect(testid<HTMLButtonElement>('create-invoice-button')!.disabled).toBe(false);
	});
});

describe('un refus du serveur (AC7)', () => {
	it.each([
		['VAT', '#invoice-external-vat', 'La TVA de l’original est de 2.46, Kesh calcule 2.55. Vérifiez « Arrondi de la TVA », puis les codes TVA des lignes.'],
		['TOTAL', '#invoice-external-total', 'Le total de l’original est de 32.76, Kesh calcule 33.00. Vérifiez les montants de l’original, puis les lignes.'],
	])('écart %s : la phrase composée, le curseur, la saisie intacte', async (kind, sel, phrase) => {
		const details = { vatTotal: '2.46', computedVat: '2.55', totalInclVat: '32.76', computedTotal: '33.00' };
		api.createInvoice.mockRejectedValueOnce(refus(`INVOICE_EXTERNAL_${kind}_MISMATCH`, details));
		await mount();
		await submit();
		expect(banner()).toBe(phrase);
		expect(document.body.textContent).not.toContain('vatRounding');
		expect(document.activeElement).toBe(get(sel));
		expect(get<HTMLInputElement>('#invoice-external-number').value).toBe('EXT-1');
		expect(goto).not.toHaveBeenCalled();
		await submit();
		expect(api.createInvoice).toHaveBeenCalledTimes(2);
	});

	it('numéro déjà pris : le curseur sur le numéro, et le lien vers la facture qui le porte', async () => {
		api.createInvoice.mockRejectedValueOnce(refus('INVOICE_EXTERNAL_NUMBER_TAKEN', { invoiceId: 42 }));
		await mount();
		await submit();
		expect(document.activeElement).toBe(get('#invoice-external-number'));
		expect(testid('invoice-external-taken-link')!.getAttribute('href')).toBe('/invoices/42');
	});

	it('numéro refusé par le serveur : sa phrase sous le champ, tant que le numéro est celui-là (mutations : bandeau seul ; phrase gardée)', async () => {
		api.createInvoice.mockRejectedValueOnce(refus('INVOICE_EXTERNAL_NUMBER_INVALID'));
		await mount();
		await submit();
		expect(document.activeElement).toBe(get('#invoice-external-number'));
		expect(document.querySelector('#invoice-external-number-error')?.textContent).toContain('INVOICE_EXTERNAL_NUMBER_INVALID');
		expect(banner()).toContain('INVOICE_EXTERNAL_NUMBER_INVALID');
		await input(get('#invoice-external-number'), 'EXT-2');
		expect(document.querySelector('#invoice-external-number-error')).toBeNull();
	});

	it('refusée : plus rien n’est annoncé en cours, le bouton revient (mutation : phase gardée)', async () => {
		api.createInvoice.mockRejectedValueOnce(refus('INVOICE_EXTERNAL_NUMBER_TAKEN'));
		await mount();
		await submit();
		expect(text('invoice-form-sending-status')).toBe('');
		expect(testid('create-invoice-button')!.getAttribute('aria-disabled')).not.toBe('true');
	});

	it('un autre refus : le message du serveur, sans lien', async () => {
		api.createInvoice.mockRejectedValueOnce({ code: 'NOT_FOUND', status: 404, message: 'Client introuvable.' });
		await mount();
		await submit();
		expect(banner()).toBe('Client introuvable.');
		// Aucun champ à nommer : le curseur va au bandeau, la saisie est rendue.
		expect(document.activeElement).toBe(testid('invoice-form-error'));
		expect(get('#invoice-external-number').matches(':disabled')).toBe(false);
		expect(testid('invoice-external-taken-link')).toBeNull();
	});
});

describe('la modification (AC8)', () => {
	const EXTERNAL = {
		totalInclVat: '10.92',
		vatTotal: '0.82',
		paymentReference: 'RF18',
		totalDifference: '0',
		vatDifference: '0',
	};
	const mountDraft = async (over: Partial<InvoiceResponse>) => {
		const invoice = {
			id: 7,
			companyId: 1,
			contactId: 1,
			invoiceNumber: 'EXT-1',
			status: 'draft',
			date: '2026-06-15',
			dueDate: null,
			paymentTerms: null,
			projectId: null,
			totalAmount: '10.10',
			version: 1,
			vatRounding: 'per_line',
			pdfFrozenAt: null,
			lines: [
				{ id: 1, invoiceId: 7, position: 0, description: 'A', quantity: '1', unitPrice: '10.10', vatRate: '8.10', lineTotal: '10.10', revenueAccountId: null, createdAt: '' },
			],
			...over,
		} as unknown as InvoiceResponse;
		render(InvoiceForm, { invoice });
		await settle();
	};

	it('brouillon émis ailleurs : le bloc en lecture, la comparaison ; sans PDF, aucun avertissement', async () => {
		await mountDraft({ external: EXTERNAL });
		const block = text('invoice-external-readonly');
		for (const t of ['EXT-1', '10.92', '0.82', 'ligne par ligne', 'RF18']) expect(block).toContain(t);
		expect(testid('invoice-external-readonly')!.querySelector('input')).toBeNull();
		expect(testid('invoice-external')).toBeNull();
		expect(text('invoice-external-readonly-help')).toContain('supprimez ce brouillon');
		expect(text('invoice-external-compare-vat-difference')).toBe('0.00');
		expect(testid('invoice-external-detach-warning')).toBeNull();
		api.updateInvoice.mockResolvedValue({ id: 7 });
		await submit();
		expect(api.updateInvoice.mock.calls[0][1]).not.toHaveProperty('external');
	});

	it('qui ne peut pas supprimer s’adresse à un administrateur', async () => {
		auth.currentUser.role = 'Comptable';
		await mountDraft({ external: EXTERNAL });
		expect(text('invoice-external-readonly-help')).toContain('demandez à un administrateur');
	});

	it('avec son PDF : corriger le détache, il se rejoint depuis la page', async () => {
		await mountDraft({ external: EXTERNAL, pdfOrigin: 'external', pdfFrozenAt: '2026-01-02T00:00:00' });
		expect(text('invoice-external-detach-warning')).toContain('depuis la page de la facture.');
		expect(text('invoice-external-detach-warning')).not.toContain('après la validation');
	});

	it('brouillon de Kesh qui a reçu son original : l’avertissement « après la validation », sans le bloc', async () => {
		await mountDraft({ pdfOrigin: 'external', pdfFrozenAt: '2026-01-02T00:00:00' });
		expect(testid('invoice-external-readonly')).toBeNull();
		expect(testid('invoice-external-comparison')).toBeNull();
		expect(text('invoice-external-detach-warning')).toContain('après la validation');
	});

	it('brouillon ordinaire : rien', async () => {
		await mountDraft({ pdfOrigin: 'kesh' });
		expect(testid('invoice-external-readonly')).toBeNull();
		expect(testid('invoice-external-detach-warning')).toBeNull();
	});
});

it('aucun message du formulaire ne reste en français hors de `i18nMsg` (mutation : notifySuccess(\'Facture modifiée\'))', () => {
	const source = readFileSync('src/lib/components/invoices/InvoiceForm.svelte', 'utf8').split('\n');
	const code = source.filter((l) => !/^\s*(\/\/|\*|\/\*|<!--|console\.)/.test(l));
	expect(code.length).toBeGreaterThan(1000);
	// Un repli de `i18nMsg` suit une virgule ou ouvre sa ligne ; un message en dur suit un retour, une affectation ou un appel.
	expect(code.filter((l) => /(return |= |\(|\? |: )['"`][A-ZÀ-Ý][^'"`]* /.test(l))).toEqual([]);
});

// Story 120-7a (#2284) — un ancien nom trompeur se lit dans l’ordre de ses caractères.
describe('le PDF choisi — nom trompeur (Story 120-7a, #2284)', () => {
	it('le nom affiché (mutation : `isolateName` retiré)', async () => {
		await mount();
		await choose(new File(['%PDF-1.7'], NOM_TROMPEUR, { type: 'application/pdf' }));
		expectNomLisible(text('invoice-external-pdf-name'));
	});
});
