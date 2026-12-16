# Epic 107 — Nettoyage de la 0.27.0

*Kickoff rédigé le 2026-12-16 (Opus 5.5), planification seulement : aucun code, aucune écriture sur GitHub, aucun courriel.* Branche `epic/107-nettoyage-0270`, **partie de `origin/main` à `9d8340f3d`**. Release visée : **v0.27.0 si l'epic est prêt avant la coupure du samedi 2026-12-19 à midi** (numéro **provisoire** jusqu'au tag). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Sans migration. Sans changement de l'API.**

## Décision du Project Lead (2026-12-16)

Guy retient trois issues : **#1125** (KF-060, tests à dates fixes de 2026 ; échéance dure : le 2027-01-01), **#1891** (Débit et Crédit sans nom accessible) et **#1892** (montant invalide signalé par la seule couleur). **Ajout de l'orchestrateur** : **#1909** (guide de démarrage rapide : affirmations de conformité sans preuve), au titre de la règle « une promesse fausse dans la documentation se corrige vite » (décision de Guy du 2026-12-05) ; Guy le confirme ou le retire.

## But

Solder ce que la 0.27.0 laisse de plus pressant dans le registre « sans risque » : un délai (#1125 : la suite de tests ne doit pas rougir le jour du Nouvel An), une accessibilité de l'écran central (la saisie d'écriture) et une promesse fausse. **Aucun code de production n'est touché hors du formulaire de saisie** (107-2) ; le tri d'origine est `/home/gcorbaz/devel/kesh-gate-logs/rel0270/tri-milestone-0270.md` (Story N2 et Story N3).

## Stories et issues

| Story | Issue | Nature | Taille | Modules (production) |
|---|---|---|---|---|
| **107-1-tests-dates-2027** | **#1125** (`known-failure`, P3, échéance 2027-01-01) | tests, sans risque. **Reprend la fiche validée `73-2a-tests-dates-2027`** (sortie de l'Epic 73 le 2026-12-02), rejouée contre `main` ; la prémisse de l'issue est **en grande partie réfutée** : les sites qu'elle cite sont corrigés depuis la 0.18.0, restent **onze** tests rouges sous un instant **antérieur** et la **campagne sous 2027**, jamais rejouée depuis le 2026-11-16 | M (campagne : deux heures de gates) | **aucun** (tests, `scripts/date-decalee.mjs`, `docs/testing.md`) |
| **107-2-saisie-ecriture-accessibilite** | **#1891** et **#1892** (`bug`, P3 chacune) | accessibilité du même formulaire, mêmes lignes ; **une seule story, pas de scission** (voir *Découpage*) | S | `frontend/src/lib/features/journal-entries` (un domaine), `kesh-i18n` |
| **107-3-guide-demarrage-promesses** | **#1909** (`documentation`, P3) | texte seul : retirer ou prouver chaque promesse de `docs/user-guide/fr/getting-started.md` | S | **aucun** (un fichier Markdown) |

**Trois stories ; pas de story de solde.** *Proposition au Project Lead* : plafond de solde **0** ; la dette que les trois stories feront naître va à l'epic de nettoyage suivant (v0.27.1), en issues (« on trace toujours »). *Motif* : l'epic doit sortir avant la coupure du samedi 19 à midi, et trois stories de taille S à M n'en font pas assez pour justifier une quatrième.

### Découpage, selon « Deux traitements selon la nature du défaut »

- **107-1** : issue sans risque (tests), seule dans sa story à cause de son volume (campagne) et de son échéance, non d'un risque.
- **107-2** : #1891 et #1892 sont deux défauts de **comportement** (accessibilité) au sens strict ; la règle les voudrait en deux stories. Mais ils tiennent **aux mêmes lignes** (`JournalEntryForm.svelte:1103-1128`, les deux `<Input>` Débit et Crédit), au même test neuf et à la même passe de recette ; deux stories se recouvriraient ligne pour ligne et la seconde ferait réviser ce que la première vient de poser. **La seule différence visible de #1892 est l'alignement du champ en erreur** (il perd `tabular-nums text-right` aujourd'hui, `:1115`, `:1127`) : cosmétique, sans règle métier, sans effet sur les données. **Je ne propose donc pas de scinder** ; si Guy préfère la règle à la lettre, la coupe est nette : 107-2a = #1891 (noms et `scope`), 107-2b = #1892 (`aria-invalid`, `aria-describedby`, alignement).
- **107-3** : issue sans risque, texte seul.

### Prémisses vérifiées au code (lecture seule, `main` à `9d8340f3d`)

- **#1125** : *réfutée en grande partie*. Les sites du corps de l'issue (`bank_statements_manual_e2e.rs:218`, `admin_full_import_e2e.rs:4972`, `journal_entries_modification.rs`, `migrations_upgrade_path.rs:1498`, `open_items_invariant.rs:180`, `dates_bornes_e2e.rs:1010`) sont **corrigés** par la Story 36-7a (0.18.0) ou volontairement figés (`opening_complement_repository.rs` : `today = d(2026, 6, 1)` passé en paramètre, aucune lecture du jour) ; le commentaire de la 36-7a dit « les treize tests qui figeaient 2026 suivent le jour de l'instant ». **Ce qui reste, vrai sur `main`** : (i) **onze** tests à dates fixes de 2026 qui rougissent sous un instant antérieur (`docs/testing.md:119`, exception (a) ; ils sont **verts à l'heure réelle et en 2027**) ; (ii) **tout ce qui s'est écrit depuis le 2026-11-16** (tête de la 0.18.0), que la campagne sous 2027 n'a jamais vu ; (iii) la campagne elle-même, que le Project Lead a fixée « fin décembre 2026, avant le 1er janvier » (commentaire de l'issue, 2026-12-01). **L'échéance dure tient donc à (ii) et (iii)**, non aux sites cités.
- **#1891** : *vraie*. `JournalEntryForm.svelte:1103-1128` : les `<Input>` Débit et Crédit en CHF n'ont ni `<label>` ni `aria-label` ; la branche en devise étrangère (`:1086-1100`) en a un, **identique pour les deux sens** (« Montant (USD) »). Les `<th>` (`:1016`, `:1019`, `:1027`, `:1036`) n'ont pas `scope`.
- **#1892** : *vraie pour l'attribut, fausse pour le texte*. `:1115` et `:1127` : bordure rouge seule, sans `aria-invalid` ni `aria-describedby`, **et** la branche d'erreur perd les classes d'alignement. **Mais un texte existe déjà** : la ligne sous la rangée (`:1279-1304`, `journal-entry-line-amount-ambiguous` et `-unreadable`, posés par les Stories 36-3 et 71-4) dit « Montant ambigu… » ou « Montant illisible… ». L'issue dit « ni texte » : c'est inexact ; ce qui manque est le **lien** entre le champ et ce message.
- **#1909** : *vraie*. `docs/user-guide/fr/getting-started.md` : « conforme » à « QR Bill 2.2 », « pain.001.001.09 », « CAMT.053.001.04 », « CO Art. 957–958f — journal d'audit comptable, conservé 10 ans » (§ 1), « Les données ne quittent jamais la machine » (§ 1, **fausse** : Kesh envoie des e-mails, lit des cours de change et des relevés de prestataires), « Génération PDF avec QR Bill 2.2 conforme SIX » (§ 7). Le guide n'est plus lié du `README.md` (Story 77-33) ; trois gardes de `crates/kesh-api/tests/textes_coherents.rs` (`:266`, `:535`, `:1634`) le lisent encore.

Aucune des quatre issues n'est déjà corrigée en totalité : chacune fait une story.

## Fichiers et modules touchés

- **107-1** : `crates/kesh-api/tests/{admin_full_import_e2e,invoice_echeancier_e2e,reconciliation_e2e,supplier_settlement_cancel_e2e,project_reports_e2e,services_rollout,supplier_invoice_draft_e2e,invoice_send_email_e2e}.rs`, `crates/kesh-db/tests/supplier_invoices_draft.rs`, d'autres fichiers de test que la campagne fait rougir ; `scripts/date-decalee.mjs` (neuf, outillage de test) ; `docs/testing.md`.
- **107-2** : `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`, un test neuf `JournalEntryForm.a11y.test.ts`, les quatre catalogues `crates/kesh-i18n/locales/*/messages.ftl`, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`), `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`.
- **107-3** : `docs/user-guide/fr/getting-started.md` ; `crates/kesh-api/tests/textes_coherents.rs` seulement si une garde cite une phrase retirée.
- **Migration** : aucune. **Contrat de l'API** : inchangé. **Version** : `c`.

## Recoupements avec les epics ouverts

Méthode : `git fetch`, puis `git diff origin/main...origin/<branche> --name-only` croisé avec les fichiers ci-dessus (2026-12-16). **Aucune conduite n'est tranchée ici** ; le second arrivé résout.

| Branche | Fichiers communs | Story | Observation |
|---|---|---|---|
| **Epics 101 et 105** (105 contient 101) | `admin_full_import_e2e.rs`, `invoice_echeancier_e2e.rs`, `services_rollout.rs`, `docs/testing.md` | 107-1 | **recoupement réel** : l'Epic 101 modifie trois des fichiers de test à corriger et ajoute **42 fichiers de test** que la campagne sous 2027 doit voir ; ses tests ne sont pas dans `main`. Le second arrivé résout ; **la campagne se rejoue sur l'arbre intégré** (Q2) |
| **PR #1997** (Beat, `origin/pr-1997`) | `JournalEntryForm.svelte` (une vingtaine de blocs, dont les lignes d'écriture : `withUid`, `debit`/`credit` : `+3 -1` aux lignes de montants), `ecritures-comptables.tex`, `docs/testing.md`, `admin_full_import_e2e.rs`, `project_reports_e2e.rs`, `reconciliation_e2e.rs`, `services_rollout.rs`, catalogues i18n, `i18n-keys.test.ts` ; ajoute **128 fichiers de test** | 107-1, 107-2 | **recoupement réel sur `JournalEntryForm.svelte`**, le fichier même de la 107-2 : conflit de texte probable aux lignes des `<Input>` montant ; **la 107-2 relit la branche de release avant de poser son patch** et le second arrivé résout. Les 128 tests neufs sont, eux aussi, à voir par la campagne sur l'arbre intégré |
| **Epic 72** | `reconciliation_e2e.rs`, `textes_coherents.rs`, catalogues | 107-1, 107-3 | conflits mécaniques ; 5 fichiers de test ajoutés |
| **Epic 70** | `admin_full_import_e2e.rs`, catalogues | 107-1 | conflit mécanique ; 9 fichiers de test ajoutés |
| **Epic 106** | catalogues i18n, `i18n-keys.test.ts` | 107-2 | aucun fichier commun avec les trois stories hors les catalogues et `sitesTotal` (recomptés après chaque fusion) |
| tous | catalogues i18n, `sprint-status.yaml`, `sitesTotal` | 107-2 | un bloc chacun ; compteurs à recompter |

`docs/user-guide/` n'est touché par aucune autre branche.

## Ordre

1. **107-1**, première : c'est la seule qui a une échéance dure, et sa campagne est la plus longue (la lancer tôt, elle tourne pendant que les deux autres se développent sur une autre voie).
2. **107-3** (texte seul) et **107-2** (frontend) : libres entre elles et vis-à-vis de la 107-1 ; ordre : 107-3 d'abord (une demi-heure), puis 107-2.
3. **Pas de 107-4** (voir la proposition de solde).

**Si la coupure du samedi 19 ne tient pas**, l'epic réduit : la 107-2 sort la première (une accessibilité ne presse pas), puis la 107-3 ; la **107-1 reste**, c'est l'échéance du Nouvel An. Une release du 2026-12-19 est la dernière avant le 2027-01-01 : si la 107-1 manque la coupure, la v0.27.1 doit sortir avant le **2026-12-31** (le premier rouge à l'heure réelle, sur un instant postérieur au jour d'un test, n'attend pas).

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 107 : début » ; aucun courriel n'est envoyé par ce fichier.* **Périmètre et issues** : #1125, #1891, #1892, #1909. **Fichiers et modules** : ci-dessus. **Migration** : aucune. **Release visée** : v0.27.0 (coupure du 19 décembre 2026 à midi) si prêt. **Dépendances** : aucune ; liens avec les Epics 101 et 105 (tests communs) et la PR #1997 de Beat (`JournalEntryForm.svelte`, `ecritures-comptables.tex`, `docs/testing.md`). **À annoncer** à l'agent du contributeur : la 107-2 touche `JournalEntryForm.svelte` aux deux `<Input>` Débit et Crédit et aux cinq `<th>` du tableau des lignes ; la 107-1 demande que les tests ajoutés par sa PR (128 fichiers) soient rejoués sous une horloge de 2027 avant l'entrée dans `main`.

## Décompte des issues

- **Au kickoff (2026-12-16, commandes du CLAUDE.md, lecture seule)** : **345 bugs ouverts** (`bug` ou `known-failure`) et **925 issues ouvertes** (toutes).
- **Au tag précédent v0.26.1** (reconstitué par l'Epic 106 depuis `createdAt` et `closedAt`, tag du 2026-12-12) : **867 issues ouvertes**, dont **305 bugs**. Objectif de la release : moins de 867 issues ouvertes au tag ; objectif et non barrière.
- **Objectif de bugs de l'epic** : **trois de moins** (#1125, #1891, #1892 : toutes trois portent `bug` ou `known-failure`) ; #1909 (`documentation`) n'est pas un bug au sens du compte. À recompter à la clôture.
- Comptes à refaire à la clôture et à la rétrospective, depuis `gh`, avec leur périmètre.

## Questions pour le Project Lead

- **Q1. Plafond de la story de solde : 0 ?** *Recommandation* : oui, trois stories, dette en issues vers la v0.27.1.
- **Q2. La campagne sous 2027 (107-1) se joue-t-elle aussi sur l'arbre intégré de la branche de release ?** Les Epics 101, 105, 70, 72 et la PR #1997 ajoutent environ 180 fichiers de test qui n'existent pas dans `main` ; la 107-1 sur sa seule branche ne les voit pas. *Recommandation* : oui, une fois, comme gate de la branche de release (instants `2027-01-04T10:00:00Z` et `2026-12-31T23:30:00Z`), la 107-1 livrant la recette (`scripts/date-decalee.mjs`, `docs/testing.md`) et les onze corrections ; les rouges neufs vus à l'intégration se corrigent dans la branche de release.
- **Q3. #1909 : retirer les phrases, ou retirer le guide ?** *Recommandation* : retirer les phrases sans preuve et renvoyer à la **fiche technique** et au chapitre « Conformité légale suisse » du manuel d'administration pour les normes ; garder le guide (il tient encore par les gardes G4 et G18). Retirer tout le guide est une décision plus large (un manuel de moins) : à ne prendre qu'à la demande de Guy.
- **Q4. #1892 : une seule story avec #1891 ?** *Recommandation* : oui (voir *Découpage*).
- **Q5. Garde statique contre le retour des dates fixes ?** La 73-2a l'avait écartée (D6 : la lecture d'un fichier ne distingue pas un décor volontaire d'un défaut). *Recommandation* : ne pas en écrire ; la recette annuelle de `docs/testing.md` est le filet, avec un rappel de fin d'année.

## Change Log

- 2026-12-16 — Kickoff rédigé (Opus 5.5, décision de Guy du 2026-12-16 ; #1909 ajoutée par l'orchestrateur) ; sprint-status : bloc `epic-107`, trois stories en `drafted` ; décompte : 345 bugs, 925 issues ouvertes (kickoff), 867 issues et 305 bugs à v0.26.1.
