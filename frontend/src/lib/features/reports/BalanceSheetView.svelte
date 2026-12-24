<script lang="ts">
	// Story 9-1 — Vue Bilan. Story 14-3c — section Capitaux propres par rôle.
	// Story 46-2 — avec `groupedRows` (réponse demandée avec `detailLevel`), chaque
	// section rend ses lignes groupées ; sans, la vue à plat d'avant, inchangée
	// (sous-titres de rôle des fonds propres compris, D4). Totaux, lignes calculées
	// et équation restent à leur place dans les deux cas.
	import Big from 'big.js';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { accountRoleKey, type AccountRole } from '$lib/features/accounts/accounts.types';
	import AccountCurrencyBalance from './AccountCurrencyBalance.svelte';
	import AccountLink from './AccountLink.svelte';
	import AccountInfo from './AccountInfo.svelte';
	import GroupedReportRows, { BALANCE_COLUMNS } from './GroupedReportRows.svelte';
	import MirrorOfNote from './MirrorOfNote.svelte';
	import {
		formatCurrencyFigure,
		formatReportAmount,
		isReportEmpty,
		showsRetainedEarningsLine,
	} from './reports.api';
	import ReportPeriodHeading from './ReportPeriodHeading.svelte';
	import type { ExerciceBornes } from './reports-url';
	import type { AccountBalance, BalanceSheetDto, GroupedRow } from './reports.types';

	interface Props {
		dto: BalanceSheetDto;
		/** Story 46-2 — clic sur l'accordéon d'un groupe (vue groupée seulement). */
		onToggleGroup?: (row: GroupedRow) => void;
		/** Story 55-1a (AC-17) — les exercices de la société, pour l'en-tête de la période. */
		fiscalYears?: readonly ExerciceBornes[];
	}
	let { dto, onToggleGroup = () => {}, fiscalYears = [] }: Props = $props();

	// Story 46-2 — vue groupée si la réponse en porte les lignes.
	let grouped = $derived(dto.groupedRows && dto.grouping ? dto.groupedRows : null);
	let subtotalPosition = $derived(dto.grouping?.subtotalPosition ?? 'header');

	let empty = $derived(isReportEmpty('balance-sheet', dto));
	// Ligne calculée « Résultat reporté » omise à zéro (correctif fix-bilan-resultat-reporte).
	let showRetained = $derived(showsRetainedEarningsLine(dto));

	const fmt = formatReportAmount;

	// Story 14-3c — groupes de rôle de la section Capitaux propres, dans l'ordre reçu
	// du backend (tri par rang de rôle déjà fait côté serveur — NE PAS re-trier). Les
	// comptes de même rôle sont consécutifs, on les regroupe sous un sous-titre de rôle.
	let equityGroups = $derived.by(() => {
		const groups: { role: AccountRole | null; rows: AccountBalance[] }[] = [];
		for (const row of dto.equity) {
			const last = groups[groups.length - 1];
			if (last && last.role === row.role) {
				last.rows.push(row);
			} else {
				groups.push({ role: row.role, rows: [row] });
			}
		}
		return groups;
	});

	// Total capitaux propres = comptes physiques + 2 lignes calculées virtuelles.
	let totalEquityAll = $derived(
		(() => {
			try {
				return new Big(dto.totalEquity).plus(dto.retainedEarnings).plus(dto.equityResult).toString();
			} catch {
				return '0';
			}
		})(),
	);

	// Story 110-8 (#1890) — Total passifs et capitaux propres = passifs + capitaux propres
	// (comptes physiques + les 2 lignes calculées).
	let totalLiabilitiesAndEquity = $derived(
		(() => {
			try {
				return new Big(dto.totalLiabilities).plus(totalEquityAll).toString();
			} catch {
				return '0';
			}
		})(),
	);

	let equityBig = $derived(
		(() => {
			try {
				return new Big(dto.equityResult);
			} catch {
				return new Big(0);
			}
		})(),
	);

	let equityClass = $derived(
		equityBig.gt(0)
			? 'text-green-700 font-semibold'
			: equityBig.lt(0)
				? 'text-red-700 font-semibold'
				: 'text-gray-700',
	);

	// P16 — fallback inclut "(avant clôture)" pour cohérence avec la valeur i18n canonique
	// et préserve la nuance OR Art. 960b (résultat pre-clôture vs définitif).
	let equityLabel = $derived(
		equityBig.gt(0)
			? i18nMsg('reports-equity-result-profit', "Bénéfice de l'exercice")
			: equityBig.lt(0)
				? i18nMsg('reports-equity-result-loss', "Perte de l'exercice")
				: i18nMsg('reports-equity-result-section-title', "Résultat de l'exercice (avant clôture)"),
	);

	// Story 14-1 — Résultat reporté (report à-nouveau virtuel) = cumul P&L des exercices
	// antérieurs. Négatif → « Perte reportée ».
	let retainedBig = $derived(
		(() => {
			try {
				return new Big(dto.retainedEarnings);
			} catch {
				return new Big(0);
			}
		})(),
	);

	let retainedClass = $derived(
		retainedBig.gt(0)
			? 'text-green-700 font-semibold'
			: retainedBig.lt(0)
				? 'text-red-700 font-semibold'
				: 'text-gray-700',
	);

	// Story 14-3c (D1) : la ligne CALCULÉE doit être explicitement marquée « (calculé) »
	// pour la distinguer d'un compte physique de rôle RetainedEarnings itemisé au-dessus.
	// Le cas perte reste `reports-retained-earnings-loss` (« Perte reportée ») comme
	// aujourd'hui ; le cas bénéfice utilise la nouvelle clé marquée calculée (le cas nul
	// n'est plus affiché : `showRetained`, correctif fix-bilan-resultat-reporte).
	let retainedLabel = $derived(
		retainedBig.lt(0)
			? i18nMsg('reports-retained-earnings-loss', 'Perte reportée')
			: i18nMsg('reports-retained-earnings-calculated', 'Résultat reporté (calculé)'),
	);
</script>

<section class="space-y-4">
	<!-- Story 55-1a (AC-17) — la période réelle de la réponse, et l'exercice dont elle est l'entier ou une partie. -->
	<header>
		<ReportPeriodHeading from={dto.period.startDate} to={dto.period.endDate} {fiscalYears} />
	</header>

	{#if empty}
		<p class="rounded bg-blue-50 p-4 text-blue-900" role="status">
			{i18nMsg('reports-error-no-entries-in-period', 'Aucune écriture sur cette période.')}
		</p>
	{:else}
		<div class="grid gap-6 lg:grid-cols-2">
			<div>
				<h3 class="text-lg font-semibold">
					{i18nMsg('reports-section-assets', 'Actifs')}
				</h3>
				<table class="mt-2 w-full border-collapse">
					<thead>
						<tr class="border-b bg-gray-50 text-left text-sm">
							<th class="px-2 py-1">{i18nMsg('reports-column-account-number', 'N° de compte')}</th>
							<th class="px-2 py-1">{i18nMsg('reports-column-account-name', 'Intitulé')}</th>
							<th class="px-2 py-1 text-right">{i18nMsg('reports-column-balance', 'Solde')}</th>
						</tr>
					</thead>
					<tbody>
						{#if grouped}
							<GroupedReportRows
								rows={grouped.assets}
								{subtotalPosition}
								columns={BALANCE_COLUMNS}
								period={dto.period}
								onToggle={onToggleGroup}
							/>
						{:else}
						{#each dto.assets as a (a.accountId)}
							<tr class:opacity-60={!a.active} data-testid="report-row-{a.accountNumber}">
								<td class="px-2 py-1 font-mono">
									<AccountLink accountId={a.accountId} number={a.accountNumber} from={dto.period.startDate} to={dto.period.endDate} />{' '}<AccountInfo accountId={a.accountId} number={a.accountNumber} name={a.accountName} date={dto.period.endDate} testId="account-info-{a.accountNumber}" />
								</td>
								<td class="px-2 py-1">{a.accountName}<AccountCurrencyBalance account={a} /><MirrorOfNote account={a} from={dto.period.startDate} to={dto.period.endDate} /></td>
								<td class="px-2 py-1 text-right font-mono">{fmt(a.balance)}</td>
							</tr>
						{/each}
						{/if}
					</tbody>
					<tfoot>
						<tr class="border-t border-text-muted font-semibold">
							<td colspan="2" class="px-2 py-1"
								>{i18nMsg('reports-total-assets', 'Total actifs')}</td
							>
							<td class="px-2 py-1 text-right font-mono">{fmt(dto.totalAssets)}</td>
						</tr>
					</tfoot>
				</table>
			</div>

			<div>
				<h3 class="text-lg font-semibold">
					{i18nMsg('reports-section-liabilities', 'Passifs')}
				</h3>
				<table class="mt-2 w-full border-collapse">
					<thead>
						<tr class="border-b bg-gray-50 text-left text-sm">
							<th class="px-2 py-1">{i18nMsg('reports-column-account-number', 'N° de compte')}</th>
							<th class="px-2 py-1">{i18nMsg('reports-column-account-name', 'Intitulé')}</th>
							<th class="px-2 py-1 text-right">{i18nMsg('reports-column-balance', 'Solde')}</th>
						</tr>
					</thead>
					<tbody>
						{#if grouped}
							<GroupedReportRows
								rows={grouped.liabilities}
								{subtotalPosition}
								columns={BALANCE_COLUMNS}
								period={dto.period}
								onToggle={onToggleGroup}
							/>
						{:else}
						{#each dto.liabilities as l (l.accountId)}
							<tr class:opacity-60={!l.active} data-testid="report-row-{l.accountNumber}">
								<td class="px-2 py-1 font-mono">
									<AccountLink accountId={l.accountId} number={l.accountNumber} from={dto.period.startDate} to={dto.period.endDate} />{' '}<AccountInfo accountId={l.accountId} number={l.accountNumber} name={l.accountName} date={dto.period.endDate} testId="account-info-{l.accountNumber}" />
								</td>
								<td class="px-2 py-1">{l.accountName}<AccountCurrencyBalance account={l} /><MirrorOfNote account={l} from={dto.period.startDate} to={dto.period.endDate} /></td>
								<td class="px-2 py-1 text-right font-mono">{fmt(l.balance)}</td>
							</tr>
						{/each}
						{/if}
					</tbody>
					<tfoot>
						<tr class="border-t border-text-muted font-semibold">
							<td colspan="2" class="px-2 py-1"
								>{i18nMsg('reports-total-liabilities', 'Total passifs')}</td
							>
							<td class="px-2 py-1 text-right font-mono">{fmt(dto.totalLiabilities)}</td>
						</tr>
					</tfoot>
				</table>
			</div>

			<!-- Story 14-3c : section Capitaux propres dédiée, groupée par rôle. Les comptes
			     physiques de fonds propres (ex-noyés dans les Passifs) apparaissent ici sous
			     un sous-titre de rôle, suivis des 2 lignes CALCULÉES distinctes (D1). -->
			<div class="lg:col-span-2">
				<h3 class="text-lg font-semibold">
					{i18nMsg('reports-section-equity', 'Capitaux propres')}
				</h3>
				<table class="mt-2 w-full border-collapse" data-testid="balance-sheet-equity">
					<thead>
						<tr class="border-b bg-gray-50 text-left text-sm">
							<th class="px-2 py-1">{i18nMsg('reports-column-account-number', 'N° de compte')}</th>
							<th class="px-2 py-1">{i18nMsg('reports-column-account-name', 'Intitulé')}</th>
							<th class="px-2 py-1 text-right">{i18nMsg('reports-column-balance', 'Solde')}</th>
						</tr>
					</thead>
					<tbody>
						<!-- Clé = `group.role` : identité intrinsèque et STABLE du groupe. Le
					     backend garantit un seul groupe contigu par rôle (tri par rang) → clé
					     unique ; `is_equity_role` garantit un rôle non-null dans `equity` → pas
					     de collision de clé null. Ni l'index (réutilisation de nœud DOM si un
					     groupe disparaît, ECH pass 2) ni un fallback `?? 'none'` ne conviennent. -->
					{#if grouped}
						<GroupedReportRows
							rows={grouped.equity}
							{subtotalPosition}
							columns={BALANCE_COLUMNS}
							accountsOnly
							period={dto.period}
							onToggle={onToggleGroup}
						/>
					{:else}
					{#each equityGroups as group (group.role)}
							{#if group.role}
								<tr class="bg-gray-100 text-sm font-semibold">
									<td colspan="3" class="px-2 py-1"
										>{i18nMsg(accountRoleKey(group.role), group.role)}</td
									>
								</tr>
							{/if}
							{#each group.rows as e (e.accountId)}
								<tr class:opacity-60={!e.active}>
									<td class="px-2 py-1 pl-4 font-mono">
										<AccountLink accountId={e.accountId} number={e.accountNumber} from={dto.period.startDate} to={dto.period.endDate} />{' '}<AccountInfo accountId={e.accountId} number={e.accountNumber} name={e.accountName} date={dto.period.endDate} testId="account-info-{e.accountNumber}" />
									</td>
									<td class="px-2 py-1">{e.accountName}<AccountCurrencyBalance account={e} /></td>
									<td class="px-2 py-1 text-right font-mono">{fmt(e.balance)}</td>
								</tr>
							{/each}
						{/each}
					{/if}
						{#if showRetained}
							<tr data-testid="balance-sheet-retained-earnings">
								<td colspan="2" class="px-2 py-1 {retainedClass}">{retainedLabel}</td>
								<td class="px-2 py-1 text-right font-mono {retainedClass}"
									>{formatCurrencyFigure(dto.retainedEarnings)}</td
								>
							</tr>
						{/if}
						<tr>
							<td colspan="2" class="px-2 py-1 {equityClass}">{equityLabel}</td>
							<td class="px-2 py-1 text-right font-mono {equityClass}">{fmt(dto.equityResult)}</td>
						</tr>
					</tbody>
					<tfoot>
						<tr class="border-t border-text-muted font-semibold">
							<td colspan="2" class="px-2 py-1"
								>{i18nMsg('reports-total-equity', 'Total capitaux propres')}</td
							>
							<td class="px-2 py-1 text-right font-mono">{fmt(totalEquityAll)}</td>
						</tr>
					</tfoot>
				</table>
			</div>

			<!-- Story 110-8 (#1890) : la somme qui boucle l'équation, sous les capitaux propres,
			     dans la vue à plat comme dans la vue groupée. -->
			<div
				class="flex justify-between border-t border-text-muted px-2 py-1 font-semibold lg:col-span-2"
				data-testid="balance-sheet-total-liabilities-and-equity"
			>
				<span
					>{i18nMsg('reports-total-liabilities-and-equity', 'Total passifs et capitaux propres')}</span
				>
				<span class="font-mono">{fmt(totalLiabilitiesAndEquity)}</span>
			</div>
		</div>

		{#if !dto.equationHolds}
			<p class="rounded bg-red-50 p-3 text-sm text-red-900" role="alert">
				{i18nMsg(
					'reports-equation-warning',
					'⚠️ Équation bilan déséquilibrée (vérifier données source).',
				)}
			</p>
		{/if}
	{/if}
</section>
