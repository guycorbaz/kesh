# Correctif #2297, lot B : le nom d'un contact limité à 70 caractères dès la saisie

Status: backlog

*Fiche rédigée le 2026-12-27, code lu à `007283108` (`main`) et à `ab139dd5a` (`epic/119-bugs-simples`). Rien n'a été compilé ni exécuté. Issue #2297 (P2).* **Release visée : v0.31.0** (numéro provisoire), ou plus tôt si la story est développée, relue et verte à une coupure antérieure. Sans migration ; ⚠️ contrat de l'API, donc une release `b`. **Base conseillée : `epic/119-bugs-simples`, une fois la 119-3 entrée, avec la 118-3 reprise d'abord** (§ *Base et conflits*). Fiche sœur : `fix-2297a-nom-trop-long-lot-de-paiement.md`, indépendante.

Abréviations : **RT** = `crates/kesh-api/src/routes/contacts.rs` ; **PG** = `frontend/src/routes/(app)/contacts/+page.svelte` ; **SCP** = `frontend/src/lib/features/supplier-invoices/SupplierCreatePanel.svelte`. Numéros de ligne : ceux de `main`.

## Story

En tant que comptable, je veux que Kesh refuse un nom trop long quand je saisis un contact, afin de ne pas être arrêté plus tard par la QR-facture ou par la banque.

**Décision de Guy du 2026-12-27** : la taille du nom se limite à la saisie. La borne de 70 caractères pour **tous** les contacts est proposée ici (Q1).

## Constat (lu au code)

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

## Ce qu'il faut faire

**B1. Serveur.** `validate_common` refuse en `400 VALIDATION_ERROR` un nom composé de plus de `kesh_qrbill::validation::NAME_MAX` (70) caractères : « Le nom dépasse 70 caractères (83) : la QR-facture et la banque n'en admettent pas davantage. » Pour une personne : « Le prénom et le nom ensemble dépassent 70 caractères, espace comprise (83)… ». Les limites de 70 par champ restent, avant.

**B2. Un ancien nom se garde.** `validate_common` reçoit le nom enregistré, comme `stored_country` (RT:836). Au `PUT`, un nom long est admis s'il est **égal** au nom enregistré ; celui-ci est comparé après la même mise en forme (accents composés, 119-1). Tout nom changé doit tenir en 70.

**B3. Écrans** (PG et SCP). Une fonction commune dans `features/contacts` compose le nom, le met en NFC, compte les caractères et connaît le nom enregistré. Trop long : message sous le champ, avec le nombre saisi, et bouton inactif. **Pas de `maxlength`** : il couperait sans rien dire un nom collé, ce que la story 48-15 a retiré (#1334). Pas de compteur permanent : le message donne le nombre.

La colonne reste `VARCHAR(255)` : aucune migration.

### Textes (quatre langues)

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `contact-error-name-too-long` (corrigée) | Le nom compte { $count } caractères ; 70 au plus, la limite de la QR-facture et de la banque. | Der Name hat { $count } Zeichen; höchstens 70, die Grenze der QR-Rechnung und der Bank. | Il nome ha { $count } caratteri; al massimo 70, il limite della QR-fattura e della banca. | The name has { $count } characters; 70 at most, the limit of the QR-bill and the bank. |
| `contact-error-person-name-too-long` | Le prénom et le nom comptent ensemble { $count } caractères, espace comprise ; 70 au plus, la limite de la QR-facture et de la banque. | Vor- und Nachname haben zusammen { $count } Zeichen, Leerzeichen inbegriffen; höchstens 70, die Grenze der QR-Rechnung und der Bank. | Nome e cognome hanno insieme { $count } caratteri, spazio compreso; al massimo 70, il limite della QR-fattura e della banca. | First and last name have { $count } characters together, including the space; 70 at most, the limit of the QR-bill and the bank. |

## Critères d'acceptation

1. **AC-1** — `POST` et `PUT` acceptent un nom de 70 caractères et refusent 71 en `400`, avec le nombre ; pour une personne, sur « prénom nom » entier. Les lettres accentuées comptent pour une.
2. **AC-2** — Un contact au nom de plus de 70 caractères se modifie (e-mail, adresse) tant que son nom ne change pas ; un nom changé et encore trop long est refusé.
3. **AC-3** — Les deux écrans affichent le message sous le champ, bouton inactif, sans couper un nom collé ; le message disparaît dès que le nom tient. Un ancien nom inchangé ne bloque pas le formulaire.
4. **AC-4** — Une sauvegarde qui porte un nom long se restaure.
5. **AC-5** — Textes dans les quatre langues ; manuel et guide de l'API à jour.

## Tâches (tests rouges d'abord)

- [ ] **T0** — Vérifier la base (119-1, 119-3, 118-3) ; rejouer le constat.
- [ ] **T1** — Tests rouges dans `contact_field_lengths_e2e.rs`. Deux tests existants changent de sens et se réécrivent : `a_70_plus_70_person_is_accepted_and_saves_again_unchanged` (la fiche longue se pose par SQL) et `pdf_fields_are_refused_past_their_bound_and_accepted_at_it` (255 devient 70). Puis RT.
- [ ] **T2** — Un test de restauration avec un nom de 71 caractères (AC-4), s'il n'existe pas.
- [ ] **T3** — Vitest rouges pour PG et SCP, puis la fonction commune et les deux écrans.
- [ ] **T4** — Clés i18n, manuel, `docs/api-external.md`. Pas de PDF commité.
- [ ] **T5** — Playwright, `contacts.spec.ts` : nom collé trop long, raccourci, enregistré. Captures : entreprise, personne, panneau *Nouveau fournisseur*.
- [ ] **T6** — Mutations : retirer la tolérance de l'ancien nom ; juger le prénom et le nom séparément ; compter en UTF-16 ; retirer le contrôle de SCP. Grep du symptôme : `\b255\b` près de « nom », « name », dans le code, les catalogues, le manuel et le guide.

Quatre modules : `kesh-api`, `kesh-i18n`, `contacts`, `supplier-invoices`.

## Règles du manuel (texte prêt)

`carnet-d-adresses.tex`, liste des règles de la fiche :

> Le nom d'un contact compte 70 caractères au plus, espaces comprises. C'est la limite de la QR-facture et des fichiers de paiement. Pour une personne, le prénom et le nom comptent ensemble, avec l'espace qui les sépare. Un contact enregistré avec un nom plus long se modifie encore, tant que vous ne changez pas son nom. Mais Kesh ne peut produire pour lui ni QR-facture ni fichier de paiement.

Refus R012, remplacé :

> un prénom, un nom ou une raison sociale de plus de 70 caractères, ou un prénom et un nom qui dépassent ensemble 70 & la QR-facture et la banque n'en admettent pas davantage, et Kesh ne coupe jamais un nom & abrégez le nom~; le message donne le nombre de caractères

`docs/api-external.md` : la limite de 70 au `POST` et au `PUT /contacts`, avec la tolérance de B2.

## Notes de version

- ⚠️ **Contrat de l'API : le nom d'un contact compte 70 caractères au plus** (255 avant), la limite de la QR-facture et des fichiers de paiement. Pour une personne, la limite porte sur le prénom et le nom ensemble. Un contact déjà enregistré avec un nom plus long se modifie tant que son nom ne change pas (refs #2297).

## Angles morts assumés

- Une raison sociale officielle de plus de 70 caractères s'abrège : Kesh n'a pas de second champ pour le nom complet.
- Le message du serveur (B1) est en français dans toutes les langues, comme tous ceux de `validate_common` (#710). Les écrans, eux, disent le leur dans la langue de l'utilisateur.
- La réactivation d'un contact archivé (fiche `fix-reactiver-un-contact`) ne juge pas son nom : c'est un ancien nom, il suit B2.
- Le nombre de contacts trop longs dans les livres réels n'a pas été mesuré.

## Base et conflits

**`epic/119-bugs-simples` plutôt que `main`** : elle change déjà quatre fichiers de ce lot, `helpers.rs` (accents composés, dont B2 a besoin), `contact_field_lengths_e2e.rs`, `carnet-d-adresses.tex` et le guide. La 119-3, pas encore entrée, touche en plus PG.

**La 118-3 est le vrai recoupement** : elle récrit l'envoi de PG et de SCP. Elle n'est ni dans `main` ni dans l'epic 118. Fusion essayée à blanc (`git merge-tree`) avec l'epic 119, à `bcaceb1c5` : deux conflits seulement, `sprint-status.yaml` et le compteur d'`i18n-keys.test.ts`. La reprendre avant de commencer évite de résoudre deux fois les écrans. Si elle n'est pas prête, partir de l'epic 119 seul et n'ajouter à PG et SCP que l'appel de la fonction commune et le message.

| Autre branche | Recoupement | Geste |
|---|---|---|
| `story/fix-reactiver-un-contact` | RT, PG, `carnet-d-adresses.tex`, guide | textuel |
| TVA (Epics 86, 87) | guide, test de la page des contacts | garder les deux côtés |
| Epics 80 et 116 | aucun écran n'y crée de contact | aucun |
| Lot A | catalogues, guide | textuel |

**Issue.** #2297 décrit le lot de paiement : c'est le lot A qui la règle. Si B ne part pas dans la même release, il lui faut sa propre demande (CR), puisqu'une issue n'appartient qu'à une release.

## Question au Project Lead

- **Q1 — 70 pour tous les contacts**, clients compris, et pour le prénom et le nom ensemble ? *Recommandation : oui. Au-delà, ni QR-facture ni virement ne sont possibles, et une seule règle se retient mieux.*

## Dev Agent Record

*(à remplir au développement)*

## Change Log

- 2026-12-27 : fiche issue du découpage de `fix-2297-nom-de-fournisseur-trop-long.md` (sept modules, plus de cinq). Trouvé en lisant : un prénom et un nom de 70 caractères chacun passent aujourd'hui, soit 141 une fois composés.
