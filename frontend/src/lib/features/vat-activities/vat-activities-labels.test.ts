/**
 * Story 86-2 (AC-12, C-2-15, C-2-16) — les tables de libellés des activités : codes exacts,
 * clés dans les quatre catalogues aux mêmes variables, repli au message du serveur d'un refus
 * inconnu, code brut d'un avertissement inconnu. Garde Vitest, sans garde Rust (C-2-16 : 86-1b
 * n'expose aucune liste close des codes de ces routes).
 */
import { describe, it, expect, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		args ? fallback.replace(/\{ \$(\w+) \}/g, (_m, a) => String(args[a] ?? '')) : fallback,
	i18nLocale: () => 'fr-CH',
}));

import {
	VAT_ACTIVITIES_REFUSAL_LABELS,
	VAT_ACTIVITIES_WARNING_LABELS,
	refusalText,
	vatActivityWarningText,
	warningText,
} from './vat-activities-labels';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;

function catalogue(locale: string): Map<string, string> {
	const texte = readFileSync(join(RACINE_FTL, locale, 'messages.ftl'), 'utf-8');
	const m = new Map<string, string>();
	for (const ligne of texte.split('\n')) {
		const r = /^([a-zA-Z][\w-]*)\s*=\s*(.*)$/.exec(ligne);
		if (r) m.set(r[1], r[2]);
	}
	return m;
}

const variables = (s: string) => [...s.matchAll(/\{ \$(\w+) \}/g)].map((m) => m[1]).sort();

describe('vat-activities-labels', () => {
	it('codes exacts des deux tables', () => {
		expect(Object.keys(VAT_ACTIVITIES_REFUSAL_LABELS).sort()).toEqual([
			'VAT_ACTIVITY_DUPLICATE',
			'VAT_ACTIVITY_IN_USE',
			'VAT_ACTIVITY_NOT_FOUND',
			'VAT_NET_RATE_TECHNICAL_MISMATCH',
		]);
		expect(Object.keys(VAT_ACTIVITIES_WARNING_LABELS)).toEqual([
			'VAT_NET_RATE_METHOD_MISMATCH',
			'VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD',
			'VAT_NET_RATE_LAPSED',
			'VAT_NET_RATE_CHANGED_AFTER_FILING',
		]);
		// Story 86-5a2 (AC-14) : un avertissement, jamais un refus.
		expect(VAT_ACTIVITIES_WARNING_LABELS.VAT_NET_RATE_CHANGED_AFTER_FILING[0]).toBe(
			'net-rate-changed-after-filing',
		);
		expect(Object.keys(VAT_ACTIVITIES_REFUSAL_LABELS)).not.toContain(
			'VAT_NET_RATE_CHANGED_AFTER_FILING',
		);
	});

	it('chaque clé dans les quatre catalogues, aux variables du repli', () => {
		const familles: [string, Record<string, [string, string]>][] = [
			['vat-activities-refusal-', VAT_ACTIVITIES_REFUSAL_LABELS],
			['vat-activities-warning-', VAT_ACTIVITIES_WARNING_LABELS],
		];
		for (const locale of LOCALES) {
			const cat = catalogue(locale);
			for (const [prefixe, table] of familles) {
				for (const [suf, repli] of Object.values(table)) {
					const cle = `${prefixe}${suf}`;
					const texte = cat.get(cle);
					expect(texte, `${cle} (${locale})`).toBeDefined();
					expect(variables(texte as string), `${cle} (${locale})`).toEqual(variables(repli));
				}
			}
		}
	});

	it('refus : libellé traduit du code ; taux attendu écrit selon la locale', () => {
		expect(refusalText({ code: 'VAT_ACTIVITY_DUPLICATE', status: 409, message: 'serveur' })).toBe(
			'Ce numéro d’activité est déjà pris.',
		);
		expect(
			refusalText({
				code: 'VAT_NET_RATE_TECHNICAL_MISMATCH',
				status: 400,
				message: 'serveur',
				details: { activityNumber: 'T0001', expectedRate: '3.00', rate: '7.80' },
			}),
		).toBe('Le code technique de cette activité impose le taux de la norme, 3 %.');
	});

	it('refus inconnu de la table : le message du serveur', () => {
		expect(refusalText({ code: 'VAT_UNKNOWN_FOR_TEST', status: 400, message: 'Message du serveur.' })).toBe(
			'Message du serveur.',
		);
		expect(refusalText({ code: 'VAT_ACTIVITY_INVALID', status: 400, message: 'Numéro invalide.' })).toBe(
			'Numéro invalide.',
		);
	});

	it('avertissement de méthode : texte lu des params, méthodes libellées', () => {
		const texte = warningText({
			code: 'VAT_NET_RATE_METHOD_MISMATCH',
			params: { year: 2026, method: 'net_tax_rate', yearMethod: 'effective' },
		});
		expect(texte).toContain('Année 2026');
		expect(texte).not.toContain('net_tax_rate');
		expect(texte).not.toContain('{ $');
	});

	it('avertissement inconnu : son code', () => {
		expect(warningText({ code: 'VAT_UNKNOWN_WARNING_FOR_TEST', params: {} })).toBe(
			'VAT_UNKNOWN_WARNING_FOR_TEST',
		);
	});
});

// Story 86-3 (AC-12) — les deux avertissements annuels des parts.
describe('vatActivityWarningText', () => {
	const ACT = { activityNumber: '12345', label: 'Conseil' };
	const REPONSE = { thresholdPct: '10.00', periodsBeforeLapse: 3 };
	const DEPASSEMENT = {
		code: 'VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD',
		activityId: 7,
		firstYear: 2023,
		lastYear: 2025,
		rateRequiredFrom: 2026,
	};
	const CADUCITE = { code: 'VAT_NET_RATE_LAPSED', activityId: 7, firstYear: 2023, lastYear: 2025, lapsedFrom: 2026 };

	it('dépassement régulier : activité, seuil « 10 % », trois années, « dès le 1.1.2026 »', () => {
		expect(vatActivityWarningText(DEPASSEMENT, ACT, REPONSE, 'fr-CH')).toBe(
			'L’activité 12345 Conseil a dépassé 10 % de votre chiffre d’affaires pendant 3 années civiles de suite (2023 à 2025) sans taux propre : vous devez demander ce taux dans votre décompte dès le 1.1.2026 (art. 86 al. 1 OTVA ; Info TVA 12, ch. 15.4).'
		);
	});

	it('caducité : « à annoncer à l’AFC », années en chaîne jamais groupées', () => {
		const t = vatActivityWarningText(CADUCITE, ACT, REPONSE, 'fr-CH');
		expect(t).toContain('n’a pas dépassé 10 % de votre chiffre d’affaires');
		expect(t).toContain('(2023 à 2025)');
		expect(t).toContain('dès le 1.1.2026');
		expect(t).toContain('Vous devez l’annoncer à l’AFC');
	});

	it('seuil lu de la réponse : « 10,5 % » en fr-CH, « 10.5 % » en it-CH, espace ordinaire', () => {
		const r = { thresholdPct: '10.50', periodsBeforeLapse: 3 };
		const fr = vatActivityWarningText(DEPASSEMENT, ACT, r, 'fr-CH');
		expect(fr).toContain('10,5 %');
		expect(fr).not.toContain(String.fromCharCode(0xa0));
		expect(vatActivityWarningText(DEPASSEMENT, ACT, r, 'it-CH')).toContain('10.5 %');
	});

	it('aucun texte, dans aucune locale, ne dit « avez le droit »', () => {
		for (const locale of LOCALES) {
			const cat = catalogue(locale);
			for (const [suf] of Object.values(VAT_ACTIVITIES_WARNING_LABELS)) {
				const texte = cat.get(`vat-activities-warning-${suf}`) ?? '';
				for (const interdit of ['avez le droit', 'haben das Recht', 'ha il diritto', 'have the right']) {
					expect(texte, `${suf} (${locale})`).not.toContain(interdit);
				}
			}
		}
	});

	it('code inconnu : son code', () => {
		expect(vatActivityWarningText({ ...DEPASSEMENT, code: 'X' }, ACT, REPONSE, 'fr-CH')).toBe('X');
	});
});
