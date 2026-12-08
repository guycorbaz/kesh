<!--
@component
La pastille d'état commune (Story 98-1, #1970) : une seule forme, cinq tons.

**À employer** pour l'état d'un objet (brouillon, validée, payée, annulée). Le ton vient d'une
table « état → ton » du domaine ; le mot, toujours écrit, vient du catalogue de traduction :
la couleur aide, elle ne dit jamais l'état à elle seule.

**À ne pas employer** pour un bouton, un compteur ou un lien. Une classe reçue est ignorée :
la forme est la même partout.

```svelte
<StatusBadge tone={invoiceStatusTone(inv.status)} label={statusLabel(inv.status)} />
```
-->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { STATUS_TONE_CLASSES, type StatusTone } from './tones';

	type Props = Omit<HTMLAttributes<HTMLSpanElement>, 'class' | 'children'> & {
		/** Le ton, donné par la table du domaine. */
		tone: StatusTone;
		/** Le nom de l'état, déjà traduit. */
		label: string;
		[attribut: `data-${string}`]: unknown;
	};

	let { tone, label, ...attributs }: Props = $props();
</script>

<span
	{...attributs}
	class="inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium whitespace-nowrap {STATUS_TONE_CLASSES[
		tone
	]}">{label}</span
>
