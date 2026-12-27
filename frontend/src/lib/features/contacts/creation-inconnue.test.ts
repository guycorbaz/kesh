// Story 118-3 (#1358) — retrouver un contact dont la création n'a pas eu de réponse.
// Chaque test nomme la mutation de la fiche qu'il attrape. Données inventées.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { ContactResponse, ListContactsQuery } from './contacts.types';

const listContactsMock = vi.hoisted(() => vi.fn());
vi.mock('./contacts.api', () => ({
	listContacts: (q: unknown, call?: unknown) => listContactsMock(q, call),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string>) =>
		fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => args?.[n] ?? ''),
}));
const notifyErrorMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/shared/utils/notify', () => ({ notifyError: (m: string) => notifyErrorMock(m) }));

import { annoncerCreationInconnue, chercherContactCree, CreationInconnue } from './creation-inconnue.svelte';

function c(partial: Partial<ContactResponse> & { id: number; name: string }): ContactResponse {
	return {
		contactType: 'Entreprise',
		firstName: null,
		lastName: null,
		isClient: true,
		isSupplier: false,
		createdAt: '2026-12-26T10:00:00',
		...partial,
	} as unknown as ContactResponse;
}

/** Le carnet, servi comme le serveur le fait : tri, filtre « fournisseur », vingt lignes au plus. */
function servir(carnet: ContactResponse[]) {
	listContactsMock.mockImplementation(async (q: ListContactsQuery) => {
		const cle = (x: ContactResponse) => (q.sortBy === 'CreatedAt' ? x.createdAt : x.name);
		const sens = q.sortDirection === 'Desc' ? -1 : 1;
		const items = carnet
			.filter((x) => q.isSupplier === undefined || x.isSupplier === q.isSupplier)
			.sort((a, b) => sens * cle(a).localeCompare(cle(b)))
			.slice(0, q.limit);
		return { items, total: items.length, offset: 0, limit: q.limit };
	});
}

const nom = (name: string) => ({ name, firstName: null, lastName: null });

beforeEach(() => {
	listContactsMock.mockReset();
});

describe('chercherContactCree', () => {
	it('lit les vingt derniers contacts créés, actifs seulement', async () => {
		servir([c({ id: 1, name: 'Atelier Fictif' })]);
		expect((await chercherContactCree('Entreprise', nom('Atelier Fictif')))?.id).toBe(1);
		expect(listContactsMock).toHaveBeenCalledTimes(1);
		expect(listContactsMock).toHaveBeenCalledWith({
			limit: 20,
			sortBy: 'CreatedAt',
			sortDirection: 'Desc',
			includeArchived: false,
		}, { retry: false });
	});

	// Réunion des 119-1 (#1411) et 118-3 : le serveur compose les accents (NFC) avant d'enregistrer ;
	// un nom collé d'un Mac part décomposé et se retrouve quand même.
	it('retrouve un nom envoyé en accents décomposés, enregistré composé', async () => {
		servir([c({ id: 1, name: 'Zo\u00e9 M\u00fcller' }), c({ id: 2, name: 'Ren\u00e9 Blanc', contactType: 'Personne', firstName: 'Ren\u00e9', lastName: 'Blanc' })]);
		expect((await chercherContactCree('Entreprise', nom('Zoe\u0301 Mu\u0308ller')))?.id).toBe(1);
		const personne = { name: '', firstName: 'Rene\u0301', lastName: 'Blanc' };
		expect((await chercherContactCree('Personne', personne))?.id).toBe(2);
	});

	// M7 (tri par nom) : vingt contacts anciens précèdent le nouveau dans l'ordre alphabétique.
	it('trouve un contact neuf que l’ordre alphabétique cacherait', async () => {
		const anciens = Array.from({ length: 20 }, (_, i) =>
			c({ id: i + 1, name: `Atelier ${String(i).padStart(2, '0')}`, createdAt: '2025-01-01T08:00:00' }),
		);
		servir([...anciens, c({ id: 99, name: 'Zinguerie Exemple' })]);
		expect((await chercherContactCree('Entreprise', nom('Zinguerie Exemple')))?.id).toBe(99);
	});

	// M5 (type ignoré).
	it('le même nom sous l’autre type ne compte pas', async () => {
		servir([c({ id: 1, name: 'Zoé Blanc', contactType: 'Personne', firstName: 'Zoé', lastName: 'Blanc' })]);
		expect(await chercherContactCree('Entreprise', nom('Zoé Blanc'))).toBeNull();
	});

	// M6 (« commence par »).
	it('un nom différent, même s’il commence pareil, ne compte pas', async () => {
		servir([c({ id: 1, name: 'Atelier Fictif Sàrl' }), c({ id: 2, name: 'Atelier' })]);
		expect(await chercherContactCree('Entreprise', nom('Atelier Fictif'))).toBeNull();
	});

	// M8 (filtre fournisseur retiré).
	it('avec le filtre fournisseur, un client du même nom ne compte pas', async () => {
		servir([c({ id: 1, name: 'Atelier Fictif', isSupplier: false })]);
		expect(await chercherContactCree('Entreprise', nom('Atelier Fictif'), { isSupplier: true })).toBeNull();
		servir([c({ id: 2, name: 'Atelier Fictif', isSupplier: true })]);
		expect((await chercherContactCree('Entreprise', nom('Atelier Fictif'), { isSupplier: true }))?.id).toBe(2);
	});

	// M22 (dernier homonyme de la liste).
	it('deux homonymes, le plus récent est rendu', async () => {
		servir([
			c({ id: 1, name: 'Atelier Fictif', createdAt: '2025-03-01T08:00:00' }),
			c({ id: 2, name: 'Atelier Fictif', createdAt: '2026-12-26T10:00:00' }),
		]);
		expect((await chercherContactCree('Entreprise', nom('Atelier Fictif')))?.id).toBe(2);
	});

	// M16 (comparaison sur le `name` envoyé) : la page envoie pour une personne le champ masqué
	// « raison sociale », vide ou resté d'une bascule de type ; le serveur ne le retient pas.
	it('une personne se retrouve par son prénom et son nom', async () => {
		servir([c({ id: 1, name: 'Zoé Blanc', contactType: 'Personne', firstName: 'Zoé', lastName: 'Blanc' })]);
		const envoye = { name: 'Raison sociale oubliée', firstName: 'Zoé', lastName: 'Blanc' };
		expect((await chercherContactCree('Personne', envoye))?.id).toBe(1);
		expect(await chercherContactCree('Personne', { ...envoye, firstName: 'Léa' })).toBeNull();
		expect(await chercherContactCree('Personne', { ...envoye, lastName: 'Noir' })).toBeNull();
	});

	it('un échec de lecture se transmet à l’appelant', async () => {
		listContactsMock.mockRejectedValue({ code: 'NETWORK_ERROR', status: 0, message: 'coupure' });
		await expect(chercherContactCree('Entreprise', nom('X'))).rejects.toMatchObject({ code: 'NETWORK_ERROR' });
	});
});

// Revue P1, L4 : le jeton de `CreationInconnue`.
describe('CreationInconnue — deux envois perdus', () => {
	const X = { ...nom('Atelier Fictif'), contactType: 'Entreprise' as const };
	const Y = { ...nom('Zinguerie Exemple'), contactType: 'Entreprise' as const };
	const cx = c({ id: 1, name: X.name });
	const cy = c({ id: 2, name: Y.name });
	const page = (items: ContactResponse[]) => ({ items, total: items.length, offset: 0, limit: 20 });
	const tour = () => new Promise((r) => setTimeout(r, 0));

	it('la première recherche, dépassée, ne remplace pas le contact du second envoi', async () => {
		const rendre: ((v: unknown) => void)[] = [];
		listContactsMock.mockImplementation(() => new Promise((r) => rendre.push(r)));
		const creation = new CreationInconnue();
		creation.signaler(X);
		creation.signaler(Y);
		rendre[0](page([cx]));
		await tour();
		expect(creation.trouve, 'X n’est pas le contact cherché').toBeNull();
		expect(creation.lecture, 'la seconde recherche est en vol').toBe(true);
		rendre[1](page([cy, cx]));
		await tour();
		expect(creation.trouve?.id).toBe(2);
		expect(creation.lecture).toBe(false);
	});

	it('réponses dans l’autre ordre : le contact du second envoi reste', async () => {
		const rendre: ((v: unknown) => void)[] = [];
		listContactsMock.mockImplementation(() => new Promise((r) => rendre.push(r)));
		const creation = new CreationInconnue();
		creation.signaler(X);
		creation.signaler(Y);
		rendre[1](page([cy, cx]));
		await tour();
		rendre[0](page([cx]));
		await tour();
		expect(creation.trouve?.id).toBe(2);
	});
});

describe('annoncerCreationInconnue', () => {
	it('nomme une personne par son prénom et son nom, jamais par la raison sociale masquée', () => {
		annoncerCreationInconnue({
			name: 'Raison sociale oubliée',
			firstName: 'Zoé',
			lastName: 'Blanc',
			contactType: 'Personne',
		});
		expect(notifyErrorMock).toHaveBeenCalledWith(expect.stringContaining('« Zoé Blanc »'));
	});
});
