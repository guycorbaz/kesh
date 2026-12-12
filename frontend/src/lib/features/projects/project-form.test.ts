/**
 * Story 98-5 (#1977) — la validation du formulaire des comptes analytiques (C-4) : fonction pure,
 * qui rend TOUTES les erreurs d'un coup, dans l'ordre de l'écran, aux mots du serveur
 * (`routes/projects.rs`). Depuis la 98-6 (#1978), un texte de date illisible est signalé par les
 * drapeaux `startInvalide` et `endInvalide` (le champ `DateInput` les lève) : le message de format
 * prend alors la place de « postérieure ».
 */
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string) => fallback,
}));

import {
	classerRefusServeur,
	validateProjectForm,
	type ValeursCompte,
} from './project-form';

const valide: ValeursCompte = {
	code: 'RENOV-1',
	name: 'Rénovation',
	description: '',
	parentId: null,
	startDate: '',
	endDate: '',
};
const avec = (p: Partial<ValeursCompte>): ValeursCompte => ({ ...valide, ...p });
const erreurs = (p: Partial<ValeursCompte>) => validateProjectForm(avec(p)).errors;

describe('validateProjectForm — vides (AC2, AC3)', () => {
	it('un formulaire valide ne rend aucune erreur', () => {
		expect(erreurs({})).toEqual({});
	});

	it('code vide : le message du serveur, sous code seulement', () => {
		expect(erreurs({ code: '' })).toEqual({ code: 'Le code du compte analytique est requis.' });
	});

	it('nom vide : sous name seulement', () => {
		expect(erreurs({ name: '' })).toEqual({ name: 'Le nom du compte analytique est requis.' });
	});

	it('code et nom faits d’espaces : vides (trim)', () => {
		expect(Object.keys(erreurs({ code: '   ', name: '\t ' }))).toEqual(['code', 'name']);
	});

	it('les erreurs sortent dans l’ordre de l’écran : code, nom, … fin', () => {
		const e = erreurs({ code: '', name: '', startDate: '2026-12-31', endDate: '2026-01-01' });
		expect(Object.keys(e)).toEqual(['code', 'name', 'end']);
	});

	it('nom vide avec dates inversées : name avant end', () => {
		const e = erreurs({ name: '', startDate: '2026-12-31', endDate: '2026-01-01' });
		expect(Object.keys(e)).toEqual(['name', 'end']);
	});
});

describe('validateProjectForm — bornes (AC4)', () => {
	it('code : 32 passe, 33 est refusé, le message dit 32', () => {
		expect(erreurs({ code: 'a'.repeat(32) })).toEqual({});
		expect(erreurs({ code: 'a'.repeat(33) })).toEqual({
			code: 'Le code du compte analytique dépasse 32 caractères.',
		});
	});

	it('nom : 150 passe, 151 est refusé', () => {
		expect(erreurs({ name: 'n'.repeat(150) })).toEqual({});
		expect(erreurs({ name: 'n'.repeat(151) })).toEqual({
			name: 'Le nom du compte analytique dépasse 150 caractères.',
		});
	});

	it('compté en points de code : « é » compte un, un emoji compte un', () => {
		expect(erreurs({ code: 'é'.repeat(32) })).toEqual({});
		expect(erreurs({ code: '😀'.repeat(32) })).toEqual({});
		expect(Object.keys(erreurs({ code: '😀'.repeat(33) }))).toEqual(['code']);
		expect(erreurs({ name: '😀'.repeat(150) })).toEqual({});
	});

	it('les espaces de bord ne comptent pas (trim avant de compter)', () => {
		expect(erreurs({ code: `  ${'a'.repeat(32)}  ` })).toEqual({});
		expect(erreurs({ name: ` ${'n'.repeat(150)} ` })).toEqual({});
	});

	it('un code vide reste « requis », non « trop long »', () => {
		expect(erreurs({ code: '' }).code).toContain('requis');
	});
});

describe('validateProjectForm — dates illisibles (98-6, C-5, C-9)', () => {
	const FORMAT = 'Saisissez une date au format 04.12.2026.';

	it('Début illisible : le message de format sous Début', () => {
		expect(erreurs({ startInvalide: true })).toEqual({ start: FORMAT });
	});

	it('Fin illisible : le message de format sous Fin', () => {
		expect(erreurs({ endInvalide: true })).toEqual({ end: FORMAT });
	});

	it('Début et Fin illisibles : deux messages, Début d’abord', () => {
		const e = erreurs({ startInvalide: true, endInvalide: true });
		expect(Object.keys(e)).toEqual(['start', 'end']);
	});

	it('Début valide et Fin illisible : le format, pas « postérieure »', () => {
		expect(erreurs({ startDate: '2026-12-31', endDate: '2026-01-01', endInvalide: true })).toEqual({ end: FORMAT });
	});

	it('Début illisible avec une ancienne valeur gardée : pas « postérieure » sous Fin', () => {
		expect(erreurs({ startDate: '2026-06-01', endDate: '2026-03-01', startInvalide: true })).toEqual({ start: FORMAT });
	});

	it('deux dates lisibles : « postérieure » comme avant', () => {
		expect(erreurs({ startDate: '2026-12-31', endDate: '2026-01-01' })).toEqual({
			end: 'La date de début est postérieure à la date de fin.',
		});
	});

	it('l’ordre : nom, puis début, puis fin', () => {
		const e = erreurs({ name: '', startInvalide: true, endInvalide: true });
		expect(Object.keys(e)).toEqual(['name', 'start', 'end']);
	});
});

describe('validateProjectForm — dates (AC5)', () => {
	it('début après fin : sous end, jamais sous start', () => {
		expect(erreurs({ startDate: '2026-12-31', endDate: '2026-01-01' })).toEqual({
			end: 'La date de début est postérieure à la date de fin.',
		});
	});

	it('début égal à fin passe ; une seule date passe', () => {
		expect(erreurs({ startDate: '2026-05-05', endDate: '2026-05-05' })).toEqual({});
		expect(erreurs({ startDate: '2026-05-05', endDate: '' })).toEqual({});
		expect(erreurs({ startDate: '', endDate: '2026-05-05' })).toEqual({});
	});
});

describe('classerRefusServeur (AC6)', () => {
	const api = (status: number, code: string) => ({ status, code, message: 'texte du serveur' });

	it('409 RESOURCE_CONFLICT : sous code, parent choisi ou non', () => {
		expect(classerRefusServeur(api(409, 'RESOURCE_CONFLICT'), { parentChoisi: false })).toEqual({
			champ: 'code',
		});
		expect(classerRefusServeur(api(409, 'RESOURCE_CONFLICT'), { parentChoisi: true })).toEqual({
			champ: 'code',
		});
	});

	it('400 VALIDATION_ERROR avec un parent choisi : sous parent', () => {
		expect(classerRefusServeur(api(400, 'VALIDATION_ERROR'), { parentChoisi: true })).toEqual({
			champ: 'parent',
		});
	});

	it('400 VALIDATION_ERROR sans parent : message de formulaire', () => {
		expect(classerRefusServeur(api(400, 'VALIDATION_ERROR'), { parentChoisi: false })).toEqual({
			formulaire: true,
		});
	});

	it('le 422 en texte (UNKNOWN_ERROR, #950) va au formulaire, MÊME avec un parent choisi', () => {
		expect(classerRefusServeur(api(422, 'UNKNOWN_ERROR'), { parentChoisi: true })).toEqual({
			formulaire: true,
		});
	});

	it('500, réseau, 409 de version, erreur inconnue : formulaire', () => {
		for (const e of [
			api(500, 'INTERNAL_ERROR'),
			api(0, 'NETWORK_ERROR'),
			api(409, 'OPTIMISTIC_LOCK_CONFLICT'),
			new Error('boom'),
			null,
			'texte',
		]) {
			expect(classerRefusServeur(e, { parentChoisi: true })).toEqual({ formulaire: true });
		}
	});

	it('ne dépend que du CODE, jamais du seul statut', () => {
		expect(classerRefusServeur(api(400, 'AUTRE_CODE'), { parentChoisi: true })).toEqual({
			formulaire: true,
		});
		expect(classerRefusServeur(api(409, 'AUTRE_CODE'), { parentChoisi: true })).toEqual({
			formulaire: true,
		});
	});
});
