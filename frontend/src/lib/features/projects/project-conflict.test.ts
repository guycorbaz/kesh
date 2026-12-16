// Story 106-5 (#1369, T3) — les valeurs d'un compte analytique sous la forme que compare la règle
// du conflit de version (`companyEditConflict`) : des chaînes, rangées comme le serveur les range.

import { describe, it, expect } from 'vitest';
import { companyEditConflict } from '$lib/features/settings/company-conflict';
import {
	PROJECT_CONFLICT_FIELDS,
	projectConflictDisplay,
	projectConflictValues,
	projectEditSourceOf,
	type ProjectEditSource,
} from './project-conflict';
import type { ProjectResponse } from './projects.types';

const SRC: ProjectEditSource = {
	code: 'IMM-1',
	name: 'Immeuble',
	description: null,
	parentId: null,
	startDate: null,
	endDate: null,
};

describe('projectConflictValues (Story 106-5)', () => {
	it('range chaque champ sous une forme canonique de chaîne', () => {
		expect(projectConflictValues(SRC)).toEqual({
			code: 'IMM-1',
			name: 'Immeuble',
			description: '',
			parentId: '',
			startDate: '',
			endDate: '',
		});
	});

	it('la liste des champs suit l’ordre de l’écran et coïncide avec celle des valeurs', () => {
		expect([...PROJECT_CONFLICT_FIELDS]).toEqual([
			'code',
			'name',
			'description',
			'parentId',
			'startDate',
			'endDate',
		]);
		expect(Object.keys(projectConflictValues(SRC))).toEqual([...PROJECT_CONFLICT_FIELDS]);
	});

	it('parentId : décimal ; null vaut la chaîne vide', () => {
		expect(projectConflictValues({ ...SRC, parentId: 12 }).parentId).toBe('12');
		expect(projectConflictValues({ ...SRC, parentId: null }).parentId).toBe('');
	});

	it('description « blanche » ⇔ null : rognée, vide', () => {
		expect(projectConflictValues({ ...SRC, description: '  ' }).description).toBe('');
		expect(projectConflictValues({ ...SRC, description: ' loyers ' }).description).toBe('loyers');
	});

	it('le code et le nom sont rognés comme le fait le serveur ; le code garde sa casse', () => {
		const v = projectConflictValues({ ...SRC, code: ' imm-1 ', name: ' Immeuble ' });
		expect(v.code).toBe('imm-1');
		expect(v.name).toBe('Immeuble');
	});

	it('projectEditSourceOf reprend les champs du compte', () => {
		const p: ProjectResponse = {
			id: 1,
			parentId: 4,
			code: 'C',
			name: 'N',
			description: 'D',
			archived: true,
			startDate: '2026-01-01',
			endDate: null,
			version: 9,
			createdAt: '2026-01-01T00:00:00Z',
		};
		expect(projectEditSourceOf(p)).toEqual({
			code: 'C',
			name: 'N',
			description: 'D',
			parentId: 4,
			startDate: '2026-01-01',
			endDate: null,
		});
	});
});

describe('composition avec companyEditConflict (Story 106-5)', () => {
	const base = projectConflictValues(SRC);
	const run = (stored: Partial<ProjectEditSource>, input: Partial<ProjectEditSource>) =>
		companyEditConflict(
			base,
			projectConflictValues({ ...SRC, ...stored }),
			projectConflictValues({ ...SRC, ...input }),
			PROJECT_CONFLICT_FIELDS,
		);

	it('merged : champ non touché, changé ailleurs', () => {
		const c = run({ description: 'ailleurs' }, { name: 'Mon nom' });
		expect(c.merged).toEqual(['description']);
		expect(c.changed).toEqual([]);
	});

	it('changed : champ touché des deux côtés, valeurs différentes', () => {
		const c = run({ name: 'Autre' }, { name: 'Mon nom' });
		expect(c.kind).toBe('changed');
		expect(c.changed).toEqual(['name']);
	});

	it('already-saved : même correction faite ailleurs', () => {
		const c = run({ name: 'Mon nom' }, { name: 'Mon nom' });
		expect(c.kind).toBe('already-saved');
	});

	it('un parent changé ailleurs, non touché ici, est repris', () => {
		const c = run({ parentId: 3 }, { name: 'X' });
		expect(c.merged).toEqual(['parentId']);
	});
});

describe('projectConflictDisplay (Story 106-5, D9)', () => {
	const labels = { none: '— Aucun (compte analytique racine)', missing: '(compte introuvable)' };
	const parents = [{ id: 3, code: 'IMM', name: 'Immeuble' }];

	it('parent : « code — nom »', () => {
		expect(projectConflictDisplay({ ...SRC, parentId: 3 }, parents, labels).parentId).toBe(
			'IMM — Immeuble',
		);
	});

	it('parent absent de la liste : « (compte introuvable) »', () => {
		expect(projectConflictDisplay({ ...SRC, parentId: 99 }, parents, labels).parentId).toBe(
			'(compte introuvable)',
		);
	});

	it('parent vide : le libellé de l’option vide', () => {
		expect(projectConflictDisplay(SRC, parents, labels).parentId).toBe(
			'— Aucun (compte analytique racine)',
		);
	});

	it('les autres champs gardent leur forme canonique ; les dates en JJ.MM.AAAA (formateur suisse), jamais l’ISO', () => {
		const d = projectConflictDisplay({ ...SRC, startDate: '2026-03-01', endDate: null }, parents, labels);
		expect(d.startDate).toBe('01.03.2026');
		expect(d.endDate).toBe('');
		expect(d.code).toBe('IMM-1');
	});
});
