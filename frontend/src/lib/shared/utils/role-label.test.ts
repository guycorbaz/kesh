// Story 76-1 (#1818) — le libellé d'un rôle suit la langue de l'interface.
//
// Le mock de `i18nMsg` lit une table mutable, vide à l'import du module : un libellé calculé à
// l'import (constante) figerait le repli français ; le test remplit la table APRÈS l'import.
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const table = vi.hoisted(() => ({ messages: {} as Record<string, string>, marque: false }));
vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (key: string, fallback: string) =>
		table.marque ? `⟦${key}⟧` : (table.messages[key] ?? fallback),
}));

import { ROLE_OPTIONS, userRoleLabel } from './role-label';

beforeEach(() => {
	table.messages = {};
	table.marque = false;
});

describe('userRoleLabel (#1818)', () => {
	it('ROLE_OPTIONS ne porte que les trois valeurs brutes', () => {
		expect([...ROLE_OPTIONS]).toEqual(['Admin', 'Comptable', 'Consultation']);
	});

	it('chaque rôle passe par sa clé layout-role-*', () => {
		table.marque = true;
		expect(userRoleLabel('Admin')).toBe('⟦layout-role-admin⟧');
		expect(userRoleLabel('Comptable')).toBe('⟦layout-role-comptable⟧');
		expect(userRoleLabel('Consultation')).toBe('⟦layout-role-consultation⟧');
	});

	it('le libellé suit un catalogue chargé après l’import du module', () => {
		expect(userRoleLabel('Comptable')).toBe('Comptable');
		table.messages['layout-role-comptable'] = 'Buchhalter';
		expect(userRoleLabel('Comptable')).toBe('Buchhalter');
	});

	it('un rôle inconnu se rend brut', () => {
		expect(userRoleLabel('Inconnu')).toBe('Inconnu');
	});

	it('les quatre catalogues portent les trois clés', () => {
		for (const loc of ['fr-CH', 'de-CH', 'en-CH', 'it-CH']) {
			const ftl = readFileSync(
				resolve(__dirname, `../../../../../crates/kesh-i18n/locales/${loc}/messages.ftl`),
				'utf8',
			);
			for (const k of ['admin', 'comptable', 'consultation']) {
				expect(ftl, `${loc} ${k}`).toMatch(new RegExp(`^layout-role-${k} =`, 'm'));
			}
		}
	});
});
