/**
 * Story 80-5c — un `page` de `$app/state` **réactif**, pour les seuls tests des loyers du
 * mois, sur le modèle de `leases/page-state.test-helper.svelte.ts` : l'écran lit son mois
 * et sa page dans l'adresse par des `$derived`, que seul un état `$state` rejoue. Le simulacre de
 * `goto` **réaffecte** `pageState.url`.
 *
 * ⚠️ Module de test : il n'est importé que par `leases-month-page.test.ts`.
 */
export const pageState = $state({ url: new URL('http://localhost/leases/invoices') });
