# 70-1b-4 — prompt de la validation P3 (passe CIBLÉE, Sonnet, contexte frais)

**Objet** : le seul commit qui ajoute ce prompt, remédiation de la P2. `git log -1 --format=%h -- <ce fichier>`, puis `git show <commit>`.
Fiche : `_bmad-output/implementation-artifacts/70-1b-4-remplacer-prix-du-jour.md`. Rapport P2 :
`$GATE_LOGS/e70/70-1b-4/validation-p2.md`. Le reste de la fiche n'est lu que pour juger ce commit. Q1 et Q2 sont chez Guy : ne pas les
compter.

**LECTURE SEULE**, hors ton rapport. Interdits : `git commit`, `git push`, `git checkout`, `cargo`, `npm`, `npx`, `make`, `sqlx`,
`docker`, `scripts/prepare-release.sh` et tout script qui écrit, toute commande `gh` qui écrit, `pkill`, `killall`.

**Une lentille : la remédiation est-elle juste, complète et sans défaut neuf ?** Déclare chaque axe EXERCÉ ou NON EXERCÉ.

1. M1 et L1 à L9 : chacun traité, et vrai au code (`audit_route_registry.rs`, `vat_recoding.rs`, `ProductPricesDialog.svelte`,
   `errors.rs`, `vat_annual_e2e.rs`).
2. Retraits (règle du montant identique et son test, `zurich_replace_ete`, capture de Consultation) : aucune référence orpheline dans la
   fiche, aucun AC sans test.
3. Manuel (`docs/manual/fr/`, PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : la marche à suivre, R3490 et R3491 ne
   se contredisent pas ; chaque règle visible reste prévue une fois.
4. Focus (AC-10) : chaque issue du panneau a une cible qui existe et n'est pas éteinte.
5. « Si Guy refuse » : complet, et la variante « oui » reste cohérente.

Classe CRITICAL, HIGH, MEDIUM ou LOW, avec `fichier:ligne` et l'extrait ; présence ou absence prouvée par un `grep -nF`. Un « 0 constat »
sans la liste des axes ne compte pas comme passe.

Rapport : `$GATE_LOGS/e70/70-1b-4/validation-p3.md`. Réponse finale : dix lignes.
