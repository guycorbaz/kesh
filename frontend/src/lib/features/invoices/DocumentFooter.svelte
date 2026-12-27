<!--
  Story 85-4b (AC-6, C-4b-6, C-4b-14) — **le pied d'un document**, un seul composant pour le
  formulaire de facture (miroir frontal, `document-footer.ts`) et pour la fiche (le `footer` du
  serveur) ; 85-5 et 85-6 le reprennent pour l'avoir. Il ne calcule rien : il lit une structure
  `DocumentFooterData`.

  Deux présentations, décidées **sur les montants**, jamais sur l'inscription de la société :
  - un taux strictement positif ou un arrondi non nul : *Net*, une ligne *TVA x %* par taux
    positif (net du taux et TVA), *Brut*, *Arrondi* (s'il n'est pas nul ; « estimé » tant que la
    pièce n'est pas émise), *Total à payer* ;
  - sinon (société non assujettie, facture à 0 %) : *Total* seul — Net, Brut et Total y seraient
    trois fois le même montant (C-4b-14).

  Il rend des **lignes de `<tfoot>`** : `colspanLibelle` colonnes pour le libellé, une pour le
  montant, puis `colonnesApres` cellules vides (la colonne des actions du formulaire), pour que le
  montant tombe sous la colonne du total des lignes.
-->
<script lang="ts">
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissRate } from '$lib/shared/utils/amount-format';
	import Big from 'big.js';
	import { Amount } from '$lib/components/ui/amount';
	import { formatInvoiceTotal } from './invoice-helpers';
	import type { DocumentFooterData } from './invoices.types';

	interface Props {
		footer: DocumentFooterData;
		/** Colonnes couvertes par le libellé. */
		colspanLibelle: number;
		/** Cellules vides après le montant (colonne des actions du formulaire). */
		colonnesApres?: number;
		/** L'arrondi est un aperçu (pièce non émise) : « Arrondi (estimé) ». */
		arrondiEstime?: boolean;
	}

	let { footer, colspanLibelle, colonnesApres = 0, arrondiEstime = false }: Props = $props();

	/**
	 * `true` si le montant (chaîne décimale) n'est pas nul **au centime**, comme il s'affiche : un
	 * écart de 0.0004 n'écrit pas une ligne « 0.00 » (Story 25-4-c4-b) ; illisible : faux.
	 */
	function nonNul(v: string): boolean {
		try {
			return !new Big(v).round(2, Big.roundHalfUp).eq(0);
		} catch {
			return false;
		}
	}

	/** `true` si le montant est strictement positif ; illisible : faux. */
	function positif(v: string): boolean {
		try {
			return new Big(v).gt(0);
		} catch {
			return false;
		}
	}

	const avecArrondi = $derived(nonNul(footer.rounding));
	const complet = $derived(footer.vatByRate.length > 0 || avecArrondi);
	const apres = $derived(Array.from({ length: colonnesApres }, (_, i) => i));
</script>

{#snippet rangee(libelle: string, montant: string, testid: string, fort = false, signe = false)}
	<tr data-testid={testid}>
		<td colspan={colspanLibelle} class={['py-1 text-right', fort ? 'font-semibold' : 'text-text-muted']}>
			{libelle}
		</td>
		<!-- `pr-2` : comme la colonne *Total* des lignes, le montant s'y aligne (#1553) ; le montant
		     par `Amount` (charte TA2 : `font-mono` pour les codes seulement ; revue P1, M3).
		     L'arrondi est signé (+0.01, -0.02), comme avant le pied commun (Story 25-4-c4-b). -->
		<td class={['py-1 pr-2 text-right', fort ? 'font-semibold' : '']} data-testid="{testid}-amount">
			<!-- `strong` : le montant du total en demi-gras, comme son libellé (revue P2, L-1). -->
			<Amount value={`${signe && positif(montant) ? '+' : ''}${formatInvoiceTotal(montant)}`} strong={fort} />
		</td>
		{#each apres as i (i)}<td></td>{/each}
	</tr>
{/snippet}

{#if complet}
	{@render rangee(i18nMsg('invoices-footer-net', 'Net'), footer.net, 'invoices-footer-net')}
	{#each footer.vatByRate as t (t.rate)}
		{@render rangee(
			i18nMsg('invoices-footer-vat', 'TVA { $rate } %', { rate: formatSwissRate(t.rate, i18nLocale()) }),
			t.vat,
			`invoices-footer-vat-${t.rate}`,
		)}
	{/each}
	{@render rangee(i18nMsg('invoices-footer-gross', 'Brut'), footer.gross, 'invoices-footer-gross')}
	{#if avecArrondi}
		{@render rangee(
			arrondiEstime
				? i18nMsg('invoices-footer-rounding-estimated', 'Arrondi (estimé)')
				: i18nMsg('invoices-footer-rounding', 'Arrondi'),
			footer.rounding,
			'invoices-footer-rounding',
			false,
			true,
		)}
	{/if}
	<!-- Un total qui comprend un arrondi estimé l'est aussi, et le dit (revue P1, L8). -->
	{@render rangee(
		arrondiEstime && avecArrondi
			? i18nMsg('invoices-footer-total-estimated', 'Total à payer (estimé)')
			: i18nMsg('invoices-footer-total', 'Total à payer'),
		footer.total,
		'invoices-footer-total',
		true,
	)}
{:else}
	{@render rangee(i18nMsg('invoices-footer-total-simple', 'Total'), footer.total, 'invoices-footer-total', true)}
{/if}
