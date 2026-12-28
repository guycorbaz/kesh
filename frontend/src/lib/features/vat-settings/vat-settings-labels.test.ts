// Story tva1-3 (AC-16, C-3-30) — les libellés paramétrés des avertissements et des refus :
// suffixe de clé dérivé du code, rendu dans les quatre locales avec ses paramètres sans
// qu'aucun `{ $x }` ne survive (patron « aucun placeholder ne survit au rendu » de
// `i18n-entrees-a-variables.test.ts`, qui ne voit pas les sites à gabarit), refus traduit
// par son code, message du serveur sinon.

import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import * as libelles from './vat-settings-labels';
import {
	VAT_SETTINGS_REFUSAL_LABELS,
	VAT_SETTINGS_WARNING_LABELS,
	refusalText,
	vatNumberDisplay,
	warningText,
} from './vat-settings-labels';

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

/** Le suffixe attendu d'un code : `VAT_YEAR_FILED` → `year-filed`. */
function suffixe(code: string): string {
	return code
		.replace(/^VAT_/, '')
		.replace(/^SETTINGS_/, '')
		.toLowerCase()
		.replaceAll('_', '-');
}

/** Les paramètres d'un avertissement, rendus comme `warningText` les passe. */
function args(code: string): Record<string, string | number> {
	return code === 'REGISTRATION_YEARS_NOT_SET' ? { years: '2031, 2032' } : { year: 2031 };
}

describe('vat-settings-labels', () => {
	// Story 81-6 (AC-5, AC-7) : une seule famille de libellés de méthode, `vat-method-`, lue par
	// l'assistant partagé `vatMethodLabel` ; textes des réglages, au singulier, dans chaque langue.
	it('les méthodes passent à la famille partagée vat-method-', () => {
		expect('methodLabel' in libelles).toBe(false);
		const attendus: Record<string, string[]> = {
			'fr-CH': ['Méthode effective', 'Taux de la dette fiscale nette (TDFN)', 'Taux forfaitaire'],
			'de-CH': ['Effektive Methode', 'Saldosteuersatz (SSS)', 'Pauschalsteuersatz'],
			'it-CH': ['Metodo effettivo', 'Aliquota saldo (ASA)', 'Aliquota forfettaria'],
			'en-CH': ['Effective method', 'Net tax rate', 'Flat tax rate'],
		};
		for (const locale of LOCALES) {
			const cat = catalogue(locale);
			expect(
				['effective', 'net-tax-rate', 'flat-rate'].map((m) => cat.get(`vat-method-${m}`)),
				locale,
			).toEqual(attendus[locale]);
			const anciennes = [...cat.keys()].filter(
				(k) => k.startsWith('vat-settings-method-') || k.startsWith('vat-codes-method-'),
			);
			expect(anciennes, locale).toEqual([]);
		}
	});

	it('dix-neuf avertissements, cinq refus, suffixe dérivé du code', () => {
		expect(Object.keys(VAT_SETTINGS_WARNING_LABELS)).toHaveLength(19);
		expect(Object.keys(VAT_SETTINGS_REFUSAL_LABELS)).toHaveLength(5);
		for (const table of [VAT_SETTINGS_WARNING_LABELS, VAT_SETTINGS_REFUSAL_LABELS]) {
			for (const [code, [suf]] of Object.entries(table)) expect(suf).toBe(suffixe(code));
		}
	});

	it('aucun placeholder ne survit au rendu, dans les quatre locales', () => {
		const rendre = (raw: string, a: Record<string, string | number>) =>
			raw.replace(/⁨?\{\s*\$(\w+)\s*\}⁩?/g, (_, k) => String(a[k] ?? ''));
		const survivants: string[] = [];
		for (const locale of LOCALES) {
			const cat = catalogue(locale);
			for (const [code, [suf, repli]] of Object.entries(VAT_SETTINGS_WARNING_LABELS)) {
				const cle = `vat-settings-warning-${suf}`;
				const brut = cat.get(cle);
				expect(brut, `${cle} absente de ${locale}`).toBeDefined();
				for (const texte of [brut!, repli]) {
					const rendu = rendre(texte, args(code));
					if (/\{\s*\$\w+\s*\}/.test(rendu) || /\s\s/.test(rendu))
						survivants.push(`${locale}/${cle} → « ${rendu} »`);
				}
			}
			for (const [, [suf]] of Object.entries(VAT_SETTINGS_REFUSAL_LABELS)) {
				expect(cat.get(`vat-settings-refusal-${suf}`), `${suf} absente de ${locale}`).toBeDefined();
			}
		}
		expect(survivants).toEqual([]);
	});

	it('warningText rend les paramètres, années jointes', () => {
		expect(warningText({ code: 'MID_YEAR_CHANGE', nature: 'exception', params: { year: 2031 } })).toContain(
			'2031',
		);
		expect(
			warningText({
				code: 'REGISTRATION_YEARS_NOT_SET',
				nature: 'information',
				params: { years: [2030, 2031] },
			}),
		).toContain('2030, 2031');
		expect(warningText({ code: 'INCONNU', nature: 'information', params: {} })).toBe('INCONNU');
	});

	it('refusalText traduit un refus VAT_* par son code, et rend le message du serveur sinon', () => {
		const overlap = { code: 'VAT_REGISTRATION_OVERLAP', status: 409, message: 'serveur' };
		expect(refusalText(overlap)).toBe('Cette inscription chevauche une autre inscription.');
		const validation = { code: 'VALIDATION_ERROR', status: 400, message: 'vatNumber : invalide' };
		expect(refusalText(validation)).toBe('vatNumber : invalide');
	});

	it('le taux forfaitaire : la règle de la loi, puis la limite de Kesh (revue P1, M2)', () => {
		const fr = catalogue('fr-CH');
		const repli = VAT_SETTINGS_REFUSAL_LABELS.VAT_FLAT_RATE_NOT_ALLOWED[1];
		expect(fr.get('vat-settings-refusal-flat-rate-not-allowed')).toBe(repli);
		const attendus = [
			'collectivités publiques',
			'associations',
			'fondations',
			'art. 37 al. 5 LTVA',
			'type Association',
		];
		for (const texte of [repli, fr.get('vat-settings-flat-rate-hint') ?? '']) {
			for (const attendu of attendus) expect(texte).toContain(attendu);
		}
	});

	it('le numéro TVA porte le suffixe de la langue', () => {
		expect(vatNumberDisplay('CHE-109.322.551')).toBe('CHE-109.322.551 TVA');
	});
});

// Story 87-3b (AC-8, C-3b-9) — le texte de `TRANSITION_ENTRIES_NOT_PROPOSED` devient neutre : il reste
// vrai pour le changement de méthode seul (87-3a, AC-14), dans les quatre locales et au repli.
describe('TRANSITION_ENTRIES_NOT_PROPOSED — texte neutre (Story 87-3b)', () => {
	const cle = 'vat-settings-warning-transition-entries-not-proposed';
	const attendus: Record<(typeof LOCALES)[number], string> = {
		'fr-CH': 'Année { $year } : Kesh ne propose pas encore les écritures de transition de ce changement.',
		'de-CH': 'Jahr { $year }: Kesh schlägt die Übergangsbuchungen für diesen Wechsel noch nicht vor.',
		'it-CH': 'Anno { $year }: Kesh non propone ancora le registrazioni di transizione di questo cambiamento.',
		'en-CH': 'Year { $year }: Kesh does not yet propose the transition entries for this change.',
	};
	for (const locale of LOCALES) {
		it(`${locale} : le texte neutre`, () => {
			expect(catalogue(locale).get(cle)).toBe(attendus[locale]);
		});
	}
	it('le repli égale le catalogue fr-CH', () => {
		expect(VAT_SETTINGS_WARNING_LABELS.TRANSITION_ENTRIES_NOT_PROPOSED[1]).toBe(attendus['fr-CH']);
	});
});
