<script lang="ts">
	/**
	 * Liste des factures fournisseurs — Story 12.2.
	 *
	 * Story 30-2b (#685, AC10, C-30-2-11) : le formulaire de saisie en ligne de cette page
	 * a disparu au profit de la page `/supplier-invoices/new` (composant
	 * `SupplierInvoiceForm`, une seule définition) ; « Enregistrer une facture » y mène,
	 * pour les rôles qui peuvent créer (Comptable+).
	 *
	 * Story v017-4b (#849, #831 ; AC-21) :
	 * - le statut s'affiche en **pastille** (`StatusBadge`, Story 98-1) — « Brouillon »,
	 *   « Validée » (l'état stocké `open`, décision Q4), « Payée », « Annulée » ;
	 * - les factures **annulées** sont masquées par défaut (C-v017-4-14, C-v017-4-21) : la
	 *   liste demande `?status=draft,open,paid`. Leur écriture d'achat et sa contre-passation
	 *   restent au journal (limite L6) ;
	 * - le TTC s'affiche aux **décimales exactes** (`formatExactAmount`, #831) : un total
	 *   sous le centime ne s'arrondit plus à deux décimales.
	 *
	 * Story v0172-correctifs (#870, C-v0172b-7, C-v0172b-26) — la liste **se pagine** (50 par
	 * page, *Précédent* / *Suivant*, le total) et **se filtre par statut depuis l'adresse** :
	 * `?status=` (une ou plusieurs valeurs parmi `draft`, `open`, `paid`, `cancelled`, séparées par
	 * des virgules), `?cancelled=1` (ancien lien : les quatre statuts), `?offset=`, `?limit=`
	 * (borné à [1, 200], comme le serveur). L'adresse est la **source de vérité**, lue de façon
	 * réactive (`page.url`, `$derived`) : un lien vers `/supplier-invoices` depuis la page filtrée,
	 * ou le retour arrière, relit la liste. Les gestes (boutons, cases) **naviguent**, ils ne posent
	 * pas d'état local. Le filtre ne porte que sur le statut : depuis le contrôle de clôture K8, la
	 * liste montre les brouillons de tous les exercices.
	 *
	 * Story 99-3 (#1584) — le statut se choisit à l'écran par **quatre cases à cocher** (Brouillon,
	 * Validée, Payée, Annulée), plusieurs à la fois (l'un ou l'autre) ; la lecture, l'écriture
	 * canonique et la bascule sont des fonctions pures (`supplier-invoice-status-filter.ts`). La
	 * dernière case cochée est désactivée ; le lien « Statuts par défaut » (hors défaut)
	 * réinitialise. Le contrôle remplace la case « Afficher les factures annulées » et le bandeau.
	 *
	 * Story 33-1b (#926) — deux colonnes, **N° interne** (triable) et **N° fournisseur** ;
	 * `?sort=internalNumber`, `?order=asc|desc` et `?q=` (numéro interne, numéro et nom du
	 * fournisseur) passent par l'adresse, comme le reste : tri et recherche se font au serveur,
	 * la liste étant paginée, et un geste ramène `offset` à 0.
	 */
	import { onDestroy, untrack } from 'svelte';
	import { beforeNavigate, goto } from '$app/navigation';
	import { page } from '$app/state';
	import { openFromRow } from '$lib/shared/navigation/open-from-row';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { listSupplierInvoices } from '$lib/features/supplier-invoices/supplier-invoices.api';
	import { Amount } from '$lib/components/ui/amount';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { Button } from '$lib/components/ui/button';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { Pagination } from '$lib/components/ui/pagination';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import { Notice } from '$lib/components/ui/notice';
	import { IconLink } from '$lib/components/ui/icon-link';
	import * as Table from '$lib/components/ui/table';
	import { Eye, Plus } from '@lucide/svelte';
	import { supplierInvoiceStatusLabel } from '$lib/features/supplier-invoices/supplier-invoice-helpers';
	import {
		STATUSES,
		isDefaultSelection,
		isEverySelection,
		isLastChecked,
		parseStatusFilter,
		statusFilterParam,
		statusesToRequest,
		toggleStatus,
	} from '$lib/features/supplier-invoices/supplier-invoice-status-filter';
	import { supplierInvoiceStatusTone } from '$lib/features/supplier-invoices/supplier-invoice-status-tone';
	import { formatExactAmount } from '$lib/features/invoices/invoice-helpers';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import type {
		SupplierInvoiceListItemResponse,
		SupplierInvoiceStatus,
	} from '$lib/features/supplier-invoices/supplier-invoices.types';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	/** Taille de page par défaut et bornes de `?limit=` — celles du serveur. */
	const DEFAULT_LIMIT = 50;
	const MAX_LIMIT = 200;

	/** Un entier de l'adresse, ou `null` s'il n'en est pas un. */
	function intParam(raw: string | null): number | null {
		if (raw === null || !/^\d+$/.test(raw)) return null;
		const n = Number(raw);
		return Number.isSafeInteger(n) ? n : null;
	}

	/** Les statuts cochés, lus de l'adresse (`?status=`, ancien `?cancelled=1`) ; le défaut sans l'un ni l'autre. */
	const selected = $derived(
		parseStatusFilter(
			page.url.searchParams.get('status'),
			page.url.searchParams.get('cancelled'),
		),
	);
	const isDefault = $derived(isDefaultSelection(selected));
	const offset = $derived(intParam(page.url.searchParams.get('offset')) ?? 0);
	const limit = $derived.by(() => {
		const n = intParam(page.url.searchParams.get('limit'));
		return n === null || n < 1 ? DEFAULT_LIMIT : Math.min(n, MAX_LIMIT);
	});
	/** La recherche de l'adresse ; une valeur blanche ne filtre pas. */
	const searchTerm = $derived((page.url.searchParams.get('q') ?? '').trim());
	/** Le tri de l'adresse : une seule colonne, toute autre valeur est ignorée. */
	const sortedByNumber = $derived(page.url.searchParams.get('sort') === 'internalNumber');
	const sortOrder = $derived.by((): 'asc' | 'desc' =>
		page.url.searchParams.get('order') === 'desc' ? 'desc' : 'asc',
	);

	/** Le champ de recherche ; l'adresse ne suit qu'après la frappe temporisée. */
	let searchInput = $state('');
	let searchTimer: ReturnType<typeof setTimeout> | undefined;
	const SEARCH_DEBOUNCE_MS = 300;

	// L'adresse change sans passer par le champ (lien, retour arrière) : le champ la suit, sauf si
	// les deux textes ne diffèrent que par des blancs aux bords — l'adresse ne porte pas un blanc
	// seul, et l'espace qu'on vient de taper s'effacerait (#947). `untrack` : la frappe ne relance pas
	// l'effet.
	$effect(() => {
		const term = page.url.searchParams.get('q') ?? '';
		if (searchTimer !== undefined) return;
		if (untrack(() => searchInput).trim() !== term.trim()) searchInput = term;
	});

	/**
	 * #1340 — la borne du serveur, en caractères, sur le texte envoyé (rogné). Au-delà, aucune
	 * recherche ne part : la liste affichée reste, et le motif se lit sous le champ.
	 */
	const SEARCH_MAX = 128;
	const tropLongue = (value: string) => [...value.trim()].length > SEARCH_MAX;
	const searchTooLong = $derived(tropLongue(searchInput));

	function onSearchInput(value: string): void {
		searchInput = value;
		if (tropLongue(value)) {
			cancelPendingSearch();
			return;
		}
		clearTimeout(searchTimer);
		searchTimer = setTimeout(() => {
			searchTimer = undefined;
			navigate({ q: value.trim() === '' ? null : value, offset: null }, { replaceState: true });
		}, SEARCH_DEBOUNCE_MS);
	}

	function cancelPendingSearch(): void {
		clearTimeout(searchTimer);
		searchTimer = undefined;
	}

	// Une frappe en attente ne ramène personne à la liste : elle s'annule dès que l'on part
	// vers un autre écran, une navigation lente restant sinon exposée au minuteur, et au
	// démontage. Un geste dans la liste (tri, page) la garde : elle s'y ajoutera.
	beforeNavigate(({ to }) => {
		if (to?.url.pathname !== page.url.pathname) cancelPendingSearch();
	});
	onDestroy(cancelPendingSearch);

	/** En-tête N° interne : non trié → croissant → décroissant → croissant. */
	function toggleNumberSort(): void {
		const next = sortedByNumber && sortOrder === 'asc' ? 'desc' : 'asc';
		navigate({ sort: 'internalNumber', order: next, offset: null });
	}

	let items = $state<SupplierInvoiceListItemResponse[]>([]);
	let total = $state(0);
	let loading = $state(true);
	/** Le texte de l'erreur de la dernière lecture, `''` si elle a réussi (101-3, #1987). */
	let loadError = $state('');

	/** L'adresse de la liste avec les paramètres `changes` appliqués à l'adresse courante (`null` retire le paramètre). */
	function hrefWith(changes: Record<string, string | null>): string {
		const params = new URLSearchParams(page.url.searchParams);
		for (const [k, v] of Object.entries(changes)) {
			if (v === null || (k === 'offset' && v === '0')) params.delete(k);
			else params.set(k, v);
		}
		// Les virgules du filtre de statut restent lisibles : `?status=draft,open`.
		const qs = params.toString().replace(/%2C/gi, ',');
		return `/supplier-invoices${qs ? `?${qs}` : ''}`;
	}

	/**
	 * Navigue vers la liste avec les paramètres `changes` appliqués à l'adresse courante
	 * (`null` retire le paramètre). `offset` 0 ne s'écrit pas.
	 */
	function navigate(
		changes: Record<string, string | null>,
		opts: { replaceState?: boolean } = {},
	): void {
		void goto(hrefWith(changes), {
			keepFocus: true,
			noScroll: true,
			replaceState: opts.replaceState ?? false,
		});
	}

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);

	/** Les quatre cases du filtre, pour lire ce que l'utilisateur vient de cocher. */
	let filterGroup: HTMLFieldSetElement | undefined;
	const boxes: Partial<Record<SupplierInvoiceStatus, HTMLInputElement>> = {};

	/**
	 * Une case du filtre : écrit `status` (la sélection canonique, rien pour le défaut) et retire
	 * `cancelled`. La sélection de départ est celle que **les cases montrent** (la case cliquée
	 * remise dans son état d'avant), non celle de l'adresse : deux clics avant la navigation
	 * s'additionnent au lieu de s'écraser, et les cases disent la même chose que l'adresse.
	 */
	function toggle(status: SupplierInvoiceStatus, box: HTMLInputElement): void {
		const before = STATUSES.filter((s) => (s === status ? !box.checked : boxes[s]?.checked));
		const next = toggleStatus(before, status);
		if (next.length === before.length) {
			// Refus (dernière case cochée, clic forcé) : la case garde son état.
			box.checked = before.includes(status);
			return;
		}
		navigate({ status: statusFilterParam(next), cancelled: null, offset: null });
	}

	/** « Statuts par défaut » : ni `status`, ni `cancelled`, ni `offset` ; `q`, `sort`, `order`, `limit` gardés. */
	const RESET_CHANGES = { status: null, cancelled: null, offset: null };
	const resetHref = $derived(hrefWith(RESET_CHANGES));

	/**
	 * Le clic simple navigue sans recharger ; avec Ctrl, Méta, Maj, Alt ou le bouton du milieu, le
	 * navigateur garde son geste (nouvel onglet). Le lien disparaît une fois activé : le focus passe
	 * au contrôle (`fieldset`), pour ne pas retomber en tête de page.
	 */
	function resetStatuses(e: MouseEvent): void {
		if (e.button !== 0 || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
		e.preventDefault();
		filterGroup?.focus();
		navigate(RESET_CHANGES);
	}

	/**
	 * Revue P1 (B-4 = E-8) — le jeton de la dernière lecture : deux bascules rapprochées des
	 * cases lancent deux lectures ; seule la réponse de la plus récente s'affiche, sans
	 * quoi les cases pourraient dire « masquées » au-dessus d'une liste qui les montre.
	 */
	let requestSeq = 0;

	async function load(
		statuses: SupplierInvoiceStatus[] | undefined,
		off: number,
		lim: number,
		q: string,
		sorted: boolean,
		order: 'asc' | 'desc',
	) {
		const seq = ++requestSeq;
		// Tête de chaque lecture : une relecture dont la liste est vide dit « Chargement… » ; un tableau
		// déjà affiché reste affiché (rendu `loading && items.length === 0`, 98-4, charte TA6).
		loading = true;
		loadError = '';
		try {
			const res = await listSupplierInvoices({
				limit: lim,
				offset: off,
				...(statuses ? { status: statuses } : {}),
				...(q ? { q } : {}),
				...(sorted ? { sort: 'internalNumber' as const, order } : {}),
			});
			if (seq !== requestSeq) return;
			// Page au-delà du total (dernière ligne supprimée, signet ancien) : la
			// dernière page, sans nouvelle entrée d'historique.
			if (res.items.length === 0 && res.total > 0 && off > 0) {
				navigate(
					{ offset: String(Math.floor((res.total - 1) / lim) * lim) },
					{ replaceState: true },
				);
				return;
			}
			items = res.items;
			total = res.total;
		} catch (err) {
			if (seq !== requestSeq) return;
			// 101-3 (#1987) : toujours un texte, jamais la liste précédente ni une liste vide.
			loadError = errorMessageOf(
				err,
				i18nMsg('supplier-invoices-load-error', 'Les factures fournisseurs n\'ont pas pu être chargées.'),
			);
			items = [];
			total = 0;
		} finally {
			if (seq === requestSeq) loading = false;
		}
	}

	/** Relit la liste avec le tri, les filtres et la page courants (bouton *Réessayer*), sans naviguer. */
	function reload(): void {
		void load(statusesToRequest(selected), offset, limit, searchTerm, sortedByNumber, sortOrder);
	}

	// L'adresse change (geste, lien, retour arrière) : la liste se relit.
	$effect(() => {
		void load(statusesToRequest(selected), offset, limit, searchTerm, sortedByNumber, sortOrder);
	});
</script>

<svelte:head>
	<title>{i18nMsg('supplier-invoices-title', 'Factures fournisseurs')} — Kesh</title>
</svelte:head>

<PageHeader title={i18nMsg('supplier-invoices-title', 'Factures fournisseurs')}>
	{#snippet actions()}
		{#if canWrite}
			<Button data-testid="supplier-invoice-new" href="/supplier-invoices/new">
				<Plus class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('supplier-invoices-new', 'Enregistrer une facture')}
			</Button>
		{/if}
	{/snippet}
</PageHeader>

<fieldset
	bind:this={filterGroup}
	tabindex="-1"
	class="mb-4 flex flex-wrap items-center gap-x-4 gap-y-1 text-sm"
	data-testid="supplier-invoices-status-filter"
>
	<legend class="float-left mr-4 font-medium">
		{i18nMsg('supplier-invoices-status-filter-legend', 'Statut')}
	</legend>
	{#each STATUSES as status (status)}
		<label class="flex items-center gap-2">
			<input
				type="checkbox"
				data-testid={`supplier-invoices-status-${status}`}
				checked={selected.includes(status)}
				disabled={selected.includes(status) && isLastChecked(selected)}
				bind:this={boxes[status]}
				onchange={(e) => toggle(status, e.currentTarget)}
			/>
			{supplierInvoiceStatusLabel(status)}
		</label>
	{/each}
	{#if !isDefault}
		<a
			class={LINK_CLASS}
			href={resetHref}
			data-testid="supplier-invoices-status-reset"
			onclick={resetStatuses}
		>
			{i18nMsg('supplier-invoices-status-reset', 'Statuts par défaut')}
		</a>
	{/if}
</fieldset>

<label class="mb-4 block max-w-md text-sm">
	<span class="mb-1 block">
		{i18nMsg('supplier-invoices-search-label', 'Rechercher un numéro ou un fournisseur')}
	</span>
	<input
		type="search"
		class="w-full rounded border px-2 py-1"
		data-testid="supplier-invoices-search"
		value={searchInput}
		oninput={(e) => onSearchInput(e.currentTarget.value)}
		aria-invalid={searchTooLong}
		aria-describedby={searchTooLong ? 'supplier-invoices-search-too-long' : undefined}
	/>
</label>
{#if searchTooLong}
	<p
		id="supplier-invoices-search-too-long"
		class="-mt-3 mb-4 text-sm text-destructive"
		role="alert"
		data-testid="supplier-invoices-search-too-long"
	>
		{i18nMsg('supplier-invoices-search-too-long', 'Recherche trop longue : 128 caractères au plus.')}
	</p>
{/if}

{#if loading && items.length === 0}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<!-- Story 101-3 (#1987, charte TA7) : une erreur de chargement n'est jamais une liste vide. -->
	<Notice tone="erreur" data-testid="supplier-invoices-load-error">
		{loadError}
		{#snippet action()}
			<Button variant="outline" size="sm" data-testid="supplier-invoices-retry" onclick={reload}>
				{i18nMsg('supplier-invoices-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else if items.length === 0}
	<!-- Revue de code P1 (B-4 = E-4) : le message dit ce qui est vide — le filtre, la liste
	     sans les annulées, ou toute la liste. -->
	<EmptyState data-testid="supplier-invoices-empty">
		{#if searchTerm}
			{i18nMsg('supplier-invoices-empty-search', 'Aucune facture ne correspond à « { $term } ».', {
				term: searchTerm,
			})}
		{:else if isDefault}
			{i18nMsg(
				'supplier-invoices-empty-active',
				'Aucune facture fournisseur à afficher : les factures annulées sont masquées.',
			)}
		{:else if isEverySelection(selected)}
			{i18nMsg('supplier-invoices-empty', 'Aucune facture fournisseur enregistrée.')}
		{:else if selected.length === 1}
			{i18nMsg('supplier-invoices-empty-filtered', 'Aucune facture « { $status } ».', {
				status: supplierInvoiceStatusLabel(selected[0]),
			})}
		{:else}
			{i18nMsg(
				'supplier-invoices-empty-filtered-several',
				'Aucune facture ne correspond aux statuts choisis.',
			)}
		{/if}
	</EmptyState>
{:else}
	<Table.Root data-testid="supplier-invoices-table">
		<Table.Header>
			<Table.Row>
				<Table.SortHead
					direction={sortedByNumber ? sortOrder : null}
					onsort={toggleNumberSort}
					data-testid="supplier-invoices-sort-internal-number"
				>
					{i18nMsg('supplier-invoices-col-internal-number', 'N° interne')}
				</Table.SortHead>
				<Table.Head>{i18nMsg('supplier-invoices-col-number', 'N° fournisseur')}</Table.Head>
				<Table.Head>{i18nMsg('supplier-invoices-col-supplier', 'Fournisseur')}</Table.Head>
				<Table.Head>{i18nMsg('supplier-invoices-col-date', 'Date')}</Table.Head>
				<Table.Head>{i18nMsg('supplier-invoices-col-due', 'Échéance')}</Table.Head>
				<Table.Head>{i18nMsg('supplier-invoices-col-status', 'Statut')}</Table.Head>
				<Table.Head class="text-right">{i18nMsg('supplier-invoices-col-total', 'TTC')}</Table.Head>
				<Table.Head class="text-right">{i18nMsg('supplier-invoices-col-actions', 'Actions')}</Table.Head>
			</Table.Row>
		</Table.Header>
		<Table.Body>
			{#each items as inv (inv.id)}
				<Table.Row
					class="cursor-pointer"
					data-testid="supplier-invoice-row"
					onclick={(e: MouseEvent) => openFromRow(e, `/supplier-invoices/${inv.id}`)}
				>
					<Table.Cell class="tabular-nums" data-testid="supplier-invoice-row-internal-number"
						>{inv.internalNumber ?? '—'}</Table.Cell
					>
					<Table.Cell class="whitespace-normal tabular-nums" data-testid="supplier-invoice-row-supplier-number"
						>{inv.supplierInvoiceNumber ?? '—'}</Table.Cell
					>
					<Table.Cell class="whitespace-normal">{inv.contactName}</Table.Cell>
					<!-- Story v0171 (#871) : dates en forme suisse. -->
					<Table.Cell data-testid="supplier-invoice-row-date">{formatSwissDate(inv.invoiceDate)}</Table.Cell>
					<Table.Cell data-testid="supplier-invoice-row-due">
						{inv.dueDate ? formatSwissDate(inv.dueDate) : '—'}
					</Table.Cell>
					<Table.Cell>
						<StatusBadge
							tone={supplierInvoiceStatusTone(inv.status)}
							label={supplierInvoiceStatusLabel(inv.status)}
							data-testid="supplier-invoice-status-badge"
							data-status={inv.status}
						/>
					</Table.Cell>
					<Table.Cell class="text-right" data-testid="supplier-invoice-row-total"
						><Amount value={formatExactAmount(inv.totalAmount)} /></Table.Cell
					>
					<Table.Cell>
						<div class="flex justify-end">
							<IconLink
								href={`/supplier-invoices/${inv.id}`}
								label={i18nMsg('supplier-invoices-view-aria', 'Voir la facture { $ref }', {
									ref: inv.internalNumber ?? inv.supplierInvoiceNumber ?? inv.contactName,
								})}
								data-testid="supplier-invoice-open"
							>
								<Eye class="h-4 w-4" aria-hidden="true" />
							</IconLink>
						</div>
					</Table.Cell>
				</Table.Row>
			{/each}
		</Table.Body>
	</Table.Root>
	<Pagination
		{total}
		{offset}
		{limit}
		count={total > 1
			? i18nMsg('supplier-invoices-count-other', '{ $count } factures', { count: total })
			: i18nMsg('supplier-invoices-count-one', '{ $count } facture', { count: total })}
		onoffset={(o) => navigate({ offset: String(o) })}
		data-testid="supplier-invoices"
	/>
{/if}
