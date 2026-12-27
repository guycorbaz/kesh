/**
 * Story 85-9 (revue P1, M1) — le libellé d'un taux hors de la date, **rendu par les quatre
 * catalogues** : `libelleTauxHorsDate` passe le nombre seul (`formatSwissRate`), le gabarit de
 * la locale pose « % » (forme de l'Epic 104 : le code n'écrit que le nombre, le gabarit le
 * signe). Le libellé porte donc **un seul** « % », précédé d'une espace : ce test rougit sur
 * « % % » (le code et le gabarit le posent tous deux) comme sur un taux sans « % » (ni l'un ni
 * l'autre). Le pendant serveur est `les_refus_de_taux_hors_vigueur_portent_un_seul_pourcent`
 * (`crates/kesh-api/tests/vat_codes_libelles.rs`).
 *
 * `i18nMsg` est remplacé par une lecture du vrai catalogue de la locale du cas (les autres
 * tests du module passent par le texte de repli).
 */
import { describe, it, expect, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const etat = vi.hoisted(() => ({ catalogue: new Map<string, string>() }));

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (cle: string, repli: string, args?: Record<string, string | number>) => {
		const brut = etat.catalogue.get(cle) ?? repli;
		return args ? brut.replace(/\{\s*\$(\w+)\s*\}/g, (_, k: string) => String(args[k] ?? '')) : brut;
	},
	i18nLocale: () => 'fr-CH',
}));
vi.mock('./vat-rates.store.svelte', () => ({ getVatRates: vi.fn() }));

import { libelleTaux, libelleTauxHorsDate } from './vat-rates-at-date.svelte';

const ici = dirname(fileURLToPath(import.meta.url));
const RACINE_FTL = resolve(ici, '../../../../../crates/kesh-i18n/locales');

function catalogue(locale: string): Map<string, string> {
	const m = new Map<string, string>();
	for (const ligne of readFileSync(join(RACINE_FTL, locale, 'messages.ftl'), 'utf-8').split('\n')) {
		const r = /^([a-z0-9-]+) = (.*)$/.exec(ligne);
		if (r) m.set(r[1], r[2]);
	}
	return m;
}

const CAS: [string, string][] = [
	['fr-CH', '8,1 %'],
	['de-CH', '8.1 %'],
	['it-CH', '8.1 %'],
	['en-CH', '8.1 %'],
];

describe('taux hors de la date — un seul « % », par le gabarit de la locale (85-9, M1)', () => {
	it.each(CAS)('%s : « %s » avec et sans date', (locale, attendu) => {
		etat.catalogue = catalogue(locale);
		expect(etat.catalogue.has('common-vat-rate-option-not-valid-at-date'), locale).toBe(true);
		for (const ecrit of [
			libelleTauxHorsDate('8.10', '2023-05-01', locale),
			libelleTauxHorsDate('8.1000', null, locale),
			libelleTaux('8.10', locale),
		]) {
			expect(ecrit.startsWith(attendu), `${locale} : « ${ecrit} »`).toBe(true);
			expect(ecrit.match(/%/g)?.length ?? 0, `${locale} : « ${ecrit} »`).toBe(1);
		}
		expect(libelleTauxHorsDate('8.10', '2023-05-01', locale)).toContain('01.05.2023');
	});
});
