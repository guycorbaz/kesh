# Epic 74 — registre des choix autonomes

Chaque choix tranché en autonomie : contexte, option retenue, alternatives écartées, réversibilité. Numérotation
`C-<story>-<k>` (ici `C-741-k` pour la Story 74-1). Mise à jour **par union** (`docs/agents-orchestration.md` § 1) :
chaque branche ajoute ses entrées ; un numéro en doublon se renumérote, il ne s'écrase pas.

Fichier d'epic : `planning-artifacts/epic-74-nos-defauts.md`.

---

## Story 74-1 — La réconciliation générique refuse un compte de prestataire (#1468)

Fiche : `74-1-garde-compte-prestataire.md` (décisions D1 à D11).

### C-741-1 — Pré-vol, puis rejugement sous verrou partagé en dernière acquisition (D1)

- **Contexte** : #1476 (hors epic) laisse un compte ordinaire mouvementé devenir compte de prestataire par un `PUT`,
  qui tient la ligne du compte en exclusif (`update_for_company`, `FOR UPDATE`) ; le verrou nommé de la réconciliation
  ne le sérialise pas avec ce `PUT`. Un pré-vol sur le pool laisse donc une fenêtre jusqu'au commit.
- **Retenu** : pré-vol hors verrou (réponse rapide, ordre des refus) **et** rejugement par
  `SELECT provider FROM bank_accounts WHERE id = ? AND company_id = ? LOCK IN SHARE MODE` (helper
  `recheck_not_provider_locked_in_tx`), en **dernière acquisition de verrou** de chaque transaction d'écriture, quatre
  sites : `accept_once` (une fois par lot), `post_manual_once`, `post_split_once`, `link_once`.
- **Écartées** : corriger #1476 d'abord (hors epic) ; `FOR UPDATE` en tête de transaction (compte tenu avant
  `companies`, cycle avec les routes de gestion) ; faire prendre le verrou nommé au `PUT` (relève de #1476, cycle
  neuf) ; garde dans chaque `accept_one_*` et dans `grouped_settlements.rs` (six sites, dépôt partagé avec les
  annulations) ; pré-vol seul (fenêtre ouverte).
- **Réversible** : oui ; si #1476 est corrigée, le rejugement devient défensif et peut rester.

### C-741-2 — Lot d'acceptation : tout le lot refusé par proposition, `200` (D2)

- **Contexte** : § *Pattern batch* ; précédent du compte clos (`closed_account_failed`).
- **Retenu** : pré-vol après « clos », chaque proposition reçue en `failed[]` `BANK_ACCOUNT_IS_PROVIDER`
  (`details.bankAccountId`) ; au rejugement de fin de lot, transaction défaite en entier, chaque proposition éligible
  en `failed[]`. Constructeur unique `provider_account_failed`, à côté de `closed_account_failed` (signature gardée).
- **Écartées** : refus par proposition au fil de `accept_one_*` (un lot partiellement écrit sur un compte de
  prestataire est le défaut même) ; `409` global (contraire au § *Pattern batch*).
- **Réversible** : oui.

### C-741-3 — `GET /reconciliation/proposals` : `409` (D3)

- **Retenu** : `409 BANK_ACCOUNT_IS_PROVIDER` après « archivé ».
- **Écartée** : liste vide — tairait la cause et mentirait sur des transactions en attente.
- **Réversible** : oui.

### C-741-4 — `GET …/link-candidates` : `200` et liste vide (D4)

- **Contexte** : la fenêtre de rattachement de la page du prestataire (`LinkSettlementModal`, montée par
  `ProviderReviewPage.svelte`) l'appelle pour tout crédit en CHF, en `Promise.all` avec `entry-candidates`.
- **Retenu** : liste vide, **juste après `link_preflight`** (même rang que le `409` du `POST …/link` et de `group-candidates`, avant « déjà rapprochée » : validation P1) ; frontend inchangé.
- **Écartées** : `409` (casserait le remède documenté) ; `409` plus un changement de la fenêtre (deux modules de plus
  pour le même résultat visible).
- **Réversible** : oui.

### C-741-5 — `GET …/group-candidates` : `409` (D5)

- **Retenu** : `409` après `link_preflight` ; seule la page générique l'appelle.
- **Écartée** : liste vide (même motif que C-741-3).
- **Réversible** : oui.

### C-741-6 — `link_preflight` rend le fait, l'appelant décide (D6)

- **Retenu** : une structure (`ledger_account_id`, `currency`, `is_provider`) ; `…/entry-candidates` et
  `…/link-entry` l'ignorent.
- **Écartées** : garde dans `link_preflight` (fermerait le remède) ; seconde lecture du compte par un helper à part.
- **Réversible** : oui.

### C-741-7 — Ordre des refus : après « archivé » et « clos » (D7)

- **Retenu** : `refuse_provider_account` réutilisé dans `post_manual` et `post_split`, après la garde du compte clos.
- **Réversible** : oui.

### C-741-8 — Routes laissées ouvertes (D8)

- **Retenu** : `…/cancel`, `GET …/transactions/{id}`, `…/entry-candidates`, `…/link-entry`, `/reject`, `…/unreject`,
  `/rules*`.
- **Motif** : remède ou annulation documentés ; le rejet n'écrit rien aux livres et la revue du prestataire reprend une
  transaction rejetée ; #1483 (écarter une proposition de prestataire) est sortie de l'epic.
- **Réversible** : oui.

### C-741-9 — Aucun message i18n neuf (D9)

- **Retenu** : le message existant de `BANK_ACCOUNT_IS_PROVIDER` sert les refus neufs.
- **Écartée** : reformuler le message dans les quatre locales (aucun message ne manque ; le contrat est le code).
- **Réversible** : oui.

### C-741-10 — Tests dans un fichier neuf à montage commun (D10)

- **Retenu** : `crates/kesh-api/tests/reconciliation_compte_prestataire_e2e.rs` (six familles, non-régression, quatre
  courses) ; extension de `crates/kesh-db/tests/bank_accounts_repository.rs` (T29a-1, helper) et de la boucle de T-a45 étendu (module `tests` de
  `kesh-db/src/repositories/bank_accounts.rs`, texte de la constante ; validation P4).
- **Écartée** : six extensions de six fichiers existants (montage dupliqué).
- **Réversible** : oui.

### C-741-11 — Libellé d'écran du code hors périmètre (D11)

- **Contexte** : `BANK_ACCOUNT_IS_PROVIDER` manque à `failed-proposal-label.ts` depuis la 38-11b ; seule une course
  l'atteint désormais sur la page générique.
- **Retenu** : non traité ici, issue demandée (« on trace toujours »).
- **Réversible** : oui.

### C-741-12 — Deux constructeurs du refus « compte de prestataire » (développement, D2)

- **Contexte** : D2 veut un constructeur unique de `failed[]` et le bras défensif du mapper fournisseur produit **une**
  `FailedProposal`.
- **Retenu** : `provider_account_refusal(id, compte)` (une proposition, seul site du littéral `error_code:
  "BANK_ACCOUNT_IS_PROVIDER"`) et `provider_account_failed(ids, compte)`, qui l'itère ; le mapper appelle le premier.
- **Écartées** : `provider_account_failed(&[id], …).pop()` dans le mapper (un `Option` à déballer sans motif) ; un
  corps commun avec `closed_account_failed` (ferait sortir `BANK_ACCOUNT_CLOSED` de la recette du relevé des codes).
- **Réversible** : oui.

### C-741-13 — `LinkPreflight::refuse_provider` (développement, D6)

- **Retenu** : la structure de D6 porte une méthode `refuse_provider(bank_account_id)` (`409`), appelée par `POST …/link`
  et `GET …/group-candidates` ; `…/link-candidates` lit `is_provider` pour rendre la liste vide ; `…/entry-candidates`
  et `…/link-entry` déstructurent la structure sans le champ.
- **Écartée** : recopier le `if` et la construction de l'erreur dans les deux appelants (DRY).
- **Réversible** : oui.

### C-741-14 — Montage des tests : le compte de prestataire mouvementé puis converti par SQL (développement, D10)

- **Retenu** : le compte PayPal du montage naît compte ordinaire, reçoit règlements et rapprochements **par les routes**
  (comme le témoin), puis est converti par `UPDATE bank_accounts SET provider = …` — l'état que #1476 laisse atteindre.
  Stripe et Wise de même. Aucun règlement n'est posé en SQL (l'AC5 l'admettait).
- **Écartée** : `POST /bank-accounts` avec `paypal: {…}` puis données en SQL (règlement par virement à forger en SQL).
- **Réversible** : oui.

---

## Story 74-4 — Bulle d'information « i » sur un compte

Fiches : `74-4a-bulle-compte-donnees-et-rapports.md` (D1 à D12), `74-4b-bulle-compte-saisies.md` (D1 à D5).

### C-744-1 — 74-4 découpée en 74-4a et 74-4b (règle de splitting préventif)

- **Contexte** : neuf modules de premier niveau d'un bloc (rapports serveur, API, i18n, Rapports, navigation,
  écritures, factures, factures fournisseur, vue d'une écriture).
- **Retenu** : 74-4a (lecture, composant, Rapports : cinq modules) puis 74-4b (pose dans les saisies : quatre modules,
  facture fournisseur comprise depuis la validation P1),
  même branche, l'une après l'autre.
- **Écartées** : une seule fiche (plus de cinq modules) ; trois fiches (le serveur seul n'a pas d'usage visible).
- **Réversible** : oui.

### C-744-2 — Lecture additive sans trace, `GET /api/v1/accounts/{id}/summary` (74-4a D1)

- **Contexte** : le grand livre JSON trace chaque consultation et demanderait deux requêtes pour la dernière page.
- **Retenu** : une lecture neuve, une requête par ouverture, sans trace (précédent : synthèse de l'accueil, C-e332-11).
- **Écartées** : le grand livre (une trace par bulle, deux requêtes) ; la balance des comptes (ni mouvements ni
  ouverture par compte seul) ; une trace par bulle (journal noyé).
- **Réversible** : oui (route additive).

### C-744-3 — Période : exercice en cours à la date, jusqu'à la date (74-4a D2)

- **Retenu** : `fiscal_year_current_at(date)` ; sans exercice, la période commence à la date ; date du jour à Zurich par
  défaut.
- **Écartée** : l'exercice qui contient la date seulement (une date après le dernier exercice créé n'aurait rien).
- **Réversible** : oui.

### C-744-4 — Soldes signés du côté naturel ; devise en plus ; mouvements en CHF (74-4a D3)

- **Retenu** : règle du grand livre (`opening_balance`, `signed`) ; `amount` d'un mouvement signé de même.
- **Écartée** : débit et crédit en deux colonnes à l'écran (bulle trop large).
- **Réversible** : oui.

### C-744-5 — Les cinq derniers, du plus récent au plus ancien (74-4a D4)

- **Retenu** : `COUNT`, puis `LIMIT 5 OFFSET n−5` dans l'ordre du grand livre, renversé.
- **Réversible** : oui.

### C-744-6 — Module `account_summary.rs` dans `kesh-report`, aides du grand livre en `pub(crate)` (74-4a D5)

- **Écartées** : recopier les requêtes (DRY) ; passer par `generate` (relit les lignes sautées).
- **Réversible** : oui.

### C-744-7 — Droits : ceux des rapports, jamais servie au MCP (74-4a D6)

- **Retenu** : `Role::Consultation`, `portee_mcp: None` ; tous les rôles voient la « i » ; `404` hors société.
- **Réversible** : oui (ouvrir un outil MCP est une décision à part).

### C-744-8 — Composant `AccountInfo` sur `bits-ui` `Popover`, sans cache (74-4a D7)

- **Retenu** : aucune requête avant l'ouverture, une par ouverture ; `title` = nom seul ; nom accessible avec le numéro.
- **Écartées** : une infobulle au survol qui lirait les données (requêtes au passage de la souris) ; un cache (chiffres
  périmés après une saisie).
- **Réversible** : oui.

### C-744-9 — Contenu de la bulle (74-4a D8)

- **Retenu** : nom, deux soldes, devise, cinq mouvements (libellé en lien vers l'écriture, sans `title`), « Ouvrir le
  grand livre » sur la période de la bulle ; un clic sur un lien ferme la bulle.
- **Réversible** : oui.

### C-744-10 — `newTab` : les liens de la bulle dans un nouvel onglet depuis une saisie (74-4a D9, 74-4b D1)

- **Contexte** : les formulaires d'écriture et de facture n'ont pas la garde des modifications non enregistrées.
- **Retenu** : propriété `newTab` d'`AccountInfo`, d'`AccountLink` et d'`EntryLink` (défaut faux, rendu inchangé).
- **Écartées** : poser la garde sur ces formulaires (change tout départ de la page, hors périmètre) ; ouvrir le grand
  livre dans la bulle même (trop grand).
- **Réversible** : oui.

### C-744-11 — Sites de la 74-4a : comptes des vues des Rapports et `LedgerIconLink` (74-4a D10)

- **Retenu** : neuf `AccountLink` de compte des vues ; la « i » dans `LedgerIconLink` couvre ses onze sites sans les
  toucher (leur survol est générique : `LedgerIconLink` ne connaît pas le nom).
- **Réversible** : oui.

### C-744-12 — Sites non couverts, issue demandée (74-4a D11)

- **Retenu** : contreparties du grand livre, rapport TVA, note miroir, `AccountLink` hors Rapports, autres champs
  `AccountAutocomplete`, `<select>` et listes de comptes (inventaire par compte affiché, D11 de la 74-4a) ; listés, une
  issue demandée.
- **Réversible** : oui.

### C-744-13 à C-744-16 — Pose dans les saisies (74-4b D1 à D4)

- **C-744-13** : formulaires en `newTab` (voir C-744-10).
- **C-744-14** : formulaire d'écriture, « i » dans la cellule du compte, date saisie ou du jour.
- **C-744-15** : vue d'une écriture, date de l'écriture, même onglet.
- **C-744-16** : formulaire de facture, compte effectif (explicite ou par défaut), date de la facture.
- **Réversible** : oui.

### C-744-17 — « Solde actuel » = solde à la date du contexte (74-4a D8, validation P1 L8)

- **Retenu** : fin de la période du rapport, date d'une saisie, sinon le jour ; libellé « Solde au {date} ».
- **Écartée** : le solde du jour sur un rapport passé (incohérent avec l'exercice de l'ouverture affichée).
- **Réversible** : oui.

### C-744-18 — Premier exercice : l'écriture des soldes de départ est un mouvement (validation P1 M4)

- **Contexte** : les soldes de départ sont une OD datée du premier jour ; l'ouverture somme les écritures antérieures.
- **Retenu** : la règle du grand livre, tenue ; limite dite au manuel, tenue par un test. Question au mainteneur.
- **Écartée** : compter dans l'ouverture les écritures du premier jour (une OD ordinaire du même jour y entrerait aussi :
  règle neuve sans marque qui distingue l'écriture de départ).
- **Réversible** : oui.

### C-744-19 — La facture fournisseur dans la 74-4b (validation P1 M7)

- **Retenu** : la « i » à côté du `<select>` du compte de charge ; date de la facture, `newTab`. Quatre modules pour la
  74-4b.
- **Réversible** : oui.

### C-744-20 — Montage paresseux du `Popover` (validation P2 M2)

- **Contexte** : le journal rend une ligne par ligne d'écriture, sans pagination.
- **Retenu** : un `<button>` natif par site ; le `Popover` monté à la première ouverture, ancré sur lui
  (`customAnchor`), dans un portail.
- **Écartée** : un `Popover.Root` et son déclencheur par ligne (milliers de montages) ; un seuil de rendu mesuré
  (sans référence stable sur la station partagée).
- **Réversible** : oui.

### C-744-21 — Pas de bulle dans un dialogue pour l'instant (74-4a D9 bis)

- **Retenu** : aucun site couvert n'est dans un dialogue ; ceux qui le sont restent à l'issue des sites non couverts.
- **Réversible** : oui.

### C-744-22 — Le filtre de la date dans le composant, paramètre omis (74-4a D10 bis)

- **Retenu** : `AccountInfo` n'envoie qu'une date ISO d'une année de 1000 à 9999 ; sinon `date` est omis (le jour à
  Zurich côté serveur).
- **Réversible** : oui.

### C-744-23 — Bulle non modale (validation P3 M2)

- **Retenu** : `trapFocus={false}` ; Échap ou un lien rendent le focus à la « i », un clic à côté le laisse au champ
  cliqué.
- **Écartée** : bulle modale (le champ cliqué d'une saisie perdait la frappe suivante).
- **Réversible** : oui.

### C-744-24 — *Tab* aux bords de la bulle (revue de code P1, E1)

- **Contexte** : la bulle vit en fin de `<body>` (portail) ; sans reprise, *Tab* après son dernier lien partait en fin
  de document et la bulle restait ouverte.
- **Retenu** : *Tab* au dernier élément tabulable de la bulle la ferme et donne le focus à l'élément tabulable visible
  qui suit la « i » ; *Maj+Tab* au premier (ou sur la bulle elle-même) la ferme et rend la « i ». Une cible qui refuse
  le focus le rend à la « i ». Dans une saisie, la « i » ajoute un arrêt de *Tab* après le champ du compte (74-4b D4 ter).
- **Écartées** : piège du focus (bulle modale, C-744-23) ; portail désactivé (la bulle hériterait des styles de cellule).
- **Réversible** : oui.

## Questions au mainteneur (Story 74-4)

- **Q-744-1** — Le fichier d'epic veut les liens de la bulle « sous la garde des modifications non enregistrées » ;
  les formulaires d'écriture et de facture n'ont pas cette garde : la 74-4 ouvre alors les liens de la bulle dans un
  nouvel onglet (C-744-10). Convient-il, ou faut-il poser la garde sur ces formulaires (autre story) ?
- **Q-744-2** — Premier exercice : l'écriture des soldes de départ, datée du premier jour, compte comme un mouvement et
  l'ouverture affichée est 0 (C-744-18), comme au grand livre. Convient-il ?
- **Q-744-3** — Lecture sans trace d'audit (C-744-2), sur le précédent de la synthèse de l'accueil : convient-il ?

