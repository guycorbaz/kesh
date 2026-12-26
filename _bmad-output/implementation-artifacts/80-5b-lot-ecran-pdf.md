# Story 80-5b : le lot des loyers, écran et PDF

Status: draft (décisions du 2026-12-26 portées ; validation à ouvrir après celle de la 80-5a-bis)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `story/80-4-fiches` à `3caae68d2`. Sources : le
fichier d'epic (§ 80-5b), les contrats des fiches 80-5a (AC-9 à AC-18) et 80-5a-bis (AC-1 à AC-3), les fiches 80-4c et
80-4c-bis, la charte d'interface, le code relu à cette tête. Le serveur des 80-5a et 80-5a-bis n'est pas
livré : ses noms sont repris des fiches et se recontrôlent au T0.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte après l'epic).
Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire jusqu'au tag). Branche :
`story/80-5b-lot-ecran-pdf`, partie de `epic/80-baux-loyers` après les 80-5a-bis et 80-4c-bis. **Aucune migration.**
Dépend de : 80-5a-bis, 80-4c-bis (donc 80-4c). Bloque : la publication du lot.

## Ce qui est déjà décidé

- **D1 — L'aperçu avant toute écriture** : l'utilisateur voit les baux concernés **et leurs montants**, avec
  le total du mois, avant de préparer et avant de valider, « afin de savoir ce que l'on valide et d'avoir un contrôle »
  (Project Lead, 2026-12-26). Une adresse incomplète est signalée.
- **D2 — Préparer crée des brouillons** ; valider est un second geste, en lot, qui ne prend que des factures de loyer.
- **D3 — Le PDF du lot tient en un fichier, avec toutes les factures imprimables** (Project Lead, 2026-12-26 ; remplace le
  « tout ou refus » de la première rédaction). Celles qui ne s'impriment pas sont écartées et nommées à l'écran, avec
  leur cause ; l'utilisateur ne peut pas croire complet un fichier qui ne l'est pas ; un fichier vide ne se produit pas.
  La facture d'un bail à ordre permanent n'y est pas, et l'écran le dit.
- **D4 — Aucun courrier, aucun envoi du lot par e-mail** dans cet epic.
- **D5 — Sur un brouillon né du lot, seuls la désignation et le prix des lignes se modifient** ; une ligne sans code TVA
  peut en recevoir un. L'écran éteint le reste et dit pourquoi (point L5 de la validation de la 80-5a, porté par l'epic).
- **D6 — Un PDF émis est figé** (`issued_invoice_pdf`) : le lot assemble les documents émis, il ne les rend pas une
  seconde fois.
- **D7 — Une aide au petit bailleur** : une phrase par choix, un rôle ne voit pas ce qu'il ne peut pas faire, 50 lignes
  par page, un seul thème, clair.
- **D8 — Le lot s'ouvre sur le mois courant** (Project Lead, 2026-12-26).

## Story

En tant que petit bailleur,
je veux choisir un mois, voir quels loyers sont à facturer, préparer et valider ces factures ensemble, puis les imprimer
en un fichier,
afin de faire mes factures de loyer en quelques clics sans en oublier ni en doubler une.

## État des lieux (relu au code le 2026-12-26)

- **Routes du lot** (fiches) : `POST /api/v1/leases/invoices/prepare` ; `GET /api/v1/leases/invoices?month=` ;
  `POST /api/v1/leases/invoices/validate`. L'état porte `netAmount`, `invoice.totalNet` et
  `tenantAddressIncomplete` (80-5a-bis, AC-1) ; il n'annonce pas les autres refus à venir.
- **PDF d'une facture** — `crates/kesh-api/src/routes/issued_invoice_pdf.rs`, `get_or_freeze` : seul chemin vers le
  document émis, il le fige au premier appel, **quel que soit le rôle**. `invoice_pdf.rs`, `get_invoice_pdf` :
  `GET /api/v1/invoices/{id}/pdf`. `invoice_pdf_service.rs` : `adresse_complete`, `refus_pdf`.
  Une facture qui ne se rend pas donne `400 INVOICE_NOT_PDF_READY`, dont la **cause n'est que dans le message**, ou un
  autre `400` ; un fichier figé perdu, `410` (`InvoicePdfGone`) ; un fichier figé altéré, une erreur interne (`500`),
  alors que le refigeage dit `409 INVOICE_PDF_INTEGRITY` pour le même constat.
- **Erreur → `(code, message, details)`** : `blocker_de` (`routes/fx_revaluation.rs`), dont la 80-5a (AC-11) extrait le
  helper partagé.
- **Sommes à l'écran** : `big.js`, déjà importé par `lease-helpers.ts` ; aucune somme en virgule flottante.
- **Aucun assemblage de PDF** n'existe. `lopdf` 0.31.0 est au `Cargo.lock` par `printpdf` 0.7, qui le réexporte ;
  `kesh-qrbill` lit déjà des PDF par `printpdf::lopdf` (`texte.rs`, `analyse_filigrane.rs`). Aucun paquet neuf.
- **Client HTTP** — `frontend/src/lib/shared/utils/api-client.ts` : `getBlob` est un `GET` seul ;
  `LONG_OPERATION_TIMEOUT_MS`. `download.ts` : `triggerDownload`, `parseContentDispositionFilename`.
- **Patron des libellés d'un lot** : `frontend/src/lib/features/reminders/reminder-error-label.ts`.
- **Brouillon de facture** — `frontend/src/lib/components/invoices/InvoiceForm.svelte` : contact, date, échéance,
  conditions, autoliquidation, projet, quantité, taux, compte, actions de ligne (monter, descendre, supprimer), trois
  boutons d'ajout, tous actifs sur tout brouillon. `invoices.types.ts` ne connaît pas les champs du bail.
  `invoice-lines.ts`, `ligneDepuisReponse` : `_codeSource: 'read'` marque un code lu du serveur.
- **Mois** : aucun champ de choix d'un mois dans `frontend/src` (`type="month"` : aucun résultat).

## Modules touchés (règle de splitting préventif)

**Cinq**, la borne : `frontend/…/leases`, `frontend/…/invoices` (avec `lib/components/invoices/`), `kesh-api`,
`kesh-qrbill`, `kesh-i18n`. L'epic compte les cinq. `kesh-db` ne doit pas s'y ajouter : les champs de lecture des montants
sont pour cette raison à la 80-5a-bis.

## Critères d'acceptation

Les noms de clés, de codes, de `data-testid` et de fonctions sont des propositions ; un nom changé se change partout.

### L'écran du mois

1. **AC-1 — Accès et adresse.** `/leases/invoices?month=AAAA-MM`, ouvert par un bouton en contour « Factures du mois »
   (`leases-month-link`) dans l'en-tête de la liste des baux, montré à tout rôle. Titre « Factures du mois », lien de
   retour vers les baux. Sans `month`, ou illisible, le mois est le **mois courant** au jour de Zurich (D8).
2. **AC-2 — Choix du mois** : « Mois précédent », le mois en toutes lettres, « Mois suivant » (`month-prev`,
   `month-label`, `month-next`). « Mois suivant » s'éteint au mois qui suit le mois courant, avec la raison en bulle. Un
   mois hors bornes venu de l'adresse affiche le refus du serveur (`LEASE_MONTH_NOT_ALLOWED`) et un lien vers le mois
   courant. Changer de mois efface le compte rendu.
3. **AC-3 — L'aperçu est l'état du mois** : tableau *Locataire* (lien vers le bail), *Immeuble*, *Objet*, *Période*,
   *Montant net*, *État*, *Facture* (lien : numéro, ou « Brouillon »). 50 lignes par page, découpées à l'écran. Une
   fonction pure, `etatDeLigne(bail)`, rend l'état :

   | Cas | Libellé |
   |---|---|
   | `due`, sans facture | À préparer |
   | facture `draft` | Brouillon |
   | facture `validated` | Validée |
   | facture `cancelled` | Annulée |
   | non `due`, sans facture, `periodStart` connu | Non facturé depuis le { date } |

   Remarques en pastille, sur la même ligne : « Ordre permanent », « Adresse incomplète »
   (`tenantAddressIncomplete`), « Bail archivé », « Code TVA à revoir » (texte de `vatCodeIssueText`, réemployé). Les baux sans facture due ce mois et déjà en ordre ne
   disparaissent pas : ils portent l'état de leur facture. Vide : « Aucun loyer pour ce mois. ».

   **Le montant** est celui du serveur, jamais refait à l'écran : `netAmount` pour « À préparer », `invoice.totalNet` pour
   « Brouillon » et « Validée ». « Annulée », « Non facturé depuis le… » et un montant nul (`null`) affichent « — ».

   **Le total du mois** (`month-total`), au pied du tableau, toutes pages comprises : une ligne par état, *À préparer*,
   *Brouillon*, *Validée*, avec son nombre et sa somme, puis le total. **Tout montant affiché y compte, et lui seul** : on
   peut le refaire en additionnant la colonne. Une fonction pure, `totauxDuMois(lignes)`, l'établit en `Big` sur les
   chaînes du serveur, sans passer par un `Number` ; l'écran a toutes les lignes, l'API n'en demande pas plus. Une phrase
   dit que les montants sont hors TVA et que les factures annulées n'y comptent pas.
4. **AC-4 — Année TVA non réglée** (`vatYearNotSet`) : avis en tête, avec un lien vers les paramètres TVA, et *Préparer*
   éteint avec la raison en bulle.
5. **AC-5 — Rien ne s'écrit avant un clic** : ouvrir l'écran ou changer de mois n'envoie que le `GET` de l'état ; ni le
   sommaire ni le fichier du PDF, qui figent des factures, ne se demandent d'office.

### Les trois gestes

6. **AC-6 — Un seul bouton plein**, celui de l'étape où l'on est : *Préparer* tant qu'un loyer est à préparer, sinon
   *Valider* tant qu'il reste un brouillon, sinon *Télécharger le PDF*. Les autres, s'ils ont un objet, sont en contour. Une
   phrase sous les boutons dit ce que fait l'étape. Consultation ne voit ni *Préparer* ni *Valider* ; elle voit le PDF,
   comme elle télécharge déjà celui d'une facture.
7. **AC-7 — Préparer** (`month-prepare`, « Préparer { $count } factures ») : sans confirmation, les factures sont des
   brouillons. Pendant l'envoi, les trois boutons sont éteints et l'action dit « Préparation… ». Ensuite, l'état du mois se
   relit et le compte rendu s'affiche.
8. **AC-8 — Valider** (`month-validate`, « Valider { $count } brouillons ») : porte sur les brouillons de loyer affichés
   pour ce mois, toutes pages comprises, 500 au plus par clic. **Confirmation** en question, avec le nombre, le total net
   des brouillons **envoyés** (`totauxDuMois`, sur eux seuls) et la conséquence : chaque facture reçoit un numéro et entre dans les comptes.
9. **AC-9 — Issue inconnue** (réseau coupé, délai dépassé, 5xx global) : aucun rejeu automatique ; l'écran relit l'état du
   mois et dit que l'opération a pu aboutir en partie et peut se relancer sans doubler une facture. Délai
   `LONG_OPERATION_TIMEOUT_MS`, `retry: false`.

### Le compte rendu

10. **AC-10 — Bail par bail** (`month-report`, `role="status"`) : le nombre de réussites, puis, seulement s'ils ont un
    contenu, *Refusées*, *À contrôler* (avertissements), *Déjà facturés* (`LEASE_PERIOD_ALREADY_INVOICED`), *Pas de facture
    ce mois* (`notDue`, avec la prochaine période). Chaque ligne nomme le locataire et l'objet, pris dans l'état du mois,
    et mène où l'on corrige : le bail, la facture, le contact ou les paramètres TVA. *Déjà facturés* n'est pas une erreur,
    ni par le ton ni par la place. Un bail absent de l'état relu se nomme par son numéro. Le compte rendu vit sur la page :
    un rechargement l'efface, l'état du mois reste.
11. **AC-11 — Un libellé par code**, par une seule table (`lease-batch-labels.ts`, patron de `reminder-error-label.ts`).
    Codes de la préparation, avertissements et codes de la validation : § *Textes*. Un code absent de la table s'affiche
    « Refusée ({ $code }) », jamais une ligne vide. Un test lit la liste des codes **depuis `docs/api-external.md`** et
    exige que chacun ait son libellé : la table ne se prouve pas par elle-même.
12. **AC-12 — Client coché** : une réussite de validation dont `contactMarkedClient` est vrai le dit.

### Le PDF du lot

13. **AC-13 — Deux lectures, une seule fonction.** `documents_du_mois(ctx, mois)` prend les factures de loyer **validées**
    dont la période couvre le mois, par identifiant croissant, et rend les documents imprimables et les absentes. Deux
    routes l'appellent, aux mêmes rôles et aux mêmes clés que `GET /api/v1/invoices/{id}/pdf` :
    - `GET /api/v1/leases/invoices/pdf/contents?month=AAAA-MM`, le **sommaire** : `{ month, complete, printable:
      [{ invoiceId, invoiceNumber }], absent: [{ invoiceId, invoiceNumber, leaseId, reason, errorCode, message }] }`.
      `reason` : `standingOrder` (`errorCode` et `message` nuls) ou `notPrintable`. `complete` est faux dès qu'une
      absente est `notPrintable` ;
    - `GET /api/v1/leases/invoices/pdf?month=AAAA-MM`, le **fichier** : `application/pdf`, assemblage des documents
      imprimables. Il se nomme `loyers-AAAA-MM.pdf`, ou **`loyers-AAAA-MM-incomplet.pdf`** si `complete` est faux.

    Chaque document vient de `get_or_freeze(…, Usage::Download)` : le premier appel fige donc ceux qui ne le sont pas,
    comme un téléchargement ordinaire, et le second relit les mêmes octets. Le fichier assemblé n'est ni stocké ni figé :
    c'est une copie d'impression.
14. **AC-14 — Absentes.** La facture d'un bail à ordre permanent, sans la rendre. Et toute facture que `get_or_freeze`
    refuse pour une cause **qui lui est propre** : adresse incomplète, caractère refusé par la QR-facture, compte bancaire
    absent, trop de lignes, fichier figé perdu (`410`) ou **altéré** (`INVOICE_PDF_INTEGRITY` ; le module expose cette
    cause au lot, sans changer la réponse de la route d'une facture). Son code et son **message** viennent du helper de la
    80-5a (AC-11). Aucune règle d'adresse ne s'ajoute : une facture dont le PDF est déjà figé s'imprime quelle que soit
    l'adresse d'aujourd'hui. Les 5xx de l'installation restent globaux : ni sommaire ni fichier.
15. **AC-15 — L'écran dit ce qui manque.** *Avant le clic*, sous le bouton : les absentes déjà connues (ordre permanent,
    adresse incomplète) et, s'il en reste, le nombre de brouillons qui n'y seront pas. *Au clic* : l'écran lit d'abord le
    sommaire, remplace cette liste par celle du serveur — facture, locataire, cause, lien vers la facture ou le contact —,
    **puis** demande le fichier. Si `complete` est faux, un avis (`month-pdf-incomplete`, `role="alert"`) dit « Le fichier
    est incomplet : { included } factures sur { total }. » ; il reste affiché jusqu'au téléchargement suivant ou au
    changement de mois. `total` compte les imprimables et les `notPrintable`, sans les ordres permanents, dont l'absence
    est voulue. **Aucune facture imprimable** : pas de fichier ; l'écran s'arrête au sommaire et le dit, avec la liste ; la
    route du fichier, appelée seule, répond `409 LEASE_BATCH_PDF_EMPTY`. Le bouton est éteint, avec la raison, quand l'état
    du mois suffit à le savoir. Plus de 500 factures : `400 LEASE_BATCH_PDF_TOO_LARGE` aux deux routes, avant tout rendu,
    pour protéger la mémoire. Le sommaire en échec : pas de fichier, l'erreur seule.
16. **AC-16 — L'assemblage** : `kesh-qrbill`, module `assemblage`, `assembler(&[Vec<u8>]) -> Result<Vec<u8>, QrBillError>`,
    fonction pure par `printpdf::lopdf`. Toutes les pages, dans l'ordre, format A4 gardé ; le contenu de chaque page est
    **inchangé**, bulletin compris ; un seul document rend ses propres octets. Un document illisible : erreur, jamais une
    page de moins. L'appel tourne hors du fil asynchrone (`spawn_blocking`).
17. **AC-17 — Registre et guide** : les deux routes au registre (`LIB_ROUTES`) ; elles écrivent au premier rendu malgré le
    `GET`, comme celle d'une facture, et le registre le dit de la même façon. `docs/api-external.md` : les deux routes,
    leurs refus, les absentes et leurs raisons ; un client **lit le sommaire avant le fichier**, qui ne porte que les
    factures imprimables et dont le nom dit s'il est incomplet.

### Le brouillon né du lot

18. **AC-18 — Ce qui s'éteint** dans `InvoiceForm` quand `leaseId` n'est pas nul : contact, date, échéance, conditions,
    autoliquidation et projet, quantité, taux et compte de chaque ligne sont désactivés ; *Monter*, *Descendre*,
    *Supprimer* et les trois boutons d'ajout **ne s'affichent pas**. Restent ouverts : la désignation, le prix unitaire,
    et le code TVA **d'une ligne enregistrée sans code**, qui se propose et se change jusqu'à l'enregistrement. Une fonction
    pure (`champsVerrouilles(invoice, ligne)`) le dit ; elle vaut aussi après *Recharger* sur un conflit de version.
19. **AC-19 — Et l'écran dit pourquoi** (`invoice-lease-note`) : une phrase en tête, avec un lien vers le bail ; elle dit
    aussi que le brouillon ne suit pas la fiche, et qu'un administrateur peut l'effacer pour le refaire. Enregistrer sans
    rien changer réussit. `LEASE_INVOICE_FIELD_LOCKED`, s'il arrive quand même, s'affiche dans l'avis existant. Un
    brouillon ordinaire est inchangé, au balisage près.
20. **AC-20 — Types** : `InvoiceResponse` gagne `leaseId`, `leaseKind`, `leasePeriodStart`, `leasePeriodEnd`, et la ligne
    `leaseNature`.

### Textes, manuel

21. **AC-21 — Textes** : quatre locales, aucune chaîne en dur, `textes_coherents.rs` pour les deux refus du PDF.
22. **AC-22 — Manuel** : tâche T7 ; R1955 (« le compte rendu du lot demande de régler l'année ») devient vraie, preuve
    citée au Dev Agent Record.
23. **AC-23 — Accessibilité** : `axe` sans violation sur l'écran du mois, avec son compte rendu et sa fenêtre, et sur le
    brouillon verrouillé ; le résultat d'un geste est annoncé ; tout se fait au clavier.

## Textes (fr-CH, de-CH, it-CH, en-CH)

**Écran** (préfixe `leases-month-`) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `title` | Factures du mois | Rechnungen des Monats | Fatture del mese | Invoices of the month |
| `description` | Préparez, validez et imprimez les factures de loyer d’un mois. | Bereiten Sie die Mietzinsrechnungen eines Monats vor, validieren und drucken Sie sie. | Preparate, convalidate e stampate le fatture di pigione di un mese. | Prepare, validate and print the rent invoices for a month. |
| `prev` / `next` | Mois précédent / Mois suivant | Vorheriger Monat / Nächster Monat | Mese precedente / Mese successivo | Previous month / Next month |
| `next-blocked` | Les loyers se préparent un mois à l’avance au plus. | Mietzinse lassen sich höchstens einen Monat im Voraus vorbereiten. | Le pigioni si preparano al massimo con un mese di anticipo. | Rents can be prepared at most one month ahead. |
| `current` | Aller au mois courant | Zum aktuellen Monat | Vai al mese corrente | Go to the current month |
| `empty` | Aucun loyer pour ce mois. | Kein Mietzins für diesen Monat. | Nessuna pigione per questo mese. | No rent for this month. |
| `load-error` | Les loyers du mois n’ont pas pu être chargés. | Die Mietzinse des Monats konnten nicht geladen werden. | Impossibile caricare le pigioni del mese. | The rents of the month could not be loaded. |
| `col-period` | Période | Periode | Periodo | Period |
| `col-net` | Montant net | Nettobetrag | Importo netto | Net amount |
| `col-invoice` | Facture | Rechnung | Fattura | Invoice |
| `state-due` | À préparer | Vorzubereiten | Da preparare | To prepare |
| `state-draft` | Brouillon | Entwurf | Bozza | Draft |
| `state-validated` | Validée | Validiert | Convalidata | Validated |
| `state-cancelled` | Annulée | Storniert | Annullata | Cancelled |
| `state-missed` | Non facturé depuis le { $date } | Nicht verrechnet seit { $date } | Non fatturato dal { $date } | Not invoiced since { $date } |
| `badge-address` | Adresse incomplète | Adresse unvollständig | Indirizzo incompleto | Incomplete address |
| `badge-archived` | Bail archivé | Mietvertrag archiviert | Contratto archiviato | Archived lease |
| `vat-year` | L’année TVA de ce mois n’est pas réglée : réglez-la, puis préparez les factures. | Das MWST-Jahr dieses Monats ist nicht eingestellt: Stellen Sie es ein und bereiten Sie dann die Rechnungen vor. | L’anno IVA di questo mese non è impostato: impostatelo, poi preparate le fatture. | The VAT year of this month is not set: set it, then prepare the invoices. |
| `vat-year-link` | Ouvrir les paramètres TVA | MWST-Einstellungen öffnen | Aprire le impostazioni IVA | Open the VAT settings |
| `prepare-one` / `-other` | Préparer { $count } facture / factures | { $count } Rechnung / Rechnungen vorbereiten | Preparare { $count } fattura / fatture | Prepare { $count } invoice / invoices |
| `prepare-help` | Kesh crée des brouillons. Rien n’entre dans les comptes avant la validation. | Kesh erstellt Entwürfe. Vor der Validierung wird nichts verbucht. | Kesh crea delle bozze. Nulla entra nella contabilità prima della convalida. | Kesh creates drafts. Nothing enters the books before validation. |
| `preparing` | Préparation… | Wird vorbereitet… | Preparazione… | Preparing… |
| `validate-one` / `-other` | Valider { $count } brouillon / brouillons | { $count } Entwurf / Entwürfe validieren | Convalidare { $count } bozza / bozze | Validate { $count } draft / drafts |
| `validate-help` | Contrôlez les brouillons, puis validez-les ensemble. | Prüfen Sie die Entwürfe und validieren Sie sie dann gemeinsam. | Controllate le bozze, poi convalidatele insieme. | Check the drafts, then validate them together. |
| `validate-title-one` / `-other` | Valider { $count } facture de loyer ? / factures de loyer ? | { $count } Mietzinsrechnung / Mietzinsrechnungen validieren? | Convalidare { $count } fattura / fatture di pigione? | Validate { $count } rent invoice? / rent invoices? |
| `validate-body` | Total net : CHF { $amount }. Chaque facture reçoit un numéro et entre dans les comptes. | Nettototal: CHF { $amount }. Jede Rechnung erhält eine Nummer und wird verbucht. | Totale netto: CHF { $amount }. Ogni fattura riceve un numero ed entra nella contabilità. | Net total: CHF { $amount }. Each invoice gets a number and enters the books. |
| `validate-submit` | Valider les factures | Rechnungen validieren | Convalidare le fatture | Validate the invoices |
| `validating` | Validation… | Wird validiert… | Convalida… | Validating… |
| `pdf` | Télécharger le PDF du mois | PDF des Monats herunterladen | Scaricare il PDF del mese | Download the PDF of the month |
| `total` | Total du mois | Total des Monats | Totale del mese | Total for the month |
| `total-note` | Montants hors TVA. Les factures annulées n’y comptent pas. | Beträge ohne MWST. Stornierte Rechnungen zählen nicht mit. | Importi IVA esclusa. Le fatture annullate non vi sono comprese. | Amounts excluding VAT. Cancelled invoices are not counted. |
| `pdf-help` | Un seul fichier, à imprimer : une facture après l’autre. | Eine einzige Datei zum Drucken: eine Rechnung nach der anderen. | Un solo file da stampare: una fattura dopo l’altra. | A single file to print: one invoice after another. |
| `pdf-loading` | Assemblage… | Wird zusammengestellt… | Assemblaggio… | Assembling… |
| `pdf-none` | Aucune facture validée à imprimer pour ce mois. | Keine validierte Rechnung zum Drucken für diesen Monat. | Nessuna fattura convalidata da stampare per questo mese. | No validated invoice to print for this month. |
| `pdf-absent` | Absentes du PDF : | Nicht im PDF: | Assenti dal PDF: | Not in the PDF: |
| `pdf-absent-standing` | { $tenant } : paie par ordre permanent. | { $tenant }: zahlt per Dauerauftrag. | { $tenant }: paga con ordine permanente. | { $tenant }: pays by standing order. |
| `pdf-absent-address` | { $tenant } : adresse incomplète. Complétez le contact. | { $tenant }: Adresse unvollständig. Ergänzen Sie den Kontakt. | { $tenant }: indirizzo incompleto. Completate il contatto. | { $tenant }: incomplete address. Complete the contact. |
| `pdf-absent-cause` | Facture { $number }, { $tenant } : { $cause } | Rechnung { $number }, { $tenant }: { $cause } | Fattura { $number }, { $tenant }: { $cause } | Invoice { $number }, { $tenant }: { $cause } |
| `pdf-drafts-one` / `-other` | { $count } brouillon n’y figure pas : validez-le d’abord. / { $count } brouillons n’y figurent pas : validez-les d’abord. | { $count } Entwurf fehlt darin: Validieren Sie ihn zuerst. / { $count } Entwürfe fehlen darin: Validieren Sie sie zuerst. | { $count } bozza non vi figura: convalidatela prima. / { $count } bozze non vi figurano: convalidatele prima. | { $count } draft is not included: validate it first. / { $count } drafts are not included: validate them first. |
| `pdf-incomplete` | Le fichier est incomplet : { $included } factures sur { $total }. Corrigez les absentes, puis téléchargez-le de nouveau. | Die Datei ist unvollständig: { $included } von { $total } Rechnungen. Korrigieren Sie die fehlenden und laden Sie sie erneut herunter. | Il file è incompleto: { $included } fatture su { $total }. Correggete quelle assenti, poi scaricatelo di nuovo. | The file is incomplete: { $included } of { $total } invoices. Correct the missing ones, then download it again. |
| `pdf-nothing` | Aucun fichier : aucune facture de ce mois ne peut s’imprimer. | Keine Datei: Keine Rechnung dieses Monats lässt sich drucken. | Nessun file: nessuna fattura di questo mese può essere stampata. | No file: no invoice for this month can be printed. |
| `unknown` | L’opération a pu aboutir en partie. Voici l’état actuel du mois ; vous pouvez la relancer, aucune facture ne sera faite deux fois. | Der Vorgang wurde möglicherweise teilweise ausgeführt. Hier ist der aktuelle Stand des Monats; Sie können ihn wiederholen, keine Rechnung wird doppelt erstellt. | L’operazione può essere riuscita in parte. Ecco lo stato attuale del mese; potete rilanciarla, nessuna fattura sarà fatta due volte. | The operation may have partly succeeded. Here is the current state of the month; you can run it again, no invoice will be made twice. |

**Compte rendu** (préfixe `leases-report-`) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `title` | Compte rendu | Ergebnis | Resoconto | Report |
| `prepared-one` / `-other` | { $count } brouillon préparé. / brouillons préparés. | { $count } Entwurf / Entwürfe vorbereitet. | { $count } bozza preparata. / bozze preparate. | { $count } draft / drafts prepared. |
| `validated-one` / `-other` | { $count } facture validée. / factures validées. | { $count } Rechnung / Rechnungen validiert. | { $count } fattura convalidata. / fatture convalidate. | { $count } invoice / invoices validated. |
| `refused` | Refusées | Abgelehnt | Rifiutate | Refused |
| `warnings` | À contrôler | Zu prüfen | Da controllare | To check |
| `already` | Déjà facturés | Bereits verrechnet | Già fatturati | Already invoiced |
| `not-due` | Pas de facture ce mois | Keine Rechnung in diesem Monat | Nessuna fattura questo mese | No invoice this month |
| `not-due-next` | Prochaine période : { $date } | Nächste Periode: { $date } | Prossimo periodo: { $date } | Next period: { $date } |
| `not-due-end` | Le bail se termine avant une nouvelle période. | Der Mietvertrag endet vor einer neuen Periode. | Il contratto termina prima di un nuovo periodo. | The lease ends before a new period. |
| `lease-number` | Bail n° { $id } | Mietvertrag Nr. { $id } | Contratto n. { $id } | Lease no. { $id } |
| `marked-client` | { $tenant } n’était pas client : Kesh a coché sa case « Client ». | { $tenant } war kein Kunde: Kesh hat das Feld «Kunde» angekreuzt. | { $tenant } non era cliente: Kesh ha spuntato la casella «Cliente». | { $tenant } was not a client: Kesh ticked the "Client" box. |

**Codes** (préfixe `leases-code-`) :

| Code | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `LEASE_PERIOD_ALREADY_INVOICED` | Cette période a déjà sa facture. | Für diese Periode besteht bereits eine Rechnung. | Questo periodo ha già la sua fattura. | This period already has its invoice. |
| `LEASE_PERIOD_OVERLAP` | Une autre facture de ce bail couvre une partie de cette période. | Eine andere Rechnung dieses Mietvertrags deckt einen Teil dieser Periode ab. | Un’altra fattura di questo contratto copre una parte di questo periodo. | Another invoice of this lease covers part of this period. |
| `LEASE_TENANT_ARCHIVED` | Le locataire est archivé : réactivez son contact, puis relancez. | Der Mieter ist archiviert: Reaktivieren Sie den Kontakt und wiederholen Sie den Vorgang. | L’inquilino è archiviato: riattivate il contatto, poi rilanciate. | The tenant is archived: reactivate the contact, then run it again. |
| `LEASE_CHARGES_REGIME_NOT_AVAILABLE` | Le régime des charges de ce bail n’est pas encore facturé par Kesh. | Die Nebenkostenregelung dieses Mietvertrags wird von Kesh noch nicht verrechnet. | Il regime delle spese di questo contratto non è ancora fatturato da Kesh. | Kesh does not yet invoice the service-charge scheme of this lease. |
| `LEASE_VAT_YEAR_NOT_SET` | L’année TVA { $year } n’est pas réglée : réglez-la dans les paramètres TVA, puis relancez. | Das MWST-Jahr { $year } ist nicht eingestellt: Stellen Sie es in den MWST-Einstellungen ein und wiederholen Sie den Vorgang. | L’anno IVA { $year } non è impostato: impostatelo nelle impostazioni IVA, poi rilanciate. | VAT year { $year } is not set: set it in the VAT settings, then run it again. |
| `LEASE_VAT_MULTI_MONTH_UNSUPPORTED` | Kesh ne prépare pas une facture de plusieurs mois avec un code TVA : faites-la à la main, ou passez le bail au mois. | Kesh bereitet keine Rechnung über mehrere Monate mit MWST-Code vor: Erstellen Sie sie von Hand oder stellen Sie den Mietvertrag auf monatlich um. | Kesh non prepara una fattura di più mesi con un codice IVA: allestitela a mano, o passate il contratto al mese. | Kesh does not prepare an invoice for several months with a VAT code: make it by hand, or switch the lease to monthly. |
| `VAT_CODE_NOT_FOUND` | Le code TVA du bail n’existe plus : choisissez-en un autre. | Der MWST-Code des Mietvertrags existiert nicht mehr: Wählen Sie einen anderen. | Il codice IVA del contratto non esiste più: sceglietene un altro. | The VAT code of the lease no longer exists: choose another one. |
| `VAT_CODE_INACTIVE` | Le code TVA est désactivé : choisissez-en un autre sur la fiche de bail. | Der MWST-Code ist deaktiviert: Wählen Sie auf dem Mietvertragsblatt einen anderen. | Il codice IVA è disattivato: sceglietene un altro sulla scheda di locazione. | The VAT code is disabled: choose another one on the lease record. |
| `VAT_CODE_NOT_REGISTERED` | Ce code impose la TVA, mais la société n’y est pas inscrite à cette date. | Dieser Code belastet MWST, aber die Gesellschaft ist an diesem Datum nicht eingetragen. | Questo codice impone l’IVA, ma la società non è iscritta a questa data. | This code charges VAT, but the company is not registered on this date. |
| `VAT_CODE_NOT_VALID_FOR_METHOD` | Ce code TVA n’est pas admis par la méthode de décompte de l’année. | Dieser MWST-Code ist für die Abrechnungsmethode des Jahres nicht zulässig. | Questo codice IVA non è ammesso dal metodo di rendiconto dell’anno. | This VAT code is not allowed by the reporting method of the year. |
| `VAT_RATE_MISSING_AT_DATE` | Aucun taux de TVA n’est actif à cette date pour ce code. | Für diesen Code ist an diesem Datum kein MWST-Satz aktiv. | Nessuna aliquota IVA è attiva a questa data per questo codice. | No VAT rate is active on this date for this code. |
| `VAT_CODE_REQUIRED` | Une ligne n’a pas de code TVA : ouvrez le brouillon et choisissez-en un. | Einer Zeile fehlt der MWST-Code: Öffnen Sie den Entwurf und wählen Sie einen. | Una riga non ha codice IVA: aprite la bozza e sceglietene uno. | A line has no VAT code: open the draft and choose one. |
| `INVOICE_NOT_FOUND` | Cette facture n’existe plus. | Diese Rechnung existiert nicht mehr. | Questa fattura non esiste più. | This invoice no longer exists. |
| `LEASE_INVOICE_NOT_FROM_LEASE` | Cette facture n’est pas une facture de loyer : validez-la depuis sa fiche. | Diese Rechnung ist keine Mietzinsrechnung: Validieren Sie sie auf ihrer Seite. | Questa fattura non è una fattura di pigione: convalidatela dalla sua scheda. | This invoice is not a rent invoice: validate it from its own page. |
| `OPTIMISTIC_LOCK_CONFLICT` | La fiche ou la facture a changé entre-temps : relancez. | Das Blatt oder die Rechnung wurde inzwischen geändert: Wiederholen Sie den Vorgang. | La scheda o la fattura è cambiata nel frattempo: rilanciate. | The record or the invoice has changed in the meantime: run it again. |
| `DATABASE_ERROR` | Erreur technique : relancez. | Technischer Fehler: Wiederholen Sie den Vorgang. | Errore tecnico: rilanciate. | Technical error: run it again. |
| `LEASE_TENANT_ADDRESS_INCOMPLETE` | Adresse incomplète : la facture ne pourra pas s’imprimer. Complétez le contact. | Adresse unvollständig: Die Rechnung kann nicht gedruckt werden. Ergänzen Sie den Kontakt. | Indirizzo incompleto: la fattura non potrà essere stampata. Completate il contatto. | Incomplete address: the invoice cannot be printed. Complete the contact. |
| `LEASE_OTHER_INVOICE_IN_PERIOD` | Une autre facture du même locataire porte déjà un loyer dans cette période : contrôlez qu’il n’est pas facturé deux fois. | Eine andere Rechnung desselben Mieters enthält bereits einen Mietzins in dieser Periode: Prüfen Sie, dass er nicht doppelt verrechnet wird. | Un’altra fattura dello stesso inquilino porta già una pigione in questo periodo: controllate che non sia fatturata due volte. | Another invoice of the same tenant already includes a rent in this period: check that it is not invoiced twice. |
| `VAT_DOCUMENT_NOT_CODED` | La facture n’a pas de code TVA. | Die Rechnung hat keinen MWST-Code. | La fattura non ha codice IVA. | The invoice has no VAT code. |
| (inconnu) | Refusée ({ $code }) | Abgelehnt ({ $code }) | Rifiutata ({ $code }) | Refused ({ $code }) |

Les autres refus d'une validation (exercice absent ou clos, compte de débiteurs non réglé, facture qui n'est plus un
brouillon, total nul, trop de lignes pour le PDF) se relèvent au T0 dans `validate_invoice_handler` et le guide de l'API,
et reçoivent chacun leur libellé, sur le même modèle. Où un message du serveur existe dans les catalogues sous une clé
partagée (`error-*`), il se réemploie.

**PDF, serveur** (`error-lease-batch-pdf-*`) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `empty` | Aucune facture de loyer à imprimer pour ce mois. | Keine Mietzinsrechnung zum Drucken für diesen Monat. | Nessuna fattura di pigione da stampare per questo mese. | No rent invoice to print for this month. |
| `too-large` | Le PDF du mois porte au plus 500 factures. | Das PDF des Monats enthält höchstens 500 Rechnungen. | Il PDF del mese contiene al massimo 500 fatture. | The PDF of the month holds at most 500 invoices. |

**Brouillon et liste** :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `leases-month-link` | Factures du mois | Rechnungen des Monats | Fatture del mese | Invoices of the month |
| `invoice-lease-note` | Cette facture vient du lot des loyers. Seuls le texte et le prix des lignes se modifient ; le reste vient de la fiche de bail. Elle ne suit pas les changements faits ensuite sur la fiche : pour la refaire, un administrateur l’efface, puis le lot se relance. | Diese Rechnung stammt aus dem Mietzinslauf. Nur Text und Preis der Zeilen lassen sich ändern; der Rest kommt vom Mietvertragsblatt. Spätere Änderungen am Blatt übernimmt sie nicht: Um sie neu zu erstellen, löscht sie ein Administrator, dann wird der Lauf wiederholt. | Questa fattura proviene dal lotto delle pigioni. Si modificano solo il testo e il prezzo delle righe; il resto viene dalla scheda di locazione. Non segue le modifiche fatte in seguito sulla scheda: per rifarla, un amministratore la elimina, poi si rilancia il lotto. | This invoice comes from the rent batch. Only the text and price of the lines can be changed; the rest comes from the lease record. It does not follow later changes to the record: to redo it, an administrator deletes it, then the batch is run again. |
| `invoice-lease-note-link` | Ouvrir la fiche de bail | Mietvertragsblatt öffnen | Aprire la scheda di locazione | Open the lease record |

## Tests et mutations

Tests rouges d'abord. Sélecteurs par `data-testid` ou `id`.

- **`kesh-qrbill`**, `assemblage` : `assemble_trois_documents_dans_l_ordre` (pages comptées, texte de chacune) ;
  `contenu_de_chaque_page_inchange` (flux de contenu comparé à l'original, polices et images résolues) ;
  `facture_de_plusieurs_pages` ; `un_seul_document_rend_ses_octets` ; `document_illisible_refuse`.
- **`kesh-api`**, `tests/lease_invoices_pdf_e2e.rs` : `pdf_du_mois_assemble_les_validees` ; `brouillon_et_annulee_absents` ;
  `ordre_permanent_absent` (et `complete` reste vrai) ; `adresse_incomplete_absente` ;
  `adresse_effacee_apres_emission_presente` ; `une_facture_non_imprimable_ecartee_et_nommee` (caractère refusé : les autres
  sont au fichier, l'absente au sommaire avec son message) ; `fichier_fige_perdu_ou_altere_ecarte` ;
  `sommaire_et_fichier_concordent` (les numéros lus dans le texte du PDF sont exactement ceux de `printable`) ;
  `le_nom_du_fichier_dit_incomplet` ; `toutes_non_imprimables_aucun_fichier` ; `aucune_facture_a_imprimer` ;
  `octets_figes_inchanges_apres_le_lot` (empreintes avant et après) ; `autre_societe_absente` ; droits, clé de lecture,
  mois hors bornes.
- **Vitest** : `lease-month.test.ts` (`etatDeLigne`, bornes du mois, bouton plein selon l'étape, absentes connues
  du PDF ; `totauxDuMois` : trois états, annulée et montant nul hors du total, « 0.10 » plus « 0.20 » exactement égal
  à « 0.3 », avant tout arrondi d'affichage ; plus de cinquante lignes),
  `lease-batch-labels.test.ts` (tous les codes du guide), `leases-month-page.test.ts` (aucun `POST` à l'ouverture, envoi
  verrouillé, issue inconnue, Consultation, compte rendu, `vatYearNotSet`, total de la confirmation limité aux brouillons
  envoyés ; PDF : sommaire lu avant le fichier, avis d'incomplet, aucun appel du fichier sans imprimable), `InvoiceForm.lease.test.ts` (chaque contrôle
  de l'AC-18, ligne sans code, rechargement après conflit, brouillon ordinaire inchangé).
- **E2E**, `frontend/tests/e2e/leases-month.spec.ts` : `du mois à l'imprimé` (aperçu avec ses montants et son
  total, préparer, total inchangé, compte rendu, valider avec confirmation, PDF dont le texte porte les deux numéros, par `helpers/pdf.ts`) ; `relancer ne refait rien` ; `trimestre
  non dû` ; `adresse incomplète et ordre permanent absents du PDF, nommés à l'écran` ; `fichier incomplet : avis et nom du fichier` ; `brouillon du lot : prix modifié,
  reste éteint` et `enregistrer sans rien changer` ; `Consultation` ; `axe`.

**Mutations** (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | une facture non imprimable sautée sans figurer au sommaire | `une_facture_non_imprimable_ecartee_et_nommee` |
| M2 | exclusion de l'ordre permanent retirée | `ordre_permanent_absent` |
| M3 | exclusion de l'adresse appliquée aussi à un PDF figé | `adresse_effacee_apres_emission_presente` |
| M4 | PDF rendu de nouveau au lieu de `get_or_freeze` | `octets_figes_inchanges_apres_le_lot`, avec un contact renommé après l'émission |
| M5 | ordre des documents inversé | `assemble_trois_documents_dans_l_ordre` |
| M6 | filtre de société retiré | `autre_societe_absente` |
| M7 | *Déjà facturés* rangés sous *Refusées* | `leases-month-page.test.ts` |
| M8 | un libellé de code retiré | `lease-batch-labels.test.ts` |
| M9 | confirmation de la validation retirée | `leases-month-page.test.ts` |
| M10 | code TVA verrouillé sur une ligne sans code | `InvoiceForm.lease.test.ts` |
| M11 | verrou perdu après *Recharger* | `InvoiceForm.lease.test.ts` |
| M12 | rejeu automatique d'un `POST` | `leases-month-page.test.ts` |
| M13 | nom du fichier sans « incomplet » | `le_nom_du_fichier_dit_incomplet` |
| M14 | une facture non imprimable rend l'erreur globale | `une_facture_non_imprimable_ecartee_et_nommee` |
| M15 | fichier altéré laissé en erreur globale | `fichier_fige_perdu_ou_altere_ecarte` |
| M16 | avis d'incomplet retiré | `leases-month-page.test.ts` |
| M17 | total établi en `Number` | `lease-month.test.ts` (« 0.10 » plus « 0.20 ») |
| M18 | total borné à la page affichée | `lease-month.test.ts` |

## Recette visuelle

Captures sur une base de démonstration, données inventées, hors du dépôt (`kesh-gate-logs/`), thème clair ; jointes au
Dev Agent Record et au prompt de la revue. États à capturer :

1. écran du mois, avec ses montants et son total : vide ; loyers à préparer ; en cours de préparation ; brouillons ; tout validé ; en erreur ;
2. chaque état et chaque pastille du tableau ; « Non facturé depuis le… » ; dernier mois, « Mois suivant » éteint ;
3. année TVA non réglée ;
4. compte rendu : réussite seule ; les quatre rubriques remplies ; issue inconnue ;
5. fenêtre de validation, avec son total ;
6. PDF : bouton avec ses absentes connues ; bouton éteint ; fichier incomplet, avis et liste ; aucune facture imprimable ;
   **le fichier lui-même**, trois factures dont une
   de deux pages, bulletins comparés à ceux des PDF séparés ;
7. brouillon né du lot : verrouillé ; avec une ligne sans code TVA ; brouillon ordinaire, pour comparer ;
8. écran vu par Consultation ; une fois en allemand, à 1280 px.

## Tâches

- [ ] **T0 — Départ** : relire les 80-5a, 80-5a-bis, 80-4c et 80-4c-bis **livrées** ; relever tous les codes
  qu'une validation peut rendre ; annoncer au contributeur de la TVA la reprise d'`InvoiceForm.svelte` ; mesurer la taille
  d'un PDF émis et celle d'un lot de cinquante, à consigner.
- [ ] **T1 — Tests rouges** ; commit.
- [ ] **T2 — Assemblage** dans `kesh-qrbill` (AC-16) ; commit.
- [ ] **T3 — Sommaire et fichier du PDF** (AC-13, AC-14, refus de l'AC-15, AC-17) ; commit.
- [ ] **T4 — Écran du mois**, gestes et compte rendu (AC-1 à AC-12), PDF à l'écran (AC-15) ; commit à chaque étape.
- [ ] **T5 — Brouillon né du lot** (AC-18 à AC-20) ; commit.
- [ ] **T6 — Textes et E2E** (AC-21, AC-23) ; commit.
- [ ] **T7 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté). Les 80-5a et 80-5a-bis ont écrit
  les règles dans « Préparer les factures du mois » ; ici viennent les **étapes d'écran** et les seules règles neuves.
  **Une règle, une fois** :
  - où trouver l'écran ; mois ouvert d'abord ; ce que l'aperçu montre, et ce qu'il n'annonce pas (renvoi à la règle de
    l'état du mois) ; ouvrir l'écran n'écrit rien ;
  - le total du mois : ce qui y compte (à préparer, brouillons, validées, hors TVA) et ce qui n'y compte pas (annulées) ;
    une facture de plusieurs mois y compte entière dans chacun de ses mois, si bien que les totaux de mois successifs ne
    s'additionnent pas ; un loyer que la préparation refuse y reste, « À préparer » ;
  - préparer ne demande pas de confirmation, valider en demande une ; la validation prend tous les brouillons de loyer du
    mois affiché, 500 par clic ;
  - le compte rendu ne se garde pas : l'état du mois, si ; que faire après une coupure ;
  - le PDF : les factures validées du mois, une par une dans un fichier ; **absentes** : ordre permanent, et toute facture
    qui ne peut pas s'imprimer (adresse incomplète, caractère refusé, compte bancaire absent, fichier émis perdu ou
    altéré) ; l'écran les nomme avec leur cause, et le nom du fichier porte « incomplet » ; corriger, puis télécharger de
    nouveau ; aucun fichier si rien ne s'imprime ; la facture à ordre permanent se télécharge depuis sa fiche ; le premier
    téléchargement fige chaque facture (renvoi à la règle de la facturation) ; une facture annulée ou en brouillon n'y est
    pas ; 500 au plus ;
  - brouillon né du lot : ce qui est éteint et pourquoi (renvoi à la règle de la 80-5a, sans la recopier) ;
  - droits : Comptable et Administrateur préparent et valident ; tout rôle voit l'état et télécharge le PDF ;
  - Kesh n'envoie pas le lot par e-mail et n'écrit aucun courrier ;
  - tableau `keshrefus` : les refus du PDF ; les codes du compte rendu que la 80-5a n'a pas décrits.

  *Phrases à recontrôler* : R1955, R1957, R531, R554. Capture neuve de l'écran du mois, données inventées. Le PDF du
  manuel ne se commite pas ; brochure et fiche technique se relisent à la release, la fonction y étant neuve.
- [ ] **T8 — Recette visuelle** et mutations M1 à M18 ; commit.
- [ ] **T9 — Gates** : base remise à zéro, gate complet, contrôles du frontend, E2E complet au dernier commit de code ;
  Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Pourquoi un sommaire, puis le fichier.** Un corps `application/pdf` ne porte pas la liste des absentes. *Écartés* : un
  en-tête HTTP (taille bornée par les mandataires) ; un JSON qui porterait le PDF en base64 (un tiers de plus en mémoire,
  jusqu'à 500 factures) ; une page de garde dans le fichier (elle s'imprimerait avec les factures) ; un nouveau rendu de
  toutes les factures (contredit D6). Le premier appel rend et fige, le second assemble : rien ne se rend deux fois.
- **Entre les deux lectures**, une seconde : une facture validée, corrigée ou annulée dans l'intervalle ferait différer le
  fichier de la liste. Cas rare, écrit et non codé ; le nom du fichier, lui, est jugé au moment où il se fait.
- **Le `GET` écrit** au premier rendu : c'est déjà le cas de la facture seule (arbitrage 8 de la 25-6-b). Un figement
  interrompu à mi-lot est sans conséquence, la relance adopte les documents figés.
- **Les assertions sur le PDF** se font sur les flux de contenu, non sur l'image : la recette compare les bulletins à l'œil.
- **Cas rares, écrits et non codés** : deux personnes qui préparent en même temps (le serveur refuse les doublons, le
  second voit « Déjà facturés ») ; un mois de plus de 500 brouillons (on clique deux fois) ; un trimestre validé apparaît
  dans le PDF de chacun de ses trois mois.
- **Angles morts assumés** : l'aperçu n'annonce pas un locataire archivé, un taux manquant ou le refus « plusieurs mois et
  code TVA » (80-5a-bis, AC-1) ; le compte rendu les dit. Les noms du compte rendu viennent de l'état relu.
- **Périmètre exclu** : envoi du lot par e-mail ; courriers ; règlement et rapprochement (Epic 116) ; prorata, forfait,
  acompte (Epic 117) ; choix des baux ou des brouillons un par un dans le lot ; mention du bail sur la fiche d'une facture
  validée ; filtre « loyers » dans la liste des factures ; tableau de bord.
- **Recoupements** : `InvoiceForm.svelte` et `VatCodeSelect` avec les Epics 86 et 87 du contributeur ; `kesh-qrbill` avec
  la story de #2218 ; catalogues et `sitesTotal` avec tout epic d'écran.

### Écarts entre l'epic, les contrats et le code

1. Levé : l'epic comptait quatre modules au plus ; il en compte cinq, avec le domaine des factures.
2. Levé : l'aperçu n'avait ni montant ni adresse incomplète ; la 80-5a-bis les porte depuis le 2026-12-26.
3. L'epic veut que « le compte rendu » dise les absentes du PDF. Ce compte rendu disparaît au rechargement ; l'écran les
   dit donc sous le bouton du PDF (AC-15).
4. L'epic nomme la date, l'ajout et le retrait de ligne ; le serveur verrouille bien davantage (80-5a, AC-14). AC-18 suit
   le serveur.

## Questions au Project Lead

**Tranchées par lui le 2026-12-26** :

- **Q1 — Montant et adresse dans l'aperçu** : oui, l'aperçu affiche les montants (D1) ; les trois champs de lecture sont à
  la 80-5a-bis (AC-1).
- **Q3 — Mois ouvert d'abord** : le mois courant (D8).
- **PDF du lot** : toutes les factures imprimables, les autres écartées et nommées (D3).

**À confirmer** :

- **Q2 — Faut-il couper le PDF ?** *Recommandation* : **non.** Cinq modules, la borne ; les deux moitiés se tiennent, et la
  coupe ajouterait une story au chemin critique. Si la validation recycle, le PDF (AC-13 à AC-17) se détache sans dommage.
  L'epic, à douze stories, compte la 80-5b entière ; la fiche suit la recommandation.

## Notes de version

- **Factures de loyer du mois** : un écran montre les loyers d'un mois, prépare les brouillons, les valide ensemble et les
  réunit en un PDF à imprimer. Il affiche le montant de chaque facture et le total du mois. Un compte rendu dit, bail par
  bail, ce qui a été fait ou refusé ; les factures qui ne peuvent pas s'imprimer sont nommées avec leur cause.
- **Brouillon d'une facture de loyer** : seuls le texte et le prix des lignes se modifient ; l'écran dit pourquoi.
- **Guide de l'API** : routes `GET /api/v1/leases/invoices/pdf` et `GET /api/v1/leases/invoices/pdf/contents` (ajout).

## Change Log

- 2026-12-26 — Fiche rédigée. Cinq modules, 23 critères, 10 tâches (T0 à T9), 12 mutations, 3 questions ouvertes.

- 2026-12-26 — **Décisions du Project Lead portées**, avant toute validation : montants et total du mois (AC-3, AC-8, D1) ;
  mois courant (D8) ; le PDF ne refuse plus tout quand une facture ne s'imprime pas, il l'écarte et la nomme (D3, AC-13 à
  AC-15 récrits, sommaire lu avant le fichier, `LEASE_BATCH_PDF_BLOCKED` retiré). Q1 et Q3 tranchées. Dépendance à la
  80-4c devenue la 80-4c-bis. M1 change d'objet, M13 à M18 ajoutées. Les numéros des critères ne bougent pas. Cinq modules,
  23 critères, 10 tâches (T0 à T9), 18 mutations, 1 question à confirmer (Q2).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
