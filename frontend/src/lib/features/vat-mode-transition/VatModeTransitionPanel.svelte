<!--
  Story 87-3b (AC-2 à AC-7, C-3b-1 à C-3b-6, C-3b-10) — la transition convenu ↔ reçu de
  l'art. 106 OTVA : l'aperçu pièce par pièce que propose 87-3a, les pièces non corrigées, les
  blocages, la confirmation en un geste, et les écritures passées.

  **Toujours proposée, jamais passée seule** : aucune écriture sans le clic sur *Passer la
  transition* et sa confirmation. Rien n'est calculé ici : lignes, totaux (signés tels que servis)
  et blocages viennent de la réponse (C-3b-5). Le panneau lit `GET /vat-transitions/{year}` à son
  montage et à chaque changement d'année ; seule la réponse de la dernière lecture s'écrit (jeton,
  patron de `RevaluationPanel`).

  Monté dans la page (C-0-16) : aux réglages de TVA (`context = 'settings'`) et à la première
  période du décompte (`context = 'return'`). Le seul dialogue est la confirmation simple.

  Écarts motivés à la charte (Change Log de la story) : pas de pagination (TA4, C-3b-6 : le geste
  porte sur toutes les pièces) ; une valeur inconnue rend un texte générique qui porte le code entre
  parenthèses (ME6/VO3).
-->
<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Table from '$lib/components/ui/table';
	import { Amount } from '$lib/components/ui/amount';
	import { Notice } from '$lib/components/ui/notice';
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { formatSwissDate, formatSwissDateTime } from '$lib/shared/utils/swiss-date';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import { listVatCodes } from '$lib/features/vat-codes/vat-codes.api';
	import { canWriteVatReturns } from '$lib/features/vat-returns/vat-returns-access';
	import { buildVatFormSearch } from '$lib/features/vat-form/vat-form-url';
	import { getVatModeTransition, postVatModeTransition } from './vat-mode-transition.api';
	import { etatDeLaTransition } from './vat-mode-transition-state';
	import {
		blockerAdminLinks,
		blockerLabel,
		directionHelp,
		directionLabel,
		ignoredReasonLabel,
		lineRoleLabel,
		pieceHref,
		pieceKindLabel,
		reasonLabel,
	} from './vat-mode-transition-labels';
	import type { VatModeTransition, VatTransitionLine, VatTransitionTotals } from './vat-mode-transition.types';

	interface Props {
		year: number;
		context: 'settings' | 'return';
		/** Une phrase en tête du panneau (réglages, après l'enregistrement d'un mode changé). */
		message?: string | null;
		/**
		 * La transition est passée depuis ce geste, ou se révèle passée à la relecture d'un refus : la
		 * page relit ce qui en dépend (au décompte, le formulaire et sa concordance).
		 */
		onPosted?: () => void;
	}

	let { year, context, message = null, onPosted }: Props = $props();

	type Etat =
		| { year: number; status: 'loading' }
		| { year: number; status: 'error'; message: string }
		| { year: number; status: 'ok'; vue: VatModeTransition };

	let etat = $state<Etat | null>(null);
	let request = 0;
	/** Le refus du dernier geste, affiché jusqu'à sa fermeture (charte ME2, FO4). */
	let refus = $state<{ message: string; adminLink: boolean } | null>(null);
	let confirmOpen = $state(false);
	let posting = $state(false);

	/** Les codes TVA de la société, lus une fois par date d'écriture. */
	let codes = $state<Map<number, string> | null>(null);
	let codesDate: string | null = null;

	async function lire(y: number): Promise<void> {
		const token = ++request;
		etat = { year: y, status: 'loading' };
		try {
			const vue = await getVatModeTransition(y);
			if (token !== request) return;
			etat = { year: y, status: 'ok', vue };
		} catch (e) {
			if (token !== request) return;
			etat = { year: y, status: 'error', message: errorMessageOf(e) };
		}
	}

	$effect(() => {
		const y = year;
		refus = null;
		void lire(y);
	});

	const vue = $derived(etat?.status === 'ok' && etat.year === year ? etat.vue : null);
	const etatVue = $derived(vue ? etatDeLaTransition(vue) : null);
	const proposition = $derived(vue && etatVue === 'proposed' ? vue.proposal : null);

	$effect(() => {
		const p = proposition;
		const d = vue?.entryDate ?? null;
		// Les codes servent aux lignes de l'aperçu.
		if (p === null || p.pieces.length === 0 || d === null || d === codesDate) return;
		codesDate = d;
		listVatCodes(d).then(
			(liste) => {
				if (codesDate === d) codes = new Map(liste.map((c) => [c.id, c.code]));
			},
			() => {
				// Revue P1 (L-5) : un échec n'est pas retenu — la relecture suivante de la vue réessaie.
				if (codesDate === d) {
					codes = null;
					codesDate = null;
				}
			},
		);
	});

	const role = $derived(authState.currentUser?.role ?? null);
	const peutEcrire = $derived(canWriteVatReturns(role));
	const estAdmin = $derived(role === 'Admin');
	const nbIgnorees = $derived(proposition?.ignored.length ?? 0);
	const peutConfirmer = $derived(
		!!proposition && proposition.pieces.length > 0 && (vue?.blockers.length ?? 0) === 0 && peutEcrire,
	);

	/**
	 * Au décompte (`return`), le panneau ne se voit que s'il a quelque chose à dire (AC-2) : une
	 * proposition, une transition passée, une erreur, ou `method_not_served` (le mode change, Kesh ne le
	 * corrige pas : le taire cacherait un manque). Aux réglages, toujours.
	 */
	const visible = $derived(
		context === 'settings' ||
			refus !== null ||
			etat?.status === 'error' ||
			(vue !== null && (etatVue !== 'not_applicable' || vue.reason === 'method_not_served')),
	);

	function codeDe(id: number): string {
		return codes?.get(id) ?? String(id);
	}

	function montant(v: string): string {
		return formatReportAmount(v);
	}

	function piecesPhrase(n: number): string {
		return n === 1
			? i18nMsg('vat-mode-transition-confirm-pieces-one', '1 pièce corrigée par une écriture au 1er janvier.')
			: i18nMsg('vat-mode-transition-confirm-pieces-other', '{ $count } pièces corrigées, chacune par une écriture au 1er janvier.', {
					count: n,
				});
	}

	function ignoreesPhrase(n: number): string {
		return n === 1
			? i18nMsg('vat-mode-transition-confirm-ignored-one', '1 pièce non corrigée.')
			: i18nMsg('vat-mode-transition-confirm-ignored-other', '{ $count } pièces non corrigées.', { count: n });
	}

	function regularisationPhrase(date: string): string {
		return i18nMsg('vat-mode-transition-regularization', 'Régularisation d’une opération du { $date }', {
			date: formatSwissDate(date),
		});
	}

	function adresseDuDecompte(): string {
		return `/vat?${buildVatFormSearch({ year, period: 1, box: null, rate: null })}`;
	}

	/** Le texte d'un refus de la confirmation (AC-7). */
	function texteDuRefus(e: unknown): string {
		if (isApiError(e)) {
			switch (e.code) {
				case 'VAT_TRANSITION_ALREADY_POSTED':
					return i18nMsg('vat-mode-transition-refusal-already-posted', 'Cette transition vient d’être passée.');
				case 'VAT_TRANSITION_PROPOSAL_CHANGED':
					return i18nMsg(
						'vat-mode-transition-refusal-proposal-changed',
						'Les créances ou dettes ont changé depuis l’aperçu : vérifiez-le de nouveau.',
					);
				case 'VAT_TRANSITION_NOT_YET_DUE': {
					const d = (e.details as { entryDate?: string } | undefined)?.entryDate ?? vue?.entryDate ?? '';
					return i18nMsg(
						'vat-mode-transition-refusal-not-yet-due',
						'La transition se confirme à partir du { $date }.',
						{ date: formatSwissDate(d) },
					);
				}
			}
		}
		return errorMessageOf(e);
	}

	async function confirmer(): Promise<void> {
		if (!proposition || posting) return;
		const empreinte = proposition.fingerprint;
		const y = year;
		posting = true;
		refus = null;
		try {
			const relue = await postVatModeTransition(y, { proposalFingerprint: empreinte });
			confirmOpen = false;
			if (y !== year) return;
			request++;
			etat = { year: y, status: 'ok', vue: relue };
			if (relue.posted) {
				notifySuccess(i18nMsg('vat-mode-transition-posted-toast', 'Transition passée.'));
				onPosted?.();
			}
		} catch (e) {
			confirmOpen = false;
			if (isSettlementOutcomeUnknown(e)) {
				refus = {
					message: i18nMsg(
						'vat-mode-transition-refusal-unknown-outcome',
						'La réponse n’est pas parvenue : l’aperçu a été relu.',
					),
					adminLink: false,
				};
			} else {
				refus = {
					message: texteDuRefus(e),
					adminLink: isApiError(e) && e.code === 'DESIGNATED_ACCOUNT_WRONG_TYPE',
				};
			}
			await lire(y);
			if (y === year && vue?.posted) onPosted?.();
		} finally {
			posting = false;
		}
	}
</script>

{#snippet lignes(liste: VatTransitionLine[], date: string)}
	{#each liste as l, i (i)}
		<Table.Row data-testid="vat-mode-transition-line">
			<Table.Cell colspan={3}></Table.Cell>
			<Table.Cell data-testid="vat-mode-transition-line-account">
				{#if l.accountId !== null && l.accountNumber !== null}
					<AccountLink accountId={l.accountId} number={l.accountNumber} at={{ date }} />
				{:else}
					<span class="text-warning" data-testid="vat-mode-transition-line-unresolved"
						>{i18nMsg('vat-mode-transition-account-unresolved', 'compte à désigner')}</span
					>
				{/if}
			</Table.Cell>
			<Table.Cell class="text-right"><Amount value={montant(l.debit)} /></Table.Cell>
			<Table.Cell class="text-right"><Amount value={montant(l.credit)} /></Table.Cell>
			<Table.Cell>{l.vat ? lineRoleLabel(l.vat.role) : ''}</Table.Cell>
			<Table.Cell class="text-right">
				{#if l.vat?.baseAmount}<Amount value={montant(l.vat.baseAmount)} />{/if}
			</Table.Cell>
			<Table.Cell data-testid="vat-mode-transition-line-code">{l.vat ? codeDe(l.vat.codeId) : ''}</Table.Cell>
		</Table.Row>
	{/each}
{/snippet}

{#snippet pied(totaux: VatTransitionTotals, suffixe: string)}
	<Table.Row>
		<Table.Cell colspan={4} class="font-semibold">{i18nMsg('vat-mode-transition-total-tax-due', 'TVA due')}</Table.Cell>
		<Table.Cell colspan={5} class="text-right" data-testid="vat-mode-transition-total-tax-due{suffixe}"
			><Amount value={montant(totaux.taxDue)} strong /></Table.Cell
		>
	</Table.Row>
	<Table.Row>
		<Table.Cell colspan={4} class="font-semibold">{i18nMsg('vat-mode-transition-total-input-tax', 'Impôt préalable')}</Table.Cell>
		<Table.Cell colspan={5} class="text-right" data-testid="vat-mode-transition-total-input-tax{suffixe}"
			><Amount value={montant(totaux.inputTax)} strong /></Table.Cell
		>
	</Table.Row>
{/snippet}

<section
	id="vat-mode-transition"
	class="scroll-mt-20 rounded-lg border p-4"
	data-testid="vat-mode-transition-panel"
	data-context={context}
	data-state={etat === null || etat.status !== 'ok' ? (etat?.status ?? 'loading') : etatVue}
	aria-labelledby="vat-mode-transition-heading-{year}"
	hidden={!visible}
>
	<h2 id="vat-mode-transition-heading-{year}" class="mb-2 text-lg font-semibold">
		{i18nMsg('vat-mode-transition-title', 'Transition du mode de décompte { $year }', { year: String(year) })}
	</h2>

	{#if message}
		<p class="mb-2 font-medium" role="status" data-testid="vat-mode-transition-message">{message}</p>
	{/if}

	{#if refus}
		<div class="mb-3">
			<Notice tone="erreur" data-testid="vat-mode-transition-refusal">
				{refus.message}
				{#if refus.adminLink && estAdmin}
					<a class={LINK_CLASS} href="/settings/invoicing" data-testid="vat-mode-transition-refusal-link"
						>{i18nMsg('vat-mode-transition-link-invoicing', 'Facturation')}</a
					>
				{/if}
				{#snippet action()}
					<Button variant="outline" size="sm" data-testid="vat-mode-transition-refusal-close" onclick={() => (refus = null)}>
						{i18nMsg('common-close', 'Fermer')}
					</Button>
				{/snippet}
			</Notice>
		</div>
	{/if}

	{#if etat === null || etat.status === 'loading' || etat.year !== year}
		<p role="status" data-testid="vat-mode-transition-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if etat.status === 'error'}
		<Notice tone="erreur" data-testid="vat-mode-transition-error">
			{etat.message}
			{#snippet action()}
				<Button variant="outline" size="sm" data-testid="vat-mode-transition-retry" onclick={() => lire(year)}>
					{i18nMsg('vat-mode-transition-retry', 'Réessayer')}
				</Button>
			{/snippet}
		</Notice>
	{:else if vue && etatVue === 'invalid'}
		<Notice tone="erreur" data-testid="vat-mode-transition-error">
			{i18nMsg('vat-mode-transition-invalid', 'La réponse du serveur ne se lit pas : rechargez la page.')}
		</Notice>
	{:else if vue && etatVue === 'not_applicable'}
		{#if context === 'settings' || vue.reason === 'method_not_served'}
			<p data-testid="vat-mode-transition-not-applicable" data-reason={vue.reason}>{reasonLabel(vue.reason ?? '', year)}</p>
		{/if}
	{:else if vue && etatVue === 'posted' && vue.posted}
		<div data-testid="vat-mode-transition-posted">
			<p class="mb-2">
				{#if vue.direction}
					{i18nMsg(
						'vat-mode-transition-posted-sentence',
						'La transition { $direction } au 1er janvier { $year } est passée le { $at }.',
						{ direction: directionLabel(vue.direction), year: String(year), at: formatSwissDateTime(vue.posted.postedAt) },
					)}
				{:else}
					{i18nMsg(
						'vat-mode-transition-posted-sentence-no-direction',
						'La transition du changement de mode de { $year } au 1er janvier { $year } est passée le { $at }.',
						{ year: String(year), at: formatSwissDateTime(vue.posted.postedAt) },
					)}
				{/if}
				{#if vue.posted.postedBy.trim() !== ''}
					{' '}{i18nMsg('vat-mode-transition-posted-by', 'Par : { $by }.', { by: vue.posted.postedBy })}
				{/if}
			</p>
			{#if vue.reason}
				<div class="mb-2">
					<Notice tone="attention" data-testid="vat-mode-transition-posted-mismatch">
						{i18nMsg(
							'vat-mode-transition-posted-mismatch',
							'Le mode de { $year } ne diffère plus de celui de { $previous } : cette transition ne correspond plus aux réglages ; contre-passez-la si le changement est abandonné.',
							{ year: String(year), previous: String(year - 1) },
						)}
					</Notice>
				</div>
			{/if}
			<ul class="mb-2 list-disc pl-5 text-sm" data-testid="vat-mode-transition-entries">
				{#each vue.posted.entries as e (e.journalEntryId)}
					{@const href = pieceHref(e.pieceKind, e.pieceId)}
					<li data-testid="vat-mode-transition-entry">
						<EntryLink entryId={e.journalEntryId} label={i18nMsg('vat-mode-transition-entry-number', 'Écriture n° { $number }', { number: e.entryNumber })} testId="vat-mode-transition-entry-{e.journalEntryId}" />
						{' — '}
						{pieceKindLabel(e.pieceKind)}{' '}{#if href}<a class={LINK_CLASS} {href} data-testid="vat-mode-transition-entry-piece">{e.pieceLabel ?? i18nMsg('vat-mode-transition-piece-unnumbered', 'sans numéro')}</a>{:else}{e.pieceLabel ?? ''}{/if}{#if e.entryDate !== vue.entryDate}{' — '}{regularisationPhrase(e.entryDate)}{/if}
					</li>
				{/each}
			</ul>
			<p class="text-sm" data-testid="vat-mode-transition-cancel-help">
				{i18nMsg(
					'vat-mode-transition-cancel-help',
					'Pour l’annuler, contre-passez une écriture de chaque pièce : ses autres écritures de cette transition sont contre-passées avec elle, chacune à sa date. Si une facture a été réglée ou reprise depuis, Kesh vous avertit. Contre-passée en entier, la transition se propose de nouveau et tient compte des paiements enregistrés entre-temps.',
				)}
			</p>
		</div>
	{:else if vue && proposition}
		<div data-testid="vat-mode-transition-proposed">
			<p class="mb-1 font-medium" data-testid="vat-mode-transition-direction">
				{i18nMsg('vat-mode-transition-proposed-sentence', 'Transition { $direction }, écriture au { $date }.', {
					direction: directionLabel(vue.direction ?? ''),
					date: formatSwissDate(vue.entryDate),
				})}
			</p>
			{#if directionHelp(vue.direction ?? '')}
				<p class="mb-1 text-sm">{directionHelp(vue.direction ?? '')}</p>
			{/if}
			<p class="mb-3 text-sm">
				{i18nMsg(
					'vat-mode-transition-help-one-entry',
					'Une écriture par pièce au 1er janvier, plus une par règlement postérieur à la première période de décompte ; rien n’est passé sans votre confirmation.',
				)}
			</p>

			{#if proposition.pieces.length === 0}
				<p class="mb-2" data-testid="vat-mode-transition-empty">
					{i18nMsg('vat-mode-transition-empty', 'Aucune créance ni dette ouverte à corriger au 31 décembre.')}
				</p>
			{:else}
				<Table.Root data-testid="vat-mode-transition-table">
					<Table.Header>
						<Table.Row>
							<Table.Head scope="col">{i18nMsg('vat-mode-transition-col-kind', 'Genre')}</Table.Head>
							<Table.Head scope="col">{i18nMsg('vat-mode-transition-col-piece', 'Pièce')}</Table.Head>
							<Table.Head scope="col" class="text-right">{i18nMsg('vat-mode-transition-col-due', 'Reste dû')}</Table.Head>
							<Table.Head scope="col">{i18nMsg('vat-mode-transition-col-account', 'Compte')}</Table.Head>
							<Table.Head scope="col" class="text-right">{i18nMsg('vat-mode-transition-col-debit', 'Débit')}</Table.Head>
							<Table.Head scope="col" class="text-right">{i18nMsg('vat-mode-transition-col-credit', 'Crédit')}</Table.Head>
							<Table.Head scope="col">{i18nMsg('vat-mode-transition-col-role', 'Rôle')}</Table.Head>
							<!-- Se coupe à une espace si la place manque (allemand). -->
							<Table.Head scope="col" class="text-right whitespace-normal">{i18nMsg('vat-mode-transition-col-base', 'Base déclarée')}</Table.Head>
							<Table.Head scope="col">{i18nMsg('vat-mode-transition-col-code', 'Code TVA')}</Table.Head>
						</Table.Row>
					</Table.Header>
					<Table.Body>
						{#each proposition.pieces as p (`${p.kind}-${p.id}`)}
							{@const href = pieceHref(p.kind, p.id)}
							<Table.Row data-testid="vat-mode-transition-piece" data-kind={p.kind}>
								<Table.Cell>{pieceKindLabel(p.kind)}</Table.Cell>
								<Table.Cell>
									{#if href}<a class={LINK_CLASS} {href} data-testid="vat-mode-transition-piece-link">{p.label}</a>{:else}{p.label}{/if}
								</Table.Cell>
								<Table.Cell class="text-right"><Amount value={montant(p.due)} /></Table.Cell>
								<Table.Cell colspan={6}></Table.Cell>
							</Table.Row>
							{@render lignes(p.lines, vue.entryDate)}
							{#each p.regularizations as g (g.settlementJournalEntryId)}
								<Table.Row data-testid="vat-mode-transition-regularization">
									<Table.Cell colspan={3}></Table.Cell>
									<Table.Cell colspan={6}>
										{regularisationPhrase(g.entryDate)}
										{#if g.settlementEntryNumber !== null}
											{' — '}<EntryLink entryId={g.settlementJournalEntryId} label={i18nMsg('vat-mode-transition-entry-number', 'Écriture n° { $number }', { number: g.settlementEntryNumber })} testId="vat-mode-transition-regularization-{g.settlementJournalEntryId}" />
										{/if}
									</Table.Cell>
								</Table.Row>
								{@render lignes(g.lines, g.entryDate)}
							{/each}
						{/each}
					</Table.Body>
					<Table.Footer>
						{#if proposition.regularizationTotals}
							<Table.Row><Table.Cell colspan={9} class="text-sm">{i18nMsg('vat-mode-transition-totals-january', 'Au 1er janvier')}</Table.Cell></Table.Row>
						{/if}
						{@render pied(proposition.totals, '')}
						{#if proposition.regularizationTotals}
							<Table.Row
								><Table.Cell colspan={9} class="text-sm"
									>{i18nMsg('vat-mode-transition-totals-regularizations', 'Régularisations, à la date des opérations')}</Table.Cell
								></Table.Row
							>
							{@render pied(proposition.regularizationTotals, '-regularizations')}
						{/if}
					</Table.Footer>
				</Table.Root>
			{/if}

			{#if proposition.ignored.length > 0}
				<div class="mt-3" data-testid="vat-mode-transition-ignored">
					<h3 class="font-semibold">{i18nMsg('vat-mode-transition-ignored-title', 'Pièces non corrigées')}</h3>
					<ul class="list-disc pl-5 text-sm">
						{#each proposition.ignored as g (`${g.kind}-${g.id}`)}
							{@const href = pieceHref(g.kind, g.id)}
							<li data-testid="vat-mode-transition-ignored-item" data-reason={g.reason}>
								{pieceKindLabel(g.kind)}
								{' '}{#if href}<a class={LINK_CLASS} {href}>{g.label}</a>{:else}{g.label}{/if}{' — '}{ignoredReasonLabel(g)}
								{#if g.reason === 'not_coded'}
									{' '}<a class={LINK_CLASS} href="/journal-entries/vat-recoding" data-testid="vat-mode-transition-recoding-link"
										>{i18nMsg('vat-mode-transition-recoding-link', 'Recoder la TVA des écritures')}</a
									>
								{/if}
							</li>
						{/each}
					</ul>
				</div>
			{/if}

			{#if vue.pendingYears.length > 0 && vue.blockingYear === null}
				<div class="mt-3">
					<Notice tone="attention" data-testid="vat-mode-transition-pending-years">
						{i18nMsg(
							'vat-mode-transition-pending-years',
							'Transition non passée pour : { $years }. Elle est sans effet sur celle-ci : aucune facture n’est concernée par les deux. Si vous l’avez déjà déclarée hors de Kesh, vous n’avez rien à faire ; sinon, passez-la aussi.',
							{ years: vue.pendingYears.join(', ') },
						)}
					</Notice>
				</div>
			{/if}

			{#if vue.blockers.length > 0}
				<!-- Revue P1 (L-3) : chaque blocage, un avis d'attention (charte ME4) ; L-9 : à qui n'a pas
				     l'écran d'administration, une phrase dit de s'adresser à un administrateur. -->
				<div class="mt-3 flex flex-col gap-2" data-testid="vat-mode-transition-blockers">
					{#each vue.blockers as b (b)}
						<Notice tone="attention" data-testid="vat-mode-transition-blocker-{b}">
							{blockerLabel(b, vue)}
							{#if b === 'period_filed'}
								{' '}<a class={LINK_CLASS} href={adresseDuDecompte()} data-testid="vat-mode-transition-blocker-link"
									>{i18nMsg('vat-mode-transition-link-return', 'Décompte de la période')}</a
								>
							{:else if estAdmin}
								{#each blockerAdminLinks(b) as lien (lien.href)}
									{' '}<a class={LINK_CLASS} href={lien.href} data-testid="vat-mode-transition-blocker-link">{lien.label}</a>
								{/each}
							{:else if blockerAdminLinks(b).length > 0}
								{' '}{i18nMsg('vat-mode-transition-blocker-ask-admin', 'Demandez-le à un administrateur.')}
							{/if}
						</Notice>
					{/each}
				</div>
			{/if}

			{#if proposition.pieces.length > 0}
				<div class="mt-3 flex justify-end">
					{#if peutEcrire}
						<Button
							type="button"
							data-testid="vat-mode-transition-confirm"
							disabled={!peutConfirmer || posting}
							onclick={() => (confirmOpen = true)}
						>
							{i18nMsg('vat-mode-transition-confirm', 'Passer la transition')}
						</Button>
					{:else}
						<p class="text-sm text-muted-foreground" data-testid="vat-mode-transition-read-only">
							{i18nMsg('vat-mode-transition-read-only', 'Seul un Comptable ou un Administrateur peut passer ces écritures.')}
						</p>
					{/if}
				</div>
			{/if}
		</div>

		<Dialog.Root open={confirmOpen} onOpenChange={(v) => { if (!posting) confirmOpen = v; }}>
			<Dialog.Content
				data-testid="vat-mode-transition-dialog"
				escapeKeydownBehavior={posting ? 'ignore' : 'close'}
				interactOutsideBehavior={posting ? 'ignore' : 'close'}
				showCloseButton={!posting}
			>
				<Dialog.Header>
					<Dialog.Title>{i18nMsg('vat-mode-transition-dialog-title', 'Passer la transition de { $year } ?', { year: String(year) })}</Dialog.Title>
					<Dialog.Description>
						{i18nMsg('vat-mode-transition-proposed-sentence', 'Transition { $direction }, écriture au { $date }.', {
							direction: directionLabel(vue.direction ?? ''),
							date: formatSwissDate(vue.entryDate),
						})}
					</Dialog.Description>
				</Dialog.Header>
				<div class="flex flex-col gap-1 text-sm">
					<p data-testid="vat-mode-transition-dialog-pieces">{piecesPhrase(proposition.pieces.length)}</p>
					{#if nbIgnorees > 0}
						<p data-testid="vat-mode-transition-dialog-ignored">{ignoreesPhrase(nbIgnorees)}</p>
					{/if}
					<p data-testid="vat-mode-transition-dialog-totals">
						{i18nMsg('vat-mode-transition-dialog-totals', 'TVA due : { $taxDue } ; impôt préalable : { $inputTax }.', {
							taxDue: montant(proposition.totals.taxDue),
							inputTax: montant(proposition.totals.inputTax),
						})}
					</p>
					{#if proposition.regularizationTotals}
						<p data-testid="vat-mode-transition-dialog-regularizations">
							{i18nMsg('vat-mode-transition-dialog-regularizations', 'Régularisations des opérations postérieures à la première période, chacune à sa date — TVA due : { $taxDue } ; impôt préalable : { $inputTax }.', {
								taxDue: montant(proposition.regularizationTotals.taxDue),
								inputTax: montant(proposition.regularizationTotals.inputTax),
							})}
						</p>
					{/if}
					<p>
						{i18nMsg(
							'vat-mode-transition-dialog-once',
							'La transition ne se passe qu’une fois pour l’année ; elle s’annule par la contre-passation de ses écritures.',
						)}
					</p>
					<!-- Story 87-7c (AC-3) — Kesh ne peut pas savoir qu'un paiement manque : il le rappelle. -->
					<p class="font-medium" data-testid="vat-mode-transition-dialog-payments-first">
						{i18nMsg(
							'vat-mode-transition-dialog-payments-first',
							'Enregistrez d’abord tous les paiements de { $previous }, y compris ceux que vous lirez sur les relevés de janvier.',
							{ previous: String(year - 1) },
						)}
					</p>
				</div>
				<Dialog.Footer>
					<Button variant="outline" disabled={posting} data-testid="vat-mode-transition-dialog-cancel" onclick={() => (confirmOpen = false)}>
						{i18nMsg('common-cancel', 'Annuler')}
					</Button>
					<Button disabled={posting} data-testid="vat-mode-transition-dialog-confirm" onclick={confirmer}>
						{posting
							? i18nMsg('vat-mode-transition-posting', 'Passage…')
							: i18nMsg('vat-mode-transition-confirm', 'Passer la transition')}
					</Button>
				</Dialog.Footer>
			</Dialog.Content>
		</Dialog.Root>
	{/if}
</section>
