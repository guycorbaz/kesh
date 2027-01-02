/**
 * Story 80-1d (#2219) — la fiche de bail à la charte d'interface : `DateInput` (FO6), `FormField`
 * (FO1, FO2), date illisible bloquante (AC 3), pied *Annuler* puis l'action (BO1, VO2), garde des
 * modifications non enregistrées (FO11, AC 18).
 *
 * API simulée ; `beforeNavigate` capturé (patron de `CurrencySettingsSection.test.ts`). Les envois
 * passent par un clic sur l'action, SANS sortie du champ (jsdom ne fait pas perdre le focus à un
 * clic) : c'est ce qui éprouve le `commit()` des dates à l'envoi.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, waitFor, cleanup } from '@testing-library/svelte';
import type { LeaseResponse } from './leases.types';
import type { UnitResponse } from '$lib/features/buildings/buildings.types';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH'
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: vi.fn(),
	notifyWarning: vi.fn()
}));
const api = vi.hoisted(() => ({
	createLease: vi.fn(),
	updateLease: vi.fn(),
	listLeases: vi.fn(),
	fetchAccounts: vi.fn(),
	listVatCodes: vi.fn(),
	getVatSettings: vi.fn(),
	getVatStatus: vi.fn(),
	listContacts: vi.fn(),
	listUnits: vi.fn()
}));
vi.mock('$lib/features/buildings/buildings.api', () => ({
	listUnits: (...a: unknown[]) => api.listUnits(...a)
}));
vi.mock('./leases.api', () => ({
	createLease: (...a: unknown[]) => api.createLease(...a),
	updateLease: (...a: unknown[]) => api.updateLease(...a),
	listLeases: (...a: unknown[]) => api.listLeases(...a)
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({
	fetchAccounts: (...a: unknown[]) => api.fetchAccounts(...a)
}));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	listVatCodes: (...a: unknown[]) => api.listVatCodes(...a)
}));
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatSettings: () => api.getVatSettings(),
	getVatStatus: () => api.getVatStatus()
}));
vi.mock('$lib/features/contacts/contacts.api', () => ({
	listContacts: (...a: unknown[]) => api.listContacts(...a)
}));
const nav = vi.hoisted(() => ({ before: [] as Array<(n: unknown) => void> }));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (fn: (n: unknown) => void) => nav.before.push(fn),
	afterNavigate: () => {},
	goto: async () => {}
}));

import LeaseForm from './LeaseForm.svelte';
import { notifySuccess } from '$lib/shared/utils/notify';
import { authState } from '$lib/app/stores/auth.svelte';
import { resetUnsavedChangesForTests } from '$lib/shared/navigation/unsaved-changes.svelte';

const ACCOUNT = {
	id: 9,
	companyId: 1,
	number: '6000',
	name: 'Produits des loyers',
	accountType: 'Revenue',
	parentId: null,
	active: true,
	role: null,
	postable: true,
	letterable: false,
	currency: 'CHF',
	version: 1,
	createdAt: '2026-01-01T00:00:00',
	updatedAt: '2026-01-01T00:00:00'
};

function lease(over: Partial<LeaseResponse> = {}): LeaseResponse {
	return {
		id: 1,
		contact: { id: 4, name: 'Dupont' },
		unit: { id: 6, label: 'Studio' },
		building: { id: 2, name: 'Tilleuls', address: null },
		startDate: '2026-01-01',
		fixedTerm: false,
		endDate: null,
		dueTerms: null,
		noticeMonths: null,
		terminationTerms: null,
		referenceRate: null,
		cpiAtSignature: null,
		lastAdjustmentDate: null,
		depositHeld: false,
		depositAmount: null,
		depositBank: null,
		depositDate: null,
		remark: null,
		billingMonths: 1,
		billingAnchorMonth: 1,
		standingOrder: false,
		rentAccountId: 9,
		vatCodeId: null,
		vatCodeIssue: null,
		parties: [],
		familyHome: false,
		jointLiability: null,
		amounts: [{ validFrom: '2026-01-01', rentAmount: '1000.00', chargesRegime: 'included' as const }],
		state: 'current',
		currentRent: '1000.00',
		active: true,
		version: 2,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over
	};
}
/** Deux immeubles : Tilleuls (2 : Studio, Garage) et Érables (3 : Rez). */
function objet(id: number, b: number, label: string): UnitResponse {
	return {
		id,
		building: { id: b, name: b === 2 ? 'Tilleuls' : 'Érables', active: true },
		label,
		usage: 'dwelling',
		description: null,
		floorArea: null,
		volume: null,
		active: true,
		version: 1,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00'
	};
}
const OBJETS = [objet(6, 2, 'Studio'), objet(7, 2, 'Garage'), objet(8, 3, 'Rez')];
const THREE_RENTS = [
	{ validFrom: '2026-01-01', rentAmount: '1000.00', chargesRegime: 'included' as const },
	{ validFrom: '2026-04-01', rentAmount: '1100.00', chargesRegime: 'included' as const },
	{ validFrom: '2026-07-01', rentAmount: '1200.00', chargesRegime: 'included' as const }
];

async function monter(props: { lease?: LeaseResponse | null; readonly?: boolean; proposedUnitId?: number } = {}) {
	const onSaved = vi.fn();
	const onFailure = vi.fn();
	const r = render(LeaseForm, {
		lease: props.lease ?? null,
		proposedUnitId: props.proposedUnitId ?? null,
		readonly: props.readonly ?? false,
		onSaved,
		onFailure
	});
	await waitFor(() => expect(api.fetchAccounts).toHaveBeenCalled());
	await waitFor(() => expect(r.queryByTestId('lease-units-loading')).toBeNull());
	return { ...r, onSaved, onFailure };
}

/** L'immeuble et l'objet choisis, par leur identifiant ; '' : aucun. */
const choix = (r: { container: HTMLElement }) =>
	['building', 'unitId'].map((c) => {
		const l = r.container.querySelector(`#lease-f-${c}`) as HTMLSelectElement;
		const id = [...OBJETS.map((o) => o.building), ...OBJETS].find(
			(o) => ('label' in o ? o.label : o.name) === l.selectedOptions[0]?.textContent?.trim()
		)?.id;
		return id === undefined ? '' : String(id);
	});
/** Choisit l'option de ce texte. */
async function choisir(r: { container: HTMLElement }, cle: string, texte: string) {
	const l = r.container.querySelector(`#lease-f-${cle}`) as HTMLSelectElement;
	const o = [...l.options].find((x) => x.textContent?.trim() === texte);
	expect(o, texte).toBeTruthy();
	(o as HTMLOptionElement).selected = true;
	await fireEvent.change(l);
}
const options = (r: { container: HTMLElement }, cle: string) =>
	[...(r.container.querySelector(`#lease-f-${cle}`) as HTMLSelectElement).options].map((o) => o.textContent?.trim());

const champ = (r: { container: HTMLElement }, cle: string) =>
	r.container.querySelector(`#lease-f-${cle}`) as HTMLInputElement;
const libelle = (r: { container: HTMLElement }, cle: string) =>
	r.container.querySelector(`label[for="lease-f-${cle}"]`)?.textContent?.replace(/\s+/g, ' ').trim() ?? '';

async function taper(el: HTMLInputElement, texte: string) {
	await fireEvent.input(el, { target: { value: texte } });
}
async function taperPuisSortir(el: HTMLInputElement, texte: string) {
	await taper(el, texte);
	await fireEvent.blur(el);
}

/** Une navigation simulée, passée à toutes les gardes ; rend son `cancel`. */
function naviguer() {
	const n = { type: 'link', to: { url: new URL('http://localhost/leases') }, cancel: vi.fn() };
	for (const fn of [...nav.before]) fn(n);
	return n.cancel;
}

const DATE_FORMAT = 'Saisissez une date au format 04.12.2026.';

beforeEach(() => {
	for (const m of Object.values(api)) m.mockReset();
	api.fetchAccounts.mockResolvedValue([ACCOUNT]);
	api.listLeases.mockResolvedValue({ items: [], total: 0, limit: 100, offset: 0 });
	api.listVatCodes.mockResolvedValue([]);
	api.getVatSettings.mockResolvedValue({ registrations: [] });
	api.getVatStatus.mockResolvedValue({ subject: false, setting: null });
	api.listUnits.mockResolvedValue(OBJETS);
	api.listContacts.mockResolvedValue({ items: [], total: 0, limit: 20, offset: 0 });
	api.updateLease.mockImplementation(async (_id: number, body: unknown) => ({ ...lease(), ...(body as object) }));
	api.createLease.mockImplementation(async () => lease());
	resetUnsavedChangesForTests();
	nav.before.length = 0;
	authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
});
afterEach(() => cleanup());

describe('LeaseForm — les composants de la charte (80-1d, AC 1, 6, 7)', () => {
	it('aucun champ de date natif ; toute liste est un `NativeSelect` (FO6, FO8)', async () => {
		const r = await monter({ lease: lease({ depositHeld: true, amounts: THREE_RENTS }) });
		expect(r.container.querySelectorAll('input[type="date"]').length).toBe(0);
		for (const l of r.container.querySelectorAll('select')) expect(l.getAttribute('data-slot'), l.id).toBe('native-select');
		// Sonde positive : les six dates sont là, en champs texte.
		for (const cle of ['startDate', 'endDate', 'rent-0-validFrom', 'rent-1-validFrom', 'lastAdjustmentDate', 'depositDate']) {
			expect(champ(r, cle)?.getAttribute('type'), cle).toBe('text');
		}
	});

	it('onze facultatifs portent « (facultatif) », six obligatoires non ; aucun astérisque (FO2, Q7)', async () => {
		const r = await monter();
		await fireEvent.click(champ(r, 'depositHeld'));
		const facultatifs = [
			'jointLiability',
			'endDate',
			'dueTerms',
			'noticeMonths',
			'terminationTerms',
			'referenceRate',
			'cpiAtSignature',
			'lastAdjustmentDate',
			'depositAmount',
			'depositBank',
			'depositDate'
		];
		for (const cle of facultatifs) expect(libelle(r, cle), cle).toContain('(facultatif)');
		for (const cle of ['contactId', 'building', 'unitId', 'startDate', 'billingMonths', 'rentAccountId']) {
			expect(libelle(r, cle), cle).not.toBe('');
			expect(libelle(r, cle), cle).not.toContain('(facultatif)');
		}
		for (const l of r.container.querySelectorAll('label')) expect(l.textContent, l.outerHTML).not.toContain('*');
		expect(champ(r, 'unitId').getAttribute('aria-required')).toBe('true');
		expect(champ(r, 'startDate').getAttribute('aria-required')).toBe('true');
	});

	it('durée fixe : la fin du bail perd « (facultatif) » et devient obligatoire (R525)', async () => {
		const r = await monter({ lease: lease() });
		expect(libelle(r, 'endDate')).toContain('(facultatif)');
		expect(champ(r, 'endDate').hasAttribute('aria-required')).toBe(false);
		await fireEvent.click(champ(r, 'fixedTerm'));
		await waitFor(() => expect(libelle(r, 'endDate')).not.toContain('(facultatif)'));
		expect(champ(r, 'endDate').getAttribute('aria-required')).toBe('true');
	});

	it('le compte du loyer est nommé par son libellé, non par « Compte » (AC 6)', async () => {
		const r = await monter({ lease: lease() });
		expect(champ(r, 'rentAccountId').getAttribute('aria-label')).toBe('Compte du loyer');
	});

	it('miroir de la première ligne : un champ désactivé qui montre la date d’entrée à la forme suisse (AC 2)', async () => {
		const r = await monter();
		await taperPuisSortir(champ(r, 'startDate'), '01.03.2026');
		const miroir = champ(r, 'rent-0-validFrom');
		await waitFor(() => expect(miroir.value).toBe('01.03.2026'));
		expect(miroir.disabled).toBe(true);
		expect(miroir.getAttribute('type')).toBe('text');
	});
});

describe('LeaseForm — dates illisibles (80-1d, AC 3)', () => {
	it('une date illisible bloque l’envoi : message sous le champ, aria-invalid, focus, aucun appel', async () => {
		const r = await monter({ lease: lease() });
		await taper(champ(r, 'startDate'), '31.02.2026');
		await fireEvent.click(r.getByTestId('lease-save'));
		const erreur = await waitFor(() => {
			const e = r.container.querySelector('#lease-f-startDate-error');
			expect(e).not.toBeNull();
			return e as HTMLElement;
		});
		expect(erreur.textContent).toContain(DATE_FORMAT);
		expect(champ(r, 'startDate').getAttribute('aria-invalid')).toBe('true');
		expect(champ(r, 'startDate').getAttribute('aria-describedby')).toContain('lease-f-startDate-error');
		expect(document.activeElement).toBe(champ(r, 'startDate'));
		expect(api.updateLease).not.toHaveBeenCalled();
		expect(api.createLease).not.toHaveBeenCalled();
		// Le message s'efface quand la valeur change.
		await taper(champ(r, 'startDate'), '28.02.2026');
		await waitFor(() => expect(r.container.querySelector('#lease-f-startDate-error')).toBeNull());
	});

	it('à la création aussi : aucun createLease', async () => {
		const r = await monter();
		await taper(champ(r, 'startDate'), 'abc');
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(r.container.querySelector('#lease-f-startDate-error')?.textContent).toContain(DATE_FORMAT));
		expect(api.createLease).not.toHaveBeenCalled();
	});

	it('« 4.1.2026 » s’affiche « 04.01.2026 » et part « 2026-01-04 »', async () => {
		const r = await monter({ lease: lease() });
		await taperPuisSortir(champ(r, 'lastAdjustmentDate'), '4.1.2026');
		expect(champ(r, 'lastAdjustmentDate').value).toBe('04.01.2026');
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		expect(api.updateLease.mock.calls[0][1].lastAdjustmentDate).toBe('2026-01-04');
	});

	it('une date valide tapée sans sortie du champ part au clic direct sur l’action', async () => {
		const r = await monter({ lease: lease() });
		await taper(champ(r, 'lastAdjustmentDate'), '15.02.2026');
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		expect(api.updateLease.mock.calls[0][1].lastAdjustmentDate).toBe('2026-02-15');
	});

	it('date illisible dans la garantie, puis case décochée : l’envoi part', async () => {
		const r = await monter({ lease: lease({ depositHeld: true, depositAmount: '3000.00' }) });
		await taperPuisSortir(champ(r, 'depositDate'), 'zz');
		await fireEvent.click(champ(r, 'depositHeld'));
		await waitFor(() => expect(champ(r, 'depositDate')).toBeNull());
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
	});

	it('date illisible dans une ligne de loyer, puis CETTE ligne retirée : l’envoi part', async () => {
		const r = await monter({ lease: lease({ amounts: THREE_RENTS }) });
		await taperPuisSortir(champ(r, 'rent-2-validFrom'), 'zz');
		await fireEvent.click(r.getByTestId('lease-rent-remove-2'));
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		expect(api.updateLease.mock.calls[0][1].amounts).toHaveLength(2);
	});

	it('trois lignes, « 1.13.2026 » en ligne 2, ligne 3 retirée : envoi refusé, message sous la ligne 2', async () => {
		const r = await monter({ lease: lease({ amounts: THREE_RENTS }) });
		await taperPuisSortir(champ(r, 'rent-1-validFrom'), '1.13.2026');
		await fireEvent.click(r.getByTestId('lease-rent-remove-2'));
		await fireEvent.click(r.getByTestId('lease-save'));
		const erreur = await r.findByTestId('lease-error-rent-1-validFrom');
		expect(erreur.textContent).toContain(DATE_FORMAT);
		// Le snippet `fieldError` (champs hors `FormField`, AC 6) s'annonce seul — c'est le seul canal du
		// refus du code TVA, non relié à son champ (E-11) — et porte le jeton de la charte (CO4).
		expect(erreur.getAttribute('role')).toBe('alert');
		expect(erreur.classList.contains('text-error')).toBe(true);
		expect(champ(r, 'rent-1-validFrom').getAttribute('aria-describedby')).toContain('lease-e-rent-1-validFrom');
		expect(champ(r, 'rent-1-validFrom').value).toBe('1.13.2026');
		expect(api.updateLease).not.toHaveBeenCalled();
	});
});

describe('LeaseForm — montants et taux illisibles (80-1d, AC 8)', () => {
	it('montant illisible : « Saisissez un montant en francs… » ; taux : « Saisissez un taux en pour cent… »', async () => {
		const r = await monter({ lease: lease({ depositHeld: true }) });
		await taper(champ(r, 'depositAmount'), 'abc');
		await taper(champ(r, 'referenceRate'), '1,7x');
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() =>
			expect(r.container.querySelector('#lease-f-depositAmount-error')?.textContent).toContain(
				"Saisissez un montant en francs, par exemple 1'250.00."
			)
		);
		expect(r.container.querySelector('#lease-f-referenceRate-error')?.textContent).toContain(
			'Saisissez un taux en pour cent, par exemple 1.75.'
		);
		expect(r.container.textContent).not.toContain('Valeur illisible');
	});
});

describe('LeaseForm — le pied (80-1d, AC 9)', () => {
	it('création : *Annuler* puis « Créer le bail »', async () => {
		const r = await monter();
		const annuler = r.getByTestId('lease-cancel');
		const action = r.getByTestId('lease-save');
		expect(annuler.compareDocumentPosition(action) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(action.textContent?.trim()).toBe('Créer le bail');
	});
	it('modification : « Enregistrer »', async () => {
		const r = await monter({ lease: lease() });
		expect(r.getByTestId('lease-save').textContent?.trim()).toBe('Enregistrer');
	});
});

describe('LeaseForm — garde des modifications non enregistrées (80-1d, AC 18)', () => {
	it('fiche neuve, compte du loyer et code TVA proposés, aucun geste : la navigation passe', async () => {
		api.listLeases.mockResolvedValue({
			items: [{ id: 3, rentAccountId: 9, createdAt: '2026-01-01T00:00:00', contact: { id: 1, name: 'X' }, active: true }],
			total: 1,
			limit: 100,
			offset: 0
		});
		api.getVatSettings.mockResolvedValue({ registrations: [{ registeredFrom: '2020-01-01', registeredTo: null }] });
		api.getVatStatus.mockResolvedValue({ subject: true, setting: { method: 'effective' } });
		api.listVatCodes.mockResolvedValue([
			{ id: 21, code: 'LOYEX', label: 'Loyers exclus', kind: 'sale', formBox: 230, rateCategory: null, methods: ['effective'], deductiblePct: '100.00', active: true, version: 1, inUse: false, equivalences: [], jurisdiction: 'CH', atDate: { date: '2026-06-15', formBox: 230, rate: null } }
		]);
		const r = await monter();
		// Les deux propositions sont écrites dans les champs.
		await waitFor(() => expect(champ(r, 'rentAccountId').value).toContain('6000'));
		await waitFor(() => expect((r.container.querySelector('#lease-f-vat-code') as HTMLInputElement | null)?.value ?? '').toContain('LOYEX'));
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it.each([
		['immeuble unique proposé', [objet(6, 2, 'Studio')], undefined, ['2', '']],
		['`?unitId=`', OBJETS, 8, ['3', '8']]
	] as const)('fiche neuve, %s, aucun geste : la navigation passe', async (_cas, objets, proposedUnitId, choisis) => {
		api.listUnits.mockResolvedValue(objets);
		const r = await monter({ proposedUnitId });
		await waitFor(() => expect(choix(r)).toEqual(choisis));
		expect(naviguer()).not.toHaveBeenCalled();
		// Sonde positive : le même formulaire, touché, retient.
		await taper(champ(r, 'remark'), 'x');
		expect(naviguer()).toHaveBeenCalled();
	});

	it('une modification retient la navigation ; remise à sa valeur, plus', async () => {
		const r = await monter({ lease: lease() });
		expect(naviguer()).not.toHaveBeenCalled();
		await taper(champ(r, 'remark'), 'Remarque neuve');
		expect(naviguer()).toHaveBeenCalled();
		resetUnsavedChangesForTests();
		await taper(champ(r, 'remark'), '');
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('après l’enregistrement, la navigation passe', async () => {
		const r = await monter({ lease: lease() });
		await taper(champ(r, 'remark'), 'Remarque neuve');
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(r.onSaved).toHaveBeenCalled());
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('fiche en lecture seule : jamais retenue', async () => {
		const r = await monter({ lease: lease(), readonly: true });
		await taper(champ(r, 'remark'), 'Remarque neuve');
		expect(naviguer()).not.toHaveBeenCalled();
	});
});

describe('LeaseForm — l’objet loué (80-4c-bis, AC-1, AC-2)', () => {
	it('« Chargement… » seul, puis les objets bornés à l’immeuble ; changer d’immeuble vide l’objet', async () => {
		let rendre: (v: UnitResponse[]) => void = () => {};
		api.listUnits.mockReturnValue(new Promise((res) => (rendre = res)));
		const r = render(LeaseForm, { onSaved: vi.fn(), onFailure: vi.fn() });
		expect(r.getByTestId('lease-units-loading')).toBeTruthy();
		expect(r.queryByTestId('lease-form')).toBeNull();
		rendre(OBJETS);
		await r.findByTestId('lease-form');
		expect(api.listUnits).toHaveBeenCalledTimes(1);
		expect(api.listUnits).toHaveBeenCalledWith(true);
		expect(options(r, 'building')).toEqual(['Choisir…', 'Tilleuls', 'Érables']);
		expect(options(r, 'unitId')).toEqual(['Choisir…']);
		await choisir(r, 'building', 'Tilleuls');
		expect(options(r, 'unitId')).toEqual(['Choisir…', 'Studio', 'Garage']);
		await choisir(r, 'unitId', 'Garage');
		expect(choix(r)).toEqual(['2', '7']);
		await choisir(r, 'building', 'Érables');
		expect(choix(r)).toEqual(['3', '']);
		// Revenir à l'immeuble ne ramène pas l'ancien objet.
		await choisir(r, 'building', 'Tilleuls');
		expect(choix(r)).toEqual(['2', '']);
	});

	it('immeuble unique : choisi d’office ; `?unitId=` : les deux ; inconnu : ignoré', async () => {
		const deux = await monter({ proposedUnitId: 8 });
		expect(choix(deux)).toEqual(['3', '8']);
		cleanup();
		expect(choix(await monter({ proposedUnitId: 99 }))).toEqual(['', '']);
		cleanup();
		api.listUnits.mockResolvedValue(OBJETS.slice(0, 2));
		expect(choix(await monter())).toEqual(['2', '']);
	});

	it('aucun objet disponible : la phrase et le lien, aucun champ ni bouton d’envoi', async () => {
		api.listUnits.mockResolvedValue([]);
		const r = await monter();
		expect(r.getByTestId('lease-units-none').textContent).toContain('Inscrivez d’abord l’immeuble');
		expect(r.getByTestId('lease-buildings-open').getAttribute('href')).toBe('/leases/buildings');
		expect(r.queryByTestId('lease-save')).toBeNull();
		expect(r.container.querySelectorAll('input, select, textarea, form')).toHaveLength(0);
	});

	it('lecture en échec : l’avis et *Réessayer*, sans formulaire ; relue, le formulaire vient', async () => {
		api.listUnits.mockRejectedValueOnce(new Error('panne'));
		const r = await monter();
		expect(r.getByTestId('lease-units-error').textContent).toContain('n’ont pas pu être chargés');
		expect(r.queryByTestId('lease-form')).toBeNull();
		await fireEvent.click(r.getByTestId('lease-units-retry'));
		await r.findByTestId('lease-form');
	});

	it('immeuble et objet obligatoires : refusés sous leur champ, sans appel ; le champ reçoit le focus', async () => {
		const r = await monter();
		await choisir(r, 'building', 'Tilleuls');
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(r.container.querySelector('#lease-f-unitId-error')?.textContent).toContain('obligatoire'));
		expect(r.container.querySelector('#lease-f-building-error')).toBeNull();
		expect(api.createLease).not.toHaveBeenCalled();
		// Le locataire, vide lui aussi, vient avant dans la page : il a le focus.
		expect(document.activeElement).toBe(champ(r, 'contactId'));
	});

	it('fiche existante : locataire et objet en texte, sans lecture des objets ; le PUT ne les envoie pas', async () => {
		const r = await monter({ lease: lease() });
		expect(r.getByTestId('lease-tenant').textContent).toBe('Dupont');
		expect(r.getByTestId('lease-unit').textContent).toBe('Tilleuls, Studio');
		expect(r.getByTestId('lease-fixed-note').textContent).toContain('ne se changent');
		for (const c of ['contactId', 'building', 'unitId']) expect(champ(r, c), c).toBeNull();
		expect(api.listUnits).not.toHaveBeenCalled();
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		expect(api.updateLease.mock.calls[0][1]).not.toHaveProperty('unitId');
	});

	it('lecture seule : pas de phrase qui dit quoi faire', async () => {
		const r = await monter({ lease: lease(), readonly: true });
		expect(r.getByTestId('lease-unit')).toBeTruthy();
		expect(r.queryByTestId('lease-fixed-note')).toBeNull();
	});
});

/** Une création prête à partir : locataire et date saisis, objet et compte proposés. */
async function creationPrete() {
	api.listContacts.mockResolvedValue({ items: [{ id: 4, name: 'Dupont' }], total: 1, limit: 20, offset: 0 });
	api.listLeases.mockResolvedValue({ items: [{ id: 3, rentAccountId: 9, createdAt: '2026-01-01T00:00:00' }], total: 1, limit: 100, offset: 0 });
	const r = await monter({ proposedUnitId: 6 });
	await waitFor(() => expect(champ(r, 'rentAccountId').value).toContain('6000'));
	await taper(champ(r, 'contactId'), 'Dup');
	const option = await waitFor(() => r.getByRole('option', { name: /Dupont/ }), { timeout: 2000 });
	await fireEvent.mouseDown(option);
	await fireEvent.click(option);
	await taperPuisSortir(champ(r, 'startDate'), '01.01.2026');
	await taper(champ(r, 'rent-0-rentAmount'), '1000');
	return r;
}

describe('LeaseForm — refus et réponse perdue (80-4c-bis, AC-5)', () => {
	it('chevauchement à la création : sous *Objet*, avec un lien vers l’autre bail, dans un nouvel onglet', async () => {
		const r = await creationPrete();
		api.createLease.mockRejectedValue({ code: 'LEASE_UNIT_OVERLAP', message: 'Cet objet est déjà loué à Martin.', status: 409, details: { leaseId: 12 } });
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(r.container.querySelector('#lease-f-unitId-error')?.textContent).toContain('déjà loué à Martin'));
		const lien = r.getByTestId('lease-overlap-link');
		expect(lien.getAttribute('href')).toBe('/leases/12');
		expect(lien.getAttribute('target')).toBe('_blank');
		expect(lien.getAttribute('rel')).toBe('noopener');
		expect(lien.textContent).toContain('nouvel onglet');
		expect(document.activeElement).toBe(champ(r, 'unitId'));
		expect(r.onFailure).not.toHaveBeenCalled();
		expect(api.createLease.mock.calls[0][0]).toMatchObject({ contactId: 4, unitId: 6 });
	});

	it('chevauchement au PUT : rendu à la page, avec le bail en conflit', async () => {
		const r = await monter({ lease: lease() });
		api.updateLease.mockRejectedValue({ code: 'LEASE_UNIT_OVERLAP', message: 'Déjà loué.', status: 409, details: { leaseId: 12 } });
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(r.onFailure).toHaveBeenCalledWith({ message: 'Déjà loué.', reload: 'aucun', overlapLeaseId: 12 }));
	});

	it('réponse perdue : dite comme telle, *Recharger* offert sur une fiche existante, saisie gardée', async () => {
		const r = await monter({ lease: lease() });
		await taper(champ(r, 'remark'), 'Neuf');
		api.updateLease.mockRejectedValue({ code: 'NETWORK_ERROR', message: 'Réseau', status: 0 });
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(r.onFailure).toHaveBeenCalled());
		expect(r.onFailure.mock.calls[0][0]).toMatchObject({ reload: 'invite', message: expect.stringContaining('a peut-être été enregistrée') });
		expect(champ(r, 'remark').value).toBe('Neuf');
	});
});

describe('LeaseForm — montants datés et facturation (80-4c-bis, AC-3, AC-4)', () => {
	it('deux régimes offerts, ni forfait ni acompte ; la phrase du régime choisi ; une ligne ajoutée le reprend', async () => {
		const r = await monter({ lease: lease() });
		expect(options(r, 'rent-0-chargesRegime')).toEqual(['Comprises dans le loyer', 'Au décompte, sans acompte']);
		expect(r.getByTestId('lease-rent-row-0').textContent).toContain('Rien n’est facturé à part');
		await choisir(r, 'rent-0-chargesRegime', 'Au décompte, sans acompte');
		expect(r.getByTestId('lease-rent-row-0').textContent).toContain('Kesh n’établit pas encore ce décompte');
		await fireEvent.click(r.getByTestId('lease-rent-add'));
		expect((r.container.querySelector('#lease-f-rent-1-chargesRegime') as HTMLSelectElement).selectedOptions[0].textContent?.trim()).toBe('Au décompte, sans acompte');
	});

	it('ancrage caché en mensuel ; janvier proposé ; ses mois dits ; gardé au retour à « Mensuelle »', async () => {
		const r = await monter({ lease: lease() });
		expect(options(r, 'billingMonths')).toEqual(['Mensuelle', 'Trimestrielle', 'Semestrielle', 'Annuelle']);
		expect(champ(r, 'billingAnchorMonth')).toBeNull();
		await choisir(r, 'billingMonths', 'Trimestrielle');
		expect(r.container.textContent).toContain('Kesh facture en janvier, avril, juillet et octobre.');
		await choisir(r, 'billingAnchorMonth', 'février');
		expect(r.container.textContent).toContain('Kesh facture en février, mai, août et novembre.');
		await choisir(r, 'billingMonths', 'Mensuelle');
		expect(champ(r, 'billingAnchorMonth')).toBeNull();
		await fireEvent.click(champ(r, 'standingOrder'));
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		expect(api.updateLease.mock.calls[0][1]).toMatchObject({ billingMonths: 1, billingAnchorMonth: 2, standingOrder: true });
	});
});

describe('LeaseForm — personnes du bail (116-3)', () => {
	const PERSONNES = [
		{ contactId: 11, name: 'Anne Cotitulaire', role: 'tenant' as const, active: true },
		{ contactId: 12, name: 'Bruno Garant', role: 'guarantor' as const, active: false },
		{ contactId: 13, name: 'Carla Occupante', role: 'occupant' as const, active: true }
	];
	const REFUS = (partyIndex: number) => ({
		status: 400,
		code: 'LEASE_PARTY_IS_TENANT',
		message: 'Cette personne est déjà le destinataire des factures.',
		details: { field: 'contactId', partyIndex }
	});

	it('une ligne par personne, le destinataire nommé, la pastille du seul contact archivé', async () => {
		const r = await monter({ lease: lease({ parties: PERSONNES, familyHome: true, jointLiability: true }) });
		expect(r.getByTestId('lease-party-recipient').textContent).toBe('Dupont');
		expect([0, 1, 2].map((i) => champ(r, `party-${i}-contact`).value)).toEqual(PERSONNES.map((p) => p.name));
		expect([0, 1, 2].map((i) => champ(r, `party-${i}-role`).value)).toEqual(PERSONNES.map((p) => p.role));
		expect(r.container.querySelectorAll('[data-testid^="lease-party-archived-"]')).toHaveLength(1);
		expect(r.getByTestId('lease-party-archived-1').textContent).toContain('Archivé');
		expect(champ(r, 'familyHome').checked).toBe(true);
		const solidarite = r.container.querySelector('#lease-f-jointLiability') as HTMLSelectElement;
		expect(solidarite.selectedOptions[0].textContent).toBe('Oui');
	});

	it('ajouter, choisir un contact et un rôle, régler les aide-mémoire : le corps les porte', async () => {
		api.listContacts.mockResolvedValue({
			items: [{ id: 21, name: 'Dora Conjointe', active: true, ideNumber: null }],
			total: 1,
			limit: 50,
			offset: 0
		});
		const r = await monter({ lease: lease() });
		expect(champ(r, 'party-0-contact')).toBeNull();
		await fireEvent.click(r.getByTestId('lease-party-add'));
		await fireEvent.focus(champ(r, 'party-0-contact'));
		await fireEvent.mouseDown(await r.findByText('Dora Conjointe'), { button: 0 });
		await choisir(r, 'party-0-role', 'Conjoint ou partenaire');
		await fireEvent.click(champ(r, 'familyHome'));
		await choisir(r, 'jointLiability', 'Non');
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		expect(api.updateLease.mock.calls[0][1]).toMatchObject({
			parties: [{ contactId: 21, role: 'spouse' }],
			familyHome: true,
			jointLiability: false
		});
	});

	it('une ligne sans contact bloque l’envoi, message sous la ligne', async () => {
		const r = await monter({ lease: lease() });
		await fireEvent.click(r.getByTestId('lease-party-add'));
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() =>
			expect(r.container.querySelector('#lease-f-party-0-contact-error')?.textContent).toContain('obligatoire')
		);
		expect(api.updateLease).not.toHaveBeenCalled();
	});

	it('un refus du serveur se place sur sa ligne ; retirer une ligne efface les refus et garde les autres', async () => {
		api.updateLease.mockRejectedValueOnce(REFUS(1));
		const r = await monter({ lease: lease({ parties: PERSONNES }) });
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() =>
			expect(r.container.querySelector('#lease-f-party-1-contact-error')?.textContent).toContain('destinataire')
		);
		expect(r.container.querySelector('#lease-f-party-0-contact-error')).toBeNull();
		expect(document.activeElement).toBe(champ(r, 'party-1-contact'));
		// Le focus n'ouvre pas la liste des contacts : elle couvrirait le message.
		expect(r.queryByRole('listbox')).toBeNull();
		await fireEvent.click(r.getByTestId('lease-party-remove-0'));
		await waitFor(() => expect(champ(r, 'party-0-contact').value).toBe('Bruno Garant'));
		expect(r.container.querySelector('[id^="lease-f-party-"][id$="-error"]')).toBeNull();
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(2));
		expect(api.updateLease.mock.calls[1][1].parties).toEqual([
			{ contactId: 12, role: 'guarantor' },
			{ contactId: 13, role: 'occupant' }
		]);
	});

	it('clavier : après Ajouter, le focus est au contact de la ligne neuve ; après Retirer, à Ajouter', async () => {
		const r = await monter({ lease: lease({ parties: PERSONNES }) });
		await fireEvent.click(r.getByTestId('lease-party-add'));
		await waitFor(() => expect(document.activeElement).toBe(champ(r, 'party-3-contact')));
		await fireEvent.click(r.getByTestId('lease-party-remove-1'));
		await waitFor(() => expect(document.activeElement).toBe(r.getByTestId('lease-party-add')));
	});

	it('à vingt personnes, on n’en ajoute plus', async () => {
		const vingt = Array.from({ length: 20 }, (_, i) => ({ ...PERSONNES[0], contactId: 100 + i, name: `P${i}` }));
		const r = await monter({ lease: lease({ parties: vingt }) });
		expect((r.getByTestId('lease-party-add') as HTMLButtonElement).disabled).toBe(true);
		await fireEvent.click(r.getByTestId('lease-party-remove-19'));
		await waitFor(() => expect((r.getByTestId('lease-party-add') as HTMLButtonElement).disabled).toBe(false));
		// Le bouton redevient actif avant de recevoir le focus.
		await waitFor(() => expect(document.activeElement).toBe(r.getByTestId('lease-party-add')));
	});

	it('lecture seule : les personnes se lisent, ni Ajouter ni Retirer', async () => {
		const r = await monter({ lease: lease({ parties: PERSONNES }), readonly: true });
		expect(champ(r, 'party-2-contact').value).toBe('Carla Occupante');
		expect(champ(r, 'party-2-contact').closest('fieldset')?.disabled).toBe(true);
		expect(r.queryByTestId('lease-party-add')).toBeNull();
		expect(r.container.querySelectorAll('[data-testid^="lease-party-remove-"]')).toHaveLength(0);
	});
});

describe('LeaseForm — les montants (80-3, #2237)', () => {
	const REFUS: Record<string, RegExp> = {
		'1.250': /Montant ambigu/,
		abc: /Saisissez un montant en francs/,
		'-5': /supérieur à zéro/
	};
	it.each(['rent-0-rentAmount', 'depositAmount'])('%s : à droite, réécrit à la sortie, laissé tel quel si la saisie n’est pas claire', async (cle) => {
		const r = await monter({ lease: lease({ depositHeld: true }) });
		const el = champ(r, cle);
		expect(el.classList.contains('text-right')).toBe(true);
		for (const [saisie, attendu] of [['1250', '1’250.00'], ['1250.5', '1’250.50'], [' 1250 ', '1’250.00']]) {
			await taperPuisSortir(el, saisie);
			expect(el.value).toBe(attendu);
		}
		for (const saisie of ['1.250', 'abc', '-5', '12.3456', '']) {
			await taperPuisSortir(el, saisie);
			expect(el.value).toBe(saisie);
		}
	});

	it.each(Object.keys(REFUS))('%s : le message d’aujourd’hui à l’envoi, saisie intacte', async (saisie) => {
		const r = await monter({ lease: lease() });
		await taperPuisSortir(champ(r, 'rent-0-rentAmount'), saisie);
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(r.getByTestId('lease-error-rent-0-rentAmount').textContent).toMatch(REFUS[saisie]));
		// L'icône des autres champs (charte AC4).
		expect(r.getByTestId('lease-error-rent-0-rentAmount').querySelector('svg[aria-hidden="true"]')).not.toBeNull();
		expect(champ(r, 'rent-0-rentAmount').value).toBe(saisie);
		expect(api.updateLease).not.toHaveBeenCalled();
	});

	it('le corps envoyé est le même pour « 1’250.00 » et « 1250.00 »', async () => {
		const corps: unknown[] = [];
		for (const saisie of ['1’250.00', '1250.00']) {
			const r = await monter({ lease: lease({ depositHeld: true, depositAmount: '3000.00' }) });
			await taper(champ(r, 'rent-0-rentAmount'), saisie);
			await fireEvent.click(r.getByTestId('lease-save'));
			await waitFor(() => expect(r.onSaved).toHaveBeenCalled());
			corps.push(api.updateLease.mock.calls.at(-1)?.[1]);
			cleanup();
		}
		expect(corps[0]).toEqual(corps[1]);
		expect(corps[0]).toMatchObject({ depositAmount: '3000.00', amounts: [{ rentAmount: '1250.00' }] });
	});

	it('ouvrir, traverser les deux montants, partir : rien n’est retenu (AC 8)', async () => {
		const r = await monter({ lease: lease({ depositHeld: true, depositAmount: '3000.0000' }) });
		for (const cle of ['rent-0-rentAmount', 'depositAmount']) {
			champ(r, cle).focus();
			await fireEvent.blur(champ(r, cle));
		}
		expect([champ(r, 'rent-0-rentAmount').value, champ(r, 'depositAmount').value]).toEqual(['1’000.00', '3’000.00']);
		expect(naviguer()).not.toHaveBeenCalled();
	});
});

describe('LeaseForm — avis du code TVA et toasts (80-3, #2242, #2243)', () => {
	it('l’avis est un `Notice` de ton « attention », au même texte', async () => {
		const r = await monter({ lease: lease({ vatCodeId: 7, vatCodeIssue: 'inactive' }) });
		const avis = r.getByTestId('lease-vat-code-issue');
		expect(avis.getAttribute('data-tone')).toBe('attention');
		expect(avis.getAttribute('role')).toBe('status');
		expect(avis.textContent).toContain('est désactivé');
	});

	it('l’enregistrement et la création nomment le locataire et l’objet rendus par le serveur', async () => {
		vi.mocked(notifySuccess).mockClear();
		const r = await monter({ lease: lease() });
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(notifySuccess).toHaveBeenCalledWith('Bail de Dupont — Tilleuls, Studio enregistré.'));
		cleanup();
		const s = await creationPrete();
		api.createLease.mockResolvedValue(lease({ contact: { id: 4, name: 'Dupont-Neuf' } }));
		await fireEvent.click(s.getByTestId('lease-save'));
		await waitFor(() => expect(notifySuccess).toHaveBeenLastCalledWith('Bail de Dupont-Neuf — Tilleuls, Studio créé.'));
	});
});

describe('LeaseForm — Ctrl+S (80-3, #2238)', () => {
	/** Ce que la coque émet sur Ctrl+S (`routes/(app)/+layout.svelte`). */
	const ctrlS = () => window.dispatchEvent(new CustomEvent('kesh:save'));
	/** Une réponse que le test tient. */
	function enAttente() {
		let finir: (v: LeaseResponse) => void = () => {};
		let refuser: (e: unknown) => void = () => {};
		const promesse = new Promise<LeaseResponse>((res, rej) => ((finir = res), (refuser = rej)));
		return { promesse, finir: (v: LeaseResponse) => finir(v), refuser: (e: unknown) => refuser(e) };
	}

	it('fiche : un envoi, avec la saisie du champ encore actif ; deux pressions, un seul appel', async () => {
		const attente = enAttente();
		api.updateLease.mockReturnValue(attente.promesse);
		const r = await monter({ lease: lease() });
		const loyer = champ(r, 'rent-0-rentAmount');
		loyer.focus();
		await taper(loyer, '1250');
		ctrlS();
		ctrlS();
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		expect(api.updateLease.mock.calls[0][1]).toMatchObject({ amounts: [{ rentAmount: '1250.00' }] });
		attente.finir(lease());
		await waitFor(() => expect(r.onSaved).toHaveBeenCalledTimes(1));
		expect(api.updateLease).toHaveBeenCalledTimes(1);
	});

	it('création : un seul bail, même pressé de nouveau avant le départ vers la fiche', async () => {
		const r = await creationPrete();
		ctrlS();
		await waitFor(() => expect(r.onSaved).toHaveBeenCalledTimes(1));
		ctrlS();
		await new Promise((f) => setTimeout(f));
		expect(api.createLease).toHaveBeenCalledTimes(1);
	});

	it('mêmes contrôles et mêmes messages que le bouton ; le focus va au champ fautif', async () => {
		const r = await monter({ lease: lease() });
		await taper(champ(r, 'rent-0-rentAmount'), '1.250');
		champ(r, 'remark').focus();
		ctrlS();
		await waitFor(() => expect(r.getByTestId('lease-error-rent-0-rentAmount').textContent).toMatch(/Montant ambigu/));
		expect(document.activeElement).toBe(champ(r, 'rent-0-rentAmount'));
		expect(api.updateLease).not.toHaveBeenCalled();
	});

	it('lecture seule (Consultation, bail archivé) : aucun appel, rien n’est écrit', async () => {
		const r = await monter({ lease: lease(), readonly: true });
		// Arrêté au raccourci même, avant la perte du focus : l'envoi a sa propre garde, qui masquerait la sienne.
		const envoi = vi.spyOn(HTMLFormElement.prototype, 'requestSubmit');
		ctrlS();
		await new Promise((f) => setTimeout(f));
		expect(envoi).not.toHaveBeenCalled();
		envoi.mockRestore();
		expect(api.updateLease).not.toHaveBeenCalled();
		expect(r.onSaved).not.toHaveBeenCalled();
	});

	it.each(['dialog', 'alertdialog'])('sous une fenêtre ouverte (%s) : aucun appel, le champ garde son focus et son texte', async (role) => {
		const r = await monter({ lease: lease() });
		const compte = champ(r, 'rentAccountId');
		compte.focus();
		await taper(compte, 'texte en cours');
		const fenetre = document.createElement('div');
		fenetre.setAttribute('role', role);
		document.body.append(fenetre);
		try {
			ctrlS();
			await new Promise((f) => setTimeout(f));
			expect(api.updateLease).not.toHaveBeenCalled();
			expect(document.activeElement).toBe(compte);
			expect(compte.value).toBe('texte en cours');
		} finally {
			fenetre.remove();
		}
		// Sonde positive : fenêtre fermée, le même geste envoie.
		ctrlS();
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
	});

	it('pendant un envoi : le champ où l’on tape garde son focus et son texte', async () => {
		const attente = enAttente();
		api.updateLease.mockReturnValue(attente.promesse);
		const r = await monter({ lease: lease() });
		ctrlS();
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		const compte = champ(r, 'rentAccountId');
		compte.focus();
		await taper(compte, 'texte en cours');
		ctrlS();
		expect(document.activeElement).toBe(compte);
		expect(compte.value).toBe('texte en cours');
		expect(api.updateLease).toHaveBeenCalledTimes(1);
		attente.finir(lease());
		await waitFor(() => expect(r.onSaved).toHaveBeenCalled());
	});

	it('refus général : le focus revient au champ quitté ; refus d’un champ : il va à ce champ', async () => {
		const r = await monter({ lease: lease() });
		const remarque = champ(r, 'remark');
		api.updateLease.mockRejectedValueOnce(new Error('panne'));
		remarque.focus();
		ctrlS();
		await waitFor(() => expect(r.onFailure).toHaveBeenCalledTimes(1));
		await waitFor(() => expect(document.activeElement).toBe(remarque));

		api.updateLease.mockRejectedValueOnce({ code: 'LEASE_END_BEFORE_START', message: 'La fin précède.', status: 400 });
		ctrlS();
		await waitFor(() => expect(document.activeElement).toBe(champ(r, 'endDate')));
		expect(r.onFailure).toHaveBeenCalledTimes(1);
	});

	it('refus général après que l’on a repris la saisie ailleurs : le focus n’est pas volé', async () => {
		const attente = enAttente();
		api.updateLease.mockReturnValue(attente.promesse);
		const r = await monter({ lease: lease() });
		champ(r, 'remark').focus();
		ctrlS();
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		champ(r, 'dueTerms').focus();
		attente.refuser(new Error('panne'));
		await waitFor(() => expect(r.onFailure).toHaveBeenCalledTimes(1));
		await new Promise((f) => setTimeout(f));
		expect(document.activeElement).toBe(champ(r, 'dueTerms'));
	});

	it('après avoir quitté la fiche, plus rien n’est envoyé', async () => {
		const retrait = vi.spyOn(window, 'removeEventListener');
		const r = await monter({ lease: lease() });
		r.unmount();
		expect(retrait.mock.calls.some(([nom]) => nom === 'kesh:save')).toBe(true);
		retrait.mockRestore();
		ctrlS();
		await new Promise((f) => setTimeout(f));
		expect(api.updateLease).not.toHaveBeenCalled();
	});
});
