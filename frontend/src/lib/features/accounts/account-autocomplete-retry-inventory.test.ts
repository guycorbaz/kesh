/**
 * Story 89-8 (#1938, T3) — garde d'inventaire du geste « Réessayer ».
 *
 * Toute balise `<AccountAutocomplete` de `src/` (hors tests) qui passe `loadError=` passe aussi
 * `onRetry=` : un champ en lecture seule sans geste de reprise perdrait la saisie en cours (il
 * faudrait recharger la page). Inversement, une balise sans `loadError=` figure sur la liste
 * fermée ci-dessous : le panneau de règlement (Story 116-4a, plus bas) et les quatre dialogues de rapprochement (trois modales et le panneau de traitement d'un écart, Story 101-9c, dont les comptes viennent de la liste des propositions), dont l'échec de chargement laisse une
 * liste vide silencieuse (angle mort assumé de la fiche 89-8 : aucun identifiant n'y part).
 *
 * Le relais des composants intermédiaires (`JournalEntryForm`, `VatAssistant`,
 * `ConversionAssistant`) est tenu par le typage (`onRetryAccounts` obligatoire), non par ce test.
 * Une sonde positive prouve que la garde VOIT les balises de l'inventaire (quatorze, recomptées ci-dessous).
 *
 * Fusion de la v0.25.0 dans l'Epic 82 (2026-12-07) : `VatAssistant` (Story 82-1b) remplace
 * l'ancien assistant d'achat et en reprend les deux balises (compte, contrepartie), avec
 * `onRetry=` ; les écrans neufs de l'Epic 82 (dialogue des attributs de ligne, codes TVA par
 * défaut, recodage, appariement, revue des prestataires) n'emploient pas `AccountAutocomplete`
 * (recompté à la fusion) : l'inventaire reste de dix balises dans huit fichiers.
 *
 * Fusion de l'Epic 82 dans l'Epic 83 (2026-12-08) : les écrans de l'Epic 83 (formulaire de
 * décompte, concordance, export XML, page `/vat`) ne montent ni `AccountAutocomplete`, ni
 * `JournalEntryForm`, `VatAssistant` ou `ConversionAssistant` (recompté par `grep` sur
 * `src/` à la fusion) : l'inventaire reste de dix balises dans huit fichiers.
 *
 * Story tva4b-5 (2026-12-12) : le dialogue de comptabilisation d'un décompte de TVA
 * (`VatReturnSettleDialog`) monte le compte d'arrondi, avec `loadError=` et `onRetry=` :
 * onze balises dans neuf fichiers, huit avec `loadError`.
 *
 * Fusion de l'Epic 101 dans release/2026-12-18 (2026-12-17) : le panneau de traitement d'un
 * écart (`GapTreatmentPanel`, Story 101-9c) ajoute une balise sans `loadError=` : douze balises
 * dans dix fichiers, huit avec `loadError`, quatre sans.
 *
 * Story 116-4a (#2277, D5) : le panneau de règlement ajoute une balise sans `loadError=`. La liste
 * n'y est pas muette : le panneau dit lui-même, au-dessus des champs, que les comptes n'ont pas pu
 * être lus, avec son *Réessayer* (Story 120-3) ; la partie lue reste offerte, là où `loadError`
 * éteindrait le champ. Quatorze balises dans douze fichiers, neuf avec `loadError`, cinq sans.
 */
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

const ROOT = join(process.cwd(), 'src');

/** Les appelants sans mode dégradé (liste fermée : fichier -> nombre de balises). */
const SANS_LOAD_ERROR: Record<string, number> = {
	'lib/features/invoices/SettleInvoicePanel.svelte': 1,
	'lib/features/reconciliation/ManualMatchModal.svelte': 1,
	'lib/features/reconciliation/TransactionSplitModal.svelte': 1,
	'lib/features/reconciliation/GroupSettlementModal.svelte': 1,
	'lib/features/reconciliation/GapTreatmentPanel.svelte': 1,
};

function walk(dir: string, out: string[] = []): string[] {
	for (const nom of readdirSync(dir)) {
		const p = join(dir, nom);
		if (statSync(p).isDirectory()) walk(p, out);
		else if (p.endsWith('.svelte')) out.push(p);
	}
	return out;
}

/** Les balises ouvrantes `<AccountAutocomplete … />` d'un source, attributs compris. */
export function balises(source: string): string[] {
	return source.match(/<AccountAutocomplete\b[\s\S]*?\/>/g) ?? [];
}

function inventaire(): { fichier: string; balise: string }[] {
	const r: { fichier: string; balise: string }[] = [];
	for (const f of walk(ROOT)) {
		const fichier = relative(ROOT, f).split('\\').join('/');
		if (fichier.endsWith('AccountAutocomplete.svelte')) continue;
		for (const balise of balises(readFileSync(f, 'utf-8'))) r.push({ fichier, balise });
	}
	return r;
}

describe('AccountAutocomplete — inventaire de « Réessayer » (Story 89-8)', () => {
	const tout = inventaire();

	it('sonde positive : la garde voit les quatorze balises (neuf avec loadError, cinq sans)', () => {
		expect(tout.length).toBe(14);
		expect(tout.filter((b) => /\bloadError=/.test(b.balise)).length).toBe(9);
		expect(new Set(tout.map((b) => b.fichier)).size).toBe(12);
	});

	it('toute balise qui passe loadError= passe aussi onRetry=', () => {
		const sansGeste = tout.filter((b) => /\bloadError=/.test(b.balise) && !/\bonRetry=/.test(b.balise));
		expect(sansGeste.map((b) => b.fichier)).toEqual([]);
	});

	it('une balise sans loadError= est sur la liste fermée (rapprochement et règlement)', () => {
		const sans = tout.filter((b) => !/\bloadError=/.test(b.balise));
		const parFichier: Record<string, number> = {};
		for (const b of sans) parFichier[b.fichier] = (parFichier[b.fichier] ?? 0) + 1;
		expect(parFichier).toEqual(SANS_LOAD_ERROR);
	});

	it('la détection voit une balise qui oublie onRetry (preuve que la garde peut rougir)', () => {
		const faux = '<AccountAutocomplete accounts={a} value={v} loadError={e} onSelect={s} />';
		const [b] = balises(faux);
		expect(/\bloadError=/.test(b) && !/\bonRetry=/.test(b)).toBe(true);
	});
});
