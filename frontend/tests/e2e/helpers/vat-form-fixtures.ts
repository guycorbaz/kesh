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
	/** Story 85-6b2 — l'attribut d'autoliquidation du code (85-6b1). */
	reverseCharge?: boolean;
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

/**
 * Les codes du jeu suisse (installé s'il manque), et ceux de la recette : vente au taux normal,
 * diminution, achat déductible — et (Story 85-6b2) le code à l'attribut d'autoliquidation,
 * retrouvé **par son attribut** (`reverseCharge`), jamais par son nom.
 */
export async function codesDeRecette(
	ctx: APIRequestContext,
): Promise<{ vente: CodeTva; diminution: CodeTva; achat: CodeTva; autoliquidation: CodeTva }> {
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
	const autoliquidation = codes.find((c) => ch(c) && c.kind === 'sale' && c.reverseCharge === true)!;
	expect(autoliquidation, 'code à l’attribut d’autoliquidation retrouvé par son attribut').toBeTruthy();
	return { vente, diminution, achat, autoliquidation };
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

/**
 * Story tva4b-5 (C-5-12) — comptabilise un décompte déposé par l'API : lit la proposition
 * (`GET …/settlement`), puis la confirme à sa date, avec son empreinte, son compte d'arrondi et la
 * `version` lue (ou celle passée, si elle est donnée) ; rend l'identifiant de l'écriture de
 * décompte. Réemployée par tva4b-6.
 */
export async function settleVatReturnViaApi(ctx: APIRequestContext, id: number, version?: number): Promise<number> {
	const lu = await ctx.get(`/api/v1/vat-returns/${id}/settlement`);
	expect(lu.status(), `proposition ${id} : ${await lu.text()}`).toBe(200);
	const vue = (await lu.json()) as {
		version: number;
		proposal: { date: string; fingerprint: string; rounding: { accountId: number | null } | null } | null;
	};
	expect(vue.proposal, `décompte ${id} : une proposition`).toBeTruthy();
	const p = vue.proposal!;
	const data: Record<string, unknown> = { version: version ?? vue.version, date: p.date, fingerprint: p.fingerprint };
	if (p.rounding?.accountId != null) data.roundingAccountId = p.rounding.accountId;
	const r = await ctx.post(`/api/v1/vat-returns/${id}/settlement`, { data });
	expect(r.status(), `comptabilisation ${id} : ${await r.text()}`).toBe(200);
	return ((await r.json()) as { entry: { id: number } }).entry.id;
}
