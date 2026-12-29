# Story 80-3 : solde de l'Epic 80 — la fiche et la liste des baux, finies

Status: review

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers). Validation terminée, deux passes (Change Log).*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issues, six (le plafond) : **#2239, #2236, #2237, #2243,
#2242, #2238**. Commits : `refs #N`, aucun mot-clé de fermeture. **Ni migration, ni règle métier, ni changement d'API.**
Release : celle des loyers. À développer **après la reprise de la 0.32.0** dans la branche des loyers.

## Récit

En tant que petit bailleur,
je veux créer mon premier bail depuis la liste vide, revenir à mes baux, voir l'état d'un bail et lire ses montants d'un coup d'œil,
afin de tenir mes baux sans chercher un bouton ni recompter des chiffres.

## État des lieux (relu au code)

Racines : **LF** = `frontend/src/lib/features/leases/LeaseForm.svelte` ; **LH** = `…/leases/lease-helpers.ts` ;
**fiche** = `frontend/src/routes/(app)/leases/[id]/+page.svelte` ; **liste** = `frontend/src/routes/(app)/leases/+page.svelte` ;
**ui** = `frontend/src/lib/components/ui`.

| Issue | Ce que fait le code | Lignes |
|---|---|---|
| #2239 | La liste vide dit « Aucun bail. », une aide et un lien vers les immeubles ; le bouton « Nouveau bail » n'est que dans l'en-tête. `EmptyState` n'a que `children` et sa doc exclut un bouton. | liste 261-279 ; `ui/empty-state/empty-state.svelte` |
| #2236 | La fiche a un `PageHeader` : ni retour vers la liste, ni état. La fiche d'un immeuble a déjà un retour, écrit sur place. La réponse porte `state` ; la liste le montre par `StatusBadge`, `leaseStateTone`, `leaseStateLabel`. | fiche 146-190 ; `leases/buildings/[id]/+page.svelte` 364-369 ; `leases.types.ts` 101, 146 ; liste 312-317 |
| #2237 | Le loyer et la garantie sont des `Input` ordinaires : à gauche, sans décimales posées. L'apostrophe est déjà lue (`classifyPriceInput`, `normalizePriceInput`). | LF 840-847, 1182-1191 ; LH 678-691, 752-756 |
| #2243 | « Fiche de bail enregistrée. », « créée. », « archivée. », « réactivée. » : aucun ne nomme le bail. | LF 450-454 ; fiche 100-104 ; fr-CH `messages.ftl` 8081-8086 |
| #2242 | L'avis du code TVA est un `<p>` de couleur écrite à la main. `Notice` a depuis le ton `attention`. L'autre avis de l'issue (doublon) n'existe plus : un refus de chevauchement l'a remplacé. | LF 1078-1085 ; `ui/notice/notice.svelte` 33 |
| #2238 | L'application intercepte Ctrl+S et émet `kesh:save` ; personne ne l'écoute. L'écriture manuelle a son propre raccourci. | `routes/(app)/+layout.svelte` 53-57 ; `JournalEntryForm.svelte` 1414-1427 |

## Décisions de la fiche

- **D1** — `EmptyState` reçoit un emplacement facultatif `action`, rendu sous le texte. Rien ne change pour ses autres emplois.
- **D2** — Un `DetailHeader` minimal dans `ui`, posé sur `PageHeader` : lien de retour, titre, aide, pastille, actions. Pas de
  menu « Plus » : la fiche d'un bail n'a qu'un geste. Il sert au bail **et** à l'immeuble, dont le retour écrit à la main
  disparaît. `PageHeader` reçoit un emplacement facultatif `status`, rendu à côté du titre : la pastille y va. Sa doc, qui exclut le
  retour, renvoie à `DetailHeader`. Le titre de `DetailHeader` est facultatif : sans lui, seul le lien de retour est rendu, pour le
  chargement et la lecture en échec (la fiche d'un immeuble le montre déjà alors). Le retour mène à `/leases`, comme *Annuler* : l'état de la liste quittée se retrouve par le retour du navigateur.
- **D3** — Un `AmountInput` minimal dans `ui`, sur `Input` : texte à droite ; à la sortie du champ, une saisie **claire**
  d'au plus deux décimales utiles se réécrit `1’250.00`. Une saisie vide, ambiguë (« 1.250 »), illisible, négative ou à plus
  de deux décimales reste **telle quelle** : son refus la montre. La saisie est jugée **sans ses blancs de bord**, comme à l'envoi. Rien ne se réécrit pendant la frappe.
  `ui` n'importe rien de `features/` : la lecture (`readJournalAmount` et ses expressions, `journal-entries/balance.ts` 90-125) passe dans
  `shared/utils`, et `balance.ts` la ré-exporte, si bien que ses appels ne changent pas. L'écriture emploie `formatSwissAmount`, qui existe.
- **D4** — Une fiche ouverte montre ses montants déjà sous cette forme (`formValuesFromLease`). Sinon, traverser le champ
  « modifierait » la fiche : `isDirty` compare les textes (LF 150), *Archiver* s'éteindrait et la page retiendrait l'utilisateur.
- **D5** — Ctrl+S sur la fiche ou la création d'un bail vaut un clic sur le bouton d'enregistrement. `LeaseForm` écoute
  `kesh:save` et retire l'écouteur au démontage. **D'abord les gardes** : sans effet en lecture seule, pendant un envoi, ou sous une
  fenêtre ouverte (un élément `[role="dialog"]` ou `[role="alertdialog"]` dans la page). **Ensuite seulement**, il rend le focus (les champs
  de contact et de compte finissent leur saisie) et appelle `requestSubmit()` : rendre le focus avant la garde jetterait un texte en
  cours sans rien enregistrer. Après un refus qui ne place pas lui-même le focus, il revient au champ quitté, s'il est encore là. La touche
  maintenue n'envoie qu'une fois : `routes/(app)/+layout.svelte` n'émet pas `kesh:save` quand `event.repeat` est vrai, mais retient toujours
  l'enregistrement de page du navigateur. `FormFooter` n'est pas créé.
- **D6** — Un toast nomme le bail par « locataire — objet » (`leaseUnitText`) : « Bail de { $tenant } — { $object } enregistré. »

## Critères d'acceptation

1. **Liste vide (#2239).** Aucun bail, sans filtre, rôle qui écrit : le vide porte un bouton du même libellé et de la même
   adresse que celui de l'en-tête. L'aide ne renvoie plus à un bouton placé ailleurs. Sous filtre, ou en *Consultation* : pas de bouton.
2. **Tous archivés.** La liste masque les baux archivés et dit « Aucun bail. » : le bouton y paraît aussi (angle mort A1).
3. **Retour (#2236).** La fiche d'un bail porte « Retour aux baux » au-dessus du titre, vers `/leases`, au clavier comme à la
   souris. Une fiche modifiée retient la navigation, comme pour *Annuler*.
4. **État (#2236).** La fiche porte la pastille d'état, du libellé et du ton de la liste, pour les quatre états. Elle suit
   *Archiver*, *Réactiver* et l'enregistrement sans recharger.
5. **Immeuble.** Sa fiche garde son retour (`building-back`) et ses boutons, rendus par `DetailHeader`. Le retour reste offert pendant le
   chargement et après une lecture en échec, sur les deux fiches. Un seul `<h1>` par page.
6. **Montants (#2237).** Loyer et garantie sont à droite. `1250` → `1’250.00` ; `1250.5` → `1’250.50` ; ` 1250 ` → `1’250.00` ; `1.250`, `abc`, `-5`,
   `12.3456` et le vide restent tels quels, avec le message d'aujourd'hui à l'envoi.
7. Le corps envoyé pour `1’250.00` est le même que pour `1250.00`. L'aperçu du loyer TVA comprise s'affiche toujours.
8. **Pas de fausse modification.** Ouvrir une fiche, traverser ses champs de montant avec Tab, puis partir : rien n'est
   retenu, *Archiver* reste actif.
9. **Toasts (#2243).** Création, enregistrement, archivage et réactivation nomment le locataire et l'objet, dans les quatre langues.
10. **Avis TVA (#2242).** L'avis du code TVA est un `Notice` de ton `attention`, au même texte et au même `data-testid`.
11. **Ctrl+S (#2238).** À la création et sur une fiche : un seul envoi, mêmes contrôles et mêmes messages que le bouton. Deux
    pressions rapides : un seul appel. *Consultation*, bail archivé, fenêtre ouverte : aucun appel,
    et le champ actif garde son texte. Après avoir quitté la fiche, Ctrl+S n'appelle plus rien.
    Touche maintenue : un seul appel. Refus du serveur : le focus revient au champ quitté, sauf si le refus désigne un champ.
12. La saisie d'une écriture garde son Ctrl+S, avec **un seul** envoi.

## Tâches

- [x] **T0 — Reprise.** Partir de la branche des loyers après la 0.32.0. Relire les lignes citées. Chercher si un autre epic a
  créé `DetailHeader`, `AmountInput` ou un écouteur de `kesh:save` ; si oui, l'employer.
- [x] **T1 — Tests d'abord, rouges** : `empty-state`, `detail-header`, `amount-input` (tests de composant) ; `LeaseForm.test.ts`
  (AC 6 à 12) ; `lease-helpers.test.ts` (D4) ; tests des pages liste, fiche et immeuble (AC 1 à 5).
- [x] **T2 — Composants** (AC 1, 3 à 6) : `EmptyState` et sa doc, `DetailHeader`,
  `PageHeader` (`status`, doc), `AmountInput` et la lecture partagée (D3) ; tous montrés sur `/design-system`.
- [x] **T3 — Liste** (AC 1, 2) : le bouton, et `leases-empty-hint` réécrite dans les quatre langues.
- [x] **T4 — Fiche et formulaire** (AC 3 à 11) : retour, pastille, montants, toasts, avis, Ctrl+S. Vérifier chaque lecteur d'un
  montant du formulaire : `new Big('1’250.00')` lève une exception. L'aperçu TVA n'est pas concerné, il lit le loyer du serveur (LF 220).
- [x] **T5 — Inventaires**, recomptés depuis la source : `sitesTotal` (`i18n-keys.test.ts`), `notice-`, `gabarit-`,
  `formulaires-inventory.test.ts`, `i18n-libelle-en-dur.test.ts`.
- [x] **T6 — Mutations**, chacune rouge : bouton sous filtre ; montant ambigu réécrit ; D4 retirée ; garde `submitting` ou
  `readonly` de Ctrl+S retirée ; garde de fenêtre retirée ; focus rendu avant la garde ; écouteur laissé au démontage ; `event.repeat` non lu ; focus non rendu après un refus ; saisie non rognée ; pastille figée à l'ouverture ; toast sans objet.
- [ ] **T7 — E2E** : `leases.spec.ts` — premier bail créé depuis la liste vide, enregistré par Ctrl+S, puis retour à la liste.
- [x] **T8 — Manuel**, `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` et `annexes.tex` (le `.tex` seul) :
  - R571 : le bouton de création est aussi dans la liste vide, pour qui peut créer ;
  - le retour de la fiche, sa destination et la perte des filtres (près de R1970) ; la pastille d'état (près de R572) ;
  - la mise en forme d'un montant à la sortie du champ, et ce qui n'est pas réécrit (près de R536 et R558) ;
  - annexes, tableau des raccourcis (« Ailleurs, n'a aucun effet ») : ajouter la fiche d'un bail, sans effet si
    le bail est archivé ou en *Consultation*.
  Prendre des numéros `% R…` libres au moment d'écrire.
- [ ] **T9 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt, avant et après : liste vide (rôle qui
  écrit, *Consultation*, sous filtre) ; fiche dans ses quatre états ; loyer et garantie ; avis TVA ; toast ; fiche d'un immeuble.
- [ ] **T10 — Gates** : ciblés pendant la boucle ; gate complet et E2E complet au dernier commit de code.

Cinq modules au plus : `features/leases` (et ses pages), la page de l'immeuble, `components/ui`, `kesh-i18n`, plus une ligne de `routes/(app)/+layout.svelte` et le manuel. La lecture d'un montant change
de fichier (`journal-entries` vers `shared`), sans changer de comportement.

## Issues de l'epic non retenues

| Issue | État | Raison |
|---|---|---|
| #2219 | **corrigée** (80-1c, 80-1d) | Listes en `NativeSelect`, dates en `DateInput`, 50 lignes par page (`LEASE_PAGE_SIZE`, LH 53) ; gardée par `LeaseForm.test.ts` 222 (« aucun champ de date natif ; toute liste est un `NativeSelect` »). À fermer quand les loyers entrent dans `main`. |
| #2300 | **corrigée** pour le bail (116-3) | `openOnFocus` (LF 559, 643), `LeaseForm.test.ts` 671-681. À fermer de même. |
| #2240 | présente | Adresses `/leases` : attend le menu par domaine, une décision. |
| #2241, #2244, #2245, #2247, #2299 | présentes | Au-delà des six ; un bailleur les remarquera moins. |
| #2246, #2218, #2333, #2334 | présentes | TVA : au contributeur de la TVA. |
| #2306 | présente | Décision du Project Lead du 2026-12-27 : pas pour l'instant. |

**Issues voisines** : #223 reste ouverte (les loyers en sont une part). #1832, #1371 et #881 (articles et prix datés) ne sont pas
corrigées ici ; un travail existe dans la branche de l'Epic 70, hors de celle-ci.

## Angles morts assumés

- **A1** — Un bailleur dont tous les baux sont archivés lit « Aucun bail. » avec le bouton de création. La case *Afficher les baux
  archivés* est sur la même page ; on n'interroge pas le serveur une seconde fois pour ce cas.
  La charte (TA5, Q6) réserve le bouton à « rien n'est enregistré » : écart assumé, à dire dans la PR qui ferme #2239.
- **A2** — Le lien de retour ne rend pas les filtres de la liste, comme *Annuler*.
- **A3** — Si le nom du locataire a changé ailleurs, le toast dit celui que le serveur vient de rendre.
- **A4** — Ctrl+S reste sans effet dans les autres formulaires ; le manuel le dit.
- **A5** — Ctrl+S pressé depuis un champ de contact ou de compte, puis refus général : le focus rendu au champ rouvre sa liste de choix. Rien
  n'est désigné ni changé ; Tab ou Échap la ferme. On ne simule pas de touche pour la refermer (revue, passe 1, L1).
- **A6** — La fiche d'un bail ne se relit pas si l'identifiant de l'adresse change dans la même page : aucun lien de l'écran n'y mène
  (celui de l'avis de chevauchement ouvre un nouvel onglet).

## Hors périmètre

`FormFooter`, `SelectField`, menu « Plus » ; les autres champs de montant de Kesh ; le contenu de la fiche ; la liste des immeubles vide
(même remède possible, sans issue : à ouvrir si le Project Lead le souhaite) ; tout le serveur.

## Questions

Aucune en suspens. Les trois pièces communes se font ici (réponse de l'orchestrateur, 2026-12-29). Contrôle fait : la charte (§ 13) les
compte « à créer » (`DetailHeader`, `AmountInput`) et n'a pas de bouton dans `EmptyState` ; aucune branche du dépôt ne porte de
`detail-header` ni d'`amount-input` dans `components/ui`.

## Notes de version

- La liste des baux vide propose *Nouveau bail*. La fiche d'un bail a un retour vers la liste et montre son état.
- Le loyer et la garantie s'écrivent sous la forme `1’250.00` quand vous quittez le champ.
- Ctrl+S enregistre la fiche d'un bail. Les messages de réussite nomment le locataire et l'objet.

## Change Log

- 2026-12-29 : revue de code, passe 2 ciblée sur `61ae9c637` (Haiku) : 0/0/1/3 rendus ; passe 1 : 0/0/0/3. Le MEDIUM (*Réactiver* offert
  sans bail lu) est **réfuté** : sans bail, `title` est absent et `DetailHeader` ne rend que le retour (`{#if title !== undefined}`) ; l'assertion
  écrite pour lui était verte avant tout correctif. Elle reste comme garde, sans changement de code. LOW appliqués : `retryLoad` sans effet
  pendant une lecture ; test du 404 à la première lecture ; Dev Agent Record corrigé (un seul test rouge d'abord). Changement d'identifiant
  dans la même page : angle mort A6.
- 2026-12-29 : revue de code, passe 1 complète (Sonnet) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW. L2 appliqué (avis et *Réessayer* quand la
  fiche d'un bail ne se lit pas) ; L3 appliqué (commentaire d'`amount-ambiguity.ts`) ; L1 assumé, angle mort A5.
- 2026-12-29 : **validation terminée**, deux passes complètes en contextes frais. Tendance : passe 1, 0/0/0/7 ; passe 2 (Opus), 0/0/0/3. Aucun
  finding au-dessus de LOW. Les trois LOW de la passe 2 sont appliqués, prémisses relues au code : saisie rognée, focus après un refus, touche
  maintenue.
- 2026-12-29 : validation, passe 1 complète : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW. Six appliqués, prémisses relues au code (L1 à L6) ; le
  septième, le milestone des six issues, est tenu par l'orchestrateur.
- 2026-12-29 : Q1 répondue, contrôle des composants consigné.
- 2026-12-29 : fiche rédigée ; dettes de l'epic relues au code à `60e0f0882`.

## Dev Agent Record

Développée le 2026-12-29 (Opus 5.6), de `fad9797f8`, la branche des loyers après la 0.32.0.

**T0.** Lignes citées relues ; aucune `DetailHeader`, aucun `AmountInput`, aucun écouteur de `kesh:save` dans l'arbre. La
prémisse de chaque issue tient.

**Ce qui a tourné, sur la station** (tout par `scripts/mem-guard.sh`)

- Tests d'abord : 29 rouges et trois fichiers sans module, puis le code. Le test de l'AC 12 est vert d'emblée : il garde l'existant.
- `npm run check` : 0 erreur ; `lint-i18n-ownership` : vert ; `npm run build` : fait.
- vitest complet : 721 fichiers, 13 432 tests verts, avant le dernier renfort de test ; `LeaseForm.test.ts` rejoué après, 59 verts.
- Inventaires recomptés : `sitesTotal` 7164 → 7165 ; `notice-` : `LeaseForm.svelte` 1 → 2 ; `gabarit-`,
  `formulaires-inventory` et `i18n-libelle-en-dur` : inchangés et verts.
- Mutations : 21, les douze de la fiche et des voisines. 20 rouges au premier passage ; « garde `readonly` retirée du raccourci seul »
  survivait, masquée par la garde de l'envoi : une assertion ajoutée (`requestSubmit` non appelé), rouge depuis. Toutes restaurées.
- Gardes du manuel : `textes_coherents`, 87 tests verts. `kesh-i18n` : non lancé ici, il est au poste.

**Remédiation de la passe 1** : deux tests, un seul rouge d'abord (panne puis *Réessayer*) ; l'autre garde l'existant (relecture en échec : fiche et toast).
vitest ciblé (baux, `components/ui`, `shared`, inventaires compris) : 103 fichiers, 1722 verts ; `check` : 0 erreur ;
`lint-i18n-ownership` : vert. `sitesTotal` 7165 → 7166, `notice-` : `leases/[id]/+page.svelte` 1 → 2. Mutations : sept, toutes rouges
et restaurées, trois neuves et quatre rejouées (les trois de cette page, et la garde `readonly` du seul raccourci). vitest complet : non rejoué.

**Ce qui n'a pas tourné** : l'E2E, les captures (T7, T9) et le gate complet (T10). Le poste est prêt hors du dépôt,
`kesh-gate-logs/s80-3/` : `poste-80-3.sh` et `captures-80-3.spec.ts`, qui prend l'écran d'avant et celui de la story.

**Choix et écarts**

- Après une création réussie, Ctrl+S reste sans effet jusqu'au départ vers la fiche neuve : une seconde pression, juste après la
  réponse, aurait demandé un second bail (que le serveur refuse). La fiche ne le disait pas.
- Le focus ne revient au champ quitté que s'il est perdu : si l'utilisateur est déjà ailleurs, il y reste.
- La lecture d'une fiche de bail en échec n'affichait rien qu'un toast ; elle garde maintenant le retour, avec un avis et *Réessayer* (revue, L2).
- Les variables d'un toast s'écrivent à chaque appel : la garde `i18n-entrees-a-variables` n'accepte pas une fonction commune.
- Clé `leases-notfound-back` réemployée pour le retour : même texte, aucune clé neuve.
- Manuel : règles neuves R3370 et R3371 ; R558, R571, R572 et R1970 complétées. Le tableau des raccourcis est aussi réécrit dans
  la branche 77-25 : à réunir à l'intégration.

**Fichiers** : `components/ui/{detail-header,amount-input}/` et `shared/utils/amount-reading.ts` (neufs) ; `ui/{empty-state,page-header}` ;
`journal-entries/balance.ts` ; `leases/{LeaseForm.svelte,lease-helpers.ts}` ; pages `leases`, `leases/[id]`, `leases/buildings/[id]`,
`(app)/+layout.svelte`, `design-system` ; quatre catalogues ; deux chapitres du manuel ; leurs tests ; `tests/e2e/leases.spec.ts`.
- 2026-12-29 : revue de code terminée, deux passes (Sonnet complète, Haiku ciblée) : rien au-dessus de LOW, le MEDIUM de la passe 2 étant réfuté au code (`DetailHeader` ne rend rien sans titre). La seule ligne de production écrite ensuite (`if (loading) return;` dans `retryLoad`) est relue par l'orchestrateur, dérogation déclarée à la passe de plus. Restent l'E2E, les captures et le gate complet.
- 2026-12-29 : poste au serveur vert sur 4a3d43723 (76 parcours, 6 ignorés ; 28 captures avant et après, vues et bonnes). Reste le gate complet, avec l'intégration.
