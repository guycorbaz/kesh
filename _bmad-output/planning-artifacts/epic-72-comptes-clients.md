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

## Points à cadrer au kickoff

- **Achats à compte et comptabilité** : un achat à compte n'est pas encore une facture ; le produit et la TVA naissent à
  la facture récapitulative (méthode convenue : TVA due sur la facture). Forme proposée : un **bon de livraison** (ou
  vente non facturée) par achat, rattaché au client, sans écriture ; la facture du mois les reprend et passe l'écriture.
  À confirmer par un comptable (conformité, P2).
- Génération des factures du mois : **proposée en brouillon**, jamais validée d'office ; lien avec l'Epic 70 (factures
  récurrentes, lot de la période).
- **Plafond de crédit** par client (avertir, ne pas bloquer ?).
- Acomptes et trop-perçus : un solde créditeur du client, imputé sur ses factures suivantes.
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
