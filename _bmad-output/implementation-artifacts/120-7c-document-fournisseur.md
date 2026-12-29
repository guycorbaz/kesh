# Story 120-7c : le document d'une facture fournisseur (lot de 3 bugs, dont une perte de fichier)

Status: review

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Ni migration, ni route, ni champ, ni code d'erreur neuf, ni calcul de TVA. Un comportement d'API change (§ 1) : ⚠️ aux Notes de version.*

*Sortie de la 120-7a à sa validation : elle en portait déjà les §§ 1, 3 et 4.*

## Story

En tant qu'utilisateur qui garde ses factures fournisseurs dans Kesh,
je veux que le document affiché soit celui d'origine, qu'il ne se perde pas et que Kesh me dise qui peut le rétablir,
afin de pouvoir compter sur ma pièce.

## Comment lire cette fiche

- **§ 2 d'abord, comme un P1** : c'est une perte de données. Les autres sections sont indépendantes.
- **Un commit par section** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire, après la 120-7a.

Chemins : `A` = `crates/kesh-api/src` ; `R` = `frontend/src/routes/(app)` ; `F` = `frontend/src/lib/features` ; `M` = `docs/manual/fr/chapitres`.

| § | Issue | Prio | Production |
|---|---|---|---|
| 1 | #2283 | P2 | `A/routes/imported_supplier_invoices.rs`, textes |
| 2 | #2283, suite | traitée en P1 | `A/inbox_import.rs` |
| 3 | #2285 | non fixée | `R/journal-entries/[id]/+page.svelte` |
| 4 | #2317 | non fixée | quatre textes (`A/errors.rs`, quatre catalogues) |

**Modules touchés : cinq** (`kesh-api`, `kesh-i18n`, factures fournisseurs, documents importés, écritures).

## § 1 — #2283 : un document fournisseur altéré est servi comme l'original

**Défaut.** `serve_document` (`A/routes/imported_supplier_invoices.rs:760-787`) lit le fichier et le sert sans comparer son empreinte. Son commentaire l'assume : « un fichier altéré répond `200` ». Les deux routes l'appellent : document à traiter (`:535`) et document d'une facture (`:559`). Les pièces d'une écriture et celles d'un décompte de TVA, elles, sont contrôlées.

**Voulu.** Un fichier absent ou différent de l'original n'est jamais servi : `410`.

**Correctif.** Dans `serve_document`, après la lecture, comparer `document_storage::sha256_of(&octets[..])` à `row.file_hash` ; différent, `AppError::SourceDocumentGone`. Même forme que `A/routes/vat_return_documents.rs:506-510`. Réécrire le commentaire.

**Pas de code d'erreur neuf** : `410 SOURCE_DOCUMENT_GONE` existe, l'écran le traite déjà, et les routes modèles emploient un seul code pour « absent » et « altéré ».

**Anciens documents : aucun cas sans empreinte.** `imported_supplier_invoices.file_hash` est `CHAR(64) NOT NULL` depuis la migration qui crée la table (`20260629000001…sql:35`), et aucune migration ne l'a changée. Elle est toujours écrite par `store_document`, en SHA-256 hexadécimal minuscule. Tout document intact continue de s'ouvrir ; rien à coder pour les anciens.

**Textes.** « Le justificatif n'a pas été restauré (métadonnées seules) » devient faux pour un fichier altéré. Un même texte remplace les trois clés `error-source-document-gone`, `imported-supplier-invoices-doc-gone` et `imported-supplier-invoices-source-doc-gone` :

| Langue | Texte |
|---|---|
| fr | Le fichier de ce document manque ou n’est plus celui d’origine : un administrateur peut le recopier depuis une sauvegarde. |
| de | Die Datei dieses Dokuments fehlt oder ist nicht mehr die ursprüngliche: Ein Administrator kann sie aus einer Sicherung zurückkopieren. |
| it | Il file di questo documento manca o non è più quello originale: un amministratore può ricopiarlo da un backup. |
| en | This document’s file is missing or is no longer the original: an administrator can copy it back from a backup. |

« Depuis une sauvegarde », et non « restaurer une sauvegarde complète », qui remplacerait aussi les livres.

Replis à changer avec les catalogues : `A/errors.rs:8532`, `F/imported-supplier-invoices/DocumentPreview.svelte:98`, `R/supplier-invoices/import/+page.svelte:364`, `R/supplier-invoices/[id]/+page.svelte:982`.

**Test rouge** (`crates/kesh-api/tests/inbox_import_e2e.rs`) :
- `source_document_nosniff_sur_les_deux_routes_et_fichier_altere` (~2523) affirme aujourd'hui `200` pour un fichier altéré. Attendu : `410 SOURCE_DOCUMENT_GONE` **sur les deux routes**. Le renommer si son nom ment.
- Témoin : fichier intact, `200` et octets identiques, sur les deux routes.
- Le test « present.png » (~2430-2460) pose une empreinte factice et attend `200` : appeler `poser_l_empreinte_reelle` (~2510).
- `invoice_document_status` attend `200` à `:3538` et `:3641`, sur des documents de `staged_document` (`:3396`), à empreinte factice. Poser l'empreinte réelle **dans** `staged_document`, et retirer l'appel devenu double (~2570). ⚠️ Elle écrit les mêmes octets pour tous les fichiers, et `(company_id, file_hash)` est unique : deux appels dans un test (`:3502` et `:3550`, `:3571` et `:3612`, `:3631` et `:3634`) se heurteraient. Ajouter le nom du fichier à la fin des octets.
- Front : `DocumentPreview.test.ts:110-117` et `EntryDocumentsViewer.test.ts:279` citent l'ancien texte.

**Guide de l'API** (`docs/api-external.md:2646` et `:2695`) : `410` aussi quand le fichier ne correspond plus à son empreinte ; « ⚠️ *depuis la v0.32.0* ; `200` auparavant ».

**Manuel** (les PDF se régénèrent à la release) :
- `M/utilisateur/factures-fournisseurs-et-paiements.tex:1204-1205` et `:1378` : « Si le fichier d'un document manque ou n'est plus celui d'origine, Kesh ne l'affiche pas et le dit ; un administrateur peut le recopier depuis une sauvegarde. » À écrire une fois, puis renvoyer. À côté, une phrase pour qui a encore l'original : « Vous avez encore l'original : détachez le document de sa facture s'il y est joint, retirez-le de la liste, puis redéposez l'original ; sans ces gestes, le fichier redéposé est un doublon. »
- `M/administration/sauvegarde-et-restauration.tex:871` et `:994` : reprendre le nouveau message ; de même le commentaire de `F/admin-restore/admin-restore.api.ts:25`.
- Même fichier, après `:41`, une phrase **à part**, car `:41` ne parle que des PDF de factures : « Le document d'une facture fournisseur dont le fichier manque ou est altéré n'est pas servi non plus (`410 SOURCE_DOCUMENT_GONE`) ; il ne se refige pas : recopier son fichier depuis une sauvegarde dans le dossier des documents. »

## § 2 — #2283, suite : la réactivation efface la seule copie saine

**Défaut (perte de données, à traiter comme un P1).** Quand un fichier du dossier d'import a l'empreinte d'un document écarté, Kesh réactive ce document et efface le fichier du dossier (`A/inbox_import.rs:594-665`, `remove_inbox_file`), en supposant la copie archivée en place. Si elle manque ou est altérée, la dernière copie saine disparaît. Trouvé à la validation de la 120-7a (L4).

**Voulu.** Le fichier du dossier n'est effacé que si la copie archivée est intacte ; sinon, il la répare.

**Correctif.** Avant la transaction de réactivation, appeler la fonction existante :

```rust
document_storage::restore_document(
    documents_root, &existing.storage_path, &bytes[..], bytes.len() as u64, &file_hash,
)
```

Elle ne touche pas une copie intacte, écrit une copie absente et remplace une copie altérée, de façon atomique. Les octets sont les bons par construction : c'est leur empreinte qui a trouvé la ligne.
- `Written` ou `Replaced` : `sync_documents_dir_ou_journalise`, puis un `tracing::warn!` avec l'identifiant du document.
- Erreur : `tracing::error!` avec l'identifiant du document et la cause, puis `dispose_failed(…, ERR_FILE_READ_ERROR, None)`, comme pour un archivage manqué. Le document reste écarté et le fichier va dans `failed/` : rien n'est perdu.

**Ne pas employer `store_document`** : il nomme le fichier d'après l'extension reçue. Un `.jpeg` redéposé en `.jpg` laisserait le document sur son fichier altéré.

Un document **non écarté** n'est pas concerné : le doublon part dans `failed/`, sans être effacé.

**Test rouge** (`inbox_import_e2e.rs`, sur le montage d'`import_duplicate_scoped_and_reactivates_discarded`, `:1279`) :
- écarter, **altérer** le fichier archivé, redéposer l'original : document réactivé, et le fichier archivé a de nouveau les octets d'origine. Aujourd'hui, il reste altéré et l'original est effacé.
- même cas, fichier archivé **supprimé**, et redépôt sous l'autre extension (`.jpeg` puis `.jpg`) : le fichier renaît sous le `storage_path` de la ligne.
- écriture impossible, provoquée sans jouer sur les droits (un dossier non vide à la place du fichier archivé) : `failed[]` en `FILE_READ_ERROR`, document toujours écarté, **octets du fichier de `failed/` égaux à l'original**, et **aucune trace `imported_supplier_invoice.reactivated`**.
- témoin : copie intacte, comportement inchangé.

**Manuel** (`M/utilisateur/factures-fournisseurs-et-paiements.tex:1212-1215`, qui décrit le redépôt) : « Redéposer un document écarté le remet à traiter ; si son fichier manquait ou était altéré, Kesh le rétablit. Si Kesh n'a pas pu le rétablir, le fichier est dans `failed/` : ne le supprimez pas, redéposez-le une fois le dossier des documents réparé. »

**Guide de l'API** (`docs/api-external.md`, `failed[]` de l'import et `POST …/discard`) : redéposer un document écarté rétablit son fichier ; si c'est impossible, `FILE_READ_ERROR` et le document reste écarté.

## § 3 — #2285 : deux aperçus du même document sur la page d'une écriture

**Défaut.** Sur l'écriture d'une facture fournisseur, le bloc du haut (`R/journal-entries/[id]/+page.svelte:969-1006`) offre « Voir le document », et le bloc *Pièces justificatives* (`:1121-1129`) offre *Voir* sur le même document.

**Voulu.** Un seul endroit : *Pièces justificatives*. **Aucune décision n'est nécessaire** : le manuel décrit déjà ce bloc comme celui qui montre « le document d'une facture fournisseur », et rien ne se perd. Vérifié au code : la liste des pièces (`crates/kesh-report/src/documents.rs:244-255`) couvre les mêmes écritures, achat et règlement, que le bloc du haut (`find_source_document_of_entry`) ; elle montre même tous les documents d'un règlement groupé.

**Correctif.** Retirer le bouton, l'aperçu et leur état (`:82-83`, `:101-105`, `:328`, `:985-1003`). Garder le bloc et son lien vers la facture sous `{#if entry.sourceDocument}`. Retirer des quatre catalogues `journal-entries-document-view` et `journal-entries-document-preview-close`.

**Test rouge** (`journal-entry-page.test.ts:684-735`) : le lien vers la facture est là, aucun bouton `entry-source-document-view`, aucun appel de lecture du document. Le test « naviguer referme l'aperçu » disparaît avec l'aperçu.

**E2E** (`frontend/tests/e2e/supplier-documents.spec.ts:479-483`) : ouvrir le document par `entry-pieces-view-supplierDocument-<id de la facture>`. Les lignes `:418` et `:436` gardent le bloc.

**Manuel** : `ecritures-comptables.tex:517-521` est déjà juste ; `factures-fournisseurs-et-paiements.tex:1363` citait le bouton retiré, corrigé au développement.

## § 4 — #2317 : le message demande au lecteur un geste qu'il ne peut pas faire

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

**Deux autres messages ont le même défaut**, dans les mêmes fichiers. Ils se corrigent ici, sans issue, seule la fin de phrase changeant :

| Clé (repli `A/errors.rs`) | Langue | Nouvelle fin |
|---|---|---|
| `error-invoice-pdf-gone` (`:332`), après « (KESH_DOCUMENTS_DIR). » | fr | Un administrateur peut le restaurer depuis la sauvegarde de ce répertoire ; à défaut, il peut refiger la facture. |
| | de | Ein Administrator kann sie aus der Sicherung dieses Verzeichnisses wiederherstellen; andernfalls kann er die Rechnung neu festschreiben. |
| | it | Un amministratore può ripristinarlo dal backup di questa directory; in alternativa, può fissare di nuovo la fattura. |
| | en | An administrator can restore it from the backup of that directory; failing that, they can refreeze the invoice. |
| `error-journal-entry-document-gone` (`:7110`), après le deux-points | fr | un comptable ou un administrateur peut joindre de nouveau le même fichier à une écriture ; un administrateur peut aussi le recopier depuis une sauvegarde. |
| | de | Ein Buchhalter oder ein Administrator kann dieselbe Datei erneut an eine Buchung anhängen; ein Administrator kann sie auch aus einer Sicherung zurückkopieren. |
| | it | un contabile o un amministratore può allegare di nuovo lo stesso file a una registrazione; un amministratore può anche ricopiarlo da un backup. |
| | en | an accountant or an administrator can attach the same file to an entry again; an administrator can also copy it back from a backup. |

Le mot « refiger » reste dans le premier (`invoice_frozen_pdf_e2e.rs:640` l'exige), et `error-invoice-pdf-gone-cancelled` ne change pas : il ne donne aucun ordre.

L'avertissement de `F/invoices/invoice-warnings.ts:117` (« Joignez-… ») ne s'affiche qu'à qui peut écrire : inchangé.

**Test rouge** (`crates/kesh-api/tests/invoice_original_pdf_e2e.rs`) :
- `:1181` (`INVOICE_PDF_GONE`) exige aujourd'hui « joignez de nouveau » : il exige « un comptable ou un administrateur peut aussi joindre de nouveau » et l'absence de « Restaurez » et de « joignez » ;
- `:1328` (`INVOICE_ORIGINAL_PDF_MISSING`) exige « Joignez-lui » : il exige « Un comptable ou un administrateur peut » et l'absence de « Joignez » et de « restaurez » ;
- `invoice_frozen_pdf_e2e.rs:640` : y ajouter « Un administrateur peut le restaurer ».

`textes_coherents` compare repli et catalogue français, pas les autres langues : relire les seize textes à la main.

**Manuel** : `facturation.tex:965` dit déjà qui peut joindre.

## Hors périmètre

La TVA ne se touche pas pendant que le contributeur y travaille (consigne du Project Lead, 2026-12-28). À lui signaler :

- `error-vat-return-document-gone` a le défaut du § 4 : il dit à tous « restaurez la sauvegarde complète ». Repli `A/errors.rs:7206` ; catalogues `crates/kesh-i18n/locales/` : `fr-CH/messages.ftl:7003`, `de-CH:6901`, `it-CH:6902`, `en-CH:6907`. Le manuel dit de même à `M/utilisateur/rapports-comptables.tex:912`.

## Critères d'acceptation

1. Un document fournisseur dont le fichier a changé répond `410 SOURCE_DOCUMENT_GONE` par les deux routes ; intact, il s'ouvre, quel que soit son âge.
2. La réactivation d'un document écarté n'efface le fichier du dossier d'import que si la copie archivée est intacte, au besoin après l'avoir rétablie.
3. Si la copie archivée ne peut pas être rétablie, le document reste écarté et le fichier déposé est conservé.
   Revue P1 : il n'est effacé, à la réactivation comme à l'import neuf, que si la synchronisation du dossier des documents n'a pas signalé de panne et si c'est encore le fichier lu ; sinon il est gardé (`failed/`), ou laissé en place s'il a été remplacé. Le rapport dit de garder un fichier sain.
   Kesh refuse de démarrer quand `KESH_DOCUMENTS_DIR` désigne le dossier de `KESH_INBOX_DIR`, ou son sous-dossier `failed/`.
4. La page d'une écriture n'offre qu'un aperçu du document fournisseur, et garde le lien vers la facture.
5. Aucun des quatre messages du § 4 ne demande au lecteur un geste réservé à un autre rôle, dans les quatre langues.
6. Le manuel et le guide de l'API disent les règles des § 1 et 2.

## Pièges des compteurs

- `sitesTotal` (`i18n-keys.test.ts`, 6687 à la lecture) : le § 3 retire deux sites, les revues P1 et P2 en ajoutent trois. Relever la valeur par la garde, jamais par soustraction.
- `i18n-un-repli-par-cle.test.ts` : le texte neuf du § 1 se change à **tous** ses sites à la fois.
- `textes_coherents.rs:1346` : `error-source-document-gone`, repli et catalogue ensemble ; de même au § 4.
- `rendu_avant_apres.rs`, `notice-inventory.test.ts`, `gabarit-inventory.test.ts` : à lancer, non modifiés en principe.

## Recoupements

| Travail | Fichier commun | Suite |
|---|---|---|
| 120-7a | `A/inbox_import.rs`, `DocumentPreview.svelte`, `R/supplier-invoices/` | la 120-7a d'abord |
| 120-7b | catalogues, `i18n-keys.test.ts` | le second arrivé recompte |
| 120-4a | `R/supplier-invoices/[id]/+page.svelte` | un texte : le second arrivé adapte |

## Tâches

- [x] 0. Rejouer les prémisses et les lignes citées.
- [x] 1. § 2, puis § 1, § 3 et § 4 : test rouge, correctif, manuel, un commit chacun.
- [x] 2. Greper chaque symptôme : autre lecture de fichier sans contrôle d'empreinte, autre effacement d'une copie sans contrôle de l'archive, autre message qui ordonne à tous (celui de la pièce de TVA excepté, voir « Hors périmètre »).
- [x] 3. Compteurs recomptés depuis la source ; guide de l'API et manuel.
- [ ] 4. Recette visuelle, base de démonstration, captures hors du dépôt : avis du document altéré, page d'une écriture d'achat.
- [ ] 5. Gate complet et E2E sur la tête finale de la 0.32.0.

## Notes de version (à reprendre au CHANGELOG)

- ⚠️ Démarrage : Kesh refuse de démarrer si `KESH_INBOX_DIR` et `KESH_DOCUMENTS_DIR` désignent le même dossier, même par un lien ou deux montages, ou si les documents sont dans le sous-dossier `failed/` de l'import. L'import y effaçait des documents archivés. Avant la mise à jour, contrôlez ces deux dossiers ; s'ils sont communs, gardez celui des documents et donnez-en un autre à l'import. Les réglages fournis sont corrects.
- ⚠️ API : `GET /imported-supplier-invoices/{id}/source-document` et `GET /supplier-invoices/{id}/source-document` répondent `410 SOURCE_DOCUMENT_GONE` quand le fichier enregistré n'est plus celui d'origine ; ils le servaient auparavant.
- Dossier d'import : redéposer un document écarté rétablit son fichier s'il manquait ou était altéré. Jusqu'ici, Kesh effaçait la copie déposée sans le vérifier.
- Dossier d'import : Kesh n'efface plus un fichier importé si le disque signale une erreur à l'écriture du document ; il le garde alors dans `failed/` et le rapport le dit (API : `accepted[].movedTo`, `failed[].details.keepFile`, ajouts). Un fichier remplacé pendant l'import n'est plus effacé.
- Écriture d'une facture fournisseur : le document s'ouvre à un seul endroit, *Pièces justificatives*.
- Fichier introuvable : le message dit qui peut le joindre ou le restaurer.

## Angles morts assumés

- § 1 : redéposer le fichier d'un document **non écarté** ne le répare pas : c'est un doublon, rangé dans `failed/`. Le rapport dit alors de garder le fichier déposé, et comment rétablir le document (revue P2). Un administrateur recopie le fichier depuis une sauvegarde ; sans sauvegarde, un Comptable détache au besoin le document, le retire de la liste et redépose l'original (§ 2). Le manuel le dit.
- § 2 : la réparation n'est pas dans la trace d'audit, mais au journal du serveur ; les octets sont ceux que la ligne déclare.

- Synchronisation : un système de fichiers qui ne sait pas synchroniser un dossier (EINVAL, ENOTSUP ou EOPNOTSUPP, ENOSYS : certains partages réseau) n'est pas tenu pour une panne. Le fichier déposé y est effacé comme avant, avec un avertissement au journal par démarrage ; une coupure juste après peut y perdre la copie archivée.
- Remplacement : entre le contrôle d'empreinte et l'effacement reste un instant sans garantie.
- Le refus d'un chemin hors du dossier d'import porte aussi `keepFile` et le texte « lire ou enregistrer », imprécis pour lui ; cas pratiquement inatteignable, sans perte.
- Si le déplacement vers `failed/` échoue après une synchronisation refusée, le fichier reste dans le dossier ; l'erreur est au journal, le rapport ne la dit pas.
- Une course (doublon) survenue après une synchronisation refusée garde le texte du doublon, « supprimez-le à la main ».
- Dossiers contrôlés au démarrage seulement : un montage changé ensuite, ou un dossier impossible à créer à ce moment, n'est plus comparé.

## Questions au Project Lead

Aucune.

## Dev Agent Record

**État au 2026-12-28 : écrit d'abord sans compiler, puis compilé et joué** (résultats ci-dessous). Par section, un commit de test, puis un commit de correctif ; ordre : § 2, § 1, § 3, § 4.

**Prémisses rejouées au code, après la 120-7a** : toutes tiennent, sauf celle du manuel au § 3 (ci-dessous).

**Écarts à la fiche.**
- § 3 : le manuel des factures fournisseurs citait le bouton « Voir le document » de la page d'une écriture ; il renvoie maintenant à *Pièces justificatives*.
- § 3 : un test de plus ouvre le document par *Pièces justificatives*, pour prouver que rien ne se perd. Il doit être vert avant comme après le correctif.
- § 1, manuel : la fin de phrase du LOW 2 sur le doublon n'est pas reprise ; le paragraphe *Retirer de la liste*, juste dessous, le dit déjà.
- § 4 : une assertion de plus sur `error-journal-entry-document-gone` (`journal_entry_attachments_e2e.rs`), qui n'avait pas de test.

**Remédiations des revues P1 à P4.**
- M1 : une seule synchronisation, dont le résultat est gardé (`store_document_synchronise`, ajoutée aux deux gardes d'inventaire des écrivains) ; une seule fonction efface un fichier importé (`ranger_apres_import`), pour les trois issues.
- Une erreur « non pris en charge » n'est pas une panne : `synchronisation_non_prise_en_charge` classe l'erreur, l'effacement reste normal.
- Revue P2, M1 : le doublon d'un document dont la copie archivée manque ou est altérée porte aussi `keepFile` ; l'écran dit de garder le fichier et comment rétablir. Pas de réparation d'office. L1 : la panne se journalise dès qu'elle est connue (`synchronisation_en_panne`), sans test propre.
- Revue P3, L3 : tout `FILE_READ_ERROR` porte `keepFile` (posé par `dispose_failed`) ; un seul texte neutre, « lire ou enregistrer », remplace celui de la P1.
- L4 : la même fonction compare l'empreinte avant d'effacer.
- L3 : écart à l'en-tête « ni champ neuf » : `accepted[].movedTo` et `failed[].details.keepFile`, tous deux facultatifs. L'écran ajoutait « supprimez-le à la main » à un fichier sain ; il dit maintenant de le garder (deux clés, quatre langues).
- L5, constat au code : avec un dossier commun, un document écarté est vu « intact » puis son seul fichier est effacé ; un document non écarté est vu en doublon et son fichier archivé part dans `failed/`. Le balayage ne lit qu'un niveau : l'un dans l'autre est admis. Le contrôle compare les chemins résolus et l'identité du dossier (deux montages Docker) ; il crée les dossiers absents, ce que le manuel promettait déjà.
- Tests : la synchronisation est refusée par les droits (`0o300`), sans crochet de production ; sous root, ces tests échouent en le disant. Le cas de deux montages d'un même dossier n'est pas testé.

**Tâche 2, symptôme grepé** (`crates/kesh-api/src`, catalogue français).
- Lecture sans contrôle d'empreinte : aucune autre (relevé des appels de `read_document` et d'`open_document`).
- Effacement : `remove_inbox_file` n'a plus qu'un appel, dans `ranger_apres_import` (deux avant la revue P1).
- Message qui ordonne à tous : aucun autre, hors celui de la pièce de TVA. `reports-nav-documents-original-missing` a déjà sa variante de lecture (`entry-documents.ts:219`) ; `error-invoice-pdf-integrity` ne sort que du refigeage, réservé à l'Administrateur.

**Compilé et joué sur le serveur d'exécution** (tête `970606e42`, périmètre : les binaires nommés).
- Rouges vus sur chaque commit de test, pour la raison attendue. Échecs Rust : § 2, 3 ; § 1, 1 ; § 4, 4 ; P1, 5 ; EINVAL, 1 ; P2, 2 ; P3, 1. Échecs Vitest : § 1, 1 ; § 3, 1 ; P1, 2 ; P2, 1 ; P3, 2. Celui des dossiers communs est un défaut de compilation : sa fonction n'existait pas encore.
- Verts : `kesh-api` (`--lib`, `inbox_import_e2e`, `demarrage_dossiers`, `demarrage_mariadb`, les deux binaires de PDF de facture, `journal_entry_attachments_e2e`), 1300 passés, 6 ignorés ; gardes de textes et du manuel, 142 et 1 passés ; `fmt` ; `clippy -p kesh-api --all-targets` ; `lint-i18n-ownership` ; les quatre fichiers Vitest touchés, 166 passés.
- Quinze mutations, jouées par groupes de tests disjoints, toutes tuées : synchronisation ignorée ; EINVAL tenu pour une panne ; toute erreur tolérée ; empreinte ignorée ; `restore_document` retiré, puis remplacé par `store_document` ; erreur de réparation avalée ; `keepFile` retiré, côté serveur et côté écran ; doublon muet ; document altéré servi ; dossiers comparés par leur texte ; `failed/` admis ; contrôle retiré de `main.rs` ; avertissement de l'écran retiré.
- Vitest entier : deux gardes d'inventaire rougies par la story, recomptées ensuite (631 clés du domaine, trois lectures de `movedTo` inscrites).
- Vitest entier, le reste : 12604 passés, 3 échecs (les deux gardes, et `VatRecodingScreen.test.ts` qui a dépassé son délai) ; 2 fichiers non chargés, `copy-pdfjs-assets.test.ts` et `pdf-reader.test.ts`, faute de `pdfjs-dist` sur le serveur. `npm run check` y rend une erreur, la même absence : il n'est donc pas prouvé vert.
- Second lot, tête `1bc5e994e`, 2026-12-29 : les deux gardes recomptées et `i18n-keys.test.ts`, 20 passés ; `VatRecodingScreen.test.ts` joué seul, 51 passés (le test en délai dépassé prend 2,3 s).

**Reste à prouver.**
- `npm run check`, `build`, `pdf-reader.test.ts` et `copy-pdfjs-assets.test.ts`, captures (tâche 4).
- Gate complet et E2E sur la tête finale de la 0.32.0. Specs à lire d'abord : `supplier-documents`, `inbox-import`, `entry-pieces`, puis `document-preview-readonly` et `backup-restore-new-install`.
- Non testables : une coupure de courant, les lignes du journal du serveur, deux montages d'un même dossier.

## Change Log

- 2026-12-28 : fiche ouverte par la remédiation de la passe 1 de la 120-7a (Sonnet, 0/1/3/8), avec #2283, #2285 et #2317. M2 : second test rouge du § 4. L3 : `staged_document`. L4 : § 2, neuf. L5, L6 : texte du `410` et phrase à part au manuel. L7 : deux messages de plus au § 4 ; le troisième, sur une pièce de TVA, est sorti le même jour (« Hors périmètre »). Écarts avec la commande d'origine : § 1 sans code d'erreur neuf (`SOURCE_DOCUMENT_GONE` existe) et sans cas « ancien document sans empreinte » (colonne `NOT NULL` depuis l'origine). **Le § 2 et les deux messages ajoutés n'ont encore été relus par aucune passe.**
- 2026-12-28 : validation P2 (Sonnet, contexte frais), 0/0/0/5, validation terminée ; elle a relu le § 2 et les messages ajoutés. Étape 0 du développement : les cinq LOW sont reportés. L1 : refus de réparation journalisé, et phrase du manuel sur `failed/`. L2 : réparation sans sauvegarde d'un document non écarté, au manuel et à l'angle mort. L3 : deux citations de l'ancien message ajoutées au § 1. L4 : le § 2 a sa phrase au guide de l'API. L5 : deux attendus de plus au test d'échec.
- 2026-12-28 : §§ 2, 1, 3 et 4 écrits, sans compilation ni exécution. Écarts au Dev Agent Record.
- 2026-12-28 : revue de code P1 (0/0/1/5), remédiation écrite, sans compilation ni exécution : M1, L1, L2, L3, L4, et L5 repris dans la story ; puis, sur demande, l'exception des systèmes de fichiers qui ne savent pas synchroniser un dossier. Le détail est au Dev Agent Record.
- 2026-12-28 : revue de code P2 (0/0/1/4), remédiation écrite, sans compilation : M1 (doublon d'un document abîmé : garder le fichier), L1 à L4.
- 2026-12-28 : revue de code P3, ciblée (0/0/0/3), les trois LOW corrigés, sans compilation : fichier illisible à garder, document à joindre de nouveau, phrase du manuel sur `failed/`.
- 2026-12-28 : revue de code P4, ciblée (Haiku, 0/0/0/3), boucle terminée. L-a : angle mort écrit. L-b : troisième cas nommé au guide de l'API. L-c, sans suite : ce fichier a été lu et importé, il est donc sain.
- 2026-12-28 : compilé et joué sur le serveur ; deux gardes d'inventaire du frontend recomptées. Aucun code de production changé depuis la passe P4.
- 2026-12-29 : second lot vert, statut `review`. La branche d'epic porte déjà le code de cette story (fusion à `970606e42`) et y a recompté les deux gardes : à la fusion de la fin de branche, garder pour ces deux fichiers la version de l'epic. Gate complet et E2E sur la tête finale de la 0.32.0.
