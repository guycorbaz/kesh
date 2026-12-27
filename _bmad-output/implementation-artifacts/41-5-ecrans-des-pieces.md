# Story 41-5 : les écrans des pièces justificatives

Status: done

*Fiche rédigée le 2026-12-25. Epic 41 (`planning-artifacts/epic-41-pieces-justificatives.md`), issue #235. Écran et manuel
seulement : aucune migration, aucune ligne de Rust hors des catalogues. Dépend de 41-2 (les deux gestes), 41-4a (les
routes) et 41-4b (la liste). Code lu sur `f2859c9e2`. Commits `refs #235`. La version 4 du modèle est
acceptée par le mainteneur.*

## Story

En tant que comptable, je veux joindre un ticket ou un contrat depuis la page d'une écriture, le revoir au même endroit
que les factures, et retrouver les pièces dont l'écriture a disparu, sans rien apprendre de neuf.

## Ce que l'utilisateur voit

**1. Page d'une écriture**, sous le tableau des lignes : le bloc **« Pièces justificatives »**.

- Une seule liste, celle du serveur : pièces jointes et justificatifs déduits (facture, avoir, document fournisseur,
  pièce de TVA). Vide : « Aucune pièce justificative. »
- *Voir* ouvre le document sous sa ligne ; un seul à la fois. PDF, PNG et JPEG s'affichent, tout autre type se
  télécharge : c'est l'aperçu existant.
- *Joindre des pièces* (Comptable, Administrateur) : un ou plusieurs fichiers, envoyés l'un après l'autre.
- *Effacer*, sur les seules pièces jointes, avec une confirmation.
- Là où l'on peut joindre sans pouvoir effacer, une phrase le dit près du bouton, **avant** le premier envoi, avec la cause.
- *Effacer* refusé par un gel est désactivé, avec sa raison. Joindre refusé : une phrase dit la cause à la place du bouton.

**2. Écritures comptables** (`/journal-entries`), au-dessus des filtres : le bandeau **« Pièces à rattacher »**, seulement
s'il y en a. Chaque ligne donne le fichier et son origine, « écriture n° 142 du 15.03.2026, *Loyer mars* », avec
*Télécharger*, *Rattacher* et *Effacer*.

**3. Après la saisie d'une écriture** : « Écriture enregistrée » porte un lien *Joindre une pièce*, qui ouvre la page de
l'écriture au bloc des pièces. Le formulaire ne change pas.

**4. Suppression d'une écriture** : la confirmation dit que ses pièces jointes resteront « à rattacher ».

**5. Clôture d'un exercice** : la confirmation dit combien de pièces à rattacher viennent d'écritures de cet exercice.
Elle ne bloque rien.

**6. Rapports**, Journal et Grand livre : l'icône et sa visionneuse existantes montrent aussi les pièces jointes.

## Prémisses vérifiées au code

1. `features/reports/entry-documents.ts` a trois `switch` **sans défaut** sur le genre : le lecteur, le nom du fichier, le
   libellé. Le contrôle des types les signale dès que `EntryDocumentKind` (`reports.types.ts`) reçoit `entryDocument`.
   Deux fonctions ont un défaut et **ne signalent rien** : `entryDocumentItemLabel` écrirait `#12`, l'identifiant interne,
   pour une pièce sans numéro ; `entryDocumentErrorMessage` tairait le message du serveur.
2. `EntryDocumentsViewer.svelte` rend l'aperçu d'une liste de documents, et n'affiche pas de liste s'il n'en reçoit qu'un.
   Il sait déjà ne pas lire une facture au PDF non émis. `DocumentPreview.svelte` choisit entre image, cadre et lien
   *Télécharger* d'après le type de la réponse : la liste du serveur, qui n'a ni type ni taille, suffit.
3. La page d'une écriture (`routes/(app)/journal-entries/[id]/+page.svelte`) a deux blocs voisins : l'écriture de décompte
   de TVA, avec *Voir les justificatifs*, et la facture fournisseur, avec *Voir le document*. Ils portent un lien vers le
   décompte ou la facture, et des tests existants les nomment (Vitest et deux specs E2E).
4. `loadEntry` met `entry` à `null` : **tout ce qui est sous l'écriture se démonte à chaque relecture**. Un message gardé
   dans le bloc serait perdu ; il part donc en notification.
5. `VatReturnDocumentsPanel.svelte` et `vat-return-documents.api.ts` sont le précédent : envoi sans rejeu, cinq minutes,
   contrôle local de la taille, lecture numérotée, issue inconnue suivie d'une relecture. Un même fichier ne se joint
   jamais deux fois : renvoyer est sans danger.
6. Toute l'application a une largeur minimale de 1280 px, et sa langue est fixée au démarrage du serveur : les E2E ne
   voient pas l'allemand (`tests/e2e/helpers/largeur.ts`).
7. Les gels ont déjà leurs phrases : `freezeCauseLabel` (`features/journal-entries/edit-permission-messages.ts`).
8. La recherche d'écritures existe : `fetchJournalEntries`, par dates et libellé. Elle ne filtre pas par numéro.
9. Une notification sait porter une action et une durée (`toast.…(message, { action, duration })`) ; `notifySuccess` non.
   Après une création, `saved` peut être indéfini (`JournalEntryForm.svelte:1183`).
10. **Des gardes tiennent l'inventaire de l'interface** (`components/ui/*-inventory.test.ts`) : un champ de date natif, un
    `<table>` écrit à la main ou un bouton rouge par classes font rougir. La page de liste en contient d'anciens, inscrits :
    ne pas les copier.
11. Le commentaire d'`editPermission` (`journal-entries.types.ts:218-221`) dit qu'`allowed` n'ouvre pas un geste que
    `modifiable: false` ferme. **Faux pour joindre et effacer**, que les gels seuls décident.

## Critères d'acceptation

- **AC1 — Liste.** Le bloc montre ce que rend `GET /journal-entries/{id}/documents`, dans son ordre, à **tout rôle**. Une
  pièce jointe y est « Pièce jointe — ticket.pdf » ; jamais d'identifiant interne. Échec de lecture : le message et
  *Réessayer* ; le reste de la page vit.
- **AC2 — Voir** ouvre et ferme l'aperçu sous la ligne ; une facture au PDF non émis reste signalée sans être lue. Un
  fichier absent ou altéré dit le message du serveur.
- **AC3 — Joindre.** Bouton visible si le rôle écrit et si `editPermission.attachDocument` vaut `allowed`. Sélection
  multiple, aucun filtre de type. Un fichier vide ou de plus de 10 Mio est refusé sur place, les autres partent, dans
  l'ordre, un à la fois ; le bouton est inactif pendant l'envoi et une ligne dit « Envoi de 2 sur 5 ».
- **AC4 — Compte rendu d'un envoi.** Une notification dit combien de pièces sont jointes et, s'il y en a, combien
  l'étaient déjà. Chaque refus nomme son fichier. L'envoi **s'arrête**, et nomme les fichiers qui n'ont pas été envoyés,
  quand la suite est vouée à l'échec ou incertaine (tableau ci-dessous). La liste se relit une fois, à la fin ; après un
  gel ou une écriture introuvable, c'est toute la page.
- **AC5 — Quitter la page pendant un envoi**, la relire ou ouvrir *Modifier* : le fichier en cours finit, les suivants ne partent pas, et la
  notification le dit ; le bloc disparu ne demande plus aucune relecture ; un bloc revenu sur la même écriture se relit, et garde l'avis à l'écran *(précisé le 2026-12-26)*. Rien n'est jamais joint à une autre écriture que celle du clic.
- **AC6 — Effacer.** Bouton visible sur une pièce jointe si le rôle écrit : actif si `deleteDocument` vaut `allowed`,
  **désactivé avec sa raison** s'il est refusé (phrase 2 de l'AC7, liée par `aria-describedby`). La confirmation nomme le fichier et dit : « Kesh ne sait pas distinguer une pièce jointe par erreur d'une vraie pièce :
  gardez toute pièce qui prouve une écriture. Effacée, elle n'est plus dans Kesh ni dans les prochaines sauvegardes ; le
  fichier reste sur le disque du serveur et dans les sauvegardes déjà faites. »
- **AC7 — Gels.** Deux phrases, près du bouton *Joindre*, pour un rôle qui écrit. L'écran lit **les deux verdicts**, jamais une
  liste de gels :
  1. joindre refusé : « On ne peut pas joindre de pièce : », puis la cause d'`attachDocument`, à la place du bouton ;
  2. effacer refusé : « Une pièce jointe à cette écriture ne peut pas être effacée : », puis la cause de `deleteDocument`.
     Toujours là si joindre est permis, **même sans aucune pièce** : on la lit avant le premier envoi. Si joindre est refusé
     aussi, seulement s'il y a une pièce jointe, dont elle explique le bouton désactivé.

  En Consultation : ni bouton, ni phrase.
- **AC8 — Bandeau.** Absent s'il n'y a rien. Le nombre de pièces en titre ; au-delà de cinq lignes, la liste défile.
  Consultation : le bandeau et *Télécharger*, sans les deux autres gestes. Échec de lecture : une ligne et *Réessayer*.
- **AC9 — Rattacher** ouvre un dialogue : le fichier, son origine, une recherche par dates et libellé, et les vingt
  premières écritures trouvées, avec une phrase s'il y en a davantage. Les dates sont préremplies à la date de l'ancienne
  écriture, puisque sa remplaçante a souvent la même. **Aucune écriture n'est présélectionnée, même seule** ; *Rattacher*
  reste inactif sans choix. Écriture qui portait déjà ce fichier : l'écran le dit.
- **AC10 — Après** un rattachement ou un effacement réussi, le bandeau, ou la liste du bloc, se relit.
- **AC11 — Après la saisie** : lien *Joindre une pièce* à la création, non à la modification, si le rôle écrit ; affiché
  dix secondes. Il mène à `/journal-entries/{id}#pieces`, et le bloc vient à l'écran une fois l'écriture lue, **une fois
  par navigation**, comme `centerPending` : une relecture ne ramène pas l'écran au bloc.
- **AC12 — Suppression** : la phrase est au conditionnel, « Si des pièces y sont jointes, elles ne sont pas effacées : vous
  les retrouverez dans « Pièces à rattacher ». »
- **AC13 — Clôture** : une phrase, avec leur nombre, si au moins une pièce à rattacher a `formerEntry.date` dans l'exercice, bornes comprises,
  avec un lien vers la liste des écritures, où est le bandeau ; rien sinon. Lecture en échec : « Les pièces à rattacher n'ont pas pu être lues. » *Clôturer* n'attend pas et ne se
  désactive jamais pour cela.
- **AC14 — Ce qui existe reste** : les deux blocs de la prémisse 3 gardent texte, bouton et identifiants de test.
- **AC15 — Quatre langues**, français d'abord. Rien ne déborde à 1280 px en allemand et en italien, ni ne se coupe.
- **AC16 — Clavier et lecteur d'écran** : boutons nommés avec leur fichier, focus rendu au bouton d'origine à la fermeture
  d'un dialogue, progression annoncée par une région **toujours présente**, vide hors envoi, en
  `aria-live="polite"` sans `role` : insérée avec son texte, elle ne serait pas lue de façon sûre ; et six cas de
  `journal-entry-page.test.ts` affirment que la page n'a pas de `role="status"`, une fois le bloc chargé *(précisé le
  2026-12-26 : la phrase de chargement en a un)*.

**Réponses du serveur.** « Jamais arrivée » s'entend au sens d'`isSettlementOutcomeUnknown` : délai, coupure et tout 5xx.

| Réponse | Envoyer | Effacer | Rattacher |
|---|---|---|---|
| `…_FROZEN` | arrêt ; message ; page relue | message ; page relue | message ; le dialogue reste, choix à refaire |
| `…_LIMIT` | arrêt ; message ; liste relue | — | comme ci-dessus |
| `NOT_FOUND`, écriture disparue | arrêt ; message ; page relue | — | comme ci-dessus |
| `…_NOT_FOUND`, pièce disparue | — | « n'existe plus » ; relecture | message ; dialogue fermé ; relecture |
| `…_ALREADY_ATTACHED` | — | — | message ; dialogue fermé ; relecture |
| `OPTIMISTIC_LOCK_CONFLICT` | — | message ; relecture ; on peut réessayer | — |
| jamais arrivée | arrêt ; le dire ; liste relue | le dire ; relecture | le dire ; dialogue fermé ; relecture |
| 401, 403 | arrêt ; message | message | message |
| tout autre refus (`…_TOO_LARGE`, `…_INVALID`, 413 d'un mandataire) | refus de **ce** fichier, l'envoi continue | message | message |

« Relecture » : celle de la liste du bloc ou du bandeau, selon le lieu. *Voir* ne relit rien : le message du
serveur tient dans l'aperçu (AC2). *Télécharger* au bandeau : une notification, et la relecture si la pièce a disparu (`404`).

## Tâches

- [x] **T0** — Relire les fichiers cités à la tête de la branche. **Croiser la story 114-6** de la 0.29.1, qui modifie la
  page d'une écriture vers les lignes 956 à 984 : le bloc neuf se place **sous** le tableau des lignes pour ne pas y toucher.
- [x] **T1 — Types et fonctions de lecture** : le genre `entryDocument` dans les cinq fonctions de la prémisse 1 ; les deux
  gestes dans le type `EditPermission`, dont le commentaire se corrige (prémisse 11), et dans les montages de tests. Le
  contrôle des types ne désigne pas `tests/e2e/journal-entry-line-attributes.spec.ts:358`, qui simule la réponse : la
  compléter ; un geste absent de la réponse n'offre ni bouton ni phrase.
- [x] **T2 — Client** `features/journal-entries/entry-pieces.api.ts` : les cinq routes de 41-4a, sur le modèle du
  précédent ; la borne de 10 Mio, écrite une fois.
- [x] **T3 — Bloc** `EntryPieces.svelte` : lecture numérotée ; aperçu par `EntryDocumentsViewer` avec un seul document ;
  envoi en file, l'identifiant de l'écriture pris au clic. Le composant est monté sous `{#key entry.id}`.
  Les boutons ne consultent pas `modifiable`.
- [x] **T4 — Confirmation d'effacement** : un composant, employé par le bloc et par le bandeau.
- [x] **T5 — Bandeau et dialogue** `UnattachedPieces.svelte`, `AttachPieceDialog.svelte`, dans la page de liste, en mode
  liste seulement. Les réponses de recherche périmées sont ignorées. Dates saisies par `DateInput`, montrées par
  `formatSwissDate` ; listes en `<ul>` ou `ui/table` ; *Effacer* en `variant="destructive"` ; erreurs par `errorMessageOf`.
  Les tests des pages de liste (deux) et des exercices moquent leurs clients un à un : y ajouter le client neuf, sinon le
  bandeau part en vraie requête.
- [x] **T6 — Les trois phrases** : `JournalEntryForm.svelte` (notification), confirmation de suppression, confirmation de
  clôture. Sans identifiant rendu, la notification n'a pas de lien.
- [x] **T7 — Catalogues** : quatre langues, dans leur propre bloc, les deux phrases de l'AC7 comprises, avec les mots du
  glossaire (« pièce », « à rattacher », inscrits par 41-4a ; les y mettre d'abord s'ils manquent) ; `sitesTotal` (`i18n-keys.test.ts`, 5736 à la référence)
  **recompté**, jamais additionné à la main avec celui de la 114-6. Aucun libellé en dur, aucun assemblage de phrases : la cause entre dans celles
  de l'AC7 par un paramètre du message.
  Les autres totaux tenus par des tests (`i18n-libelle-en-dur.test.ts`, `notice-inventory.test.ts`) se recomptent de même.
- [x] **T8 — Manuel** (ci-dessous).
- [x] **T9 — E2E, largeurs, captures** (ci-dessous).

## Manuel utilisateur (français, sources seulement)

- `ecritures-comptables.tex` : une sous-section « Pièces justificatives » — joindre, voir, effacer, rattacher, les bornes
  (10 Mio, 50 pièces). La **règle des exercices clos** : joindre reste possible dans un exercice clos ou une période
  verrouillée ; une pièce jointe là par erreur ne s'efface qu'une fois l'exercice rouvert ou le verrou reculé. Un décompte
  de TVA déposé n'empêche ni l'un ni l'autre ; un gel complet empêche les deux. La phrase 2 de l'AC7 y est citée.
- `sec:ecriture-lecture-seule` : sous le tableau des gels, un second, court, dit pour chaque gel si l'on peut joindre et
  effacer une pièce ; celui d'aujourd'hui a déjà cinq colonnes.
- Glossaire du manuel (`annexes.tex`, `\keshterme`) : **Pièce justificative** et **Pièce à rattacher**.
- Même fichier : « Une confirmation vous rappelle **deux choses** » (sous « Supprimer ») en devient trois ;
  `sec:ecriture-lecture-seule` dit que, sauf sous un gel complet, une pièce s'y joint encore.
- **Manuel d'administration**, `migrer-depuis-un-autre-logiciel.tex:50` : « L'API ne joint aucune pièce justificative à une
  écriture » est faux dès 41-4a ; à récrire, sans toucher à son repère `% R1858`.
- `rapports-comptables.tex`, `sec:journal-justificatifs` : les fichiers joints s'ajoutent aux justificatifs ; une
  comptabilisation annulée peut en porter.
- `exercices-comptables.tex`, « Clôture d'un exercice » : la phrase de la confirmation.
- Dire de garder l'original selon ses propres obligations ; **ne promettre aucune conformité**.
- Les PDF se régénèrent à la release.

## Tests et mutations

Vitest, à côté de chaque composant.

| Test | Mutation qui doit le faire rougir |
|---|---|
| Libellé, nom, lecteur et erreur d'un `entryDocument` ; jamais `#12` | **M1** laisser le défaut d'`entryDocumentItemLabel` |
| Boutons et phrases selon `attachDocument`, `deleteDocument`, le rôle, la présence d'une pièce : toutes les combinaisons de l'AC7 ; *Effacer* désactivé et décrit par la phrase 2 | **M2** *Effacer* lit `attachDocument` ; **M21** retirer `aria-describedby` |
| Aucune pièce, joindre permis, effacer refusé : la phrase 2 est là | **M22** l'attendre d'une pièce jointe |
| Effacer refusé avec une cause que la table des gels ne refuse jamais (gel des montants) : la phrase 2 est là, *Effacer* désactivé | **M23** lire une liste de gels au lieu du verdict |
| *Effacer* absent d'un justificatif déduit | **M3** l'offrir à tout genre |
| Voir une pièce ferme l'aperçu de l'autre ; une facture au PDF non émis ne lance aucune lecture | **M20** un état ouvert par ligne |
| Écriture `modifiable: false`, joindre permis : le bouton est là | **M14** conditionner à `modifiable` |
| Trois fichiers : le deuxième ne part qu'après la réponse au premier ; liste relue **une** fois ; « dont 1 déjà jointe » | **M4** envois simultanés ; **M15** relire après chaque fichier |
| Vide et trop gros refusés sur place, exactement 10 Mio envoyé, les autres partent | **M5** `>=` au lieu de `>` |
| Envoyer, une ligne par réponse du tableau, un `500` compris : arrêt ou non, page ou liste relue ; fichiers restants nommés ; un refus propre au fichier n'arrête pas | **M6** continuer dans tous les cas |
| Bloc démonté pendant l'envoi : rien de plus ne part, la notification le dit, aucune relecture, sauf par un bloc revenu sur la même écriture ; la propriété changée sans démonter, **les trois fichiers partent**, tous vers l'écriture du clic | **M7** retirer l'arrêt au démontage ; **M16** lire l'identifiant à chaque envoi (montage : `rerender`) |
| Effacer : la liste relue après un succès ; une ligne par réponse du tableau : `404` et réponse perdue relisent la liste, sans annoncer d'échec | **M8** les traiter comme une erreur |
| Bandeau absent, présent, en erreur puis *Réessayer* (de même le bloc) ; relu après chaque geste ; Consultation sans geste | **M9** montrer les gestes à tout rôle ; **M17** ne pas relire après un rattachement |
| Rattacher : dates préremplies ; vingt et une écritures, vingt et la phrase ; une ligne par réponse du tableau ; doublon annoncé | **M18** garder le dialogue sur `…_ALREADY_ATTACHED` |
| Une seule écriture trouvée : aucune n'est choisie, *Rattacher* inactif | **M10** présélectionner le résultat unique |
| Réponse de recherche arrivée en retard : ignorée | **M11** retirer le numéro de lecture |
| Clôture : pièces au premier et au dernier jour comptées, la veille et le lendemain non ; bouton actif pendant la lecture et après un échec | **M12** borne stricte |
| Notification de création avec le lien, dix secondes ; de modification, en Consultation ou sans identifiant : sans lien | **M13** lien dans tous les cas |
| `#pieces` : le bloc vient à l'écran, une seule fois malgré une relecture | **M19** retirer le témoin de navigation |
| Focus rendu, région de progression vide puis remplie, noms des boutons | — |

Un test existant deviendrait muet : « « Voir les justificatifs » ouvre le dialogue et lit la liste » (`journal-entry-page.test.ts`) attend une
lecture que le bloc neuf fait déjà au montage. Y compter les appels avant et après le clic.

**E2E**, `frontend/tests/e2e/entry-pieces.spec.ts`, seul à voir la frontière HTTP :

1. Saisir une écriture, suivre le lien, le bloc est à l'écran, joindre un PDF et un `.txt` ensemble, voir le PDF, télécharger le `.txt` et
   comparer ses octets, effacer.
2. Joindre, supprimer l'écriture (la phrase est là), voir le bandeau, rattacher à une autre : la pièce est sur celle-ci.
3. Verrouiller la période : la phrase 2 est là avant l'envoi, joindre réussit, *Effacer* est désactivé. Le test lève le verrou à la fin.
4. Rapports, Journal : l'icône paraît sur l'écriture qui n'a qu'une pièce jointe, et la visionneuse l'ouvre.
5. Consultation : la liste et l'aperçu, aucun geste.
6. À 1280 et 1024 px, la zone principale ne défile pas de côté, avec un nom de fichier de 120 caractères sans espace
   (`verifierLargeurDeMain`, `nomDe120`).

Contenus fictifs seulement.

## Largeur en allemand et en italien, captures

La langue étant fixée au démarrage, la recette relance le serveur en **allemand**, puis en **italien**, et refait les
captures des écrans 1 à 5 ; `scrollWidth <= clientWidth` y est relevé sur chaque bouton, le bloc, le bandeau et les
dialogues.

En français, une capture de chaque état : bloc vide, mêlé, en erreur, aperçu ouvert, envoi en cours, fichiers refusés,
joindre refusé, effacer refusé sans pièce puis avec, Consultation ; confirmation d'effacement ; bandeau à une et à dix pièces ; dialogue de
rattachement vide, avec résultats, refusé ; notification de saisie ; suppression ; clôture avec une phrase et en échec ;
visionneuse des Rapports. Thème clair, base jetable, hors du dépôt, jointes à la revue de code.

**#1744** : à traiter ici **seulement si** cette recette refait les captures du Grand livre. Elle ne les demande pas ; par
défaut l'issue reste ouverte, et la PR le dit.

## Gates ciblés

`npm run check` ; `npm run lint-i18n-ownership` ; `npm run test:unit` ; `npm run build` ; côté Rust,
`cargo nextest run -p kesh-i18n` et `-p kesh-api -E 'binary(textes_coherents)'`, qui lisent les catalogues et les manuels ;
la spec neuve, `supplier-documents`, `reconciliation-vat-liability`, `reports-entry-documents`, `journal-entries`,
`journal-entry-line-attributes`, `fiscal-years`, `fiscal-year-closing-journey` et `fx-revaluation` en E2E. Gate complet et E2E complet au dernier commit de code.

## Limites

- **Un même document fournisseur se voit à deux endroits** de la page : son bloc, avec le lien vers la facture, et la
  liste. Les réunir toucherait les lignes que la 114-6 modifie ; à revoir après elle.
- Une écriture disparaît aussi quand on repasse une facture en brouillon : ces écrans n'annoncent rien, le bandeau montre
  la pièce ensuite.
- À la release : `website/roadmap.html:55` annonce encore cette fonction comme à venir.
- La recherche ne va pas par numéro d'écriture, comme la page de liste.
- La liste ne dit ni la taille ni la date d'une pièce : le contrat ne les donne pas.
- Fermer le navigateur pendant un envoi interrompt le fichier en cours ; le joindre de nouveau est sans danger.

## Fichiers

`frontend/src/lib/features/journal-entries/` (quatre composants et un client neufs, `journal-entries.types.ts`,
`JournalEntryForm.svelte`) ; `features/reports/entry-documents.ts`, `reports.types.ts` ;
`routes/(app)/journal-entries/+page.svelte`, `[id]/+page.svelte` ; `routes/(app)/settings/fiscal-years/+page.svelte` ;
`shared/i18n-keys.test.ts` ; les quatre catalogues ; trois chapitres du manuel
utilisateur, un du manuel d'administration ; une spec E2E neuve, une complétée ; les tests nommés.

*Croisement* avec la 0.29.1 : la 114-6 (page d'une écriture) et les 114-3 à 114-6 (`sitesTotal`). Garder les deux côtés, et
recompter.

## Notes de version

**Joindre des pièces à une écriture.** La page d'une écriture réunit ses pièces justificatives : les factures que Kesh
connaît déjà, et les fichiers que vous y joignez, de tout type, jusqu'à 10 Mio. Les pièces dont l'écriture a disparu
restent à rattacher, depuis la liste des écritures.

## Dev Agent Record

**État au 2026-12-26 : terminée.** Sur l'arbre qui réunit 41-4a et les correctifs des revues P1 et P2 :

- gate front complet : `check` (0 erreur), `lint-i18n-ownership`, `test:unit` (614 fichiers, 11036 tests, tous verts), `build` ;
- `cargo nextest run -p kesh-i18n` : 45 verts ; `-p kesh-api -E 'binary(textes_coherents)'` : 79 verts ;
- E2E, contre le serveur : les neuf specs de la fiche, 62 verts, 6 ignorés (déjà ignorés dans `journal-entries.spec.ts`),
  1 rouge : la spec neuve attendait un seul résultat d'une recherche qui rend les écritures portant l'un des mots.
  Assertion corrigée, spec neuve rejouée seule : 6 verts. Le gate ci et l'E2E complet restent à la fin de l'epic ;
- largeurs et captures en français, allemand et italien : 22 scénarios verts par langue, 25 captures chacune, à 1280 px,
  thème clair ; aucun débordement ;
- mutations, chacune posée seule, toutes rouges : M1 à M23 (vingt-six avec M6b, M12b et M19b), rejouées sur l'arbre
  final ; trente pour les correctifs de P1 et de P2.

Constaté sans y toucher, antérieur à la story : la page d'une écriture garde en allemand et en italien des libellés français
en dur (« Écriture n° », « Date », « Compte », « Retour ») ; la visionneuse des Rapports, ouverte avant l'arrivée du
catalogue, garde son titre français jusqu'à sa fermeture.

Totaux relevés par les gardes : `sitesTotal` 5736 → **5801** ; candidates des libellés 261 → **264**, `conforme` 235 →
**238** ; `Notice` : trois fichiers de plus, quatre emplois. 55 clés neuves par langue.

Prémisses de la fiche relues au code : aucune fausse. Écarts à la fiche :

- un fichier de plus, `features/journal-entries/entry-pieces.ts` : classement des refus, contrôle d'un fichier, origine
  d'une pièce, partagés par le bloc, le bandeau et les deux dialogues ;
- le libellé de l'ancienne écriture est entre guillemets, non en italique : l'italique demanderait d'assembler la phrase ;
- au rattachement, la recherche se lance à l'ouverture, puis par un bouton *Rechercher*, non à chaque frappe.

Fichiers de plus par les revues : `shared/utils/isolate-name.ts` et son test, `PieceWarning.svelte`.

## Change Log

- **2026-12-25** — Fiche rédigée.
- **2026-12-25** — Validation P1, complète : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 10 LOW. Corrigés : les gardes d'inventaire de
  l'interface, une phrase fausse du manuel d'administration, un tableau des réponses du serveur, les tests manquants, et
  neuf LOW. Écarté : le dixième, la phrase d'avertissement restant bien en attente de la réponse du mainteneur.
- **2026-12-25** — Validation P2, complète : 0/0/1/7, tous corrigés. Le MEDIUM : *Voir* une pièce disparue demandait une
  relecture que l'aperçu existant ne peut pas déclencher ; elle est retirée.
- **2026-12-25** — Validation P3, ciblée sur la remédiation : 0/0/0/3, les trois LOW corrigés. Validation terminée :
  0/0/4/10, 0/0/1/7, 0/0/0/3.
- **2026-12-25, version 4 acceptée par le mainteneur** — la phrase d'avertissement n'est plus optionnelle (AC7) ; *Effacer*
  refusé est désactivé avec sa raison, au lieu d'être absent (AC6) ; Consultation ne voit ni bouton ni phrase ; tableau des
  gels et glossaire au manuel ; mutations M21 à M23. Passe ciblée P4 sur ces changements : 0/0/0/8 sur l'ensemble des
  fiches, corrigés ; ici, la cause passée en paramètre. **Validation terminée.**
- **2026-12-26** — Développement, première étape : écran, textes, manuel, Vitest (Dev Agent Record). E2E, largeurs et
  captures après la fusion de 41-4a.
- **2026-12-26** — Revue de code P1, complète : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW. Corrigés : le MEDIUM (trois tests
  manquants) et sept LOW. Réfuté : L-7, la majuscule après les deux-points, qui est l'usage des quatre catalogues avec la
  même cause (`journal-entries-form-vat-frozen`, `vat-recoding-check-refused`). Ajouté au manuel et au lexique : une
  facture redevenue brouillon laisse aussi des pièces à rattacher.
- **2026-12-26** — 41-4a fusionnée (tête `80cec0efa`) ; une seule paire de lignes au glossaire, catalogues réunis.
- **2026-12-26** — Revue de code P2, ciblée sur les correctifs de P1 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 9 LOW, tous corrigés,
  sauf le focus d'un *Télécharger* que le navigateur retirerait à un bouton désactivé, laissé (P2-1, « au moins » la branche
  d'erreur). L'avertissement à garder est désormais un avis dans le bloc ou le bandeau (`PieceWarning.svelte`), jusqu'à
  *Fermer* ; `notify.ts` redevient celui de l'epic.
- **2026-12-26** — E2E, largeurs et captures ; fiche et registre de 41-4a réunis.
- **2026-12-26** — Revue de code P3, ciblée sur la remédiation de P2 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW, renvoyés à la
  41-6. **Revue terminée** : P1 0/0/1/8, P2 0/0/0/9, P3 0/0/0/6. Statut `done`.
- **2026-12-27** — Relecture d'intégration de l'epic (0/0/1/8), puis passe ciblée (0/0/0/5). *Rattacher* lit les deux verdicts de
  l'écriture choisie et dit avant l'envoi, avec la cause, que la pièce ne pourra pas être effacée ; sous un gel complet, la raison
  se dit dès le choix, sur la ligne, qui reprend le focus. Dans le nom d'une pièce (41-4a), `/` et `\` deviennent `_` ; un nom fait
  de séparateurs et de points seuls devient `piece.<ext>`.
