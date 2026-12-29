/**
 * Story 120-7a (#2284) — un nom de fichier qui cache sa vraie extension, enregistré avant que Kesh ne nettoie les
 * noms à l'envoi : le contrôle `U+202E` y fait lire « factureexe.pdf » au lieu de « facturefdp.exe ».
 *
 * ⚠️ Module de test : il n'est importé que par des `*.test.ts`.
 */
import { expect } from 'vitest';

export const NOM_TROMPEUR = 'facture\u202Efdp.exe';
/** Ce que l'écran montre : les caractères dans leur ordre, l'extension visible. */
export const NOM_LU = 'facturefdp.exe';

/** Le texte montre le nom dans l'ordre de ses caractères, sans contrôle de direction. */
export function expectNomLisible(texte: string | null | undefined, lu: string = NOM_LU): void {
	expect(texte).toContain(lu);
	expect(texte).not.toMatch(/[\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/);
}
