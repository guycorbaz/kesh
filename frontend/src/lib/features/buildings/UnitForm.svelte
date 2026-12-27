<!--
  Le formulaire d'un objet (Story 80-4c, AC-5), rendu dans un `PagePanel` par la fiche de l'immeuble,
  qui le monte pour l'ouvrir et le démonte pour le fermer. Un départ de page avec une saisie en cours
  demande confirmation (`guardUnsavedChanges`) ; Échap et *Annuler* ferment sans enregistrer.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { FormField } from '$lib/components/ui/form-field';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import FormAlert from './FormAlert.svelte';
	import { BuildingFormSubmit } from './building-form.svelte';
	import { unitBody, unitFormValues, unitUsageLabel, validateUnitForm } from './building-helpers';
	import { createUnit, updateUnit } from './buildings.api';
	import { UNIT_USAGES, type UnitResponse } from './buildings.types';

	interface Props {
		buildingId: number;
		/** L'objet à modifier ; `null` : un objet neuf. */
		unit: UnitResponse | null;
		onclose: () => void;
		onsaved: (saved: UnitResponse) => void | Promise<void>;
		/** Relit la fiche derrière le panneau, sans toucher la saisie. */
		onreread: () => void;
		/** L'objet, ou son immeuble, a disparu. */
		ongone: () => void;
		/** *Recharger* : relit et rend l'objet à reprendre, ou `null` si la page a fermé le panneau. */
		onreload: () => Promise<UnitResponse | null>;
		/** Vrai pendant l'envoi (lié) : la page ne ferme pas le panneau avant la réponse. */
		busy?: boolean;
	}
	let { buildingId, unit, onclose, onsaved, onreread, ongone, onreload, busy = $bindable(false) }: Props = $props();

	let source = $state.raw(untrack(() => unit));
	let values = $state(unitFormValues(untrack(() => unit)));
	let initial = $state.raw(unitFormValues(untrack(() => unit)));
	let form = $state<HTMLFormElement | null>(null);
	const envoi = new BuildingFormSubmit();

	$effect(() => {
		busy = envoi.submitting;
	});

	guardUnsavedChanges({ isDirty: () => JSON.stringify(values) !== JSON.stringify(initial) });

	function submit(e: SubmitEvent) {
		e.preventDefault();
		const cible = source;
		const body = unitBody(values);
		void envoi.run({
			form,
			erreurs: validateUnitForm(values),
			envoi: () =>
				cible ? updateUnit(cible.id, { ...body, version: cible.version }) : createUnit(buildingId, body),
			saved: (saved) => {
				notifySuccess(i18nMsg('buildings-unit-saved', 'Objet « { $label } » enregistré.', { label: saved.label }));
				return onsaved(saved);
			},
			reread: onreread,
			gone: ongone
		});
	}

	async function reload() {
		const frais = await onreload();
		if (!frais) return;
		source = frais;
		values = unitFormValues(frais);
		initial = unitFormValues(frais);
		envoi.reset();
	}
</script>

<form bind:this={form} onsubmit={submit} novalidate class="space-y-4" data-testid="unit-form">
	<FormField
		id="unit-f-label"
		label={i18nMsg('buildings-unit-label', 'Libellé')}
		required
		help={i18nMsg('buildings-unit-label-help', 'Par exemple « 2e étage gauche » ou « Garage 3 ».')}
		error={envoi.errors.label}
	>
		{#snippet children(control)}
			<Input bind:value={values.label} maxlength={150} oninput={() => envoi.clear('label')} {...control} />
		{/snippet}
	</FormField>
	<FormField
		id="unit-f-usage"
		label={i18nMsg('buildings-unit-usage', 'Usage')}
		required
		help={i18nMsg('buildings-unit-usage-help', 'L’usage est une indication : il ne change aucun calcul.')}
		error={envoi.errors.usage}
	>
		{#snippet children(control)}
			<NativeSelect bind:value={values.usage} onchange={() => envoi.clear('usage')} {...control}>
				{#each UNIT_USAGES as u (u)}<option value={u}>{unitUsageLabel(u)}</option>{/each}
			</NativeSelect>
		{/snippet}
	</FormField>
	<FormField
		id="unit-f-description"
		label={i18nMsg('buildings-unit-description', 'Ce que l’objet comprend')}
		optional
		help={i18nMsg('buildings-unit-description-help', 'Places de parc, cave, galetas loués avec lui.')}
		error={envoi.errors.description}
	>
		{#snippet children(control)}
			<Input bind:value={values.description} maxlength={500} oninput={() => envoi.clear('description')} {...control} />
		{/snippet}
	</FormField>
	<FormField
		id="unit-f-floorArea"
		label={i18nMsg('buildings-unit-area', 'Surface (m²)')}
		optional
		error={envoi.errors.floorArea}
	>
		{#snippet children(control)}
			<Input inputmode="decimal" bind:value={values.floorArea} oninput={() => envoi.clear('floorArea')} {...control} />
		{/snippet}
	</FormField>
	<FormField
		id="unit-f-volume"
		label={i18nMsg('buildings-unit-volume', 'Volume (m³)')}
		optional
		help={i18nMsg('buildings-unit-volume-help', 'Surface multipliée par la hauteur.')}
		error={envoi.errors.volume}
	>
		{#snippet children(control)}
			<Input inputmode="decimal" bind:value={values.volume} oninput={() => envoi.clear('volume')} {...control} />
		{/snippet}
	</FormField>
	<FormAlert alert={envoi.alert} testid="unit-form" onreload={() => void reload()} />
	<div class="flex justify-end gap-2">
		<Button variant="outline" onclick={onclose} disabled={envoi.submitting} data-testid="unit-cancel">
			{i18nMsg('common-cancel', 'Annuler')}
		</Button>
		<Button type="submit" disabled={envoi.submitting} data-testid="unit-save">
			{#if envoi.submitting}
				{i18nMsg('common-saving', 'Enregistrement…')}
			{:else if unit}
				{i18nMsg('common-save', 'Enregistrer')}
			{:else}
				{i18nMsg('buildings-unit-create', 'Créer l’objet')}
			{/if}
		</Button>
	</div>
</form>
