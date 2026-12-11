<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { Button } from '$lib/components/ui/button';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { getContact } from '$lib/features/contacts/contacts.api';
	import type { ContactResponse } from '$lib/features/contacts/contacts.types';
	import LeaseForm, { type LeaseFailure } from '$lib/features/leases/LeaseForm.svelte';
	import LeaseBanner from '$lib/features/leases/LeaseBanner.svelte';
	import LeaseArchiveDialog from '$lib/features/leases/LeaseArchiveDialog.svelte';
	import { getLease, reactivateLease } from '$lib/features/leases/leases.api';
	import { refusalPlace } from '$lib/features/leases/lease-helpers';
	import type { LeaseResponse } from '$lib/features/leases/leases.types';

	const id = $derived(Number(page.params.id));

	let lease = $state<LeaseResponse | null>(null);
	let tenant = $state<ContactResponse | null>(null);
	let loading = $state(true);
	let notFound = $state(false);
	let banner = $state<LeaseFailure | null>(null);
	let archiveOpen = $state(false);
	let busy = $state(false);
	// Remonte le formulaire après chaque lecture : ses valeurs repartent de la fiche lue.
	let loadCount = $state(0);

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	/** Le locataire, lu par `getContact` (archivé compris) : le sélecteur attend un contact entier. */
	async function readTenant(l: LeaseResponse) {
		try {
			tenant = await getContact(l.contact.id);
		} catch {
			// Repli : le nom de la fiche suffit au sélecteur.
			tenant = { id: l.contact.id, name: l.contact.name } as ContactResponse;
		}
	}

	async function apply(l: LeaseResponse) {
		await readTenant(l);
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
		try {
			await apply(await getLease(id));
			notFound = false;
		} catch (err) {
			if (isApiError(err) && err.status === 404) notFound = true;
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

	async function reloadNow() {
		banner = null;
		await load();
	}

	async function onSaved(saved: LeaseResponse) {
		banner = null;
		await apply(saved);
	}

	async function onArchived(archived: LeaseResponse) {
		banner = null;
		notifySuccess(i18nMsg('leases-archived-done', 'Fiche de bail archivée.'));
		await apply(archived);
	}

	/** Réactiver : aucun dialogue ; l'erreur va au bandeau de la fiche. */
	async function reactivate() {
		if (!lease || busy) return;
		busy = true;
		banner = null;
		try {
			const res = await reactivateLease(lease.id, lease.version);
			notifySuccess(i18nMsg('leases-reactivated-done', 'Fiche de bail réactivée.'));
			await apply(res);
		} catch (err) {
			const message = errorMessageOf(err);
			const place = isApiError(err) ? refusalPlace(err.code, err.details) : { kind: 'general' as const };
			await onFailure({
				message,
				reload: place.kind === 'banner' ? place.reload : 'aucun',
				notFound: place.kind === 'notFound'
			});
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('leases-detail-title', 'Fiche de bail')} — Kesh</title>
</svelte:head>

{#if loading}
	<p class="text-sm text-text-muted" data-testid="leases-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if notFound}
	<PageHeader title={i18nMsg('leases-notfound-title', 'Fiche introuvable')} />
	<EmptyState data-testid="lease-notfound">
		{i18nMsg('leases-notfound-body', 'Cette fiche de bail n’existe pas ou n’existe plus.')}
		<a href="/leases" class={LINK_CLASS}>{i18nMsg('leases-notfound-back', 'Retour aux baux')}</a>
	</EmptyState>
{:else if lease}
	<PageHeader
		title={i18nMsg('leases-detail-title', 'Fiche de bail')}
		description={i18nMsg('leases-detail-description', '{ $tenant } — { $object }', {
			tenant: lease.contact.name,
			object: lease.objectLabel
		})}
	>
		{#snippet actions()}
			{#if canWrite}
				{#if lease?.active}
					<Button onclick={() => (archiveOpen = true)} data-testid="lease-archive">
						{i18nMsg('leases-archive', 'Archiver')}
					</Button>
				{:else}
					<Button onclick={reactivate} disabled={busy} data-testid="lease-reactivate">
						{i18nMsg('leases-reactivate', 'Réactiver')}
					</Button>
				{/if}
			{/if}
		{/snippet}
	</PageHeader>

	{#if banner}
		<LeaseBanner
			message={banner.message}
			showReload={banner.reload === 'invite'}
			onReload={reloadNow}
		/>
	{/if}

	{#if !lease.active}
		<p class="mb-4 text-sm text-text-muted" data-testid="lease-archived-note">
			{i18nMsg(
				'leases-archived-note',
				'Cette fiche est archivée : elle ne se modifie pas. Réactivez-la pour la modifier.'
			)}
		</p>
	{/if}

	{#key loadCount}
		<LeaseForm
			{lease}
			{tenant}
			readonly={!canWrite || !lease.active}
			{onSaved}
			{onFailure}
			onSubmitStart={() => (banner = null)}
		/>
	{/key}

	{#if canWrite && lease.active}
		<LeaseArchiveDialog bind:open={archiveOpen} {lease} {onArchived} {onFailure} />
	{/if}
{/if}
