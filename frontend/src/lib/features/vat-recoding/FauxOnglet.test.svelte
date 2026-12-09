<!--
  Story 82-3c (AC-9) — un faux second onglet, pour les tests de la coque : il montre son jeton
  de remise et un résultat que la coque doit vider, et applique par la coque un lot d'essai.
  Module de test (`.test.`) : hors de la collecte i18n, jamais importé par l'application.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import type { ProprietesOnglet } from './vat-recoding-ecran';

	let { ctx, remise }: ProprietesOnglet = $props();

	let resultat = $state('page du faux onglet');
	let vue = untrack(() => remise);
	$effect(() => {
		if (remise !== vue) {
			vue = remise;
			resultat = '';
		}
	});

	function appliquer() {
		void ctx.appliquer('faux', {
			lots: [{ entries: [{ entryId: 900, version: 1, lines: [{ lineId: 9000, vatCodeId: 1 }] }], acknowledgeClosedPeriods: false }],
			accuse: null,
			envoyer: async () => ({ accepted: [{ entryId: 900, version: 2, lines: [] }], failed: [] }),
			info: () => ({ numero: 900, date: '2024-01-01', partenaire: null }),
			libelles: {
				reussies: (n) => `appariées : ${n}`,
				refusees: (n) => `rejetées : ${n}`,
				paireUnCote: (x) => `paire ${x}`,
				ligne: (x, motif) => `paire ${x} : ${motif}`,
				rejeu: () => 'rejouer',
			},
			relire: () => {},
		});
	}
</script>

<p data-testid="faux-remise">{remise}</p>
<p data-testid="faux-resultat">{resultat}</p>
<button type="button" onclick={appliquer} data-testid="faux-appliquer">appliquer</button>
