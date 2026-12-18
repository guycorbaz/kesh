<!--
  Story 105-5 (#2128) — remplaçant de `BankImportUpload` pour le test de la page : il porte le même
  `data-testid` que le vrai composant (`BankImportUpload.svelte:369`), rend le nombre de comptes reçus et
  offre un bouton qui appelle `onSuccess`, pour rendre réalisable le déclencheur « import réussi ».
-->
<script lang="ts">
	let {
		bankAccounts,
		onSuccess,
	}: { bankAccounts: unknown[]; onSuccess?: (imported: unknown) => void } = $props();
</script>

<section data-testid="bank-import-upload">
	<span data-testid="bank-import-upload-stub-accounts">{bankAccounts.length}</span>
	<button type="button" data-testid="bank-import-upload-stub-success" onclick={() => onSuccess?.({ id: 0 })}>
		ok
	</button>
</section>
