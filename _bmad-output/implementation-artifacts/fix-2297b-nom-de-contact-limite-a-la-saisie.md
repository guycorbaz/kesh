# Correctif #2297, lot B : le nom d'un contact limité à 70 caractères dès la saisie

Status: review

*Fiche rédigée le 2026-12-27, code lu à `007283108` (`main`) et à `ab139dd5a` (`epic/119-bugs-simples`). Rien n'a été compilé ni exécuté. Issue #2297 (P2).* **Release visée : la version qui suit la 0.31.0.** Son numéro se pose à l'intégration ; d'ici là, « prochaine version » est voulu dans les textes. Sans migration ; ⚠️ contrat de l'API, donc une release `b`. **Base : `epic/119-bugs-simples`, `main` repris d'abord** (§ *Base et conflits*). Fiche sœur : `fix-2297a-nom-trop-long-lot-de-paiement.md`, indépendante.

Abréviations : **RT** = `crates/kesh-api/src/routes/contacts.rs` ; **PG** = `frontend/src/routes/(app)/contacts/+page.svelte` ; **SCP** = `frontend/src/lib/features/supplier-invoices/SupplierCreatePanel.svelte`. Numéros de ligne : ceux de `main`.

## Story

En tant que comptable, je veux que Kesh refuse un nom trop long quand je saisis un contact, afin de ne pas être arrêté plus tard par la QR-facture ou par la banque.

**Décisions de Guy du 2026-12-27** : la taille du nom se limite à la saisie ; la borne est de **70 caractères pour le nom complet de tous les contacts**, clients compris, prénom et nom comptés ensemble.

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
| Tests E2E et Vitest | certains créent des noms de 200 à 256 caractères | à réécrire (T1, T2, T5) |

**Ce que Kesh fait aujourd'hui d'un client au nom de plus de 70 caractères :**

- QR-facture : refusée en `400`, message clair et traduit, « Le nom du client dépasse 70 caractères » (`validation.rs:431`, `invoice_pdf_service.rs:1048`) ;
- PDF d'une facture et rappel : même refus, car ils portent la QR-facture (`render_document`, `invoice_email.rs:604`, `:1433`) ; un PDF déjà figé se rend tel quel ;
- avoir : le PDF n'a pas de QR et ne contrôle pas ce nom.

La limite vaut donc pour **tous** les contacts, pas seulement les fournisseurs.

## Ce qu'il faut faire

**B1. Serveur.** `validate_common` refuse en `400 VALIDATION_ERROR` un nom composé de plus de `kesh_qrbill::validation::NAME_MAX` (70) caractères : « Le nom dépasse 70 caractères (83) : la QR-facture et la banque n'en admettent pas davantage. » Pour une personne : « Le prénom et le nom ensemble dépassent 70 caractères, espace compris (83)… ». Les limites de 70 par champ restent, avant.

**B2. Un ancien nom se garde.** `validate_common` reçoit le nom enregistré, comme `stored_country` (RT:836). Au `PUT`, un nom long est admis s'il est **égal** au nom enregistré ; celui-ci est comparé après la même mise en forme (accents composés, 119-1). Tout nom changé doit tenir en 70.

**B3. Écrans** (PG et SCP). Une fonction **pure** de `features/contacts` rogne chaque champ, comme le serveur, compose « prénom nom », le met en NFC et compte les points de code. Elle reçoit aussi le nom enregistré, facultatif, mis en forme de même : s'il est égal, il n'y a pas de refus. Elle rend un **verdict sans texte** : rien, entreprise trop longue ou personne trop longue, avec le nombre. Elle n'appelle pas `i18nMsg`, que `lint-i18n-ownership` lui refuserait (préfixe `contact-`, dossier `contacts`). PG et SCP disent chacun le message. SCP inscrit ses deux clés `contact-error-*` dans `KNOWN_VIOLATIONS`, avec le motif #30.

- Message sous le champ, avec le nombre saisi ; bouton inactif. Pour une personne, un seul message sous le prénom et le nom, qui le désignent tous deux.
- Accessibilité : `id` propre, `aria-invalid` et `aria-describedby` sur les champs, comme le numéro TVA (PG:1490).
- `blockedReason` exclut ce message, comme `nameTooLongMsg` (PG:633) : jamais dit deux fois.
- PG connaît le nom enregistré (B2). SCP ne fait que créer : rien à tolérer. Sa fonction `create()` refuse aussi, car Entrée l'appelle sans passer par le bouton (`onPanelKeydown`).
- **Pas de `maxlength`** : il couperait sans rien dire un nom collé, ce que la story 48-15 a retiré (#1334). Pas de compteur permanent.

La colonne reste `VARCHAR(255)` : aucune migration.

### Textes (quatre langues)

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `contact-error-name-too-long` (corrigée) | Le nom compte { $count } caractères ; 70 au plus, la limite de la QR-facture et de la banque. | Der Name hat { $count } Zeichen; höchstens 70, die Grenze der QR-Rechnung und der Bank. | Il nome ha { $count } caratteri; al massimo 70, il limite della QR-fattura e della banca. | The name has { $count } characters; 70 at most, the limit of the QR-bill and the bank. |
| `contact-error-person-name-too-long` | Le prénom et le nom comptent ensemble { $count } caractères, espace compris ; 70 au plus, la limite de la QR-facture et de la banque. | Vor- und Nachname haben zusammen { $count } Zeichen, Leerzeichen inbegriffen; höchstens 70, die Grenze der QR-Rechnung und der Bank. | Nome e cognome hanno insieme { $count } caratteri, spazio compreso; al massimo 70, il limite della QR-fattura e della banca. | First and last name have { $count } characters together, including the space; 70 at most, the limit of the QR-bill and the bank. |

## Critères d'acceptation

1. **AC-1** — `POST` et `PUT` acceptent un nom de 70 caractères et refusent 71 en `400`, avec le nombre ; pour une personne, sur « prénom nom » entier. Une lettre accentuée compte pour une, même collée en deux signes ; un caractère hors du plan de base (𝔸) aussi, au serveur comme à l'écran.
2. **AC-2** — Un contact au nom de plus de 70 caractères se modifie (e-mail, adresse) tant que son nom ne change pas ; un nom changé et encore trop long est refusé. Un ancien nom long enregistré en accents décomposés se réenregistre.
3. **AC-3** — Les deux écrans affichent le message sous le champ, bouton inactif, sans couper un nom collé ; le message disparaît dès que le nom tient et ne se dit qu'une fois. Entrée dans SCP n'envoie rien. Un ancien nom inchangé ne bloque pas le formulaire.
4. **AC-4** — Textes dans les quatre langues ; manuel et guide de l'API à jour.

## Tâches (tests rouges d'abord)

- [x] **T0** — Contrôler la base : `main` y est repris (R012 présent dans `carnet-d-adresses.tex`), la 119-1 aussi ; noter si la 119-3 et la 118-3 y sont. Rejouer le constat.
- [x] **T1** — Tests rouges dans `contact_field_lengths_e2e.rs`, dont AC-1 et AC-2. Trois tests existants changent de sens et se réécrivent : `a_70_plus_70_person_is_accepted_and_saves_again_unchanged` (la fiche longue se pose par SQL), `pdf_fields_are_refused_past_their_bound_and_accepted_at_it` (255 devient 70) et `multibyte_and_padded_names_are_counted_in_characters_after_trimming` (34 « é » entourés de blancs et 35 « ß », 70 avec l'espace, acceptés ; 35 et 35 refusés). Puis RT.
- [x] **T2** — Vitest rouges de la fonction pure, de PG et de SCP ; dont : prénom suivi d'un blanc, 70 au total, accepté ; ancien nom décomposé inchangé, bouton actif. Dans `contacts-page.test.ts`, se réécrivent les tests à 255 et 256 caractères (l. 1178-1205, 1428-1432), celui des caractères 𝔸 (l. 1222-1228) et celui du prénom de 71 caractères envoyé au serveur (l. 1146) : l'écran l'arrête désormais.
- [x] **T3** — La fonction, les deux écrans, `KNOWN_VIOLATIONS` ; recompter `sitesTotal` (`i18n-keys.test.ts`).
- [x] **T4** — Clés i18n, manuel, `docs/api-external.md`. Pas de PDF commité.
- [x] **T5** — Playwright, `contacts.spec.ts` : nom collé trop long, raccourci, enregistré. `contact-form-layout.spec.ts:207` crée par l'API un nom de 201 caractères : le remplacer par `'W'.repeat(70)`, sans coupure possible, ainsi que l'attente `Zxxxx` (l. 218) par `WWWWW` et le commentaire « 255 caractères au plus », et vérifier que le test rougit encore quand on retire la contrainte de largeur. Captures : entreprise, personne, panneau *Nouveau fournisseur*.
- [x] **T6** — Mutations : retirer la tolérance de l'ancien nom ; juger le prénom et le nom séparément ; compter en UTF-16 (tuée par 𝔸) ; retirer le contrôle de SCP, puis celui de son `create()`. Grep du symptôme : `\b255\b` près de « nom », « name », dans le code, les catalogues, le manuel et le guide.

Quatre modules : `kesh-api`, `kesh-i18n`, `contacts`, `supplier-invoices`.

## Règles du manuel (texte prêt)

`carnet-d-adresses.tex`, liste des règles de la fiche (numéro `% R…` neuf : le premier libre, relevé juste avant d'écrire) :

> Un contact dont le nom enregistré dépasse 70 caractères se modifie tant que ce nom ne change pas. Kesh ne peut produire pour lui ni QR-facture ni fichier de paiement.

Refus R012, remplacé :

> un nom de plus de 70 caractères (pour une personne, le prénom, l'espace et le nom ensemble) & la QR-facture et la banque n'en admettent pas davantage, et Kesh ne coupe jamais un nom & abrégez-le~; le message donne le nombre de caractères

Plus aucune phrase du chapitre ne doit annoncer 255 pour le nom d'un contact (R066, l'article, reste à 255 ; R1772, les personnes de contact, reste à 70 par champ).

`docs/api-external.md` : la limite de 70 au `POST` et au `PUT /contacts`, avec la tolérance de B2.

## Notes de version

- ⚠️ **Contrat de l'API : le nom d'un contact compte 70 caractères au plus** (255 avant), la limite de la QR-facture et des fichiers de paiement. Pour une personne, la limite porte sur le prénom et le nom ensemble. Un contact déjà enregistré avec un nom plus long se modifie tant que son nom ne change pas (refs #2297).

## Angles morts assumés

- Une sauvegarde qui porte un nom long se restaure : rien ne change là, ce n'est pas un critère.
- Une raison sociale officielle de plus de 70 caractères s'abrège : Kesh n'a pas de second champ pour le nom complet.
- Le message du serveur (B1) est en français dans toutes les langues, comme tous ceux de `validate_common` (#710). Les écrans, eux, disent le leur dans la langue de l'utilisateur.
- La réactivation d'un contact archivé (fiche `fix-reactiver-un-contact`) ne juge pas son nom : c'est un ancien nom, il suit B2.
- Le nombre de contacts trop longs dans les livres réels n'a pas été mesuré.

## Base et conflits

**`epic/119-bugs-simples`** change déjà quatre fichiers de ce lot : `helpers.rs` (accents composés, dont B2 a besoin), `contact_field_lengths_e2e.rs`, `carnet-d-adresses.tex` et le guide. La 119-3, pas encore entrée à `ab139dd5a`, touche en plus PG.

**`main` repris d'abord.** Le chapitre du carnet a été réécrit dans `main` (`475ddc58f`) ; l'epic garde l'ancienne rédaction, sans R012. L'orchestrateur reprend `main` dans l'epic avant le développement (fusion à blanc : conflits dans `carnet-d-adresses.tex`, `exercices-comptables.tex` et `plan-comptable.tex`) ; T0 le contrôle.

**La 118-3** récrit l'envoi de PG et de SCP ; à `bcaceb1c5`, elle n'est ni dans `main` ni dans l'epic. Sa fusion à blanc avec l'epic ne heurte que `sprint-status.yaml` et `i18n-keys.test.ts`. Si elle est entrée avant, tant mieux ; sinon, n'ajouter à PG et SCP que l'appel de la fonction et le message.

| Autre branche | Recoupement | Geste |
|---|---|---|
| `story/fix-reactiver-un-contact` | RT, PG, `carnet-d-adresses.tex`, guide | textuel |
| TVA (Epics 86, 87) | guide, test de la page des contacts | garder les deux côtés |
| Epics 80 et 116 | aucun écran n'y crée de contact | aucun |
| Lot A | catalogues, guide | textuel |

**Issue.** #2297 décrit le lot de paiement : c'est le lot A qui la règle. Si B ne part pas dans la même release, il lui faut sa propre demande (CR), puisqu'une issue n'appartient qu'à une release.

## Question au Project Lead

Aucune. Q1 (70 caractères pour tous les contacts, prénom et nom ensemble) : **oui**, Guy, 2026-12-27.

## Dev Agent Record

Développée le 2026-12-27 (Opus 5.6), à la suite du lot A et sur la même base. T0 : R012 présent, 119-1, 119-3 et 118-3 aussi.

**Rouge puis vert.** `contact_field_lengths_e2e` : 6 rouges sur 16 ; Vitest : 18 rouges. Tous verts après le code. `sitesTotal` : 5881 → 5884, relevé par la garde.

**Mutations (T6)** : 4 jouées sur le serveur, 4 tuées ; 8 aux écrans, 8 tuées.

**`contact-form-layout.spec.ts`** : le test rougit (1401 px pour 992 admis) quand la grille prend `md:grid-cols-[1fr_1fr]` sans `min-w-0`. Retirer `min-w-0` seul ne le fait pas rougir : `md:grid-cols-2` borne déjà les colonnes.

**Écarts à la fiche.** « espace compris », et non « comprise », comme le reste de Kesh. Dans le panneau, le message d'une entreprise s'affichait sous *Type* : les captures l'ont montré, il est maintenant sous le nom.

**Captures** (données inventées, hors du dépôt) : entreprise, personne, ancien nom inchangé, panneau *Nouveau fournisseur*.

**Contrôles ciblés, communs aux deux lots** : `fmt`, `clippy --workspace --all-targets`, 4200 tests Rust (`kesh-payment`, `kesh-i18n`, `kesh-db`, et de `kesh-api` les tests unitaires, ceux des contacts, des lots, des fournisseurs, du PDF, et les gardes de textes et de routes), `npm run check`, `lint-i18n-ownership`, `build`, verts. Vitest complet : 2 rouges de gardes i18n sur 11465, corrigés, puis rejeu ciblé vert. Playwright des écrans touchés : 46 verts, 2 sautés (`contacts.spec.ts`, déjà sautés avant). **Gate complet et E2E complet non lancés.**

## Change Log

- 2026-12-27 : fiche issue du découpage de `fix-2297-nom-de-fournisseur-trop-long.md` (sept modules, plus de cinq). Trouvé en lisant : un prénom et un nom de 70 caractères chacun passent aujourd'hui, soit 141 une fois composés.
- 2026-12-27 : Q1 close par Guy ; validation P1, 0/0/3/6, remédiée, prémisses relues au code. M1 : `contact-form-layout.spec.ts` et les tests Vitest nommés, plus un que le rapport ne citait pas (prénom de 71, l. 1146) ; M2 : verdict sans texte ; M3 : `main` repris d'abord. L1 à L6 appliquées ; L1 réfutée en partie : un test hors du plan de base existe déjà à l'écran (l. 1222).
- 2026-12-27 : validation P2 ciblée, 0/0/0/4, les quatre LOW vérifiés au code et portés. **Validation terminée** : 0/0/3/6, puis 0/0/0/4.
- 2026-12-27 : développement, de la base au dernier contrôle ciblé ; écarts au Dev Agent Record. Revue de code à faire.
- 2026-12-27 : revue de code P1 (Opus 5.6), commune aux deux lots, 0/0/1/6. Ici, L4 : bordure rouge des champs du nom au panneau *Nouveau fournisseur*. L5 sans changement.
- 2026-12-27 : revue P2 ciblée (Sonnet 5.6) sur `cdf695372`, commune aux deux lots, 0/0/0/3, corrigée en un commit. Ici, L1 : la bordure rouge manquait au champ *Prénom* et se trouvait par erreur sur la liste *Type*. Tendance : P1 Opus 0/0/1/6, P2 ciblée Sonnet 0/0/0/3. Passe ciblée finale à venir.

- **2026-12-27, clôture de la revue** : P1 Opus 0/0/1/6, P2 ciblée Sonnet 0/0/0/3, P3 ciblée Haiku 0/0/0/1. Le LOW de P3 est un angle mort assumé, contrôlé au code : la fiche d’un lot bloqué masque toute erreur de téléchargement, mais son bouton n’y existe plus (`{:else}` du même bloc) et seul un 409 relit la fiche ; aucun geste n’y mène. Gate complet et E2E complet en file, communs avec #2309.

- **2026-12-28, E2E complet sur 8770033e6** (#2297 et #2309 réunis) : 909 passés, 10 rouges : les sept KF-029, `toast-erreur-persistante:147` (connexion restée en attente plus de 5 s, à rejouer) et deux tests de la 98-4 (`invoices:1079`, `supplier-invoices:287`), qui créaient un contact de 120 caractères, refusé désormais. Un ancien nom long reste affiché : le contact se crée sous un nom court et la réponse de la liste est récrite (`afficherAncienNomLong`). Test seul.
