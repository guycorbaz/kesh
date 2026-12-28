// Story 41-7 (AC1, AC5, AC6) — le seul fichier qui parle à pdf.js : options passées, champs reconnus,
// refus distingués, fermeture. pdf.js est simulé ; le rendu réel est à l'E2E.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const stopWorker = vi.hoisted(() => vi.fn());
const pdfjs = vi.hoisted(() => ({
	getDocument: vi.fn(),
	GlobalWorkerOptions: { workerSrc: '' },
	AnnotationMode: { DISABLE: 0, ENABLE: 1, ENABLE_FORMS: 2, ENABLE_STORAGE: 3 },
	version: '9.9.9',
	PDFWorker: vi.fn(function (this: { destroy: () => void }) {
		this.destroy = stopWorker;
	}),
}));
vi.mock('pdfjs-dist/legacy/build/pdf.mjs', () => pdfjs);
vi.mock('pdfjs-dist/legacy/build/pdf.worker.min.mjs?url', () => ({ default: '/worker.mjs' }));

import { CLOSE_TIMEOUT_MS, openPdf, refusalOf } from './pdf-reader';

const BYTES = new Uint8Array([1, 2, 3]);
const destroy = vi.fn(async () => {});
const render = vi.fn((_: Record<string, unknown>) => ({ promise: Promise.resolve(), cancel: vi.fn() }));
const cleanup = vi.fn();
let annotations: Record<string, unknown>[];

function documentOf(numPages: number, broken = 0) {
	return {
		numPages,
		getPage: async (number: number) => {
			if (number === broken) throw new Error('page illisible');
			return {
			getViewport: ({ scale }: { scale: number }) => ({ width: 600 * scale, height: 800 * scale }),
			getAnnotations: async () => annotations,
			render,
			cleanup,
			};
		},
	};
}

beforeEach(() => {
	vi.clearAllMocks();
	annotations = [];
	destroy.mockResolvedValue(undefined);
	pdfjs.getDocument.mockReturnValue({ promise: Promise.resolve(documentOf(3)), destroy });
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllGlobals();
});

describe('openPdf', () => {
	it('passe à pdf.js exactement les options de la fiche, tout servi par Kesh (mutation : `enableXfa` retiré)', async () => {
		await openPdf(BYTES).file;
		expect(pdfjs.getDocument).toHaveBeenCalledExactlyOnceWith({
			data: BYTES,
			worker: pdfjs.PDFWorker.mock.instances[0],
			enableXfa: false,
			isImageDecoderSupported: false,
			disableWorkerRendering: true,
			cMapUrl: '/pdfjs/9.9.9/cmaps/',
			standardFontDataUrl: '/pdfjs/9.9.9/standard_fonts/',
			wasmUrl: '/pdfjs/9.9.9/wasm/',
			iccUrl: '/pdfjs/9.9.9/iccs/',
		});
		expect(pdfjs.GlobalWorkerOptions.workerSrc).toBe('/worker.mjs');
	});

	it('dessine les annotations sur le canevas, sans couche (mutation : `annotationMode` à `DISABLE`)', async () => {
		const file = await openPdf(BYTES).file;
		expect(file).toMatchObject({ pageCount: 3, firstPageSize: { width: 600, height: 800 } });
		const canvas = document.createElement('canvas');
		await (await file.page(2)).draw(canvas, 300).done;
		expect(render).toHaveBeenCalledTimes(1);
		expect(Object.keys(render.mock.calls[0][0]).sort()).toEqual(['annotationMode', 'canvas', 'viewport']);
		expect(render.mock.calls[0][0].annotationMode).toBe(pdfjs.AnnotationMode.ENABLE);
		expect([canvas.width, canvas.height]).toEqual([300, 400]);
	});

	it('reconnaît un champ aux éléments de la page : texte, choix, case, radio ; non bouton, signature ni lien', async () => {
		const file = await openPdf(BYTES).file;
		const cases: [Record<string, unknown>, boolean][] = [
			[{ subtype: 'Widget', fieldType: 'Tx' }, true],
			[{ subtype: 'Widget', fieldType: 'Ch' }, true],
			[{ subtype: 'Widget', fieldType: 'Btn', checkBox: true }, true],
			[{ subtype: 'Widget', fieldType: 'Btn', radioButton: true }, true],
			[{ subtype: 'Widget', fieldType: 'Btn', pushButton: true }, false],
			[{ subtype: 'Widget', fieldType: 'Sig' }, false],
			[{ subtype: 'Link' }, false],
		];
		for (const [annotation, expected] of cases) {
			annotations = [annotation];
			expect((await file.page(1)).hasFormField, JSON.stringify(annotation)).toBe(expected);
		}
	});

	it('un document sans page est refusé', async () => {
		pdfjs.getDocument.mockReturnValue({ promise: Promise.resolve(documentOf(0)), destroy });
		await expect(openPdf(BYTES).file).rejects.toThrow();
	});

	it('une première page illisible n’empêche pas les autres (mutation : lecture de la page 1 non protégée)', async () => {
		pdfjs.getDocument.mockReturnValue({ promise: Promise.resolve(documentOf(3, 1)), destroy });
		const file = await openPdf(BYTES).file;
		expect(file).toMatchObject({ pageCount: 3, firstPageSize: { width: 595, height: 842 } });
		await expect(file.page(1)).rejects.toThrow();
		expect((await file.page(2)).width).toBe(600);
	});

	it('à une densité de 2, le canevas est deux fois plus large que son affichage', async () => {
		vi.stubGlobal('devicePixelRatio', 2);
		const canvas = document.createElement('canvas');
		(await (await openPdf(BYTES).file).page(1)).draw(canvas, 300);
		expect(canvas.width).toBe(600);
	});

	it('dessinée, en échec ou annulée, la page rend ses images (mutation : `cleanup` au succès seulement)', async () => {
		const page = await (await openPdf(BYTES).file).page(1);
		await page.draw(document.createElement('canvas'), 300).done;
		expect(cleanup).toHaveBeenCalledTimes(1);

		const cancel = vi.fn();
		render.mockReturnValueOnce({ promise: Promise.reject(new Error('échec')), cancel });
		await expect(page.draw(document.createElement('canvas'), 300).done).rejects.toThrow();
		expect(cleanup).toHaveBeenCalledTimes(2);

		render.mockReturnValueOnce({ promise: new Promise<void>(() => {}), cancel });
		page.draw(document.createElement('canvas'), 300).cancel();
		expect(cancel).toHaveBeenCalledTimes(1);
		expect(cleanup).toHaveBeenCalledTimes(3);
	});

	it('fermer arrête le worker : dès sa réponse, au délai s’il ne répond pas, même en échec (mutation : attente sans borne)', async () => {
		vi.useFakeTimers();
		openPdf(BYTES).close();
		await vi.advanceTimersByTimeAsync(0);
		expect(stopWorker).toHaveBeenCalledTimes(1);

		destroy.mockRejectedValueOnce(new Error('fermé'));
		openPdf(BYTES).close();
		await vi.advanceTimersByTimeAsync(0);
		expect(stopWorker).toHaveBeenCalledTimes(2);

		destroy.mockReturnValueOnce(new Promise(() => {}));
		const stuck = openPdf(BYTES);
		stuck.close();
		stuck.close();
		await vi.advanceTimersByTimeAsync(CLOSE_TIMEOUT_MS - 1);
		expect(stopWorker).toHaveBeenCalledTimes(2);
		await vi.advanceTimersByTimeAsync(1);
		expect(stopWorker).toHaveBeenCalledTimes(3);
		expect(destroy).toHaveBeenCalledTimes(3);
	});
});

describe('refusalOf', () => {
	it('distingue le mot de passe de tout le reste', () => {
		expect(refusalOf(Object.assign(new Error('x'), { name: 'PasswordException' }))).toBe('password');
		expect(refusalOf(Object.assign(new Error('x'), { name: 'InvalidPDFException' }))).toBe('unreadable');
		expect(refusalOf(undefined)).toBe('unreadable');
	});
});
