# Story 120-7a : noms de fichiers et documents (lot de 5 bugs, dont un traité en P1)

Status: draft

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Ni migration, ni route, ni champ, ni code d'erreur neuf, ni calcul de TVA. Un comportement d'API change (§ 3) : ⚠️ aux Notes de version.*

*La story 120-7 dépassait cinq modules : elle est coupée en 120-7a (cette fiche) et 120-7b (imports et petites dettes).*

## Story

En tant qu'utilisateur qui dépose des fichiers dans Kesh et les relit plus tard,
je veux que le document affiché soit bien celui d'origine et que son nom ne me trompe pas,
afin de me fier à ce que l'écran montre.

## Comment lire cette fiche

- **#2284 d'abord, comme un P1** : § 1, puis § 2 qui emploie la même fonction. Les autres sections sont indépendantes ; le § 4 touche aussi le bloc des pièces.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire.

Chemins : `A` = `crates/kesh-api/src` ; `R` = `frontend/src/routes/(app)` ; `F` = `frontend/src/lib/features` ; `M` = `docs/manual/fr/chapitres`.

| § | Issue | Prio | Production |
|---|---|---|---|
| 1 | #2284 | traitée en P1 | `A/document_storage.rs`, `A/inbox_import.rs`, routes d'import et de dépôt, écrans qui montrent un nom de fichier |
| 2 | #2287 | non fixée | `A/routes/vat_return_documents.rs` |
| 3 | #2283 | P2 | `A/routes/imported_supplier_invoices.rs`, textes |
| 4 | #2285 | non fixée | `R/journal-entries/[id]/+page.svelte` |
| 5 | #2317 | non fixée | deux textes (`A/errors.rs`, quatre catalogues) |

## Dérogation règle de splitting

Le § 1 touche plus de cinq domaines d'écran. Chaque site n'y reçoit qu'un appel d'`isolateName`, et une garde tient l'inventaire : le découper par écran laisserait des noms trompeurs entre deux stories. Au serveur, seul `kesh-api` change de comportement.

## § 1 — #2284 : un nom de fichier peut cacher son extension

**Défaut.** Un nom qui porte un caractère de sens d'écriture (`facture` + U+202E + `fdp.exe`) se lit « factureexe.pdf ». Les pièces jointes sont protégées à l'envoi (`nom_de_la_piece`, `A/routes/journal_entry_documents.rs:162`) et à l'écran (`isolateName`) ; les autres noms de fichiers ne le sont pas.

**Voulu.** Kesh n'enregistre plus ces caractères, et aucun écran ne laisse un ancien nom changer le sens de sa ligne.

### À l'envoi

Déplacer `nom_de_la_piece` telle quelle dans `A/document_storage.rs` (`pub(crate)`), avec ses tests ; ses deux appelants actuels la suivent. Elle filtre par `kesh_core::text::is_hidden_in_line`, remplace `/` et `\`, et borne à 255 octets en gardant l'extension.

**Inventaire clos** des endroits qui lisent un nom de fichier venu de l'extérieur :

| Entrée | Aujourd'hui | Geste |
|---|---|---|
| `routes/bank_imports.rs:503-504` | coupe seulement | nettoyer ; nom **absent** : toujours `upload.xml`. Retirer `truncate_to_byte_len` si plus rien ne l'emploie |
| `routes/provider_imports.rs:926, 952` (PayPal, Stripe) | rogne et coupe | nettoyer ; nom **vide après nettoyage** : `default_filename`, comme aujourd'hui |
| `routes/wise_imports.rs:298-306`, fichier déposé | rogne et coupe | nettoyer ; vide : `DEFAULT_FILENAME` |
| `routes/wise_imports.rs:384` `entry_name`, entrées du zip | contrôles remplacés par `?` | **garder les `?`** (`import_zip_noms_bornes` l'affirme) et retirer en plus les autres caractères de `is_hidden_in_line` ; `/` conservé, il situe l'entrée |
| `routes/vat_return_documents.rs:144, 198` `nom_d_origine` | contrôles seuls | voir § 2 : la fonction disparaît au profit de `nom_de_la_piece` |
| `routes/journal_entry_documents.rs:140`, `routes/invoice_original_pdf.rs:251` | fait | rien |
| `inbox_import.rs:391`, dossier d'import | brut | voir ci-dessous |

**Dossier d'import** : le nom **brut** reste celui des chemins (lecture, `failed/`, extension). Le nom **nettoyé** va à tout ce qui s'enregistre ou se rend : `store_document` (~`:734`), trace d'audit `reactivated` (~`:654`), `push_outcome` (`:425`). `details.movedTo` reste brut : c'est le nom réel à chercher dans `failed/`.

**Un nom ordinaire ne change pas.** Il sert à reconnaître le format et à choisir un profil bancaire (`detect_import_format`, `filename_pattern`) : le tester.

Hors sujet : `admin.rs` `read_upload` (ne garde aucun nom) et les noms que Kesh engendre.

### À l'écran

`isolateName` (`frontend/src/lib/shared/utils/isolate-name.ts`) rend un nom ordinaire tel quel. L'appliquer au nom seul, jamais à la phrase entière. **Inventaire clos** :

| Domaine | Sites |
|---|---|
| Factures fournisseurs | `R/supplier-invoices/new/+page.svelte:274` ; `import/+page.svelte:433, 455, 527, 587` et `movedTo` `:521` ; `[id]/+page.svelte:1247` ; `[id]/edit/+page.svelte:236` |
| Documents importés | `AttachDocumentPicker.svelte:81, 131` ; `DocumentPreview.svelte:110` (texte alternatif) ; `PdfPages.svelte:189` (nom accessible) |
| Dépôt de TVA | `VatReturnDocumentsPanel.svelte:110, 284, 316, 392` (affichage seul) |
| Import bancaire | `bank-import-display.ts:23` (couvre la liste et l'en-tête d'un relevé saisi) ; `R/bank-import/[id]/+page.svelte:68, 164` ; `DeleteBankImportAction.svelte:162` ; `BankImportUpload.svelte:573` |
| Justificatifs | `F/reports/entry-documents.ts:177, 187, 196` ; retirer alors l'isolement du libellé entier dans `EntryPieces.svelte:276` et suivre `EntryPieces.test.ts:135` |
| Wise | `R/reconciliation/wise/+page.svelte:79-83, ~104` ; `F/wise/wise-labels.ts:91-100, 147, 154-160` |
| Factures | `F/invoices/OriginalPdfDialog.svelte:256` |
| À relire au développement | `ExternalInvoiceFields.svelte`, `SupplierInvoiceForm.svelte:1211`, `ProviderReviewPage.svelte:533`, `AdminRestorePanel.svelte:342` : isoler si le nom du fichier choisi s'affiche ; sinon, exemption écrite |

**Restent bruts** : le nom donné au téléchargement (`triggerDownload`, `entryDocumentFileName` en ce rôle), les clés de tri, les valeurs passées de composant à composant. Un `fileName` déjà passé à `DocumentPreview` ou `PdfPages` s'isole **dans** le composant, pas chez l'appelant.

### Tests-gardes

1. **Rust**, `crates/kesh-api/tests/noms_de_fichiers_garde.rs`, sur le modèle de `debug_format_garde.rs` (`source_assainie`) : relève **tout** `.file_name()` de la production de `kesh-api` et le compare à une liste fermée, fichier et nombre. `auto_backup.rs:341` est exempté : nom d'une sauvegarde de Kesh. Chaque autre fichier de la liste doit nommer la fonction de nettoyage. Un site neuf ou disparu fait rougir.
2. **Front**, `frontend/src/lib/shared/noms-de-fichiers-inventory.test.ts` : par l'arbre syntaxique (comme `formulaires-inventory.test.ts`), relève chaque lecture de `originalFilename`, `fileName`, `existingFilename`, `filename`, `movedTo` et `file.name`, hors tests. Chacune est **sous `isolateName`**, ou figure dans une liste fermée d'exemptions, avec fichier, nombre et motif. Une exemption devenue inutile fait rougir aussi.

Angles morts des gardes, à écrire en tête : nom recopié dans une variable d'un autre nom ; `field.file_name` passé comme fonction.

**Test rouge.**
- Rust, un cas par entrée avec `facture\u{202E}fdp.exe` : la valeur enregistrée ou rendue ne porte plus U+202E. Entrées : `bank_imports_e2e`, `paypal_import_e2e`, `stripe_import_e2e`, `wise_import_e2e` (fichier et entrée de zip), `vat_return_documents_e2e`, `inbox_import_e2e` (nom rendu, nom enregistré, fichier bien retiré du dossier).
- Vitest, un cas par domaine : le rendu porte le nom entre U+2068 et U+2069. Témoin : un nom ordinaire est rendu sans marque.

**Guide de l'API** : une phrase, au premier import décrit, et un renvoi ailleurs : « *Depuis la v0.32.0*, un nom de fichier est enregistré sans caractère de contrôle, invisible ou de sens d'écriture. »

**Manuel** : une seule fois, à `M/utilisateur/ecritures-comptables.tex`, sous *Pièces justificatives* (`:515+`), sauf si la règle y est déjà : « Kesh retire du nom de tout fichier reçu les caractères invisibles et ceux qui changent le sens de lecture : le nom affiché se termine toujours par sa vraie extension. » Renvoi depuis `import-bancaire.tex` et `factures-fournisseurs-et-paiements.tex:1206`.

## § 2 — #2287 : le nom long d'une pièce de TVA perd son extension

**Défaut.** `nom_d_origine` (`A/routes/vat_return_documents.rs:198`) coupe le nom à 255 octets, extension comprise. Le fichier téléchargé n'a plus de `.pdf`, et l'ordinateur ne sait plus l'ouvrir.

**Voulu.** Le nom est raccourci avant l'extension, comme pour une pièce d'écriture.

**Correctif.** Supprimer `nom_d_origine` et appeler `nom_de_la_piece`, déplacée au § 1. Le même geste ferme l'entrée « dépôt de TVA » de l'inventaire du § 1 : faire le § 2 juste après. Aucun calcul de TVA n'est touché.

**Test rouge** (`vat_return_documents.rs`, module de tests) : un nom de 300 octets finissant par `.pdf` rend au plus 255 octets et finit toujours par `.pdf`. Le test `nom_d_origine_borne_et_propre` (`:557`) garde ses quatre attendus, sur la fonction commune : son nom long n'a pas d'extension, il reste coupé à 254 octets. En E2E (`vat_return_documents_e2e`), le nom rendu au téléchargement garde `.pdf`.

**Manuel** : rien.

## § 3 — #2283 : un document fournisseur altéré est servi comme l'original

**Défaut.** `serve_document` (`A/routes/imported_supplier_invoices.rs:760-787`) lit le fichier et le sert sans comparer son empreinte. Son commentaire l'assume : « un fichier altéré répond `200` ». Les deux routes l'appellent : document à traiter (`:535`) et document d'une facture (`:559`). Les pièces d'une écriture et celles d'un décompte de TVA, elles, sont contrôlées.

**Voulu.** Un fichier absent ou différent de l'original n'est jamais servi : `410`.

**Correctif.** Dans `serve_document`, après la lecture, comparer `document_storage::sha256_of(&octets)` à `row.file_hash` ; différent, `AppError::SourceDocumentGone`. Même forme que `A/routes/vat_return_documents.rs:506-510`. Réécrire le commentaire.

**Pas de code d'erreur neuf** : `410 SOURCE_DOCUMENT_GONE` existe, l'écran le traite déjà, et les routes modèles emploient un seul code pour « absent » et « altéré ».

**Anciens documents : aucun cas sans empreinte.** `imported_supplier_invoices.file_hash` est `CHAR(64) NOT NULL` depuis la migration qui crée la table (`20260629000001…sql:35`), et aucune migration ne l'a changée. Elle est toujours écrite par `store_document`, en SHA-256 hexadécimal minuscule. Tout document intact continue de s'ouvrir ; rien à coder pour les anciens.

**Textes.** « Le justificatif n'a pas été restauré (métadonnées seules) » devient faux pour un fichier altéré. Un même texte remplace les trois clés `error-source-document-gone`, `imported-supplier-invoices-doc-gone` et `imported-supplier-invoices-source-doc-gone` :

| Langue | Texte |
|---|---|
| fr | Le fichier de ce document manque ou n’est plus celui d’origine : un administrateur peut le rétablir depuis une sauvegarde complète. |
| de | Die Datei dieses Dokuments fehlt oder ist nicht mehr die ursprüngliche: Ein Administrator kann sie aus einer vollständigen Sicherung wiederherstellen. |
| it | Il file di questo documento manca o non è più quello originale: un amministratore può ripristinarlo da un backup completo. |
| en | This document’s file is missing or is no longer the original: an administrator can restore it from a full backup. |

Replis à changer avec les catalogues : `A/errors.rs:8532`, `F/imported-supplier-invoices/DocumentPreview.svelte:98`, `R/supplier-invoices/import/+page.svelte:364`, `R/supplier-invoices/[id]/+page.svelte:982`.

**Test rouge** (`crates/kesh-api/tests/inbox_import_e2e.rs`) :
- `source_document_nosniff_sur_les_deux_routes_et_fichier_altere` (~2523) affirme aujourd'hui `200` pour un fichier altéré. Attendu : `410 SOURCE_DOCUMENT_GONE` **sur les deux routes**. Le renommer si son nom ment.
- Témoin : fichier intact, `200` et octets identiques, sur les deux routes.
- Le test « present.png » (~2430-2460) pose une empreinte factice et attend `200` : appeler `poser_l_empreinte_reelle` (~2510). Greper les autres `GET …/source-document` posés sur une empreinte factice.
- Front : `DocumentPreview.test.ts:110-117` et `EntryDocumentsViewer.test.ts:279` citent l'ancien texte.

**Guide de l'API** (`docs/api-external.md:2646` et `:2695`) : `410` aussi quand le fichier ne correspond plus à son empreinte ; « ⚠️ *depuis la v0.32.0* ; `200` auparavant ».

**Manuel** (les PDF se régénèrent à la release) :
- `M/utilisateur/factures-fournisseurs-et-paiements.tex:1204-1205` et `:1378` : « Si le fichier d'un document manque ou n'est plus celui d'origine, Kesh ne l'affiche pas et le dit ; un administrateur peut le rétablir depuis une sauvegarde complète. » À écrire une fois, puis renvoyer.
- `M/administration/sauvegarde-et-restauration.tex:994` : reprendre le nouveau message. `:41` (fichier altéré jamais servi) : nommer aussi le document d'une facture fournisseur.

## § 4 — #2285 : deux aperçus du même document sur la page d'une écriture

**Défaut.** Sur l'écriture d'une facture fournisseur, le bloc du haut (`R/journal-entries/[id]/+page.svelte:969-1006`) offre « Voir le document », et le bloc *Pièces justificatives* (`:1121-1129`) offre *Voir* sur le même document.

**Voulu.** Un seul endroit : *Pièces justificatives*. **Aucune décision n'est nécessaire** : le manuel décrit déjà ce bloc comme celui qui montre « le document d'une facture fournisseur », et rien ne se perd. Vérifié au code : la liste des pièces (`crates/kesh-report/src/documents.rs:244-255`) couvre les mêmes écritures, achat et règlement, que le bloc du haut (`find_source_document_of_entry`) ; elle montre même tous les documents d'un règlement groupé.

**Correctif.** Retirer le bouton, l'aperçu et leur état (`:82-83`, `:101-105`, `:328`, `:985-1003`). Garder le bloc et son lien vers la facture sous `{#if entry.sourceDocument}`. Retirer des quatre catalogues `journal-entries-document-view` et `journal-entries-document-preview-close`.

**Test rouge** (`journal-entry-page.test.ts:684-735`) : le lien vers la facture est là, aucun bouton `entry-source-document-view`, aucun appel de lecture du document. Le test « naviguer referme l'aperçu » disparaît avec l'aperçu.

**E2E** (`frontend/tests/e2e/supplier-documents.spec.ts:479-483`) : ouvrir le document par `entry-pieces-view-supplierDocument-<id de la facture>`. Les lignes `:418` et `:436` gardent le bloc.

**Manuel** : rien (`ecritures-comptables.tex:517-521` est déjà juste).

## § 5 — #2317 : le message demande au lecteur un geste qu'il ne peut pas faire

**Défaut.** `error-invoice-pdf-gone-original` (repli `A/errors.rs:342`) et `error-invoice-original-pdf-missing` (repli `:5738`) disent « Restaurez-le », « Joignez-lui » à tous. Le rôle Consultation ne peut ni joindre ni restaurer ; le Comptable ne peut pas restaurer.

**Voulu.** Le message dit **qui** peut agir. Un seul texte pour tous : le serveur n'a pas le rôle à cet endroit, et un message par rôle n'apporterait rien de plus.

**Correctif.** Changer catalogues et replis ensemble ; garder `{ $sha256 }` (`{sha256}` au repli).

`error-invoice-pdf-gone-original` :

| Langue | Texte |
|---|---|
| fr | Le PDF d’origine de cette facture est introuvable : le fichier { $sha256 }.pdf manque dans le répertoire des documents (KESH_DOCUMENTS_DIR). Un administrateur peut le restaurer depuis la sauvegarde ; un comptable ou un administrateur peut aussi joindre de nouveau le même fichier (un brouillon se valide d’abord). |
| de | Das Original-PDF dieser Rechnung ist nicht auffindbar: Die Datei { $sha256 }.pdf fehlt im Dokumentenverzeichnis (KESH_DOCUMENTS_DIR). Ein Administrator kann sie aus der Sicherung wiederherstellen; ein Buchhalter oder ein Administrator kann auch dieselbe Datei erneut anhängen (ein Entwurf wird zuerst validiert). |
| it | Il PDF originale di questa fattura è introvabile: il file { $sha256 }.pdf manca nella directory dei documenti (KESH_DOCUMENTS_DIR). Un amministratore può ripristinarlo dal backup; un contabile o un amministratore può anche allegare di nuovo lo stesso file (una bozza va prima convalidata). |
| en | The original PDF of this invoice cannot be found: the file { $sha256 }.pdf is missing from the documents directory (KESH_DOCUMENTS_DIR). An administrator can restore it from the backup; an accountant or an administrator can also attach the same file again (a draft is validated first). |

`error-invoice-original-pdf-missing` :

| Langue | Texte |
|---|---|
| fr | Cette facture a été émise hors de Kesh : Kesh ne produit pas son PDF. Un comptable ou un administrateur peut lui joindre son PDF d’origine ; s’il a disparu, un administrateur peut aussi le restaurer depuis la sauvegarde. |
| de | Diese Rechnung wurde ausserhalb von Kesh ausgestellt: Kesh erzeugt ihr PDF nicht. Ein Buchhalter oder ein Administrator kann ihr Original-PDF anhängen; ist es verschwunden, kann ein Administrator es auch aus der Sicherung wiederherstellen. |
| it | Questa fattura è stata emessa fuori da Kesh: Kesh non ne produce il PDF. Un contabile o un amministratore può allegarle il suo PDF originale; se è scomparso, un amministratore può anche ripristinarlo dal backup. |
| en | This invoice was issued outside Kesh: Kesh does not produce its PDF. An accountant or an administrator can attach its original PDF; if it has disappeared, an administrator can also restore it from the backup. |

Reprendre dans chaque langue le nom des rôles et le mot pour « joindre » déjà employés par le catalogue.

L'avertissement de `F/invoices/invoice-warnings.ts:117` (« Joignez-… ») ne s'affiche qu'à qui peut écrire : inchangé.

**Test rouge** : `crates/kesh-api/tests/invoice_original_pdf_e2e.rs:1328` exige aujourd'hui « Joignez-lui » ; il exige « Un comptable ou un administrateur peut » et l'absence de « Joignez » et de « Restaurez ». `textes_coherents` compare déjà repli et catalogue.

**Manuel** : rien (`facturation.tex:965` dit déjà qui peut joindre).

## Critères d'acceptation

1. Aucun nom de fichier reçu n'est enregistré avec un caractère de contrôle, invisible ou de sens d'écriture ; un nom ordinaire est enregistré tel quel. Exception : le `?` qui remplace un contrôle dans le nom d'une entrée de zip.
2. Tout nom de fichier affiché passe par `isolateName`, ou figure à la liste fermée d'exemptions ; les deux gardes rougissent sur un site neuf (prouvé par mutation, au Dev Agent Record).
3. Le nom d'une pièce de dépôt de TVA garde son extension, même long.
4. Un document fournisseur dont le fichier a changé répond `410 SOURCE_DOCUMENT_GONE` par les deux routes ; intact, il s'ouvre, quel que soit son âge.
5. La page d'une écriture n'offre qu'un aperçu du document fournisseur, et garde le lien vers la facture.
6. Aucun des deux messages du § 5 ne demande au lecteur un geste réservé à un autre rôle, dans les quatre langues.
7. Le manuel et le guide de l'API disent les règles des § 1 et 3.

## Pièges des compteurs

- `sitesTotal` (`i18n-keys.test.ts:2055`, 6687 à la lecture) : le § 4 retire deux sites. Relever la valeur par la garde, jamais par soustraction.
- `i18n-un-repli-par-cle.test.ts` : le texte neuf du § 3 se change à **tous** ses sites à la fois.
- `textes_coherents.rs:1346` : `error-source-document-gone`, repli et catalogue ensemble ; de même au § 5.
- `rendu_avant_apres.rs`, `notice-inventory.test.ts`, `gabarit-inventory.test.ts` : à lancer, non modifiés en principe.

## Recoupements

| Travail | Fichier commun | Suite |
|---|---|---|
| 120-4a | `R/supplier-invoices/[id]/+page.svelte`, `SupplierInvoiceForm.svelte` | un texte et un nom : le second arrivé adapte |
| 120-7b | `R/bank-import/`, catalogues, `i18n-keys.test.ts` | la liste des imports là-bas, les noms ici : le second arrivé recompte |
| TVA, epics du contributeur | `vat_return_documents.rs`, `VatReturnDocumentsPanel.svelte` | nom de fichier seul ; à annoncer |

## Tâches

- [ ] 0. Rejouer les prémisses et les lignes citées ; relire les quatre écrans « à relire » du § 1.
- [ ] 1. § 1, #2284 : envoi et garde Rust.
- [ ] 2. § 2, #2287. La garde Rust n'est verte qu'à ce point : la fermer ici, ou joindre les tâches 1 et 2 en un commit qui cite les deux issues.
- [ ] 3. § 1, #2284 : écrans et garde du front.
- [ ] 4. § 3, puis § 4, puis § 5 : test rouge, correctif, manuel, un commit chacun.
- [ ] 5. Greper chaque symptôme : autre lecture de fichier sans contrôle d'empreinte, autre message qui ordonne à tous.
- [ ] 6. Compteurs recomptés depuis la source ; guide de l'API et manuel.
- [ ] 7. Recette visuelle, base de démonstration, captures hors du dépôt : un nom à U+202E avant et après, avis du document altéré, page d'une écriture d'achat.
- [ ] 8. Gate complet et E2E complet à la clôture.

## Notes de version (à reprendre au CHANGELOG)

- ⚠️ API : `GET /imported-supplier-invoices/{id}/source-document` et `GET /supplier-invoices/{id}/source-document` répondent `410 SOURCE_DOCUMENT_GONE` quand le fichier enregistré n'est plus celui d'origine ; ils le servaient auparavant.
- Fichiers reçus : les caractères invisibles et ceux qui changent le sens de lecture sont retirés du nom, qui ne peut plus cacher sa vraie extension. Les anciens noms s'affichent sans tromper.
- Pièces d'un dépôt de TVA : un nom très long garde son extension.
- Écriture d'une facture fournisseur : le document s'ouvre à un seul endroit, *Pièces justificatives*.
- PDF d'origine introuvable : le message dit qui peut le joindre ou le restaurer.

## Angles morts assumés

- § 1 : les noms déjà enregistrés ne sont pas réécrits. Ils sont isolés à l'écran, mais le fichier téléchargé et les détails du journal d'audit portent l'ancien nom.
- § 1 : deux fichiers du dossier d'import qui ne diffèrent que par des caractères invisibles ont le même nom au rapport.
- § 1 : `movedTo` garde le nom réel, isolé à l'écran.
- § 2 : un nom déjà enregistré sans son extension n'est pas réécrit.
- § 3 : redéposer le même fichier ne répare pas un document altéré ; seule la restauration d'une sauvegarde complète le fait. Le message le dit.

## Questions au Project Lead

Aucune.

## Dev Agent Record

*(vide)*

## Change Log

- 2026-12-28 : fiche rédigée. Les cinq prémisses sont vraies au code ; aucune issue déjà corrigée. Écarts avec la commande : § 3 sans code d'erreur neuf (`SOURCE_DOCUMENT_GONE` existe) et sans cas « ancien document sans empreinte » (colonne `NOT NULL` depuis l'origine).
- 2026-12-28 : la 120-7 est coupée en 120-7a et 120-7b ; #2287 ajoutée ; #2284 traitée en premier, comme un P1.
