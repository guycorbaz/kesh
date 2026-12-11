# 70-1b-3 — prompt de la validation P2 (passe complète, Sonnet, contexte frais)

Dépôt : /home/gcorbaz/devel/kesh-70-1b-3 (branche story/70-1b-3-bouton-prix-catalogue, partie de epic/70-factures-recurrentes, qui contient les 70-1a, 70-1c, 70-1b-1 et 70-1b-2 livrées). Fiche : `_bmad-output/implementation-artifacts/70-1b-3-bouton-prix-catalogue.md` (relue au code le 2026-12-11 ; validation P1 Opus 0/0/6/11, rapport `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-3/validation-P1.md` à lire APRÈS ta propre lecture ; remédiée au commit `ea3d02b55`, à lire par `git show ea3d02b55`). Lis d'abord `CLAUDE.md` (§ Review Iteration Rule, § Qualité du code), la fiche, puis la fiche de la 70-1b-2 (même dossier) et le fichier d'epic `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md`.

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni compilation, ni test, ni `npm`, ni `cargo`, ni `scripts/prepare-release.sh` ni aucun script mutant, ni `gh` qui écrit, ni docker ; jamais de pkill/killall.

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Prémisses au code** : chaque chemin:ligne et chaque affirmation sur le code existant (InvoiceForm.svelte, invoice-lines.ts, InvoiceForm.test.ts et son mock i18n, helpers E2E, gel de la 75-2) sont exacts à la tête de la branche. Ce que la 70-1b-2 a livré n'est pas redemandé.
2. **Règle métier** : « rien ne change sans geste » ; éligibilité d'une ligne (prix retapé, comparaison en `Big`, description), message, lecture bloquante (DP17-bis), article archivé, seul le prix relu (ni taux ni compte). Cas limites : facture validée, ligne sans article, article supprimé, date absente, échec de lecture, double clic, lecture lente pendant laquelle la date change.
3. **AC et tests** : chaque AC a son test ; tests (b) et (b') du pluriel réalisables vu le mock `i18n.svelte` ; mutations nommées et chacune rougit un test ; E2E réalisables avec les helpers décrits ; recette visuelle des états touchés.
4. **Manuel** (`docs/manual/fr/`, PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible a sa ligne prévue dans `sec:bouton-prix-catalogue` ; les deux lignes de la 70-1b-2 à reprendre (l. 216, R047 l. 239) sont justes ; aucune phrase actuelle ne contredit la story.
5. **i18n** : clés neuves dans les quatre locales, `sitesTotal` (4360 annoncé, à recompter), gardes `sitesNonResolus` et `lint-i18n-ownership`.
6. **Décisions** : ce que la fiche dit décidé par Guy ou le Project Lead l'est bien (source citée) ; ce qui ne l'est pas est en question ; aucun choix de produit tranché en silence.
7. **Taille** : modules de production (deux annoncés) ; signal de splitting si plus de cinq.
8. **Hors périmètre signalé** : la fiche close de la 70-1b-1 (l. 630) renvoie encore le bouton à la 70-1b-2 — juge s'il faut la corriger et où.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-3/validation-P2.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.

## Axe supplémentaire de la P2

9. **Findings de la P1** : chacun est-il corrigé ou écarté avec preuve ? Un défaut est-il **né** de la remédiation `ea3d02b55` (en particulier le choix « une seule tentative » : paramètre `call?: CallOptions` de `getProduct` dans `products.api.ts`, défaut inchangé pour les autres appelants — vérifie-les tous au code ; durée du gel ; message d'échec ; mutations N16-bis à N16-quater, N53, N54) ? Signale tout recyclage.
