/**
 * Story 116-4a (#2277) — un `page` de `$app/state` **réactif**, sur le modèle de
 * `journal-entries/[id]/page-state.test-helper.svelte.ts` : SvelteKit garde la page montée d'une facture à
 * l'autre, seul `page.params.id` change, et un objet simple dans `vi.mock` ne rejouerait rien.
 *
 * ⚠️ Module de test : il n'est importé que par `invoice-settle-panel-page.test.ts`.
 */
export const pageState = $state({
	params: { id: '5' } as Record<string, string>,
	url: new URL('http://localhost/invoices/5'),
});
