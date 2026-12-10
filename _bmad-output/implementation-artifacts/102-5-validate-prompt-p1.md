# 102-5 — validation P1 (passe complète, contexte frais)

Lecture seule : aucun fichier écrit hors du rapport `/home/gcorbaz/devel/kesh-gate-logs/e102/102-5/validation-P1.md` ; ni commit, ni push, ni `scripts/prepare-release.sh`, ni script mutant ; `gh` en lecture ; aucune compilation lourde.

Objet : la fiche `/home/gcorbaz/devel/kesh-102-5/_bmad-output/implementation-artifacts/102-5-ecart-facture-seule.md` (#2050, P1 : rapprocher une facture seule d'une transaction avec un petit écart passé sur un compte d'écart, sans fausser la facture). Règles : `/home/gcorbaz/devel/kesh/CLAUDE.md` (§ Review Iteration Rule, Pattern batch, Qualité du code, Migration breaking policy, Versions de l'API). Variante choisie : groupe d'une seule pièce admis quand `differenceAccountId` est fourni (`check_bounds`, `crates/kesh-db/src/repositories/grouped_settlements.rs`).

Axes :
1. Chaque prémisse de la fiche vraie au code (fichier:ligne lus) : `check_bounds`, `classify`, plafond `maxDifference` (proposition et acceptation), compte d'écart et ses refus, frais de rappel, arrondi, écriture, audit, annulation, rôles.
2. Les écritures restent justes : montant de la facture inchangé, écart au bon compte et au bon sens (trop-perçu, moins-perçu ; client et fournisseur), TVA éventuelle, lettrage, annulation d'un groupe d'une pièce, double règlement impossible (P1 : sortie d'argent indue).
3. Les sites qui supposent « au moins deux pièces » ailleurs (frontend, API, rapports, export, i18n quatre locales, tests) : inventaire des sites non résolus.
4. ACs testables ; tests prévus (unitaires, `#[sqlx::test]`, Playwright) et leurs mutations ; recette visuelle.
5. **Manuel** (`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible (borne, compte d'écart, refus et cause, rôles) listée à la tâche manuel ; aucune phrase actuelle qui deviendrait fausse (« au moins deux factures »…).
6. Pas de migration, pas de rupture d'API (release `c`) ; nombre de modules (règle de splitting).
7. Les deux cas d'API laissés tels quels (compte ignoré sur facture exacte ; fraction de centime refusée par l'écran) : vraiment inoffensifs ?

Rapport : findings CRITICAL/HIGH/MEDIUM/LOW avec preuve, puis **axes exercés et non exercés**.
