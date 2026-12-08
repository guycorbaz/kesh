# Prompt de la passe de validation P4 — fiche 77-3 (Premiers pas, Onboarding)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais** : la P3 était Opus (0/0/3/6), remédiée en un lot
(Change Log de la fiche, entrée du 2026-12-08, dernière). Ce que cette remédiation a écrit se juge comme le reste : M1
(R013 : pas de retour en arrière, quatre champs figés, lus à leur route unique), M2 (R017 : blocage de la connexion et
valeurs par défaut), M3, L2 et L3 (relevé des greps négatifs à l'AC 3, méthode du texte aplati, onze promesses retirées ou
corrigées, P8 et P9 sans grep), L1 et L4 (renvoi de Ctrl+N vers *Onboarding*, phrase sur *Échap* gardée), L5 (R014) et L6
(numéros de ligne). Cherche en particulier ce que ces patchs ont fait naître (recyclage : dis-le sans corriger).

## Mission

Valide, comme un relecteur adversarial, la fiche
`_bmad-output/implementation-artifacts/77-3-premiers-pas-onboarding.md` (worktree de la branche
`story/77-3-premiers-pas-onboarding`, tête fusionnée avec `epic/77-documentation-langage-clair` à `4110a6b2e`, qui porte
`main` v0.25.1, puis remédiée après la P3). La fiche prépare la réécriture en langage clair des chapitres *Premiers pas* et *Onboarding* du manuel
utilisateur. **Rien ne se réécrit** : tu juges la fiche, tu ne touches à aucun fichier de production ni à aucun chapitre.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*,
§ *Documentation à synchroniser*), `docs/manual/guide-de-redaction.md`, le fichier d'epic
`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (lignes 77-3, U2, U3), la fiche
`77-2-bienvenue-conseils.md` (modèle), puis la fiche à valider, puis les deux chapitres actuels
(`docs/manual/fr/chapitres/utilisateur/premiers-pas.tex` et `onboarding.tex`).

## Axes (tous obligatoires)

1. **Prémisses de code.** Pour chaque ligne de code citée par la fiche (P1 à P13, A1 à A12, R001 à R019, D2 à D9), y compris les lignes neuves ou corrigées de la remédiation (`onboarding.rs` l. 397, 452, 1515-1527, 1722 et 1783, `config.rs` l. 792-853, `auth.rs` l. 244, 283 et 293, `login/+page.svelte` l. 85, `kesh-seed/src/lib.rs` l. 390, 412-426 et 523-525, `mcp_server_settings.rs` l. 59-70, `sauvegarde-et-restauration.tex` l. 972, `gestion-de-votre-compte.tex` l. 10-17, `tracabilite-journal-d-audit.tex` l. 136, `ecritures-comptables.tex` l. 252) :
   ouvre le fichier à la ligne citée et dis si elle porte bien ce que la fiche affirme. Les numéros ont été recalés le
   2026-12-08 (fusion de `main`, puis relecture de tous les numéros après la P3 ; ceux qu'un libellé suffisait à retrouver ont été retirés) : `lib.rs` (+12 à partir de la ligne 593), `messages.ftl` fr-CH (les clés
   `auth-recovery-success-generic`, `onboarding-bank-editable-later`, `onboarding-fiscal-year-*`,
   `onboarding-done-todo-vat`, `layout-role-*`), `credit_notes.rs` (l. 374-375). Cite la ligne lue pour chaque écart.
2. **Promesses.** P1 à P13 sont-elles les seules phrases des deux chapitres, de `annexes.tex` (*Raccourcis clavier*) et de
   `gestion-de-votre-compte.tex` que le code ne tient pas ? Cherche-en d'autres : « à venir », « prévu », « bientôt »,
   « futur », « ultérieure », « pas encore », « encore », « sera », « recommandé ». Chaque ligne du relevé de l'AC 3 (motif, fichier, nombre « avant ») : relance-la toi-même sur le texte aplati (`tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>' | wc -l`) ; le compte est-il exact, détecte-t-il la promesse nommée, et aucune promesse gardée (P8, P9) n'a-t-elle un grep négatif ?
3. **Règles visibles complètes.** Toute règle qu'un utilisateur de *Premiers pas* ou d'*Onboarding* peut rencontrer
   (refus, bornes, rôles, ce qui est effacé ou conservé, durées, ce qui est perdu) figure-t-elle dans R001 à R019 ?
   Liste les omissions. Vérifie en particulier : la session et son avertissement, la récupération du mot de passe,
   le mode Guidé/Expert, la restauration, la réinitialisation pour la production, ce que l'assistant fige et l'absence de retour en arrière (R013), le blocage de la connexion (R017), les écrans de l'assistant dans leur
   ordre réel (`onboarding/+page.svelte`), la mise en place et sa reprise.
4. **Manuel, PDF compris.** Vérifie les règles contre `docs/manual/` : le `.tex` de chaque chapitre cité **et** le PDF
   (`docs/manual/fr/user-manual.pdf`, `admin-manual.pdf`), aplati avant de greper :
   `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`. Le PDF du dépôt peut être plus
   ancien que les sources : dis-le quand l'écart vient de là. Pour chaque règle R001 à R019 : le manuel la dit-il déjà
   ailleurs (alors un `\ref`, non un second marqueur), la contredit-il, ou la tait-il ? Contrôle aussi les renvois vers le
   manuel d'administration (*Premier démarrage*, *Sauvegarde et restauration*, *Configuration*) : le titre existe-t-il
   exactement, la phrase visée aussi ?
5. **TVA et versions.** D9 (TVA suisse pas encore complète, phrase de *Bienvenue*) est-elle respectée par tout ce que la
   fiche prévoit d'écrire (démonstration, mise en place, R016) ? Les règles de la v0.25.0 (lots de paiement, taux de TVA
   des articles, champ de compte, frais de rappel) et de la v0.25.1 touchent-elles une phrase des deux chapitres ? La
   fenêtre des quinze dernières versions (v0.25.1 à v0.17.7, `git tag --sort=-v:refname | head -15`) et le tri de P4 sont
   exacts ? Les entrées d'annexe prévues sont-elles à la bonne place et vraies au `CHANGELOG.md` ?
6. **Périmètre et propagation.** Le périmètre nomme-t-il tous les fichiers à toucher ? Grepe chaque symptôme corrigé sur
   tout le dépôt (`premiers-pas`, `Récupération de mot de passe`, `Chemin A`, `sec:premier-exercice`, `prévu pour une
   version ultérieure`, `adapté au contexte`) : code, fiches, `textes_coherents.rs`, manuels DE/IT/EN, site, README.
7. **Gabarit et guide.** Les sections et leurs trois parties (D2), les marqueurs (onze et huit, R001 à R019 ; *Premiers pas* a six sections), les seuils chiffrés, le
   glossaire, les captures (D5) et les tâches sont-ils cohérents et exécutables ? Les commandes `scripts/langage-clair.py`
   de l'AC 1 existent-elles avec ces options (lis le script, sans le lancer sur autre chose que `mesure`, `structure`,
   `glossaire`) ?
8. **Cas rares et variante simple.** Un cas rare codé ou développé au-delà d'une phrase (CLAUDE.md, *Les cas rares
   s'écrivent*) ? Une remédiation de la P1 qui recycle un défaut (règle de splitting, variante simple) : dis-le sans
   corriger.
9. **Chiffres.** Recompte chaque décompte de la fiche depuis la source, avec son périmètre : lignes des fichiers, nombre de
   marqueurs, versions de la fenêtre, phrases mesurées.

## Interdits

- Aucune commande qui écrit : pas de `git commit`, `git add`, `git merge`, `git checkout`, `git stash`, pas de `sed -i`,
  `tee`, redirection `>` ou `>>` vers un fichier du dépôt, pas de `make`, `cargo`, `npm`, `docker`, pas de
  `scripts/prepare-release.sh` ni d'autre script qui modifie le dépôt. Tu peux écrire sous le répertoire temporaire de ta
  session seulement.
- Aucune écriture sur GitHub (issue, commentaire, label). Aucun sous-agent.
- N'écris ni chapitre, ni correctif : un finding se décrit, il ne se corrige pas.

## Rendu

Un rapport unique, en français, trié par sévérité (CRITICAL, HIGH, MEDIUM, LOW). Pour chaque finding : identifiant, fichier
et ligne lus (extrait cité), pourquoi c'est faux, remédiation proposée en une phrase. Tout finding CRITICAL ou HIGH qui
affirme l'**absence** d'un texte ou d'un code se prouve par `grep -nF` cité. Termine par le **compte par sévérité**
(`C/H/M/L`) et par la liste explicite des **axes exercés** et des **axes non exercés** (1 à 9), avec la raison de chaque
axe non exercé. Un « 0 finding » sans cette liste ne compte pas comme une passe.
