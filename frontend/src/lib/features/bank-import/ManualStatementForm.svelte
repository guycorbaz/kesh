<!--
  Story v016-2b (#816) — saisir un relevé bancaire à la main.

  Contrat : `bankAccounts` (ceux de `GET /companies/current`, ni archivés ni
  clos), `onSaved(imported)` après une création réussie.

  Machine d'état :
  - saisie : totaux, solde calculé et écart recalculés à chaque frappe
    (`manual-statement.ts`) ; « Enregistrer » inactif avec **une** raison, la
    première de la séquence de l'AC-21 ;
  - « Vérifier » (`verify`) : prend un INSTANTANÉ du corps (clé sans les cases,
    avec la table des rangs) et appelle l'aperçu ; le formulaire est figé pendant
    l'envoi, si bien qu'une seule vérification est en vol. La réponse est liée à la
    clé de l'instantané envoyé — si le relevé a changé entre-temps, l'aperçu est
    aussitôt périmé : c'est la clé, non un numéro de séquence, qui tient la propriété
    « une réponse tardive ne compte pas » (revue de code P1, B3) ;
  - aperçu réussi (`previewFresh`) tant que la clé du relevé courant égale celle
    de l'instantané : toute modification d'un champ du relevé, et tout retrait ou
    ajout d'une ligne qui déplace une ligne remplie, le périme (cases décochées) ;
    une ligne vide ajoutée ou retirée en fin de tableau ne déplace rien et ne le
    périme pas, et c'est voulu (revue de code P2, P2) ; cocher une case ne le
    périme pas ;
  - « Enregistrer » (`save`, garde `submitting`) : envoie le corps courant, cases
    comprises ; après un succès, le formulaire reste figé jusqu'à la navigation. Un
    refus qui demande une confirmation (relevé identique, doublons, écart de solde
    de départ apparus côté Kesh depuis l'aperçu) retire l'aperçu et dit que la
    situation du compte a changé : il faut vérifier de nouveau pour voir la case ;
  - issue inconnue (Story 75-4, #1366) : si la réponse à « Enregistrer » se perd
    (`isSettlementOutcomeUnknown` : délai, coupure, tout 5xx), l'écran se fige
    (`outcomeUnknown`, la garde de `save` le lit avant tout `await`), affiche l'avis
    « le relevé a peut-être été enregistré » **sans** message d'erreur ordinaire, et relit
    la liste du compte une fois (`rereadStatements`, jeton : une relecture tardive ne
    compte pas) pour **proposer** les relevés de la même période — jamais pour trancher.
    « J'ai vérifié, … reprendre la saisie » (`resumeEntry`) garde les valeurs, retire
    l'aperçu et ses cases : « Enregistrer » exige une nouvelle vérification, qui signale
    le relevé identique si le premier a été écrit. D7 : tant que le relevé courant est
    celui qu'on a repris (`resumedKey === currentKey`), l'avertissement « relevé identique »
    et le refus 422 disent qu'il s'agit très probablement de celui-là. Un refus lisible
    (4xx) reste l'erreur ordinaire, formulaire modifiable.
  Les refus du serveur désignent la cellule (ligne de l'écran, par la table des
  rangs de l'instantané) ou le champ d'entête ; un `400 VALIDATION_ERROR` sans
  `field` s'affiche par un message générique.
-->
<script lang="ts">
	import Big from 'big.js';
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissAmount, isValidAmount } from '$lib/features/journal-entries/balance';
	// v0172-correctifs (#880) : les dates des avertissements en forme suisse.
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import {
		bankAccountOptionLabel,
		type BankAccountOptionSource,
	} from '$lib/features/bank-accounts/format';
	import { previewManualStatement, createManualStatement, listBankImports } from './bank-import.api';
	import type { BankImportResponse, ManualStatementPreviewResponse } from './bank-import.types';
	// Story 75-4 (#1366) : l'avis d'issue inconnue et son détecteur sont ceux de la facture
	// fournisseur (48-12b), réemployés tels quels — renvoi d'un module à l'autre déclaré.
	import SupplierInvoiceNotice from '$lib/features/supplier-invoices/SupplierInvoiceNotice.svelte';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import {
		buildManualStatementBody,
		canVerify,
		computeManualTotals,
		describeManualError,
		emptyManualLine,
		isBlankLine,
		lineFaults,
		manualSnapshotKey,
		matchingStatements,
		saveBlockReason,
		screenRowsOf,
		MANUAL_BALANCE_FORMAT,
		type ManualBlockReason,
		type ManualErrorView,
		type ManualLineCell,
		type ManualStatementInput,
	} from './manual-statement';
	import { manualStatementReasonLabel } from './manual-statement-reason-label';
	import { withoutProviders, type ProviderSource } from '$lib/features/bank-accounts/provider';

	type Props = {
		bankAccounts: Array<BankAccountOptionSource & ProviderSource & { id: number }>;
		onSaved?: (imported: BankImportResponse) => void;
	};
	let { bankAccounts: allBankAccounts, onSaved }: Props = $props();
	// Story 38-11d (AC-1) — pas de relevé bancaire saisi sur un compte de prestataire
	// (PayPal) : son relevé s'importe par la page du prestataire.
	const bankAccounts = $derived(withoutProviders(allBankAccounts));

	/** Un aperçu réussi, lié à l'instantané du corps qu'il a vu. */
	type PreviewSnapshot = {
		key: string;
		rowMap: number[];
		response: ManualStatementPreviewResponse;
	};

	let form = $state<ManualStatementInput>({
		bankAccountId: null,
		periodFrom: '',
		periodTo: '',
		statementNumber: '',
		openingBalance: '',
		closingBalance: '',
		lines: [emptyManualLine()],
	});
	let confirmDuplicateFile = $state(false);
	let confirmDuplicateLines = $state(false);
	let confirmOpeningBalanceGap = $state(false);
	let preview = $state<PreviewSnapshot | null>(null);
	let previewStale = $state(false);
	let previewing = $state(false);
	let submitting = $state(false);
	/** Le refus affiché ; `serverChanged` : un refus de création qui demande une nouvelle vérification. */
	let error = $state<{ view: ManualErrorView; key: string; serverChanged?: boolean } | null>(null);
	/** Story 75-4 : la réponse à l'enregistrement s'est perdue — le relevé a peut-être été écrit. */
	let outcomeUnknown = $state(false);
	/**
	 * Ce que la relecture de la liste a trouvé (`null` : pas encore revenue) : les relevés de la
	 * période, aucun, ou une relecture en échec. Une **information**, jamais une décision.
	 */
	let rereadResult = $state<
		{ kind: 'found'; items: BankImportResponse[] } | { kind: 'empty' } | { kind: 'failed' } | null
	>(null);
	/** Jeton de relecture : incrémenté à chaque relecture lancée et à chaque reprise (P2-4). */
	let rereadToken = 0;
	/**
	 * D7 : la clé d'instantané du relevé repris après une issue inconnue (`null` : pas de reprise).
	 * La ligne « très probablement celui que vous venez d'enregistrer » ne vaut que tant que le
	 * relevé courant est celui-là.
	 */
	let resumedKey = $state<string | null>(null);
	/**
	 * Le corps dont la réponse s'est perdue portait `confirmDuplicateFile` : l'utilisateur voulait
	 * un doublon. Le serveur désigne alors le premier relevé de même empreinte, peut-être
	 * l'original — D7 ne dit pas « celui que vous venez d'enregistrer » (revue P1, M-1).
	 */
	let lostBodyConfirmedDuplicate = false;

	const built = $derived(
		buildManualStatementBody(form, { confirmDuplicateFile, confirmDuplicateLines, confirmOpeningBalanceGap }),
	);
	const currentKey = $derived(manualSnapshotKey(built));
	const previewFresh = $derived(preview !== null && preview.key === currentKey);
	const warnings = $derived(previewFresh && preview ? preview.response.warnings : null);
	const confirmationsMissing = $derived(
		warnings !== null &&
			((warnings.duplicateFile !== null && !confirmDuplicateFile) ||
				(warnings.duplicateLines.length > 0 && !confirmDuplicateLines) ||
				(warnings.openingBalanceGap !== null && !confirmOpeningBalanceGap)),
	);
	const blockReason = $derived(saveBlockReason(form, { previewSucceeded: previewFresh, confirmationsMissing }));
	const totals = $derived(computeManualTotals(form));
	const faults = $derived(form.lines.map((l) => (isBlankLine(l) ? [] : lineFaults(l, form))));
	const frozen = $derived(previewing || submitting || outcomeUnknown);
	/** D7 : le relevé courant est celui qu'on a repris après la réponse perdue. */
	const resumedNow = $derived(resumedKey !== null && resumedKey === currentKey);
	/** Lignes de l'écran que le serveur désigne (0-based). */
	const serverRows = $derived.by(() => {
		const v = error?.view;
		if (v?.kind === 'cell') return [v.row];
		if (v?.kind === 'rows') return v.rows;
		return [] as number[];
	});

	// Un aperçu dont le relevé a changé est périmé : il tombe, et ses cases avec lui.
	$effect(() => {
		if (preview !== null && !previewFresh) {
			preview = null;
			previewStale = true;
			resetConfirmations();
		}
	});

	// Un refus affiché vaut pour le relevé qui l'a reçu.
	$effect(() => {
		if (error !== null && error.key !== currentKey) error = null;
	});

	function resetConfirmations(): void {
		confirmDuplicateFile = false;
		confirmDuplicateLines = false;
		confirmOpeningBalanceGap = false;
	}

	function addLine(): void {
		form.lines.push(emptyManualLine());
	}

	function removeLine(index: number): void {
		form.lines.splice(index, 1);
	}

	async function verify(): Promise<void> {
		if (frozen || !canVerify(form)) return;
		const sent = built;
		const key = currentKey;
		previewing = true;
		error = null;
		preview = null;
		previewStale = false;
		resetConfirmations();
		try {
			const response = await previewManualStatement(sent.body);
			preview = { key, rowMap: sent.rowMap, response };
		} catch (err) {
			error = { view: describeManualError(err, sent.rowMap), key };
		} finally {
			previewing = false;
		}
	}

	/** Les refus qui demandent une case : l'aperçu tombe, il faut vérifier de nouveau. */
	const NEEDS_NEW_PREVIEW = new Set([
		'BANK_IMPORT_DUPLICATE_FILE',
		'BANK_STATEMENT_DUPLICATE_LINES',
		'BANK_STATEMENT_OPENING_BALANCE_GAP',
	]);

	async function save(): Promise<void> {
		if (submitting || previewing || outcomeUnknown || blockReason !== null) return;
		submitting = true;
		error = null;
		const sent = built;
		const key = currentKey;
		let imported: BankImportResponse;
		try {
			imported = await createManualStatement(sent.body);
		} catch (err) {
			// Story 75-4 (#1366) : la réponse ne dit pas si le relevé est écrit — l'écran se fige,
			// relit la liste du compte et le dit ; aucun message d'erreur ordinaire.
			if (isSettlementOutcomeUnknown(err)) {
				outcomeUnknown = true;
				lostBodyConfirmedDuplicate = sent.body.confirmDuplicateFile;
				submitting = false;
				void rereadStatements(sent.body);
				return;
			}
			const code = (err as { code?: unknown })?.code;
			const needsNewPreview = typeof code === 'string' && NEEDS_NEW_PREVIEW.has(code);
			// Revue de code P2, P1 : le relevé saisi n'a pas changé, c'est la situation du compte
			// côté Kesh — l'avis le dit (`serverChanged`), il ne prétend pas que le relevé a changé.
			error = { view: describeManualError(err, sent.rowMap), key, serverChanged: needsNewPreview };
			if (needsNewPreview) {
				preview = null;
				resetConfirmations();
			}
			submitting = false;
			return;
		}
		// Revue de code P1, B6 : le relevé est enregistré — le formulaire reste figé
		// jusqu'à la navigation (aucun second envoi), et une exception du rappel n'est pas
		// lue comme un refus du serveur.
		onSaved?.(imported);
	}

	/**
	 * Relit **une fois** la liste du compte et en tire les relevés de la période envoyée
	 * (`matchingStatements`). Un instantané, qui peut précéder l'écriture : l'écran ne conclut
	 * jamais « il n'existe pas ». Une relecture revenue après la reprise, ou après une relecture
	 * plus récente, est ignorée (jeton).
	 */
	async function rereadStatements(body: ReturnType<typeof buildManualStatementBody>['body']): Promise<void> {
		const token = ++rereadToken;
		rereadResult = null;
		try {
			const response = await listBankImports(body.bankAccountId, 20);
			if (token !== rereadToken) return;
			const items = matchingStatements(response.items, body);
			rereadResult = items.length > 0 ? { kind: 'found', items } : { kind: 'empty' };
		} catch {
			if (token !== rereadToken) return;
			rereadResult = { kind: 'failed' };
		}
	}

	/**
	 * « J'ai vérifié, il n'existe pas — reprendre la saisie » : les valeurs restent, l'aperçu et
	 * ses cases tombent (nouvelle vérification obligatoire : elle signale le relevé identique si
	 * le premier a bien été écrit), et D7 retient quel relevé a été repris.
	 */
	function resumeEntry(): void {
		rereadToken++;
		rereadResult = null;
		outcomeUnknown = false;
		resumedKey = lostBodyConfirmedDuplicate ? null : currentKey;
		preview = null;
		previewStale = false;
		resetConfirmations();
	}

	/** Le libellé d'un champ du corps : celui du formulaire ou de l'en-tête de colonne. */
	function fieldLabel(field: string): string {
		switch (field) {
			case 'periodFrom':
				return i18nMsg('bank-import-manual-period-from', 'Du');
			case 'periodTo':
				return i18nMsg('bank-import-manual-period-to', 'Au');
			case 'statementNumber':
				return i18nMsg('bank-import-manual-statement-number', 'Numéro du relevé');
			case 'openingBalance':
				return i18nMsg('bank-import-manual-opening-balance', 'Solde de départ');
			case 'closingBalance':
				return i18nMsg('bank-import-manual-closing-balance', "Solde d'arrivée");
			case 'lines':
				return i18nMsg('bank-import-manual-field-lines', 'Lignes');
			case 'bookingDate':
				return i18nMsg('bank-import-manual-col-booking-date', 'Date');
			case 'valueDate':
				return i18nMsg('bank-import-manual-col-value-date', 'Valeur');
			case 'details':
				return i18nMsg('bank-import-manual-col-details', 'Libellé');
			case 'counterpartyName':
				return i18nMsg('bank-import-manual-col-counterparty', 'Contrepartie');
			case 'reference':
				return i18nMsg('bank-import-manual-col-reference', 'Référence');
			case 'amount':
			case 'direction':
				return i18nMsg('bank-import-manual-field-amount', 'Débit / Crédit');
			default:
				return field;
		}
	}

	/** La raison d'un « Enregistrer » inactif, dite à côté du bouton. */
	function blockReasonText(r: ManualBlockReason): string {
		switch (r.kind) {
			case 'account':
				return i18nMsg('bank-import-manual-blocked-account', 'Choisissez le compte bancaire.');
			case 'period':
				return i18nMsg('bank-import-manual-blocked-period', 'Saisissez la période du relevé (du, au).');
			case 'period-inverted':
				return i18nMsg('bank-import-manual-blocked-period-inverted', 'La fin de la période précède son début.');
			case 'statement-number':
				return i18nMsg(
					'bank-import-manual-blocked-statement-number',
					'Le numéro du relevé dépasse 255 caractères.',
				);
			case 'balances':
				return i18nMsg(
					'bank-import-manual-blocked-balances',
					"Corrigez les soldes de départ et d'arrivée, sans séparateur de milliers : deux décimales au plus, treize chiffres avant la virgule.",
				);
			case 'balances-incomplete':
				return i18nMsg(
					'bank-import-manual-blocked-balances-incomplete',
					'Saisissez les deux soldes, ou aucun : un solde seul est refusé.',
				);
			case 'line-count':
				return i18nMsg('bank-import-manual-blocked-line-count', 'Un relevé saisi compte 500 lignes au plus.');
			case 'line':
				return i18nMsg(
					'bank-import-manual-blocked-line',
					'La ligne { $line } est à corriger : une date dans la période, un libellé, un seul montant positif à deux décimales au plus.',
					{ line: r.line },
				);
			case 'gap':
				return i18nMsg(
					'bank-import-manual-blocked-gap',
					"Le solde calculé ne donne pas le solde d'arrivée : l'écart doit être nul.",
				);
			case 'preview':
				return i18nMsg('bank-import-manual-blocked-preview', "Vérifiez le relevé avant de l'enregistrer.");
			case 'confirmations':
				return i18nMsg(
					'bank-import-manual-blocked-confirmations',
					'Cochez les confirmations que demande la vérification.',
				);
		}
	}

	/** Le texte d'un refus du serveur. */
	function errorText(v: ManualErrorView): string {
		switch (v.kind) {
			case 'cell':
				return i18nMsg('bank-import-manual-error-cell', 'Ligne { $line }, { $field } : { $reason }', {
					line: v.row + 1,
					field: fieldLabel(v.field),
					reason: manualStatementReasonLabel(v.reason),
				});
			case 'field':
				return i18nMsg('bank-import-manual-error-field', '{ $field } : { $reason }', {
					field: fieldLabel(v.field),
					reason: manualStatementReasonLabel(v.reason),
				});
			case 'rows':
				// Revue de code P1, B7 : sans ligne traduite, pas de phrase « Lignes concernées : . ».
				if (v.rows.length === 0) return v.message;
				return `${v.message} ${i18nMsg('bank-import-manual-error-rows', 'Lignes concernées : { $lines }.', {
					lines: v.rows.map((r) => r + 1).join(', '),
				})}`;
			case 'rejected':
				return i18nMsg('bank-import-manual-error-rejected', 'Relevé refusé : trop volumineux ou illisible.');
			case 'duplicate-file':
				return i18nMsg(
					'bank-import-manual-error-duplicate-file',
					'Un relevé identique est déjà enregistré : vérifiez de nouveau le relevé, puis confirmez pour l’enregistrer quand même.',
				);
			case 'message':
				return v.message;
			case 'unexpected':
				return i18nMsg('error-unexpected', 'Erreur inattendue.');
		}
	}

	const cellClass = (bad: boolean) =>
		`w-full rounded border bg-surface p-1 text-text ${bad ? 'border-destructive' : 'border-border'}`;
	const isFaulty = (i: number, cell: ManualLineCell) => faults[i]?.includes(cell) ?? false;
	/** Un montant du serveur (chaîne décimale) au format suisse. */
	const swiss = (s: string) => formatSwissAmount(new Big(s));
	/** Un solde non vide hors forme (revue de code P1, E2) : marqué comme une cellule. */
	const badBalance = (raw: string) => raw.trim() !== '' && !isValidAmount(raw.trim(), MANUAL_BALANCE_FORMAT);
	/**
	 * Les doublons de l'aperçu, en lignes de l'écran (1-based), par la traduction partagée
	 * `screenRowsOf` (revue de code P1, A1) ; `null` si un rang est inconnu — texte générique.
	 */
	const duplicateScreenLines = $derived.by(() => {
		if (!preview || !warnings || warnings.duplicateLines.length === 0) return null;
		const rows = screenRowsOf(
			preview.rowMap,
			warnings.duplicateLines.map((d) => d.line),
		);
		return rows === null ? null : rows.map((r) => r + 1).join(', ');
	});
</script>

<section data-testid="bank-import-manual-form">
	<fieldset disabled={frozen} class="grid gap-4 md:grid-cols-2">
		<div class="md:col-span-2">
			<label class="block text-sm font-medium" for="manual-account">
				{i18nMsg('bank-import-labels-bank-account-selector', 'Compte bancaire cible')}
			</label>
			<select
				id="manual-account"
				data-testid="bank-import-manual-account"
				bind:value={form.bankAccountId}
				class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
			>
				<option value={null}>— {i18nMsg('bank-import-labels-bank-account-placeholder', 'Sélectionner un compte')} —</option>
				{#each bankAccounts as account (account.id)}
					<option value={account.id}>{bankAccountOptionLabel(account, 'parens')}</option>
				{/each}
			</select>
		</div>
		<div>
			<label class="block text-sm font-medium" for="manual-period-from">{fieldLabel('periodFrom')}</label>
			<input
				id="manual-period-from"
				type="date"
				data-testid="bank-import-manual-period-from"
				bind:value={form.periodFrom}
				class={cellClass(error?.view.kind === 'field' && error.view.field === 'periodFrom')}
			/>
		</div>
		<div>
			<label class="block text-sm font-medium" for="manual-period-to">{fieldLabel('periodTo')}</label>
			<input
				id="manual-period-to"
				type="date"
				data-testid="bank-import-manual-period-to"
				bind:value={form.periodTo}
				class={cellClass(error?.view.kind === 'field' && error.view.field === 'periodTo')}
			/>
		</div>
		<div class="md:col-span-2">
			<label class="block text-sm font-medium" for="manual-statement-number">
				{fieldLabel('statementNumber')}
				<span class="text-text-muted">({i18nMsg('bank-import-manual-optional', 'facultatif')})</span>
			</label>
			<input
				id="manual-statement-number"
				type="text"
				data-testid="bank-import-manual-statement-number"
				bind:value={form.statementNumber}
				class={cellClass(error?.view.kind === 'field' && error.view.field === 'statementNumber')}
			/>
		</div>
		<div>
			<label class="block text-sm font-medium" for="manual-opening">
				{fieldLabel('openingBalance')} (CHF)
				<span class="text-text-muted" data-testid="bank-import-manual-opening-optional">({i18nMsg('bank-import-manual-optional', 'facultatif')})</span>
			</label>
			<input
				id="manual-opening"
				type="text"
				inputmode="decimal"
				data-testid="bank-import-manual-opening-balance"
				bind:value={form.openingBalance}
				aria-invalid={badBalance(form.openingBalance)}
				class="{cellClass(
					badBalance(form.openingBalance) ||
						(error?.view.kind === 'field' && error.view.field === 'openingBalance'),
				)} text-right tabular-nums"
			/>
		</div>
		<div>
			<label class="block text-sm font-medium" for="manual-closing">
				{fieldLabel('closingBalance')} (CHF)
				<span class="text-text-muted" data-testid="bank-import-manual-closing-optional">({i18nMsg('bank-import-manual-optional', 'facultatif')})</span>
			</label>
			<input
				id="manual-closing"
				type="text"
				inputmode="decimal"
				data-testid="bank-import-manual-closing-balance"
				bind:value={form.closingBalance}
				aria-invalid={badBalance(form.closingBalance)}
				class="{cellClass(
					badBalance(form.closingBalance) ||
						(error?.view.kind === 'field' && error.view.field === 'closingBalance'),
				)} text-right tabular-nums"
			/>
		</div>

		<div class="md:col-span-2 overflow-x-auto">
			<table class="w-full table-auto text-sm" data-testid="bank-import-manual-lines">
				<thead>
					<tr>
						<th class="text-left">{fieldLabel('bookingDate')}</th>
						<th class="text-left">{fieldLabel('valueDate')}</th>
						<th class="text-left">{fieldLabel('details')}</th>
						<th class="text-left">{fieldLabel('counterpartyName')}</th>
						<th class="text-left">{fieldLabel('reference')}</th>
						<th class="text-right">{i18nMsg('bank-import-manual-col-debit', 'Débit')} (CHF)</th>
						<th class="text-right">{i18nMsg('bank-import-manual-col-credit', 'Crédit')} (CHF)</th>
						<th></th>
					</tr>
				</thead>
				<tbody>
					{#each form.lines as line, i (line)}
						<tr
							data-testid="bank-import-manual-line"
							data-error={serverRows.includes(i) ? 'true' : 'false'}
							class={serverRows.includes(i) ? 'bg-destructive/10 outline outline-1 outline-destructive' : ''}
						>
							<td>
								<input
									type="date"
									data-testid="bank-import-manual-line-booking-date"
									bind:value={line.bookingDate}
									aria-invalid={isFaulty(i, 'bookingDate')}
									class={cellClass(isFaulty(i, 'bookingDate'))}
								/>
							</td>
							<td>
								<input
									type="date"
									data-testid="bank-import-manual-line-value-date"
									bind:value={line.valueDate}
									class={cellClass(false)}
								/>
							</td>
							<td>
								<input
									type="text"
									data-testid="bank-import-manual-line-details"
									bind:value={line.details}
									aria-invalid={isFaulty(i, 'details')}
									class={cellClass(isFaulty(i, 'details'))}
								/>
							</td>
							<td>
								<input
									type="text"
									data-testid="bank-import-manual-line-counterparty"
									bind:value={line.counterpartyName}
									aria-invalid={isFaulty(i, 'counterpartyName')}
									class={cellClass(isFaulty(i, 'counterpartyName'))}
								/>
							</td>
							<td>
								<input
									type="text"
									data-testid="bank-import-manual-line-reference"
									bind:value={line.reference}
									aria-invalid={isFaulty(i, 'reference')}
									class={cellClass(isFaulty(i, 'reference'))}
								/>
							</td>
							<td>
								<input
									type="text"
									inputmode="decimal"
									data-testid="bank-import-manual-line-debit"
									bind:value={line.debit}
									aria-invalid={isFaulty(i, 'debit')}
									class="{cellClass(isFaulty(i, 'debit'))} text-right tabular-nums"
								/>
							</td>
							<td>
								<input
									type="text"
									inputmode="decimal"
									data-testid="bank-import-manual-line-credit"
									bind:value={line.credit}
									aria-invalid={isFaulty(i, 'credit')}
									class="{cellClass(isFaulty(i, 'credit'))} text-right tabular-nums"
								/>
							</td>
							<td>
								<button
									type="button"
									class="px-1 text-text-muted hover:text-text"
									data-testid="bank-import-manual-remove-line"
									aria-label={i18nMsg('bank-import-manual-remove-line', 'Retirer la ligne { $line }', {
										line: i + 1,
									})}
									onclick={() => removeLine(i)}
								>
									×
								</button>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
			<Button variant="outline" class="mt-2" onclick={addLine} data-testid="bank-import-manual-add-line">
				{i18nMsg('bank-import-manual-add-line', 'Ajouter une ligne')}
			</Button>
		</div>
	</fieldset>

	<dl class="mt-6 grid max-w-md grid-cols-2 gap-1 text-sm" data-testid="bank-import-manual-totals">
		<dt>{i18nMsg('bank-import-manual-total-debits', 'Total des débits')}</dt>
		<dd class="text-right tabular-nums" data-testid="bank-import-manual-total-debits">
			{formatSwissAmount(totals.totalDebits)} CHF
		</dd>
		<dt>{i18nMsg('bank-import-manual-total-credits', 'Total des crédits')}</dt>
		<dd class="text-right tabular-nums" data-testid="bank-import-manual-total-credits">
			{formatSwissAmount(totals.totalCredits)} CHF
		</dd>
		{#if totals.computedClosing !== null}
			<dt>{i18nMsg('bank-import-manual-computed-closing', 'Solde calculé')}</dt>
			<dd class="text-right tabular-nums" data-testid="bank-import-manual-computed-closing">
				{formatSwissAmount(totals.computedClosing)} CHF
			</dd>
		{/if}
		{#if totals.enteredClosing !== null}
			<dt>{i18nMsg('bank-import-manual-entered-closing', "Solde d'arrivée saisi")}</dt>
			<dd class="text-right tabular-nums" data-testid="bank-import-manual-entered-closing">
				{formatSwissAmount(totals.enteredClosing)} CHF
			</dd>
		{/if}
		{#if totals.gap !== null}
			<dt class="font-semibold">{i18nMsg('bank-import-manual-gap', 'Écart')}</dt>
			<dd
				class="text-right font-semibold tabular-nums {totals.gap.eq(0) ? 'text-success' : 'text-error'}"
				data-testid="bank-import-manual-gap"
			>
				{formatSwissAmount(totals.gap)} CHF
			</dd>
		{/if}
	</dl>

	<!-- Story 75-4 (D7) : le relevé identique, nommé pour ce qu'il est probablement après une reprise. -->
	{#snippet resumedDuplicate(existingImportId: number | null)}
		<p class="mt-2 text-sm" data-testid="bank-import-manual-resumed-duplicate">
			{i18nMsg(
				'bank-import-manual-resumed-duplicate',
				'Après la réponse perdue, ce relevé identique est très probablement celui que vous venez d’enregistrer : ouvrez-le. S’il correspond, il n’y a rien à refaire ; ne cochez la case que pour enregistrer réellement deux fois le même relevé.',
			)}
			{#if existingImportId !== null}
				<a
					class="text-primary underline"
					href="/bank-import/{existingImportId}"
					target="_blank"
					rel="noopener"
					data-testid="bank-import-manual-resumed-duplicate-link"
				>
					{i18nMsg('bank-import-manual-resumed-duplicate-link', 'Ouvrir le relevé #{ $id }', {
						id: existingImportId,
					})}
				</a>
			{/if}
		</p>
	{/snippet}

	{#if outcomeUnknown}
		<div class="mt-4">
			<SupplierInvoiceNotice
				testid="bank-import-manual-unknown-outcome"
				text={i18nMsg(
					'bank-import-manual-unknown-outcome',
					'Le relevé a peut-être été enregistré. Vérifiez dans la liste des relevés avant de recommencer.',
				)}
				link={{
					href: '/bank-import',
					label: i18nMsg('bank-import-manual-unknown-outcome-link', 'Ouvrir la liste des relevés'),
					testid: 'bank-import-manual-unknown-outcome-link',
				}}
			>
				{#if rereadResult?.kind === 'found'}
					<div class="basis-full" data-testid="bank-import-manual-found">
						<p>
							{i18nMsg(
								'bank-import-manual-found',
								'Au moins un relevé de ce compte porte déjà la même période (mêmes dates de début et de fin) : ouvrez-le avant de reprendre.',
							)}
						</p>
						<ul class="list-disc pl-5">
							{#each rereadResult.items as item (item.id)}
								<li>
									<a
										class="text-primary underline"
										href="/bank-import/{item.id}"
										target="_blank"
										rel="noopener"
										data-testid="bank-import-manual-found-link"
									>
										{i18nMsg('bank-import-manual-found-link', 'relevé #{ $id }', { id: item.id })}
									</a>
								</li>
							{/each}
						</ul>
					</div>
				{:else if rereadResult?.kind === 'empty'}
					<p class="basis-full" data-testid="bank-import-manual-not-found">
						{i18nMsg(
							'bank-import-manual-not-found',
							'Aucun relevé de cette période n’apparaît encore dans la liste : l’enregistrement peut être encore en cours. Ouvrez la liste dans un moment avant de reprendre.',
						)}
					</p>
				{:else if rereadResult?.kind === 'failed'}
					<p class="basis-full" data-testid="bank-import-manual-reread-failed">
						{i18nMsg(
							'bank-import-manual-reread-failed',
							'La liste n’a pas pu être relue : ouvrez-la avant de reprendre.',
						)}
					</p>
				{/if}
				<button
					type="button"
					class="rounded border px-3 py-1 text-sm"
					data-testid="bank-import-manual-resume"
					onclick={() => resumeEntry()}
				>
					{i18nMsg(
						'bank-import-manual-resume',
						'J’ai vérifié, il n’existe pas — reprendre la saisie',
					)}
				</button>
			</SupplierInvoiceNotice>
		</div>
	{/if}

	{#if error}
		<div
			class="mt-4 rounded border border-destructive bg-destructive/10 p-3 text-sm text-destructive"
			role="alert"
			data-testid="bank-import-manual-error"
		>
			{errorText(error.view)}
		</div>
		{#if error.view.kind === 'duplicate-file' && resumedNow}
			{@render resumedDuplicate(error.view.existingImportId)}
		{/if}
	{/if}

	{#if previewStale && preview === null && !previewing}
		<p class="mt-4 text-sm text-text-muted" data-testid="bank-import-manual-preview-stale">
			{i18nMsg(
				'bank-import-manual-preview-stale',
				'Le relevé a changé depuis la vérification : vérifiez-le de nouveau.',
			)}
		</p>
	{/if}

	{#if error?.serverChanged}
		<p class="mt-4 text-sm text-text-muted" data-testid="bank-import-manual-preview-outdated-server">
			{i18nMsg(
				'bank-import-manual-preview-outdated-server',
				'La situation du compte a changé dans Kesh depuis la vérification : vérifiez de nouveau le relevé, puis confirmez.',
			)}
		</p>
	{/if}

	{#if previewFresh && warnings}
		<div class="mt-4 space-y-3">
			<p class="text-sm text-success" data-testid="bank-import-manual-preview-ok">
				{#if preview?.response.computedClosingBalance === null}
					{i18nMsg(
						'bank-import-manual-preview-ok-no-balances',
						'Vérification réussie : sans soldes, l’équilibre n’est pas contrôlé.',
					)}
				{:else}
					{i18nMsg('bank-import-manual-preview-ok', 'Vérification réussie : le relevé est équilibré.')}
				{/if}
			</p>
			{#if warnings.duplicateFile}
				<div class="rounded border border-warning bg-warning/10 p-3 text-sm" data-testid="bank-import-manual-warning-duplicate-file">
					<p>
						{i18nMsg(
							'bank-import-manual-warning-duplicate-file',
							'Un relevé identique (même compte, période, numéro, soldes et lignes) est déjà enregistré : relevé #{ $id }.',
							{ id: warnings.duplicateFile.existingImportId },
						)}
					</p>
					{#if resumedNow}
						{@render resumedDuplicate(warnings.duplicateFile.existingImportId)}
					{/if}
					<label class="mt-2 flex items-center gap-2">
						<input type="checkbox" disabled={frozen} data-testid="bank-import-manual-confirm-duplicate-file" bind:checked={confirmDuplicateFile} />
						{i18nMsg('bank-import-manual-confirm-duplicate-file', 'Enregistrer quand même ce relevé')}
					</label>
				</div>
			{/if}
			{#if warnings.duplicateLines.length > 0}
				<div class="rounded border border-warning bg-warning/10 p-3 text-sm" data-testid="bank-import-manual-warning-duplicate-lines">
					<p>
						{#if duplicateScreenLines !== null}
							{i18nMsg(
								'bank-import-manual-warning-duplicate-lines',
								'Ces lignes existent déjà sur ce compte : { $lines }. Elles ne sont jamais ignorées : corrigez-les, ou confirmez pour les enregistrer.',
								{ lines: duplicateScreenLines },
							)}
						{:else}
							{i18nMsg(
								'bank-import-manual-warning-duplicate-lines-generic',
								'Des lignes de ce relevé existent déjà sur ce compte. Elles ne sont jamais ignorées : corrigez-les, ou confirmez pour les enregistrer.',
							)}
						{/if}
					</p>
					<label class="mt-2 flex items-center gap-2">
						<input type="checkbox" disabled={frozen} data-testid="bank-import-manual-confirm-duplicate-lines" bind:checked={confirmDuplicateLines} />
						{i18nMsg('bank-import-manual-confirm-duplicate-lines', 'Enregistrer aussi ces lignes')}
					</label>
				</div>
			{/if}
			{#if warnings.openingBalanceGap}
				<div class="rounded border border-warning bg-warning/10 p-3 text-sm" data-testid="bank-import-manual-warning-opening-gap">
					<p>
						{i18nMsg(
							'bank-import-manual-warning-opening-gap',
							"Le solde de départ attendu, d'après le relevé précédent qui finit le { $date }, est { $expected } ; vous avez saisi { $entered }.",
							{
								date: formatSwissDate(warnings.openingBalanceGap.previousPeriodTo),
								expected: swiss(warnings.openingBalanceGap.expected),
								entered: swiss(warnings.openingBalanceGap.entered),
							},
						)}
					</p>
					<label class="mt-2 flex items-center gap-2">
						<input type="checkbox" disabled={frozen} data-testid="bank-import-manual-confirm-opening-gap" bind:checked={confirmOpeningBalanceGap} />
						{i18nMsg('bank-import-manual-confirm-opening-gap', 'Enregistrer avec ce solde de départ')}
					</label>
				</div>
			{/if}
			{#if warnings.overlappingStatements.length > 0}
				<p class="rounded border border-border bg-surface p-3 text-sm" data-testid="bank-import-manual-info-overlap">
					{i18nMsg(
						'bank-import-manual-info-overlap',
						'Information : ce relevé chevauche des relevés de ce compte ({ $periods }).',
						{
							periods: warnings.overlappingStatements
								.map((o) => `${formatSwissDate(o.periodFrom)} → ${formatSwissDate(o.periodTo)}`)
								.join(', '),
						},
					)}
				</p>
			{/if}
		</div>
	{/if}

	<div class="mt-6 flex flex-wrap items-center gap-3">
		<Button
			variant="outline"
			onclick={verify}
			disabled={frozen || !canVerify(form)}
			data-testid="bank-import-manual-verify"
		>
			{i18nMsg('bank-import-manual-verify', 'Vérifier')}
		</Button>
		<Button onclick={save} disabled={frozen || blockReason !== null} data-testid="bank-import-manual-save">
			{i18nMsg('bank-import-manual-save', 'Enregistrer')}
		</Button>
		{#if blockReason !== null}
			<p class="text-sm text-text-muted" data-testid="bank-import-manual-block-reason" data-reason={blockReason.kind}>
				{blockReasonText(blockReason)}
			</p>
		{/if}
	</div>
</section>
