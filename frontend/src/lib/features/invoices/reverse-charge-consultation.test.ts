// Story 85-6b2 (revue de code P1, M1 ; reprise de main v0.27.0) — la case « autoliquidation par
// le preneur » n'est jamais montrée au rôle Consultation, ni en création ni en modification.
//
// La preuve tient en trois points, chacun vérifié ici, sans dupliquer la garde de la story 101-2
// (#1986) :
//  1. la case n'existe que dans `InvoiceForm.svelte` (ses `data-testid` n'apparaissent nulle
//     part ailleurs sous `src/routes` ni `src/lib`) ;
//  2. les seules pages qui rendent `InvoiceForm` sont `/invoices/new` et `/invoices/[id]/edit` ;
//  3. le `load()` de ces deux pages renvoie le rôle Consultation à la liste des factures, avant
//     tout rendu.
import { describe, it, expect, vi, afterEach } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

vi.mock('$app/environment', () => ({ browser: true }));

import { authState } from '$lib/app/stores/auth.svelte';

const FORMULAIRE = join('src', 'lib', 'components', 'invoices', 'InvoiceForm.svelte');
const PAGES = [
	join('src', 'routes', '(app)', 'invoices', 'new', '+page.svelte'),
	join('src', 'routes', '(app)', 'invoices', '[id]', 'edit', '+page.svelte')
];

/** Les fichiers `.svelte` sous `rep`, récursivement. */
function sources(rep: string): string[] {
	const out: string[] = [];
	for (const e of readdirSync(rep, { withFileTypes: true })) {
		const chemin = join(rep, e.name);
		if (e.isDirectory()) out.push(...sources(chemin));
		else if (e.name.endsWith('.svelte')) out.push(chemin);
	}
	return out;
}

afterEach(async () => {
	await authState.logout();
});

describe('85-6b2 — la case d’autoliquidation et le rôle Consultation', () => {
	it('la case n’existe que dans InvoiceForm.svelte', () => {
		const porteurs = [...sources('src/routes'), ...sources('src/lib')].filter((f) =>
			/data-testid="invoice-reverse-charge(?:-block)?"/.test(readFileSync(f, 'utf-8'))
		);
		expect(porteurs).toEqual([FORMULAIRE]);
	}, 30_000);

	it('seules /invoices/new et /invoices/[id]/edit rendent InvoiceForm', () => {
		const pages = sources('src/routes').filter((f) =>
			/import\s+InvoiceForm\s+from\s+'\$lib\/components\/invoices\/InvoiceForm\.svelte'/.test(
				readFileSync(f, 'utf-8')
			)
		);
		expect(pages.sort()).toEqual([...PAGES].sort());
	}, 30_000);

	for (const [nom, module] of [
		['création (/invoices/new)', () => import('../../../routes/(app)/invoices/new/+page')],
		['modification (/invoices/[id]/edit)', () => import('../../../routes/(app)/invoices/[id]/edit/+page')]
	] as const) {
		it(`${nom} : Consultation est renvoyé à la liste avant tout rendu`, async () => {
			authState.login({ userId: '1', username: 'c', role: 'Consultation', expiresIn: 3600 });
			const { load } = await module();
			try {
				(load as () => unknown)();
				expect.unreachable('redirection attendue');
			} catch (err: unknown) {
				const e = err as { status: number; location: string };
				expect(e.status).toBe(302);
				expect(e.location).toBe('/invoices');
			}
		});
	}
});
