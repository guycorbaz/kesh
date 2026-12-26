/**
 * Le dialogue « Solder le reste » — Story 25-4-d2b (#490).
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, fireEvent, cleanup } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
}));

import WriteOffDialog from './WriteOffDialog.svelte';
import type { InvoiceSettingsResponse } from './invoices.types';
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';

const settings = {
	defaultDiscountAccountId: 1,
	defaultBankFeesAccountId: null,
	defaultBadDebtAccountId: 3,
	defaultRoundingAccountId: 4,
} as InvoiceSettingsResponse;

function open(amountDue: string, onConfirm = vi.fn(), errorMsg = '') {
	return render(WriteOffDialog, {
		props: {
			open: true,
			onOpenChange: vi.fn(),
			invoiceDate: '2026-03-01',
			amountDue,
			settings,
			errorMsg,
			onConfirm,
		},
	});
}

afterEach(() => cleanup());

describe('WriteOffDialog', () => {
	it('le reste d’arrondi n’est pas proposé à partir de 0.05 (mutation : filtre absent)', async () => {
		const r = open('60.0000');
		expect(r.queryByTestId('write-off-nature-rounding')).toBeNull();
		expect(r.getByTestId('write-off-nature-discount')).toBeTruthy();
		cleanup();
		const r2 = open('0.0040');
		expect(r2.getByTestId('write-off-nature-rounding')).toBeTruthy();
		expect(r2.getByTestId('write-off-amount').textContent).toContain('0.0040');
		expect(r2.getByTestId('write-off-sub-centime')).toBeTruthy();
	});

	it('une nature sans compte est signalée et sa confirmation désactivée (mutation : bouton actif)', async () => {
		const onConfirm = vi.fn();
		const r = open('60.0000', onConfirm);
		await fireEvent.click(r.getByTestId('write-off-nature-bank_fees'));
		expect(r.getByTestId('write-off-missing-account')).toBeTruthy();
		const confirm = r.getByTestId('write-off-confirm') as HTMLButtonElement;
		expect(confirm.disabled).toBe(true);
		await fireEvent.click(confirm);
		expect(onConfirm).not.toHaveBeenCalled();
	});

	it('confirmer émet la nature et la date (mutation : nature non transmise)', async () => {
		const onConfirm = vi.fn();
		const r = open('60.0000', onConfirm);
		await fireEvent.click(r.getByTestId('write-off-nature-discount'));
		await fireEvent.click(r.getByTestId('write-off-confirm'));
		expect(onConfirm).toHaveBeenCalledTimes(1);
		expect(onConfirm.mock.calls[0][0].nature).toBe('discount');
		expect(onConfirm.mock.calls[0][0].settledOn).toMatch(/^\d{4}-\d{2}-\d{2}$/);
	});

	it('le message du serveur s’affiche dans le dialogue', () => {
		const r = open('60.0000', vi.fn(), 'Aucun compte de frais bancaires utilisable');
		expect(r.getByTestId('write-off-error').textContent).toContain('frais bancaires');
	});

	// Revue P1 (lentille A) — le dialogue reste monté sans reste connu.
	it('sans reste connu (`amountDue: null`), aucune nature n’est proposée et rien ne part (mutation : confirmation active)', () => {
		const onConfirm = vi.fn();
		const r = render(WriteOffDialog, {
			props: {
				open: true,
				onOpenChange: vi.fn(),
				invoiceDate: '2026-03-01',
				amountDue: null,
				settings,
				onConfirm,
			},
		});
		expect(r.queryByTestId('write-off-nature-discount')).toBeNull();
		expect((r.getByTestId('write-off-confirm') as HTMLButtonElement).disabled).toBe(true);
		// Revue P2 (M2) : l'utilisateur sait pourquoi.
		expect(r.getByText(/n'est pas connu/)).toBeTruthy();
	});
});

// Story 85-5 (AC-11 b, C-5-11, C-5-15) — la phrase sur le code TVA, pour les seules natures qui
// corrigent la TVA ; aucun champ de plus.
describe('WriteOffDialog — la phrase du code TVA (85-5)', () => {
	it('présente pour un escompte et une perte, absente sinon (mutation : phrase toujours rendue)', async () => {
		const r = open('0.0040');
		expect(r.queryByTestId('write-off-vat-note')).toBeNull();
		for (const [nature, attendue] of [
			['discount', true],
			['bad_debt', true],
			['bank_fees', false],
			['rounding', false],
		] as const) {
			await fireEvent.click(r.getByTestId(`write-off-nature-${nature}`));
			expect(r.queryByTestId('write-off-vat-note') !== null, nature).toBe(attendue);
		}
	});

	it('le dialogue ne gagne aucun champ (mutation : champ ajouté)', async () => {
		const r = open('60.0000');
		await fireEvent.click(r.getByTestId('write-off-nature-discount'));
		// Les radios de nature et la date : aucune autre saisie.
		const saisies = r.container.ownerDocument.querySelectorAll(
			'input:not([type="radio"]), select, textarea',
		);
		expect(saisies).toHaveLength(1);
	});
});

// Story v0174-correctifs-3 (#889, AC-3.6, site 3) — la date par défaut d'un solde est celle
// du poste : à 00 h 30 le 5 novembre à Zurich, le 5.
describe('WriteOffDialog — date par défaut locale (#889)', () => {
	pinClock();
	it('le solde est daté du 5 novembre', () => {
		const r = open('60.0000');
		expect((r.getByTestId('write-off-date') as HTMLInputElement).value).toBe('2026-11-05');
	});
});


// Story 86-4b (AC-3, AC-10, mutations M3, M8, M12, M13) — la phrase `write-off-vat-note` et l'aide de
// l'escompte et de la perte suivent **une seule condition** : la vente en TDFN comptabilisée TVA
// comprise (`saleForm === "tdfn" && saleVatIncluded === true`, cas (c) de `docs/api-external.md`,
// solde) ; revue de code P1 (temps B, MEDIUM-1) : la phrase suivait `saleHasActivityCode`, si bien
// qu'une vente taxée sans activité lisait deux phrases contradictoires. La date du solde ne change
// jamais le texte : l'écran ne déduit rien.
describe('WriteOffDialog — vente en TDFN (86-4b)', () => {
	const PHRASE_8_5 = 'La TVA corrigée reprend le code TVA';
	const PHRASE_TDFN = 'Aucune ligne de TVA : la vente a été comptabilisée TVA comprise, le solde l’est de même.';
	const AIDE_8_5 = 'La TVA due est corrigée au prorata des taux de la facture.';
	const AIDE_TDFN = 'L’écart diminue la contre-prestation ; aucune ligne de TVA.';

	function ouvrir(vente: { saleForm?: 'tdfn' | 'separate_vat' | null; saleHasActivityCode?: boolean | null; saleVatIncluded?: boolean | null }) {
		return render(WriteOffDialog, {
			props: {
				open: true,
				onOpenChange: vi.fn(),
				invoiceDate: '2027-03-01',
				amountDue: '60.0000',
				settings,
				onConfirm: vi.fn(),
				...vente,
			},
		});
	}
	const aide = (r: ReturnType<typeof ouvrir>, n: string) =>
		r.getByTestId(`write-off-nature-${n}`).closest('label')!.textContent ?? '';

	it('vente à code d’activité : phrase « Aucune ligne de TVA… », aide « L’écart diminue… » (M12, M13)', async () => {
		const r = ouvrir({ saleForm: 'tdfn', saleHasActivityCode: true, saleVatIncluded: true });
		await fireEvent.click(r.getByTestId('write-off-nature-discount'));
		expect(r.getByTestId('write-off-vat-note').textContent?.trim()).toBe(PHRASE_TDFN);
		expect(aide(r, 'discount')).toContain(AIDE_TDFN);
		expect(aide(r, 'bad_debt')).toContain(AIDE_TDFN);
		expect(aide(r, 'bank_fees')).toContain('Sans correction de TVA.');
		expect(r.getByTestId('write-off-vat-note').textContent).not.toContain('aucune correction');
		// Mêmes natures que 85-5 : rien pour les frais bancaires.
		await fireEvent.click(r.getByTestId('write-off-nature-bank_fees'));
		expect(r.queryByTestId('write-off-vat-note')).toBeNull();
	});

	it('vente taxée sans activité : phrase « Aucune ligne de TVA… » et aide « L’écart diminue… », sans contradiction (M12, M13)', async () => {
		const r = ouvrir({ saleForm: 'tdfn', saleHasActivityCode: false, saleVatIncluded: true });
		await fireEvent.click(r.getByTestId('write-off-nature-discount'));
		expect(r.getByTestId('write-off-vat-note').textContent?.trim()).toBe(PHRASE_TDFN);
		expect(r.getByTestId('write-off-vat-note').textContent).not.toContain(PHRASE_8_5);
		expect(aide(r, 'discount')).toContain(AIDE_TDFN);
	});

	it('vente aux exportations seules : aide et phrase de 85-5', async () => {
		const r = ouvrir({ saleForm: 'tdfn', saleHasActivityCode: false, saleVatIncluded: false });
		await fireEvent.click(r.getByTestId('write-off-nature-discount'));
		expect(r.getByTestId('write-off-vat-note').textContent).toContain(PHRASE_8_5);
		expect(aide(r, 'discount')).toContain(AIDE_8_5);
	});

	it('vente à TVA séparée (date du solde en TDFN sans effet) : aide et phrase de 85-5 (M3, M8)', async () => {
		const r = ouvrir({ saleForm: 'separate_vat', saleHasActivityCode: false, saleVatIncluded: false });
		await fireEvent.click(r.getByTestId('write-off-nature-discount'));
		expect(r.getByTestId('write-off-vat-note').textContent).toContain(PHRASE_8_5);
		expect(aide(r, 'discount')).toContain(AIDE_8_5);
	});

	it('props absentes (brouillon, ancien serveur) : aide et phrase de 85-5', async () => {
		const r = ouvrir({});
		await fireEvent.click(r.getByTestId('write-off-nature-bad_debt'));
		expect(r.getByTestId('write-off-vat-note').textContent).toContain(PHRASE_8_5);
		expect(aide(r, 'bad_debt')).toContain(AIDE_8_5);
	});
});
