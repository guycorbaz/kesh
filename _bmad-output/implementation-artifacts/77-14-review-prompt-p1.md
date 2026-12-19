# Prompt de la revue de code P1 — story 77-14, étape *Traçabilité (journal d'audit)*

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais**. Le développement (Opus 5.5) a livré sur la branche
`story/77-14-isolation-tracabilite`. Aucun code de production, aucune migration, aucun E2E : seuls des `.tex` changent.

**Hors de cette revue** : le chapitre *Isolation des données par société*, la règle R007 de *Bienvenue*, `user-manual.tex`,
`chapitres.txt` et le total de G18. Ils attendent la réponse du Project Lead à Q1. Leur absence n'est pas un finding.

## Mission

Relis en relecteur adversarial le diff `git diff 7c37b071e..HEAD -- docs/manual` :

- `docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex` (réécrit) ;
- `bienvenue-dans-kesh.tex` (une `\item` de la note des chapitres réécrits) ;
- `annexes.tex` (versions 0.20.0, 0.18.0, 0.17.8 et 0.17.7 ; entrée *Journal d'audit* du glossaire).

Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*),
`docs/manual/guide-de-redaction.md`, la fiche `77-14-isolation-tracabilite.md` en entier (Dev Agent Record compris), puis
`onboarding.tex`, `premiers-pas.tex` et `facturation.tex` comme modèles de ton et de forme.

## Axes (tous obligatoires)

1. **Ancien texte contre nouveau, règle par règle.** L'ancien chapitre se lit par
   `git show 7c37b071e:docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex`. Reprends-le phrase par phrase, **sans partir de
   l'inventaire de la fiche** : pour chaque règle, donne la puce neuve qui la porte, le renvoi lu (fichier et ligne) ou le motif du
   retrait. Compare ensuite ton relevé à l'inventaire (52 lignes : 44 gardées, 5 renvoyées, 3 retirées). Une règle perdue est un finding.
2. **Chaque règle contre le code.** Pour R001 à R041 et chaque puce sans marqueur, ouvre le code et dis si la phrase est vraie, complète
   et sans excès. Vise d'abord les écarts à la fiche : R013 (nom d'utilisateur non modifiable, `routes/users.rs`), R024 (exemples contre
   `SITES` d'`audit_acteur_garde.rs`), R028 et R029 (`routes/auth.rs`), R030 (code à usage unique, sessions fermées), R036 (réinitialisation
   absente de l'écran, `DemoBanner.svelte`), R037 (refus, `kesh-seed/src/lib.rs`), R040 (auteur affiché, `routes/admin.rs`). Vérifie aussi
   R001 (« la liste *Action* montre tout »), R003, R004 (`backup.rs`) et R005.
3. **Libellés.** Chaque nom d'écran, de colonne, d'action et chaque message cité se lit mot pour mot au catalogue fr-CH
   (`crates/kesh-i18n/locales/fr-CH/messages.ftl`), colonnes du CSV comprises. « Réglages » est absent.
4. **Gestes.** Joue chaque procédure au code de l'écran (`audit-log/+page.svelte`, `journal-entries/[id]/+page.svelte`) : chaque étape
   est-elle possible, dans cet ordre, pour le rôle dit ? Celle qui suit une facture, un contact ou un compte aboutit-elle ?
5. **Manuel, PDF compris.** Compile une **copie** de `docs/manual` sous ton dossier temporaire (`make user`, `make admin`), zéro référence
   indéfinie. Aplatis le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`), vérifie que chaque règle y figure, et regarde les
   pages du chapitre en image. Les titres cités du manuel d'administration existent-ils ? Un autre chapitre contredit-il celui-ci
   (`l-agent-ia-et-le-serveur-mcp.tex`, `ecritures-comptables.tex`, `onboarding.tex`, `exports-de-souverainete.tex`, `securite.tex`) ?
6. **Promesses.** Relance les greps P2 à P7 de l'AC 3 sur le texte aplati : 0 après. Cherche toute promesse neuve.
7. **Guide de rédaction.** `python3 -I scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`, `--label sec:tracabilite`) : 0 phrase au-dessus
   de 25 mots, 0 erreur, 8 sous-sections, 41 marqueurs, 0 terme à éviter. À la main : une idée par puce, voix active, mots d'un lecteur ni
   comptable ni informaticien, concision (point 15), aucun numéro d'issue, de version ou d'epic, aucun nom de tiers.
8. **Annexe et glossaire.** Les quatre versions contre `CHANGELOG.md` (0.20.0, 0.18.0, 0.17.8, 0.17.7), dans l'ordre et dans la fenêtre des
   quinze dernières versions ; l'entrée du glossaire contre R002, R003 et R037.
9. **Périmètre et chiffres.** Le diff ne touche ni PDF, ni `CHANGELOG.md`, ni les fichiers réservés à Q1. Recompte depuis la source les
   chiffres du Dev Agent Record.

## Interdits

- Aucune écriture dans le dépôt : pas de `git add`, `commit`, `merge`, `checkout`, `stash`, ni `sed -i`, ni redirection vers un fichier du
  dépôt ; pas de `cargo`, `npm`, `docker`, `scripts/prepare-release.sh` ni d'autre script mutant. `make` seulement dans la copie.
- Aucune écriture sur GitHub. Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L** ; chaque finding avec sa sévérité, son fichier, sa ligne, la preuve citée et le correctif proposé ; puis la liste
des axes **exercés** et **non exercés**, avec ce qui a été lu pour chacun. Un « 0 finding » sans cette liste ne compte pas comme passe. Un finding
CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté.
