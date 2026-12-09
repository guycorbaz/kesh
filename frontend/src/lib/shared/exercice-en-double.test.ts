/**
 * **Le mot « exercice » ne redouble pas le nom d'un exercice** — Story 94-8 (#1864).
 *
 * Le nom par défaut d'un exercice est « Exercice 2026 » : « dans l'exercice « Exercice 2026 » »
 * redit le mot. Le nom se cite donc seul entre guillemets (« dans « Exercice 2026 » »), comme
 * le font déjà `reports-account-info-opening-named` et `reports-nav-heading-part-named`.
 *
 * Deux motifs, insensibles à la casse, sur le contenu entier d'un fichier (`\s` couvre un
 * retour à la ligne d'une valeur Fluent) :
 * - **A** : le mot, un guillemet ouvrant, puis une variable — `{ $name }` (catalogue, replis
 *   Svelte) ou `${closeTarget.name}` (gabarit JS) ;
 * - **B** : le mot suivi du nom sans guillemets (`exercice postérieur { $name }`).
 *
 * Lus : le catalogue `fr-CH` (A et B) et les `.svelte` et `.ts` de `src` hors `*.test.ts` (A et B).
 * Pendant Rust : G35 (G31 dans main avant la release des Epics 81 à 83) de `crates/kesh-api/tests/textes_coherents.rs` (catalogue, et replis de
 * `errors.rs`).
 *
 * Anti-test-muet : sondes positives (une par forme) et négatives (les formes admises), puis un
 * plancher de lecture en borne `>=` (clés du catalogue, fichiers lus ; 4571 clés et 550
 * fichiers à la rédaction de la fiche).
 */
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { fichiersDe } from './i18n-repli-catalogue';

const CATALOGUE_FR = '../crates/kesh-i18n/locales/fr-CH/messages.ftl';

const MOT_COLLE_AU_NOM = /exercices?\s*«\s*\$?\{/gi;
const NOM_SANS_GUILLEMETS = /exercices?\s+(postérieur\s+)?\$?\{\s*\$?[A-Za-z_.]*name/gi;

/** Les sites d'un texte où le mot redouble un nom d'exercice, avec leur ligne. */
export function sitesDuSymptome(texte: string): string[] {
	const sites: string[] = [];
	for (const [nom, motif] of [
		['A', MOT_COLLE_AU_NOM],
		['B', NOM_SANS_GUILLEMETS]
	] as const) {
		for (const m of texte.matchAll(motif)) {
			const ligne = texte.slice(0, m.index).split('\n').length;
			sites.push(`motif ${nom} :${ligne} « ${m[0]} »`);
		}
	}
	return sites;
}

describe('le mot « exercice » ne redouble pas le nom (Story 94-8, #1864)', () => {
	it('sondes positives : la garde rougit sur chaque forme', () => {
		for (const rouge of [
			"dans l'exercice « { $name } »",
			'dans l’exercice «{ $name }»',
			"dans l'exercice\n« { $name } »",
			"sera passée dans l'exercice « {fiscal_year_name} »",
			"dans l'exercice « ${x.name} »",
			'L’exercice postérieur { $name } est clôturé',
			'Les exercices « { $name } »'
		]) {
			expect(sitesDuSymptome(rouge), rouge).not.toEqual([]);
		}
	});

	it('sondes négatives : la garde reste verte sur les formes admises', () => {
		for (const verte of [
			"l'exercice suivant, « { $name } »",
			'Le premier exercice, « { $name } », est clôturé',
			'Exercice { $years }',
			"(partie de l'exercice { $fiscalYear })",
			'(partie de « { $name } »)',
			"Solde d'ouverture de « { $name } »",
			'« { $name } », postérieur, est clôturé'
		]) {
			expect(sitesDuSymptome(verte), verte).toEqual([]);
		}
	});

	it('le catalogue fr-CH ne redouble pas le mot', () => {
		const texte = readFileSync(CATALOGUE_FR, 'utf-8');
		const cles = texte.split('\n').filter((l) => /^[a-zA-Z][\w-]* =/.test(l)).length;
		expect(cles, 'catalogue lu à vide ?').toBeGreaterThanOrEqual(4500);
		expect(sitesDuSymptome(texte)).toEqual([]);
	});

	it('aucun .svelte ni .ts de src (hors tests) ne redouble le mot', () => {
		const fichiers = fichiersDe('src').filter(
			(f) => (f.endsWith('.svelte') || f.endsWith('.ts')) && !f.endsWith('.test.ts')
		);
		expect(fichiers.length, 'src lu à vide ?').toBeGreaterThanOrEqual(500);
		const fautifs = fichiers.flatMap((f) =>
			sitesDuSymptome(readFileSync(f, 'utf-8')).map((s) => `${f} ${s}`)
		);
		expect(fautifs).toEqual([]);
	});
});
