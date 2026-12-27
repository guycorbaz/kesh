# Story 119-4 : lots de paiement, imports et rapprochement (lot de 10 bugs simples)

Status: review

*Fiche rédigée le 2026-12-27 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `51c57eb72` (branche `epic/119-bugs-simples`, code identique à `main` `d739ad788`) et à `origin/story/116-6-nom-du-payeur` (`8dbace3cd`) pour le rapprochement. Fichier d'epic : `_bmad-output/planning-artifacts/epic-119-bugs-simples.md`, § *119-4*. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.30.0 (provisoire). Frontend seulement : ni Rust, ni migration, ni changement d'API, ni code de TVA.*

## Story

En tant que comptable qui paie, importe et rapproche,
je veux que l'écran dise quand sa liste est périmée et ne perde ni ma saisie ni mon curseur,
afin de ne pas refaire un geste déjà fait.

## Base de développement

**Les dix sections se développent sur `epic/119-bugs-simples`, sans attendre la 116-6** (décidé par l'orchestrateur le 2026-12-27). Elle sort en v0.31.0, cet epic en v0.30.0 : attendre retirerait trois bugs de l'objectif. Nos tests des trois fenêtres vont dans des fichiers neufs ; les loyers y ajouteront `details: ''` en reprenant `main`.

Ce que la 116-6 change, lu à `8dbace3cd` :

- `ReconciliationProposals.svelte` (panneau de choix, réponses gardées à la relecture) et `matching.rs` : cette fiche n'y touche pas ;
- les trois fenêtres (`LinkSettlementModal`, `ManualMatchModal`, `TransactionSplitModal`) : **inchangées**. Leurs trois `.test.ts` gagnent une ligne, `details: ''`, devenue obligatoire dans `transaction` ;
- cette branche porte aussi les Epics 70, 72 et 80 : elle entre dans `main` avec les loyers, en v0.31.0.

## Comment lire cette fiche

- **Une section par issue, indépendante**, sauf § 1 et § 2 (même page).
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.

Chemins : `R` = `frontend/src/routes/(app)` ; `L` = `R/payment-batches/+page.svelte` ; `F` = `frontend/src/lib/features`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #2139 | P4 | `L`, quatre catalogues |
| 2 | #2229 | P3 | `L` |
| 3 | #916 | P4 | aucun : manuel |
| 4 | #947 | P4 | `R/supplier-invoices/+page.svelte` |
| 5 | #1012 | P4 | `R/supplier-invoices/import/+page.svelte` |
| 6 | #2230 | P4 | `F/journal-entries/AccountAutocomplete.svelte`, `F/reconciliation/GapTreatmentPanel.svelte` |
| 7 | #999 | P4 | `F/reconciliation/` : `reconciliation-counterparties.ts`, `CounterpartyClaimNotice.svelte`, les deux fenêtres qui l'emploient |
| 8 | #1412 | P4 | `F/reconciliation/LinkSettlementModal.svelte` |
| 9 | #1417 | P4 | `F/reconciliation/ManualMatchModal.svelte` |
| 10 | #1418 | P4 | `F/reconciliation/TransactionSplitModal.svelte` |

## § 1 — #2139 : la relecture après une réponse perdue échoue sans un mot

**Défaut.** `L`, `submit()` : `void load(0).catch(() => {})`. L'avis dit que le lot, s'il existe, est dans la liste ; si la relecture a échoué, la liste est périmée et rien ne le dit.

**Ce n'est pas un P1** : une facture déjà dans un lot créé est refusée à l'envoi (`payment_batches.rs:640`, `ALREADY_IN_GENERATED_BATCH`). Un second lot ne la paie pas deux fois.

**Correctif.** Dans ce `catch`, poser l'avis de page existant : `pageErrorOffset = 0` et `pageError` = « La liste des lots n'a pas pu être relue : un lot créé peut ne pas y figurer. » (clé neuve `payment-batches-reread-error`, quatre catalogues). Son bouton *Réessayer* appelle déjà `goToPage(0)`, permis quand l'écran est figé : seule la pagination est bloquée. Récrire le commentaire qui assume le silence.

**Test rouge** (`payment-batches-pagination.test.ts`, montage de « réponse perdue ») : création sans réponse, relecture rejetée. Attendu : l'avis d'issue inconnue **et** l'avis de liste ; *Réessayer* relit la page 1 et le lève ; le formulaire reste figé.

**Manuel** (`factures-fournisseurs-et-paiements.tex:968-976`, *Réponse perdue*) : « Si cette relecture échoue, un avis le dit et propose *Réessayer*. »

## § 2 — #2229 : le focus se perd à chaque changement de page

**Défaut.** `L:503` : `{#if loading || pageLoading}` démonte la liste et sa pagination. Le bouton qui avait le focus quitte la page.

**Correctif.** `{#if loading || (pageLoading && batches.length === 0)}` : la page précédente reste affichée pendant la lecture, comme aux factures. `aria-busy={pageLoading}` sur le tableau. `Pagination` gère déjà le bouton qui s'éteint.

**Test rouge** : focus sur *Suivant*, clic, réponse. Attendu : `document.activeElement` est un bouton de la pagination, jamais `body`. **À adapter** : `payment-batches-pagination.test.ts`, cas « (i) réponse perdue : load(0) avant load(50) », qui attend « Chargement… » à l'écran ; attendre `aria-busy` à la place.

**Manuel** : rien.

## § 3 — #916 : une facture validée ailleurs pendant la lecture peut manquer

**Défaut.** `fetchOpenInvoices` (`L:168-180`) lit par pages de 200. Une autre session qui paie ou annule entre deux pages décale la suite.

**Décision de la fiche : manuel, pas de code.** Il faut plus de deux cents factures à payer **et** un autre utilisateur au même instant ; rien n'est faux dans les comptes, et recharger la page suffit. C'est la règle des cas rares du 2026-12-04. Le fichier d'epic proposait une relecture bornée : elle ne verrait pas une facture sortie et une autre entrée, le total étant le même.

**Manuel** (même fichier, création d'un lot) : « Si un collègue valide, paie ou annule des factures pendant que vous ouvrez cette page, une facture peut manquer à la liste : rechargez la page. »

## § 4 — #947 : une espace tapée dans la recherche disparaît

**Défaut.** `R/supplier-invoices/+page.svelte:115-118` : un blanc seul retire `q` de l'adresse, l'effet recopie l'adresse vide dans le champ, et l'espace s'efface sous le doigt.

**Correctif.** L'effet ne recopie que si les deux textes diffèrent **une fois rognés**. Lire `searchInput` par `untrack`, sans quoi l'effet dépend de la frappe.

**Test rouge** : taper une espace, laisser passer le délai : le champ garde l'espace, aucune recherche filtrée. Témoin : *Retour* du navigateur vers `?q=acme` remplit toujours le champ.

**Manuel** : rien. Les deux autres points de l'issue durent quelques millisecondes : angles morts.

## § 5 — #1012 : un document retiré pendant un import se dit mal

**Défaut.** `R/supplier-invoices/import/+page.svelte:290` : `discardedHere = []` à la **fin** de `runImport` oublie un retrait fait pendant l'import. Le rapport dit alors « n'est plus dans la liste » au lieu de « retiré ».

**Correctif.** Déplacer la ligne au début de `runImport`, avec `report = null`.

**Test rouge** : import retenu, retrait d'un document, réponse qui le donne en doublon : la ligne dit « retiré ». Témoin : un second import repart de zéro.

**Manuel** : rien.

## § 6 — #2230 : le premier Échap ne fait rien

**Défaut.** `AccountAutocomplete.svelte:467-476` : Échap est absorbé dès que `open` est vrai. Or un champ qui porte déjà un compte prend le focus avec `open` vrai et une liste **vide** : rien n'est affiché, et il faut appuyer deux fois pour fermer le panneau.

**Voulu.** Un champ intact laisse passer Échap. **Un texte en cours de frappe l'absorbe**, même s'il ne correspond à aucun compte : sinon, abandonner une recherche fermerait *Éclater* ou *Écriture manuelle* avec toute leur saisie.

**Correctif.** Absorber si `listeVisible || (open && draft !== null)`, au lieu de `open`. Le reste de la branche ne change pas : le second Échap passe, comme aujourd'hui. Récrire le commentaire « Liste fermée : Échap reste à qui l'attend » : c'est la liste **affichée** ou le texte en cours qui compte.

**Et le panneau « Traiter l'écart »**, le cas que l'issue cite. `GapTreatmentPanel.svelte:150-174` a son propre drapeau, `escapeClosesList` : il avale Échap tant que le champ porte `aria-expanded="true"`, vrai dès que `open` l'est, liste vide comprise. Corriger le champ seul n'y changerait rien. **Retirer le drapeau**, `onKeydownCapture` et `onkeydowncapture` : ils supposaient que le champ laisse remonter Échap, ce qui est faux depuis la 85-4b. Quand le champ absorbe la touche, `stopPropagation` l'empêche d'atteindre le panneau ; quand il la laisse passer, le panneau doit se fermer. `onKeydown` garde `stopPropagation`, puis `onCancel`. L'en-tête du fichier (`:15-16`) ajoute le texte en cours.

**Les autres hôtes n'ont rien à changer** (inventaire des dix composants qui rendent `<AccountAutocomplete`, au 2026-12-27) :

| Hôte | Qui reçoit Échap |
|---|---|
| `GapTreatmentPanel` | lui-même, avec son drapeau : corrigé ici, **seul lecteur d'`aria-expanded`** du frontend |
| Page des articles | `PagePanel`, qui lit `defaultPrevented` |
| `ManualMatchModal`, `TransactionSplitModal`, `GroupSettlementModal`, `VatReturnSettleDialog` | la fenêtre, qui écoute `document` : arrêtée par `stopPropagation` |
| `JournalEntryForm`, `ConversionAssistant`, `VatAssistant`, `InvoiceForm` | personne : aucun ne capte Échap |

**Test rouge** (`AccountAutocomplete.test.ts`) : champ avec un compte retenu, focus, Échap : l'événement passe. Témoins gardés : `:84-118` (liste affichée : absorbé). **Témoin neuf** : « zzz » tapé, aucune liste : le premier Échap est absorbé et n'atteint pas `document`, le second passe.

**Au panneau** (`GapTreatmentPanel.test.ts`), trois cas ; le premier remplace `:159-172`, qui écrit le défaut :

- compte proposé, focus dans le champ intact : **un seul** Échap appelle `onCancel` ;
- « 69 » tapé, liste affichée : le premier ferme la liste, le second le panneau ;
- « zzz » tapé, aucune liste : le premier n'appelle pas `onCancel`, le second l'appelle.

La 116-6 change une autre ligne de ce fichier de test ; ni elle, ni la TVA, ni l'Epic 41 ne changent les deux composants.

**Manuel** (`reconciliation-bancaire.tex:118`) : « Échap dans la liste ouverte du choix du compte ne ferme que cette liste » devient « Échap ferme d'abord la liste ouverte du choix du compte ; si un texte est en cours de frappe, même sans liste, le premier Échap ne ferme pas le panneau ; un second le ferme ». `rapports-comptables.tex:885` décrit le champ de code TVA : inchangé.

## § 7 — #999 : l'avis « débiteurs » s'affiche sur un remboursement

**Défaut.** `CounterpartyClaimNotice` suit le seul rôle du compte. Un remboursement à un client reçoit le conseil d'un paiement de client.

**Voulu** (levé par Guy le 2026-12-27). Aucun avis pour une **sortie** sur les débiteurs, ni pour une **entrée** sur les créanciers.

**Correctif.** Une seule règle, dans `reconciliation-counterparties.ts` : `claimNoticeRole(accounts, accountId, montantTransaction)`, qui rend le rôle ou `null`. Le sens est celui de la **transaction**, non de la ligne d'un éclatement. Trois appelants : le composant, *Écriture manuelle* (`:198`), et **la rangée d'*Éclater*** (`TransactionSplitModal.svelte:463`), qui teste aujourd'hui `claimRoleOfId` : sans elle, une rangée vide resterait.

**Test rouge** (fichier neuf `claim-notice-sens.test.ts`) : quatre cas (débiteurs et créanciers, entrée et sortie), et *Éclater* sans rangée vide pour un remboursement.

**Manuel** (`reconciliation-bancaire.tex:177`) : la phrase « L'avis ne suit que le rôle du compte, jamais son numéro » devient fausse. La récrire : « L'avis suit le rôle du compte, jamais son numéro, et le sens de la transaction : il ne s'affiche pas pour un remboursement, c'est-à-dire une sortie sur le compte débiteurs ou une entrée sur le compte créanciers. » La fin (« un compte … auquel ce rôle n'est pas attribué n'avertit pas ») reste.

## § 8 à § 10 — #1412, #1417, #1418 : fermer une fenêtre pendant l'envoi

Un commit par fenêtre.

**Défaut.** Pendant l'envoi, *Annuler* est grisé mais Échap, la croix et un clic à côté ferment la fenêtre. On en rouvre une autre : la fin du premier envoi la ferme et relit la liste (*Écriture manuelle*, *Éclater*), ou laisse la liste périmée (*Rattacher*, `LinkSettlementModal.svelte:178-185`). Aucune écriture n'est faussée.

**Correctif, la variante la plus simple** : la fenêtre **ne se ferme pas pendant l'envoi**. Le motif existe (`AccountFreezeDialog.svelte:66-68`), sur `Dialog.Content` :

```svelte
escapeKeydownBehavior={submitting ? 'ignore' : 'close'}
interactOutsideBehavior={submitting ? 'ignore' : 'close'}
showCloseButton={!submitting}
```

L'attente des en-têtes de chaque requête est bornée à 30 secondes, et *Rattacher* peut en enchaîner plusieurs. Ni le corps de la réponse ni le renouvellement de session (`doRefresh`) ne sont bornés : voir § *Angles morts assumés*. La « relecture différée » des issues est écartée. La garde de session de `LinkSettlementModal` et ses tests restent : ils couvrent la fermeture par la page.

**Test rouge** (un fichier neuf par fenêtre, `<fenêtre>-close-while-sending.test.ts`) : envoi retenu, Échap : `onOpenChange` n'est pas appelé, pas de croix ; envoi terminé en erreur : Échap ferme de nouveau.

**Manuel** (`reconciliation-bancaire.tex`, une fois pour les trois) : « Pendant l'enregistrement, ces fenêtres ne se ferment pas : attendez la réponse. »

## Recoupements

| Branche | Fichier commun | Suite |
|---|---|---|
| 116-6 | trois `.test.ts` de fenêtres, `GapTreatmentPanel.test.ts` | tests neufs dans des fichiers neufs ; § 6 : autre ligne |
| TVA | aucun fichier de production ; `VatCodeSelect.svelte` porte le même défaut que § 6 | ne pas y toucher ; à relever |
| **Epic 115** (contributeur, en cours) | `matching.rs`, `InvoiceForm.svelte`, page d'une facture | **aucun touché ici ; le second arrivé adapte**, à recontrôler à la clôture |
| TVA, Epics 41, 80, 116 | chapitres du manuel, catalogues | chacun son bloc |

## Tâches

- [x] 0. Rejouer les prémisses et les lignes citées.
- [x] 1 à 10. Une par section : test rouge, correctif, manuel, commit.
- [x] 11. Greper chaque symptôme : autre `.catch(() => {})` après une réponse perdue, autre fenêtre à `submitting` sans blocage d'Échap. Un site hors des fichiers ci-dessus se relève, il ne s'ajoute pas.
- [x] 12. Compteurs i18n (`i18n-keys.test.ts`, `notice-inventory.test.ts`) recomptés depuis la source.
- [x] 13. Recette visuelle, base de démonstration, captures hors du dépôt : les deux avis ensemble (§ 1), page de lots en cours de lecture (§ 2), « retiré » (§ 5), remboursement sans avis (§ 7), chaque fenêtre pendant l'envoi (§ 8 à § 10).
- [ ] 14. Gate frontend et E2E complets à la clôture ; `textes_coherents` lancé, non modifié.

## Notes de version (à reprendre au CHANGELOG)

- Lots de paiement : si la liste ne peut pas être relue après une réponse perdue, un avis le dit.
- Lots de paiement : le clavier garde sa place d'une page à l'autre.
- Factures fournisseurs : une espace tapée dans la recherche n'est plus effacée.
- Documents à traiter : un document retiré pendant un import est dit « retiré ».
- Champ de compte : Échap ferme le panneau dès le premier appui quand rien n'a été tapé et qu'aucune liste n'est affichée.
- Réconciliation : l'avis sur les comptes débiteurs et créanciers ne s'affiche plus pour un remboursement.
- Réconciliation : une fenêtre ne se ferme plus pendant l'enregistrement.

## Angles morts assumés

- § 4 : un tri lancé dans les millisecondes où la recherche part peut être écrasé ; « Aucune facture » peut paraître un instant.
- § 2 : si deux lectures de page se croisent, la plus ancienne peut ôter `aria-busy` un instant trop tôt ; la liste affichée reste la bonne.
- § 8 à § 10 : si le renouvellement de session ou le corps d'une réponse ne finit jamais, la fenêtre reste ouverte, sans croix ni Échap. Recharger la page la libère ; aucune donnée n'est faussée. Un délai sur `doRefresh` est un candidat à part (module partagé).
- § 1 : l'avis reste affiché pendant la relecture ; si *Réessayer* échoue avec le même texte, un lecteur d'écran ne le réannonce probablement pas. À l'œil, le bouton redevient seulement actif.

## Questions

Aucune. Q1 (attendre la 116-6 ?) est tranchée : non, voir § *Base de développement*.

## Change Log

- 2026-12-27 : fiche rédigée. Écarts avec le fichier d'epic : #916 au manuel seulement (cas rare) ; #1412, #1417 et #1418 par le blocage de la fermeture, sans jeton de session neuf.
- 2026-12-27 : validation P1 (Sonnet), 0/0/1/4, remédiée. M1 : au § 6, Échap reste absorbé tant qu'un texte est en cours, avec un témoin. L1 à L4 : base de développement tranchée, phrase du manuel récrite (§ 7), durée de l'attente, un angle mort (§ 2). Passe ciblée à suivre.
- 2026-12-27 : passe 2 ciblée (Opus) sur `1ef541723`, 0/0/1/1, remédiée. M1 : au § 6, le drapeau d'Échap de `GapTreatmentPanel` se retire, avec trois cas de test ; inventaire des dix hôtes du champ. L1 : la bonne phrase du manuel. Passe ciblée à suivre.
- 2026-12-27 : passe 3 ciblée (Sonnet) sur `509204ca5`, 0/0/0/1 : phrase du manuel (§ 6) corrigée, Échap n'efface pas le texte. **Validation terminée** : 0/0/1/4, puis 0/0/1/1, puis 0/0/0/1 (Sonnet, Opus, Sonnet).
- 2026-12-27 : développement (Opus 5.6). Tâche 14 partielle : gate et E2E complets à la clôture. Une ligne ajoutée aux Notes de version (#947).
- 2026-12-27 : revue P1 (Sonnet), 0/0/0/5, remédiée en un lot.
  - L1 : *Réessayer* reste affiché et garde le focus pendant la lecture (`aria-disabled`, non `disabled`, qui retire le focus) ; la lecture réussie passe le focus à la liste, sans défilement (l'en-tête fixe cachait les premiers lots). Vérifié dans Chromium.
  - L2 : tant que le formulaire est figé, un second échec redit « un lot créé peut ne pas y figurer ».
  - L3 : phrase fausse du § 8 corrigée, angle mort écrit.
  - L4 : le clic à côté est testé dans les trois fenêtres ; mutation rouge dans chacune.
  - L5 : la règle d'Échap est au manuel.
  - E2E `reconciliation-already-booked-reject` : le clic unique attend la couche de bits-ui. En passages alternés, 5 échecs sur 80 avant, 0 sur 80 après.
- 2026-12-27 : revue de code P2 ciblée (Opus 5.6) sur `7e2c73a40..68048b9a0`, 0/0/0/4, remédiée à la réunion du lot 2 (fusion dans la branche de la 119-3).
  - L1 : *Réessayer*, déjà affiché quand la réponse du lot se perd, relit la première page (test vu rouge). L2 : angle mort. L3 : le tableau qui reçoit le focus a un nom accessible (test vu rouge). L4 : le clic à côté est au manuel.
  - **Défaut des tests de fermeture, vu à la réunion.** Les contrôles de cette story ont tourné avec svelte 5.55.1 et vitest 4.1.3, non avec les versions du fichier de verrouillage (5.57.3 et 4.1.12). Avec celles-ci, le cas « clic à côté » échouait à chaque passage dans les trois fenêtres : le cas « Échap » finissait avant le minuteur de bits-ui, et la couche de sa fenêtre démontée restait inscrite. Échap attend maintenant la couche ; cinq passages verts, et les deux mutations (`escapeKeydownBehavior`, `interactOutsideBehavior`) rouges dans les trois fenêtres. Code de production inchangé.
  - Contrôles sur `0d73977e8` : `check`, `lint-i18n-ownership`, `build`, `fmt`, `clippy` de l'espace de travail, test de `controle-milestones.sh`, `shellcheck` verts ; `nextest` ciblé, 3815 tests verts (crates et binaires touchés, gardes) ; E2E ciblé, 75 verts sur 75 (18 fichiers). Vitest entier : 3 échecs sur 11254 (ceux-ci), corrigés en `35959410b`, qui ne change qu'une aide de test, dont les six cas passent (cinq passages). **Vitest entier et `check` n'ont pas été rejoués depuis** (station occupée) : à faire au gate commun. **N'ont pas tourné** : le gate Rust complet (`gate-ci.sh`), l'E2E complet, les captures, la construction des PDF. La revue de fusion reste à faire.

## Dev Agent Record

Développée le 2026-12-27 (Opus 5.6), un commit par issue sur `d87fd77ba`.

**Rouge.** Tests posés d'abord, production inchangée : 23 échecs sur 376, chacun pour la raison visée. Deux cas du § 6 (« 69 » et « zzz ») étaient déjà verts : ils tiennent le comportement gardé.

**Vert.** Vitest entier 11 061 tests verts (617 fichiers, après la revue P1) ; `check` sans erreur ; `lint-i18n-ownership` et `build` verts ; `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`, `kesh-i18n` et `kesh-db --lib le_manuel` : 178 tests verts. Ni gate complet ni E2E complet : ils se font à la clôture.

**Mutations.** Treize, toutes rouges, sources restaurées : § 1 avis retiré ; § 2 liste démontée, `aria-busy` figé ; § 4 recopie sans comparer, jamais de recopie ; § 5 remise à zéro retirée ; § 6 `listeVisible` seule, `open` seul ; § 7 sens inversé, rangée vide d'*Éclater* ; § 8 à § 10 `escapeKeydownBehavior` retiré. S'y ajoutent, après la revue P1, `interactOutsideBehavior` et `showCloseButton` dans chacune des trois fenêtres : six, toutes rouges.

**Tests existants adaptés.**
- `payment-batches-pagination.test.ts` : trois cas attendaient « Chargement… » pendant un changement de page ; ils lisent `aria-busy`.
- `ManualMatchModal.test.ts` et `TransactionSplitModal.test.ts` : quatre cas montraient l'avis « débiteurs » sur une **sortie**, ce que #999 supprime ; ils portent une entrée. Le contrôle « créanciers » d'*Éclater* devient un cas à part.
- Compteurs, relevés par leur garde : `i18n-keys` 5838 → 5839 ; `i18n-un-repli-par-cle` 604 → 605 ; `i18n-libelle-en-dur` 261 → 262 (revue P1). `notice-inventory` inchangé.

**Tâche 11, relevé, non corrigé.**
- Fenêtres qui ont un état d'envoi et se ferment encore par Échap : `GroupSettlementModal`, `CancelReconciliationDialog`, `ReminderSendDialog`, `ManualReminderDialog`, `DunningPauseDialog`, `SendEmailDialog`, `SettleInvoiceDialog`, et des fenêtres des pages comptes, utilisateurs, exercices, articles et factures. L'effet sur chacune n'a pas été établi.
- `VatCodeSelect.svelte` : même défaut d'Échap que le § 6 (TVA, non touché).
- Aucun autre `.catch(() => {})` après une réponse perdue.

**Conflits prévus.** 116-6 (fusion simulée) : `i18n-keys.test.ts` seul. À sa fusion, les quatre tests neufs du rapprochement devront recevoir `details: ''`. Mêmes lignes de compteur avec les autres stories de l'epic (119-1, 119-3, 119-6) et les Epics 80 et 118.

**Recette visuelle et E2E.** Captures avant et après de huit états, hors du dépôt ; relevés conformes (focus gardé, avis de liste, « retiré », aucun avis sur un remboursement, Échap et clic à côté sans effet pendant l'envoi, puis fermeture permise après un refus).

E2E ciblé (lots, documents à traiter, factures fournisseurs, réconciliation) : 132 verts, 2 sautés, **1 rouge**, `reconciliation-already-booked-reject.spec.ts:206`, le clic hors de la confirmation de rejet. Rejoué sur les deux builds : 6 échecs sur 127 avec la story (plus un délai dépassé à la connexion, sans rapport), 1 sur 126 sur la base (`d87fd77ba`). En passages alternés, 3 sur 80 contre 1 sur 80.
- **Cause** : le test cliquait avant que bits-ui n'inscrive la couche du dialogue ; le même état, couche absente et clic sans effet, a été observé dans un test unitaire. Le test attend maintenant cette couche, puis tire un seul clic : 0 échec sur 80, contre 5 sur 80 pour l'ancienne attente sur le même build.
