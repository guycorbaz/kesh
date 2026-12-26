// Story 87-5b (T-5) — la référence d'un acompte, l'adresse de l'écran ; aucun libellé de statut dans
// le dossier (statuts de l'Epic 104, `expected` de 87-4).

import { describe, expect, it, vi } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, unknown>) =>
		args ? fallback.replace(/\{ *\$(\w+) *\}/g, (_x, k: string) => String(args[k] ?? '')) : fallback,
}));

import { vatInstalmentRefLabel, vatInstalmentsHref } from './vat-instalments-labels';

describe('vatInstalmentRefLabel', () => {
	it('« 2027 n° 2 — échéance 30.08.2027 »', () => {
		expect(vatInstalmentRefLabel({ year: 2027, sequence: 2, dueDate: '2027-08-30' })).toBe('2027 n° 2 — échéance 30.08.2027');
	});
});

describe('vatInstalmentsHref', () => {
	it('année seule, ou avec la ligne à mettre en évidence', () => {
		expect(vatInstalmentsHref(2027)).toBe('/vat/instalments?year=2027');
		expect(vatInstalmentsHref(2027, 7)).toBe('/vat/instalments?year=2027&highlight=7');
		expect(vatInstalmentsHref(2027, null)).toBe('/vat/instalments?year=2027');
	});
});

describe('aucun libellé de statut dans le dossier (C-5b-5)', () => {
	it('aucune clé `*-status-*` ni libellé « Ouvert », « Payé », « En retard », « Attendu » écrit ici', () => {
		const dossier = 'src/lib/features/vat-instalments';
		const sources = readdirSync(dossier).filter((f) => /\.(ts|svelte)$/.test(f) && !f.includes('.test'));
		for (const f of sources) {
			const t = readFileSync(join(dossier, f), 'utf-8');
			expect(t, f).not.toMatch(/'vat-instalments?-status/);
			expect(t, f).not.toMatch(/'(Ouvert|Payé|En retard|Attendu)'/);
		}
	});
});
