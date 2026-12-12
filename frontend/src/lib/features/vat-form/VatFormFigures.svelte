<!--
  Story 84-3b (C-3b-4) — les trois sections du formulaire de l'AFC (I. Chiffre d'affaires,
  II. Calcul de l'impôt, III. Autres flux de fonds), **extraites** de `VatFormScreen.svelte`
  (83-2b) sans changement de comportement : mêmes rôles, mêmes `data-testid` (préfixe `vat-form`
  par défaut), même ordre.

  Rendues aussi pour l'**instantané** d'un décompte (`GET /vat-returns/{id}`, même forme que le
  formulaire) : `interactive` faux, les montants ne sont plus des boutons de détail, et
  `testIdPrefix` distingue ses `data-testid` de ceux du formulaire affiché au-dessous. Aucun
  numéro de chiffre écrit ici : les bornes et les totaux viennent de `vat-form-labels.ts`.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { formatSwissRate } from '$lib/shared/utils/amount-format';
	import { rateEquals } from './vat-form-url';
	import {
		VAT_FORM_BOX_INPUT_TAX,
		VAT_FORM_BOX_TAX_DUE,
		VAT_FORM_TOTAL_BOXES,
		payableFigure,
		splitFigures,
		vatFormBoxLabel,
		vatFormRateLineLabel,
	} from './vat-form-labels';
	import type { VatFormFigure, VatFormRateLine, VatFormTotals } from './vat-form.types';

	interface Props {
		figures: VatFormFigure[];
		suppliesPerRate: VatFormRateLine[];
		acquisitions: VatFormRateLine[];
		totals: VatFormTotals;
		roundPayableTo5ct: boolean;
		/** Vrai : les montants détaillables sont des boutons (formulaire) ; faux : texte (instantané). */
		interactive: boolean;
		/** Préfixe des `data-testid` (`vat-form` pour le formulaire). */
		testIdPrefix?: string;
		/** Vrai si le détail du chiffre (et du taux) est ouvert. */
		isOpen?: (box: number, rate: string | null) => boolean;
		/** Ouvre le détail d'un chiffre (et d'un taux). */
		onOpenDetail?: (box: number, rate: string | null) => void;
		/** Rendu entre la section II et la section III (part non déductible du formulaire). */
		afterTax?: Snippet;
	}

	let {
		figures,
		suppliesPerRate,
		acquisitions,
		totals,
		roundPayableTo5ct,
		interactive,
		testIdPrefix = 'vat-form',
		isOpen = () => false,
		onOpenDetail = () => {},
		afterTax,
	}: Props = $props();

	const sections = $derived(splitFigures(figures));
	const payable = $derived(payableFigure(figures));

	function montant(v: string): string {
		return formatReportAmount(v);
	}

	/** Un taux à la langue (« 8,1 » en français, « 8.1 » ailleurs), comme le sélecteur de code. */
	function taux(v: string): string {
		return formatSwissRate(v, i18nLocale());
	}

	function valeurAbsolue(v: string): string {
		return v.trim().replace(/^-/, '');
	}

	function libelleDeTaux(kind: 'supply' | 'acquisition', l: VatFormRateLine): string {
		return vatFormRateLineLabel(kind, l.category);
	}

	/** Vrai si la ligne est la dernière de son chiffre d'acquisition, et que ce chiffre porte plusieurs taux. */
	function finDUnChiffreMixte(lignes: readonly VatFormRateLine[], i: number): boolean {
		const l = lignes[i];
		if (lignes[i + 1]?.box === l.box) return false;
		const taux = lignes.filter((x) => x.box === l.box).map((x) => x.rate);
		return taux.some((t) => !rateEquals(t, taux[0]));
	}
</script>

{#snippet montantDeChiffre(b: number, amount: string)}
	{#if VAT_FORM_TOTAL_BOXES.includes(b)}
		<span class="font-semibold">{montant(amount)}</span>
	{:else if !interactive}
		<span class="tabular-nums">{montant(amount)}</span>
	{:else}
		<button
			type="button"
			class="underline decoration-dotted tabular-nums"
			data-testid="{testIdPrefix}-box-button-{b}"
			aria-label="{b} {vatFormBoxLabel(b)}, {montant(amount)}"
			aria-expanded={isOpen(b, null)}
			onclick={() => onOpenDetail(b, null)}>{montant(amount)}</button
		>
	{/if}
{/snippet}

<section class="mb-6" data-testid="{testIdPrefix}-section-turnover">
	<h3 class="mb-2 font-semibold">{i18nMsg('vat-form-section-turnover', 'I. Chiffre d’affaires')}</h3>
	<table class="w-full text-sm">
		<thead>
			<tr class="border-b text-left">
				<th class="w-20 px-2 py-1">{i18nMsg('vat-form-column-box', 'Chiffre')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-description', 'Libellé')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-amount', 'Montant')}</th>
			</tr>
		</thead>
		<tbody>
			{#each sections.turnover as f (f.box)}
				<tr class="border-b" data-box={f.box} data-testid="{testIdPrefix}-row-{f.box}">
					<td class="px-2 py-1 font-mono">{f.box}</td>
					<td class="px-2 py-1">{vatFormBoxLabel(f.box)}</td>
					<td class="px-2 py-1 text-right tabular-nums">{@render montantDeChiffre(f.box, f.amount)}</td>
				</tr>
			{/each}
		</tbody>
	</table>
</section>

<section class="mb-6" data-testid="{testIdPrefix}-section-tax">
	<h3 class="mb-2 font-semibold">{i18nMsg('vat-form-section-tax', 'II. Calcul de l’impôt')}</h3>
	<table class="w-full text-sm">
		<thead>
			<tr class="border-b text-left">
				<th class="w-20 px-2 py-1">{i18nMsg('vat-form-column-box', 'Chiffre')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-description', 'Libellé')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-rate', 'Taux')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-base', 'Prestations')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-tax', 'Impôt')}</th>
			</tr>
		</thead>
		<tbody>
			{#each [{ kind: 'supply' as const, lignes: suppliesPerRate }, { kind: 'acquisition' as const, lignes: acquisitions }] as groupe (groupe.kind)}
				{#each groupe.lignes as l, i (`${l.box}-${l.category}-${l.rate}`)}
					<tr class="border-b" data-box={l.box} data-testid="{testIdPrefix}-row-{l.box}-{l.rate}">
						<td class="px-2 py-1 font-mono">{l.box}</td>
						<td class="px-2 py-1">{libelleDeTaux(groupe.kind, l)}</td>
						<td class="px-2 py-1 text-right tabular-nums">{taux(l.rate)} %</td>
						<td class="px-2 py-1 text-right tabular-nums">{montant(l.base)}</td>
						<td class="px-2 py-1 text-right tabular-nums"
							>{#if interactive}<button
									type="button"
									class="underline decoration-dotted tabular-nums"
									data-testid="{testIdPrefix}-box-button-{l.box}-{l.rate}"
									aria-label="{l.box} {libelleDeTaux(groupe.kind, l)} {taux(l.rate)} %, {montant(l.tax)}"
									aria-expanded={isOpen(l.box, l.rate)}
									onclick={() => onOpenDetail(l.box, l.rate)}>{montant(l.tax)}</button
								>{:else}{montant(l.tax)}{/if}</td
						>
					</tr>
					{#if groupe.kind === 'acquisition' && finDUnChiffreMixte(groupe.lignes, i)}
						<tr class="border-b text-muted-foreground" data-testid="{testIdPrefix}-acquisition-mixed-{l.box}">
							<td class="px-2 py-1"></td>
							<td class="px-2 py-1 italic" colspan="4">
								{i18nMsg('vat-form-acquisition-mixed-rates', 'taux différents réunis')} —
								{i18nMsg('vat-form-acquisition-single-line', 'Le portail n’en reçoit qu’une ligne : elle figure au PDF et au XML.')}
							</td>
						</tr>
					{/if}
				{/each}
			{/each}
			<tr class="border-b font-semibold" data-box={VAT_FORM_BOX_TAX_DUE} data-testid="{testIdPrefix}-row-{VAT_FORM_BOX_TAX_DUE}">
				<td class="px-2 py-1 font-mono">{VAT_FORM_BOX_TAX_DUE}</td>
				<td class="px-2 py-1" colspan="3">{vatFormBoxLabel(VAT_FORM_BOX_TAX_DUE)}</td>
				<td class="px-2 py-1 text-right tabular-nums">{montant(totals.taxDue)}</td>
			</tr>
			{#each sections.tax as f (f.box)}
				<tr class="border-b" data-box={f.box} data-testid="{testIdPrefix}-row-{f.box}">
					<td class="px-2 py-1 font-mono">{f.box}</td>
					<td class="px-2 py-1" colspan="3">{vatFormBoxLabel(f.box)}</td>
					<td class="px-2 py-1 text-right tabular-nums">{@render montantDeChiffre(f.box, f.amount)}</td>
				</tr>
			{/each}
			<tr class="border-b font-semibold" data-box={VAT_FORM_BOX_INPUT_TAX} data-testid="{testIdPrefix}-row-{VAT_FORM_BOX_INPUT_TAX}">
				<td class="px-2 py-1 font-mono">{VAT_FORM_BOX_INPUT_TAX}</td>
				<td class="px-2 py-1" colspan="3">{vatFormBoxLabel(VAT_FORM_BOX_INPUT_TAX)}</td>
				<td class="px-2 py-1 text-right tabular-nums">{montant(totals.inputTax)}</td>
			</tr>
			<tr class="border-b font-semibold" data-box={payable.box} data-testid="{testIdPrefix}-row-payable">
				<td class="px-2 py-1 font-mono">{payable.box}</td>
				<td class="px-2 py-1" colspan="3">{vatFormBoxLabel(payable.box)}</td>
				<td class="px-2 py-1 text-right tabular-nums">{montant(payable.amount)}</td>
			</tr>
			{#if roundPayableTo5ct}
				<tr class="border-b" data-testid="{testIdPrefix}-row-payable-rounded">
					<td class="px-2 py-1"></td>
					<td class="px-2 py-1" colspan="3">{i18nMsg('vat-form-payable-rounded', 'Solde arrondi à 5 centimes')}</td>
					<td class="px-2 py-1 text-right tabular-nums">{montant(valeurAbsolue(totals.payableRounded))}</td>
				</tr>
			{/if}
		</tbody>
	</table>
</section>

{@render afterTax?.()}

<section class="mb-6" data-testid="{testIdPrefix}-section-other">
	<h3 class="mb-2 font-semibold">{i18nMsg('vat-form-section-other', 'III. Autres flux de fonds')}</h3>
	<table class="w-full text-sm">
		<thead>
			<tr class="border-b text-left">
				<th class="w-20 px-2 py-1">{i18nMsg('vat-form-column-box', 'Chiffre')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-description', 'Libellé')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-amount', 'Montant')}</th>
			</tr>
		</thead>
		<tbody>
			{#each sections.other as f (f.box)}
				<tr class="border-b" data-box={f.box} data-testid="{testIdPrefix}-row-{f.box}">
					<td class="px-2 py-1 font-mono">{f.box}</td>
					<td class="px-2 py-1">{vatFormBoxLabel(f.box)}</td>
					<td class="px-2 py-1 text-right tabular-nums">{@render montantDeChiffre(f.box, f.amount)}</td>
				</tr>
			{/each}
		</tbody>
	</table>
</section>
