<!--
  Story tva1-1b (#394, AC-1) — dialogue de création et de modification d'un code TVA.

  Contrat : `open` (lié), `code` (`null` : création), `codes` (liste complète, inactifs
  compris : candidats d'équivalence et marques « inactif »), `categories` (catégories
  proposées, sans `exempt`), `onSaved()`, `onStale(message)` (conflit de version ou code
  supprimé entre-temps : le parent recharge).

  - Règles proposées par `vat-codes.rules.ts` (miroir du serveur) ; le serveur reste
    l'autorité, son message s'affiche à chaque refus que la validation n'a pas devancé.
  - Libellé d'un code du jeu : prérempli par le texte résolu de sa clé ; **inchangé, la clé
    d'origine est renvoyée** — jamais le texte traduit, qui ferait perdre la traduction.
  - Équivalences déjà portées renvoyées telles quelles, cible inactive comprise (marquée) ;
    cocher une méthode retire son équivalence (le serveur la refuserait).
  - Code employé (`inUse`) : genre, chiffre, catégorie et méthodes en lecture seule.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
	import type { NumberInputValue } from '$lib/shared/utils/number-input';
	import { createVatCode, updateVatCode } from './vat-codes.api';
	import { autoliquidationAdmise, categoryRule, hasDeductible, proposedFormBoxes } from './vat-codes.rules';
	import {
		CODE_MAX_LEN,
		LABEL_MAX_LEN,
		deductiblePayload,
		validateVatCodeForm,
		type VatCodeFormError,
	} from './vat-codes.validate';
	import { absentFormBoxLabel, codeLabel, formBoxLabel, kindLabel } from './vat-codes-labels';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import VatCodeSelect from './VatCodeSelect.svelte';
	import { ActivitesDeLaSociete } from '$lib/features/vat-activities/vat-activities-store.svelte';
	import {
		VAT_CODE_KINDS,
		VAT_METHODS,
		type VatCodeEquivalence,
		type VatCodeKind,
		type VatCodePayload,
		type VatCodeResponse,
		type VatMethod,
	} from './vat-codes.types';

	type Props = {
		open: boolean;
		code: VatCodeResponse | null;
		codes: VatCodeResponse[];
		categories: string[];
		onSaved: () => void;
		onStale: (message: string) => void;
	};

	let {
		open = $bindable(false),
		code,
		codes,
		categories,
		onSaved,
		onStale,
	}: Props = $props();

	let fCode = $state('');
	let fLabel = $state('');
	let fKind = $state<VatCodeKind | ''>('sale');
	let fFormBox = $state<number | null>(null);
	let fCategory = $state('');
	let fMethods = $state<VatMethod[]>([]);
	let fDeductible = $state<NumberInputValue>('100');
	let fActive = $state(true);
	/** Story 85-6b2 (AC-3) — l'attribut d'autoliquidation (`reverseCharge`), toujours envoyé. */
	let fReverseCharge = $state(false);
	/** Story 86-2 (AC-10, C-2-10) — l'activité du code (`activityId`), toujours envoyée. */
	let fActivity = $state<number | null>(null);
	let fEq = $state<Record<VatMethod, number | null>>({
		effective: null,
		net_tax_rate: null,
		flat_rate: null,
	});
	/** Le texte résolu du libellé à l'ouverture : inchangé, la clé d'origine repart. */
	let labelInitial = '';
	let formError = $state<string | null>(null);
	let submitting = $state(false);

	const frozen = $derived(code?.inUse === true);
	const catRule = $derived(fKind === '' ? null : categoryRule(fKind, fFormBox));
	const showCategory = $derived(catRule === 'required' || (frozen && fCategory !== ''));
	/** Chiffres proposés ; la valeur courante du code reçu, même non proposée, pour son genre. */
	const formBoxes = $derived(
		fKind === ''
			? []
			: proposedFormBoxes(fKind, code && code.kind === fKind ? code.formBox : undefined),
	);
	/**
	 * Story 85-6b2 (AC-3) — la case d'autoliquidation n'est active que pour une vente sans
	 * catégorie aux chiffres 220 et 221 (miroir de `valider_code`, gardé par G31). Un code employé
	 * garde la case modifiable : ses genre, chiffre et catégorie, figés, l'admettent déjà.
	 */
	const reverseChargeAdmise = $derived(autoliquidationAdmise(fKind, fFormBox));
	const categoryOptions = $derived(
		fCategory !== '' && !categories.includes(fCategory) ? [...categories, fCategory] : categories,
	);

	function init() {
		formError = null;
		submitting = false;
		if (code) {
			fCode = code.code;
			labelInitial = codeLabel(code);
			fLabel = labelInitial;
			fKind = code.kind;
			fFormBox = code.formBox;
			fCategory = code.rateCategory ?? '';
			fMethods = [...code.methods];
			fDeductible = code.deductiblePct;
			fActive = code.active;
			fReverseCharge = code.reverseCharge ?? false;
			fActivity = code.activityId ?? null;
			fEq = { effective: null, net_tax_rate: null, flat_rate: null };
			for (const e of code.equivalences) fEq[e.method] = e.equivalentCodeId;
		} else {
			fCode = '';
			labelInitial = '';
			fLabel = '';
			fKind = 'sale';
			fFormBox = null;
			fCategory = categories[0] ?? '';
			fMethods = ['effective'];
			fDeductible = '100';
			fActive = true;
			fReverseCharge = false;
			fActivity = null;
			fEq = { effective: null, net_tax_rate: null, flat_rate: null };
		}
		// Story 86-2 (C-2-4) : la liste du champ *Activité*, lue à l'ouverture seulement ; un échec
		// laisse le champ sans autre choix qu'« Aucune ».
		if (open) void ActivitesDeLaSociete.charger().catch(() => {});
	}

	/**
	 * Story 86-2 (AC-10, C-2-10) — le champ *Activité* est offert pour une vente d'un code `CH` (une
	 * activité ne se pose que sur un code suisse, 86-1b `ActivityNotSwiss`) ; ses choix : les
	 * activités actives, plus l'activité reçue si elle est désactivée (marquée).
	 */
	/** La juridiction du code édité ; `CH` pour un code neuf (C-1d-9). */
	const juridiction = $derived(code?.jurisdiction ?? 'CH');
	const activiteOfferte = $derived(fKind === 'sale' && juridiction === 'CH');
	const activitesProposees = $derived(
		ActivitesDeLaSociete.toutes().filter((a) => a.active || a.id === (code?.activityId ?? null)),
	);

	/**
	 * Une activité choisie fait du code une vente sans chiffre (part déductible 100), à catégorie
	 * exigée, valide pour la TDFN et le taux forfaitaire seulement : la méthode effective se décoche.
	 */
	function onActivityChange(e: Event) {
		const v = (e.currentTarget as HTMLSelectElement).value;
		fActivity = v === '' ? null : Number(v);
		if (fActivity === null) return;
		fKind = 'sale';
		fFormBox = null;
		fDeductible = '100';
		fMethods = fMethods.filter((m) => m !== 'effective');
		categorieParDefaut();
		decocherSiInadmissible();
	}

	/** Story 85-6b2 (AC-3) — décoche d'office l'attribut que le genre ou le chiffre rendent inadmissible. */
	function decocherSiInadmissible() {
		if (!autoliquidationAdmise(fKind, fFormBox)) fReverseCharge = false;
	}

	init();
	let ouvert = open;
	$effect(() => {
		if (open && !ouvert) untrack(init);
		ouvert = open;
	});

	/** Une catégorie par défaut quand la règle en exige une et qu'aucune n'est choisie. */
	function categorieParDefaut() {
		if (fKind !== '' && categoryRule(fKind, fFormBox) === 'required' && fCategory === '') {
			fCategory = categories[0] ?? '';
		}
	}

	function onKindChange(e: Event) {
		fKind = (e.currentTarget as HTMLSelectElement).value as VatCodeKind;
		// Story 86-2 : une activité ne se pose que sur une vente.
		if (fKind !== 'sale') fActivity = null;
		fFormBox = proposedFormBoxes(fKind)[0] ?? null;
		categorieParDefaut();
		decocherSiInadmissible();
	}

	function onFormBoxChange(e: Event) {
		const v = (e.currentTarget as HTMLSelectElement).value;
		fFormBox = v === '' ? null : Number(v);
		categorieParDefaut();
		decocherSiInadmissible();
	}

	function toggleMethod(m: VatMethod) {
		if (fMethods.includes(m)) {
			fMethods = fMethods.filter((x) => x !== m);
		} else {
			fMethods = VAT_METHODS.filter((x) => x === m || fMethods.includes(x));
			// Le code devient valide pour la méthode : son équivalence n'a plus lieu d'être.
			fEq[m] = null;
		}
	}

	/**
	 * Story 81-1d (AC-4) — la cible **relue** d'une équivalence (`stored` du sélecteur) : gardée
	 * et marquée si elle n'est plus offerte (désactivée depuis), même après un autre choix.
	 */
	function cibleRelue(m: VatMethod): number | null {
		return code?.equivalences.find((e) => e.method === m)?.equivalentCodeId ?? null;
	}

	function errorMessage(err: VatCodeFormError): string {
		switch (err) {
			case 'code-required':
				return i18nMsg('vat-codes-err-code-required', 'Saisissez le code.');
			case 'code-too-long':
				return i18nMsg('vat-codes-err-code-too-long', 'Le code ne peut dépasser 16 caractères.');
			case 'label-required':
				return i18nMsg('vat-codes-err-label-required', 'Saisissez le libellé.');
			case 'label-too-long':
				return i18nMsg(
					'vat-codes-err-label-too-long',
					'Le libellé ne peut dépasser 128 caractères.',
				);
			case 'kind-required':
				return i18nMsg('vat-codes-err-kind-required', 'Choisissez le genre.');
			case 'form-box-required':
				return i18nMsg(
					'vat-codes-err-form-box-required',
					'Ce genre exige un chiffre du formulaire.',
				);
			case 'form-box-not-allowed':
				return i18nMsg(
					'vat-codes-err-form-box-not-allowed',
					"Ce chiffre du formulaire n'est pas admis pour ce genre.",
				);
			case 'category-required':
				return i18nMsg('vat-codes-err-category-required', 'Ce code exige une catégorie de taux.');
			case 'category-forbidden':
				return i18nMsg(
					'vat-codes-err-category-forbidden',
					"Ce code n'admet aucune catégorie de taux : le chiffre dit le régime.",
				);
			case 'methods-required':
				return i18nMsg(
					'vat-codes-err-methods-required',
					'Cochez au moins une méthode de décompte.',
				);
			case 'deductible-required':
				return i18nMsg('vat-codes-err-deductible-required', 'Saisissez la part déductible.');
			case 'deductible-invalid':
				return i18nMsg('vat-codes-err-deductible-invalid', 'La part déductible doit être un nombre.');
			case 'deductible-range':
				return i18nMsg(
					'vat-codes-err-deductible-range',
					'La part déductible doit être comprise entre 0 et 100.',
				);
			case 'deductible-decimals':
				return i18nMsg(
					'vat-codes-err-deductible-decimals',
					'La part déductible ne peut avoir plus de deux décimales.',
				);
			case 'activity-methods':
				return i18nMsg(
					'vat-codes-err-activity-methods',
					'Un code d’activité ne vaut que pour la TDFN ou le taux forfaitaire : décochez la méthode effective.',
				);
			case 'activity-form-box':
				return i18nMsg(
					'vat-codes-err-activity-form-box',
					'Un code d’activité est une vente sans chiffre du formulaire.',
				);
			case 'activity-required':
				return i18nMsg(
					'vat-codes-err-activity-required',
					'Une vente au taux légal valide en TDFN ou au taux forfaitaire exige une activité.',
				);
		}
	}

	async function save() {
		if (submitting) return;
		const categorie = showCategory ? fCategory : '';
		const err = validateVatCodeForm({
			code: fCode,
			label: fLabel,
			kind: fKind,
			formBox: fFormBox,
			rateCategory: categorie,
			methods: fMethods,
			deductible: fDeductible,
			// Story 86-2 (AC-10) : l'activité, la juridiction et le code lu (tolérance de l'existant).
			activityId: activiteOfferte ? fActivity : null,
			jurisdiction: juridiction,
			original: code
				? {
						kind: code.kind,
						formBox: code.formBox,
						activityId: code.activityId ?? null,
						methods: code.methods,
					}
				: null,
		});
		if (err) {
			formError = errorMessage(err);
			return;
		}
		if (fKind === '') return;
		const equivalences: VatCodeEquivalence[] = VAT_METHODS.filter(
			(m) => !fMethods.includes(m) && fEq[m] !== null,
		).map((m) => ({ method: m, equivalentCodeId: fEq[m] as number }));
		const payload: VatCodePayload = {
			code: fCode.trim(),
			label: code && fLabel === labelInitial ? code.label : fLabel.trim(),
			kind: fKind,
			formBox: fFormBox,
			rateCategory: categorie === '' ? null : categorie,
			methods: VAT_METHODS.filter((m) => fMethods.includes(m)),
			deductiblePct: deductiblePayload(fKind, fDeductible, fFormBox),
			active: fActive,
			equivalences,
			reverseCharge: fReverseCharge,
			// Story 86-2 (AC-10, M7) : toujours envoyée — la valeur du formulaire, `null` sans activité.
			activityId: activiteOfferte ? fActivity : null,
		};
		submitting = true;
		formError = null;
		try {
			if (code) await updateVatCode(code.id, { ...payload, version: code.version });
			else await createVatCode(payload);
			open = false;
			onSaved();
		} catch (e) {
			if (isApiError(e) && (e.code === 'OPTIMISTIC_LOCK_CONFLICT' || e.status === 404)) {
				open = false;
				onStale(errorMessageOf(e));
			} else {
				formError = errorMessageOf(e);
			}
		} finally {
			submitting = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content
		class="sm:max-w-2xl"
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
		data-testid="vat-codes-dialog"
	>
		<Dialog.Header>
			<Dialog.Title>
				{#if code}
					{i18nMsg('vat-codes-dialog-edit', 'Modifier le code TVA')}
				{:else}
					{i18nMsg('vat-codes-dialog-new', 'Nouveau code TVA')}
				{/if}
			</Dialog.Title>
		</Dialog.Header>

		{#if frozen}
			<p class="text-sm text-text-muted" data-testid="vat-codes-frozen-reason">
				{i18nMsg(
					'vat-codes-frozen-reason',
					"Ce code est employé : son genre, son chiffre, sa catégorie, ses méthodes et son activité ne se modifient plus. Son code, son libellé, sa part déductible, son état et ses équivalences restent modifiables.",
				)}
			</p>
		{/if}

		<div class="grid max-h-[60vh] gap-3 overflow-y-auto pr-1">
			<div class="grid grid-cols-3 gap-3">
				<label class="grid gap-1">
					<span class="text-sm">{i18nMsg('vat-codes-field-code', 'Code')}</span>
					<Input bind:value={fCode} maxlength={CODE_MAX_LEN} data-testid="vat-codes-field-code" />
				</label>
				<label class="col-span-2 grid gap-1">
					<span class="text-sm">{i18nMsg('vat-codes-field-label', 'Libellé')}</span>
					<Input bind:value={fLabel} maxlength={LABEL_MAX_LEN} data-testid="vat-codes-field-label" />
				</label>
			</div>
			<div class="grid grid-cols-2 gap-3">
				<label class="grid gap-1">
					<span class="text-sm">{i18nMsg('vat-codes-field-kind', 'Genre')}</span>
					<select
						class="border-input bg-background h-8 rounded-lg border px-2"
						value={fKind}
						onchange={onKindChange}
						disabled={frozen}
						data-testid="vat-codes-field-kind"
					>
						{#each VAT_CODE_KINDS as k (k)}
							<option value={k}>{kindLabel(k)}</option>
						{/each}
					</select>
				</label>
				<!-- Story 86-2 (C-2-10) : un code d'activité n'a pas de chiffre, le champ se masque. -->
				{#if fActivity === null || !activiteOfferte}
					<label class="grid gap-1">
						<span class="text-sm">{i18nMsg('vat-codes-field-form-box', 'Chiffre du formulaire')}</span>
						<select
							class="border-input bg-background h-8 rounded-lg border px-2"
							value={fFormBox === null ? '' : String(fFormBox)}
							onchange={onFormBoxChange}
							disabled={frozen}
							data-testid="vat-codes-field-form-box"
						>
							{#each formBoxes as b (b ?? 'aucun')}
								<option value={b === null ? '' : String(b)}>
									{b === null ? absentFormBoxLabel(fKind) : `${b} — ${formBoxLabel(b)}`}
								</option>
							{/each}
						</select>
					</label>
				{/if}
			</div>
			<!-- Story 86-2 (AC-10, C-2-10) — l'activité TVA d'un code d'activité : offerte pour une vente
			     d'un code `CH` ; en lecture seule pour un code employé (il ne change pas d'activité). -->
			{#if activiteOfferte}
				<label class="grid gap-1">
					<span class="text-sm">{i18nMsg('vat-codes-field-activity', 'Activité')}</span>
					<select
						class="border-input bg-background h-8 rounded-lg border px-2"
						value={fActivity === null ? '' : String(fActivity)}
						onchange={onActivityChange}
						disabled={frozen}
						aria-describedby="vat-codes-activity-hint"
						data-testid="vat-codes-activity-select"
					>
						<option value="">{i18nMsg('vat-codes-activity-none', 'Aucune')}</option>
						{#each activitesProposees as a (a.id)}
							<option value={String(a.id)}>
								{i18nMsg('vat-codes-activity-value', '{ $number } { $label }', {
									number: a.activityNumber,
									label: a.label,
								})}{a.active ? '' : ` ${i18nMsg('vat-codes-select-activity-inactive-mark', '(activité inactive)')}`}
							</option>
						{/each}
					</select>
					<span id="vat-codes-activity-hint" class="text-xs text-text-muted">
						{i18nMsg(
							'vat-codes-activity-hint',
							'Un code d’activité est une vente au taux légal, sans chiffre, valide pour la TDFN ou le taux forfaitaire seulement.',
						)}
					</span>
				</label>
			{/if}
			{#if showCategory}
				<label class="grid gap-1">
					<span class="text-sm">{i18nMsg('vat-codes-field-category', 'Catégorie de taux')}</span>
					<select
						class="border-input bg-background h-8 rounded-lg border px-2"
						bind:value={fCategory}
						disabled={frozen}
						data-testid="vat-codes-field-category"
					>
						{#each categoryOptions as c (c)}
							<option value={c}>{vatCategoryLabel(c)}</option>
						{/each}
					</select>
				</label>
			{/if}
			<fieldset class="grid gap-1">
				<legend class="text-sm">{i18nMsg('vat-codes-field-methods', 'Méthodes de décompte')}</legend>
				{#each VAT_METHODS as m (m)}
					<label class="flex items-center gap-2 text-sm">
						<input
							type="checkbox"
							checked={fMethods.includes(m)}
							onchange={() => toggleMethod(m)}
							disabled={frozen || (m === 'effective' && fActivity !== null && activiteOfferte)}
							data-testid={`vat-codes-method-${m}`}
						/>
						{vatMethodLabel(m)}
					</label>
				{/each}
			</fieldset>
			{#if hasDeductible(fKind, fFormBox)}
				<label class="grid gap-1">
					<span class="text-sm">{i18nMsg('vat-codes-field-deductible', 'Part déductible (%)')}</span>
					<Input
						type="text"
						inputmode="decimal"
						required
						bind:value={fDeductible}
						data-testid="vat-codes-field-deductible"
					/>
				</label>
			{/if}
			<label class="flex items-center gap-2 text-sm">
				<input type="checkbox" bind:checked={fActive} data-testid="vat-codes-field-active" />
				{i18nMsg('vat-codes-field-active', 'Actif')}
			</label>
			<!-- Story 85-6b2 (AC-3) — l'attribut d'autoliquidation : toujours montré, actif seulement
			     pour une vente sans catégorie aux chiffres 220 et 221 ; inactif, l'aide dit pourquoi. -->
			<div class="grid gap-1">
				<label class="flex items-center gap-2 text-sm">
					<input
						type="checkbox"
						bind:checked={fReverseCharge}
						disabled={!reverseChargeAdmise}
						aria-describedby={reverseChargeAdmise ? undefined : 'vat-codes-reverse-charge-hint'}
						data-testid="vat-codes-field-reverse-charge"
					/>
					{i18nMsg('vat-codes-reverse-charge-field', 'Autoliquidation par le preneur')}
				</label>
				{#if !reverseChargeAdmise}
					<p
						id="vat-codes-reverse-charge-hint"
						class="text-xs text-text-muted"
						data-testid="vat-codes-reverse-charge-hint"
					>
						{i18nMsg(
							'vat-codes-reverse-charge-hint',
							'Réservée aux ventes sans taux aux chiffres 220 et 221.',
						)}
					</p>
				{/if}
			</div>
			{#if VAT_METHODS.some((m) => !fMethods.includes(m))}
				<fieldset class="grid gap-2">
					<legend class="text-sm">{i18nMsg('vat-codes-field-equivalences', 'Équivalences')}</legend>
					<p class="text-xs text-text-muted">
						{i18nMsg(
							'vat-codes-equivalence-hint',
							'Pour une méthode que ce code ne couvre pas, le code qui en tient lieu.',
						)}
					</p>
					{#each VAT_METHODS.filter((x) => !fMethods.includes(x)) as m (m)}
						<!--
							Story 81-1d (AC-4) — conteneur neutre, non un `<label>` qui envelopperait le
							combobox (un clic sur une option y serait renvoyé au champ) ; le nom accessible
							du champ est la méthode (`label`). Liste : celle de la page, lue à la date du
							jour de Zurich (81-1c), sans second chargement.
						-->
						<div class="grid gap-1">
							<span class="text-sm">{vatMethodLabel(m)}</span>
							<VatCodeSelect
								bind:value={fEq[m]}
								stored={cibleRelue(m)}
								{codes}
								method={m}
								kind={fKind === '' ? null : fKind}
								jurisdiction={juridiction}
								exclude={code?.id ?? null}
								idPrefix={`vat-codes-equivalence-${m}`}
								label={vatMethodLabel(m)}
							/>
						</div>
					{/each}
				</fieldset>
			{/if}
		</div>

		{#if formError}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="vat-codes-form-error"
			>
				{formError}
			</div>
		{/if}

		<Dialog.Footer>
			<Button variant="outline" onclick={() => (open = false)} disabled={submitting}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			<Button onclick={save} disabled={submitting} data-testid="vat-codes-save">
				{i18nMsg('common-save', 'Enregistrer')}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
