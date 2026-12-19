# Charte de l'interface — écarts, écran par écran

*Rédigé le 2026-12-10 (Opus 5.5), contre `charte-interface.md` du même jour. Planification seulement : aucun code, aucune écriture sur GitHub.*

## Méthode et limites

- **Base** : `main` à `9eba79416` (v0.26.0 et le chapitre Import bancaire), worktree `kesh-charte`. Les composants de l'Epic 100 (`origin/epic/100-socle-interface-suite`, `36f47269c`) ne sont pas dans `main` : un écart qu'ils corrigeront reste compté ici.
- **Relevé au code**, en lecture seule, par quatre relevés parallèles (Ventes ; Achats et Banque ; Comptabilité et Paramètres ; Administration, accès et cadre commun), sur une consigne commune, chaque écart avec fichier et ligne : `kesh-gate-logs/charte-interface/releves/` (`consigne.md`, `ventes.md`, `achats-banque.md`, `compta-parametres.md`, `admin-acces-cadre.md`, et `scan.tsv`, les comptages bruts par route). Le tableau ci-dessous en est la synthèse ; la colonne « Où » donne le fichier et les lignes, relus dans les relevés (`~` : ligne approchée). Abréviations : `R/` = `frontend/src/routes/(app)/`, `F/` = `frontend/src/lib/features/`, `C/` = `frontend/src/lib/components/`, `S/` = `frontend/src/lib/shared/`.
- **Priorités** revues ici, non recopiées : **P2** = l'usage est gêné ou trompé (un bouton que le rôle ne peut pas employer et qui finit en refus, une erreur de chargement présentée comme une liste vide, une liste tronquée sans le dire, un refus qui disparaît avant d'être lu) ; **P3** = incohérence avec la charte ; **P4** = cosmétique. `window.confirm` et les noms accessibles manquants, que les relevés classaient P2, sont ramenés à P3 (rien n'est bloqué ; même barème que l'audit, A-02). Une issue existante garde sa propre priorité.
- **Une ligne = un écart**, ou plusieurs écarts de même nature sur le même écran (les règles sont citées). Décompte en fin de document.
- **Issues** : `gh issue list --state open` lu une fois le 2026-12-10 (798 issues ouvertes), titre par titre ; « — » veut dire qu'aucun titre ne couvre le défaut. Aucune issue n'a été ouverte ni modifiée.
- **Non vérifié** : aucun rendu (l'application n'a pas été lancée : les 368 captures de l'audit du 2026-12-04, v0.24.0, restent la référence visuelle, et la liste des Factures a changé depuis) ; aucun essai au clavier ni au lecteur d'écran ; les dix vues des Rapports relevées par comptage ; les droits réels de quelques routes d'API (lots, profils, règles) inférés de leur place dans `kesh-api/src/lib.rs`.

## Écarts qui traversent tout l'écran

Avant le détail : ce qui revient sur presque chaque écran, et qu'un composant commun réglera en une fois. Ils ne sont pas recopiés à chaque ligne quand ils n'ont rien de propre à l'écran.

| Règle | Constat | Écrans | Composant |
|---|---|---|---|
| EP1 | `<h1>` fait main | les 57 écrans de `(app)` sauf trois (Factures, Factures fournisseurs, Comptes analytiques), et les pages publiques | `PageHeader` (existe) |
| TA1, TA3 | tableaux faits main, sans `scope="col"` | tous sauf Utilisateurs et Exercices (composant sans `scope`) | `DataTable` (Epic 100) |
| TA2 | montants en `font-mono` sans `Amount` | environ 60 fichiers | `Amount` (existe) |
| FO6 | dates saisies dans le champ natif | 28 fichiers, 45 champs | `DateInput` (Epic 100) |
| ME2 | erreurs en toast qui s'efface (`notifyError` 6 s, `toast.error` direct) | toute l'application | 98-7 (Epic 100) |
| CO1 | couleurs brutes de Tailwind et `dark:` | une trentaine d'écrans | `Notice`, `StatusBadge`, garde à créer |
| CO3 | pastilles d'état faites main ou état en texte coloré | une vingtaine d'écrans | `StatusBadge` (existe) |
| BO1 | ordre « Annuler » puis action non tenu | sept écrans à l'envers, cinq avec les boutons à gauche | `FormFooter` (à créer) |
| ME5 | confirmations par `window.confirm`, ou dans la page | neuf fichiers en `window.confirm` (dont `ContactPersonsManager` et `AttachDocumentPicker`), quatre confirmations en ligne | `ConfirmDialog` (à créer) |
| NA4 | gestes d'écriture montrés à la Consultation | quinze écrans | `navigation/droits.ts` (à créer) |

## Écarts par écran
### Ventes

| Écran | Où | Règle | Écart | Prio | Issues |
|---|---|---|---|---|---|
| `/` Accueil | `R/+page.svelte:139,142` | EP1, EP3 | `<h1>` à la main « Tableau de bord », titre d'onglet « Accueil » | P4 | — |
| `/` Accueil | `F/homepage/RecentEntriesCard.svelte:23,39`, `OpenInvoicesCard.svelte:26,46`, `BankAccountsCard.svelte:21,47,82,109` | CO1, TA2 | tuiles en `bg-white`, `text-red-700` bruts ; montants en `font-mono` sans `Amount` | P4 | — |
| `/invoices` | `R/invoices/+page.svelte:422-436` | TA1, TA3 | tableau à la main, sans `scope` ; tri par `<th onclick>`, impossible au clavier | P3 | #1974, #1975 |
| `/invoices` | `R/invoices/+page.svelte:206-210,419-420` | TA7 | une erreur de chargement s'affiche « Aucune facture. » | P2 | #1987 |
| `/invoices` | `R/invoices/+page.svelte:308` | NA4, BO7 | « + Nouvelle facture » montré à la Consultation, qui ne peut pas créer | P2 | #1986 |
| `/invoices` | `R/invoices/+page.svelte:441-443,462-476` | TA8, TA9 | une ligne ne s'ouvre que par l'icône œil ; icônes sans bulle d'aide | P3 | — |
| `/invoices` | `R/invoices/+page.svelte:372,386` | FO6 | filtres « Depuis » / « Jusqu'à » en date native | P3 | #1897 |
| `/invoices` | `R/invoices/+page.svelte:208,270,273` | ME2 | erreurs en toast qui s'efface | P3 | #1893 |
| `/invoices/new`, `/invoices/[id]/edit` | `R/invoices/new/+page.svelte` (aucune garde) ; `[id]/edit/+page.svelte:48-58` (garde présente) | NA4 | `/invoices/new` sans garde : la Consultation remplit tout avant un 403 | P2 | — |
| `/invoices/new`, `/[id]/edit` | `R/invoices/new/+page.svelte:9`, `[id]/edit/+page.svelte:47` | EP1 | `<h1>` à la main | P4 | #1973 (déploiement) |
| `/invoices/new`, `/[id]/edit` | `C/invoices/InvoiceForm.svelte:1042,1046` | FO6 | Date et Échéance en date native | P3 | #1897 |
| `/invoices/new`, `/[id]/edit` | `C/invoices/InvoiceForm.svelte:1041-1050,1094,1195-1208,1426,1432,1455,1475` | VO1 | libellés en dur, non traduits (Date, Échéance, Lignes, Annuler, Créer la facture…) | P3 | #1775 |
| `/invoices/new` | `C/invoices/ContactPicker.svelte` | TE7 | aucune création rapide d'un contact depuis la facture (`ContactPicker` cherche seulement) | P3 | — |
| `/invoices/[id]` | `R/invoices/[id]/+page.svelte:1246-1440,1540` | TE3 | pas d'en-tête de fiche : titre « Facture » sans numéro ni client ; jusqu'à onze boutons de même poids | P3 | — |
| `/invoices/[id]` | `R/invoices/[id]/+page.svelte:1254-1258,1282-1290` | NA4, BO7 | « Valider », « Modifier », « Enregistrer un règlement » montrés à la Consultation | P2 | — |
| `/invoices/[id]` | `R/invoices/[id]/+page.svelte:1608-1623,1643-1807` | TA1, TA2 | lignes en tableau à la main ; montants en `font-mono` | P3 | — |
| `/invoices/[id]` | `R/invoices/[id]/+page.svelte:560,589,646,803,902,1032,1077-1101,1148,1179` | ME2 | erreurs (PDF, rappel, e-mail) en toast qui s'efface | P3 | #1893 |
| `/invoices/[id]` | `R/invoices/[id]/+page.svelte:1229,1251-1259,1535-1623` | VO1, VO3 | libellés en dur ; « Refiger le document » | P3 | #1775 |
| `/invoices/due-dates` | `R/invoices/due-dates/+page.svelte:556-582` | TA1, TA3 | tableau à la main, tri au `<th onclick>` (quatre colonnes) | P3 | #1974 |
| `/invoices/due-dates` | `R/invoices/due-dates/+page.svelte:240,552,630-650` | TA4, TA5, TA7 | pagination et vide faits main ; erreur de chargement = liste vide | P3 | #1525 |
| `/invoices/due-dates` | `R/invoices/due-dates/+page.svelte:614` | NA4 | « Régler » montré à tout rôle | P3 | — |
| `/invoices/due-dates` | `R/invoices/due-dates/+page.svelte:389,531,601-602` ; `F/invoices/SettleInvoiceDialog.svelte:408` | FO6, TA2, EP1 | dates natives, montants `font-mono`, `<h1>` à la main | P3 | #1897 |
| `/invoices/reminders` | `R/invoices/reminders/+page.svelte:312,340` | EP1, EP2 | `<h1>` en `text-xl` (autre taille), action principale dans le corps | P4 | — |
| `/invoices/reminders` | `R/invoices/reminders/+page.svelte:126-255,359,371` | TA1, TA5, ME2 | tableau à la main, vide en `<p>`, erreurs en toast | P3 | #1893 |
| `/credit-notes` | `R/credit-notes/+page.svelte:62-66` | TA8 | lignes en `<tr onclick>` : pas de clavier | P3 | — |
| `/credit-notes` | `R/credit-notes/+page.svelte:18` | TA4 | aucune pagination : plafond silencieux de cent avoirs | P2 | — |
| `/credit-notes` | `R/credit-notes/+page.svelte:42-72` | TA1, CO3, TA2 | tableau à la main ; état en texte brut ; total sans `Amount` | P3 | — |
| `/credit-notes/[id]` | `R/credit-notes/[id]/+page.svelte:40,115-157,159-223` | TE3, CO3, TA2 | pas d'en-tête de fiche ; état en texte ; montants sans `Amount` ; libellés en dur | P3 | — |
| `/contacts` | `R/contacts/` (aucun `[id]`) | TE2 | le contact n'a pas de fiche à son adresse : tout est dans une fenêtre | P3 | — |
| `/contacts` | `R/contacts/+page.svelte:904-1245` | TE5 | formulaire de dix-huit champs dans une fenêtre qui défile | P3 | #1985 (propose d'élargir la fenêtre, contraire à la charte) |
| `/contacts` | `R/contacts/+page.svelte:704,865-882` | NA4, BO7 | créer, modifier, archiver montrés à la Consultation | P2 | — |
| `/contacts` | `R/contacts/+page.svelte:845-858,1005-1021,1127` | CO1, CO3 | pastilles Client / Fournisseur faites main, couleurs brutes et `dark:` | P3 | — |
| `/contacts` | `R/contacts/+page.svelte:795-899,834` | TA1, TA4, TA5, TA8 | tableau, pagination, vide faits main ; le nom n'ouvre rien | P3 | #1525 |
| `/contacts` | `R/contacts/+page.svelte:790,894-898,1286` | VO1 | libellés en dur | P4 | #1779 |
| `/contacts` | `F/contacts/ContactPersonsManager.svelte:90` | ME5 | suppression d'une personne de contact par `window.confirm` | P3 | #1526 |
| `/products` | `R/products/` (aucun `[id]`) ; `R/products/+page.svelte:736-904` | TE2, TE5 | pas de fiche ; formulaire de cinq champs dans une fenêtre | P3 | #1832 (prix datés) |
| `/products` | `R/products/+page.svelte:592,693-710` | NA4, BO7 | créer, modifier, archiver montrés à la Consultation | P2 | — |
| `/products` | `R/products/+page.svelte:679-684,823` | CO1, CO3, TA2 | badge « Taux désactivé » fait main, ambre brut ; prix en `font-mono` | P3 | — |
| `/products` | `R/products/+page.svelte:629-731` | TA1, TA4, TA5 | tableau, pagination, vide faits main | P3 | #1525 |
| `/products` | `R/products/+page.svelte:590` | VO1 | titre « Catalogue produits/services », menu « Catalogue » : un seul mot | P4 | — |
| `/open-items` | `F/open-items/OpenItemsScreen.svelte:392,451,465,469,508,516`, `OpenItemsTable.svelte:51,196`, `ProposalsPanel.svelte:56,76`, `LetteringGroupPanel.svelte:77` | CO1 | une dizaine de bandeaux en couleurs brutes | P3 | — |
| `/open-items` | `F/open-items/OpenItemsTable.svelte:60,132-135,160,170-195` ; `OpenItemsScreen.svelte:424` | TA1, TA4, TA2, FO6 | tableau et pagination faits main ; montants `font-mono` ; date native | P3 | — |
| `/open-items` | `F/open-items/LetteringGroupPanel.svelte:62-70` | ME5 | « Délettrer » sans confirmation lue au code (à vérifier) | P3 | — |

### Achats

| Écran | Où | Règle | Écart | Prio | Issues |
|---|---|---|---|---|---|
| `/supplier-invoices` | `R/supplier-invoices/+page.svelte:331-335` | TA8 | lignes en `<tr onclick>` : pas de clavier | P3 | #1976 |
| `/supplier-invoices` | `R/supplier-invoices/+page.svelte:304-327` | TA1, TA3 | tableau à la main sans `scope` ; seul le n° interne se trie | P3 | #1974 |
| `/supplier-invoices` | `R/supplier-invoices/+page.svelte:280-281` | TA7 | erreur de chargement en `<p>` sans `role="alert"` ni « Réessayer » | P4 | — |
| `/supplier-invoices` | `R/supplier-invoices/+page.svelte:228` | VO2 | « Enregistrer une facture » ici, « Nouvelle facture fournisseur » ailleurs | P4 | — |
| `/supplier-invoices/[id]` | `R/supplier-invoices/[id]/+page.svelte:867-881` | TE3, CO3 | pas d'en-tête de fiche ; état en texte brut (la liste a une pastille) | P3 | — |
| `/supplier-invoices/[id]` | `R/supplier-invoices/[id]/+page.svelte:350,402,795` | ME5 | « Annuler le règlement », « Annuler la facture », « Détacher le document » par `window.confirm` | P3 | #1526 |
| `/supplier-invoices/[id]` | `R/supplier-invoices/[id]/+page.svelte:1215-1281` | NA4, BO7 | bloc « Payer la facture » montré à la Consultation | P2 | — |
| `/supplier-invoices/[id]` | `R/supplier-invoices/[id]/+page.svelte:854,1180-1192,1263` | FO6, TA2, ME2 | date de paiement native ; montants sans `Amount` ; erreur en toast | P3 | #1897, #1893 |
| `/supplier-invoices/[id]` | `F/imported-supplier-invoices/AttachDocumentPicker.svelte:77` | ME5 | rattacher un document par `window.confirm` | P3 | #1526 |
| `/supplier-invoices/new`, `/[id]/edit` | `F/supplier-invoices/SupplierInvoiceForm.svelte:1424-1437` | BO1 | pas d'« Annuler » en pied | P3 | — |
| `/supplier-invoices/new` | `F/supplier-invoices/SupplierCreatePanel.svelte:160-212,236-249` | TE7, BO1 | création rapide du fournisseur : huit champs (adresse complète), « Créer » avant « Annuler » | P3 | — |
| `/supplier-invoices/new`, `/[id]/edit` | `F/supplier-invoices/SupplierInvoiceForm.svelte:1138-1200,1212-1217` | AC2, AC3 | « ✕ » de ligne sans nom ; champs de ligne nommés par `placeholder` seul | P3 | — |
| `/supplier-invoices/new`, `/[id]/edit` | `F/supplier-invoices/SupplierInvoiceForm.svelte:960,1019` ; `R/supplier-invoices/new/+page.svelte:224-236` | FO6, EP1 | dates natives ; `<h1>` à la main | P3 | #1897 |
| `/supplier-invoices/import` | `R/supplier-invoices/import/+page.svelte:288` | ME5 | « Retirer de la liste » par `window.confirm` | P3 | #1526 |
| `/supplier-invoices/import` | `R/supplier-invoices/import/+page.svelte:233,240,316,335` | ME2 | erreurs d'import en toast qui s'efface | P3 | #1893 |
| `/supplier-invoices/import` | `R/supplier-invoices/import/+page.svelte:577-598` | BO2, BO4 | quatre boutons de même poids par carte, « Retirer » collé à « Créer une facture » | P3 | — |
| `/supplier-invoices/import` | `R/supplier-invoices/import/+page.svelte:341-349,552-571` | TA4, TA5, CO3 | ni pagination ni `EmptyState` ; pastilles « QR-facture » faites main | P3 | — |
| `/supplier-invoices/import` | `R/+layout.svelte:119-121` ; `R/supplier-invoices/import/+page.ts:13` | NA4 | entrée de menu montrée à la Consultation, renvoyée à l'accueil | P3 | #1883 |
| `/supplier-invoices/import` | `R/supplier-invoices/import/+page.svelte:357-371` | VO3 | « Importer le dossier » ne dit pas quel dossier | P4 | — |
| `/payment-batches` | `R/payment-batches/+page.svelte:177-185` | NA4, BO7 | « Créer un lot de virements » montré à la Consultation | P2 | — |
| `/payment-batches` | `R/payment-batches/+page.svelte:56` | TA4 | aucune pagination : cent lots lus, sans le dire | P2 | — |
| `/payment-batches` | `R/payment-batches/+page.svelte:343-347` | TA8 | lignes en `<tr onclick>` | P3 | — |
| `/payment-batches` | `R/payment-batches/+page.svelte:173-186,285-292` | EP2, BO1 | bouton principal qui bascule en « Fermer » ; pas d'« Annuler » en pied | P3 | — |
| `/payment-batches` | `R/payment-batches/+page.svelte:212,351-372` | CO3, TA2, FO6 | état en texte ; total sans `Amount` ; date native | P3 | #1897 |
| `/payment-batches/[id]` | `R/payment-batches/[id]/+page.svelte:~403-430` | NA4, BO7 | « Confirmer le lot », « Annuler le lot » montrés à la Consultation | P2 | — |
| `/payment-batches/[id]` | `R/payment-batches/[id]/+page.svelte:109` | ME5 | « Annuler le lot » par `window.confirm` (sans la question « déjà transmis à la banque ? ») | P3 | #1526 |
| `/payment-batches/[id]` | `R/payment-batches/[id]/+page.svelte:~280,~296` | VO3 | « EndToEndId », « pain.001 » à l'écran | P3 | — |
| `/payment-batches/[id]` | `R/payment-batches/[id]/+page.svelte:~170-205,~270,~330,~402` | TE3, CO3, TA2, FO6 | en-tête, état, montants, date faits main | P3 | — |

### Banque

| Écran | Où | Règle | Écart | Prio | Issues |
|---|---|---|---|---|---|
| `/bank-accounts` | `R/bank-accounts/+page.svelte` (aucun `authState`) | NA4, BO7 | tous les gestes d'écriture montrés à la Consultation | P2 | — |
| `/bank-accounts` | `R/bank-accounts/+page.svelte:2063` (clé `bank-accounts-confirm-archive`) | VO3 | « Cette action est irréversible v0.1. » à l'archivage | P3 | — |
| `/bank-accounts` | `R/bank-accounts/+page.svelte:1937-2180` | TE5, TE6 | modification, clôture et solde d'ouverture insérés dans une ligne du tableau | P3 | — |
| `/bank-accounts` | `R/bank-accounts/+page.svelte:1752-1759,2059-2073` | BO1 | « Créer » avant « Annuler » (création, modification, clôture, archivage) | P3 | — |
| `/bank-accounts` | `R/bank-accounts/+page.svelte:1861-1913` | BO5, TA9 | cinq boutons texte par ligne ; « Clore » grisé avec un `title` seul | P3 | — |
| `/bank-accounts` | `R/bank-accounts/+page.svelte:1618,1750,1809-1826,1853-1855,2036-2180` | CO1, CO3, TA2 | rouges et gris bruts ; pastilles Principal / Archivé / Clos faites main ; solde en `font-mono` | P3 | — |
| `/bank-accounts` | `R/bank-accounts/+page.svelte:1573-1610,2105` | EP2, FO6 | en-tête fait main, principal sans « + » ; date de clôture native | P3 | — |
| `/bank-import` | `R/bank-import/+page.svelte:14-19,66` | NA4 | zone de dépôt offerte à la Consultation | P2 | — |
| `/bank-import` | `R/bank-import/+page.svelte:61-77` | EP2 | « Saisir un relevé à la main » en lien de texte sous le dépôt | P3 | — |
| `/bank-import` | `F/bank-import/BankImportUpload.svelte:888-908` | BO1 | « Confirmer l'import » avant « Annuler » | P3 | — |
| `/bank-import` | `F/bank-import/BankImportList.svelte:22-47` ; `BankImportUpload.svelte:880` | TA4, TA5, TA2 | historique sans pagination ni `EmptyState` ; montants de l'aperçu sans `Amount` | P3 | — |
| `/bank-import` | `F/bank-import/BankImportUpload.svelte:407-410,436-441` | VO3 | « CAMT.053 » dans la zone de dépôt | P3 | — |
| `/bank-import/[id]` | `R/bank-import/[id]/+page.svelte:164-208` | TA4 | transactions sans pagination (un relevé annuel : des milliers de lignes) | P2 | — |
| `/bank-import/[id]` | `R/bank-import/[id]/+page.svelte:123-130,155-158,191-193` | TE3, CO3, TA2 | titre générique ; état en texte ; montants sans `Amount` | P3 | — |
| `/bank-import/manual` | `F/bank-import/ManualStatementForm.svelte:536-600,865-875` | BO1, AC3 | pas d'« Annuler » ; champs de ligne sans nom accessible | P3 | — |
| `/bank-import/manual` | `F/bank-import/ManualStatementForm.svelte:449,459,538,547` ; `R/bank-import/manual/+page.svelte:~56-62` | FO6, VO3 | dates natives ; « CAMT.053 » | P3 | #1897 |
| `/bank-import/profiles` | `R/bank-import/profiles/+page.svelte` ; `F/bank-import/BankProfileList.svelte:84-98` | NA4, BO7 | « Nouveau profil », « Supprimer » montrés à la Consultation | P2 | — |
| `/bank-import/profiles` | `F/bank-import/BankProfileList.svelte:31` | ME5 | suppression par `window.confirm` | P3 | #1526 |
| `/bank-import/profiles` | `F/bank-import/BankProfileList.svelte:64-65,84-98` | VO3, BO5 | en-têtes « Pattern », « Encodage » ; « Éditer » au lieu de « Modifier » | P3 | — |
| `/bank-import/profiles/new`, `/[id]` | `F/bank-import/BankProfileForm.svelte:336-347` ; `R/bank-import/profiles/[id]/+page.svelte:60-92` | BO1 | ni « Annuler » ni retour ; aucune confirmation après « Mettre à jour » | P3 | — |
| `/bank-import/profiles/new` | `F/bank-import/BankProfileForm.svelte:283-307` | VO1 | noms de colonnes en minuscules, non traduits | P3 | #1776 |
| `/bank-import/profiles/[id]` | `R/bank-import/profiles/[id]/+page.svelte:27,92` | VO1 | « Chargement… », « ID invalide » en dur | P4 | — |
| `/reconciliation` | `F/reconciliation/ReconciliationProposals.svelte:693-710` | NA4, BO7 | « Accepter », « Rejeter » montrés à la Consultation | P2 | — |
| `/reconciliation` | `F/reconciliation/ScoreBadge.svelte:17-24` ; `ReconciliationProposals.svelte:673,683,830-860,961,1090` | CO1, CO3 | pastille de score et badges faits main, couleurs brutes | P3 | — |
| `/reconciliation` | `F/reconciliation/ReconciliationProposals.svelte:894-950` | BO5, TA9 | quatre boutons texte soulignés par ligne, colonne très large | P3 | — |
| `/reconciliation` | `F/reconciliation/ReconciliationProposals.svelte:675-691,745-760` | TA4, TA5 | bouton « jusqu'à 500 » au lieu de la pagination ; vide en `<p>` | P3 | — |
| `/reconciliation` | `F/reconciliation/TransactionSplitModal.svelte:357-575`, `GroupSettlementModal.svelte:747-1139` | TE5 | éclatement et règlement groupé : fenêtres à lignes multiples | P3 | — |
| `/reconciliation` | `R/reconciliation/+page.svelte:48-50` | VO3 | « Propositions automatiques de matching transaction ↔ facture » | P3 | #1915 |
| `/reconciliation` | `F/reconciliation/GroupSettlementModal.svelte:408-411` | ME2 | refus par `toast.error` qui ferme la fenêtre | P3 | #1893 |
| `/reconciliation/rules` | `R/reconciliation/rules/+page.svelte` ; `F/reconciliation/rules/RulesList.svelte:200-230` | NA4, BO7 | « Nouvelle règle », « Archiver » montrés à la Consultation | P2 | — |
| `/reconciliation/rules` | `F/reconciliation/rules/RulesList.svelte:104` | ME5 | archivage par `window.confirm` | P3 | #1526 |
| `/reconciliation/rules` | `R/reconciliation/rules/+page.svelte:~48` | TA4 | deux cents règles au plus, sans le dire | P3 | — |
| `/reconciliation/rules` | `R/reconciliation/rules/+page.svelte:70-87` ; `RulesList.svelte:195-230` | EP1, CO3, BO5 | titre `text-xl font-bold` ; état en texte ; trois boutons texte par ligne | P3 | — |
| `/reconciliation/paypal`, `/wise`, `/stripe` | `F/provider/ProviderReviewPage.svelte:461,550` ; `R/reconciliation/paypal/+page.svelte:88-89` ; `R/+layout.svelte:156-160` | NA4, BO7 | « Importer », « Accepter » montrés à la Consultation ; page ouverte par adresse alors que le menu la cache | P2 | — |
| `/reconciliation/paypal`, `/wise`, `/stripe` | `F/provider/ProviderReviewPage.svelte:390,407,476,503,527,562-694` | CO1, TA1, TA2 | couleurs brutes ; trois tableaux faits main ; montants `font-mono` | P3 | — |
| `/reconciliation/paypal`, `/stripe` | `F/provider-download/ProviderDownloadDialog.svelte:285,297` | FO6 | période du téléchargement en dates natives | P3 | #1897 |
| `/reconciliation/paypal`, `/wise` | `F/provider/ProviderReviewPage.svelte:567` ; `R/reconciliation/wise/+page.svelte:~107` | VO3 | « TXN », « Entrées du zip non lues » | P4 | — |

### Comptabilité

| Écran | Où | Règle | Écart | Prio | Issues |
|---|---|---|---|---|---|
| `/journal-entries` | `R/journal-entries/+page.svelte:167-171` | TA7 | erreur de chargement affichée « Aucune écriture saisie pour l'instant » | P2 | — |
| `/journal-entries` | `R/journal-entries/+page.svelte:581-640,688-731` | TA1, TA4, TA5 | tableau, pagination et vide faits main | P3 | #1525 |
| `/journal-entries` (saisie) | `F/journal-entries/JournalEntryForm.svelte:800-907` | ME3, ME2 | refus métier (période verrouillée, déséquilibre) en `toast.error` qui s'efface | P3 | #1893 |
| `/journal-entries` (saisie) | `F/journal-entries/JournalEntryForm.svelte` (lignes Débit / Crédit) | AC3, AC4 | Débit et Crédit sans nom accessible ; montant invalide signalé par la seule couleur | P3 | #1891, #1892 |
| `/journal-entries` (saisie) | `F/journal-entries/JournalEntryForm.svelte:965,1403-1405,1427` ; `R/journal-entries/+page.svelte:538,552` | CO1, FO6 | cadre d'équilibre en rouge et vert bruts avec `dark:` ; dates natives | P3 | #1897 |
| `/journal-entries` (saisie) | `F/journal-entries/JournalEntryForm.svelte:904,907,1522` | VO2 | « Valider » pour enregistrer (création et modification) ; repli « Erreur lors de la sauvegarde » en dur | P4 | — |
| `/journal-entries/[id]` | `R/journal-entries/[id]/+page.svelte:819-934` | AC6, ME5 | contre-passation et suppression dans des fenêtres faites main, sans piège du focus | P3 | #1848 |
| `/journal-entries/[id]` | `R/journal-entries/[id]/+page.svelte:536,621,662-734` | VO1 | libellés en dur ; journal affiché en code brut | P3 | — |
| `/journal-entries/[id]` | `R/journal-entries/[id]/+page.svelte:674-692` | — | « Contre-passe l'écriture n° … » reçoit l'identifiant, non le numéro (à vérifier ; défaut de contenu, hors charte) | P3 | — |
| `/journal-entries/[id]` | `R/journal-entries/[id]/+page.svelte:535-558,786-801` | TE3, TA2 | pas d'en-tête de fiche ; « Retour » en bouton ; montants `font-mono` | P4 | — |
| `/journal-entries/conversion` | `R/journal-entries/conversion/+page.svelte` (aucune garde) ; `F/journal-entries/ConversionAssistant.svelte:430` | NA4, FO6 | page ouverte à la Consultation (refus au serveur) ; dates natives | P3 | — |
| `/reports` | `F/reports/*View.svelte` | TA1, TA2 | dix vues en tableaux faits main sans `scope` ; environ soixante-dix montants en `font-mono` | P3 | — |
| `/reports` | `R/reports/+page.svelte:1760,1774` ; `F/reports/ReportSelector.svelte:118-244` | CO1 | environ quarante couleurs brutes (sélecteur et vues) | P3 | — |
| `/reports` | `F/reports/ReportSelector.svelte` ; vues du grand livre, des comptes analytiques, de la balance âgée | VO2, EP2 | exports : « Export PDF », « PDF », « Exporter CSV », trois styles de bouton | P3 | — |
| `/reports` | `F/reports/ReportSelector.svelte:157,169` | FO6 | « Du » et « Au » en dates natives | P3 | #1897 |
| `/reports` | `R/reports/+page.svelte:1773` | TA7 | aucun « Réessayer » après une erreur de chargement | P4 | #1728 |
| `/reports` | `R/reports/+page.svelte` (barres d'onglets) | NA6 | trois barres d'onglets faites main | P4 | #1532 |
| `/accounts` | `R/accounts/+page.svelte:226-232,646-648` | TA7 | erreur de chargement : toast, puis « Aucun élément trouvé. » | P2 | — |
| `/accounts` | `R/accounts/+page.svelte:767-940` | TE5 | création (six champs) et modification (cinq) en fenêtre | P3 | — |
| `/accounts` | `R/accounts/+page.svelte:672-700,1010-1040` | CO3, BO4 | pastilles (type, devise, rôle) faites main ; « Archiver » en rouge plein alors qu'il se défait | P3 | #648 |
| `/accounts` | `R/accounts/+page.svelte:518-558,653-754` | TA1, TA5, ME2 | liste en `div` ; vide en `<p>` ; erreurs en toast | P3 | #1893 |
| `/accounts/groups` | `R/accounts/groups/+page.svelte:95-98` | NA4 | page ouverte à la Consultation, refus au « Confirmer » | P3 | — |
| `/accounts/groups` | `R/accounts/groups/+page.svelte:90,234-236,355,395-402,495-501,540` | TA7, CO1, CO3 | erreur de chargement : trois colonnes vides ; pastilles et couleurs brutes | P3 | — |
| `/settings` | `R/settings/+page.svelte:745-752,1464` | TA7 | échec de chargement affiché « Aucune organisation configurée. Complétez l'onboarding. » | P2 | — |
| `/settings` | `R/settings/+page.svelte:1196-1260,1285-1300,1415-1421` | NA4 | cartes Utilisateurs, Taux de TVA, Rappels, Facturation, Modèles, Clés API montrées à des rôles qui ne peuvent pas les ouvrir | P3 | #1884, #1885 |
| `/settings` | `R/settings/+page.svelte:1371-1375` | VO1 | le champ du déverrouillage s'intitule « Verrouiller jusqu'au » | P3 | — |
| `/settings` | `R/settings/+page.svelte:1010-1040,1352,1375,1385` | BO1, BO4, FO6 | « Enregistrer » puis « Annuler » à gauche (cinq fois) ; « Déverrouiller » en rouge plein ; dates natives | P3 | — |
| `/settings/invoicing` | `R/settings/invoicing/+page.svelte:337-372,407-438` | FO4 | refus de format des numéros en toast qui s'efface, rien sous le champ | P3 | #1893 |
| `/settings/invoicing` | `R/settings/invoicing/+page.svelte:454-458` (aucun `+page.ts`) | NA4, TE10 | page ouverte à tous, bandeau ambre brut pour le non-administrateur | P3 | #1885 |
| `/settings/dunning` | `R/settings/dunning/+page.svelte:378-424` | ME5, TE6 | suppression confirmée par une section de la page ; niveau (deux champs) en panneau au lieu d'une fenêtre | P3 | — |
| `/settings/dunning` | `R/settings/dunning/+page.svelte:339,341,412-421` | BO1, TA2, BO5 | « Enregistrer » puis « Annuler » à gauche ; frais sans `Amount` ; « Modifier » en texte | P4 | — |
| `/settings/email-templates` | `R/settings/email-templates/+page.svelte:228-232,318-330` | NA4, CO3 | page ouverte à tous ; pastille Défaut / Personnalisé faite main | P3 | #1885 |
| `/settings/email-templates` | `R/settings/email-templates/+page.svelte:168-182,432,437` | FO4, BO4 | refus en toast ; restauration en rouge brut | P3 | #1893 |
| `/settings/vat-rates` | `R/settings/vat-rates/+page.svelte:157-182,208-230` | ME5, TE6 | désactivation confirmée dans la page ; « Changer le taux » (deux champs) en panneau | P3 | — |
| `/settings/vat-rates` | `R/settings/vat-rates/+page.svelte:92-98,149-181` | CO3, FO6, BO1 | « Actif » en vert brut ; dates natives ; « Annuler » en `ghost` à gauche | P3 | — |
| `/settings/exchange-rates` | `F/exchange-rates/ExchangeRatesScreen.svelte:~188,~430-500` | TA1, EP1 | grille et en-tête faits main | P4 | #1930 |
| `/settings/fiscal-years` | `R/settings/fiscal-years/+page.svelte:179-190` | TA7 | erreur de chargement : toast, puis « Aucun exercice comptable. » | P2 | — |
| `/settings/fiscal-years` | `R/settings/fiscal-years/+page.svelte:~330-340,~590` | BO4, CO3 | « Clôturer » en rouge brut (une réouverture existe) ; pastille Ouvert / Clôturé faite main | P3 | — |
| `/settings/fiscal-years` | `R/settings/fiscal-years/+page.svelte:~790-830` | TE9, TE2 | « Préparer la clôture » et « Réévaluer » : des pages entières dans des fenêtres qui débordent | P3 | #1963 |
| `/settings/fiscal-years` | `R/settings/fiscal-years/+page.svelte:~620-628` | FO6 | dates natives | P3 | #1897 |
| `/settings/opening-balances` | `R/settings/opening-balances/+page.svelte:441,~721,~1052-1072` | ME5, CO1 | validation par `window.confirm` ; couleurs brutes et `dark:` | P3 | — |
| `/settings/opening-balances` | `R/settings/opening-balances/` (aucun `+page.ts`) | NA4 | page ouverte à la Consultation | P3 | #1887 |
| `/settings/projects` (pilote 98) | `R/settings/projects/+page.svelte:~117,~121,~128` | FO6, FO4 | dates natives ; erreur sans champ désigné | P3 | #1977, #1978 |
| `/settings/projects` | `R/settings/projects/+page.svelte:~132-138,~158,~188` | BO1, BO5 | « Enregistrer » puis « Annuler » à gauche ; « Modifier » en texte | P4 | — |
| `/settings/api-keys` | `R/settings/api-keys/+page.svelte:~326-380,~395-430` | ME5, TE6 | révocation confirmée dans une ligne ; création (trois champs) en panneau | P3 | — |
| `/settings/api-keys` | `R/settings/api-keys/` (aucun `+page.ts`) ; `+page.svelte:~388-390` | NA4, CO3 | page ouverte à la Consultation ; état en texte | P3 | — |
| `/settings/api-keys` | `R/settings/api-keys/+page.svelte:~20` | VO3 | « en-tête Authorization: Bearer » dans le sous-titre | P4 | — |

### Administration et accès

| Écran | Où | Règle | Écart | Prio | Issues |
|---|---|---|---|---|---|
| `/users` | `R/users/+page.svelte:73-75,356` | ME2, TA7 | échec de chargement : toast, puis « Aucun utilisateur trouvé. » (faux) | P2 | — |
| `/users` | `R/users/+page.svelte:163,183-192,216-220` | FO4, ME2 | refus de modification (dernier administrateur, conflit, e-mail) en toast qui s'efface, sans message dans la fenêtre | P2 | #1893 |
| `/users` | `R/users/+page.svelte:375-426` | TE5 | « Nouvel utilisateur » : cinq champs dans une fenêtre | P3 | — |
| `/users` | `R/users/+page.svelte` (entier) | VO1 | aucun texte traduit | P3 | #1777 |
| `/users` | `R/users/+page.svelte:417-419,460-462,481-483,511-513` | AC1 | `Dialog.Close` qui enveloppe un `Button` : un bouton dans un bouton (quatre sites) | P3 | — |
| `/users` | `R/users/+page.svelte:324-336,414,508` | CO3, CO1 | « Actif », « Vous », « Désactivé » faits main, vert et rouge bruts | P3 | — |
| `/users` | `R/users/+page.svelte:296-302,311-315,340-350,362-371` | EP2, TA3, TA4, TA5, TA9 | en-tête sans « + » ; pagination et vide faits main ; icônes sans bulle | P3 | #1525 |
| `/audit-log` | `R/audit-log/+page.svelte:220,324` | EP2 | export noyé parmi les filtres | P3 | — |
| `/audit-log` | `R/audit-log/+page.svelte:241,260,276,308,344,355-363,410-436` | TA1, TA4, TA5, FO6, FO8 | tableau, pagination, vide faits main ; dates natives ; `<select>` natifs | P3 | #1897 |
| `/audit-log` | `R/audit-log/+page.svelte:400-403` | VO3 | détail d'une entrée en JSON brut | P4 | — |
| `/export` | `R/export/+page.svelte:59-121` | EP1, CO1, BO2 | titre `font-bold`, double marge ; couleurs brutes ; action en `<button>` brut | P3 | — |
| `/export` | clé `export-global-content-includes` | VO3 | « hash SHA-256 », « metadata.json », « 31 tables » | P4 | — |
| `/admin/backup` | `F/admin-backup/AdminBackupPanel.svelte:62-72,116-127` ; `AutoBackupSection.svelte:257-262` | EP2, ME2 | bouton principal hors de l'en-tête ; échec de téléchargement en toast | P3 | #1893 |
| `/admin/backup` | `F/admin-backup/AdminBackupPanel.svelte:100` ; `AutoBackupSection.svelte:273,503` | VO3 | « KESH_ADMIN_IMPORT_MAX_MB », « docker-compose » dans l'écran | P4 | — |
| `/admin/restore` | `F/admin-restore/AdminRestorePanel.svelte:466` | BO1 | « Annuler » en `ghost` ici, contour ailleurs | P4 | — |
| `/admin/mcp` | `F/mcp-server/McpKeySecretNotice.svelte:26-28` | ME7 | échec de copie de la clé en toast qui s'efface, alors que la clé ne sera plus jamais montrée | P2 | — |
| `/admin/mcp` | `F/mcp-server/McpKeysSection.svelte:330-335,443-478` | BO1, ME5 | « Créer la clé » avant « Annuler » ; révocation confirmée en ligne, action avant « Annuler » | P3 | — |
| `/admin/mcp` | `F/mcp-server/McpKeysSection.svelte:239-243,308-314,369-380,410-418` | TA1, CO3, FO6, EP2 | tableau fait main ; état en texte ; expiration en date native ; « Nouvelle clé » sans « + » | P3 | #1249 |
| `/admin/mcp` | `F/mcp-server/McpSettingsSection.svelte` (clés `mcp-server-guarantee-*`, `mcp-server-warning-*`) | VO3 | « X-Forwarded-For », « 100.64.0.0/10 » à l'écran | P4 | — |
| `/admin/mcp/prompts`, `/[id]`, `/admin/mcp/sends`, `/[id]` | `R/admin/mcp/prompts/`, `R/admin/mcp/sends/` (aucun `+page.ts`) | NA4 | aucune garde : Comptable et Consultation ouvrent la page et reçoivent un 403 | P3 | #1886 |
| `/admin/mcp/prompts`, `/[id]` | `F/mcp-prompts/McpPromptsList.svelte:175-192,212-270` ; `McpPromptDetail.svelte:473-481,769-784` | BO1, CO3, TA1 | « Créer » avant « Annuler » ; pastilles faites main ; tableaux faits main | P3 | #1249 |
| `/admin/mcp/prompts/[id]` | `F/mcp-prompts/McpPromptDetail.svelte:586-594` | BO4 | « Retirer ce prompt » en rouge plein, geste qui se défait | P4 | — |
| `/admin/mcp/sends` | `F/mcp-sends/McpSendsList.svelte:67-106` | CO3, TA4, TA5 | pastille faite main ; ni pagination ni `EmptyState` | P3 | #1525 |
| `/login` | `routes/login/+page.svelte:79-92,138,168,183,217` | VO1 | libellés et messages en dur, la page ne se traduit pas | P3 | #1992 |
| `/onboarding` | `routes/onboarding/+page.svelte:199,203,223,482` | FO4, ME2 | refus de saisie en toast qui s'efface, rien sous le champ | P2 | #1893 |
| `/onboarding` | `routes/onboarding/+page.svelte:560,571` ; `onboarding/+layout.svelte:54` | FO6, AC8 | dates natives ; aucun `<h1>` ; le logo sort de l'assistant | P3 | — |
| `/design-system` | `routes/design-system/` (aucune garde) | NA4 | page de développement ouverte sans connexion en production | P4 | — |

### Cadre commun (menu, en-tête, messages)

| Élément | Où | Règle | Écart | Prio | Issues |
|---|---|---|---|---|---|
| Menu | `R/+layout.svelte:99-237` | NA1 | rangé par fréquence (Quotidien, Mensuel, Administration) ; Administration compte jusqu'à dix-huit entrées | P3 | #1252, tranche 2 sans issue |
| Menu | `R/+layout.svelte:255-263,444` | NA3 | page courante non marquée (aucun `aria-current`) ; sur une fiche, le mauvais groupe reste ouvert | P3 | #1881, #1785 |
| Menu | `R/+layout.svelte:121,172` ; `R/settings/projects/+page.ts:10-12` | NA4 | « Comptes analytiques », « Documents à traiter » montrés à la Consultation, qui est renvoyée à l'accueil | P3 | #1883 |
| Menu | `R/+layout.svelte:156-160,178-182,194-237` | NA4 | pages cachées du menu mais ouvertes : Soldes de départ, Facturation, Modèles d'e-mail, MCP, PayPal / Wise / Stripe | P3 | #1885, #1886, #1887 |
| Menu | `R/+layout.svelte:156-160` | NA5 | PayPal, Wise, Stripe montrés sans tel compte | P3 | #1888 |
| Menu | `R/+layout.svelte:80-84` et chaque `+page.ts` | NA4 | aucune table des droits commune au menu et aux gardes : chaque `+page.ts` a la sienne | P3 | — |
| En-tête | `R/+layout.svelte:44-50,331-337` | NA11 | recherche inerte (toast « bientôt disponible ») | P3 | #1882 |
| En-tête | `R/+layout.svelte:356-360` | NA11 | quatre langues affichées, toutes désactivées | P3 | — |
| En-tête | `R/+layout.svelte:487` | NA10 | aucun lien « Aller au contenu » ; jusqu'à 33 entrées avant le contenu | P3 | — |
| En-tête | `R/+layout.svelte:320-389` | NA12 | aucun lien vers le manuel | P3 | — |
| En-tête | `R/+layout.svelte:348` | VO2 | le menu profil affiche le rôle, non le nom de l'utilisateur | P4 | — |
| Raccourcis | `R/+layout.svelte:52-56` | FO12 | Ctrl+S intercepté (`preventDefault`) et sans effet : aucun écran n'écoute `kesh:save` | P3 | #1164 |
| Bandeaux | `S/components/DemoBanner.svelte:45`, `DegradedBanner.svelte:8`, `IncompleteBanner.svelte:10`, `SessionIdleWarning.svelte:54,69` | ME4, CO1 | bandeaux en couleurs brutes, chacun sa forme | P3 | — |
| Messages | `S/utils/notify.ts:58-60` ; `routes/+layout.svelte:120` | ME2 | toute erreur en toast s'efface (6 s) ; deux voies (`notifyError` 18 fichiers, `toast.error` direct 20) | P3 | #1893 |
| Messages | `C/ui/sonner/sonner.svelte` | P1 | enveloppe `ui/sonner` stylée, importée nulle part | P4 | — |
| Fenêtres | `C/ui/dialog/dialog-footer.svelte:22` | BO1 | `Dialog.Footer` n'impose pas l'ordre : chaque écran l'écrit (sept écrans à l'envers) | P3 | #1526 |

### Écrans sans écart propre

| Écran | Constat |
|---|---|
| `/forgot-password`, `/reset-password` | conformes (libellés reliés, erreurs persistantes) ; gabarit de page recopié entre les pages publiques (P4, #1528) |
| `/setup` | conforme |
| `/onboarding/restore` | les écarts d'`AdminRestorePanel` (voir `/admin/restore`) |
| `/reconciliation/stripe` | ceux de la page commune des prestataires |
| `/invoices/[id]/edit` | ceux de `/invoices/new` ; la garde de rôle y est, expliquée |
| `/supplier-invoices/[id]/edit` | ceux de `/supplier-invoices/new` |

## Décompte

Lignes des tableaux par écran ci-dessus, cadre commun compris (une ligne peut réunir plusieurs écarts de même nature sur un écran ; les écarts transversaux ne sont pas recomptés). Recompté sur ce fichier par :

```sh
grep -E '^\| (`|Menu|En-tête|Raccourcis|Bandeaux|Messages|Fenêtres)' charte-interface-ecarts.md \
  | grep -E '\| P[234] \| [^|]* \|$' | awk -F'|' '{print $(NF-2)}' | sort | uniq -c
```

| Domaine | P2 | P3 | P4 | Total |
|---|---|---|---|---|
| Ventes | 7 | 30 | 6 | 43 |
| Achats et Banque | 11 | 49 | 5 | 65 |
| Comptabilité et Paramètres | 4 | 35 | 8 | 47 |
| Administration, accès et cadre | 4 | 30 | 9 | 43 |
| **Total** | **26** | **144** | **28** | **198** |

**Les P2 sont de quatre sortes seulement** : un geste d'écriture montré à un rôle qui sera refusé (quinze écrans) ; une erreur de chargement présentée comme une liste vide (Factures, Écritures, Plan comptable, Exercices, Paramètres, Utilisateurs) ; une liste tronquée sans le dire (Avoirs, Paiements fournisseurs, transactions d'un relevé) ; un refus ou une information qui disparaît avant d'être lu (Utilisateurs, assistant de démarrage, copie d'une clé MCP). Aucune ne fausse les comptes ; aucune n'est un P1.

**Issues qui couvrent déjà** : 34 numéros cités ; **la plupart des écarts n'en ont aucune**. Deux points d'attention : **#1985** (« fiche de contact : fenêtre élargie ») va contre la charte (TE2, TE5 ; décision Q10 de la charte : remplacée par la fiche à son adresse) ; **#1164** (Ctrl+S sans écouteur) couvre l'écart du raccourci (FO12, Q9).

## Proposition de regroupement

Six epics au plus par vague, six stories au plus chacun, story de solde comprise. **Les défauts de comportement (les P2) entrent par des stories de correction, une issue chacune** (§ *Cadence* du `CLAUDE.md`) ; les écarts de forme d'un même écran se regroupent par écran, une fois le composant posé. Aucune migration, aucun changement de l'API, aucune règle comptable.

**Ordre recommandé** : 1) fin de l'Epic 100 (tableau, `FormField`, `DateInput`, erreurs qui restent) ; 2) epic **Socle, suite** et epic **Corrections P2 de l'interface**, en parallèle (aucun fichier commun hors catalogues) ; 3) Epic 91 (Paramètres, Administration, droits par rôle), puis l'epic **Menu, tranche 2** ; 4) les epics d'écrans, un par domaine du menu, dans l'ordre d'usage de Guy : Ventes, Banque, Achats, Comptabilité, Exercice et réglages.

### Epic « Socle de l'interface, suite » (les composants des règles du 2026-12-10)

| Story | Contenu | Pilote | Couvre |
|---|---|---|---|
| S-1 | `FormFooter` (Annuler puis action à droite, envoi en cours, Ctrl+S) et `PagePanel` | Plan comptable : création et modification passent de la fenêtre au panneau | BO1, BO6, FO12, TE5 ; #1164 |
| S-2 | `ConfirmDialog` et `FormDialog` ; garde des `window.confirm` (ensemble clos de neuf fichiers) | Règles d'affectation, Profils bancaires | ME5, TE6 ; #1526 |
| S-3 | `Notice` (quatre tons) ; garde des couleurs brutes et des `dark:` | les bandeaux du cadre (`DemoBanner`, `DegradedBanner`, `IncompleteBanner`, `SessionIdleWarning`) | ME4, CO1 |
| S-4 | `DetailHeader` (retour, nom, tiers, pastille, action principale, menu « Plus ») et `EntityLink` | fiche d'un avoir | TE3, TA8, CO6 |
| S-5 | `RowActions`, `FilterBar` (filtres dans l'adresse, « Effacer les filtres ») | liste des Avoirs | TA9, TA10 |
| S-6 | solde | — | — |

### Epic « Corrections P2 de l'interface » (stories de correction)

| Story | Défaut | Écrans | Issue |
|---|---|---|---|
| K-1 | « Nouvelle facture » montré à la Consultation | Factures | #1986 |
| K-2 | erreur de chargement présentée comme une liste vide | Factures | #1987 |
| K-3 | même défaut | Écritures, Plan comptable, Exercices, Paramètres, Utilisateurs | à ouvrir, une par écran ; à porter par l'état d'erreur de `DataTable` si l'Epic 100 le livre avant |
| K-4 | liste tronquée sans le dire | Avoirs (100), Paiements fournisseurs (100), transactions d'un relevé | à ouvrir, une par écran |
| K-5 | gestes d'écriture montrés à la Consultation | Contacts, Articles, fiche facture, « Payer » d'une facture fournisseur, lots, comptes bancaires, import, profils, réconciliation, règles, prestataires | à ouvrir, une par écran ; dépend de la table des droits de la 91-1b (NA4) : à placer après elle |
| K-6 | refus qui disparaît avant d'être lu | Utilisateurs, assistant de démarrage, copie d'une clé MCP | à ouvrir ; après la 98-7 |

Plus de six défauts au total : l'epic prend les plus gênants (K-1, K-2, K-4, puis K-3), et les autres passent à la vague suivante. Treize à vingt issues neuves en tout : **à demander à Guy avant de les ouvrir** (plafond d'une trentaine de créations par jour).

### Epic « Menu, tranche 2 » (après l'Epic 91)

| Story | Contenu | Couvre |
|---|---|---|
| M-1 | `navigation/menu.ts` : le menu par domaine (cible C2), sept entrées au plus par groupe | NA1, NA2 |
| M-2 | page courante marquée, groupe de la fiche ouvert, lien « Aller au contenu » | NA3, NA10 ; #1881, #1785 |
| M-3 | retrait de la recherche inerte et du choix de langue désactivé ; lien « Aide » vers le manuel | NA11, NA12 ; #1882 |
| M-4 | onglets de Réconciliation (Banque, PayPal, Wise, Stripe, Règles), PayPal / Wise / Stripe montrés seulement avec un tel compte | NA5, NA6 ; #1888 (onglets à coordonner avec le contributeur) |
| M-5 | onglets d'Importer des relevés (Importer, Saisie manuelle, Profils) et du Plan comptable (Comptes, Groupes) | NA6 |
| M-6 | solde | — |

### Epics d'écrans (un par domaine)

Chaque story passe **un écran en entier** sur la charte (en-tête, tableau, formulaires, messages, couleurs), avec captures avant et après et manuel.

| Epic | Stories | Attente |
|---|---|---|
| **Ventes** | V-1 Factures (liste) et Échéancier ; V-2 Rappels ; V-3 fiche facture (`DetailHeader`, menu « Plus », onglets ; chantier D4) ; V-4 Contacts : fiche à son adresse, création en panneau, création rapide depuis la facture (Q11) ; V-5 Articles : fiche, panneau (avec les prix datés, #1832) ; V-6 solde | V-3 et la page de saisie des factures attendent la TVA du contributeur |
| **Banque** | B-1 Comptes bancaires (formulaires hors des lignes, actions de ligne, pastilles) ; B-2 Importer et historique, fiche d'un relevé ; B-3 Saisie manuelle et profils ; B-4 Réconciliation et règles ; B-5 Postes ouverts ; B-6 solde | pages PayPal, Wise, Stripe : domaine du contributeur, à lui soumettre |
| **Achats** | A-1 Factures fournisseurs (liste, fiche) ; A-2 Documents à traiter ; A-3 Paiements fournisseurs (liste, fiche, vocabulaire du lot) ; A-4 saisie : « Annuler », noms des champs de ligne, création rapide du fournisseur ramenée à trois champs ; A-5 solde | A-4 et la fiche attendent la TVA du contributeur |
| **Comptabilité** | C-1 Écritures (liste, fiche, fenêtres de #1848) ; C-2 Plan comptable et groupes ; C-3 Rapports (tableaux, montants, exports d'un seul libellé) ; C-4 Conversion de devises ; C-5 solde | la saisie d'écriture attend la TVA ; C-3 à coordonner avec l'Epic 92 |
| **Exercice, réglages, administration** | R-1 Exercices (boutons texte de clôture, « Préparer la clôture » en page ou en assistant) ; R-2 Soldes de départ et Cours de change ; R-3 onglets de Paramètres (Facturation, Rappels, E-mails, TVA) ; R-4 Utilisateurs, Journal d'audit, Export ; R-5 Intégrations (Clés API, MCP) ; R-6 solde | après les Epics 91 et 97 ; R-1 avant la première clôture tenue dans Kesh (jalon J9) |

**Hors de ces epics** : les écarts de texte seul (jargon, libellés en dur, « v0.1 ») vont à l'epic de nettoyage de la semaine, regroupés par module (10 à 15 issues par story), sauf quand un epic d'écran touche déjà l'écran.


## Regroupements en onglets (NA8)

*Relevé le 2026-12-10 sur `frontend/src/routes/` (64 pages `+page.svelte`, dont 57 sous `(app)`) et sur le menu, défini dans `R/+layout.svelte:100-240` (`navGroups` : Quotidien, Mensuel, Administration, 36 entrées au plus ; le menu par domaine de NA1 n'existe pas encore). Les adresses « actuelles » sont celles de ces fichiers ; les adresses « cibles » sont une **proposition**, à confirmer par Guy.*

**Forme d'adresse proposée (NA9)** : `/<domaine>/<objet>[/<id>[/<onglet>]]`, avec les domaines de NA1 pour racines (`sales`, `purchases`, `banking`, `accounting`, `fiscal`, `catalog` pour Contacts et articles ; `settings` et `admin` restent). Un onglet est **toujours un segment** : le paramètre `?` ne porte que filtres, tri et page. **Contradiction relevée dans la charte** : TE4 écrivait l'onglet d'une fiche en paramètre (`?onglet=reglements`), alors que NA6 et TE10 parlent d'« adresse propre » (`/settings/organization`) ; et le code actuel des Rapports est en paramètre (`?tab=`, `reports-url.ts:117`) et les écrans Échéancier et Rappels en lient aussi. Je propose le **segment partout** : chaque onglet est une route avec son propre chargement et ses droits (NA4), le menu le rattache au plus long préfixe (NA3), et le paramètre reste libre pour la vue (TA10). TE4 et TE10 sont réécrites ainsi dans la charte ; **c'est à Guy de confirmer**, la charte ne le tranche pas à sa place. Les noms de segments restent en anglais, comme les routes d'aujourd'hui.

### Groupes proposés (neuf)

| Groupe (onglets) | Pages actuelles | Adresse cible | Raison |
|---|---|---|---|
| **Facturation clients** : Factures · Avoirs · Échéancier · Rappels (4) | `/invoices`, `/credit-notes`, `/invoices/due-dates`, `/invoices/reminders` | `/sales/invoices`, `/sales/credit-notes`, `/sales/due-dates`, `/sales/reminders` ; fiches `/sales/invoices/<id>`, `/sales/credit-notes/<id>` | Quatre entrées du menu sur le même sujet (R/+layout.svelte:108-111), consultées ensemble ; l'Échéancier et les Rappels sont des vues des factures. Même rôle. |
| **Achats, documents** : Factures fournisseurs · Documents à traiter (2) | `/supplier-invoices`, `/supplier-invoices/import` | `/purchases/invoices`, `/purchases/inbox`| « Documents à traiter » est la file d'entrée des factures fournisseurs (nom de l'écran changé à la 30-2a, adresse restée). `inbox` est un nom proposé : l'adresse actuelle porte `import`. |
| **Plan comptable** : Comptes · Groupes (2) | `/accounts`, `/accounts/groups` | `/accounting/accounts`, `/accounting/accounts/groups` | Même objet ; « Groupes » n'est aujourd'hui qu'un bouton de la page des comptes (`accounts/+page.svelte:631`). |
| **Réconciliation** : Banque · PayPal · Wise · Stripe · Règles (5) | `/reconciliation`, `/reconciliation/paypal`, `/reconciliation/wise`, `/reconciliation/stripe`, `/reconciliation/rules` | `/banking/reconciliation`, `…/paypal`, `…/wise`, `…/stripe`, `…/rules` | Cible déjà dans la charte (NA6). Trois entrées de menu réservées à Comptable et plus (+layout:157-159), « Règles » dans Administration (+layout:171) : onglets montrés par rôle (NA4) et seulement si un compte existe (NA5). Cinq onglets : sous le plafond. |
| **Relevés bancaires** : Importer · Saisie manuelle · Profils (3) | `/bank-import`, `/bank-import/manual`, `/bank-import/profiles` | `/banking/statements`, `/banking/statements/manual`, `/banking/statements/profiles` ; fiche d'un relevé `/banking/statements/<id>` | Un seul geste : importer un relevé, à la main ou par un profil. « Profils bancaires » est aujourd'hui dans Administration (+layout:170) ; la saisie manuelle n'est qu'un lien dans la page d'import (`bank-import/+page.svelte:69`). `profiles/new` et `profiles/<id>` deviennent un panneau et une fiche (TE2, TE5). |
| **Rapports comptables** : Bilan · Résultat · Balance · Journaux · Grand livre · TVA (6) | `/reports`, onglets `?tab=balance-sheet`, `income-statement`, `trial-balance`, `journals`, `general-ledger`, `vat` | `/accounting/reports/balance-sheet`, … | Les Rapports ont **neuf** onglets (`reports-url.ts:21-31`) : plus que le plafond de NA8. Je propose de les couper en deux groupes (celui-ci et « Analyses »). À coordonner avec l'Epic 92, qui travaille la page. |
| **Analyses** : Dépenses par projet · Retour par projet · Balance âgée (3) | `/reports`, `?tab=project-expenses`, `project-return`, `aged-receivables` | `/accounting/analyses/project-expenses`, `…/project-return`, `…/aged-receivables` | Les trois autres onglets des Rapports : contrôles dédiés (projet, mode ; sans exercice, `reports/+page.svelte:134-138`). |
| **Paramètres** (TE10) : Organisation · Facturation · Rappels · Modèles d'e-mail · Taux de TVA · Cours de change (6) | `/settings`, `/settings/invoicing`, `/settings/dunning`, `/settings/email-templates`, `/settings/vat-rates`, `/settings/exchange-rates` | `/settings/organization`, `/settings/invoicing`, `/settings/dunning`, `/settings/email-templates`, `/settings/vat-rates`, `/settings/exchange-rates` | Aujourd'hui `/settings` est un carrefour de sections qui renvoient par des boutons « Gérer » (`settings/+page.svelte:1248-1457`) et deux entrées du menu en doublon (Facturation, Modèles d'e-mail). Six onglets, le plafond. **Révisé le 2026-12-19 (fiche 91-1a1, décisions de Guy)** : cinq onglets (Organisation `/settings`, Comptabilité, Facturation, E-mails, Utilisateurs), la TVA n'est pas un onglet, Rappels s'ajoute à la 97-1 ; aucune redirection. **À trancher au kickoff** : Facturation et Modèles d'e-mail sont réservés à l'Administrateur (+layout:194-199) ; les autres rôles les voient en lecture seule (TE10) ou pas du tout (NA4). Cours de change seulement en multi-devises (NA5). |
| **Serveur MCP** : Réglages · Envois · Prompts (3) | `/admin/mcp`, `/admin/mcp/sends`, `/admin/mcp/prompts` | `/admin/mcp`, `/admin/mcp/sends`, `/admin/mcp/prompts` ; fiches `…/sends/<id>`, `…/prompts/<id>` | Trois entrées du menu pour un seul sujet (+layout:220-233), tenues ensemble par la story 32-7 ; même rôle (Administrateur). Les adresses ne changent pas. |

### Pages que je propose de NE PAS regrouper

| Page(s) | Adresse actuelle | Raison (règle NA8) |
|---|---|---|
| Paiements fournisseurs | `/payment-batches`, `/payment-batches/[id]` | Autre objet que la facture : un lot a sa propre fiche et son historique ; page ouverte depuis le menu. |
| Exercices comptables | `/settings/fiscal-years` | Page qui vit seule ; son rôle diffère de celui des Soldes de départ. |
| Soldes de départ | `/settings/opening-balances` | Réservé à Comptable et plus (+layout:178-183) et geste rare : un onglet servirait un autre rôle que les Exercices. |
| Comptes bancaires | `/bank-accounts` | Autre objet que les relevés ; page de base ouverte seule. |
| Comptes analytiques | `/settings/projects` | Objet propre, vit seul. |
| Clés d'API | `/settings/api-keys` | Rôle autre que celui du Serveur MCP : la route exige Comptable (en-tête de `api-keys/+page.svelte`), le MCP l'Administrateur. |
| Utilisateurs | `/users` | Administrateur seul ; objet sans voisin. |
| Journal d'audit, Export global | `/audit-log`, `/export` | Deux sujets distincts, vivent seuls ; un onglet « Export » dans un journal d'audit ne se devinerait pas. |
| Sauvegarde complète, Restaurer / Importer | `/admin/backup`, `/admin/restore` | Deux gestes distincts dont l'un écrase la base : on ne les met pas côte à côte comme deux vues. Je soumets à Guy : un groupe « Sauvegarde » (deux onglets) reste possible. |
| Contacts, Articles | `/contacts`, `/products` | Deux objets, chacun avec sa fiche (Q10) ; on ne les consulte pas ensemble. |
| Écritures, Conversion de devises | `/journal-entries`, `/journal-entries/conversion` | La conversion est un geste, non une liste ; elle se lance depuis les Écritures. |
| Postes ouverts | `/open-items` | Vit seul (lettrage). |
| Accueil | `/` | Page d'entrée. |
| Pages hors menu : connexion, mot de passe oublié ou réinitialisé, installation, onboarding (et sa restauration) | `/login`, `/forgot-password`, `/reset-password`, `/setup`, `/onboarding`, `/onboarding/restore` | Hors de l'application connectée ; assistants (TE9), pas des sujets à onglets. |
| Page de démonstration | `/design-system` | Outil interne, pas un écran de l'utilisateur. |

### Ce que le regroupement change au menu et au code

- Le menu actuel compte 36 entrées (`R/+layout.svelte:105-233`, rôles confondus). Regroupées, les entrées fusionnées sont : Factures, Avoirs, Échéancier, Rappels (4 → 1) ; Factures fournisseurs, Documents à traiter (2 → 1) ; Réconciliation, PayPal, Wise, Stripe, Règles d'affectation (5 → 1) ; Importer des relevés, Profils bancaires (2 → 1) ; Paramètres, Facturation, Modèles d'e-mail (3 → 1) ; les trois du Serveur MCP (3 → 1) ; Rapports passe de 1 à 2. Reste **24 entrées** : le groupe de l'Administration actuelle est encore trop long, ce que le menu par domaine (NA1, NA2) règle.
- Chaque changement d'adresse emporte : les liens du menu, `data-testid` des tests E2E (`navTestid` dérive du chemin, +layout:311), les liens croisés (`href="/reports"` des Soldes de départ, `?tab=` de l'Échéancier), **les liens des manuels** et la garde de titres d'onglet (`titres-d-onglet.test.ts`). **Sans redirection** depuis les anciennes adresses (décision de Guy du 2026-12-10).
- Un regroupement relève des epics « Menu, tranche 2 » (M-4, M-5 : Réconciliation, Importer des relevés, Plan comptable) et des epics d'écrans pour les autres ; il suppose `NavTabs` (Epic 91). Le renommage d'adresses d'un domaine se fait **dans une seule story**, avec le manuel et la description de l'API le cas échéant.
