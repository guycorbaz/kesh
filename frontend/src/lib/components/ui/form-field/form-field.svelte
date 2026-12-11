<!--
@component
Un champ de formulaire (Story 98-5, #1977, règles D1, C1 et N8) : le **libellé** (`<label for>`),
l'**aide** facultative, le **contrôle** et le **message d'erreur sous le champ**, reliés pour les
lecteurs d'écran.

**À employer** pour tout champ d'un formulaire : `label` est le texte déjà traduit ; `help` une
aide permanente (« 32 caractères au plus. ») ; `error` le message du refus, déjà traduit ; `required`
pour un champ obligatoire, `optional` pour un champ facultatif (le libellé prend « (facultatif) » :
un champ sans mention est obligatoire, il n'y a pas d'astérisque). `required` et `optional` ensemble
sont une erreur de développement. Le contrôle est un *snippet* qui reçoit des **clés d'attribut HTML**
(`id`, `aria-describedby`, `aria-invalid`, `aria-required`) à étaler sur le champ ; les trois clés `aria-*`
sont absentes quand elles n'ont pas lieu d'être. `required` pose `aria-required="true"` et **jamais**
l'attribut natif : Kesh parle d'une seule voix, la sienne, sans bulle du navigateur pour un champ vide.

**À ne pas employer** pour une case à cocher isolée ni pour un filtre de liste. Une classe reçue est
ignorée (même forme partout) ; les attributs `data-*` vont au conteneur.

```svelte
<FormField label="Code" required help="32 caractères au plus." error={erreurs.code}>
	{#snippet children(control)}
		<Input bind:value={code} {...control} />
	{/snippet}
</FormField>
```
-->
<script module lang="ts">
	/** Les attributs que le site étale sur le contrôle : des clés d'attribut HTML, pas des props. */
	export type Controle = {
		id: string;
		'aria-describedby'?: string;
		'aria-invalid'?: 'true';
		'aria-required'?: 'true';
	};
</script>

<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';
	import { CircleAlert } from '@lucide/svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';

	type Props = Omit<HTMLAttributes<HTMLElement>, 'class' | 'children' | 'id'> & {
		/** Le libellé, déjà traduit. */
		label: string;
		/** Une aide permanente sous le champ, déjà traduite. */
		help?: string;
		/** Le message du refus, déjà traduit ; absent ou vide : aucune erreur. */
		error?: string;
		/** Champ obligatoire : `aria-required="true"` (jamais l'attribut natif). */
		required?: boolean;
		/** Champ facultatif : le libellé prend « (facultatif) ». */
		optional?: boolean;
		/** L'identifiant du contrôle ; engendré sinon, stable pour l'instance. */
		id?: string;
		/** Le contrôle ; reçoit les clés d'attribut à étaler. */
		children: Snippet<[Controle]>;
		[attribut: `data-${string}`]: unknown;
	};

	let { label, help, error, required, optional, id, children, ...attributs }: Props = $props();

	const uid = $props.id();
	const champId = $derived(id ?? `ff-${uid}`);
	const aideId = $derived(`${champId}-help`);
	const erreurId = $derived(`${champId}-error`);

	const controle = $derived.by<Controle>(() => {
		if (required && optional) {
			throw new Error('FormField : `required` et `optional` ensemble sont une erreur de développement.');
		}
		const ids = [help ? aideId : null, error ? erreurId : null].filter((i): i is string => i !== null);
		const c: Controle = { id: champId };
		if (ids.length > 0) c['aria-describedby'] = ids.join(' ');
		if (error) c['aria-invalid'] = 'true';
		if (required) c['aria-required'] = 'true';
		return c;
	});
</script>

<div {...attributs} class="space-y-1">
	<label for={champId} class="block text-sm font-medium">
		{label}{#if optional}{' '}<span class="font-normal text-text-muted">{i18nMsg('common-optional', '(facultatif)')}</span>
		{/if}
	</label>
	{@render children(controle)}
	{#if help}
		<p id={aideId} class="text-xs text-text-muted">{help}</p>
	{/if}
	{#if error}
		<p id={erreurId} class="flex items-start gap-1 text-sm text-error">
			<CircleAlert class="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
			<span>{error}</span>
		</p>
	{/if}
</div>
