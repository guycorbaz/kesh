# Story 120-7a : noms de fichiers trompeurs (#2284, traité en P1)

Status: review

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Ni migration, ni route, ni champ, ni code d'erreur neuf, ni calcul de TVA.*

*La story 120-7 dépassait cinq modules : elle est coupée en 120-7a (cette fiche), 120-7b (imports et petites dettes) et 120-7c (document fournisseur).*

## Story

En tant qu'utilisateur qui dépose des fichiers dans Kesh et les relit plus tard,
je veux que leur nom se lise tel qu'il est, extension comprise,
afin de ne pas ouvrir un fichier pour un autre.

## Comment lire cette fiche

- **#2284 se traite comme un P1** : le § 1 est toute la story.
- **Un commit par étape des tâches** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire.

Chemins : `A` = `crates/kesh-api/src` ; `R` = `frontend/src/routes/(app)` ; `F` = `frontend/src/lib/features` ; `M` = `docs/manual/fr/chapitres`.

| § | Issue | Prio | Production |
|---|---|---|---|
| 1 | #2284 | traitée en P1 | `A/document_storage.rs`, `A/inbox_import.rs`, routes d'import ; `isolate-name.ts`, `download.ts`, écrans qui montrent un nom de fichier |

## Dérogation règle de splitting

Le § 1 touche plus de cinq domaines d'écran. Chaque site n'y reçoit qu'un appel d'`isolateName`, et une garde tient l'inventaire : le découper par écran laisserait des noms trompeurs entre deux stories. Au serveur, seul `kesh-api` change.

## § 1 — #2284 : un nom de fichier peut cacher son extension

**Défaut.** Un nom qui porte un caractère de sens d'écriture (`facture` + U+202E + `fdp.exe`) se lit « factureexe.pdf ». Les pièces jointes sont protégées à l'envoi (`nom_de_la_piece`, `A/routes/journal_entry_documents.rs:162`) et à l'écran (`isolateName`) ; les autres noms de fichiers ne le sont pas.

**`isolateName` ne suffit pas non plus.** Elle borne l'effet au nom, mais garde U+202E dans la valeur (`isolate-name.test.ts:10`) : à l'intérieur du nom, l'extension reste cachée. Les pièces jointes ont donc le défaut elles aussi, pour un nom affiché avant l'envoi.

**Voulu.** Un nom se lit dans l'ordre de ses caractères : Kesh n'enregistre plus ceux qui le changent, et les retire à l'affichage et au téléchargement des noms déjà enregistrés.

### À l'envoi

Deux fonctions dans `A/document_storage.rs` (`pub(crate)`), tirées de `nom_de_la_piece` :

- `nettoyer_le_nom(brut: &str) -> Option<String>` : retire `is_hidden_in_line`, rogne, remplace `/` et `\` par `_`, borne à 255 octets en gardant l'extension. `None` si rien ne reste, ou seulement des points et des séparateurs.
- `nom_de_la_piece(brut, ext)` : l'emploie, rend `piece.<ext>` pour `None`, met `piece` devant une extension seule, puis borne de nouveau. Ses tests (`journal_entry_documents.rs:821-880`) la suivent, attendus inchangés.

**Chaque import pose son propre repli** quand `nettoyer_le_nom` rend `None` ou que le nom manque.

**Inventaire clos** des endroits qui lisent un nom de fichier venu de l'extérieur :

| Entrée | Aujourd'hui | Geste |
|---|---|---|
| `routes/bank_imports.rs:503-504` | coupe seulement | `nettoyer_le_nom` ; repli `upload.xml`. Retirer `truncate_to_byte_len` et la constante en double (`:384`) si plus rien ne les emploie |
| `routes/provider_imports.rs:926, 952` (PayPal, Stripe) | rogne et coupe | `nettoyer_le_nom` ; repli `default_filename` |
| `routes/wise_imports.rs:298-306`, fichier déposé | rogne et coupe | `nettoyer_le_nom` ; repli `DEFAULT_FILENAME` |
| `routes/wise_imports.rs:384` `entry_name`, entrées du zip | contrôles remplacés par `?` | **garder les `?`** (`import_zip_noms_bornes` l'affirme) et retirer en plus les autres caractères de `is_hidden_in_line` ; `/` conservé, il situe l'entrée |
| `admin_backup/import.rs`, entrées d'un `.keshbackup` (revue P1, L-1) | brut dans cinq messages de refus, écrits au seul journal du serveur (la réponse porte un texte fixe) | `entry_name`, déplacée dans `zip_read.rs`, aux cinq messages ; le nom brut reste pour les comparaisons. Relevé complet au Dev Agent Record |
| `routes/vat_return_documents.rs:144, 198` `nom_d_origine` | contrôles seuls | **rien ici** : « Hors périmètre » |
| `routes/journal_entry_documents.rs:140`, `routes/invoice_original_pdf.rs:251` | fait | rien |
| `inbox_import.rs:391`, dossier d'import | brut | voir ci-dessous |

**Dossier d'import** : le nom **brut** reste celui des chemins (lecture, `failed/`, extension). Le nom **nettoyé** (`nom_de_la_piece`, avec l'extension lue sur le nom brut, `bin` à défaut) va à tout ce qui s'enregistre ou se rend : `store_document` (~`:734`), trace d'audit `reactivated` (~`:654`), `push_outcome` (`:425`). `details.movedTo` reste brut : c'est le nom réel à chercher dans `failed/`.

**Un nom ordinaire ne change pas.** Il sert à reconnaître le format et à choisir un profil bancaire (`detect_import_format`, `filename_pattern`) : le tester.

Hors sujet : `admin.rs` `read_upload` (ne garde aucun nom) et les noms que Kesh engendre.

### À l'écran

**`isolateName`** (`frontend/src/lib/shared/utils/isolate-name.ts`) change une fois pour tous :
- elle **retire** les contrôles de direction : U+061C, U+200E, U+200F, U+202A à U+202E, U+2066 à U+2069 ;
- elle n'entoure plus de U+2068 et U+2069 que le nom qui porte des **lettres** écrites de droite à gauche ;
- un nom ordinaire reste tel quel. Réécrire son commentaire d'en-tête.

Le retrait est une fonction exportée du même fichier, `retirerLaDirection`.

**Au téléchargement**, un ancien nom ne doit pas arriver trompeur sur l'ordinateur : `triggerDownload` (`download.ts:69`) passe le nom par `retirerLaDirection`, et `content_disposition` (`A/document_storage.rs:295`) retire `is_hidden_in_line`, pour les clients de l'API. Un site chacun, qui couvre tous les appelants.

**À l'écran**, appliquer `isolateName` au nom seul, jamais à la phrase entière (seule exception : le libellé d'un justificatif). **Inventaire clos** :

| Domaine | Sites |
|---|---|
| Factures fournisseurs | `R/supplier-invoices/new/+page.svelte:274` ; `import/+page.svelte:433, 455, 527, 587` et `movedTo` `:521` ; `[id]/+page.svelte:1247` ; `[id]/edit/+page.svelte:236` |
| Documents importés | `AttachDocumentPicker.svelte:81, 131` ; `DocumentPreview.svelte:110` (texte alternatif) ; `PdfPages.svelte:189` (nom accessible) |
| Pièces jointes | `F/journal-entries/UnattachedPieces.svelte:146, 156, 165` et `EntryPieces.svelte:302` (noms accessibles des boutons) : `isolateName` aux quatre |
| Dépôt de TVA | **rien ici** : « Hors périmètre » |
| Import bancaire | `bank-import-display.ts:23` (couvre la liste et l'en-tête d'un relevé saisi) ; `R/bank-import/[id]/+page.svelte:68, 164` ; `DeleteBankImportAction.svelte:162` ; `BankImportUpload.svelte:573` |
| Justificatifs | `F/reports/EntryDocumentsViewer.svelte:77` : isoler le **libellé entier**, comme `EntryPieces.svelte` (~`:281`) le fait déjà. Ne pas toucher `entry-documents.ts:177, 187, 196`, dont une branche est celle d'une pièce de TVA : exemption écrite à la garde |
| Wise | `R/reconciliation/wise/+page.svelte:79-83, ~104` ; `F/wise/wise-labels.ts:91-100, 147, 154-160` |
| Factures | `F/invoices/OriginalPdfDialog.svelte:256` ; `ExternalInvoiceFields.svelte:222` |
| Restauration | `F/admin-restore/AdminRestorePanel.svelte:370` |

Rien à faire : `SupplierInvoiceForm.svelte` et `ProviderReviewPage.svelte`, où seul le champ natif du navigateur montre le nom.

**Restent bruts dans l'appelant** : le nom passé à `triggerDownload` (nettoyé dedans), les clés de tri, les valeurs passées de composant à composant. Un `fileName` déjà passé à `DocumentPreview` ou `PdfPages` s'isole **dans** le composant, pas chez l'appelant.

### Tests-gardes

1. **Rust**, `crates/kesh-api/tests/noms_de_fichiers_garde.rs`, sur le modèle de `debug_format_garde.rs` (`source_assainie`) : relève **tout** `.file_name()` de la production de `kesh-api` et le compare à une liste fermée, fichier et nombre. Deux exemptions écrites : `auto_backup.rs:341`, nom d'une sauvegarde de Kesh, et `vat_return_documents.rs:144`, laissé au contributeur. Chaque autre fichier de la liste doit nommer `nettoyer_le_nom` ou `nom_de_la_piece`. Même contrôle pour les noms d'entrée de zip : `.name()` dans `zip_read.rs` (`:175`, un site), et `entry_name` dans `wise_imports.rs`. Un site neuf ou disparu fait rougir. Hors relevé, les tests : `pre_upgrade_backup/tests.rs` (fichier de tests entier, exclu par son nom) et les modules `#[cfg(test)]` de `document_storage.rs`, `auto_backup.rs` et `bank_imports.rs`.
2. **Front**, `frontend/src/lib/shared/noms-de-fichiers-inventory.test.ts` : par l'arbre syntaxique (comme `formulaires-inventory.test.ts`), relève chaque lecture de `originalFilename`, `fileName`, `existingFilename`, `filename`, `filenames`, `archive`, `movedTo` et `file.name`, hors tests ; et `.entry` dans les seuls fichiers de Wise (`F/wise/`, `R/reconciliation/wise/`), le mot étant trop courant ailleurs. Chacune est **sous `isolateName`**, ou figure dans une liste fermée d'exemptions, avec fichier, nombre et motif. Une exemption devenue inutile fait rougir aussi : `VatReturnDocumentsPanel.svelte` en est une, laissée au contributeur. Exemptions prévues dans `wise-labels.ts` : `stringsOf(details?.filenames)` et `const filename = … details.filename` (et `archive`, `existingFilename`) lisent le nom avant l'appel d'`isolateName` ; Vitest en est la preuve.

Angles morts des gardes, à écrire en tête : nom recopié dans une variable d'un autre nom ; `field.file_name` passé comme fonction ; `.entry` hors de Wise ; nom rendu par une fonction (`entryDocumentFileName`).

**Test rouge.**
- Rust, un cas par entrée, avec un nom dont la **vraie** extension est admise par l'entrée : `facture\u{202E}exe.pdf` au dossier d'import, `releve\u{202E}lmx.csv` ou `.xml` aux imports. Un `.exe` serait refusé avant d'être enregistré. Attendu : la valeur enregistrée ou rendue ne porte plus U+202E. Entrées : `bank_imports_e2e`, `paypal_import_e2e`, `stripe_import_e2e`, `wise_import_e2e` (fichier et entrée de zip), `inbox_import_e2e` (nom rendu, nom enregistré, fichier bien retiré du dossier).
- Rust, le repli de chaque import : un nom fait du seul U+200B rend `upload.xml`, `default_filename` ou `DEFAULT_FILENAME`, jamais `piece.…`.
- Rust, `content_disposition` d'un ancien nom à U+202E : aucune de ses deux formes ne le porte.
- `isolate-name.test.ts:10, 15` : attendu `afdp.exe`, sans marque. Un nom à lettres hébraïques reste isolé. Même changement à `EntryPieces.test.ts:135, 566, 568` et `UnattachedPieces.test.ts:506`.
- Vitest, un cas par domaine traité, avec un **ancien** nom rendu par l'API : le rendu **ne porte pas** U+202E et montre `facturefdp.exe`. L'attente « entre U+2068 et U+2069 » ne prouverait rien. Témoin : un nom ordinaire est rendu tel quel.
- `download.test.ts` : l'attribut `download` d'un ancien nom ne porte plus U+202E.

**Guide de l'API** : une phrase, au premier import décrit, et un renvoi ailleurs : « *Depuis la v0.32.0*, le nom d'un relevé importé ou d'un document fournisseur est enregistré sans caractère de contrôle, invisible ou de sens d'écriture. »

**Manuel** : une seule fois, à `M/utilisateur/ecritures-comptables.tex`, sous *Pièces justificatives* (`:515+`), sauf si la règle y est déjà : « Kesh retire du nom d'une pièce jointe, d'un relevé importé et d'un document fournisseur les caractères invisibles et ceux qui changent le sens de lecture : ils ne peuvent plus servir à cacher sa vraie extension. » Renvoi depuis `import-bancaire.tex` et `factures-fournisseurs-et-paiements.tex:1206`.

## Hors périmètre

La TVA ne se touche pas pendant que le contributeur y travaille (consigne du Project Lead, 2026-12-28). À lui signaler :

- **#2287** : `nom_d_origine` (`A/routes/vat_return_documents.rs:198`) coupe un nom long avec son extension. Remède : appeler `nom_de_la_piece` à sa place, une fois la 120-7a entrée. Son test `nom_d_origine_borne_et_propre` (`:557`) garde ses attendus.
- **#2284, part de la TVA** : la même fonction ne retire que les contrôles, pas U+202E ; le même remède la corrige.
- **#2284, à l'écran** : `VatReturnDocumentsPanel.svelte:110, 284, 316, 392` montre le nom sans `isolateName`.

Ne pas retirer ni renommer `FILENAME_MAX_BYTES` et `truncate_bytes` de `provider_imports.rs` : `vat_return_documents.rs` les importe. `triggerDownload` et `content_disposition`, partagés, nettoient aussi le nom d'une pièce de TVA au téléchargement, sans changer un fichier de TVA ; un nom ordinaire y est inchangé.

## Critères d'acceptation

1. Hors dépôt de TVA, aucun nom de fichier reçu n'est enregistré avec un caractère de contrôle, invisible ou de sens d'écriture ; les lettres, accents, chiffres et la ponctuation d'un nom ordinaire sont inchangés (voir les angles morts). Exception : le `?` qui remplace un contrôle dans le nom d'une entrée de zip.
2. Un nom vidé par le nettoyage prend le repli de son entrée.
3. Hors dépôt de TVA, un nom déjà enregistré avec U+202E s'affiche **et se télécharge** dans l'ordre de ses caractères, sans lui.
4. Hors dépôt de TVA, tout nom de fichier affiché passe par `isolateName`, ou figure à la liste fermée d'exemptions ; les deux gardes rougissent sur un site neuf (prouvé par mutation, au Dev Agent Record).
5. Aucun fichier ni texte de TVA n'est modifié.
6. Le manuel et le guide de l'API disent la règle du § 1.

## Pièges des compteurs

- `sitesTotal` (`i18n-keys.test.ts`) : aucun site neuf attendu ; relancer la garde.
- `rendu_avant_apres.rs`, `notice-inventory.test.ts`, `gabarit-inventory.test.ts` : à lancer, non modifiés en principe.

## Recoupements

| Travail | Fichier commun | Suite |
|---|---|---|
| 120-4a | `R/supplier-invoices/[id]/+page.svelte` | un nom : le second arrivé adapte |
| 120-7b | `R/bank-import/` | la liste des imports là-bas, les noms ici |
| 120-7c | `A/inbox_import.rs`, `DocumentPreview.svelte`, `R/supplier-invoices/` | la 120-7a d'abord |

## Tâches

- [x] 0. Rejouer les prémisses et les lignes citées.
- [x] 1. § 1 : les deux fonctions du serveur, les entrées, `content_disposition`.
- [x] 2. La garde Rust.
- [x] 3. § 1 : `isolateName`, `triggerDownload`, écrans, garde du front.
- [x] 4. Greper le symptôme : autre nom venu d'un fichier, affiché ou enregistré.
- [x] 5. Guide de l'API et manuel.
- [ ] 6. Recette visuelle, base de démonstration, captures hors du dépôt : un ancien nom à U+202E, avant et après, sur une liste et un dialogue.
- [ ] 7. Gate complet et E2E sur la tête finale de la 0.32.0.

## Notes de version (à reprendre au CHANGELOG)

- Pièces jointes, relevés importés et documents fournisseurs : les caractères invisibles et ceux qui changent le sens de lecture sont retirés du nom, qui ne peut plus cacher ainsi sa vraie extension. Les anciens noms s'affichent et se téléchargent sans ceux qui changent le sens de lecture.

## Angles morts assumés

- § 1 : les noms déjà enregistrés ne sont pas réécrits en base ; l'API JSON, les exports CSV et les détails du journal d'audit les portent encore.
- § 1 : un nom en hébreu ou en arabe se lit de droite à gauche, comme il se doit ; il est isolé du reste de la ligne.
- § 1 : à l'écran, seuls les contrôles de direction sont retirés d'un ancien nom ; un caractère de largeur nulle y reste, sans rien cacher.
- § 1 : deux fichiers du dossier d'import qui ne diffèrent que par des caractères invisibles ont le même nom au rapport.
- § 1 : `movedTo` rend le nom réel, nettoyé à l'écran : dans `failed/`, le fichier porte encore le caractère retiré.

- § 1 : à l'enregistrement, `is_hidden_in_line` retire aussi U+FE0F et U+200D (« ⚠️ » devient « ⚠ ») et U+200C, employé en persan ; `/` et `\` deviennent `_`. Le nom reste lisible.
- § 1 : un relevé d'un zip de Wise au nom de plus de 255 octets est coupé à la fin et perd son extension (`entry_name`) ; ailleurs, l'extension se garde si elle tient en 16 octets.
- § 1 : un fichier du dossier d'import dont le nom se réduit à une extension (`.pdf`) est nommé `piece.pdf` au rapport, nom absent du dossier ; pour un fichier non traité, aucun `movedTo` ne donne le vrai.

## Questions au Project Lead

Aucune.

## Dev Agent Record

**État au 2026-12-28 : compilé et testé à `60b8580e6`.** Gate ciblé vert ; gate complet et E2E sur la tête finale de la 0.32.0. Aucun E2E n'a tourné sous les yeux du développement, aucune capture n'est faite (tâche 6).

**Par couche.** Serveur : `nettoyer_le_nom` et `nom_de_la_piece` dans `document_storage.rs`, employées par chaque entrée ; `content_disposition` nettoie un ancien nom. Écran : `retirerLaDirection`, `isolateName` réécrite, `triggerDownload`, puis les sites de l'inventaire. Aucun fichier de TVA modifié.

**Écarts à la fiche.**
- Dossier d'import, repli d'un nom vidé : l'extension est toujours `bin`. Lue sur le nom brut, elle ne serait faite que de caractères cachés, et remettrait U+202E dans le nom.
- `EntryPieces.svelte` : le libellé isolé sert aussi aux noms accessibles « Voir » et « Fermer l'aperçu », absents de l'inventaire.
- Garde du front : elle relève aussi une variable du même nom rendue au balisage ou mise dans un objet. Douze fichiers exemptés, dont un homonyme (`group-proposals.ts`).

**Messages d'`admin_backup/` qui citent une valeur venue de l'archive** (`import.rs` seul ; `export.rs` et `manifest.rs` n'en lisent pas).
- Traités par `entry_name` : « entrée inattendue » (formats 1 et 2), « entrée data/ invalide », « table … hors inventaire », « nom de colonne invalide ».
- Laissés, valeur citée en `{:?}`, qui échappe : pièce absente de l'archive, nom de pièce invalide, pièce déclarée deux fois (deux sites), pièce sans référence, pièce référencée absente, écriture d'une pièce, et deux `warn!` de restauration.
- Laissés, valeur déjà validée : `{table}` et `data/{table}.ndjson` après le contrôle d'inventaire ; `files/{…}` après `nom_de_piece_valide`.
- Erreurs de `serde_json`, du zip et de la base (`{e}`) : `serde_json` cite une valeur telle quelle. Traitées en un endroit, au journal : `errors.rs` y écrit le détail d'`InvalidBackupStructure` et d'`AdminFullImportFailed` en `{:?}`, qui échappe sauts de ligne et sens d'écriture, d'où que vienne la valeur. Ce détail ne sort nulle part ailleurs : la réponse et l'écran portent un texte fixe, et l'audit ne l'enregistre pas.
- Laissé, hors sujet : `IMPORT_SCHEMA_MISMATCH` rend `unknownColumns`, des noms de colonnes, tels quels ; l'écran ne montre que la table.

**Tâche 4, symptôme grepé** (`file_name`, `filename`, `original_filename` dans `kesh-api` et `kesh-import` ; les noms de fichiers dans `frontend/src`) : aucun autre site affiché ou enregistré à traiter. Les exports CSV rendent un ancien nom tel quel, comme l'API : angle mort ajouté.

**Résultats, à `60b8580e6` sauf mention.**
- Rouges, chacun sur son assertion, sans erreur de compilation : 8 tests Rust sur 8 (`75eeb51e8`) ; le refus d'une sauvegarde (`7686da8f1`) ; 28 tests du front dans 20 fichiers (`7cfe6bc7c`), dont un parce que `retirerLaDirection` n'existait pas encore.
- Verts : 509 tests de `kesh-api` (bibliothèque filtrée et 12 binaires, gardes de textes comprises), 1 de `kesh-db` (`le_manuel…`) ; Vitest entier, 12 616 tests dans 695 fichiers ; `fmt`, `clippy -D warnings` sur tout l'espace de travail, `check` (0 erreur, 32 avertissements hors des fichiers touchés), `lint-i18n-ownership`, `build`.
- Mutations Rust, toutes tuées : les trois filtres `is_hidden_in_line` retirés ensemble (10 tests rouges) ; `entry_name` retiré de la table, puis de la colonne ; `{:?}` retiré de chacun des deux messages du journal.
- Mutations du front : 39 sites, un par exécution ; 37 tuées. Les 2 survivantes, `EntryPieces.svelte:155` et `:204` (avis d'envoi sans réponse, code antérieur à la story), sont tuées par un test ajouté ensuite. Avec lui, `EntryPieces.test.ts` (53 tests), la garde du front (5) et `check` sont verts ; Vitest entier n'est pas rejoué.
- Gardes. Rust, 5 mutations, 5 rouges : un `.file_name()` neuf, un `.file_names()` neuf, une valeur citée brute, un fichier sans nettoyage, un `entry_name` retiré. Front, 2 mutations, 2 rouges : un site neuf, une exemption périmée.
- Non joués à part : le refus d'une entrée sans `entry_name` (couvert par le rouge de `7686da8f1`), `retirerLaDirection` retiré d'`isolateName` (couvert par le rouge de `7cfe6bc7c`).

## Change Log

- 2026-12-28 : fiche rédigée, puis coupée de la 120-7 ; #2287 ajoutée ; #2284 traitée en premier, comme un P1.
- 2026-12-28 : validation P1 (Sonnet), 0/1/3/8, remédiée. H1 : `isolateName` retire les contrôles de direction ; le téléchargement aussi, ajouté ici. M1 : `nettoyer_le_nom` et repli par entrée. M3 : #2283, #2285 et #2317 sortent vers la 120-7c, avec M2 et L3 à L7. L1, L2 : montage des tests, périmètre des gardes. L8 (tableau de l'epic) : hors de la fiche.
- 2026-12-28 : la TVA sort du périmètre (consigne du Project Lead) : #2287 et la part de #2284 qui touche le dépôt de TVA vont à « Hors périmètre ». **#2284 ne peut donc pas se fermer entièrement avec cette story** : la part de la TVA est à suivre à part.
- 2026-12-28 : validation P2 (Opus), 0/0/0/7, validation terminée. Étape 0 du développement : les sept LOW sont reportés. L1 : critère 3 et phrase du guide bornés hors TVA. L2 : quatre noms accessibles ajoutés à l'inventaire. L3 : critère 1 précisé, exceptions aux angles morts. L4 : note de version bornée au sens de lecture. L5 : exemptions de Wise écrites. L6 : fichiers de tests exclus de la garde Rust. L7 : nom réduit à son extension, aux angles morts.
- 2026-12-28 : code, tests, gardes, guide de l'API et manuel écrits, sans compilation ni exécution. Repli `bin` au dossier d'import (écart déclaré) ; exports CSV ajoutés aux angles morts.
- 2026-12-28 : revue de code P1 (0/0/0/2) puis P2 ciblée (0/0/0/1), remédiées. P1 L-1 et P2 L-1 : cinq refus d'une sauvegarde citent la valeur par `entry_name` ; la garde relève les variables que capture un message. La P2 corrige la prémisse de la P1 : ces messages ne vont qu'au journal du serveur. P1 L-2 : `/`, `\` et 255 octets au guide et au manuel, sans promettre l'extension (angle mort déclaré).
- 2026-12-28 : revue P3 ciblée (0/0/0/1), remédiée en un endroit : le journal écrit le détail d'un import refusé ou échoué en `{:?}`. La phrase de la fiche et la raison donnée par la garde sur `serde_json`, inexactes, sont corrigées.
- 2026-12-28 : compilation et tests (décomptes au Dev Agent Record). Un test ajouté pour deux sites d'`EntryPieces.svelte` que rien ne prouvait. Statut `review` ; restent les captures, le gate complet et l'E2E sur la tête finale de la 0.32.0.
- 2026-12-28 : revue P4 ciblée sur `60b8580e6` (Sonnet), 0/0/0/2, réglée par du texte ; boucle terminée, le dernier code de production est relu. L1 : le « un endroit » de la remédiation P3 ne couvre pas `kesh-db/src/post_restore.rs:738` (`error = %cause`), qui journalise une erreur de la base pendant le rejeu d'après restauration ; angle mort assumé, journal seul, cas non établi. L2 : la raison de la garde pour `e` est bornée : la lecture du schéma (`import.rs:619`) se journalise sans échappement, mais ne cite aucune valeur de l'archive.
