<!--
  ProductPicker (Story 5.1) : dialog simple pour sélectionner un produit actif
  du catalogue.

  ⚠️ Ce composant ne construit PAS de snapshot : `onSelect` transmet le
  `ProductResponse` COMPLET, tel que l'API l'a rendu (cf. `pick`, plus bas).
  C'est l'appelant — `InvoiceForm.onProductSelect` — qui choisit les champs
  qu'il recopie dans la ligne. Ne pas restreindre ce que l'on passe ici : le
  compte de produit de l'article (`defaultRevenueAccountId`, Story 16-2b #144)
  n'a eu besoin d'AUCUNE modification de ce fichier pour atteindre la ligne, et
  un « snapshot » réintroduit ici le ferait disparaître **en silence** — la
  ligne retomberait sur le défaut société, ce que D-B1 déclare inacceptable.
  *(L'en-tête précédent annonçait un snapshot qui n'existait pas ; relevé en
  passe 1 de revue.)*

  Côté ligne, le compte est recopié tel quel, y compris quand il est devenu
  inutilisable — c'est le sélecteur de ligne qui le signale alors, une fois, au
  bon endroit.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { listProducts } from '$lib/features/products/products.api';
	import type { ProductResponse } from '$lib/features/products/products.types';
	import { formatInvoiceTotal } from '$lib/features/invoices/invoice-helpers';
	// Story 85-9 (#2053) : le taux de chaque article par le formateur unique (« 8,1 % »,
	// « 8.1 % » hors du français), non plus collé au signe.
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { i18nLocale } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { notifyError } from '$lib/shared/utils/notify';
	import { estDateStockable } from '$lib/shared/utils/date-filtre';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { onMount } from 'svelte';

	type Props = {
		open: boolean;
		onOpenChange: (o: boolean) => void;
		onSelect: (p: ProductResponse) => void;
		/**
		 * La date de la facture (`AAAA-MM-JJ`) : le prix de chaque article est lu à cette date
		 * (70-1b-2, E1). N'est envoyée au serveur que si elle est stockable ; vide ou incomplète,
		 * le paramètre est omis et le serveur prend le jour de Zurich.
		 */
		priceDate?: string;
	};
	let { open, onOpenChange, onSelect, priceDate }: Props = $props();

	let search = $state('');
	let items = $state<ProductResponse[]>([]);
	let loading = $state(false);
	let debounceHandle: ReturnType<typeof setTimeout> | null = null;
	let seq = 0;

	async function load(q: string) {
		const s = ++seq;
		loading = true;
		try {
			const r = await listProducts({
				search: q,
				includeArchived: false,
				limit: 50,
				...(estDateStockable(priceDate) ? { priceDate } : {})
			});
			if (s !== seq) return;
			items = r.items;
		} catch (err) {
			if (s !== seq) return;
			items = [];
			if (isApiError(err)) notifyError(err.message);
			else notifyError('Erreur de chargement des produits');
		} finally {
			if (s === seq) loading = false;
		}
	}

	// Dépendances de l'effet : `open`, et `priceDate` (lue de façon synchrone par `load`, avant son
	// premier `await`). Si la date change sélecteur ouvert, la liste est relue à la nouvelle date
	// (inatteignable aujourd'hui : le dialogue est modal).
	$effect(() => {
		if (open) {
			load('');
			search = '';
		}
	});

	function onSearchInput(e: Event) {
		search = (e.target as HTMLInputElement).value;
		if (debounceHandle) clearTimeout(debounceHandle);
		debounceHandle = setTimeout(() => load(search.trim()), 300);
	}

	function pick(p: ProductResponse) {
		onSelect(p);
		onOpenChange(false);
	}

	onMount(() => {
		return () => {
			if (debounceHandle) clearTimeout(debounceHandle);
		};
	});
</script>

<Dialog.Root {open} {onOpenChange}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('invoice-product-picker-title', 'Sélectionner un produit')}</Dialog.Title>
		</Dialog.Header>
		<Input
			type="search"
			placeholder={i18nMsg('invoice-product-picker-search', 'Rechercher un produit…')}
			value={search}
			oninput={onSearchInput}
		/>
		<div class="mt-3 max-h-80 overflow-auto rounded-md border border-border">
			{#if loading}
				<div class="px-3 py-2 text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</div>
			{:else if items.length === 0}
				<div class="px-3 py-2 text-sm text-text-muted">{i18nMsg('invoice-product-picker-empty', 'Aucun produit')}</div>
			{:else}
				<ul>
					{#each items as p (p.id)}
						<li>
							<button
								type="button"
								class="w-full cursor-pointer border-b border-border px-3 py-2 text-left text-sm hover:bg-muted last:border-b-0"
								onclick={() => pick(p)}
							>
								<div class="font-medium">{p.name}</div>
								<div class="text-xs text-text-muted">
									{formatInvoiceTotal(p.unitPrice)} CHF · {i18nMsg('invoice-vat-short', 'TVA')} {libelleTaux(p.vatRate, i18nLocale())}
								</div>
								<!-- 70-1b-2 (E1) : source unique de l'étiquette = la `priceDate` DE LA RÉPONSE ;
								     absente, pas d'étiquette (jamais la date de la facture ni celle du poste). -->
								{#if p.priceDate}
									<div class="text-xs text-text-muted" data-testid="product-picker-price-date">
										{i18nMsg('invoice-product-price-date', 'prix au { $date }', {
											date: formatSwissDate(p.priceDate)
										})}
									</div>
								{/if}
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</div>
		<Dialog.Footer>
			<Button variant="outline" onclick={() => onOpenChange(false)}>{i18nMsg('common-close', 'Fermer')}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
