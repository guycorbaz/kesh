# Epic 70 — Factures récurrentes : loyers, abonnements, cotisations

*Ouvert le 2026-11-29 à la demande du Project Lead (cadrage oral du même jour). Branche `epic/70-factures-recurrentes`,
partie de `main` à `287deea33` (la v0.20.1). **Échéance : fin décembre 2026** (factures de janvier 2027) — release
visée le **vendredi 2026-12-18**, kickoff le mardi 2026-12-01. **Porte une migration** : la release fait monter `b`, et
la sauvegarde complète d'avant la mise à jour est obligatoire. Issue principale : #223 (P2).*

## Objet

Produire chaque période les factures d'un contrat récurrent — loyers d'abord, puis abonnements de service, contrats de
maintenance, honoraires forfaitaires, cotisations d'association — au lieu de les recréer à la main.

## Décisions du Project Lead (2026-11-29)

- **D1 — clients seulement.** Les factures récurrentes des fournisseurs restent hors de l'epic : c'est au fournisseur de
  les envoyer ; elles se **budgètent** (Epic 68, lignes récurrentes).
- **D2 — le loyer seul suffit.** Les acomptes et le **décompte des charges** font l'objet d'une autre facture et d'un
  module à planifier à part (#877). L'adaptation du loyer à un indice reste dehors.
- **D3 — une facture est toujours produite**, pour la trace comptable et le suivi des paiements ; son **envoi est un
  réglage du contrat** : aucun, papier (PDF à imprimer dans le lot), e-mail plus tard. Beaucoup de payeurs ont un ordre
  de virement permanent.
- **D4 — rien n'entre dans les livres sans geste de l'utilisateur** (règle « un appariement automatique propose ») : un
  bouton « Préparer les factures de la période » crée les **brouillons** du lot, validés en lot ; pas de tâche planifiée.
- **D5 — les prix vivent dans les produits, avec un historique daté** : un prix porte sa date de validité ; le prix
  retenu est celui de la **période facturée** (non du jour de préparation), **pour tout produit**, factures ordinaires
  comprises ; une facture émise garde le prix de son émission.
- **D6 — type de produit**, liste **fixe tenue dans le code** : marchandise, service, loyer, abonnement, cotisation,
  autre. Le type porte des valeurs **proposées** à la saisie (compte de produit ; pour un loyer, TVA « exclu », art. 21
  LTVA, sauf option). Stocké en **code texte vérifié par Kesh, jamais un `ENUM`** : un type neuf = une release `c`, sans
  migration ; une garde vérifie que chaque type a ses libellés dans les quatre locales. Les produits existants migrent
  en « autre », sans deviner. Une catégorie libre, sans comportement, pourra s'ajouter plus tard.
- **D7 — un produit par objet loué** (« Loyer, appartement 1 ») ; un prix propre au contrat, qui l'emporte sur celui du
  produit, est à étudier à la fiche.
- **D8 — prorata** de la première et de la dernière période ; **changement de montant daté** par l'historique des prix.

## Stories proposées (borne de six)

| Story | Objet |
|---|---|
| 70-1-produits-types-et-prix-dates | types de produit (D6) et historique daté des prix (D5) ; **la migration** ; première story (décision du Project Lead) |
| 70-2-contrats-recurrents | contrat : client, lignes, périodicité (mois, trimestre, semestre, année), début et fin, prorata, réglage d'envoi ; liste, suspension, résiliation |
| 70-3-lot-de-la-periode | préparation du lot de brouillons, validation en lot, PDF papier |
| 70-4-rapprochement-ordres-permanents | le rapprochement **propose** le lien d'un virement sans référence QR (débiteur, IBAN, montant) ; un montant différent se signale en paiement partiel ; sort de la release la première si le temps manque |
| 70-5-solde | dette des stories de l'epic |

## Dépendances

- **dépend de** : Epic 66 (configuration de l'envoi par e-mail, pour l'envoi plus tard) ;
- **voisin de** : Epic 68 (budgets : versant fournisseur), Epic 69 (amortissements, à venir) ; #877 (décomptes de charges).

## Issues

#223 (principale) ; une issue neuve pour l'historique daté des prix des produits, à ouvrir au kickoff.
