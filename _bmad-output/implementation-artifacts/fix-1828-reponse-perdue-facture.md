# Correctif : à la modification d'une facture client, une réponse perdue n'est plus un échec (#1828)

Status: draft

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers). La 0.32.0 en intégration (`08dea5c20`) porte le même
défaut. Aucune passe de validation à ce jour.*

Issue : **#1828** (P2, `bug`, milestone v0.33.0). Commits : `refs #1828`, aucun mot-clé de fermeture. **Ni migration, ni changement
d'API, ni ligne de serveur.** Modèle : la 73-1c (#986), qui a réglé le même défaut pour la facture fournisseur. À développer
**après la reprise de la 0.32.0**, qui modifie le même formulaire.

## Récit

En tant qu'utilisateur qui corrige un brouillon de facture sur une connexion instable,
je veux que Kesh me dise si ma correction est enregistrée,
afin de ne pas la croire perdue, ni la perdre en rechargeant.

## Cause (relue au code)

**IF** = `frontend/src/lib/components/invoices/InvoiceForm.svelte`.

1. La réponse du `PUT` se perd après l'écriture. Le `catch` ne reconnaît une issue inconnue **qu'à la création** : `if (!invoice &&
   isSettlementOutcomeUnknown(err))` (IF 1310). À la modification, l'erreur tombe dans `showServerRefusal` : Kesh annonce un échec.
2. L'utilisateur enregistre de nouveau. Le formulaire a gardé l'ancienne version (IF 1301) ; le serveur a la nouvelle et rend `409
   OPTIMISTIC_LOCK_CONFLICT` (`crates/kesh-db/src/repositories/invoices.rs` 2001-2013).
3. La fenêtre « Cette facture a été modifiée ailleurs » s'ouvre (IF 1316-1319, 2211-2247). C'est faux : c'est son propre envoi. *Recharger*
   remplace tout le formulaire (`reloadFromServer`, IF 1501) et efface ce qu'il a tapé depuis.

**Aucune donnée n'est faussée** : la version garde chaque envoi, le second ne s'écrit jamais deux fois. Le manuel reconnaît le défaut
(`facturation.tex` R1828, R1829).

## Décisions

- **D1 — Issue inconnue à la modification** : un avis, ni échec ni gel. « La réponse de Kesh n'est pas arrivée. Votre modification est
  peut-être enregistrée. Vous pouvez enregistrer de nouveau sans risque. » Le bouton reste actif : la version protège. *Plus simple que
  la facture fournisseur, qui fige puis demande de « reprendre la saisie » : ce geste n'apporte rien quand le renvoi est sûr.*
- **D2 — Refus de version ou d'état** (`OPTIMISTIC_LOCK_CONFLICT`, `ILLEGAL_STATE_TRANSITION`) : Kesh **relit** la facture et juge, dans cet ordre :
  1. elle n'est plus un brouillon → avis et lien vers la facture, formulaire figé ;
  2. elle égale ce qui vient d'être envoyé → « La facture porte déjà ces valeurs : votre modification est enregistrée. », lien, formulaire figé ;
  3. elle diffère → avis qui **nomme les champs qui diffèrent**, sans leurs valeurs, et lien ; la saisie reste, la version relue est
     adoptée, et le prochain *Enregistrer* remplace ce qui est enregistré. L'avis le dit.
- **D3** — La règle vaut pour **tout** conflit, précédé ou non d'une réponse perdue. Rien n'est renvoyé de soi-même, aucune fusion champ par
  champ, la saisie n'est jamais remplacée.
- **D4 — Relecture en échec** : la fenêtre actuelle sert de repli, avec un texte qui n'accuse plus personne : « Cette facture a changé
  depuis que vous l'avez ouverte. » *Recharger* y reste.
- **D5 — Comparaison** : une fonction pure `invoiceDifferences(relue, envoyée)` dans `frontend/src/lib/features/invoices/`, sur les seuls
  champs du `PUT`, **sous la forme que le serveur range** :

| Champ | Égalité |
|---|---|
| client, compte analytique | même identifiant ; absent = `null` |
| date | même texte |
| échéance | vide envoyée = la date de la facture (`routes/invoices.rs` 1420) |
| conditions de paiement | textes rognés, vide = `null` (`validate_payment_terms`, 998) |
| autoliquidation | `null` envoyé = proposition de Kesh : **ne compte pas** |
| lignes | même nombre, même ordre, même type ; description ; pour une ligne chiffrée : quantité et prix **en valeur**, compte, type de prix |
| TVA d'une ligne | code envoyé : même code, taux non comparé (le serveur le recalcule) ; code vide : même taux, code relu non comparé (le serveur a pu le proposer) |

  Une valeur illisible est « différente » : le doute ne dit jamais « déjà enregistrée ». L'article d'une ligne (`productId`) n'est pas
  relu par l'API et ne se compare pas.
- **D6** — `SupplierInvoiceNotice.svelte`, déjà employé par IF, sert d'avis. `sameDecimal` et `trimmedOrNull`
  (`supplier-invoice-form.ts` 1062-1090) sont exportées ou déplacées dans `shared`, non recopiées.

## Critères d'acceptation

1. Modification écrite, réponse perdue (coupure, délai, 5xx) : l'avis de D1, aucun message d'échec, saisie intacte, bouton actif.
2. Puis *Enregistrer* : « déjà enregistrée », lien vers la facture dans un nouvel onglet, formulaire figé, un seul `PUT` de plus, **aucun
   « modifiée ailleurs »**.
3. Réponse perdue **avant** l'écriture, puis *Enregistrer* : la modification passe, comme un enregistrement ordinaire.
4. Réponse perdue, saisie retouchée, puis *Enregistrer* : l'avis nomme les champs retouchés ; un clic de plus enregistre la saisie.
5. Facture réellement changée par un autre : même avis, champs nommés ; rien n'est écrasé sans un nouveau clic.
6. Facture validée ou annulée entre-temps : avis « n'est plus un brouillon » et lien ; plus aucun envoi possible.
7. Égalité reconnue pour : échéance laissée vide, ligne sans code à qui le serveur en propose un, taux recalculé, `1` contre `1.0000`,
   ligne de texte, case d'autoliquidation non touchée.
8. Relecture en échec : fenêtre de repli, saisie intacte.
9. Une facture de loyer et une facture émise ailleurs, en brouillon, suivent le même chemin.
10. La création n'est pas touchée : son avis, son gel et *Réessayer* (facture émise ailleurs) restent.
11. Un refus expliqué (taux, champ manquant) reste un refus, au même endroit.
12. Pendant la relecture, un second envoi est impossible. Quitter la page n'affiche rien après coup.

## Tâches

- [ ] **T0 — Reprise.** Relire IF après la 0.32.0 et vérifier chaque ligne du tableau de D5 au serveur, preuve citée au Change Log.
- [ ] **T1 — Tests d'abord, rouges** :
  - `invoiceDifferences` : un test par ligne du tableau, dans les deux sens (égal, différent) ;
  - `InvoiceForm.test.ts` : AC 1 à 12. Les tests qui ouvrent la fenêtre de conflit (593, 762, 924, 1604, 1862, 2067, 2319, 2394, 2801)
    éprouvent la relecture par *Recharger* : les garder sur le repli de D4, en faisant échouer la première relecture.
- [ ] **T2 — Comparaison** (D5, D6).
- [ ] **T3 — Formulaire** (D1 à D4) : garder l'envoi exact pour le comparer ; adopter la seule version relue ; annonce au lecteur d'écran.
- [ ] **T4 — Textes**, quatre langues : quatre avis, les noms des champs (réemployer les libellés du formulaire), le repli de D4.
  Recompter `sitesTotal` ; accorder `ecrans-facture-i18n.test.ts` et le commentaire d'`unknown-outcome.ts` (70-74, #986 y est dite à venir).
- [ ] **T5 — Mutations**, chacune rouge : garde `!invoice` remise ; ordre de D2 inversé ; échéance vide « différente » ; code proposé
  « différent » ; valeur illisible « égale » ; version non adoptée ; saisie remplacée par la relue.
- [ ] **T6 — E2E** : `invoice-edit-lost-reply.spec.ts`, sur le modèle de `supplier-invoice-edit-lost-reply.spec.ts` (le serveur reçoit, la
  réponse est jetée) : AC 1, 2 et 4.
- [ ] **T7 — Manuel**, `docs/manual/fr/chapitres/utilisateur/facturation.tex` (le `.tex` seul) : réécrire R1828 et R1829 — ce que dit
  l'avis, que renvoyer est sans risque, les trois issues d'une relecture, que *Enregistrer* remplace alors ce qui est enregistré.
  Chercher « Conflit de version » et « modifiée ailleurs » dans les manuels.
- [ ] **T8 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt : les quatre avis et le repli.
- [ ] **T9 — Gates** : ciblés pendant la boucle ; gate complet et E2E complet au dernier commit de code.

Trois modules : `components/invoices` avec `features/invoices`, `features/supplier-invoices` (deux fonctions partagées), `kesh-i18n`.

## Autres écrans à regarder, sans les traiter

Relevé par recherche des conflits de version **sans relecture comparée** ; chacun reste à confirmer avant d'ouvrir une issue.

- **Même défaut probable** : écriture manuelle (`JournalEntryForm.svelte` 1280-1318) ; article (`products/+page.svelte` 647, 690 ; voisin de
  #1371, qui ferme le formulaire) ; comptes (`accounts/+page.svelte`) ; niveaux de rappel (`settings/dunning`) ; réglages de facturation
  (`settings/invoicing`) ; utilisateurs (`users`).
- **À moitié** : bail (`LeaseForm.svelte` 459-462) : dit « peut-être enregistrée » et offre *Recharger*, mais un second envoi dit « modifiée ».
  Immeubles, codes et activités de TVA : à vérifier.
- **Déjà réglés** : facture fournisseur, contacts, comptes bancaires, comptes analytiques, société.

## Angles morts assumés

- **A1** — Un autre utilisateur a enregistré exactement les mêmes valeurs : Kesh dit « votre modification est enregistrée ». Le résultat est
  celui qu'on voulait.
- **A2** — Une ligne envoyée sans code de TVA, à qui un autre a donné un code du même taux : la différence n'est pas nommée.
- **A3** — Une case d'autoliquidation non touchée, changée par un autre : de même.
- **A4** — Un premier envoi très lent peut s'écrire après le second : l'un des deux est refusé, jamais les deux écrits.
- **A5** — Deux conflits de suite : chaque enregistrement refait une relecture. Aucune limite.

## Hors périmètre

Le serveur ; la création ; montrer les deux valeurs côte à côte ou les fusionner ; les gestes de la fiche (valider, régler, avoir) ;
les écrans de la liste ci-dessus.

## Question au Project Lead

- **Q1** — Après une réponse perdue, la facture client laisserait enregistrer de nouveau tout de suite, alors que la facture fournisseur se
  fige et demande « J'ai vérifié ». La fiche propose **la forme simple**, sans risque ici. D'accord, même si les deux écrans diffèrent ?

## Notes de version

- Modification d'une facture client : si la connexion coupe, Kesh ne dit plus que l'enregistrement a échoué. Enregistrez de nouveau : il vous
  dit si votre modification y est déjà, ou quels champs diffèrent, sans effacer votre saisie. (#1828)

## Change Log

- 2026-12-29 : fiche rédigée ; cause relue au code à `60e0f0882`.
