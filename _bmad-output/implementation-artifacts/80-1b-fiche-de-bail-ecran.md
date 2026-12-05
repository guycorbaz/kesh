# Story 80-1b : la fiche de bail (écran et chapitre)

Status: backlog

*Passe à `ready-for-dev` seulement après sa validation (Review Iteration Rule).*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste
ouverte après l'epic). Commits : `refs #223`. Née le 2026-12-05 de la **coupe de la 80-1a**, accordée par Guy après
le second recyclage de sa validation (P3, P4). Elle reprend l'écran (ancienne T6), le chapitre « Baux et loyers »
(ancienne T7), la mutation M15 et la recette visuelle (ancienne T8) de la fiche 80-1a.

## Dépend de

- **80-1a** (`80-1a-fiche-de-bail.md`, la fiche de bail, serveur) : routes `/api/v1/leases`, codes `LEASE_*` et
  leurs `details`, clés d'erreur (23 clés `LEASE_*` par locale (AC-9), plus les deux clés de F18 et les énumérations de `error-account-currency-in-use` et `error-fx-account-revenue-account`) et d'audit des quatre catalogues, protection du compte du loyer (F18). **Les
  décisions F1 à F18 de la 80-1a font foi ici** ; cette fiche ne les répète pas, elle les cite. La 80-1b part de la
  tête de la 80-1a (T5 : gate complet vert, poussée).
- Pour l'instant, la fiche vit dans le même worktree et sur la même branche que la 80-1a
  (`story/80-1a-fiche-de-bail`) ; sa branche propre se crée au moment de son développement.

## Story

En tant que bailleur qui tient ses livres dans Kesh,
je veux voir, créer, modifier, archiver et réactiver mes fiches de bail depuis un écran, et trouver leurs règles au
manuel,
afin de saisir mes baux une fois, puis de laisser le lot du mois (80-2a) préparer les factures de loyer.

## Modules touchés (règle de splitting préventif)

**Deux** : `frontend/…/leases` (domaine neuf : liste, fiche, menu) et `kesh-i18n` (clés `leases-…` de l'écran, quatre
locales). Le manuel n'est pas un module.

## Critères d'acceptation

### Écran

1. *(Ancienne AC-12 de la 80-1a.)* Domaine `frontend/src/lib/features/leases/` (`leases.api.ts`, `leases.types.ts`,
   `lease-helpers.ts` et ses tests) ; pages `frontend/src/routes/(app)/leases/+page.svelte` (liste),
   `leases/new/+page.svelte` et `leases/[id]/+page.svelte` (fiche) ; entrée **« Baux »** au menu, à côté du catalogue
   (`routes/(app)/+layout.svelte`, l. 107 à `3c4742202`, à relever), titre d'onglet (`titres-d-onglet.test.ts`).
   - **Liste** : locataire, objet, entrée, fin, état (F12), loyer en vigueur ; case « Afficher les baux archivés » ;
     bouton « Nouveau bail » (masqué pour Consultation) ; état vide qui explique ce qu'est une fiche de bail.
   - **Fiche**, en sections : *Locataire et objet* (sélecteur de contact actif, qui propose d'abord les clients,
     F1 ; libellé, adresse) ; *Durée* (entrée, durée indéterminée ou fixe, fin) ; *Loyer* (tableau daté : ajouter,
     retirer une ligne ; la première ligne prend la date d'entrée et la suit tant qu'elle n'est pas modifiée) ;
     *Échéance* (champ texte facultatif, « information seulement », exemple en filigrane « payable d'avance le 1er du
     mois » ; aide : « Kesh date les factures du lot du 1er du mois, quoi que dise ce champ », F10) ;
     *Comptabilisation* (compte du loyer et TVA — propositions de F6 et F7 à la création seulement, F7 par la liste,
     archivées comprises) ; *Résiliation et adaptation* (préavis, termes, taux de référence, IPC, dernière
     adaptation, avec la mention « information seulement : Kesh ne calcule pas l'adaptation ») ; *Garantie* (case ;
     les trois champs n'apparaissent que cochée ; mention « aucune écriture ») ; *Remarque*. Aide du premier
     historique : pour un bail ancien, la date d'entrée réelle avec le loyer actuel (F3). Aucun champ d'acompte de
     charges : une aide courte dit que les acomptes de charges se facturent à part, par des factures séparées (F3).
   - **TVA** : le sélecteur affiche les libellés existants des taux (« 0,00 % — Exonéré », clé `product-vat-exempt`) ;
     l'aide « exclue, art. 21 LTVA » est **à côté du sélecteur**, sans renommer le taux (Q-E4, confirmée par Guy le
     2026-12-05).
   - Boutons « Archiver » (avec confirmation : « Le lot du mois ignorera ce bail. ») et « Réactiver ».
   - Bouton d'enregistrement **verrouillé pendant l'envoi** ; **avertissement non bloquant** de doublon (F16).
   - Chaque refus du serveur s'affiche **près de son champ** (code et `details` → champ ou ligne, AC-9 de la 80-1a,
     dont les six raisons de `LEASE_ACCOUNT_INVALID`, portées par sept clés de message) ; le refus d'une date de fin
     (`LEASE_END_BEFORE_START`, `LEASE_FIXED_TERM_WITHOUT_END`) se place près de « Fin », celui de la garantie
     incohérente (`LEASE_DEPOSIT_INCONSISTENT`) près de la case de garantie (`details.field`, 80-1a AC-9) ; le 409 du verrou propose de recharger.
   - Consultation : fiche en lecture seule, sans boutons d'écriture.
   - Composants existants réutilisés (sélecteur de contact, sélecteur de compte avec sa bulle d'information, champs
     de montant et de date au format suisse) ; aucun composant dupliqué.
2. *(Ancienne AC-13, part de l'écran.)* **i18n** : toutes les chaînes de l'écran dans les quatre catalogues
   (`kesh-i18n/locales/*/messages.ftl`), un repli par clé ; les clés utilisées sous `features/leases/` portent le
   préfixe **`leases-`** (`lint-i18n-ownership.js`) ; les codes d'erreur (23 clés `LEASE_*` par locale (AC-9), dont sept pour les raisons de `LEASE_ACCOUNT_INVALID`, plus les deux clés de F18 et les énumérations de `error-account-currency-in-use` et `error-fx-account-revenue-account`) et l'audit ont déjà
   leurs clés (80-1a, AC-9 et AC-13) ;
   `sitesTotal` de `i18n-keys.test.ts` recompté ; `npm run lint-i18n-ownership` vert.

### Manuel

3. *(Ancienne AC-14 de la 80-1a, part du chapitre neuf ; F18 aux chapitres existants est restée à la 80-1a, AC-15.)*
   **Chapitre neuf** `docs/manual/fr/chapitres/utilisateur/baux-et-loyers.tex`, inclus par `user-manual.tex` après la
   facturation, rédigé selon le guide de l'Epic 77 (langage clair, termes du glossaire). **Sa ligne s'ajoute à
   `docs/manual/chapitres.txt`, et il ne porte qu'un seul `\section`** (garde G29 de
   `crates/kesh-api/tests/textes_coherents.rs`). Renvoi de `facturation.tex` (l. 895, phrase déjà corrigée par la
   80-1a) vers ce chapitre pour un loyer. Il dit **chaque règle visible** de la fiche :
   - ce qu'est une fiche de bail, et qu'un nouveau locataire demande une nouvelle fiche (F1) ; que le locataire n'a
     pas à être marqué client et que la liste de choix propose d'abord les clients (F1) ;
   - en une phrase, avec renvoi au plan comptable : qu'un compte désigné par un bail ne devient ni compte de
     regroupement, ni compte en devise étrangère, ni compte de gains ou de pertes de change ; qu'un compte de gains ou
     de pertes de change ne devient pas compte du loyer ; et, pour libérer le compte d'un bail archivé, la marche :
     réactiver la fiche, changer son compte, l'archiver de nouveau (F18) ;
   - les dates et leurs refus (F2) ; l'historique daté du loyer, la règle du montant en vigueur, la première ligne à
     la date d'entrée, une date par ligne, aucune ligne après la fin (F3) ; qu'une facture émise ne change pas quand on
     modifie l'historique (F4) ;
   - **les acomptes de charges ne figurent pas sur la fiche** : ils se facturent à part, par des factures séparées
     (F3 ; décision de Guy du 2026-12-05) ;
   - le compte du loyer : ses six refus (introuvable, archivé, pas un compte de produit, non imputable, en devise
     étrangère, compte de gains ou de pertes de change) (F5) ; la TVA à 0 % proposée, son libellé « Exonéré » et
     l'aide « exclue » (F6) ; la proposition du compte de la fiche la plus récente, et qu'aucun compte n'est créé :
     créer soi-même un compte « Produits des loyers » (F7) ;
   - l'échéance : notée pour information, elle ne change pas la date ni l'échéance des factures du lot, datées du 1er
     du mois (F10, B4) ;
   - archiver, réactiver, pourquoi on ne recrée pas une fiche archivée (F11) ; les états et le loyer affiché d'un
     bail terminé (F12) ; qui peut faire quoi, clé d'API en lecture seule comprise (F13) ; ce qui se contrôle à la
     création et à la modification, et le contact archivé (F14) ; l'avertissement de doublon (F16) ; l'adresse
     complète du locataire qu'exige le PDF de la facture (F17) ;
   - **les informations de F8 et F9** et leurs bornes : préavis de 0 à 24 mois, taux de référence de 0 à 20 % à deux
     décimales au plus, garantie décochée avec un montant, une banque ou une date refusée, montant de la garantie de 0
     à 1 000 000 000 ;
   - **les bornes** : loyer > 0, d'au plus 1 000 000 000 à deux décimales, 120 lignes d'historique au plus,
     longueurs (objet 255, adresse 500, échéance 255, termes 255, IPC 64, banque 255, remarque 2000) ; une fiche d'une
     autre société est introuvable ;
   - **cas d'usage** : un **bail ancien** se saisit avec sa date d'entrée réelle et le loyer actuel (F3) ; une ligne
     datée **un 15** ne s'applique qu'au mois suivant, le lot prenant la valeur au 1er du mois ; un **loyer nul** est
     refusé : pour un mois offert, on corrige le brouillon ;
   - **les phrases « hors sujet » de l'analyse des loyers** :
     - *garantie* : pour un logement, elle est déposée sur un compte au nom du locataire (art. 257e CO) et n'entre
       pas dans les livres du bailleur ; Kesh la note sans écriture ; versée au bailleur (bail commercial), elle va
       sur un compte de passif, jamais en produit ;
     - *adaptation du loyer* (IPC, art. 269b CO ; taux de référence) : Kesh ne la calcule pas et ne produit pas la
       formule officielle (art. 269d CO) ; on ajoute à l'historique une ligne datée du jour d'effet ;
     - *rappels* : le rappel de niveau 3 de Kesh **n'est pas** la mise en demeure de l'art. 257d CO (délai de
       30 jours au moins, menace de résiliation, envoi séparé à chacun des époux, art. 266n CO) ; **le modèle
       d'e-mail par défaut du niveau 3 emploie le mot « mise en demeure », mais n'a pas l'effet de l'avis de
       l'art. 257d CO** ; des frais de rappel ne se réclament au locataire que si le bail les prévoit, et Kesh en
       pose par défaut aux niveaux 2 et 3 (20 et 40 CHF), à ajuster dans les réglages des rappels si le bail ne les
       prévoit pas ;
     - *résiliation* : poser une date de fin dans Kesh ne résilie pas le bail (formule officielle, art. 266l CO) ;
     - *colocation* : une fiche a un seul locataire, celui de la QR-facture ; pour des colocataires solidaires, un
       contact « A et B » ; Kesh ne répartit pas le loyer ;
     - *TVA* : un loyer de logement est exclu (art. 21 al. 2 ch. 21 LTVA) ; une place de parc louée seule peut être
       imposable pour un bailleur assujetti ;
     - *prorata* (Q-E2, tranchée par Guy le 2026-12-05) : pas de calcul d'un mois partiel dans cette version ; le
       brouillon du premier ou du dernier mois se corrige avant validation. La phrase se retire avec la 80-2c.
   - **Gardes du texte** : G18 ; G25 (jamais le mot « projet » : « compte analytique ») ; G26 (aucun nom
     d'entreprise ni de logiciel tiers) ; la garde « NNNN Nom » (aucun numéro de compte absent des plans livrés,
     par exemple 3400 ou 2030 : « Produits des loyers » s'écrit sans numéro). La **note en tête du manuel** qui liste
     les chapitres réécrits (Epic 77) se met à jour si elle existe.
   - **Contrôle** : chaque règle de F1 à F18 et des AC-7 et AC-9 de la 80-1a se retrouve au chapitre (liste de
     contrôle au Change Log, règle → phrase) ; grep des sites sur le `.tex` et sur le PDF aplati
     (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`).

### Tests rouges d'abord, et mutation

4. **Tests rouges** écrits et commités avant le code (un commit « test rouge ») : les tests de `lease-helpers.ts`, et
   l'E2E Playwright `frontend/tests/e2e/leases.spec.ts` : créer une fiche avec deux lignes d'historique, une échéance
   et une garantie, la relire, modifier le loyer par une ligne neuve, archiver, afficher les archivés, réactiver ; un
   refus « fin avant l'entrée » affiché près du champ ; le bouton d'enregistrement verrouillé pendant l'envoi ;
   Consultation en lecture seule.
5. **Mutation M15** (numéro de la 80-1a, gardé) : l'écran n'envoie plus la date d'entrée comme date de la première
   ligne après un changement d'entrée ; un test nommé au Change Log doit rougir (copie, mutation, `touch`, test,
   restauration, `touch`).

### Recette visuelle

6. *(Ancienne AC-18 de la 80-1a.)* Captures sur une base de démonstration (thème clair), jointes au Dev Agent Record
   et au prompt de la revue de code, rangées dans `kesh-gate-logs/80-1b/` : liste vide ; liste avec un bail en cours,
   un à venir, un terminé ; liste avec les archivés ; fiche neuve avec les propositions (TVA 0 % et son aide, compte
   vide et aide ; puis compte repris d'une fiche existante) ; échéance notée ; garantie décochée puis cochée ;
   historique à deux lignes ; refus « fin avant l'entrée », « contact archivé », « compte non imputable », « compte de
   gains de change », « taux de TVA refusé » ; le 409 du verrou avec son invite à recharger ; l'avertissement de
   doublon (F16) ; confirmation d'archivage ; fiche archivée avec « Réactiver » ; fiche vue par Consultation ; liste
   vue par Consultation. Rien sur la base du NAS.

## Tâches

- [ ] **T0** — reprise : tête de la 80-1a (T5 vert, poussée) ; branche propre de la story ; numéros de ligne
  relevés (`+layout.svelte`, `facturation.tex`) ; l'écran se branche sur les codes et `details` réellement livrés par
  la 80-1a (`docs/api-external.md`).
- [ ] **T1** — tests rouges de l'écran (AC-4), commit.
- [ ] **T2** — écran, menu, i18n de l'écran (AC-1, AC-2), commit.
- [ ] **T3** — chapitre « Baux et loyers » et renvoi de `facturation.tex` (AC-3), liste de contrôle au Change Log ;
  `make fr` dans `docs/manual/` pour vérifier la compilation, PDF non commités ; commit.
- [ ] **T4** — mutation M15 (AC-5), recette visuelle (AC-6).
- [ ] **T5** — gates complets (CLAUDE.md § Test Locally First : Rust, frontend, E2E complet sous
  `LANG=fr_CH.UTF-8`), base remise à zéro avant ; Dev Agent Record ; push.

## Dev Notes

- **Aucun code serveur** : un manque de l'API découvert ici se traite dans la 80-1a si elle n'est pas close, sinon par
  une issue, jamais en passant.
- **Rien sur la base du NAS ; `~/kesh/` en lecture seule.** Bases de test : `kesh_<clé>` (docs/testing.md).

## Notes de version

- **Nouveau : la fiche de bail à l'écran.** Le menu « Baux » tient, pour chaque locataire et chaque objet loué, le
  loyer avec son historique daté, le compte, la TVA, la durée, l'échéance, le préavis, la garantie (pour information)
  et une remarque. Les acomptes de charges se facturent à part.

## Change Log

- 2026-12-05 — fiche créée (Opus 5.5) à la coupe de la 80-1a accordée par Guy, avec les décisions de Guy du même
  jour (acomptes de charges hors de la fiche, échéance notée, prorata en 80-2c, Q-E3 et Q-E4 confirmées) ; statut
  `backlog` ; validation à lancer (première passe complète, jamais ciblée).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
