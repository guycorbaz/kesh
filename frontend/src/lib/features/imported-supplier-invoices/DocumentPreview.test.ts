// Story 30-2a (AC6, T-a5) — l'aperçu d'un document à traiter.
//
// i18nMsg rend son repli : les textes vérifiés sont ceux du repli français, qui égale
// le catalogue fr-CH.

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, waitFor, cleanup, fireEvent } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_key: string, fallback: string) => fallback,
}));

// Story 41-7 — le lecteur PDF est simulé : jsdom n'a ni canevas ni worker.
const openPdf = vi.hoisted(() => vi.fn());
vi.mock('./pdf-reader', () => ({ openPdf, refusalOf: () => 'unreadable' }));

vi.mock('$lib/shared/utils/download', () => ({ triggerDownload: vi.fn() }));

import { triggerDownload } from '$lib/shared/utils/download';
import DocumentPreview from './DocumentPreview.svelte';
import DocumentPreviewHost from './DocumentPreviewHost.test.svelte';
import { NOM_TROMPEUR, expectNomLisible } from '$lib/shared/utils/nom-trompeur.test-helper';

let created: string[];
let revoked: string[];

beforeEach(() => {
	created = [];
	revoked = [];
	let n = 0;
	vi.spyOn(URL, 'createObjectURL').mockImplementation(() => {
		const url = `blob:doc-${++n}`;
		created.push(url);
		return url;
	});
	vi.spyOn(URL, 'revokeObjectURL').mockImplementation((url: string) => {
		revoked.push(url);
	});
	openPdf.mockReset();
	openPdf.mockReturnValue({ file: new Promise(() => {}), close: () => {} });
});

afterEach(() => {
	cleanup();
	vi.restoreAllMocks();
});

function blob(type: string): Blob {
	return new Blob(['x'], { type });
}

describe('DocumentPreview', () => {
	it('affiche un état de chargement tant que le document n’est pas lu', () => {
		const { getByTestId } = render(DocumentPreview, {
			load: () => new Promise<Blob>(() => {}),
			fileName: 'facture.png',
		});
		expect(getByTestId('document-preview-loading').textContent).toMatch(/Chargement/);
	});

	it('un PNG ou un JPEG s’affiche en <img>, URL blob:, texte alternatif = nom du fichier', async () => {
		for (const type of ['image/png', 'image/jpeg']) {
			const { findByTestId, unmount } = render(DocumentPreview, {
				load: () => Promise.resolve(blob(type)),
				fileName: 'ticket.png',
			});
			const img = (await findByTestId('document-preview-image')) as HTMLImageElement;
			expect(img.getAttribute('src')).toMatch(/^blob:/);
			expect(img.getAttribute('alt')).toBe('ticket.png');
			unmount();
		}
	});

	it('Story 41-7 — un PDF : aucune URL blob:, aucun élément actif, les octets lus (mutation : `<iframe>` remise)', async () => {
		const { findByTestId, container } = render(DocumentPreview, {
			load: () => Promise.resolve(blob('application/pdf; charset=binary')),
			fileName: 'facture-mai.pdf',
		});
		await findByTestId('document-preview-pdf');
		await waitFor(() => expect(openPdf).toHaveBeenCalledTimes(1));
		expect(Array.from(openPdf.mock.calls[0][0] as Uint8Array)).toEqual([120]);
		expect(container.querySelector('a, form, input, iframe, object, embed, script')).toBeNull();
		expect(created).toEqual([]);
	});

	it('Story 41-7 — une image ne charge pas le lecteur PDF', async () => {
		const { findByTestId } = render(DocumentPreview, {
			load: () => Promise.resolve(blob('image/png')),
			fileName: 'ticket.png',
		});
		await findByTestId('document-preview-image');
		expect(openPdf).not.toHaveBeenCalled();
	});

	it('tout autre type : un bouton « Télécharger » seulement, ni lien ni URL avant le clic (mutation : `<a href>` remis)', async () => {
		const document = blob('text/html');
		const { findByTestId, queryByTestId, container } = render(DocumentPreview, {
			load: () => Promise.resolve(document),
			fileName: 'page.html',
		});
		const button = await findByTestId('document-preview-download');
		expect(button.textContent).toMatch(/Télécharger/);
		expect(container.querySelector('a, iframe, object, embed, form')).toBeNull();
		expect(created).toEqual([]);
		await fireEvent.click(button);
		expect(triggerDownload).toHaveBeenCalledExactlyOnceWith(document, 'page.html');
		expect(queryByTestId('document-preview-pdf')).toBeNull();
		expect(queryByTestId('document-preview-image')).toBeNull();
	});

	it('410 SOURCE_DOCUMENT_GONE : fichier absent ou altéré, et qui peut le rétablir (120-7c)', async () => {
		const { findByTestId } = render(DocumentPreview, {
			load: () =>
				Promise.reject({ code: 'SOURCE_DOCUMENT_GONE', status: 410, message: 'gone' }),
			fileName: 'perdu.pdf',
		});
		expect((await findByTestId('document-preview-gone')).textContent).toMatch(
			/manque ou n’est plus celui d’origine : un administrateur peut le recopier/,
		);
	});

	it('toute autre erreur : un état d’erreur, distinct du 410', async () => {
		const { findByTestId, queryByTestId } = render(DocumentPreview, {
			load: () => Promise.reject(new Error('réseau')),
			fileName: 'x.pdf',
		});
		expect((await findByTestId('document-preview-error')).textContent).toMatch(
			/pas pu être affiché/,
		);
		expect(queryByTestId('document-preview-gone')).toBeNull();
	});

	it('révoque l’URL blob: à la destruction (M-a9)', async () => {
		const { findByTestId, unmount } = render(DocumentPreview, {
			load: () => Promise.resolve(blob('image/png')),
			fileName: 'a.png',
		});
		await findByTestId('document-preview-image');
		expect(created).toEqual(['blob:doc-1']);
		expect(revoked).toEqual([]);
		unmount();
		expect(revoked).toEqual(['blob:doc-1']);
	});

	it('révoque l’URL précédente au changement de document (M-a9)', async () => {
		const { findByTestId, rerender } = render(DocumentPreview, {
			load: () => Promise.resolve(blob('image/png')),
			fileName: 'a.png',
		});
		await findByTestId('document-preview-image');
		await rerender({ load: () => Promise.resolve(blob('application/pdf')), fileName: 'b.pdf' });
		await findByTestId('document-preview-pdf');
		expect(created).toEqual(['blob:doc-1']);
		await waitFor(() => expect(revoked).toEqual(['blob:doc-1']));
	});

	/** Une lecture dont le test choisit le moment de la fin. */
	function deferred(): {
		promise: Promise<Blob>;
		resolve: (b: Blob) => void;
		reject: (e: unknown) => void;
	} {
		let resolve!: (b: Blob) => void;
		let reject!: (e: unknown) => void;
		const promise = new Promise<Blob>((res, rej) => {
			resolve = res;
			reject = rej;
		});
		return { promise, resolve, reject };
	}

	it('course : la lecture du document précédent, finie APRÈS le changement, n’est ni affichée ni convertie en URL (M-a16)', async () => {
		const a = deferred();
		const { findByTestId, queryByTestId, rerender } = render(DocumentPreview, {
			load: () => a.promise,
			fileName: 'a.png',
		});
		// On change de document pendant que la lecture de A est en cours.
		await rerender({ load: () => Promise.resolve(blob('application/pdf')), fileName: 'b.pdf' });
		await findByTestId('document-preview-pdf');
		expect(created).toEqual([]);
		// A finit maintenant : ni URL créée (elle ne serait jamais révoquée), ni A affiché.
		a.resolve(blob('image/png'));
		await a.promise;
		await new Promise((r) => setTimeout(r, 0));
		expect(created).toEqual([]);
		expect(queryByTestId('document-preview-image')).toBeNull();
		expect(await findByTestId('document-preview-pdf')).toBeTruthy();
	});

	it('course : l’échec tardif de la lecture du document précédent n’efface pas l’aperçu du suivant (M-a16b)', async () => {
		const a = deferred();
		const { findByTestId, queryByTestId, rerender } = render(DocumentPreview, {
			load: () => a.promise,
			fileName: 'a.pdf',
		});
		await rerender({ load: () => Promise.resolve(blob('image/png')), fileName: 'b.png' });
		await findByTestId('document-preview-image');
		a.reject({ code: 'SOURCE_DOCUMENT_GONE', status: 410, message: 'gone' });
		await a.promise.catch(() => {});
		await new Promise((r) => setTimeout(r, 0));
		expect(queryByTestId('document-preview-gone')).toBeNull();
		expect(queryByTestId('document-preview-image')).not.toBeNull();
	});
});

describe('DocumentPreview — Story 55-3b (AC-4), la propriété facultative `errorMessage`', () => {
	const gone = { code: 'SOURCE_DOCUMENT_GONE', status: 410, message: 'gone' };

	it('présente et rendant une chaîne : l’état d’erreur porte ce texte, même pour SOURCE_DOCUMENT_GONE', async () => {
		for (const err of [new Error('x'), gone]) {
			const { findByTestId, queryByTestId, unmount } = render(DocumentPreview, {
				load: () => Promise.reject(err),
				fileName: 'f.pdf',
				errorMessage: () => 'Texte de l’appelant',
			});
			expect((await findByTestId('document-preview-error')).textContent?.trim()).toBe(
				'Texte de l’appelant',
			);
			expect(queryByTestId('document-preview-gone')).toBeNull();
			unmount();
		}
	});

	it('présente et rendant `undefined` : le comportement d’avant (gone, puis texte fixe)', async () => {
		const a = render(DocumentPreview, {
			load: () => Promise.reject(gone),
			fileName: 'f.pdf',
			errorMessage: () => undefined,
		});
		expect(await a.findByTestId('document-preview-gone')).toBeTruthy();
		a.unmount();
		const b = render(DocumentPreview, {
			load: () => Promise.reject(new Error('x')),
			fileName: 'f.pdf',
			errorMessage: () => undefined,
		});
		expect((await b.findByTestId('document-preview-error')).textContent).toMatch(/n’a pas pu être affiché/);
	});

	it('absente : le comportement d’avant', async () => {
		const { findByTestId } = render(DocumentPreview, {
			load: () => Promise.reject(new Error('x')),
			fileName: 'f.pdf',
		});
		expect((await findByTestId('document-preview-error')).textContent).toMatch(/n’a pas pu être affiché/);
	});

	it('une autre fonction `errorMessage` au rendu suivant ne relance pas la lecture (une lecture)', async () => {
		const load = vi.fn(() => Promise.resolve(blob('application/pdf')));
		const { findByTestId, rerender } = render(DocumentPreviewHost, {
			load,
			errorMessage: () => 'a',
		});
		await findByTestId('document-preview-pdf');
		await rerender({ load, errorMessage: () => 'b' });
		await new Promise((r) => setTimeout(r, 0));
		expect(load).toHaveBeenCalledTimes(1);
	});
});

// Story 120-7a (#2284) — un ancien nom trompeur se lit dans l’ordre de ses caractères.
describe('DocumentPreview — nom trompeur (Story 120-7a, #2284)', () => {
	it('le texte alternatif de l’image (mutation : `isolateName` retiré)', async () => {
		const { findByTestId } = render(DocumentPreview, {
			load: () => Promise.resolve(blob('image/png')),
			fileName: NOM_TROMPEUR,
		});
		expectNomLisible((await findByTestId('document-preview-image')).getAttribute('alt'));
	});
});
