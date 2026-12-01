# Passe de validation ciblée — Epic 56, décisions de l'utilisateur et de l'UX (2026-11-26, soir)

Passe **ciblée**, une lentille, contexte frais, modèle **Sonnet**. Hors décompte pour les fiches au-delà de la sixième
passe (56-1, 56-2, 56-5, fichier d'epic) ; sixième passe pour les 56-3 et 56-4. **Aucune remédiation ne suivra** :
chaque point au-dessus de LOW ira au T0 de la fiche (`CLAUDE.md` § *Review Iteration Rule*).

## Ce qui est relu

Le seul commit `41e7300a3` de la branche `epic/56-liens-de-compte` : `git -C <worktree> show 41e7300a3`. Fichiers :
`_bmad-output/planning-artifacts/epic-56-liens-de-compte.md` ; les fiches `56-1`, `56-2`, `56-3`, `56-4`, `56-5` de
`_bmad-output/implementation-artifacts/` ; `sprint-status.yaml` (bloc 56). Le contexte de l'Epic 55 (D16, D17) est sur
`epic/55-navigation` au commit `15cc3c3f8` (`git -C <worktree-55> show 15cc3c3f8:<fichier>`).

## Les décisions à verser (texte de référence, transmis par le coordinateur)

3. **56-5 entre dans l'epic.** Le numéro d'écriture, depuis les postes ouverts, le lettrage **et le Journal des
   Rapports**, ouvre la **vue** `/journal-entries/{id}`, toujours une vue, avec un bouton d'édition pour qui a `canWrite`.
   La ligne concernée y est surlignée quand on vient d'une ligne précise.
4. **Au-delà de 500 lignes : voie c.2.** Le Grand livre charge une fenêtre autour de l'écriture visée, 250 lignes avant
   et 249 après, avec des boutons « Charger les 250 précédentes » et « Charger les 250 suivantes » — de vrais boutons, le
   focus restant dessus après le chargement. Cette voie lève aussi la limite générale de 500 lignes. Serveur : un
   paramètre additif `focusEntryId`, plus `offset` et `limit`, qui existent (`routes/reports.rs:95`) ;
   `MAX_LEDGER_LIMIT = 500` (`kesh-report/src/general_ledger.rs:87`) reste celle d'une page ; l'export ne change pas ;
   sans migration ; la story qui le porte est la 56-1, ou une nouvelle, dans la limite de six stories. L'impression du
   navigateur ne sort que les lignes chargées : le dire à côté du bouton PDF.
5. ***Retour***. Au clic sur une pièce depuis le Grand livre, d'abord un `replaceState` de l'URL courante avec `entryId`
   égal à la pièce cliquée, puis la navigation vers la pièce. Le premier *Retour* ramène à la ligne, surlignée ; le
   suivant, à la page d'origine. Le surlignage s'estompe en 1,5 à 2 s vers un fond pâle qui reste visible ; sous
   `prefers-reduced-motion`, pas de transition. `aria-current="true"` sur la ligne, le focus clavier sur le lien de la
   pièce de cette ligne. Seule l'ouverture d'une pièce empile une entrée d'historique. Remplace et précise D4 et Q12.
6. **Une page d'édition modifiée et non enregistrée refuse de partir** : lien, menu, onglet **et *Retour*** du navigateur,
   par `beforeNavigate` avec `cancel()` (`popstate` compris) ; un avis `role="alert"` près du formulaire :
   « **Modifications non enregistrées.** Enregistrez-les ou annulez-les avant de quitter cette page. », le focus revient
   au formulaire ; `beforeunload` générique pour la fermeture et le rechargement. Pour l'Epic 56, seulement les pages
   d'édition depuis lesquelles un lien de l'epic peut faire partir ; la garde générale est une issue. Aucun lien dans un
   champ d'édition.
7. **Les 20 « à discuter »** : le mainteneur décide, avec la règle « dans les vues, on lie tout ce qui peut l'être, avec le
   style discret ; dans les éditions, aucun lien » ; chacun posé avec une recommandation selon cette règle.

## Axes à exercer (tous, et déclarer lesquels l'ont été)

1. **Fidélité** : chaque point versé, sans ajout présenté comme décidé ; les choix des fiches marqués comme tels (Q13 à
   Q15). La limite de six stories est-elle respectée, et le découpage seulement proposé ?
2. **Contradictions laissées** : greper le fichier d'epic et les fiches pour `aucun backend`, `Frontend seulement`,
   `500 premières`, `tronqu`, `proposée`, `Q1`, `Q2`, `Q12`, `highlight.ts`, `LINK_CLASS`, `aucune clé i18n` ; chaque site
   qui contredit les décisions est-il récrit, annoté ou nommé par un R du T0 ?
3. **Au code serveur** (lecture seule, à la base de la branche) : `crates/kesh-api/src/routes/reports.rs` (`GeneralLedgerQuery`),
   `services/rapports.rs` (`DemandeGrandLivre`, `grand_livre` et ses deux régimes), `mcp/outils/grand_livre.rs`,
   `crates/kesh-report/src/general_ledger.rs` (`LedgerOptions`, `generate_general_ledger`, `fetch_lines`, ouverture plus
   lignes sautées, ruptures d'exercice par page) : AC-S1 à AC-S5 de la 56-1 sont-ils justes et suffisants ? Le décalage
   s'applique-t-il bien à chaque section, et la fenêtre exige-t-elle un seul compte ? `ROW_NUMBER()` sous MariaDB ; le
   cas d'une écriture à plusieurs lignes ; « 250 avant, 249 après » contre `limit` 500 ; le littéral de `LedgerSection`
   dans les autres fichiers (`csv.rs`, `pdf.rs`, tests, benchs).
4. **Au code écran** : `GeneralLedgerView.svelte` (avis de troncature), `bank-accounts/+page.svelte` (modes, formulaires
   en ligne), `RevaluationPanel.svelte` (mode `full`, champs), `journal-entries/[id]/+page.svelte` (`editing`,
   `canWrite`) ; SvelteKit 2 (`frontend/node_modules/@sveltejs/kit/src/runtime/client/client.js` du dépôt principal) :
   `beforeNavigate` et `cancel()` pour `popstate` et `leave`, deux `goto` de suite (le remplacement puis la navigation,
   56-1 AC-15), `aria-disabled` pour garder le focus.
5. **Interaction avec l'Epic 55** : D16 (chargement sans *Générer*, la dernière demande l'emporte) contre le
   chargement des 250 lignes et la requête `focusEntryId` ; D17 (`LINK_CLASS` dans `link-class.ts`) contre la 56-1 et la
   56-5 ; le module de *Retour* (56-2) contre la garde (56-3) et le remplacement d'URL (56-1).
6. **Les vingt « à discuter »** (Q3) : chaque recommandation suit-elle la règle (vue ou édition), et les vingt sont-ils
   bien ceux de l'inventaire (`$GATE_LOGS/s56-kickoff/inventaire-comptes.md`) ?
7. **Décomptes** : modules déclarés (56-1 sept, 56-3 six, 56-4 quatre, 56-5 cinq) recomptés selon D10 ; clés neuves ;
   numérotation des AC, des R et des Q sans doublon.
8. **Manuel** : les phrases du `.tex` que la fenêtre (§ *Grand livre*, note des 500 lignes), la garde et la vue toujours
   rendent fausses sont-elles nommées ? PDF aplati (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`).

## Interdits

Aucune écriture dans les dépôts ni dans les worktrees ; aucune commande qui écrit (`git commit`, `git checkout`, `git
stash`, `scripts/prepare-release.sh`, `npm`, `cargo`, `latexmk`, `make`) ; aucun `gh`, aucun réseau. Lecture : `git show`,
`git diff`, `grep`, `sed -n`, `pdftotext` vers la sortie standard.

## Rapport

Un seul fichier, `$GATE_LOGS/s55-56-decisions/epic-56-decisions-validation.md` : findings numérotés `DC-n`, chacun avec
sévérité, fiche et site (`fichier:ligne`), constat, preuve (ligne lue citée) et correctif proposé ; puis la **liste des
axes exercés et non exercés** ; puis le décompte par fiche (C/H/M/L). Un « 0 » sans cette liste ne compte pas.
