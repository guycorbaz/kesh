// @vitest-environment node
/**
 * Story 87-6a2, revue de code P1 (M-1) — un seul jeu de textes pour le refus
 * `VAT_DEFERRED_BALANCE_INCONSISTENT`.
 *
 * Le serveur rend ce refus par `invoices-settlement-vat-deferred-inconsistent-*` (règlement d'une facture)
 * et `supplier-invoices-pay-vat-deferred-inconsistent-*` (paiement d'une facture fournisseur),
 * `crates/kesh-api/src/errors.rs`. Le rapprochement par lot en affiche la variante `failed[]` sous ses
 * propres clés (`reconciliation-failed-…`, la garde de propriété des clés interdit d'y lire celles d'une
 * autre fonction). Ce test exige que chaque clé d'écran porte, dans les quatre locales, **la même valeur**
 * que la clé du serveur, et que le repli de `failed-proposal-label.ts` soit la valeur fr-CH : un remède
 * corrigé d'un côté seulement (les « attributs de ligne » de la revue P1) le fait rougir.
 */
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const LOCALES = ['fr-CH', 'de-CH', 'en-CH', 'it-CH'] as const;

/** Clé d'écran → clé du serveur pour le même refus et le même motif. */
const PAIRES: ReadonlyArray<readonly [string, string]> = [
	...['', '-negative-remaining', '-tax-without-base', '-base-without-tax', '-several-deferred-accounts', '-wrong-side', '-grouped-settlement'].map(
		(m) => [`reconciliation-failed-vat-deferred-inconsistent${m}`, `invoices-settlement-vat-deferred-inconsistent${m}`] as const,
	),
	...['', '-negative-remaining', '-tax-without-base', '-base-without-tax', '-several-deferred-accounts'].map(
		(m) => [`reconciliation-failed-supplier-vat-deferred-inconsistent${m}`, `supplier-invoices-pay-vat-deferred-inconsistent${m}`] as const,
	),
	// Le règlement d'une pièce en attente dans une année en TDFN (`details.reason = "deferred_document"`).
	['reconciliation-failed-vat-deferred-document', 'error-vat-line-deferred-document'],
	// Story 87-7c — un règlement daté d'avant la transition TVA de sa facture.
	['reconciliation-failed-before-vat-transition', 'error-settlement-before-vat-transition'],
];

/** Les messages d'un catalogue, une ligne `clé = valeur` chacun (aucun de ceux-ci n'est sur plusieurs lignes). */
function catalogue(locale: string): Map<string, string> {
	const m = new Map<string, string>();
	for (const ligne of readFileSync(join(RACINE_FTL, locale, 'messages.ftl'), 'utf-8').split('\n')) {
		const r = /^([a-z][a-z0-9-]*) = (.*)$/.exec(ligne);
		if (r) m.set(r[1], r[2]);
	}
	return m;
}

/** Le repli écrit après la clé dans `failed-proposal-label.ts`, ou `undefined`. */
function repli(source: string, cle: string): string | undefined {
	const echappee = cle.replace(/[-]/g, '\\-');
	const r = new RegExp(`'${echappee}',\\s*(["'])(.*?)\\1,`, 's').exec(source);
	return r?.[2];
}

describe('refus du différé incohérent — l’écran reprend le texte du serveur', () => {
	it('quatorze paires, toutes présentes dans les quatre catalogues (sonde : la table ne passe pas à vide)', () => {
		expect(PAIRES).toHaveLength(14);
		for (const locale of LOCALES) {
			const c = catalogue(locale);
			for (const [ecran, serveur] of PAIRES) {
				expect(c.get(ecran), `${locale} ${ecran}`).toBeTruthy();
				expect(c.get(serveur), `${locale} ${serveur}`).toBeTruthy();
			}
		}
	});

	it.each(LOCALES)('%s : chaque clé d’écran a la valeur de la clé du serveur', (locale) => {
		const c = catalogue(locale);
		const ecarts = PAIRES.filter(([ecran, serveur]) => c.get(ecran) !== c.get(serveur)).map(([ecran]) => ecran);
		expect(ecarts).toEqual([]);
	});

	it('le repli de chaque libellé est la valeur fr-CH du serveur', () => {
		const source = readFileSync('src/lib/features/reconciliation/failed-proposal-label.ts', 'utf-8');
		const fr = catalogue('fr-CH');
		for (const [ecran, serveur] of PAIRES) {
			expect(repli(source, ecran), ecran).toBe(fr.get(serveur));
		}
	});

	it('aucun texte ne conseille plus les attributs de ligne', () => {
		for (const locale of LOCALES) {
			const c = catalogue(locale);
			for (const [ecran] of PAIRES) {
				expect(c.get(ecran), `${locale} ${ecran}`).not.toMatch(/attributs de ligne|Zeilenattribute|line attributes|attributi di riga/);
			}
		}
	});
});
