<!--
  Story 84-3b (AC-8, arbitrage A4) — une **version déposée** d'un décompte, en lecture seule :
  statut, titre, date et auteur du dépôt, empreinte du fichier, chiffres de l'instantané (dépliés),
  montant, *Télécharger le XML*. Aucun appel réseau propre hors le téléchargement, aucun bouton
  d'écriture : réemployée telle quelle par 84-4b pour une version passée (`superseded`).

  Les données de l'utilisateur (`filedByLabel`) sont rendues échappées (aucun `{@html}`).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDateTime } from '$lib/shared/utils/swiss-date';
	import VatFormFigures from '$lib/features/vat-form/VatFormFigures.svelte';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import VatReturnLinesNotCounted from './VatReturnLinesNotCounted.svelte';
	import VatReturnXmlButton from './VatReturnXmlButton.svelte';
	import { vatReturnStatusTone } from './vat-return-status-tone';
	import { shortHash, vatReturnPayablePhrase, vatReturnStatusLabel } from './vat-returns-labels';
	import type { VatReturnDetail } from './vat-returns.types';

	interface Props {
		/** Le détail de `GET /vat-returns/{id}` d'une version déposée. */
		vatReturn: VatReturnDetail;
		/** Appelé sur un `404` du téléchargement (décompte disparu). */
		onGone?: () => void;
	}

	let { vatReturn, onGone }: Props = $props();

	const filedAt = $derived(vatReturn.filedAt ? formatSwissDateTime(vatReturn.filedAt) : '');
</script>

<div class="space-y-3" data-testid="vat-returns-filed-view" data-status={vatReturn.status}>
	<div class="flex flex-wrap items-center gap-2">
		<h3 class="text-lg font-semibold" data-testid="vat-returns-filed-title">
			{#if vatReturn.revision > 1}
				{i18nMsg('vat-returns-filed-title-revision', 'Rectificatif déposé — version { $revision }', {
					revision: vatReturn.revision,
				})}
			{:else}
				{i18nMsg('vat-returns-filed-title', 'Décompte déposé')}
			{/if}
		</h3>
		<StatusBadge
			tone={vatReturnStatusTone(vatReturn.status)}
			label={vatReturnStatusLabel(vatReturn.status)}
			data-testid="vat-returns-filed-status"
		/>
	</div>
	<p class="text-sm" data-testid="vat-returns-filed-by">
		{#if vatReturn.filedByLabel}
			{i18nMsg('vat-returns-filed-on-by', 'Déposé le { $date } par { $author }', {
				date: filedAt,
				author: vatReturn.filedByLabel,
			})}
		{:else}
			{i18nMsg('vat-returns-filed-on', 'Déposé le { $date }', { date: filedAt })}
		{/if}
	</p>
	{#if vatReturn.xmlSha256}
		<p class="text-sm" data-testid="vat-returns-filed-hash">
			<span class="text-muted-foreground">{i18nMsg('vat-returns-filed-hash', 'Empreinte du fichier :')}</span>
			<span class="font-mono" title={vatReturn.xmlSha256} data-value={vatReturn.xmlSha256}
				><span aria-hidden="true">{shortHash(vatReturn.xmlSha256)}</span><span class="sr-only">{vatReturn.xmlSha256}</span></span
			>
		</p>
	{/if}
	<p class="text-sm font-medium" data-testid="vat-returns-filed-amount">{vatReturnPayablePhrase(vatReturn.totals.payableRounded)}</p>
	<details open class="rounded border p-3" data-testid="vat-returns-filed-figures-details">
		<summary class="cursor-pointer font-medium">{i18nMsg('vat-returns-filed-figures', 'Chiffres déposés')}</summary>
		<div class="mt-3">
			<VatFormFigures
				figures={vatReturn.figures}
				suppliesPerRate={vatReturn.suppliesPerRate}
				suppliesPerActivity={vatReturn.suppliesPerActivity ?? []}
				method={vatReturn.method}
				acquisitions={vatReturn.acquisitions}
				totals={vatReturn.totals}
				roundPayableTo5ct={vatReturn.roundPayableTo5ct}
				interactive={false}
				testIdPrefix="vat-returns-filed-figures"
			/>
		</div>
	</details>
	{#if (vatReturn.linesNotCounted ?? []).length > 0}
		<!-- Story 86-9 — les lignes confirmées au dépôt. -->
		<div class="rounded border border-warning bg-warning-soft p-3" data-testid="vat-returns-filed-lines-not-counted">
			<h4 class="font-medium">
				{i18nMsg('vat-returns-lines-not-counted-title', 'Des lignes ne sont pas comptées dans ce décompte')}
			</h4>
			<VatReturnLinesNotCounted
				lines={vatReturn.linesNotCounted ?? []}
				method={vatReturn.method}
				totals={vatReturn.linesNotCountedTotals}
			/>
		</div>
	{/if}
	<VatReturnXmlButton vatReturnId={vatReturn.id} {onGone} />
</div>
