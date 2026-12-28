<!--
  Story 86-5b (AC-9 (b), C-5b-9) — le bloc des **parts des activités** d'une période d'une année
  en méthode simple, sous les avertissements du formulaire : le dépassement régulier d'une activité
  sans taux propre et la caducité d'un taux propre, chacun sur trois années civiles closes de suite
  (art. 86 al. 1 et 4 OTVA), lus de la route des parts de 86-3 (`GET …/vat-activities/shares`),
  **hors du formulaire** (Q-5a-7). Un appel par année de la période ; aucun pour une année
  effective. Le texte de chaque avertissement est celui de 86-3 (`vatActivityWarningText`), sans
  seconde composition, seuil et nombre d'années lus de la réponse.

  Ils **n'inhibent rien** : ni bloquants, ni causes bloquantes (`vatFormBlockingCauses` ne les voit
  pas), aucun effet sur les boutons. Échec de la lecture : le formulaire reste affiché, le bloc dit
  l'échec (`role="alert"`, charte AC7, TA7) et offre *Réessayer*. Aucun bloc sans avertissement.
-->
<script lang="ts">
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
	import { getVatActivityShares } from '$lib/features/vat-activities/vat-activities.api';
	import { vatActivityWarningText } from '$lib/features/vat-activities/vat-activities-labels';
	import type { VatActivitySharesResponse } from '$lib/features/vat-activities/vat-activities.types';

	interface Props {
		/** L'année de la période. */
		year: number;
		/** La méthode de l'année (celle du formulaire servi). */
		method: string;
	}

	let { year, method }: Props = $props();

	type Etat =
		| { status: 'idle' }
		| { status: 'loading' }
		| { status: 'ok'; reponse: VatActivitySharesResponse }
		| { status: 'error' };
	let etat = $state<Etat>({ status: 'idle' });
	let jeton: object | null = null;

	function lire(y: number): void {
		const moi = {};
		jeton = moi;
		etat = { status: 'loading' };
		getVatActivityShares(y).then(
			(reponse) => {
				if (jeton === moi) etat = { status: 'ok', reponse };
			},
			() => {
				if (jeton === moi) etat = { status: 'error' };
			},
		);
	}

	$effect(() => {
		const y = year;
		const simple = isSimpleVatMethod(method);
		if (simple) lire(y);
		else {
			jeton = null;
			etat = { status: 'idle' };
		}
	});

	/** L'activité d'un avertissement, par son identifiant dans la réponse. */
	function activite(r: VatActivitySharesResponse, id: number) {
		return r.activities.find((a) => a.activityId === id);
	}
</script>

{#if etat.status === 'error'}
	<div class="mb-4 rounded border border-warning bg-warning-soft p-3" role="alert" data-testid="vat-form-activity-shares">
		<p data-testid="vat-form-activity-shares-unavailable">
			{i18nMsg('vat-form-activity-shares-unavailable', 'Les parts des activités n’ont pas pu être lues.')}
		</p>
		<button
			type="button"
			class="mt-1 text-sm underline"
			data-testid="vat-form-activity-shares-retry"
			onclick={() => lire(year)}>{i18nMsg('vat-form-activity-shares-retry', 'Réessayer')}</button
		>
	</div>
{:else if etat.status === 'ok' && etat.reponse.warnings.length > 0}
	{@const r = etat.reponse}
	<div class="mb-4 rounded border border-warning bg-warning-soft p-3" role="status" data-testid="vat-form-activity-shares">
		<p class="mb-1 font-medium">
			{i18nMsg('vat-form-activity-shares-title', 'Parts des activités en { $year }', { year: String(year) })}
		</p>
		<ul class="ml-4 list-disc space-y-1 text-sm">
			{#each r.warnings as w, i (`${w.code}-${w.activityId}-${i}`)}
				<li data-testid="vat-form-activity-share-warning" data-code={w.code}>
					{vatActivityWarningText(w, activite(r, w.activityId), r, i18nLocale())}
				</li>
			{/each}
		</ul>
	</div>
{/if}
