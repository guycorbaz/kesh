<!--
  Story 87-5b (AC-1, AC-14) — *Acomptes TVA* : les acomptes du décompte annuel de l'année, tous rôles
  en lecture ; saisie, modification et suppression pour le Comptable et l'Administrateur
  (`canWriteVatReturns`, C-5b-2). Sans entrée de menu (C-5b-1) : on y arrive depuis l'échéancier,
  le décompte annuel et le rapprochement.
-->
<script lang="ts">
	import VatInstalmentsScreen from '$lib/features/vat-instalments/VatInstalmentsScreen.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { canWriteVatReturns } from '$lib/features/vat-returns/vat-returns-access';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
</script>

<svelte:head>
	<title>{i18nMsg('vat-instalments-title', 'Acomptes TVA')} — Kesh</title>
</svelte:head>

<VatInstalmentsScreen canWrite={canWriteVatReturns(authState.currentUser?.role)} />
