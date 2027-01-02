<script lang="ts">
	import { onMount } from 'svelte';
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { saisieDeFiltre, sortieDeFiltre } from '$lib/shared/utils/date-filtre';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Notice } from '$lib/components/ui/notice';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import * as Select from '$lib/components/ui/select';
	import { ChevronRight, Plus } from '@lucide/svelte';
	import Big from 'big.js';
	import { i18nMsg } from '$lib/features/onboarding/onboarding.svelte';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	// fx-filtre-comptes : exempté — liste des écritures (libellés, filtre par compte)
	// et formulaire d'écriture, qui saisit en devise (37-3b, AC-4).
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	// Story 81-5a (AC-1) — les codes TVA de la société (liste sans date, inactifs compris).
	import { listVatCodes } from '$lib/features/vat-codes/vat-codes.api';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { fetchJournalEntries } from '$lib/features/journal-entries/journal-entries.api';
	import type {
		Journal,
		JournalEntryListQuery,
		JournalEntryResponse,
		SortBy,
		SortDirection
	} from '$lib/features/journal-entries/journal-entries.types';
	import JournalEntryForm from '$lib/features/journal-entries/JournalEntryForm.svelte';
	import { getInvoiceSettings } from '$lib/features/invoices/invoices.api';
	import { fetchCompanyCurrent } from '$lib/features/settings/settings.api';
	import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
	import type { CompanyJson } from '$lib/features/settings/settings.types';
	import { authState } from '$lib/app/stores/auth.svelte';
	import UnattachedPieces from '$lib/features/journal-entries/UnattachedPieces.svelte';
	import {
		amountEntryPayload,
		amountEntryProblem,
		formatSwissAmount
	} from '$lib/features/journal-entries/balance';
	import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
	import { entryForeignLabels } from '$lib/features/journal-entries/fx-display';
	// v0172-correctifs (#880) : dates en forme suisse (liste, bandeau du verrou).
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	// Story 56-5 (AC-2 BE4, AC-10 E1) — le numéro ouvre l'écriture ; l'icône « Grand livre » du filtre « Compte ».
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import LedgerIconLink from '$lib/features/reports/LedgerIconLink.svelte';
	import {
		parseQueryFromUrl,
		serializeQuery
	} from '$lib/features/journal-entries/query-helpers';
	import { debounce } from '$lib/features/journal-entries/debounce';

	// Pas de mode 'edit' ici : depuis la Story 15-8a (#532), une écriture se
	// modifie depuis sa FICHE (« Modifier », tant que son exercice est ouvert),
	// où se trouve aussi la contre-passation. La liste n'offre que le lien vers
	// la fiche (gel de la 24-4b : les boutons ✎ et 🗑 de la liste ne reviennent pas).
	type Mode = 'list' | 'create';

	let mode = $state<Mode>('list');
	let entries = $state<JournalEntryResponse[]>([]);
	let accounts = $state<AccountResponse[]>([]);
	let accountsLoadError = $state(false);
	// Projets analytiques actifs pour le tag par-ligne (Epic 19, Story 19-2).
	// Échec de chargement toléré : colonne masquée, saisie identique à avant.
	let projects = $state<ProjectResponse[]>([]);
	let vatCodes = $state<VatCodeResponse[]>([]);
	// Compte d'impôt préalable désigné, lu par la règle de la ligne de TVA du formulaire
	// (Story 81-5a, `vat-lines.ts`) ; l'Assistant TVA ne le reçoit plus (Story 82-1b, AC-6).
	// Échec réseau → reste null.
	let recoverableAccountId = $state<number | null>(null);
	// Borne du verrou de période (Story 24-4c, #380) — `null` = aucun verrou.
	let booksLockedThrough = $state<string | null>(null);
	// Story 37-3b (AC-2) — réglage multi-devises et comptes de différence de la
	// société. Si la société ne se lit pas, le mode se déduit des comptes (un compte
	// en devise n'existe qu'en multi-devises, 37-1) ; les comptes de différence
	// restent alors inconnus (le bouton d'écart l'explique).
	let company = $state<CompanyJson | null>(null);
	let companyLoadError = $state(false);
	const multiCurrency = $derived(
		company?.multiCurrencyEnabled ?? accounts.some((a) => (a.currency ?? null) !== null)
	);
	/** Story 41-5 — reprend le focus quand le bandeau des pièces à rattacher disparaît. */
	let pageTitle = $state<HTMLElement | null>(null);
	const canEnterEntries = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);
	// 105-3 (#2119) : vrai dès l'ouverture, pour que l'écran ne dise jamais « Aucune écriture saisie » avant la
	// première lecture ; `loadError` : texte de l'avis de lecture, '' si aucune erreur ; le jeton écarte une
	// lecture dépassée par une plus récente (deux changements de filtre successifs).
	let loading = $state(true);
	let loadError = $state('');
	let loadSeq = 0;
	// Story 82-3c (AC-1) — au moins une année de TVA réglée : le bouton « Recoder la TVA ».
	// Lu seulement pour qui saisit des écritures ; un échec masque le bouton sans bloquer la liste.
	let hasVatYear = $state(false);

	// Story 3.4 — pagination + filtres.
	let total = $state(0);
	let offset = $state(0);
	let limit = $state(50);

	// État des filtres (initialisé depuis l'URL au mount).
	let description = $state('');
	let amountMin = $state('');
	let amountMax = $state('');
	let dateFrom = $state('');
	let dateTo = $state('');
	let journalFilter = $state<Journal | ''>('');
	// Filtre par compte (#374) — « montre-moi tout ce qui a touché 1020 ».
	let accountFilter = $state<number | null>(null);
	let sortBy = $state<SortBy>('EntryDate');
	let sortDir = $state<SortDirection>('Desc');

	const JOURNALS: Journal[] = ['Achats', 'Ventes', 'Banque', 'Caisse', 'OD'];
	const PAGE_SIZES = [25, 50, 100];

	// Story 48-10 (#1177, D4) — une borne de montant se lit comme le montant d'une écriture
	// (saisie rognée) : « 1'250 » part `1250`, « 1,25 » part `1.25`. Une borne ambiguë
	// (« 1.250 », que le serveur lisait 1,25 : la liste était fausse sans le dire) ou illisible
	// (« 1e3 », « -5 », refusées en 400 et tues) n'est PAS envoyée, ni dans la requête ni dans
	// l'URL, et le champ le dit ; il garde sa saisie, que rien ne réécrit.
	function amountBound(raw: string): string | undefined {
		return amountEntryPayload(raw.trim()) ?? undefined;
	}
	/** Le refus sous la borne : le message commun, puis « pas appliqué » ; `''` sinon. */
	function amountBoundMessage(raw: string): string {
		const problem = amountEntryProblem(raw.trim());
		if (problem === null) return '';
		return `${amountEntryMessage(problem, 4)} ${i18nMsg(
			'journal-entries-filter-amount-not-applied',
			"Ce filtre n'est pas appliqué tant que le montant n'est pas corrigé."
		)}`;
	}
	const amountMinMessage = $derived(amountBoundMessage(amountMin));
	const amountMaxMessage = $derived(amountBoundMessage(amountMax));

	function buildQuery(): JournalEntryListQuery {
		return {
			description: description || undefined,
			amountMin: amountBound(amountMin),
			amountMax: amountBound(amountMax),
			dateFrom: dateFrom || undefined,
			dateTo: dateTo || undefined,
			journal: journalFilter || undefined,
			accountId: accountFilter ?? undefined,
			sortBy,
			sortDir,
			offset,
			limit
		};
	}

	/**
	 * Story 89-8 (D3) — « Réessayer » : ne relit QUE les comptes (jamais les écritures
	 * ni les projets). N'écrit l'état que sur succès : un échec laisse le champ
	 * en lecture seule avec son motif.
	 */
	async function retryAccounts() {
		try {
			accounts = await fetchAccounts(false);
			accountsLoadError = false;
		} catch {
			// Le motif reste affiché ; l'utilisateur peut réessayer.
		}
	}

	/**
	 * La société : borne du verrou et réglage multi-devises. #2134 — un échec se dit, avec
	 * *Réessayer* : sans l'avis, il passerait pour des livres sans verrou. La dernière lecture
	 * lancée gagne ; l'avis reste jusqu'à une lecture réussie.
	 */
	let companySeq = 0;
	async function loadCompany() {
		const seq = ++companySeq;
		try {
			const c = (await fetchCompanyCurrent()).company;
			if (seq !== companySeq) return;
			booksLockedThrough = c.booksLockedThrough;
			company = c;
			companyLoadError = false;
		} catch {
			if (seq !== companySeq) return;
			booksLockedThrough = null;
			company = null;
			companyLoadError = true;
		}
	}

	async function loadFiltered() {
		loadError = '';
		const seq = ++loadSeq;
		loading = true;
		try {
			const query = buildQuery();
			const [entriesResult, accountsResult, projectsResult, vatCodesResult] = await Promise.allSettled([
				fetchJournalEntries(query),
				fetchAccounts(false),
				listProjects(),
				listVatCodes()
			]);
			// Une lecture plus récente est partie : celle-ci est périmée, elle ne pose rien.
			if (seq !== loadSeq) return;

			if (entriesResult.status === 'fulfilled') {
				entries = entriesResult.value.items;
				total = entriesResult.value.total;
				// P5 : ne PAS écraser offset/limit depuis la réponse serveur.
				// Le client reste source de vérité — si le serveur a clampé
				// silencieusement, on conserve la valeur saisie côté UI pour
				// éviter une divergence state/UI. Le serveur retourne ses
				// valeurs pour information mais on les ignore ici.
			} else {
				entries = [];
				total = 0;
				// Toujours un texte, dans l'avis à la place de la liste : le motif du rejet est celui des écritures.
				loadError = errorMessageOf(
					entriesResult.reason,
					i18nMsg('journal-entries-load-error', "Les écritures n'ont pas pu être chargées.")
				);
			}

			if (accountsResult.status === 'fulfilled') {
				accounts = accountsResult.value;
				accountsLoadError = false;
			} else {
				accounts = [];
				accountsLoadError = true;
			}

			projects = projectsResult.status === 'fulfilled' ? projectsResult.value : [];
			// Story 81-5a (AC-1) : un échec rend `[]` (formulaire sans colonne).
			vatCodes = vatCodesResult.status === 'fulfilled' ? vatCodesResult.value : [];
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	// Debounced loader pour les inputs text (description, montants).
	const debouncedLoad = debounce(() => {
		offset = 0; // reset pagination sur changement de filtre
		void loadFiltered();
	}, 300);

	// Loader immédiat pour les filtres non-text (dates, journal, tri, pagination).
	function immediateLoad(resetOffset = true) {
		if (resetOffset) offset = 0;
		void loadFiltered();
	}

	onMount(() => {
		// Initialiser l'état depuis l'URL.
		const initial = parseQueryFromUrl(page.url.searchParams);
		if (initial.description) description = initial.description;
		if (initial.amountMin) amountMin = initial.amountMin;
		if (initial.amountMax) amountMax = initial.amountMax;
		if (initial.dateFrom) dateFrom = initial.dateFrom;
		if (initial.dateTo) dateTo = initial.dateTo;
		if (initial.journal) journalFilter = initial.journal;
		if (initial.accountId) accountFilter = initial.accountId;
		if (initial.sortBy) sortBy = initial.sortBy;
		if (initial.sortDir) sortDir = initial.sortDir;
		if (initial.offset !== undefined) offset = initial.offset;
		if (initial.limit !== undefined) limit = initial.limit;

		void loadFiltered();

		// Charge le compte d'impôt préalable une fois (règle de la ligne de TVA, 81-5a).
		void getInvoiceSettings()
			.then((s) => (recoverableAccountId = s.defaultVatRecoverableAccountId ?? null))
			.catch(() => (recoverableAccountId = null));
		if (canEnterEntries) {
			void getVatSettings()
				.then((s) => (hasVatYear = s.years.length > 0))
				.catch(() => (hasVatYear = false));
		}
		void loadCompany();

		return () => {
			debouncedLoad.cancel();
		};
	});

	// Sync URL ↔ query state.
	// P1 : `new URL(page.url)` est une lecture réactive de `page.url`. Le `goto`
	// avec `replaceState` peut mettre à jour `page.url`, ce qui re-déclencherait
	// ce `$effect` en boucle. On enveloppe TOUTE la section qui touche à
	// `page.url` dans `untrack(...)` — seules les dépendances sur `query` et
	// ses sous-state (`description`, `offset`, etc.) doivent déclencher l'effet.
	$effect(() => {
		// Déclencheurs réactifs : buildQuery lit les state vars.
		const q = buildQuery();
		const params = serializeQuery(q);
		untrack(() => {
			const url = new URL(page.url);
			url.search = params.toString();
			goto(url, { replaceState: true, noScroll: true, keepFocus: true });
		});
	});

	// Reset des filtres.
	function resetFilters() {
		description = '';
		amountMin = '';
		amountMax = '';
		dateFrom = '';
		dateTo = '';
		journalFilter = '';
		accountFilter = null;
		sortBy = 'EntryDate';
		sortDir = 'Desc';
		offset = 0;
		void loadFiltered();
	}

	// Handlers filtres text (debounced).
	function onDescriptionInput() {
		debouncedLoad();
	}
	function onAmountMinInput() {
		debouncedLoad();
	}
	function onAmountMaxInput() {
		debouncedLoad();
	}

	// Handlers filtres immédiats.
	function onDateFromChange(e: Event) {
		saisieDeFiltre(e, (date) => {
			dateFrom = date;
			immediateLoad();
		});
	}
	function onDateToChange(e: Event) {
		saisieDeFiltre(e, (date) => {
			dateTo = date;
			immediateLoad();
		});
	}
	function onJournalChange(value: string) {
		journalFilter = (value as Journal) || '';
		immediateLoad();
	}
	function onAccountFilterChange(value: string) {
		accountFilter = value ? Number(value) : null;
		immediateLoad();
	}
	/**
	 * Story 56-5 (AC-10, E1) — la période de l'icône « Grand livre » du filtre « Compte » : `dateFrom`–`dateTo`
	 * si les deux sont posées, dans l'ordre, sinon l'exercice courant (`LEDGER_TODAY`, une seule référence). Des
	 * dates inversées (liste vide) se replient sur l'exercice courant, comme sans dates (revue de code P1, R1-9).
	 */
	const ledgerFilterPeriod = $derived(
		dateFrom && dateTo && dateFrom <= dateTo ? { from: dateFrom, to: dateTo } : null,
	);
	const LEDGER_TODAY = { today: true } as const;

	/** Libellé d'un compte dans le filtre : « 1020 — Banque ». */
	function accountFilterLabel(id: number): string {
		const a = accounts.find((x) => x.id === id);
		return a ? `${a.number} — ${a.name}` : String(id);
	}

	// Tri par header cliquable.
	function onSortClick(col: SortBy) {
		if (sortBy === col) {
			sortDir = sortDir === 'Desc' ? 'Asc' : 'Desc';
		} else {
			sortBy = col;
			sortDir = 'Desc';
		}
		immediateLoad();
	}

	// Pagination. P3 : guards `if (loading) return` pour éviter les fetchs
	// concurrents (race last-write-wins qui désynchroniserait UI/état).
	function onPrevPage() {
		if (loading) return;
		if (offset === 0) return;
		offset = Math.max(0, offset - limit);
		void loadFiltered();
	}
	function onNextPage() {
		if (loading) return;
		if (offset + limit >= total) return;
		offset = offset + limit;
		void loadFiltered();
	}
	function onPageSizeChange(value: string) {
		if (loading) return;
		const n = Number(value);
		if (Number.isFinite(n) && n > 0) {
			limit = n;
			offset = 0;
			void loadFiltered();
		}
	}

	// --- Saisie (story 3.3) — l'édition et la suppression vivent sur la fiche
	// (Stories 15-8a, 15-8b) ---
	function openCreate() {
		mode = 'create';
	}

	function handleSuccess() {
		mode = 'list';
		void loadFiltered();
	}

	function handleCancel() {
		mode = 'list';
	}

	function handleKeydown(e: KeyboardEvent) {
		if ((e.ctrlKey || e.metaKey) && e.key === 'n' && canEnterEntries) {
			e.preventDefault();
			// En création, le raccourci passe par une navigation : la garde de la saisie demande d'abord.
			if (mode === 'list') openCreate();
			else void goto('/journal-entries?new=1');
		}
	}

	// `?new=1` (Ctrl+N pendant une saisie) ouvre un formulaire, puis quitte l'adresse. Consultation, qui ne
	// saisit pas (#2340), garde sa liste.
	$effect(() => {
		if (!page.url.searchParams.has('new')) return;
		untrack(() => {
			if (canEnterEntries) openCreate();
			const url = new URL(page.url);
			url.searchParams.delete('new');
			void goto(url, { replaceState: true, noScroll: true, keepFocus: true });
		});
	});

	// --- Rendu helpers ---
	function totalOf(entry: JournalEntryResponse): string {
		try {
			const total = entry.lines.reduce(
				(acc, l) => acc.plus(new Big(l.debit || '0')),
				new Big(0)
			);
			return formatSwissAmount(total);
		} catch {
			return '—';
		}
	}

	function journalLabel(j: string): string {
		return i18nMsg(`journal-${j.toLowerCase()}`, j);
	}

	function sortIndicator(col: SortBy): string {
		if (sortBy !== col) return '';
		return sortDir === 'Asc' ? '↑' : '↓';
	}

	// Pagination display : "X-Y sur N" (1-indexed côté affichage).
	const paginationRange = $derived.by(() => {
		if (total === 0) return '0';
		const from = offset + 1;
		const to = Math.min(offset + limit, total);
		return `${from}-${to}`;
	});

	const canPrev = $derived(offset > 0);
	const canNext = $derived(offset + limit < total);
</script>

<svelte:head>
	<title>{i18nMsg('journal-entries-title', 'Écritures comptables')} - Kesh</title>
</svelte:head>

<svelte:window onkeydown={handleKeydown} />

<div class="space-y-6">
	<div class="flex items-center justify-between">
		<h1 class="text-2xl font-semibold" tabindex="-1" bind:this={pageTitle}>
			{i18nMsg('journal-entries-title', 'Écritures comptables')}
		</h1>
		{#if mode === 'list'}
			<div class="flex gap-2">
				{#if multiCurrency && canEnterEntries}
					<!-- Story 37-3b (AC-2 bis) : l'assistant Conversion. -->
					<Button variant="outline" href="/journal-entries/conversion" data-testid="journal-entries-conversion">
						{i18nMsg('journal-entries-conversion-button', 'Conversion de devises')}
					</Button>
				{/if}
				{#if canEnterEntries && hasVatYear}
					<!-- Story 82-3c (AC-1) : le recodage de la TVA des écritures passées. -->
					<Button variant="outline" href="/journal-entries/vat-recoding" data-testid="journal-entries-vat-recoding">
						{i18nMsg('journal-entries-vat-recoding-button', 'Recoder la TVA')}
					</Button>
				{/if}
				{#if canEnterEntries}
					<Button onclick={openCreate}>
						<Plus class="w-4 h-4 mr-1" />
						{i18nMsg('journal-entries-new', 'Nouvelle écriture')}
					</Button>
				{/if}
			</div>
		{/if}
	</div>

	{#if mode === 'create'}
		<JournalEntryForm
			{accounts}
			{accountsLoadError}
			onRetryAccounts={retryAccounts}
			{projects}
			{vatCodes}
			{recoverableAccountId}
			{booksLockedThrough}
			{multiCurrency}
			companyFx={company}
			onSuccess={handleSuccess}
			onCancel={handleCancel}
		/>
	{:else}
		<!-- ⛔ Story 24-4c (#380) : le bandeau du verrou de période. Sans lui,
		     l'utilisateur découvre le verrou AU REFUS — et la 24-4a a établi
		     qu'un refus découvert après le clic est un défaut, pas une
		     fonctionnalité. -->
		{#if booksLockedThrough}
			<div
				class="rounded-md border border-amber-500/40 bg-amber-500/10 px-4 py-2 text-sm"
				data-testid="books-locked-banner"
			>
				{i18nMsg(
					'journal-entries-books-locked-banner',
					'Livres verrouillés jusqu\'au { $date } inclus — aucune écriture ne peut y être datée.',
					{ date: formatSwissDate(booksLockedThrough) }
				)}
			</div>
		{:else if companyLoadError}
			<Notice tone="erreur" data-testid="journal-entries-company-load-error">
				{i18nMsg(
					'journal-entries-company-load-error',
					"Kesh n'a pas pu lire les réglages de la société : il ne peut pas dire si les livres sont verrouillés."
				)}
				{#snippet action()}
					<Button
						variant="outline"
						size="sm"
						data-testid="journal-entries-company-retry"
						onclick={() => loadCompany()}
					>
						{i18nMsg('journal-entries-retry', 'Réessayer')}
					</Button>
				{/snippet}
			</Notice>
		{/if}

		<!-- Story 41-5 (#235) — les fichiers dont l'écriture a disparu ; rien s'il n'y en a pas. -->
		<UnattachedPieces canWrite={canEnterEntries} fallbackFocus={() => pageTitle} />

		<!-- Barre de filtres (Story 3.4) -->
		<div class="grid grid-cols-1 md:grid-cols-3 lg:grid-cols-6 gap-2 p-4 bg-muted/30 rounded-md">
			<div>
				<label for="filter-description" class="block text-xs font-medium mb-1">
					{i18nMsg('journal-entries-filter-description', 'Libellé')}
				</label>
				<Input
					id="filter-description"
					type="text"
					bind:value={description}
					oninput={onDescriptionInput}
					placeholder={i18nMsg('journal-entries-filter-description', 'Libellé')}
				/>
			</div>
			<div>
				<label for="filter-amount-min" class="block text-xs font-medium mb-1">
					{i18nMsg('journal-entries-filter-amount-min', 'Montant min')}
				</label>
				<Input
					id="filter-amount-min"
					type="text"
					inputmode="decimal"
					bind:value={amountMin}
					oninput={onAmountMinInput}
					placeholder="0.00"
					class={amountMinMessage ? 'border-destructive' : undefined}
					aria-invalid={!!amountMinMessage}
					aria-describedby={amountMinMessage ? 'filter-amount-min-problem' : undefined}
				/>
				{#if amountMinMessage}
					<p
						id="filter-amount-min-problem"
						class="mt-1 text-xs text-destructive"
						role="alert"
						data-testid="journal-entries-filter-amount-min-problem"
					>
						{amountMinMessage}
					</p>
				{/if}
			</div>
			<div>
				<label for="filter-amount-max" class="block text-xs font-medium mb-1">
					{i18nMsg('journal-entries-filter-amount-max', 'Montant max')}
				</label>
				<Input
					id="filter-amount-max"
					type="text"
					inputmode="decimal"
					bind:value={amountMax}
					oninput={onAmountMaxInput}
					placeholder="0.00"
					class={amountMaxMessage ? 'border-destructive' : undefined}
					aria-invalid={!!amountMaxMessage}
					aria-describedby={amountMaxMessage ? 'filter-amount-max-problem' : undefined}
				/>
				{#if amountMaxMessage}
					<p
						id="filter-amount-max-problem"
						class="mt-1 text-xs text-destructive"
						role="alert"
						data-testid="journal-entries-filter-amount-max-problem"
					>
						{amountMaxMessage}
					</p>
				{/if}
			</div>
			<div>
				<label for="filter-date-from" class="block text-xs font-medium mb-1">
					{i18nMsg('journal-entries-filter-date-from', 'Date début')}
				</label>
				<Input
					id="filter-date-from"
					type="date"
					value={dateFrom}
					onchange={onDateFromChange}
					onblur={(e: Event) => sortieDeFiltre(e, dateFrom)}
				/>
			</div>
			<div>
				<label for="filter-date-to" class="block text-xs font-medium mb-1">
					{i18nMsg('journal-entries-filter-date-to', 'Date fin')}
				</label>
				<Input
					id="filter-date-to"
					type="date"
					value={dateTo}
					onchange={onDateToChange}
					onblur={(e: Event) => sortieDeFiltre(e, dateTo)}
				/>
			</div>
			<div>
				<label for="filter-journal" class="block text-xs font-medium mb-1">
					{i18nMsg('journal-entries-filter-journal', 'Journal')}
				</label>
				<Select.Root
					type="single"
					value={journalFilter}
					onValueChange={onJournalChange}
				>
					<Select.Trigger id="filter-journal">
						{journalFilter
							? journalLabel(journalFilter)
							: i18nMsg('journal-entries-filter-journal-all', 'Tous')}
					</Select.Trigger>
					<Select.Content>
						<Select.Item value="">
							{i18nMsg('journal-entries-filter-journal-all', 'Tous')}
						</Select.Item>
						{#each JOURNALS as j (j)}
							<Select.Item value={j}>{journalLabel(j)}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div>
				<label for="filter-account" class="block text-xs font-medium mb-1">
					{i18nMsg('journal-entries-filter-account', 'Compte')}
				</label>
				<!-- Story 56-5 (AC-10, E1) — l'icône suit le champ, sur la même ligne, sans le changer. -->
				<div class="flex items-center gap-1">
					<Select.Root
						type="single"
						value={accountFilter === null ? '' : String(accountFilter)}
						onValueChange={onAccountFilterChange}
					>
						<Select.Trigger id="filter-account">
							{accountFilter === null
								? i18nMsg('journal-entries-filter-account-all', 'Tous')
								: accountFilterLabel(accountFilter)}
						</Select.Trigger>
						<Select.Content>
							<Select.Item value="">
								{i18nMsg('journal-entries-filter-account-all', 'Tous')}
							</Select.Item>
							{#each accounts as a (a.id)}
								<Select.Item value={String(a.id)}>{a.number} — {a.name}</Select.Item>
							{/each}
						</Select.Content>
					</Select.Root>
					{#if ledgerFilterPeriod}
						<LedgerIconLink
							accountId={accountFilter}
							from={ledgerFilterPeriod.from}
							to={ledgerFilterPeriod.to}
							testId="journal-entries-account-filter-ledger"
						/>
					{:else}
						<LedgerIconLink accountId={accountFilter} at={LEDGER_TODAY} testId="journal-entries-account-filter-ledger" />
					{/if}
				</div>
			</div>
		</div>

		<div class="flex justify-end">
			<Button type="button" variant="outline" size="sm" onclick={resetFilters}>
				{i18nMsg('journal-entries-filter-reset', 'Réinitialiser')}
			</Button>
		</div>

		{#if loading}
			<p class="text-sm text-muted-foreground">
				{i18nMsg('journal-entries-loading', 'Chargement…')}
			</p>
		{:else if loadError}
			<Notice tone="erreur" data-testid="journal-entries-load-error">
				{loadError}
				{#snippet action()}
					<Button
						variant="outline"
						size="sm"
						data-testid="journal-entries-retry"
						onclick={() => loadFiltered()}
					>
						{i18nMsg('journal-entries-retry', 'Réessayer')}
					</Button>
				{/snippet}
			</Notice>
		{:else if entries.length === 0}
			<p class="text-sm text-muted-foreground">
				{i18nMsg('journal-entries-empty-list', "Aucune écriture saisie pour l'instant")}
			</p>
		{:else}
			<table class="w-full border-collapse">
				<thead>
					<tr class="border-b border-border">
						<th class="text-left py-2 text-sm font-medium w-16">
							<button
								type="button"
								class="hover:underline font-medium"
								onclick={() => onSortClick('EntryNumber')}
							>
								{i18nMsg('journal-entries-col-number', 'N°')}
								{sortIndicator('EntryNumber')}
							</button>
						</th>
						<th class="text-left py-2 text-sm font-medium w-28">
							<button
								type="button"
								class="hover:underline font-medium"
								onclick={() => onSortClick('EntryDate')}
							>
								{i18nMsg('journal-entries-col-date', 'Date')}
								{sortIndicator('EntryDate')}
							</button>
						</th>
						<th class="text-left py-2 text-sm font-medium w-28">
							<button
								type="button"
								class="hover:underline font-medium"
								onclick={() => onSortClick('Journal')}
							>
								{i18nMsg('journal-entries-col-journal', 'Journal')}
								{sortIndicator('Journal')}
							</button>
						</th>
						<th class="text-left py-2 text-sm font-medium">
							<button
								type="button"
								class="hover:underline font-medium"
								onclick={() => onSortClick('Description')}
							>
								{i18nMsg('journal-entries-col-description', 'Libellé')}
								{sortIndicator('Description')}
							</button>
						</th>
						<th class="text-right py-2 text-sm font-medium w-32">
							{i18nMsg('journal-entries-col-total', 'Total')}
						</th>
						<th class="py-2 w-20"></th>
					</tr>
				</thead>
				<tbody>
					{#each entries as entry (entry.id)}
						<tr class="border-b border-border/50">
							<td class="py-2 tabular-nums"
								><EntryLink
									entryId={entry.id}
									label={String(entry.entryNumber)}
									testId="journal-entries-number-link-{entry.id}"
								/></td
							>
							<td class="py-2">{formatSwissDate(entry.entryDate)}</td>
							<td class="py-2">{journalLabel(entry.journal)}</td>
							<td class="py-2">
								{entry.description}
								<!-- Story 37-3b (AC-3) : montant en devise, cours et provenance. -->
								{#each entryForeignLabels(entry) as fx, k (k)}
									<span class="block text-xs text-muted-foreground" data-testid="journal-entries-row-fx">{fx}</span>
								{/each}
							</td>
							<td class="py-2 text-right tabular-nums">{totalOf(entry)}</td>
							<!-- ⛔ Story 24-4b (#380) — les deux boutons ✎ et 🗑 sont partis
							     avec le gel, et le lien qui les remplace n'est pas un lot de
							     consolation : la liste ne renvoyait vers la fiche par AUCUN
							     href, si bien que le bouton « Contre-passer » livré par la
							     24-4a vivait sur un écran qu'on n'atteignait pas d'ici. Le
							     chemin de correction devient continu — et depuis la Story
							     15-8a, la fiche porte aussi « Modifier ». -->
							<td class="py-2 text-right">
								<a
									href="/journal-entries/{entry.id}"
									class="text-text-muted hover:text-foreground p-1 inline-flex"
									data-testid="journal-entry-open"
									aria-label={i18nMsg('journal-entry-open', 'Ouvrir la fiche')}
								>
									<ChevronRight class="w-4 h-4" />
								</a>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>

			<!-- Pied de tableau : pagination -->
			<div class="flex items-center justify-between text-sm">
				<div class="text-text-muted">
					{paginationRange} {i18nMsg('journal-entries-pagination-on', 'sur')} {total}
				</div>
				<div class="flex items-center gap-2">
					<Button
						type="button"
						variant="outline"
						size="sm"
						onclick={onPrevPage}
						disabled={!canPrev}
					>
						{i18nMsg('journal-entries-pagination-prev', 'Précédent')}
					</Button>
					<Button
						type="button"
						variant="outline"
						size="sm"
						onclick={onNextPage}
						disabled={!canNext}
					>
						{i18nMsg('journal-entries-pagination-next', 'Suivant')}
					</Button>
					<Select.Root
						type="single"
						value={String(limit)}
						onValueChange={onPageSizeChange}
					>
						<Select.Trigger>
							{limit}
						</Select.Trigger>
						<Select.Content>
							{#each PAGE_SIZES as size (size)}
								<Select.Item value={String(size)}>{size}</Select.Item>
							{/each}
						</Select.Content>
					</Select.Root>
				</div>
			</div>
		{/if}
	{/if}
</div>

