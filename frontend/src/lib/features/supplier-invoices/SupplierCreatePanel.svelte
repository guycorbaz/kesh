<!--
  Story 30-2b (#685, AC15, C-30-2-8) — créer le fournisseur sans quitter la saisie.

  Un panneau de la page, au minimum : type (Entreprise par défaut), nom (pré-rempli du
  créancier du QR), adresse structurée (pré-remplie pour un QR de type `S` seulement —
  les lignes combinées d'un type `K` ne se découpent pas sans deviner), fournisseur posé.
  Le signal « contacts au nom proche » du socle 22-2a s'affiche AVANT l'enregistrement :
  **signaler, jamais bloquer** (deux fournisseurs peuvent légitimement porter des noms
  proches).

  ⚠️ Ce n'est pas un `<form>` : il vit à l'intérieur du formulaire de la facture, et un
  formulaire imbriqué est invalide en HTML. Ses boutons sont `type="button"`, et la
  touche Entrée dans un de ses champs crée le fournisseur au lieu de soumettre la
  facture (`onPanelKeydown`, C-30-2-41).

  *Créer* appelle `createContact` ; le parent ajoute le contact à sa liste et le
  SÉLECTIONNE — c'est le geste humain qui le désigne. Une erreur (un pays inconnu, par
  exemple) s'affiche ici sans rien perdre ; *Annuler* ne crée rien.

  Story 118-3 (#1358) — quand la réponse de la création se perd, le fournisseur est
  peut-être enregistré. Le panneau reste ouvert, saisie intacte, et un avis le dit ; il
  montre le fournisseur du même nom s'il le retrouve parmi les derniers créés, et
  *Retenir* le désigne (`onRetained`) sans rien créer. *Créer* reste actif : signaler,
  jamais bloquer. Pendant l'envoi, *Annuler* et *Retenir*, les deux sorties du panneau,
  sont inactifs : une réponse perdue y est donc toujours annoncée.
-->
<script lang="ts">
	import { onDestroy } from 'svelte';
	import { createContact, listContacts } from '$lib/features/contacts/contacts.api';
	import {
		emptyAddress,
		type ContactResponse,
		type ContactType,
		type CreateContactRequest,
		type StructuredAddress,
	} from '$lib/features/contacts/contacts.types';
	import { annoncerCreationInconnue, CreationInconnue } from '$lib/features/contacts/creation-inconnue.svelte';
	import { contactNameTooLong } from '$lib/features/contacts/contact-helpers';
	import { describeProches, probeTerm, rank } from '$lib/features/contacts/duplicate-probe';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDateTime } from '$lib/shared/utils/swiss-date';
	import { isSettlementOutcomeUnknown } from '$lib/shared/utils/unknown-outcome';

	interface Props {
		/** Nom pré-rempli (créancier du QR), ou `''`. */
		initialName: string;
		/** Adresse pré-remplie (QR de type `S`), ou `null`. */
		initialAddress: StructuredAddress | null;
		/** Le contact vient d'être créé : le parent l'ajoute et le sélectionne. */
		onCreated: (contact: ContactResponse) => void;
		/**
		 * Le geste *Retenir* : ce fournisseur existait déjà ou vient d'une création sans réponse.
		 * Le parent le sélectionne et ferme le panneau, sans annoncer de création.
		 */
		onRetained: (contact: ContactResponse) => void;
		onCancel: () => void;
	}

	let { initialName, initialAddress, onCreated, onRetained, onCancel }: Props = $props();

	// Valeurs de départ lues une fois à l'ouverture : le panneau est recréé à chaque
	// ouverture, et une saisie en cours ne doit pas être écrasée par le parent.
	let contactType = $state<ContactType>('Entreprise');
	// svelte-ignore state_referenced_locally
	let name = $state(initialName);
	let firstName = $state('');
	let lastName = $state('');
	// svelte-ignore state_referenced_locally
	let address = $state<StructuredAddress>({ ...(initialAddress ?? emptyAddress()) });
	let saving = $state(false);
	let error = $state('');
	/** L'avis d'une création dont la réponse s'est perdue (118-3). */
	const creation = new CreationInconnue({ isSupplier: true });

	let proches = $state<ContactResponse[]>([]);
	const descriptions = $derived(describeProches(proches));
	let probeSeq = 0;
	let probeTimer: ReturnType<typeof setTimeout> | null = null;

	/** Sonde « nom proche » (patron de la page des contacts) — muette en cas d'échec. */
	async function runProbe() {
		const { normalized, armed } = probeTerm(contactType, name, firstName, lastName);
		if (!armed) {
			probeSeq++;
			proches = [];
			return;
		}
		const seq = ++probeSeq;
		try {
			const res = await listContacts({ search: normalized, limit: 20, includeArchived: false });
			if (seq !== probeSeq) return;
			proches = rank(res.items, normalized).slice(0, 5);
		} catch (e) {
			// Une sonde n'est pas une action de l'utilisateur : pas de rapport d'échec,
			// mais une trace — « la sonde a planté » et « aucun doublon » doivent rester
			// distinguables pour qui débogue.
			console.error('[sonde nom fournisseur] échec', e);
			if (seq === probeSeq) proches = [];
		}
	}

	function scheduleProbe() {
		if (probeTimer) clearTimeout(probeTimer);
		probeTimer = setTimeout(() => void runProbe(), 300);
	}

	// Sonde initiale : le nom pré-rempli du créancier peut déjà désigner un contact.
	scheduleProbe();
	/** Le panneau n'est plus là (page quittée) : une issue inconnue s'annonce hors de lui. */
	let quitte = false;
	onDestroy(() => {
		if (probeTimer) clearTimeout(probeTimer);
		quitte = true;
		creation.effacer();
	});

	function nameMissing(): boolean {
		return contactType === 'Personne'
			? !firstName.trim() || !lastName.trim()
			: !name.trim();
	}

	/** #2297 : le nom complet dépasse 70 caractères (même règle que la page des contacts). */
	const nameTooLong = $derived(contactNameTooLong(contactType, { name, firstName, lastName }));
	const nameTooLongMsg = $derived.by(() => {
		if (!nameTooLong) return '';
		return nameTooLong.type === 'Personne'
			? i18nMsg(
					'contact-error-person-name-too-long',
					'Le prénom et le nom comptent ensemble { $count } caractères, espace compris ; 70 au plus, la limite de la QR-facture et de la banque.',
					{ count: nameTooLong.count },
				)
			: i18nMsg(
					'contact-error-name-too-long',
					'Le nom compte { $count } caractères ; 70 au plus, la limite de la QR-facture et de la banque.',
					{ count: nameTooLong.count },
				);
	});

	/**
	 * Entrée dans un champ du panneau crée le FOURNISSEUR, jamais la facture
	 * (revue P1 de la 30-2b, B1 = E1 = A1 ; C-30-2-41).
	 *
	 * Le panneau vit dans le `<form>` de la facture : sans ce garde, Entrée dans un
	 * `<input>` déclenche la soumission implicite de ce formulaire — la facture
	 * s'enregistrait sur le fournisseur déjà sélectionné pendant que l'on en tapait un
	 * autre, faux rattachement muet. `preventDefault()` sur le `keydown` annule cette
	 * soumission implicite ; seules les cibles `<input>` sont visées (Entrée sur un
	 * bouton garde son clic, un `<select>` ne soumet pas), et une composition IME en
	 * cours n'est pas une validation.
	 */
	function onPanelKeydown(e: KeyboardEvent) {
		if (e.key !== 'Enter' || e.isComposing) return;
		if (!(e.target instanceof HTMLInputElement)) return;
		e.preventDefault();
		if (!saving) void create();
	}

	/** La réponse de cette création s'est perdue. */
	function issueInconnue(envoye: CreateContactRequest) {
		if (quitte) annoncerCreationInconnue(envoye);
		else creation.signaler(envoye);
	}

	async function create() {
		// 118-3 (D9) : le bouton grisé n'arrête pas deux envois dans le même instant.
		if (saving) return;
		// #2297 : Entrée arrive ici sans passer par le bouton, que le message grise déjà.
		if (nameTooLong) return;
		error = '';
		if (nameMissing()) {
			error = i18nMsg('supplier-invoices-new-supplier-err-name', 'Le nom est requis.');
			return;
		}
		saving = true;
		// Figé avant l'envoi : la saisie peut changer avant le retour.
		const payload: CreateContactRequest = {
			contactType,
			name: contactType === 'Personne' ? `${firstName.trim()} ${lastName.trim()}` : name.trim(),
			firstName: contactType === 'Personne' ? firstName.trim() : null,
			lastName: contactType === 'Personne' ? lastName.trim() : null,
			isClient: false,
			isSupplier: true,
			addressStructured: { ...address },
			// Story 85-4b (AC-11) : la création rapide ne saisit pas de numéro TVA.
			vatNumber: null,
		};
		try {
			const created: ContactResponse | undefined = await createContact(payload);
			// 118-3 (D1) : un corps coupé rend `undefined`, sans contact à sélectionner.
			if (!created) {
				issueInconnue(payload);
				return;
			}
			creation.effacer();
			onCreated(created);
		} catch (err) {
			if (isSettlementOutcomeUnknown(err)) {
				issueInconnue(payload);
				return;
			}
			error =
				(isApiError(err) && err.message) ||
				i18nMsg('supplier-invoices-err-generic', 'Erreur inattendue.');
		} finally {
			saving = false;
		}
	}
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions — le `keydown` n'ajoute
     aucune interaction au groupe : il intercepte la touche Entrée remontée de ses champs
     (`onPanelKeydown`), qui restent les seuls éléments interactifs. -->
<div
	class="space-y-3 rounded border border-primary/40 bg-muted/30 p-4"
	data-testid="supplier-new-panel"
	role="group"
	aria-label={i18nMsg('supplier-invoices-new-supplier', 'Nouveau fournisseur')}
	onkeydown={onPanelKeydown}
>
	<div class="text-sm font-medium">{i18nMsg('supplier-invoices-new-supplier', 'Nouveau fournisseur')}</div>
	<div class="grid grid-cols-2 gap-3">
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-new-supplier-type', 'Type')}
			<select
				class="mt-1 w-full rounded border px-2 py-1"
				bind:value={contactType}
				onchange={scheduleProbe}
				data-testid="supplier-new-type"
			>
				<option value="Entreprise">{i18nMsg('supplier-invoices-new-supplier-type-company', 'Entreprise')}</option>
				<option value="Personne">{i18nMsg('supplier-invoices-new-supplier-type-person', 'Personne')}</option>
			</select>
		</label>
		{#if contactType === 'Personne'}
			<label class="block text-sm">
				{i18nMsg('supplier-invoices-new-supplier-first-name', 'Prénom')}
				<input class="mt-1 w-full rounded border px-2 py-1 aria-invalid:border-destructive" bind:value={firstName} oninput={scheduleProbe} aria-invalid={!!nameTooLong} aria-describedby={nameTooLong ? 'supplier-new-name-error' : undefined} />
			</label>
			<label class="block text-sm">
				{i18nMsg('supplier-invoices-new-supplier-last-name', 'Nom de famille')}
				<input class="mt-1 w-full rounded border px-2 py-1 aria-invalid:border-destructive" bind:value={lastName} oninput={scheduleProbe} aria-invalid={!!nameTooLong} aria-describedby={nameTooLong ? 'supplier-new-name-error' : undefined} />
			</label>
		{:else}
			<label class="block text-sm">
				{i18nMsg('supplier-invoices-new-supplier-name', 'Nom')}
				<input
					class="mt-1 w-full rounded border px-2 py-1 aria-invalid:border-destructive"
					data-testid="supplier-new-name"
					bind:value={name}
					oninput={scheduleProbe}
					aria-invalid={!!nameTooLong}
					aria-describedby={nameTooLong ? 'supplier-new-name-error' : undefined}
				/>
			</label>
		{/if}
		{#if nameTooLong}
			<p
				id="supplier-new-name-error"
				class="text-xs text-destructive {contactType === 'Personne' ? 'col-span-2' : 'col-start-2'}"
				data-testid="supplier-new-name-too-long"
			>
				{nameTooLongMsg}
			</p>
		{/if}
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-new-supplier-street', 'Rue')}
			<input class="mt-1 w-full rounded border px-2 py-1" data-testid="supplier-new-street" bind:value={address.street} />
		</label>
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-new-supplier-building', 'N°')}
			<input class="mt-1 w-full rounded border px-2 py-1" bind:value={address.building} />
		</label>
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-new-supplier-postal-code', 'NPA')}
			<input class="mt-1 w-full rounded border px-2 py-1" data-testid="supplier-new-postal-code" bind:value={address.postalCode} />
		</label>
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-new-supplier-city', 'Localité')}
			<input class="mt-1 w-full rounded border px-2 py-1" data-testid="supplier-new-city" bind:value={address.city} />
		</label>
		<label class="block text-sm">
			{i18nMsg('supplier-invoices-new-supplier-country', 'Pays')}
			<!-- Story 48-15 (#1332) : pas de `maxlength` — « Suisse » collé devenait « Su ». Le
			     serveur refuse ce qui n'est pas un code ISO et le dit (`supplier-new-error`). -->
			<input class="mt-1 w-full rounded border px-2 py-1" data-testid="supplier-new-country" bind:value={address.country} />
		</label>
	</div>

	{#if proches.length > 0}
		<div class="rounded border border-warning bg-warning-soft p-2 text-sm" data-testid="supplier-new-proches">
			<p>
				{i18nMsg(
					'supplier-invoices-new-supplier-proches',
					'Des contacts au nom proche existent déjà — vérifiez avant de créer :',
				)}
			</p>
			<ul class="ml-4 list-disc">
				{#each proches as p, i (p.id)}
					<li>{p.name}{descriptions[i]}</li>
				{/each}
			</ul>
		</div>
	{/if}

	{#if error}
		<p class="text-sm text-destructive" role="alert" data-testid="supplier-new-error">{error}</p>
	{/if}

	{#if creation.visible}
		<!-- 118-3 (#1358) : avertit, sans empêcher de créer de nouveau. -->
		<Notice tone="erreur" data-testid="contact-create-unknown">
			{creation.trouve
				? i18nMsg(
					'common-contact-create-unknown-found',
					'Kesh n’a pas confirmé la création. Un contact « { $name } » est enregistré (créé le { $date }) : vérifiez s’il s’agit du vôtre avant d’en créer un autre.',
					{ name: creation.trouve.name, date: formatSwissDateTime(creation.trouve.createdAt) }
				)
				: i18nMsg(
					'common-contact-create-unknown',
					'Kesh n’a pas confirmé la création : ce contact a peut-être été créé. Attendez une minute, puis cliquez sur « Relire » avant de le créer de nouveau.'
				)}
			{#snippet action()}
				<div class="flex flex-col gap-2">
					{#if creation.trouve}
						{@const trouve = creation.trouve}
						<Button
							variant="outline"
							size="sm"
							disabled={saving}
							data-testid="contact-create-unknown-retain"
							onclick={() => onRetained(trouve)}
						>
							{i18nMsg('supplier-invoices-proposed-retain', 'Retenir')}
						</Button>
					{/if}
					<Button
						variant="outline"
						size="sm"
						disabled={creation.lecture}
						data-testid="contact-create-unknown-reread"
						onclick={() => void creation.relire()}
					>
						{i18nMsg('invoice-settle-unknown-reread', 'Relire')}
					</Button>
				</div>
			{/snippet}
		</Notice>
	{/if}

	<div class="flex gap-2">
		<button
			type="button"
			class="rounded bg-primary px-3 py-1 text-sm text-primary-foreground disabled:opacity-60"
			data-testid="supplier-new-create"
			disabled={saving || !!nameTooLong}
			onclick={create}
		>
			{saving ? '…' : i18nMsg('supplier-invoices-new-supplier-create', 'Créer le fournisseur')}
		</button>
		<!-- 118-3 (D12) : inactif pendant l'envoi, dont l'issue s'annonce ici. -->
		<button
			type="button"
			class="rounded border px-3 py-1 text-sm disabled:opacity-60"
			data-testid="supplier-new-cancel"
			disabled={saving}
			onclick={onCancel}
		>
			{i18nMsg('common-cancel', 'Annuler')}
		</button>
	</div>
</div>
