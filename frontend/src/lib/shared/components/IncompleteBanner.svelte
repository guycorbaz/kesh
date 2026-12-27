<script lang="ts">
	import { i18nMsg } from '$lib/features/onboarding/onboarding.svelte';

	/**
	 * Story 113-1 (#2072, AC6) — l'utilisateur peut terminer la configuration (il est
	 * Administrateur). Obligatoire : un appel qui l'oublie échoue à `npm run check`. Un
	 * non-administrateur ne voit pas le lien *Terminer la configuration* et lit un texte
	 * qui ne l'adresse pas à qui ne peut agir (manuel : marqueur R1863).
	 */
	let { canFinish }: { canFinish: boolean } = $props();

	function msg(key: string, fallback: string): string {
		return i18nMsg(key, fallback);
	}
</script>

<div
	class="flex items-center justify-between bg-blue-100 px-4 py-2 text-sm text-blue-900"
	role="status"
	data-testid="incomplete-config-banner"
>
	{#if canFinish}
		<!-- Story 36-17 (#1187, D5) : terminer AVANT d'utiliser Kesh — sans exercice ni réglages
		     de facturation, Kesh n'est pas prêt. Même phrase que l'écran de reprise de l'assistant. -->
		<span>{msg('incomplete-banner-text', "Configuration incomplète : terminez-la avant d'utiliser Kesh.")}</span>
		<a
			href="/onboarding"
			class="rounded px-3 py-1 text-sm font-medium text-primary underline"
		>
			{msg('incomplete-banner-cta', 'Terminer la configuration')}
		</a>
	{:else}
		<span>{msg('incomplete-banner-text-non-admin', "Configuration incomplète : l'administrateur doit la terminer.")}</span>
	{/if}
</div>
