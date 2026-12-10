# 80-1b — revue de code P2 (passe complète, Sonnet, contexte frais)

Lecture seule : n'écris que ton rapport. Ni commit, ni push, ni `scripts/prepare-release.sh`, ni script mutant, ni `cargo`/`npm`/`make` qui écrive dans le worktree (une copie `git archive` dans ton scratchpad si tu construis ou testes), rien sur GitHub.

Story : `/home/gcorbaz/devel/kesh-80-1b/_bmad-output/implementation-artifacts/80-1b-fiche-de-bail-ecran.md` (écran des baux : liste paginée, fiche, menu, chapitre « Factures récurrentes » du manuel utilisateur). Diff : `git diff origin/epic/80-baux-loyers...HEAD` dans `/home/gcorbaz/devel/kesh-80-1b`. Captures : `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1b/captures/`. Mutations : `mutations.log` du même dossier. Lis `/home/gcorbaz/devel/kesh/CLAUDE.md` (qualité, manuel, recette visuelle, cas rares).

Axes (déclare-les tous, exercés ou non) :
1. **Correction** : chaque AC tenu par le code ; rôles (Consultation en lecture seule, renvoi depuis `/leases/new`), conflit de version (invite sur `OPTIMISTIC_LOCK_CONFLICT`, rechargement sur `LEASE_ARCHIVED`/`LEASE_NOT_ARCHIVED`), verrou des dialogues pendant l'envoi, pagination (bornes, page vide après archivage, total).
2. **Erreurs** : chacun des codes `LEASE_*` a sa clé i18n dans les quatre locales et un message utile ; aucune erreur muette.
3. **Tests** : les tests prouvent-ils ce qu'ils disent (mutations rouges réellement liées à l'AC) ? Tests verts par construction ?
4. **Manuel** (`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : toute règle visible (refus, bornes, pagination de 20, qui peut faire quoi, archivage) y figure, et rien n'y promet plus que le code. **Citations légales** (art. 257d, 257e, 266l, 269b, 269d CO ; art. 21 LTVA) : vérifie sur fedlex.admin.ch (outil de lecture de page) que chaque article dit ce que le chapitre lui fait dire ; sinon, un finding.
5. **Recette visuelle** : les captures montrent-elles chaque état touché ? Les états manquants (taux désactivé, refus de compte et de contact archivé, dialogue pendant l'envoi) sont-ils acceptables ?
6. **Qualité** : DRY (patrons repris de `products/+page.svelte`, `invoices/+page.svelte`), composants communs, JSDoc, accessibilité (rôles, libellés, focus).
Tout finding CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`.

Revue P1 (Opus) 0/0/4/11, remédiée (code `7a187412d`, fiche `6e6505729`) ; rapport `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1b/revue-P1.md`. Vérifie que la remédiation tient, sans défaut neuf (préavis non entier refusé, échec de lecture des taux de TVA, renvois du manuel, art. 257d/266/266l CO), en plus de la passe complète. Captures : `kesh-gate-logs/e80/80-1b/captures/`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1b/revue-P2.md` — décompte C/H/M/L, findings avec preuve et remède, puis **axes exercés et non exercés**.
