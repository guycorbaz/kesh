/**
 * Story 81-5a (AC-8) — les refus TVA d'une **ligne** d'écriture (`POST` / `PUT
 * /journal-entries`), patron de `fx-refusals.ts` : le formulaire affiche le message du
 * serveur (déjà traduit) sous la ligne de `details.line` (rang 1-based du corps envoyé,
 * traduit par `formIndexOfServerLine`), sinon en refus de formulaire.
 *
 * Treize codes : les dix refus de fond de 81-4b, `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (81-4a),
 * `VAT_TAX_LINE_JURISDICTION_MISMATCH` (81-1c, rang 6 bis) et `VAT_LINE_ACTIVITY_NOT_ALLOWED`
 * (86-3b, l'activité d'une ligne d'exportation). S'y ajoute, pour le placement sous la ligne
 * seulement, `VAT_ACTIVITY_NOT_FOUND` quand il porte `details.line` (86-3b : activité d'une
 * autre société) — code des activités (86-1b), il reste hors de la liste des refus de ligne. La garde
 * `vat-refusals.test.ts` confronte cette liste, et celle des autres codes `VAT_*`, au
 * tableau de la § 10 de `docs/api-external.md`.
 */

/** Les treize codes de refus d'une ligne codée. */
export const VAT_LINE_REFUSAL_CODES = [
	'VAT_CODE_NOT_FOUND',
	'VAT_CODE_INACTIVE',
	'VAT_CODE_NOT_REGISTERED',
	'VAT_CODE_NOT_VALID_FOR_METHOD',
	'VAT_TAX_LINE_NOT_ALLOWED',
	'VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT',
	'VAT_TAX_LINE_JURISDICTION_MISMATCH',
	'VAT_BASE_LINE_ON_VAT_ACCOUNT',
	'VAT_SALE_CODE_ON_EXPENSE_DEBIT',
	'VAT_GROUP_MIXED_CODES',
	'VAT_TAX_LINE_WITHOUT_BASE',
	'VAT_ROLE_DEFERRED_NOT_SUPPORTED',
	'VAT_LINE_ACTIVITY_NOT_ALLOWED',
] as const;

const CODES: ReadonlySet<string> = new Set<string>([...VAT_LINE_REFUSAL_CODES, 'VAT_ACTIVITY_NOT_FOUND']);

/** Vrai si le code est un refus TVA d'une ligne d'écriture. */
export function isVatRefusalCode(code: string): boolean {
	return CODES.has(code);
}

/**
 * Vrai pour le `400 VALIDATION_ERROR` d'un code TVA de ligne inconnu ou supprimé
 * entre-temps (1452 sur `fk_jel_vat_code`) : son message nomme `lines[].vat.codeId`, sans
 * `details.line` — il s'affiche en refus de formulaire.
 */
export function isVatCodeReferenceRefusal(code: string, message: string): boolean {
	return code === 'VALIDATION_ERROR' && message.includes('lines[].vat.codeId');
}
