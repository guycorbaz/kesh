<script lang="ts">
	/**
	 * Story 66-1b (#1771) — section « E-mail d'essai » de Paramètres,
	 * Administrateur seul (rendue `{#if isAdmin}` par la page).
	 *
	 * Envoie un e-mail d'essai à l'adresse saisie (`POST /api/v1/admin/email-test`,
	 * contrat de la 66-1a) et dit à l'écran s'il a été remis au serveur d'envoi,
	 * ou pourquoi il ne l'a pas été. Rien n'est écrit dans les livres.
	 *
	 * - Le résultat n'est jamais affirmé quand la réponse est perdue (délai, coupure,
	 *   502, 504 : `isUnknownOutcome`) : l'essai continue côté serveur.
	 * - La réponse du serveur (`serverReply`, message d'erreur) se rend **en texte**,
	 *   jamais par `{@html}` ; `serverReply` ne se traduit pas.
	 * - Un `kind` ou un `status` que l'écran ne connaît pas reçoit un repli, sans
	 *   affirmer ni succès ni échec précis.
	 */
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import { featureFlags } from '$lib/shared/utils/feature-flags.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
	import { sendTestEmail } from './settings.api';
	import type { EmailTestFailure, EmailTestLanguage, SmtpFailureKind } from './settings.types';

	interface Props {
		/** L'e-mail de la société, qui préremplit l'adresse (vide sans lui). */
		defaultEmail?: string | null;
		/** La langue de l'instance, défaut du sélecteur. */
		defaultLanguage?: string | null;
	}

	let { defaultEmail = null, defaultLanguage = null }: Props = $props();

	/** Les quatre langues du sélecteur, en autonymes (non traduits). */
	const LANGUAGES: { code: EmailTestLanguage; name: string }[] = [
		{ code: 'FR', name: 'Français' },
		{ code: 'DE', name: 'Deutsch' },
		{ code: 'IT', name: 'Italiano' },
		{ code: 'EN', name: 'English' }
	];

	/** Les erreurs de société incomplète : le spécimen n'a pas pu être construit. */
	const COMPANY_INCOMPLETE_CODES = new Set(['INVOICE_NOT_PDF_READY', 'INVOICE_PDF_HEADER_OVERFLOW']);

	function initialLanguage(): EmailTestLanguage {
		const code = (defaultLanguage ?? '').toUpperCase();
		return LANGUAGES.find((l) => l.code === code)?.code ?? 'FR';
	}

	// Valeurs de départ, lues une fois : la saisie de l'Administrateur ne se
	// réécrit pas quand la société se recharge.
	// svelte-ignore state_referenced_locally
	let to = $state(defaultEmail ?? '');
	// svelte-ignore state_referenced_locally
	let language = $state<EmailTestLanguage>(initialLanguage());
	let sending = $state(false);
	/** Libellé de l'état d'envoi : un seul site d'appel, pour le bouton et la région vivante. */
	const sendingText = $derived(i18nMsg('settings-email-test-sending', 'Envoi…'));

	type Outcome =
		| { type: 'delivered'; to: string }
		| { type: 'failed'; failure: EmailTestFailure }
		| { type: 'error'; message: string; extra: string | null };
	let outcome = $state<Outcome | null>(null);

	/**
	 * Titre propre à chaque `kind` : sept appels littéraux, sans gabarit (garde
	 * `i18n-libelle-en-dur`, une clé construite exigerait une entrée de motifs
	 * dynamiques). Un `kind` inconnu reçoit le libellé de repli.
	 */
	function smtpFailureLabel(kind: SmtpFailureKind | string): string {
		switch (kind) {
			case 'unreachable':
				return i18nMsg(
					'settings-email-test-kind-unreachable',
					"Le serveur d'envoi est injoignable : vérifiez KESH_SMTP_HOST et KESH_SMTP_PORT."
				);
			case 'timeout':
				return i18nMsg(
					'settings-email-test-kind-timeout',
					"Le serveur d'envoi n'a pas répondu à temps : vérifiez KESH_SMTP_HOST et KESH_SMTP_PORT (le port 465 n'est pas pris en charge ; utilisez 587)."
				);
			case 'tls':
				return i18nMsg(
					'settings-email-test-kind-tls',
					"La connexion sécurisée ou l'authentification avec le serveur d'envoi a échoué : vérifiez KESH_SMTP_TLS, le port, le certificat du serveur et son mode d'authentification."
				);
			case 'authRejected':
				return i18nMsg(
					'settings-email-test-kind-auth-rejected',
					"Le serveur d'envoi a refusé l'identifiant ou le mot de passe : vérifiez KESH_SMTP_USER et KESH_SMTP_PASSWORD."
				);
			case 'serverRejected':
				return i18nMsg(
					'settings-email-test-kind-server-rejected',
					"Le serveur d'envoi a refusé la connexion ou l'ouverture de session : sa réponse, quand elle est affichée ci-dessous, en donne la cause."
				);
			case 'sendRejected':
				return i18nMsg(
					'settings-email-test-kind-send-rejected',
					"Le serveur d'envoi a refusé l'expéditeur, le destinataire ou le message : sa réponse, quand elle est affichée ci-dessous, en donne la cause."
				);
			case 'other':
				return i18nMsg(
					'settings-email-test-kind-other',
					"L'envoi a échoué pour une raison inattendue : lisez le détail ci-dessous s'il est affiché, et le journal de Kesh."
				);
			default:
				return i18nMsg('settings-email-test-kind-unknown', "Échec de l'envoi");
		}
	}

	/** Le détail technique : le code SMTP (s'il existe), puis la réponse du serveur telle quelle. */
	function detailText(failure: EmailTestFailure): string {
		const code =
			failure.smtpCode !== null && failure.smtpCode !== undefined ? `${failure.smtpCode} ` : '';
		return `${code}${failure.serverReply ?? ''}`;
	}

	/** Le message d'une erreur HTTP, sans affirmer ni succès ni échec du transport. */
	function errorOutcome(err: unknown): Outcome {
		const genericFallback = i18nMsg(
			'settings-email-test-error-generic',
			"L'essai n'a pas pu être traité : aucun résultat n'est affirmé. Réessayez, ou consultez le journal de Kesh."
		);
		if (!isApiError(err)) return { type: 'error', message: genericFallback, extra: null };
		const serverMessage = err.message?.trim() ? err.message : genericFallback;
		if (isUnknownOutcome(err)) {
			return {
				type: 'error',
				message: serverMessage,
				extra: i18nMsg(
					'settings-email-test-outcome-unknown',
					"Le résultat de l'essai est inconnu : l'e-mail a peut-être été envoyé ; vérifiez la boîte de réception et le journal d'audit (« Essai d'envoi d'e-mail »)."
				)
			};
		}
		if (COMPANY_INCOMPLETE_CODES.has(err.code)) {
			return {
				type: 'error',
				message: i18nMsg(
					'settings-email-test-company-incomplete',
					"Le spécimen n'a pas pu être construit avec les données de la société : aucun e-mail n'est parti."
				),
				extra: err.message?.trim() ? err.message : null
			};
		}
		if (err.code === 'RATE_LIMITED') {
			return {
				type: 'error',
				message: i18nMsg(
					'settings-email-test-rate-limited',
					"Un essai vient d'être envoyé ; patientez une trentaine de secondes avant de recommencer."
				),
				extra: null
			};
		}
		if (err.code === 'SMTP_NOT_CONFIGURED') {
			return {
				type: 'error',
				message: i18nMsg(
					'tooltip-smtp-not-configured',
					"L'envoi d'e-mails n'est pas configuré (variables KESH_SMTP_*) — voir le manuel administrateur."
				),
				extra: null
			};
		}
		// VALIDATION_ERROR et tout code inconnu (403, 500…) : le message du serveur,
		// ou le repli générique.
		return { type: 'error', message: serverMessage, extra: null };
	}

	async function send() {
		if (sending) return;
		sending = true;
		outcome = null;
		try {
			const res = await sendTestEmail({ to: to.trim(), language });
			if (res.status === 'delivered') {
				outcome = { type: 'delivered', to: res.to ?? to.trim() };
			} else if (res.status === 'failed' && res.failure) {
				outcome = { type: 'failed', failure: res.failure };
			} else {
				// `status` inattendu, ou `failed` sans `failure` : ni succès ni échec affirmés.
				outcome = {
					type: 'error',
					message: i18nMsg(
						'settings-email-test-error-generic',
						"L'essai n'a pas pu être traité : aucun résultat n'est affirmé. Réessayez, ou consultez le journal de Kesh."
					),
					extra: null
				};
			}
		} catch (err) {
			outcome = errorOutcome(err);
		} finally {
			sending = false;
		}
	}
</script>

<section
	class="rounded-lg border border-border bg-white p-6 shadow-sm"
	data-testid="settings-email-test"
>
	<h2 class="text-lg font-semibold">{i18nMsg('settings-email-test-title', "E-mail d'essai")}</h2>
	<p class="mt-2 text-sm text-text-muted" data-testid="settings-email-test-help">
		{i18nMsg(
			'settings-email-test-help',
			"Vérifie la configuration de l'envoi : Kesh envoie un e-mail rendu par vos modèles, accompagné d'une QR-facture « SPÉCIMEN » à l'en-tête de votre société. Rien n'est écrit dans les livres. Le compte bancaire de la société n'est pas vérifié."
		)}
	</p>
	<form
		class="mt-3 space-y-3"
		onsubmit={(e) => {
			e.preventDefault();
			void send();
		}}
	>
		<div class="flex flex-wrap items-end gap-3">
			<label class="flex flex-col gap-1 text-sm" for="settings-email-test-to">
				<span>{i18nMsg('settings-email-test-address-label', 'Adresse du destinataire')}</span>
				<Input
					id="settings-email-test-to"
					type="email"
					class="w-72"
					bind:value={to}
					data-testid="settings-email-test-to"
				/>
			</label>
			<label class="flex flex-col gap-1 text-sm" for="settings-email-test-language">
				<span>{i18nMsg('settings-email-test-language-label', "Langue de l'e-mail")}</span>
				<select
					id="settings-email-test-language"
					class="h-9 rounded-md border border-input bg-white px-2 text-sm"
					bind:value={language}
					data-testid="settings-email-test-language"
				>
					{#each LANGUAGES as lang (lang.code)}
						<option value={lang.code}>{lang.name}</option>
					{/each}
				</select>
			</label>
			{#if featureFlags.smtpConfigured}
				<Button type="submit" disabled={sending} data-testid="settings-email-test-send">
					{sending
						? sendingText
						: i18nMsg('settings-email-test-send', "Envoyer un e-mail d'essai")}
				</Button>
			{:else}
				<!-- Un <button disabled> ne fire pas le hover : le Trigger délègue à un
				     <span> englobant (même patron que l'envoi d'une facture). -->
				<Tooltip.Root>
					<Tooltip.Trigger>
						{#snippet child({ props })}
							<span {...props} data-testid="settings-email-test-disabled-wrapper">
								<Button type="submit" disabled data-testid="settings-email-test-send">
									{i18nMsg('settings-email-test-send', "Envoyer un e-mail d'essai")}
								</Button>
							</span>
						{/snippet}
					</Tooltip.Trigger>
					<!-- bg/text explicites : les jetons `foreground`/`background` du composant
					     partagé ne sont pas définis, l'infobulle y serait transparente. -->
					<Tooltip.Content side="bottom" class="max-w-xs bg-gray-900 text-white">
						{i18nMsg(
							'tooltip-smtp-not-configured',
							"L'envoi d'e-mails n'est pas configuré (variables KESH_SMTP_*) — voir le manuel administrateur."
						)}
					</Tooltip.Content>
				</Tooltip.Root>
			{/if}
		</div>
	</form>
	<!-- Région vivante : annonce l'état « Envoi… » aux lecteurs d'écran (le bouton
	     désactivé perd le focus). Toujours présente : une région insérée avec son
	     texte n'est pas annoncée de façon fiable. -->
	<p class="sr-only" aria-live="polite" data-testid="settings-email-test-sending-status">
		{#if sending}{sendingText}{/if}
	</p>

	{#if outcome?.type === 'delivered'}
		<div
			class="mt-3 rounded-md border border-green-300 bg-green-50 p-3 text-sm"
			role="status"
			data-testid="settings-email-test-delivered"
		>
			<p class="font-medium">
				{i18nMsg('settings-email-test-delivered', "Remis au serveur d'envoi pour { $to }", {
					to: outcome.to
				})}
			</p>
			<p class="mt-1 text-text-muted" data-testid="settings-email-test-delivered-note">
				{i18nMsg(
					'settings-email-test-delivered-note',
					"Ce n'est pas un accusé de réception : un rebond n'arrive pas dans Kesh."
				)}
			</p>
		</div>
	{:else if outcome?.type === 'failed'}
		<div
			class="mt-3 rounded-md border border-destructive/40 bg-red-50 p-3 text-sm"
			role="alert"
			data-testid="settings-email-test-failed"
		>
			<p class="font-medium" data-testid="settings-email-test-failed-title">
				{smtpFailureLabel(outcome.failure.kind)}
			</p>
			{#if outcome.failure.temporary}
				<p class="mt-1" data-testid="settings-email-test-temporary">
					{i18nMsg(
						'settings-email-test-temporary',
						'Échec temporaire : un nouvel essai peut réussir.'
					)}
				</p>
			{/if}
			{#if outcome.failure.serverReply !== null && outcome.failure.serverReply !== undefined}
				<p class="mt-2 text-xs text-text-muted">
					{i18nMsg('settings-email-test-technical-detail', 'Détail technique')}
				</p>
				<pre
					class="mt-1 whitespace-pre-wrap break-words font-mono text-xs"
					data-testid="settings-email-test-detail">{detailText(outcome.failure)}</pre>
			{/if}
		</div>
	{:else if outcome?.type === 'error'}
		<div
			class="mt-3 rounded-md border border-destructive/40 bg-red-50 p-3 text-sm"
			role="alert"
			data-testid="settings-email-test-error"
		>
			<p data-testid="settings-email-test-error-message">{outcome.message}</p>
			{#if outcome.extra}
				<p class="mt-1" data-testid="settings-email-test-error-extra">{outcome.extra}</p>
			{/if}
		</div>
	{/if}
</section>
