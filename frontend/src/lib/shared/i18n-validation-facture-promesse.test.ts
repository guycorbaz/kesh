/**
 * Garde « le dialogue de validation d'une facture ne promet pas une facture immuable » —
 * Story 95-2 (refs #1877).
 *
 * Le dialogue de validation promettait une facture « immuable » alors que la fiche permet de
 * la dévalider d'un clic. Cette garde tient deux choses, dans les quatre catalogues :
 *
 * 1. **aucune valeur de clé `invoice-…`** ne porte « immuable », « immutable »,
 *    « unveränderlich » ou « immutabile » (la valeur est greppée, non le nom de la clé ;
 *    l'ensemble des clés est affirmé non vide) ;
 * 2. le corps du dialogue (`invoice-validate-confirm-body`) **nomme la dévalidation**, par un
 *    motif propre à chaque langue. `convalida` seul est refusé : c'est aussi le radical de
 *    *valider* en italien, et l'ancien texte le contient (« convalidata »).
 *
 * 3. **le refus de modification d'une facture validée** (`invoice-edit-not-draft-validated`,
 *    Story 95-4, refs #1955) dit la même sortie : sa valeur correspond au même motif, l'ancien
 *    texte de chaque langue (« ne se modifie plus ») n'y correspond pas, et la clé morte
 *    `invoice-error-illegal-state` (« ne peut plus être modifiée ») est absente des catalogues.
 *
 * Chaque motif est éprouvé contre l'ancien texte de sa langue (`ANCIENS_TEXTES`) : il doit y
 * être **absent**, faute de quoi la garde ne distinguerait pas l'ancien du nouveau.
 */
import { describe, it, expect } from 'vitest';
import { catalogueDe } from './i18n-repli-catalogue';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;
type Locale = (typeof LOCALES)[number];

const MOTS_INTERDITS = /immuable|immutable|unveränderlich|immutabile/i;

/** Le motif qui prouve que le corps du dialogue nomme la dévalidation, par langue. */
const MOTIF_DEVALIDATION: Record<Locale, RegExp> = {
	'fr-CH': /dévalidation/,
	'de-CH': /Freigabe/,
	'it-CH': /annullamento della convalida/,
	'en-CH': /unvalidation/,
};

/** Les textes d'avant la story (v0.25.1), pour éprouver les motifs. */
const ANCIENS_TEXTES: Record<Locale, string> = {
	'fr-CH':
		'Une fois validée, cette facture sera immuable, recevra un numéro définitif et générera une écriture comptable. Continuer ?',
	'de-CH':
		'Nach der Validierung ist diese Rechnung unveränderlich, erhält eine endgültige Nummer und erzeugt einen Buchungssatz. Fortfahren?',
	'it-CH':
		'Una volta convalidata, questa fattura sarà immutabile, riceverà un numero definitivo e genererà una scrittura contabile. Continuare?',
	'en-CH':
		'Once validated, this invoice will be immutable, will receive a final number and will generate a journal entry. Continue?',
};

/** Les refus d'édition d'une facture validée d'avant la 95-4 (v0.25.1), pour éprouver le motif. */
const ANCIENS_REFUS_EDITION: Record<Locale, string> = {
	'fr-CH': 'Cette facture est validée : elle ne se modifie plus.',
	'de-CH': 'Diese Rechnung ist validiert: sie kann nicht mehr geändert werden.',
	'it-CH': 'Questa fattura è convalidata: non può più essere modificata.',
	'en-CH': 'This invoice is validated: it can no longer be edited.',
};

describe('le dialogue de validation d’une facture ne promet pas l’immutabilité (95-2)', () => {
	for (const locale of LOCALES) {
		describe(locale, () => {
			const catalogue = catalogueDe(RACINE_FTL, locale);
			const cles = [...catalogue.keys()].filter((c) => c.startsWith('invoice-'));

			it('le relevé des clés invoice- n’est pas vide', () => {
				expect(cles.length).toBeGreaterThan(50);
				expect(cles).toContain('invoice-validate-confirm-body');
			});

			it('aucune valeur de clé invoice- ne promet une facture immuable', () => {
				const fautives = cles.filter((c) => MOTS_INTERDITS.test(catalogue.get(c) ?? ''));
				expect(fautives).toEqual([]);
			});

			it('le corps du dialogue nomme la dévalidation', () => {
				expect(catalogue.get('invoice-validate-confirm-body') ?? '').toMatch(MOTIF_DEVALIDATION[locale]);
			});

			it('le refus de modification d’une facture validée nomme la dévalidation (95-4)', () => {
				expect(catalogue.has('invoice-edit-not-draft-validated')).toBe(true);
				expect(catalogue.get('invoice-edit-not-draft-validated') ?? '').toMatch(MOTIF_DEVALIDATION[locale]);
			});

			it('le motif est absent de l’ancien refus d’édition (garde éprouvée, 95-4)', () => {
				expect(ANCIENS_REFUS_EDITION[locale]).not.toMatch(MOTIF_DEVALIDATION[locale]);
			});

			it('la clé morte invoice-error-illegal-state est retirée (95-4)', () => {
				expect(catalogue.has('invoice-error-illegal-state')).toBe(false);
			});

			it('le motif de dévalidation est absent de l’ancien texte (garde éprouvée)', () => {
				expect(ANCIENS_TEXTES[locale]).not.toMatch(MOTIF_DEVALIDATION[locale]);
				expect(ANCIENS_TEXTES[locale]).toMatch(MOTS_INTERDITS);
			});
		});
	}
});
