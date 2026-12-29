/**
 * Story 86-4b (AC-4) — les avertissements des documents en TDFN : les deux codes de taux net par le
 * seul site de texte de la saisie (`vatWarningText`, `vatWarningSegments`), `line` recopié tel quel
 * (M7), le rôle passé (règle VO7) ; les deux raisons neuves de `VAT_DOCUMENT_NOT_CODED` (M5) ; les
 * raisons retirées (`net_tax_rate`, `flat_rate`) par leur jeton brut ; un code inconnu par son code.
 */
import { describe, it, expect, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
}));

import {
	NOT_CODED_REASON_LABELS,
	segmentsDAvertissement,
	texteDAvertissement,
	type DocumentWarning,
} from './invoice-warnings';

const CTX = { locale: 'fr-CH' };
const MANQUANT: DocumentWarning = { code: 'VAT_NET_RATE_MISSING', line: 1, group: 2, activityId: 4, year: 2027 };
const CONSEIL = (id: number) => (id === 4 ? { activityNumber: '12345', label: 'Conseil' } : undefined);

describe('taux net d’une activité (AC-4 (i))', () => {
	it('facture de trois lignes, `line = 1` : « Ligne 1 », tel quel (M7), avec et sans résolveur', () => {
		const sans = texteDAvertissement(MANQUANT, { ...CTX, peutAllerAuxActivites: false });
		expect(sans).toMatch(/^Ligne 1 : /);
		expect(sans).toContain('l’activité de ce code');
		expect(sans).toContain('2027');
		const avec = texteDAvertissement(MANQUANT, { ...CTX, peutAllerAuxActivites: false, parId: CONSEIL });
		expect(avec).toMatch(/^Ligne 1 : /);
		expect(avec).toContain('l’activité 12345 Conseil');
	});

	it('Administrateur : le chemin, ses trois noms liés, aucun « demandez »', () => {
		const segments = segmentsDAvertissement(MANQUANT, { ...CTX, peutAllerAuxActivites: true });
		expect(segments.filter((s) => s.href).map((s) => s.href)).toEqual([
			'/settings',
			'/settings/vat',
			'/settings/vat#vat-activities',
		]);
		expect(segments.map((s) => s.texte).join('')).not.toContain('demandez');
		// La notification : le chemin en texte.
		expect(texteDAvertissement(MANQUANT, { ...CTX, peutAllerAuxActivites: true })).toContain(
			'Paramètres → TVA → Activités',
		);
	});

	it('Comptable : « demandez à l’administrateur… », aucun lien de chemin', () => {
		const segments = segmentsDAvertissement(MANQUANT, { ...CTX, peutAllerAuxActivites: false });
		expect(segments.some((s) => s.href)).toBe(false);
		expect(segments.map((s) => s.texte).join('')).toContain('demandez à l’administrateur');
	});

	it('VAT_NET_RATE_METHOD_MISMATCH : la méthode du taux nommée, la ligne telle quelle', () => {
		const t = texteDAvertissement(
			{ code: 'VAT_NET_RATE_METHOD_MISMATCH', line: 3, activityId: 4, year: 2027, rateMethod: 'flat_rate' },
			{ ...CTX, parId: CONSEIL },
		);
		expect(t).toMatch(/^Ligne 3 : /);
		expect(t).toContain('Taux forfaitaire');
		expect(t).toContain('12345 Conseil');
	});

	it('champs lus dans `details` quand ils n’y sont pas à plat', () => {
		const t = texteDAvertissement(
			{ code: 'VAT_NET_RATE_MISSING', details: { line: 2, activityId: 4, year: 2027 } },
			{ ...CTX, parId: CONSEIL },
		);
		expect(t).toMatch(/^Ligne 2 : /);
	});

	it('solde sans `line` (serveur non aligné) : aucun « Ligne » vide, le code brut', () => {
		const t = texteDAvertissement({ code: 'VAT_NET_RATE_MISSING', activityId: 4, year: 2027 }, CTX);
		expect(t).not.toMatch(/Ligne\s*:/);
		expect(t).toContain('VAT_NET_RATE_MISSING');
	});
});

describe('raisons de VAT_DOCUMENT_NOT_CODED (AC-4 (ii))', () => {
	const raison = (reason: string, extra: Record<string, unknown> = {}) =>
		texteDAvertissement({ code: 'VAT_DOCUMENT_NOT_CODED', details: { reason, ...extra } }, CTX);

	it('sale_method_differs : la forme nommée par `details.saleForm` ; forme inconnue, la phrase sans elle (M5)', () => {
		expect(raison('sale_method_differs', { saleForm: 'separate_vat' })).toContain('à TVA séparée');
		expect(raison('sale_method_differs', { saleForm: 'tdfn' })).toContain('comptabilisée TVA comprise');
		const sans = raison('sale_method_differs');
		expect(sans).toContain('La vente d’origine n’a pas la forme de l’année de ce document');
		expect(sans).not.toContain('sale_method_differs');
	});

	it('expense_nature_account : la phrase du compte de charge (M5)', () => {
		const t = raison('expense_nature_account');
		expect(t).toContain('Le compte de nature est un compte de charge');
		expect(t).not.toContain('expense_nature_account');
	});

	it('net_tax_rate et flat_rate retirées : jeton brut (rien ne se perd)', () => {
		expect('net_tax_rate' in NOT_CODED_REASON_LABELS).toBe(false);
		expect('flat_rate' in NOT_CODED_REASON_LABELS).toBe(false);
		expect(raison('net_tax_rate')).toContain('net_tax_rate');
		expect(raison('flat_rate')).toContain('flat_rate');
	});

	it('raisons de l’Epic 85 inchangées ; code inconnu par son code', () => {
		expect(raison('received')).toContain('contre-prestations reçues');
		expect(raison('origin_not_coded')).toContain('La facture d’origine n’est pas codée');
		expect(texteDAvertissement({ code: 'VAT_XYZ_UNKNOWN', details: { a: 1 } }, CTX)).toContain('VAT_XYZ_UNKNOWN');
	});
});
