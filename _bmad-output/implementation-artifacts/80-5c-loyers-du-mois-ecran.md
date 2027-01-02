# Story 80-5c : les loyers du mois, écran

Status: done (close le 2026-12-27 : gate-ci 10391/0, E2E 938 passés et les sept KF-029, tête 70ac6b0d9 ; développée le 2026-12-27 ; née le 2026-12-26 de la coupe de la 80-5b ; validation terminée le même jour, boucle neuve de la décision D11 comprise ; développement après les 80-5b, 80-4c-bis et 80-6, lot A)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `story/80-4-fiches` à `3caae68d2`, sous le nom de
80-5b, puis **coupée le même jour** sur décision du Project Lead : le serveur du PDF réuni est à la **80-5b**, l'écran, les
gestes, le brouillon et le manuel utilisateur sont ici. La coupe ne change aucune règle ; le tableau des anciens numéros
est au Change Log. Sources : le fichier d'epic (§ 80-5c), les contrats des fiches 80-5a (AC-9 à AC-18), 80-5a-bis (AC-1 à
AC-3) et 80-5b (AC-1 à AC-3), les fiches 80-4c et 80-4c-bis, la charte d'interface, le code relu à cette tête. Ces serveurs
ne sont pas livrés : leurs noms sont repris des fiches et se recontrôlent au T0.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte après l'epic).
Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire jusqu'au tag).
Branche : `story/80-5c-loyers-du-mois-ecran`, partie de `epic/80-baux-loyers` après les 80-5b, 80-4c-bis et 80-6 (lot A).
**Aucune migration, aucun code serveur.** Dépend de : 80-5b (donc 80-5a-bis), 80-4c-bis (donc 80-4c), 80-6 (lot A, le menu).
Bloque : la publication du lot.

## Ce qui est déjà décidé

Les numéros sont ceux d'avant la coupe ; D6 (un PDF émis est figé) est à la 80-5b.

- **D1 — L'aperçu avant toute écriture** : l'utilisateur voit les baux concernés **et leurs montants**, avec
  le total du mois, avant de préparer et avant de valider, « afin de savoir ce que l'on valide et d'avoir un contrôle »
  (Project Lead, 2026-12-26). Une adresse incomplète est signalée.
- **D2 — Préparer crée des brouillons** ; valider est un second geste, en lot, qui ne prend que des factures de loyer.
- **D3 — Un seul PDF, avec toutes les factures imprimables ; les autres sont nommées à l'écran** (Project Lead,
  2026-12-26 ; règle à la 80-5b, D3). L'utilisateur ne peut pas croire complet un fichier qui ne l'est pas.
- **D4 — Aucun courrier, aucun envoi du lot par e-mail** dans cet epic.
- **D5 — Sur un brouillon né du lot, seuls la désignation et le prix des lignes se modifient** ; une ligne sans code TVA
  peut en recevoir un. L'écran éteint le reste et dit pourquoi (point L5 de la validation de la 80-5a, porté par l'epic).
- **D7 — Une aide au petit bailleur** : une phrase par choix, un rôle ne voit pas ce qu'il ne peut pas faire, 50 lignes
  par page, un seul thème, clair.
- **D8 — L'écran s'ouvre sur le mois courant** (Project Lead, 2026-12-26).
- **D9 — Une facture n'appartient qu'à un mois : celui où sa période commence** (règle et motif à la 80-5b, D9). C'est ce
  mois, et lui seul, qui la compte et la valide ici. Ailleurs, elle se voit pour information.
- **D10 — L'écran s'appelle « Loyers du mois »**, comme son entrée dans le menu « Loyers et baux » (80-6). Ni l'écran, ni
  le brouillon, ni le manuel ne disent « lot » ; cette fiche et le code, si.
- **D11 — Un loyer peut-être déjà facturé à la main reste signalé jusqu'à sa validation, et ne se valide pas avec les
  autres** (Project Lead, 2026-12-26). L'écran ne l'envoie pas et ne le compte pas dans ce qu'il va valider ; le serveur
  l'écarte aussi (80-5a-bis, D7). Il se valide depuis sa facture, **où la même remarque s'affiche**. *Motif : le total du mois ne révèle pas un loyer facturé
  deux fois.*

## Story

En tant que petit bailleur,
je veux choisir un mois, voir quels loyers sont à facturer, préparer et valider ces factures ensemble, puis les imprimer
en un fichier,
afin de faire les factures de loyer de ce mois en quelques clics, sans en oublier ni en doubler une.

## État des lieux (relu au code le 2026-12-26)

- **Routes du lot** (fiches) : `POST /api/v1/leases/invoices/prepare` ; `GET /api/v1/leases/invoices?month=` ;
  `POST /api/v1/leases/invoices/validate` ; le sommaire et le fichier du PDF (80-5b, AC-1). L'état porte `netAmount`, `invoice.totalNet` et
  `tenantAddressIncomplete` (80-5a-bis, AC-1) ; il n'annonce pas les autres refus à venir.
- **Sommes à l'écran** : `big.js`, déjà importé par `lease-helpers.ts` ; aucune somme en virgule flottante.
- **Client HTTP** — `frontend/src/lib/shared/utils/api-client.ts` : `getBlob` est un `GET` seul ;
  `LONG_OPERATION_TIMEOUT_MS`. `download.ts` : `triggerDownload`, `parseContentDispositionFilename`.
- **Patron des libellés d'un lot** : `frontend/src/lib/features/reminders/reminder-error-label.ts`.
- **Brouillon de facture** — `frontend/src/lib/components/invoices/InvoiceForm.svelte` : contact, date, échéance,
  conditions, autoliquidation, projet, quantité, taux, compte, actions de ligne (monter, descendre, supprimer), trois
  boutons d'ajout, tous actifs sur tout brouillon. `invoices.types.ts` ne connaît pas les champs du bail.
  `invoice-lines.ts`, `ligneDepuisReponse` : `_codeSource: 'read'` marque un code lu du serveur.
- **Avertissements** — `frontend/src/lib/features/invoices/invoice-warnings.ts`, `texteDAvertissement(w, ctx)` : dit
  déjà tous ceux d'une facture, `VAT_DOCUMENT_NOT_CODED` par raison ; un code inconnu s'y affiche tel quel, sans parler
  de refus.
- **Jour de Zurich à l'écran** — `todayInZurich` (`$lib/shared/utils/local-date`), le pendant de l'horloge du serveur.
- **Mois** : aucun champ de choix d'un mois dans `frontend/src` (`type="month"` : aucun résultat).

## Modules touchés (règle de splitting préventif)

**Trois** : `frontend/…/leases`, `frontend/…/invoices` (avec `lib/components/invoices/`), `kesh-i18n`. La remarque sur la
facture (AC-15) relit l'état du mois par la lecture du domaine des baux : aucun champ, aucune route, aucun module de plus.
L'entrée du menu est une ligne du cadre (`routes/(app)/+layout.svelte`), que l'epic ne compte pas comme un module.

## Critères d'acceptation

Les noms de clés, de codes, de `data-testid` et de fonctions sont des propositions ; un nom changé se change partout.

### L'écran du mois

1. **AC-1 — Accès et adresse.** `/leases/invoices?month=AAAA-MM`, ouvert par l'entrée **« Loyers du mois »**
   (`nav-leases-month`) du menu « Loyers et baux », entre *Baux* et *Immeubles*, montrée à tout rôle. Le titre de la page
   est le même texte, dans les quatre langues. Ni bouton dans la liste des baux, ni lien de retour. Sans `month`, ou
   illisible, le mois est le **mois courant** (D8), par `todayInZurich` ; le serveur reste seul juge des mois admis.
2. **AC-2 — Choix du mois** : « Mois précédent », le mois en toutes lettres, « Mois suivant » (`month-prev`,
   `month-label`, `month-next`). « Mois suivant » s'éteint au mois qui suit le mois courant, avec la raison en bulle.
   **Toute bulle d'un bouton éteint de cet écran** (ici, AC-4, AC-8, AC-13) suit le patron de la 80-4c, AC-4 : une enveloppe
   `<span>` porte la bulle, à la souris et au clavier. Un
   mois hors bornes venu de l'adresse affiche le refus du serveur (`LEASE_MONTH_NOT_ALLOWED`) et un lien vers le mois
   courant. Changer de mois retire le compte rendu.
3. **AC-3 — L'aperçu est l'état du mois** : tableau *Locataire* (lien vers le bail), *Immeuble*, *Objet*, *Période*,
   *Montant net*, *État*, *Facture* (lien : numéro, ou « Brouillon »). 50 lignes par page, découpées à l'écran, la page
   dans l'adresse (`offset`) ; changer de mois la remet à zéro. **Ordre** : celui du serveur, par bail (80-5a-bis, AC-1).
   Le PDF suit l'ordre des factures, qui est le même quand tout le mois a été préparé en une fois. Une fonction pure,
   `etatDeLigne(bail, mois)`, rend l'état :

   | Cas | Libellé | Ligne |
   |---|---|---|
   | `due`, sans facture | À préparer | du mois |
   | facture dont `periodStart` est dans le mois : `draft`, `validated`, `cancelled` | Brouillon, Validée, Annulée | du mois |
   | facture commencée **avant** le mois | le même état, et « Dans les factures de { mois } », lien vers ce mois | pour information |
   | non `due`, sans facture, `periodStart` connu | Non facturé depuis le { date }, lien vers le mois où la période commence | pour information |

   L'appartenance au mois (D9) se juge sur `invoice.periodStart`, jamais sur `due` : une facture reste de son mois même si
   les dates du bail ont changé depuis. Une ligne pour information ne compte dans aucun total, aucun nombre, aucun des
   trois gestes, et ne porte ni la pastille d'adresse, ni « Loyer peut-être déjà facturé ».

   Remarques en pastille, sur la même ligne : « Ordre permanent », « Adresse incomplète » (`tenantAddressIncomplete`),
   **« Loyer peut-être déjà facturé »** (`otherInvoices` non vide, D11, avec un lien par facture, son numéro ou « Brouillon » ; sur une ligne du
   mois « À préparer » ou « Brouillon », jusqu'à la validation, rechargement compris ; elle disparaît si l'autre facture
   est annulée ou supprimée), « Bail archivé », « Code TVA à revoir » (texte de `vatCodeIssueText`, réemployé). Vide :
   « Aucun loyer pour ce mois. ».

   **Le montant** est celui du serveur, jamais refait à l'écran : `netAmount` pour « À préparer », `invoice.totalNet` pour
   « Brouillon » et « Validée » du mois. « Annulée », toute ligne pour information et un montant nul (`null`) affichent
   « — ». Une ligne « À préparer » sans montant (régime des charges non servi, que la fiche de bail refuse déjà) ne compte
   **ni dans la somme, ni dans aucun nombre**, celui de *Préparer* compris : nombre et somme portent sur les mêmes lignes.

   **Le total du mois** (`month-total`), au pied du tableau, toutes pages comprises : une ligne par état, *À préparer*,
   *Brouillon*, *Validée*, avec son nombre et sa somme, puis le total. **Tout montant affiché y compte, et lui seul** :
   on peut le refaire en additionnant la colonne, et les totaux de mois successifs s'additionnent. Une fonction pure,
   `totauxDuMois(lignes)`, l'établit en `Big` sur les chaînes du serveur, sans passer par un `Number` ; l'écran a toutes
   les lignes, l'API n'en demande pas plus. **Sous le total**, une phrase (`month-total-note`) dit ce qu'il compte :
   montants hors TVA, sans les factures annulées ; « À préparer » compte aussi un loyer que Kesh ne pourra pas préparer,
   et un loyer déjà facturé à la main **tant qu'il n'est pas préparé** ; le préparer crée une seconde facture, en
   brouillon (80-5a, D16), comptée sous « Brouillon » et signalée. La facture faite à la main n'y figure pas.
4. **AC-4 — Année TVA non réglée** (`vatYearNotSet`) : avis en tête, avec un lien vers les paramètres TVA, et *Préparer*
   éteint avec la raison en bulle.
5. **AC-5 — Rien ne s'écrit avant un clic** : ouvrir l'écran ou changer de mois n'envoie que le `GET` de l'état ; ni le
   sommaire ni le fichier du PDF, qui figent des factures, ne se demandent d'office.

### Les trois gestes

6. **AC-6 — Un seul bouton plein**, celui de l'étape où l'on est : *Préparer* tant que son nombre (AC-3) n'est pas nul, sinon
   *Valider* tant qu'il reste un brouillon **à envoyer**, sinon *Télécharger le PDF*. L'étape se lit dans l'état du mois
   seul : un loyer ou un brouillon refusé la retient, et la page ne mémorise aucun refus. Un brouillon « Loyer peut-être
   déjà facturé » n'est jamais à envoyer. Les autres boutons, s'ils ont un objet, sont en contour et actifs, hors d'un envoi
   (AC-7) : un loyer refusé n'empêche donc ni de valider, ni de télécharger. Une phrase sous les boutons dit ce que fait
   l'étape. Consultation ne voit ni *Préparer* ni *Valider* ; elle voit le PDF, comme elle télécharge déjà celui
   d'une facture.
7. **AC-7 — Préparer** (`month-prepare`, « Préparer { $count } factures ») : sans confirmation, les factures sont des
   brouillons. Pendant tout envoi, préparation, validation ou PDF, les trois boutons, « Mois précédent » et « Mois
   suivant » sont éteints, et l'action dit ce qui se passe (« Préparation… »). Si l'on quitte quand même le mois par le
   navigateur, la réponse tardive ne s'affiche pas sous un autre mois. Ensuite, l'état du mois se relit et le compte
   rendu s'affiche.
8. **AC-8 — Valider** (`month-validate`, « Valider { $count } brouillons ») : porte sur les brouillons **du mois** (D9),
   toutes pages comprises, **sauf ceux qui portent « Loyer peut-être déjà facturé »** (D11), 500 au plus par clic,
   chacun avec la **version affichée** (80-5a-bis, AC-2). **Confirmation** en question, avec le nombre, le total net des
   brouillons **envoyés** (`totauxDuMois`, sur eux seuls) et la conséquence : chaque facture reçoit un numéro et entre
   dans les comptes. Le bouton et la confirmation ne comptent que ce qui part ; la confirmation **nomme** les brouillons
   laissés de côté (`validate-aside`). S'il ne reste qu'eux, *Valider* est éteint et dit « Aucun brouillon à valider
   ensemble » (`validate-none`), avec la raison en bulle (`validate-only-aside`). Un brouillon changé depuis l'affichage revient sous *Refusées* ; l'état relu montre son
   montant neuf, et l'on revalide en l'ayant vu.
9. **AC-9 — Issue inconnue** (réseau coupé, délai dépassé, 5xx global) : aucun rejeu automatique ; l'écran relit l'état du
   mois et dit que l'opération a pu aboutir en partie et peut se relancer sans doubler une facture. Si cette relecture échoue
   aussi, l'avis le dit (`unknown-not-reread`) et n'annonce aucun « état actuel ». Délai
   `LONG_OPERATION_TIMEOUT_MS`, `retry: false`.

### Le compte rendu

10. **AC-10 — Bail par bail** (`month-report`, `role="status"`) : le nombre de réussites, puis, seulement s'ils ont un
    contenu, *Refusées*, *Laissés de côté* (les brouillons nommés à la confirmation, que l'écran n'a pas envoyés, **et** ceux que le
    serveur a rendus sous `LEASE_INVOICE_SET_ASIDE`, une autre facture étant née depuis l'affichage),
    *À contrôler* (avertissements), *Déjà facturés* (`LEASE_PERIOD_ALREADY_INVOICED`), *Pas de facture ce mois*
    (`notDue`, avec la prochaine période). Chaque ligne nomme le locataire et l'objet, pris dans l'état du mois, et mène
    où l'on corrige : le bail, la facture, le contact ou les paramètres TVA. *Déjà facturés* et *Laissés de côté* ne
    sont pas des erreurs, ni par le ton ni par la place. Un bail absent de l'état relu se nomme par son numéro. Le
    compte rendu vit sur la page : un rechargement l'efface, l'état du mois reste.
11. **AC-11 — Dire chaque refus, et chaque avertissement.**
    - *Un refus* passe par une seule fonction (`lease-batch-labels.ts`, patron de `reminder-error-label.ts`), dans cet
      ordre : la **table**, pour les codes propres au lot et ceux où une suite aide (§ *Textes*) ; sinon le **`message`
      du serveur**, déjà traduit dans la langue de l'écran, seul à distinguer des causes qui partagent un code
      (`INVALID_INPUT`) et à porter bornes et comptes (`PERIOD_LOCKED`, `ACCOUNT_FROZEN`…) ; sinon « Refusée ({ $code
      }) », jamais une ligne vide. Le guide de l'API liste à part les codes **sans message** : un test lit cette liste
      **depuis `docs/api-external.md`** et exige que chacun ait son libellé — la table ne se prouve pas par elle-même.
    - *Un avertissement* porte sur une facture **acceptée** : jamais « Refusée ». La table n'en connaît que deux,
      `LEASE_TENANT_ADDRESS_INCOMPLETE` et `LEASE_OTHER_INVOICE_IN_PERIOD` (avec un lien vers chaque facture de
      `invoiceIds`) ; **tous les autres passent par `texteDAvertissement`**, qui sert déjà la facture, avec son propre
      repli pour un code inconnu. Son contexte : la langue de l'interface ; ni pays ni codes, que l'état du mois ne porte
      pas. Le texte dit alors « — » pour le pays et « #12 » pour un code proposé : repli assumé, la ligne mène à la
      facture.
12. **AC-12 — Client coché** : une réussite de validation dont `contactMarkedClient` est vrai le dit.

### Le PDF, à l'écran

13. **AC-13 — L'écran dit ce qui manque.** *Avant le clic*, sous le bouton : les absentes du mois (D9) déjà connues
    (ordre permanent, adresse incomplète) et, s'il en reste, le nombre de brouillons du mois **à valider** qui n'y seront
    pas (`pdf-drafts`). Un brouillon « Loyer peut-être déjà facturé » a sa propre phrase, qui ne dit jamais de le valider
    (`pdf-aside`). Aucun de ces deux nombres ne compte le brouillon d'un bail à ordre permanent : validé, il n'y
    figurerait pas davantage, et `pdf-absent-standing` le nomme déjà. *Au clic* : l'écran lit d'abord le sommaire, dont
    les absentes, avec leur cause, remplacent les absentes **validées** de cette liste ; ce qu'elle dit des brouillons
    reste, sauf d'un brouillon que le sommaire nomme, imprimé ou absent : il a été validé ailleurs depuis. **Puis** il demande le fichier. Chaque absente mène où
    l'on corrige : au contact si l'état du mois porte `tenantAddressIncomplete` pour ce bail (`leaseId`), à la facture
    sinon ; son numéro reste dans tous les cas un lien vers la facture, puisque c'est de là qu'elle se télécharge une
    fois corrigée. Le locataire et l'objet se lisent dans le même état. Les deux lectures portent `LONG_OPERATION_TIMEOUT_MS` et
    `retry: false`, comme l'AC-9 : le premier sommaire rend et fige tout le mois. Si `complete` est faux, un avis
    (`month-pdf-incomplete`, `role="alert"`) dit « Fichier incomplet. Factures imprimées : { included } sur { total
    }. », et qu'il faut corriger les absentes, puis télécharger chacune **depuis sa fiche** : reprendre le mois entier
    réimprimerait des factures déjà envoyées. Il reste affiché jusqu'au téléchargement suivant ou au changement de mois. `total` compte les imprimables et les
    `notPrintable`, sans les ordres permanents, dont l'absence est voulue. **Aucune facture imprimable** : pas de
    fichier ; l'écran s'arrête au sommaire et le dit, avec la liste. Le bouton est éteint, avec la raison, quand l'état du
    mois suffit à le savoir : rien n'est validé (`pdf-none`), ou tout ce qui l'est manquerait (`pdf-none-printable`). **Plus de 500 factures** : l'écran affiche le refus du serveur (80-5b, AC-3), qui dit de
    télécharger chaque facture depuis sa fiche. **Le sommaire ou le
    fichier en échec** : pas de fichier ; l'erreur prend la place de l'avis d'incomplet, et la liste des absentes d'un
    sommaire réussi reste à l'écran. Champs, noms de
    fichier et refus : 80-5b, AC-1 à AC-3, non recopiés ici.

### Le brouillon né du lot

14. **AC-14 — Ce qui s'éteint** dans `InvoiceForm` quand `leaseId` n'est pas nul : contact, date, échéance, conditions,
    autoliquidation et projet, quantité, taux et compte de chaque ligne sont désactivés ; *Monter*, *Descendre*,
    *Supprimer* et les trois boutons d'ajout **ne s'affichent pas**. Restent ouverts : la désignation, le prix unitaire,
    et le code TVA **d'une ligne enregistrée sans code**, qui se propose et se change jusqu'à l'enregistrement. Le code
    TVA d'une ligne **enregistrée avec un code** est désactivé, et « Appliquer » d'un code proposé
    (`invoice-line-vat-proposal-apply-{i}`) ne s'y affiche pas ; « Revenir à la proposition » de l'autoliquidation
    (`invoice-reverse-charge-reset`) ne s'affiche pas non plus. Une fonction
    pure (`champsVerrouilles(invoice, ligne)`) le dit ; elle vaut aussi après *Recharger* sur un conflit de version.
15. **AC-15 — Et l'écran dit pourquoi** (`invoice-lease-note`) : une phrase en tête, avec un lien vers le bail, dans un
    nouvel onglet (`LeaseLink`) ; elle
    dit aussi que le brouillon ne suit pas la fiche, et qu'un administrateur peut le supprimer pour le refaire.
    Enregistrer sans rien changer réussit. `LEASE_INVOICE_FIELD_LOCKED`, s'il arrive quand même, s'affiche dans l'avis
    existant. Un brouillon ordinaire est inchangé, au balisage près.

    **« Loyer peut-être déjà facturé » suit le brouillon jusque sur sa facture** (D11), seul endroit où il se valide :
    `invoice-lease-other-invoice`, avec un lien par facture, **sur la page et dans la fenêtre de validation existante**. Le
    lien se suit à chargement complet : il reste sur la même route, et la page ne lit sa facture qu'au montage. La
    page lit `GET /api/v1/leases/invoices?month=`, au mois de `leasePeriodStart`, y prend la ligne dont `invoice.id` est
    cette facture, et relit à l'ouverture de la fenêtre. Seulement pour un brouillon de loyer. La remarque **ne bloque
    rien** : la fenêtre s'ouvre sans attendre, *Valider* reste actif. **Lecture en échec**, et aucune remarque affichée : une
    phrase aux deux mêmes endroits, `invoice-lease-other-unknown`, dit que Kesh n'a pas pu vérifier. Elle ne s'ajoute
    jamais à la remarque : celle-ci, déjà affichée, reste seule. Une lecture réussie efface la phrase. Pendant la lecture,
    rien ne s'affiche : une validation confirmée avant sa fin part sans la remarque ni la phrase, ce qui est assumé.
16. **AC-16 — Types** : `InvoiceResponse` gagne `leaseId`, `leaseKind`, `leasePeriodStart`, `leasePeriodEnd`, et la ligne
    `leaseNature`.

### Textes, manuel

17. **AC-17 — Textes** : quatre locales, aucune chaîne en dur ; les deux refus du PDF ont leur texte au serveur (80-5b, AC-6).
    **`leases-due-help`**, sur la fiche de bail, dit encore « les factures du lot » (« batch », « lotto ») : elle se
    récrit, quatre catalogues et repli de `LeaseForm.svelte` ; `grep` des autres textes d'écran des baux.
18. **AC-18 — Manuel de l'utilisateur** : tâche T5 ; R1955 dit encore que le compte rendu demande de régler l'année TVA. Par
    l'écran, ce compte rendu n'arrive pas : *Préparer* est éteint et l'avis en tête le demande (AC-4). Elle se récrit.
19. **AC-19 — Accessibilité** : `axe` sans violation sur l'écran du mois, avec son compte rendu et sa fenêtre, et sur le
    brouillon verrouillé, hors du tableau des lignes (#2047, #1935, antérieurs) ; le résultat d'un geste est annoncé ; tout se fait au clavier. Après
    *Préparer* et *Valider*, le focus, s'il est perdu, va au titre du compte rendu.

## Textes (fr-CH, de-CH, it-CH, en-CH)

**Écran** (préfixe `leases-month-`) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `title` | Loyers du mois | Mietzinse des Monats | Pigioni del mese | Rents of the month |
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
| `state-missed` | Non facturé depuis le { $date } | Nicht verrechnet seit { $date } | Non fatturata dal { $date } | Not invoiced since { $date } |
| `state-other-month` | Dans les factures de { $month } | In den Rechnungen von { $month } | Nelle fatture di { $month } | In the invoices for { $month } |
| `badge-address` | Adresse incomplète | Adresse unvollständig | Indirizzo incompleto | Incomplete address |
| `badge-other-invoice` | Loyer peut-être déjà facturé : { $reference } | Mietzins vielleicht schon verrechnet: { $reference } | Pigione forse già fatturata: { $reference } | Rent possibly already invoiced: { $reference } |
| `badge-archived` | Bail archivé | Mietvertrag archiviert | Contratto archiviato | Archived lease |
| `vat-year` | L’année TVA de ce mois n’est pas réglée : réglez-la, puis préparez les factures. | Das MWST-Jahr dieses Monats ist nicht eingestellt: Stellen Sie es ein und bereiten Sie dann die Rechnungen vor. | L’anno IVA di questo mese non è impostato: impostatelo, poi preparate le fatture. | The VAT year of this month is not set: set it, then prepare the invoices. |
| `vat-year-link` | Ouvrir les paramètres TVA | MWST-Einstellungen öffnen | Aprire le impostazioni IVA | Open the VAT settings |
| `prepare-one` / `-other` | Préparer { $count } facture / factures | { $count } Rechnung / Rechnungen vorbereiten | Preparare { $count } fattura / fatture | Prepare { $count } invoice / invoices |
| `prepare-help` | Kesh crée des brouillons. Rien n’entre dans les comptes avant la validation. | Kesh erstellt Entwürfe. Vor der Validierung wird nichts verbucht. | Kesh crea delle bozze. Nulla entra nella contabilità prima della convalida. | Kesh creates drafts. Nothing enters the books before validation. |
| `preparing` | Préparation… | Wird vorbereitet… | Preparazione… | Preparing… |
| `validate-one` / `-other` | Valider { $count } brouillon / brouillons | { $count } Entwurf / Entwürfe validieren | Convalidare { $count } bozza / bozze | Validate { $count } draft / drafts |
| `validate-none` | Aucun brouillon à valider ensemble | Kein Entwurf gemeinsam zu validieren | Nessuna bozza da convalidare insieme | No draft to validate together |
| `validate-help` | Contrôlez les brouillons, puis validez-les ensemble. | Prüfen Sie die Entwürfe und validieren Sie sie dann gemeinsam. | Controllate le bozze, poi convalidatele insieme. | Check the drafts, then validate them together. |
| `validate-title-one` / `-other` | Valider { $count } facture de loyer ? / factures de loyer ? | { $count } Mietzinsrechnung / Mietzinsrechnungen validieren? | Convalidare { $count } fattura / fatture di pigione? | Validate { $count } rent invoice? / rent invoices? |
| `validate-body` | Total net : CHF { $amount }. Chaque facture reçoit un numéro et entre dans les comptes. | Nettototal: CHF { $amount }. Jede Rechnung erhält eine Nummer und wird verbucht. | Totale netto: CHF { $amount }. Ogni fattura riceve un numero ed entra nella contabilità. | Net total: CHF { $amount }. Each invoice gets a number and enters the books. |
| `validate-aside` | Laissé de côté, loyer peut-être déjà facturé : { $list }. À valider depuis la facture, si c’est dû. | Nicht dabei, Mietzins vielleicht schon verrechnet: { $list }. Auf der Rechnung zu validieren, wenn er geschuldet ist. | Lasciata da parte, pigione forse già fatturata: { $list }. Da convalidare dalla fattura, se è dovuta. | Left aside, rent possibly already invoiced: { $list }. To be validated from the invoice, if it is due. |
| `validate-only-aside` | Les loyers restants sont peut-être déjà facturés : contrôlez-les, puis validez ceux qui sont dus depuis leur facture. | Die übrigen Mietzinse sind vielleicht schon verrechnet: Prüfen Sie sie und validieren Sie die geschuldeten auf ihrer Rechnung. | Le pigioni rimanenti sono forse già fatturate: controllatele, poi convalidate quelle dovute dalla loro fattura. | The remaining rents may already be invoiced: check them, then validate those that are due from their invoice. |
| `validate-submit` | Valider les factures | Rechnungen validieren | Convalidare le fatture | Validate the invoices |
| `validating` | Validation… | Wird validiert… | Convalida… | Validating… |
| `pdf` | Télécharger le PDF du mois | PDF des Monats herunterladen | Scaricare il PDF del mese | Download the PDF of the month |
| `total` | Total du mois | Total des Monats | Totale del mese | Total for the month |
| `total-note` | Montants hors TVA, sans les factures annulées. « À préparer » compte aussi un loyer que Kesh ne pourra pas préparer, et un loyer déjà facturé à la main tant qu’il n’est pas préparé ; le préparer crée une seconde facture, en brouillon. | Beträge ohne MWST, ohne stornierte Rechnungen. «Vorzubereiten» zählt auch einen Mietzins mit, den Kesh nicht vorbereiten kann, und einen bereits von Hand verrechneten Mietzins, solange er nicht vorbereitet ist; bereiten Sie ihn vor, entsteht eine zweite Rechnung als Entwurf. | Importi IVA esclusa, senza le fatture annullate. «Da preparare» comprende anche una pigione che Kesh non potrà preparare, e una pigione già fatturata a mano finché non è preparata; prepararla crea una seconda fattura, in bozza. | Amounts excluding VAT, without cancelled invoices. "To prepare" also counts a rent that Kesh will not be able to prepare, and a rent already invoiced by hand until it is prepared; preparing it creates a second invoice, as a draft. |
| `pdf-help` | Un seul fichier, à imprimer : une facture après l’autre. Imprimez en recto. | Eine einzige Datei zum Drucken: eine Rechnung nach der anderen. Drucken Sie einseitig. | Un solo file da stampare: una fattura dopo l’altra. Stampate solo sul fronte. | A single file to print: one invoice after another. Print single-sided. |
| `pdf-loading` | Assemblage… | Wird zusammengestellt… | Assemblaggio… | Assembling… |
| `pdf-none` | Aucune facture validée à imprimer pour ce mois. | Keine validierte Rechnung zum Drucken für diesen Monat. | Nessuna fattura convalidata da stampare per questo mese. | No validated invoice to print for this month. |
| `pdf-none-printable` | Aucune facture validée ne peut s’imprimer : voyez la cause de chacune sous les boutons. | Keine validierte Rechnung lässt sich drucken: Die Ursache steht für jede unter den Schaltflächen. | Nessuna fattura convalidata può essere stampata: la causa di ciascuna è indicata sotto i pulsanti. | No validated invoice can be printed: see the cause of each one below the buttons. |
| `pdf-absent` | Absentes du PDF : | Nicht im PDF: | Assenti dal PDF: | Not in the PDF: |
| `pdf-absent-standing` | { $tenant }, { $unit } : paie par ordre permanent. | { $tenant }, { $unit }: zahlt per Dauerauftrag. | { $tenant }, { $unit }: paga con ordine permanente. | { $tenant }, { $unit }: pays by standing order. |
| `pdf-absent-address` | { $tenant }, { $unit } : adresse incomplète. Complétez le contact. | { $tenant }, { $unit }: Adresse unvollständig. Ergänzen Sie den Kontakt. | { $tenant }, { $unit }: indirizzo incompleto. Completate il contatto. | { $tenant }, { $unit }: incomplete address. Complete the contact. |
| `pdf-absent-cause` | Facture { $number }, { $tenant } : { $cause } | Rechnung { $number }, { $tenant }: { $cause } | Fattura { $number }, { $tenant }: { $cause } | Invoice { $number }, { $tenant }: { $cause } |
| `pdf-drafts-one` / `-other` | { $count } brouillon n’y figure pas : validez-le d’abord. / { $count } brouillons n’y figurent pas : validez-les d’abord. | { $count } Entwurf fehlt darin: Validieren Sie ihn zuerst. / { $count } Entwürfe fehlen darin: Validieren Sie sie zuerst. | { $count } bozza non vi figura: convalidatela prima. / { $count } bozze non vi figurano: convalidatele prima. | { $count } draft is not included: validate it first. / { $count } drafts are not included: validate them first. |
| `pdf-aside-one` / `-other` | { $count } brouillon laissé de côté n’y figure pas : contrôlez d’abord l’autre facture. / { $count } brouillons laissés de côté n’y figurent pas : contrôlez d’abord les autres factures. | { $count } zurückgestellter Entwurf fehlt darin: Prüfen Sie zuerst die andere Rechnung. / { $count } zurückgestellte Entwürfe fehlen darin: Prüfen Sie zuerst die anderen Rechnungen. | { $count } bozza lasciata da parte non vi figura: controllate prima l’altra fattura. / { $count } bozze lasciate da parte non vi figurano: controllate prima le altre fatture. | { $count } draft left aside is not included: check the other invoice first. / { $count } drafts left aside are not included: check the other invoices first. |
| `pdf-incomplete` | Fichier incomplet. Factures imprimées : { $included } sur { $total }. Corrigez les absentes, puis téléchargez chacune depuis sa fiche. | Datei unvollständig. Gedruckte Rechnungen: { $included } von { $total }. Korrigieren Sie die fehlenden Rechnungen und laden Sie dann jede auf ihrer Seite herunter. | File incompleto. Fatture stampate: { $included } su { $total }. Correggete quelle assenti, poi scaricate ognuna dalla sua scheda. | Incomplete file. Invoices printed: { $included } of { $total }. Correct the missing ones, then download each from its own page. |
| `pdf-nothing` | Aucun fichier : aucune facture de ce mois ne peut s’imprimer. | Keine Datei: Keine Rechnung dieses Monats lässt sich drucken. | Nessun file: nessuna fattura di questo mese può essere stampata. | No file: no invoice for this month can be printed. |
| `unknown` | L’opération a pu aboutir en partie. Voici l’état actuel du mois ; vous pouvez la relancer, aucune facture ne sera faite deux fois. | Der Vorgang wurde möglicherweise teilweise ausgeführt. Hier ist der aktuelle Stand des Monats; Sie können den Vorgang wiederholen, keine Rechnung wird doppelt erstellt. | L’operazione può essere riuscita in parte. Ecco lo stato attuale del mese; potete rilanciarla, nessuna fattura sarà fatta due volte. | The operation may have partly succeeded. Here is the current state of the month; you can run it again, no invoice will be made twice. |
| `unknown-not-reread` | L’opération a pu aboutir en partie, et l’état du mois n’a pas pu être relu. Cliquez sur « Réessayer » ; vous pourrez ensuite relancer l’opération, aucune facture ne sera faite deux fois. | Der Vorgang wurde möglicherweise teilweise ausgeführt, und der Stand des Monats konnte nicht neu geladen werden. Klicken Sie auf «Erneut versuchen»; danach können Sie den Vorgang wiederholen, keine Rechnung wird doppelt erstellt. | L’operazione può essere riuscita in parte e non è stato possibile rileggere lo stato del mese. Cliccate su «Riprova»; potrete poi rilanciare l’operazione, nessuna fattura sarà fatta due volte. | The operation may have partly succeeded, and the state of the month could not be read again. Click “Retry”; you can then run the operation again, no invoice will be made twice. |

**Compte rendu** (préfixe `leases-report-`) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `title` | Compte rendu | Ergebnis | Resoconto | Report |
| `prepared-one` / `-other` | { $count } brouillon préparé. / brouillons préparés. | { $count } Entwurf / Entwürfe vorbereitet. | { $count } bozza preparata. / bozze preparate. | { $count } draft / drafts prepared. |
| `prepared-none` | Aucun brouillon préparé. | Kein Entwurf vorbereitet. | Nessuna bozza preparata. | No draft prepared. |
| `validated-one` / `-other` | { $count } facture validée. / factures validées. | { $count } Rechnung / Rechnungen validiert. | { $count } fattura convalidata. / fatture convalidate. | { $count } invoice / invoices validated. |
| `validated-none` | Aucune facture validée. | Keine Rechnung validiert. | Nessuna fattura convalidata. | No invoice validated. |
| `refused` | Refusées | Abgelehnt | Rifiutate | Refused |
| `aside` | Laissés de côté | Nicht validiert | Lasciate da parte | Left aside |
| `warnings` | À contrôler | Zu prüfen | Da controllare | To check |
| `already` | Déjà facturés | Bereits verrechnet | Già fatturate | Already invoiced |
| `not-due` | Pas de facture ce mois | Keine Rechnung in diesem Monat | Nessuna fattura questo mese | No invoice this month |
| `not-due-next` | Prochaine période : { $date } | Nächste Periode: { $date } | Prossimo periodo: { $date } | Next period: { $date } |
| `not-due-end` | Le bail se termine avant une nouvelle période. | Der Mietvertrag endet vor einer neuen Periode. | Il contratto termina prima di un nuovo periodo. | The lease ends before a new period. |
| `lease-number` | Bail n° { $id } | Mietvertrag Nr. { $id } | Contratto n. { $id } | Lease no. { $id } |
| `marked-client` | { $tenant } n’était pas client : Kesh a coché sa case « Client ». | { $tenant } war kein Kunde: Kesh hat das Feld «Kunde» angekreuzt. | { $tenant } non era cliente: Kesh ha spuntato la casella «Cliente». | { $tenant } was not a client: Kesh ticked the "Client" box. |

**Codes** (préfixe `leases-code-`) :

| Code | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `LEASE_PERIOD_ALREADY_INVOICED` | Cette période a déjà sa facture. | Für diese Periode besteht bereits eine Rechnung. | Questo periodo ha già la sua fattura. | This period already has its invoice. |
| `LEASE_PERIOD_ALREADY_INVOICED`, facture annulée (`period-invoice-cancelled`) | La facture de cette période est annulée : refaites-la à la main si le loyer est dû et pas encore refacturé. | Die Rechnung dieser Periode ist storniert: Erstellen Sie sie von Hand neu, wenn der Mietzins geschuldet und noch nicht neu verrechnet ist. | La fattura di questo periodo è annullata: rifatela a mano se la pigione è dovuta e non ancora rifatturata. | The invoice for this period is cancelled: make it again by hand if the rent is due and not yet invoiced again. |
| `LEASE_PERIOD_OVERLAP` | Une autre facture de ce bail couvre une partie de cette période : facturez le reste à la main. | Eine andere Rechnung dieses Mietvertrags deckt einen Teil dieser Periode ab: Verrechnen Sie den Rest von Hand. | Un’altra fattura di questo contratto copre una parte di questo periodo: fatturate il resto a mano. | Another invoice of this lease covers part of this period: invoice the rest by hand. |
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
| `LEASE_INVOICE_SET_ASIDE` | Une autre facture du même locataire porte peut-être déjà ce loyer : contrôlez-la, puis validez ce brouillon depuis sa facture s’il est dû. | Eine andere Rechnung desselben Mieters enthält diesen Mietzins vielleicht schon: Prüfen Sie sie und validieren Sie diesen Entwurf dann auf seiner Rechnung, wenn er geschuldet ist. | Un’altra fattura dello stesso inquilino porta forse già questa pigione: controllatela, poi convalidate questa bozza dalla sua fattura se è dovuta. | Another invoice of the same tenant may already include this rent: check it, then validate this draft from its invoice if it is due. |
| `OPTIMISTIC_LOCK_CONFLICT` | La fiche ou la facture a changé entre-temps : contrôlez-la, puis relancez. | Das Blatt oder die Rechnung wurde inzwischen geändert: Prüfen Sie es und wiederholen Sie den Vorgang. | La scheda o la fattura è cambiata nel frattempo: controllatela, poi rilanciate. | The record or the invoice has changed in the meantime: check it, then run it again. |
| `ILLEGAL_STATE_TRANSITION` | Cette facture n’est plus un brouillon, ou son compte analytique est archivé. | Diese Rechnung ist kein Entwurf mehr, oder ihr analytisches Konto ist archiviert. | Questa fattura non è più una bozza, o il suo conto analitico è archiviato. | This invoice is no longer a draft, or its analytical account is archived. |
| `DATABASE_ERROR` | Erreur technique : relancez. | Technischer Fehler: Wiederholen Sie den Vorgang. | Errore tecnico: rilanciate. | Technical error: run it again. |
| `LEASE_TENANT_ADDRESS_INCOMPLETE` | Adresse incomplète : la facture ne pourra pas s’imprimer. Complétez le contact. | Adresse unvollständig: Die Rechnung kann nicht gedruckt werden. Ergänzen Sie den Kontakt. | Indirizzo incompleto: la fattura non potrà essere stampata. Completate il contatto. | Incomplete address: the invoice cannot be printed. Complete the contact. |
| `LEASE_OTHER_INVOICE_IN_PERIOD` | Ce loyer est peut-être déjà facturé : une autre facture du même locataire est datée ou payable dans cette période. Contrôlez qu’il n’est pas facturé deux fois. | Dieser Mietzins ist vielleicht schon verrechnet: Eine andere Rechnung desselben Mieters ist in dieser Periode datiert oder zahlbar. Prüfen Sie, dass er nicht doppelt verrechnet wird. | Questa pigione è forse già fatturata: un’altra fattura dello stesso inquilino è datata o pagabile in questo periodo. Controllate che non sia fatturata due volte. | This rent may already be invoiced: another invoice of the same tenant is dated or payable in this period. Check that it is not invoiced twice. |
| (refus inconnu) | Refusée ({ $code }) | Abgelehnt ({ $code }) | Rifiutata ({ $code }) | Refused ({ $code }) |

Tout autre refus s'affiche avec le message du serveur (AC-11) : exercice absent ou clos, écritures
verrouillées, compte gelé, réglage de facturation manquant, total nul, trop de lignes pour le PDF. Le T0 relit ces
messages ; celui qui ne dirait pas quoi faire reçoit une ligne dans la table.

Les avertissements autres que les deux de la table ont déjà leurs textes (`invoices-warning-*`, `invoices-not-coded-*`).

**Menu, brouillon et fiche de bail** :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `nav-leases-month` | Loyers du mois | Mietzinse des Monats | Pigioni del mese | Rents of the month |
| `invoice-lease-note` | Cette facture vient des « Loyers du mois ». Seuls le texte et le prix des lignes se modifient ; le reste vient de la fiche de bail. Elle ne suit pas les changements faits ensuite sur la fiche : pour la refaire, un administrateur la supprime, puis vous préparez de nouveau les loyers du mois. | Diese Rechnung stammt aus «Mietzinse des Monats». Nur Text und Preis der Zeilen lassen sich ändern; der Rest kommt vom Mietvertragsblatt. Spätere Änderungen am Blatt übernimmt sie nicht: Um sie neu zu erstellen, löscht sie ein Administrator, dann bereiten Sie die Mietzinse des Monats erneut vor. | Questa fattura proviene da «Pigioni del mese». Si modificano solo il testo e il prezzo delle righe; il resto viene dalla scheda di locazione. Non segue le modifiche fatte in seguito sulla scheda: per rifarla, un amministratore la elimina, poi preparate di nuovo le pigioni del mese. | This invoice comes from "Rents of the month". Only the text and price of the lines can be changed; the rest comes from the lease record. It does not follow later changes to the record: to redo it, an administrator deletes it, then you prepare the rents of the month again. |
| `invoice-lease-other-invoice` | Ce loyer est peut-être déjà facturé : { $list }. Contrôlez avant de valider. | Dieser Mietzins ist vielleicht schon verrechnet: { $list }. Prüfen Sie dies vor dem Validieren. | Questa pigione è forse già fatturata: { $list }. Controllate prima di convalidare. | This rent may already be invoiced: { $list }. Check before validating. |
| `invoice-lease-other-unknown` | Kesh n’a pas pu vérifier si ce loyer est déjà facturé. | Kesh konnte nicht prüfen, ob dieser Mietzins schon verrechnet ist. | Kesh non ha potuto verificare se questa pigione è già fatturata. | Kesh could not check whether this rent is already invoiced. |
| `invoice-lease-note-link` | Ouvrir la fiche de bail | Mietvertragsblatt öffnen | Aprire la scheda di locazione | Open the lease record |
| `leases-due-help` (récrit) | Information seulement : Kesh date du 1er du mois les factures de loyer, quoi que dise ce champ. | Nur zur Information: Kesh datiert die Mietzinsrechnungen auf den 1. des Monats, was auch immer dieses Feld sagt. | Solo a titolo informativo: Kesh data le fatture di pigione al 1° del mese, qualunque cosa dica questo campo. | For information only: Kesh dates the rent invoices on the 1st of the month, whatever this field says. |

## Tests et mutations

Tests rouges d'abord. Sélecteurs par `data-testid` ou `id`.

- **Vitest** : `lease-month.test.ts` (`etatDeLigne`, dont la facture commencée plus tôt et celle dont le bail n'est plus
  `due` ; bornes du mois ; bouton plein selon l'étape, dont un brouillon signalé qui ne retient pas *Valider*, une
  ligne « À préparer » sans montant qui ne retient pas *Préparer*, et un loyer resté « À préparer » qui laisse *Valider*
  actif, en contour ; pastille
  « Loyer peut-être déjà facturé », absente d'une ligne pour information (trimestre signalé, vu en février) ; brouillon
  signalé gardé au total du mois, hors de celui de la confirmation ; absentes connues du PDF, le brouillon signalé sous sa
  phrase et hors de `pdf-drafts`, celui d'un bail à ordre permanent hors des deux nombres ; `totauxDuMois` : nombre et somme des trois états ; un
  trimestre compte 4500 en janvier et rien en février ni en mars ; annulée et montant nul hors de la somme et du
  nombre ; « 0.10 » plus « 0.20 » exactement égal à « 0.3 », avant tout arrondi d'affichage ; plus de cinquante
  lignes) ; `lease-batch-labels.test.ts` (tous les codes sans message du guide ; message du serveur pour un code hors
  table ; repli sans message ; avertissements : `VAT_AMOUNT_DEVIATION`, `VAT_DOCUMENT_NOT_CODED` avec sa raison, et un
  code inconnu, dont aucun ne dit « Refusée ») ; `leases-month-page.test.ts` (aucun `POST` à l'ouverture, envoi
  verrouillé, versions affichées envoyées, issue inconnue, Consultation, compte rendu, client coché nommé,
  `vatYearNotSet` ; 501 brouillons : 500 envoyés, total de la confirmation limité à eux ; un brouillon « pour
  information », trimestre de janvier vu en février, jamais envoyé ; un brouillon signalé jamais envoyé, nommé à la
  confirmation, hors de son nombre et de son total ; *Valider* éteint s'il ne reste que lui ; *Laissés de
  côté* réunit le brouillon non envoyé et `LEASE_INVOICE_SET_ASIDE` ; mois éteints pendant l'envoi, réponse d'un autre mois ignorée ; PDF : sommaire lu avant le
  fichier, délai long et aucun rejeu aux deux lectures, avis d'incomplet par le sommaire, `pdf-drafts` et `pdf-aside`
  encore là après le clic, lien vers le contact ou la facture, numéro toujours lié
  à la facture, fichier en échec après un sommaire incomplet : l'erreur sans l'avis, aucun appel du fichier sans imprimable) ;
  `InvoiceForm.lease.test.ts` (chaque contrôle de l'AC-14, « Appliquer » et « Revenir à la proposition » compris, ligne
  sans code, rechargement après conflit, brouillon ordinaire inchangé) ; page de la facture : remarque et ses liens sur la
  page et dans la fenêtre, *Valider* actif, lecture en échec dite aux deux endroits sans rien
  bloquer, jamais à côté de la remarque, effacée par une lecture réussie, aucune lecture pour une facture ordinaire ou
  validée.
- **Menu** : `COUPLES_ATTENDUS` (`i18n-replis-objets.test.ts`) augmenté d'un ; `layout-menu-loyers.test.ts` (place de l'entrée,
  montrée à Consultation) ; `sidebar-navigation.spec.ts`.
- **E2E**, `frontend/tests/e2e/leases-month.spec.ts`, ouvert par le menu (aide de `helpers/menu.ts`, 80-6) ; si le lot B
  de la 80-6 est déjà fusionné, `reglerLoyersEtBaux(ctx, true)` au montage, sinon c'est lui qui l'ajoute : `du mois à
  l'imprimé` (aperçu avec ses montants et son total, préparer, total inchangé, compte rendu, valider avec confirmation,
  PDF dont le texte porte les deux numéros, par `helpers/pdf.ts`) ; `relancer ne refait rien` ; `loyer déjà facturé à la
  main : signalé après rechargement, laissé de côté, puis validé depuis sa facture, où la remarque se voit` ; `trimestre non dû` (en février :
  « Dans les factures de janvier », lien, total sans lui) ; `brouillon changé dans un autre onglet : refusé, montant
  neuf affiché` ; `adresse incomplète et ordre permanent absents du PDF, nommés à l'écran` ; `fichier incomplet : avis
  et nom du fichier` ; `brouillon du lot : prix modifié, reste éteint` et `enregistrer sans rien changer` ;
  `Consultation` ; `axe`. Dans `leases-menu.spec.ts` (créé par le lot B de la 80-6 ; le second arrivé ajoute le test) :
  `menu caché : la facture d'un bail reste dans Factures`.

**Mutations obligatoires**, bornées à ce qui touche l'argent (appliquer, constater le rouge, restaurer, **toucher le fichier**).
Celles de l'isolation et du figement sont à la 80-5b.

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | facture commencée plus tôt comptée au total | `lease-month.test.ts` |
| M2 | tous les brouillons affichés envoyés, ceux d'un autre mois compris | `leases-month-page.test.ts` |
| M3 | brouillon signalé envoyé avec les autres | `leases-month-page.test.ts` |
| M4 | brouillon signalé compté dans le total de la confirmation | `leases-month-page.test.ts` |
| M5 | remarque retirée de la fenêtre de validation de la facture | test de la page de la facture |

## Recette visuelle

Captures sur une base de démonstration, données inventées, hors du dépôt (`kesh-gate-logs/`), thème clair ; jointes au
Dev Agent Record et au prompt de la revue. États à capturer :

1. écran du mois, avec ses montants et son total : vide ; loyers à préparer ; en cours de préparation ; brouillons ;
   tout validé ; en erreur ;
2. chaque état et chaque pastille du tableau ; « Non facturé depuis le… » ; un trimestre vu en février, « Dans les
   factures de janvier » ; dernier mois, « Mois suivant » éteint ;
3. année TVA non réglée ;
4. compte rendu : réussite seule ; les cinq rubriques remplies ; issue inconnue ;
5. fenêtre de validation, avec son total, puis avec un brouillon laissé de côté ; *Valider* éteint quand il ne reste que
   lui ;
6. PDF : bouton avec ses absentes connues ; bouton éteint ; fichier incomplet, avis et liste ; aucune facture imprimable
   (le fichier lui-même se contrôle à la 80-5b) ;
7. brouillon né du lot : verrouillé ; avec « Loyer peut-être déjà facturé », sur la page et dans la fenêtre de
   validation ; avec « Kesh n'a pas pu vérifier… » ; avec une ligne sans code TVA ; brouillon ordinaire, pour comparer ;
8. menu ouvert sur « Loyers du mois » ; écran vu par Consultation ; une fois en allemand, à 1280 px.

## Tâches

- [x] **T0 — Départ** : relire les 80-5a, 80-5a-bis, 80-5b, 80-4c, 80-4c-bis et 80-6 (lot A) **livrées** ; relire les
  messages qu'une validation peut rendre ; annoncer au contributeur de la TVA la reprise d'`InvoiceForm.svelte`.
- [x] **T1 — Tests rouges** ; commit.
- [x] **T2 — Entrée du menu, écran du mois**, gestes et compte rendu (AC-1 à AC-12), PDF à l'écran (AC-13) ; commit à
  chaque étape.
- [x] **T3 — Brouillon né du lot** (AC-14 à AC-16) ; commit.
- [x] **T4 — Textes et E2E** (AC-17, AC-19) ; commit.
- [x] **T5 — Manuel** (utilisateur ; `.tex` seulement ; marqueurs à la suite du plus grand, recompté). Les 80-5a et 80-5a-bis ont écrit
  les règles dans « Préparer les factures du mois » ; ici viennent les **étapes d'écran** et les seules règles neuves.
  **Une règle, une fois** :
  - où trouver l'écran (« Loyers et baux », *Loyers du mois*) ; mois ouvert d'abord ; ce que l'aperçu montre, et ce qu'il
    n'annonce pas (renvoi à la règle de l'état du mois) ; ouvrir l'écran n'écrit rien ;
  - le total du mois : ce qui y compte (à préparer, brouillons, validées) et ce qui n'y compte pas (annulées) ; un loyer
    que la préparation refuse y reste sous « À préparer » ; la facture faite à la main n'y figure pas : **le total ne
    révèle donc pas un loyer facturé deux fois**, c'est la remarque « Loyer peut-être déjà facturé » qui le dit ;
  - « Loyer peut-être déjà facturé » : où la remarque se voit (la ligne du mois, la page de la facture et sa fenêtre de
    validation), que Kesh y dit quand il n'a pas pu vérifier, sans rien bloquer, qu'une facture validée avant la fin de
    cette vérification l'est sans la remarque, et ce que la validation laisse de côté (renvoi à la règle de la 80-5a-bis pour ce que Kesh reconnaît et pour ce que l'on fait du brouillon en trop) ;
  - une facture de plusieurs mois : les mois suivants la montrent pour information, avec un lien ; elle ne s'y valide ni
    ne s'y imprime (renvoi à la règle de l'état du mois pour le compte) ;
  - « Non facturé depuis le… » : si le mois indiqué n'a rien à préparer (dates ou périodicité du bail changées après une
    facture), ce loyer se facture à la main ;
  - chaque mois se contrôle à part, jusqu'à ce qu'aucune ligne n'y reste « À préparer », ou que l'on sache pourquoi elle y
    reste (refus, loyer déjà facturé à la main). **Phrase du manuel** : « Kesh ne rappelle un loyer manqué que pendant
    sa période, d'un mois ou de plusieurs : il disparaît dès que sa période est passée. Pour le retrouver, ouvrez le mois
    où elle commence. » ;
  - préparer ne demande pas de confirmation, valider en demande une ; la validation prend les brouillons du mois affiché
    (renvoi pour les 500 et pour le brouillon changé) ;
  - le compte rendu ne se garde pas : l'état du mois, si ; que faire après une coupure ;
  - le PDF : les factures validées du mois, dans l'ordre des factures, réunies en un fichier ; **absentes** : ordre
    permanent, et toute facture qui ne peut pas s'imprimer (adresse incomplète, caractère refusé, compte bancaire
    absent, fichier émis perdu ou altéré, par exemple) ; l'écran les nomme avec leur cause, et le nom du fichier porte
    « incomplet » ; corriger, puis télécharger **chacune depuis sa fiche** : le fichier du mois reprend toujours toutes les
    factures imprimables, déjà imprimées ou payées comprises ; la liste des absentes disparaît quand on quitte l'écran : les
    noter d'abord ; aucun fichier si rien ne s'imprime ; la facture à ordre
    permanent se télécharge depuis sa fiche ; le premier téléchargement fige chaque facture (renvoi à la règle de la
    facturation) ; une facture annulée ou en brouillon n'y est pas, et **une facture refaite à la main après une
    annulation s'imprime depuis sa fiche** ; **500 factures au plus, ordres permanents non comptés : au-delà, aucun
    fichier du mois, l'écran le dit, et chaque facture se télécharge depuis sa fiche** ; un premier téléchargement long,
    coupé par le serveur frontal, se relance : il reprend où il en était ; **imprimez en recto** : en recto verso, la
    première page d'une facture peut sortir au dos de la précédente, donc chez un autre locataire ;
  - facture née des loyers du mois : ce qui est éteint et pourquoi (renvoi à la règle de la 80-5a) ;
  - droits : renvoi à la règle de la 80-5a-bis ; seul ajout, tout rôle télécharge le PDF ;
  - Kesh n'envoie pas les factures du mois par e-mail en une fois et n'écrit aucun courrier ;
  - tableau `keshrefus` : les refus du PDF ; les codes du compte rendu que la 80-5a n'a pas décrits.

  *Un seul mot* : le chapitre dit encore « le lot » (R531, R545, R554, R1953 à R1955, R1957, la phrase sur l'archivage
  d'une fiche, et R1964 telle que la 80-5a la récrit). Le remplacer partout par
  « les loyers du mois », dans les règles comme dans les titres ; contrôle par `grep` sur le `.tex`.

  *R1955 se récrit* : « Pour une date couverte par l'inscription de la société, les loyers du mois exigent une année TVA
  réglée. Sinon, Kesh ne prépare aucune facture de loyer, quel que soit le code du bail : *Préparer* est éteint, et un avis
  mène à *Paramètres* → *TVA*. »

  *Phrases à recontrôler* : R1957, R531, R554, R2011 (ordre permanent). Capture neuve de l'écran du mois, données inventées. Le PDF du
  manuel ne se commite pas ; brochure et fiche technique se relisent à la release, la fonction y étant neuve.
- [x] **T6 — Recette visuelle** et les 5 mutations du tableau ; commit.
- [ ] **T7 — Gates** : base remise à zéro, gate complet, contrôles du frontend, E2E complet au dernier commit de code ;
  Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Cas rares, écrits et non codés** : deux personnes qui préparent en même temps (le serveur refuse les doublons, le
  second voit « Déjà facturés ») ; un mois de plus de 500 brouillons (on clique deux fois) ; un prix de
  ligne à quatre décimales, admis sur une facture, s'affiche à deux, et la colonne ne se refait plus au centime près.
- **Angles morts assumés** : l'aperçu n'annonce pas un locataire archivé, un taux manquant ou le refus « plusieurs mois et
  code TVA » (80-5a-bis, AC-1) ; le compte rendu les dit. Les noms du compte rendu viennent de l'état relu.
  Une fois sa période passée, un loyer resté non facturé ne se voit qu'en rouvrant le mois où elle commence : le
  signaler en haut de l'écran est décidé pour l'Epic 117 (fichier d'epic).
  Une facture validée ailleurs entre le sommaire et le fichier, et non imprimable, manque au fichier sans avis à
  l'écran ; seul le nom du fichier dit « incomplet ».
  Quitter un brouillon modifié ne prévient pas, comme pour toute facture : la garde de sortie est l'issue #1646. Le lien
  vers la fiche de bail, lui, s'ouvre dans un nouvel onglet.
  Tant qu'un loyer refusé reste « À préparer », *Préparer* reste en plein : cliquer de nouveau redonne le même refus au
  compte rendu, qui le nomme et mène où l'on corrige. *Valider* et le PDF restent actifs, en contour (AC-6) : aucune
  impasse, aucun effet sur les comptes. C'est la conséquence assumée du retrait du « refus durable ».
  Le focus ne va au titre que s'il y a un compte rendu : après une issue inconnue ou une erreur du geste, un focus perdu
  reste sur la page, l'avis étant annoncé. Un clic sur une zone vide pendant l'envoi compte comme un focus perdu : il va au
  titre, et la page y remonte s'il est hors de l'écran. Sans effet sur les comptes ni les données.
- **Périmètre exclu** : envoi du lot par e-mail ; courriers ; règlement et rapprochement (Epic 116) ; prorata, forfait,
  acompte (Epic 117) ; choix des baux ou des brouillons un par un ; mention du bail sur la fiche d'une facture
  validée ; filtre « loyers » dans la liste des factures ; tableau de bord ; serveur du PDF (80-5b).
- **Recoupements** : `InvoiceForm.svelte` et `VatCodeSelect` avec les Epics 86 et 87 du contributeur ; catalogues et `sitesTotal` avec tout epic d'écran.

### Charte

- **Règles exercées** : TA4 à TA7 (cinquante lignes, liste vide, chargement, erreur), TA10 (mois et page dans l'adresse),
  TA11 (ligne de total), BO2 (un seul bouton plein), BO6 (envoi), BO7 (rôle), ME5 (confirmation).
- **Écarts laissés** : les deux champs de date d'`InvoiceForm` restent ceux du navigateur (FO6) ; sur un brouillon né du
  lot, ils sont éteints. L'orchestrateur cherche l'issue qui tient cet écart, et l'ouvre si elle manque. Le code affiché
  faute de libellé et de message (AC-11) s'écarte de ME6 : il n'arrive que si un code neuf n'a reçu ni l'un ni l'autre.

### Écarts entre l'epic, les contrats et le code

1. Levé : l'epic comptait quatre modules au plus, puis cinq ; la coupe en laisse trois à chaque fiche.
2. Levé : l'aperçu n'avait ni montant ni adresse incomplète ; la 80-5a-bis les porte depuis le 2026-12-26.
3. L'epic veut que « le compte rendu » dise les absentes du PDF. Ce compte rendu disparaît au rechargement ; l'écran les
   dit donc sous le bouton du PDF (AC-13).
4. L'epic nomme la date, l'ajout et le retrait de ligne ; le serveur verrouille bien davantage (80-5a, AC-14). AC-14 suit
   le serveur.

## Questions au Project Lead

**Tranchées par lui le 2026-12-26** :

- **Q1 — Montant et adresse dans l'aperçu** : oui, l'aperçu affiche les montants (D1) ; les trois champs de lecture sont à
  la 80-5a-bis (AC-1).
- **Q3 — Mois ouvert d'abord** : le mois courant (D8).
- **Q4 — Un loyer déjà facturé à la main** : l'avertissement reste jusqu'à la validation, et la validation du mois
  laisse ce brouillon de côté (D11). Décidé sur le constat C2 de la passe 2 : l'avertissement passait avec le compte
  rendu, le brouillon se validait avec les autres, et le loyer comptait deux fois.
- **Q2 — Couper le PDF ?** **Oui** : son serveur est à la 80-5b, l'écran ici, dans la même release. Cette réponse remplace
  le « non » du même jour.

## Notes de version

- **Factures de loyer du mois** : un écran montre les loyers d'un mois, prépare les brouillons, les valide ensemble et les
  réunit en un PDF à imprimer. Il affiche le montant de chaque facture et le total du mois ; une facture de
  plusieurs mois se compte et s'imprime une seule fois, au mois où sa période commence. Un compte rendu dit, bail par
  bail, ce qui a été fait ou refusé ; les factures qui ne peuvent pas s'imprimer sont nommées avec leur cause.
- **Brouillon d'une facture de loyer** : seuls le texte et le prix des lignes se modifient ; l'écran dit pourquoi.

## Change Log

Jusqu'à l'entrée de la coupe, les numéros (critères, tâches, mutations) sont ceux de la fiche entière, alors nommée 80-5b.

- 2026-12-26 — Fiche rédigée. Cinq modules, 23 critères, 10 tâches (T0 à T9), 12 mutations, 3 questions ouvertes.

- 2026-12-26 — **Décisions du Project Lead portées**, avant toute validation : montants et total du mois (AC-3, AC-8,
  D1) ; mois courant (D8) ; le PDF ne refuse plus tout quand une facture ne s'imprime pas, il l'écarte et la nomme (D3,
  AC-13 à AC-15 récrits, sommaire lu avant le fichier, `LEASE_BATCH_PDF_BLOCKED` retiré). Q1 et Q3 tranchées. Dépendance
  à la 80-4c devenue la 80-4c-bis. M1 change d'objet, M13 à M18 ajoutées. Les numéros des critères ne bougent pas. Cinq
  modules, 23 critères, 10 tâches (T0 à T9), 18 mutations, 1 question à confirmer (Q2).

- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 1 (B1), LOW 12 (B2 à B13) ; A1 et A2, de la 80-5a-bis, s'y
  répercutent. Prémisses relues dans le code et la charte, aucun finding écarté ; B12 l'est pour `marked-client` seul,
  qui parle du contact et non du bail. **Règle changée (B1, D9)** : un mois compte, valide et imprime les seules
  factures dont la période commence ce mois-là ; elle remplace « dont la période couvre le mois ». **Changent aussi** :
  versions affichées envoyées à la validation (A1) ; message du serveur hors de la table, un libellé ajouté (A2) ;
  bouton plein après un refus durable (B3) ; partage des erreurs du PDF (B5) ; « Appliquer » et « Revenir à la
  proposition » éteints (B10). **Précisions** : phrase sous le total (B2), registre (B4), tests (B6), lecture réemployée
  (B7), mémoire et durée (B8), avis par le nom du fichier (B9), charte (B11), textes (B12), quatre décimales (B13, écrit
  et non codé). Q2 tranchée : la fiche reste entière. Après la passe : cinq modules, 23 critères, 10 tâches, 24
  mutations, aucune question ouverte.

- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`). Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 2 (C1, C2), LOW 13 (C3 à C15). Prémisses
  relues au code, aucun écarté. **C1 corrigé** : un avertissement se dit par `texteDAvertissement`, jamais « Refusée »
  (AC-11, test, M26). **C2** : les deux phrases fausses corrigées (`total-note`, AC-3, T7) ; son remède de fond, soumis
  au Project Lead, fait l'entrée suivante. **LOW, tous corrigés** : brouillon d'un autre mois jamais envoyé, test et M25
  (C3) ; impasse de « Non facturé depuis » écrite au manuel (C4) ; refus durable à la validation, M27 (C5) ; nombre et
  somme sur les mêmes lignes (C6) ; mois éteints pendant l'envoi, M28 (C7) ; facture refaite à la main, au manuel
  seulement (C8) ; ordre du tableau (C9) ; prémisse sur `lopdf` (C10) ; « Loyers du mois » partout, D10 (C11) ; renvois
  du manuel, administration, sommaire qui fige (C12) ; borne de 500, ordres permanents non comptés (C13) ;
  `todayInZurich` (C14) ; facture annulée au PDF déjà émis (C15). **Portés aussi** : release 0.31.0 ; entrée du menu au
  lieu du bouton de la liste des baux et du lien de retour, dépendance au lot A de la 80-6 ; « supprime » et non
  « efface ». Tendance : passe 1, 1 MEDIUM et 12 LOW ; passe 2, 2 et 13 ; C1 et C2 sont d'origine, aucun recyclage.
  Après la passe : cinq modules, 23 critères, 10 tâches, 28 mutations.

- 2026-12-26 — **Contenu neuf décidé par le Project Lead** (« oui » à la recommandation sur C2 ; D11) : remarque « Autre
  facture dans la période », brouillons laissés de côté et nommés, hors du nombre et du total annoncés (AC-3, AC-6, AC-8,
  AC-10), leurs textes et leur part du manuel, M29 et M30. Le serveur écarte aussi (80-5a-bis, AC-2). **Une boucle neuve
  s'ouvre ici, déclarée à cette date.** Après l'ajout : cinq modules, inchangé ; 23 critères, 10 tâches, 30 mutations,
  aucune question ouverte.

- 2026-12-26 — **Boucle neuve (D11), passe 1** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6. Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 2 (B1, B2), LOW 7
  (B3 à B9). Prémisses relues au code, aucun écarté, tous corrigés. **B1** : la remarque suit le brouillon sur sa facture et
  dans sa fenêtre de validation, sans bloquer ; elle relit l'état du mois, plus simple qu'un champ ou une route de plus
  (AC-19, M31). **B2** : la phrase sous le PDF ne dit plus de valider un brouillon laissé de côté (`pdf-aside`). **LOW** :
  phrases du total (B3) ; textes de la confirmation (B4) ; une seule rubrique *Laissés de côté* (B5) ; contexte des
  avertissements, repli assumé (B6) ; `leases-due-help` (B7) ; deux cas de test (B8) ; mutations obligatoires ramenées de
  30 à 14, M31 comprise, sans retirer un test (B9). B2 naît de D11, sur un texte ancien : aucun recyclage au sens strict.
  La coupe de la story est reposée au Project Lead ; la fiche reste entière en attendant. Après la passe : cinq modules,
  inchangé ; 23 critères, 10 tâches, 14 mutations, aucune question ouverte dans la fiche.

- 2026-12-26 — **Suites de la passe 2 de la 80-5a-bis** (Fable 5.2, remarque N1 ; Opus 5.6) : depuis que l'échéance
  compte, l'autre facture peut être datée hors de la période. La remarque devient « Loyer peut-être déjà facturé », et le
  texte de `LEASE_OTHER_INVOICE_IN_PERIOD` dit « datée ou payable », quatre langues ; le nom du code et le texte de
  `LEASE_INVOICE_SET_ASIDE`, déjà juste, ne changent pas. **Aussi** : renvoi au patron de bulle de la 80-4c (AC-2). Aucune
  règle ne change. La passe 2 attend la réponse du Project Lead sur la coupe. Cinq modules, 23 critères, 10 tâches,
  14 mutations.

- 2026-12-26 — **Coupe, décidée par le Project Lead** (elle remplace la réponse à Q2, « la fiche reste entière »). Le serveur
  du PDF réuni devient la **80-5b** ; le reste est cette fiche, la **80-5c**. **Aucune règle ne change** : même résultat pour
  l'utilisateur, même release. Le contrat du PDF s'écrit une seule fois, à la 80-5b (AC-1 à AC-3).

  | Avant la coupe | 80-5b | 80-5c |
  |---|---|---|
  | AC-1 à AC-12 (écran, gestes, compte rendu) | | AC-1 à AC-12 |
  | AC-13 (deux lectures), AC-14 (absentes) | AC-1, AC-2 | |
  | AC-15 (ce qui manque) | AC-3, les deux refus du serveur | AC-13, tout ce que l'écran dit |
  | AC-16 (assemblage), AC-17 (registre et guide) | AC-4, AC-5 | |
  | AC-18, AC-19, AC-20 (brouillon) | | AC-14, AC-15, AC-16 |
  | AC-21 (textes) | AC-6, les deux textes du serveur | AC-17 |
  | AC-22 (manuel) | AC-7, l'administration | AC-18, l'utilisateur |
  | AC-23 (accessibilité) | | AC-19 |
  | T0, T1, T9 (départ, tests rouges, gates) | T0, T1, T6 | T0, T1, T7 |
  | T2, T3 (assemblage, sommaire et fichier) | T2, T3 | |
  | T4, T5, T6 (écran, brouillon, textes et E2E) | | T2, T3, T4 |
  | T7 (manuel) | T4, l'administration et les textes du serveur | T5 |
  | T8 (recette et mutations) | T5, le fichier lui-même | T6 |
  | M2, M3, M4, M5, M6, M14, M15, M19, M24 | M1 à M9, dans cet ordre | |
  | M20, M25, M29, M30, M31 | | M1 à M5, dans cet ordre |
  | Tests `kesh-qrbill` et `kesh-api` | tous | |
  | Vitest, menu, E2E | | tous |
  | Décisions | D3, D6, D9 | D1 à D5, D7 à D11 (D3 et D9 par renvoi) |

  Les findings des passes déjà remédiés restent portés, chacun du côté de son critère. Compte : cinq modules deviennent
  trois et trois ; 23 critères deviennent 7 et 19 (AC-15, AC-21 et AC-22 avaient une part de chaque côté) ; 10 tâches
  deviennent 7 et 8 ; 14 mutations deviennent 9 et 5. **Cette fiche : trois modules, 19 critères, 8 tâches (T0 à T7),
  5 mutations, aucune question ouverte.**

- 2026-12-26 — **Boucle neuve (D11), passe 2, après la coupe** (complète, avec la 80-5b ; contexte frais, Opus 5.6 ; rapport
  hors dépôt, `kesh-gate-logs/e80/`), remédiée par Opus 5.6. Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 1 (C1),
  LOW 7 (C2 à C8). Prémisses relues au code et au manuel, aucun écarté, tous corrigés. **C1** : une absente corrigée se
  télécharge depuis sa fiche ; l'écran ne conseille plus de réimprimer le mois (AC-13, `pdf-incomplete`, T5). **LOW** : le
  brouillon d'un bail à ordre permanent hors de `pdf-drafts` et de `pdf-aside`, et ces deux phrases gardées au clic (C2) ;
  avis tiré du nom du fichier **retiré**, avec son cas de test (C3) ; délai long et aucun rejeu aux deux lectures du PDF
  (C4) ; lien d'une absente, règle écrite (C5) ; « n'a pas pu vérifier » sur la facture, sans bloquer (C6) ; R1955 à
  récrire, R1964 à la liste (C7) ; chaque mois se contrôle à part, au manuel (C8). **Règle retirée, choix de simplicité de
  l'orchestrateur** : le « refus durable » qui libérait l'étape (AC-6 ; anciens B3 et C5), avec sa mémoire de page et ses
  trois cas de test ; sa mutation, M27, l'avait déjà été à la passe 1 de cette boucle. *Préparer* reste en plein tant qu'un
  loyer reste à préparer ; seule la couleur d'un bouton change, aucune règle comptable n'en dépend. Tendance de la boucle :
  2 MEDIUM et 7 LOW, puis 1 et 7 ; C1 est d'origine, aucun recyclage. Une passe ciblée suit. Compte inchangé : trois
  modules, 19 critères, 8 tâches, 5 mutations, aucune question ouverte.

- 2026-12-26 — **Boucle neuve (D11), passe 3, ciblée** sur `94bea2fef` (contexte frais, Sonnet ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6, texte seul. Findings de cette fiche : 0/0/1/6. Prémisses relues, aucun
  écarté. **M1** : la phrase du manuel promettait un rappel sans borne ; elle dit qu'un loyer manqué ne se rappelle que
  pendant les mois de sa période (T5 ; AC-3 ; 80-5a-bis, AC-1). Il naît du remède de C8 : **recyclage déclaré**, d'une
  phrase, sans code. **LOW** : « ou que l'on sache pourquoi » (L1) ; phrase de l'avis (L2) ; fichier en échec après un
  sommaire réussi (L3) ; numéro de l'absente lié à sa facture, et liste à noter, au manuel (L4) ; « n'a pas pu vérifier »
  seulement sans remarque, attente assumée (L5) ; *Préparer* en plein tant que son nombre n'est pas nul (L6). **Aussi** :
  la *Story* bornée au mois choisi ; le rappel d'un loyer de période passée noté candidat à l'Epic 117, non conçu.
  Tendance de la boucle : 2 MEDIUM et 7 LOW, puis 1 et 7, puis 1 et 6. Compte inchangé : trois modules, 19 critères,
  8 tâches, 5 mutations.

- 2026-12-26 — **Boucle neuve (D11), passe 4, ciblée** sur `a1d51529d` (contexte frais, Haiku ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6, texte seul. Findings rendus pour cette fiche : 0/0/1/4 ; après
  reclassement, 0/0/0/5. **M-1 reclassé de MEDIUM en LOW par l'orchestrateur** : *Préparer* reste en plein après un refus,
  mais *Valider* reste actif (AC-6 et AC-8 relus : rien ne l'éteint pour ce motif) et le compte rendu nomme le refus ;
  aucune impasse, aucun effet comptable, conséquence assumée du retrait du « refus durable ». Écrit à l'AC-6 et aux angles
  morts. **LOW, tous corrigés** : phrase du manuel valable pour toute périodicité (L-a) ; ce qui reste à l'écran après un
  échec (L-b) ; validation avant la fin de la vérification, au manuel (L-c) ; cas de test de la ligne sans montant (L-d).
  **Aussi** : le rappel des loyers des mois passés est décidé pour l'Epic 117 (Project Lead, 2026-12-26). Tendance de la
  boucle : Opus 0/0/2/7, Opus 0/0/1/7, Sonnet 0/0/1/6, Haiku 0/0/0/5 après reclassement. **Validation terminée** : aucun
  finding au-dessus de LOW ; ce dernier lot, texte seul, est contrôlé au grep, sans passe de plus. Trois modules,
  19 critères, 8 tâches, 5 mutations, aucune question ouverte.

- 2026-12-27 — **« Imprimez en recto »** ajouté à `pdf-help` (quatre langues) et au manuel (T5), depuis la revue de code de
  la 80-5b (L1). Texte seul, compte inchangé. Une page blanche entre les factures serait une règle neuve : la question est
  soumise au Project Lead par l'orchestrateur, rien n'est décidé.

- 2026-12-27 — **Un E2E reçu de la 80-6** (lot B, passe 3 bis, M2, tranché par l'orchestrateur) : la facture d'un bail,
  menu caché, se prouve ici, où elle existe. Aucune règle changée ; compte inchangé.

- 2026-12-27 — **Développée**, statut `review`. Aucune règle changée. Deux textes de la table des codes : « projet » devient
  « compte analytique » (garde du vocabulaire), et `FISCAL_YEAR_INVALID` est ajouté (T0). Écarts au Dev Agent Record.

- 2026-12-27 — **Revue de code, passe 1** (complète, contexte frais, Sonnet 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6. Findings : CRITICAL 0, HIGH 1, MEDIUM 1, LOW 7. Prémisses relues, aucun
  écarté, tous corrigés sauf L7, écrit en angle mort. **H1** : les liens vers l'autre facture se suivent à chargement
  complet ; l'E2E les clique, sur la page et dans la fenêtre, et lit le numéro affiché. Les autres liens nés dans
  l'Epic 80 ont été relus : aucun autre ne va d'une facture à une facture ; le seul lien de bail à bail (chevauchement)
  s'ouvre dans un nouvel onglet ; la fiche d'immeuble et l'écran du mois relisent quand leur adresse change. **M1** :
  une facture que le sommaire nomme sort de ce que l'état disait des absentes et des brouillons (AC-13) ; la clé en
  double a été reproduite par le test avant le correctif. **LOW** : bouton sans brouillon (L1, AC-8) ; cause exacte du
  PDF éteint, en deux textes, et rechargement au manuel (L2, R2184) ; relecture en échec (L3, AC-9, R2169) ; lien TVA
  réservé à l'administrateur, au manuel (L4, R1955) ; R2175 récrite (L5) ; `axe` sur le brouillon verrouillé, hors du tableau des lignes : `axe` y relève
  des défauts antérieurs, communs à toute facture et déjà en issues (#2047, #1935) (L6).
  Tests rouges commités d'abord. Aucune règle comptable changée. Trois modules, 19 critères, 5 mutations, aucune
  question ouverte. Passe 2 complète à suivre.

- 2026-12-27 — **Revue de code, passe 2** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e80/`), remédiée par Opus 5.6 en un lot. Findings : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 7. Prémisses
  relues, aucun écarté, tous corrigés. **L1** : « Aucun brouillon préparé. », « Aucune facture validée. », quatre langues.
  **L2** : trois accords italiens, « pigione » étant féminin ; les autres clés `leases-month-*`, `leases-report-*` et
  `leases-code-*` relues, aucune autre faute de genre. **L3** : « ihn » devient « den Vorgang ». **L4** : le focus perdu
  va au titre du compte rendu (AC-19), jamais s'il a été posé ailleurs ; l'E2E le contrôle dans Chromium, au clavier, le
  haut de la page restant visible. **L5** : la fiche de bail s'ouvre dans un nouvel onglet ; la garde de sortie est la
  #1646, en angle mort. **L6** : la période d'une facture annulée a son texte ; le manuel le disait déjà (R2045, R2139).
  **L7** : R2184. Tests rouges commités d'abord pour L1, L4, L5 et L6. Tendance : Sonnet 0/1/1/7, Opus 0/0/0/7. Aucune
  règle comptable changée. Trois modules, 19 critères, 5 mutations, aucune question ouverte. Passe ciblée à suivre.

- 2026-12-27 — **Revue de code, passe 3** (ciblée, contexte frais, Sonnet 5.6, sur `13b433930..6ad5d4eb3` ; rapport hors
  dépôt, `kesh-gate-logs/e80/`). Findings : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 3 ; **revue terminée**. Tendance : 0/1/1/7,
  0/0/0/7, 0/0/0/3. Corrigés à la réunion avec la 116-3 : « … et pas encore refacturé », quatre langues (L1) ; anneau de
  focus au titre du compte rendu, contrôlé par l'E2E (L2) ; deux cas de focus en angle mort (L3).
- 2026-12-27 — **Réunie avec la 116-3** sur `story/116-3-personnes-du-bail`. Aucun numéro de règle changé ici. R2153 dit
  désormais qu'une facture faite à une autre personne du bail n'est pas reconnue. À relire par la revue de fusion.
  Contrôles ciblés de l'arbre réuni : au Change Log de la 116-3. Gate complet et E2E complet non joués.

## Dev Agent Record

### Agent Model Used

Opus 5.6 (`claude-opus-5-6`), 2026-12-27.

### Debug Log References

Hors dépôt, `kesh-gate-logs/s80-5c/` : captures de chaque état (28 en français, 3 en allemand, à 1280 px).

### Completion Notes List

**T0, relu au code livré.** Une validation peut rendre `FISCAL_YEAR_INVALID` avec un message qui ne dit pas quoi faire : la
table lui donne un texte. `complete` reste vrai si seuls des ordres permanents manquent ; leur cause arrive sans code ni
message. L'annonce au contributeur de la TVA de la reprise d'`InvoiceForm.svelte` revient à l'orchestrateur.

**Choix et écarts à la fiche.**
- Le lien « Ouvrir les paramètres TVA » n'est montré qu'à l'Administrateur : `/settings/vat` renvoie les autres rôles à
  l'accueil. L'avis reste visible pour tous.
- `ContactPicker` n'avait pas de propriété `disabled` : ajoutée. Le sélecteur de taux, éteint, ne se distinguait pas d'un
  sélecteur ouvert (vu à la recette) : il s'atténue.
- Changer de mois affiche « Chargement… » ; une relecture du même mois garde le tableau, atténué.
- Un brouillon absent de l'état de son mois se dit « Kesh n'a pas pu vérifier ». Le contact à corriger s'ouvre par la liste
  des contacts, cherchée sur son nom : il n'a pas de fiche à lui.
- Le PDF est aussi éteint quand toutes les validées ont une adresse incomplète connue ; il faut recharger l'écran après
  une correction faite ailleurs.
- La fenêtre de validation est figée à l'ouverture : on envoie ce qui a été confirmé.
- La pastille « Loyer peut-être déjà facturé » porte des liens, ce que `StatusBadge` ne fait pas : elle est écrite à la main
  et inscrite à son inventaire.
- Les tests ont été écrits avec le code, sans commit rouge séparé (station saturée) ; les mutations en tiennent lieu.

**Manuel** : R2160 à R2184 ; « le lot » a disparu du chapitre ; une section neuve, « Imprimer les factures du mois » ; une
capture. Compilation jetable du manuel utilisateur sans référence manquante.

**Mutations** : M1 à M5 jouées, toutes rouges sur leur test, source restaurée ; Vitest entier vert ensuite.

**Contrôles joués.** `npm run check`, `lint-i18n-ownership`, `build` ; Vitest entier (11 409 tests) ; `cargo fmt --check` ;
`kesh-i18n` ; `textes_coherents`. E2E ciblés : `leases-month` (10) au dernier code ; `leases-menu` et `sidebar-navigation`
verts avant le dernier correctif (atténuation du sélecteur de taux, texte de l'exercice), non rejoués depuis.
Après la revue, passe 1 : mêmes contrôles rejoués, Vitest entier (11 412 tests), les trois E2E ciblés ; l'E2E de H1 joué
rouge sur l'écran d'avant, puis vert.
Après la passe 2 : mêmes contrôles, Vitest entier (11 416 tests), l'E2E du focus rouge sur l'écran d'avant, puis vert. Les
trois E2E ciblés : un rouge au premier tirage (`sidebar-navigation.spec.ts:727`, « 17 entrées atteignables » au lieu de 18,
code non touché par ce lot), puis 45 sur 45 au second, et le groupe AC-B5 vert dix fois de suite (50 tests) ; cause non
établie. **Restent à l'orchestrateur** (T7) : gate complet et E2E complet.

**Recette visuelle** : parcours principal joué sur le serveur réel ; pour les états rares (année TVA non réglée, annulée,
bail archivé, compte rendu aux cinq rubriques, issue inconnue, aucun imprimable, lecture en erreur), la réponse du serveur
est composée par la recette. Non capturés : une ligne sans code TVA sur une société inscrite, une fiche dont le client
vient d'être coché.

### File List

- `_bmad-output/implementation-artifacts/80-5c-loyers-du-mois-ecran.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `crates/kesh-i18n/locales/de-CH/messages.ftl`
- `crates/kesh-i18n/locales/en-CH/messages.ftl`
- `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- `crates/kesh-i18n/locales/it-CH/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`
- `docs/manual/fr/screenshots/loyers-du-mois.png`
- `frontend/src/lib/components/invoices/ContactPicker.svelte`
- `frontend/src/lib/components/invoices/InvoiceForm.lease.test.ts`
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`
- `frontend/src/lib/components/invoices/LeaseOtherInvoiceNotice.svelte`
- `frontend/src/lib/components/ui/notice-inventory.test.ts`
- `frontend/src/lib/components/ui/status-badge/pastilles-inventory.test.ts`
- `frontend/src/lib/features/invoices/invoices.types.ts`
- `frontend/src/lib/features/invoices/lease-lock.ts`
- `frontend/src/lib/features/leases/LeaseForm.svelte`
- `frontend/src/lib/features/leases/LeaseReportSection.svelte`
- `frontend/src/lib/features/leases/lease-batch-labels.test.ts`
- `frontend/src/lib/features/leases/lease-batch-labels.ts`
- `frontend/src/lib/features/leases/lease-month-report.ts`
- `frontend/src/lib/features/leases/lease-month.test-helper.ts`
- `frontend/src/lib/features/leases/lease-month.test.ts`
- `frontend/src/lib/features/leases/lease-month.ts`
- `frontend/src/lib/features/leases/lease-other-invoices.svelte.ts`
- `frontend/src/lib/features/leases/leases.api.ts`
- `frontend/src/lib/features/leases/leases.types.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `frontend/src/lib/shared/i18n-replis-objets.test.ts`
- `frontend/src/lib/shared/navigation/MessageLinks.svelte`
- `frontend/src/lib/shared/navigation/link-class.test.ts`
- `frontend/src/lib/shared/utils/message-links.test.ts`
- `frontend/src/lib/shared/utils/message-links.ts`
- `frontend/src/routes/(app)/+layout.svelte`
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte`
- `frontend/src/routes/(app)/invoices/[id]/invoice-lease-page.test.ts`
- `frontend/src/routes/(app)/layout-menu-loyers.test.ts`
- `frontend/src/routes/(app)/leases/invoices/+page.svelte`
- `frontend/src/routes/(app)/leases/invoices/leases-month-page.test.ts`
- `frontend/src/routes/(app)/leases/invoices/page-state.test-helper.svelte.ts`
- `frontend/tests/e2e/helpers/menu.ts`
- `frontend/tests/e2e/leases-menu.spec.ts`
- `frontend/tests/e2e/leases-month.spec.ts`
- `frontend/tests/e2e/sidebar-navigation.spec.ts`
