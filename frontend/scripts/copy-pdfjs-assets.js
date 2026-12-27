/**
 * Copie dans `static/pdfjs/<version>/` les fichiers que pdf.js lit à la demande : cartes de caractères,
 * polices standard, profil de couleur et décodeurs d'images numérisées, avec leurs licences.
 *
 * Lancé par `prebuild` et `predev` (`package.json`), donc aussi par la construction de l'image Docker. La
 * version, lue dans le paquet, est dans le chemin : un navigateur ne peut pas garder les fichiers d'une
 * version d'avant. Le dossier est vidé d'abord, et la construction **échoue** si un fichier manque : Kesh
 * répond sa page d'accueil à un fichier statique absent, et une page numérisée resterait blanche sans message.
 *
 * Monter pdf.js : changer la version exacte dans `package.json`, relancer `npm install`, puis les tests
 * `copy-pdfjs-assets`, `pdf-reader` et l'E2E `document-preview-readonly`.
 */
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

/** Le bac à sable de scripts de pdf.js : l'aperçu est inerte, il n'est jamais livré. */
const SCRIPTING = /quickjs/i;

/** Les fichiers sans lesquels un PDF s'afficherait mal ou pas du tout ; un de chaque famille au moins. */
export const REQUIRED = [
	'LICENSE',
	'cmaps/LICENSE',
	'cmaps/Adobe-Japan1-UCS2.bcmap',
	'cmaps/UniJIS-UTF16-H.bcmap',
	'iccs/CGATS001Compat-v2-micro.icc',
	'iccs/LICENSE',
	'standard_fonts/FoxitDingbats.pfb',
	'standard_fonts/FoxitFixed.pfb',
	'standard_fonts/FoxitSerif.pfb',
	'standard_fonts/FoxitSymbol.pfb',
	'standard_fonts/LICENSE_FOXIT',
	'standard_fonts/LICENSE_LIBERATION',
	'standard_fonts/LiberationSans-Regular.ttf',
	'wasm/LICENSE_JBIG2',
	'wasm/LICENSE_OPENJPEG',
	'wasm/LICENSE_QCMS',
	'wasm/jbig2.wasm',
	'wasm/openjpeg.wasm',
	'wasm/qcms_bg.wasm',
];

/**
 * @param {string} source le paquet `pdfjs-dist`
 * @param {string} target le dossier `static/pdfjs`
 * @returns {string} le dossier écrit
 */
export function copyPdfjsAssets(source, target) {
	const { version } = JSON.parse(readFileSync(join(source, 'package.json'), 'utf8'));
	rmSync(target, { recursive: true, force: true });
	const out = join(target, version);
	mkdirSync(out, { recursive: true });
	for (const dir of ['cmaps', 'iccs', 'standard_fonts', 'wasm']) {
		if (!existsSync(join(source, dir))) throw new Error(`pdf.js ${version} : dossier absent, ${dir}`);
		cpSync(join(source, dir), join(out, dir), { recursive: true, filter: (from) => !SCRIPTING.test(basename(from)) });
	}
	for (const name of readdirSync(source).filter((n) => n.startsWith('LICENSE'))) {
		cpSync(join(source, name), join(out, name));
	}
	const missing = REQUIRED.filter((name) => !existsSync(join(out, name)));
	if (missing.length > 0) throw new Error(`pdf.js ${version} : fichiers absents, ${missing.join(', ')}`);
	return out;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
	const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
	console.log(`pdf.js : ${copyPdfjsAssets(join(root, 'node_modules/pdfjs-dist'), join(root, 'static/pdfjs'))}`);
}
