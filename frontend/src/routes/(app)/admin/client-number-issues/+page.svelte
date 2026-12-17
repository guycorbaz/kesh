<!--
  Story 106-1 (#2049) — liste des fiches de client dont le numéro est à
  corriger (collision entre fiches actives, ou forme normalisée trop longue).
  Administrateur seulement (`+page.ts`). Chaque ligne s'ouvre par son numéro,
  qui renvoie à la liste des contacts filtrée sur ce numéro (faute de page de
  fiche). Pas de pagination : l'ensemble est borné par le parc.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import * as Table from '$lib/components/ui/table';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import {
		fetchClientNumberIssues,
		contactSearchHref,
		issueRows,
		type IssueRow,
	} from '$lib/features/contacts/client-number-issues.api';
	import { setClientNumberIssuesState } from '$lib/features/contacts/client-number-issues.svelte';

	let rows = $state<IssueRow[]>([]);
	let loading = $state(true);
	let loadError = $state(false);

	onMount(async () => {
		try {
			const issues = await fetchClientNumberIssues();
			rows = issueRows(issues);
			// Le bandeau suit la lecture que la page vient de faire.
			setClientNumberIssuesState(issues);
		} catch {
			loadError = true;
		} finally {
			loading = false;
		}
	});

	function reason(row: IssueRow): string {
		if (row.kind === 'collision') {
			return i18nMsg(
				'contacts-client-number-issues-reason-collision',
				'En collision avec : { $others }',
				{ others: row.others.join(', ') },
			);
		}
		return i18nMsg(
			'contacts-client-number-issues-reason-overlong',
			'Trop long : { $chars } caractères une fois normalisé (50 au plus)',
			{ chars: row.canonicalChars },
		);
	}
</script>

<svelte:head>
	<title>{i18nMsg('contacts-client-number-issues-title', 'Numéros de client à corriger')} — Kesh</title>
</svelte:head>

<PageHeader
	title={i18nMsg('contacts-client-number-issues-title', 'Numéros de client à corriger')}
	description={i18nMsg(
		'contacts-client-number-issues-description',
		'Changez le numéro de la fiche dans le carnet d’adresses, ou archivez-la.',
	)}
/>

{#if loading}
	<p class="text-sm text-text-muted" data-testid="client-number-issues-loading">
		{i18nMsg('common-loading', 'Chargement…')}
	</p>
{:else if loadError}
	<p class="text-sm text-destructive" data-testid="client-number-issues-error">
		{i18nMsg(
			'contacts-client-number-issues-error',
			'Les numéros de client à corriger n’ont pas pu être lus.',
		)}
	</p>
{:else if rows.length === 0}
	<EmptyState data-testid="client-number-issues-empty">
		{i18nMsg('contacts-client-number-issues-empty', 'Aucun numéro de client à corriger.')}
	</EmptyState>
{:else}
	<Table.Root data-testid="client-number-issues-table">
		<Table.Header>
			<Table.Row>
				<Table.Head>{i18nMsg('contacts-client-number-issues-col-number', 'Numéro de client')}</Table.Head>
				<Table.Head>{i18nMsg('contacts-client-number-issues-col-reason', 'Motif')}</Table.Head>
			</Table.Row>
		</Table.Header>
		<Table.Body>
			{#each rows as row (row.contactId)}
				<Table.Row data-testid="client-number-issues-row-{row.contactId}">
					<Table.Cell>
						<a
							href={contactSearchHref(row.clientNumber)}
							class="font-medium underline"
							data-testid="client-number-issues-link-{row.contactId}"
						>
							{row.clientNumber}
						</a>
					</Table.Cell>
					<Table.Cell>{reason(row)}</Table.Cell>
				</Table.Row>
			{/each}
		</Table.Body>
	</Table.Root>
{/if}
