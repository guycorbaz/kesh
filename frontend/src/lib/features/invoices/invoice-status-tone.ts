import type { StatusTone } from '$lib/components/ui/status-badge';

/** Ébauche (98-1, tests rouges). */
export function invoiceStatusTone(_status: string): StatusTone {
	return 'warning';
}
