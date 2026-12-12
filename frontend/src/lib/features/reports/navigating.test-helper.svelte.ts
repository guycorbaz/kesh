/**
 * Story 56-1 (AC-5) — `navigating` de `$app/state`, réactif, pour les tests de la vue du grand livre : elle
 * attend que `type` soit nul avant de centrer la ligne surlignée. ⚠️ Module de test.
 */
export const navigatingState = $state<{ type: string | null }>({ type: null });
