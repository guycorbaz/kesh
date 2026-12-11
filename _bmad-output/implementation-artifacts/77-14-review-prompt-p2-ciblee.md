# Prompt de la revue de code P2 — story 77-14

**Modèle Sonnet, contexte frais, lecture seule.** La P1 (Sonnet, tête `637d9ff1d`) a rendu 0/0/0/5. Périmètre : `git diff 637d9ff1d..HEAD`, hors
ce qui vient de la fusion de l'epic (`3cd860424`, commit de fusion `37c1f82d3`, relu en diff combiné : il doit être vide de résolution).

Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*), `docs/manual/guide-de-redaction.md` et la fiche
`77-14-isolation-tracabilite.md` (D1, règles, Change Log, Dev Agent Record).

## Partie 1 — passe complète : *Bienvenue* et les gardes

Le chapitre *Isolation des données par société* est retiré et fondu dans *Bienvenue* (variante A, décision de Guy du 2026-12-08).

1. **Règle perdue.** Relis l'ancien chapitre (`git show 637d9ff1d:docs/manual/fr/chapitres/utilisateur/isolation-des-donnees-par-societe.tex`)
   phrase par phrase : chaque règle visible est-elle à *Bienvenue* (R002, R007), renvoyée, ou retirée avec un motif juste ?
2. **R007 contre le code** (`routes/users.rs`, création d'un utilisateur ; `configuration.tex` du manuel d'administration, *Cas d'usage fiduciaire*).
   Sa place, après la liste « Ce que Kesh ne fait pas », se lit-elle bien ? Répète-t-elle R002 ?
3. **Gardes.** G18 : deux fragments retirés de `MULTI_SOCIETE_ASSUME`, total 19 → 16 (recompte depuis la source), commentaire juste. G29 : 24
   chapitres, `user-manual.tex` et `chapitres.txt` d'accord. Aucune garde n'est affaiblie.
4. **Restes.** Aucun renvoi, titre ou fichier ne nomme encore le chapitre retiré (manuels, site, README, `docs/`) ; la fiche ne garde la
   variante B que dans l'historique du Change Log.

## Partie 2 — passe ciblée : le lot de LOW et la capture

Lentille unique : **chaque phrase changée de `tracabilite-journal-d-audit.tex` est-elle vraie au code, claire, et sans règle perdue ?**

5. Pour chaque ligne retirée ou fondue, donne la phrase qui porte encore la règle. Vise R001 (contenu d'une entrée), R008 (langue des libellés,
   export compris), R012, R020 (dix colonnes), R024 et R025 (marque « (clé API) », nom du créateur, agent), R035 et R037.
6. Vise aussi le contenu neuf : *N° d'entité* (`audit-log/+page.svelte`, `onchange`) ; clés **listées** et non comptées, utilisateurs et
   clés sans société (`companies.rs`, `RevokedKey`, `reattach_orphan_principals_in_tx` ; `kesh-seed/src/lib.rs`, `reset_body`) ; les trois entrées de
   l'import (`routes/admin.rs`). Les étiquettes `sec:cles-api` et `sec:tracabilite-reparation` résolvent.
7. **La capture** `docs/manual/fr/screenshots/journal-audit.png` : regarde-la. Lisible, conforme à la légende et au chapitre, thème clair, aucune
   donnée réelle, aucun chemin personnel.

## Pour les deux parties

8. **Manuel, PDF compris** : compile une **copie** de `docs/manual` dans ton dossier temporaire (`make user admin`), zéro référence indéfinie ;
   aplatis le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`) ; regarde en image les pages des deux chapitres (titre seul en bas de page).
9. **Mesures** : `python3 -I scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`) sur les deux chapitres ; recompte les chiffres du
   Dev Agent Record.

## Interdits

Aucune écriture dans le dépôt ni sur GitHub ; pas de `git add`, `commit`, `merge`, `checkout`, `stash`, `sed -i` ; pas de `cargo`, `npm`, `docker`,
`scripts/prepare-release.sh` ni d'autre script mutant ; `make` seulement dans la copie ; aucun sous-agent.

## Livrable

Le décompte **C / H / M / L** ; chaque finding avec sévérité, fichier, ligne, preuve citée et correctif proposé ; puis la liste des axes
**exercés** et **non exercés** (1 à 9), avec ce qui a été lu pour chacun. Un « 0 finding » sans cette liste ne compte pas comme passe. Une absence
affirmée en CRITICAL ou HIGH se vérifie d'abord par `grep -nF`.
