<!--
  Story tva1-3 (AC-15) — *Paramètres → TVA* (Administrateur) : inscriptions au
  registre de la TVA et réglage de chaque année civile.
-->
<script lang="ts">
	import VatSettingsScreen from '$lib/features/vat-settings/VatSettingsScreen.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
</script>

<svelte:head>
	<title>{i18nMsg('vat-settings-title', 'Paramètres TVA')} — Kesh</title>
</svelte:head>

<VatSettingsScreen />
