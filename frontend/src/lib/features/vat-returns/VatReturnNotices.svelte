<!--
  Story 84-4b (AC-5, C-4b-8) — les `notices` de la réponse d'un geste (réouverture, création du
  rectificatif, dépôt) : une phrase par notice (`vatReturnNoticeLabel`), ce que la concordance a déjà
  déclaré pour la période (`declaredDelta`, rien s'il est vide) et le lien d'action
  (`vatReturnNoticeAction`). Signaler, jamais bloquer : **aucun geste n'est fait d'office**. Les
  notices ne se relisent pas : le serveur ne les rend qu'au geste.
-->
<script lang="ts">
	import { vatReturnNoticeAction, vatReturnNoticeDeclaredDelta, vatReturnNoticeLabel } from './vat-returns-labels';
	import type { VatReturnNotice } from './vat-returns.types';

	interface Props {
		notices: readonly VatReturnNotice[];
		/** Le `data-testid` du bloc. */
		testId?: string;
		/** Le `data-testid` de chaque notice. */
		itemTestId?: string;
		/** `role="status"` sur chaque notice plutôt que sur le bloc (dialogue du dépôt de 84-3b). */
		statusPerItem?: boolean;
		/**
		 * Story 84-5 (intégration) : la phrase d'une notice ; absente, `vatReturnNoticeLabel`. Le dépôt
		 * d'une concordance annuelle y passe `vatAnnualNoticeLabel` (ses notices ne sont pas celles
		 * d'une période) ; `declaredDelta` et le lien d'action restent ceux de ce composant.
		 */
		label?: (notice: VatReturnNotice) => string;
		/**
		 * Story tva4b-5 (C-5-14) — `role="alert"` sur le bloc (les blocages d'une proposition
		 * d'écriture de décompte) ; défaut `false`, appels existants inchangés.
		 */
		alert?: boolean;
		/** Story 86-5b (passe P4, M2) — la méthode du décompte, pour les chiffres de `declaredDelta`. */
		method?: string;
	}

	let {
		notices,
		testId = 'vat-return-reopen-notices',
		itemTestId = 'vat-return-notice',
		statusPerItem = false,
		label = vatReturnNoticeLabel,
		alert = false,
		method = 'effective',
	}: Props = $props();
</script>

{#if notices.length > 0}
	<div class="space-y-2" role={alert ? 'alert' : statusPerItem ? undefined : 'status'} data-testid={testId}>
		{#each notices as n, i (`${n.code}-${i}`)}
			{@const lien = vatReturnNoticeAction(n)}
			{@const declare = vatReturnNoticeDeclaredDelta(n, method)}
			<div
				class="rounded border border-warning bg-warning-soft p-3 text-sm"
				role={statusPerItem ? 'status' : undefined}
				data-code={n.code}
				data-testid={itemTestId}
			>
				<p>{label(n)}</p>
				{#if declare.length > 0}
					<ul class="mt-1 list-disc pl-5" data-testid="vat-return-notice-declared">
						{#each declare as d, j (`${d.box}-${j}`)}
							<li>{d.box} {d.label} : <span class="tabular-nums">{d.amount}</span></li>
						{/each}
					</ul>
				{/if}
				{#if lien}
					<p class="mt-1"><a class="text-primary underline" href={lien.href} data-testid="vat-return-notice-link">{lien.label}</a></p>
				{/if}
			</div>
		{/each}
	</div>
{/if}
