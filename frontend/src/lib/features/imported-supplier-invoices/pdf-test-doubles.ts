/**
 * Doublures de l'aperçu PDF pour Vitest — Story 41-7. jsdom n'a ni canevas, ni worker, ni mise en page :
 * `pdf-reader` se simule par `fakePdf`, et `stubLayout` donne une largeur au cadre et la main sur les
 * pages « proches de la vue ». Le rendu réel se vérifie en E2E (`document-preview-readonly.spec.ts`).
 */
import { vi } from 'vitest';
import type { PdfFile, PdfOpening } from './pdf-reader';

type Observed = { target: Element; notify: (near: boolean) => void };
let observed: Observed[] = [];
let resize: (() => void)[] = [];

/** Pose `IntersectionObserver`, `ResizeObserver` et `clientWidth`. Avec `near`, toute page est proche. */
export function stubLayout({ near = true, width = 601 } = {}): { resizeTo: (w: number) => void } {
	observed = [];
	resize = [];
	let current = width;
	vi.stubGlobal(
		'IntersectionObserver',
		class {
			constructor(private readonly callback: (e: { isIntersecting: boolean }[]) => void) {}
			observe(target: Element) {
				const notify = (isIntersecting: boolean) => this.callback([{ isIntersecting }]);
				observed.push({ target, notify });
				if (near) notify(true);
			}
			disconnect() {}
		},
	);
	vi.stubGlobal(
		'ResizeObserver',
		class {
			constructor(private readonly callback: (e: { target: Element }[]) => void) {}
			observe(target: Element) {
				resize.push(() => this.callback([{ target }]));
			}
			unobserve() {}
			disconnect() {}
		},
	);
	vi.spyOn(Element.prototype, 'clientWidth', 'get').mockImplementation(() => current);
	return {
		resizeTo(w) {
			current = w;
			resize.forEach((notify) => notify());
		},
	};
}

/** Approche ou éloigne la page `number` de la vue. */
export function setPageNear(number: number, near: boolean): void {
	for (const o of observed) {
		if ((o.target as HTMLElement).dataset.page === String(number)) o.notify(near);
	}
}

/** Un PDF simulé : `fields` nomme les pages à champ de formulaire, `broken` celles qui ne se dessinent pas. */
export function fakePdf({ pageCount = 1, fields = [] as number[], broken = [] as number[] } = {}) {
	const drawings: { page: number; cssWidth: number; cancel: ReturnType<typeof vi.fn> }[] = [];
	const close = vi.fn();
	const file: PdfFile = {
		pageCount,
		firstPageSize: { width: 600, height: 800 },
		page: async (number) => ({
			width: 600,
			height: 800,
			hasFormField: fields.includes(number),
			draw(canvas, cssWidth) {
				const cancel = vi.fn();
				drawings.push({ page: number, cssWidth, cancel });
				canvas.width = cssWidth;
				canvas.height = (cssWidth * 800) / 600;
				return { done: broken.includes(number) ? Promise.reject(new Error('page')) : Promise.resolve(), cancel };
			},
		}),
	};
	const opening: PdfOpening = { file: Promise.resolve(file), close };
	return { opening, drawings, close };
}
