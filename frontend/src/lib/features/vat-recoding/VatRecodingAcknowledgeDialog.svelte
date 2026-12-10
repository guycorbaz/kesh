<!--
  Story 82-3c (AC-5) — la confirmation de l'accusé, **avant** l'envoi d'une sélection qui
  porte une écriture d'une période verrouillée (Administrateur), ou au rejeu des écritures
  refusées faute d'accusé. Patron du dialogue d'accusé de 36-16a (`ProjectReassignDialog`) :
  aucun composant d'accusé partagé n'existe (82-2b n'est pas livrée).

  Elle nomme le nombre d'écritures concernées, la borne du verrou, la plage de leurs dates et,
  au rejeu seulement, les exercices du refus (`details.fiscalYears`) : l'aperçu ne les porte pas.
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';

	interface Props {
		/** Écritures concernées. */
		nombre: number;
		/** Borne du verrou (`AAAA-MM-JJ`), ou `null`. */
		borne: string | null;
		/** Plage des dates des écritures concernées ; `null` si inconnue. */
		du: string | null;
		au: string | null;
		/** Exercices clos du refus (rejeu) ; vide avant l'envoi. */
		exercices?: string[];
		onConfirmer: () => void;
		onAnnuler: () => void;
	}

	let { nombre, borne, du, au, exercices = [], onConfirmer, onAnnuler }: Props = $props();
</script>

<Dialog.Root open={true} onOpenChange={(o) => !o && onAnnuler()}>
	<Dialog.Content data-testid="vat-recoding-ack-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('vat-recoding-ack-title', 'Période verrouillée')}</Dialog.Title>
		</Dialog.Header>
		<div class="space-y-2 text-sm">
			<p data-testid="vat-recoding-ack-count">
				{i18nMsg('vat-recoding-ack-count', 'Écritures d’une période verrouillée : { $n }.', { n: nombre })}
			</p>
			{#if borne}
				<p data-testid="vat-recoding-ack-through">
					{i18nMsg('vat-recoding-ack-through', 'Les livres sont verrouillés jusqu’au { $date }.', {
						date: formatSwissDate(borne),
					})}
				</p>
			{/if}
			{#if du && au}
				<p data-testid="vat-recoding-ack-range">
					{i18nMsg('vat-recoding-ack-range', 'Dates des écritures : du { $from } au { $to }.', {
						from: formatSwissDate(du),
						to: formatSwissDate(au),
					})}
				</p>
			{/if}
			{#if exercices.length > 0}
				<p data-testid="vat-recoding-ack-fiscal-years">
					{i18nMsg('vat-recoding-ack-fiscal-years', 'Exercices concernés : { $names }.', {
						names: exercices.join(', '),
					})}
				</p>
			{/if}
			<p>
				{i18nMsg(
					'vat-recoding-ack-body',
					'Le recodage change le décompte de TVA de ces périodes. Confirmez-vous ?',
				)}
			</p>
		</div>
		<Dialog.Footer>
			<Button variant="outline" onclick={onAnnuler} data-testid="vat-recoding-ack-cancel">
				{i18nMsg('vat-recoding-ack-cancel', 'Annuler')}
			</Button>
			<Button onclick={onConfirmer} data-testid="vat-recoding-ack-confirm">
				{i18nMsg('vat-recoding-ack-confirm', 'Confirmer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
