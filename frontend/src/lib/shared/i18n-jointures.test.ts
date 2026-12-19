/**
 * **Le deux-points entre un libellé et sa valeur est dans le texte i18n** — Story 94-1 (#1819).
 *
 * `{i18nMsg('clé', 'Libellé')} : {valeur}` écrit une espace avant le deux-points dans toutes les
 * langues, ce qui est faux en allemand, en italien et en anglais ; en français, c'est une espace
 * insécable (U+00A0). Le deux-points entre donc dans le texte de la clé (quatre locales), par
 * langue : « Libellé : » en fr, « Libellé: » ailleurs.
 *
 * - le grep de l'AC-5 rend zéro : aucun `)}` suivi d'un deux-points dans un `.svelte` ;
 * - les clés concernées portent le deux-points aux quatre locales, avec la bonne espace ;
 * - une clé qui sert aussi ailleurs sans deux-points a une jumelle `<clé>-colon`.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { fichiersDe, catalogueDe, releveDesReplis } from './i18n-repli-catalogue';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const NB = ' ';

const AVEC_DEUX_POINTS = [
	'opening-balances-total-debit',
	'opening-balances-total-credit',
	'opening-balances-diff',
	'imported-supplier-invoices-amount',
	'imported-supplier-invoices-reference',
	'supplier-invoices-doc-label',
	'journal-entry-form-total-debit',
	'journal-entry-form-total-credit',
	'journal-entry-form-diff',
	'reports-net-result',
	'supplier-invoices-scan-detected',
	'supplier-invoices-sum-ttc',
	'supplier-invoices-target',
	'homepage-bank-last-transaction',
	'email-templates-type-label-colon',
	'email-templates-level-label-colon',
	'bank-accounts-labels-kind-colon',
	'reports-total-debit-colon',
	'reports-total-credit-colon',
	'reports-grand-total-colon',
	// Release des Epics 81 à 83 (fusion de la v0.26.0) : l'en-tête du décompte de TVA.
	'vat-form-header-method',
	'vat-form-header-registered-days',
	'settings-invoicing-format-preview-label',
	// Fusion de la v0.26.0 dans l'Epic 84 : la concordance (83-3b) et les décomptes déposés
	// (84-3b, 84-4b) portent leur deux-points dans la clé.
	'vat-form-concordance-accounts',
	'vat-returns-filed-hash',
	'vat-returns-books-lock-link-label',
	'vat-returns-file-freezes'
];

describe('jointures libellé/valeur (Story 94-1, #1819)', () => {
	it('aucun libellé i18n n’est suivi d’un deux-points écrit dans le gabarit', () => {
		const sites: string[] = [];
		for (const f of fichiersDe('src').filter((f) => f.endsWith('.svelte'))) {
			const texte = readFileSync(f, 'utf-8');
			texte.split('\n').forEach((ligne, i) => {
				if (/\)\}\s*:\s*(\{|$|<)/.test(ligne)) sites.push(`${f}:${i + 1}`);
			});
		}
		expect(sites).toEqual([]);
	});

	it('sonde positive : le catalogue fr-CH contient les 27 clés', () => {
		const fr = catalogueDe(RACINE_FTL, 'fr-CH');
		expect(AVEC_DEUX_POINTS.filter((k) => fr.has(k))).toHaveLength(27);
	});

	it.each([
		['fr-CH', true],
		['de-CH', false],
		['it-CH', false],
		['en-CH', false]
	])('%s : le deux-points termine chaque libellé, avec la bonne espace', (locale, insecable) => {
		const cat = catalogueDe(RACINE_FTL, locale);
		const ecarts: string[] = [];
		for (const k of AVEC_DEUX_POINTS) {
			const v = cat.get(k);
			if (v === undefined) ecarts.push(`${k} absente`);
			else if (insecable ? !v.endsWith(`${NB}:`) : !v.endsWith(':') || /\s:$/.test(v))
				ecarts.push(`${k} = « ${v} »`);
		}
		expect(ecarts).toEqual([]);
	});

	it('les replis français de ces clés portent aussi l’espace insécable avant le deux-points', () => {
		// Fusion de la v0.26.0 dans l'Epic 84 (passe ciblée, LOW-4) : le catalogue seul ne garde
		// pas le repli passé à `i18nMsg`, affiché quand la clé manque.
		const sources = fichiersDe('src')
			.filter((f) => /\.(svelte|ts)$/.test(f) && !/\.test\.ts$/.test(f))
			.map((chemin) => ({ chemin, texte: readFileSync(chemin, 'utf-8') }));
		const replis = releveDesReplis(sources);
		const ecarts: string[] = [];
		let lus = 0;
		for (const k of AVEC_DEUX_POINTS) {
			for (const r of replis.get(k) ?? []) {
				lus++;
				if (!r.endsWith(`${NB}:`)) ecarts.push(`${k} : « ${r} »`);
			}
		}
		expect(lus, 'anti-muet : aucun repli lu').toBeGreaterThan(10);
		expect(ecarts).toEqual([]);
	});

	it('les clés d’origine des jumelles restent sans deux-points (leurs autres sites)', () => {
		for (const locale of ['fr-CH', 'de-CH', 'it-CH', 'en-CH']) {
			const cat = catalogueDe(RACINE_FTL, locale);
			for (const k of [
				'email-templates-type-label',
				'email-templates-level-label',
				'bank-accounts-labels-kind',
				'reports-total-debit',
				'reports-total-credit',
				'reports-grand-total'
			]) {
				expect(cat.get(k), `${locale} ${k}`).toBeTruthy();
				expect(cat.get(k)!.endsWith(':'), `${locale} ${k}`).toBe(false);
			}
		}
	});
});
