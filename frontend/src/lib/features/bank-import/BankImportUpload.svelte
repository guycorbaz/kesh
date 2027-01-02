<!--
  Story 8-1b — Upload + preview + confirm dans un seul composant.

  Machine d'état (Story 27-3, #626) :
  - repos : aucun fichier retenu (`selectedFile` nul), zone de dépôt affichée ;
  - aperçu en cours (`isPreviewing`) : demandé par un dépôt (`previewReason`
    = 'drop'), un changement de profil ('profile') ou un refus 409 de la
    confirmation ('stale'). Pendant ce temps ni l'ancien aperçu, ni la zone de
    dépôt ne sont affichés ; les cases de confirmation sont remises à zéro. Chaque
    demande porte un numéro de séquence (`seq`, variable ordinaire) : seule la
    dernière pose son résultat, son erreur ou éteint l'indicateur ;
  - aperçu affiché (`preview`) : un INSTANTANÉ (fichier, compte, profil résolu,
    empreinte) est pris à sa réception ; la confirmation part de lui, jamais de
    l'état courant des sélecteurs ;
  - confirmation en cours (`isConfirming`) : sélecteurs et Annuler désactivés.
    Sur 409 BANK_IMPORT_PREVIEW_STALE, l'aperçu est recalculé depuis l'instantané
    et un avis neutre l'annonce ; l'utilisateur reconfirme ;
  - `reset()` (changement de compte, Annuler, succès) invalide la séquence et
    revient au repos.

  Story 8-3 — panneaux d'avertissement (duplicateFile, duplicateLines,
  invalidLines, encodingMismatch) et cases confirm associées ; KF #70 :
  BankProfileSelector, présélection du profil auto-détecté.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { previewBankImport, createBankImport } from './bank-import.api';
	import type {
		BankImportPreviewResponse,
		BankImportResponse,
	} from './bank-import.types';
	import type { BankProfile } from './bank-profile.types';
	import { listBankProfiles } from './bank-profile.api';
	import BankProfileSelector from './BankProfileSelector.svelte';
	import * as Table from '$lib/components/ui/table';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	// v0172-correctifs (#880) : dates en forme suisse, horodatage à l'heure de Zurich.
	import { formatSwissDate, formatSwissDateTime } from '$lib/features/reports/reports.api';
	import {
		bankAccountOptionLabel,
		type BankAccountOptionSource,
	} from '$lib/features/bank-accounts/format';
	import { withoutProviders, type ProviderSource } from '$lib/features/bank-accounts/provider';
	import { csvLineErrorLabel } from './csv-line-error-label';
	import type { InvalidLinesPayload, UnreadColumn } from './bank-import.types';

	type Props = {
		bankAccounts: Array<BankAccountOptionSource & ProviderSource & { id: number }>;
		onSuccess?: (imported: BankImportResponse) => void;
	};
	let { bankAccounts: allBankAccounts, onSuccess }: Props = $props();
	// Story 38-11d (AC-1) — un compte de prestataire (PayPal) n'importe pas de relevé
	// bancaire : le CSV bancaire refuse une devise étrangère et le CAMT n'a pas de compte
	// PayPal. Son relevé s'importe par la page du prestataire.
	const bankAccounts = $derived(withoutProviders(allBankAccounts));

	/** Raison d'un aperçu : elle choisit le texte de l'indicateur (AC2). */
	type PreviewReason = 'drop' | 'profile' | 'stale';

	/**
	 * Ce que la confirmation envoie : l'aperçu AFFICHÉ, pas l'état des
	 * sélecteurs (Story 27-3, AC5). `bankProfileId` est le profil RÉSOLU par
	 * l'aperçu (absent pour un CAMT, dont l'aperçu ignore le profil).
	 */
	type PreviewSnapshot = {
		file: File;
		accountId: number;
		bankProfileId: number | undefined;
		fingerprint: string;
	};

	let selectedAccountId = $state<number | null>(null);
	// Story 34-11a1 (#972, AC-6) — un compte sans IBAN n'accepte que le CSV : le
	// relevé CAMT se choisit par l'IBAN (le serveur le refuse en 422
	// BANK_IMPORT_CAMT_NEEDS_IBAN). Vrai tant qu'aucun compte n'est choisi.
	const camtAllowed = $derived(
		bankAccounts.find((a) => a.id === selectedAccountId)?.iban !== null,
	);
	let selectedFile = $state<File | null>(null);
	let preview = $state<BankImportPreviewResponse | null>(null);
	let confirmBalanceMismatch = $state(false);
	let confirmDuplicateFile = $state(false);
	let confirmDuplicateLines = $state<'skip' | 'import'>('skip');
	let confirmPartialImport = $state(false);
	let confirmEncodingMismatch = $state(false);
	let bankProfileId = $state<number | null>(null);
	let availableProfiles = $state<BankProfile[]>([]);
	let isPreviewing = $state(false);
	let isConfirming = $state(false);
	let previewReason = $state<PreviewReason>('drop');
	// Avis « le profil, le fichier ou le compte a changé » (AC9). Effacé en
	// trois sites : `reset()`, `runPreview` hors 'stale', `handleConfirm`.
	let showRecomputedNotice = $state(false);
	/** #2372 — opérations écartées par l'import qui vient de réussir ; 0 = aucun avis. */
	let setAsideDone = $state(0);
	let setAsideDoneCamt = $state(false);

	function isCamt(sourceFormat: string): boolean {
		return sourceFormat.startsWith('CAMT');
	}

	/** L'état d'une écriture CAMT.053 (`Sts`) ; un mot propre à la banque reste tel quel. */
	function entryStatus(state: string): string {
		switch (state) {
			case 'PDNG':
				return i18nMsg('bank-import-entry-status-pending', 'En attente');
			case 'INFO':
				return i18nMsg('bank-import-entry-status-info', 'Pour information');
			case 'FUTR':
				return i18nMsg('bank-import-entry-status-future', 'À venir');
			default:
				return state;
		}
	}
	let errorCode = $state<string | null>(null);
	let errorMessage = $state<string | null>(null);
	// Story 26-1 (#620) — lignes du refus `BANK_CSV_AMOUNT_SIGN_MISMATCH`
	// (même forme que `warnings.invalidLines`). Posé et effacé avec `errorCode`.
	let errorDetails = $state<InvalidLinesPayload | null>(null);
	let dragActive = $state(false);
	// Instantané de l'aperçu affiché — lu par la seule confirmation, jamais
	// rendu : variable ordinaire.
	let snapshot: PreviewSnapshot | null = null;
	// Numéro de la dernière demande d'aperçu. Variable ORDINAIRE, jamais un
	// `$state` : `reset()` l'incrémente depuis le `$effect` du compte, qui
	// dépendrait sinon de lui (AC3).
	let seq = 0;
	// Numéro de la dernière relecture des profils (variable ordinaire, cf. `seq`).
	let profilesSeq = 0;

	/** Lignes du refus de signe, si `details` en porte (sinon `null`). */
	function signRefusalDetails(err: { code: string; details?: Record<string, unknown> }): InvalidLinesPayload | null {
		if (err.code !== 'BANK_CSV_AMOUNT_SIGN_MISMATCH' || !err.details) return null;
		const d = err.details;
		if (!Array.isArray(d.lines)) return null;
		return {
			lines: d.lines as InvalidLinesPayload['lines'],
			totalErrors: typeof d.totalErrors === 'number' ? d.totalErrors : d.lines.length,
			truncated: d.truncated === true,
		};
	}

	/**
	 * Charge la liste des profils du sélecteur. Appelée au montage et après un
	 * `409 BANK_IMPORT_PREVIEW_STALE` (revue de code P1, B-1, C-27-3-51) : le
	 * profil a pu être renommé, supprimé ou créé ailleurs. En cas d'échec, la
	 * liste en place est gardée (vide au montage) : un rafraîchissement raté ne
	 * doit pas faire disparaître le sélecteur.
	 *
	 * Si le profil choisi n'est plus dans la liste relue (supprimé ailleurs), le
	 * choix revient à l'auto-détection (revue de code P2, M1, C-27-3-57) : sans
	 * quoi le sélecteur afficherait « Auto-détection » pendant qu'un nouveau
	 * dépôt partirait avec l'id supprimé (404), et une liste vide masquerait le
	 * sélecteur sans issue. Le recalcul déjà en vol garde son propre profil, et
	 * son erreur s'affiche. Seule la dernière relecture pose son résultat (L4).
	 */
	async function loadProfiles(): Promise<void> {
		const mySeq = ++profilesSeq;
		try {
			const list = await listBankProfiles(1, 50);
			if (mySeq !== profilesSeq) return;
			availableProfiles = list.items;
			if (bankProfileId !== null && !list.items.some((p) => p.id === bankProfileId)) {
				bankProfileId = null;
			}
		} catch {
			// liste en place gardée
		}
	}

	onMount(loadProfiles);

	let lastSeenAccountId: number | null = null;
	$effect(() => {
		if (lastSeenAccountId !== null && lastSeenAccountId !== selectedAccountId) {
			reset();
		}
		lastSeenAccountId = selectedAccountId;
	});

	/**
	 * Remet les cases et le choix des doublons à leur état initial. Les
	 * avertissements d'un nouvel aperçu ne sont pas ceux de l'ancien (F1 Pass 3,
	 * étendu au recalcul par la Story 27-3) : une case cochée sur l'ancien
	 * n'autorise rien sur le nouveau.
	 */
	function resetConfirmations(): void {
		confirmBalanceMismatch = false;
		confirmDuplicateFile = false;
		confirmDuplicateLines = 'skip';
		confirmPartialImport = false;
		confirmEncodingMismatch = false;
	}

	function clearError(): void {
		errorCode = null;
		errorMessage = null;
		errorDetails = null;
	}

	/** Pose l'erreur d'une requête (aperçu ou confirmation). */
	function setError(err: unknown): void {
		if (isApiError(err)) {
			errorCode = err.code;
			errorMessage = err.message;
			// Le refus de signe peut arriver à l'aperçu comme à la confirmation.
			errorDetails = signRefusalDetails(err);
		} else {
			errorCode = 'UNKNOWN_ERROR';
			errorMessage = i18nMsg('error-unexpected', 'Erreur inattendue.');
			errorDetails = null;
		}
	}

	function reset(): void {
		// Invalide l'aperçu en vol : sa réponse ne pourra plus éteindre
		// l'indicateur, c'est donc ici qu'il s'éteint (AC3).
		seq += 1;
		selectedFile = null;
		preview = null;
		snapshot = null;
		resetConfirmations();
		clearError();
		isPreviewing = false;
		// Défensif : pendant une confirmation, compte et Annuler sont désactivés,
		// et le succès éteint déjà `isConfirming` dans son `finally` (C-27-3-38).
		isConfirming = false;
		showRecomputedNotice = false;
		setAsideDone = 0;
	}

	/**
	 * Calcule l'aperçu de `file` sur `accountId` avec `profileId` (null =
	 * auto-détection). Seule la dernière demande pose son résultat (AC3).
	 */
	async function runPreview(
		file: File,
		accountId: number,
		profileId: number | null,
		reason: PreviewReason,
	): Promise<void> {
		const mySeq = ++seq;
		previewReason = reason;
		setAsideDone = 0;
		if (reason !== 'stale') showRecomputedNotice = false;
		resetConfirmations();
		selectedFile = file;
		preview = null;
		snapshot = null;
		clearError();
		isPreviewing = true;
		try {
			const result = await previewBankImport(file, accountId, {
				bankProfileId: profileId ?? undefined,
			});
			if (mySeq !== seq) return;
			preview = result;
			snapshot = {
				file,
				accountId,
				bankProfileId: result.csvProfileMatch?.profileId ?? undefined,
				fingerprint: result.previewFingerprint,
			};
			// Présélectionne le profil auto-détecté (KF #70) — affectation
			// programmatique : elle ne relance pas l'aperçu (AC4).
			if (
				profileId === null &&
				result.csvProfileMatch?.autoMatched &&
				result.csvProfileMatch?.profileId
			) {
				bankProfileId = result.csvProfileMatch.profileId;
			}
		} catch (err) {
			if (mySeq !== seq) return;
			setError(err);
			preview = null;
		} finally {
			if (mySeq === seq) isPreviewing = false;
		}
	}

	async function handleFileSelect(file: File): Promise<void> {
		if (!selectedAccountId) {
			errorCode = 'BANK_ACCOUNT_REQUIRED';
			errorMessage = i18nMsg(
				'bank-import-errors-bank-account-required',
				"Sélectionnez d'abord un compte bancaire.",
			);
			errorDetails = null;
			return;
		}
		await runPreview(file, selectedAccountId, bankProfileId, 'drop');
	}

	/**
	 * Geste de l'utilisateur sur le sélecteur de profil (AC1, AC1-bis) : avec un
	 * fichier retenu, l'aperçu est recalculé — aussi après un aperçu en échec.
	 * Jamais un `$effect` sur `bankProfileId` : la présélection (AC4) n'est pas
	 * un geste.
	 */
	function handleProfileChange(id: number | null): void {
		bankProfileId = id;
		if (selectedFile && selectedAccountId) {
			void runPreview(selectedFile, selectedAccountId, id, 'profile');
		}
	}

	async function handleConfirm(): Promise<void> {
		// L3 (Pass 1 review 8-3) — la garde anti-IDOR qui comparait l'IBAN de
		// l'aperçu au compte choisi n'a pas lieu d'être : la confirmation part de
		// l'instantané de l'aperçu affiché (Story 27-3), et le serveur compare
		// l'empreinte de cet aperçu à ses propres entrées. Ne pas la restaurer
		// par réflexe.
		if (!snapshot || !preview) return;
		const snap = snapshot;
		showRecomputedNotice = false;
		isConfirming = true;
		clearError();
		try {
			const result = await createBankImport(snap.file, snap.accountId, {
				confirmBalanceMismatch,
				bankProfileId: snap.bankProfileId,
				confirmEncodingMismatch,
				confirmDuplicateFile,
				confirmDuplicateLines,
				confirmPartialImport,
				previewFingerprint: snap.fingerprint,
			});
			onSuccess?.(result);
			reset();
			setAsideDone = result.setAsideCount ?? 0;
			setAsideDoneCamt = isCamt(result.sourceFormat ?? '');
		} catch (err) {
			if (isApiError(err) && err.code === 'BANK_IMPORT_PREVIEW_STALE') {
				// Le profil, le fichier ou le compte a changé : recalcul depuis
				// l'instantané, sans nouvelle confirmation automatique (AC9).
				// `isConfirming` s'éteint AVANT la relance, non attendue : pendant
				// le recalcul, les sélecteurs sont actifs (C-27-3-33).
				isConfirming = false;
				showRecomputedNotice = true;
				void runPreview(snap.file, snap.accountId, snap.bankProfileId ?? null, 'stale');
				// Le sélecteur relit les profils : un profil renommé ou supprimé
				// ailleurs n'y garde pas son ancien nom (B-1, C-27-3-51).
				void loadProfiles();
			} else {
				setError(err);
			}
		} finally {
			isConfirming = false;
		}
	}

	function handleDragOver(event: DragEvent): void {
		event.preventDefault();
		dragActive = true;
	}
	function handleDragLeave(): void {
		dragActive = false;
	}
	function handleDrop(event: DragEvent): void {
		event.preventDefault();
		dragActive = false;
		const file = event.dataTransfer?.files?.[0];
		if (file) {
			void handleFileSelect(file);
		}
	}
	function handleFileInput(event: Event): void {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		// Story 27-3 (AC16) : vider la valeur, sans quoi re-choisir le même
		// fichier n'émet pas `change` (le `File` est déjà capturé).
		input.value = '';
		if (file) {
			void handleFileSelect(file);
		}
	}

	// Helper : confirm-button disabled if any required confirm checkbox is unticked.
	function buttonDisabled(p: BankImportPreviewResponse): boolean {
		const w = p.warnings;
		if (w.balanceMismatch && !confirmBalanceMismatch) return true;
		if (w.duplicateFile && !confirmDuplicateFile) return true;
		if (w.invalidLines && !confirmPartialImport) return true;
		if (w.encodingMismatch && !confirmEncodingMismatch) return true;
		// L2 (Pass 1 review) — `unsupportedCurrency` est un blocage absolu
		// côté backend (422 sans flag override). Désactiver le bouton ici
		// évite l'aller-retour 422 et le faux affordance.
		if (w.unsupportedCurrency) return true;
		// #2372 — tout est écarté : rien à importer. Un CAMT.053 garde ses soldes, sans transaction.
		if (w.setAsideRows && p.transactions.length === 0 && !isCamt(p.sourceFormat)) return true;
		return false;
	}
</script>

{#snippet profileLink(testId: string, profileId: number | undefined)}
	{#if profileId}
		<a
			class="mt-2 inline-block text-sm text-primary underline"
			data-testid="{testId}-profile"
			href="/bank-import/profiles/{profileId}"
		>
			{i18nMsg('bank-import-warnings-open-profile', 'Ouvrir le profil')}
		</a>
	{/if}
{/snippet}

<!-- Un lien vers chacun des imports où se trouvent les lignes déjà enregistrées, dans un
     nouvel onglet : l'aperçu en cours reste. -->
{#snippet existingImports(ids: (number | undefined)[])}
	{#each new Set(ids.flatMap((id) => id ?? [])) as id (id)}
		<a
			class="mr-4 text-primary underline"
			href="/bank-import/{id}"
			target="_blank"
			rel="noopener"
			data-testid="existing-import-link"
		>
			{i18nMsg('bank-import-warnings-set-aside-existing-import', "Ouvrir l'import n° { $id }", { id })}
		</a>
	{/each}
{/snippet}

<!-- Des colonnes que le profil ne lit pas : le panneau les nomme et mène au profil. -->
{#snippet unreadColumns(
	testId: string,
	message: string,
	columns: UnreadColumn[] | undefined,
	profileId: number | undefined,
)}
	{#if columns?.length}
		<div class="mt-4 rounded border border-warning bg-warning-soft p-3" data-testid={testId}>
			<p class="font-medium">{message}</p>
			<ul class="mt-2 list-disc pl-5 text-sm">
				{#each columns as column (column.index)}
					<li>
						{i18nMsg('bank-import-warnings-unread-fee-column', '{ $title } (colonne { $index })', {
							title: isolateName(column.title),
							index: column.index,
						})}
					</li>
				{/each}
			</ul>
			{@render profileLink(testId, profileId)}
		</div>
	{/if}
{/snippet}

<section data-testid="bank-import-upload">
	<label class="block text-sm font-medium" for="bank-account-select">
		{i18nMsg('bank-import-labels-bank-account-selector', 'Compte bancaire cible')}
	</label>
	<select
		id="bank-account-select"
		data-testid="bank-account-select"
		bind:value={selectedAccountId}
		disabled={isConfirming}
		class="mt-1 block w-full rounded border-border bg-surface p-2 text-text"
	>
		<option value={null}>— {i18nMsg('bank-import-labels-bank-account-placeholder', 'Sélectionner un compte')} —</option>
		{#each bankAccounts as account (account.id)}
			<!-- Story 26-2b (C-26-2-26) : « UBS (CH…) » sans description, comme avant. -->
			<option value={account.id}>{bankAccountOptionLabel(account, 'parens')}</option>
		{/each}
	</select>

	{#if availableProfiles.length > 0}
		<div class="mt-4">
			<BankProfileSelector
				profiles={availableProfiles}
				autoMatchedId={preview?.csvProfileMatch?.autoMatched
					? preview.csvProfileMatch.profileId
					: null}
				value={bankProfileId}
				disabled={isConfirming}
				onChange={handleProfileChange}
			/>
		</div>
	{/if}

	{#if !preview && !isPreviewing}
		<div
			data-testid="bank-import-drop-zone"
			role="button"
			tabindex="0"
			aria-label={camtAllowed
				? i18nMsg(
						'bank-import-labels-drop-zone',
						'Glissez votre fichier CAMT.053 ou CSV ici ou cliquez pour parcourir',
					)
				: i18nMsg(
						'bank-import-labels-drop-zone-csv-only',
						"Ce compte n'a pas d'IBAN : glissez un fichier CSV ici ou cliquez pour parcourir",
					)}
			class="mt-4 flex h-48 cursor-pointer items-center justify-center rounded border-2 border-dashed p-4 transition-colors"
			class:border-border={!dragActive}
			class:border-primary={dragActive}
			ondragover={handleDragOver}
			ondragleave={handleDragLeave}
			ondrop={handleDrop}
			onclick={() => document.getElementById('bank-import-file-input')?.click()}
			onkeydown={(e) => {
				if (e.key === 'Enter' || e.key === ' ') {
					document.getElementById('bank-import-file-input')?.click();
				}
			}}
		>
			<input
				id="bank-import-file-input"
				data-testid="bank-import-file-input"
				type="file"
				accept={camtAllowed ? '.xml,application/xml,.csv,text/csv,.txt' : '.csv,text/csv,.txt'}
				class="hidden"
				onchange={handleFileInput}
				disabled={!selectedAccountId}
			/>
			<p class="text-text-muted" data-testid="bank-import-drop-zone-text">
				{#if camtAllowed}
					{i18nMsg(
						'bank-import-labels-drop-zone',
						'Glissez votre fichier CAMT.053 ou CSV ici ou cliquez pour parcourir',
					)}
				{:else}
					{i18nMsg(
						'bank-import-labels-drop-zone-csv-only',
						"Ce compte n'a pas d'IBAN : glissez un fichier CSV ici ou cliquez pour parcourir",
					)}
				{/if}
			</p>
		</div>
		<p class="mt-2 text-xs text-text-muted">
			<a href="/bank-import/profiles" data-testid="bank-import-profiles-link" class="underline">
				{i18nMsg('bank-import-profile-labels-page-title', 'Profils bancaires CSV')}
			</a>
		</p>
	{/if}

	{#if isPreviewing || isConfirming}
		<!-- Story 27-3 (AC2) : la confirmation d'abord, puis la raison de l'aperçu
		     (`previewReason` garde sa valeur après l'aperçu, C-27-3-45). -->
		<p class="mt-4 text-text-muted" data-testid="bank-import-loading" role="status">
			{isConfirming || previewReason === 'drop'
				? i18nMsg('common-loading', 'Chargement…')
				: i18nMsg('bank-import-labels-preview-recomputing', 'Recalcul de la prévisualisation…')}
		</p>
	{/if}

	{#if setAsideDone > 0}
		<!-- #2372 : le compte rendu de l'import qui vient de réussir. -->
		<p
			class="mt-4 rounded border border-border p-3"
			data-testid="bank-import-set-aside-done"
			role="status"
		>
			{#if setAsideDoneCamt}
				{setAsideDone === 1
					? i18nMsg(
							'bank-import-not-booked-done-one',
							"Import enregistré. { $count } écriture non comptabilisée n'a pas été importée.",
							{ count: 1 },
						)
					: i18nMsg(
							'bank-import-not-booked-done-other',
							"Import enregistré. { $count } écritures non comptabilisées n'ont pas été importées.",
							{ count: setAsideDone },
						)}
			{:else}
				{setAsideDone === 1
					? i18nMsg(
							'bank-import-set-aside-done-one',
							"Import enregistré. { $count } opération annulée, refusée ou en attente n'a pas été importée.",
							{ count: 1 },
						)
					: i18nMsg(
							'bank-import-set-aside-done-other',
							"Import enregistré. { $count } opérations annulées, refusées ou en attente n'ont pas été importées.",
							{ count: setAsideDone },
						)}
			{/if}
		</p>
	{/if}

	{#if showRecomputedNotice}
		<!-- Story 27-3 (AC9) : hors du bloc de l'aperçu, pour rester visible si le
		     recalcul échoue. Neutre : l'écran ne sait pas ce qui a changé. -->
		<p
			class="mt-4 rounded border border-warning bg-warning-soft p-3"
			data-testid="bank-import-preview-recomputed"
			role="status"
		>
			{i18nMsg(
				'bank-import-labels-preview-recomputed',
				'Le profil, le fichier ou le compte a changé depuis la prévisualisation : Kesh la recalcule. Vérifiez le résultat avant de confirmer.',
			)}
		</p>
	{/if}

	{#if errorMessage}
		<div
			class="mt-4 rounded border border-error bg-error-soft p-3"
			data-testid="bank-import-error"
			data-error-code={errorCode}
			role="alert"
		>
			<p class="text-error">{errorMessage}</p>
			{#if errorDetails}
				<!-- Story 26-1 (#620) : les lignes du refus de signe. Aucune case
				     de confirmation : ce refus n'est pas confirmable. -->
				{#if errorDetails.truncated}
					<p class="mt-2 text-sm text-text-muted">
						{i18nMsg(
							'bank-import-warnings-invalid-lines-truncated',
							'Premières 100 erreurs affichées (cap atteint).',
						)}
					</p>
				{/if}
				<div class="mt-2 max-h-64 overflow-y-auto">
					<table class="w-full table-auto text-sm">
						<thead>
							<tr>
								<th class="pr-4 text-left">{i18nMsg('bank-import-labels-col-line', 'Ligne')}</th>
								<th class="pr-4 text-left">{i18nMsg('bank-import-labels-col-code', 'Code')}</th>
								<th class="text-left">{i18nMsg('bank-import-labels-col-value', 'Valeur')}</th>
							</tr>
						</thead>
						<tbody>
							{#each errorDetails.lines as line, i (i)}
								<tr data-testid="bank-import-error-line">
									<td class="pr-4">{line.line}</td>
									<td class="pr-4">
										<code>{line.code}</code>
										<span data-testid="bank-import-error-line-message">{csvLineErrorLabel(line.code)}</span>
									</td>
									<td>{line.value ?? '—'}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</div>
	{/if}

	{#if preview}
		<div class="mt-6" data-testid="bank-import-preview">
			<h2 class="text-lg font-semibold">
				{i18nMsg('bank-import-labels-preview-title', 'Prévisualisation')}
			</h2>
			<dl class="mt-2 grid grid-cols-2 gap-2 text-sm">
				<dt>{i18nMsg('bank-import-labels-iban', 'IBAN')}</dt>
				<!-- Story 34-11a1 (#972) — un compte sans IBAN : un tiret plutôt qu'une case vide
				     (Svelte rend `null` en chaîne vide). -->
				<dd data-testid="preview-iban">{preview.selectedStatement.accountIban ?? '—'}</dd>
				<dt>{i18nMsg('bank-import-labels-period', 'Période')}</dt>
				<dd>
					<!-- Sans transaction lue, un CSV n'a pas de période (#2372) ; un CAMT.053 dit la sienne. -->
					{#if preview.transactions.length === 0 && !isCamt(preview.sourceFormat)}
						—
					{:else}
						{formatSwissDate(preview.selectedStatement.periodFrom)} → {formatSwissDate(
							preview.selectedStatement.periodTo,
						)}
					{/if}
				</dd>
				<dt>{i18nMsg('bank-import-labels-currency', 'Devise')}</dt>
				<dd>{preview.selectedStatement.currency}</dd>
				<dt>{i18nMsg('bank-import-labels-opening-balance', 'Solde ouverture')}</dt>
				<dd>{preview.selectedStatement.openingBalance ?? '—'}</dd>
				<dt>{i18nMsg('bank-import-labels-closing-balance', 'Solde clôture')}</dt>
				<dd>{preview.selectedStatement.closingBalance ?? '—'}</dd>
				<dt>{i18nMsg('bank-import-labels-transaction-count', 'Nombre de transactions')}</dt>
				<dd data-testid="preview-tx-count">{preview.transactions.length}</dd>
			</dl>

			<!-- Story 8-3 — panneau duplicate file -->
			{#if preview.warnings.duplicateFile}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-duplicate-file"
				>
					<p class="font-medium">
						{i18nMsg(
							'bank-import-warnings-duplicate-file',
							'Ce fichier a déjà été importé.',
						)}
					</p>
					<p class="text-sm text-text-muted">
						<a
							href="/bank-import/{preview.warnings.duplicateFile.existingImportId}"
							target="_blank"
							rel="noopener"
							data-testid="warning-duplicate-file-existing-link"
							class="underline"
						>
							{isolateName(preview.warnings.duplicateFile.existingFilename)}
						</a>
						— {formatSwissDateTime(preview.warnings.duplicateFile.existingImportedAt)}
					</p>
					<label class="mt-2 flex items-center gap-2 text-sm">
						<input
							type="checkbox"
							data-testid="confirm-duplicate-file"
							bind:checked={confirmDuplicateFile}
						/>
						{i18nMsg(
							'bank-import-labels-confirm-duplicate-file',
							'Importer malgré le fichier déjà importé',
						)}
					</label>
				</div>
			{/if}

			<!-- Story 8-3 — panneau duplicate lines -->
			{#if preview.warnings.duplicateLines.length > 0}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-duplicate-lines"
				>
					<p class="font-medium">
						{preview.warnings.duplicateLines.length}
						{i18nMsg(
							'bank-import-warnings-duplicate-lines-summary',
							'transactions chevauchent un import précédent.',
						)}
					</p>
					<table class="mt-2 w-full table-auto text-sm">
						<thead>
							<tr>
								<th class="pr-4 text-left">{i18nMsg('bank-import-labels-duplicate-col-index', 'Ligne')}</th>
								<th class="pr-4 text-left">{i18nMsg('bank-import-labels-duplicate-col-existing-id', 'ID existant')}</th>
								<th class="text-left">{i18nMsg('bank-import-labels-duplicate-col-key', 'Clé')}</th>
							</tr>
						</thead>
						<tbody>
							{#each preview.warnings.duplicateLines as dup (dup.newIndex)}
								<tr data-testid="warning-duplicate-lines-row">
									<td class="pr-4">{dup.newIndex + 1}</td>
									<td class="pr-4">{dup.existingTransactionId}</td>
									<td>
										<code>{dup.key}</code>
										{#if dup.previousReading}
											<span class="block" data-testid="previous-reading">
												{dup.previousReading.lineCount === 1
													? i18nMsg('bank-import-labels-previous-reading-one', 'Déjà dans Kesh : { $count } ligne, { $amount }', {
															count: 1,
															amount: dup.previousReading.amount,
														})
													: i18nMsg('bank-import-labels-previous-reading-other', 'Déjà dans Kesh : { $count } lignes, { $amount } au total', {
															count: dup.previousReading.lineCount,
															amount: dup.previousReading.amount,
														})}
											</span>
										{/if}
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
					<p class="mt-2 text-sm">
						{@render existingImports(preview.warnings.duplicateLines.map((d) => d.existingImportId))}
					</p>
					{#if preview.warnings.duplicateLines.some((d) => d.previousReading)}
						<p class="mt-2 text-sm" data-testid="warning-previous-reading">
							{i18nMsg(
								'bank-import-warnings-previous-reading',
								"Une version antérieure de Kesh a importé certaines de ces opérations avec un autre montant ou un autre découpage. « Importer quand même » les compterait deux fois. Pour les corriger, il faut souvent refaire plusieurs imports : lisez d'abord le manuel, « Supprimer un import ».",
							)}
						</p>
					{/if}
					<fieldset class="mt-2">
						<legend class="text-sm font-medium">
							{i18nMsg(
								'bank-import-labels-confirm-duplicate-lines',
								'Comportement face aux doublons',
							)}
						</legend>
						<label class="flex items-center gap-2 text-sm">
							<input
								type="radio"
								name="confirm-duplicate-lines"
								value="skip"
								data-testid="confirm-duplicate-lines-skip"
								bind:group={confirmDuplicateLines}
							/>
							{i18nMsg(
								'bank-import-labels-confirm-duplicate-lines-skip',
								'Ignorer les doublons (par défaut)',
							)}
						</label>
						<label class="flex items-center gap-2 text-sm">
							<input
								type="radio"
								name="confirm-duplicate-lines"
								value="import"
								data-testid="confirm-duplicate-lines-import"
								bind:group={confirmDuplicateLines}
							/>
							{i18nMsg(
								'bank-import-labels-confirm-duplicate-lines-import',
								'Importer quand même',
							)}
						</label>
					</fieldset>
				</div>
			{/if}

			<!-- #2371 : colonnes de frais que le profil ne lit pas. Avertit, sans choix. -->
			{@render unreadColumns(
				'warning-unread-fee-columns',
				i18nMsg(
					'bank-import-warnings-unread-fee-columns',
					"Le fichier semble donner des frais que le profil ne lit pas : ils ne seront pas importés. S'ils ne sont pas déjà compris dans les montants, réglez la colonne Frais du profil avant d'importer.",
				),
				preview.warnings.unreadFeeColumns,
				preview.csvProfileMatch?.profileId,
			)}

			<!-- #2371 : des frais tous négatifs entrent sur le compte. Avertit, sans choix. -->
			{#if preview.warnings.allFeesNegative}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-all-fees-negative"
				>
					<p class="font-medium">
						{i18nMsg(
							'bank-import-warnings-all-fees-negative',
							"Tous les frais du fichier sont négatifs : Kesh les prend pour des remboursements, qui entrent sur le compte. Si votre banque écrit ainsi des frais payés, videz la colonne Frais du profil avant d'importer, puis saisissez ces frais vous-même. L'aperçu signalera alors cette colonne : n'en tenez pas compte.",
						)}
					</p>
					{@render profileLink('warning-all-fees-negative', preview.csvProfileMatch?.profileId)}
				</div>
			{/if}

			<!-- #2372 : de même pour une colonne d'état. -->
			{@render unreadColumns(
				'warning-unread-state-columns',
				i18nMsg(
					'bank-import-warnings-unread-state-columns',
					"La colonne ci-dessous semble dire l'état des opérations, et certaines y sont annulées, refusées ou en attente. Le profil ne la lit pas comme un état : Kesh ne les écartera pas. Réglez la colonne État du profil avant d'importer.",
				),
				preview.warnings.unreadStateColumns,
				preview.csvProfileMatch?.profileId,
			)}

			<!-- Story 33-2 (#915, C-e332-4) — lignes qui ressemblent à une ligne déjà
			     importée sans en porter les textes. Informatif : elles s'importent, sans
			     choix, et le panneau ne désactive pas « Confirmer l'import ». -->
			{#if preview.warnings.uncertainLegacyLines.length > 0}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-uncertain-legacy-lines"
				>
					<p class="font-medium">
						{preview.warnings.uncertainLegacyLines.length === 1
							? i18nMsg(
									'bank-import-warnings-uncertain-legacy-lines-summary-one',
									"{ $count } ligne ressemble à une ligne déjà importée du même jour, sans que Kesh puisse dire si c'est la même. Kesh l'importe. Comparez-les : si la banque n'a fait qu'un mouvement, rejetez la ligne en trop dans « Réconciliation ».",
									{ count: 1 },
								)
							: i18nMsg(
									'bank-import-warnings-uncertain-legacy-lines-summary-other',
									"{ $count } lignes ressemblent à une ligne déjà importée du même jour, sans que Kesh puisse dire si c'est la même. Kesh les importe. Comparez-les : si la banque n'a fait qu'un mouvement, rejetez la ligne en trop dans « Réconciliation ».",
									{ count: preview.warnings.uncertainLegacyLines.length },
								)}
					</p>
					<table class="mt-2 w-full table-auto text-sm">
						<thead>
							<tr>
								<th class="pr-4 text-left">{i18nMsg('bank-import-labels-uncertain-col-index', 'Ligne')}</th>
								<th class="pr-4 text-left">{i18nMsg('bank-import-labels-tx-col-date', 'Date')}</th>
								<th class="pr-4 text-left">{i18nMsg('bank-import-labels-tx-col-amount', 'Montant')}</th>
								<th class="pr-4 text-left">{i18nMsg('bank-import-labels-tx-col-details', 'Détails')}</th>
								<th class="text-left">{i18nMsg('bank-import-labels-uncertain-col-existing-id', 'ID existant')}</th>
							</tr>
						</thead>
						<tbody>
							<!-- Le rang part de 1, et la ligne se dit par ce que l'écran en montre :
							     c'est elle que l'utilisateur doit retrouver dans la liste du compte. -->
							{#each preview.warnings.uncertainLegacyLines as line (line.newIndex)}
								{@const tx = preview.transactions[line.newIndex]}
								<tr data-testid="warning-uncertain-legacy-lines-row">
									<td class="pr-4">{line.newIndex + 1}</td>
									<td class="pr-4">{tx ? formatSwissDate(tx.bookingDate) : ''}</td>
									<td class="pr-4">{tx ? `${tx.amount} ${tx.currency}` : ''}</td>
									<td class="pr-4">{tx?.details ?? ''}</td>
									<td>{line.existingTransactionId}</td>
								</tr>
							{/each}
						</tbody>
					</table>
					<p class="mt-2 text-sm">
						{@render existingImports(
							preview.warnings.uncertainLegacyLines.map((l) => l.existingImportId),
						)}
					</p>
				</div>
			{/if}

			<!-- Story 8-3 — panneau invalid lines (CSV partial) -->
			{#if preview.warnings.invalidLines}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-invalid-lines"
				>
					<p class="font-medium">
						{preview.warnings.invalidLines.totalErrors}
						{i18nMsg(
							'bank-import-warnings-invalid-lines-summary',
							'lignes invalides détectées dans le CSV.',
						)}
					</p>
					{#if preview.warnings.invalidLines.truncated}
						<p class="text-sm text-text-muted">
							{i18nMsg(
								'bank-import-warnings-invalid-lines-truncated',
								'Premières 100 erreurs affichées (cap atteint).',
							)}
						</p>
					{/if}
					<div class="mt-2 max-h-64 overflow-y-auto">
						<table class="w-full table-auto text-sm">
							<thead>
								<tr>
									<th class="pr-4 text-left">{i18nMsg('bank-import-labels-col-line', 'Ligne')}</th>
									<th class="pr-4 text-left">{i18nMsg('bank-import-labels-col-code', 'Code')}</th>
									<th class="text-left">{i18nMsg('bank-import-labels-col-value', 'Valeur')}</th>
								</tr>
							</thead>
							<tbody>
								{#each preview.warnings.invalidLines.lines as line, i (i)}
									<tr data-testid="warning-invalid-lines-row">
										<td class="pr-4">{line.line}</td>
										<td class="pr-4">
											<code>{line.code}</code>
											<span data-testid="warning-invalid-lines-message">{csvLineErrorLabel(line.code)}</span>
										</td>
										<td>{line.value ?? '—'}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
					<label class="mt-2 flex items-center gap-2 text-sm">
						<input
							type="checkbox"
							data-testid="confirm-partial-import"
							bind:checked={confirmPartialImport}
						/>
						{i18nMsg(
							'bank-import-labels-confirm-partial-import',
							'Importer les lignes valides quand même',
						)}
					</label>
				</div>
			{/if}

			<!-- Story 8-2/8-3 — panneau encoding mismatch (KF #70) -->
			{#if preview.warnings.encodingMismatch}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-encoding-mismatch"
				>
					<p class="font-medium">
						{i18nMsg(
							'bank-import-warnings-encoding-mismatch',
							"L'encodage détecté diffère du profil.",
						)}
					</p>
					<p class="text-sm text-text-muted">
						{preview.warnings.encodingMismatch.profile} → {preview.warnings.encodingMismatch
							.detected}
					</p>
					<label class="mt-2 flex items-center gap-2 text-sm">
						<input
							type="checkbox"
							data-testid="confirm-encoding-mismatch"
							bind:checked={confirmEncodingMismatch}
						/>
						{i18nMsg(
							'bank-import-labels-confirm-encoding-mismatch',
							"Importer avec l'encodage détecté",
						)}
					</label>
				</div>
			{/if}

			<!-- 8-1b balance mismatch -->
			{#if preview.warnings.balanceMismatch}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-balance-mismatch"
				>
					<p class="font-medium">
						{i18nMsg(
							'bank-import-warnings-balance-mismatch',
							'Solde de clôture incohérent.',
						)}
					</p>
					<p class="text-sm text-text-muted">
						Δ = {preview.warnings.balanceMismatch.diff}
					</p>
					<label class="mt-2 flex items-center gap-2 text-sm">
						<input
							type="checkbox"
							data-testid="confirm-balance-mismatch"
							bind:checked={confirmBalanceMismatch}
						/>
						{i18nMsg(
							'bank-import-labels-confirm-balance-mismatch',
							"Importer malgré l'écart de solde",
						)}
					</label>
				</div>
			{/if}

			<!-- #2372 : opérations non exécutées, montrées et non importées. -->
			{#if preview.warnings.setAsideRows}
				{@const aside = preview.warnings.setAsideRows}
				{@const asideExistingRows = aside.rows.filter((r) => r.existingImportId)}
				{@const asideExisting = asideExistingRows.flatMap((r) => r.existingImportId ?? [])}
				<!-- Un groupe d'un CAMT.053 a plusieurs lignes et un seul rang : il compte pour une écriture. -->
				{@const asideExistingCount = isCamt(preview.sourceFormat)
					? new Set(asideExistingRows.map((r) => r.line)).size
					: asideExistingRows.length}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-set-aside-rows"
				>
					<p class="font-medium">
						{#if isCamt(preview.sourceFormat)}
							{aside.total === 1
								? i18nMsg(
										'bank-import-warnings-not-booked-one',
										"{ $count } écriture que la banque n'a pas comptabilisée ne sera pas importée. En attente, elle s'importera avec le relevé où la banque la comptabilise. Si vous avez déjà importé ce relevé, vérifiez qu'elle est dans Kesh.",
										{ count: 1 },
									)
								: i18nMsg(
										'bank-import-warnings-not-booked-other',
										"{ $count } écritures que la banque n'a pas comptabilisées ne seront pas importées. Celles en attente s'importeront avec le relevé où la banque les comptabilise. Si vous avez déjà importé ce relevé, vérifiez qu'elles sont dans Kesh.",
										{ count: aside.total },
									)}
						{:else}
							{aside.total === 1
								? i18nMsg(
										'bank-import-warnings-set-aside-one',
										"{ $count } opération annulée, refusée ou en attente ne sera pas importée. En attente, elle s'importera avec le relevé où la banque l'exécute. Si vous avez déjà importé ce relevé, vérifiez qu'elle est dans Kesh.",
										{ count: 1 },
									)
								: i18nMsg(
										'bank-import-warnings-set-aside-other',
										"{ $count } opérations annulées, refusées ou en attente ne seront pas importées. Celles en attente s'importeront avec le relevé où la banque les exécute. Si vous avez déjà importé ce relevé, vérifiez qu'elles sont dans Kesh.",
										{ count: aside.total },
									)}
						{/if}
					</p>
					{#if aside.truncated}
						<p class="mt-2 text-sm text-text-muted">
							{i18nMsg('bank-import-warnings-set-aside-truncated', 'Les { $count } premières sont affichées.', {
								count: isCamt(preview.sourceFormat)
									? new Set(aside.rows.map((r) => r.line)).size
									: aside.rows.length,
							})}
						</p>
					{/if}
					{#if asideExisting.length > 0}
						<div class="mt-2 text-sm" data-testid="warning-set-aside-existing">
							<p>
								{asideExistingCount === 1
									? i18nMsg(
											'bank-import-warnings-set-aside-existing-one',
											"{ $count } de ces opérations semble déjà dans Kesh : même date, même montant et, s'il y en a une, même référence. Kesh ne la retire pas. Ouvrez l'import qui la contient et vérifiez que c'est bien elle. Si la banque l'a annulée ou refusée, rejetez-la dans « Réconciliation ». Si elle est encore en attente, ne la rejetez pas. Ne supprimez pas l'import pour cela.",
											{ count: 1 },
										)
									: i18nMsg(
											'bank-import-warnings-set-aside-existing-other',
											"{ $count } de ces opérations semblent déjà dans Kesh : même date, même montant et, s'il y en a une, même référence. Kesh ne les retire pas. Ouvrez les imports qui les contiennent et vérifiez que ce sont bien elles. Rejetez dans « Réconciliation » celles que la banque a annulées ou refusées. Ne rejetez pas celles qui sont encore en attente. Ne supprimez pas les imports pour cela.",
											{ count: asideExistingCount },
										)}
							</p>
							{@render existingImports(asideExisting)}
						</div>
					{/if}
					<div class="mt-2 max-h-64 overflow-y-auto">
						<Table.Root>
							<Table.Header>
								<Table.Row>
									<Table.Head>
										{isCamt(preview.sourceFormat)
											? i18nMsg('bank-import-labels-col-entry', 'Écriture n°')
											: i18nMsg('bank-import-labels-col-line', 'Ligne')}
									</Table.Head>
									<Table.Head>{i18nMsg('bank-import-labels-col-state', 'État')}</Table.Head>
									<Table.Head>{i18nMsg('bank-import-labels-tx-col-date', 'Date')}</Table.Head>
									<Table.Head class="text-right">{i18nMsg('bank-import-labels-tx-col-amount', 'Montant')}</Table.Head>
									<Table.Head>{i18nMsg('bank-import-labels-tx-col-details', 'Détails')}</Table.Head>
								</Table.Row>
							</Table.Header>
							<Table.Body>
								{#each aside.rows as row, i (i)}
									<Table.Row data-testid="warning-set-aside-row">
										<Table.Cell>{row.line}</Table.Cell>
										<Table.Cell class="whitespace-normal">
											{isCamt(preview.sourceFormat) ? entryStatus(row.state) : row.state}
											{#if row.existingImportId}
												({i18nMsg('bank-import-labels-set-aside-existing', 'semble déjà importée')})
											{/if}
										</Table.Cell>
										<Table.Cell>{row.bookingDate ? formatSwissDate(row.bookingDate) : (row.date ?? '—')}</Table.Cell>
										<Table.Cell class="text-right">{row.amount ?? '—'}</Table.Cell>
										<Table.Cell class="whitespace-normal">{row.details}</Table.Cell>
									</Table.Row>
								{/each}
							</Table.Body>
						</Table.Root>
					</div>
				</div>
			{/if}

			<!-- 8-1b unsupported currency (read-only) -->
			{#if preview.warnings.unsupportedCurrency}
				<div
					class="mt-4 rounded border border-warning bg-warning-soft p-3"
					data-testid="warning-unsupported-currency"
				>
					<p>
						{i18nMsg(
							'bank-import-warnings-unsupported-currency',
							'Devise non supportée : seul le franc suisse (CHF) est pris en charge. Si ce compte est en francs, demandez à la banque un relevé en francs. Devise trouvée :',
						)}
						{preview.warnings.unsupportedCurrency.currency}
					</p>
				</div>
			{/if}

			<!-- Informational warnings (CSV multiple matches, auto-matched, etc.) -->
			<!-- M8 (Pass 1 review) — applique i18n via i18nMsg avec fallback sur
			     le code brut. Sans cette transformation, l'utilisateur voyait
			     `bank_csv_profile_auto_matched` en clair. La clé i18n suit le
			     pattern `bank-import-info-<snake_to_kebab(info)>`. -->
			{#if (preview.warnings.informational?.length ?? 0) > 0}
				<div class="mt-4 rounded border border-border p-3" data-testid="warning-informational">
					{#each preview.warnings.informational ?? [] as info (info)}
						<p class="text-sm" data-info-code={info}>
							{i18nMsg(`bank-import-info-${info.replace(/_/g, '-')}`, info)}
						</p>
					{/each}
				</div>
			{/if}

			{#if preview.ignoredStatements.length > 0}
				<div class="mt-4" data-testid="preview-ignored-statements">
					<p class="text-sm text-text-muted">
						{preview.ignoredStatements.length}
						{i18nMsg(
							'bank-import-labels-ignored-statements-summary',
							'statement(s) ignoré(s) (autres IBAN dans le fichier).',
						)}
					</p>
				</div>
			{/if}

			<table class="mt-4 w-full table-auto text-sm" data-testid="preview-tx-table">
				<thead>
					<tr>
						<th class="pr-4 text-left">{i18nMsg('bank-import-labels-tx-col-date', 'Date')}</th>
						<th class="pr-4 text-right">{i18nMsg('bank-import-labels-tx-col-amount', 'Montant')}</th>
						<th class="text-left">{i18nMsg('bank-import-labels-tx-col-details', 'Détails')}</th>
					</tr>
				</thead>
				<tbody>
					{#each preview.transactions as tx, i (i)}
						<tr data-testid="preview-tx-row">
							<td class="pr-4">{formatSwissDate(tx.bookingDate)}</td>
							<td class="pr-4 text-right">{tx.amount} {tx.currency}</td>
							<td>{tx.details}</td>
						</tr>
					{/each}
				</tbody>
			</table>

			<div class="mt-4 flex gap-2">
				<button
					type="button"
					data-testid="bank-import-confirm"
					class="rounded bg-primary px-4 py-2 text-white disabled:opacity-50"
					disabled={isConfirming || buttonDisabled(preview)}
					onclick={handleConfirm}
				>
					{i18nMsg('bank-import-labels-confirm-import', "Confirmer l'import")}
				</button>
				<!-- Story 27-3 (D15) : désactivé pendant la confirmation — Annuler
				     suivi d'un 409 aurait fait réapparaître l'aperçu. -->
				<button
					type="button"
					data-testid="bank-import-cancel"
					class="rounded border border-border px-4 py-2 disabled:opacity-50"
					disabled={isConfirming}
					onclick={reset}
				>
					{i18nMsg('bank-import-labels-cancel', 'Annuler')}
				</button>
			</div>
		</div>
	{/if}
</section>
