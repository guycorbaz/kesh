// Story 29-9 (#646, AC7) — la suppression d'une personne de contact demande confirmation :
// « Supprimer » l'archive, et aucun écran ne la rétablit. Refus → aucun appel ; acceptation →
// suppression, puis liste relue.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import type { ContactPerson } from './contact-persons.api';

const { listMock, deleteMock, createMock } = vi.hoisted(() => ({
	listMock: vi.fn(),
	deleteMock: vi.fn(),
	// Story v0200-corrections-mineures (#1343, D5 d) — le refus de l'ajout se lit.
	createMock: vi.fn(),
}));

vi.mock('./contact-persons.api', () => ({
	listContactPersons: (contactId: number) => listMock(contactId),
	createContactPerson: (contactId: number, body: unknown) => createMock(contactId, body),
	deleteContactPerson: (id: number) => deleteMock(id),
}));

// Le mock rend le repli, variables `{ $x }` interpolées.
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));

import ContactPersonsManager from './ContactPersonsManager.svelte';

const PERSONNE: ContactPerson = {
	id: 31,
	contactId: 7,
	firstName: 'Anna',
	lastName: 'Muster',
	role: null,
	email: null,
	phone: null,
	version: 1,
};

describe('ContactPersonsManager — confirmation de la suppression (Story 29-9, #646)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		listMock.mockResolvedValue([PERSONNE]);
		deleteMock.mockResolvedValue(undefined);
	});

	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('V10 — refus ⇒ aucune suppression, la personne reste listée ; la question la nomme (M11)', async () => {
		const confirmMock = vi.fn((_message: string) => false);
		// jsdom n'implémente pas `window.confirm` (patron `BankProfileList.test.ts`).
		vi.stubGlobal('confirm', confirmMock);
		const { findByTestId, getByText } = render(ContactPersonsManager, { contactId: 7 });
		await fireEvent.click(await findByTestId('contact-person-delete-31'));
		expect(confirmMock).toHaveBeenCalledTimes(1);
		expect(confirmMock.mock.calls[0][0]).toContain('Anna Muster');
		expect(deleteMock).not.toHaveBeenCalled();
		expect(getByText('Anna Muster')).toBeTruthy();
		expect(listMock).toHaveBeenCalledTimes(1);
	});

	it('V11 — acceptation ⇒ suppression de la personne, puis liste relue (M12)', async () => {
		const confirmMock = vi.fn((_message: string) => true);
		vi.stubGlobal('confirm', confirmMock);
		listMock.mockResolvedValueOnce([PERSONNE]).mockResolvedValue([]);
		const { findByTestId } = render(ContactPersonsManager, { contactId: 7 });
		await fireEvent.click(await findByTestId('contact-person-delete-31'));
		expect(confirmMock).toHaveBeenCalledTimes(1);
		await vi.waitFor(() => expect(deleteMock).toHaveBeenCalledWith(31));
		await vi.waitFor(() => expect(listMock).toHaveBeenCalledTimes(2));
		expect(await findByTestId('contact-persons-empty')).toBeTruthy();
	});
});

// Story v0200-corrections-mineures (#1343, D5 d, AC11) — un ajout refusé par le serveur
// affiche SON motif (patron de `SupplierCreatePanel.svelte`), et non le seul repli
// « Impossible d'ajouter la personne ». Rouge : M17 (`catch {` rétabli).
describe('ContactPersonsManager — le refus de l’ajout dit son motif (#1343)', () => {
	const REFUS =
		"Prénom : aucun caractère visible (un trait d'union conditionnel seul, par exemple) — effacez le champ et saisissez-le de nouveau";

	beforeEach(() => {
		vi.clearAllMocks();
		listMock.mockResolvedValue([]);
	});

	async function ajouter(prenom: string, nom: string) {
		const vue = render(ContactPersonsManager, { contactId: 7 });
		await vue.findByTestId('contact-persons-empty');
		await fireEvent.input(vue.getByPlaceholderText('Prénom'), { target: { value: prenom } });
		await fireEvent.input(vue.getByPlaceholderText('Nom'), { target: { value: nom } });
		await fireEvent.click(vue.getByTestId('contact-person-add'));
		return vue;
	}

	it('une ApiError du serveur → l’alerte affiche son message (M17)', async () => {
		createMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', status: 400, message: REFUS });
		const vue = await ajouter('­', 'Dupont');
		const alerte = await vue.findByRole('alert');
		expect(createMock).toHaveBeenCalledTimes(1);
		expect(alerte.textContent).toBe(REFUS);
	});

	it('une erreur qui n’est pas une ApiError → le repli « Impossible d’ajouter la personne » (filet)', async () => {
		createMock.mockRejectedValueOnce(new Error('réseau'));
		const vue = await ajouter('Anna', 'Muster');
		const alerte = await vue.findByRole('alert');
		expect(alerte.textContent).toBe("Impossible d'ajouter la personne");
	});
});

// Story 110-8 (#1335) — un texte collé trop long n'est jamais coupé en silence : aucun champ
// du formulaire d'ajout ne porte de `maxlength`, le serveur refuse et dit le maximum.
describe('ContactPersonsManager — aucun texte coupé en silence (110-8, #1335)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		listMock.mockResolvedValue([]);
	});

	it.each(['Prénom', 'Nom', 'Fonction', 'Email', 'Téléphone'])(
		'le champ « %s » ne porte pas de maxlength',
		async (placeholder) => {
			const vue = render(ContactPersonsManager, { contactId: 7 });
			await vue.findByTestId('contact-persons-empty');
			expect(vue.getByPlaceholderText(placeholder).hasAttribute('maxlength')).toBe(false);
		},
	);

	it('un prénom de 71 caractères reste à l’écran, entier, et le refus du serveur s’affiche', async () => {
		const REFUS = 'Prénom / nom : maximum 70 caractères';
		createMock.mockRejectedValueOnce({ code: 'VALIDATION_ERROR', status: 400, message: REFUS });
		const vue = render(ContactPersonsManager, { contactId: 7 });
		await vue.findByTestId('contact-persons-empty');
		const long = 'a'.repeat(71);
		const champ = vue.getByPlaceholderText('Prénom') as HTMLInputElement;
		await fireEvent.input(champ, { target: { value: long } });
		await fireEvent.input(vue.getByPlaceholderText('Nom'), { target: { value: 'Muster' } });
		await fireEvent.click(vue.getByTestId('contact-person-add'));
		expect((await vue.findByRole('alert')).textContent).toBe(REFUS);
		expect(champ.value).toBe(long);
		expect(createMock).toHaveBeenCalledWith(7, expect.objectContaining({ firstName: long }));
	});
});
