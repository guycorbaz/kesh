<script lang="ts">
	/**
	 * Aperçu d'un document — Stories 30-2a (AC6, C-30-2-6) et 41-7.
	 *
	 * ⛔ **Règle de conception : l'aperçu est une lecture seule, inerte, ni lien actif ni script.**
	 *
	 * Le document est lu par la fonction `load` (qui passe par `apiClient.getBlob`, donc
	 * par le rafraîchissement du jeton), puis affiché selon son type :
	 * - `image/png`, `image/jpeg` → `<img>`, par une URL `blob:` ;
	 * - `application/pdf` → `PdfPages`, ses pages dessinées sur des canevas ;
	 * - **tout autre type** → un bouton « Télécharger » seulement, sans adresse où ouvrir le
	 *   document : un type futur ne s'affiche pas de lui-même.
	 *
	 * La CSP des pages autorise `blob:` dans `img-src` (`crates/kesh-api/src/middleware/csp.rs`).
	 * L'URL `blob:`, faite pour les seules images, est **révoquée** à la destruction du composant et à chaque changement de
	 * document (`load` neuve).
	 */
	import { Button } from '$lib/components/ui/button';
	import { isApiError } from '$lib/shared/utils/api-error';
	import { triggerDownload } from '$lib/shared/utils/download';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { isolateName } from '$lib/shared/utils/isolate-name';
	import PdfPages from './PdfPages.svelte';

	interface Props {
		/** Lit le document et rend son `Blob` (type = `Content-Type` de la réponse). */
		load: () => Promise<Blob>;
		/** Nom du fichier : nom accessible du cadre, texte alternatif, nom téléchargé. */
		fileName: string;
		/**
		 * Story 55-3b (AC-4) — facultatif : le texte d'une erreur de lecture. Une chaîne rend l'état
		 * `document-preview-error` avec ce texte ; `undefined` (ou la propriété absente) garde le comportement
		 * d'avant (`gone` pour `SOURCE_DOCUMENT_GONE`, texte fixe sinon). ⚠️ Lue **dans le `catch` seulement** :
		 * une fonction neuve ne relance pas la lecture.
		 */
		errorMessage?: (err: unknown) => string | undefined;
	}

	let { load, fileName, errorMessage }: Props = $props();

	type View =
		| { kind: 'loading' }
		| { kind: 'gone' }
		| { kind: 'error'; message?: string }
		| { kind: 'pdf' | 'other'; blob: Blob }
		| { kind: 'image'; url: string };

	let view = $state.raw<View>({ kind: 'loading' });

	/** Type MIME sans paramètres, en minuscules (`application/pdf; x=y` → `application/pdf`). */
	function baseType(type: string): string {
		return type.split(';')[0].trim().toLowerCase();
	}

	$effect(() => {
		const read = load;
		let url: string | null = null;
		let cancelled = false;
		view = { kind: 'loading' };
		read()
			.then((blob) => {
				if (cancelled) return;
				const type = baseType(blob.type);
				if (type === 'image/png' || type === 'image/jpeg') {
					url = URL.createObjectURL(blob);
					view = { kind: 'image', url };
				} else {
					view = { kind: type === 'application/pdf' ? 'pdf' : 'other', blob };
				}
			})
			.catch((err: unknown) => {
				if (cancelled) return;
				// Lecture hors du suivi de l'effet (rappel asynchrone) : changer `errorMessage` ne relit rien.
				const message = errorMessage?.(err);
				if (typeof message === 'string') {
					view = { kind: 'error', message };
					return;
				}
				view =
					isApiError(err) && err.code === 'SOURCE_DOCUMENT_GONE'
						? { kind: 'gone' }
						: { kind: 'error' };
			});
		// Nettoyage : à la destruction ET avant toute relecture (document changé).
		return () => {
			cancelled = true;
			if (url) URL.revokeObjectURL(url);
		};
	});
</script>

<div class="rounded border border-border bg-surface p-2" data-testid="document-preview">
	{#if view.kind === 'loading'}
		<p class="text-sm text-text-muted" data-testid="document-preview-loading">
			{i18nMsg('imported-supplier-invoices-preview-loading', 'Chargement du document…')}
		</p>
	{:else if view.kind === 'gone'}
		<p class="text-sm text-warning" data-testid="document-preview-gone">
			{i18nMsg('imported-supplier-invoices-doc-gone', 'Le fichier de ce document manque ou n’est plus celui d’origine : un administrateur peut le recopier depuis une sauvegarde.')}
		</p>
	{:else if view.kind === 'error'}
		<p class="text-sm text-destructive" role="status" data-testid="document-preview-error">
			{view.message ??
				i18nMsg('imported-supplier-invoices-preview-error', 'Le document n’a pas pu être affiché.')}
		</p>
	{:else if view.kind === 'pdf'}
		<PdfPages blob={view.blob} {fileName} />
	{:else if view.kind === 'image'}
		<img
			src={view.url}
			alt={isolateName(fileName)}
			class="mx-auto max-h-[75vh] max-w-full bg-white"
			data-testid="document-preview-image"
		/>
	{:else}
		{@const { blob } = view}
		<Button
			type="button"
			variant="outline"
			size="sm"
			onclick={() => triggerDownload(blob, fileName)}
			data-testid="document-preview-download"
		>
			{i18nMsg('imported-supplier-invoices-preview-download', 'Télécharger')}
		</Button>
	{/if}
</div>
