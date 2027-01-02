// Story 101-9c (#2050) — AC5 : le panneau de traitement d'un écart, seul. Il lit les réglages de
// facturation, propose ou non un compte, et rend le traitement retenu au parent par
// `onConfirm` ; il n'envoie rien. Les parcours dans la liste sont dans
// `ReconciliationProposals.test.ts`. Montants et comptes inventés.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent, cleanup, waitFor } from '@testing-library/svelte';

const invoicesMock = vi.hoisted(() => ({
	getInvoiceSettings: vi.fn(),
	getInvoice: vi.fn(),
	settleInvoice: vi.fn(),
	writeOffInvoice: vi.fn(),
}));
vi.mock('$lib/features/invoices/invoices.api', () => invoicesMock);

vi.mock('./reconciliation.api', () => ({
	acceptProposals: vi.fn(),
	getLinkCandidates: vi.fn(),
	linkTransaction: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import * as api from './reconciliation.api';
import GapTreatmentPanel from './GapTreatmentPanel.svelte';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';
import type { ReconciliationProposal } from './reconciliation.types';
import type { GapTreatmentChoice } from './proposal-gap';

const ACCOUNTS = [
	{ id: 6960, number: '6960', name: 'Différences d’arrondi', accountType: 'Expense', active: true, postable: true },
	{ id: 6940, number: '6940', name: 'Frais bancaires', accountType: 'Expense', active: true, postable: true },
	{ id: 6900, number: '6900', name: 'Frais divers', accountType: 'Expense', active: true, postable: true },
] as unknown as AccountResponse[];

function proposal(amount: string, due = '100.00', fees: string | null = '0.00'): ReconciliationProposal {
	return {
		bankTransactionId: 7,
		transaction: { bookingDate: '2026-05-14', valueDate: '2026-05-15', amount, currency: 'CHF', counterpartyName: 'X', details: '' },
		candidates: [
			{
				candidateType: 'invoice',
				invoiceId: 101,
				supplierInvoiceId: null,
				contactName: 'Atelier Vermeil',
				invoiceNumber: 'F-9C-1',
				internalNumber: null,
				invoiceAmount: due,
				invoiceTotalTtc: null,
				invoiceDate: '2026-05-10',
				unpaidReminderFees: fees,
				ruleId: null,
				ruleLabel: null,
				ruleMatchType: null,
				counterpartyAccountId: null,
				counterpartyAccountName: null,
				score: { total: 0.9, amountScore: 0, referenceScore: 1, contactScore: 0 },
			},
		],
		notice: null,
		alreadyBooked: null,
	} as ReconciliationProposal;
}

function monter(p: ReconciliationProposal, initial: GapTreatmentChoice | null = null) {
	const onConfirm = vi.fn<(c: GapTreatmentChoice) => void>();
	const onCancel = vi.fn<() => void>();
	const r = render(GapTreatmentPanel, {
		proposal: p,
		accounts: ACCOUNTS,
		bankLedgerAccountId: 1020,
		initial,
		onConfirm,
		onCancel,
	});
	return { r, onConfirm, onCancel };
}

function champ(): HTMLInputElement | null {
	return document.querySelector('input[aria-autocomplete="list"]');
}

/** L'aide du champ : l'élément que désigne son `aria-describedby`, ou `null`. */
function aide(): HTMLElement | null {
	const id = champ()?.getAttribute('aria-describedby');
	return id ? document.getElementById(id) : null;
}

describe('GapTreatmentPanel (Story 101-9c, AC5)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		invoicesMock.getInvoiceSettings.mockResolvedValue({
			defaultRoundingAccountId: 6960,
			defaultBankFeesAccountId: 6940,
			defaultBadDebtAccountId: 3805,
			differenceRoundingThreshold: '0.05',
			groupSettlementMaxDifference: '5.00',
		});
	});
	afterEach(() => cleanup());

	it('le compte proposé ; Confirmer rend le traitement au parent, sans aucun appel d’écriture', async () => {
		const { r, onConfirm } = monter(proposal('99.97'));
		await waitFor(() => expect(champ()?.value).toContain('6960'));
		expect(aide()?.textContent).toContain('Compte proposé par Kesh');
		await fireEvent.click(r.getByTestId('gap-panel-confirm'));
		expect(onConfirm).toHaveBeenCalledWith({
			kind: 'account',
			gap: -300n,
			accountId: 6960,
			accountLabel: '6960 Différences d’arrondi',
		});
		expect(api.acceptProposals).not.toHaveBeenCalled();
		expect(invoicesMock.writeOffInvoice).not.toHaveBeenCalled();
		expect(invoicesMock.settleInvoice).not.toHaveBeenCalled();
	});

	it('Modifier : le panneau rouvre sur le compte retenu', async () => {
		monter(proposal('99.97'), { kind: 'account', gap: -300n, accountId: 6900, accountLabel: '6900 Frais divers' });
		await waitFor(() => expect(champ()?.value).toContain('6900'));
	});

	it('réglages illisibles : un compte, aucun proposé ; Confirmer après un choix', async () => {
		invoicesMock.getInvoiceSettings.mockRejectedValue({ code: 'INTERNAL_ERROR', status: 500, message: 'x' });
		const { r, onConfirm } = monter(proposal('99.97'));
		await waitFor(() =>
			expect(aide()?.textContent).toContain('Kesh ne propose pas de compte'),
		);
		const b = r.getByTestId('gap-panel-confirm') as HTMLButtonElement;
		expect(b.disabled).toBe(true);
		const c = champ() as HTMLInputElement;
		await fireEvent.focus(c);
		await fireEvent.input(c, { target: { value: '6900' } });
		const option = (await r.findAllByRole('option')).find((o) => o.textContent?.includes('6900'));
		await fireEvent.mouseDown(option as HTMLElement);
		await waitFor(() => expect(b.disabled).toBe(false));
		await fireEvent.click(b);
		expect(onConfirm).toHaveBeenCalledWith(expect.objectContaining({ kind: 'account', accountId: 6900 }));
	});

	it('client payé plus au-delà du seuil (frais imputés d’abord) : aucun compte proposé', async () => {
		const { r } = monter(proposal('1012.00', '1000.00', '10.00'));
		await r.findByTestId('gap-panel');
		await waitFor(() =>
			expect(aide()?.textContent).toContain('Kesh ne propose pas de compte'),
		);
		expect(champ()?.value ?? '').toBe('');
	});

	// Story 120-7b (#2281) — charte BO1 : Annuler, puis l'action pleine, à droite.
	// MUTATION : les deux boutons échangés ; leurs variantes échangées ; le pied à gauche.
	it('Annuler (contour) précède Confirmer (plein), dans un pied à droite', async () => {
		const { r } = monter(proposal('99.97'));
		const annuler = r.getByTestId('gap-panel-cancel');
		const confirmer = r.getByTestId('gap-panel-confirm');
		expect(annuler.compareDocumentPosition(confirmer) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
		expect(annuler.parentElement).toBe(confirmer.parentElement);
		expect(annuler.parentElement?.className).toContain('justify-end');
		expect([annuler, confirmer].map((b) => b.getAttribute('data-slot'))).toEqual(['button', 'button']);
		expect(annuler.className).toContain('border-input');
		expect(annuler.className).not.toContain('bg-primary');
		expect(confirmer.className).toContain('bg-primary');
	});

	// Charte FO1 : le champ passe par `FormField` (la classe de son étiquette le prouve). Le nom et la
	// description du champ existaient déjà : ce sont des témoins.
	it('le compte de l’écart est un FormField, nommé et décrit', async () => {
		const { r } = monter(proposal('99.97'));
		await waitFor(() => expect(champ()?.value).toContain('6960'));
		const etiquette = r.getByText('Compte de l’écart');
		expect(etiquette.getAttribute('for')).toBe(champ()?.id);
		expect(aide()?.textContent).toBe('Compte proposé par Kesh ; vous pouvez le changer.');
		expect(etiquette.className).toContain('text-sm font-medium');
	});

	it('Annuler et Échap rendent la main sans rien retenir', async () => {
		const { r, onCancel, onConfirm } = monter(proposal('99.97'));
		await fireEvent.click(r.getByTestId('gap-panel-cancel'));
		await fireEvent.keyDown(r.getByTestId('gap-panel'), { key: 'Escape' });
		expect(onCancel).toHaveBeenCalledTimes(2);
		expect(onConfirm).not.toHaveBeenCalled();
	});

	// Story 119-4 § 6 (#2230) — le champ intact n'affiche rien : un seul Échap ferme le panneau.
	it('compte proposé, focus dans le champ intact : un seul Échap ferme le panneau', async () => {
		const { onCancel, onConfirm } = monter(proposal('99.97'));
		await waitFor(() => expect(champ()?.value).toContain('6960'));
		const c = champ() as HTMLInputElement;
		await fireEvent.focus(c);
		await fireEvent.keyDown(c, { key: 'Escape' });
		expect(onCancel).toHaveBeenCalledTimes(1);
		expect(onConfirm).not.toHaveBeenCalled();
	});

	it.each([
		['69', 'la liste affichée', 3],
		['zzz', 'le texte en cours, sans liste', 0],
	])('« %s » tapé (%s) : le premier Échap ne ferme pas le panneau, le second le ferme (L2)', async (texte, _quoi, options) => {
		const { r, onCancel } = monter(proposal('99.97'));
		await waitFor(() => expect(champ()?.value).toContain('6960'));
		const c = champ() as HTMLInputElement;
		await fireEvent.focus(c);
		await fireEvent.input(c, { target: { value: texte } });
		expect(r.queryAllByRole('option')).toHaveLength(options);
		await fireEvent.keyDown(c, { key: 'Escape' });
		expect(r.queryAllByRole('option')).toHaveLength(0);
		expect(onCancel).not.toHaveBeenCalled();
		await fireEvent.keyDown(c, { key: 'Escape' });
		expect(onCancel).toHaveBeenCalledTimes(1);
	});

	// Revue de code P2, M2 — sans compte de pertes désigné, la phrase du compte manquant remplace
	// « au compte — » (qui contredisait la phrase du dessous).
	it('perte sans compte de pertes désigné : pas de « au compte — », la phrase du compte manquant, Confirmer grisé', async () => {
		invoicesMock.getInvoiceSettings.mockResolvedValue({
			defaultRoundingAccountId: 6960,
			defaultBankFeesAccountId: 6940,
			defaultBadDebtAccountId: null,
			differenceRoundingThreshold: '0.05',
			groupSettlementMaxDifference: '5.00',
		});
		const { r } = monter(proposal('99.60'));
		await waitFor(() => expect(r.getByTestId('gap-panel-block')).toBeTruthy());
		expect(r.getByTestId('gap-panel-block').textContent).toContain('Aucun compte de pertes sur créances');
		expect(r.queryByTestId('gap-panel-loss-notice')).toBeNull();
		expect(r.container.textContent).not.toContain('au compte —');
		expect((r.getByTestId('gap-panel-confirm') as HTMLButtonElement).disabled).toBe(true);
	});

	it('perte avec compte de pertes désigné : la phrase de la perte nomme le compte', async () => {
		const { r } = monter(proposal('99.60'));
		await waitFor(() => expect(r.getByTestId('gap-panel-loss-notice')).toBeTruthy());
		expect(r.getByTestId('gap-panel-loss-notice').textContent).toContain('en perte sur débiteur');
	});

	// Revue de code P2, axe 7 — la phrase « hors du panneau » n'était vue par aucun test d'écran.
	it('frais de rappel payés en partie : la phrase « Kesh ne traite pas cet écart ici », aucun sélecteur ni Confirmer', async () => {
		const { r } = monter(proposal('1005.00', '1000.00', '10.00'));
		await waitFor(() => expect(r.getByTestId('gap-panel-window')).toBeTruthy());
		expect(r.getByTestId('gap-panel-window').textContent).toContain('Kesh ne traite pas cet écart ici');
		expect(champ()).toBeNull();
		expect((r.getByTestId('gap-panel-confirm') as HTMLButtonElement).disabled).toBe(true);
	});
});
