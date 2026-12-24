// Story 84-4b (AC-2, AC-3, AC-11, C-4b-1) — le dialogue de réouverture : titre par le libellé de
// période, trois effets (quatre avec une concordance déposée), motif obligatoire contrôlé en
// scalaires Unicode du motif trimé (miroir du serveur), bouton désactivé, saisie remise à zéro à
// chaque ouverture et gardée tant que le dialogue reste ouvert (conflit), refus en `role="alert"`.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', async () => {
	const h = await import('./vat-returns.test-helper');
	return { i18nMsg: (k: string, f: string, a?: Record<string, unknown>) => h.traduireAvec({})(k, f, a), i18nLocale: () => 'fr-CH' };
});

import VatReturnReopenDialog from './VatReturnReopenDialog.svelte';

const onConfirm = vi.fn();
const onOpenChange = vi.fn();

function rendre(p: Record<string, unknown> = {}) {
	return render(VatReturnReopenDialog, {
		open: true,
		onOpenChange,
		periodLabel: 'Trimestre 2 de 2025',
		annualFiled: false,
		submitting: false,
		errorMsg: '',
		infoMsg: '',
		onConfirm,
		...p,
	});
}

const motif = () => screen.getByTestId('vat-return-reopen-motif') as HTMLTextAreaElement;
const confirmer = () => screen.getByTestId('vat-return-reopen-confirm') as HTMLButtonElement;

beforeEach(() => {
	onConfirm.mockReset();
	onOpenChange.mockReset();
});

describe('AC-2 — contenu', () => {
	it('titre par le libellé de période et les trois effets avant le motif', () => {
		rendre();
		expect(screen.getByText('Rouvrir le décompte Trimestre 2 de 2025')).toBeTruthy();
		const effets = screen.getByTestId('vat-return-reopen-effects').textContent ?? '';
		expect(effets).toContain('redeviennent modifiables');
		expect(effets).toContain('Les autres périodes déposées restent gelées');
		expect(effets).toContain('Une réouverture ne s’annule pas sans déposer.');
		// Intégration 84-5 : la concordance annuelle regèle aussi la période (C-0-16).
		expect(effets).toContain('ou de la concordance annuelle de l’année');
		expect(screen.queryByTestId('vat-return-reopen-effect-annual')).toBeNull();
	});

	it('concordance déposée : quatrième phrase, le bouton reste offert (C-0-12)', async () => {
		rendre({ annualFiled: true });
		expect(screen.getByTestId('vat-return-reopen-effect-annual').textContent).toContain('la période se rouvre quand même');
		await fireEvent.input(motif(), { target: { value: 'Erreur de taux' } });
		expect(confirmer().disabled).toBe(false);
	});
});

describe('AC-2 — contrôle du motif, miroir du serveur', () => {
	it('vide ou blanc : désactivé, message de la clé du serveur', async () => {
		rendre();
		expect(confirmer().disabled).toBe(true);
		await fireEvent.input(motif(), { target: { value: '   ' } });
		expect(confirmer().disabled).toBe(true);
		expect(screen.getByTestId('vat-return-reopen-motif-error').textContent).toContain('Le motif de la réouverture est obligatoire.');
	});

	it('501 scalaires : désactivé, message « trop long »', async () => {
		rendre();
		await fireEvent.input(motif(), { target: { value: 'a'.repeat(501) } });
		expect(confirmer().disabled).toBe(true);
		expect(screen.getByTestId('vat-return-reopen-motif-error').textContent).toContain('trop long');
	});

	it('500 caractères hors plan de base (émojis, 1000 unités UTF-16) : accepté — compte en scalaires', async () => {
		rendre();
		await fireEvent.input(motif(), { target: { value: '😀'.repeat(500) } });
		expect(confirmer().disabled).toBe(false);
	});

	it('500 scalaires après trim, entourés de blancs : accepté (le motif trimé compte)', async () => {
		rendre();
		await fireEvent.input(motif(), { target: { value: `  ${'b'.repeat(500)}  ` } });
		expect(confirmer().disabled).toBe(false);
	});

	it('valide : Rouvrir émet le motif trimé', async () => {
		rendre();
		await fireEvent.input(motif(), { target: { value: '  Écriture au mauvais taux  ' } });
		await fireEvent.click(confirmer());
		expect(onConfirm).toHaveBeenCalledWith('Écriture au mauvais taux');
	});
});

describe('AC-2, AC-11 — envoi, refus, saisie gardée', () => {
	it('pendant l’envoi : bouton désactivé, aucun bouton de fermeture', () => {
		rendre({ submitting: true });
		expect(confirmer().disabled).toBe(true);
		expect(screen.queryByTestId('vat-return-reopen-cancel')?.hasAttribute('disabled') ?? true).toBe(true);
	});

	it('refus du serveur en role="alert" ; phrase du conflit en role="status"', () => {
		rendre({ errorMsg: 'Ce décompte est déjà rouvert.', infoMsg: 'Le décompte a changé depuis l’ouverture de cette fenêtre ; il a été relu.' });
		const alerte = screen.getByTestId('vat-return-reopen-error');
		expect(alerte.getAttribute('role')).toBe('alert');
		expect(alerte.textContent).toContain('déjà rouvert');
		expect(screen.getByTestId('vat-return-reopen-info').getAttribute('role')).toBe('status');
	});

	it('le motif saisi survit à un refus tant que le dialogue reste ouvert, et se vide à la réouverture', async () => {
		const r = rendre();
		await fireEvent.input(motif(), { target: { value: 'Mon motif' } });
		await r.rerender({ errorMsg: 'conflit', infoMsg: 'relu' });
		expect(motif().value).toBe('Mon motif');
		await r.rerender({ open: false });
		await r.rerender({ open: true, errorMsg: '', infoMsg: '' });
		expect(motif().value).toBe('');
	});
});

describe('Revue P1 (L6) — accessibilité du dialogue', () => {
	it('une description du dialogue, et la raison du bouton désactivé dite avant toute saisie', () => {
		rendre();
		expect(screen.getByTestId('vat-return-reopen-description').textContent).toContain('décompte rectificatif');
		const id = confirmer().getAttribute('aria-describedby');
		expect(id).toBeTruthy();
		expect(document.getElementById(id!)?.textContent).toContain('Le motif de la réouverture est obligatoire.');
	});
});
