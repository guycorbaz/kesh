<!--
@component
Story 86-3 (AC-12) — **les parts des activités**, pour information, sur trois années civiles (quatre
quand l'année demandée est en cours, marquée « en cours, non comptée »), et les deux avertissements
annuels de la TDFN (décision Q-3-1 du décideur TVA). Monté par `VatActivitiesSection` dans la zone
`vat-activities-shares-slot` (86-2, C-2-13), sous la liste, avec `years` : un seul champ, le sélecteur
d'année (une section de page, règle d'interface du 10.12, C-3-25).

Le panneau **ne recalcule rien** : il affiche la réponse de `GET /api/v1/vat-activities/shares`.
Numéros, libellés, seuil, nombre d'années et années de chaque avertissement viennent de la réponse ;
montants par `formatSwissAmount` rendus par `Amount`, parts et taux par `formatSwissRate` (le « % » au
gabarit de la locale, C-3-24), le texte d'un avertissement par `vatActivityWarningText`.
-->
<script lang="ts">
	import Big from 'big.js';
	import * as Table from '$lib/components/ui/table';
	import { Button } from '$lib/components/ui/button';
	import { Amount } from '$lib/components/ui/amount';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissAmount, formatSwissRate } from '$lib/shared/utils/amount-format';
	import { todayLocal } from '$lib/shared/utils/local-date';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { methodeTdfn } from '$lib/features/vat-settings/tdfn-method';
	import type { VatYear } from '$lib/features/vat-settings/vat-settings.types';
	import { getVatActivityShares } from './vat-activities.api';
	import { vatActivityWarningText } from './vat-activities-labels';
	import type { VatActivityShares, VatActivitySharesResponse } from './vat-activities.types';

	interface Props {
		/** Les années réglées de la société (86-2). */
		years: VatYear[];
	}

	let { years }: Props = $props();

	/** Les années offertes au sélecteur, de la plus récente à la plus ancienne. */
	const annees = $derived([...new Set(years.map((y) => y.year))].sort((a, b) => b - a));

	/** L'année du jour si elle est réglée, sinon la plus récente. */
	function anneeParDefaut(): number | null {
		const courante = Number(todayLocal().slice(0, 4));
		if (annees.includes(courante)) return courante;
		return annees[0] ?? null;
	}

	let annee = $state<number | null>(null);
	let reponse = $state<VatActivitySharesResponse | null>(null);
	let erreur = $state<string | null>(null);
	let chargement = $state(false);

	$effect(() => {
		if (annee === null || !annees.includes(annee)) annee = anneeParDefaut();
	});

	/** Le numéro de la dernière demande : une réponse plus ancienne n'écrase pas une plus récente. */
	let demande = 0;

	async function charger(y: number): Promise<void> {
		const n = ++demande;
		chargement = true;
		erreur = null;
		try {
			const r = await getVatActivityShares(y);
			if (n === demande) reponse = r;
		} catch (e) {
			if (n === demande) {
				reponse = null;
				erreur = errorMessageOf(e);
			}
		} finally {
			if (n === demande) chargement = false;
		}
	}

	$effect(() => {
		if (annee !== null) void charger(annee);
	});

	const locale = $derived(i18nLocale());

	/** Un montant de la réponse (chaîne au point), au format suisse. */
	function montant(v: string): string {
		try {
			return formatSwissAmount(new Big(v));
		} catch {
			return v;
		}
	}

	/** Une part : « 84,76 % » (fr-CH), « — » sans part. */
	function part(v: string | null): string {
		if (v === null) return '—';
		return i18nMsg('vat-activities-shares-share', '{ $share } %', {
			share: formatSwissRate(v, locale),
		});
	}

	/** La colonne du taux net de l'année demandée : taux et nature. */
	function nature(a: VatActivityShares): string {
		if (a.netRate === null) return i18nMsg('vat-activities-shares-no-rate', 'aucun taux');
		return a.netRate.ownRate
			? i18nMsg('vat-activities-shares-own-rate', 'propre')
			: i18nMsg('vat-activities-shares-other-rate', 'autre activité');
	}

	function activiteDe(r: VatActivitySharesResponse, id: number): VatActivityShares | undefined {
		return r.activities.find((a) => a.activityId === id);
	}
</script>

<section class="mt-6 space-y-3" data-testid="vat-activity-shares-panel" aria-labelledby="vat-activity-shares-title">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h2 id="vat-activity-shares-title" class="text-lg font-semibold">
			{i18nMsg('vat-activities-shares-title', 'Parts des activités')}
		</h2>
		{#if annees.length > 0}
			<label class="flex items-center gap-2 text-sm">
				{i18nMsg('vat-activities-shares-year', 'Année')}
				<NativeSelect bind:value={annee} data-testid="vat-activity-shares-year">
					{#each annees as y (y)}<option value={y}>{String(y)}</option>{/each}
				</NativeSelect>
			</label>
		{/if}
		{#if reponse?.provisional}
			<StatusBadge
				tone="warning"
				label={i18nMsg('vat-activities-shares-provisional', 'Provisoire')}
				data-testid="vat-activity-shares-provisional"
			/>
		{/if}
	</div>

	{#if chargement && reponse === null}
		<p class="text-sm text-text-muted" data-testid="vat-activity-shares-loading">
			{i18nMsg('vat-activities-shares-loading', 'Chargement…')}
		</p>
	{:else if erreur !== null}
		<p class="text-sm text-destructive" data-testid="vat-activity-shares-error">
			{i18nMsg('vat-activities-shares-load-error', 'Les parts n’ont pas pu être chargées.')}
			{erreur}
			<Button variant="outline" size="sm" onclick={() => annee !== null && void charger(annee)}>
				{i18nMsg('vat-activities-shares-retry', 'Réessayer')}
			</Button>
		</p>
	{:else if reponse !== null}
		{#if !methodeTdfn(reponse.method)}
			<p class="text-sm text-text-muted" data-testid="vat-activity-shares-not-served">
				{i18nMsg('vat-activities-shares-not-served', 'Les parts ne se calculent qu’en TDFN ou au taux forfaitaire.')}
			</p>
		{:else}
			<p class="text-sm" data-testid="vat-activity-shares-info">
				{i18nMsg(
					'vat-activities-shares-info',
					'Parts pour information. Le taux net de chaque activité est celui que l’AFC a autorisé : Kesh ne l’ajoute, ne le retire ni ne le modifie jamais de lui-même.'
				)}
			</p>
			{#if reponse.method === 'flat_rate'}
				<p class="text-sm text-text-muted" data-testid="vat-activity-shares-flat-rate">
					{i18nMsg(
						'vat-activities-shares-flat-rate',
						'Les avertissements de caducité et de dépassement régulier (art. 86 OTVA) ne valent que pour la TDFN.'
					)}
				</p>
			{/if}
			<Table.Root data-testid="vat-activity-shares-table">
				<Table.Header>
					<Table.Row>
						<Table.Head scope="col">{i18nMsg('vat-activities-shares-col-activity', 'Activité')}</Table.Head>
						<Table.Head scope="col">{i18nMsg('vat-activities-shares-col-net-rate', 'Taux net')}</Table.Head>
						{#each reponse.years as y (y.year)}
							<Table.Head scope="col" class="text-right" data-testid={`vat-activity-shares-year-${y.year}`}>
								{String(y.year)}
								{#if !y.counted && y.provisional}
									<span class="block text-xs font-normal text-text-muted">
										{i18nMsg('vat-activities-shares-not-counted', 'en cours, non comptée')}
									</span>
								{/if}
							</Table.Head>
						{/each}
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each reponse.activities as a (a.activityId)}
						<Table.Row data-testid={`vat-activity-shares-row-${a.activityId}`}>
							<Table.Cell>
								{a.activityNumber}
								{a.label}
								{#if !a.active}
									<StatusBadge tone="neutral" label={i18nMsg('vat-activities-shares-inactive', 'inactive')} />
								{/if}
							</Table.Cell>
							<Table.Cell data-testid={`vat-activity-shares-rate-${a.activityId}`}>
								{#if a.netRate !== null}{libelleTaux(a.netRate.rate, locale)} ·{/if}
								{nature(a)}
							</Table.Cell>
							{#each a.shares as s (s.year)}
								<Table.Cell class="text-right">
									<Amount value={montant(s.turnover)} />
									<span class="block text-xs text-text-muted">{part(s.sharePct)}</span>
								</Table.Cell>
							{/each}
						</Table.Row>
					{/each}
					<Table.Row data-testid="vat-activity-shares-unallocated">
						<Table.Cell colspan={2}>
							{i18nMsg('vat-activities-shares-unallocated', 'Exportations et prestations exonérées non ventilées par activité')}
						</Table.Cell>
						{#each reponse.years as y (y.year)}
							<Table.Cell class="text-right"><Amount value={montant(y.unallocatedExemptTurnover)} /></Table.Cell>
						{/each}
					</Table.Row>
					<Table.Row data-testid="vat-activity-shares-notification-procedure">
						<Table.Cell colspan={2}>
							{i18nMsg('vat-activities-shares-notification-procedure', 'Transferts en procédure de déclaration')}
						</Table.Cell>
						{#each reponse.years as y (y.year)}
							<Table.Cell class="text-right"><Amount value={montant(y.notificationProcedureTurnover)} /></Table.Cell>
						{/each}
					</Table.Row>
					<Table.Row data-testid="vat-activity-shares-total">
						<Table.Cell colspan={2} class="font-semibold">{i18nMsg('vat-activities-shares-total', 'Total')}</Table.Cell>
						{#each reponse.years as y (y.year)}
							<Table.Cell class="text-right"><Amount value={montant(y.total)} strong /></Table.Cell>
						{/each}
					</Table.Row>
				</Table.Body>
			</Table.Root>
			{#if reponse.warnings.length > 0}
				<ul class="space-y-1" data-testid="vat-activity-shares-warnings">
					{#each reponse.warnings as w, i (i)}
						<li class="text-sm text-warning" data-testid={`vat-activity-shares-warning-${w.activityId}`}>
							{vatActivityWarningText(w, activiteDe(reponse, w.activityId), reponse, locale)}
						</li>
					{/each}
				</ul>
			{/if}
		{/if}
	{/if}
</section>
