<!--
  Story 67-1b (L-3) — remplaçant de test de `CancelReconciliationDialog` : un seul bouton, qui
  rend le succès de l'annulation au parent (`onSuccess`), pour jouer le site de relecture
  `afterReconciliationCancelled` de la fiche facture sans monter le vrai dialogue.
-->
<script lang="ts">
	let {
		onSuccess,
	}: { bankTransactionId?: number; open?: boolean; onClose?: () => void; onSuccess: () => void } =
		$props();
</script>

<button type="button" data-testid="stub-reconciliation-success" onclick={() => onSuccess()}>
	ok
</button>
