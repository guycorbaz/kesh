/**
 * Story 80-4c — un `page` de `$app/state` **réactif**, pour les tests des écrans des immeubles : la
 * liste lit sa case et sa page dans l'adresse, la fiche son identifiant (même modèle que celui des
 * baux). Le simulacre de `goto` réaffecte `pageState.url`.
 *
 * ⚠️ Module de test : il n'est importé que par des `*.test.ts` de ce dossier.
 */
export const pageState = $state({
	url: new URL('http://localhost/leases/buildings'),
	params: { id: '1' } as Record<string, string>
});
