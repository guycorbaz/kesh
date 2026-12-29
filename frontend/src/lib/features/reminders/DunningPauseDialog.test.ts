// #1340 — le motif d'une suspension des rappels : un texte collé trop long n'est plus coupé en
// silence, l'écran le refuse sous le champ.
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, fireEvent, screen } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));

import DunningPauseDialog from './DunningPauseDialog.svelte';

afterEach(() => cleanup());

function ouvrir() {
	const onConfirm = vi.fn();
	render(DunningPauseDialog, {
		open: true,
		onOpenChange: vi.fn(),
		invoiceLabel: 'F-2026-001',
		onConfirm,
	});
	const champ = screen.getByTestId('dunning-pause-note') as HTMLTextAreaElement;
	const bouton = screen.getByTestId('dunning-pause-confirm') as HTMLButtonElement;
	return { champ, bouton, onConfirm };
}

describe('DunningPauseDialog — le motif trop long (#1340)', () => {
	it('501 caractères : le motif sous le champ, *Suspendre* inactif, la saisie reste', async () => {
		const { champ, bouton, onConfirm } = ouvrir();
		expect(champ.hasAttribute('maxlength')).toBe(false);
		await fireEvent.input(champ, { target: { value: 'a'.repeat(501) } });
		expect(screen.getByTestId('dunning-pause-note-too-long').textContent?.trim()).toBe(
			'Le motif est trop long (500 caractères maximum).',
		);
		expect(bouton.disabled).toBe(true);
		await fireEvent.click(bouton);
		expect(onConfirm).not.toHaveBeenCalled();
		expect(champ.value).toHaveLength(501);
	});

	it('témoin : 500 caractères avec un émoji, suivis de blancs, partent', async () => {
		const { champ, bouton, onConfirm } = ouvrir();
		const motif = 'a'.repeat(499) + '😀';
		await fireEvent.input(champ, { target: { value: `${motif}   ` } });
		expect(screen.queryByTestId('dunning-pause-note-too-long')).toBeNull();
		await fireEvent.click(bouton);
		expect(onConfirm).toHaveBeenCalledWith(motif);
	});
});
