<!--
  Story 83-2b (AC-7, AC-8, C-2-30) — le tableau de lignes commun au détail d'un chiffre et aux
  lignes non comptées : **une seule définition** des colonnes et des liens. Date (forme suisse),
  numéro d'écriture lié (`EntryLink`, la ligne surlignée), journal (tel que rendu par l'API),
  compte, code TVA, rôle, débit, crédit, base déclarée, libellé ; puis, selon l'emploi, la
  contribution (une colonne, ou base et impôt) ou une mention. Données de l'utilisateur rendues
  échappées (aucun rendu de HTML brut).
-->
<script module lang="ts">
	/** Les montants d'une contribution (sommes exactes) ; `null` = illisible, affiché en tiret. */
	export interface ContributionCells {
		single?: string | null;
		base?: string | null;
		tax?: string | null;
	}
</script>

<script lang="ts">
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import Big from 'big.js';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { formatSwissAmount } from '$lib/features/journal-entries/balance';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { VatFormLine } from './vat-form.types';

	interface Props {
		lines: VatFormLine[];
		/** `single` : une colonne de contribution ; `split` : base et impôt ; `none` : aucune. */
		mode: 'none' | 'single' | 'split';
		/** La contribution d'une ligne (modes `single` et `split`). */
		contribution?: (line: VatFormLine) => ContributionCells;
		/** Le pied (totaux exacts), modes `single` et `split`. */
		totals?: ContributionCells;
		/** Une mention par ligne (lignes non comptées), colonne `vat-form-column-note`. */
		note?: (line: VatFormLine) => string;
		/** `data-testid` du tableau. */
		testId?: string;
	}

	let { lines, mode, contribution, totals, note, testId }: Props = $props();

	/**
	 * Un montant affiché : vide pour une contribution absente, tiret pour une somme illisible ;
	 * au centime, ou **à quatre décimales** quand il porte un reste sous le centime (`100.0050`,
	 * que le fichier XML refuse : revue P1 83-5b, M1) — jamais arrondi à l'écran.
	 */
	function montant(v: string | null | undefined): string {
		if (v === undefined) return '';
		if (v === null) return '—';
		try {
			const big = new Big(v);
			return big.eq(big.round(2)) ? formatReportAmount(v) : formatSwissAmount(big, 4);
		} catch {
			return formatReportAmount(v);
		}
	}

	function role(r: string): string {
		return r.startsWith('tax')
			? i18nMsg('vat-form-role-tax', 'TVA')
			: i18nMsg('vat-form-role-base', 'Base');
	}

	const colonnesAvantPied = 10;
</script>

<div class="overflow-x-auto">
	<table class="w-full text-sm" data-testid={testId}>
		<thead>
			<tr class="border-b text-left">
				<th class="px-2 py-1">{i18nMsg('vat-form-column-date', 'Date')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-entry', 'Écriture')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-journal', 'Journal')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-account', 'Compte')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-code', 'Code TVA')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-role', 'Rôle')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-debit', 'Débit')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-credit', 'Crédit')}</th>
				<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-declared-base', 'Base déclarée')}</th>
				<th class="px-2 py-1">{i18nMsg('vat-form-column-description', 'Libellé')}</th>
				{#if mode === 'single'}
					<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-contribution', 'Contribution')}</th>
				{:else if mode === 'split'}
					<th class="px-2 py-1 text-right"
						>{i18nMsg('vat-form-column-contribution-base', 'Contribution à la base')}</th
					>
					<th class="px-2 py-1 text-right"
						>{i18nMsg('vat-form-column-contribution-tax', 'Contribution à l’impôt')}</th
					>
				{/if}
				{#if note}
					<th class="px-2 py-1">{i18nMsg('vat-form-column-note', 'Motif')}</th>
				{/if}
			</tr>
		</thead>
		<tbody>
			{#each lines as l (l.lineId)}
				{@const c = contribution?.(l)}
				<tr class="border-b align-top" data-line-id={l.lineId}>
					<td class="px-2 py-1 whitespace-nowrap">{formatSwissDate(l.entryDate)}</td>
					<td class="px-2 py-1 font-mono"
						><EntryLink
							entryId={l.entryId}
							label={String(l.entryNumber)}
							lineId={l.lineId}
							testId="vat-form-line-entry-{l.lineId}"
						/></td
					>
					<td class="px-2 py-1">{l.journal}</td>
					<td class="px-2 py-1">{l.accountNumber} {l.accountName}</td>
					<td class="px-2 py-1">{l.vatCode}</td>
					<td class="px-2 py-1">{role(l.vatRole)}</td>
					<td class="px-2 py-1 text-right tabular-nums">{montant(l.debit)}</td>
					<td class="px-2 py-1 text-right tabular-nums">{montant(l.credit)}</td>
					<td class="px-2 py-1 text-right tabular-nums">{montant(l.declaredBase ?? undefined)}</td>
					<td class="px-2 py-1">{l.description}</td>
					{#if mode === 'single'}
						<td class="px-2 py-1 text-right tabular-nums" data-testid="vat-form-line-contribution-{l.lineId}"
							>{montant(c?.single)}</td
						>
					{:else if mode === 'split'}
						<td
							class="px-2 py-1 text-right tabular-nums"
							data-testid="vat-form-line-contribution-base-{l.lineId}">{montant(c?.base)}</td
						>
						<td
							class="px-2 py-1 text-right tabular-nums"
							data-testid="vat-form-line-contribution-tax-{l.lineId}">{montant(c?.tax)}</td
						>
					{/if}
					{#if note}
						<td class="px-2 py-1" data-testid="vat-form-uncounted-note-{l.lineId}">{note(l)}</td>
					{/if}
				</tr>
			{/each}
		</tbody>
		{#if totals && mode !== 'none'}
			<tfoot>
				<tr class="border-t font-semibold">
					<td class="px-2 py-1" colspan={colonnesAvantPied}>{i18nMsg('vat-form-detail-total', 'Total')}</td>
					{#if mode === 'single'}
						<td
							class="px-2 py-1 text-right tabular-nums"
							data-testid="vat-form-detail-total"
							data-value={totals.single ?? ''}>{montant(totals.single)}</td
						>
					{:else}
						<td
							class="px-2 py-1 text-right tabular-nums"
							data-testid="vat-form-detail-total-base"
							data-value={totals.base ?? ''}>{montant(totals.base)}</td
						>
						<td
							class="px-2 py-1 text-right tabular-nums"
							data-testid="vat-form-detail-total-tax"
							data-value={totals.tax ?? ''}>{montant(totals.tax)}</td
						>
					{/if}
				</tr>
			</tfoot>
		{/if}
	</table>
</div>
