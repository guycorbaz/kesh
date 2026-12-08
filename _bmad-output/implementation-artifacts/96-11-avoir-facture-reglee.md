# Story 96-11-avoir-facture-reglee : « Créer un avoir » dit, avant le geste, qu'un avoir n'est pas possible sur une facture qui porte un règlement, et ce qu'il faut faire

Status: drafted

*Fiche rédigée le 2026-12-08 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Branche `story/96-11-avoir-facture-reglee`, partie de `epic/96-corrections-p2` ; fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (coupure jeudi 2026-12-10 à midi, publication le 2026-12-11), numéro provisoire. Issue : **#1878 (P3, `bug`, milestone v0.26.0)**. Modèle de forme : `96-4-comptes-bancaires-relecture-perimee.md`.*

## Story

En tant que comptable qui ouvre une facture déjà réglée, en tout ou en partie, je veux que la fenêtre « Créer un avoir » me dise qu'un avoir n'est pas possible et quel geste le rend possible, pour ne pas lire « le solde du client revient à zéro », confirmer, puis être refusé.

## Le défaut, établi au code

- Le bouton `invoice-credit-note-button` est offert sur toute facture validée (`invoices/[id]/+page.svelte:1362-1372`, `canManage` seul). C'est un choix de la 25-4-a (#456) : « l'écran ne rejoue pas la règle métier » (`:1353-1359`), parce que `paidAt` seul sous-couvre le cas « réglée en partie ».
- Le dialogue (`:2276-2315`) affiche toujours `credit-notes-confirm-body` : « … le solde du client revient à zéro … ». Faux pour une facture qui porte un règlement.
- Le serveur refuse (`credit_notes.rs:429-453`, `CreditNoteBlockedBySettlement`, HTTP 409 `CREDIT_NOTE_INVOICE_SETTLED`, message `error-credit-note-blocked-settled`) quand **une ligne `invoice_settlements` existe, ou `paid_at` est posé**. Le refus s'affiche dans le dialogue (`creditNoteError`, `:169`).
- **Effet sur les comptes : aucun** (le serveur refuse avant d'écrire). Texte et offre trompeurs seulement ; l'audit E-15 le croyait plus grave, #1878 l'a corrigé en P3.
- Depuis la 25-4-a ; présent en v0.25.1. `gh issue view 1878` : ouverte, `bug`, `P3`, v0.26.0, sans commentaire ; aucun commit ni story ne la porte (`git log --grep 1878` vide, aucune fiche ne la cite).

**Epic 94.** Le fichier d'epic 94 la cite une seule fois (§ *Écartées au tri*, ligne des « défauts de comportement de priorité P3 », « #1878 à #1882 ») : **écartée** du nettoyage, à traiter en story de correction. Aucune story de l'Epic 94 ne la porte. La 96-11 la prend ; l'orchestrateur le signale à l'Epic 94 pour qu'elle ne soit pas traitée deux fois.

## Ce que la page sait, et ce que le serveur refuse

| Cas | Ce que la page sait | Refus du serveur |
|---|---|---|
| Règlement en partie, règlement total, règlement groupé, solde du reste (`write_off`) | la liste `settlements` (`loadSettlements`, `:364`) porte une ligne par règlement ou solde, groupé compris (une ligne `invoice_settlements` par facture du groupe, `grouped_settlements.rs:870`) | oui (ligne trouvée) |
| Règlement rapproché d'une transaction bancaire, période close, compte archivé… | même liste ; chaque ligne porte `cancellable` ou son motif (`cancelBlockedBy`) et, si rapprochée, « Annuler le rapprochement » | oui ; le règlement existe encore |
| Facture réglée avant la 24-2 : `paid_at` posé, **aucune ligne** | `paidAt` seul ; aucun bouton d'annulation n'existe | oui |
| Liste non chargée (échec toléré, `:371`) ou page périmée (règlement posé dans un autre onglet) | rien de sûr | oui |
| Facture sans règlement | liste vide | non |

**Voie retenue.** Un seul signal, celui que la page lit sans le deviner : **la liste des règlements est chargée et non vide** (`settlementsLoaded && settlements.length > 0`). Il ne dit jamais « refus » à tort (une ligne existe, donc le serveur refuserait), et chaque cas où il se tait retombe sur le comportement actuel, où le refus du serveur s'affiche dans le dialogue. L'écran ne rejoue pas la règle ; il lit ce qu'il montre déjà.

**Le geste conseillé existe et se nomme comme à l'écran.** Dans la liste « Règlements » de la même page : « Annuler le règlement » (`invoices-settlement-cancel-button`) et « Annuler le solde » (`invoices-write-off-cancel-button`) ; quand un règlement ne s'annule pas, la liste donne le motif à la place du bouton (`invoice-settlement-cancel-blocked`), avec « Annuler le rapprochement » pour un règlement rapproché. Le texte ne promet donc pas que l'annulation réussit, seulement où la faire et où lire le motif. Les noms des boutons entrent dans la phrase **par argument** (`i18nMsg(clé, repli, { … })`, comme `invoices-settlements-type-write-off`), pour qu'ils ne divergent jamais du libellé affiché.

## Décisions (choix techniques de l'orchestrateur, sauf Q1 et Q2)

- **D1.** Quand le signal est vrai, le dialogue remplace le corps de confirmation par l'avis ci-dessous et **ne rend pas le bouton de confirmation** ; le bouton « Annuler » existant (`common-cancel`) ferme. Le bouton « Créer un avoir » de la page **reste offert et actif** (la fenêtre est l'endroit où l'on lit la règle ; le masquer ne dirait rien). Le serveur n'est jamais appelé dans ce cas ; son refus reste inchangé, filet des autres cas.
- **D2.** Une clé neuve, `credit-notes-blocked-settled-body`, dans les quatre catalogues (bloc `credit-notes-*`, à côté de `credit-notes-confirm-body`), et son repli dans `+page.svelte`.
- **D3.** `credit-notes-confirm-body` : en français seulement, « il contre-passe l’écriture de cette facture » devient « il passe l’écriture inverse de celle de cette facture » (langage clair demandé par l'issue ; DE, IT et EN le disent déjà simplement). Le reste du texte est inchangé.

### Textes proposés

- **fr-CH** : « Un avoir n’est pas possible : cette facture porte un règlement, même partiel. Annulez d’abord ses règlements et ses soldes dans la liste « { $list } » de cette page (boutons « { $settlement } » et « { $writeOff } »). Si un règlement ne peut pas s’annuler, la liste en donne le motif. »
- **de-CH** : « Eine Gutschrift ist nicht möglich: Diese Rechnung hat eine Zahlung, auch eine teilweise. Stornieren Sie zuerst ihre Zahlungen und Ausbuchungen in der Liste „{ $list }“ auf dieser Seite (Schaltflächen „{ $settlement }“ und „{ $writeOff }“). Lässt sich eine Zahlung nicht stornieren, nennt die Liste den Grund. »
- **it-CH** : « Una nota di credito non è possibile: questa fattura ha un pagamento, anche parziale. Annulla prima i suoi pagamenti e saldi nell’elenco «{ $list }» di questa pagina (pulsanti «{ $settlement }» e «{ $writeOff }»). Se un pagamento non può essere annullato, l’elenco ne indica il motivo. »
- **en-CH** : « A credit note is not possible: this invoice has a settlement, even a partial one. First cancel its settlements and write-offs in the “{ $list }” list on this page (buttons “{ $settlement }” and “{ $writeOff }”). If a settlement cannot be cancelled, the list gives the reason. »
- `$list` = `invoices-settlements-title`, `$settlement` = `invoices-settlement-cancel-button`, `$writeOff` = `invoices-write-off-cancel-button`.
- `credit-notes-confirm-body`, fr-CH : « Un avoir total sera créé et comptabilisé immédiatement : il passe l’écriture inverse de celle de cette facture (le solde du client revient à zéro) et la facture passe au statut « annulée ». Cette action est définitive. Continuer ? »

## Critères d'acceptation

1. **Facture avec au moins un règlement listé** (en partie, soldée, règlement groupé, solde du reste seul, règlement rapproché) : le dialogue affiche l'avis, **sans** « le solde du client revient à zéro » ; il ne porte pas `invoice-credit-note-confirm` ; `createCreditNote` n'est jamais appelé. Rouge sur `main`.
2. **L'avis nomme les trois libellés tels que la liste les affiche** : le test les lit sur la liste rendue (`invoice-settlement-cancel`, titre de la liste) et les retrouve dans l'avis.
3. **Facture sans règlement** : dialogue et confirmation inchangés (D3 près) ; l'avoir se crée.
4. **Cas où le signal se tait** (liste vide malgré `paidAt`, liste non chargée) : dialogue ordinaire, et un refus 409 `CREDIT_NOTE_INVOICE_SETTLED` s'affiche toujours dans `invoice-credit-note-error` (test existant `invoice-settlements-page.test.ts:234-251`, assertions inchangées).
5. **Après l'annulation du dernier règlement** depuis la page, la liste est relue et le dialogue redevient ordinaire (le signal se calcule, il ne se mémorise pas).
6. **Quatre locales** : la clé existe partout, mêmes variables ; repli Svelte égal au catalogue fr-CH ; gardes i18n du frontend et G9/G13 verts.
7. **Mutations** (§ T1) : chacune fait rougir au moins un test.
8. **Manuel** : § T4. **Notes de version** : ci-dessous. Serveur, API, migrations : inchangés.

## Tâches

*Test rouge d'abord, commité rouge, puis le correctif.*

- **T0. Reprise et recoupement avec l'Epic 95** (`epic/95-tableau-de-bord`, prêt pour la même release, lu à `19c011d6a`). Sur la même page `invoices/[id]/+page.svelte` il ne change qu'une ligne, le repli de `invoice-validate-confirm-body` (`:2100-2105`, 95-2) ; sur les catalogues, le bloc `invoice-*` et d'autres blocs, **pas** `credit-notes-*`. Zéro chevauchement de lignes ; textes de deux dialogues voisins (« Valider », « Créer un avoir »), cohérents (le nouveau texte de validation cite l'avoir parmi ce qui retient). Reprendre `main`/l'epic avant le développement, rejouer l'ordre des fusions à la branche de release ; le second arrivé résout en gardant les deux côtés.
- **T1. Tests rouges** (`invoice-settlements-page.test.ts`, bloc « créer un avoir sur une facture réglée », et un test de rendu pour la facture sans règlement) : AC 1 à 5. Les deux tests existants `:222-232` (bouton présent) restent verts ; le test `:234-251` (refus du serveur) change de fixture : liste vide malgré `paidAt`, pour prouver l'AC 4. **Mutations jouées** : (a) signal toujours faux ; (b) signal toujours vrai (facture sans règlement bloquée) ; (c) confirmation toujours rendue ; (d) libellé en dur au lieu de l'argument ; (e) `settlementsLoaded` retiré de la condition ; (f) `settlements.length > 0` remplacé par `invoice.paidAt` (casse le « réglée en partie »).
- **T2. Correctif.** `$derived` du signal, bascule du corps et de la confirmation du dialogue (`:2276-2315`) ; mettre à jour le commentaire `:1353-1359` et celui de `:1378` (l'écran lit désormais la liste, il ne rejoue pas la règle) ; ne pas toucher `confirmCreateCreditNote` ni le serveur.
- **T3. Propagation.** Greper `credit-notes-confirm-body`, `CREDIT_NOTE_INVOICE_SETTLED`, `invoice-credit-note-button` et « solde du client revient à zéro » (catalogues, replis, tests, E2E `credit-notes.spec.ts`, `invoice-comment-lines.spec.ts`, manuels des quatre langues, brochure et site) ; l'E2E ne clique « Créer un avoir » que sur une facture sans règlement : à confirmer.
- **T4. Manuel** (`facturation.tex`, § *L'avoir*, `sec:avoirs`). Remplacer la ligne R381 par : « Kesh refuse un avoir dès qu'un règlement existe, même partiel. La fenêtre « Créer un avoir » le dit avant la confirmation et renvoie à la liste « Règlements » de la fiche, boutons « Annuler le règlement » et « Annuler le solde » ; si un règlement ne s'annule pas (rapproché, période close…), la liste en donne le motif (§\ref{sec:annuler-reglement}). » **Une règle neuve** : « Une facture réglée avant la gestion des règlements (marquée payée sans ligne de règlement) refuse aussi l'avoir, et la fenêtre ne le dit qu'au refus. » (angle mort 1). Marqueurs `% R` : R381 conservé, numéro libre pour la neuve. Phrase d'ouverture « le solde du client revient à zéro » : vraie sans règlement, inchangée. PDF aplati avant de greper à la revue ; aucun PDF commité. Les trois autres langues du manuel ne sont pas encore traduites.
- **T5. Notes de version** (ci-dessous) ; pas de CHANGELOG dans la story.
- **T6. Gates et recette visuelle.** Gate du frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`) par `scripts/mem-guard.sh` ; `textes_coherents` (catalogues, manuel) ; **gate Rust complet et E2E complet sur idefix** (catalogues Rust touchés). **Captures** (base de démonstration, thème clair, hors dépôt, `kesh-gate-logs/`, jointes au Dev Agent Record et au prompt de revue) : (1) facture sans règlement, dialogue ordinaire ; (2) réglée en partie, avis ; (3) payée, avis ; (4) reste soldé, avis ; (5) règlement rapproché, avis et, derrière, la liste avec le motif et « Annuler le rapprochement » ; (6) le refus du serveur dans le dialogue (liste vide malgré `paidAt`, interception).
- **T7. Validation** et revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> **Factures** ([#1878](https://github.com/guycorbaz/kesh/issues/1878)) : sur une facture qui porte un règlement, même partiel, la fenêtre « Créer un avoir » dit qu'un avoir n'est pas possible et renvoie à l'annulation du règlement, au lieu d'annoncer un solde à zéro puis de refuser.

*Aucune migration ; aucun changement de l'API ni du refus du serveur.*

## Angles morts assumés

1. **Facture réglée avant la 24-2** (`paid_at`, aucune ligne) : le signal se tait, le refus du serveur s'affiche ; aucun geste d'annulation n'existe pour elle (dit au manuel). Ne fausse ni les comptes ni les données.
2. **Liste non chargée ou page périmée** (règlement posé dans un autre onglet) : dialogue ordinaire, refus du serveur ; la page se recharge d'un clic. À l'inverse, un règlement annulé ailleurs laisse l'avis affiché jusqu'au rechargement.
3. **Un règlement qui ne s'annule pas** (rapproché, période close…) : l'avis renvoie à la liste, qui dit le motif ; Kesh ne propose pas ici de raccourci vers le geste bloquant.

## Fichiers touchés (prévus)

Production : `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (signal, dialogue, commentaires) ; catalogues `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` (une clé, un texte fr) ; manuel `docs/manual/fr/chapitres/utilisateur/facturation.tex`. Tests : `invoice-settlements-page.test.ts`. Module de production : `frontend/src/routes/(app)/invoices` + `kesh-i18n` (catalogues). **Aucun fichier Rust de logique, aucune migration.** Recoupements : Epic 95 (voir T0) ; Epic 91 (menus : aucune ligne commune relevée) ; contributeur (TVA) : `invoices/[id]/+page.svelte` à confirmer sur ses branches avant le développement.

## Questions au Project Lead

- **Q1.** L'issue demande aussi un bouton de confirmation « en couleur d'avertissement ». **Défaut : non fait** (choix de présentation, un seul bouton concerné, pas de règle métier) ; si oui, une variante `destructive` du bouton, sans texte neuf. Dans les deux cas, l'issue se ferme par la PR : ce reste, si refusé, se trace en issue P4 (décision de l'orchestrateur).
- **Q2.** Faut-il, sur une facture marquée payée sans ligne de règlement (angle mort 1), un texte propre ? **Défaut : non** (cas rare, écrit au manuel).

## Change Log

- 2026-12-08 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted`. Validation P1 à lancer (`96-11-validation-prompt-p1.md`, Opus).
