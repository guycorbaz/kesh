<!-- Hôte de test : pose la garde des modifications non enregistrées, toujours « modifié ». -->
<script lang="ts">
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';

	guardUnsavedChanges({ isDirty: () => true });
</script>
