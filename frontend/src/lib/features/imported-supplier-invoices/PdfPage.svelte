<script lang="ts">
	/**
	 * Une page de l'aperçu PDF — Story 41-7. Elle se dessine quand elle approche du cadre, à moins d'une
	 * hauteur de celui-ci, et se libère quand elle s'en éloigne : la mémoire suit la taille du cadre, non le
	 * nombre de pages. Avant, elle garde la place de sa taille présumée.
	 */
	import { untrack } from 'svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import type { PageSize } from './pdf-geometry';
	import type { PdfDrawing, PdfFile } from './pdf-reader';

	interface Props {
		file: PdfFile;
		number: number;
		/** Largeur d'affichage, en pixels CSS. */
		cssWidth: number;
		/** Le cadre qui défile. */
		root: HTMLElement;
		/** Appelée quand la page dessinée porte un champ de formulaire. */
		onFormField: () => void;
	}

	let { file, number, cssWidth, root, onFormField }: Props = $props();

	let holder = $state<HTMLElement | null>(null);
	let canvas = $state<HTMLCanvasElement | null>(null);
	let size = $state<PageSize>(untrack(() => file.firstPageSize));
	let near = $state(false);
	let drawn = $state(false);
	let failed = $state(false);

	$effect(() => {
		if (!holder) return;
		const observer = new IntersectionObserver((entries) => (near = entries[entries.length - 1].isIntersecting), {
			root,
			rootMargin: '100% 0px',
		});
		observer.observe(holder);
		return () => observer.disconnect();
	});

	/** Un canevas de taille nulle rend sa mémoire tout de suite. */
	function clear(target: HTMLCanvasElement) {
		target.width = 0;
		target.height = 0;
	}

	$effect(() => {
		const target = canvas;
		const width = cssWidth;
		if (!near || !target) return;
		// Un dessin en échec s'essaie de nouveau à chaque zoom ou retour de la page. Une page que pdf.js n'a pas su
		// lire reste en échec : il garde sa réponse.
		failed = false;
		let released = false;
		let drawing: PdfDrawing | null = null;
		(async () => {
			const page = await file.page(number);
			if (released) return;
			size = { width: page.width, height: page.height };
			if (page.hasFormField) onFormField();
			drawing = page.draw(target, width);
			await drawing.done;
			if (!released) drawn = true;
		})().catch(() => {
			if (released) return;
			failed = true;
			clear(target);
		});
		return () => {
			released = true;
			drawing?.cancel();
			drawn = false;
			clear(target);
		};
	});
</script>

<div
	bind:this={holder}
	class="mx-auto mb-2 bg-white last:mb-0"
	style="width: {cssWidth}px; height: {(cssWidth * size.height) / size.width}px"
	data-page={number}
	data-drawn={drawn}
	data-testid="pdf-preview-page"
>
	{#if failed}
		<p class="p-3 text-sm text-destructive" data-testid="pdf-preview-page-error">
			{i18nMsg(
				'imported-supplier-invoices-preview-page-error',
				'La page { $page } n’a pas pu être affichée. Téléchargez le PDF pour la voir.',
				{ page: number },
			)}
		</p>
	{/if}
	<!-- svelte-ignore a11y_no_interactive_element_to_noninteractive_role -->
	<canvas
		bind:this={canvas}
		class="block h-full w-full"
		style:display={failed ? 'none' : null}
		width="0"
		height="0"
		role="img"
		aria-label={i18nMsg('imported-supplier-invoices-preview-page', 'Page { $page } sur { $count }', {
			page: number,
			count: file.pageCount,
		})}
	></canvas>
</div>
