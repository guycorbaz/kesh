<script lang="ts">
	/**
	 * La liste des immeubles (Story 80-4c, AC-2, AC-3). L'API ne pagine pas : l'écran lit la liste
	 * entière, archivés compris, puis filtre et découpe par `pageDe`. La case et la page vivent dans
	 * l'adresse, comme celles des baux (charte TA10).
	 */
	import { onMount } from 'svelte';
	import { Plus } from '@lucide/svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { Pagination } from '$lib/components/ui/pagination';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import * as Table from '$lib/components/ui/table';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { leaseListSearch, leaseListStateFromUrl, type LeaseListState } from '$lib/features/leases/lease-helpers';
	import BuildingFormDialog from '$lib/features/buildings/BuildingFormDialog.svelte';
	import { BUILDING_PAGE_SIZE, pageDe } from '$lib/features/buildings/building-helpers';
	import { listBuildings } from '$lib/features/buildings/buildings.api';
	import type { BuildingResponse } from '$lib/features/buildings/buildings.types';

	let buildings = $state.raw<BuildingResponse[]>([]);
	let loading = $state(true);
	let loadError = $state(false);
	let creating = $state(false);
	let loadSeq = 0;

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);
	// La même vue que la liste des baux : `includeArchived` et `offset`, lus et écrits de même.
	const view = $derived(leaseListStateFromUrl(page.url.searchParams));
	const shown = $derived(view.includeArchived ? buildings : buildings.filter((b) => b.active));
	const current = $derived(pageDe(shown, view.offset));

	function navigate(next: LeaseListState) {
		void goto(`/leases/buildings${leaseListSearch(next)}`, { replaceState: true, keepFocus: true, noScroll: true });
	}

	async function load() {
		const seq = ++loadSeq;
		loading = true;
		loadError = false;
		try {
			const lus = await listBuildings();
			if (seq === loadSeq) buildings = lus;
		} catch {
			if (seq === loadSeq) loadError = true;
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}
	onMount(() => void load());

	const countLabel = $derived(
		shown.length > 1
			? i18nMsg('buildings-count-other', '{ $count } immeubles', { count: shown.length })
			: i18nMsg('buildings-count-one', '{ $count } immeuble', { count: shown.length })
	);
</script>

<svelte:head>
	<title>{i18nMsg('buildings-page-title', 'Immeubles')} — Kesh</title>
</svelte:head>

<PageHeader
	title={i18nMsg('buildings-page-title', 'Immeubles')}
	description={i18nMsg(
		'buildings-page-description',
		'Un immeuble réunit les objets qui partagent les mêmes factures de charges.'
	)}
>
	{#snippet actions()}
		{#if canWrite}
			<Button onclick={() => (creating = true)} data-testid="building-new">
				<Plus class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('buildings-new', 'Nouvel immeuble')}
			</Button>
		{/if}
	{/snippet}
</PageHeader>

<div class="mb-4 flex items-center gap-2">
	<input
		id="buildings-include-archived"
		type="checkbox"
		checked={view.includeArchived}
		onchange={(e) => navigate({ includeArchived: e.currentTarget.checked, offset: 0 })}
		data-testid="buildings-include-archived"
	/>
	<label for="buildings-include-archived" class="text-sm">
		{i18nMsg('buildings-include-archived', 'Afficher les immeubles archivés')}
	</label>
</div>

{#if loading && buildings.length === 0}
	<p class="text-sm text-text-muted" role="status" data-testid="buildings-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<Notice tone="erreur" data-testid="buildings-load-error">
		{i18nMsg('buildings-load-error', 'Les immeubles n’ont pas pu être chargés.')}
		{#snippet action()}
			<Button variant="outline" size="sm" onclick={() => void load()} data-testid="buildings-retry">
				{i18nMsg('buildings-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else if buildings.length === 0}
	<EmptyState data-testid="buildings-empty">
		{i18nMsg('buildings-empty', 'Aucun immeuble.')}
		{#if canWrite}
			<span data-testid="buildings-empty-hint">
				{i18nMsg('buildings-empty-hint', 'Créez le premier, puis ajoutez-y vos objets.')}
			</span>
		{/if}
	</EmptyState>
{:else if shown.length === 0}
	<EmptyState data-testid="buildings-empty-archived">
		{i18nMsg('buildings-empty-archived', 'Tous vos immeubles sont archivés. Cochez la case pour les voir.')}
	</EmptyState>
{:else}
	<!-- Charte TA6 : pendant une relecture, l'ancien contenu reste, atténué, sous `aria-busy`. -->
	<div aria-busy={loading ? 'true' : undefined} class={loading ? 'opacity-60 transition-opacity' : 'transition-opacity'}>
		<Table.Root data-testid="buildings-table">
			<Table.Header>
				<Table.Row>
					<Table.Head>{i18nMsg('buildings-col-name', 'Nom')}</Table.Head>
					<Table.Head>{i18nMsg('buildings-col-address', 'Adresse')}</Table.Head>
					<Table.Head class="text-right">{i18nMsg('buildings-col-units', 'Objets')}</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each current.items as b (b.id)}
					<Table.Row data-testid="building-row-{b.id}" class={b.active ? undefined : 'text-text-muted'}>
						<Table.Cell class="min-w-32 whitespace-normal [overflow-wrap:anywhere]">
							<a href="/leases/buildings/{b.id}" class={LINK_CLASS} data-testid="building-link-{b.id}">{b.name}</a>
							{#if !b.active}
								<StatusBadge tone="neutral" label={i18nMsg('buildings-archived', 'Archivé')} />
							{/if}
						</Table.Cell>
						<Table.Cell class="min-w-32 whitespace-normal [overflow-wrap:anywhere]">{b.address ?? '—'}</Table.Cell>
						<Table.Cell class="text-right tabular-nums" data-testid="building-units-{b.id}">{b.unitCount}</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
		<Pagination
			total={shown.length}
			offset={current.offset}
			limit={BUILDING_PAGE_SIZE}
			count={countLabel}
			onoffset={(o) => navigate({ includeArchived: view.includeArchived, offset: o })}
			data-testid="buildings-pagination"
		/>
	</div>
{/if}

{#if creating}
	<BuildingFormDialog
		onclose={() => (creating = false)}
		onsaved={async (b) => {
			creating = false;
			await goto(`/leases/buildings/${b.id}`);
		}}
		onreread={() => void load()}
	/>
{/if}
