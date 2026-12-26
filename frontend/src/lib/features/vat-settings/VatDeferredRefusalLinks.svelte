<!--
  Story 87-1b (AC-8) — sous le message d'un refus de validation `VAT_DEFERRED_ACCOUNT_MISSING` ou
  `VAT_DEFERRED_ACCOUNT_AMBIGUOUS` (87-1a, AC-12), les deux remèdes : le plan comptable, et, pour
  l'Administrateur seul, *Paramètres → TVA* (où l'écran montre les comptes différés retenus).

  Le message lui-même reste celui du serveur, rendu par la page ; ce composant ne rend **rien**
  pour tout autre code (`code` est celui de l'erreur, gardé par la page à côté du message et
  effacé avec lui).
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { estRefusCompteDiffere } from './vat-received';

	interface Props {
		/** Le code de l'erreur de validation, `null` sans erreur ou hors `ApiError`. */
		code: string | null;
	}

	let { code }: Props = $props();

	const isAdmin = $derived(authState.currentUser?.role === 'Admin');
</script>

{#if estRefusCompteDiffere(code)}
	<p class="flex flex-wrap gap-x-4 gap-y-1 text-sm" data-testid="vat-deferred-refusal-links">
		<a class={LINK_CLASS} href="/accounts" data-testid="vat-deferred-refusal-chart">
			{i18nMsg('vat-settings-deferred-refusal-chart', 'Ouvrir le plan comptable')}
		</a>
		{#if isAdmin}
			<a class={LINK_CLASS} href="/settings/vat" data-testid="vat-deferred-refusal-settings">
				{i18nMsg('vat-settings-deferred-refusal-settings', 'Voir les comptes différés (Paramètres → TVA)')}
			</a>
		{/if}
	</p>
{/if}
