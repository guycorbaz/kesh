/** Les rôles qui saisissent, reprennent et récupèrent les cours (Consultation : lecture seule). */
export function canEditRates(role: string | null | undefined): boolean {
	return role === 'Admin' || role === 'Comptable';
}
