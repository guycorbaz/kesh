# 70-1b-1 — validation P3 (bmad-create-story validate), modèle Opus, contexte frais

Lis /home/gcorbaz/devel/kesh/CLAUDE.md (règles ; elles font foi) puis la fiche
`_bmad-output/implementation-artifacts/70-1b-1-fiche-article-prix-dates.md` du worktree
`/home/gcorbaz/devel/kesh-70-1b-1` (branche story/70-1b-1-fiche-article-prix-dates, réécrite
sur main v0.26.0 le 2026-12-10). Lecture seule : tu n'écris aucun fichier hors du rapport
ci-dessous, tu ne lances ni `scripts/prepare-release.sh`, ni script mutant, ni `git commit`,
ni `gh` en écriture.

Revue adversariale de la fiche contre le code réel (chaque site cité relu au fichier:ligne).
Axes :
1. Exactitude des sites cités (backend produits/prix, `PRODUCT_PRICE_TODAY_LOCKED`, `PUT` produit et `unitPrice`, frontend `routes/(app)/products/`).
2. Complétude des AC et des mutations ; tests Playwright pour chaque parcours ; recette visuelle.
3. Règles métier : droits comptable/administrateur (DP20), 409 sans fusion, angle mort du passage de minuit (Q1) — un écrasement silencieux d'un prix par l'administrateur altère une donnée : selon CLAUDE.md § « Les cas rares s'écrivent », ce qui protège les données se code ; juge si la fiche le traite.
4. Manuel : `docs/manual/` (chapitre `carnet-d-adresses.tex` et la section de la 70-1c), PDF compris, aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; toute règle visible doit y figurer.
5. i18n quatre locales, `sitesTotal`, recoupements Epic 98/100 (98-5, 98-7), règle de splitting (cinq modules).
6. Cohérence interne de la fiche (Change Log, tâches, AC, décisions du Project Lead : deux dialogues, pas de fusion sur 409).

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-1/validation-p3.md` — findings classés
CRITICAL/HIGH/MEDIUM/LOW, chacun avec sa preuve (ligne lue) et un remède ; liste des axes
**exercés et non exercés** (un « 0 finding » sans elle ne compte pas) ; décompte final.

Passe P3 : la fiche a été remédiée après P1 (45054379d) puis après P2 (rapports :
`/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-1/validation-p1.md` et `validation-p2.md`). Vérifie que chaque finding P1 est
réellement résolu, et cherche en priorité les défauts nés de la remédiation (verrou de « Modifier » pendant la relecture et le `PUT`, recoupement 98-6 et `<input type="date">`, mutations renommées MU, relecture avant le `PUT`,
avis `product-error-price-changed`, angle mort résiduel, `formatPrice` et quatre décimales, `ui/table`).
Q2 (comptable et prix du jour de création) est une question ouverte au Project Lead : ne la compte pas
comme finding.
