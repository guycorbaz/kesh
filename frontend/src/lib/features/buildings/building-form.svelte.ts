/**
 * L'envoi d'un formulaire d'immeuble ou d'objet (Story 80-4c) : la même suite pour la fenêtre et pour
 * le panneau. Contrôle de l'écran, appel, puis chaque refus à sa place : sous un champ, dans l'avis du
 * formulaire (avec *Recharger* sur un conflit de version), ou rendu à la page.
 */

import { isApiError } from '$lib/shared/utils/api-error';
import { errorMessageOf } from '$lib/shared/utils/error-message';
import { isUnknownOutcome } from '$lib/shared/utils/unknown-outcome';
import { focusFirstInvalid } from '$lib/components/ui/form-field';
import {
	buildingRefusalPlace,
	clientErrorTexts,
	unknownOutcomeText,
	type BuildingClientError
} from './building-helpers';

export class BuildingFormSubmit {
	/** Les messages par champ. */
	errors = $state<Record<string, string>>({});
	/** L'avis du formulaire ; `reload` y propose *Recharger*. */
	alert = $state<{ message: string; reload: boolean } | null>(null);
	submitting = $state(false);

	/** L'erreur d'un champ s'efface dès que sa valeur change. */
	clear(champ: string) {
		if (champ in this.errors) {
			const { [champ]: _, ...reste } = this.errors;
			this.errors = reste;
		}
	}

	reset() {
		this.errors = {};
		this.alert = null;
	}

	/**
	 * `reread` relit ce qui est derrière le formulaire, sans toucher la saisie ; `gone` : l'immeuble ou
	 * l'objet a disparu, la page prend la suite.
	 */
	async run<T>(o: {
		form: HTMLElement | null;
		erreurs: Record<string, BuildingClientError>;
		envoi: () => Promise<T>;
		saved: (reponse: T) => void | Promise<void>;
		reread: () => void;
		gone: () => void;
	}): Promise<void> {
		if (this.submitting) return;
		this.reset();
		if (Object.keys(o.erreurs).length > 0) {
			this.errors = clientErrorTexts(o.erreurs);
			void focusFirstInvalid(o.form);
			return;
		}
		this.submitting = true;
		try {
			let reponse: T;
			try {
				reponse = await o.envoi();
			} catch (err) {
				this.#refus(err, o);
				return;
			}
			await o.saved(reponse);
		} finally {
			this.submitting = false;
		}
	}

	#refus(err: unknown, o: { form: HTMLElement | null; reread: () => void; gone: () => void }) {
		if (isUnknownOutcome(err)) {
			this.alert = { message: unknownOutcomeText(), reload: false };
			o.reread();
			return;
		}
		const message = errorMessageOf(err);
		const place = isApiError(err) ? buildingRefusalPlace(err.code, err.details) : { kind: 'general' as const };
		if (place.kind === 'field') {
			this.errors = { [place.key]: message };
			void focusFirstInvalid(o.form);
			return;
		}
		if (place.kind === 'notFound') {
			o.gone();
			return;
		}
		this.alert = { message, reload: place.kind === 'conflict' };
		if (place.kind === 'reread') o.reread();
	}
}
