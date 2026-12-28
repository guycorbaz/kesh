<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { DateInput } from '$lib/components/ui/date-input';
	import { Amount } from '$lib/components/ui/amount';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { Pagination } from '$lib/components/ui/pagination';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import { Notice } from '$lib/components/ui/notice';
	import { IconLink } from '$lib/components/ui/icon-link';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Table from '$lib/components/ui/table';
	import { Plus, Pencil, Eye } from '@lucide/svelte';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { filtreDeLAdresse } from '$lib/shared/utils/date-filtre';
	import { REPLI_ERR_DATE_FORMAT } from '$lib/shared/utils/swiss-date-parse';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';

	import { listInvoices, deleteInvoice } from '$lib/features/invoices/invoices.api';
	import { numberFreedText } from '$lib/features/invoices/external-invoice';
	// ⛔ Story 25-2-b-2 (#440) — cet écran n'avait AUCUNE notion de rôle : son
	// bouton « Supprimer » était offert à tous. C'est le **second chemin de
	// suppression d'un brouillon**, jumeau de celui de la fiche, et quatre
	// passes de validation n'en avaient énuméré qu'un.
	import { authState } from '$lib/app/stores/auth.svelte';
	import type {
		InvoiceListItemResponse,
		InvoiceSortBy,
		InvoiceStatus,
		PausedFilter,
		PaymentStatusFilter,
		SortDirection,
	} from '$lib/features/invoices/invoices.types';
	import {
		parsePaymentParam,
		paymentOptionAllowed,
		reconcileStatusAndPayment,
		statusOptionAllowed,
	} from '$lib/features/invoices/invoice-list-filters';
	import { formatInvoiceTotal } from '$lib/features/invoices/invoice-helpers';
	import { invoiceStatusTone } from '$lib/features/invoices/invoice-status-tone';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import DunningPausedBadge from '$lib/features/invoices/DunningPausedBadge.svelte';
	// Story 58-4 (#339) : la page entière passe par i18nMsg (balisage, attributs, `<title>`,
	// messages). Le test `invoices-list-page-i18n.test.ts` en tient la liste fermée.
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import ContactPicker from '$lib/components/invoices/ContactPicker.svelte';
	import type { ContactResponse } from '$lib/features/contacts/contacts.types';
	import { getContact } from '$lib/features/contacts/contacts.api';

	let items = $state<InvoiceListItemResponse[]>([]);
	let total = $state(0);
	// `true` à l'ouverture : tant que `initFromUrl` n'a pas fini (dont l'`await getContact` d'une adresse à
	// `?contactId=`), l'écran dit « Chargement… » et jamais « Aucune facture. » (101-3, #1987).
	let loading = $state(true);
	/** Le texte de l'erreur de la dernière lecture, `''` si elle a réussi (101-3, #1987). */
	let loadError = $state('');

	let search = $state('');
	let effectiveSearch = $state('');
	let statusFilter = $state<InvoiceStatus | ''>('');
	let contactFilter = $state<ContactResponse | null>(null);
	// Story 119-3 (#2137) : le contact demandé par l'adresse, quand il n'a pas pu être lu. Le filtre reste
	// posé, sur son seul numéro, et un avis le dit ; l'oublier montrerait tous les contacts sans un mot.
	let contactIdSansNom = $state<number | null>(null);
	const contactIdFiltre = $derived(contactFilter?.id ?? contactIdSansNom);
	let dateFromFilter = $state('');
	let dateToFilter = $state('');
	/** Le texte d'un champ de date est-il illisible (98-6) ? Le filtre garde alors sa dernière date (Q2) et la liste ne se relance pas (C-9). */
	let fromInvalide = $state(false);
	let toInvalide = $state(false);
	/** Story 21-6a (D10). `all` = défaut, ne filtre rien et n'est pas écrit en URL. */
	let pausedFilter = $state<PausedFilter>('all');
	/**
	 * Story 99-4 (#1984). `all` = Toutes, défaut : aucune facture écartée, jamais écrit en
	 * URL ni envoyé. Seules les factures validées ont un paiement (voir `invoice-list-filters`).
	 */
	let paymentFilter = $state<PaymentStatusFilter>('all');
	let sortBy = $state<InvoiceSortBy>('Date');
	let sortDirection = $state<SortDirection>('Desc');
	let limit = $state(20);
	let offset = $state(0);

	let debounceHandle: ReturnType<typeof setTimeout> | null = null;
	let mounted = $state(false);
	let loadSeq = 0;

	// Effacer reste réservé à l'Administrateur (#219) — l'asymétrie assumée
	// avec la dévalidation, ouverte au Comptable.
	let isAdmin = $derived(authState.currentUser?.role === 'Admin');
	// #1986 : `POST` et `PUT /invoices` sont Comptable+ ; un rôle ne voit pas ce qu'il ne peut pas faire.
	let canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);
	let deleteOpen = $state(false);
	let deleteTarget = $state<InvoiceListItemResponse | null>(null);
	let deleteSubmitting = $state(false);
	let deleteError = $state('');

	const VALID_STATUS: InvoiceStatus[] = ['draft', 'validated', 'cancelled'];
	// Story 90-1 (#1874) : la colonne montre le TTC et trie sur lui ; un favori
	// `?sortBy=TotalAmount` (l'ancien tri sur le HT) retombe sur le tri par défaut.
	const VALID_SORT_BY: InvoiceSortBy[] = ['Date', 'TotalTtc', 'ContactName', 'CreatedAt'];
	const VALID_SORT_DIR: SortDirection[] = ['Asc', 'Desc'];
	const VALID_PAUSED: PausedFilter[] = ['all', 'paused', 'not-paused'];

	async function initFromUrl() {
		const params = page.url.searchParams;
		search = params.get('search') ?? '';
		effectiveSearch = search;
		const rawStatus = params.get('status') ?? '';
		statusFilter = (VALID_STATUS as string[]).includes(rawStatus)
			? (rawStatus as InvoiceStatus)
			: '';
		dateFromFilter = filtreDeLAdresse(params.get('dateFrom'));
		dateToFilter = filtreDeLAdresse(params.get('dateTo'));
		const rawPaused = params.get('paused') ?? 'all';
		pausedFilter = (VALID_PAUSED as string[]).includes(rawPaused)
			? (rawPaused as PausedFilter)
			: 'all';
		// Story 99-4 : valeur inconnue → Toutes ; le paiement l'emporte sur un statut sans paiement
		// (lien fait à la main) et `syncUrl` réécrit l'adresse cohérente.
		({ status: statusFilter, payment: paymentFilter } = reconcileStatusAndPayment(
			statusFilter,
			parsePaymentParam(params.get('paymentStatus')),
		));
		const rawContactId = parseInt(params.get('contactId') ?? '', 10);
		// Await avant `mounted = true` pour éviter qu'un premier `load()` parte
		// sans le filtre contact — sinon l'utilisateur voit brièvement une liste
		// non filtrée alors que l'URL réclame le filtre.
		if (Number.isFinite(rawContactId) && rawContactId > 0) {
			try {
				contactFilter = await getContact(rawContactId);
			} catch {
				// Un contact choisi pendant la lecture l'emporte : ni filtre sans nom, ni avis.
				if (contactFilter === null) contactIdSansNom = rawContactId;
			}
		}
		const rawSortBy = params.get('sortBy') ?? 'Date';
		sortBy = (VALID_SORT_BY as string[]).includes(rawSortBy)
			? (rawSortBy as InvoiceSortBy)
			: 'Date';
		const rawSortDir = params.get('sortDirection') ?? 'Desc';
		sortDirection = (VALID_SORT_DIR as string[]).includes(rawSortDir)
			? (rawSortDir as SortDirection)
			: 'Desc';
		limit = Math.min(100, Math.max(1, parseInt(params.get('limit') ?? '20', 10) || 20));
		offset = Math.max(0, parseInt(params.get('offset') ?? '0', 10) || 0);
		mounted = true;
	}

	onMount(() => {
		initFromUrl();
		return () => {
			if (debounceHandle) clearTimeout(debounceHandle);
		};
	});

	function syncUrl() {
		const p = new URLSearchParams();
		// Si la plage de dates est invalide, on vide explicitement les deux
		// paramètres pour ne pas bookmarker un état trompeur (l'URL précédente
		// valide devient sinon masquée par une saisie invalide).
		if (dateRangeError) {
			if (effectiveSearch) p.set('search', effectiveSearch);
			if (statusFilter) p.set('status', statusFilter);
			if (contactIdFiltre !== null) p.set('contactId', String(contactIdFiltre));
			// Story 21-6a : `paused` doit être écrit dans les DEUX branches de
			// syncUrl — l'omettre ici perdrait silencieusement le filtre dès
			// qu'une plage de dates est invalide.
			if (pausedFilter !== 'all') p.set('paused', pausedFilter);
			// Story 99-4 : idem pour `paymentStatus` (les DEUX branches).
			if (paymentFilter !== 'all') p.set('paymentStatus', paymentFilter);
			if (sortBy !== 'Date') p.set('sortBy', sortBy);
			if (sortDirection !== 'Desc') p.set('sortDirection', sortDirection);
			if (limit !== 20) p.set('limit', String(limit));
			if (offset !== 0) p.set('offset', String(offset));
			const s2 = p.toString();
			goto(`/invoices${s2 ? `?${s2}` : ''}`, {
				replaceState: true,
				keepFocus: true,
				noScroll: true,
			});
			return;
		}
		if (effectiveSearch) p.set('search', effectiveSearch);
		if (statusFilter) p.set('status', statusFilter);
		if (contactIdFiltre !== null) p.set('contactId', String(contactIdFiltre));
		if (dateFromFilter) p.set('dateFrom', dateFromFilter);
		if (dateToFilter) p.set('dateTo', dateToFilter);
		if (pausedFilter !== 'all') p.set('paused', pausedFilter);
		if (paymentFilter !== 'all') p.set('paymentStatus', paymentFilter);
		if (sortBy !== 'Date') p.set('sortBy', sortBy);
		if (sortDirection !== 'Desc') p.set('sortDirection', sortDirection);
		if (limit !== 20) p.set('limit', String(limit));
		if (offset !== 0) p.set('offset', String(offset));
		const s = p.toString();
		goto(`/invoices${s ? `?${s}` : ''}`, { replaceState: true, keepFocus: true, noScroll: true });
	}

	// La plage ne se juge que si les deux dates sont lisibles (C-9) : sinon, elle porterait sur une date que
	// l'écran ne montre plus (la valeur gardée), et seul le message de format s'affiche.
	let dateRangeError = $derived(
		!fromInvalide && !toInvalide && dateFromFilter && dateToFilter && dateFromFilter > dateToFilter
			? i18nMsg(
					'invoice-filter-date-range-error',
					'La date « Depuis » doit être antérieure ou égale à « Jusqu\'à »',
				)
			: '',
	);

	async function load() {
		// Un champ de date illisible gèle la liste (C-9, variante A), pour TOUS les appelants (l'effet,
		// la suppression d'un brouillon) : aucune requête, donc jamais de plage inversée gardée envoyée au
		// serveur (400), ni liste vidée ni notification. La garde précède `loadSeq`.
		if (fromInvalide || toInvalide) {
			loading = false;
			return;
		}
		// Guard client : évite l'aller-retour 400 et l'affichage d'une liste vide trompeuse.
		if (dateRangeError) {
			items = [];
			total = 0;
			loading = false;
			return;
		}
		// L'avis d'une erreur antérieure ne se lève qu'à une vraie lecture : les gardes ci-dessus n'ont rien
		// relu, et l'avis ne cède pas la place à « Aucune facture. » (101-3).
		loadError = '';
		const seq = ++loadSeq;
		loading = true;
		let replie = false;
		try {
			// Story 99-4 : jamais un statut sans paiement avec un paiement (le serveur le refuse).
			const envoi = reconcileStatusAndPayment(statusFilter, paymentFilter);
			const res = await listInvoices({
				search: effectiveSearch || undefined,
				status: envoi.status || undefined,
				contactId: contactIdFiltre ?? undefined,
				dateFrom: dateFromFilter || undefined,
				dateTo: dateToFilter || undefined,
				paused: pausedFilter,
				paymentStatus: envoi.payment,
				sortBy,
				sortDirection,
				limit,
				offset,
			});
			if (seq !== loadSeq) return;
			// Page au-delà du total (la dernière facture de la dernière page vient d'être
			// supprimée) : la dernière page, que `$effect` relit ; la liste n'est jamais vide.
			const derniere = Math.floor((res.total - 1) / limit) * limit;
			if (res.items.length === 0 && res.total > 0 && derniere < offset) {
				replie = true;
				offset = derniere;
				return;
			}
			items = res.items;
			total = res.total;
		} catch (err) {
			if (seq !== loadSeq) return;
			// 101-3 (#1987) : toujours un texte (repli pour une exception ordinaire ou un message vide), dans
			// l'avis à la place de la liste ; plus de toast, un seul message.
			loadError = errorMessageOf(
				err,
				i18nMsg('invoice-list-load-error', 'Les factures n\'ont pas pu être chargées.'),
			);
			items = [];
			total = 0;
		} finally {
			// Un repli relance la lecture (`offset` a changé) : le chargement ne s'éteint pas entre deux.
			if (seq === loadSeq && !replie) loading = false;
		}
	}

	$effect(() => {
		if (!mounted) return;
		effectiveSearch;
		statusFilter;
		contactIdFiltre;
		dateFromFilter;
		dateToFilter;
		pausedFilter;
		paymentFilter;
		sortBy;
		sortDirection;
		limit;
		offset;
		fromInvalide;
		toInvalide;
		// L'adresse garde sa dernière valeur tant qu'un champ de date est illisible.
		if (!fromInvalide && !toInvalide) syncUrl();
		load();
	});

	function onSearchInput(e: Event) {
		search = (e.target as HTMLInputElement).value;
		if (debounceHandle) clearTimeout(debounceHandle);
		debounceHandle = setTimeout(() => {
			effectiveSearch = search.trim();
			offset = 0;
		}, 300);
	}

	function toggleSort(col: InvoiceSortBy) {
		if (sortBy === col) {
			sortDirection = sortDirection === 'Asc' ? 'Desc' : 'Asc';
		} else {
			sortBy = col;
			sortDirection = col === 'Date' ? 'Desc' : 'Asc';
		}
		offset = 0;
	}

	/** Le sens du tri affiché sur une colonne, `null` si la liste est triée autrement. */
	function sortOf(col: InvoiceSortBy): 'asc' | 'desc' | null {
		if (sortBy !== col) return null;
		return sortDirection === 'Asc' ? 'asc' : 'desc';
	}

	function openDelete(item: InvoiceListItemResponse) {
		deleteTarget = item;
		deleteError = '';
		deleteOpen = true;
	}

	async function confirmDelete() {
		if (!deleteTarget) return;
		deleteSubmitting = true;
		deleteError = '';
		try {
			const deletedId = deleteTarget.id;
			await deleteInvoice(deletedId);
			notifySuccess(i18nMsg('invoice-deleted-success', 'Facture supprimée'));
			deleteOpen = false;
			deleteTarget = null;
			// La liste reste affichée pendant la relecture : la facture supprimée la quitte tout de suite.
			if (items.some((i) => i.id === deletedId)) {
				items = items.filter((i) => i.id !== deletedId);
				total -= 1;
			}
			await load();
		} catch (err) {
			if (isApiError(err)) {
				deleteError = err.message;
				notifyError(err.message);
			} else {
				deleteError = i18nMsg('invoice-list-delete-error', 'Erreur lors de la suppression');
				notifyError(deleteError);
			}
		} finally {
			deleteSubmitting = false;
		}
	}

	// ⚠️ **Ces trois valeurs FERMENT l'issue #255** : c'est le site qu'elle décrit — un statut
	// affiché en français dans les quatre langues, sous un en-tête de colonne traduit. Les
	// clés existaient déjà, traduites dans les quatre catalogues : la réutilisation est la
	// bonne réponse quand l'équivalence existe, et en créer de neuves aurait semé exactement
	// la divergence que le glossaire existe pour empêcher.
	function statusLabel(s: InvoiceStatus): string {
		switch (s) {
			case 'draft':
				return i18nMsg('invoice-status-draft', 'Brouillon');
			case 'validated':
				return i18nMsg('invoice-status-validated', 'Validée');
			case 'cancelled':
				return i18nMsg('invoice-status-cancelled', 'Annulée');
			// ⚠️ Sans ce `default`, une valeur hors énumération faisait tomber la fonction en fin
			// de corps : `undefined`, affiché tel quel dans la colonne. Les trois fonctions
			// sœurs portent toutes ce repli. (Passe 1 de revue.)
			default:
				return s;
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('invoices-page-title', 'Factures')} — Kesh</title>
</svelte:head>

<PageHeader title={i18nMsg('invoices-page-title', 'Factures')}>
	{#snippet actions()}
		{#if canWrite}
			<Button onclick={() => goto('/invoices/new')} data-testid="invoice-create-button">
				<Plus class="h-4 w-4" aria-hidden="true" />
				{i18nMsg('invoice-new-button', 'Nouvelle facture')}
			</Button>
		{/if}
	{/snippet}
</PageHeader>

<div class="mb-4 flex flex-wrap items-end gap-3">
	<div class="flex-1 min-w-48 max-w-xs">
		<label class="mb-1 block text-xs text-text-muted" for="invoice-search">{i18nMsg('invoice-filter-search-label', 'Recherche')}</label>
		<Input
			id="invoice-search"
			type="search"
			placeholder={i18nMsg('invoice-filter-search', 'Rechercher…')}
			value={search}
			oninput={onSearchInput}
		/>
	</div>
	<div>
		<label class="mb-1 block text-xs text-text-muted" for="invoice-status-filter">{i18nMsg('invoice-filter-status-label', 'Statut')}</label>
		<select
			id="invoice-status-filter"
			bind:value={statusFilter}
			onchange={() => (offset = 0)}
			class="h-9 rounded-md border border-border bg-background px-2 text-sm"
		>
			<option value="">{i18nMsg('invoice-filter-status-all', 'Tous les statuts')}</option>
			<option value="draft" disabled={!statusOptionAllowed('draft', paymentFilter)}>{i18nMsg('invoice-status-draft', 'Brouillon')}</option>
			<option value="validated">{i18nMsg('invoice-status-validated', 'Validée')}</option>
			<option value="cancelled" disabled={!statusOptionAllowed('cancelled', paymentFilter)}>{i18nMsg('invoice-status-cancelled', 'Annulée')}</option>
		</select>
	</div>
	<div>
		<label class="mb-1 block text-xs text-text-muted" for="invoice-payment-filter">
			{i18nMsg('invoice-payment-filter-label', 'Paiement')}
		</label>
		<select
			id="invoice-payment-filter"
			data-testid="invoice-payment-filter"
			bind:value={paymentFilter}
			onchange={() => (offset = 0)}
			class="h-9 rounded-md border border-border bg-background px-2 text-sm"
		>
			<option value="all">{i18nMsg('due-dates-filter-all', 'Toutes')}</option>
			<option value="unpaid" disabled={!paymentOptionAllowed('unpaid', statusFilter)}>{i18nMsg('due-dates-filter-unpaid', 'Impayées')}</option>
			<option value="overdue" disabled={!paymentOptionAllowed('overdue', statusFilter)}>{i18nMsg('due-dates-filter-overdue', 'En retard')}</option>
			<option value="paid" disabled={!paymentOptionAllowed('paid', statusFilter)}>{i18nMsg('due-dates-filter-paid', 'Payées')}</option>
		</select>
	</div>
	<div>
		<label class="mb-1 block text-xs text-text-muted" for="invoice-paused-filter">
			{i18nMsg('invoice-paused-filter-label', 'Rappels')}
		</label>
		<select
			id="invoice-paused-filter"
			data-testid="invoice-paused-filter"
			bind:value={pausedFilter}
			onchange={() => (offset = 0)}
			class="h-9 rounded-md border border-border bg-background px-2 text-sm"
		>
			<option value="all">{i18nMsg('invoice-paused-filter-all', 'Tous')}</option>
			<option value="paused">{i18nMsg('invoice-paused-filter-paused', 'Suspendus')}</option>
			<option value="not-paused">{i18nMsg('invoice-paused-filter-not-paused', 'Actifs')}</option>
		</select>
	</div>
	<div class="min-w-56">
		<label class="mb-1 block text-xs text-text-muted" for="invoice-contact-filter">{i18nMsg('invoice-filter-contact-label', 'Contact')}</label>
		<ContactPicker
			id="invoice-contact-filter"
			selected={contactFilter}
			onSelect={(c) => {
				contactFilter = c;
				contactIdSansNom = null;
				offset = 0;
			}}
			placeholder={i18nMsg('invoice-filter-contact-all', 'Tous les contacts')}
		/>
	</div>
	<div class="relative w-36">
		<label class="mb-1 block text-xs text-text-muted" for="invoice-date-from">{i18nMsg('invoice-filter-date-from', 'Depuis')}</label>
		<DateInput
			id="invoice-date-from"
			bind:value={dateFromFilter}
			bind:invalide={fromInvalide}
			onchange={() => (offset = 0)}
			aria-invalid={fromInvalide ? 'true' : undefined}
			aria-describedby={fromInvalide ? 'invoice-date-from-error' : undefined}
		/>
		{#if fromInvalide}
			<!-- La place est réservée : le message se pose dans la marge de la barre, la liste ne bouge pas (Q2). -->
			<p id="invoice-date-from-error" class="absolute left-0 top-full z-10 mt-0.5 w-full break-words text-xs leading-tight text-error">
				{i18nMsg('common-err-date-format', REPLI_ERR_DATE_FORMAT)}
			</p>
		{/if}
	</div>
	<div class="relative w-36">
		<label class="mb-1 block text-xs text-text-muted" for="invoice-date-to">{i18nMsg('invoice-filter-date-to', "Jusqu'à")}</label>
		<DateInput
			id="invoice-date-to"
			bind:value={dateToFilter}
			bind:invalide={toInvalide}
			onchange={() => (offset = 0)}
			aria-invalid={toInvalide ? 'true' : undefined}
			aria-describedby={toInvalide ? 'invoice-date-to-error' : undefined}
		/>
		{#if toInvalide}
			<p id="invoice-date-to-error" class="absolute left-0 top-full z-10 mt-0.5 w-full break-words text-xs leading-tight text-error">
				{i18nMsg('common-err-date-format', REPLI_ERR_DATE_FORMAT)}
			</p>
		{/if}
	</div>
	{#if contactIdFiltre !== null || dateFromFilter || dateToFilter}
		<Button
			variant="outline"
			size="sm"
			onclick={() => {
				contactFilter = null;
				contactIdSansNom = null;
				dateFromFilter = '';
				dateToFilter = '';
				offset = 0;
			}}
		>
			{i18nMsg('invoice-filter-reset', 'Réinitialiser')}
		</Button>
	{/if}
</div>
{#if contactIdSansNom !== null}
	<!-- Story 119-3 (#2137) : le filtre tient, sans le nom du contact ; l'avis le dit et permet de le retirer. -->
	<div class="mb-4">
		<Notice tone="erreur" data-testid="invoice-contact-unread">
			{i18nMsg(
				'invoice-filter-contact-unread',
				"Le contact du filtre n'a pas pu être lu. La liste reste limitée à ses factures.",
			)}
			{#snippet action()}
				<Button
					variant="outline"
					size="sm"
					data-testid="invoice-contact-unread-clear"
					onclick={() => {
						contactIdSansNom = null;
						offset = 0;
						// Le bouton disparaît avec l'avis : le focus revient au champ du filtre.
						document.getElementById('invoice-contact-filter')?.focus();
					}}
				>
					{i18nMsg('invoice-filter-contact-clear', 'Voir tous les contacts')}
				</Button>
			{/snippet}
		</Notice>
	</div>
{/if}
{#if dateRangeError}
	<div
		class="mb-4 rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
		data-testid="invoice-date-range-error"
	>
		{dateRangeError}
	</div>
{/if}

<!-- Story 98-4 (#1975) : le tableau reste affiché pendant une relecture. Le retirer ferait perdre le
     focus de l'en-tête que l'on vient de trier au clavier. -->
{#if loading && items.length === 0}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<!-- Story 101-3 (#1987, charte TA7) : une erreur de chargement n'est jamais une liste vide. -->
	<Notice tone="erreur" data-testid="invoice-list-load-error">
		{loadError}
		{#snippet action()}
			<Button variant="outline" size="sm" data-testid="invoice-list-retry" onclick={() => load()}>
				{i18nMsg('invoice-list-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else if items.length === 0}
	<EmptyState data-testid="invoice-empty-list">{i18nMsg('invoice-empty-list', 'Aucune facture.')}</EmptyState>
{:else}
	<Table.Root>
		<Table.Header>
			<Table.Row>
				<Table.SortHead direction={sortOf('Date')} onsort={() => toggleSort('Date')} data-testid="invoices-sort-date">
					{i18nMsg('invoice-col-date', 'Date')}
				</Table.SortHead>
				<Table.SortHead
					direction={sortOf('ContactName')}
					onsort={() => toggleSort('ContactName')}
					data-testid="invoices-sort-contact"
				>
					{i18nMsg('invoice-col-contact', 'Contact')}
				</Table.SortHead>
				<Table.Head>{i18nMsg('invoice-col-number', 'N°')}</Table.Head>
				<Table.Head>{i18nMsg('invoice-col-status', 'Statut')}</Table.Head>
				<Table.SortHead
					align="right"
					direction={sortOf('TotalTtc')}
					onsort={() => toggleSort('TotalTtc')}
					data-testid="invoices-sort-total"
				>
					{i18nMsg('invoice-col-total-ttc', 'Total TTC')}
				</Table.SortHead>
				<Table.Head class="text-right">{i18nMsg('invoice-col-actions', 'Actions')}</Table.Head>
			</Table.Row>
		</Table.Header>
		<Table.Body>
			{#each items as inv (inv.id)}
				{@const ref = inv.invoiceNumber ?? inv.contactName}
				<Table.Row>
					<!-- Story v0171 (#879) : date en forme suisse. -->
					<Table.Cell data-testid="invoice-row-date">{formatSwissDate(inv.date)}</Table.Cell>
					<Table.Cell class="whitespace-normal">{inv.contactName}</Table.Cell>
					<Table.Cell class="tabular-nums">{inv.invoiceNumber ?? '—'}</Table.Cell>
					<Table.Cell>
						<span class="inline-flex flex-wrap items-center gap-1.5">
							<StatusBadge
								tone={invoiceStatusTone(inv.status)}
								label={statusLabel(inv.status)}
								data-testid="invoice-status-badge"
								data-status={inv.status}
							/>
							{#if inv.dunningPausedAt !== null}
								<DunningPausedBadge note={inv.dunningPausedNote} />
							{/if}
						</span>
					</Table.Cell>
					<!-- Story 90-1 (#1874) : le total TVA comprise, arrondi compris, comme la fiche. -->
					<Table.Cell class="text-right" data-testid="invoice-row-total">
						<Amount value={formatInvoiceTotal(inv.totalTtc)} />
					</Table.Cell>
					<Table.Cell>
						<!-- Règle D3 (98-4) : une icône à bulle d'aide pour voir et modifier, un bouton texte pour
						     supprimer, geste irréversible et réservé à un rôle. -->
						<div class="flex items-center justify-end gap-1">
							<IconLink
								href={`/invoices/${inv.id}`}
								label={i18nMsg('invoice-list-view-aria', 'Voir la facture { $ref }', { ref })}
								data-testid="invoice-open"
							>
								<Eye class="h-4 w-4" aria-hidden="true" />
							</IconLink>
							{#if inv.status === 'draft'}
								{#if canWrite}
									<IconLink
										href={`/invoices/${inv.id}/edit`}
										label={i18nMsg('invoice-list-edit-aria', 'Modifier la facture { $ref }', { ref })}
									>
										<Pencil class="h-4 w-4" aria-hidden="true" />
									</IconLink>
								{/if}
								<!-- ⛔ La garde va sur CE bouton, et non sur le `{#if}` de la
								     ligne : il enveloppe aussi *Modifier*, que le Comptable doit
								     garder. Même défaut que sur l'écran de fiche — un symptôme se
								     grepe sur les DEUX écrans. -->
								{#if isAdmin}
									<Button
										variant="ghost"
										size="sm"
										aria-label={i18nMsg('invoice-list-delete-aria', 'Supprimer la facture { $ref }', { ref })}
										data-testid="invoice-list-delete-open"
										onclick={() => openDelete(inv)}
									>
										{i18nMsg('invoice-delete-button', 'Supprimer')}
									</Button>
								{/if}
							{/if}
						</div>
					</Table.Cell>
				</Table.Row>
			{/each}
		</Table.Body>
	</Table.Root>
	<!-- Deux clés, choisies ici : le frontend reçoit les messages sans arguments, donc sans
	     sélecteur de pluriel Fluent. -->
	<Pagination
		{total}
		{offset}
		{limit}
		count={total > 1
			? i18nMsg('invoice-list-count-other', '{ $count } factures', { count: total })
			: i18nMsg('invoice-list-count-one', '{ $count } facture', { count: total })}
		onoffset={(o) => (offset = o)}
		data-testid="invoice-pagination"
	/>
{/if}

<Dialog.Root
	open={deleteOpen}
	onOpenChange={(o) => {
		deleteOpen = o;
		if (!o) {
			// Reset les états locaux à la fermeture par Échap, la croix ou le fond (Annuler ferme par la
			// prop, que Bits UI ne signale pas : c'est l'ouvreur `openDelete` qui efface l'erreur et
			// repose `deleteTarget`). `deleteTarget` est gardé pendant un envoi, pour sa réponse.
			deleteError = '';
			if (!deleteSubmitting) deleteTarget = null;
		}
	}}
>
	<Dialog.Content data-testid="invoice-list-delete-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('invoice-delete-confirm-title', 'Supprimer la facture ?')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm">
			{i18nMsg(
				'invoice-delete-confirm-body-context',
				'Confirmer la suppression de la facture du { $date } pour { $contact } ?',
				{ date: formatSwissDate(deleteTarget?.date ?? ''), contact: deleteTarget?.contactName ?? '' },
			)}
		</p>
		<!-- ⚠️ Un brouillon NUMÉROTÉ a déjà consommé son numéro — c'est le cas
		     d'une facture qu'on vient de dévalider. Le compteur ne redescend pas,
		     et le trou restera : il se voit et s'explique, là où une
		     réattribution ne se verrait pas. -->
		{#if deleteTarget?.createdAsExternal}
			<!-- Story 115-4 (#1609) : émise ailleurs, son numéro n'est d'aucune suite de Kesh. -->
			<p class="text-sm" data-testid="invoice-external-number-freed">{numberFreedText()}</p>
		{:else if deleteTarget?.invoiceNumber}
			<div class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm">
				{i18nMsg(
					'invoice-delete-numbered-warning',
					'Cette facture porte déjà le numéro { $number } : le supprimer laissera un trou définitif dans la séquence, le compteur ne redescendant pas.',
					{ number: deleteTarget.invoiceNumber },
				)}
			</div>
		{/if}
		{#if deleteError}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				data-testid="invoice-list-delete-dialog-error"
			>
				{deleteError}
			</div>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" data-testid="invoice-list-delete-cancel" onclick={() => (deleteOpen = false)}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				variant="destructive"
				data-testid="invoice-list-delete-confirm"
				onclick={confirmDelete}
				disabled={deleteSubmitting}
			>
				{i18nMsg('invoice-delete-button', 'Supprimer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
