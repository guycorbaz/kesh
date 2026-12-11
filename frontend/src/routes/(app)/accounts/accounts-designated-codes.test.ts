// Story 94-1 (#1825, D5) — chaque code de réglage désigné que l'API rend a son `case` dans
// `designatedSettingLabel` : un onzième réglage sans libellé s'afficherait brut (`dunningFeeIncome`
// l'a été). La source de vérité est en Rust (`DESIGNATED_ACCOUNT_COLUMNS`, `DUNNING_FEE_INCOME_CODE`) :
// le test la lit comme du texte, de même que le `.svelte` (fonction locale, non exportée).

import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ici = dirname(fileURLToPath(import.meta.url));
const RUST = resolve(
	ici,
	'../../../../../crates/kesh-db/src/repositories/company_invoice_settings.rs'
);

function codesRust(): string[] {
	const src = readFileSync(RUST, 'utf-8');
	const colonnes = [...src.matchAll(/\("default_\w+_account_id",\s*"(\w+)"\)/g)].map((m) => m[1]);
	const frais = /DUNNING_FEE_INCOME_CODE:\s*&str\s*=\s*"(\w+)"/.exec(src)?.[1];
	return frais ? [...colonnes, frais] : colonnes;
}

function casesSvelte(): string[] {
	const src = readFileSync(resolve(ici, '+page.svelte'), 'utf-8');
	const debut = src.indexOf('function designatedSettingLabel');
	expect(debut, 'fonction designatedSettingLabel introuvable').toBeGreaterThan(-1);
	const fin = src.indexOf('default:', debut);
	return [...src.slice(debut, fin).matchAll(/case '(\w+)':/g)].map((m) => m[1]);
}

describe('accounts — codes des réglages désignés (Story 94-1, #1825)', () => {
	it('sonde positive : les deux extractions trouvent les onze codes', () => {
		expect(codesRust()).toHaveLength(11);
		expect(casesSvelte()).toHaveLength(11);
	});

	it('chaque code du Rust a son case, et réciproquement', () => {
		expect([...casesSvelte()].sort()).toEqual([...codesRust()].sort());
	});
});
