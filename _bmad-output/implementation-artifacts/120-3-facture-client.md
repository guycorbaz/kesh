# Story 120-3 : fiche, saisie et échéancier des factures client (lot de 8 bugs)

Status: review

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Frontend seulement : ni Rust, ni migration, ni changement d'API, ni calcul de TVA.*

## Story

En tant qu'utilisateur qui saisit, règle et suit ses factures client,
je veux que chaque avis dise l'état réel, dans ma langue, et qu'un échec de lecture se voie et se rattrape,
afin de ne pas refaire un geste déjà fait ni croire qu'une donnée n'existe pas.

## Comment lire cette fiche

- **Une section par issue.** Les § 1, 2, 4 et 6 touchent la même page : les faire dans l'ordre de la fiche.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.

Chemins : `R` = `frontend/src/routes/(app)` ; `P` = `R/invoices/[id]/+page.svelte` ; `E` = `R/invoices/due-dates/+page.svelte` ; `C` = `frontend/src/lib/components/invoices` ; `F` = `frontend/src/lib/features`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #1009 | P3 | `P` |
| 2 | #1219 | P4 | `P`, catalogues |
| 3 | #1465 | P3 | `C/InvoiceForm.svelte`, catalogues |
| 4 | #1835 | P3 | `P`, `E`, catalogues |
| 5 | #2047 | P3 | `C/InvoiceForm.svelte`, catalogues |
| 6 | #2138 | P3 | `E`, `P`, `F/invoices/SettleInvoiceDialog.svelte`, catalogues |
| 7 | #2202 | P4 | `P`, `R/invoices/[id]/edit/+page.svelte`, `C/ProductPicker.svelte`, `C/ContactPicker.svelte`, catalogues |
| 8 | #2276 | P3 | `F/reminders/DunningPauseDialog.svelte` |

**Déjà corrigée, à fermer sur preuve : #1713.** L'aperçu ou le téléchargement d'une facture depuis le visualiseur d'une écriture ne fige plus le PDF. Preuves :

- `F/reports/entry-documents.ts:62` : `fetchInvoicePdf(doc.id, { freeze: false })` ;
- serveur : `crates/kesh-api/src/routes/invoice_pdf.rs` (`freeze=false` donne `Usage::Read`) et `issued_invoice_pdf.rs` (`Usage::Read` d'une pièce non figée rend `InvoicePdfNotFrozen`) ;
- tests : `crates/kesh-api/tests/invoice_frozen_pdf_e2e.rs`, section « Lire sans figer » (l. 1354 et suivantes : `sans_figer_une_facture_sans_pdf_est_refusee_sans_rien_ecrire`, `sans_figer_un_pdf_fige_se_lit_a_tout_statut`), et `F/reports/EntryDocumentsViewer.test.ts:242-244` ;
- commit `81ea9c9a9`. Aucun code dans cette story.

## § 1 — #1009 : l'avis d'un règlement survit à un autre geste réussi

**Défaut.** `settleOutcome` (`P:1015`) ne revient à `known` qu'au succès d'un nouveau règlement (`P:1190`). Après un solde, l'annulation d'un règlement, une pause ou une reprise des rappels réussis, l'avis `verify` ou `conflict` décrit un état que la facture n'a plus.

**Voulu.** Un geste réussi qui change la version de la facture efface l'avis devenu sans objet.

**Correctif.** Une fonction, appelée juste après l'affectation de `invoice` au succès de `confirmCancelSettlement`, `submitReassign`, `confirmUnvalidate`, `handleWriteOffConfirm`, `confirmPause` et `confirmResume` :

```ts
function clearSettleNotice() {
	if (settleOutcome === 'verify' || settleOutcome === 'conflict') settleOutcome = 'known';
}
```

- Les états `blocked` et `conflict-blocked` **ne s'effacent pas** : la relecture n'a pas réussi, *Relire* reste le seul geste.
- Pourquoi c'est sûr : chacun de ces gestes incrémente la version (l'annulation d'un règlement aussi, sans condition : `crates/kesh-db/src/repositories/invoice_settlements_write.rs:2283-2309`). Un premier règlement encore en route porterait l'ancienne version et serait refusé en 409. S'il a été écrit avant, l'écran relit la facture et la liste des règlements.
- **`afterReconciliationCancelled`** : l'effacer aussi, mais **seulement si la version de la facture a changé**. Retenir `invoice.version` avant la relecture ; après une relecture réussie, comparer. Annuler un rapprochement annule en général le règlement (version incrémentée, règlement groupé compris) ; un simple retrait du lien ne touche pas la facture, et l'avis reste alors vrai. Relecture en échec : l'avis reste.
- Ne pas l'appeler à l'envoi d'un e-mail, au téléchargement du PDF, au refigeage ni à l'annulation d'un rappel : ils ne prouvent rien sur le règlement.

**Test rouge** (`invoice-settlements-page.test.ts`) : règlement sans réponse, relecture réussie, avis `settle-unknown-outcome` présent ; puis pause réussie ; attendu : avis absent. Un cas par geste, et un cas pour `settle-conflict`. Rapprochement annulé (bouton d'essai `stub-reconciliation-success`, comme dans `invoice-reminder-fees-page.test.ts`) : facture relue à une version neuve, avis absent ; à la même version, ou relecture en échec, avis présent. Témoin : relecture en échec (`blocked`), pause réussie, l'avis et *Relire* restent.

**Manuel** : rien.

## § 2 — #1219 : *Changer le compte analytique* disparaît sans le dire

**Défaut.** `P:674` lit `listProjects(true)` une fois ; en échec, `projectsLoaded` reste faux et le bouton (`P:1662`) n'est pas rendu. Rien ne le dit, seul un rechargement le ramène.

**Voulu.** Le bouton est là ; s'il manque la liste, le clic la relit.

**Correctif.** Retirer `projectsLoaded` de la condition d'affichage. Au clic : liste lue, la fenêtre s'ouvre ; sinon relire `listProjects(true)`, puis poser `projects` et `projectsLoaded` et ouvrir la fenêtre, ou, en échec, `notifyError` (texte ci-dessous) sans ouvrir. Bouton inactif pendant cette relecture. **La fenêtre ne s'ouvre jamais sans la liste** : elle montrerait « — Aucun » à la place du compte actuel (revue P1 de la 36-16a, E-2).

**Test rouge** (`invoice-display-page.test.ts`). Le cas « comptes analytiques non chargés : pas de bouton » (l. 374) affirme l'ancien comportement : le remplacer par trois cas. Lecture en échec : bouton présent ; clic, seconde lecture réussie : fenêtre ouverte, compte actuel montré ; clic, second échec : aucune fenêtre, notification. Les cas « rôle Lecture » et « brouillon » restent.

**Manuel** (`utilisateur/comptabilite-analytique.tex`, § *Changer le compte analytique d'une facture*, règles) : « Si la liste des comptes analytiques n'a pas pu être lue, un clic sur le bouton la relit. En cas de nouvel échec, Kesh le dit et la fenêtre ne s'ouvre pas. »

## § 3 — #1465 : un titre de section s'affiche comme un commentaire

**Défaut.** `C/InvoiceForm.svelte:1844` : `estLigneDeTexte` prend `comment` et `heading` ; un titre se lit « Commentaire — ligne N », s'édite, puis le serveur refuse l'enregistrement (`crates/kesh-api/src/routes/invoices.rs`, type `heading` fermé). Le défaut est latent : aucun écran ne crée de titre aujourd'hui, le type s'ouvrira avec les titres de section.

**Voulu.** Le formulaire dit ce qu'est la ligne et quoi en faire.

**Correctif.** Dans la rangée de texte, si `line.lineType === 'heading'` : nom accessible « Titre de section — ligne N », `<textarea readonly>` sans l'indication de saisie, et dessous la phrase « Kesh ne sait pas encore enregistrer un titre de section : supprimez cette ligne. »

**Pas de refus avant l'envoi.** La 49-1c a voulu que la ligne garde son type au renvoi et que le serveur la refuse en le disant ; le test « AC4 — une ligne heading relue repart heading » (`InvoiceForm.test.ts:2094`) le garde. Cette règle ne change pas : rien n'est converti ni perdu, et la phrase sous la ligne explique d'avance le refus du serveur. La rangée de commentaire et les fiches de lecture ne changent pas.

**Test rouge** (`InvoiceForm.test.ts`) : facture avec une ligne chiffrée et un titre ; attendu : nom accessible, lecture seule, phrase ; la ligne supprimée, l'enregistrement part sans elle. Témoins : un commentaire reste modifiable, sans phrase ; le test de la 49-1c reste vert, inchangé.

**Manuel** : rien (aucun utilisateur ne peut créer cette ligne).

## § 4 — #1835 : « n'a pas pu être relue » pendant la relecture

**Défaut.** `P:1950-1966` et `E:143-148` : l'état `blocked` se pose **avant** la relecture ; l'avis annonce son échec alors qu'elle est en cours (`settleRereading`). L'état `conflict-blocked` distingue déjà les deux.

**Correctif.** Même motif que `conflict-blocked` : si `settleOutcome === 'blocked' && settleRereading`, texte neuf `invoice-settle-unknown-rereading`, et sa jumelle `due-dates-settle-unknown-rereading` avec `{ $number }` à l'échéancier. L'issue ne nomme que la fiche ; l'échéancier a le même défaut et se corrige dans le même commit.

**Test rouge** (`invoice-settlements-page.test.ts`, `due-dates-page.test.ts`) : règlement sans réponse, relecture retenue ; attendu : le texte neutre et pas « n'a pas pu être relue » ; relecture en échec : l'ancien texte et *Relire*.

**Manuel** : rien.

## § 5 — #2047 : les champs d'une ligne n'ont pas de nom accessible

**Défaut.** `C/InvoiceForm.svelte:1868-1882` : description, quantité et prix unitaire d'une ligne chiffrée sont des `<Input>` sans `aria-label` ni `<label>` ; un lecteur d'écran annonce trois champs anonymes.

**Correctif.** `aria-label` sur chacun, à la forme de `invoice-line-vat-code-label` : trois clés neuves avec `{ $n }`. Le taux de TVA (`invoice-line-vat-rate-label`) n'est pas touché : il a un nom, et une garde existante le cite.

**Test rouge** (`InvoiceForm.test.ts`) : deux lignes chiffrées ; `getByRole('textbox', { name: 'Quantité, ligne 2' })` et les deux autres.

**Manuel** : rien.

## § 6 — #2138 : le dialogue de règlement tait l'échec de lecture des comptes

**Défaut.** `E:195-204` et, à l'identique, `P:1160-1170` : `.catch(() => (… = []))`. Le dialogue s'ouvre sans aucune contrepartie, comme si aucun compte n'existait.

**Correctif.**

- Dans chaque page : un état `settleListsError`, une fonction `loadSettleLists()` qui lit les deux listes, efface l'erreur au départ et la pose si l'une échoue ; l'`$effect` l'appelle. Une liste lue se garde même si l'autre échoue. L'effet ne doit rien **lire** de réactif avant le premier `await` (sinon il se relance).
- `SettleInvoiceDialog` : deux props facultatives, `listsError` et `onRetryLists`. Si `listsError`, un `Notice` de ton erreur en tête du dialogue, avec *Réessayer*. *Régler* n'est pas bloqué par l'avis : une contrepartie manquante l'est déjà par la validation du dialogue.
- La saisie (date, montant) survit à la relecture : vérifier que l'effet de réinitialisation ne dépend pas des listes.

**Test rouge** (`due-dates-page.test.ts`, `invoice-settlements-page.test.ts`, test du dialogue) : `listBankAccounts` rejetée : avis dans le dialogue ; *Réessayer* réussi : avis parti, compte proposé, montant saisi gardé. Témoin : deux lectures réussies et vides, aucun avis.

**Manuel** (`utilisateur/facturation.tex`, § du règlement, règles) : « Si les comptes n'ont pas pu être lus, la fenêtre le dit~; \emph{Réessayer} les relit, votre saisie reste. »

## § 7 — #2202 : messages restés en français

**Défaut.** Le formulaire cité par l'issue est **déjà traduit** (tout `InvoiceForm.svelte` passe par `i18nMsg`). Il reste :

| Où | Texte en dur | Clé |
|---|---|---|
| `P:641`, `edit/+page.svelte:18` | Identifiant de facture invalide | neuve : `invoice-error-invalid-id` |
| `P:787` | Erreur lors de la suppression | existante : `invoice-list-delete-error` |
| `P:944` | « — Configurez les comptes par défaut… » | existante : `invoice-error-configuration-required` |
| `P:946-947` | Demandez à votre administrateur… | existante : `invoice-error-configuration-required-non-admin` |
| `P:995` | Erreur lors de la validation | neuve : `invoice-validate-error` |
| `C/ProductPicker.svelte:60` | Erreur de chargement des produits | existante : `product-list-load-error` |
| `C/ContactPicker.svelte:53` | Rechercher un contact… (valeur par défaut) | existante, employée nulle part : `invoice-contact-picker-placeholder` |

**Correctif.** Remplacer chacun par `i18nMsg`, repli **identique au catalogue fr-CH** (`i18n-un-repli-par-cle.test.ts`) : deux textes changent donc un peu en français. À `P:944`, garder la forme « message du serveur — consigne ». Dans `ContactPicker`, rendre `placeholder` facultatif sans défaut et choisir le texte au rendu, pour qu'il suive un changement de langue.

**Test rouge** : étendre `F/invoices/ecrans-facture-i18n.test.ts`, dont l'en-tête déclare ces messages en angle mort : une liste fermée des sept textes, cherchés dans la source des trois écrans et des deux sélecteurs (déjà lus par la garde), une fois retirés les commentaires **et les replis d'`i18nMsg`** (les deux premiers arguments littéraux de chaque appel). Le retrait est nécessaire : après le correctif, le repli porte souvent le texte même qu'on cherche. Sonde sur source synthétique : `x = 'Erreur lors de la suppression'` est vu, `i18nMsg('c', 'Erreur lors de la suppression')` ne l'est pas. Retirer de l'en-tête l'angle mort levé.

**Manuel** : rien.

## § 8 — #2276 : la fenêtre *Suspendre les rappels* se ferme pendant l'envoi

**Défaut.** `DunningPauseDialog.svelte` : `<Dialog.Content>` sans retenue. La page refuse la fermeture dans `onOpenChange` (`P:2911`), mais la bibliothèque a déjà fermé quand elle l'appelle : la fenêtre disparaît, `pauseOpen` reste vrai, un refus ne se lit plus et le bouton ne la rouvre pas.

**Correctif.** Les trois propriétés de `ManualReminderDialog.svelte` : `escapeKeydownBehavior` et `interactOutsideBehavior` à `ignore` pendant l'envoi, `showCloseButton={!submitting}`. Le motif prend `disabled={submitting}`.

**Test rouge** (`invoice-dialogs-reopen-page.test.ts`, sur le modèle de `reminders-close-while-sending-page.test.ts`) : envoi retenu, Échap, clic au dehors : la fenêtre est là, sans croix ; échec du serveur (500 ou `NETWORK_ERROR`, pas un 409, un 422 `INVOICE_NOT_PAUSED` ni un 404, sur lesquels la page ferme la fenêtre et affiche le refus en notification) : le texte s'y lit, le motif est gardé ; Échap ferme ensuite, et le bouton rouvre.

**Manuel** (`utilisateur/facturation.tex`, § *Suspendre les rappels d'une facture*, règles) : « Pendant l'envoi, la fenêtre ne se ferme pas~: elle attend la réponse. En cas d'échec, elle reste ouverte avec votre motif. Si la facture a changé entre-temps, elle se ferme et Kesh affiche le refus~: recommencez. »

**Étendu par la revue de code, passe 1 (M1, L1)** : *Annuler ce rappel* et *Annuler le règlement* (*Annuler le solde*), sur la même page. La première avait le défaut exact de #2276 (fenêtre fermée, état resté ouvert, plus de réouverture) ; la seconde se rouvrait, mais son refus, écrit dans la fenêtre seule, se perdait. Mêmes trois propriétés ; *Retour* est inactif pendant l'envoi. Un état propre à l'envoi (`cancelSending`, `reminderCancelSending`) retient la fenêtre : il tombe dès la réponse, avant les relectures, qui se rejouent longtemps réseau coupé (revue P2, M1 et L1) ; la confirmation reste inactive jusqu'à leur fin. Une phrase au manuel pour chacune.

### Les fenêtres de la fiche facture pendant l'envoi

| Fenêtre | Se ferme pendant l'envoi ? | Un refus reçu fenêtre fermée |
|---|---|---|
| Suspendre les rappels | non (cette story) | sans objet |
| Annuler ce rappel | non (cette story, M1) | sans objet |
| Annuler le règlement, le solde | non (cette story, L1) | sans objet |
| Solder le reste, Envoyer par e-mail, Changer le compte analytique, Joindre le PDF d'origine | non, déjà | sans objet |
| Enregistrer un règlement | oui | notification |
| Valider | oui | notification, sauf `VAT_CODE_REQUIRED` |
| Dévalider, Supprimer | oui | notification |
| Refiger le document | oui | **perdu** ; la fenêtre se rouvre |
| Créer un avoir | oui | **perdu** ; la fenêtre se rouvre |
| Annuler le rapprochement | oui | **perdu** ; la fenêtre se rouvre |

Les six dernières lignes restent telles quelles : leur état est cohérent et la fenêtre se rouvre. Pour *Supprimer*, *Dévalider* et *Refiger*, un test de la Story 101-4 fixe même la fermeture par Échap pendant l'envoi. Les trois refus perdus (*Refiger le document*, *Créer un avoir*, *Annuler le rapprochement*) restent hors de la story : l'orchestrateur les ouvre en issue. *Solder le reste*, retenu jusqu'à la fin de la relecture qui suit un refus, est joint à cette issue.

**Hors de cette page, liste seulement** (dialogues avec un envoi, sans les trois propriétés, relevés par `grep`, non éprouvés) : `VatReturnFileDialog` (la garde de `surFermeture` suit le patron de #2276 : la bibliothèque a déjà fermé), `VatReturnDeleteDialog`, `GroupSettlementModal`, `AttachPieceDialog`, et les fenêtres des pages contacts, produits, plan comptable, utilisateurs, exercices, facture fournisseur, liste des factures, modèles d'e-mail. `DeletePieceDialog` et `OriginalPdfDialog` se retiennent par leur liaison, sans défaut.

## Textes i18n neufs

À poser dans les quatre catalogues, près de leurs voisines.

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `projects-reassign-load-error` | Les comptes analytiques n’ont pas pu être lus. Réessayez. | Die analytischen Konten konnten nicht gelesen werden. Versuchen Sie es erneut. | Non è stato possibile leggere i conti analitici. Riprovare. | The analytical accounts could not be read. Try again. |
| `invoice-line-heading-aria` | Titre de section — ligne { $n } | Abschnittstitel — Zeile { $n } | Titolo di sezione — riga { $n } | Section title — line { $n } |
| `invoice-line-heading-unsupported` | Kesh ne sait pas encore enregistrer un titre de section : supprimez cette ligne. | Kesh kann einen Abschnittstitel noch nicht speichern: Löschen Sie diese Zeile. | Kesh non può ancora salvare un titolo di sezione: eliminare questa riga. | Kesh cannot save a section title yet: delete this line. |
| `invoice-settle-unknown-rereading` | L’issue du règlement n’est pas connue. Relecture en cours… | Der Ausgang der Zahlung ist nicht bekannt. Die Rechnung wird neu gelesen… | L’esito del pagamento non è noto. Rilettura in corso… | The outcome of the settlement is not known. Reading it again… |
| `due-dates-settle-unknown-rereading` | L’issue du règlement de la facture { $number } n’est pas connue. Relecture de la liste en cours… | Der Ausgang der Zahlung von Rechnung { $number } ist nicht bekannt. Die Liste wird neu gelesen… | L’esito del pagamento della fattura { $number } non è noto. Rilettura dell’elenco in corso… | The outcome of the settlement of invoice { $number } is not known. Reading the list again… |
| `invoice-line-description-label` | Description, ligne { $n } | Beschreibung, Zeile { $n } | Descrizione, riga { $n } | Description, line { $n } |
| `invoice-line-quantity-label` | Quantité, ligne { $n } | Menge, Zeile { $n } | Quantità, riga { $n } | Quantity, line { $n } |
| `invoice-line-unit-price-label` | Prix unitaire, ligne { $n } | Einzelpreis, Zeile { $n } | Prezzo unitario, riga { $n } | Unit price, line { $n } |
| `invoice-settle-lists-load-error` | Les comptes n’ont pas pu être lus : le choix proposé est incomplet. | Die Konten konnten nicht gelesen werden: Die Auswahl ist unvollständig. | Non è stato possibile leggere i conti: la scelta proposta è incompleta. | The accounts could not be read: the choice offered is incomplete. |
| `invoice-error-invalid-id` | Identifiant de facture invalide | Ungültige Rechnungskennung | Identificativo della fattura non valido | Invalid invoice identifier |
| `invoice-validate-error` | Erreur lors de la validation | Fehler beim Validieren | Errore durante la convalida | Error while validating |

*Réessayer* du § 6 : clé existante `invoice-list-retry`. Avant d'écrire, chercher chaque nom neuf aux catalogues (aucun ne doit déjà exister).

## Critères d'acceptation

1. **#1009** — un solde, une annulation de règlement, un changement de compte analytique, une dévalidation, une pause ou une reprise réussis effacent l'avis `verify` ou `conflict`, de même qu'un rapprochement annulé qui a changé la facture ; jamais un avis qui attend *Relire*.
2. **#1219** — hors brouillon, le bouton paraît pour le Comptable et l'Administrateur même si la liste n'a pas été lue ; le clic la relit ; la fenêtre ne s'ouvre jamais sans elle.
3. **#1465** — un titre de section est nommé tel, ne se modifie pas, et l'écran dit de le supprimer ; son type repart tel quel, comme avant.
4. **#1835** — pendant la relecture, ni la fiche ni l'échéancier ne disent qu'elle a échoué.
5. **#2047** — description, quantité et prix de chaque ligne ont un nom accessible qui porte leur rang.
6. **#2138** — sur les deux écrans, un échec de lecture des comptes se lit dans le dialogue, se relit par *Réessayer*, sans perdre la saisie ; une liste vide n'affiche aucun avis.
7. **#2202** — aucun des sept textes du § 7 ne figure dans un script hors d'un repli d'`i18nMsg`.
8. **#2276** — pendant l'envoi, ni Échap, ni un clic au dehors, ni une croix ne ferment la fenêtre ; un échec (500, réseau) s'y lit, motif gardé. Sur un 409, un 422 `INVOICE_NOT_PAUSED` ou un 404, elle se ferme et le refus paraît en notification, comme aujourd'hui.
9. **#2276, revue P1** — *Annuler ce rappel* et *Annuler le règlement* tiennent la même règle, *Retour* compris ; leur refus se lit dans la fenêtre, qui se referme et se rouvre ensuite.
10. `git diff` ne touche aucun fichier de `crates/` hors des catalogues `locales/`.

## Tâches

- [x] Relire les prémisses au commit de départ ; noter les lignes déplacées.
- [x] § 1 à § 8 : test rouge, correctif, test vert. Un commit pour les tests des huit bugs, puis un par correctif.
- [x] Manuel : § 2, § 6 et § 8 (`.tex` seulement, sans PDF).
- [ ] Compteurs : `sitesTotal` laissé à 6687, recompté à la réunion du lot ; la garde relève **6705** sur cette branche seule. Les autres sont à jour.
- [x] Captures hors du dépôt : bouton analytique après échec, titre de section, avis de relecture (fiche, échéancier), avis des comptes, fenêtre de pause pendant l'envoi.
- [x] `npm run check`, `lint-i18n-ownership`, tests unitaires, build ; `textes_coherents` (catalogues et manuel changés) ; E2E des écrans touchés. Gate complet et E2E sur la tête finale de la 0.32.0.

## Pièges des compteurs

- `i18n-keys.test.ts` : `sitesTotal` vaut 6687 au commit lu ; il se recompte après le lot, il ne s'additionne pas.
- `notice-inventory.test.ts` : une entrée neuve, `lib/features/invoices/SettleInvoiceDialog.svelte: 1` (§ 6). Les pages ne changent pas de nombre.
- `i18n-un-repli-par-cle.test.ts` : le repli d'une clé existante se recopie du catalogue, apostrophe comprise.
- `frontend/scripts/lint-i18n-ownership.js` (ne lit que `lib/features`) : deux entrées neuves à `KNOWN_VIOLATIONS`, `SettleInvoiceDialog.svelte:invoice-settle-lists-load-error` et `…:invoice-list-retry`, avec leur commentaire, comme les autres clés de ce dialogue (dossier `invoices`, préfixe `invoice-`).
- `textes_coherents.rs` et `rendu_avant_apres.rs` : rien à changer.

## Recoupements

- **Epic 70 (loyers), qui reprendra cet epic.** `InvoiceForm.svelte` y gagne `disabled={deLoyer}` sur plusieurs champs, dont la **quantité** (§ 5), et entoure la cellule d'actions de la **rangée de texte** (§ 3). Conflits attendus, courts : garder les deux côtés. `ContactPicker.svelte` (§ 7) y change aussi. Dans `P`, ses ajouts sont ailleurs.
- **120-6a** : `F/reminders` est commun, mais aucun fichier de production (`DunningPauseDialog` n'est qu'ici). Les catalogues sont communs : garder les deux blocs.

## Angles morts assumés

- **§ 1** : la **requête** d'annulation d'un règlement, ou d'un rapprochement, que l'écran envoie ne porte pas de version (le serveur, lui, incrémente bien celle de la facture). Si le règlement incertain s'écrit après la relecture, puis que les relectures qui suivent l'annulation échouent, l'avis disparaît sur un écran en retard ; un rechargement montre tout.
- **§ 3** : si l'on enregistre sans supprimer le titre, le refus du serveur parle encore de « heading » ; la phrase sous la ligne l'explique.
- **§ 1** : un geste réussi dans un autre onglet n'efface rien ici.
- **§ 3** : la ligne unique d'une facture ne se supprime pas ; il faut d'abord en ajouter une autre.
- **§ 2 et § 6** : une lecture en échec se rejoue d'abord (environ 14 s, réseau coupé) ; l'avis et la notification ne viennent qu'ensuite. Le bandeau « Kesh ne répond pas normalement » paraît, lui, pendant ces essais.
- **§ 6** : l'avis ne dit pas laquelle des deux listes manque.
- **§ 2 et § 6, focus** (revue P1, L3) : après un échec de lecture seulement, le focus se perd quand *Réessayer* disparaît, et quand *Changer le compte analytique* se désactive pendant sa relecture. Le clavier reprend au début de la fenêtre ou de la page ; non traité.
- **§ 8** : trois fenêtres de la page se ferment encore pendant l'envoi en perdant le refus (tableau du § 8).
- **§ 8** : le clic au dehors n'est prouvé, en Playwright, que pour la suspension ; pour les deux annulations, il se lit au code.
- **§ 8** : si l'on ferme la fenêtre d'une annulation réussie pendant la relecture, puis qu'on en ouvre une autre aussitôt, celle-ci se ferme à la fin de la relecture ; on la rouvre. Rien n'est envoyé.
- **§ 7** : la garde est une liste fermée ; un message neuf écrit en dur lui échappe.

## Notes de version (à reprendre au CHANGELOG)

- L'avis d'un règlement incertain ou en conflit disparaît quand un autre geste sur la facture réussit (#1009), et ne dit plus que la relecture a échoué pendant qu'elle est en cours, sur la fiche et à l'échéancier (#1835).
- *Changer le compte analytique* reste proposé quand la liste des comptes n'a pas pu être lue : un clic la relit (#1219).
- La fenêtre de règlement dit que les comptes n'ont pas pu être lus et permet de réessayer (#2138).
- La fenêtre *Suspendre les rappels* ne se ferme plus pendant l'envoi. En cas d'échec (serveur, réseau), elle reste ouverte avec le motif ; si la facture a changé entre-temps, elle se ferme et Kesh affiche le refus (#2276). *Annuler ce rappel* et *Annuler le règlement* attendent de même la réponse, et leur refus s'y lit.
- Les champs d'une ligne de facture ont un nom pour les lecteurs d'écran (#2047).
- Des messages des écrans de facture restaient en français dans les autres langues (#2202).
- Un titre de section n'est plus présenté comme un commentaire dans le formulaire (#1465).

## Questions au Project Lead

Aucune.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-28 | Rédaction. Neuf issues relues au code : huit retenues, #1713 déjà corrigée. #1835 et #2138 étendues au second écran qui porte le même code. #2202 réduite à ce qui reste. |
| 2026-12-28 | Validation, passe 1 (complète) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 3 LOW, tous remédiés. M1 : rapprochement annulé, avis effacé si la version de la facture a changé (la preuve citée par la passe portait sur `bank_transactions` ; un retrait de lien seul ne touche pas la facture). M2 : refus avant l'envoi retiré, la règle de la 49-1c reste. M3 : garde du § 7 hors replis. M4 : phrase au manuel, § 8. L1 : entrées du contrôle des clés. L2 : tests cités pour #1713. L3 : angle mort. |
| 2026-12-28 | Validation, passe 2 (ciblée) : 0/0/1/1, remédiés par l'orchestrateur, texte seulement. M1 : la phrase du manuel et l'AC 8 distinguent l'échec (la fenêtre reste) du conflit de version (elle se ferme). L1 : angle mort étendu à l'annulation d'un rapprochement. |
| 2026-12-28 | Validation, passe 3 (ciblée, § 8) : 0/0/1/2, texte seulement. M1 : la note de version de #2276 distingue l'échec du conflit. L1 : le 422 `INVOICE_NOT_PAUSED` ferme la fenêtre comme un 409 (`handleToggleError`), nommé au § 8 et à l'AC 8. L2 : premier angle mort du § 1, c'est la requête qui ne porte pas de version. |
| 2026-12-28 | Revue de code, passe 1 (complète) : 0/0/1/3. M1 et L1 remédiés (§ 8, étendu à deux fenêtres ; inventaire de la page). L2 : indentation, commit à part. L3 : angle mort. |
| 2026-12-28 | Revue de code, passe 2 (ciblée, remédiation de la passe 1) : 0/0/1/3. M1 et L1 : état propre à l'envoi. L2 : titre du test, angle mort. L3 : réseau coupé et relecture en suspens joués. |
| 2026-12-28 | Revue de code, passe 3 (ciblée, remédiation de la passe 2) : 0/0/0/1, boucle terminée. L1 : un test par fenêtre sur la relecture qui suit un succès ; aucun code de production changé. |
| 2026-12-28 | Compilée et jouée. Tendance des revues de code (au-dessus de LOW) : 1, 1, 0. Contrôle des clés rouge corrigé, spec de la pause précisée : tests seulement, après la passe 3. Statut `review`. |

## Dev Agent Record

**Prémisses.** Les huit issues relues au code au commit de départ `da1a33306` : confirmées. Aucun code Rust ne change ; dans `crates/`, les seuls catalogues.

**Rouges** (serveur d'exécution, commits de tests sans correctif) :
- `4c62b09e2`, tests des huit bugs, 7 fichiers visés : 26 échecs sur 490, tous sur l'assertion ou l'élément attendu. Les témoins passent.
- `831294604` (revue P1) : 2 échecs sur 22 ; `3313620a0` (revue P2) : 2 sur 26, les tests neufs seuls.
- `invoice-pause-dialog-sending.spec.ts` contre l'écran d'avant : rouge, la fenêtre s'est fermée.

**Verts**, à `13034b271` : 498 tests ciblés ; Vitest entier, 12 632 tests dans 694 fichiers, avec `sitesTotal` porté à 6705 pour ce seul passage ; `check`, build, `fmt` ; `kesh-i18n` 46 ; `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise` et `audit_route_registry` 138 ; `kesh-db` `le_manuel` 1. Pas de clippy : aucun Rust ne change.

**Repris après ce passage, tests seulement** : `lint-i18n-ownership` y était **rouge** (deux clés fictives de la sonde de `ecrans-facture-i18n.test.ts`), corrigé et vert ; la spec de la pause contrôle désormais chaque geste séparément. Rejoués ensuite : `check`, les 498 tests ciblés, le build. Vitest entier n'a pas été rejoué.

**Mutations** : 57 jouées. 54 rouges sur l'assertion visée ; l'une d'elles (échec muet du § 2) ne compilait pas au premier passage et a été rejouée sous une forme valide. 3 survivent en jsdom, `interactOutsideBehavior` retiré : pour la pause, la même mutation rougit en Playwright (« le clic au dehors ne ferme pas ») ; pour les deux annulations, rien ne la voit. Source restaurée, `git diff` vide.

**E2E des écrans touchés**, 18 fichiers, 85 tests : 84 verts, 1 rouge, `project-reassignment.spec.ts:162`. La trace montre `net::ERR_NETWORK_CHANGED` sur les fichiers de l'application (page « Erreur 500 ») : le réseau de la machine a changé pendant le test. Rejoués seuls trois fois, avec la spec de la pause : 18 sur 18.

**Captures** avant et après, hors du dépôt, regardées : bouton et notification du § 2, titre de section, avis de relecture (fiche, échéancier), avis effacé après une pause, avis des comptes (fiche, échéancier), fenêtres de pause et d'annulation d'un règlement après Échap pendant l'envoi. Le titre de section vient d'une réponse retouchée : aucune voie ne crée ce type.

**Non prouvé** : le clic au dehors sur les deux annulations ; la fenêtre *Annuler ce rappel* n'a pas de capture ; les PDF du manuel ne sont pas régénérés. Gate complet et E2E sur la tête finale de la 0.32.0.
