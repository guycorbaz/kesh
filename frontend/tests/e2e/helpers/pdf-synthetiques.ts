/**
 * PDF synthétiques des tests de l'aperçu — Story 41-7. Écrits à la main, sans fichier binaire au dépôt.
 * Les rectangles sont en points PDF, origine en bas à gauche de la page.
 */

export type Rect = readonly [x: number, y: number, width: number, height: number];

/** Un PDF valide, table des positions comprise. L'objet 1 est le catalogue. */
export function ecrirePdf(objects: (string | Buffer)[]): Buffer {
	const parts: Buffer[] = [Buffer.from('%PDF-1.7\n', 'latin1')];
	const offsets: number[] = [];
	let length = parts[0].length;
	const push = (b: Buffer) => {
		parts.push(b);
		length += b.length;
	};
	objects.forEach((o, i) => {
		offsets.push(length);
		push(Buffer.concat([latin(`${i + 1} 0 obj\n`), typeof o === 'string' ? latin(o) : o, latin('\nendobj\n')]));
	});
	const start = length;
	push(
		latin(
			`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n` +
				offsets.map((o) => `${String(o).padStart(10, '0')} 00000 n \n`).join('') +
				`trailer\n<</Size ${objects.length + 1}/Root 1 0 R>>\nstartxref\n${start}\n%%EOF\n`,
		),
	);
	return Buffer.concat(parts);
}

const latin = (s: string) => Buffer.from(s, 'latin1');

function flux(dict: string, data: string | Buffer): Buffer {
	const body = typeof data === 'string' ? latin(data) : data;
	return Buffer.concat([latin(`<<${dict}/Length ${body.length}>>\nstream\n`), body, latin('\nendstream')]);
}

const POLICE = '<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>';
const PAGES = '<</Type/Pages/Kids[3 0 R]/Count 1>>';

/** L'adresse que porte le PDF interactif : aucun service n'y répond. */
export const ADRESSE_EXTERNE = 'https://exterieur.example.invalid/';

/** Où cliquer dans le PDF interactif : un rectangle par élément, chacun posé sur un fond de couleur. */
export const ELEMENTS_INTERACTIFS: readonly Rect[] = [
	[10, 90, 120, 60],
	[140, 90, 120, 60],
	[270, 90, 120, 60],
	[10, 10, 180, 60],
	[200, 10, 190, 60],
];

/** PDF interactif synthétique (une page de 400 × 160) : sert à prouver que l'aperçu ne crée aucun élément. */
export function pdfInteractif(): Buffer {
	const script = '<</S/JavaScript/JS(app.alert\\("essai"\\))>>';
	const rects = ELEMENTS_INTERACTIFS.map(([x, y, w, h]) => `[${x} ${y} ${x + w} ${y + h}]`);
	return ecrirePdf([
		`<</Type/Catalog/Pages 2 0 R/OpenAction ${script}/AcroForm<</Fields[8 0 R 9 0 R]/DA(/F 12 Tf 0 g)/DR<</Font<</F 5 0 R>>>>>>>>`,
		PAGES,
		'<</Type/Page/Parent 2 0 R/MediaBox[0 0 400 160]/Contents 4 0 R/Resources<</Font<</F 5 0 R>>>>/Annots[6 0 R 7 0 R 8 0 R 9 0 R 10 0 R]>>',
		flux('', `0.7 0.8 1 rg ${ELEMENTS_INTERACTIFS.map((r) => `${r.join(' ')} re f`).join(' ')}`),
		POLICE,
		`<</Type/Annot/Subtype/Link/Rect${rects[0]}/A<</S/URI/URI(${ADRESSE_EXTERNE}lien)>>>>`,
		`<</Type/Annot/Subtype/Link/Rect${rects[1]}/A ${script}>>`,
		`<</Type/Annot/Subtype/Widget/FT/Btn/Ff 65536/T(b)/F 4/P 3 0 R/Rect${rects[2]}/A<</S/SubmitForm/F(${ADRESSE_EXTERNE}envoi)>>>>`,
		`<</Type/Annot/Subtype/Widget/FT/Tx/T(t)/F 4/P 3 0 R/DA(/F 12 Tf 0 g)/Rect${rects[3]}/AA<</Fo ${script}>>>>`,
		`<</Type/Annot/Subtype/Link/Rect${rects[4]}/A<</S/GoToR/F(${ADRESSE_EXTERNE}autre.pdf)/D[0/Fit]/NewWindow true>>>>`,
	]);
}

/** Les endroits à relire dans `pdfFidele`. */
export const FIDELE = {
	helvetica: [20, 160, 200, 25] as Rect,
	symboles: [20, 120, 120, 25] as Rect,
	tampon: [240, 140, 140, 45] as Rect,
	caseCochee: [20, 60, 30, 30] as Rect,
	caseNonCochee: [80, 60, 30, 30] as Rect,
};

/** Polices non incorporées, un tampon, une case cochée et une case non cochée sans apparence `Off`. */
export function pdfFidele(): Buffer {
	const box = (r: Rect) => `[${r[0]} ${r[1]} ${r[0] + r[2]} ${r[1] + r[3]}]`;
	return ecrirePdf([
		'<</Type/Catalog/Pages 2 0 R/AcroForm<</Fields[8 0 R 9 0 R]>>>>',
		PAGES,
		'<</Type/Page/Parent 2 0 R/MediaBox[0 0 400 200]/Contents 4 0 R/Resources<</Font<</F 5 0 R/S 11 0 R>>>>/Annots[6 0 R 8 0 R 9 0 R]>>',
		flux('', 'BT /F 20 Tf 20 165 Td (Loyer 1234.50 CHF) Tj ET BT /S 20 Tf 20 125 Td (4lnu) Tj ET'),
		POLICE,
		`<</Type/Annot/Subtype/Stamp/F 4/Rect${box(FIDELE.tampon)}/AP<</N 7 0 R>>>>`,
		flux('/Type/XObject/Subtype/Form/BBox[0 0 140 45]', '1 0 0 rg 0 0 140 45 re f'),
		`<</Type/Annot/Subtype/Widget/FT/Btn/T(a)/V/Oui/AS/Oui/F 4/P 3 0 R/Rect${box(FIDELE.caseCochee)}/AP<</N<</Oui 10 0 R>>>>>>`,
		`<</Type/Annot/Subtype/Widget/FT/Btn/T(b)/V/Off/AS/Off/F 4/P 3 0 R/Rect${box(FIDELE.caseNonCochee)}/AP<</N<</Oui 10 0 R>>>>>>`,
		flux('/Type/XObject/Subtype/Form/BBox[0 0 30 30]', '0 g 5 5 20 20 re f'),
		'<</Type/Font/Subtype/Type1/BaseFont/ZapfDingbats>>',
	]);
}

/** Numérisation JBIG2, 720 × 320 pixels, en négatif : `/Decode[1 0]` rend le rectangle et le disque noirs. */
const JBIG2 =
	'AAAAADAAAQAAABMAAALQAAABQAAAAAAAAAAAAAAAAAAAASYAAQAAAZ0AAALQAAABQAAAAAAAAAAAAAEmoEsF/////////////5Bsb4QyQQC8hk6p5DIAr2P5DIA32H5DIBk2E8hkAqbGvIZANmyjyGQGpsK8hkA1bWPBA/BA/BA/BA/CD8ED8IPwg/BA/CD8IPwg/CD8IPwg/T8IPwg/T8IPwg/T8IP0/T8IP0/T8IP0/T9Pwg/T9P0/T9P0/T9P0/T9P0/T/9P0/T9P0//T9P0//T9P/0//T9P/0//T/9P/0//T/9P//0//T//9P///0///T////9P//////0///////////////////a//////9r////2v//a///9r//2v/a//9r/2v/a/9r/2v/a/9r2v/a/9r2v/a9r2v/a9r2va9r/2va9r2va9r2va9r2va9r2vDC9r2va8ML2va8ML2va8ML2vDC8ML2vDC8ML2vDC8MLwwvDC8MLwwvBgvDC8MLwYLwwvBgvBgvBgvBgvIZAamwryGQDZso8hkAqbGvIZAMmwnkMgDfYfkMgCvY/kMnVPIZIIBYj////////////8AEAEA==';

export const NUMERISATION = { noir: [60, 60, 90, 80] as Rect, blanc: [175, 60, 18, 80] as Rect };

function pdfImage(width: number, height: number, dict: string, data: Buffer): Buffer {
	return ecrirePdf([
		'<</Type/Catalog/Pages 2 0 R>>',
		PAGES,
		`<</Type/Page/Parent 2 0 R/MediaBox[0 0 ${width / 2 + 40} ${height / 2 + 40}]/Contents 4 0 R/Resources<</XObject<</I 5 0 R>>>>>>`,
		flux('', `q ${width / 2} 0 0 ${height / 2} 20 20 cm /I Do Q`),
		flux(`/Type/XObject/Subtype/Image/Width ${width}/Height ${height}${dict}`, data),
	]);
}

export const pdfNumerise = () =>
	pdfImage(
		720,
		320,
		'/ColorSpace/DeviceGray/BitsPerComponent 1/Filter/JBIG2Decode/Decode[1 0]',
		Buffer.from(JBIG2, 'base64'),
	);

/** Le PDF d'une image PNG (non entrelacée, sans transparence) : ses données y passent telles quelles. */
export function pdfDePng(png: Buffer): Buffer {
	const [width, height, depth, colorType] = [png.readUInt32BE(16), png.readUInt32BE(20), png[24], png[25]];
	const colors = { 0: 1, 2: 3 }[colorType];
	if (!colors || png[28] !== 0) throw new Error(`PNG non repris : type ${colorType}, entrelacement ${png[28]}`);
	const data: Buffer[] = [];
	for (let at = 8; at < png.length; ) {
		const size = png.readUInt32BE(at);
		if (png.toString('latin1', at + 4, at + 8) === 'IDAT') data.push(png.subarray(at + 8, at + 8 + size));
		at += size + 12;
	}
	return pdfImage(
		width,
		height,
		`/ColorSpace/${colors === 1 ? 'DeviceGray' : 'DeviceRGB'}/BitsPerComponent ${depth}/Filter/FlateDecode` +
			`/DecodeParms<</Predictor 15/Colors ${colors}/BitsPerComponent ${depth}/Columns ${width}>>`,
		Buffer.concat(data),
	);
}

/** Trois pages A4 ; la dernière porte un champ de texte que la liste des champs du document ne nomme pas. */
export function pdfAvecChamp(): Buffer {
	const page = (content: number, extra = '') =>
		`<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Contents ${content} 0 R/Resources<</Font<</F 9 0 R>>>>${extra}>>`;
	const texte = (n: number) => flux('', `BT /F 30 Tf 50 780 Td (Page ${n}) Tj ET 0.8 g 545 0 50 842 re f`);
	return ecrirePdf([
		'<</Type/Catalog/Pages 2 0 R/AcroForm<</Fields[]>>>>',
		'<</Type/Pages/Kids[3 0 R 4 0 R 5 0 R]/Count 3>>',
		page(6),
		page(7),
		page(8, '/Annots[10 0 R]'),
		texte(1),
		texte(2),
		texte(3),
		POLICE,
		'<</Type/Annot/Subtype/Widget/FT/Tx/T(montant)/V(12.50)/F 4/P 5 0 R/DA(/F 12 Tf 0 g)/Rect[50 600 250 630]>>',
	]);
}
