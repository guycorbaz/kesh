# Story 77-32a : retrait des promesses fausses du site et de la brochure

Statut : drafted (2026-12-05) · Issue : #1507 · Epic 77 (découpe de la 77-32, décision de Guy du 2026-12-05)

## Contexte et décisions

- **V1 (Guy, 2026-12-05)** : une story d'urgence qui ne fait que **retirer** ce que le site et la brochure promettent sans que Kesh le tienne. Pas de réécriture, pas d'image. Elle se publie dès qu'elle est prête.
- **V2** : la 77-32 se découpe en 77-32a (celle-ci), 77-32b (feuille de route du site alignée sur les milestones), 77-32c (brochure refaite avec captures fictives, lien depuis le README). Les phrases de feuille de route (`roadmap.html`) et la liste de releases de la brochure appartiennent à 77-32b et 77-32c.
- **V3** : la section « Built with BMAD » de `website/about.html` **disparaît**, ainsi que toute mention de BMAD sur le site (Guy : « pas nécessaire de mentionner BMAD »).
- **Branche** : `story/77-32a-retrait-promesses`, partie de `main` et non de la branche de l'epic 77. Motif : changement sans effet pour l'application, qui entre dans `main` sans attendre une release (CLAUDE.md, § *Cadence*) ; le site se publie depuis `main`.

## Périmètre

- **Retirer** ; ou remplacer une phrase par sa version vraie la plus courte quand le retrait la casse. Aucune réécriture de style, aucune image, aucune phrase neuve qui promette.
- Fichiers : `website/index.html`, `website/about.html`, `docs/manual/fr/marketing-brochure.tex`.
- Hors périmètre : le README (refait en 0.24.1) ; `roadmap.html` et la liste de releases de la brochure (77-32b, 77-32c) ; les PDF (ne se commitent pas, régénérés à la release) ; les manuels ; DE/IT/EN. Le site reste en anglais, la brochure en français. Pas de nom de tiers (G26).

## Inventaire (relevé du 2026-12-05 sur `origin/main` fd5834709)

Chaque phrase est retirée sauf mention « garder ». « Aucune preuve » = rien au code ne l'établit.

### `website/index.html` — 4 phrases

| # | Phrase (ligne) | Preuve au code | Action |
|---|---|---|---|
| I1 | « …CAMT.053 import, **multi-tenant**, multilingual » (l.76) | données isolées par `company_id`, mais l'interface ne crée ni ne bascule de société (la brochure l'avoue elle-même) | retirer « multi-tenant » |
| I2 | « Pixel-perfect… **fully compliant** with SIX 2.2 » (l.114) | `kesh-qrbill` génère un QR-facture 2.2 ; aucune validation officielle SIX, « pixel-perfect » invérifiable | « Swiss QR-Bill 2.2 PDF generation » |
| I3 | « **Multi-tenant** & RBAC — strict company-level isolation » (l.137) | RBAC : oui (`Admin/Comptable/Consultation`) ; multi-tenant côté interface : non | titre « Role-based access control » ; ôter « Strict company-level isolation » sauf preuve (G-tenant, voir *À prouver*) |
| I4 | « accounting engine… **comprehensive** unit tests » (stack) | aucune preuve de l'exhaustivité | retirer « comprehensive » |

Garder, preuve faite : « Rust 1.97 » (`rust-toolchain.toml` : 1.97.1) ; quatre langues (les quatre `messages.ftl` portent 4515 clés chacun) ; envoi de facture par e-mail (`routes/invoice_email.rs`) ; auto-hébergé, EUPL 1.2.

### `website/about.html` — 8 phrases

| # | Phrase | Preuve | Action |
|---|---|---|---|
| A1 | `<meta description>` « …**BMAD methodology**… » (l.7) | sans objet (V3) | retirer le mot |
| A2 | « ISO 20022 banking flows **mandated since 2018** » (l.52) | fait externe, rien au dépôt | retirer le segment |
| A3 | « Single-binary deployment via Docker Compose » | le déploiement compose MariaDB et l'application : pas un binaire seul | « Deployment via Docker Compose » |
| A4 | « Free, **forever** » | promesse d'avenir | « Free » |
| A5 | « Multi-tenant by design… Every database query filters by that claim — defence in depth against IDOR » | aucune preuve d'exhaustivité (« every ») ; pas de multi-société à l'écran | retirer le bloc, ou ne garder que ce que prouvent `docs/MULTI-TENANT-QUERY-PATTERNS.md` et ses gardes, cités à l'étape 0 |
| A6 | « **Pixel-perfect** generation per the SIX… » (l.108) | idem I2 | « Generation per the SIX… guidelines » → retirer « Pixel-perfect » |
| A7 | « CAMT.053… **required for automated reconciliation since 2018** » (l.112) | fait externe ; Kesh propose des rapprochements, ne réconcilie pas seul | « ISO 20022 bank statement import » |
| A8 | Section **« Built with BMAD »** entière (l.134-157) et l'éventuel lien d'ancre | sans objet (V3) | supprimer la section, le commentaire `<!-- BMAD -->` et toute ancre |

### `docs/manual/fr/marketing-brochure.tex` — 39 phrases

| # | Phrase (ligne) | Preuve | Action |
|---|---|---|---|
| B1 | « fiduciaire gérant plusieurs dossiers clients » (97) | aucune bascule de société à l'écran | retirer le segment |
| B2 | « Conforme au Code des obligations suisse » (101) | aucune preuve ; la conformité légale relève du comptable (CLAUDE.md) ; la brochure dit elle-même que la mise en forme 959a-c reste à faire | retirer la puce |
| B3 | « implémente nativement… Art. 957a et 958f… OLICo RS 221.431 » (137) | aucune preuve | retirer la phrase ; la boîte « Conformité réglementaire suisse » ne garde que le journal d'audit |
| B4 | « aucune entrée [du journal] n'y est modifiable » (139) | `repositories/audit_log.rs` porte des `DELETE` (l.447, 482, démo/tests) ; aucune garde en base | retirer |
| B5 | « hash SHA-256 accompagne **tous** les exports » (139) | seul le ZIP de souveraineté porte le manifeste SHA-256 | « le ZIP d'export porte un manifeste SHA-256 » |
| B6 | « recherche réglementaire dédiée (605 lignes documentées) » (139) | chiffre invérifiable | retirer |
| B7 | « Compatible avec **toutes** les applications e-banking… PostFinance, Raiffeisen, UBS, Credit Suisse, Migros Bank, Twint Pro » (151) | aucune preuve ; noms de tiers (G26) | « conformes au standard QR Bill 2.2 » |
| B8 | « factures QR Bill compatibles avec **tous les** e-banking » (237) | idem | « factures QR Bill » |
| B9 | « Réconciliation **automatique** avec scoring » (167) | `kesh-reconciliation/src/matching.rs` calcule un score ; Kesh **propose**, l'utilisateur valide | « propositions de rapprochement classées par score, que vous validez » |
| B10 | « Réconciliation automatique avec scoring + manuelle » (389, liste de livraison) | idem | même remplacement |
| B11 | Titre « Multilingue à **100 %** » et « **entièrement** traduite » (176-179) | quatre catalogues de 4515 clés, mais l'écran de la feuille de route avoue des écrans servis en français seulement | « Multilingue », sans « 100 % » ni « entièrement » |
| B12 | « …ou les **fiduciaires** multilingues » (179) | idem B1 | retirer le segment |
| B13 | « rapports comptables disponibles dans **chacune des 4 langues** » (181) | PDF : libellés par i18n ; CSV : `csv.rs` « i18n exports déférée » | retirer la phrase |
| B14 | « chez vous **ou votre fiduciaire** » (193) | idem B1 | « chez vous » |
| B15 | « Aucune donnée transmise à un cloud tiers **sans votre consentement explicite** » (193) | Stripe, PayPal, Wise, SMTP existent ; consentement non prouvé | voir *À prouver* ; à défaut, retirer la phrase |
| B16 | Boîte « Fiduciaires : une instance par dossier », §1 « multi-société » (207) | modèle de données oui, interface non | retirer la boîte entière |
| B17 | même boîte, §2 « Une piste pour les fiduciaires… reste à construire » (209) | promesse | retirée avec B16 |
| B18 | « solution comptable **complète** » (242) | aucune preuve ; la brochure dit que salaires et comptes annuels légaux manquent | « solution comptable » |
| B19 | « Facturation client **en lot** » (261) | aucune route de lot pour les factures client (`lib.rs`: `/api/v1/invoices` unitaire ; les lots existent pour paiements et fournisseurs seulement) | « Facturation client avec QR Bill et suivi des échéances » |
| B20 | « réconciliation **en un clic** » (262) | aucune preuve | « réconciliation assistée » |
| B21 | « gère **parfaitement** les structures à but non-lucratif » (292) | aucune preuve | « gère les… » |
| B22 | « Suivi des **cotisations membres** et dons » (294) | aucun code (grep `cotisation`, `membership` : rien d'applicatif) | retirer la puce |
| B23 | « Comptes annuels lisibles pour l'assemblée générale » (295) | aucune preuve | retirer la puce |
| B24 | « Conservation 10 ans **conforme OLICo**… Art. 83b CC » (296) | aucune preuve | retirer la puce |
| B25 | Boîte persona « **Fiduciaire** », intro « plateforme moderne pour vos dossiers clients » (310-314) | idem B1 | retirer la boîte entière (B25 à B28) |
| B26 | « Architecture **multi-tenant**… *(bascule à venir)* » (317) | idem | retirée avec B25 |
| B27 | « Isolation stricte… *(sélecteur prévu pour une version ultérieure)* » (318) | promesse + aucune preuve de « conformité protection des données et secret professionnel » | retirée avec B25 |
| B28 | « Journal d'audit centralisé pour la responsabilité fiduciaire » (319) | aucune preuve | retirée avec B25 |
| B29 | « **10 à 100 fois** plus rapide que Node.js ou Python » (356) | aucune mesure | retirer |
| B30 | « bundle… **50 à 150 Ko** gzippé » (358) | aucune mesure au dépôt | retirer |
| B31 | « Pas de **race conditions silencieuses** », « pas de virtual DOM coûteux comme React » (356-358) | aucune preuve | retirer |
| B32 | MariaDB « **excellente performance** pour la majorité des workloads PME » (362) | aucune mesure | retirer ; garder « MySQL n'est pas pris en charge » |
| B33 | TVA : « *(Format e-décompte ESTV et taux de la dette fiscale nette **à venir** …)* » (411) | promesse | garder seulement ce qui est livré (« le rapprochement avec le solde du compte de TVA reste à la charge de l'utilisateur ») |
| B34 | Bloc « **Dans une version ultérieure** » : budgets, justificatifs (415) | promesse | retirer le bloc |
| B35 | Bloc « **Vision (v0.4+)** » : QES, e-décompte, PDF/A, DE/IT/EN des manuels, webhooks, devises (420) | promesses (la multi-devise est livrée, listée plus haut) | retirer le bloc |
| B36 | « ~**5 à 20 CHF**/mois », « ~**5 à 15 CHF**/mois » (540-543) | chiffres invérifiables | retirer les montants |
| B37 | « prestation d'installation… par un fiduciaire / **ESN partenaire** » (545) | aucun partenaire | retirer la puce |
| B38 | « financé par contributions volontaires, **prestations partenaires**… » (606) | aucune preuve | retirer le paragraphe |
| B39 | « un **partenaire Kesh certifié** via notre **annuaire en ligne** » (628) ; « moins de **5 minutes** » (619) ; « moins d'**une heure** » (623) | aucun programme, aucun annuaire ; durées invérifiables | retirer les trois |

**Total : 51 phrases** (index 4, about 8, brochure 39). Renvoyées à la 77-32b : les 3 phrases de `roadmap.html` (« automatic reconciliation + scoring », deux occurrences de « multi-tenant scoping »). Renvoyée à la 77-32c : la liste de releases de la brochure.

## À prouver à l'étape 0 (sinon retirer)

1. B15 (consentement avant tout envoi à un tiers) : relire les routes Stripe, PayPal, Wise, SMTP ; l'envoi part-il d'un geste de l'utilisateur ?
2. I3 et A5 (isolation par société) : citer `docs/MULTI-TENANT-QUERY-PATTERNS.md` et la garde qui l'exécute, ou retirer « strict » et « every ».
3. Le lien `\keshWebsite/discussions` (brochure, « 3. Rejoignez la communauté ») : vérifier que GitHub Discussions est activé (`gh api repos/guycorbaz/kesh --jq .has_discussions`, lecture seule) ; sinon retirer la mention.

## Critères d'acceptation

1. Chaque ligne de l'inventaire est retirée ou remplacée comme indiqué ; aucune phrase neuve n'ajoute de promesse. `git diff --stat` ne touche que les trois fichiers, la fiche et `sprint-status.yaml`.
2. **Greps négatifs, tous vides** (`grep -niE`, sur les `.html` et le `.tex`, commentaires exclus) :
   - `conforme au code des obligations|957a|958f|OLICo|83b` ;
   - `100 ?\\?%|chacune des 4 langues|entièrement traduite` ;
   - `en lot|cotisation|un clic` ;
   - `multi-tenant|multi-société|multi-soci|company-level isolation|plusieurs dossiers|fiduciaire gérant|dossiers clients|une instance par dossier` ;
   - `toutes les applications|tous les e-banking|tous les e-banking|PostFinance|Raiffeisen|UBS|Twint|Migros|Credit Suisse` ;
   - `partenaire|annuaire|ESN|certifi` ;
   - `BMAD|Built with` ;
   - `fully compliant|pixel-perfect|single-binary|forever|comprehensive|since 2018|mandated` ;
   - `605 lignes|10--100|50--150|5--20 CHF|5--15 CHF|5 minutes|moins d'une heure|excellente performance` ;
   - `à venir|ultérieure|Vision \(v0\.4` (brochure, hors liste de releases de la 77-32c).
3. Positifs (un grep négatif vide sur un fichier mal lu ne prouve rien) : chaque fichier contient encore son titre (`Pourquoi Kesh`, `Pour qui est Kesh`, `Tarification et licence` ; `Role-based access control` ; `Swiss QR-Bill`) et la brochure compile en syntaxe (`\begin`/`\end` équilibrés, contrôle par `grep -c`, sans compilation).
4. La section de `about.html` retirée ne laisse ni ancre ni lien orphelin (`grep -n "#bmad\|href=\"#" website/*.html`).
5. **G18** : `MULTI_SOCIETE_*` compte des occurrences dans la brochure ; B1, B15 à B17 et B25 à B28 en retirent. Le total attendu se **recompte depuis la source** (lire G18, l.1557-1690 de `textes_coherents.rs`, et ajuster le décompte dans le même commit, garde rouge puis verte), sans affaiblir la garde.
6. **Manuel** : le site et la brochure ne promettent plus ce que le manuel utilisateur dit absent (aucune bascule de société, pas de salaires, pas de comptes annuels normés) ; relever à l'étape 0 toute règle du manuel (`docs/manual/fr/`, PDF aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) que la brochure contredit encore, sans la corriger ici.
7. Pas de PDF commité (`git status` : aucun `.pdf` modifié) ; `\keshVersion` et les macros de version inchangés.
8. Gate : `cargo fmt --all -- --check` et `cargo nextest run -E 'binary(textes_coherents)'` verts. Pas d'E2E (aucun code d'application). Aucune compilation de la brochure.

## Tâches

1. Étape 0 : relever les trois « À prouver », figer le recompte de G18, lister les sites de chaque phrase (`grep -n`, `.html` et `.tex`) ; vérifier que chaque phrase de l'inventaire a toujours son numéro de ligne à la tête de `main`.
2. `index.html` et `about.html` : I1-I4, A1-A8 ; un commit.
3. Brochure : B1-B39 ; recompte de G18 ; un commit.
4. Greps négatifs et positifs du critère 2 et 3, versés au Dev Agent Record ; gate ciblé.
5. **Manuel** : aucune règle neuve à écrire (retrait seulement) ; consigner au Dev Agent Record le résultat du critère 6.
6. Revue : une passe complète (modèle différent du rédacteur), prompt qui nomme le manuel et exige les axes exercés et non exercés ; lentille : « reste-t-il une promesse sans preuve dans les trois fichiers ? ».

## Notes de version

Site et brochure : retrait des affirmations que Kesh ne tient pas (conformité légale, facturation en lot, cotisations, multi-société, partenaires certifiés, chiffres de performance) et de la section sur la méthode de développement. Sans effet sur l'application.
