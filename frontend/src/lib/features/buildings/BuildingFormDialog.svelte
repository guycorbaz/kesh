<!--
  La fenêtre à deux champs d'un immeuble (Story 80-4c, AC-3, AC-4) : *Nouvel immeuble* depuis la liste,
  *Modifier* depuis la fiche. L'appelant la monte pour l'ouvrir et la démonte pour la fermer : la saisie
  part donc toujours de l'immeuble reçu à l'ouverture, version comprise.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { FormField } from '$lib/components/ui/form-field';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import FormAlert from './FormAlert.svelte';
	import { BuildingFormSubmit } from './building-form.svelte';
	import { buildingBody, buildingFormValues, validateBuildingForm } from './building-helpers';
	import { createBuilding, updateBuilding } from './buildings.api';
	import type { BuildingResponse } from './buildings.types';

	interface Props {
		/** L'immeuble à modifier ; `null` : un immeuble neuf. */
		building?: BuildingResponse | null;
		onclose: () => void;
		onsaved: (saved: BuildingResponse) => void | Promise<void>;
		/** Relit l'écran derrière la fenêtre, sans toucher la saisie. */
		onreread: () => void;
		/** L'immeuble a disparu. */
		ongone?: () => void;
		/** *Recharger* : relit et rend l'immeuble à reprendre, ou `null` si la page a fermé la fenêtre. */
		onreload?: () => Promise<BuildingResponse | null>;
	}
	let { building = null, onclose, onsaved, onreread, ongone = () => {}, onreload }: Props = $props();

	let source = $state.raw(untrack(() => building));
	let values = $state(buildingFormValues(untrack(() => building)));
	let form = $state<HTMLFormElement | null>(null);
	const envoi = new BuildingFormSubmit();

	function submit(e: SubmitEvent) {
		e.preventDefault();
		const cible = source;
		const body = buildingBody(values);
		void envoi.run({
			form,
			erreurs: validateBuildingForm(values),
			envoi: () =>
				cible ? updateBuilding(cible.id, { ...body, version: cible.version }) : createBuilding(body),
			saved: (saved) => {
				notifySuccess(i18nMsg('buildings-saved', 'Immeuble « { $name } » enregistré.', { name: saved.name }));
				return onsaved(saved);
			},
			reread: onreread,
			gone: ongone
		});
	}

	async function reload() {
		const frais = await onreload?.();
		if (!frais) return;
		source = frais;
		values = buildingFormValues(frais);
		envoi.reset();
	}
</script>

<Dialog.Root open onOpenChange={(o) => !o && !envoi.submitting && onclose()}>
	<Dialog.Content
		data-testid="building-form-dialog"
		showCloseButton={!envoi.submitting}
		onEscapeKeydown={(e) => {
			if (envoi.submitting) e.preventDefault();
		}}
		onInteractOutside={(e) => {
			if (envoi.submitting) e.preventDefault();
		}}
	>
		<!-- Pendant l'envoi, rien ne ferme la fenêtre : sans `preventDefault`, `bits-ui` la fermerait avant
		     `onOpenChange`, et le refus se perdrait (patron de `VatReturnFileDialog`). -->
		<Dialog.Header class="[overflow-wrap:anywhere]">
			<Dialog.Title>
				{building
					? i18nMsg('buildings-edit-title', 'Modifier l’immeuble')
					: i18nMsg('buildings-new', 'Nouvel immeuble')}
			</Dialog.Title>
		</Dialog.Header>
		<form bind:this={form} onsubmit={submit} novalidate class="space-y-4">
			<FormField
				id="building-f-name"
				label={i18nMsg('buildings-col-name', 'Nom')}
				required
				error={envoi.errors.name}
			>
				{#snippet children(control)}
					<Input bind:value={values.name} maxlength={150} oninput={() => envoi.clear('name')} {...control} />
				{/snippet}
			</FormField>
			<FormField
				id="building-f-address"
				label={i18nMsg('buildings-col-address', 'Adresse')}
				optional
				error={envoi.errors.address}
			>
				{#snippet children(control)}
					<Input bind:value={values.address} maxlength={500} oninput={() => envoi.clear('address')} {...control} />
				{/snippet}
			</FormField>
			<FormAlert alert={envoi.alert} testid="building-form" onreload={() => void reload()} />
			<Dialog.Footer>
				<Button variant="outline" onclick={onclose} disabled={envoi.submitting} data-testid="building-form-cancel">
					{i18nMsg('common-cancel', 'Annuler')}
				</Button>
				<Button type="submit" disabled={envoi.submitting} data-testid="building-save">
					{#if envoi.submitting}
						{i18nMsg('common-saving', 'Enregistrement…')}
					{:else if building}
						{i18nMsg('common-save', 'Enregistrer')}
					{:else}
						{i18nMsg('buildings-create', 'Créer l’immeuble')}
					{/if}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
