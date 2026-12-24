<!--
  Story 106-1 (#2049) — bandeau sous l'en-tête de l'application, pour un
  Administrateur seulement, quand des fiches de client **actives** ont un
  numéro en collision ou trop long une fois normalisé (`count > 0`). Il dit le
  nombre de fiches et que, tant qu'elles ne sont pas corrigées, les sauvegardes
  de l'installation ne pourront pas être restaurées, et renvoie à la page de
  liste. `role="status"`, jamais `alert` (comme `BackupScheduleBanner`) : un
  avertissement du cadre, non une erreur.

  Lecture : au montage puis toutes les 30 minutes tant que l'application est
  ouverte ; il s'éteint donc au rechargement de la page, ou au plus tard 30
  minutes après la correction. Un échec de la première lecture n'affiche aucun
  bandeau ; un échec ultérieur garde le dernier état lu.
-->
<script lang="ts">
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { clientNumberIssuesState, refreshClientNumberIssuesState } from './client-number-issues.svelte';

	const REFRESH_MS = 30 * 60_000;

	let isAdmin = $derived(authState.currentUser?.role === 'Admin');

	$effect(() => {
		if (!isAdmin) return;
		void refreshClientNumberIssuesState();
		const timer = setInterval(() => void refreshClientNumberIssuesState(), REFRESH_MS);
		return () => clearInterval(timer);
	});

	let count = $derived(isAdmin ? (clientNumberIssuesState.value?.count ?? 0) : 0);
</script>

{#if count > 0}
	<div
		role="status"
		class="flex items-center justify-between gap-3 border-b border-warning bg-warning/10 px-4 py-2 text-sm text-text"
		data-testid="client-number-issues-banner"
	>
		<span>
			{#if count === 1}
				{i18nMsg(
					'contacts-client-number-issues-banner-one',
					"{ $count } fiche de client a un numéro à corriger. Tant qu'elle n'est pas corrigée, les sauvegardes de l'installation ne pourront pas être restaurées.",
					{ count },
				)}
			{:else}
				{i18nMsg(
					'contacts-client-number-issues-banner-other',
					"{ $count } fiches de client ont un numéro à corriger. Tant qu'elles ne sont pas corrigées, les sauvegardes de l'installation ne pourront pas être restaurées.",
					{ count },
				)}
			{/if}
		</span>
		<a
			href="/admin/client-number-issues"
			class="font-medium underline"
			data-testid="client-number-issues-banner-link"
		>
			{i18nMsg('contacts-client-number-issues-banner-link', 'Voir les fiches')}
		</a>
	</div>
{/if}
