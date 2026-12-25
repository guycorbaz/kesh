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
import type { ContactResponse } from '$lib/features/contacts/contacts.types';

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
	listContacts: vi.fn()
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
		objectLabel: 'Studio',
		objectAddress: null,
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
		rentAccountId: 9,
		vatCodeId: null,
		vatCodeIssue: null,
		rents: [{ validFrom: '2026-01-01', rentAmount: '1000.00' }],
		state: 'current',
		currentRent: '1000.00',
		active: true,
		version: 2,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over
	};
}
const TENANT = { id: 4, name: 'Dupont' } as ContactResponse;
const THREE_RENTS = [
	{ validFrom: '2026-01-01', rentAmount: '1000.00' },
	{ validFrom: '2026-04-01', rentAmount: '1100.00' },
	{ validFrom: '2026-07-01', rentAmount: '1200.00' }
];

async function monter(props: { lease?: LeaseResponse | null; readonly?: boolean } = {}) {
	const onSaved = vi.fn();
	const onFailure = vi.fn();
	const r = render(LeaseForm, {
		lease: props.lease ?? null,
		tenant: props.lease ? TENANT : null,
		readonly: props.readonly ?? false,
		onSaved,
		onFailure
	});
	await waitFor(() => expect(api.fetchAccounts).toHaveBeenCalled());
	return { ...r, onSaved, onFailure };
}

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
	api.listContacts.mockResolvedValue({ items: [], total: 0, limit: 20, offset: 0 });
	api.updateLease.mockImplementation(async (_id: number, body: unknown) => ({ ...lease(), ...(body as object) }));
	api.createLease.mockImplementation(async () => lease());
	resetUnsavedChangesForTests();
	nav.before.length = 0;
	authState.login({ userId: '1', username: 'a', role: 'Admin', expiresIn: 900 }, { broadcast: false });
});
afterEach(() => cleanup());

describe('LeaseForm — les composants de la charte (80-1d, AC 1, 6, 7)', () => {
	it('aucun champ de date natif ni <select> brut (FO6, FO8)', async () => {
		const r = await monter({ lease: lease({ depositHeld: true, rents: THREE_RENTS }) });
		expect(r.container.querySelectorAll('input[type="date"]').length).toBe(0);
		expect(r.container.querySelectorAll('select').length).toBe(0);
		// Sonde positive : les six dates sont là, en champs texte.
		for (const cle of ['startDate', 'endDate', 'rent-0-validFrom', 'rent-1-validFrom', 'lastAdjustmentDate', 'depositDate']) {
			expect(champ(r, cle)?.getAttribute('type'), cle).toBe('text');
		}
	});

	it('onze facultatifs portent « (facultatif) », quatre obligatoires non ; aucun astérisque (FO2, Q7)', async () => {
		const r = await monter({ lease: lease({ depositHeld: true }) });
		const facultatifs = [
			'objectAddress',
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
		for (const cle of ['contactId', 'objectLabel', 'startDate', 'rentAccountId']) {
			expect(libelle(r, cle), cle).not.toBe('');
			expect(libelle(r, cle), cle).not.toContain('(facultatif)');
		}
		for (const l of r.container.querySelectorAll('label')) expect(l.textContent, l.outerHTML).not.toContain('*');
		expect(champ(r, 'objectLabel').getAttribute('aria-required')).toBe('true');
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
		const r = await monter({ lease: lease({ rents: THREE_RENTS }) });
		await taperPuisSortir(champ(r, 'rent-2-validFrom'), 'zz');
		await fireEvent.click(r.getByTestId('lease-rent-remove-2'));
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(api.updateLease).toHaveBeenCalledTimes(1));
		expect(api.updateLease.mock.calls[0][1].rents).toHaveLength(2);
	});

	it('trois lignes, « 1.13.2026 » en ligne 2, ligne 3 retirée : envoi refusé, message sous la ligne 2', async () => {
		const r = await monter({ lease: lease({ rents: THREE_RENTS }) });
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
			items: [{ id: 3, rentAccountId: 9, createdAt: '2026-01-01T00:00:00', contact: { id: 1, name: 'X' }, objectLabel: 'Y', active: true }],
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

	it('une modification retient la navigation ; remise à sa valeur, plus', async () => {
		const r = await monter({ lease: lease() });
		expect(naviguer()).not.toHaveBeenCalled();
		await taper(champ(r, 'objectLabel'), 'Studio modifié');
		expect(naviguer()).toHaveBeenCalled();
		resetUnsavedChangesForTests();
		await taper(champ(r, 'objectLabel'), 'Studio');
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('après l’enregistrement, la navigation passe', async () => {
		const r = await monter({ lease: lease() });
		await taper(champ(r, 'objectLabel'), 'Studio modifié');
		await fireEvent.click(r.getByTestId('lease-save'));
		await waitFor(() => expect(r.onSaved).toHaveBeenCalled());
		expect(naviguer()).not.toHaveBeenCalled();
	});

	it('fiche en lecture seule : jamais retenue', async () => {
		const r = await monter({ lease: lease(), readonly: true });
		await taper(champ(r, 'objectLabel'), 'Studio modifié');
		expect(naviguer()).not.toHaveBeenCalled();
	});
});
