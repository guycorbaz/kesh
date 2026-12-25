<!--
  La fiche de bail (Story 80-1b) : un seul formulaire pour `/leases/new` et `/leases/{id}`.

  - Huit sections : locataire et objet, durée, loyer (historique daté), échéance, comptabilisation,
    résiliation et adaptation, garantie de loyer, remarque.
  - Les fonctions pures (contrôles, corps envoyé, place d'un refus, code TVA) sont dans
    `lease-helpers.ts` ; ici, le balisage et les appels.
  - À la charte d'interface (Story 80-1d) : chaque champ à libellé visible passe par `FormField`
    (libellé, « (facultatif) », aide, erreur sous le champ) ; les six dates sont des `DateInput`
    (forme suisse, valeur ISO liée) ; le pied porte *Annuler* puis l'action (« Créer le bail » ou
    « Enregistrer ») ; quitter une fiche modifiée demande confirmation (`guardUnsavedChanges`), et
    l'état « modifié » est rendu à la page (`dirty`, lié) pour désactiver *Archiver*.
  - Restent hors `FormField`, l'erreur reliée à la main par le snippet `fieldError`
    (`id="lease-e-<clé>"`, `role="alert"`) : les lignes du loyer et la remarque, sans libellé
    visible (écart E-9 de la fiche) ; la case de la garantie (une case à cocher) ; le code TVA,
    rendu par `VatCodeSelect` (Story 80-1c), qui pose seul son `id` et n'a ni `aria-describedby`
    ni `aria-invalid` pour son refus (écart E-11) : ce refus s'annonce par le `role="alert"`.
  - Autres écarts assumés de la fiche : `ContactPicker` ne reçoit que l'`id` (E-10) ;
    `AccountAutocomplete` reçoit `id`, `describedBy` et son libellé, sans `aria-invalid` ni
    `aria-required` (E-12) ; la lecture seule est un `<fieldset disabled>` (E-6).
  - Une date dont le texte est illisible bloque l'envoi : à chaque envoi, les drapeaux sont vidés
    puis chaque `DateInput` monté relit son texte (`commit()`), avant `validateLeaseForm`.
  - Un refus de champ se place sous son champ et porte le focus ; il s'efface dès que la valeur du
    champ change. Un refus général (avis, rechargement) est rendu à la page par `onFailure`.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { Plus, Trash2 } from '@lucide/svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { FormField } from '$lib/components/ui/form-field';
	import { DateInput } from '$lib/components/ui/date-input';
	import * as Table from '$lib/components/ui/table';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	import ContactPicker from '$lib/components/invoices/ContactPicker.svelte';
	import AccountAutocomplete from '$lib/features/journal-entries/AccountAutocomplete.svelte';
	import AccountInfo from '$lib/features/reports/AccountInfo.svelte';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import type { ContactResponse } from '$lib/features/contacts/contacts.types';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import VatCodeLabel from '$lib/features/vat-codes/VatCodeLabel.svelte';
	import { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';
	import { JURIDICTION_SUISSE, codesDeVente } from '$lib/features/vat-codes/vat-code-select';
	import { lectureDesCodes, type Lecture } from '$lib/features/accounts/vat-default';
	import { getVatSettings, getVatStatus } from '$lib/features/vat-settings/vat-settings.api';
	import type { VatSettingsResponse } from '$lib/features/vat-settings/vat-settings.types';
	import type { VatMethod } from '$lib/features/vat-codes/vat-codes.types';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatAmountOr } from '$lib/shared/utils/amount-format';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { createLease, listLeases, updateLease } from './leases.api';
	import type { LeaseListItem, LeaseResponse } from './leases.types';
	import {
		LEASE_LOOKUP_LIMIT,
		buildLeaseBody,
		emptyFormValues,
		findDuplicateLease,
		formValuesFromLease,
		leaseVatCodeHelp,
		leaseVatCodeShown,
		proposedLeaseVatCode,
		proposedRentAccountId,
		refusalPlace,
		rentWithVat,
		shouldNotifyVatCodesError,
		validateLeaseForm,
		vatCodeIdToSend,
		vatCodeIssueText,
		type ClientError,
		type LeaseFormValues,
		type ReloadMode
	} from './lease-helpers';

	/** Ce que la fiche rend à la page quand l'enregistrement échoue hors d'un champ. */
	export interface LeaseFailure {
		message: string;
		reload: ReloadMode;
		notFound?: boolean;
	}

	type Props = {
		/** La fiche lue ; absente à la création. */
		lease?: LeaseResponse | null;
		/** Le locataire de la fiche, lu par `getContact` (archivé compris). */
		tenant?: ContactResponse | null;
		/** Fiche archivée ou rôle Consultation : tout est désactivé, aucun bouton d'écriture. */
		readonly?: boolean;
		onSaved: (lease: LeaseResponse) => void;
		onFailure: (failure: LeaseFailure) => void;
		/** Appelé au début de chaque envoi : la page efface l'avis d'un échec précédent. */
		onSubmitStart?: () => void;
		/** Vrai tant que la fiche porte des modifications non enregistrées (lié, lu par la page). */
		dirty?: boolean;
	};
	let {
		lease = null,
		tenant = null,
		readonly = false,
		onSaved,
		onFailure,
		onSubmitStart,
		dirty = $bindable(false)
	}: Props = $props();

	// La fiche ne change pas sous le formulaire : la page le remonte (`{#key}`) après un rechargement.
	// svelte-ignore state_referenced_locally
	let form = $state<LeaseFormValues>(lease ? formValuesFromLease(lease) : emptyFormValues());

	// --- Modifications non enregistrées (charte FO11, Story 80-1d AC 18) -------------------------
	// L'instantané de l'état initial RÉEL : la fiche relue, ou la fiche vide plus les valeurs que le
	// formulaire propose seul (compte du loyer, code TVA), écrites aussi ici. Recalé avant `onSaved`.
	// Angle mort assumé : une date tapée et pas encore lue, ou un texte de date illisible, laisse la
	// valeur intacte : le départ n'est pas retenu.
	let initial = $state.raw<LeaseFormValues>($state.snapshot(form));
	const isDirty = $derived(!readonly && JSON.stringify(form) !== JSON.stringify(initial));
	$effect(() => {
		dirty = isDirty;
	});
	guardUnsavedChanges({ isDirty: () => isDirty });

	// --- Dates (charte FO6, Story 80-1d AC 3) ----------------------------------------------------
	/** Le texte d'une date est-il illisible ? Par clé (`startDate`, `rent-2-validFrom`…), lié à `DateInput`. */
	let dateInvalid = $state<Record<string, boolean>>({
		startDate: false,
		endDate: false,
		lastAdjustmentDate: false,
		depositDate: false
	});
	/** Les `DateInput` montés, par clé ; `null` une fois démontés (garantie décochée, ligne retirée). */
	const dateRefs: Record<string, { commit: () => void } | null | undefined> = {};
	// svelte-ignore state_referenced_locally
	let selectedContact = $state<ContactResponse | null>(tenant);
	let errors = $state<Record<string, string>>({});
	let submitting = $state(false);

	// --- Code TVA (Story 80-1c ; patron de l'article, 85-4b) ----------------------------------------
	// Les codes au jour de Zurich (`chargerParDefaut`), l'inscription de toute période
	// (`getVatSettings`) pour l'affichage du champ, et la méthode de l'année au jour de Zurich
	// (`getVatStatus`) pour le filtre du sélecteur et la proposition.
	const vatCodesLoader = new CodesALaDate();
	const vatCodesLoad = $derived(lectureDesCodes(vatCodesLoader));
	let vatSettingsLoad = $state<Lecture<VatSettingsResponse>>({ etat: 'pending' });
	/** La méthode de l'année ; `null` : société non assujettie au jour même, ou lecture en échec. */
	let vatMethod = $state<VatMethod | null>(null);
	let vatMethodRead = $state(false);
	const saleCodes = $derived(vatCodesLoad.etat === 'loaded' ? codesDeVente(vatCodesLoad.value) : []);
	const storedVatCodeId = $derived(lease?.vatCodeId ?? null);
	const vatCodeShown = $derived(leaseVatCodeShown(vatCodesLoad, vatSettingsLoad, storedVatCodeId));
	const vatCodeHelp = $derived(leaseVatCodeHelp(form.vatCodeId, saleCodes));
	/** L'avis suit la valeur relue du serveur, non le choix en cours. */
	const vatIssue = $derived(lease?.vatCodeIssue ?? null);
	/** Le loyer en vigueur TVA comprise : le code RELU, son taux au jour de Zurich. */
	const rentWithVatLine = $derived.by(() => {
		if (lease === null || storedVatCodeId === null) return null;
		const atDate = saleCodes.find((c) => c.id === storedVatCodeId)?.atDate;
		if (atDate === undefined || atDate.rate === null) return null;
		const amount = rentWithVat(lease.currentRent, atDate.rate, lease.vatCodeIssue);
		if (amount === null) return null;
		return {
			// La mise en forme des montants de l'écran (`1'081.00`), importée telle quelle.
			amount: formatAmountOr(amount, amount),
			rate: libelleTaux(atDate.rate, i18nLocale()),
			date: formatSwissDate(atDate.date)
		};
	});

	let vatCodesErrorNotified = false;
	$effect(() => {
		if (!vatCodesErrorNotified && shouldNotifyVatCodesError(vatCodesLoad.etat, readonly)) {
			vatCodesErrorNotified = true;
			notifyError(
				i18nMsg('leases-vat-codes-load-error', 'Impossible de charger les codes TVA : rechargez la page.')
			);
		}
	});

	// À la création seulement : le code des loyers exclus est proposé une fois, quand le champ
	// s'affiche et que la méthode est lue, si rien n'est choisi.
	let vatCodeProposed = false;
	$effect(() => {
		if (lease === null && !vatCodeProposed && vatCodeShown && vatMethodRead) {
			vatCodeProposed = true;
			if (form.vatCodeId === null) {
				const proposed = proposedLeaseVatCode(saleCodes, vatMethod);
				form.vatCodeId = proposed;
				// Une proposition n'est pas une saisie : l'instantané la prend aussi (AC 18).
				initial = { ...initial, vatCodeId: proposed };
			}
		}
	});

	// --- Comptes (patron de l'article, 89-8) -------------------------------------------------------
	let accounts = $state<AccountResponse[]>([]);
	let accountsLoadError = $state(false);
	let accountsLoaded = $state(false);

	async function loadAccounts() {
		try {
			// Archivés compris : un compte archivé depuis doit rester affiché (F14 l'accepte inchangé).
			accounts = await fetchAccounts(true);
			accountsLoadError = false;
			accountsLoaded = true;
		} catch {
			if (!accountsLoaded) {
				const premierEchec = !accountsLoadError;
				accountsLoadError = true;
				if (premierEchec) {
					notifyError(
						i18nMsg(
							'leases-account-load-error',
							'Impossible de charger le plan comptable : le compte du loyer ne peut pas être choisi.'
						)
					);
				}
			}
		}
	}

	// --- Fiches existantes (création seulement) : compte proposé (F7) et doublon (F16) ------------
	let lookup = $state<LeaseListItem[]>([]);
	let lookupLoaded = $state(false);

	onMount(() => {
		void loadAccounts();
		vatCodesLoader.chargerParDefaut();
		getVatSettings().then(
			(value) => (vatSettingsLoad = { etat: 'loaded', value }),
			() => (vatSettingsLoad = { etat: 'failed' })
		);
		getVatStatus().then(
			(st) => {
				vatMethod = st.subject ? (st.setting?.method ?? null) : null;
				vatMethodRead = true;
			},
			() => (vatMethodRead = true)
		);
		if (lease === null) {
			(async () => {
				try {
					const res = await listLeases({ includeArchived: true, limit: LEASE_LOOKUP_LIMIT });
					lookup = res.items;
				} catch {
					// Sans la liste : ni compte proposé ni avertissement de doublon, la saisie reste possible.
				}
				lookupLoaded = true;
			})();
		}
	});

	let accountProposed = false;
	$effect(() => {
		if (lease === null && !accountProposed && lookupLoaded && accountsLoaded) {
			accountProposed = true;
			if (form.rentAccountId === null) {
				const proposed = proposedRentAccountId(lookup, accounts);
				form.rentAccountId = proposed;
				initial = { ...initial, rentAccountId: proposed };
			}
		}
	});

	const duplicate = $derived(
		lease === null ? findDuplicateLease(lookup, form.contactId, form.objectLabel) : null
	);

	// --- Erreurs ---------------------------------------------------------------------------------
	function clientMessage(kind: ClientError): string {
		switch (kind) {
			case 'required':
				return i18nMsg('leases-err-required', 'Ce champ est obligatoire.');
			case 'ambiguous':
				return i18nMsg(
					'common-amount-ambiguous',
					"Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1'250 pour mille deux cent cinquante, ou 1.25 pour un franc vingt-cinq."
				);
			case 'negative':
				return i18nMsg('leases-err-negative', 'Le montant doit être supérieur à zéro.');
			case 'negative-deposit':
				return i18nMsg('leases-err-deposit-negative', 'La garantie ne peut pas être négative.');
			case 'invalid-notice':
				return i18nMsg('leases-err-notice-months', 'Écrivez un nombre entier de mois, de 0 à 24.');
			case 'amount-format':
				return i18nMsg('leases-err-amount-format', "Saisissez un montant en francs, par exemple 1'250.00.");
			case 'rate-format':
				return i18nMsg('leases-err-rate-format', 'Saisissez un taux en pour cent, par exemple 1.75.');
			case 'date-format':
				return i18nMsg('common-err-date-format', 'Saisissez une date au format 04.12.2026.');
		}
	}

	function clearError(key: string) {
		if (key in errors) {
			const next = { ...errors };
			delete next[key];
			errors = next;
		}
	}

	/** L'erreur d'un champ s'efface dès que sa valeur change (les `id` des champs sont `lease-f-<clé>`). */
	function onFormInput(e: Event) {
		const id = (e.target as HTMLElement | null)?.id ?? '';
		if (id.startsWith('lease-f-')) clearError(id.slice('lease-f-'.length));
	}

	const inv = (key: string) => (errors[key] ? 'true' : undefined);
	const desc = (key: string, extra?: string) => {
		const ids = [extra, errors[key] ? `lease-e-${key}` : undefined].filter(Boolean).join(' ');
		return ids === '' ? undefined : ids;
	};

	/** Le focus va au premier champ fautif, dans l'ordre du document. */
	function focusFirst(keys: string[]) {
		const els = keys
			.map((k) => document.getElementById(`lease-f-${k}`))
			.filter((el): el is HTMLElement => el !== null);
		els.sort((a, b) => (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
		els[0]?.focus();
	}

	// --- Historique du loyer ---------------------------------------------------------------------
	const MAX_RENTS = 120;
	function addRent() {
		form.rents = [...form.rents, { validFrom: '', rentAmount: '' }];
	}
	function removeRent(i: number) {
		form.rents = form.rents.filter((_, j) => j !== i);
		// Les clés d'erreur des lignes suivantes ne désignent plus les mêmes lignes.
		errors = Object.fromEntries(Object.entries(errors).filter(([k]) => !k.startsWith('rent-')));
	}
	function toggleDeposit() {
		if (!form.depositHeld) {
			form.depositAmount = '';
			form.depositBank = '';
			form.depositDate = '';
		}
	}

	// --- Envoi -----------------------------------------------------------------------------------
	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (readonly || submitting) return;
		errors = {};
		// AC 3 : l'ensemble des dates illisibles se recalcule ici, et seulement ici. Drapeaux vidés,
		// puis chaque `DateInput` MONTÉ relit son texte : il lève le drapeau d'un texte illisible et
		// pose la valeur d'une date tapée sans sortie du champ. Un champ masqué ou retiré n'y est pas.
		for (const k of Object.keys(dateInvalid)) dateInvalid[k] = false;
		for (const ref of Object.values(dateRefs)) ref?.commit();
		const invalidDates = new Set(Object.keys(dateInvalid).filter((k) => dateInvalid[k]));
		// Champ masqué (société sans inscription, codes en vol ou illisibles) : le code relu part tel quel.
		const values: LeaseFormValues = {
			...form,
			vatCodeId: vatCodeIdToSend({ shown: vatCodeShown, chosen: form.vatCodeId, stored: storedVatCodeId })
		};
		const local = validateLeaseForm(values, invalidDates);
		const keys = Object.keys(local);
		if (keys.length > 0) {
			errors = Object.fromEntries(keys.map((k) => [k, clientMessage(local[k])]));
			focusFirst(keys);
			return;
		}
		submitting = true;
		onSubmitStart?.();
		try {
			const body = buildLeaseBody(values, lease?.version);
			const saved = lease ? await updateLease(lease.id, body) : await createLease(body);
			notifySuccess(
				lease
					? i18nMsg('leases-saved', 'Fiche de bail enregistrée.')
					: i18nMsg('leases-created', 'Fiche de bail créée.')
			);
			// Recalé AVANT `onSaved` : la redirection vers la fiche créée ne doit pas être retenue.
			initial = $state.snapshot(form);
			onSaved(saved);
		} catch (err) {
			const message = errorMessageOf(err);
			const place = isApiError(err) ? refusalPlace(err.code, err.details) : { kind: 'general' as const };
			if (place.kind === 'field') {
				errors = { [place.key]: message };
				focusFirst([place.key]);
			} else if (place.kind === 'banner') {
				onFailure({ message, reload: place.reload });
			} else if (place.kind === 'notFound') {
				onFailure({ message, reload: 'aucun', notFound: true });
			} else {
				onFailure({ message, reload: 'aucun' });
			}
		} finally {
			submitting = false;
		}
	}
</script>

{#snippet fieldError(key: string)}
	{#if errors[key]}
		<p id="lease-e-{key}" role="alert" class="mt-1 text-xs text-error" data-testid="lease-error-{key}">
			{errors[key]}
		</p>
	{/if}
{/snippet}

<form onsubmit={submit} oninput={onFormInput} novalidate data-testid="lease-form" class="space-y-8">
	<fieldset disabled={readonly} class="min-w-0 space-y-8">
		<!-- Locataire et objet -->
		<section class="space-y-4" aria-labelledby="lease-sec-tenant">
			<h2 id="lease-sec-tenant" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-tenant', 'Locataire et objet')}
			</h2>
			<!-- `ContactPicker` ne reçoit que l'`id` (écart E-10) : son erreur s'affiche sous lui sans lui être reliée. -->
			<FormField
				id="lease-f-contactId"
				label={i18nMsg('leases-field-tenant', 'Locataire')}
				required
				error={errors.contactId}
			>
				{#snippet children(control)}
					<ContactPicker
						id={control.id}
						selected={selectedContact}
						onSelect={(c) => {
							selectedContact = c;
							form.contactId = c.id;
							clearError('contactId');
						}}
						placeholder={i18nMsg('leases-tenant-placeholder', 'Rechercher un contact…')}
					/>
				{/snippet}
			</FormField>
			<FormField
				id="lease-f-objectLabel"
				label={i18nMsg('leases-field-object-label', 'Objet loué')}
				required
				error={errors.objectLabel}
			>
				{#snippet children(control)}
					<Input bind:value={form.objectLabel} maxlength={255} {...control} />
				{/snippet}
			</FormField>
			<FormField
				id="lease-f-objectAddress"
				label={i18nMsg('leases-field-object-address', 'Adresse de l’objet')}
				optional
				error={errors.objectAddress}
			>
				{#snippet children(control)}
					<Input bind:value={form.objectAddress} maxlength={500} {...control} />
				{/snippet}
			</FormField>
		</section>

		<!-- Durée -->
		<section class="space-y-4" aria-labelledby="lease-sec-duration">
			<h2 id="lease-sec-duration" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-duration', 'Durée')}
			</h2>
			<FormField
				id="lease-f-startDate"
				label={i18nMsg('leases-field-start-date', 'Date d’entrée')}
				required
				error={errors.startDate}
			>
				{#snippet children(control)}
					<DateInput
						bind:value={form.startDate}
						bind:invalide={dateInvalid.startDate}
						bind:this={dateRefs.startDate}
						{...control}
					/>
				{/snippet}
			</FormField>
			<div class="flex items-center gap-2">
				<input id="lease-f-fixedTerm" type="checkbox" bind:checked={form.fixedTerm} />
				<label for="lease-f-fixedTerm" class="text-sm">
					{i18nMsg('leases-field-fixed-term', 'Durée fixe')}
				</label>
			</div>
			<!-- La fin suit la durée : obligatoire en durée fixe (le serveur refuse une durée fixe sans fin). -->
			<FormField
				id="lease-f-endDate"
				label={i18nMsg('leases-field-end-date', 'Fin du bail')}
				optional={!form.fixedTerm}
				required={form.fixedTerm}
				help={i18nMsg(
					'leases-end-help',
					'Obligatoire pour une durée fixe. Une date de fin ne résilie pas le bail.'
				)}
				error={errors.endDate}
			>
				{#snippet children(control)}
					<DateInput
						bind:value={form.endDate}
						bind:invalide={dateInvalid.endDate}
						bind:this={dateRefs.endDate}
						{...control}
					/>
				{/snippet}
			</FormField>
		</section>

		<!-- Loyer -->
		<section class="space-y-4" aria-labelledby="lease-sec-rent">
			<h2 id="lease-sec-rent" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-rent', 'Loyer')}
			</h2>
			<p id="lease-rent-help" class="text-xs text-text-muted">
				{i18nMsg(
					'leases-rent-help',
					'Le loyer en vigueur est celui de la ligne la plus récente. La première ligne prend la date d’entrée. Pour un bail ancien, saisissez la date d’entrée réelle avec le loyer actuel. Saisissez le loyer hors taxe : quand le code TVA du bail impose la TVA, la facture l’ajoute.'
				)}
			</p>
			<p class="text-xs text-text-muted">
				{i18nMsg(
					'leases-rent-charges-help',
					'Les acomptes de charges ne figurent pas sur la fiche : ils se facturent à part, par des factures séparées.'
				)}
			</p>
			<Table.Root data-testid="lease-rents">
				<Table.Header>
					<Table.Row>
						<Table.Head>{i18nMsg('leases-rent-valid-from', 'Dès le')}</Table.Head>
						<Table.Head>{i18nMsg('leases-rent-amount', 'Loyer hors taxe (CHF)')}</Table.Head>
						<Table.Head class="text-right">
							<span class="sr-only">{i18nMsg('leases-rent-actions', 'Actions')}</span>
						</Table.Head>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each form.rents as rent, i (i)}
						<Table.Row data-testid="lease-rent-row-{i}">
							<Table.Cell>
								{#if i === 0}
									<!-- La plus ancienne ligne suit toujours la date d'entrée (Q-2). -->
									<!-- Miroir désactivé : il montre la date d'entrée, toujours lisible (pas de `commit()`). -->
									<DateInput
										id="lease-f-rent-0-validFrom"
										value={form.startDate}
										disabled
										aria-label={i18nMsg('leases-rent-date-aria', 'Date, ligne { $n }', { n: 1 })}
									/>
								{:else}
									<DateInput
										id="lease-f-rent-{i}-validFrom"
										bind:value={rent.validFrom}
										bind:invalide={
											() => dateInvalid[`rent-${i}-validFrom`] ?? false,
											(v) => (dateInvalid[`rent-${i}-validFrom`] = v)
										}
										bind:this={dateRefs[`rent-${i}-validFrom`]}
										aria-label={i18nMsg('leases-rent-date-aria', 'Date, ligne { $n }', { n: i + 1 })}
										aria-invalid={inv(`rent-${i}-validFrom`)}
										aria-describedby={desc(`rent-${i}-validFrom`)}
									/>
									{@render fieldError(`rent-${i}-validFrom`)}
								{/if}
								{#if i === 0}{@render fieldError('rent-0-validFrom')}{/if}
							</Table.Cell>
							<Table.Cell>
								<Input
									id="lease-f-rent-{i}-rentAmount"
									inputmode="decimal"
									bind:value={rent.rentAmount}
									aria-label={i18nMsg('leases-rent-amount-aria', 'Loyer hors taxe, ligne { $n }', { n: i + 1 })}
									aria-invalid={inv(`rent-${i}-rentAmount`)}
									aria-describedby={desc(`rent-${i}-rentAmount`)}
								/>
								{@render fieldError(`rent-${i}-rentAmount`)}
							</Table.Cell>
							<Table.Cell class="text-right">
								{#if i > 0}
									<Button
										type="button"
										variant="ghost"
										size="sm"
										onclick={() => removeRent(i)}
										aria-label={i18nMsg('leases-rent-remove-aria', 'Retirer la ligne { $n }', { n: i + 1 })}
										data-testid="lease-rent-remove-{i}"
									>
										<Trash2 class="h-4 w-4" aria-hidden="true" />
										{i18nMsg('leases-rent-remove', 'Retirer')}
									</Button>
								{/if}
							</Table.Cell>
						</Table.Row>
					{/each}
				</Table.Body>
			</Table.Root>
			{@render fieldError('rents')}
			{#if rentWithVatLine}
				<p class="text-sm text-text-muted" data-testid="lease-rent-with-vat">
					{i18nMsg(
						'leases-rent-with-vat',
						'Loyer en vigueur TVA comprise : CHF { $amount } (TVA { $rate } au { $date }), à titre indicatif.',
						{
							amount: rentWithVatLine.amount,
							rate: rentWithVatLine.rate,
							date: rentWithVatLine.date
						}
					)}
				</p>
			{/if}
			{#if !readonly}
				<Button
					id="lease-f-rents"
					type="button"
					variant="outline"
					size="sm"
					onclick={addRent}
					disabled={form.rents.length >= MAX_RENTS}
					data-testid="lease-rent-add"
				>
					<Plus class="h-4 w-4" aria-hidden="true" />
					{i18nMsg('leases-rent-add', 'Ajouter une ligne')}
				</Button>
			{/if}
		</section>

		<!-- Échéance -->
		<section class="space-y-4" aria-labelledby="lease-sec-due">
			<h2 id="lease-sec-due" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-due', 'Échéance')}
			</h2>
			<FormField
				id="lease-f-dueTerms"
				label={i18nMsg('leases-field-due-terms', 'Échéance du loyer')}
				optional
				help={i18nMsg(
					'leases-due-help',
					'Information seulement : Kesh date les factures du lot du 1er du mois, quoi que dise ce champ.'
				)}
				error={errors.dueTerms}
			>
				{#snippet children(control)}
					<Input
						bind:value={form.dueTerms}
						maxlength={255}
						placeholder={i18nMsg('leases-due-placeholder', 'payable d’avance le 1er du mois')}
						{...control}
					/>
				{/snippet}
			</FormField>
		</section>

		<!-- Comptabilisation -->
		<section class="space-y-4" aria-labelledby="lease-sec-accounting">
			<h2 id="lease-sec-accounting" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-accounting', 'Comptabilisation')}
			</h2>
			<!-- `AccountAutocomplete` reçoit `id`, `describedBy` et son libellé comme nom accessible ;
			     ni `aria-invalid` pour une erreur du formulaire ni `aria-required` (écart E-12). -->
			<FormField
				id="lease-f-rentAccountId"
				label={i18nMsg('leases-field-account', 'Compte du loyer')}
				required
				help={i18nMsg(
					'leases-account-help',
					'Un compte de produit imputable, en CHF. Kesh ne crée aucun compte : au besoin, créez un compte « Produits des loyers » au plan comptable.'
				)}
				error={errors.rentAccountId}
			>
				{#snippet children(control)}
					<div class="flex items-center gap-2">
						<div class="min-w-0 flex-1">
							<AccountAutocomplete
								id={control.id}
								describedBy={control['aria-describedby']}
								ariaLabel={i18nMsg('leases-field-account', 'Compte du loyer')}
								{accounts}
								value={form.rentAccountId}
								loadError={accountsLoadError}
								onRetry={() => void loadAccounts()}
								disabled={readonly}
								requiredAccountType="Revenue"
								onSelect={(id) => {
									form.rentAccountId = id;
									clearError('rentAccountId');
								}}
							/>
						</div>
						<AccountInfo accountId={form.rentAccountId} newTab testId="lease-account-info" />
					</div>
				{/snippet}
			</FormField>
			{#if vatCodeShown}
				<div>
					<!-- En lecture seule, aucun champ à nommer : le titre n'est pas un `<label>` (un
					     `<label for>` ne nomme pas un `<p>`). -->
					<svelte:element
						this={readonly ? 'span' : 'label'}
						for={readonly ? undefined : 'lease-f-vat-code'}
						class="text-sm font-medium"
						data-testid="lease-vat-code-title"
					>
						{i18nMsg('leases-field-vat-code', 'Code TVA (facultatif)')}
					</svelte:element>
					{#if readonly}
						<!-- Lecture seule (Consultation, fiche archivée) : le libellé du code, pas de sélecteur désactivé. -->
						<p class="mt-1 text-sm">
							<VatCodeLabel codeId={storedVatCodeId} codes={saleCodes} testid="lease-vat-code-label" />
						</p>
					{:else}
						<div class="mt-1">
							<VatCodeSelect
								bind:value={form.vatCodeId}
								stored={storedVatCodeId}
								codes={saleCodes}
								method={vatMethod}
								accountType="Revenue"
								jurisdiction={JURIDICTION_SUISSE}
								idPrefix="lease-f"
								label={i18nMsg('leases-field-vat-code', 'Code TVA (facultatif)')}
								hint={vatCodeHelp}
								onchoose={() => clearError('vat-code')}
							/>
						</div>
					{/if}
					{@render fieldError('vat-code')}
				</div>
			{/if}
			{#if vatIssue !== null && lease?.active}
				<p
					class="rounded bg-badge-warning px-2 py-1 text-xs text-badge-warning-text"
					data-testid="lease-vat-code-issue"
				>
					{vatCodeIssueText(vatIssue)}
				</p>
			{/if}
		</section>

		<!-- Résiliation et adaptation -->
		<section class="space-y-4" aria-labelledby="lease-sec-termination">
			<h2 id="lease-sec-termination" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-termination', 'Résiliation et adaptation')}
			</h2>
			<p class="text-xs text-text-muted">
				{i18nMsg(
					'leases-termination-help',
					'Information seulement : Kesh ne calcule ni l’adaptation du loyer ni les délais de résiliation.'
				)}
			</p>
			<FormField
				id="lease-f-noticeMonths"
				label={i18nMsg('leases-field-notice-months', 'Préavis (mois)')}
				optional
				error={errors.noticeMonths}
			>
				{#snippet children(control)}
					<Input inputmode="numeric" bind:value={form.noticeMonths} {...control} />
				{/snippet}
			</FormField>
			<FormField
				id="lease-f-terminationTerms"
				label={i18nMsg('leases-field-termination-terms', 'Termes de résiliation')}
				optional
				error={errors.terminationTerms}
			>
				{#snippet children(control)}
					<Input bind:value={form.terminationTerms} maxlength={255} {...control} />
				{/snippet}
			</FormField>
			<FormField
				id="lease-f-referenceRate"
				label={i18nMsg('leases-field-reference-rate', 'Taux de référence (%)')}
				optional
				error={errors.referenceRate}
			>
				{#snippet children(control)}
					<Input inputmode="decimal" bind:value={form.referenceRate} {...control} />
				{/snippet}
			</FormField>
			<FormField
				id="lease-f-cpiAtSignature"
				label={i18nMsg('leases-field-cpi', 'Indice des prix (IPC) à la signature')}
				optional
				error={errors.cpiAtSignature}
			>
				{#snippet children(control)}
					<Input bind:value={form.cpiAtSignature} maxlength={64} {...control} />
				{/snippet}
			</FormField>
			<FormField
				id="lease-f-lastAdjustmentDate"
				label={i18nMsg('leases-field-last-adjustment', 'Dernière adaptation du loyer')}
				optional
				error={errors.lastAdjustmentDate}
			>
				{#snippet children(control)}
					<DateInput
						bind:value={form.lastAdjustmentDate}
						bind:invalide={dateInvalid.lastAdjustmentDate}
						bind:this={dateRefs.lastAdjustmentDate}
						{...control}
					/>
				{/snippet}
			</FormField>
		</section>

		<!-- Garantie de loyer -->
		<section class="space-y-4" aria-labelledby="lease-sec-deposit">
			<h2 id="lease-sec-deposit" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-deposit', 'Garantie de loyer')}
			</h2>
			<div class="flex items-center gap-2">
				<input
					id="lease-f-depositHeld"
					type="checkbox"
					bind:checked={form.depositHeld}
					onchange={toggleDeposit}
					aria-invalid={inv('depositHeld')}
					aria-describedby={desc('depositHeld', 'lease-deposit-help')}
				/>
				<label for="lease-f-depositHeld" class="text-sm">
					{i18nMsg('leases-field-deposit-held', 'Une garantie de loyer est détenue')}
				</label>
			</div>
			<p id="lease-deposit-help" class="text-xs text-text-muted">
				{i18nMsg(
					'leases-deposit-help',
					'Pour information seulement : Kesh n’écrit aucune écriture pour la garantie.'
				)}
			</p>
			{@render fieldError('depositHeld')}
			{#if form.depositHeld}
				<FormField
					id="lease-f-depositAmount"
					label={i18nMsg('leases-field-deposit-amount', 'Montant de la garantie (CHF)')}
					optional
					error={errors.depositAmount}
				>
					{#snippet children(control)}
						<Input inputmode="decimal" bind:value={form.depositAmount} {...control} />
					{/snippet}
				</FormField>
				<FormField
					id="lease-f-depositBank"
					label={i18nMsg('leases-field-deposit-bank', 'Banque')}
					optional
					error={errors.depositBank}
				>
					{#snippet children(control)}
						<Input bind:value={form.depositBank} maxlength={255} {...control} />
					{/snippet}
				</FormField>
				<FormField
					id="lease-f-depositDate"
					label={i18nMsg('leases-field-deposit-date', 'Date de la garantie')}
					optional
					error={errors.depositDate}
				>
					{#snippet children(control)}
						<DateInput
							bind:value={form.depositDate}
							bind:invalide={dateInvalid.depositDate}
							bind:this={dateRefs.depositDate}
							{...control}
						/>
					{/snippet}
				</FormField>
			{/if}
		</section>

		<!-- Remarque -->
		<section class="space-y-4" aria-labelledby="lease-sec-remark">
			<h2 id="lease-sec-remark" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-remark', 'Remarque')}
			</h2>
			<div>
				<label for="lease-f-remark" class="sr-only">{i18nMsg('leases-section-remark', 'Remarque')}</label>
				<textarea
					id="lease-f-remark"
					bind:value={form.remark}
					maxlength={2000}
					rows="3"
					aria-invalid={inv('remark')}
					aria-describedby={desc('remark')}
					class="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
				></textarea>
				{@render fieldError('remark')}
			</div>
		</section>
	</fieldset>

	{#if duplicate}
		<p role="status" class="rounded bg-badge-warning px-3 py-2 text-sm text-badge-warning-text" data-testid="lease-duplicate-warning">
			{i18nMsg(
				'leases-duplicate-warning',
				'Ce locataire a déjà une fiche active pour cet objet. Vous pouvez enregistrer quand même.'
			)}
		</p>
	{/if}

	{#if !readonly}
		<!-- Charte BO1 : « Annuler » puis l'action, à droite ; VO2 : « Créer » enregistre une création. -->
		<div class="flex justify-end gap-2">
			<Button variant="outline" href="/leases" data-testid="lease-cancel">
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button type="submit" disabled={submitting} data-testid="lease-save">
				{#if submitting}
					{i18nMsg('common-saving', 'Enregistrement…')}
				{:else if lease}
					{i18nMsg('common-save', 'Enregistrer')}
				{:else}
					{i18nMsg('leases-create-submit', 'Créer le bail')}
				{/if}
			</Button>
		</div>
	{/if}
</form>
