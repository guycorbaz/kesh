<script lang="ts">
	/**
	 * Story 113-1 (#2072, AC6) — l'écran neutre de l'assistant pour un non-administrateur.
	 *
	 * Seul un Administrateur mène l'assistant de configuration (le serveur refuse les
	 * étapes aux autres rôles, `403`). Règle de Guy du 2026-12-15 : un rôle ne voit pas ce
	 * qu'il ne peut faire — aucun bouton d'étape, seulement un message qui l'adresse à
	 * l'administrateur, et la déconnexion, que la mise en page de l'assistant n'offre pas
	 * ailleurs. Manuel : marqueur R1862. Le libellé du bouton a sa propre clé
	 * (`onboarding-admin-only-logout`, même texte que `layout-logout`) : la garde
	 * `lint-i18n-ownership` interdit d'emprunter une clé de la mise en page.
	 */
	import { Button } from '$lib/components/ui/button';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	async function logout() {
		await authState.logout();
		window.location.replace('/login');
	}
</script>

<div class="flex flex-col items-center gap-4 p-8 text-center" data-testid="onboarding-screen-admin-only">
	<h2 class="text-xl font-semibold">
		{i18nMsg('onboarding-admin-only-title', 'Configuration en attente')}
	</h2>
	<p>
		{i18nMsg(
			'onboarding-admin-only-text',
			"La configuration n'est pas terminée. Seul un administrateur peut la terminer : adressez-vous à lui."
		)}
	</p>
	<Button variant="outline" onclick={logout} data-testid="onboarding-admin-only-logout">
		{i18nMsg('onboarding-admin-only-logout', 'Se déconnecter')}
	</Button>
</div>
