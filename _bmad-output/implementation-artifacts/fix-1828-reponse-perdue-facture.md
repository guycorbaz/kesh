# Correctif : à la modification d'une facture client, une réponse perdue n'est plus un échec (#1828)

Status: draft

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers). La 0.32.0 en intégration (`08dea5c20`) porte le même
défaut. Validation : passe 1 rendue et appliquée (Change Log) ; passe 2 à faire.*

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

- **D1 — Issue inconnue à la modification** (`isSettlementOutcomeUnknown`, le prédicat de la création : coupure, délai, tout 5xx) : un avis, ni échec ni gel. « La réponse de Kesh n'est pas arrivée. Votre modification est
  peut-être enregistrée. Vous pouvez enregistrer de nouveau sans risque. » Le bouton reste actif : la version protège. L'avis s'efface à l'envoi suivant. *Plus simple que
  la facture fournisseur, qui fige puis demande de « reprendre la saisie » : ce geste n'apporte rien quand le renvoi est sûr.*
  Accord de l'orchestrateur, 2026-12-29.
- **D2 — Refus de version ou d'état** (`OPTIMISTIC_LOCK_CONFLICT`, `ILLEGAL_STATE_TRANSITION`) : Kesh **relit** la facture et juge, dans cet ordre :
  1. elle n'est plus un brouillon → avis et lien vers la facture, formulaire figé ;
  2. elle égale ce qui vient d'être envoyé → « La facture porte déjà ces valeurs : votre modification est enregistrée. », lien, formulaire figé ;
  3. elle diffère → avis qui **nomme les champs qui diffèrent**, sans leurs valeurs, et lien ; la saisie reste, la version relue est
     adoptée, et le prochain *Enregistrer* remplace ce qui est enregistré. L'avis le dit.
- **D3** — La règle vaut pour **tout** conflit, précédé ou non d'une réponse perdue. Rien n'est renvoyé de soi-même, aucune fusion champ par
  champ, la saisie n'est jamais remplacée.
- **D4 — Relecture en échec** : un avis et le lien vers la facture. « La facture a changé depuis que vous l'avez ouverte, et Kesh n'a pas pu
  la relire. Enregistrez de nouveau. » La saisie reste, la version relue n'est pas adoptée (il n'y en a pas), et le clic suivant retente :
  nouveau refus, nouvelle relecture. **La fenêtre de conflit disparaît**, avec `reloadFromServer`, `conflictOpen`, `reloading` et
  `conflictError` : *Recharger* effaçait la saisie, ce que D3 interdit. Qui veut repartir de la facture enregistrée recharge la page.
- **D4 bis** — La relecture se fait **sans nouvel essai automatique** (`{ retry: false }`, comme la facture fournisseur) : `getInvoice`
  (`invoices.api.ts` 55) reçoit l'option, facultative ; ses autres appels ne changent pas.
- **D5 — Comparaison** : une fonction pure `invoiceDifferences(relue, envoyée)` dans `frontend/src/lib/features/invoices/`, sur les seuls
  champs du `PUT`, **sous la forme que le serveur range** :

| Champ | Égalité |
|---|---|
| client, compte analytique | même identifiant ; absent = `null` |
| date | même texte |
| échéance | vide envoyée = la date de la facture (`routes/invoices.rs` 1420) |
| conditions de paiement | textes rognés et normalisés, `.trim().normalize('NFC')`, vide = `null` (`normalize_optional`, 795) |
| autoliquidation | **égalité stricte**, absent relu = `null` : le `PUT` range `null` tel quel (`routes/invoices.rs` 1394, `repositories/invoices.rs` 2165) |
| lignes | même nombre, même ordre, même type ; description rognée et normalisée NFC (`routes/invoices.rs` 843) ; pour une ligne chiffrée : quantité et prix **en valeur**, compte, type de prix |
| TVA d'une ligne | taux **toujours** comparé, en valeur ; code envoyé : même code ; code vide : code relu non comparé (le serveur en propose un, au même taux seulement) |

  Une valeur illisible est « différente » : le doute ne dit jamais « déjà enregistrée ». L'article d'une ligne (`productId`) n'est pas
  relu par l'API et ne se compare pas.
- **D6** — `SupplierInvoiceNotice.svelte`, déjà employé par IF, sert d'avis. `sameDecimal` et `trimmedOrNull`
  (`supplier-invoice-form.ts` 1060-1085) sont exportées ou déplacées dans `shared`, non recopiées.
- **D7** — La version adoptée vit dans un **état propre**. `invoice` n'est pas réassigné : le caractère de loyer, l'origine externe et la
  règle d'arrondi en dérivent, et changeraient sous la saisie.

## Critères d'acceptation

1. Modification écrite, réponse perdue (coupure, délai, 5xx) : l'avis de D1, aucun message d'échec, saisie intacte, bouton actif.
2. Puis *Enregistrer* : « déjà enregistrée », lien vers la facture dans un nouvel onglet, formulaire figé, un seul `PUT` de plus, **aucun
   « modifiée ailleurs »**.
3. Réponse perdue **avant** l'écriture, puis *Enregistrer* : la modification passe, comme un enregistrement ordinaire.
4. Réponse perdue, saisie retouchée, puis *Enregistrer* : l'avis nomme les champs retouchés ; un clic de plus enregistre la saisie.
5. Facture réellement changée par un autre : même avis, champs nommés ; rien n'est écrasé sans un nouveau clic.
6. Facture validée ou annulée entre-temps : avis « n'est plus un brouillon » et lien ; plus aucun envoi possible.
7. Égalité reconnue pour : échéance laissée vide, ligne sans code à qui le serveur en propose un, `8.1` contre `8.10`,
   `1` contre `1.0000`, ligne de texte, description entourée d'espaces, autoliquidation `null` contre `null`. **Différence** reconnue pour :
   autoliquidation `null` envoyée contre `true` relue, taux changé sous le même code.
8. Relecture en échec : l'avis de D4, saisie intacte, bouton actif ; le clic suivant relit et juge. **Aucune fenêtre de conflit**, dans aucun cas.
9. Une facture de loyer et une facture émise ailleurs, en brouillon, suivent le même chemin.
10. La création n'est pas touchée : son avis, son gel et *Réessayer* (facture émise ailleurs) restent.
11. Un refus expliqué (taux, champ manquant) reste un refus, au même endroit.
12. Pendant la relecture, un second envoi est impossible. Quitter la page n'affiche rien après coup.

## Tâches

- [ ] **T0 — Reprise.** Relire IF **et les tests** après la 0.32.0 (les numéros de ligne de cette fiche sont ceux de la branche des loyers) et vérifier chaque ligne du tableau de D5 au serveur, preuve citée au Change Log.
- [ ] **T1 — Tests d'abord, rouges** :
  - `invoiceDifferences` : un test par ligne du tableau, dans les deux sens (égal, différent) ;
  - `InvoiceForm.test.ts` : AC 1 à 12. Les tests qui ouvrent la fenêtre de conflit (593, 764, 925, 1606, 1862, 2069, 2321, 2394,
    2802, plus `InvoiceForm.lease.test.ts` 199 et `InvoiceForm.reverse-charge.test.ts` 337) se réécrivent sur D2 ou disparaissent : ce qu'ils
    gardaient, le remplissage du formulaire par *Recharger*, n'existe plus. Dire au Change Log le sort de chacun. L'ouverture d'un
    brouillon garde ses propres tests.
- [ ] **T2 — Comparaison** (D5, D6).
- [ ] **T3 — Formulaire** (D1 à D4) : garder l'envoi exact pour le comparer ; adopter la seule version relue (D7) ; annonce au lecteur d'écran. Retirer
  la fenêtre, `reloadFromServer`, ses trois états et les gardes qui les lisent (IF 704, 727, 1188, 1803, 2196) ; `submitting` couvre la relecture.
- [ ] **T4 — Textes**, quatre langues : cinq avis (D1, D2 en trois cas, D4), les noms des champs (réemployer les libellés du formulaire).
  Sortent des catalogues, sans autre emploi : `invoice-conflict-title`, `-reload`, `-form-body`, `invoice-form-reloaded`, `-error-reload`,
  `-error-saving`.
  Recompter `sitesTotal` ; accorder `ecrans-facture-i18n.test.ts` et le commentaire d'`unknown-outcome.ts` (70-74, #986 y est dite à venir).
- [ ] **T5 — Mutations**, chacune rouge : garde `!invoice` remise ; ordre de D2 inversé ; échéance vide « différente » ; code proposé
  « différent » ; autoliquidation non comparée ; taux non comparé ; relecture en échec qui vide la saisie ou adopte une version ; valeur illisible « égale » ; version non adoptée ; saisie remplacée par la relue.
- [ ] **T6 — E2E** : `invoice-edit-lost-reply.spec.ts`, sur le modèle de `supplier-invoice-edit-lost-reply.spec.ts` (le serveur reçoit, la
  réponse est jetée) : AC 1, 2 et 4.
- [ ] **T7 — Manuel**, `docs/manual/fr/chapitres/utilisateur/facturation.tex` (le `.tex` seul) : réécrire R1828 et R1829 — ce que dit
  l'avis, que renvoyer est sans risque, les trois issues d'une relecture, la relecture impossible, que *Enregistrer* remplace alors ce qui est enregistré.
  Chercher « Conflit de version » et « modifiée ailleurs » dans les manuels.
- [ ] **T8 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt : les cinq avis.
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
- **A3** — « Déjà enregistrée » : les avertissements de TVA que portait la réponse perdue (code proposé non posé, pays du client) ne sont pas
  montrés. La validation de la facture juge de nouveau la TVA.
- **A3 bis** — Le nouvel enregistrement après un conflit peut encore être refusé (facture de loyer, champ verrouillé changé par un autre), ou
  détacher le PDF d'origine qu'un autre vient de joindre à une facture émise ailleurs. L'avis ne l'annonce pas ; le refus, lui, s'explique,
  et le PDF se joint de nouveau.
- **A4** — Un premier envoi très lent peut s'écrire après le second : l'un des deux est refusé, jamais les deux écrits.
- **A5** — Deux conflits de suite : chaque enregistrement refait une relecture. Aucune limite.

## Hors périmètre

Le serveur ; la création ; montrer les deux valeurs côte à côte ou les fusionner ; les gestes de la fiche (valider, régler, avoir) ;
les écrans de la liste ci-dessus.

## Questions

Aucune en suspens. Réenregistrer tout de suite après une réponse perdue est retenu (réponse de l'orchestrateur, 2026-12-29) : la version est
contrôlée.

## Notes de version

- Modification d'une facture client : si la connexion coupe, Kesh ne dit plus que l'enregistrement a échoué. Enregistrez de nouveau : il vous
  dit si votre modification y est déjà, ou quels champs diffèrent, sans effacer votre saisie. (#1828)

## Change Log

- 2026-12-29 : fiche rédigée ; cause relue au code à `60e0f0882`.
- 2026-12-29 : validation, passe 1 (Sonnet, complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 9 LOW, tous appliqués après relecture de leur prémisse.
  M1 : l'autoliquidation se compare strictement (`null` est rangé tel quel). M2 : la fenêtre de conflit et *Recharger* disparaissent. LOW :
  taux toujours comparé, NFC, deux tests de plus, relecture sans nouvel essai, prédicat nommé, version dans un état propre, lignes de test à
  relire ; deux angles morts (A3, A3 bis). L'ancien A3 est retiré avec l'exception qu'il assumait. Passe 2 à faire.
