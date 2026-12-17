import { expect, type APIRequestContext } from '@playwright/test';

/**
 * Story 84-3b (D-6 (e), AC-1, AC-15) — la mise en place par l'API partagée par les specs de
 * l'écran du décompte (`vat-form.spec.ts`, 83-2b) et du dépôt (`vat-returns.spec.ts`, 84-3b, puis
 * 84-4b, 84-5, 84-6b) : comptes, comptes de rôle de TVA, écritures, codes du jeu suisse retrouvés
 * **par genre, chiffre et catégorie** (jamais par leur nom), et l'aide « décompte déposé »
 * `fileVatReturnViaApi`, **seule** de l'epic.
 */

export interface Compte {
	id: number;
	number: string;
}

export interface CodeTva {
	id: number;
	kind: string;
	formBox: number | null;
	rateCategory: string | null;
	deductiblePct: string;
	active: boolean;
	jurisdiction?: string;
}

/** Crée un compte du plan. */
export async function creerCompte(ctx: APIRequestContext, data: Record<string, unknown>): Promise<Compte> {
	const res = await ctx.post('/api/v1/accounts', { data });
	expect(res.ok(), `création du compte : ${res.status()} ${await res.text()}`).toBeTruthy();
	return (await res.json()) as Compte;
}

/** Le compte qui porte un rôle de TVA, créé s'il manque. */
export async function compteDeRole(ctx: APIRequestContext, role: string, data: Record<string, unknown>): Promise<Compte> {
	const plan = (await (await ctx.get('/api/v1/accounts')).json()) as (Compte & { role: string | null })[];
	return plan.find((a) => a.role === role) ?? creerCompte(ctx, { ...data, role });
}

/** Saisit une écriture ; rend son identifiant. */
export async function saisir(ctx: APIRequestContext, data: Record<string, unknown>): Promise<number> {
	const r = await ctx.post('/api/v1/journal-entries', { data });
	expect(r.status(), `écriture : ${await r.text()}`).toBe(201);
	return ((await r.json()) as { id: number }).id;
}

/** Les codes du jeu suisse (installé s'il manque), et les trois de la recette : vente au taux normal, diminution, achat déductible. */
export async function codesDeRecette(ctx: APIRequestContext): Promise<{ vente: CodeTva; diminution: CodeTva; achat: CodeTva }> {
	const jeu = await ctx.post('/api/v1/vat-codes/swiss-set');
	expect(jeu.ok() || jeu.status() === 409, `jeu suisse : ${jeu.status()}`).toBeTruthy();
	const codes = (await (await ctx.get('/api/v1/vat-codes')).json()) as CodeTva[];
	const ch = (c: CodeTva) => c.active && (c.jurisdiction ?? 'CH') === 'CH';
	const vente = codes.find((c) => ch(c) && c.kind === 'sale' && c.formBox === null && c.rateCategory === 'normal')!;
	const diminution = codes.find((c) => ch(c) && c.kind === 'sale' && c.formBox === 235 && c.rateCategory === 'normal')!;
	const achat = codes.find(
		(c) => ch(c) && c.kind === 'purchase' && c.formBox === 400 && c.rateCategory === 'normal' && Number(c.deductiblePct) === 100,
	)!;
	expect(vente && diminution && achat, 'codes du jeu suisse retrouvés par genre et chiffre').toBeTruthy();
	return { vente, diminution, achat };
}

/**
 * Prépare puis dépose le décompte d'une période par l'API (aucun écart attendu : sinon le dépôt se
 * fait avec l'accusé) ; rend l'identifiant du décompte déposé. Seule aide « décompte déposé » de
 * l'epic (84-4b, 84-5, 84-6b l'importent).
 */
export async function fileVatReturnViaApi(ctx: APIRequestContext, year: number, period: number): Promise<number> {
	const c = await ctx.post('/api/v1/vat-returns', { data: { year, period } });
	expect(c.status(), `brouillon ${year}/${period} : ${await c.text()}`).toBe(201);
	const brouillon = (await c.json()) as { id: number; version: number };
	let f = await ctx.post(`/api/v1/vat-returns/${brouillon.id}/file`, { data: { version: brouillon.version } });
	if (f.status() === 409 && ((await f.json()) as { error?: { code?: string } }).error?.code === 'VAT_RETURN_STALE') {
		f = await ctx.post(`/api/v1/vat-returns/${brouillon.id}/file`, {
			data: { version: brouillon.version, acknowledgeStale: true },
		});
	}
	expect(f.status(), `dépôt ${year}/${period} : ${await f.text()}`).toBe(200);
	return ((await f.json()) as { vatReturn: { id: number } }).vatReturn.id;
}
