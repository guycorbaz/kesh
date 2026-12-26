<!--
@component
Story 86-4b (AC-1, C-4-9, C-4b-2) — l'avis de méthode d'un document en TDFN ou au taux forfaitaire
(contre-prestation convenue) : la facture se comptabilise TVA comprise, sans ligne de TVA ; la facture
fournisseur n'a aucun impôt préalable ; l'avoir reprend la vente TVA comprise.

**Présentatif** : il ne lit rien seul. L'appelant lui passe le statut TVA **de la date de son champ**
(`statusNow` du formulaire, jamais `vat.status` brut, qui garde la date d'avant pendant une lecture) ;
l'avis n'existe que si `parTdfn(status)` est vrai. Aucun taux chiffré (C-0-21) ; la méthode vient
après deux-points, nommée par `vatMethodLabel`.

Forme (charte ME4) : un bandeau de ton *information*, une icône, une phrase, aucune action. Le
composant `Notice` de la charte n'a que le ton `erreur` (Story 101-3) : ce bandeau est posé ici avec
les jetons existants (`info`), à remplacer par `Notice` quand il aura le ton *information*.
-->
<script lang="ts">
	import { Info } from '@lucide/svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import { parTdfn } from './tdfn-method';
	import type { VatStatusResponse } from './vat-settings.types';

	/** Le document : formulaire de facture, de facture fournisseur, dialogue d'avoir. */
	type VatMethodNoticeKind = 'sale' | 'purchase' | 'credit-note';

	interface Props {
		/** Le statut TVA à la date du document, ou `null` (en vol, en échec). */
		status: VatStatusResponse | null;
		kind: VatMethodNoticeKind;
	}

	let { status, kind }: Props = $props();

	// Un site littéral par texte (garde de `i18n-keys.test.ts`) ; la méthode nommée par `vatMethodLabel`.
	const texte = $derived.by((): string | null => {
		if (!parTdfn(status) || !status?.setting) return null;
		const method = vatMethodLabel(status.setting.method);
		switch (kind) {
			case 'sale':
				return i18nMsg(
					'vat-settings-notice-sale',
					'Méthode de l’année : { $method }. La facture affiche le taux légal ; elle se comptabilise TVA comprise, sans ligne de TVA dans l’écriture.',
					{ method },
				);
			case 'purchase':
				return i18nMsg(
					'vat-settings-notice-purchase',
					'Méthode de l’année : { $method }. Aucun impôt préalable ; la TVA facturée entre dans la charge.',
					{ method },
				);
			case 'credit-note':
				return i18nMsg(
					'vat-settings-notice-credit-note',
					'Méthode de l’année : { $method }. L’avoir reprend la vente TVA comprise, sans ligne de TVA.',
					{ method },
				);
		}
	});
</script>

{#if texte !== null}
	<div
		role="note"
		data-testid="vat-method-notice-{kind}"
		class="flex items-start gap-3 rounded-md border border-info/30 bg-info/5 px-4 py-3 text-sm text-info"
	>
		<Info class="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
		<p class="min-w-0 flex-1">{texte}</p>
	</div>
{/if}
