# Correctif #2297 : nom de fournisseur trop long pour la banque

Status: backlog

*Fiche rédigée le 2026-12-27, branche `story/fix-2297-nom-de-fournisseur-trop-long`, code lu à `007283108` (`main`) ; la 119-1 lue à `ab139dd5a` (`epic/119-bugs-simples`). Rien n'a été compilé ni exécuté. Issue #2297 (P2). Release proposée : v0.30.0 (numéro provisoire). Sans migration. ⚠️ Contrat de l'API.*

Abréviations : **PB** = `crates/kesh-db/src/repositories/payment_batches.rs` ; **PN** = `crates/kesh-payment/src/pain001/mod.rs` ; **RT** = `crates/kesh-api/src/routes/contacts.rs` ; **PG** = `frontend/src/routes/(app)/contacts/+page.svelte` ; **PL** = `frontend/src/routes/(app)/payment-batches/+page.svelte` ; **SCP** = `frontend/src/lib/features/supplier-invoices/SupplierCreatePanel.svelte`.

## Story

En tant que comptable, je veux savoir, dès la création du lot, quel fournisseur a un nom trop long pour la banque, et ne plus pouvoir saisir un tel nom, afin de ne pas découvrir le problème au téléchargement du fichier.

## Décisions de Guy du 2026-12-27

1. Une facture n'est **pas** écartée du lot à cause du nom de son fournisseur.
2. La création du lot dit, en nommant le fournisseur, que son nom dépasse 70 caractères et qu'il faut le raccourcir. Le lot se crée une fois le nom corrigé. Rien n'est écarté en silence ; jamais d'erreur 500 au téléchargement.
3. La taille du nom se limite dès la saisie d'un contact.

La décision 1 remplace la phrase de l'issue « les autres factures partent ».

## Constat (lu au code)

**Le lot.** `create_batch` ne lit pas le nom du fournisseur (`validate_invoice_for_batch`, PB:576). Le premier téléchargement lit le nom **du moment** (PB:1590) et celui de la société (PB:1580). `generate_pain001` refuse plus de 70 caractères (PN:194-198), et PB:1635 en fait un `DbError::Invariant`, donc une erreur 500. La communication ne peut pas dépasser : 64 caractères en base, 140 admis.

**Où naît un nom de contact :**

| Entrée | Aujourd'hui | Avec la limite |
|---|---|---|
| Formulaire des contacts | raison sociale : 255 (PG:588) ; prénom et nom : 70 **chacun**, refus du serveur | 70 pour le nom entier, dit sous le champ |
| Panneau *Nouveau fournisseur* d'une facture (SCP) | rien à l'écran ; refus du serveur | même contrôle, même message |
| API `POST` et `PUT /contacts` | 255 (RT:38, RT:450) ; personne : 70 + 70, soit 141 une fois composé (RT:431-433) | 70 pour le nom composé |
| Facture importée ou QR lue | 70 déjà (`imported_supplier_invoice.rs:213`) ; ne crée aucun contact, préremplit SCP | rien à faire |
| CSV | Kesh n'importe pas de contacts | sans objet |
| `.keshbackup` | noms repris tels quels, sans contrôle | inchangé : un nom long peut revenir |
| Assistant de démarrage | crée la société, pas un contact ; 70 déjà (`onboarding.rs:560`) | rien à faire |
| Données de démonstration et de test (`kesh-seed`) | écrivent par le dépôt, sans passer par la route | inchangé |
| MCP | aucun outil n'écrit un contact | sans objet |

**Ce que Kesh fait aujourd'hui d'un client au nom de plus de 70 caractères :**

- QR-facture : refusée en `400`, message clair et traduit, « Le nom du client dépasse 70 caractères » (`validation.rs:431`, `invoice_pdf_service.rs:1048`) ;
- PDF d'une facture et rappel : même refus, car ils portent la QR-facture (`render_document`, `invoice_email.rs:604`, `:1433`) ; un PDF déjà figé se rend tel quel ;
- avoir : le PDF n'a pas de QR et ne contrôle pas ce nom.

La limite vaut donc pour **tous** les contacts, pas seulement les fournisseurs.

**La société (compte débité).** Son nom est limité à 70 à l'assistant et dans *Paramètres → Organisation* (`companies.rs:515`). Un nom plus long peut encore venir d'une ancienne version ou d'une sauvegarde : il donne la même erreur 500, pour tous les lots.

## Ce qu'il faut faire

### Lot A — le lot de paiement (décisions 1 et 2)

**A1. Une seule règle, celle du fichier.** PN expose `NAME_MAX` et une fonction publique, par exemple `check_party_name(nom) -> Result<(), PaymentError>`, qui passe le nom par `texte_du_fichier` (119-1) puis `check_len`. `generate_pain001`, la création et le premier téléchargement jugent par elle. Le lot A se développe donc **après l'entrée de la 119-1**.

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

### Lot B — la saisie d'un contact (décision 3)

**B1. Serveur.** `validate_common` refuse en `400 VALIDATION_ERROR` un nom composé de plus de `kesh_qrbill::validation::NAME_MAX` (70) caractères : « Le nom dépasse 70 caractères (83) : la QR-facture et la banque n'en admettent pas davantage. » Pour une personne : « Le prénom et le nom ensemble dépassent 70 caractères, espace comprise (83)… ». Les limites de 70 par champ restent, avant.

**B2. Un ancien nom se garde.** `validate_common` reçoit le nom enregistré, comme `stored_country` (RT:836). Au `PUT`, un nom long est admis s'il est **égal** au nom enregistré ; celui-ci est comparé après la même mise en forme (accents composés, 119-1). Tout nom changé doit tenir en 70.

**B3. Écrans** (PG et SCP). Une fonction commune dans `features/contacts` compose le nom, le met en NFC, compte les caractères et connaît le nom enregistré. Trop long : message sous le champ, avec le nombre saisi, et bouton inactif. **Pas de `maxlength`** : il couperait sans rien dire un nom collé, ce que la story 48-15 a retiré (#1334). Pas de compteur permanent : le message donne le nombre.

**B4. Garde.** Un test de `kesh-db`, qui dépend des deux crates, vérifie que `kesh_qrbill::validation::NAME_MAX == kesh_payment::pain001::NAME_MAX`. La colonne reste `VARCHAR(255)`.

### Textes (quatre langues)

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `payment-batches-failed-creditor-name-too-long` | Le nom du fournisseur « { $name } » est trop long pour la banque ({ $count } caractères, 70 au plus) : raccourcissez-le dans le carnet d'adresses. | Der Name des Lieferanten „{ $name }“ ist zu lang für die Bank ({ $count } Zeichen, höchstens 70): Kürzen Sie ihn unter Kontakte. | Il nome del fornitore « { $name } » è troppo lungo per la banca ({ $count } caratteri, al massimo 70): accorciatelo in Contatti. | The supplier name “{ $name }” is too long for the bank ({ $count } characters, 70 at most): shorten it in Contacts. |
| `payment-batches-none-created-name-too-long` | Aucun lot n'a été créé. Raccourcissez d'abord le nom signalé ci-dessous, puis créez le lot. | Es wurde kein Stapel erstellt. Kürzen Sie zuerst den unten genannten Namen und erstellen Sie dann den Stapel. | Nessun lotto è stato creato. Accorciate prima il nome indicato qui sotto, poi create il lotto. | No batch was created. First shorten the name shown below, then create the batch. |
| `payment-batches-errors-creditor-name-too-long` | Le fichier ne peut pas être produit : un nom de fournisseur dépasse 70 caractères, la limite de la banque ({ $names }). Raccourcissez-le dans le carnet d'adresses, puis téléchargez de nouveau. | Die Datei kann nicht erstellt werden: Ein Lieferantenname überschreitet 70 Zeichen, die Grenze der Bank ({ $names }). Kürzen Sie ihn unter Kontakte und laden Sie die Datei erneut herunter. | Il file non può essere creato: un nome di fornitore supera 70 caratteri, il limite della banca ({ $names }). Accorciatelo in Contatti, poi scaricate di nuovo. | The file cannot be produced: a supplier name exceeds 70 characters, the bank's limit ({ $names }). Shorten it in Contacts, then download again. |
| `payment-batches-errors-company-name-too-long` | Le nom de votre société dépasse 70 caractères, la limite de la banque. Un administrateur doit le raccourcir dans Paramètres → Organisation. | Der Name Ihres Unternehmens überschreitet 70 Zeichen, die Grenze der Bank. Ein Administrator muss ihn unter Einstellungen → Organisation kürzen. | Il nome della vostra azienda supera 70 caratteri, il limite della banca. Un amministratore deve accorciarlo in Impostazioni → Organizzazione. | Your company name exceeds 70 characters, the bank's limit. An administrator must shorten it in Settings → Organisation. |
| `contact-error-name-too-long` (corrigée) | Le nom compte { $count } caractères ; 70 au plus, la limite de la QR-facture et de la banque. | Der Name hat { $count } Zeichen; höchstens 70, die Grenze der QR-Rechnung und der Bank. | Il nome ha { $count } caratteri; al massimo 70, il limite della QR-fattura e della banca. | The name has { $count } characters; 70 at most, the limit of the QR-bill and the bank. |
| `contact-error-person-name-too-long` | Le prénom et le nom comptent ensemble { $count } caractères, espace comprise ; 70 au plus, la limite de la QR-facture et de la banque. | Vor- und Nachname haben zusammen { $count } Zeichen, Leerzeichen inbegriffen; höchstens 70, die Grenze der QR-Rechnung und der Bank. | Nome e cognome hanno insieme { $count } caratteri, spazio compreso; al massimo 70, il limite della QR-fattura e della banca. | First and last name have { $count } characters together, including the space; 70 at most, the limit of the QR-bill and the bank. |

Les mots des menus et du lot suivent les catalogues actuels (`nav-contacts`, `payment-batches-created`, `invoice-pdf-error-too-long-company-name`).

## Critères d'acceptation

**Lot A**
1. **AC-1** — Une facture au fournisseur trop long et une facture valide : `200`, `batch: null`, `failed[]` nomme le fournisseur ; ni lot, ni ligne, ni audit. Le nom raccourci, la même demande crée le lot avec les **deux** factures.
2. **AC-2** — Plusieurs fournisseurs trop longs sont tous nommés, dans l'ordre de la demande.
3. **AC-3** — Une facture déjà refusée pour un autre motif garde ce motif et n'empêche pas le lot des autres, même si son fournisseur a un nom trop long.
4. **AC-4** — 70 caractères passent, 71 sont refusés, lettres accentuées comprises. Un nom de plus de 70 en fiche qui tient en 70 après remplacement (caractère invisible) passe à la création **et** au téléchargement.
5. **AC-5** — Un lot déjà créé dont le fournisseur est trop long : `409` qui le nomme, jamais `500` ; ni fichier gardé, ni date, ni audit. Après correction, le téléchargement réussit.
6. **AC-6** — Société trop longue : `409 PAYMENT_BATCH_COMPANY_NAME_TOO_LONG` à la création et au premier téléchargement.
7. **AC-7** — Un fichier déjà gardé se rend à l'identique, même si le nom s'est allongé depuis.
8. **AC-8** — L'écran dit qu'aucun lot n'est créé, nomme le fournisseur, garde la sélection. Les autres refus s'affichent comme avant.

**Lot B**

9. **AC-9** — `POST` et `PUT` acceptent un nom de 70 caractères et refusent 71 en `400`, avec le nombre ; pour une personne, sur « prénom nom » entier.
10. **AC-10** — Un contact au nom de plus de 70 caractères se modifie (e-mail, adresse) tant que son nom ne change pas ; un nom changé et encore trop long est refusé.
11. **AC-11** — Les deux écrans affichent le message sous le champ, bouton inactif, sans couper un nom collé ; le message disparaît dès que le nom tient. Un ancien nom inchangé ne bloque pas le formulaire.
12. **AC-12** — Une sauvegarde qui porte un nom long se restaure.

**Commun**

13. **AC-13** — Textes dans les quatre langues ; manuel et guide de l'API à jour.

## Tâches (tests rouges d'abord)

- [ ] **T0** — Vérifier que la 119-1 est dans la base ; rejouer le constat.

**Lot A**
- [ ] **T1** — Tests rouges.
  - `kesh-payment` : 70, 71, caractère invisible retiré.
  - `kesh-db/tests/payment_batches_repository.rs` : `a_long_creditor_name_creates_no_batch_and_names_all`, `another_refusal_comes_before_the_name`, `the_batch_is_created_once_the_name_is_shortened`, `a_kept_file_ignores_a_longer_name`.
  - `kesh-api/tests/payment_batches_telechargement_e2e.rs` : AC-5 et AC-6. Le nom long est posé par SQL, puisque le lot B ferme la route.
- [ ] **T2** — PN, PB, deux variantes `DbError` et leur réponse dans `errors.rs`. `vat_recoding.rs:1363` énumère les variantes : les y ajouter.
- [ ] **T3** — Vitest rouges (`payment-batches-page.test.ts`, `payment-batch-helpers.test.ts`), puis `failedItemLabel` et PL.

**Lot B**
- [ ] **T4** — Tests rouges dans `contact_field_lengths_e2e.rs`. Deux tests existants changent de sens et se réécrivent : `a_70_plus_70_person_is_accepted_and_saves_again_unchanged` (la fiche longue se pose par SQL) et `pdf_fields_are_refused_past_their_bound_and_accepted_at_it` (255 devient 70). Puis RT.
- [ ] **T5** — Vitest rouges pour PG et SCP, puis la fonction commune et les deux écrans.

**Commun**
- [ ] **T6** — Clés i18n, manuel, `docs/api-external.md`. Pas de PDF commité.
- [ ] **T7** — Playwright : `payment-batches.spec.ts` (refus nommé, correction, lot créé ; le nom long se pose en base ou par réponse simulée, l'API le refusant) et `contacts.spec.ts` (nom collé trop long). Captures des états neufs.
- [ ] **T8** — Mutations : juger le nom sans remplacement ; mettre le contrôle du nom en premier ; créer le lot malgré le refus ; retirer la tolérance de l'ancien nom ; compter en UTF-16. Grep du symptôme : `\b255\b` près de « nom », « name », dans le code, les catalogues, le manuel et le guide.

Gate complet avant le push de clôture : un repository de `kesh-db` change.

## Découpage et release

La story touche sept modules : `kesh-payment`, `kesh-db`, `kesh-api`, `kesh-i18n` et les domaines `payment-batches`, `contacts`, `supplier-invoices`. Le CLAUDE.md demande de découper au-delà de cinq. Les deux lots sont autonomes : A en touche cinq, B quatre. **Proposition : deux stories de développement et de revue, A puis B, tirées de cette fiche.**

**Les deux partent dans la même release, v0.30.0.** Elle porte déjà des migrations, donc son numéro monte en `b`, et elle contient la 119-1 dont A dépend. B refuse des noms que l'API acceptait : ⚠️ et `b`. A rend `batch: null` là où un lot était créé, inutilisable il est vrai : ⚠️ aussi, comme #1844 en v0.26.0.

**Seule partie qui pourrait partir en v0.29.1**, release `c` : le contrôle **à l'écran** (B3, sans B1) et le `409` nommé du téléchargement (A4). Non recommandé : cela coupe l'issue en deux releases, oblige à écrire A1 sans la 119-1, et la v0.29.1 est une release de sécurité prévue le 2026-12-29.

## Règles du manuel (texte prêt)

**`carnet-d-adresses.tex`**, liste des règles de la fiche :

> Le nom d'un contact compte 70 caractères au plus, espaces comprises. C'est la limite de la QR-facture et des fichiers de paiement. Pour une personne, le prénom et le nom comptent ensemble, avec l'espace qui les sépare. Un contact enregistré avec un nom plus long se modifie encore, tant que vous ne changez pas son nom. Mais Kesh ne peut produire pour lui ni QR-facture ni fichier de paiement.

Refus R012, remplacé :

> un prénom, un nom ou une raison sociale de plus de 70 caractères, ou un prénom et un nom qui dépassent ensemble 70 & la QR-facture et la banque n'en admettent pas davantage, et Kesh ne coupe jamais un nom & abrégez le nom~; le message donne le nombre de caractères

**`factures-fournisseurs-et-paiements.tex`**, § *Paiements par fichier pain.001*, après « Les signes du fichier » (119-1) :

> \paragraph{Un nom trop long.} La banque n'admet pas un nom de plus de 70 caractères. Si celui d'un fournisseur est plus long, Kesh ne crée \textbf{aucun lot}, pas même pour les autres factures~: il nomme le fournisseur. Raccourcissez son nom dans le carnet d'adresses, puis créez le lot. Si le fournisseur est archivé, son nom ne se change plus~: payez la facture sans lot, depuis sa fiche. Pour un lot déjà créé, c'est le téléchargement qui nomme le fournisseur~: corrigez le nom, puis téléchargez de nouveau. Si c'est le nom de votre société qui est trop long, un administrateur le raccourcit dans \emph{Paramètres} → \emph{Organisation}.

La phrase sur le contact archivé se corrige si *Réactiver* est entré entre-temps : « réactivez-le d'abord ».

**`docs/api-external.md`** : les trois codes et leurs `details` ; `batch: null` avec des factures valides absentes de `failed[]` ; la limite de 70 au `POST` et au `PUT /contacts`, avec la tolérance de B2.

## Notes de version

- ⚠️ **Contrat de l'API : le nom d'un contact compte 70 caractères au plus** (255 avant), la limite de la QR-facture et des fichiers de paiement. Pour une personne, la limite porte sur le prénom et le nom ensemble. Un contact déjà enregistré avec un nom plus long se modifie tant que son nom ne change pas (refs #2297).
- ⚠️ **Lot de paiement : un nom de fournisseur trop long se dit à la création du lot.** Kesh nomme le fournisseur et ne crée aucun lot tant que le nom n'est pas raccourci : `POST /payment-batches` rend `batch: null` et `SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG`. Le téléchargement d'un lot déjà créé nomme aussi le fournisseur, au lieu d'une erreur interne (refs #2297).

## Angles morts assumés

- **Grec et cyrillique : hors de cette fiche.** L'issue pose la question, mais aucune décision n'est prise. Kesh écrit ces lettres telles quelles et le manuel le dit (119-1). Une issue à part est à ouvrir avant de fermer #2297 (Q3).
- Un fournisseur archivé au nom trop long ne se corrige pas : `contacts::update` refuse un archivé. Le manuel donne l'issue.
- Une raison sociale officielle de plus de 70 caractères s'abrège : Kesh n'a pas de second champ pour le nom complet.
- Le message du serveur (B1) est en français dans toutes les langues, comme tous ceux de `validate_common` (#710). Les écrans, eux, disent le leur dans la langue de l'utilisateur.
- Dans certaines écritures non latines, la composition des accents peut allonger un nom : le contrôle de A1, fait sur le texte du fichier, le refuse proprement.
- Quitter l'écran des lots pour corriger la fiche perd la sélection.
- Le nombre de contacts trop longs dans les livres réels n'a pas été mesuré.

## Conflits prévus

| Branche | Recoupement | Geste |
|---|---|---|
| 119-1 (`epic/119-bugs-simples`) | PN (`texte_du_fichier`), `helpers.rs` (NFC), les deux chapitres du manuel, guide | **préalable du lot A** ; partir d'une base qui la contient |
| 118-3 | PG et SCP (réponse perdue), tests de SCP, manuel, `i18n-keys.test.ts` | le lot B passe après ; la fonction commune de B3 limite le recoupement |
| `story/fix-reactiver-un-contact` | RT, PG, `carnet-d-adresses.tex` (R016), guide ; une réactivation ne contrôle pas le nom, ce qui reste juste | textuel ; corriger la phrase sur l'archivé |
| TVA (Epics 86, 87) | `errors.rs` des deux crates, guide, chapitre des factures fournisseur, test de la page des contacts | textuel, garder les deux côtés |
| Epics 80 et 116 | `repositories/contacts.rs` (ajout de `list_by_ids`) ; aucun de leurs écrans ne crée de contact | aucun conflit de règle |
| Tous | catalogues, `sprint-status.yaml`, compteurs i18n | garder les deux côtés, recompter |

## Questions au Project Lead

- **Q1 — Release.** Tout en v0.30.0, #2297 passant du milestone v0.31.0 à v0.30.0 ? *Recommandation : oui.*
- **Q2 — 70 pour tous les contacts**, clients compris, et pour le prénom et le nom ensemble ? *Recommandation : oui. Au-delà, ni QR-facture ni virement ne sont possibles, et une seule règle se retient mieux.*
- **Q3 — Grec et cyrillique.** Ouvrir une issue à part, décidée plus tard ? *Recommandation : oui, P2, « Plus tard ».*

## Dev Agent Record

*(à remplir au développement)*

## Change Log

- 2026-12-27 : fiche rédigée (Opus 5.6), sans interaction. Constats nés de la lecture : le nom de la société donne la même erreur 500 (A3) ; un prénom et un nom de 70 caractères chacun passent aujourd'hui (B1) ; sept modules, donc découpage proposé en deux lots.
