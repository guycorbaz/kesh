/**
 * Story 81-1d (#394, AC-2, C-1d-4) — le **chargeur daté** des codes TVA, au patron de
 * `TauxALaDate` (`features/vat-rates/vat-rates-at-date.svelte.ts`) : la liste de
 * `GET /vat-codes?includeInactive=true&date=`, chaque code avec son taux et son chiffre à la
 * date (`atDate`), que le sélecteur affiche sans rien calculer.
 *
 * État : `etat` (`loading` : aucune liste reçue ; `error` : aucune liste reçue, le dernier
 * chargement a échoué ; `loaded` : une liste reçue) et `dernierEchec` (un rechargement a
 * échoué sous une liste affichée, qui reste, à sa date).
 *
 * Trois entrées, **un seul site d'appel** (`#lancer`, compteur de séquence : une réponse
 * périmée est ignorée) :
 *
 * - `charger(date)` : seulement pour une date stockable ; **un seul appel par date** — la
 *   date de la liste reçue, ou celle du chargement en vol, ne relance rien (`listVatCodes`
 *   n'a pas le cache du store des taux) ;
 * - `chargerParDefaut()` : à la date du jour de Zurich (`todayInZurich`), seulement si aucune
 *   liste n'est reçue ni en vol. **Écart voulu au patron** : `TauxALaDate` charge alors la
 *   liste sans date ; ici, sans date, aucun `atDate` ni taux au libellé ;
 * - `recharger()` : relance à la date demandée en dernier (celle du chargement en vol, sinon
 *   celle de la liste affichée, sinon Zurich), même déjà
 *   chargée — le seul moyen de relire la liste après un enregistrement (C-1d-13).
 *
 * Un changement de date ne touche jamais la valeur choisie d'un sélecteur : seul le libellé
 * se recalcule. ⚠️ Un `$effect` qui appelle `charger(date)` ne lit que `date` : les méthodes
 * lisent l'état sous `untrack`.
 */

import { untrack } from 'svelte';
import { estDateStockable } from '$lib/shared/utils/date-filtre';
import { todayInZurich } from '$lib/shared/utils/local-date';
import { listVatCodes } from './vat-codes.api';
import type { VatCodeResponse } from './vat-codes.types';

/** État du chargeur daté (voir l'en-tête du module). */
export type EtatCodesALaDate = 'loading' | 'error' | 'loaded';

/** Chargeur daté des codes TVA : une instance par écran. */
export class CodesALaDate {
	/** La liste affichée (dernière reçue), avec `atDate`. */
	liste = $state<VatCodeResponse[]>([]);
	/** La date de la liste affichée ; `null` avant toute liste. */
	date = $state<string | null>(null);
	/** Voir `EtatCodesALaDate`. */
	etat = $state<EtatCodesALaDate>('loading');
	/** Vrai quand le dernier rechargement a échoué alors qu'une liste restait affichée. */
	dernierEchec = $state(false);

	#seq = 0;
	/** La date du chargement le plus récent encore en vol, ou `null`. Non réactif. */
	#enVol: string | null = null;

	/**
	 * Charge la liste de `date` si elle est stockable et n'est ni chargée ni en vol. Rend la
	 * promesse du chargement lancé (Story 81-5a : le formulaire d'écriture l'attend à
	 * l'envoi), `null` si rien n'est lancé.
	 */
	charger(date: string | null | undefined): Promise<void> | null {
		if (!estDateStockable(date)) return null;
		return untrack(() => {
			const dejaLa = this.#enVol !== null ? this.#enVol === date : this.etat === 'loaded' && this.date === date;
			return dejaLa ? null : this.#lancer(date);
		});
	}

	/** Charge la liste du jour (Zurich), seulement si aucune liste n'est reçue ni en vol. */
	chargerParDefaut(): void {
		untrack(() => {
			if (this.etat === 'loaded' || this.#enVol !== null) return;
			this.#lancer(todayInZurich());
		});
	}

	/** Relit la liste à la date demandée (celle en vol, sinon l'affichée, sinon Zurich), même déjà chargée. */
	recharger(): void {
		untrack(() => this.#lancer(this.#enVol ?? this.date ?? todayInZurich()));
	}

	/** L'unique site d'appel. */
	#lancer(date: string): Promise<void> {
		const seq = ++this.#seq;
		this.#enVol = date;
		if (this.etat !== 'loaded') this.etat = 'loading';
		return listVatCodes(date).then(
			(codes) => {
				if (seq !== this.#seq) return;
				this.#enVol = null;
				this.liste = codes;
				this.date = date;
				this.etat = 'loaded';
				this.dernierEchec = false;
			},
			() => {
				if (seq !== this.#seq) return;
				this.#enVol = null;
				if (this.etat === 'loaded') this.dernierEchec = true;
				else this.etat = 'error';
			},
		);
	}
}
