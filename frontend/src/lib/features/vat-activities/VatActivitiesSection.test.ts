/**
 * Story 86-2 (AC-1 à AC-9, AC-18 ; M3, M5, M9, M10) — la section des activités de *Paramètres →
 * TVA* : états, fenêtre d'activité, confirmations, panneaux du taux et de la proposition (un seul
 * ouvert à la fois, focus porté par `PagePanel`), refus, avertissements, compte rendu, adresse.
 *
 * ⛔ `isApiError` n'est pas simulé : une erreur simulée porte `code` ET `status`.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor, cleanup } from '@testing-library/svelte';
import { tick } from 'svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

const { api, codesApi, notify, nav } = vi.hoisted(() => ({
	api: {
		listVatActivities: vi.fn(),
		getVatActivity: vi.fn(),
		createVatActivity: vi.fn(),
		updateVatActivity: vi.fn(),
		deleteVatActivity: vi.fn(),
		listNetRates: vi.fn(),
		putNetRate: vi.fn(),
		deleteNetRate: vi.fn(),
		getCodeProposal: vi.fn(),
		confirmCodes: vi.fn(),
		// Story 86-3 : le panneau des parts, monté dans la zone réservée, lit sa route.
		getVatActivityShares: vi.fn(() => new Promise(() => {})),
	},
	codesApi: { listVatCodes: vi.fn() },
	notify: { notifySuccess: vi.fn(), notifyError: vi.fn() },
	nav: { goto: vi.fn() },
}));
vi.mock('./vat-activities.api', () => api);
vi.mock('$lib/features/vat-codes/vat-codes.api', () => codesApi);
vi.mock('$lib/shared/utils/notify', () => notify);
vi.mock('$app/navigation', () => nav);

import VatActivitiesSection from './VatActivitiesSection.svelte';
import { reinitialiserActivites } from './vat-activities-store.svelte';
import type { CodeProposal, VatActivity, VatNetRateWithWarnings } from './vat-activities.types';
import type { VatYear } from '$lib/features/vat-settings/vat-settings.types';

function activite(over: Partial<VatActivity> = {}): VatActivity {
	return {
		id: 7,
		activityNumber: '12345',
		label: 'Conseil',
		active: true,
		inUse: false,
		version: 3,
		createdAt: '2026-01-01T00:00:00',
		updatedAt: '2026-01-01T00:00:00',
		...over,
	};
}

function tauxNet(over: Partial<VatNetRateWithWarnings> = {}): VatNetRateWithWarnings {
	return {
		id: 1,
		activityId: 7,
		year: 2026,
		method: 'net_tax_rate',
		rate: '7.80',
		ownRate: true,
		grantedOn: null,
		afcReference: null,
		version: 2,
		createdAt: '',
		updatedAt: '',
		warnings: [],
		...over,
	};
}

const ANNEES: VatYear[] = [
	{
		year: 2026,
		method: 'net_tax_rate',
		periodicity: 'yearly',
		consideration: 'agreed',
		receivedAuthorizedOn: null,
		afcReference: null,
		pricesIncludeVat: false,
		roundPayableTo5ct: false,
		version: 0,
		registration: 'full',
	} as VatYear,
];

const PROPOSITION: CodeProposal = {
	codes: [
		{
			code: 'ACT12345',
			label: 'Ventes — Conseil',
			kind: 'sale',
			rateCategory: 'normal',
			methods: ['net_tax_rate', 'flat_rate'],
			activityId: 7,
			selected: true,
			codeTaken: false,
			equivalences: [{ method: 'effective', equivalentCodeId: 10 }],
			reverseEquivalences: [{ codeId: 10, method: 'net_tax_rate' }],
			equivalenceCandidates: [],
			existingEquivalences: [],
		},
		{
			code: 'ACT12345RED',
			label: 'Ventes — Conseil (réduit)',
			kind: 'sale',
			rateCategory: 'reduced',
			methods: ['net_tax_rate', 'flat_rate'],
			activityId: 7,
			selected: false,
			codeTaken: false,
			equivalences: [{ method: 'effective', equivalentCodeId: 11 }],
			reverseEquivalences: [],
			equivalenceCandidates: [],
			existingEquivalences: [{ codeId: 11, method: 'net_tax_rate' }],
		},
		{
			code: 'ACT12345HEB',
			label: 'Ventes — Conseil (spécial)',
			kind: 'sale',
			rateCategory: 'special',
			methods: ['net_tax_rate', 'flat_rate'],
			activityId: 7,
			selected: false,
			codeTaken: true,
			equivalences: [],
			reverseEquivalences: [],
			equivalenceCandidates: [12, 13],
			existingEquivalences: [],
		},
	],
};

const q = (id: string) => document.querySelector(`[data-testid="${id}"]`) as HTMLElement | null;
/** Le champ `champ` est relié, pour un lecteur d'écran, à son message `message` présent à l'écran. */
function relie(champ: string, message: string): void {
	expect(q(message)!.id).toBe(message);
	expect((q(champ)!.getAttribute('aria-describedby') ?? '').split(' ')).toContain(message);
}
const tous = (id: string) => Array.from(document.querySelectorAll(`[data-testid="${id}"]`)) as HTMLInputElement[];
const ecritures = () =>
	[api.createVatActivity, api.updateVatActivity, api.deleteVatActivity, api.putNetRate, api.deleteNetRate, api.confirmCodes]
		.map((f) => f.mock.calls.length)
		.reduce((a, b) => a + b, 0);

async function monter(liste: VatActivity[] = [activite()], rates: VatNetRateWithWarnings[] = []) {
	api.listVatActivities.mockResolvedValue(liste);
	api.listNetRates.mockResolvedValue(rates);
	render(VatActivitiesSection, { years: ANNEES });
	if (liste.length > 0) await waitFor(() => expect(q('vat-activities-table')).not.toBeNull());
	else await waitFor(() => expect(q('vat-activities-empty')).not.toBeNull());
	await tick();
}

beforeEach(() => {
	reinitialiserActivites();
	vi.clearAllMocks();
	for (const f of Object.values(api)) f.mockReset();
	codesApi.listVatCodes.mockResolvedValue([
		{ id: 10, code: 'TVA' },
		{ id: 11, code: 'TVARED' },
	]);
	window.history.replaceState(null, '', '/settings/vat');
});
afterEach(() => cleanup());

describe('section — états (AC-1, AC-2)', () => {
	it('chargement, puis liste ; phrase d’aide ; zone des parts', async () => {
		let resoudre: (v: VatActivity[]) => void = () => {};
		api.listVatActivities.mockImplementation(() => new Promise((r) => (resoudre = r)));
		api.listNetRates.mockResolvedValue([]);
		render(VatActivitiesSection, { years: ANNEES });
		expect(q('vat-activities-loading')).not.toBeNull();
		expect(q('vat-activities-help')!.textContent).toContain('TDFN');
		expect(q('vat-activities-shares-slot')).not.toBeNull();
		resoudre([activite()]);
		await waitFor(() => expect(q('vat-activities-row')).not.toBeNull());
		expect(q('vat-activities-row')!.getAttribute('data-activity-number')).toBe('12345');
		expect(q('vat-activities-section')!.id).toBe('vat-activities');
	});

	it('erreur de chargement : message et Réessayer, jamais une liste vide', async () => {
		api.listVatActivities.mockRejectedValueOnce({ code: 'X', status: 500, message: 'panne' }).mockResolvedValue([activite()]);
		api.listNetRates.mockResolvedValue([]);
		render(VatActivitiesSection, { years: ANNEES });
		await waitFor(() => expect(q('vat-activities-load-error')).not.toBeNull());
		expect(q('vat-activities-empty')).toBeNull();
		await fireEvent.click(q('vat-activities-retry')!);
		await waitFor(() => expect(q('vat-activities-row')).not.toBeNull());
	});

	it('liste vide : « Aucune activité. » et le bouton de création, qui ouvre la fenêtre', async () => {
		await monter([]);
		expect(q('vat-activities-empty')!.textContent).toContain('Aucune activité.');
		await fireEvent.click(q('vat-activities-new')!);
		await waitFor(() => expect(q('vat-activities-dialog')).not.toBeNull());
		expect(q('vat-activities-number')).not.toBeNull();
		expect(q('vat-activities-label')).not.toBeNull();
	});

	it('triée par numéro ; inactives filtrées par défaut ; marque employée', async () => {
		await monter([
			activite({ id: 2, activityNumber: 'T0001', label: 'Technique', inUse: true }),
			activite({ id: 1, activityNumber: '20000', label: 'Commerce' }),
			activite({ id: 3, activityNumber: '10000', label: 'Ancienne', active: false }),
		]);
		expect(tous('vat-activities-row').map((r) => r.getAttribute('data-activity-number'))).toEqual(['20000', 'T0001']);
		expect(q('vat-activities-in-use')).not.toBeNull();
		await fireEvent.click(q('vat-activities-show-inactive')!);
		expect(tous('vat-activities-row').map((r) => r.getAttribute('data-activity-number'))).toEqual([
			'10000',
			'20000',
			'T0001',
		]);
	});
});

describe('fenêtre d’activité (AC-3)', () => {
	it('création : corps rogné, magasin relu, panneau de proposition ouvert (M9)', async () => {
		await monter([]);
		api.createVatActivity.mockResolvedValue({ activity: activite(), codeProposal: PROPOSITION });
		api.listVatActivities.mockResolvedValue([activite()]);
		await fireEvent.click(q('vat-activities-new')!);
		await waitFor(() => expect(q('vat-activities-number')).not.toBeNull());
		await fireEvent.input(q('vat-activities-number')!, { target: { value: ' 12345 ' } });
		await fireEvent.input(q('vat-activities-label')!, { target: { value: ' Conseil ' } });
		const avant = api.listVatActivities.mock.calls.length;
		await fireEvent.click(q('vat-activities-dialog-submit')!);
		await waitFor(() => expect(api.createVatActivity).toHaveBeenCalledWith({ activityNumber: '12345', label: 'Conseil' }));
		await waitFor(() => expect(q('vat-activities-proposal-panel')).not.toBeNull());
		expect(api.listVatActivities.mock.calls.length).toBeGreaterThan(avant);
	});

	it('validation avant l’envoi : numéro invalide signalé sous le champ, aucun appel', async () => {
		await monter([]);
		await fireEvent.click(q('vat-activities-new')!);
		await waitFor(() => expect(q('vat-activities-number')).not.toBeNull());
		await fireEvent.input(q('vat-activities-number')!, { target: { value: '1234' } });
		await fireEvent.input(q('vat-activities-label')!, { target: { value: 'X' } });
		await fireEvent.click(q('vat-activities-dialog-submit')!);
		expect(q('vat-activities-number-error')!.textContent).toContain('cinq chiffres');
		relie('vat-activities-number', 'vat-activities-number-error');
		expect(api.createVatActivity).not.toHaveBeenCalled();
	});

	it('numéro déjà pris : refus traduit sous le champ numéro, fenêtre ouverte', async () => {
		await monter([]);
		api.createVatActivity.mockRejectedValue({ code: 'VAT_ACTIVITY_DUPLICATE', status: 409, message: 'serveur' });
		await fireEvent.click(q('vat-activities-new')!);
		await waitFor(() => expect(q('vat-activities-number')).not.toBeNull());
		await fireEvent.input(q('vat-activities-number')!, { target: { value: '12345' } });
		await fireEvent.input(q('vat-activities-label')!, { target: { value: 'X' } });
		await fireEvent.click(q('vat-activities-dialog-submit')!);
		await waitFor(() => expect(q('vat-activities-number-error')!.textContent).toContain('déjà pris'));
		expect(q('vat-activities-dialog')).not.toBeNull();
	});

	it('modification : PUT plein avec version, magasin relu ; numéro figé d’une activité employée', async () => {
		await monter([activite({ inUse: true })]);
		api.updateVatActivity.mockResolvedValue(activite({ label: 'Conseil bis', version: 4 }));
		await fireEvent.click(q('vat-activities-edit')!);
		await waitFor(() => expect(q('vat-activities-number')).not.toBeNull());
		expect((q('vat-activities-number') as HTMLInputElement).disabled).toBe(true);
		await fireEvent.input(q('vat-activities-label')!, { target: { value: 'Conseil bis' } });
		const avant = api.listVatActivities.mock.calls.length;
		await fireEvent.click(q('vat-activities-dialog-submit')!);
		await waitFor(() =>
			expect(api.updateVatActivity).toHaveBeenCalledWith(7, {
				activityNumber: '12345',
				label: 'Conseil bis',
				active: true,
				version: 3,
			}),
		);
		await waitFor(() => expect(api.listVatActivities.mock.calls.length).toBeGreaterThan(avant));
	});
});

describe('désactiver, réactiver, supprimer (AC-4, M9, M10)', () => {
	it('Désactiver ouvre la fenêtre sans rien envoyer ; Annuler ferme sans PUT (M10)', async () => {
		await monter();
		await fireEvent.click(q('vat-activities-deactivate')!);
		await waitFor(() => expect(q('vat-activities-deactivate-confirm')).not.toBeNull());
		const fenetre = q('vat-activities-deactivate-confirm')!;
		expect(fenetre.getAttribute('role')).toBe('dialog');
		expect(q('vat-activities-window-title')!.textContent).toBe('Désactiver l’activité 12345 Conseil ?');
		expect(q('vat-activities-deactivate-confirm-body')!.textContent).toContain('restent actifs');
		expect(q('vat-activities-deactivate-confirm-body')!.textContent).toContain('continuent de compter les lignes');
		const boutons = Array.from(fenetre.querySelectorAll('button')).map((b) => b.getAttribute('data-testid'));
		expect(boutons.indexOf('vat-activities-window-cancel')).toBeLessThan(
			boutons.indexOf('vat-activities-deactivate-confirm-submit'),
		);
		expect(api.updateVatActivity).not.toHaveBeenCalled();
		await fireEvent.click(q('vat-activities-window-cancel')!);
		await waitFor(() => expect(q('vat-activities-deactivate-confirm')).toBeNull());
		expect(api.updateVatActivity).not.toHaveBeenCalled();
	});

	it('Désactiver confirmé : PUT plein active:false et version, avis, magasin relu (M9)', async () => {
		await monter();
		api.updateVatActivity.mockResolvedValue(activite({ active: false, version: 4 }));
		await fireEvent.click(q('vat-activities-deactivate')!);
		await waitFor(() => expect(q('vat-activities-deactivate-confirm-submit')).not.toBeNull());
		const avant = api.listVatActivities.mock.calls.length;
		await fireEvent.click(q('vat-activities-deactivate-confirm-submit')!);
		await waitFor(() =>
			expect(api.updateVatActivity).toHaveBeenCalledWith(7, {
				activityNumber: '12345',
				label: 'Conseil',
				active: false,
				version: 3,
			}),
		);
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith('Activité 12345 Conseil désactivée.'));
		expect(api.listVatActivities.mock.calls.length).toBeGreaterThan(avant);
	});

	it('409 de version au PUT confirmé : la fenêtre reste ouverte avec le refus, magasin relu', async () => {
		await monter();
		api.updateVatActivity.mockRejectedValue({ code: 'OPTIMISTIC_LOCK_CONFLICT', status: 409, message: 'Version périmée.' });
		await fireEvent.click(q('vat-activities-deactivate')!);
		await waitFor(() => expect(q('vat-activities-deactivate-confirm-submit')).not.toBeNull());
		const avant = api.listVatActivities.mock.calls.length;
		await fireEvent.click(q('vat-activities-deactivate-confirm-submit')!);
		await waitFor(() => expect(q('vat-activities-window-error')!.textContent).toContain('Version périmée.'));
		expect(q('vat-activities-deactivate-confirm')).not.toBeNull();
		expect(api.listVatActivities.mock.calls.length).toBeGreaterThan(avant);
	});

	it('Réactiver : PUT sans fenêtre, avis', async () => {
		await monter([activite({ active: false })]);
		await fireEvent.click(q('vat-activities-show-inactive')!);
		api.updateVatActivity.mockResolvedValue(activite({ version: 4 }));
		await fireEvent.click(q('vat-activities-reactivate')!);
		await waitFor(() => expect(api.updateVatActivity).toHaveBeenCalledWith(7, expect.objectContaining({ active: true, version: 3 })));
		expect(q('vat-activities-deactivate-confirm')).toBeNull();
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith('Activité 12345 Conseil réactivée.'));
	});

	it('Supprimer : DELETE avec version ; activité employée → refus, conséquence et Désactiver plutôt', async () => {
		await monter([activite({ inUse: true })]);
		expect(q('vat-activities-delete')!.getAttribute('title')).toContain('Employée');
		api.deleteVatActivity.mockRejectedValue({ code: 'VAT_ACTIVITY_IN_USE', status: 409, message: 'serveur' });
		await fireEvent.click(q('vat-activities-delete')!);
		await waitFor(() => expect(q('vat-activities-delete-confirm-submit')).not.toBeNull());
		await fireEvent.click(q('vat-activities-delete-confirm-submit')!);
		await waitFor(() => expect(api.deleteVatActivity).toHaveBeenCalledWith(7, 3));
		await waitFor(() => expect((q('vat-activities-deactivate-instead') as HTMLButtonElement | null)?.disabled).toBe(false));
		expect(q('vat-activities-window-error')!.textContent).toContain('employée par un code TVA');
		expect(q('vat-activities-deactivate-confirm-body')).not.toBeNull();
		api.updateVatActivity.mockResolvedValue(activite({ active: false, version: 4 }));
		await fireEvent.click(q('vat-activities-deactivate-instead')!);
		await waitFor(() => expect(api.updateVatActivity).toHaveBeenCalledWith(7, expect.objectContaining({ active: false })));
		await waitFor(() => expect(notify.notifySuccess).toHaveBeenCalledWith('Activité 12345 Conseil désactivée.'));
	});

	it('Supprimer réussi : magasin relu (M9)', async () => {
		await monter();
		api.deleteVatActivity.mockResolvedValue(undefined);
		await fireEvent.click(q('vat-activities-delete')!);
		await waitFor(() => expect(q('vat-activities-delete-confirm-submit')).not.toBeNull());
		const avant = api.listVatActivities.mock.calls.length;
		api.listVatActivities.mockResolvedValue([]);
		await fireEvent.click(q('vat-activities-delete-confirm-submit')!);
		await waitFor(() => expect(api.listVatActivities.mock.calls.length).toBeGreaterThan(avant));
		await waitFor(() => expect(q('vat-activities-empty')).not.toBeNull());
	});
});

describe('taux nets (AC-5, AC-6, AC-7, M5)', () => {
	it('liste : « 7,8 % » en fr-CH, méthode libellée, avertissement de méthode lu des params', async () => {
		await monter(
			[activite()],
			[
				tauxNet({
					warnings: [
						{ code: 'VAT_NET_RATE_METHOD_MISMATCH', params: { year: 2026, method: 'net_tax_rate', yearMethod: 'effective' } },
					],
				}),
			],
		);
		expect(q('vat-activities-rate-value')!.textContent).toBe('7,8 %');
		const w = q('vat-activities-rate-warning')!;
		expect(w.getAttribute('data-code')).toBe('VAT_NET_RATE_METHOD_MISMATCH');
		expect(w.textContent).toContain('Année 2026');
		expect(w.textContent).not.toContain('{ $');
	});

	it('panneau : limite annuelle écrite, focus au premier champ ; corps envoyé, taux au point, facultatifs null', async () => {
		await monter();
		await fireEvent.click(q('vat-activities-add-rate')!);
		await waitFor(() => expect(q('vat-activities-rate-panel')).not.toBeNull());
		expect(q('vat-activities-rate-annual-limit')!.textContent).toContain('toute l’année civile');
		await waitFor(() => expect(document.activeElement).toBe(q('vat-activities-rate-year')));
		await fireEvent.input(q('vat-activities-rate-year')!, { target: { value: '2026' } });
		await fireEvent.input(q('vat-activities-rate-rate')!, { target: { value: '7,8' } });
		api.putNetRate.mockResolvedValue({ netRate: tauxNet(), warnings: [] });
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() =>
			expect(api.putNetRate).toHaveBeenCalledWith(7, 2026, {
				method: 'net_tax_rate',
				rate: '7.8',
				ownRate: true,
				grantedOn: null,
				afcReference: null,
			}),
		);
		await waitFor(() => expect(q('vat-activities-rate-panel')).toBeNull());
	});

	it('taux 0 refusé avant l’envoi', async () => {
		await monter();
		await fireEvent.click(q('vat-activities-add-rate')!);
		await waitFor(() => expect(q('vat-activities-rate-rate')).not.toBeNull());
		await fireEvent.input(q('vat-activities-rate-rate')!, { target: { value: '0' } });
		await fireEvent.click(q('vat-activities-rate-submit')!);
		expect(q('vat-activities-rate-rate-error')!.textContent).toContain('strictement positif');
		relie('vat-activities-rate-rate', 'vat-activities-rate-rate-error');
		expect(api.putNetRate).not.toHaveBeenCalled();
	});

	it('modification : version envoyée, année figée', async () => {
		await monter([activite()], [tauxNet()]);
		await fireEvent.click(q('vat-activities-rate-edit')!);
		await waitFor(() => expect(q('vat-activities-rate-panel')).not.toBeNull());
		expect((q('vat-activities-rate-year') as HTMLInputElement).disabled).toBe(true);
		api.putNetRate.mockResolvedValue({ netRate: tauxNet({ version: 3 }), warnings: [] });
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(api.putNetRate).toHaveBeenCalledWith(7, 2026, expect.objectContaining({ rate: '7.80', version: 2 })));
	});

	it('réponse avec avertissement : étape d’information, texte des params, jamais un refus (M5)', async () => {
		await monter([activite()], [tauxNet()]);
		await fireEvent.click(q('vat-activities-rate-edit')!);
		await waitFor(() => expect(q('vat-activities-rate-submit')).not.toBeNull());
		api.putNetRate.mockResolvedValue({
			netRate: tauxNet(),
			warnings: [
				{ code: 'VAT_NET_RATE_METHOD_MISMATCH', params: { year: 2026, method: 'flat_rate', yearMethod: 'effective' } },
			],
		});
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(q('vat-activities-rate-info')).not.toBeNull());
		expect(q('vat-activities-rate-info-warning')!.textContent).toContain('Année 2026');
		expect(q('vat-activities-rate-error')).toBeNull();
		await fireEvent.click(q('vat-activities-rate-info-close')!);
		await waitFor(() => expect(q('vat-activities-rate-panel')).toBeNull());
	});

	it('Story 86-5a2 (AC-14) — taux changé après un dépôt : avis, année des params, aucun refus', async () => {
		await monter([activite()], [tauxNet()]);
		await fireEvent.click(q('vat-activities-rate-edit')!);
		await waitFor(() => expect(q('vat-activities-rate-submit')).not.toBeNull());
		api.putNetRate.mockResolvedValue({
			netRate: tauxNet({ rate: '6.50', version: 3 }),
			warnings: [
				{
					code: 'VAT_NET_RATE_CHANGED_AFTER_FILING',
					params: { year: 2026, vatReturnId: 41, periodStart: '2026-01-01', periodEnd: '2026-06-30' },
				},
			],
		});
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(q('vat-activities-rate-info')).not.toBeNull());
		const avis = q('vat-activities-rate-info-warning')!;
		expect(avis.getAttribute('data-code')).toBe('VAT_NET_RATE_CHANGED_AFTER_FILING');
		expect(avis.textContent).toBe(
			'Année 2026 : un décompte déposé compte déjà ce taux. Il reste tel que déposé ; l’écart se reprend par un rectificatif ou à la concordance annuelle.',
		);
		expect(q('vat-activities-rate-error')).toBeNull();
		await fireEvent.click(q('vat-activities-rate-info-close')!);
		await waitFor(() => expect(q('vat-activities-rate-panel')).toBeNull());
		// Le taux reste à la liste (l'enregistrement est fait).
		expect(q('vat-activities-rate-edit')).not.toBeNull();
	});

	it('avertissement inconnu de la table : montré par son code', async () => {
		await monter([activite()], [tauxNet()]);
		await fireEvent.click(q('vat-activities-rate-edit')!);
		await waitFor(() => expect(q('vat-activities-rate-submit')).not.toBeNull());
		api.putNetRate.mockResolvedValue({ netRate: tauxNet(), warnings: [{ code: 'VAT_UNKNOWN_WARNING_FOR_TEST', params: {} }] });
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(q('vat-activities-rate-info-warning')!.textContent).toBe('VAT_UNKNOWN_WARNING_FOR_TEST'));
	});

	it('refus TECHNICAL_MISMATCH : « 3 % », sous le taux, panneau ouvert', async () => {
		await monter([activite({ activityNumber: 'T0001' })]);
		await fireEvent.click(q('vat-activities-add-rate')!);
		await waitFor(() => expect(q('vat-activities-rate-rate')).not.toBeNull());
		await fireEvent.input(q('vat-activities-rate-rate')!, { target: { value: '7.8' } });
		api.putNetRate.mockRejectedValue({
			code: 'VAT_NET_RATE_TECHNICAL_MISMATCH',
			status: 400,
			message: 'serveur',
			details: { activityNumber: 'T0001', expectedRate: '3.00', rate: '7.80' },
		});
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(q('vat-activities-rate-rate-error')!.textContent).toContain('3 %'));
		expect(q('vat-activities-rate-panel')).not.toBeNull();
	});

	it('date de décision illisible : erreur sous le champ, rien n’est envoyé ; lisible : envoyée en AAAA-MM-JJ', async () => {
		await monter();
		await fireEvent.click(q('vat-activities-add-rate')!);
		await waitFor(() => expect(q('vat-activities-rate-rate')).not.toBeNull());
		await fireEvent.input(q('vat-activities-rate-rate')!, { target: { value: '6.2' } });
		await fireEvent.input(q('vat-activities-rate-granted-on')!, { target: { value: '31.02.2026' } });
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(q('vat-activities-rate-granted-on-error')).not.toBeNull());
		expect(q('vat-activities-rate-granted-on')!.getAttribute('aria-invalid')).toBe('true');
		relie('vat-activities-rate-granted-on', 'vat-activities-rate-granted-on-error');
		expect(api.putNetRate).not.toHaveBeenCalled();
		expect(q('vat-activities-rate-panel')).not.toBeNull();

		api.putNetRate.mockResolvedValue({ netRate: tauxNet(), warnings: [] });
		await fireEvent.input(q('vat-activities-rate-granted-on')!, { target: { value: '4.12.2026' } });
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(api.putNetRate).toHaveBeenCalledTimes(1));
		expect(api.putNetRate.mock.calls[0][2].grantedOn).toBe('2026-12-04');
	});
});

describe('proposition des codes (AC-8, AC-9, M3)', () => {
	async function ouvrirProposition() {
		await monter();
		api.getCodeProposal.mockResolvedValue(PROPOSITION);
		await fireEvent.click(q('vat-activities-propose')!);
		await waitFor(() => expect(q('vat-activities-proposal-panel')).not.toBeNull());
	}

	it('état initial lu de selected ; code pris décoché et grisé ; aucun appel d’écriture (M3)', async () => {
		await ouvrirProposition();
		const cases = tous('vat-activities-proposal-code');
		expect(cases.map((c) => c.checked)).toEqual([true, false, false]);
		expect(cases[2].disabled).toBe(true);
		expect(q('vat-activities-proposal-candidates')).not.toBeNull();
		expect(q('vat-activities-proposal-existing')!.textContent).toContain('TVARED');
		expect(tous('vat-activities-proposal-equivalence')[0].parentElement!.textContent).toContain('ACT12345 → TVA');
		expect(ecritures()).toBe(0);
		await fireEvent.click(q('vat-activities-proposal-cancel')!);
		await waitFor(() => expect(q('vat-activities-proposal-panel')).toBeNull());
		expect(ecritures()).toBe(0);
	});

	it('code décoché : ses équivalences grisées', async () => {
		await ouvrirProposition();
		await fireEvent.click(tous('vat-activities-proposal-code')[0]);
		expect(tous('vat-activities-proposal-equivalence').slice(0, 2).every((c) => c.disabled)).toBe(true);
		expect((q('vat-activities-proposal-submit') as HTMLButtonElement).disabled).toBe(true);
	});

	it('confirmation : un seul POST au corps exact, compte rendu tiré de la réponse, magasin relu (M9)', async () => {
		await ouvrirProposition();
		api.confirmCodes.mockResolvedValue({
			codes: [
				{ id: 50, code: 'ACT12345', equivalences: [] },
				{ id: 51, code: 'ACT12345RED', equivalences: [] },
			],
			updatedCodes: [{ id: 10, code: 'TVA', equivalences: [{ method: 'net_tax_rate', equivalentCodeId: 50 }] }],
		});
		const avant = api.listVatActivities.mock.calls.length;
		await fireEvent.click(q('vat-activities-proposal-submit')!);
		await waitFor(() => expect(api.confirmCodes).toHaveBeenCalledTimes(1));
		expect(api.confirmCodes).toHaveBeenCalledWith(7, {
			codes: [
				{
					code: 'ACT12345',
					label: 'Ventes — Conseil',
					rateCategory: 'normal',
					equivalences: [{ method: 'effective', equivalentCodeId: 10 }],
					reverseEquivalences: [{ codeId: 10, method: 'net_tax_rate' }],
				},
			],
		});
		await waitFor(() => expect(q('vat-activities-proposal-report')).not.toBeNull());
		expect(q('vat-activities-proposal-report')!.textContent).toContain('2 codes créés.');
		expect(q('vat-activities-proposal-attached')!.textContent).toBe('TVA rattaché à ACT12345.');
		expect(api.listVatActivities.mock.calls.length).toBeGreaterThan(avant);
	});

	it('refus : message du serveur dans le panneau, qui reste ouvert, cases telles quelles', async () => {
		await ouvrirProposition();
		api.confirmCodes.mockRejectedValue({ code: 'VAT_CODE_DUPLICATE', status: 409, message: 'Ce code existe déjà.' });
		await fireEvent.click(q('vat-activities-proposal-submit')!);
		await waitFor(() => expect(q('vat-activities-proposal-error')!.textContent).toContain('Ce code existe déjà.'));
		expect(tous('vat-activities-proposal-code').map((c) => c.checked)).toEqual([true, false, false]);
	});

	it('activité inactive : Proposer les codes désactivée, avec son infobulle', async () => {
		await monter([activite({ active: false })]);
		await fireEvent.click(q('vat-activities-show-inactive')!);
		expect((q('vat-activities-propose') as HTMLButtonElement).disabled).toBe(true);
		expect(q('vat-activities-propose-wrapper')!.getAttribute('title')).toBe('Réactivez l’activité pour proposer ses codes.');
	});

	it('proposition vide : la phrase, aucun bouton de création, « Fermer » (charte VO2)', async () => {
		await monter();
		api.getCodeProposal.mockResolvedValue({ codes: [] });
		await fireEvent.click(q('vat-activities-propose')!);
		await waitFor(() => expect(q('vat-activities-proposal-empty')).not.toBeNull());
		expect(q('vat-activities-proposal-submit')).toBeNull();
		expect(q('vat-activities-proposal-cancel')).toBeNull();
		expect(q('vat-activities-proposal-close')!.textContent?.trim()).toBe('Fermer');
	});
});

// Revue de code P1 de 86-2 : MEDIUM-1 (mise en page) et L3 (charte FO3, focus au champ fautif).
describe('revue de code P1 — passage à la ligne, focus au champ fautif', () => {
	it('la cellule de détail (taux, panneaux) passe à la ligne : whitespace-normal (MEDIUM-1)', async () => {
		await monter();
		const cellule = q('vat-activities-detail-row')!.querySelector('td')!;
		expect(cellule.className).toContain('whitespace-normal');
		expect(cellule.className).not.toMatch(/(^|\s)whitespace-nowrap(\s|$)/);
	});

	it('la cellule des avertissements d’un taux passe à la ligne (MEDIUM-1)', async () => {
		await monter([activite()], [tauxNet()]);
		expect(q('vat-activities-rate-warnings')!.className).toContain('whitespace-normal');
	});

	// Revue de code P2 : MEDIUM-1 (copie du symptôme, le libellé de l'activité) et L4, L5 (classes des
	// correctifs de la P1, jusque-là attestées par les seules captures).
	it('le libellé d’une activité passe à la ligne (128 caractères admis) (P2, MEDIUM-1)', async () => {
		await monter([activite({ label: 'L'.repeat(128) })]);
		const cellule = q('vat-activities-label-cell')!;
		expect(cellule.className).toContain('whitespace-normal');
		// Revue de code P3 (L1), corrigé à la P4 (M1) : un libellé sans espace se coupe aussi —
		// `wrap-anywhere`, seule coupure comptée dans la largeur minimale d'une colonne de tableau.
		expect(cellule.className).toContain('wrap-anywhere');
		expect(cellule.className).not.toContain('break-words');
		expect(cellule.className).not.toMatch(/(^|\s)whitespace-nowrap(\s|$)/);
	});

	it('référence d’un taux sans espace : coupée partout (P4, L1)', async () => {
		await monter([activite()], [tauxNet({ afcReference: 'R'.repeat(64) })]);
		expect(q('vat-activities-rate-reference-cell')!.className).toContain('wrap-anywhere');
	});

	it('sous-tableau des taux : méthode à la ligne et assez large, actions qui s’enroulent (P2, L4, L5)', async () => {
		await monter([activite()], [tauxNet()]);
		const methode = q('vat-activities-rate-method-cell')!;
		expect(methode.className).toContain('whitespace-normal');
		expect(methode.className).toContain('min-w-32');
		expect(q('vat-activities-rate-actions')!.className).toContain('flex-wrap');
	});

	it('panneau du taux : la liste de la méthode occupe sa colonne (P2, L4)', async () => {
		await monter();
		await fireEvent.click(q('vat-activities-add-rate')!);
		await waitFor(() => expect(q('vat-activities-rate-method')).not.toBeNull());
		expect(q('vat-activities-rate-method')!.className).toContain('w-full');
	});

	it('refus de validation de l’année : focus à l’année (P2, L3)', async () => {
		await monter();
		await fireEvent.click(q('vat-activities-add-rate')!);
		await waitFor(() => expect(q('vat-activities-rate-year')).not.toBeNull());
		await fireEvent.input(q('vat-activities-rate-year')!, { target: { value: '99' } });
		await fireEvent.input(q('vat-activities-rate-rate')!, { target: { value: '7.8' } });
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(document.activeElement).toBe(q('vat-activities-rate-year')));
	});

	it('numéro déjà pris (refus du serveur) : focus au numéro (P2, L3)', async () => {
		await monter([]);
		api.createVatActivity.mockRejectedValue({ code: 'VAT_ACTIVITY_DUPLICATE', status: 409, message: 'serveur' });
		await fireEvent.click(q('vat-activities-new')!);
		await waitFor(() => expect(q('vat-activities-number')).not.toBeNull());
		await fireEvent.input(q('vat-activities-number')!, { target: { value: '12345' } });
		await fireEvent.input(q('vat-activities-label')!, { target: { value: 'X' } });
		q('vat-activities-label')!.focus();
		await fireEvent.click(q('vat-activities-dialog-submit')!);
		await waitFor(() => expect(q('vat-activities-number-error')).not.toBeNull());
		await waitFor(() => expect(document.activeElement).toBe(q('vat-activities-number')));
	});

	it('refus de validation de l’activité : focus au numéro', async () => {
		await monter([]);
		await fireEvent.click(q('vat-activities-new')!);
		await waitFor(() => expect(q('vat-activities-number')).not.toBeNull());
		await fireEvent.input(q('vat-activities-number')!, { target: { value: '12' } });
		await fireEvent.input(q('vat-activities-label')!, { target: { value: 'X' } });
		q('vat-activities-label')!.focus();
		await fireEvent.click(q('vat-activities-dialog-submit')!);
		await waitFor(() => expect(document.activeElement).toBe(q('vat-activities-number')));
	});

	it('refus de validation du libellé : focus au libellé', async () => {
		await monter([]);
		await fireEvent.click(q('vat-activities-new')!);
		await waitFor(() => expect(q('vat-activities-number')).not.toBeNull());
		await fireEvent.input(q('vat-activities-number')!, { target: { value: '12345' } });
		await fireEvent.click(q('vat-activities-dialog-submit')!);
		await waitFor(() => expect(document.activeElement).toBe(q('vat-activities-label')));
	});

	it('refus de validation du taux : focus au taux', async () => {
		await monter();
		await fireEvent.click(q('vat-activities-add-rate')!);
		await waitFor(() => expect(q('vat-activities-rate-rate')).not.toBeNull());
		await fireEvent.input(q('vat-activities-rate-rate')!, { target: { value: '0' } });
		await fireEvent.click(q('vat-activities-rate-submit')!);
		await waitFor(() => expect(document.activeElement).toBe(q('vat-activities-rate-rate')));
	});
});

describe('un seul panneau ouvert à la fois ; adresse (C-2-17, AC-18)', () => {
	it('ouvrir la proposition ferme le panneau du taux, sans rien écrire', async () => {
		await monter();
		await fireEvent.click(q('vat-activities-add-rate')!);
		await waitFor(() => expect(q('vat-activities-rate-panel')).not.toBeNull());
		api.getCodeProposal.mockResolvedValue(PROPOSITION);
		await fireEvent.click(q('vat-activities-propose')!);
		await waitFor(() => expect(q('vat-activities-proposal-panel')).not.toBeNull());
		expect(q('vat-activities-rate-panel')).toBeNull();
		expect(ecritures()).toBe(0);
	});

	it('?activity=7&year=2026 : le panneau du taux s’ouvre, année pré-remplie, sans rien écrire', async () => {
		window.history.replaceState(null, '', '/settings/vat?activity=7&year=2026#vat-activities');
		await monter();
		await waitFor(() => expect(q('vat-activities-rate-panel')).not.toBeNull());
		expect((q('vat-activities-rate-year') as HTMLInputElement).value).toBe('2026');
		expect(ecritures()).toBe(0);
		await fireEvent.click(q('vat-activities-rate-cancel')!);
		await waitFor(() => expect(nav.goto).toHaveBeenCalledWith('/settings/vat#vat-activities', expect.anything()));
	});

	it('activité inconnue : rien ne s’ouvre', async () => {
		window.history.replaceState(null, '', '/settings/vat?activity=99&year=2026#vat-activities');
		await monter();
		await tick();
		expect(q('vat-activities-rate-panel')).toBeNull();
	});
});
