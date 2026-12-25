<!--
  La fiche de bail (Story 80-1b) : un seul formulaire pour `/leases/new` et `/leases/{id}`.

  - Huit sections : locataire et objet, durée, loyer (historique daté), échéance, comptabilisation,
    résiliation et adaptation, garantie de loyer, remarque.
  - Les fonctions pures (contrôles, corps envoyé, place d'un refus, code TVA) sont dans
    `lease-helpers.ts` ; ici, le balisage et les appels.
  - Le code TVA (Story 80-1c) : le sélecteur unique `VatCodeSelect`, employé tel quel, sur les
    codes de vente au jour de Zurich. Il n'a ni `aria-describedby` ni `aria-invalid` pour l'avis et
    le refus rendus sous lui (écart assumé de la fiche) : le refus s'annonce par son `role="alert"`.
  - Composants du socle absents de la branche (déclarés à leurs stories de l'Epic 100) : `FormField`
    et `NativeSelect` (98-5), `DateInput` (98-6). Le libellé, le message de refus et le focus sont
    donc écrits ICI, de façon à ce que le passage à `FormField` ne change que le balisage ; les
    cinq dates sont des `<Input type="date">` (valeur ISO).
  - Un refus de champ se place sous son champ (`id="lease-e-<clé>"`, `aria-invalid`,
    `aria-describedby`) et porte le focus ; il s'efface dès que la valeur du champ change. Un refus
    général (bandeau, rechargement) est rendu à la page par `onFailure`.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { Plus, Trash2 } from '@lucide/svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Table from '$lib/components/ui/table';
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
		/** Appelé au début de chaque envoi : la page efface le bandeau d'un échec précédent. */
		onSubmitStart?: () => void;
	};
	let { lease = null, tenant = null, readonly = false, onSaved, onFailure, onSubmitStart }: Props = $props();

	// La fiche ne change pas sous le formulaire : la page le remonte (`{#key}`) après un rechargement.
	// svelte-ignore state_referenced_locally
	let form = $state<LeaseFormValues>(lease ? formValuesFromLease(lease) : emptyFormValues());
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
			if (form.vatCodeId === null) form.vatCodeId = proposedLeaseVatCode(saleCodes, vatMethod);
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
			if (form.rentAccountId === null) form.rentAccountId = proposedRentAccountId(lookup, accounts);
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
			default:
				return i18nMsg('leases-err-invalid', 'Valeur illisible.');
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
		// Champ masqué (société sans inscription, codes en vol ou illisibles) : le code relu part tel quel.
		const values: LeaseFormValues = {
			...form,
			vatCodeId: vatCodeIdToSend({ shown: vatCodeShown, chosen: form.vatCodeId, stored: storedVatCodeId })
		};
		const local = validateLeaseForm(values);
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
		<p id="lease-e-{key}" role="alert" class="mt-1 text-xs text-destructive" data-testid="lease-error-{key}">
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
			<div>
				<label for="lease-f-contactId" class="text-sm font-medium">
					{i18nMsg('leases-field-tenant', 'Locataire')} *
				</label>
				<ContactPicker
					id="lease-f-contactId"
					selected={selectedContact}
					onSelect={(c) => {
						selectedContact = c;
						form.contactId = c.id;
						clearError('contactId');
					}}
					placeholder={i18nMsg('leases-tenant-placeholder', 'Rechercher un contact…')}
				/>
				{@render fieldError('contactId')}
			</div>
			<div>
				<label for="lease-f-objectLabel" class="text-sm font-medium">
					{i18nMsg('leases-field-object-label', 'Objet loué')} *
				</label>
				<Input
					id="lease-f-objectLabel"
					bind:value={form.objectLabel}
					maxlength={255}
					aria-invalid={inv('objectLabel')}
					aria-describedby={desc('objectLabel')}
				/>
				{@render fieldError('objectLabel')}
			</div>
			<div>
				<label for="lease-f-objectAddress" class="text-sm font-medium">
					{i18nMsg('leases-field-object-address', 'Adresse de l’objet')}
				</label>
				<Input
					id="lease-f-objectAddress"
					bind:value={form.objectAddress}
					maxlength={500}
					aria-invalid={inv('objectAddress')}
					aria-describedby={desc('objectAddress')}
				/>
				{@render fieldError('objectAddress')}
			</div>
		</section>

		<!-- Durée -->
		<section class="space-y-4" aria-labelledby="lease-sec-duration">
			<h2 id="lease-sec-duration" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-duration', 'Durée')}
			</h2>
			<div>
				<label for="lease-f-startDate" class="text-sm font-medium">
					{i18nMsg('leases-field-start-date', 'Date d’entrée')} *
				</label>
				<Input
					id="lease-f-startDate"
					type="date"
					bind:value={form.startDate}
					aria-invalid={inv('startDate')}
					aria-describedby={desc('startDate')}
				/>
				{@render fieldError('startDate')}
			</div>
			<div class="flex items-center gap-2">
				<input id="lease-f-fixedTerm" type="checkbox" bind:checked={form.fixedTerm} />
				<label for="lease-f-fixedTerm" class="text-sm">
					{i18nMsg('leases-field-fixed-term', 'Durée fixe')}
				</label>
			</div>
			<div>
				<label for="lease-f-endDate" class="text-sm font-medium">
					{i18nMsg('leases-field-end-date', 'Fin du bail')}
				</label>
				<Input
					id="lease-f-endDate"
					type="date"
					bind:value={form.endDate}
					aria-invalid={inv('endDate')}
					aria-describedby={desc('endDate', 'lease-end-help')}
				/>
				<p id="lease-end-help" class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'leases-end-help',
						'Obligatoire pour une durée fixe. Une date de fin ne résilie pas le bail.'
					)}
				</p>
				{@render fieldError('endDate')}
			</div>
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
									<Input
										id="lease-f-rent-0-validFrom"
										type="date"
										value={form.startDate}
										disabled
										aria-label={i18nMsg('leases-rent-date-aria', 'Date, ligne { $n }', { n: 1 })}
									/>
								{:else}
									<Input
										id="lease-f-rent-{i}-validFrom"
										type="date"
										bind:value={rent.validFrom}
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
			<div>
				<label for="lease-f-dueTerms" class="text-sm font-medium">
					{i18nMsg('leases-field-due-terms', 'Échéance du loyer')}
				</label>
				<Input
					id="lease-f-dueTerms"
					bind:value={form.dueTerms}
					maxlength={255}
					placeholder={i18nMsg('leases-due-placeholder', 'payable d’avance le 1er du mois')}
					aria-invalid={inv('dueTerms')}
					aria-describedby={desc('dueTerms', 'lease-due-help')}
				/>
				<p id="lease-due-help" class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'leases-due-help',
						'Information seulement : Kesh date les factures du lot du 1er du mois, quoi que dise ce champ.'
					)}
				</p>
				{@render fieldError('dueTerms')}
			</div>
		</section>

		<!-- Comptabilisation -->
		<section class="space-y-4" aria-labelledby="lease-sec-accounting">
			<h2 id="lease-sec-accounting" class="text-lg font-semibold text-text">
				{i18nMsg('leases-section-accounting', 'Comptabilisation')}
			</h2>
			<div>
				<label for="lease-f-rentAccountId" class="text-sm font-medium">
					{i18nMsg('leases-field-account', 'Compte du loyer')} *
				</label>
				<div class="flex items-center gap-2">
					<div class="min-w-0 flex-1">
						<AccountAutocomplete
							id="lease-f-rentAccountId"
							describedBy={desc('rentAccountId', 'lease-account-help')}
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
				<p id="lease-account-help" class="mt-1 text-xs text-text-muted" data-testid="lease-account-help">
					{i18nMsg(
						'leases-account-help',
						'Un compte de produit imputable, en CHF. Kesh ne crée aucun compte : au besoin, créez un compte « Produits des loyers » au plan comptable.'
					)}
				</p>
				{@render fieldError('rentAccountId')}
			</div>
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
			<div>
				<label for="lease-f-noticeMonths" class="text-sm font-medium">
					{i18nMsg('leases-field-notice-months', 'Préavis (mois)')}
				</label>
				<Input
					id="lease-f-noticeMonths"
					inputmode="numeric"
					bind:value={form.noticeMonths}
					aria-invalid={inv('noticeMonths')}
					aria-describedby={desc('noticeMonths')}
				/>
				{@render fieldError('noticeMonths')}
			</div>
			<div>
				<label for="lease-f-terminationTerms" class="text-sm font-medium">
					{i18nMsg('leases-field-termination-terms', 'Termes de résiliation')}
				</label>
				<Input
					id="lease-f-terminationTerms"
					bind:value={form.terminationTerms}
					maxlength={255}
					aria-invalid={inv('terminationTerms')}
					aria-describedby={desc('terminationTerms')}
				/>
				{@render fieldError('terminationTerms')}
			</div>
			<div>
				<label for="lease-f-referenceRate" class="text-sm font-medium">
					{i18nMsg('leases-field-reference-rate', 'Taux de référence (%)')}
				</label>
				<Input
					id="lease-f-referenceRate"
					inputmode="decimal"
					bind:value={form.referenceRate}
					aria-invalid={inv('referenceRate')}
					aria-describedby={desc('referenceRate')}
				/>
				{@render fieldError('referenceRate')}
			</div>
			<div>
				<label for="lease-f-cpiAtSignature" class="text-sm font-medium">
					{i18nMsg('leases-field-cpi', 'Indice des prix (IPC) à la signature')}
				</label>
				<Input
					id="lease-f-cpiAtSignature"
					bind:value={form.cpiAtSignature}
					maxlength={64}
					aria-invalid={inv('cpiAtSignature')}
					aria-describedby={desc('cpiAtSignature')}
				/>
				{@render fieldError('cpiAtSignature')}
			</div>
			<div>
				<label for="lease-f-lastAdjustmentDate" class="text-sm font-medium">
					{i18nMsg('leases-field-last-adjustment', 'Dernière adaptation du loyer')}
				</label>
				<Input
					id="lease-f-lastAdjustmentDate"
					type="date"
					bind:value={form.lastAdjustmentDate}
					aria-invalid={inv('lastAdjustmentDate')}
					aria-describedby={desc('lastAdjustmentDate')}
				/>
				{@render fieldError('lastAdjustmentDate')}
			</div>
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
				<div>
					<label for="lease-f-depositAmount" class="text-sm font-medium">
						{i18nMsg('leases-field-deposit-amount', 'Montant de la garantie (CHF)')}
					</label>
					<Input
						id="lease-f-depositAmount"
						inputmode="decimal"
						bind:value={form.depositAmount}
						aria-invalid={inv('depositAmount')}
						aria-describedby={desc('depositAmount')}
					/>
					{@render fieldError('depositAmount')}
				</div>
				<div>
					<label for="lease-f-depositBank" class="text-sm font-medium">
						{i18nMsg('leases-field-deposit-bank', 'Banque')}
					</label>
					<Input
						id="lease-f-depositBank"
						bind:value={form.depositBank}
						maxlength={255}
						aria-invalid={inv('depositBank')}
						aria-describedby={desc('depositBank')}
					/>
					{@render fieldError('depositBank')}
				</div>
				<div>
					<label for="lease-f-depositDate" class="text-sm font-medium">
						{i18nMsg('leases-field-deposit-date', 'Date de la garantie')}
					</label>
					<Input
						id="lease-f-depositDate"
						type="date"
						bind:value={form.depositDate}
						aria-invalid={inv('depositDate')}
						aria-describedby={desc('depositDate')}
					/>
					{@render fieldError('depositDate')}
				</div>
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
		<div class="flex gap-2">
			<Button type="submit" disabled={submitting} data-testid="lease-save">
				{submitting ? i18nMsg('common-saving', 'Enregistrement…') : i18nMsg('common-save', 'Enregistrer')}
			</Button>
			<Button variant="outline" href="/leases" data-testid="lease-cancel">
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
		</div>
	{/if}
</form>
