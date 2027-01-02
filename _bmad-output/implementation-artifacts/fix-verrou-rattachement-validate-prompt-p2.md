# fix-verrou-rattachement — validation de la fiche, P2 (passe complète, Opus, contexte frais)

Tu valides, en adversaire, `_bmad-output/implementation-artifacts/fix-verrou-rattachement.md` (P1 : `POST …/link-entry` ne verrouille pas l'autre compte bancaire de l'écriture), selon `bmad-create-story` en mode *validate*. Deuxième passe : la P1 (Sonnet, 0/0/3/6) est remédiée et la fiche raccourcie ; juge la fiche telle qu'elle est, puis seulement compare au rapport `$GATE_LOGS/verrou/validation-p1.md`. Lis d'abord `CLAUDE.md` (Review Iteration Rule, « Les cas rares s'écrivent », « Toute règle visible s'écrit au manuel »).

Arbre de la fiche : `<worktree>` (branche `story/fix-verrou-rattachement`). Le code à lire est celui de la 0.33.0, `git show local/reunion-033:<chemin>` ou `main` une fois la 0.33.0 publiée ; la base de la fiche ne l'a pas (étape 0).

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni `cargo`, ni `npm`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **La prémisse** : suis au code les deux gestes simultanés. La seconde écriture est-elle possible ? La « portée réelle » (prestataire seulement) est-elle juste, ou un geste entre comptes ordinaires refuse-t-il quelque chose ? (#1869 est tranchée par Guy : ne la rouvre pas.)
2. **D1** : la lecture trouve-t-elle tous les comptes utiles (grand livre partagé, plusieurs lignes, devise) ? Refaite à chaque tentative ? Une connexion de trop demandée au pool ? `provider_review::bank_accounts_on_ledgers` convient-elle, sur le pool et sous transaction ?
3. **D2** : place de la relecture par rapport au verrou de l'écriture et à la naissance de la vue ; ce que la vue peut manquer ; `409` plutôt qu'une reprise.
4. **Ordre des verrous** : cherche un geste qui demande un verrou nommé (`GET_LOCK`, tout le dépôt) en tenant une ligne, ou dans un autre ordre. Reprise sur interblocage : verrous rendus ?
5. **Inventaire** : refais-le depuis les appels de `with_account_lock*` et depuis les `UPDATE bank_transactions`, sans partir du tableau. Chaque verdict « pas de trou », `…/cancel` et `…/split` surtout, est-il prouvé ?
6. **Clos, archivé, autre société** : comportements annoncés contre le code ; fuite par `details.bankAccountId` ou par l'attente.
7. **Tests** : l'ordre est-il vraiment forcé ? Sans le correctif, le geste de la banque finit-il, ou attend-il la ligne de l'écriture (numérotation, clés étrangères, index) ? Les 200 ms de la sonde suffisent-elles contre un faux vert ? Chaque mutation rougit-elle le test nommé ? Un AC a-t-il perdu sa preuve dans la réduction de sept à quatre ? Risque d'échec par le délai de cinq secondes ?
8. **Contrat** : aucun code ni champ neuf ; tableau de `docs/api-external.md`, lignes à changer et lignes à laisser.
9. **Manuel** (`docs/manual/`) contre le code et contre la fiche, PDF compris, aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : R3506, « Rattacher une transaction à une écriture », et toute phrase sur deux gestes simultanés, y compris dans `comptes-prestataires.tex`.
10. **Notes de version et angles morts** : rien de promis que la correction ne fasse, l'ordre inverse surtout.
11. **Remédiation P1** : chaque constat traité, sans défaut né du correctif ; le dire si c'est un recyclage.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW, avec fichier:ligne et extrait ; toute absence ou présence affirmée s'appuie sur une sortie `grep -nF` copiée. Rapport : `$GATE_LOGS/verrou/validation-p2.md` (bilan chiffré, axes exercés et non exercés, constats). Un « 0 constat » sans la liste des axes ne compte pas. Réponse finale : bilan en dix lignes.
