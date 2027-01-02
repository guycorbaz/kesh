<script lang="ts">
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Select from '$lib/components/ui/select';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Notice } from '$lib/components/ui/notice';
	import ContactPersonsManager from '$lib/features/contacts/ContactPersonsManager.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import CompanyConflictNotice from '$lib/features/settings/CompanyConflictNotice.svelte';
	import {
		companyEditConflict,
		conflictNotice,
		type CompanyConflictNoticeState
	} from '$lib/features/settings/company-conflict';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDateTime } from '$lib/shared/utils/swiss-date';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { Plus, Pencil, Archive, Search } from '@lucide/svelte';
	import { onMount, tick, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';

	import {
		archiveContact,
		createContact,
		getContact,
		listContacts,
		reactivateContact,
		updateContact
	} from '$lib/features/contacts/contacts.api';
	import {
		CONTACT_CONFLICT_FIELDS,
		CONTACT_CONFLICT_NORMALIZERS,
		contactConflictValues,
		contactEditSourceOf,
		type ContactConflictField,
		type ContactEditSource
	} from '$lib/features/contacts/contact-conflict';
	import {
		countOthers,
		describeProches,
		excludeSelf,
		findIdeHolder,
		probeTerm,
		rank
	} from '$lib/features/contacts/duplicate-probe';
	import { annoncerCreationInconnue, CreationInconnue } from '$lib/features/contacts/creation-inconnue.svelte';
	import type {
		ContactLanguage,
		ContactResponse,
		ContactSortBy,
		ContactType,
		CreateContactRequest,
		ListContactsQuery,
		Salutation,
		SortDirection
	} from '$lib/features/contacts/contacts.types';
	import {
		contactNameTooLong,
		formatIdeNumber,
		formatVatNumber,
		normalizeIdeForApi,
		validateIdeFormat
	} from '$lib/features/contacts/contact-helpers';
	import { PagePanel } from '$lib/components/ui/page-panel';

	// #2109 : ces mutations sont Comptable+ ; le masquage ne protège rien, le 403 du serveur fait foi.
	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);
	const colonnes = $derived(canWrite ? 6 : 5);

	const CONTACT_TYPES: ContactType[] = ['Personne', 'Entreprise'];

	// --- State ---
	let contacts = $state<ContactResponse[]>([]);
	let total = $state(0);
	// 105-2 : vrai dès l'ouverture, pour que l'écran ne dise jamais « Aucun contact » avant la première lecture.
	let loading = $state(true);
	let loadError = $state('');
	let loadSeq = 0;

	// Filters + pagination (sync with URL)
	let search = $state('');
	let filterType = $state<ContactType | ''>('');
	let filterIsClient = $state<'' | 'true' | 'false'>('');
	let filterIsSupplier = $state<'' | 'true' | 'false'>('');
	let includeArchived = $state(false);
	let sortBy = $state<ContactSortBy>('Name');
	let sortDirection = $state<SortDirection>('Asc');
	let limit = $state(20);
	let offset = $state(0);

	// Debounce for search (pattern Story 3.4).
	let searchDebounceHandle: ReturnType<typeof setTimeout> | null = null;
	let effectiveSearch = $state('');

	// --- Sondes anti-doublon (Story 22-2b, #301) ---
	// Deux sondes, deux minuteries, DEUX compteurs : une paire factorisée ferait
	// qu'une réponse tardive de l'une invalide la fraîcheur de l'autre, et l'un
	// des deux avertissements ne s'afficherait jamais — sans erreur ni test rouge.
	let proches = $state<ContactResponse[]>([]);
	let autres = $state(0);
	let ideHolder = $state<ContactResponse | null>(null);
	let nameProbeHandle: ReturnType<typeof setTimeout> | null = null;
	let ideProbeHandle: ReturnType<typeof setTimeout> | null = null;
	let nameSeq = 0;
	let ideSeq = 0;
	const PROBE_DELAY_MS = 300;

	/**
	 * Les suffixes de reconnaissance, **alignés sur `proches`** (D-b10).
	 *
	 * ⚠️ Calculé sur la LISTE, jamais contact par contact : « deux propositions
	 * ne sont jamais identiques » est une propriété de l'ensemble affiché.
	 * Une fonction appelée par élément ne peut pas la tenir — c'est le défaut
	 * qui a été livré, sous un commentaire qui décrivait pourtant le bon cas.
	 */
	const descriptions = $derived(describeProches(proches));

	/**
	 * **Fermer le formulaire fait taire les sondes en vol** (ECH-3).
	 *
	 * Sans cela, une minuterie armée juste avant la fermeture part quand même :
	 * une requête est émise pour un dialogue qui n'est plus à l'écran. La garde
	 * de génération neutralise bien la réponse, donc rien ne s'affiche de faux —
	 * mais c'est un appel réseau gratuit à chaque fermeture précoce, ce qui
	 * contredit la raison d'être de la temporisation.
	 *
	 * Un seul appelant, `changerDeFormulaire` : fermeture (Échap
	 * compris), passage direct d'un formulaire à un autre, départ de la page.
	 */
	function resetProbes() {
		if (nameProbeHandle) clearTimeout(nameProbeHandle);
		if (ideProbeHandle) clearTimeout(ideProbeHandle);
		nameProbeHandle = null;
		ideProbeHandle = null;
		nameSeq++;
		ideSeq++;
		proches = [];
		autres = 0;
		ideHolder = null;
	}

	// --- Create/Edit dialog state ---
	let formOpen = $state(false);
	let editing = $state<ContactResponse | null>(null);
	let formContactType = $state<ContactType>('Entreprise');
	let formName = $state('');
	// #213 — prénom/nom (Personne) + adresse structurée.
	let formFirstName = $state('');
	let formLastName = $state('');
	let formIsClient = $state(true);
	// Story 72-6a (#2083) : nombre de factures émises appris du serveur (liste, ou
	// `409 CONTACT_CLIENT_HAS_INVOICES`). Un seul état commande la case grisée, la
	// phrase et sa clé : jamais `editing.clientInvoiceCount` seul (périmé après un 409).
	let lockedInvoiceCount = $state(0);
	let isClientLocked = $derived(
		editing !== null && editing.isClient && lockedInvoiceCount > 0
	);
	let formIsSupplier = $state(false);
	let formEmail = $state('');
	let formPhone = $state('');
	let formStreet = $state('');
	let formBuilding = $state('');
	let formPostalCode = $state('');
	let formCity = $state('');
	let formCountry = $state('CH');
	// Story v0174-correctifs-3 (#817) — le code pays inconnu du contact ouvert en édition
	// (`addressCountryKnown === false`, jugé par le serveur), ou `null`. L'avis s'affiche
	// tant que le champ garde ce code — comparé comme le serveur le tolère, blancs rognés et
	// sans tenir compte de la casse (revue P1, E-1 : « su » est le même pays inconnu) ; dès
	// qu'il change, le serveur juge la nouvelle valeur.
	let unknownCountryCode = $state<string | null>(null);
	const countryUnknownNotice = $derived(
		unknownCountryCode !== null &&
			formCountry.trim().toUpperCase() === unknownCountryCode.trim().toUpperCase(),
	);
	let formIde = $state('');
	// Story 85-4b (AC-11) — numéro TVA ('' = non renseigné, part en `null`) et son refus
	// (`CONTACT_VAT_NUMBER_INVALID`), affiché sous le champ tant que la saisie ne change pas.
	let formVatNumber = $state('');
	let vatNumberError = $state('');
	let vatNumberErrorFor = $state('');
	const vatNumberErrorShown = $derived(vatNumberError && formVatNumber === vatNumberErrorFor ? vatNumberError : '');
	// Story 16-3b (#151) — numéro de client ('' = non renseigné).
	let formClientNumber = $state('');
	let formPaymentTerms = $state('');
	// #245 — délai de paiement en jours ('' = non renseigné). Renseigné →
	// prime sur le texte libre (libellé auto-généré côté serveur).
	let formPaymentTermsDays = $state('');
	// Story 20-3b2 — langue de correspondance ('' = héritée instance) + civilité.
	let formLanguage = $state<ContactLanguage | ''>('');
	let formSalutation = $state<Salutation>('Neutre');
	let formSubmitting = $state(false);
	let formError = $state('');
	// #1349 (0.20.0, revue P1 B3) — un refus de soumission ne vaut que pour la saisie
	// soumise : `formErrorSignature` la fige au départ de `submitForm`, et le refus ne
	// s'affiche que tant que la saisie lui est égale. Dès qu'un champ change, il s'efface,
	// et la ligne du bouton grisé (`blockedReason`) dit seule ce qui bloque encore.
	let formErrorSignature = $state('');
	const formSignature = $derived(
		JSON.stringify([
			formContactType,
			formName,
			formFirstName,
			formLastName,
			formIsClient,
			formIsSupplier,
			formEmail,
			formPhone,
			formStreet,
			formBuilding,
			formPostalCode,
			formCity,
			formCountry,
			formIde,
			formVatNumber,
			formClientNumber,
			formPaymentTerms,
			formPaymentTermsDays,
			formLanguage,
			formSalutation
		])
	);
	const formErrorShown = $derived(
		formError && formSignature === formErrorSignature ? formError : ''
	);

	// --- Archive dialog state ---
	let archiveOpen = $state(false);
	let archiveTarget = $state<ContactResponse | null>(null);
	let archiveSubmitting = $state(false);

	// --- Conflict modal (pattern Story 3.3) : ne sert plus qu'à l'archivage ---
	// (Story 99-1, #1370 : le conflit de version d'une MODIFICATION garde le formulaire, voir
	// `resolveEditConflict`.)
	let conflictOpen = $state(false);

	// --- Conflit de version à la modification (Story 99-1, #1370) ---
	// La copie des valeurs enregistrées prise à l'ouverture, et remise à jour à chaque relecture
	// réussie : la base de `companyEditConflict` (règle de la 34-6).
	let formBase = $state<Record<ContactConflictField, string> | null>(null);
	// L'avis d'un conflit relu. `refusal` : la relecture a échoué, ou le type du contact a changé
	// ailleurs (rien n'est fusionné, la saisie reste). `storedDays` : la valeur enregistrée des
	// conditions de paiement est un délai — l'avis se pose alors sous le champ « Délai ».
	let editConflict = $state<{
		notice: CompanyConflictNoticeState | null;
		refusal: 'reload-failed' | 'type-changed' | null;
		storedDays: boolean;
	} | null>(null);
	// Story 118-3 (#1358) — l'avis d'une création dont la réponse s'est perdue. Il reste jusqu'à une
	// création réussie, la fermeture du formulaire ou l'ouverture d'un autre.
	const creation = new CreationInconnue();
	// Jeton de séquence : une réponse partie d'un formulaire qui n'est plus celui-là ne s'applique pas.
	let editSeq = 0;
	/**
	 * Le formulaire à l'écran n'est plus celui d'avant : périme l'envoi et les sondes en vol, retire les avis. Appelée
	 * à la fermeture (l'effet : Échap ne passe pas par un bouton), au départ de
	 * la page, et par `openCreate`/`openEdit` : la liste et « Nouveau contact » restent cliquables
	 * formulaire ouvert, et `formOpen` y passe de `true` à `true`, ce que l'effet ne voit pas (118-3).
	 */
	function changerDeFormulaire() {
		editSeq++;
		editConflict = null;
		formSubmitting = false;
		creation.effacer();
		resetProbes();
	}
	$effect(() => {
		void formOpen;
		untrack(changerDeFormulaire);
	});

	// --- URL state sync ---
	// Lecture initiale depuis l'URL dans onMount (PAS $effect, car $effect
	// créerait une dépendance réactive sur $page qui bouclera avec syncUrl).
	// Pattern identique à journal-entries/+page.svelte.
	onMount(() => {
		const params = page.url.searchParams;
		search = params.get('search') ?? '';
		effectiveSearch = search;
		filterType = (params.get('contactType') ?? '') as ContactType | '';
		filterIsClient = (params.get('isClient') ?? '') as '' | 'true' | 'false';
		filterIsSupplier = (params.get('isSupplier') ?? '') as '' | 'true' | 'false';
		includeArchived = params.get('includeArchived') === 'true';
		sortBy = (params.get('sortBy') ?? 'Name') as ContactSortBy;
		sortDirection = (params.get('sortDirection') ?? 'Asc') as SortDirection;
		limit = Math.max(1, parseInt(params.get('limit') ?? '20', 10) || 20);
		offset = Math.max(0, parseInt(params.get('offset') ?? '0', 10) || 0);

		// Cleanup debounce timer si l'utilisateur quitte avant expiration.
		return () => {
			if (searchDebounceHandle) clearTimeout(searchDebounceHandle);
			changerDeFormulaire();
		};
	});

	// Push state changes to URL (replaceState to avoid polluting history).
	function syncUrl() {
		const params = new URLSearchParams();
		if (effectiveSearch) params.set('search', effectiveSearch);
		if (filterType) params.set('contactType', filterType);
		if (filterIsClient) params.set('isClient', filterIsClient);
		if (filterIsSupplier) params.set('isSupplier', filterIsSupplier);
		if (includeArchived) params.set('includeArchived', 'true');
		if (sortBy !== 'Name') params.set('sortBy', sortBy);
		if (sortDirection !== 'Asc') params.set('sortDirection', sortDirection);
		if (limit !== 20) params.set('limit', String(limit));
		if (offset !== 0) params.set('offset', String(offset));
		const queryString = params.toString();
		const newUrl = queryString ? `/contacts?${queryString}` : '/contacts';
		untrack(() => goto(newUrl, { replaceState: true, keepFocus: true, noScroll: true }));
	}

	// --- API load ---
	async function loadContacts() {
		// 105-2 (#2122) : l'avis d'une erreur antérieure ne se lève qu'à une vraie lecture ; le jeton écarte
		// la réponse d'une lecture dépassée par une plus récente.
		loadError = '';
		const seq = ++loadSeq;
		loading = true;
		let replie = false;
		try {
			const query: ListContactsQuery = {
				limit,
				offset,
				sortBy,
				sortDirection,
				includeArchived
			};
			if (effectiveSearch.trim()) query.search = effectiveSearch.trim();
			if (filterType) query.contactType = filterType;
			if (filterIsClient) query.isClient = filterIsClient === 'true';
			if (filterIsSupplier) query.isSupplier = filterIsSupplier === 'true';

			const result = await listContacts(query);
			if (seq !== loadSeq) return;
			// Story 119-3 (#1988) : la page demandée s'est vidée (sa dernière ligne a été archivée) : la dernière page
			// qui reste, que `$effect` relit ; la liste n'est jamais dite vide. Motif de la liste des factures.
			const derniere = Math.floor((result.total - 1) / limit) * limit;
			if (result.items.length === 0 && result.total > 0 && derniere < offset) {
				replie = true;
				offset = derniere;
				return;
			}
			contacts = result.items;
			total = result.total;
		} catch (err) {
			if (seq !== loadSeq) return;
			// Toujours un texte, dans l'avis à la place de la liste ; plus de toast, un seul message.
			loadError = errorMessageOf(
				err,
				i18nMsg('contact-list-load-error', "Les contacts n'ont pas pu être chargés.")
			);
			contacts = [];
			total = 0;
		} finally {
			// Un repli relance la lecture (`offset` a changé) : le chargement ne s'éteint pas entre deux.
			if (seq === loadSeq && !replie) loading = false;
		}
	}

	// Reactively reload when filters/pagination/sort change.
	$effect(() => {
		// Track all dependencies.
		void effectiveSearch;
		void filterType;
		void filterIsClient;
		void filterIsSupplier;
		void includeArchived;
		void sortBy;
		void sortDirection;
		void limit;
		void offset;
		untrack(() => {
			syncUrl();
			loadContacts();
		});
	});

	// Debounce search input → effectiveSearch.
	function onSearchInput() {
		if (searchDebounceHandle) clearTimeout(searchDebounceHandle);
		searchDebounceHandle = setTimeout(() => {
			effectiveSearch = search;
			offset = 0;
		}, 300);
	}

	function resetFilters() {
		search = '';
		effectiveSearch = '';
		filterType = '';
		filterIsClient = '';
		filterIsSupplier = '';
		includeArchived = false;
		sortBy = 'Name';
		sortDirection = 'Asc';
		limit = 20;
		offset = 0;
	}

	function toggleSort(column: ContactSortBy) {
		if (sortBy === column) {
			sortDirection = sortDirection === 'Asc' ? 'Desc' : 'Asc';
		} else {
			sortBy = column;
			sortDirection = 'Asc';
		}
		// Repartir de la première page : un nouveau tri avec un offset hérité
		// montre une tranche arbitraire du nouvel ordre (issue #257). `invoices`
		// et `products` le font déjà ; cette page était la seule à ne pas le faire.
		offset = 0;
	}

	// --- Form handlers ---
	/**
	 * Sonde « nom proche ». Actifs SEULEMENT (D-b5), fenêtre LARGE puis classement
	 * et coupe côté client (D-b12) — `rank` ne tronque pas.
	 *
	 * ⚠️ **DÉSARMER, C'EST EFFACER.** Sortir par un `return` nu laisserait à
	 * l'écran des propositions calculées sur un terme que l'utilisateur a déjà
	 * effacé, et laisserait une réponse en vol les repeupler.
	 */
	async function runNameProbe() {
		const { normalized, armed } = probeTerm(
			formContactType,
			formName,
			formFirstName,
			formLastName
		);
		if (!armed) {
			nameSeq++;
			proches = [];
			autres = 0;
			return;
		}
		const seq = ++nameSeq;
		const soi = editing?.id ?? null;
		try {
			const rn = await listContacts({ search: normalized, limit: 20, includeArchived: false });
			if (seq !== nameSeq) return;
			const retenus = rank(excludeSelf(rn.items, soi), normalized);
			proches = retenus.slice(0, 5);
			autres = countOthers(rn.total, rn.items, proches, soi);
		} catch (e) {
			// Une sonde n'est pas une action de l'utilisateur : il n'a rien
			// demandé, on ne lui doit aucun rapport d'échec (AC-b5 c).
			//
			// ⚠️ Mais on JOURNALISE : sans trace, « la sonde a planté » et « aucun
			// doublon » sont indiscernables, y compris pour qui débogue — et le
			// second est précisément ce qu'un dispositif d'avertissement ne doit
			// jamais dire à tort. Relevé en passe 4 de revue de code.
			console.error('[sonde nom] échec', e);
			if (seq === nameSeq) {
				proches = [];
				autres = 0;
			}
		}
	}

	/**
	 * Sonde IDE. Archivés COMPRIS (D-b5) — la contrainte est PLATE, un contact
	 * archivé garde son IDE et provoquerait un 409 sans coupable visible.
	 * Rejouée après une réactivation, qui change l'état du porteur (#2304).
	 * Vérification SUR LE CHAMP contre la valeur ENVOYÉE (D-a7 — décision du SOCLE, pas de la surface).
	 */
	async function runIdeProbe() {
		const ide = normalizeIdeForApi(formIde);
		if (!ide || !validateIdeFormat(formIde)) {
			ideSeq++;
			ideHolder = null;
			return;
		}
		const seq = ++ideSeq;
		const soi = editing?.id ?? null;
		try {
			const ri = await listContacts({ search: ide, limit: 20, includeArchived: true });
			if (seq !== ideSeq) return;
			ideHolder = findIdeHolder(ri.items, ide, soi) ?? null;
		} catch {
			if (seq === ideSeq) ideHolder = null;
		}
	}

	/** Temporise la sonde nom — branché sur `oninput`, JAMAIS sur `onkeydown`. */
	function scheduleNameProbe() {
		if (nameProbeHandle) clearTimeout(nameProbeHandle);
		nameProbeHandle = setTimeout(runNameProbe, PROBE_DELAY_MS);
	}

	/** Temporise la sonde IDE. */
	function scheduleIdeProbe() {
		if (ideProbeHandle) clearTimeout(ideProbeHandle);
		ideProbeHandle = setTimeout(runIdeProbe, PROBE_DELAY_MS);
	}

	function openCreate() {
		changerDeFormulaire();
		editing = null;
		formContactType = 'Entreprise';
		formName = '';
		formFirstName = '';
		formLastName = '';
		formIsClient = true;
		lockedInvoiceCount = 0;
		formIsSupplier = false;
		formEmail = '';
		formPhone = '';
		formStreet = '';
		formBuilding = '';
		formPostalCode = '';
		formCity = '';
		formCountry = 'CH';
		unknownCountryCode = null;
		formIde = '';
		formVatNumber = '';
		vatNumberError = '';
		formClientNumber = '';
		formPaymentTerms = '';
		formPaymentTermsDays = '';
		formLanguage = '';
		formSalutation = 'Neutre';
		formError = '';
		formBase = null;
		formOpen = true;
	}

	function openEdit(c: ContactResponse) {
		changerDeFormulaire();
		editing = c;
		formContactType = c.contactType;
		formName = c.name;
		formFirstName = c.firstName ?? '';
		formLastName = c.lastName ?? '';
		formIsClient = c.isClient;
		lockedInvoiceCount = c.clientInvoiceCount ?? 0;
		formIsSupplier = c.isSupplier;
		formEmail = c.email ?? '';
		formPhone = c.phone ?? '';
		formStreet = c.addressStructured?.street ?? '';
		formBuilding = c.addressStructured?.building ?? '';
		formPostalCode = c.addressStructured?.postalCode ?? '';
		formCity = c.addressStructured?.city ?? '';
		formCountry = c.addressStructured?.country || 'CH';
		unknownCountryCode = c.addressCountryKnown === false ? formCountry : null;
		formIde = formatIdeNumber(c.ideNumber);
		// Story 85-4b (AC-11) — relu affiché (`formatVatNumber`) : le serveur relit séparateurs et
		// suffixe ; sans cette ligne, le `PUT` (remplacement complet) effacerait le numéro.
		formVatNumber = formatVatNumber(c.vatNumber, i18nLocale());
		vatNumberError = '';
		// ⚠️ `PUT` est un FULL-REPLACE et le même payload sert à créer et à
		// modifier : sans cette ligne, modifier un simple téléphone EFFACERAIT
		// le numéro de client, sans qu'aucune compilation ne casse.
		formClientNumber = c.clientNumber ?? '';
		formPaymentTerms = c.defaultPaymentTerms ?? '';
		formPaymentTermsDays = c.defaultPaymentTermsDays != null ? String(c.defaultPaymentTermsDays) : '';
		formLanguage = c.language ?? '';
		formSalutation = c.salutation;
		formError = '';
		formBase = contactConflictValues(contactEditSourceOf(c));
		formOpen = true;
	}

	// Une adresse partielle (au moins un champmais NPA/localité manquants) est refusée.
	let addressPartial = $derived(
		(formStreet.trim() || formBuilding.trim() || formPostalCode.trim() || formCity.trim()) !== '' &&
			(!formPostalCode.trim() || !formCity.trim())
	);

	// #1342 (0.20.0) — un pays seul, autre que CH, ne fait pas une adresse : le serveur le
	// refuse (il était jeté en silence). « CH » seul est le préremplissage : il veut dire « pas
	// d'adresse ». Même normalisation que le serveur (rogné, majuscules ASCII).
	let countryAlone = $derived(
		!formStreet.trim() &&
			!formBuilding.trim() &&
			!formPostalCode.trim() &&
			!formCity.trim() &&
			formCountry.trim() !== '' &&
			formCountry.trim().replace(/[a-z]/g, (ch) => ch.toUpperCase()) !== 'CH'
	);

	// Story 48-15 (C-e4815-4) — la raison sociale et le délai n'ont plus de `maxlength`, qui
	// coupait en silence un texte collé. L'écran les juge lui-même : leur refus désactive le
	// bouton, et son MOTIF s'affiche sous le champ — sans quoi le bouton grisé serait un refus
	// muet, `formError` ne se remplissant qu'à une soumission qu'il n'atteint jamais. Les deux
	// messages sont lus aussi par `formValidation`, à la même place qu'avant.
	//
	// #2297 : le nom complet tient en 70 caractères, prénom et nom ensemble pour une personne ;
	// `contactNameTooLong` ne juge que les champs du type affiché, les seuls qui portent le motif, et
	// laisse passer l'ancien nom du contact ouvert tant qu'il ne change pas.
	let nameTooLongMsg = $derived.by(() => {
		const verdict = contactNameTooLong(
			formContactType,
			{ name: formName, firstName: formFirstName, lastName: formLastName },
			editing?.name,
		);
		if (!verdict) return '';
		return verdict.type === 'Personne'
			? i18nMsg(
					'contact-error-person-name-too-long',
					'Le prénom et le nom comptent ensemble { $count } caractères, espace compris ; 70 au plus, la limite de la QR-facture et de la banque.',
					{ count: verdict.count },
				)
			: i18nMsg(
					'contact-error-name-too-long',
					'Le nom compte { $count } caractères ; 70 au plus, la limite de la QR-facture et de la banque.',
					{ count: verdict.count },
				);
	});
	// #245 : vide OU entier 0..365 (miroir de la borne backend). Revue P1 (B5, E5) : des chiffres
	// seulement — `Number` lirait « 0x1E » comme 30 et « 3e2 » comme 300, une valeur que
	// l'utilisateur n'a pas écrite.
	let paymentTermsDaysMsg = $derived.by(() => {
		const t = formPaymentTermsDays.trim();
		if (t === '') return '';
		return !/^\d+$/.test(t) || Number(t) > 365
			? i18nMsg(
					'contact-error-payment-terms-days-range',
					'Le délai de paiement doit être un nombre entier entre 0 et 365 jours'
				)
			: '';
	});

	let formValidation = $derived.by(() => {
		if (formContactType === 'Personne') {
			if (!formFirstName.trim() || !formLastName.trim())
				return i18nMsg('contact-error-person-name', 'Prénom et nom obligatoires pour une personne');
		} else if (!formName.trim()) {
			return i18nMsg('contact-error-name-required', 'La raison sociale est obligatoire');
		}
		if (nameTooLongMsg) return nameTooLongMsg;
		if (addressPartial)
			return i18nMsg('contact-error-address-npa-city', 'NPA et localité obligatoires si une adresse est saisie');
		if (countryAlone)
			return i18nMsg(
				'contact-error-address-country-alone',
				'Un pays seul ne fait pas une adresse : saisissez le NPA et la localité, ou videz le pays.'
			);
		if (formIde.trim() && !validateIdeFormat(formIde.trim())) {
			return i18nMsg('contact-error-ide-invalid', 'Numéro IDE suisse invalide');
		}
		if (paymentTermsDaysMsg) return paymentTermsDaysMsg;
		return '';
	});

	// #1349 (0.20.0) — le motif qui grise le bouton s'affiche AU-DESSUS de lui. Dérivé de
	// `formValidation`, la source même du `disabled` : aucun motif, présent ou futur, ne peut
	// griser le bouton sans se dire. Sauf ceux qui s'affichent déjà SOUS LEUR CHAMP (nom
	// trop long, délai hors bornes) : jamais deux fois le même texte.
	let blockedReason = $derived(
		formValidation && formValidation !== nameTooLongMsg && formValidation !== paymentTermsDaysMsg
			? formValidation
			: ''
	);

	// #245 : préséance jours > texte — quand le délai est renseigné, le texte
	// libre est désactivé (libellé auto-généré côté serveur).
	let paymentTermsDaysSet = $derived(formPaymentTermsDays.trim() !== '');

	async function submitForm() {
		// 118-3 (D9) : le bouton grisé n'arrête pas deux envois dans le même instant.
		if (formSubmitting) return;
		formErrorSignature = formSignature;
		formError = formValidation;
		if (formError) return;

		// Story 99-1 : le contact et le jeton du formulaire d'où part cet envoi.
		const sent = editing;
		const seq = editSeq;
		// 118-3 : ce qui a été envoyé à la création ; la saisie peut changer avant le retour.
		let envoye: CreateContactRequest | null = null;
		editConflict = null;
		formSubmitting = true;
		try {
			const payload = {
				contactType: formContactType,
				name: formName.trim(),
				firstName: formContactType === 'Personne' ? formFirstName.trim() || null : null,
				lastName: formContactType === 'Personne' ? formLastName.trim() || null : null,
				isClient: formIsClient,
				isSupplier: formIsSupplier,
				email: formEmail.trim() || null,
				phone: formPhone.trim() || null,
				addressStructured: {
					street: formStreet.trim(),
					building: formBuilding.trim(),
					postalCode: formPostalCode.trim(),
					city: formCity.trim(),
					country: formCountry.trim() || 'CH'
				},
				ideNumber: normalizeIdeForApi(formIde),
				// Story 85-4b (AC-11) : TOUJOURS envoyé (remplacement complet) ; vide → `null`,
				// sinon le texte tel quel (le serveur retire espaces, points et tirets).
				vatNumber: formVatNumber.trim() === '' ? null : formVatNumber,
				clientNumber: formClientNumber.trim() || null,
				// #245 (review BH-2) : quand le délai est renseigné, le texte libre
				// est REMPLACÉ (null) — sinon un texte legacy invisible (champ
				// désactivé) ressusciterait à l'effacement ultérieur du délai.
				defaultPaymentTerms: paymentTermsDaysSet ? null : formPaymentTerms.trim() || null,
				// #245 : null explicite (convention du form), jamais omis.
				defaultPaymentTermsDays:
					formPaymentTermsDays.trim() === '' ? null : Number(formPaymentTermsDays.trim()),
				// Story 20-3b2 : '' = héritée instance → null ; la civilité ne
				// s'applique qu'aux Personnes (l'Entreprise reçoit la formule
				// neutre côté backend quoi qu'il arrive).
				language: formLanguage === '' ? null : formLanguage,
				salutation: formContactType === 'Personne' ? formSalutation : ('Neutre' as Salutation)
			};

			if (editing) {
				await updateContact(editing.id, { ...payload, version: editing.version });
				notifySuccess(i18nMsg('contact-updated-success', 'Contact modifié'));
			} else {
				envoye = payload;
				await createContact(payload);
				notifySuccess(i18nMsg('contact-created-success', 'Contact créé'));
			}

			// Le formulaire d'où part cet envoi a été fermé (ou un autre ouvert) pendant l'attente :
			// le contact est bien enregistré, la liste se relit, le formulaire ouvert n'est pas touché.
			if (seq !== editSeq) {
				await loadContacts();
				return;
			}
			formOpen = false;
			editing = null;
			await loadContacts();
		} catch (err) {
			// Refus d'un envoi dont le formulaire n'est plus à l'écran : annoncé, jamais posé sur le
			// formulaire ouvert depuis, conflit de version compris : `resolveEditConflict` ne relit que
			// pour le formulaire d'où part l'envoi.
			if (seq !== editSeq && envoye && isSettlementOutcomeUnknown(err)) {
				// 118-3 : l'avis n'a plus son formulaire ; un message nomme le contact peut-être créé.
				annoncerCreationInconnue(envoye);
				void loadContacts();
				return;
			}
			if (seq !== editSeq) {
				notifyError(isApiError(err) ? err.message : i18nMsg('error-unexpected', 'Erreur inattendue.'));
				return;
			}
			if (envoye && isSettlementOutcomeUnknown(err)) {
				// 118-3 (#1358) : le contact est peut-être créé. La saisie reste, l'avis le dit ; ni
				// message d'échec, ni attente des relectures : *Créer* redevient actif aussitôt.
				creation.signaler(envoye);
				void loadContacts();
				return;
			}
			if (isApiError(err)) {
				// Le déclencheur est le CODE, jamais le statut : les autres 409 (IDE, numéro de client,
				// contact archivé) gardent leur message, sans relecture.
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT' && sent) {
					await resolveEditConflict(sent, seq);
				} else if (err.code === 'IDE_ALREADY_EXISTS') {
					formError = i18nMsg('contact-error-ide-duplicate', 'Un contact avec ce numéro IDE existe déjà');
					// L'avertissement PRÉVENTIF s'efface quand `formError` prend le
					// relais. ⚠️ Ce n'est PAS « la même phrase à deux endroits », comme
					// le disait la rédaction précédente : les deux libellés sont
					// distincts (`contact-error-ide-duplicate` contre
					// `contact-duplicate-ide-active`). C'est une redondance de PROPOS —
					// le refus du serveur, définitif, remplace l'avertissement
					// préventif, devenu sans objet. Précision apportée en passe 2 de
					// revue de code.
					ideHolder = null;
					notifyError(formError);
				} else if (err.code === 'CONTACT_CLIENT_HAS_INVOICES') {
					// Écran périmé : le serveur reste maître (72-6a, D7). On recoche, on grise,
					// on garde le reste de la saisie, on recharge la liste.
					const details = err.details as { invoiceCount?: number } | undefined;
					lockedInvoiceCount = details?.invoiceCount ?? 1;
					formIsClient = true;
					formError = '';
					notifyError(err.message);
					await loadContacts();
				} else if (err.code === 'CLIENT_NUMBER_ALREADY_EXISTS') {
					formError = i18nMsg(
						'contact-error-client-number-duplicate',
						'Un contact avec ce numéro de client existe déjà'
					);
					notifyError(formError);
				} else if (
					err.code === 'CONTACT_VAT_NUMBER_INVALID' &&
					(err.details as { field?: string } | undefined)?.field === 'vatNumber'
				) {
					// Story 85-4b (AC-9, AC-11) : sous le champ (`details.field`), message du serveur.
					vatNumberError = err.message;
					vatNumberErrorFor = formVatNumber;
					document.getElementById('form-vat-number')?.focus();
				} else {
					formError = err.message;
					notifyError(err.message);
				}
			} else {
				formError = i18nMsg('error-unexpected', 'Erreur inattendue.');
				notifyError(formError);
			}
		} finally {
			// Un envoi périmé ne dégrise pas le bouton d'un formulaire ouvert depuis
			// (`changerDeFormulaire` l'a déjà remis à zéro).
			if (seq === editSeq) formSubmitting = false;
		}
	}

	/** *Relire* (118-3) : cherche de nouveau le contact, et relit la liste pour qu'il y paraisse. */
	function relireCreation() {
		void creation.relire();
		void loadContacts();
	}

	/** Ce que le formulaire porte à l'instant, sous la forme de la source (Story 99-1). */
	function formSource(): ContactEditSource {
		const personne = formContactType === 'Personne';
		return {
			contactType: formContactType,
			name: personne ? '' : formName.trim(),
			firstName: personne ? formFirstName.trim() : '',
			lastName: personne ? formLastName.trim() : '',
			isClient: formIsClient,
			isSupplier: formIsSupplier,
			email: formEmail.trim(),
			phone: formPhone.trim(),
			street: formStreet.trim(),
			building: formBuilding.trim(),
			postalCode: formPostalCode.trim(),
			city: formCity.trim(),
			country: formCountry,
			ideNumber: formIde,
			// Story 85-11 (AC-15) : la saisie, comparée par `normalizeVatNumber`.
			vatNumber: formVatNumber,
			clientNumber: formClientNumber.trim(),
			paymentTermsDays: formPaymentTermsDays.trim(),
			paymentTerms: formPaymentTerms.trim(),
			language: formLanguage,
			salutation: personne ? formSalutation : ''
		};
	}

	/** Un champ non touché adopte la valeur relue (fusion à trois voies de la 34-6). */
	function adoptStoredField(field: ContactConflictField, src: ContactEditSource) {
		switch (field) {
			case 'contactType':
				formContactType = src.contactType;
				break;
			case 'name':
				formName = src.name;
				break;
			case 'firstName':
				formFirstName = src.firstName;
				break;
			case 'lastName':
				formLastName = src.lastName;
				break;
			case 'isClient':
				formIsClient = src.isClient;
				break;
			case 'isSupplier':
				formIsSupplier = src.isSupplier;
				break;
			case 'email':
				formEmail = src.email;
				break;
			case 'phone':
				formPhone = src.phone;
				break;
			case 'street':
				formStreet = src.street;
				break;
			case 'building':
				formBuilding = src.building;
				break;
			case 'postalCode':
				formPostalCode = src.postalCode;
				break;
			case 'city':
				formCity = src.city;
				break;
			case 'country':
				formCountry = src.country;
				break;
			case 'ideNumber':
				formIde = formatIdeNumber(src.ideNumber);
				break;
			case 'vatNumber':
				// Story 85-11 (AC-15) : le numéro relu, affiché comme au chargement du contact.
				formVatNumber = formatVatNumber(src.vatNumber, i18nLocale());
				break;
			case 'clientNumber':
				formClientNumber = src.clientNumber;
				break;
			case 'paymentCondition':
				// Le délai et le texte changent ENSEMBLE : un seul champ comparé.
				formPaymentTermsDays = src.paymentTermsDays;
				formPaymentTerms = src.paymentTerms;
				break;
			case 'language':
				formLanguage = src.language;
				break;
			case 'salutation':
				formSalutation = src.salutation === '' ? 'Neutre' : src.salutation;
				break;
			default: {
				// Garde d'exhaustivité : un champ ajouté à `CONTACT_CONFLICT_FIELDS` sans son `case` ne compile plus.
				const unhandled: never = field;
				return unhandled;
			}
		}
	}

	/** Ce que l'écran montre d'une valeur relue : jamais un code, `true`, ni l'IDE sans ses points. */
	function conflictDisplayValues(src: ContactEditSource): Record<ContactConflictField, string> {
		const values = contactConflictValues(src);
		const yesNo = (b: boolean) =>
			b ? i18nMsg('contact-conflict-yes', 'oui') : i18nMsg('contact-conflict-no', 'non');
		const days = Number(src.paymentTermsDays);
		return {
			...values,
			contactType:
				src.contactType === 'Personne'
					? i18nMsg('contact-type-personne', 'Personne')
					: i18nMsg('contact-type-entreprise', 'Entreprise'),
			isClient: yesNo(src.isClient),
			isSupplier: yesNo(src.isSupplier),
			ideNumber: formatIdeNumber(src.ideNumber),
			// Story 85-11 (AC-15) : mise en forme suisse pour un numéro `CHE…`, tel quel sinon.
			vatNumber: formatVatNumber(src.vatNumber, i18nLocale()),
			paymentCondition:
				src.paymentTermsDays.trim() !== ''
					? days === 1
						? i18nMsg('contact-conflict-days-one', '1 jour')
						: i18nMsg('contact-conflict-days', '{ $days } jours', { days })
					: src.paymentTerms.trim(),
			language:
				src.language === ''
					? i18nMsg('contact-form-language-inherited', "Héritée (langue de l'instance)")
					: src.language,
			salutation:
				src.salutation === 'Monsieur'
					? i18nMsg('contact-salutation-monsieur', 'Monsieur')
					: src.salutation === 'Madame'
						? i18nMsg('contact-salutation-madame', 'Madame')
						: src.salutation === 'Neutre'
							? i18nMsg('contact-salutation-neutre', 'Neutre')
							: ''
		};
	}

	/**
	 * Story 99-1 (#1370) — après un `409 OPTIMISTIC_LOCK_CONFLICT` à la MODIFICATION : le
	 * formulaire reste ouvert avec la saisie, le contact est relu (`getContact`), puis jugé champ
	 * par champ avec la règle de la 34-6 (`companyEditConflict`). **Rien n'est renvoyé** : le clic
	 * suivant part avec la version fraîche, une fois les valeurs montrées (motif de
	 * `bank-accounts/+page.svelte`, `resolveEditConflict`, 73-1a).
	 *
	 * Le jeton `seq` et l'identifiant du contact sont revérifiés après chaque attente : une
	 * réponse partie d'un autre formulaire ne s'applique pas. La version s'adopte par
	 * `editing = fresh` (le contact relu), jamais par mutation de la ligne de la liste.
	 */
	async function resolveEditConflict(sent: ContactResponse, seq: number) {
		const current = () => seq === editSeq && formOpen && editing?.id === sent.id;
		if (!current()) return;
		let fresh: ContactResponse;
		try {
			// `retry: false` : un échec de relecture s'affiche tout de suite, sans ~14 s de rejeu (motif de la 34-8).
			fresh = await getContact(sent.id, { retry: false });
		} catch {
			// Relecture impossible : la saisie et la version restent, le clic suivant reçoit un nouveau 409.
			if (current()) editConflict = { notice: null, refusal: 'reload-failed', storedDays: false };
			return;
		}
		if (!current() || formBase === null) return;

		const storedSource = contactEditSourceOf(fresh);
		const stored = contactConflictValues(storedSource);
		// La saisie se lit APRÈS la relecture : ce que l'utilisateur a tapé pendant l'attente compte.
		const conflict = companyEditConflict(
			formBase,
			stored,
			contactConflictValues(formSource()),
			CONTACT_CONFLICT_FIELDS,
			CONTACT_CONFLICT_NORMALIZERS
		);
		if (conflict.kind === 'already-saved') {
			formOpen = false;
			editing = null;
			notifySuccess(
				i18nMsg('contact-conflict-already-saved', 'Ces valeurs étaient déjà enregistrées.')
			);
			await loadContacts();
			return;
		}
		if (stored.contactType !== formBase.contactType) {
			// Le type a changé ailleurs : pas de fusion, un refus simple (la saisie reste).
			editConflict = { notice: null, refusal: 'type-changed', storedDays: false };
			await loadContacts();
			return;
		}
		// La copie et la version prennent les valeurs relues ensemble : un second 409 se juge
		// contre elles, et les champs repris ne passent pas pour « touchés ».
		formBase = stored;
		editing = fresh;
		for (const field of conflict.merged) adoptStoredField(field, storedSource);
		// 72-6a : une facture a pu être validée entre-temps. Même geste que sur
		// `409 CONTACT_CLIENT_HAS_INVOICES` : la case se recoche et se grise.
		lockedInvoiceCount = fresh.clientInvoiceCount ?? 0;
		if (isClientLocked) formIsClient = true;
		if (conflict.merged.includes('country')) {
			unknownCountryCode = fresh.addressCountryKnown === false ? formCountry : null;
		}
		editConflict = {
			notice: conflictNotice(conflict, conflictDisplayValues(storedSource)),
			refusal: null,
			storedDays: storedSource.paymentTermsDays.trim() !== ''
		};
		await loadContacts();
	}

	// --- Archive handlers ---
	function openArchive(c: ContactResponse) {
		archiveTarget = c;
		archiveOpen = true;
	}

	async function confirmArchive() {
		if (!archiveTarget) return;
		archiveSubmitting = true;
		try {
			await archiveContact(archiveTarget.id, { version: archiveTarget.version });
			notifySuccess(i18nMsg('contact-archived-success', 'Contact archivé'));
			archiveOpen = false;
			archiveTarget = null;
			await loadContacts();
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					archiveOpen = false;
					conflictOpen = true;
				} else if (err.code === 'ILLEGAL_STATE_TRANSITION') {
					archiveOpen = false;
					archiveTarget = null;
					notifyError(i18nMsg('contact-error-archived-no-modify', 'Contact archivé — modification interdite'));
					await loadContacts();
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

	// --- Réactivation d'un contact archivé (#2304) ---
	/** Le contact en cours de réactivation ; tous les boutons *Réactiver* sont alors inactifs. */
	let reactivatingId = $state<number | null>(null);

	/**
	 * Place le focus sur le premier élément trouvé, **seulement s'il est perdu** : une frappe
	 * de l'utilisateur, revenu entre-temps dans un champ, activerait *Modifier* ou *Nouveau
	 * contact*, qui remplacent la saisie du formulaire ouvert sans demander.
	 */
	async function restoreLostFocus(...selectors: string[]) {
		await tick();
		const current = document.activeElement;
		if (current && current !== document.body) return;
		for (const selector of selectors) {
			const target = document.querySelector<HTMLElement>(selector);
			if (target) {
				target.focus();
				return;
			}
		}
	}

	/** L'avertissement IDE d'un formulaire ouvert nomme un porteur dont l'état a pu changer. */
	function refreshIdeWarning() {
		if (formOpen) void runIdeProbe();
	}

	/** Sans confirmation : le geste se défait en archivant. */
	async function reactivate(c: ContactResponse) {
		if (reactivatingId !== null) return;
		reactivatingId = c.id;
		try {
			await reactivateContact(c.id, { version: c.version });
		} catch (err) {
			reactivatingId = null;
			if (isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				conflictOpen = true;
				return;
			}
			notifyError(isApiError(err) ? err.message : i18nMsg('error-unexpected', 'Erreur inattendue.'));
			await restoreLostFocus(`[data-testid="contact-reactivate"][data-contact-id="${c.id}"]`);
			return;
		}
		notifySuccess(
			i18nMsg('contact-reactivated-success', 'Contact « { $name } » réactivé', { name: c.name })
		);
		refreshIdeWarning();
		await loadContacts();
		reactivatingId = null;
		await restoreLostFocus(
			`[data-testid="contact-edit"][data-contact-id="${c.id}"]`,
			'[data-testid="contact-new"]'
		);
	}

	// --- Conflict reload (archivage et réactivation) ---
	async function reloadAfterConflict() {
		conflictOpen = false;
		refreshIdeWarning();
		await loadContacts();
	}

	// --- Pagination helpers ---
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
	<title>{i18nMsg('contacts-page-title', "Carnet d'adresses")} — Kesh</title>
</svelte:head>

<div class="container mx-auto py-6">
	<div class="flex items-center justify-between mb-6">
		<h1 class="text-2xl font-bold">{i18nMsg('contacts-page-title', "Carnet d'adresses")}</h1>
		{#if canWrite}
			<Button onclick={openCreate} data-testid="contact-new">
				<Plus class="w-4 h-4 mr-2" />
				{i18nMsg('contact-list-new', 'Nouveau contact')}
			</Button>
		{/if}
	</div>

	{#if formOpen}
		<PagePanel
			title={editing
				? i18nMsg('contact-form-edit-title', 'Modifier le contact')
				: i18nMsg('contact-form-create-title', 'Nouveau contact')}
			testid="contact-form-panel"
			onclose={() => (formOpen = false)}
		>
			{@render formulaireContact()}
		</PagePanel>
	{/if}

	<!-- Filtres -->
	<div class="flex flex-wrap gap-3 mb-4 items-end">
		<div class="flex-1 min-w-[200px]">
			<label for="filter-search" class="text-xs mb-1 block">
				{i18nMsg(
					'contact-filter-search-placeholder',
					'Rechercher par nom, email, n° client ou IDE sans séparateurs…'
				)}
			</label>
			<div class="relative">
				<Search class="absolute left-2 top-2.5 w-4 h-4 text-muted-foreground" />
				<Input
					id="filter-search"
					type="search"
					bind:value={search}
					oninput={onSearchInput}
					placeholder={i18nMsg('contact-filter-search-placeholder', 'Rechercher…')}
					class="pl-8"
				/>
			</div>
		</div>

		<div>
			<label for="filter-type" class="text-xs mb-1 block">{i18nMsg('contact-form-type', 'Type')}</label>
			<select
				id="filter-type"
				bind:value={filterType}
				onchange={() => (offset = 0)}
				class="h-9 rounded-md border border-input bg-background px-3 text-sm"
			>
				<option value="">{i18nMsg('contact-filter-type-all', 'Tous les types')}</option>
				{#each CONTACT_TYPES as t (t)}
					<option value={t}>
						{i18nMsg(
							t === 'Personne' ? 'contact-type-personne' : 'contact-type-entreprise',
							t
						)}
					</option>
				{/each}
			</select>
		</div>

		<div>
			<label for="filter-is-client" class="text-xs mb-1 block">{i18nMsg('contact-form-is-client', 'Client')}</label>
			<select
				id="filter-is-client"
				bind:value={filterIsClient}
				onchange={() => (offset = 0)}
				class="h-9 rounded-md border border-input bg-background px-3 text-sm"
			>
				<option value="">—</option>
				<option value="true">{i18nMsg('contact-form-is-client', 'Client')}</option>
				<option value="false">{i18nMsg('contact-filter-no', 'Non')}</option>
			</select>
		</div>

		<div>
			<label for="filter-is-supplier" class="text-xs mb-1 block">{i18nMsg('contact-form-is-supplier', 'Fournisseur')}</label>
			<select
				id="filter-is-supplier"
				bind:value={filterIsSupplier}
				onchange={() => (offset = 0)}
				class="h-9 rounded-md border border-input bg-background px-3 text-sm"
			>
				<option value="">—</option>
				<option value="true">{i18nMsg('contact-form-is-supplier', 'Fournisseur')}</option>
				<option value="false">{i18nMsg('contact-filter-no', 'Non')}</option>
			</select>
		</div>

		<label class="flex items-center gap-2 text-sm pb-2">
			<input
				type="checkbox"
				bind:checked={includeArchived}
				data-testid="contact-filter-archived"
				onchange={() => (offset = 0)}
				class="w-4 h-4"
			/>
			{i18nMsg('contact-filter-archived', 'Inclure archivés')}
		</label>

		<Button variant="outline" size="sm" onclick={resetFilters}>{i18nMsg('contact-filter-reset', 'Réinitialiser')}</Button>
	</div>

	{#if loadError}
	<!-- Story 105-2 (#2122, charte TA7) : une erreur de chargement n'est jamais une liste vide. -->
	<Notice tone="erreur" data-testid="contact-list-load-error">
		{loadError}
		{#snippet action()}
			<Button
				variant="outline"
				size="sm"
				data-testid="contact-list-retry"
				onclick={() => loadContacts()}
			>
				{i18nMsg('contact-list-retry', 'Réessayer')}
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
						<button
							type="button"
							class="font-medium hover:underline"
							onclick={() => toggleSort('Name')}
						>
							{i18nMsg('contact-col-name', 'Nom')}
							{#if sortBy === 'Name'}
								<span aria-label={sortDirection === 'Asc' ? 'tri ascendant' : 'tri descendant'}>
									{sortDirection === 'Asc' ? '↑' : '↓'}
								</span>
							{/if}
						</button>
					</th>
					<th class="text-left px-3 py-2">{i18nMsg('contact-col-type', 'Type')}</th>
					<th class="text-left px-3 py-2">{i18nMsg('contact-col-flags', 'Rôles')}</th>
					<th class="text-left px-3 py-2">{i18nMsg('contact-col-ide', 'IDE')}</th>
					<th class="text-left px-3 py-2">{i18nMsg('contact-col-email', 'Email')}</th>
					{#if canWrite}
						<th class="text-right px-3 py-2">{i18nMsg('contact-col-actions', 'Actions')}</th>
					{/if}
				</tr>
			</thead>
			<tbody>
				{#if loading}
					<tr><td colspan={colonnes} class="text-center py-8 text-muted-foreground">…</td></tr>
				{:else if contacts.length === 0}
					<tr>
						<td colspan={colonnes} class="text-center py-8 text-muted-foreground" data-testid="contact-empty-row">
							{canWrite
								? i18nMsg(
										'contact-empty-list',
										"Aucun contact. Créez votre premier contact avec le bouton « Nouveau contact »."
									)
								: i18nMsg('common-empty', 'Aucun élément trouvé.')}
						</td>
					</tr>
				{:else}
					{#each contacts as c (c.id)}
						<!-- #2304 : la cellule des actions n'est pas estompée, *Réactiver* paraîtrait inactif. -->
						<tr class={c.active ? 'border-t' : 'border-t [&>td:not([data-actions])]:opacity-60'}>
							<td class="px-3 py-2">{c.name}</td>
							<td class="px-3 py-2">
								{i18nMsg(
									c.contactType === 'Personne'
										? 'contact-type-personne'
										: 'contact-type-entreprise',
									c.contactType
								)}
							</td>
							<td class="px-3 py-2">
								<div class="flex gap-1">
									{#if c.isClient}
										<span
											class="inline-block px-2 py-0.5 rounded text-xs bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-200"
										>
											{i18nMsg('contact-form-is-client', 'Client')}
										</span>
									{/if}
									{#if c.isSupplier}
										<span
											class="inline-block px-2 py-0.5 rounded text-xs bg-blue-100 text-blue-800 dark:bg-blue-900 dark:text-blue-200"
										>
											{i18nMsg('contact-form-is-supplier', 'Fournisseur')}
										</span>
									{/if}
								</div>
							</td>
							<td class="px-3 py-2 font-mono text-xs">{formatIdeNumber(c.ideNumber)}</td>
							<td class="px-3 py-2">{c.email ?? ''}</td>
							{#if canWrite}
								<td class="px-3 py-2 text-right" data-actions>
									{#if c.active}
										<Button
											variant="ghost"
											size="sm"
											onclick={() => openEdit(c)}
											data-testid="contact-edit"
											data-contact-id={c.id}
											aria-label={i18nMsg('contact-list-edit', 'Modifier')}
										>
											<Pencil class="w-4 h-4" />
										</Button>
										<Button
											variant="ghost"
											size="sm"
											onclick={() => openArchive(c)}
											data-testid="contact-archive"
											aria-label={i18nMsg('contact-list-archive', 'Archiver')}
										>
											<Archive class="w-4 h-4" />
										</Button>
									{:else}
										<Button
											variant="ghost"
											size="sm"
											onclick={() => reactivate(c)}
											disabled={reactivatingId !== null}
											data-testid="contact-reactivate"
											data-contact-id={c.id}
											aria-label={i18nMsg('contact-list-reactivate-aria', 'Réactiver { $name }', {
												name: c.name
											})}
										>
											{i18nMsg('contact-list-reactivate', 'Réactiver')}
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
			{i18nMsg('common-pagination-range', '{ $from }–{ $to } sur { $total }', { from: pageStart, to: pageEnd, total })}
		</div>
		<div class="flex gap-2">
			<Button variant="outline" size="sm" disabled={!canPrev} onclick={prevPage}>{i18nMsg('common-previous', 'Précédent')}</Button>
			<Button variant="outline" size="sm" disabled={!canNext} onclick={nextPage}>{i18nMsg('common-next', 'Suivant')}</Button>
		</div>
	</div>
	{/if}
</div>

<!-- Story 85-4b (AC-19, C-4b-13) — le formulaire du contact, rendu par le panneau de la page
     (`PagePanel`, au-dessus de la liste) et non plus dans une fenêtre qui défile : mêmes champs,
     mêmes gardes, même `<form>` et même bouton `type="submit"`. -->
{#snippet formulaireContact()}
		<form
			class="space-y-3"
			onsubmit={(e) => {
				e.preventDefault();
				submitForm();
			}}
		>
			<!-- Story 99-2 : deux colonnes dès 768 px d'écran (`md:`), une en dessous. L'ordre de lecture
			     et de tabulation est celui du DOM (ni `order-*` ni `tabindex`) : toute la colonne de
			     gauche, puis toute celle de droite, puis les blocs sous les colonnes. -->
			<div class="grid grid-cols-1 gap-x-6 gap-y-3 md:grid-cols-2">
			<div class="min-w-0 space-y-3" data-testid="contact-form-col-identity">
			<div>
				<label for="form-type">{i18nMsg('contact-form-type', 'Type')}</label>
				<select
					id="form-type"
					bind:value={formContactType}
					onchange={scheduleNameProbe}
					class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
				>
					{#each CONTACT_TYPES as t (t)}
						<option value={t}>
							{i18nMsg(
								t === 'Personne' ? 'contact-type-personne' : 'contact-type-entreprise',
								t
							)}
						</option>
					{/each}
				</select>
				{@render conflictLine('contactType')}
			</div>

			{#if formContactType === 'Personne'}
				<!-- Story 48-15 (#1334) : ni ces deux champs ni ceux de l'adresse, de la raison
				     sociale, du numéro de client, du délai et des conditions de paiement n'ont de
				     `maxlength` : il coupait en silence un texte collé. Le serveur refuse ce qui
				     dépasse la colonne et le dit (`formError`), la saisie reste. -->
				<div class="grid grid-cols-2 gap-3">
					<div>
						<label for="form-firstname">{i18nMsg('field-first-name', 'Prénom')} *</label>
						<Input
							id="form-firstname"
							type="text"
							bind:value={formFirstName}
							oninput={scheduleNameProbe}
							aria-invalid={!!nameTooLongMsg}
							aria-describedby={nameTooLongMsg ? 'form-name-error' : undefined}
						/>
						{@render conflictLine('firstName')}
					</div>
					<div>
						<label for="form-lastname">{i18nMsg('field-last-name', 'Nom')} *</label>
						<Input
							id="form-lastname"
							type="text"
							bind:value={formLastName}
							oninput={scheduleNameProbe}
							aria-invalid={!!nameTooLongMsg}
							aria-describedby={nameTooLongMsg ? 'form-name-error' : undefined}
						/>
						{@render conflictLine('lastName')}
					</div>
					{#if nameTooLongMsg}
						<div class="col-span-2">{@render nameTooLongLine()}</div>
					{/if}
				</div>
				<div>
					<label for="form-salutation">{i18nMsg('contact-form-salutation', 'Civilité')}</label>
					<select
						id="form-salutation"
						bind:value={formSalutation}
						class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
					>
						<option value="Neutre">{i18nMsg('contact-salutation-neutre', 'Neutre')}</option>
						<option value="Monsieur">{i18nMsg('contact-salutation-monsieur', 'Monsieur')}</option>
						<option value="Madame">{i18nMsg('contact-salutation-madame', 'Madame')}</option>
					</select>
					{@render conflictLine('salutation')}
				</div>
			{:else}
				<div>
					<label for="form-name">{i18nMsg('contact-form-name', 'Raison sociale')} *</label>
					<Input
						id="form-name"
						type="text"
						bind:value={formName}
						oninput={scheduleNameProbe}
						aria-invalid={!!nameTooLongMsg}
						aria-describedby={nameTooLongMsg ? 'form-name-error' : undefined}
					/>
					{@render nameTooLongLine()}
					{@render conflictLine('name')}
				</div>
			{/if}

			<!--
				Zone « nom proche » (Story 22-2b, D-b11). Elle vit HORS des deux branches
				du `{#if formContactType === 'Personne'}` : logée dans l'une d'elles, elle
				serait DÉMONTÉE à chaque bascule de type — donc ni permanente, ni annoncée
				par `aria-live`. Toujours dans le DOM, contenu vide quand rien à dire.
			-->
			<div aria-live="polite" data-testid="contact-duplicate-nearby">
				{#if proches.length > 0}
					<div class="rounded-md border border-amber-300 bg-amber-50 p-2 text-sm">
						<p class="font-medium text-amber-900">
							{i18nMsg(
								'contact-duplicate-heading',
								'Contacts déjà enregistrés qui pourraient correspondre'
							)}
						</p>
						<ul class="mt-1 space-y-0.5">
							{#each proches as p, i (p.id)}
								<li class="text-amber-900">
									<span class="font-medium">{p.name}</span>
									<span class="text-xs text-amber-800">{descriptions[i]}</span>
								</li>
							{/each}
						</ul>
						{#if autres > 0}
							<p class="mt-1 text-xs text-amber-800">
								{autres === 1
									? i18nMsg('contact-duplicate-others-count-one', 'et 1 autre')
									: i18nMsg('contact-duplicate-others-count', 'et { $count } autres', {
											count: autres
										})}
							</p>
						{/if}
					</div>
				{/if}
			</div>

			<div class="flex gap-4">
				<label class="flex items-center gap-2">
					<input
						type="checkbox"
						bind:checked={formIsClient}
						disabled={isClientLocked}
						aria-describedby={isClientLocked ? 'contact-form-is-client-locked-hint' : undefined}
						data-testid="contact-form-is-client"
						class="w-4 h-4"
					/>
					{i18nMsg('contact-form-is-client', 'Client')}
				</label>
				<label class="flex items-center gap-2">
					<input type="checkbox" bind:checked={formIsSupplier} class="w-4 h-4" data-testid="contact-form-is-supplier" />
					{i18nMsg('contact-form-is-supplier', 'Fournisseur')}
				</label>
			</div>
			{@render conflictLine('isClient')}
			{@render conflictLine('isSupplier')}
			{#if isClientLocked}
				<p
					id="contact-form-is-client-locked-hint"
					data-testid="contact-form-is-client-locked-hint"
					class="text-xs text-muted-foreground -mt-2"
				>
					{lockedInvoiceCount === 1
						? i18nMsg(
								'contact-form-is-client-locked-hint-one',
								'Ce contact a 1 facture émise : il reste client.'
							)
						: i18nMsg(
								'contact-form-is-client-locked-hint',
								'Ce contact a { $count } factures émises : il reste client.',
								{ count: lockedInvoiceCount }
							)}
				</p>
			{/if}

			<div>
				<label for="form-ide">{i18nMsg('contact-form-ide', 'Numéro IDE (CHE)')}</label>
				<Input
						id="form-ide"
						type="text"
						bind:value={formIde}
						oninput={scheduleIdeProbe}
						placeholder="CHE-123.456.789"
					/>
				{@render conflictLine('ideNumber')}
				<!--
					Signal FRANC (D-b2), sous le champ qui le déclenche : le dialogue défile
					en interne, un avertissement rendu en bas serait hors écran pour qui tape
					ici. Toujours dans le DOM pour qu'`aria-live` fonctionne.
				-->
				<div aria-live="polite" data-testid="contact-duplicate-ide">
					{#if ideHolder}
						<p class="mt-1 rounded-md border border-red-300 bg-red-50 p-2 text-sm text-red-900">
							{ideHolder.active
								? i18nMsg(
										'contact-duplicate-ide-active',
										'Ce numéro IDE est déjà porté par { $name }.',
										{ name: ideHolder.name }
									)
								: i18nMsg(
										'contact-duplicate-ide-archived',
										'Ce numéro IDE est déjà porté par { $name }, qui est archivé : l’enregistrement sera refusé. Réactivez plutôt ce contact depuis la liste, avec « Inclure archivés ».',
										{ name: ideHolder.name }
									)}
						</p>
					{/if}
				</div>
				<p class="text-xs text-muted-foreground mt-1">
					{i18nMsg('contact-form-ide-help', 'Format : CHE-123.456.789')}
				</p>
			</div>

			<!-- Story 85-4b (AC-11) — le numéro TVA, à côté de l'IDE : envoyé toujours (remplacement
			     complet), le refus `CONTACT_VAT_NUMBER_INVALID` sous le champ. -->
			<div>
				<!-- Charte FO2 : le champ facultatif le dit à son libellé (revue P1, M3). -->
				<label for="form-vat-number">{i18nMsg('contact-form-vat-number', 'Numéro TVA (facultatif)')}</label>
				<Input
					id="form-vat-number"
					type="text"
					bind:value={formVatNumber}
					data-testid="contact-form-vat-number"
					class={vatNumberErrorShown ? 'border-destructive' : undefined}
					aria-invalid={!!vatNumberErrorShown}
					aria-describedby={vatNumberErrorShown
						? 'form-vat-number-error form-vat-number-help'
						: 'form-vat-number-help'}
				/>
				{@render conflictLine('vatNumber')}
				{#if vatNumberErrorShown}
					<p
						id="form-vat-number-error"
						class="mt-1 text-xs text-destructive"
						role="alert"
						data-testid="contact-form-vat-number-error"
					>
						{vatNumberErrorShown}
					</p>
				{/if}
				<p id="form-vat-number-help" class="text-xs text-muted-foreground mt-1">
					{i18nMsg(
						'contact-form-vat-number-help',
						'Numéro d’un autre pays, ou numéro TVA suisse complet (CHE-123.456.789 TVA).'
					)}
				</p>
			</div>

			<div>
				<label for="form-email">{i18nMsg('contact-form-email', 'Email')}</label>
				<!-- #1336 (0.20.0) : ni l'e-mail ni le téléphone n'ont de `maxlength`, qui coupait en
				     silence un texte collé. Le serveur refuse au-delà de 320 et 50 caractères et le dit
				     (`formError`), la saisie reste. -->
				<Input id="form-email" type="email" bind:value={formEmail} />
				{@render conflictLine('email')}
			</div>

			<div>
				<label for="form-phone">{i18nMsg('contact-form-phone', 'Téléphone')}</label>
				<Input id="form-phone" type="tel" bind:value={formPhone} />
				{@render conflictLine('phone')}
			</div>

			<div>
				<label for="form-language">
					{i18nMsg('contact-form-language', 'Langue de correspondance')}
				</label>
				<select
					id="form-language"
					bind:value={formLanguage}
					class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
				>
					<option value="">
						{i18nMsg('contact-form-language-inherited', "Héritée (langue de l'instance)")}
					</option>
					<option value="FR">FR</option>
					<option value="DE">DE</option>
					<option value="IT">IT</option>
					<option value="EN">EN</option>
				</select>
				{@render conflictLine('language')}
			</div>

			</div>
			<div class="min-w-0 space-y-3" data-testid="contact-form-col-address">
			<fieldset class="rounded-md border border-input p-3">
				<legend class="px-1 text-sm font-medium">{i18nMsg('field-address', 'Adresse')}</legend>
				<div class="grid grid-cols-3 gap-3">
					<div class="col-span-2">
						<label for="form-street" class="text-xs text-muted-foreground">{i18nMsg('field-street', 'Rue')}</label>
						<Input id="form-street" type="text" bind:value={formStreet} />
						{@render conflictLine('street')}
					</div>
					<div>
						<label for="form-building" class="text-xs text-muted-foreground">{i18nMsg('field-building', 'N°')}</label>
						<Input id="form-building" type="text" bind:value={formBuilding} />
						{@render conflictLine('building')}
					</div>
					<div>
						<label for="form-npa" class="text-xs text-muted-foreground">{i18nMsg('field-postal-code', 'NPA')}</label>
						<Input id="form-npa" type="text" bind:value={formPostalCode} />
						{@render conflictLine('postalCode')}
					</div>
					<div class="col-span-2">
						<label for="form-city" class="text-xs text-muted-foreground">{i18nMsg('field-city', 'Localité')}</label>
						<Input id="form-city" type="text" bind:value={formCity} />
						{@render conflictLine('city')}
					</div>
					<div>
						<label for="form-country" class="text-xs text-muted-foreground">{i18nMsg('field-country', 'Pays')}</label>
						<Input id="form-country" type="text" bind:value={formCountry} placeholder="CH" />
						{@render conflictLine('country')}
					</div>
					{#if countryUnknownNotice}
						<p class="col-span-3 text-xs text-warning" data-testid="contact-country-unknown">
							{i18nMsg(
								'contacts-country-unknown',
								'Le code pays « { $code } » n’est pas un code ISO connu : la QR-facture de ce contact ne pourra pas être produite. Corrigez-le (CH, FR, DE…) ; les autres champs s’enregistrent sans y toucher.',
								{ code: unknownCountryCode ?? '' },
							)}
						</p>
					{/if}
				</div>
			</fieldset>

			<div>
				<label for="form-client-number">
					{i18nMsg('contact-form-client-number', 'Numéro de client')}
				</label>
				<Input
					id="form-client-number"
					type="text"
					bind:value={formClientNumber}
					placeholder="CLI-2026-00042"
				/>
				{@render conflictLine('clientNumber')}
				<p class="text-xs text-muted-foreground mt-1">
					{i18nMsg(
						'contact-form-client-number-hint',
						'Figure sur le PDF de facture, pour que votre client rapproche de son dossier fournisseur.'
					)}
				</p>
			</div>

			<div>
				<label for="form-payment-terms-days">
					{i18nMsg('contact-form-payment-terms-days', 'Délai de paiement (jours)')}
				</label>
				<Input
					id="form-payment-terms-days"
					type="text"
					inputmode="numeric"
					bind:value={formPaymentTermsDays}
					placeholder="30"
				/>
				{#if editConflict?.storedDays}
					{@render conflictLine('paymentCondition')}
				{/if}
				{#if paymentTermsDaysMsg}
					<p class="text-xs text-destructive mt-1" data-testid="contact-payment-terms-days-error">
						{paymentTermsDaysMsg}
					</p>
				{/if}
				<p class="text-xs text-muted-foreground mt-1">
					{i18nMsg(
						'contact-form-payment-terms-days-hint',
						"L'échéance des factures sera pré-calculée et le libellé des conditions généré automatiquement."
					)}
				</p>
			</div>

			<div>
				<label for="form-payment-terms">
					{i18nMsg('contact-form-payment-terms', 'Conditions de paiement')}
				</label>
				<Input
					id="form-payment-terms"
					type="text"
					bind:value={formPaymentTerms}
					disabled={paymentTermsDaysSet}
					placeholder={i18nMsg('contact-form-payment-terms-placeholder', 'ex. 30 jours net')}
				/>
				{#if !editConflict?.storedDays}
					{@render conflictLine('paymentCondition')}
				{/if}
				{#if paymentTermsDaysSet}
					<p class="text-xs text-muted-foreground mt-1">
						{i18nMsg(
							'contact-form-payment-terms-disabled-hint',
							'Libellé généré automatiquement depuis le délai de paiement.'
						)}
					</p>
				{/if}
			</div>

			</div>
			</div>

			{#if editing && formContactType === 'Entreprise'}
				<!-- #213 : personnes de contact (CRM) — uniquement sur une entreprise existante. -->
				<ContactPersonsManager contactId={editing.id} />
			{/if}

			<!-- Story 99-1 (#1370) — l'avis de bloc d'un conflit de version : il parle du contact. La
			     région vive existe dès l'ouverture, vide ; seul son contenu apparaît au conflit (une
			     région créée avec son texte n'est pas annoncée par tous les lecteurs d'écran). -->
			<div role="status" aria-live="polite" data-testid="contact-conflict-region">
				{#if editConflict && editConflict.refusal === null}
					<div class="space-y-1 text-xs text-warning" data-testid="contact-conflict-notice">
						{#if editConflict.notice === null}
							<p>
								{i18nMsg(
									'contact-conflict-reloaded',
									'Conflit de version : le contact a été relu, enregistrez de nouveau.'
								)}
							</p>
						{:else}
							{#if editConflict.notice.changed.length > 0}
								<p>
									{i18nMsg(
										'contact-conflict-will-replace',
										'Conflit de version : le contact a été modifié entre-temps. Enregistrer de nouveau remplacera les valeurs enregistrées indiquées sous les champs.'
									)}
								</p>
							{/if}
							{#if editConflict.notice.merged.length > 0}
								<p>
									{i18nMsg(
										'contact-conflict-merged',
										'Conflit de version : les champs que vous n’aviez pas modifiés ont repris la valeur enregistrée entre-temps. Vérifiez, puis enregistrez de nouveau.'
									)}
								</p>
							{/if}
						{/if}
					</div>
				{/if}
			</div>
			{#if editConflict?.refusal === 'reload-failed'}
				<p class="text-sm text-destructive" role="alert" data-testid="contact-conflict-reload-failed">
					{i18nMsg(
						'contact-conflict-reload-failed',
						'Conflit de version et relecture impossible — rechargez la page.'
					)}
				</p>
			{:else if editConflict?.refusal === 'type-changed'}
				<p class="text-sm text-destructive" role="alert" data-testid="contact-conflict-type-changed">
					{i18nMsg(
						'contact-conflict-type-changed',
						'Conflit de version : le type du contact (entreprise ou personne) a été modifié entre-temps, rien n’est repris. Rechargez la page, puis refaites votre modification.'
					)}
				</p>
			{/if}

			{#if formErrorShown}
				<!-- Story 48-15 : `data-testid` pour l'E2E (garde KF-043 : jamais un libellé traduit). -->
				<p class="text-sm text-destructive" data-testid="contact-form-error">{formErrorShown}</p>
			{/if}

			{#if creation.visible}
				<!-- 118-3 (#1358) : avertit, sans empêcher de créer de nouveau. -->
				<Notice tone="erreur" data-testid="contact-create-unknown">
					{creation.trouve
						? i18nMsg(
							'common-contact-create-unknown-found',
							'Kesh n’a pas confirmé la création. Un contact « { $name } » est enregistré (créé le { $date }) : vérifiez s’il s’agit du vôtre avant d’en créer un autre.',
							{ name: creation.trouve.name, date: formatSwissDateTime(creation.trouve.createdAt) }
						)
						: i18nMsg(
							'common-contact-create-unknown',
							'Kesh n’a pas confirmé la création : ce contact a peut-être été créé. Attendez une minute, puis cliquez sur « Relire » avant de le créer de nouveau.'
						)}
					{#snippet action()}
						<Button
							variant="outline"
							size="sm"
							disabled={creation.lecture}
							data-testid="contact-create-unknown-reread"
							onclick={relireCreation}
						>
							{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
						</Button>
					{/snippet}
				</Notice>
			{/if}

			<!-- #1349 (0.20.0) : pourquoi le bouton est grisé. Toujours dans le DOM (annoncée par
			     `aria-live`), vide quand rien ne bloque ; discrète : c'est une indication. -->
			<p
				data-testid="contact-form-blocked-reason"
				class="text-xs text-muted-foreground"
				aria-live="polite"
			>
				{blockedReason}
			</p>

			<div class="flex justify-end gap-2 pt-2">
				<Button
					type="button"
					variant="outline"
					onclick={() => (formOpen = false)}
					data-testid="contact-form-cancel"
				>
					{i18nMsg('contact-form-cancel', 'Annuler')}
				</Button>
				<Button
					type="submit"
					disabled={formSubmitting || !!formValidation}
					data-testid="contact-form-submit"
				>
					{editing
						? i18nMsg('contact-form-submit-edit', 'Enregistrer')
						: i18nMsg('contact-form-submit-create', 'Créer')}
				</Button>
			</div>
		</form>
{/snippet}

<!-- Archive confirm dialog -->
<Dialog.Root bind:open={archiveOpen}>
	<Dialog.Content class="max-w-sm">
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('contact-archive-confirm-title', 'Archiver le contact ?')}
			</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm text-muted-foreground">
			{i18nMsg(
				'contact-archive-confirm-body',
				"Le contact ne sera plus visible dans la liste par défaut. Vous pourrez toujours le consulter ou le réactiver en activant « Inclure archivés »."
			)}
		</p>
		<div class="flex justify-end gap-2 pt-4">
			<Button variant="outline" onclick={() => (archiveOpen = false)}>
				{i18nMsg('contact-archive-cancel', 'Annuler')}
			</Button>
			<Button variant="destructive" disabled={archiveSubmitting} onclick={confirmArchive}>
				{i18nMsg('contact-archive-confirm', 'Archiver')}
			</Button>
		</div>
	</Dialog.Content>
</Dialog.Root>

<!-- #2297 : le nom trop long, dit une fois sous le ou les champs du nom, qui le désignent. -->
{#snippet nameTooLongLine()}
	{#if nameTooLongMsg}
		<p id="form-name-error" class="text-xs text-destructive mt-1" data-testid="contact-name-too-long">
			{nameTooLongMsg}
		</p>
	{/if}
{/snippet}

{#snippet conflictLine(field: ContactConflictField)}
	<!-- Story 99-1 (#1370) — la ligne « Enregistré entre-temps » ou « Repris de l'enregistrement
	     entre-temps » sous un champ du formulaire de modification ; rien hors d'un conflit. -->
	<CompanyConflictNotice notice={editConflict?.notice ?? null} testid="contact-conflict" {field} />
{/snippet}

<!-- Version conflict dialog (archivage et réactivation, pattern Story 3.3) -->
<Dialog.Root bind:open={conflictOpen}>
	<Dialog.Content class="max-w-sm" data-testid="contact-conflict-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('contact-conflict-title', 'Conflit de version')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm text-muted-foreground">
			{i18nMsg(
				'contact-conflict-body',
				'Ce contact a été modifié ailleurs. Voulez-vous recharger la version actuelle ?'
			)}
		</p>
		<div class="flex justify-end pt-4">
			<Button onclick={reloadAfterConflict} data-testid="contact-conflict-reload">
				{i18nMsg('contact-conflict-reload', 'Recharger')}
			</Button>
		</div>
	</Dialog.Content>
</Dialog.Root>
