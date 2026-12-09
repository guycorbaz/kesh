# Prompt — validation P3 ciblée de la fiche `99-1-contact-conflit-saisie-gardee` (#1370)

**Modèle : Haiku. Contexte frais. Passe ciblée, une seule lentille : la cohérence interne de la fiche après sa dernière remédiation.** Lecture seule ; langue du rapport : français.

Donne-toi le diff unique aplati du dernier commit de la fiche : `git show HEAD~1 -- _bmad-output/implementation-artifacts/99-1-contact-conflit-saisie-gardee.md` (remédiation de la validation P2 : M1 conditions de paiement, L1 à L7), puis lis la fiche entière `_bmad-output/implementation-artifacts/99-1-contact-conflit-saisie-gardee.md`.

## À contrôler

1. Les AC 3, 7, 8 et le comportement (paragraphe `paymentCondition`) ne se contredisent plus : en conflit, la saisie reste dans les deux champs ; seul « repris » les change ensemble.
2. Les numéros : AC cités par les tâches (T1 « AC 1 à 13 »), mutations M1 à M15 toutes dans T7 et rattachables à un AC, règles R1 à R9 du manuel (T5) cohérentes avec le comportement, notes de version.
3. Chaque `chemin:ligne` cité de la remédiation existe : `grep -nF`/`sed -n` sur `contacts/+page.svelte` (`:103`, `:583`, `:1197`), `bank-accounts/+page.svelte:2023-2037`, `InvoiceForm.svelte:1477`.
4. Aucun reste de la question retirée (contact archivé par le 409) : `grep -n` « archiv » dans la fiche.
5. Cohérence avec `_bmad-output/planning-artifacts/epic-99-listes-et-contacts.md` (recoupements, questions).

## Interdits

Aucun fichier écrit hors de ton rapport `kesh-gate-logs/99-1/validation-p3.md`. Ni `cargo`, `npm`/`npx`, `make`, aucun `scripts/*` (dont `scripts/prepare-release.sh`), ni `docker`, `mariadb`, `sqlx`, ni `git commit|checkout|stash|restore|reset|push|worktree`, ni `gh` en écriture, ni `sed -i`, `tee`, `>` vers le dépôt.

Un finding CRITICAL ou HIGH qui affirme une absence se prouve par `grep -nF`. Pour chaque finding : sévérité, preuve, remède minimal. **Termine par les axes exercés et non exercés** ; sans cette liste, la passe ne compte pas.
