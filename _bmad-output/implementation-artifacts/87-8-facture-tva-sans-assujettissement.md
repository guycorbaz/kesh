# Story 87-8 — Prévenir avant de valider une facture dont la TVA sort des réglages

Status: done

Prémisses lues au code de `story/87-7-transitions` (`c09a3c965`). Rien n'a été compilé ni exécuté.

## Story

En tant qu'utilisateur, je veux être prévenu, avant de valider, quand ma facture porte de la TVA alors que ma société
n'est pas inscrite, ou quand les réglages TVA de l'année manquent, afin de corriger ou de valider en connaissance de
cause. Kesh ne refuse rien qu'il acceptait.

## Contexte (lu au code)

- **Un seul geste valide une facture client** : `POST /invoices/{id}/validate` (`routes/invoices.rs`,
  `validate_invoice_handler`) → `invoices::validate_invoice` (`invoices.rs:2705`). Relevé des autres chemins demandés :

  | Chemin | Constat |
  |---|---|
  | écran | la fiche de la facture seulement (`invoices/[id]/+page.svelte:803`, `confirmValidate`) |
  | clé d'API | la même route |
  | lots, factures récurrentes ou de modèle | n'existent pas dans cet arbre |
  | serveur MCP | aucun outil de validation |
  | données de démonstration | `kesh-seed/src/pieges.rs:605`, appelle le dépôt |
  | avoir | ne passe pas par là : voir C-3 |

- Le handler ne lit **aucun corps** ; l'écran envoie déjà `{}` (`invoices.api.ts:75`).
- `controler_validation` (étape 2 quinquies de `validate_invoice`, avant l'exercice et le numéro) rend le **statut TVA**
  de la date : `StatutTva::NonAssujetti { motif }`, `HorsInscription` (`not_registered`) ou `AnneeNonReglee`
  (`year_not_set`) (`kesh-core/src/accounting/vat_settings.rs:539`). Le motif est aujourd'hui ignoré : la branche
  `ServiceDocumentsCodes::NonAssujetti` (`invoices.rs:3178`) écrit la TVA au compte de TVA due, sans avertissement. La
  TVA par taux est déjà calculée (`pied_valide.par_taux`).
- `docs/api-external.md:971` décrit ce silence (« une date non assujettie aussi, sans avertissement »).
- Mécanismes en place, à réemployer : `warnings[]` de la réponse et `vatWarnings` de l'audit ; le booléen facultatif du
  corps lu par `reconciliation::booleen_facultatif_du_corps`, qui distingue **absent, `false` et `true`**
  (`expectUnlinkOnly`, `acknowledgeSettledTransition`) ; la fenêtre qui reste ouverte avec un avis et un bouton
  « … quand même » (contre-passation d'une transition, `journal-entries/[id]/+page.svelte:676`).

## La règle

Un avertissement, code `VAT_STATUS_TO_CONFIRM`, `details { reason, year, vatAmount }` :

| `reason` | Quand |
|---|---|
| `not_registered` | aucune inscription ne couvre la date **et** la TVA de la facture est supérieure à zéro |
| `year_not_set` | une inscription couvre la date, l'année n'est pas réglée (avec ou sans TVA : une vente exclue ou exonérée manquerait aussi aux chiffres 200 et suivants) |

Le booléen facultatif `acknowledgeVatStatus` du corps de `/validate` :

| Valeur | Effet |
|---|---|
| absent (clés d'API d'aujourd'hui) | la facture se valide **comme avant** ; l'avertissement est dans `warnings[]` et à l'audit |
| `false` (l'écran, au premier clic) | si l'avertissement s'applique : `409 VAT_STATUS_TO_CONFIRM`, mêmes `details`, rien n'est écrit, aucun numéro pris |
| `true` (« Valider quand même ») | la facture se valide ; avertissement à la réponse et à l'audit |

`true` sans avertissement applicable ne change rien et ne laisse aucune trace.

## Textes à l'écran (français ; à traduire dans les trois autres langues)

**Avant la validation**, dans la fenêtre :

- `not_registered` : « Cette facture porte { $montant } de TVA, mais selon les réglages TVA de Kesh, votre société
  n'est pas inscrite à la TVA à cette date. La TVA mentionnée sur une facture est en principe due à l'AFC. Mettez les
  lignes à 0 %, ou complétez l'inscription dans Paramètres → TVA. Si la prestation date d'avant la fin de
  l'assujettissement, vous pouvez valider quand même ; mais Kesh ne reporte cette TVA dans aucun décompte : vérifiez
  qu'elle figure dans votre décompte final, sinon déclarez-la vous-même. »
- `year_not_set` : « Votre société est inscrite à la TVA, mais les réglages TVA de { $annee } manquent. Si vous validez
  maintenant, cette facture n'entrera pas dans les chiffres de votre décompte. Complétez d'abord l'année { $annee }
  dans Paramètres → TVA. »
- Boutons : « Annuler », « Valider quand même ».

**Après la validation**, dans le bandeau de la fiche (compléter les réglages après coup ne corrige pas l'écriture) :

- `not_registered` : « Cette facture a été validée avec { $montant } de TVA, alors que selon les réglages TVA de Kesh,
  votre société n'est pas inscrite à la TVA à cette date. Si c'est une erreur, repassez la facture en brouillon,
  corrigez les lignes ou l'inscription, puis validez-la de nouveau. Si la prestation date d'avant la fin de
  l'assujettissement, la facture peut rester ainsi ; mais Kesh ne reporte cette TVA dans aucun décompte : vérifiez
  qu'elle figure dans votre décompte final, sinon déclarez-la vous-même. »
- `year_not_set` : « Cette facture a été validée sans les réglages TVA de { $annee } : elle n'entre pas dans les
  chiffres de votre décompte. Repassez-la en brouillon, complétez l'année { $annee } dans Paramètres → TVA, puis
  validez-la de nouveau. Si un autre avis s'affiche alors, lisez-le : la facture peut encore manquer au décompte. »
  (Cas d'une année en taux forfaitaires et contre-prestations reçues : `VAT_DOCUMENT_NOT_CODED`.)

## Critères d'acceptation

- **AC-0 — reproduire d'abord.** Avant tout code, deux tests rouges sur la route : société sans inscription, ligne à
  8,1 % ; société inscrite, année non réglée, ligne au code `EXCLU`. Corps `false` : la facture se valide aujourd'hui
  sans un mot. Copier la sortie au Dev Agent Record.
- **AC-1 — l'avertissement.** La règle ci-dessus se juge juste après `controler_validation`, sur le statut déjà lu
  (aucune seconde lecture, aucun numéro encore pris), par une fonction pure de `kesh-core`, `match` exhaustif sur `MotifNonAssujetti`.
- **AC-2 — aucun refus nouveau sans le booléen.** Corps absent, vide, `{}` ou `null` : même statut, même écriture, même
  numéro qu'avant ; seul `warnings[]` gagne un élément.
- **AC-3 — la confirmation.** `false` → `409`, rien d'écrit (statut, version, compteur, écriture, comptes des lignes) ;
  `true` → validée ; une valeur non booléenne → `400`, comme aux autres routes.
- **AC-4 — la trace.** L'audit `invoice.validated` porte l'avertissement dans `vatWarnings` ; confirmé, il porte aussi
  `vatStatusAcknowledged: true` ; `true` envoyé sans avertissement applicable : ni l'un ni l'autre.
- **AC-5 — l'écran.** La fenêtre de validation envoie `false` ; au `409`, elle reste ouverte, montre le texte du cas,
  un lien vers les réglages TVA (rendu selon le rôle, comme les autres liens de réglage) et « Valider quand même »,
  qui envoie `true`. Fermer la fenêtre oublie l'avis. L'avertissement rendu par la réponse a son texte d'**après** dans
  le bandeau (table `invoice-warnings.ts`). `confirmValidate` vide les refus à son début (`:801`) : lire l'accord avant
  de vider ; et ne pas notifier ce code en erreur (`:885`), comme `VAT_CODE_REQUIRED`.
- **AC-6 — rien ailleurs.** Société non inscrite et facture à 0 % : aucun avis. Année réglée, toutes méthodes : aucun
  avis. **Ordre des refus** : ceux d'avant et de `controler_validation` passent avant l'avis (un code imposable reste
  `VAT_CODE_NOT_REGISTERED`) ; les suivants (exercice, numéro, comptes désignés) viennent après
  lui, et peuvent donc encore refuser après « Valider quand même ».
- **AC-7 — documentation.** `docs/api-external.md` : le booléen et ses trois valeurs (dire que `false` demande ici la
  confirmation, alors que pour `acknowledgeSettledTransition` il vaut « absent »), le code dans la liste des `warnings`
  (vers 943-955) et au tableau des erreurs, la phrase de la ligne 971. Manuel utilisateur,
  `docs/manual/fr/chapitres/utilisateur/facturation.tex` : la règle et les deux cas, la phrase « rien ne change pour
  elle, sauf le pied » (`:268`) et le tableau des refus (`:276-282`) ; il dit aussi que la TVA d'une facture datée hors inscription n'entre dans aucun
  décompte de Kesh, et quoi faire.

## Tests et mutations

| AC | Test | Mutation qui doit rougir |
|---|---|---|
| 1 | T-1, unité : les deux motifs et « assujetti » × TVA nulle ou non | M-1 : exiger une TVA > 0 pour `year_not_set` |
| 2 | T-2, API : corps absent, vide, `{}`, `null` → 200, même écriture, `warnings[]` porte le cas | M-2 : traiter « absent » comme `false` |
| 3 | T-3, API : `false` → 409, puis brouillon, version et compteur inchangés ; `true` → 200 ; `"oui"` → 400 | M-3 : juger après le tirage du numéro et valider la transaction |
| 4 | T-4, API : audit des deux formes, clé d'API comprise ; `true` sans avertissement applicable → aucune trace | M-4 : ne pas verser l'avertissement à `vatWarnings` |
| 5 | T-5, Vitest de la page : 409 → texte du cas et bouton ; second clic → `true` ; fermer → avis oublié ; aucune notification d'erreur ; bandeau au texte d'après, pour les deux cas. Un E2E du cas `not_registered` | M-5 : le second envoi garde `false` |
| 6 | T-6, API : 0 % non inscrit, effective, TDFN, reçu → aucun avis ; code imposable non inscrit → `VAT_CODE_NOT_REGISTERED` ; exercice absent : `false` → 409 de l'avis, `true` → `FISCAL_YEAR_INVALID` | M-6 : retirer la condition TVA > 0 de `not_registered` ; M-6b : juger après l'exercice |
| 7 | T-7 : clés dans les quatre catalogues (gardes i18n), `textes_coherents` | M-7 : retirer une clé d'un catalogue |

Captures d'écran des deux avis (règle de la recette visuelle).

## Mise en œuvre conseillée

`validate_invoice` garde sa signature et délègue à une variante qui prend `Option<bool>` (patron `reverse` /
`reverse_confirmed`) : une trentaine de fichiers de test l'appellent et n'ont pas à changer. Une variante de `DbError`
suffit pour le `409`.

## Choix

- **C-1 — le `409` seulement pour qui l'a demandé (`false`).** Un `409` par défaut, comme pour
  `acknowledgeSettledTransition`, serait un refus nouveau pour les clés d'API et ferait rougir les tests qui valident
  à 8,1 % dans une société sans inscription (108 lignes d'appel à `/validate`, clients et fournisseurs, dans 46 fichiers
  de `kesh-api/tests`). La clé d'API est prévenue par `warnings[]`.
- **C-2 — un seul code, deux raisons**, donc deux textes, plutôt que deux codes.
- **C-3 — l'avoir est hors champ.** Il reprend la TVA de la facture d'origine ; le freiner gênerait précisément la
  correction d'une TVA facturée à tort.
- **C-4 — le taux proposé par défaut (8,1 %) d'une ligne neuve ne change pas** : l'issue demande un avertissement.
- **C-5 — prestation d'avant la radiation** : l'avis, jugé à la date de la facture, s'affiche aussi dans ce cas. Le
  texte dit alors qu'on peut valider, que Kesh ne reporte cette TVA dans aucun décompte (l'écriture est sans code), et
  qu'il faut vérifier le décompte final ou la déclarer soi-même ; aucune question n'est en attente, puisque l'avis n'empêche rien.

## Laissé ouvert

- Facture **fournisseur** dans une année non réglée : même silence, non visé par l'issue ; à tracer si on le veut.
- Une société réellement inscrite qui n'a jamais rempli ses réglages TVA verra l'avis à chaque facture. C'est voulu ;
  les notes de version doivent le dire.
- Limite (revue P1, L-4) : l'accord n'est pas lié à l'avis lu. Si le brouillon ou les réglages changent ailleurs entre les deux clics, la
  facture se valide sur une raison ou un montant que l'utilisateur n'a pas vus ; le bandeau les dit après. `/validate` ne porte pas de
  version, avant cette story déjà.

## Risque pour la 0.30.0

Faible avec C-1. Six tests existants rougissent à bon droit et se corrigent dans la story :
`kesh-api/tests/invoice_vat_codes_e2e.rs:413-430` (7,7 % en 2023, non assujettie, `warnings` vide) et cinq E2E, validés par
l'écran à 8,1 % sans inscription : `vat-rate-at-date`, `invoice-comment-lines`, `invoice-line-reorder`, `invoice-unvalidate`,
`fiscal-years` *(corrigé le 2026-12-26, revue P1 : la fiche n'en nommait qu'un)*. À relire aussi :
`facture-validation-pose-client`, `invoice-dialog-reopen`. Avec un `409` par défaut, le risque
deviendrait moyen : mieux vaudrait alors reporter.

## Taille et dépendances

Petite : `kesh-core` (une fonction), `kesh-db` (`invoices.rs`, `errors.rs`), `kesh-api` (`invoices.rs`, `errors.rs`), la
fiche de facture, quatre catalogues, deux documentations. Dépend de 87-7 (lecteur de booléen commun). Indépendante de 87-9.

## Notes de version

*Corrigé* — Kesh prévient avant de valider une facture qui porte de la TVA alors que la société n'est pas inscrite, ou
dont l'année n'a pas de réglages TVA. Vous pouvez valider quand même. API : avertissement `VAT_STATUS_TO_CONFIRM` dans
`warnings[]` ; booléen facultatif `acknowledgeVatStatus`. (refs #2255)

## Dev Agent Record

- **Rouge constaté avant le correctif** : `le_statut_tva_se_confirme_avant_la_validation` (`200` au lieu de `409`),
  `sans_le_booleen_la_validation_avertit_seulement` (`warnings` vide), `aucun_avis_sans_objet_et_l_ordre_des_refus`
  (`400 FISCAL_YEAR_INVALID` au lieu du `409`).
- **Correctif** : `statut_a_confirmer` (`kesh-core`), `AvisStatutTva` et `validate_invoice_confirmed` (`kesh-db`), corps facultatif de la
  route, fenêtre et bandeau de la fiche.
- **Choix** : le texte d'avant est le message du `409`, traduit par le serveur (`error-vat-status-*`) ; l'écran l'affiche tel quel. Le
  texte d'après est au catalogue de l'écran (`invoices-warning-vat-status-*`). Le lien vers les réglages n'est montré qu'à l'Administrateur.
- `details.vatAmount` est une chaîne à deux décimales.
- **Tests adaptés** : `invoice_vat_codes_e2e.rs` (7,7 % en 2023 : l'avertissement est attendu), `vat-rate-at-date.spec.ts` (second clic) ;
  gardes du front : `sitesTotal` 6323 → 6325, les deux clés du préfixe, le code au tableau des refus.
- **Mutations** : M-1 à M-7 et M-6b, toutes rouges ; en plus, l'accord tracé sans avis applicable, rouge aussi.
- **Captures** relues, en français et en allemand : les deux cas, avant et après (hors dépôt).

## Change Log

- 2026-12-26 — fiche écrite.
- 2026-12-26 — validation P1 (0/0/3/7) : textes d'après la validation, ordre des refus écrit et testé, phrase sur la
  prestation d'avant la radiation (question close), sept LOW corrigés. L'ajout au tableau de l'epic (A-L7) se fait dans
  le dépôt, avec la première étape du développement.
- 2026-12-26 — validation P2 (0/0/1/2) : les textes et le manuel disent que Kesh ne reporte pas cette TVA ; deux LOW
  corrigés.
- **2026-12-26** — textes français relus par la coordination ; validation terminée, `ready-for-dev`.
- 2026-12-26 — développement ; `review`. Lot commun avec 87-7, 87-8 et 87-9, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers : 9930 exécutés, 9929 passés, 30 ignorés, **1 échec** (`arrondi_centime_garde` : un `{:.2}` de 87-8, remplacé par `format_two_decimals`) ; après cette correction, clippy et 2642 tests rejoués, tous verts (gardes, factures, ventes, avoirs, TVA, unités de `kesh-db`), non le lot entier. Front : `check`, `lint-i18n-ownership`, Vitest 11640/11640. E2E partiel 22/22, et 2/2 en allemand ; après lui, le front n'a changé que par des gardes et le renommage d'une variable. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
- 2026-12-26 — **Revue de code P1** (avec 87-9) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW.
  - M-1 : quatre specs E2E de plus valident à 8,1 % par l'écran sans inscription ; elles passent à 0 %, la TVA n'étant pas leur sujet. Les
    autres specs qui valident une facture client à l'écran ont été relues : à 0 %, inscrites, ou déjà adaptées.
  - L-1, L-2 : manuel (l'avis reste jusqu'à ce qu'on quitte la page ; une ligne au tableau des refus, écart que ce record ne déclarait pas).
  - L-3 : sans accès aux réglages, la fenêtre dit « demandez à votre administrateur », en quatre langues.
  - L-4 : code inchangé, limite écrite à « Laissé ouvert ».
  - L-5 : l'avis prend le focus ; une touche maintenue ou répétée ne confirme plus (test unitaire et E2E au clavier).
- 2026-12-26 — **Revue de code P2, ciblée** (avec 87-9) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, corrigés. Pour 87-8 : le manuel dit que les réglages TVA
  sont réservés à l'administrateur ; après la validation, le bandeau dit aussi à qui demander ; relevé de la garde i18n commenté.
  `done`. Au commit : front ciblé seulement ; les specs E2E corrigées, `gate-ci` et l'E2E complet de fin d'epic tournent après lui.
