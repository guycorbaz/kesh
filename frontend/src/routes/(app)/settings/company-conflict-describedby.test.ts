// Story 110-7 (#997) — garde par lecture de source : chaque `<CompanyConflictNotice … testid="t" field="x">`
// de la page a, dans la page, un champ qui pose `aria-describedby={describedBy(…, 't', 'x')}`.
// Inventaire clos : dix sites. Une sonde positive prouve que la garde n'est pas vide par construction.
import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ICI = dirname(fileURLToPath(import.meta.url));
const SOURCE = readFileSync(resolve(ICI, '+page.svelte'), 'utf-8');

/** Les couples (testid, field) des avis par champ de la page. */
function sitesDeLigne(source: string): Array<[string, string]> {
	const re = /<CompanyConflictNotice\b[^>]*?\btestid="([^"]+)"[^>]*?\bfield="([^"]+)"/g;
	return [...source.matchAll(re)].map((m) => [m[1], m[2]]);
}

/** Les sites de ligne dont aucun champ ne pose `describedBy(…, 'testid', 'field')`. */
function sansDescribedBy(source: string): string[] {
	return sitesDeLigne(source)
		.filter(([t, f]) => !new RegExp(`describedBy\\([^)]*,\\s*'${t}',\\s*'${f}'\\s*\\)`).test(source))
		.map(([t, f]) => `${t}/${f}`);
}

describe('#997 — chaque ligne d’avis d’un champ est désignée par son champ', () => {
	it('dix sites de ligne (inventaire clos)', () => {
		expect(sitesDeLigne(SOURCE)).toHaveLength(10);
	});

	it('chaque site a son describedBy', () => {
		expect(sansDescribedBy(SOURCE)).toEqual([]);
	});

	it('sonde positive : un describedBy retiré d’une copie de la source fait rougir la garde', () => {
		const copie = SOURCE.replace(/describedBy\([^)]*'settings-company-ide-conflict',\s*'ideNumber'\s*\)/, 'undefined');
		expect(copie).not.toBe(SOURCE);
		expect(sansDescribedBy(copie)).toEqual(['settings-company-ide-conflict/ideNumber']);
	});
});
