# Epic 83 — Le décompte tiré du grand livre, et son XML

*Ébauche du 2026-12-03 (la crate `kesh-vat` seule) ; kickoff complet le 2026-12-06, après la fin de l'Epic 81.*
Numéro **attribué par le mainteneur le 2026-12-04** : Epic 83 (ex-TVA-3). Les clés provisoires `tva3-N` des fiches et
des commits valent `83-N` ; les noms de branches restent (`epic/tva-3-xml`, `story/tva3-…`), comme les renvois
« fiche tva3-5a » des commentaires de la crate `kesh-vat`. Branche `epic/tva-3-xml`, partie de `main` à `fb291efc2`
(v0.23.0) ; l'Epic 81 (`epic/tva-1-codes`, `ready-for-release`, tête `5361f1dd4`) y est fusionné le 2026-12-06. L'epic
n'entre dans `main` que terminé.

**Source** : la conception finale de la TVA opposable (document de conception hors dépôt, § 0, § 3, § 4, § 5, § 9.2,
§ 12 section *TVA-3*, et son addendum du 2026-12-05 : codes lisibles, chiffres datés, juridiction), une note sur la TVA
étrangère (§ 5.2, lignes TVA-3.1, 3.3 et 3.5 ; § 7, plusieurs juridictions sur une opération) et la liste arrêtée des
codes suisses. Les fiches recopient ce qu'elles en retiennent : elles font foi pour le développement.

**Type de release** : `b` — **aucune migration**, mais une **rupture du contrat de l'API** : l'ancien rapport de TVA
`GET /api/v1/reports/vat` et son export sont remplacés par les routes du décompte sous `/api/v1/` (décision du
mainteneur : pas de `/api/v2`, pas de période de dépréciation ; ⚠️ en tête des notes de version). **Les Epics 81, 82
et 83 sortent ensemble, en une release** (décision du mainteneur).

## Principes retenus de la conception

1. **Le décompte se reproduit depuis le grand livre** : chaque chiffre est une somme de lignes d'écriture codées,
   datées de la période (art. 70 al. 1 LTVA). Kesh ne lit plus ni le statut ni le type des documents (#390, #391).
2. **Le formulaire suisse ne lit que les codes de juridiction `CH`**, explicitement : une TVA étrangère ne gonfle
   jamais un chiffre suisse (note sur la TVA étrangère, TVA-3.1 ; test avec un code `DE` de fixture).
3. **Aucune hypothèse d'une seule ligne de TVA par base** : bases et impôts se somment chacun de leur côté (§ 7 de
   la note : une opération peut toucher plusieurs juridictions ; 81-4b scinde déjà une TVA en part déductible et
   non déductible).
4. **Les chiffres viennent de la table datée de l'Epic 81** (`vat_chiffres.rs`) et de `vat_codes.form_box` ; le
   chiffre 383 s'agrège comme le fait déjà `kesh-vat` (une seule ligne, avertissement si les taux diffèrent).
5. **La concordance compare au mouvement complet des comptes de TVA**, sans jointure aux documents (#392).
6. **Le réglage de l'année gouverne** : périodes depuis la périodicité de l'année (`vat_years`), méthode effective
   seule dans cet epic (TDFN et taux forfaitaires : Epic 86 ; mode reçu : Epic 87).

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 83-1 — Formulaire effectif : calcul | périodes selon la périodicité de l'année ; chiffres du § 3.1 (méthode effective) depuis les lignes codées par date, filtre `CH` explicite, bases et impôts sommés séparément, chiffres datés, diminutions en 235 ; détail des lignes comptées par chiffre ; API `GET /api/v1/vat-periods/:year/:period/form` | closes #390, #391, #1605 | non | Epic 81 |
| 83-2 — Formulaire : écran, PDF et CSV | `split` le 2026-12-06 (C-2-1) : 83-2a (exports PDF et CSV, serveur), 83-2b (écran) ; la troisième fille, le retrait de l'ancien rapport, est réunie à 83-6 (C-0-8) | — | non | 83-1 |
| 83-3 — Concordance réelle | § 3.2 : impôt du formulaire contre le mouvement complet des comptes de TVA due et d'impôt préalable (rôles suisses seulement), écarts ligne à ligne ; `…/concordance` ; test `credit_note_excludes_vat_from_report` réécrit pour rougir sur l'ancien comportement | closes #392 | non | 83-1 |
| 83-4 — Corrections de l'impôt préalable et part déductible | codes `correction` 410, 415, 420 avec motif au formulaire ; part non déductible par code (`deductible_pct`) au formulaire, à la concordance et à la saisie | refs #393 | non | 83-1 |
| 83-5 — XML eCH-0217 2.0.0 | `split` le 2026-12-03 (C-0-1) : 83-5a et 83-5b | — | non | — |
| 83-5a — crate `kesh-vat` | **done** le 2026-12-03 : modèle eCH-0217, centimes entiers, contrôles TVA-0003 à TVA-0007, UID, une ligne 383, arrondi facultatif, faux écart 500/510, tests XSD ignorés | — | non | — |
| 83-5b — Route `…/xml` | remplit `kesh_vat::VatReturn` depuis le formulaire calculé (83-1, 83-4), types 1, 2 et 3, arrondi facultatif, avertissements traduits, test de forme en CI et validation XSD au gate local | — | non | 83-1, 83-4, 83-5a |
| 83-6 — Ancien rapport retiré, manuel et solde | partie A : `GET /api/v1/reports/vat` et son export retirés (`404`), onglet *Rapports* → *TVA* retiré, ⚠️ notes de version (ex-83-2c, C-0-8) ; partie B : chapitre « Décompte de TVA » du manuel utilisateur et d'administration achevé, `docs/api-external.md` complet des routes `…/vat-periods/…`, PDF régénérés non commités ; partie C : dette des stories de l'epic (plafond ci-dessous) ; notes de version assemblées | — | non | toutes les autres (83-1a à 83-5b) |

Ordre : 83-1, puis 83-2, 83-3, 83-4 (fiches validées en parallèle, développement l'un après l'autre : un seul
travail lourd sur la station), puis 83-5b, puis 83-6. Le découpage préventif s'applique dès la fiche ; l'epic reste
dans huit à dix stories (83-5a comprise). *(Annoté le 2026-12-06 : après les découpages, dix stories — 83-1a, 83-1b,
83-2a, 83-2b, 83-3a, 83-3b, 83-4a, 83-5a, 83-5b, 83-6 ; regroupements C-0-7 et C-0-8.)*

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic (LOW de revue hors périmètre, constats tracés pendant l'epic).
Le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune déclarée au kickoff : la liste des P3 et P4 des modules touchés n'a pas pu être relue (pas d'accès GitHub
pour ce travail). La story 83-6 peut en absorber si le mainteneur en donne la liste.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-report/src/{vat_report,pdf,csv,lib}.rs`, `tests/vat_report_*.rs` | 83-2, 83-3, 83-6 (retrait) | 54 (totaux de TVA) |
| `crates/kesh-api/src/routes/reports.rs`, `services/rapports.rs`, `lib.rs` (registres de routes) | 83-1, 83-2, 83-3, 83-5b, 83-6 (retrait) | 54, 82 (routes neuves) |
| calcul du formulaire (`kesh-core/src/accounting/…`), `kesh-db` (lecture des lignes codées) | 83-1, 83-3, 83-4 | 82 (lignes codées, recodage), 84 (dépôt figé) |
| `crates/kesh-vat` | 83-5b | 86 (TDFN) |
| `frontend/src/lib/features/reports/` (`VatReportView.svelte`), `frontend/src/routes/(app)/reports/` | 83-2, 83-6 (retrait) | 54, 55, 56 |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | 81, 82 : un bloc par story, compteur recompté |
| `docs/manual/fr/user-manual.tex` (chapitre TVA), `admin-manual.tex`, `docs/api-external.md` | toutes | 81, 82 ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

⚠️ **L'Epic 82** (`epic/82-saisie-recodage`, en développement) écrit des lignes codées (assistant, recodage,
prestataires) et touche le manuel de la TVA et ses écrans ; ses fiches parlent de l'ancien rapport « jusqu'à
TVA-3 ». À l'intégration des trois epics, relire ensemble le manuel, `api-external.md` et les écrans de rapport.

## Notes de version

*Assemblées le 2026-12-08 à l'intégration de fin d'epic (après la fusion de l'Epic 82) depuis la section « Notes de
version » de la fiche 83-6 (AC-17, qui recopie celles des fiches 83-1b, 83-2, 83-3a, 83-3b, 83-4a, 83-5b), plus les
reprises de l'intégration. Le `CHANGELOG.md` s'assemble à la release commune des Epics 81, 82 et 83.*

- ⚠️ **En tête — changement de contrat de l'API** : `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export`
  **n'existent plus** (route absente : `404`, ou, là où Kesh sert l'application, la page de l'application — lire le
  corps, non le seul code d'état). Le décompte se lit par `GET /api/v1/vat-periods/{year}` (périodes de l'année),
  `GET /api/v1/vat-periods/{year}/{period}/form` (le formulaire, chiffre par chiffre, et les lignes comptées),
  s'exporte par `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv`, se contrôle par
  `…/concordance` et se télécharge au format XML de l'AFC par `…/xml`, fichier à importer au portail de l'AFC
  (chemins exacts : `docs/api-external.md`). Il n'y a ni période de transition ni `/api/v2`. L'ancien rapport
  calculait la TVA due depuis les factures validées : il ne se reproduisait pas depuis le grand livre (#390) et
  perdait les avoirs d'une période déjà passée (#391).
- ⚠️ **Changement de contrat de l'API (83-4a)** — Un code d'acquisition porte désormais un chiffre (`formBox`),
  **obligatoire** : 400 ou 405, le chiffre de sa déduction (un `formBox` 383 est refusé, `FormBoxNotAllowed`) ;
  `atDate.formBox` reste le chiffre de la dette. `GET /api/v1/vat-codes/proposal` rend `acquisitionCodeId` ;
  `POST /api/v1/vat-codes/swiss-set` rend `codesRetired`.
- **Retiré** — L'onglet *Rapports* → *TVA* ; une ancienne adresse `/reports?tab=vat` mène au décompte.
- **Ajouté (83-1)** — Le formulaire de décompte de TVA (méthode effective) se calcule depuis les lignes codées du
  grand livre : `GET /api/v1/vat-periods/{year}` (périodes de l'année selon sa périodicité) et
  `GET /api/v1/vat-periods/{year}/{period}/form` (chiffres 200 à 910, ventes et acquisitions par taux, impôt dû ou
  avoir, et, pour chaque chiffre, les lignes comptées). Une diminution de contre-prestation compte dans la période de
  son écriture ; une écriture compte quelle que soit sa provenance (#390, #391, #1605).
- **Ajouté (83-2)** — L'écran *Mensuel* → *Décompte TVA* : le formulaire de l'AFC (méthode effective) d'une période,
  ses chiffres et leurs libellés, la mention « provisoire » d'une période en cours, les avertissements, et, pour
  chaque chiffre, les lignes du grand livre qui le font, chacune avec un lien vers son écriture ; PDF au format du
  formulaire, dans la langue de la société, et CSV des lignes comptées chiffre par chiffre.
- **Ajouté (83-3a)** — La concordance de la TVA : `GET /api/v1/vat-periods/{year}/{period}/concordance` compare
  l'impôt du formulaire au mouvement complet des comptes de TVA due et d'impôt préalable, et liste chaque ligne
  d'écriture qui explique la différence : TVA sans code sur un compte de TVA, TVA comptée hors d'un compte de TVA ou
  sur le compte de l'autre côté, ligne codée que le formulaire ne compte pas, TVA qui s'écarte de base × taux. La
  différence est toujours égale à la somme des écarts listés. Un avoir y est vu comme toute autre écriture (#392).
- **Ajouté (83-3b)** — L'écran du décompte de TVA montre la **concordance** de la période : le formulaire en regard
  des comptes de TVA due et d'impôt préalable, et la liste des écritures qui expliquent la différence, avec un lien
  vers chacune (#392). Pour un Administrateur ou un Comptable, la phrase des documents non codés mène à l'écran
  *Recoder la TVA des écritures* (intégration avec l'Epic 82).
- **Ajouté (83-3b, 83-4a)** — Le formulaire, l'écran et le PDF du décompte de TVA listent les corrections de
  l'impôt préalable (410, 415, 420) écriture par écriture, avec leur motif, le libellé de l'écriture ; pour chaque
  code d'achat partiellement déductible, ils montrent à titre d'information la base, la part déductible et la part
  non déductible attendues, et l'impôt préalable effectivement déduit ; ils avertissent quand l'impôt préalable
  déduit dépasse la part déductible (part non déductible non scindée), et quand un chiffre de correction est négatif
  sur la période. Aucun chiffre du formulaire ne change (#393, en partie).
- **Modifié (83-4a)** — L'impôt sur les acquisitions a deux familles de codes dans le jeu suisse, comme l'impôt
  préalable : `APSETRM` et `APSETRMRED` (impôt préalable déduit sur charges, chiffre 400), `APSETRI` et `APSETRIRED`
  (déduit sur investissements, chiffre 405) ; elles remplacent `APSETR` et `APSETRRED`. La dette reste au chiffre 382
  ou 383 selon la date. Le formulaire porte la déduction au 400 ou au 405 selon le code. Kesh propose la famille qui
  correspond au code par défaut du compte (charges ou investissements). Le jeu compte vingt-neuf codes.
- **Modifié (83-4a)** — Au formulaire de TVA, une vente dont la TVA correspond à un **ancien taux** va au chiffre de
  l'ancien taux (302, 312, 342), qu'elle soit au crédit (vente) ou au débit (diminution), et non au chiffre du taux
  de la date.
- **Ajouté (83-4a)** — Le formulaire de TVA **signale, sans bloquer**, une vente datée d'après un changement de taux
  mais saisie à l'ancien taux, et une ligne datée d'avant un changement mais saisie au nouveau taux
  (`VAT_FORM_RATE_OF_OTHER_PERIOD`). Une contre-passation n'est jamais signalée : elle reprend à dessein le taux de
  l'écriture qu'elle annule ; la diminution d'une vente ancienne à son taux non plus.
- **Ajouté (83-5b)** — Le décompte de TVA se télécharge au format XML que le portail de l'AFC importe (eCH-0217
  2.0.0) : `GET /api/v1/vat-periods/{year}/{period}/xml` et bouton *XML* de l'écran du décompte. Le fichier se
  remplit depuis le formulaire tiré du grand livre ; Kesh refuse un formulaire qui laisse des lignes non comptées,
  réunit tous les refus de l'AFC qu'il sait contrôler (TVA-0005 à TVA-0007, chiffre de contrôle de l'UID) et dit les
  avertissements (période inhabituelle, ligne 383 unique, écart entre l'impôt du grand livre et celui du fichier,
  période en cours). Décompte rectificatif (type 2) servi.
- **Corrigé (83-6, solde)** — À l'écran du décompte, un export PDF ou CSV encore en cours ne grise plus les boutons
  d'export de la période choisie entre-temps.
- **Corrigé (83-6, solde)** — PDF du décompte : le deux-points s'écrit collé au mot, sur les lignes *Numéro TVA*,
  *Établi le* et *Période* du PDF du décompte, comme le reste du formulaire.
- **Corrigé (intégration)** — La confirmation « Remplacer le brouillon ? » de l'Assistant TVA dit ce que *Remplacer*
  fait : les lignes et le journal sont remplacés, un libellé déjà saisi est gardé (elle annonçait le brouillon entier
  écrasé) (#1849).
- **Documentation (83-6, solde)** — Le manuel dit ce que le décompte de TVA ne lit pas (lignes sans code, autre
  juridiction, TVA différée, jours non inscrits, documents non codés, méthodes et mode non servis) (#1692).
- **À savoir** —
  - Seules les lignes **codées** comptent. Jusqu'aux documents codés (Epic 85), une vente facturée, un avoir ou un
    solde n'entrent au formulaire qu'une fois leur écriture recodée ; d'ici là, leur TVA — et la TVA reportée par
    l'écriture d'ouverture — apparaissent à la concordance comme « TVA sans code sur un compte de TVA » : ces écarts
    ne sont pas des erreurs (limite acceptée par le décideur TVA, 2026-12-06).
  - Le formulaire n'est servi qu'en méthode effective et en contre-prestations convenues ; une année non réglée, non
    assujettie, en TDFN, en taux forfaitaire ou en contre-prestations reçues est refusée par
    `409 VAT_FORM_UNAVAILABLE`, qui en dit la raison.
  - La part déductible d'un code d'achat est celle du code **aujourd'hui** : la changer modifie l'information de la
    part non déductible et fait apparaître des écarts base × taux sur les périodes passées, jamais leurs chiffres.
    Les factures fournisseur déduisent encore la TVA en entier jusqu'aux documents codés ; Kesh ne calcule pas les
    corrections de la double affectation, de la part privée ou des subventions : l'écriture codée 410, 415 ou 420 se
    passe à la main, avec son motif en libellé.
  - Le décompte de concordance annuelle (type 3) est refusé jusqu'aux décomptes déposés (Epic 84) ; quand l'impôt
    calculé par le fichier XML (base × taux) diffère de celui du grand livre, Kesh le signale par un avertissement,
    sans refuser le fichier ni proposer d'écriture d'ajustement : l'écart se lit et se corrige à la concordance
    (limites acceptées par le décideur TVA, 2026-12-06).
  - Le portail de l'AFC affiche à l'import un avertissement d'écart sur le chiffre 500 ou 510 : il est connu et
    faux ; le manuel l'explique.
  - Une installation qui portait les anciens codes `APSETR` ou `APSETRRED` (versions de développement) les voit
    désactivés par *Installer le jeu suisse*, leurs écritures intactes et déduites au 400 comme avant.

**Issues** — la PR de la release commune porte `closes` : #390, #391, #392, #1605, #1692, #1849 ; et `refs` : #393
(fermeture partielle : les corrections et la part non déductible sont lues ; leur calcul reste à venir).

## Décisions du mainteneur

- 2026-12-04 : numéro (Epic 83) ; issues reprises par les epics TVA : #390, #391, #392 (et #525, #1198 ailleurs).
- 2026-12-06 : Epics 81, 82 et 83 dans une seule release ; ancienne route remplacée sous `/api/v1/`, ⚠️ en tête des
  notes ; #390, #391, #392 et #1605 fermées par l'Epic 83, #393 en partie ; licence des XSD toujours ouverte : test de
  forme en CI, validation XSD au gate local.

## Questions au mainteneur (ouvertes)

Celles de la conception (§ 13) qui touchent l'epic, et celles des fiches, reportées au registre
`_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md`.
