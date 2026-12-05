# Story 77-32a : retrait des promesses fausses du site et de la brochure

Statut : review (2026-12-05), développée ; validations P1, P2 et P3 remédiées · Issue : #1507 · Epic 77 (découpe de la 77-32, décision de Guy du 2026-12-05)

## Contexte et décisions

- **V1 (Guy, 2026-12-05)** : une story d'urgence qui ne fait que **retirer** ce que le site et la brochure promettent sans que Kesh le tienne. Pas de réécriture, pas d'image. Elle se publie dès qu'elle est prête.
- **V2 : découpage de la 77-32** en trois stories, déclaré ici et au `sprint-status.yaml` (lignes 77-32b et 77-32c, `backlog`) :
  - **77-32a** (celle-ci) : retrait seul, sur `index.html`, `about.html`, `website/README.md` (une ligne) et la brochure ;
  - **77-32b** : feuille de route du site (`roadmap.html`) alignée sur les milestones, y compris ses phrases de promesse (« automatic reconciliation… », « multi-tenant scoping », « in one click ») ;
  - **77-32c** : brochure refaite avec captures fictives, section « Feuille de route » remplacée, lien depuis le README.
  La fiche 77-32 garde son périmètre d'origine tant que 77-32b et 77-32c n'ont pas leur fiche ; l'orchestrateur la réduira alors.
- **V3** : toute mention de BMAD disparaît du site (Guy : « pas nécessaire de mentionner BMAD »), `website/README.md` compris (il est publié par Pages).
- **Retrait par blocs** (choix de l'orchestrateur, 2026-12-05) : on supprime des **blocs entiers** plutôt que de vider des phrases ; c'est le retrait le plus court.
- **Branche** : `story/77-32a-retrait-promesses`, partie de `main` et **non de la branche de l'epic 77**. **Dérogation** à la règle « une story se fusionne dans la branche de son epic », couverte par V1 (« publier dès que prête ») : le changement est sans effet pour l'application, entre dans `main` sans attendre une release (CLAUDE.md, § *Cadence*), et le site se publie depuis `main` (`deploy-pages.yml`, sur tout push qui touche `website/**`). Les branches `epic/77` et `story/77-32` ne touchent aucun des fichiers visés ; G30 et `README_POSITIF` (story 77-33) sont déjà dans `main` (v0.24.1) : aucun conflit attendu.
- **Ce qui se publie, et quand** : le site se publie à la fusion. **Le PDF de la brochure** (`docs/manual/fr/marketing-brochure.pdf`, versionné dans `main`) **et l'actif `kesh-brochure-0.24.1.pdf` de la release v0.24.1 gardent les promesses fausses jusqu'à la prochaine release**, sauf si Guy accepte la **question V5** : régénérer le PDF et remplacer l'actif de la v0.24.1 par exception. Cette décision lui revient ; si elle est oui, l'orchestrateur le fait **après la fusion**. La story ne commite aucun PDF.
- **Points qui étaient « à prouver », tranchés** (validation P1, relus au code) : B15 (consentement explicite) est **retirée** (« consentement explicite » est un terme juridique que le code ne peut pas établir : SMTP, PayPal, Stripe et le serveur des cours de change envoient des données au-dehors, chaque envoi partant d'un réglage ou d'un geste, ce qui n'est pas un consentement établi) ; I3 et A5 (isolation par société) sont **retirées** (le claim `company_id` du jeton existe, `auth/jwt.rs:47`, mais aucune garde ne contrôle que chaque requête filtre par société, et l'issue #1201 est ouverte) ; GitHub Discussions est **activé** (`has_discussions: true`), le lien de la brochure reste.

## Périmètre

- **Retirer** ; ou remplacer une phrase par sa version vraie la plus courte quand le retrait la casse. Aucune réécriture de style, aucune image, aucune phrase neuve qui promette.
- Fichiers : `website/index.html`, `website/about.html`, `website/README.md` (sa seule ligne `about.html`), `docs/manual/fr/marketing-brochure.tex`, et `crates/kesh-api/tests/textes_coherents.rs` (G18 et G25, voir critères 4 et 4-bis) ; la fiche et `sprint-status.yaml`.
- Hors périmètre : le README (refait en 0.24.1) ; `roadmap.html` et `issues.html` (77-32b) ; les PDF ; les manuels ; DE/IT/EN ; la bannière de l'accueil (`index.html` l.70, 77-32). Le site reste en anglais, la brochure en français. On nomme les partenaires d'intégration (PayPal, Stripe, Wise), jamais une compatibilité avec une entreprise concurrente ou une banque sans preuve (décision de Guy du 2026-12-05).
- Autres gardes, relues : G19 lit `website/` mais le site ne contient aucune URL `raw.githubusercontent.com` ; G26 lit tout le dépôt sauf `_bmad-output/implementation-artifacts/` : un retrait ne peut pas la faire rougir ; G30 lit le README et `website/img/vitrine/`, non touchés ; G2, G4, G5, G20, G4-ter lisent la brochure (`manuels_fr()` exige `\begin{document}`) par des contrôles négatifs, qu'un retrait ne met pas en défaut ; G4-bis lit le manuel utilisateur, `getting-started` et les catalogues, non la brochure ; G29 ne concerne pas la brochure ; **G25 rougit** : son exception `documentation projet` de la brochure (`G25_EXCEPTIONS`, `ExceptionG25`, motif « documentation du projet Kesh (:498) ») ne vise que la `keshnote` finale de la section « Feuille de route » (l.499), supprimée ; une exception qui n'excuse plus aucune occurrence est périmée et fait échouer la garde (critère 4-bis).

## Inventaire (relevé du 2026-12-05 sur `origin/main` fd5834709, numéros de ligne corrigés en validation P1)

Chaque phrase est retirée sauf mention « garder ». « Aucune preuve » = rien au code ne l'établit.

### `website/index.html`

| # | Phrase (ligne) | Preuve au code | Action |
|---|---|---|---|
| I1 | « …CAMT.053 import, **multi-tenant**, multilingual » (l.76) | l'interface ne crée ni ne bascule de société | retirer « multi-tenant » |
| I2 | « Pixel-perfect… **fully compliant** with SIX 2.2 » (l.114) | aucune validation officielle SIX ; « pixel-perfect » invérifiable | « Swiss QR-Bill 2.2 PDF generation » |
| I3 | « **Multi-tenant** & RBAC — strict company-level isolation » (l.137) | RBAC : oui ; isolation « stricte » : aucune garde | titre « Role-based access control » ; retirer « Strict company-level isolation » |
| I4 | « accounting engine… **comprehensive** unit tests » (l.158) | aucune preuve de l'exhaustivité | retirer « comprehensive » |
| I5 | « **Compliance**, security… for… **accounting professionals** » (l.97) | promesse de conformité, public non établi | « Security and a modern stack — designed from day one for freelancers and SMEs. » |
| I6 | « **one-click** invoice emailing » (l.114) | même classe que B20 | retirer « one-click » |

**Décision de Guy du 2026-12-05 (M2 de la validation P2, écarté)** : la formulation « les données restent sur votre serveur » est celle que Guy a choisie. On **garde** donc « Your data stays on your infrastructure » (`index.html` l.146), « Souverain (vos données restent chez vous) » (brochure l.105) et la `keshtip` « Notre conviction » (brochure l.117) ; aucun grep négatif ne les vise.

Garder, preuve faite : « Rust 1.97 » (`rust-toolchain.toml` : 1.97.1) ; quatre langues (les quatre `messages.ftl` portent 4515 clés chacun) ; envoi de facture par e-mail (`routes/invoice_email.rs`, destinataire verrouillé l.76) ; auto-hébergé, EUPL 1.2 ; SPA SvelteKit (`adapter-static`).

### `website/about.html` et `website/README.md`

| # | Phrase | Preuve | Action |
|---|---|---|---|
| A1 | `<meta description>` « …**BMAD methodology**, and **Swiss compliance focus** » (l.7) | sans objet (V3) ; promesse de conformité | « Kesh project — mission and architecture. » |
| A2 | « ISO 20022 banking flows **mandated since 2018** » (l.52) | fait externe, rien au dépôt | retirer le segment |
| A3 | « Single-binary deployment via Docker Compose. **Your accounting data never leaves your servers unless you choose to back it up off-site.** » (l.56) | le déploiement compose MariaDB et l'application ; les factures partent par SMTP, Kesh appelle PayPal, Stripe et le serveur des cours | « Deployment via Docker Compose. Your data stays on your server. » : la seconde phrase **se remplace** par cette formulation, choisie par Guy (2026-12-05) ; elle n'est pas retirée |
| A4 | « Free, **forever** » (l.57) ; « **No tiers, no feature paywall.** » (l.57) | promesses d'avenir | « Free » ; retirer la seconde phrase |
| A5 | Bloc « **Multi-tenant by design**… Every database query filters by that claim » (l.94-97) | aucune garde d'exhaustivité | retirer le bloc entier |
| A6 | « **Pixel-perfect** generation per the SIX Swiss Payment Standards Implementation Guidelines. » (l.108) | idem I2 : aucune validation officielle | « Swiss QR-Bill 2.2 PDF generation. » (même formule que I2) |
| A7 | « CAMT.053… **required for automated reconciliation since 2018** » (l.112) | fait externe ; Kesh propose, ne réconcilie pas seul | « ISO 20022 bank statement import » |
| A8 | Section **« Built with BMAD »** entière (l.134-177), commentaire `<!-- BMAD -->` compris | sans objet (V3) | supprimer la section |
| A9 | « …with automatic output-VAT posting, input-VAT entry **and VAT-return reconciliation** » (l.120) | le manuel utilisateur dit : « rapprochez-les vous-même du solde du compte de TVA due […] Kesh ne l'outille pas » | « …with automatic output-VAT posting and input-VAT entry. » (le « and » se déplace) |
| A10 | « …the workflows and **compliance features** they actually need » (l.43) | promesse de conformité | retirer « and compliance features » |
| A11 | `website/README.md` l.17 : « …Swiss compliance, **BMAD methodology** » | V3 (publié par Pages) ; promesse de conformité | « Mission, architecture, Swiss standards » |
| A12 | `about.html` l.104 : titre `<h2>Swiss compliance</h2>` de la section QR Bill, CAMT, pain.001, TVA | promesse de conformité (même classe que H1 de la brochure) | « Swiss standards » |
| A13 | `about.html` l.116 : « Outgoing payment files **in the format expected by Swiss banks** » (pain.001) | l'issue #1843 (pain.001 : le fichier produit ne valide pas contre le schéma SIX) est **ouverte** (relevé en lecture seule, `gh issue list --search "pain.001 XSD" --state all`) | retirer « in the format expected by Swiss banks » |
| A14 | `about.html` l.101 : commentaire `<!-- Compliance -->` de la section de l'A12 | même classe que A12 | `<!-- Swiss standards -->` |

### `docs/manual/fr/marketing-brochure.tex`

Numéros de ligne à `main` fd5834709.

| # | Phrase (ligne) | Preuve | Action |
|---|---|---|---|
| H1 | « conformité » : couverture l.65 (« simplicité, conformité et liberté ») et l.74 (« \textbf{Conformité} Code des obligations CH ») ; titre de boîte l.134 | aucune preuve ; la conformité légale relève du comptable (CLAUDE.md) | l.65 : « en quête de simplicité et de liberté » ; réécrire la l.74 en `{\sffamily\large` (le groupe `{` qu'elle ouvre se ferme l.81) et supprimer le `\vspace{4pt}` de la l.75 ; la boîte l.130-140 part en entier (B3 à B6) |
| M6 | « combine la rigueur exigée par le droit comptable helvétique » (l.112) | aucune preuve | « Conçu spécifiquement pour le tissu PME suisse, ce logiciel offre une expérience utilisateur moderne et fluide. » |
| M7 | « (compatible $\geq$ 10.7) » (l.345) | `docs/ci.md` l.387-395 : compatibilité non testée | retirer la parenthèse |
| B1 | « fiduciaire gérant plusieurs dossiers clients » (l.97) | aucune bascule de société à l'écran | retirer le segment |
| B2 | « Conforme au Code des obligations suisse » (l.101) | aucune preuve | retirer la puce |
| B3-B6 | Boîte **« Conformité réglementaire suisse »** (l.130-140) : Art. 957a, 958f, OLICo ; « aucune entrée n'y est modifiable » (`audit_log.rs` porte des `DELETE`) ; « SHA-256 sur **tous** les exports » ; « 605 lignes documentées » | aucune preuve, ou faux | supprimer la boîte **en entier** (le journal d'audit n'y est pas gardé : une phrase à part serait une réécriture) |
| B7 | « Génération automatique de PDF de factures **conformes au standard suisse** QR Bill 2.2 (norme SIX 2020+). Compatible avec **toutes** les applications e-banking… PostFinance, Raiffeisen, UBS… » (l.151) | aucune preuve de conformité ni de compatibilité ; ces banques ne sont pas des partenaires d'intégration (décision du 2026-12-05) | « Génération automatique de PDF de factures QR Bill 2.2. » |
| B8 | « factures QR Bill compatibles avec **tous les** e-banking » (l.237) | idem | « factures QR Bill » |
| B9 | « Réconciliation **automatique** avec scoring » (l.167) ; « Règles d'affectation **automatique** » | Kesh **propose**, l'utilisateur valide | « Rapprochements proposés (montant restant dû, référence, contact, fenêtre de 30 jours), que vous validez ; saisie manuelle pour les cas complexes. » (le « et manuelle » et la parenthèse se recomposent) ; « Règles d'affectation » |
| B11 | Titre « Multilingue à **100 %** » (l.176) et « **entièrement** traduite » (l.179) | l'écran de la feuille de route avoue des écrans servis en français seulement ; preuve faible (`roadmap.html` l.283, au passé) : le retrait est sans risque | « Multilingue », sans « 100 % » ni « entièrement » |
| B12 | « …ou les **fiduciaires** multilingues » (l.179) | idem B1 | la phrase finit par « …plusieurs régions linguistiques suisses ou les entreprises romandes en partenariat avec des fournisseurs alémaniques. » |
| B13 | « rapports… disponibles dans **chacune des 4 langues** » (l.181) | CSV : « i18n exports déférée » | retirer la phrase |
| B14 | « chez vous **ou votre fiduciaire** » (l.193) | idem B1 | « chez vous » |
| B41 | Brochure l.195 : « Export ZIP en format ouvert (CSV **+ PDF** + manifeste SHA-256) » et la phrase en italique « *L'export CSV couvre aujourd'hui les ventes, la banque et le grand livre ; les achats, les avoirs et les comptes analytiques y seront ajoutés.* » | `crates/kesh-api/src/exports/` ne produit que des `.csv` (aucun PDF) et déjà `supplier_invoices.csv`, `credit_notes.csv`, `projects.csv` ; le manuel utilisateur (§19.1) dit « format ouvert (CSV), accompagné d'un manifeste » ; la phrase est fausse et promet | retirer « PDF + » ; retirer la phrase en italique |
| B15 | « Aucune donnée transmise à un cloud tiers **sans votre consentement explicite** » (l.193) | voir *Points tranchés* | retirer la phrase |
| B16-B17 | Boîte **« Fiduciaires : une instance par dossier »** (l.200-210) | modèle de données oui, interface non ; promesse « une piste » | supprimer la boîte **en entier** |
| B42 | « plan comptable **adapté à votre forme juridique** » (l.236 et l.260) | trois plans, choisis par le type d'organisation (PME, indépendant, association ; `load_chart`, garde G4) ; rien ne tient compte de la forme juridique | l.236 : « avec un plan comptable pour indépendants » ; l.260 : « Plan comptable suisse PME. » |
| B18 | « solution comptable **complète** » (l.233) | la brochure dit que salaires et comptes annuels légaux manquent | « solution comptable » |
| B19 | « Facturation client **en lot** » (l.261) | aucune route de lot pour les factures client | « Facturation client avec QR Bill et suivi des échéances » |
| B20 | « réconciliation **en un clic** » (l.262) | aucune preuve | « Import bancaire et rapprochements proposés » |
| B21 | « gère **parfaitement** les structures à but non-lucratif » (l.290) | aucune preuve | « gère les… » |
| B22 | « Suivi des **cotisations membres** et dons » (l.294) | aucun code | retirer la puce |
| B23 | « Comptes annuels lisibles pour l'assemblée générale » (l.295) | aucune preuve | retirer la puce |
| B24 | « Conservation 10 ans **conforme OLICo**… Art. 83b CC » (l.296) | aucune preuve | retirer la puce |
| B25-B28 | Boîte persona **« Fiduciaire »** (l.303-323) : « multi-tenant », « isolation stricte… secret professionnel », « journal d'audit centralisé pour la responsabilité fiduciaire », « pas de coût par dossier » | idem B1 ; aucune preuve | supprimer la boîte **en entier** |
| B29-B32 | Sous-section **« Pourquoi ces choix ? »** (l.358-366, le paragraphe « Docker Compose simplifie le déploiement… » compris : la l.602 exige un `.env`) : « 10 à 100 fois plus rapide », « 50 à 150 Ko gzippé », « race conditions silencieuses », « excellente performance » | aucune mesure | supprimer la sous-section **en entier**, en gardant une ligne : « MySQL n'est pas pris en charge. » ; l'introduction (l.331) devient « Une stack technique moderne » et la phrase de la l.335 perd « choisies pour leur performance, leur sécurité et leur pérennité » (L3 de la validation P2) |
| B36 | « ~**5 à 20 CHF**/mois », « ~**5 à 15 CHF**/mois » (l.542, 544) | chiffres invérifiables | retirer les montants |
| B37 | « prestation d'installation… par un fiduciaire / **ESN partenaire** » (l.545) | aucun partenaire | retirer la puce |
| B38 | « financé par contributions volontaires, **prestations partenaires**… » (l.554) | aucune preuve | retirer le paragraphe |
| B39 | « un **partenaire Kesh certifié** via notre **annuaire en ligne** » (l.628) ; « moins de **5 minutes** » (l.602) ; « Configuration en moins d'**une heure** si vous êtes familier avec Docker. » (l.626) | aucun programme, aucun annuaire ; durées invérifiables | retirer les trois ; l.626 : retirer toute la phrase « Configuration… Docker. » |
| B40 | « …la documentation technique, **la feuille de route détaillée**, les issues ouvertes… » (l.600) | la feuille de route de la brochure disparaît (cohérent avec V1 et la 77-32c) | retirer `la feuille de route détaillée, ` |
| L6 | Titre « Import bancaire **automatisé** » (l.162) | l'import se lance à la main | « Import bancaire » |
| FR | Section **« Feuille de route »** entière (du bandeau `%% Roadmap visible` **l.368** à la ligne qui précède le bandeau `%% Tarification et licence` **l.500**, soit **l.368-500**, la `keshnote` finale de l.498-500 comprise ; aucun bandeau orphelin ne reste) : liste de releases, « Réconciliation automatique avec scoring », « authentification multi-tenant » (l.383), TVA « à venir » (B33), « Dans une version ultérieure » (B34), « Vision (v0.4+) » (B35), « Notre feuille de route est publique sur GitHub » | promesses et liste de releases | **supprimer la section entière** (décision V1 : le retrait est le plus simple ; la 77-32c la remplace) |

Garder, preuve faite : `rust-toolchain.toml` 1.97.1 ; quatre catalogues ; envoi par e-mail ; frontend SPA ; fichier de paiement `pain.001.001.09` (`kesh-payment/src/lib.rs:3`) ; jetons de rafraîchissement qui tournent (`auth.rs:527`) ; image `gcorbaz/kesh` sur Docker Hub ; route `/setup` ; `docker-compose.dev.yml` (`kesh` et `mariadb`) ; variables d'environnement de la ligne 602 (`docker-compose.yml`) ; lien Discussions (l.652).

**Décompte** : voir le Dev Agent Record (recompté depuis les tableaux au développement, avec son périmètre).

## Critères d'acceptation

1. Chaque ligne de l'inventaire est retirée ou remplacée comme indiqué ; aucune phrase neuve n'ajoute de promesse. `git diff --stat` ne touche que `website/index.html`, `website/about.html`, `website/README.md`, `docs/manual/fr/marketing-brochure.tex`, `crates/kesh-api/tests/textes_coherents.rs`, la fiche et `sprint-status.yaml`.
2. **Greps négatifs : liste fermée** (variante simple, décision du Project Lead du 2026-12-05 après trois retours de la classe « grep négatif insatisfiable »). Sur `website/index.html`, `website/about.html` et `docs/manual/fr/marketing-brochure.tex` seulement (jamais `roadmap.html`, `issues.html` : 77-32b), `-niE`, lignes de commentaire `%` exclues. Le critère ne demande pas un « vide prouvé à l'aveugle » : chaque grep a été simulé sur les fichiers actuels (`origin/main` fd5834709) et **chaque ligne trouvée est rattachée ci-dessous à sa ligne d'inventaire**. Après le développement, **aucune de ces lignes n'est plus trouvée** ; toute ligne trouvée hors liste entre à l'inventaire, ou se déclare vraie et gardée avec sa raison.
   - G-a `conforme au code des obligations|conformit|complian|conformes au|per the SIX|957a|958f|OLICo|83b|droit comptable` : `index.html` 97 (I5), 114 (I2) ; `about.html` 7 (A1), 43 (A10), 101 (A14), 104 (A12), 108 (A6) ; brochure 65 et 74 (H1), 101 (B2), 112 (M6), 134, 137 (boîte B3-B6, H1), 151 (B7), 296 (B24), 318 (B25-B28).
   - G-b `100 ?\\?%|chacune des 4 langues|entièrement traduite` : brochure 176, 179 (B11), 181 (B13).
   - G-c `en lot|cotisation|un clic|one-click|format expected|no tiers|feature paywall|leur pérennité` : `index.html` 114 (I6) ; `about.html` 57 (A4), 116 (A13) ; brochure 261 (B19), 262 (B20), 294 (B22), 335 (l.335 de B29-B32).
   - G-d `multi-tenant|multi-soci|company-level isolation|plusieurs dossiers|fiduciaire gérant|dossiers clients|une instance par dossier` : `index.html` 76 (I1), 137, 138 (I3) ; `about.html` 95 (A5) ; brochure 97 (B1), 204 (B16-B17), 207 (B16), 314, 317 (B25-B28), 383 (FR).
   - G-e `toutes les applications|tous les e-banking|PostFinance|Raiffeisen|\bUBS\b|Twint|Migros|Credit Suisse` : brochure 151 (B7), 237 (B8).
   - G-f `partenaire Kesh certifi|annuaire|ESN` : brochure 545 (B37), 628 (B39).
   - G-g `BMAD|Built with BMAD` : `about.html` 7 (A1), 134, 137, 138 (A8).
   - G-h `pixel-perfect|single-binary|forever|comprehensive|since 2018|mandated|never leaves|VAT-return reconciliation|accounting professionals` : `index.html` 97 (I5), 114 (I2), 158 (I4) ; `about.html` 52 (A2), 56 (A3), 57 (A4), 108 (A6), 112 (A7), 120 (A9).
   - G-i `605 lignes|10--100|50--150|5--20 CHF|5--15 CHF|5 minutes|moins d'une heure|excellente performance|compatible \$\\geq\$ 10\.7` : brochure 139 (B3-B6), 345 (M7), 360, 362, 364 (B29-B32), 542, 544 (B36), 602, 626 (B39).
   - G-j `à venir|ultérieure|Vision \(v0\.4|Feuille de route|consentement explicite|automatisé` : brochure 162 (L6), 193 (B15), 317, 318 (B25-B28), 374, 376, 389, 401, 411, 476, 485, 499 (FR : section l.368-500), 600 (B40).
   - G-k `ou votre fiduciaire|parfaitement|comptable complète|automatique avec scoring|affectation automatique|fiduciaires multilingues` : brochure 167 (B9), 179 (B12), 193 (B14), 233 (B18), 290 (B21), 389 (FR).
   - G-l (M3 et M4 de la validation P3) `seront ajout|PDF \+|forme juridique` : brochure 195 (B41), 236 et 260 (B42) ; la l.271 (« mise en forme légale ») ne correspond pas au motif.
   - G-m `website/README.md`, `BMAD|compliance` : l.17 (A11).
3. Positifs (un grep négatif vide sur un fichier mal lu ne prouve rien), fichier par fichier : `index.html` : `Role-based access control`, `Swiss QR-Bill 2.2 PDF generation` ; `about.html` : `Swiss QR-Bill 2.2 PDF generation`, `Swiss standards` ; `website/README.md` : ``| `about.html` |`` ; brochure : `Pourquoi Kesh`, `Pour qui est Kesh`, `Tarification et licence`. La brochure compile en syntaxe, sans compilation : `\begin`/`\end` équilibrés par type d'environnement (`grep -c`), **et accolades `{`/`}` équilibrées** sur le fichier (lignes `%` exclues, `\{` et `\}` non comptés), parce que la l.74 ouvre un groupe que ferme la l.81.
4. **G18** : les six occurrences du motif `MULTI_SOCIETE` de la brochure (trois l.207, une l.317, deux l.318) disparaissent avec B16, B25 à B28 ; leurs **quatre fragments assumés** (`MULTI_SOCIETE_ASSUME`, brochure : « ne propose pas encore de créer… », « Un sélecteur permettant de basculer… », « Le modèle de données est multi-société », « (La bascule entre sociétés… ») sortent de la liste, faute de quoi la garde rougit (un fragment introuvable). `MULTI_SOCIETE_TOTAL` passe de 25 à 19, **à recompter depuis la source** (garde rouge puis verte), avec une ligne datée au commentaire du total ; la garde n'est pas affaiblie. G18 ne lit pas `website/`.
   - **4-bis. G25** : l'entrée `ExceptionG25 { fichier: "docs/manual/fr/marketing-brochure.tex", extrait: "documentation projet", … }` de `G25_EXCEPTIONS` (motif « documentation du projet Kesh (:498) ») est **retirée**, et le type du tableau passe de `[ExceptionG25; 14]` à `[ExceptionG25; 13]` ; le décompte se recompte depuis la source (garde rouge puis verte). La garde n'est pas affaiblie : l'exception ne visait que la phrase supprimée.
5. **Manuel** : le site et la brochure ne promettent plus ce que le manuel utilisateur dit absent (aucune bascule de société, pas de salaires, pas de comptes annuels normés, TVA non outillée) ; chaque règle du manuel qu'une phrase gardée pourrait contredire se vérifie par grep sur le PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), sans la corriger ici.
6. Pas de PDF commité (`git status` : aucun `.pdf` modifié) ; `\keshVersion` et les macros de version inchangés.
7. **Gate** : `cargo fmt --all -- --check`, puis le **gate complet Rust** (`scripts/gate-ci.sh`, ou `scripts/test-fast.sh`) avant le push, parce que `textes_coherents.rs` est du code exécutable et que CLAUDE.md impose le gate complet avant tout push. **Pas d'E2E** : décision de Guy pour les stories de documentation de l'Epic 77, appliquée ici (le site, la brochure et une garde de texte ne touchent aucun parcours de l'application). Aucune compilation de la brochure.

## Tâches

1. Vérifier que chaque phrase de l'inventaire a toujours son numéro de ligne à la tête de `main` ; figer le recompte de G18 (critère 4).
2. `index.html`, `about.html` et `website/README.md` : I1-I6, A1-A14 ; un commit.
3. Brochure : H1, M6, M7, B1-B42, L6, section « Feuille de route » ; recompte de G18 et retrait de ses quatre fragments ; **retrait de l'exception G25 de la brochure** et passage du tableau à `[ExceptionG25; 13]` ; un commit.
4. Greps négatifs et positifs des critères 2 et 3, versés au Dev Agent Record avec les nombres de lignes ; gate complet Rust.
5. **Manuel** : aucune règle neuve à écrire (retrait seulement) ; consigner au Dev Agent Record le résultat du critère 5.
6. Revue : boucle de `bmad-code-review` selon la Review Iteration Rule (modèle différent à chaque passe), prompt qui nomme le manuel et exige les axes exercés et non exercés ; lentille : « reste-t-il une promesse sans preuve dans les fichiers du périmètre ? ».
7. Après la fusion, l'orchestrateur pose la question V5 à Guy (PDF de la brochure et actif de la v0.24.1).

## Notes de version

Site et brochure : retrait des affirmations que Kesh ne tient pas (conformité légale, facturation en lot, cotisations, multi-société, partenaires certifiés, chiffres de performance, feuille de route de la brochure) et de la section sur la méthode de développement. Sans effet sur l'application.

## Change Log

- 2026-12-05 : fiche rédigée (Opus 5.5).
- 2026-12-05 : Validation P1 (Opus) 1/10/10, remédiée : H1 (conformité de la couverture, boîte supprimée), M1 à M10, L1 à L10 appliqués ; retrait par blocs entiers et suppression de la section « Feuille de route » de la brochure (choix de l'orchestrateur) ; points « à prouver » tranchés (étape 0 et ancien critère 4 supprimés) ; gate complet Rust sans E2E ; découpage 77-32a/b/c écrit et lignes de `sprint-status.yaml` ajoutées ; dérogation « part de `main` » déclarée. Greps négatifs simulés sur les fichiers actuels : nombre de lignes trouvées par grep, dans l'ordre du critère 2 : 11, 3, 4, 10, 2, 2, 4, 9, 9, 12, 6 ; `BMAD` dans `website/README.md` : 1 ; tous non nuls, aucun grep ne revient vide à vide.
- 2026-12-05 : Validation P2 (Sonnet) 0/1/4/6, remédiée ; M2 écarté par décision de Guy. H1 : exception G25 de la brochure retirée, tableau `[ExceptionG25; 13]` (périmètre, critère 4-bis, tâche 3). M1 : « Swiss standards » (A1, A11, A12), grep `complian`. M3 : l.151 et A6, greps `conformes au|per the SIX`. M4 : B40 (l.600), section bornée l.368-500. L1 : partenaires d'intégration nommés (PayPal, Stripe, Wise), concurrents jamais ; motif de B7/B8 corrigé. L2 : remplacements écrits en toutes lettres (A9, M6, B9, B20). L3 : l.331 et l.335. L4 : « No tiers, no feature paywall » retiré (A4). L5 : issue #1843 ouverte, donc A13. L6 : noté. M2 écarté : « les données restent sur votre serveur » est la formulation choisie par Guy (2026-12-05) ; `index.html`, brochure l.105 et `keshtip` l.117 gardées, A3 remplacée par « Your data stays on your server. ». Greps négatifs re-simulés sur les fichiers actuels, nombre de lignes dans l'ordre du critère 2 : 16, 3, 7, 10, 2, 2, 4, 9, 9, 12, 6 ; `BMAD|compliance` dans `website/README.md` : 1 ; tous non nuls.
- 2026-12-05 : Validation P3 (Opus) 0/0/4/6, remédiée ; M1 (3e retour de la classe grep) réglé par la variante simple : liste fermée fichier:ligne. Le critère 2 rattache chaque ligne trouvée à l'inventaire (A14 ajoutée : `<!-- Compliance -->`) ; M2 : l.74 réécrite en `{\sffamily\large`, `\vspace` l.75 retiré, contrôle des accolades au critère 3 ; M3 : B41 (l.195, « PDF + » et phrase en italique) ; M4 : B42 (l.236 et 260, « forme juridique ») ; L1 à L6 appliqués (bornes l.358-366, l.626, index l.97, l.179, section « Autres gardes » et G30 périmé, notes de version, tâche 6, positifs par fichier, `sprint-status.yaml`). Les greps sont simulés sur les fichiers actuels : la liste fermée du critère 2 fait foi, et la seule ligne hors inventaire était `about.html` l.101.

- 2026-12-05 — **Validation close sur décision du Project Lead** (« ok pour tes propositions ») : après le recyclage de la classe « grep négatif » (P1 M2, P2 M4, P3 M1), la variante simple (liste fermée fichier:ligne) est appliquée et la boucle se clôt sans passe P4 ; la revue de code relira le diff réel. Tendance : P1 Opus 1/10/10 → P2 Sonnet 1/4/6 → P3 Opus 0/4/6.


## Dev Agent Record

Développée le 2026-12-05 (Opus 5.5), branche `story/77-32a-retrait-promesses`, trois commits de code (site ; brochure ; gardes), tous poussés, aucun PDF commité (`git checkout -- '*.pdf'` après la compilation de contrôle).

### Ce qui a été fait

- Site : I1 à I6 sur `index.html` ; A1 à A14 sur `about.html` et `website/README.md` (section BMAD et bloc « Multi-tenant by design » supprimés, A3 remplacée mot pour mot par « Deployment via Docker Compose. Your data stays on your server. »). « Your data stays on your infrastructure » (`index.html`) gardée (décision de Guy).
- Brochure : H1, M6, M7, B1 à B42 (boîtes Conformité, Fiduciaires et persona Fiduciaire supprimées ; sous-section « Pourquoi ces choix ? » remplacée par « MySQL n'est pas pris en charge. » ; section « Feuille de route » supprimée, l.368-501 avec sa ligne vide), L6. `\keshVersion` et macros de version inchangés. Les puces de la rubrique des coûts (B36) ont perdu leurs montants ; B37, B38 et B39 retirés.
- Gardes : G18 retire les 4 fragments de la brochure, `MULTI_SOCIETE_TOTAL` 25 à 19 (recompté par la garde : « 19 occurrence(s) du motif, 25 attendues ») ; G25 retire l'exception de la brochure, `[ExceptionG25; 13]`.

### Greps négatifs (critère 2, liste fermée), après développement

`-niE`, lignes `%` exclues, sur `index.html`, `about.html` et la brochure. Nombre de lignes trouvées, G-a à G-l : 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0. Le G-h ne retrouvait que les deux lignes B36 (`5--20 CHF`, `5--15 CHF`) : les montants ont été retirés ensuite, `grep -c 'CHF/mois'` = 0 ; G-h rejoué : 0. G-m (`BMAD|compliance` sur `website/README.md`) : 0. Chaque ligne de la liste fermée a donc disparu (a, b, c, d, e, f, g, h, i, j, k, l, m), aucune ligne hors liste n'est apparue.

### Positifs (critère 3)

`Role-based access control` : 1 (`index.html`) ; `Swiss QR-Bill 2.2 PDF generation` : 1 (`index.html`), 1 (`about.html`) ; `Swiss standards` : 1 (`about.html`, comptage en deux emplacements : commentaire et titre, `grep -c` compte les lignes) ; ``| `about.html` |`` : 1 (`website/README.md`) ; brochure : `Pourquoi Kesh` 2 lignes (section et commentaire), `Pour qui est Kesh` 1, `Tarification et licence` 2 (commentaire et section). Brochure, environnements `\begin`/`\end` : égaux par type (center 2/2, document 1/1, itemize 5/5, keshtip 1/1, minipage 6/6, multicols 1/1, tabularx 4/4, tcolorbox 15/15, titlepage 1/1) ; accolades hors lignes `%` et hors `\{` `\}` : 253 `{` et 253 `}`.

### Gardes rouges puis vertes

Texte modifié d'abord (gate ciblé `binary(textes_coherents)`, journal `rouge.log` sous `kesh-gate-logs/e77/77-32a/`) : 44 tests, 2 rouges : `une_installation_une_societe` (« 19 occurrence(s) du motif, 25 attendues ») et `le_vocabulaire_analytique_est_compte_analytique` (G25 : « exception périmée : docs/manual/fr/marketing-brochure.tex « documentation projet »… n'excuse plus aucune occurrence »). Puis garde ajustée : `vert.log`, 44 passés, 0 échec. `cargo fmt --all -- --check` : propre ; `cargo clippy -p kesh-api --all-targets -- -D warnings` : propre (clippy limité à `kesh-api`, seul crate touché ; le clippy complet fait partie du gate idefix).

### Compilation de la brochure

`make brochure` (`docs/manual`) : « fr/marketing-brochure.pdf généré (2 passes, stable) », 8 pages, aucune erreur LaTeX au journal (`^!`, `Undefined control`, `Emergency` : 0). PDF non commité.

### Manuel (critère 5)

Retrait seulement ; vérifié sur le PDF aplati du manuel utilisateur : le format de l'export y est « un format ouvert (CSV), accompagné d'un manifeste portant l'empreinte SHA-256 » ; la brochure dit désormais « (CSV + manifeste SHA-256) », sans contradiction. Aucune bascule de société, salaires, comptes annuels normés ni rapprochement TVA ne sont promis par une phrase gardée.

### Gate complet

`gate-distant.sh story/77-32a-retrait-promesses gate-ci` sur idefix, run `20261205-124813-story_77-32a-retrait-promesses-gate-ci`, tête poussée `e4bb658f7` : voir le rapport de l'orchestrateur ; résultat reporté ci-dessous quand le run est fini.

### Écarts

- Section de la brochure : la fiche dit « bandeau l.368 » ; le texte du bandeau est à la l.369 (bandeau de trois lignes à partir de la l.368) : retrait de l.368 à l.501, sans bandeau orphelin.
- Revue de code (tâche 6) et question V5 (tâche 7) : non faites ici, à l'orchestrateur.

## Change Log (développement)

- 2026-12-05 : développement (Opus 5.5), statut `review`.

- 2026-12-05 — **Revue de code P1 (Opus) 0/0/1/5**, corrigée par l'orchestrateur en un lot : M1 « the four official languages » retiré (A15, le romanche n'est pas servi) ; L1 « MariaDB 10.11+ » → « MariaDB 10.11 » (site et brochure ; seule version testée en CI) ; L2 « the current Swiss Payment Standards version » retiré (#1843 ouverte) ; L3 « ou » rétabli (brochure l.95) ; L4 gardé tel quel (encadré Association) ; L5 à faire à la clôture (verdict du gate idefix). Passe ciblée à suivre.
- 2026-12-05 — **Passe ciblée (Haiku) 0/0/0/1** : « MariaDB 10.11 » (site, brochure) gardé court — seule version livrée et testée ; le README et le manuel d'administration donnent le plancher 10.7, sans contradiction. Grep de propagation des deux retraits (site, manuels, README) : vide. **Revue close.**

### Clôture (2026-12-05)

Gate complet sur idefix, run `20261205-124813-story_77-32a-retrait-promesses-gate-ci`, tête `e4bb658f7` : gate-ci **7430 passés, 0 échec**. Les commits suivants (`0c383c53a` : texte du site et de la brochure ; fiche) ne touchent aucun code ; `binary(textes_coherents)` vert (44/44) sur `0c383c53a` (passe ciblée). Pas d'E2E (décision de Guy pour la documentation). Revue close : P1 Opus 0/0/1/5 corrigés, passe ciblée Haiku 0/0/0/1. Brochure compilée sans erreur (8 pages).
