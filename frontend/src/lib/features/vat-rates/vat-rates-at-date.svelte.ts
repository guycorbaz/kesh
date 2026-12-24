/**
 * Story tva1-2b (#395, AC-1, C-2-16) — le **chargeur daté** des listes de taux, une fois pour
 * les deux formulaires datés : facture client (`InvoiceForm`) et facture fournisseur
 * (`SupplierInvoiceForm`). L'Assistant TVA ne charge plus de taux depuis la Story 82-1b.
 *
 * Il porte la liste affichée et sa date (`null` pour la liste par défaut), et l'état :
 *
 * - `loading` : aucune liste encore reçue (premier chargement en vol, ou rien de lancé) ;
 * - `error` : aucune liste reçue, le dernier chargement a échoué ;
 * - `loaded` : une liste reçue, **éventuellement vide** (une date sans aucun taux valide).
 *
 * Deux entrées :
 *
 * - `charger(date)` ne part que pour une date que le serveur accepte (`estDateStockable`) :
 *   une date incomplète pendant la frappe, ou vidée, ne change rien — la liste affichée
 *   reste, à sa propre date ;
 * - `chargerParDefaut()` ne part que si aucune liste n'a encore été reçue et qu'aucun
 *   chargement daté n'est en vol : elle ne remplace jamais une liste affichée.
 *
 * Les deux passent par **un seul site d'appel** du store (`lancer`). Une réponse périmée est
 * ignorée (compteur de séquence, patron `reloadSeq`). Un rechargement qui échoue garde la
 * liste affichée et sa date ; l'échec n'est signalé que par `dernierEchec`.
 *
 * ⚠️ Un `$effect` qui appelle `charger(date)` ne doit lire que `date` : les deux méthodes
 * lisent l'état du chargeur sous `untrack`, sans quoi l'effet se re-déclencherait à chaque
 * changement d'état (et `chargerParDefaut` relancerait en boucle après un échec).
 *
 * Le store s'importe par son fichier (`./vat-rates.store.svelte`), non par l'index : les
 * tests des formulaires moquent ce chemin-là.
 */

import { untrack } from 'svelte';
import { getVatRates } from './vat-rates.store.svelte';
import { distinctVatRates } from './vat-rates.distinct';
import type { VatRateResponse } from './vat-rates.types';
import { estDateStockable } from '$lib/shared/utils/date-filtre';
import { formatSwissDate } from '$lib/shared/utils/swiss-date';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { formatSwissRate } from '$lib/shared/utils/amount-format';

/** État du chargeur daté (voir l'en-tête du module). */
export type EtatTauxALaDate = 'loading' | 'error' | 'loaded';

/** Chargeur daté des taux : une instance par formulaire. */
export class TauxALaDate {
	/** La liste affichée (dernière reçue). */
	liste = $state<VatRateResponse[]>([]);
	/** La date de la liste affichée ; `null` pour la liste par défaut ou avant toute liste. */
	date = $state<string | null>(null);
	/** Voir `EtatTauxALaDate`. */
	etat = $state<EtatTauxALaDate>('loading');
	/** Vrai quand le dernier rechargement a échoué alors qu'une liste restait affichée. */
	dernierEchec = $state(false);
	/** Les valeurs de la liste affichée, une fois chacune (`distinctVatRates`). */
	valeurs = $derived(distinctVatRates(this.liste).map((r) => r.rate));

	#seq = 0;
	/** Nature du chargement le plus récent encore en vol, ou `null`. Non réactif. */
	#enVol: 'date' | 'defaut' | null = null;

	/** Une liste initiale fournie par l'appelant (page fournisseur) se pose avec sa date. */
	constructor(initiale?: { liste: VatRateResponse[]; date: string | null }) {
		if (initiale) {
			this.liste = initiale.liste;
			this.date = initiale.date;
			this.etat = 'loaded';
		}
	}

	/** Charge la liste de `date` si c'est une date que le serveur accepte ; sinon rien. */
	charger(date: string | null | undefined): void {
		if (!estDateStockable(date)) return;
		// Même date que la liste affichée : le chargement part quand même (servi par le cache
		// du store) — au montage du formulaire fournisseur, une liste initiale posée à une
		// autre date que celle de la page se resynchronise ainsi (validation P2, L-7).
		untrack(() => this.#lancer(date));
	}

	/** Charge la liste par défaut, seulement si aucune liste n'a encore été reçue. */
	chargerParDefaut(): void {
		untrack(() => {
			if (this.etat === 'loaded' || this.#enVol !== null) return;
			this.#lancer(undefined);
		});
	}

	/** L'unique site d'appel du store : `cle` est la date, ou `undefined` (liste par défaut). */
	#lancer(cle: string | undefined): void {
		const seq = ++this.#seq;
		this.#enVol = cle === undefined ? 'defaut' : 'date';
		if (this.etat !== 'loaded') this.etat = 'loading';
		getVatRates(cle).then(
			(rates) => {
				if (seq !== this.#seq) return;
				this.#enVol = null;
				this.liste = rates;
				this.date = cle ?? null;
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

/**
 * Story 85-4b (AC-18) — **le taux seul**, tel que l'écran l'écrit : le nombre par
 * `formatSwissRate` (sans zéro final, virgule en français, point ailleurs), le « % » posé par le
 * gabarit de la locale (`common-vat-rate` : « 8,1 % » en français, « 8.1 % » dans les trois
 * autres langues, Story 85-9). Ce n'est pas un second formateur : le nombre reste celui de
 * `formatSwissRate`, ce libellé n'y ajoute que le gabarit. `taux` est une chaîne décimale lue du
 * serveur ; illisible, `formatSwissRate` lève, comme `new Big`.
 */
export function libelleTaux(taux: string, locale: string): string {
	return i18nMsg('common-vat-rate', '{ $rate } %', { rate: formatSwissRate(taux, locale) });
}

/**
 * Le libellé d'une option de taux qui n'est pas dans la liste de la date : « 8,1 % (non
 * valide au 01.05.2023) ». Un seul site (AC-5, C-2-10), appelé par les formulaires datés.
 * `taux` est le taux **brut** (chaîne décimale, `8.10` comme `7.7000`), écrit ici par
 * `formatSwissRate` dans `locale` (Story 85-4b, AC-18) ; `dateIso` la date de la liste affichée
 * (`AAAA-MM-JJ`), formatée en forme suisse ; sans date, le taux seul (`libelleTaux`).
 */
export function libelleTauxHorsDate(taux: string, dateIso: string | null, locale: string): string {
	if (dateIso === null) return libelleTaux(taux, locale);
	return i18nMsg('common-vat-rate-option-not-valid-at-date', '{ $rate } % (non valide au { $date })', {
		rate: formatSwissRate(taux, locale),
		date: formatSwissDate(dateIso),
	});
}
