<!--
  Story 83-2b (AC-1) — *Mensuel → Décompte TVA* : le formulaire de l'AFC rempli depuis les livres,
  pour l'année et la période choisies (tous rôles ; le lien vers les réglages de l'état vide est
  réservé à l'Administrateur).
-->
<script lang="ts">
	import VatFormScreen from '$lib/features/vat-form/VatFormScreen.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
</script>

<svelte:head>
	<title>{i18nMsg('vat-form-title', 'Décompte TVA')} — Kesh</title>
</svelte:head>

<VatFormScreen isAdmin={authState.currentUser?.role === 'Admin'} />
