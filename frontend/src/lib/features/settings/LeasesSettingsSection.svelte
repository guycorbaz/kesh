<script lang="ts">
	/**
	 * Story 80-6, lot B (AC-12, AC-13, refs #223) — section « Loyers et baux » des Paramètres : la case
	 * « Gérer des loyers et des baux », qui montre ou cache le groupe du même nom dans le menu, et rien
	 * d'autre.
	 *
	 * Éditable par l'Administrateur seul (le serveur refuse les autres, 403). La page adopte la société
	 * rendue par `onSaved`, et le menu la suit (`companyIdentity`).
	 */
	import { Button } from '$lib/components/ui/button';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	import { fetchCompanyCurrent, updateLeasesSettings } from './settings.api';
	import type { CompanyJson } from './settings.types';

	interface Props {
		company: CompanyJson;
		isAdmin: boolean;
		/** Reçoit la société rendue par le serveur (enregistrement ou relecture). */
		onSaved: (company: CompanyJson) => void;
	}

	let { company, isAdmin, onSaved }: Props = $props();

	/** Le choix non enregistré ; `null` : la case dit la société. Une autre section enregistrée le garde. */
	let choice = $state<boolean | null>(null);
	let submitting = $state(false);
	let error = $state('');

	const checked = $derived(choice ?? company.managesLeases);
	const dirty = $derived(checked !== company.managesLeases);

	guardUnsavedChanges({ isDirty: () => dirty });

	function choose(value: boolean) {
		choice = value === company.managesLeases ? null : value;
	}

	/** Adopte une société qui porte la valeur voulue : plus rien à enregistrer. */
	function settle(saved: CompanyJson, message: string) {
		onSaved(saved);
		choice = null;
		notifySuccess(message);
	}

	async function save() {
		if (!dirty || submitting) return;
		const wanted = checked;
		submitting = true;
		error = '';
		const savedMessage = i18nMsg('settings-leases-saved', 'Réglage des loyers et des baux enregistré');
		try {
			settle(await updateLeasesSettings({ managesLeases: wanted, version: company.version }), savedMessage);
		} catch (err) {
			const conflict = isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT';
			if (!conflict && !isUnknownOutcome(err)) {
				error = errorMessageOf(err);
				return;
			}
			// Un conflit, ou une réponse perdue : la société relue dit ce qui est enregistré.
			let fresh: CompanyJson | null = null;
			try {
				fresh = (await fetchCompanyCurrent()).company;
			} catch {
				// Dit plus bas.
			}
			if (fresh?.managesLeases === wanted) {
				settle(
					fresh,
					conflict
						? i18nMsg('settings-company-conflict-already-saved', 'Ces valeurs étaient déjà enregistrées.')
						: savedMessage,
				);
				return;
			}
			if (fresh) onSaved(fresh);
			if (!conflict) {
				error = errorMessageOf(err);
			} else if (fresh) {
				error = i18nMsg(
					'settings-currency-conflict',
					'Conflit de version — les données ont été rechargées, réessayez.',
				);
			} else {
				error = i18nMsg(
					'settings-currency-conflict-reload-failed',
					'Conflit de version et rechargement impossible — rechargez la page.',
				);
			}
		} finally {
			submitting = false;
		}
	}
</script>

<div class="space-y-3" data-testid="settings-leases">
	<label class="flex items-center gap-2 text-sm font-medium">
		<input
			type="checkbox"
			class="h-4 w-4 rounded border-border"
			{checked}
			onchange={(e) => choose(e.currentTarget.checked)}
			disabled={!isAdmin || submitting}
			aria-describedby="settings-leases-help settings-leases-help-no-auto"
			data-testid="settings-leases-enabled"
		/>
		{i18nMsg('settings-leases-label', 'Gérer des loyers et des baux')}
	</label>
	<div class="space-y-1 text-xs text-text-muted">
		<p id="settings-leases-help">
			{i18nMsg(
				'settings-leases-help',
				'Affiche le groupe « Loyers et baux » dans le menu. Décocher la case ne fait que cacher ce groupe : vos baux et vos factures restent.',
			)}
		</p>
		<p id="settings-leases-help-no-auto">
			{i18nMsg('settings-leases-help-no-auto', 'Kesh ne prépare aucune facture de loyer sans votre demande.')}
		</p>
	</div>

	{#if error}
		<p class="text-xs text-destructive" role="alert" data-testid="settings-leases-error">{error}</p>
	{/if}

	{#if isAdmin}
		<Button size="sm" onclick={save} disabled={submitting || !dirty} data-testid="settings-leases-save">
			{submitting ? i18nMsg('common-saving', 'Enregistrement…') : i18nMsg('common-save', 'Enregistrer')}
		</Button>
	{:else}
		<p class="text-xs text-text-muted" data-testid="settings-leases-admin-only">
			{i18nMsg('settings-currency-admin-only', 'Seul un administrateur peut modifier ce réglage.')}
		</p>
	{/if}
</div>
