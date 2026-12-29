# Story 87-7b1 : Re-différer une pièce déjà transitionnée

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Rédigée le 2026-12-26 ; **validée** (P4, 0/0/0/3). **P1**,
issue #2252 (première partie). Née de la scission de `87-7-avoir-sous-transition-vivante.md` (objet 1), développée avant
87-7b2 parce qu'elle supprime une **erreur de déclaration** que Kesh ne fait aujourd'hui que signaler, ou ne signale pas.
Elle porte la **table des états et des gestes**, qui fait foi pour les tests de 87-7b1 **et** de 87-7b2. Prémisses lues au
code de `6999b55d8` ; l'étape 0 les relit. Choix sous « Choix » (C-7b-k).*

> **Condition de publication : la même release que l'Epic 87.** Aucune transition n'a alors été passée par une version publiée qui
> signalait sans corriger, et le signalement se retire en entier (AC-5). **Si 87-7b1 sort après l'Epic 87**, le cas des transitions déjà
> confirmées se rouvre, et cette fiche avec lui.

## Story

En tant que **comptable d'une société qui change plusieurs fois de mode de décompte**,
je veux **que la transition vers les contre-prestations reçues remette en attente toute la TVA déclarée et pas encore
encaissée, y compris celle d'une facture déjà passée par une transition**,
afin que **chaque facture ouverte soit déclarée une seule fois, dans la bonne période, sans vérification à la main**.

## Le principe : où se trouve la TVA d'une pièce ouverte

Pour le **reste dû** d'une pièce, par code et par côté (TVA due, impôt préalable), la TVA est en deux parts :

- la part **au compte différé** : ce que le grand livre y porte, lu par `restes_de_la_piece_in_tx` (déjà juste) ;
- la part **au compte ordinaire**, donc déjà déclarée : le complément jusqu'à la TVA du reste dû.

```
attendu   = TVA de l'écriture d'origine × reste dû / TTC        (un seul prorata, au centime)
différé   = reste du compte différé
plafond   = (TVA d'origine si la pièce est écrite au convenu, sinon 0)
            − apport net des écritures de transition au compte différé
ordinaire = max(0, min(attendu − différé, plafond))
```

- Le **plafond** est ce que Kesh a réellement déclaré hors règlement : il empêche de retirer d'un compte ordinaire une TVA
  qui n'y est jamais passée (pièce écrite en reçu, jamais transitionnée : plafond 0).
- **Arrondi** : si le différé n'est pas nul et que `ordinaire` vaut au plus un centime par règlement en cours, il compte
  pour nul (arrondis successifs des transferts, angle mort A-8 de `vat_concordance_differes.rs`).
- La **base** suit la même formule ; un code sans impôt n'a que sa base, par compte de produit ou de charge.
- Si la part à retirer se prend sur deux comptes de TVA (pile), la base se partage au prorata de l'impôt retiré de chacun, le dernier
  prenant le reste : la règle actuelle de `lots_convenu_vers_recu` pour un code à deux comptes.
- La TVA d'importation est exclue de l'origine, comme aujourd'hui (`est_tva_d_importation`).

**Sur quel compte ordinaire ?** Les lignes `tax` de l'écriture d'origine et des écritures de transition **vivantes** (une transition
contre-passée et sa contre-passation s'annulent et s'ignorent) se rejouent dans l'ordre de passage, comme une **pile** : une ligne qui déclare s'ajoute au sommet, une ligne
qui retire se prend sur ce même compte, en partant du sommet. La part à retirer se prend au sommet. Dans presque tous les
cas il n'y a qu'un compte ; la pile sert quand le compte de TVA désigné a changé entre deux transitions.

Transition convenu → reçu (87-7b1), solde et avoir (87-7b2) lisent **cette seule fonction**.

## Table des états et des gestes (fait foi pour les tests)

Facture client de **1081** (1000 + 81, 8,1 %), datée du 10.3.2026, décompte semestriel ; « 2027/1 » = premier semestre
2027. T27 = transition du 1.1.2027. Un encaissement de 540.50 porte 500 + 40.50. Les montants sont la **TVA due** du
formulaire ; la base suit (81 ↔ 1000, 40.50 ↔ 500). Tout geste nouveau est daté au plus
tôt de la dernière transition de la pièce : 87-7c le garantit, 87-7b2 pour l'avoir.

### Les états d'une facture encore entièrement due

| État | Histoire | Déclaré jusque-là, par période | Différé | Ordinaire | Mode de l'année |
|---|---|---|---|---|---|
| A | écrite au convenu | 2026/1 +81 | 0 | 81 | convenu |
| B | écrite en reçu | — | 81 | 0 | reçu |
| C | A, puis T27 vers le reçu | 2026/1 +81 ; 2027/1 −81 | 81 | 0 | reçu |
| D | B, puis T27 vers le convenu | 2027/1 +81 | 0 | 81 | convenu |
| E | C, puis T28 vers le convenu | 2026/1 +81 ; 2027/1 −81 ; 2028/1 +81 | 0 | 81 | convenu |
| F | D, puis T28 vers le reçu | 2027/1 +81 ; 2028/1 −81 | 81 | 0 | reçu |
| G | E, puis T29 vers le reçu | 2026/1 +81 ; 2027/1 −81 ; 2028/1 +81 ; 2029/1 −81 | 81 | 0 | reçu |
| H | F, puis T29 vers le convenu | 2027/1 +81 ; 2028/1 −81 ; 2029/1 +81 | 0 | 81 | convenu |
| M1 | B, 540.50 encaissés en 2026/2, T27 vers le convenu, encaissement **annulé en 2027** | 2026/2 +40.50 −40.50 = 0 ; 2027/1 +40.50 | 40.50 | 40.50 | convenu |
| M2 | C, 540.50 encaissés en 2027/2, T28 vers le convenu, encaissement **annulé en 2028** | 2026/1 +81 ; 2027/1 −81 ; 2027/2 0 ; 2028/1 +40.50 | 40.50 | 40.50 | convenu |
| M3 | A, 540.50 encaissés en 2026/2, T27 vers le reçu, encaissement **annulé en 2027** | 2026/1 +81 ; 2027/1 −40.50 | 40.50 | 40.50 | reçu |

M1 à M3 sont les états **mêlés**. M2 est le cas que Kesh ne signale pas aujourd'hui : la pièce sort `already_deferred`.

### Les gestes, écritures et effet au formulaire à la période du geste

Écritures en abrégé : `Déb` débiteurs, `Prod` produit, `TVA` compte ordinaire, `Diff` compte différé ; `D`/`C` débit/crédit.

| Geste | Différé 81 (B, C, F, G) | Ordinaire 81 (A, D, E, H) | Mêlé 40.50 / 40.50 (M1, M2, M3) |
|---|---|---|---|
| Encaissement de 1081 | D Banque 1081 / C Déb 1081 ; D Diff 81 / C TVA 81 → **+81** | D Banque / C Déb → **0** | + D Diff 40.50 / C TVA 40.50 → **+40.50** |
| Encaissement de 540.50 | transfert 40.50 → **+40.50** ; reste 40.50 | **0** | transfert 20.25 → **+20.25** ; reste 20.25 |
| Perte de 1081 | D Perte 1000, D Diff 81 / C Déb 1081 → **0** | D Perte 1000, D TVA 81 / C Déb 1081 → **−81** | D Perte 1000, D Diff 40.50, D TVA 40.50 / C Déb 1081 → **−40.50** |
| Escompte de 54.05 après 1026.95 encaissés | encaissement +76.95 ; D Escompte 50, D Diff 4.05 / C Déb 54.05 → **0** | D Escompte 50, D TVA 4.05 / C Déb → **−4.05** | encaissement +38.48 ; D Escompte 50, D Diff 2.02, D TVA 2.03 / C Déb 54.05 → **−2.03** (base 25) |
| Frais bancaires, reste d'arrondi | comme un encaissement | comme un encaissement | comme un encaissement |
| Avoir de 1081 | D Prod 1000 (`base_deferred`), D Diff 81 / C Déb 1081 → **0** | D Prod 1000 (`base`), D TVA 81 / C Déb 1081 → **−81** | D Prod 500 (`base`) et 500 (`base_deferred`), D TVA 40.50, D Diff 40.50 / C Déb 1081 → **−40.50** |
| Transition suivante vers le **reçu** (1.1) | sans objet | D TVA 81 / C Diff 81 → **−81** (A→C, D→F, E→G, H→…) | M1, M2 : D TVA 40.50 / C Diff 40.50 → **−40.50** ; le différé passe à 81 |
| Transition suivante vers le **convenu** (1.1) | D Diff 81 / C TVA 81 → **+81** (B→D, C→E, F→H) | sans objet | M3 : D Diff 40.50 / C TVA 40.50 → **+40.50** |
| Annuler un règlement | contre-passe l'écriture à **sa** date, transfert compris : la TVA revient au différé | sans TVA | idem |
| Contre-passer la transition | l'inverse exact, au 1er janvier de la transition : l'état d'avant (87-7a) ; avertissement si un geste a suivi | idem | idem |
| Dévalider ; annuler ou repasser en brouillon un achat | refusé sous transition vivante (inchangé) | idem | idem |

**Contrôle de la table** : pour tout état, la somme de toutes les périodes vaut **81** après encaissement entier et **0**
après perte ou avoir. Ex. M3 et perte : 81 − 40.50 − 40.50 = 0. Le test générique T-8 le vérifie sur les onze états.

### Fournisseur, acquisition, codes sans impôt

- **Achat** de 1081 : mêmes états, sur l'**impôt préalable**, sens inversés (D→F : D Diff 81 / C impôt préalable 81, −81
  d'impôt préalable en 2028/1). Un achat se paie en entier et n'a ni solde ni avoir dans Kesh : les gestes sont le paiement et la transition.
  Les états mêlés n'existent pas (aucun paiement partiel).
- **Acquisition** (1000 à 8,1 %, entièrement déductible) : les deux côtés, chacun avec sa part et son compte, la même base.
  D→F : TVA due −81 **et** impôt préalable −81, en 2028/1 ; effet net 0, les deux chiffres bougent.
- **Code sans impôt** (exonéré, exportation) : la base seule se reclasse, sur le même compte de produit.
- **TVA d'importation** : jamais différée, jamais dans une transition.

## Modules

`kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/src/lib/features/vat-mode-transition` (textes), manuel et API.
**Aucune migration** : tout se lit dans les écritures et l'audit existants.

## Acceptance Criteria

0. **Étape 0.** Relire au code du jour les sites cités ; rejouer à la main la colonne « Déclaré » des onze états et la
   recopier au Change Log avant d'écrire un test. Un écart avec la table : s'arrêter et le dire.
1. **La fonction pure**, dans `vat_mode_transition.rs` (cœur) : entrées = lignes d'origine (ordinaires ou différées), restes,
   apport net des transitions, lignes `tax` d'origine et de transition dans l'ordre, reste dû, TTC, nombre de règlements en
   cours ; sortie = par (côté, code) le différé, l'ordinaire, la base, et l'ordinaire par compte. Elle remplace
   `parts_a_reprendre`. Tests unitaires sur les onze états, plus les bornes : plafond, centime, pile, code sans impôt.
2. **Le dépôt lui donne ce qu'il lit** (`pieces_ouvertes_in`, `vat_mode_transitions.rs:880`) : pour **toute** pièce nommée par une
   transition, écrite en reçu **ou au convenu** (aujourd'hui : en reçu seulement, `:1036`). Les lignes `tax` de transition
   portent une base déclarée : elles ne passent pas par le filtre de la TVA d'importation (piège 2 de 87-7).
3. **La transition convenu → reçu écrit la part ordinaire** de chaque pièce (`lots_convenu_vers_recu`) : D, E, H, M1, M2 comme A.
   La pièce entre dans `proposal`, l'aperçu, l'empreinte et la confirmation, par le chemin existant ; la partie sans part ordinaire
   reste `already_deferred`. Pour une pièce jamais transitionnée, la sortie est **identique à aujourd'hui**, empreinte comprise.
4. **Le retour au convenu** (F → H) et le règlement (F) n'ont pas de code neuf : le reste entier se transfère. Prouvé, non réécrit.
5. **Le signalement disparaît en entier** (voir la condition de publication) : motif `redeferral_required`, `toReverse`,
   `posted.redeferrals[]`, leur écriture et leur relecture dans l'audit, `parts_a_reprendre`, `SortieDuDiffere.comptes_tva`, le bloc du panneau, ses clés
   dans les quatre langues, ses types et ses tests. Un ancien audit d'essai qui porte encore ces champs se lit sans erreur : ils
   sont ignorés. Le motif `already_deferred` reste, pour une pièce sans part ordinaire.
6. **La concordance** des comptes différés reste sans écart dans les états F, G, H et après la transition d'une M1 ou M2 ;
   l'écart `remaining_after_transition` d'une M1 ou M2, au convenu, s'éteint à cette transition.
7. **Textes**, quatre langues, API et manuel. Manuel (`rapports-comptables.tex`) : le paragraphe « Les factures à faire vérifier »
   (`:603`), le motif « écrite en reçu, passée au convenu » de la liste de l'aperçu et les quatre limites qui en dépendent (`:614`, `:615`,
   `:616`, `:622`) disparaissent, remplacés par une phrase : « Une facture passée par plusieurs changements de mode est reprise à chaque
   transition, pour la part encore due. » `docs/api-external.md` : le § « Pièces à re-différer » est retiré jusqu'à sa dernière phrase (la
   limite de la correction à la main), avec les champs du contrat et la limite de M2 ; une phrase dit la reprise. `.tex` seul.
   - **Rôle retiré** (`docs/api-external.md:1507-1517`, `facturation.tex:1186`) : le règlement n'est refusé que si l'ancien compte porte encore un solde pour la facture.
   - **Avertissement de 87-6c** (`invoices-warning-deferred-restored-after-transition`) et manuel (`rapports-comptables.tex:620`, `facturation.tex:1199`) : ils distinguent
     les deux cas de Q-7b-1. L'avertissement ajoute : « Si le paiement n'avait jamais eu lieu, ou si la facture était déjà ouverte au 1er janvier, sa TVA se déclare à la
     première période de { $year } : si aucune facture reprise n'est réglée, soldée ou annulée par un avoir, contre-passez toutes les écritures de la transition et confirmez-la de nouveau ; sinon,
     faites vérifier ce point. »
   - **Notes de version déjà assemblées** : dans `epic-87-recu-periodes-acomptes.md`, l'entrée « Corrigé » qui commence par « À la transition vers les contre-prestations
     reçues, une facture déjà passée… » et les trois premières « Limites connues » sont remplacées par la note de cette fiche, avec l'entrée
     « Ajouté / API » (`redeferral_required`, `toReverse`, `posted.redeferrals[]`) et la limite « écrite au convenu, passée au reçu puis revenue… n'est pas signalée » ; celles de 87-6a1 et de 87-6a2 sont
     annotées « remplacée par 87-7b1 ». Ces fichiers changent **avec le code**, non avant.
   **Capture** : aperçu avec une facture reprise.
8. **Un compte différé soldé ne compte plus parmi les comptes de la pièce** (`sommer`, `vat_transfert.rs:420`, par code et par côté). Un compte dont les
   lignes `tax_deferred` ont une somme nulle n'entre ni dans `several_deferred_accounts`, ni dans `wrong_side`. Ses bases déclarées
   restent comptées. Si tous sont soldés, le compte rendu est le dernier mouvementé. Deux comptes au solde non nul : refusés, comme aujourd'hui.
   - **Le côté d'un compte sans rôle de TVA** (facture fournisseur) : le sens de sa **première ligne** parmi toutes les écritures de la pièce, dans l'ordre, transitions
     contre-passées ignorées — crédit : TVA due ; débit : impôt préalable. Un compte de TVA entre toujours dans une pièce par son sens naturel, à l'achat comme à la transition. **Une seule
     fonction** pour les lignes différées et ordinaires : elle remplace la lecture par le seul rôle de `cote_de_la_ligne` (`vat_transfert.rs:404`), de
     `ligne_differee` (`vat_mode_transitions.rs:714`), de la lecture des lignes `tax` (`:1011`) et des comptes de transition (`:820`), et sert à l'apport net. Un
     compte qui a son rôle se lit comme aujourd'hui ; une facture client est toujours du côté de la vente.
   - **Lecteurs**, relus au code : règlement (`:680`), solde (`invoice_settlements_write.rs:753`), annulation d'un achat
     (`supplier_invoices.rs:3731`), transition (`vat_mode_transitions.rs:1026`), contribution des transitions (`:516`, `:778`). Aucun n'y perd de refus utile.
   - L'**apport net des transitions** (AC-1) se somme par code et par côté, **tous comptes confondus** : après un changement de rôle, il porte −81 sur
     l'ancien compte et +81 sur le nouveau, ce que la lecture actuelle (`:778`) refuse. Il ignore aussi `wrong_side` : seul le côté compte.
9. **Un compte de TVA qui a perdu son rôle**, alors qu'une part à en retirer y reste : la confirmation entière est refusée, comme aujourd'hui (`400
   VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`, contrôle de la création d'écriture). Le refus ne dit aujourd'hui que « Ligne N » : à la confirmation d'une transition, il porte en
   plus `accountNumber` et `pieceLabel`, et son message dit : « Le compte { $account } n'a plus le rôle de TVA : la facture { $piece } ne peut pas être reprise. Rendez-lui
   ce rôle dans le Plan comptable le temps de confirmer, puis remettez-le au compte actuel. » Pas de blocage neuf à l'aperçu : `blockers` ne porte que des codes, sans
   compte. Le geste marche, car ce sens n'emploie pas le compte de TVA désigné. **Limite** écrite au manuel et à l'API : si des factures ouvertes tiennent leur
   TVA sur **deux** comptes successifs, un seul peut avoir le rôle ; Kesh ne peut pas confirmer, faites vérifier ce point.

## Tests et mutations

Serveur : `vat_mode_transitions_e2e.rs` ; formulaire lu période par période (`par_periode`), différé au grand livre.

| Test | Attendu (TVA due, sauf mention) | Mutation qui doit le faire rougir |
|---|---|---|
| T-1 (AC-1) cœur, onze états | colonnes « Différé » et « Ordinaire » | M-1 : complément calculé sur la TVA entière et non sur celle du reste dû |
| T-1b (AC-1, plafond) B, 200 puis 200 encaissés en 2026, T27 (51.02 déclarés), T28 | 2028/1 **−51.02**, compte de TVA à la part encaissée | M-1b : plafond retiré (−51.03) |
| T-2 (AC-1, centime) A, 200 encaissés en 2026, T27 (66.01), 200 encaissés en 2027 (différé 51.02, attendu 51.03) | ordinaire 0 | M-2 : règle du centime retirée (0.01) |
| T-3 (AC-3) D → F ; payée en 2029, puis jamais payée | 2027/1 +81, 2028/1 −81, 2029 +81 ; sinon rien après | M-3 : pièce ignorée comme aujourd'hui |
| T-4 (AC-3) D, 540.50 encaissés en 2027, T28 | 2028/1 −40.50 ; solde encaissé en 2029 : +40.50 ; total 81 | M-4 : prorata appliqué deux fois (−20.25) |
| T-5 (AC-2, 3) M2 → T29 | 2029/1 −40.50 ; différé 81 ; encaissement de 1081 en 2029 : +81 ; total 81 | M-5 : lecture limitée aux pièces écrites en reçu |
| T-6 (AC-3) M1 → T28 | 2028/1 −40.50 ; différé 81 | M-6 : différé déjà porté non déduit (−81) |
| T-7 (AC-1, 3) E, compte de TVA désigné changé avant T28, T29 | la part sort du compte de T28 ; celui de la vente reste à 0 | M-7 : compte lu sur la vente |
| T-7b (AC-1) D sur le compte X, 540.50 encaissés, T28 (−40.50 en X), T29 sur le compte Y (+40.50), T30 | 40.50 sortent de Y, base 500 ; X garde les 40.50 encaissés | M-7b : pile prise par le bas |
| T-8 (AC-3, 4) les onze états × encaissement entier ; F × perte | total de toutes les périodes 81 ; 0 | M-8 : signe d'une transition ignoré dans l'apport net |
| T-9 (AC-4) F → H, puis encaissement de 1081 en 2029/2 | 2027/1 +81, 2028/1 −81, 2029/1 **+81**, 2029/2 0 ; différé 0 | M-9 : pièce re-différée écartée de la transition vers le convenu |
| T-10 (AC-3) achat D → F → payé ; acquisition D → F ; code sans impôt D → F | impôt préalable −81 puis +81 ; deux côtés à −81, base des deux côtés ; base seule | M-10 : base écrite d'un seul côté |
| T-11 (AC-3) pièce jamais transitionnée | proposition et empreinte égales à celles d'avant (valeurs figées avant le changement) | M-11 : lignes de l'aperçu dans un autre ordre |
| T-12 (AC-3) D, T28 contre-passée puis reproposée ; pièce modifiée entre lecture et confirmation | reproposée à l'identique, 2028/1 −81 en tout ; `VAT_TRANSITION_PROPOSAL_CHANGED` | M-12 : contre-passation non comptée |
| T-13 (AC-5) ancien audit d'essai avec `redeferral_required` et `toReverse` | la vue rend ses écritures, sans erreur ni signalement | M-13 : `details.ignored[]` rejeté quand un motif est inconnu |
| T-14 (AC-6) concordance F, G, H, M1 et M2 après transition | sans écart | M-14 : lots de la pièce écrits sans rôle différé |
| T-15 (AC-8) achat de 1081 en état D, différé sur X ; rôle passé de X à Y ; T28 ; payé en 2029/2 | impôt préalable 2027/1 +81, 2028/1 −81, 2029/2 **+81**, base 1000 ; paiement accepté, `D Impôt préalable 81 / C Y 81` ; X et Y à 0. De même pour une facture client | M-17 : tout compte mouvementé compté |
| T-15b (AC-8) même achat, non payé, T29 vers le convenu ; puis payé | 2029/1 +81, sorti de Y ; paiement sans transfert ; total 81. Variante non payée, T30 vers le reçu : −81, sorti du compte de T29 | M-17b : apport net lu avec le refus des deux comptes |
| T-15d (AC-8) acquisition écrite en reçu, déductible à 100 % puis à 0 %, T27 ; rôle « TVA due sur créances ouvertes » déplacé ; T28 ; payée en 2029 | 100 % : TVA due 2027/1 +81, 2028/1 **−81**, 2029 +81, et l'impôt préalable de même ; 0 % : la TVA due seule ; base 1000 | M-17d : compte sans rôle lu du côté de l'achat |
| T-15e (AC-8) acquisition écrite au **convenu** (A), T27 ; rôle « TVA due » passé de X à Y ; T28, T29 | 2029/1 : TVA due −81, sortie de Y, et impôt préalable −81 ; X à 0 | M-17e : lignes `tax` d'origine et de transition lues par le seul rôle (X passe du côté de l'achat) |
| T-16 (AC-9) D, rôle « TVA due » déplacé de X à Y, T28 ; puis rôle rendu à X | `400`, le message et `details` nomment X et la facture, rien d'écrit ; `201`, 2028/1 −81 sorti de X | M-18 : compte absent du refus ; M-18b : part retirée de Y |
| V-1 (AC-5) Vitest du panneau, E2E existant adapté | une facture reprise s'affiche comme les autres ; aucun bloc « à faire vérifier » | M-15 : ancien bloc gardé |
| L-1 (AC-7) garde des clés (quatre langues, `sitesTotal` recompté) ; assertion neuve dans `textes_coherents.rs` : `redeferral_required` absent de l'API et « Les factures à faire vérifier » du manuel | absents | M-16 : une limite laissée au manuel ou à l'API |

Les tests existants `signalement_des_pieces_a_re_differer` et `signalement_fige_a_la_confirmation` portent un comportement retiré : le premier
devient T-3, le second T-13. Changent aussi : `encaissement_annule_apres_la_transition`, `deux_encaissements_annules_apres_la_transition`,
`derapprochement_unitaire_client_apres_la_transition`, les tests du cœur sur la pièce à re-différer (`vat_mode_transition_tests.rs:635` et suivantes) et
`notice-inventory.test.ts` (panneau de transition : 7 avis, puis 5). Chaque assertion modifiée est nommée au Change Log.

## Laissé ouvert

- Un compte de TVA archivé depuis refuse la confirmation entière, comme aujourd'hui pour une facture jamais transitionnée.
- M1 à M3, et une pièce entièrement payée avant la transition dont le paiement est annulé après, attendent un règlement ou la transition suivante : Q-7b-1.
- La tolérance d'un centime par règlement de `parts_ordinaires` peut taire une vraie part déclarée de quelques centimes, après beaucoup de règlements sur un
  petit reste (revue P1, L-5).

## Dépendances et taille

Après **87-7a** et **87-7c** ; à publier avec **87-7b2**. **Moyenne** : une fonction du cœur et ses tests, une lecture du dépôt, textes ; environ 15 fichiers.

## Notes de version

- **Changements de mode de TVA successifs** : une facture déjà passée par une transition et encore ouverte est reprise à la
  suivante. Sa TVA revient en attente et se déclare au paiement. (#2252, en partie)
- *Limite connue* : une facture dont la TVA est sur un compte qui n'a plus le rôle de TVA empêche de confirmer ; Kesh nomme le compte et le geste.

## Choix

- **C-7b-1** — La TVA du reste dû part de l'écriture d'origine, au prorata une seule fois ; le différé se lit au grand livre ;
  l'ordinaire est le complément, plafonné. Une seule fonction pour trois gestes.
- **C-7b-2** — Compte ordinaire par pile, plutôt qu'au prorata : seul moyen de laisser en place la TVA des parts déjà encaissées.
- **C-7b-3** — La part re-différée va au compte différé désigné, comme aujourd'hui ; aucun compte propre à la pièce.
- **C-7b-6** — Le solde du compte dit s'il compte encore, non son rôle du jour : un rôle déplacé ne bloque plus une pièce dont l'ancien compte est à zéro.
  Son côté se lit à sa première ligne, non à un calcul de base.

## Questions au décideur TVA (confirmées)

- **Q-7b-1 — TVA revenue au différé pendant une année au convenu** (M1, M2 : un encaissement d'avant la transition est annulé après). Deux cas, que
  l'avertissement et le manuel distinguent :
  - le paiement avait eu lieu et a été **rendu ensuite** : la créance n'était pas ouverte au changement de mode. L'art. 106 OTVA ne dit rien, à notre
    lecture, d'une créance qui se rouvre après. *Recommandation* : garder le comportement actuel, la TVA se déclare au règlement suivant ;
  - le paiement était une **erreur de saisie** : la créance était ouverte, et l'art. 106 al. 1 let. a OTVA demande de la déclarer à la première période de
    l'année au convenu. *Recommandation* : le geste de l'AC-7, qui la
    corrige exactement ; décompte déjà déposé : le rouvrir, puis rectificatif. **Les deux cas confirmés le 2026-12-26.**
- **Q-7b-2 — Chiffres du formulaire d'une re-différée** : comme la première transition (C-0-28), la diminution de base va au **chiffre 235**, non au
  chiffre 200 de la vente, à la période du 1.1 ; le retour au convenu va aux chiffres 200 et 3xx. *Recommandation* : oui, aucune règle différente trouvée. **Confirmée le 2026-12-26.**

## Dev Agent Record

**Étape 0.** Sites cités relus au code. Le défaut de #2252 (pièce écrite en reçu, passée au convenu, encore ouverte à la transition suivante) a d'abord été
reproduit par un test rouge sur le code d'avant, aux montants de la fiche. La colonne « Déclaré » des onze états a été rejouée à la main, sans écart :
A 81 ; B 0 ; C 81, −81 ; D 81 ; E 81, −81, 81 ; F 81, −81 ; G 81, −81, 81, −81 ; H 81, −81, 81 ; M1 0, 40.50 ; M2 81, −81, 0, 40.50 ; M3 81, −40.50.
Les onze états sont aussi montés un à un sur le serveur et lus au formulaire par semestre.

**Livré.** `parts_ordinaires` (cœur) remplace `parts_a_reprendre` : ce que Kesh a déclaré et qui n'est pas encore encaissé, par côté, code et compte. Le dépôt
lui donne les passages de **toute** pièce portée par une transition vivante. Le signalement `redeferral_required` est retiré (serveur, écran, quatre langues,
API, manuel). Un compte différé soldé ne compte plus ; un compte de TVA sans rôle est nommé au refus. Aucune migration.

Lot de tests commun aux deux stories (87-7b1 et 87-7b2), au code des deux réunies, le 2026-12-26 ; il couvre aussi 87-7a et 87-7c :

- fmt et clippy du workspace (toutes cibles) : verts.
- nextest `kesh-db`, `kesh-api` et `kesh-i18n` entiers : 8213 exécutés, 8212 passés, 29 ignorés, **1 échec** : la garde des attributs `#[sqlx::test]`
  ne lisait pas celui d'une macro de test, qui n'ouvrait pas sa ligne. Attribut mis sur sa ligne ; la garde et `vat_mode_transitions_e2e` rejouées : 146/146.
  Trois tests renforcés ensuite (mutations survivantes) ; `kesh-core`, la bibliothèque de `kesh-api` et `vat_mode_transitions_e2e` rejoués : 2547/2547.
  **Le lot entier n'a pas été rejoué après ces retouches de tests** ; aucune ligne de production n'a changé depuis.
- Front : `check` sans erreur, `lint-i18n-ownership` vert, Vitest 11637/11637 (premier passage : 6 échecs, deux compteurs et quatre textes attendus).
- E2E partiel : `vat-mode-transition.spec.ts`, 12/12. La suite E2E complète n'a pas tourné.
- Le commit de 87-7b1 seul compile, tests compris (`cargo check --tests`, quatre crates) ; ses tests n'ont tourné qu'avec 87-7b2.

**Mutations** : 22 côté serveur et une au front (M-15), **toutes rouges** après trois reprises. M-1b survivait : pour l'impôt, la pile borne déjà la part, le
plafond ne se voit que sur un code sans impôt, cas ajouté au test. M-11 et M-18b étaient sans effet telles qu'écrites (l'empreinte trie elle-même ses
pièces ; le compte désigné n'est pas lu dans ce sens) : refaites. **M-17b n'est pas jouable** : le chemin qu'elle suppose n'existe pas.

**Captures** (thème clair, hors dépôt, `epic-87/87-7/captures/`) : 87-7b1-01, 87-7b1-02.

## Change Log

- 2026-12-26 — Fiche rédigée, scission de 87-7 (objet 1 et table commune), sur le code de `6999b55d8`. Montants calculés à la
  main ; rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P1 (commune avec 87-7b2) : 0 CRITICAL, 1 HIGH, 2 MEDIUM, 7 LOW, tous confirmés au code. Ici : H-1 (geste « repasser la
  transition » retiré, condition de publication écrite en tête), M-1 (compte différé propre à la pièce retiré), L-1 à L-3, L-5, L-6 corrigés, L-4 sans
  objet après M-1. Escompte mêlé recalculé à la main : 38.48, puis 2.02 et 2.03.
- 2026-12-26 — AC-8 ajouté sur décision (T-15, T-15b, T-15c) : un compte différé soldé ne compte plus ; point retiré de « Laissé ouvert ».
  Montants calculés à la main ; rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P2 : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW, tous confirmés, et trois LOW venus de 87-7b2. La garde de la base négative est retirée : le côté d'un
  compte sans rôle se lit à sa première ligne (AC-8, T-15d, T-15e). AC-9 et T-16 ajoutés (compte sans rôle, nommé). Notes de l'epic nommées (AC-7). Q-7b-1 et
  Q-7b-2 précisées, hypothèse de date écrite à la table. Rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P3 : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW, traités (T-15e refaite depuis A, T-15c retirée, notes de l'epic complétées, transitions contre-passées ignorées
  dans la pile et la première ligne ; L-3 sans objet). Accordée à la contre-passation datée de la transition (87-7a) et à la borne unique (87-7c). Rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P4 ciblée : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, corrigés (« soldée ou annulée par un avoir », « geste nouveau », M-17e) ; redites retirées. **Fiche validée.** Rien
  n'a été compilé ni exécuté.
- 2026-12-26 — **Développement** (même branche, un lot de tests avec 87-7b2). Tests et assertions changés de sens :
  - `signalement_des_pieces_a_re_differer` et `signalement_fige_a_la_confirmation` retirés : le premier devient `etats_encaisses` et
    `re_differee_achat_acquisition_et_code_sans_impot`, le second `ancien_audit_de_transition_lu_sans_signalement`.
  - `encaissement_annule_apres_la_transition`, `deux_encaissements_annules_apres_la_transition`, `derapprochement_unitaire_client_apres_la_transition` :
    la pièce est reprise en 2029 pour la part déclarée, au lieu d'être signalée.
  - Cœur : `acquisition_et_code_sans_impot`, `encaissement_annule_apres_la_transition_l_ecart_seul`, `piece_a_re_differer_signalee_au_reste_du` et
    `sans_sortie_ou_a_reste_non_nul_deja_differee` remplacés par six tests de `parts_ordinaires` ; de 22 à 24 tests.
  - Front : `VatModeTransitionPanel.test.ts`, `VatDeferredConcordance.test.ts`, `vat-mode-transition-state.test.ts`, `notice-inventory.test.ts` (7 avis,
    puis 5) ; le texte complet de `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` dans quatre tests ; `sitesTotal` 6329 → 6323, libellés conformes 263 → 262.
  - Empreintes de T-11 relevées sur le code d'avant la story, identiques.
- 2026-12-26 — **Revue de code P1** (87-7b1 et 87-7b2 ensemble) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW. Ici : chiffre 235 vérifié à une re-différence (L-3) ; limite
  L-5 à « Laissé ouvert ». Le reste dans 87-7b2.
  Lot commun aux quatre stories, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers :
  8603 exécutés, 8601 passés, 30 ignorés, **2 échecs**, deux attentes fausses de tests neufs (l'une à T-2 de 87-7c, l'autre à la revue P1 de 87-7b2), corrigées ; `vat_mode_transitions_e2e` et
  `test_schema_guard` rejouées : 148/148, aucune ligne de production changée depuis le lot. Front : `check` sans erreur, `lint-i18n-ownership` vert,
  Vitest 11635/11635. E2E partiel : `vat-mode-transition.spec.ts` et `vat-received-screens.spec.ts`, 13/13. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
- 2026-12-26 — **Revue de code P3, ciblée** (les trois remédiations de P2) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, corrigés dans la story. Rien ici : L-1 est à 87-7b2, L-2 à 87-7a, L-3 à 87-7c. Aucune ligne de production changée.
  Boucle terminée, `done`. Lot commun avec 87-7, 87-8 et 87-9, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers : 9930 exécutés, 9929 passés, 30 ignorés, **1 échec** (`arrondi_centime_garde` : un `{:.2}` de 87-8, remplacé par `format_two_decimals`) ; après cette correction, clippy et 2642 tests rejoués, tous verts (gardes, factures, ventes, avoirs, TVA, unités de `kesh-db`), non le lot entier. Front : `check`, `lint-i18n-ownership`, Vitest 11640/11640. E2E partiel 22/22, et 2/2 en allemand ; après lui, le front n'a changé que par des gardes et le renommage d'une variable. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
