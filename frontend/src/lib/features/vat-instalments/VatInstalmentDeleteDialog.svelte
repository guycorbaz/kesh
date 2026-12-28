<!--
  Story 87-5b (AC-5, C-5b-10, C-5b-11) — la confirmation de l'écran des acomptes, **seule fenêtre**
  de l'écran : supprimer un acompte non payé (`DELETE { version }`, `204` → relecture), ou, en
  variante `abandon`, abandonner une saisie non enregistrée avant de **remplacer le panneau** (une
  confirmation simple, sans geste serveur). Quitter la page, *Retour* et le changement d'année passent
  par la garde commune `guardUnsavedChanges` (revue de code P1, M-1).

  Refus du `DELETE` : `409 OPTIMISTIC_LOCK_CONFLICT`, `409 VAT_INSTALMENT_PAID` et `404` ferment le
  dialogue sur le message (l'écran relit) ; une autre erreur y reste ; une issue inconnue relit.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import { deleteVatInstalment } from './vat-instalments.api';
	import type { VatInstalment } from './vat-instalments.types';

	type Props =
		| {
				mode: 'delete';
				/** L'acompte à supprimer (non payé). */
				instalment: VatInstalment;
				onCancel: () => void;
				onDeleted: () => void;
				/** Le dialogue se ferme ; l'écran relit et affiche le message. */
				onReload: (message: string) => void;
		  }
		| {
				mode: 'abandon';
				onCancel: () => void;
				/** L'utilisateur abandonne sa saisie. */
				onConfirm: () => void;
		  };

	let props: Props = $props();

	let busy = $state(false);
	let error = $state<string | null>(null);

	const FERMANTS = new Set(['OPTIMISTIC_LOCK_CONFLICT', 'VAT_INSTALMENT_PAID']);

	async function confirmer(): Promise<void> {
		if (props.mode === 'abandon') {
			props.onConfirm();
			return;
		}
		if (busy) return;
		const p = props;
		busy = true;
		error = null;
		try {
			await deleteVatInstalment(p.instalment.id, p.instalment.version);
			p.onDeleted();
		} catch (e) {
			if (isUnknownOutcome(e) || !isApiError(e)) {
				p.onReload(
					i18nMsg(
						'vat-instalments-unknown-outcome-delete',
						'La réponse n’est pas parvenue : vérifiez la liste, l’acompte a peut-être été supprimé.',
					),
				);
			} else if (e.status === 404 || (e.status === 409 && FERMANTS.has(e.code))) {
				p.onReload(
					e.code === 'OPTIMISTIC_LOCK_CONFLICT'
						? i18nMsg(
								'vat-instalments-conflict',
								'L’acompte a changé depuis l’ouverture ; la liste a été relue. Vérifiez-le avant de recommencer.',
							)
						: errorMessageOf(e),
				);
			} else {
				error = errorMessageOf(e);
			}
		} finally {
			busy = false;
		}
	}
</script>

<!-- Pendant l'envoi, la fenêtre ne se ferme pas : la demande partie irait à son terme sans que rien ne le dise. -->
<Dialog.Root open={true} onOpenChange={(o) => !o && !busy && props.onCancel()}>
	<Dialog.Content
		data-testid={props.mode === 'delete' ? 'vat-instalment-delete-dialog' : 'vat-instalment-abandon-dialog'}
		escapeKeydownBehavior={busy ? 'ignore' : 'close'}
		interactOutsideBehavior={busy ? 'ignore' : 'close'}
		showCloseButton={!busy}
	>
		<Dialog.Header>
			<Dialog.Title>
				{props.mode === 'delete'
					? i18nMsg('vat-instalments-delete-title', 'Supprimer l’acompte n° { $sequence } de { $year } ?', {
							sequence: props.instalment.sequence,
							year: props.instalment.year,
						})
					: i18nMsg('vat-instalments-abandon-title', 'Abandonner la saisie ?')}
			</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm" data-testid="vat-instalment-dialog-body">
			{#if props.mode === 'delete'}
				{i18nMsg('vat-instalments-delete-body', 'Il n’a pas été payé ; il disparaît de la liste.')}
			{:else}
				{i18nMsg('vat-instalments-abandon-body', 'La saisie en cours n’est pas enregistrée ; elle sera perdue.')}
			{/if}
		</p>
		{#if error}
			<p class="text-sm text-destructive" role="alert" data-testid="vat-instalment-delete-error">{error}</p>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={props.onCancel} disabled={busy} data-testid="vat-instalment-dialog-cancel">
				{i18nMsg('vat-instalments-cancel', 'Annuler')}
			</Button>
			<Button variant="destructive" onclick={confirmer} disabled={busy} data-testid="vat-instalment-dialog-confirm">
				{props.mode === 'delete'
					? i18nMsg('vat-instalments-delete-confirm', 'Supprimer')
					: i18nMsg('vat-instalments-abandon-confirm', 'Abandonner la saisie')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
