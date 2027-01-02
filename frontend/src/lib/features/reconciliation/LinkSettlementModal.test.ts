// Story 29-8 (#670, AC4) — tests Vitest de LinkSettlementModal.svelte : chargement,
// liste vide, échec du chargement, aucune présélection, « Rattacher » grisé puis
// actif, avertissement d'écart, succès, erreur, et rechargement sur
// `409 RECONCILIATION_SETTLEMENT_NOT_LINKABLE` (C-29-8-24).
//
// Story v017-3a (#671, AC-13) — la section « Écritures passées sur le compte de la
// banque » : un débit n'a qu'elle ; un seul choix parmi les deux sections, rien de
// présélectionné ; `link-entry` pour une écriture ; la vérité datée de l'annulation et
// sa case ; les quatre cas de listes vides ; la relecture des deux listes sur course.

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type {
	EntryCandidate,
	LinkCandidate,
	ReconciliationProposal,
} from './reconciliation.types';

vi.mock('./reconciliation.api', () => ({
	getLinkCandidates: vi.fn(),
	linkTransaction: vi.fn(),
	// Story v017-3a (#671, AC-13) — la section « écritures ».
	getEntryCandidates: vi.fn(),
	linkEntry: vi.fn(),
}));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, k) => String(args[k] ?? '')) : fallback,
}));

import * as api from './reconciliation.api';
import LinkSettlementModal from './LinkSettlementModal.svelte';

const mockApi = vi.mocked(api);

function proposal(
	bankTransactionId = 42,
	bookingDate = '2026-06-18',
	valueDate: string | null = '2026-06-18',
	amount = '100.03',
): ReconciliationProposal {
	return {
		bankTransactionId,
		transaction: {
			bookingDate,
			valueDate,
			amount,
			currency: 'CHF',
			counterpartyName: 'Dubarde SàRL',
			details: '',
		},
		candidates: [],
		notice: null,
		alreadyBooked: null,
	};
}

function candidate(settlementId: number, gap: string): LinkCandidate {
	return {
		settlementId,
		invoiceId: 9,
		invoiceNumber: `F-2026-00${settlementId}`,
		contactName: 'Dubarde SàRL',
		settledOn: '2026-06-20',
		amount: '100.00',
		gap,
		daysApart: 2,
		journalEntryId: 200 + settlementId,
	};
}

/** Story v017-3a — une écriture candidate. */
function entry(
	journalEntryId: number,
	cancelBlockedBy: EntryCandidate['cancelBlockedBy'] = null,
	cancelBlockedLabel: string | null = null,
	amount = '100.03',
): EntryCandidate {
	return {
		journalEntryId,
		entryNumber: 1000 + journalEntryId,
		fiscalYearId: 3,
		entryDate: '2026-06-17',
		journal: 'Banque',
		description: `Écriture ${journalEntryId}`,
		amount,
		daysApart: 1,
		cancelBlockedBy,
		cancelBlockedLabel,
		unlinkOnly: false,
	};
}

function mount(onSuccess = vi.fn(), onOpenChange = vi.fn(), p: ReconciliationProposal = proposal()) {
	return {
		onSuccess,
		onOpenChange,
		...render(LinkSettlementModal, {
			open: true,
			onOpenChange,
			proposal: p,
			onSuccess,
		}),
	};
}

describe('LinkSettlementModal', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		// Story v017-3a (validation P4, C6) : sans valeur par défaut, tout test qui ne la
		// paramètre pas recevrait `undefined` à l'ouverture d'un crédit.
		mockApi.getEntryCandidates.mockResolvedValue({ bankTransactionId: 42, candidates: [] });
	});

	it('charge les candidats de la transaction, sans présélection ; Rattacher grisé', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00'), candidate(2, '0.03')],
		});
		const { findAllByTestId, getByTestId } = mount();
		const radios = (await findAllByTestId('link-candidate-radio')) as HTMLInputElement[];
		expect(mockApi.getLinkCandidates).toHaveBeenCalledWith(42);
		expect(radios).toHaveLength(2);
		expect(radios.every((r) => !r.checked)).toBe(true);
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(true);
		// La phrase permanente.
		expect(getByTestId('link-no-entry').textContent).toContain('ne passe aucune écriture');
		// Le rappel de la transaction.
		expect(getByTestId('link-tx-summary').textContent).toContain('100.03');
	});

	it('choisir un candidat active Rattacher ; un écart nul n’affiche pas d’avertissement', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00')],
		});
		const { findAllByTestId, getByTestId, queryByTestId } = mount();
		const [radio] = await findAllByTestId('link-candidate-radio');
		await fireEvent.click(radio);
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(false);
		expect(queryByTestId('link-gap-warning')).toBeNull();
	});

	it('un candidat à écart non nul affiche l’avertissement avant confirmation', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00'), candidate(2, '0.03')],
		});
		const { findAllByTestId, findByTestId } = mount();
		const radios = await findAllByTestId('link-candidate-radio');
		await fireEvent.click(radios[1]);
		const warning = await findByTestId('link-gap-warning');
		expect(warning.textContent).toContain('dépasse ce règlement de 0.03 CHF');
		expect(mockApi.linkTransaction).not.toHaveBeenCalled();
	});

	it('crédit, deux listes vides : le message dit d’enregistrer le règlement ou de saisir l’écriture (v017-3a, cas 1)', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({ bankTransactionId: 42, similarEntryIds: [], candidates: [] });
		const { findByTestId, getByTestId } = mount();
		const empty = await findByTestId('link-empty');
		expect(empty.textContent?.trim()).toBe(
			"Aucun règlement de facture client ni aucune écriture du compte de la banque ne correspond à cette transaction. Avant toute écriture, vérifiez que ce mouvement n'est pas déjà dans vos livres et qu'il ne règle aucune facture encore ouverte. La marche à suivre est au manuel, « Quel geste pour quel paiement ».",
		);
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(true);
	});

	it('échec du chargement : message lisible, Rattacher grisé', async () => {
		mockApi.getLinkCandidates.mockRejectedValue({
			code: 'BANK_ACCOUNT_CLOSED',
			message: 'Ce compte bancaire est clos.',
			status: 409,
		});
		const { findByTestId, getByTestId } = mount();
		expect((await findByTestId('link-load-error')).textContent).toContain(
			'Ce compte bancaire est clos.',
		);
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(true);
	});

	it('succès : appelle linkTransaction, puis onSuccess', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00')],
		});
		mockApi.linkTransaction.mockResolvedValue({
			bankTransactionId: 42,
			journalEntryId: 201,
			invoiceId: 9,
			settlementId: 1,
		});
		const { findAllByTestId, getByTestId, onSuccess } = mount();
		await fireEvent.click((await findAllByTestId('link-candidate-radio'))[0]);
		await fireEvent.click(getByTestId('link-submit'));
		await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
		expect(mockApi.linkTransaction).toHaveBeenCalledWith(42, 1);
	});

	it('erreur : message lisible, la modal reste ouverte', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00')],
		});
		mockApi.linkTransaction.mockRejectedValue({
			code: 'RECONCILIATION_ACCOUNT_LOCKED',
			message: 'Le compte est verrouillé.',
			status: 409,
		});
		const { findAllByTestId, getByTestId, findByTestId, onSuccess, onOpenChange } = mount();
		await fireEvent.click((await findAllByTestId('link-candidate-radio'))[0]);
		await fireEvent.click(getByTestId('link-submit'));
		expect((await findByTestId('link-error')).textContent).toContain('Le compte est verrouillé.');
		expect(onSuccess).not.toHaveBeenCalled();
		expect(onOpenChange).not.toHaveBeenCalledWith(false);
	});

	it('409 RECONCILIATION_SETTLEMENT_NOT_LINKABLE : la liste est rechargée et le choix remis à vide', async () => {
		mockApi.getLinkCandidates
			.mockResolvedValueOnce({
				bankTransactionId: 42,
				similarEntryIds: [],
				candidates: [candidate(1, '0.00'), candidate(2, '0.00')],
			})
			.mockResolvedValueOnce({ bankTransactionId: 42, similarEntryIds: [], candidates: [candidate(2, '0.00')] });
		mockApi.linkTransaction.mockRejectedValue({
			code: 'RECONCILIATION_SETTLEMENT_NOT_LINKABLE',
			message: 'Ce règlement ne peut pas être rattaché à cette transaction.',
			status: 409,
		});
		const { findAllByTestId, getByTestId, findByTestId } = mount();
		await fireEvent.click((await findAllByTestId('link-candidate-radio'))[0]);
		await fireEvent.click(getByTestId('link-submit'));
		await findByTestId('link-error');
		await waitFor(() => expect(mockApi.getLinkCandidates).toHaveBeenCalledTimes(2));
		await waitFor(async () => {
			const radios = (await findAllByTestId('link-candidate-radio')) as HTMLInputElement[];
			expect(radios).toHaveLength(1);
			expect(radios[0].checked).toBe(false);
		});
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(true);
	});

	// Revue de code P1, B3 (C-29-8-38) : les deux autres refus d'une course relisent aussi.
	it.each([
		['NOT_FOUND', 404, 'Ressource introuvable.'],
		['RECONCILIATION_TRANSACTION_NOT_PENDING', 404, 'Transaction déjà réconciliée.'],
	])('%s au rattachement : la liste est relue', async (code, status, message) => {
		mockApi.getLinkCandidates
			.mockResolvedValueOnce({ bankTransactionId: 42, similarEntryIds: [], candidates: [candidate(1, '0.00')] })
			.mockResolvedValueOnce({ bankTransactionId: 42, similarEntryIds: [], candidates: [] });
		mockApi.linkTransaction.mockRejectedValue({ code, message, status });
		const { findAllByTestId, getByTestId, findByTestId } = mount();
		await fireEvent.click((await findAllByTestId('link-candidate-radio'))[0]);
		await fireEvent.click(getByTestId('link-submit'));
		expect((await findByTestId('link-error')).textContent).toContain(message);
		await waitFor(() => expect(mockApi.getLinkCandidates).toHaveBeenCalledTimes(2));
		await findByTestId('link-empty');
	});

	it('un autre refus ne relit pas la liste', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00')],
		});
		mockApi.linkTransaction.mockRejectedValue({
			code: 'RECONCILIATION_ACCOUNT_LOCKED',
			message: 'Le compte est verrouillé.',
			status: 409,
		});
		const { findAllByTestId, getByTestId, findByTestId } = mount();
		await fireEvent.click((await findAllByTestId('link-candidate-radio'))[0]);
		await fireEvent.click(getByTestId('link-submit'));
		await findByTestId('link-error');
		expect(mockApi.getLinkCandidates).toHaveBeenCalledTimes(1);
	});

	// Revue de code P1, A7 (C-29-8-39) : la date rappelée est celle d'où se comptent les jours.
	it('le rappel montre la date de valeur, à défaut la date de comptabilisation', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({ bankTransactionId: 42, similarEntryIds: [], candidates: [] });
		const { getByTestId, rerender, onOpenChange, onSuccess } = mount();
		const props = (p: ReconciliationProposal) => ({
			open: true,
			onOpenChange,
			proposal: p,
			onSuccess,
		});
		await rerender(props(proposal(42, '2026-06-18', '2026-06-16')));
		await waitFor(() =>
			expect(getByTestId('link-tx-summary').textContent).toContain('16.06.2026'), // v0172 (#880)
		);
		expect(getByTestId('link-tx-summary').textContent).not.toContain('18.06.2026');
		await rerender(props(proposal(43, '2026-06-18', null)));
		await waitFor(() =>
			expect(getByTestId('link-tx-summary').textContent).toContain('18.06.2026'),
		);
	});

	describe('garde de session (revue de code P1, B1/B2/E3, C-29-8-37)', () => {
		function differe<T>() {
			let resolve!: (v: T) => void;
			let reject!: (e: unknown) => void;
			const promise = new Promise<T>((res, rej) => {
				resolve = res;
				reject = rej;
			});
			return { promise, resolve, reject };
		}
		type Candidats = Awaited<ReturnType<typeof api.getLinkCandidates>>;
		type Lien = Awaited<ReturnType<typeof api.linkTransaction>>;
		const reponse = (bankTransactionId: number, ids: number[]): Candidats => ({
			bankTransactionId,
			similarEntryIds: [],
			candidates: ids.map((i) => candidate(i, '0.00')),
		});
		const lien: Lien = { bankTransactionId: 42, journalEntryId: 201, invoiceId: 9, settlementId: 1 };
		const ids = (rows: HTMLElement[]) => rows.map((r) => r.dataset.settlementId);
		/** Laisse s'écouler les continuations des promesses résolues. */
		const vider = () => new Promise((r) => setTimeout(r, 0));

		it('un chargement périmé ne remplace pas la liste de la transaction courante', async () => {
			const a = differe<Candidats>();
			mockApi.getLinkCandidates.mockReturnValueOnce(a.promise).mockResolvedValueOnce(reponse(43, [7]));
			const { rerender, onOpenChange, onSuccess, findAllByTestId } = mount();
			await rerender({ open: true, onOpenChange, proposal: proposal(43), onSuccess });
			await waitFor(() => expect(mockApi.getLinkCandidates).toHaveBeenLastCalledWith(43));
			expect(ids(await findAllByTestId('link-candidate-row'))).toEqual(['7']);
			// La réponse de la transaction 42 arrive APRÈS celle de la 43.
			a.resolve(reponse(42, [1, 2]));
			await vider();
			expect(ids(await findAllByTestId('link-candidate-row'))).toEqual(['7']);
		});

		it('un refus arrivé après réouverture sur une autre transaction ne touche pas la modale', async () => {
			const envoi = differe<Lien>();
			mockApi.getLinkCandidates
				.mockResolvedValueOnce(reponse(42, [1]))
				.mockResolvedValueOnce(reponse(43, [7]))
				.mockResolvedValue(reponse(42, [1]));
			mockApi.linkTransaction.mockReturnValueOnce(envoi.promise);
			const { rerender, onOpenChange, onSuccess, findAllByTestId, getByTestId, queryByTestId } =
				mount();
			await fireEvent.click((await findAllByTestId('link-candidate-radio'))[0]);
			await fireEvent.click(getByTestId('link-submit'));
			expect(mockApi.linkTransaction).toHaveBeenCalledWith(42, 1);
			// Fermée par Échap pendant l'envoi, puis rouverte sur la transaction 43.
			await rerender({ open: false, onOpenChange, proposal: null, onSuccess });
			await rerender({ open: true, onOpenChange, proposal: proposal(43), onSuccess });
			expect(ids(await findAllByTestId('link-candidate-row'))).toEqual(['7']);
			// La nouvelle session n'hérite pas de l'envoi en cours.
			expect(
				((await findAllByTestId('link-candidate-radio'))[0] as HTMLInputElement).disabled,
			).toBe(false);
			envoi.reject({
				code: 'RECONCILIATION_SETTLEMENT_NOT_LINKABLE',
				message: 'Ce règlement ne peut pas être rattaché à cette transaction.',
				status: 409,
			});
			await vider();
			// Ni message, ni relecture de la liste de la 42.
			expect(queryByTestId('link-error')).toBeNull();
			expect(mockApi.getLinkCandidates).toHaveBeenCalledTimes(2);
			expect(ids(await findAllByTestId('link-candidate-row'))).toEqual(['7']);
		});

		it('un succès arrivé après réouverture ne ferme pas la modale courante', async () => {
			const envoi = differe<Lien>();
			mockApi.getLinkCandidates
				.mockResolvedValueOnce(reponse(42, [1]))
				.mockResolvedValueOnce(reponse(43, [7]));
			mockApi.linkTransaction.mockReturnValueOnce(envoi.promise);
			const { rerender, onOpenChange, onSuccess, findAllByTestId, getByTestId } = mount();
			await fireEvent.click((await findAllByTestId('link-candidate-radio'))[0]);
			await fireEvent.click(getByTestId('link-submit'));
			await rerender({ open: false, onOpenChange, proposal: null, onSuccess });
			await rerender({ open: true, onOpenChange, proposal: proposal(43), onSuccess });
			await findAllByTestId('link-candidate-row');
			envoi.resolve(lien);
			await vider();
			expect(onSuccess).not.toHaveBeenCalled();
			expect(onOpenChange).not.toHaveBeenCalled();
			expect(ids(await findAllByTestId('link-candidate-row'))).toEqual(['7']);
		});

		it('un succès arrivé après fermeture prévient le parent', async () => {
			const envoi = differe<Lien>();
			mockApi.getLinkCandidates.mockResolvedValueOnce(reponse(42, [1]));
			mockApi.linkTransaction.mockReturnValueOnce(envoi.promise);
			const { rerender, onOpenChange, onSuccess, findAllByTestId, getByTestId } = mount();
			await fireEvent.click((await findAllByTestId('link-candidate-radio'))[0]);
			await fireEvent.click(getByTestId('link-submit'));
			await rerender({ open: false, onOpenChange, proposal: null, onSuccess });
			envoi.resolve(lien);
			await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
			expect(onOpenChange).not.toHaveBeenCalled();
		});
	});

	it('les replis des textes égalent le catalogue fr-CH', () => {
		const ftl = readFileSync(join('../crates/kesh-i18n/locales', 'fr-CH', 'messages.ftl'), 'utf-8');
		const source = readFileSync(
			join('src/lib/features/reconciliation', 'LinkSettlementModal.svelte'),
			'utf-8',
		);
		const catalogue = new Map(
			ftl
				.split('\n')
				.filter((l) => l.startsWith('reconciliation-link-'))
				.map((l) => {
					const i = l.indexOf(' = ');
					return [l.slice(0, i), l.slice(i + 3)] as const;
				}),
		);
		const appels = [...source.matchAll(/i18nMsg\(\s*'(reconciliation-link-[a-z-]+)',\s*(['"])(.*?)\2/gs)];
		expect(appels.length).toBeGreaterThan(5);
		for (const [, cle, , repli] of appels) {
			expect(catalogue.get(cle), cle).toBe(repli);
		}
	});
});

// Story v017-3a (#671, AC-13) — la section « Écritures passées sur le compte de la banque ».
describe('LinkSettlementModal — écritures existantes (Story v017-3a)', () => {
	const INTRO = "Ce rattachement ne pourra pas être annulé tant que dure l'obstacle suivant.";

	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.getLinkCandidates.mockResolvedValue({ bankTransactionId: 42, similarEntryIds: [], candidates: [] });
		mockApi.getEntryCandidates.mockResolvedValue({ bankTransactionId: 42, candidates: [] });
	});

	const debit = () => proposal(42, '2026-06-18', '2026-06-18', '-250.00');

	it('un débit : la seule section des écritures, aucun appel aux règlements, rien de présélectionné', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [entry(7, null, null, '-250.00'), entry(8, null, null, '-250.00')],
		});
		const { findAllByTestId, getByTestId, queryByTestId } = mount(vi.fn(), vi.fn(), debit());
		const radios = (await findAllByTestId('entry-candidate-radio')) as HTMLInputElement[];
		expect(mockApi.getEntryCandidates).toHaveBeenCalledWith(42);
		expect(mockApi.getLinkCandidates).not.toHaveBeenCalled();
		expect(queryByTestId('link-settlements-section')).toBeNull();
		expect(radios.map((r) => r.dataset.entryId)).toEqual(['7', '8']);
		expect(radios.every((r) => !r.checked)).toBe(true);
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(true);
		const rows = await findAllByTestId('entry-candidate-row');
		expect(rows[0].textContent).toContain('1007');
		expect(rows[0].textContent).toContain('Écriture 7');
	});

	it('un crédit : deux sections, aucune présélection ni dans l’une ni dans l’autre (M30), un seul choix', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00')],
		});
		mockApi.getEntryCandidates.mockResolvedValue({ bankTransactionId: 42, candidates: [entry(7)] });
		const { findAllByTestId, getByTestId } = mount();
		const [reglement] = (await findAllByTestId('link-candidate-radio')) as HTMLInputElement[];
		const [ecriture] = (await findAllByTestId('entry-candidate-radio')) as HTMLInputElement[];
		expect(getByTestId('link-settlements-section')).toBeTruthy();
		expect(getByTestId('link-entries-section')).toBeTruthy();
		expect(reglement.checked).toBe(false);
		expect(ecriture.checked).toBe(false);
		await fireEvent.click(reglement);
		expect(reglement.checked).toBe(true);
		await fireEvent.click(ecriture);
		expect(ecriture.checked).toBe(true);
		expect(reglement.checked).toBe(false);
	});

	it('une écriture choisie, sans obstacle : la phrase du jour, Rattacher appelle linkEntry et non link (M16)', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [entry(7, null, null, '-250.00')],
		});
		mockApi.linkEntry.mockResolvedValue({ bankTransactionId: 42, journalEntryId: 7 });
		const { findAllByTestId, getByTestId, findByTestId, queryByTestId, onSuccess } = mount(
			vi.fn(),
			vi.fn(),
			debit(),
		);
		await fireEvent.click((await findAllByTestId('entry-candidate-radio'))[0]);
		expect((await findByTestId('entry-cancel-today')).textContent?.trim()).toBe(
			"Aujourd'hui, Kesh ne voit aucun obstacle : annuler ce rapprochement contre-passerait cette écriture, à sa date (ou annulerait le règlement qu'elle porte). Une clôture d'exercice ou un exercice postérieur clos pourraient l'empêcher, dès aujourd'hui sans que Kesh le voie, ou plus tard, comme un verrou de période posé d'ici là.",
		);
		expect(queryByTestId('entry-cancel-blocked-ack')).toBeNull();
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(false);
		await fireEvent.click(getByTestId('link-submit'));
		await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
		expect(mockApi.linkEntry).toHaveBeenCalledWith(42, 7);
		expect(mockApi.linkTransaction).not.toHaveBeenCalled();
	});

	// Story 34-11b (#972, AC-4b, AC-7) — l'écriture d'un virement, déjà rapprochée de l'autre côté.
	it('l’écriture d’un virement (unlinkOnly) : listée, rien de présélectionné, aucune case à cocher, le texte du retrait seul ; Rattacher appelle linkEntry', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [{ ...entry(7, null, null, '500.00'), unlinkOnly: true }],
		});
		mockApi.linkEntry.mockResolvedValue({ bankTransactionId: 42, journalEntryId: 7 });
		const credit = proposal(42, '2026-05-31', '2026-05-31', '500.00');
		const { findAllByTestId, getByTestId, findByTestId, queryByTestId, onSuccess } = mount(
			vi.fn(),
			vi.fn(),
			credit,
		);
		const [radio] = (await findAllByTestId('entry-candidate-radio')) as HTMLInputElement[];
		expect(radio.checked).toBe(false);
		expect(mockApi.linkEntry).not.toHaveBeenCalled();
		await fireEvent.click(radio);
		expect((await findByTestId('entry-cancel-unlink-only')).textContent).toContain(
			'ne retirerait que son lien',
		);
		expect(queryByTestId('entry-cancel-today')).toBeNull();
		expect(queryByTestId('entry-cancel-blocked-ack')).toBeNull();
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(false);
		await fireEvent.click(getByTestId('link-submit'));
		await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
		expect(mockApi.linkEntry).toHaveBeenCalledWith(42, 7);
	});

	it('une écriture d’exercice clôturé : l’introduction datée, le motif, et Rattacher inactif tant que la case n’est pas cochée (M25, M29)', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [entry(7, 'FISCAL_YEAR_CLOSED', null, '-250.00')],
		});
		mockApi.linkEntry.mockResolvedValue({ bankTransactionId: 42, journalEntryId: 7 });
		const { findAllByTestId, getByTestId, findByTestId, onSuccess } = mount(
			vi.fn(),
			vi.fn(),
			debit(),
		);
		await fireEvent.click((await findAllByTestId('entry-candidate-radio'))[0]);
		const bloc = await findByTestId('entry-candidate-cancel-blocked');
		expect(bloc.querySelector('[data-testid="entry-cancel-blocked-intro"]')?.textContent?.trim()).toBe(
			INTRO,
		);
		expect(bloc.querySelector('[data-testid="entry-cancel-blocked-reason"]')?.textContent?.trim()).toBe(
			"Ce rapprochement appartient à un exercice clôturé : pour pouvoir l'annuler, un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
		);
		const submit = getByTestId('link-submit') as HTMLButtonElement;
		expect(submit.disabled).toBe(true);
		await fireEvent.click(submit);
		expect(mockApi.linkEntry).not.toHaveBeenCalled();
		const ack = getByTestId('entry-cancel-blocked-ack') as HTMLInputElement;
		expect(ack.checked).toBe(false);
		await fireEvent.click(ack);
		expect(submit.disabled).toBe(false);
		await fireEvent.click(submit);
		await waitFor(() => expect(onSuccess).toHaveBeenCalledTimes(1));
		expect(mockApi.linkEntry).toHaveBeenCalledWith(42, 7);
	});

	it('un compte archivé : le motif nomme le compte (cancelBlockedLabel)', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [entry(7, 'ACCOUNT_ARCHIVED', '3000', '-250.00')],
		});
		const { findAllByTestId, findByTestId } = mount(vi.fn(), vi.fn(), debit());
		await fireEvent.click((await findAllByTestId('entry-candidate-radio'))[0]);
		const raison = (await findByTestId('entry-candidate-cancel-blocked')).querySelector(
			'[data-testid="entry-cancel-blocked-reason"]',
		);
		expect(raison?.textContent).toContain('(3000)');
	});

	// Story 53-6a (#1674, AC-9) — une écriture sous la borne du verrou : l'obstacle annoncé,
	// la borne en date suisse, la case à cocher comme pour tout motif.
	it('une écriture sous le verrou de période : le motif nomme la borne, Rattacher attend la case', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [entry(7, 'PERIOD_LOCKED', '2026-06-30', '-250.00')],
		});
		const { findAllByTestId, findByTestId, getByTestId } = mount(vi.fn(), vi.fn(), debit());
		await fireEvent.click((await findAllByTestId('entry-candidate-radio'))[0]);
		const raison = (await findByTestId('entry-candidate-cancel-blocked')).querySelector(
			'[data-testid="entry-cancel-blocked-reason"]',
		);
		expect(raison?.textContent).toContain('période verrouillée');
		expect(raison?.textContent).toContain("verrouillée jusqu'au 30.06.2026 inclus");
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(true);
	});

	it('la case se décoche quand on change d’écriture', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [
				entry(7, 'FISCAL_YEAR_CLOSED', null, '-250.00'),
				entry(8, 'FISCAL_YEAR_CLOSED', null, '-250.00'),
			],
		});
		const { findAllByTestId, getByTestId } = mount(vi.fn(), vi.fn(), debit());
		const radios = await findAllByTestId('entry-candidate-radio');
		await fireEvent.click(radios[0]);
		await fireEvent.click(getByTestId('entry-cancel-blocked-ack'));
		await fireEvent.click(radios[1]);
		expect((getByTestId('entry-cancel-blocked-ack') as HTMLInputElement).checked).toBe(false);
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(true);
	});

	it('409 RECONCILIATION_ENTRY_NOT_LINKABLE : les deux listes sont relues, le choix remis à vide (M23)', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00')],
		});
		mockApi.getEntryCandidates
			.mockResolvedValueOnce({ bankTransactionId: 42, candidates: [entry(7), entry(8)] })
			.mockResolvedValueOnce({ bankTransactionId: 42, candidates: [entry(8)] });
		mockApi.linkEntry.mockRejectedValue({
			code: 'RECONCILIATION_ENTRY_NOT_LINKABLE',
			message: 'Cette écriture ne peut pas être rattachée à cette transaction.',
			status: 409,
		});
		const { findAllByTestId, getByTestId, findByTestId } = mount();
		await fireEvent.click((await findAllByTestId('entry-candidate-radio'))[0]);
		await fireEvent.click(getByTestId('link-submit'));
		expect((await findByTestId('link-error')).textContent).toContain('ne peut pas être rattachée');
		await waitFor(() => expect(mockApi.getEntryCandidates).toHaveBeenCalledTimes(2));
		expect(mockApi.getLinkCandidates).toHaveBeenCalledTimes(2);
		await waitFor(async () => {
			const radios = (await findAllByTestId('entry-candidate-radio')) as HTMLInputElement[];
			expect(radios.map((r) => r.dataset.entryId)).toEqual(['8']);
			expect(radios[0].checked).toBe(false);
		});
		expect((getByTestId('link-submit') as HTMLButtonElement).disabled).toBe(true);
	});

	it('crédit, règlements vides et écritures non vides : la section des règlements le dit (cas 2)', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({ bankTransactionId: 42, candidates: [entry(7)] });
		const { findByTestId, queryByTestId, findAllByTestId } = mount();
		expect((await findByTestId('link-settlements-empty')).textContent?.trim()).toBe(
			'Aucun règlement de facture client ne correspond.',
		);
		expect(await findAllByTestId('entry-candidate-row')).toHaveLength(1);
		expect(queryByTestId('link-empty')).toBeNull();
		expect(queryByTestId('link-entries-empty')).toBeNull();
	});

	it('crédit, écritures vides et règlements non vides : la section des écritures le dit (cas 3)', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00')],
		});
		const { findByTestId, queryByTestId, findAllByTestId } = mount();
		expect((await findByTestId('link-entries-empty')).textContent?.trim()).toBe(
			'Aucune écriture du compte de la banque ne correspond.',
		);
		expect(await findAllByTestId('link-candidate-row')).toHaveLength(1);
		expect(queryByTestId('link-empty')).toBeNull();
		expect(queryByTestId('link-settlements-empty')).toBeNull();
	});

	it('débit sans candidate : vérifier d’abord, puis le manuel, sans mention de règlement client (cas 4)', async () => {
		const { findByTestId, queryByTestId } = mount(vi.fn(), vi.fn(), debit());
		const vide = await findByTestId('link-entries-empty-debit');
		expect(vide.textContent?.trim()).toBe(
			"Aucune écriture du compte de la banque ne correspond à ce débit. Avant toute écriture, vérifiez que ce mouvement n'est pas déjà dans vos livres et qu'il ne règle aucune facture encore ouverte. La marche à suivre est au manuel, « Quel geste pour quel paiement ».",
		);
		expect(queryByTestId('link-empty')).toBeNull();
		expect(queryByTestId('link-entries-empty')).toBeNull();
		expect(vide.textContent).not.toContain('règlement');
	});
});

// v0172-correctifs (#880, AC-C2) — la modale dit ses dates en forme suisse : le rappel de
// la transaction (testé plus haut), la date des règlements et celle des écritures candidates.
describe('LinkSettlementModal — dates en forme suisse (v0172, #880)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.getLinkCandidates.mockResolvedValue({ bankTransactionId: 42, similarEntryIds: [], candidates: [] });
		mockApi.getEntryCandidates.mockResolvedValue({ bankTransactionId: 42, candidates: [] });
	});

	it('règlement candidat : 20.06.2026', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [candidate(1, '0.00')],
		});
		const { findAllByTestId, getByTestId } = mount();
		await findAllByTestId('link-candidate-radio');
		const table = getByTestId('link-candidates-table').textContent ?? '';
		expect(table).toContain('20.06.2026');
		expect(table).not.toContain('2026-06-20');
	});

	it('écriture candidate : 17.06.2026', async () => {
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [entry(7, null, null, '-250.00')],
		});
		const { findAllByTestId } = mount(
			vi.fn(),
			vi.fn(),
			proposal(42, '2026-06-18', '2026-06-18', '-250.00'),
		);
		const [row] = await findAllByTestId('entry-candidate-row');
		expect(row.textContent).toContain('17.06.2026');
		expect(row.textContent).not.toContain('2026-06-17');
	});
});

// Story 38-11d (AC-5) — la modale prend une transaction seule (page PayPal) et, pour une
// transaction en devise, ne charge pas les règlements (route restée CHF) et montre le
// mouvement des écritures dans la devise de la transaction.
describe('LinkSettlementModal — transaction seule, en devise (Story 38-11d, AC-5)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
		mockApi.getLinkCandidates.mockResolvedValue({ bankTransactionId: 77, similarEntryIds: [], candidates: [] });
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 77,
			candidates: [entry(5, null, null, '-12.40')],
		});
	});

	it('crédit en EUR : aucun appel des règlements, montants des écritures en EUR', async () => {
		const target = {
			bankTransactionId: 77,
			transaction: {
				bookingDate: '2020-03-14',
				valueDate: null,
				amount: '25.00',
				currency: 'EUR',
				counterpartyName: 'Client fictif',
				details: '',
			},
		};
		const r = render(LinkSettlementModal, {
			open: true,
			onOpenChange: vi.fn(),
			proposal: target,
			onSuccess: vi.fn(),
		});
		await waitFor(() => expect(mockApi.getEntryCandidates).toHaveBeenCalledWith(77));
		expect(mockApi.getLinkCandidates).not.toHaveBeenCalled();
		await waitFor(() => expect(r.getByTestId('link-settlement-modal').textContent).toContain('-12.40 EUR'));
	});

	it('crédit en CHF : les règlements restent chargés', async () => {
		const target = { bankTransactionId: 77, transaction: proposal().transaction };
		render(LinkSettlementModal, { open: true, onOpenChange: vi.fn(), proposal: target, onSuccess: vi.fn() });
		await waitFor(() => expect(mockApi.getLinkCandidates).toHaveBeenCalledWith(77));
	});
});

// Story 71-2b (#1020) — les montants de la fenêtre de rattachement à deux décimales, en notation
// suisse (le serveur normalise : `1450`, `612.3`).
describe('LinkSettlementModal — montants à deux décimales (Story 71-2b, #1020)', () => {
	beforeEach(() => {
		vi.clearAllMocks();
	});

	it('rappel de la transaction, montant et écart du règlement, écriture : deux décimales', async () => {
		mockApi.getLinkCandidates.mockResolvedValue({
			bankTransactionId: 42,
			similarEntryIds: [],
			candidates: [{ ...candidate(1, '1234.5'), amount: '1450' }],
		});
		mockApi.getEntryCandidates.mockResolvedValue({
			bankTransactionId: 42,
			candidates: [entry(5, null, null, '1450')],
		});
		const { findAllByTestId, getByTestId, findByTestId } = mount(
			vi.fn(),
			vi.fn(),
			proposal(42, '2026-06-18', '2026-06-18', '1450'),
		);
		const [radio] = await findAllByTestId('link-candidate-radio');
		const ligne = radio.closest('tr') as HTMLElement;
		// Colonnes à droite : montant, écart, puis les jours d'écart (« 2 », non monétaire).
		const cellules = Array.from(ligne.querySelectorAll('td.text-right')).map((td) => td.textContent);
		expect(cellules.slice(0, 2)).toEqual(['1’450.00', '1’234.50']);
		expect((getByTestId('link-tx-summary').textContent ?? '').replace(/\s+/g, ' ')).toContain(
			'1’450.00 CHF',
		);
		const [radioEcriture] = await findAllByTestId('entry-candidate-radio');
		expect((radioEcriture.closest('tr') as HTMLElement).textContent).toContain('1’450.00 CHF');
		await fireEvent.click(radio);
		const warning = await findByTestId('link-gap-warning');
		expect(warning.textContent).toContain('dépasse ce règlement de 1’234.50 CHF');
	});
});
