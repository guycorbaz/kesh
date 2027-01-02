<script lang="ts">
	import { onMount } from 'svelte';
	import { companyIdentity } from '$lib/app/stores/company-identity.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Notice } from '$lib/components/ui/notice';
	import { Input } from '$lib/components/ui/input';
	import { Separator } from '$lib/components/ui/separator';
	import { i18nMsg } from '$lib/features/onboarding/onboarding.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { lockBooks, releaseBooksLock } from '$lib/features/settings/settings.api';
	import {
		fetchCompanyCurrent,
		updateCompanyAddress,
		updateCompanyContactDetails,
		updateCompanyEmail,
		updateCompanyIde,
		updateCompanyName
	} from '$lib/features/settings/settings.api';
	import type { CompanyCurrentResponse, CompanyJson } from '$lib/features/settings/settings.types';
	import {
		NAME_NORMALIZERS,
		ADDRESS_NORMALIZERS,
		adoptionDecision,
		companyEditConflict,
		describedBy,
		visibleNotice,
		conflictNotice,
		IDE_NORMALIZERS,
		PENDING_FIELD_CLASS,
		sameBlockValues,
		type CompanyConflictNoticeState,
		type CompanyEditConflict,
		type CompanyFieldNormalizer,
	} from '$lib/features/settings/company-conflict';
	import { formatIdeNumber } from '$lib/features/contacts/contact-helpers';
	import CompanyConflictNotice from '$lib/features/settings/CompanyConflictNotice.svelte';
	import EmailTestSection from '$lib/features/settings/EmailTestSection.svelte';
	import SessionIdleSection from '$lib/features/settings/SessionIdleSection.svelte';
	import CurrencySettingsSection from '$lib/features/settings/CurrencySettingsSection.svelte';
	import LeasesSettingsSection from '$lib/features/settings/LeasesSettingsSection.svelte';
	import { bankAccountFullId, bankAccountName } from '$lib/features/bank-accounts/format';
	import { authState } from '$lib/app/stores/auth.svelte';
	import { isApiError } from '$lib/shared/utils/api-client';
	import { errorMessageOf } from '$lib/shared/utils/error-message';
	import { isPlausibleEmail } from '$lib/shared/utils/email';
	import { notifySuccess } from '$lib/shared/utils/notify';
	import { dayBefore, todayInZurich } from '$lib/shared/utils/local-date';
	import { guardUnsavedChanges } from '$lib/shared/navigation/unsaved-changes.svelte';

	// ⚠️ Le troisième argument porte les variables Fluent. Il passe par
	// `i18nMsg` et JAMAIS par un `.replace()` maison : le backend pré-résout
	// Fluent sans arguments, si bien qu'un `{ $date }` ressort entouré des
	// marques d'isolation bidi U+2068/U+2069 — invisibles à l'œil, fatales à
	// toute assertion E2E portant sur la valeur.
	function msg(
		key: string,
		fallback: string,
		args?: Record<string, string | number>
	): string {
		return i18nMsg(key, fallback, args);
	}

	let data = $state<CompanyCurrentResponse | null>(null);
	let loading = $state(true);

	// --- Story 34-6 (#953) : le conflit de version des éditions de la société ---
	//
	// Chaque bloc garde, à l'ouverture de l'édition, une copie de ses valeurs enregistrées
	// (`*Base`). Sur un 409, `reloadAfterConflict` relit la société et la juge contre cette
	// copie et la saisie (`companyEditConflict`) : les champs non modifiés reprennent la
	// valeur relue, ceux modifiés des deux côtés sont montrés, et la copie prend les valeurs
	// relues, si bien qu'un second conflit se compare à elles. Avant, la saisie restait et
	// le second clic remplaçait, sans l'avoir montrée, l'écriture concurrente.

	/**
	 * Valeurs du bloc nom (Story v0190-nom-societe, #1097). La comparaison passe par
	 * `NAME_NORMALIZERS` : rognage, et accents composés en NFC comme le serveur les range.
	 */
	const NAME_FIELDS = ['name'] as const;
	function nameValuesOf(c: CompanyJson): Record<(typeof NAME_FIELDS)[number], string> {
		return { name: c.name ?? '' };
	}

	/**
	 * Valeurs du bloc numéro IDE (Story 96-6, #1959), sous la forme que le champ montre :
	 * `CHE-109.322.551`. La comparaison passe par `IDE_NORMALIZERS` (une autre écriture du même
	 * numéro est le même numéro).
	 */
	const IDE_FIELDS = ['ideNumber'] as const;
	function ideValuesOf(c: CompanyJson): Record<(typeof IDE_FIELDS)[number], string> {
		return { ideNumber: formatIdeNumber(c.ideNumber) };
	}

	/** Valeurs du bloc e-mail, telles que le formulaire les porte. */
	const EMAIL_FIELDS = ['email'] as const;
	function emailValuesOf(c: CompanyJson): Record<(typeof EMAIL_FIELDS)[number], string> {
		return { email: c.email ?? '' };
	}

	/** Valeurs du bloc téléphone et site. */
	const CONTACT_FIELDS = ['phone', 'website'] as const;
	function contactValuesOf(c: CompanyJson): Record<(typeof CONTACT_FIELDS)[number], string> {
		return { phone: c.phone ?? '', website: c.website ?? '' };
	}

	/**
	 * Valeurs du bloc adresse. `addressStructured` peut manquer après relecture (adresse
	 * retirée ailleurs) : chaque composant vaut alors vide.
	 */
	const ADDRESS_FIELDS = ['street', 'building', 'postalCode', 'city', 'country'] as const;
	function addressValuesOf(c: CompanyJson): Record<(typeof ADDRESS_FIELDS)[number], string> {
		const current = c.addressStructured;
		return {
			street: current?.street ?? '',
			building: current?.building ?? '',
			postalCode: current?.postalCode ?? '',
			city: current?.city ?? '',
			// Une société d'avant les composants n'a pas de pays : CH est le défaut du serveur.
			country: current?.country?.trim() || 'CH',
		};
	}

	type ConflictOutcome<K extends string> =
		| { status: 'reload-failed' }
		| {
				status: 'reloaded';
				/** La nouvelle copie : les valeurs relues. */
				base: Record<K, string>;
				/** La version de la société relue, que la copie accompagne désormais. */
				version: number;
				conflict: CompanyEditConflict<K>;
				notice: CompanyConflictNoticeState | null;
		  };

	/**
	 * Relit la société après un 409 et juge le conflit d'un bloc. `data` prend la société
	 * relue si `adoptCompany` l'adopte ; sinon (plus ancienne que `data`), le bloc est jugé
	 * contre `data`. Seul un échec de la relecture rend `reload-failed`.
	 */
	async function reloadAfterConflict<K extends string>(
		base: Record<K, string>,
		input: Record<K, string>,
		fields: readonly K[],
		valuesOf: (c: CompanyJson) => Record<K, string>,
		normalizers: Partial<Record<K, CompanyFieldNormalizer>> = {},
	): Promise<ConflictOutcome<K>> {
		const seq = nextSeq();
		let fresh: CompanyCurrentResponse;
		try {
			fresh = await fetchCompanyCurrent();
		} catch {
			return { status: 'reload-failed' };
		}
		// Revue P3 (P3-B2 ; C-e346-11) : si la société relue est plus ancienne que celle que la
		// page porte déjà (une autre réponse l'a dépassée pendant le vol), le bloc est jugé
		// contre la plus récente, `data`, copie et version prises ensemble. Juger contre la
		// relue pouvait fermer l'édition sur « déjà enregistrées » alors qu'un autre avait
		// changé la valeur depuis.
		const adopted = adoptCompany(fresh.company, seq);
		// #1014 : les comptes bancaires ont leur propre séquence, indépendante de la version de la
		// société : une relecture refusée pour sa version met quand même la liste à jour.
		adoptBankAccounts(fresh, seq);
		const current = adopted || !data ? fresh.company : data.company;
		const stored = valuesOf(current);
		const conflict = companyEditConflict(base, stored, input, fields, normalizers);
		return {
			status: 'reloaded',
			base: stored,
			version: current.version,
			conflict,
			notice: conflictNotice(conflict, stored),
		};
	}

	/**
	 * Revue de code P3 (P3-B1, A3-1, E3-1 ; C-e346-11) — un numéro de séquence client,
	 * attribué au DÉPART de chaque requête qui rend la société (relecture, enregistrement d'un
	 * bloc, verrou de période). Le verrou ne change pas la version (`lock_books`) : deux
	 * sociétés de même version ne sont donc pas ordonnées par elle, et la séquence les départage.
	 */
	let requestSeq = 0;
	/** Séquence de la requête dont vient `data` (0 : le chargement initial). */
	let dataSeq = 0;
	function nextSeq(): number {
		requestSeq += 1;
		return requestSeq;
	}

	/**
	 * Revue de code P1 (B-1, E1-1 ; C-e346-8) — chaque édition ouverte envoie la version de
	 * SA copie (`*Version`), non `data.company.version`. Quand la page reçoit une société plus
	 * récente (le succès d'un bloc, ou la relecture après un 409), une édition ouverte n'adopte
	 * la nouvelle version que si ses propres champs n'y ont pas bougé : les blocs portent des
	 * champs disjoints, si bien que l'enregistrement d'un autre bloc ne provoque pas de
	 * conflit parasite. Si ses champs ont bougé, elle garde l'ancienne version, et son
	 * enregistrement reçoit son propre 409 : l'écriture concurrente lui est montrée.
	 */
	function syncOpenBlocks(company: CompanyJson) {
		// Revue P2 (C-e346-10) : une version ne recule jamais.
		const v = company.version;
		// Story v0190-nom-societe (#1097, C-v0190c-14) : le bloc nom suit la même règle.
		if (nameEditing && v > nameVersion && sameBlockValues(nameBase, nameValuesOf(company), NAME_FIELDS, NAME_NORMALIZERS)) {
			nameVersion = v;
		}
		// Story 96-6 (#1959) : le bloc IDE suit la même règle, comparé à l'écriture près.
		if (
			ideEditing &&
			v > ideVersion &&
			sameBlockValues(ideBase, ideValuesOf(company), IDE_FIELDS, IDE_NORMALIZERS)
		) {
			ideVersion = v;
		}
		if (emailEditing && v > emailVersion && sameBlockValues(emailBase, emailValuesOf(company), EMAIL_FIELDS)) {
			emailVersion = v;
		}
		if (
			contactEditing &&
			v > contactVersion &&
			sameBlockValues(contactBase, contactValuesOf(company), CONTACT_FIELDS)
		) {
			contactVersion = v;
		}
		if (
			addressEditing &&
			v > addressVersion &&
			sameBlockValues(addressBase, addressValuesOf(company), ADDRESS_FIELDS, ADDRESS_NORMALIZERS)
		) {
			addressVersion = v;
		}
	}

	/**
	 * Revue de code P2 (P2-B1, E2-1, A2-5 ; C-e346-10) — toute société reçue (succès d'un bloc,
	 * relecture après un 409, verrou de période) passe par ici. Les réponses peuvent arriver
	 * dans le désordre : une relecture partie avant le succès d'un autre bloc et revenue après
	 * porte une société plus ANCIENNE. Elle ne remplace alors ni `data` (l'écran garderait
	 * l'ancienne valeur du bloc qui vient de réussir) ni les versions des éditions ouvertes
	 * (`syncOpenBlocks`, qui ne fait de toute façon jamais reculer une version).
	 *
	 * Revue P3 (C-e346-11) : à version ÉGALE, l'ordre vient de la séquence de départ. Le verrou
	 * de période ne change pas la version : une relecture partie avant le verrou et revenue
	 * après porte la même version que lui, sans la borne. Elle n'est adoptée que si sa requête
	 * est partie après celle dont vient `data`. À version supérieure, la société est toujours
	 * adoptée, quelle que soit sa séquence.
	 *
	 * @param seq  la séquence de la requête qui a rendu `company` ({@link nextSeq})
	 * @returns vrai si la société a été adoptée
	 */
	function adoptCompany(company: CompanyJson, seq: number): boolean {
		// La règle est une fonction pure, testée seule (`adoptionDecision`, revue P4).
		const decision = adoptionDecision(
			data ? { version: data.company.version, seq: dataSeq } : null,
			{ version: company.version, seq },
		);
		if (!decision.adopt) return false;
		// #1582 (D8), 80-6 (AC-14) : le nom de l'en-tête et le menu suivent toute société adoptée, jamais une réponse périmée.
		companyIdentity.set(company);
		if (data) data = { ...data, company };
		dataSeq = decision.seq;
		syncOpenBlocks(company);
		return true;
	}

	/** Séquence de la requête dont vient la liste des comptes bancaires (0 : le chargement initial). */
	let bankSeq = 0;
	/**
	 * Story 110-7 (#1014) — la liste des comptes bancaires suit sa propre séquence, non la version de
	 * la société : un seul chemin, appelé après chaque relecture, que la société soit adoptée ou non.
	 * Une relecture partie avant celle dont vient la liste ne l'écrase pas.
	 */
	function adoptBankAccounts(full: CompanyCurrentResponse, seq: number) {
		if (!data || seq < bankSeq) return;
		data = { ...data, bankAccounts: full.bankAccounts };
		bankSeq = seq;
	}

	/**
	 * Revue P3 (P3-B5) : un champ en lecture seule pendant l'envoi et la relecture
	 * (C-e346-9) se voit. Le composant `Input` n'a de style que pour `disabled:`, et il est
	 * partagé (d'autres écrans emploient `readonly` à demeure) : le signe est posé ici. La
	 * classe vit avec la règle (`PENDING_FIELD_CLASS`), où un test contrôle ses jetons (P4).
	 */
	const PENDING_FIELD = PENDING_FIELD_CLASS;

	function alreadySavedMessage(): string {
		return msg('settings-company-conflict-already-saved', 'Ces valeurs étaient déjà enregistrées.');
	}

	// Story 20-3b2 — édition inline de l'e-mail société (Reply-To), Admin-only.
	let isAdmin = $derived(authState.currentUser?.role === 'Admin');
	let emailEditing = $state(false);
	let emailValue = $state('');
	let emailSubmitting = $state(false);
	let emailError = $state('');
	let emailBase = $state<Record<(typeof EMAIL_FIELDS)[number], string>>({ email: '' });
	let emailVersion = $state(0);
	let emailConflict = $state<CompanyConflictNoticeState | null>(null);

	function startEmailEdit() {
		if (data) {
			emailBase = emailValuesOf(data.company);
			emailVersion = data.company.version;
		}
		emailValue = emailBase.email;
		emailError = '';
		emailConflict = null;
		emailEditing = true;
	}

	function closeEmailEdit() {
		emailEditing = false;
		emailError = '';
		emailConflict = null;
	}

	async function saveEmail() {
		if (!data) return;
		const trimmed = emailValue.trim();
		if (trimmed && !isPlausibleEmail(trimmed)) {
			emailError = msg('settings-company-email-invalid', 'Adresse e-mail invalide.');
			return;
		}
		emailSubmitting = true;
		emailError = '';
		// Revue P3 (P3-B6, E3-4) : l'avis se vide au départ de l'envoi. Un refus d'une autre
		// nature ne garde pas un avis périmé, et un second conflit refait la région vive.
		emailConflict = null;
		const seq = nextSeq();
		try {
			// Champ vidé = effacement (Reply-To omis à l'envoi).
			const updated = await updateCompanyEmail({
				email: trimmed || null,
				version: emailVersion,
			});
			closeEmailEdit();
			adoptCompany(updated, seq);
			notifySuccess(msg('settings-company-email-saved', 'E-mail de la société enregistré'));
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					// Conflit de version : relire et juger (Story 34-6). Si la relecture
					// échoue (review P3 BH), ne pas prétendre « rechargées » — la version
					// locale reste périmée, re-cliquer redonnerait le même 409 : inviter à
					// recharger la page.
					const r = await reloadAfterConflict(
						emailBase,
						{ email: emailValue },
						EMAIL_FIELDS,
						emailValuesOf,
					);
					if (r.status === 'reload-failed') {
						emailConflict = null;
						emailError = msg(
							'settings-company-email-conflict-reload-failed',
							'Conflit de version et rechargement impossible — rechargez la page.',
						);
					} else if (r.conflict.kind === 'already-saved') {
						emailBase = r.base;
						closeEmailEdit();
						notifySuccess(alreadySavedMessage());
					} else {
						emailBase = r.base;
						emailVersion = r.version;
						emailValue = r.conflict.input.email;
						emailConflict = r.notice;
						if (!r.notice) {
							emailError = msg(
								'settings-company-email-conflict',
								'Conflit de version — les données ont été rechargées, réessayez.',
							);
						}
					}
				} else {
					emailError = err.message;
				}
			} else {
				// `common-error` = clé générique existante (review P1 : éviter le
				// doublon avec `error-unexpected`, gardée en FTL pour la page
				// contacts qui la consommait sans définition).
				emailError = msg('common-error', 'Erreur inattendue');
			}
		} finally {
			emailSubmitting = false;
		}
	}

	// Story v0190-nom-societe (#1097) — le nom de la société, que la QR-facture peut refuser
	// après l'assistant. Édition inline sur le patron de l'e-mail ci-dessus (C-v0190c-8) :
	// vide et plus de 70 caractères refusés ici ; le jeu de caractères est jugé par le serveur,
	// dont le message s'affiche tel quel (il n'est pas recopié dans le frontend).
	//
	// Revue P1 (E3, C-v0190c-25) : pas de `maxlength` sur le champ. Il tronquait en silence un
	// nom collé trop long, qui s'enregistrait coupé avec le toast de succès ; la longueur se
	// refuse donc ici, avec le maximum et le nombre saisi, et la saisie reste.
	/** Le maximum de la QR-facture (`kesh_qrbill::validation::NAME_MAX`), en caractères. */
	const NAME_MAX = 70;
	let nameEditing = $state(false);
	let nameValue = $state('');
	let nameSubmitting = $state(false);
	let nameError = $state('');
	let nameBase = $state<Record<(typeof NAME_FIELDS)[number], string>>({ name: '' });
	let nameVersion = $state(0);
	let nameConflict = $state<CompanyConflictNoticeState | null>(null);

	function startNameEdit() {
		if (data) {
			nameBase = nameValuesOf(data.company);
			nameVersion = data.company.version;
		}
		// Le nom stocké tel quel, même trop long ou hors jeu : l'enregistrer sans le changer
		// rend le refus (local pour la longueur, du serveur pour le jeu ; V2-N3).
		nameValue = nameBase.name;
		nameError = '';
		nameConflict = null;
		nameEditing = true;
	}

	function closeNameEdit() {
		nameEditing = false;
		nameError = '';
		nameConflict = null;
	}

	async function saveName() {
		if (!data) return;
		const trimmed = nameValue.trim();
		if (!trimmed) {
			nameError = msg('settings-company-name-required', 'Le nom de la société est obligatoire.');
			return;
		}
		// En caractères (points de code), comme `chars().count()` côté serveur.
		const length = [...trimmed].length;
		if (length > NAME_MAX) {
			nameError = msg(
				'settings-company-name-too-long',
				"Le nom de la société dépasse { $max } caractères ({ $got }) : la QR-facture n'en admet pas davantage.",
				{ max: NAME_MAX, got: length },
			);
			return;
		}
		nameSubmitting = true;
		nameError = '';
		nameConflict = null;
		const seq = nextSeq();
		try {
			const updated = await updateCompanyName({ name: trimmed, version: nameVersion });
			closeNameEdit();
			adoptCompany(updated, seq);
			notifySuccess(msg('settings-company-name-saved', 'Nom de la société enregistré'));
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					const r = await reloadAfterConflict(
						nameBase,
						{ name: nameValue },
						NAME_FIELDS,
						nameValuesOf,
						NAME_NORMALIZERS,
					);
					if (r.status === 'reload-failed') {
						nameConflict = null;
						nameError = msg(
							'settings-company-name-conflict-reload-failed',
							'Conflit de version et rechargement impossible — rechargez la page.',
						);
					} else if (r.conflict.kind === 'already-saved') {
						nameBase = r.base;
						closeNameEdit();
						notifySuccess(alreadySavedMessage());
					} else {
						nameBase = r.base;
						nameVersion = r.version;
						nameValue = r.conflict.input.name;
						nameConflict = r.notice;
						if (!r.notice) {
							nameError = msg(
								'settings-company-name-conflict',
								'Conflit de version — les données ont été rechargées, réessayez.',
							);
						}
					}
				} else {
					// 400 : le message du serveur (longueur, caractère refusé), saisie conservée.
					nameError = err.message;
				}
			} else {
				nameError = msg('common-error', 'Erreur inattendue');
			}
		} finally {
			nameSubmitting = false;
		}
	}

	// Story 96-6 (#1959) — le numéro IDE de la société, facultatif, imprimé sur les documents.
	// Édition inline sur le patron du nom ci-dessus, sans ses deux refus locaux : le serveur seul
	// juge la forme et la clé de contrôle (suffixe MWST/TVA/IVA toléré), et son message s'affiche
	// tel quel ; la saisie reste. Le champ vidé envoie `null` : c'est l'effacement. Pas de
	// `maxlength`, comme les autres blocs.
	let ideEditing = $state(false);
	let ideValue = $state('');
	let ideSubmitting = $state(false);
	let ideError = $state('');
	let ideBase = $state<Record<(typeof IDE_FIELDS)[number], string>>({ ideNumber: '' });
	let ideVersion = $state(0);
	let ideConflict = $state<CompanyConflictNoticeState | null>(null);

	function startIdeEdit() {
		if (data) {
			ideBase = ideValuesOf(data.company);
			ideVersion = data.company.version;
		}
		ideValue = ideBase.ideNumber;
		ideError = '';
		ideConflict = null;
		ideEditing = true;
	}

	function closeIdeEdit() {
		ideEditing = false;
		ideError = '';
		ideConflict = null;
	}

	async function saveIde() {
		if (!data) return;
		ideSubmitting = true;
		ideError = '';
		ideConflict = null;
		const seq = nextSeq();
		try {
			// Champ vidé = effacement : la ligne IDE disparaît des documents produits ensuite.
			const updated = await updateCompanyIde({ ideNumber: ideValue.trim() || null, version: ideVersion });
			closeIdeEdit();
			adoptCompany(updated, seq);
			notifySuccess(msg('settings-company-ide-saved', 'Numéro IDE de la société enregistré'));
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					const r = await reloadAfterConflict(
						ideBase,
						{ ideNumber: ideValue },
						IDE_FIELDS,
						ideValuesOf,
						IDE_NORMALIZERS,
					);
					if (r.status === 'reload-failed') {
						ideConflict = null;
						ideError = msg(
							'settings-company-ide-conflict-reload-failed',
							'Conflit de version et rechargement impossible — rechargez la page.',
						);
					} else if (r.conflict.kind === 'already-saved') {
						ideBase = r.base;
						closeIdeEdit();
						notifySuccess(alreadySavedMessage());
					} else {
						ideBase = r.base;
						ideVersion = r.version;
						ideValue = r.conflict.input.ideNumber;
						ideConflict = r.notice;
						if (!r.notice) {
							ideError = msg(
								'settings-company-ide-conflict',
								'Conflit de version — les données ont été rechargées, réessayez.',
							);
						}
					}
				} else {
					// 400 : le message du serveur (forme, clé de contrôle), saisie conservée.
					ideError = err.message;
				}
			} else {
				ideError = msg('common-error', 'Erreur inattendue');
			}
		} finally {
			ideSubmitting = false;
		}
	}

	// Story 16-3a (#151) — téléphone et site web, rendus sur le PDF de facture.
	// Édition inline sur le patron exact de l'e-mail ci-dessus : c'est le SEUL
	// chemin de saisie pour une instance déjà installée, l'onboarding ne se
	// rejouant pas.
	let contactEditing = $state(false);
	let phoneValue = $state('');
	let websiteValue = $state('');
	let contactSubmitting = $state(false);
	let contactError = $state('');
	let contactBase = $state<Record<(typeof CONTACT_FIELDS)[number], string>>({ phone: '', website: '' });
	let contactVersion = $state(0);
	let contactConflict = $state<CompanyConflictNoticeState | null>(null);

	function startContactEdit() {
		if (data) {
			contactBase = contactValuesOf(data.company);
			contactVersion = data.company.version;
		}
		phoneValue = contactBase.phone;
		websiteValue = contactBase.website;
		contactError = '';
		contactConflict = null;
		contactEditing = true;
	}

	function closeContactEdit() {
		contactEditing = false;
		contactError = '';
		contactConflict = null;
	}

	async function saveContactDetails() {
		if (!data) return;
		contactSubmitting = true;
		contactError = '';
		contactConflict = null;
		const seq = nextSeq();
		try {
			// Champ vidé = effacement : la ligne disparaît du PDF (D2).
			const updated = await updateCompanyContactDetails({
				phone: phoneValue.trim() || null,
				website: websiteValue.trim() || null,
				version: contactVersion,
			});
			closeContactEdit();
			adoptCompany(updated, seq);
			notifySuccess(msg('settings-company-contact-saved', 'Coordonnées enregistrées'));
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					// ⚠️ Clés DÉDIÉES au bloc coordonnées, et non celles du bloc
					// e-mail : les deux libellés sont génériques aujourd'hui, mais
					// les partager ferait s'afficher ici toute reformulation
					// destinée au contexte e-mail, sans qu'aucun test ne le voie.
					// (Passe 6 de revue.) L'avis de valeurs, lui, est commun à tous les
					// blocs : il nomme le champ (Story 34-6, C-e343-7).
					const r = await reloadAfterConflict(
						contactBase,
						{ phone: phoneValue, website: websiteValue },
						CONTACT_FIELDS,
						contactValuesOf,
					);
					if (r.status === 'reload-failed') {
						contactConflict = null;
						contactError = msg(
							'settings-company-contact-conflict-reload-failed',
							'Conflit de version et rechargement impossible — rechargez la page.',
						);
					} else if (r.conflict.kind === 'already-saved') {
						contactBase = r.base;
						closeContactEdit();
						notifySuccess(alreadySavedMessage());
					} else {
						contactBase = r.base;
						contactVersion = r.version;
						phoneValue = r.conflict.input.phone;
						websiteValue = r.conflict.input.website;
						contactConflict = r.notice;
						if (!r.notice) {
							contactError = msg(
								'settings-company-contact-conflict',
								'Conflit de version — les données ont été rechargées, réessayez.',
							);
						}
					}
				} else {
					contactError = err.message;
				}
			} else {
				contactError = msg('common-error', 'Erreur inattendue');
			}
		} finally {
			contactSubmitting = false;
		}
	}

	// Story 33-5 (#909) — corriger l'adresse après l'assistant, sur le patron des
	// deux éditions ci-dessus. Le pays est un champ libre (Story 48-13, #1243 : sans
	// `maxlength`) ; le serveur juge la forme (deux lettres) et le code, l'écran
	// affiche son message et garde la saisie.
	/** Adresse vide d'une édition pas encore ouverte : le pays par défaut du serveur. */
	function emptyAddress(): Record<(typeof ADDRESS_FIELDS)[number], string> {
		return { street: '', building: '', postalCode: '', city: '', country: 'CH' };
	}
	let addressEditing = $state(false);
	let addressForm = $state(emptyAddress());
	let addressSubmitting = $state(false);
	let addressError = $state('');
	let addressBase = $state(emptyAddress());
	let addressVersion = $state(0);
	let addressConflict = $state<CompanyConflictNoticeState | null>(null);

	function startAddressEdit() {
		if (data) {
			addressBase = addressValuesOf(data.company);
			addressVersion = data.company.version;
		}
		addressForm = { ...addressBase };
		addressError = '';
		addressConflict = null;
		addressEditing = true;
	}

	function closeAddressEdit() {
		addressEditing = false;
		addressError = '';
		addressConflict = null;
	}

	async function saveAddress() {
		if (!data) return;
		addressSubmitting = true;
		addressError = '';
		addressConflict = null;
		const seq = nextSeq();
		try {
			const updated = await updateCompanyAddress({
				address: { ...addressForm },
				version: addressVersion,
			});
			closeAddressEdit();
			adoptCompany(updated, seq);
			notifySuccess(msg('settings-company-address-saved', 'Adresse de la société enregistrée'));
		} catch (err) {
			if (isApiError(err)) {
				if (err.code === 'OPTIMISTIC_LOCK_CONFLICT') {
					const r = await reloadAfterConflict(
						addressBase,
						{ ...addressForm },
						ADDRESS_FIELDS,
						addressValuesOf,
						ADDRESS_NORMALIZERS,
					);
					if (r.status === 'reload-failed') {
						addressConflict = null;
						addressError = msg(
							'settings-company-address-conflict-reload-failed',
							'Conflit de version et rechargement impossible — rechargez la page.',
						);
					} else if (r.conflict.kind === 'already-saved') {
						addressBase = r.base;
						closeAddressEdit();
						notifySuccess(alreadySavedMessage());
					} else {
						addressBase = r.base;
						addressVersion = r.version;
						addressForm = { ...r.conflict.input };
						addressConflict = r.notice;
						if (!r.notice) {
							addressError = msg(
								'settings-company-address-conflict',
								'Conflit de version — les données ont été rechargées, réessayez.',
							);
						}
					}
				} else {
					addressError = err.message;
				}
			} else {
				addressError = msg('common-error', 'Erreur inattendue');
			}
		} finally {
			addressSubmitting = false;
		}
	}

	// Story 105-5 (#2126, charte TA7) : texte de l'avis de lecture, '' si aucune erreur. Tout rejet est un avis,
	// 404 compris (le serveur ne rend jamais 404 ici : une société absente est une erreur interne). Pas de
	// jeton : un seul déclencheur (le montage), et *Réessayer* disparaît sous le chargement dès le clic.
	let loadError = $state('');

	async function loadCompany(): Promise<void> {
		loadError = '';
		loading = true;
		try {
			data = await fetchCompanyCurrent();
			companyIdentity.set(data.company);
		} catch (err) {
			loadError = errorMessageOf(
				err,
				msg('settings-company-load-error', "Les paramètres de l'organisation n'ont pas pu être chargés.")
			);
		} finally {
			loading = false;
		}
	}

	onMount(loadCompany);


	/**
	 * Libellé traduit du type d'organisation.
	 *
	 * ⚠️ **C'était le seul défaut ACTIF des huit sites de la story 23-3b, et le plus
	 * embarrassant à l'usage** : l'utilisateur choisit son type d'organisation en langue
	 * localisée pendant l'onboarding — « Indépendant », « PME » —, puis retrouvait ici le
	 * **code brut du backend** (`Independant`, `Association`, `Pme`), dans **toutes** les
	 * langues, français compris.
	 *
	 * ⚠️ **La valeur affichée n'appelait AUCUNE fonction** — `{data.company.orgType}` — ce qui
	 * la place hors de portée de la garde `i18n-libelle-en-dur.test.ts` : il n'y avait ni
	 * fonction ni littéral, le défaut était l'*absence* d'appel. Corrigé à la main.
	 *
	 * ⚠️ **Les clés `onboarding-org-*` existent déjà et sont câblées côté onboarding : on les
	 * RÉUTILISE.** En créer de neuves aurait fait dire deux choses au même terme selon
	 * l'écran. Le repli sur la valeur brute couvre le déploiement mixte — un backend plus
	 * récent peut renvoyer un type que ce bundle ne connaît pas, et mieux vaut le code que
	 * rien. Les trois valeurs viennent de `chart_of_accounts/mod.rs:215`.
	 */
	function orgTypeLabel(orgType: string): string {
		// ⚠️ `?? ''` par défense en profondeur : la colonne porte `NOT NULL` et une contrainte
		// `CHECK`, donc le cas n'est pas atteignable en base saine — mais sans cette garde, un
		// `null` transformerait un affichage vide en EXCEPTION de rendu. Le correctif ne doit
		// pas aggraver le mode d'échec qu'il corrige. (Passe 1 de revue.)
		switch ((orgType ?? '').toLowerCase()) {
			case 'independant':
				return msg('onboarding-org-independant', 'Indépendant');
			case 'association':
				return msg('onboarding-org-association', 'Association');
			case 'pme':
				return msg('onboarding-org-pme', 'PME');
			default:
				return orgType;
		}
	}

	// --- Story 24-4c (#380) : le verrou de période ---
	// Dernière borne SAISISSABLE : la veille. ⚠️ Confort de saisie seulement —
	// le refus qui fait autorité est celui du serveur (`booksLockBoundNotPast`),
	// et il est testé sans passer par l'écran. Sans ce `max`, le formulaire
	// proposait une date que le serveur refuse, sur le geste même que la garde
	// existe pour rattraper.
	// Story 35-5a (#907) : la veille du jour **de Zurich**, le jour même que juge le
	// serveur — à 00 h 30 le 11 mars, le 10 mars (la veille UTC aurait rendu le 9),
	// quel que soit le fuseau du poste (revue P1, E1 : la veille du jour du poste
	// proposait, sur un poste à l'est de Zurich, une borne refusée).
	//
	// Story 110-7 (#1129) : la borne se RELIT à l'entrée dans chacun des deux champs de date
	// (`onfocus`, comme `freezeToday` du gel de compte) : une page ouverte avant minuit ne
	// garde pas la veille d'hier. Pas de recalcul à l'envoi (aucune comparaison à `max` n'y a
	// lieu) ni de minuterie ; une borne périmée est plus restrictive que celle du serveur,
	// jamais plus permissive. Angle mort assumé : un champ qui garde le focus de 23 h 59 à
	// minuit passé garde la borne de la veille jusqu'à sa sortie.
	let maxLockDate = $state(dayBefore(todayInZurich()));
	function refreshMaxLockDate() {
		maxLockDate = dayBefore(todayInZurich());
	}

	let lockThrough = $state('');
	let unlockThrough = $state('');
	let unlockMotif = $state('');
	let lockBusy = $state(false);
	let lockError = $state<string | null>(null);
	let showUnlock = $state(false);

	async function submitLock() {
		if (!lockThrough || lockBusy) return;
		lockBusy = true;
		lockError = null;
		const seq = nextSeq();
		try {
			const updated = await lockBooks(lockThrough);
			// Revue P2 (E2-3) : la société rendue est la plus récente ; les éditions ouvertes
			// inchangées l'adoptent, comme après tout succès (C-e346-10). Revue P3 : à version
			// égale, la séquence de départ ordonne (C-e346-11).
			adoptCompany(updated, seq);
			lockThrough = '';
		} catch (e) {
			lockError = errorMessageOf(e);
		} finally {
			lockBusy = false;
		}
	}

	async function submitUnlock() {
		if (lockBusy) return;
		// ⛔ Le motif est obligatoire côté SERVEUR ; ce contrôle n'est qu'un
		// confort. Déverrouiller défait une garantie — c'est le seul geste des
		// deux qui doive coûter.
		if (!unlockMotif.trim()) {
			lockError = msg('settings-books-lock-motif-required', 'Un motif est obligatoire pour déverrouiller.');
			return;
		}
		lockBusy = true;
		lockError = null;
		const seq = nextSeq();
		try {
			const updated = await releaseBooksLock(unlockThrough || null, unlockMotif);
			adoptCompany(updated, seq);
			unlockThrough = '';
			unlockMotif = '';
			showUnlock = false;
		} catch (e) {
			lockError = errorMessageOf(e);
		} finally {
			lockBusy = false;
		}
	}

	/**
	 * Story 56-4 (AC-9, D12) — la page porte l'icône « Grand livre » des comptes de change (section des
	 * devises) : une saisie non enregistrée, dans n'importe quelle section, retient tout départ par le
	 * dialogue de confirmation. Chaque section garde sur sa propre référence :
	 * - un bloc de la société **en édition** (nom, IDE, courriel, contact, adresse), sur la base qu'il tient déjà
	 *   (`*Base`, relevée à l'ouverture et reprise après un 409), comparée par `sameBlockValues` ; fermer ou
	 *   enregistrer le bloc lève sa garde ;
	 * - le verrou des livres, dont les champs commencent vides : « modifié » veut dire « non vide », pour les
	 *   seuls champs visibles (la date du verrou, et la date et le motif du déverrouillage quand leur panneau
	 *   est ouvert) ; la pose et la levée réussies vident leurs champs ;
	 * - la section des devises et la durée de session gardent chacune dans leur composant.
	 */
	function companyBlocksDirty(): boolean {
		return (
			(nameEditing && !sameBlockValues(nameBase, { name: nameValue }, NAME_FIELDS, NAME_NORMALIZERS)) ||
			(ideEditing &&
				!sameBlockValues(ideBase, { ideNumber: ideValue }, IDE_FIELDS, IDE_NORMALIZERS)) ||
			(emailEditing && !sameBlockValues(emailBase, { email: emailValue }, EMAIL_FIELDS)) ||
			(contactEditing &&
				!sameBlockValues(contactBase, { phone: phoneValue, website: websiteValue }, CONTACT_FIELDS)) ||
			(addressEditing && !sameBlockValues(addressBase, addressForm, ADDRESS_FIELDS, ADDRESS_NORMALIZERS))
		);
	}
	function booksLockDirty(): boolean {
		return lockThrough !== '' || (showUnlock && (unlockThrough !== '' || unlockMotif !== ''));
	}
	guardUnsavedChanges({ isDirty: () => companyBlocksDirty() || booksLockDirty() });

	// Story 110-7 (#991, #997, #1011) — l'avis tel qu'il se MONTRE pour la saisie courante : une ligne
	// reste affichée tant qu'elle est vraie (`visibleNotice`). L'état d'avis (`*Conflict`) ne change pas ;
	// ce sont ces avis visibles que reçoivent les lignes, l'avis du bloc et les `aria-describedby`.
	let shownNameConflict = $derived(visibleNotice(nameConflict, { name: nameValue }, NAME_NORMALIZERS));
	let shownIdeConflict = $derived(visibleNotice(ideConflict, { ideNumber: ideValue }, IDE_NORMALIZERS));
	let shownEmailConflict = $derived(visibleNotice(emailConflict, { email: emailValue }));
	let shownContactConflict = $derived(visibleNotice(contactConflict, { phone: phoneValue, website: websiteValue }));
	let shownAddressConflict = $derived(visibleNotice(addressConflict, addressForm, ADDRESS_NORMALIZERS));

	/** Le libellé traduit de chaque champ de la société, pour l'annonce de l'avis d'un bloc (#1011). */
	let conflictLabels = $derived<Record<string, string>>({
		name: msg('settings-field-name', 'Nom'),
		ideNumber: msg('settings-field-ide', 'IDE'),
		email: msg('settings-field-company-email', 'E-mail (adresse de réponse)'),
		phone: msg('settings-field-company-phone', 'Téléphone'),
		website: msg('settings-field-company-website', 'Site web'),
		street: msg('field-street', 'Rue'),
		building: msg('field-building', 'N°'),
		postalCode: msg('field-postal-code', 'NPA'),
		city: msg('field-city', 'Localité'),
		country: msg('field-country', 'Pays'),
	});

</script>

<svelte:head>
	<title>{msg('settings-title', 'Paramètres')} - Kesh</title>
</svelte:head>

<h1 class="mb-6 text-2xl font-semibold text-text">
	{msg('settings-title', 'Paramètres')}
</h1>

{#if loading}
	<p class="text-text-muted">{msg('common-loading', 'Chargement…')}</p>
{:else if loadError}
	<Notice tone="erreur" data-testid="settings-company-load-error">
		{loadError}
		{#snippet action()}
			<Button variant="outline" size="sm" data-testid="settings-company-retry" onclick={() => loadCompany()}>
				{msg('settings-company-retry', 'Réessayer')}
			</Button>
		{/snippet}
	</Notice>
{:else if data}
	<div class="flex flex-col gap-6">
		<!-- Section Organisation -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="mb-4 text-lg font-semibold">{msg('settings-org-title', 'Organisation')}</h2>
			<dl class="grid grid-cols-2 gap-x-6 gap-y-3 text-sm">
				<!-- Story v0190-nom-societe (#1097) : le nom se corrige ici (administrateurs). -->
				<div class={nameEditing ? 'col-span-2' : ''}>
					<dt id="settings-field-name-label" class="font-medium text-text-muted">{msg('settings-field-name', 'Nom')}</dt>
					{#if nameEditing}
						<dd class="mt-1 flex max-w-md items-start gap-2">
							<div class="flex-1">
								<Input
									bind:value={nameValue}
									readonly={nameSubmitting}
									class={PENDING_FIELD}
									aria-labelledby="settings-field-name-label"
									aria-describedby={describedBy(shownNameConflict, 'settings-company-name-conflict', 'name')}
									data-testid="settings-company-name-input"
								/>
								<CompanyConflictNotice notice={shownNameConflict} testid="settings-company-name-conflict" field="name" />
								{#if nameError}
									<p class="mt-1 text-xs text-destructive" data-testid="settings-company-name-error">
										{nameError}
									</p>
								{/if}
							</div>
							<Button size="sm" onclick={saveName} disabled={nameSubmitting} data-testid="settings-company-name-save">
								{msg('common-save', 'Enregistrer')}
							</Button>
							<Button size="sm" variant="outline" onclick={closeNameEdit} disabled={nameSubmitting}>
								{msg('common-cancel', 'Annuler')}
							</Button>
						</dd>
						<dd class="max-w-md">
							<CompanyConflictNotice notice={shownNameConflict} testid="settings-company-name-conflict" labels={conflictLabels} />
						</dd>
					{:else}
						<dd class="flex items-center gap-3">
							<span data-testid="settings-company-name">{data.company.name}</span>
							{#if isAdmin}
								<Button size="sm" variant="outline" onclick={startNameEdit} data-testid="settings-company-name-edit">
									{msg('common-edit', 'Modifier')}
								</Button>
							{/if}
						</dd>
					{/if}
				</div>
				<div>
					<dt class="font-medium text-text-muted">{msg('settings-field-org-type', 'Type')}</dt>
					<dd>{orgTypeLabel(data.company.orgType)}</dd>
				</div>
				<div class="col-span-2">
					<dt class="font-medium text-text-muted">{msg('settings-field-address', 'Adresse')}</dt>
					<!-- Story 33-5 (#909) : le texte reste affiché pendant l'édition — une société
					     d'avant les composants n'a que lui, et il faut le voir pour le ressaisir. -->
					<dd class="flex items-center gap-3">
						<span class="whitespace-pre-line" data-testid="settings-company-address">{data.company.address}</span>
						{#if isAdmin && !addressEditing}
							<Button size="sm" variant="outline" onclick={startAddressEdit} data-testid="settings-company-address-edit">
								{msg('common-edit', 'Modifier')}
							</Button>
						{/if}
					</dd>
					{#if addressEditing}
						<dd class="mt-2 max-w-md space-y-2">
							<!-- Story 48-13 (#1243, D4) : aucun `maxlength` sur les champs de l'adresse.
							     Il coupait en silence un texte collé, enregistré coupé ; le serveur refuse
							     un champ trop long en nommant le champ et le nombre (`check_lengths`), et
							     la saisie reste. Même règle que le nom (C-v0190c-25). -->
							<div class="grid grid-cols-3 gap-2">
								<div class="col-span-2">
									<label for="company-address-street" class="text-xs text-text-muted">{msg('field-street', 'Rue')}</label>
									<Input id="company-address-street" type="text" bind:value={addressForm.street} readonly={addressSubmitting} class={PENDING_FIELD} aria-describedby={describedBy(shownAddressConflict, 'settings-company-address-conflict', 'street')} data-testid="settings-company-address-street-input" />
									<CompanyConflictNotice notice={shownAddressConflict} testid="settings-company-address-conflict" field="street" />
								</div>
								<div>
									<label for="company-address-building" class="text-xs text-text-muted">{msg('field-building', 'N°')}</label>
									<Input id="company-address-building" type="text" bind:value={addressForm.building} readonly={addressSubmitting} class={PENDING_FIELD} aria-describedby={describedBy(shownAddressConflict, 'settings-company-address-conflict', 'building')} data-testid="settings-company-address-building-input" />
									<CompanyConflictNotice notice={shownAddressConflict} testid="settings-company-address-conflict" field="building" />
								</div>
								<div>
									<label for="company-address-postal-code" class="text-xs text-text-muted">{msg('field-postal-code', 'NPA')}</label>
									<Input id="company-address-postal-code" type="text" bind:value={addressForm.postalCode} readonly={addressSubmitting} class={PENDING_FIELD} aria-describedby={describedBy(shownAddressConflict, 'settings-company-address-conflict', 'postalCode')} data-testid="settings-company-address-postal-code-input" />
									<CompanyConflictNotice notice={shownAddressConflict} testid="settings-company-address-conflict" field="postalCode" />
								</div>
								<div>
									<label for="company-address-city" class="text-xs text-text-muted">{msg('field-city', 'Localité')}</label>
									<Input id="company-address-city" type="text" bind:value={addressForm.city} readonly={addressSubmitting} class={PENDING_FIELD} aria-describedby={describedBy(shownAddressConflict, 'settings-company-address-conflict', 'city')} data-testid="settings-company-address-city-input" />
									<CompanyConflictNotice notice={shownAddressConflict} testid="settings-company-address-conflict" field="city" />
								</div>
								<div>
									<label for="company-address-country" class="text-xs text-text-muted">{msg('field-country', 'Pays')}</label>
									<Input id="company-address-country" type="text" bind:value={addressForm.country} readonly={addressSubmitting} class={PENDING_FIELD} placeholder="CH" aria-describedby={describedBy(shownAddressConflict, 'settings-company-address-conflict', 'country')} data-testid="settings-company-address-country-input" />
									<CompanyConflictNotice notice={shownAddressConflict} testid="settings-company-address-conflict" field="country" />
								</div>
							</div>
							<CompanyConflictNotice notice={shownAddressConflict} testid="settings-company-address-conflict" labels={conflictLabels} />
							{#if addressError}
								<p class="text-xs text-destructive" data-testid="settings-company-address-error">
									{addressError}
								</p>
							{/if}
							<div class="flex gap-2">
								<Button size="sm" onclick={saveAddress} disabled={addressSubmitting} data-testid="settings-company-address-save">
									{msg('common-save', 'Enregistrer')}
								</Button>
								<Button
									size="sm"
									variant="outline"
									onclick={closeAddressEdit}
									disabled={addressSubmitting}
									data-testid="settings-company-address-cancel"
								>
									{msg('common-cancel', 'Annuler')}
								</Button>
							</div>
						</dd>
					{/if}
					{#if data.company.addressCountryKnown === false}
						<dd class="mt-1 text-xs text-warning" data-testid="settings-company-address-country-unknown">
							{msg(
								'settings-company-address-country-unknown',
								'Le code pays « { $code } » de la société n’est pas un code ISO connu : ses QR-factures ne peuvent pas être produites. Un administrateur peut corriger l’adresse ici (CH, FR, DE…).',
								{ code: data.company.addressStructured.country ?? '' },
							)}
						</dd>
					{/if}
					<dd class="mt-1 text-xs text-text-muted">
						{msg(
							'settings-company-address-help',
							'Adresse de l’émetteur et du créancier sur vos factures et leurs QR-factures. NPA et localité obligatoires ; pays en code ISO à deux lettres. Un PDF déjà figé ne change pas.',
						)}
					</dd>
				</div>
				<!-- Story 96-6 (#1959) : le numéro IDE se complète, se corrige et s'efface ici
				     (administrateurs) ; la ligne se montre à tous les rôles, « — » sans numéro. -->
				<div class={ideEditing ? 'col-span-2' : ''}>
					<dt id="settings-field-ide-label" class="font-medium text-text-muted">{msg('settings-field-ide', 'IDE')}</dt>
					{#if ideEditing}
						<dd class="mt-1 flex max-w-md items-start gap-2">
							<div class="flex-1">
								<Input
									bind:value={ideValue}
									readonly={ideSubmitting}
									class={PENDING_FIELD}
									aria-labelledby="settings-field-ide-label"
									aria-describedby={describedBy(shownIdeConflict, 'settings-company-ide-conflict', 'ideNumber')}
									data-testid="settings-company-ide-input"
								/>
								<CompanyConflictNotice notice={shownIdeConflict} testid="settings-company-ide-conflict" field="ideNumber" />
								{#if ideError}
									<p class="mt-1 text-xs text-destructive" data-testid="settings-company-ide-error">
										{ideError}
									</p>
								{/if}
							</div>
							<Button size="sm" onclick={saveIde} disabled={ideSubmitting} data-testid="settings-company-ide-save">
								{msg('common-save', 'Enregistrer')}
							</Button>
							<Button size="sm" variant="outline" onclick={closeIdeEdit} disabled={ideSubmitting}>
								{msg('common-cancel', 'Annuler')}
							</Button>
						</dd>
						<dd class="max-w-md">
							<CompanyConflictNotice notice={shownIdeConflict} testid="settings-company-ide-conflict" labels={conflictLabels} />
						</dd>
					{:else}
						<dd class="flex items-center gap-3">
							<span data-testid="settings-company-ide">{formatIdeNumber(data.company.ideNumber) || '—'}</span>
							{#if isAdmin}
								<Button size="sm" variant="outline" onclick={startIdeEdit} data-testid="settings-company-ide-edit">
									{msg('common-edit', 'Modifier')}
								</Button>
							{/if}
						</dd>
					{/if}
					<dd class="mt-1 text-xs text-text-muted">
						{msg(
							'settings-company-ide-help',
							'Facultatif. S’imprime sur vos documents. Vide = pas de numéro imprimé. Un PDF déjà figé ne change pas.',
						)}
					</dd>
				</div>
				<div>
					<dt class="font-medium text-text-muted">{msg('settings-field-instance-language', 'Langue des documents')}</dt>
					<dd>{data.company.instanceLanguage}</dd>
				</div>
				<!-- Story 20-3b2 : e-mail de contact (Reply-To des factures envoyées). -->
				<div class="col-span-2">
					<dt id="settings-field-company-email-label" class="font-medium text-text-muted">
						{msg('settings-field-company-email', 'E-mail (adresse de réponse)')}
					</dt>
					{#if emailEditing}
						<dd class="mt-1 flex max-w-md items-start gap-2">
							<div class="flex-1">
								<!-- Story 48-15 (#1333) : pas de `maxlength` (il coupait en silence un texte
								     collé) ; le serveur refuse au-delà de 320 caractères et le dit. -->
								<Input
									type="email"
									bind:value={emailValue}
									readonly={emailSubmitting}
									class={PENDING_FIELD}
									aria-labelledby="settings-field-company-email-label"
									aria-describedby={describedBy(shownEmailConflict, 'settings-company-email-conflict', 'email')}
									data-testid="settings-company-email-input"
								/>
								<CompanyConflictNotice notice={shownEmailConflict} testid="settings-company-email-conflict" field="email" />
								{#if emailError}
									<p class="mt-1 text-xs text-destructive" data-testid="settings-company-email-error">
										{emailError}
									</p>
								{/if}
							</div>
							<Button size="sm" onclick={saveEmail} disabled={emailSubmitting} data-testid="settings-company-email-save">
								{msg('common-save', 'Enregistrer')}
							</Button>
							<Button
								size="sm"
								variant="outline"
								onclick={closeEmailEdit}
								disabled={emailSubmitting}
							>
								{msg('common-cancel', 'Annuler')}
							</Button>
						</dd>
						<!-- Revue P2 (B5) : l'avis du bloc sous la ligne entière, non plaqué à la
						     largeur du seul champ. -->
						<dd class="max-w-md">
							<CompanyConflictNotice notice={shownEmailConflict} testid="settings-company-email-conflict" labels={conflictLabels} />
						</dd>
					{:else}
						<dd class="flex items-center gap-3">
							<span data-testid="settings-company-email">{data.company.email ?? '—'}</span>
							{#if isAdmin}
								<Button size="sm" variant="outline" onclick={startEmailEdit} data-testid="settings-company-email-edit">
									{msg('common-edit', 'Modifier')}
								</Button>
							{/if}
						</dd>
					{/if}
					<dd class="mt-1 text-xs text-text-muted">
						{msg(
							'settings-company-email-help',
							"Adresse de réponse (Reply-To) des factures envoyées par e-mail. Vide = pas d'adresse de réponse.",
						)}
					</dd>
				</div>

				<!-- Story 16-3a (#151) : téléphone et site web, rendus sur le PDF. -->
				<div class="col-span-2">
					<dt class="font-medium text-text-muted">
						{msg('settings-field-company-phone', 'Téléphone')} ·
						{msg('settings-field-company-website', 'Site web')}
					</dt>
					{#if contactEditing}
						<dd class="mt-1 max-w-md space-y-2">
							<!-- Story 48-13 (#1243, D4) : ni le téléphone ni le site web ne portent de
							     `maxlength` (il coupait en silence) ; le serveur refuse un texte trop long
							     (`MAX_PHONE_LEN`, `MAX_WEBSITE_LEN`) et la saisie reste. -->
							<Input
								type="text"
								bind:value={phoneValue}
								readonly={contactSubmitting}
								class={PENDING_FIELD}
								placeholder={msg('settings-field-company-phone', 'Téléphone')}
								aria-label={msg('settings-field-company-phone', 'Téléphone')}
								aria-describedby={describedBy(shownContactConflict, 'settings-company-contact-conflict', 'phone')}
								data-testid="settings-company-phone-input"
							/>
							<CompanyConflictNotice notice={shownContactConflict} testid="settings-company-contact-conflict" field="phone" />
							<Input
								type="text"
								bind:value={websiteValue}
								readonly={contactSubmitting}
								class={PENDING_FIELD}
								placeholder={msg('settings-field-company-website', 'Site web')}
								aria-label={msg('settings-field-company-website', 'Site web')}
								aria-describedby={describedBy(shownContactConflict, 'settings-company-contact-conflict', 'website')}
								data-testid="settings-company-website-input"
							/>
							<CompanyConflictNotice notice={shownContactConflict} testid="settings-company-contact-conflict" field="website" />
							<CompanyConflictNotice notice={shownContactConflict} testid="settings-company-contact-conflict" labels={conflictLabels} />
							{#if contactError}
								<p class="text-xs text-destructive" data-testid="settings-company-contact-error">
									{contactError}
								</p>
							{/if}
							<div class="flex gap-2">
								<Button
									size="sm"
									onclick={saveContactDetails}
									disabled={contactSubmitting}
									data-testid="settings-company-contact-save"
								>
									{msg('common-save', 'Enregistrer')}
								</Button>
								<Button
									size="sm"
									variant="outline"
									onclick={closeContactEdit}
									disabled={contactSubmitting}
								>
									{msg('common-cancel', 'Annuler')}
								</Button>
							</div>
						</dd>
					{:else}
						<dd class="flex items-center gap-3">
							<span data-testid="settings-company-phone">{data.company.phone ?? '—'}</span>
							<span data-testid="settings-company-website">{data.company.website ?? '—'}</span>
							{#if isAdmin}
								<Button
									size="sm"
									variant="outline"
									onclick={startContactEdit}
									data-testid="settings-company-contact-edit"
								>
									{msg('common-edit', 'Modifier')}
								</Button>
							{/if}
						</dd>
					{/if}
					<dd class="mt-1 text-xs text-text-muted">
						{msg(
							'settings-company-phone-help',
							'Numéro de téléphone affiché sur vos factures. Vide = ligne omise.',
						)}
					</dd>
					<dd class="mt-1 text-xs text-text-muted">
						{msg(
							'settings-company-website-help',
							'Adresse de votre site, affichée sur vos factures. Vide = ligne omise.',
						)}
					</dd>
				</div>
			</dl>
		</section>

		<Separator />

		<!-- Section Comptabilité -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="mb-4 text-lg font-semibold">{msg('settings-accounting-title', 'Comptabilité')}</h2>
			<dl class="text-sm">
				<dt class="font-medium text-text-muted">{msg('settings-field-accounting-language', 'Langue comptable')}</dt>
				<dd>{data.company.accountingLanguage}</dd>
			</dl>
			<!-- Story 37-1 (AC-7) : comptabilité multi-devises, éditable par l'Administrateur seul. -->
			<CurrencySettingsSection
				company={data.company}
				{isAdmin}
				onSaved={(company) => adoptCompany(company, nextSeq())}
			/>
		</section>

		<Separator />

		<!-- Section Loyers et baux (Story 80-6, AC-12) -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<h2 class="mb-4 text-lg font-semibold">{msg('settings-leases-title', 'Loyers et baux')}</h2>
			<LeasesSettingsSection
				company={data.company}
				{isAdmin}
				onSaved={(company) => adoptCompany(company, nextSeq())}
			/>
		</section>

		<Separator />

		<!-- Section Comptes bancaires -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{msg('settings-bank-title', 'Comptes bancaires')}</h2>
				<Button variant="outline" size="sm" href="/bank-accounts" data-testid="settings-bank-manage-link">
					{msg('settings-bank-manage', 'Gérer dans Administration → Comptes bancaires')}
				</Button>
			</div>
			<p class="mt-2 text-xs text-text-muted">
				{msg(
					'settings-bank-manage-hint',
					'Pour ajouter, modifier, clore ou archiver un compte bancaire, utilisez la page dédiée Administration → Comptes bancaires.',
				)}
			</p>
			{#if data.bankAccounts.length > 0}
				{#each data.bankAccounts as account}
					<div class="mt-3 text-sm">
						<p class="font-medium" data-testid="settings-bank-name-{account.id}">{bankAccountName(account)}</p>
						<!-- Story 34-11a1 (#972) — IBAN, « •••• 1234 » d'une carte, ou rien. -->
						<p class="text-text-muted">{bankAccountFullId(account) ?? ''}</p>
						{#if account.qrIban}
							<p class="text-text-muted">QR-IBAN: {account.qrIban}</p>
						{/if}
					</div>
				{/each}
			{:else}
				<p class="mt-3 text-sm text-text-muted">{msg('settings-no-bank', 'Aucun compte bancaire configuré.')}</p>
			{/if}
		</section>

		<Separator />

		<!-- Section Clés API (Story 17-2b) -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{msg('settings-api-keys-title', 'Clés API')}</h2>
				<Button variant="outline" size="sm" href="/settings/api-keys" data-testid="settings-api-keys-manage-link">
					{msg('settings-api-keys-manage', 'Gérer')}
				</Button>
			</div>
			<p class="mt-2 text-xs text-text-muted">
				{msg(
					'settings-api-keys-hint',
					'Créez des clés d\'accès API pour vos intégrations (IA externe, scripts, logiciels tiers).',
				)}
			</p>
		</section>

		<Separator />

		<!-- Section Utilisateurs -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{msg('settings-users-title', 'Utilisateurs')}</h2>
				<Button variant="outline" size="sm" href="/users">{msg('settings-manage', 'Gérer')}</Button>
			</div>
		</section>

		<Separator />

		<!-- Section Session (Story v0172-session, CR #891) — Administrateur seul :
		     le GET du réglage rend 403 aux autres rôles. -->
		{#if isAdmin}
			<SessionIdleSection />

			<Separator />
		{/if}

		<!-- Section Verrou de période (Story 24-4c, #380) -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm" data-testid="settings-books-lock">
			<h2 class="text-lg font-semibold">{msg('settings-books-lock-title', 'Verrou de période')}</h2>
			<p class="mt-2 text-sm text-text-muted">
				{#if data?.company.booksLockedThrough}
					{msg('settings-books-lock-current', 'Livres verrouillés jusqu\'au { $date } inclus.', {
						date: formatSwissDate(data.company.booksLockedThrough)
					})}
				{:else}
					{msg('settings-books-lock-none', "Aucun verrou : toutes les dates d'un exercice ouvert sont acceptées.")}
				{/if}
			</p>

			{#if lockError}
				<p class="mt-2 text-sm text-destructive" data-testid="books-lock-error">{lockError}</p>
			{/if}

			<div class="mt-4 flex flex-wrap items-end gap-2">
				<div>
					<label for="books-lock-through" class="block text-sm font-medium mb-1">
						{msg('settings-books-lock-set', 'Verrouiller jusqu\'au')}
					</label>
					<Input id="books-lock-through" type="date" max={maxLockDate} onfocus={refreshMaxLockDate} bind:value={lockThrough} />
				</div>
				<Button size="sm" onclick={submitLock} disabled={lockBusy || !lockThrough} data-testid="books-lock-submit">
					{msg('settings-books-lock-set', 'Verrouiller jusqu\'au')}
				</Button>
				{#if data?.company.booksLockedThrough}
					<Button
						size="sm"
						variant="outline"
						onclick={() => (showUnlock = !showUnlock)}
						data-testid="books-lock-release-toggle"
					>
						{msg('settings-books-lock-release', 'Déverrouiller')}
					</Button>
				{/if}
			</div>

			{#if showUnlock}
				<div class="mt-3 flex flex-wrap items-end gap-2 border-t border-border pt-3">
					<div>
						<label for="books-unlock-through" class="block text-sm font-medium mb-1">
							{msg('settings-books-lock-set', 'Verrouiller jusqu\'au')}
						</label>
						<Input id="books-unlock-through" type="date" max={maxLockDate} onfocus={refreshMaxLockDate} bind:value={unlockThrough} />
					</div>
					<div class="grow">
						<label for="books-unlock-motif" class="block text-sm font-medium mb-1">
							{msg('settings-books-lock-motif', 'Motif du déverrouillage')}
						</label>
						<Input id="books-unlock-motif" type="text" bind:value={unlockMotif} />
					</div>
					<Button
						size="sm"
						variant="destructive"
						onclick={submitUnlock}
						disabled={lockBusy}
						data-testid="books-lock-release-submit"
					>
						{msg('settings-books-lock-release', 'Déverrouiller')}
					</Button>
				</div>
			{/if}
		</section>

		<Separator />

		<!-- Section Exercices comptables (Story 3.7) -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{msg('fiscal-year-title', 'Exercices comptables')}</h2>
				<Button variant="outline" size="sm" href="/settings/fiscal-years">{msg('settings-manage', 'Gérer')}</Button>
			</div>
			<p class="mt-2 text-sm text-text-muted">
				{msg('settings-fiscal-years-link', "Créez, renommez ou clôturez les exercices comptables de votre entreprise.")}
			</p>
		</section>

		<Separator />

		{#if data.company.multiCurrencyEnabled}
			<!-- Section Cours de change (Story 37-2, AC-6) — visible en multi-devises seulement -->
			<section class="rounded-lg border border-border bg-white p-6 shadow-sm" data-testid="settings-exchange-rates">
				<div class="flex items-center justify-between">
					<h2 class="text-lg font-semibold">{msg('exchange-rates-title', 'Cours de change')}</h2>
					<Button
						variant="outline"
						size="sm"
						href="/settings/exchange-rates"
						data-testid="settings-exchange-rates-manage-link"
					>{msg('settings-manage', 'Gérer')}</Button>
				</div>
				<p class="mt-2 text-sm text-text-muted">
					{msg(
						'exchange-rates-settings-card',
						'Cours mensuels AFC et cours journaliers de chaque exercice multi-devises : cours retenus par la société, récupération et corrections.',
					)}
				</p>
			</section>

			<Separator />
		{/if}

		<!-- Section Taux de TVA (Story 11-1, Administrateur) -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{msg('vat-rates-title', 'Taux de TVA')}</h2>
				<Button variant="outline" size="sm" href="/settings/vat-rates" data-testid="settings-vat-rates-manage-link">{msg('settings-manage', 'Gérer')}</Button>
			</div>
			<p class="mt-2 text-sm text-text-muted">
				{msg('settings-vat-rates-link', "Configurez les taux de TVA et leurs dates de validité (changements de taux gérés dans le temps).")}
			</p>
		</section>

		<Separator />

		<!-- Section Codes TVA (Story tva1-1b, #394) — Administrateur seul : contrairement à la
		     carte des taux, elle n'est pas montrée aux autres rôles (C-1-14). -->
		{#if isAdmin}
			<section class="rounded-lg border border-border bg-surface p-6 shadow-sm">
				<div class="flex items-center justify-between">
					<h2 class="text-lg font-semibold">{msg('vat-codes-title', 'Codes TVA')}</h2>
					<Button variant="outline" size="sm" href="/settings/vat-codes" data-testid="settings-vat-codes-manage-link">{msg('settings-manage', 'Gérer')}</Button>
				</div>
				<p class="mt-2 text-sm text-text-muted">
					{msg('vat-codes-settings-card', 'Les codes TVA disent ce qu’est chaque opération pour le décompte (ventes, impôt préalable, exonérations, hors champ) ; installez ici le jeu suisse.')}
				</p>
			</section>

			<Separator />
		{/if}

		<!-- Section TVA (Story tva1-3, Administrateur) : assujettissement et réglages par année -->
		<section class="rounded-lg border border-border bg-surface p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{msg('vat-settings-card-title', 'TVA')}</h2>
				<Button variant="outline" size="sm" href="/settings/vat" data-testid="settings-vat-settings-manage-link">{msg('settings-manage', 'Gérer')}</Button>
			</div>
			<p class="mt-2 text-sm text-text-muted">
				{msg('vat-settings-card', "Assujettissement daté au jour et réglage de chaque année civile : méthode, périodicité, convenu ou reçu, conventions de saisie.")}
			</p>
		</section>

		<Separator />

		<!-- Section Modèles d'e-mail (Story 20-2, Administrateur) -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{msg('email-templates-title', "Modèles d'e-mail")}</h2>
				<Button variant="outline" size="sm" href="/settings/email-templates" data-testid="settings-email-templates-manage-link">{msg('settings-manage', 'Gérer')}</Button>
			</div>
			<p class="mt-2 text-sm text-text-muted">
				{msg('settings-email-templates-link', "Personnalisez le contenu des e-mails envoyés à vos clients (objet et corps, par langue).")}
			</p>
		</section>

		<Separator />

		<!-- Section E-mail d'essai (Story 66-1b, #1771) — Administrateur seul : la route
		     rend 403 aux autres rôles. -->
		{#if isAdmin}
			<EmailTestSection
				defaultEmail={data.company.email}
				defaultLanguage={data.company.instanceLanguage}
			/>

			<Separator />
		{/if}

		<!-- Section Rappels débiteurs (Story 21-4, Administrateur) -->
		<section class="rounded-lg border border-border bg-white p-6 shadow-sm">
			<div class="flex items-center justify-between">
				<h2 class="text-lg font-semibold">{msg('dunning-title', 'Rappels débiteurs')}</h2>
				<Button variant="outline" size="sm" href="/settings/dunning" data-testid="settings-dunning-manage-link">{msg('settings-manage', 'Gérer')}</Button>
			</div>
			<p class="mt-2 text-sm text-text-muted">
				{msg('settings-dunning-link', 'Configurez les niveaux de rappel (délais et frais), la période de grâce, et personnalisez les textes d’e-mail de rappel par niveau.')}
			</p>
		</section>
	</div>
{/if}
