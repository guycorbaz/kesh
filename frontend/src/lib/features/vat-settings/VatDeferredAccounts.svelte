<!--
  Story 87-1b (AC-1, AC-1 bis, AC-2, AC-3) — **les comptes différés** d'une année en
  contre-prestations reçues : pour chacun des deux rôles (TVA due, impôt préalable), le compte que
  la validation retiendrait, ou l'avertissement s'il n'y en a aucun ou plusieurs.

  - L'état (`ok`, `missing`, `ambiguous`) est **celui du serveur** (`deferredAccounts` de
    `GET /vat-settings`, 87-1a AC-11) : aucune règle de choix n'est recopiée ici (registre C-0-3).
  - Les numéros et noms se résolvent par la liste des comptes (archivés compris), lue seulement si
    un état nomme un compte ; un identifiant introuvable ou une lecture en échec donne
    « compte n° ? » (jamais le nom d'un compte d'une autre société, AC-15).
  - Les deux rôles se jugent indépendamment ; rien ne bloque (signaler, jamais bloquer).
  - `compact` (panneau d'année, AC-3) : seuls les états avertissants et la ligne « un compte par
    rôle suffit » ; liens en **nouvel onglet**, pour ne pas faire perdre la saisie du panneau.
  - `deferred` absent (serveur sans 87-1a) : rien n'est rendu.
-->
<script lang="ts">
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	// fx-filtre-comptes : exempté — la liste ne sert qu'à afficher le numéro et le nom des
	// comptes que le serveur a retenus (ou trouvés en double) pour un rôle : ce sont déjà des
	// comptes en CHF (le serveur n'en retient pas d'autres), et aucun choix n'est offert.
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import { accountRoleKey, type AccountRole } from '$lib/features/accounts/accounts.types';
	import type { DeferredAccountState, DeferredAccountsState } from './vat-settings.types';

	interface Props {
		/** `deferredAccounts` de la réponse des réglages ; absent : rien n'est rendu. */
		deferred: DeferredAccountsState | null | undefined;
		/** Variante du panneau d'année : avertissements seuls, liens en nouvel onglet. */
		compact?: boolean;
	}

	let { deferred, compact = false }: Props = $props();

	/** Les deux rôles, dans l'ordre d'affichage. */
	const ROLES: { cle: 'payable' | 'recoverable'; role: AccountRole; repli: string }[] = [
		{ cle: 'payable', role: 'VatPayableDeferred', repli: 'TVA due sur créances ouvertes' },
		{ cle: 'recoverable', role: 'VatRecoverableDeferred', repli: 'Impôt préalable sur dettes ouvertes' },
	];

	/** Identifiant → numéro et nom, lus par la liste des comptes de la société. */
	let comptes = $state<Map<number, { number: string; name: string }>>(new Map());

	const nommeUnCompte = $derived(
		!!deferred &&
			[deferred.payable, deferred.recoverable].some(
				(e) => e && (e.status === 'ok' || e.status === 'ambiguous') && e.accountIds.length > 0,
			),
	);

	$effect(() => {
		if (!nommeUnCompte) return;
		let vivant = true;
		fetchAccounts(true).then(
			(liste) => {
				if (vivant) comptes = new Map(liste.map((a) => [a.id, { number: a.number, name: a.name }]));
			},
			() => {
				// Lecture en échec : les lignes s'affichent « compte n° ? » (AC-1 bis).
			},
		);
		return () => {
			vivant = false;
		};
	});

	function libelleRole(role: AccountRole, repli: string): string {
		return i18nMsg(accountRoleKey(role), repli);
	}

	/** Un état s'affiche-t-il dans cette variante ? */
	function visible(e: DeferredAccountState | undefined): e is DeferredAccountState {
		if (!e) return false;
		return !compact || e.status !== 'ok';
	}

	const inconnu = $derived(i18nMsg('vat-settings-deferred-unknown-account', 'compte n° ?'));
</script>

{#snippet compte(id: number, testid: string)}
	{@const c = comptes.get(id)}
	{#if c}
		<AccountLink
			accountId={id}
			number={c.number}
			at={{ today: true }}
			newTab={compact}
			testId={testid}
		/>
		<span>{c.name}</span>
	{:else}
		<span data-testid={testid}>{inconnu}</span>
	{/if}
{/snippet}

{#snippet lienPlan()}
	<a
		class={LINK_CLASS}
		href="/accounts"
		target={compact ? '_blank' : undefined}
		rel={compact ? 'noopener' : undefined}
		data-testid="vat-deferred-accounts-chart-link"
		>{i18nMsg('vat-settings-deferred-chart-link', 'Ouvrir le plan comptable')}{#if compact}<span
				class="sr-only">{' '}{i18nMsg('common-link-new-tab', "(s'ouvre dans un nouvel onglet)")}</span
			>{/if}</a
	>
{/snippet}

{#if deferred}
	<section
		class={compact ? 'grid gap-2 text-sm' : 'rounded-lg border p-4 text-sm'}
		data-testid="vat-deferred-accounts"
		data-compact={compact ? 'true' : 'false'}
	>
		{#if !compact}
			<h2 class="mb-1 text-lg font-semibold">
				{i18nMsg('vat-settings-deferred-title', 'Comptes différés')}
			</h2>
			<p class="text-muted-foreground mb-3">
				{i18nMsg(
					'vat-settings-deferred-intro',
					"En contre-prestations reçues, Kesh écrit la TVA des pièces sur ces comptes jusqu'à leur paiement.",
				)}
			</p>
		{:else}
			<p class="text-muted-foreground" data-testid="vat-deferred-accounts-hint">
				{i18nMsg(
					'vat-settings-deferred-compact-hint',
					'Un compte par rôle suffit : actif, imputable et tenu en CHF.',
				)}
			</p>
		{/if}
		<ul class="grid gap-2">
			{#each ROLES as r (r.cle)}
				{@const etat = deferred[r.cle]}
				{#if visible(etat)}
					{@const role = libelleRole(r.role, r.repli)}
					<li data-testid="vat-deferred-accounts-{r.cle}" data-status={etat.status}>
						{#if etat.status === 'ok'}
							<span>{i18nMsg('vat-settings-deferred-role', '{ $role } :', { role })}</span>
							{@render compte(etat.accountIds[0], `vat-deferred-accounts-${r.cle}-account`)}
						{:else}
							<div
								class="rounded-md border border-warning bg-warning/10 px-3 py-2 text-warning"
								role="status"
								data-code={etat.status === 'missing'
									? 'VAT_DEFERRED_ACCOUNT_MISSING'
									: 'VAT_DEFERRED_ACCOUNT_AMBIGUOUS'}
							>
								<p>
									<span aria-hidden="true">⚠ </span>
									{#if etat.status === 'missing'}
										{i18nMsg(
											'vat-settings-deferred-missing',
											'Aucun compte actif, imputable et en CHF ne porte le rôle « { $role } » : la validation d’une pièce de l’année qui en a besoin (ventes, avoirs et acquisitions pour la TVA due, achats pour l’impôt préalable) sera refusée. Posez ce rôle sur un compte actif, imputable et tenu en CHF du plan comptable.',
											{ role },
										)}
									{:else}
										{i18nMsg(
											'vat-settings-deferred-ambiguous',
											'Plusieurs comptes actifs, imputables et en CHF portent le rôle « { $role } » : Kesh ne sait pas lequel utiliser, la validation d’une pièce de l’année qui en a besoin (ventes, avoirs et acquisitions pour la TVA due, achats pour l’impôt préalable) sera refusée. Gardez ce rôle sur un seul d’entre eux.',
											{ role },
										)}
									{/if}
								</p>
								{#if etat.status === 'ambiguous'}
									<ul class="mt-1 list-disc pl-5" data-testid="vat-deferred-accounts-{r.cle}-list">
										{#each etat.accountIds as id, i (id)}
											<li>{@render compte(id, `vat-deferred-accounts-${r.cle}-account-${i}`)}</li>
										{/each}
									</ul>
								{/if}
								<p class="mt-1">{@render lienPlan()}</p>
							</div>
						{/if}
					</li>
				{/if}
			{/each}
		</ul>
	</section>
{/if}
