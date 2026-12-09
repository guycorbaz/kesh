<!--
  Doublure de test (Story 94-1, #1727) — un dialogue ouvert, au bouton de fermeture par défaut
  (`showCloseButton` de `dialog-content`) et à un pied qui le demande (`dialog-footer`).
-->
<script lang="ts">
	import * as Dialog from './index.js';
</script>

<Dialog.Root open={true}>
	<Dialog.Content>
		<Dialog.Title>Titre</Dialog.Title>
		<Dialog.Footer showCloseButton={true} />
	</Dialog.Content>
</Dialog.Root>
