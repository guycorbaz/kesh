<!--
  Story tva1-1b (#394, AC-1) — *Paramètres → Codes TVA* (Administrateur).

  Une seule lecture `GET /vat-codes?includeInactive=true` au chargement et après chaque
  mutation ; la case des inactifs filtre côté client (cibles d'équivalence et marques
  « employé » se lisent sur la liste complète). Codes groupés par genre, dans l'ordre du
  serveur. Création et modification par `VatCodeDialog` ; désactivation et réactivation par
  un `PUT` plein des valeurs reçues (`payloadOf`) ; suppression d'un code sans emploi,
  confirmée, avec sa version ; *Installer le jeu suisse* et son compte rendu détaillé.
  Conflit de version ou code supprimé entre-temps : message du serveur, puis rechargement.
-->
<script lang="ts">
	import { PageHeader } from '$lib/components/ui/page-header';
	import { onMount } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '$lib/components/ui/button';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
	import { listVatRates } from '$lib/features/vat-rates/vat-rates.api';
	// Story tva1-2b (#395, AC-1, C-2-11) : l'installation du jeu suisse ajoute des taux ; le
	// cache des taux des formulaires est vidé, quelle qu'en soit l'issue.
	import { resetVatRatesCache } from '$lib/features/vat-rates/vat-rates.store.svelte';
	import {
		listVatCodes,
		updateVatCode,
		deleteVatCode,
		installSwissSet,
		payloadOf,
	} from '$lib/features/vat-codes/vat-codes.api';
	import {
		codeDescription,
		codeLabel,
		formBoxDisplay,
		kindLabel,
		skipReasonLabel,
	} from '$lib/features/vat-codes/vat-codes-labels';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import { todayInZurich } from '$lib/shared/utils/local-date';
	import { hasDeductible } from '$lib/features/vat-codes/vat-codes.rules';
	import VatCodeDialog from '$lib/features/vat-codes/VatCodeDialog.svelte';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import {
		VAT_CODE_KINDS,
		type SwissSetRate,
		type SwissSetReport,
		type VatCodeResponse,
	} from '$lib/features/vat-codes/vat-codes.types';

	let codes = $state<VatCodeResponse[]>([]);
	let categories = $state<string[]>([]);
	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let showInactive = $state(false);
	let busy = $state(false);

	let dialogOpen = $state(false);
	let editing = $state<VatCodeResponse | null>(null);
	let toDelete = $state<VatCodeResponse | null>(null);
	let deleteOpen = $state(false);
	let installOpen = $state(false);
	let report = $state<SwissSetReport | null>(null);
	let reportOpen = $state(false);

	/** Les codes affichés, groupés par genre dans l'ordre du serveur. */
	const grouped = $derived(
		VAT_CODE_KINDS.map(
			(k) => [k, codes.filter((c) => c.kind === k && (showInactive || c.active))] as const,
		).filter(([, list]) => list.length > 0),
	);

	/** Catégories proposées : celles des taux (historique compris), sans doublon ni `exempt`. */
	function categoriesOf(rates: { category: string }[]): string[] {
		const vues: string[] = [];
		for (const r of rates) {
			if (r.category.trim().toLowerCase() === 'exempt') continue;
			if (!vues.includes(r.category)) vues.push(r.category);
		}
		return vues;
	}

	async function load() {
		loading = true;
		loadError = null;
		try {
			// Story 81-1c (AC-12, AC-13) : le chiffre déduit du taux, à la date du jour de Zurich.
			codes = await listVatCodes(todayInZurich());
		} catch (e) {
			loadError = errorMessageOf(
				e,
				i18nMsg('vat-codes-load-error', 'Impossible de charger les codes TVA.'),
			);
		} finally {
			loading = false;
		}
	}

	async function loadCategories() {
		try {
			categories = categoriesOf(await listVatRates(true));
		} catch (e) {
			categories = [];
			toast.error(errorMessageOf(e));
		}
	}

	onMount(() => {
		void load();
		void loadCategories();
		// Story 86-2 (C-2-4) : l'écran montre les activités — relues à son montage, pour qu'un
		// libellé renommé ou une activité désactivée ne reste pas périmé d'une visite à l'autre.
		void ActivitesDeLaSociete.recharger().catch(() => {});
	});

	/** Story 86-2 (AC-10) — la colonne *Activité* : « numéro libellé », « — » sans activité. */
	function activiteDuCode(c: VatCodeResponse): string {
		const id = c.activityId ?? null;
		if (id === null) return '—';
		const a = ActivitesDeLaSociete.parId(id);
		if (!a) return `#${id}`;
		const texte = i18nMsg('vat-codes-activity-value', '{ $number } { $label }', {
			number: a.activityNumber,
			label: a.label,
		});
		return a.active
			? texte
			: `${texte} ${i18nMsg('vat-codes-select-activity-inactive-mark', '(activité inactive)')}`;
	}

	/** Conflit de version ou code supprimé entre-temps : le message, puis la liste relue. */
	async function stale(message: string) {
		toast.error(message);
		await load();
	}

	async function failed(e: unknown) {
		if (isApiError(e) && (e.code === 'OPTIMISTIC_LOCK_CONFLICT' || e.status === 404)) {
			await stale(errorMessageOf(e));
		} else {
			toast.error(errorMessageOf(e));
		}
	}

	function openCreate() {
		editing = null;
		dialogOpen = true;
	}

	function openEdit(c: VatCodeResponse) {
		editing = c;
		dialogOpen = true;
	}

	async function saved() {
		toast.success(i18nMsg('vat-codes-saved', 'Code TVA enregistré.'));
		await load();
	}

	async function toggleActive(c: VatCodeResponse) {
		if (busy) return;
		busy = true;
		try {
			await updateVatCode(c.id, { ...payloadOf(c), active: !c.active, version: c.version });
			toast.success(
				c.active
					? i18nMsg('vat-codes-deactivated', 'Code TVA désactivé.')
					: i18nMsg('vat-codes-reactivated', 'Code TVA réactivé.'),
			);
			await load();
		} catch (e) {
			await failed(e);
		} finally {
			busy = false;
		}
	}

	function askDelete(c: VatCodeResponse) {
		toDelete = c;
		deleteOpen = true;
	}

	async function confirmDelete() {
		if (!toDelete || busy) return;
		busy = true;
		try {
			await deleteVatCode(toDelete.id, toDelete.version);
			deleteOpen = false;
			toast.success(i18nMsg('vat-codes-deleted', 'Code TVA supprimé.'));
			await load();
		} catch (e) {
			deleteOpen = false;
			await failed(e);
		} finally {
			busy = false;
		}
	}

	async function confirmInstall() {
		if (busy) return;
		busy = true;
		try {
			report = await installSwissSet();
			installOpen = false;
			reportOpen = true;
			await load();
			await loadCategories();
		} catch (e) {
			installOpen = false;
			toast.error(errorMessageOf(e));
		} finally {
			resetVatRatesCache();
			busy = false;
		}
	}

	function rateText(r: SwissSetRate): string {
		return i18nMsg('vat-codes-report-rate', '{ $category }, dès le { $date }', {
			category: vatCategoryLabel(r.category),
			date: formatSwissDate(r.validFrom),
		});
	}
</script>

<svelte:head>
	<title>{i18nMsg('vat-codes-title', 'Codes TVA')} — Kesh</title>
</svelte:head>

<div class="mx-auto max-w-5xl space-y-6 p-4">
	<PageHeader
		title={i18nMsg('vat-codes-title', 'Codes TVA')}
		description={i18nMsg(
			'vat-codes-subtitle',
			"Un code dit ce qu'est une opération pour le décompte de TVA ; le taux en découle à la date de l'opération, par la catégorie du code.",
		)}
	>
		{#snippet actions()}
			<Button onclick={openCreate} data-testid="vat-codes-new">
				{i18nMsg('vat-codes-new', 'Nouveau code')}
			</Button>
		{/snippet}
	</PageHeader>

	<div>
		<Button variant="outline" onclick={() => (installOpen = true)} data-testid="vat-codes-install">
			{i18nMsg('vat-codes-install', 'Installer le jeu suisse')}
		</Button>
	</div>

	<label class="flex items-center gap-2 text-sm">
		<input type="checkbox" bind:checked={showInactive} data-testid="vat-codes-show-inactive" />
		{i18nMsg('vat-codes-show-inactive', 'Afficher les codes inactifs')}
	</label>

	{#if loading}
		<p class="text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if loadError}
		<p class="text-destructive" data-testid="vat-codes-load-error">{loadError}</p>
	{:else}
		{#each grouped as [kind, list] (kind)}
			<section class="rounded-lg border p-4" data-testid={`vat-codes-group-${kind}`}>
				<h2 class="mb-3 text-lg font-semibold">{kindLabel(kind)}</h2>
				<table class="w-full text-sm">
					<thead>
						<tr class="text-left text-text-muted">
							<th class="py-1 pr-2">{i18nMsg('vat-codes-col-code', 'Code')}</th>
							<th class="py-1 pr-2">{i18nMsg('vat-codes-col-label', 'Libellé')}</th>
							<th class="py-1 pr-2">{i18nMsg('vat-codes-col-form-box', 'Chiffre')}</th>
							<th class="py-1 pr-2">{i18nMsg('vat-codes-col-category', 'Catégorie')}</th>
							<th class="py-1 pr-2">{i18nMsg('vat-codes-col-methods', 'Méthodes')}</th>
							<th class="py-1 pr-2" data-testid="vat-codes-col-activity">{i18nMsg('vat-codes-col-activity', 'Activité')}</th>
							<th class="py-1 pr-2">{i18nMsg('vat-codes-col-deductible', 'Part déductible')}</th>
							<th class="py-1 pr-2">{i18nMsg('vat-codes-col-status', 'État')}</th>
							<th class="py-1 text-right">{i18nMsg('vat-codes-col-actions', 'Actions')}</th>
						</tr>
					</thead>
					<tbody>
						{#each list as c (c.id)}
							<tr class="border-t align-top" data-testid={`vat-codes-row-${c.code}`}>
								<td class="py-2 pr-2 font-medium">{c.code}</td>
								<td class="py-2 pr-2">
									{codeLabel(c)}
									{#if codeDescription(c)}
										<span
											class="block text-xs text-text-muted"
											data-testid={`vat-codes-description-${c.code}`}
										>
											{codeDescription(c)}
										</span>
									{/if}
									<!-- Story 85-6b2 (AC-3) — l'attribut d'autoliquidation, en texte (l'écran n'a pas
									     de pastille), au patron de la ligne « employé ». -->
									{#if c.reverseCharge}
										<span
											class="block text-xs text-text-muted"
											data-testid={`vat-codes-reverse-charge-${c.code}`}
										>
											{i18nMsg('vat-codes-reverse-charge', 'Autoliquidation par le preneur')}
										</span>
									{/if}
								</td>
								<td class="py-2 pr-2" data-testid={`vat-codes-form-box-${c.code}`}>
									{formBoxDisplay(c)}
								</td>
								<td class="py-2 pr-2">{c.rateCategory ? vatCategoryLabel(c.rateCategory) : '—'}</td>
								<td class="py-2 pr-2">{c.methods.map(vatMethodLabel).join(', ')}</td>
								<td class="py-2 pr-2" data-testid={`vat-codes-activity-${c.code}`}>{activiteDuCode(c)}</td>
								<td class="py-2 pr-2">{hasDeductible(c.kind, c.formBox) ? `${c.deductiblePct} %` : '—'}</td>
								<td class="py-2 pr-2">
									{#if c.active}
										<span class="text-success">{i18nMsg('vat-codes-active', 'Actif')}</span>
									{:else}
										<span class="text-text-muted">{i18nMsg('vat-codes-inactive', 'Inactif')}</span>
									{/if}
									{#if c.inUse}
										<span class="block text-xs text-text-muted" data-testid={`vat-codes-in-use-${c.code}`}>
											{i18nMsg('vat-codes-in-use', 'employé')}
										</span>
									{/if}
								</td>
								<td class="py-2 text-right whitespace-nowrap">
									<Button
										variant="outline"
										size="sm"
										onclick={() => openEdit(c)}
										data-testid={`vat-codes-edit-${c.code}`}
									>
										{i18nMsg('common-edit', 'Modifier')}
									</Button>
									<Button
										variant="ghost"
										size="sm"
										disabled={busy}
										onclick={() => toggleActive(c)}
										data-testid={`vat-codes-toggle-${c.code}`}
									>
										{c.active
											? i18nMsg('vat-codes-deactivate', 'Désactiver')
											: i18nMsg('vat-codes-reactivate', 'Réactiver')}
									</Button>
									{#if !c.inUse}
										<Button
											variant="ghost"
											size="sm"
											disabled={busy}
											onclick={() => askDelete(c)}
											data-testid={`vat-codes-delete-${c.code}`}
										>
											{i18nMsg('vat-codes-delete', 'Supprimer')}
										</Button>
									{/if}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</section>
		{/each}
		{#if grouped.length === 0}
			<p class="text-text-muted" data-testid="vat-codes-empty">
				{i18nMsg('vat-codes-empty', 'Aucun code TVA. Installez le jeu suisse ou créez un code.')}
			</p>
		{/if}
	{/if}
</div>

<VatCodeDialog
	bind:open={dialogOpen}
	code={editing}
	{codes}
	{categories}
	onSaved={saved}
	onStale={stale}
/>

<Dialog.Root bind:open={deleteOpen}>
	<Dialog.Content data-testid="vat-codes-delete-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('vat-codes-delete-title', 'Supprimer ce code TVA ?')}</Dialog.Title>
		</Dialog.Header>
		{#if toDelete}
			<p class="text-sm">
				{i18nMsg(
					'vat-codes-delete-body',
					'Le code { $code } ({ $label }) sera supprimé. Cette suppression ne peut pas être annulée.',
					{ code: toDelete.code, label: codeLabel(toDelete) },
				)}
			</p>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (deleteOpen = false)} disabled={busy}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button
				variant="destructive"
				onclick={confirmDelete}
				disabled={busy}
				data-testid="vat-codes-delete-confirm"
			>
				{i18nMsg('vat-codes-delete-confirm', 'Supprimer définitivement')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={installOpen}>
	<Dialog.Content data-testid="vat-codes-install-dialog">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('vat-codes-install-title', 'Installer le jeu suisse ?')}</Dialog.Title>
		</Dialog.Header>
		<p class="text-sm">
			{i18nMsg(
				'vat-codes-install-body',
				"Kesh ajoute à la société les codes du jeu suisse et les taux de TVA de 2018 à 2023 qui lui manquent. Un code ou un taux déjà présent est laissé tel quel, à deux exceptions près : le code OPTION, s'il est resté tel que le jeu l'avait posé, perd la méthode des taux de la dette fiscale nette et celle des taux forfaitaires, qui ne lui sont pas admises ; les anciens codes d'acquisition APSETR et APSETRRED, s'il y en a, sont désactivés, leurs écritures intactes. Le compte rendu dit ensuite ce qui a été ajouté, ignoré ou modifié.",
			)}
		</p>
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (installOpen = false)} disabled={busy}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button onclick={confirmInstall} disabled={busy} data-testid="vat-codes-install-confirm">
				{i18nMsg('vat-codes-install-confirm', 'Installer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={reportOpen}>
	<Dialog.Content class="sm:max-w-lg" data-testid="vat-codes-install-report">
		<Dialog.Header>
			<Dialog.Title>{i18nMsg('vat-codes-report-title', 'Jeu suisse : compte rendu')}</Dialog.Title>
		</Dialog.Header>
		{#if report}
			<dl class="grid gap-3 text-sm">
				<div
					data-testid="vat-codes-report-codes-installed"
					data-count={report.codesInstalled.length}
				>
					<dt class="font-medium">
						{i18nMsg('vat-codes-report-codes-installed', 'Codes installés ({ $count })', {
							count: report.codesInstalled.length,
						})}
					</dt>
					<dd>
						{report.codesInstalled.length
							? report.codesInstalled.join(', ')
							: i18nMsg('vat-codes-report-none', 'aucun')}
					</dd>
				</div>
				<div
					data-testid="vat-codes-report-codes-skipped"
					data-count={report.codesSkipped.length}
				>
					<dt class="font-medium">
						{i18nMsg('vat-codes-report-codes-skipped', 'Codes ignorés, déjà présents ({ $count })', {
							count: report.codesSkipped.length,
						})}
					</dt>
					<dd>
						{report.codesSkipped.length
							? report.codesSkipped.join(', ')
							: i18nMsg('vat-codes-report-none', 'aucun')}
					</dd>
				</div>
				<!-- Les deux exceptions annoncées par le dialogue (Story 86-4c, AC-18 ; Story 83-4a,
				     AC-14) : un code restreint figure aussi parmi les codes ignorés, déjà présents. -->
				<div
					data-testid="vat-codes-report-codes-restricted"
					data-count={report.codesRestricted.length}
				>
					<dt class="font-medium">
						{i18nMsg(
							'vat-codes-report-codes-restricted',
							'Codes restreints à la méthode effective ({ $count })',
							{ count: report.codesRestricted.length },
						)}
					</dt>
					<dd>
						{report.codesRestricted.length
							? report.codesRestricted.join(', ')
							: i18nMsg('vat-codes-report-none', 'aucun')}
					</dd>
				</div>
				<div
					data-testid="vat-codes-report-codes-retired"
					data-count={report.codesRetired.length}
				>
					<dt class="font-medium">
						{i18nMsg('vat-codes-report-codes-retired', 'Anciens codes désactivés ({ $count })', {
							count: report.codesRetired.length,
						})}
					</dt>
					<dd>
						{report.codesRetired.length
							? report.codesRetired.join(', ')
							: i18nMsg('vat-codes-report-none', 'aucun')}
					</dd>
				</div>
				<div
					data-testid="vat-codes-report-rates-installed"
					data-count={report.ratesInstalled.length}
				>
					<dt class="font-medium">
						{i18nMsg('vat-codes-report-rates-installed', 'Taux installés ({ $count })', {
							count: report.ratesInstalled.length,
						})}
					</dt>
					<dd>
						{#if report.ratesInstalled.length}
							<ul class="list-disc pl-5">
								{#each report.ratesInstalled as r (r.category + r.validFrom)}
									<li>{rateText(r)}</li>
								{/each}
							</ul>
						{:else}
							{i18nMsg('vat-codes-report-none', 'aucun')}
						{/if}
					</dd>
				</div>
				<div
					data-testid="vat-codes-report-rates-skipped"
					data-count={report.ratesSkipped.length}
				>
					<dt class="font-medium">
						{i18nMsg('vat-codes-report-rates-skipped', 'Taux ignorés ({ $count })', {
							count: report.ratesSkipped.length,
						})}
					</dt>
					<dd>
						{#if report.ratesSkipped.length}
							<ul class="list-disc pl-5">
								{#each report.ratesSkipped as r (r.category + r.validFrom)}
									<li data-testid={`vat-codes-report-skip-${r.reason}`}>
										{rateText(r)} — {skipReasonLabel(r.reason)}
									</li>
								{/each}
							</ul>
						{:else}
							{i18nMsg('vat-codes-report-none', 'aucun')}
						{/if}
					</dd>
				</div>
			</dl>
		{/if}
		<Dialog.Footer>
			<Button onclick={() => (reportOpen = false)} data-testid="vat-codes-report-close">
				{i18nMsg('vat-codes-report-close', 'Fermer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
