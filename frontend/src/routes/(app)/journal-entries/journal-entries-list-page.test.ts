/**
 * v0172-correctifs (#880, AC-C2) — la liste du journal dit ses dates en forme suisse :
 * la date de chaque écriture et celle du bandeau « Livres verrouillés jusqu'au … ».
 *
 * Premier test de cette page. Patron des `*-page.test.ts` : mocks hissés AVANT
 * l'import du composant ; le `page` de `$app/state` est un objet simple (la page ne lit
 * l'adresse qu'au montage).
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';

// Story 48-10 (V1-9) : l'adresse se règle par test (signet `?amountMin=1.250`) ; l'URL écrite se
// lit dans les appels de `goto`.
const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/journal-entries') }));
const gotoMock = vi.hoisted(() => vi.fn());
vi.mock('$app/state', () => ({
	page: {
		get url() {
			return adresse.url;
		},
	},
}));
vi.mock('$app/navigation', () => ({ goto: gotoMock, beforeNavigate: vi.fn() }));
vi.mock('$lib/features/onboarding/onboarding.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));
const fetchEntriesMock = vi.fn();
vi.mock('$lib/features/journal-entries/journal-entries.api', () => ({
	fetchJournalEntries: (q: unknown) => fetchEntriesMock(q),
}));
// Story 89-8 : nommé pour faire échouer puis réussir le chargement des comptes (« Réessayer »).
const fetchAccountsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (...a: unknown[]) => fetchAccountsMock(...a),
}));
// Nommé pour asserter que « Réessayer » (89-8, AC4b) ne relit pas les projets.
const listProjectsMock = vi.hoisted(() => vi.fn(async () => []));
vi.mock('$lib/features/projects/projects.api', () => ({ listProjects: listProjectsMock }));
// Story 81-5a (AC-1) — la liste des codes TVA du lot de la page.
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({ listVatCodes: vi.fn(async () => []), proposeVatCode: vi.fn() }));
vi.mock('$lib/features/invoices/invoices.api', () => ({
	getInvoiceSettings: vi.fn(async () => ({ defaultVatRecoverableAccountId: null })),
}));
const companyMock = vi.fn();
vi.mock('$lib/features/settings/settings.api', () => ({
	fetchCompanyCurrent: () => companyMock(),
}));
// Story 82-3c (AC-1) — les réglages TVA, lus seulement pour qui saisit des écritures (bouton
// « Recoder la TVA » quand au moins une année est réglée).
const vatSettingsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({ getVatSettings: () => vatSettingsMock() }));
// Story 56-5 (AC-10, E1) — l'icône « Grand livre » du filtre « Compte » résout l'exercice courant sans dates.
const fiscalYearsMock = vi.hoisted(() => vi.fn());
vi.mock('$lib/features/fiscal-years/fiscal-years.api', () => ({ listFiscalYears: () => fiscalYearsMock() }));

// Story 41-5 (#235) — le bandeau « Pièces à rattacher ».
const unattachedMock = vi.hoisted(() => vi.fn(async (): Promise<unknown[]> => []));
vi.mock('$lib/features/journal-entries/entry-pieces.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('$lib/features/journal-entries/entry-pieces.api')>()),
	listUnattachedPieces: () => unattachedMock(),
	deleteEntryPiece: async () => {},
}));

import Page from './+page.svelte';

function entry(id: number, entryDate: string) {
	return {
		id,
		companyId: 1,
		fiscalYearId: 1,
		entryNumber: id,
		entryDate,
		journal: 'Achats',
		description: `Écriture ${id}`,
		version: 1,
		reversesEntryId: null,
		lines: [],
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
	};
}

beforeEach(() => {
	fetchAccountsMock.mockReset();
	fetchAccountsMock.mockResolvedValue([]);
	fetchEntriesMock.mockResolvedValue({
		items: [entry(1, '2026-01-29'), entry(2, '2026-03-02')],
		total: 2,
		offset: 0,
		limit: 50,
	});
	companyMock.mockResolvedValue({ company: { booksLockedThrough: '2025-12-31' } });
	vatSettingsMock.mockResolvedValue({ registrations: [], years: [], rules: {} });
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe('liste du journal — dates en forme suisse (v0172, #880)', () => {
	it('chaque écriture dit 29.01.2026 / 02.03.2026, jamais l’ISO (MC2)', async () => {
		const { container } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		expect(container.textContent).toContain('29.01.2026');
		expect(container.textContent).toContain('02.03.2026');
		expect(container.textContent).not.toContain('2026-01-29');
		expect(container.textContent).not.toContain('2026-03-02');
	});

	it('le bandeau du verrou dit « jusqu’au 31.12.2025 inclus » (MC2)', async () => {
		const { findByTestId } = render(Page);
		const banner = await findByTestId('books-locked-banner');
		expect(banner.textContent).toContain('31.12.2025');
		expect(banner.textContent).not.toContain('2025-12-31');
	});
});

describe('journal — une date en cours de frappe (Story 33-4)', () => {
	for (const [id, cle] of [
		['filter-date-from', 'dateFrom'],
		['filter-date-to', 'dateTo'],
	]) {
		it(`#${id} : l’année tapée n’interroge pas et ne vide pas la liste (mutation : valeur appliquée sans contrôle)`, async () => {
			const { container } = render(Page);
			await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
			const input = container.querySelector(`#${id}`) as HTMLInputElement;
			const avant = fetchEntriesMock.mock.calls.length;
			// Chromium émet `change` à chaque segment.
			for (const v of ['0002-11-06', '0020-11-06', '0202-11-06']) {
				await fireEvent.change(input, { target: { value: v } });
				expect(input.value).toBe(v);
			}
			await new Promise((r) => setTimeout(r, 0));
			expect(fetchEntriesMock.mock.calls.length).toBe(avant);
			expect(container.textContent).toContain('Écriture 2');

			await fireEvent.change(input, { target: { value: '2026-11-06' } });
			await waitFor(() =>
				expect(fetchEntriesMock).toHaveBeenLastCalledWith(
					expect.objectContaining({ [cle]: '2026-11-06' }),
				),
			);
			await fireEvent.change(input, { target: { value: '0202-11-06' } });
			await fireEvent.blur(input);
			expect(input.value).toBe('2026-11-06');
		});
	}
});

// Story 48-10 (#1177 ; AC4, AC5, AC12) — les bornes de montant du filtre se lisent comme le
// montant d'une écriture. Avant la story, « 1.250 » partait tel quel : le serveur le lisait 1,25
// et la liste, fausse, ne le disait pas ; « 1'250 » ou « 1,25 » étaient refusés en 400, que la page
// taisait (liste vide). Une borne ambiguë ou illisible est désormais omise, en le disant ; le
// champ garde sa saisie.
describe('journal — bornes de montant du filtre (Story 48-10)', () => {
	afterEach(() => {
		adresse.url = new URL('http://localhost/journal-entries');
	});

	const PAS_APPLIQUE = 'pas appliqué';

	/** Dernière requête et dernière URL écrite. */
	const derniereRequete = () =>
		fetchEntriesMock.mock.calls[fetchEntriesMock.mock.calls.length - 1][0] as Record<string, unknown>;
	const derniereUrl = () => {
		const appel = gotoMock.mock.calls[gotoMock.mock.calls.length - 1];
		return new URL(String(appel[0]));
	};

	async function monter() {
		const r = render(Page);
		await waitFor(() => expect(r.container.textContent).toContain('Écriture 2'));
		return r;
	}

	/** Tape une borne et attend le rechargement (300 ms d'attente de frappe). */
	async function taper(container: HTMLElement, id: string, valeur: string) {
		const input = container.querySelector(`#${id}`) as HTMLInputElement;
		const avant = fetchEntriesMock.mock.calls.length;
		await fireEvent.input(input, { target: { value: valeur } });
		await waitFor(() => expect(fetchEntriesMock.mock.calls.length).toBeGreaterThan(avant));
		return input;
	}

	for (const [id, cle, testid] of [
		['filter-amount-min', 'amountMin', 'journal-entries-filter-amount-min-problem'],
		['filter-amount-max', 'amountMax', 'journal-entries-filter-amount-max-problem'],
	] as const) {
		describe(`#${id}`, () => {
			// Rouge avant le correctif : `{ [cle]: '1.250' }` partait (M7, M8, M11).
			it('« 1.250 » → message ambigu et « pas appliqué », borne omise de la requête et de l’URL, saisie gardée', async () => {
				const { container, getByTestId } = await monter();
				const input = await taper(container, id, '1.250');
				const msg = getByTestId(testid);
				expect(msg.textContent).toContain('Montant ambigu');
				expect(msg.textContent).toContain(PAS_APPLIQUE);
				expect(derniereRequete()[cle]).toBeUndefined();
				await waitFor(() => expect(derniereUrl().searchParams.has(cle)).toBe(false));
				expect(input.value).toBe('1.250');
			});

			// M10c : « 4 décimales au plus ».
			it("« 12'34 » → message illisible, « 4 décimales au plus », borne omise (M10c)", async () => {
				const { container, getByTestId } = await monter();
				await taper(container, id, "12'34");
				const msg = getByTestId(testid);
				expect(msg.textContent).toContain('Montant illisible');
				expect(msg.textContent).toContain('4 décimales au plus');
				expect(msg.textContent).toContain(PAS_APPLIQUE);
				expect(derniereRequete()[cle]).toBeUndefined();
			});

			// Revue P1 — une borne ambiguë bordée de blancs : rognée, puis refusée comme ambiguë.
			it('«  1.250  » (bordé de blancs) → ambigu, borne omise, saisie gardée', async () => {
				const { container, getByTestId } = await monter();
				const input = await taper(container, id, ' 1.250 ');
				expect(getByTestId(testid).textContent).toContain('Montant ambigu');
				expect(derniereRequete()[cle]).toBeUndefined();
				expect(input.value).toBe(' 1.250 ');
			});

			// La grammaire du journal n'admet aucun signe : « -5 » n'atteint plus le serveur.
			it('« -5 » → illisible, borne omise', async () => {
				const { container, getByTestId } = await monter();
				await taper(container, id, '-5');
				expect(getByTestId(testid).textContent).toContain('Montant illisible');
				expect(derniereRequete()[cle]).toBeUndefined();
			});

			// Rouge avant le correctif : « 1'250 » partait tel quel (le serveur rendait 400).
			it("« 1'250 » → requête et URL portent 1250", async () => {
				const { container, queryByTestId } = await monter();
				await taper(container, id, "1'250");
				expect(queryByTestId(testid)).toBeNull();
				expect(derniereRequete()[cle]).toBe('1250');
				await waitFor(() => expect(derniereUrl().searchParams.get(cle)).toBe('1250'));
			});

			it('« 100 » → part « 100 »', async () => {
				const { container } = await monter();
				await taper(container, id, '100');
				expect(derniereRequete()[cle]).toBe('100');
			});

			// AC5 — rien de juste n'est refusé (M15 : « 1250 » bordé de blancs).
			for (const [saisie, charge] of [
				['1.25', '1.25'],
				['1250', '1250'],
				["1'250.50", '1250.50'],
				['1’250', '1250'],
				['1,25', '1.25'],
				['0.50', '0.50'],
				[' 1250 ', '1250'],
				['1250.0000', '1250.0000'],
			]) {
				it(`« ${saisie} » sans message, part « ${charge} » (M15)`, async () => {
					const { container, queryByTestId } = await monter();
					await taper(container, id, saisie);
					expect(queryByTestId(testid)).toBeNull();
					expect(derniereRequete()[cle]).toBe(charge);
				});
			}

			// Signet ancien : la borne ambiguë s'affiche, n'est pas envoyée, et l'URL la retire (M11).
			it(`URL ?${cle}=1.250 → message au chargement, borne non envoyée, URL réécrite sans elle`, async () => {
				adresse.url = new URL(`http://localhost/journal-entries?${cle}=1.250`);
				const { container, findByTestId } = await monter();
				const msg = await findByTestId(testid);
				expect(msg.textContent).toContain('Montant ambigu');
				expect((container.querySelector(`#${id}`) as HTMLInputElement).value).toBe('1.250');
				for (const appel of fetchEntriesMock.mock.calls) {
					expect((appel[0] as Record<string, unknown>)[cle]).toBeUndefined();
				}
				await waitFor(() => expect(gotoMock).toHaveBeenCalled());
				expect(derniereUrl().searchParams.has(cle)).toBe(false);
			});

			// Un signet `1,25`, refusé en 400 jusqu'ici, s'applique désormais.
			it(`URL ?${cle}=1,25 → borne envoyée « 1.25 »`, async () => {
				adresse.url = new URL(`http://localhost/journal-entries?${cle}=1,25`);
				await monter();
				expect(fetchEntriesMock.mock.calls[0][0]).toMatchObject({ [cle]: '1.25' });
			});

			// AC12 — accessibilité du refus (M16).
			it('« 1.250 » : aria-invalid et aria-describedby nomment le message ; corrigé, ils le quittent', async () => {
				const { container, getByTestId } = await monter();
				const input = await taper(container, id, '1.250');
				const msg = getByTestId(testid);
				expect(msg.id).not.toBe('');
				expect(input.getAttribute('aria-invalid')).toBe('true');
				expect((input.getAttribute('aria-describedby') ?? '').split(' ')).toContain(msg.id);
				const msgId = msg.id;
				await taper(container, id, "1'250");
				expect(['false', null]).toContain(input.getAttribute('aria-invalid'));
				expect((input.getAttribute('aria-describedby') ?? '').split(' ')).not.toContain(msgId);
			});
		});
	}
});

// Story 56-5 (AC-2, BE4) — le numéro d'une écriture ouvre l'écriture ; le chevron reste.
describe('liste du journal — le numéro ouvre l’écriture (56-5, BE4)', () => {
	it('le numéro est un lien vers `/journal-entries/{id}`, dans la cellule `tabular-nums` ; le chevron reste', async () => {
		const { container, findByTestId } = render(Page);
		const a = await findByTestId('journal-entries-number-link-2');
		// Mutation : le numéro resté en texte → rouge.
		expect(a.tagName).toBe('A');
		expect(a.getAttribute('href')).toBe('/journal-entries/2');
		expect(a.textContent).toBe('2');
		expect(a.closest('td')?.className).toContain('tabular-nums');
		expect(container.querySelectorAll('[data-testid="journal-entry-open"]')).toHaveLength(2);
		expect(container.querySelector('[data-testid="journal-entry-open"]')?.getAttribute('href')).toBe('/journal-entries/1');
	});
});

// Story 56-5 (AC-10, E1) — l'icône « Grand livre » à côté du filtre « Compte ».
describe('liste du journal — l’icône « Grand livre » du filtre « Compte » (56-5, E1)', () => {
	beforeEach(async () => {
		(await import('$lib/features/reports/link-period')).resetLinkPeriodCache();
		const { authState } = await import('$lib/app/stores/auth.svelte');
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		fiscalYearsMock.mockResolvedValue([{ id: 2, name: '2026', startDate: '2026-01-01', endDate: '2026-12-31' }]);
	});
	afterEach(async () => {
		adresse.url = new URL('http://localhost/journal-entries');
		const { authState } = await import('$lib/app/stores/auth.svelte');
		await authState.logout();
	});

	it('compte filtré et deux dates : le grand livre du compte sur `dateFrom`–`dateTo`', async () => {
		adresse.url = new URL('http://localhost/journal-entries?accountId=10&dateFrom=2026-02-01&dateTo=2026-03-31');
		const { findByTestId } = render(Page);
		const a = await findByTestId('journal-entries-account-filter-ledger');
		// Mutation : la période de l'exercice malgré les dates → rouge.
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=10&from=2026-02-01&to=2026-03-31');
	});

	it('compte filtré sans les deux dates : l’exercice courant (`{ today }`)', async () => {
		adresse.url = new URL('http://localhost/journal-entries?accountId=10&dateFrom=2026-02-01');
		const { findByTestId } = render(Page);
		const a = await findByTestId('journal-entries-account-filter-ledger');
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=10&from=2026-01-01&to=2026-12-31');
	});

	// Revue de code P1 de la 56-5 (R1-9) — un filtre aux dates inversées (liste vide) ne donne pas un Grand livre
	// à période inversée : repli sur l'exercice courant, comme sans dates.
	it('dates inversées (`dateFrom` après `dateTo`) : l’exercice courant (R1-9)', async () => {
		adresse.url = new URL('http://localhost/journal-entries?accountId=10&dateFrom=2026-03-31&dateTo=2026-02-01');
		const { findByTestId } = render(Page);
		const a = await findByTestId('journal-entries-account-filter-ledger');
		// Mutation : la garde `dateFrom <= dateTo` retirée → `from=2026-03-31&to=2026-02-01`, rouge.
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=10&from=2026-01-01&to=2026-12-31');
	});

	it('une seule journée (`dateFrom` égale à `dateTo`) : cette journée', async () => {
		adresse.url = new URL('http://localhost/journal-entries?accountId=10&dateFrom=2026-03-31&dateTo=2026-03-31');
		const { findByTestId } = render(Page);
		const a = await findByTestId('journal-entries-account-filter-ledger');
		expect(a.getAttribute('href')).toBe('/reports?tab=general-ledger&accountId=10&from=2026-03-31&to=2026-03-31');
	});

	it('sans filtre de compte : rien', async () => {
		const { container, queryByTestId } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		await new Promise((r) => setTimeout(r, 10));
		// Mutation : l'icône rendue sans compte → rouge.
		expect(queryByTestId('journal-entries-account-filter-ledger')).toBeNull();
	});
});

// Story 82-3c (AC-1) — le bouton « Recoder la TVA » de l'en-tête.
describe('liste du journal — le bouton « Recoder la TVA » (82-3c)', () => {
	afterEach(async () => {
		const { authState } = await import('$lib/app/stores/auth.svelte');
		await authState.logout();
	});
	async function connecter(role: 'Admin' | 'Comptable' | 'Consultation') {
		const { authState } = await import('$lib/app/stores/auth.svelte');
		authState.login({ userId: '1', username: 'u', role, expiresIn: 3600 });
	}

	for (const role of ['Admin', 'Comptable'] as const) {
		it(`${role} et une année réglée : le bouton mène à l’écran`, async () => {
			await connecter(role);
			vatSettingsMock.mockResolvedValue({ registrations: [], years: [{ year: 2026 }], rules: {} });
			const { findByTestId } = render(Page);
			const b = await findByTestId('journal-entries-vat-recoding');
			expect(b.getAttribute('href')).toBe('/journal-entries/vat-recoding');
		});
	}

	it('aucune année réglée : pas de bouton', async () => {
		await connecter('Admin');
		vatSettingsMock.mockResolvedValue({ registrations: [], years: [], rules: {} });
		const { container, queryByTestId } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		await waitFor(() => expect(vatSettingsMock).toHaveBeenCalled());
		expect(queryByTestId('journal-entries-vat-recoding')).toBeNull();
	});

	it('lecture en échec : pas de bouton, la liste s’affiche', async () => {
		await connecter('Admin');
		vatSettingsMock.mockRejectedValue({ code: 'INTERNAL_ERROR', status: 500, message: 'x' });
		const { container, queryByTestId } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		await waitFor(() => expect(vatSettingsMock).toHaveBeenCalled());
		expect(queryByTestId('journal-entries-vat-recoding')).toBeNull();
	});

	it('Consultation : pas de bouton, et aucun appel aux réglages', async () => {
		await connecter('Consultation');
		vatSettingsMock.mockResolvedValue({ registrations: [], years: [{ year: 2026 }], rules: {} });
		const { container, queryByTestId } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		expect(vatSettingsMock).not.toHaveBeenCalled();
		expect(queryByTestId('journal-entries-vat-recoding')).toBeNull();
	});
});

// Story 89-8 (#1938) — « Réessayer » sur la page liste : ne relit QUE les comptes, et rouvre les
// champs de ligne et ceux de l'assistant TVA.
describe('liste du journal — liste des comptes en échec (Story 89-8, AC4b)', () => {
	const COMPTE = {
		id: 1,
		companyId: 1,
		number: '1000',
		name: 'Caisse',
		accountType: 'Asset',
		parentId: null,
		active: true,
		postable: true,
		version: 1,
		createdAt: '',
		updatedAt: '',
	};

	it('échec : champs en lecture seule ; Réessayer ne relit que les comptes ; un second échec laisse le motif ; un succès rouvre', async () => {
		authState.login({ userId: '1', username: 'admin', role: 'Admin', expiresIn: 3600 });
		fetchAccountsMock.mockRejectedValue(new Error('réseau'));
		const { container, findByText, getAllByTestId, queryAllByTestId } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		await fireEvent.click(await findByText('Nouvelle écriture'));

		const champs = () =>
			Array.from(container.querySelectorAll<HTMLInputElement>('input[aria-autocomplete="list"]'));
		// Ouvre l'assistant TVA (82-1b, `VatAssistant`, repris à la fusion de la v0.25.0) : ses deux
		// champs (compte, contrepartie) s'ajoutent aux deux lignes.
		await fireEvent.click(container.querySelector('[data-testid="vat-assistant"] > button')!);
		await waitFor(() => expect(champs().length).toBe(4));
		for (const c of champs()) expect(c.readOnly).toBe(true);
		const boutons = getAllByTestId('account-retry');
		expect(boutons.length).toBe(champs().length);
		// Un bouton de l'assistant TVA est relayé, comme ceux des lignes.
		const assistant = container.querySelector('[data-testid="vat-assistant"]')!;
		expect(assistant.querySelectorAll('[data-testid="account-retry"]').length).toBe(2);

		const entriesAvant = fetchEntriesMock.mock.calls.length;
		const projetsAvant = listProjectsMock.mock.calls.length;
		const comptesAvant = fetchAccountsMock.mock.calls.length;
		// Second échec : motif conservé, champs toujours en lecture seule.
		await fireEvent.click(boutons[0]);
		await waitFor(() => expect(fetchAccountsMock.mock.calls.length).toBe(comptesAvant + 1));
		await new Promise((r) => setTimeout(r, 0));
		for (const c of champs()) expect(c.readOnly).toBe(true);

		// Succès depuis l'assistant : tous les champs rouverts, plus aucun bouton.
		fetchAccountsMock.mockResolvedValue([COMPTE]);
		await fireEvent.click(assistant.querySelector('[data-testid="account-retry"]')!);
		await waitFor(() => expect(champs().every((c) => !c.readOnly)).toBe(true));
		expect(queryAllByTestId('account-retry').length).toBe(0);
		// Jamais les écritures : `fetchJournalEntries` n'a pas été rappelé par « Réessayer ».
		expect(fetchEntriesMock.mock.calls.length).toBe(entriesAvant);
		// Ni les projets : seule la liste des comptes est relue.
		expect(listProjectsMock.mock.calls.length).toBe(projetsAvant);
		expect(fetchAccountsMock).toHaveBeenLastCalledWith(false);
		await authState.logout();
	});
});

describe('journal — Ctrl+N pendant une saisie (relecture de la Story 121-5, M1)', () => {
	beforeEach(() => authState.login({ userId: '1', username: 'x', role: 'Comptable', expiresIn: 3600 }));
	afterEach(() => {
		authState.clearSession();
		adresse.url = new URL('http://localhost/journal-entries');
	});

	it('en création, Ctrl+N passe par une navigation, que la garde peut retenir', async () => {
		const { container } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		await fireEvent.keyDown(window, { key: 'n', ctrlKey: true });
		await waitFor(() => expect(container.querySelector('#entry-description')).toBeTruthy());
		gotoMock.mockClear();
		await fireEvent.keyDown(window, { key: 'n', ctrlKey: true });
		expect(gotoMock).toHaveBeenCalledWith('/journal-entries?new=1');
	});

	it('`?new=1` ouvre un formulaire vierge et quitte l’adresse', async () => {
		adresse.url = new URL('http://localhost/journal-entries?new=1');
		const { container } = render(Page);
		await waitFor(() => expect(container.querySelector('#entry-description')).toBeTruthy());
		expect((container.querySelector('#entry-description') as HTMLInputElement).value).toBe('');
		const adresses = gotoMock.mock.calls.map(([u]) => String(u));
		expect(adresses.length).toBeGreaterThan(0);
		expect(adresses.every((u) => !u.includes('new'))).toBe(true);
	});

	it('`?new=1` pour Consultation : la liste reste, l’adresse est quittée (#2340)', async () => {
		authState.login({ userId: '1', username: 'x', role: 'Consultation', expiresIn: 3600 });
		adresse.url = new URL('http://localhost/journal-entries?new=1');
		const { container } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		expect(container.querySelector('#entry-description')).toBeNull();
		const adresses = gotoMock.mock.calls.map(([u]) => String(u));
		expect(adresses.length).toBeGreaterThan(0);
		expect(adresses.every((u) => !u.includes('new'))).toBe(true);
	});
});

// Story 41-5 (#235, AC8, AC10) — le bandeau « Pièces à rattacher » au-dessus de la liste.
describe('journal — pièces à rattacher', () => {
	const PIECE = {
		id: 3,
		fileName: 'ticket.pdf',
		formerEntry: { number: 142, date: '2026-03-15', description: 'Loyer mars' },
	};

	for (const [role, boutons] of [
		['Comptable', true],
		['Consultation', false],
	] as const) {
		it(`${role} : le bandeau au-dessus du filtre, Rattacher ${boutons ? 'offert' : 'absent'}`, async () => {
			authState.login({ userId: '1', username: 'x', role, expiresIn: 3600 });
			unattachedMock.mockResolvedValueOnce([PIECE]);
			const { container, findByTestId, queryByTestId } = render(Page);
			const bandeau = await findByTestId('unattached-pieces');
			const filtre = container.querySelector('#filter-date-from')!;
			expect(bandeau.compareDocumentPosition(filtre) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
			expect(queryByTestId('unattached-piece-attach-3') !== null).toBe(boutons);
			await authState.logout();
		});
	}

	it('la dernière pièce partie, le titre de la page reprend le focus', async () => {
		authState.login({ userId: '1', username: 'x', role: 'Comptable', expiresIn: 3600 });
		unattachedMock.mockResolvedValueOnce([PIECE]);
		const { findByTestId, queryByTestId, getByRole } = render(Page);
		await fireEvent.click(await findByTestId('unattached-piece-delete-3'));
		await fireEvent.click(await findByTestId('entry-piece-delete-confirm'));
		await waitFor(() => expect(queryByTestId('unattached-pieces')).toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(getByRole('heading', { level: 1 })));
		await authState.logout();
	});
});

// #2134 — la société non lue se dit, au lieu de passer pour une société sans verrou.
describe('liste du journal — réglages de la société non lus (#2134)', () => {
	const AVIS = 'journal-entries-company-load-error';

	it('échec : l’avis au-dessus de la liste, qui reste ; Réessayer réussit : l’avis part, le bandeau paraît', async () => {
		companyMock.mockRejectedValueOnce(new Error('réseau'));
		const { container, findByTestId, getByTestId, queryByTestId } = render(Page);
		const avis = await findByTestId(AVIS);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		expect(avis.getAttribute('role')).toBe('alert');
		expect(avis.textContent).toContain('il ne peut pas dire si les livres sont verrouillés');
		expect(avis.compareDocumentPosition(container.querySelector('table')!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(queryByTestId('books-locked-banner')).toBeNull();

		const lectures = fetchEntriesMock.mock.calls.length;
		await fireEvent.click(getByTestId('journal-entries-company-retry'));
		expect((await findByTestId('books-locked-banner')).textContent).toContain('31.12.2025');
		expect(queryByTestId(AVIS)).toBeNull();
		// Seule la société est relue.
		expect(fetchEntriesMock.mock.calls.length).toBe(lectures);
	});

	it('Réessayer échoue encore : l’avis reste', async () => {
		companyMock.mockRejectedValueOnce(new Error('réseau')).mockRejectedValueOnce(new Error('réseau'));
		const { findByTestId, getByTestId } = render(Page);
		await fireEvent.click(await findByTestId('journal-entries-company-retry'));
		await waitFor(() => expect(companyMock).toHaveBeenCalledTimes(2));
		await new Promise((r) => setTimeout(r, 0));
		expect(getByTestId(AVIS)).toBeTruthy();
	});

	// Mutation : retirer la comparaison de `companySeq`.
	it('deux Réessayer : la réponse tardive du premier n’écrase pas celle du second', async () => {
		let echouer: (e: unknown) => void = () => {};
		companyMock
			.mockRejectedValueOnce(new Error('réseau'))
			.mockReturnValueOnce(new Promise((_, rej) => (echouer = rej)));
		const { findByTestId, getByTestId, queryByTestId } = render(Page);
		const reessayer = await findByTestId('journal-entries-company-retry');
		await fireEvent.click(reessayer);
		await fireEvent.click(reessayer);
		await findByTestId('books-locked-banner');
		echouer(new Error('tardif'));
		await new Promise((r) => setTimeout(r, 0));
		expect(getByTestId('books-locked-banner')).toBeTruthy();
		expect(queryByTestId(AVIS)).toBeNull();
	});

	it('témoin : une société lue sans verrou n’affiche ni avis ni bandeau', async () => {
		companyMock.mockResolvedValueOnce({ company: { booksLockedThrough: null } });
		const { container, queryByTestId } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		await new Promise((r) => setTimeout(r, 0));
		expect(queryByTestId(AVIS)).toBeNull();
		expect(queryByTestId('books-locked-banner')).toBeNull();
	});
});

describe('saisir une écriture, selon le rôle : le bouton et Ctrl+N (#2340)', () => {
	afterEach(() => authState.clearSession());

	it.each([
		['Comptable', true],
		['Consultation', false],
	] as const)('%s : saisit une écriture = %s', async (role, peutSaisir) => {
		authState.login({ userId: '1', username: 'x', role, expiresIn: 3600 });
		const { container, queryByText } = render(Page);
		await waitFor(() => expect(container.textContent).toContain('Écriture 2'));
		expect(queryByText('Nouvelle écriture') !== null).toBe(peutSaisir);
		// `fireEvent` rend `false` quand un écouteur a annulé l'événement : sans droit de saisie, la
		// touche reste au navigateur.
		const toucheLaissee = await fireEvent.keyDown(window, { key: 'n', ctrlKey: true });
		expect(toucheLaissee).toBe(!peutSaisir);
		// La saisie ouverte remplace la liste.
		if (peutSaisir) expect(container.textContent).not.toContain('Écriture 2');
		else expect(container.textContent).toContain('Écriture 2');
	});
});
