/**
 * Le détail d'un import bancaire, côté « Supprimer l'import » — Story 27-1 (#632),
 * revue de code P2 (E-P2-5).
 *
 * Le composant `DeleteBankImportAction` est tenu par son propre Vitest ; ce
 * fichier tient ce que la PAGE lui passe : `canManage` dérivé du rôle. Sans
 * lui, une page qui passerait `canManage={true}` montrerait le bouton au rôle
 * Consultation (le serveur refuserait encore, H4), et rien ne rougirait.
 *
 * ⚠️ Chaque test nomme la MUTATION qu'il attrape. Patron :
 * `supplier-invoices/[id]/supplier-settlement-page.test.ts` — mocks hoistés
 * AVANT l'import du composant.
 */
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, cleanup } from '@testing-library/svelte';
import type { BankImportDetailResponse } from '$lib/features/bank-import/bank-import.types';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: {
		params: { id: '77' },
		url: new URL('http://localhost/bank-import/77'),
	},
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));
vi.mock('$lib/shared/utils/notify', () => ({
	notifyError: vi.fn(),
	notifySuccess: vi.fn(),
	notifyWarning: vi.fn(),
	notifyInfo: vi.fn(),
}));
const role = { value: 'Comptable' };
vi.mock('$lib/app/stores/auth.svelte', () => ({
	authState: {
		get currentUser() {
			return { role: role.value, username: 'u', userId: '1' };
		},
	},
}));
const getMock = vi.fn();
vi.mock('$lib/features/bank-import/bank-import.api', () => ({
	getBankImportDetail: (id: number) => getMock(id),
	deleteBankImport: vi.fn(),
}));
const unrejectMock = vi.fn();
const getTxMock = vi.fn();
const cancelMock = vi.fn();
vi.mock('$lib/features/reconciliation/reconciliation.api', () => ({
	unrejectTransaction: (id: number) => unrejectMock(id),
	getReconciliationTransaction: (id: number) => getTxMock(id),
	cancelReconciliation: (id: number, unlinkOnly: boolean) => cancelMock(id, unlinkOnly),
}));

import { fireEvent, waitFor } from '@testing-library/svelte';
import Page from './+page.svelte';
import { pinTimeZone } from '$lib/shared/utils/pin-time-zone.test-helper';
import { expectTableauEspace } from '$lib/shared/utils/colonnes-espacees.test-helper';
import { notifySuccess } from '$lib/shared/utils/notify';
import { NOM_TROMPEUR, expectNomLisible } from '$lib/shared/utils/nom-trompeur.test-helper';

function detail(): BankImportDetailResponse {
	return {
		id: 77,
		bankAccountId: 3,
		filename: 'releve-mars.csv',
		fileHash: 'a'.repeat(64),
		sourceFormat: 'CSV',
		statementId: null,
		periodFrom: '2026-03-02',
		periodTo: '2026-03-04',
		openingBalance: null,
		closingBalance: null,
		transactionCount: 1,
		importedAt: '2026-03-05T10:00:00',
		transactions: [
			{
				id: 1,
				bookingDate: '2026-03-02',
				valueDate: null,
				amount: '10.00',
				currency: 'CHF',
				reference: null,
				details: 'test',
				endToEndId: null,
				transactionId: null,
				counterpartyIban: null,
				counterpartyName: null,
				status: 'pending',
				matchedEntryId: null,
				autoMatchRejectedAt: null,
			},
		],
	};
}

/**
 * Story 28-5b (#526, V3) — trois lignes : une rejetée, une en attente non
 * rejetée, une rapprochée (marquée, état forgé : la mention ne doit pas y
 * paraître, le serveur refuserait l'annulation).
 */
function detailTroisLignes(): BankImportDetailResponse {
	const base = detail();
	const ligne = base.transactions[0];
	return {
		...base,
		transactionCount: 3,
		transactions: [
			{ ...ligne, id: 1, autoMatchRejectedAt: '2026-10-13T08:30:00Z' },
			{ ...ligne, id: 2, autoMatchRejectedAt: null },
			{
				...ligne,
				id: 3,
				status: 'reconciled',
				matchedEntryId: 9,
				autoMatchRejectedAt: '2026-10-13T08:30:00Z',
			},
		],
	};
}

beforeEach(() => {
	vi.clearAllMocks();
	getMock.mockResolvedValue(detail());
});
afterEach(() => cleanup());

describe('page détail d’import — bouton « Supprimer l’import » selon le rôle', () => {
	for (const r of ['Admin', 'Comptable']) {
		it(`${r} ⇒ le bouton est rendu (mutation : canManage toujours faux)`, async () => {
			role.value = r;
			const { findByTestId } = render(Page);
			expect(await findByTestId('bank-import-delete-button')).not.toBeNull();
		});
	}

	it('Consultation ⇒ aucun bouton (mutation : canManage={true} passé par la page — E-P2-5)', async () => {
		role.value = 'Consultation';
		const { findByTestId, queryByTestId } = render(Page);
		// Le détail est chargé : l'absence du bouton n'est pas celle d'une page vide.
		expect((await findByTestId('detail-filename')).textContent).toBe('releve-mars.csv');
		expect(queryByTestId('bank-import-delete-button')).toBeNull();
	});
});

describe('page détail d’import — la transaction rejetée (Story 28-5b, #526, V3)', () => {
	it('seule la ligne rejetée porte la mention « Rejetée le » (ni l’attente, ni la rapprochée)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue(detailTroisLignes());
		const { findAllByTestId, container } = render(Page);
		const mentions = await findAllByTestId('detail-tx-rejected-on');
		expect(mentions).toHaveLength(1);
		const ligne = (id: number) => container.querySelector(`[data-testid="detail-tx-row"][data-tx-id="${id}"]`);
		expect(ligne(1)?.querySelector('[data-testid="detail-tx-rejected-on"]')).not.toBeNull();
		expect(ligne(1)?.querySelector('[data-testid="detail-tx-unreject"]')).not.toBeNull();
		for (const id of [2, 3]) {
			expect(ligne(id)?.querySelector('[data-testid="detail-tx-rejected-on"]')).toBeNull();
			expect(ligne(id)?.querySelector('[data-testid="detail-tx-unreject"]')).toBeNull();
		}
	});

	it('Consultation ⇒ la mention, sans le bouton (la page passe canManage au composant)', async () => {
		role.value = 'Consultation';
		getMock.mockResolvedValue(detailTroisLignes());
		const { findAllByTestId, queryByTestId } = render(Page);
		expect(await findAllByTestId('detail-tx-rejected-on')).toHaveLength(1);
		expect(queryByTestId('detail-tx-unreject')).toBeNull();
	});

	// Revue de code P2 ciblée (P2-1) — la bannière d'erreur masque les lignes : une relecture en
	// échec ne doit pas condamner la page. Deux annulations lancées coup sur coup ; la relecture de
	// la première échoue, celle de la seconde réussit : les lignes reviennent, sans bannière
	// (mutation M24 : `errorMessage = null` retiré de `load()`).
	it('une relecture réussie après une relecture en échec efface la bannière et rend les lignes', async () => {
		role.value = 'Comptable';
		const base = detailTroisLignes();
		const deuxRejetees: BankImportDetailResponse = {
			...base,
			transactions: [base.transactions[0], { ...base.transactions[0], id: 2 }],
		};
		const apres: BankImportDetailResponse = {
			...deuxRejetees,
			transactions: deuxRejetees.transactions.map((t) => ({ ...t, autoMatchRejectedAt: null })),
		};
		getMock
			.mockResolvedValueOnce(deuxRejetees)
			.mockRejectedValueOnce({ code: 'INTERNAL_ERROR', message: 'Panne passagère.', status: 500 })
			.mockResolvedValueOnce(apres);
		const resolvers: Array<() => void> = [];
		unrejectMock.mockImplementation(
			() => new Promise<void>((r) => resolvers.push(r)),
		);

		const { findAllByTestId, findByTestId, queryByTestId } = render(Page);
		const boutons = await findAllByTestId('detail-tx-unreject');
		expect(boutons).toHaveLength(2);
		await fireEvent.click(boutons[0]);
		await fireEvent.click(boutons[1]);
		await waitFor(() => expect(resolvers).toHaveLength(2));

		resolvers[0]();
		expect((await findByTestId('bank-import-detail-error')).textContent).toContain('Panne passagère.');

		resolvers[1]();
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(3));
		expect(await findAllByTestId('detail-tx-row')).toHaveLength(2);
		expect(queryByTestId('bank-import-detail-error')).toBeNull();
		expect(queryByTestId('detail-tx-rejected-on')).toBeNull();
	});
});

// Story 29-9 (#655, AC5) — deux relectures en vol : c'est la PLUS RÉCENTE qui fait foi, même si
// la plus ancienne répond après elle. Sans garde de séquence, la réponse la plus lente l'emportait.
describe('page détail d’import — une relecture ancienne ne masque pas la page (Story 29-9, #655)', () => {
	type Deferred = {
		promise: Promise<BankImportDetailResponse>;
		resolve: (d: BankImportDetailResponse) => void;
		reject: (e: unknown) => void;
	};
	function deferred(): Deferred {
		let resolve!: Deferred['resolve'];
		let reject!: Deferred['reject'];
		const promise = new Promise<BankImportDetailResponse>((res, rej) => {
			resolve = res;
			reject = rej;
		});
		return { promise, resolve, reject };
	}

	/**
	 * Monte la page sur deux lignes rejetées, lance deux « Annuler le rejet », et rend les deux
	 * relectures en vol : `ancienne` (la première partie) et `recente`.
	 */
	async function deuxRelecturesEnVol() {
		role.value = 'Comptable';
		const base = detailTroisLignes();
		const deuxRejetees: BankImportDetailResponse = {
			...base,
			transactions: [base.transactions[0], { ...base.transactions[0], id: 2 }],
		};
		const apres: BankImportDetailResponse = {
			...deuxRejetees,
			transactions: deuxRejetees.transactions.map((t) => ({ ...t, autoMatchRejectedAt: null })),
		};
		const ancienne = deferred();
		const recente = deferred();
		getMock
			.mockResolvedValueOnce(deuxRejetees)
			.mockReturnValueOnce(ancienne.promise)
			.mockReturnValueOnce(recente.promise);
		const resolvers: Array<() => void> = [];
		unrejectMock.mockImplementation(() => new Promise<void>((r) => resolvers.push(r)));

		const view = render(Page);
		const boutons = await view.findAllByTestId('detail-tx-unreject');
		await fireEvent.click(boutons[0]);
		await fireEvent.click(boutons[1]);
		await waitFor(() => expect(resolvers).toHaveLength(2));
		resolvers[0]();
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
		resolvers[1]();
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(3));
		return { view, ancienne, recente, deuxRejetees, apres };
	}

	it('V6 — la plus récente réussit, puis la plus ancienne échoue ⇒ aucune bannière, les lignes de la plus récente (M7)', async () => {
		const { view, ancienne, recente, apres } = await deuxRelecturesEnVol();
		recente.resolve(apres);
		await waitFor(() => expect(view.queryByTestId('detail-tx-rejected-on')).toBeNull());
		ancienne.reject({ code: 'INTERNAL_ERROR', message: 'Panne ancienne.', status: 500 });
		await new Promise((r) => setTimeout(r, 0));
		expect(view.queryByTestId('bank-import-detail-error')).toBeNull();
		expect(await view.findAllByTestId('detail-tx-row')).toHaveLength(2);
		expect(view.queryByTestId('detail-tx-rejected-on')).toBeNull();
	});

	it('V7 — la plus récente réussit, puis la plus ancienne réussit avec des données périmées ⇒ les lignes restent celles de la plus récente (M8)', async () => {
		const { view, ancienne, recente, deuxRejetees, apres } = await deuxRelecturesEnVol();
		recente.resolve(apres);
		await waitFor(() => expect(view.queryByTestId('detail-tx-rejected-on')).toBeNull());
		ancienne.resolve(deuxRejetees);
		await new Promise((r) => setTimeout(r, 0));
		expect(view.queryByTestId('detail-tx-rejected-on')).toBeNull();
		expect(await view.findAllByTestId('detail-tx-row')).toHaveLength(2);
	});
});

// Story v016-2b (#816, AC-23) — un relevé saisi s'affiche « Saisie manuelle » (et son
// numéro), son format « Saisie manuelle » ; sa suppression a sa propre notification.
describe('page détail — relevé saisi à la main (Story v016-2b)', () => {
	function manuel(): BankImportDetailResponse {
		return {
			...detail(),
			sourceFormat: 'MANUAL',
			filename: 'saisie-manuelle-2026-03-02-2026-03-04',
			statementId: '9/2026',
			openingBalance: '100.00',
			closingBalance: '110.00',
		};
	}

	it('« Saisie manuelle n° … » au lieu du filename, format « Saisie manuelle », « Saisi le »', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue(manuel());
		const { findByTestId, getByTestId } = render(Page);
		expect((await findByTestId('detail-filename')).textContent).toBe('Saisie manuelle n° 9/2026');
		expect(getByTestId('detail-source-format').textContent).toBe('Saisie manuelle');
		const texte = getByTestId('bank-import-detail').textContent ?? '';
		expect(texte).toContain('Saisi le');
		expect(texte).not.toContain('Fichier');
		expect(texte).not.toContain('saisie-manuelle-');
	});

	it('un import CSV garde « Fichier », son nom et son format', async () => {
		role.value = 'Comptable';
		const { findByTestId, getByTestId } = render(Page);
		expect((await findByTestId('detail-filename')).textContent).toBe('releve-mars.csv');
		expect(getByTestId('detail-source-format').textContent).toBe('CSV');
		expect(getByTestId('bank-import-detail').textContent).toContain('Fichier');
	});

	it('la suppression d’un relevé saisi notifie sans nommer de fichier', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue({ ...manuel(), statementId: null });
		const notify = await import('$lib/shared/utils/notify');
		const apiMod = await import('$lib/features/bank-import/bank-import.api');
		vi.mocked(apiMod.deleteBankImport).mockResolvedValue(undefined);
		const { findByTestId } = render(Page);
		expect((await findByTestId('detail-filename')).textContent).toBe('Saisie manuelle');
		await fireEvent.click(await findByTestId('bank-import-delete-button'));
		await fireEvent.click(await findByTestId('bank-import-delete-submit'));
		await waitFor(() =>
			expect(notify.notifySuccess).toHaveBeenCalledWith(
				'Relevé saisi à la main du 02.03.2026 au 04.03.2026 supprimé.', // v0172 (#880)
			),
		);
	});
});

// v0172-correctifs (#880, AC-C2) — la fiche d'un relevé lit ses deux sortes de dates :
// l'horodatage « Importé le » / « Saisi le » (UTC) à l'heure de Zurich, la période et les
// transactions en forme suisse.
describe('page détail — dates en forme suisse (v0172, #880)', () => {
	pinTimeZone('UTC');

	it('fichier : « Importé le 05.03.2026 11:00 », période 02.03.2026 → 04.03.2026, transaction 02.03.2026', async () => {
		role.value = 'Comptable';
		const { findAllByTestId, container } = render(Page);
		const rows = await findAllByTestId('detail-tx-row');
		expect(rows[0].querySelector('td')?.textContent?.trim()).toBe('02.03.2026');
		const text = container.textContent ?? '';
		expect(text).toMatch(/Importé le\s*05\.03\.2026 11:00/);
		expect(text).toContain('02.03.2026 → 04.03.2026');
		expect(text).not.toMatch(/2026-03-0\d/);
	});

	it('saisie manuelle : « Saisi le 05.03.2026 11:00 »', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue({ ...detail(), sourceFormat: 'MANUAL', filename: 'saisie-manuelle-x' });
		const { findAllByTestId, container } = render(Page);
		await findAllByTestId('detail-tx-row');
		expect(container.textContent).toMatch(/Saisi le\s*05\.03\.2026 11:00/);
		expect(container.textContent).not.toMatch(/2026-03-0\d/);
	});
});

// Story 58-5 (#1549) — « Montant » ne touche plus « Référence » : chaque colonne sauf la dernière
// (Rapprochement) porte `pr-4`, en-tête et rangées. Mutations : `pr-4` retiré du `td` Montant
// seul ; du `th` Montant ; de la deuxième colonne (Montant aussi : Date est la première).
describe('page détail d’import — espacement des colonnes (#1549)', () => {
	it('chaque colonne sauf la dernière porte pr-4, en-tête et rangées', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue(detailTroisLignes());
		const { findByTestId } = render(Page);
		expectTableauEspace(await findByTestId('detail-tx-table'), 'détail d’un import');
	});
});

// Story 94-1 (#1894, D9) — le statut d'une transaction s'affiche dans la langue de l'interface,
// jamais sous sa valeur brute `pending` / `reconciled` ; une valeur inconnue s'affiche telle quelle.
describe('page détail d’import — le statut des transactions (Story 94-1, #1894)', () => {
	it('« À rapprocher » / « Rapprochée » ; la rejetée reste « À rapprocher » et garde « Rejetée le »', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue(detailTroisLignes());
		const { findAllByTestId, container } = render(Page);
		await findAllByTestId('detail-tx-row');
		const statut = (id: number) =>
			container.querySelector(`[data-testid="detail-tx-row"][data-tx-id="${id}"]`)
				?.querySelector('[data-testid="detail-tx-status"]')?.textContent?.trim();
		expect(statut(1)).toBe('À rapprocher');
		expect(statut(2)).toBe('À rapprocher');
		expect(statut(3)).toBe('Rapprochée');
		const texte = container.textContent ?? '';
		expect(texte).not.toContain('pending');
		expect(texte).not.toContain('reconciled');
		expect(container.querySelector('[data-testid="detail-tx-rejected-on"]')).not.toBeNull();
	});

	it('une valeur inconnue s’affiche telle quelle (jamais une cellule vide)', async () => {
		role.value = 'Comptable';
		const d = detail();
		getMock.mockResolvedValue({
			...d,
			transactions: [{ ...d.transactions[0], status: 'autre' as never }],
		});
		const { findByTestId } = render(Page);
		expect((await findByTestId('detail-tx-status')).textContent?.trim()).toBe('autre');
	});
});

describe('page détail d’import — annuler le rapprochement d’un paiement par carte Wise (#1624)', () => {
	it.each([
		['CARD-5', true],
		['FEE-CARD-5', true],
		['TRANSFER-5', false],
		[null, false],
	])('ligne %s : les autres lignes du paiement sont annoncées, %s', async (transactionId, annonce) => {
		role.value = 'Comptable';
		const base = detail();
		getMock.mockResolvedValue({
			...base,
			transactions: [{ ...base.transactions[0], transactionId, status: 'reconciled', matchedEntryId: 9 }],
		});
		getTxMock.mockResolvedValue({
			id: 1,
			status: 'reconciled',
			kind: 'entry',
			matchedEntryId: 9,
			cancellable: true,
			unlinkOnly: false,
			reversalDate: '2026-03-02',
			reversalFiscalYearName: '2026',
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('detail-tx-cancel-reconciliation'));
		await r.findByTestId('reconciliation-cancel-confirm-text');
		expect(r.queryByTestId('reconciliation-cancel-wise-card') !== null).toBe(annonce);
	});
});

// Story 87-6c (AC-4, AC-8, AC-11) — la notice du dé-rapprochement : les avertissements du différé remis
// restent affichés jusqu'au geste suivant ; un groupe liste ses pièces sous l'avertissement.
describe('page détail d’import — l’avertissement du dé-rapprochement (Story 87-6c)', () => {
	const remis = (tax: string, side: string) => ({
		code: 'VAT_DEFERRED_RESTORED_AFTER_TRANSITION',
		details: { tax, year: 2028, period: 1, side },
	});
	const vue = (kind: string, extra: Record<string, unknown> = {}) => ({
		id: 3, status: 'reconciled', amount: '10.00', currency: 'CHF', bookingDate: '2026-03-02', matchedEntryId: 9,
		kind, invoiceId: null, invoiceNumber: null, supplierInvoiceId: null, supplierInvoiceNumber: null,
		internalNumber: null, cancellable: true, unlinkOnly: false, cancelBlockedBy: null, cancelBlockedLabel: null,
		cancelBlockedDocumentId: null, reversalDate: '2026-03-02', reversalFiscalYearName: '2026', ...extra,
	});
	const resultat = (kind: string, extra: Record<string, unknown>) => ({
		bankTransaction: { id: 3, status: 'pending', matchedEntryId: null },
		reversalJournalEntryId: 12, invoiceId: null, supplierInvoiceId: null, kind, cancelledInvoices: [], ...extra,
	});

	async function derapprocher(r: { findByTestId: (id: string) => Promise<HTMLElement> }) {
		await fireEvent.click(await r.findByTestId('detail-tx-cancel-reconciliation'));
		await fireEvent.click(await r.findByTestId('reconciliation-cancel-submit'));
	}

	it('unitaire client : la notice, sans nom de côté ni liste (mutation : notice non posée)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue(detailTroisLignes());
		getTxMock.mockResolvedValue(vue('invoice_settlement', { invoiceId: 5, invoiceNumber: 'F-5' }));
		cancelMock.mockResolvedValue(resultat('invoice_settlement', { invoiceId: 5, warnings: [remis('40.50', 'sale')] }));
		const r = render(Page);
		await derapprocher(r);
		const avis = await r.findByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION');
		expect(avis.textContent).toMatch(/^Cette opération porte 40\.50 de TVA au compte différé/);
		expect(r.queryByTestId('reconciliation-cancel-warning-pieces')).toBeNull();
		// Persistante : la relecture de la page ne l'efface pas.
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
		expect(r.getByTestId('reconciliation-cancel-warnings')).toBeTruthy();
	});

	it('paiement fournisseur : le côté nommé (« Impôt préalable — »)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue(detailTroisLignes());
		getTxMock.mockResolvedValue(vue('supplier_settlement', { supplierInvoiceId: 6 }));
		cancelMock.mockResolvedValue(resultat('supplier_settlement', { supplierInvoiceId: 6, warnings: [remis('81.00', 'purchase')] }));
		const r = render(Page);
		await derapprocher(r);
		const avis = await r.findByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION');
		expect(avis.textContent).toMatch(/^Impôt préalable — Cette opération porte 81\.00 de TVA/);
	});

	it('groupe : un avertissement, la liste des pièces dessous, chacune liée à sa fiche (mutation : liste omise)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue(detailTroisLignes());
		const pieces = [
			{ kind: 'invoice', id: 7, number: 'F-7' },
			{ kind: 'invoice', id: 8, number: null },
		];
		getTxMock.mockResolvedValue(
			vue('grouped_settlement', {
				groupedInvoices: pieces.map((p) => ({ ...p, amount: '10.0000' })),
				gap: '0.00', differenceAccount: null, cancelBlockedInvoice: null,
			}),
		);
		cancelMock.mockResolvedValue(
			resultat('grouped_settlement', { cancelledInvoices: pieces, warnings: [remis('121.50', 'sale')] }),
		);
		const r = render(Page);
		await derapprocher(r);
		expect(await r.findAllByTestId('invoice-warning-VAT_DEFERRED_RESTORED_AFTER_TRANSITION')).toHaveLength(1);
		const liens = r.getAllByTestId('reconciliation-cancel-warning-piece');
		expect(liens.map((a) => [a.textContent?.trim(), a.getAttribute('href')])).toEqual([
			['F-7', '/invoices/7'],
			['#8', '/invoices/8'],
		]);
	});

	it('sans avertissement : aucune notice', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue(detailTroisLignes());
		getTxMock.mockResolvedValue(vue('invoice_settlement', { invoiceId: 5 }));
		cancelMock.mockResolvedValue(resultat('invoice_settlement', { invoiceId: 5, warnings: [] }));
		const r = render(Page);
		await derapprocher(r);
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
		expect(r.queryByTestId('reconciliation-cancel-warnings')).toBeNull();
	});
});

// Story 120-7a (#2284) — un ancien nom trompeur se lit dans l’ordre de ses caractères.
describe('page détail d’import — nom trompeur (Story 120-7a, #2284)', () => {
	it('l’en-tête, puis la notification de suppression (mutation : `isolateName` retiré)', async () => {
		role.value = 'Comptable';
		getMock.mockResolvedValue({ ...detail(), filename: NOM_TROMPEUR });
		const { findByTestId } = render(Page);
		expectNomLisible((await findByTestId('detail-filename')).textContent);
		await fireEvent.click(await findByTestId('bank-import-delete-button'));
		await fireEvent.click(await findByTestId('bank-import-delete-submit'));
		await waitFor(() => expect(notifySuccess).toHaveBeenCalledTimes(1));
		expectNomLisible(vi.mocked(notifySuccess).mock.calls[0][0]);
	});
});
