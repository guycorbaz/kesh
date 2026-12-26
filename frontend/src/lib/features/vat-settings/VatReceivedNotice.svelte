<!--
  Story 87-1b (AC-5, AC-6) — **la mention « contre-prestations reçues »** d'une pièce : un fait de
  droit (la TVA naît au paiement, l'impôt préalable se déduit au paiement), jamais une promesse sur
  ce que le décompte compte.

  Le statut TVA se reçoit de deux façons, **exclusives** (passe ciblée de l'étape 0, L-5) :
  - `status` (même `null`) : le statut déjà lu par la page à la date de la pièce — formulaires et
    fiches de facture et de facture fournisseur, par leur `VatEntry` (85-4b, 85-7b). Le composant
    **ne lance alors aucune requête** et `date` est ignorée ;
  - `date` (`status` omis) : le composant lit lui-même le statut de cette date, une fois par date,
    par un `VatEntry` (séquence : une réponse d'une date abandonnée est ignorée). Date vide ou
    impossible à stocker : aucune requête, aucune mention.

  Un avoir suit aussi sa vente (décision C-0-21 : tant que la vente écrite en reçu n'est pas
  transitionnée, l'avoir solde le compte différé, quelle que soit sa date) : `saleStatus` ou
  `saleDate`, mêmes règles, et la mention s'affiche si l'une ou l'autre date est en reçu.

  Rien n'est rendu (ni erreur ni vide) : date nulle, non assujettie, convenu, lecture en échec.
  Le PDF émis ne porte pas cette mention (choix C-1b-3).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { estDateStockable } from '$lib/shared/utils/date-filtre';
	import { VatEntry } from '$lib/features/journal-entries/vat-entry.svelte';
	import { afficheMentionRecu, statutRetenu, type PieceRecu } from './vat-received';
	import type { VatStatusResponse } from './vat-settings.types';

	interface Props {
		piece: PieceRecu;
		/** Le statut déjà lu à la date de la pièce (prime sur `date`). */
		status?: VatStatusResponse | null;
		/** La date de la pièce (`AAAA-MM-JJ`), lue par le composant si `status` est omis. */
		date?: string | null;
		/** Avoir seulement : le statut déjà lu à la date de la vente créditée. */
		saleStatus?: VatStatusResponse | null;
		/** Avoir seulement : la date de la vente créditée, si `saleStatus` est omis. */
		saleDate?: string | null;
		/** Classes ajoutées au cadre de la mention (marges propres au site ; rien n'est rendu sans mention). */
		class?: string;
	}

	let {
		piece,
		status = undefined,
		date = null,
		saleStatus = undefined,
		saleDate = null,
		class: classe = '',
	}: Props = $props();

	const piece_ = new VatEntry(() => {});
	const vente = new VatEntry(() => {});

	$effect(() => {
		const fourni = status !== undefined;
		const d = date;
		untrack(() => {
			if (!fourni && estDateStockable(d)) piece_.loadStatus(d);
		});
	});
	$effect(() => {
		const fourni = saleStatus !== undefined;
		const d = piece === 'credit_note' ? saleDate : null;
		untrack(() => {
			if (!fourni && estDateStockable(d)) vente.loadStatus(d);
		});
	});

	const statutPiece = $derived(
		status !== undefined ? status : statutRetenu(piece_.statusState, piece_.status, date),
	);
	const statutVente = $derived(
		piece !== 'credit_note'
			? null
			: saleStatus !== undefined
				? saleStatus
				: statutRetenu(vente.statusState, vente.status, saleDate),
	);
	const affiche = $derived(
		afficheMentionRecu(statutPiece, piece) ||
			(piece === 'credit_note' && afficheMentionRecu(statutVente, piece)),
	);

	const titre = $derived(
		piece === 'purchase'
			? i18nMsg(
					'vat-settings-received-notice-purchase-title',
					'Contre-prestations reçues : impôt préalable déduit au paiement',
				)
			: i18nMsg('vat-settings-received-notice-sale-title', 'Contre-prestations reçues : TVA due au paiement'),
	);
	const aide = $derived(
		piece === 'purchase'
			? i18nMsg(
					'vat-settings-received-notice-purchase-help',
					"L'impôt préalable de cette facture, s'il y en a, se déduit quand elle est payée, non à sa date (art. 40 al. 1 LTVA). La TVA d'importation se déduit dans la période de la décision de taxation.",
				)
			: piece === 'credit_note'
				? i18nMsg(
						'vat-settings-received-notice-credit-note-help',
						"En contre-prestations reçues, la TVA de cet avoir, s'il y en a, se compte quand elle est encaissée ou remboursée, non à la date de cet avoir (art. 39 al. 2 LTVA).",
					)
				: i18nMsg(
						'vat-settings-received-notice-sale-help',
						"La TVA de cette facture, s'il y en a, est due quand elle est encaissée, non à sa date (art. 39 al. 2 LTVA).",
					),
	);
</script>

{#if affiche}
	<div
		class="rounded-md border border-border bg-surface px-3 py-2 text-sm {classe}"
		data-testid="vat-received-notice"
		data-piece={piece}
	>
		<p class="font-medium"><span aria-hidden="true">ⓘ </span>{titre}</p>
		<p class="text-xs text-text-muted" data-testid="vat-received-notice-help">{aide}</p>
	</div>
{/if}
