<!--
  Story 8-5b FR47 — Modal CREATE/EDIT pour reconciliation_rules.
  Story 38-11d (AC-2) — trois filtres facultatifs sous le critère : « Type
  PayPal (exact) », « E-mail exact » et « Sens » (38-11c1, AC-2 et AC-3). Le
  critère (`matchValue`) reste obligatoire : une règle ne se compose pas des
  seuls filtres. Au `PATCH`, seuls les filtres changés partent (`changedFilters`).
-->
<script lang="ts">
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { integerOf, type NumberInputValue } from '$lib/shared/utils/number-input';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { accountCurrency, type AccountResponse } from '$lib/features/accounts/accounts.types';
	import { withCurrentAccount } from '$lib/features/accounts/account-options';
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	import { createRule, updateRule } from './rules.api';
	import type { MatchType, ReconciliationRule, RuleDirection } from './rules.types';
	import {
		changedFilters,
		directionPayload,
		emailFilterPayload,
		isValidEmailFilter,
		textFilterPayload,
		type RuleFilters,
	} from './rule-filters';

	interface Props {
		rule?: ReconciliationRule | null;
		accounts: AccountResponse[];
		onSuccess: () => void;
		onCancel: () => void;
	}

	let { rule, accounts, onSuccess, onCancel }: Props = $props();

	const isEdit = rule !== null && rule !== undefined;

	let label = $state(rule?.label ?? '');
	let matchType = $state<MatchType>(rule?.matchType ?? 'counterparty_contains');
	let matchValue = $state(rule?.matchValue ?? '');
	let counterpartyAccountId = $state<number | null>(rule?.counterpartyAccountId ?? null);
	let priority = $state<NumberInputValue>(rule?.priority ?? 100);
	/** Avis propre à la priorité (Story 111-10, #2198), distinct de `errorMsg`. */
	let priorityError = $state('');
	let defaultProjectId = $state<number | null>(rule?.defaultProjectId ?? null);
	// Story 38-11d (AC-2) — filtres facultatifs.
	let providerType = $state(rule?.providerType ?? '');
	let counterpartyEmail = $state(rule?.counterpartyEmail ?? '');
	let direction = $state<'' | RuleDirection>(rule?.direction ?? '');

	// Story 19-5 — projets analytiques pour le sélecteur « projet par défaut ».
	// Chargement best-effort : un échec ne bloque pas l'édition de la règle.
	let projects = $state<ProjectResponse[]>([]);
	$effect(() => {
		listProjects()
			.then((p) => (projects = p))
			.catch(() => (projects = []));
	});

	let submitting = $state(false);
	let errorMsg = $state<string | null>(null);

	// fx-filtre-comptes : exempté — la contrepartie d'une règle peut être un compte en devise
	// (38-11c2, décision du responsable de l'epic du 2026-11-21) : une règle vers un compte en
	// USD ne s'applique qu'aux transactions en USD, une règle vers un compte en CHF à toute
	// transaction ; le serveur contrôle la devise à la revue et à l'acceptation.
	const eligibleAccounts = $derived(
		accounts.filter(
			(a) =>
				a.active &&
				a.postable && // 14-3b : le compte de la règle sera effectivement posté
				(a.accountType === 'Expense' || a.accountType === 'Revenue'),
		),
	);

	// Story 15-6d (AC5, #524) — le compte comptable d'un compte bancaire (actif ou passif) est
	// exclu EN CRÉATION par le type ci-dessus (charges et produits seulement). En ÉDITION,
	// `withCurrentAccount` ci-dessous réintroduit le compte en place même s'il n'est pas
	// éligible : une règle créée par l'API sur le compte de la banque s'ouvre et s'enregistre
	// telle quelle. Voulu (#271) ; une telle règle n'est plus proposée (`get_proposals`) et son
	// acceptation est refusée par le serveur (`accept_one_rule`, `VALIDATION_ERROR` /
	// `counterparty_equals_bank_ledger`).
	//
	// Issue #271 : une règle EXISTANTE dont le compte de contrepartie est devenu
	// non-postable — ou archivé — depuis sa création. Sans réintroduction, le
	// champ s'affiche vide sur une règle pourtant complète, et la validation
	// « compte requis » réclame une saisie que l'utilisateur croit déjà faite.
	const accountOptions = $derived(
		withCurrentAccount(eligibleAccounts, counterpartyAccountId, accounts),
	);

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		errorMsg = null;
		priorityError = '';
		if (!label.trim()) {
			errorMsg = i18nMsg('reconciliation-rules-error-label-required', 'Libellé requis');
			return;
		}
		if (!matchValue.trim()) {
			errorMsg = i18nMsg(
				'reconciliation-rules-error-match-value-required',
				'Valeur requise',
			);
			return;
		}
		if (counterpartyAccountId === null) {
			errorMsg = i18nMsg(
				'reconciliation-rules-error-counterparty-required',
				'Compte de contrepartie requis',
			);
			return;
		}
		if (!isValidEmailFilter(counterpartyEmail)) {
			errorMsg = i18nMsg(
				'reconciliation-rules-error-email-invalid',
				'E-mail exact : saisissez une adresse de la forme nom@domaine, ou laissez le champ vide.',
			);
			return;
		}
		const filters: RuleFilters = {
			providerType: textFilterPayload(providerType),
			counterpartyEmail: emailFilterPayload(counterpartyEmail),
			direction: directionPayload(direction),
		};
		// Un champ vidé vaut `null` : sans ce contrôle, l'API lirait « inchangé » et l'écran annoncerait un succès.
		const prio = integerOf(priority);
		if (prio === null) {
			priorityError = i18nMsg(
				'reconciliation-rules-error-priority-invalid',
				'Priorité : saisissez un nombre entier.',
			);
			return;
		}
		submitting = true;
		try {
			if (isEdit && rule) {
				await updateRule(rule.id, {
					expectedVersion: rule.version,
					label,
					matchValue,
					counterpartyAccountId,
					priority: prio,
					defaultProjectId,
					...changedFilters(rule, filters),
				});
			} else {
				await createRule({
					label,
					matchType,
					matchValue,
					counterpartyAccountId,
					priority: prio,
					defaultProjectId,
					...filters,
				});
			}
			onSuccess();
		} catch (e: unknown) {
			errorMsg = errorMessageOf(e);
		} finally {
			submitting = false;
		}
	}
</script>

<form
	onsubmit={handleSubmit}
	class="space-y-3 rounded border border-border bg-surface p-4"
	data-testid="rule-form-modal"
>
	<!-- h2 : le titre suit le h1 « Règles » de la page (heading-order a11y,
	     Story 19-5 — corrige une violation axe préexistante surfacée par le run E2E). -->
	<h2 class="font-semibold">
		{isEdit
			? i18nMsg('reconciliation-rules-form-title-edit', 'Modifier la règle')
			: i18nMsg('reconciliation-rules-form-title-create', 'Nouvelle règle')}
	</h2>

	<div>
		<label for="rule-label" class="block text-sm font-medium">
			{i18nMsg('reconciliation-rules-labels-label', 'Libellé')}
		</label>
		<input
			id="rule-label"
			type="text"
			bind:value={label}
			class="mt-1 w-full rounded border border-border px-2 py-1 text-sm"
			data-testid="rule-form-label"
		/>
	</div>

	{#if !isEdit}
		<div>
			<label for="rule-match-type" class="block text-sm font-medium">
				{i18nMsg('reconciliation-rules-labels-match-type', 'Type')}
			</label>
			<select
				id="rule-match-type"
				bind:value={matchType}
				class="mt-1 w-full rounded border border-border px-2 py-1 text-sm"
				data-testid="rule-form-match-type"
			>
				<option value="counterparty_contains">
					{i18nMsg(
						'reconciliation-rules-match-type-counterparty-contains',
						'Contrepartie contient',
					)}
				</option>
				<option value="counterparty_exact">
					{i18nMsg(
						'reconciliation-rules-match-type-counterparty-exact',
						'Contrepartie exacte',
					)}
				</option>
				<option value="reference_contains">
					{i18nMsg(
						'reconciliation-rules-match-type-reference-contains',
						'Référence contient',
					)}
				</option>
				<option value="iban_exact">
					{i18nMsg('reconciliation-rules-match-type-iban-exact', 'IBAN exact')}
				</option>
			</select>
		</div>
	{/if}

	<div>
		<label for="rule-match-value" class="block text-sm font-medium">
			{i18nMsg('reconciliation-rules-labels-match-value', 'Valeur')}
		</label>
		<input
			id="rule-match-value"
			type="text"
			bind:value={matchValue}
			class="mt-1 w-full rounded border border-border px-2 py-1 text-sm"
			data-testid="rule-form-match-value"
		/>
	</div>

	<!-- Story 38-11d (AC-2) — filtres facultatifs, combinés au critère ci-dessus. -->
	<fieldset class="space-y-2 rounded border border-border p-2" data-testid="rule-form-filters">
		<legend class="px-1 text-sm font-medium">
			{i18nMsg('reconciliation-rules-labels-filters', 'Filtres (facultatifs)')}
		</legend>
		<p class="text-xs text-text-muted">
			{i18nMsg(
				'reconciliation-rules-help-filters',
				'La règle ne s’applique qu’aux transactions qui satisfont le critère et chaque filtre posé.',
			)}
		</p>
		<div>
			<label for="rule-provider-type" class="block text-sm font-medium">
				{i18nMsg('reconciliation-rules-labels-provider-type', 'Type chez le prestataire (exact)')}
			</label>
			<input
				id="rule-provider-type"
				type="text"
				bind:value={providerType}
				class="mt-1 w-full rounded border border-border px-2 py-1 text-sm"
				data-testid="rule-form-provider-type"
			/>
			<!-- Story 39-11d (AC-1) — le filtre de type est commun aux prestataires : PayPal y écrit son
			     type, Wise le préfixe de l'identifiant de la ligne. -->
			<p class="mt-1 text-xs text-text-muted" data-testid="rule-form-provider-type-help">
				{i18nMsg(
					'reconciliation-rules-help-provider-type',
					'PayPal : le type tel qu’écrit dans le relevé (Website Payment, General Payment…). Wise : le préfixe de l’identifiant (TRANSFER, CARD, BALANCE, CONVERSION_ORDER…).',
				)}
			</p>
		</div>
		<div>
			<label for="rule-counterparty-email" class="block text-sm font-medium">
				{i18nMsg('reconciliation-rules-labels-counterparty-email', 'E-mail exact')}
			</label>
			<input
				id="rule-counterparty-email"
				type="text"
				inputmode="email"
				autocomplete="off"
				bind:value={counterpartyEmail}
				class="mt-1 w-full rounded border border-border px-2 py-1 text-sm"
				data-testid="rule-form-counterparty-email"
			/>
		</div>
		<div>
			<label for="rule-direction" class="block text-sm font-medium">
				{i18nMsg('reconciliation-rules-labels-direction', 'Sens')}
			</label>
			<select
				id="rule-direction"
				bind:value={direction}
				class="mt-1 w-full rounded border border-border px-2 py-1 text-sm"
				data-testid="rule-form-direction"
			>
				<option value="">{i18nMsg('reconciliation-rules-direction-both', 'Entrées et sorties')}</option>
				<option value="credit">{i18nMsg('reconciliation-rules-direction-credit', 'Entrées')}</option>
				<option value="debit">{i18nMsg('reconciliation-rules-direction-debit', 'Sorties')}</option>
			</select>
		</div>
	</fieldset>

	<div>
		<label for="rule-counterparty" class="block text-sm font-medium">
			{i18nMsg(
				'reconciliation-rules-labels-counterparty-account',
				'Compte de contrepartie',
			)}
		</label>
		<select
			id="rule-counterparty"
			bind:value={counterpartyAccountId}
			class="mt-1 w-full rounded border border-border px-2 py-1 text-sm"
			data-testid="rule-form-counterparty"
		>
			<option value={null}>—</option>
			{#each accountOptions as a (a.id)}
				{@const currency = accountCurrency(a)}
				<!-- #1485 : la devise du compte décide à quelles transactions la règle s'applique. -->
				<option value={a.id}>{a.number} — {a.name}{currency ? ` (${currency})` : ''}</option>
			{/each}
		</select>
	</div>

	<div>
		<label for="rule-priority" class="block text-sm font-medium">
			{i18nMsg('reconciliation-rules-labels-priority', 'Priorité')}
		</label>
		<input
			id="rule-priority"
			type="number"
			min="1"
			max="1000"
			bind:value={priority}
			oninput={() => (priorityError = '')}
			aria-invalid={priorityError ? 'true' : undefined}
			aria-describedby={priorityError ? 'rule-form-priority-error' : undefined}
			class="mt-1 w-32 rounded border border-border px-2 py-1 text-sm"
			data-testid="rule-form-priority"
		/>
		<span class="ml-2 text-xs text-text-muted">
			{i18nMsg(
				'reconciliation-rules-labels-priority-hint',
				'Valeur plus basse = priorité plus haute (1-1000)',
			)}
		</span>
		{#if priorityError}
			<p
				id="rule-form-priority-error"
				role="alert"
				class="mt-1 text-sm text-error"
				data-testid="rule-form-priority-error"
			>
				{priorityError}
			</p>
		{/if}
	</div>

	{#if projects.length > 0 || defaultProjectId !== null}
		<div>
			<label for="rule-default-project" class="block text-sm font-medium">
				{i18nMsg('reconciliation-rules-labels-default-project', 'Compte analytique par défaut')}
			</label>
			<select
				id="rule-default-project"
				bind:value={defaultProjectId}
				class="mt-1 w-full rounded border border-border px-2 py-1 text-sm"
				data-testid="rule-form-default-project"
			>
				<option value={null}>{i18nMsg('reconciliation-rules-default-project-none', '— Aucun')}</option>
				{#each projects.filter((p) => p.parentId === null) as root (root.id)}
					<option value={root.id}>{root.code} — {root.name}</option>
					{#each projects.filter((c) => c.parentId === root.id) as child (child.id)}
						<option value={child.id}>&nbsp;&nbsp;↳ {child.code} — {child.name}</option>
					{/each}
				{/each}
				{#if defaultProjectId !== null && !projects.some((p) => p.id === defaultProjectId)}
					<!-- Tag historique dont le projet est archivé/absent de la liste (leçon 19-2 BH-L2). -->
					<option value={defaultProjectId}>
						{i18nMsg('reconciliation-rules-default-project-archived', 'Compte analytique archivé')}
					</option>
				{/if}
			</select>
		</div>
	{/if}

	{#if errorMsg}
		<p class="text-sm text-error" data-testid="rule-form-error">{errorMsg}</p>
	{/if}

	<div class="flex justify-end gap-2">
		<button
			type="button"
			class="rounded border border-border px-3 py-1 text-sm"
			onclick={onCancel}
			disabled={submitting}
			data-testid="rule-form-cancel"
		>
			{i18nMsg('reconciliation-rules-actions-cancel', 'Annuler')}
		</button>
		<button
			type="submit"
			class="rounded bg-primary px-3 py-1 text-sm text-white"
			disabled={submitting}
			data-testid="rule-form-submit"
		>
			{isEdit
				? i18nMsg('reconciliation-rules-actions-save', 'Enregistrer')
				: i18nMsg('reconciliation-rules-actions-create', 'Créer')}
		</button>
	</div>
</form>
