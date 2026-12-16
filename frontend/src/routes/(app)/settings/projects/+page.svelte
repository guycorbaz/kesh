<!--
  Story 19-1 (Epic 19) — Gestion des projets analytiques `/settings/projects` (Comptable+).
  Arbre à 2 niveaux (projet → sous-projets). Création, édition, archivage/désarchivage,
  filtre « afficher archivés ». Calque l'UI CRUD vat-rates. Pas d'API secure-context-only.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { DATE_MIN, DATE_MAX } from '$lib/shared/utils/date-filtre';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import { Plus } from '@lucide/svelte';
	import { toast } from 'svelte-sonner';
	import CompanyConflictNotice from '$lib/features/settings/CompanyConflictNotice.svelte';
	import {
		companyEditConflict,
		conflictNotice,
		type CompanyConflictNoticeState,
	} from '$lib/features/settings/company-conflict';
	import {
		PROJECT_CONFLICT_FIELDS,
		projectConflictDisplay,
		projectConflictValues,
		projectEditSourceOf,
		type ProjectConflictField,
		type ProjectEditSource,
	} from '$lib/features/projects/project-conflict';
	import {
		listProjects,
		getProject,
		createProject,
		updateProject,
		archiveProject,
		unarchiveProject,
		type ProjectResponse,
	} from '$lib/features/projects/projects.api';

	let projects = $state<ProjectResponse[]>([]);
	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let includeArchived = $state(false);

	type Mode = { kind: 'none' } | { kind: 'create' } | { kind: 'edit'; project: ProjectResponse };
	let mode = $state<Mode>({ kind: 'none' });
	let submitting = $state(false);
	let formError = $state<string | null>(null);
	/** Story 106-5 (#1369) — copie canonique des valeurs enregistrées à l'ouverture (ou à la dernière relecture). */
	let formBase = $state<Record<ProjectConflictField, string> | null>(null);
	/** L'avis du conflit de version : `notice` null = rien à nommer (le compte a été relu) ; `reloadFailed` = relecture impossible. */
	let editConflict = $state<{ notice: CompanyConflictNoticeState | null; reloadFailed: boolean } | null>(
		null,
	);

	// Champs de formulaire.
	let fParentId = $state<number | null>(null);
	let fCode = $state('');
	let fName = $state('');
	let fDescription = $state('');
	let fStartDate = $state('');
	let fEndDate = $state('');

	/** Projets racines (parentId null), pour l'affichage arborescent et le sélecteur de parent. */
	const roots = $derived(projects.filter((p) => p.parentId === null));
	/** Sous-projets d'une racine donnée. */
	function childrenOf(rootId: number): ProjectResponse[] {
		return projects.filter((p) => p.parentId === rootId);
	}

	/**
	 * Relit la liste. `silent` : sans « Chargement… » et sans écrire `loadError` — la relecture d'un
	 * conflit de version laisse l'écran en place, et une liste qui ne se relit pas garde l'ancienne.
	 */
	async function load(silent = false) {
		if (!silent) {
			loading = true;
			loadError = null;
		}
		try {
			projects = await listProjects(includeArchived);
		} catch (err) {
			if (!silent) {
				loadError = isApiError(err)
					? err.message
					: i18nMsg('projects-load-error', 'Impossible de charger les comptes analytiques.');
			}
		} finally {
			if (!silent) loading = false;
		}
	}

	onMount(load);

	function resetForm() {
		fParentId = null;
		fCode = '';
		fName = '';
		fDescription = '';
		fStartDate = '';
		fEndDate = '';
		formError = null;
		formBase = null;
		editConflict = null;
	}

	function openCreate() {
		resetForm();
		mode = { kind: 'create' };
	}

	function openEdit(p: ProjectResponse) {
		fParentId = p.parentId;
		fCode = p.code;
		fName = p.name;
		fDescription = p.description ?? '';
		fStartDate = p.startDate ?? '';
		fEndDate = p.endDate ?? '';
		formError = null;
		editConflict = null;
		formBase = projectConflictValues(projectEditSourceOf(p));
		mode = { kind: 'edit', project: p };
	}

	function cancel() {
		mode = { kind: 'none' };
		resetForm();
	}

	/** Ce que le formulaire porte, du point de vue de la règle du conflit. */
	function formSource(): ProjectEditSource {
		return {
			code: fCode,
			name: fName,
			description: fDescription,
			parentId: fParentId,
			startDate: fStartDate,
			endDate: fEndDate,
		};
	}

	/** Un champ du formulaire reprend la valeur relue (champ non touché, changé ailleurs). */
	function adoptStoredField(field: ProjectConflictField, src: ProjectEditSource) {
		switch (field) {
			case 'code':
				fCode = src.code;
				break;
			case 'name':
				fName = src.name;
				break;
			case 'description':
				fDescription = src.description ?? '';
				break;
			case 'parentId':
				fParentId = src.parentId;
				break;
			case 'startDate':
				fStartDate = src.startDate ?? '';
				break;
			case 'endDate':
				fEndDate = src.endDate ?? '';
				break;
			default: {
				const unhandled: never = field;
				return unhandled;
			}
		}
	}

	/**
	 * Story 106-5 (#1369) — après un `409 OPTIMISTIC_LOCK_CONFLICT` à la modification : relit le
	 * compte par son identifiant (indépendant du filtre « archivés »), relit la liste sans la
	 * remplacer par « Chargement… », puis juge champ par champ (`companyEditConflict`) et **ne
	 * renvoie rien** : le clic suivant part avec la version relue, une fois les valeurs montrées.
	 * Le jugement et l'adoption suivent le dernier `await`, sans `await` entre eux : la frappe faite
	 * pendant la relecture est jugée comme saisie.
	 */
	async function resolveEditConflict(id: number) {
		let fresh: ProjectResponse | null = null;
		try {
			fresh = await getProject(id);
		} catch {
			fresh = null;
		}
		if (fresh) await load(true);
		if (!fresh || formBase === null) {
			editConflict = { notice: null, reloadFailed: true };
			return;
		}
		const storedSource = projectEditSourceOf(fresh);
		const stored = projectConflictValues(storedSource);
		const conflict = companyEditConflict(
			formBase,
			stored,
			projectConflictValues(formSource()),
			PROJECT_CONFLICT_FIELDS,
		);
		if (conflict.kind === 'already-saved') {
			mode = { kind: 'none' };
			resetForm();
			toast.success(
				i18nMsg('projects-conflict-already-saved', 'Ces valeurs étaient déjà enregistrées.'),
			);
			return;
		}
		// La copie et la version prennent les valeurs relues ensemble : un second 409 se juge
		// contre elles, et les champs repris ne passent pas pour « touchés ».
		formBase = stored;
		mode = { kind: 'edit', project: fresh };
		for (const field of conflict.merged) adoptStoredField(field as ProjectConflictField, storedSource);
		editConflict = {
			notice: conflictNotice(
				conflict,
				projectConflictDisplay(storedSource, projects, {
					none: i18nMsg('projects-parent-none', '— Aucun (compte analytique racine)'),
					missing: i18nMsg('projects-conflict-parent-missing', '(compte introuvable)'),
				}),
			),
			reloadFailed: false,
		};
	}

	async function submit() {
		if (submitting) return;
		formError = null;
		editConflict = null;
		if (!fCode.trim()) {
			formError = i18nMsg('projects-err-code', 'Le code du compte analytique est requis.');
			return;
		}
		if (!fName.trim()) {
			formError = i18nMsg('projects-err-name', 'Le nom du compte analytique est requis.');
			return;
		}
		submitting = true;
		const editId = mode.kind === 'edit' ? mode.project.id : null;
		try {
			const base = {
				parentId: fParentId,
				code: fCode.trim(),
				name: fName.trim(),
				description: fDescription.trim() || null,
				startDate: fStartDate || null,
				endDate: fEndDate || null,
			};
			if (mode.kind === 'edit') {
				await updateProject(mode.project.id, { ...base, version: mode.project.version });
				toast.success(i18nMsg('projects-updated', 'Compte analytique mis à jour.'));
			} else {
				await createProject(base);
				toast.success(i18nMsg('projects-created', 'Compte analytique créé.'));
			}
			mode = { kind: 'none' };
			await load();
		} catch (err) {
			// Le déclencheur est le code, jamais le statut : les autres refus (doublon de code, dates,
			// hiérarchie, panne) gardent leur message, sans relecture.
			if (editId !== null && isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				await resolveEditConflict(editId);
			} else {
				formError = isApiError(err)
					? err.message
					: i18nMsg('projects-save-error', 'Enregistrement impossible.');
			}
		} finally {
			submitting = false;
		}
	}

	async function toggleArchive(p: ProjectResponse) {
		// Un archivage est un enregistrement suivi d'un rechargement : tous les boutons restent
		// inactifs (`submitting`) jusqu'à la fin, pour qu'aucun geste n'en croise un autre.
		if (submitting) return;
		submitting = true;
		try {
			if (p.archived) {
				await unarchiveProject(p.id, p.version);
				toast.success(i18nMsg('projects-unarchived', 'Compte analytique désarchivé.'));
			} else {
				await archiveProject(p.id, p.version);
				toast.success(i18nMsg('projects-archived', 'Compte analytique archivé.'));
			}
			await load();
		} catch (err) {
			toast.error(
				isApiError(err) ? err.message : i18nMsg('projects-archive-error', 'Opération impossible.'),
			);
			// Recharge pour rafraîchir les versions (ex. conflit optimiste 409 concurrent) :
			// évite qu'un retour d'erreur laisse une version périmée et fasse échouer le retry.
			await load();
		} finally {
			submitting = false;
		}
	}

	async function onToggleArchivedFilter() {
		includeArchived = !includeArchived;
		await load();
	}
</script>

{#snippet conflictLine(field: ProjectConflictField)}
	<CompanyConflictNotice notice={editConflict?.notice ?? null} testid="project-conflict" {field} />
{/snippet}

<svelte:head>
	<title>{i18nMsg('projects-title', 'Comptes analytiques')} — Kesh</title>
</svelte:head>

<PageHeader
	title={i18nMsg('projects-title', 'Comptes analytiques')}
	description={i18nMsg(
		'projects-subtitle',
		'Regroupez vos dépenses et revenus par compte analytique (un immeuble, un véhicule, une rénovation, une activité) pour les analyser isolément.',
	)}
>
	{#snippet actions()}
		<Button data-testid="project-new" disabled={submitting} onclick={openCreate}>
			<Plus class="h-4 w-4" aria-hidden="true" />
			{i18nMsg('projects-new', 'Nouveau compte analytique')}
		</Button>
	{/snippet}
</PageHeader>

<label class="mb-4 flex items-center gap-2 text-sm">
	<input
		type="checkbox"
		data-testid="project-filter-archived"
		checked={includeArchived}
		disabled={submitting}
		onchange={onToggleArchivedFilter}
	/>
	{i18nMsg('projects-show-archived', 'Afficher les comptes analytiques archivés')}
</label>

{#if mode.kind !== 'none'}
	<form
		class="mb-6 space-y-3 rounded border border-border p-4"
		data-testid="project-form"
		onsubmit={(e) => {
			e.preventDefault();
			submit();
		}}
	>
		<h2 class="font-medium">
			{mode.kind === 'edit'
				? i18nMsg('projects-form-edit', 'Modifier le compte analytique')
				: i18nMsg('projects-form-create', 'Nouveau compte analytique')}
		</h2>
		<div class="grid grid-cols-2 gap-3">
			<div>
				<label class="block text-sm">
					{i18nMsg('projects-field-code', 'Code')}
					<Input data-testid="project-code" bind:value={fCode} />
				</label>
				{@render conflictLine('code')}
			</div>
			<div>
				<label class="block text-sm">
					{i18nMsg('projects-field-name', 'Nom')}
					<Input data-testid="project-name" bind:value={fName} />
				</label>
				{@render conflictLine('name')}
			</div>
			<div class="col-span-2">
				<label class="block text-sm">
					{i18nMsg('projects-field-description', 'Description (optionnel)')}
					<Input data-testid="project-description" bind:value={fDescription} />
				</label>
				{@render conflictLine('description')}
			</div>
			<div>
				<label class="block text-sm">
					{i18nMsg('projects-field-parent', 'Compte analytique parent (optionnel)')}
					<select
						class="mt-1 w-full rounded border px-2 py-1"
						data-testid="project-parent"
						bind:value={fParentId}
					>
						<option value={null}>{i18nMsg('projects-parent-none', '— Aucun (compte analytique racine)')}</option>
						{#each roots as r (r.id)}
							<!-- Une racine archivée ne peut pas être parent (le backend rejette) → exclue. -->
							{#if !r.archived && !(mode.kind === 'edit' && mode.project.id === r.id)}
								<option value={r.id}>{r.code} — {r.name}</option>
							{/if}
						{/each}
					</select>
				</label>
				{@render conflictLine('parentId')}
			</div>
			<div class="grid grid-cols-2 gap-2">
				<div>
					<label class="block text-sm">
						{i18nMsg('projects-field-start', 'Début')}
						<input
							type="date"
							data-testid="project-start-date"
							min={DATE_MIN}
							max={DATE_MAX}
							class="mt-1 w-full rounded border px-2 py-1"
							bind:value={fStartDate}
						/>
					</label>
					{@render conflictLine('startDate')}
				</div>
				<div>
					<label class="block text-sm">
						{i18nMsg('projects-field-end', 'Fin')}
						<input
							type="date"
							data-testid="project-end-date"
							min={DATE_MIN}
							max={DATE_MAX}
							class="mt-1 w-full rounded border px-2 py-1"
							bind:value={fEndDate}
						/>
					</label>
					{@render conflictLine('endDate')}
				</div>
			</div>
		</div>
		<!-- Story 106-5 (#1369) — l'avis de bloc d'un conflit de version : il parle du compte
		     analytique, jamais de la société (le composant partagé n'est pas employé en mode bloc).
		     La région vive existe dès l'ouverture, vide ; seul son contenu apparaît. -->
		<div role="status" aria-live="polite">
			{#if editConflict && !editConflict.reloadFailed}
				<div class="space-y-1 text-xs text-warning" data-testid="project-conflict-notice">
					{#if editConflict.notice === null}
						<p>{i18nMsg('projects-conflict-reloaded', 'Conflit de version : le compte analytique a été relu, enregistrez de nouveau.')}</p>
					{:else}
						{#if editConflict.notice.changed.length > 0}
							<p>{i18nMsg('projects-conflict-will-replace', 'Conflit de version : le compte analytique a été modifié entre-temps. Enregistrer de nouveau remplacera les valeurs enregistrées indiquées sous les champs.')}</p>
						{/if}
						{#if editConflict.notice.merged.length > 0}
							<p>{i18nMsg('projects-conflict-merged', 'Conflit de version : les champs que vous n’aviez pas modifiés ont repris la valeur enregistrée entre-temps. Vérifiez, puis enregistrez de nouveau.')}</p>
						{/if}
					{/if}
				</div>
			{/if}
		</div>
		{#if editConflict?.reloadFailed}
			<p class="text-sm text-destructive" role="alert" data-testid="project-conflict-reload-failed">
				{i18nMsg('projects-conflict-reload-failed', 'Conflit de version et relecture impossible — réessayez d’enregistrer ; si cela persiste, rechargez la page.')}
			</p>
		{/if}
		{#if formError}
			<p class="text-sm text-destructive" data-testid="project-form-error">{formError}</p>
		{/if}
		<div class="flex gap-2">
			<Button type="submit" data-testid="project-submit" disabled={submitting}>
				{submitting ? '…' : i18nMsg('projects-save', 'Enregistrer')}
			</Button>
			<Button
				type="button"
				variant="outline"
				data-testid="project-cancel"
				disabled={submitting}
				onclick={cancel}
			>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
		</div>
	</form>
{/if}

{#if loading}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<p class="text-sm text-destructive">{loadError}</p>
{:else if projects.length === 0}
	<EmptyState data-testid="projects-empty">
		{i18nMsg('projects-empty', 'Aucun compte analytique. Créez votre premier compte analytique pour commencer.')}
	</EmptyState>
{:else}
	<ul class="space-y-2" data-testid="projects-list">
		{#each roots as root (root.id)}
			<li class="rounded border border-border p-3" data-testid="project-row">
				<div class="flex items-center justify-between gap-3">
					<div class="text-sm">
						<span class="font-medium">{root.code}</span> — {root.name}
						{#if root.archived}
							<span class="ml-2 text-xs text-text-muted"
								>({i18nMsg('projects-archived-tag', 'archivé')})</span
							>
						{/if}
					</div>
					<div class="flex gap-2">
						<Button
							variant="outline"
							size="sm"
							data-testid="project-edit"
							disabled={submitting}
							onclick={() => openEdit(root)}
						>
							{i18nMsg('projects-edit', 'Modifier')}
						</Button>
						<Button
							variant="outline"
							size="sm"
							data-testid="project-archive"
							disabled={submitting}
							onclick={() => toggleArchive(root)}
						>
							{root.archived
								? i18nMsg('projects-unarchive', 'Désarchiver')
								: i18nMsg('projects-archive', 'Archiver')}
						</Button>
					</div>
				</div>
				{#each childrenOf(root.id) as child (child.id)}
					<div
						class="mt-2 flex items-center justify-between gap-3 border-l-2 border-border pl-3 text-sm"
						data-testid="project-child"
					>
						<div>
							<span class="font-medium">{child.code}</span> — {child.name}
							{#if child.archived}
								<span class="ml-2 text-xs text-text-muted"
									>({i18nMsg('projects-archived-tag', 'archivé')})</span
								>
							{/if}
						</div>
						<div class="flex gap-2">
							<Button
								variant="outline"
								size="sm"
								data-testid="project-edit"
								disabled={submitting}
								onclick={() => openEdit(child)}
							>
								{i18nMsg('projects-edit', 'Modifier')}
							</Button>
							<Button
								variant="outline"
								size="sm"
								data-testid="project-archive"
								disabled={submitting}
								onclick={() => toggleArchive(child)}
							>
								{child.archived
									? i18nMsg('projects-unarchive', 'Désarchiver')
									: i18nMsg('projects-archive', 'Archiver')}
							</Button>
						</div>
					</div>
				{/each}
			</li>
		{/each}
	</ul>
{/if}
