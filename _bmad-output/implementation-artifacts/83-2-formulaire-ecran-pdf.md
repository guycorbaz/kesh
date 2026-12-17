# Story 83-2 — Le formulaire : écran, PDF et CSV ; l'ancien rapport remplacé

Status: split

<!-- Fiche mère écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 7e80b426e :
Epic 81 fusionné, 83-1 en validation, non développée). Contexte relu au code de cette tête ; les numéros de ligne
cités sont ceux de ce commit. Découpée dès la fiche (règle de splitting préventif) : 83-2a, 83-2b, 83-2c ; 83-2c réunie depuis à 83-6 (C-0-8). -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui tient ses livres dans Kesh**,
je veux **voir à l'écran le formulaire de décompte d'une période, chiffre par chiffre, avec les lignes du grand livre
qui font chaque chiffre, et l'imprimer (PDF) ou l'exporter (CSV)**,
afin de **remplir et contrôler mon décompte AFC depuis mes livres, et de ne plus jamais lire l'ancien rapport par
taux, faux depuis qu'il ne se reproduit pas depuis le grand livre (#390, #391)**.

- Epic **83**, story **3.2** de la conception (§ 3.1 « Sorties », § 9.2 ligne TVA-3, § 12 ligne 3.2). Fichier
  d'epic : `_bmad-output/planning-artifacts/epic-83-decompte-tva.md`.
- **Aucune migration. Aucune issue fermée** par cette story (les issues du calcul sont fermées par 83-1) ; les
  commits portent `refs #390 #391` quand ils touchent ce que ces issues décrivent.
- ⚠️ **Rupture du contrat de l'API** (83-6, partie A — ex-83-2c) : `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export`
  **supprimés**, remplacés sous `/api/v1/` par les routes du décompte (décision du mainteneur du 2026-12-06 : ni
  `/api/v2`, ni dépréciation, ni en-têtes `Deprecation`/`Sunset` — la conception § 9.2 les proposait, la décision
  l'emporte) ; ⚠️ **en tête** des notes de version.

## Ce que la conception demande (recopié, fait foi pour le développement)

1. § 3.1 *Sorties* : « un écran, un PDF au format du formulaire, un CSV des lignes comptées chiffre par chiffre, et
   le XML (§ 5). L'ancien rapport par taux (`GET /api/v1/reports/vat`) est retiré (§ 9). » — le XML est 83-5b.
2. § 3.1 *Rapports intermédiaires* : « Une période en cours affiche "provisoire". »
3. § 12, ligne 3.2 : « écran du formulaire, détail par chiffre (lignes comptées), PDF, CSV ; ancien rapport retiré ».
4. § 9.2 : « Le serveur MCP est à vérifier s'il expose ce rapport » — **vérifié au code : il ne l'expose pas**
   (`crates/kesh-api/src/mcp/outils/rapports.rs` n'appelle que `balance_par_groupes` `:622`, `bilan_par_groupes`
   `:730`, `compte_de_resultat_par_groupes` `:807` ; aucun `rapports::tva` sous `src/mcp/`). Rien à retirer au MCP.

## Découpage (règle de splitting préventif) — C-2-1

La story entière touche `kesh-report`, `kesh-api`, `kesh-i18n` (catalogues), le paquet npm `frontend`, `docs/`
(manuel, `api-external.md`, `testing.md`) et `scripts/` : **plus de cinq modules**. Elle est découpée en trois
filles, **développées dans cet ordre**, chacune dans son fichier — la troisième, le retrait, **réunie depuis à 83-6**
(`83-6-retrait-manuel-solde.md`, partie A ; C-0-8), qui passe en fin d'epic :

| Fille | Fichier | Contenu | Modules | Dépend de |
|---|---|---|---|---|
| **83-2a** — Exports PDF et CSV du formulaire | `83-2a-formulaire-exports-serveur.md` | `render_vat_form_pdf`, `render_vat_form_csv` (`kesh-report`) ; route `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf\|csv`, trace `report.exported` ; libellés du PDF dans la langue de la société ; garde G33 (côté serveur) ; `api-external.md` | `kesh-report`, `kesh-api`, `kesh-i18n`, `docs/` | 83-1 |
| **83-2b** — Écran du décompte | `83-2b-formulaire-ecran.md` | page `/vat` (*Mensuel* → *Décompte TVA*), choix de l'année et de la période, formulaire et libellés (quatre langues), « provisoire », avertissements, détail par chiffre avec liens vers les écritures, boutons PDF et CSV ; G33 (côté écran) ; manuel ; E2E neuf ; captures | `frontend`, `kesh-i18n`, `docs/manual` | 83-1, 83-2a |
| **83-2c** — Retrait de l'ancien rapport (réunie à **83-6**, partie A, C-0-8) | `83-6-retrait-manuel-solde.md` (l'ancien fichier `83-2c-retrait-ancien-rapport.md` est retiré) | suppression des deux routes, du service, de `vat_report.rs` et de ses rendus et tests, de l'onglet *TVA* des Rapports et de `VatReportView.svelte`, des clés i18n, des specs et passages qui les citent ; recette de montée ; ⚠️ notes de version | `kesh-report`, `kesh-api`, `kesh-i18n`, `frontend`, `docs/`, `scripts/` — **dérogation** (fille de retrait seul, inventaire clos, revue fichier par fichier) | 83-2b (83-6 : toutes les stories de l'epic) |

**Pourquoi trois et non deux** (le prompt de l'epic suggérait « 2a serveur avec le retrait, 2b écran ») : retirer les
routes avant que l'écran neuf existe laisserait, dans la branche d'epic, l'onglet *TVA* des Rapports appeler une
route disparue — les specs E2E `reports.spec.ts` (*reports page generates VAT décompte*) et
`reports-navigation.spec.ts` (*55-2 AC-6, AC-7 — TVA*) rougiraient au gate de 83-2a, et le produit serait cassé
entre deux stories. Avec le retrait en dernier, **chaque fille laisse la branche entière et verte** ; le retrait (83-6, partie A) ne fait
que supprimer, sur une liste close, ce que 83-2a et 83-2b ont remplacé.

## Inventaire des usages de l'ancien rapport (relevé au code, tête 7e80b426e) — liste close du retrait (83-6, partie A)

Commande : `grep -rlniE "vat_report|VatReport|vatReport|reports/vat|reports-vat|reports-filename-vat|rapports::tva|EXIGENCES_TVA|Svc::Tva"`
hors `target/`, `node_modules/`, `_bmad-output/`, puis lecture de chaque site. Chaque ligne y est **soit supprimée,
soit réécrite** par le retrait (détail et sort de chaque site dans la fiche 83-6, AC-2, qui ajoute `docs/api-external.md:352`) :

| Zone | Sites |
|---|---|
| `kesh-report` | `src/vat_report.rs` (524 lignes, 6 tests unitaires) ; `src/lib.rs:45` (`pub mod vat_report`), `:74`, `:97-99` (re-exports) ; `src/pdf.rs:43` (`use`), `:1945-2111` (`VatPdfLabels`, `render_vat_report_pdf`, `draw_vat_row`, `format_rate`, constantes `VAT_*`), tests `:3112-3170` ; `src/csv.rs:33` (`use`), `:813-910` (`render_vat_report_csv`), tests `:2086-2160` ; commentaires qui citent le patron (`pdf.rs:2121`, `csv.rs:919`) ; `tests/vat_report_reconciliation.rs` (12 tests), `tests/vat_report_recoverable.rs` (7), `tests/vat_report_write_off.rs` (7) ; `tests/rapports_chf_seulement.rs:224-227` (assertion TVA) |
| `kesh-api` | `src/lib.rs:1625-1628` (montage) ; `src/routes/reports.rs:31`, `:36`, `:42-43` (imports), `:1013-1080` (`get_vat_report`, `export_vat_report`) ; `src/services/rapports.rs:37`, `:41` (imports), `:169-170` (`EXIGENCES_TVA`), `:928-941` (`tva`) ; `tests/vat_report_e2e.rs` (10 tests) ; `tests/services_motif.rs:317`, `:467-486` (lignes 9 et 10 de `TABLE_DES_TRACES`), `:731`, `:845` (`SERVICES`, 9 → 8), `:1132`, `:1664-1673` ; `tests/reports_e2e.rs:2682-2696` (boucle `for route in ["vat"]`) |
| `kesh-i18n` | `reports-vat`, `reports-vat-column-rate`, `-column-base-ht`, `-column-vat-due`, `-total-base-ht`, `-recoverable`, `-balance`, `-write-off-title`, `-total-write-off`, `-due-net`, `-reconciliation-warning` (11 clés, `fr-CH/messages.ftl:2381-2391` et les trois autres locales) ; `reports-filename-vat` (`:2470`) |
| `frontend` | `lib/features/reports/VatReportView.svelte` (161 lignes) et `VatReportView.test.ts` ; `reports.api.ts:28`, `:128-135` (`getVatReport`), `:220`, `:253-263` (`isReportEmpty`), `:430` (`TYPE_SLUGS_FALLBACK.vat`) ; `reports.types.ts:270-296` (`VatReportRow`, `VatWriteOffRow`, `VatReportDto`), `:302` (`ReportType`) ; `reports-url.ts:26`, `:37`, `:39` (`REPORT_TABS`, `ClassicTab`, `CLASSIC`) ; `routes/(app)/reports/+page.svelte:22`, `:45`, `:90`, `:195-217` (réglages de facturation lus pour le seul onglet TVA), `:227`, `:844-848`, `:878-879`, `:948-949`, `:1142`, `:1815-1816` ; tests `reports-url.test.ts:118-119` (« les neuf onglets »), `reports.api.groupes.test.ts:128`, `routes/(app)/reports/reports-page.test.ts:51`, `reports-page-55-2.test.ts:12`, `:18`, `:42`, `:74-87`, `:158` ; `lib/shared/i18n-keys.test.ts:456` (commentaire historique, laissé), `:1587`, `:1778` (listes `reports-filename-`) ; commentaire `lib/features/reconciliation/CancelReconciliationDialog.svelte:255` ; E2E `tests/e2e/reports.spec.ts:50` (*reports page loads with 9 tabs*, à 8), `:194-248` (aide `createValidatedInvoiceWithVatViaApi` et test *reports page generates VAT décompte… (Story 18-1f AC2)*), `tests/e2e/reports-navigation.spec.ts:431-447` (*55-2 AC-6, AC-7 — TVA*) |
| `docs/`, `scripts/` | `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:455` (« le rapport TVA » parmi ce qui reste en CHF), `:521-563` (§ `sec:decompte-tva`, réécrit par 83-2b), `:773` (titre PDF « Décompte TVA ») ; `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex:197` (historique d'une release passée : laissé) ; `docs/api-external.md:415` (« L'export des journaux et de la TVA ignore ces paramètres ») et la phrase que 83-1 pose (« l'ancien rapport `GET /reports/vat` reste servi… », AC-16 de 83-1) ; `docs/testing.md:706` (empreinte de la recette) ; `scripts/recette-montee.sh:472-476`, `:780-792` ; `scripts/tests/recette-montee.test.sh:245-250` ; `README.md:59` (« rapport par période ») |
| **Hors périmètre** (relevé, non touché) | MCP : aucun usage. Brochure (`marketing-brochure.tex:409-411`, `:489`) et annexes du manuel (`annexes.tex:118`, `:133`) : 83-6, partie B, qui les réécrit avec le XML de 83-5b. `CHANGELOG.md` : jamais écrit en cours d'epic. Les rétrospectives et fiches passées sous `_bmad-output/` : historiques. |

## Décisions transversales (valent pour les trois filles)

- **Un seul calcul** : écran, PDF et CSV lisent le `FormulaireTva` rendu par 83-1 (service `formulaire_tva`) ;
  aucun ne recalcule un chiffre, ni ne refiltre une ligne (83-1 AC-14).
- **Libellés des chiffres, une seule source de clés** (C-2-13) : les chiffres d'un code (205, 220, 221, 225, 230,
  235, 280, 400, 405, 410, 415, 420, 900, 910) gardent leur clé `vat-codes-box-<n>` (81-1b, déjà dans les quatre
  catalogues, `fr-CH/messages.ftl:5105-5118`) ; les totaux propres au formulaire prennent des clés neuves
  `vat-form-box-<n>` (200, 289, 299, 399, 479, 500, 510) ; une ligne 3xx ou 38x se libelle par la catégorie
  (`vat-category-<c>`, `lib/shared/utils/vat-category-label.ts`) et le taux. Le PDF (serveur, `kesh-i18n`) et
  l'écran (Fluent côté client) lisent **les mêmes clés** du même catalogue. Garde **G33** (`textes_coherents.rs`) :
  chaque chiffre de la liste fixe des `figures` de `kesh-core` a sa clé dans les quatre catalogues, et la table de
  l'écran en est le miroir dans les deux sens (posée par 83-2a pour le catalogue, étendue par 83-2b à la table de
  l'écran).
- **Dossier de l'écran** : `frontend/src/lib/features/vat-form/` (clés `vat-form-*`, règle de
  `scripts/lint-i18n-ownership.js` : un dossier à tiret n'admet que les clés qui commencent par son nom). 83-3b y
  écrit ses propres fichiers (section *Concordance*), avec **un seul point de contact** dans la vue de 83-2b (un
  import et une balise, fiche 83-3, C-3-1) : 83-2b laisse à cet endroit un commentaire repère.
- **Trace** : l'export écrit `report.exported` par la variante de `DetailsTrace` que pose 83-1 (AC-15 de 83-1 ;
  `details_json` `{ "report_type": "vat-form", "format", "year", "period", "period_start", "period_end" }`).

## Dépendances

*« 83-1 » désigne ci-dessous la story du calcul et ses filles éventuelles (un fichier `83-1a-formulaire-effectif-calcul-pur.md`
est apparu pendant la rédaction de cette fiche : la validation relit à quelle fille appartient chaque attente).*

| Story | Ce que 83-2 en attend **exactement** (à recontrôler à la validation : 83-1 peut encore bouger) | État |
|---|---|---|
| 83-1 | **Type** `kesh_core::accounting::vat_form::FormulaireTva`, public, `Serialize` en `camelCase`, montants `Decimal` sérialisés en chaînes, portant : `period { year, number, periodicity, calendarFrom, calendarTill, from, till, provisional }` ; `method`, `consideration`, `roundPayableTo5ct` ; `figures` — **liste ordonnée fixe** de 200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 400, 405, 410, 415, 420, 500, 510, 900, 910, zéros compris, **attendue sous la forme `[{ box, amount }]`** ; `suppliesPerRate` et `acquisitions` `[{ box, category, rate, base, tax }]` ; `totals { taxDue, inputTax, payable, payableRounded, acquisitionBase, acquisitionTax }` (399 = `taxDue`, 479 = `inputTax`) ; `lines` `[{ lineId, entryId, entryNumber, entryDate, journal, description, accountId, accountNumber, accountName, vatCodeId, vatCode, vatRole, vatGroup, debit, credit, declaredBase, contributions: [{ box, rate, part, amount }] }]` dans l'ordre (date, numéro, `entry_id`, `line_order`) ; `warnings` `[{ code, lineId, category?, date?, blocking }]`. | en validation |
| 83-1 | **Listes closes** dans `kesh-core` : la liste ordonnée des chiffres de `figures` (constante publique, attendue `CHIFFRES_DU_FORMULAIRE` ou équivalent) ; les codes d'avertissement (`VAT_FORM_FOREIGN_LINE_IGNORED`, `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`, `VAT_TAX_ON_UNTAXED_CODE`, `VAT_FORM_LINE_OUTSIDE_REGISTRATION`) en liste fermée publique (attendue `::ALL`) ; `MotifFormulaireIndisponible::ALL` (AC-3 de 83-1). Sans ces listes, G33 ne peut pas se poser : 83-2a les ajoute alors dans `vat_form.rs` sans changer de comportement. | en validation |
| 83-1 | **Services** : `formulaire_tva(acces, lecture, year, period) -> Result<FormulaireTva, AppError>` (non tracé) et le service **tracé** de la route, **générique sur l'usage** `U: Usage` (`Affichage` et `Export(format)`, patron `rapports::tva`, `services/rapports.rs:929`), dont la variante de `DetailsTrace` a son bras export (`report.exported`, clé `format`). Si 83-1 ne livre que l'affichage, 83-2a rend le service générique (même fichier, aucun autre changement). | en validation |
| 83-1 | **Routes et refus** : `GET /api/v1/vat-periods/{year}` (liste des périodes : `periods[].number, calendarFrom, calendarTill, from, till, provisional, available, unavailableReason`) et `…/{period}/form`, module `routes/vat_periods.rs` ; `409 VAT_FORM_UNAVAILABLE` (`details.reason`), `404 VAT_PERIOD_NOT_FOUND`, `400 VALIDATION_ERROR` qui nomme `year` ; ordre des contrôles de l'AC-3 de 83-1. L'export de 83-2a les reprend tels quels, précédés du contrôle de `format`. | en validation |
| 83-1 | `docs/api-external.md` : la section des deux routes et la phrase « l'ancien rapport `GET /reports/vat` reste servi jusqu'à la story qui le remplace » (AC-16 de 83-1), **transformée en note de rupture par 83-6** (AC-6). | en validation |
| 81-1b | `vat-codes-box-<n>` (quatre catalogues) et `formBoxLabel` (`lib/features/vat-codes/vat-codes-labels.ts:59`) | done |
| 81-3 | `GET /vat-settings` (`years[]`) : les années réglées du sélecteur ; écran *Paramètres* → *TVA* (`/settings/vat`), cible du lien d'un refus | done |
| 56-5 | `EntryLink.svelte` (`lib/shared/navigation/EntryLink.svelte`, `entryHref(entryId, lineId)`) : le lien vers l'écriture, ligne surlignée | done |
| 83-3 (b) — `83-3b-concordance-corrections-ecran.md` (regroupe l'ex-83-4b) | écrit sa section *Concordance* dans `lib/features/vat-form/` et l'insère dans la vue de 83-2b (un point de contact) ; ajoute en outre les motifs des 410/415/420 et la part non déductible au détail de l'écran de 83-2b et au PDF de 83-2a (`render_vat_form_pdf`, `VatFormPdfLabels`) — d'où l'exigence que ces deux points restent extensibles sans réécriture (sections du PDF en fonctions séparées, détail d'un chiffre en composant) ; son test #392 réécrit vit dans `crates/kesh-api/tests/vat_concordance_e2e.rs` — il **n'attend pas** `vat_report_reconciliation.rs`, que 83-6 (partie A) supprime (C-3-1, C-2-11) | backlog |
| 83-5b | ajoutera le bouton XML à l'écran de 83-2b (même rangée que PDF et CSV) | backlog |
| 83-6 | partie A : le retrait (ex-83-2c) ; partie B : achève le chapitre *Décompte de TVA* des manuels, la brochure et les annexes ; partie C : dette des stories de l'epic ; assemble les notes de version (AC-17) | drafted |

## Notes de version (à assembler à la release)

- ⚠️ **En tête — changement de contrat de l'API** : `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export`
  **n'existent plus** (`404`). Le décompte se lit par `GET /api/v1/vat-periods/{year}` (périodes de l'année),
  `GET /api/v1/vat-periods/{year}/{period}/form` (le formulaire, chiffre par chiffre, et les lignes comptées) et
  s'exporte par `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv`. Il n'y a ni période de
  transition ni `/api/v2`. L'ancien rapport calculait la TVA due depuis les factures validées : il ne se
  reproduisait pas depuis le grand livre (#390) et perdait les avoirs d'une période déjà passée (#391).
- **Ajouté** — L'écran *Mensuel* → *Décompte TVA* : le formulaire de l'AFC (méthode effective) d'une période, ses
  chiffres et leurs libellés, la mention « provisoire » d'une période en cours, les avertissements, et, pour chaque
  chiffre, les lignes du grand livre qui le font, chacune avec un lien vers son écriture ; PDF au format du
  formulaire, dans la langue de la société, et CSV des lignes comptées chiffre par chiffre.
- **Retiré** — L'onglet *Rapports* → *TVA* ; une ancienne adresse `/reports?tab=vat` mène au décompte.

*(Assemblées avec celles des autres stories par 83-6, AC-17.)*

## Choix autonomes et questions produit

Les choix et questions des trois filles sont numérotés `C-2-<k>` et `Q-2-<k>` dans **une seule suite**, écrits dans
la fille qu'ils concernent ; la liste complète (pour le registre `epic-83-choix-autonomes.md`, à reporter par
l'orchestrateur par union) :

- **C-2-1** — Découpage en trois filles, retrait en dernier (ci-dessus). Alternative : deux filles (serveur avec
  retrait, puis écran) — branche cassée entre les deux. Réversible tant que rien n'est développé.
- **C-2-2** à **C-2-7**, **C-2-17** : 83-2a. **C-2-8** à **C-2-10**, **C-2-13**, **C-2-15**, **C-2-16** : 83-2b.
  **C-2-11**, **C-2-12**, **C-2-14** : ex-83-2c, reprises par 83-6.
- **Q-2-1** à **Q-2-5** : voir les filles (langue du PDF, annexe des lignes au PDF, contre-passation de la même
  période, ancienne adresse, sonde TVA de la recette de montée).

## Change Log

- 2026-12-06 — Fiche mère créée (`split`) : trois filles 83-2a, 83-2b, 83-2c (`drafted`), inventaire clos de
  l'ancien rapport, décisions transversales, dépendances à 83-1 écrites pour la validation.
- 2026-12-06 — **Regroupement** (C-0-8) : la fille 83-2c (retrait de l'ancien rapport) est réunie à 83-6, devenue
  « Ancien rapport retiré, manuel et solde » (`83-6-retrait-manuel-solde.md`, partie A, AC-1 à AC-9 sous leurs
  numéros) ; `83-2c-retrait-ancien-rapport.md` retiré ; motif : la borne de dix stories de l'epic et les fichiers
  communs (manuel, `api-external.md`, catalogues, specs E2E). Renvois à 83-2c de cette fiche, de 83-2a, 83-2b et
  83-3b corrigés ; l'entrée ci-dessus, datée, reste telle quelle. Le retrait passe désormais après 83-3b, 83-4a et
  83-5b, non plus juste après 83-2b.
