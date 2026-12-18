<!--
  Story 84-3b (AC-9) — supprimer un **brouillon** (jamais un dépôt) : texte propre au brouillon
  initial et au brouillon d'un rectificatif (le décompte déposé reste inchangé) ; `DELETE` avec la
  `version`. `409 VAT_RETURN_IMMUTABLE`, `409 OPTIMISTIC_LOCK_CONFLICT` et tout `404` ferment le
  dialogue sur le message du serveur (la section relit la liste) ; une autre erreur y reste.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { deleteVatReturn } from './vat-returns.api';
	import type { VatReturnDetail } from './vat-returns.types';

	interface Props {
		/** Le brouillon à supprimer. */
		vatReturn: VatReturnDetail;
		onCancel: () => void;
		onDeleted: () => void;
		onConflict: (message: string) => void;
	}

	let { vatReturn, onCancel, onDeleted, onConflict }: Props = $props();

	let busy = $state(false);
	let error = $state<string | null>(null);

	const FERMANTS = new Set(['VAT_RETURN_IMMUTABLE', 'OPTIMISTIC_LOCK_CONFLICT']);

	async function supprimer(): Promise<void> {
		if (busy) return;
		busy = true;
		error = null;
		try {
			await deleteVatReturn(vatReturn.id, vatReturn.version);
			onDeleted();
		} catch (e) {
			if (isApiError(e) && (e.status === 404 || (e.status === 409 && FERMANTS.has(e.code)))) {
				onConflict(errorMessageOf(e));
			} else {
				error = errorMessageOf(e);
			}
		} finally {
			busy = false;
		}
	}
</script>

<Dialog.Root open={true} onOpenChange={(o) => !o && onCancel()}>
	<Dialog.Content data-testid="vat-returns-delete-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('vat-returns-delete-title', 'Supprimer le brouillon')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm" data-testid="vat-returns-delete-body">
			{#if vatReturn.kind === 'correction'}
				{i18nMsg(
					'vat-returns-delete-body-correction',
					'Supprimer ce brouillon de rectificatif ? Le décompte déposé reste inchangé ; vous pourrez préparer un autre rectificatif.',
				)}
			{:else}
				{i18nMsg('vat-returns-delete-body', 'Supprimer ce brouillon ? Rien n’a été déposé ; vous pourrez en préparer un autre.')}
			{/if}
		</p>
		{#if error}
			<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-delete-error">{error}</p>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={onCancel} data-testid="vat-returns-delete-cancel">
				{i18nMsg('vat-returns-cancel', 'Annuler')}
			</Button>
			<Button variant="destructive" onclick={supprimer} disabled={busy} data-testid="vat-returns-delete-confirm">
				{i18nMsg('vat-returns-delete-confirm', 'Supprimer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
