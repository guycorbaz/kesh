// Story v0174-correctifs-3 (#817, AC-3.15) — le panneau de création d'un fournisseur affiche
// tel quel le refus du serveur pour un pays inconnu (« XX ») : le chemin existait, ce test
// le fige. Données inventées.
//
// Story 118-3 (#1358) — en fin de fichier : la réponse d'une création se perd.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';
import type { ContactResponse, ListContactsQuery } from '$lib/features/contacts/contacts.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: (m: string) => notifyErrorMock(m) }));
const createContactMock = vi.hoisted(() => vi.fn());
const listContactsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/contacts/contacts.api', () => ({
	createContact: (p: unknown) => createContactMock(p),
	listContacts: (q: unknown) => listContactsMock(q),
}));

import SupplierCreatePanel from './SupplierCreatePanel.svelte';

beforeEach(() => {
	createContactMock.mockReset();
	listContactsMock.mockReset();
	listContactsMock.mockResolvedValue({ items: [], total: 0, offset: 0, limit: 20 });
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe('SupplierCreatePanel — refus du pays (#817)', () => {
	it('le message du serveur s’affiche tel quel', async () => {
		const refus =
			'adresse : le pays « XX » n’est pas un code ISO 3166-1 alpha-2 connu (ex. CH, FR, DE)';
		createContactMock.mockRejectedValue({ code: 'VALIDATION_ERROR', status: 400, message: refus });
		const { getByTestId } = render(SupplierCreatePanel, {
			initialName: 'Fournisseur XX',
			initialAddress: {
				street: 'Rue des Essais',
				building: '7',
				postalCode: '1200',
				city: 'Genève',
				country: 'XX',
			},
			onCreated: vi.fn(),
			onRetained: vi.fn(),
			onCancel: vi.fn(),
		});
		await fireEvent.click(getByTestId('supplier-new-create'));
		await waitFor(() => expect(getByTestId('supplier-new-error').textContent).toBe(refus));
		expect(createContactMock).toHaveBeenCalledWith(
			expect.objectContaining({ addressStructured: expect.objectContaining({ country: 'XX' }) }),
		);
	});
});

// Story 48-15 (#1332, AC6) — le pays d'un fournisseur neuf n'est plus coupé à deux
// caractères : « Suisse » part entier, le serveur le refuse en le disant, la saisie
// reste ; « CH » s'enregistre. NPA et localité renseignés : un bloc d'adresse vide
// est ignoré par le serveur, pays compris (#1342, hors périmètre).
describe('SupplierCreatePanel — le pays ne coupe pas un texte collé (#1332)', () => {
	const ADRESSE = { street: 'Rue des Essais', building: '7', postalCode: '1200', city: 'Genève' };

	function monter(onCreated = vi.fn()) {
		return render(SupplierCreatePanel, {
			initialName: 'Démo Fournisseur SA',
			initialAddress: { ...ADRESSE, country: '' },
			onCreated,
			onRetained: vi.fn(),
			onCancel: vi.fn(),
		});
	}

	// Rouge par M11 (`maxlength="2"` remis). Sonde positive d'abord : le champ est
	// trouvé (`getByTestId` lève sinon), puis l'attribut est absent.
	it('pays : aucun maxlength', () => {
		const champ = monter().getByTestId('supplier-new-country');
		expect(champ.tagName).toBe('INPUT');
		expect(champ.hasAttribute('maxlength')).toBe(false);
	});

	it('« Suisse » part entier, le refus du serveur s’affiche, la saisie reste ; « CH » s’enregistre', async () => {
		const refus = 'adresse : le pays doit être un code ISO à 2 lettres (ex. CH)';
		createContactMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', status: 400, message: refus });
		const onCreated = vi.fn();
		const { getByTestId } = monter(onCreated);
		const champ = getByTestId('supplier-new-country') as HTMLInputElement;
		await fireEvent.input(champ, { target: { value: 'Suisse' } });
		await fireEvent.click(getByTestId('supplier-new-create'));
		await waitFor(() => expect(getByTestId('supplier-new-error').textContent).toBe(refus));
		expect(createContactMock).toHaveBeenCalledWith(
			expect.objectContaining({ addressStructured: expect.objectContaining({ country: 'Suisse' }) }),
		);
		expect(champ.value).toBe('Suisse');
		expect(onCreated).not.toHaveBeenCalled();

		const cree = { id: 7, name: 'Démo Fournisseur SA' };
		createContactMock.mockResolvedValueOnce(cree);
		await fireEvent.input(champ, { target: { value: 'CH' } });
		await fireEvent.click(getByTestId('supplier-new-create'));
		await waitFor(() => expect(onCreated).toHaveBeenCalledWith(cree));
		expect(createContactMock).toHaveBeenLastCalledWith(
			expect.objectContaining({ addressStructured: expect.objectContaining({ country: 'CH' }) }),
		);
	});
});

// #2297 — le nom se limite à la saisie, avec le message de la page des contacts.
describe('SupplierCreatePanel — nom trop long (#2297)', () => {
	const monter = (initialName: string) =>
		render(SupplierCreatePanel, {
			initialName,
			initialAddress: null,
			onCreated: vi.fn(),
			onRetained: vi.fn(),
			onCancel: vi.fn(),
		});

	it('entreprise : message sous le champ, bouton inactif, texte entier ; raccourci, il part', async () => {
		const { getByTestId, queryByTestId } = monter('');
		const champ = getByTestId('supplier-new-name') as HTMLInputElement;
		await fireEvent.input(champ, { target: { value: 'x'.repeat(71) } });
		expect(getByTestId('supplier-new-name-too-long').textContent).toContain(
			'Le nom compte 71 caractères ; 70 au plus',
		);
		expect(champ.value).toBe('x'.repeat(71));
		expect(champ.getAttribute('aria-invalid')).toBe('true');
		expect(champ.getAttribute('aria-describedby')).toBe('supplier-new-name-error');
		const bouton = getByTestId('supplier-new-create') as HTMLButtonElement;
		expect(bouton.disabled).toBe(true);

		createContactMock.mockResolvedValueOnce({ id: 7, name: 'x' });
		await fireEvent.input(champ, { target: { value: 'x'.repeat(70) } });
		expect(queryByTestId('supplier-new-name-too-long')).toBeNull();
		await fireEvent.click(bouton);
		expect(createContactMock).toHaveBeenCalledTimes(1);
	});

	it('Entrée n’envoie rien tant que le nom est trop long', async () => {
		const { getByTestId } = monter('x'.repeat(71));
		await fireEvent.keyDown(getByTestId('supplier-new-name'), { key: 'Enter' });
		expect(createContactMock).not.toHaveBeenCalled();
	});

	it('personne : prénom et nom ensemble, un seul message', async () => {
		const { getByTestId, getByLabelText, getAllByTestId } = monter('');
		await fireEvent.change(getByTestId('supplier-new-type'), { target: { value: 'Personne' } });
		await fireEvent.input(getByLabelText('Prénom'), { target: { value: 'P'.repeat(40) } });
		await fireEvent.input(getByLabelText('Nom de famille'), { target: { value: 'N'.repeat(40) } });
		expect(getAllByTestId('supplier-new-name-too-long')).toHaveLength(1);
		expect(getByTestId('supplier-new-name-too-long').textContent).toContain(
			'Le prénom et le nom comptent ensemble 81 caractères',
		);
		expect((getByTestId('supplier-new-create') as HTMLButtonElement).disabled).toBe(true);
	});
});

// Story 118-3 (#1358) — la réponse d'une création se perd : le panneau avertit, montre le
// fournisseur du même nom s'il est enregistré, et propose de le retenir. Il ne bloque rien.
describe('SupplierCreatePanel — réponse perdue à la création (#1358)', () => {
	const NOM = 'Fournitures Exemple SA';
	const NON_TROUVE =
		'Kesh n’a pas confirmé la création : ce contact a peut-être été créé. Attendez une minute, puis cliquez sur « Relire » avant de le créer de nouveau.';
	const trouve = (date: string) =>
		`Kesh n’a pas confirmé la création. Un contact « ${NOM} » est enregistré (créé le ${date}) : vérifiez s’il s’agit du vôtre avant d’en créer un autre.`;
	const perdu = { code: 'NETWORK_ERROR', status: 0, message: 'Connexion coupée' };

	const c = (partial: Partial<ContactResponse>): ContactResponse =>
		({
			id: 1,
			name: NOM,
			contactType: 'Entreprise',
			firstName: null,
			lastName: null,
			isClient: false,
			isSupplier: true,
			createdAt: '2026-12-26T13:05:00',
			...partial,
		}) as unknown as ContactResponse;

	/** Le carnet : la lecture des derniers créés, filtre fournisseur compris ; rien aux sondes. */
	function servir(carnet: ContactResponse[]) {
		listContactsMock.mockImplementation(async (q: ListContactsQuery) => {
			const items =
				q.sortBy === 'CreatedAt'
					? carnet.filter((x) => q.isSupplier === undefined || x.isSupplier === q.isSupplier)
					: [];
			return { items, total: items.length, offset: 0, limit: 20 };
		});
	}
	const lectures = () =>
		listContactsMock.mock.calls.filter(([q]) => (q as ListContactsQuery).sortBy === 'CreatedAt').length;

	function monter() {
		const onCreated = vi.fn();
		const onRetained = vi.fn();
		const onCancel = vi.fn();
		const r = render(SupplierCreatePanel, {
			initialName: NOM,
			initialAddress: null,
			onCreated,
			onRetained,
			onCancel,
		});
		const bouton = (id: string) => r.getByTestId(id) as HTMLButtonElement;
		return {
			...r,
			onCreated,
			onRetained,
			onCancel,
			bouton,
			creer: () => fireEvent.click(bouton('supplier-new-create')),
			relire: async () => {
				await waitFor(() => expect(bouton('contact-create-unknown-reread').disabled).toBe(false));
				await fireEvent.click(bouton('contact-create-unknown-reread'));
			},
			texteAvis: () =>
				r.queryByTestId('contact-create-unknown')?.querySelector('p')?.textContent?.trim() ?? null,
		};
	}

	beforeEach(() => {
		vi.spyOn(console, 'error').mockImplementation(() => {});
	});
	afterEach(() => {
		vi.restoreAllMocks();
	});

	// M3 (branche retirée) ; M4 (contrôle de la réponse vide retiré) ; M2 (500, exception).
	const CAS: [string, () => Promise<unknown>][] = [
		['TIMEOUT', () => Promise.reject({ code: 'TIMEOUT', status: 0, message: 'Délai dépassé' })],
		['NETWORK_ERROR', () => Promise.reject(perdu)],
		['502', () => Promise.reject({ code: 'UNKNOWN', status: 502, message: 'Bad gateway' })],
		['504', () => Promise.reject({ code: 'UNKNOWN', status: 504, message: 'Gateway timeout' })],
		['500', () => Promise.reject({ code: 'INTERNAL_ERROR', status: 500, message: 'Erreur interne' })],
		['une exception ordinaire', () => Promise.reject(new TypeError('inattendu'))],
		['une réponse vide', () => Promise.resolve(undefined)],
	];
	for (const [cas, reponse] of CAS) {
		it(`${cas} : l’avis paraît, rien n’est sélectionné`, async () => {
			const p = monter();
			createContactMock.mockImplementationOnce(reponse);
			await p.creer();
			await waitFor(() => expect(p.texteAvis()).toBe(NON_TROUVE));
			expect(p.onCreated).not.toHaveBeenCalled();
			expect(p.onRetained).not.toHaveBeenCalled();
			expect(createContactMock).toHaveBeenCalledTimes(1);
			await waitFor(() => expect(lectures()).toBe(1));
			expect((p.getByTestId('supplier-new-name') as HTMLInputElement).value).toBe(NOM);
			expect(p.queryByTestId('supplier-new-error')).toBeNull();
			expect(p.queryByTestId('contact-create-unknown-retain')).toBeNull();
			expect(notifyErrorMock).not.toHaveBeenCalled();
		});
	}

	// M17, M18 : la date de création, à l'heure de Zurich.
	it('un homonyme ancien : l’avis porte sa date de création', async () => {
		servir([c({ createdAt: '2025-06-30T23:30:00' })]);
		const p = monter();
		createContactMock.mockRejectedValueOnce(perdu);
		await p.creer();
		await waitFor(() => expect(p.texteAvis()).toBe(trouve('01.07.2025 01:30')));
	});

	// M8, à l'écran : un client du même nom n'est pas le fournisseur envoyé.
	it('un contact du même nom qui n’est pas fournisseur ne compte pas', async () => {
		servir([c({ isClient: true, isSupplier: false })]);
		const p = monter();
		createContactMock.mockRejectedValueOnce(perdu);
		await p.creer();
		await waitFor(() => expect(p.bouton('contact-create-unknown-reread').disabled).toBe(false));
		expect(p.texteAvis()).toBe(NON_TROUVE);
	});

	// M9.
	it('nom modifié après l’envoi : c’est le nom envoyé qui est cherché', async () => {
		servir([c({})]);
		const p = monter();
		let refuser: (e: unknown) => void = () => {};
		createContactMock.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
		await p.creer();
		await fireEvent.input(p.getByTestId('supplier-new-name'), { target: { value: 'Tout autre nom' } });
		refuser(perdu);
		await waitFor(() => expect(p.texteAvis()).toBe(trouve('26.12.2026 14:05')));
	});

	// M10 (*Retenir* appelle `create()`).
	it('Retenir sélectionne sans créer', async () => {
		const fournisseur = c({ id: 42 });
		servir([fournisseur]);
		const p = monter();
		createContactMock.mockRejectedValueOnce(perdu);
		await p.creer();
		await waitFor(() => expect(p.queryByTestId('contact-create-unknown-retain')).not.toBeNull());
		await fireEvent.click(p.bouton('contact-create-unknown-retain'));
		expect(p.onRetained).toHaveBeenCalledTimes(1);
		expect(p.onRetained).toHaveBeenCalledWith(fournisseur);
		expect(p.onCreated).not.toHaveBeenCalled();
		expect(createContactMock).toHaveBeenCalledTimes(1);
	});

	// M11 (échec silencieux).
	it('Relire : apparition, puis échec annoncé', async () => {
		const p = monter();
		createContactMock.mockRejectedValueOnce(perdu);
		await p.creer();
		await waitFor(() => expect(p.texteAvis()).toBe(NON_TROUVE));
		servir([c({})]);
		await p.relire();
		await waitFor(() => expect(p.texteAvis()).toBe(trouve('26.12.2026 14:05')));
		expect(notifyErrorMock).not.toHaveBeenCalled();
		listContactsMock.mockRejectedValue({ code: 'NETWORK_ERROR', status: 0, message: 'Serveur injoignable' });
		await p.relire();
		await waitFor(() => expect(notifyErrorMock).toHaveBeenCalledWith('Serveur injoignable'));
		expect(p.texteAvis()).toBe(trouve('26.12.2026 14:05'));
	});

	// M21 (*Relire* absent de l'état « trouvé »).
	it('Relire, d’un homonyme ancien au contact neuf', async () => {
		const ancien = c({ id: 1, createdAt: '2025-06-30T10:00:00' });
		servir([ancien]);
		const p = monter();
		createContactMock.mockRejectedValueOnce(perdu);
		await p.creer();
		await waitFor(() => expect(p.texteAvis()).toBe(trouve('30.06.2025 12:00')));
		servir([c({ id: 2 }), ancien]);
		await p.relire();
		await waitFor(() => expect(p.texteAvis()).toBe(trouve('26.12.2026 14:05')));
	});

	// M12, M13.
	it('Créer reste actif, la réussite efface l’avis', async () => {
		const p = monter();
		createContactMock.mockRejectedValueOnce(perdu);
		await p.creer();
		await waitFor(() => expect(p.texteAvis()).not.toBeNull());
		expect(p.bouton('supplier-new-create').disabled).toBe(false);
		const cree = c({ id: 9 });
		createContactMock.mockResolvedValueOnce(cree);
		await p.creer();
		await waitFor(() => expect(p.onCreated).toHaveBeenCalledWith(cree));
		await waitFor(() => expect(p.texteAvis()).toBeNull());
	});

	// M14 (toute erreur traitée en issue inconnue).
	for (const status of [400, 403, 409]) {
		it(`refus certain : aucun avis (${status})`, async () => {
			const p = monter();
			createContactMock.mockRejectedValueOnce({ code: 'REFUS', status, message: 'Refus du serveur' });
			await p.creer();
			await waitFor(() => expect(p.getByTestId('supplier-new-error').textContent).toBe('Refus du serveur'));
			expect(p.texteAvis()).toBeNull();
			expect(lectures()).toBe(0);
		});
	}

	// M15 (garde de `create` retirée).
	it('deux envois dans le même instant : une seule requête', async () => {
		const p = monter();
		createContactMock.mockReturnValue(new Promise(() => {}));
		p.bouton('supplier-new-create').click();
		p.bouton('supplier-new-create').click();
		await waitFor(() => expect(createContactMock).toHaveBeenCalled());
		expect(createContactMock).toHaveBeenCalledTimes(1);
	});

	// M19 (`disabled` retiré). *Retenir* aussi : c'est l'autre sortie du panneau.
	it('Annuler est inactif pendant l’envoi, puis actif', async () => {
		servir([c({})]);
		const p = monter();
		for (const issue of ['refus', 'perdue']) {
			let refuser: (e: unknown) => void = () => {};
			createContactMock.mockReturnValueOnce(new Promise((_, rej) => (refuser = rej)));
			expect(p.bouton('supplier-new-cancel').disabled).toBe(false);
			await p.creer();
			await waitFor(() => expect(p.bouton('supplier-new-cancel').disabled).toBe(true));
			refuser(issue === 'refus' ? { code: 'REFUS', status: 400, message: 'Refus' } : perdu);
			await waitFor(() => expect(p.bouton('supplier-new-cancel').disabled).toBe(false));
		}
		await waitFor(() => expect(p.bouton('contact-create-unknown-retain').disabled).toBe(false));
		createContactMock.mockReturnValueOnce(new Promise(() => {}));
		await p.creer();
		await waitFor(() => expect(p.bouton('contact-create-unknown-retain').disabled).toBe(true));
	});

	// Revue P1, M1 et L3 : le panneau démonté pendant l'envoi (page quittée).
	for (const [cas, issue] of [
		['réponse perdue', () => Promise.reject(perdu)],
		['réponse vide', () => Promise.resolve(undefined)],
	] as const) {
		it(`panneau quitté pendant la création (${cas}) : l’issue s’annonce`, async () => {
			servir([]);
			let partir: () => void = () => {};
			createContactMock.mockReturnValueOnce(new Promise<void>((r) => (partir = r)).then(issue));
			const r = render(SupplierCreatePanel, {
				initialName: NOM,
				initialAddress: null,
				onCreated: vi.fn(),
				onRetained: vi.fn(),
				onCancel: vi.fn(),
			});
			await fireEvent.click(r.getByTestId('supplier-new-create'));
			r.unmount();
			partir();
			await waitFor(() =>
				expect(notifyErrorMock).toHaveBeenCalledWith(
					`Kesh n’a pas confirmé la création de « ${NOM} » : ce contact a peut-être été créé. Attendez une minute, puis vérifiez dans le carnet d’adresses avant de le créer de nouveau.`,
				),
			);
			expect(lectures()).toBe(0);
		});
	}
});
