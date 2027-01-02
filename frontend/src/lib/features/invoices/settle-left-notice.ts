import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

/**
 * Story 116-4a (#2277, revue P1, M3) — l'issue d'un règlement dont la page a été quittée pendant l'envoi : l'avis
 * ne s'y lit plus, elle se notifie. Elle nomme la facture et renvoie à sa fiche, sans rien dire d'une relecture.
 */
export function settleLeftNotice(
	outcome: 'verify' | 'conflict',
	invoiceNumber: string | null,
): string {
	const number = invoiceNumber ?? '';
	return outcome === 'verify'
		? i18nMsg(
				'invoice-settle-left-unknown',
				'L’issue du règlement de la facture { $number } n’est pas connue : le serveur ne l’a pas confirmé, et il a pu être enregistré. Ouvrez la facture et vérifiez ses règlements avant de réessayer.',
				{ number },
			)
		: i18nMsg(
				'invoice-settle-left-conflict',
				'Le règlement de la facture { $number } n’a pas été enregistré : elle a été modifiée entre-temps. Ouvrez la facture et vérifiez son reste dû avant de recommencer.',
				{ number },
			);
}
