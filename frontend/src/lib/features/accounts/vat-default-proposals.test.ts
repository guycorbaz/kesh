// Story 82-3a (AC-7) — les fonctions pures de la page « Codes TVA par défaut » : choix de départ,
// correction, « laisser vide », filtre, corps envoyés et découpage par 500.
import { describe, it, expect } from 'vitest';
import type { VatDefaultProposalAccount } from './accounts.types';
import {
	MAX_VAT_DEFAULTS_PER_REQUEST,
	basculerAppliquer,
	choisirCode,
	choixInitiaux,
	lignesVisibles,
	lotsAEnvoyer,
	nombreAAppliquer,
	totalExclus,
} from './vat-default-proposals';

function ligne(accountId: number, vatCodeId: number | null, version = 1): VatDefaultProposalAccount {
	return {
		accountId,
		number: String(1000 + accountId),
		name: `Compte ${accountId}`,
		accountType: 'Revenue',
		version,
		proposal:
			vatCodeId === null
				? { rule: 'none', source: 'plan', vatCodeId: null, reason: 'PLAN' }
				: { rule: 'sale', source: 'type', vatCodeId },
	};
}

describe('vat-default-proposals', () => {
	it('le départ : le code proposé, coché ; sans proposition, décoché', () => {
		expect(choixInitiaux([ligne(1, 7), ligne(2, null)])).toEqual({
			1: { code: 7, appliquer: true },
			2: { code: null, appliquer: false },
		});
	});

	it('accepter : le corps porte le code proposé et la version lue', () => {
		const lignes = [ligne(1, 7, 3)];
		expect(lotsAEnvoyer(lignes, choixInitiaux(lignes))).toEqual([
			{ accounts: [{ accountId: 1, version: 3, vatCodeId: 7 }] },
		]);
	});

	it('corriger : le code choisi part ; laisser vide (« Aucune » ou décocher) : absent du corps', () => {
		const lignes = [ligne(1, 7), ligne(2, 7), ligne(3, 7)];
		let choix = choixInitiaux(lignes);
		choix = choisirCode(choix, 1, 12);
		choix = choisirCode(choix, 2, null);
		choix = basculerAppliquer(choix, 3, false);
		expect(lotsAEnvoyer(lignes, choix)).toEqual([{ accounts: [{ accountId: 1, version: 1, vatCodeId: 12 }] }]);
		expect(nombreAAppliquer(lignes, choix)).toBe(1);
	});

	it('choisir un code sur une ligne sans proposition la coche ; une ligne sans code ne se coche pas', () => {
		const lignes = [ligne(2, null)];
		let choix = basculerAppliquer(choixInitiaux(lignes), 2, true);
		expect(choix[2].appliquer).toBe(false);
		choix = choisirCode(choix, 2, 5);
		expect(choix[2]).toEqual({ code: 5, appliquer: true });
	});

	it('rien de coché : aucun lot', () => {
		expect(lotsAEnvoyer([ligne(1, null)], choixInitiaux([ligne(1, null)]))).toEqual([]);
	});

	it('découpe par lots de 500, séquentiels, dans l’ordre', () => {
		expect(MAX_VAT_DEFAULTS_PER_REQUEST).toBe(500);
		const lignes = Array.from({ length: 1001 }, (_, i) => ligne(i + 1, 7));
		const lots = lotsAEnvoyer(lignes, choixInitiaux(lignes));
		expect(lots.map((l) => l.accounts.length)).toEqual([500, 500, 1]);
		expect(lots[1].accounts[0].accountId).toBe(501);
	});

	it('le filtre : sans proposition masqués par défaut, affichés sur demande', () => {
		const lignes = [ligne(1, 7), ligne(2, null)];
		expect(lignesVisibles(lignes, false).map((l) => l.accountId)).toEqual([1]);
		expect(lignesVisibles(lignes, true).map((l) => l.accountId)).toEqual([1, 2]);
	});

	it('le filtre refermé garde la ligne sans proposition à laquelle un code est choisi, et l’envoie', () => {
		const lignes = [ligne(1, 7), ligne(2, null), ligne(3, null)];
		const choix = choisirCode(choixInitiaux(lignes), 2, 12);
		const visibles = lignesVisibles(lignes, false, choix);
		expect(visibles.map((l) => l.accountId)).toEqual([1, 2]);
		expect(nombreAAppliquer(visibles, choix)).toBe(2);
		// décochée, elle garde son code et reste affichée ; « Aucune » la rend au filtre
		const decochee = basculerAppliquer(choix, 2, false);
		expect(lignesVisibles(lignes, false, decochee).map((l) => l.accountId)).toEqual([1, 2]);
		expect(lignesVisibles(lignes, false, choisirCode(choix, 2, null)).map((l) => l.accountId)).toEqual([1]);
	});

	it('le total des exclus', () => {
		expect(totalExclus({ withDefault: 1, vatAccounts: 2, notPostable: 3, archived: 4 })).toBe(10);
	});
});
