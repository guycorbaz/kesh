<script lang="ts">
	import { onMount } from 'svelte';
	import { openFromRow } from '$lib/shared/navigation/open-from-row';
	import { Eye } from '@lucide/svelte';
	import { Button } from '$lib/components/ui/button';
	import { IconLink } from '$lib/components/ui/icon-link';
	import { Notice } from '$lib/components/ui/notice';
	import { Pagination } from '$lib/components/ui/pagination';
	import { listCreditNotes } from '$lib/features/credit-notes/credit-notes.api';
	import {
		creditNoteStatusLabel,
		formatCreditNoteTotal,
	} from '$lib/features/credit-notes/credit-note-helpers';
	import type { CreditNoteListItemResponse } from '$lib/features/credit-notes/credit-notes.types';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	/** La taille d'une page (119-3, #2136) : la liste s'arrêtait au centième avoir sans le dire. */
	const PAR_PAGE = 50;

	let items = $state<CreditNoteListItemResponse[]>([]);
	let total = $state(0);
	let offset = $state(0);
	let loading = $state(true);
	let loadError = $state('');
	let loadSeq = 0;

	/**
	 * Lit la page de rang `off`, retenue aussitôt : *Réessayer* (105-4, #2129) relit la page demandée en
	 * dernier. La liste reste affichée pendant la lecture, donc deux pages peuvent se demander de suite :
	 * le jeton de séquence écarte la réponse d'une lecture dépassée.
	 */
	async function load(off = 0) {
		const seq = ++loadSeq;
		offset = off;
		loadError = '';
		loading = true;
		try {
			const res = await listCreditNotes({ limit: PAR_PAGE, offset: off });
			if (seq !== loadSeq) return;
			items = res.items;
			total = res.total;
		} catch (err) {
			if (seq !== loadSeq) return;
			// Toujours un texte, dans l'avis à la place de la liste (charte TA7).
			loadError = errorMessageOf(
				err,
				i18nMsg('credit-notes-load-error', "Les avoirs n'ont pas pu être chargés."),
			);
			items = [];
			total = 0;
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	onMount(() => {
		void load();
	});
</script>

<svelte:head>
	<title>{i18nMsg('credit-notes-title', 'Avoirs')} — Kesh</title>
</svelte:head>

<h1 class="mb-6 text-2xl font-semibold">{i18nMsg('credit-notes-title', 'Avoirs')}</h1>

<!-- Le tableau et la pagination restent montés pendant une lecture : le bouton actionné garde le focus. -->
{#if loading && items.length === 0}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<Notice tone="erreur" data-testid="credit-notes-load-error">
		{loadError}
		{#snippet action()}
			<Button
				variant="outline"
				size="sm"
				data-testid="credit-notes-retry"
				onclick={() => void load(offset)}
			>
				{i18nMsg('credit-notes-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else if items.length === 0}
	<p class="text-sm text-text-muted">
		{i18nMsg(
			'credit-notes-empty',
			'Aucun avoir. Créez un avoir depuis une facture validée pour l’annuler.',
		)}
	</p>
{:else}
	<table class="w-full border-collapse text-sm" data-testid="credit-notes-table">
		<thead>
			<tr class="border-b text-left text-text-muted">
				<th class="py-2">{i18nMsg('credit-notes-col-number', 'N° d’avoir')}</th>
				<th class="py-2">{i18nMsg('credit-notes-col-date', 'Date')}</th>
				<th class="py-2">{i18nMsg('credit-notes-col-status', 'Statut')}</th>
				<!-- Story 90-1 (#1874) : toutes les listes disent le total TVA comprise. -->
				<th class="py-2 text-right">{i18nMsg('credit-notes-col-total-ttc', 'Total TTC')}</th>
				<th class="py-2 text-right">{i18nMsg('common-actions', 'Actions')}</th>
			</tr>
		</thead>
		<tbody>
			{#each items as cn (cn.id)}
				<tr
					class="cursor-pointer border-b hover:bg-surface-hover"
					data-testid="credit-note-row"
					onclick={(e: MouseEvent) => openFromRow(e, `/credit-notes/${cn.id}`)}
				>
					<td class="py-2 font-mono">{cn.creditNoteNumber ?? `#${cn.id}`}</td>
					<!-- Story v0171 (#879) : date en forme suisse. -->
					<td class="py-2">{formatSwissDate(cn.date)}</td>
					<td class="py-2">{creditNoteStatusLabel(cn.status)}</td>
					<td class="py-2 text-right" data-testid="credit-note-row-total">
						{formatCreditNoteTotal(cn.totalTtc)}
					</td>
					<td class="py-2">
						<div class="flex justify-end">
							<IconLink
								href={`/credit-notes/${cn.id}`}
								label={i18nMsg('credit-notes-view-aria', 'Voir l’avoir { $ref }', {
									ref: cn.creditNoteNumber ?? `#${cn.id}`,
								})}
								data-testid="credit-note-open"
							>
								<Eye class="h-4 w-4" aria-hidden="true" />
							</IconLink>
						</div>
					</td>
				</tr>
			{/each}
		</tbody>
	</table>
	<Pagination
		{total}
		{offset}
		limit={PAR_PAGE}
		count={total > 1
			? i18nMsg('credit-notes-count-other', '{ $count } avoirs', { count: total })
			: i18nMsg('credit-notes-count-one', '{ $count } avoir', { count: total })}
		onoffset={(o) => void load(o)}
		data-testid="credit-notes"
	/>
{/if}
