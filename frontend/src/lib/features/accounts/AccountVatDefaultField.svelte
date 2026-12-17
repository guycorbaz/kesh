<script lang="ts">
	/**
	 * Story 81-5b (AC-1) — le champ « Code TVA par défaut » du dialogue d'un compte, en
	 * création et en modification (patron d'`AccountMirrorField`). Désactivé, avec une phrase,
	 * quand le rôle choisi est un rôle de TVA : la valeur est alors vidée, et un retour à un
	 * autre rôle ne la restaure pas (C-5-28).
	 *
	 * Story 81-1d (AC-5, C-1d-5) — il rend le **sélecteur de code TVA** (`VatCodeSelect`) au
	 * lieu d'un `<select>` natif : « Aucune » et les codes filtrés par le type du compte, sans
	 * méthode (le défaut d'un compte n'est pas daté, C-5-25), le défaut du compte ouvert
	 * (`current`) gardé et marqué s'il est inactif, même après un autre choix (`stored`). Ni
	 * « Selon compte » ni « (défaut du compte) » : ce champ **est** le défaut du compte.
	 *
	 * Le parent ne le rend que si le champ est affiché (`vatDefaultShown`), liste chargée ; un
	 * refus du serveur s'affiche au pied du formulaire, non ici.
	 */
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import type { AccountType } from './accounts.types';

	interface Props {
		/** L'identifiant du code choisi, `null` pour « Aucune ». */
		value: number | null;
		/** Les codes de la société, actifs et inactifs, avec `atDate` (chargeur de la page). */
		codes: readonly VatCodeResponse[];
		/** Le défaut du compte ouvert, `null` à la création ou sans défaut. */
		current: number | null;
		/** Le type du compte du dialogue : filtre les codes proposés en tête. */
		accountType: AccountType;
		/** Rôle de TVA choisi : le champ est désactivé et vidé. */
		disabled: boolean;
		/** Préfixe des `id` et `data-testid` (`account-create` / `account-edit`). */
		idPrefix: string;
	}

	let { value = $bindable(null), codes, current, accountType, disabled, idPrefix }: Props = $props();

	const selectPrefix = $derived(`${idPrefix}-dialog-vat-default`);
	const libelle = $derived(i18nMsg('accounts-vat-default-label', 'Code TVA par défaut'));

	// Un rôle de TVA vide le champ (le compte de TVA ne porte jamais de défaut, conception
	// § 1.2) ; le serveur juge l'état résultant, rôle et `null` ensemble.
	$effect(() => {
		if (disabled && value !== null) value = null;
	});
</script>

<div>
	<!-- `<label for>` non enveloppant : il vise l'`id` du sélecteur (81-1d, AC-3). -->
	<label for="{selectPrefix}-vat-code" class="text-sm font-medium text-text">{libelle}</label>
	<div class="mt-1">
		<VatCodeSelect
			bind:value
			stored={current}
			{codes}
			{accountType}
			method={null}
			{disabled}
			hint={disabled
				? i18nMsg('accounts-vat-default-vat-account-hint', 'Un compte de TVA ne porte pas de code TVA par défaut.')
				: undefined}
			idPrefix={selectPrefix}
			label={libelle}
		/>
	</div>
</div>
