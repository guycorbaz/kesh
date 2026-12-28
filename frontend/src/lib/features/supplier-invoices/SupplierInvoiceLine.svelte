<!--
  Story 85-7b (AC-4 à AC-9, AC-15, C-7b-2) — **une ligne** du formulaire de facture fournisseur, sous
  ses trois formes : *ordinaire*, *d'acquisition* (code de genre `acquisition`, lue au genre du code)
  et *de TVA seule* (`_kind: 'vat_only'`, TVA d'importation). Employée par `SupplierInvoiceForm` seul
  (création, complétion d'une pièce importée, édition d'un brouillon).

  Ce composant **montre** : le taux par forme (AC-5), la TVA facturée et son attendue (AC-6), les
  parts déductible et non déductible (AC-7), l'impôt sur les acquisitions (AC-8), la valeur déclarée
  et son garde (AC-9). Il **n'envoie rien** : ce qui part est écrit par `linesForServer`, seul pont
  vers la requête ; la proposition de code est demandée par le formulaire (`onAccountChange`,
  `onChooseCode`), qui tient `VatEntry`.

  ⚠️ **Inventaire de C-7b-13** : les montants et mentions qui ne valent qu'en année effective portent
  un `data-testid` propre (`supplier-line-deductible`, `supplier-line-non-deductible`,
  `supplier-line-acquisition-note`, `supplier-line-acquisition-tax`, `supplier-line-acquisition-rate`,
  `supplier-line-vat-only-note`), que 86-4b masque ou réécrit en année au taux net. Un montant ou une
  mention de ce genre ajouté ici entre dans ce tableau (fiche, C-7b-13) et à l'AC-19.
-->
<script lang="ts">
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissRate } from '$lib/shared/utils/amount-format';
	import AccountInfo from '$lib/features/reports/AccountInfo.svelte';
	import { withoutForeignCurrency, type AccountResponse } from '$lib/features/accounts/accounts.types';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import { JURIDICTION_SUISSE, codesDAchat } from '$lib/features/vat-codes/vat-code-select';
	import { codeLabel } from '$lib/features/vat-codes/vat-codes-labels';
	import { Button } from '$lib/components/ui/button';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import type { VatCodeResponse, VatMethod } from '$lib/features/vat-codes/vat-codes.types';
	import { isPartlyDeductible } from '$lib/features/journal-entries/vat-lines';
	import { amountEntryProblem } from '$lib/features/journal-entries/balance';
	import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
	import { formatExactAmount } from '$lib/features/invoices/invoice-helpers';
	import { libelleTaux, libelleTauxHorsDate } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { tauxDuCodeALaDate } from '$lib/features/invoices/invoice-vat-code';
	import { montantsDeLigneAchat } from './purchase-totals';
	import {
		declaredBaseProblem,
		expectedVat,
		formeDeLigne,
		ligneDuMiroir,
		lineNotInCentimes,
		porteUneTvaFacturee,
		vatAmountDeviation,
		vatAmountProblem,
		type SupplierFormLine,
	} from './supplier-invoice-form';

	interface Props {
		line: SupplierFormLine;
		/** Le rang 0-based de la ligne (identifiants des champs, numéro affiché). */
		idx: number;
		/** Les codes de la date de la pièce (liste complète : la ligne la filtre par `codesDAchat`). */
		codes: readonly VatCodeResponse[];
		/** La colonne *Code* est-elle rendue (AC-2) ? */
		showCode: boolean;
		/** La méthode de l'année à la date, passée au sélecteur. */
		vatMethod: VatMethod | null;
		/**
		 * Story 86-4b (AC-7, C-4b-5) — la date est en TDFN ou au taux forfaitaire convenus
		 * (`parTdfn` du statut de la date, lu par le formulaire) : la pièce entière va à la charge,
		 * sans impôt préalable ; l'inventaire de C-7b-13 est masqué ou réécrit. Faux par défaut.
		 */
		enTdfn?: boolean;
		/** La convention de la pièce (AC-1). */
		pricesIncludeVat: boolean;
		expenseAccounts: AccountResponse[];
		invoiceDate: string;
		/** Les taux de la liste de la date (valeurs distinctes), et ceux des lignes hors de la liste. */
		rates: readonly string[];
		extraRates: readonly string[];
		/** La date de la liste affichée (marque « non valide au »), `null` sans date. */
		ratesDate: string | null;
		/** Le refus du serveur qui vise cette ligne (AC-14), et le champ en cause. */
		serverError: { message: string; field: 'code' | 'vat' | 'amount' | 'declared' | null } | null;
		/** La ligne est marquée par `VAT_RATE_NOT_VALID_AT_DATE` (AC-14). */
		rateNotValidMarked: boolean;
		/** Le garde de la valeur déclarée a refusé l'envoi (AC-9) : message sous le champ. */
		declaredBaseRefused: boolean;
		canRemove: boolean;
		onRemove: () => void;
		/** Le compte de charge a changé : la proposition se redemande (AC-4). */
		onAccountChange: (id: number) => void;
		/** Un code choisi (sélecteur, « Appliquer ») : jamais remplacé par une proposition. */
		onChooseCode: (id: number | null) => void;
		/** La saisie d'un montant efface le refus de montant de l'envoi précédent. */
		onAmountInput: () => void;
	}

	let {
		line = $bindable(),
		idx,
		codes,
		showCode,
		vatMethod,
		enTdfn = false,
		pricesIncludeVat,
		expenseAccounts,
		invoiceDate,
		rates,
		extraRates,
		ratesDate,
		serverError,
		rateNotValidMarked,
		declaredBaseRefused,
		canRemove,
		onRemove,
		onAccountChange,
		onChooseCode,
		onAmountInput,
	}: Props = $props();

	const locale = $derived(i18nLocale());
	const vatOnly = $derived(line._kind === 'vat_only');
	/** Les codes offerts à cette ligne (AC-3) : une seule fonction, son paramètre de forme. */
	const codesOfferts = $derived(codesDAchat(codes, { tvaSeule: vatOnly }));
	const forme = $derived(formeDeLigne(line, codes));
	/** Le champ *TVA facturée* : ligne ordinaire hors code sans impôt préalable (AC-6, C-7b-14). */
	const avecTvaFacturee = $derived(porteUneTvaFacturee(line, codes));
	const code = $derived(line.vatCodeId === null ? undefined : codes.find((c) => c.id === line.vatCodeId));
	const tauxDuCode = $derived(tauxDuCodeALaDate(line.vatCodeId, codes));
	/** Le miroir de la ligne (AC-10) : `null` tant que la saisie ne se lit pas. */
	const montants = $derived.by(() => {
		const l = ligneDuMiroir(line, codes);
		return l === null ? null : montantsDeLigneAchat(pricesIncludeVat, l);
	});
	const priceProblem = $derived(amountEntryProblem(line.unitPrice.trim()));
	const subCentime = $derived(vatOnly ? null : lineNotInCentimes(line));
	const vatProblem = $derived(vatAmountProblem(line, codes, pricesIncludeVat));
	const deviation = $derived(vatAmountDeviation(line, codes, pricesIncludeVat));
	const attendue = $derived(expectedVat(line, codes, pricesIncludeVat));
	const declaredInvalid = $derived(vatOnly && declaredBaseProblem(line));
	const horsDate = $derived(ratesDate !== null && extraRates.includes(line.vatRate));
	/** La part non déductible se montre pour un code partiellement déductible (AC-7, AC-8). */
	const partielle = $derived(code !== undefined && isPartlyDeductible(code));
	const base = $derived(`supplier-invoice-line-${idx}`);

	function montant(v: string): string {
		return formatExactAmount(v) || v;
	}

	/** Le taux d'une ligne, à la forme de la locale ; illisible : tel quel (jamais d'exception au rendu). */
	function tauxAffiche(v: string): string {
		try {
			return libelleTaux(v, locale);
		} catch {
			return v;
		}
	}

	/**
	 * Le nom d'un code non posé (« Proposé : … »), « #id » hors de la liste — le nom seul : le taux
	 * s'écrit une fois, par `{ $rate }` (patron de 85-4b, revue P1, L1).
	 */
	function libelleDuCode(id: number): string {
		const c = codesOfferts.find((x) => x.id === id) ?? codes.find((x) => x.id === id);
		return c ? codeLabel(c) : `#${id}`;
	}
</script>

<div class="mb-2 rounded border border-border/60 p-2" data-testid="supplier-invoice-line" data-kind={line._kind}>
	{#if vatOnly}
		<p class="mb-1 text-xs font-medium" data-testid="supplier-invoice-line-vat-only-title">
			{i18nMsg('supplier-invoices-vat-only-title', 'Ligne de TVA d’importation')}
		</p>
	{/if}
	<div class="grid grid-cols-12 gap-2">
		<!-- Revue P2 L4 : la description cède une colonne au *Code TVA*, dont le libellé se lit en entier. -->
		<label class="col-span-12 text-xs {showCode ? 'sm:col-span-3' : 'sm:col-span-4'}">
			{i18nMsg('supplier-invoices-line-desc', 'Description')}
			<input
				class="mt-0.5 w-full rounded border px-2 py-1 text-sm"
				data-testid="supplier-invoice-line-desc"
				aria-describedby={vatOnly ? `${base}-desc-help` : undefined}
				bind:value={line.description}
			/>
			{#if vatOnly}
				<span id="{base}-desc-help" class="mt-0.5 block text-text-muted">
					{i18nMsg('supplier-invoices-vat-only-desc-help', 'Référence de la décision de taxation')}
				</span>
			{/if}
		</label>
		{#if !vatOnly}
			<label class="col-span-3 text-xs sm:col-span-1">
				{i18nMsg('supplier-invoices-col-qty', 'Qté')}
				<input
					class="mt-0.5 w-full rounded border px-2 py-1 text-sm"
					data-testid="supplier-invoice-line-qty"
					inputmode="decimal"
					bind:value={line.quantity}
					oninput={onAmountInput}
				/>
			</label>
		{/if}
		<label class="col-span-9 text-xs sm:col-span-2">
			{vatOnly
				? i18nMsg('supplier-invoices-vat-only-amount', 'Montant de la TVA')
				: pricesIncludeVat
					? i18nMsg('supplier-invoices-line-price-gross', 'Prix TTC')
					: i18nMsg('supplier-invoices-line-price-net', 'Prix HT')}
			<!-- Revue P2 L1 (charte FO7) : montant saisi à droite. -->
			<input
				class="mt-0.5 w-full rounded border px-2 py-1 text-right text-sm"
				class:border-destructive={priceProblem !== null}
				data-testid="supplier-invoice-line-unit-price"
				inputmode="decimal"
				aria-invalid={priceProblem !== null || serverError?.field === 'amount'}
				aria-describedby={priceProblem !== null ? `${base}-unit-price-${priceProblem}` : undefined}
				bind:value={line.unitPrice}
				oninput={onAmountInput}
			/>
		</label>
		{#if vatOnly}
			<label class="col-span-12 text-xs sm:col-span-2">
				{i18nMsg('supplier-invoices-vat-only-declared-base', 'Valeur déclarée')}
				<input
					id="{base}-declared-base"
					class="mt-0.5 w-full rounded border px-2 py-1 text-right text-sm"
					class:border-destructive={declaredBaseRefused && declaredInvalid}
					data-testid="supplier-invoice-line-declared-base"
					inputmode="decimal"
					aria-invalid={declaredBaseRefused && declaredInvalid}
					aria-describedby={declaredBaseRefused && declaredInvalid ? `${base}-declared-base-error` : undefined}
					bind:value={line.declaredBaseInput}
					oninput={onAmountInput}
				/>
				{#if declaredBaseRefused && declaredInvalid}
					<span
						id="{base}-declared-base-error"
						class="mt-0.5 block text-destructive"
						role="alert"
						data-testid="supplier-invoice-line-declared-base-error"
					>
						{i18nMsg(
							'supplier-invoices-vat-only-declared-base-required',
							'Saisissez la valeur déclarée de la décision de taxation, plus grande que zéro : sans elle, la TVA d’importation serait passée en charge, sans rien déduire.',
						)}
					</span>
				{/if}
			</label>
		{/if}
		{#if showCode}
			<div class="col-span-12 text-xs sm:col-span-4">
				<span class="block" aria-hidden="true">{i18nMsg('supplier-invoices-detail-col-vat-code', 'Code TVA')}</span>
				<VatCodeSelect
					idPrefix={base}
					value={line.vatCodeId}
					stored={line._codeSource === 'read' ? line.vatCodeId : null}
					codes={codesOfferts}
					accountType="Expense"
					method={vatMethod}
					jurisdiction={JURIDICTION_SUISSE}
					provenance={line._codeSource === 'proposed' ? line._provenance : null}
					acquisitionEnTete={vatOnly ? null : line._acquisitionCodeId}
					label={i18nMsg('supplier-invoices-line-vat-code-label', 'Code TVA, ligne { $n }', { n: idx + 1 })}
					onchoose={onChooseCode}
				/>
			</div>
		{/if}
		{#if !vatOnly}
			<div class="col-span-6 text-xs sm:col-span-2">
				{i18nMsg('supplier-invoices-col-vat', 'TVA')}
				{#if forme === 'acquisition'}
					<!-- AC-5 : `vatRate` part 0 ; le taux du code est celui de l'impôt sur les acquisitions.
					     Story 86-4b (AC-7) : absent en TDFN (aucune écriture de TVA). -->
					{#if !enTdfn}
						<p class="mt-0.5 py-1 text-sm" data-testid="supplier-line-acquisition-rate">
							{#if tauxDuCode.etat === 'du-code'}
								{i18nMsg('supplier-invoices-acquisition-rate', 'Impôt sur les acquisitions : { $rate }', {
									rate: tauxAffiche(tauxDuCode.taux),
								})}
							{:else if tauxDuCode.etat === 'sans-taux'}
								<span class="text-destructive">
									{i18nMsg(
										'supplier-invoices-acquisition-rate-missing',
										'Ce code n’a aucun taux à cette date : la validation sera refusée.',
									)}
								</span>
							{/if}
						</p>
					{/if}
				{:else if line.vatCodeId !== null && tauxDuCode.etat !== 'sans-taux'}
					<!-- AC-5 : le taux d'une ligne codée vient du code, en lecture ; liste non chargée : le
					     taux de la ligne, en lecture. -->
					<p class="mt-0.5 py-1 text-sm tabular-nums" data-testid="supplier-invoice-line-vat-rate-from-code">
						{tauxAffiche(line.vatRate)}
					</p>
				{:else}
					<!-- Reprise de `main` (98-5, règle D1) : `NativeSelect` ; le bord rouge du refus vient de
					     `aria-invalid` (classes d'`Input`), comme l'ancien `class:border-destructive`. -->
					<NativeSelect
						class="mt-0.5"
						data-testid="supplier-invoice-line-vat"
						aria-label={i18nMsg('supplier-invoices-line-vat-rate-label', 'Taux de TVA, ligne { $n }', { n: idx + 1 })}
						aria-invalid={rateNotValidMarked}
						aria-describedby={horsDate ? `${base}-vat-hint` : undefined}
						bind:value={line.vatRate}
						onchange={() => (line._rateTouched = true)}
					>
						<!-- Story 85-4b (AC-18), 85-7b (AC-13) : toutes les options à la forme de la locale
						     (`libelleTaux`, `libelleTauxHorsDate`, qui reçoit le taux BRUT). -->
						<!-- #1765 : « Sans TVA », et non « 0 % », qu'un taux exonéré à 0,00 % porte aussi. -->
						<option value="0">{i18nMsg('supplier-invoices-line-vat-none', 'Sans TVA')}</option>
						{#each extraRates as r (r)}
							<option value={r}>{libelleTauxHorsDate(r, ratesDate, locale)}</option>
						{/each}
						{#each rates as r (r)}
							<option value={r}>{libelleTaux(r, locale)}</option>
						{/each}
					</NativeSelect>
					{#if horsDate}
						<p id="{base}-vat-hint" class="mt-1 text-destructive" data-testid="supplier-invoice-line-vat-hint">
							{libelleTauxHorsDate(line.vatRate, ratesDate, locale)}
						</p>
					{/if}
				{/if}
			</div>
		{/if}
		{#if avecTvaFacturee}
			<!-- AC-6 : TVA facturée, facultative ; vide, l'attendue en indication, rien n'est envoyé. -->
			<label class="col-span-6 text-xs sm:col-span-2">
				{i18nMsg('supplier-invoices-line-vat-amount', 'TVA facturée (facultatif)')}
				<input
					id="{base}-vat-amount"
					class="mt-0.5 w-full rounded border px-2 py-1 text-right text-sm"
					class:border-destructive={vatProblem !== null}
					data-testid="supplier-invoice-line-vat-amount"
					inputmode="decimal"
					placeholder={attendue !== null
						? i18nMsg('supplier-invoices-line-vat-expected', 'attendue : { $amount }', { amount: montant(attendue) })
						: ''}
					aria-invalid={vatProblem !== null || serverError?.field === 'vat'}
					aria-describedby={vatProblem !== null || deviation !== null ? `${base}-vat-amount-note` : undefined}
					bind:value={line.vatAmountInput}
					oninput={onAmountInput}
				/>
			</label>
		{/if}
		<div class="col-span-10 text-xs sm:col-span-3">
			{i18nMsg('supplier-invoices-line-account-label', 'Compte de charge')}
			<div class="mt-0.5 flex items-center gap-1">
				<!-- Story 74-4b (D4 bis) — la bulle « i » du compte de charge choisi, liens en nouvel onglet. -->
				<NativeSelect
					class="min-w-0 flex-1"
					data-testid="supplier-invoice-line-account"
					aria-label={i18nMsg('supplier-invoices-line-account-aria', 'Compte de charge, ligne { $n }', { n: idx + 1 })}
					aria-describedby={vatOnly ? `${base}-vat-only-note` : undefined}
					value={line.expenseAccountId}
					onchange={(e) => onAccountChange(Number((e.currentTarget as HTMLSelectElement).value))}
				>
					<option value={0}>{i18nMsg('supplier-invoices-line-account', 'Compte')}</option>
					{#each withoutForeignCurrency(expenseAccounts) as a (a.id)}
						<option value={a.id}>{a.number} {a.name}</option>
					{/each}
				</NativeSelect>
				{#if line.expenseAccountId}
					{@const acc = expenseAccounts.find((a) => a.id === line.expenseAccountId)}
					<AccountInfo
						accountId={line.expenseAccountId}
						number={acc?.number}
						name={acc?.name}
						date={invoiceDate}
						newTab
						testId="supplier-invoice-line-account-info-{idx}"
					/>
				{/if}
			</div>
			{#if vatOnly}
				<!-- AC-9, C-7b-13 : un seul élément, que 86-4b réécrit en entier en année au taux net. -->
				<p id="{base}-vat-only-note" class="mt-0.5 text-text-muted" data-testid="supplier-line-vat-only-note">
					{#if enTdfn}
						<!-- Story 86-4b (AC-7) : réécrit en entier en TDFN. -->
						{i18nMsg('supplier-invoices-vat-only-note-tdfn', 'La TVA d’importation payée entre dans la charge.')}
					{:else}
						{i18nMsg(
							'supplier-invoices-vat-only-account-help',
							'Compte de frais de douane ou de transport : il ne reçoit que la part non déductible.',
						)}
						{i18nMsg(
							'supplier-invoices-uncounted-year-note',
							'Si l’année n’est pas comptée par ce décompte, la ligne s’écrit comme une charge ordinaire : l’avertissement le dira, en nommant la ligne.',
						)}
					{/if}
				</p>
			{/if}
		</div>
		<div class="col-span-2 flex items-end justify-end sm:col-span-1">
			<button
				type="button"
				class="text-destructive disabled:opacity-40"
				data-testid="supplier-invoice-line-remove"
				aria-label={i18nMsg('supplier-invoices-line-remove', 'Supprimer la ligne { $n }', { n: idx + 1 })}
				onclick={onRemove}
				disabled={!canRemove}>✕</button
			>
		</div>
	</div>

	<!-- Les notes de la ligne, sous elle. -->
	{#if showCode && line._proposalNotApplied && line.vatCodeId === null}
		{@const prop = line._proposalNotApplied}
		<p class="mt-1 text-xs text-warning" data-testid="supplier-invoice-line-vat-proposal-not-applied">
			{i18nMsg('supplier-invoices-line-vat-proposal-not-applied', 'Proposé : { $label } ({ $rate } %) — non appliqué : le taux de la ligne diffère', {
				label: libelleDuCode(prop.vatCodeId),
				rate: formatSwissRate(prop.rate, locale),
			})}
			<!-- Le bouton « Appliquer » de la ligne de facture (85-4b, AC-4, revue P1 M3) : `Button`
			     variante lien (charte BO), le même patron. -->
			<Button
				type="button"
				variant="link"
				size="xs"
				class="ml-2"
				data-testid="supplier-invoice-line-vat-proposal-apply"
				onclick={() => onChooseCode(prop.vatCodeId)}
			>
				{i18nMsg('supplier-invoices-line-vat-proposal-apply', 'Appliquer')}
			</Button>
		</p>
	{/if}
	{#if avecTvaFacturee && (vatProblem !== null || deviation !== null)}
		<p id="{base}-vat-amount-note" class="mt-1 text-xs" class:text-destructive={vatProblem !== null} class:text-warning={vatProblem === null} data-testid="supplier-invoice-line-vat-amount-note">
			{#if vatProblem === 'not_below_gross'}
				{i18nMsg(
					'supplier-invoices-line-vat-not-below-gross',
					'La TVA facturée doit être inférieure au montant TVA comprise de la ligne.',
				)}
			{:else if vatProblem !== null}
				{amountEntryMessage(vatProblem, 2)}
			{:else if deviation !== null}
				{i18nMsg(
					'supplier-invoices-line-vat-deviation',
					'TVA saisie { $found }, attendue { $expected } : juste si la pièce porte cette TVA, sinon corrigez.',
					{ found: montant(deviation.found), expected: montant(deviation.expected) },
				)}
			{/if}
		</p>
	{/if}
	{#if forme === 'acquisition' && montants}
		<!-- AC-8, C-7b-13 : valables en année effective seulement ; 86-4b les remplace au taux net. -->
		<div class="mt-1 space-y-0.5 text-xs">
			{#if enTdfn}
				<!-- Story 86-4b (AC-7, Q-4-5) : même élément, réécrit ; aucun impôt dû en TDFN. -->
				<p data-testid="supplier-line-acquisition-note">
					{i18nMsg(
						'supplier-invoices-acquisition-note-tdfn',
						'Acquisition à l’étranger : aucune écriture de TVA dans cette méthode (traitement au décompte à confirmer).',
					)}
				</p>
			{:else}
				<p data-testid="supplier-line-acquisition-note">
					{i18nMsg(
						'supplier-invoices-acquisition-note',
						'Impôt sur les acquisitions : dû et déduit, aucune TVA payée au fournisseur ; la dette envers lui est le montant facturé.',
					)}
					{i18nMsg(
						'supplier-invoices-uncounted-year-note',
						'Si l’année n’est pas comptée par ce décompte, la ligne s’écrit comme une charge ordinaire : l’avertissement le dira, en nommant la ligne.',
					)}
				</p>
				<p data-testid="supplier-line-acquisition-tax">
					{i18nMsg('supplier-invoices-acquisition-tax', 'TVA due : { $amount }', { amount: montant(montants.acquisitionTax) })}
				</p>
			{/if}
		</div>
	{/if}
	{#if !enTdfn && montants && code && (forme === 'acquisition' || partielle)}
		<!-- AC-7, AC-8, C-7b-13 : la part déductible, et la part portée à la charge d'un code
		     partiellement déductible ; en année effective seulement (86-4b les masque au taux net). -->
		<div class="mt-0.5 flex flex-wrap gap-x-4 text-xs text-text-muted">
			<span data-testid="supplier-line-deductible">
				{i18nMsg('supplier-invoices-line-deductible', 'Déductible : { $amount }', { amount: montant(montants.deductibleVat) })}
			</span>
			{#if partielle}
				<span data-testid="supplier-line-non-deductible">
					{i18nMsg('supplier-invoices-line-non-deductible', 'Portée à la charge : { $amount }', {
						amount: montant(montants.nonDeductibleVat),
					})}
				</span>
			{/if}
		</div>
	{/if}
	{#if priceProblem !== null}
		<p class="mt-1 text-sm text-destructive" id="{base}-unit-price-{priceProblem}" data-testid="supplier-invoice-line-unit-price-{priceProblem}">
			{amountEntryMessage(priceProblem, 4)}
		</p>
	{/if}
	{#if subCentime !== null}
		<p class="mt-1 text-sm text-destructive" data-testid="supplier-invoice-line-subcentime">
			{i18nMsg(
				'supplier-invoices-line-not-in-centimes',
				'Le montant de la ligne ({ $lineTotal }) n’est pas au centime. Saisissez la ligne au montant facturé par le fournisseur, au centime.',
				{ lineTotal: subCentime },
			)}
		</p>
	{/if}
	{#if rateNotValidMarked}
		<p class="mt-1 text-sm text-destructive" data-testid="supplier-invoice-line-rate-not-valid">
			{i18nMsg('supplier-invoices-line-rate-not-valid', 'Ce taux n’est pas en vigueur à la date de la facture : choisissez un code ou un autre taux.')}
		</p>
	{/if}
	{#if serverError}
		<p class="mt-1 text-sm text-destructive" role="alert" data-testid="supplier-invoice-line-server-error">
			{serverError.message}
		</p>
	{/if}
</div>
