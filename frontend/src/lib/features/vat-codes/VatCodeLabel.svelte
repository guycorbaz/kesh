<!--
  Story 85-4b (AC-10) — **le libellé d'un code TVA, en lecture seule** : celui que montre le
  sélecteur (`libelleOption` : « nom, taux (CODE · chiffre) », taux et chiffre à la date de la
  liste reçue), « — » sans code, « #id » pour un code absent de la liste (liste périmée).
  Employé par la colonne *Code* de la fiche d'une facture et la liste des articles ; 85-5
  l'emploie pour la fiche de l'avoir.

  Story 86-2 (AC-11, Q-2-8) — un code d'activité nomme son activité, lue dans le magasin des
  activités comme au sélecteur ; le magasin n'est lu que si le code montré porte une activité.
-->
<script lang="ts">
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import { libelleOption } from './vat-code-select';
	import type { VatCodeResponse } from './vat-codes.types';

	interface Props {
		/** L'identifiant du code, `null` sans code. */
		codeId: number | null;
		/** Les codes de la société (avec `atDate` pour le taux à la date). */
		codes: readonly VatCodeResponse[];
		testid?: string;
	}

	let { codeId, codes, testid = undefined }: Props = $props();

	const code = $derived(codeId === null ? undefined : codes.find((c) => c.id === codeId));

	$effect(() => {
		if ((code?.activityId ?? null) !== null) void ActivitesDeLaSociete.charger().catch(() => {});
	});

	const texte = $derived.by(() => {
		if (codeId === null) return '—';
		if (!code) return `#${codeId}`;
		const libelle = libelleOption(code, i18nLocale(), (id) => ActivitesDeLaSociete.parId(id));
		// Revue de code P1 (L6) : activités non chargées — le code d'activité le dit.
		const nonCharge =
			(code.activityId ?? null) !== null &&
			ActivitesDeLaSociete.parId(code.activityId as number) === undefined &&
			ActivitesDeLaSociete.enEchec();
		return nonCharge
			? `${libelle} ${i18nMsg('vat-codes-activity-unloaded-mark', '(activité non chargée)')}`
			: libelle;
	});
</script>

<span data-testid={testid} title={texte}>{texte}</span>
