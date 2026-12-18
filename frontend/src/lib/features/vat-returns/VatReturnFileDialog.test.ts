// Story 84-3b (AC-7) — « J'ai déposé ce décompte » : textes de l'étape 1 (trois gels, ce qui reste
// permis) ; envoi SANS accusé ; brouillon périmé (écarts, case qui seule active le bouton, renvoi
// avec l'accusé) ; réglage changé `acknowledgeable: false` (C-0-20 : phrase du serveur, ni case ni
// bouton, aucun renvoi) ; motif d'un recalcul impossible ; refus après l'accusé ; dépôt accusé
// (avertissement lu avant la fermeture) ; notices (phrase générique, jamais le code) ; verrou proposé
// (Avancer → lockBooks, Pas maintenant → rien) ; fermetures sur 404 et conflits.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const m = vi.hoisted(() => ({ fileVatReturn: vi.fn(), lockBooks: vi.fn(), toast: vi.fn() }));

vi.mock('./vat-returns.api', () => ({ fileVatReturn: m.fileVatReturn }));
vi.mock('$lib/features/settings/settings.api', () => ({ lockBooks: m.lockBooks }));
vi.mock('svelte-sonner', () => ({ toast: { success: m.toast, error: vi.fn() } }));
vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: h.traduireAvec({}), i18nLocale: () => 'fr-CH' };
});

import VatReturnFileDialog from './VatReturnFileDialog.svelte';
import { decompte, depose, erreur } from './vat-returns.test-helper';
import type { VatReturnFiled } from './vat-returns.types';

const onCancel = vi.fn();
const onFiled = vi.fn();
const onConflict = vi.fn();

beforeEach(() => {
	for (const f of [m.fileVatReturn, m.lockBooks, m.toast, onCancel, onFiled, onConflict]) f.mockReset();
});

function rendre() {
	return render(VatReturnFileDialog, { vatReturn: decompte({ version: 4 }), onCancel, onFiled, onConflict });
}

function reponse(p: Partial<VatReturnFiled> = {}): VatReturnFiled {
	return {
		vatReturn: depose(),
		staleAcknowledged: false,
		booksLock: { current: null, proposedThrough: null, canAdvance: false },
		notices: [],
		...p,
	};
}

const PERIME = {
	figures: [{ box: 200, snapshot: '4321.00', ledger: '4521.00' }],
	rates: [
		{ list: 'suppliesPerRate', box: 303, category: 'normal', rate: '8.10', snapshotBase: '4321.00', ledgerBase: '4521.00', snapshotTax: '350.00', ledgerTax: '366.20' },
	],
	linesAdded: 1,
	linesRemoved: 0,
	linesChanged: 2,
	lineIds: { added: [41], removed: [], changed: [12, 13] },
	header: { uid: false, organisationName: true },
	settingsChanged: false,
	acknowledgeable: true,
};

const confirmer = () => fireEvent.click(screen.getByTestId('vat-returns-file-confirm-button'));

async function jusquAuPerime(details: Record<string, unknown> = PERIME, message?: string) {
	m.fileVatReturn.mockRejectedValueOnce(erreur(409, 'VAT_RETURN_STALE', details, message));
	rendre();
	await confirmer();
	await screen.findByTestId('vat-returns-stale');
}

describe('étape 1 — confirmation', () => {
	it('textes : déposer d’abord, les trois gels, ce qui reste permis, comment corriger', () => {
		rendre();
		const t = screen.getByTestId('vat-returns-file-confirm').textContent ?? '';
		expect(t).toContain('Confirmez seulement après avoir déposé le fichier XML');
		const gels = screen.getByTestId('vat-returns-file-freezes').querySelectorAll('li');
		expect(gels).toHaveLength(3);
		expect(gels[0].textContent).toContain('ni leurs montants ni leurs codes TVA ne se modifient');
		expect(gels[0].textContent).toContain('quelle que soit leur date');
		expect(gels[1].textContent).toContain('la période du 01.04.2025 au 30.06.2025');
		expect(gels[2].textContent).toContain('les taux de TVA');
		expect(screen.getByTestId('vat-returns-file-allowed').textContent).toContain('le journal, le libellé, les comptes analytiques et le lettrage');
		expect(t).toContain('un administrateur peut rouvrir le décompte');
	});

	it('envoi sans accusé, avec la version', async () => {
		m.fileVatReturn.mockResolvedValue(reponse());
		rendre();
		await confirmer();
		expect(m.fileVatReturn).toHaveBeenCalledWith(7, 4, false);
	});

	it('pendant l’envoi, Annuler est inactif et Échap ne ferme pas ; la réponse mène à l’étape suivante (revue P1, M1)', async () => {
		let fin!: (r: VatReturnFiled) => void;
		m.fileVatReturn.mockReturnValue(new Promise<VatReturnFiled>((r) => (fin = r)));
		rendre();
		await confirmer();
		const annuler = screen.getByTestId('vat-returns-file-cancel') as HTMLButtonElement;
		expect(annuler.disabled).toBe(true);
		await fireEvent.click(annuler);
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		expect(onCancel).not.toHaveBeenCalled();
		fin(reponse({ booksLock: { current: null, proposedThrough: '2025-06-30', canAdvance: true } }));
		expect(await screen.findByTestId('vat-returns-lock-proposal')).toBeTruthy();
		expect(onCancel).not.toHaveBeenCalled();
	});

	it('Annuler ferme sans rien envoyer', async () => {
		rendre();
		await fireEvent.click(screen.getByTestId('vat-returns-file-cancel'));
		expect(onCancel).toHaveBeenCalled();
		expect(m.fileVatReturn).not.toHaveBeenCalled();
	});

	it('200 sans verrou, sans accusé ni notice : fermeture sur le succès', async () => {
		m.fileVatReturn.mockResolvedValue(reponse());
		rendre();
		await confirmer();
		await waitFor(() => expect(onFiled).toHaveBeenCalledTimes(1));
	});

	it.each([
		[409, 'OPTIMISTIC_LOCK_CONFLICT'],
		[409, 'VAT_RETURN_ALREADY_FILED'],
		[404, 'VAT_RETURN_NOT_FOUND'],
	])('%i %s : dialogue fermé sur le message du serveur', async (status, code) => {
		m.fileVatReturn.mockRejectedValue(erreur(status, code));
		rendre();
		await confirmer();
		await waitFor(() => expect(onConflict).toHaveBeenCalledWith(`refus ${code}`));
	});

	it('autre erreur : reste dans le dialogue', async () => {
		m.fileVatReturn.mockRejectedValue(erreur(500, 'INTERNAL_ERROR'));
		rendre();
		await confirmer();
		expect((await screen.findByTestId('vat-returns-file-error')).getAttribute('role')).toBe('alert');
		expect(onConflict).not.toHaveBeenCalled();
		expect(onFiled).not.toHaveBeenCalled();
	});
});

describe('Story 84-4b, revue P1 (L5) — brouillon périmé d’un rectificatif', () => {
	it('la phrase « les écarts » propre au rectificatif, non celle d’un décompte initial', async () => {
		m.fileVatReturn.mockRejectedValueOnce(erreur(409, 'VAT_RETURN_STALE', PERIME));
		render(VatReturnFileDialog, {
			vatReturn: decompte({ version: 4, kind: 'correction', revision: 2 }),
			onCancel,
			onFiled,
			onConflict,
		});
		await confirmer();
		const t = (await screen.findByTestId('vat-returns-stale-later')).textContent ?? '';
		expect(t).toContain('nouveau rectificatif');
		expect(t).not.toContain('période suivante');
	});

	it('intégration 84-5 : une concordance annuelle périmée n’affiche aucune phrase « les écarts »', async () => {
		m.fileVatReturn.mockRejectedValueOnce(erreur(409, 'VAT_RETURN_STALE', PERIME));
		render(VatReturnFileDialog, {
			vatReturn: decompte({ version: 4, kind: 'annual', period: 0 }),
			onCancel,
			onFiled,
			onConflict,
		});
		await confirmer();
		await screen.findByTestId('vat-returns-stale-rectificatif-probable');
		expect(screen.queryByTestId('vat-returns-stale-later')).toBeNull();
	});
});

describe('étape 2 — brouillon périmé', () => {
	it('écarts listés ; bouton désactivé, actif après la case ; renvoi avec l’accusé', async () => {
		await jusquAuPerime();
		expect(screen.getByTestId('vat-returns-stale-figure').textContent).toMatch(/\b200\b/);
		expect(screen.getByTestId('vat-returns-stale-figure').textContent).toContain('brouillon 4’321.00, grand livre 4’521.00');
		expect(screen.getByTestId('vat-returns-stale-rate').textContent).toContain('8,1 %');
		expect(screen.getByTestId('vat-returns-stale-lines').textContent).toContain('1 ajoutée(s), 0 retirée(s), 2 modifiée(s)');
		expect(screen.getByTestId('vat-returns-stale-header-name')).toBeTruthy();
		expect(screen.queryByTestId('vat-returns-stale-header-uid')).toBeNull();
		expect(screen.getByTestId('vat-returns-stale-rectificatif-probable').getAttribute('role')).toBe('status');
		expect(screen.getByTestId('vat-returns-stale-later')).toBeTruthy();
		const bouton = screen.getByTestId('vat-returns-stale-submit') as HTMLButtonElement;
		expect(bouton.disabled).toBe(true);
		await fireEvent.click(screen.getByTestId('vat-returns-stale-ack'));
		expect(bouton.disabled).toBe(false);
		m.fileVatReturn.mockResolvedValue(reponse({ staleAcknowledged: true }));
		await fireEvent.click(bouton);
		expect(m.fileVatReturn.mock.calls[1]).toEqual([7, 4, true]);
	});

	it('`acknowledgeable: false`, réglage changé (C-0-20) : phrase du serveur, aucune case, aucun bouton, aucun renvoi', async () => {
		const phrase = 'Le réglage TVA de l’année a changé depuis le brouillon : rétablissez-le avant de déposer.';
		await jusquAuPerime({ settingsChanged: true, reason: { code: 'settings_changed' }, acknowledgeable: false }, phrase);
		expect(screen.getByTestId('vat-returns-stale-not-acknowledgeable').textContent).toBe(phrase);
		expect(screen.queryByTestId('vat-returns-stale-ack')).toBeNull();
		expect(screen.queryByTestId('vat-returns-stale-submit')).toBeNull();
		expect(screen.queryByTestId('vat-returns-stale-later')).toBeNull();
		expect(m.fileVatReturn).toHaveBeenCalledTimes(1);
	});

	it('`acknowledgeable: true` : case et bouton', async () => {
		await jusquAuPerime({ ...PERIME, acknowledgeable: true });
		expect(screen.getByTestId('vat-returns-stale-ack')).toBeTruthy();
		expect(screen.getByTestId('vat-returns-stale-submit')).toBeTruthy();
	});

	it('recalcul impossible (`reason`, listes absentes) : le motif à la place des écarts, l’accusé reste offert', async () => {
		await jusquAuPerime({ reason: { code: 'VAT_FORM_UNAVAILABLE', reason: 'not_registered' }, acknowledgeable: true });
		expect(screen.getByTestId('vat-returns-stale-reason').textContent).toContain('Période non couverte');
		expect(screen.queryByTestId('vat-returns-stale-figures')).toBeNull();
		expect(screen.getByTestId('vat-returns-stale-ack')).toBeTruthy();
	});

	it('recalcul refusé sans motif de 83-2b (`VAT_PERIOD_NOT_FOUND`) : phrase générique, jamais le code (revue P1, L1)', async () => {
		await jusquAuPerime({ reason: { code: 'VAT_PERIOD_NOT_FOUND' }, acknowledgeable: true });
		const t = screen.getByTestId('vat-returns-stale-reason').textContent ?? '';
		expect(t).toContain('n’a pas pu recalculer');
		expect(t).not.toContain('VAT_PERIOD_NOT_FOUND');
	});

	it('changement d’étape : le focus va au titre de l’étape (revue P1, L4)', async () => {
		await jusquAuPerime();
		await waitFor(() => expect(document.activeElement?.hasAttribute('data-step-title')).toBe(true));
		expect(document.activeElement?.textContent).toContain('Vos livres ont changé');
	});

	it('refus après l’accusé : message dans le dialogue, pas de nouvel envoi', async () => {
		await jusquAuPerime();
		await fireEvent.click(screen.getByTestId('vat-returns-stale-ack'));
		m.fileVatReturn.mockRejectedValueOnce(erreur(409, 'VAT_RETURN_STALE', { acknowledgeable: false }, 'refus du réglage'));
		await fireEvent.click(screen.getByTestId('vat-returns-stale-submit'));
		expect((await screen.findByTestId('vat-returns-file-error')).textContent).toContain('refus du réglage');
		expect(m.fileVatReturn).toHaveBeenCalledTimes(2);
		expect((screen.getByTestId('vat-returns-stale-ack') as HTMLInputElement).checked).toBe(true);
	});
});

describe('étape 3 — après le dépôt', () => {
	it('dépôt accusé sans verrou : l’avertissement reste lu, puis Fermer', async () => {
		m.fileVatReturn.mockResolvedValue(reponse({ staleAcknowledged: true }));
		rendre();
		await confirmer();
		expect((await screen.findByTestId('vat-returns-stale-rectificatif-probable')).textContent).toContain('rectificatif sera probablement nécessaire');
		expect(onFiled).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByTestId('vat-returns-file-close'));
		expect(onFiled).toHaveBeenCalledTimes(1);
	});

	it('dépôt accusé avec verrou : l’avertissement au-dessus de la proposition', async () => {
		m.fileVatReturn.mockResolvedValue(reponse({ staleAcknowledged: true, booksLock: { current: null, proposedThrough: '2025-06-30', canAdvance: true } }));
		rendre();
		await confirmer();
		const avis = await screen.findByTestId('vat-returns-stale-rectificatif-probable');
		const prop = screen.getByTestId('vat-returns-lock-proposal');
		expect(avis.compareDocumentPosition(prop) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
	});

	it('notices : chacune par la phrase générique, jamais le code ; un console.warn', async () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		// Story 84-5 (arbitrage A7) : `PERIOD_REOPENED` a désormais son libellé ; la sonde prend un code sans cas.
		m.fileVatReturn.mockResolvedValue(reponse({ notices: [{ code: 'W_Z', params: {} }, { code: 'X_Y', params: {} }] }));
		rendre();
		await confirmer();
		const n = await screen.findAllByTestId('vat-returns-file-notice');
		expect(n).toHaveLength(2);
		for (const x of n) {
			expect(x.textContent).toContain('point à vérifier');
			expect(x.textContent).not.toContain('W_Z');
			expect(x.getAttribute('role')).toBe('status');
		}
		expect(warn).toHaveBeenCalled();
		warn.mockRestore();
	});

	it('`noticeLabel` (84-5, revue P1 M1) : les notices de la réponse prennent la phrase donnée', async () => {
		m.fileVatReturn.mockResolvedValue(reponse({ notices: [{ code: 'PORTAL_IMPORT_UNCONFIRMED', params: {} }] }));
		render(VatReturnFileDialog, {
			vatReturn: decompte({ version: 4 }),
			onCancel,
			onFiled,
			onConflict,
			noticeLabel: (n: { code: string }) => `phrase propre ${n.code}`,
		});
		await confirmer();
		const n = await screen.findAllByTestId('vat-returns-file-notice');
		expect(n).toHaveLength(1);
		expect(n[0].textContent).toContain('phrase propre PORTAL_IMPORT_UNCONFIRMED');
		expect(n[0].textContent).not.toContain('point à vérifier');
	});

	it('`canAdvance` : étape du verrou ; Avancer → lockBooks(proposedThrough), succès', async () => {
		m.fileVatReturn.mockResolvedValue(reponse({ booksLock: { current: '2024-12-31', proposedThrough: '2025-06-30', canAdvance: true } }));
		m.lockBooks.mockResolvedValue({});
		rendre();
		await confirmer();
		const p = await screen.findByTestId('vat-returns-lock-proposal');
		expect(p.textContent).toContain('jusqu’au 30.06.2025');
		expect(screen.getByTestId('vat-returns-lock-current').textContent).toContain('31.12.2024');
		await fireEvent.click(screen.getByTestId('vat-returns-lock-advance'));
		expect(m.lockBooks).toHaveBeenCalledWith('2025-06-30');
		await waitFor(() => expect(onFiled).toHaveBeenCalledTimes(1));
		expect(m.toast.mock.calls[0][0]).toContain('30.06.2025');
	});

	it('Pas maintenant : rien d’écrit', async () => {
		m.fileVatReturn.mockResolvedValue(reponse({ booksLock: { current: null, proposedThrough: '2025-06-30', canAdvance: true } }));
		rendre();
		await confirmer();
		await fireEvent.click(await screen.findByTestId('vat-returns-lock-skip'));
		expect(m.lockBooks).not.toHaveBeenCalled();
		expect(onFiled).toHaveBeenCalledTimes(1);
	});

	it('refus de lockBooks : message dans le dialogue, Avancer reste disponible', async () => {
		m.fileVatReturn.mockResolvedValue(reponse({ booksLock: { current: null, proposedThrough: '2025-06-30', canAdvance: true } }));
		m.lockBooks.mockRejectedValue(erreur(400, 'BOOKS_LOCK_BOUND_NOT_PAST'));
		rendre();
		await confirmer();
		await fireEvent.click(await screen.findByTestId('vat-returns-lock-advance'));
		expect((await screen.findByTestId('vat-returns-lock-error')).textContent).toContain('refus BOOKS_LOCK_BOUND_NOT_PAST');
		expect((screen.getByTestId('vat-returns-lock-advance') as HTMLButtonElement).disabled).toBe(false);
		expect(onFiled).not.toHaveBeenCalled();
	});
});
