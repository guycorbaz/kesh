# Story 96-11-avoir-facture-reglee : « Créer un avoir » dit, avant le geste, qu'un avoir n'est pas possible sur une facture qui porte un règlement, et ce qu'il faut faire

Status: done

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

**Voie retenue.** Un seul signal, celui que la page lit sans le deviner : **la liste des règlements n'est pas vide** (`settlements.length > 0`), la condition même qui fait afficher la liste « Règlements » (`InvoiceSettlements.svelte:56`) ; `settlements` reste `[]` tant que la liste n'est pas chargée et après un échec de chargement, donc `settlementsLoaded` n'ajoute rien. Il ne dit jamais « refus » à tort (une ligne existe, donc le serveur refuserait), et chaque cas où il se tait retombe sur le comportement actuel, où le refus du serveur s'affiche dans le dialogue. L'écran ne rejoue pas la règle ; il lit ce qu'il montre déjà.

**Le geste conseillé existe et se nomme comme à l'écran.** Dans la liste « Règlements » de la même page, on annule le règlement (« Annuler le règlement », `invoices-settlement-cancel-button`) ou le solde (« Annuler le solde », `invoices-write-off-cancel-button`) ; quand un règlement ne s'annule pas, la liste donne le motif à la place du bouton (`invoice-settlement-cancel-blocked`), avec « Annuler le rapprochement » pour un règlement rapproché. Le texte ne promet donc pas que l'annulation réussit, seulement où la faire et où lire le motif. Il ne nomme pas les boutons (ils changent selon la ligne) : **seul le titre de la liste** entre dans la phrase **par argument** (`i18nMsg(clé, repli, { list })`, comme `invoices-settlements-type-write-off`), pour qu'il ne diverge jamais du titre affiché.

## Décisions (choix techniques de l'orchestrateur, sauf Q1 et Q2)

- **D1.** Quand le signal est vrai, le dialogue remplace le corps de confirmation par l'avis ci-dessous et **ne rend pas le bouton de confirmation** ; le bouton de fermeture dit alors « Retour » (`common-back`, repli « Retour »), puisqu'il n'y a plus rien à annuler ; dans le dialogue ordinaire il reste « Annuler » (`common-cancel`). Le bouton « Créer un avoir » de la page **reste offert et actif** (la fenêtre est l'endroit où l'on lit la règle ; le masquer ne dirait rien). Le serveur n'est jamais appelé dans ce cas ; son refus reste inchangé, filet des autres cas.
- **D2.** Une clé neuve, `credit-notes-blocked-settled-body`, dans les quatre catalogues (bloc `credit-notes-*`, à côté de `credit-notes-confirm-body`), et son repli dans `+page.svelte`.
- **D4 (Q1, décision de l'orchestrateur, 2026-12-08).** Le bouton de confirmation d'un avoir possible prend `variant="destructive"`, comme « Dévalider » (`+page.svelte:1409`) : l'issue le demande, aucun texte neuf, un seul bouton.
- **D3.** `credit-notes-confirm-body` : en français seulement, « il contre-passe l’écriture de cette facture » devient « il passe l’écriture inverse de celle de cette facture » (langage clair demandé par l'issue ; DE, IT et EN le disent déjà simplement). Le reste du texte est inchangé.

### Textes proposés

- **fr-CH** : « Un avoir n’est pas possible : cette facture porte un règlement ou un solde. Annulez-les d’abord dans la liste « { $list } » de cette page ; si l’un d’eux ne peut pas s’annuler, la liste en donne le motif. »
- **de-CH** : « Eine Gutschrift ist nicht möglich: Diese Rechnung hat eine Zahlung oder eine Ausbuchung. Stornieren Sie diese zuerst in der Liste « { $list } » auf dieser Seite; lässt sich eine davon nicht stornieren, nennt die Liste den Grund. » (guillemets « » comme le catalogue ; à confirmer au catalogue au développement)
- **it-CH** : « Una nota di credito non è possibile: questa fattura ha un pagamento o un saldo. Annullali prima nell’elenco «{ $list }» di questa pagina; se uno di essi non può essere annullato, l’elenco ne indica il motivo. » (impératif à la deuxième personne, comme « annulla prima » du catalogue)
- **en-CH** : « A credit note is not possible: this invoice has a settlement or a write-off. Cancel them first in the “{ $list }” list on this page; if one of them cannot be cancelled, the list gives the reason. »
- `$list` = `invoices-settlements-title` (seul argument).
- `credit-notes-confirm-body`, fr-CH : « Un avoir total sera créé et comptabilisé immédiatement : il passe l’écriture inverse de celle de cette facture (le solde du client revient à zéro) et la facture passe au statut « annulée ». Cette action est définitive. Continuer ? »

## Critères d'acceptation

1. **Facture avec au moins un règlement listé** (en partie, soldée, règlement groupé, solde du reste seul, règlement rapproché) : le dialogue affiche l'avis, **sans** « le solde du client revient à zéro » ; il ne porte pas `invoice-credit-note-confirm` ; `createCreditNote` n'est jamais appelé. Rouge sur `main`.
2. **L'avis nomme le titre de la liste tel qu'elle l'affiche** : le test lit le titre sur la liste rendue (`invoice-settlements`) et le retrouve dans l'avis ; l'avis ne nomme aucun bouton. Le bouton de fermeture dit « Retour ».
3. **Facture sans règlement** : dialogue et confirmation inchangés (D3 près) ; l'avoir se crée.
4. **Cas où le signal se tait** (liste vide malgré `paidAt`, liste non chargée) : dialogue ordinaire, et un refus 409 `CREDIT_NOTE_INVOICE_SETTLED` s'affiche toujours dans `invoice-credit-note-error` (test existant `invoice-settlements-page.test.ts:234-251`, assertions inchangées).
5. **Après l'annulation du dernier règlement** depuis la page, la liste est relue et le dialogue redevient ordinaire (le signal se calcule, il ne se mémorise pas).
6. **Quatre locales** : la clé existe partout, mêmes variables ; repli Svelte égal au catalogue fr-CH ; gardes i18n du frontend et G9/G13 verts.
7. **Mutations** (§ T1) : chacune fait rougir au moins un test.
8. **Manuel** : § T4. **Notes de version** : ci-dessous. Serveur, API, migrations : inchangés.

## Tâches

*Test rouge d'abord, commité rouge, puis le correctif.*

- **T0. Reprise et recoupement avec l'Epic 95** (`epic/95-tableau-de-bord`, prêt pour la même release, lu à `19c011d6a`). Sur la même page `invoices/[id]/+page.svelte` il ne change qu'une ligne, le repli de `invoice-validate-confirm-body` (`:2100-2105`, 95-2) ; sur les catalogues, le bloc `invoice-*` et d'autres blocs, **pas** `credit-notes-*`. **L'Epic 94** (`epic/94-nettoyage-issues-simples`, lu à `3230654e0`) touche aussi la page (lignes 32, 84, 1154-1164, 1663-1805 : replis de libellés) et les quatre catalogues, mais aucune ligne `credit-notes-*` ni aucune ligne du bouton ou du dialogue d'avoir (diff relu). Zéro chevauchement de lignes ; textes de deux dialogues voisins (« Valider », « Créer un avoir »), cohérents (le nouveau texte de validation cite l'avoir parmi ce qui retient). Reprendre `main`/l'epic avant le développement, rejouer l'ordre des fusions à la branche de release ; le second arrivé résout en gardant les deux côtés.
- **T1. Tests rouges** (`invoice-settlements-page.test.ts`, bloc « créer un avoir sur une facture réglée », et un test de rendu pour la facture sans règlement) : AC 1 à 5. Les deux tests existants `:222-232` (bouton présent) restent verts ; le test `:234-251` (refus du serveur) change de fixture : liste vide malgré `paidAt`, pour prouver l'AC 4. **Mutations jouées** : (a) signal toujours faux ; (b) signal toujours vrai (facture sans règlement bloquée) ; (c) confirmation toujours rendue ; (d) titre de la liste en dur au lieu de l'argument ; (e) *retirée* (le signal ne lit plus `settlementsLoaded`) ; (f) `settlements.length > 0` remplacé par `invoice.paidAt` (casse le « réglée en partie »). Les tests attendent l'affichage de la liste `invoice-settlements` avant d'ouvrir le dialogue ; un test vérifie le bouton « Retour » à l'avis et `variant="destructive"` de la confirmation (classe du bouton) sur la facture sans règlement.
- **T2. Correctif.** `$derived` du signal (`settlements.length > 0`), bascule du corps, de la confirmation et du libellé du bouton de fermeture du dialogue (`:2276-2315`), `variant="destructive"` sur la confirmation ; mettre à jour le commentaire `:1353-1359` et celui de `:1378` (l'écran lit désormais la liste, il ne rejoue pas la règle) ; ne pas toucher `confirmCreateCreditNote` ni le serveur.
- **T3. Propagation.** Greper `credit-notes-confirm-body`, `CREDIT_NOTE_INVOICE_SETTLED`, `invoice-credit-note-button` et « solde du client revient à zéro » (catalogues, replis, tests, E2E `credit-notes.spec.ts`, `invoice-comment-lines.spec.ts`, manuels des quatre langues, brochure et site) ; l'E2E ne clique « Créer un avoir » que sur une facture sans règlement : à confirmer.
- **T4. Manuel** (`facturation.tex`, § *L'avoir*, `sec:avoirs`), langage clair. **R381** alignée sur le texte de la fenêtre : « Kesh refuse un avoir tant que la facture porte un règlement ou un solde, même partiel. La fenêtre « Créer un avoir » le dit avant la confirmation et renvoie à la liste « Règlements » de la fiche, où l'on annule d'abord le règlement ou le solde ; si l'un d'eux ne s'annule pas (rapproché, période close…), la liste en donne le motif (§\ref{sec:annuler-reglement}). » **Une règle neuve, courte, R468** (R468 à R467 sont pris par l'Epic 98, premier numéro libre R468), qui renvoie à R333 (« Une facture Payée sans règlement à la liste n'a rien à annuler ») : « Une facture \emph{Payée} sans règlement à la liste refuse aussi l'avoir ; la fenêtre ne le dit qu'au refus. » (angle mort 1). Phrase d'ouverture « le solde du client revient à zéro » : vraie sans règlement, inchangée. PDF aplati avant de greper à la revue ; aucun PDF commité. Les trois autres langues du manuel ne sont pas encore traduites.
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

Production : `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (signal, dialogue, commentaires) ; catalogues `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` (une clé, un texte fr) ; manuel `docs/manual/fr/chapitres/utilisateur/facturation.tex`. Tests : `invoice-settlements-page.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal` recompté depuis la source après l'ajout des sites `i18nMsg`). Module de production : `frontend/src/routes/(app)/invoices` + `kesh-i18n` (catalogues). **Aucun fichier Rust de logique, aucune migration.** Recoupements : Epic 95 (voir T0) ; Epic 91 (menus : aucune ligne commune relevée) ; contributeur (TVA) : `invoices/[id]/+page.svelte` à confirmer sur ses branches avant le développement.

## Questions au Project Lead (tranchées)

- **Q1.** Bouton de confirmation « en couleur d'avertissement » : **fait dans la story** (D4), `variant="destructive"` comme « Dévalider », sans texte neuf (décision de l'orchestrateur, l'issue le demande).
- **Q2.** Texte propre pour une facture marquée payée sans ligne de règlement : **non**, le manuel suffit (R468).

## Change Log

- 2026-12-08 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted`. Validation P1 à lancer (`96-11-validation-prompt-p1.md`, Opus).
- 2026-12-08 — Validation P1 (Opus, `087b7fb79`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 6 LOW, validation terminée. Les six LOW corrigés en un lot : L1 texte raccourci (seul `$list` en argument, quatre langues, AC 2 et mutation (d) suivent) ; L2 bouton de fermeture « Retour » (`common-back`) à l'avis ; L3 signal = `settlements.length > 0`, mutation (e) retirée, tests qui attendent la liste ; L4 Epic 94 relevé, sans chevauchement, marqueurs du manuel à partir de R459 ; L5 `i18n-keys.test.ts` aux fichiers touchés ; L6 règle neuve courte renvoyant à R333, R381 alignée. Q1 faite (D4), Q2 non. Statut `ready-for-dev`.
- 2026-12-09 — **Revue P2 ciblée** (Sonnet, commits `3810884cf..84fa79c54`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 0 LOW sur la remédiation, boucle terminée. Le même défaut (message d'erreur périmé à la réouverture) est confirmé dans quatre autres dialogues de la page, antérieurs à la story : issue #1990. Gate complet et E2E complet à suivre.

## Dev Agent Record

*Développement du 2026-12-08 (agent de développement, Opus 5.5). Journaux : `kesh-gate-logs/s96-11/` (hors dépôt). Commits : tests rouges `6a07863af`, correctif `3fb0025a0`.*

**Fait.**
- **T1.** `invoice-settlements-page.test.ts` : sept tests rouges sur `main` (journal `rouge.log` : `7 failed | 32 passed`), dont un par fixture de l'AC 1 (en partie sans `paidAt`, payée, solde seul, rapproché), le titre de la liste (AC 2), « Retour » (L2) et le dialogue ordinaire avec confirmation `destructive` (AC 3, Q1) ; AC 4 (liste vide, liste en échec) et AC 5 (relecture après annulation) verts d'emblée par construction, ils gardent le comportement. Le test du refus du serveur change de fixture (liste vide malgré `paidAt`). Les tests attendent la liste `invoice-settlements` avant d'ouvrir le dialogue (L3) et lisent `document.body` (le dialogue est hors du conteneur).
- **T2.** `creditNoteBlockedBySettlement = $derived(settlements.length > 0)` ; le corps, la confirmation et le libellé du bouton de fermeture du dialogue en dépendent ; `variant="destructive"` sur la confirmation (D4) ; `data-testid="invoice-credit-note-close"` sur le bouton de fermeture (la garde `e2e-selecteurs-traduits` interdit de le viser par son libellé) ; commentaires `:1353` et `:1378` mis à jour. `confirmCreateCreditNote` et le serveur : intacts.
- **T3.** Grep de `credit-notes-confirm-body`, `CREDIT_NOTE_INVOICE_SETTLED`, `invoice-credit-note-button`, « solde du client revient à zéro » : catalogues, replis, tests, E2E, manuel, CHANGELOG (entrée historique non touchée), brochure et site (rien). Les E2E `credit-notes.spec.ts`, `invoice-comment-lines.spec.ts` et `credit-note-unknown-outcome.spec.ts` ne cliquent « Créer un avoir » que sur une facture sans règlement : confirmé, verts.
- **T4.** Manuel `facturation.tex` : R381 réécrite (alignée sur l'avis), R468 neuve (renvoie à R333 par `\S\ref{sec:lettrage-facture}`, label posé sur la sous-section « Le lettrage d'une facture soldée », qui porte R333). Aucun PDF commité.
- **Catalogues** : `credit-notes-blocked-settled-body` (un seul argument, `$list`) dans les quatre locales ; `credit-notes-confirm-body` fr-CH : « il passe l'écriture inverse de celle de cette facture ». Allemand : guillemets « » comme les clés voisines du catalogue ; italien : impératif de deuxième personne, comme « annulla prima » du catalogue.
- **L5.** `i18n-keys.test.ts` : `sitesTotal` 4280 -> **4283** (+3 : `credit-notes-blocked-settled-body`, `invoices-settlements-title` en argument, `common-back`), confirmé par la garde (vitest complet vert).
- **E2E ajouté** (`invoices-settlement-cancel.spec.ts`) : sur une facture réglée par l'API, l'avis, « Retour » qui ferme, puis, le règlement annulé, la confirmation ordinaire.

**Écart à la fiche.** Aucun constat faux au code. Le signal `settlements.length > 0` rend `settlementsLoaded` inutile (L3). Dans la liste de tests, « Retour » et « Annuler » se cherchent dans le dialogue (`within`) : la page porte aussi un bouton « Retour ».

**Sept mutations (a, b, c, d, f, g, h ; la e est retirée), vues rouges puis restaurées par `git checkout` et `touch`, arbre propre ensuite (`git status --porcelain` vide).**

| Mutation | Tests rouges |
|---|---|
| (a) signal toujours faux | 6 |
| (b) signal toujours vrai | 4 |
| (c) confirmation toujours rendue | 4 |
| (d) titre de la liste en dur | 1 |
| (e) retirée (L3) | - |
| (f) `invoice.paidAt` à la place de la liste | 4 |
| (g) bouton de fermeture toujours « Annuler » | 1 |
| (h) confirmation sans `destructive` | 1 |

**Contrôles** (sous `scripts/mem-guard.sh`) : `npm run check` 0 erreur (30 avertissements préexistants, 4 fichiers) ; `lint-i18n-ownership` PASS ; `test:unit` 393 fichiers, 7044 tests verts (dont `invoice-settlements-page.test.ts` : 39) ; `npm run build` vert ; `cargo test -p kesh-i18n` 43 verts ; E2E ciblé (backend et base à moi, port 3961, base jetable de la recette de `docs/testing.md`) : `invoices-settlement-cancel`, `credit-notes`, `credit-note-unknown-outcome`, `invoice-comment-lines` : 7 verts, 1 sauté (captures de la 75, `KESH_CAPTURE_DIR`). Non lancés, à l'orchestrateur : gate complet (dont `textes_coherents` G9, G13), E2E complet.

**Captures** (`kesh-gate-logs/s96-11/`, thème clair, base E2E jetable, regardées une à une) : `1-sans-reglement.png` (dialogue ordinaire, « Annuler » + « Créer un avoir » en rouge) ; `2-en-partie.png`, `3-payee.png`, `4-solde.png` (l'avis, sans confirmation, « Retour » seul ; en arrière-plan, la liste « Règlements ») ; `5a-rapproche-avis.png` et `5b-rapproche-liste.png` (avis, puis la liste avec le motif et « Annuler le rapprochement ») ; `6-refus-serveur.png` (liste vide, dialogue ordinaire, le refus 409 du serveur dans l'encadré rouge). **Les captures 5 et 6 utilisent une réponse de liste simulée par interception** (un rapprochement réel est un autre parcours ; la liste vide malgré un règlement ne se produit pas en vrai).

**Restes.** Le backend lancé est arrêté (PID). La base `kesh_96_11` et `/tmp/kesh-e2e-9611/` sont à supprimer par l'orchestrateur (la suppression m'a été refusée). `node_modules` du worktree et `target/` créés par moi ; `frontend/build` ignoré par git.

## Change Log (suite)

- 2026-12-08 — Développement terminé, statut `review` : T1 à T4 faits, huit mutations vues rouges (e retirée), contrôles ciblés verts, captures regardées. Prompt de la revue P1 : `96-11-review-prompt-p1.md`. Gate complet et E2E complet : à l'orchestrateur.
- 2026-12-09 — **Terminée.** Gate commun aux 96-7 à 96-11, sur `story/96-lot-commun`. Rust et frontend à la tête `1a7b09ffb`, sur la station : 7520 tests Rust passés, 0 échec, 24 ignorés (306 groupes) ; 7097 tests Vitest, `check`, `lint-i18n-ownership` et `build` verts. E2E complet sur le serveur d'exécution à `714892519` : 660 passés, 22 ignorés ; échecs : les sept de la KF-029 et `supplier-documents.spec.ts:183` (délai de 5 s dépassé sous charge, fichier rejoué trois fois, 30 tests sur 30 verts). Entre les deux têtes, une seule ligne de production change (`crates/kesh-api/src/exports/mod.rs`, une republication inutilisée retirée) ; l'E2E ne s'est pas rejoué sur `1a7b09ffb` seule, celui de la release la couvre.

## Remédiation de la revue P1 (2026-12-09)

*Revue P1 (Opus, `3810884cf`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 4 LOW, corrigés en un lot.*

- **L1.** R468 renvoyait à `sec:annuler-reglement` alors que R333 vit dans la sous-section suivante, « Le lettrage d'une facture soldée », sans label : label `sec:lettrage-facture` posé sur cette sous-section, R468 y renvoie ; Dev Agent Record corrigé (T4).
- **L2.** R459 à R467 sont pris par l'Epic 98 (`epic/98-socle-interface`, `story/98-3-gabarit-de-page`) ; plus haut marqueur relevé par `git grep` sur ces deux branches, sur `epic/94-…`, `epic/95-…` et `origin/main` : R467. Nouvelle règle du manuel : **R468** (`.tex`, T4, Q2).
- **L3.** « Retour » / « Annuler » fermait le dialogue sans effacer `creditNoteError` : le refus du serveur réapparaissait à la réouverture. Test rouge d'abord (1 rouge sur 40), puis le bouton efface l'erreur à la fermeture, comme `onOpenChange`. **Même défaut ailleurs sur la page, non corrigé** (hors périmètre, à tracer en issue par l'orchestrateur) : le bouton « Annuler » des dialogues de re-gel du PDF (`refreezeOpen`), de suppression (`deleteOpen`), de dévalidation (`unvalidateOpen`) et de validation (`validateOpen`) ferme sans effacer `refreezeError`, `deleteError`, `unvalidateError`, `validateError`, alors que leur `onOpenChange` les efface. L'erreur n'y est effacée qu'au prochain envoi.
- **L4.** Sept mutations jouées (a, b, c, d, f, g, h), non huit : la phrase « huit mutations » du Change Log du 2026-12-08 était fausse à sa date, la valeur vivante est au Dev Agent Record ; commentaire de `sitesTotal` sans « à confirmer ». Dans le manuel, la phrase de R381 passait la limite de 25 mots (26) : coupée en deux (`scripts/langage-clair.py`, section de l'avoir : plus longue phrase 22 mots, 0 dépassement, 0 terme à éviter).
- Prompt de la passe ciblée : `96-11-review-prompt-p2-ciblee.md` (Sonnet).

