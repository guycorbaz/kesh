# Story 115-4 : enregistrer à l'écran une facture émise ailleurs

Status: done

*Fiche rédigée le 2026-12-26 ; Epic 115 (`planning-artifacts/epic-115-factures-externes.md`). Écran et manuel : aucune
migration, aucune règle métier neuve. Dépend de 115-2b (dialogue de l'original) et de 115-3b (objet `external`). Relue le
2026-12-26 sur `epic/115-base-tva` (`013e20eb3`) et la 115-1 livrée (`3a49ca1ca`). Commits `refs #1609`.*

## Story

En tant que comptable, je veux saisir dans Kesh une facture que j'ai émise avec un autre outil, avec son numéro, ses montants et son
PDF, afin que mes livres la portent sans qu'elle soit refaite.

**Pas ici** : lire le PDF pour préremplir ; saisir plusieurs factures d'un coup ; la reconnaissance du paiement (115-5).

## Ce que l'utilisateur voit

**Sur « Nouvelle facture »**, en haut du formulaire, une case : **« Facture émise ailleurs »**. Décochée, l'écran est celui d'aujourd'hui.
Cochée, un bloc s'ouvre :

| Champ | Règle |
|---|---|
| Numéro de la facture | obligatoire |
| Total TVA comprise, TVA totale | obligatoires ; ceux de l'original ; TVA à 0 sans impôt |
| Arrondi de la TVA | « une fois par taux » (proposé) ou « ligne par ligne » |
| Référence de paiement | facultative |
| PDF d'origine | facultatif ; un PDF, 10 Mio au plus ; le nom du fichier retenu s'affiche |

Sous le bloc : « Reprenez les montants imprimés sur la facture. Une ligne hors taxe par code TVA et par compte suffit. »

**Le pied** montre côte à côte, pour la TVA et pour le total : le montant de l'original, celui que Kesh calcule, la différence, sans
l'arrondir (quatre décimales au plus). Tant qu'un montant manque ou que Kesh ne peut pas calculer, « — ». Il **montre**, il ne juge pas : les bornes restent
au serveur, écrites une seule fois.

**Le nom du fichier propose** *(ajout du 2026-12-27)* : au choix d'un PDF admis, Kesh remplit le numéro et le total s'ils sont vides, et une phrase sous le champ
dit d'où vient la valeur. `<numéro>-<montant à deux décimales>-<devise>.pdf` donne le numéro et, en CHF, le total. Un autre nom, sans espace, avec au moins six lettres ou chiffres dont un chiffre, donne le numéro. Plus long que 64 caractères, le nom ne donne que sa racine (« RE-20250304002 »
pour « RE-20250304002-Exemple-… »), selon la règle de `racine` (`matching.rs`, 115-5) ; sans racine, rien. La TVA reste à saisir. Un numéro sans chiffre n'est pas proposé ; le
« (1) » d'un second téléchargement se retire. Une proposition que l'utilisateur n'a pas corrigée suit le fichier : un autre PDF la remplace, *Retirer* l'efface.

**À l'enregistrement** : Kesh crée le brouillon, joint le PDF s'il y en a un, puis ouvre la page de la facture. Le bouton dit
« Enregistrement… », puis « Envoi du PDF… ». *Valider* reste un geste à part.

**Si la facture était déjà là** (`alreadyRecorded`, 115-3b) : la page s'ouvre et dit « Cette facture était déjà enregistrée. » Le PDF choisi n'est joint que si
elle n'en a pas.

**Sur la page de la facture**, une ligne « Facture émise ailleurs » : numéro, total et TVA de l'original, référence, et les différences s'il y en a.
Un brouillon externe sans PDF offre *Joindre le PDF d'origine*.

**À la modification** d'un brouillon externe, le bloc est en lecture : « Le numéro et les montants de l'original ne se corrigent pas ici. S'ils sont faux,
supprimez ce brouillon et saisissez-le de nouveau. » Seul un administrateur peut supprimer : aux autres, la phrase dit « demandez à un administrateur de
supprimer ce brouillon, puis saisissez-le de nouveau ». Les lignes, elles, se corrigent, et le pied suit. Si le brouillon a un PDF,
le bloc ajoute : « Changer le client, la date ou un montant détache le PDF d'origine : vous le joindrez de nouveau depuis la page de la facture. » Un brouillon de Kesh qui a reçu
son original n'a pas le bloc, mais la même phrase, qui finit par « … depuis la page de la facture, après la validation. »

## Prémisses vérifiées au code

1. `InvoiceForm.svelte` sert à la création et à la modification (1 915 lignes) : le bloc va dans un composant à part.
2. Le pied de saisie vient de `piedDesLignes` (`document-footer.ts`), qui prend la règle d'arrondi et un arrondi **figé** : `{ fige: '0' }` suffit, sans
   troisième calcul.
3. Quand la réponse d'une création se perd, le formulaire se fige et l'utilisateur doit vérifier lui-même (`unknownOutcome`). Une création externe,
   elle, se répète sans risque : la même demande rend la facture existante (115-3b). Le client HTTP ne rend que le
   corps, jamais le statut (`request`, `api-client.ts:563`) : c'est `alreadyRecorded` qui le dit à l'écran.
4. Les avertissements d'une réponse passent à la page suivante par `retenir` (`invoice-warnings.svelte`).
5. La page `/invoices/new` est déjà fermée à la Consultation (`+page.ts`).
6. Sur un brouillon, la 115-2b n'offre aucun geste pour joindre (son AC7) : cette story l'ouvre au brouillon créé comme externe, que le serveur admet.
7. Le bandeau d'erreur du formulaire (`{#if errorMsg}`, `InvoiceForm.svelte:1326`) n'est pas annoncé : il lui faut `role="alert"`.
8. `checkPieceFile` (41-5) ne contrôle que la taille : le type est à contrôler ici.
9. Supprimer un brouillon numéroté avertit d'« un trou définitif dans la séquence » (`invoice-delete-numbered-warning`), sur la page (`[id]/+page.svelte:2326-2341`) et dans
   la liste (`invoices/+page.svelte:671-676`). C'est faux pour un brouillon externe, toujours numéroté : son numéro n'est d'aucune suite de Kesh.
10. Changer le client, la date ou un montant d'un brouillon `external` **détache son PDF** (115-1, AC7-bis). La 115-2b renvoie alors « après la validation » : pour un
    brouillon créé comme externe, *Joindre* est là tout de suite.

## Critères d'acceptation

- **AC1 — Case décochée** : même écran, même demande envoyée qu'aujourd'hui, sans `external`. Décocher après une saisie n'envoie rien du bloc ; recocher le
  retrouve.
- **AC2 — Le bloc** du tableau, contrôlé avant l'envoi : champs obligatoires, montants lisibles et au centime (les formes ambiguës refusées comme pour un prix),
  fichier vide, trop gros, ou qui ne commence pas par `%PDF-`. Les autres règles sont au serveur.
- **AC3 — Le pied** suit chaque frappe et l'arrondi choisi. Ni arrondi à 5 centimes ni montant minimum de la société.
- **AC4 — Enregistrer** : création, puis PDF, puis la page de la facture. Un seul envoi à la fois. Avec
  `alreadyRecorded`, le message est « Cette facture était déjà enregistrée. », jamais « Facture créée », et un PDF déjà présent (`pdfFrozenAt`) n'est ni renvoyé ni remplacé ;
  si l'utilisateur en avait choisi un, le message ajoute : « Elle a déjà un PDF ; celui que vous avez choisi n'a pas été envoyé. »
- **AC5 — Le PDF ne passe pas**, alors que la facture existe. Jamais une seconde création ; la page s'ouvre toujours.
  - **Refusé** : « La facture est enregistrée, mais son PDF n'a pas été joint », avec le motif ; le bouton pour le joindre est là.
  - Phrase et motif passent par une notification, qui survit au changement de page ; `retenir` ne porte que des avertissements du serveur.
  - **Réponse perdue** : le PDF a pu arriver. La page lue ensuite fait foi : s'il y est, rien n'est signalé ; s'il manque, la même phrase, sans motif.
- **AC6 — Réponse perdue à la création** : la saisie reste figée, et *Réessayer* renvoie **la même** demande. Kesh rend la facture déjà créée ou la crée. Le texte
  le dit : « Réessayer ne crée jamais la facture deux fois. » Le PDF choisi suit, comme à l'AC4. Un refus du serveur à *Réessayer* lève le gel et suit l'AC7 ; une réponse de nouveau perdue
  le garde. « J'ai vérifié, elle n'existe pas » n'est pas offert ici : *Réessayer* le remplace.
- **AC7 — Refus du serveur** : le message en tête du formulaire, saisie intacte. Un numéro refusé place le curseur sur le numéro ; s'il est déjà pris, un lien ouvre la
  facture qui le porte (`details.invoiceId`). Un écart place le curseur sur le montant en cause, et l'écran **compose** sa phrase depuis les montants de `details` :
  « La TVA de l'original est de 2.46, Kesh calcule 2.55. Vérifiez « Arrondi de la TVA », puis les codes TVA des lignes. » ; « Le total de l'original est de 32.76, Kesh calcule
  33.00. Vérifiez les montants de l'original, puis les lignes. » Les montants s'affichent comme au pied, sans arrondi.
  **Sur la page**, quand *Valider* est refusé pour un écart, la même première phrase, puis : « Vérifiez les lignes. Si les montants ou l'arrondi de l'original sont faux, supprimez ce
  brouillon et saisissez-le de nouveau. » (à qui ne peut pas supprimer : « demandez à un administrateur de supprimer ce brouillon »). Ces champs y sont en lecture. Le nom technique
  `vatRounding` ne paraît jamais.
- **AC8 — Modification et page** comme décrit plus haut. *Joindre* s'ouvre sur un brouillon d'après la présence d'`external`, non d'après `pdfOrigin`. Il reste
  absent d'un brouillon ordinaire. Sur ce brouillon, les phrases de la 115-2b ne disent plus « après la validation » : « Original manquant », et « … Kesh le détache : joignez alors le bon. » Le dialogue y dit : « Vérifiez que c'est le bon : avant la
  validation, il ne se remplace pas. », au lieu de la phrase sur les livres arrêtés. **Supprimer** un brouillon externe : la confirmation dit « Son numéro redevient libre : vous pourrez la saisir de nouveau. » au lieu de
  l'avertissement de trou, sur la page (`external`) **et** dans la liste (`createdAsExternal`, 115-3b). Pour un brouillon de Kesh, l'avertissement ne change pas.
- **AC9 — Le client** se choisit dans la liste, jamais créé ni deviné.
- **AC10 — Quatre langues**, français d'abord ; rien ne déborde à 1280 px. Clavier : la case et le bloc dans l'ordre de lecture, champs nommés, erreurs
  annoncées.

## Tâches

- [x] **T0** — Relire formulaire et page après la 115-2b ; corriger les lignes citées.
- [x] **T1 — Tests.** Écrits après le code, et non rouges d'abord ; les mutations du tableau en tiennent lieu (Dev Agent Record).
- [x] **T2 — Types et client** : `external` à la demande et à la réponse ; `alreadyRecorded`, facultatif, à la réponse ; `createdAsExternal`, facultatif, aux lignes de la
  liste (`InvoiceListItemResponse`, `invoices.types.ts:331`).
- [x] **T3 — `ExternalInvoiceFields.svelte`** et des fonctions pures : contrôles, différences, phrases d'écart.
- [x] **T4 — Le formulaire** : la case, le pied, l'envoi en deux temps, *Réessayer*, la modification en lecture.
- [x] **T5 — La page** : la ligne de l'original ; *Joindre* sur un brouillon externe, par le dialogue de la 115-2b ; au refus de
  *Valider* pour un écart (`INVOICE_EXTERNAL_VAT_MISMATCH`, `_TOTAL_MISMATCH`), la phrase composée au lieu de `err.message`.
  Sur la page et dans la **liste** : la confirmation de suppression.
- [x] **T6 — Textes** : quatre catalogues, la phrase de suppression comprise, `sitesTotal` et les autres totaux recomptés.
- [x] **T7 — Manuel** (`.tex` seul), `facturation.tex` : une section « Enregistrer une facture émise ailleurs » : les deux réglages à faire d'abord (format de numéros
  distinct, compte d'arrondi), la saisie, les différences, l'original manquant, corriger une erreur.
  Et **l'écriture déjà passée** (P-3) : ne pas créer la facture, joindre son PDF à l'écriture ; elle ne figure alors ni dans la liste des factures, ni dans leur suivi de paiement.
  Et amender l'encart de la réponse perdue (`facturation.tex:114-123`, R1815 à R1824) : pour une facture émise ailleurs, *Réessayer* suffit et Kesh reconnaît le doublon.
  Et la phrase sur le trou laissé par une suppression (`facturation.tex:1491`, R394 à R396, et `:711`, R159 et R160) : elle ne vaut pas pour une facture émise ailleurs.
  Et R1914 (115-1), « à une facture validée ou annulée » : aussi à un brouillon créé comme externe.
- [x] **T8 — E2E, largeurs, captures, gates** ciblés. Le front complet et l'E2E complet se jouent à la fin de l'epic.

## Tests et mutations

| Test | Mutation qui doit le faire rougir |
|---|---|
| Case décochée : demande identique à celle d'aujourd'hui, même après un bloc rempli (AC1) | envoyer `external` dès qu'un champ est rempli |
| Chaque contrôle du bloc : rien n'est envoyé (AC2) | un contrôle retiré |
| Trois lignes de 10.10 à 8,1 %, original 2.46 et 32.76 : différence nulle « ligne par ligne », 0.01 « par taux » ; arrondi à 5 centimes réglé, sans effet (AC3) | règle ignorée ; arrondi de la société gardé |
| Montant absent, puis ligne sans calcul : « — » (AC3) | afficher 0 |
| Création, puis PDF, puis page ; deux validations rapides : un envoi (AC4) | joindre avant de créer ; garde retirée |
| `alreadyRecorded`, avec puis sans PDF déjà présent : message juste, « n'a pas été envoyé » dit s'il y en a déjà un, PDF envoyé seulement s'il manque (AC4) | ignorer le champ ; toujours envoyer |
| PDF refusé : une seule création, message, motif et bouton sur la page (AC5) | rester sur le formulaire |
| Réponse du PDF perdue : rien de signalé s'il est arrivé ; « n'a pas été joint » s'il manque (AC5) | la traiter comme un refus |
| Réponse perdue, *Réessayer* : corps identique, page de la facture ; refusé : gel levé, curseur posé (AC6) | reconstruire la demande avec une date neuve ; garder le gel |
| Refus de numéro, de TVA, de total : phrase avec les montants, lien, curseur, saisie intacte, bandeau annoncé ; `vatRounding` absent de l'écran (AC7, AC10) | vider le formulaire ; montrer le message du serveur |
| *Valider* refusé sur la page, pour la TVA puis pour le total : phrase composée, suite selon le rôle, `vatRounding` absent (AC7) | montrer `err.message` |
| Supprimer un brouillon externe, page puis liste : cette phrase, sans l'avertissement de trou ; brouillon de Kesh numéroté, sans puis avec son original (`pdfOrigin` `external`, ni `external` ni `createdAsExternal`) : avertissement inchangé (AC8) | condition sur le seul numéro ; condition sur `pdfOrigin` |
| Brouillon externe en modification : bloc en lecture ; page : *Joindre* présent, absent d'un brouillon ordinaire et d'un brouillon de Kesh qui a reçu son original (AC8) | ouvrir *Joindre* à tout brouillon ; l'ouvrir d'après `pdfOrigin` |
| Brouillon externe avec PDF, un prix corrigé : avertissement à la modification, puis « Original manquant » et *Joindre* sur la page, sans « après la validation » ; brouillon externe sans PDF : pas d'avertissement (AC8) | garder les phrases de la 115-2b ; avertir toujours |
| Brouillon de Kesh avec son original, en modification : l'avertissement, avec « après la validation », sans le bloc (AC8) | condition sur `external` |
| *Joindre* sur un brouillon externe : le dialogue dit « avant la validation, il ne se remplace pas » ; facture validée : la phrase de la 115-2b (AC8) | la même phrase partout |
| Nom du fichier : chaque forme ; champ vide rempli et signalé, champ saisi intact ; fichier refusé : rien | toujours remplir ; proposer avant le contrôle |
| E2E : saisir avec un PDF, valider, télécharger : mêmes octets, même numéro, même total | — |
| E2E : première réponse coupée après l'écriture, *Réessayer* : une seule facture, « déjà enregistrée » (modèle : `invoice-create-unknown-outcome.spec.ts`) | — |

Les tests existants du formulaire et de la page restent verts **sans changement**, hors montage. L'absence de *Joindre* que vérifie la
115-2b (son AC7) vise un brouillon sans `external` : elle reste vraie.

## Gates ciblés

Frontend : `check`, `lint-i18n-ownership`, `test:unit`, `build` ; les specs `invoice-create-unknown-outcome`, `invoice-pied-par-taux`, celle de la 115-2b et
la neuve. `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'`. E2E complet au dernier commit de code.

## Captures

Case décochée ; bloc rempli sans différence, puis avec ; un refus ; réponse perdue avec *Réessayer* ; envoi du PDF en cours ; la page du brouillon avec PDF, sans PDF, et avec
« n'a pas été joint » ; la modification ; la confirmation de suppression. Thème clair, 1280 px.

## Limites

- Kesh ne lit pas le PDF : rien n'y est comparé aux montants saisis. Le manuel le dit.
- Une erreur sur le numéro ou les montants de l'original demande de supprimer le brouillon, geste réservé à l'administrateur.
- Les prix se saisissent hors taxe, même si l'original part de prix TVA comprise.
- **Mauvais PDF joint à un brouillon** : il se remplace après la validation (115-2b) ; avant, un administrateur supprime le brouillon. Le manuel le dit.
- **Déjà enregistrée, puis corrigée** : une facture dont le brouillon a changé depuis (client, montant), et a perdu son PDF, répond encore à la saisie
  d'origine ; le PDF choisi s'y joint alors, bien qu'il montre les anciens montants. La fiche montre la différence avec l'original.
- Case décochée puis recochée pendant le contrôle du fichier, qui lit cinq octets : la réponse tardive peut remplacer un PDF choisi ou retiré entre-temps. Le nom
  du fichier retenu reste affiché.
- Fermer la page pendant l'envoi du PDF laisse un brouillon sans original : la page le montre.

## Fichiers

`frontend/src/lib/components/invoices/InvoiceForm.svelte`, `features/invoices/` (bloc, fonction pure, types, client), `routes/(app)/invoices/[id]/+page.svelte`,
`routes/(app)/invoices/+page.svelte`, leurs tests, une spec E2E ; quatre catalogues ; `facturation.tex`.

*Croisement* : la 115-2b, sur la même page, passe avant.

## Dev Agent Record

**Fait** : T0 à T8. Les lignes citées plus haut datent de la relecture de la fiche ; la fusion de la 115-2b en a déplacé une partie.

**Mutations**, jouées sur une copie de l'arbre, une à une, les tests des fichiers touchés relancés à chaque fois :

- formulaire, bloc, page et liste, avant la revue P1 : 27 sur 27 rouges ;
- nom du fichier, avant la revue P1 : 18 sur 18 rouges ;
- remédiation des revues P1 et P2 : 19 sur 20 rouges. La survivante, le PDF puis sa relecture perdus, laissait l'écran muet sans qu'un test le voie : une
  assertion ajoutée, rejouée, rouge ;
- revue P3, *Retirer* pendant un contrôle : rouge.

**Ont tourné**, au commit `154d2256b` :

- Vitest sur `lib/shared`, `lib/components/ui`, `lib/components/invoices`, `lib/features/invoices` et les pages des factures : 2 481 passés, 152 fichiers ;
- `npm run build` ;
- E2E `invoice-external` : 4 passés en français, 4 en allemand, 4 en italien ; `invoice-original-pdf`, `invoice-create-unknown-outcome`,
  `invoice-pied-par-taux`, `invoice-dialog-reopen` et `invoices` : 44 passés ;
- dix captures par langue (fr, de, it), à 1280 px, une partie de chaque langue relue : ni débordement, ni texte à reprendre dans les écrans de la story.

Au commit suivant, qui n'ajoute que l'assertion ci-dessus : le test du formulaire, 38 passés ; `textes_coherents`, 81 passés ; `kesh-i18n`, 45 passés.
À la remédiation de la P2 : `npm run check` sans erreur, `lint-i18n-ownership`. Totaux des gardes : `sitesTotal` 6479, 308 libellés candidats, dont
281 conformes et 27 écartés.

**Puis, au commit `a42b39ece`** (messages du formulaire traduits), production inchangée depuis :

- Vitest sur `lib/components/invoices` et les gardes i18n et E2E : 312 passés, 12 fichiers ; `sitesTotal` 6501, les autres totaux inchangés ;
- `npm run check` sans erreur, `lint-i18n-ownership`, `npm run build` ; `textes_coherents`, 81 passés ; `kesh-i18n`, 45 passés ;
- E2E `invoices` : 34 passés. `invoice-external` : deux tests rouges dans chaque langue, sur le seul contrôle neuf de la largeur de 390 px, qui comparait le bloc
  à l'écran alors que la page garde 1280 px au moins (`+layout.svelte:324`). Contrôle corrigé, rejoué : 5 passés en français, 5 en allemand, 5 en italien ;
- seize captures par langue (fr, de, it), trois d'entre elles à 390 px, toutes relues : rien à reprendre.

**N'ont pas tourné** : le front complet, l'E2E complet, le PDF du manuel (polices absentes du poste), un lecteur d'écran.

**Vu en passant, hors de la story** : sur cette branche, `crates/kesh-api/tests/invoice_external_e2e.rs:1337` ne compile pas (champ `email` manquant après la fusion
de la base) ; la 115-3b le corrige.

**Écart à la fiche** : la remédiation de la revue P1 fige la saisie dès l'envoi, non après la seule réponse perdue.

## Notes de version

- Une facture émise par un autre outil s'enregistre depuis *Nouvelle facture*, case *Facture émise ailleurs* : son numéro, ses montants et son PDF
  d'origine. Kesh compare avec son propre calcul et refuse un écart trop grand. Le nom du PDF peut proposer le numéro et le total. (refs #1609)
- La fiche montre l'original et ses différences ; supprimer le brouillon rend le numéro libre.

## Change Log

- **2026-12-26** — fiche rédigée. À valider.
- **2026-12-26** — validation P1 complète : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 11 LOW, tous repris ; le remplacement d'un mauvais PDF (L5) devient une limite
  écrite. Le M1 ajoute `alreadyRecorded` à la réponse de la 115-3b. Passe ciblée à suivre.
- **2026-12-26** — validation P2 ciblée : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW, tous repris. Le refus de *Valider* sur la page a sa phrase, sa tâche et son test. Passe
  ciblée courte à suivre.
- **2026-12-26** — validation P3 ciblée : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW, repris (la confirmation de suppression). La fiche reste `draft` : ce seul ajout, et
  `createdAsExternal` à la 115-3b, se relisent avec la mise à jour des lignes citées, après l'entrée de la TVA dans `main`.
- **2026-12-26** — P-1 et P-3 décidées : la limite du mauvais PDF et le manuel suivent.
- **2026-12-26** — relue contre la TVA et la 115-1 livrée : lignes corrigées ; ajout du PDF détaché par une correction. À valider : cet ajout, la confirmation de
  suppression et `createdAsExternal`.
- **2026-12-27** — validation P4 ciblée : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW, tous repris. Passe ciblée à suivre.
- **2026-12-27** — validation P5 ciblée : rien au-dessus de LOW ; une ligne de test ajoutée. Validation terminée.
- **2026-12-27, développement** — T0 à T7 écrits ; 115-2b fusionnée, sa revue P1 comprise. Ajout demandé : le nom du fichier propose le numéro et le total.
- **2026-12-27, revue de code P1** — 0 CRITICAL, 0 HIGH, 3 MEDIUM, 12 LOW, prémisses vérifiées au code. Tous repris en un lot, L3 par une limite écrite, L11 par
  une phrase existante ; tests ajoutés pour les mutations que la revue disait survivantes ; spec E2E écrite. Passe ciblée à suivre.
- **2026-12-27, revue de code P2 ciblée** — 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW, tous repris : ce relevé ; l'avis de statut TVA confirmé par la spec E2E, et le total
  relu après validation ; l'annonce au lecteur d'écran, une phrase traduite dite une fois ; la phrase d'un PDF reçu entre-temps ; un test trompeur retiré avec
  l'affectation sans effet qu'il visait.
- **2026-12-27, revue de code P3 ciblée** — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW ; boucle terminée. P3-2 : un test garde l'absence de *Retirer* pendant un contrôle.
  P3-1 : limite écrite, aucun code de production modifié.
- **2026-12-27, E2E et captures** — vertes en trois langues ; un test renforcé après une mutation survivante. Statut `review`.
- **2026-12-27, messages du formulaire** — « Facture modifiée » et les autres messages d'`InvoiceForm.svelte` restés en français passent par `i18nMsg` : quatre clés
  existantes, dix-sept neuves dans les quatre catalogues (`sitesTotal` 6501) ; un test refuse tout message en dur dans ce fichier. La spec E2E y ajoute le PDF refusé,
  la case décochée et la largeur de 390 px. Passage navigateur vert en trois langues, captures relues.
- **2026-12-28** — gates de fin d'epic verts à `abe01953f`, hors `s2302` (test de durée, rouge aussi sur la 0.30.0) et les sept de la KF-029 ; détail à la fiche 115-6. Statut `done`. *(Annoté le 2026-12-28 : `abe01953f` n'est pas au dépôt publié ; le code de la tête publiée `3da59808f` lui est identique.)*
