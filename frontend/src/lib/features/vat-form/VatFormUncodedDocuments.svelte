<!--
  L'avis des factures écrites sans code TVA (`uncodedDocuments` du formulaire, revue d'intégration de
  la 0.32.0) : surtout celles d'une année en contre-prestations reçues ou en TDFN, que Kesh écrivait sans
  code jusqu'à la 0.31.0. Le texte ne nomme pas la cause, que Kesh ne connaît pas. Un **avis**
  (`role="status"`) : il ne bloque ni le calcul, ni le brouillon, ni le dépôt, et Kesh ne sait pas si
  une écriture de régularisation a été passée — le texte le dit. Au-delà de `MAX_AFFICHEES`, le reste
  est compté. Rien sans pièce.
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

	/** Le nombre de pièces listées ; les suivantes sont comptées, non montrées. */
	const MAX_AFFICHEES = 20;
	const autres = $derived(Math.max(0, documents.length - MAX_AFFICHEES));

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
				'Leur écriture ne porte aucun code TVA, et le décompte ne compte que les lignes codées. Si vous ne les avez pas déjà corrigées, leur TVA manque à ce décompte. Une facture corrigée par une écriture à part reste dans cette liste. Cet avis ne bloque ni le calcul ni le dépôt. La marche à suivre est au manuel d’administration, « Les factures déjà écrites sans code TVA ».',
			)}
		</p>
		<ul class="ml-4 list-disc text-sm">
			{#each documents.slice(0, MAX_AFFICHEES) as p (`${p.kind}-${p.id}`)}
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
		{#if autres > 0}
			<p class="mt-1 text-sm" data-testid="vat-form-uncoded-others">
				{autres === 1
					? i18nMsg('vat-form-uncoded-others-one', 'et 1 autre facture')
					: i18nMsg('vat-form-uncoded-others', 'et { $count } autres factures', { count: autres })}
			</p>
		{/if}
	</div>
{/if}
