// Story 84-4b (AC-1 à AC-11, AC-16) — le panneau de la période et la correction d'un décompte
// déposé : Rouvrir (Administrateur seul, jamais une concordance, offert malgré une concordance
// déposée), la phrase du Comptable, l'envoi (corps `{ version, motif trimé }`, relecture, notices),
// les refus et leur action, le conflit (motif gardé), l'issue inconnue, Préparer le rectificatif,
// le brouillon rectificatif (rappel de la version remplacée, écart, avertissement du dépôt).

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const m = vi.hoisted(() => ({
	createVatReturn: vi.fn(),
	fileVatReturn: vi.fn(),
	deleteVatReturn: vi.fn(),
	downloadVatReturnXml: vi.fn(),
	getVatReturn: vi.fn(),
	reopenVatReturn: vi.fn(),
	createVatReturnCorrection: vi.fn(),
	hydrate: vi.fn(),
	toastSuccess: vi.fn(),
}));

vi.mock('./vat-returns.api', () => ({
	createVatReturn: m.createVatReturn,
	fileVatReturn: m.fileVatReturn,
	deleteVatReturn: m.deleteVatReturn,
	downloadVatReturnXml: m.downloadVatReturnXml,
	getVatReturn: m.getVatReturn,
	reopenVatReturn: m.reopenVatReturn,
	createVatReturnCorrection: m.createVatReturnCorrection,
}));
// Story 84-6b (AC-1) — le panneau des pièces monté dans la vue : aucune pièce.
vi.mock('./vat-return-documents.api', () => ({
	listVatReturnDocuments: vi.fn(async () => []),
	addVatReturnDocument: vi.fn(),
	downloadVatReturnDocument: vi.fn(),
}));
// Story tva4b-5 — les panneaux de comptabilisation et de paiement : rien à comptabiliser ni à payer.
vi.mock('./vat-return-settlement.api', async () => {
	const h = await import('./vat-returns.test-helper');
	return {
		getVatSettlement: vi.fn(async () => h.vueProposee({ nothingToPost: true })),
		settleVatReturn: vi.fn(),
		cancelVatSettlement: vi.fn(),
		getVatPaymentProposal: vi.fn(),
		setVatReturnPayment: vi.fn(),
		readVatReturnPayment: vi.fn(async () => h.depose({ paymentStatus: 'nothing_due' })),
	};
});
vi.mock('$lib/app/stores/auth.svelte', () => ({ authState: { hydrate: m.hydrate, currentUser: null } }));
vi.mock('svelte-sonner', () => ({ toast: { success: m.toastSuccess, error: vi.fn() } }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec({})(k, f, a), i18nLocale: () => 'fr-CH' };
});

import VatFilingPanel from './VatFilingPanel.svelte';
import { decompte, deltaNul, deltaServi, depose, erreur, formServi, periodeDeDepot, resume } from './vat-returns.test-helper';
import type { VatFilingPeriod, VatReturnDetail, VatReturnSummary } from './vat-returns.types';

const onStale = vi.fn();
const onUpdated = vi.fn();

interface Options {
	filingPeriod?: VatFilingPeriod;
	current?: VatReturnDetail | null;
	draft?: VatReturnDetail | null;
	role?: string;
	yearReturns?: VatReturnSummary[];
}

function rendre(o: Options = {}) {
	const role = o.role ?? 'Admin';
	return render(VatFilingPanel, {
		year: 2025,
		filingPeriod: o.filingPeriod ?? deposee(),
		current: o.current === undefined ? depose() : o.current,
		draft: o.draft ?? null,
		formState: formServi(),
		canWrite: role === 'Admin' || role === 'Comptable',
		role,
		periodLabel: 'Trimestre 2 de 2025',
		yearReturns: o.yearReturns ?? [resume()],
		onUpdated,
		onStale,
	});
}

function deposee(): VatFilingPeriod {
	return periodeDeDepot(2, { status: 'filed', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00' });
}
function rouverte(draftId: number | null = null): VatFilingPeriod {
	return periodeDeDepot(2, { status: 'reopened', currentReturnId: 8, revision: 1, filedAt: '2025-07-10T09:30:00', draftId });
}
const versionRouverte = () =>
	depose({ status: 'reopened', reopenedAt: '2025-08-01T10:00:00', reopenedByLabel: 'admin', reopenReason: 'Oubli', version: 2 });

beforeEach(() => {
	for (const f of Object.values(m)) f.mockReset();
	onStale.mockReset();
	onUpdated.mockReset();
	m.getVatReturn.mockResolvedValue(depose({ version: 5 }));
});

async function ouvrirEtSaisir(motif = '  Erreur de taux  ') {
	await fireEvent.click(screen.getByTestId('vat-return-reopen'));
	await waitFor(() => expect(m.getVatReturn).toHaveBeenCalledWith(8));
	await fireEvent.input(screen.getByTestId('vat-return-reopen-motif'), { target: { value: motif } });
}

describe('AC-1, AC-16 — Rouvrir', () => {
	it('Administrateur, période déposée : bouton Rouvrir…', () => {
		rendre();
		expect(screen.getByTestId('vat-return-reopen').textContent).toContain('Rouvrir…');
		expect(screen.queryByTestId('vat-returns-reopen-ask-admin')).toBeNull();
	});

	it('Comptable : aucun bouton, la phrase « un administrateur doit le rouvrir »', () => {
		rendre({ role: 'Comptable' });
		expect(screen.queryByTestId('vat-return-reopen')).toBeNull();
		expect(screen.getByTestId('vat-returns-reopen-ask-admin').textContent).toContain('un administrateur doit le rouvrir');
	});

	it('Consultation : ni bouton ni phrase', () => {
		rendre({ role: 'Consultation' });
		expect(screen.queryByTestId('vat-return-reopen')).toBeNull();
		expect(screen.queryByTestId('vat-returns-reopen-ask-admin')).toBeNull();
	});

	it('concordance annuelle déposée dans returns[] : le bouton reste, le dialogue avertit (C-0-12)', async () => {
		rendre({ yearReturns: [resume(), resume({ id: 30, period: 0, kind: 'annual', status: 'filed' })] });
		await ouvrirEtSaisir();
		expect(screen.getByTestId('vat-return-reopen-effect-annual')).toBeTruthy();
	});

	it('version courante absente de returns[] : aucun geste, bouton Relire', async () => {
		rendre({ yearReturns: [] });
		expect(screen.queryByTestId('vat-return-reopen')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-return-reload'));
		expect(onStale).toHaveBeenCalled();
	});
});

describe('AC-3 — l’envoi', () => {
	it('corps { version relue à l’ouverture, motif trimé } ; succès : notification, relecture, notices', async () => {
		m.reopenVatReturn.mockResolvedValue({
			...versionRouverte(),
			notices: [{ code: 'BOOKS_LOCK_COVERS_PERIOD', params: { booksLockedThrough: '2025-09-30', periodEnd: '2025-06-30' } }],
		});
		rendre();
		await ouvrirEtSaisir();
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		expect(m.reopenVatReturn).toHaveBeenCalledWith(8, { version: 5, motif: 'Erreur de taux' });
		const corps = m.reopenVatReturn.mock.calls[0][1];
		expect(corps).not.toHaveProperty('revision');
		await waitFor(() => expect(onStale).toHaveBeenCalled());
		expect(m.toastSuccess).toHaveBeenCalledWith('Décompte rouvert.');
		expect(onUpdated).not.toHaveBeenCalled();
		const notices = screen.getByTestId('vat-return-reopen-notices');
		expect(notices.getAttribute('role')).toBe('status');
		expect(notices.textContent).toContain('30.09.2025');
		expect(notices.querySelector('a')?.getAttribute('href')).toBe('/settings');
		expect(screen.queryByTestId('vat-return-reopen-motif')).toBeNull();
	});
});

describe('AC-10, AC-11 — refus, conflit, issue inconnue', () => {
	it('already_reopened : dialogue fermé, message du serveur, relecture', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(409, 'VAT_RETURN_NOT_REOPENABLE', { reason: 'already_reopened' }, 'Déjà rouvert.'));
		rendre();
		await ouvrirEtSaisir();
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		await waitFor(() => expect(onStale).toHaveBeenCalled());
		expect(screen.queryByTestId('vat-return-reopen-motif')).toBeNull();
		expect(screen.getByTestId('vat-returns-message').textContent).toContain('Déjà rouvert.');
	});

	it('superseded : message dans le dialogue et bouton « Ouvrir la version déposée »', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(409, 'VAT_RETURN_NOT_REOPENABLE', { reason: 'superseded' }, 'Version remplacée.'));
		rendre();
		await ouvrirEtSaisir();
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		expect((await screen.findByTestId('vat-return-reopen-error')).textContent).toContain('Version remplacée.');
		await fireEvent.click(screen.getByTestId('vat-return-refusal-open-current'));
		expect(onStale).toHaveBeenCalled();
	});

	it('conflit de version : dialogue ouvert, motif gardé, phrase « relu », relecture', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(409, 'OPTIMISTIC_LOCK_CONFLICT', undefined, 'Conflit.'));
		rendre();
		await ouvrirEtSaisir('Mon motif');
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		expect((await screen.findByTestId('vat-return-reopen-info')).textContent).toContain('il a été relu');
		expect((screen.getByTestId('vat-return-reopen-motif') as HTMLTextAreaElement).value).toBe('Mon motif');
		expect(onStale).toHaveBeenCalled();
	});

	it('conflit, puis la version relue n’est plus déposée : le dialogue se ferme', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(409, 'OPTIMISTIC_LOCK_CONFLICT'));
		const r = rendre();
		await ouvrirEtSaisir();
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		await screen.findByTestId('vat-return-reopen-info');
		await r.rerender({ filingPeriod: rouverte(), current: versionRouverte() });
		await waitFor(() => expect(screen.queryByTestId('vat-return-reopen-motif')).toBeNull());
	});

	it('issue inconnue : aucun rejeu, phrase et relecture, bouton Relire', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(0, 'NETWORK_ERROR'));
		rendre();
		await ouvrirEtSaisir();
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		expect((await screen.findByTestId('vat-returns-unknown-outcome')).textContent).toContain('La réponse n’est pas parvenue');
		expect(m.reopenVatReturn).toHaveBeenCalledTimes(1);
		expect(onStale).toHaveBeenCalled();
		expect(screen.getByTestId('vat-return-reload')).toBeTruthy();
	});

	it('revue P2 (issue 14) : 5xx (panne au COMMIT) = issue inconnue, aucun rejeu, relecture', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(503, 'SERVICE_UNAVAILABLE', undefined, 'Indisponible.'));
		rendre();
		await ouvrirEtSaisir();
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		expect((await screen.findByTestId('vat-returns-unknown-outcome')).textContent).toContain('La réponse n’est pas parvenue');
		expect(m.reopenVatReturn).toHaveBeenCalledTimes(1);
		expect(onStale).toHaveBeenCalled();
	});

	it('403 : relecture de l’utilisateur courant et de l’écran', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(403, 'FORBIDDEN', undefined, 'Interdit.'));
		rendre();
		await ouvrirEtSaisir();
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		await waitFor(() => expect(m.hydrate).toHaveBeenCalled());
		expect(onStale).toHaveBeenCalled();
	});

	it('404 : phrase « version introuvable » et relecture', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(404, 'VAT_RETURN_NOT_FOUND', { vatReturnId: 8 }));
		rendre();
		await ouvrirEtSaisir();
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		expect((await screen.findByTestId('vat-returns-message')).textContent).toContain('introuvable');
		expect(onStale).toHaveBeenCalled();
	});
});

// Revue de code P2 (L-2, L-3) — le verrou après un conflit, et une lecture abandonnée qui répond tard.
describe('Revue P2 — verrou du dialogue', () => {
	it('L-2 : après un conflit, Rouvrir attend un détail relu d’une autre version (jamais la version refusée)', async () => {
		m.reopenVatReturn.mockRejectedValue(erreur(409, 'OPTIMISTIC_LOCK_CONFLICT'));
		const r = rendre({ current: depose({ version: 5 }) });
		await ouvrirEtSaisir('Mon motif');
		await fireEvent.click(screen.getByTestId('vat-return-reopen-confirm'));
		await screen.findByTestId('vat-return-reopen-info');
		const bouton = () => screen.getByTestId('vat-return-reopen-confirm') as HTMLButtonElement;
		expect(bouton().disabled).toBe(true);
		await r.rerender({ current: depose({ version: 6 }) });
		await waitFor(() => expect(bouton().disabled).toBe(false));
		m.reopenVatReturn.mockResolvedValue({ ...versionRouverte(), notices: [] });
		await fireEvent.click(bouton());
		expect(m.reopenVatReturn).toHaveBeenLastCalledWith(8, { version: 6, motif: 'Mon motif' });
	});

	it('L-3 : la lecture d’un dialogue annulé qui échoue tard ne ferme pas le dialogue rouvert', async () => {
		let rejeter: (e: unknown) => void = () => {};
		m.getVatReturn.mockReturnValueOnce(new Promise((_, rej) => (rejeter = rej)));
		rendre();
		await fireEvent.click(screen.getByTestId('vat-return-reopen'));
		await fireEvent.click(screen.getByTestId('vat-return-reopen-cancel'));
		await waitFor(() => expect(screen.queryByTestId('vat-return-reopen-dialog')).toBeNull());
		m.getVatReturn.mockResolvedValueOnce(depose({ version: 5 }));
		await fireEvent.click(screen.getByTestId('vat-return-reopen'));
		await screen.findByTestId('vat-return-reopen-dialog');
		rejeter(erreur(500, 'INTERNAL_ERROR', undefined, 'Erreur tardive.'));
		await new Promise((x) => setTimeout(x, 20));
		expect(screen.getByTestId('vat-return-reopen-dialog')).toBeTruthy();
		expect(screen.queryByTestId('vat-returns-message')).toBeNull();
	});
});

// Revue de code P1 (M1) — la lecture du verrou à l'ouverture du dialogue.
describe('Revue P1 (M1) — lecture du verrou à l’ouverture', () => {
	it('échec de la lecture (500) : le dialogue se ferme, le message du serveur dans le panneau, Rouvrir de nouveau offert', async () => {
		m.getVatReturn.mockRejectedValue(erreur(500, 'INTERNAL_ERROR', undefined, 'Erreur du serveur.'));
		rendre();
		await fireEvent.click(screen.getByTestId('vat-return-reopen'));
		await waitFor(() => expect(screen.queryByTestId('vat-return-reopen-dialog')).toBeNull());
		expect(screen.getByTestId('vat-returns-message').textContent).toContain('Erreur du serveur.');
		expect(screen.getByTestId('vat-return-reopen')).toBeTruthy();
	});

	it('lecture en cours : Annuler reste actif (seul Rouvrir attend le verrou)', async () => {
		m.getVatReturn.mockReturnValue(new Promise(() => {}));
		rendre();
		await fireEvent.click(screen.getByTestId('vat-return-reopen'));
		expect((screen.getByTestId('vat-return-reopen-cancel') as HTMLButtonElement).disabled).toBe(false);
		expect((screen.getByTestId('vat-return-reopen-confirm') as HTMLButtonElement).disabled).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-return-reopen-cancel'));
		await waitFor(() => expect(screen.queryByTestId('vat-return-reopen-dialog')).toBeNull());
	});
});

// Revue de code P1 (L2) — les notices d'un geste ne survivent pas au dépôt ni à la suppression.
describe('Revue P1 (L2) — notices effacées après dépôt ou suppression', () => {
	const brouillon = () => decompte({ id: 9, kind: 'correction', revision: 2, supersedesId: 8, delta: deltaServi(), version: 1 });

	it('après la suppression du brouillon rectificatif', async () => {
		m.createVatReturnCorrection.mockResolvedValue({
			...brouillon(),
			notices: [{ code: 'PRESCRIPTION_LIKELY', params: { year: 2025, prescribedFrom: '2031-01-01' } }],
		});
		m.deleteVatReturn.mockResolvedValue(undefined);
		const r = rendre({ filingPeriod: rouverte(), current: versionRouverte(), yearReturns: [resume({ status: 'reopened' })] });
		await fireEvent.click(screen.getByTestId('vat-return-prepare-correction'));
		await screen.findByTestId('vat-return-reopen-notices');
		await r.rerender({ filingPeriod: rouverte(9), current: versionRouverte(), draft: brouillon() });
		await fireEvent.click(screen.getByTestId('vat-returns-delete'));
		await fireEvent.click(screen.getByTestId('vat-returns-delete-confirm'));
		await waitFor(() => expect(screen.queryByTestId('vat-return-reopen-notices')).toBeNull());
	});

	it('après le dépôt du rectificatif', async () => {
		m.createVatReturnCorrection.mockResolvedValue({
			...brouillon(),
			notices: [{ code: 'PRESCRIPTION_LIKELY', params: { year: 2025, prescribedFrom: '2031-01-01' } }],
		});
		m.fileVatReturn.mockResolvedValue({
			vatReturn: { ...brouillon(), status: 'filed' },
			staleAcknowledged: false,
			booksLock: { current: null, proposedThrough: null, canAdvance: false },
			notices: [],
		});
		const r = rendre({ filingPeriod: rouverte(), current: versionRouverte(), yearReturns: [resume({ status: 'reopened' })] });
		await fireEvent.click(screen.getByTestId('vat-return-prepare-correction'));
		await screen.findByTestId('vat-return-reopen-notices');
		await r.rerender({ filingPeriod: rouverte(9), current: versionRouverte(), draft: brouillon() });
		await fireEvent.click(screen.getByTestId('vat-returns-file'));
		await fireEvent.click(screen.getByTestId('vat-returns-file-confirm-button'));
		await waitFor(() => expect(screen.queryByTestId('vat-return-reopen-notices')).toBeNull());
	});
});

describe('AC-6 — Préparer le rectificatif', () => {
	it('période rouverte sans brouillon : phrase et bouton (Comptable), appel avec la version rouverte, relecture, notices', async () => {
		m.createVatReturnCorrection.mockResolvedValue({
			...decompte({ id: 9, kind: 'correction', revision: 2 }),
			notices: [{ code: 'PRESCRIPTION_LIKELY', params: { year: 2025, prescribedFrom: '2031-01-01' } }],
		});
		rendre({ role: 'Comptable', filingPeriod: rouverte(), current: versionRouverte(), yearReturns: [resume({ status: 'reopened' })] });
		expect(screen.getByTestId('vat-returns-prepare-correction-hint').textContent).toContain('Corrigez d’abord les écritures');
		expect(screen.queryByTestId('vat-returns-prepare-correction-annual')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-return-prepare-correction'));
		expect(m.createVatReturnCorrection).toHaveBeenCalledWith(8, 2);
		await waitFor(() => expect(onStale).toHaveBeenCalled());
		expect(screen.getByTestId('vat-return-reopen-notices').textContent).toContain('01.01.2031');
	});

	it('Consultation : aucun bouton', () => {
		rendre({ role: 'Consultation', filingPeriod: rouverte(), current: versionRouverte(), yearReturns: [resume({ status: 'reopened' })] });
		expect(screen.queryByTestId('vat-return-prepare-correction')).toBeNull();
	});

	it('concordance déposée : phrase d’avertissement, le bouton reste offert', () => {
		rendre({
			filingPeriod: rouverte(),
			current: versionRouverte(),
			yearReturns: [resume({ status: 'reopened' }), resume({ id: 30, period: 0, kind: 'annual', status: 'filed' })],
		});
		expect(screen.getByTestId('vat-returns-prepare-correction-annual').textContent).toContain('concordance annuelle est déposée');
		expect(screen.getByTestId('vat-return-prepare-correction')).toBeTruthy();
	});

	it('brouillon existant : message du serveur et « Voir le brouillon »', async () => {
		m.createVatReturnCorrection.mockRejectedValue(erreur(409, 'VAT_RETURN_DRAFT_EXISTS', { existingId: 9 }, 'Un brouillon existe.'));
		rendre({ filingPeriod: rouverte(), current: versionRouverte(), yearReturns: [resume({ status: 'reopened' })] });
		await fireEvent.click(screen.getByTestId('vat-return-prepare-correction'));
		expect((await screen.findByTestId('vat-returns-message')).textContent).toContain('Un brouillon existe.');
		await fireEvent.click(screen.getByTestId('vat-return-refusal-show-draft'));
		expect(onStale).toHaveBeenCalled();
	});

	it('revue P3 (L-2) : 5xx (panne au COMMIT) = issue inconnue, aucun rejeu, relecture', async () => {
		m.createVatReturnCorrection.mockRejectedValue(erreur(503, 'SERVICE_UNAVAILABLE', undefined, 'Indisponible.'));
		rendre({ filingPeriod: rouverte(), current: versionRouverte(), yearReturns: [resume({ status: 'reopened' })] });
		await fireEvent.click(screen.getByTestId('vat-return-prepare-correction'));
		expect((await screen.findByTestId('vat-returns-unknown-outcome')).textContent).toContain('La réponse n’est pas parvenue');
		expect(m.createVatReturnCorrection).toHaveBeenCalledTimes(1);
		expect(onStale).toHaveBeenCalled();
	});

	it('conflit de version : phrase « relu » dans le panneau et relecture', async () => {
		m.createVatReturnCorrection.mockRejectedValue(erreur(409, 'OPTIMISTIC_LOCK_CONFLICT'));
		rendre({ filingPeriod: rouverte(), current: versionRouverte(), yearReturns: [resume({ status: 'reopened' })] });
		await fireEvent.click(screen.getByTestId('vat-return-prepare-correction'));
		expect((await screen.findByTestId('vat-returns-conflict')).textContent).toContain('il a été relu');
		expect(onStale).toHaveBeenCalled();
	});
});

describe('AC-7, AC-8 — le brouillon rectificatif', () => {
	const brouillon = (delta = deltaServi()) =>
		decompte({ id: 9, kind: 'correction', revision: 2, supersedesId: 8, delta });

	it('titre de 84-3b, rappel de la version remplacée, écart au-dessus des chiffres', () => {
		rendre({ filingPeriod: rouverte(9), current: versionRouverte(), draft: brouillon(), yearReturns: [resume({ status: 'reopened' })] });
		expect(screen.getByTestId('vat-returns-draft-title').textContent).toContain('Brouillon du rectificatif — version 2');
		expect(screen.getByTestId('vat-returns-correction-replaces').textContent).toContain('remplace la version 1 déposée le 10.07.2025');
		expect(screen.getByTestId('vat-return-delta')).toBeTruthy();
		const ordre = screen.getByTestId('vat-return-delta').compareDocumentPosition(screen.getByTestId('vat-returns-draft-figures-details'));
		expect(ordre & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('aucun écart : « Aucun écart »', () => {
		rendre({ filingPeriod: rouverte(9), current: versionRouverte(), draft: brouillon(deltaNul()), yearReturns: [resume({ status: 'reopened' })] });
		expect(screen.getByTestId('vat-return-delta-none')).toBeTruthy();
	});

	it('confirmation du dépôt : avertissement de remplacement et rappel du type rectificatif', async () => {
		rendre({ filingPeriod: rouverte(9), current: versionRouverte(), draft: brouillon(), yearReturns: [resume({ status: 'reopened' })] });
		await fireEvent.click(screen.getByTestId('vat-returns-file'));
		const w = screen.getByTestId('vat-returns-file-correction-warning').textContent ?? '';
		expect(w).toContain('La version 1 sera remplacée');
		expect(w).toContain('rectificatif');
	});

	it('brouillon initial : ni rappel, ni écart, ni avertissement de remplacement', async () => {
		rendre({ filingPeriod: periodeDeDepot(2, { status: 'draft', draftId: 7 }), current: null, draft: decompte(), yearReturns: [] });
		expect(screen.queryByTestId('vat-returns-correction-replaces')).toBeNull();
		expect(screen.queryByTestId('vat-return-delta')).toBeNull();
		await fireEvent.click(screen.getByTestId('vat-returns-file'));
		expect(screen.queryByTestId('vat-returns-file-correction-warning')).toBeNull();
	});
});
