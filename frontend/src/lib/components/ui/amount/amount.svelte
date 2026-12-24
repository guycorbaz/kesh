<!--
@component
Un montant affiché (Story 98-1, #1970) : police du texte, graisse moyenne, chiffres de même
largeur, jamais coupé en fin de ligne.

**Il ne formate pas** : il reçoit un texte déjà mis en forme (`formatInvoiceTotal`,
`formatExactAmount`…) et le rend à l'octet. Il ne peut donc changer aucun chiffre.

**À employer** pour tout montant d'une colonne ou d'un total. L'alignement à droite reste à la
cellule (`text-right`). **À ne pas employer** pour un champ de saisie ni pour un numéro
(facture, compte, IBAN). Une classe reçue est ignorée ; `strong` met le montant d'une ligne de
total en demi-gras, comme son libellé (Story 85-4b, revue P2, L-1).

```svelte
<td class="text-right"><Amount value={formatInvoiceTotal(inv.totalTtc)} /></td>
<td class="text-right font-semibold"><Amount value={total} strong /></td>
```
-->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';

	type Props = Omit<HTMLAttributes<HTMLSpanElement>, 'class' | 'children'> & {
		/** Le montant, déjà formaté. */
		value: string;
		/** Montant d'une ligne de total : demi-gras au lieu de la graisse moyenne. */
		strong?: boolean;
		[attribut: `data-${string}`]: unknown;
	};

	let { value, strong = false, ...attributs }: Props = $props();
</script>

<span {...attributs} class={[strong ? 'font-semibold' : 'font-medium', 'tabular-nums whitespace-nowrap']}>{value}</span>
