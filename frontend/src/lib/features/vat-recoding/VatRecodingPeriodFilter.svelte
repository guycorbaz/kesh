<!--
  Story 82-3c (AC-2, AC-1 bis) — le filtre de **période**, pièce détachée réemployée par
  l'appariement (82-4b) : du / au, deux dates exigées (`saisieDeFiltre` : aucune date
  incomplète ne part), le refus de borne et son bouton, et le message d'une société sans
  année couverte par une inscription (`firstAssessedYear: null`). La liste des comptes reste
  propre à chaque onglet.

  L'écran ne connaît pas la borne avant la première réponse et ne la recalcule pas (règle du
  serveur, C-82-3c-6) : il la lit dans le refus `400 VAT_RECODING_BEFORE_FIRST_YEAR`.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { saisieDeFiltre, sortieDeFiltre } from '$lib/shared/utils/date-filtre';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { motifRefus } from './vat-recoding';
	import type { Periode } from './vat-recoding-ecran';

	interface Props {
		/** La période partagée (objet réactif de la coque, modifié en place). */
		periode: Periode;
		/** L'année du refus de borne, ou `null` sans refus. */
		refusBorne?: number | null;
		/** `firstAssessedYear: null` : aucune année réglée n'est couverte par une inscription. */
		sansAnnee?: boolean;
		/** Appelé après le bouton de borne (l'onglet efface le refus). */
		onBorne?: () => void;
		disabled?: boolean;
		/**
		 * Préfixe des `id` et `data-testid` (Story 82-4b) : les onglets restent tous montés, deux
		 * filtres ne doivent pas porter les mêmes identifiants. Défaut : celui de 82-3c.
		 */
		prefixe?: string;
	}

	let {
		periode,
		refusBorne = null,
		sansAnnee = false,
		onBorne,
		disabled = false,
		prefixe = 'vat-recoding',
	}: Props = $props();

	/** Pose le 1er janvier de l'année de la borne, et le 31 décembre si `to` la précède. */
	function poserBorne(annee: number) {
		const debut = `${annee}-01-01`;
		periode.from = debut;
		if (periode.to === '' || periode.to < debut) periode.to = `${annee}-12-31`;
		onBorne?.();
	}
</script>

<div class="flex flex-wrap items-end gap-3" data-testid="{prefixe}-period">
	<div>
		<label class="mb-1 block text-sm font-medium" for="{prefixe}-from">
			{i18nMsg('vat-recoding-from', 'Du')}
		</label>
		<Input
			id="{prefixe}-from"
			type="date"
			value={periode.from}
			required
			{disabled}
			onchange={(e: Event) => saisieDeFiltre(e, (d) => (periode.from = d))}
			onblur={(e: Event) => sortieDeFiltre(e, periode.from)}
			aria-describedby={refusBorne !== null ? `${prefixe}-bound` : undefined}
			data-testid="{prefixe}-from"
		/>
	</div>
	<div>
		<label class="mb-1 block text-sm font-medium" for="{prefixe}-to">
			{i18nMsg('vat-recoding-to', 'Au')}
		</label>
		<Input
			id="{prefixe}-to"
			type="date"
			value={periode.to}
			required
			{disabled}
			onchange={(e: Event) => saisieDeFiltre(e, (d) => (periode.to = d))}
			onblur={(e: Event) => sortieDeFiltre(e, periode.to)}
			data-testid="{prefixe}-to"
		/>
	</div>
	{#if periode.from && periode.to}
		<p class="text-sm text-text-muted" data-testid="{prefixe}-period-swiss">
			{formatSwissDate(periode.from)} – {formatSwissDate(periode.to)}
		</p>
	{/if}
</div>

{#if refusBorne !== null}
	<div class="mt-2 space-y-1 text-sm" id="{prefixe}-bound" role="alert" data-testid="{prefixe}-bound">
		<p>{motifRefus('VAT_RECODING_BEFORE_FIRST_YEAR', { firstAssessedYear: refusBorne })}</p>
		<Button size="sm" variant="outline" onclick={() => refusBorne !== null && poserBorne(refusBorne)} data-testid="{prefixe}-bound-apply">
			{i18nMsg('vat-recoding-bound-apply', 'Commencer au { $date }', { date: formatSwissDate(`${refusBorne}-01-01`) })}
		</Button>
	</div>
{/if}

{#if sansAnnee}
	<div class="mt-2 space-y-1 text-sm" role="status" data-testid="{prefixe}-no-year">
		<p>{motifRefus('VAT_RECODING_BEFORE_FIRST_YEAR', { firstAssessedYear: null })}</p>
		<a class="text-primary underline" href="/settings/vat" data-testid="{prefixe}-no-year-link">
			{i18nMsg('vat-recoding-settings-link', 'Régler les années et les inscriptions dans Paramètres → TVA')}
		</a>
	</div>
{/if}
