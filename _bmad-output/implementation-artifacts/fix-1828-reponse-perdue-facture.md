# Correctif : à la modification d'une facture client, une réponse perdue n'est plus un échec (#1828)

Status: review

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers). La 0.32.0 en intégration (`08dea5c20`) porte le même
défaut. Validation : passes 1 à 3 appliquées (Change Log) ; passe 4 à faire.*

Issue : **#1828** (P2, `bug`, milestone v0.33.0). Commits : `refs #1828`, aucun mot-clé de fermeture. **Ni migration, ni changement
d'API, ni ligne de serveur.** Modèle pour la relecture et la comparaison : la 73-1c (#986), sur la facture fournisseur. À développer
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

- **D1 — Issue inconnue à la modification** (`isSettlementOutcomeUnknown`, le prédicat de la création : coupure, délai, tout 5xx) : un avis,
  ni échec ni gel. « La réponse de Kesh n'est pas arrivée. Votre modification est peut-être enregistrée. Enregistrez de nouveau, avant de
  changer autre chose : Kesh vous dira si elle l'est. » Le bouton reste actif : la version protège. L'avis s'efface à l'envoi suivant.
- **D2 — Conflit de version** (`OPTIMISTIC_LOCK_CONFLICT`), précédé ou non d'une réponse perdue : Kesh **relit** la facture et juge, dans cet ordre :
  1. elle n'est plus un brouillon → avis « Cette facture n'est plus un brouillon : elle ne se modifie plus ici. », lien, formulaire figé ;
  2. elle égale ce qui vient d'être envoyé → avis « La facture porte déjà ces valeurs : votre modification est enregistrée. », lien,
     formulaire figé ;
  3. elle diffère → **la fenêtre de conflit d'aujourd'hui**, qui nomme en plus les champs différents ;
  4. la relecture échoue → la même fenêtre, sans noms.
  Un refus `ILLEGAL_STATE_TRANSITION` **relit aussi** la facture : si elle n'est plus un brouillon, l'avis du cas 1 ; sinon, ou si la
  relecture échoue, le refus s'affiche comme aujourd'hui (`showServerRefusal`), sans gel ni fenêtre. *Motif : ce code dit aussi qu'un compte
  analytique a été archivé entre-temps (`repositories/projects.rs` 120-123), et il suffit alors d'en choisir un autre.*
- **D3 — La fenêtre garde ses deux gestes, et rien n'écrase.** Aucune version relue n'est adoptée sans *Recharger*.
  - ***Recharger*** remplace la saisie par la facture enregistrée. C'est un **geste annoncé** : la fenêtre le dit avant le clic.
  - ***Annuler*** ferme : la saisie reste, l'ancienne version aussi. Enregistrer de nouveau retombe sur le conflit.
  - Aucun bouton « Remplacer par ma saisie ». *Motif : un même bouton cliqué deux fois ne doit jamais effacer le travail d'un autre.*
- **D4 — Texte de la fenêtre** : « La facture enregistrée a changé depuis que vous l'avez ouverte, par quelqu'un d'autre ou par votre propre
  enregistrement. « Recharger » remplace votre saisie par la facture enregistrée. « Annuler » garde votre saisie à l'écran, mais Kesh refusera de
  l'enregistrer tant que vous n'aurez pas rechargé. » Puis, s'il y en a : « Champs qui diffèrent de votre saisie : … ». Jamais les valeurs.
- **D4 bis** — La relecture se fait **sans nouvel essai automatique** (`{ retry: false }`, comme la facture fournisseur) : `getInvoice`
  (`invoices.api.ts` 55) reçoit l'option, facultative ; ses autres appels ne changent pas.
- **D5 — Comparaison** : une fonction pure `invoiceDifferences(relue, envoyée)` dans `frontend/src/lib/features/invoices/`. Elle rend la liste
  des champs différents, vide s'il n'y en a pas ; pour les lignes, leurs **rangs** si le nombre de lignes est le même (« Lignes 2 et 5 »),
  sinon « Lignes ». Elle compare les seuls champs du `PUT`, **sous la forme que le serveur range** :

| Champ | Égalité |
|---|---|
| client, compte analytique | même identifiant ; absent = `null` |
| date | même texte |
| échéance | vide envoyée = la date de la facture (`routes/invoices.rs` 1420) |
| conditions de paiement | textes rognés et normalisés, `.trim().normalize('NFC')`, vide = `null` (`normalize_optional`, 795) |
| autoliquidation | **égalité stricte**, absent relu = `null` : le `PUT` range `null` tel quel (`routes/invoices.rs` 1394, `repositories/invoices.rs` 2165) |
| lignes | même nombre, même ordre, même type ; description rognée et normalisée NFC (`routes/invoices.rs` 843) ; pour une ligne chiffrée : quantité et prix **en valeur**, compte, type de prix |
| TVA d'une ligne | taux **toujours** comparé, en valeur ; code en **égalité stricte**, absent = `null` |

  Une valeur illisible est « différente » : le doute ne dit jamais « déjà enregistrée ». L'article d'une ligne (`productId`) n'est pas
  relu par l'API et ne se compare pas.
- **D6** — `SupplierInvoiceNotice.svelte`, déjà employé par IF, sert d'avis. `sameDecimal` et `trimmedOrNull`
  (`supplier-invoice-form.ts` 1060-1085) sont exportées ou déplacées dans `shared`, non recopiées.
- **D7** — Le gel des cas 1 et 2 a un **état propre**, jamais `unknownOutcome` : celui-ci affiche l'avis de la création et masque le bouton (IF
  2161, 2190). Les gestes qui testent `unknownOutcome` (IF 611 à 970) testent aussi le nouvel état. Figé, le bouton est inactif et
  `onSubmit` rend la main sans rien envoyer.
- **D8** — À la modification, les champs sont figés **pendant l'envoi et la relecture** (`disabled` du `fieldset`, IF 1629) : rien de ce qui se
  taperait alors ne serait parti. Ils se rouvrent aux cas 3 et 4, après D1, et après tout autre refus. Figer fait perdre le curseur : après un
  refus, **une fois les champs rouverts, relecture finie**, il va au bandeau d'erreur (`errorBanner`), sauf si le refus est un de ceux de
  `REFUS_DU_CODE_DE_LIGNE`, qui le portent déjà à la ligne.

## Critères d'acceptation

1. Modification écrite, réponse perdue (coupure, délai, 5xx) : l'avis de D1, aucun message d'échec, saisie intacte, bouton actif.
2. Puis *Enregistrer* : « déjà enregistrée », lien vers la facture dans un nouvel onglet, formulaire figé, un seul `PUT` de plus, **aucun
   « modifiée ailleurs »**.
3. Réponse perdue **avant** l'écriture, puis *Enregistrer* : la modification passe, comme un enregistrement ordinaire.
4. Réponse perdue, saisie retouchée, puis *Enregistrer* : la fenêtre s'ouvre et nomme les champs retouchés. *Annuler* : saisie intacte.
5. Facture changée par un autre : la fenêtre nomme les champs, les rangs des lignes compris. *Annuler*, puis *Enregistrer* autant de fois qu'on
   veut : **toujours refusé**, la facture enregistrée ne change pas. Seul *Recharger* en sort ; il remplace la saisie, et la fenêtre l'a dit.
6. Facture validée ou annulée entre-temps : avis « n'est plus un brouillon » et lien, formulaire figé, plus aucun envoi possible.
7. Égalité reconnue pour : échéance laissée vide, `8.1` contre `8.10`, `1` contre `1.0000`, ligne de texte, description entourée d'espaces,
   autoliquidation `null` contre `null`, code absent contre `null`. **Différence** reconnue pour : autoliquidation `null` envoyée contre `true`
   relue, taux changé sous le même code, **code retiré au même taux**.
8. Relecture en échec : la fenêtre, sans noms, avec ses deux gestes. Quitter ou garder la saisie reste au choix de l'utilisateur.
9. Une facture de loyer et une facture émise ailleurs, en brouillon, suivent le même chemin.
10. La création n'est pas touchée : son avis, son gel et *Réessayer* (facture émise ailleurs) restent.
11. Un refus expliqué (taux, champ manquant, **compte analytique archivé entre-temps**) reste un refus, au même endroit, formulaire
    modifiable ; le curseur est au bandeau, ou à la ligne nommée.
12. Pendant l'envoi et la relecture, les champs sont figés et un second envoi est impossible. Quitter la page n'y ramène pas, mais
    le résultat de l'envoi s'annonce toujours par une notification (amendé le 2026-12-29, Change Log).

## Tâches

- [x] **T0 — Reprise.** Relire IF **et les tests** après la 0.32.0 (les numéros de ligne de cette fiche sont ceux de la branche des loyers) et vérifier chaque ligne du tableau de D5 au serveur, preuve citée au Change Log.
- [x] **T1 — Tests d'abord, rouges** (dont : la relecture est appelée avec `{ retry: false }` ; après un refus suivi d'une relecture, le curseur est au bandeau) :
  - `invoiceDifferences` : un test par ligne du tableau, dans les deux sens (égal, différent) ;
  - `InvoiceForm.test.ts` : AC 1 à 12. Les tests qui ouvrent la fenêtre de conflit (593, 764, 925, 1606, 1862, 2069, 2321, 2394,
    2802, plus `InvoiceForm.lease.test.ts` 199 et `InvoiceForm.reverse-charge.test.ts` 337) restent : la relecture leur ajoute un `getInvoice`
    avant la fenêtre, à fournir au simulacre avec une facture qui diffère. **Le test 2791 (« un 504 garde le message d'erreur, sans avis »)
    affirme le défaut : l'inverser.**
- [x] **T2 — Comparaison** (D5, D6).
- [x] **T3 — Formulaire** (D1 à D4, D7, D8) : garder l'envoi exact pour le comparer ; relire avant d'ouvrir la fenêtre ; vider la
  liste des champs différents à chaque envoi, sans quoi une relecture en échec montrerait ceux du conflit précédent ; les avis s'affichent dans le bandeau `role="alert"` qui existe (IF 1576). `reloadFromServer` et la garde d'`onSubmit` sous la fenêtre (IF 1188) ne changent pas.
- [x] **T4 — Textes**, quatre langues : trois avis (D1, D2 cas 1 et 2), le libellé de leur lien, la phrase « Champs qui diffèrent de
  votre saisie : … », les noms des champs (réemployer les libellés du formulaire), le rang des
  lignes, `invoice-conflict-form-body` réécrite (D4). Aucune clé ne sort des catalogues.
  Recompter `sitesTotal` ; accorder `ecrans-facture-i18n.test.ts` et le commentaire d'`unknown-outcome.ts` (70-74, #986 y est dite à venir).
- [x] **T5 — Mutations**, chacune rouge : garde `!invoice` remise ; ordre de D2 inversé ; échéance vide « différente » ; code vide non comparé ;
  autoliquidation non comparée ; taux non comparé ; valeur illisible « égale » ; relecture sans `{ retry: false }` ; **version relue adoptée sans *Recharger*** ; saisie vidée par
  *Annuler* ou par une relecture en échec ; champs laissés ouverts pendant l'envoi ; rang de ligne décalé ;
  **gel sur `ILLEGAL_STATE_TRANSITION` sans lire le statut** ; gel sans garde d'`onSubmit` ; liste des champs non vidée à l'envoi ; curseur
  non porté au bandeau.
- [x] **T6 — E2E** : `invoice-edit-lost-reply.spec.ts`, sur le modèle de `supplier-invoice-edit-lost-reply.spec.ts` (le serveur reçoit, la
  réponse est jetée) : AC 1 et 2 ; puis AC 5, l'autre écrivant par l'API : deux *Enregistrer* de suite, et sa modification est toujours là.
- [x] **T7 — Manuel**, `docs/manual/fr/chapitres/utilisateur/facturation.tex` (le `.tex` seul) : réécrire R1828 et R1829 — ce que dit
  l'avis, que renvoyer est sans risque, ce que Kesh répond alors, la fenêtre et ses deux gestes, *Recharger* qui remplace la saisie, *Annuler*
  qui la garde sans pouvoir l'enregistrer ; les champs nommés, les lignes par leur rang ; la fenêtre sans noms quand la relecture échoue ;
  les champs figés pendant l'envoi ; après une réponse perdue, une retouche faite avant de renvoyer est à refaire après *Recharger*. **Réécrire aussi R004** (ligne 30 : facture validée ou annulée pendant la saisie : l'avis, le
  lien, le formulaire figé, au lieu de « Transition d'état interdite »). Chercher « Conflit de version », « modifiée ailleurs », « Transition
  d'état interdite » et « validée ailleurs » ; ne pas toucher aux emplois de la dévalidation, des contacts et des comptes analytiques.
- [ ] **T8 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt : les trois avis, la fenêtre avec des champs et des rangs, la
  fenêtre sans noms. *Captures écrites dans la spec, non prises.*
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
- **A2** — Le serveur a posé lui-même un code de TVA que l'écran n'avait pas pu proposer : la fenêtre nomme la ligne, au lieu de dire « déjà
  enregistrée ». L'erreur est du côté sûr.
- **A3** — « Déjà enregistrée » : les avertissements de TVA que portait la réponse perdue (code proposé non posé, pays du client) ne sont pas
  montrés. La validation de la facture juge de nouveau la TVA.
- **A3 bis** — Après une réponse perdue, une saisie retouchée avant de renvoyer ne s'enregistre plus : il faut recharger, puis refaire la
  retouche. L'avis de D1 demande de renvoyer d'abord ; la fenêtre nomme ce qui est à refaire.
- **A4** — Un premier envoi très lent peut s'écrire après le second : l'un des deux est refusé, jamais les deux écrits.
- **A5** — Deux conflits de suite : chaque enregistrement refait une relecture. Aucune limite.
- **A6** — Facture supprimée entre-temps : le `PUT` rend le message du serveur, comme aujourd'hui. Supprimée entre le refus et la relecture :
  la fenêtre s'ouvre sans noms, et *Recharger* dit qu'elle est introuvable.
- **A7** — Formulaire figé : l'atténuation du `fieldset` s'ajoute à celle des champs, et les bulles « i » deviennent inactives. À juger sur
  les captures de T8.
- **A8** — Facture validée ou annulée entre la réponse perdue et le renvoi : « n'est plus un brouillon » ne dit pas si la modification y est.
  Le lien permet de le voir (écrit au manuel).
- **A9** — Un défaut du serveur qui se répète (500) donne à chaque envoi « peut-être enregistrée ». Le message du serveur, joint à l'avis, le
  laisse voir.
- **A10** — Page quittée, puis conflit de version : la notification donne le message du serveur, même si la modification est déjà enregistrée
  (réponse perdue, puis second envoi). Le manuel dit d'ouvrir la facture.
- **A11** — *Recharger* sur une connexion très lente : la fenêtre reste sans sortie jusqu'à la fin des nouveaux essais (2 min 44 s au pire
  par lecture). L'attente est bornée, et rien n'est écrit.
- **A12** — Fenêtre fermée alors qu'*Enregistrer* est inactif (compte de produit invalide ramené par *Recharger*) : le curseur est perdu.
- **A13** — Modification enregistrée, mais ouverture de la facture en échec : le bouton garde « Enregistrement… », à côté de « Facture
  modifiée ».
- **Relecture d'intégration (2026-12-29)** : quitter un brouillon pendant son envoi, puis ouvrir un règlement ailleurs : « Facture modifiée » (ou le conflit) paraît sans nommer la facture. Aucune donnée en cause.

## Hors périmètre

Le serveur ; la création ; montrer les deux valeurs côte à côte ou les fusionner ; les gestes de la fiche (valider, régler, avoir) ;
les écrans de la liste ci-dessus.

## Questions

Aucune en suspens. Réenregistrer tout de suite après une réponse perdue est retenu (réponse de l'orchestrateur, 2026-12-29) : la version est
contrôlée.

## Notes de version

- Modification d'une facture client : si la connexion coupe, Kesh ne dit plus que l'enregistrement a échoué. Enregistrez de nouveau : il vous
  dit si votre modification y est déjà, ou quels champs diffèrent. Votre saisie n'est remplacée que si vous
  cliquez sur « Recharger ». (#1828)

## Change Log

- 2026-12-29 : fiche rédigée ; cause relue au code à `60e0f0882`.
- 2026-12-29 : validation, passe 1 (Sonnet, complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 9 LOW, tous appliqués après relecture de leur prémisse.
  M1 : l'autoliquidation se compare strictement (`null` est rangé tel quel). M2 : la fenêtre de conflit et *Recharger* disparaissent. LOW :
  taux toujours comparé, NFC, deux tests de plus, relecture sans nouvel essai, prédicat nommé, version dans un état propre, lignes de test à
  relire ; deux angles morts (A3, A3 bis). L'ancien A3 est retiré avec l'exception qu'il assumait. Passe 2 à faire.
- 2026-12-29 : validation, passe 2 (Opus, complète) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW, prémisses relues au code. **M1 est né de la
  remédiation de la passe 1** (premier recyclage) : variante la plus simple retenue, sur consigne de l'orchestrateur. La fenêtre de conflit
  reste, aucune version n'est adoptée, aucun écrasement n'est possible. **Le M2 de la passe 1 devient un choix écrit** : *Recharger* remplace la
  saisie, et c'est un geste annoncé. M2 : code de TVA strict. M3 : R004 au manuel. LOW 2 à 6 appliqués ; LOW 1 sans objet, aucune clé n'étant
  retirée. Relevé en plus : `ILLEGAL_STATE_TRANSITION` se passe de relecture. L'ancien A3 bis part avec le « prochain enregistrement »
  qu'il décrivait. Passe 3 à faire.
- 2026-12-29 : validation, passe 3 (Sonnet, complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW, tous appliqués, prémisses relues au code. M1 :
  la phrase « `ILLEGAL_STATE_TRANSITION` se passe de relecture », ajoutée à la passe 2, était fausse ; un compte analytique archivé rend le
  même code avant le contrôle du statut. On relit, et on ne fige que si la facture n'est plus un brouillon. LOW : guillemets du texte de la
  fenêtre, clés oubliées, garde du gel, manuel énuméré, curseur au bandeau après un refus, liste des champs vidée à l'envoi. Passe 4 à faire.
- 2026-12-29 : validation, passe 4 (Haiku, ciblée sur la remédiation) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW, tous appliqués. Le MEDIUM (ordre du
  curseur après la relecture) est **reclassé LOW** : précision d'accessibilité, sans effet sur les données. Validation terminée. Tendance
  au-dessus de LOW : 2, 3, 1, 0 après reclassement.
- 2026-12-29 : développement. **T0, preuves au serveur** (arbre de la story) : textes rognés et en NFC, vide = `null`
  (`routes/invoices.rs`, `normalize_optional`) ; autoliquidation envoyée rangée telle quelle, `null` compris (même fichier, `match
  req.reverse_charge { Some(choix) => choix, … }`) ; échéance vide = date de la facture (`req.due_date.unwrap_or(req.date)`) ; statut contrôlé
  avant la version (`repositories/invoices.rs`, `status != "draft"` puis `version != expected_version`) ; un compte analytique archivé rend le même
  `IllegalStateTransition` (`repositories/projects.rs`, « le projet analytique est archivé »). Le tableau de D5 tient.
  Écarts : § *Dev Agent Record*. Revue de code, E2E et captures à faire.
- 2026-12-29 : **AC 12 amendé par l'orchestrateur** : quitter la page ne redirige plus, mais le résultat s'annonce toujours.
- 2026-12-29 : revue de code, passe 1 (Sonnet, complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 9 LOW. Corrigés, tests rouges d'abord : M1 (départ
  pendant l'envoi ; le refus prononcé avant l'envoi s'annonce aussi) ; L1 (*Recharger* en cours : la fenêtre ne se ferme plus, *Enregistrer*
  n'envoie rien) ; L2 (curseur à *Enregistrer* à la fermeture de la fenêtre, quelle qu'elle soit) ; L3 (« Enregistrement… », phrase existante) ;
  L5 et L6 (manuel) ; L7 (message du serveur sous l'avis, hors coupure, délai, 502 et 504) ; L8 (`VAT_CODE_NOT_FOUND` testé là où la colonne est
  rendue) ; L9 (`onDestroy`). Angles morts : L4 (A7), L5 (A8), L7 (A9). Passe 2 à faire.
- 2026-12-29 : revue de code, passe 2 (Opus, ciblée sur la remédiation) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW. Angles morts : L1 (A10), L2 (A11),
  L3 (A12), L4 (A13). Corrigés, sans changement du code de production : L5 (commentaire), L6 (manuel, R1829), L7 (test de *Recharger* en échec ;
  titre d'« AC5 (L10) »). **Revue terminée en deux passes** ; au-dessus de LOW : 1, 0 (Sonnet 0/0/1/9, Opus 0/0/0/7). Aucun reclassement.

## Dev Agent Record

**Ce qui a tourné** (2026-12-29, sur la station) :

- tests rouges avant le code : constatés, puis commités seuls ;
- `npm run test:unit` complet : 720 fichiers, 13445 tests, verts ; `npm run check` : 0 erreur, 32 avertissements ; `lint-i18n-ownership` : vert ;
`npm run build` : réussi ; `kesh-i18n` : 46 tests verts ;
- gardes `textes_coherents` : une rouge au premier passage (le numéro 1828 d'un commentaire des quatre catalogues, lu comme un compte), commentaire
  réécrit, puis 87 sur 87 ; après cette retouche, vitest rejoué sur `shared`, `features/invoices` et `components/invoices` : 2044 tests verts ;
- mutations : les 17 de T5 et deux de plus (formulaire rouvert après le déplacement du curseur ; lignes comparées sans tri par position),
  19 rouges sur 19, restaurées. Chacune jugée sur trois fichiers : `invoice-differences`, `InvoiceForm.edit-lost-reply`, `InvoiceForm.vat-codes`.

**Ce qui n'a pas tourné** : l'E2E (`invoice-edit-lost-reply.spec.ts`, quatre tests), les captures de T8, `cargo fmt`, `clippy` et le gate
complet. Aucun fichier Rust n'est touché.

**Écarts à la fiche**

- Les avis passent par `SupplierInvoiceNotice` (qui porte `role="alert"`), en tête du formulaire, et non dans le bandeau rouge : ce ne sont pas
  des échecs. Le curseur y est porté.
- Les refus prononcés avant l'envoi (réglages, client, prix) portent aussi le curseur au bandeau ; ils laissent l'avis « réponse perdue » en
  place, rien n'étant parti.
- Page quittée pendant l'envoi d'une modification : le résultat s'annonce, sans retour forcé à la facture (AC 12 amendé).
- *Annuler* et *Recharger* de la fenêtre reçoivent un `data-testid` (garde KF-043).

**Fichiers** : `frontend/src/lib/components/invoices/InvoiceForm.svelte` et ses tests (`InvoiceForm.test.ts`, `InvoiceForm.lease.test.ts`,
`InvoiceForm.edit-lost-reply.test.ts`) ; `frontend/src/lib/features/invoices/` (`invoice-differences.ts`, `invoices.api.ts`,
`invoice-differences.test.ts`, `invoices.api.relecture.test.ts`, `ecrans-facture-i18n.test.ts`) ;
`frontend/src/lib/features/supplier-invoices/supplier-invoice-form.ts` ; `frontend/src/lib/shared/` (`i18n-keys.test.ts`,
`i18n-libelle-en-dur.test.ts`, `utils/unknown-outcome.ts`) ; `frontend/tests/e2e/invoice-edit-lost-reply.spec.ts` ; les quatre
`crates/kesh-i18n/locales/*/messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/facturation.tex`.

**Après la passe 1 de revue** (2026-12-29, sur la station) : quatorze tests rouges constatés avant le code ; vitest complet, 720 fichiers et
13459 tests verts ; `check`, 0 erreur ; `lint-i18n-ownership`, vert ; `textes_coherents`, 87 sur 87 ; `kesh-i18n`, 46 sur 46 ; mutations, 16 neuves
sur les points touchés et les 19 premières rejouées, 35 rouges sur 35, restaurées. `npm run build`, E2E et captures : non rejoués ou non lancés.

**Après la passe 2** (2026-12-29) : vitest ciblé (`components/invoices`, `features/invoices`), 969 tests verts ; `textes_coherents`, 87 sur 87 ; une
mutation de plus (*Recharger* en échec qui laisse la fenêtre close), rouge, restaurée. Vitest complet et `check` non rejoués : un commentaire, des
tests et le manuel ont seuls changé.
- 2026-12-29 : poste au serveur vert sur aa02da11a (13 460 tests du frontend, 44 parcours ; cinq captures vues et bonnes). Reste le gate complet, avec l'intégration.
