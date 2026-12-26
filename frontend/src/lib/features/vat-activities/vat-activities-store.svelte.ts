/**
 * Story 86-2 (C-2-4) — **le magasin des activités de la société**, à instance partagée.
 *
 * `vat-codes` ne rend que l'`activityId` d'un code : l'activité (numéro, libellé, état) se lit
 * ici, par `parId(id)`. Le sélecteur de code, le libellé en lecture seule, la colonne de la page
 * des codes et l'écran des activités le lisent ; 86-3 aussi (avertissements de saisie).
 *
 * - `charger()` : un seul `GET /vat-activities?includeInactive=true` en vol ou en cache ;
 * - `recharger()` : relecture forcée — appelée après **tout geste qui écrit une activité**, et au
 *   montage des écrans qui **montrent** les activités (la section, la page des codes) ;
 * - `parId(id)` : l'activité entière, ou `undefined` (introuvable, ou magasin pas encore chargé :
 *   l'écran rend alors le code sans son activité, sans erreur) ;
 * - `reinitialiserActivites()` : vide le cache et invalide un chargement en vol (compteur de
 *   génération, patron de `resetVatRatesCache`) — appelée à **chaque changement d'identité**
 *   (`auth.svelte.ts`, `viderCachesDeSociete()`) et en tête des tests qui touchent le magasin.
 *
 * Lisible par tous les rôles (lecture ouverte, 86-1b AC-4).
 */

import { SvelteMap } from 'svelte/reactivity';
import { listVatActivities } from './vat-activities.api';
import type { VatActivity } from './vat-activities.types';

/** Les activités lues, par identifiant (réactif : un libellé se recalcule au chargement). */
const parIdentifiant = new SvelteMap<number, VatActivity>();
let charge = false;
let enVol: Promise<VatActivity[]> | null = null;
let generation = 0;
/** Le dernier chargement a échoué (réactif : les écrans le signalent ; revue de code P1, L6). */
let echec = $state(false);

/** Numéro de la dernière lecture lancée : seule elle pose ou lève l'échec (revue de code P2, L1). */
let derniereLecture = 0;

function lire(): Promise<VatActivity[]> {
	const g = generation;
	const n = ++derniereLecture;
	// `new Promise` : une levée synchrone de l'appel devient un rejet, jamais une exception.
	const p = new Promise<VatActivity[]>((resolve) => resolve(listVatActivities()))
		.then((liste) => {
			if (g === generation) {
				parIdentifiant.clear();
				for (const a of liste) parIdentifiant.set(a.id, a);
				charge = true;
				if (n === derniereLecture) echec = false;
			}
			return liste;
		})
		.catch((e: unknown) => {
			if (g === generation && n === derniereLecture) echec = true;
			throw e;
		})
		.finally(() => {
			if (enVol === p) enVol = null;
		});
	enVol = p;
	return p;
}

export const ActivitesDeLaSociete = {
	/** Le résultat gardé, ou un seul `GET` partagé. */
	charger(): Promise<VatActivity[]> {
		if (enVol) return enVol;
		if (charge) return Promise.resolve([...parIdentifiant.values()]);
		return lire();
	},
	/** Relecture forcée (après une écriture, ou au montage d'un écran qui montre les activités). */
	recharger(): Promise<VatActivity[]> {
		return lire();
	},
	/** L'activité `id`, ou `undefined`. */
	parId(id: number): VatActivity | undefined {
		return parIdentifiant.get(id);
	},
	/**
	 * Vrai si le dernier chargement a échoué : un code d'activité s'affiche alors sans son activité,
	 * et l'écran le signale ; le chargement suivant (`charger()`) retente.
	 */
	enEchec(): boolean {
		return echec;
	},
	/** Les activités lues (vide avant le chargement), triées par numéro. */
	toutes(): VatActivity[] {
		return [...parIdentifiant.values()].sort((a, b) =>
			a.activityNumber < b.activityNumber ? -1 : a.activityNumber > b.activityNumber ? 1 : 0,
		);
	},
};

/** Vide le cache ; un chargement en vol ne le remplira pas. */
export function reinitialiserActivites(): void {
	generation += 1;
	parIdentifiant.clear();
	charge = false;
	enVol = null;
	echec = false;
}
