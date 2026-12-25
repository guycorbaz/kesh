<script lang="ts">
	/**
	 * La liste des baux (Story 80-1b), à la charte d'interface (Story 80-1d) : 50 lignes par page
	 * (TA4) ; la case des archivés et la page vivent dans l'adresse (`?includeArchived=true`,
	 * `?offset=<n>`, noms de l'API ; TA10), lues par des `$derived` sur `page.url` et écrites par
	 * `goto(…, { replaceState })` : *Retour* depuis une fiche ramène la même vue ; une relecture garde
	 * le tableau, atténué, sous `aria-busy` (TA6) ; une lecture en échec est un `Notice` avec
	 * *Réessayer* (TA7) ; une ligne archivée est atténuée et garde sa pastille (TA12).
	 */
	import { Plus } from '@lucide/svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { Amount } from '$lib/components/ui/amount';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { Pagination } from '$lib/components/ui/pagination';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import * as Table from '$lib/components/ui/table';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { formatAmountOr } from '$lib/shared/utils/amount-format';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { listLeases } from '$lib/features/leases/leases.api';
	import type { LeaseListItem } from '$lib/features/leases/leases.types';
	import { leaseStateTone } from '$lib/features/leases/lease-status-tone';
	import {
		LEASE_PAGE_SIZE,
		lastPageOffset,
		leaseListSearch,
		leaseListStateFromUrl,
		leaseStateLabel,
		vatCodeIssueText,
		type LeaseListState
	} from '$lib/features/leases/lease-helpers';

	let items = $state<LeaseListItem[]>([]);
	let total = $state(0);
	let loading = $state(true);
	// La lecture a échoué : la liste ne dit pas « Aucun bail », qui serait faux.
	let loadError = $state(false);
	// La vue vient de l'adresse ; une valeur illisible y retombe sur le défaut.
	const view = $derived(leaseListStateFromUrl(page.url.searchParams));
	const includeArchived = $derived(view.includeArchived);
	const offset = $derived(view.offset);
	// Seule la réponse la plus récente écrit (changements rapides de page ou de case).
	let loadSeq = 0;

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	/** Écrit la vue dans l'adresse, sans entrée d'historique ; la relecture suit `page.url`. */
	function navigate(next: LeaseListState) {
		void goto(`/leases${leaseListSearch(next)}`, { replaceState: true, keepFocus: true, noScroll: true });
	}

	async function load(v: LeaseListState) {
		const seq = ++loadSeq;
		loading = true;
		loadError = false;
		try {
			const res = await listLeases({ includeArchived: v.includeArchived, limit: LEASE_PAGE_SIZE, offset: v.offset });
			if (seq !== loadSeq) return;
			// La page courante s'est vidée (fiches archivées entre-temps) : retour à la dernière page,
			// écrite dans l'adresse.
			const last = lastPageOffset(res.total, LEASE_PAGE_SIZE);
			if (res.items.length === 0 && res.total > 0 && last < v.offset) {
				navigate({ ...v, offset: last });
				return;
			}
			items = res.items;
			total = res.total;
		} catch {
			if (seq !== loadSeq) return;
			// L'avis de la liste et son *Réessayer* disent seuls l'échec (patron d'`invoices/+page.svelte`) :
			// pas de toast, qui doublerait l'avis et lui survivrait après une relecture réussie.
			loadError = true;
			items = [];
			total = 0;
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	// Relit à chaque changement de page ou de case (de l'adresse).
	$effect(() => {
		void load({ includeArchived, offset });
	});

	function onToggleArchived(e: Event) {
		navigate({ includeArchived: (e.currentTarget as HTMLInputElement).checked, offset: 0 });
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
			checked={includeArchived}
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
		<!-- Charte TA7 : une erreur de chargement n'est jamais une liste vide. -->
		<Notice tone="erreur" data-testid="leases-load-error">
			{i18nMsg('leases-list-load-error', 'Les baux n’ont pas pu être chargés.')}
			{#snippet action()}
				<Button
					variant="outline"
					size="sm"
					data-testid="leases-list-retry"
					onclick={() => void load({ includeArchived, offset })}
				>
					{i18nMsg('leases-list-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	{:else if items.length === 0}
		<EmptyState data-testid="leases-empty">
			{i18nMsg(
				'leases-empty',
				'Aucun bail. Une fiche de bail tient, pour un locataire et un objet loué, le loyer avec son historique, le compte et la TVA : créez la première avec le bouton « Nouveau bail ».'
			)}
		</EmptyState>
	{:else}
		<!-- Charte TA6 : pendant une relecture, l'ancien contenu reste, atténué, sous `aria-busy`. -->
		<div
			data-testid="leases-results"
			aria-busy={loading ? 'true' : undefined}
			class={loading ? 'opacity-60 transition-opacity' : 'transition-opacity'}
		>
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
					<!-- Charte TA12 : une fiche archivée reste lisible, atténuée, avec sa pastille. -->
					<Table.Row data-testid="lease-row-{l.id}" class={l.active ? undefined : 'text-text-muted'}>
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
								<!-- Story 80-1c : l'avertissement du code TVA, jugé par le serveur au prochain loyer
								     (`null` pour un bail archivé ou terminé). -->
								{#if l.vatCodeIssue !== null}
									<Tooltip.Root>
										<Tooltip.Trigger>
											<StatusBadge
												tone="warning"
												label={i18nMsg('leases-vat-issue-badge', 'Code TVA à revoir')}
												data-testid="lease-vat-issue-{l.id}"
											/>
										</Tooltip.Trigger>
										<Tooltip.Content class="max-w-xs">
											{vatCodeIssueText(l.vatCodeIssue)}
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
			onoffset={(o) => navigate({ includeArchived, offset: o })}
			data-testid="leases-pagination"
		/>
		</div>
	{/if}
</section>
