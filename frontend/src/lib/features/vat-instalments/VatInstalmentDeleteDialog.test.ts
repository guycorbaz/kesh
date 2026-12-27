// Story 87-5b (T-3) — la confirmation de suppression : `DELETE` avec la `version`, `204` → relecture ;
// refus qui ferment le dialogue ; la variante d'abandon d'une saisie (C-5b-11).

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { acompte } from './vat-instalments.test-helper';

const m = vi.hoisted(() => ({ deleteVatInstalment: vi.fn() }));
vi.mock('./vat-instalments.api', () => ({ deleteVatInstalment: m.deleteVatInstalment }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k) => String(args[k] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import VatInstalmentDeleteDialog from './VatInstalmentDeleteDialog.svelte';

const onCancel = vi.fn();
const onDeleted = vi.fn();
const onReload = vi.fn();
const onConfirm = vi.fn();

beforeEach(() => {
	for (const f of [m.deleteVatInstalment, onCancel, onDeleted, onReload, onConfirm]) f.mockReset();
});

function supprimer() {
	return render(VatInstalmentDeleteDialog, { mode: 'delete', instalment: acompte({ id: 7, version: 4, sequence: 2 }), onCancel, onDeleted, onReload });
}

describe('supprimer', () => {
	it('corps { version } : DELETE(id, version), 204 → onDeleted', async () => {
		m.deleteVatInstalment.mockResolvedValue(undefined);
		supprimer();
		// Revue de code P1 (L-3, ME5) : le titre est la question.
		expect(screen.getByText('Supprimer l’acompte n° 2 de 2027 ?')).toBeTruthy();
		await fireEvent.click(screen.getByTestId('vat-instalment-dialog-confirm'));
		await waitFor(() => expect(onDeleted).toHaveBeenCalled());
		expect(m.deleteVatInstalment).toHaveBeenCalledWith(7, 4);
	});

	it('pendant l’envoi, ni Annuler, ni Échap, ni la croix ne ferment la fenêtre', async () => {
		let finir!: () => void;
		m.deleteVatInstalment.mockReturnValue(new Promise<void>((r) => (finir = r)));
		supprimer();
		await fireEvent.click(screen.getByTestId('vat-instalment-dialog-confirm'));
		const annuler = screen.getByTestId('vat-instalment-dialog-cancel') as HTMLButtonElement;
		await waitFor(() => expect(annuler.disabled).toBe(true));
		expect(screen.queryByRole('button', { name: /close|fermer/i })).toBeNull();
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' });
		expect(onCancel).not.toHaveBeenCalled();
		finir();
		await waitFor(() => expect(onDeleted).toHaveBeenCalled());
	});

	it('hors envoi, Annuler ferme la fenêtre', async () => {
		supprimer();
		await fireEvent.click(screen.getByTestId('vat-instalment-dialog-cancel'));
		expect(onCancel).toHaveBeenCalled();
	});

	it('409 VAT_INSTALMENT_PAID : le dialogue se ferme sur le message servi (relecture)', async () => {
		m.deleteVatInstalment.mockRejectedValue({ status: 409, code: 'VAT_INSTALMENT_PAID', message: 'Payé (servi).' });
		supprimer();
		await fireEvent.click(screen.getByTestId('vat-instalment-dialog-confirm'));
		await waitFor(() => expect(onReload).toHaveBeenCalledWith('Payé (servi).'));
	});

	it('409 OPTIMISTIC_LOCK_CONFLICT : la phrase de conflit', async () => {
		m.deleteVatInstalment.mockRejectedValue({ status: 409, code: 'OPTIMISTIC_LOCK_CONFLICT', message: 'x' });
		supprimer();
		await fireEvent.click(screen.getByTestId('vat-instalment-dialog-confirm'));
		await waitFor(() => expect(onReload.mock.calls[0][0]).toContain('L’acompte a changé'));
	});

	it('autre erreur : reste dans le dialogue', async () => {
		m.deleteVatInstalment.mockRejectedValue({ status: 403, code: 'FORBIDDEN', message: 'Interdit (servi).' });
		supprimer();
		await fireEvent.click(screen.getByTestId('vat-instalment-dialog-confirm'));
		expect((await screen.findByTestId('vat-instalment-delete-error')).textContent).toBe('Interdit (servi).');
		expect(onReload).not.toHaveBeenCalled();
	});
});

describe('abandon', () => {
	it('aucun geste serveur ; confirmer → onConfirm', async () => {
		render(VatInstalmentDeleteDialog, { mode: 'abandon', onCancel, onConfirm });
		expect(screen.getByTestId('vat-instalment-abandon-dialog')).toBeTruthy();
		await fireEvent.click(screen.getByTestId('vat-instalment-dialog-confirm'));
		expect(onConfirm).toHaveBeenCalled();
		expect(m.deleteVatInstalment).not.toHaveBeenCalled();
	});
});
