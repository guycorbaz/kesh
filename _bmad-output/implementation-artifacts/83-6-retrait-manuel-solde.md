# Story 83-6 — L'ancien rapport retiré, le manuel achevé, le solde de l'epic

Status: done

<!-- Écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 40f1fe303 ; le code est
celui de 7e80b426e : aucun commit hors `_bmad-output/` depuis). Regroupe l'ex-83-2c (retrait de l'ancien rapport,
fille de 83-2) et l'ancienne 83-6 « Manuel et solde » (choix C-0-8). Lignes citées : ce commit ; elles auront bougé
après 83-1a à 83-5b — le développement les relit (étape 0) depuis les inventaires, non depuis les numéros. -->

## Story

En tant que **mainteneur de Kesh, utilisateur de son API et assujetti qui lit le manuel**,
je veux **que l'ancien rapport de TVA par taux — calculé depuis les factures validées — disparaisse entièrement
(routes, calcul, rendus, écran, textes et tests), que le manuel et la documentation de l'API décrivent exactement le
décompte livré par l'epic, et que la dette laissée par les stories de l'epic soit soldée dans la limite fixée**,
afin qu'**il n'existe plus qu'un décompte, celui qui se reproduit depuis le grand livre**, qu'aucun client ne lise un
chiffre faux (#390, #391) en le croyant encore servi, et que l'epic sorte sans écart entre ce que Kesh fait et ce
qu'il dit faire.

- Epic **83**, dernière story : développée **après 83-2b, 83-3b, 83-4a et 83-5b** (toutes les autres stories de
  l'epic). Trois parties, développées dans l'ordre : **A** le retrait (l'ex-83-2c), **B** le manuel et
  `docs/api-external.md` (ils décrivent le produit sans l'ancien rapport), **C** le solde.
- ⚠️ **Rupture du contrat de l'API** : `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export` supprimés, sans
  dépréciation ni `/api/v2` (décision du mainteneur du 2026-12-06) ; ⚠️ **en tête** des notes de version (AC-17).
- **Aucune migration** ; aucune donnée touchée (l'ancien calcul lisait `invoice_lines`,
  `invoice_settlements.write_off_vat` et des soldes de compte : ces données restent).
- **Aucune issue fermée par la partie A ni par la partie B** ; la partie C cite en `refs` les issues de dette
  qu'elle solde (la PR porte les `closes`, posés par le mainteneur).

## Origine — regroupement (C-0-8)

La borne de l'epic est de **dix stories** (règle du mainteneur) ; les découpages préventifs (83-1a/1b, 83-2a/2b/2c,
83-3a/3b, 83-4a) la portaient à onze avec 83-5a, 83-5b et 83-6. L'ex-83-2c et l'ancienne 83-6 se font toutes deux
en fin d'epic et touchent les mêmes fichiers (manuel, `api-external.md`, catalogues, specs E2E) : elles sont réunies
ici. Les choix et questions de l'ex-83-2c gardent leurs numéros (`C-2-10`, `C-2-11`, `C-2-12`, `C-2-14`, `Q-2-4`,
`Q-2-5`) ; ceux de cette fiche sont `C-6-<k>` et `Q-6-<k>`.

| AC | Origine |
|---|---|
| AC-1 à AC-6, AC-8, AC-9 | ex-83-2c, AC-1 à AC-6, AC-8, AC-9 (mêmes numéros) ; AC-2 complété (site `api-external.md:352`, brochure et annexes rentrées dans le périmètre) |
| AC-7 | ex-83-2c AC-7 (notes de version), renvoyé à l'AC-17 |
| AC-10 à AC-14 | ancienne 83-6 (« chapitre achevé, `api-external.md` ») ; C-2-16 (83-2b réécrit la section, 83-6 l'achève) |
| AC-15, AC-16 | ancienne 83-6 (« dette des stories de l'epic, plafond 3 issues ») ; fichier d'epic, § *Story de solde* et § *Issues peu coûteuses* |
| AC-17 | fiche mère 83-2 (⚠️ de tête), fichier d'epic § *Notes de version*, notes des fiches 83-1a à 83-5b |

## Dérogation à la règle de splitting préventif

Modules touchés : `kesh-report`, `kesh-api`, `kesh-i18n`, `frontend`, `docs/`, `scripts/` — **six** (la partie B ne
touche que `docs/` et `README.md` ; la partie C, au plus trois correctifs, dans ces mêmes modules — AC-15). Dérogation
assumée (`CLAUDE.md`, § *Règle de splitting préventif* : « la sous-story rollout est revue au file-by-file ») :

- **Partie A** : elle **ne fait que retirer**, sur une **liste close** de sites relevés au code (AC-2), et ne crée
  aucun comportement ; la découper laisserait la branche d'epic avec un écran qui appelle une route disparue, ou des
  routes servies sans écran ni tests. **Risque accepté** : une suppression oubliée, couvert par l'AC-9 (inventaire
  des non-résolus).
- **Partie B** : documentation seule, jugée phrase par phrase contre le code (AC-10 : table au Dev Agent Record).
- **Partie C** : bornée à trois correctifs, chacun avec son test rouge avant, dans un commit à lui (AC-15) ; un
  correctif qui sortirait des six modules ou exigerait une migration ou un changement de contrat n'entre pas (il
  reste en issue).

Revue de code : **fichier par fichier** contre l'AC-2 pour la partie A ; contre la table de l'AC-10 pour la partie
B ; correctif par correctif pour la partie C. Le prompt de revue **nomme le manuel** et exige le contrôle du PDF
aplati (`CLAUDE.md`, § *Le prompt d'une passe doit NOMMER le manuel*).

## Critères d'acceptation

### Partie A — Le retrait de l'ancien rapport (ex-83-2c)

**AC-1 — Les routes n'existent plus** (ex-83-2c AC-1). `GET /api/v1/reports/vat` et
`GET /api/v1/reports/vat/export?format=pdf` ne sont plus montées (`lib.rs:1625-1628` retiré) : sans dossier statique,
elles répondent **`404`** — pas `405`, pas `410`. ⚠️ **Mais le routeur a un repli sur l'application** (`lib.rs:1763`,
`fallback_service(fallback)` ; `service_statique`, `lib.rs:302-304`, `ServeDir` repliant sur `index.html`) : sur une
installation qui sert le frontend (`KESH_STATIC_DIR`, l'image publiée), une route absente rend **`200` et la page de
l'application** (`text/html`), non un `404` — c'est ce que verrait un client de l'ancienne route (C-6-7). Test e2e
neuf (dans `crates/kesh-api/tests/vat_form_export_e2e.rs` de 83-2a, ou un fichier dédié court), **en deux montages** :
(a) routeur sur un dossier statique inexistant (le montage des autres tests, `"nonexistent-static-dir"`) : les deux
routes, session et clé d'API, rendent `404` ; (b) routeur sur un dossier statique **réel** (l'aide `static_dir()` de
`tests/common/mcp.rs:195`, un `index.html` dedans) : les deux routes rendent **`200` `text/html` et le corps exact de
cette page** (`INDEX_HTML`, `tests/common/mcp.rs:41`) — la réponse est celle du repli, sans corps de rapport (une
assertion « ni `application/json` ni `totalVatDue` » seule laisserait passer l'export resté monté, qui rend un PDF ;
précisé à la validation P3). **Sonde positive** dans le même test, aux deux
montages : `GET /api/v1/vat-periods/{year}` rend `200` ou `409 VAT_FORM_UNAVAILABLE`, **en `application/json`** (le
routeur est bien monté, et la sonde ne se laisse pas tromper par le repli HTML).

**AC-2 — La liste close des sites, et le sort de chacun** (ex-83-2c AC-2 ; inventaire de la fiche mère 83-2, relu au
code à l'étape 0) :

| Site | Sort |
|---|---|
| `kesh-report/src/vat_report.rs` | **supprimé** (et ses 6 tests unitaires) |
| `kesh-report/src/lib.rs` : `pub mod vat_report`, `pub use vat_report::…`, `pub use csv::render_vat_report_csv`, `pub use pdf::{VatPdfLabels, render_vat_report_pdf}` | retirés |
| `kesh-report/src/pdf.rs` : `use crate::vat_report::VatReport`, section « Rapport TVA — Story 11-2 » (`VatPdfLabels`, `VAT_COL_RATE_X`, `VAT_BASE_RIGHT_MM`, `VAT_DUE_RIGHT_MM`, `format_rate`, `draw_vat_row`, `render_vat_report_pdf`), tests `fixture_vat`, `vat_report_pdf_*`, `with_write_off` et suivants | retirés ; `format_rate` (`:2010`) **gardé** : 83-2a déclare le réemployer pour les taux du PDF du formulaire (sa fiche, Dev Notes, « Arrondi ») — la recherche le confirme à l'étape 0. S'il n'avait plus d'appelant, seules ses **assertions** partent (`:3807-3808`, dans `le_cours_de_change_se_formate_par_unite` de la Story 37-4, et `:5490`, dans `format_rate_et_rendement_arrondissent`, qui teste aussi `format_rendement`) — **jamais ces deux tests**, qui prouvent d'autres formateurs — et le renvoi de doc `:390-391` (« Ne pas confondre avec [`format_rate`] ») est réécrit ; commentaire `:2121` (« précédent `VatPdfLabels` ») réécrit sans le nom |
| `kesh-report/src/csv.rs` : `use`, `render_vat_report_csv`, tests `vat_report`, `csv_of`, `vat_csv_*` | retirés ; commentaire `:919` (« patron `render_vat_report_csv` ») renvoie au CSV du formulaire |
| `kesh-report/tests/vat_report_reconciliation.rs`, `vat_report_recoverable.rs`, `vat_report_write_off.rs` | **supprimés** (AC-3 avant) ; `credit_note_excludes_vat_from_report` **n'y est plus** : 83-3a, développée avant cette story, a retiré cette seule fonction et écrit son successeur dans `crates/kesh-api/tests/vat_concordance_e2e.rs` (C-2-11, C-3-1, fiche 83-3a « L'ancien test ») — l'étape 0 le vérifie (`grep -rn credit_note_excludes_vat_from_report crates/` vide) |
| `kesh-report/tests/rapports_chf_seulement.rs:220-229` (fonction `tva_en_chf`, dont l'**unique** objet est le rapport TVA) | **supprimée** ; les autres tests du fichier (`accueil_en_chf`, `projets_en_chf`, `balance_agee_inchangee`) restent ; une donnée de `jeu` qui ne servait qu'à elle (l'écriture d'impôt préalable) est retirée si la recherche le dit, sinon gardée |
| `kesh-api/src/lib.rs:1625-1628` | montage retiré |
| `kesh-api/src/routes/reports.rs` : imports `VatPdfLabels`, `VatReport`, `render_vat_report_*`, section « Story 11-2 » (`get_vat_report`, `export_vat_report`), commentaire `:92` (« la TVA, qui partage `ReportQuery` ») | retirés ; commentaire réécrit |
| `kesh-api/src/services/rapports.rs` : imports `VatReport`, `generate_vat_report`, `EXIGENCES_TVA`, `tva`, mentions « TVA » des commentaires `:204`, `:439` | retirés ; commentaires réécrits ; `EXIGENCES_FORMULAIRE_TVA` (83-1b) **ne dépend pas** d'`EXIGENCES_TVA` après le retrait (s'il était défini comme son alias, il prend `LIVRES` directement) |
| `kesh-api/tests/vat_report_e2e.rs` | **supprimé** (AC-3 avant) |
| `kesh-api/tests/services_motif.rs` : `Svc::Tva` (`enum Svc` `:312`), lignes 9 et 10 de `TABLE_DES_TRACES` (`:468-485`, `report_type: "vat"`), l'entrée `Svc::Tva` de `SERVICES` (`:840`, `[Svc; 9]` à la tête de cette fiche — 83-1b y ajoute `Svc::FormulaireTva` et 83-3a `Svc::ConcordanceTva` : la taille se **relit** au code, jamais « 9 → 8 »), bras `:731`, `:1132`, contrôle AC9 (a) `:1664-1673`, en-tête « dix-huit handlers » (`:4`) et commentaire des fixtures (`:9-11`, si la facture et l'écriture d'impôt préalable ne servaient qu'à la TVA), assertion des effectifs (`:786`, `:797`, « dix-neuf lignes pour dix-huit couples » à la tête, déjà relevée par 83-1b, 83-2a et 83-3a) et doc `:1809` (« les dix-neuf lignes (donc les huit émetteurs) » : les **émetteurs** aussi se recomptent) | retirés ; numéros des lignes suivantes, taille de `SERVICES`, effectifs de l'assertion et décomptes des commentaires **recomptés** depuis la table (`grep -cE '^        num: [0-9]+,'`), jamais décrémentés de confiance |
| `kesh-api/tests/reports_e2e.rs:2682-2696` (boucle `for route in ["vat"]`) et commentaire `:2645` | retirés |
| `kesh-i18n` : `reports-vat`, `reports-vat-column-rate`, `-column-base-ht`, `-column-vat-due`, `-total-base-ht`, `-recoverable`, `-balance`, `-write-off-title`, `-total-write-off`, `-due-net`, `-reconciliation-warning`, `reports-filename-vat`, **et `reports-nav-vat-accounts`** (« Comptes au grand livre : », Story 55-2 AC-6, lue par le seul `VatReportView.svelte:145` ; fr-CH `messages.ftl:4739`, avec son commentaire d'en-tête `:4738`) — quatre catalogues | retirées (13 × 4 = 52 lignes, recomptées par `grep -c` sur les quatre fichiers), **avec le commentaire d'en-tête du groupe** `# Rapport TVA (Story 11-2)` (fr-CH `messages.ftl:2380`, que la quatrième commande de l'AC-9 rendrait sinon ; à chercher dans les trois autres catalogues, où il n'existe pas à la tête de cette fiche) ; aucune autre clé `reports-*` touchée : `reports-error-no-entries-in-period`, lue aussi par quatre autres vues, **reste** ; le commentaire historique de `i18n-keys.test.ts:1280`, qui nomme `reports-nav-vat-accounts`, reste |
| `frontend/src/lib/features/reports/VatReportView.svelte`, `VatReportView.test.ts` | **supprimés** |
| `reports.api.ts` : import `VatReportDto`, `getVatReport`, cas `'vat'` d'`isReportEmpty`, union du paramètre, `TYPE_SLUGS_FALLBACK.vat` | retirés |
| `reports.types.ts` : `VatReportRow`, `VatWriteOffRow`, `VatReportDto`, `'vat'` de `ReportType` | retirés |
| `reports-url.ts` : `'vat'` de `REPORT_TABS`, `ClassicTab`, `CLASSIC`, commentaire « Les neuf onglets » | retirés, commentaire à « huit » |
| `routes/(app)/reports/+page.svelte` : import de la vue, `getVatReport`, `VatReportDto`, réglages de facturation lus pour l'onglet TVA (`vatSettings`, `vatSettingsRequested`, `vatAccounts`, `accountRefOf` s'il ne sert plus), état `vatReport`, cas `'vat'` du chargement, de `hasReport` et de la période, onglet `{ id: 'vat', … }`, rendu `VatReportView` | retirés ; **redirection** AC-4 ajoutée |
| tests Vitest : `reports-url.test.ts` (« les neuf onglets » `:118` → huit ; `:68-69`, « mutation tuée : la validation de fy », qui passe par `tab=vat&fy=…` → réécrit sur un autre onglet classique, `tab=journals`, la mutation visée restant tuée), `reports.api.groupes.test.ts:128` (`'vat'` retiré de la boucle), `routes/(app)/reports/reports-page.test.ts:51`, `reports-page-55-2.test.ts` (mock `getVatReport`, fixture `tva`, et le **bloc entier** `describe('TVA — les comptes désignés…')`, `:352-418`, six cas dont les cinq autres ouvrent `tab=vat` ou l'onglet *TVA* ; le premier, « aucune lecture des réglages tant qu'aucun décompte n'est affiché », passerait à vide une fois la lecture retirée de la page : supprimé aussi, non gardé — précisé à la validation P4) | ajustés ; tout test dont l'**unique** objet était l'onglet TVA est supprimé et nommé au Change Log |
| `lib/shared/i18n-keys.test.ts:1587`, `:1778` (listes `reports-filename-`) ; `sitesTotal` | `'vat'` retiré ; `sitesTotal` **recompté** depuis la source, et de même tout compteur voisin que la garde relève (`sitesNonResolus`, `relais` du même fichier ; `CANDIDATES_ATTENDUES` de `i18n-libelle-en-dur.test.ts`) ; le commentaire historique `:456` reste |
| `lib/features/reconciliation/CancelReconciliationDialog.svelte:255` (commentaire citant `vat_report.rs`) | réécrit : le décompte lit le grand livre codé |
| E2E `tests/e2e/reports.spec.ts:50` (« 9 tabs ») ; `:194-248` (aide `createValidatedInvoiceWithVatViaApi` et test 18-1f AC2) | 8 onglets ; aide et test supprimés (l'aide n'a pas d'autre appelant : 2 occurrences, définition et appel) |
| E2E `tests/e2e/reports-navigation.spec.ts:431-447` (55-2 AC-6, AC-7 — TVA) | supprimé ; le parcours « lien de compte → grand livre → Retour » reste couvert par les tests 55-2 du Journal et du Grand livre (`:386`, `:407`) ; `preparer552` garde ses autres appelants |
| E2E `tests/e2e/invoice-write-off.spec.ts:259-268` (Story 25-4-d2c : `page.goto('/reports')`, clic sur l'onglet `/^TVA$/`, `vat-write-off-section`, `vat-total-vat-due-net`) — **relevé à la validation P2 : ni le slug `'vat'` ni le motif de l'AC-9 ne le voient** | le **bloc** (commentaire `:259-261` compris, jusqu'au retour à la fiche `:268`) est retiré, **non le test** : le reste (annulation du solde, `:270-277`) reste ; le fait qu'il montrait (la TVA du solde retranchée de sa période) n'a pas de successeur navigateur — il vit au grand livre, côté serveur (`s631_ac3_un_escompte_se_contre_passe_tva_comprise_dans_sa_periode`, AC-3) — et s'écrit comme tel au Dev Agent Record ; la spec entre dans les E2E de T12 |
| `docs/api-external.md` : `:352` (« les autres routes les ignorent, même répétés : `GET /reports/vat`, et les exports des journaux et de la TVA » — **site relevé à la création de cette fiche**, absent de l'inventaire de l'ex-83-2c) ; `:415` (« L'export des journaux et de la TVA ignore… ») ; la phrase de 83-1b « l'ancien rapport `GET /reports/vat` reste servi jusqu'à la story qui le remplace » ; toute mention de `/reports/vat` | réécrits : `:352` « … les ignorent, même répétés : les exports des journaux » ; `:415` « L'export des journaux ignore… » ; la phrase de 83-1b devient la note de rupture (AC-6) |
| `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:455` (« le rapport TVA » parmi ce qui reste en CHF), `:773` (« Décompte TVA » parmi les titres de PDF des Rapports) | `:455` : « le décompte TVA » (il lit les montants CHF des lignes : 83-1a/1b) ; `:773` : retiré de la liste des Rapports |
| `docs/testing.md:706` ; `scripts/recette-montee.sh:472-476`, `:780-792` ; `scripts/tests/recette-montee.test.sh:198` (commentaire), `:245-250` (faux serveur), scénarios `S3a` (`:724`), `S3g` (`:730`), `S10` (`:782`) | AC-5 |
| `README.md:59` (« TVA suisse : taux, TVA sur les factures et rapport par période ») | « … et décompte AFC (méthode effective) tiré du grand livre, avec son fichier XML » ; feuille de route : relue à la clôture de l'epic, non ici |
| Brochure `marketing-brochure.tex:409-411`, `:489` ; annexes du manuel utilisateur `chapitres/utilisateur/annexes.tex:133` | **partie B** (AC-14), non retirés ici : ils décrivent le produit, non l'ancien rapport seul |
| **Commentaires « rapport TVA » dans les six modules** (relevés à la validation P2 : `kesh-report/src/lib.rs:97` ; `kesh-api/src/lib.rs:1623` (retiré avec la route) ; `kesh-api/tests/services_motif.rs:175` ; `kesh-api/tests/period_lock_e2e.rs:12` ; `frontend/src/lib/features/reports/reports.types.ts:269` ; le commentaire `:191` de `frontend/tests/e2e/reports.spec.ts`, retiré avec son test ; `invoice-write-off.spec.ts:260`, retiré avec son bloc) | réécrits ou retirés avec leur code ; commande de contrôle : `grep -rniE "rapport (de |par )?TVA" crates/kesh-report crates/kesh-api crates/kesh-i18n frontend/src frontend/tests scripts docs/testing.md`, sortie collée, chaque reste justifié |
| **Commentaires hors des six modules** (`kesh-core/src/accounting/vat.rs:160`, `kesh-db/src/entities/invoice_settlement.rs:51`, `kesh-db/src/repositories/{vat_rates.rs:249,:632, journal_entries.rs:2661}`) | **laissés** : les toucher ajouterait deux modules (au-delà des six de la dérogation) et imposerait la nextest complète ; ils sont nommés dans l'issue de dette de l'AC-3, avec `parse_write_off_vat` ; les commentaires des **migrations** ne se touchent jamais (P8) |
| **Laissés, historiques** | `CHANGELOG.md` (entrées publiées) ; `mise-a-jour-de-kesh.tex:197` (récit d'une release passée) ; `chapitres/utilisateur/annexes.tex:118` (liste « Nouveautés de la version 0.3.0 ») ; fiches et rétrospectives de `_bmad-output/` ; commentaires « Story 11-2 / 18-1x / 25-4-d2c » **dans du code qui reste** s'ils décrivent ce code — sinon réécrits |
| **Hors périmètre** | MCP (aucun usage, vérifié : `mcp/outils/rapports.rs` n'appelle que les rapports par groupes) ; `website/` (relevé à la release, liste de contrôle de `CLAUDE.md`) |

**AC-3 — Ce que les tests supprimés prouvaient et qui doit survivre** (ex-83-2c AC-3 ; avant toute suppression de
fichier de test) : pour **chacun** des 35 tests supprimés (`vat_report_reconciliation.rs` 11 — 12 à la tête de
cette fiche, moins `credit_note_excludes_vat_from_report` que 83-3a retire —, `vat_report_recoverable.rs` 7,
`vat_report_write_off.rs` 7, `vat_report_e2e.rs` 10 ; plus `tva_en_chf` de `rapports_chf_seulement.rs` et les 6 tests
unitaires de `vat_report.rs`, qui ne prouvent que l'ancien calcul ; recompter à l'étape 0 par
`grep -cE "#\[(sqlx::)?test|#\[tokio::test"` sur chaque fichier), le Dev
Agent Record dit en une ligne s'il prouve **seulement** le comportement de l'ancien rapport (supprimé sans
successeur) ou **aussi** un fait du grand livre ou d'un autre module (porté ailleurs, avec le nom du test d'accueil).
Cas connus à trancher : `s631_ac3_a_cancelled_discount_is_reversed_in_its_own_period`
(`vat_report_write_off.rs:321` : la date de la contre-passation d'un solde annulé — successeur probable au grand
livre : `s631_ac3_un_escompte_se_contre_passe_tva_comprise_dans_sa_periode`, `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:2778`
à la tête de cette fiche ; le vérifier, sinon porter le fait dans `kesh-db/tests/invoice_write_off.rs`, assertion
sur `entry_date`) ; `a_malformed_breakdown_is_an_error` (`:371` : l'erreur `ReportError::CorruptData` sur une
ventilation figée `invoice_settlements.write_off_vat` mal formée — le **contrôle de forme** survit au niveau de
l'analyseur, `kesh_db::repositories::invoice_settlements::parse_write_off_vat` (`invoice_settlements.rs:482`, tests
unitaires `:1318-1337`) ; ce qui disparaît, c'est son **seul appelant de production** (`vat_report.rs:317`) : la
colonne reste écrite par `invoice_settlements_write.rs:899` et n'est plus lue par aucun rapport ; l'étape 0 le
vérifie (`grep -rn "parse_write_off_vat\|write_off_vat" crates --include=*.rs`) ; une issue de dette s'ouvre **dans
tous les cas** (« on trace toujours » — elle **ne compte pas** au plafond de l'AC-15, qui solde la dette des stories,
non celle qu'ouvre cette story) : elle porte les commentaires périmés des crates hors dérogation (AC-2, ligne « hors
des six modules »), et, si aucun autre lecteur de `write_off_vat` n'existe, la colonne sans lecteur (précisé à la
validation P3 : la condition ne valait que pour la colonne, les commentaires restaient sinon sans trace) ; `ReportError::CorruptData` reste (lu par
`documents.rs:76`) ;
`vat_report_ignores_unpriced_lines` (#1242 : fait des factures, sans objet pour le formulaire qui ne lit pas les
factures).

**AC-4 — L'ancienne adresse de l'écran** (ex-83-2c AC-4 ; C-2-10, Q-2-4). Une adresse `/reports?tab=vat…` (signet,
lien partagé) mène à `/vat` (`goto('/vat', { replaceState: true })`, sans paramètre : les dates d'exercice de
l'ancienne adresse ne se traduisent pas en période de TVA) ; toute autre adresse des Rapports est inchangée
(`parseReportUrl` ignore déjà un onglet inconnu : la redirection est un cas explicite **avant** la lecture). Test
Vitest de la page : `tab=vat` → redirection ; `tab=journals` → inchangé. Captures `01-rapports-sans-onglet-tva`
(huit onglets), `02-ancienne-adresse-menee-au-decompte`.

**AC-5 — La recette de montée** (ex-83-2c AC-5 ; C-2-12, Q-2-5). `scripts/recette-montee.sh` interrogeait l'ancien
rapport des deux côtés (`tva-avant.json`, `tva-apres.json`, empreinte `api`, D10) ; la recette d'une montée **vers**
cette release part de l'image publiée précédente (qui sert la route) vers ce binaire (qui ne la sert plus) : la
comparaison avant = après est impossible par construction. Changements : la sonde TVA de l'empreinte `api` est
**retirée des deux côtés** (`:472-476`, `:780-792`), avec un commentaire daté qui dit pourquoi ; une sonde **à sens
unique** est ajoutée **après** la montée : `GET /api/v1/vat-periods/<année du jour>` rend `200` ou
`409 VAT_FORM_UNAVAILABLE` (jamais `404` ni `500`) **et un corps JSON qui le dit** (`.year` sur un `200`,
`.error.code == "VAT_FORM_UNAVAILABLE"` sur un `409`, lus par `jq -e`) : l'image publiée sert l'application pour toute
route absente (AC-1, C-6-7), si bien qu'un `200` seul ne prouverait pas que la route est montée ;
`scripts/tests/recette-montee.test.sh` : le faux serveur ne répond plus à `/reports/vat`, répond à la sonde neuve, et
deux cas rouges (la sonde rend 500 → la recette échoue ; la sonde rend `200` avec une page HTML → la recette échoue) ; ses
scénarios qui reposaient sur l'ancienne réponse sont repris un à un : **`S10`** (« rapport TVA vide », `TVA_VIDE`,
`:782`) est retiré avec le contrôle de non-vacuité qu'il exerçait (`recette-montee.sh:790-792`) ; **`S3g`** (« document
de plus dans api », `:730`), dont le déclencheur `ECART_NB=api` ne double **que** la réponse de `/reports/vat`
(`:250`), est **reporté** sur une autre réponse de l'empreinte `api` (une facture client, `:228-236`), pour que
l'écart qu'il prouve reste détecté ; **`S3a`** (`:724`) garde son déclencheur sur la facture (`:231`) et perd
« (rapport TVA compris) » de son libellé ; le commentaire `:198` est réécrit. Le nombre de scénarios avant et après
s'écrit au Dev Agent Record ;
`docs/testing.md:706` : la phrase sur « le rapport TVA de la période du peuplement » remplacée par ce qui est comparé
désormais et la sonde neuve. La couverture perdue (D10 : « le seul lecteur filtré par le type de ligne ») est écrite
au paragraphe : le formulaire ne filtre plus par type de ligne de facture.

**AC-6 — La note de rupture dans `docs/api-external.md`** (ex-83-2c AC-6). Une note ⚠️ **Changement de contrat**
dans la section du décompte (posée par 83-1b, complétée par 83-2a, 83-3a, 83-4a et 83-5b) : depuis la release des
Epics 81 à 83, `GET /reports/vat` et `GET /reports/vat/export` n'existent plus (route absente : `404`, ou, là où Kesh
sert l'application, la page de l'application en `200` `text/html` — **lire le corps, non le seul code d'état**, AC-1) ;
correspondance des usages
(TVA due par taux → `suppliesPerRate` ; TVA récupérable → chiffres 400, 405 et `totals.inputTax` ; solde → 500/510 ;
export PDF/CSV → `…/form/export` ; fichier pour l'AFC → la route XML de 83-5b) et la différence de fond (les lignes
codées du grand livre, non les factures). Aucune autre mention de `/reports/vat` dans le fichier (AC-9).

**AC-7 — Notes de version du retrait** (ex-83-2c AC-7) : l'entrée ⚠️ de tête, telle que l'AC-17 la fixe ; le Dev
Agent Record la recopie pour l'assemblage de la release.

**AC-8 — Aucune régression des Rapports** (ex-83-2c AC-8). Les huit onglets restants se chargent, s'exportent et
naviguent comme avant : `reports*.spec.ts` et `invoice-write-off.spec.ts` verts (hors échecs attendus de `docs/testing.md`), `reports_e2e.rs`,
`services_motif.rs` verts ; aucun autre écran ni route ne change (diff de la partie A limité à la liste de l'AC-2,
plus l'AC-4 et l'AC-5).

**AC-9 — Inventaire des non-résolus du retrait** (ex-83-2c AC-9). La commande
`grep -rniE "vat_report|VatReport|vatReport|reports/vat|reports-vat|reports-filename-vat|rapports::tva|EXIGENCES_TVA|Svc::Tva|getVatReport|render_vat_report|VatPdfLabels|reports-nav-vat-accounts"`
sur tout le dépôt, hors `target/`, `node_modules/`, `.git/`, `_bmad-output/`, `CHANGELOG.md`, rend **uniquement** les
sites qui **nomment la route pour dire qu'elle n'existe plus**, et ils sont écrits d'avance : la note de rupture de
`docs/api-external.md` (AC-6), le test de l'AC-1, le commentaire daté de `scripts/recette-montee.sh` et celui de son
test (AC-5), la phrase de `docs/testing.md` (AC-5) — **plus les deux commentaires historiques de
`frontend/src/lib/shared/i18n-keys.test.ts` que l'AC-2 laisse** (`:456`, « Story 25-4-d2c … `reports/VatReportView.svelte` »,
et `:1280`, « Story 55-2 … `reports-nav-vat-accounts` » : récits datés des décomptes de `sitesTotal`, ils portent le
motif et restent ; relevé à la validation P3) — chacun, s'il subsiste, justifié en une ligne au Dev Agent
Record (sortie collée), et **rien d'autre**. (Les autres sites « laissés, historiques » de l'AC-2 n'y figurent pas : le
récit de `mise-a-jour-de-kesh.tex:197`, `annexes.tex:118` et les rétrospectives ne portent pas ce motif, ou sont
exclus par la commande ; la liste de l'ancienne rédaction, « les sites historiques admis », ne pouvait pas être
rendue par elle.) Ce motif
ne voit pas le **slug** de l'onglet, écrit `'vat'`, `"vat"` ou `tab=vat` (à la tête de cette fiche : `reports-url.ts`,
`reports.types.ts`, `reports.api.ts`, `+page.svelte`, `reports-url.test.ts`, `reports.api.groupes.test.ts`,
`reports-page-55-2.test.ts`, `i18n-keys.test.ts`, `reports_e2e.rs`, `services_motif.rs`, `reports-navigation.spec.ts`,
`routes/reports.rs`, `services/rapports.rs`) ; une seconde commande, bornée aux fichiers où ce slug désigne le
rapport, le couvre :
`grep -rnE "tab=vat|['\"]vat['\"]" crates/kesh-api/src/routes/reports.rs crates/kesh-api/src/services/rapports.rs crates/kesh-api/tests/reports_e2e.rs crates/kesh-api/tests/reports_export_e2e.rs crates/kesh-api/tests/services_motif.rs frontend/src/lib/features/reports "frontend/src/routes/(app)/reports" frontend/src/lib/shared/i18n-keys.test.ts frontend/tests/e2e`
— elle ne doit plus rendre que la colonne *TVA* du grand livre (`GeneralLedgerView.svelte`, `{ id: 'vat' }` et ses
deux usages, Epic 81 : sans rapport avec l'ancien rapport) et la redirection de l'AC-4 avec son test. Ni l'un ni
l'autre motif ne voit un test qui **ouvre l'onglet par son nom** ou lit **les identifiants de test de la vue** (le cas
de `invoice-write-off.spec.ts`, relevé à la validation P2) : une troisième commande les couvre,
`grep -rnE "name: /\^?TVA|vat-write-off-section|vat-write-off-row|vat-total-vat-due(-net)?|vat-balance|['\"]vat-accounts['\"]" frontend/tests frontend/src crates`,
qui ne doit **rien** rendre après le retrait (l'identifiant `vat-accounts` se cherche **entre guillemets**, pour ne pas
rendre les clés sans rapport `invoices-settings-vat-accounts-title` et `-hint` de `settings/invoicing/+page.svelte:659`,
`:663` et des quatre catalogues ; les fiches 83-2b, 83-3b, 83-4a et 83-5b ne nomment aucun identifiant que ce motif
rendrait — les leurs sont en `vat-form-*` et `vat-concordance-*` ; relu à la validation P3), et un quatrième contrôle, `grep -rniE "rapport (de |par )?TVA"` (AC-2, lignes
« commentaires »). Les sorties sont collées au Dev Agent Record. Faites au dernier commit de code, et rejouées par la
revue.

### Partie B — Le manuel et la documentation de l'API

**AC-10 — Le § « Décompte TVA » du manuel utilisateur, relu de bout en bout contre le code livré**
(`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `\label{sec:decompte-tva}`, réécrit par 83-2b,
complété par 83-3b ; C-2-16 : 83-6 l'achève). Chaque phrase qui affirme un comportement est jugée contre le code de
la tête de branche, et le Dev Agent Record porte une table **phrase → ligne de code lue** (fichier:ligne), avec le
verdict (juste / corrigée / retirée). Le § couvre au moins, chacun **une fois** et au bon endroit :

- l'accès (*Mensuel* → *Décompte TVA*, page `/vat`, tous rôles) et l'ancienne adresse redirigée (AC-4) ;
- les périodes (périodicité de l'année réglée, bornes ramenées à l'assujettissement, « provisoire ») et chaque
  **refus** nommé (`MotifFormulaireIndisponible::ALL` de 83-1a : année non réglée, non assujettie, TDFN, taux
  forfaitaire, contre-prestations reçues), avec le geste qui le lève ;
- ce qui fait un chiffre (lignes **codées** du grand livre, juridiction suisse seule, par date d'écriture ; bases et
  impôts sommés chacun de son côté ; 235 ; 383 ; **le chiffre d'un taux dépend de la date de la période** — la table
  datée de l'Epic 81, non un numéro fixe —, la phrase ne donne un numéro que d'après `vat_chiffres.rs`) et ce qui n'y entre pas — en particulier, jusqu'à l'Epic 85, une
  facture validée n'écrit pas de lignes codées et n'entre au formulaire qu'une fois recodée (Q-1-2, Q-3-4) ;
- **chaque avertissement** de la liste close (`CodeAvertissementFormulaire::ALL` de 83-1a, plus les codes ajoutés par
  83-4a), bloquant ou non, et ce que l'utilisateur en fait ; **et de même** chaque avertissement et chaque refus
  propres au fichier XML que 83-5b définit (à la fiche 83-5b : `VAT_XML_PERIOD_PROVISIONAL`,
  `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`, `VAT_XML_FORM_NOT_FILEABLE`, `VAT_XML_REJECTED`,
  `VAT_XML_SUBMISSION_TYPE_NOT_SERVED` — la liste se relit au code livré), **plus les trois codes de Kesh du refus
  `422 VAT_XML_REJECTED`** (`KESH_AMOUNT_NOT_IN_CENTS` : un chiffre à fractions de centime, jamais arrondi ;
  `KESH_RATE_NOT_IN_HUNDREDTHS` ; `KESH_UID_FORMAT`) **et les douze `FindingCode` de la crate** (`kesh-vat/src/checks.rs:159` :
  forme, TVA-0003, -0005, -0006, -0007, chiffre de contrôle de l'UID, activité, méthode forfaitaire avant 2025, taux
  en double, 383 de taux différents, faux écart 500/510, calcul non représentable — liste relue au code livré, non
  recopiée de cette ligne ; un code de plus s'ajoute) ; la limite que les refus de la conversion précèdent ceux de la
  crate (un fichier qui cumule les deux rend d'abord les premiers) se dit aussi (reprise croisée de 83-5b, AC-5, P2 ;
  précisé à la validation P4) ; un avertissement ou un refus de ces
  listes absent du § est un défaut de l'AC (inventaire par la liste, non par lecture) ;
- le détail d'un chiffre et le lien vers l'écriture ; les lignes non comptées ;
- les exports PDF (langue de la comptabilité, C-2-3, Q-2-1) et CSV (une ligne par contribution), le nom de fichier ;
- la concordance (83-3a, 83-3b) : ce qu'elle compare, les cinq genres d'écart (`GenreEcartConcordance::ALL`), ce
  qu'elle ne voit pas (écriture de décompte, Epic 84 ; bilan d'ouverture, Q-3-3) ;
- les corrections 410/415/420 avec leur motif, la part non déductible (83-4a, 83-3b) ;
- le **fichier XML eCH-0217** (83-5b) : le bouton, les types de décompte proposés, l'arrondi facultatif, les refus
  (avertissement bloquant, contrôles de la crate `kesh-vat`), la ligne 383 unique, le **faux avertissement d'écart
  sur 500/510** affiché par le portail (conception § 5 : « l'écran de dépôt et le manuel le disent ») et ce que Kesh ne fait pas (il ne dépose rien au
  portail de l'AFC ; il ne valide pas contre le schéma XSD en production si 83-5b ne le fait pas — la phrase dit ce
  que le code fait) ;
- ce que le décompte ne fait pas encore : TDFN et taux forfaitaires (Epic 86), contre-prestations reçues (Epic 87),
  décompte déposé figé (Epic 84) — sans numéro de version, sans promesse de date.

Le **paragraphe « Alerte d'écart » et son encadré** (`:539-577` à la tête de cette fiche : « Cette alerte ne
rapproche pas le décompte du grand livre », avoir, solde annulé) est **retiré** s'il subsiste après 83-2b : il décrit un défaut que le
formulaire n'a plus. Toute phrase « depuis la version x.y » du § se rapporte à la release des Epics 81 à 83 en
toutes lettres (« depuis la release des Epics 81 à 83 »), le numéro n'étant acquis qu'au tag. Les autres passages
du manuel utilisateur qui renvoient au § (`facturation.tex:824` : « retranchée au décompte de la période ») sont
relus : la phrase reste si le solde écrit une ligne codée comptée au 235, sinon elle dit ce qui se passe (inventaire
de l'AC-14).

**AC-11 — Le manuel d'administration**, là où une route, une exigence ou une trace du décompte s'y décrit. Relus et
mis à jour, chacun noté au Dev Agent Record (passage, verdict, ligne de code) :

- traces : `premier-demarrage.tex:518` (`report.generated`, `report.exported` : la liste reste générique ; ajouter
  les `report_type` `vat-form` et `vat-concordance` seulement si le passage énumère les types) et le registre des
  traces de `securite.tex` (ses **compteurs** se recomptent depuis la source, consignes de l'epic) ;
- clés d'API : le décompte se lit avec une clé en lecture (exigences du formulaire, C-1-13) — le passage des
  portées le dit s'il énumère les ressources ;
- serveur MCP (`le-serveur-mcp.tex`) : aucun outil du décompte (C-1-13, C-3-11) ; une phrase seulement si le
  chapitre énumère les rapports exposés ;
- `conformite-legale-suisse.tex:64-67` (comptes de TVA, « l'usage côté comptable (décompte, réconciliation) ») :
  « réconciliation » devient « concordance », renvoi au § de l'AC-10 ;
- aucune variable d'environnement neuve : `KESH_ECH0217_DIR` est une variable de **test** (C-5a-3) et n'entre pas au
  manuel d'administration.

Un passage relu et jugé juste s'écrit « relu, juste » au Dev Agent Record ; rien ne s'ajoute « pour la forme ».

**AC-12 — `docs/api-external.md` complet des routes `…/vat-periods/…`.** Une section « Le décompte de TVA —
`/api/v1/vat-periods/…` » décrit **chaque** route que le routeur monte sous `vat-periods` (inventaire par
`grep -n "vat-periods" crates/kesh-api/src/lib.rs` au dernier commit de code, sortie collée au Dev Agent Record,
chaque route rapprochée de sa sous-section) — attendues : `GET /vat-periods/{year}`, `…/{period}/form`,
`…/{period}/form/export?format=pdf|csv`, `…/{period}/concordance`, la route XML de 83-5b. Pour chacune : portée et
rôles, paramètres, **ordre des refus** et codes (repris du code, non de la fiche), forme de la réponse (champs, types,
montants en chaînes), avertissements (liste close), trace écrite, un exemple `curl`. S'y ajoutent : la ligne du
tableau du § 7 (*Ressources disponibles*), les codes d'erreur neufs au tableau du § 10 (`VAT_FORM_UNAVAILABLE` et ses
`reason`, `VAT_PERIOD_NOT_FOUND`, ceux de 83-5b), la note de rupture (AC-6). Ce que 83-1b, 83-2a, 83-3a, 83-4a et
83-5b ont écrit est **relu, non réécrit** : seuls les écarts au code se corrigent, et les doublons se fondent.

**AC-13 — Les PDF des manuels régénérés, non commités.** `make fr` (dans `docs/manual/`) produit les trois PDF sans
erreur ni référence indéfinie (`grep -c "undefined" *.log` à 0, sortie au Dev Agent Record) ; le texte aplati
(`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contient les phrases clés de l'AC-10 (au moins : le nom de la page,
un refus, un avertissement, la concordance, le XML) et **ne contient plus** « Rapports → TVA » ni « Alerte d'écart ».
**Aucun PDF dans les commits de la story** (`git diff --name-only <base>..HEAD -- '*.pdf'` vide, sortie collée) : les
PDF se régénèrent à la release (`CLAUDE.md`, § *Fichiers communs*). Les gardes de textes (`textes_coherents.rs`)
restent vertes.

**AC-14 — Brochure, annexes et renvois** (inventaire clos de la partie B). La commande
`grep -rniE "décompte TVA|decompte-tva|e-décompte|rapport TVA|rapport de TVA|eCH-0217|Rapports.{0,12}TVA" docs/manual/fr README.md`
est faite à l'étape 0 et au dernier commit de code, **avec une seconde commande, plus large, car la première ne voit
pas les phrases qui parlent du décompte sans le nommer ainsi** (relevé à la validation P2) :
`grep -rnE "journaux,? (et )?la TVA|comptes de TVA du décompte|décompte (de TVA|par période|n'est pas|déposé)|fausse le décompte|qu'il retient|rapproch.{0,40}(solde|compte) de TVA" docs/manual/fr README.md` ;
chaque site rendu par l'une ou l'autre est soit relu juste, soit réécrit, soit historique (liste au Dev Agent
Record). Sites connus à la création de la fiche :
`marketing-brochure.tex:409` (« calcul et rapport de TVA par période »), `:411` (« Décompte TVA … contrôle de
cohérence … e-décompte ESTV … à venir ») et `:489` (« Décompte TVA officiel AFC (e-décompte ESTV) », dans la liste
« à venir ») ; `chapitres/utilisateur/annexes.tex:133` (liste « Fonctionnalités non encore disponibles » : retiré ;
`:118`, sous « Nouveautés de la version 0.3.0 », est **historique** et reste) ; dans `rapports-comptables.tex`,
`:580` (« Limitation actuelle (v0.3) : … e-décompte ESTV … »), `:751` (« décompte TVA » parmi les exports PDF et CSV
des Rapports : retiré, l'export du décompte vit sur `/vat`) ; `facturation.tex:824` (AC-10) et `:1066` (« Le décompte
TVA de la période exclut la TVA de la facture annulée » : jugé contre le formulaire — il le reste si la
contre-passation de l'annulation porte des lignes codées dans la période, sinon la phrase dit ce que fait le
formulaire, comme `:824`) ; `conformite-legale-suisse.tex:67` (AC-11), `:85` (« e-décompte ESTV … hors périmètre » :
faux après 83-5b) et **`:57`** (relevé à la validation P2 : « décompte par période … contrôle de cohérence entre le
décompte et les écritures des factures qu'il retient … **Le décompte n'est pas rapproché du solde du compte de TVA
due** … reste à la charge de l'utilisateur » : faux après 83-3 — le décompte se tire du grand livre codé et la
concordance le rapproche des comptes de TVA ; la phrase dit ce que fait la concordance et ce qu'elle ne voit pas,
renvoi au § de l'AC-10) ; dans `rapports-comptables.tex`, **`:4`, `:12`, `:35`** (la TVA nommée parmi les rapports
qui partagent le sélecteur de période des Rapports : retirée de ces listes, le décompte a son propre choix d'année
et de période, `/vat`) et **`:355`** (« les journaux et les comptes de TVA du décompte » parmi les rapports où le
numéro de compte est un lien : jugée contre le code de 83-2b/83-3b, retirée si le décompte n'en porte pas) ;
`reconciliation-bancaire.tex:144` (« une écriture manuelle [sur un compte de TVA] y fausse le décompte de TVA (issue
\#981) » : jugée contre 83-3a — le décompte ne lit que les lignes codées ; l'écriture sans code apparaît à la
concordance comme écart « sans code » —, réécrite en conséquence) ; `securite.tex:120`,
`factures-fournisseurs-et-paiements.tex:490`, `:564`, `ecritures-comptables.tex:328` et `facturation.tex:1032`
(phrases sur le « décompte déposé » ou le ch. 910 : relues, sans doute justes) ; rendus aussi par la seconde commande
(relevé à la validation P3) : `ecritures-comptables.tex:73` (« Le décompte de TVA **se tirera** de ces codes » : au
présent après 83-1), `:273`, `reconciliation-bancaire.tex:307`, `:310` et `factures-fournisseurs-et-paiements.tex:563`
(relus), et `rapports-comptables.tex:562-575` (l'encadré « Cette alerte ne rapproche pas le décompte du grand livre »,
dont « Kesh ne l'outille pas aujourd'hui » : il appartient au § de l'AC-10, retiré ou réécrit avec lui) ; `le-serveur-mcp.tex:182` (« Les rapports de TVA … ne sont pas servis » : « le décompte de TVA »).
Ils disent désormais : décompte de la méthode effective tiré du grand livre, concordance avec les comptes de TVA,
fichier XML eCH-0217 à importer au portail ; « à venir » ne reste que pour TDFN, taux forfaitaires et
contre-prestations reçues. Il n'existe **aucun** manuel DE, IT ou EN (`docs/manual/{de,en,it}/` ne portent qu'un
`README.md`) : rien à traduire ici, noté au Dev Agent Record.

### Partie C — Le solde de l'epic

**AC-15 — La dette des stories de l'epic, plafond 3 issues** (fichier d'epic, § *Story de solde*). La liste se
**fixe au démarrage du développement** (T0), non à l'écriture de cette fiche, selon cette règle de tri :

1. **Source** : les Change Logs et rapports de revue des fiches `83-1a`, `83-1b`, `83-2a`, `83-2b`, `83-3a`,
   `83-3b`, `83-4a`, `83-5a`, `83-5b` (et de cette story pour ses parties A et B), et les constats tracés pendant
   l'epic (« on trace toujours ») : tout LOW **hors périmètre** renvoyé en issue, et tout constat ouvert en issue
   pendant l'epic. Ni la dette d'un autre epic, ni une issue antérieure à l'Epic 83, ni l'issue de dette que
   l'AC-3 ouvre, ni celle que C-6-7 ouvre pour le repli du routeur (la seconde change le comportement de toutes les
   routes : exclue d'office par le 2 ci-dessous ; précisé à la validation P4).
2. **Exclus d'office** : ce qui exige une migration, un changement de contrat de l'API, un module hors des six de
   la dérogation, ou une décision produit ouverte (une question `Q-…` du registre).
3. **Ordre** : un comportement faux visible (`bug`) avant un test manquant, une dette de code ou une phrase de
   documentation ; à égalité, la priorité (`P1` avant `P2` avant `P3` avant `P4`), puis le moindre coût. Un `P1` qui
   ne tient pas dans le plafond n'est pas soldé d'office : il est **nommé** au Dev Agent Record et à la
   rétrospective, avec la raison (`CLAUDE.md`, § *Priorités des défauts*, engagement 2) — le plafond reste une
   décision du mainteneur.
4. **Plafond** : les **trois premières** de cet ordre sont soldées ; les suivantes restent ouvertes (ou s'ouvrent,
   si elles ne l'étaient pas encore). On ne ferme jamais une issue pour tenir le plafond.
5. **Écrit avant tout correctif** : la liste triée (retenues, écartées avec leur motif) au Dev Agent Record.

Chaque correctif retenu : un test qui rougit avant le correctif (constaté et consigné), un commit à lui en
`refs #N`, son passage du manuel ou d'`api-external.md` s'il en a un. Faute d'accès à GitHub pour l'agent, les
issues à ouvrir sont écrites au Dev Agent Record (titre, corps, labels, priorité) et ouvertes par l'orchestrateur ;
leurs numéros sont reportés ensuite. Les LOW de revue **de cette story** qui entrent dans son périmètre se corrigent
dans la story (une passe ciblée sur ce seul lot), hors plafond.

**AC-16 — Les issues peu coûteuses des modules touchés.** Aucune n'a été déclarée au kickoff (fichier d'epic). Si le
mainteneur en donne la liste avant le développement, elles s'ajoutent **à part du plafond de l'AC-15**, dans la
seule mesure de cette liste, avec les mêmes exigences (test rouge avant, commit à part, `refs #N`) ; sans liste,
aucune (C-6-3, Q-6-1).

### Notes de version

**AC-17 — Les notes de version de l'epic, assemblées.** La section *Notes de version* de cette fiche porte l'entrée
⚠️ de tête **telle qu'écrite ci-dessous**, puis recopie au développement, sans les réécrire, les notes des fiches
83-1b (qui couvrent 83-1a), 83-3a, 83-3b, 83-4a et 83-5b, celles de la **fiche mère 83-2** (83-2a et 83-2b n'en ont
pas de propres : « Voir la fiche mère ») **sauf** son ⚠️ et sa ligne « Retiré », que l'entrée de tête et la ligne
« Retiré » ci-dessous remplacent (elles ajoutent la concordance et le XML) — sans doublon —, et celles de la
partie C (une ligne par correctif). 83-5a n'a pas de note propre (crate interne). Le `CHANGELOG.md` n'est pas écrit
(assemblé à la release). **Limites acceptées par le décideur TVA (2026-12-06)** : les notes assemblées les reprennent,
sans doublon, dans un bloc « À savoir » — type 3 refusé jusqu'à l'Epic 84 (Q-5b-2) et écart entre l'impôt du XML et
celui du grand livre signalé (Q-5b-1), venus de 83-5b ; écarts de concordance de l'écriture d'ouverture et de la TVA
non codée des factures et avoirs jusqu'à l'Epic 85 (Q-3-3, Q-3-4), venus de 83-3a ; et les entrées de la partie B
de 83-4a (deux familles d'acquisitions, changement de contrat de `formBox` d'une acquisition), placées sous le ⚠️ de
tête si elles changent le contrat de l'API.

## Tâches

- [x] T0 — Étape 0 : rejouer l'inventaire du retrait (AC-9, commande) et celui de la partie B (AC-14) sur la tête de
  branche après 83-5b ; comparer à l'AC-2 ; noter tout site neuf (83-1a à 83-5b, Epic 82 fusionné ?) au Change Log
  et le traiter. Relever la liste de la dette (AC-15) et l'écrire triée au Dev Agent Record.
- [x] T1 — AC-3 : tableau des tests supprimés (35 aux quatre fichiers, plus `tva_en_chf` et les tests unitaires de
  `vat_report.rs`, recomptés), portages éventuels **d'abord**.
- [x] T2 — Retraits serveur (`kesh-report`, `kesh-api`), AC-1 et son test.
- [x] T3 — Retraits écran et catalogues, redirection (AC-4), tests Vitest ; `sitesTotal` recompté.
- [x] T4 — E2E retirés et ajustés ; captures AC-4.
- [x] T5 — Recette de montée (AC-5) et son test shell ; `docs/testing.md`.
- [x] T6 — Sites de documentation du retrait (AC-2 : `api-external.md:352`, `:415`, manuel `:455`, `:773`, README),
  commentaires ; AC-9.
- [x] T7 — Manuel utilisateur (AC-10) : table phrase → ligne de code ; encadré de l'ancien rapport retiré.
- [x] T8 — Manuel d'administration (AC-11).
- [x] T9 — `docs/api-external.md` (AC-12, AC-6).
- [x] T10 — Brochure, annexes, renvois (AC-14).
- [x] T11 — Solde (AC-15, AC-16) : un correctif par commit, test rouge avant.
- [x] T12 — Gates au dernier commit de code : nextest complète (`nextest.sh 6 final` : `kesh-report` et `kesh-api`
  perdent des tests, le décompte se vérifie aux deux bornes), `front.sh 6 final`, E2E partiel `reports*.spec.ts`,
  `invoice-write-off.spec.ts` (bloc TVA retiré, AC-2), `vat-form.spec.ts` et toute spec touchée par la partie C (`e2e.sh`), `bash scripts/tests/recette-montee.test.sh` ;
  `cargo build --workspace --all-targets` et `clippy` sans `dead_code` neuf (une aide privée devenue sans appelant
  est retirée) ; `make fr` puis AC-13 (PDF non commités).
- [x] T13 — Notes de version assemblées (AC-17).

## Dev Notes

- **Ordre** : partie A, puis B, puis C. Dans A : les portages de l'AC-3 avant toute suppression ; puis le serveur
  (compilation guide : retirer le module fait rougir chaque usage restant) ; puis l'écran. B après A : le manuel
  décrit le produit sans l'ancien rapport. C en dernier : ses correctifs peuvent toucher un passage que B vient de
  relire — B se relit alors pour ce passage.
- **Les aides d'export** de `routes/reports.rs` (`validate_format`, `build_filename`…) servent aussi aux autres
  rapports et, depuis 83-2a, au formulaire : seules les fonctions propres à l'ancien rapport partent.
- **`accountRefOf`** et les réglages de facturation de `+page.svelte` (`:195-217`) n'existaient que pour la ligne
  « Comptes au grand livre » de l'onglet TVA (Story 55-2, AC-6) : vérifier par recherche qu'aucun autre onglet ne
  les lit avant de les retirer.
- **Base de dev** : aucun changement de schéma ; la nextest complète reste obligatoire (deux crates perdent des
  binaires de test).
- **Manuel** : seul le `.tex` change ; une figure neuve **du manuel** va dans `docs/manual/fr/screenshots/` (thème
  clair) ; les captures de **recette** (AC-4) vivent hors du dépôt, sous les journaux de l'epic (`CLAUDE.md`,
  § *Recette visuelle*).
  Les phrases du manuel ne nomment ni numéro de version à venir ni date ; elles disent « depuis la release des
  Epics 81 à 83 » quand une comparaison à l'avant est utile.
- **Recouvrement avec l'Epic 82** : il écrit des lignes codées et touche le manuel de la TVA ; ses fiches parlent de
  l'ancien rapport « jusqu'à TVA-3 ». Si l'Epic 82 est fusionné dans la branche avant cette story, ses passages sont
  dans l'inventaire de l'AC-14 ; sinon la relecture conjointe se fait à l'intégration des trois epics (fichier
  d'epic, § *Fichiers communs*), et le Dev Agent Record le note.

## Choix autonomes et questions produit

- **C-2-10** (ex-83-2c) — `/reports?tab=vat` mène au décompte (`/vat`), sans traduire les dates. Alternative :
  onglet inconnu, donc onglet par défaut (silencieux). Q-2-4.
- **C-2-11** (ex-83-2c) — Les trois fichiers `vat_report_*.rs` sont supprimés entiers ; le test #392 réécrit est
  écrit à neuf par 83-3a (`vat_concordance_e2e.rs`, C-3-1) ; l'ancien texte reste lisible dans l'historique
  (`git show v0.23.0:crates/kesh-report/tests/vat_report_reconciliation.rs`). Alternative : laisser le fichier à
  83-3 (il ne compilerait plus sans `vat_report.rs`).
- **C-2-12** (ex-83-2c) — Recette de montée : sonde TVA retirée des deux côtés, sonde à sens unique sur la route
  neuve. Alternative : comparer l'ancien rapport d'avant au formulaire d'après (grandeurs différentes : écart
  permanent). Q-2-5.
- **C-2-14** (ex-83-2c) — Les douze clés `reports-vat*` et `reports-filename-vat` sont retirées des quatre
  catalogues (aucune n'est réemployée : le décompte a ses clés `vat-form-*`). *(Complété à la validation P2 : une
  treizième, `reports-nav-vat-accounts`, lue par le seul `VatReportView`, part avec elles — AC-2.)*
- **C-6-1** — Trois parties dans une story, dans l'ordre retrait, manuel, solde ; une seule dérogation de modules
  (les six de l'ex-83-2c). Alternative : garder 83-2c à part (onze stories, au-delà de la borne). Réversible tant
  que rien n'est développé.
- **C-6-2** — La liste de la dette se fixe au T0 du développement par une règle écrite (AC-15), non à la fiche :
  les revues de 83-1a à 83-5b n'ont pas encore eu lieu. Alternative : liste nominative à la fiche (vide aujourd'hui).
- **C-6-3** — Les issues peu coûteuses (AC-16) comptent à part du plafond de dette et ne s'ajoutent que sur liste du
  mainteneur ; l'issue de dette ouverte par l'AC-3 ne compte pas au plafond. Alternative : tout sous un seul
  plafond de trois (la dette de l'epic serait évincée par des issues anciennes).
- **C-6-4** — Les phrases du manuel disent « depuis la release des Epics 81 à 83 », non un numéro (acquis au tag
  seulement). Réversible à la release.
- **C-6-5** (validation P1) — Le scénario `S3g` du test de la recette, qui ne perturbait que la réponse de
  `/reports/vat`, est reporté sur la réponse d'une facture client de l'empreinte `api` ; `S10` est retiré avec le
  contrôle de non-vacuité du rapport. Alternative : retirer `S3g` (l'écart « document de plus » ne serait plus
  prouvé). Sans effet sur le produit ; réversible.
- **C-6-6** (validation P1) — Dans la règle de tri du solde (AC-15), `P1` passe en tête ; un `P1` au-delà du plafond
  est nommé (Dev Agent Record, rétrospective), non soldé d'office. Alternative : un `P1` hors plafond (le plafond est
  une décision du mainteneur, que la fiche ne lève pas). Question au mainteneur si le cas se présente.
- **C-6-7** (validation P2) — « Route absente » ne vaut pas `404` sur une installation qui sert le frontend : le repli
  du routeur (`lib.rs:1763`) rend la page de l'application en `200`. Le routeur n'est pas modifié (hors périmètre ;
  toutes les routes absentes de l'API se comportent ainsi) : le test de l'AC-1 se joue aux deux montages, la sonde de
  la recette (AC-5) lit le corps JSON, la note de rupture (AC-6) et les notes de version le disent. Alternative :
  faire rendre `404 JSON` à toute route `/api/` absente (changement de routeur ; non retenu ici, il toucherait toutes
  les routes). Sans effet sur les livres ; réversible. *(Précisé à la validation P3 : le point non traité **s'ouvre en
  issue** au développement — « on trace toujours » —, sauf si une issue ouverte le porte déjà, nommée alors au Dev
  Agent Record ; hors plafond de l'AC-15, comme celle de l'AC-3.)*
- **Q-2-4** (ex-83-2c) — Faut-il garder la redirection de `/reports?tab=vat` au-delà de cette release ?
- **Q-2-5** (ex-83-2c) — La recette de montée perd sa seule sonde « lecteur filtré par type de ligne de facture » :
  acceptable, puisque plus aucun rapport ne filtre ainsi ?
- **Q-6-1** — Le mainteneur veut-il donner une liste d'issues peu coûteuses des modules touchés (AC-16) ? Suivi :
  aucune.

## Dépendances

| Story | Attendu |
|---|---|
| 83-1a, 83-1b | routes `…/vat-periods/…` (sondes de l'AC-1, de l'AC-5) ; `EXIGENCES_FORMULAIRE_TVA` (83-1b l'écrit « sous un nom neuf » de l'exigence d'`EXIGENCES_TVA` : s'il en est l'alias, cette story le rebranche sur `LIVRES`, AC-2) ; listes closes (`MotifFormulaireIndisponible::ALL`, codes d'avertissement) pour l'AC-10 ; phrase de `api-external.md` à transformer (AC-6) |
| 83-2a | export `…/form/export` (correspondance de l'AC-6) ; les aides d'export partagées ; nom de fichier et langue du PDF (AC-10) |
| 83-2b | l'écran `/vat` (cible de la redirection) ; le § `sec:decompte-tva` réécrit (AC-10 l'achève) |
| 83-3a, 83-3b | le successeur de `credit_note_excludes_vat_from_report` ; la concordance, ses genres d'écart et sa section d'écran (AC-10, AC-12) ; 83-3a, développée **avant** cette story (toutes les autres le sont), retire seulement cette fonction (fiche 83-3a, « L'ancien test ») et la partie A supprime le reste du fichier |
| 83-4a | corrections 410/415/420, part non déductible, avertissements neufs (AC-10, AC-12) |
| 83-5b | la route XML, ses refus et le bouton de l'écran (AC-6, AC-10, AC-12) |
| toutes | leurs Change Logs et rapports de revue (source de l'AC-15) ; leurs notes de version (AC-17) |

## Notes de version

- ⚠️ **En tête — changement de contrat de l'API** : `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export`
  **n'existent plus** (route absente : `404`, ou, là où Kesh sert l'application, la page de l'application — lire le
  corps, non le seul code d'état). Le décompte se lit par `GET /api/v1/vat-periods/{year}` (périodes de l'année),
  `GET /api/v1/vat-periods/{year}/{period}/form` (le formulaire, chiffre par chiffre, et les lignes comptées),
  s'exporte par `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv`, se contrôle par
  `…/concordance` et se télécharge au format XML de l'AFC par `…/xml`, fichier à importer au portail de l'AFC
  (chemins exacts : `docs/api-external.md`). Il n'y a ni
  période de transition ni `/api/v2`. L'ancien rapport calculait la TVA due depuis les factures validées : il ne se
  reproduisait pas depuis le grand livre (#390) et perdait les avoirs d'une période déjà passée (#391).
- ⚠️ **Changement de contrat de l'API (83-4a)** — Un code d'acquisition porte désormais un chiffre (`formBox`),
  **obligatoire** : 400 ou 405, le chiffre de sa déduction (un `formBox` 383 est refusé, `FormBoxNotAllowed`) ;
  `atDate.formBox` reste le chiffre de la dette. `GET /api/v1/vat-codes/proposal` rend `acquisitionCodeId` ;
  `POST /api/v1/vat-codes/swiss-set` rend `codesRetired`.
- **Retiré** — L'onglet *Rapports* → *TVA* ; une ancienne adresse `/reports?tab=vat` mène au décompte.
- **Ajouté (83-1)** — Le formulaire de décompte de TVA (méthode effective) se calcule depuis les lignes codées du
  grand livre : `GET /api/v1/vat-periods/{year}` (périodes de l'année selon sa périodicité) et
  `GET /api/v1/vat-periods/{year}/{period}/form` (chiffres 200 à 910, ventes et acquisitions par taux, impôt dû ou
  avoir, et, pour chaque chiffre, les lignes comptées). Une diminution de contre-prestation compte dans la période de
  son écriture ; une écriture compte quelle que soit sa provenance (#390, #391, #1605).
- **Ajouté (83-2)** — L'écran *Mensuel* → *Décompte TVA* : le formulaire de l'AFC (méthode effective) d'une période,
  ses chiffres et leurs libellés, la mention « provisoire » d'une période en cours, les avertissements, et, pour
  chaque chiffre, les lignes du grand livre qui le font, chacune avec un lien vers son écriture ; PDF au format du
  formulaire, dans la langue de la société, et CSV des lignes comptées chiffre par chiffre.
- **Ajouté (83-3a)** — La concordance de la TVA : `GET /api/v1/vat-periods/{year}/{period}/concordance` compare
  l'impôt du formulaire au mouvement complet des comptes de TVA due et d'impôt préalable, et liste chaque ligne
  d'écriture qui explique la différence : TVA sans code sur un compte de TVA, TVA comptée hors d'un compte de TVA ou
  sur le compte de l'autre côté, ligne codée que le formulaire ne compte pas, TVA qui s'écarte de base × taux. La
  différence est toujours égale à la somme des écarts listés. Un avoir y est vu comme toute autre écriture (#392).
- **Ajouté (83-3b)** — L'écran du décompte de TVA montre la **concordance** de la période : le formulaire en regard
  des comptes de TVA due et d'impôt préalable, et la liste des écritures qui expliquent la différence, avec un lien
  vers chacune (#392).
- **Ajouté (83-3b, 83-4a)** — Le formulaire, l'écran et le PDF du décompte de TVA listent les corrections de
  l'impôt préalable (410, 415, 420) écriture par écriture, avec leur motif, le libellé de l'écriture ; pour chaque
  code d'achat partiellement déductible, ils montrent à titre d'information la base, la part déductible et la part
  non déductible attendues, et l'impôt préalable effectivement déduit ; ils avertissent quand l'impôt préalable
  déduit dépasse la part déductible (part non déductible non scindée), et quand un chiffre de correction est négatif
  sur la période. Aucun chiffre du formulaire ne change (#393, en partie).
- **Modifié (83-4a)** — L'impôt sur les acquisitions a deux familles de codes dans le jeu suisse, comme l'impôt
  préalable : `APSETRM` et `APSETRMRED` (impôt préalable déduit sur charges, chiffre 400), `APSETRI` et `APSETRIRED`
  (déduit sur investissements, chiffre 405) ; elles remplacent `APSETR` et `APSETRRED`. La dette reste au chiffre 382
  ou 383 selon la date. Le formulaire porte la déduction au 400 ou au 405 selon le code. Kesh propose la famille qui
  correspond au code par défaut du compte (charges ou investissements). Le jeu compte vingt-neuf codes.
- **Modifié (83-4a)** — Au formulaire de TVA, une vente dont la TVA correspond à un **ancien taux** va au chiffre de
  l'ancien taux (302, 312, 342), qu'elle soit au crédit (vente) ou au débit (diminution), et non au chiffre du taux
  de la date.
- **Ajouté (83-4a)** — Le formulaire de TVA **signale, sans bloquer**, une vente datée d'après un changement de taux
  mais saisie à l'ancien taux, et une ligne datée d'avant un changement mais saisie au nouveau taux
  (`VAT_FORM_RATE_OF_OTHER_PERIOD`). Une contre-passation n'est jamais signalée : elle reprend à dessein le taux de
  l'écriture qu'elle annule ; la diminution d'une vente ancienne à son taux non plus.
- **Ajouté (83-5b)** — Le décompte de TVA se télécharge au format XML que le portail de l'AFC importe (eCH-0217
  2.0.0) : `GET /api/v1/vat-periods/{year}/{period}/xml` et bouton *XML* de l'écran du décompte. Le fichier se
  remplit depuis le formulaire tiré du grand livre ; Kesh refuse un formulaire qui laisse des lignes non comptées,
  réunit tous les refus de l'AFC qu'il sait contrôler (TVA-0005 à TVA-0007, chiffre de contrôle de l'UID) et dit les
  avertissements (période inhabituelle, ligne 383 unique, écart entre l'impôt du grand livre et celui du fichier,
  période en cours). Décompte rectificatif (type 2) servi.
- **Corrigé (83-6, solde)** — À l'écran du décompte, un export PDF ou CSV encore en cours ne grise plus les boutons
  d'export de la période choisie entre-temps.
- **Corrigé (83-6, solde)** — PDF du décompte : le deux-points s'écrit collé au mot, sur les lignes *Numéro TVA*,
  *Établi le* et *Période* du PDF du décompte, comme le reste du formulaire.
- **Documentation (83-6, solde)** — Le manuel dit ce que le décompte de TVA ne lit pas (lignes sans code, autre
  juridiction, TVA différée, jours non inscrits, documents non codés, méthodes et mode non servis) (#1692).
- **À savoir** —
  - Seules les lignes **codées** comptent. Jusqu'aux documents codés (Epic 85), une vente facturée, un avoir ou un
    solde n'entrent au formulaire qu'une fois leur écriture recodée ; d'ici là, leur TVA — et la TVA reportée par
    l'écriture d'ouverture — apparaissent à la concordance comme « TVA sans code sur un compte de TVA » : ces écarts
    ne sont pas des erreurs (limite acceptée par le décideur TVA, 2026-12-06).
  - Le formulaire n'est servi qu'en méthode effective et en contre-prestations convenues ; une année non réglée, non
    assujettie, en TDFN, en taux forfaitaire ou en contre-prestations reçues est refusée par
    `409 VAT_FORM_UNAVAILABLE`, qui en dit la raison.
  - La part déductible d'un code d'achat est celle du code **aujourd'hui** : la changer modifie l'information de la
    part non déductible et fait apparaître des écarts base × taux sur les périodes passées, jamais leurs chiffres.
    Les factures fournisseur déduisent encore la TVA en entier jusqu'aux documents codés ; Kesh ne calcule pas les
    corrections de la double affectation, de la part privée ou des subventions : l'écriture codée 410, 415 ou 420 se
    passe à la main, avec son motif en libellé.
  - Le décompte de concordance annuelle (type 3) est refusé jusqu'aux décomptes déposés (Epic 84) ; quand l'impôt
    calculé par le fichier XML (base × taux) diffère de celui du grand livre, Kesh le signale par un avertissement,
    sans refuser le fichier ni proposer d'écriture d'ajustement : l'écart se lit et se corrige à la concordance
    (limites acceptées par le décideur TVA, 2026-12-06).
  - Le portail de l'AFC affiche à l'import un avertissement d'écart sur le chiffre 500 ou 510 : il est connu et
    faux ; le manuel l'explique.
  - Une installation qui portait les anciens codes `APSETR` ou `APSETRRED` (versions de développement) les voit
    désactivés par *Installer le jeu suisse*, leurs écritures intactes et déduites au 400 comme avant.

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif, 2026-12-08.

### Debug Log References

Journaux hors dépôt : `kesh-gate-logs/epic-tva/epic-83/e836/` (`rouge-*`, `vert-*`, `vitest-*`, `recette-test-*`,
`final*`, `e2e-final*`).

### Étape 0 (T0)

- **Base** : `epic/tva-3-xml` à `6c848c3b8` (83-1a à 83-4a, 83-3a, 83-3b fusionnées ; 83-5b en revue ailleurs).
- **Change Log de la fiche, renvois « à l'étape 0 »** : la fiche n'en porte aucun sous cette forme ; les vérifications
  qu'elle demande « à l'étape 0 » ont été faites : `grep -rn credit_note_excludes_vat_from_report crates/` ne rend plus
  que des commentaires (le test est retiré par 83-3a ; son successeur est `vat_concordance_e2e.rs:258`) ;
  `grep -rn "parse_write_off_vat\|write_off_vat" crates --include=*.rs` : seul lecteur de production de
  `parse_write_off_vat`, `vat_report.rs:317` — la colonne n'a plus de lecteur de rapport après le retrait (issue
  ci-dessous) ; `format_rate` garde ses appelants (`pdf/vat_form.rs:38`, `:252`, `:693`, `:700`) : gardé.
- **Inventaire AC-9 rejoué** sur la base : seuls les sites de l'AC-2, plus un **site neuf** :
  `crates/kesh-api/tests/vat_concordance_e2e.rs:7` et `:259` (commentaires de 83-3a qui nomment
  `vat_report_reconciliation.rs`, le fichier retiré) — réécrits sans le chemin.
- **Tests supprimés recomptés** (`grep -cE "#\[(sqlx::)?test|#\[tokio::test"`) : `vat_report_reconciliation.rs` 11,
  `vat_report_recoverable.rs` 7, `vat_report_write_off.rs` 7, `vat_report_e2e.rs` 10 (= 35), plus `tva_en_chf` (1) et
  les 6 tests unitaires de `vat_report.rs`.
- **Reprises croisées** (`reprises-croisees.md`) appliquées à cette story :
  - « 83-6 AC-5 : ajouter les trois codes `KESH_*` et les douze `FindingCode` » → partie B (AC-10), après la fusion de
    83-5b.
  - « 83-1b : notes de version, la rupture … écrite par 83-2 → 83-6 » → AC-17, l'entrée ⚠️ de tête est celle de
    cette fiche.
  - « 83-1b:409 : 83-2c → 83-6, partie A » → sans action ici (fiche 83-1b, renvoi historique).
  - « Décisions du décideur TVA (Q-5b-1/2, Q-3-3/4) » → bloc « À savoir » des notes assemblées (AC-17).
  - « 83-6 (revue P2 de 83-4a, L3) », « 83-6 (revue P1 de 83-3a, LOW-3) », « 83-6 (revue P2 de 83-3b, L1) » →
    candidats du solde, triés ci-dessous (AC-15).
  - Points « fin d'epic » (fusion de l'Epic 82, `onRetryAccounts`, recomptes) : non traités ici (orchestrateur).
- **Epic 82** : non fusionné dans la branche ; la relecture conjointe des passages TVA se fait à l'intégration (fichier
  d'epic, § *Fichiers communs*).

### AC-15 — La dette de l'epic, triée (écrite au T0)

Source : `issues-a-ouvrir.md` (1 à 7), `reprises-croisees.md` (lignes « 83-6 »), rapports de revue `83-*-review-p*.md`.
Règle : modules hors des six exclus ; bug avant test/dette/doc ; priorité ; coût.

| Candidat | Nature, priorité | Module | Sort |
|---|---|---|---|
| Export en vol qui grise les boutons de la période suivante (83-2b P3-L2, `issues-a-ouvrir` 7) | bug, P4 | frontend | **retenu (1)** |
| Deux-points du PDF, lignes UID et date (83-3b P2 L1) | bug cosmétique, P4 | kesh-report | **retenu (2)** |
| Test « taux postérieur, base au débit » de `VAT_FORM_RATE_OF_OTHER_PERIOD` (83-4a P2 L3) | test manquant, P3 | kesh-api (par HTTP) | **retenu (3)** |
| CSV du formulaire sans catégorie (83-2a LOW-2, `issues-a-ouvrir` 1) | bug, P3 | kesh-core (`Contribution`) | écarté : module hors des six |
| Concordance en 500 sur une ligne d'une autre société (83-3a LOW-1, `issues-a-ouvrir` 6) | bug, P3 | kesh-core, kesh-db | écarté : modules hors des six |
| Ancien code d'acquisition de développement proposé (83-4a, `issues-a-ouvrir` 5) | bug, P4 | kesh-db | écarté : module hors des six |
| Cas `VatRecoverableDeferred` du test pur de la concordance (83-3a P1 LOW-3) | test, P3 | kesh-core | écarté : module hors des six |
| Libellés dynamiques du PDF hors cp1252 (83-2a LOW-5, `issues-a-ouvrir` 2) | P3 | kesh-report | écarté : prolonge #943, antérieure à l'epic |
| `span.enter()` à travers `.await` (83-2a LOW-10, `issues-a-ouvrir` 3) | dette, P3 | kesh-api | écarté : au-delà du plafond |
| Montage e2e commun (`issues-a-ouvrir` 4) | dette, P3 | kesh-api | écarté : au-delà du plafond |

Aucun `P1`. Les écartés restent à ouvrir en issue par l'orchestrateur (texte dans `issues-a-ouvrir.md`).

**Révisé le 2026-12-08 (décision du mainteneur, C-6-15)** : #1692 (P3, manuel) et #1849 (P4, dialogue de
l'assistant TVA, traitée par l'orchestrateur après la fusion de l'Epic 82) entrent **dans** le plafond de trois. Le
solde de 83-6 est donc : **#1692** (partie B, paragraphe « Ce que le décompte ne lit pas », `ed41aa3a5`) et
**l'export en vol** (`a114232ac`, test rouge constaté : `vitest-rouge-c7.log`, « expected true to be false »). Le
deux-points du PDF (`e16aba1c4`, test rouge constaté : `rouge-pdf-deuxpoints.log`) et le test « taux postérieur,
base au débit » (`9a9b254fc`, vert d'emblée, aucune mutation jouée) sont **retirés** par les commits de retour
`02466b38f` et `a84f0d480` et passent aux issues à ouvrir (ci-dessous).

*(Annoté le 2026-12-08, revue de code P1 — état final : ces deux correctifs sont **rétablis** (`6239495cd`, `eaa3d6079`,
C-6-16), car un LOW du périmètre se corrige dans la story (règle du 27.11) ; le solde compte donc **quatre**
correctifs — #1692, l'export en vol, le deux-points du PDF, le test « taux postérieur, base au débit » — et le plafond
de trois est dépassé de deux (C-6-16). S'y ajoute, à la même règle, le LOW-3 de la 83-3a (test pur de la concordance
rendu vrai d'avance par son montage, cas `VatRecoverableDeferred` manquant), corrigé par la remédiation P1, qui en
tire aussi le deux-points de la ligne « Période » du PDF du décompte, le texte du dialogue de rapprochement et
quelques LOW du manuel.)*

### AC-3 — Les tests supprimés, et ce qui survit

| Fichier | Test | Prouvait | Sort |
|---|---|---|---|
| `vat_report_reconciliation.rs` | `reconciliation_nominal_delta_zero`, `_unaffected_by_multi_account_ventilation`, `_manual_edit_detected`, `_isolates_non_invoice_entries`, `_payable_account_null`, `_scoped_by_company`, `_threshold_one_centime`, `_preserves_existing_totals`, `_rendered_in_csv`, `_negative_delta_detected` (10) | l'écart « réconciliation » de l'ancien rapport (TVA dérivée des factures contre le compte de TVA due) | seulement l'ancien rapport : supprimés ; le rapprochement du décompte et des comptes de TVA est la concordance (83-3a, `vat_concordance_e2e.rs`) |
| idem | `vat_report_ignores_unpriced_lines` (#1242) | un fait des factures (ligne sans prix) | sans objet : le formulaire ne lit pas les factures |
| `vat_report_recoverable.rs` | les 7 `recoverable_*` | la TVA récupérable de l'ancien rapport (solde du compte d'impôt préalable) | seulement l'ancien rapport : l'impôt préalable du décompte est aux chiffres 400/405 (`vat_form_e2e.rs`) |
| `vat_report_write_off.rs` | `a_discount_in_the_period_is_subtracted_per_rate`, `write_offs_of_several_invoices_merge_per_rate`, `a_write_off_of_an_earlier_invoice_keeps_the_delta_null`, `out_of_period_bank_fees_and_other_companies_are_ignored`, `a_cancelled_write_off_disappears` | la section des soldes de l'ancien rapport (ventilation figée relue) | seulement l'ancien rapport |
| idem | `s631_ac3_a_cancelled_discount_is_reversed_in_its_own_period` | **aussi** un fait du grand livre : la contre-passation d'un solde annulé est datée du solde | porté : successeur `jour_suisse_nuit_e2e.rs::s631_ac3_un_escompte_se_contre_passe_tva_comprise_dans_sa_periode` (relu : inverse datée du solde, dans son exercice, ligne de TVA nettée à zéro) |
| idem | `a_malformed_breakdown_is_an_error` | **aussi** le contrôle de forme de `write_off_vat` | survit au niveau de l'analyseur (`invoice_settlements.rs`, tests unitaires de `parse_write_off_vat`) ; l'appelant de production disparaît (issue de dette) ; `ReportError::CorruptData` reste (lu par `documents.rs:76`, test `report_corrupt_data_maps_to_500_without_leak`) |
| `vat_report_e2e.rs` | les 10 `vat_report_*` (401, agrégat par taux, arrondi par ligne, taux nul, export PDF, export CSV, annulées exclues, format invalide, période hors exercice, multi-société) | les routes et le calcul de l'ancien rapport | seulement l'ancien rapport ; les mêmes faits du décompte sont aux e2e de 83-1b/83-2a (`vat_form_e2e.rs`, `vat_form_export_e2e.rs`) |
| `rapports_chf_seulement.rs` | `tva_en_chf` | l'ancien rapport en CHF | seulement l'ancien rapport (le formulaire lit les montants CHF des lignes, 83-1a) |
| `vat_report.rs` (unitaires) | `rounding_per_line_not_global`, `sorted_by_rate_ascending_and_totals`, `balance_equals_due_when_recoverable_zero`, `category_is_none_in_11_2`, `exempt_zero_rate_row_present`, `generate_sql_is_line_granular_and_validated_only` | l'ancien calcul | seulement l'ancien calcul |

### Completion Notes List

**Commits** (de `6c848c3b8`) : `2e3477fbe` partie A (tests rouges puis code) ; `a114232ac` solde, export en vol ;
`e16aba1c4`, `9a9b254fc` solde retiré ensuite *(annoté le 2026-12-08 : rétabli par `eaa3d6079` et `6239495cd`, C-6-16 ; voir AC-15)* ; `d8849f8b2` docs du retrait ; `06325de51` fusion de
`epic/tva-3-xml` (83-5b, `c66827d75`) ; `e217bd71b` partie B ; `a84f0d480`, `02466b38f` retours (C-6-15) ;
`ed41aa3a5` #1692. **Dernier commit de code : `02466b38f`** (les suivants ne touchent que le manuel, le registre et
cette fiche) ; gates finaux à `ed41aa3a5` (`final-head.txt`).

*(Annoté le 2026-12-08, revue de code P1 — état final. **Dernier commit de code : `9dc5f7271`** (remédiation P1 :
`05ed3d567`, `9dc5f7271`). Gates réellement exécutés à ce commit (journaux `e836/`, étiquettes `final2`, `final2b`,
`clippy-final2`, `e2e-final2`) : fmt vert ; clippy du workspace `-D warnings` vert (`clippy-final2.log`) ; **nextest
complète, profil ci : 7994 passés, 26 ignorés** (`final2b.log`, base remise à zéro ; la première exécution, `final2.log`,
à `05ed3d567`, avait rougi quatre tests d'export figés par la NFR-46-1 — le deux-points commun —, corrigé à
`9dc5f7271`) ; **gate frontend** (`final2/`, à `05ed3d567`, le frontend n'ayant pas changé depuis) : check,
lint-i18n-ownership, test:unit **7554 tests, 431 fichiers**, build verts ; **E2E partiel : 47 passés** (douze `reports-*`,
`invoice-write-off`, `vat-form`, `reconciliation-cancel`). Ces chiffres remplacent ceux de `ed41aa3a5` ci-dessous.)*

**Rouges constatés avant le code** : AC-1 (`rouge-ac1.log` : « (a) session /api/v1/reports/vat … left: 200 right:
404 ») ; AC-4 (`vitest-rouge-ac4.log` : deux cas `tab=vat` rouges, `tab=journals` vert) ; AC-5 (`recette-test-rouge.log` :
le script de la base échoue contre le faux serveur sans `/reports/vat`, « rapport TVA sans chiffre d'affaires ») ;
solde export en vol (`vitest-rouge-c7.log`).

**Gates réellement exécutés** (journaux `kesh-gate-logs/epic-tva/epic-83/e836/`) :
- `cargo fmt --all -- --check` vert ; clippy workspace `-D warnings` vert avant (`clippy-a.log`) et après la fusion
  (`clippy-fusion.log`, à `06325de51`, avant les deux retours, qui ne rétablissent que du code déjà passé à clippy).
- nextest ciblée (`cible-a.log`) : 528 passés, 1 ignoré.
- **nextest complète, profil ci, à `ed41aa3a5`** (`final.log`) : **7993 passés, 26 ignorés** (6 lents), base remise à
  zéro par `nextest.sh`.
- **gate frontend** (`final/`) : check, lint-i18n-ownership, test:unit (**7554 tests, 431 fichiers**), build verts.
- **E2E partiel** (`e2e-final/`) : `reports.spec.ts`, `reports-navigation.spec.ts`, `reports-currency.spec.ts`,
  `invoice-write-off.spec.ts`, `vat-form.spec.ts` — **31 passés** ; complément des sept autres `reports-*.spec.ts`
  (`e2e-final-2/`) — **11 passés**, aucun échec.
- `bash scripts/tests/recette-montee.test.sh` vert (`recette-test-final.log`) ; scénarios **45 → 48** (`grep -c
  '^scenario '` : −1 `S10 rapport TVA vide`, +4 `S19a`–`S19d`) ; `S3g` reporté sur la réponse d'une facture
  (C-6-5), `S3a` renommé.
- `make fr` (`make-fr.log`) : trois PDF, `grep -c undefined fr/*.log` = **0 / 0 / 0** ; PDF aplati du manuel
  utilisateur : « Mensuel → Décompte TVA » 1, « l’année n’est pas réglée » 1, « taux d’une autre période » 1,
  « Concordance avec les comptes de TVA » 1, « eCH-0217 » 2, « Les motifs du compte rendu » 1, « Rapports → TVA » 0,
  « Alerte d'écart » 0. PDF restaurés après la génération : `git diff --name-only 6c848c3b8..HEAD -- '*.pdf'` vide.
- Captures (thème clair) : `e836/captures/01-rapports-sans-onglet-tva.png` (huit onglets),
  `02-ancienne-adresse-menee-au-decompte.png` (la page `/vat` après `/reports?tab=vat…`).

**AC-9, au dernier commit** (sorties) — première commande : `docs/testing.md:706`, `docs/api-external.md` (note de
rupture), `crates/kesh-api/tests/ancienne_route_tva_e2e.rs` (test de l'AC-1), `scripts/recette-montee.sh:472` et
`scripts/tests/recette-montee.test.sh:199`, `:242` (commentaires datés), `frontend/src/lib/shared/i18n-keys.test.ts:467`,
`:1291` (récits historiques admis) — rien d'autre. Deuxième (slug) : `GeneralLedgerView.svelte` (colonne *TVA* du
grand livre), la redirection de `+page.svelte` et ses tests, `reports.spec.ts` (E2E de la redirection),
`reports-url.test.ts:120` (assertion que `vat` n'est **pas** un onglet). Troisième : vide. Quatrième
(`rapport (de |par )?TVA`) : vide.

**AC-12** — `grep -n "vat-periods" crates/kesh-api/src/lib.rs` : `:1376` `/{year}`, `:1380` `/form`, `:1386`
`/concordance`, `:1392` `/form/export`, `:1398` `/xml` ; chacune a sa sous-section dans la note ¹ᵉ de
`api-external.md` (écrites par 83-1b à 83-5b, relues : ordre des refus, codes, champs, trace), la ligne du § 7,
les codes du § 10 (`VAT_FORM_UNAVAILABLE` complété de la route XML) ; exemples `curl` des cinq routes ajoutés ;
note de rupture (AC-6).

**AC-10, table phrase → code** (relues contre la tête de branche ; verdicts) :
| Phrase du § | Code lu | Verdict |
|---|---|---|
| accès *Mensuel* → *Décompte TVA*, tous rôles | `routes/(app)/vat/+page.svelte`, `EXIGENCES_FORMULAIRE_TVA` (`services/rapports.rs:173`) | juste |
| ancienne adresse menée au décompte | `+page.svelte` des Rapports (effet de l'adresse, `goto('/vat', { replaceState: true })`) | ajoutée |
| lignes codées, juridiction suisse, période, jours inscrits | `kesh-core/src/accounting/vat_form.rs:972-985` (rôles différés et hors période écartés), lecture `CH` de 83-1b | juste |
| documents non codés, recodage | `invoice_settlements_write.rs`, `credit_notes.rs` (lignes sans `vat`) | ajoutée |
| bases et impôts sommés à part, 235, chiffre daté | `vat_form.rs` (`TableParTaux`, `chiffre_du_code`, `version_a_la_date`) | ajoutée |
| « Ce que le décompte ne lit pas » (#1692) | `vat_form.rs:974` (différés), `ForeignLineIgnored`, `LineOutsideRegistration`, `MotifFormulaireIndisponible::ALL` | ajoutée |
| quatre refus et leur geste | `MotifFormulaireIndisponible::ALL` (`vat_form.rs:342`, quatre) | juste, geste ajouté |
| neuf avertissements (bloquants / non) | `CodeAvertissementFormulaire::ALL` (`vat_form.rs:608`, neuf) | juste (inventaire : chacun nommé) |
| détail, lien, lignes non comptées | 83-2b, `VatFormBoxDetail.svelte`, `VatFormUncounted.svelte` | juste |
| PDF (langue de la comptabilité), CSV | `routes/vat_periods.rs` (`load_pdf_context`), `csv.rs::render_vat_form_csv` | juste |
| concordance, cinq genres, ce qu'elle ne lit pas | `GenreEcartConcordance::ALL` (83-3a) | juste |
| 410/415/420, part non déductible | 83-4a, 83-3b | juste |
| XML : bouton, types, refus, 383, 500/510, compte rendu | `services/vat_xml.rs`, `routes/vat_periods.rs`, `VatFormXmlExport.svelte` | juste (83-5b) ; motifs ajoutés : trois `KESH_*`, douze `FindingCode` (`kesh-vat/src/checks.rs:159`), deux `VAT_XML_*` d'avertissement ; ordre Kesh puis AFC |
| ce que Kesh ne fait pas encore | `MotifFormulaireIndisponible::{MethodNotServed, ConsiderationNotServed}` ; aucun décompte déposé | complétée (TDFN, forfaitaires, reçues) |

**AC-11, manuel d'administration** : `premier-demarrage.tex:518` (liste générique `report.generated` /
`report.exported`) relu, juste ; `securite.tex:106` (compteurs des routes **mutantes** : le retrait ne retire que
des `GET`) relu, juste ; passage des clés d'API : n'énumère pas les ressources, rien ajouté ; `le-serveur-mcp.tex:182`
réécrit (le décompte, sa concordance et son XML ne sont pas servis) ; `conformite-legale-suisse.tex:57`, `:67`, `:85`
réécrits (décompte du grand livre, concordance, XML à importer, ce que la concordance ne fait pas) ; aucune variable
d'environnement neuve.

**AC-14, renvois** : brochure `:409`, `:411`, `:489` réécrits ; `annexes.tex:133` réécrit (`:118` historique, laissé) ;
`rapports-comptables.tex:4`, `:12`, `:35` (TVA retirée du bandeau des Rapports), `:355` (« concordance du décompte
TVA »), `:455`, `:765`, `:787` ; `facturation.tex:824`, `:1066` réécrits (écritures non codées : décompte après
recodage, concordance d'ici là) ; `reconciliation-bancaire.tex:144` réécrit ; `ecritures-comptables.tex:73` au
présent ; `:283`, `:338`, `factures-fournisseurs-et-paiements.tex:490`, `:563`, `:564`, `reconciliation-bancaire.tex:307`,
`:310`, `securite.tex:120`, `facturation.tex:1032` (décompte déposé, verrou) relus, justes ; `mise-a-jour-de-kesh.tex:197`
historique. Aucun manuel DE, IT ou EN n'existe (`docs/manual/{de,en,it}/` : un `README.md`).

**Écarts à la fiche** : (1) le commentaire d'en-tête des clés `reports-vat*` existait dans les quatre catalogues
(C-6-14) ; (2) un site neuf à l'inventaire (`vat_concordance_e2e.rs`, commentaires) ; (3) l'écriture d'impôt
préalable de `rapports_chf_seulement.rs` retirée (ne servait qu'à `tva_en_chf`) ; celle de `services_motif.rs` gardée
(peuple les journaux) ; (4) le solde refait à la décision du mainteneur (C-6-15) ; (5) `EXIGENCE_IDENTITE_SOCIETE` :
« dix routes d'export », XML compris, après la fusion.

**Issues à ouvrir** (par l'orchestrateur ; textes proposés) :
1. *[dette, P3, technical-debt]* « Commentaires périmés sur l'ancien rapport de TVA par taux hors de kesh-api et
   kesh-report, et colonne `invoice_settlements.write_off_vat` sans lecteur de rapport » — `kesh-core/src/accounting/vat.rs:160`,
   `kesh-db/src/entities/invoice_settlement.rs:51`, `kesh-db/src/repositories/vat_rates.rs:249`, `:632`,
   `journal_entries.rs:2661` nomment l'ancien rapport ; `parse_write_off_vat` n'a plus d'appelant de production
   (son seul lecteur était `vat_report.rs`, retiré par 83-6) : la ventilation figée reste écrite et exportée, plus lue.
2. *[enhancement ou bug, P3]* « Une route `/api/` absente rend la page de l'application en `200 text/html` là où Kesh
   sert le frontend » — repli du routeur (`service_statique`, `lib.rs`) : un client d'une route retirée ou mal
   écrite reçoit `200` ; proposer `404` JSON pour tout chemin `/api/` non monté (change toutes les routes absentes ;
   C-6-7).
3. *(retirée le 2026-12-08 : le deux-points du PDF est rétabli dans la story, `eaa3d6079`, C-6-16.)*
4. *(retirée le 2026-12-08 : le test « taux postérieur, base au débit » est rétabli dans la story, `6239495cd`, C-6-16.)*
5. *(retirée le 2026-12-08 : le LOW-3 de la 83-3a est un LOW du périmètre de l'epic, corrigé dans la story par la
   revue de code P1 ; C-6-16.)*
6. Les écartés de `issues-a-ouvrir.md` (1 à 6) tels qu'écrits ; le 7 est soldé ici.

**Questions produit** : Q-2-4 (garder la redirection au-delà de la release ?) et Q-2-5 (perte de la sonde « lecteur
filtré par type de ligne ») restent ouvertes ; suivi : redirection gardée, sonde retirée.

### File List

Ajouté : `crates/kesh-api/tests/ancienne_route_tva_e2e.rs`.
Supprimés : `crates/kesh-report/src/vat_report.rs`, `crates/kesh-report/tests/vat_report_reconciliation.rs`,
`vat_report_recoverable.rs`, `vat_report_write_off.rs`, `crates/kesh-api/tests/vat_report_e2e.rs`,
`frontend/src/lib/features/reports/VatReportView.svelte`, `VatReportView.test.ts`.
Modifiés : `crates/kesh-api/src/lib.rs`, `src/routes/reports.rs`, `src/services/rapports.rs`,
`tests/services_motif.rs`, `tests/reports_e2e.rs`, `tests/vat_concordance_e2e.rs`, `tests/period_lock_e2e.rs` ;
`crates/kesh-report/src/lib.rs`, `src/pdf.rs`, `src/csv.rs`, `tests/rapports_chf_seulement.rs` ;
`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `frontend/src/routes/(app)/reports/+page.svelte`,
`reports-page.test.ts`, `reports-page-55-2.test.ts`, `reports-page-url.test.ts` ;
`frontend/src/lib/features/reports/reports-url.ts`, `reports-url.test.ts`, `reports.api.ts`,
`reports.api.groupes.test.ts`, `reports.types.ts` ; `frontend/src/lib/features/reconciliation/CancelReconciliationDialog.svelte` ;
`frontend/src/lib/features/vat-form/VatFormScreen.svelte`, `VatFormScreen.test.ts` ;
`frontend/src/lib/shared/i18n-keys.test.ts` ; `frontend/tests/e2e/reports.spec.ts`, `reports-navigation.spec.ts`,
`invoice-write-off.spec.ts` ; `scripts/recette-montee.sh`, `scripts/tests/recette-montee.test.sh` ;
`docs/api-external.md`, `docs/testing.md`, `README.md` ; `docs/manual/fr/marketing-brochure.tex`,
`chapitres/utilisateur/{rapports-comptables,facturation,annexes,ecritures-comptables,reconciliation-bancaire}.tex`,
`chapitres/administration/{conformite-legale-suisse,le-serveur-mcp}.tex` ;
`_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md` (C-6-8 à C-6-15), cette fiche.

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) par regroupement de l'ex-83-2c (retrait de l'ancien rapport, 9 AC repris sous
  leurs numéros) et de l'ancienne 83-6 « Manuel et solde » (C-0-8) : 17 AC en trois parties ; site
  `api-external.md:352` ajouté à la liste close ; brochure et annexes rentrées au périmètre (partie B) ; choix
  C-2-10, C-2-11, C-2-12, C-2-14 (repris), C-6-1 à C-6-4 ; questions Q-2-4, Q-2-5 (reprises), Q-6-1.
- 2026-12-06 — **Validation P1** (passe complète, modèle A ; première passe, fiche née de la réunion de l'ex-83-2c et
  du solde) : **0 CRITICAL, 0 HIGH, 9 MEDIUM, 9 LOW**, tous de la rédaction d'origine (aucun recyclage). MEDIUM
  remédiés : (M1) décompte des tests supprimés — 35, non 36 : `credit_note_excludes_vat_from_report` est retiré par
  83-3a, développée avant (l'AC-2, l'AC-3, T1 et la table des dépendances le disaient « avec le premier » ou « si ») ;
  (M2) `format_rate` : ses « deux tests » sont `le_cours_de_change_se_formate_par_unite` (37-4) et
  `format_rate_et_rendement_arrondissent`, qui prouvent d'autres formateurs — seules les assertions partiraient, et
  83-2a le réemploie ; renvoi de doc `pdf.rs:390` ajouté ; (M3) la colonne est `invoice_settlements.write_off_vat`,
  non `vat_breakdown` ; le contrôle de forme survit dans `parse_write_off_vat` (`kesh-db`), seul son appelant de
  production disparaît ; (M4) l'inventaire de l'AC-9 ne voyait pas le slug `'vat'` / `tab=vat` : seconde commande
  bornée, et `reports-url.test.ts:68-69` ajouté à l'AC-2 ; (M5) test de la recette : `S3g` (dont le déclencheur ne
  touchait que `/reports/vat`), `S10`, `S3a`, commentaire `:198` — repris (C-6-5) ; (M6) `services_motif.rs` :
  « `SERVICES` (9 → 8) » faux après 83-1b et 83-3a, et l'assertion des effectifs (`:786`, `:797`, `:1809`) absente ;
  (M7) l'inventaire des avertissements de l'AC-10 omettait ceux et les refus du XML de 83-5b, et le faux écart
  500/510 du portail (conception § 5) ; (M8) AC-17 : 83-2a et 83-2b renvoient à la fiche mère 83-2, dont le ⚠️ et la
  ligne « Retiré » auraient fait doublon ; (M9) règle de tri du solde sans `P1` (C-6-6). LOW remédiés :
  `rapports_chf_seulement.rs` — fonction `tva_en_chf` entière, non une assertion ; sites connus de l'AC-14 complétés
  (brochure `:409`, `rapports-comptables.tex:580`, `:751`, `facturation.tex:1066`, `conformite-legale-suisse.tex:85`,
  `le-serveur-mcp.tex:182`) et `annexes.tex:118` classé historique ; aucun manuel DE/IT/EN n'existe ; compteurs
  voisins de la garde i18n ; successeur probable de `s631_ac3…` (`jour_suisse_nuit_e2e.rs:2778`) ; captures de recette
  hors du dépôt ; ⚠️ de tête : le XML « se télécharge », Kesh ne dépose rien ; ligne de dépendance
  `EXIGENCES_FORMULAIRE_TVA` alignée sur 83-1b. LOW non remédié : la sonde positive de l'AC-1 (« 200 ou 409 ») reste
  large — elle prouve le montage du routeur, son objet. Incohérences signalées aux autres fiches (rapport de passe) :
  83-1b (notes de version : « la rupture … écrite par 83-2 »), 83-5b (« 83-6 achève … les autres langues »).
  Statut : `drafted` (des MEDIUM ont été remédiés : passe suivante).
- 2026-12-06 — **Validation P2** (passe complète, modèle B ; contexte frais) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 4 LOW**,
  tous de la conception d'origine de la fiche (aucun ne vient d'une remédiation de la P1, dont M1 à M9, C-6-5 et C-6-6
  ont été relus au code : lignes, effectifs et décomptes justes). MEDIUM remédiés : (M1) AC-1, AC-5, AC-6 et notes de
  version promettaient `404` : sur une installation qui sert le frontend, une route absente rend la page de
  l'application en `200` (`lib.rs:1763`, `service_statique` `:302-304`) — test e2e aux deux montages, sonde de la
  recette lue en JSON (cas rouge « 200 HTML »), notes dites en conséquence, choix C-6-7 ; (M2) une spec E2E ouvrait
  l'onglet TVA (`invoice-write-off.spec.ts:258-268`), vue ni par l'inventaire de l'AC-2 ni par les deux commandes de
  l'AC-9 : ligne ajoutée, troisième commande (nom d'onglet, identifiants de test), spec ajoutée à T12 et à l'AC-8 ;
  (M3) treizième clé i18n, `reports-nav-vat-accounts` (lue par le seul `VatReportView`), omise : 13 × 4 = 52 lignes,
  C-2-14 complété ; (M4) l'inventaire de la partie B ne voyait que les phrases qui nomment le « décompte TVA » :
  `rapports-comptables.tex:4`, `:12`, `:35`, `:355`, `conformite-legale-suisse.tex:57` (« le décompte n'est pas
  rapproché du solde du compte de TVA due » : faux après 83-3), `reconciliation-bancaire.tex:144`, plus quelques
  phrases du « décompte déposé » à relire — seconde commande, sites ajoutés ; (M5) l'AC-9 exigeait que la commande
  rende « les sites historiques admis », que le motif ne rend pas, et omettait les sites qui nomment la route pour la
  dire disparue : liste attendue écrite d'avance. LOW remédiés : (L1) le chiffre d'un taux dépend de la date de la
  période (table datée de l'Epic 81) — dit à l'AC-10 ; (L2) commentaires « rapport TVA » restants : six modules
  réécrits, crates hors dérogation (`kesh-core`, `kesh-db`) laissés et nommés dans l'issue de dette de l'AC-3 ;
  (L3) « les huit émetteurs » de `services_motif.rs:1809` à recompter ; (L4) incohérences signalées aux autres fiches
  (rapport de passe) : 83-1b `:409` (« 83-2c retire l'ancien rapport » : 83-6, partie A), 83-5b `:412`, `:531`
  (« les autres langues » : aucun manuel DE, IT ou EN). Reprises croisées de l'orchestrateur : sans objet pour cette
  fiche au-delà de ce qui y est déjà (83-1b : « la rupture écrite par 83-6 » ; liste `ALL` de 83-1a et 83-4a lue par
  l'AC-10, non un nombre). Statut : `drafted` (des MEDIUM ont été remédiés : passe suivante).
- 2026-12-06 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle A ; contexte frais ; une lentille : le
  commit de la validation P2). **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW.** Remédiations de la P2 relues au code :
  repli du routeur (`lib.rs:302-304`, `:317`, `:1763` ; aucune route `/api/v1/reports/{…}` paramétrée qui capterait
  `vat`), aide `static_dir()` (`tests/common/mcp.rs:195`, `pub mod mcp` de `common/mod.rs:289`), corps d'erreur
  `{ "error": { "code" … } }` (`errors.rs:2227`) et `year` de `GET /vat-periods/{year}` (83-1b AC-3) justes ; bloc
  d'`invoice-write-off.spec.ts` et successeur `jour_suisse_nuit_e2e.rs:2778` justes ; treizième clé présente dans les
  quatre catalogues (`grep -c` : 13 par fichier) ; seconde commande de l'AC-14 et troisième de l'AC-9 rejouées.
  MEDIUM remédié : (M1) la liste « uniquement » de l'AC-9, écrite par la P2, omettait les deux commentaires historiques
  de `i18n-keys.test.ts` que l'AC-2 laisse (`:456`, qui nomme `VatReportView`, et `:1280`, qui nomme
  `reports-nav-vat-accounts`, motif ajouté par la P2 elle-même) et affirmait que les sites historiques ne portent pas
  le motif : ajoutés, phrase corrigée. LOW remédiés : (L1) le montage (b) de l'AC-1 n'assertait que l'absence de JSON,
  ce qui laisserait passer l'export resté monté (PDF) : `200 text/html` et corps `INDEX_HTML` exigés ; (L2) lignes
  d'`invoice-write-off.spec.ts` décalées d'une (`:259-268`, commentaire `:259-261`, reste `:270-277`) ; (L3) la troisième
  commande de l'AC-9 rendait aussi les clés `invoices-settings-vat-accounts-*` des catalogues, non nommées : identifiant
  cherché entre guillemets, sortie attendue vide ; (L4) sites rendus par la seconde commande de l'AC-14 et absents des
  sites connus (`ecritures-comptables.tex:73`, futur « se tirera », `:273`, `reconciliation-bancaire.tex:307`, `:310`,
  `factures-fournisseurs-et-paiements.tex:563`, `rapports-comptables.tex:562-575`) ajoutés ; (L5) l'issue de dette de
  l'AC-3 ne s'ouvrait que sous condition, laissant les commentaires hors dérogation sans trace : ouverte dans tous les
  cas ; (L6) C-6-7 : le point du repli non traité s'ouvre en issue (« on trace toujours »). Symptômes grepés dans la
  fiche (`258`, `269-279`, `settings/invoicing`, `si aucun autre lecteur`) : seul reste l'entrée datée de la P2,
  laissée telle quelle. Rien à reporter à une autre fiche. Statut : `drafted` (un MEDIUM remédié : passe suivante).
- 2026-12-06 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle A ; contexte frais ; une lentille : le
  commit de la validation P3). **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW.** Remédiations de la P3 relues au code et
  jugées justes : montage (b) de l'AC-1 (`service_statique`, `lib.rs:302-304` : `ServeDir` avec `fallback(ServeFile)`
  rend `200` et non `404` ; précédent `mcp_transport_e2e.rs:297`, `INDEX_HTML` à `tests/common/mcp.rs:41`,
  `static_dir()` à `:195`), numéros de `invoice-write-off.spec.ts` (`:259-268` ; reste `:270-277`, relus), troisième
  commande de l'AC-9 rejouée (ne rend que des sites retirés par l'AC-2 : `reports.spec.ts`, `reports-navigation.spec.ts`,
  `invoice-write-off.spec.ts`, la vue et ses tests, `reports-page-55-2.test.ts` ; aucune clé `invoices-settings-vat-accounts-*`),
  première et seconde commandes de l'AC-9 et de l'AC-14 rejouées (chaque fichier rendu est dans l'AC-2 ; les deux
  commentaires de `i18n-keys.test.ts`, `:456` et `:1280`, sont les seuls restes admis de ce fichier), listes des
  fiches 83-2b à 83-5b (aucun identifiant du motif), treize clés par catalogue, trente-cinq tests supprimés recomptés
  (12 + 7 + 7 + 10 − 1). LOW remédiés : (L1) le bloc `describe('TVA — les comptes désignés…')` de
  `reports-page-55-2.test.ts` (`:352-418`, six cas) était réduit à « son cas » : la fiche l'écrit entier, dont le
  premier cas qui passerait à vide ; (L2) AC-15 disait « l'issue de dette que l'AC-3 peut ouvrir » alors que la P3 la
  rend inconditionnelle, et n'excluait pas l'issue du repli de C-6-7, déclarée hors plafond par C-6-7 : les deux
  nommées ; (L3) le commentaire d'en-tête `# Rapport TVA (Story 11-2)` (fr-CH `messages.ftl:2380`) restait après le
  retrait des clés et serait rendu par la quatrième commande de l'AC-9 : ajouté à la ligne i18n de l'AC-2 ; (L4) reprise
  croisée de 83-5b (« 83-6 AC-5 : les trois codes `KESH_*` et les douze `FindingCode` ») : AC-10, puce du XML, complété
  (les douze variantes de `FindingCode` comptées à `checks.rs:159`) et limite de l'ordre conversion puis crate. Symptômes
  grepés dans la fiche (`peut ouvrir`, `son cas`, `si aucun autre`, `:258`) : les restes sont des entrées datées du
  Change Log, laissées. Rien à reporter à une autre fiche. Statut : `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-06 — **Décisions du décideur TVA (2026-12-06)** appliquées : AC-17 complété — les notes assemblées reprennent les
  limites acceptées (type 3 refusé jusqu'à l'Epic 84, Q-5b-2 ; écart XML / grand livre signalé, Q-5b-1 ; écarts de
  concordance jusqu'à l'Epic 85, Q-3-3, Q-3-4) et les notes de la partie B de 83-4a (familles d'acquisitions) ; AC-10 :
  « langue de la comptabilité » (Q-2-1 tranchée). Statut inchangé.
- 2026-12-08 — **Développement** (agent de développement, modèle A). Partie A : l'ancien rapport par taux retiré
  (routes, calcul, rendus, service, vue, onglet, 13 clés × 4 catalogues, tests ; 35 + 1 + 6 tests supprimés, AC-3),
  test e2e de l'AC-1 aux deux montages, redirection `/reports?tab=vat` → `/vat` (Vitest + E2E), recette de montée
  (sonde à sens unique, scénarios 45 → 48), `sitesTotal` 4575 → 4561 sur la branche, 4568 après la fusion de 83-5b.
  Fusion de `epic/tva-3-xml` (83-5b) : conflits de `services_motif.rs` (22 lignes, 21 couples, ligne XML renumérotée
  22) et de la garde i18n résolus en gardant les deux intentions. Partie B : § du décompte achevé (table phrase → code
  au Dev Agent Record), manuel d'administration, brochure, annexes, renvois, `api-external.md` (note de rupture,
  exemples `curl`). Partie C : solde refait à la décision du mainteneur (C-6-15) — #1692 et l'export en vol ; deux
  correctifs déjà commités retirés par commits de retour. Notes de version assemblées (AC-17). Gates finaux verts
  (nextest 7993, Vitest 7554, E2E 31, recette, `make fr` sans référence indéfinie). Statut : `review`.

- **Correction de l'orchestrateur** (2026-12-08) : la règle du mainteneur du 27.11 prime sur le plafond du solde — un
  LOW du périmètre se corrige dans la story, seuls les LOW hors périmètre vont en issue. Les deux correctifs retirés par
  `02466b38f` et `a84f0d480` sont **rétablis** par des retours des retours (`6239495cd`, test « taux postérieur, base
  au débit » ; `eaa3d6079`, deux-points du PDF), sans `reset` ; les issues proposées 3 et 4 sont retirées de la liste.
  Plafond du solde dépassé de deux (C-6-16). Ces deux rétablissements entrent dans le périmètre de la revue P1.

- 2026-12-08 — **Revue de code P1** (passe complète, modèle A ; rapport `83-6-review-p1.md`). Décompte : 0 CRITICAL,
  0 HIGH, 3 MEDIUM, 6 LOW. Prémisses relues au code : toutes vraies. **Corrigés** — M1 : gates rejoués au dernier commit de
  code (chiffres ci-dessus, Dev Agent Record) ; M2 : fiche (AC-15, Completion Notes), registre (C-6-8, C-6-16) et notes
  de version (ligne « Corrigé » du deux-points du PDF) alignés sur les rétablissements, par annotations datées ; M3 :
  message `reconciliation-cancel-confirm-vat` des quatre locales, phrase de `reconciliation-bancaire.tex`, phrase de
  `securite.tex` (même symptôme, trouvée au grep) et commentaire et tests du dialogue (Vitest, E2E) réécrits sur les
  lignes codées ; L1, L2 : § du décompte sans la triple répétition de la limite TDFN / forfaitaire / reçues, parenthèse
  des lignes non comptées replacée ; L3 : « Période: » collé au mot dans l'en-tête du seul PDF du décompte
  (`draw_header_with_colon`, test ajusté) — l'en-tête commun garde « Période : », figé par les exports de la NFR-46-1
  (une première version qui le changeait pour tous a rougi quatre tests de cette garde à la nextest, puis a été
  reprise) ; L4 : champ `format` mort de `exporting` retiré ; L5 : mutation jouée (garde `base > 0` sur `posterieur`,
  `vat_form.rs`) : le test rétabli rougit (`mut-l5.log`, `vat_form_e2e.rs:1037`), code restauré ; L6 : LOW-3 de la 83-3a
  corrigé dans la story (`vat_concordance_tests.rs` : grand livre non filtré, cas `VatRecoverableDeferred` et
  `ForeignVatRecoverable`, `ROLES_AJOUTES` à huit ; mutation de `du_role` : deux tests rouges, `mut-l6.log`), retiré de
  la liste des issues. **Rejetés** : aucun. **Renvoyés en issue** : aucun LOW hors périmètre nouveau. Code de production
  touché : oui (catalogues i18n, `pdf.rs`, `pdf/vat_form.rs`, `VatFormScreen.svelte`, `CancelReconciliationDialog.svelte`).
  Gates : voir les Completion Notes (nextest 7994 passés, Vitest 7554, E2E 47, clippy vert). Une passe ciblée de ce seul
  lot reste à faire (règle de clôture).

- **Revue de code P2** (2026-12-08, passe ciblée sur `6b7001113..ea0eb8095`, modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM,
  3 LOW — boucle de revue terminée. L-a : le plafond du solde est dépassé de **trois** en tout (deux rétablissements
  et le LOW-3 de la 83-3a), C-6-16 annoté au registre ; L-b : l'ajout de `VatRecoverableDeferred` à `ROLES_AJOUTES`
  reste inerte dans la propriété (filtre de la ligne 998), le test à grand livre entier le couvre — noté ; L-c :
  phrase d'origine gardée avec son annotation datée, sans objet. Trend : P1 complète 0/0/3/6 → P2 ciblée 0/0/0/3.
  Gate final au dernier commit de code `9dc5f7271` : nextest complète 7994/7994, clippy vert, front vert (Vitest 7554),
  E2E partiel 47/47. Statut : done.
