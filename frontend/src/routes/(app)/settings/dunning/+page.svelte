<script lang="ts">
	// Story 21-4 — Réglages des rappels débiteurs (dunning).
	// Calqué sur settings/vat-rates (CRUD collection) + settings/invoicing (singleton
	// grâce, verrou optimiste). RBAC : guard Admin dans +page.ts (défense backend en sus).
	import { onMount, tick } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { toast } from 'svelte-sonner';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { integerOf, type NumberInputValue } from '$lib/shared/utils/number-input';
	import {
		listDunningLevels,
		createDunningLevel,
		updateDunningLevel,
		deleteDunningLevel,
		getDunningSettings,
		updateDunningSettings,
		type DunningLevelResponse,
	} from '$lib/features/dunning';
	import {
		centimesEntryProblem,
		readCentimesEntry,
	} from '$lib/features/journal-entries/amount-entry-centimes';
	import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
	import Big from 'big.js';
	// fx-filtre-comptes : exempté — le sélecteur du compte des frais n'offre que
	// `eligibleFeeIncomeAccounts` (`features/dunning`), qui écarte les comptes en devise
	// par `withoutForeignCurrency` ; les comptes lus ici servent aussi au libellé `#id`.
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import {
		eligibleFeeIncomeAccounts,
		feeAccountLabel,
		feeAccountMissing,
	} from '$lib/features/dunning/fee-income-account';

	// IDs DOM stables et HTTP-LAN-safe ($props.id() — pas de crypto.randomUUID,
	// indisponible hors secure-context sur déploiement NAS HTTP, cf. #145).
	const uid = $props.id();

	let levels = $state<DunningLevelResponse[]>([]);
	let gracePeriodDays = $state(5);
	let graceVersion = $state(0);
	let loading = $state(true);
	let loadError = $state('');

	// Machine à états du formulaire de niveau.
	type Mode = { kind: 'none' } | { kind: 'create' } | { kind: 'edit'; level: DunningLevelResponse };
	let mode = $state<Mode>({ kind: 'none' });
	// `<Input type="number" bind:value>` lie un nombre, ou `null` si le champ est vidé (#1761).
	let fDelay = $state<NumberInputValue>('10');
	let fFee = $state('0.00');
	let formError = $state('');
	let submitting = $state(false);
	// Story 48-10 (#1175, D2 ; D3 de la 36-18a) — les frais se lisent comme le montant d'une
	// écriture, dérivés de la saisie rognée : « 1'250 » part `1250` ; « 1.250 » est refusé comme
	// ambigu SOUS LE CHAMP (avant, il partait brut, et le serveur répondait « plus de 2
	// décimales », qui poussait à écrire `1.25`) ; « 1e3 », « -5 », « 10.01000 », que `Number`
	// lisait, sont illisibles. Revue P1 (B4) : lus AU CENTIME (`readCentimesEntry`), comme le message
	// le dit (« 2 décimales au plus ») et comme le serveur l'exige — « 10.125 » est illisible ici,
	// « 10.0100 » part `10.01`. Les bornes (0 à `FEE_MAX`) restent jugées par le serveur.
	let feeReading = $derived(readCentimesEntry(fFee));
	let feeProblem = $derived(centimesEntryProblem(feeReading));
	let feeError = $derived(feeProblem ? amountEntryMessage(feeProblem, 2) : '');

	/**
	 * Revue P1 (B2) — à la saisie des frais, le message du bloc commun s'efface, sauf le refus du délai
	 * posé par l'écran (`dunning-form-error-delay`) : « Les frais doivent être un montant valide » ou un
	 * refus du serveur ne restent pas empilés, périmés, sous le refus affiché sous le champ.
	 *
	 * Revue P2 (C2), choix assumé : un refus du **serveur** est effacé quelle que soit sa cause, délai
	 * compris (le `catch` de `submitForm` pose `e.message`, qui ne dit pas le champ). La soumission
	 * suivante le redit s'il tient encore ; un délai négatif ou non entier est déjà arrêté par l'écran.
	 */
	function onFeeInput() {
		const delayMessage = i18nMsg('dunning-form-error-delay', 'Le délai doit être un entier positif.');
		if (formError !== '' && formError !== delayMessage) formError = '';
	}
	let confirmDelete = $state<DunningLevelResponse | null>(null);

	/**
	 * fix-2071 (#2071) — refus `DUNNING_LEVEL_IN_USE` de la suppression d'un niveau : le message du
	 * serveur et les deux nombres de `details`, gardés dans le panneau de confirmation, qui reste
	 * ouvert. Lié au niveau (`levelId`) et remis à zéro à chaque ouverture du panneau
	 * (`openDelete`, `closeDelete`) : un refus ne survit pas au passage à un autre niveau.
	 */
	type DeleteBlocked = { levelId: number; message: string; templates: number; invoices: number };
	let deleteBlocked = $state<DeleteBlocked | null>(null);
	/** Zone du message de refus : elle reçoit le focus quand *Supprimer* se désactive. */
	let blockedBox = $state<HTMLElement | null>(null);
	/** Bouton *Supprimer* de la ligne qui a ouvert le panneau, et tableau des niveaux (repli du focus). */
	let deleteOpener: HTMLElement | null = null;
	let levelsTable = $state<HTMLElement | null>(null);
	let blockedHere = $derived(
		deleteBlocked !== null && confirmDelete !== null && deleteBlocked.levelId === confirmDelete.id
			? deleteBlocked
			: null,
	);

	/** Ouvre le panneau de suppression pour `level`, sans refus antérieur. */
	function openDelete(level: DunningLevelResponse, opener: HTMLElement | null = null) {
		deleteBlocked = null;
		confirmDelete = level;
		deleteOpener = opener;
	}

	/** Ferme le panneau de suppression et oublie le refus. */
	function closeDelete() {
		deleteBlocked = null;
		confirmDelete = null;
	}

	/**
	 * Rend le focus au bouton qui a ouvert le panneau, ou, s'il a disparu de la liste
	 * (niveau supprimé), au tableau des niveaux : le focus ne retombe pas sur le corps de la page.
	 */
	async function restoreDeleteFocus() {
		await tick();
		const target = deleteOpener?.isConnected ? deleteOpener : levelsTable;
		deleteOpener = null;
		target?.focus();
	}

	/** *Annuler* : ferme le panneau et rend le focus. */
	async function cancelDelete() {
		closeDelete();
		await restoreDeleteFocus();
	}

	/** Lit un compteur de `details` (nombre entier positif, 0 sinon). */
	function countOf(details: Record<string, unknown> | undefined, key: string): number {
		const v = details?.[key];
		return typeof v === 'number' && Number.isFinite(v) && v > 0 ? v : 0;
	}

	let graceInput = $state<NumberInputValue>('5');
	let graceSaving = $state(false);
	let graceError = $state('');

	// Story 67-1b (#401, D2, AC 2) — le compte de produit des frais de rappel encaissés.
	/** Le compte enregistré (`null` = aucun). */
	let feeAccountId = $state<number | null>(null);
	/** Le choix du sélecteur (`''` = aucun). */
	let feeAccountChoice = $state('');
	let feeSaving = $state(false);
	let feeAccountError = $state('');
	/** Les comptes de la société ; `null` = non lus (aucun jugement « hors liste »). */
	let accounts = $state<AccountResponse[] | null>(null);
	let eligibleAccounts = $derived(accounts === null ? null : eligibleFeeIncomeAccounts(accounts));

	/**
	 * Story 67-1b (D32) — l'avertissement de l'écran, sans rien bloquer : un niveau
	 * ENREGISTRÉ porte des frais, et aucun compte n'est désigné — ou le compte désigné
	 * n'est plus admissible (le serveur le tient pour non désigné). Recalculé sur les
	 * niveaux persistés et le compte enregistré, jamais sur le formulaire en cours.
	 */
	let feeAccountWarning = $derived(
		levels.some((l) => {
			try {
				return new Big(l.feeAmount).gt(0);
			} catch {
				return false;
			}
		}) && feeAccountMissing(feeAccountId, eligibleAccounts),
	);

	// Exemple des délais cumulés (D7) — calculé sur les niveaux PERSISTÉS (jamais le
	// formulaire en cours) : niveau N part à `échéance + grâce + Σ(délais 1..N)`.
	let example = $derived.by(() => {
		const grace = Number.isFinite(gracePeriodDays) ? gracePeriodDays : 0;
		let cumulative = grace;
		return levels
			.slice()
			.sort((a, b) => a.levelNumber - b.levelNumber)
			.map((l) => {
				cumulative += l.delayDays;
				return { level: l.levelNumber, days: cumulative };
			});
	});

	async function load() {
		loading = true;
		loadError = '';
		try {
			// Séquentiel (PAS Promise.all) : le GET des réglages déclenche le seed lazy
			// des 3 niveaux par défaut côté backend ; on liste APRÈS pour les voir.
			const settings = await getDunningSettings();
			const lv = await listDunningLevels();
			levels = lv;
			gracePeriodDays = settings.gracePeriodDays;
			graceVersion = settings.version;
			graceInput = String(settings.gracePeriodDays);
			feeAccountId = settings.feeIncomeAccountId ?? null;
			feeAccountChoice = feeAccountId === null ? '' : String(feeAccountId);
		} catch (e) {
			loadError = isApiError(e)
				? e.message
				: i18nMsg('dunning-load-error', 'Impossible de charger les réglages de rappel.');
		} finally {
			loading = false;
		}
	}
	onMount(() => {
		void load();
		// Story 67-1b — les comptes du sélecteur (échec toléré : sélecteur vide, le
		// compte enregistré reste nommé `#id`, l'avertissement juge le seul `null`).
		void fetchAccounts(false)
			.then((a) => (accounts = a))
			.catch(() => (accounts = null));
	});

	/**
	 * Story 67-1b (AC 2) — enregistre le compte de produit des frais. Seul geste qui
	 * envoie `feeIncomeAccountId` (`null` = désignation effacée) ; il reprend la période
	 * de grâce ENREGISTRÉE et la version, comme `saveGrace`.
	 */
	async function saveFeeAccount() {
		feeAccountError = '';
		const chosen = feeAccountChoice === '' ? null : Number(feeAccountChoice);
		feeSaving = true;
		try {
			const updated = await updateDunningSettings({
				gracePeriodDays,
				feeIncomeAccountId: chosen,
				version: graceVersion,
			});
			gracePeriodDays = updated.gracePeriodDays;
			graceVersion = updated.version;
			feeAccountId = updated.feeIncomeAccountId ?? null;
			feeAccountChoice = feeAccountId === null ? '' : String(feeAccountId);
			toast.success(i18nMsg('dunning-fee-account-saved', 'Compte des frais de rappel enregistré.'));
		} catch (e) {
			if (isApiError(e) && e.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				toast.error(i18nMsg('dunning-settings-conflict', 'Les réglages ont changé entre-temps, rechargés.'));
				await load();
			} else {
				// `400 DUNNING_FEE_ACCOUNT_INVALID` ou `DUNNING_FEE_ACCOUNT_REQUIRED` (Story 90-3) :
				// le message du serveur ; rien n'est enregistré, le sélecteur revient au compte enregistré.
				feeAccountError = isApiError(e) ? e.message : i18nMsg('dunning-form-error', 'Échec de l’enregistrement.');
				feeAccountChoice = feeAccountId === null ? '' : String(feeAccountId);
			}
		} finally {
			feeSaving = false;
		}
	}

	function openCreate() {
		fDelay = '10';
		fFee = '0.00';
		formError = '';
		mode = { kind: 'create' };
	}
	function openEdit(level: DunningLevelResponse) {
		fDelay = String(level.delayDays);
		fFee = level.feeAmount;
		formError = '';
		mode = { kind: 'edit', level };
	}
	function closeForm() {
		mode = { kind: 'none' };
		formError = '';
	}

	async function submitForm() {
		formError = '';
		// Un champ vidé est `null` : `Number(null)` vaudrait 0 et s'enregistrerait (#1761).
		const delay = integerOf(fDelay);
		if (delay === null || delay < 0) {
			formError = i18nMsg('dunning-form-error-delay', 'Le délai doit être un entier positif.');
			return;
		}
		const fee = feeReading;
		if (fee.kind === 'empty') {
			formError = i18nMsg('dunning-form-error-fee', 'Les frais doivent être un montant valide.');
			return;
		}
		// Story 48-10 (D2) : ambigu ou illisible, le refus est déjà sous le champ ; rien ne part,
		// le formulaire reste ouvert sur la saisie.
		if (fee.kind !== 'clear') return;
		submitting = true;
		try {
			if (mode.kind === 'create') {
				await createDunningLevel({ delayDays: delay, feeAmount: fee.payload });
				toast.success(i18nMsg('dunning-created', 'Niveau de rappel ajouté.'));
			} else if (mode.kind === 'edit') {
				await updateDunningLevel(mode.level.id, {
					delayDays: delay,
					feeAmount: fee.payload,
					version: mode.level.version,
				});
				toast.success(i18nMsg('dunning-updated', 'Niveau de rappel mis à jour.'));
			}
			mode = { kind: 'none' };
			await load();
		} catch (e) {
			if (isApiError(e) && e.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				toast.error(i18nMsg('dunning-conflict', 'Le niveau a été modifié entre-temps, rechargé.'));
				await load();
				mode = { kind: 'none' };
			} else {
				formError = isApiError(e) ? e.message : i18nMsg('dunning-form-error', 'Échec de l’enregistrement.');
			}
		} finally {
			submitting = false;
		}
	}

	async function doDelete() {
		if (!confirmDelete) return;
		const level = confirmDelete;
		submitting = true;
		try {
			await deleteDunningLevel(level.id, level.version);
			toast.success(i18nMsg('dunning-deleted', 'Niveau de rappel supprimé.'));
			closeDelete();
			await load();
			await restoreDeleteFocus();
		} catch (e) {
			if (isApiError(e) && e.code === 'DUNNING_LEVEL_IN_USE') {
				// Refus à plusieurs causes : gardé visible dans le panneau, rien à recharger.
				deleteBlocked = {
					levelId: level.id,
					message: e.message,
					templates: countOf(e.details, 'templateCount'),
					invoices: countOf(e.details, 'invoiceCount'),
				};
				// *Supprimer* se désactive : le focus passe au message, pour ne pas retomber sur la page.
				await tick();
				blockedBox?.focus();
				return;
			}
			toast.error(isApiError(e) ? e.message : i18nMsg('dunning-delete-error', 'Échec de la suppression.'));
			await load();
			closeDelete();
			await restoreDeleteFocus();
		} finally {
			submitting = false;
		}
	}

	async function saveGrace() {
		graceError = '';
		const grace = integerOf(graceInput);
		if (grace === null || grace < 0) {
			graceError = i18nMsg('dunning-grace-error', 'La période de grâce doit être un entier positif.');
			return;
		}
		graceSaving = true;
		try {
			const updated = await updateDunningSettings({ gracePeriodDays: grace, version: graceVersion });
			gracePeriodDays = updated.gracePeriodDays;
			graceVersion = updated.version;
			graceInput = String(updated.gracePeriodDays);
			toast.success(i18nMsg('dunning-grace-saved', 'Période de grâce enregistrée.'));
		} catch (e) {
			if (isApiError(e) && e.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				toast.error(i18nMsg('dunning-settings-conflict', 'Les réglages ont changé entre-temps, rechargés.'));
				await load();
			} else {
				graceError = isApiError(e) ? e.message : i18nMsg('dunning-form-error', 'Échec de l’enregistrement.');
			}
		} finally {
			graceSaving = false;
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('dunning-title', 'Rappels débiteurs')} — Kesh</title>
</svelte:head>

<div class="flex flex-col gap-6">
	<div>
		<h1 class="text-2xl font-bold">{i18nMsg('dunning-title', 'Rappels débiteurs')}</h1>
		<p class="mt-1 text-sm text-text-muted">
			{i18nMsg('dunning-subtitle', 'Configurez les niveaux de rappel, les délais et les frais de relance.')}
		</p>
	</div>

	{#if loading}
		<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if loadError}
		<p class="text-sm text-error" data-testid="dunning-load-error" role="alert">{loadError}</p>
	{:else}
		<!-- Période de grâce -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="text-lg font-semibold">{i18nMsg('dunning-grace-heading', 'Période de grâce')}</h2>
			<p class="mt-1 text-sm text-text-muted">
				{i18nMsg('dunning-grace-help', 'Jours après l’échéance avant que le 1er rappel ne devienne éligible.')}
			</p>
			<div class="mt-3 flex items-end gap-3">
				<div>
					<label class="text-sm font-medium" for="{uid}-grace">{i18nMsg('dunning-grace-label', 'Grâce (jours)')}</label>
					<Input id="{uid}-grace" type="number" min="0" step="1" bind:value={graceInput} data-testid="dunning-grace-input" class="w-32" />
				</div>
				<Button onclick={saveGrace} disabled={graceSaving} data-testid="dunning-grace-save">
					{i18nMsg('dunning-grace-save', 'Enregistrer')}
				</Button>
			</div>
			{#if graceError}<p class="mt-2 text-sm text-error" role="alert">{graceError}</p>{/if}
		</section>

		<!-- Story 67-1b (#401, D2, D32) : le compte de produit des frais de rappel encaissés. -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm" data-testid="dunning-fee-account">
			<h2 class="text-lg font-semibold">
				{i18nMsg('dunning-fee-account-heading', 'Compte de produit des frais de rappel')}
			</h2>
			<p class="mt-1 text-sm text-text-muted">
				{i18nMsg(
					'dunning-fee-account-help',
					'Les frais de rappel ne sont comptabilisés qu’à l’encaissement : la part d’un paiement qui dépasse le reste dû, jusqu’aux frais non encaissés, est portée à ce compte de produit (actif, imputable, en CHF).',
				)}
			</p>
			{#if feeAccountWarning}
				<div
					class="mt-3 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
					role="status"
					data-testid="dunning-fee-account-warning"
				>
					{i18nMsg(
						'dunning-fee-account-warning',
						'Des niveaux portent des frais, mais aucun compte de produit des frais de rappel utilisable n’est désigné : tout paiement qui comprend des frais sera refusé, et les niveaux avec frais ne s’enregistrent plus, tant qu’un compte n’est pas désigné.',
					)}
				</div>
			{/if}
			<div class="mt-3 flex items-end gap-3">
				<div>
					<label class="text-sm font-medium" for="{uid}-fee-account">
						{i18nMsg('dunning-fee-account-label', 'Compte')}
					</label>
					<select
						id="{uid}-fee-account"
						class="block h-9 rounded-md border border-border bg-background px-2 text-sm"
						bind:value={feeAccountChoice}
						data-testid="dunning-fee-account-select"
					>
						<option value="">{i18nMsg('dunning-fee-account-none', '— Aucun compte désigné')}</option>
						{#if feeAccountId !== null && !(eligibleAccounts ?? []).some((a) => a.id === feeAccountId)}
							<!-- Le compte enregistré, devenu inadmissible : nommé, pour qu'on le voie. -->
							<option value={String(feeAccountId)}>{feeAccountLabel(accounts ?? [], feeAccountId)}</option>
						{/if}
						{#each eligibleAccounts ?? [] as a (a.id)}
							<option value={String(a.id)}>{a.number} — {a.name}</option>
						{/each}
					</select>
				</div>
				<Button onclick={saveFeeAccount} disabled={feeSaving} data-testid="dunning-fee-account-save">
					{i18nMsg('dunning-grace-save', 'Enregistrer')}
				</Button>
			</div>
			{#if feeAccountError}
				<p class="mt-2 text-sm text-error" role="alert" data-testid="dunning-fee-account-error">{feeAccountError}</p>
			{/if}
		</section>

		<!-- Niveaux de rappel -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{i18nMsg('dunning-levels-heading', 'Niveaux de rappel')}</h2>
				<Button variant="outline" size="sm" onclick={openCreate} data-testid="dunning-level-new">
					{i18nMsg('dunning-level-new', 'Ajouter un niveau')}
				</Button>
			</div>

			{#if levels.length === 0}
				<p class="mt-3 text-sm text-text-muted">{i18nMsg('dunning-empty', 'Aucun niveau configuré — les rappels sont désactivés.')}</p>
			{:else}
				<table bind:this={levelsTable} tabindex="-1" class="mt-3 w-full text-sm">
					<thead>
						<tr class="border-b border-border text-left text-text-muted">
							<th class="py-2">{i18nMsg('dunning-col-level', 'Niveau')}</th>
							<th class="py-2">{i18nMsg('dunning-col-delay', 'Délai (jours)')}</th>
							<th class="py-2">{i18nMsg('dunning-col-fee', 'Frais (CHF)')}</th>
							<th class="py-2"><span class="sr-only">{i18nMsg('dunning-col-actions', 'Actions')}</span></th>
						</tr>
					</thead>
					<tbody>
						{#each levels as level (level.id)}
							<tr class="border-b border-border/50" data-testid="dunning-level-row">
								<td class="py-2">{level.levelNumber}</td>
								<td class="py-2">{level.delayDays}</td>
								<td class="py-2">{level.feeAmount}</td>
								<td class="py-2 text-right">
									<Button variant="ghost" size="sm" data-testid="dunning-level-edit" onclick={() => openEdit(level)}>{i18nMsg('dunning-edit', 'Modifier')}</Button>
									<Button variant="ghost" size="sm" onclick={(e: MouseEvent) => openDelete(level, e.currentTarget as HTMLElement)}>{i18nMsg('dunning-delete', 'Supprimer')}</Button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			{/if}

			<!-- Exemple des délais cumulés (D7) -->
			{#if example.length > 0}
				<div class="mt-4 rounded border border-info/30 bg-info/5 p-3 text-sm" data-testid="dunning-example">
					<p class="font-medium">{i18nMsg('dunning-example-heading', 'Échéancier prévisionnel')}</p>
					<ul class="mt-1 list-disc pl-5">
						{#each example as ex (ex.level)}
							<li>{i18nMsg('dunning-example-line', '{$level}. rappel proposé {$days} j après l’échéance', { level: ex.level, days: ex.days })}</li>
						{/each}
					</ul>
				</div>
			{/if}

			<!-- Avertissement CGV (D13) -->
			<p class="mt-4 rounded border border-warning/30 bg-warning/5 p-3 text-xs text-text-muted" data-testid="dunning-cgv-hint">
				{i18nMsg('dunning-cgv-hint', 'Les frais de rappel ne sont exigibles qu’avec une base contractuelle (CGV). Ils sont compris dans le QR du rappel joint.')}
			</p>
		</section>

		<!-- Formulaire création / édition -->
		{#if mode.kind !== 'none'}
			<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
				<h2 class="text-lg font-semibold">
					{mode.kind === 'create' ? i18nMsg('dunning-level-new', 'Ajouter un niveau') : i18nMsg('dunning-edit', 'Modifier le niveau')}
				</h2>
				<div class="mt-3 flex flex-col gap-3 sm:flex-row sm:items-end">
					<div>
						<label class="text-sm font-medium" for="{uid}-delay">{i18nMsg('dunning-delay-label', 'Délai (jours)')}</label>
						<p class="text-xs text-text-muted">{i18nMsg('dunning-delay-help', 'Jours depuis l’étape précédente (échéance + grâce pour le 1er).')}</p>
						<Input id="{uid}-delay" type="number" min="0" step="1" bind:value={fDelay} data-testid="dunning-form-delay" class="w-32" />
					</div>
					<div>
						<label class="text-sm font-medium" for="{uid}-fee">{i18nMsg('dunning-fee-label', 'Frais (CHF)')}</label>
						<!-- type="text" (pas number) : le montant décimal doit rester une STRING
						     ($lib/components/ui/input coerce type=number en nombre, cassant le Decimal
						     backend qui attend une string via serde-str). Bornes validées serveur. -->
						<Input
							id="{uid}-fee"
							type="text"
							inputmode="decimal"
							bind:value={fFee}
							oninput={onFeeInput}
							data-testid="dunning-form-fee"
							class={feeError ? 'w-32 border-destructive' : 'w-32'}
							aria-invalid={!!feeError}
							aria-describedby={feeError ? `${uid}-fee-error` : undefined}
						/>
						<!-- Story 48-10 (D2 ; revue P1, B3) : le refus des frais SOUS LE CHAMP, hors du
						     bloc commun (qui ne désigne pas le champ). -->
						{#if feeError}
							<p
								id="{uid}-fee-error"
								class="mt-1 max-w-xs text-xs text-error"
								role="alert"
								data-testid="dunning-form-fee-error"
							>
								{feeError}
							</p>
						{/if}
					</div>
					<div class="flex gap-2">
						<Button onclick={submitForm} disabled={submitting} data-testid="dunning-form-submit">{i18nMsg('dunning-form-submit', 'Enregistrer')}</Button>
						<Button variant="outline" onclick={closeForm}>{i18nMsg('dunning-form-cancel', 'Annuler')}</Button>
					</div>
				</div>
				{#if formError}<p class="mt-2 text-sm text-error" data-testid="dunning-form-error" role="alert">{formError}</p>{/if}
			</section>
		{/if}

		<!-- Confirmation de suppression -->
		{#if confirmDelete}
			<section class="rounded-lg border border-error/40 bg-error/5 p-6 shadow-sm" data-testid="dunning-level-delete-confirm">
				<p class="text-sm">{i18nMsg('dunning-delete-confirm-body', 'Supprimer ce niveau de rappel ? Les niveaux suivants seront renumérotés.')}</p>
				{#if blockedHere}
					<!-- fix-2071 (#2071) : refus gardé visible ; seuls les nombres non nuls sont nommés. -->
					<div bind:this={blockedBox} tabindex="-1" class="mt-3 rounded border border-error/40 bg-white p-3 text-sm text-error" role="group" aria-labelledby="dunning-delete-blocked-message" data-testid="dunning-level-delete-blocked">
						<p id="dunning-delete-blocked-message">{blockedHere.message}</p>
						{#if blockedHere.templates > 0 || blockedHere.invoices > 0}
							<p class="mt-1">
								{#if blockedHere.templates > 0}{i18nMsg('dunning-delete-blocked-templates', 'Modèle(s) d’e-mail en cause : { $count }.', { count: blockedHere.templates })}{/if}
								{#if blockedHere.invoices > 0}{' '}{i18nMsg('dunning-delete-blocked-invoices', 'Facture(s) impayée(s) en cause : { $count }.', { count: blockedHere.invoices })}{/if}
							</p>
						{/if}
					</div>
				{/if}
				<div class="mt-3 flex gap-2">
					<Button variant="destructive" onclick={doDelete} disabled={submitting || blockedHere !== null} data-testid="dunning-level-delete-submit">{i18nMsg('dunning-delete-confirm-action', 'Supprimer')}</Button>
					<Button variant="outline" onclick={cancelDelete}>{i18nMsg('dunning-form-cancel', 'Annuler')}</Button>
				</div>
			</section>
		{/if}
	{/if}
</div>
