/**
 * Placer des liens dans un message traduit (Story 80-5c) — la forme à plusieurs liens de
 * `split-around-placeholder.ts` : l'ordre des mots change d'une langue à l'autre, le message se rend
 * donc entier, un marqueur à la place de chaque variable à lier, puis se coupe sur les marqueurs.
 */

/** Un lien à poser à la place de son marqueur. */
export interface MessageLink {
	marker: string;
	href: string;
	label: string;
	testid?: string;
}

export type MessageSegment = { text: string } | { link: MessageLink };

/** Le `i`-ième marqueur : un caractère de la zone privée d'Unicode, à passer à `i18nMsg`. */
export function linkMarker(i: number): string {
	return String.fromCodePoint(0xe100 + i);
}

/**
 * Le texte coupé en morceaux et en liens. Un lien dont le marqueur manque (une traduction qui aurait
 * perdu la variable) va à la fin : un lien ne se perd jamais.
 */
export function messageSegments(text: string, links: readonly MessageLink[]): MessageSegment[] {
	const parMarqueur = new Map(links.map((l) => [l.marker, l]));
	const segments: MessageSegment[] = [];
	let courant = '';
	for (const c of text) {
		const link = parMarqueur.get(c);
		if (!link) {
			courant += c;
			continue;
		}
		if (courant) segments.push({ text: courant });
		courant = '';
		segments.push({ link });
	}
	if (courant) segments.push({ text: courant });
	const poses = new Set(segments.flatMap((s) => ('link' in s ? [s.link.marker] : [])));
	for (const link of links) if (!poses.has(link.marker)) segments.push({ text: ' ' }, { link });
	return segments;
}
