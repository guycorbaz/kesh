// Story 56-4 (AC-3) — filet des catalogues du contrôle K9 : chacune des quatre clés dont le compte devient un
// lien porte un et un seul `{ $account }`, dans les quatre locales. La page coupe le message sur ce marqueur
// (D7) ; une traduction qui le perdrait (ou le doublerait) retomberait en texte, sans signal à l'écran.
//
// ⚠️ Filet déclaré tel : vert avant la story. Les catalogues se lisent par `fs` depuis
// `crates/kesh-i18n/locales/`, comme la garde « entre locales » (`lib/shared/i18n-entrees-a-variables.test.ts`).

import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const RACINE_FTL = '../crates/kesh-i18n/locales';
const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;
const CLES = [
	'fiscal-years-checks-k9-not-postable',
	'fiscal-years-checks-k9-no-rate',
	'fiscal-years-checks-k9-out-of-range',
	'fiscal-years-checks-k9-delta',
] as const;

/** La valeur d'une entrée d'un catalogue, sur une ligne (ces entrées n'en ont qu'une). */
function valeur(ftl: string, cle: string): string | null {
	const ligne = ftl.split('\n').find((l) => l.startsWith(`${cle} =`));
	return ligne === undefined ? null : ligne.slice(cle.length + 2);
}

describe('catalogues de K9 : un et un seul `{ $account }` (Story 56-4, AC-3)', () => {
	for (const locale of LOCALES) {
		const ftl = readFileSync(join(RACINE_FTL, locale, 'messages.ftl'), 'utf8');
		for (const cle of CLES) {
			it(`${locale} · ${cle}`, () => {
				const v = valeur(ftl, cle);
				expect(v, 'entrée présente').not.toBeNull();
				expect(v!.match(/\{\s*\$account\s*\}/g) ?? []).toHaveLength(1);
			});
		}
	}
});
