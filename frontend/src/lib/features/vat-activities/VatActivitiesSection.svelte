<!--
  Story 86-2 (AC-1 à AC-9, AC-18) — la section *Activités (TDFN et taux forfaitaires)* de
  *Paramètres → TVA* (Administrateur), montée par `VatSettingsScreen` sous la section *Années*.

  - Liste des activités (numéro de l'AFC, libellé, état, marque *employée*), triée par numéro ;
    sous chaque activité, ses taux nets par année, lus en parallèle (C-2-3).
  - Fenêtre d'activité (deux champs, C-2-17) ; panneaux de la page (`PagePanel`) pour le taux d'une
    année (six champs) et pour la proposition des codes, ouverts sous la ligne de l'activité ;
    **un seul panneau ouvert à la fois**. Fenêtres de confirmation pour la désactivation (geste
    coûteux, Q-2-9), la suppression d'une activité et celle d'un taux (irréversibles).
  - Kesh **propose**, l'utilisateur confirme (C-2-6, C-2-7) : rien n'est écrit à l'ouverture du
    panneau de proposition ni à *Annuler* ; *Créer les codes cochés* envoie un seul `POST …/codes`.
  - Avertissements lus du serveur, jamais bloquants (C-2-8, AC-7) ; refus traduits par
    `refusalText` (AC-12). Tout geste qui écrit relit le magasin des activités (C-2-4, M9).
  - `?activity=<id>&year=<année>` au chargement ouvre le panneau du taux (C-2-14, AC-18).
  - Zone vide réservée aux parts des activités (`vat-activities-shares-slot`, 86-3, C-2-13).
-->
<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { goto } from '$app/navigation';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Table from '$lib/components/ui/table';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { NativeSelect } from '$lib/components/ui/native-select';
	import { DateInput } from '$lib/components/ui/date-input';
	import { EmptyState } from '$lib/components/ui/empty-state';
	import { StatusBadge } from '$lib/components/ui/status-badge';
	import { PagePanel } from '$lib/components/ui/page-panel';
	import { i18nLocale, i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { notifyError, notifySuccess } from '$lib/shared/utils/notify';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { todayInZurich } from '$lib/shared/utils/local-date';
	import { REPLI_ERR_DATE_FORMAT } from '$lib/shared/utils/swiss-date-parse';
	import { decimalOf, integerOf, type NumberInputValue } from '$lib/shared/utils/number-input';
	import { vatMethodLabel } from '$lib/shared/utils/vat-method-label';
	import { vatCategoryLabel } from '$lib/shared/utils/vat-category-label';
	import { libelleTaux } from '$lib/features/vat-rates/vat-rates-at-date.svelte';
	import { listVatCodes } from '$lib/features/vat-codes/vat-codes.api';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import type { VatYear } from '$lib/features/vat-settings/vat-settings.types';
	import { ActivitesDeLaSociete } from './vat-activities-store.svelte';
	import VatActivitySharesPanel from './VatActivitySharesPanel.svelte';
	import {
		confirmCodes,
		createVatActivity,
		deleteNetRate,
		deleteVatActivity,
		getCodeProposal,
		listNetRates,
		putNetRate,
		updateVatActivity,
	} from './vat-activities.api';
	import {
		AFC_REFERENCE_MAX_LEN,
		ACTIVITY_LABEL_MAX_LEN,
		activityNumberOf,
		validateActivityForm,
		validateNetRateForm,
		type ActivityFormError,
		type NetRateFormError,
	} from './vat-activities.validate';
	import {
		corpsDeConfirmation,
		codeEnvoyable,
		etatInitial,
		nombreCoches,
		type EtatProposition,
	} from './vat-activities-proposal';
	import { refusalText, warningText } from './vat-activities-labels';
	import type {
		CodeProposal,
		ConfirmCodesResponse,
		NetRateMethod,
		NetRateWarning,
		VatActivity,
		VatNetRateWithWarnings,
	} from './vat-activities.types';

	interface Props {
		/** Les années réglées (méthode de chaque année), de `VatSettingsScreen`. */
		years: VatYear[];
	}

	let { years }: Props = $props();

	const locale = $derived(i18nLocale());

	// --- Données -------------------------------------------------------------------------------

	let activites = $state<VatActivity[]>([]);
	let etat = $state<'loading' | 'error' | 'ok'>('loading');
	let loadError = $state<string | null>(null);
	/** Les taux nets d'une activité ; `null` : non chargés (erreur). */
	let taux = $state<Record<number, VatNetRateWithWarnings[] | null>>({});
	let afficherInactives = $state(false);

	const visibles = $derived(activites.filter((a) => afficherInactives || a.active));

	/** Les taux d'une activité, relus seuls. */
	async function chargerTaux(id: number) {
		try {
			taux[id] = await listNetRates(id);
		} catch {
			taux[id] = null;
		}
	}

	/** Relit les activités (et le magasin partagé), puis les taux de chacune. */
	async function charger() {
		try {
			const liste = await ActivitesDeLaSociete.recharger();
			activites = [...liste].sort((a, b) =>
				a.activityNumber < b.activityNumber ? -1 : a.activityNumber > b.activityNumber ? 1 : 0,
			);
			etat = 'ok';
			loadError = null;
			await Promise.all(activites.map((a) => chargerTaux(a.id)));
		} catch (e) {
			etat = 'error';
			loadError = refusalText(e);
		}
	}

	const parId = (id: number) => activites.find((a) => a.id === id) ?? null;

	// --- Fenêtres (activité, confirmations) ----------------------------------------------------

	type Fenetre =
		| { kind: 'none' }
		| { kind: 'activity'; edit: VatActivity | null }
		| { kind: 'deactivate'; target: VatActivity }
		| { kind: 'delete'; target: VatActivity; inUseRefused: boolean }
		| { kind: 'delete-rate'; target: VatActivity; rate: VatNetRateWithWarnings };
	let fenetre = $state<Fenetre>({ kind: 'none' });
	let fenetreOuverte = $state(false);
	let fenetreErreur = $state<string | null>(null);
	let busy = $state(false);

	let fNumber = $state('');
	let fLibelle = $state('');
	/** Refus qui vise le champ numéro (charte FO4). */
	let fNumberError = $state<string | null>(null);

	function ouvrirFenetre(f: Fenetre) {
		fenetre = f;
		fenetreErreur = null;
		fNumberError = null;
		if (f.kind === 'activity') {
			fNumber = f.edit?.activityNumber ?? '';
			fLibelle = f.edit?.label ?? '';
		}
		fenetreOuverte = true;
	}

	function fermerFenetre() {
		fenetreOuverte = false;
		fenetre = { kind: 'none' };
	}

	/** Après une relecture : la fenêtre reprend la ligne à jour, ou se ferme si elle a disparu. */
	function rafraichirFenetre() {
		const f = fenetre;
		if (f.kind === 'none' || (f.kind === 'activity' && f.edit === null)) return;
		const cible = parId(f.kind === 'activity' ? (f.edit as VatActivity).id : f.target.id);
		if (!cible) {
			fermerFenetre();
			return;
		}
		if (f.kind === 'activity') fenetre = { kind: 'activity', edit: cible };
		else if (f.kind === 'delete-rate') {
			const r = (taux[cible.id] ?? []).find((x) => x.year === f.rate.year);
			if (r) fenetre = { ...f, target: cible, rate: r };
			else fermerFenetre();
		} else fenetre = { ...f, target: cible };
	}

	/** Un refus d'un geste dans une fenêtre : le texte dans la fenêtre, la liste relue. */
	async function refusDansFenetre(e: unknown) {
		fenetreErreur = refusalText(e);
		await charger();
		rafraichirFenetre();
	}

	function texteErreurActivite(err: ActivityFormError): string {
		switch (err) {
			case 'number-required':
				return i18nMsg('vat-activities-err-number-required', 'Saisissez le numéro de l’activité.');
			case 'number-invalid':
				return i18nMsg(
					'vat-activities-err-number-invalid',
					'Le numéro est de cinq chiffres, ou T suivi de quatre chiffres.',
				);
			case 'label-required':
				return i18nMsg('vat-activities-err-label-required', 'Saisissez le libellé.');
			case 'label-too-long':
				return i18nMsg('vat-activities-err-label-too-long', 'Le libellé ne peut dépasser 128 caractères.');
		}
	}

	/** Met le focus sur le champ `testid`, après le rendu du refus (charte FO3). */
	async function focusChamp(testid: string) {
		await tick();
		document.querySelector<HTMLElement>(`[data-testid="${testid}"]`)?.focus();
	}

	async function enregistrerActivite() {
		if (busy || fenetre.kind !== 'activity') return;
		const f = fenetre;
		const err = validateActivityForm({ activityNumber: fNumber, label: fLibelle });
		fNumberError = null;
		fenetreErreur = null;
		if (err) {
			if (err.startsWith('number')) fNumberError = texteErreurActivite(err);
			else fenetreErreur = texteErreurActivite(err);
			// Charte FO3 (revue de code P1, L3) : le focus va au champ fautif.
			void focusChamp(err.startsWith('number') ? 'vat-activities-number' : 'vat-activities-label');
			return;
		}
		busy = true;
		const corps = { activityNumber: activityNumberOf(fNumber), label: fLibelle.trim() };
		try {
			if (f.edit) {
				const a = await updateVatActivity(f.edit.id, { ...corps, active: f.edit.active, version: f.edit.version });
				fermerFenetre();
				notifySuccess(i18nMsg('vat-activities-updated', 'Activité { $number } { $label } enregistrée.', { number: a.activityNumber, label: a.label }));
				await charger();
			} else {
				const r = await createVatActivity(corps);
				fermerFenetre();
				notifySuccess(i18nMsg('vat-activities-created', 'Activité { $number } { $label } créée.', {
						number: r.activity.activityNumber,
						label: r.activity.label,
					}),
				);
				await charger();
				if (r.codeProposal.codes.length > 0) await ouvrirProposition(r.activity, r.codeProposal);
			}
		} catch (e) {
			if (isApiError(e) && e.code === 'VAT_ACTIVITY_DUPLICATE') {
				fNumberError = refusalText(e);
				// FO3 vaut aussi pour un refus du serveur sur un champ (revue de code P2, L3).
				void focusChamp('vat-activities-number');
			} else if (isApiError(e) && (e.code === 'OPTIMISTIC_LOCK_CONFLICT' || e.status === 404)) {
				await refusDansFenetre(e);
			} else {
				fenetreErreur = refusalText(e);
			}
		} finally {
			busy = false;
		}
	}

	/** Désactiver (après confirmation) ou réactiver : `PUT` plein, `active` inversé. */
	async function basculer(a: VatActivity, active: boolean) {
		if (busy) return;
		busy = true;
		try {
			const r = await updateVatActivity(a.id, {
				activityNumber: a.activityNumber,
				label: a.label,
				active,
				version: a.version,
			});
			fermerFenetre();
			notifySuccess(
				active
					? i18nMsg('vat-activities-reactivated', 'Activité { $number } { $label } réactivée.', {
							number: r.activityNumber,
							label: r.label,
						})
					: i18nMsg('vat-activities-deactivated', 'Activité { $number } { $label } désactivée.', {
							number: r.activityNumber,
							label: r.label,
						}),
			);
			await charger();
		} catch (e) {
			if (fenetre.kind === 'none') {
				// *Réactiver* part sans fenêtre : le refus en notification (ME2), la liste relue.
				notifyError(refusalText(e));
				await charger();
			} else {
				await refusDansFenetre(e);
			}
		} finally {
			busy = false;
		}
	}

	async function supprimerActivite() {
		if (busy || fenetre.kind !== 'delete') return;
		const f = fenetre;
		busy = true;
		try {
			await deleteVatActivity(f.target.id, f.target.version);
			fermerFenetre();
			notifySuccess(i18nMsg('vat-activities-deleted', 'Activité { $number } { $label } supprimée.', {
					number: f.target.activityNumber,
					label: f.target.label,
				}),
			);
			if (panneau.kind !== 'none' && panneau.activity.id === f.target.id) fermerPanneau();
			await charger();
		} catch (e) {
			if (isApiError(e) && e.code === 'VAT_ACTIVITY_IN_USE') {
				fenetre = { ...f, inUseRefused: true };
				fenetreErreur = refusalText(e);
				await charger();
				rafraichirFenetre();
			} else {
				await refusDansFenetre(e);
			}
		} finally {
			busy = false;
		}
	}

	async function supprimerTaux() {
		if (busy || fenetre.kind !== 'delete-rate') return;
		const f = fenetre;
		busy = true;
		try {
			await deleteNetRate(f.target.id, f.rate.year, f.rate.version);
			fermerFenetre();
			notifySuccess(i18nMsg('vat-activities-rate-deleted', 'Taux { $year } supprimé.', { year: f.rate.year }));
			await charger();
		} catch (e) {
			await refusDansFenetre(e);
		} finally {
			busy = false;
		}
	}

	// --- Panneaux (taux, proposition) : un seul ouvert à la fois ------------------------------

	type Panneau =
		| { kind: 'none' }
		| {
				kind: 'rate';
				activity: VatActivity;
				rate: VatNetRateWithWarnings | null;
				/** Étape d'information : les avertissements du `PUT` (enregistrement déjà fait). */
				info: NetRateWarning[] | null;
		  }
		| {
				kind: 'proposal';
				activity: VatActivity;
				proposition: CodeProposal;
				etat: EtatProposition;
				/** Les codes lus à l'ouverture, pour nommer les équivalences (lecture seule). */
				codes: VatCodeResponse[];
				report: ConfirmCodesResponse | null;
		  };
	let panneau = $state<Panneau>({ kind: 'none' });
	let panneauErreur = $state<string | null>(null);
	/** Le panneau a été ouvert par l'adresse (AC-18) : l'adresse se vide à sa fermeture. */
	let ouvertParAdresse = false;

	function fermerPanneau() {
		panneau = { kind: 'none' };
		panneauErreur = null;
		if (ouvertParAdresse) {
			ouvertParAdresse = false;
			const { pathname, hash } = window.location;
			void goto(`${pathname}${hash}`, { replaceState: true, keepFocus: true, noScroll: true });
		}
	}

	// Taux : champs du panneau.
	let rYear = $state<NumberInputValue>('');
	let rMethod = $state<NetRateMethod>('net_tax_rate');
	let rRate = $state<NumberInputValue>('');
	let rOwn = $state(true);
	let rGrantedOn = $state('');
	/** Texte de la date de décision illisible (`DateInput`) : erreur sous le champ, envoi bloqué. */
	let rGrantedOnInvalide = $state(false);
	let rGrantedOnRef = $state<{ commit: () => void } | undefined>();
	let rReference = $state('');
	let rRateError = $state<string | null>(null);

	const methodeDeLAnnee = (annee: number | null) =>
		annee === null ? null : (years.find((y) => y.year === annee)?.method ?? null);

	/** C-2-9 : le taux forfaitaire n'est offert que si l'année l'est, ou si le taux reçu l'est. */
	const methodesOffertes = $derived.by((): NetRateMethod[] => {
		if (panneau.kind !== 'rate') return ['net_tax_rate'];
		const forfait = methodeDeLAnnee(integerOf(rYear)) === 'flat_rate' || panneau.rate?.method === 'flat_rate';
		return forfait ? ['net_tax_rate', 'flat_rate'] : ['net_tax_rate'];
	});

	function ouvrirTaux(a: VatActivity, rate: VatNetRateWithWarnings | null, annee?: number) {
		panneauErreur = null;
		rRateError = null;
		rGrantedOnInvalide = false;
		if (rate) {
			rYear = rate.year;
			rMethod = rate.method;
			rRate = rate.rate;
			rOwn = rate.ownRate;
			rGrantedOn = rate.grantedOn ?? '';
			rReference = rate.afcReference ?? '';
		} else {
			const lus = taux[a.id] ?? [];
			const aujourdhui = Number(todayInZurich().slice(0, 4));
			const plusGrande = lus.reduce((m, r) => Math.max(m, r.year), 0);
			const y = annee ?? (lus.some((r) => r.year === aujourdhui) ? plusGrande + 1 : aujourdhui);
			const m = methodeDeLAnnee(y);
			rYear = y;
			rMethod = m === 'flat_rate' ? 'flat_rate' : 'net_tax_rate';
			rRate = '';
			rOwn = true;
			rGrantedOn = '';
			rReference = '';
		}
		panneau = { kind: 'rate', activity: a, rate, info: null };
	}

	function texteErreurTaux(err: NetRateFormError): string {
		switch (err) {
			case 'year-invalid':
				return i18nMsg('vat-activities-rate-err-year', 'L’année s’écrit en quatre chiffres.');
			case 'rate-required':
				return i18nMsg('vat-activities-rate-err-required', 'Saisissez le taux.');
			case 'rate-invalid':
				return i18nMsg('vat-activities-rate-err-invalid', 'Le taux doit être un nombre.');
			case 'rate-range':
				return i18nMsg('vat-activities-rate-err-range', 'Le taux doit être compris entre 0 et 100.');
			case 'rate-decimals':
				return i18nMsg('vat-activities-rate-err-decimals', 'Le taux ne peut avoir plus de deux décimales.');
			case 'rate-positive':
				return i18nMsg('vat-activities-rate-err-positive', 'Le taux doit être strictement positif.');
			case 'reference-too-long':
				return i18nMsg('vat-activities-rate-err-reference-too-long', 'La référence ne peut dépasser 64 caractères.');
		}
	}

	async function enregistrerTaux(e: SubmitEvent) {
		e.preventDefault();
		if (busy || panneau.kind !== 'rate' || panneau.info !== null) return;
		const p = panneau;
		panneauErreur = null;
		rRateError = null;
		// Le taux saisi, la virgule lue comme point : c'est lui qui se valide et qui part (jamais la
		// chaîne affichée ; `Decimal::from_str` du serveur ne lit pas la virgule).
		const tauxSaisi = decimalOf(rRate).replace(',', '.');
		const err = validateNetRateForm({ year: rYear, rate: tauxSaisi, afcReference: rReference });
		if (err) {
			if (err.startsWith('rate-')) rRateError = texteErreurTaux(err);
			else panneauErreur = texteErreurTaux(err);
			// Charte FO3 : le focus va au champ fautif.
			void focusChamp(
				err.startsWith('rate-')
					? 'vat-activities-rate-rate'
					: err === 'year-invalid'
						? 'vat-activities-rate-year'
						: 'vat-activities-rate-reference',
			);
			return;
		}
		// Le texte de la date est relu avant l'envoi : illisible, il ne part pas (sinon `null` partirait
		// sans rien dire, la valeur liée restant vide) ; l'erreur est sous le champ (FO3).
		rGrantedOnRef?.commit();
		if (rGrantedOnInvalide) {
			void focusChamp('vat-activities-rate-granted-on');
			return;
		}
		const annee = integerOf(rYear) as number;
		const reference = rReference.trim();
		busy = true;
		try {
			const r = await putNetRate(p.activity.id, annee, {
				method: rMethod,
				rate: tauxSaisi,
				ownRate: rOwn,
				grantedOn: rGrantedOn === '' ? null : rGrantedOn,
				afcReference: reference === '' ? null : reference,
				...(p.rate ? { version: p.rate.version } : {}),
			});
			await chargerTaux(p.activity.id);
			if (r.warnings.length > 0) {
				// AC-7 : l'enregistrement est fait ; le panneau passe à l'étape d'information.
				panneau = { ...p, info: r.warnings };
			} else {
				fermerPanneau();
				notifySuccess(i18nMsg('vat-activities-rate-saved', 'Taux { $year } enregistré.', { year: annee }));
			}
		} catch (e) {
			if (isApiError(e) && e.code === 'VAT_NET_RATE_TECHNICAL_MISMATCH') rRateError = refusalText(e);
			else panneauErreur = refusalText(e);
			if (isApiError(e) && (e.code === 'OPTIMISTIC_LOCK_CONFLICT' || e.status === 404)) await charger();
		} finally {
			busy = false;
		}
	}

	// Proposition des codes.
	async function ouvrirProposition(a: VatActivity, recue?: CodeProposal) {
		panneauErreur = null;
		try {
			const proposition = recue ?? (await getCodeProposal(a.id));
			// Lecture seule : nommer les codes d'une équivalence par leur identifiant.
			const codes = proposition.codes.length > 0 ? await listVatCodes().catch(() => []) : [];
			panneau = { kind: 'proposal', activity: a, proposition, etat: etatInitial(proposition), codes, report: null };
		} catch (e) {
			panneau = {
				kind: 'proposal',
				activity: a,
				proposition: { codes: [] },
				etat: { codes: [] },
				codes: [],
				report: null,
			};
			panneauErreur = refusalText(e);
		}
	}

	function nomDuCode(codes: VatCodeResponse[], id: number): string {
		return (
			codes.find((c) => c.id === id)?.code ??
			i18nMsg('vat-activities-proposal-code-unknown', 'code n° { $id }', { id })
		);
	}

	async function confirmerProposition() {
		if (busy || panneau.kind !== 'proposal' || panneau.report) return;
		const p = panneau;
		const corps = corpsDeConfirmation(p.proposition, p.etat);
		if (corps.codes.length === 0) return;
		busy = true;
		panneauErreur = null;
		try {
			const report = await confirmCodes(p.activity.id, corps);
			// Les `version` de `updatedCodes` périment la liste lue : elle est jetée (C-2-7).
			panneau = { ...p, codes: [], report };
			await charger();
		} catch (e) {
			panneauErreur = refusalText(e);
		} finally {
			busy = false;
		}
	}

	/** Le compte rendu : une ligne par équivalence posée sur un code de vente vers un code créé. */
	function rattachements(r: ConfirmCodesResponse): string[] {
		const crees = new Map(r.codes.map((c) => [c.id, c.code]));
		return r.updatedCodes.flatMap((u) =>
			u.equivalences
				.filter((q) => crees.has(q.equivalentCodeId))
				.map((q) =>
					i18nMsg('vat-activities-proposal-attached', '{ $code } rattaché à { $created }.', {
						code: u.code,
						created: crees.get(q.equivalentCodeId) as string,
					}),
				),
		);
	}

	// --- Montage --------------------------------------------------------------------------------

	onMount(() => {
		void (async () => {
			await charger();
			// AC-18 : `?activity=<id>&year=<année>` ouvre le panneau du taux, sans rien écrire.
			const params = new URLSearchParams(window.location.search);
			const id = integerOf(params.get('activity'));
			const annee = integerOf(params.get('year'));
			if (id === null || annee === null) return;
			const a = parId(id);
			if (!a) return;
			ouvertParAdresse = true;
			ouvrirTaux(a, (taux[a.id] ?? []).find((r) => r.year === annee) ?? null, annee);
		})();
	});

	const titreFenetre = $derived.by(() => {
		const f = fenetre;
		switch (f.kind) {
			case 'activity':
				return f.edit
					? i18nMsg('vat-activities-dialog-edit', 'Modifier l’activité')
					: i18nMsg('vat-activities-dialog-new', 'Nouvelle activité');
			case 'deactivate':
				return i18nMsg('vat-activities-deactivate-confirm-title', 'Désactiver l’activité { $number } { $label } ?', {
					number: f.target.activityNumber,
					label: f.target.label,
				});
			case 'delete':
				return i18nMsg('vat-activities-delete-title', 'Supprimer l’activité { $number } { $label } ?', {
					number: f.target.activityNumber,
					label: f.target.label,
				});
			case 'delete-rate':
				return i18nMsg('vat-activities-rate-delete-title', 'Supprimer le taux { $year } de l’activité { $number } { $label } ?', {
					year: f.rate.year,
					number: f.target.activityNumber,
					label: f.target.label,
				});
			default:
				return '';
		}
	});

	const corpsDesactivation = () =>
		i18nMsg(
			'vat-activities-deactivate-confirm-body',
			'Ses codes TVA restent actifs ; désactivez-les à l’écran des codes. Les décomptes continuent de compter les lignes de cette activité.',
		);
</script>

<section id="vat-activities" class="rounded-lg border p-4" data-testid="vat-activities-section">
	<div class="mb-2 flex items-center justify-between">
		<h2 class="text-lg font-semibold">
			{i18nMsg('vat-activities-title', 'Activités (TDFN et taux forfaitaires)')}
		</h2>
		<Button size="sm" onclick={() => ouvrirFenetre({ kind: 'activity', edit: null })} data-testid="vat-activities-new">
			{i18nMsg('vat-activities-new', '+ Nouvelle activité')}
		</Button>
	</div>
	<p class="mb-3 text-sm text-text-muted" data-testid="vat-activities-help">
		{i18nMsg(
			'vat-activities-help',
			'Les activités servent aux années réglées en TDFN ou au taux forfaitaire : numéro de l’AFC, libellé, et pour chaque année le taux que l’AFC applique.',
		)}
	</p>

	{#if etat === 'loading'}
		<p class="text-sm text-text-muted" data-testid="vat-activities-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if etat === 'error'}
		<div class="flex items-center gap-3 text-sm" data-testid="vat-activities-load-error">
			<span class="text-destructive">
				{i18nMsg('vat-activities-load-error', 'Impossible de charger les activités.')}
				{loadError ?? ''}
			</span>
			<Button variant="outline" size="sm" onclick={() => void charger()} data-testid="vat-activities-retry">
				{i18nMsg('vat-activities-retry', 'Réessayer')}
			</Button>
		</div>
	{:else if activites.length === 0}
		<EmptyState data-testid="vat-activities-empty">{i18nMsg('vat-activities-empty', 'Aucune activité.')}</EmptyState>
	{:else}
		<label class="mb-2 flex items-center gap-2 text-sm">
			<input type="checkbox" bind:checked={afficherInactives} data-testid="vat-activities-show-inactive" />
			{i18nMsg('vat-activities-show-inactive', 'Afficher les activités inactives')}
		</label>
		<Table.Root data-testid="vat-activities-table">
			<Table.Header>
				<Table.Row>
					<Table.Head>{i18nMsg('vat-activities-col-number', 'Numéro')}</Table.Head>
					<Table.Head>{i18nMsg('vat-activities-col-label', 'Libellé')}</Table.Head>
					<Table.Head>{i18nMsg('vat-activities-col-status', 'État')}</Table.Head>
					<Table.Head class="text-right">{i18nMsg('vat-activities-col-actions', 'Actions')}</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each visibles as a (a.id)}
					<Table.Row
						data-testid="vat-activities-row"
						data-activity-number={a.activityNumber}
						data-activity-id={a.id}
					>
						<Table.Cell class="font-medium">{a.activityNumber}</Table.Cell>
						<!-- Un libellé va jusqu'à 128 caractères : il passe à la ligne (revue de code P2, MEDIUM-1). -->
						<Table.Cell
							class={a.active ? 'wrap-anywhere whitespace-normal' : 'wrap-anywhere whitespace-normal text-text-muted'}
							data-testid="vat-activities-label-cell">{a.label}</Table.Cell
						>
						<Table.Cell>
							<StatusBadge
								tone={a.active ? 'info' : 'neutral'}
								label={a.active
									? i18nMsg('vat-activities-active', 'Active')
									: i18nMsg('vat-activities-inactive', 'Inactive')}
								data-testid="vat-activities-status"
							/>
							{#if a.inUse}
								<span class="ml-1 text-xs text-text-muted" data-testid="vat-activities-in-use">
									{i18nMsg('vat-activities-in-use', 'employée')}
								</span>
							{/if}
						</Table.Cell>
						<!-- Cinq actions : elles passent à la ligne plutôt que de déborder du tableau. -->
						<Table.Cell class="text-right whitespace-normal">
							<div class="flex flex-wrap justify-end gap-1">
							<Button variant="outline" size="sm" onclick={() => ouvrirFenetre({ kind: 'activity', edit: a })} data-testid="vat-activities-edit">
								{i18nMsg('common-edit', 'Modifier')}
							</Button>
							{#if a.active}
								<Button
									variant="outline"
									size="sm"
									disabled={busy}
									onclick={() => ouvrirFenetre({ kind: 'deactivate', target: a })}
									data-testid="vat-activities-deactivate"
								>
									{i18nMsg('vat-activities-deactivate', 'Désactiver')}
								</Button>
							{:else}
								<Button variant="outline" size="sm" disabled={busy} onclick={() => void basculer(a, true)} data-testid="vat-activities-reactivate">
									{i18nMsg('vat-activities-reactivate', 'Réactiver')}
								</Button>
							{/if}
							<Button
								variant="outline"
								size="sm"
								title={a.inUse ? i18nMsg('vat-activities-delete-in-use-hint', 'Employée : elle se désactive.') : undefined}
								onclick={() => ouvrirFenetre({ kind: 'delete', target: a, inUseRefused: false })}
								data-testid="vat-activities-delete"
							>
								{i18nMsg('vat-activities-delete', 'Supprimer')}
							</Button>
							<Button variant="outline" size="sm" onclick={() => ouvrirTaux(a, null)} data-testid="vat-activities-add-rate">
								{i18nMsg('vat-activities-add-rate', 'Ajouter un taux')}
							</Button>
							<!-- C-2-20 : un bouton désactivé ne reçoit pas le survol ; l'enveloppe porte l'infobulle. -->
							<span
								class="inline-flex"
								title={a.active ? undefined : i18nMsg('vat-activities-proposal-inactive-hint', 'Réactivez l’activité pour proposer ses codes.')}
								data-testid="vat-activities-propose-wrapper"
							>
								<Button
									variant="outline"
									size="sm"
									disabled={!a.active}
									title={a.active ? undefined : i18nMsg('vat-activities-proposal-inactive-hint', 'Réactivez l’activité pour proposer ses codes.')}
									onclick={() => void ouvrirProposition(a)}
									data-testid="vat-activities-propose"
								>
									{i18nMsg('vat-activities-propose', 'Proposer les codes')}
								</Button>
							</span>
							</div>
						</Table.Cell>
					</Table.Row>
					<Table.Row data-testid="vat-activities-detail-row">
						<!-- `whitespace-normal` : `Table.Cell` ne passe pas à la ligne par défaut ; le sous-tableau
						     et les panneaux doivent tenir dans la largeur (revue de code P1, MEDIUM-1). -->
						<Table.Cell colspan={4} class="bg-surface-alt/40 whitespace-normal">
							{@render tauxDeLActivite(a)}
							{#if panneau.kind !== 'none' && panneau.activity.id === a.id}
								<div class="mt-3">{@render lePanneau()}</div>
							{/if}
						</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
	{/if}

	<!-- C-2-13 : l'emplacement des parts des activités, monté par 86-3. -->
	<div data-testid="vat-activities-shares-slot"><VatActivitySharesPanel {years} /></div>
</section>

{#snippet tauxDeLActivite(a: VatActivity)}
	{@const lus = taux[a.id]}
	{#if lus === null}
		<p class="text-sm text-destructive" data-testid={`vat-activities-rates-error-${a.id}`}>
			{i18nMsg('vat-activities-rates-load-error', 'Taux non chargés.')}
			<Button variant="outline" size="sm" onclick={() => void chargerTaux(a.id)}>
				{i18nMsg('vat-activities-retry', 'Réessayer')}
			</Button>
		</p>
	{:else if lus === undefined}
		<p class="text-sm text-text-muted">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else if lus.length === 0}
		<p class="text-sm text-text-muted" data-testid={`vat-activities-rates-${a.id}`}>
			{i18nMsg('vat-activities-rates-empty', 'Aucun taux net.')}
		</p>
	{:else}
		<Table.Root data-testid={`vat-activities-rates-${a.id}`}>
			<Table.Header>
				<Table.Row>
					<Table.Head>{i18nMsg('vat-activities-rate-col-year', 'Année')}</Table.Head>
					<Table.Head>{i18nMsg('vat-activities-rate-col-method', 'Méthode')}</Table.Head>
					<Table.Head class="text-right">{i18nMsg('vat-activities-rate-col-rate', 'Taux')}</Table.Head>
					<Table.Head>{i18nMsg('vat-activities-rate-col-own', 'Taux propre')}</Table.Head>
					<Table.Head>{i18nMsg('vat-activities-rate-col-granted-on', 'Décision du')}</Table.Head>
					<Table.Head>{i18nMsg('vat-activities-rate-col-reference', 'Référence')}</Table.Head>
					<Table.Head>{i18nMsg('vat-activities-rate-col-warnings', 'Avertissements')}</Table.Head>
					<Table.Head class="text-right">{i18nMsg('vat-activities-col-actions', 'Actions')}</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each lus as r (r.year)}
					<Table.Row data-testid="vat-activities-rate-row" data-year={r.year}>
						<Table.Cell>{r.year}</Table.Cell>
						<Table.Cell class="min-w-32 whitespace-normal" data-testid="vat-activities-rate-method-cell"
							>{vatMethodLabel(r.method)}</Table.Cell
						>
						<Table.Cell class="text-right" data-testid="vat-activities-rate-value">{libelleTaux(r.rate, locale)}</Table.Cell>
						<Table.Cell>{r.ownRate ? i18nMsg('vat-activities-yes', 'Oui') : i18nMsg('vat-activities-no', 'Non')}</Table.Cell>
						<Table.Cell>{r.grantedOn ? formatSwissDate(r.grantedOn) : '—'}</Table.Cell>
						<!-- `wrap-anywhere` : une référence (64 caractères) est souvent sans espace, et seule cette
						     coupure compte dans la largeur minimale d'une colonne (revue de code P4). -->
						<Table.Cell class="wrap-anywhere whitespace-normal" data-testid="vat-activities-rate-reference-cell"
							>{r.afcReference ?? '—'}</Table.Cell
						>
						<!-- Un avertissement est une phrase : elle passe à la ligne (revue de code P1, MEDIUM-1). -->
						<Table.Cell class="whitespace-normal" data-testid="vat-activities-rate-warnings">
							{#each r.warnings as w (w.code)}
								<p class="text-xs text-warning" data-testid="vat-activities-rate-warning" data-code={w.code}>{warningText(w)}</p>
							{/each}
						</Table.Cell>
						<Table.Cell class="text-right whitespace-normal">
							<div class="flex flex-wrap justify-end gap-1" data-testid="vat-activities-rate-actions">
								<Button variant="outline" size="sm" onclick={() => ouvrirTaux(a, r)} data-testid="vat-activities-rate-edit">
									{i18nMsg('common-edit', 'Modifier')}
								</Button>
								<Button
									variant="outline"
									size="sm"
									onclick={() => ouvrirFenetre({ kind: 'delete-rate', target: a, rate: r })}
									data-testid="vat-activities-rate-delete"
								>
									{i18nMsg('vat-activities-delete', 'Supprimer')}
								</Button>
							</div>
						</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
	{/if}
{/snippet}

{#snippet lePanneau()}
	{#if panneau.kind === 'rate'}
		{@const p = panneau}
		<PagePanel
			title={p.rate
				? i18nMsg('vat-activities-rate-panel-edit', 'Taux net { $year } — { $number } { $label }', {
						year: p.rate.year,
						number: p.activity.activityNumber,
						label: p.activity.label,
					})
				: i18nMsg('vat-activities-rate-panel-new', 'Nouveau taux net — { $number } { $label }', {
						number: p.activity.activityNumber,
						label: p.activity.label,
					})}
			testid="vat-activities-rate-panel"
			onclose={fermerPanneau}
		>
			{#if p.info}
				<p class="text-sm" data-testid="vat-activities-rate-info">
					{i18nMsg('vat-activities-rate-saved-with-warnings', 'Le taux est enregistré. À savoir :')}
				</p>
				<ul class="mt-2 list-disc pl-5 text-sm">
					{#each p.info as w (w.code)}
						<li data-testid="vat-activities-rate-info-warning" data-code={w.code}>{warningText(w)}</li>
					{/each}
				</ul>
				<div class="mt-4 flex justify-end">
					<Button onclick={fermerPanneau} data-testid="vat-activities-rate-info-close">{i18nMsg('common-close', 'Fermer')}</Button>
				</div>
			{:else}
				<form class="grid gap-3" onsubmit={enregistrerTaux}>
					{#if panneauErreur}
						<p class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive" role="alert" data-testid="vat-activities-rate-error">
							{panneauErreur}
						</p>
					{/if}
					<p class="text-sm text-text-muted" data-testid="vat-activities-rate-annual-limit">
						{i18nMsg(
							'vat-activities-rate-annual-limit',
							'Un taux vaut pour toute l’année civile ; un changement décidé par l’AFC en cours d’année n’est pas pris en charge (voir le manuel).',
						)}
					</p>
					<!-- La méthode a la colonne large (revue de code P2, L5) : son libellé est long. -->
					<div class="grid grid-cols-[7rem_minmax(0,1fr)_8rem] gap-3">
						<label class="grid gap-1">
							<span class="text-sm">{i18nMsg('vat-activities-rate-field-year', 'Année')}</span>
							<Input type="number" bind:value={rYear} disabled={p.rate !== null} data-testid="vat-activities-rate-year" />
						</label>
						<label class="grid gap-1">
							<span class="text-sm">{i18nMsg('vat-activities-rate-field-method', 'Méthode')}</span>
							<NativeSelect bind:value={rMethod} data-testid="vat-activities-rate-method">
								{#each methodesOffertes as m (m)}
									<option value={m}>{vatMethodLabel(m)}</option>
								{/each}
							</NativeSelect>
						</label>
						<label class="grid gap-1">
							<span class="text-sm">{i18nMsg('vat-activities-rate-field-rate', 'Taux (%)')}</span>
							<Input type="text" inputmode="decimal" bind:value={rRate} aria-invalid={rRateError ? true : undefined} aria-describedby={rRateError ? 'vat-activities-rate-rate-error' : undefined} data-testid="vat-activities-rate-rate" />
							{#if rRateError}
								<span id="vat-activities-rate-rate-error" class="text-xs text-destructive" data-testid="vat-activities-rate-rate-error">{rRateError}</span>
							{/if}
						</label>
					</div>
					<div class="grid gap-1">
						<label class="flex items-center gap-2 text-sm">
							<input type="checkbox" bind:checked={rOwn} data-testid="vat-activities-rate-own" />
							{i18nMsg('vat-activities-rate-field-own', 'Taux propre de l’activité')}
						</label>
						<span class="text-xs text-text-muted">
							{i18nMsg('vat-activities-rate-field-own-help', 'Décochez si l’AFC applique à cette activité le taux d’une autre.')}
						</span>
					</div>
					<div class="grid grid-cols-2 gap-3">
						<label class="grid gap-1">
							<span class="text-sm">{i18nMsg('vat-activities-rate-field-granted-on', 'Date de la décision de l’AFC (facultatif)')}</span>
							<DateInput
								bind:value={rGrantedOn}
								bind:invalide={rGrantedOnInvalide}
								bind:this={rGrantedOnRef}
								aria-invalid={rGrantedOnInvalide ? 'true' : undefined}
								aria-describedby={rGrantedOnInvalide ? 'vat-activities-rate-granted-on-error' : undefined}
								data-testid="vat-activities-rate-granted-on"
							/>
							{#if rGrantedOnInvalide}
								<span id="vat-activities-rate-granted-on-error" class="text-xs text-destructive" data-testid="vat-activities-rate-granted-on-error">
									{i18nMsg('common-err-date-format', REPLI_ERR_DATE_FORMAT)}
								</span>
							{/if}
						</label>
						<label class="grid gap-1">
							<span class="text-sm">{i18nMsg('vat-activities-rate-field-reference', 'Référence de la décision (facultatif)')}</span>
							<Input bind:value={rReference} maxlength={AFC_REFERENCE_MAX_LEN} data-testid="vat-activities-rate-reference" />
						</label>
					</div>
					<div class="flex justify-end gap-2">
						<Button type="button" variant="outline" onclick={fermerPanneau} disabled={busy} data-testid="vat-activities-rate-cancel">
							{i18nMsg('common-cancel', 'Annuler')}
						</Button>
						<Button type="submit" disabled={busy} data-testid="vat-activities-rate-submit">{i18nMsg('common-save', 'Enregistrer')}</Button>
					</div>
				</form>
			{/if}
		</PagePanel>
	{:else if panneau.kind === 'proposal'}
		{@const p = panneau}
		<PagePanel
			title={i18nMsg('vat-activities-proposal-title', 'Codes TVA proposés — { $number } { $label }', {
				number: p.activity.activityNumber,
				label: p.activity.label,
			})}
			testid="vat-activities-proposal-panel"
			onclose={fermerPanneau}
		>
			{#if panneauErreur}
				<p class="mb-2 rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive" role="alert" data-testid="vat-activities-proposal-error">
					{panneauErreur}
				</p>
			{/if}
			{#if p.report}
				<div data-testid="vat-activities-proposal-report">
					<p class="text-sm font-medium">
						{p.report.codes.length === 1
							? i18nMsg('vat-activities-proposal-created-one', '1 code créé.')
							: i18nMsg('vat-activities-proposal-created-many', '{ $count } codes créés.', { count: p.report.codes.length })}
					</p>
					<ul class="mt-1 list-disc pl-5 text-sm">
						{#each rattachements(p.report) as ligne (ligne)}
							<li data-testid="vat-activities-proposal-attached">{ligne}</li>
						{/each}
					</ul>
				</div>
				<div class="mt-4 flex justify-end">
					<Button onclick={fermerPanneau} data-testid="vat-activities-proposal-close">{i18nMsg('common-close', 'Fermer')}</Button>
				</div>
			{:else if p.proposition.codes.length === 0}
				<p class="text-sm" data-testid="vat-activities-proposal-empty">
					{i18nMsg('vat-activities-proposal-empty', 'Aucun code à proposer pour cette activité.')}
				</p>
				<div class="mt-4 flex justify-end">
					<!-- Rien à saisir : « Fermer », non « Annuler » (charte VO2 ; revue de code P1, L2). -->
					<Button onclick={fermerPanneau} data-testid="vat-activities-proposal-close">{i18nMsg('common-close', 'Fermer')}</Button>
				</div>
			{:else}
				<p class="text-sm text-text-muted">
					{i18nMsg('vat-activities-proposal-intro', 'Kesh propose ces codes ; rien n’est créé avant votre confirmation.')}
				</p>
				<div class="mt-3 grid gap-4">
					{#each p.proposition.codes as c, i (i)}
						{@const e = p.etat.codes[i]}
						{@const envoyable = codeEnvoyable(c, e.code)}
						<div class="grid gap-2 rounded-md border p-3" data-testid="vat-activities-proposal-row">
							<div class="flex items-center gap-3">
								<input
									type="checkbox"
									bind:checked={e.coche}
									disabled={!envoyable}
									aria-label={c.code}
									data-testid="vat-activities-proposal-code"
								/>
								<label class="grid gap-1">
									<span class="text-xs">{i18nMsg('vat-activities-proposal-code', 'Code')}</span>
									<Input
										bind:value={e.code}
										oninput={() => {
											if (!codeEnvoyable(c, e.code)) e.coche = false;
										}}
										aria-describedby={c.codeTaken ? `vat-activities-proposal-code-taken-${i}` : undefined}
										data-testid="vat-activities-proposal-code-input"
									/>
								</label>
								<label class="grid flex-1 gap-1">
									<span class="text-xs">{i18nMsg('vat-activities-proposal-label', 'Libellé')}</span>
									<Input bind:value={e.label} maxlength={ACTIVITY_LABEL_MAX_LEN} data-testid="vat-activities-proposal-label-input" />
								</label>
							</div>
							<p class="text-xs text-text-muted">
								{i18nMsg('vat-activities-proposal-details', 'Catégorie : { $category } ; méthodes : { $methods }', {
									category: vatCategoryLabel(c.rateCategory),
									methods: c.methods.map(vatMethodLabel).join(', '),
								})}
							</p>
							{#if c.codeTaken}
								<p id="vat-activities-proposal-code-taken-{i}" class="text-xs text-warning" data-testid="vat-activities-proposal-code-taken">
									{i18nMsg('vat-activities-proposal-code-taken', 'Ce code est déjà pris : changez-le pour le créer.')}
								</p>
							{/if}
							{#each c.equivalences as q, j (j)}
								<label class="flex items-center gap-2 text-sm">
									<input
										type="checkbox"
										bind:checked={e.equivalences[j]}
										disabled={!e.coche}
										data-testid="vat-activities-proposal-equivalence"
									/>
									{i18nMsg('vat-activities-proposal-equivalence', '{ $from } → { $to } ({ $method })', {
										from: e.code.trim() || c.code,
										to: nomDuCode(p.codes, q.equivalentCodeId),
										method: vatMethodLabel(q.method),
									})}
								</label>
							{/each}
							{#each c.reverseEquivalences as q, j (j)}
								<label class="flex items-center gap-2 text-sm">
									<input
										type="checkbox"
										bind:checked={e.reverseEquivalences[j]}
										disabled={!e.coche}
										data-testid="vat-activities-proposal-equivalence"
									/>
									{i18nMsg('vat-activities-proposal-equivalence', '{ $from } → { $to } ({ $method })', {
										from: nomDuCode(p.codes, q.codeId),
										to: e.code.trim() || c.code,
										method: vatMethodLabel(q.method),
									})}
								</label>
							{/each}
							<!-- Plusieurs candidats, donc aucune équivalence proposée (86-1b AC-6). -->
							{#if c.equivalenceCandidates.length > 1 && c.equivalences.length === 0 && c.reverseEquivalences.length === 0}
								<p class="text-xs text-text-muted" data-testid="vat-activities-proposal-candidates">
									{i18nMsg('vat-activities-proposal-candidates', 'Plusieurs codes de vente possibles : rattachez-les à l’écran des codes.')}
								</p>
							{/if}
							{#each c.existingEquivalences as q, j (j)}
								<p class="text-xs text-text-muted" data-testid="vat-activities-proposal-existing">
									{i18nMsg('vat-activities-proposal-existing', '{ $code } : déjà rattaché ({ $method }) ; inchangé.', {
										code: nomDuCode(p.codes, q.codeId),
										method: vatMethodLabel(q.method),
									})}
								</p>
							{/each}
						</div>
					{/each}
				</div>
				<p class="mt-3 text-xs text-text-muted">
					{i18nMsg('vat-activities-proposal-later', 'Vous pourrez les proposer de nouveau par « Proposer les codes ».')}
				</p>
				<div class="mt-4 flex justify-end gap-2">
					<Button variant="outline" onclick={fermerPanneau} disabled={busy} data-testid="vat-activities-proposal-cancel">
						{i18nMsg('common-cancel', 'Annuler')}
					</Button>
					<Button
						onclick={() => void confirmerProposition()}
						disabled={busy || nombreCoches(p.proposition, p.etat) === 0}
						data-testid="vat-activities-proposal-submit"
					>
						{i18nMsg('vat-activities-proposal-submit', 'Créer les codes cochés')}
					</Button>
				</div>
			{/if}
		</PagePanel>
	{/if}
{/snippet}

<Dialog.Root bind:open={fenetreOuverte}>
	<Dialog.Content
		class="max-w-lg"
		escapeKeydownBehavior={busy ? 'ignore' : 'close'}
		interactOutsideBehavior={busy ? 'ignore' : 'close'}
		data-testid={fenetre.kind === 'activity'
			? 'vat-activities-dialog'
			: fenetre.kind === 'deactivate'
				? 'vat-activities-deactivate-confirm'
				: fenetre.kind === 'delete'
					? 'vat-activities-delete-confirm'
					: 'vat-activities-rate-delete-confirm'}
	>
		<Dialog.Header>
			<Dialog.Title data-testid="vat-activities-window-title">{titreFenetre}</Dialog.Title>
		</Dialog.Header>

		{#if fenetre.kind === 'activity'}
			{@const f = fenetre}
			<form
				id="vat-activities-form"
				class="grid gap-3"
				onsubmit={(e) => {
					e.preventDefault();
					void enregistrerActivite();
				}}
			>
				<label class="grid gap-1">
					<span class="text-sm">{i18nMsg('vat-activities-field-number', 'Numéro de l’AFC')}</span>
					<Input
						bind:value={fNumber}
						maxlength={7}
						disabled={f.edit?.inUse === true}
						aria-invalid={fNumberError ? true : undefined}
						aria-describedby={fNumberError
							? 'vat-activities-number-help vat-activities-number-error'
							: 'vat-activities-number-help'}
						data-testid="vat-activities-number"
					/>
					<span id="vat-activities-number-help" class="text-xs text-text-muted">
						{f.edit?.inUse
							? i18nMsg('vat-activities-number-locked', 'Activité employée : son numéro ne change plus.')
							: i18nMsg('vat-activities-field-number-help', 'Cinq chiffres, ou T suivi de quatre chiffres pour un code technique.')}
					</span>
					{#if fNumberError}
						<span id="vat-activities-number-error" class="text-xs text-destructive" data-testid="vat-activities-number-error">{fNumberError}</span>
					{/if}
				</label>
				<label class="grid gap-1">
					<span class="text-sm">{i18nMsg('vat-activities-field-label', 'Libellé')}</span>
					<Input bind:value={fLibelle} maxlength={ACTIVITY_LABEL_MAX_LEN} data-testid="vat-activities-label" />
				</label>
			</form>
		{:else if fenetre.kind === 'deactivate'}
			<p class="text-sm" data-testid="vat-activities-deactivate-confirm-body">{corpsDesactivation()}</p>
		{:else if fenetre.kind === 'delete'}
			<p class="text-sm" data-testid="vat-activities-delete-body">
				{i18nMsg('vat-activities-delete-body', 'La suppression est définitive.')}
			</p>
			{#if fenetre.inUseRefused}
				<p class="text-sm" data-testid="vat-activities-deactivate-confirm-body">{corpsDesactivation()}</p>
			{/if}
		{:else if fenetre.kind === 'delete-rate'}
			<p class="text-sm">{i18nMsg('vat-activities-rate-delete-body', 'La suppression est définitive.')}</p>
		{/if}

		{#if fenetreErreur}
			<p class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive" role="alert" data-testid="vat-activities-window-error">
				{fenetreErreur}
			</p>
		{/if}

		<Dialog.Footer>
			<Button variant="outline" onclick={fermerFenetre} disabled={busy} data-testid="vat-activities-window-cancel">
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			{#if fenetre.kind === 'activity'}
				<Button type="submit" form="vat-activities-form" disabled={busy} data-testid="vat-activities-dialog-submit">
					{fenetre.edit ? i18nMsg('common-save', 'Enregistrer') : i18nMsg('common-create', 'Créer')}
				</Button>
			{:else if fenetre.kind === 'deactivate'}
				{@const cible = fenetre.target}
				<Button disabled={busy} onclick={() => void basculer(cible, false)} data-testid="vat-activities-deactivate-confirm-submit">
					{i18nMsg('vat-activities-deactivate-confirm-submit', 'Désactiver')}
				</Button>
			{:else if fenetre.kind === 'delete'}
				{@const cible = fenetre.target}
				{#if fenetre.inUseRefused && cible.active}
					<Button variant="outline" disabled={busy} onclick={() => void basculer(cible, false)} data-testid="vat-activities-deactivate-instead">
						{i18nMsg('vat-activities-deactivate-instead', 'Désactiver plutôt')}
					</Button>
				{/if}
				<Button variant="destructive" disabled={busy} onclick={() => void supprimerActivite()} data-testid="vat-activities-delete-confirm-submit">
					{i18nMsg('vat-activities-delete-confirm', 'Supprimer')}
				</Button>
			{:else if fenetre.kind === 'delete-rate'}
				<Button variant="destructive" disabled={busy} onclick={() => void supprimerTaux()} data-testid="vat-activities-rate-delete-submit">
					{i18nMsg('vat-activities-delete-confirm', 'Supprimer')}
				</Button>
			{/if}
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
