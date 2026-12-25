/**
 * Story 80-1d (#2219) — un `page` de `$app/state` **réactif**, pour les seuls tests de la liste des
 * baux, sur le modèle de `supplier-invoices/page-state.test-helper.svelte.ts` : la liste lit sa case
 * et sa page dans l'adresse par des `$derived`, que seul un état `$state` rejoue. Le simulacre de
 * `goto` **réaffecte** `pageState.url`.
 *
 * ⚠️ Module de test : il n'est importé que par `leases-list-page.test.ts`.
 */
export const pageState = $state({ url: new URL('http://localhost/leases') });
