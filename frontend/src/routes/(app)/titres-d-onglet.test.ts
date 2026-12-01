// Story 71-2a (#1585) — inventaire clos des titres d'onglet : chaque `+page.svelte` sous
// `routes/(app)` pose un `<title` (`<svelte:head>`), ou le tient d'un composant qu'il importe et
// qui le porte. L'inventaire PARCOURT l'arborescence : une page neuve sans titre, ou une
// exception dont le composant perd le sien, le rougit.
import { describe, it, expect } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';

const RACINE = join(process.cwd(), 'src/routes/(app)');

function pages(dossier: string): string[] {
	return readdirSync(dossier, { withFileTypes: true }).flatMap((e) => {
		const chemin = join(dossier, e.name);
		if (e.isDirectory()) return pages(chemin);
		return e.name === '+page.svelte' ? [chemin] : [];
	});
}

/** Pages dont le `<title` vient d'un composant importé (chacune avec ce composant). */
const PAR_COMPOSANT: Record<string, string> = {
	'admin/backup/+page.svelte': 'src/lib/features/admin-backup/AdminBackupPanel.svelte',
	'admin/restore/+page.svelte': 'src/lib/features/admin-restore/AdminRestorePanel.svelte',
	'reconciliation/paypal/+page.svelte': 'src/lib/features/provider/ProviderReviewPage.svelte',
	'reconciliation/stripe/+page.svelte': 'src/lib/features/provider/ProviderReviewPage.svelte',
	'reconciliation/wise/+page.svelte': 'src/lib/features/provider/ProviderReviewPage.svelte',
};

describe('titres d’onglet — chaque page de la coque (app) en pose un (#1585)', () => {
	const toutes = pages(RACINE);

	it('l’inventaire trouve des pages (sonde positive)', () => {
		expect(toutes.length).toBeGreaterThan(40);
	});

	it('chaque +page.svelte porte `<title`, ou son composant d’exception le porte', () => {
		const sans: string[] = [];
		for (const chemin of toutes) {
			const rel = relative(RACINE, chemin);
			const texte = readFileSync(chemin, 'utf-8');
			if (texte.includes('<title')) continue;
			const composant = PAR_COMPOSANT[rel];
			if (composant) {
				const nom = composant.split('/').pop()!.replace('.svelte', '');
				expect(texte, `${rel} doit importer ${nom}`).toContain(nom);
				expect(
					readFileSync(join(process.cwd(), composant), 'utf-8'),
					`${composant} doit porter <title`,
				).toContain('<title');
				continue;
			}
			sans.push(rel);
		}
		expect(sans, 'pages sans <title').toEqual([]);
	});

	it('chaque exception nommée existe encore (pas de liste périmée)', () => {
		const rels = new Set(toutes.map((c) => relative(RACINE, c)));
		for (const rel of Object.keys(PAR_COMPOSANT)) expect(rels.has(rel), rel).toBe(true);
	});
});
