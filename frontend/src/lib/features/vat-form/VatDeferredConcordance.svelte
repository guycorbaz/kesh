<!--
  Story 87-3b (AC-9 à AC-11, C-3b-5, C-3b-6, C-3b-11) — le bloc « Comptes différés » de la
  concordance : le solde de chaque compte de TVA différée, les pièces ouvertes qui l'expliquent et la
  différence, tels que servis par 87-3a (AC-13) ; puis les écarts. Rien n'est calculé ici, hors le
  pied d'affichage des écarts d'un compte (somme décimale exacte), montré à côté de la différence
  servie.

  Le signal de l'AC-10 : une transition du changement de mode proposée et non passée ne crée aucun
  écart (le rapprochement est structurel) ; c'est donc l'état de la transition, lu une fois, qui le
  déclenche, quel que soit le statut du bloc. Le lien mène à la première période, où le panneau est
  le premier élément sous les sélecteurs (l'écran réécrit l'adresse sans fragment) ; sur la période 1
  elle-même, le clic fait défiler le panneau dans la vue.
-->
<script lang="ts">
	import * as Table from '$lib/components/ui/table';
	import { Amount } from '$lib/components/ui/amount';
	import { Notice } from '$lib/components/ui/notice';
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { getVatModeTransition } from '$lib/features/vat-mode-transition/vat-mode-transition.api';
	import { aCorrigerSansEtrePassee } from '$lib/features/vat-mode-transition/vat-mode-transition-state';
	import { pieceHref, pieceKindLabel } from '$lib/features/vat-mode-transition/vat-mode-transition-labels';
	import { buildVatFormSearch } from './vat-form-url';
	import { sumAmounts } from './vat-form-sum';
	import type { DeferredConcordance, DeferredConcordanceDiscrepancy } from './vat-concordance.types';

	interface Props {
		deferredAccounts: DeferredConcordance;
		/** L'année : lecture de la transition (AC-10) et adresse de son panneau. */
		year: number;
		/** La période : seulement le choix du geste du lien (défilement sur la période 1). */
		period: number;
		/** Bornes des liens de compte, celles de la période servie, telles quelles. */
		from: string;
		to: string;
	}

	let { deferredAccounts, year, period, from, to }: Props = $props();

	/** La transition est proposée, avec des pièces, et non passée (AC-10). */
	let signal = $state(false);
	let jeton: object | null = null;

	$effect(() => {
		const y = year;
		const t = {};
		jeton = t;
		signal = false;
		getVatModeTransition(y).then(
			(v) => {
				if (jeton === t) signal = aCorrigerSansEtrePassee(v);
			},
			() => {
				// Une erreur de cette lecture ne montre rien de plus et ne casse pas le bloc.
			},
		);
	});

	const lienDuPanneau = $derived(`/vat?${buildVatFormSearch({ year, period: 1, box: null, rate: null })}`);

	function versLePanneau(e: MouseEvent): void {
		if (period !== 1) return;
		e.preventDefault();
		document.getElementById('vat-mode-transition')?.scrollIntoView?.({ block: 'start' });
	}

	function kindLabel(kind: string): string {
		switch (kind) {
			case 'unattributed_line':
				return i18nMsg(
					'vat-form-concordance-deferred-kind-unattributed-line',
					'ligne d’un compte différé sans pièce ni transition',
				);
			case 'closed_piece_remaining':
				return i18nMsg(
					'vat-form-concordance-deferred-kind-closed-piece-remaining',
					'pièce soldée dont le reste différé n’est pas nul',
				);
			case 'negative_remaining':
				return i18nMsg('vat-form-concordance-deferred-kind-negative-remaining', 'reste différé de sens contraire');
			case 'reversed_after_date':
				return i18nMsg(
					'vat-form-concordance-deferred-kind-reversed-after-date',
					'contre-passation postérieure à la période',
				);
			// Story 87-6a1 (revue P1, M-3) — la TVA remise au différé après le passage au convenu.
			case 'remaining_after_transition':
				return i18nMsg(
					'vat-form-concordance-deferred-kind-remaining-after-transition',
					'TVA restée au compte différé dans une année en contre-prestations convenues, que le décompte ne compte qu’au règlement de la pièce',
				);
			default:
				return kind;
		}
	}

	function compte(accountId: number): string {
		const a = deferredAccounts.accounts.find((c) => c.accountId === accountId);
		return a ? `${a.number} ${a.name}` : String(accountId);
	}

	/**
	 * Le texte du lien d'une écriture : son numéro et son exercice (le numéro repart à 1 à chaque
	 * exercice), servis depuis la revue P1 ; à défaut (serveur antérieur), « Voir l'écriture ».
	 */
	function ecritureLabel(d: DeferredConcordanceDiscrepancy): string {
		if (d.entryNumber == null) return i18nMsg('vat-form-concordance-deferred-entry-link', 'Voir l’écriture');
		return d.fiscalYearName
			? i18nMsg('vat-form-concordance-deferred-entry-number-year', 'n° { $number } ({ $year })', {
					number: d.entryNumber,
					year: d.fiscalYearName,
				})
			: i18nMsg('vat-form-concordance-deferred-entry-number', 'n° { $number }', { number: d.entryNumber });
	}

	/** Revue P2 (L-3) — une pièce nommée : son genre, puis son numéro s'il est servi (forme du panneau). */
	function pieceLabel(p: { kind: string; label?: string }): string {
		return p.label ? `${pieceKindLabel(p.kind)} ${p.label}` : pieceKindLabel(p.kind);
	}

	/** Le pied d'affichage d'un compte : la somme exacte de ses écarts (égale à la différence servie). */
	function sommeDesEcarts(accountId: number): string {
		const s = sumAmounts(deferredAccounts.discrepancies.filter((d) => d.accountId === accountId).map((d) => d.amount));
		return s === null ? '—' : formatReportAmount(s);
	}
</script>

<div class="mb-3 rounded border p-3" data-testid="vat-concordance-deferred" data-status={deferredAccounts.status}>
	<h4 class="font-semibold">{i18nMsg('vat-form-concordance-deferred-title', 'Comptes différés')}</h4>
	<p class="mb-1 text-sm" data-testid="vat-concordance-deferred-as-of">
		{i18nMsg('vat-form-concordance-deferred-as-of', 'Soldes au { $date }.', { date: formatSwissDate(deferredAccounts.asOf) })}
	</p>

	{#if signal}
		<div class="mb-2">
		<Notice tone="attention" data-testid="vat-concordance-deferred-transition">
			{i18nMsg(
				'vat-form-concordance-deferred-transition-pending',
				'La transition du changement de mode de { $year } n’est pas passée : les comptes différés et le formulaire ne la contiennent pas encore.',
				{ year: String(year) },
			)}
			{' '}<a class={LINK_CLASS} href={lienDuPanneau} onclick={versLePanneau} data-testid="vat-concordance-deferred-transition-link"
				>{i18nMsg('vat-form-concordance-deferred-transition-link', 'Voir la transition')}</a
			>
		</Notice>
		</div>
	{/if}

	<Table.Root data-testid="vat-concordance-deferred-accounts">
		<Table.Header>
			<Table.Row>
				<Table.Head scope="col">{i18nMsg('vat-form-concordance-deferred-col-account', 'Compte')}</Table.Head>
				<Table.Head scope="col" class="text-right">{i18nMsg('vat-form-concordance-deferred-col-balance', 'Solde')}</Table.Head>
				<Table.Head scope="col" class="text-right">{i18nMsg('vat-form-concordance-deferred-col-open-pieces', 'Pièces ouvertes')}</Table.Head>
				<Table.Head scope="col" class="text-right">{i18nMsg('vat-form-concordance-deferred-col-difference', 'Différence')}</Table.Head>
				<Table.Head scope="col" class="text-right">{i18nMsg('vat-form-concordance-deferred-col-sum', 'Somme des écarts')}</Table.Head>
			</Table.Row>
		</Table.Header>
		<Table.Body>
			{#each deferredAccounts.accounts as a (a.accountId)}
				<Table.Row data-testid="vat-concordance-deferred-account">
					<Table.Cell>
						<AccountLink accountId={a.accountId} number={a.number} {from} {to} testId="vat-concordance-deferred-account-{a.accountId}" />
						{' '}<span>{a.name}</span>
					</Table.Cell>
					<Table.Cell class="text-right"><Amount value={formatReportAmount(a.balance)} /></Table.Cell>
					<Table.Cell class="text-right"><Amount value={formatReportAmount(a.openPieces)} /></Table.Cell>
					<Table.Cell class="text-right" data-testid="vat-concordance-deferred-difference-{a.accountId}"
						><Amount value={formatReportAmount(a.difference)} /></Table.Cell
					>
					<Table.Cell class="text-right" data-testid="vat-concordance-deferred-sum-{a.accountId}"
						><Amount value={sommeDesEcarts(a.accountId)} /></Table.Cell
					>
				</Table.Row>
			{/each}
		</Table.Body>
	</Table.Root>

	<p class="my-2 font-medium" data-testid="vat-concordance-deferred-status">
		{deferredAccounts.status === 'balanced'
			? i18nMsg('vat-form-concordance-deferred-status-balanced', 'Le solde des comptes différés s’explique par les pièces ouvertes.')
			: deferredAccounts.status === 'discrepancies'
				? i18nMsg('vat-form-concordance-deferred-status-discrepancies', 'Écarts à examiner.')
				: deferredAccounts.status}
	</p>

	{#if deferredAccounts.discrepancies.length > 0}
		<Table.Root data-testid="vat-concordance-deferred-discrepancies">
			<Table.Header>
				<Table.Row>
					<Table.Head scope="col">{i18nMsg('vat-form-concordance-deferred-col-kind', 'Genre')}</Table.Head>
					<Table.Head scope="col">{i18nMsg('vat-form-concordance-deferred-col-account', 'Compte')}</Table.Head>
					<Table.Head scope="col" class="text-right">{i18nMsg('vat-form-concordance-deferred-col-amount', 'Montant')}</Table.Head>
					<Table.Head scope="col">{i18nMsg('vat-form-concordance-deferred-col-entry', 'Écriture')}</Table.Head>
					<Table.Head scope="col">{i18nMsg('vat-form-concordance-deferred-col-pieces', 'Pièces')}</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each deferredAccounts.discrepancies as d, i (i)}
					<Table.Row data-testid="vat-concordance-deferred-discrepancy" data-kind={d.kind}>
						<Table.Cell class="whitespace-normal" data-testid="vat-concordance-deferred-kind">{kindLabel(d.kind)}</Table.Cell>
						<Table.Cell class="whitespace-normal">{compte(d.accountId)}</Table.Cell>
						<Table.Cell class="text-right"><Amount value={formatReportAmount(d.amount)} /></Table.Cell>
						<Table.Cell>
							{#if d.entryId !== undefined}
								<EntryLink entryId={d.entryId} label={ecritureLabel(d)} lineId={d.lineId ?? null} testId="vat-concordance-deferred-entry-{i}" />
							{/if}
						</Table.Cell>
						<!-- Les pièces peuvent être nombreuses : la cellule passe à la ligne, rien n'est coupé. -->
						<Table.Cell class="min-w-48 whitespace-normal">
							{#each d.pieces ?? [] as p, j (j)}
								{@const href = pieceHref(p.kind, p.id)}
								{j > 0 ? ', ' : ''}{#if href}<a class={LINK_CLASS} {href}>{pieceLabel(p)}</a>{:else}{pieceLabel(p)}{/if}
							{/each}
						</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
	{/if}

	<p class="mt-2 text-sm text-muted-foreground">
		{i18nMsg(
			'vat-form-concordance-deferred-nature',
			'Le bloc vérifie que chaque ligne s’explique par une pièce ouverte, une transition ou un règlement ; il ne recalcule pas la TVA différée de chaque pièce.',
		)}
	</p>
</div>
