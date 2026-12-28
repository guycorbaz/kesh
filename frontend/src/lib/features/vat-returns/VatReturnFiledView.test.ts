// Story 84-3b (AC-8, AC-6) — la vue en lecture seule d'une version déposée : statut, titre,
// date et auteur, empreinte abrégée (entière en `title` et au lecteur d'écran), chiffres de
// l'INSTANTANÉ dépliés (non ceux du formulaire), montant, téléchargement ; aucun bouton
// d'écriture ; rendue seule pour une version `superseded` (usage de 84-4b). Téléchargement :
// compte rendu de 83-5b, avertissement d'empreinte seulement sur `matchesFiledSha256: false`.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';

const m = vi.hoisted(() => ({ downloadVatReturnXml: vi.fn() }));

vi.mock('./vat-returns.api', () => ({ downloadVatReturnXml: m.downloadVatReturnXml }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: h.traduireAvec({}), i18nLocale: () => 'fr-CH' };
});

import VatReturnFiledView from './VatReturnFiledView.svelte';
import { depose, erreur } from './vat-returns.test-helper';
import { formulaire } from '$lib/features/vat-form/vat-form.test-helper';

beforeEach(() => {
	m.downloadVatReturnXml.mockClear();
	m.downloadVatReturnXml.mockResolvedValue(null);
});

function rapport(matchesFiledSha256: boolean | null | undefined) {
	return {
		submissionType: 1,
		rounding: 'none',
		payableTax: '338.89',
		ledgerPayable: '338.89',
		warnings: [],
		notices: [{ code: 'VAT_XML_PORTAL_500_510', message: 'Remarque du portail, connu et faux.', params: {} }],
		formWarnings: {},
		matchesFiledSha256,
	};
}

describe('VatReturnFiledView', () => {
	it('les lignes confirmées au dépôt, sans conseil de geste ; rien sans elles (Story 86-9)', () => {
		const { unmount } = render(VatReturnFiledView, { vatReturn: depose() });
		expect(screen.queryByTestId('vat-returns-filed-lines-not-counted')).toBeNull();
		unmount();
		const ligne = {
			lineId: 31,
			entryNumber: 12,
			amount: '8.10',
			expected: 'net_tax_rate',
			reason: 'input_tax_line',
			origin: 'reversal',
			remedy: 'none',
		};
		render(VatReturnFiledView, { vatReturn: { ...depose(), linesNotCounted: [ligne] } });
		const t = screen.getByTestId('vat-returns-filed-lines-not-counted').textContent ?? '';
		expect(t).toContain('Écriture 12, 8.10');
		expect(t).toContain('contre-passation d’un achat');
		expect(t).not.toContain('avant de déposer');
	});

	it('chaque élément de la version déposée', () => {
		const v = depose();
		render(VatReturnFiledView, { vatReturn: v });
		expect(screen.getByTestId('vat-returns-filed-status').textContent).toContain('Déposée');
		expect(screen.getByTestId('vat-returns-filed-title').textContent).toContain('Décompte déposé');
		expect(screen.getByTestId('vat-returns-filed-by').textContent).toMatch(/Déposé le 10\.07\.2025 \d{2}:\d{2} par admin/);
		const h = screen.getByTestId('vat-returns-filed-hash');
		expect(h.textContent).toContain('abcdef012345…');
		expect(h.querySelector('[title]')?.getAttribute('title')).toBe(v.xmlSha256);
		expect(h.querySelector('.sr-only')?.textContent).toBe(v.xmlSha256);
		expect((screen.getByTestId('vat-returns-filed-figures-details') as HTMLDetailsElement).open).toBe(true);
		expect(screen.getByTestId('vat-returns-filed-figures-details').textContent).toContain('Chiffres déposés');
		expect(screen.getByTestId('vat-returns-filed-amount').textContent).toContain('338.89 à payer à l’AFC');
		expect(screen.getByTestId('vat-returns-download-xml')).toBeTruthy();
	});

	it('chiffres de l’instantané, et non ceux du formulaire (valeurs différentes)', () => {
		const formulaireDuGrandLivre = formulaire();
		const v = depose();
		expect(formulaireDuGrandLivre.figures.find((f) => f.box === 200)?.amount).not.toBe(v.figures.find((f) => f.box === 200)?.amount);
		render(VatReturnFiledView, { vatReturn: v });
		expect(screen.getByTestId('vat-returns-filed-figures-row-200').textContent).toContain('4’321.00');
		expect(screen.getByTestId('vat-returns-filed-figures-row-200').textContent).not.toContain('1’500.00');
		expect(screen.queryByTestId('vat-returns-filed-figures-box-button-200')).toBeNull();
	});

	it('rectificatif : titre à la révision ; auteur supprimé : sans « par »', () => {
		render(VatReturnFiledView, { vatReturn: depose({ revision: 2, filedByLabel: null }) });
		expect(screen.getByTestId('vat-returns-filed-title').textContent).toContain('Rectificatif déposé — version 2');
		expect(screen.getByTestId('vat-returns-filed-by').textContent).not.toContain(' par ');
	});

	it('version `superseded`, rendue seule : « Remplacée », aucun bouton d’écriture', () => {
		render(VatReturnFiledView, { vatReturn: depose({ status: 'superseded' }) });
		expect(screen.getByTestId('vat-returns-filed-status').textContent).toContain('Remplacée');
		const boutons = screen.getAllByRole('button').map((b) => b.getAttribute('data-testid'));
		expect(boutons).toEqual(['vat-returns-download-xml']);
	});

	it('téléchargement : compte rendu de 83-5b ; `matchesFiledSha256: false` → avertissement', async () => {
		m.downloadVatReturnXml.mockResolvedValue(rapport(false));
		render(VatReturnFiledView, { vatReturn: depose() });
		await fireEvent.click(screen.getByTestId('vat-returns-download-xml'));
		expect(m.downloadVatReturnXml).toHaveBeenCalledWith(8);
		expect((await screen.findByTestId('vat-returns-xml-report')).textContent).toContain('connu et faux');
		// Revue P1 (L5) : le compte rendu du décompte ne prend pas les data-testid de celui du formulaire.
		expect(screen.queryByTestId('vat-form-xml-report')).toBeNull();
		const avis = screen.getByTestId('vat-returns-xml-hash-differs');
		expect(avis.getAttribute('role')).toBe('status');
		expect(avis.textContent).toContain('le fichier que vous avez envoyé à l’AFC fait foi');
	});

	it.each([true, null])('`matchesFiledSha256: %s` → aucun avertissement', async (v) => {
		m.downloadVatReturnXml.mockResolvedValue(rapport(v));
		render(VatReturnFiledView, { vatReturn: depose() });
		await fireEvent.click(screen.getByTestId('vat-returns-download-xml'));
		await screen.findByTestId('vat-returns-xml-report');
		expect(screen.queryByTestId('vat-returns-xml-hash-differs')).toBeNull();
	});

	it.each([
		[404, true],
		[500, false],
	])('échec du téléchargement %i : message du serveur ; rappel de relecture %s', async (status, rappel) => {
		const onGone = vi.fn();
		m.downloadVatReturnXml.mockImplementation(() => Promise.reject(erreur(status, 'X_CODE')));
		render(VatReturnFiledView, { vatReturn: depose(), onGone });
		await fireEvent.click(screen.getByTestId('vat-returns-download-xml'));
		expect((await screen.findByTestId('vat-returns-download-error')).textContent).toContain('refus X_CODE');
		expect(onGone).toHaveBeenCalledTimes(rappel ? 1 : 0);
	});
});

describe('Story 86-5b (AC-11, M13) — une version TDFN déposée, telle que figée', () => {
	it('les lignes par activité de l’instantané, sous les en-têtes de la méthode de l’instantané', () => {
		render(VatReturnFiledView, {
			vatReturn: depose({
				method: 'net_tax_rate',
				suppliesPerRate: [],
				suppliesPerActivity: [
					{ box: 323, activityId: 7, activityNumber: '12345', label: 'Conseil d’origine', rate: '6.20', ownRate: true, base: '1200.00', tax: '74.40' },
				],
			}),
			onGone: vi.fn(),
		});
		expect(screen.getByTestId('vat-returns-filed-figures-row-activity-7').textContent).toContain('Activité 12345 — Conseil d’origine');
		expect(screen.getByTestId('vat-returns-filed-figures-column-rate').textContent).toBe('Taux net');
		expect(screen.getByTestId('vat-returns-filed-figures-row-479').textContent).toContain('Total du crédit d’impôt');
	});

	it('une version effective : les en-têtes de l’effective, même si l’année est réglée en TDFN depuis', () => {
		render(VatReturnFiledView, { vatReturn: depose({ method: 'effective' }), onGone: vi.fn() });
		expect(screen.getByTestId('vat-returns-filed-figures-column-rate').textContent).toBe('Taux');
	});
});
