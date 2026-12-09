// Story v0174-correctifs-3 (#889, AC-3.6, site 6) — le rappel manuel propose la date du
// poste, et l'y borne : à 00 h 30 le 5 novembre à Zurich, le 5 (non la veille, l'UTC).
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, fireEvent, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{\s*\$(\w+)\s*\}/g, (_, n) => String(args[n] ?? '')) : fallback,
}));

import ManualReminderDialog from './ManualReminderDialog.svelte';
import ManualReminderDialogHost from './ManualReminderDialogHost.test.svelte';
import { pinClock } from '$lib/shared/utils/pin-clock.test-helper';

afterEach(() => cleanup());

describe('ManualReminderDialog — date du jour locale (#889)', () => {
	pinClock();
	it('la date par défaut et son maximum sont le 5 novembre', () => {
		render(ManualReminderDialog, {
			open: true,
			onOpenChange: vi.fn(),
			invoiceLabel: 'F-2026-001',
			maxLevel: 3,
			defaultLevel: 1,
			onConfirm: vi.fn(),
		});
		const input = document.querySelector('input[type="date"]') as HTMLInputElement;
		expect(input.value).toBe('2026-11-05');
		expect(input.max).toBe('2026-11-05');
	});
});

// Story 67-1b (#401, AC 4, AC 5) — le champ « Frais de ce rappel » du rappel manuel.
describe('ManualReminderDialog — frais de ce rappel (67-1b)', () => {
	const FRAIS = { 1: '10.00', 2: '20.00' } as Record<number, string>;
	const REFUS =
		'Un rappel de niveau 2 a déjà été enregistré le 20.11.2026 : celui-ci ne peut pas être daté d’avant.';

	function ouvrir(over: Record<string, unknown> = {}) {
		const onConfirm = vi.fn();
		const r = render(ManualReminderDialog, {
			open: true,
			onOpenChange: vi.fn(),
			invoiceLabel: 'F-2026-001',
			maxLevel: 3,
			defaultLevel: 1,
			levelFees: FRAIS,
			onConfirm,
			...over,
		});
		const fee = () => r.getByTestId('manual-reminder-fee') as HTMLInputElement;
		const level = () => r.getByTestId('manual-reminder-level') as HTMLSelectElement;
		return { ...r, onConfirm, fee, level };
	}

	it('liste des niveaux reçue dialogue ouvert (null, puis la liste) : le champ se remplit aux frais du niveau (L-5 ; mutation : effet de remplissage retiré)', async () => {
		const r = render(ManualReminderDialogHost, {
			fees: FRAIS,
			refusal: REFUS,
			onConfirm: vi.fn(),
			feesLate: true,
		});
		expect(r.queryByTestId('manual-reminder-fee')).toBeNull();
		await fireEvent.click(r.getByTestId('host-reassign-fees'));
		await waitFor(() =>
			expect((r.getByTestId('manual-reminder-fee') as HTMLInputElement).value).toBe('10.00'),
		);
	});

	it('prérempli avec les frais du niveau proposé, envoyé explicitement même égal', async () => {
		const r = ouvrir();
		expect(r.fee().value).toBe('10.00');
		await fireEvent.click(r.getByTestId('manual-reminder-confirm'));
		expect(r.onConfirm).toHaveBeenCalledWith(1, expect.any(String), null, '10.00');
	});

	it.each(['0', '0.00', '7,5'])('« %s » est lu au niveau 1', async (ok) => {
		const r = ouvrir();
		await fireEvent.input(r.fee(), { target: { value: ok } });
		expect(r.queryByTestId('manual-reminder-fee-error')).toBeNull();
	});

	it.each(['12.505', '1e2', '10.01', '-5', "1'0"])('« %s » est refusé au niveau 1 (10.00)', async (ko) => {
		const r = ouvrir();
		await fireEvent.input(r.fee(), { target: { value: ko } });
		expect(r.getByTestId('manual-reminder-fee-error')).toBeTruthy();
		expect((r.getByTestId('manual-reminder-confirm') as HTMLButtonElement).disabled).toBe(true);
	});

	it('« 12.5 » au niveau 2 (20.00) : lu et envoyé tel quel', async () => {
		const r = ouvrir();
		await fireEvent.change(r.level(), { target: { value: '2' } });
		await fireEvent.input(r.fee(), { target: { value: '12.5' } });
		expect(r.queryByTestId('manual-reminder-fee-error')).toBeNull();
		await fireEvent.click(r.getByTestId('manual-reminder-confirm'));
		expect(r.onConfirm).toHaveBeenCalledWith(2, expect.any(String), null, '12.5');
	});

	it('frais retouchés, niveau changé : les frais du nouveau niveau (mutation : remise retirée du changement de niveau)', async () => {
		const r = ouvrir();
		await fireEvent.input(r.fee(), { target: { value: '3.00' } });
		await fireEvent.change(r.level(), { target: { value: '2' } });
		await waitFor(() => expect(r.fee().value).toBe('20.00'));
	});

	function hote() {
		const onConfirm = vi.fn();
		const r = render(ManualReminderDialogHost, {
			fees: FRAIS,
			refusal: REFUS,
			onConfirm,
		});
		const fee = () => r.getByTestId('manual-reminder-fee') as HTMLInputElement;
		const level = () => r.getByTestId('manual-reminder-level') as HTMLSelectElement;
		return { ...r, onConfirm, fee, level };
	}

	it('frais retouchés, fermé puis rouvert au même niveau : les frais du niveau (mutation : remise retirée de l’ouverture)', async () => {
		const r = hote();
		await fireEvent.input(r.fee(), { target: { value: '3.00' } });
		await fireEvent.click(r.getByTestId('host-toggle-open'));
		await fireEvent.click(r.getByTestId('host-toggle-open'));
		await waitFor(() => expect(r.fee().value).toBe('10.00'));
	});

	it('la même liste réassignée, dialogue ouvert : la saisie reste (mutation : lecture suivie de la liste)', async () => {
		const r = hote();
		await fireEvent.input(r.fee(), { target: { value: '3.00' } });
		const note = document.querySelector('textarea') as HTMLTextAreaElement;
		await fireEvent.input(note, { target: { value: 'recommandé' } });
		await fireEvent.click(r.getByTestId('host-reassign-fees'));
		expect(r.fee().value).toBe('3.00');
		expect(note.value).toBe('recommandé');
	});

	it('liste illisible ou niveau absent : pas de champ, `feeAmount` non envoyé', async () => {
		const r = ouvrir({ levelFees: null });
		expect(r.queryByTestId('manual-reminder-fee')).toBeNull();
		await fireEvent.click(r.getByTestId('manual-reminder-confirm'));
		expect(r.onConfirm).toHaveBeenCalledWith(1, expect.any(String), null, undefined);
		cleanup();
		const s = ouvrir({ defaultLevel: 3 });
		expect(s.queryByTestId('manual-reminder-fee')).toBeNull();
	});

	it('refus REMINDER_SENT_BEFORE_LAST : le message affiché, niveau, note et frais intacts (AC 5)', async () => {
		const r = hote();
		await fireEvent.change(r.level(), { target: { value: '2' } });
		await fireEvent.input(r.fee(), { target: { value: '5.00' } });
		const note = document.querySelector('textarea') as HTMLTextAreaElement;
		await fireEvent.input(note, { target: { value: 'recommandé' } });
		await fireEvent.click(r.getByTestId('host-refuse'));
		expect(r.getByText(REFUS)).toBeTruthy();
		expect(r.level().value).toBe('2');
		expect(r.fee().value).toBe('5.00');
		expect(note.value).toBe('recommandé');
	});
});
