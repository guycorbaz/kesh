<!--
  Story 8-2 T6 — Formulaire create/edit profil CSV bancaire.

  Validation client-side basique (XOR amount/debit_credit, regex preview).
  La validation complète vit côté API (CsvProfile::validate) — le client
  ne peut pas garantir l'exhaustivité (collision indices, chrono format).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { integerOf, type NumberInputValue } from '$lib/shared/utils/number-input';
	import {
		createBankProfile,
		updateBankProfile,
	} from './bank-profile.api';
	import type {
		BankProfile,
		ColumnMapping,
		CreateOrUpdateBankProfileRequest,
		DebitSign,
	} from './bank-profile.types';

	/** Clés de `columnMapping` que ce formulaire écrit ; toute autre clé du profil existant est gardée telle quelle
	 *  (Story 27-2, AC8-bis). Indispensable pour les clés que le formulaire n'écrit que dans l'un de ses deux modes
	 *  (`amount`, `debit_credit_split`) : absentes d'ici, la valeur de l'ancien profil survivrait au changement de mode
	 *  (refus `422`). Les clés écrites dans les deux modes y figurent aussi, par sûreté : le formulaire les écrase
	 *  aujourd'hui, mais ne plus les écrire dans un mode les ferait survivre. Une clé neuve montrée par le formulaire
	 *  s'ajoute ICI. */
	const OWNED_COLUMN_MAPPING_KEYS = [
		'state',
		'date', 'amount', 'debit_credit_split', 'reference', 'details', 'currency',
		'fee',
	] as const satisfies readonly (keyof ColumnMapping)[];

	/** Le mapping existant privé des clés que le formulaire possède : ce qui reste (aujourd'hui `counterparty`,
	 *  réglable par l'API seulement) est recopié tel quel, le `PUT` étant un remplacement complet. */
	function keepUnownedKeys(existing?: ColumnMapping): Partial<ColumnMapping> {
		const rest: Partial<ColumnMapping> = { ...existing };
		for (const key of OWNED_COLUMN_MAPPING_KEYS) delete rest[key];
		return rest;
	}

	type Props = {
		existing?: BankProfile;
		onSuccess?: (profile: BankProfile) => void;
		/** Lecture seule (#2177) : champs inactifs, ni bouton ni envoi. Le 403 du serveur fait foi. */
		readonly?: boolean;
	};
	let { existing, onSuccess, readonly = false }: Props = $props();

	let bankName = $state(existing?.bankName ?? '');
	let filenamePattern = $state(existing?.filenamePattern ?? '');
	let dateFormat = $state(existing?.dateFormat ?? '%Y-%m-%d');
	let decimalSeparator = $state(existing?.decimalSeparator ?? '.');
	let fieldSeparator = $state(existing?.fieldSeparator ?? ';');
	let encoding = $state(existing?.encoding ?? '');
	let headerRowCount = $state<NumberInputValue>(existing?.headerRowCount ?? 1);

	// Column mapping (XOR amount vs debit_credit_split)
	let useDebitCreditSplit = $state(
		existing?.columnMapping.debit_credit_split !== undefined,
	);
	let dateIdx = $state<NumberInputValue>(existing?.columnMapping.date ?? 0);
	let amountIdx = $state<NumberInputValue>(existing?.columnMapping.amount ?? 1);
	let debitIdx = $state<NumberInputValue>(existing?.columnMapping.debit_credit_split?.[0] ?? 1);
	let creditIdx = $state<NumberInputValue>(existing?.columnMapping.debit_credit_split?.[1] ?? 2);
	let stateIdx = $state<number | null>(existing?.columnMapping.state ?? null);
	let referenceIdx = $state<number | null>(existing?.columnMapping.reference ?? null);
	let detailsIdx = $state<number | null>(existing?.columnMapping.details ?? null);
	// Story 27-2 (#624) : colonne Devise facultative ; un champ vidé rend `null`
	// (Svelte 5), envoyé `undefined`, donc omis par `JSON.stringify`.
	let currencyIdx = $state<number | null>(existing?.columnMapping.currency ?? null);
	let feeIdx = $state<number | null>(existing?.columnMapping.fee ?? null);
	// Story 26-1 (#620) : sens des débits, réglage explicite du mode séparé.
	// État local : décocher puis recocher le mode séparé garde le choix fait.
	let debitSign = $state<DebitSign>(existing?.debitSign ?? 'positive');

	let isLoading = $state(false);
	let errorMessage = $state<string | null>(null);

	/** Champs entiers obligatoires, chacun avec son propre avis (Story 111-10, #2199). */
	type ChampEntier = 'headerRowCount' | 'date' | 'amount' | 'debit' | 'credit';
	/** Un avis par champ entier obligatoire, distinct de `errorMessage` (refus du serveur). */
	let fieldErrors = $state<Partial<Record<ChampEntier, string>>>({});
	/** Retire l'avis du seul champ saisi ; les avis des autres champs restent. */
	function clearFieldError(champ: ChampEntier): void {
		fieldErrors = { ...fieldErrors, [champ]: undefined };
	}

	async function handleSubmit(event: Event): Promise<void> {
		event.preventDefault();
		if (readonly) return;
		errorMessage = null;

		// Un champ vidé vaut `null` : sans ce contrôle il partirait tel quel au serveur.
		// Seuls les champs affichés sont lus ; les colonnes facultatives restent hors contrôle.
		const lus: Partial<Record<ChampEntier, number | null>> = {
			headerRowCount: integerOf(headerRowCount),
			date: integerOf(dateIdx),
			...(useDebitCreditSplit
				? { debit: integerOf(debitIdx), credit: integerOf(creditIdx) }
				: { amount: integerOf(amountIdx) }),
		};
		const errs: Partial<Record<ChampEntier, string>> = {};
		for (const [champ, valeur] of Object.entries(lus) as [ChampEntier, number | null][]) {
			if (valeur === null) {
				errs[champ] = i18nMsg(
					'bank-import-profile-errors-integer-required',
					'Saisissez un nombre entier.',
				);
			}
		}
		fieldErrors = errs;
		if (Object.keys(errs).length > 0) return;
		isLoading = true;

		const unowned = keepUnownedKeys(existing?.columnMapping);
		const columnMapping = useDebitCreditSplit
			? {
					...unowned,
					date: lus.date as number,
					debit_credit_split: [lus.debit as number, lus.credit as number] as [number, number],
					state: stateIdx ?? undefined,
					reference: referenceIdx ?? undefined,
					details: detailsIdx ?? undefined,
					currency: currencyIdx ?? undefined,
					fee: feeIdx ?? undefined,
				}
			: {
					...unowned,
					date: lus.date as number,
					amount: lus.amount as number,
					state: stateIdx ?? undefined,
					reference: referenceIdx ?? undefined,
					details: detailsIdx ?? undefined,
					currency: currencyIdx ?? undefined,
					fee: feeIdx ?? undefined,
				};

		const req: CreateOrUpdateBankProfileRequest = {
			bankName,
			filenamePattern: filenamePattern || null,
			columnMapping,
			dateFormat,
			decimalSeparator,
			fieldSeparator,
			encoding: encoding || null,
			headerRowCount: lus.headerRowCount as number,
			// En colonne unique, le serveur refuse `negative` : on envoie
			// toujours `positive`, quel que soit le choix resté en mémoire.
			debitSign: useDebitCreditSplit ? debitSign : 'positive',
		};

		try {
			const profile = existing
				? await updateBankProfile(existing.id, req)
				: await createBankProfile(req);
			onSuccess?.(profile);
		} catch (err) {
			if (isApiError(err)) {
				errorMessage = err.message;
			} else {
				errorMessage = i18nMsg('error-unexpected', 'Erreur inattendue.');
			}
		} finally {
			isLoading = false;
		}
	}
</script>

{#snippet avisChamp(champ: ChampEntier, testid: string)}
	{#if fieldErrors[champ]}
		<p id={testid} role="alert" class="mt-1 text-xs text-error" data-testid={testid}>
			{fieldErrors[champ]}
		</p>
	{/if}
{/snippet}

<form data-testid="bank-import-profile-form" onsubmit={handleSubmit}>
	<!-- En lecture seule, l'aspect des champs inactifs des autres écrans, posé une fois pour tous les champs. -->
	<fieldset
		class="m-0 min-w-0 border-0 p-0 [&_input:disabled]:bg-surface-alt [&_input:disabled]:text-text-muted [&_select:disabled]:bg-surface-alt [&_select:disabled]:text-text-muted"
		disabled={readonly}
	>
	<label class="block text-sm font-medium" for="bank-name-input">
		{i18nMsg('bank-import-profile-labels-bank-name', 'Nom de la banque')}
	</label>
	<input
		id="bank-name-input"
		data-testid="bank-name-input"
		type="text"
		bind:value={bankName}
		required
		class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
	/>

	<label class="mt-4 block text-sm font-medium" for="filename-pattern-input">
		{i18nMsg('bank-import-profile-labels-filename-pattern', 'Pattern filename (regex)')}
		<span class="text-xs text-text-muted">
			{i18nMsg(
				'bank-import-profile-labels-filename-pattern-help',
				'Regex case-sensitive (utilisez `(?i)` pour case-insensitive)',
			)}
		</span>
	</label>
	<input
		id="filename-pattern-input"
		data-testid="filename-pattern-input"
		type="text"
		bind:value={filenamePattern}
		class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
	/>

	<label class="mt-4 block text-sm font-medium" for="date-format-input">
		{i18nMsg('bank-import-profile-labels-date-format', 'Format date (chrono)')}
	</label>
	<input
		id="date-format-input"
		data-testid="date-format-input"
		type="text"
		bind:value={dateFormat}
		required
		class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
	/>

	<div class="mt-4 grid grid-cols-2 gap-4">
		<div>
			<label class="block text-sm font-medium" for="field-separator-select">
				{i18nMsg('bank-import-profile-labels-field-separator', 'Séparateur champs')}
			</label>
			<select
				id="field-separator-select"
				data-testid="field-separator-select"
				bind:value={fieldSeparator}
				class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
			>
				<option value=";">{i18nMsg('bank-import-profile-labels-field-separator-semicolon', '; (point-virgule)')}</option>
				<option value=",">{i18nMsg('bank-import-profile-labels-field-separator-comma', ', (virgule)')}</option>
				<option value={"\t"}>{i18nMsg('bank-import-profile-labels-field-separator-tab', '\\t (tabulation)')}</option>
			</select>
		</div>
		<div>
			<label class="block text-sm font-medium" for="decimal-separator-select">
				{i18nMsg('bank-import-profile-labels-decimal-separator', 'Séparateur décimal')}
			</label>
			<select
				id="decimal-separator-select"
				data-testid="decimal-separator-select"
				bind:value={decimalSeparator}
				class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
			>
				<option value=".">.</option>
				<option value=",">,</option>
			</select>
		</div>
	</div>

	<label class="mt-4 block text-sm font-medium" for="encoding-select">
		{i18nMsg('bank-import-profile-labels-encoding', 'Encodage (optionnel)')}
	</label>
	<select
		id="encoding-select"
		data-testid="encoding-select"
		bind:value={encoding}
		class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
	>
		<option value="">{i18nMsg('bank-import-profile-labels-encoding-auto', '— Auto-détection —')}</option>
		<option value="UTF-8">UTF-8</option>
		<option value="ISO-8859-1">ISO-8859-1</option>
	</select>

	<label class="mt-4 block text-sm font-medium" for="header-row-count-input">
		{i18nMsg('bank-import-profile-labels-header-row-count', 'Lignes à ignorer avant les données (0-20)')}
	</label>
	<input
		id="header-row-count-input"
		data-testid="header-row-count-input"
		type="number"
		bind:value={headerRowCount}
		oninput={() => clearFieldError('headerRowCount')}
		min="0"
		max="20"
		aria-invalid={fieldErrors.headerRowCount ? 'true' : undefined}
		aria-describedby={fieldErrors.headerRowCount
			? 'header-row-count-help header-row-count-error'
			: 'header-row-count-help'}
		class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
	/>
	<p id="header-row-count-help" class="mt-1 text-xs text-text-muted">
		{i18nMsg(
			'bank-import-profile-labels-header-row-count-help',
			'Ligne de titres comprise ; les lignes vides ne comptent pas. Exemple : huit lignes de présentation et la ligne de titres font 9.',
		)}
	</p>
	{@render avisChamp('headerRowCount', 'header-row-count-error')}

	<fieldset class="mt-6 border border-border p-4">
		<legend class="text-sm font-medium">
			{i18nMsg('bank-import-profile-labels-column-mapping', 'Mapping colonnes (0-indexed)')}
		</legend>
		<label class="mt-2 flex items-center gap-2 text-sm">
			<input
				type="checkbox"
				data-testid="use-debit-credit-split"
				bind:checked={useDebitCreditSplit}
			/>
			{i18nMsg('bank-import-profile-labels-use-debit-credit-split', 'Colonnes débit/crédit séparées')}
		</label>

		{#if useDebitCreditSplit}
			<fieldset class="mt-2 border border-border p-2" data-testid="debit-sign-group">
				<legend class="text-sm font-medium">
					{i18nMsg('bank-import-profile-labels-debit-sign', 'Sens des montants de la colonne Débit')}
				</legend>
				<label class="flex items-center gap-2 text-sm">
					<input
						type="radio"
						name="debit-sign"
						value="positive"
						data-testid="debit-sign-positive"
						bind:group={debitSign}
					/>
					{i18nMsg('bank-import-profile-labels-debit-sign-positive', 'Débits écrits sans signe (500.00)')}
				</label>
				<label class="flex items-center gap-2 text-sm">
					<input
						type="radio"
						name="debit-sign"
						value="negative"
						data-testid="debit-sign-negative"
						bind:group={debitSign}
					/>
					{i18nMsg(
						'bank-import-profile-labels-debit-sign-negative',
						'Débits écrits avec un signe moins (−500.00)',
					)}
				</label>
			</fieldset>
		{/if}

		<div class="mt-2 grid grid-cols-2 gap-2">
			<div>
				<label for="col-date-input">{i18nMsg('bank-import-profile-labels-col-date', 'date')}</label>
				<input
					id="col-date-input"
					data-testid="col-date-input"
					type="number"
					min="0"
					bind:value={dateIdx}
					oninput={() => clearFieldError('date')}
					aria-invalid={fieldErrors.date ? 'true' : undefined}
					aria-describedby={fieldErrors.date ? 'col-date-error' : undefined}
				/>
				{@render avisChamp('date', 'col-date-error')}
			</div>
			{#if useDebitCreditSplit}
				<div>
					<label for="col-debit-input">{i18nMsg('bank-import-profile-labels-col-debit', 'débit')}</label>
					<input
						id="col-debit-input"
						data-testid="col-debit-input"
						type="number"
						min="0"
						bind:value={debitIdx}
						oninput={() => clearFieldError('debit')}
						aria-invalid={fieldErrors.debit ? 'true' : undefined}
						aria-describedby={fieldErrors.debit ? 'col-debit-error' : undefined}
					/>
					{@render avisChamp('debit', 'col-debit-error')}
				</div>
				<div>
					<label for="col-credit-input">{i18nMsg('bank-import-profile-labels-col-credit', 'crédit')}</label>
					<input
						id="col-credit-input"
						data-testid="col-credit-input"
						type="number"
						min="0"
						bind:value={creditIdx}
						oninput={() => clearFieldError('credit')}
						aria-invalid={fieldErrors.credit ? 'true' : undefined}
						aria-describedby={fieldErrors.credit ? 'col-credit-error' : undefined}
					/>
					{@render avisChamp('credit', 'col-credit-error')}
				</div>
			{:else}
				<div>
					<label for="col-amount-input">{i18nMsg('bank-import-profile-labels-col-amount', 'montant')}</label>
					<input
						id="col-amount-input"
						data-testid="col-amount-input"
						type="number"
						min="0"
						bind:value={amountIdx}
						oninput={() => clearFieldError('amount')}
						aria-invalid={fieldErrors.amount ? 'true' : undefined}
						aria-describedby={fieldErrors.amount ? 'col-amount-error' : undefined}
					/>
					{@render avisChamp('amount', 'col-amount-error')}
				</div>
			{/if}
			<div>
				<label for="col-state-input">
					{i18nMsg('bank-import-profile-labels-col-state', 'état (facultative)')}
				</label>
				<input
					id="col-state-input"
					data-testid="col-state-input"
					type="number"
					min="0"
					aria-describedby="col-state-help"
					bind:value={stateIdx}
				/>
				<p id="col-state-help" class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'bank-import-profile-labels-col-state-help',
						"Colonne qui dit si l'opération est exécutée. Une opération annulée, refusée ou en attente est montrée à l'aperçu et ne s'importe pas.",
					)}
				</p>
			</div>
			<div>
				<label for="col-reference-input">{i18nMsg('bank-import-profile-labels-col-reference', 'référence')}</label>
				<input id="col-reference-input" data-testid="col-reference-input" type="number" min="0" bind:value={referenceIdx} />
			</div>
			<div>
				<label for="col-details-input">{i18nMsg('bank-import-profile-labels-col-details', 'détails')}</label>
				<input id="col-details-input" data-testid="col-details-input" type="number" min="0" bind:value={detailsIdx} />
			</div>
			<div>
				<label for="col-currency-input">
					{i18nMsg('bank-import-profile-labels-col-currency', 'devise (facultative)')}
				</label>
				<input
					id="col-currency-input"
					data-testid="col-currency-input"
					type="number"
					min="0"
					aria-describedby="col-currency-help"
					bind:value={currencyIdx}
				/>
				<p id="col-currency-help" class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'bank-import-profile-labels-col-currency-help',
						'Colonne qui porte la devise de chaque ligne. Sans elle, le relevé est supposé en francs suisses (CHF).',
					)}
				</p>
			</div>
			<div>
				<label for="col-fee-input">
					{i18nMsg('bank-import-profile-labels-col-fee', 'frais (facultative)')}
				</label>
				<input
					id="col-fee-input"
					data-testid="col-fee-input"
					type="number"
					min="0"
					aria-describedby="col-fee-help"
					bind:value={feeIdx}
				/>
				<p id="col-fee-help" class="mt-1 text-xs text-text-muted">
					{i18nMsg(
						'bank-import-profile-labels-col-fee-help',
						"Colonne des frais que la banque donne à part. Ne la réglez pas si le montant les comprend déjà. Des frais différents de zéro deviennent une transaction de plus, retranchée du compte. Des frais négatifs sont un remboursement : ils entrent sur le compte.",
					)}
				</p>
			</div>
		</div>
	</fieldset>
	</fieldset>

	{#if errorMessage}
		<div class="mt-4 rounded border border-error bg-error-soft p-3" data-testid="bank-import-profile-error" role="alert">
			<p class="text-error">{errorMessage}</p>
		</div>
	{/if}

	{#if !readonly}
		<div class="mt-6 flex gap-2">
			<button
				type="submit"
				data-testid="bank-import-profile-submit"
				class="rounded bg-primary px-4 py-2 text-white disabled:opacity-50"
				disabled={isLoading}
			>
				{i18nMsg(existing ? 'bank-import-profile-labels-update' : 'bank-import-profile-labels-create', existing ? 'Mettre à jour' : 'Créer')}
			</button>
		</div>
	{/if}
</form>
