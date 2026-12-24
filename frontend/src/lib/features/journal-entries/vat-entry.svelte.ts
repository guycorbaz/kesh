/**
 * Story 81-5a (AC-1 à AC-3, T3) — l'orchestration TVA du formulaire d'écriture, une instance
 * par formulaire (patron de `TauxALaDate`) : le **statut TVA de la date** (81-3), la **liste
 * des codes à la date** (`CodesALaDate`, 81-1d) et les **propositions de code** (81-4b), avec
 * leurs séquences. Le composant n'en garde que le câblage ; la règle du bouton et de l'écart
 * est dans `vat-lines.ts`, le choix du code au sélecteur `VatCodeSelect`.
 *
 * - Chaque lecture passe par `track` : le formulaire l'ajoute à `inflight`, que l'envoi
 *   attend (AC-2) — l'envoi ne part jamais sur une proposition en vol.
 * - Une réponse périmée est ignorée : statut par séquence ; proposition par séquence **par
 *   `uid` de ligne**, jamais par rang (AC-3, AC-7) ; `reset()` les périme toutes
 *   (substitution des lignes par l'assistant).
 * - Ce module **n'écrit pas** la saisie : une proposition rend sa réponse au rappel du
 *   formulaire, qui décide (`canWriteEntry`, ligne choisie, date changée).
 */

import { getVatStatus } from '$lib/features/vat-settings/vat-settings.api';
import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
import { proposeVatCode } from '$lib/features/vat-codes/vat-codes.api';
import { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';
import type { ContexteDeDocument, VatCodeProposal } from '$lib/features/vat-codes/vat-codes.types';
import { registrationOfStatus, type VatRegistrationState } from '$lib/features/vat-codes/vat-code-visibility';
import type { LoadState } from './vat-lines';

/**
 * La clé d'une ligne pour la séquence des propositions : l'`uid` (nombre) de l'écriture, ou le
 * `_uiKey` (chaîne) d'une ligne de facture (Story 85-4b, AC-2 (d)).
 */
export type CleDeLigne = number | string;

/**
 * Orchestration TVA d'un formulaire d'écriture — et, depuis la Story 85-4b (AC-3), du formulaire
 * et de la fiche d'une facture client. `status` et `statusState` sont **publics** et se passent
 * en prop (C-4b-16) : `status.date` est la date **lue**, et pendant la lecture d'une date nouvelle
 * `status` garde la précédente ; après un échec, `status` reste celui de la date d'avant et
 * `statusState` vaut `error`. **La garde de date est à l'appelant** : `loadStatus` lit toute chaîne.
 */
export class VatEntry {
	/** Le dernier statut reçu, `date` = la date demandée. */
	status = $state<VatStatusResponse | null>(null);
	/** État de la dernière réponse du statut : `pending` tant qu'aucune n'est reçue. */
	statusState = $state<LoadState>('pending');
	/** La liste des codes à la date (`atDate`), chargée seulement colonne affichée. */
	readonly codes = new CodesALaDate();

	readonly #track: (p: Promise<unknown>) => void;
	#statusSeq = 0;
	/** La date du statut reçu ou en vol ; `null` après un échec (une nouvelle demande relit). */
	#statusDate: string | null = null;
	/** Séquence des propositions, par clé de ligne (`uid` de l'écriture, `_uiKey` de la facture). */
	#proposalSeq = new Map<CleDeLigne, number>();
	#generation = 0;

	constructor(track: (p: Promise<unknown>) => void) {
		this.#track = track;
	}

	/**
	 * L'inscription telle que `showVatCodeField` la lit (AC-1) : `subject` ou `year_not_set`
	 * → `registered`, `not_registered` → `not_registered`, échec → `unknown`, aucune réponse
	 * → `pending`. Pendant la lecture d'une nouvelle date, la valeur de la précédente.
	 */
	get registration(): VatRegistrationState {
		return registrationOfStatus(this.statusState, this.status);
	}

	/** Lit le statut TVA de `date`, une fois par date (réponse périmée ignorée). */
	loadStatus(date: string): void {
		if (date === this.#statusDate) return;
		this.#statusDate = date;
		const seq = ++this.#statusSeq;
		this.#track(
			getVatStatus(date).then(
				(r) => {
					if (seq !== this.#statusSeq) return;
					this.status = { ...r, date };
					this.statusState = 'ok';
				},
				() => {
					if (seq !== this.#statusSeq) return;
					this.#statusDate = null;
					this.statusState = 'error';
				},
			),
		);
	}

	/** Charge la liste des codes à `date` (une fois par date ; colonne affichée seulement). */
	loadCodes(date: string): void {
		const p = this.codes.charger(date);
		if (p) this.#track(p);
	}

	/**
	 * Demande le code proposé pour le compte `accountId` à `date`, pour la ligne `uid` ;
	 * `apply` reçoit la réponse (`null` sur un échec) si elle est encore la dernière demande
	 * de cette ligne.
	 *
	 * Story 85-4b (AC-2 (d)) — `contexte` : le contexte de document de `proposeVatCode` (une ligne
	 * de facture : `{ context: 'sale_document', productId? }`, `accountId` alors `null` s'il est
	 * inconnu) ; la clé de ligne peut être une chaîne (`_uiKey` du formulaire de facture).
	 * Séquence et péremption inchangées pour l'écran d'écriture.
	 */
	propose(uid: CleDeLigne, accountId: number, date: string, apply: (r: VatCodeProposal | null) => void): void;
	propose(
		uid: CleDeLigne,
		accountId: number | null,
		date: string,
		apply: (r: VatCodeProposal | null) => void,
		contexte: ContexteDeDocument,
	): void;
	propose(
		uid: CleDeLigne,
		accountId: number | null,
		date: string,
		apply: (r: VatCodeProposal | null) => void,
		contexte?: ContexteDeDocument,
	): void {
		const seq = (this.#proposalSeq.get(uid) ?? 0) + 1;
		this.#proposalSeq.set(uid, seq);
		const generation = this.#generation;
		const current = () => generation === this.#generation && this.#proposalSeq.get(uid) === seq;
		const requete =
			contexte === undefined ? proposeVatCode(accountId as number, date) : proposeVatCode(accountId, date, contexte);
		this.#track(
			requete.then(
				(r) => {
					if (current()) apply(r);
				},
				() => {
					if (current()) apply(null);
				},
			),
		);
	}

	/** Périme la proposition en vol de la ligne `uid` (choix de l'utilisateur, compte changé). */
	cancel(uid: CleDeLigne): void {
		this.#proposalSeq.set(uid, (this.#proposalSeq.get(uid) ?? 0) + 1);
	}

	/** Périme toutes les propositions en vol (lignes remplacées). */
	reset(): void {
		this.#generation++;
		this.#proposalSeq.clear();
	}
}
