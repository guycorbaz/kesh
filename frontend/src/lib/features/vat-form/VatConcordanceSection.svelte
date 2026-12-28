<!--
  Story 83-3b (AC-1 à AC-6, C-3-1, C-3b-1, C-3b-2, C-3b-7, C-3b-8) — la section *Concordance* de
  l'écran *Décompte TVA* : le formulaire en regard des comptes de TVA due et d'impôt préalable, le
  statut, les comptes lus, l'avis des comptes désignés, la liste des écarts (une ligne par ligne
  d'écriture, ni paginée ni plafonnée) et la phrase des documents non codés.

  **Seul point de contact avec l'écran** : `year` et `period`. La vue la monte dans la branche où le
  formulaire est affiché, si bien qu'aucune requête ne part pour une période refusée. La section
  lit sa concordance à son montage et à chaque changement de (`year`, `period`) ; une réponse qui
  n'est plus celle du couple courant est ignorée (jeton de la dernière lecture, comparé au seul
  couple de la section). La liste des comptes (numéros de l'avis des comptes désignés) ne dépend
  pas de la période : lue au plus une fois par montage, et seulement si l'avis s'affiche.

  fx-filtre-comptes : exempté — simple recherche des numéros des comptes désignés de l'avis (lecture seule), ce n'est pas un sélecteur de compte : aucune saisie ne s'y fait.

  Aucun calcul hors du pied de la liste (somme décimale exacte, `sumAmounts`) ; la différence est
  celle de la réponse, jamais recalculée.

  Story tva4b-6 (AC-13, AC-20) — un écart « écriture de décompte d'une autre période » nomme, dans sa
  cellule *Genre*, le décompte qu'elle solde, avec un lien ; les écritures de décompte écartées de la
  comparaison (`settlementEntries`) sont listées dans un bloc sous la liste, hors du pied et du statut.
-->
<script lang="ts">
	import EntryLink from '$lib/shared/navigation/EntryLink.svelte';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { formatReportAmount } from '$lib/features/reports/reports.api';
	import AccountLink from '$lib/features/reports/AccountLink.svelte';
	import { fetchAccounts } from '$lib/features/accounts/accounts.api';
	import { getVatConcordance } from './vat-concordance.api';
	import VatDeferredConcordance from './VatDeferredConcordance.svelte';
	import { concordanceKindLabel, concordanceReasonLabel, concordanceStatusLabel } from './vat-concordance-labels';
	import { isAmountZero, vatFormWarningTitle } from './vat-form-labels';
	import { sumAmounts } from './vat-form-sum';
	import type { ConcordanceDesignatedMismatch, ConcordanceDiscrepancy, VatConcordance } from './vat-concordance.types';
	// Story tva4b-6 (AC-13, AC-20) — la référence et l'adresse d'un décompte, une seule écriture.
	import { vatReturnHref, vatReturnRefLabel } from '$lib/features/vat-returns/vat-returns-labels';
	import { LINK_CLASS } from '$lib/shared/navigation/link-class';
	import { isSimpleVatMethod } from '$lib/shared/utils/vat-method-label';
	import { MARKER, splitAroundPlaceholder } from '$lib/shared/utils/split-around-placeholder';

	interface Props {
		year: number;
		period: number;
	}

	let { year, period }: Props = $props();

	type Etat =
		| { key: string; status: 'loading' }
		| { key: string; status: 'ok'; data: VatConcordance }
		| { key: string; status: 'error'; message: string };

	let etat = $state<Etat | null>(null);
	/** Le jeton de la dernière lecture lancée : seule sa réponse s'écrit. */
	let jeton: object | null = null;

	/** Numéro d'un compte par identifiant ; `null` = lecture en échec ou pas encore faite. */
	let numeros = $state<Map<number, string> | null>(null);
	let comptesDemandes = false;

	$effect(() => {
		const y = year;
		const p = period;
		const key = `${y}/${p}`;
		const t = {};
		jeton = t;
		etat = { key, status: 'loading' };
		getVatConcordance(y, p).then(
			(data) => {
				if (jeton !== t) return;
				etat = { key, status: 'ok', data };
			},
			(e: unknown) => {
				if (jeton !== t) return;
				etat = { key, status: 'error', message: errorMessageOf(e) };
			},
		);
	});

	const courant = $derived(etat !== null && etat.key === `${year}/${period}` ? etat : null);
	const data = $derived(courant?.status === 'ok' ? courant.data : null);
	/**
	 * Story 86-5b (passes P2 et P3) — la période est d'une méthode simple (`method` de la réponse).
	 * La seconde ligne compare les **comptes** d'impôt préalable, non le 479 : le formulaire n'en
	 * attend rien (sa colonne vaut 0, la correction 415 est hors des comptes de TVA), si bien qu'elle
	 * se nomme d'après ces comptes et ne s'affiche que si leur solde n'est pas nul — un montant y
	 * signale un impôt préalable passé par erreur.
	 *
	 * Passe P4 — les avis du compte désigné. **TVA due : gardé**, sous un texte propre à la méthode :
	 * en année simple, un avoir ou un solde d'une vente à TVA séparée (année effective) contre-passe
	 * encore la TVA de la vente sur ce compte (`diminutions_tva.rs` `FormeDifferente` → repli,
	 * `credit_notes.rs` générateur des lignes de TVA de la vente). Une acquisition d'une année simple n'y
	 * écrit rien : sa dette se calcule au 38x depuis la base (`purchase.rs`, bras `Tdfn` de
	 * `parts_de_ligne` ; `vat_lines.rs`, rang 5, aucune ligne de TVA suisse en méthode simple). **Impôt
	 * préalable : masqué** — un achat d'une date inscrite n'y écrit pas : l'achat d'une année simple
	 * n'écrit aucune TVA (`purchase.rs` `FormeEcritureAchat::Tdfn => (false, false)`), et l'annulation
	 * d'une facture fournisseur est datée de son achat (`supplier_invoices.rs`, `CancellationDating::OriginDate`).
	 * Revue P5 (L1) : deux gestes y écrivent encore — la contre-passation d'une écriture d'une année
	 * effective (lignes de TVA recopiées, sans contrôle de méthode) et une facture fournisseur datée hors des
	 * jours d'inscription (`ServiceDocumentsCodes::NonAssujetti` → `FormeEcritureAchat::Actuelle`, impôt
	 * préalable déduit). Leur montant paraît à la seconde ligne et aux écarts si le compte porte le rôle ;
	 * sur un compte sans le rôle, rien ne le signale ici (limite écrite au manuel).
	 */
	const simple = $derived(data !== null && isSimpleVatMethod(data.method ?? ''));
	const avisAffiches = $derived(
		data === null ? [] : simple ? data.designatedAccountMismatches.filter((m) => m.side !== 'inputTax') : data.designatedAccountMismatches,
	);
	const libelleDuCredit = $derived(
		simple
			? i18nMsg('vat-form-concordance-row-input-tax-simple', 'Solde des comptes d’impôt préalable (n’entre pas au décompte)')
			: i18nMsg('vat-form-concordance-row-input-tax', 'Impôt préalable'),
	);
	const enTeteEffetCredit = $derived(
		simple
			? i18nMsg('vat-form-concordance-column-effect-input-tax-simple', 'Effet sur les comptes d’impôt préalable')
			: i18nMsg('vat-form-concordance-column-effect-input-tax', 'Effet sur l’impôt préalable'),
	);
	/** Les lignes du résumé : en méthode simple, celle des comptes d'impôt préalable seulement si leur solde n'est pas nul. */
	const cotesDuResume = $derived(
		data !== null && simple && isAmountZero(data.ledger.inputTax) && isAmountZero(data.form.inputTax)
			? (['taxDue'] as const)
			: (['taxDue', 'inputTax'] as const),
	);

	// La liste des comptes, lue une fois par montage et seulement si l'avis s'affiche (C-3b-5).
	$effect(() => {
		if (!data || avisAffiches.length === 0 || comptesDemandes) return;
		comptesDemandes = true;
		fetchAccounts(true).then(
			(comptes) => {
				numeros = new Map(comptes.map((c) => [c.id, c.number]));
			},
			() => {
				numeros = null;
			},
		);
	});

	const piedTaxDue = $derived(data ? sumAmounts(data.discrepancies.map((d) => d.effectTaxDue)) : null);
	const piedInputTax = $derived(data ? sumAmounts(data.discrepancies.map((d) => d.effectInputTax)) : null);
	const sansCode = $derived(data ? data.discrepancies.some((d) => d.kind === 'UNCODED_LINE_ON_VAT_ACCOUNT') : false);
	/**
	 * Intégration des Epics 82 et 83 (83-3b, L7) — le lien de la phrase des documents non codés
	 * vers l'écran du recodage (Story 82-3c), réservé comme lui à l'Administrateur et au
	 * Comptable (`journal-entries/vat-recoding/+page.ts`) : la Consultation n'y est pas renvoyée.
	 */
	const peutRecoder = $derived(
		authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable'
	);

	/** Story tva4b-6 (AC-20) — les écritures de décompte écartées ; aucune pour un serveur antérieur. */
	const settlementEntries = $derived(data?.settlementEntries ?? []);

	/** Story tva4b-6 (AC-20) — l'état d'une écriture de décompte écartée ; une valeur inconnue, brute. */
	function settlementStateLabel(state: string): string {
		switch (state) {
			case 'live':
				return i18nMsg('vat-form-concordance-settlement-state-live', 'en vigueur');
			case 'cancelled':
				return i18nMsg('vat-form-concordance-settlement-state-cancelled', 'annulée');
			case 'reversal':
				return i18nMsg('vat-form-concordance-settlement-state-reversal', 'contre-passation');
			default:
				return state;
		}
	}

	function montant(v: string | null): string {
		return v === null ? '—' : formatReportAmount(v);
	}

	/** Le genre en clair, avec son motif (et, pour `form_warning`, le titre de l'avertissement). */
	function genre(d: ConcordanceDiscrepancy): string {
		let texte = concordanceKindLabel(d.kind);
		if (d.reason) {
			texte += ` — ${concordanceReasonLabel(d.reason)}`;
			if (d.reason === 'form_warning' && d.formWarning) texte += ` : ${vatFormWarningTitle(d.formWarning)}`;
		}
		return texte;
	}

	/** La phrase d'un compte désigné divergent ; sans numéros si l'un ne se résout pas. */
	function avis(m: ConcordanceDesignatedMismatch): string {
		const cote = m.side === 'inputTax' ? 'input-tax' : 'tax-due';
		const designe = numeros?.get(m.designatedAccountId);
		const role = m.roleAccountId === null ? null : numeros?.get(m.roleAccountId);
		const sansRole = m.roleAccountId === null;
		const numerote = designe !== undefined && (sansRole || role !== undefined);
		if (cote === 'tax-due' && simple) {
			// Passe P4 (M1) : en méthode simple, une diminution d'une vente à TVA séparée y écrit encore.
			if (sansRole) {
				return numerote
					? i18nMsg('vat-form-concordance-designated-tax-due-no-role-simple', 'Le compte désigné pour la TVA due (n° { $designated }) ne porte pas le rôle TVA due, et aucun compte ne porte le rôle TVA due : la TVA qu’une pièce y écrit encore — l’avoir ou le solde d’une vente à TVA séparée d’une année en méthode effective — passe hors de la concordance.', { designated: designe })
					: i18nMsg('vat-form-concordance-designated-tax-due-no-role-unnumbered-simple', 'Le compte désigné pour la TVA due ne porte pas le rôle TVA due, et aucun compte ne porte le rôle TVA due : la TVA qu’une pièce y écrit encore — l’avoir ou le solde d’une vente à TVA séparée d’une année en méthode effective — passe hors de la concordance.');
			}
			return numerote
				? i18nMsg('vat-form-concordance-designated-tax-due-simple', 'Le compte désigné pour la TVA due (n° { $designated }) n’est pas le compte qui porte le rôle TVA due (n° { $role }) : la TVA qu’une pièce y écrit encore — l’avoir ou le solde d’une vente à TVA séparée d’une année en méthode effective — passe hors de la concordance.', { designated: designe, role: role ?? '' })
				: i18nMsg('vat-form-concordance-designated-tax-due-unnumbered-simple', 'Le compte désigné pour la TVA due n’est pas le compte qui porte le rôle TVA due : la TVA qu’une pièce y écrit encore — l’avoir ou le solde d’une vente à TVA séparée d’une année en méthode effective — passe hors de la concordance.');
		}
		if (cote === 'tax-due') {
			if (sansRole) {
				return numerote
					? i18nMsg('vat-form-concordance-designated-tax-due-no-role', 'Le compte désigné pour la TVA due (n° { $designated }) ne porte pas le rôle TVA due, et aucun compte ne porte le rôle TVA due : la TVA des factures y est passée hors de la concordance.', { designated: designe })
					: i18nMsg('vat-form-concordance-designated-tax-due-no-role-unnumbered', 'Le compte désigné pour la TVA due ne porte pas le rôle TVA due, et aucun compte ne porte le rôle TVA due : la TVA des factures y est passée hors de la concordance.');
			}
			return numerote
				? i18nMsg('vat-form-concordance-designated-tax-due', 'Le compte désigné pour la TVA due (n° { $designated }) n’est pas le compte qui porte le rôle TVA due (n° { $role }) : la TVA des factures y est passée hors de la concordance.', { designated: designe, role: role ?? '' })
				: i18nMsg('vat-form-concordance-designated-tax-due-unnumbered', 'Le compte désigné pour la TVA due n’est pas le compte qui porte le rôle TVA due : la TVA des factures y est passée hors de la concordance.');
		}
		if (sansRole) {
			return numerote
				? i18nMsg('vat-form-concordance-designated-input-tax-no-role', 'Le compte désigné pour l’impôt préalable (n° { $designated }) ne porte pas le rôle impôt préalable, et aucun compte ne porte le rôle impôt préalable : la TVA des factures fournisseur y est passée hors de la concordance.', { designated: designe })
				: i18nMsg('vat-form-concordance-designated-input-tax-no-role-unnumbered', 'Le compte désigné pour l’impôt préalable ne porte pas le rôle impôt préalable, et aucun compte ne porte le rôle impôt préalable : la TVA des factures fournisseur y est passée hors de la concordance.');
		}
		return numerote
			? i18nMsg('vat-form-concordance-designated-input-tax', 'Le compte désigné pour l’impôt préalable (n° { $designated }) n’est pas le compte qui porte le rôle impôt préalable (n° { $role }) : la TVA des factures fournisseur y est passée hors de la concordance.', { designated: designe, role: role ?? '' })
			: i18nMsg('vat-form-concordance-designated-input-tax-unnumbered', 'Le compte désigné pour l’impôt préalable n’est pas le compte qui porte le rôle impôt préalable : la TVA des factures fournisseur y est passée hors de la concordance.');
	}
</script>

<section class="mt-6 rounded border p-4" data-testid="vat-concordance" aria-labelledby="vat-concordance-heading">
	<h3 id="vat-concordance-heading" class="mb-2 font-semibold">
		{i18nMsg('vat-form-concordance-title', 'Concordance avec les comptes de TVA')}
	</h3>

	{#if courant?.status === 'error'}
		<p class="text-destructive" role="alert" data-testid="vat-concordance-error">{courant.message}</p>
	{:else if !data}
		<p data-testid="vat-concordance-loading">{i18nMsg('common-loading', 'Chargement…')}</p>
	{:else}
		<table class="mb-2 w-full text-sm" data-testid="vat-concordance-summary">
			<thead>
				<tr class="border-b text-left">
					<th class="px-2 py-1"></th>
					<th class="px-2 py-1 text-right">{i18nMsg('vat-form-concordance-column-form', 'Formulaire')}</th>
					<th class="px-2 py-1 text-right">{i18nMsg('vat-form-concordance-column-ledger', 'Comptes de TVA')}</th>
					<th class="px-2 py-1 text-right">{i18nMsg('vat-form-concordance-column-difference', 'Différence')}</th>
				</tr>
			</thead>
			<tbody>
				{#each [{ cote: 'taxDue' as const, libelle: i18nMsg('vat-form-concordance-row-tax-due', 'TVA due') }, { cote: 'inputTax' as const, libelle: libelleDuCredit }].filter((x) => (cotesDuResume as readonly string[]).includes(x.cote)) as r (r.cote)}
					<tr class="border-b" data-testid="vat-concordance-row-{r.cote}">
						<th scope="row" class="px-2 py-1 text-left font-normal">{r.libelle}</th>
						<td class="px-2 py-1 text-right tabular-nums">{montant(data.form[r.cote])}</td>
						<td class="px-2 py-1 text-right tabular-nums">{montant(data.ledger[r.cote])}</td>
						<td class="px-2 py-1 text-right tabular-nums" data-testid="vat-concordance-difference-{r.cote}" data-value={data.difference[r.cote]}>{montant(data.difference[r.cote])}</td>
					</tr>
				{/each}
			</tbody>
		</table>

		{#if data.computedTotals}
			<!-- Story 86-5b (AC-25, C-5b-17) : l'impôt calculé d'une méthode simple, que les comptes ne portent pas encore. -->
			<p class="mb-2 text-sm" data-testid="vat-form-concordance-computed-tax">
				{i18nMsg(
					'vat-form-concordance-computed-tax',
					'Impôt calculé par le formulaire : { $taxDue } — il ne passe aux comptes qu’à l’écriture du décompte.',
					{ taxDue: montant(data.computedTotals.taxDue) },
				)}
			</p>
		{/if}

		<p class="mb-2 font-medium" data-testid="vat-concordance-status" data-status={data.status}>
			{concordanceStatusLabel(data.status, data.discrepancies.length)}
		</p>

		{#if data.ledger.accounts.length > 0}
			<p class="mb-2 text-sm" data-testid="vat-concordance-accounts">
				<span class="text-muted-foreground">{i18nMsg('vat-form-concordance-accounts', 'Comptes lus :')}</span>
				{#each data.ledger.accounts as a, i (a.accountId)}{i > 0 ? ', ' : ' '}<AccountLink
						accountId={a.accountId}
						number={a.accountNumber}
						from={data.period.calendarFrom}
						to={data.period.calendarTill}
						testId="vat-concordance-account-{a.accountId}"
					/>{' '}<span>{a.accountName}</span>{/each}
			</p>
		{/if}

		{#if avisAffiches.length > 0}
			<div class="mb-2 rounded border border-warning bg-warning-soft p-3 text-sm" role="status" data-testid="vat-concordance-designated">
				{#each avisAffiches as m, i (i)}
					<p data-testid="vat-concordance-designated-{m.side}">{avis(m)}</p>
				{/each}
				<p class="mt-1">
					<a class="text-primary underline" href="/settings/invoicing" data-testid="vat-concordance-designated-link"
						>{i18nMsg('vat-form-concordance-designated-link', 'Ouvrir Administration → Facturation')}</a
					>
				</p>
			</div>
		{/if}

		<!-- Story 87-3b (AC-9) : les comptes différés, avant la liste des écarts, si la réponse les porte. -->
		{#if data.deferredAccounts}
			<VatDeferredConcordance
				deferredAccounts={data.deferredAccounts}
				{year}
				{period}
				from={data.period.calendarFrom}
				to={data.period.calendarTill}
			/>
		{/if}

		{#if data.discrepancies.length > 0}
			<div class="overflow-x-auto">
				<table class="w-full text-sm" data-testid="vat-concordance-table">
					<thead>
						<tr class="border-b text-left">
							<th class="px-2 py-1">{i18nMsg('vat-form-column-date', 'Date')}</th>
							<th class="px-2 py-1">{i18nMsg('vat-form-column-entry', 'Écriture')}</th>
							<th class="px-2 py-1">{i18nMsg('vat-form-column-journal', 'Journal')}</th>
							<th class="px-2 py-1">{i18nMsg('vat-form-column-description', 'Libellé')}</th>
							<th class="px-2 py-1">{i18nMsg('vat-form-column-account', 'Compte')}</th>
							<th class="px-2 py-1">{i18nMsg('vat-form-column-code', 'Code TVA')}</th>
							<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-debit', 'Débit')}</th>
							<th class="px-2 py-1 text-right">{i18nMsg('vat-form-column-credit', 'Crédit')}</th>
							<th class="px-2 py-1 text-right">{i18nMsg('vat-form-concordance-column-effect-tax-due', 'Effet sur la TVA due')}</th>
							<th class="px-2 py-1 text-right">{enTeteEffetCredit}</th>
							<th class="px-2 py-1">{i18nMsg('vat-form-concordance-column-kind', 'Genre')}</th>
						</tr>
					</thead>
					<tbody>
						{#each data.discrepancies as d, i (i)}
							<tr class="border-b align-top" data-testid="vat-concordance-discrepancy" data-kind={d.kind}>
								<td class="px-2 py-1 whitespace-nowrap">{formatSwissDate(d.entryDate)}</td>
								<td class="px-2 py-1"
									><EntryLink
										entryId={d.entryId}
										label={String(d.entryNumber)}
										lineId={d.lineId}
										testId="vat-concordance-entry-{d.lineId}"
									/></td
								>
								<td class="px-2 py-1">{d.journal}</td>
								<td class="px-2 py-1">{d.description}</td>
								<td class="px-2 py-1">{d.accountNumber} {d.accountName}</td>
								<td class="px-2 py-1">{d.vatCode ?? ''}</td>
								<td class="px-2 py-1 text-right tabular-nums">{montant(d.debit)}</td>
								<td class="px-2 py-1 text-right tabular-nums">{montant(d.credit)}</td>
								<td class="px-2 py-1 text-right tabular-nums">{montant(d.effectTaxDue)}</td>
								<td class="px-2 py-1 text-right tabular-nums">{montant(d.effectInputTax)}</td>
								<td class="px-2 py-1" data-testid="vat-concordance-kind"
									>{genre(d)}{#if d.expected !== undefined && d.found !== undefined}<br /><span
											class="text-muted-foreground"
											data-testid="vat-concordance-deviation"
											>{i18nMsg('vat-form-concordance-deviation', 'attendu { $expected }, trouvé { $found }', {
												expected: montant(d.expected),
												found: montant(d.found),
											})}</span
										>{/if}{#if d.kind === 'SETTLEMENT_ENTRY_OF_OTHER_PERIOD' && d.settledVatReturn?.vatReturnId !== undefined}{@const ref =
											d.settledVatReturn}{@const parts = splitAroundPlaceholder(
											i18nMsg('vat-form-concordance-settlement-of', 'décompte { $periode }', { periode: MARKER }),
											MARKER,
										)}<br /><span class="text-muted-foreground" data-testid="vat-concordance-settlement-ref"
											>{parts?.before ?? ''}<a
												class={LINK_CLASS}
												href={vatReturnHref(ref.vatReturnId!)}
												data-testid="vat-concordance-settlement-link">{vatReturnRefLabel(ref)}</a
											>{parts?.after ?? ''}</span
										>{/if}</td
								>
							</tr>
						{/each}
					</tbody>
					<tfoot>
						<tr class="border-t font-semibold">
							<td class="px-2 py-1" colspan="8">{i18nMsg('vat-form-detail-total', 'Total')}</td>
							<td class="px-2 py-1 text-right tabular-nums" data-testid="vat-concordance-total-taxDue" data-value={piedTaxDue ?? ''}>{montant(piedTaxDue)}</td>
							<td class="px-2 py-1 text-right tabular-nums" data-testid="vat-concordance-total-inputTax" data-value={piedInputTax ?? ''}>{montant(piedInputTax)}</td>
							<td class="px-2 py-1"></td>
						</tr>
					</tfoot>
				</table>
			</div>
		{/if}

		<!-- Story tva4b-6 (AC-20, C-6-11) — les écritures de décompte écartées de la comparaison : rien
		     n'est retranché en silence. Hors du pied, du statut et du compte des écarts : aucun calcul. -->
		{#if settlementEntries.length > 0}
			<div class="mt-3" data-testid="vat-concordance-settlement-entries">
				<h4 class="font-semibold">
					{i18nMsg('vat-form-concordance-settlement-entries-title', 'Écritures de décompte écartées de la comparaison')}
				</h4>
				<p class="mb-1 text-sm">
					{i18nMsg(
						'vat-form-concordance-settlement-entries-help',
						'L’écriture de décompte solde la TVA de sa période : elle n’est pas une opération imposable, elle n’entre donc ni dans la comparaison ni dans les écarts.',
					)}
				</p>
				<div class="overflow-x-auto">
					<table class="w-full text-sm">
						<thead>
							<tr class="border-b text-left">
								<th scope="col" class="px-2 py-1">{i18nMsg('vat-form-column-entry', 'Écriture')}</th>
								<th scope="col" class="px-2 py-1">{i18nMsg('vat-form-column-date', 'Date')}</th>
								<th scope="col" class="px-2 py-1">{i18nMsg('vat-form-concordance-settlement-column-state', 'État')}</th>
								<th scope="col" class="px-2 py-1">{i18nMsg('vat-form-concordance-settlement-column-return', 'Décompte')}</th>
								<th scope="col" class="px-2 py-1 text-right">{i18nMsg('vat-form-concordance-column-effect-tax-due', 'Effet sur la TVA due')}</th>
								<th scope="col" class="px-2 py-1 text-right">{enTeteEffetCredit}</th>
							</tr>
						</thead>
						<tbody>
							{#each settlementEntries as s (s.entryId)}
								<tr class="border-b" data-testid="vat-concordance-settlement-entry" data-state={s.state}>
									<td class="px-2 py-1"
										><EntryLink entryId={s.entryId} label={String(s.entryNumber)} testId="vat-concordance-settlement-entry-{s.entryId}" /></td
									>
									<td class="px-2 py-1 whitespace-nowrap">{formatSwissDate(s.entryDate)}</td>
									<td class="px-2 py-1">{settlementStateLabel(s.state)}</td>
									<td class="px-2 py-1"
										>{#if s.settledVatReturn.vatReturnId !== undefined}<a
												class={LINK_CLASS}
												href={vatReturnHref(s.settledVatReturn.vatReturnId)}>{vatReturnRefLabel(s.settledVatReturn)}</a
											>{:else}{vatReturnRefLabel(s.settledVatReturn)}{/if}</td
									>
									<td class="px-2 py-1 text-right tabular-nums">{montant(s.effectTaxDue)}</td>
									<td class="px-2 py-1 text-right tabular-nums">{montant(s.effectInputTax)}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</div>
		{/if}

		{#if sansCode}
			<p class="mt-2 text-sm" data-testid="vat-concordance-uncoded-help">
				{i18nMsg('vat-form-concordance-uncoded-help', 'Une ligne sans code sur un compte de TVA vient le plus souvent d’une facture ou d’un avoir, dont la TVA n’est pas encore codée : recodez ces écritures pour qu’elles entrent au formulaire. Ne recodez pas la TVA reportée par l’écriture d’ouverture : elle n’appartient pas à la période.')}
				{#if peutRecoder}
					<a class="text-primary underline" href="/journal-entries/vat-recoding" data-testid="vat-concordance-recoding-link">
						{i18nMsg('vat-form-concordance-uncoded-link', 'Recoder la TVA des écritures')}
					</a>
				{/if}
			</p>
		{/if}
	{/if}
</section>
