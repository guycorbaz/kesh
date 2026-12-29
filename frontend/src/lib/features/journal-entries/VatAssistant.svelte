<!--
  Story 82-1b (#396 b, c) — l'**Assistant TVA** de la saisie d'une écriture, *Achat* ou *Vente* :
  compte, code TVA (proposé par le compte, sélecteur partagé de 81-1d), montant de la pièce (HT
  ou TTC selon la convention de l'année), TVA facturée facultative, contrepartie et, en devise,
  cours. « Insérer les lignes » appelle la route de 82-1a, qui calcule les lignes codées ;
  l'écran ne fait que les convertir au cours (devise) et les remettre au formulaire.

  - Ce qu'on ne voit pas ne part pas : TVA facturée et code d'un champ masqué sont omis du corps,
    la saisie est gardée (C-82-1b-12).
  - Une réponse périmée (corps ou cours changés, autre appel parti) n'insère rien.
  - Ce qui suit l'insertion (avertissements, « Montant lu comme », code retenu) ne s'annonce que
    si les lignes sont entrées : `settled(applied)` (C-82-1b-8).
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { ChevronDown, ChevronRight } from '@lucide/svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { estDateStockable } from '$lib/shared/utils/date-filtre';
	import { accountCurrency, type AccountResponse } from '$lib/features/accounts/accounts.types';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import { proposeVatCode } from '$lib/features/vat-codes/vat-codes.api';
	import { texteDeValeur } from '$lib/features/vat-codes/vat-code-select';
	import type { VatCodeProposal, VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
	import { accountsForCurrencies, applyLookup, monthOf, newForeign, type LineForeign } from './fx-lines';
	import { readRate } from './fx';
	import { foreignProblemMessage } from './fx-refusals';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import { peutAllerAuxActivites, type SegmentDAvertissement } from './vat-entry-warnings';
	import { postVatAssistant } from './journal-entries.api';
	import type { VatAssistantKind } from './journal-entries.types';
	import type { LookupResult } from './rate-lookup';
	import {
		amountLabel,
		amountProblem,
		assistantCodes,
		assistantDescription,
		assistantWarningSegments,
		buildAssistantRequest,
		codeSelectorShown,
		invoicedVatHiddenCause,
		invoicedVatProblem,
		knownStatus,
		readAssistantAmount,
		readInvoicedVat,
		responseLabelKind,
		responseToDrafts,
		statusFromResponse,
		statusLabelKind,
		assistantMethod,
		ASSISTANT_JURISDICTION,
		type AmountLabelKind,
		type VatAssistantResult
	} from './vat-assistant';
	import AccountAutocomplete from './AccountAutocomplete.svelte';

	interface Props {
		accounts: AccountResponse[];
		accountsLoadError: boolean;
		/** Story 89-8 (D3-bis) : relance le seul chargement des comptes (« Réessayer »). Obligatoire : un relais oublié ne se compile pas. */
		onRetryAccounts: () => void;
		onApply: (result: VatAssistantResult) => void;
		/** Story 37-3b (S5) — société multi-devises : un des comptes peut être en devise. */
		multiCurrency?: boolean;
		/** La date de l'écriture du formulaire. */
		entryDate?: string;
		/** Story 37-3b (S5) — le `lookup` mémoïsé du formulaire (aucun second cache). */
		lookupRate?: (currency: string, date: string) => Promise<LookupResult>;
		/** Les codes TVA tenus par le formulaire (liste datée de 81-5a, `atDate`). */
		vatCodes?: readonly VatCodeResponse[];
		/** Le statut TVA tenu par le formulaire (`null` : non lu ou illisible). */
		vatStatus?: VatStatusResponse | null;
		/** Un compte ou un montant est saisi (#1317 : la sortie du formulaire le demande). */
		hasInput?: boolean;
	}

	let {
		accounts,
		accountsLoadError,
		onRetryAccounts,
		onApply,
		multiCurrency = false,
		entryDate = '',
		lookupRate = undefined,
		vatCodes = [],
		vatStatus = null,
		hasInput = $bindable(false)
	}: Props = $props();
	// fx-filtre-comptes : exempté — en multi-devises, ses deux sélecteurs offrent les
	// comptes en devise (`excludeForeignCurrency = false`) et l'assistant restreint
	// lui-même à CHF plus une devise (37-3b, S5) ; en mono-devise, le défaut filtre.

	const uid = $props.id();

	let expanded = $state(false);
	let kind = $state<VatAssistantKind>('purchase');
	let accountId = $state<number | null>(null);
	let counterpartyAccountId = $state<number | null>(null);
	let amount = $state('');
	let invoicedVat = $state('');
	/** Le code **choisi** ; `null` : la proposition du compte. */
	let chosenCodeId = $state<number | null>(null);
	$effect(() => {
		hasInput =
			accountId !== null || counterpartyAccountId !== null || amount.trim() !== '' || invoicedVat.trim() !== '';
	});
	let insertRef = $state<HTMLElement | null>(null);

	const dateValid = $derived(estDateStockable(entryDate));
	/**
	 * Le statut corrigé par la réponse après l'avis « convention changée » (revue de code P1, L-4),
	 * tenu jusqu'au prochain changement de date ou de statut : sélecteur, TVA facturée et libellé
	 * suivent alors la convention rendue.
	 */
	let heldKnown = $state<VatStatusResponse | null>(null);
	/** Le statut connu : lu, et de la date de l'écriture (AC-2) ; ou celui tenu après l'avis. */
	const known = $derived(heldKnown ?? knownStatus(vatStatus, entryDate));
	/** Le genre du libellé rendu par la route, tenu jusqu'au prochain changement de date ou de statut. */
	let heldLabelKind = $state<AmountLabelKind | null>(null);
	$effect(() => {
		void entryDate;
		void vatStatus;
		untrack(() => {
			heldLabelKind = null;
			heldKnown = null;
		});
	});
	const labelKind = $derived(heldLabelKind ?? statusLabelKind(known));

	// --- Code TVA (AC-1) -------------------------------------------------------
	const reduced = $derived(assistantCodes(vatCodes, kind, known));
	const selectorShown = $derived(codeSelectorShown(reduced, kind, known));
	const method = $derived(assistantMethod(known));

	/** Un code choisi qui sort de la liste par le filtre de genre revient à la proposition. */
	$effect(() => {
		const id = chosenCodeId;
		if (id === null) return;
		if (vatCodes.some((c) => c.id === id) && !reduced.some((c) => c.id === id)) {
			untrack(() => (chosenCodeId = null));
		}
	});

	let proposal = $state<Pick<VatCodeProposal, 'vatCodeId' | 'source'> | null>(null);
	let proposalToken = 0;
	/** La proposition du compte à la date, relue tant que rien n'est choisi (jeton : la dernière gagne). */
	$effect(() => {
		const id = accountId;
		const date = entryDate;
		void kind;
		const shown = selectorShown;
		const chosen = chosenCodeId;
		const token = ++proposalToken;
		if (id === null || !estDateStockable(date) || !shown || chosen !== null) {
			untrack(() => (proposal = null));
			return;
		}
		untrack(() => {
			void proposeVatCode(id, date).then(
				(r) => {
					if (token === proposalToken) proposal = { vatCodeId: r.vatCodeId, source: r.source };
				},
				() => {
					if (token === proposalToken) proposal = null;
				}
			);
		});
	});
	/** La proposition affichée : `null` si elle n'est pas dans la liste offerte. */
	const proposalValue = $derived(
		proposal !== null && proposal.vatCodeId !== null && reduced.some((c) => c.id === proposal!.vatCodeId)
			? proposal.vatCodeId
			: null
	);
	const selectValue = $derived(chosenCodeId ?? proposalValue);
	const selectProvenance = $derived(chosenCodeId === null && proposalValue !== null ? (proposal?.source ?? null) : null);

	function chooseCode(id: number | null) {
		// « Aucune » ramène à la proposition : la route ne reçoit pas « aucun code ».
		chosenCodeId = id;
	}

	function setKind(k: VatAssistantKind) {
		if (k === kind) return;
		kind = k;
		chosenCodeId = null;
		invoicedVat = '';
		shown = null;
	}

	// --- Montants (AC-2) -------------------------------------------------------
	const amountReading = $derived(readAssistantAmount(amount));
	const amountIssue = $derived(amountProblem(amountReading));
	const chosenCode = $derived(
		selectorShown && chosenCodeId !== null ? (vatCodes.find((c) => c.id === chosenCodeId) ?? null) : null
	);
	/** Le code proposé affiché dans le champ (« Selon compte : … »), ou `null`. */
	const proposedCode = $derived(
		selectorShown && chosenCodeId === null && proposalValue !== null
			? (reduced.find((c) => c.id === proposalValue) ?? null)
			: null
	);
	// Revue de code P1 (L-3) : le code affiché, choisi ou proposé, décide de la TVA facturée.
	// Story 82-6 (AC-3) : la cause du masquage, d'où l'avis d'une TVA facturée saisie puis masquée ;
	// offerte si et seulement si la cause est `null` (une seule règle, `invoicedVatHiddenCause`).
	const invoicedHiddenCause = $derived(invoicedVatHiddenCause(known, chosenCode ?? proposedCode));
	const invoicedShown = $derived(invoicedHiddenCause === null);
	/** La TVA facturée saisie mais masquée, donc non envoyée : la cause, ou `null` (aucun avis). */
	const invoicedDropped = $derived(
		invoicedHiddenCause !== null && invoicedVat.trim() !== '' ? invoicedHiddenCause : null
	);
	const invoicedReading = $derived(readInvoicedVat(invoicedVat));
	const invoicedIssue = $derived(invoicedShown ? invoicedVatProblem(invoicedReading.kind) : null);

	// --- Devise (AC-5, 37-3b) ---------------------------------------------------
	function currencyOf(id: number | null): string | null {
		if (id === null) return null;
		const a = accounts.find((x) => x.id === id);
		return a ? accountCurrency(a) : null;
	}
	const accountCur = $derived(multiCurrency ? currencyOf(accountId) : null);
	const counterpartyCur = $derived(multiCurrency ? currencyOf(counterpartyAccountId) : null);
	const twoCurrencies = $derived(accountCur !== null && counterpartyCur !== null && accountCur !== counterpartyCur);
	const fxCurrency = $derived(twoCurrencies ? null : (accountCur ?? counterpartyCur));
	const accountOptions = $derived(
		accountsForCurrencies(accounts, counterpartyCur ? new Set([counterpartyCur]) : null)
	);
	const counterpartyOptions = $derived(accountsForCurrencies(accounts, accountCur ? new Set([accountCur]) : null));

	let fxTemplate = $state<LineForeign | null>(null);
	let fxLookupToken = 0;
	$effect(() => {
		const currency = fxCurrency;
		const date = entryDate;
		if (currency === null) {
			fxTemplate = null;
			return;
		}
		untrack(() => {
			if (fxTemplate === null || fxTemplate.currency !== currency) fxTemplate = newForeign(currency);
		});
		if (!lookupRate || !/^\d{4}-\d{2}-\d{2}$/.test(date)) return;
		const token = ++fxLookupToken;
		void lookupRate(currency, date).then((r) => {
			if (token !== fxLookupToken || fxTemplate === null) return;
			fxTemplate = applyLookup(fxTemplate, monthOf(date), r.outcome);
		});
	});
	// Revue de code P1 (L-1) : un cours vide (lecture en cours, aucun cours du mois) n'est pas
	// « invalide » — il se dit par le motif du bouton ; seul un cours illisible l'est.
	const fxRateReading = $derived(fxTemplate === null ? undefined : readRate(fxTemplate.rate));
	const fxRateEmpty = $derived(fxRateReading === 'empty');
	const fxRateInvalid = $derived(fxRateReading === null);
	const fxRateValid = $derived(!fxRateEmpty && !fxRateInvalid);

	// --- Bouton (AC-3) ---------------------------------------------------------
	const sameAccount = $derived(accountId !== null && accountId === counterpartyAccountId);
	/** Le motif de désactivation affiché à côté du bouton ; `null` : rien à dire (ou dit sous un champ). */
	const reason = $derived.by((): string | null => {
		if (!dateValid) return i18nMsg('journal-entries-vat-assistant-date-invalid', 'Saisissez une date d’écriture valide.');
		if (accountId === null || counterpartyAccountId === null || amount.trim() === '') {
			return i18nMsg(
				'journal-entries-vat-assistant-incomplete',
				'Choisissez le compte et la contrepartie, puis saisissez le montant.'
			);
		}
		if (sameAccount) {
			return i18nMsg(
				'journal-entries-vat-assistant-same-account',
				'Le compte et la contrepartie doivent être différents.'
			);
		}
		if (fxRateEmpty) {
			return i18nMsg('journal-entries-vat-assistant-fx-rate-missing', 'Saisissez le cours de la devise.');
		}
		return null;
	});
	// Story 89-8 (reportée de l'ancien assistant d'achat à la fusion de la v0.25.0) : liste des
	// comptes en échec, rien ne s'insère (comme le reste du formulaire).
	const canInsert = $derived(
		!accountsLoadError &&
			reason === null &&
			amountReading.usable &&
			invoicedIssue === null &&
			!twoCurrencies &&
			fxRateValid
	);

	/** Le corps que l'état courant enverrait, ou `null`. */
	function currentBody() {
		if (!canInsert || accountId === null || counterpartyAccountId === null || amountReading.payload === null) return null;
		return buildAssistantRequest({
			kind,
			date: entryDate,
			accountId,
			counterpartyAccountId,
			vatCodeId: selectorShown ? chosenCodeId : null,
			amount: amountReading.payload,
			invoicedVat: invoicedShown ? invoicedReading.payload : null
		});
	}
	function snapshotOf(body: ReturnType<typeof currentBody>): string {
		return JSON.stringify([body, fxTemplate?.rate ?? null]);
	}

	// --- Résultat ----------------------------------------------------------------
	type Shown = {
		warnings: SegmentDAvertissement[][];
		amountRead: string | null;
		retained: string | null;
	};
	/** Ce qui s'affiche après une insertion confirmée (`settled(true)`). */
	let shown = $state<Shown | null>(null);
	/** Refus ou erreur de l'appel (message du serveur tel quel). */
	let failure = $state<string | null>(null);
	let modeChanged = $state(false);
	let busy = $state(false);
	let callToken = 0;

	// La saisie change : avertissements, avis et refus s'effacent.
	$effect(() => {
		void [kind, accountId, counterpartyAccountId, amount, invoicedVat, chosenCodeId, fxTemplate?.rate];
		untrack(() => {
			shown = null;
			failure = null;
			modeChanged = false;
		});
	});

	async function insert() {
		if (busy) return;
		const body = currentBody();
		if (body === null) return;
		const snapshot = snapshotOf(body);
		const token = ++callToken;
		busy = true;
		shown = null;
		failure = null;
		modeChanged = false;
		const knownAtCall = known;
		const wasKnown = knownAtCall !== null;
		const displayed = labelKind;
		try {
			const r = await postVatAssistant(body);
			if (token !== callToken || snapshotOf(currentBody()) !== snapshot) return;
			const returned = responseLabelKind(r);
			if (knownAtCall !== null && returned !== displayed) {
				heldLabelKind = returned;
				heldKnown = statusFromResponse(knownAtCall, r);
				modeChanged = true;
				return;
			}
			if (!wasKnown) heldLabelKind = returned;
			const conv = responseToDrafts(r, accounts, fxTemplate === null ? null : { template: fxTemplate });
			if ('error' in conv) {
				failure =
					conv.error === 'TWO_CURRENCIES'
						? i18nMsg(
								'journal-entries-vat-two-currencies',
								'Le compte et la contrepartie sont dans deux devises différentes : une écriture ne porte qu’une devise étrangère.'
							)
						: foreignProblemMessage(conv.error);
				return;
			}
			const vatCodeId = r.vatCodeId ?? null;
			const pending: Shown = {
				// Story 86-3 (AC-13, AC-14) : l'activité résolue par le magasin de 86-2, chargé par
				// `VatCodeSelect` ; les noms du chemin liés pour l'Administrateur (règle VO7).
				warnings: assistantWarningSegments(
					r.warnings,
					conv.lines.length,
					fxTemplate?.currency ?? null,
					(id) => ActivitesDeLaSociete.parId(id),
					peutAllerAuxActivites(authState.currentUser?.role)
				),
				amountRead: wasKnown
					? null
					: i18nMsg('journal-entries-vat-assistant-amount-read', 'Montant lu comme : { $label }', {
							label: amountLabel(returned)
						}),
				retained:
					vatCodeId === null
						? null
						: texteDeValeur({
								value: vatCodeId,
								provenance: r.codeSource === 'account' || r.codeSource === 'equivalence' ? r.codeSource : null,
								accountDefault: null,
								codes: vatCodes,
								method: r.method,
								locale: i18nLocale()
							})
			};
			let done = false;
			onApply({
				lines: conv.lines,
				description: assistantDescription(kind, vatCodeId, vatCodes),
				journal: kind === 'purchase' ? 'Achats' : 'Ventes',
				settled: (applied: boolean) => {
					if (done) return;
					done = true;
					shown = applied ? pending : null;
				}
			});
		} catch (err) {
			if (token !== callToken) return;
			failure =
				isApiError(err) && typeof err.message === 'string' && err.message.trim() !== ''
					? err.message
					: i18nMsg('journal-entries-vat-assistant-network-error', 'Le calcul de l’assistant n’a pas abouti : réessayez');
			insertRef?.focus();
		} finally {
			if (token === callToken) busy = false;
		}
	}

	/**
	 * Revue de code P1 (M-1) : chaque motif de désactivation affiché est relié au bouton — motif
	 * général, deux devises, refus de lecture du montant, de la TVA facturée et du cours.
	 */
	const describedBy = $derived(
		[
			reason !== null ? `${uid}-reason` : undefined,
			twoCurrencies ? `${uid}-two-currencies` : undefined,
			amountIssue !== null ? `${uid}-amount-issue` : undefined,
			invoicedShown && invoicedIssue !== null ? `${uid}-invoiced-issue` : undefined,
			fxTemplate !== null && fxRateInvalid ? `${uid}-fx-rate-invalid` : undefined
		]
			.filter(Boolean)
			.join(' ') || undefined
	);
</script>

<div class="rounded-md border border-border bg-muted/20" data-testid="vat-assistant">
	<button
		type="button"
		class="flex w-full items-center gap-2 px-4 py-2 text-left text-sm font-medium"
		onclick={() => (expanded = !expanded)}
		aria-expanded={expanded}
		aria-controls="{uid}-panel"
	>
		{#if expanded}
			<ChevronDown class="h-4 w-4" />
		{:else}
			<ChevronRight class="h-4 w-4" />
		{/if}
		{i18nMsg('journal-entries-vat-assistant-title', 'Assistant TVA')}
	</button>

	{#if expanded}
		<div id="{uid}-panel" class="space-y-4 border-t border-border p-4">
			<div
				role="radiogroup"
				aria-label={i18nMsg('journal-entries-vat-assistant-title', 'Assistant TVA')}
				class="flex gap-4 text-sm"
				data-testid="vat-assistant-kind"
			>
				<label class="flex items-center gap-1">
					<input
						type="radio"
						name="{uid}-kind"
						value="purchase"
						checked={kind === 'purchase'}
						onchange={() => setKind('purchase')}
						data-testid="vat-assistant-kind-purchase"
					/>
					{i18nMsg('journal-entries-vat-assistant-kind-purchase', 'Achat')}
				</label>
				<label class="flex items-center gap-1">
					<input
						type="radio"
						name="{uid}-kind"
						value="sale"
						checked={kind === 'sale'}
						onchange={() => setKind('sale')}
						data-testid="vat-assistant-kind-sale"
					/>
					{i18nMsg('journal-entries-vat-assistant-kind-sale', 'Vente')}
				</label>
			</div>

			<div class="grid grid-cols-1 gap-4 md:grid-cols-2">
				<div>
					<label for="{uid}-account" class="mb-1 block text-sm font-medium">
						{kind === 'purchase'
							? i18nMsg('journal-entries-vat-assistant-account-purchase', 'Compte de charge')
							: i18nMsg('journal-entries-vat-assistant-account-sale', 'Compte de produit')}
					</label>
					<AccountAutocomplete
						id="{uid}-account"
						ariaLabel={kind === 'purchase'
							? i18nMsg('journal-entries-vat-assistant-account-purchase', 'Compte de charge')
							: i18nMsg('journal-entries-vat-assistant-account-sale', 'Compte de produit')}
						accounts={accountOptions}
						value={accountId}
						loadError={accountsLoadError}
						onRetry={onRetryAccounts}
						excludeForeignCurrency={!multiCurrency}
						onSelect={(id) => (accountId = id)}
					/>
				</div>
				{#if selectorShown}
					<div>
						<p class="mb-1 block text-sm font-medium">
							{i18nMsg('journal-entries-vat-assistant-code', 'Code TVA')}
						</p>
						<VatCodeSelect
							idPrefix="vat-assistant"
							label={i18nMsg('journal-entries-vat-assistant-code', 'Code TVA')}
							bind:value={() => selectValue, () => {}}
							codes={reduced}
							{kind}
							{method}
							jurisdiction={ASSISTANT_JURISDICTION}
							provenance={selectProvenance}
							onchoose={chooseCode}
						/>
					</div>
				{/if}
				<div>
					<label for="{uid}-amount" class="mb-1 block text-sm font-medium">{amountLabel(labelKind)}</label>
					<div class="flex items-center gap-2">
						<Input
							id="{uid}-amount"
							type="text"
							inputmode="decimal"
							bind:value={amount}
							data-testid="vat-assistant-amount"
							aria-invalid={amountIssue !== null ? 'true' : undefined}
							aria-describedby={amountIssue !== null ? `${uid}-amount-issue` : undefined}
							class={amountIssue !== null ? 'border-destructive' : 'tabular-nums text-right'}
							placeholder="0.00"
						/>
						{#if fxCurrency !== null}
							<span class="text-sm" data-testid="vat-assistant-amount-currency">{fxCurrency}</span>
						{/if}
					</div>
					{#if amountIssue === 'ambiguous'}
						<p id="{uid}-amount-issue" role="alert" class="mt-1 text-xs text-destructive" data-testid="vat-assistant-amount-ambiguous">
							{i18nMsg(
								'journal-entry-form-amount-ambiguous',
								'Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1\'234 pour mille deux cent trente-quatre, ou 1.2340 pour un franc vingt-trois et quatre dixièmes de centime.'
							)}
						</p>
					{:else if amountIssue === 'unreadable'}
						<p id="{uid}-amount-issue" role="alert" class="mt-1 text-xs text-destructive" data-testid="vat-assistant-amount-unreadable">
							{i18nMsg(
								'journal-entry-form-amount-unreadable',
								'Montant illisible : chiffres sans espace entre eux, apostrophe des milliers (1\'234), point ou virgule décimale, quatre décimales au plus.'
							)}
						</p>
					{:else if amountIssue === 'below-centime'}
						<p id="{uid}-amount-issue" role="alert" class="mt-1 text-xs text-destructive" data-testid="vat-assistant-amount-below-centime">
							{i18nMsg(
								'journal-entries-vat-assistant-amount-below-centime',
								'Le montant s’arrondit à 0.00 au centime : la ligne serait nulle.'
							)}
						</p>
					{/if}
				</div>
				{#if invoicedShown}
					<div>
						<label for="{uid}-invoiced" class="mb-1 block text-sm font-medium">
							{i18nMsg('journal-entries-vat-assistant-invoiced-vat', 'TVA facturée')}
						</label>
						<div class="flex items-center gap-2">
							<Input
								id="{uid}-invoiced"
								type="text"
								inputmode="decimal"
								bind:value={invoicedVat}
								data-testid="vat-assistant-invoiced-vat"
								aria-invalid={invoicedIssue !== null ? 'true' : undefined}
								aria-describedby={invoicedIssue !== null ? `${uid}-invoiced-issue` : `${uid}-invoiced-hint`}
								class={invoicedIssue !== null ? 'border-destructive' : 'tabular-nums text-right'}
								placeholder="0.00"
							/>
							<!-- Revue de code P1 (L-2) : la TVA facturée se lit, comme le montant, dans la devise de la pièce. -->
							{#if fxCurrency !== null}
								<span class="text-sm" data-testid="vat-assistant-invoiced-vat-currency">{fxCurrency}</span>
							{/if}
						</div>
						{#if invoicedIssue === 'ambiguous'}
							<p id="{uid}-invoiced-issue" role="alert" class="mt-1 text-xs text-destructive" data-testid="vat-assistant-invoiced-vat-ambiguous">
								{i18nMsg(
									'journal-entry-form-amount-ambiguous',
									'Montant ambigu : un point ou une virgule suivis de trois chiffres peuvent séparer les milliers. Écrivez 1\'234 pour mille deux cent trente-quatre, ou 1.2340 pour un franc vingt-trois et quatre dixièmes de centime.'
								)}
							</p>
						{:else if invoicedIssue === 'unreadable'}
							<p id="{uid}-invoiced-issue" role="alert" class="mt-1 text-xs text-destructive" data-testid="vat-assistant-invoiced-vat-unreadable">
								{i18nMsg(
									'journal-entry-form-amount-unreadable',
									'Montant illisible : chiffres sans espace entre eux, apostrophe des milliers (1\'234), point ou virgule décimale, quatre décimales au plus.'
								)}
							</p>
						{:else}
							<p id="{uid}-invoiced-hint" class="mt-1 text-xs text-text-muted">
								{i18nMsg(
									'journal-entries-vat-assistant-invoiced-vat-hint',
									'Facultative : la TVA de la pièce, prise telle quelle. Vide, Kesh la calcule.'
								)}
							</p>
						{/if}
					</div>
				{/if}
				<!-- Story 82-6 (AC-3) : une TVA facturée saisie que le champ masqué n'envoie pas est annoncée.
				     La valeur reste en état et revient avec le champ. Revue de code P1 (L5) : la région
				     `role="status"` est montée vide avec le panneau et se remplit ensuite, pour que le lecteur
				     d'écran annonce l'avis ; vide, elle sort du flux de la grille (`sr-only`, position absolue). -->
				<div
					role="status"
					class={invoicedDropped === null ? 'sr-only' : undefined}
					data-testid="vat-assistant-invoiced-vat-status"
				>
					{#if invoicedDropped !== null}
						<p
							class="rounded border border-warning bg-warning-soft px-2 py-1 text-xs text-warning"
							data-testid="vat-assistant-invoiced-vat-dropped"
						>
							{#if invoicedDropped === 'code'}
								{i18nMsg(
									'journal-entries-vat-assistant-invoiced-vat-dropped-code',
									'TVA facturée saisie non reprise : le code affiché n’a pas de taux ; elle n’est pas envoyée.'
								)}
							{:else}
								{i18nMsg(
									'journal-entries-vat-assistant-invoiced-vat-dropped-method',
									'TVA facturée saisie non reprise : à cette date, la TVA n’est pas réglée en méthode effective ; elle n’est pas envoyée.'
								)}
							{/if}
						</p>
					{/if}
				</div>
				<div>
					<label for="{uid}-counterparty" class="mb-1 block text-sm font-medium">
						{i18nMsg('journal-entries-vat-assistant-counterparty', 'Compte de contrepartie')}
					</label>
					<AccountAutocomplete
						id="{uid}-counterparty"
						ariaLabel={i18nMsg('journal-entries-vat-assistant-counterparty', 'Compte de contrepartie')}
						accounts={counterpartyOptions}
						value={counterpartyAccountId}
						loadError={accountsLoadError}
						onRetry={onRetryAccounts}
						excludeForeignCurrency={!multiCurrency}
						onSelect={(id) => (counterpartyAccountId = id)}
					/>
				</div>
				{#if fxTemplate !== null}
					<div>
						<label for="{uid}-fx-rate" class="mb-1 block text-sm font-medium">
							{i18nMsg('journal-entries-vat-fx-rate', 'Cours ({ $currency } → CHF)', {
								currency: fxTemplate.currency
							})}
						</label>
						<Input
							id="{uid}-fx-rate"
							type="text"
							inputmode="decimal"
							data-testid="vat-assistant-fx-rate"
							value={fxTemplate.rate}
							oninput={(e) => {
								if (fxTemplate === null) return;
								fxTemplate = {
									...fxTemplate,
									rate: (e.currentTarget as HTMLInputElement).value,
									rateProposed: false,
									touched: true
								};
							}}
							aria-invalid={fxRateInvalid ? 'true' : undefined}
							aria-describedby={fxRateInvalid ? `${uid}-fx-rate-invalid` : undefined}
							class={fxRateInvalid ? 'border-destructive' : 'tabular-nums text-right'}
							placeholder="0.0000"
						/>
						{#if fxRateInvalid}
							<p
								id="{uid}-fx-rate-invalid"
								role="alert"
								class="mt-1 text-xs text-destructive"
								data-testid="vat-assistant-fx-rate-invalid"
							>
								{i18nMsg(
									'journal-entries-fx-rate-invalid',
									'Cours invalide : strictement positif, dix décimales et 1 000 000 au plus.'
								)}
							</p>
						{/if}
					</div>
				{/if}
			</div>

			{#if twoCurrencies}
				<p id="{uid}-two-currencies" class="text-xs text-destructive" data-testid="vat-assistant-two-currencies">
					{i18nMsg(
						'journal-entries-vat-two-currencies',
						'Le compte et la contrepartie sont dans deux devises différentes : une écriture ne porte qu’une devise étrangère.'
					)}
				</p>
			{/if}

			<!-- Refus, erreurs et convention changée : région d'alerte. -->
			<div role="alert" class="text-xs text-destructive">
				{#if modeChanged}
					<p data-testid="vat-assistant-mode-changed">
						{i18nMsg(
							'journal-entries-vat-assistant-mode-changed',
							'La convention de prix de l’année a changé : vérifiez le montant'
						)}
					</p>
				{/if}
				{#if failure !== null}
					<p data-testid="vat-assistant-error">{failure}</p>
				{/if}
			</div>

			<!-- Après une insertion entrée dans le brouillon : avis et avertissements. -->
			<div role="status" class="space-y-1 text-xs" data-testid="vat-assistant-status">
				{#if shown !== null}
					{#if shown.retained !== null}
						<p data-testid="vat-assistant-retained-code">{shown.retained}</p>
					{/if}
					{#if shown.amountRead !== null}
						<p data-testid="vat-assistant-amount-read">{shown.amountRead}</p>
					{/if}
					{#each shown.warnings as w, i (i)}
						<p class="text-warning" data-testid="vat-assistant-warning">
							{#each w as segment, j (j)}{#if segment.href}<a
										href={segment.href}
										class="underline"
										data-testid="vat-assistant-warning-link">{segment.texte}</a
									>{:else}{segment.texte}{/if}{/each}
						</p>
					{/each}
				{/if}
			</div>

			<div class="flex items-center justify-end gap-3">
				{#if reason !== null}
					<p id="{uid}-reason" class="text-xs text-text-muted" data-testid="vat-assistant-reason">{reason}</p>
				{/if}
				<Button
					bind:ref={insertRef}
					type="button"
					size="sm"
					onclick={insert}
					disabled={!canInsert}
					aria-busy={busy ? 'true' : undefined}
					aria-describedby={describedBy}
					data-testid="vat-assistant-insert"
				>
					{i18nMsg('journal-entries-vat-assistant-insert', 'Insérer les lignes')}
				</Button>
			</div>
		</div>
	{/if}
</div>
