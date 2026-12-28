/**
 * Lecture d'un PDF pour l'aperçu — Story 41-7. **Le seul fichier qui importe pdf.js**, chargé à la demande
 * par `PdfPages.svelte` : rien n'est téléchargé avant le premier aperçu d'un PDF.
 *
 * ⛔ **Règle de conception : l'aperçu est inerte, ni lien actif ni script.** Chaque page se dessine sur un
 * canevas. pdf.js n'ajoute au document que de quoi dessiner : les polices du PDF (`document.fonts`) et, pour
 * certains effets, un `<svg>` caché de filtres. Ne jamais importer d'ici les couches de texte,
 * d'annotations ou de formulaire de pdf.js, son visualiseur, ni son bac à sable de scripts.
 *
 * pdf.js reçoit les **octets**, non une URL : la CSP (`connect-src 'self'`) interdit de relire une URL
 * `blob:`. Le worker et les fichiers d'appoint viennent de Kesh (`scripts/copy-pdfjs-assets.js`).
 */
import {
	AnnotationMode,
	getDocument,
	GlobalWorkerOptions,
	PDFWorker,
	version,
	type PDFDocumentProxy,
} from 'pdfjs-dist/legacy/build/pdf.mjs';
import workerUrl from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url';
import { A4, canvasScale, type PageSize } from './pdf-geometry';

GlobalWorkerOptions.workerSrc = workerUrl;

/** Le dossier des fichiers d'appoint ; la version y est, pour ne jamais lire ceux d'une version d'avant. */
const ASSETS = `/pdfjs/${version}/`;

/**
 * Le temps laissé au worker pour finir de lui-même ; au-delà, il est arrêté net (ms). Les polices du PDF et le
 * `<svg>` de filtres restent alors dans la page, inertes, jusqu'à son rechargement.
 */
export const CLOSE_TIMEOUT_MS = 1_000;

export interface PdfDrawing {
	/**
	 * Résolue une fois le dessin fini ; rejetée s'il échoue ou s'il est annulé. ⚠️ Un élément que pdf.js ne sait pas
	 * décoder (une image, par exemple) manque sans rejet : l'original fait foi.
	 */
	done: Promise<void>;
	cancel: () => void;
}

export interface PdfPageHandle extends PageSize {
	/** La page porte un champ de texte, de choix, une case ou un bouton radio. */
	hasFormField: boolean;
	/** Dessine la page sur `canvas`, pour un affichage large de `cssWidth` pixels CSS. */
	draw: (canvas: HTMLCanvasElement, cssWidth: number) => PdfDrawing;
}

export interface PdfFile {
	pageCount: number;
	/** La taille présumée des pages pas encore lues. */
	firstPageSize: PageSize;
	page: (number: number) => Promise<PdfPageHandle>;
}

export interface PdfOpening {
	file: Promise<PdfFile>;
	/** Arrête le worker et libère le document ; sans effet la seconde fois. */
	close: () => void;
}

/** Ouvre un PDF. ⚠️ pdf.js transfère `data` à son worker : le tableau est vide ensuite. */
export function openPdf(data: Uint8Array): PdfOpening {
	// Un worker par document, créé ici pour pouvoir l'arrêter même quand il ne répond plus.
	const worker = new PDFWorker();
	const task = getDocument({
		data,
		worker,
		// C'est le défaut ; écrit pour être tenu par un test.
		enableXfa: false,
		// Sinon Chromium garde la mémoire des images numérisées après la fermeture.
		isImageDecoderSupported: false,
		disableWorkerRendering: true,
		cMapUrl: `${ASSETS}cmaps/`,
		standardFontDataUrl: `${ASSETS}standard_fonts/`,
		wasmUrl: `${ASSETS}wasm/`,
		iccUrl: `${ASSETS}iccs/`,
	});
	let closed = false;
	return {
		file: task.promise.then(describe),
		close() {
			if (closed) return;
			closed = true;
			const timeout = new Promise((resolve) => setTimeout(resolve, CLOSE_TIMEOUT_MS));
			void Promise.race([task.destroy(), timeout])
				.catch(() => {})
				.finally(() => worker.destroy());
		},
	};
}

async function describe(document: PDFDocumentProxy): Promise<PdfFile> {
	if (document.numPages < 1) throw new Error('PDF sans page');
	let firstPageSize = A4;
	try {
		const { width, height } = (await document.getPage(1)).getViewport({ scale: 1 });
		firstPageSize = { width, height };
	} catch {
		// Une première page illisible le dira à sa place ; les autres se montrent.
	}
	return {
		pageCount: document.numPages,
		firstPageSize,
		page: (number) => readPage(document, number),
	};
}

async function readPage(document: PDFDocumentProxy, number: number): Promise<PdfPageHandle> {
	const page = await document.getPage(number);
	const { width, height } = page.getViewport({ scale: 1 });
	const annotations: FieldAnnotation[] = await page.getAnnotations();
	return {
		width,
		height,
		hasFormField: annotations.some(isFormField),
		draw(canvas, cssWidth) {
			const scale = canvasScale({ width, height }, cssWidth, window.devicePixelRatio || 1);
			const viewport = page.getViewport({ scale });
			canvas.width = Math.max(1, Math.floor(viewport.width));
			canvas.height = Math.max(1, Math.floor(viewport.height));
			// `ENABLE` : ce qui porte une apparence (tampon, note, champ) se dessine sur le canevas, sans élément dans
			// la page. Une note sans apparence, ou un formulaire XFA pur, peut manquer : l'original fait foi.
			const task = page.render({ canvas, viewport, annotationMode: AnnotationMode.ENABLE });
			return {
				// Dessinée, en échec ou annulée, la page rend ses images décodées.
				done: task.promise.finally(() => page.cleanup()),
				cancel() {
					task.cancel();
					page.cleanup();
				},
			};
		},
	};
}

interface FieldAnnotation {
	subtype?: string;
	fieldType?: string | null;
	checkBox?: boolean;
	radioButton?: boolean;
}

/**
 * Un champ dont l'aperçu peut mal montrer la valeur. Lu sur la page, et non dans la liste des champs du
 * document, qui peut être vide alors que la page en porte.
 */
function isFormField(a: FieldAnnotation): boolean {
	return (
		a.subtype === 'Widget' &&
		(a.fieldType === 'Tx' || a.fieldType === 'Ch' || a.checkBox === true || a.radioButton === true)
	);
}

export type PdfRefusal = 'password' | 'unreadable';

/** Pourquoi `openPdf` a échoué : un mot de passe, ou tout autre motif. */
export function refusalOf(err: unknown): PdfRefusal {
	return (err as { name?: string } | undefined)?.name === 'PasswordException' ? 'password' : 'unreadable';
}
