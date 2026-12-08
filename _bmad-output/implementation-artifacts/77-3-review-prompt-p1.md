# Prompt de la revue de code P1 — story 77-3 (Premiers pas, Onboarding)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais** : la première passe d'une revue n'est jamais ciblée ni
confiée à Haiku. Le développement (Opus 5.5) a livré sur la branche `story/77-3-premiers-pas-onboarding` ; la tête est
écrite au Dev Agent Record de la fiche. Aucun code de production, aucune migration, aucun E2E : la story ne change que des
`.tex`.

## Mission

Relis, comme un relecteur adversarial, le diff de la branche contre `epic/77-documentation-langage-clair`
(`git diff epic/77-documentation-langage-clair...HEAD -- docs/manual`), c'est-à-dire :

- `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex` et `onboarding.tex` (réécrits) ;
- `bienvenue-dans-kesh.tex` (note des chapitres réécrits, deux `\item`) ;
- `annexes.tex` (paragraphes 0.18.0 et 0.19.1, puce du sélecteur de langue, tableau et note de *Raccourcis clavier*) ;
- `gestion-de-votre-compte.tex` (note, renvoi de la récupération du mot de passe) et `tracabilite-journal-d-audit.tex` (renvoi).

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, §
*Documentation à synchroniser*), `docs/manual/guide-de-redaction.md`, `docs/agents-orchestration.md`, la fiche
`_bmad-output/implementation-artifacts/77-3-premiers-pas-onboarding.md` (AC, P1 à P13, A1 à A12, R001 à R019, D1 à D9, Dev
Agent Record), puis les chapitres déjà réécrits (`bienvenue-dans-kesh.tex`, `facturation.tex`) comme modèles.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **Règle par règle contre le code.** Pour chacune des dix-neuf règles R001 à R019, ouvre le fichier de code qui la porte
   (preuves de la fiche et du Dev Agent Record) et dis, ligne lue, si la phrase écrite est vraie, complète et sans excès.
   Cherche en particulier : R001-R002 (`session-idle.svelte.ts`, `WARNING_LEAD_MS`, la demi-durée d'une minute),
   R003-R005 (`password_reset_tokens.rs`, `build_recovery_rate_limiter` dans `lib.rs`, minimum de mot de passe de
   `config.rs`), R007 (qui règle la langue : **l'exploitant par `KESH_LANG`**, la fiche disait « l'administrateur » ; écart
   à trancher), R009 (mode, Ctrl+N : `(app)/+layout.svelte` l. 57-61, `journal-entries/+page.svelte` l. 366-371), R010-R012
   (`onboarding.rs` l. 292-345, `kesh-seed/src/lib.rs`, `backup.rs`), R013-R016 (`lock_state_at_step`, routes de l'assistant,
   `messages.ftl` fr-CH), R017 (`auth.rs`, `config.rs`, `login/+page.svelte`), R018 (`return-scroll.svelte.ts`), R019
   (`AccountInfo.svelte`, `account_summary.rs`).
2. **Promesses.** Aucune phrase des fichiers du diff ne promet ce que Kesh ne fait pas. Cherche : « à venir », « prévu »,
   « bientôt », « ultérieure », « encore », « sera », « recommandé », « automatiquement ». Relance les dix-sept greps
   négatifs de l'AC 3 sur le texte aplati (`tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>' | wc -l`, `-oE` pour P4 et
   P5) : tous doivent rendre 0. La phrase de TVA de *Bienvenue* (D9) est-elle respectée ?
3. **Règles visibles omises.** Une règle qu'un utilisateur rencontre dans *Premiers pas* ou *Onboarding* et que le texte
   ne dit pas ? Le développement a retiré des détails de l'ancien texte (menu : Ctrl+F, ordre de *Tab* dans la bulle,
   « compte miroir », nom « Exercice 2026/2027 », dialogue des modifications non enregistrées, icône *Grand livre*) : lesquels
   étaient des règles visibles qui faussent les comptes ou les données, donc à rétablir ?
4. **Manuel, PDF compris.** Compile une COPIE de `docs/manual` dans un dossier neuf sous le répertoire temporaire de ta
   session (`make user`, `make admin` dans la copie, jamais dans le worktree), aplatis le PDF
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`) et vérifie que chaque règle y figure. Aucune
   référence indéfinie. Regarde la mise en page des pages des deux chapitres (images). Le manuel d'administration
   (*Premier démarrage*, *Sauvegarde et restauration*, *Configuration*) porte-t-il bien les titres cités ?
5. **Guide de rédaction.** `scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`, avec `--label sec:premiers-pas`
   et `--label sec:onboarding`) : 0 phrase au-dessus de 25 mots, 0 paragraphe au-dessus de 5 phrases, 0 erreur de structure,
   0 terme à éviter, onze et huit marqueurs. Relis la voix active, l'impératif, une idée par phrase, le libellé exact de
   l'écran (catalogue fr-CH, italique), la place des captures, la concision (point 15), l'absence de numéro d'issue, de
   version, de nom d'epic et de nom de tiers. Les deux `\ref` neufs vers `sec:premier-exercice` d'autres chapitres résolvent.
6. **Périmètre et propagation.** Le diff ne touche que des `.tex` ; aucun PDF, aucun CHANGELOG. Greppe les symptômes
   corrigés sur tout le dépôt (`Chemin A`, `Chemin B`, `Récupération de mot de passe`, `Mode exploration`, `Mode production`,
   `adapté au contexte`, `prévu pour une version ultérieure`, `sélecteur`) : manuels DE, IT, EN, site, README, brochure,
   `textes_coherents.rs`. Les entrées d'annexe (0.18.0, 0.19.1) sont-elles vraies au `CHANGELOG.md`, à la bonne place, dans
   la fenêtre des quinze dernières versions ?
7. **Cas rares.** Un cas rare développé au-delà d'une phrase (cas rares : une minute, deux onglets, stockage bloqué) ?
8. **Chiffres du Dev Agent Record.** Recompte-les depuis la source, avec leur périmètre.

## Interdits

- Aucune commande qui écrit dans le dépôt : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, de `sed -i`, de
  redirection vers un fichier du dépôt, pas de `cargo`, `npm`, `docker`, pas de `scripts/prepare-release.sh` ni d'autre
  script mutant. `make` seulement sur la copie, sous ton répertoire temporaire. `python3 -I scripts/langage-clair.py`
  (`mesure`, `structure`, `glossaire`) est permis.
- Aucune écriture sur GitHub. Aucun sous-agent.

## Livrable

Un rapport (à écrire sous `kesh-gate-logs/e77/77-3/`, par l'orchestrateur ou toi si le prompt l'autorise) : décompte
**C / H / M / L**, chaque finding avec sa sévérité, son fichier et sa ligne, la preuve (extrait cité) et le correctif
proposé ; puis la liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas. Les
findings CRITICAL et HIGH affirmant une absence se vérifient par `grep -nF` avant d'être rapportés.
