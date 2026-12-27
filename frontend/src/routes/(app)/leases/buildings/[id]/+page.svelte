<script lang="ts">
	/**
	 * La fiche d'un immeuble et ses objets (Story 80-4c, AC-4 à AC-9).
	 *
	 * L'écran offre exactement ce que le serveur admet (D9) : un élément archivé ne se modifie pas ;
	 * dans un immeuble archivé, un objet s'archive et se supprime, sans plus. Panneau de l'objet ouvert,
	 * tout autre geste est éteint et une phrase dit pourquoi : il relirait la fiche ou remplacerait le
	 * panneau. La case et la page des objets sont un état local, hors de l'adresse :
	 * `guardUnsavedChanges` retient tout `goto`, même vers la même page.
	 */
	import { tick, untrack } from 'svelte';
	import { ArrowLeft, Pencil, Plus } from '@lucide/svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { Button } from '$lib/components/ui/button';
	import { Amount } from '$lib/components/ui/amount';
	import { Notice } from '$lib/components/ui/notice';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { PagePanel } from '$lib/components/ui/page-panel';
	import { Pagination } from '$lib/components/ui/pagination';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import * as Table from '$lib/components/ui/table';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { parsePositiveSafeInt } from '$lib/shared/navigation/positive-int';
	import { formatAmountOr } from '$lib/shared/utils/amount-format';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import BuildingFormDialog from '$lib/features/buildings/BuildingFormDialog.svelte';
	import DeleteDialog from '$lib/features/buildings/DeleteDialog.svelte';
	import UnitForm from '$lib/features/buildings/UnitForm.svelte';
	import LeaseLink from '$lib/features/leases/LeaseLink.svelte';
	import {
		BUILDING_PAGE_SIZE,
		buildingRefusalPlace,
		pageDe,
		unitUsageLabel,
		unknownOutcomeText
	} from '$lib/features/buildings/building-helpers';
	import {
		archiveBuilding,
		archiveUnit,
		deleteBuilding,
		deleteUnit,
		getBuilding,
		reactivateBuilding,
		reactivateUnit
	} from '$lib/features/buildings/buildings.api';
	import type { BuildingDetail, UnitResponse } from '$lib/features/buildings/buildings.types';

	const LISTE = '/leases/buildings';
	const NOTE_ID = 'buildings-panel-open-note';

	const id = $derived(parsePositiveSafeInt(page.params.id));

	let building = $state.raw<BuildingDetail | null>(null);
	let loading = $state(true);
	let loadError = $state(false);
	let notFound = $state(false);
	/** L'avis de la fiche : un refus hors d'un formulaire, ou une réponse perdue. */
	let notice = $state<string | null>(null);
	let busy = $state(false);

	let editing = $state(false);
	/** Le panneau de l'objet : `null` fermé ; `unit: null`, un objet neuf. */
	let panel = $state.raw<{ unit: UnitResponse | null } | null>(null);
	let panelBusy = $state(false);
	/** La suppression à confirmer : l'immeuble, ou un objet. */
	let deleting = $state.raw<{ unit: UnitResponse | null } | null>(null);
	let deleteError = $state<string | null>(null);
	/** Le bail qui empêche de supprimer un objet : la fenêtre y mène. */
	let deleteLeaseId = $state<number | null>(null);

	let includeArchived = $state(false);
	let offset = $state(0);

	const canWrite = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);
	/** Ajouter, modifier ou réactiver un objet : dans un immeuble actif seulement. */
	const canEditUnits = $derived(canWrite && building?.active === true);
	const panelOpen = $derived(panel !== null);
	const units = $derived(building?.units ?? []);
	const shown = $derived(includeArchived ? units : units.filter((u) => u.active));
	const current = $derived(pageDe(shown, offset));
	const countLabel = $derived(
		shown.length > 1
			? i18nMsg('buildings-units-count-other', '{ $count } objets', { count: shown.length })
			: i18nMsg('buildings-units-count-one', '{ $count } objet', { count: shown.length })
	);

	// --- Lecture ---------------------------------------------------------------------------------
	let loadSeq = 0;

	/**
	 * Lit ou relit la fiche. Un échec garde ce qui est affiché, sous un avis : une saisie en cours ne se
	 * perd pas. `gone` : l'immeuble n'existe plus, la page devient « Immeuble introuvable ».
	 */
	async function read(): Promise<'ok' | 'gone' | 'failed'> {
		const seq = ++loadSeq;
		if (id === null) {
			notFound = true;
			loading = false;
			return 'gone';
		}
		loading = true;
		loadError = false;
		try {
			const lu = await getBuilding(id);
			if (seq !== loadSeq) return 'failed';
			building = lu;
			return 'ok';
		} catch (err) {
			if (seq !== loadSeq) return 'failed';
			if (isApiError(err) && err.status === 404) {
				notFound = true;
				panel = null;
				deleting = null;
				editing = false;
				return 'gone';
			}
			loadError = true;
			return 'failed';
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	// Une autre fiche (l'adresse change) repart de zéro ; la première aussi.
	$effect(() => {
		void id;
		untrack(() => {
			building = null;
			notFound = false;
			notice = null;
			editing = false;
			panel = null;
			deleting = null;
			includeArchived = false;
			offset = 0;
			void read();
		});
	});

	const changedText = () =>
		i18nMsg(
			'buildings-changed',
			'Cet élément a été modifié entre-temps. La fiche a été relue : recommencez.'
		);
	const unitGoneText = () => i18nMsg('buildings-unit-gone', 'Cet objet n’existe plus. La fiche a été relue.');

	/**
	 * Rend le focus que le geste a perdu : le bouton pressé s'est éteint, ou sa ligne a disparu. Pour
	 * l'immeuble, le premier bouton de l'en-tête ; pour un objet, le titre des objets, jamais un bouton de sa
	 * ligne : une Entrée de plus archiverait. La page ne défile pas.
	 */
	async function restoreFocus(surObjet: boolean) {
		await tick();
		const actif = document.activeElement;
		// Encore dans la fenêtre qui se ferme : perdu aussi.
		if (actif !== null && actif !== document.body && !actif.closest('[data-slot="dialog-content"]')) return;
		const cible = surObjet
			? document.getElementById('units-title')
			: document.querySelector<HTMLElement>('#building-actions button:not([disabled])');
		cible?.focus({ preventScroll: true });
	}

	// --- Gestes directs --------------------------------------------------------------------------
	/** Un refus hors d'un formulaire : relire si l'état a changé, puis le dire dans l'avis. */
	async function refuse(err: unknown, onUnit: boolean) {
		const message = errorMessageOf(err);
		if (isUnknownOutcome(err)) {
			if ((await read()) !== 'gone') notice = unknownOutcomeText();
			return;
		}
		const place = isApiError(err) ? buildingRefusalPlace(err.code, err.details).kind : 'general';
		if (place === 'conflict') {
			// Relecture en échec : l'avis de lecture est là, on ne prétend pas avoir relu.
			notice = (await read()) === 'ok' ? changedText() : message;
		} else if (place === 'notFound') {
			notice = (await read()) === 'ok' && onUnit ? unitGoneText() : message;
		} else {
			if (place === 'reread') await read();
			notice = message;
		}
	}

	async function run(action: () => Promise<unknown>, onUnit: boolean) {
		if (busy || panelOpen) return;
		busy = true;
		notice = null;
		try {
			await action();
			await read();
		} catch (err) {
			await refuse(err, onUnit);
		} finally {
			busy = false;
		}
		await restoreFocus(onUnit);
	}

	function openEdit() {
		if (busy || panelOpen) return;
		notice = null;
		editing = true;
	}

	// --- Suppression -----------------------------------------------------------------------------
	function askDelete(unit: UnitResponse | null) {
		if (busy || panelOpen) return;
		deleteError = null;
		deleteLeaseId = null;
		deleting = { unit };
	}

	async function buildingDeleted(name: string) {
		deleting = null;
		notifySuccess(i18nMsg('buildings-deleted', 'Immeuble « { $name } » supprimé.', { name }));
		await goto(LISTE);
	}

	function unitDeleted(label: string) {
		deleting = null;
		notifySuccess(i18nMsg('buildings-unit-deleted', 'Objet « { $label } » supprimé.', { label }));
	}

	async function confirmDelete() {
		if (busy || !deleting || !building) return;
		const { unit } = deleting;
		const { id: buildingId, name, version } = building;
		busy = true;
		deleteError = null;
		deleteLeaseId = null;
		notice = null;
		try {
			if (unit) {
				await deleteUnit(unit.id, unit.version);
				unitDeleted(unit.label);
				await read();
			} else {
				await deleteBuilding(buildingId, version);
				await buildingDeleted(name);
			}
		} catch (err) {
			if (isUnknownOutcome(err)) {
				// Réponse perdue : la relecture dit si l'élément existe encore.
				deleting = null;
				const etat = await read();
				if (etat === 'gone' && !unit) await buildingDeleted(name);
				else if (etat === 'ok' && unit && !building?.units.some((u) => u.id === unit.id)) unitDeleted(unit.label);
				else if (etat !== 'gone') notice = unknownOutcomeText();
				return;
			}
			const place = isApiError(err) ? buildingRefusalPlace(err.code, err.details).kind : 'general';
			if (place === 'dialog' || place === 'general') {
				deleteError = errorMessageOf(err);
				const bail = isApiError(err) && err.code === 'BUILDING_UNIT_IN_USE' ? err.details?.leaseId : null;
				deleteLeaseId = typeof bail === 'number' ? bail : null;
				if (place === 'dialog') await read();
				return;
			}
			// Conflit ou disparition : la version de la fenêtre est périmée.
			deleting = null;
			await refuse(err, unit !== null);
		} finally {
			busy = false;
			// Fenêtre fermée : son bouton d'ouverture a disparu avec la ligne.
			if (!deleting && !notFound) await restoreFocus(unit !== null);
		}
	}

	// --- Panneau de l'objet ----------------------------------------------------------------------
	function openPanel(unit: UnitResponse | null) {
		// `aria-disabled` n'arrête pas un clic : le panneau ouvert ne se remplace pas.
		if (panelOpen || busy) return;
		notice = null;
		panel = { unit };
	}

	async function unitSaved(saved: UnitResponse) {
		await read();
		// La ligne enregistrée peut être sur une autre page : on y va.
		const rang = shown.findIndex((u) => u.id === saved.id);
		if (rang >= 0) offset = Math.floor(rang / BUILDING_PAGE_SIZE) * BUILDING_PAGE_SIZE;
		panel = null;
		// Le bouton qui a ouvert le panneau a pu changer de page.
		await restoreFocus(true);
	}

	async function unitGone() {
		// Relecture en échec : l'avis de lecture est là, et la saisie reste.
		const ouvert = panel;
		// Quitté ou remplacé pendant la lecture : on n'y touche plus.
		if ((await read()) !== 'ok' || panel !== ouvert) return;
		panel = null;
		notice = unitGoneText();
		await restoreFocus(true);
	}

	/** *Recharger* du panneau : l'objet relu, ou le panneau fermé s'il ne se modifie plus. */
	async function reloadUnit(): Promise<UnitResponse | null> {
		const ouvert = panel;
		const cible = ouvert?.unit;
		if (!cible || (await read()) !== 'ok') return null;
		// Quitté ou remplacé pendant la lecture : on n'y touche plus.
		if (panel !== ouvert) return null;
		const frais = building?.units.find((u) => u.id === cible.id);
		if (frais?.active && building?.active) {
			// Le titre du panneau suit l'objet relu.
			panel = { unit: frais };
			return frais;
		}
		panel = null;
		notice = frais ? changedText() : unitGoneText();
		await restoreFocus(true);
		return null;
	}

	async function reloadBuilding() {
		if ((await read()) !== 'ok') return null;
		if (building?.active) return building;
		editing = false;
		notice = changedText();
		await restoreFocus(false);
		return null;
	}

	/** Les raisons d'un geste éteint et, pour un geste de ligne, l'objet qu'il vise. */
	const describedBy = (unitId?: number) =>
		[unitId === undefined ? null : `unit-label-${unitId}`, panelOpen ? NOTE_ID : null].filter(Boolean).join(' ') ||
		undefined;
	const mesure = (v: string | null) => formatAmountOr(v, v ?? '') || '—';
</script>

<svelte:head>
	<title>{building?.name ?? i18nMsg('buildings-page-title', 'Immeubles')} — Kesh</title>
</svelte:head>

{#snippet loadNotice()}
	<div class="mb-4">
		<Notice tone="erreur" data-testid="building-load-error">
			{i18nMsg('buildings-detail-load-error', 'L’immeuble n’a pas pu être chargé.')}
			{#snippet action()}
				<Button variant="outline" size="sm" onclick={() => void read()} data-testid="building-retry">
					{i18nMsg('buildings-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	</div>
{/snippet}

{#if notFound}
	<PageHeader title={i18nMsg('buildings-notfound', 'Immeuble introuvable')} />
	<EmptyState data-testid="building-notfound">
		<a href={LISTE} class={LINK_CLASS}>{i18nMsg('buildings-back', 'Retour aux immeubles')}</a>
	</EmptyState>
{:else}
	<p class="mb-2 text-sm">
		<a href={LISTE} class="{LINK_CLASS} inline-flex items-center gap-1" data-testid="building-back">
			<ArrowLeft class="h-4 w-4" aria-hidden="true" />
			{i18nMsg('buildings-back', 'Retour aux immeubles')}
		</a>
	</p>
	{#if !building}
		{#if loading}
			<p class="text-sm text-text-muted" role="status" data-testid="building-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
		{:else if loadError}
			{@render loadNotice()}
		{/if}
	{:else}
		{@const b = building}
		<PageHeader title={b.name} description={b.address ?? undefined} data-testid="building-title">
			{#snippet actions()}
				{#if canWrite}
					<div id="building-actions" class="flex flex-wrap justify-end gap-2">
						{#if b.active}
							<Button
								variant="outline"
								disabled={busy || panelOpen}
								aria-describedby={describedBy()}
								onclick={openEdit}
								data-testid="building-edit"
							>
								{i18nMsg('common-edit', 'Modifier')}
							</Button>
							<Button
								variant="outline"
								disabled={busy || panelOpen}
								aria-describedby={describedBy()}
								onclick={() => void run(() => archiveBuilding(b.id, b.version), false)}
								data-testid="building-archive"
							>
								{i18nMsg('buildings-archive', 'Archiver')}
							</Button>
						{:else}
							<Button
								disabled={busy || panelOpen}
								aria-describedby={describedBy()}
								onclick={() => void run(() => reactivateBuilding(b.id, b.version), false)}
								data-testid="building-reactivate"
							>
								{i18nMsg('buildings-reactivate', 'Réactiver')}
							</Button>
						{/if}
						{#if b.units.length > 0 && !panelOpen}
							<!-- Un <button disabled> ne reçoit ni survol ni focus : le déclencheur de la bulle est
							     un <span> qui l'enveloppe (patron d'`invoices/[id]`). -->
							<Tooltip.Root>
								<Tooltip.Trigger>
									{#snippet child({ props })}
										<span {...props} data-testid="building-delete-disabled-wrapper">
											<Button variant="outline" disabled data-testid="building-delete">
												{i18nMsg('buildings-delete', 'Supprimer')}
											</Button>
										</span>
									{/snippet}
								</Tooltip.Trigger>
								<Tooltip.Content class="max-w-xs" collisionPadding={8}>
									{i18nMsg(
										'buildings-delete-blocked',
										'Cet immeuble a des objets, archivés compris : il ne se supprime pas.'
									)}
								</Tooltip.Content>
							</Tooltip.Root>
						{:else}
							<Button
								variant="outline"
								disabled={busy || panelOpen}
								aria-describedby={describedBy()}
								onclick={() => askDelete(null)}
								data-testid="building-delete"
							>
								{i18nMsg('buildings-delete', 'Supprimer')}
							</Button>
						{/if}
					</div>
				{/if}
			{/snippet}
		</PageHeader>

		{#if loadError}{@render loadNotice()}{/if}
		{#if notice}
			<div class="mb-4"><Notice tone="erreur" data-testid="building-notice">{notice}</Notice></div>
		{/if}
		{#if !b.active}
			<p class="mb-4 text-sm text-text-muted" data-testid="building-archived-note">
				{i18nMsg('buildings-archived-note', 'Cet immeuble est archivé.')}
				{#if canWrite}
					<span data-testid="building-archived-note-hint">
						{i18nMsg('buildings-archived-note-hint', 'Réactivez-le pour ajouter, modifier ou réactiver un objet.')}
					</span>
				{/if}
			</p>
		{/if}

		{#if panel}
			<p id={NOTE_ID} class="mb-4 text-sm text-text-muted" data-testid="buildings-panel-open-note">
				{i18nMsg(
					'buildings-panel-open-note',
					'Enregistrez ou annulez le formulaire pour retrouver les autres boutons de la fiche.'
				)}
			</p>
			<PagePanel
				title={panel.unit
					? i18nMsg('buildings-unit-edit', 'Modifier l’objet { $label }', { label: panel.unit.label })
					: i18nMsg('buildings-unit-new', 'Nouvel objet')}
				testid="unit-form-panel"
				onclose={() => {
					if (!panelBusy) panel = null;
				}}
			>
				<UnitForm
					buildingId={b.id}
					unit={panel.unit}
					onclose={() => (panel = null)}
					onsaved={unitSaved}
					onreread={() => void read()}
					ongone={() => void unitGone()}
					onreload={reloadUnit}
					bind:busy={panelBusy}
				/>
			</PagePanel>
		{/if}

		<section aria-labelledby="units-title">
			<div class="mb-4 flex items-center justify-between gap-4">
				<div class="min-w-0">
					<h2 id="units-title" tabindex="-1" class="text-xl font-semibold text-text outline-none">
						{i18nMsg('buildings-units-title', 'Objets')}
					</h2>
					<p class="text-sm text-text-muted">
						{i18nMsg(
							'buildings-units-help',
							'Un objet est ce que vous louez, prêtez ou occupez : appartement, garage, cave, local.'
						)}
						{#if canEditUnits}
							<span data-testid="units-help-hint">
								{i18nMsg('buildings-units-help-hint', 'Inscrivez aussi les locaux vides ou prêtés.')}
							</span>
						{/if}
					</p>
				</div>
				{#if canEditUnits}
					<Button
						class="shrink-0 aria-disabled:opacity-50"
						aria-disabled={panelOpen ? 'true' : undefined}
						aria-describedby={describedBy()}
						onclick={() => openPanel(null)}
						data-testid="unit-new"
					>
						<Plus class="h-4 w-4" aria-hidden="true" />
						{i18nMsg('buildings-unit-new', 'Nouvel objet')}
					</Button>
				{/if}
			</div>

			{#if units.length === 0}
				<EmptyState data-testid="units-empty">
					{i18nMsg('buildings-units-empty', 'Aucun objet.')}
					{#if canEditUnits}
						<span data-testid="units-empty-hint">
							{i18nMsg('buildings-units-empty-hint', 'Ajoutez ce que vous louez, prêtez ou occupez.')}
						</span>
					{/if}
				</EmptyState>
			{:else}
				<div class="mb-4 flex items-center gap-2">
					<input
						id="units-include-archived"
						type="checkbox"
						bind:checked={includeArchived}
						onchange={() => (offset = 0)}
						data-testid="units-include-archived"
					/>
					<label for="units-include-archived" class="text-sm">
						{i18nMsg('buildings-units-include-archived', 'Afficher les objets archivés')}
					</label>
				</div>
				{#if shown.length === 0}
					<EmptyState data-testid="units-empty-archived">
						{i18nMsg('buildings-units-empty-archived', 'Tous les objets sont archivés. Cochez la case pour les voir.')}
					</EmptyState>
				{:else}
					<div
						aria-busy={loading ? 'true' : undefined}
						class={loading ? 'opacity-60 transition-opacity' : 'transition-opacity'}
					>
						<Table.Root data-testid="units-table">
							<Table.Header>
								<Table.Row>
									<Table.Head>{i18nMsg('buildings-unit-label', 'Libellé')}</Table.Head>
									<Table.Head>{i18nMsg('buildings-unit-usage', 'Usage')}</Table.Head>
									<Table.Head>{i18nMsg('buildings-unit-description', 'Ce que l’objet comprend')}</Table.Head>
									<Table.Head class="text-right">{i18nMsg('buildings-unit-area', 'Surface (m²)')}</Table.Head>
									<Table.Head class="text-right">{i18nMsg('buildings-unit-volume', 'Volume (m³)')}</Table.Head>
									<Table.Head class="text-right">
										<span class="sr-only">{i18nMsg('common-actions', 'Actions')}</span>
									</Table.Head>
								</Table.Row>
							</Table.Header>
							<Table.Body>
								{#each current.items as u (u.id)}
									<Table.Row data-testid="unit-row-{u.id}" class={u.active ? undefined : 'text-text-muted'}>
										<Table.Cell class="min-w-32 whitespace-normal [overflow-wrap:anywhere]">
											<span id="unit-label-{u.id}">{u.label}</span>
											{#if !u.active}
												<StatusBadge tone="neutral" label={i18nMsg('buildings-archived', 'Archivé')} />
											{/if}
										</Table.Cell>
										<Table.Cell class="whitespace-normal">{unitUsageLabel(u.usage)}</Table.Cell>
										<Table.Cell class="min-w-32 whitespace-normal [overflow-wrap:anywhere]">{u.description ?? '—'}</Table.Cell>
										<Table.Cell class="text-right" data-testid="unit-area-{u.id}">
											<Amount value={mesure(u.floorArea)} />
										</Table.Cell>
										<Table.Cell class="text-right" data-testid="unit-volume-{u.id}">
											<Amount value={mesure(u.volume)} />
										</Table.Cell>
										<Table.Cell class="text-right">
											<!-- Deux groupes, l'un sous l'autre : les gestes sur les baux, puis ceux sur l'objet. Les liens
											     quittent la page : ils restent actifs, panneau ouvert (la garde des modifications retient
											     le départ). `-mr-2` aligne le texte du dernier bouton sur celui des liens. -->
											<div class="flex flex-col items-end gap-1">
												<div class="flex items-center gap-3">
													<a
														href="/leases?unitId={u.id}&includeArchived=true"
														class={LINK_CLASS}
														aria-describedby="unit-label-{u.id}"
														data-testid="unit-leases-{u.id}"
													>
														{i18nMsg('buildings-unit-leases', 'Voir les baux')}
													</a>
													{#if u.active && canEditUnits}
														<a
															href="/leases/new?unitId={u.id}"
															class={LINK_CLASS}
															aria-describedby="unit-label-{u.id}"
															data-testid="unit-new-lease-{u.id}"
														>
															{i18nMsg('buildings-unit-new-lease', 'Nouveau bail')}
														</a>
													{/if}
												</div>
												{#if canWrite}
													<div class="-mr-2 flex items-center gap-1">
														{#if u.active && canEditUnits}
															{@const nom = i18nMsg('buildings-unit-edit', 'Modifier l’objet { $label }', { label: u.label })}
															<Tooltip.Root delayDuration={500} disableHoverableContent>
																<Tooltip.Trigger>
																	{#snippet child({ props })}
																		<Button
																			{...props}
																			variant="ghost"
																			size="icon-sm"
																			class="aria-disabled:opacity-50"
																			aria-label={nom}
																			aria-disabled={panelOpen ? 'true' : undefined}
																			aria-describedby={panelOpen ? NOTE_ID : undefined}
																			onclick={() => openPanel(u)}
																			data-testid="unit-edit-{u.id}"
																		>
																			<Pencil class="h-4 w-4" aria-hidden="true" />
																		</Button>
																	{/snippet}
																</Tooltip.Trigger>
																<Tooltip.Content collisionPadding={8}>{nom}</Tooltip.Content>
															</Tooltip.Root>
														{/if}
														{#if u.active}
															<Button
																variant="ghost"
																size="sm"
																disabled={busy || panelOpen}
																aria-describedby={describedBy(u.id)}
																onclick={() => void run(() => archiveUnit(u.id, u.version), true)}
																data-testid="unit-archive-{u.id}"
															>
																{i18nMsg('buildings-archive', 'Archiver')}
															</Button>
														{:else if canEditUnits}
															<Button
																variant="ghost"
																size="sm"
																disabled={busy || panelOpen}
																aria-describedby={describedBy(u.id)}
																onclick={() => void run(() => reactivateUnit(u.id, u.version), true)}
																data-testid="unit-reactivate-{u.id}"
															>
																{i18nMsg('buildings-reactivate', 'Réactiver')}
															</Button>
														{/if}
														<Button
															variant="ghost"
															size="sm"
															disabled={busy || panelOpen}
															aria-describedby={describedBy(u.id)}
															onclick={() => askDelete(u)}
															data-testid="unit-delete-{u.id}"
														>
															{i18nMsg('buildings-delete', 'Supprimer')}
														</Button>
													</div>
												{/if}
											</div>
										</Table.Cell>
									</Table.Row>
								{/each}
							</Table.Body>
						</Table.Root>
						<Pagination
							total={shown.length}
							offset={current.offset}
							limit={BUILDING_PAGE_SIZE}
							count={countLabel}
							onoffset={(o) => (offset = o)}
							data-testid="units-pagination"
						/>
					</div>
				{/if}
			{/if}
		</section>

		{#if editing}
			<BuildingFormDialog
				building={b}
				onclose={() => (editing = false)}
				onsaved={async () => {
					editing = false;
					await read();
				}}
				onreread={() => void read()}
				ongone={() => void read()}
				onreload={reloadBuilding}
			/>
		{/if}
		{#if deleting}
			{@const cible = deleting.unit}
			<DeleteDialog
				title={cible
					? i18nMsg('buildings-unit-delete-title', 'Supprimer l’objet « { $label } » ?', { label: cible.label })
					: i18nMsg('buildings-delete-title', 'Supprimer l’immeuble « { $name } » ?', { name: b.name })}
				error={deleteError}
				{busy}
				testid={cible ? 'unit-delete' : 'building-delete'}
				onconfirm={() => void confirmDelete()}
				onclose={() => (deleting = null)}
			>
				{#snippet detail()}
					{#if deleteLeaseId !== null}
						<LeaseLink
							leaseId={deleteLeaseId}
							label={i18nMsg('buildings-unit-open-lease', 'Ouvrir le bail')}
							data-testid="unit-delete-lease-link"
						/>
					{/if}
				{/snippet}
			</DeleteDialog>
		{/if}
	{/if}
{/if}
