<!--
  Story 82-3c (AC-3) — une écriture de l'aperçu : date, numéro (`EntryLink`), journal, libellé,
  paire contre-passée, état (cause d'un gel et son remède, refus à blanc, verrou), raison
  d'écriture, avertissements, et **toutes ses lignes** — le code actuel, et pour chaque
  candidate une case et le sélecteur partagé de 81-1d (`VatCodeSelect`), chargé à la date de
  l'écriture. L'état grisé ne repose jamais sur la seule couleur : la cause est du texte lié
  à l'écriture (`aria-describedby`), et les contrôles portent `disabled`.

  Aucune règle ici : l'état vient de `etatEcriture`, la case de `caseActivable`, le code de
  `codeEffectif` ; l'onglet tient la sélection et reçoit les gestes (`onCocher`, `onChoisir`).
-->
<script lang="ts">
	import Big from 'big.js';
	import { Button } from '$lib/components/ui/button';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatSwissAmount } from '$lib/features/journal-entries/balance';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import { libelleOption } from '$lib/features/vat-codes/vat-code-select';
	import type { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';
	import type { VatMethod } from '$lib/features/vat-codes/vat-codes.types';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import {
		aUnSelecteur,
		avertissementApercu,
		caseActivable,
		codeEffectif,
		motifRefus,
		phraseDeGel,
		raisonDEcriture,
		raisonDeLigne,
		raisonSansProposition,
		remedeGel,
		type Choix,
		type EtatEcriture,
		type RoleRecodage,
	} from './vat-recoding';
	import type { EcritureRecodage, LigneRecodage } from './vat-recoding.types';
	import { allerALaVue, boutonDOnglet } from './vat-recoding-ecran';

	/** Au-delà, les lignes non candidates se replient (Dev Notes, *Volume*). */
	const LIGNES_DEPLIEES = 20;

	interface Props {
		e: EcritureRecodage;
		etat: EtatEcriture;
		role: RoleRecodage;
		choix: Choix;
		coches: ReadonlySet<number>;
		/** Le chargeur des codes de la date de l'écriture. */
		chargeur: CodesALaDate;
		/** La méthode de l'année de l'écriture ; `null` sans année réglée ou en échec. */
		methode: VatMethod | null;
		/** La lecture des réglages a abouti ou échoué. */
		reglagesLus: boolean;
		comptes: ReadonlyMap<number, AccountResponse>;
		/** L'autre écriture de la paire est sur la page et sélectionnable. */
		partenaireSelectionnable: boolean;
		onCocher: (ligne: LigneRecodage, coche: boolean) => void;
		onChoisir: (ligne: LigneRecodage, id: number | null) => void;
		onReessayer: () => void;
	}

	let {
		e,
		etat,
		role,
		choix,
		coches,
		chargeur,
		methode,
		reglagesLus,
		comptes,
		partenaireSelectionnable,
		onCocher,
		onChoisir,
		onReessayer,
	}: Props = $props();

	const locale = $derived(i18nLocale());
	const causeId = $derived(`vat-recoding-entry-${e.entryId}-cause`);
	const prets = $derived(chargeur.etat === 'loaded' && reglagesLus);
	const grise = $derived(etat.etat === 'refused');
	const selecteurBloque = $derived(grise || (etat.accuse && role !== 'Admin'));
	const raison = $derived(raisonDEcriture(e));
	const numero = $derived(String(e.entryNumber));
	let deplie = $state(false);
	const lignesVues = $derived(
		e.lines.length > LIGNES_DEPLIEES && !deplie ? e.lines.filter((l) => l.candidate) : e.lines,
	);

	const partenaireNumero = $derived(e.reversedByEntryNumber ?? e.reversesEntryNumber);

	function montant(v: string): string {
		try {
			const b = new Big(v);
			return b.eq(0) ? '' : formatSwissAmount(b);
		} catch {
			return v;
		}
	}

	/** Le code actuel d'une ligne : « nom clair, taux (CODE · chiffre) », `#<id>` sans liste. */
	function codeActuel(l: LigneRecodage): string {
		if (!l.vat) return '—';
		const c = chargeur.etat === 'loaded' ? chargeur.liste.find((x) => x.id === l.vat?.codeId) : undefined;
		return c ? libelleOption(c, locale) : `#${l.vat.codeId}`;
	}

	function causeDuGel(): string {
		if (e.fxRevaluation) {
			return i18nMsg('vat-recoding-fx-revaluation', 'Écriture de réévaluation de change : elle ne se recode pas.');
		}
		// Un verdict `refused` sans cause n'est pas attendu du serveur : le code du verdict, pour
		// que la cause liée par `aria-describedby` ne soit jamais vide (repli des causes inconnues).
		return phraseDeGel(e.vatAttributes.cause) || e.vatAttributes.verdict;
	}

	function hint(): string | undefined {
		if (selecteurBloque) return undefined;
		if (!reglagesLus || chargeur.etat === 'loading') return i18nMsg('vat-recoding-codes-loading', 'Chargement des codes…');
		if (chargeur.etat === 'error') {
			return i18nMsg('vat-recoding-codes-error', 'Les codes TVA de cette date n’ont pas pu être chargés.');
		}
		return undefined;
	}

	const avertissements = $derived((e.check.warnings ?? []).map((w) => avertissementApercu(w)));
	const refusABlanc = $derived(
		e.check.refusal
			? motifRefus(e.check.refusal.code, {
					line: e.check.refusal.line,
					group: e.check.refusal.group,
					reason: e.check.refusal.reason,
				})
			: null,
	);
</script>

<article
	class={['rounded-lg border p-3 space-y-2', grise ? 'bg-surface-alt text-text-muted' : '']}
	aria-describedby={etat.etat !== 'allowed' ? causeId : undefined}
	data-testid="vat-recoding-entry-{e.entryId}"
	data-state={etat.etat}
>
	<header class="flex flex-wrap items-baseline gap-x-3 gap-y-1 text-sm">
		<span data-testid="vat-recoding-entry-date-{e.entryId}">{formatSwissDate(e.entryDate)}</span>
		<EntryLink
			entryId={e.entryId}
			label={i18nMsg('vat-recoding-entry-number', 'n° { $number }', { number: numero })}
			newTab
			testId="vat-recoding-entry-link-{e.entryId}"
		/>
		<span>{e.journal}</span>
		<span class="font-medium">{e.description}</span>
	</header>

	{#if partenaireNumero !== null}
		<p class="text-sm" data-testid="vat-recoding-entry-pair-{e.entryId}">
			{#if e.reversedByEntryNumber !== null}
				{i18nMsg('vat-recoding-reversed-by', 'Contre-passée par n° { $number }.', { number: e.reversedByEntryNumber })}
			{:else}
				{i18nMsg('vat-recoding-reverses', 'Contre-passe n° { $number }.', { number: String(e.reversesEntryNumber) })}
			{/if}
			{#if !partenaireSelectionnable && etat.selectionnable}
				{i18nMsg('vat-recoding-pair-elsewhere', 'Sa contre-passation n° { $number } est à recoder aussi.', {
					number: String(partenaireNumero),
				})}
			{/if}
		</p>
	{/if}

	{#if etat.etat === 'refused'}
		<p id={causeId} class="text-sm" data-testid="vat-recoding-entry-cause-{e.entryId}">
			{causeDuGel()}
			{#if !e.fxRevaluation && e.vatAttributes.cause}
				{remedeGel(e.vatAttributes.cause.code) ?? ''}
			{/if}
		</p>
	{:else if etat.etat === 'checkRefused'}
		<!-- Refus à blanc : changer le code le libère — sauf sous un verrou pour un Comptable, qui
		     ne recode pas une période verrouillée : le motif seul, puis la phrase du verrou. -->
		<p id={causeId} class="text-sm" data-testid="vat-recoding-entry-cause-{e.entryId}">
			{#if etat.accuse && role !== 'Admin'}
				{refusABlanc ?? ''}
			{:else}
				{i18nMsg('vat-recoding-check-refused', 'Proposition refusée : { $reason } Changez le code pour recoder.', {
					reason: refusABlanc ?? '',
				})}
			{/if}
			{#if etat.accuse}{@render verrou()}{/if}
		</p>
	{:else if etat.etat === 'needsAcknowledgement'}
		<p id={causeId} class="text-sm" data-testid="vat-recoding-entry-cause-{e.entryId}">{@render verrou()}</p>
	{/if}

	<!-- Le verrou de période : pastille « à confirmer » et borne pour l'Administrateur (l'accusé
	     s'ouvre à l'envoi) ; pour le Comptable, la phrase qui dit pourquoi tout est désactivé. -->
	{#snippet verrou()}
		{#if role === 'Admin'}
			<StatusBadge
				tone="warning"
				label={i18nMsg('vat-recoding-locked-badge', 'Période verrouillée — à confirmer')}
				data-testid="vat-recoding-entry-locked-{e.entryId}"
			/>
			{#if e.vatAttributes.cause?.details?.through}
				{i18nMsg('vat-recoding-locked-through', 'Verrouillée jusqu’au { $date }.', {
					date: formatSwissDate(e.vatAttributes.cause.details.through),
				})}
			{/if}
		{:else}
			{i18nMsg(
				'vat-recoding-locked-accountant',
				'Seul un Administrateur peut recoder une écriture d’une période verrouillée.',
			)}
		{/if}
	{/snippet}

	{#if raison !== null}
		<p class="text-sm" data-testid="vat-recoding-entry-reason-{e.entryId}">
			{raisonSansProposition(raison)}
			<!-- Story 82-4b (AC-1) : vers l'onglet de l'appariement, même période, aucun appel avant
			     « Afficher » (l'écran reste monté : seule la `vue` de l'URL change). Le clic passe par
			     le chemin de la barre d'onglets (sans défilement), puis le focus va à l'onglet ; le
			     `href` reste pour l'ouverture dans un nouvel onglet du navigateur. -->
			{#if raison === 'VAT_LINE_TO_PAIR'}
				<a
					class="text-primary underline"
					href="?vue=appariement"
					onclick={async (ev) => {
						ev.preventDefault();
						await allerALaVue('appariement');
						boutonDOnglet('appariement')?.focus();
					}}
					data-testid="vat-recoding-entry-pairing-link-{e.entryId}"
				>
					{i18nMsg('vat-recoding-pairing-link', 'Apparier les lignes de TVA')}
				</a>
			{/if}
		</p>
	{/if}

	{#each avertissements as a, i (i)}
		<p
			role={a.note ? 'note' : undefined}
			class={['text-sm', a.note ? 'text-text-muted' : '']}
			data-testid="vat-recoding-entry-warning-{e.entryId}-{i}"
			data-note={a.note}
		>
			{a.texte}
		</p>
	{/each}

	{#if chargeur.etat === 'error' && !selecteurBloque && e.lines.some((l) => aUnSelecteur(e, l))}
		<Button
			size="sm"
			variant="outline"
			onclick={onReessayer}
			aria-label={i18nMsg('vat-recoding-codes-retry-entry', 'Réessayer le chargement des codes de l’écriture n° { $number }', {
				number: numero,
			})}
			data-testid="vat-recoding-entry-retry-{e.entryId}"
		>
			{i18nMsg('vat-recoding-codes-retry', 'Réessayer')}
		</Button>
	{/if}

	<table class="w-full text-sm">
		<thead>
			<tr class="text-left text-text-muted">
				<th class="py-1 pr-2 w-8"><span class="sr-only">{i18nMsg('vat-recoding-col-select', 'Recoder')}</span></th>
				<th class="py-1 pr-2">{i18nMsg('vat-recoding-col-account', 'Compte')}</th>
				<th class="py-1 pr-2 text-right">{i18nMsg('vat-recoding-col-debit', 'Débit')}</th>
				<th class="py-1 pr-2 text-right">{i18nMsg('vat-recoding-col-credit', 'Crédit')}</th>
				<!-- La moitié de la largeur : le libellé entier du code (« …, 8.1 % (CODE · chiffre) »)
				     tient dans le champ. -->
				<th class="py-1 w-1/2">{i18nMsg('vat-recoding-col-code', 'Code TVA')}</th>
			</tr>
		</thead>
		<tbody>
			{#each lignesVues as l (l.lineId)}
				{@const compte = comptes.get(l.accountId)}
				{@const avecSelecteur = aUnSelecteur(e, l)}
				{@const activable = caseActivable(e, l, etat, choix, prets)}
				{@const raisonL = raisonDeLigne(l)}
				<tr class="border-t align-top" data-testid="vat-recoding-line-{l.lineId}">
					<td class="py-1 pr-2">
						{#if avecSelecteur}
							<input
								type="checkbox"
								checked={activable && coches.has(l.lineId)}
								disabled={!activable}
								aria-label={i18nMsg('vat-recoding-line-check', 'Recoder la ligne { $line } de l’écriture n° { $number }', {
									line: l.lineOrder,
									number: numero,
								})}
								onchange={(ev) => onCocher(l, (ev.currentTarget as HTMLInputElement).checked)}
								data-testid="vat-recoding-line-check-{l.lineId}"
							/>
						{/if}
					</td>
					<td class="py-1 pr-2">
						{l.accountNumber}{compte ? ` ${compte.name}` : ''}
					</td>
					<td class="py-1 pr-2 text-right tabular-nums">{montant(l.debit)}</td>
					<td class="py-1 pr-2 text-right tabular-nums">{montant(l.credit)}</td>
					<td class="py-1 w-1/2">
						{#if avecSelecteur}
							<VatCodeSelect
								idPrefix="vat-recoding-{l.lineId}"
								label={i18nMsg('vat-recoding-line-code', 'Code TVA de la ligne { $line } de l’écriture n° { $number }', {
									line: l.lineOrder,
									number: numero,
								})}
								value={codeEffectif(l, choix)}
								stored={null}
								codes={chargeur.liste}
								accountType={compte?.accountType ?? null}
								kind={raisonL === 'NOT_ASSESSED' ? 'outside' : null}
								method={methode}
								jurisdiction={null}
								provenance={!choix.has(l.lineId) && l.proposal && l.proposal.vatCodeId !== null
									? l.proposal.source
									: null}
								accountDefault={compte?.defaultVatCodeId ?? null}
								disabled={selecteurBloque || !prets}
								hint={hint()}
								onchoose={(id) => onChoisir(l, id)}
							/>
							{#if raisonL !== null && raison === null}
								<p class="mt-1 text-xs text-text-muted" data-testid="vat-recoding-line-reason-{l.lineId}">
									{raisonSansProposition(raisonL)}
									{#if raisonL === 'NO_DEFAULT'}
										<a class="text-primary underline" href="/accounts/vat-defaults">
											{i18nMsg('vat-recoding-defaults-link', 'Proposer les codes par défaut des comptes')}
										</a>
									{/if}
								</p>
							{/if}
						{:else}
							<span data-testid="vat-recoding-line-code-{l.lineId}">{codeActuel(l)}</span>
						{/if}
					</td>
				</tr>
			{/each}
		</tbody>
	</table>

	{#if e.lines.length > LIGNES_DEPLIEES}
		<Button size="sm" variant="ghost" onclick={() => (deplie = !deplie)} data-testid="vat-recoding-entry-more-{e.entryId}">
			{deplie
				? i18nMsg('vat-recoding-lines-fold', 'Masquer les autres lignes')
				: i18nMsg('vat-recoding-lines-unfold', 'Afficher les autres lignes')}
		</Button>
	{/if}
</article>
