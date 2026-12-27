/**
 * Story 114-6 (#1945, #1946) — une liste de définitions bien formée.
 *
 * La règle `definition-list` d'axe n'admet comme enfants d'un `<dl>` que des `<dt>`, des `<dd>`
 * et des `<div>` qui les groupent ; un tel `<div>` ne contient lui-même que des `<dt>`/`<dd>`.
 * `<script>` et `<template>` sont tolérés, comme le fait la norme HTML.
 *
 * ⚠️ Module de test : il n'est importé que par des `*.test.ts`.
 */

const TOLERATED = new Set(['SCRIPT', 'TEMPLATE']);

function describeElement(el: Element): string {
	const testid = el.getAttribute('data-testid');
	return testid ? `${el.tagName.toLowerCase()}[data-testid="${testid}"]` : el.tagName.toLowerCase();
}

/**
 * Parcourt chaque `<dl>` sous `root` (le `root` compris s'il en est un) et rend la liste des
 * enfants fautifs, décrits par leur balise et leur `data-testid`. Une liste vide veut dire que
 * toutes les listes de définitions sont bien formées.
 */
export function malformedDefinitionListChildren(root: ParentNode): string[] {
	const lists: Element[] = Array.from(root.querySelectorAll('dl'));
	if (root instanceof Element && root.tagName === 'DL') lists.unshift(root);
	const faults: string[] = [];
	for (const dl of lists) {
		for (const child of Array.from(dl.children)) {
			if (child.tagName === 'DT' || child.tagName === 'DD' || TOLERATED.has(child.tagName)) continue;
			if (child.tagName === 'DIV') {
				for (const inner of Array.from(child.children)) {
					if (inner.tagName === 'DT' || inner.tagName === 'DD' || TOLERATED.has(inner.tagName)) continue;
					faults.push(`div > ${describeElement(inner)}`);
				}
				continue;
			}
			faults.push(describeElement(child));
		}
	}
	return faults;
}
