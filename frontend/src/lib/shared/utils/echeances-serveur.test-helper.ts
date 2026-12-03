/**
 * Story 71-1a (#1784) — les échéances de Kesh côté serveur, lues dans la source Rust.
 *
 * `EMAIL_SEND_TIMEOUT_MS` et `EMAIL_SEND_BATCH_TIMEOUT_MS` (`api-client.ts`) se règlent sur
 * `ECHEANCE_ENVOI_COMPLET` et `ECHEANCE_LOT` de `crates/kesh-api/src/mail/echeance.rs`. Les
 * tests lisent ces deux constantes à la source : si l'une change côté Rust, le test du délai
 * du client rougit au lieu de rester vert sur un littéral périmé. La lecture échoue bruyamment
 * si la déclaration disparaît ou change de forme.
 */
import { readFileSync } from 'node:fs';

const SOURCE = '../crates/kesh-api/src/mail/echeance.rs';

function secondes(constante: string): number {
	const source = readFileSync(SOURCE, 'utf-8');
	const m = new RegExp(`pub const ${constante}: Duration = Duration::from_secs\\((\\d+)\\);`).exec(
		source,
	);
	if (!m) throw new Error(`${constante} introuvable dans ${SOURCE}`);
	return Number(m[1]) * 1000;
}

/** `ECHEANCE_ENVOI_COMPLET` en millisecondes. */
export const ECHEANCE_SERVEUR_MS = secondes('ECHEANCE_ENVOI_COMPLET');
/** `ECHEANCE_LOT` en millisecondes. */
export const BUDGET_LOT_MS = secondes('ECHEANCE_LOT');
