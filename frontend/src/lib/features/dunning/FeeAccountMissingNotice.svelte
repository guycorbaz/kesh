<!--
  Story 67-1b (#401, D32) — l'avertissement « aucun compte de produit des frais de
  rappel désigné », montré AVANT le clic par le dialogue de règlement et par la
  fenêtre du règlement groupé quand le paiement porte des frais.

  Il ne retient rien : le refus du serveur (`DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`)
  reste le filet. L'Administrateur reçoit un lien vers les réglages des rappels ; un
  autre rôle, à qui la page est fermée, une phrase qui lui dit à qui s'adresser.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	type Props = {
		/** L'utilisateur est-il Administrateur (seul à ouvrir `/settings/dunning`) ? */
		isAdmin: boolean;
		testid?: string;
	};

	let { isAdmin, testid = 'fee-account-missing' }: Props = $props();
</script>

<div
	class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
	role="status"
	data-testid={testid}
>
	<p>
		{i18nMsg(
			'dunning-fee-account-missing-warning',
			'Ce paiement comprend des frais de rappel, mais aucun compte de produit des frais de rappel n’est désigné : la part de frais sera refusée.',
		)}
	</p>
	{#if isAdmin}
		<a class="underline" href="/settings/dunning" data-testid="{testid}-link">
			{i18nMsg('dunning-fee-account-missing-link', 'Désigner le compte dans les réglages des rappels')}
		</a>
	{:else}
		<p data-testid="{testid}-ask-admin">
			{i18nMsg(
				'dunning-fee-account-missing-ask-admin',
				'Demandez à un Administrateur de désigner le compte dans Administration → Paramètres → Rappels débiteurs.',
			)}
		</p>
	{/if}
</div>
