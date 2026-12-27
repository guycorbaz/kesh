/**
 * Story 85-4b (AC-2 (d), AC-3, C-4b-16) — `VatEntry`, l'orchestration TVA partagée par le
 * formulaire d'écriture, le formulaire et la fiche d'une facture client :
 *
 * - `status` et `statusState` publics, `status.date` = la date **lue** (non celle d'un champ en
 *   cours de lecture) ; après un échec, `status` garde la date d'avant et `statusState` vaut
 *   `error` ;
 * - la séquence des propositions **par clé de ligne chaîne** (`_uiKey`), réponse périmée ignorée,
 *   `cancel` et `reset` ;
 * - le contexte de document transmis tel quel au client de proposition.
 */
import { describe, it, expect, vi, beforeEach } from 'vitest';

const statusMock = vi.fn();
const proposeMock = vi.fn();
vi.mock('$lib/features/vat-settings/vat-settings.api', () => ({
	getVatStatus: (date: string) => statusMock(date),
}));
vi.mock('$lib/features/vat-codes/vat-codes.api', () => ({
	proposeVatCode: (...a: unknown[]) => proposeMock(...a),
	listVatCodes: vi.fn(() => Promise.resolve([])),
}));

import { VatEntry } from './vat-entry.svelte';

function differe<T>() {
	let resoudre!: (v: T) => void;
	let rejeter!: (e: unknown) => void;
	const promesse = new Promise<T>((a, b) => {
		resoudre = a;
		rejeter = b;
	});
	return { promesse, resoudre, rejeter };
}

const attendre = () => new Promise((r) => setTimeout(r, 0));
const STATUT = { subject: true, reason: null, setting: { method: 'effective' } };

beforeEach(() => {
	statusMock.mockReset();
	proposeMock.mockReset();
});

describe('VatEntry — statut exposé (AC-3, C-4b-16)', () => {
	it('`status.date` est la date lue ; pendant la lecture d’une date nouvelle, le statut d’avant reste', async () => {
		const v = new VatEntry(() => {});
		const premier = differe<typeof STATUT>();
		const second = differe<typeof STATUT>();
		statusMock.mockReturnValueOnce(premier.promesse).mockReturnValueOnce(second.promesse);
		v.loadStatus('2026-03-10');
		expect(v.statusState).toBe('pending');
		premier.resoudre(STATUT);
		await attendre();
		expect(v.status?.date).toBe('2026-03-10');
		expect(v.statusState).toBe('ok');
		v.loadStatus('2026-04-01');
		// En vol : le statut lu reste celui de la date précédente.
		expect(v.status?.date).toBe('2026-03-10');
		second.resoudre({ ...STATUT, subject: false });
		await attendre();
		expect(v.status?.date).toBe('2026-04-01');
	});

	it('après un échec : `statusState` à `error`, `status` celui de la date d’avant', async () => {
		const v = new VatEntry(() => {});
		statusMock.mockResolvedValueOnce(STATUT).mockRejectedValueOnce(new Error('réseau'));
		v.loadStatus('2026-03-10');
		await attendre();
		v.loadStatus('2026-05-05');
		await attendre();
		expect(v.statusState).toBe('error');
		expect(v.status?.date).toBe('2026-03-10');
	});

	it('une réponse périmée est ignorée', async () => {
		const v = new VatEntry(() => {});
		const lent = differe<typeof STATUT>();
		statusMock.mockReturnValueOnce(lent.promesse).mockResolvedValueOnce(STATUT);
		v.loadStatus('2026-01-01');
		v.loadStatus('2026-02-02');
		await attendre();
		lent.resoudre({ ...STATUT, subject: false });
		await attendre();
		expect(v.status?.date).toBe('2026-02-02');
	});
});

describe('VatEntry — propositions par clé chaîne (AC-2 (d))', () => {
	it('le contexte de document part tel quel ; `accountId` nul admis avec un contexte', async () => {
		const v = new VatEntry(() => {});
		proposeMock.mockResolvedValueOnce({ vatCodeId: 3, source: 'article', method: 'effective' });
		const recu = vi.fn();
		v.propose('line-a', null, '2026-03-10', recu, { context: 'sale_document', productId: 9 });
		await attendre();
		expect(proposeMock).toHaveBeenCalledWith(null, '2026-03-10', { context: 'sale_document', productId: 9 });
		expect(recu).toHaveBeenCalledWith({ vatCodeId: 3, source: 'article', method: 'effective' });
	});

	it('sans contexte : la requête de l’écran d’écriture, inchangée (deux arguments)', async () => {
		const v = new VatEntry(() => {});
		proposeMock.mockResolvedValueOnce({ vatCodeId: null, source: null, method: null });
		v.propose(7, 12, '2026-03-10', () => {});
		await attendre();
		expect(proposeMock).toHaveBeenCalledWith(12, '2026-03-10');
	});

	it('une seconde demande de la même ligne périme la première ; une autre ligne n’est pas touchée', async () => {
		const v = new VatEntry(() => {});
		const a1 = differe<unknown>();
		const a2 = differe<unknown>();
		const b1 = differe<unknown>();
		proposeMock
			.mockReturnValueOnce(a1.promesse)
			.mockReturnValueOnce(b1.promesse)
			.mockReturnValueOnce(a2.promesse);
		const recuA = vi.fn();
		const recuB = vi.fn();
		const ctx = { context: 'sale_document' } as const;
		v.propose('line-a', 1, '2026-03-10', recuA, ctx);
		v.propose('line-b', 1, '2026-03-10', recuB, ctx);
		v.propose('line-a', 2, '2026-03-10', recuA, ctx);
		a1.resoudre({ vatCodeId: 1 });
		b1.resoudre({ vatCodeId: 5 });
		a2.resoudre({ vatCodeId: 2 });
		await attendre();
		expect(recuA).toHaveBeenCalledTimes(1);
		expect(recuA).toHaveBeenCalledWith({ vatCodeId: 2 });
		expect(recuB).toHaveBeenCalledWith({ vatCodeId: 5 });
	});

	it('`cancel` (choix de l’utilisateur) périme la demande en vol de sa ligne ; `reset` toutes', async () => {
		const v = new VatEntry(() => {});
		const a = differe<unknown>();
		const b = differe<unknown>();
		proposeMock.mockReturnValueOnce(a.promesse).mockReturnValueOnce(b.promesse);
		const recuA = vi.fn();
		const recuB = vi.fn();
		const ctx = { context: 'sale_document' } as const;
		v.propose('line-a', 1, '2026-03-10', recuA, ctx);
		v.propose('line-b', 1, '2026-03-10', recuB, ctx);
		v.cancel('line-a');
		v.reset();
		a.resoudre({ vatCodeId: 1 });
		b.resoudre({ vatCodeId: 1 });
		await attendre();
		expect(recuA).not.toHaveBeenCalled();
		expect(recuB).not.toHaveBeenCalled();
	});

	it('un échec rend `null` à la ligne encore courante', async () => {
		const v = new VatEntry(() => {});
		proposeMock.mockRejectedValueOnce(new Error('réseau'));
		const recu = vi.fn();
		v.propose('line-a', null, '2026-03-10', recu, { context: 'sale_document' });
		await attendre();
		expect(recu).toHaveBeenCalledWith(null);
	});
});
