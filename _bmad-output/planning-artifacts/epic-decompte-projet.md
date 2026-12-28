# Epic du décompte (numéro à attribuer) — projet

*Projet du 2026-12-26. Chantier **C** du module « baux, loyers et charges » ; il suit l'epic des charges
(`epic-charges-projet.md`). Modèle de données : `modele-baux-charges.md`, § 4.4, 5 et 6. Ce fichier est un projet : les
fiches viendront plus tard, le numéro de l'epic et sa release sont à attribuer par le Project Lead. Issue : **#877**.*

**Échéance.** Le décompte d'une période close au 31 décembre 2026 se remet avant le 30 juin 2027. Cible proposée :
dans `main` en avril 2027, pour laisser au moins deux mois à la préparation du premier décompte.

## Objet

**Calculer la part de chaque locataire** dans les coûts d'une période, la montrer dans un **aperçu**, produire le
**décompte imprimé**, puis, à la **remise**, geler le décompte, passer l'écriture d'imputation des acomptes et préparer
la facture de chaque bail. Rien n'est écrit dans les livres avant la confirmation de l'utilisateur.

## Décisions en vigueur

Décisions du Project Lead du 26 décembre 2026.

- **Kesh calcule la répartition**, pour sortir un décompte précis en cas de contestation ; la part saisie à la main
  n'est que le repli.
- **Les coûts restent en charges** ; le décompte crée un produit « frais refacturés ». Les comptes de l'acompte et des
  frais refacturés sont des réglages de la société.
- **Le décompte est une facture séparée** de celles du loyer.
- **Un acompte compte pour la période de décompte où sa facture commence.** Seuls les acomptes facturés comptent, non
  les acomptes encaissés.
- **Solde en faveur du locataire** : il reste au passif et se rembourse **par virement** ; pas d'avoir.
- **Part d'un objet sans bail, d'une rubrique non convenue, d'un bail au forfait ou « charges comprises »** : calculée,
  puis laissée au bailleur.
- **Relevés saisis par occupant** : index de début et de fin, numéro du compteur.
- **Le décompte ne dépend d'aucun projet.**
- **Kesh n'écrit aucun courrier** ; il produit le décompte et sa mention, modifiable.
- **Aperçu avant toute écriture** ; avis plutôt que refus, sauf pour modifier un décompte déjà remis.

**À trancher avant les fiches.** L'Epic 80 ne fige rien dans les montants datés d'un bail (`lease_amounts`), avec audit de
la modification (décision du 2026-12-26). Le décompte lira le **régime des charges daté** de ces lignes : un régime passé,
récrit après coup, changerait le calcul d'une période non encore remise. À revoir ici, avec les occupants à retenir : un
bail archivé compte dès qu'il a une facture de loyer non annulée.

## Stories (projet)

| Story | Objet | Modules (≤ 5) | Migration |
|---|---|---|---|
| C-1a calcul pur | occupants d'un objet sur la période, découpés par bail, par régime et par date d'effet d'une rubrique ; bases selon la clé ; poids dans le temps, au jour ou par coefficients ; parts arrondies, écart d'arrondi au bailleur ; acomptes repris ; solde | `kesh-core` | non |
| C-1b brouillon et aperçu, serveur | calcul lancé sur une période en brouillon ; relevés par occupant ; part saisie à la main en repli ; avis de l'aperçu | `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : les quatre tables du décompte calculé |
| C-2a aperçu, écran | par rubrique, puis par bail ; saisie des relevés ; avis ; rien n'est écrit avant la confirmation | frontend, `kesh-i18n` | non |
| C-2b décompte imprimé | PDF par bail : immeuble et bailleur, période, pièces de chaque rubrique, clé, base totale et valeur de l'unité, base et dates du locataire, index et numéro du compteur, prix de référence, acomptes facturés, solde, délai, mention | `kesh-api`, `kesh-qrbill` ou le module des PDF, `kesh-i18n` | non |
| C-3a remise | gel du décompte ; écriture d'imputation des acomptes ; facture de décompte de chaque bail, bail terminé compris ; annulation et décompte de remplacement | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | non |
| C-3b remise, écran | remise, liste des décomptes, rappel « à remettre avant le… », soldes à rembourser et leur rattachement au virement | frontend, `kesh-i18n` | non |
| C-4 solde | dette de l'epic, plafond à fixer au lancement | selon la dette | non |

Sept stories. **C-3a change une règle comptable** et touche quatre modules : elle se coupe (gel et factures d'un
côté, annulation de l'autre) au premier recyclage de sa validation.

### Règles visibles à écrire au manuel, par story

- **C-1a et C-1b.** Comment une part se calcule, clé par clé, avec un exemple chiffré ; la somme des parts égale le
  coût, l'écart d'arrondi va au bailleur ; les cas où la part reste au bailleur et leur raison ; un changement de
  régime en cours de période découpe l'occupation ; une rubrique n'est due qu'à partir de sa date d'effet ; pour un
  décompte de moins de douze mois, les coefficients se rapportent à ceux des mois de la période, et une période aux
  coefficients tous nuls se partage au jour ; les acomptes repris sont les acomptes facturés dont la facture commence
  dans la période, y compris pour un trimestre à cheval ; une période à cheval sur deux exercices demande une écriture
  de fin d'année à la main.
- **C-2a.** Chaque avis de l'aperçu et sa cause : surface ou volume manquant, coefficients dont la somme n'est pas
  cent, relevé manquant à un changement d'occupant, compteur dont la vérification est échue, clé changée depuis le
  décompte précédent, locataire parti sans adresse à jour, décompte préparé après le délai de remise.
- **C-2b.** Ce que le décompte imprimé contient ; la mention et où elle se modifie ; Kesh n'écrit pas la lettre
  d'accompagnement.
- **C-3a et C-3b.** Un décompte remis ne se modifie plus : **refus** ; on l'annule et on le refait ; l'annulation est
  refusée sous exercice clos ou période verrouillée ; ce que la remise écrit dans les livres, régime par régime ; un
  solde en faveur du locataire reste au passif jusqu'au virement, et comment rattacher ce virement ; le cas d'un bail
  soumis à la TVA par option.

## Section de lancement (projet)

### Périmètre

Le calcul, l'aperçu, le décompte imprimé, la remise et son annulation, le suivi des soldes à rembourser. Hors
périmètre : tout courrier ; l'intérêt moratoire ; les mécanismes propres à un canton qui ne sont pas des valeurs
(séparation calculée du chauffage et de l'eau chaude, étalements) ; la méthode des coûts effectifs de l'électricité
produite sur place ; l'entrée d'un remboursement dans le fichier de paiement.

### Modules et fichiers touchés

`kesh-core` (calcul pur), `kesh-db` (migration, entités, dépôts, sauvegarde), `kesh-api` (routes, PDF, export, audit),
le module des PDF, `kesh-i18n`, le frontend. La remise passe par le dépôt des factures et par celui des écritures :
domaines partagés avec les epics de la TVA.

### Migrations

Une : les quatre tables du décompte calculé. Ajouts seuls, aucune donnée écrite, non breaking. La release fait monter
`b` ; sauvegarde complète d'avant la mise à jour.

### Release visée

À fixer par le Project Lead ; cible proposée : avril 2027.

### Dépendances

- **Dépend de** : l'epic des charges dans `main` ; l'Epic 117 (acomptes, numéro provisoire) dans `main`, pour le régime
  de l'acompte et les comptes de la société. Sans lui, le décompte ne vaut que pour le régime « au décompte, sans
  acompte ».
- **Bloque** : rien.
- **Voisins** : les epics de la TVA du contributeur ; l'epic des pièces justificatives.

### Issues

**#877** : le corps de la PR de cet epic la ferme, si le Project Lead juge qu'elle est entièrement couverte.

## Questions au Project Lead

| N° | Question | Recommandation |
|---|---|---|
| C-Q1 | Le remboursement par virement se fait-il depuis la banque, Kesh suivant le solde « à rembourser » et le rattachant à la sortie bancaire ? | **Oui pour la première version.** Le fichier de paiement de Kesh ne porte que des factures fournisseur ; y faire entrer un remboursement touche la garde contre les doubles virements et mérite sa propre story, plus tard. |
| C-Q2 | La facture de décompte porte-t-elle une seule ligne, le solde, le détail vivant sur le décompte imprimé ? | **Oui** : Kesh n'admet pas de ligne négative. *Variante à étudier avant le lancement* : la facture porte les parts entières, et les acomptes la règlent en partie depuis le compte de passif ; elle supprime l'écriture d'imputation, mais il faut vérifier que le PDF et la QR-facture annoncent alors le reste dû. |
| C-Q3 | Un décompte sous exercice clos peut-il s'annuler ? | **Non : refus**, comme toute écriture dans un exercice clos. |
| C-Q4 | Le premier décompte, pour 2026, se fait-il dans Kesh ? | Seulement si les coûts et les relevés de 2026 s'y saisissent après coup, et si les rubriques étaient convenues pour 2026 ; sinon la part calculée reste au bailleur. |

## Questions au contributeur de la TVA

1. **Acompte sur un compte de passif.** L'écriture d'imputation du décompte, qui passe l'acompte du passif au produit,
   reste-t-elle sans TVA, celle-ci ayant été déclarée avec la facture de l'acompte ?
2. **Solde en faveur du locataire d'un bail optionné.** Quelle correction de TVA, et par quel document, puisque Kesh
   n'émet pas d'avoir sans facture ?
3. **Électricité revendue au compteur** par un bailleur assujetti : code propre à la ligne de consommation de la
   facture de décompte ?

## Risques

| Risque | Parade |
|---|---|
| La date du 30 juin 2027. | Lancer le chantier dès l'entrée de l'epic des charges dans `main` ; C-1a, calcul pur, peut commencer avant. |
| La remise écrit dans les livres : une part fausse est une écriture fausse. | Calcul pur éprouvé sur l'exemple chiffré du modèle et sur des cas limites ; aperçu obligatoire ; gel ; annulation par contre-passation. |
| Un bail n'a pas de base contractuelle pour une rubrique. | Hors de Kesh. Le calcul laisse la part au bailleur tant que la rubrique n'est pas convenue. |
| Un locataire parti n'a plus d'adresse à jour. | Avis à l'aperçu ; la facture va à l'adresse du contact. |
| L'effacement d'une écriture rattachée à un coût ou à un remboursement. | Le coût garde sa copie ; le solde repasse à « à rembourser ». |
