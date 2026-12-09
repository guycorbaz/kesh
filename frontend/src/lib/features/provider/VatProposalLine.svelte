<!--
  Story 82-5b (AC-1 à AC-3, #1605) — le code TVA d'une proposition `fee`, `rule` ou `card_group`
  d'un prestataire, ou d'un candidat de règle du rapprochement bancaire : **un seul composant**
  (DRY), rendu une fois par la page commune des prestataires et par les propositions du
  rapprochement, sous « Ce qui sera fait ».

  - La ligne (`vatLineText`) : ce que l'acceptation écrira, selon le **choix effectif** — le code
    proposé, un autre code, ou « Aucune » ; avis (`role="status"`) d'un taux absent, d'un compte
    de TVA non désigné, d'un impôt préalable calculé « à comparer à la pièce ».
  - Le choix : le sélecteur partagé `VatCodeSelect` (81-1d), offert selon `vatChoiceOffered`,
    sur la liste `selectorCodes` ; sa valeur est le choix effectif (`vatCodeIdToSend`), la
    même fonction que le corps envoyé. Le choix remonte par `onchoose` ; la page garde la `Map`.
  - Aucun calcul de TVA à l'écran (C-82-5-17) ; seul le numéro du compte de TVA se lit dans
    `accounts`.

  Identifiants de test : `<idPrefix>-line`, `<idPrefix>-notice`, `<idPrefix>-group-note`, et ceux
  du sélecteur (`<idPrefix>-vat-code`, `-option-<code>`, `-none`, `-others`).
-->
<script lang="ts">
	import { i18nLocale } from '$lib/shared/utils/i18n.svelte';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import type { VatRegistrationState } from '$lib/features/vat-codes/vat-code-visibility';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import type { VatProposalView } from './provider-review.types';
	import {
		cardGroupNoteText,
		selectorCodes,
		vatChoiceOffered,
		vatCodeIdToSend,
		vatLineText,
		vatSelectLabelText,
		type VatChoice,
		type VatCodableKind,
	} from './vat-proposal';

	interface Props {
		/** Le genre de la proposition (`card_group` : texte des frais « sans code »). */
		kind: VatCodableKind;
		/** Le code proposé par la revue ; absent : aucun code proposé. */
		vat?: VatProposalView;
		/** La liste des codes lue (`GET /vat-codes`, sans date) ; `[]` : lecture en échec. */
		codes: readonly VatCodeResponse[];
		/** La liste des codes est encore en vol : rien n'est dit de l'absence du code proposé. */
		codesPending?: boolean;
		/**
		 * Les comptes du plan chargés par la page (compte de TVA, compte de contrepartie).
		 * fx-filtre-comptes : exempté — liste de lecture, jamais offerte au choix : le compte en
		 * devise y est justement jugé (`isForeignCurrencyAccount`, `vatChoiceOffered`).
		 */
		accounts: readonly AccountResponse[];
		/** Le compte de contrepartie de la proposition. */
		counterpartyAccountId: number | null;
		/** L'inscription à la TVA à la date de la proposition. */
		registration: VatRegistrationState;
		/** La devise de la transaction. */
		transactionCurrency: string;
		/** La transaction qui identifie la proposition (nom accessible du sélecteur). */
		transactionId: number;
		/** Le choix fait : un code, `null` (« Aucune »), `undefined` (aucun). */
		choice: VatChoice;
		/** Appelé au choix d'un code ou d'« Aucune ». */
		onchoose: (id: number | null) => void;
		/** Préfixe des `id` et `data-testid`, unique sur la page. */
		idPrefix: string;
		disabled?: boolean;
	}

	let {
		kind,
		vat = undefined,
		codes,
		codesPending = false,
		accounts,
		counterpartyAccountId,
		registration,
		transactionCurrency,
		transactionId,
		choice,
		onchoose,
		idPrefix,
		disabled = false,
	}: Props = $props();

	const counterparty = $derived(
		counterpartyAccountId === null ? undefined : accounts.find((a) => a.id === counterpartyAccountId),
	);
	const offerts = $derived(selectorCodes(codes, vat));
	const offered = $derived(vatChoiceOffered({ vat, codes, registration, counterparty }));
	const value = $derived(vatCodeIdToSend(vat, choice));
	const texts = $derived(
		vatLineText({
			kind,
			vat,
			choice,
			codes,
			selectorCodes: offerts,
			codesPending,
			accounts,
			transactionCurrency,
			locale: i18nLocale(),
		}),
	);
	// La provenance n'est dite que tant que la valeur est le code proposé, non choisi.
	const provenance = $derived(
		vat !== undefined && choice === undefined && value === vat.vatCodeId ? (vat.source ?? null) : null,
	);
</script>

{#if offered || texts.lines.length > 0 || texts.notices.length > 0}
	<div class="mt-1 space-y-1 text-xs" data-testid="{idPrefix}-vat">
		{#if offered}
			<div class="max-w-md">
				<VatCodeSelect
					{value}
					codes={offerts}
					method={vat?.method ?? null}
					jurisdiction="CH"
					accountType={counterparty?.accountType ?? null}
					accountDefault={counterparty?.defaultVatCodeId ?? null}
					{provenance}
					{idPrefix}
					label={vatSelectLabelText(transactionId)}
					{disabled}
					{onchoose}
				/>
			</div>
		{/if}
		{#each texts.lines as line, i (i)}
			<p class="text-text-muted" data-testid="{idPrefix}-line">{line}</p>
		{/each}
		{#each texts.notices as notice, i (i)}
			<p class="rounded border border-amber-300 bg-amber-50 px-2 py-1 text-amber-900" role="status" data-testid="{idPrefix}-notice">
				{notice}
			</p>
		{/each}
		{#if kind === 'card_group'}
			<p class="text-text-muted" data-testid="{idPrefix}-group-note">{cardGroupNoteText()}</p>
		{/if}
	</div>
{/if}
