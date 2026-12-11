# Epic 72 — Comptes clients : ce que chaque client doit, son relevé, ses achats à compte

*Ouvert le 2026-12-01 à la demande du Project Lead. Branche `epic/72-comptes-clients`, partie de `main` à `0865ab9f7`
(la v0.22.0). **Kickoff à faire** : périmètre, découpage, release, issues retenues. **Vient après #401** (frais de
rappel, décision D27 : frais comptabilisés à l'encaissement), qu'il prolonge. Ne tient pas en une release : à découper
au kickoff en deux ou trois epics de six stories au plus. **Portera des migrations** : chaque release qui en porte fait
monter `b`, et la sauvegarde complète d'avant la mise à jour est obligatoire.*

## Objet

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
- **Retenue de garantie** (décision du Project Lead) : le client retient un pourcentage (5 à 10 % dans le bâtiment)
  jusqu'à la fin du délai de garantie ; Kesh la gère : montant dû mais non exigible, visible au compte du client avec
  son échéance (« retenue, échue le … »), réclamée à l'échéance. Traitement comptable et TVA à cadrer avec un comptable.
- **Bons réguliers en régie** : proposition de l'orchestrateur — un avertissement (jamais un blocage) quand des heures
  d'un projet ne figurent sur aucun bon depuis un délai réglable.
  Project Lead), numérisé et joint comme pièce justificative (Epic 41).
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
