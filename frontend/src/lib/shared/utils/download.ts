/**
 * Téléchargement d'un fichier servi par l'API — module partagé (Story 25-1c-b1, #378 ;
 * regroupement des copies, #438).
 *
 * C'est la **seule** définition de `triggerDownload` et de
 * `parseContentDispositionFilename` : tout écran de téléchargement importe d'ici
 * et n'en écrit pas de copie.
 */

import { retirerLaDirection } from './isolate-name';

/** Délai avant de libérer l'URL objet : le navigateur a le temps de lire le blob. */
const DELAI_LIBERATION_MS = 5000;

/**
 * Extrait le nom de fichier d'un en-tête `Content-Disposition`.
 *
 * 1. **RFC 5987** (`filename*=UTF-8''<percent>`, prioritaire) — décode les
 *    caractères non ASCII ; la forme avec tag de langue
 *    (`filename*=UTF-8'fr-CH'…`) est acceptée.
 * 2. **RFC 6266** (`filename="…"`), puis sa forme sans guillemets.
 *
 * Rend `null` pour un en-tête absent ou vide, ou sans nom de fichier.
 */
export function parseContentDispositionFilename(header: string | null): string | null {
	if (!header) return null;

	// RFC 5987 form (priority) : `filename*=UTF-8''<percent>` or `filename*=UTF-8'<lang>'<percent>`.
	const rfc5987 = header.match(/filename\*\s*=\s*UTF-8'[^']*'([^;\r\n]+)/i);
	if (rfc5987 && rfc5987[1]) {
		try {
			const decoded = decodeURIComponent(rfc5987[1].trim());
			if (decoded.length > 0) return decoded;
		} catch {
			// Percent-decode failure → fall through to RFC 6266 form below.
		}
	}

	// RFC 6266 fallback : `filename="…"` (ASCII strict).
	const rfc6266 = header.match(/filename\s*=\s*"([^"]+)"/i);
	if (rfc6266 && rfc6266[1]) {
		return rfc6266[1];
	}

	// RFC 6266 unquoted : `filename=…` (rare, accepté défensivement).
	// Pass 1 code-review H6 (C4 Blind F02/F09 + C4-ECH-H2) — lookahead négatif
	// `(?!\*)` pour exclure les tokens `filename*=...` : header `filename*=UTF-8''`
	// (RFC 5987 valeur vide) ne doit PAS être matché par la regex unquoted, sinon
	// retour `"UTF-8''"` au lieu de `null`. La regex `\s*=` matche zéro espace, donc
	// le lookahead vérifie le caractère immédiatement après `filename` lui-même.
	const rfc6266Unq = header.match(/filename(?!\*)\s*=\s*([^;\s]+)/i);
	if (rfc6266Unq && rfc6266Unq[1]) {
		return rfc6266Unq[1];
	}

	return null;
}

/**
 * Déclenche le téléchargement navigateur d'un `Blob` par un lien `<a download>`
 * éphémère (masqué), sous `filename` sans ses contrôles de direction (Story 120-7a,
 * #2284). Dans un `finally`, même si `click()` jette (CSP, bloqueur
 * de fenêtres) : l'ancre est retirée tout de suite, et l'URL objet libérée
 * après `DELAI_LIBERATION_MS`. `URL.revokeObjectURL` est capturée avant de
 * programmer le minuteur, pour qu'un remplacement tardif de `URL` ne le casse pas.
 */
export function triggerDownload(blob: Blob, filename: string): void {
	const objectUrl = URL.createObjectURL(blob);
	const revoke = URL.revokeObjectURL.bind(URL);
	const a = document.createElement('a');
	a.href = objectUrl;
	a.download = retirerLaDirection(filename);
	a.style.display = 'none';
	try {
		document.body.appendChild(a);
		a.click();
	} finally {
		if (a.parentNode) a.parentNode.removeChild(a);
		setTimeout(() => revoke(objectUrl), DELAI_LIBERATION_MS);
	}
}
