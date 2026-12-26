<!--
  Story 87-4 (AC-13) — *Mensuel → Échéancier TVA* : les échéances de l'année (remise, paiement,
  corrections de l'exercice, acomptes) et le seuil de libération, en lecture seule, tous rôles (le
  lien vers les réglages de l'état sans réglage est réservé à l'Administrateur).
-->
<script lang="ts">
	import VatCalendarScreen from '$lib/features/vat-calendar/VatCalendarScreen.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { canWriteVatReturns } from '$lib/features/vat-returns/vat-returns-access';
</script>

<svelte:head>
	<title>{i18nMsg('vat-calendar-title', 'Échéancier TVA')} — Kesh</title>
</svelte:head>

<VatCalendarScreen
	isAdmin={authState.currentUser?.role === 'Admin'}
	canWriteInstalments={canWriteVatReturns(authState.currentUser?.role)}
/>
