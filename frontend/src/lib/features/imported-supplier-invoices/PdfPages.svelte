<script lang="ts">
	/**
	 * Aperçu d'un PDF en lecture seule — Story 41-7.
	 *
	 * ⛔ **Règle de conception : l'aperçu est inerte, ni lien actif ni script.** Le contenu du PDF n'entre
	 * dans la page que dessiné sur des `<canvas>`, avec les polices qu'il faut (`pdf-reader.ts`) ; seuls les
	 * boutons de Kesh y sont actifs. Pour chercher, copier, imprimer ou vérifier un champ, on télécharge
	 * l'original, intact.
	 *
	 * Le bloc `data-pdf-preview` porte la hauteur, que l'appelant peut fixer (`EntryDocuments.svelte`) ; le
	 * cadre prend ce que la barre et l'avis laissent, et défile dans les deux sens.
	 */
	import { onMount, tick, untrack } from 'svelte';
	import { Button } from '$lib/components/ui/button';
	import { triggerDownload } from '$lib/shared/utils/download';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import { ZOOMS } from './pdf-geometry';
	import PdfPage from './PdfPage.svelte';
	import type { PdfFile, PdfOpening, PdfRefusal } from './pdf-reader';

	/** Le calme attendu après un redimensionnement avant de redessiner (ms). */
	const RESIZE_SETTLE_MS = 150;

	interface Props {
		/** Le document reçu du serveur ; le composant ne suit pas son changement (un aperçu par document). */
		blob: Blob;
		fileName: string;
	}

	let { blob, fileName }: Props = $props();

	let file = $state.raw<PdfFile | null>(null);
	let refusal = $state<PdfRefusal | null>(null);
	let hasFormField = $state(false);
	let zoom = $state(0);
	let frame = $state<HTMLElement | null>(null);
	let measuredWidth = $state(0);
	let frameWidth = $state(0);

	// Un pixel de moins : une largeur arrondie vers le haut donnerait une barre horizontale à 100 %.
	const cssWidth = $derived(Math.max(0, frameWidth - 1) * ZOOMS[zoom]);

	onMount(() => {
		let closed = false;
		let opening: PdfOpening | null = null;
		(async () => {
			const reader = await import('./pdf-reader');
			try {
				const data = new Uint8Array(await blob.arrayBuffer());
				if (closed) return;
				opening = reader.openPdf(data);
				file = await opening.file;
			} catch (err) {
				refusal = reader.refusalOf(err);
				opening?.close();
			}
		})().catch(() => {
			// Le module lui-même n'a pas pu être chargé.
			refusal = 'unreadable';
		});
		return () => {
			closed = true;
			opening?.close();
		};
	});

	/** La première largeur sert aussitôt ; les suivantes, une fois la fenêtre posée : un seul redessin. */
	$effect(() => {
		const width = measuredWidth;
		if (width === 0 || untrack(() => frameWidth) === 0) {
			frameWidth = width;
			return;
		}
		const timer = setTimeout(() => (frameWidth = width), RESIZE_SETTLE_MS);
		return () => clearTimeout(timer);
	});

	/** Garde à l'écran le point lu quand la taille des pages change (zoom, redimensionnement). */
	$effect.pre(() => {
		void cssWidth;
		const box = frame;
		if (!box || box.scrollHeight === 0) return;
		const pages = [...box.children] as HTMLElement[];
		const top = box.scrollTop;
		const page = pages.find((p) => p.offsetTop + p.offsetHeight > top);
		if (!page) return;
		const down = (top - page.offsetTop) / page.offsetHeight;
		const across = (box.scrollLeft + box.clientWidth / 2) / box.scrollWidth;
		void tick().then(() => {
			box.scrollTop = page.offsetTop + down * page.offsetHeight;
			box.scrollLeft = across * box.scrollWidth - box.clientWidth / 2;
		});
	});

	const loading = $derived(!file && !refusal);
</script>

<div
	class="flex flex-col gap-2 {refusal ? '' : 'h-[75vh]'}"
	data-pdf-preview={refusal ? undefined : ''}
	data-testid="document-preview-pdf"
>
	<div class="flex flex-wrap items-center gap-2">
		{#if file}
			<!-- `aria-disabled` et non `disabled` : à la borne, le bouton garde le focus. -->
			<Button
				type="button"
				variant="outline"
				size="sm"
				aria-disabled={zoom === 0}
				class="aria-disabled:cursor-not-allowed aria-disabled:opacity-50"
				onclick={() => (zoom = Math.max(0, zoom - 1))}
				data-testid="pdf-preview-zoom-out"
			>
				{i18nMsg('imported-supplier-invoices-preview-zoom-out', 'Réduire')}
			</Button>
			<Button
				type="button"
				variant="outline"
				size="sm"
				aria-disabled={zoom === ZOOMS.length - 1}
				class="aria-disabled:cursor-not-allowed aria-disabled:opacity-50"
				onclick={() => (zoom = Math.min(ZOOMS.length - 1, zoom + 1))}
				data-testid="pdf-preview-zoom-in"
			>
				{i18nMsg('imported-supplier-invoices-preview-zoom-in', 'Agrandir')}
			</Button>
			<span class="text-sm text-text-muted" aria-live="polite" data-testid="pdf-preview-zoom-level">
				{ZOOMS[zoom] * 100} %
			</span>
			<span class="text-sm text-text-muted" data-testid="pdf-preview-count">
				{i18nMsg('imported-supplier-invoices-preview-page-count', 'Pages : { $count }', {
					count: file.pageCount,
				})}
			</span>
		{/if}
		<Button
			type="button"
			variant="outline"
			size="sm"
			class="ml-auto"
			onclick={() => triggerDownload(blob, fileName)}
			data-testid="pdf-preview-download"
		>
			{i18nMsg('imported-supplier-invoices-preview-download', 'Télécharger')}
		</Button>
	</div>

	<!-- Toujours rendue, même vide (sa marge annule alors l'écart) : un lecteur d'écran n'annonce que ce qui change
	     dans une zone déjà là. -->
	<div role="status" class="text-sm empty:-mt-2">
		{#if loading}
			<p class="text-text-muted" data-testid="pdf-preview-loading">
				{i18nMsg('imported-supplier-invoices-preview-loading', 'Chargement du document…')}
			</p>
		{:else if refusal}
			<p class="text-destructive" data-testid="pdf-preview-refusal">
				{refusal === 'password'
					? i18nMsg(
							'imported-supplier-invoices-preview-password',
							'Ce PDF est protégé par un mot de passe. Téléchargez-le pour l’ouvrir.',
						)
					: i18nMsg(
							'imported-supplier-invoices-preview-unreadable',
							'Ce PDF n’a pas pu être affiché. Téléchargez-le pour l’ouvrir avec un autre programme.',
						)}
			</p>
		{:else if hasFormField}
			<p class="text-warning" data-testid="pdf-preview-form-fields">
				{i18nMsg(
					'imported-supplier-invoices-preview-form-fields',
					'Ce PDF contient des champs de formulaire. L’aperçu peut ne pas les montrer tels qu’ils sont : téléchargez-le pour les vérifier.',
				)}
			</p>
		{/if}
	</div>

	{#if file}
		<!-- Le cadre prend le focus pour défiler au clavier. `contain:inline-size` : la largeur des pages, tirée de
		     celle du cadre, ne compte pas dans celle de ses parents ; une grille qui suivrait son contenu bouclerait. -->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<div
			bind:this={frame}
			bind:clientWidth={measuredWidth}
			class="relative min-h-0 flex-1 overflow-auto bg-gray-200 [contain:inline-size] [scrollbar-gutter:stable] focus-visible:outline focus-visible:outline-2 focus-visible:outline-primary"
			tabindex="0"
			role="region"
			aria-label={i18nMsg('imported-supplier-invoices-preview-region', 'Aperçu de { $file }, lecture seule', {
				file: isolateName(fileName),
			})}
			data-testid="pdf-preview-pages"
		>
			{#if frame && cssWidth > 0}
				{#each { length: file.pageCount }, i (i)}
					<PdfPage {file} number={i + 1} {cssWidth} root={frame} onFormField={() => (hasFormField = true)} />
				{/each}
			{/if}
		</div>
	{/if}
</div>
