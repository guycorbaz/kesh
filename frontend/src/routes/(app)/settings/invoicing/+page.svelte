<script lang="ts">
	import { onMount } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { withCurrentAccount, withoutAccountIds } from '$lib/features/accounts/account-options';
	import { listBankAccounts } from '$lib/features/bank-accounts/bank-accounts.api';
	import {
		getInvoiceSettings,
		updateInvoiceSettings,
	} from '$lib/features/invoices/invoices.api';
	import type {
		InvoiceSettingsResponse,
		JournalCode,
	} from '$lib/features/invoices/invoices.types';
	import {
		formatBlocks,
		previewInvoiceNumber,
		validateDescriptionTemplate,
		validateFormatTemplate,
	} from '$lib/features/invoices/invoice-number-format';
	import { groupMaxChanged, readGroupMax } from '$lib/features/invoices/group-settlement-max';
	import {
		ROUNDING_THRESHOLD_CEILING,
		readCentimesSetting,
		settingChanged,
	} from '$lib/features/invoices/centimes-setting';
	import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
	import {
		centimesEntryProblem,
		readCentimesEntry,
	} from '$lib/features/journal-entries/amount-entry-centimes';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import {
		isForeignCurrencyAccount,
		withoutForeignCurrency,
		type AccountResponse,
	} from '$lib/features/accounts/accounts.types';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { unSeulTypeServi } from '$lib/features/products/price-type';
	import LedgerIconLink from '$lib/features/reports/LedgerIconLink.svelte';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	import { todayInZurich } from '$lib/shared/utils/local-date';

	/**
	 * L'année de l'aperçu de numérotation : celle du jour de Zurich (#1196). L'aperçu reste un
	 * exemple ; les numéros attribués portent l'année de début de l'exercice.
	 */
	const previewYear = $derived(Number(todayInZurich().slice(0, 4)));

	const JOURNAL_CODES: JournalCode[] = ['Achats', 'Ventes', 'Banque', 'Caisse', 'OD'];

	/** Les natures d'écart soldé qui ont un compte dans les réglages (Story 25-4-d1). */
	type WriteOffKey = 'discount' | 'bankFees' | 'badDebt';

	// IDs DOM stables et HTTP-LAN-safe ($props.id() — pas de crypto.randomUUID,
	// indisponible hors contexte sécurisé sur déploiement HTTP NAS, cf. #145).
	const uid = $props.id();

	let settings = $state<InvoiceSettingsResponse | null>(null);
	let accounts = $state<AccountResponse[]>([]);
	// Story 15-6c (#474, AC8) : les comptes du grand livre liés à un compte
	// bancaire non archivé (`listBankAccounts` exclut les archivés). Story 28-4b
	// (#642, AC12, C-28-4-7) : CLOS compris — le serveur compte un compte bancaire
	// clos comme lié à son compte comptable (`first_active_bank_account_linked_to`),
	// d'où le second paramètre `includeClosed = true`. Ensemble vide si la liste
	// n'a pas pu être lue : pas de filtre, le refus serveur reste le filet.
	let bankLinkedAccountIds = $state<Set<number>>(new Set());
	let loading = $state(true);
	let submitting = $state(false);
	let loadError = $state('');

	let format = $state('');
	// Story 35-1 (#932, D3) : le format des avoirs, lu et envoyé.
	let creditNoteFormat = $state('');
	let supplierFormat = $state('');
	let descriptionTemplate = $state('');
	let receivableId = $state<number | null>(null);
	let revenueId = $state<number | null>(null);
	let vatPayableId = $state<number | null>(null);
	// Story 15-5d (C34) : le compte créanciers, que la saisie d'une facture
	// fournisseur crédite et que la garde à l'usage contrôle — sans ce champ, son
	// refus renverrait à un réglage invisible.
	let payableId = $state<number | null>(null);
	let vatRecoverableId = $state<number | null>(null);
	let vatDecompteId = $state<number | null>(null);
	let roundingId = $state<number | null>(null);
	// Story 25-4-c4-b : actif par défaut côté serveur ; relu au chargement.
	let roundTo5 = $state(true);
	// Story 25-4-e : vide = aucun seuil.
	let minimumAmount = $state('');
	// Story 48-10 (#1176, D3) — le minimum se lit comme le montant d'une écriture, sur le modèle
	// de l'écart admis ci-dessous : « 1'250 » part `1250` ; « 1.250 » (que le serveur acceptait et
	// lisait un franc vingt-cinq) est refusé comme ambigu, sous le champ, et bloque
	// l'enregistrement. Le vide reste « aucun seuil ». Revue P1 (B4, B5) : lu AU CENTIME
	// (`readCentimesEntry`), comme le message (« 2 décimales au plus ») et le serveur
	// (`scale_within(min.normalize(), 2)`) ; un seul prédicat (`minimumProblem`) commande le
	// message, le bouton et la garde de `save()`.
	let minimumReading = $derived(readCentimesEntry(minimumAmount));
	let minimumProblem = $derived(centimesEntryProblem(minimumReading));
	let minimumBlocked = $derived(minimumProblem !== null);
	let minimumError = $derived(minimumProblem ? amountEntryMessage(minimumProblem, 2) : '');
	// Story 43-7 (#823) : l'écart admis dans un règlement de plusieurs factures.
	let groupMax = $state('5.00');
	let groupMaxReading = $derived(readGroupMax(groupMax));
	/** Le refus du champ, en mots ; `''` quand la saisie est lisible. */
	let groupMaxError = $derived.by(() => {
		const r = groupMaxReading;
		if (r.ok) return '';
		switch (r.problem) {
			case 'ambiguous':
			case 'unreadable':
				return amountEntryMessage(r.problem, 2);
			case 'scale':
				return i18nMsg(
					'settings-invoicing-group-max-scale',
					"L'écart admis se règle au centime : deux décimales au plus.",
				);
			case 'range':
				return i18nMsg(
					'settings-invoicing-group-max-range',
					"L'écart admis ne peut pas dépasser 100.00.",
				);
			default:
				return i18nMsg(
					'settings-invoicing-group-max-required',
					"Indiquez l'écart admis (0 pour n'en admettre aucun).",
				);
		}
	});
	// Story 101-9a (#2050) : le seuil du compte d'arrondi. Valeur initiale vide : le champ se
	// remplit de la valeur lue (le défaut 0.05 est celui de la colonne, non une constante d'écran).
	let roundingThreshold = $state('');
	let roundingThresholdReading = $derived(
		readCentimesSetting(roundingThreshold, ROUNDING_THRESHOLD_CEILING),
	);
	/** Le refus du champ, en mots ; `''` quand la saisie est lisible. */
	let roundingThresholdError = $derived.by(() => {
		const r = roundingThresholdReading;
		if (r.ok) return '';
		switch (r.problem) {
			case 'ambiguous':
			case 'unreadable':
				return amountEntryMessage(r.problem, 2);
			case 'scale':
				return i18nMsg(
					'settings-invoicing-rounding-threshold-scale',
					'Le seuil se règle au centime : deux décimales au plus.',
				);
			case 'range':
				return i18nMsg('settings-invoicing-rounding-threshold-range', 'Le seuil va de 0 à 1.00.');
			default:
				return i18nMsg(
					'settings-invoicing-rounding-threshold-required',
					"Indiquez le seuil (0 : Kesh ne propose jamais le compte d'arrondi).",
				);
		}
	});
	// Story 25-4-d1 : les comptes des natures d'écart soldé.
	let writeOff = $state<Record<WriteOffKey, number | null>>({
		discount: null,
		bankFees: null,
		badDebt: null,
	});
	let salesJournal = $state<JournalCode>('Ventes');
	let version = $state(0);

	// Story 14-3b : comptes de config de facturation → postés à la génération
	// d'écriture, donc filtrés `postable` (protège d'un rejet en aval).
	// Story 37-3b (AC-4) : un compte désigné ne porte jamais de devise (37-1) —
	// les comptes en devise ne sont pas proposés ; une valeur en place le reste
	// (`withCurrentAccount`), avec l'avertissement de `accountOptionLabel`.
	let designatable = $derived(withoutForeignCurrency(accounts));
	let assetAccounts = $derived(
		designatable.filter((a) => a.active && a.postable && a.accountType === 'Asset'),
	);
	let revenueAccounts = $derived(
		designatable.filter((a) => a.active && a.postable && a.accountType === 'Revenue'),
	);
	let liabilityAccounts = $derived(
		designatable.filter((a) => a.active && a.postable && a.accountType === 'Liability'),
	);
	// Story 25-4-c3-a1 : un écart d'arrondi est un résultat — charge ou produit.
	let resultAccounts = $derived(
		designatable.filter(
			(a) =>
				a.active && a.postable && (a.accountType === 'Expense' || a.accountType === 'Revenue'),
		),
	);

	// Issue #271 : chaque `<select>` a SA liste, parce que chacun a sa valeur
	// courante — deux champs partageant `assetAccounts` ne réintroduisent pas le
	// même compte. Sans cela, un compte devenu non-postable après configuration
	// disparaît de ses options, s'affiche vide, et s'efface au premier `change`.
	// Story 15-6c (AC8) : le compte débiteurs et le compte créanciers ne
	// proposent pas un compte lié à un compte bancaire — filtre posé AVANT
	// `withCurrentAccount` (la valeur en place reste affichée), et sur ces deux
	// menus SEULEMENT : `assetAccounts` et `liabilityAccounts` servent aussi la TVA.
	let receivableOptions = $derived(
		withCurrentAccount(withoutAccountIds(assetAccounts, bankLinkedAccountIds), receivableId, accounts),
	);
	let revenueOptions = $derived(withCurrentAccount(revenueAccounts, revenueId, accounts));
	let vatPayableOptions = $derived(withCurrentAccount(liabilityAccounts, vatPayableId, accounts));
	// Même filtre que la TVA due (le serveur exige un passif) ; la valeur
	// courante reste proposée même devenue non imputable (#271).
	let payableOptions = $derived(
		withCurrentAccount(withoutAccountIds(liabilityAccounts, bankLinkedAccountIds), payableId, accounts),
	);
	let vatRecoverableOptions = $derived(
		withCurrentAccount(assetAccounts, vatRecoverableId, accounts),
	);
	/** Le libellé d'une option ; un compte archivé, seule valeur en place qui peut l'être, le dit (#486). */
	function accountOptionLabel(a: AccountResponse): string {
		const label = `${a.number} — ${a.name}`;
		if (isForeignCurrencyAccount(a)) {
			return `${label} ${i18nMsg('settings-invoicing-account-foreign', '(en devise : à remplacer)')}`;
		}
		return a.active
			? label
			: `${label} ${i18nMsg('settings-invoicing-account-archived', '(archivé)')}`;
	}
	let vatDecompteOptions = $derived(withCurrentAccount(liabilityAccounts, vatDecompteId, accounts));
	let roundingOptions = $derived(withCurrentAccount(resultAccounts, roundingId, accounts));
	// Story 25-4-d1 : un écart soldé est, lui aussi, un résultat — charge ou produit.
	let writeOffFields = $derived([
		{
			key: 'discount' as const,
			testid: 'settings-discount-account',
			label: i18nMsg('settings-invoicing-discount-account', "Compte d'escompte accordé"),
			options: withCurrentAccount(resultAccounts, writeOff.discount, accounts),
		},
		{
			key: 'bankFees' as const,
			testid: 'settings-bank-fees-account',
			label: i18nMsg('settings-invoicing-bank-fees-account', 'Compte de frais bancaires'),
			options: withCurrentAccount(resultAccounts, writeOff.bankFees, accounts),
		},
		{
			key: 'badDebt' as const,
			testid: 'settings-bad-debt-account',
			label: i18nMsg('settings-invoicing-bad-debt-account', 'Compte de pertes sur créances'),
			options: withCurrentAccount(resultAccounts, writeOff.badDebt, accounts),
		},
	]);

	// Story 35-1 (#932, D1, D2) — le compteur est obligatoire, mais n'est jugé que si le
	// format CHANGE : `formatBlocks` est la seule valeur que lisent l'aperçu, le champ,
	// `save()` et le bouton. Un format chargé sans compteur, laissé tel quel, n'empêche pas
	// d'enregistrer autre chose ; il reçoit une aide non bloquante (`…NoSeqHint`).
	let formatValidation = $derived(validateFormatTemplate(format));
	let formatBlocked = $derived(
		formatBlocks(formatValidation, format, settings?.invoiceNumberFormat ?? ''),
	);
	let formatNoSeqHint = $derived(!formatBlocked && formatValidation.code === 'NO_SEQ');
	let formatPreview = $derived(
		formatBlocked ? '' : previewInvoiceNumber(format, previewYear, String(previewYear), 1),
	);
	let creditNoteFormatValidation = $derived(validateFormatTemplate(creditNoteFormat));
	let creditNoteFormatBlocked = $derived(
		formatBlocks(
			creditNoteFormatValidation,
			creditNoteFormat,
			settings?.creditNoteNumberFormat ?? '',
		),
	);
	let creditNoteFormatNoSeqHint = $derived(
		!creditNoteFormatBlocked && creditNoteFormatValidation.code === 'NO_SEQ',
	);
	let creditNoteFormatPreview = $derived(
		creditNoteFormatBlocked ? '' : previewInvoiceNumber(creditNoteFormat, previewYear, String(previewYear), 1),
	);
	// Story 33-1b (#926) — le numéro interne a une forme fixe (`validate_numbering_template`).
	let supplierFormatValidation = $derived(
		validateFormatTemplate(supplierFormat, { numbering: true }),
	);
	let supplierFormatPreview = $derived(
		supplierFormatValidation.ok ? previewInvoiceNumber(supplierFormat, previewYear, '', 1) : '',
	);
	let descriptionValidation = $derived(validateDescriptionTemplate(descriptionTemplate));

	let isAdmin = $derived(authState.currentUser?.role === 'Admin');

	/** Story 56-4 (AC-9, D14) — l'icône « Grand livre » des comptes de TVA : l'exercice en cours. */
	const LEDGER_TODAY = { today: true } as const;

	/**
	 * Story 56-4 (AC-9, D12) — les valeurs de tous les champs du formulaire, en une chaîne comparable. La page
	 * les relève au chargement, après un enregistrement réussi et après le rechargement sur conflit 409
	 * (`loadedForm`) ; tant qu'elles en diffèrent, tout départ (dont l'icône « Grand livre ») passe par le
	 * dialogue de confirmation.
	 */
	function formValues(): string {
		return JSON.stringify([
			format,
			creditNoteFormat,
			supplierFormat,
			descriptionTemplate,
			receivableId,
			revenueId,
			vatPayableId,
			payableId,
			vatRecoverableId,
			vatDecompteId,
			roundingId,
			roundTo5,
			minimumAmount,
			groupMax,
			roundingThreshold,
			writeOff.discount,
			writeOff.bankFees,
			writeOff.badDebt,
			salesJournal,
		]);
	}
	/** Le relevé des champs, `null` avant le chargement (rien à garder). */
	let loadedForm = $state<string | null>(null);
	guardUnsavedChanges({ isDirty: () => loadedForm !== null && formValues() !== loadedForm });

	onMount(async () => {
		try {
			// Story 15-6c (AC8) : lancée avec les deux autres, mais son échec n'est
			// pas une erreur de chargement — il laisse simplement les menus non filtrés.
			const banks = listBankAccounts(false, true).catch(() => []);
			// Story 33-8 (#486) : archivés compris, pour que `withCurrentAccount` résolve un
			// compte désigné puis archivé ; les filtres ci-dessus ne le proposent à personne.
			const [s, a] = await Promise.all([getInvoiceSettings(), fetchAccounts(true)]);
			bankLinkedAccountIds = new Set(
				(await banks)
					.map((b) => b.journalAccountId)
					.filter((id): id is number => id !== null),
			);
			settings = s;
			accounts = a;
			format = s.invoiceNumberFormat;
			creditNoteFormat = s.creditNoteNumberFormat;
			supplierFormat = s.supplierInternalNumberFormat;
			descriptionTemplate = s.journalEntryDescriptionTemplate;
			receivableId = s.defaultReceivableAccountId;
			revenueId = s.defaultRevenueAccountId;
			vatPayableId = s.defaultVatPayableAccountId;
			payableId = s.defaultPayableAccountId;
			vatRecoverableId = s.defaultVatRecoverableAccountId;
			vatDecompteId = s.defaultVatDecompteAccountId;
			roundingId = s.defaultRoundingAccountId;
			roundTo5 = s.roundTo5Centimes;
			minimumAmount = s.minimumInvoiceAmount ?? '';
			groupMax = s.groupSettlementMaxDifference;
			roundingThreshold = s.differenceRoundingThreshold;
			writeOff = writeOffFrom(s);
			salesJournal = s.defaultSalesJournal;
			version = s.version;
			loadedForm = formValues();
		} catch (err) {
			if (isApiError(err)) loadError = err.message;
			else loadError = i18nMsg('settings-invoicing-load-error', 'Erreur de chargement');
		} finally {
			loading = false;
		}
	});

	/** Les comptes des natures d'écart soldé, tels que le serveur les rend. */
	function writeOffFrom(s: InvoiceSettingsResponse): Record<WriteOffKey, number | null> {
		return {
			discount: s.defaultDiscountAccountId,
			bankFees: s.defaultBankFeesAccountId,
			badDebt: s.defaultBadDebtAccountId,
		};
	}

	async function save() {
		if (formatBlocked) {
			notifyError(
				formatValidation.error ?? i18nMsg('settings-invoicing-format-invalid', 'Format invalide'),
			);
			return;
		}
		if (creditNoteFormatBlocked) {
			notifyError(
				creditNoteFormatValidation.error ??
					i18nMsg('settings-invoicing-format-invalid', 'Format invalide'),
			);
			return;
		}
		if (!supplierFormatValidation.ok) {
			notifyError(
				supplierFormatValidation.error ??
					i18nMsg('settings-invoicing-format-invalid', 'Format invalide'),
			);
			return;
		}
		if (!descriptionValidation.ok) {
			notifyError(
				descriptionValidation.error ??
					i18nMsg('settings-invoicing-description-invalid', 'Libellé invalide'),
			);
			return;
		}
		const groupMaxRead = groupMaxReading;
		if (!groupMaxRead.ok) {
			notifyError(groupMaxError);
			return;
		}
		const thresholdRead = roundingThresholdReading;
		if (!thresholdRead.ok) {
			notifyError(roundingThresholdError);
			return;
		}
		// Story 48-10 (D3) : Entrée sur un minimum ambigu ou illisible n'envoie rien.
		const minimumRead = minimumReading;
		if (minimumBlocked) {
			notifyError(minimumError);
			return;
		}
		submitting = true;
		try {
			const updated = await updateInvoiceSettings({
				invoiceNumberFormat: format,
				creditNoteNumberFormat: creditNoteFormat,
				supplierInternalNumberFormat: supplierFormat,
				defaultReceivableAccountId: receivableId,
				defaultRevenueAccountId: revenueId,
				defaultVatPayableAccountId: vatPayableId,
				defaultPayableAccountId: payableId,
				defaultVatRecoverableAccountId: vatRecoverableId,
				defaultVatDecompteAccountId: vatDecompteId,
				defaultRoundingAccountId: roundingId,
				roundTo5Centimes: roundTo5,
				minimumInvoiceAmount: minimumRead.kind === 'clear' ? minimumRead.payload : null,
				defaultDiscountAccountId: writeOff.discount,
				defaultBankFeesAccountId: writeOff.bankFees,
				defaultBadDebtAccountId: writeOff.badDebt,
				// Revue P1 (B1-1) : envoyé **seulement si modifié** — enregistrer un autre réglage ne
				// réécrit pas au centime affiché un plafond stocké à quatre décimales.
				...(groupMaxChanged(groupMax, settings?.groupSettlementMaxDifference)
					? { groupSettlementMaxDifference: groupMaxRead.payload }
					: {}),
				// Story 101-9a : le seuil, de même, n'est envoyé que modifié.
				...(settingChanged(
					roundingThreshold,
					settings?.differenceRoundingThreshold,
					ROUNDING_THRESHOLD_CEILING,
				)
					? { differenceRoundingThreshold: thresholdRead.payload }
					: {}),
				defaultSalesJournal: salesJournal,
				journalEntryDescriptionTemplate: descriptionTemplate,
				version,
			});
			settings = updated;
			version = updated.version;
			groupMax = updated.groupSettlementMaxDifference;
			roundingThreshold = updated.differenceRoundingThreshold;
			loadedForm = formValues();
			notifySuccess(i18nMsg('settings-invoicing-save-success', 'Configuration enregistrée'));
		} catch (err) {
			if (isApiError(err)) {
				notifyError(err.message);
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					// Reload the current settings.
					try {
						const fresh = await getInvoiceSettings();
						settings = fresh;
						format = fresh.invoiceNumberFormat;
						creditNoteFormat = fresh.creditNoteNumberFormat;
						supplierFormat = fresh.supplierInternalNumberFormat;
						descriptionTemplate = fresh.journalEntryDescriptionTemplate;
						receivableId = fresh.defaultReceivableAccountId;
						revenueId = fresh.defaultRevenueAccountId;
						vatPayableId = fresh.defaultVatPayableAccountId;
						payableId = fresh.defaultPayableAccountId;
						vatRecoverableId = fresh.defaultVatRecoverableAccountId;
						vatDecompteId = fresh.defaultVatDecompteAccountId;
						roundingId = fresh.defaultRoundingAccountId;
						roundTo5 = fresh.roundTo5Centimes;
						minimumAmount = fresh.minimumInvoiceAmount ?? '';
						groupMax = fresh.groupSettlementMaxDifference;
						roundingThreshold = fresh.differenceRoundingThreshold;
						writeOff = writeOffFrom(fresh);
						salesJournal = fresh.defaultSalesJournal;
						version = fresh.version;
						loadedForm = formValues();
					} catch {
						// keep error toast
					}
				}
			} else {
				notifyError(i18nMsg('settings-invoicing-save-error', 'Erreur lors de la sauvegarde'));
			}
		} finally {
			submitting = false;
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('settings-invoicing-title', 'Paramètres — Facturation')} — Kesh</title>
</svelte:head>

<h1 class="mb-6 text-2xl font-semibold">
	{i18nMsg('settings-invoicing-title', 'Paramètres — Facturation')}
</h1>

{#if !isAdmin}
	<p class="rounded-md border border-amber-400 bg-amber-50 px-4 py-3 text-sm text-amber-900">
		{i18nMsg('common-admin-only', 'Accès réservé aux administrateurs.')}
	</p>
{:else if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<p class="text-sm text-destructive">{loadError}</p>
{:else if settings}
	<form
		class="space-y-6"
		onsubmit={(e) => {
			e.preventDefault();
			void save();
		}}
	>
		<section class="space-y-3 rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">
				{i18nMsg('settings-invoicing-numbering-title', 'Numérotation')}
			</h2>
			<div>
				<label class="mb-1 block text-sm font-medium" for="format">
					{i18nMsg('settings-invoicing-format-label', 'Format de numérotation')}
				</label>
				<Input
					id="format"
					data-testid="settings-invoice-number-format"
					bind:value={format}
					placeholder="F-{'{YEAR}'}-{'{SEQ:04}'}"
				/>
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'settings-invoicing-format-help',
						'Placeholders : {YEAR}, {FY}, {SEQ}, {SEQ:NN} ; le compteur, {SEQ} ou {SEQ:NN}, est obligatoire',
					)}
					{i18nMsg('settings-invoicing-seq-range', '(NN entre 1 et 10)')}
				</p>
				{#if !formatBlocked}
					<p class="mt-1 text-sm" data-testid="settings-format-preview">
						{i18nMsg('settings-invoicing-format-preview-label', 'Aperçu :')}
						<span class="font-mono">{formatPreview}</span>
					</p>
					{#if formatNoSeqHint}
						<p class="mt-1 text-sm text-amber-800" data-testid="settings-format-noseq-hint">
							{formatValidation.error}
						</p>
					{/if}
				{:else}
					<p class="mt-1 text-sm text-destructive" data-testid="settings-format-error">
						{formatValidation.error}
					</p>
				{/if}
			</div>

			<div>
				<label class="mb-1 block text-sm font-medium" for="credit-note-format">
					{i18nMsg('settings-invoicing-credit-note-format-label', 'Format des avoirs')}
				</label>
				<Input
					id="credit-note-format"
					data-testid="settings-credit-note-number-format"
					bind:value={creditNoteFormat}
					placeholder="AV-{'{YEAR}'}-{'{SEQ:04}'}"
				/>
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'settings-invoicing-credit-note-format-help',
						"Mêmes placeholders que le format de numérotation des factures ; le compteur est obligatoire. S'applique aux avoirs à venir : ceux déjà émis ne changent pas.",
					)}
				</p>
				{#if !creditNoteFormatBlocked}
					<p class="mt-1 text-sm" data-testid="settings-credit-note-format-preview">
						{i18nMsg('settings-invoicing-format-preview-label', 'Aperçu :')}
						<span class="font-mono">{creditNoteFormatPreview}</span>
					</p>
					{#if creditNoteFormatNoSeqHint}
						<p
							class="mt-1 text-sm text-amber-800"
							data-testid="settings-credit-note-format-noseq-hint"
						>
							{creditNoteFormatValidation.error}
						</p>
					{/if}
				{:else}
					<p class="mt-1 text-sm text-destructive" data-testid="settings-credit-note-format-error">
						{creditNoteFormatValidation.error}
					</p>
				{/if}
			</div>

			<div>
				<label class="mb-1 block text-sm font-medium" for="supplier-format">
					{i18nMsg('settings-invoicing-supplier-format-label', 'Format des factures fournisseur')}
				</label>
				<Input
					id="supplier-format"
					data-testid="settings-supplier-internal-number-format"
					bind:value={supplierFormat}
					placeholder="FF-{'{YEAR}'}-{'{SEQ:03}'}"
				/>
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'settings-invoicing-supplier-format-help',
						"Un préfixe, {YEAR}, un séparateur, puis {SEQ} ou {SEQ:03}. S'applique aux numéros à venir : ceux déjà attribués ne changent pas.",
					)}
				</p>
				{#if supplierFormatValidation.ok}
					<p class="mt-1 text-sm" data-testid="settings-supplier-format-preview">
						{i18nMsg('settings-invoicing-format-preview-label', 'Aperçu :')}
						<span class="font-mono">{supplierFormatPreview}</span>
					</p>
				{:else}
					<p class="mt-1 text-sm text-destructive" data-testid="settings-supplier-format-error">
						{supplierFormatValidation.error}
					</p>
				{/if}
			</div>

			<div>
				<label class="mb-1 block text-sm font-medium" for="desc">
					{i18nMsg('settings-invoicing-description-template', "Libellé de l'écriture comptable")}
				</label>
				<Input
					id="desc"
					bind:value={descriptionTemplate}
					placeholder="{'{YEAR}'}-{'{INVOICE_NUMBER}'}"
				/>
				<p class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'settings-invoicing-description-help',
						'Placeholders : {YEAR}, {INVOICE_NUMBER}, {CONTACT_NAME}.',
					)}
				</p>
				{#if !descriptionValidation.ok}
					<p class="mt-1 text-sm text-destructive">{descriptionValidation.error}</p>
				{/if}
			</div>
		</section>

		<section class="space-y-3 rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">
				{i18nMsg('settings-invoicing-default-accounts-title', 'Comptes par défaut')}
			</h2>
			<div>
				<label class="mb-1 block text-sm font-medium" for="receivable">
					{i18nMsg('settings-invoicing-receivable-account', 'Compte créance client (Actif)')}
				</label>
				<select
					id="receivable"
					class="w-full rounded-md border border-border bg-white px-3 py-2 text-sm"
					bind:value={receivableId}
				>
					<option value={null}>{i18nMsg('settings-invoicing-select-none', '— Sélectionner —')}</option>
					{#each receivableOptions as a (a.id)}
						<option value={a.id}>{accountOptionLabel(a)}</option>
					{/each}
				</select>
			</div>
			<div>
				<label class="mb-1 block text-sm font-medium" for="payable">
					{i18nMsg('settings-invoicing-payable-account', 'Compte créanciers (Passif)')}
				</label>
				<select
					id="payable"
					data-testid="settings-payable-account"
					class="w-full rounded-md border border-border bg-white px-3 py-2 text-sm"
					bind:value={payableId}
				>
					<option value={null}>{i18nMsg('settings-invoicing-select-none', '— Sélectionner —')}</option>
					{#each payableOptions as a (a.id)}
						<option value={a.id}>{accountOptionLabel(a)}</option>
					{/each}
				</select>
			</div>
			<div>
				<label class="mb-1 block text-sm font-medium" for="revenue">
					{i18nMsg('settings-invoicing-revenue-account', 'Compte produit (Revenue)')}
				</label>
				<select
					id="revenue"
					class="w-full rounded-md border border-border bg-white px-3 py-2 text-sm"
					bind:value={revenueId}
				>
					<option value={null}>{i18nMsg('settings-invoicing-select-none', '— Sélectionner —')}</option>
					{#each revenueOptions as a (a.id)}
						<option value={a.id}>{accountOptionLabel(a)}</option>
					{/each}
				</select>
			</div>
			<div>
				<label class="mb-1 block text-sm font-medium" for="journal">{i18nMsg('settings-invoicing-journal', 'Journal')}</label>
				<select
					id="journal"
					class="w-full rounded-md border border-border bg-white px-3 py-2 text-sm"
					bind:value={salesJournal}
				>
					{#each JOURNAL_CODES as code (code)}
						<option value={code}>{code}</option>
					{/each}
				</select>
			</div>
		</section>

		<section class="space-y-3 rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">
				{i18nMsg('invoices-settings-vat-accounts-title', 'Comptes TVA')}
			</h2>
			<p class="text-xs text-text-muted">
				{i18nMsg(
					'invoices-settings-vat-accounts-hint',
					'Comptes utilisés pour la comptabilisation de la TVA (préparé pour le décompte AFC).',
				)}
			</p>
			<div>
				<label class="mb-1 block text-sm font-medium" for="{uid}-vat-payable">
					{i18nMsg('invoices-settings-vat-payable', 'Compte TVA due (Passif)')}
				</label>
				<!-- Story 56-4 (AC-9, D14) — l'icône « Grand livre » suit le sélecteur, sur la même ligne. -->
				<div class="flex items-center gap-2">
					<select
						id="{uid}-vat-payable"
						class="w-full min-w-0 flex-1 rounded-md border border-border bg-white px-3 py-2 text-sm"
						bind:value={vatPayableId}
					>
						<option value={null}>{i18nMsg('settings-invoicing-select-none', '— Sélectionner —')}</option>
						{#each vatPayableOptions as a (a.id)}
							<option value={a.id}>{accountOptionLabel(a)}</option>
						{/each}
					</select>
					<LedgerIconLink accountId={vatPayableId} at={LEDGER_TODAY} testId="settings-invoicing-vat-payable-ledger" />
				</div>
			</div>
			<div>
				<label class="mb-1 block text-sm font-medium" for="{uid}-vat-recoverable">
					{i18nMsg('invoices-settings-vat-recoverable', 'Compte TVA récupérable (Actif)')}
				</label>
				<!-- Story 56-4 (AC-9, D14) — l'icône « Grand livre » suit le sélecteur, sur la même ligne. -->
				<div class="flex items-center gap-2">
					<select
						id="{uid}-vat-recoverable"
						class="w-full min-w-0 flex-1 rounded-md border border-border bg-white px-3 py-2 text-sm"
						bind:value={vatRecoverableId}
					>
						<option value={null}>{i18nMsg('settings-invoicing-select-none', '— Sélectionner —')}</option>
						{#each vatRecoverableOptions as a (a.id)}
							<option value={a.id}>{accountOptionLabel(a)}</option>
						{/each}
					</select>
					<LedgerIconLink accountId={vatRecoverableId} at={LEDGER_TODAY} testId="settings-invoicing-vat-recoverable-ledger" />
				</div>
			</div>
			<div>
				<label class="mb-1 block text-sm font-medium" for="{uid}-vat-decompte">
					{i18nMsg('invoices-settings-vat-decompte', 'Compte de décompte TVA (Passif)')}
				</label>
				<!-- Story 56-4 (AC-9, D14) — l'icône « Grand livre » suit le sélecteur, sur la même ligne. -->
				<div class="flex items-center gap-2">
					<select
						id="{uid}-vat-decompte"
						class="w-full min-w-0 flex-1 rounded-md border border-border bg-white px-3 py-2 text-sm"
						bind:value={vatDecompteId}
					>
						<option value={null}>{i18nMsg('settings-invoicing-select-none', '— Sélectionner —')}</option>
						{#each vatDecompteOptions as a (a.id)}
							<option value={a.id}>{accountOptionLabel(a)}</option>
						{/each}
					</select>
					<LedgerIconLink accountId={vatDecompteId} at={LEDGER_TODAY} testId="settings-invoicing-vat-decompte-ledger" />
				</div>
			</div>
		</section>

		<section class="space-y-3 rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">
				{i18nMsg('settings-invoicing-rounding-title', "Différences d'arrondi")}
			</h2>
			<div class="flex items-start gap-2">
				<input
					id="{uid}-round5"
					type="checkbox"
					class="mt-1"
					data-testid="settings-round-to-5-centimes"
					bind:checked={roundTo5}
				/>
				<div>
					<label class="text-sm font-medium" for="{uid}-round5">
						{i18nMsg(
							'settings-invoicing-round5-label',
							'Arrondir le total des factures émises à 5 centimes',
						)}
					</label>
					<p class="text-xs text-text-muted" data-testid="settings-round5-hint">
						{i18nMsg(
							'settings-invoicing-round5-hint',
							"La facture porte une ligne « Arrondi » (123.44 → 123.45) ; l'écart s'écrit sur le compte ci-dessous. Les factures déjà émises gardent leur total.",
						)}
					</p>
				</div>
			</div>
			<p class="text-xs text-text-muted" data-testid="settings-rounding-hint">
				{i18nMsg(
					'settings-invoicing-rounding-hint',
					"Compte qui reçoit les écarts d'arrondi : celui des factures arrondies à 5 centimes, et le demi-centime au plus qu'un paiement arrondi au centime laisse sur une facture émise sans arrondi. Charge ou produit, imputable. S'il n'existe pas encore, créez-le dans le plan comptable, puis choisissez-le ici.",
				)}
			</p>
			<div>
				<label class="mb-1 block text-sm font-medium" for="{uid}-rounding">
					{i18nMsg('settings-invoicing-rounding-account', "Compte de différences d'arrondi")}
				</label>
				<select
					id="{uid}-rounding"
					data-testid="settings-rounding-account"
					class="w-full rounded-md border border-border bg-white px-3 py-2 text-sm"
					bind:value={roundingId}
				>
					<option value={null}>{i18nMsg('settings-invoicing-select-none', '— Sélectionner —')}</option>
					{#each roundingOptions as a (a.id)}
						<option value={a.id}>{accountOptionLabel(a)}</option>
					{/each}
				</select>
			</div>
		</section>

		<section class="space-y-3 rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">
				{i18nMsg('settings-invoicing-write-off-title', 'Solde du reste')}
			</h2>
			<p class="text-xs text-text-muted" data-testid="settings-write-off-hint">
				{i18nMsg(
					'settings-invoicing-write-off-hint',
					"Comptes qui reçoivent ce qui reste dû quand vous soldez une facture : l'escompte accordé au client, les frais retenus par sa banque, la perte sur un débiteur. Charge ou produit, imputable. Les plans livrés en proposent un pour chaque nature, sauf l'escompte pour les associations.",
				)}
			</p>
			{#each writeOffFields as field (field.key)}
				<div>
					<label class="mb-1 block text-sm font-medium" for="{uid}-{field.key}">
						{field.label}
					</label>
					<select
						id="{uid}-{field.key}"
						data-testid={field.testid}
						class="w-full rounded-md border border-border bg-white px-3 py-2 text-sm"
						bind:value={writeOff[field.key]}
					>
						<option value={null}>{i18nMsg('settings-invoicing-select-none', '— Sélectionner —')}</option>
						{#each field.options as a (a.id)}
							<option value={a.id}>{accountOptionLabel(a)}</option>
						{/each}
					</select>
				</div>
			{/each}
		</section>

		<section class="space-y-3 rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">
				{i18nMsg('settings-invoicing-minimum-title', 'Montant minimum')}
			</h2>
			<div>
				<label class="mb-1 block text-sm font-medium" for="{uid}-minimum">
					{i18nMsg('settings-invoicing-minimum-label', "Montant minimum d'une facture")}
				</label>
				<input
					id="{uid}-minimum"
					type="text"
					inputmode="decimal"
					data-testid="settings-minimum-invoice-amount"
					class="w-full rounded-md border bg-white px-3 py-2 text-sm"
					class:border-border={!minimumError}
					class:border-destructive={!!minimumError}
					aria-invalid={!!minimumError}
					aria-describedby={minimumError
						? `${uid}-minimum-error ${uid}-minimum-hint`
						: `${uid}-minimum-hint`}
					bind:value={minimumAmount}
				/>
				{#if minimumError}
					<p
						id="{uid}-minimum-error"
						class="mt-1 text-xs text-destructive"
						role="alert"
						data-testid="settings-minimum-invoice-amount-error"
					>
						{minimumError}
					</p>
				{/if}
				<p
					id="{uid}-minimum-hint"
					class="mt-1 text-xs text-text-muted"
					data-testid="settings-minimum-hint"
				>
					{i18nMsg(
						'settings-invoicing-minimum-hint',
						"Une facture dont le total est inférieur ne peut pas être validée. Laissez vide pour n'appliquer aucun seuil. Les avoirs ne sont pas concernés.",
					)}
				</p>
			</div>
		</section>

		<!-- Story 85-4b (AC-12, C-4b-3) — le type de prix des articles neufs : tant qu'un seul type
		     est servi (`TYPES_DE_PRIX_SERVIS`), une ligne de texte et non un sélecteur ; la valeur
		     (`defaultProductPriceType`) n'est pas envoyée (absente du corps, le serveur la garde). -->
		<section class="space-y-3 rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">
				{i18nMsg('settings-invoicing-price-type-title', 'Type de prix des articles neufs')}
			</h2>
			{#if unSeulTypeServi()}
				<p class="text-sm text-text-muted" data-testid="settings-price-type">
					{i18nMsg('products-price-type-net-only', 'Prix saisis hors taxe (HT)')}
				</p>
			{/if}
		</section>

		<section class="space-y-3 rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">
				{i18nMsg('settings-invoicing-group-max-title', 'Régler des factures depuis le relevé')}
			</h2>
			<div>
				<label class="mb-1 block text-sm font-medium" for="{uid}-group-max">
					{i18nMsg(
						'settings-invoicing-group-max-label',
						'Écart admis par le geste Régler des factures (moins-payé ou trop-perçu)',
					)}
				</label>
				<input
					id="{uid}-group-max"
					type="text"
					inputmode="decimal"
					data-testid="settings-group-max-difference"
					class="w-full rounded-md border bg-white px-3 py-2 text-sm"
					class:border-border={!groupMaxError}
					class:border-destructive={!!groupMaxError}
					aria-invalid={!!groupMaxError}
					aria-describedby={groupMaxError
						? `${uid}-group-max-error ${uid}-group-max-hint`
						: `${uid}-group-max-hint`}
					bind:value={groupMax}
				/>
				{#if groupMaxError}
					<p
						id="{uid}-group-max-error"
						class="mt-1 text-xs text-destructive"
						role="alert"
						data-testid="settings-group-max-error"
					>
						{groupMaxError}
					</p>
				{/if}
				<p
					id="{uid}-group-max-hint"
					class="mt-1 text-xs text-text-muted"
					data-testid="settings-group-max-hint"
				>
					{i18nMsg(
						'settings-invoicing-group-max-hint',
						"0 : aucun écart admis, seul l'arrondi sous le centime passe ; au plus 100.00. Au-delà de ce montant, Kesh refuse ce règlement. L'acceptation d'une proposition sans écart n'y est pas soumise ; une ligne marquée « Écart à traiter » l'est, une fois traitée.",
					)}
				</p>
			</div>
			<div>
				<label class="mb-1 block text-sm font-medium" for="{uid}-rounding-threshold">
					{i18nMsg('settings-invoicing-rounding-threshold-label', "Seuil du compte d'arrondi")}
				</label>
				<input
					id="{uid}-rounding-threshold"
					type="text"
					inputmode="decimal"
					data-testid="settings-rounding-threshold"
					class="w-full rounded-md border bg-white px-3 py-2 text-sm"
					class:border-border={!roundingThresholdError}
					class:border-destructive={!!roundingThresholdError}
					aria-invalid={!!roundingThresholdError}
					aria-describedby={roundingThresholdError
						? `${uid}-rounding-threshold-error ${uid}-rounding-threshold-hint`
						: `${uid}-rounding-threshold-hint`}
					bind:value={roundingThreshold}
				/>
				{#if roundingThresholdError}
					<p
						id="{uid}-rounding-threshold-error"
						class="mt-1 text-xs text-destructive"
						role="alert"
						data-testid="settings-rounding-threshold-error"
					>
						{roundingThresholdError}
					</p>
				{/if}
				<p
					id="{uid}-rounding-threshold-hint"
					class="mt-1 text-xs text-text-muted"
					data-testid="settings-rounding-threshold-hint"
				>
					{i18nMsg(
						'settings-invoicing-rounding-threshold-hint',
						"Jusqu'à ce montant, Kesh propose le compte de différences d'arrondi pour l'écart d'un règlement par le relevé (Régler des factures…, ou une ligne marquée des propositions) ; au-delà, un autre traitement selon le cas — frais bancaires, perte sur débiteur — ou aucun compte (voir le manuel). Vous acceptez ou modifiez le compte proposé. Un loyer payé en moins suit une autre règle (voir le manuel). De 0 à 1.00, au centime ; 0.05 par défaut. Le changer ne touche aucune écriture passée.",
					)}
				</p>
			</div>
		</section>

		<div class="flex justify-end">
			<Button
				type="submit"
				data-testid="settings-invoicing-save"
				disabled={submitting ||
					!groupMaxReading.ok ||
					!roundingThresholdReading.ok ||
					minimumBlocked ||
					formatBlocked ||
					creditNoteFormatBlocked ||
					!supplierFormatValidation.ok ||
					!descriptionValidation.ok}
			>
				{submitting
					? i18nMsg('common-saving', 'Enregistrement…')
					: i18nMsg('settings-invoicing-save', 'Enregistrer')}
			</Button>
		</div>
	</form>
{/if}
