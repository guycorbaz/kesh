/**
 * Le texte d'un source sans ses commentaires HTML (`<!-- -->`), de bloc (`/* *\/`) ni ses
 * lignes de commentaire (`//` en premier signe) : un nom cité dans l'un d'eux ne compte pas.
 *
 * Méthode volontairement simple (aucun analyseur) : un `//` en fin de ligne de code n'est pas
 * retiré (un commentaire de fin de ligne qui citerait le motif rougirait la garde : refus
 * bruyant, jamais un passage à vide), et un `//` dans une chaîne (`'http://…'`) ne cache rien.
 * Partagée par les gardes de texte (`titres-d-onglet.test.ts`, `montants-sans-intl.test.ts`).
 */
export function sansCommentaires(texte: string): string {
	return texte.replace(/<!--[\s\S]*?-->/g, '').replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}
