<!--
  Story 82-3c (AC-1) — *Écritures comptables → Recoder la TVA* : la page pose son titre
  d'onglet et monte l'écran de la feature `vat-recoding`.
-->
<script lang="ts">
	import VatRecodingScreen from '$lib/features/vat-recoding/VatRecodingScreen.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
</script>

<svelte:head>
	<title>{i18nMsg('vat-recoding-title', 'Recoder la TVA des écritures')} — Kesh</title>
</svelte:head>

<VatRecodingScreen />
