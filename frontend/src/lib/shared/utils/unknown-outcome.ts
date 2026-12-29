/**
 * Issue inconnue d'une opération longue — module partagé.
 *
 * Extrait d'`AdminRestorePanel.svelte` (Story 31-1b, AC18b) par la Story 32-1b
 * (#711 E-7, AC-b2), qui l'emploie aussi pour « Sauvegarder maintenant » : une
 * seule règle pour dire « la réponse n'est pas parvenue » (règle DRY).
 *
 * Importe `isApiError` de `./api-error`, **non** d'`./api-client` : dix-huit
 * fichiers de test simulent `$lib/shared/utils/api-client` par une fabrique qui
 * ne fournit presque jamais `isApiError` (cf. l'en-tête d'`api-error.ts`).
 */

import { isApiError } from './api-error';

/**
 * Vrai si l'échec laisse l'issue de l'opération **inconnue** : la réponse n'est
 * pas arrivée (délai du client dépassé, `TIMEOUT` ; connexion coupée,
 * `NETWORK_ERROR` — tous deux `status: 0`) ou un proxy inverse a abandonné
 * l'attente (502, 504 — les routes qui emploient cette règle n'émettent ni l'un ni
 * l'autre ; celles des prestataires bancaires, elles, rendent des 502). Le serveur, lui,
 * peut être allé au bout de l'opération.
 *
 * Faux pour toute erreur qui n'est pas une `ApiError` (l'import s'en tient là) ; qui la traite
 * aussi en issue inconnue, comme la sauvegarde, emploie {@link isUnknownOutcomeOrUnreadable}.
 * Le 503 n'en est pas là où un rejeu est sans danger : la décision sur un
 * envoi MCP porte une version (un rejeu rend 409), une sauvegarde en double ne fait
 * aucun tort. Pour une écriture qu'un rejeu doublerait, voir
 * {@link isSettlementOutcomeUnknown}.
 *
 * Story 118-1 (#2270) — l'**envoi d'un rappel**, seul ou en lot, emploie la règle étroite
 * {@link isUnknownOutcomeOrUnreadable}, une réponse illisible comprise, bien
 * qu'un rejeu envoie un second e-mail : un 503 de Kesh y précède tout envoi, et un 500
 * `SMTP_SEND_FAILED` dit déjà que le message a pu partir. La règle large fermerait la fenêtre,
 * et perdrait le texte retouché, pour un simple refus du serveur d'envoi.
 */
export function isUnknownOutcome(err: unknown): boolean {
	if (!isApiError(err)) return false;
	return (
		err.code === 'TIMEOUT' ||
		err.code === 'NETWORK_ERROR' ||
		err.status === 502 ||
		err.status === 504
	);
}

/**
 * Vrai si l'on ne sait pas ce que le serveur a fait, sa réponse n'ayant pas été **lue** : tout ce que
 * dit {@link isUnknownOutcome}, et tout ce qui n'est pas une `ApiError` (un 200 au corps illisible, une
 * exception). Faux pour toute réponse de Kesh, 500 et 503 compris : c'est ce qui la sépare
 * d'{@link isSettlementOutcomeUnknown}.
 *
 * Story 120-7b (#2294) — la règle de l'envoi d'un rappel, de la décision sur un envoi MCP et de
 * « Sauvegarder maintenant ». Rend un booléen, sans garantir le type : qui lit `err.status` ensuite
 * passe par `isApiError`.
 */
export function isUnknownOutcomeOrUnreadable(err: unknown): boolean {
	return !isApiError(err) || isUnknownOutcome(err);
}

/**
 * Vrai si l'échec d'un **règlement de facture** ne prouve pas qu'il n'a pas été écrit
 * (revue P2 de la 33-6, P2-2) : tout ce que dit {@link isUnknownOutcome}, tout 5xx, et
 * toute erreur qui n'est pas une `ApiError`.
 *
 * Une panne pendant le `COMMIT` remonte en 503 alors que la base a pu le valider. Depuis
 * la Story 34-5 (#951), le POST porte la version de la facture, et le serveur refuse en
 * 409 un envoi à la version d'avant, c'est-à-dire un renvoi **sans relecture**. Après
 * une issue inconnue, l'écran relit : il montre le règlement s'il est passé, et tient la
 * version fraîche. Un clic après cette relecture est donc un nouveau règlement, que le
 * serveur accepte : c'est l'avis d'issue inconnue qui protège alors, non la version
 * (C-e343-5). Seul un 4xx, refus certain, laisse le dialogue ouvert — sauf le 409 de
 * version, que l'écran traite à part.
 *
 * Une exception levée après un succès (P2-7) se lit donc aussi « issue inconnue » :
 * c'est sans danger, la relecture montre l'écriture.
 *
 * Story 34-8 (#938, AC-8) — la **fiche d'une facture fournisseur** l'emploie aussi,
 * pour ses sept gestes (payer, annuler le règlement, annuler, valider, repasser en
 * brouillon, joindre et détacher un document) : une issue inconnue relit la facture
 * et le dit. Là, pas d'état bloquant : chacun de ces gestes est gardé par le statut, la
 * version ou l'état du document (joindre, détacher), si bien qu'un second envoi est
 * refusé sans rien écrire deux fois — refus qui relit la facture.
 *
 * Story 48-12b (#975, #985) — le **formulaire** d'une facture fournisseur l'emploie à son
 * tour : à la création et à la modification d'un brouillon, une issue inconnue fige le
 * formulaire et invite à vérifier avant de reprendre la saisie (aucun renvoi à l'aveugle) ;
 * à la complétion d'un document, elle mène à une relecture du document, qui dit si la
 * facture a été créée. Le conflit de version qu'un renvoi rend après une modification déjà
 * écrite (`OPTIMISTIC_LOCK_CONFLICT`, #986) relit la facture et la compare à la saisie.
 *
 * Correctif 1828 — la **modification d'une facture client** l'emploie de même, sans figer : la
 * version protège, un renvoi ne s'écrit jamais deux fois. Le conflit qu'il rend relit la facture
 * et la compare à l'envoi (`features/invoices/invoice-differences.ts`).
 *
 * Story 75-3 (#1357) — la **création d'un avoir** (fiche d'une facture client) l'emploie
 * aussi : une issue inconnue ferme le dialogue, relit la facture et dit si l'avoir a été
 * créé (facture annulée), sans conclure à l'absence tant qu'elle est encore validée. Le
 * refus 409 `ILLEGAL_STATE_TRANSITION` relit de même ; il se reconnaît à son `code`.
 *
 * Story 118-7 (#2271) — l'**envoi d'une facture par e-mail** l'emploie, **moins deux codes** que la
 * page retire : `SMTP_SEND_FAILED`, qui a sa phrase et garde la fenêtre ouverte, et
 * `PDF_GENERATION_FAILED`, rendu avant tout envoi. La règle large est nécessaire, à la différence des
 * rappels : un 500 ordinaire peut suivre un envoi réussi que Kesh n'a pas pu enregistrer.
 *
 * Story 118-3 (#1358) — la **création d'un contact** (carnet d'adresses, panneau « Nouveau
 * fournisseur ») l'emploie aussi : la route enregistre le contact, puis compte ses factures
 * avant de répondre, si bien qu'un 500 peut suivre une création réussie. Là, le formulaire
 * reste ouvert et *Créer* actif : l'écran avertit et montre le contact du même nom, il ne
 * bloque pas (`features/contacts/creation-inconnue.svelte.ts`).
 *
 * Story 120-6a (#2274) — l'enregistrement d'un **rappel manuel** l'emploie : c'est une écriture en
 * base que le serveur accepte deux fois (même niveau, même jour), et un 5xx peut suivre le
 * `COMMIT`. La fenêtre se ferme et l'avis renvoie à l'historique de la fiche. L'**envoi** d'un
 * rappel par e-mail, lui, garde la règle étroite ({@link isUnknownOutcomeOrUnreadable}) : ne pas les unifier.
 */
export function isSettlementOutcomeUnknown(err: unknown): boolean {
	if (!isApiError(err)) return true;
	return isUnknownOutcome(err) || err.status >= 500;
}
