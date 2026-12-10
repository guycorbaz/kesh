<script lang="ts">
	import { onMount } from 'svelte';
	import { Plus } from '@lucide/svelte';
	import { Button } from '$lib/components/ui/button';
	import { Amount } from '$lib/components/ui/amount';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { Pagination } from '$lib/components/ui/pagination';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import * as Table from '$lib/components/ui/table';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { notifyError } from '$lib/shared/utils/notify';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatAmountOr } from '$lib/shared/utils/amount-format';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { getVatRates } from '$lib/features/vat-rates';
	import { listLeases } from '$lib/features/leases/leases.api';
	import type { LeaseListItem } from '$lib/features/leases/leases.types';
	import { leaseStateTone } from '$lib/features/leases/lease-status-tone';
	import {
		LEASE_PAGE_SIZE,
		lastPageOffset,
		leaseStateLabel,
		rowRateDisabled,
		shouldNotifyVatError,
		type VatLoadState
	} from '$lib/features/leases/lease-helpers';

	let items = $state<LeaseListItem[]>([]);
	let total = $state(0);
	let loading = $state(true);
	// La lecture a échoué : la liste ne dit pas « Aucun bail », qui serait faux.
	let loadError = $state(false);
	let includeArchived = $state(false);
	let offset = $state(0);
	// Seule la réponse la plus récente écrit (changements rapides de page ou de case).
	let loadSeq = 0;

	// Taux actifs, pour la marque « Taux désactivé » (jugée seulement une fois chargés).
	let activeRates = $state<string[]>([]);
	let vatLoadState = $state<VatLoadState>('loading');

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	async function load() {
		const seq = ++loadSeq;
		loading = true;
		loadError = false;
		try {
			const res = await listLeases({ includeArchived, limit: LEASE_PAGE_SIZE, offset });
			if (seq !== loadSeq) return;
			// La page courante s'est vidée (fiches archivées entre-temps) : retour à la dernière page.
			if (res.items.length === 0 && res.total > 0 && lastPageOffset(res.total, LEASE_PAGE_SIZE) < offset) {
				offset = lastPageOffset(res.total, LEASE_PAGE_SIZE);
				return;
			}
			items = res.items;
			total = res.total;
		} catch (err) {
			if (seq !== loadSeq) return;
			notifyError(errorMessageOf(err));
			loadError = true;
			items = [];
			total = 0;
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	onMount(() => {
		void (async () => {
			try {
				activeRates = (await getVatRates()).map((r) => r.rate);
				vatLoadState = 'ready';
			} catch {
				vatLoadState = 'error';
			}
		})();
	});

	// Un seul avis : celui de la liste suffit quand elle a échoué aussi (L-2).
	let vatErrorNotified = false;
	$effect(() => {
		if (
			!vatErrorNotified &&
			shouldNotifyVatError({ vatState: vatLoadState, listLoading: loading, listFailed: loadError })
		) {
			vatErrorNotified = true;
			notifyError(
				i18nMsg('leases-vat-load-error', 'Impossible de charger les taux de TVA : rechargez la page.')
			);
		}
	});

	// Relit à chaque changement de page ou de case.
	$effect(() => {
		includeArchived;
		offset;
		void load();
	});

	function onToggleArchived() {
		offset = 0;
	}

	const countLabel = $derived(
		total > 1
			? i18nMsg('leases-count-other', '{ $count } baux', { count: total })
			: i18nMsg('leases-count-one', '{ $count } bail', { count: total })
	);
</script>

<svelte:head>
	<title>{i18nMsg('leases-page-title', 'Factures récurrentes')} — Kesh</title>
</svelte:head>

<PageHeader
	title={i18nMsg('leases-page-title', 'Factures récurrentes')}
	description={i18nMsg(
		'leases-page-description',
		'Les fiches de bail préparent les factures de loyer du mois.'
	)}
>
	{#snippet actions()}
		{#if canWrite}
			<Button href="/leases/new" data-testid="leases-new-button">
				<Plus class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('leases-new-button', 'Nouveau bail')}
			</Button>
		{/if}
	{/snippet}
</PageHeader>

<section aria-labelledby="leases-section-title">
	<h2 id="leases-section-title" class="mb-3 text-lg font-semibold text-text">
		{i18nMsg('leases-section-leases', 'Baux')}
	</h2>

	<div class="mb-4 flex items-center gap-2">
		<input
			id="leases-include-archived"
			type="checkbox"
			bind:checked={includeArchived}
			onchange={onToggleArchived}
			data-testid="leases-include-archived"
		/>
		<label for="leases-include-archived" class="text-sm">
			{i18nMsg('leases-include-archived', 'Afficher les baux archivés')}
		</label>
	</div>

	{#if loading && items.length === 0}
		<p class="text-sm text-text-muted" data-testid="leases-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if loadError}
		<p class="text-sm text-destructive" role="alert" data-testid="leases-load-error">
			{i18nMsg('leases-list-load-error', 'Impossible de charger les baux : rechargez la page.')}
		</p>
	{:else if items.length === 0}
		<EmptyState data-testid="leases-empty">
			{i18nMsg(
				'leases-empty',
				'Aucun bail. Une fiche de bail tient, pour un locataire et un objet loué, le loyer avec son historique, le compte et la TVA : créez la première avec le bouton « Nouveau bail ».'
			)}
		</EmptyState>
	{:else}
		<Table.Root data-testid="leases-table">
			<Table.Header>
				<Table.Row>
					<Table.Head>{i18nMsg('leases-col-tenant', 'Locataire')}</Table.Head>
					<Table.Head>{i18nMsg('leases-col-object', 'Objet')}</Table.Head>
					<Table.Head>{i18nMsg('leases-col-start', 'Entrée')}</Table.Head>
					<Table.Head>{i18nMsg('leases-col-end', 'Fin')}</Table.Head>
					<Table.Head>{i18nMsg('leases-col-state', 'État')}</Table.Head>
					<Table.Head class="text-right">{i18nMsg('leases-col-rent', 'Loyer en vigueur')}</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each items as l (l.id)}
					<Table.Row data-testid="lease-row-{l.id}">
						<Table.Cell>
							<a href="/leases/{l.id}" class={LINK_CLASS} data-testid="lease-link-{l.id}">{l.contact.name}</a>
						</Table.Cell>
						<Table.Cell>{l.objectLabel}</Table.Cell>
						<Table.Cell>{formatSwissDate(l.startDate)}</Table.Cell>
						<Table.Cell>{l.endDate ? formatSwissDate(l.endDate) : '—'}</Table.Cell>
						<Table.Cell>
							<span class="inline-flex flex-wrap items-center gap-1.5">
								<StatusBadge
									tone={leaseStateTone(l.state)}
									label={leaseStateLabel(l.state)}
									data-testid="lease-state-{l.id}"
									data-state={l.state}
								/>
								{#if rowRateDisabled(l, activeRates, vatLoadState)}
									<Tooltip.Root>
										<Tooltip.Trigger>
											<StatusBadge
												tone="warning"
												label={i18nMsg('leases-vat-disabled-badge', 'Taux désactivé')}
												data-testid="lease-vat-disabled-{l.id}"
											/>
										</Tooltip.Trigger>
										<Tooltip.Content class="max-w-xs">
											{i18nMsg('leases-vat-disabled-tooltip', 'Choisissez-en un nouveau dans la fiche.')}
										</Tooltip.Content>
									</Tooltip.Root>
								{/if}
							</span>
						</Table.Cell>
						<Table.Cell class="text-right" data-testid="lease-rent-{l.id}">
							<Amount value={formatAmountOr(l.currentRent, l.currentRent ?? '') || '—'} />
						</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
		<!-- Q-5 (Guy, 2026-12-10) : pagination par `offset` et `limit`, patron de la liste des factures
		     (`invoices/+page.svelte` : `Pagination` sous le tableau, `onoffset`, repli si la page se vide). -->
		<Pagination
			{total}
			{offset}
			limit={LEASE_PAGE_SIZE}
			count={countLabel}
			onoffset={(o) => (offset = o)}
			data-testid="leases-pagination"
		/>
	{/if}
</section>
