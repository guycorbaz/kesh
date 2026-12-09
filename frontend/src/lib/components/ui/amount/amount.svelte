<!--
@component
Un montant affiché (Story 98-1, #1970) : police du texte, graisse moyenne, chiffres de même
largeur, jamais coupé en fin de ligne.

**Il ne formate pas** : il reçoit un texte déjà mis en forme (`formatInvoiceTotal`,
`formatExactAmount`…) et le rend à l'octet. Il ne peut donc changer aucun chiffre.

**À employer** pour tout montant d'une colonne ou d'un total. L'alignement à droite reste à la
cellule (`text-right`). **À ne pas employer** pour un champ de saisie ni pour un numéro
(facture, compte, IBAN). Une classe reçue est ignorée.

```svelte
<td class="text-right"><Amount value={formatInvoiceTotal(inv.totalTtc)} /></td>
```
-->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';

	type Props = Omit<HTMLAttributes<HTMLSpanElement>, 'class' | 'children'> & {
		/** Le montant, déjà formaté. */
		value: string;
		[attribut: `data-${string}`]: unknown;
	};

	let { value, ...attributs }: Props = $props();
</script>

<span {...attributs} class="font-medium tabular-nums whitespace-nowrap">{value}</span>
