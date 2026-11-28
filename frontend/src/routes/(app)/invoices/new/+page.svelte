<script lang="ts">
	import InvoiceForm from '$lib/components/invoices/InvoiceForm.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
</script>

<svelte:head>
	<title>{i18nMsg('invoice-new-title', 'Nouvelle facture')} — Kesh</title>
</svelte:head>

<h1 class="mb-6 text-2xl font-semibold text-text">{i18nMsg('invoice-new-title', 'Nouvelle facture')}</h1>
<InvoiceForm />
