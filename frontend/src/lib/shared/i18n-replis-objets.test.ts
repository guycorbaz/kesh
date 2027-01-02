/**
 * **Les replis des objets littéraux égaux au catalogue fr-CH** — Story 94-1 (#1838, AC-9).
 *
 * `i18n-repli-divergent-actif` et `i18n-un-repli-par-cle` ne lisent que les appels
 * `i18nMsg('clé', 'repli')`. Les menus et les onglets déclarent leurs clés dans des objets
 * (`{ i18nKey: 'nav-invoices', fallback: 'Facturer' }`) que ces gardes ne voient pas : le repli
 * pouvait diverger du catalogue sans que rien ne rougisse (« Facturer » contre « Factures »).
 *
 * Règle d'extraction : un **parseur**, non une regex d'une ligne. Il lit les objets multilignes
 * (`{ … }` à l'intérieur du code, jamais du balisage), et associe à chaque `fallback` littéral
 * la clé `i18nKey` ou `…Key` (`labelKey`) de **même objet, au premier niveau** : un objet
 * imbriqué (`items: [ … ]` d'un groupe de navigation) a son propre couple. La propriété `key`
 * (sans majuscule : `key: 'quotidien'`, qui précède `i18nKey` dans un groupe) n'est pas une clé
 * du catalogue : elle ne compte pas. Un repli en gabarit (`${…}`, `products/+page.svelte`) est
 * écarté. L'apostrophe `’` et l'espace insécable sont normalisées avant la comparaison.
 *
 * Lecteur partagé : `masquerCommentaires` et `readLiteral` (`i18n-literal-reader.js`),
 * `catalogueDe` (`i18n-repli-catalogue.ts`) ; aucun second lecteur de littéraux.
 *
 * Angle mort assumé : un repli de forme dynamique (gabarit) n'est pas comparé.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { masquerCommentaires, readLiteral } from './i18n-literal-reader.js';
import { catalogueDe, fichiersDe } from './i18n-repli-catalogue';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const RACINE_SRC = 'src';

/**
 * Le nombre exact de couples relevés (49 objets plats + 4 groupes de navigation) ; **49** depuis
 * la Story 87-4 (l'entrée de menu `nav-vat-calendar`), relevé par la garde (« expected 49 to be 48 »).
 */
// Story 80-1b : 48 → 49 — l'entrée de menu des baux (`routes/(app)/+layout.svelte`).
// Story 80-6, lot A : 49 → 50 — cette entrée quitte « Quotidien » pour « Loyers et baux » (−1, +1), et le groupe s'ajoute (+1).
// Story 80-4c : 50 → 51 — l'entrée de menu des immeubles.
// Story 80-5c : 51 → 52 — l'entrée de menu des loyers du mois.
// Réunion des loyers et de la v0.32.0 : 49 + (52 − 48) = 53.
const COUPLES_ATTENDUS = 53;

export interface Couple {
	fichier: string;
	cle: string;
	repli: string;
}

const normaliser = (t: string): string => t.replace(/’/g, "'").replace(/ /g, ' ');

/** Le code à scruter d'un fichier : un `.ts` entier, ou les blocs `<script>` d'un `.svelte`. */
function codeDe(chemin: string, texte: string): string {
	if (chemin.endsWith('.ts')) return texte;
	return [...texte.matchAll(/<script[^>]*>([\s\S]*?)<\/script>/g)].map((m) => m[1]).join('\n');
}

/** Fonction pure : les couples (clé, repli) des objets littéraux d'un code source. */
export function couplesDesObjets(chemin: string, code: string): Couple[] {
	const source = masquerCommentaires(code);
	const couples: Couple[] = [];
	// Une pile d'objets ouverts ; chacun garde la dernière clé et le dernier repli littéraux de
	// son premier niveau.
	const pile: { cle: string | null; repli: string | null }[] = [];
	const proprieteLitterale = /([A-Za-z_$][\w$]*)\s*:\s*(?=['"`])/y;
	let i = 0;
	while (i < source.length) {
		const c = source[i];
		if (c === "'" || c === '"' || c === '`') {
			const lu = readLiteral(source, i);
			i = lu ? lu.end : i + 1;
			continue;
		}
		if (c === '{') {
			pile.push({ cle: null, repli: null });
			i++;
			continue;
		}
		if (c === '}') {
			const o = pile.pop();
			if (o?.cle != null && o.repli != null) couples.push({ fichier: chemin, cle: o.cle, repli: o.repli });
			i++;
			continue;
		}
		if (pile.length > 0 && /[A-Za-z_$]/.test(c) && !/[\w$]/.test(source[i - 1] ?? ' ')) {
			proprieteLitterale.lastIndex = i;
			const m = proprieteLitterale.exec(source);
			if (m) {
				const lu = readLiteral(source, m.index + m[0].length);
				const haut = pile[pile.length - 1];
				if (lu?.kind === 'literal') {
					if (m[1] === 'fallback') haut.repli = lu.value;
					else if (/^(i18nKey|\w+Key)$/.test(m[1]) && /^[a-z]/.test(m[1])) haut.cle = lu.value;
				}
				i = lu ? lu.end : i + m[0].length;
				continue;
			}
		}
		i++;
	}
	return couples;
}

function sourcesDeFrontend(): { chemin: string; code: string }[] {
	return fichiersDe(RACINE_SRC)
		.filter((f) => /\.(svelte|ts)$/.test(f) && !/\.test\.|\.d\.ts$/.test(f))
		.map((chemin) => ({ chemin, code: codeDe(chemin, readFileSync(chemin, 'utf-8')) }))
		.filter((s) => s.code.includes('fallback'));
}

describe('replis des objets littéraux (Story 94-1, #1838)', () => {
	it('le parseur lit un objet multiligne, un groupe imbriqué et écarte le gabarit', () => {
		const code = `
			const g = [
				{ key: 'q', i18nKey: 'nav-q', fallback: 'Q', items: [
					{ i18nKey: 'nav-a', fallback: "L'a", href: '/a' },
					{
						i18nKey: 'nav-b',
						fallback: 'B'
					}
				] },
				{ labelKey: r.label, fallback: \`\${r.rate} %\` },
				{ id: 'x', labelKey: 'reports-x', fallback: 'X' }
			];`;
		const couples = couplesDesObjets('t.ts', code).map((c) => [c.cle, c.repli]);
		expect(couples).toEqual(
			expect.arrayContaining([
				['nav-q', 'Q'],
				['nav-a', "L'a"],
				['nav-b', 'B'],
				['reports-x', 'X']
			])
		);
		expect(couples).toHaveLength(4);
	});

	it(`sonde positive : ${COUPLES_ATTENDUS} couples exactement dans frontend/src`, () => {
		const couples = sourcesDeFrontend().flatMap((s) => couplesDesObjets(s.chemin, s.code));
		expect(couples.length).toBe(COUPLES_ATTENDUS);
		// Le menu et les onglets des rapports y sont.
		expect(couples.some((c) => c.cle === 'nav-quotidien')).toBe(true);
		expect(couples.some((c) => c.cle === 'reports-trial-balance')).toBe(true);
	});

	it('chaque repli est égal à la valeur du catalogue fr-CH, sans exception', () => {
		const fr = catalogueDe(RACINE_FTL, 'fr-CH');
		const ecarts: string[] = [];
		for (const s of sourcesDeFrontend()) {
			for (const c of couplesDesObjets(s.chemin, s.code)) {
				const valeur = fr.get(c.cle);
				if (valeur === undefined) ecarts.push(`${s.chemin} : clé absente du catalogue : ${c.cle}`);
				else if (normaliser(valeur) !== normaliser(c.repli))
					ecarts.push(`${s.chemin} : ${c.cle} repli « ${c.repli} » ≠ catalogue « ${valeur} »`);
			}
		}
		expect(ecarts).toEqual([]);
	});
});
