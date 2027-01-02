<!--
@component
Le dialogue « Prix » d'un article (Stories 70-1b-1 et 70-1b-4, #1832) : l'historique des prix datés,
l'ajout d'un prix, le remplacement du prix daté d'aujourd'hui, et le retrait pour l'administrateur.

**Il s'ouvre aussitôt** (`open`) et lit en parallèle l'article et son historique ; un jeton (avancé
à l'ouverture et à la fermeture) écarte toute réponse d'une ouverture précédente.

**Droits** (`authState`) : consultation lit seulement ; le comptable ajoute (aujourd'hui ou une date
future) et remplace le prix daté d'aujourd'hui ; l'administrateur fait de même, ajoute aussi une date
passée, et retire. Aucun rôle ne remplace un prix passé ou futur. Le serveur refuse déjà les gestes
interdits : l'écran les prévient, et traite les refus qui lui échappent. « Aujourd'hui » est la
`priceDate` lue du serveur, jamais l'horloge du navigateur.

**Un seul panneau à la fois** (`panneau`) : la confirmation d'un retrait ou le remplacement. Celui du
remplacement a sa saisie, donc son focus : au champ à l'ouverture, au bouton d'origine à la fermeture.

**Un geste ne vide que sa zone** : la saisie en cours dans l'autre (ajout ou panneau) reste.

**Aucune fusion** : sur un 409 (`OPTIMISTIC_LOCK_CONFLICT`, `PRODUCT_PRICE_NOT_TODAY`), l'action est
refusée, l'article et l'historique sont relus, la saisie est abandonnée ; jamais de succès, jamais de
fermeture. Les refus
s'écrivent **dans** le dialogue (un toast d'erreur n'est pas atteignable sous un dialogue modal).

Les libellés `products-prices-…` sont résolus ici ; le nom de l'article vient de la page.
-->
<script lang="ts">
	import { tick, untrack } from 'svelte';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Table from '$lib/components/ui/table';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { DateInput } from '$lib/components/ui/date-input';
	import { Amount } from '$lib/components/ui/amount';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { estDateStockable } from '$lib/shared/utils/date-filtre';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { amountEntryMessage } from '$lib/features/journal-entries/amount-entry-message';
	import {
		addProductPrice,
		getProduct,
		listProductPrices,
		removeProductPrice,
		replaceProductPrice
	} from './products.api';
	import { classifyPriceInput, formatPrice, normalizePriceInput } from './product-helpers';
	import { entreeEnVigueur, prochainPrix } from './product-prices';
	import type { ProductPriceEntry, ProductResponse } from './products.types';

	let {
		open = $bindable(false),
		productId,
		productName = '',
		onChanged,
		onArchived
	}: {
		open?: boolean;
		productId: number | null;
		productName?: string;
		/** Reçoit l'article rendu après un ajout, un remplacement ou un retrait réussi (la page le remplace par `id`). */
		onChanged?: (article: ProductResponse) => void;
		/** L'article s'est révélé archivé : la page recharge sa liste. */
		onArchived?: () => void;
	} = $props();

	// Garde de séquence : avancé à chaque ouverture et à chaque fermeture.
	let jeton = 0;

	type Geste = 'ajout' | 'retrait' | 'remplacement';

	let etat = $state<'repos' | 'lecture' | 'pret' | 'echec'>('repos');
	let article = $state<ProductResponse | null>(null);
	let prix = $state<ProductPriceEntry[]>([]);
	let enCours = $state(false);
	let archive = $state(false);

	let dateAjout = $state('');
	let montantAjout = $state('');
	/** Le panneau ouvert sous le tableau, et l'entrée qu'il vise. */
	let panneau = $state<{ geste: 'retrait' | 'remplacement'; id: number } | null>(null);
	let montantRemplacement = $state('');
	let erreurRemplacement = $state('');

	let erreurDate = $state('');
	/** Vrai quand le texte du champ de date n'est pas une date (`DateInput`, 98-6). */
	let dateInvalide = $state(false);
	let erreurMontant = $state('');
	let erreurSection = $state('');
	let avisConflit = $state('');

	const role = $derived(authState.currentUser?.role);
	const peutAjouter = $derived(role === 'Admin' || role === 'Comptable');
	const estAdmin = $derived(role === 'Admin');

	const priceDate = $derived(article?.priceDate ?? '');
	const enVigueur = $derived(entreeEnVigueur(prix, priceDate));
	const prochain = $derived(prochainPrix(prix, priceDate));
	const derniere = $derived(prix.length <= 1);

	const dateStockable = $derived(!dateInvalide && estDateStockable(dateAjout));
	const classeMontant = $derived(classifyPriceInput(montantAjout));
	// La date antérieure à la `priceDate` ne s'ajoute que par l'administrateur (DP18).
	const datePasseeInterdite = $derived(
		!estAdmin && dateStockable && priceDate !== '' && dateAjout < priceDate
	);

	const messageDate = $derived.by(() => {
		if (erreurDate) return erreurDate;
		// Les deux champs vides (après un ajout) : rien n'est commencé, rien n'est faux.
		if (dateAjout === '' && !dateInvalide && montantAjout === '') return '';
		if (!dateStockable)
			return i18nMsg(
				'products-prices-date-invalid',
				'Date invalide : écrivez une date complète, avec une année à quatre chiffres.'
			);
		if (datePasseeInterdite)
			return i18nMsg(
				'products-prices-past-admin-only',
				"Seul un administrateur ajoute un prix daté d’une date passée."
			);
		return '';
	});
	/** Le message sous un champ de montant : le refus du serveur, sinon celui de la lecture locale. */
	function messageDuMontant(refus: string, classe: ReturnType<typeof classifyPriceInput>): string {
		if (refus) return refus;
		switch (classe) {
			case 'ambiguous':
				return amountEntryMessage('ambiguous', 4);
			case 'negative':
				return i18nMsg('products-prices-amount-negative', 'Le prix doit être positif ou nul.');
			case 'invalid':
				return i18nMsg('products-prices-amount-invalid', 'Format de prix invalide.');
			default:
				return '';
		}
	}
	const messageMontant = $derived(messageDuMontant(erreurMontant, classeMontant));
	const ajoutPossible = $derived(
		!enCours &&
			!archive &&
			article !== null &&
			dateStockable &&
			!datePasseeInterdite &&
			classeMontant === 'ok'
	);

	const entreeDuPanneau = $derived(prix.find((p) => p.id === panneau?.id) ?? null);
	const entreeARetirer = $derived(panneau?.geste === 'retrait' ? entreeDuPanneau : null);
	const entreeARemplacer = $derived(panneau?.geste === 'remplacement' ? entreeDuPanneau : null);
	const classeRemplacement = $derived(classifyPriceInput(montantRemplacement));
	const messageRemplacement = $derived(messageDuMontant(erreurRemplacement, classeRemplacement));
	const remplacementPossible = $derived(!enCours && !archive && classeRemplacement === 'ok');

	function reinitialiser() {
		etat = 'repos';
		article = null;
		prix = [];
		enCours = false;
		archive = false;
		dateAjout = '';
		montantAjout = '';
		fermerPanneau();
		erreurDate = '';
		erreurMontant = '';
		erreurSection = '';
		avisConflit = '';
	}

	/** Ferme le panneau ouvert, quel qu'il soit, et oublie sa saisie. */
	function fermerPanneau() {
		panneau = null;
		montantRemplacement = '';
		erreurRemplacement = '';
	}

	/** Remet la zone d'ajout à la `priceDate` lue et au montant vide. */
	function remettreAjout(a: ProductResponse) {
		dateAjout = a.priceDate;
		montantAjout = '';
		erreurDate = '';
		erreurMontant = '';
	}

	/** L'article est archivé : message, et la liste du parent se recharge (elle l'affiche encore actif). */
	function signalerArchive() {
		archive = true;
		fermerPanneau();
		erreurSection = i18nMsg('products-prices-error-archived', 'Ce produit a été archivé ; ses prix ne se modifient plus.');
		onArchived?.();
	}

	async function lire(id: number, mien: number) {
		etat = 'lecture';
		try {
			const [a, p] = await Promise.all([getProduct(id), listProductPrices(id)]);
			if (mien !== jeton) return;
			article = a;
			prix = p;
			archive = !a.active;
			if (!a.active) signalerArchive();
			remettreAjout(a);
			etat = 'pret';
		} catch {
			if (mien !== jeton) return;
			etat = 'echec';
		}
	}

	// À chaque ouverture, et à chaque fermeture, le jeton avance.
	$effect(() => {
		const ouvert = open;
		const id = productId;
		untrack(() => {
			jeton++;
			reinitialiser();
			if (ouvert && id !== null) void lire(id, jeton);
		});
	});

	/** Relit l'article et l'historique après un refus ; rend vrai si tout a été remplacé. */
	async function relire(geste: Geste, mien: number): Promise<boolean> {
		if (!article) return false;
		const jourTenu = article.priceDate;
		try {
			const [a, p] = await Promise.all([getProduct(article.id), listProductPrices(article.id)]);
			if (mien !== jeton) return false;
			article = a;
			prix = p;
			archive = !a.active;
			if (geste === 'ajout') remettreAjout(a);
			// Minuit a passé : la date proposée d'office suit le jour relu, une date choisie reste.
			else if (dateAjout === jourTenu) dateAjout = a.priceDate;
			return true;
		} catch {
			return false;
		}
	}

	/** Relit seulement l'historique (refus sans changement de version). */
	async function relireHistorique(mien: number) {
		if (!article) return;
		try {
			const p = await listProductPrices(article.id);
			if (mien === jeton) prix = p;
		} catch {
			/* l'historique affiché reste celui d'avant */
		}
	}

	function focaliser(id: string) {
		document.getElementById(id)?.focus();
	}

	/** Ouvre le panneau de remplacement, champ vide, et y met le focus. */
	async function ouvrirRemplacement(id: number) {
		fermerPanneau();
		panneau = { geste: 'remplacement', id };
		await tick();
		focaliser('price-replace-amount');
	}

	/** Le panneau de remplacement fermé, le focus revient au bouton qui l'a ouvert, s'il est encore là. */
	async function rendreLeFocus(id: number) {
		await tick();
		const bouton = `price-replace-${id}`;
		if (archive) focaliser('price-close');
		else focaliser(document.getElementById(bouton) ? bouton : 'price-valid-from');
	}

	function messageDeConflit(geste: Geste): string {
		switch (geste) {
			case 'ajout':
				return i18nMsg(
					'products-prices-error-modified-add',
					"Le produit a été modifié entre-temps ; votre ajout n’a pas été enregistré. Vérifiez le tableau, puis recommencez."
				);
			case 'retrait':
				return i18nMsg(
					'products-prices-error-modified-remove',
					"Le produit a été modifié entre-temps ; votre retrait n’a pas été enregistré. Vérifiez le tableau, puis recommencez."
				);
			case 'remplacement':
				return i18nMsg(
					'products-prices-error-modified-replace',
					"Le produit a été modifié entre-temps ; le prix n’a pas été remplacé. Vérifiez le tableau, puis recommencez."
				);
		}
	}

	async function refuser(err: unknown, geste: Geste, mien: number) {
		erreurDate = '';
		erreurMontant = '';
		erreurRemplacement = '';
		erreurSection = '';
		avisConflit = '';
		if (!isApiError(err)) {
			erreurSection = i18nMsg('error-unexpected', 'Erreur inattendue.');
			await relireHistorique(mien);
			return;
		}
		switch (err.code) {
			case 'PRODUCT_PRICE_DATE_TAKEN':
			case 'PRODUCT_PRICE_PAST_FORBIDDEN':
				erreurDate = err.message;
				focaliser('price-valid-from');
				return;
			case 'VALIDATION_ERROR':
				if (geste === 'remplacement') {
					erreurRemplacement = err.message;
					focaliser('price-replace-amount');
				} else {
					erreurMontant = err.message;
					focaliser('price-amount');
				}
				return;
			// `NOT_TODAY` : minuit a passé, fenêtre ouverte. La `priceDate` tenue est périmée : l'article se
			// relit aussi, sinon le bouton resterait sur la ligne d'hier.
			case 'PRODUCT_PRICE_NOT_TODAY':
			case 'OPTIMISTIC_LOCK_CONFLICT': {
				if (geste !== 'ajout') fermerPanneau();
				const ok = await relire(geste, mien);
				if (mien !== jeton) return;
				if (ok && archive) {
					signalerArchive();
					return;
				}
				// Le refus du serveur se dit même si la relecture échoue ; un conflit, lui, renvoie au tableau relu.
				if (err.code === 'PRODUCT_PRICE_NOT_TODAY') avisConflit = err.message;
				else if (ok) avisConflit = messageDeConflit(geste);
				if (!ok) {
					erreurSection = i18nMsg(
						'products-prices-error-reread-failed',
						'Impossible de relire les prix ; réessayez.'
					);
				}
				return;
			}
			case 'ILLEGAL_STATE_TRANSITION':
				signalerArchive();
				return;
			case 'PRODUCT_PRICE_LAST_ENTRY':
			default:
				if (geste !== 'ajout') fermerPanneau();
				erreurSection = err.message;
				await relireHistorique(mien);
		}
	}

	/** Un ajout, un remplacement ou un retrait réussi : l'article rendu remplace l'article tenu, l'historique est relu. */
	async function reussir(rendu: ProductResponse, message: string, mien: number) {
		article = rendu;
		onChanged?.(rendu);
		notifySuccess(message);
		await relireHistorique(mien);
	}

	async function ajouter() {
		if (!ajoutPossible || !article) return;
		const unitPrice = normalizePriceInput(montantAjout);
		if (unitPrice === null) return;
		const mien = jeton;
		const { id, version } = article;
		enCours = true;
		avisConflit = '';
		erreurSection = '';
		erreurDate = '';
		erreurMontant = '';
		try {
			const rendu = await addProductPrice(id, { validFrom: dateAjout, unitPrice, version });
			if (mien !== jeton) return;
			remettreAjout(rendu);
			// Aujourd'hui porte souvent déjà un prix : la date suivante est à choisir.
			dateAjout = '';
			await reussir(rendu, i18nMsg('products-prices-added', 'Prix ajouté'), mien);
		} catch (err) {
			if (mien !== jeton) return;
			await refuser(err, 'ajout', mien);
		} finally {
			if (mien === jeton) enCours = false;
		}
	}

	async function retirer() {
		if (enCours || !article || !entreeARetirer) return;
		const mien = jeton;
		const { id, version } = article;
		const priceId = entreeARetirer.id;
		enCours = true;
		avisConflit = '';
		erreurSection = '';
		try {
			const rendu = await removeProductPrice(id, priceId, version);
			if (mien !== jeton) return;
			// Ôté avant la relecture : si elle échoue, le prix retiré ne reste pas affiché.
			prix = prix.filter((p) => p.id !== priceId);
			fermerPanneau();
			await reussir(rendu, i18nMsg('products-prices-removed', 'Prix retiré'), mien);
		} catch (err) {
			if (mien !== jeton) return;
			await refuser(err, 'retrait', mien);
		} finally {
			if (mien === jeton) enCours = false;
		}
	}

	async function remplacer() {
		if (!remplacementPossible || !article || !entreeARemplacer) return;
		const unitPrice = normalizePriceInput(montantRemplacement);
		if (unitPrice === null) return;
		const mien = jeton;
		const { id, version } = article;
		const priceId = entreeARemplacer.id;
		enCours = true;
		avisConflit = '';
		erreurSection = '';
		erreurRemplacement = '';
		try {
			const rendu = await replaceProductPrice(id, priceId, { unitPrice, version });
			if (mien !== jeton) return;
			// Posé avant la relecture : si elle échoue, l'ancien montant ne reste pas affiché en vigueur.
			prix = prix.map((p) => (p.id === priceId ? { ...p, unitPrice } : p));
			fermerPanneau();
			await reussir(rendu, i18nMsg('products-prices-replaced', 'Prix remplacé'), mien);
		} catch (err) {
			if (mien !== jeton) return;
			await refuser(err, 'remplacement', mien);
		} finally {
			if (mien === jeton) {
				enCours = false;
				if (panneau === null) await rendreLeFocus(priceId);
			}
		}
	}
</script>

<!-- `bind:open` : un seul état ; la garde de fermeture vit dans `Dialog.Content` (le wrapper tient sa
     propre copie d'`open` : un `onOpenChange` ne peut rien empêcher). Pendant une écriture, ni Échap,
     ni clic extérieur, ni croix : le refus arriverait dans un dialogue refermé. -->
<Dialog.Root bind:open>
	<Dialog.Content
		class="sm:max-w-2xl"
		escapeKeydownBehavior={enCours ? 'ignore' : 'close'}
		interactOutsideBehavior={enCours ? 'ignore' : 'close'}
		showCloseButton={!enCours}
		data-testid="product-prices-dialog"
	>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg('products-prices-title', 'Prix : { $name }', { name: productName })}
			</Dialog.Title>
		</Dialog.Header>

		<!-- Région annoncée dès l'ouverture : le message d'un conflit y arrive. -->
		<div role="status" data-testid="price-status" class="text-sm text-destructive">{avisConflit}</div>

		{#if etat === 'lecture'}
			<p class="text-sm text-text-muted" data-testid="price-loading">
				{i18nMsg('products-prices-loading', 'Chargement…')}
			</p>
		{:else if etat === 'echec'}
			<p class="text-sm text-destructive" role="alert" data-testid="price-load-error">
				{i18nMsg(
					'products-prices-load-error',
					'Impossible de lire les prix ; fermez la fenêtre et réessayez.'
				)}
			</p>
		{:else if etat === 'pret'}
			{#if prochain}
				<p class="text-sm" data-testid="price-next">
					{i18nMsg(
						'products-prices-next',
						'Prochain prix annoncé : { $amount } à partir du { $date }',
						{ amount: formatPrice(prochain.unitPrice), date: formatSwissDate(prochain.validFrom) }
					)}
				</p>
			{/if}

			<Table.Root>
				<Table.Header>
					<Table.Row>
						<Table.Head>{i18nMsg('products-prices-col-date', 'Valable à partir du')}</Table.Head>
						<Table.Head class="text-right">{i18nMsg('products-prices-col-price', 'Prix')}</Table.Head>
						<Table.Head><span class="sr-only">{i18nMsg('products-prices-col-state', 'État')}</span></Table.Head>
						{#if peutAjouter}
							<Table.Head>
								<span class="sr-only">{i18nMsg('products-prices-col-actions', 'Actions')}</span>
							</Table.Head>
						{/if}
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each prix as p (p.id)}
						<Table.Row data-testid="price-row" data-price-id={p.id}>
							<Table.Cell>{formatSwissDate(p.validFrom)}</Table.Cell>
							<Table.Cell class="text-right"><Amount value={formatPrice(p.unitPrice)} /></Table.Cell>
							<Table.Cell>
								{#if enVigueur?.id === p.id}
									<StatusBadge
										tone="info"
										label={i18nMsg('products-prices-in-force', 'En vigueur')}
										data-testid="price-in-force"
									/>
								{/if}
							</Table.Cell>
							{#if peutAjouter}
								<Table.Cell class="text-right">
									{#if p.validFrom === priceDate}
										<Button
											id={`price-replace-${p.id}`}
											type="button"
											variant="ghost"
											size="sm"
											disabled={enCours || archive}
											data-testid="price-replace"
											onclick={() => void ouvrirRemplacement(p.id)}
										>
											{i18nMsg('products-prices-replace', 'Remplacer')}
										</Button>
									{/if}
									{#if estAdmin}
										<Button
											type="button"
											variant="ghost"
											size="sm"
											disabled={enCours || archive || derniere}
											aria-describedby={derniere ? 'price-remove-last-help' : undefined}
											data-testid="price-remove"
											onclick={() => {
												fermerPanneau();
												panneau = { geste: 'retrait', id: p.id };
											}}
										>
											{i18nMsg('products-prices-remove', 'Retirer')}
										</Button>
									{/if}
								</Table.Cell>
							{/if}
						</Table.Row>
					{/each}
				</Table.Body>
			</Table.Root>

			{#if estAdmin && derniere}
				<p id="price-remove-last-help" class="text-xs text-text-muted">
					{i18nMsg(
						'products-prices-remove-last',
						"La dernière entrée ne se retire pas : un article garde toujours un prix."
					)}
				</p>
			{/if}

			{#if entreeARetirer}
				<div class="rounded-md border p-3 text-sm" data-testid="price-remove-panel">
					<p>
						{i18nMsg(
							'products-prices-remove-confirm',
							'Retirer le prix de { $amount } valable à partir du { $date } ?',
							{
								amount: formatPrice(entreeARetirer.unitPrice),
								date: formatSwissDate(entreeARetirer.validFrom)
							}
						)}
					</p>
					<div class="mt-2 flex justify-end gap-2">
						<Button
							type="button"
							variant="outline"
							disabled={enCours}
							data-testid="price-remove-cancel"
							onclick={fermerPanneau}
						>
							{i18nMsg('products-prices-remove-cancel', 'Annuler')}
						</Button>
						<Button
							type="button"
							variant="destructive"
							disabled={enCours}
							data-testid="price-remove-confirm"
							onclick={retirer}
						>
							{i18nMsg('products-prices-remove-confirm-submit', 'Retirer')}
						</Button>
					</div>
				</div>
			{/if}

			{#if entreeARemplacer}
				{@const visee = entreeARemplacer}
				<form
					class="rounded-md border p-3 text-sm"
					aria-labelledby="price-replace-title"
					data-testid="price-replace-panel"
					onsubmit={(e) => {
						e.preventDefault();
						void remplacer();
					}}
				>
					<p id="price-replace-title">
						{i18nMsg(
							'products-prices-replace-title',
							'Remplacer le prix de { $amount }, valable à partir du { $date }',
							{ amount: formatPrice(visee.unitPrice), date: formatSwissDate(visee.validFrom) }
						)}
					</p>
					<div class="mt-2">
						<label for="price-replace-amount" class="mb-1 block text-xs">
							{i18nMsg('products-prices-replace-amount', 'Nouveau prix')}
						</label>
						<Input
							id="price-replace-amount"
							class="max-w-48"
							type="text"
							inputmode="decimal"
							placeholder="0.00"
							bind:value={montantRemplacement}
							oninput={() => (erreurRemplacement = '')}
							aria-invalid={!!messageRemplacement}
							aria-describedby={messageRemplacement ? 'price-replace-error' : undefined}
						/>
						{#if messageRemplacement}
							<p
								id="price-replace-error"
								class="mt-1 text-xs text-destructive"
								role="alert"
								data-testid="price-replace-error"
							>
								{messageRemplacement}
							</p>
						{/if}
					</div>
					<div class="mt-2 flex justify-end gap-2">
						<Button
							type="button"
							variant="outline"
							disabled={enCours}
							data-testid="price-replace-cancel"
							onclick={() => {
								// Lu avant la fermeture : `visee` est dérivé du panneau ouvert.
								const { id } = visee;
								fermerPanneau();
								void rendreLeFocus(id);
							}}
						>
							{i18nMsg('products-prices-remove-cancel', 'Annuler')}
						</Button>
						<Button type="submit" disabled={!remplacementPossible} data-testid="price-replace-confirm">
							{i18nMsg('products-prices-replace', 'Remplacer')}
						</Button>
					</div>
				</form>
			{/if}

			{#if peutAjouter}
				<form
					class="space-y-3 border-t pt-3"
					onsubmit={(e) => {
						e.preventDefault();
						void ajouter();
					}}
				>
					<h3 class="text-sm font-semibold">
						{i18nMsg('products-prices-add-title', 'Ajouter un prix')}
					</h3>
					<div class="flex flex-wrap gap-3">
						<div>
							<label for="price-valid-from" class="mb-1 block text-xs">
								{i18nMsg('products-prices-add-date', 'Valable à partir du')}
							</label>
							<!-- `DateInput` (98-6, FO6) : saisie et affichage à la forme suisse, `value` en AAAA-MM-JJ. -->
							<DateInput
								id="price-valid-from"
								bind:value={dateAjout}
								bind:invalide={dateInvalide}
								disabled={archive}
								oninput={() => (erreurDate = '')}
								aria-invalid={!!messageDate}
								aria-describedby={messageDate ? 'price-valid-from-error' : undefined}
							/>
							{#if messageDate}
								<p
									id="price-valid-from-error"
									class="mt-1 text-xs text-destructive"
									role="alert"
									data-testid="price-date-error"
								>
									{messageDate}
								</p>
							{/if}
						</div>
						<div>
							<label for="price-amount" class="mb-1 block text-xs">
								{i18nMsg('products-prices-add-amount', 'Prix')}
							</label>
							<Input
								id="price-amount"
								type="text"
								inputmode="decimal"
								placeholder="0.00"
								bind:value={montantAjout}
								disabled={archive}
								oninput={() => (erreurMontant = '')}
								aria-invalid={!!messageMontant}
								aria-describedby={messageMontant ? 'price-amount-error' : undefined}
							/>
							{#if messageMontant}
								<p
									id="price-amount-error"
									class="mt-1 text-xs text-destructive"
									role="alert"
									data-testid="price-amount-error"
								>
									{messageMontant}
								</p>
							{/if}
						</div>
						<div class="self-end">
							<Button type="submit" disabled={!ajoutPossible} data-testid="price-add-submit">
								{i18nMsg('products-prices-add-submit', 'Ajouter')}
							</Button>
						</div>
					</div>
				</form>
			{/if}

			{#if erreurSection}
				<p class="text-sm text-destructive" role="alert" data-testid="price-error">{erreurSection}</p>
			{/if}
		{/if}

		<div class="flex justify-end pt-2">
			<Button
				id="price-close"
				type="button"
				variant="outline"
				disabled={enCours}
				data-testid="price-close"
				onclick={() => (open = false)}
			>
				{i18nMsg('products-prices-close', 'Fermer')}
			</Button>
		</div>
	</Dialog.Content>
</Dialog.Root>
