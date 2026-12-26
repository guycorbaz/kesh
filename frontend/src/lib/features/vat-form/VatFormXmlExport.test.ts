// Story 83-5b (AC-13) — le bouton XML de l'écran du décompte : paramètre selon la case, compte
// rendu (écart en tête, remarque toujours présente, message omis), refus 409 et 422, bouton
// désactivé (chargement, avertissement bloquant). ⛔ `isApiError` n'est pas mocké : une erreur
// simulée porte `code` ET `status`.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { formulaire } from './vat-form.test-helper';
import type { VatXmlReport } from './vat-xml.api';

const m = vi.hoisted(() => ({ downloadVatXml: vi.fn(), messages: {} as Record<string, string> }));

vi.mock('./vat-xml.api', async (importOriginal) => ({
	...(await importOriginal<typeof import('./vat-xml.api')>()),
	downloadVatXml: m.downloadVatXml,
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string) => m.messages[key] ?? fallback,
	i18nLocale: () => 'fr-CH',
}));

import VatFormXmlExport from './VatFormXmlExport.svelte';

const NOTICE = { code: 'PORTAL_500_510_FALSE_DIFFERENCE', message: 'Le portail de l’AFC peut afficher…', params: {} };

function compteRendu(p: Partial<VatXmlReport> = {}): VatXmlReport {
	return {
		submissionType: 1,
		rounding: 'cent',
		payableTax: '8.10',
		ledgerPayable: '8.10',
		warnings: [],
		notices: [NOTICE],
		formWarnings: {},
		...p,
	};
}

function erreur(status: number, code: string, details?: Record<string, unknown>) {
	return { status, code, message: `refus ${code}`, details };
}

function desactive(e: HTMLElement): boolean {
	return (e as HTMLButtonElement).disabled;
}

function monter(form = formulaire(), onShowUncounted = vi.fn()) {
	render(VatFormXmlExport, { year: 2025, period: 2, form, onShowUncounted });
	return onShowUncounted;
}

beforeEach(() => {
	m.downloadVatXml.mockReset();
	m.messages = {};
});

describe('VatFormXmlExport', () => {
	it('type 1 sans la case, type 2 avec', async () => {
		m.downloadVatXml.mockResolvedValue(compteRendu());
		monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		expect(m.downloadVatXml).toHaveBeenLastCalledWith(2025, 2, false);
		await fireEvent.click(screen.getByTestId('vat-form-xml-corrective'));
		await waitFor(() => expect(desactive(screen.getByTestId('vat-form-export-xml'))).toBe(false));
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		expect(m.downloadVatXml).toHaveBeenLastCalledWith(2025, 2, true);
		expect(screen.getByTestId('vat-form-xml-corrective-help').textContent).toContain('période entière');
	});

	it('compte rendu : écart en tête, avertissements, remarque toujours présente (non ASCII)', async () => {
		m.downloadVatXml.mockResolvedValue(
			compteRendu({
				warnings: [
					{ code: 'TVA-0003', message: 'Période du 15.04 au 30.06 inhabituelle — été', params: {} },
					{ code: 'VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER', message: 'L’impôt du fichier diffère', params: {} },
					{ code: 'PORTAL_383_MIXED_RATES', params: {} },
				],
			}),
		);
		monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		const rapport = await screen.findByTestId('vat-form-xml-report');
		expect(rapport.getAttribute('role')).toBe('status');
		const lignes = screen.getAllByTestId('vat-form-xml-warning');
		expect(lignes.map((l) => l.getAttribute('data-code'))).toEqual([
			'VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER',
			'TVA-0003',
			'PORTAL_383_MIXED_RATES',
		]);
		expect(lignes[1].textContent).toContain('été');
		// Message omis par le serveur : le code et un message générique.
		expect(lignes[2].textContent).toContain('PORTAL_383_MIXED_RATES');
		expect(lignes[2].textContent).toContain('Point à vérifier');
		expect(screen.getByTestId('vat-form-xml-notice').textContent).toContain('portail');
	});

	it('sans avertissement : la remarque du portail reste affichée', async () => {
		m.downloadVatXml.mockResolvedValue(compteRendu());
		monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		expect((await screen.findByTestId('vat-form-xml-notice')).isConnected).toBe(true);
		expect(screen.queryByTestId('vat-form-xml-warnings')).toBeNull();
	});

	it('422 : la liste entière des refus', async () => {
		m.downloadVatXml.mockRejectedValue(
			erreur(422, 'VAT_XML_REJECTED', {
				errors: [
					{ code: 'UID_CHECK_DIGIT', message: 'Chiffre de contrôle faux', params: {} },
					{ code: 'TVA-0007', message: 'Taux de 5 % non publié', params: { rate: '5' } },
				],
				warnings: [],
			}),
		);
		monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		const bloc = await screen.findByTestId('vat-form-xml-rejected');
		expect(bloc.getAttribute('role')).toBe('alert');
		expect(bloc.textContent).toContain('refus VAT_XML_REJECTED');
		const refus = screen.getAllByTestId('vat-form-xml-rejection');
		expect(refus.map((r) => r.textContent)).toEqual(['Chiffre de contrôle faux', 'Taux de 5 % non publié']);
	});

	it('422 : les avertissements qui accompagnent le refus sont affichés (revue P1, L6)', async () => {
		m.downloadVatXml.mockRejectedValue(
			erreur(422, 'VAT_XML_REJECTED', {
				errors: [{ code: 'UID_CHECK_DIGIT', message: 'Chiffre de contrôle faux', params: {} }],
				warnings: [{ code: 'TVA-0003', message: 'Début de période au jour de l’inscription', params: {} }],
			}),
		);
		monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		await screen.findByTestId('vat-form-xml-rejected');
		const avertissements = screen.getAllByTestId('vat-form-xml-rejection-warning');
		expect(avertissements.map((r) => r.textContent)).toEqual(['Début de période au jour de l’inscription']);
		expect(avertissements[0].getAttribute('data-code')).toBe('TVA-0003');
	});

	it('409 non déposable : message et renvoi aux lignes non comptées', async () => {
		m.downloadVatXml.mockRejectedValue(erreur(409, 'VAT_XML_FORM_NOT_FILEABLE', { warnings: [] }));
		const voir = monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		const bloc = await screen.findByTestId('vat-form-xml-not-fileable');
		expect(bloc.textContent).toContain('refus VAT_XML_FORM_NOT_FILEABLE');
		await fireEvent.click(screen.getByText('voir les lignes non comptées'));
		expect(voir).toHaveBeenCalledOnce();
	});

	it('autre erreur : message commun', async () => {
		m.downloadVatXml.mockRejectedValue(erreur(404, 'VAT_PERIOD_NOT_FOUND'));
		monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		expect((await screen.findByTestId('vat-form-xml-error')).textContent).toBe('refus VAT_PERIOD_NOT_FOUND');
	});

	it('désactivé pendant le chargement', async () => {
		let fin: (v: VatXmlReport) => void = () => {};
		m.downloadVatXml.mockReturnValue(new Promise<VatXmlReport>((r) => (fin = r)));
		monter();
		const bouton = screen.getByTestId('vat-form-export-xml');
		await fireEvent.click(bouton);
		expect(desactive(bouton)).toBe(true);
		fin(compteRendu());
		await waitFor(() => expect(desactive(bouton)).toBe(false));
	});

	it('désactivé quand le formulaire porte un avertissement bloquant, raison accessible', async () => {
		const f = formulaire();
		f.warnings = [{ code: 'VAT_FORM_BOX_UNRESOLVED', blocking: true }];
		monter(f);
		const bouton = screen.getByTestId('vat-form-export-xml');
		expect(desactive(bouton)).toBe(true);
		expect(bouton.getAttribute('title')).toContain('non comptées');
		expect(bouton.getAttribute('aria-describedby')).toBe('vat-form-xml-blocked-reason');
		expect(screen.getByTestId('vat-form-xml-blocked-reason').textContent).toContain('non comptées');
		await fireEvent.click(bouton);
		expect(m.downloadVatXml).not.toHaveBeenCalled();
	});

	it('désactivé tant que le formulaire n’est pas lu', () => {
		render(VatFormXmlExport, { year: 2025, period: 2, form: null, onShowUncounted: vi.fn() });
		expect(desactive(screen.getByTestId('vat-form-export-xml'))).toBe(true);
	});

	// Story 86-9 (revue Pt2p2, L1) — la confirmation du dépôt, chiffrée, vaut pour le fichier.
	it('des lignes non comptées : listées et chiffrées, le fichier seulement une fois la case cochée', async () => {
		m.messages = {
			// Le formulaire du montage est en méthode effective : le total dit des ventes TVA comprise (revue Pt2p3, L2).
			'vat-form-line-not-served-total-too-low-gross': 'TOTAL-TROP-BAS',
		};
		m.downloadVatXml
			.mockRejectedValueOnce(
				erreur(409, 'VAT_RETURN_LINES_NOT_COUNTED', {
					turnoverTooLow: '1000.00',
					turnoverNotReduced: '0',
					lines: [
						{ entryNumber: 13, amount: '1000.00', expected: 'effective', reason: 'activity_code_in_effective', remedy: 'none', turnoverGap: '1000.00' },
					],
				}),
			)
			.mockResolvedValueOnce(compteRendu());
		monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		const panneau = await screen.findByTestId('vat-form-xml-lines-not-counted');
		expect(panneau.querySelectorAll('[data-testid="vat-returns-line-not-counted"]')).toHaveLength(1);
		expect(screen.getByTestId('vat-returns-lines-not-counted-total').textContent).toBe('TOTAL-TROP-BAS');
		const accuse = screen.getByTestId('vat-form-xml-lines-not-counted-ack');
		expect(accuse.closest('label')?.textContent).toContain('TOTAL-TROP-BAS');
		const bouton = screen.getByTestId('vat-form-xml-lines-not-counted-submit');
		expect(desactive(bouton)).toBe(true);
		expect(screen.queryByTestId('vat-form-xml-error')).toBeNull();
		await fireEvent.click(accuse);
		await fireEvent.click(bouton);
		expect(m.downloadVatXml.mock.calls).toEqual([
			[2025, 2, false],
			[2025, 2, false, true],
		]);
		await waitFor(() => expect(screen.queryByTestId('vat-form-xml-lines-not-counted')).toBeNull());
	});

	it('changer le type de dépôt retire la confirmation en cours', async () => {
		m.downloadVatXml.mockRejectedValueOnce(erreur(409, 'VAT_RETURN_LINES_NOT_COUNTED', { lines: [] }));
		monter();
		await fireEvent.click(screen.getByTestId('vat-form-export-xml'));
		await screen.findByTestId('vat-form-xml-lines-not-counted');
		await fireEvent.click(screen.getByTestId('vat-form-xml-corrective'));
		await waitFor(() => expect(screen.queryByTestId('vat-form-xml-lines-not-counted')).toBeNull());
	});
});
