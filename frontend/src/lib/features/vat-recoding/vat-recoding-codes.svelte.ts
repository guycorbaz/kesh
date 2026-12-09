/**
 * Story 82-3c (AC-1 bis, C-82-3c-14) — **`CodesParDate`** : la table des chargeurs
 * `CodesALaDate` de 81-1d **par date d'écriture**, tenue par la coque de l'écran et partagée
 * par ses onglets (82-4b la réemploie pour ses libellés de code).
 *
 * Le chargeur de 81-1d ne tient qu'**une** date à la fois : c'est cette table, non le chargeur,
 * qui garantit **un appel par date**. Elle vit autant que l'écran (une page déjà vue ne relit
 * rien) ; la session porte la société (AC-11).
 *
 * ⚠️ **Table non réactive** (un `Map` ordinaire) : `pour` s'appelle depuis le script ou un
 * `$derived`, jamais sous une écriture d'état réactif. Le chargeur lit son propre état sous
 * `untrack` (`vat-codes-at-date.svelte.ts`) : l'appeler depuis un `$derived` ne crée pas de
 * boucle ; ce sont ses champs `$state` (`etat`, `liste`) que le rendu lit.
 */

import { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';

/** La table des chargeurs datés des codes TVA, un par date d'écriture. */
export class CodesParDate {
	#chargeurs = new Map<string, CodesALaDate>();

	/**
	 * Le chargeur de `date` : créé et lancé (`charger(date)`) à sa première demande, puis
	 * toujours le même.
	 */
	pour(date: string): CodesALaDate {
		let c = this.#chargeurs.get(date);
		if (!c) {
			c = new CodesALaDate();
			this.#chargeurs.set(date, c);
			void c.charger(date);
		}
		return c;
	}

	/**
	 * Relance le chargement de `date` après un échec. ⚠️ Pas `recharger()` du chargeur : sans
	 * liste reçue, il relance à la date du jour de Zurich (`vat-codes-at-date.svelte.ts`), non à
	 * celle de l'écriture ; `charger(date)` relance bien sa date, puisque rien n'est ni reçu ni
	 * en vol (écart à la fiche, écrit au Change Log).
	 */
	reessayer(date: string): void {
		void this.pour(date).charger(date);
	}

	/** Le nombre de dates demandées (mesure du rendu d'une page, Dev Notes). */
	get taille(): number {
		return this.#chargeurs.size;
	}
}
