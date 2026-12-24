/**
 * Story tva1-1b (#394, AC-1, AC-4) — le dialogue d'un code TVA : libellé du jeu (clé
 * résolue à l'affichage, clé d'origine renvoyée si le champ n'a pas changé), équivalences
 * (cible inactive conservée, méthode cochée qui retire l'équivalence), champs figés d'un
 * code employé, part déductible, refus avant l'envoi et refus du serveur.
 */
import { describe, it, expect, vi, afterEach, beforeEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (k: string, fallback: string, args?: Record<string, string | number>) => {
		if (k === 'vat-code-std-tva') return 'Ventes au taux normal';
		if (k === 'vat-code-std-export') return 'Exportation';
		return args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a])) : fallback;
	},
	i18nLocale: () => 'fr-CH',
}));
const createMock = vi.fn();
const updateMock = vi.fn();
vi.mock('./vat-codes.api', () => ({
	createVatCode: (...a: unknown[]) => createMock(...a),
	updateVatCode: (...a: unknown[]) => updateMock(...a),
}));

import VatCodeDialog from './VatCodeDialog.svelte';
import type { VatCodeResponse } from './vat-codes.types';

function code(over: Partial<VatCodeResponse>): VatCodeResponse {
	return {
		id: 1,
		code: 'TVA',
		label: 'vat-code-std-tva',
		kind: 'sale',
		formBox: null,
		rateCategory: 'normal',
		methods: ['effective'],
		deductiblePct: '100.00',
		active: true,
		version: 2,
		inUse: false,
		equivalences: [],
		...over,
	};
}

const C220 = code({
	id: 2,
	code: 'EXPORT',
	label: 'vat-code-std-export',
	formBox: 220,
	rateCategory: null,
	methods: ['effective', 'net_tax_rate', 'flat_rate'],
});
const OLD = code({
	id: 3,
	code: 'OLD',
	label: 'Ancien',
	formBox: 230,
	rateCategory: null,
	methods: ['effective', 'net_tax_rate', 'flat_rate'],
	active: false,
});

function ouvrir(props: Record<string, unknown>) {
	const onSaved = vi.fn();
	const onStale = vi.fn();
	const r = render(VatCodeDialog, {
		props: {
			open: true,
			code: null,
			codes: [C220, OLD],
			categories: ['normal', 'reduced', 'special'],
			onSaved,
			onStale,
			...props,
		},
	});
	return { ...r, onSaved, onStale };
}

const champ = (testId: string) => document.querySelector(`[data-testid="${testId}"]`) as HTMLInputElement;

beforeEach(() => {
	vi.resetAllMocks();
});
afterEach(() => cleanup());

describe('dialogue — création', () => {
	it('crée un code avec le texte saisi, part 100, aucune équivalence', async () => {
		createMock.mockResolvedValue(code({ id: 9 }));
		const { onSaved } = ouvrir({});
		await fireEvent.input(champ('vat-codes-field-code'), { target: { value: ' X1 ' } });
		await fireEvent.input(champ('vat-codes-field-label'), { target: { value: ' Ma vente ' } });
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(createMock).toHaveBeenCalled());
		expect(createMock).toHaveBeenCalledWith({
			code: 'X1',
			label: 'Ma vente',
			kind: 'sale',
			formBox: null,
			rateCategory: 'normal',
			methods: ['effective'],
			deductiblePct: '100',
			active: true,
			equivalences: [],
			// Story 85-6b2 (AC-3) : l'attribut d'autoliquidation est toujours envoyé.
			reverseCharge: false,
		});
		await waitFor(() => expect(onSaved).toHaveBeenCalled());
	});

	it('état actif coché à la création', () => {
		ouvrir({});
		expect(champ('vat-codes-field-active').checked).toBe(true);
	});

	it('refus avant l’envoi : code vide, aucun appel', async () => {
		ouvrir({});
		await fireEvent.input(champ('vat-codes-field-label'), { target: { value: 'L' } });
		await fireEvent.click(champ('vat-codes-save'));
		expect(champ('vat-codes-form-error').textContent).toMatch(/code/i);
		expect(createMock).not.toHaveBeenCalled();
	});

	it('refus du serveur : son message est montré', async () => {
		createMock.mockRejectedValue({
			code: 'VAT_CODE_DUPLICATE',
			message: 'Le code TVA « X1 » existe déjà dans la société.',
			status: 409,
		});
		ouvrir({});
		await fireEvent.input(champ('vat-codes-field-code'), { target: { value: 'X1' } });
		await fireEvent.input(champ('vat-codes-field-label'), { target: { value: 'L' } });
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() =>
			expect(champ('vat-codes-form-error').textContent).toContain('existe déjà'),
		);
	});

	it('part déductible : absente pour une vente, proposée pour l’impôt préalable', async () => {
		ouvrir({});
		expect(champ('vat-codes-field-deductible')).toBeNull();
		await fireEvent.change(champ('vat-codes-field-kind'), { target: { value: 'purchase' } });
		await waitFor(() => expect(champ('vat-codes-field-deductible')).not.toBeNull());
		const options = Array.from(
			(champ('vat-codes-field-form-box') as unknown as HTMLSelectElement).options,
		).map((o) => o.value);
		// Story 85-7a (C-0-17) : « aucun chiffre » pour l'achat sans impôt préalable.
		expect(options).toEqual(['400', '405', '']);
	});

	// Story 83-4a (AC-12, AC-16) — une acquisition : 400 et 405 proposés (le chiffre de sa
	// déduction), jamais « chiffre déduit du taux » ; la catégorie est montrée (exigée).
	it('acquisition : 400 et 405 proposés, catégorie montrée', async () => {
		ouvrir({});
		await fireEvent.change(champ('vat-codes-field-kind'), { target: { value: 'acquisition' } });
		await waitFor(() => expect(champ('vat-codes-field-category')).not.toBeNull());
		const select = champ('vat-codes-field-form-box') as unknown as HTMLSelectElement;
		expect(Array.from(select.options).map((o) => o.value)).toEqual(['400', '405']);
		expect(select.value).toBe('400');
		for (const o of Array.from(select.options)) {
			expect(o.textContent).not.toContain('chiffre déduit du taux à la date');
		}
		expect(champ('vat-codes-field-deductible')).not.toBeNull();
	});

	it('part déductible vidée : refusée, jamais enregistrée à 0', async () => {
		ouvrir({});
		await fireEvent.change(champ('vat-codes-field-kind'), { target: { value: 'purchase' } });
		await fireEvent.input(champ('vat-codes-field-code'), { target: { value: 'IP' } });
		await fireEvent.input(champ('vat-codes-field-label'), { target: { value: 'L' } });
		await waitFor(() => expect(champ('vat-codes-field-deductible')).not.toBeNull());
		await fireEvent.input(champ('vat-codes-field-deductible'), { target: { value: '' } });
		await fireEvent.click(champ('vat-codes-save'));
		expect(champ('vat-codes-form-error')).not.toBeNull();
		expect(createMock).not.toHaveBeenCalled();
	});

	it('part déductible à la virgule : envoyée au point', async () => {
		createMock.mockResolvedValue(code({ id: 9 }));
		ouvrir({});
		await fireEvent.change(champ('vat-codes-field-kind'), { target: { value: 'purchase' } });
		await fireEvent.input(champ('vat-codes-field-code'), { target: { value: 'IP' } });
		await fireEvent.input(champ('vat-codes-field-label'), { target: { value: 'L' } });
		await waitFor(() => expect(champ('vat-codes-field-deductible')).not.toBeNull());
		await fireEvent.input(champ('vat-codes-field-deductible'), { target: { value: '12,5' } });
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(createMock).toHaveBeenCalled());
		expect(createMock.mock.calls[0][0]).toMatchObject({
			kind: 'purchase',
			formBox: 400,
			deductiblePct: '12.5',
		});
	});
});

describe('dialogue — libellé d’un code du jeu', () => {
	it('prérempli par le texte résolu ; inchangé, la clé d’origine est renvoyée', async () => {
		updateMock.mockResolvedValue(code({}));
		ouvrir({ code: code({}) });
		expect(champ('vat-codes-field-label').value).toBe('Ventes au taux normal');
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock).toHaveBeenCalledWith(1, expect.objectContaining({ label: 'vat-code-std-tva', version: 2 }));
	});

	it('modifié, le texte libre est envoyé', async () => {
		updateMock.mockResolvedValue(code({}));
		ouvrir({ code: code({}) });
		await fireEvent.input(champ('vat-codes-field-label'), { target: { value: 'Ventes CH' } });
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock.mock.calls[0][1].label).toBe('Ventes CH');
	});
});

describe('dialogue — équivalences (sélecteur de code, Story 81-1d, AC-4)', () => {
	it('une équivalence vers une cible désactivée depuis est conservée, marquée inactive au champ fermé', async () => {
		updateMock.mockResolvedValue(code({}));
		const vn = code({ equivalences: [{ method: 'flat_rate', equivalentCodeId: 3 }] });
		ouvrir({ code: vn });
		const fld = champ('vat-codes-equivalence-flat_rate-vat-code');
		expect(fld.getAttribute('role')).toBe('combobox');
		expect(fld.value).toMatch(/\(OLD · 230\) \(inactif\)$/);
		// Liste ouverte : la cible relue reste offerte, marquée.
		await fireEvent.click(fld);
		expect(champ('vat-codes-equivalence-flat_rate-vat-code-option-OLD').textContent).toMatch(/inactif/);
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock.mock.calls[0][1].equivalences).toEqual([
			{ method: 'flat_rate', equivalentCodeId: 3 },
		]);
	});

	it('candidats : codes actifs valides pour la méthode, autres que le code ; « Aucune » en tête', async () => {
		ouvrir({ code: code({}) });
		await fireEvent.click(champ('vat-codes-equivalence-net_tax_rate-vat-code'));
		const ids = Array.from(
			document.querySelectorAll('#vat-codes-equivalence-net_tax_rate-vat-code-listbox [role="option"]'),
		).map((o) => o.getAttribute('data-testid'));
		expect(ids).toEqual([
			'vat-codes-equivalence-net_tax_rate-vat-code-none',
			'vat-codes-equivalence-net_tax_rate-vat-code-option-EXPORT',
		]);
	});

	it('un équivalent choisi à la souris dans le dialogue part à l’enregistrement', async () => {
		updateMock.mockResolvedValue(code({}));
		ouvrir({ code: code({}) });
		await fireEvent.click(champ('vat-codes-equivalence-net_tax_rate-vat-code'));
		await fireEvent.mouseDown(champ('vat-codes-equivalence-net_tax_rate-vat-code-option-EXPORT'));
		expect(champ('vat-codes-equivalence-net_tax_rate-vat-code').value).toBe('Exportation (EXPORT · 220)');
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock.mock.calls[0][1].equivalences).toEqual([
			{ method: 'net_tax_rate', equivalentCodeId: 2 },
		]);
	});

	it('cocher la méthode retire son équivalence', async () => {
		updateMock.mockResolvedValue(code({}));
		const vn = code({ equivalences: [{ method: 'flat_rate', equivalentCodeId: 2 }] });
		ouvrir({ code: vn });
		// Preuve positive : le sélecteur existe avant l'action (l'assertion négative n'est pas muette).
		expect(champ('vat-codes-equivalence-flat_rate-vat-code')).not.toBeNull();
		await fireEvent.click(champ('vat-codes-method-flat_rate'));
		expect(champ('vat-codes-equivalence-flat_rate-vat-code')).toBeNull();
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock.mock.calls[0][1]).toMatchObject({
			methods: ['effective', 'flat_rate'],
			equivalences: [],
		});
	});
});

describe('dialogue — code employé', () => {
	it('genre, chiffre, catégorie et méthodes en lecture seule, avec la raison', () => {
		ouvrir({ code: code({ ...C220, inUse: true }) });
		for (const id of [
			'vat-codes-field-kind',
			'vat-codes-field-form-box',
			'vat-codes-method-effective',
			'vat-codes-method-net_tax_rate',
			'vat-codes-method-flat_rate',
		]) {
			expect(champ(id).disabled, id).toBe(true);
		}
		expect(champ('vat-codes-frozen-reason')).not.toBeNull();
		expect(champ('vat-codes-field-code').disabled).toBe(false);
		expect(champ('vat-codes-field-label').disabled).toBe(false);
		expect(champ('vat-codes-field-active').disabled).toBe(false);
	});

	it('valeur courante : un chiffre hors tableau posé hors de l’écran reste montré', () => {
		ouvrir({ code: code({ id: 5, code: 'T', label: 'T', formBox: 999, rateCategory: null }) });
		const select = champ('vat-codes-field-form-box') as unknown as HTMLSelectElement;
		expect(select.value).toBe('999');
	});

	it('conflit de version : le parent recharge', async () => {
		updateMock.mockRejectedValue({
			code: 'OPTIMISTIC_LOCK_CONFLICT',
			message: 'modifié entre-temps',
			status: 409,
		});
		const { onStale } = ouvrir({ code: code({}) });
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(onStale).toHaveBeenCalledWith('modifié entre-temps'));
	});

	it('code supprimé entre-temps (404) : le parent recharge', async () => {
		updateMock.mockRejectedValue({ code: 'NOT_FOUND', message: 'introuvable', status: 404 });
		const { onStale } = ouvrir({ code: code({}) });
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(onStale).toHaveBeenCalledWith('introuvable'));
	});
});

// Story 85-6b2 (AC-3) — la case « Autoliquidation par le preneur » du dialogue : toujours montrée,
// active seulement pour une vente sans catégorie aux chiffres 220 et 221, décochée d'office quand
// le genre ou le chiffre la rendent inadmissible, modifiable pour un code employé ; l'attribut est
// toujours envoyé, à la création comme à la modification.
describe('dialogue — autoliquidation par le preneur', () => {
	const caseRc = () => champ('vat-codes-field-reverse-charge');
	const aide = () => document.querySelector('[data-testid="vat-codes-reverse-charge-hint"]');
	const chiffre = (v: string) =>
		fireEvent.change(champ('vat-codes-field-form-box'), { target: { value: v } });

	it('création : montrée, inactive pour une vente imposable, avec l’aide qui dit pourquoi', () => {
		ouvrir({});
		expect(caseRc()).not.toBeNull();
		expect(caseRc().disabled).toBe(true);
		expect(caseRc().checked).toBe(false);
		expect(aide()?.textContent).toContain('220 et 221');
	});

	it('création à 221 : active, cochée puis envoyée `true`', async () => {
		createMock.mockResolvedValue(code({ id: 9 }));
		ouvrir({});
		await chiffre('221');
		expect(caseRc().disabled).toBe(false);
		expect(aide()).toBeNull();
		await fireEvent.click(caseRc());
		await fireEvent.input(champ('vat-codes-field-code'), { target: { value: 'UE' } });
		await fireEvent.input(champ('vat-codes-field-label'), { target: { value: 'Services UE' } });
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(createMock).toHaveBeenCalled());
		expect(createMock.mock.calls[0][0]).toMatchObject({ formBox: 221, rateCategory: null, reverseCharge: true });
	});

	it('chiffre ou genre devenus inadmissibles : décochée d’office et inactive', async () => {
		ouvrir({});
		await chiffre('220');
		await fireEvent.click(caseRc());
		expect(caseRc().checked).toBe(true);
		await chiffre('225');
		expect(caseRc().checked).toBe(false);
		expect(caseRc().disabled).toBe(true);
		await chiffre('221');
		await fireEvent.click(caseRc());
		expect(caseRc().checked).toBe(true);
		await fireEvent.change(champ('vat-codes-field-kind'), { target: { value: 'outside' } });
		expect(caseRc().checked).toBe(false);
		expect(caseRc().disabled).toBe(true);
	});

	it('modification : état lu à l’ouverture, décoché puis envoyé `false` au PUT', async () => {
		const UE = code({ id: 4, code: 'UE', label: 'UE', formBox: 221, rateCategory: null, reverseCharge: true });
		updateMock.mockResolvedValue(UE);
		ouvrir({ code: UE });
		expect(caseRc().checked).toBe(true);
		await fireEvent.click(caseRc());
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock.mock.calls[0][1]).toMatchObject({ reverseCharge: false, version: 2 });
	});

	it('modification sans changer la case : l’attribut reçu repart tel quel', async () => {
		const UE = code({ id: 4, code: 'UE', label: 'UE', formBox: 221, rateCategory: null, reverseCharge: true });
		updateMock.mockResolvedValue(UE);
		ouvrir({ code: UE });
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock.mock.calls[0][1]).toMatchObject({ reverseCharge: true });
	});

	it('code employé : genre et chiffre figés, la case reste modifiable', async () => {
		const UE = code({ id: 4, code: 'UE', label: 'UE', formBox: 221, rateCategory: null, inUse: true, reverseCharge: true });
		updateMock.mockResolvedValue(UE);
		ouvrir({ code: UE });
		expect(champ('vat-codes-field-form-box').disabled).toBe(true);
		expect(caseRc().disabled).toBe(false);
		expect(caseRc().checked).toBe(true);
		await fireEvent.click(caseRc());
		await fireEvent.click(champ('vat-codes-save'));
		await waitFor(() => expect(updateMock).toHaveBeenCalled());
		expect(updateMock.mock.calls[0][1]).toMatchObject({ reverseCharge: false });
	});
});
