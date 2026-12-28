<!--
  Story 67-1b (L-3) — remplaçant de test de `CancelReconciliationDialog` : un seul bouton, qui
  rend le succès de l'annulation au parent (`onSuccess`), pour jouer le site de relecture
  `afterReconciliationCancelled` de la fiche facture sans monter le vrai dialogue.
  Story 87-6c (AC-8) : la réponse rendue est celle que le test a posée (`poserResultatDuStub`).
-->
<script lang="ts">
	import type { CancelReconciliationResponse } from './reconciliation.types';
	import { resultatDuStub } from './cancel-reconciliation-stub.test-helper';

	let {
		onSuccess,
	}: {
		bankTransactionId?: number;
		open?: boolean;
		onClose?: () => void;
		onSuccess: (result?: CancelReconciliationResponse) => void;
	} = $props();
</script>

<button type="button" data-testid="stub-reconciliation-success" onclick={() => onSuccess(resultatDuStub())}>
	ok
</button>
