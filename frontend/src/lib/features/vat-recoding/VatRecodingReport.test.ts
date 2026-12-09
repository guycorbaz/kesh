/**
 * Story 82-3c (AC-6, AC-1 bis) — le compte rendu, générique : d'autres libellés (ceux de
 * l'appariement, 82-4b) passent en paramètres ; le rejeu n'apparaît que pour un refus
 * d'accusé et un appelant qui l'offre.
 */
import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import VatRecodingReport from './VatRecodingReport.svelte';
import { construireRapport, cumulerRapports, envoyerLots } from './vat-recoding-envoi';

const AUTRES = {
	reussies: (n: number) => `Écritures appariées : ${n}`,
	refusees: (n: number) => `rejetées : ${n}`,
	paireUnCote: (x: string) => `Paire ${x} incomplète.`,
	ligne: (n: string, motif: string) => `Paire n° ${n} — ${motif}`,
	rejeu: () => 'Accuser et rejouer',
};

describe('VatRecodingReport', () => {
	it('d’autres libellés, sans seconde copie du composant', () => {
		const rapport = construireRapport(
			{
				accepted: [{ entryId: 1, version: 2, lines: [] }],
				failed: [{ entryId: 2, errorCode: 'OPTIMISTIC_LOCK_CONFLICT', details: null }],
				erreurGlobale: null,
				reponsePerdue: false,
				lotsNonEnvoyes: false,
			},
			(id) => ({ numero: id + 10, date: '2024-01-01', partenaire: id === 1 ? { id: 9, numero: 19 } : null }),
		);
		render(VatRecodingReport, { rapport, libelles: AUTRES });
		expect(screen.getByTestId('vat-recoding-report-summary').textContent).toBe('Écritures appariées : 1 · rejetées : 1');
		const refus = screen.getByTestId('vat-recoding-report-refused-2').textContent ?? '';
		expect(refus).toContain('Paire n° 12 — ');
		expect(refus).toContain('a changé depuis l’affichage');
		expect(refus).not.toContain('Écriture n°');
		expect(screen.getByTestId('vat-recoding-report-pair-1').textContent).toBe('Paire 19 incomplète.');
		expect(screen.queryByTestId('vat-recoding-report-replay')).toBeNull();
	});

	it('rejeu : offert pour un refus d’accusé quand l’appelant le fournit', async () => {
		const rapport = construireRapport(
			{
				accepted: [],
				failed: [{ entryId: 3, errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD', details: { entryCount: 1, fiscalYears: [], lockedThrough: null } }],
				erreurGlobale: null,
				reponsePerdue: false,
				lotsNonEnvoyes: false,
			},
			() => null,
		);
		const onRejouer = vi.fn();
		render(VatRecodingReport, { rapport, libelles: AUTRES, onRejouer });
		expect(screen.getByTestId('vat-recoding-report-replay').textContent?.trim()).toBe('Accuser et rejouer');
		await fireEvent.click(screen.getByTestId('vat-recoding-report-replay'));
		expect(onRejouer).toHaveBeenCalledTimes(1);
	});
});

describe('cumulerRapports (rejeu)', () => {
	const sans = { erreurGlobale: null, reponsePerdue: false, lotsNonEnvoyes: false };
	const info = (id: number) => ({
		numero: id + 100,
		date: '2024-01-01',
		partenaire: id === 1 ? { id: 2, numero: 102 } : id === 2 ? { id: 1, numero: 101 } : null,
	});

	it('les écritures du premier envoi restent comptées ; les refus rejoués sont remplacés ; la paire complétée n’est plus signalée', () => {
		const premier = construireRapport(
			{
				accepted: [
					{ entryId: 1, version: 2, lines: [] },
					{ entryId: 3, version: 2, lines: [] },
				],
				failed: [
					{ entryId: 2, errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD', details: { entryCount: 1, fiscalYears: [], lockedThrough: null } },
					{ entryId: 4, errorCode: 'OPTIMISTIC_LOCK_CONFLICT', details: null },
				],
				...sans,
			},
			info,
		);
		expect(premier.pairesUnCote.map((p) => p.entryId)).toEqual([1]);
		const rejeu = construireRapport({ accepted: [{ entryId: 2, version: 3, lines: [] }], failed: [], ...sans }, info);
		const cumul = cumulerRapports(premier, rejeu, new Set([2]));
		expect(cumul.recodees).toBe(3);
		expect(cumul.refusees.map((r) => r.entryId)).toEqual([4]);
		expect(cumul.pairesUnCote).toEqual([]);
	});

	it('les erreurs du rejeu sont tenues à part de celles de l’envoi initial, qui ne s’effacent pas', () => {
		const premier = construireRapport({ accepted: [{ entryId: 3, version: 2, lines: [] }], failed: [], ...sans }, info);
		const rejeu = construireRapport({ accepted: [], failed: [], ...sans, reponsePerdue: true }, info);
		expect(cumulerRapports(premier, rejeu, new Set())).toMatchObject({
			recodees: 1,
			reponsePerdue: false,
			erreurGlobale: null,
			erreursRejeu: { reponsePerdue: true, erreurGlobale: null, lotsNonEnvoyes: false },
		});
		// Envoi initial : refus rejouable au lot 1, erreur globale au lot 2, lot 3 non envoyé ; rejeu réussi.
		const initial = construireRapport(
			{
				accepted: [],
				failed: [{ entryId: 2, errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD', details: { entryCount: 1, fiscalYears: [], lockedThrough: null } }],
				erreurGlobale: 'Erreur interne.',
				reponsePerdue: false,
				lotsNonEnvoyes: true,
			},
			info,
		);
		const reussi = construireRapport({ accepted: [{ entryId: 2, version: 3, lines: [] }], failed: [], ...sans }, info);
		expect(cumulerRapports(initial, reussi, new Set([2]))).toMatchObject({
			recodees: 1,
			erreurGlobale: 'Erreur interne.',
			lotsNonEnvoyes: true,
			reponsePerdue: false,
			erreursRejeu: null,
		});
	});

	it('trois envois : l’erreur d’un rejeu repris par le suivant s’efface, celle de l’envoi initial reste (revue de code P4)', () => {
		const accuse = { entryCount: 1, fiscalYears: [], lockedThrough: null };
		const refus = [{ entryId: 2, errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD', details: accuse }];
		const perdu = construireRapport({ accepted: [], failed: [], ...sans, reponsePerdue: true }, info);
		const reussi = construireRapport({ accepted: [{ entryId: 2, version: 3, lines: [] }], failed: [], ...sans }, info);
		// Envoi 1 : refus rejouable au lot 1, erreur globale au lot 2, lot 3 non envoyé.
		const initial = construireRapport(
			{ accepted: [], failed: refus, erreurGlobale: 'Erreur interne.', reponsePerdue: false, lotsNonEnvoyes: true },
			info,
		);
		// Rejeu 2 : réponse perdue, rien de traité ; le refus reste rejouable.
		const apres2 = cumulerRapports(initial, perdu, new Set([2]));
		expect(apres2.erreursRejeu).toEqual({ erreurGlobale: null, reponsePerdue: true, lotsNonEnvoyes: false });
		expect(apres2.refusees.map((r) => [r.entryId, r.rejouable])).toEqual([[2, true]]);
		// Rejeu 3 : réussi. Seule l'erreur de l'envoi initial subsiste.
		const apres3 = cumulerRapports(apres2, reussi, new Set([2]));
		expect(apres3).toMatchObject({
			recodees: 1,
			erreurGlobale: 'Erreur interne.',
			reponsePerdue: false,
			lotsNonEnvoyes: true,
			erreursRejeu: null,
		});
		expect(apres3.refusees).toEqual([]);
		// Même suite sans erreur initiale : le compte rendu final ne dit plus aucune erreur.
		const propre = construireRapport({ accepted: [], failed: refus, ...sans }, info);
		const fin = cumulerRapports(cumulerRapports(propre, perdu, new Set([2])), reussi, new Set([2]));
		expect(fin).toMatchObject({ erreurGlobale: null, reponsePerdue: false, lotsNonEnvoyes: false, erreursRejeu: null });
	});

	it('erreurs de l’envoi initial et du rejeu : les deux dites, chacune une fois, celle du rejeu annoncée comme telle', () => {
		const initial = construireRapport({ accepted: [], failed: [], ...sans, reponsePerdue: true, lotsNonEnvoyes: true }, info);
		const rejeu = construireRapport(
			{ accepted: [], failed: [], ...sans, erreurGlobale: 'Service indisponible.', lotsNonEnvoyes: true },
			info,
		);
		render(VatRecodingReport, { rapport: cumulerRapports(initial, rejeu, new Set()), libelles: AUTRES });
		const perdu = screen.getByTestId('vat-recoding-report-lost').textContent ?? '';
		expect(perdu).toContain('est inconnu');
		expect(perdu.match(/n’ont pas été envoyés/g)).toHaveLength(1);
		const duRejeu = screen.getByTestId('vat-recoding-report-replay-global-error').textContent ?? '';
		expect(duRejeu).toContain('Au nouvel essai :');
		expect(duRejeu).toContain('Service indisponible.');
		expect(duRejeu.match(/n’ont pas été envoyés/g)).toHaveLength(1);
		expect(duRejeu).not.toContain('est inconnu');
		expect(screen.queryByTestId('vat-recoding-report-global-error')).toBeNull();
	});

	it('rejeu en erreur globale ou perdu : les écritures rejouées non traitées gardent leur refus rejouable', () => {
		const accuse = { entryCount: 1, fiscalYears: [], lockedThrough: null };
		const premier = construireRapport(
			{
				accepted: [{ entryId: 3, version: 2, lines: [] }],
				failed: [
					{ entryId: 2, errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD', details: accuse },
					{ entryId: 5, errorCode: 'LINE_ATTRIBUTES_CLOSED_PERIOD', details: accuse },
				],
				...sans,
			},
			info,
		);
		// Le rejeu a traité 2 (premier lot), puis une erreur globale a arrêté le lot de 5.
		const rejeu = construireRapport(
			{ accepted: [{ entryId: 2, version: 3, lines: [] }], failed: [], ...sans, erreurGlobale: 'Erreur interne.' },
			info,
		);
		const cumul = cumulerRapports(premier, rejeu, new Set([2, 5]));
		expect(cumul.recodees).toBe(2);
		expect(cumul.refusees.map((r) => [r.entryId, r.rejouable])).toEqual([[5, true]]);
		expect(cumul.erreurGlobale).toBeNull();
		expect(cumul.erreursRejeu?.erreurGlobale).toBe('Erreur interne.');
		// Réponse perdue sans rien de traité : les deux refus restent.
		const perdu = construireRapport({ accepted: [], failed: [], ...sans, reponsePerdue: true }, info);
		expect(cumulerRapports(premier, perdu, new Set([2, 5])).refusees.map((r) => r.entryId)).toEqual([2, 5]);
	});
});

describe('envoyerLots', () => {
	it('les lots partent l’un après l’autre ; une réponse perdue arrête sans renvoi', async () => {
		const envoyer = vi
			.fn()
			.mockResolvedValueOnce({ accepted: [{ entryId: 1, version: 2, lines: [] }], failed: [] })
			.mockRejectedValueOnce({ code: 'NETWORK_ERROR', status: 0, message: '' });
		const lot = { entries: [], acknowledgeClosedPeriods: false };
		const r = await envoyerLots([lot, lot, lot], envoyer);
		expect(envoyer).toHaveBeenCalledTimes(2);
		expect(r).toMatchObject({ reponsePerdue: true, erreurGlobale: null, lotsNonEnvoyes: true });
		expect(r.accepted).toHaveLength(1);
	});
});
