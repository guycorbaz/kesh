# Story 87-6a2 : Solde de l'Epic 87, écrans et issues du plafond

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Fiche courte issue du découpage de 87-6a (`split`) le
2026-12-24, à la validation P1 de 87-6a (H-1, règle de splitting). **87-6a1** (`87-6a1-solde-serveur.md`) porte le
serveur, les tests, l'outillage et A-1 ; **cette fiche** porte les écrans et les **trois issues du plafond**, avec le
seul contrôle du plafond de l'epic ; 87-6b (textes) part en dernier. Branche `story/87-6a2-solde-ecrans`, partie de
`6afab9112` (commit de contrat de 87-6a1), qui reprend `3abe6f4f5` (contrat de la revue P1 de 87-6a1). Source : le relevé du 2026-12-24 (`kesh-gate-logs/epic-tva/epic-87/87-6-releve.md`, « relevé n° k »),
la validation P1 de 87-6a (`87-6a-validate-p1.md`, M-k, L-k), la revue P3 ciblée de 87-3b (N-1). Aucune migration,
aucune route ; le seul ajout au contrat (motif `redeferral_required` et `toReverse`) est servi par 87-6a1, cette fiche
l'affiche. Choix sous « Choix » (C-6a2-k).*

## Story

En tant que **comptable d'une société en contre-prestations reçues ou au décompte annuel**,
je veux **que les écrans de l'epic disent juste — refus du différé, saisie d'un acompte, attributs d'une écriture de
transition, rôles différés d'une écriture, écart d'un acompte au rapprochement, delta d'un rectificatif**,
afin de **comprendre ce que Kesh refuse ou signale sans lire l'API**.

## Modules (six, dérogation écrite plus bas)

`frontend/src/lib/features/vat-instalments` (AC-2, AC-6), `reconciliation` (AC-1, AC-7), `journal-entries` (AC-4,
AC-5, écran de l'écriture `routes/(app)/journal-entries/[id]` compris), `vat-returns` (AC-6, la prop seulement),
`vat-mode-transition` (AC-3 : libellé du motif neuf ; `lineRoleLabel`, `vat-mode-transition-labels.ts:114-129`, y est
importé tel quel), `kesh-i18n` (clés neuves).

## Dépendance

**Après 87-6a1** : l'AC-1 affiche les motifs que crée son AC-1, l'AC-3 le motif `redeferral_required` et `toReverse` de
son AC-10, et la clé du texte « Kesh ne re-diffère pas… », que 87-6a1 écrit dans les quatre catalogues : cette story
la lit (`i18nMsg`), ne l'écrit pas.

## Acceptance Criteria

### A. Reprises (hors plafond)

1. **Libellé `failed[]` du rapprochement par motif** (relevé n° 3, suite de l'AC-1 de 87-6a1) :
   `failed-proposal-label.ts` suit `details.reason` comme le serveur : clé client
   `reconciliation-failed-vat-deferred-inconsistent` (fr-CH:7033, de-CH:6929 : **cette story seule** écrit ces deux
   clés et leurs déclinaisons par motif), **six** motifs, dont `wrong_side` avec le remède de 87-6a1 « rendre au compte
   différé le rôle *TVA due sur créances ouvertes* dans le *Plan comptable* » (le rôle se pose au plan comptable,
   `accounts/+page.svelte:106`, non dans *Paramètres → TVA*, `VatDeferredAccounts.svelte:100-104`) ; clé fournisseur
   `reconciliation-failed-supplier-vat-deferred-inconsistent` (`failed-proposal-label.ts:884`), **quatre** motifs
   (`grouped_settlement` et `wrong_side` absents, C-2b-13), son remède « attributs de ligne » relu par motif ; quatre
   locales ; « rapprochement groupé » remplacé par « plusieurs factures ». Test en table par pièce et par motif
   (`failed-proposal-label.test.ts`).
2. **Panneau des acomptes** (relevé n° 7, 8, 13 ; `VatInstalmentPanel.svelte`) : (a) `onSequenceChange` (`:125-128`)
   revalide `dueDateError` quand l'échéance proposée change ; (b) le bouton *Enregistrer* ne se déplace plus quand le
   refus disparaît à `onblur` (`:286-295`) : place du message réservée, constaté avant et après, captures ; (c)
   `VatInstalmentPanel.test.ts:228` joue `popstate` avec un `delta`, en plus de la branche « url ». Tests Vitest (a) (c),
   test de position ou E2E partiel (b).
3. **La pièce à re-différer, à l'écran de la transition** (AC-10 de 87-6a1 ; l'ex-AC-3, libellé du refus A-1, tombe ;
   décision du coordinateur, validation P5 : signalement seul, **aucune écriture à passer**). Dans le panneau de
   transition (`VatModeTransitionPanel.svelte`, `ignoredReasonLabel`, `vat-mode-transition-labels.ts:100`, type
   `VatTransitionIgnoredReason`, `vat-mode-transition.types.ts:25`), le motif `redeferral_required` a son libellé, et sous
   la pièce : la TVA et la base en cause par code et par côté (`toReverse`), puis le texte de 87-6a1 (« Kesh ne re-diffère
   pas la TVA de cette facture : elle reste déclarée comme en convenu. Faites vérifier ce point avant de déposer le
   décompte. »). Affiché **avant la confirmation** (`ignored[]` de la proposition) **et après** (`posted.redeferrals[]`,
   état `posted` du panneau, qui n'affiche aujourd'hui `ignored[]` que dans l'état `proposed`). **Signal** (validation P6, M-1) : `aCorrigerSansEtrePassee` **n'est pas** réemployé — son seul texte
   (`VatDeferredConcordance.svelte:137`, « La transition du changement de mode de { $year } n’est pas passée : les comptes
   différés et le formulaire ne la contiennent pas encore. ») serait faux pour une année aux seules pièces signalées, qui
   n'a rien à confirmer. **Aucun signal à la concordance** (rien n'y manque) ; dans le panneau de transition, en tête de
   la liste, un signal distinct (clé neuve de cette story, quatre locales) : « Des factures sont à faire vérifier : Kesh
   ne re-diffère pas leur TVA (liste ci-dessous). » Test : année aux seules pièces signalées → ce signal, et le texte
   de `VatDeferredConcordance.svelte:137` absent. **Recontrôle à l'étape 0** du développement, ligne lue citée au Change
   Log (`VatDeferredConcordance.svelte:137` et la condition de `aCorrigerSansEtrePassee`). Les autres pièces se confirment comme avant. Tests Vitest (un code, deux codes, code
   sans impôt, acquisition à deux côtés, avant et après la confirmation, année aux seules pièces signalées, signal distinct) ; E2E partiel
   du panneau de transition si son spec existe ; captures (avant, après).
4. **En-tête de `LineAttributesDialog`** (87-3b P3, N-1) : sur une écriture de transition (`isVatTransitionEntry`,
   `:148`), le texte d'en-tête ne dit plus que le code TVA se corrige ; il dit ce qui reste modifiable. Clé neuve, quatre
   locales ; test Vitest des deux cas ; capture.

### B. Les trois issues du plafond

5. **(87-2a n° 5) Rôles différés au détail d'une écriture** (L-4) : sur l'écran d'une écriture (`journal-entries/[id]`)
   et dans `LineAttributesDialog.svelte` (~`:439`, « TVA » pour `tax_deferred`), les rôles s'affichent par
   `lineRoleLabel` : `tax` « TVA », `tax_deferred` « TVA différée », `base` « Base », `base_deferred` « Base différée »
   (libellés de la fonction, lus dans les catalogues, non retapés) ; les lignes `base`, qui n'affichent aujourd'hui aucun
   rôle, montrent le leur. Test Vitest des quatre rôles aux deux sites ; capture.
6. **(87-5a L-6) Delta d'un rectificatif** (M-6) : `instalments` n'est servi que pour l'initiale retenue
   (`acomptes_tva.rs:384-390`) ; un rectificatif porte `instalments: null`. La mention « le delta du rectificatif se paie à
   part » paraît donc **sur le résumé de l'initiale remplacée** : `VatInstalmentsSummary.svelte` reçoit une prop neuve
   **facultative** (statut de la version), passée par `VatFilingSection.svelte` (`:328-329`), et affiche la mention
   quand `status === 'superseded'` ; le second appel, `VatFilingPanel.svelte:661`, ne la passe pas (version courante :
   pas de mention), et un test le dit. Le panneau du rectificatif courant ne la montre pas (il faudrait une seconde lecture : hors
   « mention d'écran ») ; dit tel quel au Change Log. Test Vitest des deux états (`superseded` : mention ; initiale
   retenue : sans ; prop absente : sans) ; capture. Si l'étape 0 montre que cela dépasse une mention d'écran (champ ou lecture neuve), l'issue
   sort du plafond (« laissé ouvert »), le Change Log le dit et l'AC tombe.
7. **(87-5b n° 1) Notice d'écart d'une candidate acompte** (L-5) : `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS`, servie par
   87-5a sur `vatLiability.notices` de la candidate et de `accepted[]`. Les types `VatLiabilityCandidate` et
   `AcceptedVatLiability` reçoivent `notices` ; la phrase affichée est celle du serveur (`n.message`), sous la ligne
   proposée et au bilan, **en plus** des phrases d'écart déjà affichées (dit au Change Log). Test Vitest ; E2E partiel :
   `vat-instalments.spec.ts` (T-21, acompte au rapprochement) ; capture.

*(Rang du relevé § 2 : AC-5 rang 1, AC-7 rang 2, AC-6 rang 3.)*

### C. Contrôle et gates

8. **Contrôle du plafond** (seul de l'epic ; méthode de l'AC-4 de la fiche d'origine `87-6-solde.md`) : pour AC-5,
   AC-6, AC-7 : ligne du relevé § 2, critère d'éligibilité (i à v de l'AC-2 d'origine), rang, test qui rougit sans le
   correctif, mutation qui le prouve ; ligne **« retenues : N ≤ 3 »** (3, ou 2 si l'AC-6 sort). Contrôle mécanique :
   nombre de `C-6a2-k` de type « retenue » = N. 87-6a1 n'en compte aucune. Une issue sortie n'est pas remplacée sans
   accord du coordinateur.
9. **Gates** (consigne du 20.12) : `front.sh` complet (check, lint i18n, Vitest, build), `textes_coherents` et gardes i18n
   (`sitesTotal` recompté par la garde) ; E2E partiel par `e2e.sh` sur un port de l'epic (3866 à 3870) : specs des
   acomptes, du rapprochement (`reconciliation-vat-liability.spec.ts`) et du journal touchés ; captures (thème clair) de
   chaque état, hors dépôt (`kesh-gate-logs/`). Aucune nextest exigée (aucun crate touché hors catalogues :
   `textes_coherents` suffit). Une passe ciblée par correctif.

## Tasks / Subtasks

- [x] **T0 — Étape 0** : branche partie du commit de contrat de 87-6a1 (`6afab9112`) ; lignes citées relues ; AC-6 jugée
  (mention seule).
- [x] **T1 — Tests d'abord** (AC-1 à AC-7), mutation rouge puis rétablie.
- [x] **T2 — Corrections** (la passe ciblée sur chacune revient à la revue de code).
- [x] **T3 — Contrôle du plafond (AC-8)**.
- [x] **T4 — Gates (AC-9)**, captures.

## Hors 87-6a (87-6a1 et 87-6a2)

| Point | Va à | Raison |
|---|---|---|
| Relevé n° 1, 2, 5, 6 (doc-comment `vat_transfert.rs:334` compris) | 87-6b | textes et commentaires |
| Relevé n° 17 à 28 (`api-external.md`, manuels, glyphe « ↔ », amendements de fiche, annotations, lignes vides) | 87-6b | documentation |
| 87-3b P3 : captures DE et IT, libellés DE « Supprimer » et « Transition » | 87-6b | textes |
| `datasheet.tex`, `marketing-brochure.tex`, `presentation-de-kesh.tex`, `bienvenue-dans-kesh.tex`, `annexes.tex`, `website/index.html`, grep de « pas encore servi » | 87-6b | textes ; le site se publie à la fusion dans `main` |
| AC-7 à AC-15 de l'origine (relecture, notes de version, réalignements, RBAC, compteurs) ; texte API et manuel de `wrong_side` et du chemin A-1 | 87-6b | relecture d'un tenant, après le code |
| Limite « Kesh ne re-diffère pas une pièce déjà transitionnée » (AC-10 de 87-6a1, AC-3) | 87-6b | nommée aux notes de version et au manuel ; l'automatisation est 87-7 (P1) |
| Limite symétrique : une correction faite à la main après le signalement n'est vue d'aucune transition reçu → convenu ultérieure (la pièce, reste nul, n'est pas proposée ; item 1 de 87-7) ; effets de L-1 de la P6 (montant de l'aperçu recalculé, figé à la confirmation, hors empreinte) | 87-6b | nommée aux notes de version et au manuel avec la précédente |
| Règle de l'avoir sous transition vivante ; annulation fournisseur datée du jour (D-19) | laissé ouvert, 87-7 | attend Q-3a-4 |
| TDFN et taux forfaitaire en reçu ; art. 79, 81, 107 OTVA | laissé ouvert, epic des transitions de méthode | hors epic |
| `scripts/gate-ci.sh`, E2E complet, PDF, `CHANGELOG.md`, README | fin d'epic, release | coordinateur |

## Table « laissé ouvert » (issues proposées non retenues, L-7 : une ligne par constat)

| Constat (relevé § 2) | Raison | Titre proposé | Label | Prio |
|---|---|---|---|---|
| 87-2a A-2 | epic des transitions de méthode | [TVA reçu] Facture différée réglée en année TDFN : refus | bug | P2 |
| 87-2a A-5 | règle métier (iv) | [TVA reçu] Classement au taux ancien après plusieurs règlements partiels | bug | P3 |
| 87-3a n° 1 | epic dédié | [TVA] Transitions de méthode et TDFN en reçu | enhancement | P3 |
| 87-5a M-2 | route neuve (iii) | [TVA] Régler un acompte hors du rapprochement d'une transaction importée | enhancement | P2 |
| 87-1a (code d'une ligne différée) | contrat (iii) | [TVA-7] Le code d'une ligne différée ne se corrige pas par « attributs de ligne » | enhancement | P3 |
| 87-5a L-7 | change l'AC-15 de 87-5a (iv) | [TVA] L'échéancier perd les acomptes légaux dès qu'un acompte est saisi | bug | P3 |
| 87-1b L4 + 87-5b L-1 | composant commun `PagePanel` (ii) | [UX] Le panneau efface la saisie sans confirmation à l'ouverture d'un autre dialogue | bug | P3 |
| 87-4 M4 | hors plafond (rang) | [TVA] Échéancier : chiffre d'affaires lu sur la seule ligne de TVA | bug | P3 |
| 87-4 L9 | hors plafond | [TVA] Échéancier sans instantané commun | technical-debt | P4 |
| 87-4 L11 | hors plafond | [TVA] Échéancier : virement de clôture et mouvement des produits | technical-debt | P4 |
| 87-4 L17 | hors plafond | [TVA] Concordance annuelle : avertir seulement du trop déclaré | enhancement | P4 |
| 87-5b, charte | hors plafond ; seulement si aucune issue ne les couvre | [UI] Écarts à la charte (rapprochement, décompte, échéancier) | technical-debt | P4 |
| 87-1b L6 | hors plafond | [UI] Mention du reçu au ton neutre (`components/ui/notice`) | technical-debt | P4 |
| 87-5b n° 2 | hors plafond | [TVA] `RECONCILIATION_TRANSACTION_NOT_DEBIT` nomme une facture fournisseur pour une cible TVA | bug | P4 |
| 87-2a n° 6 | hors plafond | [TVA reçu] Le détail d'un solde affiche « TVA corrigée » pour une extinction | bug | P4 |
| 87-2b n° 1 | hors plafond | [TVA] `CONFIGURATION_REQUIRED` d'un lot de paiement ne nomme pas la facture | technical-debt | P4 |
| 87-3a n° 2 | hors plafond | [TVA reçu] Test `reversed_after_date` côté client | technical-debt | P4 |
| 87-3a n° 3 (D-9) | hors plafond ; réserve tombée à la revue P1 | [UI] Refus de transition non annoncé avant le clic | enhancement | P4 |

Les entrées de 87-6a1 (relevé n° 12, LOW-3, A-1) sont dans sa propre table. Aucune issue n'est ouverte ni fermée par
l'agent.

## Dev Notes

- Une seule définition par phrase : la notice de l'AC-7 réemploie le texte serveur ; les libellés de l'AC-5 réemploient
  `lineRoleLabel`.
- **Dérogation de coût à la règle de splitting** (six modules pour cinq ; ce n'est **pas** l'exception codifiée de
  `CLAUDE.md`, qui vise les cycles ou les fusions intermédiaires impossibles) : `vat-returns` ne reçoit qu'une prop
  facultative (AC-6) et `vat-mode-transition` qu'un libellé, un texte et une liste sous une pièce, dans deux états du panneau (AC-3), sans logique neuve ; risque
  accepté : une revue de code de plus large rayon. **Soumise au coordinateur**, qui peut demander le découpage.

## Notes de version

Rien d'assemblé ici (87-6b). Lignes visibles :
- *Corrigé* : saisie d'un acompte — le refus d'échéance disparaît quand l'échéance proposée change, le bouton
  *Enregistrer* ne se déplace plus.
- *Modifié* : le détail d'une écriture distingue les lignes de TVA et de base différées.
- *Ajouté* : le rapprochement montre l'écart entre le montant payé et l'acompte facturé.
- *Modifié* : la version remplacée d'un décompte annuel dit que la différence du rectificatif se paie à part.
- *Corrigé* : l'écran de la transition signale, avant et après la confirmation, les factures dont Kesh ne re-diffère
  pas la TVA. *(Remplacée par 87-7b1 : la facture est reprise, 2026-12-26.)*
- *Modifié* : la fenêtre des attributs d'une écriture de transition ne propose plus de corriger le code TVA.
- *Ajouté* : annuler, après la transition, un encaissement antérieur affiche un avertissement sur la fiche de la facture ;
  la concordance montre le montant resté au compte différé.

## Choix

- **C-6a2-1** (choix) — Les trois issues du plafond sont toutes des écrans : elles sont toutes ici, avec le seul contrôle.
- **C-6a2-2** (retenue) — 87-2a n° 5, rôles différés au détail d'une écriture (rang 1, AC-5).
- **C-6a2-3** (retenue) — 87-5b n° 1, notice d'écart d'une candidate acompte (rang 2, AC-7).
- **C-6a2-4** (retenue) — 87-5a L-6, delta d'un rectificatif sur l'initiale remplacée (rang 3, AC-6).

## Dev Agent Record

### Agent Model Used

Modèle A.

### Completion Notes List

**Livré** (`a2c03fbfa`, tests `e69dc4a7b`, `2c5eac35f`, `d824daa0c`)
- AC-1 : `failed-proposal-label.ts` suit `details.reason` (six motifs client, quatre fournisseur ; motif inconnu ou
  absent : texte général) ; « rapprochement groupé » devient « règlement de plusieurs factures ».
- AC-2 : (a) refus d'échéance revalidé quand l'échéance proposée change ; (b) place du refus réservée (`min-h-4`) ;
  (c) test `popstate` avec un `delta`.
- AC-3 : libellé du motif, montants par code et par côté, texte de 87-6a1, avant et après la confirmation ; signal
  propre au panneau ; rien à la concordance (tests).
- AC-4 : texte d'en-tête propre à une écriture de transition. AC-5 : rôles par `lineRoleLabel` aux deux sites.
- AC-6 : mention sur l'initiale remplacée (prop facultative `status`). AC-7 : notice du serveur sous la ligne proposée
  et au bilan.

**Contrôle du plafond (AC-8) — retenues : 3 ≤ 3** (C-6a2-2, C-6a2-3, C-6a2-4 : trois choix de type « retenue » ; aucune
issue sortie). Critères (i) à (v) de l'AC-2 de `87-6-solde.md` tenus par les trois : constat de l'epic, module de
l'epic, ni migration ni route ni contrat neuf, aucune règle métier changée, aucun effet sur les comptes. Réserve sur
(iv) : la story compte six modules, sous la dérogation écrite aux Dev Notes.

| Rang | Issue (relevé § 2) | AC | Test qui rougit sans le correctif | Mutation jouée |
|---|---|---|---|---|
| 1 | 87-2a 5, « détail d'écriture : rôles différés non distingués », P3 | AC-5 | `LineAttributesDialog.test.ts`, `journal-entry-page.test.ts` | m7 (dialogue : 1 rouge), m8 (fiche : 2 rouges) |
| 2 | 87-5b 1, « notice d'écart d'une candidate acompte non affichée », P3 | AC-7 | `ReconciliationProposals.test.ts` ; E2E T-25 | m10 (candidate : 1 rouge), m11 (bilan : 1 rouge) |
| 3 | 87-5a L-6, « résumé des acomptes après un rectificatif », P3 | AC-6 | `VatInstalmentsSummary.test.ts`, `VatFilingSection.correction.test.ts` ; E2E T-22 | m9 (mention toujours : 3 rouges), m9b (prop non passée : 1 rouge) |

**Autres mutations**, chacune rouge puis rétablie : m1 (`wrong_side` retiré, 1), m2 (revalidation, 1), m3 (`min-h-4`, 1),
m4 (montants de la proposition, 3), m5 (`posted.redeferrals`, 1), m5c (signal, 3), m6 (en-tête de transition, 1).

**Gates**
- Front à `d824daa0c` : check 0 erreur (32 avertissements), lint i18n vert, Vitest **11219 passés** (627 fichiers). Le
  `build` de `front.sh` a été interrompu par l'arrêt de la session ; `npm run build` a été rejoué au même commit par
  `e2e.sh`, vert.
- Premier Vitest complet, à `e69dc4a7b` : 3 rouges sur 11219, trois inventaires clos que la story fait bouger, recomptés
  dans `2c5eac35f` : libellés en dur 277 → 280 (trois fonctions conformes), emplois de `Notice` du panneau de transition
  5 → 7 (le signal, avant et après). `sitesTotal` 6018 → 6034, relevé par la garde.
- Nextest ciblé à `e69dc4a7b` (`textes_coherents` et `kesh-i18n`) : 122 passés ; aucun catalogue ni fichier Rust modifié
  depuis.
- E2E partiel (cinq specs) à `d824daa0c` : **13 passés**, 0 échec.
- Deux E2E partiels antérieurs : 9 passés, 1 échec, 3 non joués chacun. L'échec, T-25 (neuf), était dans la mesure du
  test et non à l'écran : `PagePanel` défile en douceur à l'ouverture (`page-panel.svelte:47`). La première version
  comparait des positions relatives à la fenêtre (489 contre 749) ; la deuxième soustrayait deux lectures successives,
  prises pendant le défilement (456 contre 431). Les deux positions se lisent désormais en une évaluation. Les
  assertions sur le départ du refus, objet de l'AC-2 b, passaient dès le premier run.
- Non joués : E2E complet, `gate-ci.sh`, nextest complet (fin d'epic).

**Captures** (thème clair, hors dépôt : `epic-87/87-6a2/captures/`) : onze, relues une à une. Les
états de la transition et des rôles différés sont pris sur des réponses d'API simulées ; les autres sur le serveur réel.

**Écarts**
- `vat-mode-transition.test-helper.ts` (aide de test) a été modifié par un script, non par l'outil d'édition.
- L'AC-3 demande un E2E partiel du panneau : `vat-mode-transition.spec.ts` a été rejoué tel quel ; le motif
  `redeferral_required` n'y est pas monté de bout en bout, seulement en Vitest et par les réponses simulées.
- La clé `journal-entries-vat-role-tax` n'est plus lue par le frontend ; elle reste dans les quatre catalogues.

*(Ce qui précède vaut au développement, à `d824daa0c`. Les deux derniers écarts sont levés par la remédiation
ci-dessous. Annoté le 2026-12-25.)*

**Remédiation de la revue P1** (0/0/1/11 ; fusion `c5f9f5757` de `3abe6f4f5`, code `f0b66639b`, tests `d48d1526d`)
- M-1 : les douze libellés du différé incohérent, au rapprochement, reprennent mot pour mot ceux du serveur
  (`invoices-settlement-vat-deferred-inconsistent*`, `supplier-invoices-pay-vat-deferred-inconsistent*`), dans les quatre
  locales. Les clés restent distinctes (`lint-i18n-ownership`) ; `failed-proposal-label-serveur.test.ts` rougit si les
  textes divergent.
- LOW : L-1 (clé orpheline retirée), L-2 (de-CH), L-3 à L-6 (paramètres et ordre du serveur, sans `as`, sonde positive),
  L-7 (T-22 : aucun panneau d'acomptes), L-8, L-9 (`min-h-8`), L-11 (en-tête). L-10 : écart déclaré, rien à corriger.
  L-8 s'écarte du remède proposé : T-25 rétablit l'échéance, la saisie n'est plus modifiée ; le test attend donc le
  panneau fermé et aucune garde.
- Contrat de 87-6a1 : l'avertissement `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` de l'annulation d'un règlement **n'était
  pas affiché** (seul son libellé existait) ; la fiche de la facture le retient et le montre. Le genre
  `remaining_after_transition` et le reste partiel de `toReverse` s'affichent.
- E2E neuf, sur le serveur réel : « pièce à re-différer » (reçu, convenu, reçu ; ventes imposable et exonérée,
  acquisition fournisseur), avec l'annulation, après la transition, d'un encaissement antérieur.

**Mutations de la remédiation**, chacune rouge puis rétablie : r1 (texte fr de l'écran divergent, 2 rouges), r2 (texte
it-CH fournisseur divergent, 1), r3 (`warnings` de l'annulation non retenus, 1).

**Gates de la remédiation**, à `d48d1526d` (dernier commit de code)
- `front.sh` : check, lint i18n, build verts ; Vitest **11230 passés** (628 fichiers). `sitesTotal` 6035, relevé par la
  garde après la fusion.
- Nextest ciblé (`textes_coherents` et `kesh-i18n`) : 122 passés.
- E2E partiel (quatre specs) : **14 passés**, 0 échec, dès le premier passage.
- Non joués ici : les tests Rust de 87-6a1 repris par la fusion (gate de cette story), l'E2E complet, `gate-ci.sh`,
  le nextest complet.

**Captures de la remédiation** (`epic-87/87-6a2/captures-remed1/`) : `87-6a2-16` à `-20`, sur le serveur réel, et les états
rejoués par les quatre specs ; les cinq neuves et le refus d'échéance relus.

**Écart de la remédiation** : l'E2E neuf a été ajouté à `vat-mode-transition.spec.ts` par une redirection du shell, non par
l'outil d'édition ; les autres sources et les catalogues ont été modifiés par l'outil d'édition.

### File List

- `crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl`
- `frontend/src/lib/components/ui/notice-inventory.test.ts`
- `frontend/src/lib/features/journal-entries/LineAttributesDialog.{svelte,test.ts}`
- `frontend/src/lib/features/reconciliation/ReconciliationProposals.{svelte,test.ts}`
- `frontend/src/lib/features/reconciliation/failed-proposal-label.{ts,test.ts}`
- `frontend/src/lib/features/reconciliation/reconciliation.types.ts`
- `frontend/src/lib/features/vat-form/VatDeferredConcordance.test.ts`
- `frontend/src/lib/features/vat-instalments/VatInstalmentPanel.{svelte,test.ts}`
- `frontend/src/lib/features/vat-instalments/VatInstalmentsSummary.{svelte,test.ts}`
- `frontend/src/lib/features/vat-mode-transition/VatModeTransitionPanel.{svelte,test.ts}`
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition-labels.ts`
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition-state.test.ts`
- `frontend/src/lib/features/vat-mode-transition/vat-mode-transition.{types,test-helper}.ts`
- `frontend/src/lib/features/vat-returns/VatFilingPanel.test.ts`
- `frontend/src/lib/features/vat-returns/VatFilingSection.svelte`
- `frontend/src/lib/features/vat-returns/VatFilingSection.correction.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`, `journal-entry-page.test.ts`
- `frontend/tests/e2e/vat-instalments.spec.ts`

Ajoutés par la remédiation P1 (hors fichiers repris de 87-6a1 par la fusion) :

- `frontend/src/lib/features/invoices/invoices.types.ts`
- `frontend/src/lib/features/reconciliation/failed-proposal-label-serveur.test.ts` (neuf)
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `invoice-settlements-page.test.ts`
- `frontend/tests/e2e/vat-mode-transition.spec.ts`

## Change Log

- 2026-12-24 — Fiche créée (`drafted`) au découpage de 87-6a (validation P1, H-1), avec la remédiation de ses findings
  d'écran : M-3 (AC-1, six motifs et `wrong_side`), M-5 (AC-3, surface du rapprochement), M-6 (AC-6, initiale remplacée,
  prop de statut), L-4 (AC-5), L-5 (AC-7), L-7 (table une ligne par constat), L-9 (AC-9, ports et scripts).
- 2026-12-24 — **Validation P2** (`87-6a-validate-p2.md`) : findings de cette fiche, prémisses relues au code de
  `c6ca54fdd` : M-1 (AC-1 : remède de `wrong_side` vers le *Plan comptable*), L-2 (clés fr-CH:7033 et de-CH:6929 écrites
  ici seulement), L-3 (six motifs client, quatre fournisseur, `failed-proposal-label.ts:884`), L-6 (AC-6 : prop
  facultative, `VatFilingPanel.svelte:661`). Les autres findings sont dans 87-6a1.
- 2026-12-24 — **Validation P3** (`87-6a-validate-p3.md`), décision du coordinateur : l'ex-AC-3 (libellé du refus A-1)
  tombe (H-2) ; AC-3 neuve, le motif `redeferral_required` et les deux écritures à passer, à l'écran de la transition
  (H-1, AC-10 de 87-6a1) ; module `vat-mode-transition` ajouté (six), dérogation écrite.
- 2026-12-24 — **Validation P4** (`87-6a-validate-p4.md`) : AC-3, texte des deux écritures repris mot pour mot de l'AC-10 de
  87-6a1 (M-1), retour au convenu avant le paiement (M-2), code sans impôt (M-3) ; dérogation réécrite en dérogation de
  coût, soumise au coordinateur (L-4).
- 2026-12-24 — **Validation P5** (`87-6a-validate-p5.md`), décision du coordinateur : procédure manuelle abandonnée ; AC-3
  réécrite (signalement et texte « faites vérifier », avant et après la confirmation, signal de l'année aux seules
  pièces signalées) ; aucune écriture à passer.
- 2026-12-24 — **Validation P6** (`87-6a-validate-p6.md`) : M-1 (signal distinct dans le panneau, aucun à la concordance,
  recontrôle à l'étape 0), L-2 (résidu « chemin manuel » retiré), L-5 (clé du texte lue, écrite par 87-6a1), L-7 (limite
  symétrique nommée pour 87-6b). **Trend** P1 0/1/6/9, P2 0/0/3/7, P3 0/2/1/4, P4 0/0/3/6, P5 0/3/1/3, P6 0/0/1/8 (CRITICAL/HIGH/MEDIUM/LOW). **Clôture à
  la P6** sur la règle du coordinateur (le MEDIUM ne touche aucun montant : recontrôle à l'étape 0) ; statut
  `ready-for-dev`.
- 2026-12-24 — **Développement** ; statut `review`. **Étape 0**, M-1 de la P6 recontrôlé : `VatDeferredConcordance.svelte:137`
  (« La transition du changement de mode de { $year } n’est pas passée : les comptes différés et le formulaire ne la
  contiennent pas encore. ») et `vat-mode-transition-state.ts:21`
  (`etatDeLaTransition(vue) === 'proposed' && (vue.proposal?.pieces.length ?? 0) > 0`) : la condition est déjà fausse
  pour une année aux seules pièces signalées ; elle n'est ni changée ni réemployée, un test le tient. AC-6 : une prop
  facultative, sans champ ni lecture neuve, donc une mention ; elle reste dans le plafond (retenues : 3 ≤ 3). La mention
  est sur l'initiale remplacée ; le panneau du rectificatif courant ne la montre pas. AC-7 : la notice du serveur
  s'affiche en plus des phrases d'écart, qui restent.
- 2026-12-25 — **Revue de code P1** (`87-6a2-review-p1.md`) : **trend P1 0/0/1/11**
  (CRITICAL/HIGH/MEDIUM/LOW). M-1 et dix LOW remédiés, L-10 (écart de méthode) déclaré ; contrat de la revue P1 de 87-6a1
  repris (`3abe6f4f5`), l'avertissement de l'annulation affiché. La remédiation touche la production : une passe de plus
  est due. Statut `review`.
- 2026-12-25 — **Revue de code P2** (`87-6a2-review-p2.md`) : **trend P1 0/0/1/11 → P2 0/0/0/5**, boucle close.
  L-1 et L-2 remédiés dans `vat-mode-transition.spec.ts` (`2f676cfa2`, tests seuls) : bloc de la concordance attendu avant
  l'absence du signal ; les deux côtés de l'acquisition épinglés, montants en dur. L-3 va à 87-6a1, L-4 et L-5 à 87-6b.
  À ce commit : E2E de cette spec **5 passés**, 0 échec ; Vitest ciblé (`vat-mode-transition`, `vat-form`,
  `reconciliation`) **1186 passés** (48 fichiers). Gate front complet non rejoué depuis `d48d1526d`.
- 2026-12-25 — **Reprise de l'écart du contrat de 87-6a1** (`b65a97340`, fusion `fc7cc43aa`, code `c11e9971f`) : dix
  libellés du différé incohérent repris mot pour mot, quatre locales et replis ; attendus de l'avertissement et de l'écart
  de concordance ajustés. `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` sort aussi à la validation d'une facture client et
  fournisseur : les deux fiches l'affichaient déjà par leur bandeau, aucun code de production ajouté ; un test par
  fiche, rouge si les `warnings` ne sont pas retenus, et un E2E sur le serveur réel (captures `87-6a2-21`, `-22`).
  À `c11e9971f` : `front.sh` vert, Vitest **11234 passés** (628 fichiers), `sitesTotal` inchangé (6035) ; E2E partiel
  (trois specs) **10 passés**, 0 échec. Gates complets de 87-6a1 non terminés à cette date.
- 2026-12-25 — **Textes de la revue P3 de 87-6a1 repris** (`a7272e08e`, fusion `b1c159d7a`, code `ae5366096`) : dix
  libellés du différé incohérent (exercice antérieur à un exercice clos ; impôt préalable côté fournisseur), quatre
  locales et replis ; attendus de l'avertissement ajustés (TVA déclarée à la période du règlement, aucune correction à la
  main). À `ae5366096` : `front.sh` vert, Vitest **11234 passés** (628 fichiers), `sitesTotal` inchangé (6035) ; nextest
  ciblé (`textes_coherents`, `kesh-i18n`) **122 passés** ; E2E de `vat-mode-transition.spec.ts` **6 passés**, 0 échec.
- 2026-12-25 — **Intégration** : fusionnée `af1ecaab6`, gate d'intégration vert avec 87-6a1, revue d'intégration 0/0/0/3. Statut passé à `done`.
