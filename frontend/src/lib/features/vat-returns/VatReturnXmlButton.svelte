<!--
  Story 84-3b (AC-6) — *Télécharger le XML* d'un décompte, pour tous les rôles : le fichier de
  l'**instantané** (`…/vat-returns/{id}/xml`, jamais le formulaire du grand livre), enregistré sous
  le nom du serveur ; son compte rendu par le composant de 83-5b, et l'avertissement quand le
  fichier relu n'a plus l'empreinte du dépôt (`matchesFiledSha256: false`, 84-3a C-3a-17).
  Partagé par le brouillon et la vue d'une version déposée : un seul site de téléchargement.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isApiError } from '$lib/shared/utils/api-client';
	import VatXmlReport from '$lib/features/vat-form/VatXmlReport.svelte';
	import type { VatXmlReport as VatXmlReportData } from '$lib/features/vat-form/vat-xml.api';
	import { downloadVatReturnXml } from './vat-returns.api';

	interface Props {
		/** L'identifiant du décompte. */
		vatReturnId: number;
		/** Appelé sur un `404` (décompte disparu) : la section relit la liste. */
		onGone?: () => void;
	}

	let { vatReturnId, onGone }: Props = $props();

	let loading = $state(false);
	let report = $state<VatXmlReportData | null>(null);
	let error = $state<string | null>(null);

	async function telecharger(): Promise<void> {
		if (loading) return;
		loading = true;
		report = null;
		error = null;
		try {
			const r = await downloadVatReturnXml(vatReturnId);
			report = r;
		} catch (e) {
			error = errorMessageOf(e);
			if (isApiError(e) && e.status === 404) onGone?.();
		} finally {
			loading = false;
		}
	}
</script>

<div class="space-y-2">
	<button
		type="button"
		class="rounded border px-3 py-1 text-sm disabled:opacity-50"
		data-testid="vat-returns-download-xml"
		disabled={loading}
		onclick={telecharger}>{i18nMsg('vat-returns-download-xml', 'Télécharger le XML')}</button
	>
	{#if report}
		<div class="text-sm">
			<VatXmlReport {report} testIdPrefix="vat-returns-xml" />
		</div>
		{#if report.matchesFiledSha256 === false}
			<p class="rounded border border-warning bg-warning-soft p-3 text-sm" role="status" data-testid="vat-returns-xml-hash-differs">
				{i18nMsg(
					'vat-returns-xml-hash-differs',
					'Ce fichier n’a plus exactement l’empreinte de celui que vous avez déposé (Kesh a été mis à jour depuis) ; le fichier que vous avez envoyé à l’AFC fait foi — gardez-le, ou joignez-le au dépôt comme pièce.',
				)}
			</p>
		{/if}
	{/if}
	{#if error}
		<p class="text-sm text-destructive" role="alert" data-testid="vat-returns-download-error">{error}</p>
	{/if}
</div>
