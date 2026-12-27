# Correctif #2297, lot A : un nom de fournisseur trop long se dit à la création du lot de paiement

Status: backlog

*Fiche rédigée le 2026-12-27, code lu à `007283108` (`main`) et à `ab139dd5a` (`epic/119-bugs-simples`). Rien n'a été compilé ni exécuté. Issue #2297 (P2).* **Release visée : v0.31.0** (numéro provisoire), ou plus tôt si la story est développée, relue et verte à une coupure antérieure. Sans migration ; ⚠️ contrat de l'API, donc une release `b`. **Base : `epic/119-bugs-simples`**, qui porte la 119-1 (`texte_du_fichier`). Elle ne part donc jamais avant cet epic. Fiche sœur : `fix-2297b-nom-de-contact-limite-a-la-saisie.md`, indépendante.

Abréviations : **PB** = `crates/kesh-db/src/repositories/payment_batches.rs` ; **PN** = `crates/kesh-payment/src/pain001/mod.rs` ; **PL** = `frontend/src/routes/(app)/payment-batches/+page.svelte`. Numéros de ligne : ceux de `main`.

## Story

En tant que comptable, je veux savoir, dès la création du lot, quel fournisseur a un nom trop long pour la banque, afin de ne pas découvrir le problème au téléchargement du fichier.

## Décisions de Guy du 2026-12-27

1. Une facture n'est **pas** écartée du lot à cause du nom de son fournisseur.
2. La création du lot dit, en nommant le fournisseur, que son nom dépasse 70 caractères et qu'il faut le raccourcir. Le lot se crée une fois le nom corrigé. Rien n'est écarté en silence ; jamais d'erreur 500 au téléchargement.
3. La taille du nom se limite dès la saisie d'un contact.

Cette fiche porte les décisions 1 et 2. La décision 1 remplace la phrase de l'issue « les autres factures partent ».

## Constat (lu au code)

`create_batch` ne lit pas le nom du fournisseur (`validate_invoice_for_batch`, PB:576). Le premier téléchargement lit le nom **du moment** (PB:1590) et celui de la société (PB:1580). `generate_pain001` refuse plus de 70 caractères (PN:194-198), et PB:1635 en fait un `DbError::Invariant`, donc une erreur 500. La communication ne peut pas dépasser : 64 caractères en base, 140 admis.

**La société (compte débité).** Son nom est limité à 70 à l'assistant et dans *Paramètres → Organisation* (`companies.rs:515`). Un nom plus long peut encore venir d'une ancienne version ou d'une sauvegarde : il donne la même erreur 500, pour tous les lots.

Limiter la saisie (lot B) ne suffit pas : des noms longs sont déjà en base, et une sauvegarde peut en rapporter.

## Ce qu'il faut faire

**A1. Une seule règle, celle du fichier.** PN expose `NAME_MAX` et une fonction publique, par exemple `check_party_name(nom) -> Result<(), PaymentError>`, qui passe le nom par `texte_du_fichier` (119-1) puis `check_len`. `generate_pain001`, la création et le premier téléchargement jugent par elle.

L'unité est le **caractère Unicode**, compté après le remplacement des signes typographiques. En alphabet latin, ce remplacement n'allonge jamais : un nom de 70 caractères en fiche tient toujours dans le fichier.

**A2. À la création.** Le contrôle du nom vient en **dernier** dans `validate_invoice_for_batch` : une facture déjà refusée pour une autre raison (payée, sans IBAN…) garde ce motif et ne bloque pas le lot par son nom.

Chaque facture en cause entre dans `failed[]` avec le code `SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG` et `details { contactId, contactName, length, maxLength }`. S'il y en a au moins une, **aucun lot n'est créé** : `200`, `batch: null`, rien d'écrit ni d'audité. Toutes les factures sont examinées, pour nommer tous les fournisseurs d'un coup.

Compatibilité avec le *Pattern batch* du CLAUDE.md : le motif reste propre à la facture, dans `failed[]`, en `200` ; ce n'est pas une `AppError` globale. Ce qui est neuf : les autres factures valides ne sont ni dans un lot ni dans `failed[]`. Le guide de l'API et le doc-comment de la réponse (« `null` si aucune facture n'a été acceptée ») doivent le dire.

**A3. La société.** Nom trop long : `409 PAYMENT_BATCH_COMPANY_NAME_TOO_LONG`, `details { length, maxLength }`, avant l'examen des factures. Le refus vise tout le lot, comme ceux du compte débité.

**A4. Au premier téléchargement.** Même contrôle avant d'écrire le fichier :
- fournisseur : `409 PAYMENT_BATCH_CREDITOR_NAME_TOO_LONG`, `details { paymentBatchId, maxLength, creditors: [{ contactId, contactName, length }] }`, chaque fournisseur une fois ;
- société : le code de A3.

Ces refus viennent après ceux qui existent (lot annulé, ligne libérée, compte sans IBAN). Rien n'est écrit, gardé ni audité. Un fichier déjà gardé se rend tel quel.

**Lots déjà créés** : le téléchargement nomme le fournisseur ; on raccourcit le nom et on télécharge de nouveau, car le fichier lit le nom du moment. Le lot n'a pas à être refait.

**A5. L'écran** (PL). Quand le code de A2 est présent, le titre « Factures non incluses » cède la place au message « Aucun lot n'a été créé… », et la sélection **reste cochée** (PL:302 la vide aujourd'hui). La liste montre chaque motif. La fiche du lot affiche déjà le message d'un `409`.

**A6. Garde.** `kesh-db`, qui dépend des deux crates, vérifie par un test que `kesh_payment::pain001::NAME_MAX == kesh_qrbill::validation::NAME_MAX`.

### Textes (quatre langues)

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `payment-batches-failed-creditor-name-too-long` | Le nom du fournisseur « { $name } » est trop long pour la banque ({ $count } caractères, 70 au plus) : raccourcissez-le dans le carnet d'adresses. | Der Name des Lieferanten „{ $name }“ ist zu lang für die Bank ({ $count } Zeichen, höchstens 70): Kürzen Sie ihn unter Kontakte. | Il nome del fornitore « { $name } » è troppo lungo per la banca ({ $count } caratteri, al massimo 70): accorciatelo in Contatti. | The supplier name “{ $name }” is too long for the bank ({ $count } characters, 70 at most): shorten it in Contacts. |
| `payment-batches-none-created-name-too-long` | Aucun lot n'a été créé. Raccourcissez d'abord le nom signalé ci-dessous, puis créez le lot. | Es wurde kein Stapel erstellt. Kürzen Sie zuerst den unten genannten Namen und erstellen Sie dann den Stapel. | Nessun lotto è stato creato. Accorciate prima il nome indicato qui sotto, poi create il lotto. | No batch was created. First shorten the name shown below, then create the batch. |
| `payment-batches-errors-creditor-name-too-long` | Le fichier ne peut pas être produit : un nom de fournisseur dépasse 70 caractères, la limite de la banque ({ $names }). Raccourcissez-le dans le carnet d'adresses, puis téléchargez de nouveau. | Die Datei kann nicht erstellt werden: Ein Lieferantenname überschreitet 70 Zeichen, die Grenze der Bank ({ $names }). Kürzen Sie ihn unter Kontakte und laden Sie die Datei erneut herunter. | Il file non può essere creato: un nome di fornitore supera 70 caratteri, il limite della banca ({ $names }). Accorciatelo in Contatti, poi scaricate di nuovo. | The file cannot be produced: a supplier name exceeds 70 characters, the bank's limit ({ $names }). Shorten it in Contacts, then download again. |
| `payment-batches-errors-company-name-too-long` | Le nom de votre société dépasse 70 caractères, la limite de la banque. Un administrateur doit le raccourcir dans Paramètres → Organisation. | Der Name Ihres Unternehmens überschreitet 70 Zeichen, die Grenze der Bank. Ein Administrator muss ihn unter Einstellungen → Organisation kürzen. | Il nome della vostra azienda supera 70 caratteri, il limite della banca. Un amministratore deve accorciarlo in Impostazioni → Organizzazione. | Your company name exceeds 70 characters, the bank's limit. An administrator must shorten it in Settings → Organisation. |

Les mots des menus et du lot suivent les catalogues actuels (`nav-contacts`, `payment-batches-created`, `invoice-pdf-error-too-long-company-name`).

## Critères d'acceptation

1. **AC-1** — Une facture au fournisseur trop long et une facture valide : `200`, `batch: null`, `failed[]` nomme le fournisseur ; ni lot, ni ligne, ni audit. Le nom raccourci, la même demande crée le lot avec les **deux** factures.
2. **AC-2** — Plusieurs fournisseurs trop longs sont tous nommés, dans l'ordre de la demande.
3. **AC-3** — Une facture déjà refusée pour un autre motif garde ce motif et n'empêche pas le lot des autres, même si son fournisseur a un nom trop long.
4. **AC-4** — 70 caractères passent, 71 sont refusés, lettres accentuées comprises. Un nom de plus de 70 en fiche qui tient en 70 après remplacement (caractère invisible) passe à la création **et** au téléchargement.
5. **AC-5** — Un lot déjà créé dont le fournisseur est trop long : `409` qui le nomme, jamais `500` ; ni fichier gardé, ni date, ni audit. Après correction, le téléchargement réussit.
6. **AC-6** — Société trop longue : `409 PAYMENT_BATCH_COMPANY_NAME_TOO_LONG` à la création et au premier téléchargement.
7. **AC-7** — Un fichier déjà gardé se rend à l'identique, même si le nom s'est allongé depuis.
8. **AC-8** — L'écran dit qu'aucun lot n'est créé, nomme le fournisseur, garde la sélection. Les autres refus s'affichent comme avant.
9. **AC-9** — Textes dans les quatre langues ; manuel et guide de l'API à jour.

## Tâches (tests rouges d'abord)

- [ ] **T0** — Vérifier que la 119-1 est dans la base ; rejouer le constat.
- [ ] **T1** — Tests rouges.
  - `kesh-payment` : 70, 71, caractère invisible retiré.
  - `kesh-db/tests/payment_batches_repository.rs` : `a_long_creditor_name_creates_no_batch_and_names_all`, `another_refusal_comes_before_the_name`, `the_batch_is_created_once_the_name_is_shortened`, `a_kept_file_ignores_a_longer_name`.
  - `kesh-api/tests/payment_batches_telechargement_e2e.rs` : AC-5 et AC-6. Le nom long se pose par SQL : le lot B fermera la route.
- [ ] **T2** — PN, PB, deux variantes `DbError` et leur réponse dans `errors.rs`. `vat_recoding.rs:1363` énumère les variantes : les y ajouter.
- [ ] **T3** — Vitest rouges (`payment-batches-page.test.ts`, `payment-batch-helpers.test.ts`), puis `failedItemLabel` et PL.
- [ ] **T4** — Clés i18n, manuel, `docs/api-external.md`. Pas de PDF commité.
- [ ] **T5** — Playwright, `payment-batches.spec.ts` : refus nommé, sélection gardée, nom corrigé, lot créé. Captures : refus à la création, refus au téléchargement.
- [ ] **T6** — Mutations : juger le nom sans remplacement ; mettre le contrôle du nom en premier ; créer le lot malgré le refus ; retirer le contrôle du téléchargement. Grep du symptôme : `génération pain.001`, `Factures non incluses`, « aucune facture n'a été acceptée ».

Gate complet avant le push de clôture : un repository de `kesh-db` change. Cinq modules : `kesh-payment`, `kesh-db`, `kesh-api`, `kesh-i18n`, `payment-batches`.

## Règles du manuel (texte prêt)

`factures-fournisseurs-et-paiements.tex`, § *Paiements par fichier pain.001*, après « Les signes du fichier » (119-1) :

> \paragraph{Un nom trop long.} La banque n'admet pas un nom de plus de 70 caractères. Si celui d'un fournisseur est plus long, Kesh ne crée \textbf{aucun lot}, pas même pour les autres factures~: il nomme le fournisseur. Raccourcissez son nom dans le carnet d'adresses, puis créez le lot. Si le fournisseur est archivé, son nom ne se change plus~: payez la facture sans lot, depuis sa fiche. Pour un lot déjà créé, c'est le téléchargement qui nomme le fournisseur~: corrigez le nom, puis téléchargez de nouveau. Si c'est le nom de votre société qui est trop long, un administrateur le raccourcit dans \emph{Paramètres} → \emph{Organisation}.

La phrase sur le contact archivé se corrige si *Réactiver* est entré entre-temps : « réactivez-le d'abord ».

`docs/api-external.md` : les trois codes et leurs `details` ; `batch: null` avec des factures valides absentes de `failed[]`.

## Notes de version

- ⚠️ **Lot de paiement : un nom de fournisseur trop long se dit à la création du lot.** Kesh nomme le fournisseur et ne crée aucun lot tant que le nom n'est pas raccourci : `POST /payment-batches` rend `batch: null` et `SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG`. Le téléchargement d'un lot déjà créé nomme aussi le fournisseur, au lieu d'une erreur interne (refs #2297).

## Angles morts assumés

- **Grec et cyrillique : hors de cette fiche.** Kesh écrit ces lettres telles quelles et le manuel le dit (119-1). Issue à part, à ouvrir avant de fermer #2297.
- Un fournisseur archivé au nom trop long ne se corrige pas : `contacts::update` refuse un archivé (`contacts.rs:559`). Le manuel donne l'issue.
- Quitter l'écran des lots pour corriger la fiche perd la sélection.
- Dans certaines écritures non latines, la composition des accents peut allonger un nom : le contrôle, fait sur le texte du fichier, le refuse proprement.
- Le nombre de noms trop longs dans les livres réels n'a pas été mesuré.

## Conflits prévus

| Branche | Recoupement | Geste |
|---|---|---|
| 119-1 | PN, guide, chapitre des paiements | aucun : elle est dans la base |
| 118-3 | même chapitre du manuel, catalogues | textuel |
| `story/fix-reactiver-un-contact` | guide ; phrase sur l'archivé | la corriger au second arrivé |
| TVA (Epics 86, 87) | `errors.rs` des deux crates, guide, chapitre | garder les deux côtés |
| Lot B | catalogues, guide | textuel |

## Questions au Project Lead

Aucune : les décisions 1 et 2 suffisent.

## Dev Agent Record

*(à remplir au développement)*

## Change Log

- 2026-12-27 : fiche issue du découpage de `fix-2297-nom-de-fournisseur-trop-long.md` (sept modules, plus de cinq). Trouvé en lisant : le nom de la société donne la même erreur 500 (A3).
