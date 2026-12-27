/**
 * Un contact dont la création n'a pas eu de réponse — Story 118-3 (#1358).
 *
 * Quand la réponse d'un `createContact` se perd, le contact est peut-être enregistré. Les deux
 * écrans qui créent un contact (le carnet d'adresses et le panneau « Nouveau fournisseur » d'une
 * facture fournisseur) avertissent, relisent les derniers contacts créés et montrent celui qui
 * porte le même nom. **Signaler, jamais bloquer** : Kesh ne fusionne rien, ne choisit rien et
 * n'interdit pas de recréer.
 */

import { errorMessageOf } from '$lib/shared/utils/error-message';
import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
import { notifyError } from '$lib/shared/utils/notify';
import { listContacts } from './contacts.api';
import type { ContactResponse, ContactType, CreateContactRequest } from './contacts.types';

/** Combien de contacts, parmi les derniers créés, sont relus (la règle est au manuel). */
const DERNIERS_CREES = 20;

/** Le nom d'un contact tel qu'il a été envoyé à la création. */
export type NomEnvoye = Pick<CreateContactRequest, 'name' | 'firstName' | 'lastName'>;

/** Ce qui restreint la recherche : le panneau d'une facture ne veut que des fournisseurs. */
export type FiltreDeRecherche = { isSupplier?: boolean };

/**
 * Cherche, parmi les vingt derniers contacts créés et actifs, celui qui a le même type et le même
 * nom que l'envoi ; `null` si aucun. De plusieurs homonymes, rend le plus récent.
 *
 * Un homonyme ancien répond aussi : la date de création départage, à l'utilisateur. Pour une
 * personne, le prénom et le nom se comparent, jamais `name` : le serveur le recompose lui-même et
 * ignore celui de la requête. Lève l'erreur de la lecture.
 */
export async function chercherContactCree(
	type: ContactType,
	nom: NomEnvoye,
	filtre: FiltreDeRecherche = {}
): Promise<ContactResponse | null> {
	// Sans rejeu : l'écran traite l'échec, et *Relire* resterait sinon inactif près de trois minutes.
	const { items } = await listContacts(
		{
			...filtre,
			limit: DERNIERS_CREES,
			sortBy: 'CreatedAt',
			sortDirection: 'Desc',
			includeArchived: false
		},
		{ retry: false }
	);
	// Le serveur compose les accents (NFC) avant d'enregistrer (#1411) : un nom collé d'un Mac
	// part décomposé, et la comparaison se fait sous la même forme des deux côtés.
	const meme = (enregistre: string | null | undefined, envoye: string | null | undefined) =>
		enregistre?.normalize('NFC') === envoye?.normalize('NFC');
	const memeNom = (c: ContactResponse) =>
		type === 'Personne'
			? meme(c.firstName, nom.firstName) && meme(c.lastName, nom.lastName)
			: meme(c.name, nom.name);
	return items.find((c) => c.contactType === type && memeNom(c)) ?? null;
}

/**
 * La réponse d'une création se perd alors que son formulaire n'est plus à l'écran (fermé, remplacé
 * par un autre, page quittée) : un message durable nomme le contact, sans dire que la création a
 * échoué. Il ne renvoie pas à *Relire*, que seul l'avis du formulaire porte.
 */
export function annoncerCreationInconnue(envoye: NomEnvoye & { contactType: ContactType }): void {
	const name =
		envoye.contactType === 'Personne' ? `${envoye.firstName} ${envoye.lastName}` : envoye.name;
	notifyError(
		i18nMsg(
			'common-contact-create-unknown-elsewhere',
			'Kesh n’a pas confirmé la création de « { $name } » : ce contact a peut-être été créé. Attendez une minute, puis vérifiez dans le carnet d’adresses avant de le créer de nouveau.',
			{ name }
		)
	);
}

/**
 * L'état de l'avis d'une création sans réponse : ce que l'écran montre, et ses relectures.
 *
 * La première relecture part seule et se tait si elle échoue (l'avis invite déjà à *Relire*) ; un
 * échec de *Relire* s'annonce, faute de quoi il laisserait croire que le contact n'existe pas.
 */
export class CreationInconnue {
	/** Vrai tant que l'avis se montre. */
	visible = $state(false);
	/** Le contact retrouvé, ou `null`. */
	trouve = $state.raw<ContactResponse | null>(null);
	/** Une relecture est en cours. */
	lecture = $state(false);

	#envoye: { type: ContactType; nom: NomEnvoye } | null = null;
	#filtre: FiltreDeRecherche;
	/** Une relecture dépassée (nouvel envoi, fermeture) ne s'applique pas et ne dit rien. */
	#seq = 0;

	constructor(filtre: FiltreDeRecherche = {}) {
		this.#filtre = filtre;
	}

	/** La réponse de cet envoi s'est perdue : montre l'avis, puis cherche le contact. */
	signaler(envoye: NomEnvoye & { contactType: ContactType }): void {
		this.#envoye = {
			type: envoye.contactType,
			nom: { name: envoye.name, firstName: envoye.firstName, lastName: envoye.lastName }
		};
		this.visible = true;
		this.trouve = null;
		void this.#chercher(false);
	}

	/** Le bouton *Relire*. */
	relire(): Promise<void> {
		return this.#chercher(true);
	}

	/** Création réussie, formulaire fermé ou remplacé : plus d'avis. */
	effacer(): void {
		this.#seq++;
		this.#envoye = null;
		this.visible = false;
		this.trouve = null;
		this.lecture = false;
	}

	async #chercher(parGeste: boolean): Promise<void> {
		if (!this.#envoye) return;
		const { type, nom } = this.#envoye;
		const seq = ++this.#seq;
		this.lecture = true;
		try {
			const trouve = await chercherContactCree(type, nom, this.#filtre);
			if (seq === this.#seq) this.trouve = trouve;
		} catch (err) {
			if (seq !== this.#seq) return;
			if (parGeste) notifyError(errorMessageOf(err));
			else console.error('[création inconnue] première relecture en échec', err);
		} finally {
			if (seq === this.#seq) this.lecture = false;
		}
	}
}
