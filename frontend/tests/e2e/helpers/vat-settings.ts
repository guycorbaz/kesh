import { expect, type APIRequestContext } from '@playwright/test';

/**
 * Retire toutes les inscriptions TVA de la société, et d'abord les années réglées, qui en
 * dépendent (81-3). Partagé par les specs qui inscrivent la société puis la rendent à l'état
 * « non inscrite » (Story 81-5a, revue de code P1, L-2 : une copie par spec auparavant).
 */
export async function retirerInscriptions(ctx: APIRequestContext): Promise<void> {
	const lire = async () =>
		(await (await ctx.get('/api/v1/vat-settings')).json()) as {
			registrations: { id: number; version: number }[];
			years: { year: number; version: number }[];
		};
	const avant = await lire();
	for (const y of avant.years) {
		const r = await ctx.delete(`/api/v1/vat-settings/years/${y.year}`, {
			data: { version: y.version, reason: 'Nettoyage E2E' },
		});
		expect(r.ok(), `suppression de l'année ${y.year} : ${r.status()}`).toBeTruthy();
	}
	for (const i of avant.registrations) {
		const r = await ctx.delete(`/api/v1/vat-settings/registrations/${i.id}`, {
			data: { version: i.version, reason: 'Nettoyage E2E' },
		});
		expect(r.ok(), `suppression de l'inscription ${i.id} : ${r.status()}`).toBeTruthy();
	}
	expect((await lire()).registrations).toEqual([]);
}
