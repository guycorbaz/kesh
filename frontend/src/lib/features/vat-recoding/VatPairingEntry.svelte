<!--
  Story 82-4b (AC-3) — une écriture de l'onglet « Lignes de TVA à apparier » : en-tête de 82-3c
  (date suisse, numéro en lien, journal, libellé, paire contre-passée), état (gel et remède,
  refus à blanc, verrou), raison d'écriture (dite une fois), avertissements (note neutre de
  l'onglet), toutes ses lignes avec leur code actuel, puis chaque **paire proposée** avec sa
  case (décochée au départ) et chaque **ligne de TVA à rattacher** avec sa raison et son remède.

  Aucune règle ici : l'état vient de `etatEcriture` de 82-3c (appelée sans `choix` : un refus à
  blanc ne se libère pas — la remédiation passe par la fiche), les phrases des tables closes ;
  l'onglet tient la sélection et reçoit le geste (`onCocher`).
-->
<script lang="ts">
	import Big from 'big.js';
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatSwissAmount } from '$lib/features/journal-entries/balance';
	import { texteDeValeur } from '$lib/features/vat-codes/vat-code-select';
	import type { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';
	import { motifRefus, phraseDeGel, remedeGel, type EtatEcriture, type RoleRecodage } from './vat-recoding';
	import { avertissementAppariement, raisonARattacher, rangDeLigne, selectionPartielle } from './vat-pairing';
	import type { EcritureAppariement, LigneAppariement, PaireProposee } from './vat-pairing.types';

	interface Props {
		e: EcritureAppariement;
		etat: EtatEcriture;
		role: RoleRecodage;
		/** Les paires cochées (par `taxLineId`), seules les effectives. */
		coches: ReadonlySet<number>;
		/** Le chargeur des codes de la date de l'écriture (`CodesParDate` de la coque). */
		chargeur: CodesALaDate;
		/** Une paire cochée n'a pas de jumelle cochable dans la contre-passation. */
		jumelleManquante: boolean;
		onCocher: (paire: PaireProposee, coche: boolean) => void;
	}

	let { e, etat, role, coches, chargeur, jumelleManquante, onCocher }: Props = $props();

	const locale = $derived(i18nLocale());
	const causeId = $derived(`vat-recoding-pairing-entry-${e.entryId}-cause`);
	const grise = $derived(etat.etat === 'refused');
	const numero = $derived(String(e.entryNumber));
	const partenaireNumero = $derived(e.reversedByEntryNumber ?? e.reversesEntryNumber);
	const parId = $derived(new Map(e.lines.map((l) => [l.lineId, l])));
	const avertissements = $derived((e.check.warnings ?? []).map((w) => avertissementAppariement(w)));
	const refusABlanc = $derived(
		e.check.refusal
			? motifRefus(e.check.refusal.code, {
					line: e.check.refusal.line,
					group: e.check.refusal.group,
					reason: e.check.refusal.reason,
				})
			: null,
	);

	/** Le montant d'une ligne (débit ou crédit), `null` s'il n'est pas lisible. */
	function montantDe(l: LigneAppariement | undefined): Big | null {
		if (!l) return null;
		try {
			const d = new Big(l.debit);
			return d.eq(0) ? new Big(l.credit) : d;
		} catch {
			return null;
		}
	}

	function affiche(v: string): string {
		try {
			const b = new Big(v);
			return b.eq(0) ? '' : formatSwissAmount(b);
		} catch {
			return v;
		}
	}

	/** La TVA et la somme des bases d'une paire, au format suisse (« ? » si illisible). */
	function montantsDe(p: PaireProposee): { tva: string; base: string } {
		const t = montantDe(parId.get(p.taxLineId));
		let somme: Big | null = new Big(0);
		for (const id of p.baseLineIds) {
			const m = montantDe(parId.get(id));
			somme = m === null || somme === null ? null : somme.plus(m);
		}
		return { tva: t === null ? '?' : formatSwissAmount(t), base: somme === null ? '?' : formatSwissAmount(somme) };
	}

	/** Les rangs d'une liste de lignes (« 1, 2 »). */
	function rangs(ids: readonly number[]): string {
		return ids.map((id) => rangDeLigne(e, id) ?? '?').join(', ');
	}

	/**
	 * Le libellé d'un code (AC-3, C-82-4b-13) : `texteDeValeur` de 81-1d, sans provenance ni
	 * défaut de compte ni méthode ; un espace réservé tant que la liste de la date n'est pas
	 * arrivée (jamais `#id`) ; en échec, `#id` (liste vide), la phrase étant dite par l'onglet.
	 */
	function libelle(id: number | null): { texte: string; enCours: boolean } {
		if (chargeur.etat === 'loading') return { texte: '…', enCours: true };
		const codes = chargeur.etat === 'loaded' ? chargeur.liste : [];
		return {
			texte: texteDeValeur({ value: id, codes, locale, provenance: null, accountDefault: null, method: null }),
			enCours: false,
		};
	}

	function causeDuGel(): string {
		if (e.fxRevaluation) {
			return i18nMsg('vat-recoding-fx-revaluation', 'Écriture de réévaluation de change : elle ne se recode pas.');
		}
		return phraseDeGel(e.vatAttributes.cause) || e.vatAttributes.verdict;
	}

	const raisonEcriture = $derived(e.pairing.reason);
	const partielle = $derived(selectionPartielle(e, coches));
</script>

<article
	class={['rounded-lg border p-3 space-y-2', grise ? 'bg-surface-alt text-text-muted' : '']}
	aria-describedby={etat.etat !== 'allowed' ? causeId : undefined}
	data-testid="vat-recoding-pairing-entry-{e.entryId}"
	data-state={etat.etat}
>
	<header class="flex flex-wrap items-baseline gap-x-3 gap-y-1 text-sm">
		<span data-testid="vat-recoding-pairing-entry-date-{e.entryId}">{formatSwissDate(e.entryDate)}</span>
		<EntryLink
			entryId={e.entryId}
			label={i18nMsg('vat-recoding-entry-number', 'n° { $number }', { number: numero })}
			newTab
			testId="vat-recoding-pairing-entry-link-{e.entryId}"
		/>
		<span>{e.journal}</span>
		<span class="font-medium">{e.description}</span>
	</header>

	{#if partenaireNumero !== null}
		<p class="text-sm" data-testid="vat-recoding-pairing-entry-pair-{e.entryId}">
			{#if e.reversedByEntryNumber !== null}
				{i18nMsg('vat-recoding-reversed-by', 'Contre-passée par n° { $number }.', { number: e.reversedByEntryNumber })}
			{:else}
				{i18nMsg('vat-recoding-reverses', 'Contre-passe n° { $number }.', { number: String(e.reversesEntryNumber) })}
			{/if}
		</p>
	{/if}

	{#if etat.etat === 'refused'}
		<p id={causeId} class="text-sm" data-testid="vat-recoding-pairing-entry-cause-{e.entryId}">
			{causeDuGel()}
			{#if !e.fxRevaluation && e.vatAttributes.cause}
				{remedeGel(e.vatAttributes.cause.code) ?? ''}
			{/if}
		</p>
	{:else if etat.etat === 'checkRefused'}
		<!-- Refus à blanc : aucune libération dans l'onglet (aucun sélecteur) ; la fiche remédie. -->
		<p id={causeId} class="text-sm" data-testid="vat-recoding-pairing-entry-cause-{e.entryId}">
			{i18nMsg(
				'vat-recoding-pairing-check-refused',
				'Appariement refusé : { $reason } Rattachez la TVA depuis la fiche de l’écriture.',
				{ reason: refusABlanc ?? '' },
			)}
			{#if etat.accuse}{@render verrou()}{/if}
		</p>
	{:else if etat.etat === 'needsAcknowledgement'}
		<p id={causeId} class="text-sm" data-testid="vat-recoding-pairing-entry-cause-{e.entryId}">{@render verrou()}</p>
	{/if}

	{#snippet verrou()}
		{#if role === 'Admin'}
			<StatusBadge
				tone="warning"
				label={i18nMsg('vat-recoding-locked-badge', 'Période verrouillée — à confirmer')}
				data-testid="vat-recoding-pairing-entry-locked-{e.entryId}"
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

	{#if raisonEcriture !== null}
		<p class="text-sm" data-testid="vat-recoding-pairing-entry-reason-{e.entryId}">{raisonARattacher(raisonEcriture)}</p>
	{/if}

	{#each avertissements as a, i (i)}
		<p
			role={a.note ? 'note' : undefined}
			class={['text-sm', a.note ? 'text-text-muted' : '']}
			data-testid="vat-recoding-pairing-entry-warning-{e.entryId}-{i}"
			data-note={a.note}
		>
			{a.texte}
		</p>
	{/each}

	<table class="w-full text-sm">
		<thead>
			<tr class="text-left text-text-muted">
				<th class="py-1 pr-2 w-12">{i18nMsg('vat-recoding-pairing-col-line', 'Ligne')}</th>
				<th class="py-1 pr-2">{i18nMsg('vat-recoding-col-account', 'Compte')}</th>
				<th class="py-1 pr-2 text-right">{i18nMsg('vat-recoding-col-debit', 'Débit')}</th>
				<th class="py-1 pr-2 text-right">{i18nMsg('vat-recoding-col-credit', 'Crédit')}</th>
				<th class="py-1 w-1/2">{i18nMsg('vat-recoding-col-code', 'Code TVA')}</th>
			</tr>
		</thead>
		<tbody>
			{#each e.lines as l (l.lineId)}
				{@const lib = libelle(l.vat?.codeId ?? null)}
				<tr class="border-t align-top" data-testid="vat-recoding-pairing-line-{l.lineId}">
					<td class="py-1 pr-2 tabular-nums">{l.lineOrder}</td>
					<td class="py-1 pr-2">{l.accountNumber}</td>
					<td class="py-1 pr-2 text-right tabular-nums">{affiche(l.debit)}</td>
					<td class="py-1 pr-2 text-right tabular-nums">{affiche(l.credit)}</td>
					<td class="py-1 w-1/2">
						<span aria-busy={lib.enCours ? 'true' : undefined} data-testid="vat-recoding-pairing-line-code-{l.lineId}">{lib.texte}</span>
					</td>
				</tr>
			{/each}
		</tbody>
	</table>

	{#if e.pairing.pairs.length > 0}
		<ul class="space-y-1 text-sm" data-testid="vat-recoding-pairing-pairs-{e.entryId}">
			{#each e.pairing.pairs as p (p.taxLineId)}
				{@const m = montantsDe(p)}
				{@const lib = libelle(p.vatCodeId)}
				<li class="flex items-start gap-2" data-testid="vat-recoding-pairing-pair-{p.taxLineId}">
					<input
						type="checkbox"
						class="mt-1"
						checked={etat.selectionnable && coches.has(p.taxLineId)}
						disabled={!etat.selectionnable}
						aria-label={i18nMsg('vat-recoding-pairing-check', 'Apparier la TVA de la ligne { $line } de l’écriture n° { $number }', {
							line: rangDeLigne(e, p.taxLineId) ?? '?',
							number: numero,
						})}
						aria-describedby={etat.etat !== 'allowed' ? causeId : undefined}
						onchange={(ev) => onCocher(p, (ev.currentTarget as HTMLInputElement).checked)}
						data-testid="vat-recoding-pairing-check-{p.taxLineId}"
					/>
					<span aria-busy={lib.enCours ? 'true' : undefined} data-testid="vat-recoding-pairing-pair-text-{p.taxLineId}">
						{i18nMsg(
							'vat-recoding-pairing-pair',
							'TVA ligne { $tax } ↔ base ligne(s) { $bases } : { $code } — TVA { $vat }, base { $base }',
							{ tax: rangDeLigne(e, p.taxLineId) ?? '?', bases: rangs(p.baseLineIds), code: lib.texte, vat: m.tva, base: m.base },
						)}
						{#if p.newBaseLineIds.length > 0}
							<span class="text-text-muted" data-testid="vat-recoding-pairing-pair-new-base-{p.taxLineId}">
								{i18nMsg('vat-recoding-pairing-new-base', 'La base recevra aussi ce code (ligne(s) { $lines }).', {
									lines: rangs(p.newBaseLineIds),
								})}
							</span>
						{/if}
					</span>
				</li>
			{/each}
		</ul>
	{/if}

	{#if partielle}
		<p class="text-sm" data-testid="vat-recoding-pairing-partial-{e.entryId}">
			{i18nMsg(
				'vat-recoding-pairing-partial',
				'Les liens non cochés de cette écriture ne seront plus proposés après l’application : ils se rattacheront à la main depuis la fiche de l’écriture.',
			)}
		</p>
	{/if}

	{#if jumelleManquante && partenaireNumero !== null}
		<p class="text-sm" data-testid="vat-recoding-pairing-pair-elsewhere-{e.entryId}">
			{i18nMsg(
				'vat-recoding-pairing-pair-elsewhere',
				'Le même lien de la contre-passation n° { $number } n’a pas pu être coché avec celui-ci.',
				{ number: String(partenaireNumero) },
			)}
		</p>
	{/if}

	{#if raisonEcriture === null && e.pairing.toAttach.length > 0}
		<ul class="space-y-1 text-sm" data-testid="vat-recoding-pairing-to-attach-{e.entryId}">
			{#each e.pairing.toAttach as t (t.lineId)}
				<li data-testid="vat-recoding-pairing-attach-{t.lineId}" data-reason={t.reason}>
					{i18nMsg('vat-recoding-pairing-attach', 'TVA ligne { $line } : { $reason }', {
						line: rangDeLigne(e, t.lineId) ?? '?',
						reason: raisonARattacher(t.reason),
					})}
				</li>
			{/each}
		</ul>
	{/if}

	{#if raisonEcriture !== null || e.pairing.toAttach.length > 0}
		<EntryLink
			entryId={e.entryId}
			label={i18nMsg('vat-recoding-pairing-open-entry', 'Ouvrir la fiche de l’écriture n° { $number }', { number: numero })}
			newTab
			testId="vat-recoding-pairing-open-entry-{e.entryId}"
		/>
	{/if}
</article>
