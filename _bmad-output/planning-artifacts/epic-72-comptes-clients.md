# Epic 72 — Compte client (et esquisse de l'Epic 105 — Relevé de compte et plafond de crédit)

*Ouvert le 2026-12-01 à la demande du Project Lead ; cadré le 2026-12-12 ; **kickoff le 2026-12-12**, sur
`epic/72-comptes-clients` après reprise de `main` à `81a90d2a5`. Le chantier « comptes clients » se coupe en deux epics
(décision de Guy du 2026-12-12, Q3) : l'**Epic 72 « Compte client »**, six stories, **sans migration**, livré d'abord ;
puis l'**Epic 105 « Relevé de compte et plafond de crédit »**, avec migrations, seulement esquissé ici. Les sections
« Décisions de Guy du 2026-12-12 », « Lancement de l'Epic 72 » et « Epic 105 (esquisse) » font foi ; les sections qui
suivent (besoins du 2026-12-01, cadrage du 2026-12-12) en sont le contexte et le détail.*

## Décisions de Guy du 2026-12-12

Les douze questions de la page de décision `kesh-gate-logs/e72/2026-12-12-cadrage-compte-client.html` sont toutes
tranchées ; les encarts « Décidé le 2026-12-12 » de cette page font foi.

| | Question | Décision |
|---|---|---|
| Q1 | Relevé ou ligne de report sur la facture suivante | **Un relevé de compte**, avec une ligne par facture ouverte (numéro, date, échéance, reste dû), le total et un bulletin QR pour ce total. **#1817 se ferme à sa livraison** (Epic 105). |
| Q2 | Référence du relevé | **Une référence QR propre au relevé** (préfixe `000001`) ; elle figure dans le QR et sert au rapprochement. Sans QR-IBAN, pas de référence, le numéro du relevé dans la communication (la référence RF viendra avec l'Epic 104 de Beat). |
| Q3 | Découpage | **Deux epics** : d'abord le 72 (compte client, sans migration), puis le 105 (relevé et plafond). |
| Q4 | Excédent de paiement | Il reste en attente jusqu'aux trop-perçus ; **#1804 vient après les Epics 72 et 105, au plus tard fin janvier 2027.** |
| Q5 | Frais de rappel au relevé | **Oui** : au relevé et dans le montant du QR, **couverts en dernier**, après toutes les factures. |
| Q6 | Statut d'une facture payée en partie et échue | **« Partiellement payée · en retard (n jours) »**, au compte client et à l'échéancier. |
| Q7 | Envoi du relevé par e-mail | **Dernière story de l'Epic 105** (précision de Guy du 2026-12-12, transmise par l'orchestrateur) ; elle réemploie l'envoi des factures, que Guy juge simple. Si le calendrier ne le permet pas, elle passe **juste après** l'Epic 105. |
| Q8 | Date d'arrêté | **Le jour de l'émission**, qui est aussi celui de l'envoi ; pas de relevé antidaté. |
| Q9 | Compte fournisseurs miroir | **Plus tard** ; il dira aussi ce que l'on a payé à quel fournisseur. |
| Q10 | Plafond de crédit dépassé | **Une alarme avec confirmation**, la confirmation inscrite au journal d'audit, **plus un blocage manuel d'un client**, posé par l'utilisateur. **Pas de validation forcée par l'Administrateur** (la variante R17 du cadrage est écartée). |
| Q11 | Ce que compte l'encours | Les **factures validées non payées** (leur reste dû) et les **frais de rappel non payés** ; **pas les brouillons**, ni les relevés. Le crédit du client, quand il existera, viendra en déduction. |
| Q12 | Place du plafond | **En tête de l'Epic 105** (ses deux stories partent les premières, elles ne dépendent de rien d'autre). |

### Décisions complémentaires de Guy, au soir du 2026-12-12

- **Blocage manuel d'un client** (précise Q10). Le **Comptable** et l'**Administrateur** le posent et le lèvent. Il
  n'empêche que la **validation d'une facture** : les brouillons, les rappels, les relevés et le rapprochement d'un
  paiement restent permis. Un **motif court est obligatoire** ; il est inscrit au **journal d'audit** et affiché sur la
  **fiche du client**.
- **Colonnes du relevé** (précise Q1). Six : **numéro, date, échéance, montant, déjà payé, reste dû**. Pas de référence
  QR par ligne. Les lignes de frais de rappel non payés s'y ajoutent.
- **Releases.** Epic 72 : milestone **v0.27.1**, vers le 23 décembre ou début janvier. Epic 105 : milestone **v0.28.0**.
  La v0.27.0 a sa coupure le samedi 19 décembre à midi et sa publication le dimanche 20 au soir.
- **Issues** ouvertes et rangées dans la v0.27.1 : #2083 (72-1), #2084 (72-2), #2085 (72-3), #2086 (72-4), #2076,
  #1142, #1192, #1275 et #1335.

**Hors des deux epics** : la **livraison après paiement** (attendre qu'un client au-dessus de son plafond ait payé avant
de le livrer) viendra avec les commandes, les bons de livraison, les acomptes et sans doute une gestion des stocks.

### Décision complémentaire de Guy, le 2026-12-26 : l'historique commun

*Écrite ici pour la fiche de la 72-2 (#2084), qui n'est pas encore rédigée. Release visée : v0.33.0 (numéro provisoire ; la v0.32.0 est consacrée aux bugs, décision de Guy du 2026-12-27).*

- **Un seul historique, deux entrées.** La fiche du client montre l'historique de **toutes** ses factures ; la fiche du bail
  montrera le même historique, réduit aux **loyers et aux charges** de ce bail. Un locataire peut être aussi client pour
  autre chose : ces factures-là restent hors de la fiche du bail.
- **Ordre** : la fiche du client d'abord (72-2), puis celle du bail (Epic 117), qui la réemploie et trie par le lien entre
  la facture et le bail (story 80-5a).
- **Contenu de chaque ligne** : date d'envoi, date de paiement, reste dû, état. Historique imprimable en PDF ; bouton
  « Marquer comme envoyées » pour les factures parties autrement que par Kesh (voir #1236).
- **À savoir pour la fiche** : `invoices.emailed_at` est aujourd'hui le seul marqueur d'envoi, et un renvoi l'écrase.
  Garder aussi la date du premier envoi est une question ouverte, à poser à Guy.

## Lancement de l'Epic 72 « Compte client »

*Section de lancement exigée par `CLAUDE.md` § Fusions et fichiers communs ; base du message « [Kesh synchro] Epic 72 :
début ».*

### Périmètre

Trois gestes, sans migration : **voir** le compte d'un client sur un seul écran ; **rapprocher** un paiement d'un client
réparti sur plusieurs de ses factures, la dernière pouvant rester partiellement payée ; **reconnaître** la référence QR
que Kesh imprime sur ses factures. Le relevé, le plafond de crédit et le blocage d'un client sont dans l'Epic 105.

| Story | Contenu | Modules | Issue |
|---|---|---|---|
| **72-0-reference-qr-typee** *(story zéro)* | La QRR Kesh devient **typée** (six premiers chiffres : `000000` facture, inchangée à l'octet ; `000001` relevé, réservé) ; lecture de la QRR d'une facture client au rapprochement, en désignation entière (art. 86 CO). | `kesh-qrbill`, `kesh-reconciliation` | #2076 (P2) |
| **72-1-fiche-compte-client** | `GET /api/v1/contacts/{id}/account` : solde, ventilation non échu / en retard, factures ouvertes, chronologie et solde courant, sur les sources existantes (reste dû, frais non encaissés) ; concordance avec la balance âgée. | `kesh-db`, `kesh-report`, `kesh-api` | #2083 |
| **72-2-ecran-compte-client** | La page du compte client (`/contacts/{id}`), selon la charte ; liens depuis le carnet, la facture, l'échéancier et la balance âgée ; statut « Partiellement payée · en retard (n jours) » (Q6), aussi à l'échéancier. Recette visuelle. | `frontend` (`customer-accounts` neuf, `contacts`, `invoices` pour l'échéancier), i18n, manuel | #2084 |
| **72-3-imputation-repartie** | Imputation pure (R7 à R9 : les plus anciennes d'abord, puis les frais) ; la dernière facture d'un règlement groupé peut rester partielle ; refus constant au-delà du plafond d'écart ; proposition par l'API (pattern batch). Protocole complet de revue (risque P1 : paiement compté deux fois). **Dépend de #2050.** | `kesh-core`, `kesh-db`, `kesh-api` | #2085 |
| **72-4-repartition-au-rapprochement** | L'écran de rapprochement propose la répartition, modifiable, que l'utilisateur confirme. | `frontend` (`reconciliation`), i18n, manuel | #2086 |
| **72-5-solde** | Story de solde : la seule dette des stories de l'epic, **plafonnée à cinq issues**. | selon la dette | — |
| **72-6a-client-reste-client-refus** | Case « client » grisée et refus de la décocher tant que le contact a des factures émises (validées ou annulées par un avoir), brouillons exclus ; sans migration ; release `c` avec ⚠️ (décisions de Guy du 2026-12-13, Q1 de la fiche 72-1, et du 2026-12-14). | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend` (`contacts`), manuel — quatre modules | — (`refs #2083`) |
| **72-6b-validation-pose-role-client** | **Variante A** : valider une facture pose le rôle « client » au contact qui ne l'a pas (même transaction, audit, phrase à l'écran) ; aucune correction d'office des contacts existants ; sans migration ; release `c` avec ⚠️. **Dépend de la 72-6a.** | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend` (`invoices`), manuel — quatre modules | — (`refs #2083`) |
| **72-7-solder-compte-client** | Depuis l'écran du compte client, solder en perte sur débiteur, TVA corrigée, les factures ouvertes cochées (toutes par défaut, « tout ou partie »), par le mécanisme de solde existant ; frais de rappel non payés annulés avec ; Comptable et plus ; résumé avant confirmation ; journal d'audit ; sans migration. **Dépend de 72-2.** | à préciser à la fiche (mécanisme de solde existant ; `frontend` `customer-accounts`), manuel | — |

Ordre : 72-0, puis 72-1 et 72-3 (indépendantes ; la 72-3 attend #2050), puis 72-2 et 72-4, la 72-6a (indépendante), la 72-6b (après la 72-6a), la
72-7 après la 72-2, puis la solde.

**Issues ouvertes** (décision de Guy du 2026-12-12 au soir) : une CR par story 72-1 à 72-4 (#2083, #2084, #2085,
#2086), au milestone **v0.27.1** ; **#2076** passe du milestone « Plus tard » à ce même milestone. #1817 reste à
l'Epic 105 (milestone v0.28.0).

### Issues peu coûteuses des modules touchés

P3 ou P4, sans règle métier changée, ni migration, ni changement d'API, les plus anciennes d'abord ; vérifiées le
2026-12-12 : ouvertes, et citées par aucun autre epic ouvert (`sprint-status.yaml`, fichiers d'epic) ni par l'epic de
nettoyage (`epic-94-nettoyage-issues-simples.md` garde #1427, #1428 et #1515 pour un nettoyage suivant ; elles sont
donc écartées ici).

| Issue | Priorité | Objet | Story d'accueil |
|---|---|---|---|
| #1142 | P3 | Cinq littéraux `Acteur { user_id, api_key_id }` répétés dans `routes/reconciliation.rs` (dette, même fichier) | 72-3 |
| #1192 | P4 | Page de réconciliation : 1280 px de large sur un téléphone (cosmétique) | 72-4 |
| #1275 | P3 | Manuel : « soldée » ambigu dans les refus du dé-rapprochement groupé (texte) | 72-4 |
| #1335 | P4 | Interlocuteurs d'un contact : champs coupés en silence par `maxlength` (vérifier la borne serveur champ par champ) | 72-2 |

Écartées après lecture : #1203 et #1204 (`kesh-qrbill`, changent le rendu ou l'émission du QR) ; #1238 et #1240
(`ContactPicker`, dans `components/invoices`, hors des fichiers de l'epic) ; #1598 (rapprochement Stripe, domaine de
l'agent de Beat) ; #1522 (refonte des types de requêtes des contacts, trop large pour une story voisine). Les issues du
milestone v0.27.0 restent à la release qui les porte. **Rattachement décidé par Guy le 2026-12-12 au soir** : ces
quatre issues sont au milestone v0.27.1, avec celles de l'epic.

### Modules et fichiers touchés

- `crates/kesh-qrbill/src/validation.rs` (QRR typée : construction et lecture ; 72-0).
- `crates/kesh-reconciliation/src/matching.rs` (note de référence d'une facture client ; 72-0) ; `Cargo.toml` du crate
  (dépendance à `kesh-qrbill`, décision D1 de la fiche 72-0) ; `crates/kesh-reconciliation/src/rules.rs` (le doublon
  `normalize_iban` remplacé par celui de `kesh-qrbill`, doc-comments) ; `crates/kesh-import/tests/camt053_tests.rs` et
  sa fixture (test de caractérisation, 72-0) ; `crates/kesh-api/tests/reconciliation_e2e.rs` (72-0) ; doc-comments de
  `crates/kesh-api/src/routes/reconciliation.rs` et de `crates/kesh-db/src/repositories/reconciliation.rs` (72-0, ce
  dernier met en jeu l'exception `kesh-db` de CLAUDE.md : gate complet) ; `_bmad-output/planning-artifacts/architecture.md`
  (ligne 270, 72-0).
- `crates/kesh-core` (nouveau module d'imputation ; 72-3).
- `crates/kesh-db/src/repositories/` : nouveau dépôt du compte client `customer_accounts.rs` et sa déclaration dans
  `mod.rs` (72-1), `invoices.rs` (72-1 : la constante `OPEN_RECEIVABLE_INVOICE_SQL` et `due_dates_summary`),
  `grouped_settlements.rs`, `reconciliation.rs` (72-3), lecture seule de `invoice_settlements.rs` et
  `invoice_reminders.rs` ; `crates/kesh-db/tests/customer_accounts.rs` (neuf, 72-1).
- `crates/kesh-report` (72-1) : `src/aged_receivables.rs` (`generate_for_contact`, `PartialEq` sur `AgedBucket`),
  `src/lib.rs` (réexport), `tests/aged_receivables.rs`.
- `crates/kesh-db/src/repositories/contacts.rs` (72-6a : garde de la décoche ; 72-6b : `ensure_client_in_tx`, variante A),
  `invoices.rs` (72-6a : décomptes ; 72-6b : appel de la pose du rôle à la validation) et `customer_accounts.rs` (72-6a :
  constante `CHRONOLOGY_INVOICE_SQL` partagée) ; `crates/kesh-db/src/errors.rs` et `crates/kesh-api/src/errors.rs` (72-6a) ;
- `crates/kesh-api/src/routes/` : `contacts.rs` (72-1 ; 72-6a), `invoices.rs` (72-6b : `contactMarkedClient`), `reconciliation.rs`, `reconciliation_group.rs` (72-3) ;
  `crates/kesh-api/src/services/` : `comptes_clients.rs` (neuf) et `mod.rs` (72-1) ; `crates/kesh-api/tests/` :
  `customer_account_e2e.rs` (neuf) et `services_motif.rs` (72-1) ; `crates/kesh-api/src/lib.rs` (routes) ;
  `docs/api-external.md`.
- `frontend/src/lib/features/` : `customer-accounts` (neuf), `contacts` (72-6a : case grisée), `reconciliation`, `invoices` (échéancier,
  statut Q6 ; 72-6b : notification de la pose du rôle à la validation) ; `frontend/src/routes/(app)/contacts/`.
- Catalogues i18n des quatre locales (chaque epic dans son bloc).
- `docs/manual/fr/chapitres/utilisateur/` : `reconciliation-bancaire.tex`,
  `conseils-d-utilisation-au-quotidien.tex`, `faq-et-depannage-utilisateur.tex`, `carnet-d-adresses.tex`,
  `facturation.tex`, chapitre neuf « Compte client ».

**Migration : aucune.** Les QRR des factures déjà émises ne changent pas (préfixe `000000`, test d'identité à l'octet).

### Release visée

Une release `c` (sans migration) : **v0.27.1**, vers le 23 décembre ou début janvier (décision de Guy du 2026-12-12 au
soir). La v0.27.0 a sa coupure le samedi 19 décembre à midi et sa publication le dimanche 20 au soir ; l'Epic 72 n'y
entre pas. L'epic part quand il est prêt, avec au moins un autre epic prêt (§ Cadence).

### Dépendances

- **#2050** (écart sur une facture seule, P1, v0.27.0) : la 72-3 réemploie son plafond et son chemin d'acceptation ;
  elle part après son entrée dans `main`.
- **#1984** (filtre par paiement de la liste des factures, v0.27.0) : fichiers voisins (`routes/invoices.rs`,
  `PaymentStatusFilter`), lecture seule pour la 72-1.
- **Bloque** l'Epic 105 (référence typée, imputation, calcul de l'encours) et #1804 (fin janvier 2027).
- **Epic 103** (modules activables, v0.28.0) : la page du compte client et sa route se rangent dans le module
  « Facturation clients » ; le premier arrivé le dit à l'autre.
- **Epics 98 et 100** (charte) : l'écran suit la charte (panneau de page, 50 lignes).
- **Epic 77** (manuels en langage clair) : ses stories 77-8 (carnet d'adresses) et 77-11 (réconciliation et lettrage),
  en backlog, réécriront les chapitres que l'Epic 72 modifie ; la story de l'Epic 77 qui arrive la seconde reprend
  les règles ajoutées ici.

### Recoupement avec les epics de Beat

- **Epic 104** (comptabiliser et payer ; référence RF) : il **crée** `kesh-qrbill/src/creditor_reference.rs`, en ajouts
  seulement, et ne touche `kesh-reconciliation/src/matching.rs` que **dans ses tests**. La 72-0 ne touche pas
  `creditor_reference.rs` ; elle modifie le code de `matching.rs` et en ajoute des tests : un conflit de texte possible
  dans le module `tests` de `matching.rs`, que le second arrivé résout en gardant les deux côtés. Même notion (référence
  d'un bulletin) : la QRR typée de la 72-0 et la référence RF de l'Epic 104 restent deux fonctions distinctes.
- **Epic 85** (documents ; migration `20261214000001` sur `company_invoice_settings`) : aucun fichier commun avec
  l'Epic 72 ; l'Epic 105 en dépend (story 85-6, pied et mentions TVA du PDF).
- **Epics 81 à 83** (TVA) : aucun fichier commun avec l'Epic 72 ; l'Epic 105 recoupe `settings/+page.svelte`.
- À confirmer avec l'agent de Beat par le message de synchronisation, liste de ses fichiers à l'appui.

## Epic 105 — Relevé de compte et plafond de crédit (esquisse)

*Numéro retenu par Guy le 2026-12-12 (Q3). Esquisse : ni kickoff, ni fiche. Part après l'entrée de l'Epic 72 dans
`main`. Deux migrations additives, release `b` (sauvegarde complète d'avant la mise à jour en tête des notes), **milestone
v0.28.0** (décision de Guy du 2026-12-12 au soir). Ferme #1817.*

| Story | Contenu |
|---|---|
| **105-5-plafond-credit-donnees** *(en tête, Q12)* | Migration minime : défaut de la société, mode et montant par contact, **blocage manuel** du contact (Q10) avec son **motif obligatoire** ; encours de Q11 ; à la validation d'une facture qui ferait dépasser, **alarme avec confirmation**, la confirmation inscrite au journal d'audit ; un client bloqué refuse **la validation d'une facture seulement** (brouillons, rappels, relevés et rapprochement d'un paiement restent permis), par un code constant ; pose et levée par le Comptable et l'Administrateur, motif court obligatoire inscrit au journal d'audit ; filtre des contacts. |
| **105-6-plafond-credit-ecrans** | Réglage du défaut, plafond et blocage sur la fiche du contact (le motif du blocage y est affiché), mention au compte client, confirmation à la validation, filtre du carnet. Recette visuelle. |
| **105-1-releve-modele-et-emission** | Migration (tables du relevé, séquence) ; émission figée sans écriture, date d'arrêté = jour de l'émission (Q8) ; sauvegarde, import, export. |
| **105-2-releve-pdf-et-qr** | PDF sur plusieurs pages, **six colonnes** (numéro, date, échéance, montant, déjà payé, reste dû ; pas de référence QR par ligne ; les lignes de frais de rappel non payés s'y ajoutent), QRR `000001` (Q2), frais de rappel au total (Q5), mention d'imputation. **Dépend de #1374** (factures sur plusieurs pages, en développement) **et de la story 85-6 de Beat** (pied et mentions TVA du PDF). |
| **105-3-releve-ecran** | Émettre depuis le compte client, liste, état « à jour » ou « dépassé ». |
| **105-4-paiement-du-releve** | Le rapprochement reconnaît la QRR du relevé (préparée par la 72-0) et propose la répartition sur ses lignes encore ouvertes. |
| **105-7-envoi-par-email** | Envoi du relevé par e-mail, en réemployant l'envoi des factures (Q7) ; **dernière story de fonctionnalité** ; si le calendrier ne le permet pas, juste après l'epic. |
| **105-8-solde** | Story de solde. |

Huit stories, dans la borne de l'epic (huit à dix). Ordre : 105-5, 105-6, 105-1, puis 105-2 après #1374 et la 85-6,
puis 105-3, 105-4, 105-7, la solde.

## Objet (contexte du 2026-12-01)

Le but, dit par le Project Lead : **tracer ce que les clients nous doivent**. Kesh connaît le compte collectif des
débiteurs, le reste dû de chaque facture, l'échéancier des postes ouverts, la balance âgée et les rappels ; il lui
manque la vue **par client** et les gestes qui en découlent.

## Besoins exprimés (Project Lead, 2026-12-01)

1. **Fiche de compte client** : factures, paiements, avoirs et rappels du client, par date, avec le solde courant.
2. **Relevé de compte** (#1817) : l'extrait envoyé au client, factures ouvertes ou partiellement ouvertes et **frais de
   rappel réclamés non payés**, un total et un QR pour ce total ; aucune écriture à l'émission (cohérent avec D27).
3. **Paiement partiel d'un relevé** : imputé aux **factures les plus anciennes d'abord** (décision du Project Lead),
   puis aux frais de rappel ; le rapprochement **propose** la répartition, l'utilisateur la confirme (règle « un
   appariement propose, il ne crée jamais »).
4. **Achats à compte** : un client achète en magasin et dit « mettez-le sur mon compte » ; ses achats s'accumulent et
   le commerçant envoie **une facture par mois** (facture récapitulative).

## Décisions du Project Lead (2026-12-01)

- **Facturation par bon de livraison** retenue, en général : un achat à compte, ou toute livraison, se constate par un
  bon de livraison rattaché au client, sans écriture ; la facture (récapitulative du mois, ou unitaire) reprend les bons
  et passe l'écriture. C'est l'usage courant.
- **TVA d'une facture récapitulative à cheval sur un changement de taux** : le taux suit la **date de livraison** de
  chaque bon, non la date de la facture (principe de l'art. 115 LTVA, appliqué par l'AFC au relèvement du
  2024-01-01 ; texte à vérifier, confirmation par un comptable) ; la facture regroupe ses lignes par taux.
- **Paiement des seuls frais de rappel après le solde de la facture** : refusé dans #401 (67-1a) ; traité ici, par le
  relevé de compte.

## Architecture retenue au cadrage (Project Lead, 2026-12-01)

- **Éléments facturables** : ce qui est livré ou dû sans être encore facturé — bons de livraison (marchandises), heures
  de travail, échéances d'une offre (#230). Un seul mécanisme : une liste « à facturer » par client, d'où Kesh propose
  une facture (unitaire ou récapitulative) en brouillon. Les trois sortes s'y branchent (#240 pour les heures).
- **Le client est obligatoire, le projet facultatif** : le maçon qui va chercher des fournitures chez son fournisseur a un
  compte client, pas de projet.
- **Un projet n'est pas un compte analytique** (rectification du Project Lead) : un compte analytique analyse des
  éléments — des projets, mais aussi un département, une activité, un véhicule. Un projet est un objet métier (client,
  offre, étapes, statut) qui **porte** un compte analytique pour en connaître le rendement. Aujourd'hui Kesh confond les
  deux (les « projets » sont des comptes analytiques) : la séparation demande une migration qui garde les données
  existantes, en production.
- **Les étapes du projet suivent les points de l'offre**, et chaque étape porte son échéance de facturation (#230).
- **Projet sans offre** (régie) : permis, avec des **bons de livraison réguliers** pour éviter les litiges.
- **Plusieurs offres par projet dès le départ**, y compris les **avenants** demandés en cours de projet (un mur, une prise,
  un module non prévus) : chaque avenant est une offre complémentaire acceptée par le client, rattachée au projet.
- **Facturation d'une étape** : à la fin de l'étape, ou par **situation de travaux** (pourcentage d'avancement) ; les
  deux.
- **Menus** : l'actuel « Projets » devient « Comptes analytiques » ; « Projets » désigne le nouvel objet.
- **Les heures se livrent sur un bon** (rapport de travail) que le client signe : **PDF imprimé et signé** (décision du
  Project Lead), numérisé et joint comme pièce justificative (Epic 41).
- **Retenue de garantie** (décision du Project Lead) : le client retient un pourcentage (5 à 10 % dans le bâtiment)
  jusqu'à la fin du délai de garantie ; Kesh la gère : montant dû mais non exigible, visible au compte du client avec
  son échéance (« retenue, échue le … »), réclamée à l'échéance. Traitement comptable et TVA à cadrer avec un comptable.
- **Bons réguliers en régie** : proposition de l'orchestrateur — un avertissement (jamais un blocage) quand des heures
  d'un projet ne figurent sur aucun bon depuis un délai réglable.
- Ordre : Epic 72 (comptes clients, liste « à facturer », bons de livraison), puis offres et acomptes (#230, deux epics
  dans la même release), puis heures (#240).

## Points à cadrer au kickoff

- **Achats à compte et comptabilité** : un achat à compte n'est pas encore une facture ; le produit et la TVA naissent à
  la facture récapitulative (méthode convenue : TVA due sur la facture). Forme proposée : un **bon de livraison** (ou
  vente non facturée) par achat, rattaché au client, sans écriture ; la facture du mois les reprend et passe l'écriture.
  À confirmer par un comptable (conformité, P2).
- Génération des factures du mois : **proposée en brouillon**, jamais validée d'office ; lien avec l'Epic 70 (factures
  récurrentes, lot de la période).
- **Plafond de crédit** par client (avertir, ne pas bloquer ?).
- Acomptes et trop-perçus : un solde créditeur du client, imputé sur ses factures suivantes.
- Écarts de règlement (Project Lead, 2026-12-11, suite de #2050) : un client qui paie un peu moins peut voir le manque **reporté à son compte** au lieu d'une perte (#2055) ; un excédent peut devenir un **avoir client** (#1804, #471). Comptes du plan comptable suisse officiel des PME.
- Date d'arrêté du relevé ; relevé figé en PDF comme une facture ; rapprochement d'un paiement sur le total du relevé ;
  lien avec le règlement groupé existant.
- Le miroir côté fournisseurs (ce que nous leur devons) : dans cet epic, ou plus tard.
- Pas de caisse enregistreuse : Kesh n'est pas un logiciel de point de vente ; l'achat à compte se saisit à la main.

## Issues

- #1817 — relevé de compte (report du solde, imputation des paiements partiels).
- À rattacher au kickoff, après recherche : balance âgée, échéancier, acomptes.

## Fichiers et modules touchés (prévision)

`crates/kesh-db` (migrations, repositories), `crates/kesh-core` (imputation), `crates/kesh-api` (routes),
`crates/kesh-qrbill` (QR du relevé), `crates/kesh-report` (relevé PDF), `frontend/src/lib/features/` (contacts,
invoices, nouveau domaine), catalogues i18n, manuels FR.

## Reprise de l'existant (Project Lead, 2026-12-01 : « attention à la migration avec les comptes client »)

- Les **frais de rappel non encaissés** (#401, D27 et D28) s'affichent déjà sur la fiche de chaque facture (D31 de la 67-1b) : le compte client les reprend **depuis la même source** (`unpaidReminderFees`, le dernier rappel non annulé de chaque niveau), sans second calcul ni copie en base.
- Toute migration de l'epic (séparation du projet et du compte analytique, relevés, bons de livraison, acomptes) **reprend les données existantes en production sans perte** : factures ouvertes, règlements partiels, rappels et leurs frais, projets actuels devenus comptes analytiques. Elle se répète d'abord sur une copie peuplée par la version d'où l'on part (`scripts/recette-montee.sh`), et elle se trie au registre `POST_RESTORE_BACKFILLS` (import d'une sauvegarde antérieure).
- Une installation qui a déjà des rappels avec frais encaissés ou non doit montrer, après la mise à jour, **le même solde dû par client** que la somme de ses factures et de ses frais non encaissés avant la mise à jour : contrôle à écrire comme test de montée.

## Cadrage de la première tranche (2026-12-12)

*Rédigé le 2026-12-12 à la demande du Project Lead, en posture d'expert-comptable (brevet fédéral), sur `epic/72-comptes-clients` à `7ab9f7990`. Cadrage seulement : ni code, ni fiche de story, ni écriture sur GitHub. Les décisions des 2026-12-01 et 2026-12-11 ci-dessus restent en vigueur ; cette section les précise pour la première tranche. Page de décision : `kesh-gate-logs/e72/2026-12-12-cadrage-compte-client.html`.*

### Le besoin, tel que Guy l'a dit le 2026-12-12

« Savoir à quoi j'en suis avec chacun de mes clients, ce qu'il me doit, quelles sont les factures payées, partiellement payées, non payées, en retard, etc. J'aimerais pouvoir créer une facture indiquant les soldes à payer, avec une ligne par facture et sa référence. J'aimerais pouvoir réconcilier avec le paiement bancaire. »

Trois gestes : **voir** le compte d'un client ; **réclamer** ses soldes en un document ; **rapprocher** le paiement qui en résulte.

Guy y a ajouté le même jour un **plafond de crédit par client**, réglable, avec une valeur par défaut elle aussi réglable (point « plafond de crédit » des *Points à cadrer au kickoff* ci-dessus), et décidé que le relevé doit pouvoir s'étendre sur **plusieurs pages** (comme les factures, #1374).

### Conclusion comptable : le document des soldes est un relevé de compte, pas une facture

Une facture constate une livraison ou une prestation : à sa validation, Kesh passe `Débiteurs / Produit` et `Débiteurs / TVA due`. Les factures que le document récapitule ont **déjà** passé ces écritures. Un second document « facture » qui les reprendrait :

- compterait le **produit deux fois** et la **TVA deux fois** (le décompte TVA lit les factures émises) ;
- ferait naître une seconde créance pour la même dette, que le règlement devrait ensuite éteindre deux fois ;
- recevrait un numéro de la séquence des factures, qui doit rester continue et ne porter que des ventes.

Le bon document est le **relevé de compte** (en allemand *Kontoauszug*, l'extrait de compte que toute PME suisse envoie) : une **pièce d'information et de réclamation**, sans écriture, qui liste ce qui reste dû à une date d'arrêté et porte un bulletin QR pour le total. C'est ce que le fichier d'epic prévoyait déjà (besoin 2, #1817) ; le cadrage le confirme. La variante « ligne de report sur la facture suivante » de #1817 (un report informatif hors total) est écartée : elle mêle sur une même pièce une vente et une réclamation, rend la facture suivante illisible pour le décompte TVA du client, et ne sert pas le client qui ne reçoit plus de facture.

### Ce qui existe déjà, relevé au code

| Sujet | Ce que fait Kesh aujourd'hui | Où |
|---|---|---|
| Statut d'une facture | `draft`, `validated`, `cancelled` en base ; « payée » est la **projection** `paid_at` posée par le règlement qui solde | `crates/kesh-db/migrations/20260416000001_invoices.sql:33-34` ; `crates/kesh-db/src/entities/invoice.rs:34-44` |
| Statut de paiement affiché | `paid`, `partial`, `overdue`, `unpaid` ; **`partial` l'emporte sur `overdue`** (une facture payée en partie et échue s'affiche « partielle ») | `frontend/src/lib/features/invoices/invoice-helpers.ts:126-148` |
| Reste dû | `TTC − avoir émis − Σ règlements`, calculé, jamais stocké ; forme scalaire et forme jointe tenues d'accord par un test de parité ; arrondi au centime à l'affichage et aux comparaisons | `crates/kesh-db/src/repositories/invoice_settlements.rs:150` (`INVOICE_AMOUNT_DUE_DERIVED_SQL`), `:170` (`amount_due_to_centime`), `:633` (`amount_due`) |
| Règlements | table `invoice_settlements` : plusieurs règlements par facture (partiels admis), mode et contrepartie par règlement, solde d'un reste (`write_off` : escompte, frais bancaires, perte, arrondi), part de frais de rappel encaissée (`fee_amount`), ligne de créance propre dans une écriture groupée (`journal_entry_line_id`) | `crates/kesh-db/migrations/20260827000001_invoice_settlements.sql:49` ; `crates/kesh-db/src/entities/invoice_settlement.rs:21-56` |
| Trop-perçu sur une facture seule | **refusé, jamais écrit** (`PaymentAgainstDue::Overpayment`) | `crates/kesh-db/src/repositories/invoice_settlements.rs:177-195` |
| Lettrage | la facture et ses règlements se lettrent par document sur le compte débiteurs ; un seul compte débiteurs, **pas de sous-compte par client** | `crates/kesh-db/src/repositories/letterings.rs:1-20`, `:1734` (`sync_invoice_in_tx`) |
| Règlement groupé | une transaction pour **2 à 50** factures, **toutes soldées en entier** ; l'écart (moins ou plus) va au compte que l'utilisateur choisit, dans la limite du plafond de la société ; l'excédent couvre d'abord les frais de rappel, par identifiant de facture croissant. **Aucune facture ne peut y rester partiellement payée** | `crates/kesh-db/src/repositories/grouped_settlements.rs:38-40`, `:322` (`group_difference`), `:500` (`allocate_group_fees`), `:554` (`settle_invoices_in_tx`) |
| Ordre d'imputation | `imputation_order` : date d'exigibilité, puis date, puis identifiant — l'art. 87 CO, sans la règle proportionnelle de l'al. 2 | `crates/kesh-db/src/repositories/reconciliation.rs:421-426` |
| Fenêtre du rapprochement | une facture n'est proposée que si sa date d'ancrage (échéance ou dernier rappel) est au plus **30 jours** avant le paiement | `crates/kesh-db/src/repositories/reconciliation.rs:428-446`, `:679` |
| Référence QR des factures clients | Kesh **émet** une QRR (`000000` + société sur 7 chiffres + identifiant de facture sur 13 + contrôle) quand le compte principal a un QR-IBAN, sinon aucune référence | `crates/kesh-qrbill/src/validation.rs:180-204` ; `crates/kesh-api/src/routes/invoice_pdf_service.rs:437-461` |
| Lecture de cette QRR au rapprochement | ⚠️ **Absente.** L'import CAMT range bien la QRR dans `reference`, mais la note de référence d'une facture **client** ne compare que le **numéro de facture** (containment) ; la QRR n'est lue que pour les factures **fournisseur**. Un paiement par QR n'est reconnu que par son montant et le nom du payeur | `crates/kesh-import/src/types.rs:64-66` ; `crates/kesh-reconciliation/src/matching.rs:77-85` (client), `:88-104` (fournisseur), `:231-255` |
| Échéancier | `GET /api/v1/invoices/due-dates`, filtre par client (`contactId`) et par paiement (toutes, non payées, en retard, payées), totaux des restes dus | `crates/kesh-api/src/lib.rs:1370` ; `crates/kesh-db/src/repositories/invoices.rs:193` (`PaymentStatusFilter`), `:1066` (`due_dates_summary`) |
| Liste des factures | filtre par client ; **pas** de filtre par paiement (#1984, milestone v0.27.0, non commencé au code) | `crates/kesh-api/src/routes/invoices.rs:152-160` |
| Balance âgée | par client et par tranche (non échu, 1-30, 31-60, 61-90, 90+), sur le reste dû ; ne filtre pas les règlements par date | `crates/kesh-report/src/aged_receivables.rs:1-30`, `:113` ; `crates/kesh-api/src/lib.rs:1581` |
| Frais de rappel non encaissés | dernier rappel non annulé de chaque niveau, moins les frais encaissés ; une source, trois sites ; hors des livres (D27) | `crates/kesh-db/src/repositories/invoice_reminders.rs:87` (`UNPAID_FEES_JOIN_SQL`), `:198` (`unpaid_fees`) ; `crates/kesh-api/src/routes/invoices.rs:786` |
| Avoirs | **avoir total seulement**, un par facture, qui passe la facture en `cancelled` ; pas d'avoir partiel, pas de crédit client | `crates/kesh-db/src/entities/credit_note.rs:1-13` ; `crates/kesh-db/migrations/20260627000001_credit_notes.sql:57` |
| Postes ouverts | par **compte** (`/accounts/{id}/open-items`), non par client | `crates/kesh-api/src/lib.rs:1328` |
| Fiche de contact | **aucune** : le carnet n'a qu'une liste | `frontend/src/routes/(app)/contacts/+page.svelte` |

**Ce que Guy peut déjà faire** : ouvrir l'échéancier filtré sur un client et sur « non payées » ou « en retard », qui donne ses factures ouvertes et leur total ; lire la balance âgée par client ; ouvrir chaque facture pour voir réglé, reste dû et frais de rappel dus ; rapprocher un paiement partiel d'une facture, ou un paiement qui solde **exactement** plusieurs factures ; envoyer un rappel avec QR.

**Ce qui manque vraiment** : (1) une **vue par client**, solde et chronologie sur un seul écran ; (2) un **relevé** envoyable avec QR du total ; (3) l'**imputation d'un paiement sur plusieurs factures dont la dernière reste partielle** ; (4) la **lecture de la QRR** des factures clients au rapprochement, sans laquelle le paiement d'un relevé ne se reconnaîtrait pas non plus ; (5) un **solde créditeur** du client (trop-perçus, avoirs partiels), qui n'existe pas en données (#1804, #471, #2055 : hors de cette tranche).

*Constat à tracer* : le point (4) est un défaut de rapprochement indépendant des comptes clients (Kesh émet une référence qu'il ne relit pas). Aucune issue ne le couvre (recherche du 2026-12-12 sur « QRR rapprochement facture client », `--state all`) ; l'orchestrateur l'ouvre, P3, et la story 72-0 le traite. *(Annoté le 2026-12-12 : ouvert comme #2076, P2.)*

### Les règles comptables retenues

| Règle | Source |
|---|---|
| **R1.** Le relevé n'est pas une facture : aucune écriture à l'émission, aucun numéro de la séquence des factures, aucune TVA. Il récapitule des créances déjà comptabilisées. | CO art. 957a (principe de la pièce justificative : une opération, une pièce) ; LTVA art. 26 (seule la facture porte la TVA) ; usage |
| **R2.** Le relevé liste, à sa date d'arrêté, chaque facture validée non soldée du client : numéro, date, échéance, montant, déjà payé, reste dû (six colonnes, sans référence QR par ligne, décision de Guy du 2026-12-12 au soir) ; puis les frais de rappel réclamés et non encaissés, facture par facture ; puis le total. La date d'arrêté est le jour de l'émission (pas d'antidate : le reste dû à une date passée ne se calcule pas aujourd'hui). | usage ; décision du Project Lead du 2026-12-01 (besoin 2) |
| **R3.** Les avoirs ne figurent pas comme lignes : un avoir Kesh est total et annule sa facture, qui sort du relevé. Le solde créditeur d'un client (trop-perçu, avoir partiel) s'y ajoutera en déduction quand il existera en données. | `credit_note.rs:1-13` ; #1804, #471 |
| **R4.** Les frais de rappel figurent au relevé et dans son total, sur une ligne distincte par facture, avec la mention qu'ils ne sont dus qu'en vertu du rappel. Ils restent hors des livres jusqu'à leur encaissement. | D27 de #401 ; CO art. 106 (dommage ultérieur, base des frais de rappel) |
| **R5.** La référence du bulletin est une **QRR propre au relevé**, distincte de celles des factures : la QRR Kesh réserve ses six premiers chiffres, aujourd'hui `000000`, à un **type de pièce** (`000000` facture, inchangée à l'octet ; `000001` relevé). Sans QR-IBAN, le bulletin n'a pas de référence (comme la facture) et le numéro du relevé va dans la communication. | SIX, *Implementation Guidelines QR-facture* 2.2/2.3, § référence QR (27 chiffres, structure libre au créancier, chiffre de contrôle modulo 10 récursif) ; `validation.rs:180` |
| **R6.** Un paiement qui **désigne** une facture (sa QRR, son numéro) s'impute sur elle, même si un relevé est en cours. | CO art. 86 al. 1 (choix du débiteur au moment du paiement) |
| **R7.** Un paiement qui désigne le **relevé** s'impute sur les factures que le relevé liste et qui restent ouvertes, **les plus anciennes d'abord** (ordre de Kesh : exigibilité (`max(date, échéance)`), date, identifiant), **puis** sur leurs frais de rappel. Le relevé imprime cette règle ; le client qui ne la conteste pas l'accepte. | CO art. 86 al. 2 (imputation indiquée par le créancier) ; art. 87 al. 1 (dette échue la première) ; décision du Project Lead du 2026-12-01 |
| **R8.** L'ordre « factures puis frais » renonce à la faculté de l'art. 85 al. 1 CO (imputer d'abord sur les frais) : c'est le droit du créancier, et plus favorable au client. | CO art. 85 al. 1 |
| **R9.** Deux factures de même date d'exigibilité (`max(date, échéance)`, R-M10 de la 72-1) : Kesh les départage par date puis par identifiant (ordre d'enregistrement), non au prorata ; la règle imprimée au relevé (R7) en fait le choix annoncé du créancier. | CO art. 87 al. 2 ; art. 86 al. 2 |
| **R10.** Le rapprochement **propose** la répartition ; l'utilisateur la confirme ou la corrige ; Kesh ne crée ni règlement ni facture d'office, et ne tranche pas seul un cas douteux. | `CLAUDE.md`, « Un appariement automatique propose, il ne crée jamais » |
| **R11.** Le relevé est **figé** à l'émission (PDF et lignes) et ne se modifie plus. Une facture qu'il liste et qui est payée ou annulée ensuite sort du calcul de son reste ; l'écran montre le relevé « dépassé ». Un nouveau relevé s'émet à tout moment ; l'ancien reste une référence valable, que le client peut encore payer. | CO art. 958f (conservation des pièces) ; usage |
| **R12.** Un paiement de relevé **supérieur** à ce qui reste dû (une facture payée entre-temps) : l'excédent, dans la limite du plafond d'écart de la société, va au compte que l'utilisateur choisit ; au-delà, la transaction reste en attente, à traiter à la main, jusqu'à la livraison des trop-perçus (#1804). Un paiement **inférieur** solde les factures dans l'ordre de R7, la dernière restant partiellement payée. | décision du Project Lead du 2026-11-17 (règlement groupé) ; #1804 |
| **R13.** Le solde du client est la somme des restes dus de ses factures validées. Une écriture saisie à la main au compte débiteurs n'y figure pas (même limite que la balance âgée). | `aged_receivables.rs:15-24` |
| **R14.** **Plafond de crédit** : un défaut au niveau de la société, qui vaut un montant ou « aucun plafond » ; chaque client prend le défaut, une valeur propre ou « aucun plafond ». Le défaut d'une installation existante est « aucun plafond », et chaque client existant prend le défaut : la mise à jour ne change rien. | demande de Guy du 2026-12-12 ; usage (limite de crédit) |
| **R15.** **Encours** comparé au plafond = restes dus des factures validées non soldées **+** frais de rappel réclamés non encaissés **−** solde créditeur du client (trop-perçus, avoirs partiels, quand ils existeront en données : zéro dans cette tranche, R3). Les **brouillons n'y comptent pas** : ils ne sont pas des créances, peuvent ne jamais partir, et se modifient librement ; un plafond qu'un brouillon ferait dépasser alerterait sur une vente qui n'existe pas. Seule la facture **en cours de validation** s'ajoute à l'encours, au moment de sa validation. Un relevé n'ajoute rien (R1). | usage ; R1, R3, R4 |
| **R16.** Le dépassement déclenche une **alarme avec confirmation** (décision de Guy du 2026-12-12, Q10) : sur le compte du client (encours, plafond, dépassement), à la **validation** d'une facture qui ferait dépasser (alarme dans la confirmation, avec encours avant et après), et par un **filtre du carnet** « au-dessus du plafond ». La validation reste possible après confirmation ; la confirmation s'inscrit au journal d'audit. | décision de Guy du 2026-12-12 (Q10) ; `CLAUDE.md`, « signaler un contact proche, jamais bloquer » |
| **R17.** **Blocage manuel d'un client** (décision de Guy du 2026-12-12, Q10) : l'utilisateur peut bloquer un client ; la validation d'une facture d'un client bloqué est alors refusée par un code constant, jusqu'à ce qu'il le débloque. **Pas de validation forcée par l'Administrateur** : la variante du cadrage (refus automatique au-delà du plafond, levé par un forçage motivé) est écartée. Décidé par Guy le 2026-12-12 au soir : le Comptable et l'Administrateur le posent et le lèvent ; il n'empêche que la validation d'une facture ; un motif court est obligatoire, inscrit au journal d'audit et affiché sur la fiche du client. | décision de Guy du 2026-12-12 (Q10) |
| **R18.** Qui règle quoi : le **défaut de la société**, l'Administrateur (réglages de la société, comme les rappels) ; le **plafond d'un client**, le Comptable et l'Administrateur (ceux qui modifient un contact) ; le **blocage** d'un client (pose et levée), le Comptable et l'Administrateur ; l'encours et le dépassement se **lisent** par tous les rôles. | `crates/kesh-api/src/lib.rs:364` (`/company/dunning-settings` dans `admin_routes`), `:751` (`/contacts/{id}` dans `comptable_routes`) |

### Découpage : deux epics, le premier livrable seul et d'abord

L'ensemble (compte client, imputation répartie, lecture de la QRR, relevé, paiement du relevé, plafond de crédit) compte **treize stories** avec deux stories de solde, et deux migrations : bien plus que la semaine d'un epic. Il se coupe en deux.

**Epic 72 — Compte client (sans migration, release `c`)**, à livrer d'abord : il donne à Guy la vue par client et le rapprochement réparti, utiles sans relevé.

| Story | Contenu | Modules |
|---|---|---|
| **72-0-reference-qr-typee** *(story zéro)* | Le motif de la **référence typée** : `build_kesh_qrr` prend un type de pièce (facture `000000`, inchangée à l'octet ; relevé `000001`, réservé) et `build_qrr` garde sa signature ; `read_qrr` rend trois états (pas une QRR, QRR valide non Kesh, QRR Kesh : type, société, identifiant) ; la note de référence d'une **facture client** juge une QRR valide par son identité (désignation entière, note 1.0 ; 0.0 si elle ne désigne pas cette facture) **à la place** de la comparaison au numéro, qui ne vaut plus que pour une référence qui n'est pas une QRR. Corrige le constat (4). Tests : QRR des PDF figés identiques avant et après. | `kesh-qrbill`, `kesh-reconciliation` |
| **72-1-fiche-compte-client** | `GET /api/v1/contacts/{id}/account` : solde, ventilation non échu / en retard, factures ouvertes (numéro, date, échéance, TTC, réglé, reste dû, statut, frais non encaissés ; pas de référence QR, Q3), chronologie (facture, règlement, solde d'un reste, avoir, rappel) avec solde courant. Réemploie `INVOICE_AMOUNT_DUE_DERIVED_SQL` et `UNPAID_FEES_JOIN_SQL`, sans second calcul. Test de concordance : solde par client = ligne de la balance âgée. Tous rôles. | `kesh-db`, `kesh-report`, `kesh-api` |
| **72-2-ecran-compte-client** | La page du compte client (`/contacts/{id}`), selon la charte (panneau de page, 50 lignes) ; liens depuis le carnet, la facture, l'échéancier, la balance âgée ; statut « partiellement payée · en retard » affiché en entier (Q6). Recette visuelle. | `frontend` (`features/customer-accounts`, `contacts`), i18n, manuel |
| **72-3-imputation-repartie** | Fonction pure `kesh_core` d'imputation (R7 à R9) ; `settle_invoices_in_tx` admet que la **dernière** facture reste partielle quand le montant est inférieur au total ; refus constant au-delà du plafond (R12) ; proposition de répartition par l'API (pattern batch, `FailedProposal`). Dépend de #2050 (écart sur une facture seule, même plafond). | `kesh-core`, `kesh-db`, `kesh-api` |
| **72-4-repartition-au-rapprochement** | L'écran de rapprochement propose la répartition d'un paiement d'un client sur ses factures ouvertes, les plus anciennes d'abord, modifiable, confirmée par l'utilisateur. | `frontend` (`features/reconciliation`), i18n, manuel |
| **72-5-solde** | Story de solde de l'epic. | selon la dette |
| **72-6a-client-reste-client-refus** | Case « client » grisée et refus de la décocher tant que le contact a des factures émises (validées ou annulées par un avoir), brouillons exclus ; garde `409 CONTACT_CLIENT_HAS_INVOICES` dans `contacts::update`, décompte `clientInvoiceCount` ; sans migration. *(Née du découpage de la 72-6, 2026-12-14 ; ajoutée le 2026-12-13, décision Q1 de Guy sur la fiche 72-1.)* | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend` (`contacts`), manuel |
| **72-6b-validation-pose-role-client** | **Variante A** : valider une facture pose le rôle « client » au contact qui ne l'a pas (même transaction, `ensure_client_in_tx` avec verrou, audit, phrase à l'écran) ; jamais retiré automatiquement ; sans migration. **Dépend de la 72-6a.** *(Née du découpage de la 72-6, 2026-12-14 ; décisions de Guy du 2026-12-14.)* | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend` (`invoices`), manuel |
| **72-7-solder-compte-client** | Depuis l'écran du compte client, solder en perte sur débiteur, TVA corrigée, les factures ouvertes cochées (toutes par défaut, « tout ou partie »), par le mécanisme de solde existant ; frais de rappel non payés annulés avec ; Comptable et plus ; résumé avant confirmation ; journal d'audit ; sans migration ; dépend de 72-2. *(Ajoutée le 2026-12-13.)* | à préciser à la fiche, manuel |

Neuf stories *(six au cadrage, deux ajoutées le 2026-12-13, la 72-6 scindée en 72-6a et 72-6b le 2026-12-14)* ; **aucune migration** ; release `c` possible.

**Epic 105 — Relevé de compte et plafond de crédit (deux migrations additives, release `b`)**, *numéro retenu par Guy ; milestone v0.28.0* ; part après l'entrée de l'Epic 72 dans `main`, dont il emploie la référence typée, l'imputation et le calcul de l'encours (72-1). Ferme #1817. Le plafond y entre plutôt que dans l'Epic 72 parce qu'il porte une migration : l'Epic 72 reste une release `c`, et les migrations se regroupent dans une seule release `b`.

| Story | Contenu | Modules |
|---|---|---|
| **105-1-releve-modele-et-emission** | Migration ; émission d'un relevé (instantané figé des lignes de R2, numéro de sa propre séquence), aucune écriture ; audit ; sauvegarde, import d'installation, export de souveraineté. Rôle Comptable et Administrateur. | `kesh-db`, `kesh-api` |
| **105-2-releve-pdf-et-qr** | Le PDF figé du relevé et son bulletin QR (R5), la mention d'imputation (R7), la mise en page commune aux documents. **Sur plusieurs pages, sans borne** (décision de Guy du 2026-12-12 : un client aux nombreuses factures en retard produit un relevé long) : il **réutilise la pagination du rendu PDF posée par fix-1374** (#1374 : en-têtes répétés, « page n / N », totaux et section QR sur la dernière page ou sur une page à part), sans en créer une seconde. **Dépend de #1374.** | `kesh-qrbill`, `kesh-api`, `kesh-i18n` |
| **105-3-releve-ecran** | Émettre depuis le compte client, aperçu, liste des relevés du client, état « à jour / dépassé » (R11). Recette visuelle. | `frontend`, i18n, manuel |
| **105-4-paiement-du-releve** | Le rapprochement reconnaît la QRR d'un relevé et propose la répartition de R7 sur ses lignes encore ouvertes, hors de la fenêtre de 30 jours (ancrée sur la date du relevé) ; excédent et insuffisance selon R12. | `kesh-reconciliation`, `kesh-db`, `kesh-api`, `frontend` (`features/reconciliation`) |
| **105-5-plafond-credit-donnees** | Migration du plafond ; réglage du défaut (Administrateur) et du plafond d'un client (Comptable, Administrateur) ; encours de R15 servi par le compte client ; à la validation d'une facture, la réponse porte l'avertissement de dépassement (alarme avec confirmation, R16 ; refus, par un code constant, de la validation d'une facture d'un client bloqué, R17 ; pose et levée par le Comptable ou l'Administrateur, R18) ; filtre `overCreditLimit` de la liste des contacts ; audit. Ne dépend ni de #1374 ni de l'Epic 85 : peut partir en premier. | `kesh-db`, `kesh-api` |
| **105-6-plafond-credit-ecrans** | Réglage du défaut dans les paramètres (Rappels et crédit), champ du plafond sur la fiche du contact (« défaut de la société (CHF …) », « montant », « aucun plafond »), mention sur le compte client, avertissement dans la confirmation de validation d'une facture, filtre du carnet. Recette visuelle. | `frontend` (`contacts`, `settings`, `invoices`), i18n, manuel |
| **105-7-solde** | Story de solde. | selon la dette |

Sept stories, deux migrations. **Ordre** : 105-5 et 105-6 (plafond, sans dépendance externe), 105-1, puis 105-2 **après l'entrée de fix-1374 (#1374) dans `main`** et après l'Epic 85, puis 105-3 et 105-4, puis la solde. *(Annoté au kickoff du 2026-12-12 : l'envoi du relevé par e-mail entre comme 105-7, la solde devient 105-8, et le plafond porte aussi le blocage manuel d'un client ; voir « Epic 105 (esquisse) » en tête de fichier.)*

**Les trois clés du 2026-12-01** : `72-1-fiche-compte-client` est gardée (contenu précisé) ; `72-2-releve-de-compte` est remplacée par les stories 105-1 à 105-4 ; `72-3-achats-a-compte` sort de cette tranche (achats à compte, bons de livraison et projets : epic ultérieur, après la seconde tranche ci-dessous).

**Seconde tranche, hors de ce cadrage** : solde créditeur du client (trop-perçus #1804, **au plus tard fin janvier 2027**, Q4 ; avoir partiel #471), report du moins-payé au compte du client (#2055), frais restés dus (#1809), compte fournisseur miroir (Q9, plus tard), puis achats à compte. L'envoi du relevé par e-mail entre dans l'Epic 105 (Q7).

**Règle de splitting** : aucune story ne touche plus de cinq modules. La 105-4 en touche quatre ; la 72-3 change une règle de paiement (P1 si elle faute : paiement compté deux fois) et passe sous le protocole complet de revue, jamais une passe ciblée seule.

### Migrations et reprise des données de production

- **Epic 72** : aucune migration. Les QRR des factures déjà émises ne changent pas (type `000000`, test d'identité à l'octet sur des PDF figés).
- **Epic 105, plafond (105-5)** : une migration additive minime : `company_dunning_settings.default_credit_limit DECIMAL(19,2) NULL` (NULL = aucun plafond ; une société sans ligne de réglages de rappel n'a pas de plafond) ; `contacts.credit_limit_mode` (`default`, `custom`, `none`, défaut `default`, `NOT NULL`) et `contacts.credit_limit DECIMAL(19,2) NULL`, avec une contrainte : montant renseigné, et positif ou nul, si et seulement si `custom`. Colonnes avec défaut, aucune donnée écrite par une instruction : non breaking, rien au registre `POST_RESTORE_BACKFILLS` (à confirmer à la fiche, P7) ; ligne au tableau d'audit (P5). Le défaut « aucun plafond » rend la mise à jour sans effet visible. La table `company_dunning_settings` est choisie plutôt que `company_invoice_settings`, où la migration `20261214000001` de l'Epic 85 de Beat écrit.
- **Epic 105, relevé (105-1)** : une migration additive, datée au développement **après** celles de Beat (`20261214000001`, `20261215000001`) : tables `customer_statements` (société, client, numéro, date d'arrêté, total, champs du PDF figé, version) et `customer_statement_lines` (relevé, facture, nature `invoice` ou `reminder_fee`, montants figés), et une séquence de numérotation propre sur le modèle de `credit_note_number_sequences`. `CREATE TABLE` seulement : **non breaking**, pas de relèvement de `kesh_version_min_required`, aucune donnée écrite (rien à trier au registre `POST_RESTORE_BACKFILLS`, § P7, à confirmer à la fiche), une ligne au tableau de `docs/migrations-idempotence-audit.md` (P5), contrôle `migrations.len()` (P6). Les nouvelles tables entrent dans la sauvegarde, l'import d'installation et l'export de souveraineté.
- **Reprise sans perte** : aucune donnée existante n'est transformée ; le solde d'un client se calcule sur les mêmes sources qu'aujourd'hui (reste dû, frais non encaissés). Test de montée : sur une base peuplée par la version d'où l'on part (factures partiellement réglées, rappels avec frais encaissés ou non, avoirs, règlements groupés), le solde par client lu à la balance âgée plus les frais non encaissés est **identique** avant et après la mise à jour (`scripts/recette-montee.sh`). La release `b` porte en tête de ses notes la sauvegarde complète d'avant la mise à jour.

### Modules et fichiers touchés

`crates/kesh-qrbill/src/validation.rs` (référence typée) ; `crates/kesh-reconciliation/src/matching.rs` ; `crates/kesh-core` (imputation pure, nouveau module) ; `crates/kesh-db/src/repositories/` (`grouped_settlements.rs`, `reconciliation.rs`, nouveau dépôt du compte client, puis des relevés), `crates/kesh-db/migrations/` (Epic 105), `backup.rs`, `post_restore.rs` ; `crates/kesh-api/src/routes/` (`contacts.rs` ou nouveau fichier, `reconciliation.rs`, `reconciliation_group.rs`, `invoice_pdf_service.rs` pour le PDF du relevé), `crates/kesh-api/src/lib.rs`, `exports/csv_tables.rs` ; `frontend/src/lib/features/` (`customer-accounts` neuf, `contacts`, `reconciliation`), `frontend/src/routes/(app)/contacts/` ; pour le plafond : `crates/kesh-db/src/repositories/company_dunning_settings.rs`, `contacts.rs`, `crates/kesh-api/src/routes/contacts.rs` et la validation des factures (`routes/invoices.rs`), `frontend/src/lib/features/settings` (carte des réglages, que les Epics 81 à 83 de Beat touchent aussi dans `settings/+page.svelte`) ; catalogues i18n des quatre locales ; `docs/manual/fr/admin-manual` (réglage du défaut) et `docs/manual/fr/user-manual` (chapitres Factures, Rapprochement, nouveau chapitre « Compte client et relevé »).

### Recoupements

- **Epic 85 de Beat (documents ; migration `20261214000001` sur `company_invoice_settings`)** : le PDF du relevé (105-2) emprunte la mise en page commune des documents ; il part **après** l'Epic 85 et lit ses réglages. Aucun réglage du relevé ne s'ajoute à `company_invoice_settings` (séquence et réglages dans les tables du relevé) pour ne pas recouper sa migration. `group_settlement_max_difference`, lu par la 72-3, vit dans cette table : lecture seule.
- **#1374 (factures sur plusieurs pages, story fix-1374, en fiche, avant #1363)** : **la 105-2 dépend de #1374.** Elle pose la pagination du rendu PDF dans `kesh-qrbill` (en-têtes répétés, « page n / N », totaux et section QR en dernière page ou sur une page à part) ; le relevé la réemploie telle quelle, sans seconde pagination ni borne d'une page (décision de Guy du 2026-12-12). Si fix-1374 laisse un point propre au relevé (en-tête de colonnes des lignes de relevé, report de sous-total d'une page à l'autre), il se traite dans la 105-2 par le mécanisme de fix-1374, jamais à côté.
- **Epic 104 de Beat (comptabiliser et payer ; migration `20261215000001`)** : il a repris des 84-6a/b la **référence RF (SCOR)** et le montant ; la 72-0 touche le même fichier (`kesh-qrbill/src/validation.rs`) et la même notion (référence d'un bulletin). S'il touche `grouped_settlements.rs` ou `reconciliation.rs` côté fournisseur, la 72-3 et la 105-4 recoupent ses fichiers. À déclarer au kickoff par le message de synchronisation, liste des fichiers demandée à l'agent de Beat avant les fiches. Une référence SCOR du relevé sans QR-IBAN (Q2) attend l'Epic 104.
- **#2050** (écart sur une facture seule, P1, v0.27.0) : même plafond et même chemin d'acceptation que la 72-3, qui part après lui.
- **#1984** (filtre par paiement de la liste des factures, v0.27.0) : réemploie `PaymentStatusFilter` ; la 72-1 ne l'emploie pas (lecture seule) ; fichiers voisins (`routes/invoices.rs`).
- **Epic 103** (modules activables, v0.28.0) : la page du compte client et ses routes se classent dans le module « Facturation clients » (garde de couverture des routes) ; le premier arrivé le dit à l'autre.
- **Epics 98 et 100** (charte d'interface) : l'écran du compte client suit la charte (panneau de page, 50 lignes par page).

### Règles visibles à écrire au manuel

1. Ce qu'est le solde d'un client (somme des restes dus de ses factures validées) et ce qui n'y figure pas (écriture saisie à la main au compte débiteurs ; frais de rappel, affichés à part et hors des livres).
2. Les cinq statuts de paiement et leur définition, dont « partiellement payée · en retard » et « frais de rappel dus ».
3. Le relevé n'est pas une facture : aucune écriture, aucune TVA, aucun numéro de facture ; ce qu'il liste ; la date d'arrêté (le jour de l'émission) ; qui peut l'émettre ; il s'étend sur autant de pages qu'il faut, le bulletin QR sur la dernière page ou sur une page à part (mêmes règles que la facture, #1374).
4. La référence du relevé, et l'absence de référence sans QR-IBAN.
5. L'ordre d'imputation : un paiement qui désigne une facture s'impute sur elle ; un paiement du relevé s'impute sur les factures les plus anciennes, puis sur les frais de rappel ; deux factures de même exigibilité (la plus tardive de la date et de l'échéance), par date puis par identifiant (`imputation_order`).
6. Le relevé figé, « dépassé » quand une de ses factures est payée ou annulée ; un ancien relevé reste payable.
7. Paiement supérieur : l'excédent jusqu'au plafond va au compte choisi, au-delà la transaction reste en attente ; paiement inférieur : la dernière facture reste partiellement payée.
8. Le rapprochement propose la répartition, l'utilisateur la confirme ; rien n'est écrit sans lui.
9. Un paiement de relevé n'est pas limité par la fenêtre de 30 jours des factures.
10. Qui peut faire quoi : consulter le compte client (tous les rôles), émettre un relevé et confirmer une répartition (Comptable, Administrateur).
11. Le plafond de crédit : le défaut de la société (un montant ou aucun plafond, réglé par l'Administrateur), le choix par client (défaut, montant, aucun plafond, réglé par le Comptable ou l'Administrateur) ; ce que compte l'encours et ce qu'il ne compte pas (brouillons, relevés) ; où se voit le dépassement ; l'alarme avec confirmation, inscrite au journal d'audit ; le blocage manuel d'un client, qui le pose et ce qu'il refuse.

### Questions du cadrage (tranchées le 2026-12-12)

*Toutes tranchées par Guy le 2026-12-12 : voir « Décisions de Guy du 2026-12-12 » en tête de fichier, qui fait foi.
Le libellé d'origine est gardé ci-dessous pour mémoire.*

1. **Q1.** Le relevé de compte plutôt que la ligne « Solde de la facture xxx » sur la facture suivante (#1817) ? *Recommandation : le relevé ; #1817 se ferme avec l'Epic 105.*
2. **Q2.** Référence du relevé : QRR propre (type `000001`) avec QR-IBAN ; sans QR-IBAN, pas de référence et le numéro du relevé dans la communication, la référence RF venant avec l'Epic 104 de Beat ? *Recommandation : oui.*
3. **Q3.** Deux epics : 72 « Compte client » sans migration d'abord, puis le relevé (numéro 105 provisoire) ? *Recommandation : oui.*
4. **Q4.** Excédent au-delà du plafond : la transaction reste en attente jusqu'aux trop-perçus (#1804, seconde tranche), ou faut-il avancer #1804 dans cette tranche (deux stories et une migration de plus) ? *Recommandation : attendre.*
5. **Q5.** Frais de rappel inclus au total du relevé et dans son QR, imputés en dernier ? *Recommandation : oui.*
6. **Q6.** Une facture payée en partie et échue s'affiche « partiellement payée · en retard » (aujourd'hui « partielle » seulement) ? *Recommandation : oui, au compte client et à l'échéancier.*
7. **Q7.** Envoi du relevé par e-mail : seconde tranche (vos locataires le reçoivent sur papier) ? *Recommandation : seconde tranche.*
8. **Q8.** Date d'arrêté fixée au jour de l'émission, sans relevé antidaté ? *Recommandation : oui.*
9. **Q9.** Compte fournisseur miroir (ce que vous devez) : seconde tranche ou plus tard ? *Recommandation : plus tard, après les trop-perçus.*
10. **Q10.** Plafond de crédit dépassé : avertir sans bloquer, ou refuser la validation ? *Recommandation : avertir, jamais bloquer (règle de Kesh : signaler à la saisie, ne pas bloquer), l'avertissement passé outre allant au journal d'audit. Si vous choisissez le blocage : seul l'Administrateur force la validation, avec un motif audité ; un paiement, un avoir ou un plafond relevé lèvent aussi le refus.*
11. **Q11.** Les brouillons hors de l'encours, seule la facture en cours de validation s'y ajoutant ? *Recommandation : oui.*
12. **Q12.** Le plafond dans l'Epic 105 (avec le relevé, une seule release à migration), plutôt que dans l'Epic 72 (qui deviendrait une release `b`) ? *Recommandation : Epic 105, ses deux stories en tête.*
