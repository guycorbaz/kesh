<script lang="ts">
	/**
	 * Story 82-3a (AC-7) — « Codes TVA par défaut » : Kesh propose un code par compte qui n'en a
	 * pas (`GET /api/v1/accounts/vat-defaults/proposals`) ; l'utilisateur accepte (laisse),
	 * corrige (choisit un autre code dans le sélecteur partagé de 81-1d) ou laisse vide
	 * (« Aucune » ou décoche), puis applique : `POST /api/v1/accounts/vat-defaults`, par lots de
	 * 500, `{ accepted, failed }`. Les règles vivent dans `vat-default-proposals.ts` ; ce
	 * composant affiche et transmet. Rien n'est posé sans « Appliquer ».
	 */
	import { Button } from '$lib/components/ui/button';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { toast } from 'svelte-sonner';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { applyVatDefaults, getVatDefaultProposals } from '$lib/features/accounts/accounts.api';
	import type {
		FailedVatDefault,
		VatDefaultProposalAccount,
		VatDefaultProposalsResponse,
	} from '$lib/features/accounts/accounts.types';
	import {
		basculerAppliquer,
		choisirCode,
		choixInitiaux,
		lignesVisibles,
		lotsAEnvoyer,
		nombreAAppliquer,
		totalExclus,
		type ChoixDefauts,
	} from '$lib/features/accounts/vat-default-proposals';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';
	import { libelleOption } from '$lib/features/vat-codes/vat-code-select';
	import { typeLabel } from '../groups/messages';
	import { reasonText, refusalText, sourceText } from './messages';

	let data = $state<VatDefaultProposalsResponse | null>(null);
	let loading = $state(false);
	let choix = $state<ChoixDefauts>({});
	let afficherTout = $state(false);
	let submitting = $state(false);

	/** Le compte rendu du dernier envoi : posés, et refus avec leur motif. */
	interface Resultat {
		poses: number;
		refus: { accountId: number; number: string; name: string; texte: string; code: string }[];
	}
	let resultat = $state<Resultat | null>(null);

	// Le chargeur des codes de la page (date du jour de Zurich : le défaut n'est pas daté, la
	// date ne sert qu'au taux du libellé).
	const codesLoader = new CodesALaDate();
	let codes = $derived(codesLoader.liste);
	const locale = $derived(i18nLocale());

	let lignes = $derived(data ? lignesVisibles(data.accounts, afficherTout, choix) : []);
	let aAppliquer = $derived(nombreAAppliquer(lignes, choix));

	async function charger() {
		loading = true;
		try {
			const r = await getVatDefaultProposals();
			data = r;
			choix = choixInitiaux(r.accounts);
		} catch (err) {
			toast.error(isApiError(err) ? err.message : i18nMsg('error-unexpected', 'Erreur inattendue.'));
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (authState.isAuthenticated) {
			void charger();
			codesLoader.chargerParDefaut();
		}
	});

	/**
	 * Le libellé de la proposition : le code proposé, ou « Aucun » avec la raison. Tant que la
	 * liste des codes est en vol, « Chargement… » ; liste illisible (ou code absent), un tiret —
	 * jamais l'identifiant brut (revue de code P1, L-3) : l'échec est dit au-dessus du tableau.
	 */
	function propositionTexte(a: VatDefaultProposalAccount): string {
		const id = a.proposal.vatCodeId;
		if (id === null) {
			return i18nMsg('accounts-vat-defaults-proposal-none', 'Aucun — { $reason }', {
				reason: reasonText(a.proposal.reason),
			});
		}
		const code = codes.find((c) => c.id === id);
		if (code) return libelleOption(code, locale);
		return codesLoader.etat === 'loading' ? i18nMsg('common-loading', 'Chargement…') : '—';
	}

	async function appliquer() {
		if (!data || aAppliquer === 0) return;
		const parId = new Map(data.accounts.map((a) => [a.accountId, a]));
		const refus: Resultat['refus'] = [];
		let poses = 0;
		submitting = true;
		try {
			for (const lot of lotsAEnvoyer(lignes, choix)) {
				const r = await applyVatDefaults(lot);
				poses += r.accepted.length;
				refus.push(...r.failed.map((f: FailedVatDefault) => refusDe(f, parId.get(f.accountId))));
			}
		} catch (err) {
			toast.error(isApiError(err) ? err.message : i18nMsg('error-unexpected', 'Erreur inattendue.'));
		} finally {
			submitting = false;
		}
		resultat = { poses, refus };
		await charger();
	}

	function refusDe(f: FailedVatDefault, a: VatDefaultProposalAccount | undefined): Resultat['refus'][number] {
		return {
			accountId: f.accountId,
			number: a?.number ?? String(f.accountId),
			name: a?.name ?? '',
			texte: refusalText(f),
			code: f.errorCode,
		};
	}
</script>

<svelte:head>
	<title>{i18nMsg('accounts-vat-defaults-title', 'Codes TVA par défaut')} - Kesh</title>
</svelte:head>

<div class="mb-4 flex items-center justify-between">
	<h1 class="text-2xl font-semibold text-text">{i18nMsg('accounts-vat-defaults-title', 'Codes TVA par défaut')}</h1>
	<Button variant="outline" href="/accounts" data-testid="account-vat-defaults-back">
		{i18nMsg('accounts-vat-defaults-back', 'Retour au plan comptable')}
	</Button>
</div>

<p class="mb-4 max-w-3xl text-sm text-text-muted">
	{i18nMsg(
		'accounts-vat-defaults-intro',
		"Kesh propose un code TVA par défaut pour chaque compte qui n'en a pas, d'après son type et le plan comptable livré. Acceptez, corrigez ou laissez vide, puis appliquez : aucune écriture n'est touchée.",
	)}
</p>

{#if resultat}
	<div class="mb-4 rounded-md border border-border bg-surface p-3 text-sm" role="status" data-testid="account-vat-defaults-result">
		<p data-testid="account-vat-defaults-result-applied">
			{i18nMsg('accounts-vat-defaults-result-applied', '{ $count } code(s) posé(s).', { count: resultat.poses })}
		</p>
		{#if resultat.refus.length > 0}
			<p class="mt-1 font-medium text-red-800">
				{i18nMsg('accounts-vat-defaults-result-refused', '{ $count } refus :', { count: resultat.refus.length })}
			</p>
			<ul class="mt-1 list-disc pl-5 text-red-800">
				{#each resultat.refus as r (r.accountId)}
					<li data-testid="account-vat-defaults-refusal-{r.accountId}" data-code={r.code}>
						<span class="font-mono">{r.number}</span> {r.name} — {r.texte}
					</li>
				{/each}
			</ul>
		{/if}
	</div>
{/if}

{#if loading && !data}
	<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
{:else if data}
	<div class="mb-3 flex flex-wrap items-center justify-between gap-3">
		<label class="flex items-center gap-2 text-sm text-text-muted">
			<input
				type="checkbox"
				class="h-4 w-4 rounded border-border"
				bind:checked={afficherTout}
				data-testid="account-vat-defaults-show-all"
			/>
			{i18nMsg('accounts-vat-defaults-show-all', 'Afficher aussi les comptes sans proposition')}
		</label>
		<Button onclick={appliquer} disabled={aAppliquer === 0 || submitting} data-testid="account-vat-defaults-apply">
			{i18nMsg('accounts-vat-defaults-apply', 'Appliquer ({ $count })', { count: aAppliquer })}
		</Button>
	</div>

	<p class="mb-3 text-xs text-text-muted" data-testid="account-vat-defaults-excluded">
		{i18nMsg(
			'accounts-vat-defaults-excluded',
			'{ $total } compte(s) non listé(s) : { $withDefault } avec un code par défaut, { $vatAccounts } compte(s) de TVA, { $notPostable } non imputable(s), { $archived } archivé(s).',
			{
				total: totalExclus(data.excluded),
				withDefault: data.excluded.withDefault,
				vatAccounts: data.excluded.vatAccounts,
				notPostable: data.excluded.notPostable,
				archived: data.excluded.archived,
			},
		)}
	</p>

	{#if codesLoader.etat === 'error'}
		<p class="mb-3 text-sm text-red-800" role="alert" data-testid="account-vat-defaults-codes-error">
			{i18nMsg(
				'accounts-vat-defaults-codes-error',
				"La liste des codes TVA n'a pas pu être chargée : rechargez la page.",
			)}
		</p>
	{/if}

	{#if lignes.length === 0}
		<p class="text-sm text-text-muted" data-testid="account-vat-defaults-empty">
			{i18nMsg('accounts-vat-defaults-empty', 'Aucun compte à proposer.')}
		</p>
	{:else}
		<div class="overflow-x-auto rounded-lg border border-border">
			<table class="w-full text-sm" data-testid="account-vat-defaults-table">
				<thead class="bg-surface-alt text-left text-xs text-text-muted">
					<tr>
						<th class="px-3 py-2">{i18nMsg('accounts-vat-defaults-col-apply', 'Appliquer')}</th>
						<th class="px-3 py-2">{i18nMsg('accounts-vat-defaults-col-number', 'Numéro')}</th>
						<th class="px-3 py-2">{i18nMsg('accounts-vat-defaults-col-name', 'Nom')}</th>
						<th class="px-3 py-2">{i18nMsg('accounts-vat-defaults-col-type', 'Type')}</th>
						<th class="px-3 py-2">{i18nMsg('accounts-vat-defaults-col-proposal', 'Proposition')}</th>
						<th class="px-3 py-2">{i18nMsg('accounts-vat-defaults-col-source', 'Source')}</th>
						<th class="px-3 py-2">{i18nMsg('accounts-vat-defaults-col-code', 'Code retenu')}</th>
					</tr>
				</thead>
				<tbody>
					{#each lignes as a (a.accountId)}
						{@const c = choix[a.accountId] ?? { code: null, appliquer: false }}
						{@const attenue = c.code !== null && !c.appliquer}
						<tr class="border-t border-border align-top" data-testid="account-vat-defaults-row-{a.number}">
							<td class="px-3 py-2">
								<input
									type="checkbox"
									class="h-4 w-4 rounded border-border"
									checked={c.appliquer}
									disabled={c.code === null}
									aria-label={i18nMsg('accounts-vat-defaults-apply-row', 'Appliquer au compte { $number }', { number: a.number })}
									onchange={(e) => (choix = basculerAppliquer(choix, a.accountId, e.currentTarget.checked))}
									data-testid="account-vat-defaults-apply-{a.accountId}"
								/>
							</td>
							<td class="px-3 py-2 font-mono">{a.number}</td>
							<td class="px-3 py-2">{a.name}</td>
							<td class="px-3 py-2 text-text-muted">{typeLabel(a.accountType)}</td>
							<td class="px-3 py-2" data-testid="account-vat-defaults-proposal-{a.accountId}">{propositionTexte(a)}</td>
							<td class="px-3 py-2 text-xs text-text-muted" data-testid="account-vat-defaults-source-{a.accountId}">
								{sourceText(a.proposal.source)}
							</td>
							<!-- Revue de code P1 : L-1, le libellé entier du code (taux, code, chiffre)
							     tient dans le champ ; L-4, une ligne décochée garde son code, atténué :
							     il ne partira pas. Revue de code P2, M-1 : seul le CHAMP d'une ligne qui a
							     un code et dont la case est décochée s'atténue — une ligne sans code reste
							     pleine (on y choisit un code), et la liste ouverte n'hérite pas de
							     l'atténuation (aucune opacité, donc aucun contexte d'empilement, sur la
							     cellule). -->
							<td
								class="min-w-[30rem] px-3 py-2 {attenue ? '[&_input]:opacity-50' : ''}"
								data-testid="account-vat-defaults-code-cell-{a.accountId}"
								data-applied={c.appliquer ? 'true' : 'false'}
								data-attenue={attenue ? 'true' : 'false'}
							>
								<VatCodeSelect
									value={c.code}
									stored={null}
									{codes}
									accountType={a.accountType}
									method={null}
									idPrefix="vat-defaults-{a.accountId}"
									label={i18nMsg('accounts-vat-defaults-code-label', 'Code TVA, compte { $number }', { number: a.number })}
									onchoose={(id) => (choix = choisirCode(choix, a.accountId, id))}
								/>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
{/if}
