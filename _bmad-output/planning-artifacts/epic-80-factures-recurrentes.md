# Epic 80 — Factures récurrentes : loyers, abonnements, cotisations

> **Remplacé** par `epic-80-baux-loyers.md` (recadrage du Project Lead du 2026-12-05) : gardé pour l'histoire. Ses clés de story ne sont pas au `sprint-status.yaml`.

*Né le 2026-12-03 du découpage de l'Epic 70 (décision du Project Lead du même jour) : il reprend les stories 70-2, 70-3
et 70-4. Branche à créer au kickoff, de `main` après l'entrée de l'Epic 70. **Release visée : après la v0.24.0
(provisoire).** **Porte une migration** (tables du contrat) : la release fait monter `b`, et la sauvegarde complète
d'avant la mise à jour est obligatoire. Issue principale : **#223** (P2), entière.*

## Objet

Produire chaque période les factures d'un contrat récurrent — loyers d'abord, puis abonnements de service, contrats de
maintenance, honoraires forfaitaires, cotisations d'association — au lieu de les recréer à la main. S'appuie sur les
prix datés et le type de produit de l'Epic 70.

## Décisions reprises de l'Epic 70

Elles sont écrites dans `epic-70-factures-recurrentes.md` (§ Décisions du Project Lead) ; rappel de celles qui
concernent ces stories.

- **D1 — clients seulement** ; les fournisseurs se budgètent (Epic 68).
- **D2 — le loyer seul suffit** ; décompte des charges à part (#877) ; indice hors périmètre.
- **D3 — une facture est toujours produite** ; son envoi est un réglage du contrat (aucun, papier, e-mail).
- **D4 — rien n'entre dans les livres sans geste de l'utilisateur** : « Préparer les factures de la période » crée des
  brouillons, validés en lot ; pas de tâche planifiée.
- **D5 — le prix retenu est celui de la période facturée** (acquis par l'Epic 70).
- **D7 — un produit par objet loué** ; un prix propre au contrat, qui l'emporte sur celui du produit, est à étudier à
  la fiche de la 80-1 (Q4).
- **D8 — prorata** de la première et de la dernière période ; changement de montant daté par l'historique des prix.
- **D9 — l'envoi par e-mail du lot** est prévu dès la première version, en option par contrat (story 80-2).
- **D10 — le contrat est générique dès le départ** (story 80-1).
- **D11 — deux migrations dans la même release** : celle de l'Epic 70 (70-1a) et celle de cet epic ; elles ne se
  regroupent plus nécessairement dans une seule release, l'Epic 70 sortant d'abord (v0.24.0).

## Stories (borne de six : quatre)

| Story | Objet |
|---|---|
| 80-1-contrats-recurrents (ex 70-2) | contrat : client, lignes, périodicité (mois, trimestre, semestre, année), début et fin, prorata, réglage d'envoi ; liste, suspension, résiliation ; **la migration** |
| 80-2-lot-de-la-periode (ex 70-3) | préparation du lot de brouillons, validation en lot, PDF papier, envoi par e-mail en option par contrat (D9) |
| 80-3-rapprochement-ordres-permanents (ex 70-4) | le rapprochement **propose** le lien d'un virement sans référence QR (débiteur, IBAN, montant) ; un montant différent se signale en paiement partiel ; sort la première si le temps manque |
| 80-4-solde | dette des stories de l'epic, plafonnée par un nombre d'issues fixé au kickoff |

## Dépendances

- **dépend de** : l'**Epic 70** (prix datés, type de produit, règle du prix à une date) ; l'Epic 66 (configuration de
  l'envoi par e-mail), dans `main` depuis la v0.22.0.
- **voisin de** : Epic 68 (budgets, versant fournisseur), Epic 69 (amortissements) ; #877 (décomptes de charges).
- **bloque** : rien.

## Section de lancement (à confirmer au kickoff)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, sous l'objet « [Kesh synchro] Epic 80 : début ».*

### Modules et fichiers touchés, par story (repris du tableau de l'Epic 70)

| Story | Modules (≤ 5) | Fichiers principaux |
|---|---|---|
| 80-1 | à établir à sa fiche ; au moins `kesh-db` (**migration** : tables du contrat), `kesh-api`, `kesh-core`, un domaine frontend neuf (`features/recurring-invoices`), `kesh-i18n` | — |
| 80-2 | à établir ; `kesh-db` (factures), `kesh-api`, `kesh-qrbill` (PDF du lot), `frontend/…/invoices`, `kesh-i18n` | — |
| 80-3 | à établir ; `kesh-reconciliation`, `kesh-api`, `frontend/…/reconciliation`, `kesh-i18n` | — |

La règle de splitting préventif s'applique à chaque fiche (plus de cinq modules, ou recyclage en validation).

### Migrations

- **80-1** : une migration (tables du contrat récurrent et de ses lignes), **annoncée dès maintenant** ; non breaking si
  seulement additive. La release fait monter `b` ; sauvegarde complète d'avant la mise à jour obligatoire (en tête des
  notes et au manuel d'administration). Éventuellement, la colonne `invoice_lines.product_id` (voir Q ci-dessous), à
  regrouper avec elle.

### Release visée

**Après la v0.24.0 (provisoire)** ; le numéro et la date se confirment au tag.

### Issues

**#223** (principale, entière). Les issues P3 et P4 peu coûteuses des modules touchés se déclarent au kickoff, pour
qu'aucune ne soit traitée deux fois.

### Points encore ouverts (repris de l'Epic 70)

- **Q4 — prix propre au contrat** (D7, « à étudier à la fiche ») : relève de la 80-1.
- **Colonne `invoice_lines.product_id`** (option (c) de la question Q4 de la 70-1b ; décision DP11 du Project Lead du
  2026-12-02, qui retient pour l'Epic 70 l'option (a)). Une ligne de facture ne garde pas aujourd'hui l'article dont
  elle vient : l'avis de DP6 ne vaut que pour les lignes prises au catalogue dans la même saisie, et cette limite
  s'écrit au manuel. Persister l'article dans la ligne étendrait l'avis aux brouillons rouverts et servirait le contrat
  récurrent ; ce serait une migration additive, à regrouper avec celle de la 80-1. À trancher à la fiche de la 80-1.

## Manuel

Toute règle visible (périodicité, prorata, refus, droits, envoi) s'écrit au manuel (décision de Guy du 2026-12-01) ;
chaque fiche porte sa tâche « manuel ».
