<script lang="ts">
	/**
	 * La fiche d'un bail (Story 80-1b), à la charte d'interface (Story 80-1d) : le refus général est
	 * un `Notice` (avec *Recharger* après une modification concurrente) ; *Archiver* est un bouton
	 * contour qui archive aussitôt, sans fenêtre (geste réversible par *Réactiver*, charte ME5), et
	 * reste désactivé, avec sa bulle, tant que la fiche porte des modifications non enregistrées :
	 * l'archivage relit la fiche et remonte le formulaire, la saisie serait perdue sans un mot.
	 *
	 * L'en-tête est un `DetailHeader` (Story 80-3) : retour vers la liste, offert aussi pendant le
	 * chargement et après une lecture en échec, et pastille de l'état rendu par le serveur. Une première
	 * lecture en échec se dit par un avis et *Réessayer* ; une relecture en échec garde la fiche affichée.
	 */
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { DetailHeader } from '$lib/components/ui/detail-header';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import LeaseForm, { type LeaseFailure } from '$lib/features/leases/LeaseForm.svelte';
	import { archiveLease, getLease, reactivateLease } from '$lib/features/leases/leases.api';
	import LeaseLink from '$lib/features/leases/LeaseLink.svelte';
	import { leaseStateTone } from '$lib/features/leases/lease-status-tone';
	import {
		leaseUnitText,
		leaseStateLabel,
		leaseUnknownOutcomeText,
		overlapLeaseId,
		refusalPlace
	} from '$lib/features/leases/lease-helpers';
	import type { LeaseResponse } from '$lib/features/leases/leases.types';

	const id = $derived(Number(page.params.id));

	let lease = $state<LeaseResponse | null>(null);
	let loading = $state(true);
	let notFound = $state(false);
	/** La première lecture a échoué : aucune fiche à montrer. */
	let loadError = $state('');
	let banner = $state<LeaseFailure | null>(null);
	let busy = $state(false);
	/** La fiche porte des modifications non enregistrées (rendu par `LeaseForm`). */
	let formDirty = $state(false);
	// Remonte le formulaire après chaque lecture : ses valeurs repartent de la fiche lue.
	let loadCount = $state(0);

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	function apply(l: LeaseResponse) {
		lease = l;
		loadCount += 1;
	}

	async function load() {
		// Un identifiant illisible (« /leases/abc ») n'est pas une fiche : pas d'appel, pas de page blanche.
		if (!Number.isInteger(id)) {
			notFound = true;
			loading = false;
			return;
		}
		loadError = '';
		try {
			apply(await getLease(id));
			notFound = false;
		} catch (err) {
			if (isApiError(err) && err.status === 404) notFound = true;
			else if (lease === null) loadError = errorMessageOf(err);
			else notifyError(errorMessageOf(err));
		} finally {
			loading = false;
		}
	}

	onMount(() => void load());

	async function onFailure(f: LeaseFailure) {
		banner = f;
		if (f.notFound) notFound = true;
		else if (f.reload === 'office') await load();
	}

	function retryLoad() {
		if (loading) return;
		loading = true;
		void load();
	}

	async function reloadNow() {
		banner = null;
		await load();
	}

	function onSaved(saved: LeaseResponse) {
		banner = null;
		apply(saved);
	}

	/** Archiver ou réactiver : aucune fenêtre ; réussite par un toast, refus à l'avis de la fiche. */
	async function toggleArchive(archive: boolean) {
		if (!lease || busy || (archive && formDirty)) return;
		busy = true;
		banner = null;
		try {
			const res = archive
				? await archiveLease(lease.id, lease.version)
				: await reactivateLease(lease.id, lease.version);
			notifySuccess(
				archive
					? i18nMsg('leases-archived-done', 'Bail de { $tenant } — { $object } archivé.', { tenant: res.contact.name, object: leaseUnitText(res) })
					: i18nMsg('leases-reactivated-done', 'Bail de { $tenant } — { $object } réactivé.', { tenant: res.contact.name, object: leaseUnitText(res) })
			);
			apply(res);
		} catch (err) {
			if (isUnknownOutcome(err)) {
				// Le geste a peut-être abouti : la fiche relue le montre.
				await onFailure({ message: leaseUnknownOutcomeText(), reload: 'office' });
				return;
			}
			const message = errorMessageOf(err);
			const place = isApiError(err) ? refusalPlace(err.code, err.details, false) : { kind: 'general' as const };
			await onFailure({
				message,
				reload: place.kind === 'banner' ? place.reload : 'aucun',
				notFound: place.kind === 'notFound',
				overlapLeaseId: isApiError(err) ? overlapLeaseId(err.code, err.details) : null
			});
		} finally {
			busy = false;
		}
	}
</script>

{#snippet reloadAction()}
	<Button variant="outline" size="sm" onclick={reloadNow} data-testid="lease-banner-reload">
		{i18nMsg('leases-banner-reload', 'Recharger')}
	</Button>
{/snippet}

<svelte:head>
	<title>{i18nMsg('leases-detail-title', 'Fiche de bail')} — Kesh</title>
</svelte:head>

{#if notFound}
	<PageHeader title={i18nMsg('leases-notfound-title', 'Fiche introuvable')} />
	<EmptyState data-testid="lease-notfound">
		{i18nMsg('leases-notfound-body', 'Cette fiche de bail n’existe pas ou n’existe plus.')}
		<a href="/leases" class={LINK_CLASS}>{i18nMsg('leases-notfound-back', 'Retour aux baux')}</a>
	</EmptyState>
{:else}
	<!-- Sans fiche lue (chargement, lecture en échec), le retour seul. -->
	<DetailHeader
		backHref="/leases"
		backLabel={i18nMsg('leases-notfound-back', 'Retour aux baux')}
		backTestid="lease-back"
		title={lease ? i18nMsg('leases-detail-title', 'Fiche de bail') : undefined}
		description={lease
			? i18nMsg('leases-detail-description', '{ $tenant } — { $object }', { tenant: lease.contact.name, object: leaseUnitText(lease) })
			: undefined}
	>
		{#snippet status()}
			{#if lease}
				<StatusBadge
					tone={leaseStateTone(lease.state)}
					label={leaseStateLabel(lease.state)}
					data-testid="lease-state"
					data-state={lease.state}
				/>
			{/if}
		{/snippet}
		{#snippet actions()}
			{#if canWrite}
				{#if lease?.active && formDirty}
					<!-- Un <button disabled> ne reçoit pas le survol : le déclencheur de la bulle est un
					     <span> qui l'enveloppe (snippet `child`, patron d'`invoices/[id]`). -->
					<Tooltip.Root>
						<Tooltip.Trigger>
							{#snippet child({ props })}
								<span {...props} data-testid="lease-archive-dirty-wrapper">
									<Button variant="outline" disabled data-testid="lease-archive">
										{i18nMsg('leases-archive', 'Archiver')}
									</Button>
								</span>
							{/snippet}
						</Tooltip.Trigger>
						<Tooltip.Content class="max-w-xs">
							{i18nMsg(
								'leases-archive-dirty-hint',
								'Enregistrez ou annulez vos modifications avant d’archiver.'
							)}
						</Tooltip.Content>
					</Tooltip.Root>
				{:else if lease?.active}
					<Button
						variant="outline"
						onclick={() => toggleArchive(true)}
						disabled={busy}
						data-testid="lease-archive"
					>
						{i18nMsg('leases-archive', 'Archiver')}
					</Button>
				{:else}
					<Button onclick={() => toggleArchive(false)} disabled={busy} data-testid="lease-reactivate">
						{i18nMsg('leases-reactivate', 'Réactiver')}
					</Button>
				{/if}
			{/if}
		{/snippet}
	</DetailHeader>

	{#if loading}
		<p class="text-sm text-text-muted" role="status" data-testid="leases-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if loadError}
		<Notice tone="erreur" data-testid="lease-load-error">
			{loadError}
			{#snippet action()}
				<Button variant="outline" size="sm" onclick={retryLoad} data-testid="lease-load-retry">
					{i18nMsg('leases-list-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	{:else if lease}
		{#if banner}
			<!-- *Recharger* après une modification concurrente seulement ; la fiche n'est relue qu'au clic. -->
			<div class="mb-4">
				<Notice
					tone="erreur"
					data-testid="lease-banner"
					action={banner.reload === 'invite' ? reloadAction : undefined}
				>
					{banner.message}
					{#if banner.overlapLeaseId}
						<LeaseLink
							leaseId={banner.overlapLeaseId}
							label={i18nMsg('leases-overlap-link', 'Ouvrir l’autre bail')}
							data-testid="lease-overlap-link"
						/>
					{/if}
				</Notice>
			</div>
		{/if}

		{#if !lease.active}
			<p class="mb-4 text-sm text-text-muted" data-testid="lease-archived-note">
				{canWrite
					? i18nMsg(
							'leases-archived-note',
							'Cette fiche est archivée : elle ne se modifie pas. Réactivez-la pour la modifier.'
						)
					: i18nMsg('leases-archived-note-readonly', 'Cette fiche est archivée : elle ne se modifie pas.')}
			</p>
		{/if}

		{#key loadCount}
			<LeaseForm
				{lease}
				readonly={!canWrite || !lease.active}
				{onSaved}
				{onFailure}
				onSubmitStart={() => (banner = null)}
				bind:dirty={formDirty}
			/>
		{/key}
	{/if}
{/if}
