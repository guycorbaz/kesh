# Story 87-7b2 : Escompte, perte et avoir d'une pièce sous transition

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes ». Rédigée le 2026-12-26 ; **validation terminée**. **P1**,
issue #2252 (seconde partie). Née de la scission de `87-7-avoir-sous-transition-vivante.md` (objets 2 et 3). La règle de l'avoir est
**tranchée** (C-0-30, décision du décideur TVA du 2026-12-25). La **table des états et des gestes** de
`87-7b1-re-differer-piece-transitionnee.md` fait foi ; elle n'est pas recopiée ici. Prémisses lues au code de `6999b55d8` ;
l'étape 0 les relit au code fusionné de 87-7b1. Choix sous « Choix » (C-7b2-k).*

## Story

En tant que **comptable d'une société qui a changé de mode de décompte**,
je veux **accorder un escompte, passer une perte ou émettre un avoir sur une facture reprise par une ou plusieurs transitions**,
afin que **la TVA soit corrigée là où elle se trouve, sans avoir à défaire la transition**.

## Contexte (lu au code)

- **Escompte et perte** (`invoice_settlements_write.rs`, `write_off_invoice`). Un solde porte toujours sur tout le reste dû.
  Deux chemins s'excluent : un reste différé non nul est éteint (`Issue::Eteinte`) et **rien d'autre** n'est corrigé ; un reste
  nul corrige la TVA ordinaire, au compte de **la** transition vivante (`tva_de_la_transition_in:461`, qui en exige exactement
  une). D'où : E et H refusés `SALE_VAT_NOT_FOUND`, M1 à M3 déclarés 40.50 de trop, **sans avis**.
- **Avoir** (`credit_notes.rs`, `create_credit_note`) : toujours de la facture entière, une seule fois, jamais sur une
  facture réglée même en partie. Il est refusé sous toute transition vivante (`refuser_si_transition_in`). Il écrit le miroir
  de la vente (`miroir_de_la_vente`). Un avoir émis ne s'annule pas dans Kesh.
- `restes_de_la_piece_in_tx` lit déjà l'écriture de l'avoir émis : les lignes différées de l'avoir soldent le différé.
- Aucun solde ni avoir **fournisseur** dans Kesh : cette fiche ne touche que les factures client.

## Modules

`kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/src/lib/features/{invoices,journal-entries}` (textes, avis), manuel et API. Le cœur
n'est touché que si une entrée manque à la fonction de 87-7b1. **Aucune migration.**

## Acceptance Criteria

0. **Étape 0.** Relire les sites cités et la fonction livrée par 87-7b1 ; recopier au Change Log les lignes « Perte », « Escompte » et
   « Avoir » de la table, puis développer.
1. **Escompte et perte, différé nul (D, E, H)** : le **chemin existant** calcule tout — pied par taux, ventilation par code, décision de codage,
   recodage, avertissements, année non servie. La fonction de 87-7b1 ne fournit que **le compte de TVA de chaque code** : il remplace celui de
   chaque ligne de TVA **codée** de la vente, écrite au convenu ou en reçu, avec le rôle `tax`, et seulement pour une facture qu'une transition porte.
   Une ligne sans code garde son compte et son chemin d'aujourd'hui. `tva_de_la_transition_in` disparaît, avec son exigence d'une seule
   transition vivante. **Deux comptes ordinaires pour un même code** : `409 SALE_VAT_NOT_FOUND`, rien d'écrit, ici comme à l'AC-2.
2. **Escompte et perte, état mêlé (M1, M2, M3)** : le bras du transfert de `write_off_invoice`, qui éteint déjà la part différée, reçoit en plus
   les parts ordinaires. Les comptes ordinaires entrent dans
   le verrou et le contrôle « actif » du solde, qui ne lisent aujourd'hui que ceux de la vente et du différé (compte archivé : refus existant).
   Une fonction voisine de `parts_de_solde_eteintes` les construit en `PartDeSolde` : par code, impôt et base **de la fonction de
   87-7b1** (TVA du reste dû − part éteinte), ligne `tax` à base déclarée sur le compte ordinaire, groupe propre à la suite des parts éteintes,
   taux lu comme pour celles-ci. `write_off_journal_lines` écrit le tout : débit de la nature = montant − toute la TVA corrigée.
   `writeOffVat` et l'audit portent les deux parts. Un code sans impôt réduit sa base ordinaire par `BaseDeSolde`, aux mêmes conditions qu'hors
   transition (jamais sur un compte de charge) ; sur un compte de charge, le bras rend l'avertissement `untaxed_part`, comme le chemin codé
   (`avertissement_part_sans_tva`), dès que cette base ordinaire n'est pas nulle. Ni décision de codage, ni recodage : le bras n'en a pas. **Année non servie**
   (taux de la dette fiscale nette, taux forfaitaires, fin d'assujettissement) : le solde d'une pièce qui a un différé y est déjà refusé (`400
   VAT_TAX_LINE_NOT_ALLOWED` ou `VAT_CODE_NOT_VALID_FOR_METHOD`, `deferred_document`) ; la pièce mêlée l'est de même, rien d'écrit.
   Le reste ne change pas : pièce sans transition, état C, F ou G (différé seul), frais bancaires et reste d'arrondi.
3. **L'avoir sous transition vivante est admis** (C-0-30). Le miroir de la vente se calcule comme aujourd'hui ; puis chaque ligne
   de TVA et de base se découpe en deux parts : la part différée en `tax_deferred` (sans base déclarée) sur le compte différé de la pièce et
   `base_deferred` sur le produit ; la part ordinaire en `tax` sur ses comptes et `base` sur le produit. Les deux parts
   gardent le **groupe de la vente** ; la ligne `tax` n'a pas de base déclarée : sa base se lit dans le groupe, comme à la vente. Une part nulle n'écrit pas de ligne.
   Une base répartie sur plusieurs comptes de produit se partage par `repartir_au_plus_fort_reste`. Après l'avoir, le différé de la pièce
   est **nul** en impôt et en base. Tous les comptes écrits sont verrouillés et contrôlés avec les autres (étape 3 ter) ; un compte
   archivé est nommé (`CreditNoteAccountsArchived`).
4. **La date** : l'avoir appelle la borne de 87-7c, comme l'escompte et la perte. Daté strictement avant la dernière transition vivante : `409 VAT_TRANSITION_POSTED_FOR_PIECE`
   avec `notBefore`, et ce texte : « Une transition TVA du { $date } porte sur cette facture : datez l'avoir de ce jour au plus tôt. » Le 1er janvier est admis.
   *Pourquoi* : E, avoir du 20.12.2027 : 2027/2 −81 et 2028/1 +81, deux périodes fausses.
5. **Un avoir que Kesh écrirait sans code** (année non servie, repli de la décision) sur une facture sous transition vivante reste refusé comme
   aujourd'hui, dans tous les états : `409 VAT_TRANSITION_POSTED_FOR_PIECE`, sans `notBefore`, avec un texte propre : « Kesh ne peut pas corriger la TVA de cette facture : à cette date, il
   écrirait l'avoir sans code TVA. Vérifiez que les codes TVA de la facture sont actifs et que la méthode de l'année est la méthode effective ; sinon, faites vérifier ce
   point. » Un seul texte pour toutes les causes (`diminutions_tva.rs:571`, `decider_codage_diminution`). C'est une limite voulue : sans code, la TVA en
   attente ne serait pas soldée (C, F, G, M1 à M3), et celle déjà déclarée ne serait pas corrigée au formulaire (D, E, H).
6. **Contre-passer la transition après un avoir** : l'avoir est un des gestes faits « depuis » de 87-7a (`since`, genre `credit_note`). Rien à ajouter,
   seulement à prouver, avec l'avis de 87-7a. Un avoir émis ne s'annule pas : le § *Annuler* du manuel ajoute « Si la facture a été annulée par un avoir, faites vérifier ce point. » Une facture annulée par un avoir n'entre plus dans aucune transition (elle n'est
   plus `validated`) : prouvé.
7. **Refus gardés** : dévalidation, annulation et repassage en brouillon d'un achat. Leur texte et celui de la dévalidation, qui
   conseillent de contre-passer puis d'émettre un avoir, conseillent maintenant pour une facture client : « Émettez un avoir, ou contre-passez d'abord la
   transition. » Le second geste sert quand l'avoir est refusé (AC-5).
8. **Textes**, quatre langues, API (route de l'avoir, avec le refus de date), manuel : `facturation.tex:1180`, `rapports-comptables.tex:576` et `:597` ; la limite des deux
   transitions retirée du manuel (`:617`) et de `docs/api-external.md` (`:1474`, et la mention de `:1701`). Phrase au manuel : « Vous pouvez accorder un escompte, passer une
   perte ou émettre un avoir sur une facture reprise par une transition, daté au plus tôt du jour de la dernière transition. Kesh corrige la TVA là où elle se trouve : sur la TVA
   due si elle est déjà déclarée, sur la TVA en attente sinon. » Deux limites, au manuel et à l'API : le même code sur deux comptes de TVA (« faites vérifier ce point ») ; un compte
   qui n'a plus le rôle de TVA (`400 VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`, comme aujourd'hui) : lui rendre ce rôle le temps du geste. `.tex` seul. **Capture** : refus de date de
   l'avoir ; avis de 87-7a après un avoir.

## Tests et mutations

Serveur : `vat_mode_transitions_e2e.rs`. Pour chaque test : lignes de l'écriture, formulaire par période, différé de la pièce, concordance.

| Test | Attendu (facture de 1081) | Mutation qui doit le faire rougir |
|---|---|---|
| T-1 (AC-1) E et H, perte de 1081 | D Perte 1000, D TVA 81 / C Déb 1081 ; −81 à la période du geste ; total 0 | M-1 : une seule transition vivante exigée |
| T-2 (AC-2) M1, M2, M3, perte de 1081 | différé 40.50 éteint, −40.50 au formulaire ; total 0 | M-2 : part ordinaire non corrigée (comme aujourd'hui) |
| T-3 (AC-2) M1, 1026.95 encaissés puis escompte de 54.05 | encaissement +38.48 ; D Escompte 50, D Diff 2.02, D TVA 2.03 / C Déb 54.05 ; base ordinaire 25 ; total 38.48 + 40.50 − 2.03 = 76.95 | M-3 : part calculée sur le TTC |
| T-3b (AC-2) M1 et M3, perte datée d'une année en TDFN | `400`, `deferred_document`, rien d'écrit | M-3b : part ordinaire écrite avant le refus |
| T-3c (AC-2) M3 à deux taux et un code sans impôt ; perte sur un compte de charge, puis de produit | charge : avertissement `untaxed_part`, pas de ligne de base ; produit : ligne de base, pas d'avertissement | M-3c : avertissement tu dans le bras mêlé |
| T-3d (AC-1, 2) même code sur deux comptes ordinaires, en différé nul puis en mêlé ; M1 dont le compte de TVA ordinaire est archivé | `409 SALE_VAT_NOT_FOUND` deux fois ; refus du compte archivé ; rien d'écrit | M-3d : premier compte pris ; M-3e : compte ordinaire hors du verrou |
| T-4 (AC-1) E, compte de TVA désigné changé avant T28, perte | la TVA sort du compte de T28 | M-4 : compte de la vente |
| T-5 (AC-1, 2) sans transition, C, D, chacun avec une facture à deux taux et un code sans impôt ; une facture **sans code**, sans transition ; D en année TDFN ; frais bancaires en M1 | écritures et avertissements égaux à ceux d'avant (valeurs figées avant le changement) ; frais : +40.50 | M-5 : D servi par la construction de l'état mêlé ; M-5b : frais traités comme une perte ; M-5c : compte par code exigé d'une ligne sans code |
| T-6 (AC-2) annuler le solde de T-2 | l'inverse exact ; les deux parts reviennent | M-6 : ligne ordinaire sans groupe propre |
| T-7 (AC-3) avoir en C, F, G | 0 au formulaire, `base_deferred` 1000, `tax_deferred` 81 sans base déclarée ; différé nul en impôt **et en base** | M-7 : base déclarée sur `tax_deferred` (base −1000 au différé) |
| T-8 (AC-3) avoir en D, E, H | −81 et −1000 à la période de l'avoir, comptes de la transition | M-8 : rôles différés de la vente recopiés |
| T-9 (AC-3) avoir en M1, M2, M3 | 40.50 / 40.50, 500 / 500 dans le groupe de la vente, `tax` sans base déclarée ; −40.50 et −500 au formulaire ; total 0 | M-9 : une seule part écrite ; M-9b : base déclarée en plus sur la ligne `tax` |
| T-10 (AC-3) avoir en M1, deux produits (333.33 et 666.67), un code sans impôt en plus | débits égaux aux crédits, bases par compte au centime | M-10 : chaque part arrondie seule |
| T-11 (AC-4) avoir en E daté du 20.12.2027, puis du 1.1.2028 ; T28 contre-passée, avoir de mars 2027 ; F, T28 contre-passée, avoir de mars 2027 | `409`, `notBefore` 2028-01-01, rien d'écrit ; `201` ; `201` en C (0 au formulaire) ; `201` en D (−81 en 2027/1) | M-11 : première transition prise pour borne ; M-11b : transition contre-passée encore comptée |
| T-12 (AC-5) transition vivante : avoir daté d'une année en TDFN ; code de vente désactivé, année effective, puis code réactivé | `409`, texte de l'AC-5, rien d'écrit, deux fois ; `201` | M-12 : repli sans code admis |
| T-13 (AC-6) avoir en C, puis contre-passer T27 ; puis transition 2028 | `409 VAT_TRANSITION_ENTRY_SETTLED`, `since` = l'avoir ; la pièce absente de la proposition | M-13 : avoir non compté parmi les gestes |
| T-14 (AC-7) dévalidation, annulation et brouillon d'un achat sous transition | refus inchangés, nouveau texte | M-14 : refus de la dévalidation levé avec celui de l'avoir |
| T-15 (AC-3) avoir et encaissement en même temps | un seul passe | M-15 : reste lu avant le verrou de la facture |
| E-1 (AC-3, 4) Playwright | avoir émis depuis la fiche d'une facture transitionnée ; refus de date lisible | M-16 : ancien texte gardé |
| L-1 (AC-8) gardes des clés et des textes | quatre langues | M-17 : clé retirée d'une langue |

Changent de sens, à nommer au Change Log : `deux_transitions_vivantes_qui_s_annulent` et les tests de refus de l'avoir de
`convenu_vers_recu_gestes_sur_une_piece_transitionnee` et `recu_vers_convenu_gestes_sur_une_piece_transitionnee`.

## Laissé ouvert

- Avoir d'une facture réglée en partie : refusé comme partout dans Kesh (#471).
- Escompte ou avoir d'un achat : Kesh n'en a pas.
- Après plusieurs encaissements partiels d'avant la transition, la perte du reste peut différer d'un centime de la TVA reprise (200 + 200 encaissés sur
  1081 : −51.03 pour +51.02), le solde se calculant au prorata du total (revue P1, L-6) ; antérieur à la story.

## Dépendances et taille

Après **87-7a** (avis), **87-7c** (borne) et **87-7b1** (fonction et table). **Moyenne** : deux fonctions du dépôt, textes ; environ 18
fichiers. Si la validation ne converge pas, l'escompte et la perte (AC-1, 2) se livrent d'abord : ils suppriment une TVA déclarée de trop, là où
l'avoir ne fait que lever un refus. À publier avec 87-7b1, dans la release de l'Epic 87.

## Notes de version

- **Escompte, perte et avoir après un changement de mode de TVA** : Kesh les accepte sur une facture reprise par une ou plusieurs
  transitions et corrige la TVA là où elle se trouve. **API** : `POST /credit-notes` n'est plus refusé sous transition vivante, sauf daté
  avant elle, ou si Kesh devait l'écrire sans code TVA. (#2252)

Avec le code, la limite « L'escompte ou la perte d'une facture que deux transitions portent… est refusé » sort des notes du fichier d'epic.

## Choix

- **C-7b2-1** — L'avoir garde son miroir et le découpe, au lieu d'un second générateur.
- **C-7b2-2** — L'avoir suit la borne unique de 87-7c, sans exception selon le mode de la vente ni la part déjà déclarée.
- **C-7b2-3** — Les refus de dévalidation et d'annulation d'achat restent : ces gestes suppriment une écriture d'une autre période.

## Questions au décideur TVA (confirmées)

- **Q-7b2-1 — Période de l'avoir** : la réduction se déclare à la période de la **date de l'avoir**, non à celle de la vente. L'art. 41 al. 1 LTVA dit
  « au moment de la comptabilisation de la correction ou de l'encaissement effectif de la contre-prestation corrigée » (al. 2 : l'impôt préalable de
  l'acquéreur). *Recommandation* : oui, c'est déjà la règle de Kesh hors transition. En taux de la dette fiscale nette, le changement de mode relève
  de l'art. 107 OTVA : non servi (AC-5). **Confirmée le 2026-12-26.**
- **Q-7b2-2 — Perte ou escompte d'une facture en attente** : rien n'est déclaré, la contre-prestation n'ayant jamais été reçue (C-0-27).
  *Recommandation* : l'appliquer aussi à une facture re-différée ; la TVA d'avant a été retirée à la transition. **Confirmée le 2026-12-26.**

## Dev Agent Record

**Étape 0.** Sites cités et fonction de 87-7b1 relus. Lignes de la table recopiées (différé / ordinaire / mêlé, effet déclaré) :

- Perte de 1081 : 0 / −81 / −40.50.
- Escompte de 54.05 après 1026.95 : +76.95 puis 0 / 0 puis −4.05 / +38.48 puis −2.03.
- Avoir de 1081 : 0 / −81 / −40.50.

**Une prémisse de l'AC-8 est en partie fausse au code** : un compte de TVA ordinaire qui n'a plus son rôle ne donne pas `400` partout. Avoir : `409`, texte de
l'AC-5 (la décision de codage retombe sur « sans code »). Perte en état mêlé : `400 VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT`. Perte à différé nul : écrite sans code, avec
l'avertissement `VAT_DOCUMENT_NOT_CODED` (`code_unusable`), comme avant. Guide de l'API, manuel et notes de l'epic disent ce comportement ; trois tests le tiennent.

**Livré.** Escompte et perte corrigent la TVA là où elle est, à une ou plusieurs transitions, en état mêlé compris ; l'avoir est émis, son miroir découpé
entre part déclarée et part en attente. Restent refusés : l'avoir daté avant la dernière transition vivante, et l'avoir que Kesh devrait écrire sans code.
`tva_de_la_transition_in` disparaît. Aucune migration.

Lot de tests commun aux deux stories (87-7b1 et 87-7b2), au code des deux réunies, le 2026-12-26 ; il couvre aussi 87-7a et 87-7c :

- fmt et clippy du workspace (toutes cibles) : verts.
- nextest `kesh-db`, `kesh-api` et `kesh-i18n` entiers : 8213 exécutés, 8212 passés, 29 ignorés, **1 échec** : la garde des attributs `#[sqlx::test]`
  ne lisait pas celui d'une macro de test, qui n'ouvrait pas sa ligne. Attribut mis sur sa ligne ; la garde et `vat_mode_transitions_e2e` rejouées : 146/146.
  Trois tests renforcés ensuite (mutations survivantes) ; `kesh-core`, la bibliothèque de `kesh-api` et `vat_mode_transitions_e2e` rejoués : 2547/2547.
  **Le lot entier n'a pas été rejoué après ces retouches de tests** ; aucune ligne de production n'a changé depuis.
- Front : `check` sans erreur, `lint-i18n-ownership` vert, Vitest 11637/11637 (premier passage : 6 échecs, deux compteurs et quatre textes attendus).
- E2E partiel : `vat-mode-transition.spec.ts`, 12/12. La suite E2E complète n'a pas tourné.

**Mutations** : 24 jouées, 23 rouges. M-6 survivait : assertion d'un groupe propre à chaque part ajoutée aux trois états mêlés. **M-3e survit** : hors du verrou, le
compte archivé est refusé par la création de l'écriture, avec le même code ; le verrou n'est donc prouvé que par la lecture. M-11b est la même règle que M-12 de
87-7b1, qui rougit les tests de l'avoir. **M-3b n'est pas jouable** : la transaction annule tout.

**Points à relire.** L'écran date toujours un avoir du jour : le refus de date est obtenu, à l'E2E, en réécrivant la date de la requête. Une perte passée sur un
compte de charge laisse la base différée d'un code sans impôt, comme avant la story.

**Captures** (thème clair, hors dépôt, `epic-87/87-7/captures/`) : 87-7b2-01, 87-7b2-02, 87-7b2-03.

## Change Log

- 2026-12-26 — Fiche rédigée, scission de 87-7 (objets 2 et 3), sur le code de `6999b55d8`. Montants calculés à la main ; rien
  n'a été compilé ni exécuté.
- 2026-12-26 — Validation P1 (commune avec 87-7b1, table comprise) : 0 CRITICAL, 1 HIGH, 2 MEDIUM, 7 LOW. Ici : M-2 (chemin existant pour un différé
  nul, construction de la pièce mêlée, année non servie) et L-7 (`notBefore`) corrigés, L-6 à la table ; T-3 chiffré à la main ; AC-6 accordé à la
  règle de 87-7a.
- 2026-12-26 — Validation P1 propre : 0 CRITICAL, 1 HIGH, 2 MEDIUM, 11 LOW (dont trois sur 87-7b1), tous confirmés au code et remédiés : borne de date commune à
  l'avoir et au solde (AC-4, T-4b), exemption lue à la part ordinaire (T-11b), `untaxed_part` en état mêlé (T-3c), L-1 à L-8. Rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P3 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, traités (L-2 sans objet). Accordée à 87-7a et 87-7c : la seconde borne, l'exemption et ses tests disparaissent ; la
  borne de l'escompte et de la perte passe à 87-7c. Rien n'a été compilé ni exécuté.
- 2026-12-26 — Validation P3 ciblée : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW. M-1 (texte neutre à l'AC-5, T-12 complété), L-1 et L-2 corrigés ; L-3 est traité
  dans 87-7a (AC-8). Rien n'a été compilé ni exécuté.
- 2026-12-26 — **validation terminée** : dernière relecture ciblée 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW.
- 2026-12-26 — **Développement** (même branche, un lot de tests avec 87-7b1). Tests et assertions changés de sens :
  - `convenu_vers_recu_gestes_sur_une_piece_transitionnee` : l'avoir sous transition est admis ; formulaires 162 / −162 ; nouveau texte de la dévalidation.
  - `recu_vers_convenu_gestes_sur_une_piece_transitionnee` : l'avoir sous transition est admis.
  - `convenu_vers_recu_avoir_date_de_l_annee_convenue` : refus de date, `notBefore`.
  - `deux_transitions_vivantes_qui_s_annulent` : avoir refusé par sa date (`notBefore` 2028-01-01) ; les deux écritures vivantes se lisent au refus de la dévalidation.
  - `textes_coherents.rs` : comptes des clés de l'avoir (une clé remplacée par deux).
  - `soldes_inchanges_hors_etat_mele` : valeurs relevées sur le code d'avant les deux stories, identiques.
- 2026-12-26 — **Revue de code P1** (87-7b1 et 87-7b2 ensemble) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW.
  - M-1 : une facture au convenu dont toutes les transitions sont contre-passées refusait l'escompte et la perte (`409 SALE_VAT_NOT_FOUND`), déjà avant ces
    stories. Reproduit d'abord par deux tests rouges (une, puis deux transitions contre-passées ; −81, −4.05, puis l'avoir −81). Le refus ne vaut plus que
    pour une vente qui porte une ligne différée. Mutations : la condition retirée rougit les deux tests ; **le refus retiré en entier ne rougit rien** :
    aucun test n'atteint une vente différée soldée, sans transition vivante, encore due. Il est gardé comme refus prudent.
  - L-1 : l'aide de la mention d'un avoir dit la correction de la part déclarée et l'extinction du reste, quatre langues, repli et manuel.
  - L-2 : le refus « avoir sans code » cite le rôle du compte de TVA, quatre langues et manuel. L-3 : chiffre 235 vérifié à une perte et à un avoir mêlés (la part
    d'exportation se corrige au 220). L-4 : base exacte à T-3c. L-6 à « Laissé ouvert ». L-7 : lot rejoué ci-dessous.
  - Captures refaites et relues : 87-7b2-02 et 87-1b-08 (dialogue de l'avoir).
  Lot commun aux quatre stories, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers :
  8603 exécutés, 8601 passés, 30 ignorés, **2 échecs**, deux attentes fausses de tests neufs (l'une à T-2 de 87-7c, l'autre à la revue P1 de 87-7b2), corrigées ; `vat_mode_transitions_e2e` et
  `test_schema_guard` rejouées : 148/148, aucune ligne de production changée depuis le lot. Front : `check` sans erreur, `lint-i18n-ownership` vert,
  Vitest 11635/11635. E2E partiel : `vat-mode-transition.spec.ts` et `vat-received-screens.spec.ts`, 13/13. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
- 2026-12-26 — **Revue de code P3, ciblée** (les trois remédiations de P2) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, corrigés dans la story. L-1 : le refus d'une vente différée soldée, sans transition vivante, encore due **s'atteint**, contrairement à ce que dit l'entrée P1 ci-dessus. Facture de 1081 en reçu : 1080.87, 0.10 et 0.03 payés, puis le règlement de 0.10 annulé. Test `vente_differee_soldee_sans_transition` : perte et escompte rendent `409 SALE_VAT_NOT_FOUND`, les frais bancaires passent ; la mutation « refus retiré » le rougit. Aucune ligne de production changée.
  Boucle terminée, `done`. Lot commun avec 87-7, 87-8 et 87-9, le 2026-12-26 : fmt et clippy du workspace verts ; nextest `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` et `kesh-report` entiers : 9930 exécutés, 9929 passés, 30 ignorés, **1 échec** (`arrondi_centime_garde` : un `{:.2}` de 87-8, remplacé par `format_two_decimals`) ; après cette correction, clippy et 2642 tests rejoués, tous verts (gardes, factures, ventes, avoirs, TVA, unités de `kesh-db`), non le lot entier. Front : `check`, `lint-i18n-ownership`, Vitest 11640/11640. E2E partiel 22/22, et 2/2 en allemand ; après lui, le front n'a changé que par des gardes et le renommage d'une variable. Ni `gate-ci` ni la suite E2E complète n'ont tourné.
