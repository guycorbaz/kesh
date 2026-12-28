<!--
@component
Story 86-3b (AC-10) — le champ facultatif « Activité » d'une ligne d'exportation (TDFN, taux
forfaitaire) : un `NativeSelect` dont les options sont les activités **actives** du magasin de
86-2 (numéro et libellé), plus « Non ventilée » (valeur vide, par défaut) ; une activité inactive
déjà posée reste affichée, marquée « inactive ». Le formulaire d'écriture et le dialogue des
attributs de ligne l'emploient tous deux ; chacun décide s'il l'affiche
(`activiteDExportationOfferte`, ou une activité déjà posée).

Revue de code P1 (M1) — `nonAdmise` : l'activité posée n'est plus admise (la date est passée en
méthode effective, la méthode de l'année a changé) ; le champ reste visible et retirable, avec la
phrase qui dit quoi faire — jamais de retrait muet (C-3b-9). Revue P1 (L2) : le libellé entier de
l'activité choisie reste consultable (`title`), le champ s'élargit.
-->
<script lang="ts">
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import type { VatActivity } from '$lib/features/vat-activities/vat-activities.types';

	interface Props {
		/** L'activité posée, `null` = non ventilée. */
		value: number | null;
		/** Préfixe des `data-testid` et de l'`id`. */
		idPrefix: string;
		disabled?: boolean;
		/** L'activité posée n'est plus admise sur la ligne : signalée, à retirer. */
		nonAdmise?: boolean;
		onchange: (activityId: number | null) => void;
	}

	let { value, idPrefix, disabled = false, nonAdmise = false, onchange }: Props = $props();

	$effect(() => {
		void ActivitesDeLaSociete.charger().catch(() => undefined);
	});

	/** Les actives, et l'activité posée même inactive (elle reste affichée). */
	const options = $derived(
		ActivitesDeLaSociete.toutes().filter((a) => a.active || a.id === value),
	);

	function libelle(a: VatActivity): string {
		const inactive = a.active ? '' : ` (${i18nMsg('journal-entries-vat-activity-inactive', 'inactive')})`;
		return `${a.activityNumber} — ${a.label}${inactive}`;
	}

	const choisie = $derived(options.find((a) => a.id === value));

	function changer(e: Event) {
		const brut = (e.currentTarget as HTMLSelectElement).value;
		onchange(brut === '' ? null : Number(brut));
	}
</script>

<div class="mt-1">
	<label class="flex items-center gap-1 text-xs" for="{idPrefix}-activity">
		<span class="text-muted-foreground">
			{i18nMsg('journal-entries-vat-activity-label', 'Activité')}
		</span>
		<NativeSelect
			id="{idPrefix}-activity"
			class="w-72 max-w-full"
			data-testid="{idPrefix}-activity"
			value={value === null ? '' : String(value)}
			title={choisie ? libelle(choisie) : undefined}
			aria-invalid={nonAdmise ? true : undefined}
			aria-describedby={nonAdmise ? `${idPrefix}-activity-not-allowed` : undefined}
			{disabled}
			onchange={changer}
		>
			<option value="">{i18nMsg('journal-entries-vat-activity-none', 'Non ventilée')}</option>
			{#each options as a (a.id)}
				<option value={String(a.id)}>{libelle(a)}</option>
			{/each}
		</NativeSelect>
	</label>
	{#if nonAdmise}
		<p
			id="{idPrefix}-activity-not-allowed"
			class="mt-1 text-xs text-destructive"
			data-testid="{idPrefix}-activity-not-allowed"
		>
			{i18nMsg(
				'journal-entries-vat-activity-not-allowed',
				'Une activité ne se pose que sur une exportation (chiffre 220) en TDFN ou au taux forfaitaire : choisissez « Non ventilée », sinon l’écriture sera refusée à l’enregistrement.'
			)}
		</p>
	{/if}
</div>
