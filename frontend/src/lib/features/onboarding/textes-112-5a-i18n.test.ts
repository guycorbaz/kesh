// @vitest-environment node
/**
 * Story 112-5a (#1960, #2078) — deux textes qui ne promettent que ce que Kesh fait.
 *
 * - `onboarding-mode-guided-desc` ne promet plus « aide contextuelle » ni « confirmations
 *   avant actions » : le mode ne pilote que l'espacement et les indications de la page
 *   d'accueil (#1960) ;
 * - `reconciliation-group-search-placeholder` ne promet que ce que la recherche du
 *   règlement groupé lit des deux côtés : le nom du tiers et le numéro de facture ; elle lit
 *   aussi, côté fournisseur, la référence du paiement et le numéro du fournisseur (#2078).
 *
 * Pour chaque clé : texte exact dans les quatre catalogues, et repli littéral unique
 * égal à la valeur fr-CH.
 */
import { describe, it, expect } from 'vitest';
import { catalogueDe, releveDesReplis, sourcesDesDossiers } from '$lib/shared/i18n-repli-catalogue';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;

const ATTENDU: Record<string, Record<(typeof LOCALES)[number], string>> = {
	'onboarding-mode-guided-desc': {
		'fr-CH': "Espacements généreux, indications sur la page d'accueil",
		'de-CH': 'Grosszügige Abstände, Hinweise auf der Startseite',
		'it-CH': 'Spaziature generose, indicazioni nella pagina iniziale',
		'en-CH': 'Generous spacing, hints on the home page'
	},
	'reconciliation-group-search-placeholder': {
		'fr-CH': 'Nom du tiers ou numéro de facture',
		'de-CH': 'Name der Gegenpartei oder Rechnungsnummer',
		'it-CH': 'Nome della controparte o numero di fattura',
		'en-CH': 'Counterparty name or invoice number'
	}
};

describe('textes sans fausse promesse (#1960, #2078)', () => {
	const parCle = releveDesReplis(
		sourcesDesDossiers(['src/routes/onboarding', 'src/lib/features/reconciliation'])
	);
	for (const [cle, parLocale] of Object.entries(ATTENDU)) {
		it.each(LOCALES)(`${cle} : texte exact en %s`, (locale) => {
			expect(catalogueDe(RACINE_FTL, locale).get(cle)).toBe(parLocale[locale]);
		});
		it(`${cle} : le seul repli est la valeur fr-CH`, () => {
			const replis = parCle.get(cle);
			expect(replis, `${cle} demandée par un site littéral`).toBeDefined();
			expect([...replis!]).toEqual([parLocale['fr-CH']]);
		});
	}
});
