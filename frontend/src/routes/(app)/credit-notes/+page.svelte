<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { Eye } from '@lucide/svelte';
	import { IconLink } from '$lib/components/ui/icon-link';
	import { listCreditNotes } from '$lib/features/credit-notes/credit-notes.api';
	import {
		creditNoteStatusLabel,
		formatCreditNoteTotal,
	} from '$lib/features/credit-notes/credit-note-helpers';
	import type { CreditNoteListItemResponse } from '$lib/features/credit-notes/credit-notes.types';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	let items = $state<CreditNoteListItemResponse[]>([]);
	let loading = $state(true);
	let errorMsg = $state('');

	/**
	 * Story 98-8 (#2061) — toute la ligne s'ouvre à la souris ; au clavier, par son lien « Voir ».
	 * Un clic sur ce lien lui appartient : sinon Ctrl+clic ouvrirait un onglet ET quitterait la liste.
	 */
	function openFromRow(e: MouseEvent, id: number): void {
		if (e.target instanceof Element && e.target.closest('a, button')) return;
		void goto(`/credit-notes/${id}`);
	}

	onMount(async () => {
		try {
			const res = await listCreditNotes({ limit: 100 });
			items = res.items;
		} catch (err) {
			if (isApiError(err)) errorMsg = err.message;
		} finally {
			loading = false;
		}
	});
</script>

<svelte:head>
	<title>{i18nMsg('credit-notes-title', 'Avoirs')} — Kesh</title>
</svelte:head>

<h1 class="mb-6 text-2xl font-semibold">{i18nMsg('credit-notes-title', 'Avoirs')}</h1>

{#if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if errorMsg}
	<p class="text-sm text-destructive">{errorMsg}</p>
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
					onclick={(e: MouseEvent) => openFromRow(e, cn.id)}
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
{/if}
