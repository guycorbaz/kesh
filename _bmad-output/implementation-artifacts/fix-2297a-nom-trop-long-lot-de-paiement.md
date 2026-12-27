# Correctif #2297, lot A : un nom de fournisseur trop long se dit à la création du lot de paiement

Status: review

*Fiche rédigée le 2026-12-27, code lu à `007283108` (`main`) et à `ab139dd5a` (`epic/119-bugs-simples`). Rien n'a été compilé ni exécuté. Issue #2297 (P2).* **Release visée : la version qui suit la 0.31.0.** Son numéro se pose à l'intégration ; d'ici là, « prochaine version » est voulu dans les textes. Sans migration ; ⚠️ contrat de l'API, donc une release `b`. **Base : `epic/119-bugs-simples`, `main` repris d'abord** (comme le lot B), qui porte la 119-1 (`texte_du_fichier`). Elle ne part donc jamais avant cet epic. **Dépend aussi de *Réactiver un contact*** (`fix-reactiver-un-contact`), qui sort au plus tard dans la même version. Fiche sœur : `fix-2297b-nom-de-contact-limite-a-la-saisie.md`, indépendante.

Abréviations : **PB** = `crates/kesh-db/src/repositories/payment_batches.rs` ; **PN** = `crates/kesh-payment/src/pain001/mod.rs` ; **PL** = `frontend/src/routes/(app)/payment-batches/+page.svelte`. Numéros de ligne : ceux de `main`.

## Story

En tant que comptable, je veux savoir, dès la création du lot, quel fournisseur a un nom trop long pour la banque, afin de ne pas découvrir le problème au téléchargement du fichier.

## Décisions de Guy du 2026-12-27

1. Une facture n'est **pas** écartée du lot à cause du nom de son fournisseur.
2. La création du lot dit, en nommant le fournisseur, que son nom dépasse 70 caractères et qu'il faut le raccourcir. Le lot se crée une fois le nom corrigé. Rien n'est écarté en silence ; jamais d'erreur 500 au téléchargement.
3. La taille du nom se limite dès la saisie d'un contact.

Cette fiche porte les décisions 1 et 2. La décision 1 remplace la phrase de l'issue « les autres factures partent ».

## Constat (lu au code)

`create_batch` ne lit pas le nom du fournisseur (`validate_invoice_for_batch`, PB:576). Le premier téléchargement lit le nom **du moment** (PB:1590) et celui de la société (PB:1580). `generate_pain001` refuse plus de 70 caractères (PN:194-198), et PB:1635 en fait un `DbError::Invariant`, donc une erreur 500. La communication compte 64 caractères au plus en base, pour 140 admis.

**La société (compte débité).** Son nom est limité à 70 à l'assistant et dans *Paramètres → Organisation* (`companies.rs:515`). Un nom plus long peut encore venir d'une ancienne version ou d'une sauvegarde : il donne la même erreur 500, pour tous les lots.

Limiter la saisie (lot B) ne suffit pas : des noms longs sont déjà en base, et une sauvegarde peut en rapporter.

## Ce qu'il faut faire

**A1. Une seule règle, celle du fichier.** PN expose une fonction publique, par exemple `check_party_name(nom) -> Result<(), PaymentError>`, qui passe le nom par `texte_du_fichier` (119-1) puis `check_len` ; son erreur porte la longueur et le maximum. `generate_pain001`, la création et le premier téléchargement jugent par elle.

L'unité est le **caractère Unicode**, compté après le remplacement des signes typographiques. En alphabet latin, ce remplacement n'allonge jamais : un nom de 70 caractères en fiche tient toujours dans le fichier.

**A2. À la création.** Le contrôle du nom vient en **dernier** dans `validate_invoice_for_batch` : une facture déjà refusée pour une autre raison (payée, sans IBAN…) garde ce motif et ne bloque pas le lot par son nom.

Chaque facture en cause entre dans `failed[]` avec le code `SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG` et `details { contactId, contactName, length, maxLength }`. S'il y en a au moins une, **aucun lot n'est créé** : `200`, `batch: null`, rien d'écrit ni d'audité. Toutes les factures sont examinées, pour nommer tous les fournisseurs d'un coup.

Compatibilité avec le *Pattern batch* du CLAUDE.md : le motif reste propre à la facture, dans `failed[]`, en `200` ; ce n'est pas une `AppError` globale. Ce qui est neuf : les autres factures valides ne sont ni dans un lot ni dans `failed[]`. Le guide de l'API et le doc-comment de la réponse (« `null` si aucune facture n'a été acceptée ») doivent le dire.

**A3. Au premier téléchargement.** Même contrôle avant d'écrire le fichier :
- fournisseur : `409 PAYMENT_BATCH_CREDITOR_NAME_TOO_LONG`, `details { paymentBatchId, maxLength, creditors: [{ contactId, contactName, length }] }`, chaque fournisseur une fois. Dans le message, `$names` porte les noms de la fiche, dans l'ordre du lot, séparés par « ; » (une raison sociale peut contenir une virgule) ;
- société, jugée d'abord : `409 PAYMENT_BATCH_COMPANY_NAME_TOO_LONG`, `details { paymentBatchId, length, maxLength }`. Le nom de la société ne se contrôle pas à la création du lot : aucune décision ne le demande, et ce refus suffit à éviter l'erreur 500.

Ces refus viennent après ceux qui existent (lot annulé, ligne libérée, compte sans IBAN). Rien n'est écrit, gardé ni audité. Un fichier déjà gardé se rend tel quel.

**Lots déjà créés** : le téléchargement nomme le fournisseur ; on raccourcit le nom et on télécharge de nouveau, car le fichier lit le nom du moment. Le lot n'a pas à être refait.

**A4. L'écran** (PL). Quand le code de A2 est présent, le titre « Factures non incluses » cède la place au message « Aucun lot n'a été créé… », et la sélection **reste cochée** (PL:302 la vide aujourd'hui). La liste montre chaque motif. La fiche du lot affiche déjà le message d'un `409`.

### Textes (quatre langues)

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `payment-batches-failed-creditor-name-too-long` | Le nom du fournisseur « { $name } » est trop long pour la banque ({ $count } caractères, 70 au plus) : raccourcissez-le dans le carnet d'adresses. | Der Name des Lieferanten „{ $name }“ ist zu lang für die Bank ({ $count } Zeichen, höchstens 70): Kürzen Sie ihn unter Kontakte. | Il nome del fornitore « { $name } » è troppo lungo per la banca ({ $count } caratteri, al massimo 70): accorciatelo in Contatti. | The supplier name “{ $name }” is too long for the bank ({ $count } characters, 70 at most): shorten it in Contacts. |
| `payment-batches-none-created-name-too-long` | Aucun lot n'a été créé. Raccourcissez d'abord chaque nom signalé ci-dessous, puis créez le lot. | Es wurde kein Stapel erstellt. Kürzen Sie zuerst jeden unten genannten Namen und erstellen Sie dann den Stapel. | Nessun lotto è stato creato. Accorciate prima ogni nome indicato qui sotto, poi create il lotto. | No batch was created. First shorten each name shown below, then create the batch. |
| `payment-batches-errors-creditor-name-too-long` | Le fichier ne peut pas être produit : un nom de fournisseur compte 70 caractères au plus, la limite de la banque. Raccourcissez dans le carnet d'adresses chaque nom cité ici ({ $names }), puis téléchargez de nouveau. | Die Datei kann nicht erstellt werden: Ein Lieferantenname darf höchstens 70 Zeichen haben, die Grenze der Bank. Kürzen Sie unter Kontakte jeden hier genannten Namen ({ $names }) und laden Sie die Datei erneut herunter. | Il file non può essere creato: un nome di fornitore ha al massimo 70 caratteri, il limite della banca. Accorciate in Contatti ogni nome indicato qui ({ $names }), poi scaricate di nuovo. | The file cannot be produced: a supplier name has at most 70 characters, the bank's limit. In Contacts, shorten each name listed here ({ $names }), then download again. |
| `payment-batches-errors-company-name-too-long` | Le nom de votre société dépasse 70 caractères, la limite de la banque. Un administrateur doit le raccourcir dans Paramètres → Organisation, puis téléchargez de nouveau. | Der Name Ihres Unternehmens überschreitet 70 Zeichen, die Grenze der Bank. Ein Administrator muss ihn unter Einstellungen → Organisation kürzen; laden Sie die Datei danach erneut herunter. | Il nome della vostra azienda supera 70 caratteri, il limite della banca. Un amministratore deve accorciarlo in Impostazioni → Organizzazione, poi scaricate di nuovo. | Your company name exceeds 70 characters, the bank's limit. An administrator must shorten it in Settings → Organisation, then download again. |

Les mots des menus et du lot suivent les catalogues actuels (`nav-contacts`, `payment-batches-created`, `invoice-pdf-error-too-long-company-name`).

## Critères d'acceptation

1. **AC-1** — Une facture au fournisseur trop long et une facture valide : `200`, `batch: null`, `failed[]` nomme le fournisseur ; ni lot, ni ligne, ni audit. Le nom raccourci, la même demande crée le lot avec les **deux** factures.
2. **AC-2** — Plusieurs fournisseurs trop longs sont tous nommés, dans l'ordre de la demande.
3. **AC-3** — Une facture déjà refusée pour un autre motif garde ce motif et n'empêche pas le lot des autres, même si son fournisseur a un nom trop long.
4. **AC-4** — 70 caractères passent, 71 sont refusés, lettres accentuées comprises. Un nom de plus de 70 en fiche qui tient en 70 après remplacement (caractère invisible) passe à la création **et** au téléchargement ; pour la société, au téléchargement.
5. **AC-5** — Un lot déjà créé dont le fournisseur est trop long : `409` qui le nomme, **une seule fois** même s'il a deux factures dans le lot, jamais `500` ; ni fichier gardé, ni date, ni audit. Après correction, le téléchargement réussit.
6. **AC-6** — Société trop longue : `409 PAYMENT_BATCH_COMPANY_NAME_TOO_LONG` au premier téléchargement, jamais `500`. Après correction, le téléchargement réussit.
7. **AC-7** — Un fichier déjà gardé se rend à l'identique, même si le nom s'est allongé depuis.
8. **AC-8** — L'écran dit qu'aucun lot n'est créé, nomme le fournisseur, garde la sélection. Les autres refus s'affichent comme avant.
9. **AC-9** — Textes dans les quatre langues ; manuel et guide de l'API à jour.

## Tâches (tests rouges d'abord)

- [x] **T0** — Vérifier que la 119-1 et *Réactiver un contact* sont dans la base (sinon, l'écrire au Change Log : la release les réunira), et que l'étiquette `sec:archiver-contact`, que seul `main` porte, existe ; rejouer le constat.
- [x] **T1** — Tests rouges.
  - `kesh-payment` : 70, 71, caractère invisible retiré.
  - `kesh-db/tests/payment_batches_repository.rs` : `a_long_creditor_name_creates_no_batch_and_names_all`, `another_refusal_comes_before_the_name`, `the_batch_is_created_once_the_name_is_shortened`, `a_kept_file_ignores_a_longer_name`, `a_name_that_fits_once_cleaned_creates_and_downloads` (70 lettres accentuées et U+200B ; fournisseur aux deux étapes, société au téléchargement). Les deuxième, quatrième et cinquième sont des **filets**, verts dès le départ : seule leur mutation (T6) les prouve.
  - `kesh-api/tests/payment_batches_telechargement_e2e.rs` : AC-5 (dont deux factures du même fournisseur) et AC-6. Le nom long se pose par SQL : le lot B fermera la route.
- [x] **T2** — PN, PB, deux variantes `DbError` et leur réponse dans `errors.rs`. `vat_recoding.rs:1363` énumère les variantes : les y ajouter.
- [x] **T3** — Vitest rouges (`payment-batches-page.test.ts`, `payment-batch-helpers.test.ts`), puis `failedItemLabel` et PL.
- [x] **T4** — Clés i18n, manuel, `docs/api-external.md`, doc-comment de `CreatePaymentBatchResponse` (`routes/payment_batches.rs`). Pas de PDF commité.
- [x] **T5** — Playwright, `payment-batches.spec.ts` : refus nommé, sélection gardée, nom corrigé, lot créé. Captures : refus à la création, refus au téléchargement.
- [x] **T6** — Mutations : juger le nom sans remplacement, à **chacun** des sites d'appel (création, téléchargement) et non dans la fonction ; mettre le contrôle du nom en premier ; créer le lot malgré le refus ; retirer le contrôle du téléchargement ; contrôler le nom avant de lire le fichier gardé ; ne pas dédoublonner les fournisseurs ; juger la société sans remplacement. Grep du symptôme : `génération pain.001`, `Factures non incluses`, « aucune facture n'a été acceptée ».

Gate complet avant le push de clôture : un repository de `kesh-db` change. Cinq modules : `kesh-payment`, `kesh-db`, `kesh-api`, `kesh-i18n`, `payment-batches`.

## Règles du manuel (texte prêt)

`factures-fournisseurs-et-paiements.tex`, § *Paiements par fichier pain.001*, après « Les signes du fichier » (119-1) :

> \paragraph{Un nom trop long.}\label{sec:lot-nom-trop-long} La banque n'admet pas un nom de plus de 70 caractères. Si celui d'un fournisseur est plus long, Kesh le nomme et ne crée \textbf{aucun lot}, pas même pour les autres factures. Raccourcissez son nom dans le carnet d'adresses, puis créez le lot. Pour garder votre sélection de factures, ouvrez le carnet d'adresses dans un autre onglet du navigateur. Une facture déjà refusée pour un autre motif garde ce motif et n'empêche pas le lot. Pour un lot déjà créé, c'est le téléchargement qui nomme le fournisseur~: corrigez le nom, puis téléchargez de nouveau. Si le fournisseur est archivé, réactivez-le d'abord (\S\ref{sec:archiver-contact}). Si c'est le nom de votre société qui est trop long, le téléchargement le dit~: un administrateur le raccourcit dans \emph{Paramètres} → \emph{Organisation}.

Phrase existante à nuancer, dans le même chapitre, sur la facture au total sous le centime (« Les autres factures entrent dans le lot ») : ajouter « , sauf si un nom de fournisseur est trop long (\S\ref{sec:lot-nom-trop-long}) ».

`docs/api-external.md` : les trois codes et leurs `details` ; `batch: null` avec des factures valides absentes de `failed[]` ; même nuance à la phrase de la v0.26.0 (#1844), « les autres factures entrent dans le lot ».

## Notes de version

- ⚠️ **Lot de paiement : un nom de fournisseur trop long se dit à la création du lot.** Kesh nomme le fournisseur et ne crée aucun lot tant que le nom n'est pas raccourci : `POST /payment-batches` rend `batch: null` et `SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG`. Le téléchargement d'un lot déjà créé nomme aussi le fournisseur, au lieu d'une erreur interne (refs #2297).

## Angles morts assumés

- **Grec et cyrillique : hors de cette fiche.** Kesh écrit ces lettres telles quelles et le manuel le dit (119-1). Issue à part, à ouvrir avant de fermer #2297.
- Fournisseur archivé dont la réactivation est refusée, parce qu'un contact actif porte son numéro de client : il faut d'abord changer ce numéro. À défaut, décocher sa facture et la payer depuis sa fiche ; pour un lot déjà créé, l'annuler d'abord, car une facture d'un lot « Créé » ne se paie pas à part (PB:80-97). Trop rare pour le manuel.
- Une communication faite de rares caractères que la composition des accents allonge (trois pour un, comme U+FB2C) peut encore dépasser 140 et donner une erreur 500. Non codé.
- Un nom de société trop long ne se dit qu'au téléchargement, pas à la création.
- Quitter l'écran des lots pour corriger la fiche perd la sélection ; le manuel dit d'ouvrir le carnet dans un autre onglet.
- Dans certaines écritures non latines, la composition des accents peut allonger un nom : le contrôle, fait sur le texte du fichier, le refuse proprement.
- Le nombre de noms trop longs dans les livres réels n'a pas été mesuré.

## Conflits prévus

| Branche | Recoupement | Geste |
|---|---|---|
| 119-1 | PN, guide, chapitre des paiements | aucun : elle est dans la base |
| 118-3 | même chapitre du manuel, catalogues | textuel |
| `story/fix-reactiver-un-contact` | guide ; le manuel renvoie à sa section | préalable ; textuel |
| TVA (Epics 86, 87) | `errors.rs` des deux crates, guide, chapitre | garder les deux côtés |
| Lot B | catalogues, guide | textuel |

## Questions au Project Lead

Aucune : les décisions 1 et 2 suffisent.

## Dev Agent Record

Développée le 2026-12-27 (Opus 5.6). Base : la branche de la release du 29.12 (epics 118 et 119, *Réactiver un contact*), reprise par fusion à `a5c2d2635` ; 119-1 et *Réactiver* y sont, l'étiquette `sec:archiver-contact` aussi. La fusion plutôt que le rebase : la branche était déjà poussée.

**Rouge puis vert.** `kesh-db` : 2 rouges sur les 5 tests neufs, les 3 autres étant les filets annoncés ; `kesh-api` : 3 rouges ; Vitest : 4 rouges. Tous verts après le code.

**Mutations (T6)** : 8 jouées sur le serveur, 8 tuées, dont le texte sans remplacement à chacun des trois sites d'appel ; 1 à l'écran (sélection vidée), tuée.

**Écarts à la fiche.** Le test Playwright du refus rejoue la première réponse par `page.route` : une fois le lot B en place, l'API n'enregistre plus un nom trop long. Le refus réel est prouvé par les tests Rust, où le nom est posé par SQL, et par les captures.

**Captures** (données inventées, hors du dépôt) : refus à la création, lot créé une fois le nom raccourci, refus au téléchargement.

**Place de l'erreur de téléchargement** : relevée au développement, corrigée à la revue P1 (M1).

**Contrôles ciblés, communs aux deux lots** : `fmt`, `clippy --workspace --all-targets`, 4200 tests Rust (`kesh-payment`, `kesh-i18n`, `kesh-db`, et de `kesh-api` les tests unitaires, ceux des contacts, des lots, des fournisseurs, du PDF, et les gardes de textes et de routes), `npm run check`, `lint-i18n-ownership`, `build`, verts. Vitest complet : 2 rouges de gardes i18n sur 11465, corrigés, puis rejeu ciblé vert. Playwright des écrans touchés : 46 verts, 2 sautés (`contacts.spec.ts`, déjà sautés avant). **Gate complet et E2E complet non lancés.**

## Change Log

- 2026-12-27 : fiche issue du découpage de `fix-2297-nom-de-fournisseur-trop-long.md` (sept modules, plus de cinq). Trouvé en lisant : le nom de la société donne la même erreur 500 (A3).
- 2026-12-27 : validation P1, 0/0/2/6, remédiée, prémisses relues au code. M1 : réactiver d'abord, dépendance déclarée ; M2 : test d'intégration et mutations par site. L1 écrite en angle mort ; L2, L4 et L5 appliquées ; L6 : garde d'égalité et refus de la société à la création retirés, ce qui rend L3 sans objet (une liste vide rend toujours `200`).
- 2026-12-27 : validation P2 ciblée, 0/0/0/4, les quatre LOW vérifiés au code et portés. **Validation terminée** : 0/0/2/6, puis 0/0/0/4.
- 2026-12-27 : développement, de la base au dernier contrôle ciblé ; écarts au Dev Agent Record. Revue de code à faire.
- 2026-12-27 : revue de code P1 (Opus 5.6), 0/0/1/6, remédiée en un lot. M1 : l'erreur du téléchargement se dit sous son bouton et s'annonce ; L1 : la sélection gardée perd les factures qui ne sont plus réglables ; L2 : une phrase au manuel ; L3 : textes valables pour un ou plusieurs noms ; L4 (refus du lot annoncé) ; L6 : doc-comments. L5 sans changement : ce lot part dans la version qui suit la 0.31.0. Base reprise à `9e6b31cde`.
- 2026-12-27 : revue P2 ciblée (Sonnet 5.6) sur `cdf695372`, commune aux deux lots, 0/0/0/3, corrigée en un commit. Ici, L2 : sur un lot annulé ou en partie libéré entre-temps, le refus du téléchargement ne se dit plus deux fois ; L3 : tests de la place de l'erreur après une annulation, une annulation déclarée et une libération refusées, trois mutations tuées. Tendance : P1 Opus 0/0/1/6, P2 ciblée Sonnet 0/0/0/3. Passe ciblée finale à venir.

- **2026-12-27, clôture de la revue** : P1 Opus 0/0/1/6, P2 ciblée Sonnet 0/0/0/3, P3 ciblée Haiku 0/0/0/1. Le LOW de P3 est un angle mort assumé, contrôlé au code : la fiche d’un lot bloqué masque toute erreur de téléchargement, mais son bouton n’y existe plus (`{:else}` du même bloc) et seul un 409 relit la fiche ; aucun geste n’y mène. Gate complet et E2E complet en file, communs avec #2309.
