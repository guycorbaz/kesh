<!--
  @component
  Story 116-2a (#223, AC-7, AC-8, AC-10) — la question d'un loyer payé en moins jusqu'au seuil : garder
  le reste dû, ou l'abandonner. Deux boutons radio, rien de coché d'avance. *Abandonner* est grisé, avec
  sa raison, si aucun compte de différences d'arrondi utilisable n'est désigné, et sans rien affirmer tant
  que la liste des comptes n'est pas lue ; sinon le compte se lit dessous. Le rappel des abandons déjà faits pour ce bail informe : il ne grise, ne coche et n'ordonne
  rien. Employée par le panneau de la ligne (`RentRestPanel`) et la fenêtre *Régler des factures…*.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { RestAnswer } from './group-settlement';

	type Props = {
		/** Le préfixe des identifiants et le nom du groupe de boutons radio. */
		id: string;
		/** Le payé, le dû et le reste, déjà mis en forme. */
		paid: string;
		due: string;
		rest: string;
		value: RestAnswer | null;
		onSelect: (answer: RestAnswer) => void;
		/**
		 * Le compte de différences d'arrondi, « numéro nom » ; `null` : aucun utilisable ;
		 * `undefined` : la liste des comptes n'est pas lue (en cours, ou échec), rien ne s'affirme.
		 */
		dropAccount: string | null | undefined;
		/** Les loyers du bail dont une différence a été abandonnée sur douze mois. */
		abandonedCount: number | null | undefined;
		disabled?: boolean;
	};
	let { id, paid, due, rest, value, onSelect, dropAccount, abandonedCount, disabled = false }: Props = $props();
</script>

<fieldset class="text-sm" data-testid="rent-rest-question">
	<legend id={`${id}-legend`} class="float-left mb-2 w-full font-medium">
		{i18nMsg(
			'reconciliation-rent-rest-legend',
			'{ $paid } payé pour { $due } dû. Que faire des { $rest } qui manquent ?',
			{ paid, due, rest },
		)}
	</legend>
	<label class="clear-both flex items-center gap-2 py-1">
		<input
			type="radio"
			name={id}
			value="keep"
			checked={value === 'keep'}
			{disabled}
			onchange={() => onSelect('keep')}
			data-testid="rent-rest-keep"
		/>
		{i18nMsg('reconciliation-rent-rest-keep', 'Garder { $rest } dû', { rest })}
	</label>
	<label class="flex items-center gap-2 py-1">
		<input
			type="radio"
			name={id}
			value="drop"
			checked={value === 'drop'}
			disabled={disabled || !dropAccount}
			aria-describedby={dropAccount === undefined ? undefined : `${id}-drop-hint`}
			onchange={() => onSelect('drop')}
			data-testid="rent-rest-drop"
		/>
		{i18nMsg('reconciliation-rent-rest-drop', 'Abandonner { $rest }', { rest })}
	</label>
	{#if dropAccount !== undefined}
		<p id={`${id}-drop-hint`} class="pl-6 text-xs text-text-muted" data-testid="rent-rest-drop-hint">
			{dropAccount === null
				? i18nMsg(
						'reconciliation-group-rounding-not-configured',
						'Aucun compte de différences d’arrondi n’est désigné : demandez à l’administrateur de le régler.',
					)
				: i18nMsg('reconciliation-gap-treated', 'Écart de { $difference } au compte { $account }.', {
						difference: rest,
						account: dropAccount,
					})}
		</p>
	{/if}
	{#if (abandonedCount ?? 0) > 0}
		<p class="mt-2 text-xs text-text-muted" data-testid="rent-rest-history">
			{i18nMsg(
				'reconciliation-rent-rest-history',
				'Loyers de ce bail dont une différence a été abandonnée sur douze mois : { $count }.',
				{ count: abandonedCount ?? 0 },
			)}
		</p>
	{/if}
</fieldset>
