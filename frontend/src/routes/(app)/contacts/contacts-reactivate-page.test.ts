/**
 * Réactiver un contact archivé (#2304) : le bouton *Réactiver* de la liste, son envoi unique, son
 * message, la relecture, le focus, le conflit de version, le refus, et l'avertissement IDE d'un
 * formulaire ouvert au-dessus de la liste.
 *
 * ⚠️ Chaque test nomme la mutation qu'il attrape. `i18nMsg` rend le repli de la page, arguments
 * interpolés ; les catalogues sont tenus par `kesh-i18n`.
 * ⚠️ jsdom laisse le focus à un bouton désactivé, là où un navigateur peut le perdre, et y ignore
 * `blur` : le test du refus fait passer le focus par un champ, puis l'en retire. Sans cela, il
 * passerait à vide.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor, cleanup } from '@testing-library/svelte';
import type { ContactResponse } from '$lib/features/contacts/contacts.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/contacts') } }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } }
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH'
}));

const notifyErrorMock = vi.hoisted(() => vi.fn());
const notifySuccessMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: (m: string) => notifyErrorMock(m),
	notifySuccess: (m: string) => notifySuccessMock(m)
}));

const listContactsMock = vi.hoisted(() => vi.fn());
const reactivateContactMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: (q?: unknown) => listContactsMock(q),
	getContact: vi.fn(),
	createContact: vi.fn(),
	updateContact: vi.fn(),
	archiveContact: vi.fn(),
	reactivateContact: (id: number, p: unknown) => reactivateContactMock(id, p)
}));

import Page from './+page.svelte';

const IDE = 'CHE109322551';

function c(id: number, name: string, partiel: Partial<ContactResponse> = {}): ContactResponse {
	return {
		id,
		name,
		companyId: 1,
		contactType: 'Entreprise',
		isClient: true,
		isSupplier: false,
		ideNumber: null,
		salutation: 'Neutre',
		active: true,
		version: 1,
		...partiel
	} as unknown as ContactResponse;
}

const ACTIF = c(1, 'Actif Exemple');
const ARCHIVE = c(2, 'Archivé Exemple', { active: false, version: 4, ideNumber: IDE });
const AUTRE = c(3, 'Autre Archivé', { active: false, version: 2 });
const REACTIVE = { ...ARCHIVE, active: true, version: 5 };

/** Ce que rend le serveur : la liste de l'écran, et la réponse aux sondes (qui portent `search`). */
let base: ContactResponse[];
/** Retient la prochaine lecture de la liste jusqu'à `liberer()`. */
let retenue: Promise<void> | null;

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const bouton = (id: string, contact: number) =>
	document.querySelector<HTMLButtonElement>(`[data-testid="${id}"][data-contact-id="${contact}"]`);
const reactiver = (contact: number) => {
	const b = bouton('contact-reactivate', contact);
	if (!b) throw new Error(`Réactiver du contact ${contact} introuvable`);
	return b;
};
const champ = (id: string) => document.querySelector<HTMLInputElement>(`#${id}`)!;
const avisIde = () => tid('contact-duplicate-ide')?.textContent?.trim() ?? '';
const settle = () => new Promise((r) => setTimeout(r, 30));
const lectures = () =>
	listContactsMock.mock.calls.filter(([q]) => !(q as { search?: string })?.search).length;

function differe<T>() {
	let resoudre!: (v: T) => void;
	let rejeter!: (e: unknown) => void;
	const promesse = new Promise<T>((ok, ko) => {
		resoudre = ok;
		rejeter = ko;
	});
	return { promesse, resoudre, rejeter };
}

async function ouvrir(items: ContactResponse[]) {
	base = items;
	render(Page);
	await waitFor(() => expect(document.body.textContent).toContain(items[0].name));
	await settle();
}

/** Ouvre *Nouveau contact* et y saisit l'IDE du contact archivé ; attend l'avertissement. */
async function saisirIdeArchive() {
	await fireEvent.click(tid('contact-new')!);
	await waitFor(() => expect(champ('form-ide')).not.toBeNull());
	await fireEvent.input(champ('form-name'), { target: { value: 'Saisie en cours' } });
	await fireEvent.input(champ('form-ide'), { target: { value: 'CHE-109.322.551' } });
	await waitFor(() => expect(avisIde()).toContain('archivé'), { timeout: 2000 });
	expect(avisIde()).toContain('Réactivez');
}

beforeEach(() => {
	vi.clearAllMocks();
	retenue = null;
	listContactsMock.mockImplementation(async (q?: { search?: string }) => {
		if (!q?.search && retenue) await retenue;
		const items = q?.search ? base.filter((x) => x.ideNumber === q.search) : base;
		return { items, total: items.length, limit: 20, offset: 0 };
	});
	reactivateContactMock.mockImplementation(async () => {
		base = base.map((x) => (x.id === ARCHIVE.id ? REACTIVE : x));
		return REACTIVE;
	});
});
afterEach(() => cleanup());

describe('le bouton', () => {
	it('un archivé porte *Réactiver*, nommé, et rien d’autre ; un actif ne le porte pas', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		const b = reactiver(2);
		expect(b.textContent?.trim()).toBe('Réactiver');
		expect(b.getAttribute('aria-label')).toBe('Réactiver Archivé Exemple');
		expect(document.querySelectorAll('[data-testid="contact-reactivate"]')).toHaveLength(1);
		expect(bouton('contact-edit', 2)).toBeNull();
		expect(bouton('contact-edit', 1)).not.toBeNull();
	});

	it('un double clic n’envoie qu’une requête, et tous les *Réactiver* sont inactifs pendant l’envoi', async () => {
		await ouvrir([ARCHIVE, AUTRE]);
		const envoi = differe<ContactResponse>();
		reactivateContactMock.mockReturnValue(envoi.promesse);
		reactiver(2).click();
		reactiver(2).click();
		await settle();
		expect(reactiver(2).disabled).toBe(true);
		expect(reactiver(3).disabled).toBe(true);
		expect(reactivateContactMock).toHaveBeenCalledTimes(1);
		expect(reactivateContactMock).toHaveBeenCalledWith(2, { version: 4 });
		expect(tid('contact-conflict-dialog')).toBeNull();
		envoi.resoudre(REACTIVE);
		await waitFor(() => expect(reactiver(3).disabled).toBe(false));
	});
});

describe('la réussite', () => {
	it('message qui nomme le contact, liste relue, focus sur *Modifier* de la même ligne', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		const avant = lectures();
		reactiver(2).focus();
		await fireEvent.click(reactiver(2));
		await waitFor(() => expect(bouton('contact-edit', 2)).not.toBeNull());
		expect(notifySuccessMock).toHaveBeenCalledExactlyOnceWith('Contact « Archivé Exemple » réactivé');
		expect(lectures()).toBe(avant + 1);
		await waitFor(() => expect(document.activeElement).toBe(bouton('contact-edit', 2)));
		expect(bouton('contact-reactivate', 2)).toBeNull();
	});

	it('la ligne n’est plus affichée : focus sur *Nouveau contact*', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		reactivateContactMock.mockImplementation(async () => {
			base = [ACTIF];
			return REACTIVE;
		});
		reactiver(2).focus();
		await fireEvent.click(reactiver(2));
		await waitFor(() => expect(notifySuccessMock).toHaveBeenCalled());
		await waitFor(() => expect(document.activeElement).toBe(tid('contact-new')));
	});

	it('l’utilisateur est revenu dans un champ avant la fin de la relecture : le focus y reste', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		await fireEvent.click(tid('contact-new')!);
		await waitFor(() => expect(champ('form-name')).not.toBeNull());
		const lecture = differe<void>();
		retenue = lecture.promesse;
		reactiver(2).focus();
		await fireEvent.click(reactiver(2));
		await waitFor(() => expect(notifySuccessMock).toHaveBeenCalled());
		champ('form-name').focus();
		lecture.resoudre();
		await waitFor(() => expect(bouton('contact-edit', 2)).not.toBeNull());
		await settle();
		expect(document.activeElement).toBe(champ('form-name'));
	});
});

describe('le refus et le conflit', () => {
	const refus = { code: 'CLIENT_NUMBER_ALREADY_EXISTS', message: 'Porteur Exemple a ce numéro', status: 409 };

	it('refus : message du serveur, liste gardée, focus rendu au bouton', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		const envoi = differe<ContactResponse>();
		reactivateContactMock.mockReturnValue(envoi.promesse);
		reactiver(2).focus();
		await fireEvent.click(reactiver(2));
		champ('filter-search').focus();
		champ('filter-search').blur();
		expect(document.activeElement).toBe(document.body);
		envoi.rejeter(refus);
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledExactlyOnceWith(refus.message));
		await waitFor(() => expect(document.activeElement).toBe(reactiver(2)));
		expect(reactiver(2).disabled).toBe(false);
		expect(bouton('contact-edit', 1)).not.toBeNull();
		expect(notifySuccessMock).not.toHaveBeenCalled();
	});

	it('refus pendant que l’utilisateur est dans un champ : le focus y reste', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		const envoi = differe<ContactResponse>();
		reactivateContactMock.mockReturnValue(envoi.promesse);
		await fireEvent.click(reactiver(2));
		champ('filter-search').focus();
		envoi.rejeter(refus);
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalled());
		await settle();
		expect(document.activeElement).toBe(champ('filter-search'));
	});

	it('version périmée : le dialogue de l’archivage, et *Recharger* relit la liste', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		reactivateContactMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'Conflit',
			status: 409
		});
		await fireEvent.click(reactiver(2));
		await waitFor(() => expect(tid('contact-conflict-dialog')).not.toBeNull());
		expect(notifyErrorMock).not.toHaveBeenCalled();
		base = [ACTIF, REACTIVE];
		const avant = lectures();
		await fireEvent.click(tid('contact-conflict-reload')!);
		await waitFor(() => expect(bouton('contact-edit', 2)).not.toBeNull());
		expect(lectures()).toBe(avant + 1);
	});
});

describe('l’avertissement IDE d’un formulaire ouvert', () => {
	it('après la réactivation, l’avis ne dit plus « archivé » ; la saisie reste', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		await saisirIdeArchive();
		await fireEvent.click(reactiver(2));
		await waitFor(() =>
			expect(avisIde()).toBe('Ce numéro IDE est déjà porté par Archivé Exemple.')
		);
		expect(champ('form-name').value).toBe('Saisie en cours');
		expect(champ('form-ide').value).toBe('CHE-109.322.551');
	});

	it('de même après *Recharger*', async () => {
		await ouvrir([ACTIF, ARCHIVE]);
		await saisirIdeArchive();
		reactivateContactMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'Conflit',
			status: 409
		});
		await fireEvent.click(reactiver(2));
		await waitFor(() => expect(tid('contact-conflict-reload')).not.toBeNull());
		base = [ACTIF, REACTIVE];
		await fireEvent.click(tid('contact-conflict-reload')!);
		await waitFor(() =>
			expect(avisIde()).toBe('Ce numéro IDE est déjà porté par Archivé Exemple.')
		);
		expect(champ('form-name').value).toBe('Saisie en cours');
	});
});
