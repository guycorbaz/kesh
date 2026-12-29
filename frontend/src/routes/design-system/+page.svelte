<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { AmountInput } from '$lib/components/ui/amount-input';
	import { DateInput } from '$lib/components/ui/date-input';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { FormField } from '$lib/components/ui/form-field';
	import { Amount } from '$lib/components/ui/amount';
	import { StatusBadge, type StatusTone } from '$lib/components/ui/status-badge';
	import { PageHeader } from '$lib/components/ui/page-header';
	import { DetailHeader } from '$lib/components/ui/detail-header';
	import { Pagination } from '$lib/components/ui/pagination';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import { Notice } from '$lib/components/ui/notice';
	import { IconLink } from '$lib/components/ui/icon-link';
	import { Eye, Pencil, Plus } from '@lucide/svelte';
	import * as Select from '$lib/components/ui/select';
	import * as Table from '$lib/components/ui/table';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Tooltip from '$lib/components/ui/tooltip';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import PaymentStatusBadge from '$lib/features/invoices/PaymentStatusBadge.svelte';
	import { toast } from 'svelte-sonner';
	import { modeState, toggleMode } from '$lib/app/stores/mode.svelte';

	const mode = $derived(modeState.value);

	const sampleData = [
		{ id: 1, account: '1000', label: 'Caisse', debit: "1'250.00", credit: '0.00' },
		{ id: 2, account: '1100', label: 'Banque UBS', debit: '0.00', credit: "1'250.00" },
		{ id: 3, account: '3200', label: "Ventes de marchandises", debit: '0.00', credit: "5'430.50" },
		{ id: 4, account: '4200', label: "Achats de marchandises", debit: "5'430.50", credit: '0.00' },
	];

	/** Story 98-1 : les cinq tons de la pastille, et des montants de longueurs différentes. */
	const sampleStatuses: { tone: StatusTone; label: string; usage: string; amount: string }[] = [
		{ tone: 'neutral', label: 'Brouillon', usage: 'Pas encore fait', amount: '54.20' },
		{ tone: 'info', label: 'Validée', usage: 'En vigueur', amount: '1’081.00' },
		{ tone: 'success', label: 'Payée', usage: 'Terminé', amount: '14’860.00' },
		{ tone: 'warning', label: 'À contrôler', usage: 'Demande une attention', amount: '106’230.75' },
		{ tone: 'danger', label: 'Annulée', usage: 'Annulé ou en défaut', amount: '-640.00' },
	];

	/** Story 98-3 : les quatre états de la pagination, chacun avec son `offset` (sans effet ici). */
	const paginations = [
		{ nom: 'Page 1 sur 3', total: 120, offset: 0 },
		{ nom: 'Page du milieu', total: 120, offset: 50 },
		{ nom: 'Dernière page', total: 120, offset: 100 },
		{ nom: 'Une seule page : le nombre seul', total: 3, offset: 0 },
	];

	let dialogOpen = $state(false);
</script>

<div class="max-w-4xl mx-auto" style="padding: var(--kesh-padding);">
	<h1 class="text-2xl font-semibold text-primary mb-4">Design System Kesh</h1>
	<p class="text-text-muted mb-8">Validation visuelle des tokens, typographie et composants — Story 1.9</p>

	<!-- Mode Toggle -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Mode : {mode}</h2>
		<Button onclick={toggleMode}>
			Basculer en mode {mode === 'guided' ? 'Expert' : 'Guidé'}
		</Button>
	</section>

	<!-- Couleurs -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Palette de couleurs</h2>
		<div class="flex flex-wrap" style="gap: var(--kesh-gap);">
			<div class="w-24 h-16 rounded bg-primary flex items-center justify-center text-white text-sm">Primary</div>
			<div class="w-24 h-16 rounded bg-primary-light flex items-center justify-center text-white text-sm">P. Light</div>
			<div class="w-24 h-16 rounded bg-success flex items-center justify-center text-white text-sm">Success</div>
			<div class="w-24 h-16 rounded bg-error flex items-center justify-center text-white text-sm">Error</div>
			<div class="w-24 h-16 rounded bg-destructive flex items-center justify-center text-white text-sm">Destructive</div>
			<div class="w-24 h-16 rounded bg-warning flex items-center justify-center text-white text-sm">Warning</div>
			<div class="w-24 h-16 rounded bg-info flex items-center justify-center text-white text-sm">Info</div>
			<div class="w-24 h-16 rounded bg-surface-alt border border-border flex items-center justify-center text-sm">Surface Alt</div>
		</div>
	</section>

	<!-- Typographie -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Typographie (Inter)</h2>
		<div class="space-y-2">
			<p class="text-2xl font-semibold">H1 — Titre principal (24px/600)</p>
			<p class="text-xl font-semibold">H2 — Section (20px/600)</p>
			<p class="text-base font-semibold">H3 — Sous-section (16px/600)</p>
			<p class="text-sm">Corps — Texte courant (14px/400)</p>
			<p class="text-sm font-medium tabular-nums">Montants : 1'234.56 CHF — tabular-nums</p>
			<p class="text-xs text-text-muted">Petit texte — Tooltips, métadonnées (12px/400)</p>
		</div>
	</section>

	<!-- Pastille d'état et montant (Story 98-1) -->
	<section style="margin-block: var(--kesh-section-margin);" data-testid="ds-status-badge">
		<h2 class="text-xl font-semibold mb-2">Pastille d'état et montant</h2>
		<Table.Root>
			<Table.Header>
				<Table.Row>
					<Table.Head>Ton</Table.Head>
					<Table.Head>Pastille</Table.Head>
					<Table.Head>Sens</Table.Head>
					<Table.Head class="text-right">Montant</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each sampleStatuses as row (row.tone)}
					<Table.Row>
						<Table.Cell><code>{row.tone}</code></Table.Cell>
						<Table.Cell><StatusBadge tone={row.tone} label={row.label} /></Table.Cell>
						<Table.Cell>{row.usage}</Table.Cell>
						<Table.Cell class="text-right"><Amount value={row.amount} /></Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
		<!-- Story 98-2 : les quatre états de paiement, sur blanc et sur la teinte d'une ligne en retard. -->
		<p class="mt-4 mb-2 text-sm font-medium">État de paiement d'une facture</p>
		<div class="flex flex-wrap items-center gap-2" data-testid="ds-payment-status">
			<PaymentStatusBadge status="paid" />
			<PaymentStatusBadge status="partial" />
			<PaymentStatusBadge status="unpaid" />
			<PaymentStatusBadge status="overdue" />
			<span class="rounded bg-warning/10 px-4 py-2"><PaymentStatusBadge status="overdue" /></span>
		</div>
	</section>

	<!-- Gabarit de page (Story 98-3) : plusieurs PageHeader, donc plusieurs <h1> — l'exception de la garde d'inventaire. -->
	<section style="margin-block: var(--kesh-section-margin);" data-testid="ds-page-template">
		<h2 class="text-xl font-semibold mb-2">Titre de page, pagination et liste vide</h2>
		<p class="mb-2 text-sm font-medium">Titre avec aide et bouton principal</p>
		<PageHeader
			title="Comptes analytiques"
			description="Regroupez vos dépenses et revenus par compte analytique pour les analyser isolément."
		>
			{#snippet actions()}
				<Button><Plus class="h-4 w-4" aria-hidden="true" /> Nouveau compte analytique</Button>
			{/snippet}
		</PageHeader>
		<p class="mb-2 text-sm font-medium">Titre seul</p>
		<PageHeader title="Factures" />
		<p class="mb-2 text-sm font-medium">En-tête de fiche (Story 80-3) : retour, titre, pastille, aide, geste</p>
		<DetailHeader
			backHref="#liste"
			backLabel="Retour aux baux"
			title="Fiche de bail"
			description="Dupont — Tilleuls, Studio"
			data-testid="ds-detail-header"
		>
			{#snippet status()}<StatusBadge tone="info" label="En cours" />{/snippet}
			{#snippet actions()}<Button variant="outline">Archiver</Button>{/snippet}
		</DetailHeader>
		{#each paginations as p (p.nom)}
			<p class="mt-4 text-sm font-medium">{p.nom}</p>
			<Pagination
				total={p.total}
				offset={p.offset}
				limit={50}
				count={`${p.total} factures`}
				onoffset={() => {}}
			/>
		{/each}
		<p class="mt-6 mb-2 text-sm font-medium">Liste vide</p>
		<EmptyState>Aucune facture fournisseur enregistrée.</EmptyState>
		<p class="mt-6 mb-2 text-sm font-medium">Liste vide, rien d'enregistré : l'action de création (Story 80-3)</p>
		<EmptyState data-testid="ds-empty-action">
			Aucun bail.
			{#snippet action()}<Button><Plus class="h-4 w-4" aria-hidden="true" /> Nouveau bail</Button>{/snippet}
		</EmptyState>
	</section>

	<!-- Avis (Story 101-3, #1987) : l'avis d'erreur standard, à la place d'une liste qui n'a pas pu être chargée (TA7) -->
	<section style="margin-block: var(--kesh-section-margin);" data-testid="ds-notice">
		<h2 class="text-xl font-semibold mb-2">Avis</h2>
		<p class="mb-2 text-sm font-medium">Erreur, avec une action</p>
		<Notice tone="erreur" data-testid="ds-notice-erreur">
			Les factures n'ont pas pu être chargées.
			{#snippet action()}
				<Button variant="outline" size="sm">Réessayer</Button>
			{/snippet}
		</Notice>
		<p class="mt-4 mb-2 text-sm font-medium">Erreur, sans action</p>
		<Notice tone="erreur">Service indisponible.</Notice>
		<p class="mt-4 mb-2 text-sm font-medium">Attention (Story 87-3b)</p>
		<Notice tone="attention" data-testid="ds-notice-attention">La transition du changement de mode n'est pas passée.</Notice>
	</section>

	<!-- Textes d'état (Story 98-2) -->
	<section style="margin-block: var(--kesh-section-margin);" data-testid="ds-state-text">
		<h2 class="text-xl font-semibold mb-2">Textes d'état et liens</h2>
		<div class="space-y-1 text-sm">
			<p class="text-success">Succès — Rien à signaler</p>
			<p class="text-warning">Attention — Une facture est en retard</p>
			<p class="text-info">Info — Import en cours</p>
			<p class="text-error">Erreur — Écriture déséquilibrée</p>
			<p class="text-text-muted">Texte secondaire — Libellé, description</p>
			<p><a class="underline" href="#liens">Lien de texte</a> : bleu et souligné, où qu'il soit</p>
			<p class="rounded border border-warning bg-warning-soft p-2 text-warning">Avertissement sur son fond</p>
			<p class="rounded border border-error bg-error-soft p-2 text-error">Erreur sur son fond</p>
		</div>
	</section>

	<!-- Boutons -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Boutons</h2>
		<div class="flex flex-wrap items-center" style="gap: var(--kesh-gap);">
			<Button>Default</Button>
			<Button variant="secondary">Secondary</Button>
			<Button variant="destructive" data-testid="ds-destructive">Destructive</Button>
			<Button variant="destructive" disabled data-testid="ds-destructive-disabled">Destructive désactivé</Button>
			<Button variant="outline">Outline</Button>
			<Button variant="ghost">Ghost</Button>
			<Button disabled>Disabled</Button>
		</div>
	</section>

	<!-- Inputs -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Inputs & Select</h2>
		<div class="flex flex-wrap items-end" style="gap: var(--kesh-gap);">
			<div>
				<label class="text-sm font-medium mb-1 block">Nom d'utilisateur</label>
				<Input placeholder="alice" />
			</div>
			<div>
				<label class="text-sm font-medium mb-1 block">Montant</label>
				<!-- Story 80-3 : réécrit « 1’250.00 » à la sortie du champ. -->
				<AmountInput placeholder="1'250.00" data-testid="ds-amount-input" />
			</div>
		</div>
		<!-- Story 98-2 : les trois écritures d'un champ ont le même bord. -->
		<div class="mt-4 flex flex-wrap items-end text-sm" style="gap: var(--kesh-gap);" data-testid="ds-fields">
			<label>Composant <Input value="ui/input" /></label>
			<label class="flex flex-col">Champ nu <input class="rounded border px-2 py-1" value="border" /></label>
			<label class="flex flex-col"
				>Liste <NativeSelect class="w-48"><option>NativeSelect</option></NativeSelect></label
			>
			<label>En erreur <Input value="12,3,4" aria-invalid="true" /></label>
			<label>Désactivé <Input value="30 jours net" disabled /></label>
		</div>
	</section>

	<!-- Story 98-5 (#1977) : le champ de formulaire — libellé, aide, contrôle, erreur sous le champ. -->
	<section style="margin-block: var(--kesh-section-margin);" data-testid="ds-form-field">
		<h2 class="text-xl font-semibold mb-2">Champ de formulaire</h2>
		<p class="mb-3 text-sm text-text-muted">
			<code>FormField</code> relie le libellé, l'aide et l'erreur au champ ; <code>NativeSelect</code> est la liste
			de tout formulaire. L'erreur se place sous le champ, avec une icône, et le curseur va sur le premier champ à
			corriger.
		</p>
		<form
			class="grid max-w-3xl grid-cols-2 gap-x-3 gap-y-4 rounded border border-border p-4"
			onsubmit={(e) => e.preventDefault()}
		>
			<FormField label="Code" required help="32 caractères au plus.">
				{#snippet children(control)}
					<Input value="" {...control} />
				{/snippet}
			</FormField>
			<FormField label="Nom" required help="150 caractères au plus." error="Le nom du compte analytique est requis.">
				{#snippet children(control)}
					<Input value="" {...control} />
				{/snippet}
			</FormField>
			<FormField label="Description" optional>
				{#snippet children(control)}
					<Input value="Champ facultatif, sans erreur" {...control} />
				{/snippet}
			</FormField>
			<FormField label="Compte analytique parent" optional>
				{#snippet children(control)}
					<NativeSelect {...control}>
						<option>— Aucun (compte analytique racine)</option>
						<option>IMM — Immeuble des Tilleuls</option>
					</NativeSelect>
				{/snippet}
			</FormField>
			<FormField label="Fin" optional error="La date de début est postérieure à la date de fin.">
				{#snippet children(control)}
					<DateInput value="2026-01-01" {...control} />
				{/snippet}
			</FormField>
		</form>
		<p class="mt-3 max-w-3xl text-sm text-text-muted" data-testid="ds-date-input-note">
			<code>DateInput</code> : la date se saisit et s'affiche <code>04.12.2026</code>, quelle que soit la langue du
			navigateur. On peut taper <code>4.12.2026</code>, <code>4/12/2026</code> ou <code>4-12-2026</code> ; l'année
			s'écrit sur quatre chiffres. Kesh lit la date à la sortie du champ ou à Entrée et la réécrit en entier ; pas de
			calendrier.
		</p>
		<pre class="mt-3 max-w-3xl overflow-x-auto rounded bg-surface-alt p-3 text-xs"><code
				>{`<FormField label="Code" required help="32 caractères au plus." error={erreur}>
  {#snippet children(control)}
    <Input bind:value={code} {...control} />
  {/snippet}
</FormField>`}</code
			></pre>
	</section>

	<!-- Table -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Table comptable</h2>
		<Table.Root>
			<Table.Header>
				<Table.Row>
					<Table.Head>Compte</Table.Head>
					<Table.Head>Libellé</Table.Head>
					<Table.Head class="text-right">Débit</Table.Head>
					<Table.Head class="text-right">Crédit</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each sampleData as row}
					<Table.Row>
						<Table.Cell class="font-medium">{row.account}</Table.Cell>
						<Table.Cell>{row.label}</Table.Cell>
						<Table.Cell class="text-right tabular-nums">{row.debit}</Table.Cell>
						<Table.Cell class="text-right tabular-nums">{row.credit}</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
	</section>

	<!-- Tableau d'une liste (Story 98-4) : les trois états d'un en-tête triable, les actions de ligne. -->
	<section style="margin-block: var(--kesh-section-margin);" data-testid="ds-list-table">
		<h2 class="text-xl font-semibold mb-2">Tableau d'une liste</h2>
		<p class="mb-2 text-sm text-text-muted">
			Tri croissant, décroissant ou absent ; à droite pour un montant. Une icône à bulle d'aide pour voir et
			modifier, un bouton texte pour un geste rare, irréversible ou réservé à un rôle.
		</p>
		<Table.Root>
			<Table.Header>
				<Table.Row>
					<Table.SortHead direction="asc" onsort={() => {}}>Date</Table.SortHead>
					<Table.SortHead direction={null} onsort={() => {}}>Contact</Table.SortHead>
					<Table.Head>N°</Table.Head>
					<Table.SortHead align="right" direction="desc" onsort={() => {}}>Total TTC</Table.SortHead>
					<Table.SortHead align="right" direction={null} onsort={() => {}}>Reste dû</Table.SortHead>
					<Table.Head class="text-right">Actions</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				<Table.Row>
					<Table.Cell>04.12.2026</Table.Cell>
					<Table.Cell class="whitespace-normal">Menuiserie Perrin &amp; Fils</Table.Cell>
					<Table.Cell class="tabular-nums">F-2026-0042</Table.Cell>
					<Table.Cell class="text-right"><Amount value="1’081.00" /></Table.Cell>
					<Table.Cell class="text-right"><Amount value="540.50" /></Table.Cell>
					<Table.Cell>
						<div class="flex items-center justify-end gap-1">
							<IconLink href="#voir" label="Voir la facture F-2026-0042">
								<Eye class="h-4 w-4" aria-hidden="true" />
							</IconLink>
							<IconLink href="#modifier" label="Modifier la facture F-2026-0042">
								<Pencil class="h-4 w-4" aria-hidden="true" />
							</IconLink>
							<Button variant="ghost" size="sm">Supprimer</Button>
						</div>
					</Table.Cell>
				</Table.Row>
			</Table.Body>
		</Table.Root>
	</section>

	<!-- Dialog -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Dialog, Tooltip, Dropdown</h2>
		<div class="flex flex-wrap items-center" style="gap: var(--kesh-gap);">
			<Dialog.Root bind:open={dialogOpen}>
				<Dialog.Trigger>
					{#snippet child({ props })}
						<Button {...props}>Ouvrir Dialog</Button>
					{/snippet}
				</Dialog.Trigger>
				<Dialog.Content>
					<Dialog.Header>
						<Dialog.Title>Confirmation</Dialog.Title>
						<Dialog.Description>Voulez-vous valider cette écriture comptable ?</Dialog.Description>
					</Dialog.Header>
					<Dialog.Footer>
						<Button variant="outline" onclick={() => (dialogOpen = false)}>Annuler</Button>
						<Button onclick={() => (dialogOpen = false)}>Confirmer</Button>
					</Dialog.Footer>
				</Dialog.Content>
			</Dialog.Root>

			<Tooltip.Root>
				<Tooltip.Trigger>
					{#snippet child({ props })}
						<Button variant="outline" {...props}>Tooltip</Button>
					{/snippet}
				</Tooltip.Trigger>
				<Tooltip.Content>
					<p>Info-bulle avec style Kesh</p>
				</Tooltip.Content>
			</Tooltip.Root>

			<DropdownMenu.Root>
				<DropdownMenu.Trigger>
					{#snippet child({ props })}
						<Button variant="outline" {...props}>Menu ▾</Button>
					{/snippet}
				</DropdownMenu.Trigger>
				<DropdownMenu.Content>
					<DropdownMenu.Item>Modifier</DropdownMenu.Item>
					<DropdownMenu.Item>Dupliquer</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item class="text-error">Supprimer</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
	</section>

	<!-- Toast (Sonner) -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Toast (Sonner)</h2>
		<div class="flex flex-wrap items-center" style="gap: var(--kesh-gap);">
			<Button onclick={() => toast.success('Écriture enregistrée')}>Toast succès</Button>
			<Button variant="destructive" onclick={() => toast.error('Écriture déséquilibrée')}>Toast erreur</Button>
			<Button variant="outline" onclick={() => toast.info('Import en cours...')}>Toast info</Button>
		</div>
	</section>

	<!-- Espacements -->
	<section style="margin-block: var(--kesh-section-margin);">
		<h2 class="text-xl font-semibold mb-2">Espacements ({mode})</h2>
		<div class="space-y-2 text-sm">
			<p>Gap : <code>var(--kesh-gap)</code> = {mode === 'guided' ? '16px' : '8px'}</p>
			<p>Padding : <code>var(--kesh-padding)</code> = {mode === 'guided' ? '24px' : '16px'}</p>
			<p>Section margin : <code>var(--kesh-section-margin)</code> = {mode === 'guided' ? '32px' : '16px'}</p>
			<p>Table row height : <code>var(--kesh-table-row-height)</code> = {mode === 'guided' ? '48px' : '36px'}</p>
			<p>Target min height : <code>var(--kesh-target-min-height)</code> = {mode === 'guided' ? '44px' : '32px'}</p>
		</div>
	</section>
</div>
