<!--
  Story 84-3b (AC-7 étape 3, C-3b-7) — la proposition d'avancer le verrou de période jusqu'à la fin
  de la période déposée, **jamais imposée** : *Avancer le verrou* appelle le geste existant
  `lockBooks` (audité `books.locked`) ; *Pas maintenant* ne fait rien. Réemployée par 84-4b et 84-5.
  Un refus du serveur s'affiche ici, et *Avancer* reste disponible.
-->
<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { Button } from '$lib/components/ui/button';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { lockBooks } from '$lib/features/settings/settings.api';
	import type { VatBooksLock } from './vat-returns.types';

	interface Props {
		/** La proposition de la réponse du dépôt (`canAdvance` vrai, `proposedThrough` posé). */
		booksLock: VatBooksLock;
		/** Fin : `true` si le verrou a été avancé. */
		onDone: (locked: boolean) => void;
	}

	let { booksLock, onDone }: Props = $props();

	let busy = $state(false);
	let error = $state<string | null>(null);

	async function avancer(): Promise<void> {
		if (busy || !booksLock.proposedThrough) return;
		busy = true;
		error = null;
		try {
			await lockBooks(booksLock.proposedThrough);
			toast.success(
				i18nMsg('vat-returns-lock-done', 'Livres verrouillés jusqu’au { $date }.', {
					date: formatSwissDate(booksLock.proposedThrough),
				}),
			);
			onDone(true);
		} catch (e) {
			error = errorMessageOf(e);
		} finally {
			busy = false;
		}
	}
</script>

<div class="space-y-2 text-sm" data-testid="vat-returns-lock-proposal">
	<p>
		{i18nMsg(
			'vat-returns-lock-question',
			'Le décompte est enregistré comme déposé. Avancer aussi le verrou de période jusqu’au { $date } ? Les livres seront fermés à toute écriture datée jusqu’à ce jour ; ce n’est pas nécessaire au gel du décompte, qui tient sans lui.',
			{ date: formatSwissDate(booksLock.proposedThrough ?? '') },
		)}
	</p>
	{#if booksLock.current}
		<p class="text-muted-foreground" data-testid="vat-returns-lock-current">
			{i18nMsg('vat-returns-lock-current', 'Verrou actuel : { $current }', { current: formatSwissDate(booksLock.current) })}
		</p>
	{/if}
	{#if error}
		<p class="text-destructive" role="alert" data-testid="vat-returns-lock-error">{error}</p>
	{/if}
	<div class="flex flex-wrap justify-end gap-2">
		<Button variant="outline" data-testid="vat-returns-lock-skip" disabled={busy} onclick={() => onDone(false)}>
			{i18nMsg('vat-returns-lock-skip', 'Pas maintenant')}
		</Button>
		<Button data-testid="vat-returns-lock-advance" disabled={busy} onclick={avancer}>
			{i18nMsg('vat-returns-lock-advance', 'Avancer le verrou')}
		</Button>
	</div>
</div>
