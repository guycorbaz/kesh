<script lang="ts">
	import { onMount } from 'svelte';
	import * as Table from '$lib/components/ui/table';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Notice } from '$lib/components/ui/notice';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { Plus, Pencil, Lock, LockOpen, ClipboardCheck, ArrowLeftRight } from '@lucide/svelte';

	import {
		closeFiscalYear,
		createFiscalYear,
		getClosingChecks,
		listFiscalYears,
		reopenFiscalYear,
		updateFiscalYear
	} from '$lib/features/fiscal-years/fiscal-years.api';
	import {
		currentYearDefaults,
		outOfOrderState,
		pointsToVerify,
		validateFiscalYearForm
	} from '$lib/features/fiscal-years/fiscal-years.helpers';
	import { checkTitle } from '$lib/features/fiscal-years/closing-checks-labels';
	import { listUnattachedPieces } from '$lib/features/journal-entries/entry-pieces.api';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import FiscalYearChecks from '$lib/features/fiscal-years/FiscalYearChecks.svelte';
	import RevaluationPanel from '$lib/features/fiscal-years/RevaluationPanel.svelte';
	import type {
		ClosingChecksResponse,
		FiscalYearResponse,
		CreateFiscalYearRequest
	} from '$lib/features/fiscal-years/fiscal-years.types';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	// v0172-correctifs (#880) : dates en forme suisse (liste, dialogue de renommage).
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { authState } from '$lib/app/stores/auth.svelte';

	function msg(key: string, fallback: string): string {
		return i18nMsg(key, fallback);
	}

	// --- State ---
	let fiscalYears = $state<FiscalYearResponse[]>([]);
	let loading = $state(true);
	// 105-3 (#2124) : texte de l'avis de lecture, '' si aucune erreur ; le jeton écarte une lecture dépassée.
	let loadError = $state('');
	let loadSeq = 0;

	// Create dialog
	let createOpen = $state(false);
	let createForm = $state<CreateFiscalYearRequest>(currentYearDefaults());
	let createSubmitting = $state(false);
	let createError = $state('');

	// Rename dialog
	let renameOpen = $state(false);
	let renameTarget = $state<FiscalYearResponse | null>(null);
	let renameName = $state('');
	let renameSubmitting = $state(false);
	let renameError = $state('');

	// Close confirmation dialog
	let closeOpen = $state(false);
	let closeTarget = $state<FiscalYearResponse | null>(null);
	let closeSubmitting = $state(false);
	let closeError = $state('');

	// Story 29-1a (#232) — contrôles préalables à la clôture, lus à l'ouverture du
	// panneau ET à l'ouverture du dialogue de clôture (deux lectures distinctes :
	// le rappel ne réutilise pas une réponse ancienne). Une réponse arrivée pour un
	// autre exercice que celui affiché est ignorée (jeton de requête).
	type ChecksState = 'loading' | 'error' | 'ready';
	let checksOpen = $state(false);
	let checksTarget = $state<FiscalYearResponse | null>(null);
	let checksState = $state<ChecksState>('loading');
	let checksData = $state<ClosingChecksResponse | null>(null);
	let checksRequest = 0;
	let closeChecksState = $state<ChecksState>('loading');
	let closeChecksData = $state<ClosingChecksResponse | null>(null);
	let closeChecksRequest = 0;
	/**
	 * Story 41-5 (AC13) — les pièces à rattacher dont l'ancienne écriture était de l'exercice à clôturer ;
	 * `null` tant qu'on ne sait pas. Une information : *Clôturer* n'en dépend jamais.
	 */
	let closeUnattached = $state<number | 'error' | null>(null);
	let closeUnattachedRequest = 0;
	let closePoints = $derived(closeChecksData ? pointsToVerify(closeChecksData) : []);
	// Story 37-5 (AC-9) — K9 en attention : « Clôturer » désactivé (la clôture
	// refuserait). Contrôles en chargement ou en échec : le bouton reste actif, le
	// serveur fait foi.
	let closeBlockedByK9 = $derived(
		closePoints.some((p) => p.code === 'FOREIGN_ACCOUNTS_NOT_REVALUED')
	);

	// Story 37-5 (AC-6) — l'écran de la réévaluation, depuis la ligne d'un exercice
	// ouvert et multi-devises (Comptable, Administrateur).
	let revaluationOpen = $state(false);
	let revaluationTarget = $state<FiscalYearResponse | null>(null);

	// Reopen dialog (Story 14-2 — Admin only, motif obligatoire)
	/** Borne serveur `REOPEN_MOTIF_MAX` (audit_log.details_json, rétention 10 ans). */
	const REOPEN_MOTIF_MAX = 500;
	let reopenOpen = $state(false);
	let reopenTarget = $state<FiscalYearResponse | null>(null);
	let reopenMotif = $state('');
	let reopenSubmitting = $state(false);
	let reopenError = $state('');

	// Derived — RBAC frontend (le backend reste source de vérité avec 403)
	let canMutate = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);
	// La réouverture est Admin uniquement (plus strict que la clôture Comptable+).
	let isAdmin = $derived(authState.currentUser?.role === 'Admin');

	// Erreur client du motif (vide OU trop long) — désactive le bouton de
	// confirmation ; le serveur reste l'autorité (400 si dépassement).
	let reopenClientError = $derived.by(() => {
		const trimmed = reopenMotif.trim();
		if (!trimmed) {
			return msg('error-fiscal-year-reopen-motif-empty', 'Le motif de réouverture est obligatoire.');
		}
		// Miroir exact du serveur : il valide `motif.trim()` PUIS `chars().count()`
		// (scalaires Unicode). On compte donc les code points du motif **trimmé**
		// (`[...trimmed].length`, pas `.length` qui compte les unités UTF-16) pour
		// ne pas bloquer côté client un motif que le serveur accepterait
		// (espaces de fin, emoji hors-BMP). Le serveur reste l'autorité (400).
		if ([...trimmed].length > REOPEN_MOTIF_MAX) {
			return msg(
				'error-fiscal-year-reopen-motif-too-long',
				'Le motif de réouverture est trop long (500 caractères maximum).'
			);
		}
		return '';
	});

	// Story 15-12b (#543, AC 15) — l'état hérité « exercice ouvert suivi d'un exercice
	// clos », recalculé à chaque rechargement de la liste. Visible de TOUS les rôles :
	// c'est une information sur l'état des comptes, pas un geste.
	let outOfOrder = $derived(outOfOrderState(fiscalYears));

	/**
	 * Garde LIFO côté client (Story 31-5, #589) — le **plus récent** exercice
	 * postérieur à `fy` encore clos (max `startDate`), ou `null`. Si non-null, la
	 * réouverture de `fy` est bloquée, et c'est cet exercice que l'infobulle nomme.
	 *
	 * Pourquoi le plus récent : la garde du serveur (`reopen` de `fiscal_years.rs`,
	 * `kesh-db`) refuse de rouvrir tout exercice suivi d'un exercice clos — elle ne
	 * tire de `find_later_closed_in_tx` qu'une **existence**. Parmi les postérieurs
	 * clos, le seul rouvrable est donc celui qui n'en a aucun après lui : le max.
	 * Nommer le plus proche enverrait l'utilisateur sur un exercice que la même garde
	 * refuserait à son tour. Le serveur reste l'autorité (409).
	 */
	function latestLaterClosed(fy: FiscalYearResponse): FiscalYearResponse | null {
		let best: FiscalYearResponse | null = null;
		for (const other of fiscalYears) {
			if (other.status === 'Closed' && other.startDate > fy.startDate) {
				if (best === null || other.startDate > best.startDate) {
					best = other;
				}
			}
		}
		return best;
	}

	/**
	 * Story 15-12a (#543) — le **plus ancien** exercice antérieur encore ouvert,
	 * ou `null`. Sœur de `latestLaterClosed`, alignée sur la requête serveur de
	 * la clôture (`EARLIER_OPEN_SQL` de `fiscal_years.rs`, `ORDER BY start_date ASC
	 * LIMIT 1` — le même texte que lit le contrôle K1 de « Préparer la clôture ») :
	 * c'est lui qu'il faut clôturer d'abord — en nommer un plus proche enverrait
	 * l'utilisateur sur un exercice que la même garde refuserait à son tour. Le
	 * serveur reste l'autorité (409 `EARLIER_FISCAL_YEAR_OPEN`).
	 */
	function earliestEarlierOpen(fy: FiscalYearResponse): FiscalYearResponse | null {
		let best: FiscalYearResponse | null = null;
		for (const other of fiscalYears) {
			if (other.status === 'Open' && other.startDate < fy.startDate) {
				if (best === null || other.startDate < best.startDate) {
					best = other;
				}
			}
		}
		return best;
	}

	// --- Loading ---
	async function loadFiscalYears(): Promise<void> {
		loadError = '';
		const seq = ++loadSeq;
		loading = true;
		try {
			const liste = await listFiscalYears();
			if (seq !== loadSeq) return;
			fiscalYears = liste;
		} catch (err) {
			if (seq !== loadSeq) return;
			// Toujours un texte, dans l'avis à la place de la liste ; plus de toast, un seul message.
			loadError = errorMessageOf(
				err,
				msg('fiscal-year-load-error', "Les exercices comptables n'ont pas pu être chargés.")
			);
			fiscalYears = [];
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	onMount(() => {
		void loadFiscalYears();
	});

	// --- Create ---
	function openCreate(): void {
		createForm = currentYearDefaults();
		createError = '';
		createOpen = true;
	}

	async function submitCreate(): Promise<void> {
		const validationKey = validateFiscalYearForm(createForm);
		if (validationKey) {
			createError = msg(validationKey, validationKey);
			return;
		}
		createSubmitting = true;
		createError = '';
		try {
			await createFiscalYear({
				name: createForm.name.trim(),
				startDate: createForm.startDate,
				endDate: createForm.endDate
			});
			notifySuccess(msg('fiscal-year-created', 'Exercice créé'));
			createOpen = false;
			await loadFiscalYears();
		} catch (err) {
			// Code Review Pass 1 F12 — afficher l'erreur uniquement inline dans
			// le formulaire (qui reste ouvert pour correction). Pas de toast en
			// doublon. Le toast reste réservé aux erreurs hors form-validation
			// (cas else `error-unexpected`).
			if (isApiError(err)) {
				createError = err.message;
			} else {
				createError = msg('error-unexpected', 'Erreur inattendue.');
				notifyError(createError);
			}
		} finally {
			createSubmitting = false;
		}
	}

	// --- Rename ---
	function openRename(fy: FiscalYearResponse): void {
		renameTarget = fy;
		renameName = fy.name;
		renameError = '';
		renameOpen = true;
	}

	async function submitRename(): Promise<void> {
		if (!renameTarget) return;
		if (!renameName.trim()) {
			renameError = msg(
				'error-fiscal-year-name-empty',
				"Le nom de l'exercice est obligatoire"
			);
			return;
		}
		renameSubmitting = true;
		renameError = '';
		try {
			await updateFiscalYear(renameTarget.id, { name: renameName.trim() });
			notifySuccess(msg('fiscal-year-renamed', 'Exercice renommé'));
			renameOpen = false;
			renameTarget = null;
			await loadFiscalYears();
		} catch (err) {
			// Code Review Pass 1 F12 — erreur inline uniquement (modale reste
			// ouverte pour correction). Toast réservé au fallback inattendu.
			if (isApiError(err)) {
				renameError = err.message;
			} else {
				renameError = msg('error-unexpected', 'Erreur inattendue.');
				notifyError(renameError);
			}
		} finally {
			renameSubmitting = false;
		}
	}

	// --- Préparer la clôture (Story 29-1a) ---
	async function openChecks(fy: FiscalYearResponse): Promise<void> {
		const request = ++checksRequest;
		checksTarget = fy;
		checksData = null;
		checksState = 'loading';
		checksOpen = true;
		try {
			const data = await getClosingChecks(fy.id);
			if (request !== checksRequest) return;
			checksData = data;
			checksState = 'ready';
		} catch {
			if (request !== checksRequest) return;
			// ⛔ Jamais « rien à signaler » par défaut : l'échec se dit (M-a10).
			checksState = 'error';
		}
	}

	/** K9 : après une réévaluation ou une récupération de cours, relire les contrôles. */
	function reloadChecks(): void {
		if (checksTarget) void openChecks(checksTarget);
	}

	function openRevaluation(fy: FiscalYearResponse): void {
		revaluationTarget = fy;
		revaluationOpen = true;
	}

	/** K7 : du panneau vers le dialogue de création. */
	function createFromChecks(): void {
		checksOpen = false;
		openCreate();
	}

	/** Du rappel du dialogue de clôture vers le panneau complet. */
	function openChecksFromClose(): void {
		const target = closeTarget;
		closeOpen = false;
		if (target) void openChecks(target);
	}

	// --- Close ---
	async function loadCloseChecks(fy: FiscalYearResponse): Promise<void> {
		const request = ++closeChecksRequest;
		closeChecksData = null;
		closeChecksState = 'loading';
		try {
			const data = await getClosingChecks(fy.id);
			if (request !== closeChecksRequest) return;
			closeChecksData = data;
			closeChecksState = 'ready';
		} catch {
			if (request !== closeChecksRequest) return;
			closeChecksState = 'error';
		}
	}

	/** Compte les pièces à rattacher de l'exercice, bornes comprises (dates `AAAA-MM-JJ`, comparées en texte). */
	async function loadCloseUnattached(fy: FiscalYearResponse): Promise<void> {
		const request = ++closeUnattachedRequest;
		closeUnattached = null;
		let next: number | 'error';
		try {
			const pieces = await listUnattachedPieces();
			next = pieces.filter((p) => {
				const date = p.formerEntry?.date;
				return date !== undefined && date >= fy.startDate && date <= fy.endDate;
			}).length;
		} catch {
			next = 'error';
		}
		if (request === closeUnattachedRequest) closeUnattached = next;
	}

	function openClose(fy: FiscalYearResponse): void {
		closeTarget = fy;
		void loadCloseUnattached(fy);
		closeError = '';
		closeOpen = true;
		// Le rappel se charge sans retarder le geste : le bouton reste actif.
		void loadCloseChecks(fy);
	}

	async function submitClose(): Promise<void> {
		if (!closeTarget) return;
		closeSubmitting = true;
		closeError = '';
		try {
			await closeFiscalYear(closeTarget.id);
			notifySuccess(msg('fiscal-year-closed', 'Exercice clôturé'));
			closeOpen = false;
			closeTarget = null;
		} catch (err) {
			if (isApiError(err)) {
				// Story 15-12a (#543) — un exercice antérieur est encore ouvert :
				// le message du serveur le nomme. Traité AVANT la branche
				// ILLEGAL_STATE_TRANSITION, qui dirait « déjà clôturé » à tort.
				// Story 37-5 (AC-9) — un compte en devise n'est pas réévalué : même
				// traitement (message du serveur, dialogue fermé).
				if (
					err.code === 'EARLIER_FISCAL_YEAR_OPEN' ||
					err.code === 'FOREIGN_ACCOUNTS_NOT_REVALUED'
				) {
					closeError = err.message;
					notifyError(err.message);
					closeOpen = false;
				} else if (err.code === 'ILLEGAL_STATE_TRANSITION') {
					// Story 3.7 P3-M8 — mapping context-aware ILLEGAL_STATE_TRANSITION
					// vers la clé i18n spécifique « déjà clôturé ».
					closeError = msg(
						'error-fiscal-year-already-closed',
						'Cet exercice est déjà clôturé'
					);
					notifyError(closeError);
					closeOpen = false;
				} else {
					closeError = err.message;
					notifyError(err.message);
				}
			} else {
				closeError = msg('error-unexpected', 'Erreur inattendue.');
				notifyError(closeError);
			}
		} finally {
			closeSubmitting = false;
		}
		// Code Review Pass 1 F11 — refresh hors du try/catch principal pour
		// que `closeSubmitting` soit toujours libéré, même si le reload échoue.
		// Un reload échoué affiche l'avis de lecture (`loadError`) à la place du tableau.
		await loadFiscalYears();
	}

	// --- Reopen (Story 14-2) ---
	function openReopen(fy: FiscalYearResponse): void {
		reopenTarget = fy;
		reopenMotif = '';
		reopenError = '';
		reopenOpen = true;
	}

	async function submitReopen(): Promise<void> {
		if (!reopenTarget) return;
		// Garde-fou client (le bouton est déjà `disabled`, mais défense en profondeur).
		if (reopenClientError) {
			reopenError = reopenClientError;
			return;
		}
		reopenSubmitting = true;
		reopenError = '';
		try {
			await reopenFiscalYear(reopenTarget.id, { motif: reopenMotif.trim() });
			notifySuccess(msg('fiscal-year-reopened', 'Exercice rouvert.'));
			reopenOpen = false;
			reopenTarget = null;
		} catch (err) {
			// Erreur inline (modale reste ouverte). Le serveur renvoie un message
			// localisé distinct pour « déjà ouvert » / garde LIFO (D7).
			if (isApiError(err)) {
				reopenError = err.message;
				notifyError(err.message);
			} else {
				reopenError = msg('error-unexpected', 'Erreur inattendue.');
				notifyError(reopenError);
			}
		} finally {
			reopenSubmitting = false;
		}
		// Refresh hors try/catch (miroir submitClose) — libère toujours le flag.
		await loadFiscalYears();
	}
</script>

<svelte:head>
	<title>{msg('fiscal-year-title', 'Exercices comptables')} - Kesh</title>
</svelte:head>

<div class="mb-6 flex items-center justify-between">
	<h1 class="text-2xl font-semibold text-text">
		{msg('fiscal-year-title', 'Exercices comptables')}
	</h1>
	{#if canMutate}
		<Button onclick={openCreate} data-testid="fiscal-year-create-button">
			<Plus class="mr-2 h-4 w-4" aria-hidden="true" />
			{msg('fiscal-year-create-button', 'Nouvel exercice')}
		</Button>
	{/if}
</div>

{#if loading}
	<p class="text-sm text-text-muted">{msg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<Notice tone="erreur" data-testid="fiscal-year-load-error">
		{loadError}
		{#snippet action()}
			<Button
				variant="outline"
				size="sm"
				data-testid="fiscal-year-retry"
				onclick={() => loadFiscalYears()}
			>
				{msg('fiscal-year-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else}
	{#if outOfOrder}
		<!-- Story 15-12b (#543, AC 15) : la marche à suivre, dans l'ordre que les gardes
		     acceptent — clôturer le plus ancien ouvert ; sinon rouvrir à partir du plus
		     récent clos. Jamais « rouvrir l'exercice clos le plus proche » en premier. -->
		<div
			class="mb-4 rounded-md border border-amber-500/40 bg-amber-500/10 px-4 py-3 text-sm text-text"
			role="status"
			data-testid="fiscal-year-out-of-order"
		>
			{i18nMsg(
				'fiscal-year-out-of-order-warning',
				'« { $open } » est ouvert alors qu’un exercice postérieur, « { $closed } », est clôturé : rien ne peut y être enregistré tant que l’ordre n’est pas rétabli. Clôturez « { $open } » si ses comptes sont arrêtés, puis les exercices ouverts suivants, du plus ancien au plus récent. Sinon, un administrateur rouvre les exercices postérieurs clôturés, en commençant par le plus récent, « { $latest } » : Kesh ne rouvre un exercice que si aucun exercice plus récent n’est clôturé.',
				{
					open: outOfOrder.open.name,
					closed: outOfOrder.closed.name,
					latest: outOfOrder.latest.name
				}
			)}
		</div>
	{/if}
	<Table.Root data-testid="fiscal-year-table">
		<Table.Header>
			<Table.Row>
				<Table.Head>{msg('fiscal-year-name-label', 'Nom')}</Table.Head>
				<Table.Head>{msg('fiscal-year-start-date-label', 'Début')}</Table.Head>
				<Table.Head>{msg('fiscal-year-end-date-label', 'Fin')}</Table.Head>
				<Table.Head>{msg('fiscal-year-status-label', 'Statut')}</Table.Head>
				<!-- Story 29-1a (AC5) : la colonne est rendue pour TOUS les rôles —
				     « Préparer la clôture » est une lecture ; les gestes gardent leurs
				     conditions (`canMutate`, `isAdmin`). -->
				<Table.Head class="text-right">Actions</Table.Head>
			</Table.Row>
		</Table.Header>
		<Table.Body>
			{#each fiscalYears as fy (fy.id)}
				<Table.Row data-testid="fiscal-year-row-{fy.id}">
					<Table.Cell class="font-medium">{fy.name}</Table.Cell>
					<Table.Cell>{formatSwissDate(fy.startDate)}</Table.Cell>
					<Table.Cell>{formatSwissDate(fy.endDate)}</Table.Cell>
					<Table.Cell>
						{#if fy.status === 'Open'}
							<span class="inline-flex items-center rounded-full bg-green-100 px-2 py-0.5 text-xs font-medium text-green-700">
								{msg('fiscal-year-status-open', 'Ouvert')}
							</span>
						{:else}
							<span class="inline-flex items-center rounded-full bg-gray-100 px-2 py-0.5 text-xs font-medium text-gray-700">
								{msg('fiscal-year-status-closed', 'Clôturé')}
							</span>
						{/if}
					</Table.Cell>
					<Table.Cell class="text-right">
						<div class="flex items-center justify-end gap-1">
							{#if fy.status === 'Open'}
								<Button
									variant="ghost"
									size="icon-xs"
									data-testid="fiscal-year-checks-{fy.id}"
									title={i18nMsg('fiscal-years-checks-button', 'Préparer la clôture')}
									onclick={() => openChecks(fy)}
									aria-label="{i18nMsg('fiscal-years-checks-button', 'Préparer la clôture')} {fy.name}"
								>
									<ClipboardCheck class="h-4 w-4" aria-hidden="true" />
								</Button>
							{/if}
							<!-- Story 37-5 (AC-6) — exercice ouvert ET multi-devises, Comptable et
							     Administrateur ; en mono-devise, rien n'apparaît (D1, R3). -->
							{#if fy.status === 'Open' && fy.multiCurrency && canMutate}
								<Button
									variant="ghost"
									size="icon-xs"
									data-testid="fiscal-year-revaluation-{fy.id}"
									title={i18nMsg('fiscal-years-revaluation-button', 'Réévaluer les devises')}
									onclick={() => openRevaluation(fy)}
									aria-label="{i18nMsg('fiscal-years-revaluation-button', 'Réévaluer les devises')} {fy.name}"
								>
									<ArrowLeftRight class="h-4 w-4" aria-hidden="true" />
								</Button>
							{/if}
							{#if canMutate}
								<Button
									variant="ghost"
									size="icon-xs"
									onclick={() => openRename(fy)}
									aria-label="{msg('fiscal-year-rename-button', 'Renommer')} {fy.name}"
								>
									<Pencil class="h-4 w-4" aria-hidden="true" />
								</Button>
							{/if}
								<!-- Un bouton désactivé porte `pointer-events: none` (button.svelte) :
								     le survol n'atteint pas son `title`. L'infobulle est donc portée
								     aussi par une enveloppe, qui reçoit le survol (revue P1 15-12a, B-3). -->
								{#if fy.status === 'Open' && canMutate}
									{@const earlierOpen = earliestEarlierOpen(fy)}
									{@const closeHint = earlierOpen
										? i18nMsg(
												'fiscal-year-close-blocked-earlier-open',
												`Clôturez d’abord « ${earlierOpen.name} », plus ancien et encore ouvert.`,
												{ name: earlierOpen.name }
											)
										: undefined}
									<span class="inline-flex" title={closeHint}>
										<Button
											variant="ghost"
											size="icon-xs"
											data-testid="fiscal-year-close-{fy.id}"
											disabled={earlierOpen !== null}
											title={closeHint}
											onclick={() => openClose(fy)}
											aria-label="{msg('fiscal-year-close-button', 'Clôturer')} {fy.name}"
										>
											<Lock class="h-4 w-4" aria-hidden="true" />
										</Button>
									</span>
								{/if}
								{#if fy.status === 'Closed' && isAdmin}
									{@const blocker = latestLaterClosed(fy)}
									{@const reopenHint = blocker
										? i18nMsg(
												'fiscal-year-reopen-blocked-later-closed',
												`Rouvrez d’abord « ${blocker.name} », plus récent et encore clôturé.`,
												{ name: blocker.name }
											)
										: undefined}
									<span class="inline-flex" title={reopenHint}>
										<Button
											variant="ghost"
											size="icon-xs"
											data-testid="fiscal-year-reopen-{fy.id}"
											disabled={blocker !== null}
											title={reopenHint}
											onclick={() => openReopen(fy)}
											aria-label="{msg('fiscal-year-reopen-button', 'Réouvrir')} {fy.name}"
										>
											<LockOpen class="h-4 w-4" aria-hidden="true" />
										</Button>
									</span>
								{/if}
							</div>
						</Table.Cell>
				</Table.Row>
			{:else}
				<Table.Row>
					<Table.Cell colspan={5} class="text-center text-text-muted">
						{msg('fiscal-year-list-empty', 'Aucun exercice comptable.')}
					</Table.Cell>
				</Table.Row>
			{/each}
		</Table.Body>
	</Table.Root>
{/if}

<!-- Dialog : créer un exercice -->
<Dialog.Root bind:open={createOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{msg('fiscal-year-create-button', 'Nouvel exercice')}</Dialog.Title>
		</Dialog.Header>
		<form
			onsubmit={(e) => {
				e.preventDefault();
				void submitCreate();
			}}
			class="mt-4 flex flex-col gap-4"
		>
			<div>
				<label for="fy-create-name" class="text-sm font-medium text-text">
					{msg('fiscal-year-name-label', 'Nom')}
				</label>
				<Input id="fy-create-name" bind:value={createForm.name} autocomplete="off" />
			</div>
			<div>
				<label for="fy-create-start" class="text-sm font-medium text-text">
					{msg('fiscal-year-start-date-label', 'Début')}
				</label>
				<Input id="fy-create-start" type="date" bind:value={createForm.startDate} />
			</div>
			<div>
				<label for="fy-create-end" class="text-sm font-medium text-text">
					{msg('fiscal-year-end-date-label', 'Fin')}
				</label>
				<Input id="fy-create-end" type="date" bind:value={createForm.endDate} />
			</div>
			{#if createError}
				<p class="text-sm text-red-600" role="alert">{createError}</p>
			{/if}
			<Dialog.Footer>
				<Dialog.Close>
					<Button variant="outline" type="button">
						{msg('common-cancel', 'Annuler')}
					</Button>
				</Dialog.Close>
				<Button type="submit" disabled={createSubmitting}>
					{createSubmitting
						? msg('common-creating', 'Création…')
						: msg('common-create', 'Créer')}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : renommer un exercice -->
<Dialog.Root bind:open={renameOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>
				{msg('fiscal-year-rename-button', 'Renommer')} « {renameTarget?.name ?? ''} »
			</Dialog.Title>
		</Dialog.Header>
		<form
			onsubmit={(e) => {
				e.preventDefault();
				void submitRename();
			}}
			class="mt-4 flex flex-col gap-4"
		>
			<div>
				<label for="fy-rename-name" class="text-sm font-medium text-text">
					{msg('fiscal-year-name-label', 'Nom')}
				</label>
				<Input id="fy-rename-name" bind:value={renameName} autocomplete="off" />
			</div>
			{#if renameTarget}
				<div class="grid grid-cols-2 gap-3 text-sm text-text-muted">
					<div>
						<dt class="font-medium">
							{msg('fiscal-year-start-date-label', 'Début')}
						</dt>
						<dd>{formatSwissDate(renameTarget.startDate)}</dd>
					</div>
					<div>
						<dt class="font-medium">
							{msg('fiscal-year-end-date-label', 'Fin')}
						</dt>
						<dd>{formatSwissDate(renameTarget.endDate)}</dd>
					</div>
				</div>
			{/if}
			{#if renameError}
				<p class="text-sm text-red-600" role="alert">{renameError}</p>
			{/if}
			<Dialog.Footer>
				<Dialog.Close>
					<Button variant="outline" type="button">
						{msg('common-cancel', 'Annuler')}
					</Button>
				</Dialog.Close>
				<Button type="submit" disabled={renameSubmitting}>
					{renameSubmitting
						? msg('common-saving', 'Enregistrement…')
						: msg('common-save', 'Enregistrer')}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : confirmer clôture -->
<Dialog.Root bind:open={closeOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>
				{msg('fiscal-year-close-confirmation-title', "Clôturer l'exercice ?")}
			</Dialog.Title>
			<!-- Story 29-1a (AC6) — le rappel des contrôles préalables. Le bouton
			     « Clôturer » reste actif pendant le chargement et après un échec (le
			     serveur fait foi) ; depuis la Story 37-5, il est désactivé quand K9 est en
			     attention. ⛔ Ni « Aucun point » ni « N point(s) » avant la réponse (M-a22). -->
			<div class="rounded-md border border-border p-3 text-sm" data-testid="fiscal-year-close-checks">
				{#if closeChecksState === 'loading'}
					<p class="text-text-muted" role="status" data-testid="fiscal-year-close-checks-loading">
						{i18nMsg('fiscal-years-checks-loading', 'Lecture des contrôles…')}
					</p>
				{:else if closeChecksState === 'error'}
					<p class="text-text-muted" data-testid="fiscal-year-close-checks-error">
						{i18nMsg(
							'fiscal-years-checks-reminder-error',
							'Les contrôles préalables n’ont pas pu être lus. Vous pouvez clôturer quand même, ou les consulter plus tard depuis « Préparer la clôture ».'
						)}
					</p>
				{:else if closePoints.length === 0}
					<p class="text-success" data-testid="fiscal-year-close-checks-none">
						{i18nMsg('fiscal-years-checks-reminder-none', 'Aucun point à vérifier.')}
					</p>
				{:else}
					<p class="font-medium text-warning" data-testid="fiscal-year-close-checks-count">
						{i18nMsg('fiscal-years-checks-reminder-count', '{ $count } point(s) à vérifier :', {
							count: closePoints.length
						})}
					</p>
					<ul class="ml-4 list-disc text-text">
						{#each closePoints as point (point.code)}
							<li data-testid="fiscal-year-close-checks-point-{point.code}">{checkTitle(point.code)}</li>
						{/each}
					</ul>
					<button
						type="button"
						class="mt-1 text-xs text-primary underline"
						data-testid="fiscal-year-close-checks-open-panel"
						onclick={openChecksFromClose}
					>
						{i18nMsg('fiscal-years-checks-reminder-link', 'Voir le détail dans « Préparer la clôture »')}
					</button>
				{/if}
			</div>
			<Dialog.Description>
				{#if closeTarget}
					{i18nMsg(
						'fiscal-year-close-confirmation-body',
						`Vous êtes sur le point de clôturer « ${closeTarget.name} ». Aucune écriture, facture ou paiement ne pourra plus y être enregistré tant qu’il reste clôturé ; seul un administrateur peut le rouvrir (avec un motif tracé). Confirmer ?`,
						{ name: closeTarget.name }
					)}
				{/if}
			</Dialog.Description>
			<!-- Story 41-5 (AC13) — rien sans pièce à rattacher ni avant la réponse. -->
			{#if closeUnattached === 'error'}
				<p class="text-sm text-text-muted" data-testid="fiscal-year-close-unattached-error">
					{i18nMsg('fiscal-years-unattached-pieces-error', 'Les pièces à rattacher n’ont pas pu être lues.')}
				</p>
			{:else if closeUnattached}
				<p class="text-sm" data-testid="fiscal-year-close-unattached">
					{i18nMsg(
						'fiscal-years-unattached-pieces',
						'Pièces à rattacher qui viennent d’écritures de cet exercice : { $count }.',
						{ count: closeUnattached }
					)}
					<a class={LINK_CLASS} href="/journal-entries">
						{i18nMsg('fiscal-years-unattached-pieces-link', 'Voir dans les écritures comptables')}
					</a>
				</p>
			{/if}
		</Dialog.Header>
		{#if closeError}
			<p class="text-sm text-red-600" role="alert">{closeError}</p>
		{/if}
		{#if closeBlockedByK9}
			<p class="text-sm text-error" data-testid="fiscal-year-close-blocked-k9">
				{i18nMsg('fiscal-years-checks-k9-close-blocked', 'Réévaluez d’abord les comptes en devise.')}
			</p>
		{/if}
		<Dialog.Footer>
			<Dialog.Close>
				<Button variant="outline" type="button">
					{msg('common-cancel', 'Annuler')}
				</Button>
			</Dialog.Close>
			<Button
				type="button"
				data-testid="fiscal-year-close-confirm"
				class="bg-red-600 hover:bg-red-700"
				disabled={closeSubmitting || closeBlockedByK9}
				onclick={submitClose}
			>
				{closeSubmitting
					? msg('closing', 'Clôture…')
					: msg('fiscal-year-close-confirmation-action', 'Clôturer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : préparer la clôture (Story 29-1a, AC5 — tout rôle, lecture seule) -->
<Dialog.Root bind:open={checksOpen}>
	<Dialog.Content class="max-h-[85vh] grid-cols-[minmax(0,1fr)] overflow-y-auto sm:max-w-2xl" data-testid="fiscal-year-checks-dialog">
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('fiscal-years-checks-title', 'Préparer la clôture — { $name }', {
					name: checksTarget?.name ?? ''
				})}
			</Dialog.Title>
		</Dialog.Header>
		<FiscalYearChecks
			loadState={checksState}
			checks={checksData}
			onCreateFiscalYear={canMutate ? createFromChecks : undefined}
			canAct={canMutate}
			canRevalue={canMutate}
			onChecksChanged={reloadChecks}
		/>
		<Dialog.Footer>
			<Dialog.Close>
				<Button variant="outline" type="button" data-testid="fiscal-year-checks-close">
					{i18nMsg('fiscal-years-checks-close', 'Fermer')}
				</Button>
			</Dialog.Close>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : réévaluer les devises (Story 37-5, AC-6 — Comptable, Administrateur) -->
<Dialog.Root bind:open={revaluationOpen}>
	<Dialog.Content
		class="max-h-[90vh] overflow-y-auto sm:max-w-6xl"
		data-testid="fiscal-year-revaluation-dialog"
	>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('fiscal-years-revaluation-title', 'Réévaluer les devises — { $name }', {
					name: revaluationTarget?.name ?? ''
				})}
			</Dialog.Title>
		</Dialog.Header>
		{#if revaluationOpen && revaluationTarget}
			<RevaluationPanel fiscalYearId={revaluationTarget.id} mode="full" />
		{/if}
		<Dialog.Footer>
			<Dialog.Close>
				<Button variant="outline" type="button" data-testid="fiscal-year-revaluation-close">
					{i18nMsg('fiscal-years-checks-close', 'Fermer')}
				</Button>
			</Dialog.Close>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : confirmer réouverture (Story 14-2 — Admin, motif obligatoire) -->
<Dialog.Root bind:open={reopenOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>
				{msg('fiscal-year-reopen-confirmation-title', 'Rouvrir cet exercice ?')}
			</Dialog.Title>
			<Dialog.Description>
				{#if reopenTarget}
					{i18nMsg(
						'fiscal-year-reopen-confirmation-body',
						`Vous êtes sur le point de rouvrir « ${reopenTarget.name} ». Il redeviendra modifiable (saisie d’écritures) jusqu’à une nouvelle clôture. Un motif est obligatoire et sera conservé dans le journal d’audit.`,
						{ name: reopenTarget.name }
					)}
				{/if}
			</Dialog.Description>
		</Dialog.Header>
		<form
			onsubmit={(e) => {
				e.preventDefault();
				void submitReopen();
			}}
			class="mt-2 flex flex-col gap-3"
		>
			<div>
				<label for="fy-reopen-motif" class="mb-1 block text-sm font-medium text-text">
					{msg('fiscal-year-reopen-motif-label', 'Motif de la réouverture')}
				</label>
				<textarea
					id="fy-reopen-motif"
					data-testid="fiscal-year-reopen-motif"
					bind:value={reopenMotif}
					rows="3"
					aria-invalid={reopenMotif.trim() !== '' && reopenClientError !== ''}
					aria-describedby={reopenMotif.trim() !== '' && reopenClientError !== ''
						? 'fy-reopen-motif-error'
						: undefined}
					class="w-full rounded-md border border-border bg-background px-2 py-1 text-sm"
				></textarea>
				<!-- #1340 : le refus du motif trop long se lit ici ; le motif vide reste muet. -->
				{#if reopenMotif.trim() !== '' && reopenClientError !== ''}
					<p
						id="fy-reopen-motif-error"
						class="mt-1 text-sm text-red-600"
						role="alert"
						data-testid="fiscal-year-reopen-motif-error"
					>
						{reopenClientError}
					</p>
				{/if}
			</div>
			{#if reopenError}
				<p class="text-sm text-red-600" role="alert">{reopenError}</p>
			{/if}
			<Dialog.Footer>
				<Dialog.Close>
					<Button variant="outline" type="button">
						{msg('common-cancel', 'Annuler')}
					</Button>
				</Dialog.Close>
				<Button
					type="submit"
					data-testid="fiscal-year-reopen-confirm"
					disabled={reopenSubmitting || !!reopenClientError}
				>
					{reopenSubmitting
						? msg('common-saving', 'Enregistrement…')
						: msg('fiscal-year-reopen-confirmation-action', "Rouvrir l'exercice")}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
