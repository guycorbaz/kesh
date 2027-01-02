<script lang="ts">
	// Story 9-2b — Page export global ZIP (souveraineté des données).
	//
	// Bouton unique « Lancer l'export » qui déclenche un GET
	// `/api/v1/exports/global.zip` (un CSV par table de `TABLES_EXPORTEES` + metadata.json, en ZIP).
	// Flag dédié `exporting` (Pass 1 ECH-H2 / AC #25), guard re-entrancy
	// first-line (Pass 1 code-review M12 / AC #26), fallback i18n
	// `export-global-error-generic` sur erreur non-`isApiError` (Pass 1 M13 /
	// AC #27).

	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { downloadGlobalExport } from '$lib/features/export/exports.api';

	let exporting = $state(false);
	let errorMsg = $state<string | null>(null);
	let successMsg = $state<string | null>(null);

	/**
	 * Formate l'erreur en string i18n.
	 *
	 * Pass 1 BH-MEDIUM-03 / ECH-LOW-04 : duplication locale (5 lignes
	 * identiques à `reports/+page.svelte:75`) — refactor vers
	 * `lib/shared/utils/error-format.ts` reporté Epic 15 v0.2 si > 2 pages.
	 */
	function formatError(err: unknown): string {
		if (isApiError(err)) {
			return err.message;
		}
		return i18nMsg(
			'export-global-error-generic',
			"Impossible de générer l'export global. Vérifiez votre connexion et réessayez.",
		);
	}

	async function startExport(): Promise<void> {
		// Pass 1 code-review M12 / AC #26 — guard first-line.
		if (exporting) return;

		exporting = true;
		errorMsg = null;
		successMsg = null;

		try {
			await downloadGlobalExport();
			successMsg = i18nMsg('export-global-success', 'Export téléchargé.');
		} catch (e) {
			errorMsg = formatError(e);
		} finally {
			exporting = false;
		}
	}
</script>

<svelte:head>
	<title>{i18nMsg('export-global-title', 'Export global de vos données')} – Kesh</title>
</svelte:head>

<section class="mx-auto max-w-3xl space-y-6 p-6">
	<header class="space-y-2">
		<h1 class="text-2xl font-bold">
			{i18nMsg('export-global-title', 'Export global de vos données')}
		</h1>
		<p class="text-sm text-gray-700">
			{i18nMsg(
				'export-global-description',
				"Exportez toute votre comptabilité au format CSV dans un fichier ZIP : plan comptable, écritures, factures de vente et d'achat, avoirs, règlements, comptes analytiques, contacts, données bancaires et journal d'audit. Cette copie se lit dans un autre logiciel ; elle ne remplace pas la conservation légale de vos livres, qui reste à votre charge.",
			)}
		</p>
	</header>

	<div class="rounded border border-gray-200 bg-gray-50 p-4 text-sm text-gray-700">
		<p>
			{i18nMsg(
				'export-global-content-includes',
				"L'export contient un fichier CSV par sorte de données, notamment : société, plan comptable, exercices, écritures et leurs lignes, contacts et personnes de contact, produits et leurs prix datés, comptes analytiques, baux et historique de leurs loyers, immeubles et objets, factures de vente et leurs lignes, avoirs et leurs lignes, règlements, factures fournisseurs et leurs lignes, pièces fournisseurs importées, lots de paiement et leurs postes, comptes bancaires, imports et transactions, taux de TVA, codes TVA et leurs équivalences, inscriptions au registre de la TVA et réglages TVA par année, décomptes de TVA avec leurs lignes, la liste de leurs pièces et leurs comptabilisations annulées, cours de change, paramètres de facturation et de rappel, rappels envoyés, règles de réconciliation, profils d'import, journal d'audit — et un manifeste metadata.json avec le hash SHA-256 de chaque fichier.",
			)}
		</p>
		<p class="mt-2">
			{i18nMsg(
				'export-global-content-excludes',
				"Ne contient pas, délibérément : les compteurs de numérotation (les numéros attribués figurent déjà sur les pièces), les clés d'API et les jetons de session (ce sont des secrets), le registre des utilisateurs (le journal d'audit porte le nom de son auteur au moment de l'écriture), les gabarits d'e-mail et l'état d'installation (configuration, non comptabilité). Les fichiers des pièces justificatives et les PDF des factures n'y sont pas : la sauvegarde complète de l'Administrateur les contient.",
			)}
		</p>
		<p class="mt-2 italic">
			{i18nMsg(
				'export-global-souverainete-note',
				'Vos données vous appartiennent. Kesh ne fait aucune copie de cet export sur ses serveurs.',
			)}
		</p>
	</div>

	<div class="flex items-center gap-3">
		<button
			type="button"
			class="rounded bg-blue-600 px-4 py-2 text-white shadow-sm hover:bg-blue-700 disabled:opacity-50"
			disabled={exporting}
			onclick={startExport}
			data-testid="export-global-start"
		>
			{#if exporting}
				{i18nMsg('export-global-loading', "Génération de l'export…")}
			{:else}
				{i18nMsg('export-global-button', "Lancer l'export")}
			{/if}
		</button>
	</div>

	{#if errorMsg}
		<p
			class="rounded bg-red-50 p-3 text-sm text-red-900"
			role="alert"
			data-testid="export-global-error"
		>
			{errorMsg}
		</p>
	{/if}

	{#if successMsg}
		<p
			class="rounded bg-green-50 p-3 text-sm text-green-900"
			role="status"
			data-testid="export-global-success"
		>
			{successMsg}
		</p>
	{/if}
</section>
