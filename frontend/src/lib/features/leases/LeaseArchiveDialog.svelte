<!--
  La confirmation d'archivage d'une fiche de bail (Story 80-1b).

  Patron de verrou de la 70-1b-1 (`DeleteBankImportAction.svelte`) : `bind:open` (un seul état) et,
  pendant l'envoi, ni Échap, ni clic extérieur, ni croix ; « Annuler » et « Archiver » désactivés.
  L'erreur d'un archivage s'affiche DANS le dialogue (un dialogue modal ouvert rend une bulle
  inatteignable) ; seuls `LEASE_ARCHIVED`, le verrou et `NOT_FOUND` le ferment et sont rendus à la
  page, qui les montre au bandeau.
-->
<script lang="ts">
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { archiveLease } from './leases.api';
	import type { LeaseResponse } from './leases.types';
	import { refusalPlace } from './lease-helpers';
	import type { LeaseFailure } from './LeaseForm.svelte';

	type Props = {
		open: boolean;
		lease: LeaseResponse;
		onArchived: (lease: LeaseResponse) => void;
		onFailure: (failure: LeaseFailure) => void;
	};
	let { open = $bindable(), lease, onArchived, onFailure }: Props = $props();

	let submitting = $state(false);
	let errorMsg = $state('');

	$effect(() => {
		if (open) errorMsg = '';
	});

	async function confirm() {
		if (submitting) return;
		submitting = true;
		errorMsg = '';
		try {
			const archived = await archiveLease(lease.id, lease.version);
			open = false;
			onArchived(archived);
		} catch (err) {
			const message = errorMessageOf(err);
			const place = isApiError(err) ? refusalPlace(err.code, err.details) : { kind: 'general' as const };
			if (place.kind === 'banner') {
				open = false;
				onFailure({ message, reload: place.reload });
			} else if (place.kind === 'notFound') {
				open = false;
				onFailure({ message, reload: 'aucun', notFound: true });
			} else {
				errorMsg = message;
			}
		} finally {
			submitting = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
		data-testid="lease-archive-dialog"
	>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('leases-archive-title', 'Archiver ce bail ?')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm">
			{i18nMsg('leases-archive-body', 'Le lot du mois ignorera ce bail.')}
		</p>
		{#if errorMsg}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="lease-archive-error"
			>
				{errorMsg}
			</div>
		{/if}
		<Dialog.Footer>
			<Button
				variant="outline"
				disabled={submitting}
				onclick={() => (open = false)}
				data-testid="lease-archive-cancel"
			>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button disabled={submitting} onclick={confirm} data-testid="lease-archive-confirm">
				{submitting ? i18nMsg('common-saving', 'Enregistrement…') : i18nMsg('leases-archive', 'Archiver')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
