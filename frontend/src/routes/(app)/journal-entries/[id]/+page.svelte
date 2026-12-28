<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Notice } from '$lib/components/ui/notice';
	import { tick, untrack } from 'svelte';
	import { afterNavigate, goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ArrowLeft } from '@lucide/svelte';
	import Big from 'big.js';
	import {
		deleteJournalEntry,
		getJournalEntry,
		reverseJournalEntry,
		reverseJournalEntryAtNextFiscalYearStart
	} from '$lib/features/journal-entries/journal-entries.api';
	import {
		nextYearReversal,
		type FiscalYearsState,
		type NextYearReversal
	} from '$lib/features/journal-entries/next-year-reversal';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import type {
		JournalEntryDetailResponse,
		JournalEntryResponse,
		SettledTransitionDetails
	} from '$lib/features/journal-entries/journal-entries.types';
	// Story 87-7a (AC-8) — l'avis d'une transition TVA dont la facture a bougé depuis.
	import SettledTransitionNotice from '$lib/features/journal-entries/SettledTransitionNotice.svelte';
	// Story 82-2b (AC-1) — « Modifier les attributs » : le prédicat partagé et le dialogue.
	import LineAttributesDialog, {
		type KnownVatStatus
	} from '$lib/features/journal-entries/LineAttributesDialog.svelte';
	import {
		isVatSettlementEntry,
		lineAttributesNeedsVatStatus,
		lineAttributesOffered
	} from '$lib/features/journal-entries/line-attributes-offer';
	import { peutAllerAuxActivites, vatWarningText } from '$lib/features/journal-entries/vat-entry-warnings';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import { registrationOfStatus } from '$lib/features/vat-codes/vat-code-visibility';
	import { getVatStatus } from '$lib/features/vat-settings/vat-settings.api';
	import {
		MODIFICATION_LABEL_IN_MESSAGE,
		modificationBlockerLabel,
		reversalBlockerLabel
	} from '$lib/features/journal-entries/blocker-messages';
	import {
		editPermissionNotice,
		vatReturnFreezeOf,
		vatReturnFreezeRemedy
	} from '$lib/features/journal-entries/edit-permission-messages';
	import JournalEntryForm from '$lib/features/journal-entries/JournalEntryForm.svelte';
	import { listFiscalYears } from '$lib/features/fiscal-years/fiscal-years.api';
	import { fetchCompanyCurrent } from '$lib/features/settings/settings.api';
	import { getInvoiceSettings } from '$lib/features/invoices/invoices.api';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/features/onboarding/onboarding.svelte';
	import { supplierInvoiceShortLabel } from '$lib/features/supplier-invoices/supplier-invoice-label';
	import { toast } from 'svelte-sonner';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	// fx-filtre-comptes : exempté — fiche d'une écriture (libellés) et formulaire
	// d'écriture, qui saisit en devise (37-3b, AC-4).
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	// Story 81-5a (AC-1, AC-10) — les codes TVA de la société (liste sans date).
	import { listVatCodes } from '$lib/features/vat-codes/vat-codes.api';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { codeLabel } from '$lib/features/vat-codes/vat-codes-labels';
	// Story 87-6a2 (AC-5) — les libellés des rôles TVA d'une ligne, une seule définition.
	import { lineRoleLabel } from '$lib/features/vat-mode-transition/vat-mode-transition-labels';
	import { formatSwissAmount } from '$lib/features/journal-entries/balance';
	import { foreignLineLabel } from '$lib/features/journal-entries/fx-display';
	import { canDeleteEntry } from '$lib/features/journal-entries/form-helpers';
	import type { CompanyJson } from '$lib/features/settings/settings.types';
	import { isApiError } from '$lib/shared/utils/api-client';
	import LetteringCodeLink from '$lib/features/open-items/LetteringCodeLink.svelte';
	// Story 56-2 (E3, AC-1) — le compte d'une ligne ouvre son grand livre, l'écriture surlignée.
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import AccountInfo from '$lib/features/reports/AccountInfo.svelte';
	// Story 56-5 (AC-3) — la ligne de `?lineId=` surlignée, comme au Grand livre (56-1).
	import { HIGHLIGHT_CLASSES, afterFirstPaint } from '$lib/shared/navigation/highlight';
	import { parsePositiveSafeInt } from '$lib/shared/navigation/positive-int';
	import DocumentPreview from '$lib/features/imported-supplier-invoices/DocumentPreview.svelte';
	import { fetchSupplierInvoiceSourceDocument } from '$lib/features/imported-supplier-invoices/imported-supplier-invoices.api';
	// Story tva4b-6 (AC-9, AC-11, AC-14) — l'écriture de décompte : sa référence et son adresse, et les
	// justificatifs par l'instance existante du dialogue (une instance sur la fiche, rien de dupliqué).
	import { vatReturnHref, vatReturnRefLabel } from '$lib/features/vat-returns/vat-returns-labels';
	import EntryDocuments from '$lib/features/reports/EntryDocuments.svelte';
	import { entryDocumentsTitle } from '$lib/features/reports/entry-documents';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	// Story 41-5 (#235) — les pièces justificatives, sous le tableau des lignes.
	import EntryPieces from '$lib/features/journal-entries/EntryPieces.svelte';

	let entry = $state<JournalEntryDetailResponse | null>(null);
	/** Story tva4b-6 (AC-11) — le dialogue des justificatifs, monté une fois sur la fiche. */
	let entryDocuments = $state<ReturnType<typeof EntryDocuments>>();
	/**
	 * Story 30-2c (AC21) — aperçu du document de la facture fournisseur. La lecture
	 * suit la facture (une écriture en remplace une autre sans démonter la page) ;
	 * `loadEntry` referme l'aperçu, et `{#key}` recrée le bloc, au changement d'écriture.
	 */
	let showDocumentPreview = $state(false);
	let sourceInvoiceId = $derived(entry?.sourceDocument?.supplierInvoiceId ?? null);
	let loadEntryDocument = $derived.by(() => {
		const invoiceId = sourceInvoiceId;
		return invoiceId === null ? null : () => fetchSupplierInvoiceSourceDocument(invoiceId);
	});
	/**
	 * Story 24-4a (#380) — contre-passation ; Story 29-1b (#232) — au début de
	 * l'exercice suivant. Le dialogue de confirmation est UN, son geste dit
	 * lequel : `null` fermé.
	 */
	let reverseConfirm = $state<'today' | 'nextYear' | null>(null);
	let reversing = $state(false);
	/**
	 * Story 87-7a (AC-8) — le refus à confirmer (`VAT_TRANSITION_ENTRY_SETTLED`) : la fenêtre reste
	 * ouverte avec l'avis, et le clic suivant confirme. `null` : pas d'avis.
	 */
	let settledTransition = $state<{ message: string; details: SettledTransitionDetails } | null>(null);

	function openReverse(mode: 'today' | 'nextYear' | null) {
		settledTransition = null;
		reverseConfirm = mode;
	}
	/**
	 * Story 29-1b (#232) — la liste des exercices, lue à l'OUVERTURE de la page
	 * (non au clic) pour savoir si le bouton s'offre : `null` en cours, `'error'`
	 * en échec. Le jeton écarte la réponse tardive d'une écriture quittée.
	 * ⚠️ `startEdit` garde sa propre lecture, au clic : la liste a pu changer.
	 */
	let fiscalYears = $state<FiscalYearsState>(null);
	let fiscalYearsToken = 0;
	let nextYear = $derived<NextYearReversal>(
		entry ? nextYearReversal(fiscalYears, entry.fiscalYearId) : { kind: 'loading' }
	);
	/** Story 15-8b (#532) — suppression, dans le cadre de la modification. */
	let showDeleteConfirm = $state(false);
	let deleting = $state(false);
	let accounts = $state<AccountResponse[]>([]);
	let accountsLoadError = $state(false);
	let accountsById = $derived(new Map(accounts.map((a) => [a.id, a])));
	let projectsById = $state<Map<number, ProjectResponse>>(new Map());
	/**
	 * Story 81-5a (AC-1, AC-10) — chargée **une seule fois**, au lot de l'ouverture : sert la
	 * colonne « Code TVA » de la fiche et le formulaire de modification (`[]` sur un échec).
	 */
	let vatCodes = $state<VatCodeResponse[]>([]);
	const vatCodesById = $derived(new Map(vatCodes.map((c) => [c.id, c])));
	let loading = $state(true);
	let errorMsg = $state('');

	let id = $derived(parseInt(page.params.id ?? '', 10));

	/**
	 * Story 56-5 (AC-3) — la ligne à surligner, lue dans l'adresse par l'analyseur partagé (`lineId` invalide :
	 * `null` ; paramètre répété : la première valeur). Elle ne relit pas l'écriture : seul le surlignage suit.
	 * Une ligne absente de l'écriture (autre écriture, ligne réinsérée par une modification) ne surligne rien,
	 * sans avis (C-56-5-1), et l'adresse n'est pas réécrite. La ligne est amenée à l'écran plus bas (V7-1).
	 */
	let lineId = $derived(parsePositiveSafeInt(page.url.searchParams.get('lineId')));
	/** La clé du surlignage affiché, `null` si aucune ligne de l'écriture n'est désignée. */
	let highlightKey = $derived(
		entry !== null && lineId !== null && entry.lines.some((l) => l.id === lineId)
			? `${entry.id}|${lineId}`
			: null
	);
	// Le fond soutenu au premier rendu d'une clé, puis le fond pâle, un cadre peint plus tard (D4, D13).
	let fadedKey = $state<string | null>(null);
	/**
	 * Revue de code P1 de la 56-5 (R1-5) — l'estompage recommence à chaque écriture ouverte : SvelteKit réutilise
	 * l'instance, et une clé déjà estompée (12|5 → 13 → *Retour* sur 12|5) arrivait au fond pâle d'emblée.
	 */
	$effect(() => {
		void id;
		untrack(() => (fadedKey = null));
	});
	$effect(() => {
		const key = highlightKey;
		if (key === null || untrack(() => fadedKey) === key) return;
		return afterFirstPaint(() => (fadedKey = key));
	});

	/**
	 * Story 56-5, suite de la validation (V7-1) — la ligne surlignée d'une longue écriture est amenée au centre
	 * de l'écran, comme au Grand livre. Le centrage attend la **fin de la navigation** (`afterNavigate`, qui
	 * passe après le défilement de SvelteKit en haut de page) **et** l'écriture lue, dans un ordre ou dans
	 * l'autre ; il se fait une fois par navigation. Le *Retour* du navigateur (`popstate`) ne centre pas : il
	 * rend la position de défilement enregistrée. Une ligne absente ne centre rien.
	 */
	let centerPending = $state(false);
	let entryTable = $state<HTMLElement>();
	/**
	 * Story 41-5 (AC11) — `#pieces`, le lien « Joindre une pièce » d'une écriture qu'on vient de saisir : le
	 * bloc des pièces vient à l'écran une fois l'écriture lue, une fois par navigation. SvelteKit ne le trouve
	 * pas de lui-même : à la fin de la navigation, l'écriture n'est pas encore lue.
	 */
	let piecesPending = $state(false);
	afterNavigate((n) => {
		centerPending = n.type !== 'popstate';
		piecesPending = n.type !== 'popstate';
	});
	$effect(() => {
		if (!piecesPending || loading || entry?.id !== id) return;
		const wanted = page.url.hash === '#pieces';
		untrack(() => (piecesPending = false));
		if (!wanted) return;
		void tick().then(() => document.getElementById('pieces')?.scrollIntoView?.({ block: 'start' }));
	});
	$effect(() => {
		// L'écriture de l'adresse, lue : une autre encore affichée ne consomme pas le centrage (S89-5).
		if (!centerPending || loading || entry?.id !== id) return;
		const key = highlightKey;
		untrack(() => (centerPending = false));
		if (key === null) return;
		void tick().then(() =>
			entryTable
				?.querySelector<HTMLElement>('tr[data-testid="entry-line-highlighted"]')
				?.scrollIntoView?.({ block: 'center' })
		);
	});

	/**
	 * ⛔ **`$effect` et non `onMount`.** SvelteKit RÉUTILISE le composant quand on
	 * navigue de `/journal-entries/12` à `/journal-entries/13` : même route, autre
	 * paramètre. `onMount` ne se rejoue pas, et la page affichait l'écriture
	 * PRÉCÉDENTE sous la nouvelle URL.
	 *
	 * ⚠️ Ce défaut est né avec la contre-passation, qui est le premier chemin du
	 * dépôt à naviguer d'une fiche d'écriture vers une autre. Trouvé par le seul
	 * test E2E — ni Vitest ni les tests Rust ne voient une navigation.
	 */
	$effect(() => {
		void loadEntry(id);
	});

	/**
	 * Story 37-3b (AC-2, AC-3) — la société, lue au montage : la borne du verrou
	 * (« Supprimer » d'une réévaluation ; `undefined` tant qu'inconnue, bouton
	 * absent), le réglage multi-devises et les comptes de différence (édition).
	 * #2134 — un échec se dit, avec *Réessayer* ; la dernière lecture lancée gagne, et
	 * l'avis reste jusqu'à une lecture réussie.
	 */
	let pageBooksLockedThrough = $state<string | null | undefined>(undefined);
	let pageCompany = $state<CompanyJson | null>(null);
	let companyLoadError = $state(false);
	let companySeq = 0;
	function loadCompany() {
		const seq = ++companySeq;
		// `Promise.resolve().then` : un appel qui lève ou rend autre chose qu'une
		// promesse finit en échec lisible, jamais en exception de la page.
		void Promise.resolve()
			.then(() => fetchCompanyCurrent())
			.then((c) => {
				if (!c?.company) throw new Error('société illisible');
				if (seq !== companySeq) return;
				pageCompany = c.company;
				pageBooksLockedThrough = c.company.booksLockedThrough;
				companyLoadError = false;
			})
			.catch(() => {
				if (seq !== companySeq) return;
				pageCompany = null;
				pageBooksLockedThrough = undefined;
				companyLoadError = true;
			});
	}
	$effect(() => {
		loadCompany();
	});
	const multiCurrency = $derived(
		pageCompany?.multiCurrencyEnabled ?? accounts.some((a) => (a.currency ?? null) !== null)
	);

	/** Lit la liste des exercices (Story 29-1b), sans retarder la fiche. */
	function loadFiscalYears() {
		const token = ++fiscalYearsToken;
		fiscalYears = null;
		// `Promise.resolve().then` : un appel qui lève ou rend autre chose qu'une
		// promesse finit en échec lisible, jamais en exception de la page.
		Promise.resolve()
			.then(() => listFiscalYears())
			.then(
				(years) => {
					if (token === fiscalYearsToken) fiscalYears = Array.isArray(years) ? years : 'error';
				},
				() => {
					if (token === fiscalYearsToken) fiscalYears = 'error';
				}
			);
	}

	/** Le motif affiché à la place du bouton absent (AC15), `''` s'il n'y en a pas. */
	function nextYearReason(state: NextYearReversal): string {
		switch (state.kind) {
			case 'unavailable':
				return i18nMsg(
					'journal-entries-reverse-next-year-reason-unavailable',
					'La liste des exercices n’a pas pu être lue : rechargez la page pour contre-passer au début de l’exercice suivant.'
				);
			case 'missing':
				return i18nMsg(
					'journal-entries-reverse-next-year-reason-missing',
					'Pour contre-passer au début de l’exercice suivant, créez d’abord l’exercice suivant.'
				);
			case 'closed':
				return i18nMsg(
					'journal-entries-reverse-next-year-reason-closed',
					'L’exercice suivant, « { $name } », est clôturé : la contre-passation ne peut pas y être datée.',
					{ name: state.year.name }
				);
			case 'loading':
			case 'open':
				return '';
		}
	}

	/**
	 * Story 89-8 (D3) — « Réessayer » : ne relit QUE les comptes (jamais l'écriture
	 * ni les projets). N'écrit l'état que sur succès : un échec laisse le champ
	 * en lecture seule avec son motif.
	 */
	async function retryAccounts() {
		try {
			accounts = await fetchAccounts(true);
			accountsLoadError = false;
		} catch {
			// Le motif reste affiché ; l'utilisateur peut réessayer.
		}
	}

	async function loadEntry(id: number) {
		loading = true;
		entry = null;
		errorMsg = '';
		// Revue P1 de la 29-1b (B-1) — une confirmation ouverte ne survit pas à la
		// relecture : naviguer (historique) vers une autre écriture la rouvrirait
		// sur CELLE-LÀ dès sa lecture, et « Confirmer » la contre-passerait.
		reverseConfirm = null;
		showDeleteConfirm = false;
		// Story 30-2c — l'aperçu du document ne survit pas non plus au changement.
		showDocumentPreview = false;
		// Story 82-2b (AC-1, C-82-2-30) — le dialogue des attributs non plus : rouvert sur une
		// autre écriture, il en enverrait les `lineId` et la `version` de la première.
		lineAttributesOpen = false;
		entryVatStatus = null;
		entryVatStatusToken++;
		loadFiscalYears();
		if (!Number.isFinite(id) || id <= 0) {
			errorMsg = i18nMsg('journal-entry-detail-invalid-id', "Identifiant d'écriture invalide");
			loading = false;
			return;
		}
		try {
			// Comptes chargés en parallèle pour résoudre accountId → numéro + nom.
			// `fetchAccounts(true)` inclut les comptes archivés : une écriture
			// historique peut référencer un compte depuis archivé. Idem
			// `listProjects(true)` pour les tags analytiques (Epic 19) : un
			// projet archivé doit rester lisible dans l'historique.
			//
			// Seule l'écriture elle-même est requise : un échec des référentiels
			// (comptes, projets) dégrade l'affichage (`#id` en fallback) sans
			// casser la page — même tolérance que la page liste (allSettled).
			const [entryResult, accountsResult, projectsResult, vatCodesResult] = await Promise.allSettled([
				getJournalEntry(id),
				fetchAccounts(true),
				listProjects(true),
				listVatCodes()
			]);
			if (entryResult.status === 'rejected') {
				const err = entryResult.reason;
				errorMsg = isApiError(err)
					? err.message
					: i18nMsg('journal-entry-detail-load-error', "Erreur de chargement de l'écriture");
				return;
			}
			entry = entryResult.value;
			if (accountsResult.status === 'fulfilled') {
				accounts = accountsResult.value;
				accountsLoadError = false;
			} else {
				accounts = [];
				accountsLoadError = true;
			}
			if (projectsResult.status === 'fulfilled') {
				projectsById = new Map(projectsResult.value.map((p) => [p.id, p]));
			}
			vatCodes = vatCodesResult.status === 'fulfilled' ? vatCodesResult.value : [];
		} finally {
			loading = false;
		}
	}

	function accountLabel(accountId: number): string {
		const a = accountsById.get(accountId);
		return a ? `${a.number} — ${a.name}` : `#${accountId}`;
	}

	function projectLabel(projectId: number): string {
		const p = projectsById.get(projectId);
		return p ? `${p.code} — ${p.name}` : `#${projectId}`;
	}

	// Colonne projet affichée seulement si au moins une ligne est taguée —
	// les écritures non-analytiques gardent leur affichage d'avant.
	let hasProjects = $derived((entry?.lines ?? []).some((l) => l.projectId !== null));
	/** Story 81-5a (AC-10) — colonne « Code TVA » si une ligne porte un code. */
	const hasVatCodes = $derived((entry?.lines ?? []).some((l) => l.vat !== undefined));

	/** Blanchit les montants nuls (convention comptable : débit OU crédit par ligne). */
	function fmtAmount(v: string): string {
		try {
			const b = new Big(v || '0');
			return b.eq(0) ? '' : formatSwissAmount(b);
		} catch {
			return v;
		}
	}

	function sumLines(field: 'debit' | 'credit'): Big {
		if (!entry) return new Big(0);
		return entry.lines.reduce((acc, l) => acc.plus(new Big(l[field] || '0')), new Big(0));
	}

	let totalDebit = $derived(sumLines('debit'));
	let totalCredit = $derived(sumLines('credit'));

	/**
	 * Le motif de contre-passation, suffixé de ce qui le porte quand c'est connu
	 * — « … (6000) ». Traduction : `reversalBlockerLabel` (Story 24-4a), extrait
	 * de cette page par la Story 15-8a pour être partagé avec le motif de
	 * modification.
	 *
	 * ⚠️ Sans ce suffixe, une écriture à dix lignes dont un compte est archivé
	 * affiche « réactivez-le » sans dire lequel.
	 */
	function blockedMessage(entry: JournalEntryDetailResponse): string {
		if (!entry.reversalBlockedBy) return '';
		const motif = reversalBlockerLabel(entry.reversalBlockedBy);
		return entry.reversalBlockedLabel ? `${motif} (${entry.reversalBlockedLabel})` : motif;
	}

	/**
	 * Le motif de modification (Story 15-8a, D8). L'étiquette est suffixée comme
	 * pour la contre-passation, sauf quand le message la porte déjà (nom de
	 * l'exercice postérieur clos, borne du verrou).
	 */
	function modificationMessage(entry: JournalEntryDetailResponse): string {
		const code = entry.modificationBlockedBy;
		if (!code) return '';
		const motif = modificationBlockerLabel(code, entry.modificationBlockedLabel);
		if (!entry.modificationBlockedLabel || MODIFICATION_LABEL_IN_MESSAGE.has(code)) return motif;
		return `${motif} (${entry.modificationBlockedLabel})`;
	}

	/**
	 * ⛔ Rôle **Consultation** (C-15-8-14) : ni « Modifier » ni « Contre-passer »,
	 * sans motif affiché. Le 403 du serveur reste le refus qui fait autorité.
	 */
	let canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	/**
	 * Story 15-1c-ii (AC9, C-15-1c-9) — le code du groupe qui fige l'écriture,
	 * quand c'est le motif : il devient un lien vers le groupe, où se fait le
	 * délettrage. Nulle part ailleurs — un refus `ENTRY_LETTERED` d'un `PUT` ou
	 * d'un `DELETE` reste un toast, puis la fiche se relit et c'est ce motif qui
	 * porte le lien.
	 */
	let letteredBy = $derived(
		entry?.modificationBlockedBy === 'ENTRY_LETTERED' ? entry.modificationBlockedLabel : null
	);

	/**
	 * Le motif de modification n'est affiché que s'il dit autre chose que celui de
	 * la contre-passation — deux fois la même phrase n'apprend rien.
	 */
	let showModificationReason = $derived(
		!!entry &&
			!entry.modifiable &&
			!!entry.modificationBlockedBy &&
			!(entry.reversalBlockedBy === entry.modificationBlockedBy && !entry.reversable)
	);

	// --- « Modifier les attributs » (Story 82-2b, AC-1) -----------------
	/** Le dialogue des attributs ; se monte à l'ouverture, se démonte à la fermeture. */
	let lineAttributesOpen = $state(false);
	let lineAttributesButton = $state<HTMLElement | null>(null);
	let viewTitle = $state<HTMLElement | null>(null);
	/**
	 * Le statut TVA de la date de l'écriture, lu **seulement quand la décision du bouton en
	 * dépend** (`lineAttributesNeedsVatStatus`) : `null` tant qu'il n'est pas arrivé (bouton
	 * absent), puis reçu ou en échec (bouton offert, le serveur juge). Le jeton écarte la
	 * réponse tardive d'une écriture quittée.
	 */
	let entryVatStatus = $state<KnownVatStatus | null>(null);
	let entryVatStatusToken = 0;
	const lineAttributesRole = $derived(authState.currentUser?.role ?? null);
	const needsEntryVatStatus = $derived(
		!!entry &&
			lineAttributesNeedsVatStatus({ entry, role: lineAttributesRole, vatCodes })
	);
	$effect(() => {
		const e = entry;
		if (!e || !needsEntryVatStatus) return;
		untrack(() => {
			if (entryVatStatus !== null) return;
			const token = ++entryVatStatusToken;
			void Promise.resolve()
				.then(() => getVatStatus(e.entryDate))
				.then(
					(status) => {
						if (token === entryVatStatusToken) entryVatStatus = { state: 'ok', status };
					},
					() => {
						if (token === entryVatStatusToken) entryVatStatus = { state: 'error', status: null };
					}
				);
		});
	});
	/** Le bouton des attributs : un seul prédicat, partagé avec la phrase des gels (C-82-2-31). */
	const lineAttributesButtonOffered = $derived(
		!!entry &&
			lineAttributesOffered({
				entry,
				role: lineAttributesRole,
				vatCodes,
				registration: registrationOfStatus(
					entryVatStatus?.state ?? 'pending',
					entryVatStatus?.status ?? null
				)
			})
	);
	/**
	 * Story 88-2 (AC-7, amendé à la revue de code P1) — ce que les gels ajoutent au
	 * motif : la cause du gel le plus strict quand le motif en dit une autre, ce qui
	 * reste permis, et les autres gels ; `null` s'il n'y a rien à ajouter. Le motif
	 * garde la parole et son remède. Story 82-2b (C-82-2-31) : ce qui reste permis
	 * lit le même prédicat que le bouton des attributs.
	 */
	let freezeNotice = $derived(entry ? editPermissionNotice(entry, lineAttributesButtonOffered) : null);
	/** Story 84-4b (AC-15) — le décompte de TVA qui gèle l'écriture (cause principale ou « Aussi »). */
	let vatFreeze = $derived(entry ? vatReturnFreezeOf(entry.editPermission) : null);
	/**
	 * Story tva4b-6 (revue de code P1, M2) — l'écriture de décompte (ou la paire d'une
	 * comptabilisation annulée) ne se corrige ni par la réouverture ni par une écriture
	 * correctrice saisie à la main (elle se défait par l'annulation de la comptabilisation, que
	 * dit le motif) : la phrase du remède du gel de TVA n'y est pas montrée, le lien reste.
	 */
	let vatFreezeRemedyShown = $derived(entry ? !isVatSettlementEntry(entry) : false);

	/** Rend le focus au bouton, ou, s'il n'est plus offert, au titre de la fiche (C-82-2-30). */
	async function focusAfterLineAttributes() {
		await tick();
		(lineAttributesButton ?? viewTitle)?.focus();
	}

	function onLineAttributesCloseAutoFocus(e: Event) {
		e.preventDefault();
		void focusAfterLineAttributes();
	}

	/** Enregistré : la fiche se relit, les avertissements de TVA s'affichent (81-5a). */
	async function onLineAttributesSaved(saved: JournalEntryResponse) {
		lineAttributesOpen = false;
		toast.success(
			i18nMsg('journal-entries-line-attributes-saved', 'Attributs de l’écriture enregistrés')
		);
		// « Ligne n » est le rang dans l'écriture : le dialogue montre toutes les lignes.
		const ranks = saved.lines.map((_, i) => i);
		// Story 86-3 (AC-13, règle VO7) : activité résolue par le magasin de 86-2 ; chemin en
		// texte pour l'Administrateur, « demandez à l'administrateur… » pour les autres rôles.
		for (const w of saved.warnings ?? [])
			toast.warning(
				vatWarningText(
					w,
					ranks,
					(id) => ActivitesDeLaSociete.parId(id),
					peutAllerAuxActivites(authState.currentUser?.role)
				)
			);
		await loadEntry(id);
		await focusAfterLineAttributes();
	}

	/** Version périmée : le dialogue s'est fermé, la fiche se relit. */
	async function onLineAttributesStale() {
		lineAttributesOpen = false;
		await loadEntry(id);
		await focusAfterLineAttributes();
	}

	// --- Mode édition (Story 15-8a, D8) ---------------------------------
	let editing = $state(false);
	/**
	 * Revue de code P1 de la 56-5 (R1-4) — la génération de l'ouverture de la saisie : l'effet ci-dessous
	 * l'avance à chaque changement d'`id` ou de `lineId`, si bien qu'un `startEdit` en vol (quatre lectures)
	 * n'ouvre pas la saisie d'une écriture quittée entre-temps — ni celle de l'autre, avec l'exercice de la première.
	 */
	let editGeneration = 0;
	/**
	 * Story 56-5 (AC-7, D13, R-3) — l'écriture s'ouvre toujours en vue : `editing` revient à faux à chaque
	 * changement d'`id` ou de `lineId` (SvelteKit réutilise le composant ; `loadEntry` ne le remettait pas, si
	 * bien qu'un lien ou un *Retour* depuis la saisie ouvrait l'autre écriture en saisie). Une saisie en cours
	 * est abandonnée, comme aujourd'hui en quittant la page (garde de toute l'application : issue h).
	 */
	$effect(() => {
		void id;
		void lineId;
		untrack(() => {
			editing = false;
			editGeneration++;
		});
	});
	let editLoading = $state(false);
	let editProjects = $state<ProjectResponse[]>([]);
	let editBooksLockedThrough = $state<string | null>(null);
	let editRecoverableAccountId = $state<number | null>(null);
	let editFiscalYear = $state<{ startDate: string; endDate: string } | null>(null);

	/**
	 * Ouvre le formulaire en mode édition, pré-rempli. Ses props se chargent au
	 * clic, comme la page liste les charge pour la création ; un échec dégrade
	 * le confort de saisie (bornes de date, projets), jamais l'enregistrement —
	 * le serveur tranche.
	 */
	async function startEdit() {
		if (!entry) return;
		const generation = editGeneration;
		editLoading = true;
		try {
			const [projectsR, companyR, settingsR, yearsR] = await Promise.allSettled([
				listProjects(),
				fetchCompanyCurrent(),
				getInvoiceSettings(),
				listFiscalYears()
			]);
			editProjects = projectsR.status === 'fulfilled' ? projectsR.value : [];
			editBooksLockedThrough =
				companyR.status === 'fulfilled' ? companyR.value.company.booksLockedThrough : null;
			editRecoverableAccountId =
				settingsR.status === 'fulfilled'
					? (settingsR.value.defaultVatRecoverableAccountId ?? null)
					: null;
			const fy =
				yearsR.status === 'fulfilled'
					? yearsR.value.find((y) => y.id === entry?.fiscalYearId)
					: undefined;
			// R1-4 — l'écriture a changé pendant les lectures : la vue reste (AC-7).
			if (generation !== editGeneration) return;
			editFiscalYear = fy ? { startDate: fy.startDate, endDate: fy.endDate } : null;
			editing = true;
		} finally {
			editLoading = false;
		}
	}

	/** Enregistrée : retour à la fiche, relue (même `id`, même numéro). */
	function onEditSaved() {
		editing = false;
		void loadEntry(id);
	}

	/** Le serveur dit que l'écriture a changé : la fiche se relit, sans modale. */
	function onEditStale() {
		editing = false;
		void loadEntry(id);
	}

	/**
	 * Supprime l'écriture (Story 15-8b, #532), puis ramène à la liste. Un refus
	 * — course perdue (409), exercice clos, période verrouillée — affiche le
	 * message du serveur et relit la fiche : son motif d'écran dit pourquoi.
	 */
	async function confirmDelete() {
		if (!entry || deleting) return;
		deleting = true;
		try {
			await deleteJournalEntry(entry.id);
			toast.success(i18nMsg('journal-entry-deleted', 'Écriture supprimée'));
			showDeleteConfirm = false;
			await goto('/journal-entries');
		} catch (err) {
			toast.error(
				isApiError(err) ? err.message : i18nMsg('error-unexpected', 'Erreur inattendue.')
			);
			showDeleteConfirm = false;
			void loadEntry(id);
		} finally {
			deleting = false;
		}
	}

	async function confirmReverse() {
		const mode = reverseConfirm;
		if (!entry || reversing || !mode) return;
		reversing = true;
		try {
			const created =
				mode === 'nextYear'
					? await reverseJournalEntryAtNextFiscalYearStart(entry.id)
					: await reverseJournalEntry(entry.id, settledTransition !== null);
			toast.success(i18nMsg('journal-entries-reverse-success', 'Écriture contre-passée'));
			reverseConfirm = null;
			await goto(`/journal-entries/${created.id}`);
		} catch (err) {
			if (isApiError(err) && err.code === 'VAT_TRANSITION_ENTRY_SETTLED' && err.details) {
				settledTransition = {
					message: err.message,
					details: err.details as unknown as SettledTransitionDetails
				};
				return;
			}
			// Le serveur porte le message traduit ET le chemin de correction :
			// on l'affiche tel quel plutôt que d'en fabriquer un ici.
			toast.error(
				isApiError(err) ? err.message : i18nMsg('error-unexpected', 'Erreur inattendue.')
			);
			// Story 29-1b — un refus de l'exercice suivant (clôturé entre-temps)
			// change ce que la fiche doit annoncer : elle se relit, et le motif
			// prend la place du bouton. ⚠️ Ces deux refus-ci ne changent rien de
			// ce que la page lit : celui du verrou de période (`PERIOD_LOCKED`) et
			// celui d'un exercice clôturé au-delà du suivant
			// (`LATER_FISCAL_YEAR_CLOSED`, la fiche ne connaît que le premier
			// exercice suivant). Le bouton revient, le refus ne se dit que dans le
			// message (limite écrite au manuel, revue P1 B-2 ; passe ciblée P2,
			// LOW-2).
			// (`loadEntry` ferme aussi la confirmation ; la fermer ici le dit.)
			if (mode === 'nextYear') {
				reverseConfirm = null;
				void loadEntry(id);
			}
		} finally {
			reversing = false;
		}
	}

	/** Le titre de la fiche et de l'onglet (#2231) ; le numéro part en texte, sans séparateur de milliers. */
	const heading = $derived(
		entry
			? i18nMsg('journal-entry-detail-title', 'Écriture n° { $number }', {
					number: String(entry.entryNumber)
				})
			: i18nMsg('journal-entry-detail-title-unknown', 'Écriture')
	);
</script>

<svelte:head>
	<title>{heading} — Kesh</title>
</svelte:head>

<div class="mb-6 flex items-center justify-between">
	<Button variant="ghost" onclick={() => goto('/journal-entries')}>
		<ArrowLeft class="h-4 w-4" aria-hidden="true" />
		{i18nMsg('common-back', 'Retour')}
	</Button>
	<!-- ⛔ Les boutons sont ABSENTS, pas désactivés, quand le geste n'est pas
	     possible : un bouton grisé n'explique rien. Le motif est affiché à leur
	     place, traduit depuis le code rendu par le serveur. « Supprimer » suit le
	     même `modifiable` que « Modifier » : le cadre est le même (Story 15-8b).
	     Rôle Consultation : aucun des trois, sans motif (C-15-8-14). -->
	{#if entry && canWrite && !editing}
		<div class="flex flex-col items-end gap-2">
			<div class="flex gap-2">
				{#if entry.modifiable}
					<Button
						variant="outline"
						data-testid="edit-entry"
						disabled={editLoading}
						onclick={startEdit}
					>
						{i18nMsg('journal-entry-edit', 'Modifier')}
					</Button>
				{/if}
				<!-- Story 82-2b (AC-1) — quand le formulaire ne couvre pas le besoin (période close,
				     pièce, gel des montants : à côté de « Modifier ») et qu'au moins un champ du
				     dialogue serait modifiable. -->
				{#if lineAttributesButtonOffered}
					<Button
						variant="outline"
						data-testid="line-attributes-open"
						bind:ref={lineAttributesButton}
						onclick={() => (lineAttributesOpen = true)}
					>
						{i18nMsg('journal-entries-line-attributes-open', 'Modifier les attributs')}
					</Button>
				{/if}
				<!-- Story 37-3b (AC-3) : « Supprimer » reste offert pour une
				     réévaluation, hors période verrouillée et lettrage. -->
				{#if canDeleteEntry(entry, pageBooksLockedThrough)}
					<Button
						variant="outline"
						data-testid="delete-entry"
						onclick={() => (showDeleteConfirm = true)}
					>
						{i18nMsg('journal-entry-delete', 'Supprimer')}
					</Button>
				{/if}
				{#if entry.reversable}
					<Button
						variant="outline"
						data-testid="reverse-entry"
						onclick={() => openReverse('today')}
					>
						{i18nMsg('journal-entries-reverse-action', 'Contre-passer')}
					</Button>
				{/if}
				<!-- Story 29-1b (#232) — mêmes conditions que « Contre-passer », et un
				     exercice suivant OUVERT dans la liste ; sinon, le motif plus bas. Jamais pour
				     une transition TVA (87-7a) : elle se contre-passe à sa date. -->
				{#if entry.reversable && !entry.vatTransitionDate && nextYear.kind === 'open'}
					<Button
						variant="outline"
						data-testid="reverse-entry-next-year"
						onclick={() => openReverse('nextYear')}
					>
						{i18nMsg(
							'journal-entries-reverse-next-year-action',
							'Contre-passer au début de l’exercice suivant'
						)}
					</Button>
				{/if}
			</div>
			{#if showModificationReason}
				<p class="text-sm text-text-muted" data-testid="modification-blocked-reason">
					{#if letteredBy}
						{modificationBlockerLabel('ENTRY_LETTERED', letteredBy)}
						(<LetteringCodeLink code={letteredBy} />)
					{:else}
						{modificationMessage(entry)}
					{/if}
				</p>
			{/if}
			<!-- Story 88-2 (AC-7) — ce que les gels ajoutent au motif, dans son bloc :
			     jamais pour le rôle Consultation ni pendant l'édition (le formulaire
			     porte ses propres explications). -->
			{#if freezeNotice}
				<div class="text-sm text-text-muted text-right" data-testid="edit-permission-notice">
					{#if freezeNotice.cause}
						<p data-testid="edit-permission-cause">
							{freezeNotice.cause}
							{#if freezeNotice.remaining}{freezeNotice.remaining}{/if}
						</p>
					{/if}
					{#if freezeNotice.others}
						<p data-testid="edit-permission-others">{freezeNotice.others}</p>
					{/if}
				</div>
			{/if}
			<!-- Story 84-4b (AC-15) — le remède d'un gel de TVA : le décompte déposé de la
			     période, et les deux voies (même bloc, mêmes rôles). -->
			{#if vatFreeze}
				<div class="text-sm text-text-muted text-right" data-testid="edit-permission-vat-return">
					{#if vatFreezeRemedyShown}
						<p data-testid="edit-permission-vat-return-remedy">{vatReturnFreezeRemedy()}</p>
					{/if}
					<a
						class="text-primary underline"
						href={vatReturnHref(vatFreeze.vatReturnId)}
						data-testid="edit-permission-vat-return-link"
						>{i18nMsg('journal-entries-freeze-vat-return-link', 'Voir le décompte déposé')}</a
					>
				</div>
			{/if}
			{#if !entry.reversable && entry.reversalBlockedBy}
				<p class="text-sm text-text-muted" data-testid="reverse-blocked-reason">
					{blockedMessage(entry)}
				</p>
			{/if}
			{#if entry.reversable && !entry.vatTransitionDate && nextYearReason(nextYear)}
				<p class="text-sm text-text-muted" data-testid="reverse-entry-next-year-reason">
					{nextYearReason(nextYear)}
				</p>
			{/if}
		</div>
	{/if}
</div>

{#if companyLoadError}
	<div class="mb-4">
		<Notice tone="erreur" data-testid="journal-entry-company-load-error">
			{i18nMsg(
				'journal-entries-company-load-error',
				"Kesh n'a pas pu lire les réglages de la société : il ne peut pas dire si les livres sont verrouillés."
			)}
			{#snippet action()}
				<Button variant="outline" size="sm" data-testid="journal-entry-company-retry" onclick={loadCompany}>
					{i18nMsg('journal-entries-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	</div>
{/if}

{#if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if errorMsg}
	<div class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive">
		{errorMsg}
	</div>
{:else if entry && editing}
	<h1 class="mb-4 text-2xl font-semibold text-text">{heading}</h1>
	<JournalEntryForm
		{accounts}
		{accountsLoadError}
		onRetryAccounts={retryAccounts}
		projects={editProjects}
		booksLockedThrough={editBooksLockedThrough}
		recoverableAccountId={editRecoverableAccountId}
		initialEntry={entry}
		entryFiscalYear={editFiscalYear}
		{multiCurrency}
		companyFx={pageCompany}
		{vatCodes}
		onSuccess={onEditSaved}
		onCancel={() => (editing = false)}
		onStale={onEditStale}
	/>
{:else if entry}
	<!-- Story 82-2b (C-82-2-30) — focalisable : le focus y revient quand « Modifier les
	     attributs » n'est plus offert après la relecture. -->
	<h1 class="mb-4 text-2xl font-semibold text-text" tabindex="-1" bind:this={viewTitle}>
		{heading}
	</h1>

	<!-- Story 15-8b (#532) — la correction doit rester apparente : « Modifiée »
	     dès la première modification, et l'historique au journal d'audit
	     (refusé au rôle Consultation, d'où le lien absent — C-15-8-14). -->
	{#if entry.version > 1 || canWrite}
		<p class="mb-4 flex gap-3 text-sm">
			{#if entry.version > 1}
				<span class="text-text-muted" data-testid="entry-modified">
					{i18nMsg('journal-entry-modified', 'Modifiée')}
				</span>
			{/if}
			{#if canWrite}
				<a
					class="underline"
					data-testid="entry-history-link"
					href="/audit-log?entityType=journal_entry&entityId={entry.id}"
				>
					{i18nMsg('journal-entry-history', 'Historique')}
				</a>
			{/if}
		</p>
	{/if}

	<!-- Renvois croisés : la correction doit se VOIR depuis les deux bouts. -->
	{#if entry.reversesEntryId}
		<p class="mb-4 text-sm" data-testid="reverses-link">
			<a class="underline" href="/journal-entries/{entry.reversesEntryId}">
				{i18nMsg('journal-entries-reverses-link', "Contre-passe l'écriture n° { $number }", {
					number: entry.reversesEntryId
				})}
			</a>
		</p>
	{/if}
	{#if entry.reversedByEntryId}
		<p class="mb-4 text-sm" data-testid="reversed-by-link">
			<a class="underline" href="/journal-entries/{entry.reversedByEntryId}">
				{i18nMsg(
					'journal-entries-reversed-by-link',
					'Contre-passée par l\'écriture n° { $number }',
					{ number: entry.reversedByEntryId }
				)}
			</a>
		</p>
	{/if}

	<!-- Story tva4b-6 (AC-9, AC-11) — l'écriture de décompte d'un décompte de TVA : de quelle période,
	     le lien vers le décompte et ses justificatifs (PDF du portail, pièces du dépôt). Tout rôle :
	     c'est une lecture. Pourquoi elle ne se modifie pas est dit par le motif, plus haut. -->
	{#if entry.vatSettlement}
		<div class="mb-4 flex flex-wrap items-center gap-3 text-sm" data-testid="entry-vat-settlement">
			<span class="font-medium">
				{i18nMsg('journal-entries-vat-settlement-banner', 'Écriture de décompte de la TVA — { $period }', {
					period: vatReturnRefLabel(entry.vatSettlement)
				})}
			</span>
			{#if entry.vatSettlement.vatReturnId !== undefined}
				<a
					class={LINK_CLASS}
					href={vatReturnHref(entry.vatSettlement.vatReturnId)}
					data-testid="entry-vat-settlement-link"
					>{i18nMsg('journal-entries-vat-settlement-link', 'Voir le décompte')}</a
				>
			{/if}
			<Button
				variant="outline"
				size="sm"
				data-testid="entry-documents-open"
				onclick={(e: MouseEvent) => {
					const current = entry;
					if (current)
						entryDocuments?.openFor(
							current.id,
							entryDocumentsTitle(current.entryNumber),
							e.currentTarget as HTMLElement
						);
				}}
			>
				{i18nMsg('journal-entries-vat-settlement-documents', 'Voir les justificatifs')}
			</Button>
		</div>
	{/if}

	<!-- Story 30-2c (AC21, C-30-2-15) : l'achat ou le règlement d'une facture
	     fournisseur qui a un document — lien vers la facture et aperçu. -->
	{#if entry.sourceDocument && loadEntryDocument}
		{#key entry.id}
			<div class="mb-4 space-y-2 text-sm" data-testid="entry-source-document">
				<p class="flex flex-wrap items-center gap-3">
					<a
						class="underline"
						href="/supplier-invoices/{entry.sourceDocument.supplierInvoiceId}"
						data-testid="entry-supplier-invoice-link"
					>
						{i18nMsg('journal-entries-supplier-invoice-link', 'Facture fournisseur { $number }', {
							number: supplierInvoiceShortLabel({
								id: entry.sourceDocument.supplierInvoiceId,
								internalNumber: entry.sourceDocument.internalNumber,
								supplierInvoiceNumber: entry.sourceDocument.supplierInvoiceNumber,
							}),
						})}
					</a>
					<button
						class="rounded border px-3 py-1 text-primary"
						data-testid="entry-source-document-view"
						aria-expanded={showDocumentPreview}
						onclick={() => (showDocumentPreview = !showDocumentPreview)}
					>
						{showDocumentPreview
							? i18nMsg('journal-entries-document-preview-close', 'Fermer l’aperçu')
							: i18nMsg('journal-entries-document-view', 'Voir le document')}
					</button>
				</p>
				{#if showDocumentPreview}
					<DocumentPreview
						load={loadEntryDocument}
						fileName={entry.sourceDocument.originalFilename}
					/>
				{/if}
			</div>
		{/key}
	{/if}

	<dl class="mb-6 grid grid-cols-1 gap-x-8 gap-y-2 text-sm sm:grid-cols-2">
		<div class="flex justify-between border-b border-border py-1">
			<dt class="text-text-muted">{i18nMsg('journal-entries-col-date', 'Date')}</dt>
			<!-- v0172-correctifs (#880) : date en forme suisse. -->
			<dd class="font-medium">{formatSwissDate(entry.entryDate)}</dd>
		</div>
		<div class="flex justify-between border-b border-border py-1">
			<dt class="text-text-muted">{i18nMsg('journal-entries-col-journal', 'Journal')}</dt>
			<dd class="font-medium">{entry.journal}</dd>
		</div>
		<div class="flex justify-between border-b border-border py-1 sm:col-span-2">
			<dt class="text-text-muted">{i18nMsg('journal-entries-col-description', 'Libellé')}</dt>
			<dd class="font-medium">{entry.description}</dd>
		</div>
	</dl>

	<table class="w-full border-collapse text-sm" bind:this={entryTable}>
		<thead>
			<tr class="border-b border-border text-left">
				<th class="py-2 pr-2">{i18nMsg('journal-entry-form-col-account', 'Compte')}</th>
				{#if hasProjects}
					<th class="py-2 pr-2">{i18nMsg('journal-entry-form-col-project', 'Compte analytique')}</th>
				{/if}
				<th class="py-2 pr-2 w-36 text-right">{i18nMsg('journal-entry-form-col-debit', 'Débit')}</th>
				<th class="py-2 pr-2 w-36 text-right">{i18nMsg('journal-entry-form-col-credit', 'Crédit')}</th>
				{#if hasVatCodes}
					<!-- Story 81-5a (AC-10) — après le crédit, avant « Lettrage », qui reste la dernière. -->
					<th class="py-2 pr-2">{i18nMsg('journal-entries-vat-col-code', 'Code TVA')}</th>
				{/if}
				<!-- Story 15-1c-ii (AC9) — la dernière colonne : le code d'une ligne
				     lettrée, en lien vers son groupe ; rien pour une ligne ouverte. -->
				<th class="py-2 pl-2">{i18nMsg('journal-entries-column-lettering', 'Lettrage')}</th>
			</tr>
		</thead>
		<tbody>
			{#each entry.lines as line (line.id)}
				{@const hl = highlightKey !== null && line.id === lineId}
				<!-- Story 56-5 (AC-3) — la ligne de `?lineId=` : `aria-current`, fond qui s'estompe, bordure gauche. -->
				<tr
					class="border-b border-border {hl
						? fadedKey === highlightKey
							? HIGHLIGHT_CLASSES.row
							: HIGHLIGHT_CLASSES.rowInitial
						: ''}"
					aria-current={hl ? 'true' : undefined}
					data-testid={hl ? 'entry-line-highlighted' : undefined}
				>
					<td class="py-2 pr-2 {hl ? HIGHLIGHT_CLASSES.firstCell : ''}">
						<!-- Story 56-2 (E3, AC-1) — le libellé d'aujourd'hui, en lien vers le grand livre du compte sur
						     l'exercice de l'écriture, la ligne surlignée ; un libellé `#id` reste un lien (D3). -->
						<AccountLink
							accountId={line.accountId}
							label={accountLabel(line.accountId)}
							entryId={entry.id}
							at={{ fiscalYearId: entry.fiscalYearId }}
							testId="journal-entry-line-account-{line.id}"
						/>{' '}<!-- Story 74-4b (D3) — la bulle « i », date de l'écriture, même onglet (page en lecture). --><AccountInfo
							accountId={line.accountId}
							number={accountsById.get(line.accountId)?.number}
							name={accountsById.get(line.accountId)?.name}
							date={entry.entryDate}
							testId="journal-entry-line-account-info-{line.id}"
						/>
						<!-- Story 37-3b (AC-3) : montant en devise, cours, provenance. -->
						{#if line.foreign}
							<span class="block text-xs text-muted-foreground" data-testid="entry-line-fx-{line.id}">
								{foreignLineLabel(line.foreign)}
							</span>
						{/if}
					</td>
					{#if hasProjects}
						<td class="py-2 pr-2">
							{line.projectId !== null ? projectLabel(line.projectId) : ''}
						</td>
					{/if}
					<td class="py-2 pr-2 text-right font-mono">{fmtAmount(line.debit)}</td>
					<td class="py-2 pr-2 text-right font-mono">{fmtAmount(line.credit)}</td>
					{#if hasVatCodes}
						<td class="py-2 pr-2" data-testid="entry-line-vat-{line.id}">
							{#if line.vat}
								{@const code = vatCodesById.get(line.vat.codeId)}
								<span title={code ? codeLabel(code) : undefined}>{code ? code.code : `#${line.vat.codeId}`}</span>
								<!-- Story 87-6a2 (AC-5) — le rôle de toute ligne codée (base comprise), par
								     `lineRoleLabel` : « TVA », « TVA différée », « Base », « Base différée ». -->
								<span class="text-text-muted" data-testid="entry-line-vat-role-{line.id}">
									· {lineRoleLabel(line.vat.role)}
								</span>
								{#if line.vat.baseAmount !== undefined}
									<span class="block text-xs text-text-muted">
										{i18nMsg('journal-entries-vat-entry-base', 'Base déclarée { $amount }', {
											amount: fmtAmount(line.vat.baseAmount)
										})}
									</span>
								{/if}
							{/if}
						</td>
					{/if}
					<td class="py-2 pl-2" data-testid="entry-line-lettering-{line.id}">
						{#if line.letteringCode}<LetteringCodeLink code={line.letteringCode} />{/if}
					</td>
				</tr>
			{/each}
		</tbody>
		<tfoot>
			<tr class="font-semibold">
				<td class="py-3 text-right" colspan={hasProjects ? 2 : 1}>
					{i18nMsg('journal-entry-detail-total-row', 'Total')}
				</td>
				<td class="py-3 pr-2 text-right font-mono">{formatSwissAmount(totalDebit)}</td>
				<td class="py-3 pr-2 text-right font-mono">{formatSwissAmount(totalCredit)}</td>
				{#if hasVatCodes}<td class="py-3"></td>{/if}
				<td class="py-3"></td>
			</tr>
		</tfoot>
	</table>

	<!-- Story 41-5 (#235) — remonté à chaque écriture : un envoi en cours n'en suit jamais une autre. -->
	{#key entry.id}
		<EntryPieces
			entryId={entry.id}
			editPermission={entry.editPermission}
			{canWrite}
			onStale={() => void loadEntry(id)}
		/>
	{/key}
{/if}

<!-- Story 82-2b (AC-1, C-82-2-30) — hors du bloc des boutons : la relecture le démonte. -->
{#if lineAttributesOpen && entry}
	<LineAttributesDialog
		{entry}
		{accounts}
		{accountsLoadError}
		{vatCodes}
		role={lineAttributesRole}
		status={entryVatStatus}
		onSaved={onLineAttributesSaved}
		onStale={onLineAttributesStale}
		onCancel={() => (lineAttributesOpen = false)}
		onCloseAutoFocus={onLineAttributesCloseAutoFocus}
	/>
{/if}

<!-- Confirmation de contre-passation — Story 24-4a (#380) ; au début de
     l'exercice suivant — Story 29-1b (#232), qui nomme la date et l'exercice.
     #1848 — la fenêtre commune : elle garde le focus et se ferme par Échap. Pendant
     l'envoi, rien ne la ferme : la garde vit sur `Dialog.Content`, car `Dialog` relie
     `open` en interne et se fermerait quoi que la page décide (cf. `WriteOffDialog`). -->
{#if entry && (reverseConfirm === 'today' || (reverseConfirm === 'nextYear' && nextYear.kind === 'open'))}
	<Dialog.Root open={true} onOpenChange={(o) => !o && openReverse(null)}>
		<Dialog.Content
			class="max-h-[90vh] overflow-y-auto sm:max-w-md"
			escapeKeydownBehavior={reversing ? 'ignore' : 'close'}
			interactOutsideBehavior={reversing ? 'ignore' : 'close'}
			showCloseButton={!reversing}
		>
			{#if nextYear.kind === 'open' && reverseConfirm === 'nextYear'}
				<Dialog.Header>
					<Dialog.Title id="reverse-confirm-title">
						{i18nMsg(
							'journal-entries-reverse-next-year-dialog-title',
							'Contre-passer au début de l’exercice suivant ?'
						)}
					</Dialog.Title>
					<Dialog.Description
						id="reverse-confirm-desc"
						class="text-foreground"
						data-testid="reverse-entry-next-year-dialog-body"
					>
						{i18nMsg(
							'journal-entries-reverse-next-year-dialog-body',
							'La contre-passation de l’écriture n° { $number } « { $description } » sera datée du { $date }, dans « { $name } ».',
							{
								number: String(entry.entryNumber),
								description: entry.description,
								date: formatSwissDate(nextYear.year.startDate),
								name: nextYear.year.name
							}
						)}
					</Dialog.Description>
				</Dialog.Header>
				<p class="text-sm text-text-muted">
					{i18nMsg(
						'journal-entries-reverse-next-year-help',
						'Pour les transitoires de fin d’exercice : l’écriture inverse annule la régularisation au premier jour de l’exercice suivant. L’écriture d’origine reste intacte ; ni elle ni sa contre-passation ne pourront plus être modifiées ni supprimées — une erreur se corrigera par une écriture complémentaire.'
					)}
				</p>
			{:else}
				<Dialog.Header>
					<Dialog.Title id="reverse-confirm-title">
						{i18nMsg('journal-entries-reverse-dialog-title', 'Contre-passer cette écriture ?')}
					</Dialog.Title>
					<Dialog.Description id="reverse-confirm-desc">
						{#if entry.vatTransitionDate}
							<!-- Story 87-7a (AC-2) — une transition TVA se contre-passe à sa date. -->
							{i18nMsg(
								'journal-entries-reverse-dialog-body-transition',
								"Kesh créera une écriture inverse au { $date }, date de l'écriture, et contre-passera avec elle, s’il y en a, chacune à sa date, les autres écritures de cette transition pour la même facture. L'écriture d'origine reste intacte dans ses montants, ses comptes, sa date et son libellé : c'est la correction qui doit se voir, pas disparaître.",
								{ date: formatSwissDate(entry.vatTransitionDate) }
							)}
						{:else}
							{i18nMsg(
								'journal-entries-reverse-dialog-body',
								"Kesh créera une écriture inverse à la date du jour. L'écriture d'origine reste intacte dans ses montants, ses comptes, sa date et son libellé — seules ses lignes reçoivent, le cas échéant, la marque de lettrage qui les apparie à l'écriture inverse : c'est la correction qui doit se voir, pas disparaître."
							)}
						{/if}
					</Dialog.Description>
				</Dialog.Header>
			{/if}
			{#if settledTransition}
				<SettledTransitionNotice {...settledTransition} />
			{/if}
			<Dialog.Footer>
				<Button
					type="button"
					variant="outline"
					onclick={() => openReverse(null)}
					disabled={reversing}
				>
					{i18nMsg('journal-entries-reverse-cancel', 'Annuler')}
				</Button>
				<Button
					type="button"
					data-testid={reverseConfirm === 'nextYear'
						? 'reverse-entry-next-year-confirm'
						: 'reverse-entry-confirm'}
					onclick={confirmReverse}
					disabled={reversing}
				>
					{settledTransition
						? i18nMsg('journal-entries-reverse-anyway', 'Contre-passer quand même')
						: i18nMsg('journal-entries-reverse-confirm', 'Contre-passer')}
				</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>
{/if}

<!-- Confirmation de suppression — Story 15-8b (#532) ; fenêtre commune, #1848. -->
{#if showDeleteConfirm && entry}
	<Dialog.Root open={true} onOpenChange={(o) => !o && (showDeleteConfirm = false)}>
		<Dialog.Content
			class="max-h-[90vh] overflow-y-auto sm:max-w-md"
			escapeKeydownBehavior={deleting ? 'ignore' : 'close'}
			interactOutsideBehavior={deleting ? 'ignore' : 'close'}
			showCloseButton={!deleting}
		>
			<Dialog.Header>
				<Dialog.Title id="delete-confirm-title">
					{i18nMsg('journal-entry-delete-confirm-title', "Supprimer l'écriture n° { $number } ?", {
						number: entry.entryNumber
					})}
				</Dialog.Title>
				<Dialog.Description id="delete-confirm-desc" class="space-y-2">
					<p>
						{i18nMsg(
							'journal-entry-delete-confirm-message',
							"Son numéro ne sera pas réattribué : un trou restera dans la numérotation. La suppression sera inscrite au journal d'audit, avec le contenu complet de l'écriture."
						)}
					</p>
					<!-- Story 41-5 (AC12) — au conditionnel : la fiche ne compte pas les pièces jointes. -->
					<p data-testid="delete-entry-pieces">
						{i18nMsg(
							'journal-entries-pieces-delete-entry',
							'Si des pièces y sont jointes, elles ne sont pas effacées : vous les retrouverez dans « Pièces à rattacher ».'
						)}
					</p>
				</Dialog.Description>
			</Dialog.Header>
			<Dialog.Footer>
				<Button
					type="button"
					variant="outline"
					data-testid="delete-entry-cancel"
					onclick={() => (showDeleteConfirm = false)}
					disabled={deleting}
				>
					{i18nMsg('journal-entry-delete-confirm-cancel', 'Annuler')}
				</Button>
				<Button
					type="button"
					variant="destructive"
					data-testid="delete-entry-confirm"
					onclick={confirmDelete}
					disabled={deleting}
				>
					{i18nMsg('journal-entry-delete-confirm-delete', 'Supprimer')}
				</Button>
			</Dialog.Footer>
		</Dialog.Content>
	</Dialog.Root>
{/if}

<!-- Story tva4b-6 (AC-11, C-6-5) — le dialogue des justificatifs, une instance sur la fiche (celle du
     Journal et du Grand livre), ouverte par le bouton « Voir les justificatifs » de l'écriture de décompte. -->
<EntryDocuments bind:this={entryDocuments} />
