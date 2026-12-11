<!--
@component
Un champ de date à la forme suisse (Story 98-6, #1978, règle FO6 de la charte) : le texte se saisit et
s'affiche `04.12.2026`, quelle que soit la langue du navigateur. **Jamais** le champ de date natif.

**À employer** pour toute date d'un formulaire ou d'un filtre. `value` (liée) reste **toujours** au
format de l'API, `AAAA-MM-JJ`, ou `''` : les pages n'en changent rien. Le texte tapé est un état
interne. Kesh **lit** le texte à la sortie du champ et à Entrée, jamais à la frappe : une date valide
pose `value` et le texte se réécrit en entier (`4.12.2026` devient `04.12.2026`) ; un champ vide pose
`''` ; un texte illisible **laisse `value` telle quelle**, lève `invalide` (lié) et n'appelle pas
`onchange`. Une `value` qui change de l'extérieur réécrit le texte et remet `invalide` à faux.

Le composant ne porte **ni message ni `aria-invalid`** : c'est la page qui dit l'erreur (`FormField
error`, ou un message sous un filtre) et qui pose `aria-invalid` avec elle (FO3 : rien n'est signalé
avant l'envoi). `commit()` lit le texte courant : à appeler avant un envoi qui ne passe pas par la
sortie du champ (un bouton dont `mousedown` est retenu). `onblur` de la page est appelé **après** la
lecture. Pas de calendrier : la date se saisit au clavier.

**À ne pas employer** pour une date avec heure, ni pour un calendrier déroulant (à venir).

```svelte
<FormField label="Début" optional error={errors.start}>
	{#snippet children(control)}
		<DateInput bind:value={debut} bind:invalide={debutInvalide} bind:this={debutRef} {...control} />
	{/snippet}
</FormField>
```
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { cn } from '$lib/utils.js';
	import { INPUT_CLASSES } from '../input/input-classes';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
	import { formatSwissDate } from '$lib/shared/utils/swiss-date';
	import { lireDateSuisse } from '$lib/shared/utils/swiss-date-parse';

	type Props = Omit<HTMLInputAttributes, 'type' | 'value' | 'onchange'> & {
		/** La date, `AAAA-MM-JJ` ou `''` (liée). */
		value?: string;
		/** Vrai quand le texte du champ n'est pas une date (liée). */
		invalide?: boolean;
		/** Appelée avec la nouvelle date (ou `''`) quand une lecture la change ; jamais pour un texte illisible. */
		onchange?: (iso: string) => void;
		ref?: HTMLInputElement | null;
	};

	let {
		ref = $bindable(null),
		value = $bindable(''),
		invalide = $bindable(false),
		onchange,
		onblur,
		onkeydown,
		class: className,
		...restProps
	}: Props = $props();

	let texte = $state(untrack(() => formatSwissDate(value)));

	// Une `value` qui change (de l'extérieur, ou par notre propre lecture) réécrit le texte ; une même
	// valeur réaffectée ne déclenche rien : le texte en cours de frappe n'est pas touché.
	$effect(() => {
		const v = value;
		untrack(() => {
			if (lireDateSuisse(texte).sorte === 'ok' && (lireDateSuisse(texte) as { iso: string }).iso === v) {
				// Le texte dit déjà cette date (sous une autre forme, ou celle de notre lecture) : on ne le touche pas.
				if (invalide) invalide = false;
				return;
			}
			texte = formatSwissDate(v);
			if (invalide) invalide = false;
		});
	});

	/** Lit le texte courant, comme à la sortie du champ. */
	export function commit() {
		const lecture = lireDateSuisse(texte);
		if (lecture.sorte === 'invalide') {
			invalide = true;
			return;
		}
		invalide = false;
		const iso = lecture.sorte === 'ok' ? lecture.iso : '';
		const change = iso !== value;
		value = iso;
		texte = iso === '' ? '' : formatSwissDate(iso);
		if (change) onchange?.(iso);
	}
</script>

<input
	bind:this={ref}
	data-slot="input"
	class={cn(INPUT_CLASSES, className)}
	type="text"
	autocomplete="off"
	placeholder={i18nMsg('date-input-placeholder', 'JJ.MM.AAAA')}
	bind:value={texte}
	{...restProps}
	onblur={(e) => {
		commit();
		(onblur as ((e: FocusEvent & { currentTarget: EventTarget & HTMLInputElement }) => void) | null | undefined)?.(e);
	}}
	onkeydown={(e) => {
		if (e.key === 'Enter') commit();
		(onkeydown as ((e: KeyboardEvent & { currentTarget: EventTarget & HTMLInputElement }) => void) | null | undefined)?.(e);
	}}
/>
