# Story 115-2b : le PDF d'origine sur la page d'une facture

Status: done

*Epic 115 (`planning-artifacts/epic-115-factures-externes.md`). Écran et manuel : aucune migration, aucune ligne de Rust hors des
catalogues. Base : `epic/115-base-tva` (pièces et TVA), où la
`story/115-1-pdf-d-origine` doit d'abord entrer. Relue le 2026-12-26 sur `pr/tva-87-7`
(`8e056edc9`), `pr/41-pieces` (`08ae2848f`) et la 115-1 livrée (`330920e39`, avec les 115-2a et 115-3a). Commits `refs #1609`.*

## Story

En tant que comptable, je veux joindre à une facture, depuis sa page, le PDF que mon client a reçu, et voir si Kesh garde l'original
ou son propre document.

Remplacer un PDF déjà présent est décidé (P-1) : l'ancien devient une pièce de l'écriture (115-1, amendement).

## Ce que l'utilisateur voit

| État de la facture | La page montre |
|---|---|
| PDF de Kesh | comme aujourd'hui : « Document figé le » |
| Original joint | « PDF d'origine joint le », à la place de « Document figé le » |
| Validée ou annulée, aucun PDF, jamais envoyée par Kesh | *Joindre le PDF d'origine* |
| PDF présent, jamais envoyée par Kesh | *Remplacer par le PDF d'origine* |
| Original perdu, facture validée ou annulée, constaté au téléchargement (`410 INVOICE_PDF_GONE`) | *Joindre de nouveau le PDF d'origine*, même après un envoi ; *Remplacer* reste, si jamais envoyée ; jamais « Refiger » |
| `external` sans PDF, validée ou annulée : original détaché par une correction (AC7-bis de la 115-1), ou facture créée en 115-3b | « Original manquant », *Joindre le PDF d'origine*, et pas de téléchargement ; *Envoyer par e-mail*, sur une facture validée, désactivé, avec sa raison : « Joignez d'abord le PDF d'origine. » (dite avant celle d'un envoi non configuré) |
| Brouillon qui a gardé son original | *Télécharger*, et : « Le PDF d'origine est gardé. Si vous changez le client, la date ou un montant, Kesh le détache : vous joindrez le bon après la validation. » |
| Brouillon dont l'original est perdu (`410` au téléchargement) | le message du serveur ; la phrase « est gardé » disparaît ; aucun geste. Après la validation, *Joindre de nouveau* paraît au téléchargement refusé |
| Brouillon dont une correction a détaché l'original (`external`, sans PDF) | « Original manquant : joignez-le après la validation. », sans téléchargement |

Les gestes sont pour le Comptable et l'Administrateur. En Consultation : l'état et *Télécharger*, sans geste.

**Le dialogue**, un seul : le choix d'un fichier PDF, son nom, une phrase, un bouton *Joindre* ou *Remplacer*.

- Joindre : « Kesh gardera ce fichier tel quel et ne produira plus de PDF pour cette facture. Vérifiez que c'est le bon : il ne se remplace que si
  les livres ne sont pas arrêtés à sa date et que Kesh n'a pas envoyé la facture. »
- Remplacer : la même, et « S'il est différent, le PDF actuel restera parmi les pièces de l'écriture. », tue après un `410`.
  La notification suit la réponse, dans cet ordre : `duplicate`, la phrase de l'AC3 et rien sur l'ancien PDF ; `replaced` avec `replacedDocumentId`,
  l'ancien PDF est parmi les pièces de l'écriture ; `replaced` sans lui, « L'ancien fichier manquait ou était altéré : il n'a pas pu être conservé. »
- Joindre de nouveau : « Choisissez le même fichier qu'à l'origine : Kesh le reconnaît et le remet en place. »

## Prémisses vérifiées au code

Lignes de `routes/(app)/invoices/[id]/+page.svelte` (2 796 lignes) sur `pr/tva-87-7`.

1. `canDownloadPdf` (`:1384`) admet une facture validée, ou annulée avec `pdfFrozenAt`. Un brouillon n'a aucun bouton de PDF.
2. `pdfButtons` (`:1461`) est rendu pour les factures validées (`:1588`) et annulées (`:1711`). « Refiger » y paraît pour un administrateur
   quand la facture est validée et que `pdfGone` est vrai (`:1478`), posé au seul `410` (`:1435`).
3. « Document figé le » s'affiche dès que `pdfFrozenAt` est présent, brouillon compris (`:1875`).
4. La réponse du serveur porte `pdfOrigin` (115-1) ; le type `InvoiceResponse` du frontend ne l'a pas encore. Il a `emailedAt` et `pdfFrozenAt`.
5. La page ne relit pas la facture après un téléchargement (`downloadPdf`, `:1418`), qui a pu figer le PDF de Kesh : elle garderait *Joindre*, que le serveur
   refuserait. `rereadAfterGesture` (`:416`) relit sans annoncer d'échec.
6. La page ne connaît pas les gels. Pour *Dévalider*, elle laisse déjà le serveur refuser et montre son motif (`:1691`) : même choix ici.
7. `apiClient` envoie un `FormData` par `POST` seulement (`postFormData`, `api-client.ts:696`) ; la route est un `PUT`. `request` admet déjà un
   `FormData`, un délai et l'absence de rejeu.
8. À réemployer : la borne et le délai de cinq minutes (`features/journal-entries/entry-pieces.api.ts:13-16`), `checkPieceFile`
   (`entry-pieces.ts:65`, taille seule), `isSettlementOutcomeUnknown` (`shared/utils/unknown-outcome`), `rereadInvoiceAndReminders` (page, `:403`).
9. Le même PDF rejoint répond avant le contrôle de l'envoi par courriel (`invoice_original_pdf.rs`, `joindre`) : un original perdu se répare
   même après un envoi.
10. Un original **altéré** rend un `500` au téléchargement (`issued_invoice_pdf.rs:414-425`), que la page ne distingue pas d'une panne ; `INVOICE_PDF_INTEGRITY`
    ne vient que de « Refiger ». `pdfErrorMessage` ne connaît pas `INVOICE_ORIGINAL_PDF_MISSING` et le rendrait en erreur générique.

## Critères d'acceptation

- **AC1 — États** du tableau, d'après `status`, `pdfOrigin`, `pdfFrozenAt`, `emailedAt` et le `410` reçu au téléchargement.
  Après un téléchargement réussi, si `pdfFrozenAt` était nul, la page se relit (`rereadAfterGesture`) : *Joindre* devient *Remplacer*.
- **AC2 — Joindre.** Un fichier, `application/pdf` proposé par le sélecteur. Vide ou de plus de 10 Mio : refusé sur place ;
  le contenu, au serveur. Pendant l'envoi,
  le bouton est inactif, un second envoi ne part pas, et le dialogue ne se ferme pas (patron `WriteOffDialog.svelte:145-147`).
- **AC3 — Après** un envoi réussi : dialogue fermé, notification, page relue ; *Télécharger* rend l'original. `duplicate: true` :
  « La facture a déjà ce PDF : son fichier est en place. », ou, après un `410` sur un original (`pdfOrigin: external`), « Le PDF d'origine est remis en place. »
- **AC4 — Refus** : le message du serveur, dans le dialogue, qui reste ouvert avec son fichier. Sur
  `INVOICE_ORIGINAL_PDF_DIFFERENT`, `_EMAILED` ou `INVOICE_NOT_VALIDATED`, l'état affiché était périmé : la page se relit, et
  le dialogue n'offre plus que *Fermer*. Pour *Joindre de nouveau*, `_DIFFERENT` et `_EMAILED` veulent dire que ce n'est pas le même fichier : le
  dialogue dit « Ce fichier n'est pas celui d'origine : choisissez le même. » et laisse en choisir un autre ; la page se relit aussi, et, si la
  facture a changé de PDF entre-temps, le dialogue n'offre plus que *Fermer*. Ce geste relit aussi la facture **avant** l'envoi : si son PDF a changé,
  « Le PDF de la facture a changé entre-temps : rien n'a été envoyé. Vérifiez la facture. », et *Fermer* seul ; si elle ne se relit pas,
  « La facture n'a pas pu être relue : rien n'a été envoyé. Réessayez. », et le fichier reste.
- **AC5 — Issue inconnue** (`isSettlementOutcomeUnknown` : coupure, délai, tout 5xx) : le dire, relire la page ; renvoyer le même fichier est sans
  danger. Si la relecture échoue, la page reste en l'état, avec la même phrase.
- **AC6 — « Refiger »** n'est jamais offert pour une facture `external`.
- **AC7 — Brouillon** : *Télécharger* s'il a un PDF, et la phrase d'avertissement ; « Original manquant » s'il n'en a plus ; aucun
  geste pour joindre.
- **AC8** — *Remplacer* envoie `replace=true`, seulement depuis ce bouton ; *Joindre* ne l'envoie jamais.
- **AC9** — Pour une facture de Kesh sans geste de l'utilisateur, la page ne change que par le bouton ajouté et la
  relecture après le premier téléchargement.
- **AC10 — Quatre langues**, français d'abord ; rien ne déborde à 1280 px. Clavier : focus rendu au bouton d'origine à la
  fermeture, ou au titre de la page (`tabindex="-1"`) s'il a disparu ; bouton du fichier nommé ; refus annoncé (`role="alert"`).

## Tâches

- [x] **T0** — Vérifier les lignes citées sur la base.
- [x] **T1 — Tests rouges**.
- [x] **T2 — Client** : `putFormData` dans `api-client.ts`, jumeau de `postFormData` ; `attachOriginalPdf` dans `invoices.api.ts`, sans
  rejeu, avec le délai de 41-5 ; `pdfOrigin` au type.
- [x] **T3 — Dialogue** `features/invoices/OriginalPdfDialog.svelte`, à part de la page, qui a déjà 2 796 lignes.
- [x] **T4 — Page** : les états, les boutons, `canDownloadPdf` : ouvert au brouillon qui a un PDF, fermé à une facture
  `external` sans PDF. *Joindre* se rend hors de `pdfButtons`, que `canDownloadPdf` ferme ; *Télécharger* s'ajoute à la branche brouillon (`:1510-1553`), hors du
  `{#if canManage}`. *Envoyer par e-mail* désactivé : le bouton et l'infobulle existent (`:1602-1625`), pour l'envoi non configuré. Les montages des tests de la page
  reçoivent `pdfOrigin` ; un champ absent se lit `kesh`. `INVOICE_ORIGINAL_PDF_MISSING` rejoint `SERVER_RESOLVED_CODES` (`pdf-error.ts`).
- [x] **T5 — Textes** : quatre catalogues, « PDF d'origine » déjà au glossaire (115-1) ; `sitesTotal` et les autres totaux
  **recomptés**.
- [x] **T6 — Manuel** (`.tex` seul), `facturation.tex` : joindre l'original depuis la page, les états, remplacer, où
  retrouver l'ancien PDF. Partir des phrases de la 115-1 : R1914 dit « par l'API », ce qui n'est plus le seul chemin.
  Revoir aussi R211, R216, R241 (bouton grisé), R1916, R1918 et la mise en œuvre de `sec:pdf-fige` ; R1918 doit dire qu'un original altéré, déjà envoyé, se rejoint par l'API.
- [x] **T7 — E2E, largeurs, captures, gates**.

## Tests et mutations

Vitest dans `invoice-original-pdf-page.test.ts` et `OriginalPdfDialog.test.ts`, neufs. `invoice-pdf-page.test.ts` reste vert **sans
changement**, hors montage.

| Test | Mutation qui doit le faire rougir |
|---|---|
| Chaque ligne du tableau des états : libellé et boutons présents **et** absents (AC1, AC6, AC7) | ignorer `pdfOrigin` ; ignorer `emailedAt` ; « Refiger » laissé à un original ; `canDownloadPdf` inchangé |
| `410` sur une facture envoyée : *Joindre de nouveau* paraît (AC1) | le cacher dès que `emailedAt` est présent |
| Brouillon et `410` : le message, ni geste ni « est gardé » (AC1, AC7) | bouton sans condition de statut |
| Facture non figée, téléchargée : *Remplacer* et « Document figé le » paraissent (AC1) | relecture retirée |
| Original manquant : *Envoyer par e-mail* désactivé, raison lisible (AC1) | condition retirée |
| Consultation : aucun geste (AC1) | condition de rôle retirée |
| Fichier vide, trop gros : rien n'est envoyé (AC2) | contrôle retiré |
| Deux validations rapides : un seul envoi ; Échap pendant l'envoi : dialogue ouvert (AC2) | garde retirée |
| *Joindre de nouveau*, `_EMAILED` puis `_DIFFERENT` : la phrase, choix du fichier actif (AC4) | traiter les gestes pareil |
| Succès, doublon, chaque refus de l'AC4, réponse perdue (AC3 à AC5) | page non relue |
| `replace=true` au seul remplacement (AC8) ; notification avec, puis sans `replacedDocumentId`, puis `duplicate` | toujours l'envoyer ; juger sur le seul `replacedDocumentId` |
| E2E : joindre par l'écran, télécharger : mêmes octets ; dévalider : l'original et la phrase ; revalider : mêmes octets ; dévalider, changer un montant, revalider : « Original manquant », puis joindre | — |

L'E2E réemploie `helpers/factures.ts` (`factureValidee`, `prixUnique` : sans TVA, multiple de 5 centimes) ; le montant changé reste multiple de 5 centimes.

## Gates ciblés

Frontend : `check`, `lint-i18n-ownership`, `test:unit`, `build` ; les specs `invoice-frozen-pdf`, `invoice-unvalidate`, `invoice-validation-pdf` et la neuve.
`cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` pour les catalogues. E2E complet à la clôture.

## Captures

Une par ligne du tableau des états, le dialogue, un refus. Thème clair, à 1280 px.

## Limites

- **Original altéré** : la page montre l'erreur générale. Par *Remplacer*, le même fichier le remet en place ; si Kesh a envoyé la facture, par l'API seulement.
- Un gel complet d'un compte ne se voit qu'au refus du serveur.
- L'original ne se voit pas dans la page : il se télécharge. La visionneuse des Rapports l'affiche.
- La liste des factures ne dit pas quelles factures ont leur original.

## Fichiers

`frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `features/invoices/` (dialogue, client, types), `shared/utils/api-client.ts`,
leurs tests, une spec E2E ; quatre catalogues ; `facturation.tex`.

*Croisement* : la 115-4 touche la même page et passe après ; la 115-3b, les mêmes catalogues.

## Dev Agent Record

**Écarts à la fiche**

- Pas d'`OriginalPdfDialog.test.ts` : le dialogue se teste par la page, avec ce qu'elle relit.
- *Joindre de nouveau* relit la facture **avant** l'envoi (revue P1) : corrigée entre-temps, elle ne reçoit pas l'ancien fichier ; illisible, rien ne part.
- Une page quittée pendant l'envoi reçoit la réponse en notification, sans relecture.
- Un téléchargement refusé par `INVOICE_ORIGINAL_PDF_MISSING` relit la page. Un `410` ne la relit pas : *Refiger* garde son comportement (AC9).
- Une seule garde contre la fermeture pendant l'envoi, sur `open` ; celles d'Échap et du clic extérieur la doublaient.
- Le refus local d'un fichier (`pieceFileError`) est sorti d'`EntryPieces.svelte`, qui le partage désormais.
- Un `500` durable du serveur se lit comme une réponse perdue (AC5) : laissé, conforme.

**Ce qui a tourné** : Vitest ciblé (page, dialogue, client, gardes des catalogues), `svelte-check`, lint des clés ; mutations du front : 31 sur 32 rouges au lot ; la m06,
verte, a reçu `original-pdf.test.ts` et rougit, rejouée seule.
À `a1d2f07ed`, le 2026-12-27 : `textes_coherents` et `kesh-i18n`, 126 sur 126 ; build du front ; E2E des six specs touchées, 22 sur 22 ; captures des
15 états en français, allemand et italien, relues, sans débordement (journal de gate, hors du dépôt). Non lancés : `gate-ci` et
l'E2E complet, à la fin de l'epic.

## Notes de version

*(Changement additif, sans migration.)* Depuis la page d'une facture émise par un autre outil, joignez le PDF que le client a reçu : *Joindre le
PDF d'origine*, ou *Remplacer par le PDF d'origine* si la facture en a déjà un. Un original disparu se rejoint de la même page. Une facture
corrigée après dévalidation dit que son original manque, et ne part pas par e-mail sans lui.

## Change Log

- **2026-12-26** — les questions produit de l'epic s'appellent désormais P-1 à P-5 (avant : M1 à M5). Rien d'autre ne change.
- **2026-12-26** — P-1 décidée : le remplacement reste, l'ancien PDF est conservé parmi les pièces de l'écriture.
- **2026-12-26** — relue contre la TVA et la 115-1 livrée : lignes corrigées, états de la correction (AC7-bis) repris,
  téléchargement fermé à une facture `external` sans PDF. La story n'attend plus l'entrée de la TVA dans `main`. À valider.
- **2026-12-27** — validation P1 complète : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 9 LOW, tous repris. Passe ciblée à suivre.
- **2026-12-27** — validation P2 ciblée : 0/0/0/5, les cinq LOW repris au développement.
- **2026-12-27, développement** — page, dialogue, catalogues, manuel, tests et spec E2E écrits.
- **2026-12-27, revue de code P1** — 0 CRITICAL, 0 HIGH, 1 MEDIUM, 12 LOW. Repris : le MEDIUM et les LOW 1, 2, 3, 5 à 11 (7 pour l'original manquant
  seulement) ; LOW 4 laissé, conforme ; LOW 12, les captures, au lot E2E.
- **2026-12-27, revue de code P2 ciblée** — 0/0/0/3, trois LOW de texte repris. Boucle de revue terminée.
- **2026-12-27** — catalogues, build, E2E touchées et captures verts, à `a1d2f07ed`. Statut `review`.
- **2026-12-28** — gates de fin d'epic verts à `abe01953f`, hors `s2302` (test de durée, rouge aussi sur la 0.30.0) et les sept de la KF-029 ; détail à la fiche 115-6. Statut `done`. *(Annoté le 2026-12-28 : `abe01953f` n'est pas au dépôt publié ; le code de la tête publiée `3da59808f` lui est identique.)*
