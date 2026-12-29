# Story 116-4a : solde de l'Epic 116 — enregistrer un règlement dans la page

Status: review

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers) et comparé à la 0.32.0 en intégration
(`08dea5c20`). Née de la coupe de la 116-4 (Change Log). Validation terminée, trois passes.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md` (plafond du solde, décidé : quatre issues ; la 116-4a et la
116-4b en portent une chacune). Issue : **#2277**. Commits : `refs #2277`, aucun mot-clé de fermeture. **Ni migration, ni règle
métier, ni changement d'API.** Release : celle des loyers.

**Dépend de** : la 80-3 (`AmountInput`) et la reprise de la 0.32.0, qui modifie les mêmes fichiers.

## Récit

En tant que petit bailleur,
je veux voir sous le bon champ ce qui manque à mon règlement,
afin de passer un loyer reçu sans erreur ni double clic.

## État des lieux (relu au code)

**S** = `frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte` ; **fiche** = `frontend/src/routes/(app)/invoices/[id]/+page.svelte` ;
**échéancier** = `frontend/src/routes/(app)/invoices/due-dates/+page.svelte`.

- Rendu par la fiche (2844) et par l'échéancier (804). Quatre champs dans une fenêtre, sans `FormField` ; trois `<select>` nus (S 369, 389, 414).
- La fiche ne lit sa facture qu'au montage (652) ; `id` suit l'adresse (376). À l'échéancier, `load()` démonte le tableau (270, 662).
- La liste *Compte* porte tous les comptes actifs et imputables en francs, moins les comptes débiteurs (S 221-226), sans recherche.
- L'erreur se calcule à chaque frappe (`clientError`, S 241-300), s'affiche au pied (S 497-511) et éteint le bouton (S 517) :
  dès qu'on choisit « Espèces ou autre compte », l'écran réclame le compte avant qu'on ait pu le choisir.
- Montant à gauche, sans décimales posées (S 437-444). Pendant l'envoi, le bouton garde son texte (S 517-519).
- Un refus du serveur s'affiche **deux fois** : dans la fenêtre et en toast (fin de `handleSettleConfirm`, dans les deux pages).
- `markOpen` n'est pas remis à faux au changement de facture (fiche 1017, 1201, 1214, 1220, 2847). La fenêtre couvrait la page ; un panneau
  ne la couvre pas.
- La 0.32.0 ajoute l'échec de lecture des comptes et son *Réessayer* (`listsError`, `onRetryLists`, `settle-lists-error`), l'avis « relecture
  en cours » et `clearSettleNotice`.

## Décisions de la fiche

- **D1** — Le règlement devient un **panneau de page** (`PagePanel`, déjà employé par les contacts et les articles) : règle du Project
  Lead du 2026-12-10 pour quatre champs et plus. Un composant pour les deux pages, renommé `SettleInvoicePanel`, sous l'en-tête et
  au-dessus du contenu.
- **D2** — Panneau ouvert, les gestes de cette **liste close** sont éteints, comme sur la fiche d'un immeuble. Les liens et les lectures
  (PDF, écriture, avoirs, *Relire*, retour) restent.

| Page | Gestes éteints |
|---|---|
| fiche, en-tête | *Enregistrer un règlement*, *Solder le reste*, *Envoyer par e-mail*, *Créer un avoir*, *Suspendre* et *Reprendre les rappels*, *Dévalider*, regeler le PDF, joindre ou remplacer le PDF d'origine, *Changer le compte analytique* |
| fiche, sections | annuler un règlement et annuler un rapprochement (`InvoiceSettlements`, 2392-2403), annuler un rappel (`ReminderHistory`, 2416-2419) |
| échéancier | *Régler* de chaque ligne ; recherche, filtres, *Voir tous les contacts*, *Exporter CSV*, tri, pagination |

  **Comment** : les boutons d'en-tête de la fiche ont chacun leur `disabled`. Le reste s'éteint par un `<fieldset disabled class="min-w-0">`,
  patron de `LeaseForm` (526), sans toucher à aucun composant : à la fiche, un autour d'`InvoiceSettlements` et de `ReminderHistory` ; à
  l'échéancier, un autour des filtres et de l'avis du contact, un autour de la branche du tableau et de la pagination, **sans** l'avis d'échec de
  lecture, dont le *Réessayer* reste actif. Les liens y restent actifs. *Exporter CSV* s'éteint
  avec le reste, pour ne pas découper le bloc. Les fenêtres de confirmation (`CancelReconciliationDialog`, entre les deux listes) passent hors du
  `fieldset`. Une phrase dit pourquoi les boutons sont éteints, sur le modèle de `buildings-panel-open-note`.

  *Valider*, *Modifier* et *Supprimer* n'existent que sur un brouillon, qui ne se règle pas. À l'échéancier, un filtre change l'adresse
  de la page (259) : D6 y verrait un départ et poserait une question à chaque filtre.
- **D3** — On juge à l'envoi. Un message s'efface **dès que la valeur du champ change**, non à sa sortie, qui déplacerait le bouton sous le clic. Un seul refus à la fois, dans l'ordre d'aujourd'hui (date, montant,
  compte) ; le message va sous son champ, le focus à ce champ. Le bouton n'est éteint que pendant l'envoi (« Enregistrement… »). Entrée
  n'envoie rien, comme aujourd'hui.
- **D4** — Un refus du serveur s'affiche en `Notice` d'erreur en tête du panneau, **sans toast**. Le toast ne reste que si le panneau de cette
  facture n'est plus affiché. Après un refus, le focus revient au bouton d'action, que l'envoi avait éteint.
- **D5** — *Compte* emploie `AccountAutocomplete` sur la même liste filtrée, **sans `loadError` ni `onRetry`** : `listsError` est vrai dès qu'une
  des deux listes manque, et l'avis en tête du panneau porte le seul *Réessayer*. Un compte choisi qui quitte la liste est remis à vide, comme le
  compte bancaire ; *Mode* et *Compte bancaire*, courts, emploient `NativeSelect`.
- **D6** — Quitter la page avec une saisie changée, **ou pendant l'envoi, saisie changée ou non**, demande confirmation : `guardUnsavedChanges` (`shared/navigation/unsaved-changes`).
  « Changée » se juge contre les valeurs proposées, retenues à l'ouverture (`amountDue` peut être relu ensuite), la présélection tardive du compte bancaire comprise. *Annuler* et Échap ferment sans
  question, sauf pendant l'envoi, où ils ne font rien.
- **D7** — Le panneau se ferme quand l'`id` de l'adresse change : la facture affichée, elle, ne suit qu'à une relecture.
- **D8** — À la fermeture, le focus va au bouton d'ouverture s'il est présent et actif, sinon au titre de la page (patron `restoreFocus`,
  `leases/buildings/[id]/+page.svelte` 162-171). `PagePanel` seul ne suffit pas : il vise un bouton éteint ou disparu.
  **Après un envoi, le focus se rend une fois la relecture finie** : on recherche le bouton par son `data-testid` (`settle-open`,
  `due-dates-settle-<id>`), car la relecture de l'échéancier en crée un autre. Le bouton d'ouverture reste éteint pendant l'envoi et sa
  relecture. Après une issue inconnue ou un conflit de version, le focus va au titre, **sans chercher le bouton** : la relecture l'a rendu actif,
  mais l'avis à lire est sous le titre. Le titre de l'échéancier reçoit `tabindex="-1"`.
- **D9** — Aucune règle du règlement ne change : ni les bornes, ni les textes de refus, ni la **valeur** envoyée ; son écriture peut prendre deux décimales
  (`1250.00` au lieu de `1250`).

## Critères d'acceptation

1. *Enregistrer un règlement* (fiche) et *Régler* (échéancier) ouvrent un panneau dans la page ; le focus va au premier champ.
2. **Focus à la fermeture** : après *Annuler*, Échap ou un règlement partiel, au bouton d'ouverture ; après un règlement qui solde, une issue
   inconnue ou un conflit de version, au titre de la page. Vérifié **après la relecture**, éprouvée différée. Jamais au corps du document.
3. À l'ouverture, aucun message d'erreur, quels que soient le mode et le compte proposés.
4. Un clic sur l'action avec un montant illisible, ambigu, trop grand ou vide, un compte absent ou une date trop ancienne : aucun appel, le
   message d'aujourd'hui **sous le champ** du refus affiché, focus à ce champ.
5. Montant à droite, `1’250.00` à la sortie du champ. Le reste dû proposé a déjà cette forme. La valeur envoyée ne change
   pas ; elle peut porter deux décimales.
6. *Compte* se cherche par numéro ou par nom. Les comptes exclus aujourd'hui le restent.
7. Pied du panneau : *Annuler* puis l'action, à droite (BO1). Pendant l'envoi : bouton éteint et « Enregistrement… » ; un second clic,
   *Annuler* ou Échap ne font rien.
8. **Gestes éteints** : chacun de ceux de D2 l'est panneau ouvert, et revient à la fermeture ; la phrase qui le dit est visible. Un test
   parcourt la liste.
9. La fiche passe à une autre facture : le panneau est fermé, rien n'est pré-rempli d'une facture sur l'autre.
10. Refus du serveur : l'avis en tête, une seule fois, saisie gardée, focus au bouton d'action. Il s'efface à l'envoi suivant.
11. Saisie changée puis départ (lien, menu, *Retour*, fermeture de l'onglet) : confirmation. **Pendant l'envoi** : confirmation, saisie
    intacte comprise. Saisie intacte hors envoi, ou règlement enregistré : aucune.
12. **Rien de perdu** : frais de rappel et leur compte ; loyer réglé d'avance (`settlementAllowedFrom`) ; avis de compte bancaire inutilisable ;
    compte choisi qui quitte la liste ; issue inconnue, conflit, relecture en cours et *Relire* ; saisie gardée si la facture se recharge ;
    **comptes illisibles et *Réessayer*** (0.32.0), saisie gardée.

## Tâches

- [x] **T0 — Reprise.** Après la 0.32.0 et la 80-3, relire les lignes citées. Contrôler que la fusion a gardé dans S et dans les deux pages
  `listsError`, `onRetryLists`, `clearSettleNotice` et les avis « relecture en cours ». Relever de nouveau la liste de D2 : tout bouton neuf
  qui écrit s'y ajoute.
- [x] **T1 — Tests d'abord, rouges** : le test du composant (AC 3 à 7, 10 à 12, un test par refus) ; tests des deux pages (AC 1, 2, 8, 9, 11).
  Les tests de S, ceux de la 0.32.0 compris, passent au fichier renommé.
- [x] **T2 — Composant** : `clientError` devient une fonction pure qui rend `{ champ, message }`, sans changer l'ordre des refus ; puis le
  panneau et ses champs. Échap dans la liste ouverte d'`AccountAutocomplete` ferme la liste, non le panneau : l'éprouver.
- [x] **T3 — Les deux pages** : gestes éteints, focus, toast, fermeture au changement de facture.
- [x] **T4 — Nom du fichier et inventaires.** Le nom `SettleInvoiceDialog` est écrit dans `scripts/lint-i18n-ownership.js` (une ligne par clé),
  `dates-` (43) et `formulaires-inventory.test.ts` (62), `fx-account-filter-inventory.test.ts` (82), `bank-accounts/provider.test.ts` (124),
  `SettleInvoiceDialogHost.test.svelte` et des commentaires : le chercher partout. Recompter `sitesTotal` et `notice-inventory.test.ts`.
  `dates-inventory` garde la date native. `account-autocomplete-retry-inventory.test.ts` : inscrire `SettleInvoicePanel` à la liste fermée, avec
  le motif de D5, et recompter (14 balises dans 12 fichiers, dont 9 avec `loadError`, sauf autre ajout).
- [x] **T5 — Mutations**, chacune rouge : jugement à la frappe ; message sous un autre champ ; Échap pendant l'envoi ; un geste de D2 laissé
  actif ; panneau laissé ouvert au changement de facture ; focus rendu au bouton éteint ; toast remis ; garde de départ retirée ; départ pendant l'envoi non
  retenu ; focus rendu avant la relecture, ou au bouton après une issue inconnue ; `fieldset` retiré ; message gardé après correction ;
  réinitialisation à la relecture ; *Réessayer* retiré.
- [x] **T6 — E2E.** Specs qui emploient l'écran, par recherche de ses `data-testid` : `invoices`, `invoices_echeancier`,
  `invoices-settle-unknown-outcome`, `invoices-settle-version`, `invoices-settlement-cancel`, `invoice-role-consultation`,
  `consultation-echeancier-contacts-articles`, `montants-ambigus`, `reminder-fees`, `reconciliation-rent-advance`, `bank-accounts-closed`,
  `vat-return-settlement`, `vat-received-settlement`, `vat-mode-transition`. Refaire la recherche.
  - `settle-account` n'est plus une liste : huit specs l'emploient par `selectOption`. Le `data-testid` va au `FormField` ; la spec tape le
    numéro et choisit.
  - `montants-ambigus` (405-445) change d'attente : le message paraît au clic, le bouton reste actif, aucune requête ne part ; la charge se
    compare en nombre.
  - Partout ailleurs, seuls les sélecteurs changent.
- [x] **T7 — Manuel**, `docs/manual/fr/chapitres/utilisateur/` (le `.tex` seul) :
  - `facturation.tex` : « le dialogue » ou « la fenêtre » devient « le panneau » (R262, R423, la règle du compte de frais, R284, R286, la date
    refusée, la règle des comptes illisibles de la 0.32.0) ; `factures-recurrentes.tex` 629 de même ;
  - règles à écrire : les autres gestes, et les filtres et l'export de l'échéancier, sont éteints tant qu'il est ouvert ; les refus s'affichent sous le
    champ, à l'envoi ; le montant se réécrit à la sortie du champ ; *Compte* se cherche ; le panneau ne se ferme pas pendant l'envoi ;
    quitter la page avec une saisie changée, ou pendant l'envoi, demande confirmation, *Annuler* non ;
    quitter la page pendant l'envoi ne l'annule pas : vérifier la facture avant de ressaisir ; un compte choisi qui n'est plus dans la liste
    après *Réessayer* est à choisir de nouveau.
- [ ] **T8 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt, avant et après, sur les deux pages : panneau
  ouvert, gestes éteints et leur phrase, chaque refus, refus du serveur, comptes illisibles, frais de rappel, loyer d'avance, recherche d'un compte,
  envoi en cours.
- [ ] **T9 — Gates** : ciblés pendant la boucle ; gate complet et E2E complet au dernier commit de code.

Trois modules : `features/invoices`, les pages des factures, `kesh-i18n`.

## Écarts laissés

- Date native : #1897.
- Un refus du serveur qui vise la date ou le montant s'affiche en tête du panneau, non sous le champ (FO4). Les contrôles faits avant l'envoi
  couvrent les cas ordinaires. **Sans issue à ce jour** : à ouvrir avant de fermer #2277.
- `AccountAutocomplete` relie le message au champ, mais ne pose pas `aria-invalid` pour un compte manquant : #2247.

## Angles morts assumés

- **A1** — Un signet ou une page rechargée ne rouvre pas le panneau, comme la fenêtre d'aujourd'hui.
- **A2** — Un geste fait dans un autre onglet n'est pas éteint : le contrôle de version le couvre.
- **A3** — Le panneau se ferme dès que l'issue est inconnue : un départ pendant la relecture qui suit n'est plus retenu. La facture, rouverte,
  montre le règlement s'il est écrit.
- **A4** (temporaire, revue P1, M1) — Au refus « Choisissez un compte », le curseur au champ *Compte* ouvre sa liste, qui recouvre le message.
  Décidé pour toute l'application (#2300) : la liste ne s'ouvrira plus à la seule arrivée du curseur. Le code est écrit sur la branche d'un
  contributeur ; rien ici.
- **A5** (LOW 1) — L'avis d'un règlement de la facture A, déjà affiché ou en relecture, resterait sur B si la fiche passait de l'une à l'autre
  sans démontage. Aucun lien ne l'offre ; préexistant.
- **A6** (LOW 6) — La question de départ, commune à l'application, propose « Quitter sans enregistrer » même pendant l'envoi, que quitter
  n'annule pas. Le manuel le dit (R3436).
- **A7** (LOW 7) — À l'échéancier, si la relecture d'après un règlement partiel est supplantée ou se replie sur la page précédente, un curseur
  perdu va au titre, non au bouton de la ligne.
- **A8** (passe 2, LOW 1) — À l'échéancier quitté pendant l'envoi, la notification d'une issue inconnue ou d'un conflit attend la fin de la
  relecture (jusqu'à 30 s de plus, réseau coupé) ; quitté pendant la relecture, l'avis déjà affiché se notifie une seconde fois.
- **A9** (passe 2, LOW 2) — Page quittée, la notification d'un succès ou d'un refus ordinaire ne nomme pas la facture.
- **A10** (passe 2, LOW 3) — Après *Réessayer*, un compte bancaire présélectionné tardivement efface le refus du serveur, sans geste sur un
  champ. Sans effet sur les données.

## Hors périmètre

Toute règle de règlement ; les autres fenêtres de la facture (écart soldé, avoir, rappel) ; la réconciliation (116-4b) ; le serveur ; le
règlement des factures fournisseur. Le tri des issues de l'epic non retenues est à la 116-4b.

## Questions

Aucune en suspens.

## Notes de version

- *Enregistrer un règlement* s'ouvre dans la page. Chaque erreur s'affiche sous son champ, quand vous enregistrez, et le compte se cherche par
  numéro ou par nom.

## Change Log

- 2026-12-29 : **revue terminée en deux passes**. Tendance : passe 1 (Sonnet, complète) 0/0/3/8 ; passe 2 (Opus, ciblée) 0/0/0/4. Passe 2 : LOW 1
  à 3 en angles morts (A8 à A10) ; LOW 4, texte seul : le reste dû se dit « offener Betrag » et « saldo dovuto », comme sur la fiche, dans la
  notification du conflit et les deux avis de l'échéancier. L'autre notification ne nomme pas de montant : inchangée. Aucun code de production
  touché ; tests i18n ciblés seuls rejoués.
- 2026-12-29 : revue de code, passe 1 (Sonnet, complète) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW, prémisses relues au code. M1 : angle mort
  temporaire A4 (#2300). M2 : le titre du panneau nomme la facture et le client, à l'échéancier. M3 : issue inconnue et conflit notifiés, avec
  le numéro, quand la page est quittée ou passée à une autre facture pendant l'envoi ; l'échéancier prend les mêmes textes. LOW 2 : le refus du
  serveur s'efface dès qu'un champ change. LOW 3, 4, 5, 8 : manuel. LOW 1, 6, 7 : A5 à A7. Tête de la 80-3 reprise (`4a3d43723`).
- 2026-12-29 : **validation terminée**, trois passes en contextes frais. Tendance : passe 1 (sur la 116-4 entière) 0/0/9/7 ; passe 2 (Opus,
  complète) 0/0/5/6 ; passe 3 (Sonnet, ciblée) 0/0/1/3. Tous appliqués, prémisses relues au code. **Reclassement** : le MEDIUM de la passe 3
  (D8 et l'AC 2 se contredisaient sur le curseur après une issue inconnue ou un conflit) est reclassé LOW par l'orchestrateur : accessibilité,
  sans effet sur les données, remède d'une phrase. LOW : *Réessayer* de la liste hors du `fieldset`, deux règles de plus au manuel.
- 2026-12-29 : validation, passe 2 (Opus, complète) : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW, tous appliqués, prémisses relues au code dans les deux
  arbres. M1 : départ pendant l'envoi. M2 : focus après la relecture. M3 : deux `<fieldset disabled>`, aucun composant touché. M4 : *Compte* sans
  `loadError`, garde d'inventaire. M5 : valeur envoyée, `montants-ambigus`, `settle-account`. A3 ajouté à la relecture. Passe 3 à faire.
- 2026-12-29 : validation, passe 1 complète de la 116-4 : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 7 LOW. **Fiche coupée** en 116-4a (#2277) et 116-4b
  (#2278). Portés ici, prémisses relues au code : M1 (liste close, changement de facture), M2 (focus), M3 (`AccountAutocomplete`), M4 (toast),
  M5 (états de la 0.32.0), M9 (manuel) ; cinq LOW (garde de départ, noms du fichier, specs E2E, BO1, focus au refus affiché), et le plafond,
  dit dans les deux fiches. Ajoutés à la relecture : les filtres de l'échéancier, que la garde de départ aurait arrêtés ;
  `lint-i18n-ownership.js`, absent du relevé.
- 2026-12-29 : #2280 confirmée hors de la story.
- 2026-12-29 : fiche 116-4 rédigée ; dettes de l'epic relues au code à `60e0f0882` et à la 0.32.0 en intégration.

## Dev Agent Record

Développée le 2026-12-29 (Opus 5.6), de `61ae9c637`, la tête de la 80-3.

**T0.** `listsError`, `onRetryLists`, `clearSettleNotice` et les avis « relecture en cours » sont dans le composant et les deux pages. La liste de
D2 est relue : aucun bouton neuf qui écrit.

**Ce qui a tourné, sur la station**

- Tests d'abord : rouges (71 échecs, 20 fichiers sur 33, le composant neuf n'existant pas), puis le code.
- vitest complet, au dernier commit de code : 723 fichiers, 13 475 tests verts. `check` : 0 erreur ; `lint-i18n-ownership` : vert ;
  `build` : fait. `textes_coherents` : 87 verts ; `kesh-i18n` : 46 verts.
- Mutations : 36, dont toutes celles de T5 et un geste éteint à la fois. 34 rouges au premier passage. Deux survivaient : le focus rendu au
  bouton éteint (test neuf, `settle-panel-focus.test.ts`) et la recherche tapée juste avant l'ouverture (délai du test resserré). Rouges depuis ;
  toutes restaurées.
- Inventaires recomptés : `sitesTotal` 7166 → 7169 ; `notice-` : le règlement 1 → 2 ; `formulaires-` 47 → 46 ; `i18n-libelle-en-dur` 338 → 339 ;
  `account-autocomplete-retry-` 13 → 14 balises, 11 → 12 fichiers.

**Remédiation de la revue, passe 1** (`ad3723e2b`, tête de la 80-3 reprise) : 8 tests rouges d'abord. vitest complet : 723 fichiers, 13482 tests
verts ; `check` : 0 erreur ; `lint-i18n-ownership`, `textes_coherents`, `kesh-i18n` : verts ; `build` non rejoué. 17 mutations rouges, restaurées ;
l'une, mal écrite, a été corrigée puis rejouée. Inventaires : `sitesTotal` 7171 ; `i18n-libelle-en-dur` revenu à 338. Manuel : R3438 neuve, R262,
R3432, R3433 et R3436 complétées.

**Ce qui n'a pas tourné** : l'E2E, les captures (T8) et le gate complet (T9). Les specs sont typées par `tsc`, non lancées. Le poste est prêt hors du
dépôt, `kesh-gate-logs/s116-4a/` : `poste-116-4a.sh` (quatorze specs) et `captures-116-4a.spec.ts`, avant et après.

**Choix et écarts**

- **Échéancier, D8** : *Régler* redevient actif dès que l'envoi a répondu, non à la fin de la relecture. La relecture masque la liste, si bien
  que rien ne s'offre pendant ce temps ; éteint jusqu'au bout, il le serait resté quand un filtre supplante la relecture (test de la 34-5).
  La fin d'un envoi ne compte qu'une fois : une relecture supplantée ne rouvre pas l'envoi suivant (test et mutation).
- Une recherche tapée juste avant *Régler* part aussitôt : plus tard, son changement d'adresse aurait posé la question du départ.
- Le curseur ne se rend que s'il est perdu, ou resté sur un bouton éteint ; posé ailleurs, il y reste.
- Deux cas de l'échéancier (#1007, #963 : une autre ligne ouverte pendant l'envoi) sont devenus impossibles ; leurs tests sont réécrits.
- Manuel : règles neuves R3430 à R3438 ; `reconciliation-bancaire.tex` touché pour un mot.

**Fichiers** : `features/invoices/{SettleInvoicePanel.svelte,settle-invoice-refusal.ts,settle-panel-focus.ts}`, `WriteOffDialog.svelte` (commentaire) ;
pages `invoices/[id]` et `invoices/due-dates` ; quatre catalogues ; `lint-i18n-ownership.js` ; trois chapitres du manuel ; leurs tests et inventaires ;
dix specs E2E et `helpers/reglement.ts`.
- 2026-12-29 : poste au serveur sur f9f0df0c8 : 86 parcours verts, 38 captures vues et bonnes ; vitest 13 481 sur 13 482, le seul rouge étant un dépassement de 5 s de l'inventaire des pastilles sous charge (0,7 s sur la station, 2 à 2,6 s d'ordinaire au serveur) : délai porté à 20 s. Reste le gate complet, avec l'intégration.
