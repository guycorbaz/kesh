// @vitest-environment node
// Story 41-7 (AC9) — la copie des fichiers d'appoint de pdf.js : complète, versionnée, ou en échec.
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { copyPdfjsAssets, REQUIRED } from '../../../scripts/copy-pdfjs-assets.js';

const PACKAGE = join(process.cwd(), 'node_modules/pdfjs-dist');
const { version } = JSON.parse(readFileSync(join(PACKAGE, 'package.json'), 'utf8')) as { version: string };
let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), 'pdfjs-assets-'));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe('copyPdfjsAssets', () => {
	it('copie tout ce qu’il faut sous la version du paquet, sans le bac à sable de scripts, et vide l’ancien', () => {
		mkdirSync(join(dir, 'out/0.0.1'), { recursive: true });
		copyPdfjsAssets(PACKAGE, join(dir, 'out'));
		expect(readdirSync(join(dir, 'out'))).toEqual([version]);
		for (const name of REQUIRED) expect(existsSync(join(dir, 'out', version, name)), name).toBe(true);
		expect(readdirSync(join(dir, 'out', version, 'wasm')).filter((n) => /quickjs/i.test(n))).toEqual([]);
	});

	it('échoue en nommant le fichier absent', () => {
		const source = join(dir, 'paquet');
		mkdirSync(source);
		for (const part of ['package.json', 'LICENSE', 'cmaps', 'iccs', 'standard_fonts', 'wasm']) {
			cpSync(join(PACKAGE, part), join(source, part), { recursive: true });
		}
		rmSync(join(source, 'wasm/jbig2.wasm'));
		expect(() => copyPdfjsAssets(source, join(dir, 'out'))).toThrow('wasm/jbig2.wasm');
		rmSync(join(source, 'cmaps'), { recursive: true });
		expect(() => copyPdfjsAssets(source, join(dir, 'out'))).toThrow('cmaps');
	});

	it('échoue si le paquet n’est pas installé', () => {
		expect(() => copyPdfjsAssets(join(dir, 'absent'), join(dir, 'out'))).toThrow();
	});
});
