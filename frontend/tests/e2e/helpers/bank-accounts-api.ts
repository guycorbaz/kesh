/** Gestes d'API partagés par les specs des comptes bancaires. */

import { expect, type Page } from '@playwright/test';
import { authedApiContext, disposeContextSafe } from './test-state';

/** Clôt (ou rouvre) un compte par l'API, à sa version courante. */
export async function basculerParApi(page: Page, id: number, geste: 'close' | 'reopen'): Promise<void> {
	const ctx = await authedApiContext(page);
	try {
		const liste = (await (
			await ctx.get('/api/v1/bank-accounts?includeClosed=true')
		).json()) as Array<{ id: number; version: number }>;
		const compte = liste.find((b) => b.id === id);
		expect(compte, `compte ${id} introuvable`).toBeTruthy();
		const res = await ctx.post(`/api/v1/bank-accounts/${id}/${geste}`, {
			data: { version: compte!.version },
		});
		expect(res.ok(), `${geste} ${id} : ${res.status()} ${await res.text()}`).toBeTruthy();
	} finally {
		await disposeContextSafe(ctx);
	}
}
