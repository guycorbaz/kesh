// Story 41-7 — l'aperçu d'un PDF, `pdf-reader` simulé : rien d'actif, refus, avis, zoom, libération.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';

vi.mock('$lib/shared/utils/i18n.svelte', () => ({
	i18nMsg: (_k: string, fallback: string, args?: Record<string, string | number>) =>
		fallback.replace(/\{ \$(\w+) \}/g, (_: string, k: string) => String(args?.[k] ?? '')),
}));
const reader = vi.hoisted(() => ({ openPdf: vi.fn() }));
vi.mock('./pdf-reader', () => ({
	openPdf: reader.openPdf,
	refusalOf: (e: { name?: string }) => (e?.name === 'PasswordException' ? 'password' : 'unreadable'),
}));
vi.mock('$lib/shared/utils/download', () => ({ triggerDownload: vi.fn() }));

import { triggerDownload } from '$lib/shared/utils/download';
import PdfPages from './PdfPages.svelte';
import { fakePdf, setPageNear, stubLayout } from './pdf-test-doubles';
import { NOM_TROMPEUR, expectNomLisible } from '$lib/shared/utils/nom-trompeur.test-helper';

const blob = () => new Blob(['%PDF-1.7'], { type: 'application/pdf' });
const show = () => render(PdfPages, { blob: blob(), fileName: 'facture-mai.pdf' });
const tick = () => new Promise((r) => setTimeout(r, 0));

beforeEach(() => {
	vi.clearAllMocks();
	stubLayout();
});
afterEach(() => {
	cleanup();
	vi.unstubAllGlobals();
	vi.restoreAllMocks();
});

describe('PdfPages — inerte et nommé', () => {
	it('un canevas par page, chacun nommé ; aucun lien, formulaire, cadre ni script', async () => {
		reader.openPdf.mockReturnValue(fakePdf({ pageCount: 2 }).opening);
		const r = show();
		expect((await r.findByRole('region')).getAttribute('aria-label')).toBe(
			'Aperçu de facture-mai.pdf, lecture seule',
		);
		expect(r.getAllByRole('img').map((e) => e.getAttribute('aria-label'))).toEqual(['Page 1 sur 2', 'Page 2 sur 2']);
		expect(r.container.querySelector('a, form, input, select, textarea, iframe, object, embed, script')).toBeNull();
		expect(r.getByRole('region').getAttribute('tabindex')).toBe('0');
		expect(r.getByTestId('pdf-preview-count').textContent?.trim()).toBe('Pages : 2');
	});

	it('*Télécharger* rend le document reçu, sous son nom', async () => {
		reader.openPdf.mockReturnValue(fakePdf().opening);
		const document = blob();
		const r = render(PdfPages, { blob: document, fileName: 'facture-mai.pdf' });
		await fireEvent.click(r.getByTestId('pdf-preview-download'));
		expect(triggerDownload).toHaveBeenCalledExactlyOnceWith(document, 'facture-mai.pdf');
	});
});

describe('PdfPages — refus et avis, annoncés', () => {
	const status = (r: ReturnType<typeof show>) => r.getByRole('status').textContent?.trim();

	it('chaque refus a sa phrase, et *Télécharger* reste (mutation : une seule phrase pour tout)', async () => {
		const close = vi.fn();
		const cases: [() => unknown, string][] = [
			[
				() => ({ file: Promise.reject(Object.assign(new Error(), { name: 'PasswordException' })), close }),
				'Ce PDF est protégé par un mot de passe. Téléchargez-le pour l’ouvrir.',
			],
			[
				() => ({ file: Promise.reject(new Error()), close }),
				'Ce PDF n’a pas pu être affiché. Téléchargez-le pour l’ouvrir avec un autre programme.',
			],
			[
				() => {
					throw new Error('ouverture refusée');
				},
				'Ce PDF n’a pas pu être affiché. Téléchargez-le pour l’ouvrir avec un autre programme.',
			],
		];
		for (const [i, [open, sentence]] of cases.entries()) {
			reader.openPdf.mockImplementation(open);
			const r = show();
			await r.findByTestId('pdf-preview-refusal');
			expect(status(r)).toBe(sentence);
			expect(r.getByTestId('pdf-preview-download')).toBeTruthy();
			expect(r.queryByRole('region')).toBeNull();
			expect(r.queryByTestId('pdf-preview-zoom-in')).toBeNull();
			// Un refus n'attend pas la fermeture pour rendre le worker.
			expect(close).toHaveBeenCalledTimes(i < 2 ? 1 : 0);
			r.unmount();
			close.mockClear();
		}
	});

	it('une page seule en échec le dit à sa place, les autres restent', async () => {
		const broken = [1];
		reader.openPdf.mockReturnValue(fakePdf({ pageCount: 2, broken }).opening);
		const r = show();
		expect((await r.findByTestId('pdf-preview-page-error')).textContent?.trim()).toBe(
			'La page 1 n’a pas pu être affichée. Téléchargez le PDF pour la voir.',
		);
		expect(r.getAllByRole('img').map((e) => e.getAttribute('aria-label'))).toEqual(['Page 2 sur 2']);
		// Son canevas, masqué, rend sa mémoire (mutation : `clear` retiré du `catch`).
		const canvas = r.container.querySelector<HTMLCanvasElement>('[data-page="1"] canvas')!;
		expect([canvas.width, canvas.height]).toEqual([0, 0]);
		// Un nouvel essai à chaque zoom (mutation : `failed` jamais remis à faux).
		broken.length = 0;
		await fireEvent.click(r.getByTestId('pdf-preview-zoom-in'));
		await waitFor(() => expect(r.queryByTestId('pdf-preview-page-error')).toBeNull());
		expect(r.getAllByRole('img')).toHaveLength(2);
	});

	it('l’avis paraît quand une page dessinée porte un champ, et reste (mutation : avis retiré)', async () => {
		stubLayout({ near: false });
		reader.openPdf.mockReturnValue(fakePdf({ pageCount: 2, fields: [2] }).opening);
		const r = show();
		await r.findByRole('region');
		setPageNear(1, true);
		await tick();
		expect(status(r)).toBe('');
		setPageNear(2, true);
		await waitFor(() =>
			expect(status(r)).toBe(
				'Ce PDF contient des champs de formulaire. L’aperçu peut ne pas les montrer tels qu’ils sont : téléchargez-le pour les vérifier.',
			),
		);
		setPageNear(2, false);
		await tick();
		expect(status(r)).toContain('champs de formulaire');
	});
});

describe('PdfPages — zoom et mémoire', () => {
	it('un zoom, puis un redimensionnement : un redessin chacun, à la largeur du cadre fois le zoom', async () => {
		const layout = stubLayout({ width: 601 });
		const pdf = fakePdf();
		reader.openPdf.mockReturnValue(pdf.opening);
		const r = show();
		await waitFor(() => expect(pdf.drawings).toHaveLength(1));
		expect(pdf.drawings[0].cssWidth).toBe(600);
		const level = () => r.getByTestId('pdf-preview-zoom-level');
		expect([level().getAttribute('aria-live'), level().textContent?.trim()]).toEqual(['polite', '100 %']);
		expect(r.getByTestId('pdf-preview-zoom-out').getAttribute('aria-disabled')).toBe('true');
		await fireEvent.click(r.getByTestId('pdf-preview-zoom-out'));
		expect(level().textContent?.trim()).toBe('100 %');
		await fireEvent.click(r.getByTestId('pdf-preview-zoom-in'));
		await waitFor(() => expect(pdf.drawings.map((d) => d.cssWidth)).toEqual([600, 750]));
		layout.resizeTo(501);
		layout.resizeTo(401);
		await waitFor(() => expect(pdf.drawings.map((d) => d.cssWidth)).toEqual([600, 750, 500]));
		for (let i = 0; i < 3; i++) await fireEvent.click(r.getByTestId('pdf-preview-zoom-in'));
		await waitFor(() => expect(pdf.drawings.at(-1)?.cssWidth).toBe(1200));
		// À la borne, le bouton reste au clavier (mutation : `disabled`).
		const plus = r.getByTestId('pdf-preview-zoom-in') as HTMLButtonElement;
		expect([plus.disabled, plus.getAttribute('aria-disabled')]).toEqual([false, 'true']);
		await fireEvent.click(plus);
		expect(level().textContent?.trim()).toBe('300 %');
	});

	it('une page éloignée est libérée : dessin annulé, canevas à zéro (mutation : libération retirée)', async () => {
		const pdf = fakePdf();
		reader.openPdf.mockReturnValue(pdf.opening);
		const r = show();
		await waitFor(() => expect(pdf.drawings).toHaveLength(1));
		const canvas = r.getByRole('img') as HTMLCanvasElement;
		expect(canvas.width).toBe(600);
		setPageNear(1, false);
		await waitFor(() => expect([canvas.width, canvas.height]).toEqual([0, 0]));
		expect(pdf.drawings[0].cancel).toHaveBeenCalledTimes(1);
		setPageNear(1, true);
		await waitFor(() => expect(pdf.drawings).toHaveLength(2));
	});

	it('fermer arrête la lecture et vide les canevas (mutation : `close` retiré)', async () => {
		const pdf = fakePdf();
		reader.openPdf.mockReturnValue(pdf.opening);
		const r = show();
		const canvas = (await r.findByRole('img')) as HTMLCanvasElement;
		await waitFor(() => expect(canvas.width).toBe(600));
		r.unmount();
		expect(pdf.close).toHaveBeenCalledTimes(1);
		expect(canvas.width).toBe(0);
	});

	it('fermé pendant l’ouverture : aucune réponse tardive n’est affichée, la lecture est arrêtée', async () => {
		let fail!: (e: Error) => void;
		const close = vi.fn();
		reader.openPdf.mockReturnValue({ file: new Promise((_, reject) => (fail = reject)), close });
		const r = show();
		await waitFor(() => expect(reader.openPdf).toHaveBeenCalled());
		r.unmount();
		expect(close).toHaveBeenCalledTimes(1);
		fail(new Error('arrêté'));
		await tick();
		expect(r.container.textContent).toBe('');
	});

	it('fermé avant la lecture des octets : aucun worker n’est créé (mutation : garde retirée)', async () => {
		let give!: (b: ArrayBuffer) => void;
		const document = blob();
		document.arrayBuffer = () => new Promise((resolve) => (give = resolve));
		const r = render(PdfPages, { blob: document, fileName: 'facture-mai.pdf' });
		await waitFor(() => expect(give).toBeDefined());
		r.unmount();
		give(new ArrayBuffer(1));
		await tick();
		expect(reader.openPdf).not.toHaveBeenCalled();
	});
});

// Story 120-7a (#2284) — un ancien nom trompeur se lit dans l’ordre de ses caractères.
describe('PdfPages — nom trompeur (Story 120-7a, #2284)', () => {
	it('le nom accessible du cadre (mutation : `isolateName` retiré)', async () => {
		reader.openPdf.mockReturnValue(fakePdf().opening);
		const r = render(PdfPages, { blob: blob(), fileName: NOM_TROMPEUR });
		expectNomLisible((await r.findByRole('region')).getAttribute('aria-label'));
	});
});
