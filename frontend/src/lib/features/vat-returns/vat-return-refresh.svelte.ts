/**
 * Story tva4b-5 (C-5-17, Dev Notes « Séquence », point 3) — le signal « ce décompte a changé » que
 * se partagent les panneaux de comptabilisation et de paiement d'un même décompte.
 *
 * Comptabiliser, annuler la comptabilisation et enregistrer la référence et le montant
 * incrémentent la même `version` du décompte : après le geste de l'un, l'autre doit relire, sans
 * quoi son prochain envoi rendrait `409 OPTIMISTIC_LOCK_CONFLICT`. Le `{#key}` de
 * `VatFilingSection` ne couvre ni la concordance annuelle ni la vue d'une version passée : plutôt
 * qu'un jeton tenu par chacun des trois hôtes, un compteur par décompte, que chaque panneau lit
 * dans son `$effect` de lecture et qu'il incrémente après un geste réussi (ou une issue inconnue).
 * Aucune boucle : une lecture ne l'incrémente jamais.
 */

const tours = $state<Record<number, number>>({});

/** Le compteur du décompte `id` (0 avant tout geste) ; lu dans un `$effect`, il le rend réactif. */
export function vatReturnRefreshTick(id: number): number {
	return tours[id] ?? 0;
}

/** Signale qu'un geste a changé le décompte `id` : ses panneaux se relisent. */
export function signalVatReturnChanged(id: number): void {
	tours[id] = (tours[id] ?? 0) + 1;
}
