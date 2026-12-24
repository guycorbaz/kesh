/**
 * Story tva1-2b (#395, AC-8) — inventaire des sites qui CHARGENT les taux de TVA.
 *
 * Liste close des fichiers de `src/` (hors `*.test.ts`) qui **appellent** `listVatRates(` ou
 * `getVatRates(` — un appel, non une définition (`function getVatRates(`), commentaires
 * retirés (le chargeur et les formulaires nomment ces fonctions dans leurs commentaires).
 * Un fichier neuf qui charge les taux rougit : il doit dire s'il charge pour un document
 * daté. Et, dans les fichiers qui chargent pour un **document daté** (le chargeur daté et les
 * deux pages de facture fournisseur), **chaque** appel porte un argument — un appel vide y
 * ramènerait la liste non datée sans que la liste des fichiers le voie. Le chargeur daté
 * n'a qu'un appel, `lancer(cle)`. Les formulaires datés (`InvoiceForm`,
 * `SupplierInvoiceForm`) passent par le chargeur : un appel direct dans l'un d'eux rougit.
 * (Story 82-1b : l'Assistant TVA ne charge plus de taux, il a quitté la liste.)
 *
 * Angles morts assumés (revue P1, L-3) : la garde lit du texte. Elle ne voit ni un appel par
 * alias (`const f = getVatRates; f()`), ni un `getVatRates(undefined)` écrit dans une page
 * datée (un argument est présent, sa valeur n'est pas lue), et le retrait des commentaires
 * `//…` retire aussi le texte d'une chaîne qui en contient. La relecture couvre ces trois cas.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative, sep } from 'node:path';

const RACINE = 'src';

/** Les fichiers qui appellent le chargement des taux, et s'ils chargent pour une date. */
const SITES: Record<string, 'date' | 'sans-date'> = {
	// Le store : `listVatRates(false, date)` — la date, ou `undefined` pour la liste par défaut.
	'src/lib/features/vat-rates/vat-rates.store.svelte.ts': 'sans-date',
	// Le chargeur daté des deux formulaires datés : un seul appel, `getVatRates(cle)`.
	'src/lib/features/vat-rates/vat-rates-at-date.svelte.ts': 'date',
	// Pages de facture fournisseur : la liste de la date initiale du formulaire.
	'src/routes/(app)/supplier-invoices/new/+page.svelte': 'date',
	'src/routes/(app)/supplier-invoices/[id]/edit/+page.svelte': 'date',
	// Articles : la liste par défaut (taux non échus), sans date (AC-4).
	'src/routes/(app)/products/+page.svelte': 'sans-date',
	// Fiches de bail (Story 80-1b, reprise de main v0.29.0) : la liste par défaut (taux non
	// échus), sans date — la portée que le serveur contrôle (`LEASE_VAT_RATE_INVALID`).
	'src/lib/features/leases/LeaseForm.svelte': 'sans-date',
	'src/routes/(app)/leases/+page.svelte': 'sans-date',
	// Écrans d'administration : l'historique complet (`listVatRates(true)`).
	'src/routes/(app)/settings/vat-rates/+page.svelte': 'sans-date',
	'src/routes/(app)/settings/vat-codes/+page.svelte': 'sans-date',
};

/** Les formulaires datés : aucun appel direct, ils passent par le chargeur. */
const FORMULAIRES_DATES = [
	'src/lib/components/invoices/InvoiceForm.svelte',
	'src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte',
];

function fichiers(dir: string): string[] {
	const out: string[] = [];
	for (const e of readdirSync(dir, { withFileTypes: true })) {
		const p = join(dir, e.name);
		if (e.isDirectory()) out.push(...fichiers(p));
		else if (/\.(ts|svelte)$/.test(e.name) && !/\.test\.ts$/.test(e.name)) out.push(p);
	}
	return out;
}

/** Le source sans commentaires (`/* *\/`, `<!-- -->`, `//` hors `://`). */
function sansCommentaires(src: string): string {
	return src
		.replace(/\/\*[\s\S]*?\*\//g, '')
		.replace(/<!--[\s\S]*?-->/g, '')
		.replace(/(^|[^:])\/\/.*$/gm, '$1');
}

/** Les arguments (texte brut) de chaque APPEL de `listVatRates(` / `getVatRates(`. */
function appels(src: string): string[] {
	const code = sansCommentaires(src);
	const out: string[] = [];
	for (const m of code.matchAll(/\b(listVatRates|getVatRates)\s*\(/g)) {
		const avant = code.slice(Math.max(0, m.index! - 20), m.index!);
		if (/function\s*$/.test(avant)) continue; // une définition, non un appel
		let i = m.index! + m[0].length;
		let profondeur = 1;
		const debut = i;
		while (i < code.length && profondeur > 0) {
			if (code[i] === '(') profondeur++;
			else if (code[i] === ')') profondeur--;
			i++;
		}
		out.push(code.slice(debut, i - 1).trim());
	}
	return out;
}

const relatif = (p: string) => relative('.', p).split(sep).join('/');

describe('sondes de la garde (tva1-2b, AC-8)', () => {
	it('une définition n’est pas un appel ; un commentaire non plus', () => {
		expect(appels('export async function getVatRates(date?: string) {}')).toEqual([]);
		expect(appels('// getVatRates()\n/* listVatRates() */\n<!-- getVatRates() -->')).toEqual([]);
		expect(appels("const u = 'http://x'; getVatRates(d)")).toEqual(['d']);
		expect(appels('listVatRates(true)')).toEqual(['true']);
		expect(appels('getVatRates()')).toEqual(['']);
	});
});

describe('inventaire des sites qui chargent les taux (tva1-2b, AC-8)', () => {
	const sources = new Map(fichiers(RACINE).map((f) => [relatif(f), readFileSync(f, 'utf8')]));

	it('la liste des fichiers appelants est close', () => {
		const trouves = [...sources].filter(([, s]) => appels(s).length > 0).map(([f]) => f).sort();
		expect(trouves).toEqual(Object.keys(SITES).sort());
	});

	it('les formulaires datés n’appellent pas le store : ils passent par le chargeur', () => {
		for (const f of FORMULAIRES_DATES) {
			const s = sources.get(f);
			expect(s, `${f} introuvable`).toBeDefined();
			expect(appels(s!), f).toEqual([]);
			expect(s, f).toContain('TauxALaDate');
		}
	});

	it('dans les fichiers datés, chaque appel porte un argument ; le chargeur n’en a qu’un', () => {
		for (const [f, nature] of Object.entries(SITES)) {
			if (nature !== 'date') continue;
			const args = appels(sources.get(f)!);
			expect(args.length, f).toBeGreaterThan(0);
			for (const a of args) expect(a, `${f} : appel sans argument`).not.toBe('');
		}
		expect(appels(sources.get('src/lib/features/vat-rates/vat-rates-at-date.svelte.ts')!)).toEqual([
			'cle',
		]);
	});
});
