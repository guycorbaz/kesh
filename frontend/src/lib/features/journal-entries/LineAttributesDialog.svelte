<!--
  Story 82-2b (AC-1) — « Modifier les attributs » d'une écriture que le formulaire ne peut plus
  modifier : le code TVA de chaque ligne (le rôle et le groupe s'en déduisent, comme à la
  saisie), la base déclarée d'une ligne `tax`, le projet de chaque ligne et le libellé. Les
  comptes, les montants et la date restent visibles et intouchables : le geste de 82-2a
  (`PATCH /journal-entries/{id}/line-attributes`) met les lignes à jour en place.

  - **L'écran conseille, le serveur tranche** : les champs se désactivent selon
    `editPermission` (88-2) et la garde de propriété ; tout refus du serveur s'affiche ici
    (sous la ligne quand il en désigne une, `refusedLineIndex`), sans fermer le dialogue —
    sauf la version périmée, qui ferme et fait relire la fiche (`onStale`).
  - **Cellule de code** : le sélecteur partagé `VatCodeSelect` (81-1d), liste chargée à la
    date de l'écriture (`CodesALaDate`), rendue en place dans `Dialog.Content`.
  - **Aucune proposition de code** : le geste n'infère jamais un code (C-82-2-23).
  - **L'accusé** (patron de `ProjectReassignDialog`) : `409 LINE_ATTRIBUTES_CLOSED_PERIOD` →
    avertissement et *Confirmer*, qui renvoie avec `acknowledgeClosedPeriods: true` ; `403
    …_ADMIN_ONLY` → le message du serveur. Un Comptable voit d'avance la phrase et des
    champs désactivés (dialogue informatif, C-82-2-24).
  - Les projets restent un `<select>` natif : le piège de focus de `Dialog.Content` rend
    inatteignable une liste rendue dans un portail.
-->
<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import Big from 'big.js';
	import { toast } from 'svelte-sonner';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Dialog from '$lib/components/ui/dialog';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { formatSwissDate } from '$lib/features/reports/reports.api';
	import type { AccountResponse } from '$lib/features/accounts/accounts.types';
	import { listProjects } from '$lib/features/projects/projects.api';
	import type { ProjectResponse } from '$lib/features/projects/projects.types';
	import VatCodeSelect from '$lib/features/vat-codes/VatCodeSelect.svelte';
	import { CodesALaDate } from '$lib/features/vat-codes/vat-codes-at-date.svelte';
	import type { VatCodeResponse } from '$lib/features/vat-codes/vat-codes.types';
	import { registrationOfStatus, showVatCodeField } from '$lib/features/vat-codes/vat-code-visibility';
	import { getVatStatus } from '$lib/features/vat-settings/vat-settings.api';
	import type { VatStatusResponse } from '$lib/features/vat-settings/vat-settings.types';
	import { formatSwissAmount } from './balance';
	import { freezeCauseLabel } from './edit-permission-messages';
	import type { LineDraft } from './form-helpers';
	import type { JournalEntryDetailResponse, JournalEntryResponse } from './journal-entries.types';
	import { patchLineAttributes } from './journal-entries.api';
	import { lineAttributesRequest, linesOfEntry, refusedLineIndex } from './line-attributes';
	import { entryCarriesCode, hasOwnershipGuard, isVatTransitionEntry } from './line-attributes-offer';
	// Story 87-6a2 (AC-5) — une seule définition des libellés de rôle (Dev Notes : non retapés).
	import { lineRoleLabel } from '$lib/features/vat-mode-transition/vat-mode-transition-labels';
	// Sur un compte de TVA (rôle `tax`, différé compris), le sélecteur n'a pas de type de compte
	// (C-82-2-34) : le code de la base, de vente ou d'achat, reste en tête.
	import { activiteDExportationOfferte, applyCode, isVatAccountRole, isVatDeferredRole } from './vat-lines';
	import ExportActivitySelect from './ExportActivitySelect.svelte';
	import { methodeTdfn } from '$lib/features/vat-settings/tdfn-method';

	/** Le statut TVA de la date, quand la fiche l'a déjà lu pour le bouton (un seul appel). */
	export type KnownVatStatus = { state: 'ok'; status: VatStatusResponse } | { state: 'error'; status: null };

	type Props = {
		entry: JournalEntryDetailResponse;
		// fx-filtre-comptes : exempté — les comptes ne s'y choisissent pas : ils servent à afficher
		// le compte des lignes relues (en lecture seule) et à en dériver le rôle de TVA.
		accounts: AccountResponse[];
		accountsLoadError: boolean;
		/** La liste non datée des codes de la fiche (81-5a) : seul `active` est lu. */
		vatCodes: VatCodeResponse[];
		/** Le rôle de l'utilisateur (`authState.currentUser?.role`). */
		role: string | null | undefined;
		status?: KnownVatStatus | null;
		/** Enregistré : la fiche se relit et affiche les avertissements. */
		onSaved: (saved: JournalEntryResponse) => void;
		/** Version périmée : le dialogue se ferme, la fiche se relit. */
		onStale: () => void;
		/** Abandon. */
		onCancel: () => void;
		/** Rend le focus à la fiche (bits-ui le rend sinon à l'élément actif d'avant). */
		onCloseAutoFocus: (e: Event) => void;
	};

	let {
		entry,
		accounts,
		accountsLoadError,
		vatCodes,
		role,
		status = null,
		onSaved,
		onStale,
		onCancel,
		onCloseAutoFocus
	}: Props = $props();

	type Warning = { fiscalYears: string[]; lockedThrough: string | null };

	// Copies à l'ouverture : le dialogue est monté à chaque ouverture, démonté à la fermeture.
	const initial = untrack(() => entry);
	let lines = $state<LineDraft[]>(linesOfEntry(initial.lines));
	let description = $state(initial.description);
	let projects = $state<ProjectResponse[]>([]);
	const codes = new CodesALaDate();
	let statusRead = $state<{ state: 'ok' | 'error' | 'pending'; status: VatStatusResponse | null }>(
		untrack(() => status) ?? { state: 'pending', status: null }
	);
	let submitting = $state(false);
	let errorMsg = $state('');
	let warning = $state<Warning | null>(null);
	/** Les refus du serveur sous une ligne, par indice de ligne affichée. */
	let lineErrors = $state<Record<number, string>>({});
	/** Le pied du dialogue (Annuler / Confirmer). */
	let footerEl = $state<HTMLElement | null>(null);

	// L'avertissement d'accusé paraît en bas du corps défilant : sur une écriture longue, le pied
	// qui porte *Confirmer* resterait sous le bord. On le fait voir (`nearest` : rien ne bouge
	// s'il l'est déjà) ; l'avertissement, juste au-dessus, vient avec lui.
	$effect(() => {
		if (warning && footerEl) footerEl.scrollIntoView?.({ block: 'nearest' });
	});

	onMount(() => {
		void codes.charger(initial.entryDate);
		void Promise.resolve()
			.then(() => listProjects(true))
			.then(
				(p) => (projects = Array.isArray(p) ? p : []),
				() => (projects = [])
			);
		if (statusRead.state === 'pending') {
			void Promise.resolve()
				.then(() => getVatStatus(initial.entryDate))
				.then(
					(s) => (statusRead = { state: 'ok', status: s }),
					() => (statusRead = { state: 'error', status: null })
				);
		}
	});

	const isAdmin = $derived(role === 'Admin');
	const permission = $derived(entry.editPermission);
	const accountsById = $derived(new Map(accounts.map((a) => [a.id, a])));
	const adminOnly = $derived(
		i18nMsg(
			'journal-entries-line-attributes-admin-only',
			'Seul un Administrateur peut modifier les attributs d’une écriture d’une période close.'
		)
	);

	/** La raison qui désactive les cellules de TVA, `null` si elles sont ouvertes par le verdict. */
	const vatVerdictReason = $derived.by(() => {
		// Story 87-3b (revue P1, L-1) — une écriture de transition TVA : son code ne se change pas
		// (le serveur le refuse, `line_attributes.rs`, rang 5 bis) ; le libellé et les projets, si.
		// Revue P2 (L-2) : une phrase propre à la cellule — le libellé et les projets se changent.
		if (isVatTransitionEntry(entry)) {
			return i18nMsg(
				'journal-entries-line-attributes-vat-transition',
				'Le code TVA d’une écriture de transition TVA (art. 106 OTVA) ne se change pas : une transition se défait par la contre-passation de ses écritures.'
			);
		}
		const v = permission?.vatAttributes;
		if (!v) return null;
		if (v.verdict === 'refused') return v.cause ? freezeCauseLabel(v.cause) : adminOnly;
		if (v.verdict === 'needsAcknowledgement' && !isAdmin) return adminOnly;
		return null;
	});

	/** La raison qui désactive le libellé et les projets, `null` s'ils sont ouverts. */
	const otherReason = $derived.by(() => {
		if (hasOwnershipGuard(entry)) {
			return i18nMsg(
				'journal-entries-line-attributes-owned',
				'Le libellé et les comptes analytiques de cette écriture ne se changent pas ici : elle appartient à une pièce ou à un rapprochement, ou elle est liée à une contre-passation. Le compte analytique d’une pièce se change depuis la pièce, quand elle l’offre.'
			);
		}
		const v = permission?.otherAttributes;
		if (!v) return null;
		if (v.verdict === 'refused') return v.cause ? freezeCauseLabel(v.cause) : adminOnly;
		if (v.verdict === 'needsAcknowledgement' && !isAdmin) return adminOnly;
		return null;
	});

	const registration = $derived(registrationOfStatus(statusRead.state, statusRead.status));
	/** Les cellules de TVA, selon le statut de la date, comme au formulaire (C-82-2-23). */
	const showVatCells = $derived(
		showVatCodeField({
			carriesCode: entryCarriesCode(entry),
			hasActiveCode: vatCodes.some((c) => c.active),
			registration
		})
	);
	const statusNow = $derived(statusRead.state === 'ok' ? statusRead.status : null);
	const vatMethod = $derived(statusNow?.subject ? (statusNow.setting?.method ?? null) : null);
	const flatMethod = $derived(methodeTdfn(vatMethod));
	const codesReady = $derived(codes.etat === 'loaded');

	/** La raison commune qui désactive toutes les cellules de code, `null` sinon. */
	const vatCellsReason = $derived.by(() => {
		if (vatVerdictReason !== null) return vatVerdictReason;
		if (accountsLoadError) {
			return i18nMsg(
				'journal-entries-line-attributes-accounts-unavailable',
				'Les comptes n’ont pas pu être chargés : rechargez la page pour corriger la TVA.'
			);
		}
		if (codes.etat === 'loading') {
			return i18nMsg('journal-entries-line-attributes-codes-loading', 'Chargement des codes TVA…');
		}
		if (codes.etat === 'error') {
			return i18nMsg(
				'journal-entries-line-attributes-codes-error',
				'Les codes TVA n’ont pas pu être chargés.'
			);
		}
		return null;
	});

	const vatEditable = $derived(showVatCells && vatCellsReason === null);
	const otherEditable = $derived(otherReason === null);
	const request = $derived(lineAttributesRequest(entry, lines, description));
	const canSend = $derived(!submitting && request !== null && (vatEditable || otherEditable));

	function roleOf(line: LineDraft): string | null {
		return line.accountId === null ? null : (accountsById.get(line.accountId)?.role ?? null);
	}

	function accountText(line: LineDraft): string {
		const a = line.accountId === null ? undefined : accountsById.get(line.accountId);
		return a ? `${a.number} — ${a.name}` : `#${line.accountId}`;
	}

	function amountText(raw: string): string {
		try {
			const b = new Big(raw || '0');
			return b.eq(0) ? '' : formatSwissAmount(b);
		} catch {
			return raw;
		}
	}

	/** Les codes offerts à une ligne : sur un compte de TVA différée, le seul code porté. */
	function codesFor(line: LineDraft): readonly VatCodeResponse[] {
		if (!isVatDeferredRole(roleOf(line))) return codes.liste;
		const stored = line.vat?.storedCodeId ?? null;
		return stored === null ? [] : codes.liste.filter((c) => c.id === stored);
	}

	/** La phrase sous la cellule de code d'une ligne, `undefined` si elle est ouverte. */
	function cellHint(line: LineDraft): string | undefined {
		if (vatCellsReason !== null) return vatCellsReason;
		if (isVatDeferredRole(roleOf(line)) && (line.vat?.storedCodeId ?? null) === null) {
			return i18nMsg(
				'journal-entries-vat-deferred-hint',
				'Compte de TVA différée : pas de code TVA jusqu’à la saisie des contre-prestations reçues'
			);
		}
		return undefined;
	}

	function clearRefusals(index?: number) {
		errorMsg = '';
		warning = null;
		if (index === undefined) lineErrors = {};
		else {
			const next = { ...lineErrors };
			delete next[index];
			lineErrors = next;
		}
	}

	/** Le choix de l'utilisateur, seul signal qui re-dérive rôle et groupe (`applyCode` → `groupFor`). */
	function chooseCode(index: number, codeId: number | null) {
		const uid = lines[index].uid;
		if (uid === undefined) return;
		lines = applyCode(lines, uid, codeId, accounts, { source: 'chosen', provenance: null });
		clearRefusals(index);
	}

	function setDeclaredBase(index: number, value: string) {
		const v = lines[index].vat;
		if (!v) return;
		lines[index] = { ...lines[index], vat: { ...v, baseAmount: value } };
		clearRefusals(index);
	}

	/** Story 86-3b (AC-10) — le champ « Activité » de la ligne est-il offert ? */
	function offresActivite(line: LineDraft): boolean {
		const v = line.vat;
		if (!v || v.codeId === null) return false;
		return activiteDExportationOfferte(
			v.role,
			codes.liste.find((c) => c.id === v.codeId),
			flatMethod
		);
	}

	/** Revue de code P1 (M1) — une activité posée reste affichée et retirable, même non offerte. */
	function montreActivite(line: LineDraft): boolean {
		return offresActivite(line) || (line.vat?.activityId ?? null) !== null;
	}

	/**
	 * Passe ciblée P2 (M1) — l'activité posée n'est **certainement** plus admise : jugé seulement
	 * quand le statut de la date est lu et la liste des codes chargée, le code de la ligne y figurant ;
	 * en chargement ou après un échec de lecture, aucun signal.
	 */
	function activiteNonAdmise(line: LineDraft): boolean {
		const v = line.vat;
		if (!v || v.codeId === null || (v.activityId ?? null) === null) return false;
		if (statusRead.state !== 'ok' || codes.etat !== 'loaded') return false;
		// Passe ciblée P3 (L2), rétablie en P5 (M-1) : la liste de la date de l'écriture, jamais celle
		// d'un rechargement échoué — et « Réessayer », depuis l'état `error`, relit la liste du **jour**
		// (`recharger` : date en vol, sinon affichée, sinon Zurich), non celle de `initial.entryDate`.
		if (codes.dernierEchec || codes.date !== initial.entryDate) return false;
		if (!codes.liste.some((c) => c.id === v.codeId)) return false;
		return !offresActivite(line);
	}

	/** Story 86-3b (AC-10) — pose ou retire l'activité de la ligne `index`. */
	function setActivity(index: number, activityId: number | null) {
		const v = lines[index].vat;
		if (!v) return;
		lines[index] = { ...lines[index], vat: { ...v, activityId } };
		clearRefusals(index);
	}

	function setProject(index: number, e: Event) {
		const v = (e.currentTarget as HTMLSelectElement).value;
		lines[index] = { ...lines[index], projectId: v === '' ? null : Number(v) };
		clearRefusals(index);
	}

	/** Les projets offerts à une ligne : les non archivés, plus son projet actuel s'il l'est. */
	function projectsFor(line: LineDraft): ProjectResponse[] {
		const current = initial.lines.find((l) => l.id === line.uid)?.projectId ?? null;
		return projects.filter((p) => !p.archived || p.id === current);
	}

	function readWarning(details: Record<string, unknown> | undefined): Warning {
		return {
			fiscalYears: Array.isArray(details?.fiscalYears) ? (details.fiscalYears as string[]) : [],
			lockedThrough: typeof details?.lockedThrough === 'string' ? details.lockedThrough : null
		};
	}

	async function send(acknowledge: boolean) {
		// La garde vit ici aussi : un bouton désactivé n'arrête pas tous les clics.
		if (submitting || request === null || !(vatEditable || otherEditable)) return;
		const body = acknowledge ? { ...request, acknowledgeClosedPeriods: true } : request;
		const sentLineIds = (body.lines ?? []).map((l) => l.lineId);
		submitting = true;
		errorMsg = '';
		lineErrors = {};
		try {
			const saved = await patchLineAttributes(entry.id, body);
			onSaved(saved);
		} catch (err) {
			if (!isApiError(err)) {
				warning = null;
				errorMsg = i18nMsg('error-unexpected', 'Erreur inattendue.');
			} else if (err.code === 'LINE_ATTRIBUTES_CLOSED_PERIOD') {
				warning = readWarning(err.details);
			} else if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
				// Comme le formulaire (`JournalEntryForm`) : le message, puis la fiche se relit.
				toast.error(
					i18nMsg(
						'journal-entries-edit-conflict',
						'Cette écriture a été modifiée entre-temps : la fiche a été rechargée.'
					)
				);
				onStale();
			} else {
				warning = null;
				const index = refusedLineIndex(
					err.code,
					err.details?.line,
					sentLineIds,
					lines.map((l) => l.uid ?? -1)
				);
				if (index === null) errorMsg = err.message;
				else lineErrors = { [index]: err.message };
			}
		} finally {
			submitting = false;
		}
	}
</script>

<Dialog.Root open={true} onOpenChange={(o) => !o && !submitting && onCancel()}>
	<Dialog.Content
		class="max-h-[85vh] overflow-y-auto sm:max-w-4xl"
		escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
		interactOutsideBehavior={submitting ? 'ignore' : 'close'}
		showCloseButton={!submitting}
		{onCloseAutoFocus}
		data-testid="line-attributes-dialog"
	>
		<Dialog.Header>
			<Dialog.Title>
				{i18nMsg(
					'journal-entries-line-attributes-title',
					'Modifier les attributs de l’écriture n° { $number }',
					{ number: entry.entryNumber }
				)}
			</Dialog.Title>
		</Dialog.Header>

		<p class="text-sm" data-testid="line-attributes-intro">
			{#if isVatTransitionEntry(entry)}
				<!-- Story 87-6a2 (AC-4) — une écriture de transition TVA : le code ne se change pas
				     (`vatVerdictReason`), l'en-tête dit ce qui reste modifiable. -->
				{i18nMsg(
					'journal-entries-line-attributes-intro-vat-transition',
					'Les comptes, les montants, la date et le code TVA d’une écriture de transition TVA ne changent pas : seuls le libellé et les comptes analytiques se corrigent ici.'
				)}
			{:else}
				{i18nMsg(
					'journal-entries-line-attributes-intro',
					'Les comptes, les montants et la date ne changent pas : seuls le code TVA, la base déclarée, l’activité d’une exportation, les comptes analytiques et le libellé se corrigent ici.'
				)}
			{/if}
		</p>

		{#if (permission?.vatAttributes.verdict === 'needsAcknowledgement' || permission?.otherAttributes.verdict === 'needsAcknowledgement') && !isAdmin}
			<p class="text-sm text-text-muted" role="alert" data-testid="line-attributes-admin-only">{adminOnly}</p>
		{/if}

		<div class="space-y-1">
			<label class="block text-sm font-medium" for="line-attributes-description">
				{i18nMsg('journal-entries-line-attributes-description', 'Libellé')}
			</label>
			<Input
				id="line-attributes-description"
				type="text"
				value={description}
				oninput={(e: Event) => {
					description = (e.currentTarget as HTMLInputElement).value;
					clearRefusals();
				}}
				disabled={!otherEditable || submitting}
				aria-describedby={otherReason !== null ? 'line-attributes-other-reason' : undefined}
				data-testid="line-attributes-description"
			/>
			{#if otherReason !== null}
				<p id="line-attributes-other-reason" class="text-xs text-text-muted" data-testid="line-attributes-other-reason">
					{otherReason}
				</p>
			{/if}
		</div>

		<div class="space-y-3" data-testid="line-attributes-lines">
			{#each lines as line, i (line.uid)}
				{@const accountRole = roleOf(line)}
				{@const account = line.accountId === null ? undefined : accountsById.get(line.accountId)}
				{@const isTax = line.vat?.role === 'tax' || line.vat?.role === 'tax_deferred'}
				<div class="rounded-md border border-border p-2" data-testid="line-attributes-line-{line.uid}">
					<p class="flex flex-wrap gap-x-4 text-sm">
						<span class="font-medium">{i + 1}. {accountText(line)}</span>
						{#if line.debit !== ''}
							<span class="font-mono" data-testid="line-attributes-debit-{line.uid}">
								{i18nMsg('journal-entries-line-attributes-debit', 'Débit { $amount }', {
									amount: amountText(line.debit)
								})}
							</span>
						{/if}
						{#if line.credit !== ''}
							<span class="font-mono" data-testid="line-attributes-credit-{line.uid}">
								{i18nMsg('journal-entries-line-attributes-credit', 'Crédit { $amount }', {
									amount: amountText(line.credit)
								})}
							</span>
						{/if}
					</p>
					<div class="mt-2 flex flex-wrap items-start gap-3">
						{#if showVatCells}
							<div class="min-w-[22rem] flex-1">
								<VatCodeSelect
									idPrefix="line-attributes-{line.uid}"
									value={line.vat?.codeId ?? null}
									codes={codesFor(line)}
									accountType={isVatAccountRole(accountRole) ? null : (account?.accountType ?? null)}
									method={vatMethod}
									provenance={null}
									stored={line.vat?.storedCodeId ?? null}
									accountDefault={account?.defaultVatCodeId ?? null}
									disabled={cellHint(line) !== undefined || submitting}
									hint={cellHint(line)}
									label={i18nMsg('journal-entries-vat-code-label', 'Code TVA, ligne { $n }', { n: i + 1 })}
									onchoose={(codeId) => chooseCode(i, codeId)}
								/>
							</div>
							{#if line.vat && line.vat.codeId !== null}
								<p class="pt-2 text-xs text-text-muted" data-testid="line-attributes-role-{line.uid}">
									<!-- Le séparateur est une expression : une espace en fin de bloc `{#if}` est rognée. -->
									<!-- Story 87-6a2 (AC-5) — le rôle de toute ligne codée, par `lineRoleLabel` : « TVA »,
									     « TVA différée », « Base », « Base différée ». -->
									{lineRoleLabel(line.vat.role ?? '')}{' · '}{i18nMsg(
										'journal-entries-line-attributes-group',
										'Groupe { $group }',
										{ group: line.vat.group ?? '' }
									)}
								</p>
							{/if}
							{#if isTax && line.vat && line.vat.codeId !== null}
								<label class="flex items-center gap-1 pt-1 text-xs">
									<span class="text-muted-foreground">
										{i18nMsg('journal-entries-vat-declared-base', 'Base déclarée')}
									</span>
									<Input
										type="text"
										inputmode="decimal"
										class="h-7 w-28 tabular-nums text-right"
										value={line.vat.baseAmount}
										oninput={(e: Event) => setDeclaredBase(i, (e.currentTarget as HTMLInputElement).value)}
										disabled={vatCellsReason !== null || submitting}
										aria-describedby={vatCellsReason !== null ? `line-attributes-${line.uid}-vat-code-hint` : undefined}
										placeholder="0.00"
										data-testid="line-attributes-base-{line.uid}"
									/>
								</label>
							{/if}
							{#if montreActivite(line)}
								<ExportActivitySelect
									idPrefix="line-attributes-{line.uid}"
									value={line.vat?.activityId ?? null}
									nonAdmise={activiteNonAdmise(line)}
									disabled={vatCellsReason !== null || submitting}
									onchange={(a) => setActivity(i, a)}
								/>
							{/if}
						{/if}
						<div>
							<label class="sr-only" for="line-attributes-project-{line.uid}">
								{i18nMsg('journal-entries-line-attributes-project-label', 'Compte analytique, ligne { $n }', {
									n: i + 1
								})}
							</label>
							<select
								id="line-attributes-project-{line.uid}"
								value={line.projectId === null ? '' : String(line.projectId)}
								onchange={(e) => setProject(i, e)}
								disabled={!otherEditable || submitting}
								aria-describedby={otherReason !== null ? 'line-attributes-other-reason' : undefined}
								data-testid="line-attributes-project-{line.uid}"
								class="h-9 rounded-md border border-input bg-background px-2 text-sm"
							>
								<option value="">{i18nMsg('journal-entries-line-attributes-project-none', '— Aucun compte analytique')}</option>
								{#each projectsFor(line) as p (p.id)}
									<option value={String(p.id)}>{p.code} — {p.name}</option>
								{/each}
							</select>
						</div>
					</div>
					{#if lineErrors[i]}
						<p class="mt-1 text-xs text-destructive" role="alert" data-testid="line-attributes-line-error-{line.uid}">
							{lineErrors[i]}
						</p>
					{/if}
				</div>
			{/each}
		</div>

		{#if showVatCells && (statusRead.state === 'error' || (statusNow !== null && !statusNow.subject && statusNow.reason === 'year_not_set') || flatMethod || codes.etat === 'error')}
			<div class="space-y-1 text-xs text-muted-foreground" data-testid="line-attributes-notices">
				{#if statusRead.state === 'error'}
					<p data-testid="line-attributes-notice-status-unreadable">
						{i18nMsg(
							'journal-entries-line-attributes-status-unreadable',
							'Le réglage TVA de la date n’a pas pu être lu : le serveur jugera les codes à l’enregistrement.'
						)}
					</p>
				{/if}
				{#if statusNow !== null && !statusNow.subject && statusNow.reason === 'year_not_set'}
					<p data-testid="line-attributes-notice-year-not-set">
						{i18nMsg(
							'journal-entries-vat-notice-year-not-set',
							'Année non réglée dans Paramètres → TVA : aucune ligne de TVA n’est offerte, et les codes imposables seront refusés.'
						)}
					</p>
				{/if}
				{#if flatMethod}
					<p data-testid="line-attributes-notice-net-tax-rate">
						{i18nMsg(
							'journal-entries-vat-notice-net-tax-rate',
							'Méthode des taux de la dette fiscale nette ou des taux forfaitaires : la base se saisit TVA comprise, sans ligne de TVA.'
						)}
					</p>
				{/if}
				{#if codes.etat === 'error'}
					<Button
						variant="outline"
						size="sm"
						onclick={() => codes.recharger()}
						data-testid="line-attributes-codes-retry"
					>
						{i18nMsg('journal-entries-line-attributes-retry', 'Réessayer')}
					</Button>
				{/if}
			</div>
		{/if}

		{#if warning}
			<div
				class="space-y-1 rounded-md border border-warning bg-warning/10 px-3 py-2 text-sm"
				role="alert"
				data-testid="line-attributes-warning"
			>
				<p class="font-medium">
					{i18nMsg('journal-entries-line-attributes-warning-title', 'Exercice clos ou période verrouillée')}
				</p>
				{#if warning.fiscalYears.length > 0}
					<p data-testid="line-attributes-warning-fiscal-years">
						{i18nMsg('journal-entries-line-attributes-warning-fiscal-years', 'Exercice clos : { $names }.', {
							names: warning.fiscalYears.join(', ')
						})}
					</p>
				{/if}
				{#if warning.lockedThrough}
					<p data-testid="line-attributes-warning-locked">
						{i18nMsg(
							'journal-entries-line-attributes-warning-locked',
							'Écritures verrouillées jusqu’au { $date }.',
							{ date: formatSwissDate(warning.lockedThrough) }
						)}
					</p>
				{/if}
				<p>
					{i18nMsg(
						'journal-entries-line-attributes-warning-body',
						'Cette écriture appartient à une période close : confirmez pour en modifier les attributs.'
					)}
				</p>
			</div>
		{/if}

		{#if errorMsg}
			<div
				class="rounded-md border border-destructive bg-destructive/10 px-3 py-2 text-sm text-destructive"
				role="alert"
				data-testid="line-attributes-error"
			>
				{errorMsg}
			</div>
		{/if}

		<Dialog.Footer bind:ref={footerEl} data-testid="line-attributes-footer">
			<Button variant="outline" onclick={onCancel} disabled={submitting}>
				{i18nMsg('common-cancel', 'Annuler')}
			</Button>
			{#if warning}
				<Button onclick={() => send(true)} disabled={!canSend} data-testid="line-attributes-confirm">
					{i18nMsg('journal-entries-line-attributes-confirm', 'Confirmer')}
				</Button>
			{:else}
				<Button onclick={() => send(false)} disabled={!canSend} data-testid="line-attributes-save">
					{i18nMsg('journal-entries-line-attributes-save', 'Enregistrer')}
				</Button>
			{/if}
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
