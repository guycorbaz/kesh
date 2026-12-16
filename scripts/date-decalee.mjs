// Story 107-1 (#1125, D7) — outil de test : décale l'horloge `Date` de Node sur l'instant de
// KESH_TEST_INSTANT_JS (RFC 3339, par exemple 2027-01-04T10:00:00Z), le temps continuant de s'écouler.
//
// Usage (depuis frontend/, chemin ABSOLU du fichier, sous mem-guard) :
//   KESH_TEST_INSTANT_JS=2027-01-04T10:00:00Z \
//     NODE_OPTIONS="--import $PWD/../scripts/date-decalee.mjs" npm run test:unit
// Hérité par les processus de Vitest (pool forks). Sans la variable, ce fichier ne fait rien.
//
// Limites : un test qui arrête lui-même l'horloge (`vi.useFakeTimers()`, `vi.setSystemTime`,
// `pinClock`) la remplace et ne dépend pas de ce décalage ; seule `Date` est décalée, ni
// `performance.now()` ni le fuseau. Vitest ne lit pas KESH_TEST_INSTANT (variable des tests Rust).
// Recette annuelle : docs/testing.md § « Les tests dans une autre année ».
const cible = process.env.KESH_TEST_INSTANT_JS;
if (cible) {
  const RealDate = Date;
  const decalage = RealDate.parse(cible) - RealDate.now();
  if (Number.isNaN(decalage)) throw new Error(`KESH_TEST_INSTANT_JS invalide : ${cible}`);
  class DateDecalee extends RealDate {
    constructor(...args) {
      if (args.length === 0) super(RealDate.now() + decalage);
      else super(...args);
    }
    static now() {
      return RealDate.now() + decalage;
    }
  }
  globalThis.Date = DateDecalee;
}
