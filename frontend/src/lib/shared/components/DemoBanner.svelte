<script lang="ts">
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { onboardingState, i18nMsg } from '$lib/features/onboarding/onboarding.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { notifyError } from '$lib/shared/utils/notify';

	let showConfirm = $state(false);
	let resetting = $state(false);

	// ⛔ Story 25-1a (#377) — la réinitialisation exige le rôle Admin depuis que la
	// route est passée dans le bloc `admin_routes`. Le bouton est MASQUÉ et non
	// désactivé : un contrôle visible mais mort fait chercher la panne du mauvais
	// côté. Patron `isAdmin` déjà en usage pour la navigation admin-only.
	let isAdmin = $derived(authState.currentUser?.role === 'Admin');

	function msg(key: string, fallback: string): string {
		return i18nMsg(key, fallback);
	}

	async function handleReset() {
		resetting = true;
		try {
			await onboardingState.resetDemo();
			showConfirm = false;
		} catch (e) {
			// ⚠️ Un 403 n'est pas une panne, et deux causes le produisent : le rôle
			// (`FORBIDDEN`, Story 25-1a #377) et le réglage du serveur absent
			// (`ONBOARDING_RESET_FORBIDDEN`, #1961). On les distingue par le CODE.
			if (isApiError(e) && e.code === 'ONBOARDING_RESET_FORBIDDEN') {
				notifyError(
					msg(
						'demo-reset-not-enabled',
						"La réinitialisation n'est pas activée sur ce serveur (réglage KESH_PRODUCTION_RESET). Demandez à la personne qui gère le serveur ; voir le manuel d'administration, Premier démarrage."
					)
				);
			} else if (isApiError(e) && e.status === 403) {
				notifyError(
					msg('demo-reset-forbidden', 'Seul un administrateur peut réinitialiser cette instance')
				);
			} else {
				notifyError(msg('demo-reset-error', 'Erreur lors de la réinitialisation'));
			}
			// Story 114-6 (#1199) — après un refus, rien n'a été réinitialisé : pas de navigation.
			return;
		} finally {
			resetting = false;
		}
		// Hors du `try` des refus : un échec de la navigation ne se dirait pas « Erreur lors de la
		// réinitialisation », celle-ci ayant réussi. SvelteKit ne rejette `goto` que pour une URL
		// externe : ce rejet n'est pas attrapé (angle mort assumé, fiche 114-6).
		await goto('/onboarding');
	}
</script>

<div
	class="flex items-center justify-between bg-yellow-100 px-4 py-2 text-sm text-yellow-900"
	role="status"
>
	<span>{msg('demo-banner-text', 'Instance de démonstration — données fictives')}</span>
	{#if isAdmin}
		<Button variant="outline" size="sm" onclick={() => (showConfirm = true)}>
			{msg('demo-banner-reset', 'Réinitialiser pour la production')}
		</Button>
	{/if}
</div>

<Dialog.Root bind:open={showConfirm}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{msg('demo-reset-confirm-title', "Réinitialiser l'instance")}</Dialog.Title>
			<Dialog.Description>
				{msg('demo-reset-confirm-body', 'Toutes les données de démonstration seront supprimées. Voulez-vous continuer ?')}
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (showConfirm = false)} disabled={resetting}>
				{msg('demo-reset-confirm-cancel', 'Annuler')}
			</Button>
			<Button variant="destructive" onclick={handleReset} disabled={resetting}>
				{resetting ? '...' : msg('demo-reset-confirm-ok', 'Confirmer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
