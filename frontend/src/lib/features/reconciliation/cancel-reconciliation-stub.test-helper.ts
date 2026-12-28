/**
 * Story 87-6c (AC-8) — la réponse que rend `CancelReconciliationDialogStub.test.svelte` à son
 * parent : `undefined` par défaut (le comportement d'avant), sinon celle qu'un test a posée.
 */
import type { CancelReconciliationResponse } from './reconciliation.types';

let resultat: CancelReconciliationResponse | undefined;

/** Pose la réponse du prochain succès du remplaçant ; `undefined` la retire. */
export function poserResultatDuStub(r: CancelReconciliationResponse | undefined): void {
	resultat = r;
}

/** La réponse posée, ou `undefined`. */
export function resultatDuStub(): CancelReconciliationResponse | undefined {
	return resultat;
}
