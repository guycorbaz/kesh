<script lang="ts">
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Notice } from '$lib/components/ui/notice';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { notifyError, notifySuccess, notifyWarning } from '$lib/shared/utils/notify';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissRate } from '$lib/shared/utils/amount-format';
	import { PagePanel } from '$lib/components/ui/page-panel';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import VatCodeLabel from '$lib/features/vat-codes/VatCodeLabel.svelte';
	import { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';
	import { codesDeVente, JURIDICTION_SUISSE } from '$lib/features/vat-codes/vat-code-select';
	import { showVatCodeField } from '$lib/features/vat-codes/vat-code-visibility';
	import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
	import type { VatSettingsResponse } from '$lib/features/vat-settings/vat-settings.types';
	import {
		lectureDesCodes,
		registrationOf,
		vatDefaultShown,
		type Lecture
	} from '$lib/features/accounts/vat-default';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { texteDAvertissement } from '$lib/features/invoices/invoice-warnings';
	import { typeDePrixAEnvoyer, unSeulTypeServi, type TypeDePrix } from '$lib/features/products/price-type';
	import { getInvoiceSettings } from '$lib/features/invoices/invoices.api';
	import { tauxDuCodeDeLArticle, vatCodeIdAEnvoyer } from '$lib/features/products/product-vat-code';
	import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { Plus, Pencil, Archive, Search } from '@lucide/svelte';
	import { onMount, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';

	import {
		archiveProduct,
		createProduct,
		listProducts,
		updateProduct
	} from '$lib/features/products/products.api';
	import type {
		ProductResponse,
		ProductSortBy,
		ListProductsQuery,
		SortDirection
	} from '$lib/features/products/products.types';
	import {
		classifyPriceInput,
		formatPrice,
		normalizePriceInput
	} from '$lib/features/products/product-helpers';
	import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
	import Big from 'big.js';

	import { getVatRates } from '$lib/features/vat-rates';
	import { distinctVatRates } from '$lib/features/vat-rates/vat-rates.distinct';

	type VatOption = { value: string; labelKey: string; fallback: string };

	// #2110 : les mutations de la page (création, modification, archivage) sont Comptable+ ;
	// le masquage ne protège rien, le 403 du serveur fait foi.
	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	// Story 7.2 (KF-003) : taux TVA chargés dynamiquement depuis le backend.
	// Le `label` retourné par l'API est déjà la clé i18n (`product-vat-normal`,
	// etc.). Le fallback est dérivé par convention si la clé i18n n'est pas
	// résolue. Pendant le chargement initial, `vatOptions` est vide → le
	// `<select>` est `disabled` pour empêcher toute soumission prématurée.
	let vatOptions = $state<VatOption[]>([]);
	// Pass 2 LOW : distingue chargement en cours (`'loading'`) vs échec
	// réseau (`'error'`) vs succès (`'ready'`) pour offrir un feedback
	// précis dans le formulaire — sinon l'utilisateur voit une infinie
	// « chargement… » même quand le fetch a échoué.
	let vatLoadState = $state<'loading' | 'ready' | 'error'>('loading');

	$effect(() => {
		// Pass 1 remediation #10 : flag `cancelled` pour éviter d'écrire dans
		// `vatOptions` si le composant se démonte pendant le fetch.
		let cancelled = false;
		(async () => {
			try {
				const rates = await getVatRates();
				if (!cancelled) {
					// Revue 64-1 (R1-1, L2-1) : une valeur n'est proposée qu'une fois (clé du
					// `{#each}` unique) ; le taux libellé donne le libellé, quel que soit l'ordre.
					// Story 85-4b (AC-18) : le gabarit porte le taux (`{ $rate } % — <nom>`), écrit
					// par `formatSwissRate` à l'appel ; le repli (taux créé par l'utilisateur, sans
					// clé au catalogue) suit le gabarit français.
					vatOptions = distinctVatRates(rates).map((r) => ({
						value: r.rate,
						labelKey: r.label,
						fallback: `{ $rate } % — ${r.label.replace('product-vat-', '')}`,
					}));
					vatLoadState = 'ready';
				}
			} catch {
				if (!cancelled) {
					vatLoadState = 'error';
				}
			}
		})();
		return () => {
			cancelled = true;
		};
	});

	// --- State ---
	let products = $state<ProductResponse[]>([]);
	let total = $state(0);
	// 105-2 : vrai dès l'ouverture, pour que l'écran ne dise jamais « Aucun produit » avant la première lecture.
	let loading = $state(true);
	let loadError = $state('');

	// Filters + pagination (sync with URL)
	let search = $state('');
	let includeArchived = $state(false);
	let sortBy = $state<ProductSortBy>('Name');
	let sortDirection = $state<SortDirection>('Asc');
	let limit = $state(20);
	let offset = $state(0);

	// Debounce for search
	let searchDebounceHandle: ReturnType<typeof setTimeout> | null = null;
	let effectiveSearch = $state('');

	// --- Create/Edit dialog state ---
	let formOpen = $state(false);
	let editing = $state<ProductResponse | null>(null);
	let formName = $state('');
	let formDescription = $state('');
	let formPrice = $state('');
	let formVatRate = $state('8.10');
	let formRevenueAccountId = $state<number | null>(null);
	/** Story 85-4b (AC-12) — le code TVA du formulaire, `null` sans code. */
	let formVatCodeId = $state<number | null>(null);

	// Story 85-4b (AC-3, AC-12) — le champ *Code TVA* de l'article : le patron de l'écran des
	// comptes (81-5b) — codes par le chargeur daté au jour de Zurich (`chargerParDefaut`),
	// inscription de toute période (`getVatSettings`), prédicat partagé `showVatCodeField`
	// (`vatDefaultShown`). Les codes offerts sont ceux d'une vente (`codesDeVente`, AC-1).
	const vatCodesLoader = new CodesALaDate();
	let vatCodesLoad = $derived(lectureDesCodes(vatCodesLoader));
	let vatSettingsLoad = $state<Lecture<VatSettingsResponse>>({ etat: 'pending' });
	let codesDeLaVente = $derived(vatCodesLoad.etat === 'loaded' ? codesDeVente(vatCodesLoad.value) : []);
	/** Le champ du code est rendu (liste chargée, société inscrite ou code déjà porté). */
	let vatCodeShown = $derived(vatDefaultShown(vatCodesLoad, vatSettingsLoad, editing?.vatCodeId ?? null));
	/** La colonne *Code TVA* de la liste : même prédicat, un article de la page portant un code. */
	let vatCodeColumnShown = $derived(
		vatCodesLoad.etat === 'loaded' &&
			showVatCodeField({
				carriesCode: products.some((p) => p.vatCodeId !== null),
				hasActiveCode: vatCodesLoad.value.some((c) => c.active),
				registration: registrationOf(vatSettingsLoad)
			})
	);
	/** Le taux que le code posé impose (lecture), ou le champ libre. */
	let tauxDuCode = $derived(
		tauxDuCodeDeLArticle(vatCodeShown ? formVatCodeId : (editing?.vatCodeId ?? null), codesDeLaVente)
	);
	/** Le champ *Taux* est en lecture : son taux vient du code (AC-12). */
	let tauxEnLecture = $derived(tauxDuCode.etat === 'du-code' || tauxDuCode.etat === 'inconnu');

	async function loadVatSettings() {
		try {
			vatSettingsLoad = { etat: 'loaded', value: await getVatSettings() };
		} catch {
			vatSettingsLoad = { etat: 'failed' };
		}
	}

	/**
	 * Le type de prix des articles neufs, lu aux réglages de facturation (AC-12 ; revue P1, L5) :
	 * un article créé le reçoit (`typeDePrixAEnvoyer` le ramène au premier type servi s'il ne
	 * l'est pas). Lecture en échec : `null`, le premier type servi part.
	 */
	let typeDePrixParDefaut = $state<TypeDePrix | null>(null);
	async function loadPriceTypeDefault() {
		try {
			typeDePrixParDefaut = (await getInvoiceSettings()).defaultProductPriceType ?? null;
		} catch {
			typeDePrixParDefaut = null;
		}
	}

	let accounts = $state<AccountResponse[]>([]);
	let accountsLoadError = $state(false);
	// Story 89-8 (D1-bis) : vrai au PREMIER chargement réussi seulement. Tant qu'il est
	// faux (attente ou échec), l'article ne s'enregistre pas : un compte de produit
	// invisible partirait avec la fiche (#1938).
	let accountsLoaded = $state(false);
	let formSubmitting = $state(false);
	let formError = $state('');
	// Revue P1 (L-1) : en création ouverte avant la fin du chargement, le taux du formulaire
	// est provisoire ; il est repointé sur le premier taux de la liste à son arrivée.
	let tauxProvisoire = $state(false);
	// Évite d'afficher une erreur « champ vide » avant toute interaction utilisateur.
	let formTouched = $state(false);

	// --- Archive dialog state ---
	let archiveOpen = $state(false);
	let archiveTarget = $state<ProductResponse | null>(null);
	let archiveSubmitting = $state(false);

	// --- Conflict modal ---
	let conflictOpen = $state(false);

	// Garde : empêche le `$effect` de déclencher un premier `loadProducts()`
	// avec les valeurs par défaut avant que `onMount` n'ait lu l'URL.
	let mounted = $state(false);

	// Compteur de séquence : garantit que seule la réponse la plus récente
	// de `listProducts` peut écrire dans `products` — évite les écrasements
	// par des réponses hors-ordre lors de changements rapides de filtres.
	let loadSeq = 0;

	// --- URL state sync (pattern Story 4.1 post-P1 : onMount pour lecture initiale) ---
	const VALID_SORT_BY: ProductSortBy[] = ['Name', 'UnitPrice', 'VatRate', 'CreatedAt'];
	const VALID_SORT_DIR: SortDirection[] = ['Asc', 'Desc'];

	// Story 16-2b (#144) — `fetchAccounts(true)` : les comptes ARCHIVÉS sont
	// inclus délibérément. Sans le flag, un article dont le compte a été archivé
	// depuis verrait son champ PARAÎTRE VIDE au lieu d'afficher son libellé —
	// et D-B2 garantit qu'aucun marqueur ne viendrait le nuancer sur cette fiche.
	async function loadAccounts() {
		try {
			accounts = await fetchAccounts(true);
			accountsLoadError = false;
			accountsLoaded = true;
		} catch {
			// Story 89-8 (#1938) : un échec bascule le champ en lecture seule (plus aucune
			// saisie ne devient un identifiant), avec son motif et « Réessayer ». Un
			// échec tardif d'un nouvel essai ne rebloque pas un champ déjà rouvert, et
			// le toast ne part qu'au premier échec.
			if (!accountsLoaded) {
				const premierEchec = !accountsLoadError;
				accountsLoadError = true;
				if (premierEchec) {
					notifyError(
						i18nMsg(
							'product-form-revenue-account-load-error',
							"Impossible de charger le plan comptable : le compte de produit ne peut pas être choisi et l'enregistrement est suspendu jusqu'à son chargement."
						)
					);
				}
			}
		}
	}

	onMount(() => {
		void loadAccounts();
		void loadVatSettings();
		void loadPriceTypeDefault();
		vatCodesLoader.chargerParDefaut();
		const params = page.url.searchParams;
		search = params.get('search') ?? '';
		effectiveSearch = search;
		includeArchived = params.get('includeArchived') === 'true';
		// Whitelist les valeurs d'URL : une URL partagée avec des paramètres invalides
		// doit dégrader gracieusement plutôt que d'envoyer des strings arbitraires au backend.
		const rawSortBy = params.get('sortBy') ?? 'Name';
		sortBy = (VALID_SORT_BY as string[]).includes(rawSortBy)
			? (rawSortBy as ProductSortBy)
			: 'Name';
		const rawSortDir = params.get('sortDirection') ?? 'Asc';
		sortDirection = (VALID_SORT_DIR as string[]).includes(rawSortDir)
			? (rawSortDir as SortDirection)
			: 'Asc';
		// Cap à 100 (= MAX_LIST_LIMIT backend) pour éviter un état bloqué 400 sur URL partagée.
		limit = Math.min(100, Math.max(1, parseInt(params.get('limit') ?? '20', 10) || 20));
		offset = Math.max(0, parseInt(params.get('offset') ?? '0', 10) || 0);
		mounted = true;

		return () => {
			if (searchDebounceHandle) clearTimeout(searchDebounceHandle);
		};
	});

	function syncUrl() {
		const params = new URLSearchParams();
		if (effectiveSearch) params.set('search', effectiveSearch);
		if (includeArchived) params.set('includeArchived', 'true');
		if (sortBy !== 'Name') params.set('sortBy', sortBy);
		if (sortDirection !== 'Asc') params.set('sortDirection', sortDirection);
		if (limit !== 20) params.set('limit', String(limit));
		if (offset !== 0) params.set('offset', String(offset));
		const qs = params.toString();
		const newUrl = qs ? `/products?${qs}` : '/products';
		// `goto` retourne une Promise ; on swallow explicitement pour éviter une
		// unhandled rejection côté navigateur lors de navigations concurrentes.
		untrack(() => {
			void goto(newUrl, { replaceState: true, keepFocus: true, noScroll: true });
		});
	}

	async function loadProducts() {
		// 105-2 (#2123) : l'avis d'une erreur antérieure ne se lève qu'à une vraie lecture.
		loadError = '';
		const seq = ++loadSeq;
		loading = true;
		let replie = false;
		try {
			const query: ListProductsQuery = {
				limit,
				offset,
				sortBy,
				sortDirection,
				includeArchived
			};
			if (effectiveSearch.trim()) query.search = effectiveSearch.trim();

			const result = await listProducts(query);
			// Ignorer toute réponse rendue obsolète par un appel plus récent.
			if (seq !== loadSeq) return;
			// Story 119-3 (#1988) : la page demandée s'est vidée (sa dernière ligne a été archivée) : la dernière page
			// qui reste, que `$effect` relit ; la liste n'est jamais dite vide. Motif de la liste des factures.
			const derniere = Math.floor((result.total - 1) / limit) * limit;
			if (result.items.length === 0 && result.total > 0 && derniere < offset) {
				replie = true;
				offset = derniere;
				return;
			}
			products = result.items;
			total = result.total;
		} catch (err) {
			if (seq !== loadSeq) return;
			// Toujours un texte, dans l'avis à la place de la liste ; plus de toast, un seul message.
			loadError = errorMessageOf(
				err,
				i18nMsg('product-list-load-error', "Les produits n'ont pas pu être chargés.")
			);
			products = [];
			total = 0;
		} finally {
			// Un repli relance la lecture (`offset` a changé) : le chargement ne s'éteint pas entre deux.
			if (seq === loadSeq && !replie) loading = false;
		}
	}

	$effect(() => {
		void effectiveSearch;
		void includeArchived;
		void sortBy;
		void sortDirection;
		void limit;
		void offset;
		// Ne rien faire avant que `onMount` ait lu l'URL : évite un premier
		// fetch avec les valeurs par défaut suivi d'un second fetch après
		// l'init URL.
		if (!mounted) return;
		untrack(() => {
			syncUrl();
			void loadProducts();
		});
	});

	function onSearchInput() {
		if (searchDebounceHandle) clearTimeout(searchDebounceHandle);
		searchDebounceHandle = setTimeout(() => {
			// Ne réinitialiser la pagination que si le filtre change réellement,
			// sinon un clic pagination pendant la fenêtre de debounce est écrasé.
			if (effectiveSearch !== search) {
				effectiveSearch = search;
				offset = 0;
			}
		}, 300);
	}

	function resetFilters() {
		search = '';
		effectiveSearch = '';
		includeArchived = false;
		sortBy = 'Name';
		sortDirection = 'Asc';
		limit = 20;
		offset = 0;
	}

	function toggleSort(column: ProductSortBy) {
		if (sortBy === column) {
			sortDirection = sortDirection === 'Asc' ? 'Desc' : 'Asc';
		} else {
			sortBy = column;
			sortDirection = 'Asc';
		}
		// Repartir de la première page : un nouveau tri avec un offset hérité
		// retourne un sous-ensemble incohérent.
		offset = 0;
	}

	// --- Form handlers ---
	function openCreate() {
		editing = null;
		formName = '';
		formDescription = '';
		formPrice = '';
		formVatRate = vatOptions[0]?.value ?? '8.10';
		tauxProvisoire = vatOptions.length === 0;
		// ⚠️ SANS CE RESET, un nouvel article HÉRITE du compte de celui qu'on
		// vient d'éditer : les champs sont des `$state` de niveau PAGE, ils
		// survivent à la fermeture du dialogue. Et rien ne le signalerait —
		// D-B2 interdit tout marqueur sur cette fiche —, si bien que l'article
		// partirait avec un compte hérité, propagé à toutes ses factures.
		formRevenueAccountId = null;
		formVatCodeId = null;
		formError = '';
		formTouched = false;
		formOpen = true;
	}

	function openEdit(p: ProductResponse) {
		editing = p;
		formName = p.name;
		formDescription = p.description ?? '';
		// Préserve les 4 décimales backend pour éviter toute troncature à la
		// prochaine soumission ; on retire seulement les zéros non significatifs
		// au-delà des 2 décimales pour garder un affichage lisible.
		try {
			const fixed = new Big(p.unitPrice).toFixed(4);
			formPrice = fixed.replace(/(\.\d{2})0+$/, '$1');
		} catch {
			formPrice = p.unitPrice;
		}
		// Story 89-7 (#1854, P1) : la valeur enregistrée, TOUJOURS — jamais une option de
		// remplacement. Si ce taux n'est plus dans la liste par défaut (taux actifs non échus,
		// Story tva1-2b, #395 : échu ou désactivé), le `$effect` ci-dessous vide le champ une fois
		// les taux chargés, et l'avis demande un choix. Fusion de la v0.25.0 : la présentation de
		// la 89-7 (champ vidé, avis) remplace l'option « (hors vigueur) » de la tva1-2b ; les deux
		// refusent d'enregistrer sans un taux de la liste.
		formVatRate = p.vatRate;
		tauxProvisoire = false;
		formRevenueAccountId = p.defaultRevenueAccountId;
		formVatCodeId = p.vatCodeId ?? null;
		formError = '';
		// En édition, les champs sont déjà remplis : afficher la validation dès l'ouverture.
		formTouched = true;
		formOpen = true;
	}

	/** Vrai si `rate` n'est porté par aucun taux actif chargé (comparaison de chaînes : les deux
	 *  colonnes sont des `DECIMAL(5,2)` sérialisés de la même façon). */
	function notAnActiveRate(rate: string): boolean {
		return !vatOptions.some((o) => o.value === rate);
	}

	/**
	 * Story 89-7 (#1854, P1) — le taux enregistré de l'article en modification n'est plus actif.
	 * Ne se juge qu'une fois les taux actifs chargés (`'ready'`) : pendant le chargement ou après
	 * un échec, rien n'est dérivé, et la garde de `submitForm` refuse l'envoi (patron #882).
	 */
	// Story 85-4b (AC-12) : la garde ne vaut que pour un champ saisissable — un taux en lecture
	// vient du code, non d'un choix dans la liste.
	let vatRateDisabled = $derived(
		editing !== null &&
			!tauxEnLecture &&
			vatLoadState === 'ready' &&
			notAnActiveRate(editing.vatRate)
	);

	// Le champ se VIDE (jamais une option de remplacement) tant qu'il porte encore le taux
	// désactivé. Réactif, sans drapeau d'ouverture : il joue aussi quand les taux arrivent
	// après l'ouverture, et quand on rouvre le même article après *Annuler*.
	$effect(() => {
		if (vatRateDisabled && formVatRate === editing?.vatRate) formVatRate = '';
	});

	// L'avis disparaît dès qu'un taux actif est choisi (`vatRateDisabled`, lui, reste vrai).
	let showVatNotice = $derived(vatRateDisabled && formVatRate === '');

	// En modification, les taux chargés, *Enregistrer* exige une valeur parmi les taux actifs.
	let vatChoiceMissing = $derived(
		editing !== null && !tauxEnLecture && vatLoadState === 'ready' && notAnActiveRate(formVatRate)
	);

	/** Marque de la liste (AC7) : article ACTIF (un archivé ne se modifie plus) à taux désactivé. */
	function rowVatRateDisabled(p: ProductResponse): boolean {
		return p.active && vatLoadState === 'ready' && notAnActiveRate(p.vatRate);
	}

	// Story 48-10 (#1173, D1) — le refus du prix, affiché SOUS LE CHAMP (D3 de la 36-18a) : un
	// prix ambigu (« 1.250 », qui partait et que le serveur lisait 1,25), illisible ou négatif.
	// `''` pour un prix lisible et pour le prix vide, dont le motif (« Le prix est obligatoire »)
	// reste au pied du formulaire.
	function priceMessageFor(cls: ReturnType<typeof classifyPriceInput>): string {
		switch (cls) {
			case 'ambiguous':
				return amountEntryMessage('ambiguous', 4);
			case 'negative':
				return i18nMsg('product-error-price-negative', 'Le prix doit être positif ou nul');
			case 'invalid':
				return i18nMsg('product-error-price-invalid', 'Format de prix invalide');
			default:
				return '';
		}
	}
	let priceClass = $derived(classifyPriceInput(formPrice));
	let priceMessage = $derived(priceMessageFor(priceClass));

	// Story 48-15 : le nom n'a plus de `maxlength`, qui coupait en silence un texte collé (le
	// nom devient la désignation de la ligne de facture, et donc du PDF). Trop long, il est
	// refusé ici, et le motif s'affiche au pied du formulaire (`formTouched && formValidation`).
	// Revue P1 (B2, E2) : compté en caractères (points de code), comme le serveur
	// (`products.rs`, `chars().count()`), non en unités UTF-16.
	// Story 48-10 : le pied garde le motif du nom et du prix vide ; un prix ambigu, illisible
	// ou négatif s'affiche sous son champ (`priceMessage`), et le pied ne le répète pas.
	let formValidation = $derived.by(() => {
		if (!formName.trim()) return i18nMsg('product-error-name-required', 'Le nom est obligatoire');
		if ([...formName.trim()].length > 255)
			return i18nMsg('product-error-name-too-long', 'Le nom doit faire au plus 255 caractères');
		// #1340 : la description, comptée de même, sur le texte envoyé (rogné).
		if ([...formDescription.trim()].length > 1000)
			return i18nMsg(
				'product-error-description-too-long',
				'La description doit faire au plus 1000 caractères'
			);
		if (priceClass === 'empty')
			return i18nMsg('product-error-price-required', 'Le prix est obligatoire');
		if (priceMessage) return priceMessage;
		return '';
	});

	// Story tva1-2b, revue P1 (L-1) : la liste arrive après l'ouverture de la création : le taux
	// provisoire passe au premier taux reçu (jamais un taux hors de la liste que l'utilisateur
	// n'a pas choisi).
	$effect(() => {
		if (tauxProvisoire && vatLoadState === 'ready') {
			if (editing === null && vatOptions.length > 0) formVatRate = vatOptions[0].value;
			tauxProvisoire = false;
		}
	});

	/**
	 * Les messages du pied qui ne viennent PAS du prix : le nom (vide, trop long, doublon refusé
	 * par le serveur) et les taux de TVA (chargement, échec). Une saisie du prix ne les efface pas.
	 */
	function nonPriceMessages(): string[] {
		return [
			i18nMsg('product-error-name-required', 'Le nom est obligatoire'),
			i18nMsg('product-error-name-too-long', 'Le nom doit faire au plus 255 caractères'),
			i18nMsg('product-error-name-duplicate', 'Un produit avec ce nom existe déjà'),
			i18nMsg(
				'product-error-description-too-long',
				'La description doit faire au plus 1000 caractères'
			),
			i18nMsg(
				'product-error-vat-fetch-failed',
				'Impossible de charger les taux TVA. Vérifiez la connexion réseau et rechargez la page.'
			),
			i18nMsg('product-error-vat-loading', 'Chargement des taux TVA en cours, veuillez patienter…')
		];
	}

	/**
	 * Story 48-10 (D1, M19 ; revue P1, B1, E1) — à la saisie du prix, le message rouge du pied
	 * s'efface, **sauf** s'il désigne autre chose que le prix (`nonPriceMessages`) : le refus du
	 * prix posé par une soumission (ambigu, illisible, négatif, mais aussi « Le prix est
	 * obligatoire ») et un refus du serveur sur le prix (plafond, échelle) ne restent pas périmés
	 * sous un prix corrigé. Un refus du serveur sur une autre cause que celles nommées s'efface
	 * aussi : la soumission suivante le redit s'il tient encore.
	 *
	 * ⚠️ La formule de la fiche (`formError === priceMessage`) ne suffit pas : le gestionnaire
	 * `oninput` (délégué en Svelte 5) s'exécute APRÈS la mise à jour de `formPrice` par
	 * `bind:value`, si bien que `priceMessage` y vaut déjà celui de la NOUVELLE saisie (`''` après
	 * correction). Constaté par la mutation `M19-litteral` (`kesh-gate-logs/e4810/mut/`, C-e4810-1).
	 */
	function onPriceInput() {
		formTouched = true;
		if (formError !== '' && !nonPriceMessages().includes(formError)) formError = '';
	}

	async function submitForm() {
		// Story 89-8 (D1-bis) : rien ne s'enregistre tant que les comptes ne sont pas chargés
		// (Entrée comprise). Sans message : le motif est déjà sous le champ.
		if (!accountsLoaded) return;
		// Garde anti double-submit : la touche Entrée peut déclencher le form
		// même si le bouton est `disabled`.
		if (formSubmitting) return;
		// Pass 1 remediation #7 + Pass 2 LOW : la touche Entrée peut soumettre
		// alors que le `<select disabled>` n'est pas encore peuplé (store en
		// vol) ou que le fetch a échoué. Sans ce guard, `formVatRate` reste
		// à sa valeur initiale `'8.10'` même si la company a une liste
		// différente. Distinguer loading vs error donne un feedback précis.
		if (vatOptions.length === 0) {
			formError = vatLoadState === 'error'
				? i18nMsg(
					'product-error-vat-fetch-failed',
					'Impossible de charger les taux TVA. Vérifiez la connexion réseau et rechargez la page.'
				)
				: i18nMsg(
					'product-error-vat-loading',
					'Chargement des taux TVA en cours, veuillez patienter…'
				);
			return;
		}
		// Story 89-7 (AC4) — garde défensive (le bouton est déjà désactivé) : en modification,
		// aucun envoi sans un taux actif choisi. L'avis sous le champ dit déjà quoi faire.
		if (vatChoiceMissing) {
			document.getElementById('form-vat-rate')?.focus();
			return;
		}
		formError = formValidation;
		if (formError) return;
		// Story 48-10 (D1) : la charge d'une lecture claire (« 1'250 » → `1250`, « 10,50 » →
		// `10.50`). `formValidation` vide garantit qu'elle existe ; la garde reste, défensive.
		const unitPrice = normalizePriceInput(formPrice);
		if (unitPrice === null) return;

		formSubmitting = true;
		try {
			const payload = {
				name: formName.trim(),
				description: formDescription.trim() || null,
				unitPrice,
				// Story 85-4b (AC-12) : un taux en lecture part au taux du code (le serveur le
				// recalcule de même) ; un code hors de la liste, au taux de l'article.
				vatRate:
					tauxDuCode.etat === 'du-code'
						? tauxDuCode.taux
						: tauxDuCode.etat === 'inconnu'
							? (editing?.vatRate ?? formVatRate)
							: formVatRate,
				// TOUJOURS envoyé, valeur ou `null`, jamais omis : le `PUT` est
				// full-replace (D5 de 16-2a) et une clé absente EFFACERAIT le
				// compte sans erreur.
				defaultRevenueAccountId: formRevenueAccountId,
				// Story 85-4b (AC-12) : de même pour le code — champ non rendu, la valeur
				// enregistrée de l'article, jamais `null` par défaut.
				vatCodeId: vatCodeIdAEnvoyer(vatCodeShown, formVatCodeId, editing?.vatCodeId ?? null),
				// Un article relu garde son type ; un article neuf reçoit celui des réglages (L5).
				priceType: typeDePrixAEnvoyer(editing ? editing.priceType : typeDePrixParDefaut)
			};

			const saved = editing
				? await updateProduct(editing.id, { ...payload, version: editing.version })
				: await createProduct(payload);
			notifySuccess(
				editing
					? i18nMsg('product-updated-success', 'Produit modifié')
					: i18nMsg('product-created-success', 'Produit créé')
			);
			// Story 85-4b (AC-12) : les avertissements de l'écriture (taux remplacé par celui du
			// code, catégorie sans taux), par la table des avertissements (AC-8).
			for (const w of saved?.warnings ?? []) {
				notifyWarning(texteDAvertissement(w, { locale: i18nLocale(), codes: codesDeLaVente }));
			}

			formOpen = false;
			editing = null;
			await loadProducts();
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					// Libère la référence stale pour éviter un second conflit garanti
					// si l'utilisateur rouvre le formulaire sans recharger.
					editing = null;
					formOpen = false;
					conflictOpen = true;
				} else if (err.code === 'RESOURCE_CONFLICT') {
					formError = i18nMsg(
						'product-error-name-duplicate',
						'Un produit avec ce nom existe déjà'
					);
					notifyError(formError);
				} else {
					formError = err.message;
					notifyError(err.message);
				}
			} else {
				formError = i18nMsg('error-unexpected', 'Erreur inattendue.');
				notifyError(formError);
			}
		} finally {
			formSubmitting = false;
		}
	}

	// --- Archive handlers ---
	function openArchive(p: ProductResponse) {
		archiveTarget = p;
		archiveOpen = true;
	}

	async function confirmArchive() {
		if (archiveSubmitting) return;
		if (!archiveTarget) return;
		archiveSubmitting = true;
		try {
			await archiveProduct(archiveTarget.id, { version: archiveTarget.version });
			notifySuccess(i18nMsg('product-archived-success', 'Produit archivé'));
			archiveOpen = false;
			archiveTarget = null;
			await loadProducts();
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					archiveTarget = null;
					archiveOpen = false;
					conflictOpen = true;
				} else if (err.code === 'ILLEGAL_STATE_TRANSITION') {
					archiveOpen = false;
					archiveTarget = null;
					notifyError(err.message);
					await loadProducts();
				} else {
					notifyError(err.message);
				}
			} else {
				notifyError(i18nMsg('error-unexpected', 'Erreur inattendue.'));
			}
		} finally {
			archiveSubmitting = false;
		}
	}

	async function reloadAfterConflict() {
		conflictOpen = false;
		await loadProducts();
	}

	/** Les colonnes de la liste : quatre, plus *Actions* pour un rôle qui écrit (#2110),
	 *  plus *Code TVA* quand elle est rendue (85-4b). */
	let listColumns = $derived(4 + (canWrite ? 1 : 0) + (vatCodeColumnShown ? 1 : 0));

	let pageStart = $derived(total === 0 ? 0 : offset + 1);
	let pageEnd = $derived(Math.min(offset + limit, total));
	let canPrev = $derived(offset > 0);
	let canNext = $derived(offset + limit < total);

	function prevPage() {
		offset = Math.max(0, offset - limit);
	}
	function nextPage() {
		if (canNext) offset = offset + limit;
	}
</script>

<svelte:head>
	<title>Catalogue — Kesh</title>
</svelte:head>

<div class="container mx-auto py-6">
	<div class="flex items-center justify-between mb-6">
		<h1 class="text-2xl font-bold">
			{i18nMsg('products-page-title', 'Catalogue produits/services')}
		</h1>
		{#if canWrite}
			<Button onclick={openCreate} data-testid="product-list-new">
				<Plus class="w-4 h-4 mr-2" />
				{i18nMsg('product-list-new', 'Nouveau produit')}
			</Button>
		{/if}
	</div>

	{#if formOpen}
		<PagePanel
			title={editing
				? i18nMsg('product-form-edit-title', 'Modifier le produit')
				: i18nMsg('product-form-create-title', 'Nouveau produit')}
			testid="product-form-panel"
			onclose={() => (formOpen = false)}
		>
			{@render formulaireArticle()}
		</PagePanel>
	{/if}

	<!-- Filtres -->
	<div class="flex flex-wrap gap-3 mb-4 items-end">
		<div class="flex-1 min-w-[240px]">
			<label for="filter-search" class="text-xs mb-1 block">
				{i18nMsg('product-filter-search', 'Rechercher par nom ou description…')}
			</label>
			<div class="relative">
				<Search class="absolute left-2 top-2.5 w-4 h-4 text-muted-foreground" />
				<Input
					id="filter-search"
					type="search"
					bind:value={search}
					oninput={onSearchInput}
					placeholder={i18nMsg('product-filter-search', 'Rechercher…')}
					class="pl-8"
				/>
			</div>
		</div>

		<label class="flex items-center gap-2 text-sm pb-2">
			<input type="checkbox" bind:checked={includeArchived} class="w-4 h-4" />
			{i18nMsg('product-filter-archived', 'Inclure archivés')}
		</label>

		<Button variant="outline" size="sm" onclick={resetFilters}>
			{i18nMsg('product-filter-reset', 'Réinitialiser')}
		</Button>
	</div>

	{#if loadError}
	<!-- Story 105-2 (#2123, charte TA7) : une erreur de chargement n'est jamais une liste vide. -->
	<Notice tone="erreur" data-testid="product-list-load-error">
		{loadError}
		{#snippet action()}
			<Button
				variant="outline"
				size="sm"
				data-testid="product-list-retry"
				onclick={() => loadProducts()}
			>
				{i18nMsg('product-list-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
	{:else}
	<!-- Table -->
	<div class="border rounded-md overflow-hidden">
		<table class="w-full text-sm">
			<thead class="bg-muted/50">
				<tr>
					<th class="text-left px-3 py-2">
						<button type="button" class="font-medium hover:underline" onclick={() => toggleSort('Name')}>
							{i18nMsg('product-col-name', 'Nom')}
							{#if sortBy === 'Name'}
								<span>{sortDirection === 'Asc' ? '↑' : '↓'}</span>
							{/if}
						</button>
					</th>
					<th class="text-left px-3 py-2">
						{i18nMsg('product-col-description', 'Description')}
					</th>
					<th class="text-right px-3 py-2">
						<button type="button" class="font-medium hover:underline" onclick={() => toggleSort('UnitPrice')}>
							{i18nMsg('product-col-price', 'Prix')}
							{#if sortBy === 'UnitPrice'}
								<span>{sortDirection === 'Asc' ? '↑' : '↓'}</span>
							{/if}
						</button>
					</th>
					<th class="text-right px-3 py-2">
						<button type="button" class="font-medium hover:underline" onclick={() => toggleSort('VatRate')}>
							{i18nMsg('product-col-vat', 'TVA')}
							{#if sortBy === 'VatRate'}
								<span>{sortDirection === 'Asc' ? '↑' : '↓'}</span>
							{/if}
						</button>
					</th>
					{#if vatCodeColumnShown}
						<th class="text-left px-3 py-2">{i18nMsg('product-col-vat-code', 'Code TVA')}</th>
					{/if}
					{#if canWrite}
						<th class="text-right px-3 py-2">{i18nMsg('product-col-actions', 'Actions')}</th>
					{/if}
				</tr>
			</thead>
			<tbody>
				{#if loading}
					<tr><td colspan={listColumns} class="text-center py-8 text-muted-foreground">…</td></tr>
				{:else if products.length === 0}
					<tr>
						<td colspan={listColumns} class="text-center py-8 text-muted-foreground" data-testid="product-empty-row">
							{canWrite
								? i18nMsg(
										'product-empty-list',
										'Aucun produit. Créez votre premier produit avec le bouton « Nouveau produit ».'
									)
								: i18nMsg('common-empty', 'Aucun élément trouvé.')}
						</td>
					</tr>
				{:else}
					{#each products as p (p.id)}
						<tr class="border-t" class:opacity-60={!p.active}>
							<td class="px-3 py-2">{p.name}</td>
							<td class="px-3 py-2 text-muted-foreground">{p.description ?? ''}</td>
							<td class="px-3 py-2 text-right font-mono">{formatPrice(p.unitPrice)}</td>
							<td class="px-3 py-2 text-right font-mono" data-testid="product-list-vat-rate">
								{libelleTaux(p.vatRate, i18nLocale())}
								{#if rowVatRateDisabled(p)}
									<span
										class="ml-2 inline-block rounded bg-amber-100 px-1.5 py-0.5 font-sans text-xs text-amber-900"
										data-testid="product-list-vat-disabled-badge"
									>
										{i18nMsg('product-list-vat-disabled-badge', 'Taux désactivé')}
									</span>
								{/if}
							</td>
							{#if vatCodeColumnShown}
								<td class="px-3 py-2">
									<VatCodeLabel codeId={p.vatCodeId ?? null} codes={codesDeLaVente} testid="product-list-vat-code" />
								</td>
							{/if}
							{#if canWrite}
								<td class="px-3 py-2 text-right">
									{#if p.active}
										<Button
											variant="ghost"
											size="sm"
											onclick={() => openEdit(p)}
											aria-label={i18nMsg('product-list-edit', 'Modifier')}
											data-testid="product-list-edit"
										>
											<Pencil class="w-4 h-4" />
										</Button>
										<Button
											variant="ghost"
											size="sm"
											onclick={() => openArchive(p)}
											aria-label={i18nMsg('product-list-archive', 'Archiver')}
											data-testid="product-list-archive"
										>
											<Archive class="w-4 h-4" />
										</Button>
									{/if}
								</td>
							{/if}
						</tr>
					{/each}
				{/if}
			</tbody>
		</table>
	</div>

	<!-- Pagination -->
	<div class="flex items-center justify-between mt-4 text-sm">
		<div class="text-muted-foreground">
			{pageStart}-{pageEnd} {i18nMsg('product-pagination-of', 'sur')} {total}
		</div>
		<div class="flex gap-2">
			<Button variant="outline" size="sm" disabled={!canPrev} onclick={prevPage}>
				{i18nMsg('product-pagination-prev', 'Précédent')}
			</Button>
			<Button variant="outline" size="sm" disabled={!canNext} onclick={nextPage}>
				{i18nMsg('product-pagination-next', 'Suivant')}
			</Button>
		</div>
	</div>
	{/if}
</div>

<!-- Story 85-4b (AC-19, C-4b-13) — le formulaire de l'article, rendu par le panneau de la page
     (`PagePanel`, au-dessus de la liste) et non plus dans une fenêtre : mêmes champs, mêmes gardes,
     même `<form>` et même bouton `type="submit"` (Entrée et refus d'envoi inchangés). -->
{#snippet formulaireArticle()}
		<form
			class="space-y-3"
			onsubmit={(e) => {
				e.preventDefault();
				submitForm();
			}}
		>
			<div>
				<label for="form-name">{i18nMsg('product-form-name', 'Nom')} *</label>
				<Input
					id="form-name"
					type="text"
					bind:value={formName}
					oninput={() => (formTouched = true)}
					required
				/>
			</div>

			<div>
				<label for="form-description">{i18nMsg('product-form-description', 'Description')}</label>
				<textarea
					id="form-description"
					bind:value={formDescription}
					oninput={() => (formTouched = true)}
					rows="2"
					class="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
				></textarea>
			</div>

			<div>
				<label for="form-price">{i18nMsg('product-form-price', 'Prix unitaire')} *</label>
				<!-- Story 48-10 (#1173, D1 ; D3 de la 36-18a) : le refus du prix sous le champ,
				     désigné par `aria-describedby` ; le prix vide garde son motif au pied. -->
				<Input
					id="form-price"
					type="text"
					inputmode="decimal"
					bind:value={formPrice}
					oninput={onPriceInput}
					placeholder="0.00"
					required
					class={priceMessage ? 'border-destructive' : undefined}
					aria-invalid={!!priceMessage}
					aria-describedby={priceMessage ? 'form-price-error' : undefined}
				/>
				{#if priceMessage}
					<p
						id="form-price-error"
						class="mt-1 text-xs text-destructive"
						role="alert"
						data-testid="product-form-price-error"
					>
						{priceMessage}
					</p>
				{/if}
			</div>

			{#if vatCodeShown}
				<!-- Story 85-4b (AC-12, AC-1) — le code TVA de l'article : le sélecteur unique de 81-1d,
				     les codes d'une vente seulement (`codesDeVente`), au jour de Zurich. Il propose le
				     code des lignes de facture ; il ne s'y recopie pas. -->
				<div>
					<!-- Charte FO2 : le champ facultatif le dit à son libellé (revue P1, M3). -->
					<label for="product-form-vat-code">{i18nMsg('product-form-vat-code', 'Code TVA (facultatif)')}</label>
					<div class="mt-1">
						<VatCodeSelect
							bind:value={formVatCodeId}
							stored={editing?.vatCodeId ?? null}
							codes={codesDeLaVente}
							accountType="Revenue"
							jurisdiction={JURIDICTION_SUISSE}
							idPrefix="product-form"
							label={i18nMsg('product-form-vat-code', 'Code TVA (facultatif)')}
						/>
					</div>
				</div>
			{/if}

			<div>
				<label for="form-vat-rate">{i18nMsg('product-form-vat-rate', 'Taux TVA')} *</label>
				{#if tauxEnLecture}
					<!-- Story 85-4b (AC-12, C-4b-2) : le code décide du taux — en lecture, au taux du
					     code au jour ; changer de taux, c'est changer de code. -->
					<Input
						id="form-vat-rate"
						type="text"
						readonly
						value={libelleTaux(tauxDuCode.etat === 'du-code' ? tauxDuCode.taux : (editing?.vatRate ?? formVatRate), i18nLocale())}
						aria-describedby="form-vat-rate-from-code"
						data-testid="product-form-vat-rate-from-code"
						class="bg-muted"
					/>
					<p id="form-vat-rate-from-code" class="mt-1 text-xs text-muted-foreground">
						{i18nMsg(
							'product-form-vat-rate-from-code',
							'Le taux vient du code TVA, à la date du jour : pour changer de taux, changez de code.'
						)}
					</p>
				{:else}
				<select
					id="form-vat-rate"
					bind:value={formVatRate}
					disabled={vatOptions.length === 0}
					aria-describedby={showVatNotice ? 'form-vat-rate-notice' : 'form-vat-rate-help'}
					class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
				>
					<!-- Story 89-7 : invite non sélectionnable, seulement quand le champ est vide. -->
					{#if formVatRate === ''}
						<option value="" disabled>{i18nMsg('product-form-vat-choose', 'Choisir un taux')}</option>
					{/if}
					{#each vatOptions as opt (opt.value)}
						<option value={opt.value}>
							{i18nMsg(opt.labelKey, opt.fallback, { rate: formatSwissRate(opt.value, i18nLocale()) })}
						</option>
					{/each}
				</select>
				{#if showVatNotice}
					<p
						id="form-vat-rate-notice"
						class="mt-1 text-xs text-amber-900"
						data-testid="product-form-vat-disabled-help"
					>
						{i18nMsg(
							'product-form-vat-disabled-help',
							'Le taux de cet article ({ $rate } %) a été désactivé : choisissez-en un.',
							{ rate: editing ? formatSwissRate(editing.vatRate, i18nLocale()) : '' }
						)}
					</p>
				{:else}
					<p id="form-vat-rate-help" class="text-xs text-muted-foreground mt-1">
						{i18nMsg('product-form-vat-help', 'Taux suisses en vigueur depuis le 01.01.2024')}
					</p>
				{/if}
				{/if}
			</div>

			<!-- Story 85-4b (AC-12, C-4b-3) — le type de prix : tant qu'un seul type est servi
			     (`TYPES_DE_PRIX_SERVIS`), une ligne de texte et non un sélecteur à une option. -->
			{#if unSeulTypeServi()}
				<p class="text-sm text-muted-foreground" data-testid="product-form-price-type">
					{i18nMsg('products-price-type-net-only', 'Prix saisis hors taxe (HT)')}
				</p>
			{/if}

			<div>
				<!--
					Story 16-2b (#144). Les deux libellés sont RÉSOLUS ICI, dans la
					page : `AccountAutocomplete` vit sous `src/lib/features/`, donc
					DANS le périmètre de `lint-i18n-ownership` — une clé `product-*`
					qu'il résoudrait lui-même ferait rougir le lint, `product` ne
					figurant pas parmi les six préfixes globaux.

					Pas de `markInvalid` : sur cette fiche, un compte devenu
					inutilisable ne se signale PAS (décision D-B2). Il se découvre au
					moment où l'on s'en sert, sur la ligne de facture, une seule fois.
				-->
				<label for="form-revenue-account">
					{i18nMsg('product-form-revenue-account', 'Compte de produit')}
				</label>
				<AccountAutocomplete
					id="form-revenue-account"
					describedBy="form-revenue-account-help"
					{accounts}
					value={formRevenueAccountId}
					loadError={accountsLoadError}
					onRetry={() => void loadAccounts()}
					allowClear
					requiredAccountType="Revenue"
					onSelect={(id) => (formRevenueAccountId = id)}
				/>
				<!--
					⚠️ L'`id` de ce paragraphe n'est pas décoratif : c'est la cible du
					`describedBy` ci-dessus. Sans lui, un lecteur d'écran annonce
					« Compte de produit » et RIEN de plus — or c'est cette phrase, et
					elle seule, qui dit que laisser le champ vide n'est pas un oubli.
					*(Passe 1 de revue.)*
				-->
				<p id="form-revenue-account-help" class="text-xs text-muted-foreground mt-1">
					{i18nMsg(
						'product-form-revenue-account-help',
						'Facultatif. Laissé vide, les lignes de facture créées depuis cet article suivent le compte de produit par défaut de la société.'
					)}
				</p>
			</div>

			<!-- Story 48-10 (D1) : le pied ne répète pas le refus du prix, déjà sous le champ. -->
			{#if formError && formError !== priceMessage}
				<p class="text-sm text-destructive" data-testid="product-form-error">{formError}</p>
			{:else if formTouched && formValidation && formValidation !== priceMessage}
				<p class="text-sm text-muted-foreground">{formValidation}</p>
			{/if}

			<div class="flex justify-end gap-2 pt-2">
				<Button type="button" variant="outline" onclick={() => (formOpen = false)}>
					{i18nMsg('product-form-cancel', 'Annuler')}
				</Button>
				<Button
					type="submit"
					disabled={formSubmitting || !!formValidation || vatChoiceMissing || !accountsLoaded}
					data-testid="product-form-submit"
				>
					{editing
						? i18nMsg('product-form-submit-edit', 'Enregistrer')
						: i18nMsg('product-form-submit-create', 'Créer')}
				</Button>
			</div>
		</form>
{/snippet}

<!-- Archive confirm dialog -->
<Dialog.Root bind:open={archiveOpen}>
	<Dialog.Content class="max-w-sm">
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('product-archive-confirm-title', 'Archiver le produit ?')}
			</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm text-muted-foreground">
			{i18nMsg(
				'product-archive-confirm-body',
				'Le produit ne sera plus visible dans la liste par défaut. Vous pourrez toujours le consulter en activant « Inclure archivés ».'
			)}
		</p>
		<div class="flex justify-end gap-2 pt-4">
			<Button variant="outline" onclick={() => (archiveOpen = false)}>
				{i18nMsg('product-archive-cancel', 'Annuler')}
			</Button>
			<Button variant="destructive" disabled={archiveSubmitting} onclick={confirmArchive}>
				{i18nMsg('product-archive-confirm', 'Archiver')}
			</Button>
		</div>
	</Dialog.Content>
</Dialog.Root>

<!-- Version conflict dialog -->
<Dialog.Root bind:open={conflictOpen}>
	<Dialog.Content class="max-w-sm">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('product-conflict-title', 'Conflit de version')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm text-muted-foreground">
			{i18nMsg(
				'product-conflict-body',
				'Ce produit a été modifié ailleurs. Voulez-vous recharger la version actuelle ?'
			)}
		</p>
		<div class="flex justify-end gap-2 pt-4">
			<Button variant="outline" onclick={() => (conflictOpen = false)}>
				{i18nMsg('product-form-cancel', 'Annuler')}
			</Button>
			<Button onclick={reloadAfterConflict}>
				{i18nMsg('product-conflict-reload', 'Recharger')}
			</Button>
		</div>
	</Dialog.Content>
</Dialog.Root>
