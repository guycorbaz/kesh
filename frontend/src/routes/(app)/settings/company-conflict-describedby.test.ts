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

/**
 * Les sites de ligne dont le `describedBy(…)` n'est pas posé sur le champ de ce nom : l'`Input` qui
 * porte `aria-describedby={describedBy(shownX, 't', 'x')}` doit être celui du champ `x` (revue P1, L2).
 */
const CHAMP_DE_SAISIE: Record<string, RegExp> = {
	name: /bind:value=\{nameValue\}/,
	ideNumber: /bind:value=\{ideValue\}/,
	email: /bind:value=\{emailValue\}/,
	phone: /bind:value=\{phoneValue\}/,
	website: /bind:value=\{websiteValue\}/,
	street: /bind:value=\{addressForm\.street\}/,
	building: /bind:value=\{addressForm\.building\}/,
	postalCode: /bind:value=\{addressForm\.postalCode\}/,
	city: /bind:value=\{addressForm\.city\}/,
	country: /bind:value=\{addressForm\.country\}/,
};
const PROPS_AVIS: Record<string, string> = {
	'settings-company-name-conflict': 'shownNameConflict',
	'settings-company-ide-conflict': 'shownIdeConflict',
	'settings-company-email-conflict': 'shownEmailConflict',
	'settings-company-contact-conflict': 'shownContactConflict',
	'settings-company-address-conflict': 'shownAddressConflict',
};

/** Les sites dont l'`<Input …>` du champ ne porte pas `describedBy(shown…, t, x)` (et lui seul). */
function malRattaches(source: string): string[] {
	const inputs = [...source.matchAll(/<Input\b[\s\S]*?\/>/g)].map((m) => m[0]);
	return sitesDeLigne(source)
		.filter(([t, f]) => {
			const voulu = new RegExp(`aria-describedby=\\{describedBy\\(${PROPS_AVIS[t]},\\s*'${t}',\\s*'${f}'\\)\\}`);
			const sien = inputs.filter((i) => CHAMP_DE_SAISIE[f].test(i));
			return sien.length !== 1 || !voulu.test(sien[0]);
		})
		.map(([t, f]) => `${t}/${f}`);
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

	it('revue P1 L2 — chaque describedBy est posé sur l’Input de son champ, fondé sur l’avis visible', () => {
		expect(malRattaches(SOURCE)).toEqual([]);
	});

	it('sonde positive : deux describedBy échangés entre champs font rougir le rattachement', () => {
		const copie = SOURCE.replace(/'settings-company-address-conflict', 'street'\)/, "'settings-company-address-conflict', 'building')");
		expect(copie).not.toBe(SOURCE);
		expect(malRattaches(copie).length).toBeGreaterThan(0);
	});

	it('sonde positive : un describedBy retiré d’une copie de la source fait rougir la garde', () => {
		const copie = SOURCE.replace(/describedBy\([^)]*'settings-company-ide-conflict',\s*'ideNumber'\s*\)/, 'undefined');
		expect(copie).not.toBe(SOURCE);
		expect(sansDescribedBy(copie)).toEqual(['settings-company-ide-conflict/ideNumber']);
	});
});
