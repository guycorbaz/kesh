// @vitest-environment node
/**
 * Inventaire clos des emplois de `Notice` — Story 101-3 (#1987), règle TA7 de la charte.
 *
 * `Notice` est l'avis standard (un seul ton, `erreur`, pour l'instant). Cette garde lit le BALISAGE de
 * chaque `.svelte` de `src/` (par `svelte/compiler` : un `<Notice>` en commentaire ou dans le script ne
 * compte pas) et exige que les fichiers qui l'emploient ÉGALENT `EMPLOIS`, avec leur nombre d'emplois.
 *
 * **La liste ne grandit qu'avec un déploiement voulu** (les autres écrans à erreur de chargement, une
 * issue chacun ; la story de socle S-3 de la charte) : une entrée en plus se justifie en revue.
 *
 * Exemptés : le composant lui-même et `/design-system`, dont la page de référence le montre.
 */
import { describe, expect, it } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { compterComposant } from './gabarit.test-helper';

const RACINE = 'src';

const EXEMPTES = ['lib/components/ui/notice/notice.svelte', 'routes/design-system/+page.svelte'];

/** Les fichiers qui emploient `Notice`, et combien de fois. */
const EMPLOIS: Record<string, number> = {
	// Story 119-3 (#2137) : le second avis de ces deux pages, « le contact du filtre n'a pas pu être lu ».
	'routes/(app)/invoices/+page.svelte': 2,
	'routes/(app)/supplier-invoices/+page.svelte': 1,
	// Story 118-3 (#1358) : l'erreur de chargement, et la création dont la réponse s'est perdue.
	'routes/(app)/contacts/+page.svelte': 2,
	'lib/features/supplier-invoices/SupplierCreatePanel.svelte': 1,
	'routes/(app)/products/+page.svelte': 1,
	'routes/(app)/users/+page.svelte': 1,
	// Story 120-4b (#2134) : le second avis de ces deux pages, « les réglages de la société n'ont pas pu être lus »,
	// et le même avis sur la fiche d'une écriture.
	'routes/(app)/journal-entries/+page.svelte': 2,
	'routes/(app)/journal-entries/[id]/+page.svelte': 1,
	'routes/(app)/accounts/+page.svelte': 2,
	// Story 119-6 (#2135) : le plan, et les comptes bancaires non lus.
	'routes/(app)/accounts/groups/+page.svelte': 2,
	'routes/(app)/settings/fiscal-years/+page.svelte': 1,
	'routes/(app)/invoices/due-dates/+page.svelte': 2,
	// Story 118-1 (#2270) : l'erreur de chargement, et l'envoi dont la réponse s'est perdue ;
	// Story 120-6a (#2274) : le rappel manuel dont la réponse s'est perdue.
	'routes/(app)/invoices/reminders/+page.svelte': 3,
	// Story 118-7 (#2271) : l'envoi par e-mail dont la réponse s'est perdue.
	'routes/(app)/invoices/[id]/+page.svelte': 1,
	'routes/(app)/credit-notes/+page.svelte': 1,
	'routes/(app)/payment-batches/+page.svelte': 2,
	'routes/(app)/supplier-invoices/import/+page.svelte': 1,
	// Story 105-5 (#2125, #2128, #2126) : l'import a deux avis (comptes, imports précédents).
	'routes/(app)/reconciliation/+page.svelte': 1,
	// Story 120-6a (#2279) : la lecture en échec, et le geste (*Accepter*, *Rejeter*) en échec ;
	// Story 116-4b (#2278) : la transaction déjà comptabilisée (ton `attention`).
	'lib/features/reconciliation/ReconciliationProposals.svelte': 3,
	'routes/(app)/bank-import/+page.svelte': 2,
	'routes/(app)/settings/+page.svelte': 1,
	// Story 87-3b : le panneau de transition TVA — refus du geste (gardé jusqu'à fermeture), lecture en
	// erreur, réponse illisible ; ton `attention` (revue P1, L-3) : transition qui ne correspond plus aux
	// réglages, blocages, années antérieures non passées (information) ; le signal de la concordance des différés.
	'lib/features/vat-mode-transition/VatModeTransitionPanel.svelte': 6,
	'lib/features/vat-form/VatDeferredConcordance.svelte': 1,
	// Story 87-7a (AC-8) : la facture a bougé depuis la transition (ton `attention`).
	'lib/features/journal-entries/SettledTransitionNotice.svelte': 1,
	// Story 41-5 (#235) : la liste des pièces, le bandeau « Pièces à rattacher », le dialogue (recherche, refus).
	'lib/features/journal-entries/EntryPieces.svelte': 1,
	'lib/features/journal-entries/UnattachedPieces.svelte': 1,
	'lib/features/journal-entries/AttachPieceDialog.svelte': 2,
	// Story 115-4 (#1609) : une correction détache le PDF d'origine (ton `attention`).
	'lib/features/invoices/ExternalInvoiceDraft.svelte': 1,
	// Story 80-1d (#2219, charte TA7, ME4) : l'erreur de chargement de la liste des baux, et le refus
	// général de la fiche (création et modification), qui remplace le bandeau écrit à la main.
	'routes/(app)/leases/+page.svelte': 2,
	'routes/(app)/leases/[id]/+page.svelte': 2,
	// Story 80-5c : l'état du mois illisible, un geste refusé, un PDF refusé.
	'routes/(app)/leases/invoices/+page.svelte': 3,
	'routes/(app)/leases/new/+page.svelte': 1,
	// Story 80-4c (#223) : les immeubles. L'erreur de lecture de la liste ; celle de la fiche et son
	// avis (refus hors d'un formulaire) ; l'avis des deux formulaires ; le refus d'une suppression.
	'routes/(app)/leases/buildings/+page.svelte': 1,
	'routes/(app)/leases/buildings/[id]/+page.svelte': 2,
	'lib/features/buildings/FormAlert.svelte': 1,
	'lib/features/buildings/DeleteDialog.svelte': 1,
	// Story 80-4c-bis : la lecture des objets en échec, au formulaire du bail et aux filtres de la liste.
	// Story 80-3 (#2242) : l'avis du code TVA du bail (ton `attention`).
	'lib/features/leases/LeaseForm.svelte': 2,
	// Story 120-3 (#2138) : les comptes de la contrepartie n'ont pas pu être lus ; Story 116-4a (#2277) :
	// le refus du serveur.
	'lib/features/invoices/SettleInvoicePanel.svelte': 2,
};

function fichiersSvelte(dir: string): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
		const chemin = join(dir, e.name);
		if (e.isDirectory()) return fichiersSvelte(chemin);
		return e.name.endsWith('.svelte') && !e.name.includes('.test.') ? [chemin] : [];
	});
}

const sources = (): Map<string, string> =>
	new Map(
		fichiersSvelte(RACINE).map((f) => [
			relative(RACINE, f).split(sep).join('/'),
			readFileSync(f, 'utf8'),
		]),
	);

describe('relevé — sonde sur source synthétique', () => {
	it('compte les emplois de Notice, ignore commentaire et script', () => {
		expect(compterComposant('<Notice tone="erreur">x</Notice>', 'Notice')).toBe(1);
		expect(compterComposant('<p>x</p>', 'Notice')).toBe(0);
		expect(compterComposant('<!-- <Notice tone="erreur" /> --><p>x</p>', 'Notice')).toBe(0);
		expect(compterComposant('<script>const s = "<Notice />";</script><p>x</p>', 'Notice')).toBe(0);
	});
});

describe('inventaire clos de Notice', () => {
	it('les fichiers qui emploient Notice égalent la liste close', () => {
		const releve: Record<string, number> = {};
		for (const [chemin, source] of sources()) {
			if (EXEMPTES.includes(chemin)) continue;
			const n = compterComposant(source, 'Notice');
			if (n > 0) releve[chemin] = n;
		}
		expect(
			releve,
			'Notice employé hors de la liste : une entrée en plus se justifie en revue (EMPLOIS)',
		).toEqual(EMPLOIS);
	});

	it('les exemptés existent et /design-system montre Notice', () => {
		const tous = sources();
		for (const e of EXEMPTES) expect(tous.has(e), e).toBe(true);
		expect(compterComposant(tous.get('routes/design-system/+page.svelte') as string, 'Notice')).toBeGreaterThan(0);
	});
});
