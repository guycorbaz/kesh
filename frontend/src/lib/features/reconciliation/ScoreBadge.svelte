<!--
  Story 8-4 — la pastille du score d'une proposition : 90 % et plus en vert, de 70 à 89 % en orange, au-dessous
  en rouge. H3 Pass 1 code review : seuils 0.90/0.70 alignés sur §matching-algo (cf. spec L25 IEEE 754 note —
  combinaison 0.50 amount + 0.40 reference produit 0.90 exactement en f64 pour le cas nominal QR-Bill).
  Story 116-4b (#2278) — la pastille commune `StatusBadge` ; ni les seuils ni le sens des couleurs n'ont changé.
-->
<script lang="ts">
	import { StatusBadge, type StatusTone } from '$lib/components/ui/status-badge';

	type Props = {
		score: number;
	};
	let { score }: Props = $props();

	const tier = $derived(score >= 0.9 ? 'high' : score >= 0.7 ? 'medium' : 'low');
	const TONES: Record<'high' | 'medium' | 'low', StatusTone> = {
		high: 'success',
		medium: 'warning',
		low: 'danger',
	};
</script>

<StatusBadge
	tone={TONES[tier]}
	label={`${Math.round(score * 100)}%`}
	data-testid="score-badge"
	data-score-tier={tier}
/>
