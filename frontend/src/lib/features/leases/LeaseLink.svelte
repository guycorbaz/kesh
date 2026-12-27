<!--
  Le lien vers un bail, ouvert dans un nouvel onglet (Story 80-4c-bis, AC-5, AC-8) : il accompagne un
  refus ou un formulaire (brouillon d'une facture de loyer, 80-5c), et la saisie en cours reste. La mention du nouvel onglet est lue par les lecteurs d'écran.
-->
<script lang="ts">
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	interface Props {
		leaseId: number;
		label: string;
		'data-testid'?: string;
	}
	let { leaseId, label, 'data-testid': testid }: Props = $props();
</script>

<a href="/leases/{leaseId}" target="_blank" rel="noopener" class={LINK_CLASS} data-testid={testid}
	>{label}<span class="sr-only">{' '}{i18nMsg('common-link-new-tab', "(s'ouvre dans un nouvel onglet)")}</span></a
>
