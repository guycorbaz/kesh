/**
 * Story 58-5 — l'espacement des colonnes d'un tableau (#933, #1154, #1549 ; la réconciliation, #1016,
 * est sur `ui/table` et a sa propre garde).
 *
 * Tailwind remet `padding` à zéro (préflight) : sans marge, une colonne alignée à droite touche
 * le texte de la suivante (« -1450 CHFContrepartie »). Chaque colonne sauf la dernière porte
 * `pr-4`, en en-tête **et** en cellule. Garde de **non-régression de classe** : le rendu se juge
 * aux captures de la recette.
 *
 * ⚠️ Module de test : il n'est importé que par des `*.test.ts`.
 */
import { expect } from 'vitest';

/**
 * Chaque cellule (`th`/`td`) de la rangée `tr` — sauf la dernière — porte `pr-4`.
 * `colspan` compris : une cellule fusionnée qui précède la dernière colonne porte la marge aussi.
 * Une rangée sans cellule fait échouer : l'assertion ne se satisfait pas du vide.
 */
export function expectColonnesEspacees(tr: Element, nom: string): void {
	const cellules = Array.from(tr.children).filter((c) => c.tagName === 'TH' || c.tagName === 'TD');
	expect(cellules.length, `${nom} : au moins deux cellules`).toBeGreaterThan(1);
	cellules.slice(0, -1).forEach((c, i) => {
		expect(c.classList.contains('pr-4'), `${nom} : la cellule ${i + 1} porte pr-4`).toBe(true);
	});
}

/**
 * La rangée de `<thead>` et chaque rangée de `<tbody>` du tableau, après avoir exigé au moins une
 * rangée rendue (une assertion vraie à vide ne prouverait rien).
 */
export function expectTableauEspace(table: Element, nom: string): void {
	const entetes = table.querySelectorAll('thead tr');
	const rangees = table.querySelectorAll('tbody tr');
	expect(entetes.length, `${nom} : une rangée d'en-tête`).toBeGreaterThan(0);
	expect(rangees.length, `${nom} : au moins une rangée rendue`).toBeGreaterThan(0);
	entetes.forEach((tr) => expectColonnesEspacees(tr, `${nom} (en-tête)`));
	rangees.forEach((tr, i) => expectColonnesEspacees(tr, `${nom} (rangée ${i + 1})`));
}
