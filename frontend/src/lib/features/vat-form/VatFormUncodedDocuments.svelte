<!--
  L'avis des factures écrites sans code TVA (`uncodedDocuments` du formulaire, revue d'intégration de
  la 0.31.0) : jusqu'à la 0.30.0, Kesh écrivait sans code les pièces d'une année en contre-prestations
  reçues ou en TDFN ; le décompte, qui compte désormais ces années, ne les voit pas. Un **avis**
  (`role="status"`) : il ne bloque ni le calcul, ni le brouillon, ni le dépôt, et Kesh ne sait pas si
  une écriture de régularisation a été passée — le texte le dit. Rien sans pièce.
-->
<script lang="ts">
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { VatFormUncodedDocument } from './vat-form.types';

	interface Props {
		documents: VatFormUncodedDocument[];
	}

	let { documents }: Props = $props();

	function adresse(p: VatFormUncodedDocument): string {
		return p.kind === 'invoice' ? `/invoices/${p.id}` : `/supplier-invoices/${p.id}`;
	}

	function libelle(p: VatFormUncodedDocument): string {
		const number = p.number ?? `#${p.id}`;
		return p.kind === 'invoice'
			? i18nMsg('vat-form-uncoded-invoice', 'Facture client { $number }', { number })
			: i18nMsg('vat-form-uncoded-supplier-invoice', 'Facture fournisseur { $number }', { number });
	}
</script>

{#if documents.length > 0}
	<div class="mb-4 rounded border border-warning bg-warning-soft p-4" role="status" data-testid="vat-form-uncoded">
		<p class="mb-2 font-semibold">
			{i18nMsg('vat-form-uncoded-title', 'Factures sans code TVA, non comptées par ce décompte')}
		</p>
		<p class="mb-2 text-sm">
			{i18nMsg(
				'vat-form-uncoded-body',
				'Kesh les a écrites sans code TVA, faute de servir alors la méthode et le mode de cette année. Si vous ne les avez pas déjà corrigées, leur TVA manque à ce décompte. Une facture corrigée par une écriture à part reste dans cette liste. Cet avis ne bloque ni le calcul ni le dépôt. La marche à suivre est au manuel d’administration, « Passer à la 0.31.0 ».',
			)}
		</p>
		<ul class="ml-4 list-disc text-sm">
			{#each documents as p (`${p.kind}-${p.id}`)}
				<li data-testid="vat-form-uncoded-entry">
					<a class={LINK_CLASS} href={adresse(p)} data-testid="vat-form-uncoded-link-{p.kind}-{p.id}">{libelle(p)}</a>
					{i18nMsg('vat-form-uncoded-detail', '— { $contact }, du { $date }, à compter au { $counted }', {
						contact: p.contactName,
						date: formatSwissDate(p.documentDate),
						counted: formatSwissDate(p.countedOn),
					})}
				</li>
			{/each}
		</ul>
	</div>
{/if}
