import { describe, it, expect } from 'vitest';
import {
	DEFAULT_GROUP,
	LEGACY_DEFAULTS,
	LEGACY_PREFIX,
	NONE,
	SIDEBAR_OPEN_KEY,
	entreeCourante,
	readOpenChoice,
	resolveOpenGroup,
	writeOpenChoice,
	type SidebarStorage,
} from './sidebar-accordion';

const KEYS = ['quotidien', 'mensuel', 'administration'] as const;

/** Stockage en mémoire qui compte ses écritures. */
function memoire(initial: Record<string, string> = {}) {
	const data = new Map(Object.entries(initial));
	const writes: Array<[string, string]> = [];
	const storage: SidebarStorage = {
		getItem: (k) => (data.has(k) ? (data.get(k) as string) : null),
		setItem: (k, v) => {
			writes.push([k, v]);
			data.set(k, v);
		},
	};
	return { storage, writes, data };
}

describe('resolveOpenGroup (D2)', () => {
	it('le geste sur cette page passe avant tout', () => {
		expect(
			resolveOpenGroup({
				touched: { path: '/invoices', group: 'administration' },
				pathname: '/invoices',
				landing: 'quotidien',
				choice: 'mensuel',
			}),
		).toBe('administration');
	});

	it('un geste « tout fermé » (group null) ferme tout, même sur la page d\'un groupe', () => {
		expect(
			resolveOpenGroup({
				touched: { path: '/invoices', group: null },
				pathname: '/invoices',
				landing: 'quotidien',
				choice: 'mensuel',
			}),
		).toBeNull();
	});

	it('sans geste, le groupe de la page passe avant le choix mémorisé', () => {
		expect(
			resolveOpenGroup({ touched: null, pathname: '/users', landing: 'administration', choice: 'mensuel' }),
		).toBe('administration');
	});

	it('sans geste ni groupe de page, le choix mémorisé s\'applique (choix (a))', () => {
		expect(
			resolveOpenGroup({ touched: null, pathname: '/invoices/new', landing: null, choice: 'mensuel' }),
		).toBe('mensuel');
	});

	it('sans geste ni groupe de page, un choix « tout fermé » ferme tout', () => {
		expect(
			resolveOpenGroup({ touched: null, pathname: '/invoices/new', landing: null, choice: null }),
		).toBeNull();
	});

	it('touched.path différent de pathname : le geste est ignoré, la règle 2 reprend (M13)', () => {
		expect(
			resolveOpenGroup({
				touched: { path: '/invoices', group: null },
				pathname: '/users',
				landing: 'administration',
				choice: 'quotidien',
			}),
		).toBe('administration');
		expect(
			resolveOpenGroup({
				touched: { path: '/invoices', group: 'mensuel' },
				pathname: '/invoices/new',
				landing: null,
				choice: 'quotidien',
			}),
		).toBe('quotidien');
	});
});

describe('readOpenChoice : nouveau format (D4)', () => {
	it('rien d\'écrit : quotidien', () => {
		const { storage } = memoire();
		expect(readOpenChoice(KEYS, storage)).toBe(DEFAULT_GROUP);
		expect(DEFAULT_GROUP).toBe('quotidien');
	});

	it.each(KEYS)('la clé %s est restituée', (k) => {
		const { storage } = memoire({ [SIDEBAR_OPEN_KEY]: k });
		expect(readOpenChoice(KEYS, storage)).toBe(k);
	});

	it('none vaut « tout fermé »', () => {
		const { storage } = memoire({ [SIDEBAR_OPEN_KEY]: NONE });
		expect(readOpenChoice(KEYS, storage)).toBeNull();
	});

	it('une valeur inconnue vaut clé absente (D5 s\'applique)', () => {
		const { storage } = memoire({ [SIDEBAR_OPEN_KEY]: 'foo' });
		expect(readOpenChoice(KEYS, storage)).toBe('quotidien');
	});

	it('une valeur vide vaut clé absente', () => {
		const { storage } = memoire({ [SIDEBAR_OPEN_KEY]: '' });
		expect(readOpenChoice(KEYS, storage)).toBe('quotidien');
	});

	it('une valeur inconnue avec d\'anciennes clés : l\'ancien format est lu (mensuel)', () => {
		const { storage } = memoire({
			[SIDEBAR_OPEN_KEY]: 'foo',
			[LEGACY_PREFIX + 'quotidien']: 'false',
			[LEGACY_PREFIX + 'mensuel']: 'true',
		});
		expect(readOpenChoice(KEYS, storage)).toBe('mensuel');
	});

	it('une clé valide fait ignorer les anciennes clés', () => {
		const { storage } = memoire({
			[SIDEBAR_OPEN_KEY]: 'administration',
			[LEGACY_PREFIX + 'quotidien']: 'true',
		});
		expect(readOpenChoice(KEYS, storage)).toBe('administration');
	});
});

describe('readOpenChoice : un groupe venu après l\'ancien format (80-6)', () => {
	const AVEC_LOYERS = ['quotidien', 'mensuel', 'loyers', 'administration'] as const;

	it('la clé loyers mémorisée est relue', () => {
		const { storage } = memoire({ [SIDEBAR_OPEN_KEY]: 'loyers' });
		expect(readOpenChoice(AVEC_LOYERS, storage)).toBe('loyers');
	});

	it('une clé sans ancien défaut vaut fermée', () => {
		expect('loyers' in LEGACY_DEFAULTS).toBe(false);
		// Quotidien et Mensuel fermés : loyers, sans valeur, ne passe pas devant Administration.
		const { storage } = memoire({
			[LEGACY_PREFIX + 'quotidien']: 'false',
			[LEGACY_PREFIX + 'mensuel']: 'false',
			[LEGACY_PREFIX + 'administration']: 'true',
		});
		expect(readOpenChoice(AVEC_LOYERS, storage)).toBe('administration');
	});
});

describe('readOpenChoice : ancien format (D5)', () => {
	const L = (q?: string, m?: string, a?: string) => {
		const init: Record<string, string> = {};
		if (q !== undefined) init[LEGACY_PREFIX + 'quotidien'] = q;
		if (m !== undefined) init[LEGACY_PREFIX + 'mensuel'] = m;
		if (a !== undefined) init[LEGACY_PREFIX + 'administration'] = a;
		return memoire(init);
	};

	it('rien d\'écrit : quotidien', () => {
		expect(readOpenChoice(KEYS, L().storage)).toBe('quotidien');
	});

	it('Administration seule à true (Quotidien et Mensuel par défaut ouverts) : quotidien', () => {
		expect(readOpenChoice(KEYS, L(undefined, undefined, 'true').storage)).toBe('quotidien');
	});

	it('Quotidien et Mensuel à false, Administration absent : none', () => {
		expect(readOpenChoice(KEYS, L('false', 'false').storage)).toBeNull();
	});

	it('Quotidien et Mensuel à false, Administration à true : administration', () => {
		expect(readOpenChoice(KEYS, L('false', 'false', 'true').storage)).toBe('administration');
	});

	it('Quotidien à false seul : mensuel (ancien défaut de Mensuel, M6)', () => {
		expect(readOpenChoice(KEYS, L('false').storage)).toBe('mensuel');
		expect(LEGACY_DEFAULTS.mensuel).toBe(true);
		expect(LEGACY_DEFAULTS.quotidien).toBe(true);
		expect(LEGACY_DEFAULTS.administration).toBe(false);
	});

	it('la lecture n\'écrit rien et n\'efface rien', () => {
		const { storage, writes, data } = L('false', 'true', 'true');
		const avant = new Map(data);
		readOpenChoice(KEYS, storage);
		expect(writes).toEqual([]);
		expect(data).toEqual(avant);
	});
});

describe('stockage indisponible (D6)', () => {
	const leve: SidebarStorage = {
		getItem: () => {
			throw new Error('SecurityError');
		},
		setItem: () => {
			throw new Error('QuotaExceededError');
		},
	};

	it('une lecture qui lève donne le groupe par défaut', () => {
		expect(readOpenChoice(KEYS, leve)).toBe('quotidien');
	});

	it('une écriture qui lève ne propage rien', () => {
		expect(() => writeOpenChoice('mensuel', leve)).not.toThrow();
	});

	it('pas de stockage du tout : défaut, et écriture sans effet', () => {
		expect(readOpenChoice(KEYS, null)).toBe('quotidien');
		expect(() => writeOpenChoice(null, null)).not.toThrow();
	});

	it('l\'accès même à window.localStorage qui lève (SecurityError) : défaut, aucune exception', () => {
		const avant = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
		Object.defineProperty(globalThis, 'localStorage', {
			configurable: true,
			get() {
				throw new Error('SecurityError');
			},
		});
		try {
			// Sans stockage explicite : `defaultStorage()` lit le getter qui lève.
			expect(readOpenChoice(KEYS)).toBe('quotidien');
			expect(() => writeOpenChoice('mensuel')).not.toThrow();
		} finally {
			if (avant) Object.defineProperty(globalThis, 'localStorage', avant);
			else delete (globalThis as { localStorage?: unknown }).localStorage;
		}
	});
});

describe('writeOpenChoice', () => {
	it('écrit la clé du groupe, une seule écriture', () => {
		const { storage, writes } = memoire();
		writeOpenChoice('mensuel', storage);
		expect(writes).toEqual([[SIDEBAR_OPEN_KEY, 'mensuel']]);
	});

	it('écrit none pour « tout fermé »', () => {
		const { storage, writes } = memoire();
		writeOpenChoice(null, storage);
		expect(writes).toEqual([[SIDEBAR_OPEN_KEY, NONE]]);
	});

	it('n\'écrit jamais les anciennes clés (M10)', () => {
		const { storage, writes } = memoire({ [LEGACY_PREFIX + 'quotidien']: 'false' });
		writeOpenChoice('administration', storage);
		expect(writes.every(([k]) => k === SIDEBAR_OPEN_KEY)).toBe(true);
	});
});

describe('entreeCourante (120-5a, #1881)', () => {
	const HREFS = ['/', '/invoices', '/invoices/due-dates', '/bank-import', '/bank-import/profiles'];

	it.each([
		['/', '/'],
		['/invoices', '/invoices'],
		['/invoices/42', '/invoices'],
		['/invoices/42/edit', '/invoices'],
		['/invoices/due-dates', '/invoices/due-dates'],
		['/bank-import/profiles', '/bank-import/profiles'],
		['/bank-import/profiles/new', '/bank-import/profiles'],
	])('%s mène à %s', (pathname, attendu) => {
		expect(entreeCourante(HREFS, pathname)).toBe(attendu);
	});

	it.each(['/invoicesX', '/users', '/invoice'])('%s ne mène à aucune entrée', (pathname) => {
		expect(entreeCourante(HREFS, pathname)).toBeNull();
	});

	it('l’ordre des adresses ne change rien : la plus longue l’emporte', () => {
		expect(entreeCourante([...HREFS].reverse(), '/invoices/due-dates')).toBe('/invoices/due-dates');
	});
});
