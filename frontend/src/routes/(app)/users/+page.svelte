<script lang="ts">
	import { untrack } from 'svelte';
	import * as Table from '$lib/components/ui/table';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Select from '$lib/components/ui/select';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Notice } from '$lib/components/ui/notice';
	import { apiClient, isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isPlausibleEmail } from '$lib/shared/utils/email';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import { toast } from 'svelte-sonner';
	import { UserPlus, Pencil, KeyRound, UserX } from '@lucide/svelte';
	import { ROLE_OPTIONS, userRoleLabel } from '$lib/shared/utils/role-label';
	import type { Role, UserResponse, UserListResponse } from '$lib/shared/types/user';

	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import {
		passwordPolicy,
		isPasswordBlank,
		isPasswordLongEnough,
	} from '$lib/shared/utils/password-policy.svelte';

	const PAGE_SIZE = 50;
	// #2069 — longueur minimale RÉGLÉE sur le serveur (lue dans `GET /health`) ;
	// comptée en points de code Unicode comme le serveur.
	let minPasswordLength = $derived(passwordPolicy.passwordMinLength);
	let passwordTooShortMessage = $derived(
		i18nMsg(
			'users-password-too-short',
			'Le mot de passe doit contenir au moins { $min } caractères.',
			{ min: minPasswordLength },
		),
	);
	let passwordBlankMessage = $derived(
		i18nMsg('users-password-blank', 'Le mot de passe ne peut pas être vide.'),
	);

	/** Message de refus d'un mot de passe saisi (blanc ou trop court), ou '' s'il passe. */
	function passwordProblem(password: string): string {
		if (isPasswordBlank(password)) return passwordBlankMessage;
		if (!isPasswordLongEnough(password, minPasswordLength)) return passwordTooShortMessage;
		return '';
	}

	// --- State ---
	let users = $state<UserResponse[]>([]);
	let total = $state(0);
	let offset = $state(0);
	// 105-2 : vrai dès l'ouverture, pour que l'écran ne dise jamais « Aucun utilisateur trouvé » avant la première lecture.
	let loading = $state(true);
	let loadError = $state('');
	let loadSeq = 0;

	// Create dialog
	let createOpen = $state(false);
	let createUsername = $state('');
	let createPassword = $state('');
	let createConfirm = $state('');
	let createRole = $state<Role>('Comptable');
	// Story 17-4d (AC21) — email de recovery, optionnel.
	let createEmail = $state('');
	let createSubmitting = $state(false);
	let createError = $state('');

	// Edit dialog
	let editOpen = $state(false);
	let editUser = $state<UserResponse | null>(null);
	let editRole = $state<Role>('Comptable');
	let editActive = $state(true);
	// Story 17-4d (DD-4, ferme ECH2-2) — pré-rempli depuis user.email ; le PUT
	// envoie TOUJOURS ce champ (sémantique remplacement backend : absent = effacé).
	let editEmail = $state('');
	let editSubmitting = $state(false);

	// Disable dialog
	let disableOpen = $state(false);
	let disableUser = $state<UserResponse | null>(null);
	let disableSubmitting = $state(false);

	// Reset password dialog
	let resetOpen = $state(false);
	let resetUser = $state<UserResponse | null>(null);
	let resetPassword = $state('');
	let resetConfirm = $state('');
	let resetSubmitting = $state(false);
	let resetError = $state('');

	// Derived
	let currentUserId = $derived(authState.currentUser?.userId);
	let hasPrev = $derived(offset > 0);
	let hasNext = $derived(offset + PAGE_SIZE < total);

	// --- API ---
	async function loadUsers() {
		// 105-2 (#2121) : l'avis d'une erreur antérieure ne se lève qu'à une vraie lecture ; le jeton écarte
		// la réponse d'une lecture dépassée par une plus récente.
		loadError = '';
		const seq = ++loadSeq;
		loading = true;
		try {
			const res = await apiClient.get<UserListResponse>(`/api/v1/users?limit=${PAGE_SIZE}&offset=${offset}`);
			if (seq !== loadSeq) return;
			users = res.items;
			total = res.total;
		} catch (err) {
			if (seq !== loadSeq) return;
			// Toujours un texte, dans l'avis à la place de la liste ; plus de toast, un seul message.
			loadError = errorMessageOf(
				err,
				i18nMsg('users-load-error', "Les utilisateurs n'ont pas pu être chargés.")
			);
			users = [];
			total = 0;
		} finally {
			if (seq === loadSeq) loading = false;
		}
	}

	function prevPage() {
		offset = Math.max(0, offset - PAGE_SIZE);
		loadUsers();
	}

	function nextPage() {
		if (!hasNext) return;
		offset = offset + PAGE_SIZE;
		loadUsers();
	}

	// --- Create ---
	function openCreate() {
		createUsername = '';
		createPassword = '';
		createConfirm = '';
		createRole = 'Comptable';
		createEmail = '';
		createError = '';
		createOpen = true;
	}

	let createValidation = $derived.by(() => {
		if (!createUsername.trim()) return i18nMsg('users-username-required', "Le nom d'utilisateur est requis.");
		const createPasswordProblem = passwordProblem(createPassword);
		if (createPasswordProblem) return createPasswordProblem;
		if (createPassword !== createConfirm) return i18nMsg('users-password-mismatch', 'Les mots de passe ne correspondent pas.');
		// Story 17-4d (DD-5, durci Pass 1 PD2) : email optionnel — vide OK,
		// sinon pré-validation miroir du backend (autoritatif).
		if (createEmail.trim() && !isPlausibleEmail(createEmail.trim())) return i18nMsg('users-email-invalid', "Format d'email invalide.");
		return '';
	});

	async function submitCreate() {
		if (createValidation) {
			createError = createValidation;
			return;
		}
		createSubmitting = true;
		createError = '';
		try {
			await apiClient.post('/api/v1/users', {
				username: createUsername.trim(),
				password: createPassword,
				role: createRole,
				// Story 17-4d (AC21) : vide → null (backend Option<String>, un
				// string vide serait rejeté 400 par la validation format).
				email: createEmail.trim() || null,
			});
			toast.success(
				i18nMsg('users-toast-created', 'Utilisateur « { $username } » créé.', { username: createUsername.trim() }),
			);
			createOpen = false;
			await loadUsers();
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'RESOURCE_CONFLICT') {
					createError = i18nMsg('users-username-taken', "Ce nom d'utilisateur est déjà pris.");
				} else {
					createError = err.message;
				}
			} else {
				createError = i18nMsg('error-unexpected', 'Erreur inattendue.');
			}
		} finally {
			createSubmitting = false;
		}
	}

	// --- Edit ---
	function openEdit(user: UserResponse) {
		editUser = user;
		editRole = user.role;
		editActive = user.active;
		// DD-4 (ECH2-2) : pré-remplir avec l'email courant pour que le PUT le
		// renvoie — sans ça, la sémantique remplacement du backend l'effacerait.
		editEmail = user.email ?? '';
		editOpen = true;
	}

	async function submitEdit() {
		if (!editUser) return;
		// Story 17-4d (DD-5, durci Pass 1 PD2) : pré-validation si non-vide.
		if (editEmail.trim() && !isPlausibleEmail(editEmail.trim())) {
			toast.error(i18nMsg('users-email-invalid', "Format d'email invalide."));
			return;
		}
		editSubmitting = true;
		try {
			await apiClient.put(`/api/v1/users/${editUser.id}`, {
				role: editRole,
				active: editActive,
				version: editUser.version,
				// DD-4 (ferme ECH2-2) : TOUJOURS présent — la valeur éditée, ou
				// l'email courant inchangé, ou null si l'admin a vidé le champ
				// délibérément (sémantique remplacement du PUT backend).
				email: editEmail.trim() || null,
			});
			toast.success(
				i18nMsg('users-toast-updated', 'Utilisateur « { $username } » modifié.', { username: editUser.username }),
			);
			editOpen = false;
			await loadUsers();
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					toast.error(i18nMsg('users-conflict-reload', 'Les données ont été modifiées. Rechargez la page.'));
				} else if (err.code === 'CANNOT_DISABLE_SELF') {
					toast.error(
						i18nMsg('users-cannot-disable-self', 'Vous ne pouvez pas désactiver votre propre compte.'),
					);
				} else if (err.code === 'CANNOT_DISABLE_LAST_ADMIN') {
					toast.error(
						i18nMsg('users-cannot-disable-last-admin', 'Impossible de désactiver le dernier administrateur.'),
					);
				} else {
					toast.error(err.message);
				}
			} else {
				toast.error(i18nMsg('error-unexpected', 'Erreur inattendue.'));
			}
		} finally {
			editSubmitting = false;
		}
	}

	// --- Disable ---
	function openDisable(user: UserResponse) {
		disableUser = user;
		disableOpen = true;
	}

	async function submitDisable() {
		if (!disableUser) return;
		disableSubmitting = true;
		try {
			await apiClient.put(`/api/v1/users/${disableUser.id}/disable`);
			toast.success(
				i18nMsg('users-toast-disabled', 'Utilisateur « { $username } » désactivé.', { username: disableUser.username }),
			);
			disableOpen = false;
			await loadUsers();
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'CANNOT_DISABLE_SELF') {
					toast.error(
						i18nMsg('users-cannot-disable-self', 'Vous ne pouvez pas désactiver votre propre compte.'),
					);
				} else if (err.code === 'CANNOT_DISABLE_LAST_ADMIN') {
					toast.error(
						i18nMsg('users-cannot-disable-last-admin', 'Impossible de désactiver le dernier administrateur.'),
					);
				} else {
					toast.error(err.message);
				}
			} else {
				toast.error(i18nMsg('error-unexpected', 'Erreur inattendue.'));
			}
		} finally {
			disableSubmitting = false;
		}
	}

	// --- Reset password ---
	function openReset(user: UserResponse) {
		resetUser = user;
		resetPassword = '';
		resetConfirm = '';
		resetError = '';
		resetOpen = true;
	}

	let resetValidation = $derived.by(() => {
		const resetPasswordProblem = passwordProblem(resetPassword);
		if (resetPasswordProblem) return resetPasswordProblem;
		if (resetPassword !== resetConfirm) return i18nMsg('users-password-mismatch', 'Les mots de passe ne correspondent pas.');
		return '';
	});

	async function submitReset() {
		if (!resetUser) return;
		if (resetValidation) {
			resetError = resetValidation;
			return;
		}
		resetSubmitting = true;
		resetError = '';
		try {
			await apiClient.put(`/api/v1/users/${resetUser.id}/reset-password`, {
				newPassword: resetPassword,
			});
			toast.success(
				i18nMsg('users-toast-password-reset', 'Mot de passe de « { $username } » réinitialisé.', { username: resetUser.username }),
			);
			resetOpen = false;
			await loadUsers();
		} catch (err) {
			if (isApiError(err)) {
				resetError = err.message;
			} else {
				resetError = i18nMsg('error-unexpected', 'Erreur inattendue.');
			}
		} finally {
			resetSubmitting = false;
		}
	}

	// --- Helpers ---
	// #889 (0.17.4) : `createdAt` est un horodatage UTC sans décalage ; `new Date(iso)` le
	// lisait comme une heure LOCALE. `formatSwissDate` rend sa date à Zurich ; une date
	// illisible garde son `—`.
	function formatDate(iso: string): string {
		if (isNaN(new Date(iso).getTime())) return '—';
		return formatSwissDate(iso);
	}

	function isCurrentUser(user: UserResponse): boolean {
		return user.id.toString() === currentUserId;
	}

	// Initial load — $effect ensures auth state is hydrated before API call
	$effect(() => {
		if (authState.isAuthenticated) {
			// `untrack` : la lecture lit `offset`, que `nextPage` / `prevPage` changent avant de relire eux-mêmes ;
			// sans lui l'effet relancerait une seconde lecture par changement de page.
			untrack(() => loadUsers());
		}
	});
</script>

<svelte:head>
	<title>{i18nMsg('users-page-title', 'Utilisateurs')} - Kesh</title>
</svelte:head>

<div class="flex items-center justify-between mb-6">
	<h1 class="text-2xl font-semibold text-text">{i18nMsg('users-page-title', 'Utilisateurs')}</h1>
	<Button onclick={openCreate} data-testid="user-create-button">
		<UserPlus class="mr-2 h-4 w-4" aria-hidden="true" />
		{i18nMsg('users-new', 'Nouvel utilisateur')}
	</Button>
</div>

<!-- Tableau des utilisateurs -->
{#if loading && users.length === 0}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<!-- Story 105-2 (#2121, charte TA7) : une erreur de chargement n'est jamais une liste vide. -->
	<Notice tone="erreur" data-testid="users-load-error">
		{loadError}
		{#snippet action()}
			<Button variant="outline" size="sm" data-testid="users-retry" onclick={() => loadUsers()}>
				{i18nMsg('users-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else}
	<Table.Root data-testid="user-table">
		<Table.Header>
			<Table.Row>
				<Table.Head>{i18nMsg('users-username', "Nom d'utilisateur")}</Table.Head>
				<Table.Head>{i18nMsg('users-role', 'Rôle')}</Table.Head>
				<Table.Head>{i18nMsg('users-col-status', 'Statut')}</Table.Head>
				<Table.Head>{i18nMsg('users-col-created-at', 'Créé le')}</Table.Head>
				<Table.Head class="text-right">{i18nMsg('common-actions', 'Actions')}</Table.Head>
			</Table.Row>
		</Table.Header>
		<Table.Body>
			{#each users as user (user.id)}
				<Table.Row class={!user.active ? 'opacity-50' : ''} data-testid="user-row-{user.username}">
					<Table.Cell data-testid="user-row-{user.username}-username-cell">
						{user.username}
						{#if isCurrentUser(user)}
							<span class="ml-2 inline-flex items-center rounded-full bg-primary/10 px-2 py-0.5 text-xs font-medium text-primary" data-testid="current-user-badge">
								{i18nMsg('users-current-badge', 'Vous')}
							</span>
						{/if}
					</Table.Cell>
					<Table.Cell>{userRoleLabel(user.role)}</Table.Cell>
					<Table.Cell>
						{#if user.active}
							<span class="text-sm text-green-700">{i18nMsg('users-status-active', 'Actif')}</span>
						{:else}
							<span class="text-sm text-text-muted">{i18nMsg('users-status-disabled', 'Désactivé')}</span>
						{/if}
					</Table.Cell>
					<Table.Cell>{formatDate(user.createdAt)}</Table.Cell>
					<Table.Cell class="text-right">
						<div class="flex items-center justify-end gap-1">
							<Button variant="ghost" size="icon-xs" onclick={() => openEdit(user)} aria-label={i18nMsg('users-action-edit', 'Modifier { $username }', { username: user.username })}>
								<Pencil class="h-4 w-4" aria-hidden="true" />
							</Button>
							<Button variant="ghost" size="icon-xs" onclick={() => openReset(user)} aria-label={i18nMsg('users-action-reset-password', 'Réinitialiser le mot de passe de { $username }', { username: user.username })}>
								<KeyRound class="h-4 w-4" aria-hidden="true" />
							</Button>
							{#if !isCurrentUser(user) && user.active}
								<Button variant="ghost" size="icon-xs" onclick={() => openDisable(user)} aria-label={i18nMsg('users-action-disable', 'Désactiver { $username }', { username: user.username })}>
									<UserX class="h-4 w-4" aria-hidden="true" />
								</Button>
							{/if}
						</div>
					</Table.Cell>
				</Table.Row>
			{:else}
				<Table.Row>
					<Table.Cell colspan={5} class="text-center text-text-muted">{i18nMsg('users-empty', 'Aucun utilisateur trouvé.')}</Table.Cell>
				</Table.Row>
			{/each}
		</Table.Body>
	</Table.Root>

	<!-- Pagination -->
	{#if total > PAGE_SIZE}
		<div class="mt-4 flex items-center justify-between text-sm text-text-muted">
			<span>{i18nMsg('common-pagination-range', '{ $from }–{ $to } sur { $total }', { from: offset + 1, to: Math.min(offset + PAGE_SIZE, total), total })}</span>
			<div class="flex gap-2">
				<Button variant="outline" size="sm" disabled={!hasPrev} onclick={prevPage}>{i18nMsg('common-previous', 'Précédent')}</Button>
				<Button variant="outline" size="sm" disabled={!hasNext} onclick={nextPage}>{i18nMsg('common-next', 'Suivant')}</Button>
			</div>
		</div>
	{/if}
{/if}

<!-- Dialog : Créer un utilisateur -->
<Dialog.Root bind:open={createOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('users-new', 'Nouvel utilisateur')}</Dialog.Title>
			<Dialog.Description>{i18nMsg('users-create-description', 'Créez un nouveau compte utilisateur.')}</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={(e) => { e.preventDefault(); submitCreate(); }} class="flex flex-col gap-4 mt-4">
			<div>
				<label for="create-username" class="text-sm font-medium text-text">{i18nMsg('users-username', "Nom d'utilisateur")}</label>
				<Input id="create-username" bind:value={createUsername} autocomplete="off" aria-describedby={createError ? 'create-error' : undefined} />
			</div>
			<div>
				<label for="create-password" class="text-sm font-medium text-text">{i18nMsg('users-password', 'Mot de passe')}</label>
				<Input id="create-password" type="password" bind:value={createPassword} autocomplete="new-password" aria-describedby={createError ? 'create-error' : undefined} />
			</div>
			<div>
				<label for="create-confirm" class="text-sm font-medium text-text">{i18nMsg('users-password-confirm', 'Confirmer le mot de passe')}</label>
				<Input id="create-confirm" type="password" bind:value={createConfirm} autocomplete="new-password" aria-describedby={createError ? 'create-error' : undefined} />
			</div>
			<div>
				<!-- Story 17-4d (AC21) — email de recovery, optionnel. -->
				<label for="create-email" class="text-sm font-medium text-text">{i18nMsg('users-email-optional', 'Email (optionnel)')}</label>
				<Input id="create-email" data-testid="user-create-email" type="email" bind:value={createEmail} autocomplete="off" aria-describedby={createError ? 'create-error' : undefined} />
				<p class="mt-1 text-xs text-muted-foreground">{i18nMsg('users-email-help', 'Permet la réinitialisation du mot de passe par email.')}</p>
			</div>
			<div>
				<label for="create-role" class="text-sm font-medium text-text">{i18nMsg('users-role', 'Rôle')}</label>
				<Select.Root type="single" bind:value={createRole}>
					<Select.Trigger id="create-role" class="w-full mt-1">
						{userRoleLabel(createRole)}
					</Select.Trigger>
					<Select.Content>
						{#each ROLE_OPTIONS as role}
							<Select.Item value={role} label={userRoleLabel(role)}>{userRoleLabel(role)}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			{#if createError}
				<p id="create-error" class="text-sm text-red-600" role="alert">{createError}</p>
			{/if}
			<Dialog.Footer>
				<Dialog.Close>
					<Button variant="outline" type="button" data-testid="user-create-dialog-cancel">{i18nMsg('common-cancel', 'Annuler')}</Button>
				</Dialog.Close>
				<Button type="submit" disabled={createSubmitting} data-testid="user-create-dialog-submit">
					{createSubmitting ? i18nMsg('common-creating', 'Création…') : i18nMsg('common-create', 'Créer')}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : Modifier un utilisateur -->
<Dialog.Root bind:open={editOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('users-edit-title', 'Modifier « { $username } »', { username: editUser?.username ?? '' })}</Dialog.Title>
			<Dialog.Description>{i18nMsg('users-edit-description', 'Modifiez le rôle ou le statut de cet utilisateur.')}</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={(e) => { e.preventDefault(); submitEdit(); }} class="flex flex-col gap-4 mt-4">
			<div>
				<label for="edit-role" class="text-sm font-medium text-text">{i18nMsg('users-role', 'Rôle')}</label>
				<Select.Root type="single" bind:value={editRole}>
					<Select.Trigger id="edit-role" class="w-full mt-1">
						{userRoleLabel(editRole)}
					</Select.Trigger>
					<Select.Content>
						{#each ROLE_OPTIONS as role}
							<Select.Item value={role} label={userRoleLabel(role)}>{userRoleLabel(role)}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div>
				<!-- Story 17-4d (DD-4, ferme ECH2-2) — pré-rempli, TOUJOURS renvoyé au PUT. -->
				<label for="edit-email" class="text-sm font-medium text-text">{i18nMsg('users-email-optional', 'Email (optionnel)')}</label>
				<Input id="edit-email" data-testid="user-edit-email" type="email" bind:value={editEmail} autocomplete="off" />
				<p class="mt-1 text-xs text-muted-foreground">{i18nMsg('users-email-help-edit', "Permet la réinitialisation du mot de passe par email. Vider le champ supprime l'email.")}</p>
			</div>
			<div class="flex items-center gap-2">
				<input id="edit-active" type="checkbox" bind:checked={editActive} class="h-4 w-4 rounded border-border" />
				<label for="edit-active" class="text-sm font-medium text-text">{i18nMsg('users-active-account', 'Compte actif')}</label>
			</div>
			<Dialog.Footer>
				<Dialog.Close>
					<Button variant="outline" type="button">{i18nMsg('common-cancel', 'Annuler')}</Button>
				</Dialog.Close>
				<Button type="submit" disabled={editSubmitting}>
					{editSubmitting ? i18nMsg('common-saving', 'Enregistrement…') : i18nMsg('common-save', 'Enregistrer')}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : Désactiver un utilisateur -->
<Dialog.Root bind:open={disableOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('users-disable-title', 'Désactiver « { $username } » ?', { username: disableUser?.username ?? '' })}</Dialog.Title>
			<Dialog.Description>
				{i18nMsg('users-disable-description', 'Cette action désactivera le compte. Ses sessions seront révoquées et il ne pourra plus se connecter.')}
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer class="mt-4">
			<Dialog.Close>
				<Button variant="outline" type="button" autofocus>{i18nMsg('common-cancel', 'Annuler')}</Button>
			</Dialog.Close>
			<Button variant="destructive" disabled={disableSubmitting} onclick={submitDisable}>
				{disableSubmitting ? i18nMsg('users-disabling', 'Désactivation…') : i18nMsg('users-disable-submit', 'Désactiver')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog : Réinitialiser le mot de passe -->
<Dialog.Root bind:open={resetOpen}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('users-reset-title', 'Réinitialiser le mot de passe de « { $username } »', { username: resetUser?.username ?? '' })}</Dialog.Title>
			<Dialog.Description>{i18nMsg('users-reset-description', 'Définissez un nouveau mot de passe pour cet utilisateur.')}</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={(e) => { e.preventDefault(); submitReset(); }} class="flex flex-col gap-4 mt-4">
			<div>
				<label for="reset-password" class="text-sm font-medium text-text">{i18nMsg('users-new-password', 'Nouveau mot de passe')}</label>
				<Input id="reset-password" type="password" bind:value={resetPassword} autocomplete="new-password" aria-describedby={resetError ? 'reset-error' : undefined} />
			</div>
			<div>
				<label for="reset-confirm" class="text-sm font-medium text-text">{i18nMsg('users-password-confirm', 'Confirmer le mot de passe')}</label>
				<Input id="reset-confirm" type="password" bind:value={resetConfirm} autocomplete="new-password" aria-describedby={resetError ? 'reset-error' : undefined} />
			</div>
			{#if resetError}
				<p id="reset-error" class="text-sm text-red-600" role="alert">{resetError}</p>
			{/if}
			<Dialog.Footer>
				<Dialog.Close>
					<Button variant="outline" type="button">{i18nMsg('common-cancel', 'Annuler')}</Button>
				</Dialog.Close>
				<Button type="submit" disabled={resetSubmitting}>
					{resetSubmitting ? i18nMsg('users-resetting', 'Réinitialisation…') : i18nMsg('users-reset-submit', 'Réinitialiser')}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
