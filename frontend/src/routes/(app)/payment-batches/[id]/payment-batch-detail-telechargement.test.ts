// Story 89-1 (#1873, #1913) — la fiche d'un lot : l'avertissement du second téléchargement,
// la libération d'une facture (dialogue à case, date d'exécution), l'annulation d'un lot
// téléchargé (motif et case obligatoires), le renvoi à un administrateur, la relecture sur
// `409`, et le bouton de téléchargement retiré pour un lot annulé ou partiellement libéré.
//
// Mutations : M17 (bouton actif sans case), M18 (avertissement absent au second
// téléchargement), M19 (pas de relecture sur `409`).

import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';
import { authState } from '$lib/app/stores/auth.svelte';
import type {
	PaymentBatchItemResponse,
	PaymentBatchResponse,
} from '$lib/features/payment-batches/payment-batches.types';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$app/state', () => ({
	page: { params: { id: '7' }, url: new URL('http://localhost/payment-batches/7') },
}));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, unknown>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, k) => String(args[k])) : fallback,
}));
const getMock = vi.fn();
const downloadMock = vi.fn();
const confirmMock = vi.fn();
const cancelMock = vi.fn();
const releaseMock = vi.fn();
const cancelDeclaredMock = vi.fn();
vi.mock('$lib/features/payment-batches/payment-batches.api', () => ({
	getPaymentBatch: (id: number) => getMock(id),
	confirmPaymentBatch: (...a: unknown[]) => confirmMock(...a),
	cancelPaymentBatch: (id: number) => cancelMock(id),
	downloadPain001: (id: number) => downloadMock(id),
	releasePaymentBatchItem: (id: number, sid: number) => releaseMock(id, sid),
	cancelPaymentBatchDeclared: (id: number, d: string) => cancelDeclaredMock(id, d),
	pain001DownloadUrl: (id: number) => `/api/v1/payment-batches/${id}/pain001`,
}));

import Page from './+page.svelte';

function ligne(over: Partial<PaymentBatchItemResponse> = {}): PaymentBatchItemResponse {
	return {
		supplierInvoiceId: 11,
		internalNumber: 'FF-2026-011',
		supplierInvoiceNumber: 'A-11',
		position: 0,
		endToEndId: 'PAY-7-11',
		amount: '100.00',
		releasedAt: null,
		releasable: false,
		...over,
	};
}

function lot(over: Partial<PaymentBatchResponse> = {}): PaymentBatchResponse {
	return {
		id: 7,
		bankAccountId: 1,
		status: 'generated',
		requestedExecutionDate: '2026-07-01',
		totalAmount: '100.00',
		msgId: 'KESH-7',
		confirmedAt: null,
		pain001DownloadedAt: null,
		pain001FileState: 'not_downloaded',
		cancelDeclaration: null,
		version: 1,
		createdAt: '2026-06-20T08:00:00',
		items: [ligne()],
		...over,
	};
}

/** Un lot téléchargé : sa ligne se libère (`releasable`, calculé par le serveur). */
const TELECHARGE = {
	pain001FileState: 'downloaded' as const,
	pain001DownloadedAt: '2026-06-21T09:30:00',
	items: [ligne({ releasable: true })],
};

function connecter(role: 'Admin' | 'Comptable' | 'Consultation') {
	authState.login({ userId: '1', username: role, role, expiresIn: 3600 }, { broadcast: false });
}

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
	authState.clearSession({ broadcast: false });
});

describe('fiche d’un lot — le téléchargement (M-2, M-7)', () => {
	it('premier téléchargement : aucun dialogue, la fiche se relit', async () => {
		connecter('Comptable');
		getMock.mockResolvedValue(lot());
		downloadMock.mockResolvedValue(undefined);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-download'));
		await waitFor(() => expect(downloadMock).toHaveBeenCalledWith(7));
		expect(r.queryByTestId('payment-batch-download-warning')).toBeNull();
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
	});

	it('second téléchargement : l’avertissement ; « Annuler » ne télécharge rien (M18)', async () => {
		connecter('Comptable');
		getMock.mockResolvedValue(lot(TELECHARGE));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-download'));
		const dialogue = await r.findByTestId('payment-batch-download-warning');
		expect(dialogue.textContent).toContain('Ce fichier a déjà été téléchargé le');
		expect(dialogue.textContent).toContain('ne le déposez pas une seconde fois');
		await fireEvent.click(r.getByTestId('payment-batch-download-warning-cancel'));
		expect(downloadMock).not.toHaveBeenCalled();
	});

	it('second téléchargement : « Télécharger quand même » télécharge', async () => {
		connecter('Consultation');
		getMock.mockResolvedValue(lot(TELECHARGE));
		downloadMock.mockResolvedValue(undefined);
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-download'));
		await fireEvent.click(await r.findByTestId('payment-batch-download-warning-confirm'));
		await waitFor(() => expect(downloadMock).toHaveBeenCalledWith(7));
	});

	it('l’état du fichier sous le statut, en code (`data-state`)', async () => {
		connecter('Consultation');
		getMock.mockResolvedValue(lot(TELECHARGE));
		const r = render(Page);
		const etat = await r.findByTestId('payment-batch-file-state');
		expect(etat.getAttribute('data-state')).toBe('downloaded');
		expect(etat.textContent).toContain('Kesh ne sait pas s’il a été transmis à votre banque');
	});

	it('lot dont une ligne est libérée : pas de bouton, la phrase qui dit pourquoi', async () => {
		connecter('Admin');
		getMock.mockResolvedValue(
			lot({ ...TELECHARGE, items: [ligne({ releasedAt: '2026-06-22T10:00:00' })] }),
		);
		const r = render(Page);
		const phrase = await r.findByTestId('payment-batch-download-blocked');
		expect(phrase.getAttribute('data-reason')).toBe('partly_released');
		expect(r.queryByTestId('payment-batch-download')).toBeNull();
		expect(r.getByTestId('payment-batch-item-released')).toBeTruthy();
		expect(r.queryByTestId('payment-batch-item-release')).toBeNull();
	});

	it('lot annulé : pas de bouton, le motif affiché', async () => {
		connecter('Admin');
		getMock.mockResolvedValue(
			lot({ ...TELECHARGE, status: 'cancelled', cancelDeclaration: 'debit_on_statement' }),
		);
		const r = render(Page);
		expect(
			(await r.findByTestId('payment-batch-download-blocked')).getAttribute('data-reason'),
		).toBe('cancelled');
		expect(r.queryByTestId('payment-batch-download')).toBeNull();
		expect(
			r.getByTestId('payment-batch-cancel-declaration').getAttribute('data-declaration'),
		).toBe('debit_on_statement');
	});

	it('un `409` au téléchargement : le message, et la fiche se relit (M19)', async () => {
		connecter('Comptable');
		getMock.mockResolvedValue(lot());
		downloadMock.mockRejectedValue({
			code: 'PAYMENT_BATCH_CANCELLED',
			message: 'Ce lot est annulé : son fichier ne se télécharge plus.',
			status: 409,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-download'));
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
		expect((await r.findByTestId('payment-batch-action-error')).textContent).toContain(
			'Ce lot est annulé',
		);
	});

	it('le refus du téléchargement se dit sous son bouton, une seule fois, et s’annonce (#2297)', async () => {
		connecter('Comptable');
		getMock.mockResolvedValue(lot());
		downloadMock.mockRejectedValue({ code: 'X', message: 'Nom trop long', status: 409 });
		confirmMock.mockRejectedValue({ code: 'Y', message: 'Date refusée', status: 400 });
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-download'));
		const refus = await r.findByTestId('payment-batch-action-error');
		expect(refus.textContent).toContain('Nom trop long');
		expect(refus.getAttribute('role')).toBe('alert');
		expect(r.getByTestId('payment-batch-actions').contains(refus)).toBe(false);

		// L’erreur d’une autre action reste près de son bouton, même après un téléchargement refusé.
		await waitFor(() =>
			expect((r.getByTestId('payment-batch-confirm') as HTMLButtonElement).disabled).toBe(false),
		);
		await fireEvent.click(r.getByTestId('payment-batch-confirm'));
		await waitFor(() =>
			expect(r.getByTestId('payment-batch-action-error').textContent).toContain('Date refusée'),
		);
		const erreur = r.getByTestId('payment-batch-action-error');
		expect(erreur.getAttribute('role')).toBe('alert');
		expect(r.getByTestId('payment-batch-actions').contains(erreur)).toBe(true);
	});
});

describe('fiche d’un lot — la place de l’erreur (#2297)', () => {
	const refuse = (message: string) => ({ code: 'X', message, status: 409 });

	it.each([
		['annulé', lot({ status: 'cancelled' })],
		['dont une ligne est libérée', lot({ items: [ligne({ releasedAt: '2026-06-22T08:00:00' })] })],
	])('téléchargement refusé, lot %s entre-temps : dit une seule fois', async (_cas, relu) => {
		connecter('Comptable');
		getMock.mockResolvedValueOnce(lot()).mockResolvedValue(relu);
		downloadMock.mockRejectedValue(refuse('Le fichier ne se télécharge plus.'));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-download'));
		expect(await r.findByTestId('payment-batch-download-blocked')).toBeTruthy();
		expect(r.queryByTestId('payment-batch-action-error')).toBeNull();
	});

	type Rendu = ReturnType<typeof render<typeof Page>>;
	const clic = async (r: Rendu, id: string) => fireEvent.click(await r.findByTestId(id));
	it.each<[string, Partial<PaymentBatchResponse>, typeof cancelMock, (r: Rendu) => Promise<void>]>([
		[
			'annulation',
			{},
			cancelMock,
			async (r) => {
				vi.spyOn(window, 'confirm').mockReturnValueOnce(true);
				await clic(r, 'payment-batch-cancel');
			},
		],
		[
			'annulation déclarée',
			TELECHARGE,
			cancelDeclaredMock,
			async (r) => {
				await clic(r, 'payment-batch-cancel-declared');
				await clic(r, 'payment-batch-cancel-declared-dialog-choice-payments_rejected');
				await clic(r, 'payment-batch-cancel-declared-dialog-checkbox');
				await clic(r, 'payment-batch-cancel-declared-dialog-confirm');
			},
		],
		[
			'libération',
			TELECHARGE,
			releaseMock,
			async (r) => {
				await clic(r, 'payment-batch-item-release');
				await clic(r, 'payment-batch-release-dialog-checkbox');
				await clic(r, 'payment-batch-release-dialog-confirm');
			},
		],
	])('téléchargement refusé, puis %s refusée : l’erreur est près de l’action', async (_cas, over, mock, agir) => {
		connecter('Admin');
		getMock.mockResolvedValue(lot(over));
		downloadMock.mockRejectedValue(refuse('Téléchargement refusé'));
		mock.mockRejectedValue(refuse('Action refusée'));
		const r = render(Page);
		await clic(r, 'payment-batch-download');
		if (over.pain001DownloadedAt) await clic(r, 'payment-batch-download-warning-confirm');
		await waitFor(() =>
			expect(r.getByTestId('payment-batch-action-error').textContent).toContain('Téléchargement refusé'),
		);
		await waitFor(() =>
			expect((r.getByTestId('payment-batch-confirm') as HTMLButtonElement).disabled).toBe(false),
		);
		await agir(r);
		await waitFor(() =>
			expect(r.getByTestId('payment-batch-action-error').textContent).toContain('Action refusée'),
		);
		expect(
			r.getByTestId('payment-batch-actions').contains(r.getByTestId('payment-batch-action-error')),
		).toBe(true);
	});
});

describe('fiche d’un lot — libération et annulation (M-4, M-5)', () => {
	it('« Libérer » : la date d’exécution, et le bouton désactivé sans la case (M17)', async () => {
		connecter('Admin');
		getMock.mockResolvedValue(lot(TELECHARGE));
		releaseMock.mockResolvedValue(lot({ ...TELECHARGE, status: 'cancelled' }));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-item-release'));
		const dialogue = await r.findByTestId('payment-batch-release-dialog');
		expect(dialogue.textContent).toContain('Date d’exécution demandée : 01.07.2026');
		const confirmer = r.getByTestId('payment-batch-release-dialog-confirm') as HTMLButtonElement;
		expect(confirmer.disabled).toBe(true);
		await fireEvent.click(r.getByTestId('payment-batch-release-dialog-checkbox'));
		expect(confirmer.disabled).toBe(false);
		await fireEvent.click(confirmer);
		await waitFor(() => expect(releaseMock).toHaveBeenCalledWith(7, 11));
	});

	// Revue de code P2, MEDIUM-1 (variante (b), décision de Guy du 2026-12-05) : la mise en
	// garde et la case dépendent de l'état du fichier. Kesh ne sait jamais si le fichier a été
	// remis à la banque ; il sait seulement s'il a été téléchargé.
	async function ouvrirLiberation(over: Partial<PaymentBatchResponse>) {
		connecter('Admin');
		getMock.mockResolvedValue(lot(over));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-item-release'));
		return { r, dialogue: await r.findByTestId('payment-batch-release-dialog') };
	}

	it('libération, lot téléchargé : le fichier gardé contient la facture, date, case e-banking', async () => {
		const { dialogue } = await ouvrirLiberation(TELECHARGE);
		const texte = dialogue.textContent ?? '';
		expect(texte).toContain('Le fichier de ce lot contient toujours cette facture.');
		expect(texte).toContain('Date d’exécution demandée : 01.07.2026');
		expect(texte).toContain('J’ai vérifié dans mon e-banking');
		expect(texte).not.toContain('Kesh ne sait pas');
	});

	it('libération, état inconnu : Kesh ne sait pas, date, case e-banking', async () => {
		const { dialogue } = await ouvrirLiberation({
			pain001FileState: 'unknown',
			pain001DownloadedAt: null,
			items: [ligne({ releasable: true })],
		});
		const texte = dialogue.textContent ?? '';
		expect(texte).toContain('Kesh ne sait pas si un fichier de ce lot a été transmis à votre banque.');
		expect(texte).toContain('Date d’exécution demandée : 01.07.2026');
		expect(texte).toContain('J’ai vérifié dans mon e-banking');
		expect(texte).not.toContain('contient toujours');
	});

	it('libération, lot confirmé jamais téléchargé : aucun fichier, pas de date, case de confirmation', async () => {
		const { r, dialogue } = await ouvrirLiberation({
			status: 'confirmed',
			confirmedAt: '2026-07-02T08:00:00',
			pain001FileState: 'not_downloaded',
			pain001DownloadedAt: null,
			items: [ligne({ releasable: true })],
		});
		releaseMock.mockResolvedValue(lot());
		const texte = dialogue.textContent ?? '';
		expect(texte).toContain('Le fichier de ce lot n’a jamais été téléchargé');
		expect(texte).toContain('La libérer la retire du lot.');
		expect(texte).not.toContain('Date d’exécution');
		expect(texte).not.toContain('contient toujours');
		expect(texte).not.toContain('e-banking');
		expect(texte).toContain('Je confirme vouloir libérer cette facture du lot.');
		const confirmer = r.getByTestId('payment-batch-release-dialog-confirm') as HTMLButtonElement;
		expect(confirmer.disabled, 'la case reste obligatoire').toBe(true);
		await fireEvent.click(r.getByTestId('payment-batch-release-dialog-checkbox'));
		await fireEvent.click(confirmer);
		await waitFor(() => expect(releaseMock).toHaveBeenCalledWith(7, 11));
	});

	it('le Comptable n’a ni « Libérer » ni l’annulation d’un lot téléchargé : renvoi', async () => {
		connecter('Comptable');
		getMock.mockResolvedValue(lot(TELECHARGE));
		const r = render(Page);
		expect(await r.findByTestId('payment-batch-cancel-admin-only')).toBeTruthy();
		expect(r.queryByTestId('payment-batch-item-release')).toBeNull();
		expect(r.queryByTestId('payment-batch-cancel')).toBeNull();
		expect(r.queryByTestId('payment-batch-cancel-declared')).toBeNull();
	});

	// Revue de code P1, LOW-1 — une facture payée d'un lot confirmé (`releasable: false`)
	// n'offre pas « Libérer » ; la facture rouverte (`releasable: true`) l'offre.
	it('lot confirmé : « Libérer » sur la seule ligne que le serveur dit libérable', async () => {
		connecter('Admin');
		getMock.mockResolvedValue(
			lot({
				...TELECHARGE,
				status: 'confirmed',
				confirmedAt: '2026-07-02T08:00:00',
				items: [
					ligne({ supplierInvoiceId: 11, releasable: false }),
					ligne({ supplierInvoiceId: 12, position: 1, endToEndId: 'PAY-7-12', releasable: true }),
				],
			}),
		);
		const r = render(Page);
		expect(await r.findAllByTestId('payment-batch-item-release')).toHaveLength(1);
	});

	it('lot jamais téléchargé : le geste ordinaire, pas de dialogue des motifs', async () => {
		connecter('Admin');
		getMock.mockResolvedValue(lot());
		const r = render(Page);
		expect(await r.findByTestId('payment-batch-cancel')).toBeTruthy();
		expect(r.queryByTestId('payment-batch-cancel-declared')).toBeNull();
		expect(r.queryByTestId('payment-batch-item-release')).toBeNull();
	});

	it('annulation par l’Administrateur : motif ET case obligatoires', async () => {
		connecter('Admin');
		getMock.mockResolvedValue(lot(TELECHARGE));
		cancelDeclaredMock.mockResolvedValue(lot({ ...TELECHARGE, status: 'cancelled' }));
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-cancel-declared'));
		await r.findByTestId('payment-batch-cancel-declared-dialog');
		const confirmer = r.getByTestId(
			'payment-batch-cancel-declared-dialog-confirm',
		) as HTMLButtonElement;
		expect(confirmer.disabled).toBe(true);
		await fireEvent.click(r.getByTestId('payment-batch-cancel-declared-dialog-checkbox'));
		expect(confirmer.disabled, 'case sans motif').toBe(true);
		await fireEvent.click(
			r.getByTestId('payment-batch-cancel-declared-dialog-choice-payments_rejected'),
		);
		expect(confirmer.disabled).toBe(false);
		await fireEvent.click(confirmer);
		await waitFor(() =>
			expect(cancelDeclaredMock).toHaveBeenCalledWith(7, 'payments_rejected'),
		);
	});

	it('un `409` à la libération : la fiche se relit (M19)', async () => {
		connecter('Admin');
		getMock.mockResolvedValue(lot(TELECHARGE));
		releaseMock.mockRejectedValue({
			code: 'PAYMENT_BATCH_ITEM_NOT_RELEASABLE',
			message: 'Cette facture ne peut pas être libérée de ce lot.',
			status: 409,
		});
		const r = render(Page);
		await fireEvent.click(await r.findByTestId('payment-batch-item-release'));
		await fireEvent.click(await r.findByTestId('payment-batch-release-dialog-checkbox'));
		await fireEvent.click(r.getByTestId('payment-batch-release-dialog-confirm'));
		await waitFor(() => expect(getMock).toHaveBeenCalledTimes(2));
	});
});
