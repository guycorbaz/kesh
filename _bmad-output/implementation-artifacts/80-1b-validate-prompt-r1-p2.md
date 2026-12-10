# 80-1b — validation, boucle neuve du 2026-12-10, passe P2 (Sonnet, contexte frais)

Lecture seule : n'écris aucun fichier hors du rapport, ni commit, ni push ; ne lance ni `scripts/prepare-release.sh`, ni `sqlx migrate`, ni aucun script mutant, ni `gh` en écriture.

Dépôt : `/home/gcorbaz/devel/kesh-80-1b` (branche `story/80-1b-fiche-de-bail-ecran`, partie de `epic/80-baux-loyers`, qui porte la 80-1a close et main v0.26.0). Règles : `CLAUDE.md` (font foi).

Objet : la fiche `_bmad-output/implementation-artifacts/80-1b-fiche-de-bail-ecran.md`, réalignée le 2026-12-10 (entrée du Change Log de ce jour). Valide-la comme `bmad-create-story validate` : un développeur peut-il l'exécuter sans deviner, et sans écrire faux ?

Axes à exercer :
1. **Chaque site cité au code** (fichier:ligne, route, code d'erreur, clé i18n, champ, composant) existe tel que dit, dans cette branche. Comptes (16 codes `LEASE_*`, 22 clés `error-lease-*`) recomptés depuis la source.
2. **Ce que la 80-1a a livré** (`crates/kesh-api/src/routes/leases*`, `crates/kesh-core/src/leases/`, `crates/kesh-db/src/repositories/leases.rs`, `frontend/src/lib/features/leases` s'il existe) : la fiche s'appuie-t-elle sur le contrat réel (formes JSON, rôles, refus, `total`, contact `{id,name}`) ?
3. **Socle de l'interface** (`PageHeader`, `EmptyState`, `ui/table`, `StatusBadge`, `Amount`, `Button`, jetons) et ses gardes (tests statiques qui refusent un usage) : la fiche les emploie-t-elle comme le code l'exige ?
4. **Dialogues** : patron de verrou pendant l'envoi (`DeleteBankImportAction.svelte` l. 122-133) ; erreur affichée dans le dialogue ; mutations M-verrou et M-lien réellement rougissantes.
5. **Taux de TVA désactivé** (89-7, variante (b)) : patron de l'article, fonction pure ; E2E de référence.
6. **Manuel** : le chapitre prévu (`docs/manual/fr/…`, langage clair de l'Epic 77, glossaire, un concept par `\subsection`) ; **toute règle visible** (refus, bornes, droits par rôle, archivage) y est-elle listée dans la tâche « manuel » ? Lis le manuel actuel, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`.
7. **Règle des cinq modules**, recoupements (Epic 100 : 98-5, 98-6, 98-7 ; 70-1b-1 ; Epic 91 menu), recette visuelle, E2E prévus, AC testables.
8. **Décisions du Project Lead** (Q-1 chapitre « Factures récurrentes », Q-3 locataire modifiable, 89-7 (b), une facture de loyer par bail, acomptes hors fiche) : la fiche les respecte-t-elle partout ?

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1b/validation-r1-p2.md` — findings classés CRITICAL/HIGH/MEDIUM/LOW, chacun avec preuve (fichier:ligne, extrait) et correctif proposé ; puis la liste des **axes exercés et non exercés**. Un « 0 finding » sans cette liste ne compte pas.

Axe supplémentaire de la P2 : la remédiation de la P1 (commit `c82972c86`, rapport `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1b/validation-r1-p1.md`) est-elle juste et complète, et n'a-t-elle rien cassé ailleurs dans la fiche (cohérence AC ↔ tâches ↔ tests ↔ manuel) ?
