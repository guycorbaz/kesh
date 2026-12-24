// Story 99-1 (#1370) — le conflit de version à la modification d'un contact : le formulaire
// reste ouvert avec la saisie, Kesh relit le contact et montre ce qui a été enregistré
// entre-temps, sans rien renvoyer tout seul (règle de la 34-6, reprise par la 73-1a).
//
// Chaque test nomme la mutation de la fiche qu'il attrape (M1 à M15). Les tests rougissent sur
// `c3c55a372` : le `catch` de `submitForm` fermait le formulaire et ouvrait le dialogue de conflit.
//
// ⚠️ Le mock d'`i18nMsg` rend le texte de repli, arguments interpolés comme le vrai : les textes
// attendus ici sont ceux du repli de la page, pas ceux des catalogues (qu'`i18n-keys.test.ts` garde).

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';

vi.mock('$app/environment', () => ({ browser: true }));
// 108-2 (#2109) : les gestes d'écriture ne se montrent qu'à Admin et Comptable.
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/contacts') } }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

const notifyErrorMock = vi.hoisted(() => vi.fn());
const notifySuccessMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (m: string) => notifyErrorMock(m),
	notifySuccess: (m: string) => notifySuccessMock(m),
}));

const listContactsMock = vi.hoisted(() => vi.fn());
const getContactMock = vi.hoisted(() => vi.fn());
const createContactMock = vi.hoisted(() => vi.fn());
const updateContactMock = vi.hoisted(() => vi.fn());
const archiveContactMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: (q?: unknown) => listContactsMock(q),
	getContact: (id: number, call?: unknown) => getContactMock(id, call),
	createContact: (p: unknown) => createContactMock(p),
	updateContact: (id: number, p: unknown) => updateContactMock(id, p),
	archiveContact: (id: number, p: unknown) => archiveContactMock(id, p),
}));

import Page from './+page.svelte';

function c(partial: Partial<ContactResponse> & { id: number; name: string }): ContactResponse {
	return {
		companyId: 1,
		contactType: 'Entreprise',
		firstName: null,
		lastName: null,
		isClient: true,
		isSupplier: false,
		address: null,
		addressStructured: { street: '', building: '', postalCode: '', city: '', country: 'CH' },
		addressCountryKnown: true,
		email: null,
		phone: null,
		ideNumber: null,
		clientNumber: null,
		defaultPaymentTerms: null,
		defaultPaymentTermsDays: null,
		defaultPaymentTermsLabel: null,
		language: null,
		salutation: 'Neutre',
		active: true,
		version: 3,
		createdAt: '',
		updatedAt: '',
		...partial,
	};
}

const A = c({ id: 1, name: 'Boulangerie des Tilleuls', email: 'contact@tilleuls.example', phone: '021 555 01 01' });
const B = c({ id: 2, name: 'Menuiserie Perrin', version: 7 });
const PERSONNE = c({
	id: 3,
	name: 'Zoé Blanc',
	contactType: 'Personne',
	firstName: 'Zoé',
	lastName: 'Blanc',
	salutation: 'Madame',
});

function conflict409() {
	return { code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'Conflit de version — la ressource a été modifiée', status: 409 };
}

/** Les lectures de la LISTE (celles de la sonde portent `search`). */
function listCalls() {
	return listContactsMock.mock.calls.filter(([q]) => !(q as { search?: string })?.search).length;
}

function champ(id: string): HTMLInputElement {
	const el = document.querySelector<HTMLInputElement>(`#${id}`);
	if (!el) throw new Error(`champ #${id} introuvable`);
	return el;
}
const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const texte = (id: string) => tid(id)?.textContent?.trim() ?? null;
async function saisir(id: string, valeur: string) {
	await fireEvent.input(champ(id), { target: { value: valeur } });
}
async function choisir(id: string, valeur: string) {
	await fireEvent.change(champ(id), { target: { value: valeur } });
}
function caseA(libelle: string): HTMLInputElement {
	const l = [...document.querySelectorAll('form label')].find((x) => (x.textContent ?? '').trim() === libelle);
	const el = l?.querySelector<HTMLInputElement>('input[type="checkbox"]');
	if (!el) throw new Error(`case « ${libelle} » introuvable`);
	return el;
}

const mount = () => render(Page);

async function ouvrirEdition(rang = 0) {
	await waitFor(() => expect(document.querySelectorAll('button[aria-label="Modifier"]').length).toBeGreaterThan(rang));
	await fireEvent.click(document.querySelectorAll('button[aria-label="Modifier"]')[rang]);
	await waitFor(() => champ('form-type'));
}

async function enregistrer() {
	await fireEvent.click(tid('contact-form-submit')!);
}

const formOuvert = () => document.querySelector('#form-type') !== null;

function liste(...items: ContactResponse[]) {
	listContactsMock.mockImplementation(() => Promise.resolve({ items, total: items.length, limit: 20, offset: 0 }));
}

/** Une promesse qu'on résout à la main, pour maîtriser l'ORDRE des réponses. */
function differe<T>() {
	let resoudre!: (v: T) => void;
	let rejeter!: (e: unknown) => void;
	const promesse = new Promise<T>((ok, ko) => {
		resoudre = ok;
		rejeter = ko;
	});
	return { promesse, resoudre, rejeter };
}

beforeEach(() => {
	vi.clearAllMocks();
	liste(A);
	updateContactMock.mockResolvedValue({});
	archiveContactMock.mockResolvedValue({});
});

describe('AC1 — le formulaire reste ouvert, la saisie intacte', () => {
	it('un 409 de version relit le contact, garde le formulaire et sa saisie, et n’ouvre pas le dialogue de conflit (M1, M2)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4 });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(getContactMock).toHaveBeenCalledTimes(1));
		// Sans rejeu : un échec de relecture s'affiche tout de suite (motif de la 34-8).
		expect(getContactMock).toHaveBeenCalledWith(1, { retry: false });
		await waitFor(() => expect(tid('contact-conflict-notice')).not.toBeNull());
		expect(formOuvert()).toBe(true);
		expect(champ('form-phone').value).toBe('021 999 99 99');
		expect(tid('contact-conflict-dialog')).toBeNull();
		expect(tid('contact-form-submit')!.hasAttribute('disabled')).toBe(false);
	});

	it('le déclencheur est le CODE : un 409 d’un autre code ne relit rien et garde son message (M2)', async () => {
		mount();
		await ouvrirEdition();
		updateContactMock.mockRejectedValueOnce({ code: 'AUTRE_CONFLIT', message: 'Autre conflit', status: 409 });
		await enregistrer();

		await waitFor(() => expect(texte('contact-form-error')).toBe('Autre conflit'));
		expect(getContactMock).not.toHaveBeenCalled();
		expect(tid('contact-conflict-notice')).toBeNull();
		expect(formOuvert()).toBe(true);
	});
});

describe('AC2 — la valeur enregistrée entre-temps est montrée sous le champ', () => {
	it('champ modifié des deux côtés : « Enregistré entre-temps », IDE formaté, avis de bloc ; saisie conservée (M5, M6)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-ide', 'CHE-109.322.551');
		getContactMock.mockResolvedValue({ ...A, version: 4, ideNumber: 'CHE116281710' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-changed-ide-number')).not.toBeNull());
		expect(texte('contact-conflict-changed-ide-number')).toBe('Enregistré entre-temps : CHE-116.281.710');
		expect(champ('form-ide').value).toBe('CHE-109.322.551');
		expect(texte('contact-conflict-notice')).toContain('remplacera');
		expect(texte('contact-conflict-notice')).toContain('le contact');
	});

	// Story 85-11 (AC-15) — le numéro TVA de la 85-4b : signalé sous son champ, mis en forme
	// suisse pour un numéro `CHE…`, et jamais écrasé par la saisie.
	it('numéro TVA modifié des deux côtés : « Enregistré entre-temps », saisie conservée (85-11)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-vat-number', 'DE222222222');
		getContactMock.mockResolvedValue({ ...A, version: 4, vatNumber: 'CHE109322551' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-changed-vat-number')).not.toBeNull());
		expect(texte('contact-conflict-changed-vat-number')).toBe('Enregistré entre-temps : CHE-109.322.551 TVA');
		expect(champ('form-vat-number').value).toBe('DE222222222');
	});

	it('numéro TVA changé ailleurs seulement : repris dans le champ et signalé (85-11)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4, vatNumber: 'DE123456789' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-merged-vat-number')).not.toBeNull());
		expect(texte('contact-conflict-merged-vat-number')).toBe('Repris de l’enregistrement entre-temps : DE123456789');
		expect(champ('form-vat-number').value).toBe('DE123456789');
	});

	it('champ non touché mais changé ailleurs : repris ; non touché et inchangé : aucune ligne (M5)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4, email: 'nouveau@tilleuls.example' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-merged-email')).not.toBeNull());
		expect(texte('contact-conflict-merged-email')).toBe(
			'Repris de l’enregistrement entre-temps : nouveau@tilleuls.example',
		);
		expect(champ('form-email').value).toBe('nouveau@tilleuls.example');
		expect(champ('form-phone').value).toBe('021 999 99 99');
		expect(tid('contact-conflict-changed-phone')).toBeNull();
		expect(tid('contact-conflict-merged-phone')).toBeNull();
		expect(tid('contact-conflict-merged-name')).toBeNull();
		expect(texte('contact-conflict-notice')).toContain('repris la valeur enregistrée');
	});

	it('la langue, la civilité et les cases se lisent par leur libellé, jamais par un code ou « true » (R9)', async () => {
		liste(PERSONNE);
		mount();
		await ouvrirEdition();
		await saisir('form-firstname', 'Zoé-Anne');
		getContactMock.mockResolvedValue({
			...PERSONNE,
			version: 4,
			language: 'DE',
			salutation: 'Monsieur',
			isSupplier: true,
			isClient: false,
		});
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-merged-salutation')).not.toBeNull());
		expect(texte('contact-conflict-merged-salutation')).toContain('Monsieur');
		expect(texte('contact-conflict-merged-language')).toContain('DE');
		expect(texte('contact-conflict-merged-is-supplier')).toContain('oui');
		expect(texte('contact-conflict-merged-is-client')).toContain('non');
		expect(texte('contact-conflict-merged-is-supplier')).not.toMatch(/true|false/);
		expect(caseA('Fournisseur').checked).toBe(true);
		expect(caseA('Client').checked).toBe(false);
	});
});

describe('AC3 — les conditions de paiement : un seul champ comparé', () => {
	it('(a) mon texte, son délai : conflit montré sous Délai, ma saisie et son champ inchangés ; l’envoi porte mon texte et un délai nul (M9)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-payment-terms', '10 jours dès réception');
		getContactMock.mockResolvedValue({ ...A, version: 4, defaultPaymentTermsDays: 30 });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-changed-payment-condition')).not.toBeNull());
		expect(texte('contact-conflict-changed-payment-condition')).toBe('Enregistré entre-temps : 30 jours');
		const sousDelai = champ('form-payment-terms-days').closest('div')!;
		expect(sousDelai.querySelector('[data-testid="contact-conflict-changed-payment-condition"]')).not.toBeNull();
		expect(champ('form-payment-terms').value).toBe('10 jours dès réception');
		expect(champ('form-payment-terms').disabled).toBe(false);
		expect(champ('form-payment-terms-days').value).toBe('');

		await enregistrer();
		await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
		expect(updateContactMock.mock.calls[1][1]).toMatchObject({
			version: 4,
			defaultPaymentTerms: '10 jours dès réception',
			defaultPaymentTermsDays: null,
		});
	});

	it('(b) mon délai, son texte : la ligne s’affiche sous Conditions, mon délai reste (M9)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-payment-terms-days', '15');
		getContactMock.mockResolvedValue({ ...A, version: 4, defaultPaymentTerms: '60 jours net' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-changed-payment-condition')).not.toBeNull());
		expect(texte('contact-conflict-changed-payment-condition')).toBe('Enregistré entre-temps : 60 jours net');
		const sousConditions = champ('form-payment-terms').closest('div')!;
		expect(sousConditions.querySelector('[data-testid="contact-conflict-changed-payment-condition"]')).not.toBeNull();
		expect(champ('form-payment-terms-days').value).toBe('15');
	});

	it('(c) aucun des deux touché, l’autre change le délai : les deux champs prennent la valeur relue ensemble (M9)', async () => {
		liste({ ...A, defaultPaymentTerms: '30 jours net' });
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4, defaultPaymentTerms: null, defaultPaymentTermsDays: 45 });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-merged-payment-condition')).not.toBeNull());
		expect(texte('contact-conflict-merged-payment-condition')).toBe(
			'Repris de l’enregistrement entre-temps : 45 jours',
		);
		expect(champ('form-payment-terms-days').value).toBe('45');
		expect(champ('form-payment-terms').value).toBe('');
	});

	it('« 030 » et « 30 » jours ne font pas de conflit (M9)', async () => {
		liste({ ...A, defaultPaymentTermsDays: 30 });
		mount();
		await ouvrirEdition();
		await saisir('form-payment-terms-days', '030');
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4, defaultPaymentTermsDays: 30, email: 'z@tilleuls.example' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-notice')).not.toBeNull());
		expect(tid('contact-conflict-changed-payment-condition')).toBeNull();
		expect(tid('contact-conflict-merged-payment-condition')).toBeNull();
		expect(tid('contact-conflict-merged-email')).not.toBeNull();
	});
});

describe('AC4 — le clic suivant part à la version relue, rien n’est renvoyé tout seul', () => {
	it('aucun envoi avant le clic ; le second envoi porte la version relue et les valeurs montrées (M3, M4)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4, email: 'nouveau@tilleuls.example' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();
		await waitFor(() => expect(tid('contact-conflict-merged-email')).not.toBeNull());
		await new Promise((r) => setTimeout(r, 60));
		expect(updateContactMock).toHaveBeenCalledTimes(1);

		await enregistrer();
		await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
		expect(updateContactMock.mock.calls[1][0]).toBe(1);
		expect(updateContactMock.mock.calls[1][1]).toMatchObject({
			version: 4,
			email: 'nouveau@tilleuls.example',
			phone: '021 999 99 99',
		});
	});

	it('la liste est relue après une relecture réussie (M13)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		const avant = listCalls();
		getContactMock.mockResolvedValue({ ...A, version: 4 });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-notice')).not.toBeNull());
		await waitFor(() => expect(listCalls()).toBe(avant + 1));
	});
});

describe('AC5 — valeurs déjà enregistrées', () => {
	it('le formulaire se ferme sur « déjà enregistrées », sans nouvel envoi, liste relue (M7)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		const avant = listCalls();
		getContactMock.mockResolvedValue({ ...A, version: 4, phone: '021 999 99 99' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(formOuvert()).toBe(false));
		expect(notifySuccessMock).toHaveBeenCalledWith('Ces valeurs étaient déjà enregistrées.');
		expect(updateContactMock).toHaveBeenCalledTimes(1);
		await waitFor(() => expect(listCalls()).toBe(avant + 1));
	});
});

describe('AC6 — relecture impossible', () => {
	it('avis « rechargez la page », saisie et version inchangées, bouton actif ; le clic suivant repart à la version périmée (M14)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockRejectedValue(new Error('réseau coupé'));
		updateContactMock.mockRejectedValue(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-reload-failed')).not.toBeNull());
		expect(texte('contact-conflict-reload-failed')).toBe(
			'Conflit de version et relecture impossible — rechargez la page.',
		);
		expect(formOuvert()).toBe(true);
		expect(champ('form-phone').value).toBe('021 999 99 99');
		expect(tid('contact-form-submit')!.hasAttribute('disabled')).toBe(false);
		await enregistrer();
		await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
		expect(updateContactMock.mock.calls[1][1]).toMatchObject({ version: 3 });
	});
});

describe('AC7 — le type changé ailleurs n’est pas fusionné', () => {
	it('aucune fusion, saisie gardée, avis qui demande de recharger (M11)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({
			...A,
			version: 4,
			contactType: 'Personne',
			name: 'Boulangerie Tilleuls',
			firstName: 'Zoé',
			lastName: 'Blanc',
			email: 'autre@tilleuls.example',
		});
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-type-changed')).not.toBeNull());
		expect(texte('contact-conflict-type-changed')).toContain('Rechargez la page');
		expect(champ('form-type').value).toBe('Entreprise');
		expect(champ('form-email').value).toBe('contact@tilleuls.example');
		expect(champ('form-phone').value).toBe('021 999 99 99');
		expect(tid('contact-conflict-merged-email')).toBeNull();
		await enregistrer();
		await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
		expect(updateContactMock.mock.calls[1][1]).toMatchObject({ version: 3 });
	});

	it('un type changé par la saisie ne déclenche rien de particulier', async () => {
		mount();
		await ouvrirEdition();
		await choisir('form-type', 'Personne');
		await saisir('form-firstname', 'Zoé');
		await saisir('form-lastname', 'Blanc');
		getContactMock.mockResolvedValue({ ...A, version: 4, email: 'autre@tilleuls.example' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-merged-email')).not.toBeNull());
		expect(tid('contact-conflict-type-changed')).toBeNull();
		expect(champ('form-type').value).toBe('Personne');
	});
});

describe('AC8 — une réponse tardive ne touche pas le contact ouvert depuis', () => {
	async function fermerPuisOuvrirB(fermeture: 'bouton' | 'echap') {
		if (fermeture === 'bouton') {
			const annuler = [...document.querySelectorAll('button')].find((b) => (b.textContent ?? '').trim() === 'Annuler');
			await fireEvent.click(annuler!);
		} else {
			await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape', code: 'Escape' });
		}
		await waitFor(() => expect(formOuvert()).toBe(false));
		await ouvrirEdition(1);
		await waitFor(() => expect(champ('form-name').value).toBe('Menuiserie Perrin'));
	}

	for (const fermeture of ['bouton', 'echap'] as const) {
		it(`le 409 de A arrive après la fermeture (${fermeture}) et l’ouverture de B : B intact (M8, M10)`, async () => {
			liste(A, B);
			mount();
			await ouvrirEdition(0);
			const envoi = differe<never>();
			updateContactMock.mockReturnValueOnce(envoi.promesse);
			await saisir('form-phone', '021 999 99 99');
			await enregistrer();
			await fermerPuisOuvrirB(fermeture);
			await saisir('form-phone', '079 000 00 00');

			getContactMock.mockResolvedValue({ ...A, version: 9, email: 'autre@tilleuls.example' });
			envoi.rejeter(conflict409());
			await new Promise((r) => setTimeout(r, 80));

			expect(champ('form-name').value).toBe('Menuiserie Perrin');
			expect(champ('form-phone').value).toBe('079 000 00 00');
			expect(champ('form-email').value).toBe('');
			expect(tid('contact-conflict-notice')).toBeNull();
			expect(tid('contact-conflict-reload-failed')).toBeNull();
			// B part à SA version, jamais à celle de A.
			updateContactMock.mockResolvedValueOnce({});
			await enregistrer();
			await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
			expect(updateContactMock.mock.calls[1][0]).toBe(2);
			expect(updateContactMock.mock.calls[1][1]).toMatchObject({ version: 7 });
		});

		it(`la relecture de A arrive après la fermeture (${fermeture}) et l’ouverture de B : B intact (M8, M10)`, async () => {
			liste(A, B);
			mount();
			await ouvrirEdition(0);
			const relecture = differe<ContactResponse>();
			getContactMock.mockReturnValueOnce(relecture.promesse);
			updateContactMock.mockRejectedValueOnce(conflict409());
			await saisir('form-phone', '021 999 99 99');
			await enregistrer();
			await waitFor(() => expect(getContactMock).toHaveBeenCalledTimes(1));
			await fermerPuisOuvrirB(fermeture);
			await saisir('form-phone', '079 000 00 00');

			relecture.resoudre({ ...A, version: 9, email: 'autre@tilleuls.example' });
			await new Promise((r) => setTimeout(r, 80));

			expect(champ('form-name').value).toBe('Menuiserie Perrin');
			expect(champ('form-phone').value).toBe('079 000 00 00');
			expect(champ('form-email').value).toBe('');
			expect(tid('contact-conflict-notice')).toBeNull();
			updateContactMock.mockResolvedValueOnce({});
			await enregistrer();
			await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
			expect(updateContactMock.mock.calls[1][1]).toMatchObject({ version: 7 });
		});
	}

	it('formulaire simplement fermé : la réponse tardive n’ouvre rien et ne notifie rien (M8)', async () => {
		mount();
		await ouvrirEdition();
		const relecture = differe<ContactResponse>();
		getContactMock.mockReturnValueOnce(relecture.promesse);
		updateContactMock.mockRejectedValueOnce(conflict409());
		await saisir('form-phone', '021 999 99 99');
		await enregistrer();
		await waitFor(() => expect(getContactMock).toHaveBeenCalledTimes(1));
		const annuler = [...document.querySelectorAll('button')].find((b) => (b.textContent ?? '').trim() === 'Annuler');
		await fireEvent.click(annuler!);
		await waitFor(() => expect(formOuvert()).toBe(false));
		const avant = listCalls();

		relecture.resoudre({ ...A, version: 9, phone: '021 999 99 99' });
		await new Promise((r) => setTimeout(r, 80));
		expect(formOuvert()).toBe(false);
		expect(notifySuccessMock).not.toHaveBeenCalled();
		expect(listCalls()).toBe(avant);
	});
});

describe('AC9 — les autres refus gardent leur comportement', () => {
	it('IDE_ALREADY_EXISTS : formulaire ouvert, message, aucune relecture', async () => {
		mount();
		await ouvrirEdition();
		updateContactMock.mockRejectedValueOnce({ code: 'IDE_ALREADY_EXISTS', message: 'x', status: 409 });
		await enregistrer();
		await waitFor(() => expect(texte('contact-form-error')).toBe('Un contact avec ce numéro IDE existe déjà'));
		expect(getContactMock).not.toHaveBeenCalled();
		expect(formOuvert()).toBe(true);
	});

	it('CLIENT_NUMBER_ALREADY_EXISTS : formulaire ouvert, message, aucune relecture', async () => {
		mount();
		await ouvrirEdition();
		updateContactMock.mockRejectedValueOnce({ code: 'CLIENT_NUMBER_ALREADY_EXISTS', message: 'x', status: 409 });
		await enregistrer();
		await waitFor(() =>
			expect(texte('contact-form-error')).toBe('Un contact avec ce numéro de client existe déjà'),
		);
		expect(getContactMock).not.toHaveBeenCalled();
	});

	it('ILLEGAL_STATE_TRANSITION (contact archivé entre-temps) : formulaire ouvert avec le message du serveur', async () => {
		mount();
		await ouvrirEdition();
		updateContactMock.mockRejectedValueOnce({
			code: 'ILLEGAL_STATE_TRANSITION',
			message: 'Transition d’état interdite',
			status: 409,
		});
		await enregistrer();
		await waitFor(() => expect(texte('contact-form-error')).toBe('Transition d’état interdite'));
		expect(getContactMock).not.toHaveBeenCalled();
		expect(formOuvert()).toBe(true);
		expect(tid('contact-conflict-dialog')).toBeNull();
	});
});

describe('AC10 — l’archivage garde son dialogue de conflit', () => {
	it('un 409 ouvre le dialogue ; Recharger relit la liste (sonde positive du dialogue)', async () => {
		mount();
		await waitFor(() => expect(document.querySelectorAll('button[aria-label="Archiver"]').length).toBeGreaterThan(0));
		await fireEvent.click(document.querySelector('button[aria-label="Archiver"]')!);
		archiveContactMock.mockRejectedValueOnce(conflict409());
		const confirmer = [...document.querySelectorAll('button')].find((b) => (b.textContent ?? '').trim() === 'Archiver');
		await fireEvent.click(confirmer!);

		await waitFor(() => expect(tid('contact-conflict-dialog')).not.toBeNull());
		expect(getContactMock).not.toHaveBeenCalled();
		const avant = listCalls();
		const recharger = tid('contact-conflict-reload')!;
		expect(recharger.textContent?.trim()).toBe('Recharger');
		await fireEvent.click(recharger);
		await waitFor(() => expect(listCalls()).toBe(avant + 1));
		await waitFor(() => expect(tid('contact-conflict-dialog')).toBeNull());
	});
});

describe('AC11 — un second 409 se juge contre la copie relue', () => {
	it('les champs repris ne passent pas pour touchés, et l’avis repart de zéro à chaque envoi (M12)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValueOnce({ ...A, version: 4, email: 'un@tilleuls.example' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();
		await waitFor(() => expect(tid('contact-conflict-merged-email')).not.toBeNull());

		const relecture = differe<ContactResponse>();
		getContactMock.mockReturnValueOnce(relecture.promesse);
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();
		await waitFor(() => expect(getContactMock).toHaveBeenCalledTimes(2));
		// Pendant la relecture, l'avis du premier conflit a disparu.
		expect(tid('contact-conflict-merged-email')).toBeNull();
		expect(tid('contact-conflict-notice')).toBeNull();
		relecture.resoudre({ ...A, version: 5, email: 'deux@tilleuls.example' });

		await waitFor(() => expect(tid('contact-conflict-merged-email')).not.toBeNull());
		expect(texte('contact-conflict-merged-email')).toBe('Repris de l’enregistrement entre-temps : deux@tilleuls.example');
		expect(tid('contact-conflict-changed-email')).toBeNull();
		expect(champ('form-email').value).toBe('deux@tilleuls.example');
	});
});

describe('AC12 — les valeurs vides de la source ne font pas de faux conflit', () => {
	it('une personne : la raison sociale vide ne fait ni conflit ni reprise (M15)', async () => {
		liste(PERSONNE);
		mount();
		await ouvrirEdition();
		await saisir('form-firstname', 'Zoé-Anne');
		getContactMock.mockResolvedValue({ ...PERSONNE, version: 4 });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-notice')).not.toBeNull());
		expect(texte('contact-conflict-notice')).toBe('Conflit de version : le contact a été relu, enregistrez de nouveau.');
		for (const f of ['name', 'first-name', 'last-name', 'salutation']) {
			expect(tid(`contact-conflict-changed-${f}`)).toBeNull();
			expect(tid(`contact-conflict-merged-${f}`)).toBeNull();
		}
	});

	it('une entreprise : prénom, nom et civilité vides ne font ni conflit ni reprise (M15)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4 });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(tid('contact-conflict-notice')).not.toBeNull());
		expect(texte('contact-conflict-notice')).toBe('Conflit de version : le contact a été relu, enregistrez de nouveau.');
		for (const f of ['name', 'first-name', 'last-name', 'salutation', 'country']) {
			expect(tid(`contact-conflict-changed-${f}`)).toBeNull();
			expect(tid(`contact-conflict-merged-${f}`)).toBeNull();
		}
	});
});

describe('AC12 (suite) — « déjà enregistrées » ne se perd pas sur les valeurs vides de la source', () => {
	it('une personne dont la saisie est déjà enregistrée : le formulaire se ferme (M15)', async () => {
		liste(PERSONNE);
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...PERSONNE, version: 4, phone: '021 999 99 99' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(formOuvert()).toBe(false));
		expect(notifySuccessMock).toHaveBeenCalledWith('Ces valeurs étaient déjà enregistrées.');
	});

	it('une entreprise dont la saisie est déjà enregistrée : le formulaire se ferme (M15)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4, phone: '021 999 99 99' });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();

		await waitFor(() => expect(formOuvert()).toBe(false));
		expect(notifySuccessMock).toHaveBeenCalledWith('Ces valeurs étaient déjà enregistrées.');
	});
});

describe('AC8 (suite) — le même contact rouvert : la réponse de l’ancien formulaire ne compte pas', () => {
	it('fermer A puis le rouvrir : la relecture tardive du premier formulaire ne touche pas le second (M-seq)', async () => {
		mount();
		await ouvrirEdition();
		const relecture = differe<ContactResponse>();
		getContactMock.mockReturnValueOnce(relecture.promesse);
		updateContactMock.mockRejectedValueOnce(conflict409());
		await saisir('form-phone', '021 999 99 99');
		await enregistrer();
		await waitFor(() => expect(getContactMock).toHaveBeenCalledTimes(1));
		const annuler = [...document.querySelectorAll('button')].find((b) => (b.textContent ?? '').trim() === 'Annuler');
		await fireEvent.click(annuler!);
		await waitFor(() => expect(formOuvert()).toBe(false));
		await ouvrirEdition();
		await saisir('form-phone', '079 000 00 00');

		relecture.resoudre({ ...A, version: 9, email: 'autre@tilleuls.example' });
		await new Promise((r) => setTimeout(r, 80));

		expect(champ('form-email').value).toBe('contact@tilleuls.example');
		expect(champ('form-phone').value).toBe('079 000 00 00');
		expect(tid('contact-conflict-notice')).toBeNull();
		updateContactMock.mockResolvedValueOnce({});
		await enregistrer();
		await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
		expect(updateContactMock.mock.calls[1][1]).toMatchObject({ version: 3 });
	});
});

describe('AC8 (suite) — la version relue ne s’écrit jamais dans la ligne de la liste', () => {
	it('liste illisible après un conflit : l\'avis remplace le tableau (aucune ligne à rouvrir), Réessayer relit la liste, la ligne rouverte repart à la version de la liste (105-2 ; M10 de la 99-1 devenue équivalente)', async () => {
		mount();
		await ouvrirEdition();
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4, email: 'nouveau@tilleuls.example' });
		updateContactMock.mockRejectedValue(conflict409());
		// La liste ne se relit plus (réseau) : la ligne garde ses valeurs et sa version d'origine.
		listContactsMock.mockRejectedValue({ code: 'X', message: 'liste illisible', status: 500 });
		await enregistrer();
		await waitFor(() => expect(tid('contact-conflict-merged-email')).not.toBeNull());
		// 105-2 (#2122) : une liste illisible montre l'avis à la place du tableau (plus de toast).
		await waitFor(() => expect(tid('contact-list-load-error')).not.toBeNull());
		expect(notifyErrorMock).not.toHaveBeenCalledWith('liste illisible');
		const annuler = [...document.querySelectorAll('button')].find((b) => (b.textContent ?? '').trim() === 'Annuler');
		await fireEvent.click(annuler!);
		await waitFor(() => expect(formOuvert()).toBe(false));
		// La ligne ne se rouvre pas sur une liste illisible : plus de bouton « Modifier » sous l'avis.
		expect(document.querySelectorAll('button[aria-label="Modifier"]').length).toBe(0);
		// Réessayer relit la liste : la ligne revient avec la version de la LISTE.
		liste(A);
		await fireEvent.click(tid('contact-list-retry')!);
		await ouvrirEdition();
		expect(champ('form-email').value).toBe('contact@tilleuls.example');
		await saisir('form-phone', '021 888 88 88');
		await enregistrer();
		await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
		// Version de la ligne (3) : le serveur répond de nouveau par un conflit, aucun écrasement sans 409.
		expect(updateContactMock.mock.calls[1][1]).toMatchObject({ version: 3 });
	});
});

describe('Envoi périmé — le succès ou le refus d’un envoi du formulaire fermé ne touche pas le formulaire ouvert (L3)', () => {
	async function fermerPuisOuvrirB() {
		const annuler = [...document.querySelectorAll('button')].find((b) => (b.textContent ?? '').trim() === 'Annuler');
		await fireEvent.click(annuler!);
		await waitFor(() => expect(formOuvert()).toBe(false));
		await ouvrirEdition(1);
		await waitFor(() => expect(champ('form-name').value).toBe('Menuiserie Perrin'));
		await saisir('form-phone', '079 000 00 00');
	}

	it('le succès de A arrive après l’ouverture de B : B reste ouvert, la liste est relue, A est annoncé modifié (M-L3a)', async () => {
		liste(A, B);
		mount();
		await ouvrirEdition(0);
		const envoi = differe<unknown>();
		updateContactMock.mockReturnValueOnce(envoi.promesse);
		await saisir('form-phone', '021 999 99 99');
		await enregistrer();
		await fermerPuisOuvrirB();
		const avant = listCalls();

		envoi.resoudre({});
		await waitFor(() => expect(notifySuccessMock).toHaveBeenCalledWith('Contact modifié'));
		await waitFor(() => expect(listCalls()).toBe(avant + 1));
		expect(formOuvert()).toBe(true);
		expect(champ('form-name').value).toBe('Menuiserie Perrin');
		expect(champ('form-phone').value).toBe('079 000 00 00');
		updateContactMock.mockResolvedValueOnce({});
		await enregistrer();
		await waitFor(() => expect(updateContactMock).toHaveBeenCalledTimes(2));
		expect(updateContactMock.mock.calls[1][0]).toBe(2);
	});

	it('un refus de A (IDE) arrive après l’ouverture de B : B n’affiche pas ce refus (M-L3b)', async () => {
		liste(A, B);
		mount();
		await ouvrirEdition(0);
		const envoi = differe<unknown>();
		updateContactMock.mockReturnValueOnce(envoi.promesse);
		await saisir('form-phone', '021 999 99 99');
		await enregistrer();
		await fermerPuisOuvrirB();

		envoi.rejeter({ code: 'IDE_ALREADY_EXISTS', message: 'x', status: 409 });
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalled());
		expect(tid('contact-form-error')).toBeNull();
		expect(formOuvert()).toBe(true);
	});

	it('un refus IDE de A arrive après l’ouverture de B : l’avertissement préventif de B reste affiché (M-L3b)', async () => {
		liste(A, B);
		mount();
		await ouvrirEdition(0);
		const envoi = differe<unknown>();
		updateContactMock.mockReturnValueOnce(envoi.promesse);
		await saisir('form-phone', '021 999 99 99');
		await enregistrer();
		await fermerPuisOuvrirB();
		// Un titulaire de l'IDE saisi dans B : la sonde préventive affiche son nom.
		listContactsMock.mockImplementation((q?: { search?: string }) =>
			Promise.resolve(
				q?.search
					? { items: [{ ...A, id: 7, name: 'Dubarde Vins SA', ideNumber: 'CHE123456788' }], total: 1, limit: 20, offset: 0 }
					: { items: [A, B], total: 2, limit: 20, offset: 0 }
			)
		);
		await saisir('form-ide', 'CHE-123.456.788');
		await waitFor(() => expect(tid('contact-duplicate-ide')?.textContent ?? '').toContain('Dubarde Vins SA'));

		envoi.rejeter({ code: 'IDE_ALREADY_EXISTS', message: 'x', status: 409 });
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalled());
		expect(tid('contact-duplicate-ide')?.textContent ?? '').toContain('Dubarde Vins SA');
	});

	it('B n’est pas grisé par l’envoi encore en vol de A (M-L3c)', async () => {
		liste(A, B);
		mount();
		await ouvrirEdition(0);
		updateContactMock.mockReturnValueOnce(differe<unknown>().promesse);
		await saisir('form-phone', '021 999 99 99');
		await enregistrer();
		await fermerPuisOuvrirB();
		expect(tid('contact-form-submit')!.hasAttribute('disabled')).toBe(false);
	});
});

describe('AC13 — l’avis de bloc est une région vive présente dès l’ouverture', () => {
	it('vide à l’ouverture, remplie au conflit', async () => {
		mount();
		await ouvrirEdition();
		const region = tid('contact-conflict-region')!;
		expect(region.getAttribute('role')).toBe('status');
		expect(region.getAttribute('aria-live')).toBe('polite');
		expect(region.textContent?.trim()).toBe('');

		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4 });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();
		await waitFor(() => expect(tid('contact-conflict-region')!.textContent?.trim()).not.toBe(''));
		expect(tid('contact-conflict-region')).toBe(region);
	});
});

describe('AC14 — la création n’est pas touchée', () => {
	it('une création réussie ne relit rien et ne montre aucun avis de conflit', async () => {
		mount();
		await waitFor(() => expect(tid('contact-new')).not.toBeNull());
		await fireEvent.click(tid('contact-new')!);
		await waitFor(() => champ('form-name'));
		await saisir('form-name', 'Atelier du Vallon Sàrl');
		createContactMock.mockResolvedValueOnce({});
		await enregistrer();
		await waitFor(() => expect(createContactMock).toHaveBeenCalledTimes(1));
		expect(createContactMock.mock.calls[0][0]).not.toHaveProperty('version');
		expect(getContactMock).not.toHaveBeenCalled();
		expect(tid('contact-conflict-notice')).toBeNull();
	});
});

describe('72-6a et conflit de version — une facture émise entre-temps grise la case « Client »', () => {
	/** Ouvre la fiche, modifie le téléphone, rencontre un conflit dont la relecture rend `relu`. */
	async function conflitVers(relu: Partial<ContactResponse>) {
		await saisir('form-phone', '021 999 99 99');
		getContactMock.mockResolvedValue({ ...A, version: 4, ...relu });
		updateContactMock.mockRejectedValueOnce(conflict409());
		await enregistrer();
		await waitFor(() => expect(tid('contact-conflict-notice')).not.toBeNull());
	}

	it('pas encore client : la validation a coché la case → case cochée et grisée, phrase, saisie gardée', async () => {
		liste({ ...A, isClient: false, clientInvoiceCount: 0 });
		mount();
		await ouvrirEdition();
		await conflitVers({ isClient: true, clientInvoiceCount: 1 });
		await waitFor(() => expect(caseA('Client').disabled).toBe(true));
		expect(caseA('Client').checked).toBe(true);
		expect(texte('contact-form-is-client-locked-hint')).toContain('1 facture émise');
		expect(champ('form-phone').value).toBe('021 999 99 99');
	});

	it('déjà client et case décochée dans la saisie : recochée et grisée, jamais grisée vide', async () => {
		liste({ ...A, clientInvoiceCount: 0 });
		mount();
		await ouvrirEdition();
		await fireEvent.click(caseA('Client'));
		await conflitVers({ clientInvoiceCount: 2 });
		await waitFor(() => expect(caseA('Client').disabled).toBe(true));
		expect(caseA('Client').checked).toBe(true);
	});

	it('toujours sans facture : la case reste active et garde la saisie', async () => {
		liste({ ...A, clientInvoiceCount: 0 });
		mount();
		await ouvrirEdition();
		await fireEvent.click(caseA('Client'));
		await conflitVers({ clientInvoiceCount: 0 });
		expect(caseA('Client').disabled).toBe(false);
		expect(caseA('Client').checked).toBe(false);
	});
});
