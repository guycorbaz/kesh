/**
 * Story 67-1b (#401, D31, D34) — la vue des frais de rappel non encaissés de la fiche.
 * Cas écrits à la main ; chaque test nomme la MUTATION qu'il attrape.
 */
import { describe, it, expect } from 'vitest';
import type { ReminderResponse } from '$lib/features/reminders/reminders.types';
import { reminderFeeLevels, unpaidReminderFeesView } from './unpaid-reminder-fees';

function rappel(
	id: number,
	levelNumber: number,
	feeAmount: string,
	sentAt: string,
	cancelledAt: string | null = null,
): ReminderResponse {
	return {
		id,
		levelNumber,
		feeAmount,
		sentAt,
		channel: 'manual',
		sentTo: null,
		subject: '',
		body: '',
		note: null,
		cancelledAt,
	};
}

describe('reminderFeeLevels — le rappel qui fait foi', () => {
	it('deux rappels du même niveau : le plus grand `id`, même daté plus tôt (mutation : `reminders[0]`)', () => {
		// Trié `sentAt` décroissant comme le serveur : l'antidaté (id 9) vient en second.
		const levels = reminderFeeLevels([
			rappel(4, 1, '20.00', '2026-11-10T10:00:00'),
			rappel(9, 1, '5.00', '2026-11-01T12:00:00'),
		]);
		expect(levels).toHaveLength(1);
		expect(levels[0].feeAmount.toFixed(2)).toBe('5.00');
		expect(levels[0].sentAt).toBe('2026-11-01T12:00:00');
	});

	it('un rappel annulé de plus grand `id` est ignoré', () => {
		const levels = reminderFeeLevels([
			rappel(12, 1, '5.00', '2026-11-12T10:00:00', '2026-11-13T10:00:00'),
			rappel(4, 1, '20.00', '2026-11-10T10:00:00'),
		]);
		expect(levels[0].feeAmount.toFixed(2)).toBe('20.00');
	});

	it('les niveaux s’énumèrent par numéro croissant', () => {
		const levels = reminderFeeLevels([
			rappel(2, 2, '20.00', '2026-11-02T10:00:00'),
			rappel(1, 1, '10.00', '2026-10-01T10:00:00'),
		]);
		expect(levels.map((l) => l.levelNumber)).toEqual([1, 2]);
	});
});

describe('unpaidReminderFeesView — D31, D34', () => {
	const historique = [
		rappel(2, 2, '20.00', '2026-11-02T10:00:00'),
		rappel(1, 1, '10.00', '2026-10-01T10:00:00'),
	];

	it('total réclamé = reste dû au centime + frais (100.05 + 20.00 → 120.05)', () => {
		const v = unpaidReminderFeesView(
			{ amountDue: '100.0500', unpaidReminderFees: '20.00' },
			null,
		);
		expect(v?.totalClaimed?.toFixed(2)).toBe('120.05');
	});

	it('deux niveaux, X = 30.00 : le détail entier, aucune part encaissée', () => {
		const v = unpaidReminderFeesView({ amountDue: '100.00', unpaidReminderFees: '30.00' }, historique);
		expect(v?.levels?.map((l) => l.feeAmount.toFixed(2))).toEqual(['10.00', '20.00']);
		expect(v?.collected).toBeNull();
	});

	it('X = 20.00 : déjà encaissé 10.00 (mutation : détail limité au dernier rappel)', () => {
		const v = unpaidReminderFeesView({ amountDue: '100.00', unpaidReminderFees: '20.00' }, historique);
		expect(v?.levels).toHaveLength(2);
		expect(v?.collected?.toFixed(2)).toBe('10.00');
	});

	it('somme des niveaux inférieure à X (historique périmé) : aucun détail, aucune part (mutation : garde retirée)', () => {
		const v = unpaidReminderFeesView(
			{ amountDue: '100.00', unpaidReminderFees: '30.00' },
			[rappel(1, 1, '10.00', '2026-10-01T10:00:00')],
		);
		expect(v?.levels).toBeNull();
		expect(v?.collected).toBeNull();
		expect(v?.amount.toFixed(2)).toBe('30.00');
	});

	it('facture soldée (reste dû 0.00) : réclamés, non payés, sans total (D34 ; mutation : condition sur le reste dû retirée)', () => {
		const v = unpaidReminderFeesView({ amountDue: '0.00', unpaidReminderFees: '20.00' }, historique);
		expect(v?.invoiceSettled).toBe(true);
		expect(v?.totalClaimed).toBeNull();
		expect(v?.collected?.toFixed(2)).toBe('10.00');
	});

	it('reste dû non calculé (`null`) : la ligne sans le total', () => {
		const v = unpaidReminderFeesView({ amountDue: null, unpaidReminderFees: '20.00' }, null);
		expect(v?.invoiceSettled).toBe(false);
		expect(v?.totalClaimed).toBeNull();
	});

	it('X à 0.00, absent ou `null` : rien', () => {
		expect(unpaidReminderFeesView({ amountDue: '100.00', unpaidReminderFees: '0.00' }, historique)).toBeNull();
		expect(unpaidReminderFeesView({ amountDue: '100.00' }, historique)).toBeNull();
		expect(unpaidReminderFeesView({ amountDue: '0.00', unpaidReminderFees: null }, historique)).toBeNull();
	});

	it('historique vide alors que X > 0 : le montant seul', () => {
		const v = unpaidReminderFeesView({ amountDue: '100.00', unpaidReminderFees: '20.00' }, []);
		expect(v?.levels).toBeNull();
	});
});
