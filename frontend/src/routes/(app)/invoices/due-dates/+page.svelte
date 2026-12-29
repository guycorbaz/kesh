<!--
  Story 5.4 — Page échéancier.
  Filtre défaut : paymentStatus=unpaid, sort=dueDate ASC.
  Surlignage lignes overdue (fond orange clair). Summary d'impayées en tête.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Notice } from '$lib/components/ui/notice';
	import { Download } from '@lucide/svelte';
	import { onDestroy, onMount, tick } from 'svelte';
	import * as Table from '$lib/components/ui/table';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';

	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { triggerDownload } from '$lib/shared/utils/download';
	import { filtreDeLAdresse, saisieDeFiltre, sortieDeFiltre } from '$lib/shared/utils/date-filtre';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import {
		listDueDates,
		settleInvoice,
		exportDueDatesCsv,
	} from '$lib/features/invoices/invoices.api';
	import type {
		DueDateItem,
		DueDatesSummary,
		PaymentStatusFilter,
		InvoiceSortBy,
		SortDirection,
	} from '$lib/features/invoices/invoices.types';
	import {
		formatExactAmount,
		formatInvoiceTotal,
		paymentStatusOf,
	} from '$lib/features/invoices/invoice-helpers';
	import ContactPicker from '$lib/components/invoices/ContactPicker.svelte';
	import type { ContactResponse } from '$lib/features/contacts/contacts.types';
	import { getContact } from '$lib/features/contacts/contacts.api';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import PaymentStatusBadge from '$lib/features/invoices/PaymentStatusBadge.svelte';
	import SettleInvoicePanel, {
		SETTLE_PANEL_NOTE_ID,
		type SettlementPayload,
	} from '$lib/features/invoices/SettleInvoicePanel.svelte';
	import { settleLeftNotice } from '$lib/features/invoices/settle-left-notice';
	import { restoreSettleFocus } from '$lib/features/invoices/settle-panel-focus';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	// fx-filtre-comptes : exempté — les comptes du règlement sont filtrés à l'entrée
	// de `SettleInvoicePanel`.
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import {
		listBankAccounts,
		type BankAccountSummary,
	} from '$lib/features/bank-accounts/bank-accounts.api';

	const VALID_PAYMENT_STATUS: PaymentStatusFilter[] = ['all', 'unpaid', 'overdue', 'paid'];

	// D2 (review pass 1 G2 D) : map locale-stable des labels filter (le
	// fallback `i18nMsg(key, ps)` exposait raw `'unpaid'` aux UI FR/DE/IT
	// si la clé FTL manquait). Fallbacks FR explicites au lieu du mot-clé.
	const FILTER_FALLBACK_FR: Record<PaymentStatusFilter, string> = {
		all: 'Toutes',
		unpaid: 'Impayées',
		overdue: 'En retard',
		paid: 'Payées',
	};

	// B2 (review pass 1 G2 B) : export CSV gated Comptable+ — masquer le
	// bouton pour Consultation pour éviter un 403 au clic.
	// #2108 : les mutations de l'écran (règlement) sont Comptable+ ; le masquage ne protège
	// rien, le 403 du serveur fait foi.
	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable',
	);
	const canExportCsv = $derived(canWrite);
	// Story 90-1 (#1874) : `TotalTtc`, le montant de la colonne ; un favori
	// `?sortBy=TotalAmount` (l'ancien tri sur le HT) retombe sur `DueDate`.
	const VALID_SORT_BY: InvoiceSortBy[] = ['Date', 'DueDate', 'TotalTtc', 'ContactName'];
	const VALID_SORT_DIR: SortDirection[] = ['Asc', 'Desc'];

	let items = $state<DueDateItem[]>([]);
	let total = $state(0);
	let summary = $state<DueDatesSummary>({
		unpaidCount: 0,
		unpaidTotal: '0',
		overdueCount: 0,
		overdueTotal: '0',
	});
	// 105-4 (#2117) : `loading` vaut vrai dès l'ouverture (l'écran ne dit jamais « Aucune facture » avant la
	// première lecture) ; `summaryKnown` : les totaux ne s'affichent qu'une fois la liste lue (jamais des zéros
	// d'ouverture ou d'échec) ; `loadError` : l'avis d'une lecture en échec, `''` sinon.
	let loading = $state(true);
	let loadError = $state('');
	let summaryKnown = $state(false);

	let search = $state('');
	let effectiveSearch = $state('');
	let paymentStatus = $state<PaymentStatusFilter>('unpaid');
	let contactFilter = $state<ContactResponse | null>(null);
	// Story 119-3 (#2137) : le contact demandé par l'adresse, quand il n'a pas pu être lu. Le filtre reste
	// posé, sur son seul numéro, et un avis le dit ; l'oublier montrerait tous les contacts sans un mot.
	let contactIdSansNom = $state<number | null>(null);
	const contactIdFiltre = $derived(contactFilter?.id ?? contactIdSansNom);
	let dueBeforeFilter = $state('');
	let sortBy = $state<InvoiceSortBy>('DueDate');
	let sortDirection = $state<SortDirection>('Asc');
	let limit = $state(20);
	let offset = $state(0);

	let debounceHandle: ReturnType<typeof setTimeout> | null = null;
	let mounted = $state(false);
	let loadSeq = 0;

	// Story 116-4a (#2277) — la facture dont le panneau de règlement est ouvert, `null` s'il est fermé. Ouvert,
	// il éteint les autres gestes de la page (D2) : un filtre changerait l'adresse, donc quitterait la saisie.
	let markTarget = $state<DueDateItem | null>(null);
	const settleNoteId = $derived(markTarget !== null ? SETTLE_PANEL_NOTE_ID : undefined);
	let markSubmitting = $state(false);
	let markError = $state('');
	let titleEl = $state<HTMLHeadingElement | null>(null);
	/** La page est quittée : son panneau et ses avis ne montrent plus rien. */
	let left = false;
	onDestroy(() => (left = true));
	// Revue P1 de la 33-6 (E-4 = A-4) : même geste que la fiche facture. Tant que la liste
	// n'a pas été relue, ses montants sont périmés : aucun « Régler » n'est offert.
	// Story 34-5 (#951, C-e343-4) : après un 409 de version, rien n'a été écrit —
	// `conflict` (liste relue) et `conflict-blocked` (pas relue). `settleUnknownNumber`
	// nomme la facture dans les deux avis.
	type SettleBlocking = 'blocked' | 'conflict-blocked';
	let settleUnknownNumber = $state<string | null>(null);
	let settleOutcome = $state<'known' | 'verify' | 'conflict' | SettleBlocking>('known');
	let settleRereading = $state(false);
	let settleBlocked = $derived(
		settleOutcome === 'blocked' || settleOutcome === 'conflict-blocked',
	);

	/** Le texte de l'avis d'un règlement non confirmé (issue inconnue ou conflit), `''` sinon. */
	const settleNotice = $derived.by(() => {
		switch (settleOutcome) {
			case 'verify':
				return i18nMsg(
					'due-dates-settle-unknown',
					'L’issue du règlement de la facture { $number } n’est pas connue : le serveur ne l’a pas confirmé, et il a pu être enregistré. Vérifiez son reste dû ci-dessous, ou sa fiche, avant de réessayer.',
					{ number: settleUnknownNumber ?? '' },
				);
			case 'blocked':
				// Story 120-3 (#1835) : pendant la relecture, l'avis ne dit pas qu'elle a échoué.
				return settleRereading
					? i18nMsg(
							'due-dates-settle-unknown-rereading',
							'L’issue du règlement de la facture { $number } n’est pas connue. Relecture de la liste en cours…',
							{ number: settleUnknownNumber ?? '' },
						)
					: i18nMsg(
							'due-dates-settle-unknown-reread-failed',
							'L’issue du règlement de la facture { $number } n’est pas connue, et la liste n’a pas pu être relue. Les règlements restent indisponibles tant qu’elle n’a pas été relue.',
							{ number: settleUnknownNumber ?? '' },
						);
			case 'conflict':
				return i18nMsg(
					'due-dates-settle-conflict',
					'Le règlement de la facture { $number } n’a pas été enregistré : elle a été modifiée entre-temps. La liste a été relue : vérifiez son reste dû ci-dessous, ou sa fiche, avant de recommencer.',
					{ number: settleUnknownNumber ?? '' },
				);
			case 'conflict-blocked':
				return settleRereading
					? i18nMsg(
							'due-dates-settle-conflict-rereading',
							'Le règlement de la facture { $number } n’a pas été enregistré : elle a changé. Relecture de la liste en cours…',
							{ number: settleUnknownNumber ?? '' },
						)
					: i18nMsg(
							'due-dates-settle-conflict-reread-failed',
							'Le règlement de la facture { $number } n’a pas été enregistré : elle a changé, et la liste n’a pas pu être relue. Les règlements restent indisponibles tant qu’elle n’a pas été relue.',
							{ number: settleUnknownNumber ?? '' },
						);
			default:
				return '';
		}
	});

	/**
	 * Relit la liste : `blocking` tant qu'elle n'a pas été relue, `arrival` ensuite.
	 *
	 * `settleRereading` n'est remis à faux que par `load()`, à la fin du chargement le plus
	 * récent (revue P3, C3-1) : une relecture supplantée par un filtre laisse la relecture
	 * « en cours » jusqu'à l'issue du chargement qui l'emporte — sans quoi l'avis dirait
	 * « n'a pas pu être relue » et offrirait *Relire* pendant ce chargement.
	 */
	async function rereadAfterSettle(blocking: SettleBlocking, arrival: 'verify' | 'conflict') {
		settleOutcome = blocking;
		settleRereading = true;
		const relue = await load();
		if (relue) settleOutcome = arrival;
	}

	/** « Relire » depuis un état bloquant : l'état d'arrivée suit celui d'origine. */
	function rereadFromBlocked() {
		return settleOutcome === 'conflict-blocked'
			? rereadAfterSettle('conflict-blocked', 'conflict')
			: rereadAfterSettle('blocked', 'verify');
	}
	// Chargés une fois : le panneau de règlement en a besoin pour proposer une
	// contrepartie (Story 24-3, #372).
	let settleAccounts = $state<AccountResponse[]>([]);
	let settleBankAccounts = $state<BankAccountSummary[]>([]);
	/** Story 120-3 (#2138) — une des deux listes n'a pas pu être lue : le panneau le dit. */
	let settleListsError = $state(false);

	/** Lit les deux listes ; celle qui se lit se garde, même si l'autre échoue. */
	async function loadSettleLists() {
		settleListsError = false;
		const [comptes, banques] = await Promise.allSettled([
			fetchAccounts(false),
			listBankAccounts(false),
		]);
		if (comptes.status === 'fulfilled') settleAccounts = comptes.value;
		if (banques.status === 'fulfilled') settleBankAccounts = banques.value;
		settleListsError = comptes.status === 'rejected' || banques.status === 'rejected';
	}
	// Rien de réactif n'est LU avant le premier `await` : l'effet ne se relance pas.
	$effect(() => {
		void loadSettleLists();
	});

	async function initFromUrl() {
		const params = page.url.searchParams;
		search = params.get('search') ?? '';
		effectiveSearch = search;
		const rawPs = params.get('paymentStatus') ?? 'unpaid';
		paymentStatus = (VALID_PAYMENT_STATUS as string[]).includes(rawPs)
			? (rawPs as PaymentStatusFilter)
			: 'unpaid';
		dueBeforeFilter = filtreDeLAdresse(params.get('dueBefore'));
		const rawContactId = parseInt(params.get('contactId') ?? '', 10);
		if (Number.isFinite(rawContactId) && rawContactId > 0) {
			try {
				contactFilter = await getContact(rawContactId);
			} catch {
				// Un contact choisi pendant la lecture l'emporte : ni filtre sans nom, ni avis.
				if (contactFilter === null) contactIdSansNom = rawContactId;
			}
		}
		const rawSortBy = params.get('sortBy') ?? 'DueDate';
		sortBy = (VALID_SORT_BY as string[]).includes(rawSortBy)
			? (rawSortBy as InvoiceSortBy)
			: 'DueDate';
		const rawSortDir = params.get('sortDirection') ?? 'Asc';
		sortDirection = (VALID_SORT_DIR as string[]).includes(rawSortDir)
			? (rawSortDir as SortDirection)
			: 'Asc';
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
		if (effectiveSearch) p.set('search', effectiveSearch);
		// D1 (review pass 1 G2 D) : URL share-friendly — toujours écrire
		// `paymentStatus` même si défaut, pour qu'un lien partagé montre
		// exactement ce que voit le destinataire (sans dépendre du défaut
		// backend qui pourrait évoluer).
		p.set('paymentStatus', paymentStatus);
		if (contactIdFiltre !== null) p.set('contactId', String(contactIdFiltre));
		if (dueBeforeFilter) p.set('dueBefore', dueBeforeFilter);
		if (sortBy !== 'DueDate') p.set('sortBy', sortBy);
		if (sortDirection !== 'Asc') p.set('sortDirection', sortDirection);
		if (limit !== 20) p.set('limit', String(limit));
		if (offset !== 0) p.set('offset', String(offset));
		const s = p.toString();
		goto(`/invoices/due-dates${s ? `?${s}` : ''}`, {
			replaceState: true,
			keepFocus: true,
			noScroll: true,
		});
	}

	/** Vrai si la liste affichée est celle que le serveur vient de rendre. */
	async function load(): Promise<boolean> {
		const seq = ++loadSeq;
		loadError = '';
		loading = true;
		let replie = false;
		try {
			const res = await listDueDates({
				search: effectiveSearch || undefined,
				contactId: contactIdFiltre ?? undefined,
				dueBefore: dueBeforeFilter || undefined,
				paymentStatus,
				sortBy,
				sortDirection,
				limit,
				offset,
			});
			if (seq !== loadSeq) return false;
			// Story 119-3 (#1988) : la page demandée s'est vidée (sa dernière ligne a été réglée) : la dernière page
			// qui reste, que `$effect` relit ; la liste n'est jamais dite vide. Motif de la liste des factures.
			const derniere = Math.floor((res.total - 1) / limit) * limit;
			if (res.items.length === 0 && res.total > 0 && derniere < offset) {
				replie = true;
				offset = derniere;
				return false;
			}
			items = res.items;
			total = res.total;
			summary = res.summary;
			summaryKnown = true;
			// Story 34-5 (revue P1, E1-5) : toute liste relue avec succès lève l'état
			// bloquant, y compris le chargement d'un filtre qui a supplanté la relecture
			// d'après un règlement — sans quoi l'avis dirait « n'a pas pu être relue » sur
			// une liste fraîche. L'arrivée suit l'origine, comme `rereadFromBlocked`.
			if (settleOutcome === 'blocked') settleOutcome = 'verify';
			else if (settleOutcome === 'conflict-blocked') settleOutcome = 'conflict';
			return true;
		} catch (err) {
			if (seq !== loadSeq) return false;
			// 105-4 (#2117, charte TA7) : toujours un texte, dans l'avis à la place de la liste ; plus de toast.
			loadError = errorMessageOf(
				err,
				i18nMsg('due-dates-load-error', "L'échéancier n'a pas pu être chargé."),
			);
			items = [];
			total = 0;
			summaryKnown = false;
			return false;
		} finally {
			// Le chargement le plus récent clôt aussi la relecture d'après un règlement
			// (C3-1) : réussi, il vient de lever l'état bloquant ; en échec, l'avis d'échec
			// et *Relire* s'affichent seulement maintenant. Un repli relance la lecture (`offset` a
			// changé) : ni le chargement ni la relecture ne s'éteignent entre deux.
			if (seq === loadSeq && !replie) {
				loading = false;
				settleRereading = false;
			}
		}
	}

	$effect(() => {
		if (!mounted) return;
		effectiveSearch;
		paymentStatus;
		contactIdFiltre;
		dueBeforeFilter;
		sortBy;
		sortDirection;
		limit;
		offset;
		syncUrl();
		// Story 98-8 (#2060) : un tri rend le focus à son bouton une fois la liste relue (le
		// tableau, masqué pendant la relecture, a été remonté). La mémoire se prend et se vide
		// au départ de la lecture : une autre lecture lancée ensuite (filtre, page) trouve `null`,
		// et `load()` rend `false` pour la lecture supplantée.
		const col = sortFocusCol;
		sortFocusCol = null;
		void load().then(async (ok) => {
			if (!ok || !col) return;
			await tick();
			document.querySelector<HTMLElement>(`[data-testid="${col}"]`)?.focus();
		});
	});

	function onSearchInput(e: Event) {
		search = (e.target as HTMLInputElement).value;
		if (debounceHandle) clearTimeout(debounceHandle);
		debounceHandle = setTimeout(applySearch, 300);
	}

	/** Applique la recherche tapée ; une attente en cours s'arrête là. */
	function applySearch() {
		if (debounceHandle) clearTimeout(debounceHandle);
		debounceHandle = null;
		effectiveSearch = search.trim();
		offset = 0;
	}

	/**
	 * `data-testid` du bouton d'en-tête trié, à refocaliser après la relecture. Un `let`
	 * ordinaire, jamais un `$state` : l'`$effect` de chargement la lirait, et la vider le
	 * relancerait (une lecture de trop).
	 */
	let sortFocusCol: string | null = null;
	const SORT_TESTID: Partial<Record<InvoiceSortBy, string>> = {
		Date: 'due-dates-sort-date',
		DueDate: 'due-dates-sort-due-date',
		ContactName: 'due-dates-sort-contact',
		TotalTtc: 'due-dates-sort-total',
	};

	/** Le sens du tri affiché sur une colonne, `null` si la liste est triée autrement. */
	function sortOf(col: InvoiceSortBy): 'asc' | 'desc' | null {
		if (sortBy !== col) return null;
		return sortDirection === 'Asc' ? 'asc' : 'desc';
	}

	function toggleSort(col: InvoiceSortBy) {
		sortFocusCol = SORT_TESTID[col] ?? null;
		if (sortBy === col) {
			sortDirection = sortDirection === 'Asc' ? 'Desc' : 'Asc';
		} else {
			sortBy = col;
			// Defaults raisonnables : dates ASC (chrono), montants/contacts DESC
			// (plus gros / Z d'abord). Branche morte « Asc : Asc » de pass 1
			// remplacée par un vrai choix par colonne.
			sortDirection = col === 'DueDate' || col === 'Date' || col === 'ContactName' ? 'Asc' : 'Desc';
		}
		offset = 0;
	}

	function openMark(item: DueDateItem) {
		// Une recherche tapée à l'instant part maintenant : plus tard, son changement d'adresse passerait pour
		// un départ, et poserait la question d'une saisie à perdre.
		if (debounceHandle) applySearch();
		markTarget = item;
		markError = '';
	}

	const settleTestid = (item: DueDateItem) => `due-dates-settle-${item.id}`;

	/** *Annuler* ou Échap : le curseur revient au bouton d'ouverture (D8). */
	function cancelSettlePanel() {
		if (!markTarget) return;
		const opener = settleTestid(markTarget);
		markTarget = null;
		markError = '';
		void restoreSettleFocus(opener, titleEl);
	}

	async function handleSettleConfirm(payload: SettlementPayload) {
		if (!markTarget || markSubmitting) return;
		// Capturée avant l'envoi : l'avis nomme la facture réglée (revue P2 de la 33-6, P2-3). Aucune autre ligne
		// ne s'ouvre pendant l'attente : le panneau reste, et *Régler* est éteint.
		const cible = markTarget;
		// Où rendre le curseur une fois la liste relue ; `undefined` : le panneau reste ouvert.
		let focusOpener: string | null | undefined;
		// L'envoi finit AVANT la relecture : la liste masquée n'offre alors aucun *Régler*, et une fois relue elle
		// l'offre, même si c'est un autre chargement qui l'a emporté. Une seule fois : la relecture supplantée
		// peut finir pendant l'envoi SUIVANT, qu'elle ne doit pas donner pour fini (un second clic repartirait).
		let sending = true;
		const endSending = () => {
			if (sending) markSubmitting = false;
			sending = false;
		};
		markSubmitting = true;
		markError = '';
		try {
			// Story 34-5 (#951) : la version de la ligne, lue avec la liste.
			const res = await settleInvoice(cible.id, { ...payload, version: cible.version });
			notifySuccess(
				res.fullySettled
					? i18nMsg('invoice-settle-success-full', 'Règlement enregistré — facture soldée')
					: i18nMsg('invoice-settle-success-partial', 'Règlement partiel enregistré'),
			);
			markTarget = null;
			focusOpener = settleTestid(cible);
			settleOutcome = 'known';
			// ⚠️ Rechargement systématique : un règlement PARTIEL laisse la facture
			// dans la liste, avec un résiduel moindre. Ne recharger que sur solde
			// complet ferait afficher un montant périmé.
			endSending();
			await load();
		} catch (err) {
			if (isSettlementOutcomeUnknown(err)) {
				settleUnknownNumber = cible.invoiceNumber;
				markTarget = null;
				focusOpener = null;
				endSending();
				await rereadAfterSettle('blocked', 'verify');
				// Page quittée pendant l'envoi : l'avis ne s'y lit plus, il se notifie.
				if (left) notifyError(settleLeftNotice('verify', cible.invoiceNumber));
			} else if (isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				// Story 34-5 (C-e343-4) : la facture a changé, rien n'a été écrit. Le
				// panneau se ferme et la liste est relue ; l'avis nomme la facture
				// d'après `cible`, capturée avant l'envoi.
				settleUnknownNumber = cible.invoiceNumber;
				markTarget = null;
				focusOpener = null;
				endSending();
				await rereadAfterSettle('conflict-blocked', 'conflict');
				if (left) notifyError(settleLeftNotice('conflict', cible.invoiceNumber));
			} else if (isApiError(err)) {
				// D4 — le refus se lit dans le panneau ; il ne se notifie que si le panneau n'est plus là.
				if (left) notifyError(err.message);
				else markError = err.message;
			}
		} finally {
			endSending();
			if (focusOpener !== undefined && !left && markTarget === null) {
				void restoreSettleFocus(focusOpener, titleEl);
			}
		}
	}

	let exportingCsv = $state(false);
	async function onExportCsv() {
		exportingCsv = true;
		try {
			// Propage les filtres et le tri visibles à l'écran (review pass 1
			// G2 D). Le fichier suit l'ordre de la liste (#1929).
			const blob = await exportDueDatesCsv({
				search: effectiveSearch || undefined,
				contactId: contactIdFiltre ?? undefined,
				dueBefore: dueBeforeFilter || undefined,
				paymentStatus,
				sortBy,
				sortDirection,
			});
			// #889 : la date du jour du poste, non celle d'UTC (la veille entre minuit et 1 h).
			triggerDownload(blob, `echeancier-${todayLocal()}.csv`);
		} catch (err) {
			if (isApiError(err)) notifyError(err.message);
			else notifyError(i18nMsg('common-error', 'Erreur inattendue'));
		} finally {
			exportingCsv = false;
		}
	}

	// Story 25-4-b1 (#416) — même règle que la fiche, `partial` compris : une
	// facture réglée en partie n'est plus affichée « impayée ».
	function statusOf(inv: DueDateItem) {
		return paymentStatusOf(inv);
	}
</script>

<svelte:head>
	<title>{i18nMsg('due-dates-title', 'Échéancier')} — Kesh</title>
</svelte:head>

<div class="mb-6 flex items-center justify-between">
	<h1 class="text-2xl font-semibold text-text" tabindex="-1" bind:this={titleEl}>
		{i18nMsg('due-dates-title', 'Échéancier')}
	</h1>
	<div class="flex gap-2">
		<!-- Story 21-6c (D-c3) : lien croisé vers la page Rappels. -->
		{#if canWrite}
			<Button variant="outline" href="/invoices/reminders" data-testid="due-dates-link-reminders">
				{i18nMsg('due-dates-link-reminders', 'Voir les rappels')}
			</Button>
		{/if}
		<!-- Story 21-7 : lien croisé vers la balance âgée (onglet adressable ?tab=). -->
		<Button variant="outline" href="/reports?tab=aged-receivables" data-testid="due-dates-link-aged">
			{i18nMsg('due-dates-link-aged', 'Voir la balance âgée')}
		</Button>
	</div>
</div>

{#if settleOutcome === 'verify' || settleOutcome === 'blocked'}
	<div
		class="mb-4 space-y-2 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
		role="alert"
		data-testid="due-dates-settle-unknown"
	>
		<p>{settleNotice}</p>
		{#if settleOutcome === 'blocked' && !settleRereading}
			<Button
				variant="outline"
				onclick={rereadFromBlocked}
				data-testid="due-dates-settle-unknown-reread"
			>
				{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
			</Button>
		{/if}
	</div>
{:else if settleOutcome === 'conflict' || settleOutcome === 'conflict-blocked'}
	<!-- Story 34-5 (#951, C-e343-4) : un 409 de version, rien n'a été écrit. -->
	<div
		class="mb-4 space-y-2 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
		role="alert"
		data-testid="due-dates-settle-conflict"
	>
		<p>{settleNotice}</p>
		{#if settleOutcome === 'conflict-blocked' && !settleRereading}
			<Button
				variant="outline"
				onclick={rereadFromBlocked}
				data-testid="due-dates-settle-conflict-reread"
			>
				{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
			</Button>
		{/if}
	</div>
{/if}

{#if markTarget}
	<!-- Story 25-4-b1 (#416) — la ligne porte le reste dû : le panneau est
	     pré-rempli, et sa garde client de trop-perçu redevient active. Hors de la chaîne
	     « chargement / erreur / liste » : une relecture ne le démonte pas. -->
	<SettleInvoicePanel
		subject={[markTarget.invoiceNumber, markTarget.contactName].filter(Boolean).join(' · ')}
		onclose={cancelSettlePanel}
		invoiceDate={markTarget.date}
		settlementAllowedFrom={markTarget.settlementAllowedFrom ?? null}
		amountDue={markTarget.amountDue}
		accounts={settleAccounts}
		bankAccounts={settleBankAccounts}
		listsError={settleListsError}
		onRetryLists={loadSettleLists}
		submitting={markSubmitting}
		errorMsg={markError}
		onConfirm={handleSettleConfirm}
	/>
{/if}

<!-- Summary -->
{#if summaryKnown}
<div
	class="mb-4 rounded-md border border-border bg-surface-alt px-4 py-3 text-sm"
	data-testid="due-dates-summary"
>
	<strong>{summary.unpaidCount}</strong>
	{i18nMsg('due-dates-summary-unpaid', 'factures impayées')},
	<strong>CHF {formatExactAmount(summary.unpaidTotal)}</strong>
	{#if summary.overdueCount > 0}
		—
		<span class="text-warning">
			{summary.overdueCount}
			{i18nMsg('due-dates-summary-overdue', 'en retard')}
			(CHF {formatExactAmount(summary.overdueTotal)})
		</span>
	{/if}
</div>
{/if}

<!-- Filtres. Story 116-4a (D2) : panneau de règlement ouvert, ils s'éteignent avec l'avis du contact. -->
<fieldset disabled={markTarget !== null} aria-describedby={settleNoteId} class="min-w-0">
<div class="mb-4 flex flex-wrap items-end gap-3">
	<div role="tablist" class="flex gap-1">
		{#each VALID_PAYMENT_STATUS as ps (ps)}
			<button
				role="tab"
				aria-selected={paymentStatus === ps}
				class="rounded-md border px-3 py-1 text-sm disabled:cursor-not-allowed disabled:opacity-50"
				class:border-primary={paymentStatus === ps}
				class:bg-primary={paymentStatus === ps}
				class:text-primary-foreground={paymentStatus === ps}
				class:border-border={paymentStatus !== ps}
				onclick={() => {
					paymentStatus = ps;
					offset = 0;
				}}
			>
				{i18nMsg(`due-dates-filter-${ps}`, FILTER_FALLBACK_FR[ps])}
			</button>
		{/each}
	</div>
	<div class="min-w-48 max-w-xs flex-1">
		<label class="mb-1 block text-xs text-text-muted" for="dd-search">
			{i18nMsg('due-dates-search-label', 'Recherche')}
		</label>
		<Input id="dd-search" type="search" value={search} oninput={onSearchInput} />
	</div>
	<div class="min-w-56">
		<label class="mb-1 block text-xs text-text-muted" for="dd-contact">
			{i18nMsg('due-dates-contact-label', 'Contact')}
		</label>
		<ContactPicker
			id="dd-contact"
			selected={contactFilter}
			onSelect={(c) => {
				contactFilter = c;
				contactIdSansNom = null;
				offset = 0;
			}}
			placeholder={i18nMsg('due-dates-contact-placeholder', 'Tous les contacts')}
		/>
	</div>
	<div>
		<label class="mb-1 block text-xs text-text-muted" for="dd-due-before">
			{i18nMsg('due-dates-due-before-label', 'Échéance avant')}
		</label>
		<Input
			id="dd-due-before"
			type="date"
			value={dueBeforeFilter}
			oninput={(e: Event) =>
				saisieDeFiltre(e, (date) => {
					dueBeforeFilter = date;
					offset = 0;
				})}
			onblur={(e: Event) => sortieDeFiltre(e, dueBeforeFilter)}
		/>
	</div>
	{#if canExportCsv}
		<Button
			variant="outline"
			size="sm"
			onclick={onExportCsv}
			disabled={exportingCsv}
			data-testid="due-dates-export-csv"
		>
			<Download class="h-4 w-4" aria-hidden="true" />
			{i18nMsg('due-dates-export-button', 'Exporter CSV')}
		</Button>
	{/if}
</div>

{#if contactIdSansNom !== null}
	<!-- Story 119-3 (#2137) : le filtre tient, sans le nom du contact ; l'avis le dit et permet de le retirer. -->
	<div class="mb-4">
		<Notice tone="erreur" data-testid="due-dates-contact-unread">
			{i18nMsg(
				'invoice-filter-contact-unread',
				"Le contact du filtre n'a pas pu être lu. La liste reste limitée à ses factures.",
			)}
			{#snippet action()}
				<Button
					variant="outline"
					size="sm"
					data-testid="due-dates-contact-unread-clear"
					onclick={() => {
						contactIdSansNom = null;
						offset = 0;
						// Le bouton disparaît avec l'avis : le focus revient au champ du filtre.
						document.getElementById('dd-contact')?.focus();
					}}
				>
					{i18nMsg('invoice-filter-contact-clear', 'Voir tous les contacts')}
				</Button>
			{/snippet}
		</Notice>
	</div>
{/if}
</fieldset>
{#if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<!-- 105-4 (#2117, charte TA7) : une erreur de chargement n'est jamais une liste vide. -->
	<Notice tone="erreur" data-testid="due-dates-load-error">
		{loadError}
		{#snippet action()}
			<Button
				variant="outline"
				size="sm"
				data-testid="due-dates-retry"
				onclick={() => void load()}
			>
				{i18nMsg('due-dates-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else if items.length === 0}
	<p class="text-sm text-text-muted">
		{i18nMsg('due-dates-no-results', 'Aucune facture à afficher.')}
	</p>
{:else}
	<!-- Story 116-4a (D2) : éteint aussi, panneau ouvert ; les liens des factures restent. L'avis d'échec de
	     lecture, plus haut, garde son *Réessayer*. -->
	<fieldset disabled={markTarget !== null} aria-describedby={settleNoteId} class="min-w-0">
	<table class="w-full border-collapse text-sm">
		<thead>
			<tr class="border-b border-border text-left">
				<Table.SortHead
					direction={sortOf('Date')}
					onsort={() => toggleSort('Date')}
					data-testid="due-dates-sort-date"
				>
					{i18nMsg('due-dates-column-date', 'Date')}
				</Table.SortHead>
				<Table.SortHead
					direction={sortOf('DueDate')}
					onsort={() => toggleSort('DueDate')}
					data-testid="due-dates-sort-due-date"
				>
					{i18nMsg('due-dates-column-due-date', 'Échéance')}
				</Table.SortHead>
				<th class="py-2 pr-2">N°</th>
				<Table.SortHead
					direction={sortOf('ContactName')}
					onsort={() => toggleSort('ContactName')}
					data-testid="due-dates-sort-contact"
				>
					{i18nMsg('due-dates-column-contact', 'Client')}
				</Table.SortHead>
				<!-- Story 90-1 (#1874) : la colonne montre le TTC, elle trie sur lui. -->
				<Table.SortHead
					direction={sortOf('TotalTtc')}
					onsort={() => toggleSort('TotalTtc')}
					align="right"
					data-testid="due-dates-sort-total"
				>
					{i18nMsg('due-dates-column-total', 'Total TTC')}
				</Table.SortHead>
				<th class="py-2 pr-2 text-right">
					{i18nMsg('due-dates-column-amount-due', 'Reste dû')}
				</th>
				<th class="py-2 pr-2">
					{i18nMsg('due-dates-column-payment-status', 'Statut')}
				</th>
				<th class="py-2 pr-2">
					{i18nMsg('due-dates-column-paid-at', 'Payée le')}
				</th>
				{#if canWrite}
					<th class="py-2 pr-2 text-right">{i18nMsg('common-actions', 'Actions')}</th>
				{/if}
			</tr>
		</thead>
		<tbody>
			{#each items as inv (inv.id)}
				<tr class="border-b border-border" class:row-overdue={inv.isOverdue}>
					<!-- Story v0171 (#879) : dates en forme suisse. -->
					<td class="py-2 pr-2" data-testid="due-dates-date">{formatSwissDate(inv.date)}</td>
					<td class="py-2 pr-2" data-testid="due-dates-due">
						{inv.dueDate ? formatSwissDate(inv.dueDate) : '—'}
					</td>
					<td class="py-2 pr-2">
						<a class="underline" href={`/invoices/${inv.id}`}>{inv.invoiceNumber ?? '—'}</a>
					</td>
					<td class="py-2 pr-2">{inv.contactName}</td>
					<!-- #246 : TTC émis. ⚠️ Ce n'est plus le montant dû depuis la 24-2 :
					     la colonne suivante le porte (Story 25-4-b1), affichée comme les
					     totaux du résumé — au centime, ou aux quatre décimales sur une
					     fraction de centime (Story 25-4-d2b). -->
					<td class="py-2 pr-2 text-right font-mono">{formatInvoiceTotal(inv.totalTtc)}</td>
					<td class="py-2 pr-2 text-right font-mono" data-testid="due-dates-amount-due">
						<!-- Story 25-4-d2b (revue P1) : un reste de 0.0040 ne se lit pas « 0.00 ». -->
						{formatExactAmount(inv.amountDue)}
					</td>
					<td class="py-2 pr-2">
						<PaymentStatusBadge status={statusOf(inv)} />
					</td>
					<td class="py-2 pr-2" data-testid="due-dates-paid-at"
						>{inv.paidAt ? formatSwissDate(inv.paidAt.slice(0, 10)) : '—'}</td
					>
					{#if canWrite}
						<td class="py-2 pr-2 text-right">
							{#if !inv.paidAt}
								<Button
									variant="outline"
									size="sm"
									onclick={() => openMark(inv)}
									disabled={settleBlocked || markSubmitting}
									aria-describedby={settleNoteId}
									data-testid={settleTestid(inv)}
								>
									{i18nMsg('invoice-settle-button-short', 'Régler')}
								</Button>
							{/if}
						</td>
					{/if}
				</tr>
			{/each}
		</tbody>
	</table>
	<div class="mt-4 flex items-center justify-between text-sm text-text-muted">
		<span>{total} {i18nMsg('due-dates-result-suffix', 'résultat(s)')}</span>
		<div class="flex gap-2">
			<Button
				variant="outline"
				size="sm"
				disabled={offset === 0}
				onclick={() => (offset = Math.max(0, offset - limit))}
			>
				{i18nMsg('common-previous', 'Précédent')}
			</Button>
			<Button
				variant="outline"
				size="sm"
				disabled={offset + limit >= total}
				onclick={() => (offset = offset + limit)}
			>
				{i18nMsg('common-next', 'Suivant')}
			</Button>
		</div>
	</div>
	</fieldset>
{/if}

<style>
	:global(.row-overdue) {
		background-color: color-mix(in srgb, var(--color-warning, #f59e0b) 10%, transparent);
	}
</style>
