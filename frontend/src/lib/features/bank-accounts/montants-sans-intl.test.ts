// Story 94-10 (#1953, D4) — garde : plus aucun formateur `Intl` de montant dans le frontend.
// Un montant qui reprendrait `Intl.NumberFormat('fr-CH', { style: 'currency' … })` rouvrirait
// #1953 (espace fine au lieu de l'apostrophe) sans qu'aucun test de forme ne le voie : les
// sources de `src` (`.ts` et `.svelte`, tests exclus), lues SANS leurs commentaires, ne
// portent `NumberFormat(` ni `toLocaleString(` que dans l'ensemble clos des exemptions.
import { describe, it, expect } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { sansCommentaires } from '$lib/shared/utils/sans-commentaires.test-helper';

const RACINE = join(process.cwd(), 'src');

/** Les deux seuls formateurs de nombre hors montant, avec leur raison. */
const EXEMPTIONS: Record<string, string> = {
	'lib/features/admin-backup/backup-format.ts': 'une taille de fichier (style: unit : o, ko, Mo, Go)',
	'lib/features/mcp-sends/mcp-sends-format.ts': 'un nombre d’octets, pas un montant'
};

// Angles morts assumés (cas rares, rien de codé) : un `/*` dans une chaîne fausse le retrait des
// commentaires (voir `sans-commentaires.test-helper.ts`) ; un alias de `NumberFormat`
// (`const F = Intl.NumberFormat; F(…)`), l'accès par crochets (`Intl['NumberFormat']`) et
// l'appel optionnel (`toLocaleString?.()`) ne correspondent pas au motif ci-dessous.
const INTERDIT = /\bNumberFormat\s*\(|\btoLocaleString\s*\(/;

function sources(dossier: string): string[] {
	return readdirSync(dossier, { withFileTypes: true }).flatMap((e) => {
		const chemin = join(dossier, e.name);
		if (e.isDirectory()) return sources(chemin);
		const lisible = /\.(ts|svelte)$/.test(e.name) && !/\.test([.-][a-z.-]+)?\.(ts|svelte)$/.test(e.name);
		return lisible ? [chemin] : [];
	});
}

/** Vrai si le source, hors commentaires, appelle un formateur de nombre. */
function appelleUnFormateur(texte: string): boolean {
	return INTERDIT.test(sansCommentaires(texte));
}

describe('aucun formateur Intl de montant dans le frontend (#1953, D4)', () => {
	const fichiers = sources(RACINE);

	it('le plancher : la garde lit bien les sources', () => {
		expect(fichiers.length).toBeGreaterThan(400);
		expect(fichiers.some((f) => f.endsWith('bank-accounts/format.ts'))).toBe(true);
		expect(fichiers.some((f) => f.endsWith('BankAccountsCard.svelte'))).toBe(true);
	});

	it('hors des deux exemptions nommées, aucun source n’appelle NumberFormat( ni toLocaleString(', () => {
		const fautifs = fichiers
			.filter((f) => appelleUnFormateur(readFileSync(f, 'utf-8')))
			.map((f) => relative(RACINE, f))
			.filter((f) => !(f in EXEMPTIONS));
		expect(fautifs).toEqual([]);
	});

	it('les exemptions sont réelles : chacune appelle bien un formateur (sinon, la retirer)', () => {
		for (const chemin of Object.keys(EXEMPTIONS)) {
			expect(appelleUnFormateur(readFileSync(join(RACINE, chemin), 'utf-8')), chemin).toBe(true);
		}
	});

	it('sonde positive : un montant monétaire en Intl est refusé', () => {
		const faux = "export const f = (n: number) => new Intl.NumberFormat('fr-CH', { style: 'currency', currency: 'CHF' }).format(n);";
		expect(appelleUnFormateur(faux)).toBe(true);
		expect(appelleUnFormateur('const s = n.toLocaleString("fr-CH");')).toBe(true);
	});

	it('sonde négative : un commentaire qui cite l’appel est accepté (ligne, bloc, HTML)', () => {
		expect(appelleUnFormateur("// Ne pas utiliser Intl.NumberFormat('de-CH')\nconst a = 1;")).toBe(false);
		expect(appelleUnFormateur("/** Ne pas utiliser `Intl.NumberFormat('de-CH', ...)` */\nconst a = 1;")).toBe(false);
		expect(appelleUnFormateur("<!-- n.toLocaleString('fr-CH') -->\n<p>a</p>")).toBe(false);
	});

	it('sonde « // dans une chaîne » : le // d’une chaîne ne cache pas l’appel qui suit', () => {
		const faux = "const u = 'http://x'; const f = new Intl.NumberFormat('fr-CH', { style: 'currency' });";
		expect(appelleUnFormateur(faux)).toBe(true);
	});
});
