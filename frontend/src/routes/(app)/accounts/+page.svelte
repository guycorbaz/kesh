<script lang="ts">
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Select from '$lib/components/ui/select';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Notice } from '$lib/components/ui/notice';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { toast } from 'svelte-sonner';
	import { Plus, Pencil, Archive, RotateCcw, FolderTree, Snowflake, LockOpen, Printer, Download } from '@lucide/svelte';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		fetchAccounts,
		downloadAccountsExport,
		createAccount,
		updateAccount,
		archiveAccount,
		reactivateAccount,
		freezeAccount,
		unfreezeAccount,
	} from '$lib/features/accounts/accounts.api';
	import AccountFreezeDialog from '$lib/features/accounts/AccountFreezeDialog.svelte';
	import AccountUnfreezeDialog from '$lib/features/accounts/AccountUnfreezeDialog.svelte';
	import { canFreeze, canUnfreeze, freezeMarks } from '$lib/features/accounts/freeze';
	import { todayInZurich } from '$lib/shared/utils/local-date';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import type {
		FreezeAccountRequest,
		UnfreezeAccountRequest,
	} from '$lib/features/accounts/accounts.types';
	import {
		ACCOUNT_ROLES,
		accountRoleKey,
		readDesignatedSettings,
		readRetypeImpact,
		type AccountResponse,
		type AccountRole,
		type AccountType,
		type RetypeImpact,
	} from '$lib/features/accounts/accounts.types';
	import AccountCurrencyFields from '$lib/features/accounts/AccountCurrencyFields.svelte';
	import AccountMirrorField from '$lib/features/accounts/AccountMirrorField.svelte';
	import {
		mirrorFieldErrorOf,
		mirrorFieldForCreate,
		mirrorFieldForUpdate,
	} from '$lib/features/accounts/mirror';
	import AccountVatDefaultField from '$lib/features/accounts/AccountVatDefaultField.svelte';
	import {
		lectureDesCodes,
		vatDefaultFieldForCreate,
		vatDefaultFieldForUpdate,
		vatDefaultShown,
		type Lecture,
	} from '$lib/features/accounts/vat-default';
	import { isVatAccountRole } from '$lib/features/journal-entries/vat-lines';
	import { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';
	import { getVatSettings } from '$lib/features/vat-settings/vat-settings.api';
	import type { VatSettingsResponse } from '$lib/features/vat-settings/vat-settings.types';
	import {
		buildAccountTree,
		parentCandidates,
		parentFieldForUpdate,
	} from '$lib/features/accounts/account-options';
	import {
		currencyFieldsForCreate,
		currencyFieldsForUpdate,
		initialCurrencyForm,
		ownAccountsIncomplete,
		readFxAccountField,
		type AccountCurrencyForm,
		type FxAccountField,
	} from '$lib/features/accounts/fx-accounts';
	import { fetchCompanyCurrent } from '$lib/features/settings/settings.api';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import type { CompanyJson } from '$lib/features/settings/settings.types';

	const ACCOUNT_TYPES: AccountType[] = ['Asset', 'Liability', 'Revenue', 'Expense'];

	const TYPE_FALLBACK: Record<AccountType, string> = {
		Asset: 'Actif',
		Liability: 'Passif',
		Revenue: 'Produit',
		Expense: 'Charge',
	};

	/** Libellé traduit d'un type de compte (les clés FTL existaient déjà, inutilisées). */
	function typeLabel(t: AccountType): string {
		return i18nMsg(`account-type-${t.toLowerCase()}`, TYPE_FALLBACK[t]);
	}

	const ROLE_FALLBACK: Record<AccountRole, string> = {
		Receivable: 'Créances clients',
		DefaultRevenue: 'Produit par défaut',
		Payable: 'Dettes fournisseurs',
		VatRecoverable: 'Impôt préalable (TVA récupérable)',
		VatPayable: 'TVA due',
		VatSettlement: 'Décompte TVA',
		EquityCapital: 'Capital',
		EquityOther: 'Autres fonds propres',
		RetainedEarnings: 'Bénéfice/perte reporté',
		CurrentYearResult: "Résultat de l'exercice",
		VatPayableDeferred: 'TVA due sur créances ouvertes',
		VatRecoverableDeferred: 'Impôt préalable sur dettes ouvertes',
		ForeignVatPayable: 'TVA étrangère due',
		ForeignVatRecoverable: 'TVA étrangère récupérable',
	};

	/** Libellé traduit d'un rôle ; `null` → « Aucun ».
	 *
	 * Le repli sur `String(r)` couvre le déploiement mixte : un backend plus
	 * récent peut renvoyer un rôle que ce bundle ne connaît pas, et
	 * `ROLE_FALLBACK[r]` vaudrait alors `undefined` — la cellule afficherait
	 * littéralement « undefined ». Mieux vaut montrer la valeur brute.
	 */
	function roleLabel(r: AccountRole | null): string {
		if (!r) return i18nMsg('account-role-none', 'Aucun');
		return i18nMsg(accountRoleKey(r), ROLE_FALLBACK[r] ?? String(r));
	}

	/** Valeur sentinelle du sélecteur pour « aucun rôle » (Select n'aime pas null). */
	const NO_ROLE = '';

	// --- State ---
	// fx-filtre-comptes : exempté — le plan comptable : tous les comptes, en devise
	// compris.
	let accounts = $state<AccountResponse[]>([]);
	// 105-3 (#2120) : vrai dès l'ouverture, pour que l'écran ne dise jamais « Aucun élément trouvé » avant la
	// première lecture ; `loadError` : texte de l'avis de lecture, '' si aucune erreur.
	let loading = $state(true);
	let loadError = $state('');
	let showArchived = $state(false);

	// Create dialog
	let createOpen = $state(false);
	let createNumber = $state('');
	let createName = $state('');
	let createType = $state<AccountType>('Asset');
	let createParentId = $state('');
	let createRole = $state<string>(NO_ROLE);
	let createPostable = $state(true);
	// Story 47-2 — compte miroir : `''` = « Aucun » ; refus du serveur sous le champ.
	let createMirrorId = $state('');
	let createMirrorError = $state('');
	// Story 81-5b — code TVA par défaut : `null` = « Aucune » (identifiant numérique depuis 81-1d).
	let createVatDefault = $state<number | null>(null);
	let createSubmitting = $state(false);
	let createError = $state('');

	// Edit dialog
	let editOpen = $state(false);
	let editAccount = $state<AccountResponse | null>(null);
	let editName = $state('');
	let editType = $state<AccountType>('Asset');
	let editRole = $state<string>(NO_ROLE);
	let editPostable = $state(true);
	// Correctif `fix-api-parent-compte` — `''` = « Aucun » (racine).
	let editParentId = $state('');
	// Story 47-2 — compte miroir : `''` = « Aucun » ; refus du serveur sous le champ.
	let editMirrorId = $state('');
	let editMirrorError = $state('');
	// Story 81-5b — code TVA par défaut : `null` = « Aucune » ; posé à l'ouverture depuis le compte.
	let editVatDefault = $state<number | null>(null);
	let editSubmitting = $state(false);
	let editError = $state('');

	// Archive dialog
	let archiveOpen = $state(false);
	let archiveTarget = $state<AccountResponse | null>(null);
	let archiveSubmitting = $state(false);
	// Story 33-8 (#486) — les réglages qui désignent le compte, rendus par le 409 :
	// `null` tant que le serveur n'a rien signalé.
	let archiveDesignated = $state<string[] | null>(null);
	let archiveDesignatedMessage = $state('');
	// Story 47-2 (AC-3) — refus `ACCOUNT_IS_MIRROR` de l'archivage, affiché dans le
	// dialogue (le message du serveur nomme les sources et le remède) : rien à
	// confirmer, seul *Annuler* reste. Vide tant que le serveur n'a rien refusé.
	let archiveMirrorMessage = $state('');
	// Story 98-7 (#1893, C-6) — toute autre erreur de l'archivage, affichée dans le dialogue
	// (alerte en ligne) : un toast ne serait pas atteignable dialogue ouvert (modal : souris et
	// focus verrouillés). Les boutons restent ; effacée à l'ouverture (`openArchive`, qui remet
	// tout à zéro : le contenu du dialogue est démonté une fois fermé, aucun effacement à la
	// fermeture n'est donc nécessaire) et au début de chaque tentative. Le 409 de version
	// rejouerait le même conflit : le texte de l'alerte demande de recharger la page.
	let archiveErrorMessage = $state('');

	// Réactivation (Story 14-3a, #269) — action directe idempotente.
	//
	// Un `Set` et non un id unique : avec un scalaire, la réponse d'une première
	// réactivation remettait l'état à `null` alors qu'une seconde était encore en
	// vol, réarmant son bouton et autorisant un double envoi (code review 14-3a).
	let reactivatingIds = $state<Set<number>>(new Set());

	// Confirmation « réactiver sans le rôle » (code review 14-3a, D4) : proposée
	// seulement après un refus pour rôle repris, pour sortir l'utilisateur du
	// cul-de-sac sans lui faire perdre le rôle par inadvertance.
	let clearRoleOpen = $state(false);
	let clearRoleTarget = $state<AccountResponse | null>(null);
	let clearRoleSubmitting = $state(false);

	// --- Story 37-1 (AC-7) : devise des comptes, en multi-devises seulement ---
	//
	// La société n'est lue que pour savoir si le multi-devises est actif et quels
	// comptes de différence elle désigne. Sans elle (lecture échouée), l'écran
	// reste celui du mono-devise : aucun champ, aucune colonne, aucun envoi.
	let company = $state<CompanyJson | null>(null);
	let companyLoadError = $state(false);
	let multiCurrency = $derived(company?.multiCurrencyEnabled === true);
	let createCurrency = $state<AccountCurrencyForm>(initialCurrencyForm(null));
	let editCurrency = $state<AccountCurrencyForm>(initialCurrencyForm(null));
	let createFxErrors = $state<Partial<Record<FxAccountField, string>>>({});
	let editFxErrors = $state<Partial<Record<FxAccountField, string>>>({});

	/**
	 * Le refus `FX_ACCOUNT_INVALID` d'un compte propre, rangé sous son sélecteur
	 * (`details.field`) ; `null` pour tout autre refus, affiché au pied du formulaire.
	 */
	function fxFieldErrorOf(err: unknown): Partial<Record<FxAccountField, string>> | null {
		if (!isApiError(err) || err.code !== 'FX_ACCOUNT_INVALID') return null;
		const field = readFxAccountField(err.details);
		return field === 'fxGainAccountId' || field === 'fxLossAccountId' ? { [field]: err.message } : null;
	}

	// --- Story 81-5b (AC-1) : code TVA par défaut ---
	//
	// Deux lectures indépendantes, à trois états chacune, faites UNE fois (effet propre, patron
	// de la société) et seulement pour un rôle qui ouvre les dialogues. Le champ s'affiche par
	// le prédicat partagé `showVatCodeField` (C-5-27), liste des codes chargée : une société
	// non inscrite voit l'écran d'avant, et un échec de chargement n'envoie jamais la clé.
	//
	// Story 81-1d (AC-5) — les codes viennent du chargeur daté `CodesALaDate`, à la date du jour
	// de Zurich (libellé « nom, taux (CODE · chiffre) » du sélecteur), instancié ICI et passé au
	// champ : le champ n'est rendu qu'une fois la liste chargée, un chargeur logé en lui ne se
	// lancerait jamais. Sa `Lecture` se dérive de son état (`lectureDesCodes`).
	const vatCodesLoader = new CodesALaDate();
	let vatCodesLoad = $derived(lectureDesCodes(vatCodesLoader));
	let vatSettingsLoad = $state<Lecture<VatSettingsResponse>>({ etat: 'pending' });
	let vatCodes = $derived(vatCodesLoad.etat === 'loaded' ? vatCodesLoad.value : []);
	let createVatShown = $derived(vatDefaultShown(vatCodesLoad, vatSettingsLoad, null));
	let editVatCurrent = $derived(editAccount?.defaultVatCodeId ?? null);
	let editVatShown = $derived(vatDefaultShown(vatCodesLoad, vatSettingsLoad, editVatCurrent));

	async function loadVatSettings() {
		try {
			vatSettingsLoad = { etat: 'loaded', value: await getVatSettings() };
		} catch {
			vatSettingsLoad = { etat: 'failed' };
		}
	}

	/**
	 * #2134 — un échec se dit, avec *Réessayer* : sans l'avis, la société passerait pour une
	 * société au franc seul. La dernière lecture lancée gagne ; l'avis reste jusqu'à une lecture réussie.
	 */
	let companySeq = 0;
	async function loadCompany() {
		const seq = ++companySeq;
		try {
			const c = (await fetchCompanyCurrent()).company;
			if (seq !== companySeq) return;
			company = c;
			companyLoadError = false;
		} catch {
			if (seq !== companySeq) return;
			company = null;
			companyLoadError = true;
		}
	}

	function ownIncompleteMessage(): string {
		return i18nMsg(
			'accounts-fx-own-incomplete',
			'Choisissez les deux comptes de différence de change, ou revenez aux comptes par défaut.',
		);
	}

	// --- Computed: tree structure (ordre d'arbre, issue #1439) ---
	let treeAccounts = $derived(buildAccountTree(accounts));

	// Options de parent : les comptes actifs, sans ceux qui portent des écritures
	// (#1431 à la création) ; à la modification (correctif
	// `fix-api-parent-compte`), ni le compte ni ses sous-comptes non plus (voir
	// `parentCandidates`).
	function toParentOptions(candidates: AccountResponse[]) {
		return candidates.map((a) => ({ value: String(a.id), label: `${a.number} — ${a.name}` }));
	}
	let parentOptions = $derived(toParentOptions(parentCandidates(accounts, null)));
	let editParentOptions = $derived(
		toParentOptions(parentCandidates(accounts, editAccount))
	);

	// --- API ---
	/**
	 * Story 56-4 (AC-2) — le numéro de la dernière lecture lancée : une réponse d'une lecture plus ancienne
	 * est ignorée. Au *Retour* et au rechargement, le montage lit la liste sans les archivés, puis `restore`
	 * du `snapshot` coche la case, ce qui relance la lecture : deux lectures concurrentes, la seconde seule vaut.
	 */
	let loadSeq = 0;

	async function loadAccounts() {
		loadError = '';
		const seq = ++loadSeq;
		loading = true;
		try {
			const result = await fetchAccounts(showArchived);
			if (seq !== loadSeq) return; // une lecture plus récente est partie : celle-ci est périmée
			accounts = result;
		} catch (err) {
			if (seq !== loadSeq) return;
			// Toujours un texte, dans l'avis à la place de la liste ; plus de toast, un seul message.
			loadError = errorMessageOf(
				err,
				i18nMsg('accounts-load-error', "Le plan comptable n'a pas pu être chargé.")
			);
			accounts = [];
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	// --- Create ---
	function openCreate() {
		createNumber = '';
		createName = '';
		createType = 'Asset';
		createParentId = '';
		createRole = NO_ROLE;
		createPostable = true;
		createMirrorId = '';
		createMirrorError = '';
		createVatDefault = null;
		createError = '';
		createCurrency = initialCurrencyForm(null);
		createFxErrors = {};
		createOpen = true;
	}

	let createValidation = $derived.by(() => {
		if (!createNumber.trim()) return i18nMsg('accounts-error-number-required', 'Le numéro est requis.');
		if (!createName.trim()) return i18nMsg('accounts-error-name-required', 'Le nom est requis.');
		if (multiCurrency && ownAccountsIncomplete(createCurrency)) return ownIncompleteMessage();
		return '';
	});

	async function submitCreate() {
		if (createValidation) {
			createError = createValidation;
			return;
		}
		createSubmitting = true;
		createError = '';
		createMirrorError = '';
		createFxErrors = {};
		try {
			await createAccount({
				number: createNumber.trim(),
				name: createName.trim(),
				accountType: createType,
				parentId: createParentId !== '' ? Number(createParentId) : null,
				role: createRole === NO_ROLE ? null : (createRole as AccountRole),
				postable: createPostable,
				// Story 37-1 : rien en mono-devise ni pour un compte CHF.
				...currencyFieldsForCreate(createCurrency, multiCurrency),
				// Story 47-2 : seulement si un miroir est choisi.
				...mirrorFieldForCreate(createMirrorId),
				// Story 81-5b : seulement si un code est choisi et le champ affiché.
				...vatDefaultFieldForCreate(createVatDefault, createVatShown),
			});
			toast.success(
				i18nMsg('accounts-created', 'Compte { $number } créé', { number: createNumber.trim() })
			);
			createOpen = false;
			await loadAccounts();
		} catch (err) {
			const fxErrors = fxFieldErrorOf(err);
			const mirrorError = mirrorFieldErrorOf(err);
			if (fxErrors) {
				createFxErrors = fxErrors;
			} else if (mirrorError) {
				createMirrorError = mirrorError;
			} else if (isApiError(err)) {
				if (err.code === 'RESOURCE_CONFLICT') {
					createError = i18nMsg('accounts-error-number-exists', 'Ce numéro de compte existe déjà.');
				} else {
					// ACCOUNT_ROLE_ALREADY_ASSIGNED : le backend nomme déjà le compte
					// en conflit dans `message` (+ `details`), on l'affiche tel quel.
					createError = err.message;
				}
			} else {
				createError = i18nMsg('error-unexpected', 'Erreur inattendue.');
			}
		} finally {
			createSubmitting = false;
		}
	}

	// --- Edit ---
	function openEdit(account: AccountResponse) {
		editAccount = account;
		editName = account.name;
		editType = account.accountType;
		editRole = account.role ?? NO_ROLE;
		editPostable = account.postable;
		editParentId = account.parentId !== null ? String(account.parentId) : '';
		editMirrorId = account.mirrorAccountId != null ? String(account.mirrorAccountId) : '';
		editMirrorError = '';
		editVatDefault = account.defaultVatCodeId ?? null;
		editError = '';
		editCurrency = initialCurrencyForm(account);
		editFxErrors = {};
		editOpen = true;
	}

	let editValidation = $derived.by(() => {
		if (!editName.trim()) return i18nMsg('accounts-error-name-required', 'Le nom est requis.');
		if (multiCurrency && ownAccountsIncomplete(editCurrency)) return ownIncompleteMessage();
		return '';
	});

	// --- Story 25-2-a (#382, #274) : avertissement bloquant au retypage ---
	//
	// ⛔ L'écran ne PRÉ-VÉRIFIE rien : il soumet, et réagit au 409. Une
	// pré-vérification rouvrirait la fenêtre TOCTOU que #274 signale déjà sur
	// les soldes d'ouverture — entre le coup d'œil et l'écriture, une écriture
	// peut naître.
	let retypeWarnOpen = $state(false);
	let retypeImpact = $state<RetypeImpact | null>(null);

	/**
	 * Le PUT, paramétré par la confirmation.
	 *
	 * ⚠️ Extrait plutôt que recopié dans la modale : deux appels jumeaux
	 * seraient deux chemins à tenir synchronisés, et le second serait oublié au
	 * premier correctif.
	 */
	async function putAccount(confirmAccountRetype: boolean) {
		if (!editAccount) return;
		await updateAccount(editAccount.id, {
			name: editName.trim(),
			accountType: editType,
			// full-replace : role/postable sont obligatoires côté API.
			role: editRole === NO_ROLE ? null : (editRole as AccountRole),
			postable: editPostable,
			version: editAccount.version,
			...(confirmAccountRetype ? { confirmAccountRetype: true } : {}),
			// Correctif `fix-api-parent-compte` : seulement s'il change (absent = inchangé).
			...parentFieldForUpdate(editAccount, editParentId),
			// Story 37-1 : seulement ce qui change (absent = inchangé), rien en mono-devise.
			...currencyFieldsForUpdate(editAccount, editCurrency, multiCurrency),
			// Story 47-2 : seulement s'il change (absent = inchangé) ; jamais pour un
			// compte miroir, dont le dialogue ne montre pas le `<select>`.
			...mirrorFieldForUpdate(editAccount, editMirrorId),
			// Story 81-5b : seulement s'il change et que le champ est affiché (absent = inchangé).
			...vatDefaultFieldForUpdate(editAccount, editVatDefault, editVatShown),
		});
	}

	function editSucceeded() {
		toast.success(
			i18nMsg('accounts-updated', 'Compte { $number } modifié', {
				number: editAccount?.number ?? '',
			})
		);
		retypeWarnOpen = false;
		editOpen = false;
	}

	async function submitEdit() {
		if (!editAccount) return;
		if (editValidation) {
			editError = editValidation;
			return;
		}
		editSubmitting = true;
		editError = '';
		editMirrorError = '';
		editFxErrors = {};
		try {
			await putAccount(false);
			editSucceeded();
			await loadAccounts();
		} catch (err) {
			const fxErrors = fxFieldErrorOf(err);
			const mirrorError = mirrorFieldErrorOf(err);
			if (fxErrors) {
				editFxErrors = fxErrors;
			} else if (mirrorError) {
				editMirrorError = mirrorError;
			} else if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					editError = i18nMsg('accounts-error-stale', 'Les données ont été modifiées. Rechargez la page.');
				} else if (err.code === 'ACCOUNT_HAS_ENTRIES') {
					// Ce n'est pas une erreur à afficher : c'est une question à poser.
					// ⚠️ La boîte d'édition RESTE ouverte derrière l'avertissement —
					// qui renonce retrouve sa saisie intacte.
					retypeImpact = readRetypeImpact(err.details);
					if (retypeImpact) {
						retypeWarnOpen = true;
					} else {
						// `details` illisible : on ne bricole pas un message à trous.
						editError = err.message;
					}
				} else {
					editError = err.message;
				}
			} else {
				editError = i18nMsg('error-unexpected', 'Erreur inattendue.');
			}
		} finally {
			editSubmitting = false;
		}
	}

	/** L'utilisateur a lu l'ampleur et confirme : on rejoue avec le drapeau. */
	async function confirmRetype() {
		editSubmitting = true;
		try {
			await putAccount(true);
			editSucceeded();
			await loadAccounts();
		} catch (err) {
			retypeWarnOpen = false;
			const fxErrors = fxFieldErrorOf(err);
			// Story 47-2 (AC-3) : cas de concurrence seulement — `guard_mirror_update`
			// juge le retypage d'un compte mouvementé avant `retype_impact`, donc un
			// refus du miroir tombe dès le premier envoi (`submitEdit`) ; ici, c'est
			// un lien posé par un tiers entre les deux envois.
			const mirrorError = mirrorFieldErrorOf(err);
			if (fxErrors) {
				editFxErrors = fxErrors;
			} else if (mirrorError) {
				editMirrorError = mirrorError;
			} else {
				editError = isApiError(err)
					? err.message
					: i18nMsg('error-unexpected', 'Erreur inattendue.');
			}
		} finally {
			editSubmitting = false;
		}
	}

	// --- Archive ---
	function openArchive(account: AccountResponse) {
		archiveTarget = account;
		archiveDesignated = null;
		archiveMirrorMessage = '';
		archiveErrorMessage = '';
		archiveOpen = true;
	}

	/** Le libellé d'un réglage désigné, celui de l'écran des paramètres ; repli : le code. */
	function designatedSettingLabel(code: string): string {
		switch (code) {
			case 'receivable':
				return i18nMsg('settings-invoicing-receivable-account', 'Compte créance client (Actif)');
			case 'revenue':
				return i18nMsg('settings-invoicing-revenue-account', 'Compte produit (Revenue)');
			case 'vatPayable':
				return i18nMsg('invoices-settings-vat-payable', 'Compte TVA due (Passif)');
			case 'vatRecoverable':
				return i18nMsg('invoices-settings-vat-recoverable', 'Compte TVA récupérable (Actif)');
			case 'vatDecompte':
				return i18nMsg('invoices-settings-vat-decompte', 'Compte de décompte TVA (Passif)');
			case 'payable':
				return i18nMsg('settings-invoicing-payable-account', 'Compte créanciers (Passif)');
			case 'rounding':
				return i18nMsg('settings-invoicing-rounding-account', "Compte de différences d'arrondi");
			case 'discount':
				return i18nMsg('settings-invoicing-discount-account', "Compte d'escompte accordé");
			case 'bankFees':
				return i18nMsg('settings-invoicing-bank-fees-account', 'Compte de frais bancaires');
			case 'badDebt':
				return i18nMsg('settings-invoicing-bad-debt-account', 'Compte de pertes sur créances');
			case 'dunningFeeIncome':
				return i18nMsg('dunning-fee-account-heading', 'Compte de produit des frais de rappel');
			default:
				return code;
		}
	}

	async function submitArchive(confirmDesignated = false) {
		if (!archiveTarget) return;
		archiveSubmitting = true;
		archiveErrorMessage = '';
		try {
			await archiveAccount(archiveTarget.id, {
				version: archiveTarget.version,
				...(confirmDesignated ? { confirmDesignated: true } : {}),
			});
			toast.success(
				i18nMsg('accounts-archived', 'Compte { $number } archivé', { number: archiveTarget.number })
			);
			archiveOpen = false;
			await loadAccounts();
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'ACCOUNT_DESIGNATED_IN_SETTINGS') {
					// Une question à poser, non une erreur : le dialogue reste ouvert. `details`
					// illisible : la même question sans liste, le Comptable n'étant jamais enfermé.
					archiveDesignated = readDesignatedSettings(err.details) ?? [];
					archiveDesignatedMessage = err.message;
				} else if (err.code === 'ACCOUNT_IS_MIRROR') {
					// Story 47-2 (AC-3) : un refus, non une question — dans le dialogue,
					// sans toast ; le message du serveur nomme les sources et le remède.
					archiveDesignated = null;
					archiveMirrorMessage = err.message;
				} else if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					archiveErrorMessage = i18nMsg(
						'accounts-error-stale',
						'Les données ont été modifiées. Rechargez la page.'
					);
				} else {
					archiveErrorMessage = err.message;
				}
			} else {
				archiveErrorMessage = i18nMsg('error-unexpected', 'Erreur inattendue.');
			}
		} finally {
			archiveSubmitting = false;
		}
	}

	// --- Réactivation (Story 14-3a, #269) ---
	async function submitReactivate(account: AccountResponse, clearRole = false) {
		// Réassignation et non mutation : Svelte 5 ne suit pas `Set.add()` in place.
		reactivatingIds = new Set(reactivatingIds).add(account.id);
		try {
			await reactivateAccount(account.id, { version: account.version, clearRole });
			toast.success(
				i18nMsg('accounts-reactivated', 'Compte { $number } réactivé', { number: account.number })
			);
			clearRoleOpen = false;
			await loadAccounts();
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					toast.error(i18nMsg('accounts-error-stale', 'Les données ont été modifiées. Rechargez la page.'));
				} else if (err.code === 'ACCOUNT_ROLE_ALREADY_ASSIGNED' && !clearRole) {
					// Le rôle a été repris pendant l'archivage. Plutôt que de laisser
					// l'utilisateur devant un cul-de-sac (l'édition d'un compte archivé
					// est refusée), on lui propose de réactiver sans le rôle.
					toast.error(err.message);
					clearRoleTarget = account;
					clearRoleOpen = true;
				} else {
					// ACCOUNT_PARENT_ARCHIVED et le reste portent déjà un message
					// traduit et actionnable.
					toast.error(err.message);
				}
			} else {
				toast.error(i18nMsg('error-unexpected', 'Erreur inattendue.'));
			}
		} finally {
			const next = new Set(reactivatingIds);
			next.delete(account.id);
			reactivatingIds = next;
		}
	}

	async function submitReactivateWithoutRole() {
		if (!clearRoleTarget) return;
		clearRoleSubmitting = true;
		try {
			await submitReactivate(clearRoleTarget, true);
		} finally {
			clearRoleSubmitting = false;
		}
	}

	// --- Story 88-1a : gel de compte (pose et levée) ---
	let freezeTarget = $state<AccountResponse | null>(null);
	let freezeOpen = $state(false);
	let unfreezeOpen = $state(false);
	let freezeSubmitting = $state(false);
	let freezeError = $state('');
	/** Le jour de Zurich, lu à l'ouverture d'un dialogue (le serveur juge sur le sien). */
	let freezeToday = $state(todayInZurich());

	function openFreeze(account: AccountResponse) {
		freezeTarget = account;
		freezeError = '';
		freezeToday = todayInZurich();
		freezeOpen = true;
	}

	function openUnfreeze(account: AccountResponse) {
		freezeTarget = account;
		freezeError = '';
		freezeToday = todayInZurich();
		unfreezeOpen = true;
	}

	/**
	 * Envoie la pose ou la levée ; refus du serveur dans le dialogue (message traduit), liste
	 * rechargée après un succès pour que le compte y porte sa `version` neuve.
	 */
	async function submitFreezeChange(send: (id: number) => Promise<AccountResponse>, success: string) {
		if (!freezeTarget) return;
		freezeSubmitting = true;
		freezeError = '';
		try {
			await send(freezeTarget.id);
			toast.success(success);
			freezeOpen = false;
			unfreezeOpen = false;
			await loadAccounts();
		} catch (err) {
			freezeError = isApiError(err)
				? err.message
				: i18nMsg('error-unexpected', 'Erreur inattendue.');
		} finally {
			freezeSubmitting = false;
		}
	}

	function submitFreeze(req: FreezeAccountRequest) {
		const number = freezeTarget?.number ?? '';
		return submitFreezeChange(
			(id) => freezeAccount(id, req),
			i18nMsg('accounts-freeze-success', 'Compte { $number } gelé', { number }),
		);
	}

	function submitUnfreeze(req: UnfreezeAccountRequest) {
		const number = freezeTarget?.number ?? '';
		return submitFreezeChange(
			(id) => unfreezeAccount(id, req),
			i18nMsg('accounts-unfreeze-success', 'Gel du compte { $number } levé', { number }),
		);
	}

	/** Le libellé d'une marque de gel de la liste. */
	function freezeMarkLabel(kind: 'full' | 'amounts', through: string): string {
		const date = formatSwissDate(through);
		return kind === 'full'
			? i18nMsg('accounts-freeze-mark-full', "Gelé jusqu'au { $date }", { date })
			: i18nMsg('accounts-freeze-mark-amounts', "Montants gelés jusqu'au { $date }", { date });
	}

	// --- Helpers ---
	function canModify(): boolean {
		const role = authState.currentUser?.role;
		return role === 'Admin' || role === 'Comptable';
	}

	/**
	 * Story 100-1 (#2056) — imprime (PDF) ou exporte (CSV) le plan. La case d'impression est propre à ce geste :
	 * jamais synchronisée avec « Afficher les comptes archivés », décochée à chaque chargement de la page. Un seul
	 * téléchargement à la fois (`exporting` désactive les deux boutons) ; un échec s'annonce par un toast, sans autre effet.
	 */
	let printIncludeArchived = $state(false);
	let exporting = $state<'pdf' | 'csv' | null>(null);

	async function exportPlan(format: 'pdf' | 'csv') {
		if (exporting !== null) return;
		exporting = format;
		try {
			await downloadAccountsExport(format, printIncludeArchived);
		} catch {
			toast.error(
				i18nMsg(
					'accounts-export-error',
					"Impossible d'exporter le plan comptable. Vérifiez votre connexion et réessayez."
				)
			);
		} finally {
			exporting = null;
		}
	}

	// Initial load
	// Story 56-4 (AC-2) — l'effet dépend aussi de `showArchived`, lu par `loadAccounts()` avant son premier
	// `await` : c'est voulu, et c'est ce qui recharge la liste quand `restore` du `snapshot` rend la case,
	// comme quand on la coche (la case n'a pas d'`onchange` : il lançait une seconde lecture, revue P1).
	$effect(() => {
		if (authState.isAuthenticated) loadAccounts();
	});
	// Revue P2 (R2-2) : la société ne dépend pas de la case ; son propre effet ne la relit pas à chaque coche.
	$effect(() => {
		if (authState.isAuthenticated) void loadCompany();
	});
	// Story 81-5b (AC-1) — codes et réglages TVA, une fois, pour un rôle qui ouvre les dialogues.
	$effect(() => {
		if (authState.isAuthenticated && canModify()) {
			vatCodesLoader.chargerParDefaut();
			void loadVatSettings();
		}
	});

	/**
	 * Story 56-4 (AC-2, D5) — *Retour* (et le rechargement, SvelteKit rétablissant le `snapshot` au démarrage)
	 * rend la case « Afficher les comptes archivés », qui n'est pas dans l'adresse. Le rechargement suit l'effet
	 * ci-dessus ; une case inchangée ne relance rien.
	 */
	export const snapshot = {
		capture: (): { showArchived: boolean } => ({ showArchived }),
		restore: (v: { showArchived?: unknown } | null | undefined): void => {
			if (!v) return;
			showArchived = v.showArchived === true;
		},
	};

	/**
	 * Story 56-4 (AC-1, D3) — le lien d'un compte couvre son numéro et son nom ; le conteneur flexible garde
	 * l'écart entre les deux et la troncature du nom. ⚠️ Chaîne entière : Tailwind ne lit que les classes
	 * écrites telles quelles ; `LINK_CLASS` est importée, non recopiée.
	 */
	const ACCOUNT_LINK_CLASS = `flex items-center gap-3 min-w-0 ${LINK_CLASS}`;
	/** Le grand livre de l'exercice en cours, sinon du plus récent (C-56-4-1). */
	const LEDGER_TODAY = { today: true } as const;
</script>

<svelte:head>
	<title>{i18nMsg('accounts-title', 'Plan comptable')} - Kesh</title>
</svelte:head>

<div class="flex flex-wrap items-center justify-between gap-3 mb-6">
	<h1 class="text-2xl font-semibold text-text whitespace-nowrap shrink-0">{i18nMsg('accounts-title', 'Plan comptable')}</h1>
	<div class="flex flex-wrap items-center justify-end gap-3">
		<label class="flex items-center gap-2 text-sm text-text-muted">
			<input type="checkbox" data-testid="account-show-archived-toggle" bind:checked={showArchived} class="h-4 w-4 rounded border-border" />
			{i18nMsg('accounts-show-archived', 'Afficher les comptes archivés')}
		</label>
		<!-- Story 100-1 (#2056) : l'impression et l'export du plan, à tous les rôles (Consultation compris). La case est
		     propre à l'impression : indépendante de « Afficher les comptes archivés », décochée à chaque ouverture. -->
		<div class="flex flex-wrap items-center gap-3" data-testid="account-print-group">
			<label class="flex items-center gap-2 text-sm text-text-muted">
				<input type="checkbox" data-testid="account-print-include-archived" bind:checked={printIncludeArchived} class="h-4 w-4 rounded border-border" />
				{i18nMsg('accounts-print-include-archived', "Inclure les comptes archivés dans l'impression")}
			</label>
			<Button variant="outline" onclick={() => exportPlan('pdf')} disabled={exporting !== null} class="min-w-48" data-testid="account-print-pdf-button">
				<Printer class="mr-2 h-4 w-4" aria-hidden="true" />
				{exporting === 'pdf' ? i18nMsg('reports-export-loading', 'Génération du fichier…') : i18nMsg('accounts-print-pdf-button', 'Imprimer (PDF)')}
			</Button>
			<Button variant="outline" onclick={() => exportPlan('csv')} disabled={exporting !== null} class="min-w-48" data-testid="account-export-csv-button">
				<Download class="mr-2 h-4 w-4" aria-hidden="true" />
				{exporting === 'csv' ? i18nMsg('reports-export-loading', 'Génération du fichier…') : i18nMsg('accounts-export-csv-button', 'Exporter (CSV)')}
			</Button>
		</div>
		{#if canModify()}
			<!-- Story 46-5b (AC-1) : l'aide à la création des groupes, aux mêmes rôles. -->
			<Button variant="outline" href="/accounts/groups" data-testid="account-groups-button">
				<FolderTree class="mr-2 h-4 w-4" aria-hidden="true" />
				{i18nMsg('accounts-groups-button', 'Créer des groupes')}
			</Button>
			<!-- Story 82-3a (AC-7) : la page des codes TVA par défaut proposés, au même prédicat que le
			     champ du code par défaut (`createVatShown`, `showVatCodeField`) : une société non
			     inscrite ne la voit pas ; l'URL directe reste servie. -->
			{#if createVatShown}
				<Button variant="outline" href="/accounts/vat-defaults" data-testid="account-vat-defaults-button">
					{i18nMsg('accounts-vat-defaults-button', 'Codes TVA par défaut')}
				</Button>
			{/if}
			<Button onclick={openCreate} data-testid="account-create-button">
				<Plus class="mr-2 h-4 w-4" aria-hidden="true" />
				{i18nMsg('accounts-add', 'Nouveau compte')}
			</Button>
		{/if}
	</div>
</div>

{#if companyLoadError}
	<div class="mb-4">
		<Notice tone="erreur" data-testid="accounts-company-load-error">
			{i18nMsg(
				'accounts-company-load-error',
				"Kesh n'a pas pu lire les réglages de la société : les champs de devise ne sont pas affichés."
			)}
			{#snippet action()}
				<Button variant="outline" size="sm" data-testid="accounts-company-retry" onclick={() => loadCompany()}>
					{i18nMsg('accounts-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	</div>
{/if}

<!-- Arborescence des comptes -->
{#if loading && accounts.length === 0}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<Notice tone="erreur" data-testid="accounts-load-error">
		{loadError}
		{#snippet action()}
			<Button variant="outline" size="sm" data-testid="accounts-retry" onclick={() => loadAccounts()}>
				{i18nMsg('accounts-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else if treeAccounts.length === 0}
	<p class="text-sm text-text-muted">{i18nMsg('common-empty', 'Aucun élément trouvé.')}</p>
{:else}
	<div class="border border-border rounded-lg overflow-hidden" data-testid="account-table">
		{#each treeAccounts as account (account.id)}
			<div
				class="flex items-center justify-between px-4 py-2 border-b border-border last:border-b-0 hover:bg-surface-alt transition-colors {!account.active ? 'opacity-50' : ''}"
				style="padding-left: {16 + account.level * 24}px"
				data-testid="account-row-{account.number}"
			>
				<div class="flex items-center gap-3 min-w-0">
					<!-- Story 56-4 (AC-1) — numéro et nom ouvrent le grand livre du compte, archivé ou non imputable
					     compris ; avant la résolution de l'exercice, le même contenu sans lien. L'espace entre les deux
					     `<span>` sépare numéro et nom dans le repli en ligne et dans le nom accessible ; entre les éléments
					     flexibles du lien, elle n'est pas rendue (revue P1, R1-5). -->
					{#snippet accountLabel()}<span class="font-mono text-sm text-text-muted whitespace-nowrap" data-testid="account-row-{account.number}-number">{account.number}</span> <span class="text-sm text-text truncate" data-testid="account-row-{account.number}-name">{account.name}</span>{/snippet}
					<AccountLink accountId={account.id} at={LEDGER_TODAY} linkClass={ACCOUNT_LINK_CLASS} children={accountLabel} />
					<span class="inline-flex items-center rounded-full bg-primary/10 px-2 py-0.5 text-xs font-medium text-primary whitespace-nowrap" data-testid="account-row-{account.number}-type-badge">
						{typeLabel(account.accountType)}
					</span>
					<!-- Story 37-1 (AC-7) : la devise, en multi-devises seulement ; rien pour le CHF. -->
					{#if multiCurrency && account.currency}
						<span
							class="inline-flex items-center rounded-full bg-surface-alt px-2 py-0.5 font-mono text-xs font-medium text-text whitespace-nowrap"
							title={i18nMsg('accounts-currency-label', 'Devise')}
							data-testid="account-row-{account.number}-currency"
						>
							{account.currency}
						</span>
					{/if}
					<!-- Story 14-3a : rôle explicite. Sur une ligne archivée il est
					     affiché barré + explicité, sinon l'utilisateur qui coche
					     « afficher les archivés » voit deux comptes porter le même
					     rôle sans comprendre pourquoi. -->
					{#if account.role}
						<span
							class="inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium whitespace-nowrap {account.active
								? 'bg-surface-alt text-text-muted'
								: 'bg-surface-alt text-text-muted line-through'}"
							title={account.active ? undefined : i18nMsg('account-role-archived-hint', 'Rôle inactif — ce compte est archivé')}
							data-testid="account-row-{account.number}-role-badge"
						>
							{roleLabel(account.role)}
						</span>
					{/if}
					{#if !account.postable}
						<span
							class="inline-flex items-center rounded-full bg-amber-500/10 px-2 py-0.5 text-xs font-medium text-amber-700 dark:text-amber-400 whitespace-nowrap"
							title={i18nMsg('account-postable-hint', 'Un compte non postable n’accepte pas de saisie d’écriture manuelle')}
							data-testid="account-row-{account.number}-postable-badge"
						>
							{i18nMsg('account-postable-no', 'Non postable')}
						</span>
					{/if}
					{#if !account.active}
						<span class="text-xs text-text-muted">({i18nMsg('account-archived-label', 'Archivé')})</span>
					{/if}
					<!-- Story 88-1a (AC-9) : les bornes de gel du compte, en forme suisse. -->
					{#each freezeMarks(account) as mark (mark.kind)}
						<StatusBadge
							tone="info"
							label={freezeMarkLabel(mark.kind, mark.through)}
							data-testid="account-row-{account.number}-freeze-{mark.kind}"
						/>
					{/each}
				</div>
				{#if canModify()}
					<div class="flex items-center gap-1 shrink-0">
						{#if canFreeze(authState.currentUser?.role, account)}
							<Button variant="ghost" size="icon-xs" onclick={() => openFreeze(account)} aria-label={i18nMsg('accounts-freeze-action-aria', 'Geler le compte { $number }', { number: account.number })} title={i18nMsg('accounts-freeze-action-aria', 'Geler le compte { $number }', { number: account.number })} data-testid="account-row-{account.number}-freeze-button">
								<Snowflake class="h-4 w-4" aria-hidden="true" />
							</Button>
						{/if}
						{#if canUnfreeze(authState.currentUser?.role, account)}
							<Button variant="ghost" size="icon-xs" onclick={() => openUnfreeze(account)} aria-label={i18nMsg('accounts-unfreeze-action-aria', 'Lever le gel du compte { $number }', { number: account.number })} title={i18nMsg('accounts-unfreeze-action-aria', 'Lever le gel du compte { $number }', { number: account.number })} data-testid="account-row-{account.number}-unfreeze-button">
								<LockOpen class="h-4 w-4" aria-hidden="true" />
							</Button>
						{/if}
						{#if account.active}
							<Button variant="ghost" size="icon-xs" onclick={() => openEdit(account)} aria-label="{i18nMsg('accounts-edit', 'Modifier le compte')} {account.number}" data-testid="account-row-{account.number}-edit-button">
								<Pencil class="h-4 w-4" aria-hidden="true" />
							</Button>
							<Button variant="ghost" size="icon-xs" onclick={() => openArchive(account)} aria-label="{i18nMsg('accounts-archive', 'Archiver')} {account.number}" data-testid="account-row-{account.number}-archive-button">
								<Archive class="h-4 w-4" aria-hidden="true" />
							</Button>
						{:else}
							<!-- #269 : jusqu'ici une ligne archivée n'offrait AUCUNE action. -->
							<Button
								variant="ghost"
								size="icon-xs"
								disabled={reactivatingIds.has(account.id)}
								onclick={() => submitReactivate(account)}
								aria-label={i18nMsg('accounts-reactivate-aria', 'Réactiver le compte { $number }', { number: account.number })}
								data-testid="account-row-{account.number}-reactivate-button"
							>
								<RotateCcw class="h-4 w-4" aria-hidden="true" />
							</Button>
						{/if}
					</div>
				{/if}
			</div>
		{/each}
	</div>
	<p class="mt-3 text-xs text-text-muted">{i18nMsg('accounts-count', '{ $count } comptes', { count: accounts.length })}</p>
{/if}

<!-- Dialog : Créer un compte -->
<Dialog.Root bind:open={createOpen}>
	<Dialog.Content class="max-h-[90vh] overflow-y-auto">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('accounts-add', 'Nouveau compte')}</Dialog.Title>
			<Dialog.Description>{i18nMsg('accounts-create-description', 'Ajoutez un compte au plan comptable.')}</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={(e) => { e.preventDefault(); submitCreate(); }} class="flex flex-col gap-4 mt-4">
			<div>
				<label for="create-number" class="text-sm font-medium text-text">{i18nMsg('account-field-number', 'Numéro')}</label>
				<Input id="create-number" bind:value={createNumber} placeholder="1000" autocomplete="off" />
			</div>
			<div>
				<label for="create-name" class="text-sm font-medium text-text">{i18nMsg('account-field-name', 'Nom')}</label>
				<Input id="create-name" bind:value={createName} placeholder="Caisse" autocomplete="off" />
			</div>
			<div>
				<label for="create-type" class="text-sm font-medium text-text">{i18nMsg('account-field-type', 'Type')}</label>
				<Select.Root type="single" bind:value={createType}>
					<Select.Trigger id="create-type" class="w-full mt-1">
						{typeLabel(createType)}
					</Select.Trigger>
					<Select.Content>
						{#each ACCOUNT_TYPES as t}
							<Select.Item value={t} label={typeLabel(t)}>{typeLabel(t)}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div>
				<label for="create-parent" class="text-sm font-medium text-text">{i18nMsg('account-field-parent-optional', 'Compte parent (optionnel)')}</label>
				<Select.Root type="single" bind:value={createParentId}>
					<Select.Trigger id="create-parent" class="w-full mt-1">
						{createParentId ? parentOptions.find(p => p.value === createParentId)?.label ?? '—' : i18nMsg('accounts-parent-none', 'Aucun')}
					</Select.Trigger>
					<Select.Content>
						<Select.Item value="" label={i18nMsg('accounts-parent-none', 'Aucun')}>{i18nMsg('accounts-parent-none', 'Aucun')}</Select.Item>
						{#each parentOptions as opt}
							<Select.Item value={opt.value} label={opt.label}>{opt.label}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div>
				<label for="create-role" class="text-sm font-medium text-text">{i18nMsg('account-field-role', 'Rôle')}</label>
				<Select.Root type="single" bind:value={createRole}>
					<Select.Trigger id="create-role" class="w-full mt-1" data-testid="account-create-dialog-role">
						{roleLabel(createRole === NO_ROLE ? null : (createRole as AccountRole))}
					</Select.Trigger>
					<Select.Content>
						<Select.Item value={NO_ROLE} label={roleLabel(null)}>{roleLabel(null)}</Select.Item>
						{#each ACCOUNT_ROLES as r}
							<Select.Item value={r} label={roleLabel(r)}>{roleLabel(r)}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div>
				<label class="flex items-center gap-2 text-sm font-medium text-text">
					<input
						type="checkbox"
						bind:checked={createPostable}
						class="h-4 w-4 rounded border-border"
						data-testid="account-create-dialog-postable"
					/>
					{i18nMsg('account-field-postable', 'Postable')}
				</label>
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg('account-postable-hint', 'Un compte non postable n’accepte pas de saisie d’écriture manuelle')}
				</p>
			</div>
			{#if multiCurrency && company}
				<AccountCurrencyFields
					bind:form={createCurrency}
					{accounts}
					{company}
					idPrefix="account-create"
					fieldErrors={createFxErrors}
				/>
			{/if}
			<AccountMirrorField
				bind:value={createMirrorId}
				{accounts}
				account={null}
				accountType={createType}
				idPrefix="account-create"
				error={createMirrorError}
			/>
			{#if createVatShown}
				<AccountVatDefaultField
					bind:value={createVatDefault}
					codes={vatCodes}
					current={null}
					accountType={createType}
					disabled={isVatAccountRole(createRole === NO_ROLE ? null : createRole)}
					idPrefix="account-create"
				/>
			{/if}
			{#if createError}
				<p class="text-sm text-red-600" role="alert">{createError}</p>
			{/if}
			<Dialog.Footer>
				<Dialog.Close>
					<Button variant="outline" type="button" data-testid="account-create-dialog-cancel">{i18nMsg('common-cancel', 'Annuler')}</Button>
				</Dialog.Close>
				<Button type="submit" disabled={createSubmitting} data-testid="account-create-dialog-submit">
					{createSubmitting ? i18nMsg('common-creating', 'Création…') : i18nMsg('common-create', 'Créer')}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : Modifier un compte -->
<Dialog.Root bind:open={editOpen}>
	<Dialog.Content class="max-h-[90vh] overflow-y-auto">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('accounts-edit-title', 'Modifier le compte { $number }', { number: editAccount?.number ?? '' })}</Dialog.Title>
			<Dialog.Description>{i18nMsg('accounts-edit-description', "Le numéro n'est pas modifiable après création.")}</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={(e) => { e.preventDefault(); submitEdit(); }} class="flex flex-col gap-4 mt-4">
			<div>
				<label for="edit-number" class="text-sm font-medium text-text">{i18nMsg('account-field-number', 'Numéro')}</label>
				<Input id="edit-number" value={editAccount?.number ?? ''} disabled class="bg-surface-alt" />
			</div>
			<div>
				<label for="edit-name" class="text-sm font-medium text-text">{i18nMsg('account-field-name', 'Nom')}</label>
				<Input id="edit-name" bind:value={editName} autocomplete="off" />
			</div>
			<div>
				<label for="edit-type" class="text-sm font-medium text-text">{i18nMsg('account-field-type', 'Type')}</label>
				<Select.Root type="single" bind:value={editType}>
					<Select.Trigger id="edit-type" class="w-full mt-1">
						{typeLabel(editType)}
					</Select.Trigger>
					<Select.Content>
						{#each ACCOUNT_TYPES as t}
							<Select.Item value={t} label={typeLabel(t)}>{typeLabel(t)}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div>
				<label for="edit-parent" class="text-sm font-medium text-text">{i18nMsg('account-field-parent-optional', 'Compte parent (optionnel)')}</label>
				<Select.Root type="single" bind:value={editParentId}>
					<Select.Trigger id="edit-parent" class="w-full mt-1" data-testid="account-edit-dialog-parent">
						{editParentId ? editParentOptions.find(p => p.value === editParentId)?.label ?? '—' : i18nMsg('accounts-parent-none', 'Aucun')}
					</Select.Trigger>
					<Select.Content>
						<Select.Item value="" label={i18nMsg('accounts-parent-none', 'Aucun')} data-testid="account-edit-dialog-parent-none">{i18nMsg('accounts-parent-none', 'Aucun')}</Select.Item>
						{#each editParentOptions as opt}
							<Select.Item value={opt.value} label={opt.label}>{opt.label}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div>
				<label for="edit-role" class="text-sm font-medium text-text">{i18nMsg('account-field-role', 'Rôle')}</label>
				<Select.Root type="single" bind:value={editRole}>
					<Select.Trigger id="edit-role" class="w-full mt-1" data-testid="account-edit-dialog-role">
						{roleLabel(editRole === NO_ROLE ? null : (editRole as AccountRole))}
					</Select.Trigger>
					<Select.Content>
						<Select.Item value={NO_ROLE} label={roleLabel(null)}>{roleLabel(null)}</Select.Item>
						{#each ACCOUNT_ROLES as r}
							<Select.Item value={r} label={roleLabel(r)}>{roleLabel(r)}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div>
				<label class="flex items-center gap-2 text-sm font-medium text-text">
					<input
						type="checkbox"
						bind:checked={editPostable}
						class="h-4 w-4 rounded border-border"
						data-testid="account-edit-dialog-postable"
					/>
					{i18nMsg('account-field-postable', 'Postable')}
				</label>
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg('account-postable-hint', 'Un compte non postable n’accepte pas de saisie d’écriture manuelle')}
				</p>
			</div>
			{#if multiCurrency && company}
				<AccountCurrencyFields
					bind:form={editCurrency}
					{accounts}
					{company}
					idPrefix="account-edit"
					locked={editAccount?.currencyLocked === true}
					fieldErrors={editFxErrors}
					accountId={editAccount?.id}
				/>
			{/if}
			<AccountMirrorField
				bind:value={editMirrorId}
				{accounts}
				account={editAccount}
				accountType={editType}
				idPrefix="account-edit"
				error={editMirrorError}
			/>
			{#if editVatShown}
				<AccountVatDefaultField
					bind:value={editVatDefault}
					codes={vatCodes}
					current={editVatCurrent}
					accountType={editType}
					disabled={isVatAccountRole(editRole === NO_ROLE ? null : editRole)}
					idPrefix="account-edit"
				/>
			{/if}
			{#if editError}
				<p class="text-sm text-red-600" role="alert">{editError}</p>
			{/if}
			<Dialog.Footer>
				<Dialog.Close>
					<Button variant="outline" type="button" data-testid="account-edit-dialog-cancel">{i18nMsg('common-cancel', 'Annuler')}</Button>
				</Dialog.Close>
				<Button type="submit" disabled={editSubmitting} data-testid="account-edit-dialog-submit">
					{editSubmitting ? i18nMsg('common-saving', 'Enregistrement…') : i18nMsg('common-save', 'Enregistrer')}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : Archiver un compte -->
<!-- Story 25-2-a (#382, #274) — avertissement bloquant avant de retyper un
     compte mouvementé. Il NOMME l'ampleur : un refus qui ne dit pas ce qu'il
     protège ne sert qu'à être contourné. -->
<Dialog.Root bind:open={retypeWarnOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('accounts-retype-title', 'Changer le type du compte { $number } ?', {
					number: editAccount?.number ?? '',
				})}
			</Dialog.Title>
			<Dialog.Description>
				{i18nMsg(
					'accounts-retype-warning',
					'Ce compte porte { $count } écriture(s). Changer son type reclasse tout son historique : les montants passent du compte de résultat au bilan, ou l’inverse.',
					{ count: retypeImpact?.entryCount ?? 0 }
				)}
			</Dialog.Description>
		</Dialog.Header>
		{#if retypeImpact && retypeImpact.closedFiscalYears.length > 0}
			<p class="text-destructive text-sm" data-testid="account-retype-closed-years">
				{i18nMsg(
					'accounts-retype-closed-years',
					'Exercices clos concernés : { $years }. Leur résultat changera sans qu’aucune écriture ne l’explique.',
					{ years: retypeImpact.closedFiscalYears.join(', ') }
				)}
			</p>
		{/if}
		<Dialog.Footer class="mt-4">
			<Dialog.Close>
				<Button variant="outline" type="button" autofocus data-testid="account-retype-dialog-cancel">
					{i18nMsg('common-cancel', 'Annuler')}
				</Button>
			</Dialog.Close>
			<Button
				variant="destructive"
				disabled={editSubmitting}
				onclick={confirmRetype}
				data-testid="account-retype-dialog-confirm"
			>
				{editSubmitting
					? i18nMsg('accounts-updating', 'Modification…')
					: i18nMsg('accounts-retype-confirm', 'Changer le type quand même')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={archiveOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('accounts-archive-title', 'Archiver le compte { $number } ?', { number: archiveTarget?.number ?? '' })}</Dialog.Title>
			<Dialog.Description>
				{i18nMsg('accounts-archive-confirm', 'Le compte ne sera plus disponible dans les sélections futures, mais restera visible dans les écritures existantes.')}
			</Dialog.Description>
		</Dialog.Header>
		{#if archiveDesignated}
			<!-- Story 33-8 (#486) : le réglage est réservé à l'Administrateur, l'archivage
			     ouvert au Comptable : le lien ne s'affiche qu'à qui peut le suivre. -->
			<div class="mt-2 space-y-2 text-sm" role="alert" data-testid="account-archive-designated">
				{#if archiveDesignated.length > 0}
					<p>{i18nMsg('accounts-archive-designated-intro', 'Ce compte est désigné dans les paramètres :')}</p>
					<ul class="list-disc pl-5">
						{#each archiveDesignated as code (code)}
							<li data-testid="account-archive-designated-setting">{designatedSettingLabel(code)}</li>
						{/each}
					</ul>
				{:else}
					<p>{archiveDesignatedMessage}</p>
				{/if}
				<!-- Revues P2 à P4 de la 33-8 : une règle, sans liste par geste ni exception par
				     réglage, qui ont été fausses quatre fois. Elle est celle de `journal_entries.rs`,
				     garde `active` inconditionnelle, vaut pour les dix réglages, décompte TVA compris
				     (son compte reçoit à la main le décompte et le paiement à l'AFC), et ne dit
				     d'autre remède que la réactivation. -->
				<p data-testid="account-archive-designated-effect">{i18nMsg('accounts-archive-designated-effect', 'Tant que ce compte est archivé, toute écriture qui l’emploie est refusée, y compris sur une pièce déjà validée. Pour lever le blocage, réactivez-le.')}</p>
				{#if authState.currentUser?.role === 'Admin'}
					<!-- #1931 : le compte de produit des frais de rappel se règle dans *Rappels débiteurs*, les
					     autres dans *Facturation* ; liste vide (réglages illisibles) : *Facturation*. -->
					{#if archiveDesignated.length === 0 || archiveDesignated.some((code) => code !== 'dunningFeeIncome')}
						<p>
							<a class="underline" href="/settings/invoicing" data-testid="account-archive-designated-link">
								{i18nMsg('accounts-archive-designated-link', 'Modifier les paramètres de facturation')}
							</a>
						</p>
					{/if}
					{#if archiveDesignated.includes('dunningFeeIncome')}
						<p>
							<a class="underline" href="/settings/dunning" data-testid="account-archive-designated-link-dunning">
								{i18nMsg('accounts-archive-designated-link-dunning', 'Modifier les réglages des rappels')}
							</a>
						</p>
					{/if}
				{:else}
					<p class="text-text-muted" data-testid="account-archive-designated-admin-only">
						{i18nMsg('accounts-archive-designated-admin-only', 'Un administrateur peut changer ce réglage.')}
					</p>
				{/if}
			</div>
		{/if}
		{#if archiveMirrorMessage}
			<p class="mt-2 text-sm text-destructive" role="alert" data-testid="account-archive-mirror">
				{archiveMirrorMessage}
			</p>
		{/if}
		{#if archiveErrorMessage}
			<p class="mt-2 text-sm text-destructive" role="alert" data-testid="account-archive-error">
				<span class="sr-only">{i18nMsg('common-error-label', 'Erreur :')}</span>
				{archiveErrorMessage}
			</p>
		{/if}
		<Dialog.Footer class="mt-4">
			<Dialog.Close>
				<Button variant="outline" type="button" autofocus data-testid="account-archive-dialog-cancel">{i18nMsg('common-cancel', 'Annuler')}</Button>
			</Dialog.Close>
			{#if archiveMirrorMessage}
				<!-- Story 47-2 (AC-3) : rien à confirmer, ni « Archiver quand même » ni « Archiver ». -->
			{:else if archiveDesignated}
				<Button variant="destructive" disabled={archiveSubmitting} onclick={() => submitArchive(true)} data-testid="account-archive-dialog-anyway">
					{archiveSubmitting ? i18nMsg('accounts-archiving', 'Archivage…') : i18nMsg('accounts-archive-anyway', 'Archiver quand même')}
				</Button>
			{:else}
				<Button variant="destructive" disabled={archiveSubmitting} onclick={() => submitArchive()} data-testid="account-archive-dialog-confirm">
					{archiveSubmitting ? i18nMsg('accounts-archiving', 'Archivage…') : i18nMsg('accounts-archive', 'Archiver')}
				</Button>
			{/if}
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : Réactiver sans le rôle (code review 14-3a, D4) -->
<Dialog.Root bind:open={clearRoleOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('accounts-reactivate-without-role', 'Réactiver sans le rôle')}</Dialog.Title>
			<Dialog.Description>
				{i18nMsg('accounts-reactivate-without-role-description', 'Le rôle de ce compte a été repris par un autre compte. Vous pouvez le réactiver sans son rôle — il restera modifiable ensuite.')}
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer class="mt-4">
			<Dialog.Close>
				<Button variant="outline" type="button" data-testid="account-clear-role-dialog-cancel">{i18nMsg('common-cancel', 'Annuler')}</Button>
			</Dialog.Close>
			<Button disabled={clearRoleSubmitting} onclick={submitReactivateWithoutRole} data-testid="account-clear-role-dialog-confirm">
				{clearRoleSubmitting ? i18nMsg('accounts-reactivating', 'Réactivation…') : i18nMsg('accounts-reactivate-without-role', 'Réactiver sans le rôle')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Story 88-1a (AC-9) : poser ou avancer, puis lever le gel d'un compte. -->
<AccountFreezeDialog
	open={freezeOpen}
	onOpenChange={(v) => (freezeOpen = v)}
	account={freezeTarget}
	today={freezeToday}
	submitting={freezeSubmitting}
	errorMsg={freezeError}
	onConfirm={submitFreeze}
/>
<AccountUnfreezeDialog
	open={unfreezeOpen}
	onOpenChange={(v) => (unfreezeOpen = v)}
	account={freezeTarget}
	today={freezeToday}
	submitting={freezeSubmitting}
	errorMsg={freezeError}
	onConfirm={submitUnfreeze}
/>
