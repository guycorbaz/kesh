<script module lang="ts">
	import { isPositiveSafeInt } from './positive-int';

	/**
	 * L'adresse de la vue d'une écriture : `/journal-entries/<entryId>`, suivie de `?lineId=<n>` si `lineId` est
	 * un entier positif sûr (la ligne surlignée à l'arrivée) ; un `lineId` invalide est omis.
	 */
	export function entryHref(entryId: number, lineId?: number | null): string {
		return isPositiveSafeInt(lineId) ? `/journal-entries/${entryId}?lineId=${lineId}` : `/journal-entries/${entryId}`;
	}
</script>

<script lang="ts">
	// Story 56-5 (AC-1, C-56-5-2 ; D9, D13) — le lien vers une écriture, partagé par les Rapports, la liste des
	// écritures et les postes ouverts. Il ne dépend d'aucune feature : il construit une chaîne d'URL. La vue
	// s'ouvre toujours en lecture (D13), la ligne `lineId` surlignée.
	//
	// **Sans titre** (D9) : son texte (« #12 ») est le nom accessible, lu à côté de la date et du libellé.
	import { LINK_CLASS } from './link-class';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	interface Props {
		/** L'écriture ouverte. */
		entryId: number;
		/** Le texte du lien, celui qu'affichait la page avant le lien (« #12 », « 12 », « Exercice 2026 n° 12 »). */
		label: string;
		/** La ligne à surligner à l'arrivée ; omise si elle n'est pas un entier positif sûr. */
		lineId?: number | null;
		/** `data-testid` du lien. */
		testId?: string;
		/** La classe du lien ; par défaut celle des liens de Kesh (`LINK_CLASS`, D17 de l'Epic 55). */
		linkClass?: string;
		/**
		 * Facultatif : le clic, pour une vue qui navigue elle-même (la pièce du Grand livre, AC-8) ; le lien
		 * reste un vrai lien (`href`), que le navigateur suit avec un modificateur.
		 */
		onclick?: (event: MouseEvent) => void;
		/**
		 * Story 74-4a (D9) — vrai : le lien s'ouvre dans un nouvel onglet (`target="_blank"`, `rel="noopener"`),
		 * mention `sr-only` lue par les lecteurs d'écran. Faux par défaut : rendu inchangé.
		 */
		newTab?: boolean;
	}
	let { entryId, label, lineId = null, testId, linkClass = LINK_CLASS, onclick, newTab = false }: Props = $props();
</script>

<a
	href={entryHref(entryId, lineId)}
	class={linkClass}
	data-testid={testId}
	target={newTab ? '_blank' : undefined}
	rel={newTab ? 'noopener' : undefined}
	{onclick}
	>{label}{#if newTab}<span class="sr-only"
			>{' '}{i18nMsg('common-link-new-tab', "(s'ouvre dans un nouvel onglet)")}</span
		>{/if}</a
>
