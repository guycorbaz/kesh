/**
 * Les tons de la pastille d'état (Story 98-1, #1970).
 *
 * Un ton est une affaire de présentation. Ce que chaque ton veut dire se décide dans le
 * domaine, par une table « état → ton » (`invoice-status-tone.ts`, par exemple) :
 *
 * - `neutral` : pas encore fait, ou sans conséquence (brouillon) ;
 * - `info` : en vigueur (validée) ;
 * - `success` : terminé (payée) ;
 * - `warning` : demande une attention ;
 * - `danger` : annulé ou en défaut.
 */
export type StatusTone = 'neutral' | 'info' | 'success' | 'warning' | 'danger';

/**
 * Classes de fond et de texte de chaque ton. ⚠️ Écrites en entier : Tailwind ne produit une
 * classe que s'il la lit telle quelle dans le source (`bg-badge-${ton}` ne donnerait rien).
 */
export const STATUS_TONE_CLASSES: Record<StatusTone, string> = {
	neutral: 'bg-badge-neutral text-badge-neutral-text',
	info: 'bg-badge-info text-badge-info-text',
	success: 'bg-badge-success text-badge-success-text',
	warning: 'bg-badge-warning text-badge-warning-text',
	danger: 'bg-badge-danger text-badge-danger-text',
};
