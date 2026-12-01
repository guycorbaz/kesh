# Epic 56 — Liens de compte dans toute l'application

**Kickoff : 2026-11-26.** Numéro **56** attribué par le mainteneur le 2026-11-26. Responsable de l'epic : contributeur.
Branche `epic/56-liens-de-compte`, partie de **`epic/55-navigation`** à `22cf838f0`, sa dépendance. Elle porte au kickoff
le fichier d'epic et les fiches, et aucun code. ⚠️ Le `CLAUDE.md` de la branche `origin/epic/53-ecritures-justes`
(`1852c029a`, 2026-11-25) dit « le prochain epic interne neuf est le 56 ». C'était juste avant que le numéro soit attribué
à cet epic, et la phrase est à mettre à jour (question Q8).

**Release** : **à fixer par le mainteneur.** Un numéro de release n'est acquis qu'au tag (`CLAUDE.md` § *Numérotation des
versions*). Contrainte d'ordre : l'Epic 56 part de l'Epic 55, qui part lui-même de l'Epic 46. Il ne peut pas sortir avant
eux : au plus tôt avec l'Epic 55, ou dans la release suivante. Un epic = une release.

**Migration** : aucune. **Backend** : **oui, sans migration**, depuis la décision de l'utilisateur et l'avis UX du
2026-11-26 au soir (voie c.2, D11) : le grand livre gagne un paramètre additif, `focusEntryId`, et chaque section le
décalage appliqué (`offset`) ; `offset` et `limit` existent déjà (`routes/reports.rs:95`), `MAX_LEDGER_LIMIT = 500`
reste la taille d'une page, l'export ne change pas. Porté par la 56-1 (§ *Taille*). *Avant* : « aucun backend », la
limite des 500 lignes posée en Q2.

**Taille** : **six stories**, solde compris, c'est-à-dire **à la borne** de six d'un epic d'amélioration. Aucune story ne
peut s'ajouter sans qu'une autre en sorte. La 56-5 (liens vers l'écriture) **entre dans l'epic** (décision de
l'utilisateur du 2026-11-26 au soir, Q1 tranchée). **Le serveur de la voie c.2 va dans la 56-1**, seule place qui tienne
la limite de six stories ; la 56-1 passe ainsi de cinq à **sept modules** (`kesh-report`, `kesh-api` en plus), au-delà du
seuil de la règle de splitting préventif. ⚠️ **Signal déclaré au mainteneur, découpage proposé sans être fait**
(Q13) : la fiche 56-1 porte la partie serveur dans une section à part (*Partie serveur*, AC-S1 à AC-S5), pour que le
découpage, s'il est retenu, soit mécanique. La 56-3 passe à six modules par la garde des modifications non enregistrées
(D12 : des textes neufs, donc `kesh-i18n`), également déclaré (Q14, retirée le 2026-11-28 : la garde approuvée avec
sa portée). La 56-4 passe à six modules le 2026-11-28 (icône et garde des réglages, Q16).

**Issues** : à ouvrir par l'agent du mainteneur ; les numéros sont à reporter. Les textes sont prêts :
`kesh-gate-logs/s56-kickoff/issues-a-envoyer.md` (a à g) et `kesh-gate-logs/s55-56-decisions/issues-a-envoyer.md` (h à l).

| Point | Type | Priorité | Issue |
|---|---|---|---|
| a) Liens de compte hors des Rapports, avec saut vers le grand livre et ligne surlignée | `enhancement` | P4 | #À-VENIR |
| b) Le numéro d'écriture et la référence d'écriture, liens vers l'écriture (56-5, Q1 acceptée le 2026-11-26) | `enhancement` | P4 | #À-VENIR |
| c) « Contre-passe l'écriture n° » et les réévaluations passées montrent l'identifiant, non le numéro | `bug` | P4 | #À-VENIR (hors epic) |
| d) *Payer* une facture fournisseur et *Régler* depuis l'échéancier : aucune garde de rôle à l'écran | `bug` | P3 (à confirmer au serveur) | #À-VENIR (hors epic) |
| e) Les autres liens possibles (inventaire, section B) : à trier | `enhancement` | — | #À-VENIR (hors epic) |
| f) Postes ouverts : page de la liste et sélection perdues au *Retour* (relevé à la validation de la 56-5) | `enhancement` | P4 | #À-VENIR (hors epic) |
| g) Vue d'une écriture : `loadEntry` sans garde d'ordre des réponses (relevé à la validation de la 56-5) | `bug` | P3 | #À-VENIR (hors epic) |
| h) Garde « modifications non enregistrées » dans toute l'application (D12 : l'epic ne la pose que sur les pages qu'il fait quitter) ; elle reprend les règles de D12 | `enhancement` | P3 | #À-VENIR (hors epic) |
| m) Un refus qui nomme un compte archivé (F3, F4, F5) mène au compte dans le plan comptable, pour le réactiver | `enhancement` | — | **#1774**, hors epic, milestone « Plus tard » (décision du mainteneur du 2026-11-28) |
| i) Recherche dans le Grand livre (champ, Entrée et Maj+Entrée, « 3 sur 17 », `/`, recherche en base) | `enhancement` | P4 | **#1647**, hors epic, milestone « Plus tard » (décision du mainteneur du 2026-11-28) |
| j) La liste des écritures n'affiche aucun compte | `enhancement` | P4 | #À-VENIR (hors epic) |
| k) La vue d'une facture fournisseur n'affiche pas son compte de charge | `bug` | P3 | #À-VENIR (hors epic) |
| l) L'import bancaire n'affiche aucun compte du plan | `enhancement` | P4 | #À-VENIR (hors epic) |

**Décompte au tag précédent** (`CLAUDE.md` § *Priorités des défauts*) : issues ouvertes au tag précédent **À-MESURER** ;
dont bugs **À-MESURER**. C'est au mainteneur de mesurer : l'agent de l'epic n'a pas `gh`. L'objectif à terme est d'avoir
moins d'issues ouvertes au tag qu'au tag précédent ; c'est un objectif, non une barrière.

**Plafond de la story de solde (56-6)** : **2 issues** de dette des stories 56-1 à 56-5.

**Issues anciennes peu coûteuses** (règle du mainteneur du 2026-11-26 : quelques P3 ou P4 des modules touchés, déclarées au
kickoff) : **aucune retenue** (2026-11-28). Le fichier d'epic n'en nommait aucune, et l'agent de l'epic n'a pas `gh`
pour les relever : c'est un **écart à la règle**, non un choix ; le mainteneur ou son agent peut en proposer, dans la limite
des six stories (Q19).

**Règles des fichiers communs** (`CLAUDE.md` § *Travailler à plusieurs développeurs*) :
- aucune ligne au `CHANGELOG.md` en cours d'epic ; chaque fiche a sa *Note de version* ;
- aucun PDF de manuel commité, seulement le `.tex` ;
- catalogues i18n et `sprint-status.yaml` : chacun dans un bloc propre ;
- `sitesTotal` de `i18n-keys.test.ts` : recompté par la garde après chaque reprise.

## Décisions du mainteneur du 2026-11-28 — les trois points ouverts

Source : courriel de l'agent du mainteneur du 2026-11-28 (`kesh-gate-logs/s56-kickoff/decisions-guy-2026-11-28.md`).
Elles **tranchent** Q3, **récrivent** D12 et **sortent** la recherche du Grand livre de l'epic ; elles sont versées aux
décisions (D12 récrite, D14 neuve), aux tableaux et aux fiches 56-2 à 56-5 le même jour.

1. **Les vingt « à discuter »**, tranchés par groupes : **huit liens, douze textes**.

   | Groupe | Endroits | Décision | Story |
   |---|---|---|---|
   | A — un compte affiché dans un filtre ou un champ de réglage | E1, L1, Q1, S1, S5, S6, S7 | une **icône « Grand livre » à côté du champ**, sur le **même motif aux sept endroits** (D14) ; dans une page d'édition, le départ est protégé par la garde (D12) | E1, L1, Q1 : 56-5 ; S1, S5, S6, S7 : 56-4 |
   | B — un compte écrit dans une phrase traduite | O1, O4, X4, V2, V3, V4 | **pas de lien**, et **aucune phrase n'est découpée** | — |
   | C — un lien qui ferait perdre une saisie ou fermerait un dialogue | E11, P5, P8 | **pas de lien**, et **pas de nouvel onglet** | — |
   | D — un refus qui nomme un compte archivé | F3, F4, F5 | **pas de lien vers le Grand livre** ; le bon geste mènerait au compte dans le plan comptable, pour le réactiver : **issue #1774**, milestone « Plus tard », hors de l'epic | — |
   | E — le compte de contrepartie d'une proposition de rapprochement | R1 | **un lien**, sur l'**exercice de la transaction** (sa date de valeur, sinon sa date de comptabilisation : la date que prendra l'écriture, D3) | 56-3 |

   - **X3** (la réévaluation, déjà liée) passe à `AccountLink`, comme recommandé (56-4, AC-4, inchangé).
   - **Q4** (surligner les réévaluations passées) **n'a pas été soumis** : il reste **hors du périmètre**, marqué « non
     soumis ». La fiche 56-4 n'en a pas besoin (son lien reste sans surlignage).
   - La coupe sur un marqueur (D7) reste celle des sites déjà retenus, R7 et X1 ; aucun site du groupe B ne la reprend.
2. **La garde « modifications non enregistrées »** : approuvée, avec un **dialogue de confirmation** plutôt qu'un refus
   strict (D12 récrite) : « Vous avez des modifications non enregistrées », *Rester sur la page* (par défaut) et *Quitter
   sans enregistrer* ; « modifié » veut dire différent de ce qui a été chargé ; `beforeunload` à la fermeture et au
   rechargement ; jamais de blocage d'une déconnexion forcée ; portée : les pages que l'Epic 56 fait quitter. L'issue h)
   reprendra ces règles pour toute l'application.
3. **La recherche dans le Grand livre** reste **hors de l'epic** : issue **#1647** (P4), milestone « Plus tard ». Le
   Journal permet déjà de retrouver une écriture (libellé, compte, montant, dates). Elle se reprendra quand l'usage réel
   la demandera, sur la base du fenêtrage `focusEntryId` de la 56-1.

**Ordre des stories** (conséquence, 2026-11-28) : la **56-5 passe avant la 56-4**. L'icône (D14) vit à côté
d'`AccountLink`, dans `lib/features/reports`, module que la 56-5 touche déjà et que la 56-4 ne touche pas ; E1 et L1
siègent dans des modules que la 56-5 touche déjà (liste des écritures, postes ouverts). **Q1 demande la période du rapport,
que seule la page des Rapports connaît** (`ProjectExpensesView` ne reçoit que `{ report }`) : la 56-5 touche donc
`routes/(app)/reports` et passe à **six modules** (Q17, signal déclaré). La 56-4 reprend l'icône par import pour S1, S5,
S6 et S7.

**Taille** (conséquence, 2026-11-28) : la **56-4 passe à six modules** (`lib/features/settings` pour S1 et la
garde de la durée de session, `routes/(app)/settings` pour S5 à S7 et les gardes de la société et du verrou, en plus des
quatre). ⚠️ **Signal de splitting déclaré au mainteneur** (Q16), comme
la 56-3 (Q14) : les deux modules neufs sont ceux des *Réglages*, et la story n'y fait que poser l'icône et la garde.
*Repli*, si le mainteneur le refuse : S1 et S5 à S7 sortent de l'epic vers une issue, la 56-4 revient à quatre modules.

## Objectif

L'utilisateur, en tenant ses livres, passe de **tout compte qu'une page lui montre** au grand livre de ce compte, **et en
revient** :

1. **Le saut avec surlignage**, depuis une écriture, une facture ou une transaction. Le lien ouvre le Grand livre du
   compte sur l'**exercice de l'écriture**. La ligne (ou les lignes) de l'écriture y est **surlignée et amenée à l'écran**
   (56-1 pour la destination, 56-2 et 56-3 pour les pages d'origine).
2. **Le saut sans surlignage**, depuis un compte qui n'a pas d'écriture précise : plan comptable, comptes bancaires,
   règles d'affectation, contrôles de clôture, accueil. Le lien ouvre le grand livre du compte sur la **période naturelle
   de la page** (56-3, 56-4).
3. ***Retour* ramène à la page qui a fait le lien, dans son état** : ses filtres, et sa position de défilement quand c'est
   faisable proprement (D5). C'est l'**exigence impérative** de l'utilisateur. Le lien est une vraie navigation, qui empile
   l'historique, et non un état reconstruit dans le composant.
4. Le numéro d'une écriture dans les Rapports et dans la liste des écritures, et la référence d'écriture
   des postes ouverts, ouvrent l'écriture, avec sa ligne surlignée quand elle est connue (56-5).

## Inventaire

**L'inventaire complet**, avec chemin, ligne, ce qui est affiché, vue ou édition, écriture à surligner, rôle,
recommandation et raison pour chacun des **77 endroits**, puis la section *Autres liens possibles*, est dans
`kesh-gate-logs/s56-kickoff/inventaire-comptes.md`. Le relevé a été fait le 2026-11-26 sur `origin/main` à `fbfa64a27`,
plus Wise sur `pr/39-wise-v2` à `0f02999bf`. Les tableaux ci-dessous en sont la **synthèse**. Les identifiants (E3, F1…)
sont ceux de l'inventaire, et les fiches les citent.

### Décompte

| Domaine | Endroits | Lien | Pas de lien | À discuter |
|---|---|---|---|---|
| Écritures (liste, vue, saisie, conversion) | 13 | 1 | 10 | 2 |
| Soldes d'ouverture, assistant de démarrage | 7 | 0 | 5 | 2 |
| Accueil | 2 | 1 | 1 | 0 |
| Exercices (contrôles de clôture, réévaluation) | 4 | 2 | 1 | 1 |
| Réglages (devises ; facturation, dont les comptes de TVA désignés) | 9 | 0 | 5 | 4 |
| Factures client, avoirs, factures fournisseur, catalogue | 11 | 2 | 6 | 3 |
| Plan comptable | 9 | 1 | 6 | 2 |
| Comptes bancaires et de prestataires | 4 | 1 | 3 | 0 |
| Réconciliation, règles, dialogue d'annulation | 10 | 2 | 7 | 1 |
| Postes ouverts et lettrage | 2 | 1 | 0 | 1 |
| Revues PayPal, Stripe, Wise | 4 | 0 | 1 | 3 |
| Rapports hors de l'Epic 55 (dépenses par compte analytique) | 1 | 0 | 0 | 1 |
| Démonstration du système de design | 1 | 0 | 1 | 0 |
| **Total** | **77** | **11** | **46** | **20** |

Ce décompte **ne compte pas** les sites des Rapports, que l'Epic 55 couvre (55-2) : Bilan, Balance, Compte de résultat
(à plat et groupé), Journaux, Grand livre (titre et contreparties) et TVA.

### Les onze liens recommandés, et leur story *(dix-neuf depuis le 2026-11-28 : les huit retenus du groupe A et du groupe E s'ajoutent en fin)*

| # | Endroit | Écriture à surligner | Période du lien | Story |
|---|---|---|---|---|
| E3 | vue d'une écriture, `routes/(app)/journal-entries/[id]/+page.svelte:661` | **oui**, l'écriture affichée (`entry.id`) | exercice de l'écriture (`entry.fiscalYearId`) | 56-2 |
| F1 | facture client, compte de produit d'une ligne, `routes/(app)/invoices/[id]/+page.svelte:1407-1409` | **oui, hors brouillon** (`invoice.journalEntryId`) | exercice de `invoice.date` | 56-2 |
| F2 | avoir, compte de produit, `routes/(app)/credit-notes/[id]/+page.svelte:198-200` | **oui** (`creditNote.journalEntryId`) | exercice de `creditNote.date` | 56-2 |
| R7 | dialogue *Annuler le rapprochement*, compte de l'écart, `lib/features/reconciliation/CancelReconciliationDialog.svelte:234-235` (monté sur `/bank-import/[id]` et `/invoices/[id]`) | **oui**, l'écriture du règlement (`view.matchedEntryId`) | exercice de l'écriture, datée de la date de valeur (D3) | 56-3 |
| L2 | postes ouverts, groupe de lettrage, `lib/features/open-items/LetteringGroupPanel.svelte:69-72` | **oui** : la plus récente du groupe, ou toutes (Q10) | exercice de l'écriture surlignée | 56-3 |
| B1 | comptes bancaires, « Compte comptable lié », `routes/(app)/bank-accounts/+page.svelte:1434-1436` | non | exercice courant | 56-3 |
| R9 | règles d'affectation, contrepartie, `lib/features/reconciliation/rules/RulesList.svelte:181` | non | exercice courant | 56-3 |
| P1 | plan comptable, chaque ligne, `routes/(app)/accounts/+page.svelte:589-590` | non | exercice courant | 56-4 |
| X1 | *Préparer la clôture*, contrôle K9, `lib/features/fiscal-years/FiscalYearChecks.svelte:360-364` | non | exercice contrôlé | 56-4 |
| X3 | réévaluation, `lib/features/fiscal-years/RevaluationPanel.svelte:355-361` (**déjà un lien**) | à discuter (Q4) | exercice réévalué | 56-4 |
| H1 | accueil, poste de charge, `lib/features/homepage/ExpensePieCard.svelte:202` (**déjà un lien**) | non | exercice du résumé | 56-4 |
| R1 | *(2026-11-28, groupe E)* proposition par règle, contrepartie, `lib/features/reconciliation/ReconciliationProposals.svelte:797-800` | non (la proposition n'est pas comptabilisée) | exercice de la transaction (`valueDate ?? bookingDate`, la date de l'écriture à venir, `accept_one_rule`) | 56-3 |
| E1 | *(2026-11-28, groupe A, icône D14)* filtre « Compte » de la liste des écritures, `routes/(app)/journal-entries/+page.svelte:561-564` | non | `dateFrom`–`dateTo` si les deux sont posées, sinon l'exercice courant | 56-5 |
| L1 | *(idem)* compte des postes ouverts, `lib/features/open-items/OpenItemsScreen.svelte:401-406` | non | exercice qui contient `asOf`, sinon l'exercice courant | 56-5 |
| Q1 | *(idem)* dépenses par compte analytique, à côté du bouton de la ligne, `lib/features/reports/ProjectExpensesView.svelte:70` | non | période demandée par la page (`periodStart`–`periodEnd`) ; en mode cumulé, sans borne, l'exercice courant | 56-5 |
| S1 | *(idem)* comptes de change des réglages, `lib/features/settings/CurrencySettingsSection.svelte:237-293` (trois sélecteurs) | non | exercice courant | 56-4 |
| S5, S6, S7 | *(idem)* comptes de TVA désignés, `routes/(app)/settings/invoicing/+page.svelte:624`, `:639`, `:654` (sélecteurs, à `ec93c63a2`) | non | exercice courant | 56-4 |

### Les vingt « à discuter »

**Tranchés le 2026-11-28** (§ *Décisions du mainteneur du 2026-11-28*) : huit liens (groupes A et E : E1, L1, Q1, S1, S5,
S6, S7 par l'icône de D14 ; R1 par un `AccountLink`), douze textes (groupes B, C et D ; D renvoyé à #1774). Le tableau
ci-dessous est celui du kickoff, gardé pour mémoire.

| Forme | Endroits | Ce que demanderait un lien |
|---|---|---|
| Icône à côté d'un champ (filtre ou réglage) | E1 (filtre « Compte » des écritures), L1 (compte des postes ouverts), S1 (comptes de change, lus par qui n'est pas Admin), **S5, S6, S7** (comptes de TVA désignés), Q1 (dépenses par compte analytique : le numéro est dans un bouton) | une icône « grand livre » à côté du champ ; un patron à poser une fois |
| Compte dans une phrase Fluent | O1, O4 (compte de report), X4 (contrepartie d'une réévaluation), V2, V3, V4 (revues PayPal, Stripe et Wise : « Écriture au compte de frais … »), R1 (proposition par règle : le nom seul) | découper chaque message en parties, dans les quatre locales |
| Le lien fermerait un dialogue ou perdrait une saisie | E11 (aperçu de la conversion), P5 (archiver un compte), P8 (comptes de change par défaut, dans le dialogue d'un compte) | un nouvel onglet, ou rien |
| Le DTO n'a que le numéro du compte | F3, F4, F5 (« réactivez le compte 1020 » : refus anticipés) | l'identifiant au DTO (serveur), ou une résolution par le plan comptable ; et le geste attendu est la réactivation, non le grand livre |

### Ce qui n'est pas à lier, en bref

Ne sont pas à lier :
- les champs de saisie, les autocompletes et les options de sélecteur (E2, E4, E5, E9, E10, F6 à F11, P2, P9, B2 à B4,
  R2 à R4, R10, V1, S2 à S4, S8, S9, N1) ;
- les messages de refus et les notes de saisie qui ne portent qu'un numéro (E6 à E8, E12, E13, R6, R8) ;
- les notifications (P6, R5), les titres de dialogue (P3, P4) et les attributs d'accessibilité (O3, P7, X2) ;
- les grilles de soldes d'ouverture d'une société vierge, dont le grand livre est forcément vide (O2, O5, O6) ;
- le texte accessible du graphique de l'accueil (H2) et la page de démonstration (D1).

### Ce que l'inventaire a révélé

- **La liste des écritures n'affiche aucun compte** (`journal-entries/+page.svelte:640-675`). Son seul affichage de compte
  est le filtre (E1).
- **La vue d'une facture fournisseur n'affiche pas le compte de charge** de ses lignes
  (`supplier-invoices/[id]/+page.svelte:1118-1152`), alors que le DTO le porte (`expenseAccountId`). Le lier supposerait
  d'abord de l'afficher (Q3).
- **L'import bancaire n'affiche aucun compte du plan.** Le saut « depuis une transaction » passe donc par le dialogue
  d'annulation (R7) et par les postes ouverts (L2).
- **Onze fonctions recopient le libellé d'un compte**, sous deux formats : « 1020 — Banque » et « 1020 Banque ».
  L'Epic 56 ne les unifie pas, mais chaque site qu'il lie passe par `AccountLink` (D1).

### Autres liens possibles

L'inventaire en relève environ quatre-vingts, regroupés par type d'objet : écriture, facture client et avoir, facture
fournisseur, contact, compte bancaire et transaction, projet, exercice, lot de paiement, règle, utilisateur. Une
trentaine sont **déjà des liens**. Ils sont **hors du périmètre**, à l'exception des liens vers l'écriture, que propose la
56-5 (Q1). Le reste est à trier par l'utilisateur et le mainteneur, sans doute pour un epic ultérieur (Q7). La règle du
*Retour* (D5) vaut pour tous.

| Type d'objet | Déjà des liens | Candidats (lien recommandé ; en gras, ceux de la 56-5) | À discuter | Page de destination |
|---|---|---|---|---|
| Écriture (`/journal-entries/[id]`) | BE6 à BE14, BE19 | **BE1** (Journaux), **BE2** (pièce du Grand livre), **BE3** (dépenses par compte analytique), **BE4** (numéro dans la liste), BE15 (« Rattachée à l'écriture n° … » des prestataires, epic ultérieur), BE20 (journal d'audit) ; **surligner la ligne** à l'arrivée depuis BE10 à BE12 (postes ouverts) | BE5, BE16 à BE18 | existe |
| Facture client, avoir | BF1, BF2, BF4, BF10 à BF12 | BF3 (numéro dans la liste), BF5, BF6 (rappels), BF7 (proposition de réconciliation) | BF8, BF9 | existe |
| Facture fournisseur | BS1 à BS3, BS5, BS6, BS8 | BS4 (échec d'un lot), BS7 (réconciliation) | — | existe |
| Contact | BC4 | — | BC1 à BC3, BC5 | **aucune fiche de contact** |
| Compte bancaire, relevé, transaction | BB5, BB9 | — | **BB1** (solde comptable de l'accueil, vers le grand livre du compte lié), BB2, BB3 | aucune page par compte bancaire ni par transaction |
| Projet | — | — | BP1 à BP5 | aucune page par projet ; `projectId` absent de l'URL des Rapports (55-1a) |
| Lot de paiement | BL4, BL5 | BL1, BL2 | BL3 | existe |
| Règle, utilisateur, divers | BR2, BR3, BR6, BR7 | BE20 | BR1, BR4, BR5 | partielle |

## Décisions (proposées au kickoff ; récrites à la validation P1 du 2026-11-26)

- **D1 — Un seul composant, une vraie navigation.**
  - Tout lien de compte de l'epic passe par `AccountLink.svelte` (55-2, AC-1). Celui-ci rend un `<a href>` : SvelteKit
    **empile** l'entrée d'historique, et *Retour* est celui du navigateur. Jamais un `goto` en `replaceState`, jamais un
    état reconstruit dans un composant.
  - Le composant gagne, **en fin et facultatives**, cinq propriétés (56-1) :
    - `entryId?: number | null` ;
    - `label?: string`, le texte du lien, qui vaut le numéro par défaut ;
    - `linkClass?: string`, la classe, qui vaut par défaut `LINK_CLASS` de la 55-2 (`lib/shared/navigation/link-class.ts`,
      D17 de l'Epic 55 : couleur d'aujourd'hui et soulignement léger, partout, tableaux compris) ;
    - `at?: { fiscalYearId: number } | { date: string } | { today: true }`, la période résolue par le composant à la place
      de `from` et `to` (D3) ;
    - `children?: Snippet`, le contenu du lien quand il porte une mise en forme (deux `<span>` du plan comptable, numéro
      en chasse fixe des postes ouverts), avec ses `data-testid`. `label` et `children` sont exclusifs.
  - **Le repli**, avant que la période soit résolue ou sans identifiant, rend le même contenu **sans `<a>`**.
  - **Hors des Rapports, le lien couvre le libellé tel qu'il s'affiche aujourd'hui** (`label` = « 3200 — Honoraires »,
    « 3000 — Ventes (défaut) », « 1020 Banque USD »…). Le texte, sa forme, les fonctions de libellé
    (`account-label.ts` compris) et les tests qui lisent `textContent` restent inchangés. Les Rapports gardent le numéro
    seul (55-2).
  - Il **reste** sous `frontend/src/lib/features/reports/`, à côté de `ledgerHref`. Deux composants hors des Rapports
    appellent déjà `ledgerHref` de là, `RevaluationPanel.svelte:357` et `ExpensePieCard.svelte:64`. *Écarté* : un second
    composant.
- **D2 — Le saut avec surlignage, un paramètre de plus.**
  - `ledgerHref(accountId, from, to, entryId?)` ajoute `&entryId=<n>` **en fin**. Sans lui, la sortie reste **égale à
    l'octet près** (55-2, D6).
  - L'ordre canonique de `reports-url.ts` devient celui de la 55-1a et de la 55-1b, **suivi de** `entryId` : `tab`, `fy`,
    `accountId`, `from`, `to`, `includeZero`, les paramètres de présentation de la 55-1b, puis `entryId`.
  - `entryId` ne vaut que sur l'onglet Grand livre, **filtré sur un compte** (`accountId`), sur une URL complète. Sa valeur
    valide est `^[1-9][0-9]*$` et ne dépasse pas `Number.MAX_SAFE_INTEGER`. Ailleurs, ou invalide, il est ignoré et
    retiré à la normalisation (55-1a, D5).
  - **C'est un paramètre d'affichage, non de requête.** La page tient deux clés :
    - la **clé d'URL**, `entryId` compris, compare à `lastHandledKey` ;
    - la **clé de requête**, sans `entryId`, sert à la mémoire du rapport et à la génération en vol.
  - Changer d'`entryId` est une navigation appliquée, qui reprend le rapport en mémoire sans requête et ne change que le
    surlignage. *(Amendé par D11 le 2026-11-26 : seulement si les lignes chargées contiennent l'écriture ; sinon une
    requête avec `focusEntryId`, qui rend la fenêtre de l'écriture.)*
  - *(D4, 2026-11-26)* `entryId` s'écrit aussi en `replaceState`, au clic sur la pièce d'une ligne (56-5) : c'est la seule
    écriture d'`entryId` hors d'un lien. *(2026-11-28 : par la vue du Grand livre, non par la page — 56-5, AC-8.)*
  - Le surlignage disparaît quand la page écrit une URL sans lui : *Générer*, et le clic sur un onglet (55-1a). Aucune
    réponse du Grand livre n'écrit l'URL : l'écho de la 55-1b ne vaut que pour les onglets groupés.
  - La vue ne surligne que si la **clé de requête du rapport affiché égale celle de l'URL** : un échec de requête qui
    laisse l'ancien rapport à l'écran ne surligne rien.
- **D3 — La période du lien, résolue en un seul endroit.**
  - `AccountLink` résout sa propriété `at` par une liste des exercices qui vient d'un cache, `fiscalYearsOnce()`, dans
    `lib/features/reports/link-period.ts` (56-1), à côté de `fiscalYearBoundsFor`.
    - Le cache est propre à l'utilisateur connecté (`authState.currentUser.userId`, lu par import). Sans utilisateur, pas
      de cache.
    - Il vaut **60 secondes**.
    - Il est **relu une fois après une résolution manquée**, par une seule relecture en vol. Le droit à une relecture
      revient à l'expiration des 60 s ou au changement d'utilisateur.
    - Un échec n'est pas gardé.
    - Ni les fichiers des exercices ni `auth.svelte.ts` ne sont touchés.
  - **Limite** : un exercice créé ou modifié dans la session est pris au plus tard une minute après (`{ today }`), ou dès
    la première résolution manquée. C'est une période de lien, non une donnée comptable.
  - **Aucune page hôte ne charge les exercices** pour un lien. Tant que la liste n'est pas là, ou si elle est en échec, le
    libellé s'affiche en texte, sans erreur.
  - Les règles :
    - `{ fiscalYearId }` : les bornes de cet exercice ;
    - `{ date }` : l'exercice qui contient la date ;
    - `{ today: true }` : l'exercice qui contient la date du jour à Zurich, sinon le plus récent.
  - La dernière règle **appelle** `defaultFiscalYearId` (`lib/features/provider/provider-review.ts:40-45`), importée et non
    copiée.
  - La date à donner est celle de l'**écriture** :
    - une facture ou un avoir : la date de la pièce, qui est celle de l'écriture (`invoices.rs:2560`,
      `credit_notes.rs:760`) ;
    - le règlement d'un rapprochement (R7) : **la date de valeur**. L'écriture d'un règlement est datée de la date de
      valeur, sinon de la date de comptabilisation (`reconciliation.rs:296-298`, `grouped_settlements.rs:1173`). Le
      dialogue lit donc l'écriture (`GET /api/v1/journal-entries/{matchedEntryId}`, tous rôles) et prend son
      `fiscalYearId` (56-3).
  - **Un compte dont on connaît l'identifiant est lié**, même si son libellé n'a pas pu être résolu (`#id`). C'est le cas
    d'un compte archivé absent d'une liste chargée sans archivés : son grand livre existe. Seuls « — », « Non
    configuré » et l'absence d'identifiant restent du texte. La règle vaut pour toute l'application.
- **D4 — Ce que fait la destination** (56-1, 56-5). *Récrite le 2026-11-26 au soir par la décision de l'utilisateur et
  l'avis UX, qui **remplace et précise** l'ancienne D4 et la Q12.*
  - Le Grand livre filtré sur un compte surligne **toutes** les lignes dont `entryId` est celui de l'URL (une écriture peut
    toucher deux fois le compte), et leur seconde ligne en devise. Chaque ligne reçoit `aria-current="true"`,
    `data-testid="ledger-line-highlighted"`, `data-scroll-target` et les classes de `HIGHLIGHT_CLASSES` (`highlight.ts`,
    partagées avec la vue d'une écriture, 56-5).
  - **Le surlignage s'estompe** en 1,5 à 2 s vers un fond pâle **qui reste visible**, la bordure gauche restant (la couleur
    n'est pas le seul signe). Sous `prefers-reduced-motion: reduce`, **aucune transition** : le fond pâle d'emblée.
  - **Amenée à l'écran** : la première ligne surlignée est centrée (`scrollIntoView({ block: 'center' })`) au premier
    rendu d'une clé `(accountId, from, to, entryId)` dans l'instance de la vue, au lien, au rechargement, au *Retour* et
    au *Suivant*, après la fin de la navigation (`navigating.type` nul). Puis **le focus clavier va sur le lien de la
    pièce** de cette ligne (`focus({ preventScroll: true })`), posé par la 56-5 ; avant elle, la 56-1 focalise la ligne
    (`tabindex="-1"`).
  - **Une ligne surlignée prime sur la position mémorisée** (`data-scroll-target`, D5).
  - ***Retour* depuis une pièce** (56-5). Au clic sur la pièce d'une ligne du Grand livre, la vue *(2026-11-28 ; « la page »
    avant)* **remplace d'abord** l'URL par la même, `entryId` égal à l'écriture de cette pièce (`goto(…, { replaceState: true, keepFocus: true, noScroll:
    true })`, que la page des Rapports traite comme un changement d'`entryId` seul, sans requête, l'écriture étant chargée — D2 ; *avant le 2026-11-28* : « clé enregistrée comme écrite par la page »), **puis** navigue vers la vue de l'écriture. Le
    premier *Retour* ramène à la ligne d'où l'on a ouvert, surlignée, centrée, le focus sur sa pièce ; le *Retour* suivant
    ramène à la page d'origine du Grand livre. **Seule l'ouverture d'une pièce empile une entrée d'historique**, jamais un
    simple clic dans le Grand livre, qui ne change pas l'URL. Un clic avec modificateur (Ctrl, Maj, Méta, bouton du
    milieu) garde le comportement du navigateur, sans remplacement.
  - Le compromis de l'ancienne Q12 (la ligne surlignée l'emporte sur la position de l'utilisateur) **tombe** pour ce
    parcours : la ligne surlignée au *Retour* est celle qu'on a ouverte.
  - **Écriture absente** : un avis `role="status"` dit que l'écriture n'a pas de ligne sur ce compte dans la période
    (`reports-ledger-entry-not-shown-absent`). Le cas « au-delà des 500 premières lignes » disparaît avec la fenêtre de D11.
- **D11 — Au-delà de 500 lignes : la fenêtre autour de l'écriture (voie c.2, décision de l'utilisateur et avis UX du
  2026-11-26, soir ; tranche Q2).** Porté par la 56-1, partie serveur et partie écran.
  - **Serveur, additif, sans migration** : `GET /api/v1/reports/general-ledger` gagne `focusEntryId` (facultatif, entier
    positif). Avec **un seul compte** demandé (`accountIds` d'un identifiant) et une écriture qui a une ligne sur ce compte
    dans la période, la page rendue commence **250 lignes avant** la première ligne de l'écriture (`offset = max(0,
    position − 250)`, la position comptée dans l'ordre de `fetch_lines`) et compte `limit` lignes — 500 par défaut :
    250 avant, l'écriture, 249 après. Sinon (plusieurs comptes, écriture absente du compte ou de la période),
    `focusEntryId` est ignoré et `offset` s'applique comme aujourd'hui. Chaque section gagne `offset`, le décalage
    appliqué (additif). `MAX_LEDGER_LIMIT = 500` (`kesh-report/src/general_ledger.rs:87`) reste la taille d'une page ;
    l'export, sans `limit` ni `offset`, ne change pas.
  - **Écran** : au-dessus du tableau d'une section, **« Charger les 250 précédentes »** quand `offset > 0` ; en dessous,
    **« Charger les 250 suivantes »** quand des lignes restent. Ce sont de **vrais boutons** ; chacun demande ce compte
    seul, l'`offset` voulu et `limit=250`, et ajoute les lignes (et leurs ruptures d'exercice) avant ou après ; le solde
    progressif vient du serveur (ouverture plus lignes sautées). **Le focus reste sur le bouton** après le chargement ;
    s'il disparaît (tout est chargé), il va à la première ligne chargée. Un texte `role="status"` dit « Lignes N à M sur
    T ».
  - **La limite générale de 500 lignes est levée** : l'avis de troncature (`reports-ledger-truncated`) est remplacé par
    ces boutons, sur chaque section, Grand livre filtré ou de tous les comptes. Charger plus ne change pas l'URL ; une
    demande neuve de la page (55-1a, D16) annule un chargement en vol (la dernière demande l'emporte).
  - **Impression** : l'impression du navigateur ne sort que les lignes chargées ; une phrase le dit **à côté du bouton
    Export PDF** de l'onglet Grand livre (« L'impression du navigateur ne contient que les lignes chargées ; l'export PDF
    les contient toutes. »).
- **D12 — Une page d'édition modifiée demande confirmation avant de partir** (*récrite le 2026-11-28 par la décision du
  mainteneur* ; la première forme, du 2026-11-26 au soir, refusait le départ par un avis `role="alert"`).
  - **Quand.** Une navigation part d'une page gardée dont `isDirty()` est vrai : un lien (B1, X3, l'icône de D14…), le
    menu, un onglet, un `goto`, et le *Retour* ou le *Suivant* du navigateur (`popstate`).
  - **« Modifié » veut dire différent de ce qui a été chargé.** La page compare la valeur courante de chaque champ gardé à
    celle relevée au chargement (ou à l'ouverture du formulaire) ; remettre la valeur d'origine **lève** la garde, et un
    enregistrement réussi la **fait tomber** (la valeur enregistrée devient la nouvelle référence). Ouvrir un formulaire
    sans rien changer ne garde rien.
  - **Le dialogue.** La navigation est annulée (`beforeNavigate`, `cancel()`), et un dialogue de confirmation s'ouvre :
    - titre : « **Vous avez des modifications non enregistrées** » ;
    - deux boutons : « **Rester sur la page** », **choisi par défaut** (focus à l'ouverture, Échap et la fermeture du
      dialogue valent ce choix), et « **Quitter sans enregistrer** » ;
    - *Rester* : rien ne change, la saisie reste, le focus revient où il était ;
    - *Quitter sans enregistrer* : la navigation retenue est rejouée, la garde levée pour elle seule — un `goto` vers
      `to.url` pour un lien, un `goto` ou un formulaire, et `history.go(delta)` pour un `popstate` (la position dans
      l'historique est celle que le navigateur visait).
  - **Fermeture de l'onglet et rechargement** (type `leave`) : `cancel()` fait paraître l'avertissement **standard du
    navigateur** (`beforeunload`), sans dialogue de Kesh.
  - **Jamais de blocage d'une déconnexion forcée** : session expirée (`expireSession`, `api-client.ts`), fermeture pour
    inactivité (`session-idle.svelte.ts`) ou révoquée. Toutes effacent l'état de session (`authState.clearSession()`)
    **avant** `window.location.replace('/login…')` : la garde ne retient rien quand `authState.isAuthenticated` est faux.
    Ni `api-client.ts`, ni `session-idle.svelte.ts`, ni `auth.svelte.ts` ne sont touchés. ⚠️ **Effet de bord, non tranché
    par le mainteneur** (Q18) : la déconnexion volontaire (menu, `+layout.svelte`) efface elle aussi la session avant de
    partir, et n'est donc pas retenue ; la redirection vers `/setup` d'une installation à configurer
    (`handle423Redirect`) ne l'efface pas et quitte par `window.location` (avertissement du navigateur s'il y a une
    saisie). **Défaut proposé, la question Q18 restant ouverte** : laisser ainsi, dit au manuel (56-4, AC-7).
  - **Le module** : `lib/shared/navigation/unsaved-changes.svelte.ts` (`guardUnsavedChanges({ isDirty })`), et le dialogue
    `lib/shared/navigation/UnsavedChangesDialog.svelte`, monté **une fois** dans `routes/(app)/+layout.svelte` (un import
    et une balise, comptés avec `lib/shared/navigation`, D10). Posés par la 56-3, repris par la 56-4. Kesh n'avait aucune
    garde de ce genre.
  - **Portée : les pages que l'Epic 56 fait quitter** (décision du mainteneur) : `/bank-accounts` (formulaires de création
    et de modification en ligne, à côté des liens B1 ; 56-3), la réévaluation en mode `full` (cours et cases, lien X3 ;
    56-4), et les deux pages de réglages qui portent une icône de D14 : **toute la page** `/settings` — chaque section
    modifiable — les sept hôtes de la 56-4, AC-9 : quatre blocs de la société, devises S1, verrou des livres, durée de
    session — porte sa garde, sur sa propre référence (valeur lue, base d'édition, état vide du verrou) — et
    `/settings/invoicing` (S5 à S7, tout le formulaire ; 56-4). La garde de toute l'application est l'issue h), qui reprendra
    ces règles.
  - **Le *Retour* de la 56-2** : une navigation annulée n'a pas d'`afterNavigate` ; l'automate du module de *Retour* revient
    au repos à la navigation suivante (56-2, AC-5) — la navigation rejouée par *Quitter sans enregistrer* comprise.
  - **Aucun lien dans un champ d'édition** (D6) : l'icône de D14 se place **à côté** du champ.
- **D14 — L'icône « Grand livre » à côté d'un champ** (décision du mainteneur du 2026-11-28, groupe A : E1, L1, Q1, S1, S5,
  S6, S7).
  - **Un seul composant**, `lib/features/reports/LedgerIconLink.svelte` (neuf, 56-5), à côté d'`AccountLink`, qu'il rend :
    `accountId`, la période (`from` et `to`, ou `at`, D3), `testId`. Le contenu du lien est l'icône `BookOpen` de
    `@lucide/svelte` (`aria-hidden="true"`, 16 px) suivie d'un texte `sr-only` égal au titre du lien (« Voir le détail
    dans le grand livre », clé `reports-ledger-open-from-balance` de la 55-2, sans clé neuve) ; le `title` d'`AccountLink`
    reste. Cible de 24 × 24 px au moins (WCAG 2.5.8), anneau de focus visible.
  - **Rien n'est rendu** tant que la période n'est pas résolue, en échec, ou sans compte (filtre vide, « Tous les
    comptes ») : pas d'icône inerte. `AccountLink` gagne pour cela une propriété facultative en fin,
    `hideUnresolved?: boolean` (par défaut faux : le repli en texte d'aujourd'hui).
  - **Le même motif aux sept endroits** : l'icône suit le champ, sur la même ligne, après lui ; elle ne change ni le
    champ, ni son libellé, ni son `data-testid`. Elle mène au grand livre du compte **choisi dans le champ**, et suit sa
    valeur courante (pour un réglage, la valeur affichée, enregistrée ou non). Le lien est une navigation : dans une page
    gardée (D12), il passe par le dialogue de confirmation.
  - Visible pour tout rôle qui voit le champ (D8), le champ fût-il désactivé (S1 lu par qui n'est pas Administrateur).
- **D13 — L'écriture s'ouvre toujours en vue** (décision de l'utilisateur et avis UX du 2026-11-26, soir ; 56-5). Le numéro
  d'écriture, depuis les postes ouverts, le lettrage, le Journal des Rapports, la pièce du Grand livre, les dépenses par
  compte analytique et la liste des écritures, ouvre la **vue** `/journal-entries/{id}`, jamais la saisie ; elle garde son
  bouton d'édition pour qui a `canWrite`. La ligne concernée y est surlignée quand on vient d'une ligne précise (postes
  ouverts, lettrage, pièce du Grand livre), et le surlignage s'estompe comme au Grand livre (D4).
- **D5 — *Retour* rend la page d'origine dans son état.**
  - **Le lien empile** (D1). Au *Retour*, SvelteKit remonte la page d'origine à son URL.
  - **Ses filtres** : les pages qui les tiennent dans l'URL les retrouvent (liste des écritures, des factures, factures
    fournisseur, postes ouverts, Rapports). Une page liée qui tient un filtre dans un `$state` lui ajoute un `snapshot`
    SvelteKit. Les cas relevés sont le plan comptable et son « Afficher les comptes archivés » (56-4), et les comptes
    bancaires et leurs bascules « clos » et « archivés » (56-3).
  - **Sa position de défilement** :
    - **Le problème.** SvelteKit rend la position enregistrée à la fin de la navigation (`client.js:2006`). Or les pages
      de Kesh chargent leurs données après le montage, et la page est encore courte : la position est perdue. Pire, une
      page qui normalise son URL au montage par un `goto` en `replaceState` (la liste des écritures,
      `journal-entries/+page.svelte:225-233` ; la liste des factures, `invoices/+page.svelte:153`) **supplante** la
      navigation de *Retour* avant son défilement (`client.js:1726-1727`, `:1985-1991`).
    - D'où un module partagé, `lib/shared/navigation/return-scroll.svelte.ts` (56-2), installé **une fois** dans
      `routes/(app)/+layout.svelte`. Il ne dépend **pas** du `snapshot` (restauré aussi au démarrage, `client.js:742`, et
      écrasé par un `replaceState`, `:1863`, `:1874`).
    - **À chaque départ** (`beforeNavigate`), avant toute transition, le module mémorise la position (`scrollX`,
      `scrollY`) de l'URL quittée, sauf si une restauration est en attente pour elle. C'est une table URL → position, en `sessionStorage`, bornée à 50 entrées.
    - **Un automate à trois états** (repos, annoncé, attente ; 56-2, AC-5, qui fait foi) :
      - un `beforeNavigate` de type `popstate` annonce le *Retour* et garde l'URL annoncée `u` ;
      - l'`afterNavigate` du `popstate` lit `table[to.url.href]` seule ;
      - celui d'un `goto` du même chemin que `u`, qui a supplanté le `popstate`, lit `table[u]` ;
      - tout autre `afterNavigate` dans l'état annoncé ramène au repos sans rien appliquer. SvelteKit n'appelle pas
        `beforeNavigate` pendant une navigation (`client.js:1683-1686`), si bien qu'une navigation partie pendant le
        `popstate` arrive sans annonce ;
      - un `goto` du même chemin garde la cible, et toute sortie de l'attente nettoie (observateur, minuterie, écouteurs).
    - Le module attend ensuite que la page soit assez haute (`scrollHeight - clientHeight >= y - 1`, `ResizeObserver`),
      puis fait `window.scrollTo(x, y)` **une fois**, sauf si la page porte un `[data-scroll-target]` (D4).
    - **L'attente s'arrête sans rien faire** au premier geste de l'utilisateur (`wheel`, `touchstart`, `keydown`,
      `pointerdown`), écouteurs armés après la navigation, `Alt+←` et inertie ignorés. Elle s'arrête aussi à une navigation
      `link`, `popstate`, `form` ou `leave`, et à un `goto` vers un autre chemin. Au bout de trois secondes, la position
      est appliquée, bornée.
    - **Un `goto` sur le même chemin** (normalisation) n'arrête pas l'attente. L'objet `Navigation` ne distingue pas un
      `replaceState` d'un `pushState` (`client.js:3352-3368`) : la règle porte sur le chemin. Sa limite, un clic d'onglet
      des Rapports, passe par un geste, qui arrête l'attente.
    - Le module n'agit **qu'au *Retour* et au *Suivant***, jamais à un lien ni au chargement.
      - En `ssr = false`, SvelteKit rend la position après la navigation de démarrage (`client.js:409`), sur une page
        encore courte : la position est **perdue au rechargement**.
      - C'est une limite, à constater au T0 de la 56-2.
    - **Limite assumée** : si les données ont changé entre-temps, la position est bornée. À vérifier au T0 de la 56-2 :
      la page défile sur `window` (`+layout.svelte:329`, `:483`).
  - **Un dialogue ouvert n'est pas rouvert** (D6).
  - L'E2E de chaque story constate *Retour* sur ses pages d'origine : l'URL, les filtres, et `window.scrollY` d'une page
    défilée à la main avant le clic. La 56-2 le constate depuis **trois pages** : la vue d'une écriture, une facture, et
    la liste des écritures filtrée, qui est le cas du `replaceState`.
- **D6 — Dialogues et modales.**
  - **Aucun lien n'est ajouté dans une modale de saisie.** Un lien la démonterait avec la saisie, et aucune n'a de garde
    de sortie.
  - Un dialogue **sans saisie** peut porter un lien : la confirmation d'annulation d'un rapprochement (R7), et le contrôle
    K9 de *Préparer la clôture* (X1, dont la réévaluation est en mode `notice`, cours en lecture). Le lien ferme le
    dialogue, et *Retour* rend la page, dialogue fermé.
  - **La réévaluation en mode `full`** (X3, `RevaluationPanel.svelte:75`, cours et cases modifiables) **est une saisie** :
    son lien existe déjà ; depuis D12 (récrite le 2026-11-28), des cours ou des cases modifiés font paraître le dialogue
    de confirmation avant de suivre le lien (56-4, AC-8).
  - *Écarté* : rouvrir un dialogue par l'URL (Q5).
- **D7 — Un compte dans une phrase.**
  - Pour faire du compte un lien dans un message Fluent (R7 et X1), on rend le message tel qu'il est, avec un **marqueur**
    à la place du compte, puis on coupe le texte sur le marqueur. Le compte est rendu par `AccountLink` entre les deux
    morceaux.
  - La coupe est faite par une fonction pure de `lib/shared/utils/` (56-3) :
    `splitAroundPlaceholder(text, marker): { before, after } | null`, avec le marqueur `MARKER = '\uE000'`.
    - La fonction rend `null` si le marqueur est absent ou double.
    - Sur `null`, le message est rendu en texte, par `text.replaceAll(MARKER, label)`.
  - **Aucune clé neuve, aucune concaténation** de traductions : la typographie de chaque locale (« 1020 : … » en français,
    « 1020: … » ailleurs) est celle du message existant.
  - Les autres messages restent du texte (inventaire, « à discuter »).
- **D8 — Rôles.** Le lien s'affiche pour tout rôle qui voit le compte. Le Grand livre, la liste des exercices et la vue
  d'une écriture (`GET /api/v1/journal-entries/{id}`) sont ouverts à tous les rôles. Aucun droit ne change.
- **D9 — Textes.**
  - Chaque clé neuve est dans l'**espace de la feature qui l'emploie**, comme l'exige `lint-i18n-ownership`
    (`GLOBAL_NAMESPACES = ['error', 'tooltip', 'common', 'mode', 'shortcut', 'demo']`). Ce sera `reports-ledger-entry-*`
    pour la 56-1. La 56-5 n'a pas de clé neuve : son lien n'a pas de titre, son texte (« #12 ») suffisant à côté de la
    date.
  - Les clés neuves sont regroupées sous un commentaire « Epic 56 » dans chaque catalogue, dans les quatre locales.

- **D10 — Le comptage des modules** (règle de splitting préventif, `CLAUDE.md`). Il est strict, comme à la 55-2 :
  - chaque dossier de `frontend/src/lib/features/` compte pour un module, et chaque dossier de `frontend/src/routes/` aussi ;
  - `frontend/src/lib/shared/` compte pour un ;
  - `kesh-i18n` compte pour un, le manuel aussi.
  - **Une exception** : un fichier touché d'une seule ligne, d'appel ou d'import, compte avec le module qu'il appelle.
    C'est le cas de l'installation du module de *Retour* dans `routes/(app)/+layout.svelte`, comptée avec
    `lib/shared/navigation`.
  - Un fichier seulement **lu** par import ne compte pas, ni un fichier de test.
  - Un sous-dossier d'une route (`journal-entries/[id]`) compte avec sa route (`journal-entries`).
  - Chaque fiche déclare ses modules sur cette règle. L'exception est posée au mainteneur (Q11).

## Le surlignage et le serveur

**Réponse : rien n'est demandé au serveur dans le cas courant.** *(Vrai pour le surlignage. La fenêtre de D11, retenue le 2026-11-26 au soir, demande
un paramètre additif ; voir la fin de cette section.)* C'est vérifié au code (`origin/main` à `fbfa64a27`) :
- **Chaque ligne du grand livre porte déjà `entryId` et `lineId`** (`crates/kesh-report/src/general_ledger.rs:229-231`,
  `pub line_id: i64`, `pub entry_id: i64`). L'écran les reçoit : `reports.types.ts:332`, et la boucle
  `GeneralLedgerView.svelte:279`.
- La page d'origine connaît l'écriture et sa date :
  - la vue d'une écriture : `entry.id`, `entry.fiscalYearId`, `entry.entryDate` ;
  - la facture : `journalEntryId`, et la date de la facture, qui est celle de l'écriture
    (`crates/kesh-db/src/repositories/invoices.rs:2560`, `entry_date: invoice_before.date`) ;
  - l'avoir : `journalEntryId`, `date` (`credit_notes.rs:760`) ;
  - le dialogue d'annulation : `matchedEntryId`, `bookingDate` ;
  - le lettrage : `lines[].entryId`, `.date`.
- La liste des exercices est ouverte à tous les rôles (`GET /api/v1/fiscal-years`, `authenticated_routes`,
  `crates/kesh-api/src/lib.rs`).

**La limite : 500 lignes par compte à l'écran.** Le grand livre d'écran rend au plus `MAX_LEDGER_LIMIT = 500` lignes par
compte (`general_ledger.rs:87`, défaut d'écran `crates/kesh-api/src/services/rapports.rs:704`). Il n'a **aucune pagination
à l'écran** : il signale la troncature (`reports-ledger-truncated`, `GeneralLedgerView.svelte:360-368`) et renvoie à
l'export. Le paramètre `offset` existe dans l'API (`routes/reports.rs:95`), mais l'écran ne le passe pas et ne sait pas
montrer « lignes N à M ». Une écriture au-delà de la 500ᵉ ligne du compte sur l'exercice **ne peut pas être surlignée**.
Sur un compte de banque très mouvementé (PayPal, Wise), c'est possible.

| Option | Ce qu'elle demande | Recommandation |
|---|---|---|
| (a) L'avis de D4 seul | rien de plus | **retenue par défaut** (56-1) |
| (b) Écran seulement : demander la page qui contient l'écriture, en calculant `offset` | une requête pour compter les lignes jusqu'à la date de l'écriture (`lineCount` sur une période raccourcie), puis une requête avec `offset` ; un affichage « lignes N à M » dans la vue, dont le solde progressif tient déjà compte (#775) | possible, plus lourde ; une story de plus |
| (c) Serveur : un paramètre `focusEntryId` qui rend la page de 500 lignes contenant l'écriture | `kesh-report`, `kesh-api`, contrat additif | la plus juste, mais l'epic n'est plus « frontend seulement » |

**Tranché le 2026-11-26 au soir** (décision de l'utilisateur et avis UX) : **voie c.2**, une variante de (c) — la fenêtre de
500 lignes autour de l'écriture, avec des boutons pour charger les 250 précédentes et les 250 suivantes, qui lève aussi
la limite générale (D11). L'epic touche donc le serveur, sans migration ; l'option (a) reste le repli de l'écriture
absente.

## Stories

| Clé | Titre | Saut | Dépend de | Taille | Fiche |
|---|---|---|---|---|---|
| 56-0 | Kickoff (ce fichier ; pas de fiche) | — | — | — | — |
| 56-1 | Le Grand livre surligne l'écriture et l'amène à l'écran ; la fenêtre autour de l'écriture et ses boutons (D11, **serveur** compris) | destination | 55-1a, 55-1b, 55-2 | **L** (M avant D11 ; sept modules, découpage proposé, Q13) | `56-1-grand-livre-surligne-l-ecriture.md` |
| 56-2 | Depuis une écriture, une facture ou un avoir : le compte ouvre le grand livre, ligne surlignée ; *Retour* rend la page | avec surlignage | 56-1 | M | `56-2-depuis-l-ecriture-et-la-facture.md` |
| 56-3 | Banque et rapprochement : annulation d'un rapprochement et lettrage (surlignage), comptes bancaires, règles et proposition par règle (R1, 2026-11-28) (sans) ; la garde des modifications non enregistrées, dialogue de confirmation (D12 récrite) | avec et sans | 56-2 | M (six modules, Q14) | `56-3-banque-et-rapprochement.md` |
| 56-4 | Plan comptable, clôture, réévaluation, accueil : le compte ouvre le grand livre de la période de la page ; l'icône des réglages (S1, S5 à S7, D14, 2026-11-28) ; la garde sur la réévaluation et les réglages (D12) | sans surlignage | 56-2, 56-3 (`splitAroundPlaceholder`, `guardUnsavedChanges`), **56-5** (`LedgerIconLink`) | M (six modules, Q16) | `56-4-plan-comptable-cloture-accueil.md` |
| 56-5 | Le numéro d'écriture ouvre la vue de l'écriture, sa ligne surlignée ; *Retour* depuis la pièce du Grand livre (D4, D13 ; l'AC-15 de la 56-1) ; l'icône « Grand livre » (D14) et ses trois sites de filtre, E1, L1, Q1 (2026-11-28) | vers l'écriture | 56-1, 56-2, 56-3 | M (six modules, Q17) | `56-5-liens-vers-l-ecriture.md` |
| 56-6 | Solde de la dette de l'epic (plafond : **2 issues**) | — | toutes | S | `56-6-solde-dette-epic.md` |

Ordre : 56-1, puis 56-2, qui pose le module de *Retour*. Ensuite la 56-3, puis **la 56-5, puis la 56-4** (*ordre changé le
2026-11-28* : la 56-5 pose `LedgerIconLink`, que la 56-4 reprend) ; la 56-5 partage `LetteringGroupPanel.svelte` avec la
56-3, et la 56-4 reprend `splitAroundPlaceholder` et `guardUnsavedChanges` de la 56-3. La 56-6 vient en dernier. La
56-5 est acceptée (Q1) : l'epic compte six stories. Si le découpage de la 56-1 est retenu (Q13), il se fait au kickoff
d'un second epic, non par une septième story.

## Gates

On applique la règle de `CLAUDE.md` § *Test Locally First*, **avec la même dérogation que l'Epic 55**, à confirmer par
le mainteneur (Q6). Toutes les stories de l'epic sont **purement écran**, **sauf la 56-1** depuis D11 (serveur, sans
migration) : **à sa clôture**, elle passe le gate complet — `cargo fmt --check`, `cargo clippy --workspace --all-targets
-D warnings`, `cargo nextest` du workspace — **et l'E2E complet**, comme la 55-3a de l'Epic 55. Pour les autres :
- **à chaque story**, au dernier commit de code : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`, puis les
  specs E2E de la story et celles des pages qu'elle touche (nommées par chaque fiche) ;
- **à la clôture d'une story qui touche `messages.ftl` ou le manuel** : aussi `cargo nextest run -p kesh-i18n` et
  `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` ;
- **en fin d'epic** (56-6), après le dernier commit de code et **avant la PR vers `main`** : l'E2E complet et
  `scripts/gate-ci.sh kesh_ci_s56_6 …`, dont l'argument est une base jetable, non une référence git
  (`scripts/gate-ci.sh:8-10`).

Si l'E2E de fin d'epic rougit hors des échecs attendus (`docs/testing.md` § *Les échecs attendus*, jugés fichier par
fichier), l'epic n'entre pas dans `main`.

Les gates lourds passent par la file de la station (`heavy.sh`) et par le montage E2E, jamais par un `kesh-api` lancé à
la main. Le Dev Agent Record dit exactement ce qui a tourné. Chaque story écrit, en section *Issues à ouvrir*, les points
de revue non corrigés : c'est la source de la 56-6. Chaque issue ouverte porte « Epic 56, story 56-x ».

**Revue du code d'intégration** (`CLAUDE.md` § *Fusions et fichiers communs*). Elle a lieu après chaque reprise de
`epic/55-navigation` ou de `main`, puis avant la PR. Elle relit les fusions en diff combiné et cherche les interactions
sans conflit de texte, **en particulier** :
- `reports-url.ts` et `ledgerHref` : l'Epic 55 pose l'ordre canonique, et l'Epic 56 y ajoute `entryId` ;
- `AccountLink.svelte` ;
- `GeneralLedgerView.svelte`.

Le journal va dans `kesh-gate-logs/s56-integration/`.

**Recette visuelle** (`CLAUDE.md` § *Recette visuelle*) : chaque fiche nomme ses captures, en thème clair, rangées dans
`kesh-gate-logs/s56-<n>/`.

## Dépendance à l'Epic 55

L'Epic 56 **ne commence son code qu'après la 55-2**. Il emploie trois éléments de l'Epic 55, posés par la 55-1a, la 55-1b et la 55-2 :
- `AccountLink.svelte` : propriétés `{ accountId, number, from, to, linked?, testId? }` (55-2, AC-1) ;
- `reports-url.ts` : lecture et écriture de l'URL, ordre canonique, clé « déjà appliquée » (55-1a), paramètres de
  présentation qui précèdent `entryId` dans l'ordre canonique (55-1b) ;
- `ledgerHref`, réécrite sur `reports-url.ts`, sortie inchangée (55-1a, 55-2, D6).

Le dernier reste : l'Epic 55 a laissé la ligne surlignée à cet epic (`epic-55-navigation-interface.md`, § *Hors
périmètre*, et décision du mainteneur du 2026-11-26).

Si l'Epic 55 change ces contrats avant sa fusion, la 56-1 les relit à son T0, et les fiches de l'Epic 56 se corrigent par
un commit daté. La branche reprend `epic/55-navigation` après chaque story de l'Epic 55 qui touche ces fichiers. **Au plus
tôt**, l'Epic 56 entre dans `main` derrière l'Epic 55.

## Fichiers communs

Déclarés au kickoff et relevés le 2026-11-26 par `git diff --name-only $(git merge-base origin/main <b>) <b>` sur les
branches ouvertes.

| Fichier ou module | Stories de l'epic | Autres chantiers qui le touchent | Règle |
|---|---|---|---|
| `frontend/src/lib/features/reports/reports-url.ts` (créé par la 55-1a), `reports.api.ts` (`ledgerHref`) | 56-1 | **Epic 55** (55-1a, 55-1b, 55-2) ; **Epic 46** (`reports.api.ts` : paramètres de regroupement, `getReportExportUrl`) | `entryId` ajouté en fin d'ordre canonique ; sortie sans `entryId` inchangée à l'octet |
| `frontend/src/lib/features/reports/AccountLink.svelte` (créé par la 55-2) | 56-1 | **Epic 55** (55-2) | propriétés ajoutées en fin, facultatives (D1) ; `number`, `from` et `to` deviennent facultatifs avec `label`, `children` et `at` |
| `frontend/src/lib/features/reports/GeneralLedgerView.svelte` | 56-1, 56-5 (lien de la pièce) | **Epic 55** (55-2 : contreparties et titre ; 55-3b : icône des justificatifs) ; ni l'Epic 46 ni l'Epic 47 (diff vide) | surlignage par une classe et un attribut sur le `<tr>` ; aucune colonne neuve |
| `frontend/src/routes/(app)/reports/+page.svelte` | 56-1, 56-5 (période de Q1, 2026-11-28) | **Epic 55** (fort), **Epic 46** (`pr/46-rapports-groupes-v2`, et `+page.ts`) | deux clés (URL, requête), comparaison au rapport affiché, `highlightEntryId` transmis à la vue, qui centre elle-même (D4) ; amende les points 3 et 4 de la 55-1a |
| `frontend/src/lib/features/reports/link-period.ts` (neuf : `fiscalYearBoundsFor`, `fiscalYearsOnce`), `frontend/src/lib/shared/navigation/highlight.ts` (neuf : `HIGHLIGHT_CLASSES = { row, firstCell }`, estompage compris ; `LINK_CLASS` vient de `link-class.ts`, 55-2), `positive-int.ts` (neuf : `parsePositiveSafeInt`, déplacé de `reports-url.ts`) | 56-1, repris par 56-5 | — | `fiscal-years.api.ts` et `provider-review.ts` lus par import, non modifiés |
| `frontend/src/lib/shared/utils/split-around-placeholder.ts` (neuf) | 56-3 (R7), 56-4 (X1) | — | — |
| `frontend/src/lib/shared/navigation/return-scroll.svelte.ts` (neuf), `frontend/src/routes/(app)/+layout.svelte` (un import et l'appel `installReturnScroll()`) | 56-2 | **#1583** (`fbfa64a27`, nom de la comptabilité dans l'en-tête et le titre de l'onglet) a touché le layout ; **Epic 39** (`pr/39-wise-v2` : entrée de menu Wise) | une ligne et un import ; la 56-2 joue l'E2E complet à sa clôture |
| `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte` | 56-2 (E3), 56-5 (ligne surlignée à l'arrivée) | **Epic 53** du mainteneur : la 53-1a touche la saisie (`JournalEntryForm.svelte`), non cette page à ce jour (diff vide) | à revoir à la reprise si la 53-1a touche la page |
| `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `credit-notes/[id]/+page.svelte` | 56-2 | **Epic 53** (53-2 : serveur seulement, d'après sa fiche) | — |
| `frontend/src/lib/features/reconciliation/CancelReconciliationDialog.svelte` | 56-3 | — | — |
| `frontend/src/lib/features/open-items/LetteringGroupPanel.svelte`, `OpenItemsTable.svelte`, `ProposalsPanel.svelte` | 56-3 (L2), 56-5 (BE10 à BE12) | — | 56-3 puis 56-5 |
| `frontend/src/lib/shared/navigation/EntryLink.svelte` (neuf) | 56-5 | — | — |
| `frontend/src/routes/(app)/bank-accounts/+page.svelte` | 56-3 (B1, `snapshot` des bascules) | **Epic 39** (`pr/39-wise-v2` : la colonne passe de `:1434` à `:1470`) | le second arrivé garde les deux intentions |
| `frontend/src/lib/features/reconciliation/rules/RulesList.svelte` | 56-3 (R9) | **Epic 39** (`pr/39-wise-v2`) | idem |
| `frontend/src/routes/(app)/accounts/+page.svelte` | 56-4 (P1) | **Epic 47** (`epic/47-comptes-miroirs`) | idem |
| `frontend/src/lib/features/fiscal-years/FiscalYearChecks.svelte`, `closing-checks-labels.ts`, `RevaluationPanel.svelte` | 56-4 | **Epic 39** (`FiscalYearChecks.svelte`) | idem |
| `frontend/src/lib/features/homepage/ExpensePieCard.svelte` | 56-4 | — | sortie de `ledgerHref` inchangée (`homepage-charts.spec.ts:129,142,233`) |
| `frontend/src/lib/features/reports/JournalReportView.svelte`, `ProjectExpensesView.svelte`, `routes/(app)/journal-entries/+page.svelte` | 56-5 | **Epic 55** (55-2, 55-3b : `JournalReportView`) | 56-5 après l'Epic 55 |
| `frontend/src/routes/(app)/reports/reports-page*.test.ts` (simulations de `$app/state`) | 56-1 | **Epic 46** (`reports-page-groupes.test.ts`), **Epic 55** (`reports-page-url.test.ts`) | `navigating` réactif ajouté aux simulations, rien d'autre ; harnais `page-url.test-helper.svelte.ts` de la 55-1a de même |
| `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts` (compteurs) | 56-4, si son compteur bouge | **Epics 46 et 39** | recompté par la garde, non fusionné |
| `frontend/tests/e2e/helpers/api-fixtures.ts` | 56-2 (écriture et facture de *n* lignes), 56-3 (règlement groupé extrait de `reconciliation-group.spec.ts`), 56-4 (montage K9 extrait de `fx-revaluation.spec.ts`) | tous | helpers ajoutés en fin, sans changer les existants |
| `crates/kesh-i18n/locales/*/messages.ftl` | 56-1 (clés neuves, D9) | Epics 46, 55, et tous | clés dans l'espace de leur feature, sous un commentaire « Epic 56 » |
| `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) | 56-1 à 56-5 | tous | recompté par la garde après chaque reprise |
| `docs/manual/fr/user-manual.tex` : § *Grand livre* (`:4261` à `fbfa64a27`), *Plan comptable* (`:432`), *Écritures comptables* (`:583`), *Validation d'une facture* (`:1514`, et la correction de `:1520`) et *Avoirs* (`:1952`), *Comptes bancaires* (`:2938`), *Règles d'affectation* (`:3867`), *Annuler un rapprochement* (`:3899`), *Postes ouverts* (`:4022`), *Préparer la clôture* (`:970`), *Réévaluation* (`:1277`), *Tableau de bord* (`:260`) | toutes | **Epic 55** (§ *Rapports comptables*), Epics 46, 39 et 47 | `.tex` seul, PDF à la release |
| `frontend/tests/e2e/account-links.spec.ts` (neuf) | 56-1 à 56-5 | — | un bloc par story |
| `crates/kesh-report/src/general_ledger.rs` (position de l'écriture, `offset` de la section), `crates/kesh-api/src/routes/reports.rs` (`focus_entry_id` de `GeneralLedgerQuery`), `crates/kesh-api/src/services/rapports.rs` (`DemandeGrandLivre`), `crates/kesh-api/src/mcp/outils/grand_livre.rs` (littéral de `DemandeGrandLivre`, `focus_entry_id: None`, rien d'autre) ; tests `crates/kesh-api/tests/reports_e2e.rs` | 56-1 (D11) | **Epic 55** (55-3a : `has_documents` dans `general_ledger.rs`, `reports_e2e.rs`), **Epics 46 et 47** (`csv.rs`, `pdf.rs` : littéraux de `LedgerSection`) | champ additif ; les littéraux de `LedgerSection` gagnent `offset: 0`, rien d'autre ; le second arrivé garde les deux champs |
| `docs/api-external.md` (grand livre, `:310` à `fbfa64a27`) | 56-1 (`focusEntryId`, `offset`) | **Epic 55** (55-3a), **Epics 46 et 47** | phrase ajoutée en fin de paragraphe |
| `frontend/src/lib/shared/navigation/link-class.ts` (créé par la 55-2, D17 de l'Epic 55) | 56-1 à 56-5 (lu par import) | **Epic 55** | importé, jamais recopié ; `highlight.ts` ne porte plus `LINK_CLASS` |
| `frontend/src/lib/shared/navigation/unsaved-changes.svelte.ts`, `UnsavedChangesDialog.svelte` (neufs ; D12 récrite) ; `routes/(app)/+layout.svelte` (un import et la balise du dialogue) | 56-3 (les pose), 56-4 (les reprend) | **#1583**, **Epic 39** (layout) | une ligne et un import au layout |
| `frontend/src/lib/features/reports/LedgerIconLink.svelte` (neuf, D14), `AccountLink.svelte` (`hideUnresolved`) | 56-5 (le pose), 56-4 (le reprend) | **Epic 55** | propriété ajoutée en fin, facultative |
| `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte` (R1) | 56-3 | **Epic 39** (`pr/39-wise-v2`) | le second arrivé garde les deux intentions |
| `frontend/src/lib/features/open-items/OpenItemsScreen.svelte` (L1) | 56-5 | — | — |
| `frontend/src/lib/features/settings/CurrencySettingsSection.svelte` (S1, garde), `SessionIdleSection.svelte` (garde), `routes/(app)/settings/+page.svelte` (gardes de la société et du verrou), `routes/(app)/settings/invoicing/+page.svelte` (S5 à S7, garde) | 56-4 | — | — |
| `_bmad-output/implementation-artifacts/sprint-status.yaml` | toutes | tous | bloc propre à l'Epic 56 |

**Epic 53** (du mainteneur : écritures, ouverture, assistant). Ses fichiers déclarés sont `JournalEntryForm.svelte`,
`ConversionAssistant.svelte`, `opening_balances.rs` et les dépôts. L'Epic 56 ne touche **aucun** d'eux : la saisie, la
conversion et les soldes d'ouverture sont « pas de lien » ou « à discuter ». À la reprise de `main` après l'Epic 53, la
revue d'intégration vérifie la vue d'une écriture.

## Questions au mainteneur

*Retirées le 2026-11-28, une fois répondues* : **Q1** (la 56-5 entre dans l'epic, 2026-11-26 au soir, D13), **Q2** (voie
c.2, 2026-11-26 au soir, D11), **Q3** (les vingt « à discuter », tranchés par groupes le 2026-11-28 : § *Décisions du
mainteneur du 2026-11-28*), **Q12** (remplacée par D4 récrite, 2026-11-26 au soir), **Q14** (la 56-3 à six modules : la
garde approuvée le 2026-11-28 avec sa portée, posée avec sa première page) et **Q15** (portée de la garde : « les pages que
l'Epic 56 fait quitter », 2026-11-28 ; les trois autres choix de la fiche suivis par défaut). Leur texte est dans
l'historique git de ce fichier (`194da76e2`).

4. **Q4 — La réévaluation (X3)** : surligner, dans le grand livre, les réévaluations déjà passées du compte
   (`line.previousEntryIds`, plusieurs écritures) ? *Défaut* : non. Le lien reste sans surlignage, comme aujourd'hui.
   **Non soumis** au mainteneur (2026-11-28) : hors du périmètre ; la fiche 56-4 n'en a pas besoin.
5. **Q5 — Un dialogue sans saisie qui porte un lien** (R7, X1) : il se ferme, et *Retour* rend la page, dialogue fermé
   (D6). Cela vous convient-il, ou faut-il rouvrir le dialogue par l'URL ? *Défaut* : fermé. (La sous-question de la date
   d'un règlement est tranchée au code : l'écriture est datée de la date de valeur, D3.)
6. **Q6 — Gates** : la même dérogation que pour l'Epic 55 ? *Défaut* : oui, toutes les stories étant écran seulement. *(Depuis D11, la 56-1 touche le serveur : gate complet et E2E complet à sa clôture, § *Gates*.)*
7. **Q7 — Les autres liens possibles** (inventaire, section B), hors de l'epic : à trier par l'utilisateur et vous,
   pour un epic ultérieur. L'issue e) les porte. Faut-il réserver un numéro ?
8. **Q8 — Numérotation** : le `CLAUDE.md` d'`origin/epic/53-ecritures-justes` (`1852c029a`) annonce le 56 comme prochain
   epic interne. Il est à corriger de votre côté : 56 au contributeur, et le prochain epic interne à renuméroter.
9. **Q9 — Release** : à fixer. Contrainte : après l'Epic 55, ou avec lui.
10. **Q10 — Le groupe de lettrage (L2)** : surligner **une** écriture (la plus récente du groupe), sans contrat neuf, ou
    **toutes** les écritures du groupe, ce qui ferait de `entryId` une liste (`reports-url.ts`, 56-1) ? *Défaut* : une seule,
    la plus récente (date, puis identifiant le plus grand), dite au manuel (56-3). Le titre du lien reste « Voir cette
    écriture dans le grand livre », juste pour l'écriture surlignée.
11. **Q11 — Le comptage des modules (D10)** : l'exception « une ligne d'appel compte avec le module appelé » vous
    convient-elle ? Sans elle, la 56-2 compte six modules, et il faudrait en sortir l'avoir (F2).
13. **Q13 — La 56-1 au-delà du seuil de modules (découpage proposé, non fait).** Avec la voie c.2, la 56-1 compte sept
    modules (cinq, plus `kesh-report` et `kesh-api`). Trois voies :
    - (a) **découper** la 56-1 en 56-1a (serveur : `focusEntryId`, `offset` de la section, sa doc et ses tests) et 56-1b
      (écran), et **sortir la 56-4** (plan comptable, clôture, réévaluation, accueil, sans surlignage) dans un petit epic
      suivant, avec les « à discuter » retenus : l'epic reste à six stories ;
    - (b) découper la 56-1 et accepter une **septième story**, par dérogation à la borne de six ;
    - (c) garder la 56-1 entière, **par dérogation** à la règle de splitting : la partie serveur est petite (un paramètre,
      un champ, une requête de position) et sans migration.
    *Recommandation* : (a). La fiche 56-1 sépare déjà la partie serveur (AC-S1 à AC-S5), pour que le découpage soit
    mécanique. Rien n'est découpé avant votre réponse.
16. **Q16 — La 56-4 à six modules** (2026-11-28) : l'icône et la garde des réglages (S1 dans `lib/features/settings`, S5
    à S7 dans `routes/(app)/settings`) y ajoutent deux modules. *Recommandation* : l'accepter, comme la 56-3 (les deux
    modules sont ceux des *Réglages*, et la story n'y pose que l'icône et la garde). *Sinon* : S1 et S5 à S7 sortent de
    l'epic vers une issue.
17. **Q17 — La 56-5 à six modules** (2026-11-28) : Q1 demande la période du rapport, que seule la page des Rapports
    connaît ; la 56-5 touche donc `routes/(app)/reports`. *Recommandation* : l'accepter (la page ne fait que passer la
    période à la vue). *Sinon* : Q1 sort de l'epic vers une issue, et la 56-5 revient à cinq modules.
18. **Q18 — La déconnexion volontaire n'est pas retenue par la garde** (effet de bord de « jamais de blocage d'une
    déconnexion forcée », D12) : la laisser ainsi (*défaut*), ou retenir la déconnexion du menu quand une saisie est
    modifiée ? Le second demanderait de toucher le layout.
19. **Q19 — Les issues anciennes peu coûteuses** : l'agent de l'epic n'a pas `gh` pour les relever ; le mainteneur ou son
    agent en propose-t-il quelques-unes des modules touchés (règle du 2026-11-26), dans la limite des six stories ?

## Historique de la validation

- **P1, 2026-11-26** : fichier d'epic (Opus) 0/2/9/7. Fiches : 56-1 (Opus) 0/0/5/8, 56-2 (Opus) 0/3/6/10, 56-3 (Sonnet)
  0/0/3/7, 56-4 (Sonnet) 0/1/6/5, 56-5 (Sonnet) 0/0/4/5, 56-6 (Sonnet) 0/0/4/5. Journaux : `kesh-gate-logs/s56-kickoff/`.
  - **Remédiation transverse**, versée aux décisions D1 à D9 récrites :
    - `AccountLink` gagne `label`, `linkClass` et `at`, la période étant résolue par un cache des exercices (D1, D3) ;
    - le module de *Retour* passe sur une table URL → position, qui résiste au `replaceState` et ignore le démarrage ;
    - pas de recentrage au `popstate` (D4, D5) ;
    - la date de valeur pour un règlement (D3) ;
    - `#id` lié partout (D3) ;
    - la coupe sur un marqueur, sans clé neuve (D7) ;
    - les clés dans l'espace de leur feature (D9) ;
    - le grand livre filtré seul (D2, D4).
  - Q5 est tranchée en partie. Q10 est ajoutée.
  - L'inventaire est corrigé : liens attribués à tort à la 56-5, renvois D6 et D7, onze fonctions de libellé, lignes.
- **P2, 2026-11-26** : fichier d'epic (Sonnet) 0/1/4/7. Fiches : 56-1 (Sonnet) 0/0/2/9, 56-2 (Sonnet) 0/1/2/6, 56-3 (Opus)
  0/0/4/8, 56-4 (Opus) 0/0/4/7, 56-5 (Opus) 0/0/2/6, 56-6 (Haiku, ciblée) 0/0/1/5.
  - Remédiation :
    - le *Retour* est lu dans `afterNavigate`, `beforeNavigate` n'étant pas appelé pendant une navigation ;
    - le comptage des modules devient la décision D10 ;
    - la période passe dans `link-period.ts` ;
    - le recentrage passe par un helper partagé ;
    - `EntryLink` devient partagé, sans clé neuve ;
    - `children` est ajouté à `AccountLink`.
  - La 56-6 se clôt en P3 ciblée (Sonnet), 0/0/0/3.
- **P3, 2026-11-26** : fichier d'epic (Opus) 0/1/1/9. Fiches : 56-1 (Opus) 0/1/1/7, 56-2 (Opus) 0/0/3/9, 56-3 (Sonnet)
  0/0/1/10, 56-4 (Sonnet) 0/0/2/8, 56-5 (Sonnet) 0/0/1/7.
  - Remédiation :
    - le type d'arrivée est lu au moment d'`applyUrl`, l'effet tournant avant `afterNavigate` (par `navigating.current`,
      corrigé en P4 en `navigating.type`, l'API publique) ;
    - le module de *Retour* devient un automate à trois états, avec une formule de hauteur juste ;
    - le cache dure 60 secondes, avec une seule relecture ;
    - `label` et `children` sont exclusifs, le repli se faisant sans `<a>` ;
    - le `snapshot` couvre les bascules des comptes bancaires ;
    - la garde de la 56-5 compare sans numéros de ligne.
- **P4, 2026-11-26** : fichier d'epic (Sonnet) 0/0/2/10. Fiches : 56-1 (Sonnet) 0/0/2/7, 56-2 (Sonnet) 0/0/3/5, 56-3
  (Opus, ciblée) 0/0/1/5, 56-4 (Opus, ciblée) 0/0/1/6, 56-5 (Opus, ciblée) 0/1/4/4.
  - Remédiation :
    - `navigating.type`, l'API publique, lu sous `untrack` ;
    - mémoire de `claim` par instance et par navigation ;
    - arrivée en attente consommée par la vue ;
    - automate du *Retour* sans repli sur `from.url`, avec nettoyage à toute sortie de l'attente ;
    - numéro de séquence des comptes bancaires ;
    - analyseur partagé dans `lib/shared`.
  - Signal de splitting de la 56-1 déclaré (Q12).
- **P5, 2026-11-26** : fichier d'epic (Opus) 0/0/1/7. Fiches : 56-1 (Opus) 0/0/2/7, 56-2 (Opus) 0/0/1/8, 56-3 (Sonnet,
  ciblée) 0/0/0/2, 56-4 (Sonnet, ciblée) 0/0/0/4, 56-5 (Sonnet, ciblée) 0/1/1/5.
  - Les 56-3 et 56-4 sont **validées**.
  - Remédiation par **retrait** du mécanisme de recentrage par type de navigation, signal de splitting élargi (Q12).
  - Automate du *Retour* : départ avant transition, URL gardée en attente, `x` gardé, priorité de `data-scroll-target`.
- **P6, 2026-11-26** : fichier d'epic (Sonnet) 0/0/0/6 ; 56-1 (Sonnet) 0/0/1/8 ; 56-2 (Sonnet) 0/0/0/7 ; 56-5 (Opus)
  0/0/3/5.
  - **Fichier d'epic et 56-2 validés.**
  - 56-1 et 56-5 : **retraits** sans remédiation, l'orchestrateur ne remédiant plus dès la sixième passe. L'AC-8 de la
    56-1 ne prétend plus constater la priorité, et la 56-5 perd son amenée à l'écran. Passe P7 ciblée sur ces retraits.
  - Les LOW vont au T0 des fiches.
- **P7, 2026-11-26** : 56-1 (Opus, ciblée) 0/0/0/3 ; 56-5 (Sonnet, ciblée) 0/0/0/4.
  - **Toutes les fiches sont validées** : 56-1 en P7, 56-2 en P6, 56-3 et 56-4 en P5, 56-5 en P7, 56-6 en P3. Le fichier
    d'epic est validé en P6.
  - Les LOW restants se reprennent au T0 de chaque fiche, ligne lue citée.
  - Les stories passent `ready-for-dev`, la 56-5 restant sous réserve de Q1.
- **Décisions de l'utilisateur et avis UX du 2026-11-26 au soir**, versées sans passe de remédiation : D1 (classe),
  D2 (amendée), D4 récrite, D11 à D13, § *Le surlignage et le serveur*, *Taille*, *Stories*, *Gates*, *Fichiers
  communs*, Q1, Q2, Q3, Q12 à Q15 ; fiches 56-1 (partie serveur, fenêtre, estompage), 56-3 et 56-4 (garde), 56-5 (vue
  toujours, *Retour* depuis la pièce). Le fichier d'epic et les fiches 56-1, 56-2, 56-5 étant au-delà de la sixième
  passe, et les 56-3 et 56-4 y arrivant, une **passe ciblée** les relit, sans remédiation : ses points au-dessus de LOW
  vont au **T0** (journal `kesh-gate-logs/s55-56-decisions/`).
  - **Passe ciblée** (Sonnet, `kesh-gate-logs/s55-56-decisions/epic-56-decisions-validation.md`) : fichier d'epic 0/0/0/2, 56-1 0/0/6/3, 56-2 0/0/0/0, 56-3 0/0/0/1, 56-4
    0/0/0/0, 56-5 0/0/1/1, 56-6 0/0/0/1 ; total 0/0/7/8. Aucune remédiation : 56-1 R-3 à R-8, 56-5 R-3, au T0. Le DC-6
    touche aussi D2 de ce fichier (« *Générer* retire le surlignage ») : repris au T0 de la 56-1 (R-7).
- **Décisions du mainteneur du 2026-11-28**, versées le même jour (§ *Décisions du mainteneur du 2026-11-28*, D12
  récrite, D14 neuve, tableaux, *Stories*, *Fichiers communs*, Q retirées, Q16) et dans les fiches 56-2 à 56-5 ; une
  **passe de validation ciblée** relit ce seul versement (journal `kesh-gate-logs/s56-dev2/validation-decisions/`).
  - **P1 ciblée** (Opus) 0/1/3/8, remédiée : V-1 (Q1 sans période : la page la passe, 56-5 à six modules, Q17), V-2
    (garde sur toute la page `/settings`), V-3 (logique de la pièce dans la vue, D4 et R-2), V-4 (`testId` de Q1), et les
    LOW V-5, V-7, V-8, V-9, V-11, V-12 ; V-6 au mainteneur (Q18) ; V-10 laissé (Q4 reste listée « non soumis », comme
    demandé).
  - **P2 ciblée** (Sonnet) 0/0/3/3, remédiée : W-1 (chemin de `accept_one_rule`), W-2 (six modules de la 56-5 propagés,
    fichiers communs), W-3 (sept hôtes de garde de `/settings`), W-4 à W-6.
  - **P3 ciblée** (Opus) 0/0/1/5, remédiée : X-1 (fichiers des gardes nommés), X-2 à X-6 (X-2 et X-6 achevés en P4).
  - **P4 ciblée** (Sonnet) 0/0/1/3, remédiée : V-1 (`unlockThrough` dans la garde du verrou), V-2 à V-4.
  - **P5 ciblée** (Opus) 0/0/0/3 — **validation du versement terminée**. Tendance : P1 Opus 0/1/3/8 → P2 Sonnet 0/0/3/3 →
    P3 Opus 0/0/1/5 → P4 Sonnet 0/0/1/3 → P5 Opus 0/0/0/3. Les trois LOW vont au **T0** des fiches : 56-5 (lignes de
    `fiscalYearChanged` `:459-462` et `:733` à `ec93c63a2`), 56-4 (deux cas Vitest pour le verrou, mutation « `unlockThrough`
    retiré » ; la pose lève la garde de ce seul champ).

## Suivis possibles

- **Performance (LOW 3 de la revue du code d'intégration du mainteneur, PR #1814, 2026-12-01)** : la recherche de
  l'écriture ciblée (`focusEntryId`) parcourt tout le compte, et l'écran accumule les lignes chargées par « Charger les
  250 précédentes / suivantes ». Relevé sans correction ni issue pour l'instant ; à reprendre si une mesure sur des
  livres réels le justifie. Les deux autres LOW de cette
  revue, de documentation, sont corrigés dans la branche (guide de l'API et manuel utilisateur).

## Annexe — l'inventaire complet

Reporté de `kesh-gate-logs/s56-kickoff/inventaire-comptes.md` (relevé du 2026-11-26, `origin/main` à `fbfa64a27` ; Wise `[wise]` sur `pr/39-wise-v2` à `0f02999bf`). Chemins relatifs à `frontend/src/`.

### A. Les comptes affichés

#### Écritures — `/journal-entries`, `/journal-entries/[id]`, `/journal-entries/conversion`

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| E1 | `/journal-entries` | `routes/(app)/journal-entries/+page.svelte:284-287` (`accountFilterLabel`), rendu `:561-564` (`Select.Trigger`) | « 1020 — Banque » dans le déclencheur du filtre « Compte » | filtre (champ) | non | tous | à discuter | Une icône à côté du filtre ouvrirait le grand livre du compte filtré, sur `dateFrom` à `dateTo` (`:87-88`), ou sur l'exercice courant si les dates sont vides. La page ne charge pas les exercices. |
| E2 | `/journal-entries` | `+page.svelte:569-571` (`Select.Item`) | `{a.number} — {a.name}` | options | non | tous | pas de lien | Options d'un sélecteur. |
| E3 | `/journal-entries/[id]` | `routes/(app)/journal-entries/[id]/+page.svelte:226-229` (`accountLabel`), rendu `:661` | « numéro — nom » dans la cellule « Compte » de chaque ligne, ou `#id` si les comptes n'ont pas chargé | **lecture** | **oui** : l'écriture affichée, `entry.id`, et ses lignes `line.id`, `line.accountId` (boucle `:657`) | tous (`canWrite` `:290-292` ne masque que les actions) | **lien, avec surlignage** | Période : l'exercice de l'écriture (`entry.fiscalYearId`, dont les bornes sont dans `fiscalYears` `:73`, lu à l'ouverture). Dans le repli `#id`, l'identifiant est connu et le lien reste possible. |
| E4 | `/journal-entries` (création), `/journal-entries/[id]` (modification) | `lib/features/journal-entries/JournalEntryForm.svelte:885-891`, puis `AccountAutocomplete.svelte:174-176` (`labelOf`) et `:509-512` (champ) | « numéro — nom » dans le champ de chaque ligne | édition | non (écriture en cours) | Comptable+ | pas de lien | Saisie. Une icône à côté, en modification, est possible mais n'est pas proposée. |
| E5 | toute page qui monte l'autocomplete | `AccountAutocomplete.svelte:613-627` (numéro `:624`, nom `:625`) | les propositions | édition | non | selon la page | pas de lien | Propositions d'une saisie. |
| E6 | formulaire d'écriture | `JournalEntryForm.svelte:1167-1173` (`journal-entries-fx-difference-mixed`) | numéro seul (`differencePlan.holderNumber`) | note pendant la saisie | non | Comptable+ | pas de lien | Texte Fluent. `fx-lines.ts:415-426` ne transmet pas l'identifiant. |
| E7 | idem | `JournalEntryForm.svelte:1177-1182` (`…-invalid-own`) | numéro seul | refus | non | Comptable+ | pas de lien | Refus, sans identifiant. |
| E8 | idem | `JournalEntryForm.svelte:1187-1192` (`…-missing`) | numéro seul | refus | non | Comptable+ | pas de lien | idem |
| E9 | assistant de TVA du formulaire (`JournalEntryForm.svelte:839`) | `lib/features/journal-entries/VatPurchaseAssistant.svelte:280-286` (charge), `:355-361` (contrepartie) | deux autocompletes | édition | non | Comptable+ | pas de lien | Formulaire. |
| E10 | `/journal-entries/conversion` | `lib/features/journal-entries/ConversionAssistant.svelte:326-333` (colonnes), `:397-404` (frais) | autocompletes | édition | non | Comptable+ (accès par `canEnterEntries`, `journal-entries/+page.svelte:393-398`) | pas de lien | Formulaire. |
| E11 | `/journal-entries/conversion` | `ConversionAssistant.svelte:193-196` (`accountLabel`, `${a.number} ${a.name}`), rendu `:458` | aperçu des deux écritures prévues | aperçu dans un formulaire | non (les écritures ne sont pas encore passées) | Comptable+ | à discuter | Un lien quitterait la page et perdrait la saisie. Seul un nouvel onglet l'éviterait. Il n'y a rien à surligner. |
| E12 | `/journal-entries/conversion` | `ConversionAssistant.svelte:221-225` (`…-blocked-pair-own`) | numéro seul (`plan.holderNumber`) | refus | non | Comptable+ | pas de lien | Fluent. `conversion.ts:94-101` ne garde que le numéro. |
| E13 | idem | `ConversionAssistant.svelte:474-479` (`…-difference-own`) | numéro seul | information | non | Comptable+ | pas de lien | idem |

**La liste des écritures n'affiche aucun compte.** Elle n'affiche que le numéro, la date, le libellé et les montants
(`journal-entries/+page.svelte:640-675`), bien que chaque écriture porte ses `lines[]` avec leur `accountId`. Hormis le
filtre E1, il n'y a donc rien à lier dans cette liste. Le numéro d'écriture est traité en B, plus bas.

#### Soldes d'ouverture et assistant de démarrage — `/settings/opening-balances`, `/onboarding`

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| O1 | `/settings/opening-balances` | `routes/(app)/settings/opening-balances/+page.svelte:722-729` (`opening-balances-complete-intro`) | numéro et nom du compte de report, dans une phrase | aide d'un formulaire | non | Comptable+ | à discuter | Fluent. L'identifiant est connu (`status.retainedEarningsAccount.id`). Période : l'exercice d'ouverture. Il faudrait sortir le compte du message. |
| O2 | idem | `+page.svelte:765-769` (numéro `:767`, nom `:768`) | chaque ligne du complément | libellé d'une ligne de saisie | non | Comptable+ | pas de lien | Grille de saisie. Le compte n'a jamais été mouvementé (`opening-balances.types.ts:57`) : son grand livre est vide. |
| O3 | idem | `+page.svelte:557`, `:562` (`fxAmountCells`), `:783`, `:797`, `:952`, `:966` | numéro et nom dans des `aria-label` | édition | non | Comptable+ | pas de lien | Nomment des champs. |
| O4 | idem | `+page.svelte:839-850` (`…-counterpart-credit` / `-debit`) | « Contrepartie : 2970 » | information pendant la saisie | non | Comptable+ | à discuter | Fluent, dans un formulaire. L'identifiant est connu. |
| O5 | idem | `+page.svelte:926-930`, badge de rôle `:931-938` | numéro, nom et rôle de chaque ligne de la grille | libellé d'une ligne de saisie | non | Comptable+ | pas de lien | La grille ne s'affiche que sur une société vierge (`canEnter`, `opening-balances.types.ts:78`). |
| O6 | idem | `+page.svelte:1080-1084` (`…-retained-not-postable`), `:1086-1090` (`…-no-retained-earnings`) | numéro et nom du compte de report, dans un avertissement | avertissement | non | Comptable+ | pas de lien | Le grand livre est vide, et le geste attendu se fait au plan comptable. |
| N1 | `/onboarding` | `routes/onboarding/+page.svelte:836-838` | `<option>` « Compte comptable lié » | formulaire | non | l'utilisateur qui configure | pas de lien | Option. |

#### Accueil — `/`

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| H1 | `/` | `lib/features/homepage/ExpensePieCard.svelte:202` (lien construit `:63-65`, `ledgerHref`) | numéro et nom d'un poste de charge, **déjà un lien** | lecture | non | tous | lien (passer à `AccountLink`) | Le lien existe déjà. Période : l'exercice du résumé (`summary.fiscalYear`). L'E2E de l'accueil vérifie l'URL à l'ordre près (`homepage-charts.spec.ts:129,142,233`). |
| H2 | `/` | `ExpensePieCard.svelte:126-137` (`data-href` des parts, `<title>`), `:102`, `:113` (`<desc>`) | nom seul, dans le texte accessible du graphique | lecture | non | tous | pas de lien | Les parts sont déjà cliquables (`data-href`). |

#### Exercices — `/settings/fiscal-years` (dialogues « Préparer la clôture » et réévaluation)

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| X1 | `/settings/fiscal-years` | `lib/features/fiscal-years/FiscalYearChecks.svelte:360-364`, puis `closing-checks-labels.ts:95-120` (`notRevaluedText`, `${a.number} ${a.name}`) | « 1020 Banque USD : écart de … » (contrôle K9) | lecture, dans un dialogue | non | tous (le bouton `settings/fiscal-years/+page.svelte:503-512` n'a pas de garde) | lien | L'identifiant est connu (`a.accountId`). Période : l'exercice contrôlé (`checks.startDate`, `checks.endDate`). Le compte est au début d'une phrase Fluent, qu'il faut découper. Le lien ferme le dialogue (voir D6). |
| X2 | idem | `RevaluationPanel.svelte:342-345` | numéro et nom dans l'`aria-label` d'une case à cocher | édition | non | Comptable+ | pas de lien | Accessibilité. |
| X3 | idem | `RevaluationPanel.svelte:355-361` | numéro et nom, **déjà un lien** `ledgerHref(line.accountId, preview.startDate, preview.endDate)` | lecture | à discuter : `line.previousEntryIds` (`:390`) donne les réévaluations déjà passées | Comptable+ (`canMutate`) | lien (passer à `AccountLink`) | Le lien existe. Période : l'exercice réévalué. Surligner les réévaluations passées : question Q4. |
| X4 | idem | `RevaluationPanel.svelte:408-418` (`fiscal-years-revaluation-counterpart`) | « Contrepartie : 6950 … (origine) » | aperçu | non (l'écriture prévue n'est pas passée) | Comptable+ | à discuter | Fluent. L'identifiant est connu (`line.counterpartAccountId`). |

#### Réglages — `/settings` (devises), `/settings/invoicing` (facturation et comptes de TVA désignés)

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| S1 | `/settings` | `lib/features/settings/CurrencySettingsSection.svelte:122-125` (`accountOptionLabel`), sélecteurs `:237-247` (gains), `:260-270` (pertes), `:283-293` (conversion) | « numéro — nom », et « (archivé) » le cas échéant | édition pour l'Admin, lecture (sélecteur désactivé, `editable` `:106`) pour les autres | non | tous, modifiable par l'Admin | à discuter | Pas de lien dans une option. Une icône à côté servirait, surtout à qui ne peut que lire. Période : l'exercice courant. |
| S2 | `/settings/invoicing` | `routes/(app)/settings/invoicing/+page.svelte:560-562` (`accountOptionLabel` `:172-180`) | compte de créances clients | édition | non | Admin (`adminOnly`, refus `{#if !isAdmin}` `:407`) | pas de lien | Réglage. |
| S3 | idem | `:576-578` | compte de créanciers | édition | non | Admin | pas de lien | Réglage. |
| S4 | idem | `:591-593` | compte de produit par défaut | édition | non | Admin | pas de lien | Réglage. |
| S5 | idem | `:630-632` | **compte de TVA due** | édition | non | Admin | à discuter (icône) | Utile pour contrôler le solde, mais c'est un champ. L'Epic 55 lie déjà ce compte depuis le décompte TVA (55-2, AC-6). |
| S6 | idem | `:645-647` | **compte d'impôt préalable** | édition | non | Admin | à discuter (icône) | idem |
| S7 | idem | `:660-662` | **compte de décompte de TVA** | édition | non | Admin | à discuter (icône) | idem. L'Epic 55 ne le lie pas (55-2, V7-5). |
| S8 | idem | `:711-713` | compte des différences d'arrondi | édition | non | Admin | pas de lien | Réglage. |
| S9 | idem | `:739-742` (`writeOffFields` `:184-203`) | comptes d'escompte, de frais bancaires et de pertes sur créances | édition | non | Admin | pas de lien | Réglage. |

#### Factures client, avoirs, factures fournisseur, catalogue

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| F1 | `/invoices/[id]` | `routes/(app)/invoices/[id]/+page.svelte:1407-1409` (`invoice-line-revenue-account`, `revenueAccountCell` `:325-332`, puis `invoiceRevenueAccountLabel`, `lib/features/accounts/account-label.ts:17-20,32-48`) | compte de produit de chaque ligne : « 3200 — Honoraires », `#id`, « — » sur une ligne à `null` hors brouillon, « … (défaut) » sur un brouillon | **lecture** | **oui, hors brouillon** : l'écriture de la facture, `invoice.journalEntryId`. Elle est datée de la facture (`invoice.date`, `crates/kesh-db/src/repositories/invoices.rs:2560`). Compte : `l.revenueAccountId`. | tous | **lien, avec surlignage hors brouillon** | Période : l'exercice de `invoice.date`. Brouillon : lien sans surlignage (le compte par défaut). « — » : pas de lien. |
| F2 | `/credit-notes/[id]` | `routes/(app)/credit-notes/[id]/+page.svelte:198-200` (`revenueAccountCell` `:82-84`, `creditNoteRevenueAccountLabel`, `account-label.ts:62-68`) | compte de produit extourné de chaque ligne | **lecture** | **oui** : `creditNote.journalEntryId`, datée de `creditNote.date` (`credit_notes.rs:760`) | tous | **lien, avec surlignage** | Période : l'exercice de `creditNote.date`. |
| F3 | `/invoices/[id]` (règlements) | `lib/features/invoices/InvoiceSettlements.svelte:101-106`, puis `lib/shared/utils/settlement-cancel-blocked.ts:57-63` | « … réactivez-le … (1020) » : le numéro du compte archivé, dans une phrase | lecture (refus anticipé) | oui en principe (`s.journalEntryId`, `s.settledOn`) | tous (texte) | à discuter | Le DTO ne porte que le numéro, sans `accountId`. Le geste attendu est de réactiver le compte au plan comptable, non d'ouvrir le grand livre. |
| F4 | `/supplier-invoices/[id]` (règlement) | `routes/(app)/supplier-invoices/[id]/+page.svelte:1249-1255` | numéro du compte archivé (`settlementCancelBlockedLabel`) | lecture (refus anticipé) | oui en principe (`settlementJournalEntryId`, `paidAt`) | tous | à discuter | Même motif que F3. |
| F5 | `/supplier-invoices/[id]` (annulation) | `+page.svelte:1298-1301`, puis `lib/features/supplier-invoices/invoice-cancel.ts:68-74` | numéro du compte archivé de l'écriture d'achat | lecture (refus anticipé) | oui en principe (`purchaseJournalEntryId`, `invoiceDate`) | tous | à discuter | Même motif que F3. |
| F6 | `/invoices/[id]`, `/invoices/due-dates` (dialogue *Régler*) | `lib/features/invoices/SettleInvoiceDialog.svelte:317-319` | `<option>` des comptes de contrepartie | édition | non | Comptable+ sur la fiche (`canManage`) ; sur l'échéancier, aucune garde de rôle à l'écran (`due-dates/+page.svelte:615-620`) | pas de lien | Formulaire. (La garde absente de l'échéancier est signalée hors périmètre : issue proposée.) |
| F7 | `/supplier-invoices/[id]` (*Payer*) | `+page.svelte:1195-1197` (`{a.number} {a.name}`, sans tiret) | `<option>` | édition | non | ⚠️ aucune garde `canManage` (`:1155`, seulement `status === 'open'`) | pas de lien | Formulaire. (Garde et format du libellé signalés hors périmètre.) |
| F8 | `/supplier-invoices/new`, `/[id]/edit` | `lib/features/supplier-invoices/SupplierInvoiceForm.svelte:1108-1117` | `<option>` du compte de charge | édition | non | Comptable+ | pas de lien | Formulaire. |
| F9 | `/invoices/new`, `/[id]/edit` | `lib/components/invoices/InvoiceForm.svelte:315-320` (placeholder `invoice-line-revenue-account-default`), passé `:1099` | compte de produit par défaut, en placeholder | édition | non | — | pas de lien | Placeholder. |
| F10 | idem | `InvoiceForm.svelte:1091-1102` (`AccountAutocomplete`) | compte de produit de la ligne | édition | non | — | pas de lien | Saisie. |
| F11 | `/products` | `routes/(app)/products/+page.svelte:770-779` (`AccountAutocomplete`) | compte de produit de l'article | édition | non | — | pas de lien | Formulaire. La liste (`:623-627`) n'affiche pas le compte. |

**Ce qui n'est pas affiché** :
- La vue d'une facture fournisseur **ne montre pas le compte de charge** de ses lignes. Le tableau
  (`supplier-invoices/[id]/+page.svelte:1118-1152`) montre la description, la quantité, le prix HT, la TVA et le total,
  alors que `expenseAccountId` est dans le DTO et appartient à l'écriture d'achat. Le lien supposerait d'abord d'ajouter
  cet affichage (question Q3).
- Aucune vue de facture ne montre le nom du client ou du fournisseur (le DTO ne porte que `contactId`).

#### Plan comptable — `/accounts`

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| P1 | `/accounts` | `routes/(app)/accounts/+page.svelte:589-590` | numéro et nom de chaque ligne de l'arbre | **lecture** (liste) | non | tous (actions réservées à `canModify`, `:541-544`) | **lien** | L'endroit le plus naturel pour ouvrir un grand livre. Période : l'exercice courant. La page ne charge pas les exercices. |
| P2 | `/accounts` (dialogues) | `+page.svelte:210` (options), rendues `:695-701` et `:804-812` | compte parent dans un `Select` | édition | non | Comptable+ | pas de lien | Sélecteur. |
| P3 | idem | `:761`, `:767` | « Modifier le compte {number} », numéro dans un champ désactivé | édition | non | Comptable+ | pas de lien | Dialogue de saisie. |
| P4 | idem | `:862-863` | « Changer le type du compte {number} ? » | confirmation | non | Comptable+ | pas de lien | Confirmation pendant une modification. |
| P5 | idem | `:906` | « Archiver le compte {number} ? » | confirmation | non | Comptable+ | à discuter | Avant d'archiver, voir les mouvements peut servir. Aucune saisie ne serait perdue, mais le dialogue se fermerait. |
| P6 | idem | `:274`, `:353-354`, `:469`, `:500` | notifications « Compte {number} créé / modifié / archivé / réactivé » | message | non | Comptable+ | pas de lien | Éphémère. |
| P7 | idem | `:635`, `:638`, `:648` | numéro dans les `aria-label` | accessibilité | non | Comptable+ | pas de lien | — |
| P8 | `/accounts` (création, modification) | `lib/features/accounts/AccountCurrencyFields.svelte:76-79` (`accountName`), rendu `:137` | comptes de gain et de perte de change de la société, « par défaut » | lecture dans un formulaire | non | Comptable+ | à discuter | Le lien quitterait le dialogue et perdrait la saisie : nouvel onglet, ou pas de lien. |
| P9 | idem | `AccountCurrencyFields.svelte:165`, `:187` | `<option>` | édition | non | Comptable+ | pas de lien | Sélecteur. |

#### Comptes bancaires et comptes de prestataires (frais, transit, versement) — `/bank-accounts`

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| B1 | `/bank-accounts` | `routes/(app)/bank-accounts/+page.svelte:354-361` (`accountLabel` ; « Non configuré » si `null`), rendu `:1434-1436` ; `[wise]` `:355-361`, `:1470` | colonne « Compte comptable lié » de chaque compte bancaire, PayPal, Stripe et Wise compris, à côté du nom et de l'IBAN | **lecture** (tableau) | non | tous (aucune garde) | **lien** | Le grand livre du compte de banque est le contrôle naturel du solde affiché (`:1428-1430`). Période : l'exercice courant. |
| B2 | idem | `+page.svelte:1132` ; `[wise]` `:1162` | `<option>` compte de frais PayPal ou Stripe | édition | non | tous | pas de lien | Sélecteur. Les comptes de transit et de versement passent par B3. |
| B3 | idem | `:1305` (création), `:1583` (modification en ligne) ; `[wise]` `:1335`, `:1618` | `<option>` « Compte comptable lié » ou « Compte de dette lié » | édition | non | tous | pas de lien | Sélecteur. |
| B4 | idem | `lib/features/bank-accounts/BankAccountJournalLinkForm.svelte:159-161` | `<option>` | édition | non | tous | pas de lien | Sélecteur. |

Les comptes de prestataires n'ont pas d'autre affichage de compte du plan : `providerSummaryLine`
(`lib/features/bank-accounts/provider.ts:157-169`) montre le libellé du compte chez le prestataire et la devise.

#### Réconciliation, règles d'affectation, dialogue d'annulation de rapprochement

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| R1 | `/reconciliation` | `lib/features/reconciliation/ReconciliationProposals.svelte:797-800` | « {règle} → {counterpartyAccountName ?? #id} » (le nom seul, venu du serveur) | lecture (proposition) | non (pas encore comptabilisée) | tous | à discuter | Voir les imputations précédentes du compte est utile. Période : l'exercice de `p.transaction.bookingDate`. Le numéro n'est pas dans le DTO. |
| R2 | `/reconciliation` (*Écriture manuelle*) | `ManualMatchModal.svelte:188-193` | autocomplete de la contrepartie | édition | non | tous à l'affichage | pas de lien | Saisie dans une modale, qu'un lien démonterait avec la saisie. |
| R3 | `/reconciliation` (*Éclater*) | `TransactionSplitModal.svelte:402-407` | compte de chaque ligne | édition | non | idem | pas de lien | idem |
| R4 | `/reconciliation` (*Régler plusieurs factures*) | `GroupSettlementModal.svelte:957-962` | compte de l'écart | édition | non | idem | pas de lien | idem |
| R5 | idem, après l'envoi | `GroupSettlementModal.svelte:599-604` (`accountLabel`), `:617-626` | notification « Écart réellement passé : … (compte …) » | message | oui en principe, mais la notification n'en reçoit pas l'identifiant | idem | pas de lien | Éphémère. |
| R6 | `/reconciliation` (refus) | `failed-proposal-label.ts:274-281`, `:650-657` (`rejectedAccountNumbers` `:106-117`) | « Compte non imputable : 1020, 1021 » (numéros seuls) | refus | non | idem | pas de lien | Refus. Les identifiants existent dans `details.rejected[].accountId`, mais ils ne sont pas lus. |
| R7 | `/bank-import/[id]`, `/invoices/[id]` (dialogue *Annuler le rapprochement*) | `CancelReconciliationDialog.svelte:106-128`, rendu `:234-235` | « {écart}, passé au compte {numéro nom}, sera contre-passé » (`view.differenceAccount` `{id, number, name}`) | **lecture** (confirmation) | **oui** : l'écriture du règlement groupé, `view.matchedEntryId` | bouton réservé à Comptable+ (`bank-import/[id]/+page.svelte:38`) | **lien, avec surlignage** | C'est le saut « depuis une transaction ». Aucune saisie ne serait perdue ; le dialogue se ferme et n'est pas rouvert au Retour (D6). Période : l'exercice de l'écriture, qui est datée de la **date de valeur** et non de `view.bookingDate` (D3) : le dialogue lit l'écriture `view.matchedEntryId`. |
| R8 | idem | `reconciliation-cancel.ts:76-81` (`ACCOUNT_ARCHIVED`), `:172-180` ; rendu `CancelReconciliationDialog.svelte:220-221`, `:239-245` | « … (1020) », numéro du compte archivé | refus | non | idem | pas de lien | Numéro seul. |
| R9 | `/reconciliation/rules` | `rules/RulesList.svelte:27-31` (`accountLabel`), rendu `:181` ; `[wise]` `:181` | compte de contrepartie de chaque règle | **lecture** (liste) | non | tous | **lien** | Voir ce que la règle a imputé. Période : l'exercice courant. |
| R10 | idem (modale) | `rules/RuleFormModal.svelte:302` ; `[wise]` `:310` | `<option>` | édition | non | tous | pas de lien | Sélecteur. |

**L'import bancaire** (`/bank-import`, `/bank-import/[id]`, `/bank-import/manual`, profils) n'affiche **aucun compte du
plan**, seulement des comptes bancaires. Une transaction rapprochée y a déjà un lien « Voir l'écriture »
(`bank-import/[id]/+page.svelte:188-195`). Voir B, plus bas.

#### Postes ouverts et lettrage — `/open-items`

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| L1 | `/open-items` | `lib/features/open-items/OpenItemsScreen.svelte:401-406` | `<option>` du compte choisi (archivé signalé) | filtre (l'URL suit) | non | tous | à discuter | Pas de lien dans l'option. Une icône à côté ouvrirait le grand livre jusqu'à `asOf`. L'Epic 55 a déjà le lien inverse : `openItemsHref`, `GeneralLedgerView.svelte:252`. |
| L2 | `/open-items` (panneau d'un groupe) | `LetteringGroupPanel.svelte:69-72` | `{g.accountNumber} {g.accountName}` | **lecture** | **oui** : la plus récente du groupe par défaut, ou toutes (Q10) ; `g.lines[].id`, `.entryId`, `.date` (`:95-98`) | tous (lettrage : `canWrite`) | **lien, avec surlignage** (une ou toutes les écritures du groupe, Q10) | `g.accountId` est connu (`OpenItemsScreen.svelte:478`). Période : l'exercice de l'écriture surlignée, la plus récente du groupe par défaut (Q10, D3). |

#### Pages de revue des prestataires — `/reconciliation/paypal`, `/reconciliation/stripe`, `[wise]` `/reconciliation/wise`

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| V1 | `/reconciliation/paypal` | `routes/(app)/reconciliation/paypal/+page.svelte:203-205` | `<option>` du compte de destination d'un retrait | édition | non | Comptable+ | pas de lien | Sélecteur. |
| V2 | idem | `lib/features/paypal/paypal-review.ts:98-101` (`accountName`), `:110-127` ; rendu `paypal/+page.svelte:209`, `lib/features/provider/ProviderReviewPage.svelte:500` | colonne « Ce qui sera fait » : « Écriture au compte de frais {n — nom} », « … contrepartie … », « Virement vers … » | lecture (proposition) | non (pas encore comptabilisée) | Comptable+ | à discuter | Le compte est dans une phrase Fluent, qu'il faudrait découper. Identifiants connus : `p.feeAccountId`, `p.counterpartyAccountId`. Période : l'exercice choisi (`selectedYear`, `ProviderReviewPage.svelte:181`). |
| V3 | `/reconciliation/stripe` | `lib/features/stripe/stripe-labels.ts:148-151`, `:158-161` ; rendu `stripe/+page.svelte:155`, `ProviderReviewPage.svelte:500` | « Écriture au compte de frais {…} » | lecture (proposition) | non | Comptable+ | à discuter | Comme V2. Le versement (`payoutAccountLabel`, `:144`, `:164`) nomme un compte bancaire. |
| V4 | `[wise]` `/reconciliation/wise` | `[wise]` `lib/features/wise/wise-labels.ts:376-380`, `:399-414`, par `accountNumberName` (`[wise]` `lib/features/provider/provider-labels.ts:177-180`) ; rendu `[wise]` `wise/+page.svelte:109-111`, `ProviderReviewPage.svelte:598` | « Écriture au compte de frais … », « Règle … → … », « Une écriture : … au compte … » | lecture (proposition) | non | Comptable+ | à discuter | Comme V2. Sur la branche Wise, les libellés de PayPal et de Stripe deviennent des alias d'`accountNumberName` : un seul helper pour les trois. |

#### Rapports, hors de l'Epic 55

| # | Route | Composant : ligne | Ce qui est affiché | Lecture / édition | Écriture à surligner | Rôle | Recommandation | Raison, période |
|---|---|---|---|---|---|---|---|---|
| Q1 | `/reports?tab=project-expenses` (dépenses par compte analytique) | `lib/features/reports/ProjectExpensesView.svelte:70` | « numéro — nom » **dans** le bouton qui déplie la ligne | lecture | les écritures dépliées (`row.entries[].entryId`, `:76-79`) sont connues | tous | à discuter | L'Epic 55 le laisse en texte, parce qu'un lien dans un bouton n'est pas du HTML valide (55-2, *Sites qui restent en texte*). Une icône à côté du bouton, sur la période du rapport, est possible. |

#### Page sans données

| # | Route | Composant : ligne | Ce qui est affiché | Recommandation |
|---|---|---|---|---|
| D1 | `/design-system` | `routes/design-system/+page.svelte:15-18`, `:108-109` | « 1000 Caisse », valeur fictive | pas de lien |

#### R. Ce que l'Epic 55 couvre déjà (non compté)

Fiche 55-2 (`AccountLink`, `ledgerHref`) et fiche 55-1a (URL des Rapports) :
- Bilan, aux trois blocs (`BalanceSheetView.svelte:145,184,239`) ;
- Balance (`TrialBalanceView.svelte:69`) ;
- Compte de résultat, en vue groupée (Epic 46, `GroupedReportRows.svelte`) et à plat (`IncomeStatementView.svelte:60,90`) ;
- Journaux (`JournalReportView.svelte:68`) ;
- Grand livre : titre de section quand il y en a plusieurs, contreparties (`GeneralLedgerView.svelte:220,289`) ;
- TVA : la ligne neuve des comptes désignés.

Restent en texte, pour l'Epic 55 : la ligne `group` de `GroupedReportRows`, `ProjectExpensesView.svelte:70` (repris en Q1)
et `MirrorOfNote` (Epic 47). Le sélecteur de compte du Grand livre (`routes/(app)/reports/+page.svelte:676`) est un champ.
**L'accueil (H1) et la réévaluation (X3)** sont les deux seuls liens existants hors des Rapports. L'Epic 55 garde leur
sortie à l'octet (55-2, D6).

### B. Autres liens possibles

Hors du périmètre de l'Epic 56, sauf les liens vers l'écriture que la story 56-5 propose (fichier
d'epic, question Q1). Le reste est à trier par l'utilisateur et le mainteneur. **La règle du bouton *Retour* vaut pour
tous ces liens.** Colonnes : endroit, ce qui est affiché, vue ou édition, destination, existence de la page de
destination, ligne à surligner à l'arrivée, recommandation.

#### B.1 Écriture (vers `/journal-entries/[id]`, page existante)

| # | Route | Composant : ligne | Ce qui est affiché | Vue / édition | Lien aujourd'hui | Ligne à surligner | Recommandation |
|---|---|---|---|---|---|---|---|
| BE1 | `/reports` *Journaux* | `lib/features/reports/JournalReportView.svelte:60` | `#{entry.entryNumber}` | lecture | non | non | **lien (56-5)** : `entry.entryId` est connu |
| BE2 | `/reports` *Grand livre* | `GeneralLedgerView.svelte:286` (`piece(s, l)`, `:151-155`) | numéro de pièce, préfixé de l'exercice si la période en traverse plusieurs | lecture | non | la ligne `l.lineId` dans l'écriture | **lien (56-5)** : `l.entryId` est connu |
| BE3 | `/reports` *dépenses par compte analytique* | `ProjectExpensesView.svelte:78-79` | « #n — date — libellé » des écritures dépliées | lecture | non | non | **lien (56-5)** |
| BE4 | `/journal-entries` | `routes/(app)/journal-entries/+page.svelte:644` | `entry.entryNumber` (le chevron `:663-670` est déjà un lien) | lecture | chevron seulement | non | **lien (56-5)** sur le numéro |
| BE5 | `/journal-entries` | `+page.svelte:647` | libellé | lecture | non | non | à discuter (doublon de BE4) |
| BE6 | `/journal-entries/[id]` | `[id]/+page.svelte:566-586` | « Contre-passe l'écriture n° … », **déjà un lien** | lecture | oui | non | garder ; ⚠️ le texte montre l'**identifiant** (`:570`, `:581`), non le numéro d'écriture : défaut à tracer (issue proposée) |
| BE7 | `/settings/fiscal-years` (réévaluation) | `RevaluationPanel.svelte:390-395`, `:455-456` | `#{entryId}`, **déjà des liens** | lecture | oui | non | garder ; l'identifiant s'affiche à la place du numéro (même défaut que BE6) |
| BE8 | `/settings/fiscal-years` (K6) | `FiscalYearChecks.svelte:280-286` | « N° … (exercice, date) », **déjà un lien** | lecture | oui | non | garder |
| BE9 | `/` | `lib/features/homepage/RecentEntriesCard.svelte:35-37` | écritures récentes, **déjà des liens** | lecture | oui | non | garder |
| BE10 | `/open-items` | `OpenItemsTable.svelte:120` | référence d'écriture, **déjà un lien** | lecture | oui | **la ligne `item.lineId`** | garder ; **surligner la ligne à l'arrivée (56-5)** |
| BE11 | `/open-items` | `LetteringGroupPanel.svelte:97-98` | référence (`entryRefLabel`), **déjà un lien** | lecture | oui | `l.id` | garder et surligner (56-5) |
| BE12 | `/open-items` | `ProposalsPanel.svelte:30-31` | référence de chaque côté, **déjà un lien** | lecture | oui | `l.lineId` | garder et surligner (56-5) |
| BE13 | `/bank-import/[id]` | `routes/(app)/bank-import/[id]/+page.svelte:188-195` | « Voir l'écriture », **déjà un lien** | lecture | oui | les lignes de la transaction (non transmises) | garder |
| BE14 | prestataires | `ProviderReviewPage.svelte:547-551`, `:603-611` ; `[wise]` `:648-652`, `:708-715` ; `stripe/+page.svelte:162-163` ; `[wise]` `wise/+page.svelte:117-121` | « n° … » d'un écart, « Écriture déjà passée », « Écriture du versement », « Voir l'écriture », **déjà des liens** | lecture | oui | non | garder |
| BE15 | prestataires (proposition `link_entry`) | `paypal-review.ts:106-109` ; `stripe-labels.ts:137-140` ; `[wise]` `wise-labels.ts:393-398` | « Rattachée à l'écriture n° … » (texte) | lecture | non | non | **lien** (epic ultérieur) : `p.journalEntryId` est dans la proposition ; la phrase est à découper |
| BE16 | `[wise]` `/reconciliation/wise` (`ambiguous_link`) | `[wise]` `wise-labels.ts:480-485` | « n° 12, 15 » | lecture | non | non | à discuter (numéros joints dans une phrase) |
| BE17 | `/reconciliation` | `ReconciliationProposals.svelte:719`, `:906` (`alreadyBookedWarning`) | « déjà comptabilisée », sans identifiant d'écriture | lecture | non | non | à discuter (le DTO ne porte pas les identifiants) |
| BE18 | `/reconciliation` (*Rattacher*) | `LinkSettlementModal.svelte:357-360` | numéro, date, journal, libellé de l'écriture candidate | choix dans une modale | non | non | à discuter (nouvel onglet : la modale se fermerait) |
| BE19 | `/settings/opening-balances` | `+page.svelte:688-707` (« Ouvrir le journal »), `:411`, `:456` (notifications) | **déjà des boutons-liens** vers `/journal-entries` | lecture | oui (la liste) | non | à discuter : viser l'écriture d'ouverture, dont l'identifiant n'est pas dans `OpeningBalancesStatus` |
| BE20 | `/audit-log` | `routes/(app)/audit-log/+page.svelte:386-387` | type d'entité et `entityId` | lecture | non | non | lien pour les types qui ont une fiche (écriture, facture, facture fournisseur, avoir, lot de paiement, import) |

#### B.2 Facture client et avoir (vers `/invoices/[id]`, `/credit-notes/[id]`, pages existantes)

| # | Route | Composant : ligne | Ce qui est affiché | Vue / édition | Lien aujourd'hui | Ligne à surligner | Recommandation |
|---|---|---|---|---|---|---|---|
| BF1 | `/invoices/[id]` | `+page.svelte:1160-1167` ; `InvoiceSettlements.svelte:83-85` | « Voir l'écriture comptable », « Voir l'écriture » d'un règlement | lecture | **oui**, vers `/journal-entries/{id}` | non | garder |
| BF2 | `/credit-notes/[id]` | `+page.svelte:133-138`, `:142` | « Voir l'écriture comptable », « Voir la facture annulée » | lecture | **oui** | non | garder (le numéro de la facture n'est pas dans le DTO) |
| BF3 | `/invoices` | `routes/(app)/invoices/+page.svelte:422` (texte), `:435` (bouton icône) | numéro de la facture | lecture | bouton icône seulement | non | **lien** (epic ultérieur) sur le numéro, comme l'échéancier |
| BF4 | `/invoices/due-dates` | `due-dates/+page.svelte:596` | numéro | lecture | **oui** | non | garder |
| BF5 | `/invoices/reminders` | `reminders/+page.svelte:345` (`invoiceLabel` `:131-133`) | numéro, ou `#invoiceId` | lecture | non | non | **lien** (epic ultérieur) |
| BF6 | `/invoices/reminders` (échec d'un lot) | `lib/features/reminders/ReminderBatchReport.svelte:30` | `#{f.invoiceId}` | lecture | non | non | **lien** (epic ultérieur) |
| BF7 | `/reconciliation` | `ReconciliationProposals.svelte:824` | `invoiceNumber ?? #invoiceId` | lecture (proposition) | non | non | **lien** (epic ultérieur) : vérifier la facture avant d'accepter ; la page n'a pas de saisie à perdre |
| BF8 | `/reconciliation` (*Rattacher*, *Régler plusieurs*) | `LinkSettlementModal.svelte:296-297` ; `GroupSettlementModal.svelte:804-805`, `:882-883` | numéros, contacts | choix ou saisie dans une modale | non | non | pas de lien (modale) |
| BF9 | dialogue d'annulation | `CancelReconciliationDialog.svelte:226-230`, `:143`, `:155-156` | numéros des factures que l'annulation rouvrira | confirmation | non | non | à discuter |
| BF10 | `/credit-notes` | `routes/(app)/credit-notes/+page.svelte:59-64` | numéro, **ligne cliquable** | lecture | **oui** | — | garder |
| BF11 | `/` | `OpenInvoicesCard.svelte:68`, `:78` | **déjà des liens** | lecture | oui | — | garder |
| BF12 | `/settings/fiscal-years` (K4) | `FiscalYearChecks.svelte:249`, `:255` | **déjà des liens** | lecture | oui | — | garder |

#### B.3 Facture fournisseur et document fournisseur (vers `/supplier-invoices/[id]`, page existante)

| # | Route | Composant : ligne | Ce qui est affiché | Vue / édition | Lien aujourd'hui | Ligne à surligner | Recommandation |
|---|---|---|---|---|---|---|---|
| BS1 | `/supplier-invoices/[id]` | `+page.svelte:899-908`, `:1226-1233` | « Voir l'écriture d'achat », « … de règlement » | lecture | **oui** | non | garder |
| BS2 | `/supplier-invoices` | `+page.svelte:341-350` | numéros, **ligne cliquable** | lecture | **oui** | — | garder |
| BS3 | `/journal-entries/[id]` | `[id]/+page.svelte:594-621` | « Facture fournisseur … », « Voir le document » | lecture | **oui** | — | garder |
| BS4 | `/payment-batches` (échec de création) | `routes/(app)/payment-batches/+page.svelte:236-241` | numéro court, motif | lecture | non | non | **lien** (epic ultérieur) |
| BS5 | `/payment-batches/[id]` | `[id]/+page.svelte:138-144` | numéro court | lecture | **oui** | — | garder |
| BS6 | `/supplier-invoices/import` | `+page.svelte:456`, `:466`, `:585` | **déjà des liens** | lecture | oui | — | garder |
| BS7 | `/reconciliation` | `ReconciliationProposals.svelte:766-776`, `:815-819` | facture (`supplierInvoiceShortLabel`, `…LongLabel`) | lecture | non | non | **lien** (epic ultérieur) |
| BS8 | `/settings/fiscal-years` (K5, K8) | `FiscalYearChecks.svelte:266`, `:329`, `:346` | **déjà des liens** | lecture | oui | — | garder |
| BS9 | `/supplier-invoices/[id]` | `+page.svelte:1053` | nom du fichier source | lecture | aperçu en ligne | — | pas de lien |

#### B.4 Contact (client, fournisseur) — **aucune page de détail** (seulement `/contacts?search=…`, `contacts/+page.svelte:214-224`)

| # | Route | Composant : ligne | Ce qui est affiché | Recommandation |
|---|---|---|---|---|
| BC1 | `/invoices`, `/invoices/due-dates`, `/invoices/reminders` | `invoices/+page.svelte:421` ; `due-dates/+page.svelte:598` ; `reminders/+page.svelte:324` | nom du client | à discuter (pas de fiche de contact) |
| BC2 | `/supplier-invoices` | `+page.svelte:352` | nom du fournisseur | à discuter |
| BC3 | `/reconciliation` | `ReconciliationProposals.svelte:815-819` | contact d'une facture fournisseur | à discuter |
| BC4 | `/reports` *balance âgée* | `AgedReceivablesView.svelte:50-51` | nom du client, **déjà un lien** vers `/invoices?contactId=…` | garder |
| BC5 | `/contacts` | `contacts/+page.svelte:834` | nom | à discuter : vers `/invoices?contactId=…`, comme la balance âgée |
| BC6 | `/reconciliation` | `ReconciliationProposals.svelte:757` | `counterpartyName` de la transaction | pas de lien : texte brut de la banque |
| BC7 | `/supplier-invoices/import` | `+page.svelte:550` | créancier lu sur le document | pas de lien : pas un contact rattaché |

#### B.5 Compte bancaire, relevé, transaction — **aucune page par compte bancaire ni par transaction**

| # | Route | Composant : ligne | Ce qui est affiché | Destination | Recommandation |
|---|---|---|---|---|---|
| BB1 | `/` | `BankAccountsCard.svelte:37-48` | nom du compte bancaire et « Solde comptable » | grand livre du compte lié (`account.journalAccountId`, `homepage.ts:39`), exercice courant | **à discuter, proche de l'epic** : le solde est « calculé depuis le grand livre » (`:30`) |
| BB2 | `/` | `BankAccountsCard.svelte:62-69` | « Relevé du … » | `/bank-import/[id]` (identifiant absent du résumé) | à discuter |
| BB3 | `/settings/fiscal-years` (K2, K3) | `FiscalYearChecks.svelte:206-236`, `:376-381` | nom du compte bancaire ; liens existants vers `/reconciliation`, `/bank-accounts` | `/reconciliation` filtré par compte | à discuter |
| BB4 | `/settings` | `routes/(app)/settings/+page.svelte:1080-1088` | nom, IBAN ; bouton « Gérer » `:1068` | `/bank-accounts` | pas de lien de plus |
| BB5 | `/bank-import` | `BankImportList.svelte:41` | nom du fichier, **déjà un lien** vers `/bank-import/{id}` | — | garder |
| BB6 | `/bank-import/[id]` | `[id]/+page.svelte:182-186` | transaction : date, montant, référence | aucune page de transaction | pas de lien |
| BB7 | prestataires | `ProviderReviewPage.svelte:422` (`[wise]` `:520`), `:499`, `:544` | `#{bankTransactionId}`, `transactionId` du prestataire | aucune page ; identifiant externe | pas de lien |
| BB8 | `/reconciliation/stripe` | `stripe-labels.ts:144`, `:164` | compte bancaire du versement | `/bank-accounts` (liste) | pas de lien |
| BB9 | prestataires, modales | `ProviderReviewPage.svelte:323`, `:387` ; `ManualMatchModal.svelte:259` ; `TransactionSplitModal.svelte:533` | **déjà des liens** vers `/bank-accounts` | — | garder |
| BB10 | `/onboarding` | `OnboardingDone.svelte:100-107` | comptes bancaires créés | `/bank-accounts` | pas de lien (fin de configuration) |

#### B.6 Projet (compte analytique) — **aucune page par projet** ; les rapports par compte analytique ne lisent pas de `projectId` dans l'URL (55-1a)

| # | Route | Composant : ligne | Ce qui est affiché | Recommandation |
|---|---|---|---|---|
| BP1 | `/invoices/[id]` | `+page.svelte:1338` (`projectLabel` `:360-365`) | « code — nom » | à discuter : demande d'abord un `projectId` dans l'URL des Rapports (issue de la 55-1a) |
| BP2 | `/supplier-invoices/[id]` | `+page.svelte:877-880` | idem | idem |
| BP3 | `/journal-entries/[id]` | `[id]/+page.svelte:231-234`, `:670-672` | idem, par ligne | idem |
| BP4 | `/settings/projects` | `+page.svelte:260`, `:284` | idem | idem |
| BP5 | `/reports` *rendement* | `ProjectReturnView.svelte:24`, `:49-51` | idem | idem |
| BP6 | modales de réconciliation | `ManualMatchModal.svelte:240-243` ; `TransactionSplitModal.svelte:438-441` | `<option>` | pas de lien |

#### B.7 Exercice

| # | Route | Composant : ligne | Ce qui est affiché | Recommandation |
|---|---|---|---|---|
| BX1 | `/`, `/settings/fiscal-years`, `/journal-entries/[id]`, `/onboarding`, `/settings/exchange-rates`, prestataires | `ExpensePieCard.svelte:81` ; `MonthlyBarsCard.svelte:58` ; `fiscal-years/+page.svelte:487` ; `FiscalYearChecks.svelte:192-197`, `:292-296` ; `[id]/+page.svelte:716-722` ; `OnboardingDone.svelte:96-99` ; `ExchangeRatesScreen.svelte:430` ; `ProviderReviewPage.svelte:356` | nom de l'exercice, ou options | pas de lien : faible intérêt, la page de destination est une liste, ou c'est un sélecteur |
| BX2 | `/` | `MonthlyBarsCard.svelte:104`, `:160` | mois, **déjà des liens** vers `/journal-entries?dateFrom&dateTo` | garder |

#### B.8 Lot de paiement, rappel

| # | Route | Composant : ligne | Ce qui est affiché | Destination | Recommandation |
|---|---|---|---|---|---|
| BL1 | `/supplier-invoices/[id]` | `+page.svelte:966` (`confirmedBatchFact` `:476-488`) | « … lot de paiement n° {id}, confirmé le … » | `/payment-batches/{id}` (existe) | lien |
| BL2 | `/reconciliation` | `ReconciliationProposals.svelte:766-776` | « lot n° {paymentBatchId} » dans un avis qui dit d'annuler le lot | `/payment-batches/{id}` (existe) | lien |
| BL3 | `/reconciliation` (*Régler plusieurs*) | `GroupSettlementModal.svelte:766-772` | « retenu par le lot n° … » | idem | à discuter (modale) |
| BL4 | `/payment-batches` | `+page.svelte:226`, `:268-274` | `#{b.id}`, **déjà des liens** | — | garder |
| BL5 | `/` | `OpenInvoicesCard.svelte:68` | rappels, **déjà un lien** vers `/invoices/reminders` | — | garder |

#### B.9 Règle d'affectation, code de lettrage, utilisateur, divers

| # | Route | Composant : ligne | Ce qui est affiché | Destination | Recommandation |
|---|---|---|---|---|---|
| BR1 | `/reconciliation` | `ReconciliationProposals.svelte:798` | `ruleLabel ?? #ruleId` | `/reconciliation/rules` (aucune page par règle, édition en modale) | à discuter : demande un paramètre qui ouvre la règle |
| BR2 | `/journal-entries/[id]`, `/open-items` | `[id]/+page.svelte:677`, `:498` ; `LetteringCodeLink.svelte:19` | code de lettrage, **déjà un lien** | `/open-items?group=…` | garder |
| BR3 | `/journal-entries/[id]` | `[id]/+page.svelte:553-560` | « Historique », **déjà un lien** | `/audit-log?entityType=journal_entry&entityId=…` | garder |
| BR4 | `/journal-entries/[id]` | `[id]/+page.svelte:616` | `entry.journal` | `/journal-entries?journal=…` (filtre à vérifier) | à discuter, faible intérêt |
| BR5 | `/audit-log` | `audit-log/+page.svelte:377-384` | acteur (`actorLabel`, « clé API ») | `/users` (Admin, sans fiche), `/settings/api-keys` | à discuter |
| BR6 | `/accounts` (dialogue d'archivage) | `accounts/+page.svelte:932` | **déjà un lien** vers `/settings/invoicing` | — | garder |
| BR7 | `/settings/fiscal-years` | `RevaluationPanel.svelte:209` | **déjà un lien** vers `/settings/exchange-rates` | — | garder |
| BR8 | `/admin/backup`, `/admin/mcp` | `AutoBackupSection.svelte:528` ; `McpKeysSection.svelte:387` | fichier de sauvegarde, clé MCP | — | pas de lien |

### C. Constats hors du périmètre, à tracer

Ces constats ont été faits pendant l'inventaire. Aucun ne concerne l'Epic 56. Leurs textes d'issue sont prêts dans
`issues-a-envoyer.md`.

1. *Annuler le rapprochement* et la contre-passation (BE6, BE7) montrent l'**identifiant** de l'écriture là où le texte
   annonce un numéro : « Contre-passe l'écriture n° 4711 ».
2. *Payer* une facture fournisseur (F7, `supplier-invoices/[id]/+page.svelte:1155`) et *Régler* depuis l'échéancier
   (F6, `due-dates/+page.svelte:615-620`) ne sont gardés par aucun rôle à l'écran. Le serveur refuse-t-il Consultation ?
   C'est à vérifier. Sans garde à l'écran, Consultation voit le formulaire.
3. Deux formats de libellé de compte coexistent : « 1020 — Banque » et « 1020 Banque », ce dernier dans `SupplierInvoiceForm`,
   *Payer*, la conversion, `GroupSettlementModal`, `AccountCurrencyFields` et `closing-checks-labels`. Il y a au moins
   **onze fonctions de libellé** recopiées : `account-label.ts`, `accountLabel` (×5), `accountOptionLabel` (×2),
   `accountName` (×3).

### Commandes du relevé

Lancées depuis `/tmp/s56-main/frontend/src`, en excluant les fichiers `*.test.ts`.
- **Identifiants de comptes** :
  `grep -rnE "accountNumber|account\.number|\ba\.number|acc\.number|account_number|accountName|account\.name|accountLabel|labelFor|\\\$account|account:|AccountAutocomplete|accountId|\.number\b"`.
- **Libellés, messages, liens existants** :
  `grep -rnE "holderNumber|\\\$number|number:|ledgerHref|[cC]ounterpart[A-Za-z]*(Number|Name)|AccountLink|\.code\b|accounts\.find|accountsById|Number\}|\.name\}"`.
- **Gardes de rôle et liens** : `grep -nE "canWrite|canModify|isAdmin|canMutate|canManage|role ==="` et
  `grep -nE "href=|goto\("`, page par page.
- **Branche Wise** : `diff -rq /tmp/s56-main/frontend/src /tmp/s56-wise/frontend/src`, puis un `grep` dans chaque fichier
  qui diffère.
- **Recoupement** : seize sites relus avec `sed -n` (E3, F1, F2, B1, P1, L2, R7, X1, R9, R1, X3, H1, O1, E11, F4, F3).
