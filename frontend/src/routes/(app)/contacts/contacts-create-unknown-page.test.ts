// Story 118-3 (#1358) — la réponse d'une création de contact se perd : la page garde la saisie,
// avertit, et montre le contact du même nom s'il est enregistré. Elle n'empêche pas de recréer.
//
// Chaque test nomme la mutation de la fiche qu'il attrape. Le mock d'`i18nMsg` rend le texte de
// repli, arguments interpolés. Données inventées.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';
import type { ContactResponse, ListContactsQuery } from '$lib/features/contacts/contacts.types';

vi.mock('$app/environment', () => ({ browser: true }));
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: { currentUser: { role: 'Comptable', username: 'c', userId: '1' } },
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
const createContactMock = vi.hoisted(() => vi.fn());
const updateContactMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: (q?: unknown) => listContactsMock(q),
	getContact: vi.fn(),
	createContact: (p: unknown) => createContactMock(p),
	updateContact: (id: number, p: unknown) => updateContactMock(id, p),
	archiveContact: vi.fn(),
}));

import Page from './+page.svelte';

const NOM = 'Atelier du Vallon Sàrl';
const NON_TROUVE =
	'Kesh n’a pas confirmé la création : ce contact a peut-être été créé. Attendez une minute, puis cliquez sur « Relire » avant de le créer de nouveau.';
const trouve = (nom: string, date: string) =>
	`Kesh n’a pas confirmé la création. Un contact « ${nom} » est enregistré (créé le ${date}) : vérifiez s’il s’agit du vôtre avant d’en créer un autre.`;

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
		version: 1,
		createdAt: '2026-12-26T13:05:00',
		updatedAt: '2026-12-26T13:05:00',
		...partial,
	};
}

/** Ce que rend la lecture des derniers contacts créés ; la liste et les sondes ont leur réponse. */
let recents: () => Promise<ContactResponse[]>;
let carnet: ContactResponse[];
/** Ce que rendent les sondes de doublon (nom, IDE), selon le texte cherché. */
let sondes: (search: string) => Promise<ContactResponse[]>;
const parCreation = (q: unknown) => (q as ListContactsQuery | undefined)?.sortBy === 'CreatedAt';
const parSonde = (q: unknown) => !!(q as ListContactsQuery | undefined)?.search;
const lectures = () => listContactsMock.mock.calls.filter(([q]) => parCreation(q)).length;
const listes = () => listContactsMock.mock.calls.filter(([q]) => !parCreation(q) && !parSonde(q)).length;

const tid = (id: string) => document.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const avis = () => tid('contact-create-unknown');
const texteAvis = () => avis()?.querySelector('p')?.textContent?.trim() ?? null;
const champ = (id: string) => document.querySelector<HTMLInputElement>(`#${id}`)!;
const saisir = (id: string, value: string) => fireEvent.input(champ(id), { target: { value } });
const bouton = () => tid('contact-form-submit') as HTMLButtonElement;
const envoyer = () => fireEvent.click(bouton());

async function ouvrir(nom = NOM) {
	const r = render(Page);
	await waitFor(() => expect(tid('contact-new')).not.toBeNull());
	await fireEvent.click(tid('contact-new')!);
	await waitFor(() => expect(champ('form-name')).not.toBeNull());
	await saisir('form-name', nom);
	return r;
}

const perdu = { code: 'NETWORK_ERROR', status: 0, message: 'Connexion coupée' };
const CAS: [string, unknown][] = [
	['TIMEOUT', { code: 'TIMEOUT', status: 0, message: 'Délai dépassé' }],
	['NETWORK_ERROR', perdu],
	['502', { code: 'UNKNOWN', status: 502, message: 'Bad gateway' }],
	['504', { code: 'UNKNOWN', status: 504, message: 'Gateway timeout' }],
	['500', { code: 'INTERNAL_ERROR', status: 500, message: 'Erreur interne' }],
	['une exception ordinaire', new TypeError('inattendu')],
];

beforeEach(() => {
	vi.clearAllMocks();
	createContactMock.mockReset();
	updateContactMock.mockReset();
	recents = async () => [];
	carnet = [];
	sondes = async () => [];
	listContactsMock.mockReset();
	listContactsMock.mockImplementation(async (q?: unknown) => {
		const items = parCreation(q) ? await recents() : parSonde(q) ? await sondes((q as ListContactsQuery).search!) : carnet;
		return { items, total: items.length, offset: 0, limit: 20 };
	});
	vi.spyOn(console, 'error').mockImplementation(() => {});
});
afterEach(() => {
	cleanup();
	vi.restoreAllMocks();
});

describe('AC1 — issue inconnue d’une création', () => {
	// M1 (branche retirée) ; M2 (`isUnknownOutcome` : 500 et l'exception rougissent).
	for (const [cas, erreur] of CAS) {
		it(`${cas} : l’avis paraît, le formulaire reste`, async () => {
			await ouvrir();
			await saisir('form-email', 'bureau@vallon.example');
			const avant = listes();
			createContactMock.mockRejectedValueOnce(erreur);
			await envoyer();
			await waitFor(() => expect(texteAvis()).toBe(NON_TROUVE));
			expect(champ('form-name').value).toBe(NOM);
			expect(champ('form-email').value).toBe('bureau@vallon.example');
			expect(createContactMock).toHaveBeenCalledTimes(1);
			await waitFor(() => expect(lectures()).toBe(1));
			expect(listes()).toBe(avant + 1);
			expect(tid('contact-form-error')).toBeNull();
			expect(notifyErrorMock).not.toHaveBeenCalled();
		});
	}
});

describe('AC3 — le contact est retrouvé', () => {
	// M17 (date retirée) ; M18 (date lue en UTC : 30.06.2025 23:30).
	it('un homonyme ancien : l’avis porte sa date de création', async () => {
		recents = async () => [c({ id: 4, name: NOM, createdAt: '2025-06-30T23:30:00' })];
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(texteAvis()).toBe(trouve(NOM, '01.07.2025 01:30')));
	});

	// M9 (nom lu dans le champ au retour).
	it('nom modifié après l’envoi : c’est le nom envoyé qui est cherché', async () => {
		recents = async () => [c({ id: 4, name: NOM })];
		await ouvrir();
		let refuser: (e: unknown) => void = () => {};
		createContactMock.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
		await envoyer();
		await saisir('form-name', 'Tout autre nom');
		refuser(perdu);
		await waitFor(() => expect(texteAvis()).toBe(trouve(NOM, '26.12.2026 14:05')));
		expect(champ('form-name').value).toBe('Tout autre nom');
	});

	// M16, sur la page : le champ « raison sociale » est vide pour une personne.
	it('une personne se retrouve par son prénom et son nom', async () => {
		recents = async () => [
			c({ id: 5, name: 'Zoé Blanc', contactType: 'Personne', firstName: 'Zoé', lastName: 'Blanc' }),
		];
		await ouvrir('');
		await fireEvent.change(champ('form-type'), { target: { value: 'Personne' } });
		await waitFor(() => expect(champ('form-firstname')).not.toBeNull());
		await saisir('form-firstname', ' Zoé ');
		await saisir('form-lastname', 'Blanc');
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(texteAvis()).toBe(trouve('Zoé Blanc', '26.12.2026 14:05')));
	});
});

describe('AC5 — Relire', () => {
	const relire = () => fireEvent.click(tid('contact-create-unknown-reread')!);
	const relirePret = () =>
		waitFor(() => expect((tid('contact-create-unknown-reread') as HTMLButtonElement).disabled).toBe(false));

	// M11 (échec silencieux).
	it('Relire : apparition, puis échec annoncé', async () => {
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(texteAvis()).toBe(NON_TROUVE));
		await relirePret();
		const avant = listes();
		recents = async () => [c({ id: 4, name: NOM })];
		await relire();
		await waitFor(() => expect(texteAvis()).toBe(trouve(NOM, '26.12.2026 14:05')));
		expect(listes(), 'la liste se relit aussi').toBe(avant + 1);
		await relirePret();
		expect(notifyErrorMock).not.toHaveBeenCalled();
		recents = async () => {
			throw { code: 'NETWORK_ERROR', status: 0, message: 'Serveur injoignable' };
		};
		await relire();
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith('Serveur injoignable'));
		expect(texteAvis()).toBe(trouve(NOM, '26.12.2026 14:05'));
	});

	it('la première relecture échoue en silence, l’avis invite à Relire', async () => {
		recents = async () => {
			throw perdu;
		};
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(lectures()).toBe(1));
		await relirePret();
		expect(texteAvis()).toBe(NON_TROUVE);
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});

	// M21 (*Relire* absent de l'état « trouvé »).
	it('Relire, d’un homonyme ancien au contact neuf', async () => {
		const ancien = c({ id: 1, name: NOM, createdAt: '2025-06-30T10:00:00' });
		recents = async () => [ancien];
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(texteAvis()).toBe(trouve(NOM, '30.06.2025 12:00')));
		await relirePret();
		recents = async () => [c({ id: 2, name: NOM }), ancien];
		await relire();
		await waitFor(() => expect(texteAvis()).toBe(trouve(NOM, '26.12.2026 14:05')));
	});

	it('Relire échoue après la fermeture du formulaire : aucun message', async () => {
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(avis()).not.toBeNull());
		await relirePret();
		let echouer: (e: unknown) => void = () => {};
		recents = () => new Promise((_, rej) => (echouer = rej));
		await relire();
		await fireEvent.click(tid('contact-form-cancel')!);
		await waitFor(() => expect(tid('contact-form-submit')).toBeNull());
		echouer(perdu);
		await new Promise((r) => setTimeout(r, 0));
		expect(notifyErrorMock).not.toHaveBeenCalled();
	});
});

describe('AC6 — jamais bloquer', () => {
	// M12 (avis non effacé) ; M13 (bouton grisé sous l'avis).
	it('Créer reste actif, la réussite efface l’avis', async () => {
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(avis()).not.toBeNull());
		expect(bouton().disabled).toBe(false);
		createContactMock.mockResolvedValueOnce(c({ id: 9, name: NOM }));
		await envoyer();
		await waitFor(() => expect(notifySuccessMock).toHaveBeenCalledWith('Contact créé'));
		expect(createContactMock).toHaveBeenCalledTimes(2);
		await waitFor(() => expect(tid('contact-form-submit')).toBeNull());
		await fireEvent.click(tid('contact-new')!);
		await waitFor(() => expect(bouton()).not.toBeNull());
		expect(avis()).toBeNull();
	});

	it('l’avis n’attend pas la relecture, et Créer redevient actif aussitôt', async () => {
		recents = () => new Promise(() => {});
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(texteAvis()).toBe(NON_TROUVE));
		await waitFor(() => expect(bouton().disabled).toBe(false));
	});
});

describe('AC7 — refus certain', () => {
	// M14 (toute erreur traitée en issue inconnue).
	for (const [code, status] of [
		['VALIDATION_ERROR', 400],
		['IDE_ALREADY_EXISTS', 409],
		['CLIENT_NUMBER_ALREADY_EXISTS', 409],
		['FORBIDDEN', 403],
	] as const) {
		it(`refus certain : aucun avis (${status} ${code})`, async () => {
			await ouvrir();
			const avant = listes();
			createContactMock.mockRejectedValueOnce({ code, status, message: 'Refus du serveur' });
			await envoyer();
			await waitFor(() => expect(tid('contact-form-error')).not.toBeNull());
			expect(notifyErrorMock).toHaveBeenCalledTimes(1);
			expect(avis()).toBeNull();
			expect(lectures()).toBe(0);
			expect(listes()).toBe(avant);
		});
	}

	it('un refus certain n’efface pas l’avis d’un envoi précédent (D7)', async () => {
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(avis()).not.toBeNull());
		createContactMock.mockRejectedValueOnce({ code: 'IDE_ALREADY_EXISTS', status: 409, message: 'pris' });
		await envoyer();
		await waitFor(() => expect(tid('contact-form-error')).not.toBeNull());
		expect(avis()).not.toBeNull();
	});
});

describe('AC8 — la modification n’est pas concernée', () => {
	it('une réponse perdue à la modification garde le message d’aujourd’hui, sans avis', async () => {
		const existant = c({ id: 1, name: 'Boulangerie des Tilleuls' });
		listContactsMock.mockResolvedValue({ items: [existant], total: 1, offset: 0, limit: 20 });
		render(Page);
		await waitFor(() => expect(document.querySelector('button[aria-label="Modifier"]')).not.toBeNull());
		await fireEvent.click(document.querySelector('button[aria-label="Modifier"]')!);
		await waitFor(() => expect(champ('form-name')).not.toBeNull());
		updateContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(tid('contact-form-error')?.textContent).toBe('Connexion coupée'));
		expect(avis()).toBeNull();
		expect(lectures()).toBe(0);
	});
});

// Revue P1, M1 et L3 : « Nouveau contact » et les crayons restent cliquables formulaire ouvert.
describe('l’avis et l’envoi appartiennent à leur formulaire', () => {
	const AUTRE = 'Boulangerie des Tilleuls';
	const AILLEURS = `Kesh n’a pas confirmé la création de « ${NOM} » : ce contact a peut-être été créé. Attendez une minute, puis vérifiez dans le carnet d’adresses avant de le créer de nouveau.`;
	const crayon = () => fireEvent.click(document.querySelector('button[aria-label="Modifier"]')!);
	const surAutre = () => waitFor(() => expect(champ('form-name').value).toBe(AUTRE));

	beforeEach(() => {
		carnet = [c({ id: 7, name: AUTRE })];
	});

	async function avecAvis() {
		await ouvrir();
		createContactMock.mockRejectedValueOnce(perdu);
		await envoyer();
		await waitFor(() => expect(avis()).not.toBeNull());
		await waitFor(() => expect(document.querySelector('button[aria-label="Modifier"]')).not.toBeNull());
	}

	/** Une création de `NOM` en vol, puis le formulaire d'un autre contact, déjà retouché. */
	async function creationEnVolPuisCrayon() {
		await ouvrir();
		let refuser: (e: unknown) => void = () => {};
		let reussir: (v: unknown) => void = () => {};
		createContactMock.mockReturnValueOnce(
			new Promise((res, rej) => {
				reussir = res;
				refuser = rej;
			}),
		);
		await envoyer();
		await crayon();
		await surAutre();
		expect(bouton().disabled, 'le formulaire ouvert depuis n’attend rien').toBe(false);
		await saisir('form-email', 'four@tilleuls.example');
		return { refuser, reussir };
	}

	it('crayon, avis affiché : le formulaire de l’autre contact n’en porte pas', async () => {
		await avecAvis();
		await crayon();
		await surAutre();
		expect(avis()).toBeNull();
	});

	it('« Nouveau contact », avis affiché : le formulaire vidé n’en porte pas', async () => {
		await avecAvis();
		await fireEvent.click(tid('contact-new')!);
		await waitFor(() => expect(champ('form-name').value).toBe(''));
		expect(avis()).toBeNull();
	});

	it('crayon pendant une création dont la réponse se perd : annoncée par son nom, sans avis', async () => {
		const { refuser } = await creationEnVolPuisCrayon();
		const avant = listes();
		refuser(perdu);
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith(AILLEURS));
		expect(notifyErrorMock).toHaveBeenCalledTimes(1);
		expect(listes(), 'la liste se relit, pour vérifier').toBe(avant + 1);
		expect(avis()).toBeNull();
		expect(lectures()).toBe(0);
		expect(champ('form-name').value).toBe(AUTRE);
		expect(champ('form-email').value).toBe('four@tilleuls.example');
	});

	it('crayon pendant une création qui réussit : l’autre formulaire garde sa saisie', async () => {
		const { reussir } = await creationEnVolPuisCrayon();
		reussir(c({ id: 9, name: NOM }));
		await waitFor(() => expect(notifySuccessMock).toHaveBeenCalledWith('Contact créé'));
		await new Promise((r) => setTimeout(r, 0));
		expect(champ('form-name')?.value).toBe(AUTRE);
		expect(champ('form-email').value).toBe('four@tilleuls.example');
	});

	it('crayon pendant une création refusée : le message du serveur, rien sur l’autre formulaire', async () => {
		const { refuser } = await creationEnVolPuisCrayon();
		refuser({ code: 'VALIDATION_ERROR', status: 400, message: 'Refus du serveur' });
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith('Refus du serveur'));
		expect(tid('contact-form-error')).toBeNull();
		expect(bouton().disabled).toBe(false);
	});

	// Revue P2, L1 : le jeton périmé ne doit pas rendre muet un refus.
	it('le même contact rouvert pendant l’envoi, puis un conflit de version : annoncé', async () => {
		render(Page);
		await waitFor(() => expect(document.querySelector('button[aria-label="Modifier"]')).not.toBeNull());
		await crayon();
		await surAutre();
		let refuser: (e: unknown) => void = () => {};
		updateContactMock.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
		await envoyer();
		await crayon();
		await saisir('form-email', 'four@tilleuls.example');
		refuser({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'Conflit de version' });
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith('Conflit de version'));
		expect(notifyErrorMock).toHaveBeenCalledTimes(1);
		expect(champ('form-email').value, 'le formulaire rouvert n’est pas touché').toBe('four@tilleuls.example');
		expect(tid('contact-form-error')).toBeNull();
	});

	// Revue P2, L3 : les avertissements de doublon.
	describe('les sondes de doublon', () => {
		const IDE = 'CHE109322551';
		const proche = c({ id: 21, name: 'Atelier du Vallon SA' });
		const porteur = c({ id: 22, name: 'Porteur Exemple SA', ideNumber: IDE });
		const textes = () => [tid('contact-duplicate-nearby')?.textContent?.trim(), tid('contact-duplicate-ide')?.textContent?.trim()];
		const recherches = () => listContactsMock.mock.calls.filter(([q]) => parSonde(q)).length;

		it('crayon : les avertissements de nom et d’IDE ne suivent pas ; ceux de l’autre fiche paraissent', async () => {
			sondes = async (s) => (s === IDE ? [porteur] : [proche]);
			await ouvrir();
			await saisir('form-ide', 'CHE-109.322.551');
			await waitFor(() => expect(textes()[0]).toContain('Atelier du Vallon SA'), { timeout: 2000 });
			await waitFor(() => expect(textes()[1]).toContain('Porteur Exemple SA'), { timeout: 2000 });
			await crayon();
			await surAutre();
			await waitFor(() => expect(textes()).toEqual(['', '']));
			sondes = async () => [c({ id: 23, name: 'Boulangerie des Tilleuls Sàrl' })];
			await saisir('form-name', 'Boulangerie des Tilleuls SA');
			await waitFor(() => expect(textes()[0]).toContain('Boulangerie des Tilleuls Sàrl'), { timeout: 2000 });
		});

		it('une sonde en vol ne se pose pas sur l’autre fiche', async () => {
			const rendre: (() => void)[] = [];
			sondes = (s) => new Promise((r) => rendre.push(() => r(s === IDE ? [porteur] : [proche])));
			await ouvrir();
			await saisir('form-ide', 'CHE-109.322.551');
			await waitFor(() => expect(rendre).toHaveLength(2), { timeout: 2000 });
			await crayon();
			await surAutre();
			rendre.forEach((f) => f());
			await new Promise((r) => setTimeout(r, 20));
			expect(textes()).toEqual(['', '']);
		});

		it('une sonde armée ne part pas après le changement de fiche', async () => {
			await ouvrir();
			await saisir('form-ide', 'CHE-109.322.551');
			await crayon();
			await surAutre();
			await new Promise((r) => setTimeout(r, 450));
			expect(recherches()).toBe(0);
		});
	});

	it('page quittée pendant la création : la réponse perdue s’annonce', async () => {
		const { unmount } = await ouvrir();
		let refuser: (e: unknown) => void = () => {};
		createContactMock.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
		await envoyer();
		unmount();
		refuser(perdu);
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith(AILLEURS));
		expect(lectures()).toBe(0);
	});
});

describe('AC9 — double envoi', () => {
	// M15 (garde de `submitForm` retirée).
	it('deux envois dans le même instant : une seule requête', async () => {
		await ouvrir();
		createContactMock.mockReturnValue(new Promise(() => {}));
		const form = bouton().closest('form')!;
		form.requestSubmit();
		form.requestSubmit();
		await waitFor(() => expect(createContactMock).toHaveBeenCalled());
		expect(createContactMock).toHaveBeenCalledTimes(1);
	});
});
