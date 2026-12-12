<script lang="ts">
	/**
	 * Story v0172-session (0.17.3, CR #891) — section « Session » de
	 * Administration → Paramètres : la durée d'inactivité après laquelle une
	 * session se ferme. Rendue par la page pour l'Administrateur seul.
	 *
	 * Verrou optimiste comme l'e-mail de la société : un 409 recharge l'état et
	 * invite à recommencer. Après un enregistrement, la session de
	 * l'Administrateur applique aussitôt la nouvelle durée
	 * (`sessionIdle.setMinutes`) ; les autres sessions, à leur prochaine
	 * activité.
	 */
	import { onMount } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { sessionIdle } from '$lib/app/stores/session-idle.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { fetchSessionSettings, updateSessionSettings } from './settings.api';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';
	import type { SessionSettings, UpdateSessionSettingsRequest } from './settings.types';

	let settings = $state<SessionSettings | null>(null);
	let value = $state('');
	/** Story 2067a — l'interrupteur « rester connecté » et la durée maximale D (jours). */
	let rememberEnabled = $state(true);
	let daysValue = $state('');
	let daysError = $state('');
	/** Erreur de la durée d'inactivité (saisie invalide), sous son champ. */
	let error = $state('');
	/** Erreur du formulaire entier (conflit de version, refus du serveur), sous les deux groupes. */
	let formError = $state('');
	let loadError = $state('');
	let submitting = $state(false);

	function apply(s: SessionSettings) {
		settings = s;
		value = String(s.sessionIdleMinutes);
		rememberEnabled = s.rememberDeviceEnabled;
		daysValue = String(s.rememberDeviceDays);
		daysError = '';
	}

	onMount(async () => {
		try {
			apply(await fetchSessionSettings());
		} catch {
			loadError = i18nMsg(
				'settings-session-load-error',
				"Impossible de lire la durée d'inactivité.",
			);
		}
	});

	/**
	 * Story 56-4 (AC-9, D12) — une durée saisie qui diffère de la valeur lue retient tout départ de la page
	 * par le dialogue de confirmation ; l'enregistrement réussi (ou la relecture après un 409) la reprend
	 * comme référence (`apply`), et la garde tombe.
	 */
	guardUnsavedChanges({
		isDirty: () =>
			settings !== null &&
			(value.trim() !== String(settings.sessionIdleMinutes) ||
				rememberEnabled !== settings.rememberDeviceEnabled ||
				daysValue.trim() !== String(settings.rememberDeviceDays)),
	});

	/** Un entier dans les bornes, ou `null`. */
	function parsed(raw: string, min: number, max: number): number | null {
		const t = raw.trim();
		if (!/^[0-9]+$/.test(t)) return null;
		const n = Number(t);
		return n >= min && n <= max ? n : null;
	}

	async function save() {
		if (!settings) return;
		const n = parsed(value, settings.min, settings.max);
		const days = parsed(daysValue, settings.rememberDaysMin, settings.rememberDaysMax);
		error = '';
		formError = '';
		daysError = '';
		if (n === null) {
			error = i18nMsg(
				'settings-session-idle-invalid',
				'Saisissez un nombre entier de { $min } à { $max } minutes.',
				{ min: settings.min, max: settings.max },
			);
		}
		if (days === null) {
			daysError = i18nMsg(
				'settings-session-remember-days-invalid',
				'Saisissez un nombre entier de { $min } à { $max } jours.',
				{ min: settings.rememberDaysMin, max: settings.rememberDaysMax },
			);
		}
		if (n === null || days === null) return;
		submitting = true;
		try {
			// Les champs « rester connecté » ne partent que s'ils ont changé : absents,
			// le serveur les laisse tels quels.
			const req: UpdateSessionSettingsRequest = {
				sessionIdleMinutes: n,
				version: settings.version,
			};
			if (rememberEnabled !== settings.rememberDeviceEnabled) {
				req.rememberDeviceEnabled = rememberEnabled;
			}
			if (days !== settings.rememberDeviceDays) {
				req.rememberDeviceDays = days;
			}
			const updated = await updateSessionSettings(req);
			apply(updated);
			sessionIdle.setMinutes(updated.sessionIdleMinutes);
			notifySuccess(i18nMsg('settings-session-saved', 'Paramètres de session enregistrés'));
		} catch (err) {
			if (isApiError(err) && err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				try {
					apply(await fetchSessionSettings());
					formError = i18nMsg(
						'settings-session-conflict',
						'Conflit de version — les données ont été rechargées, réessayez.',
					);
				} catch {
					formError = i18nMsg(
						'settings-session-conflict-reload-failed',
						'Conflit de version et rechargement impossible — rechargez la page.',
					);
				}
			} else if (isApiError(err)) {
				formError = err.message;
			} else {
				formError = i18nMsg('common-error', 'Erreur inattendue');
			}
		} finally {
			submitting = false;
		}
	}
</script>

<section
	class="rounded-lg border border-border bg-white p-6 shadow-sm"
	data-testid="settings-session"
>
	<h2 class="text-lg font-semibold">{i18nMsg('settings-session-title', 'Session')}</h2>
	{#if loadError}
		<p class="mt-2 text-sm text-destructive" data-testid="settings-session-load-error">{loadError}</p>
	{:else if settings}
		<form
			class="mt-3 space-y-2"
			onsubmit={(e) => {
				e.preventDefault();
				void save();
			}}
		>
			<label class="flex flex-wrap items-center gap-2 text-sm" for="settings-session-idle-input">
				<span>{i18nMsg('settings-session-idle-label', 'Fermer la session après')}</span>
				<Input
					id="settings-session-idle-input"
					type="text"
					inputmode="numeric"
					class="w-24"
					bind:value
					oninput={() => {
						error = '';
						formError = '';
					}}
					aria-invalid={error ? 'true' : undefined}
					data-testid="settings-session-idle-input"
				/>
				<span>{i18nMsg('settings-session-idle-unit', "minutes d'inactivité")}</span>
			</label>
			<p class="text-xs text-text-muted" data-testid="settings-session-idle-help">
				{i18nMsg(
					'settings-session-idle-help',
					'De { $min } à { $max } minutes. Toute activité dans Kesh remet le compte à zéro ; une session applique une nouvelle durée à sa prochaine activité.',
					{ min: settings.min, max: settings.max },
				)}
			</p>
			{#if error}
				<p class="text-xs text-destructive" role="alert" data-testid="settings-session-idle-error">
					{error}
				</p>
			{/if}
			<div class="space-y-2 border-t border-border pt-3">
				<label class="flex items-center gap-2 text-sm" for="settings-session-remember-enabled">
					<input
						id="settings-session-remember-enabled"
						type="checkbox"
						bind:checked={rememberEnabled}
						onchange={() => {
							formError = '';
						}}
						data-testid="settings-session-remember-enabled"
					/>
					<span>
						{i18nMsg(
							'settings-session-remember-enabled-label',
							'Autoriser les sessions « rester connecté »',
						)}
					</span>
				</label>
				<label
					class="flex flex-wrap items-center gap-2 text-sm"
					for="settings-session-remember-days-input"
				>
					<span>
						{i18nMsg(
							'settings-session-remember-days-label',
							"Durée maximale d'une session « rester connecté »",
						)}
					</span>
					<Input
						id="settings-session-remember-days-input"
						type="text"
						inputmode="numeric"
						class="w-24"
						bind:value={daysValue}
						oninput={() => {
							daysError = '';
							formError = '';
						}}
						aria-invalid={daysError ? 'true' : undefined}
						data-testid="settings-session-remember-days-input"
					/>
					<span>{i18nMsg('settings-session-remember-days-unit', 'jours')}</span>
				</label>
				<p class="text-xs text-text-muted" data-testid="settings-session-remember-help">
					{i18nMsg(
						'settings-session-remember-help',
						"De { $min } à { $max } jours. Une session « rester connecté » n'est pas fermée pour inactivité, mais prend fin à cette échéance, quelle que soit l'activité. Désactiver la fonction ferme les sessions de ce genre.",
						{ min: settings.rememberDaysMin, max: settings.rememberDaysMax },
					)}
				</p>
				{#if daysError}
					<p
						class="text-xs text-destructive"
						role="alert"
						data-testid="settings-session-remember-days-error"
					>
						{daysError}
					</p>
				{/if}
			</div>
			{#if formError}
				<p class="text-xs text-destructive" role="alert" data-testid="settings-session-form-error">
					{formError}
				</p>
			{/if}
			<Button type="submit" size="sm" disabled={submitting} data-testid="settings-session-save">
				{i18nMsg('common-save', 'Enregistrer')}
			</Button>
		</form>
	{/if}
</section>
