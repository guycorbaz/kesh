// Story tva4b-5 (AC-1 à AC-7, AC-14) — le panneau de comptabilisation d'un décompte déposé : lecture
// sans course, avis `NOT_FILED` et `METHOD_NOT_SERVED`, proposition, dialogue d'aperçu (lignes,
// totaux, sens, avertissements et blocages par le message du serveur), date et compte d'arrondi
// relus au serveur, delta, corps du POST, comptabilisé (lien, annulation sans motif, raisons),
// refus et courses (conflit, issue inconnue sans rejeu, `PROPOSAL_CHANGED`, `VALIDATION_ERROR`).

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	getSettlement: vi.fn(),
	settle: vi.fn(),
	cancel: vi.fn(),
	fetchAccounts: vi.fn(),
	notifySuccess: vi.fn(),
	notifyError: vi.fn(),
	messages: {} as Record<string, string>,
}));

vi.mock('./vat-return-settlement.api', () => ({
	getVatSettlement: m.getSettlement,
	settleVatReturn: m.settle,
	cancelVatSettlement: m.cancel,
	getVatPaymentProposal: vi.fn(),
	setVatReturnPayment: vi.fn(),
	readVatReturnPayment: vi.fn(),
}));
vi.mock('$lib/features/accounts/accounts.api', () => ({ fetchAccounts: m.fetchAccounts }));
vi.mock('$lib/shared/utils/notify', () => ({
	notifySuccess: m.notifySuccess,
	notifyError: m.notifyError,
	notifyInfo: vi.fn(),
	notifyWarning: vi.fn(),
}));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return {
		i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec(m.messages)(k, f, a),
		i18nLocale: () => 'fr-CH',
	};
});

import VatReturnSettlementPanel from './VatReturnSettlementPanel.svelte';
import { differee, erreur, propositionDeDecompte, vueComptabilisee, vueProposee } from './vat-returns.test-helper';
import type { AccountResponse } from '$lib/features/accounts/accounts.types';

const onStale = vi.fn();

function rendre(p: { returnId?: number; canWrite?: boolean; readOnly?: boolean; method?: string } = {}) {
	return render(VatReturnSettlementPanel, {
		returnId: p.returnId ?? 8,
		canWrite: p.canWrite ?? true,
		readOnly: p.readOnly ?? false,
		onStale,
		...(p.method === undefined ? {} : { method: p.method }),
	});
}

function compte(id: number, number: string, name: string): AccountResponse {
	return {
		id,
		companyId: 1,
		number,
		name,
		accountType: 'Expense',
		parentId: null,
		active: true,
		role: null,
		postable: true,
		letterable: false,
	} as AccountResponse;
}

const espaces = (t: string | null | undefined) => (t ?? '').replace(/\s+/g, ' ');
const confirmer = () => screen.getByTestId('vat-return-settle-confirm') as HTMLButtonElement;

async function ouvrirLeDialogue() {
	await waitFor(() => expect(screen.getByTestId('vat-return-settle')).toBeTruthy());
	await fireEvent.click(screen.getByTestId('vat-return-settle'));
	await waitFor(() => expect(screen.getByTestId('vat-return-settle-dialog')).toBeTruthy());
}

beforeEach(() => {
	for (const f of [m.getSettlement, m.settle, m.cancel, m.fetchAccounts, m.notifySuccess, m.notifyError, onStale]) f.mockReset();
	m.messages = {};
	m.getSettlement.mockResolvedValue(vueProposee());
	m.fetchAccounts.mockResolvedValue([compte(31, '6940', 'Différences d’arrondi'), compte(32, '6941', 'Autres écarts')]);
});

describe('AC-1 — lecture et états', () => {
	it('lit GET …/settlement au montage ; chargement en role=status', async () => {
		const d = differee<unknown>();
		m.getSettlement.mockReturnValue(d.promise);
		rendre();
		expect(m.getSettlement).toHaveBeenCalledWith(8);
		expect(screen.getByTestId('vat-return-settlement-loading').getAttribute('role')).toBe('status');
		d.resolve(vueProposee());
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-pending')).toBeTruthy());
	});

	it('erreur : message du serveur en role=alert, et Relire', async () => {
		m.getSettlement.mockRejectedValueOnce(erreur(500, 'INTERNAL', {}, 'Panne.'));
		rendre();
		const e = await screen.findByTestId('vat-return-settlement-error');
		expect(e.getAttribute('role')).toBe('alert');
		expect(e.textContent).toContain('Panne.');
		await fireEvent.click(screen.getByTestId('vat-return-settlement-reload'));
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-pending')).toBeTruthy());
	});

	it('la réponse d’un returnId précédent est ignorée', async () => {
		const ancienne = differee<unknown>();
		m.getSettlement.mockReturnValueOnce(ancienne.promise).mockResolvedValueOnce(vueComptabilisee());
		const r = rendre({ returnId: 7 });
		await r.rerender({ returnId: 8, canWrite: true, readOnly: false, onStale });
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-done')).toBeTruthy());
		ancienne.resolve(vueProposee());
		await new Promise((res) => setTimeout(res, 0));
		expect(screen.getByTestId('vat-return-settlement-done')).toBeTruthy();
		expect(screen.queryByTestId('vat-return-settlement-pending')).toBeNull();
	});

	it('409 VAT_RETURN_NOT_FILED : un avis d’information, ni erreur ni bouton ni Relire', async () => {
		m.getSettlement.mockRejectedValueOnce(erreur(409, 'VAT_RETURN_NOT_FILED', { status: 'reopened' }, 'Rouvert : pas encore.'));
		rendre();
		const avis = await screen.findByTestId('vat-return-settlement-not-filed');
		expect(avis.textContent).toContain('Rouvert : pas encore.');
		expect(screen.queryByTestId('vat-return-settlement-error')).toBeNull();
		expect(screen.queryByTestId('vat-return-settlement-reload')).toBeNull();
		expect(screen.queryByTestId('vat-return-settle')).toBeNull();
	});

	it('Story 86-5b (revue P5, M1) — méthode simple, version rouverte : aucune comptabilisation promise', async () => {
		m.getSettlement.mockRejectedValueOnce(
			erreur(409, 'VAT_RETURN_NOT_FILED', { status: 'reopened' }, 'Ce décompte est rouvert : son rectificatif se comptabilise.'),
		);
		rendre({ method: 'net_tax_rate' });
		const avis = await screen.findByTestId('vat-return-settlement-not-served');
		expect(avis.textContent).toContain('ni ce décompte ni son rectificatif');
		expect(avis.textContent).toContain('Passez l’écriture à la main depuis le journal');
		// Passe P6 (M1) : la même phrase, comptes nommés.
		expect(screen.getByTestId('vat-return-settlement-manual-entry').textContent).toContain('au crédit du compte au rôle « Décompte TVA »');
		// Revue P7 (L1) : la version rouverte peut avoir déjà son écriture ; reste l'écart.
		expect(screen.getByTestId('vat-return-settlement-manual-entry-delta').textContent).toContain(
			'passez seulement l’écart avec ce qui est déjà passé',
		);
		expect(avis.textContent).not.toContain('se comptabilise');
		expect(screen.queryByTestId('vat-return-settlement-not-filed')).toBeNull();
	});
});

describe('AC-2 — non comptabilisé', () => {
	it('Comptable : la phrase et Comptabiliser…', async () => {
		rendre();
		const p = await screen.findByTestId('vat-return-settlement-pending');
		expect(p.textContent).toContain('Ce décompte n’est pas encore comptabilisé.');
		expect(screen.getByTestId('vat-return-settle')).toBeTruthy();
	});

	it('Lecteur, ou readOnly : la phrase seule', async () => {
		const r = rendre({ canWrite: false });
		await screen.findByTestId('vat-return-settlement-pending');
		expect(screen.queryByTestId('vat-return-settle')).toBeNull();
		r.unmount();
		rendre({ readOnly: true });
		await screen.findByTestId('vat-return-settlement-pending');
		expect(screen.queryByTestId('vat-return-settle')).toBeNull();
	});

	it('nothingToPost : rien à comptabiliser, aucun bouton', async () => {
		m.getSettlement.mockResolvedValue(vueProposee({ nothingToPost: true }));
		rendre();
		const n = await screen.findByTestId('vat-return-settlement-nothing');
		expect(n.textContent).toContain('L’écart avec les écritures déjà passées est nul : rien à comptabiliser.');
		expect(screen.queryByTestId('vat-return-settle')).toBeNull();
	});
});

describe('AC-3 — le dialogue : l’aperçu tel que servi', () => {
	it('Comptabiliser… relit la proposition, puis montre libellé, lignes, totaux et sens', async () => {
		rendre();
		await ouvrirLeDialogue();
		expect(m.getSettlement).toHaveBeenCalledTimes(2);
		const dlg = screen.getByTestId('vat-return-settle-dialog');
		expect(within(dlg).getByTestId('vat-return-settle-label').textContent).toContain('Décompte TVA du 01.04.2025 au 30.06.2025');
		const lignes = within(dlg).getAllByTestId('vat-return-settle-line');
		expect(lignes.map((l) => l.getAttribute('data-kind'))).toEqual(['vat', 'vat', 'settlement']);
		expect(espaces(lignes[2].textContent)).toContain('2201');
		expect(espaces(lignes[2].textContent)).toContain('Décompte TVA');
		expect(espaces(within(dlg).getByTestId('vat-return-settle-totals').textContent)).toContain('350.00');
		expect(espaces(within(dlg).getByTestId('vat-return-settle-amount').textContent)).toContain('338.89 à payer à l’AFC');
	});

	it('remboursement : « à recevoir de l’AFC »', async () => {
		m.getSettlement.mockResolvedValue(vueProposee({ settlementAmount: '-120.00' }));
		rendre();
		await ouvrirLeDialogue();
		expect(espaces(screen.getByTestId('vat-return-settle-amount').textContent)).toContain('120.00 à recevoir de l’AFC');
	});

	it('avertissements et blocages par le message du serveur ; blocages en role=alert ; Confirmer inactif ; lien Plan comptable', async () => {
		m.getSettlement.mockResolvedValue(
			vueProposee({
				warnings: [{ code: 'VAT_SETTLEMENT_CODE_NEUF', params: {}, message: 'Avertissement servi.' }],
				blockers: [{ code: 'VAT_SETTLEMENT_ACCOUNT_MISSING', params: {}, message: 'Aucun compte de décompte.' }],
			}),
		);
		rendre();
		await ouvrirLeDialogue();
		expect(screen.getByTestId('vat-return-settle-warnings').textContent).toContain('Avertissement servi.');
		expect(screen.getByTestId('vat-return-settle-warnings').textContent).not.toContain('Kesh signale un point');
		const b = screen.getByTestId('vat-return-settle-blockers');
		expect(b.getAttribute('role')).toBe('alert');
		expect(b.textContent).toContain('Aucun compte de décompte.');
		expect(screen.getByTestId('vat-return-settle-accounts-link').getAttribute('href')).toBe('/accounts');
		expect(confirmer().disabled).toBe(true);
	});
});

describe('AC-4 — date, compte d’arrondi, delta, confirmation', () => {
	it('corps exact : version, date et fingerprint de la proposition, sans compte d’arrondi sans écart', async () => {
		m.settle.mockResolvedValue({ vatReturn: {}, entry: { id: 501, number: 42, date: '2025-06-30' }, warnings: [] });
		rendre();
		await ouvrirLeDialogue();
		expect((screen.getByTestId('vat-return-settle-date') as HTMLInputElement).value).toBe('2025-06-30');
		expect(screen.queryByTestId('vat-return-settle-rounding')).toBeNull();
		await fireEvent.click(confirmer());
		await waitFor(() => expect(m.settle).toHaveBeenCalled());
		expect(m.settle).toHaveBeenCalledWith(8, { version: 3, date: '2025-06-30', fingerprint: 'fp-1' });
		await waitFor(() => expect(screen.queryByTestId('vat-return-settle-dialog')).toBeNull());
		expect(m.notifySuccess).toHaveBeenCalledWith('Écriture de décompte passée.');
		expect(onStale).toHaveBeenCalled();
	});

	it('date modifiée : aperçu relu avec ?date=, puis le fingerprint et la version de la dernière réponse', async () => {
		m.settle.mockResolvedValue({ vatReturn: {}, entry: { id: 501, number: 42, date: '2025-07-15' }, warnings: [] });
		rendre();
		await ouvrirLeDialogue();
		m.getSettlement.mockResolvedValue(
			vueProposee(
				{
					date: '2025-07-15',
					fingerprint: 'fp-2',
					warnings: [{ code: 'VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD', params: {}, message: 'Hors de la période.' }],
				},
				5,
			),
		);
		await fireEvent.change(screen.getByTestId('vat-return-settle-date'), { target: { value: '2025-07-15' } });
		await waitFor(() => expect(m.getSettlement).toHaveBeenLastCalledWith(8, { date: '2025-07-15', roundingAccountId: null }));
		await waitFor(() => expect(screen.getByTestId('vat-return-settle-warnings').textContent).toContain('Hors de la période.'));
		await fireEvent.click(confirmer());
		await waitFor(() => expect(m.settle).toHaveBeenCalledWith(8, { version: 5, date: '2025-07-15', fingerprint: 'fp-2' }));
	});

	it('date vide : Confirmer inactif', async () => {
		rendre();
		await ouvrirLeDialogue();
		await fireEvent.change(screen.getByTestId('vat-return-settle-date'), { target: { value: '' } });
		expect(confirmer().disabled).toBe(true);
	});

	it('compte d’arrondi : prérempli, changé → aperçu avec les deux choix, puis envoyé', async () => {
		const avecArrondi = (accountId: number | null, fp: string, blockers: { code: string; params: Record<string, unknown>; message: string }[] = []) =>
			vueProposee({ rounding: { amount: '0.01', accountId, proposedAccountId: 31 }, fingerprint: fp, blockers });
		m.getSettlement.mockResolvedValue(avecArrondi(31, 'fp-r1'));
		m.settle.mockResolvedValue({ vatReturn: {}, entry: { id: 501, number: 42, date: '2025-06-30' }, warnings: [] });
		rendre();
		await ouvrirLeDialogue();
		const champ = await screen.findByRole('textbox', { name: 'Compte d’arrondi' });
		await waitFor(() => expect((champ as HTMLInputElement).value).toContain('6940'));
		m.getSettlement.mockResolvedValue(avecArrondi(32, 'fp-r2'));
		await fireEvent.input(champ, { target: { value: '6941' } });
		const option = (await screen.findAllByRole('option')).find((o) => o.textContent?.includes('6941'));
		await fireEvent.mouseDown(option as HTMLElement);
		await waitFor(() => expect(m.getSettlement).toHaveBeenLastCalledWith(8, { date: '2025-06-30', roundingAccountId: 32 }));
		await waitFor(() => expect(confirmer().disabled).toBe(false));
		await fireEvent.click(confirmer());
		await waitFor(() =>
			expect(m.settle).toHaveBeenCalledWith(8, { version: 3, date: '2025-06-30', roundingAccountId: 32, fingerprint: 'fp-r2' }),
		);
	});

	it('compte d’arrondi manquant : blocage servi, Confirmer inactif', async () => {
		m.getSettlement.mockResolvedValue(
			vueProposee({
				rounding: { amount: '0.01', accountId: null, proposedAccountId: null },
				blockers: [{ code: 'VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING', params: {}, message: 'Aucun compte d’arrondi.' }],
			}),
		);
		rendre();
		await ouvrirLeDialogue();
		expect(screen.getByTestId('vat-return-settle-rounding')).toBeTruthy();
		expect(screen.getByTestId('vat-return-settle-blockers').textContent).toContain('Aucun compte d’arrondi.');
		expect(confirmer().disabled).toBe(true);
	});

	it('delta d’un rectificatif : les écritures précédentes, liens ; ligne previous légendée', async () => {
		m.getSettlement.mockResolvedValue(
			vueProposee({
				basis: 'correction',
				previousEntries: [{ entryId: 77, entryNumber: 12, entryDate: '2025-06-30', returnId: 7, revision: 1 }],
				lines: [
					...propositionDeDecompte().lines,
					{ accountId: 40, accountNumber: '2209', accountName: 'Ancien', kind: 'previous', debit: '1.00', credit: '0.00' },
				],
			}),
		);
		rendre();
		await ouvrirLeDialogue();
		const delta = screen.getByTestId('vat-return-settle-delta');
		expect(espaces(delta.textContent)).toContain('Seul l’écart est comptabilisé');
		expect(espaces(delta.textContent)).toContain('n° 12 du 30.06.2025');
		const lien = within(delta).getByRole('link');
		expect(lien.getAttribute('href')).toBe('/journal-entries/77');
		expect(lien.getAttribute('target')).toBe('_blank');
		const prev = screen.getAllByTestId('vat-return-settle-line').find((l) => l.getAttribute('data-kind') === 'previous');
		expect(prev?.textContent).toContain('ancien compte : contre-passé');
	});

	it('rectificatif sans version précédente comptabilisée : la phrase du décompte entier', async () => {
		m.getSettlement.mockResolvedValue(vueProposee({ basis: 'correction', previousEntries: [] }));
		rendre();
		await ouvrirLeDialogue();
		expect(espaces(screen.getByTestId('vat-return-settle-delta').textContent)).toContain(
			'Aucune version précédente n’est comptabilisée : cette écriture porte le décompte entier.',
		);
	});

	it('concordance (C-5-18) : ses lignes sont déjà la différence de l’année', async () => {
		m.getSettlement.mockResolvedValue(vueProposee({ basis: 'annual', previousEntries: [] }));
		rendre();
		await ouvrirLeDialogue();
		const t = espaces(screen.getByTestId('vat-return-settle-delta').textContent);
		expect(t).toContain('la concordance ne porte que les différences de l’année avec les décomptes déposés');
		expect(t).not.toContain('décompte entier');
	});

	it('succès : les warnings de la réponse affichés par leur message', async () => {
		m.settle.mockResolvedValue({
			vatReturn: {},
			entry: { id: 501, number: 42, date: '2025-06-30' },
			warnings: [{ code: 'VAT_SETTLEMENT_NON_VAT_ACCOUNT', params: {}, message: 'Compte sans rôle.' }],
		});
		rendre();
		await ouvrirLeDialogue();
		m.getSettlement.mockResolvedValue(vueComptabilisee());
		await fireEvent.click(confirmer());
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-warnings').textContent).toContain('Compte sans rôle.'));
	});
});

describe('AC-5 — comptabilisé', () => {
	it('la phrase et le lien pour tous ; Annuler… pour le Comptable', async () => {
		m.getSettlement.mockResolvedValue(vueComptabilisee());
		rendre();
		const done = await screen.findByTestId('vat-return-settlement-done');
		expect(espaces(done.textContent)).toContain('Comptabilisé par l’écriture n° 42 du 30.06.2025');
		expect(screen.getByTestId('vat-return-settlement-entry').getAttribute('href')).toBe('/journal-entries/501');
		expect(screen.getByTestId('vat-return-settlement-cancel')).toBeTruthy();
	});

	it('Lecteur et readOnly : le lien, sans bouton', async () => {
		m.getSettlement.mockResolvedValue(vueComptabilisee());
		const r = rendre({ canWrite: false });
		await screen.findByTestId('vat-return-settlement-entry');
		expect(screen.queryByTestId('vat-return-settlement-cancel')).toBeNull();
		r.unmount();
		rendre({ readOnly: true });
		await screen.findByTestId('vat-return-settlement-entry');
		expect(screen.queryByTestId('vat-return-settlement-cancel')).toBeNull();
	});

	it('annuler : confirmation sans champ, DELETE { version } de la lecture, toast, relecture', async () => {
		m.getSettlement.mockResolvedValue(vueComptabilisee({}, 6));
		m.cancel.mockResolvedValue({ vatReturn: {}, reversalEntry: { id: 502, number: 43, date: '2025-06-30' } });
		rendre();
		await fireEvent.click(await screen.findByTestId('vat-return-settlement-cancel'));
		const dlg = await screen.findByTestId('vat-return-settlement-cancel-dialog');
		expect(espaces(dlg.textContent)).toContain('L’écriture n° 42 sera contre-passée');
		expect(dlg.querySelectorAll('input, textarea').length).toBe(0);
		m.getSettlement.mockResolvedValue(vueProposee({}, 7));
		await fireEvent.click(screen.getByTestId('vat-return-settlement-cancel-confirm'));
		await waitFor(() => expect(m.cancel).toHaveBeenCalledWith(8, 6));
		expect(m.notifySuccess).toHaveBeenCalledWith('Comptabilisation annulée.');
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-pending')).toBeTruthy());
		expect(onStale).toHaveBeenCalled();
	});

	for (const [code, phrase] of [
		['VAT_SETTLEMENT_PAID', 'Le paiement est rapproché : annulez d’abord le rapprochement, depuis le détail de l’import bancaire.'],
		['VAT_SETTLEMENT_LATER_VERSION_SETTLED', 'Une version plus récente est comptabilisée : annulez d’abord la sienne.'],
	]) {
		it(`cancellable faux (${code}) : la raison à la place du bouton`, async () => {
			m.getSettlement.mockResolvedValue(vueComptabilisee({ cancellable: false, cancelBlockedBy: code }));
			rendre();
			const raison = await screen.findByTestId('vat-return-settlement-cancel-blocked');
			expect(raison.textContent).toContain(phrase);
			expect(screen.queryByTestId('vat-return-settlement-cancel')).toBeNull();
		});
	}

	it('refus d’un gel au DELETE : message dans la confirmation, seul Fermer reste actif', async () => {
		m.getSettlement.mockResolvedValue(vueComptabilisee());
		m.cancel.mockRejectedValue(erreur(409, 'PERIOD_LOCKED', {}, 'Période verrouillée.'));
		rendre();
		await fireEvent.click(await screen.findByTestId('vat-return-settlement-cancel'));
		await fireEvent.click(await screen.findByTestId('vat-return-settlement-cancel-confirm'));
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-cancel-error').textContent).toContain('Période verrouillée.'));
		expect((screen.getByTestId('vat-return-settlement-cancel-confirm') as HTMLButtonElement).disabled).toBe(true);
		expect((screen.getByTestId('vat-return-settlement-cancel-close') as HTMLButtonElement).disabled).toBe(false);
	});
});

describe('AC-7 — refus du DELETE …/settlement (un test par famille)', () => {
	/** Ouvre la confirmation d'annulation d'un décompte comptabilisé (version 6) et confirme. */
	async function confirmerAnnulation() {
		await fireEvent.click(await screen.findByTestId('vat-return-settlement-cancel'));
		await fireEvent.click(await screen.findByTestId('vat-return-settlement-cancel-confirm'));
	}

	for (const [titre, err] of [
		['coupure', erreur(0, 'NETWORK_ERROR', {}, 'coupure')],
		['5xx (panne au COMMIT)', erreur(503, 'SERVICE_UNAVAILABLE', {}, 'Indisponible.')],
	] as const) {
		it(`issue inconnue (${titre}) : la phrase, la relecture et l’hôte, aucun rejeu`, async () => {
			m.getSettlement.mockResolvedValueOnce(vueComptabilisee({}, 6)).mockResolvedValue(vueProposee({}, 7));
			m.cancel.mockRejectedValue(err);
			rendre();
			await confirmerAnnulation();
			await waitFor(() => expect(screen.getByTestId('vat-return-settlement-message').textContent).toContain('La réponse n’est pas parvenue'));
			await waitFor(() => expect(screen.getByTestId('vat-return-settlement-pending')).toBeTruthy());
			expect(screen.queryByTestId('vat-return-settlement-cancel-dialog')).toBeNull();
			expect(onStale).toHaveBeenCalled();
			expect(m.cancel).toHaveBeenCalledTimes(1);
		});
	}

	it('conflit de version : la phrase du conflit, confirmation fermée, relecture, onStale', async () => {
		m.getSettlement.mockResolvedValue(vueComptabilisee({}, 6));
		m.cancel.mockRejectedValue(erreur(409, 'OPTIMISTIC_LOCK_CONFLICT'));
		rendre();
		await confirmerAnnulation();
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-message').textContent).toContain('Le décompte a changé'));
		expect(screen.queryByTestId('vat-return-settlement-cancel-dialog')).toBeNull();
		expect(m.getSettlement.mock.calls.length).toBeGreaterThan(1);
		expect(onStale).toHaveBeenCalled();
		expect(m.cancel).toHaveBeenCalledTimes(1);
	});

	it('404 VAT_RETURN_NOT_FOUND : confirmation fermée, onStale', async () => {
		m.getSettlement.mockResolvedValue(vueComptabilisee({}, 6));
		m.cancel.mockRejectedValue(erreur(404, 'VAT_RETURN_NOT_FOUND'));
		rendre();
		await confirmerAnnulation();
		await waitFor(() => expect(onStale).toHaveBeenCalled());
		expect(screen.queryByTestId('vat-return-settlement-cancel-dialog')).toBeNull();
		expect(screen.queryByTestId('vat-return-settlement-cancel-error')).toBeNull();
	});

	for (const [code, phrase] of [
		['VAT_SETTLEMENT_PAID', 'Le paiement est rapproché : annulez d’abord le rapprochement, depuis le détail de l’import bancaire.'],
		['VAT_SETTLEMENT_LATER_VERSION_SETTLED', 'Une version plus récente est comptabilisée : annulez d’abord la sienne.'],
	]) {
		it(`${code} : le message du serveur suivi de la raison, relecture sans l’hôte`, async () => {
			m.getSettlement.mockResolvedValue(vueComptabilisee({}, 6));
			m.cancel.mockRejectedValue(erreur(409, code, {}, `Refus ${code}.`));
			rendre();
			await confirmerAnnulation();
			await waitFor(() => expect(screen.getByTestId('vat-return-settlement-message').textContent).toBe(`Refus ${code}. ${phrase}`));
			expect(screen.queryByTestId('vat-return-settlement-cancel-dialog')).toBeNull();
			await waitFor(() => expect(m.getSettlement.mock.calls.length).toBeGreaterThan(1));
			expect(onStale).not.toHaveBeenCalled();
			expect(m.cancel).toHaveBeenCalledTimes(1);
		});
	}

	for (const code of ['VAT_RETURN_NOT_FILED', 'VAT_RETURN_ALREADY_SETTLED']) {
		it(`${code} : le message, confirmation fermée, relecture du panneau et de l’hôte, aucun rejeu`, async () => {
			m.getSettlement.mockResolvedValueOnce(vueComptabilisee({}, 6)).mockResolvedValue(vueProposee({}, 7));
			m.cancel.mockRejectedValue(erreur(409, code, {}, `Refus ${code}.`));
			rendre();
			await confirmerAnnulation();
			await waitFor(() => expect(screen.getByTestId('vat-return-settlement-message').textContent).toBe(`Refus ${code}.`));
			expect(screen.queryByTestId('vat-return-settlement-cancel-dialog')).toBeNull();
			await waitFor(() => expect(m.getSettlement.mock.calls.length).toBeGreaterThan(1));
			expect(onStale).toHaveBeenCalled();
			expect(m.cancel).toHaveBeenCalledTimes(1);
		});
	}

	it('VAT_RETURN_NOT_SETTLED : le message, relecture du panneau et de l’hôte', async () => {
		m.getSettlement.mockResolvedValueOnce(vueComptabilisee({}, 6)).mockResolvedValue(vueProposee({}, 7));
		m.cancel.mockRejectedValue(erreur(409, 'VAT_RETURN_NOT_SETTLED', {}, 'Pas comptabilisé.'));
		rendre();
		await confirmerAnnulation();
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-message').textContent).toBe('Pas comptabilisé.'));
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-pending')).toBeTruthy());
		expect(onStale).toHaveBeenCalled();
	});
});

describe('AC-6 — TDFN et taux forfaitaire', () => {
	it('409 METHOD_NOT_SERVED : avis, message du serveur puis la phrase, aucun bouton', async () => {
		m.getSettlement.mockRejectedValue(erreur(409, 'VAT_SETTLEMENT_METHOD_NOT_SERVED', { method: 'net_tax_rate' }, 'Pas encore.'));
		rendre();
		const avis = await screen.findByTestId('vat-return-settlement-not-served');
		expect(espaces(avis.textContent)).toContain('Pas encore.');
		// Story 86-5b (passe P6, M1) : la phrase de l'écriture nomme ses comptes, comme l'écart du rectificatif.
		const ecriture = espaces(screen.getByTestId('vat-return-settlement-manual-entry').textContent);
		expect(ecriture).toContain('Passez l’écriture à la main depuis le journal');
		expect(ecriture).toContain('l’impôt des ventes au débit d’un compte de produits');
		expect(ecriture).toContain('au crédit du compte au rôle « Décompte TVA »');
		expect(ecriture).toContain('jamais au compte au rôle « TVA due »');
		expect(espaces(avis.textContent)).toContain('Le paiement se suit ci-dessous comme pour tout décompte.');
		// Revue P7 (L1) : un décompte initial déposé porte tout l'impôt, pas seulement l'écart.
		expect(screen.queryByTestId('vat-return-settlement-manual-entry-delta')).toBeNull();
		expect(screen.queryByTestId('vat-return-settlement-error')).toBeNull();
		expect(screen.queryByTestId('vat-return-settlement-reload')).toBeNull();
	});
});

describe('Story 86-5b (revue P7, L1) — rectificatif déposé en méthode simple', () => {
	it('notServed et deltaOnly : la phrase de l’écriture, puis « seulement l’écart »', async () => {
		m.getSettlement.mockRejectedValue(erreur(409, 'VAT_SETTLEMENT_METHOD_NOT_SERVED', { method: 'net_tax_rate' }, 'Pas encore.'));
		render(VatReturnSettlementPanel, { returnId: 8, canWrite: true, onStale, method: 'net_tax_rate', deltaOnly: true });
		await screen.findByTestId('vat-return-settlement-not-served');
		expect(screen.getByTestId('vat-return-settlement-manual-entry-delta').textContent).toBe(
			'Pour ce décompte, passez seulement l’écart avec ce qui est déjà passé.',
		);
	});
});

describe('Story 86-9 (renvoi de la P8 de 86-5b, L2) — version initiale remplacée, en lecture seule', () => {
	it('notFiled, lecture seule, sans deltaOnly : pas de « seulement l’écart » ; en écriture, la phrase reste', async () => {
		m.getSettlement.mockRejectedValue(
			erreur(409, 'VAT_RETURN_NOT_FILED', { status: 'superseded' }, 'Remplacé.'),
		);
		const r = render(VatReturnSettlementPanel, { returnId: 8, canWrite: true, readOnly: true, onStale, method: 'net_tax_rate' });
		await screen.findByTestId('vat-return-settlement-not-served');
		expect(screen.queryByTestId('vat-return-settlement-manual-entry-delta')).toBeNull();
		r.unmount();
		render(VatReturnSettlementPanel, { returnId: 8, canWrite: true, readOnly: true, onStale, method: 'net_tax_rate', deltaOnly: true });
		await screen.findByTestId('vat-return-settlement-not-served');
		expect(screen.getByTestId('vat-return-settlement-manual-entry-delta')).toBeTruthy();
	});
});

describe('AC-7 — refus et courses', () => {
	it('issue inconnue : phrase, relecture, aucun rejeu', async () => {
		m.settle.mockRejectedValue(erreur(0, 'NETWORK_ERROR', {}, 'coupure'));
		rendre();
		await ouvrirLeDialogue();
		m.getSettlement.mockResolvedValue(vueComptabilisee());
		await fireEvent.click(confirmer());
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-message').textContent).toContain('La réponse n’est pas parvenue'));
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-done')).toBeTruthy());
		expect(m.settle).toHaveBeenCalledTimes(1);
	});

	it('5xx au POST (panne au COMMIT) : issue inconnue, relecture, aucun rejeu', async () => {
		m.settle.mockRejectedValue(erreur(503, 'SERVICE_UNAVAILABLE', {}, 'Indisponible.'));
		rendre();
		await ouvrirLeDialogue();
		m.getSettlement.mockResolvedValue(vueComptabilisee());
		await fireEvent.click(confirmer());
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-message').textContent).toContain('La réponse n’est pas parvenue'));
		await waitFor(() => expect(screen.getByTestId('vat-return-settlement-done')).toBeTruthy());
		expect(screen.queryByTestId('vat-return-settle-error')).toBeNull();
		expect(onStale).toHaveBeenCalled();
		expect(m.settle).toHaveBeenCalledTimes(1);
	});

	it('aperçu en échec (autre que VALIDATION_ERROR) : message dans le dialogue, Confirmer inactif jusqu’à un aperçu valide', async () => {
		rendre();
		await ouvrirLeDialogue();
		expect(confirmer().disabled).toBe(false);
		m.getSettlement.mockRejectedValueOnce(erreur(500, 'INTERNAL', {}, 'Panne de l’aperçu.'));
		await fireEvent.change(screen.getByTestId('vat-return-settle-date'), { target: { value: '2025-07-15' } });
		await waitFor(() => expect(screen.getByTestId('vat-return-settle-error').textContent).toContain('Panne de l’aperçu.'));
		expect(confirmer().disabled).toBe(true);
		m.getSettlement.mockResolvedValue(vueProposee({ date: '2025-06-30', fingerprint: 'fp-3' }));
		await fireEvent.change(screen.getByTestId('vat-return-settle-date'), { target: { value: '2025-06-30' } });
		await waitFor(() => expect(confirmer().disabled).toBe(false));
		expect(screen.queryByTestId('vat-return-settle-error')).toBeNull();
	});

	it('refus d’un geste puis changement de date : le message du refus s’efface', async () => {
		m.settle.mockRejectedValue(erreur(409, 'PERIOD_LOCKED', {}, 'Période verrouillée.'));
		rendre();
		await ouvrirLeDialogue();
		await fireEvent.click(confirmer());
		await waitFor(() => expect(screen.getByTestId('vat-return-settle-error').textContent).toContain('Période verrouillée.'));
		const d = differee<unknown>();
		m.getSettlement.mockReturnValueOnce(d.promise);
		await fireEvent.change(screen.getByTestId('vat-return-settle-date'), { target: { value: '2025-07-15' } });
		expect(screen.queryByTestId('vat-return-settle-error')).toBeNull();
		d.resolve(vueProposee({ date: '2025-07-15' }));
	});

	it('VALIDATION_ERROR qui nomme le compte d’arrondi : sous son champ, non sous la date ; Confirmer inactif', async () => {
		m.getSettlement.mockResolvedValue(vueProposee({ rounding: { amount: '0.01', accountId: 31, proposedAccountId: 31 }, fingerprint: 'fp-r1' }));
		rendre();
		await ouvrirLeDialogue();
		const champ = await screen.findByRole('textbox', { name: 'Compte d’arrondi' });
		await waitFor(() => expect((champ as HTMLInputElement).value).toContain('6940'));
		m.getSettlement.mockRejectedValue(erreur(400, 'VALIDATION_ERROR', {}, 'paramètre « roundingAccountId » invalide'));
		await fireEvent.input(champ, { target: { value: '6941' } });
		const option = (await screen.findAllByRole('option')).find((o) => o.textContent?.includes('6941'));
		await fireEvent.mouseDown(option as HTMLElement);
		await waitFor(() =>
			expect(screen.getByTestId('vat-return-settle-rounding-error').textContent).toContain('paramètre « roundingAccountId » invalide'),
		);
		expect(screen.queryByTestId('vat-return-settle-date-error')).toBeNull();
		expect(screen.getByTestId('vat-return-settle-date').getAttribute('aria-invalid')).toBe('false');
		expect(confirmer().disabled).toBe(true);
	});

	it('conflit de version : phrase, dialogue fermé, relecture, onStale', async () => {
		m.settle.mockRejectedValue(erreur(409, 'OPTIMISTIC_LOCK_CONFLICT'));
		rendre();
		await ouvrirLeDialogue();
		await fireEvent.click(confirmer());
		await waitFor(() => expect(screen.queryByTestId('vat-return-settle-dialog')).toBeNull());
		expect(screen.getByTestId('vat-return-settlement-message').textContent).toContain('Le décompte a changé');
		expect(onStale).toHaveBeenCalled();
	});

	for (const code of ['VAT_RETURN_ALREADY_SETTLED', 'VAT_RETURN_NOT_FILED', 'VAT_SETTLEMENT_NOTHING_TO_POST']) {
		it(`${code} : message, dialogue fermé, relecture`, async () => {
			m.settle.mockRejectedValue(erreur(409, code, {}, `Refus ${code}.`));
			rendre();
			await ouvrirLeDialogue();
			const avant = m.getSettlement.mock.calls.length;
			await fireEvent.click(confirmer());
			await waitFor(() => expect(screen.queryByTestId('vat-return-settle-dialog')).toBeNull());
			expect(screen.getByTestId('vat-return-settlement-message').textContent).toContain(`Refus ${code}.`);
			await waitFor(() => expect(m.getSettlement.mock.calls.length).toBeGreaterThan(avant));
		});
	}

	it('refus d’un gel ou d’un compte d’arrondi : message dans le dialogue, qui reste ouvert', async () => {
		m.settle.mockRejectedValue(erreur(409, 'PERIOD_LOCKED', {}, 'Période verrouillée.'));
		rendre();
		await ouvrirLeDialogue();
		await fireEvent.click(confirmer());
		await waitFor(() => expect(screen.getByTestId('vat-return-settle-error').textContent).toContain('Période verrouillée.'));
		expect(screen.getByTestId('vat-return-settle-dialog')).toBeTruthy();
	});

	it('ACCOUNT_MISSING : message suivi du lien Plan comptable', async () => {
		m.settle.mockRejectedValue(erreur(400, 'VAT_SETTLEMENT_ACCOUNT_MISSING', {}, 'Aucun compte de décompte.'));
		rendre();
		await ouvrirLeDialogue();
		await fireEvent.click(confirmer());
		await waitFor(() => expect(screen.getByTestId('vat-return-settle-error').textContent).toContain('Aucun compte de décompte.'));
		expect(screen.getByTestId('vat-return-settle-error-accounts-link').getAttribute('href')).toBe('/accounts');
	});

	it('PROPOSAL_CHANGED : aperçu remplacé, date reprise, puis fingerprint rendu et version de la lecture précédente', async () => {
		m.settle
			.mockRejectedValueOnce(
				erreur(409, 'VAT_SETTLEMENT_PROPOSAL_CHANGED', {
					proposal: propositionDeDecompte({ date: '2025-07-01', fingerprint: 'fp-new', label: 'Nouvelle proposition' }),
				}),
			)
			.mockResolvedValueOnce({ vatReturn: {}, entry: { id: 501, number: 42, date: '2025-07-01' }, warnings: [] });
		rendre();
		await ouvrirLeDialogue();
		await fireEvent.click(confirmer());
		await waitFor(() => expect(screen.getByTestId('vat-return-settle-info').textContent).toContain('La proposition a changé'));
		expect(screen.getByTestId('vat-return-settle-label').textContent).toContain('Nouvelle proposition');
		expect((screen.getByTestId('vat-return-settle-date') as HTMLInputElement).value).toBe('2025-07-01');
		expect(m.settle).toHaveBeenCalledTimes(1);
		await fireEvent.click(confirmer());
		await waitFor(() => expect(m.settle).toHaveBeenLastCalledWith(8, { version: 3, date: '2025-07-01', fingerprint: 'fp-new' }));
	});

	it('VALIDATION_ERROR à la relecture d’un aperçu : message sous la date, aria-invalid, Confirmer inactif', async () => {
		rendre();
		await ouvrirLeDialogue();
		m.getSettlement.mockRejectedValue(erreur(400, 'VALIDATION_ERROR', {}, 'Date hors plage.'));
		await fireEvent.change(screen.getByTestId('vat-return-settle-date'), { target: { value: '1800-01-01' } });
		await waitFor(() => expect(screen.getByTestId('vat-return-settle-date-error').textContent).toContain('Date hors plage.'));
		expect(screen.getByTestId('vat-return-settle-date').getAttribute('aria-invalid')).toBe('true');
		expect(screen.getByTestId('vat-return-settle-label').textContent).toContain('Décompte TVA du 01.04.2025');
		expect(confirmer().disabled).toBe(true);
	});

	it('404 VAT_RETURN_NOT_FOUND : onStale', async () => {
		m.settle.mockRejectedValue(erreur(404, 'VAT_RETURN_NOT_FOUND'));
		rendre();
		await ouvrirLeDialogue();
		await fireEvent.click(confirmer());
		await waitFor(() => expect(onStale).toHaveBeenCalled());
	});
});

describe('AC-14 — RBAC : les boutons d’écriture par rôle', () => {
	it('Comptable : Comptabiliser… ; Lecteur : aucun bouton dans le panneau', async () => {
		const r = rendre();
		await screen.findByTestId('vat-return-settle');
		expect(screen.getByTestId('vat-return-settlement').querySelectorAll('button').length).toBe(1);
		r.unmount();
		rendre({ canWrite: false });
		await screen.findByTestId('vat-return-settlement-pending');
		expect(screen.getByTestId('vat-return-settlement').querySelectorAll('button').length).toBe(0);
	});
});
