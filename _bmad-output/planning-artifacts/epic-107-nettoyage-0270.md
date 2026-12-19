# Epic 107 — Nettoyage de la 0.27.0

*Kickoff rédigé le 2026-12-16 (Opus 5.5), planification seulement : aucun code, aucune écriture sur GitHub, aucun courriel.* Branche `epic/107-nettoyage-0270`, **partie de `origin/main` à `9d8340f3d`**. Release visée : **v0.27.0 si l'epic est prêt avant la coupure du samedi 2026-12-19 à midi** (numéro **provisoire** jusqu'au tag). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Sans migration. Sans changement de l'API.**

## Décision du Project Lead (2026-12-16)

Guy retient trois issues : **#1125** (KF-060, tests à dates fixes de 2026 ; échéance dure : le 2027-01-01), **#1891** (Débit et Crédit sans nom accessible) et **#1892** (montant invalide signalé par la seule couleur). **Ajout de l'orchestrateur** : **#1909** (guide de démarrage rapide : affirmations de conformité sans preuve), au titre de la règle « une promesse fausse dans la documentation se corrige vite » (décision de Guy du 2026-12-05) ; **Guy l'a confirmée le 2026-12-16** (voir ci-dessous).

## Décisions de Guy (2026-12-16)

Guy a accepté les six recommandations de la première version de ce kickoff :

- **Q1 — Pas de story de solde** : plafond de solde **0** ; la dette que les trois stories feront naître va, en issues, à l'epic de nettoyage suivant (v0.27.1).
- **Q2 — La campagne « 2027 » se rejoue une fois sur l'arbre intégré** de la branche de release, comme gate de la release (instants `2027-01-04T10:00:00Z`, `2026-12-31T23:30:00Z` et `2029-06-15T10:00:00Z`, comme l'AC2 de la 107-1) ; la 107-1 livre la recette et les corrections des rouges de l'instant antérieur ; les rouges neufs vus à l'intégration se corrigent dans la branche de release. **Règle unique de fermeture de #1125** (la même qu'à l'AC1 de la 107-1) : #1125 se ferme par la PR de la release (mot-clé de fermeture au corps de cette PR seulement), après la campagne des AC2 à AC5 de la 107-1 rejouée verte sur l'arbre intégré de la branche de release ; la campagne de la story, sur l'arbre issu de `main`, ne la ferme pas ; un rouge neuf vu à l'intégration se corrige dans la branche de release avant la fusion, sinon #1125 reste ouverte et la PR de release ne porte pas son mot-clé.
- **Q3 — #1909 : retirer les phrases sans preuve et garder le guide.** (Le contenu pratique du guide n'est pas pour autant tenu pour exact : la 107-3 relit chaque phrase, menus et libellés compris.)
- **Q4 — #1891 et #1892 en une seule story (107-2)**, par dérogation à « une issue par story » : voir *Dérogation* ci-dessous.
- **Q5 — Pas de garde statique contre le retour des dates fixes** ; la recette annuelle de `docs/testing.md` reste le filet.
- **#1909 est confirmée dans l'epic.**

## But

Solder ce que la 0.27.0 laisse de plus pressant dans le registre « sans risque » : un délai (#1125 : la suite de tests ne doit pas rougir le jour du Nouvel An), une accessibilité de l'écran central (la saisie d'écriture) et une promesse fausse. **Aucun code de production n'est touché hors du formulaire de saisie et de ses clés i18n** (107-2) ; le tri d'origine est `/home/gcorbaz/devel/kesh-gate-logs/rel0270/tri-milestone-0270.md` (Story N2 et Story N3).

## Stories et issues

| Story | Issue | Nature | Taille | Modules (production) |
|---|---|---|---|---|
| **107-1-tests-dates-2027** | **#1125** (`known-failure`, P3, échéance 2027-01-01) | tests, sans risque. **Reprend la fiche `73-2a-tests-dates-2027`** (sortie de l'Epic 73 le 2026-12-02 ; **validée P1 à P4 seulement : la P4 a rendu deux MEDIUM et déclaré un recyclage, la P5 n'a jamais été jouée** ; la 107-1 n'en hérite aucune validation et a sa propre boucle), rejouée contre `main` ; la prémisse de l'issue est **en grande partie réfutée** : les sites qu'elle cite sont corrigés depuis la 0.18.0, restent **dix** tests rouges sous l'instant **antérieur** de la recette (onze nommés à l'exception (a) de `docs/testing.md:119`, dont un jamais rouge sous cet instant) et la **campagne sous 2027**, jamais rejouée depuis le 2026-11-16 | M (campagne : deux heures de gates) | **aucun** (tests, `scripts/date-decalee.mjs`, `docs/testing.md`) |
| **107-2-saisie-ecriture-accessibilite** | **#1891** et **#1892** (`bug`, P3 chacune) | accessibilité du même formulaire, mêmes lignes ; **une seule story, pas de scission** (voir *Découpage*) | S | `frontend/src/lib/features/journal-entries` (un domaine), `kesh-i18n` |
| **107-3-guide-demarrage-promesses** | **#1909** (`documentation`, P3) | texte seul : retirer ou prouver chaque promesse de `docs/user-guide/fr/getting-started.md` | S | **aucun** (un fichier Markdown) |

**Trois stories ; pas de story de solde** (décision de Guy du 2026-12-16, Q1) : plafond de solde **0** ; la dette que les trois stories feront naître va à l'epic de nettoyage suivant (v0.27.1), en issues (« on trace toujours »). *Motif* : l'epic doit sortir avant la coupure du samedi 19 à midi, et trois stories de taille S à M n'en font pas assez pour justifier une quatrième.

### Découpage, selon « Deux traitements selon la nature du défaut »

- **107-1** : issue sans risque (tests), seule dans sa story à cause de son volume (campagne) et de son échéance, non d'un risque.
- **107-2** : #1891 et #1892 sont deux défauts de **comportement** (accessibilité) au sens strict ; la règle les voudrait en deux stories (dérogation ci-dessous). Mais ils tiennent **aux mêmes lignes** (`JournalEntryForm.svelte:1103-1128`, les deux `<Input>` Débit et Crédit), au même test neuf et à la même passe de recette ; deux stories se recouvriraient ligne pour ligne et la seconde ferait réviser ce que la première vient de poser. **Le changement visible de #1892** : le champ en erreur garde son alignement (il perd `tabular-nums text-right` aujourd'hui, `:1115`, `:1127`) et prend un halo rouge, que le composant `Input` pose sur tout champ `aria-invalid` (`input.svelte:41`, prémisse complétée à la validation P2) : cosmétique, sans règle métier, sans effet sur les données. **Guy a décidé le 2026-12-16 de ne pas scinder** (Q4).
- **107-3** : issue sans risque, texte seul.

#### Dérogation à « une issue par story » (107-2)

*Raison* : les deux issues tiennent aux mêmes lignes, au même test neuf et à la même recette visuelle ; deux stories se recouvriraient ligne pour ligne. *Décision* : Guy, 2026-12-16. *Coupe de réserve, écrite* : 107-2a = #1891 (noms et `scope`), 107-2b = #1892 (`aria-invalid`, `aria-describedby`, alignement), la 107-2b après la 107-2a ; elle se prend si la validation de la fiche recycle ses défauts.

### Prémisses vérifiées au code (lecture seule, `main` à `9d8340f3d`)

- **#1125** : *réfutée en grande partie*. Les sites du corps de l'issue (`bank_statements_manual_e2e.rs:218`, `admin_full_import_e2e.rs:4972`, `journal_entries_modification.rs`, `migrations_upgrade_path.rs:1498`, `open_items_invariant.rs:180`, `dates_bornes_e2e.rs:1010`) sont **corrigés** par la Story 36-7a (0.18.0) ou volontairement figés (`opening_complement_repository.rs` : `today = d(2026, 6, 1)` passé en paramètre, aucune lecture du jour) ; le commentaire de la 36-7a dit « les treize tests qui figeaient 2026 suivent le jour de l'instant ». **Ce qui reste, vrai sur `main`** : (i) **dix** tests qui rougissent sous l'instant antérieur de la recette, `2026-03-10T23:30:00Z` (`docs/testing.md:119`, exception (a), qui en nomme onze : le onzième, `s671_a_manual_…`, n'y rougit pas et n'est pas modifié, voir la 107-1 ; tous sont **verts à l'heure réelle et en 2027**) ; (ii) **tout ce qui s'est écrit depuis le 2026-11-16** (tête de la 0.18.0), que la campagne sous 2027 n'a jamais vu ; (iii) la campagne elle-même, que le Project Lead a fixée « fin décembre 2026, avant le 1er janvier » (commentaire de l'issue, 2026-12-01). **L'échéance dure tient donc à (ii) et (iii)**, non aux sites cités.
- **#1891** : *vraie*. `JournalEntryForm.svelte:1103-1128` : les `<Input>` Débit et Crédit en CHF n'ont ni `<label>` ni `aria-label` ; la branche en devise étrangère (`:1086-1100`) en a un, **identique pour les deux sens** (« Montant (USD) »). Les `<th>` (`:1016`, `:1019`, `:1027`, `:1036`) n'ont pas `scope`.
- **#1892** : *vraie pour l'attribut, fausse pour le texte*. `:1115` et `:1127` : bordure rouge seule, sans `aria-invalid` ni `aria-describedby`, **et** la branche d'erreur perd les classes d'alignement. **Mais un texte existe déjà** : la ligne sous la rangée (`:1279-1304`, `journal-entry-line-amount-ambiguous` et `-unreadable`, posés par les Stories 36-3 et 71-4) dit « Montant ambigu… » ou « Montant illisible… ». L'issue dit « ni texte » : c'est inexact ; ce qui manque est le **lien** entre le champ et ce message.
- **#1909** : *vraie*. `docs/user-guide/fr/getting-started.md` : « conforme » à « QR Bill 2.2 », « pain.001.001.09 », « CAMT.053.001.04 », « CO Art. 957–958f — journal d'audit comptable, conservé 10 ans » (§ 1), « Les données ne quittent jamais la machine » (§ 1, **fausse** : Kesh envoie des e-mails, lit des cours de change et des relevés de prestataires), « Génération PDF avec QR Bill 2.2 conforme SIX » (§ 7). Le guide n'est plus lié du `README.md` (Story 77-33) ; trois gardes de `crates/kesh-api/tests/textes_coherents.rs` (`:266`, `:535`, `:1634`) le lisent encore.

Aucune des quatre issues n'est déjà corrigée en totalité : chacune fait une story.

## Fichiers et modules touchés

- **107-1** : `crates/kesh-api/tests/{admin_full_import_e2e,invoice_echeancier_e2e,reconciliation_e2e,supplier_settlement_cancel_e2e,project_reports_e2e,services_rollout,supplier_invoice_draft_e2e}.rs`, `invoice_send_email_e2e.rs` si `s671_a_reissue_…` se corrige, `crates/kesh-db/tests/supplier_invoices_draft.rs`, d'autres fichiers de test que la campagne fait rougir ; `scripts/date-decalee.mjs` (neuf, outillage de test) ; `docs/testing.md`.
- **107-2** : `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`, un test neuf `JournalEntryForm.a11y.test.ts`, les quatre catalogues `crates/kesh-i18n/locales/*/messages.ftl`, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`), `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`.
- **107-3** : `docs/user-guide/fr/getting-started.md` ; `crates/kesh-api/tests/textes_coherents.rs` seulement si une garde cite une phrase retirée.
- **Migration** : aucune. **Contrat de l'API** : inchangé. **Version** : `c`.

## Recoupements avec les epics ouverts

Méthode : `git fetch`, puis `git diff origin/main...origin/<branche> --name-only` croisé avec les fichiers ci-dessus (2026-12-16). **Aucune conduite n'est tranchée ici** ; le second arrivé résout.

| Branche | Fichiers communs | Story | Observation |
|---|---|---|---|
| **Epics 101 et 105** (105 contient 101) | `admin_full_import_e2e.rs`, `invoice_echeancier_e2e.rs`, `services_rollout.rs`, `docs/testing.md` ; **aussi** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` (hunk vers `:410`, loin de `:21`), les catalogues i18n et `i18n-keys.test.ts` | 107-1, 107-2 | **recoupement réel** : l'Epic 101 modifie trois des fichiers de test à corriger et ajoute **44 fichiers de test** (4 Rust, 40 frontend ; `git diff --diff-filter=A --name-only origin/main...<réf> -- 'crates/*/tests/*.rs' 'crates/*/tests/**/*.rs' 'frontend/**/*.test.ts' 'frontend/tests/e2e/*.ts' | sort -u | wc -l`, recompté le 2026-12-16 sur `origin/epic/101-corrections-0270`) que la campagne sous 2027 doit voir ; ses tests ne sont pas dans `main`. Le second arrivé résout ; **la campagne se rejoue sur l'arbre intégré** (Q2) |
| **PR #1997** (Beat, `origin/pr-1997`) | `JournalEntryForm.svelte` (**environ 35 hunks, +568/−51** ; mesuré le 2026-12-16 : un cinquième `<th>` « Code TVA » sous `showVatColumn`, `disabled={amountsFrozen}` sur les champs de montant), `ecritures-comptables.tex` (**la puce « Montant » (`:21`), celle où la 107-2 écrit sa règle, est réécrite par la PR**), `docs/testing.md`, `textes_coherents.rs` (107-3), `admin_full_import_e2e.rs`, `project_reports_e2e.rs`, `reconciliation_e2e.rs`, `services_rollout.rs`, catalogues i18n, `i18n-keys.test.ts` ; ajoute **129 fichiers de test** (46 Rust, 83 frontend ; même commande sur `origin/pr-1997`, recompté le 2026-12-16), plus des fichiers de `src` neufs à modules de tests | 107-1, 107-2 | **recoupement réel sur `JournalEntryForm.svelte`**, le fichier même de la 107-2 : conflit de texte probable aux lignes des `<Input>` montant et aux `<th>` ; **la 107-2 relit la branche de release avant de poser son patch** ; **l'AC2 de la 107-2 est écrite pour tenir avec ou sans la PR** (tous les `<th>` à intitulé) ; le second arrivé résout. Les 129 fichiers de test neufs sont, eux aussi, à voir par la campagne sur l'arbre intégré |
| **Epic 72** | `reconciliation_e2e.rs`, `textes_coherents.rs`, catalogues | 107-1, 107-3 | conflits mécaniques ; 5 fichiers de test ajoutés |
| **Epic 70** | `admin_full_import_e2e.rs`, `textes_coherents.rs`, catalogues | 107-1, 107-3 | conflits mécaniques ; 9 fichiers de test ajoutés |
| **Epic 106** | catalogues i18n, `i18n-keys.test.ts` | 107-2 | aucun fichier commun avec les trois stories hors les catalogues et `sitesTotal` (recomptés après chaque fusion) |
| tous | catalogues i18n, `sprint-status.yaml`, `sitesTotal` | 107-2 | un bloc chacun ; compteurs à recompter |

`docs/user-guide/` n'est touché par aucune autre branche.

## Ordre

1. **107-1**, première : c'est la seule qui a une échéance dure, et sa campagne est la plus longue (la lancer tôt, elle tourne pendant que les deux autres se développent sur une autre voie).
2. **107-3** (texte seul) et **107-2** (frontend) : libres entre elles et vis-à-vis de la 107-1 ; ordre : 107-3 d'abord (une demi-heure), puis 107-2.
3. **Pas de 107-4** (voir la proposition de solde).

**Si la coupure du samedi 19 ne tient pas**, l'epic réduit : la 107-2 sort la première (une accessibilité ne presse pas), puis la 107-3 ; la **107-1 reste**, c'est l'échéance du Nouvel An. Une release du 2026-12-19 est la dernière avant le 2027-01-01 : si la 107-1 manque la coupure, ses correctifs doivent entrer dans **`main` avant le 2026-12-31** : la CI tourne sur `main` et sur les PR, et c'est cette entrée qui évite le rouge, non une release (un changement sans effet pour l'utilisateur entre dans `main` sans attendre une release, CLAUDE.md § *Cadence*) ; la règle « l'epic n'entre dans `main` que terminé » cède alors pour la seule 107-1.

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 107 : début » ; aucun courriel n'est envoyé par ce fichier.* **Périmètre et issues** : #1125, #1891, #1892, #1909. **Fichiers et modules** : ci-dessus. **Migration** : aucune. **Release visée** : v0.27.0 (coupure du 19 décembre 2026 à midi) si prêt. **Dépendances** : aucune ; liens avec les Epics 101 et 105 (tests communs) et la PR #1997 de Beat (`JournalEntryForm.svelte`, `ecritures-comptables.tex`, `docs/testing.md`). **À annoncer** à l'agent du contributeur : la 107-2 touche `JournalEntryForm.svelte` aux deux `<Input>` Débit et Crédit et aux `<th>` du tableau des lignes (quatre à intitulé aujourd'hui ; un cinquième, « Code TVA », si la PR #1997 entre avant) et à la puce « Montant » de `ecritures-comptables.tex` ; les tests ajoutés par sa PR (129 fichiers, même commande et même périmètre qu'à *Recoupements*) seront rejoués sous une horloge de 2027 par la campagne de la release, sur l'arbre intégré (Q2) ; aucun rejeu n'est demandé au contributeur en plus.

## Décompte des issues

- **Au kickoff (2026-12-16, commandes du CLAUDE.md, lecture seule)** : **345 bugs ouverts** (`bug` ou `known-failure`) et **925 issues ouvertes** (toutes).
- **Au tag précédent v0.26.1** (reconstitué par l'Epic 106 depuis `createdAt` et `closedAt`, tag du 2026-12-12) : **867 issues ouvertes**, dont **305 bugs**. Objectif de la release : moins de 867 issues ouvertes au tag ; objectif et non barrière.
- **Objectif de bugs de l'epic** : **trois de moins** (#1125, #1891, #1892 : toutes trois portent `bug` ou `known-failure`) ; #1909 (`documentation`) n'est pas un bug au sens du compte. À recompter à la clôture.
- Comptes à refaire à la clôture et à la rétrospective, depuis `gh`, avec leur périmètre.

## Questions pour le Project Lead

**Aucune ouverte** : Q1 à Q5 sont tranchées (*Décisions de Guy (2026-12-16)*, en tête).

## Change Log

- 2026-12-16 — Kickoff rédigé (Opus 5.5, décision de Guy du 2026-12-16 ; #1909 ajoutée par l'orchestrateur) ; sprint-status : bloc `epic-107`, trois stories en `drafted` ; décompte : 345 bugs, 925 issues ouvertes (kickoff), 867 issues et 305 bugs à v0.26.1.
- 2026-12-16 — **Validation P1 (Opus) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW (K-1, K-2), remédiés ; décisions de Guy** : Q1 à Q5 acceptées, #1909 confirmée ; recoupements complétés (101/105 : `ecritures-comptables.tex`, catalogues ; 70 et PR #1997 : `textes_coherents.rs` ; PR #1997 : environ 35 hunks, cinquième `<th>`, puce « Montant » réécrite) ; « cinq `<th>` » aligné sur la fiche 107-2 ; dérogation à « une issue par story » écrite comme telle ; la 73-2a n'a eu que P1 à P4 (voir 107-1).
- 2026-12-16 — **Validation P2 (Sonnet) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 3 LOW ; deux remédiés ici, un laissé.** K2-2 : puce « 107-3 » remontée dans *Découpage*, avant le sous-titre de la dérogation. K2-3 : « hors du formulaire de saisie et de ses clés i18n ». Reports des MEDIUM des fiches : règle unique de fermeture de #1125 écrite ici et à l'AC1 de la 107-1 (M1-3) ; **dix** rouges sous l'instant antérieur, non onze (M1-1) ; changement visible de #1892 : alignement **et** halo (M2-1, `input.svelte:41`, à dire à Guy). K2-1 (`sprint-status.yaml` : commentaires « solde proposé », « une story proposée », « onze tests », et entrée `last_updated` du 2026-12-16) : **non remédié**, fichier hors du périmètre de cette remédiation, laissé à l'orchestrateur. *(Annotation du 2026-12-16, orchestrateur : K2-1 a été remédié depuis, par `682140546` puis la ligne `last_updated` de `3628c86f1`.)*
- 2026-12-16 — **Validation P3 (Opus) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 3 LOW, tous remédiés** (les MEDIUM M3-1-1 et M3-1-2 portaient sur la 107-1, remédiés dans sa fiche). L3-K-1 : K2-1 dit remédié (`682140546`), ligne `last_updated` du 2026-12-16 posée au `sprint-status.yaml`. L3-K-2 : prémisse vraie, rejeu demandé au contributeur retiré du message de synchronisation (Q2 : une campagne, sur l'arbre intégré) ; décomptes recomptés avec commande et périmètre : 44 (Epics 101 et 105) et 129 (PR #1997), non 42 et 128. L3-K-3 : (a) instants alignés sur l'AC2 de la 107-1 (trois, `2029-06-15T10:00:00Z` compris) ; (b) la contrainte du 2026-12-31 porte sur l'entrée dans `main`, non sur une release.
- 2026-12-16 — **Validation P4 ciblée de la 107-1 (Sonnet) : 0/0/0/3.** L4-2 : l'entrée « Validation P2 », réécrite à tort par la remédiation P3, est rétablie dans sa forme d'origine avec une annotation datée.
