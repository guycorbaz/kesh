# Story 86-1 : Activités et taux nets, côté serveur

Status: split

<!-- Fiche découpée le 2026-12-10 (arbitrage C-0-16 du registre `epic-86-choix-autonomes.md`), après la validation P2
     ciblée qui a vu deux défauts recyclés (contrepartie (2) de C-0-15). Son contenu est passé, sans perte, dans les deux
     fiches ci-dessous ; seul son Change Log reste ici, tel quel. -->

**Epic** : 86 — TDFN et taux forfaitaires. Cette fiche **n'est plus développée**. Elle est remplacée par :

- **86-1a** — `86-1a-activites-taux-nets-domaine.md` : droit (`kesh_vat::droit`), règles pures de l'activité, du taux
  net et de l'avertissement de méthode, migration `20261218000001_vat_activities.sql`, entités, dépôts, sauvegarde et
  export (anciens AC-1 à AC-10 et AC-13 à AC-16 ; AC-25 en commun).
- **86-1b** — `86-1b-activites-taux-nets-routes.md` : règle du code d'activité dans `valider_code` et sa tolérance,
  `activityId` sur `vat-codes`, routes des activités et des taux nets, proposition et confirmation des codes, audit,
  i18n, `docs/api-external.md` (anciens AC-11, AC-12 et AC-17 à AC-24 ; AC-25 en commun). **Dépend de 86-1a.**

Chaque fiche porte la table de correspondance « ancien AC → nouvel AC » et garde les numéros d'origine des choix
(`C-1-n`) et des questions (`Q-1-n`). Les renvois « 86-1 » des fiches sœurs se lisent : tables, `kesh_vat::droit`,
règles pures, lectures et dépôts → 86-1a ; routes, formes JSON, proposition, codes d'activité, audit → 86-1b.

## Change Log

- 2026-12-10 — Fiche créée (agent de fiche, mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW ; tous issus de la fiche
  d'origine (aucune remédiation antérieure). Remédié : (M1) refus `ActivityRequired` qui figeait un code existant →
  tolérance de l'existant, C-1-11, AC-17 ; (M2) équivalence `flat_rate` proposée à toutes les sociétés → associations
  seulement, C-1-13, AC-11 ; (M3) libellé proposé en français en dur et pouvant dépasser 128 caractères → localisé et
  tronqué, C-1-12, AC-11 ; (M4) corps et réponses des routes non définis → « Formes JSON », AC-18 ; (M5) soustracteur
  `total - 73` oublié et « 108 » faux → AC-5.1 et AC-5.2 ; (M6) dérogation de splitting non tenue → signal levé,
  coupe 86-1a / 86-1b proposée ; LOW : registre à cinq entrées et état lu des constantes de l'art. 86 (AC-6), doc de
  `kesh-core` pour `SEUIL_LIBERATION` (AC-7), précision du taux (AC-9), nom `avertissements_methode_du_taux` (AC-10),
  type `CodeExistant` (AC-11), ordre des règles (AC-12), version du code de vente qui reçoit une équivalence (AC-21),
  squash par `scripts/regen-test-schema.sh` et `sha384sum` (AC-5.5, AC-5.6), migrations des Epics 84 bis et 87 (AC-5.1).
  Statut laissé à `drafted` : MEDIUM rendus, passe suivante requise.
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW avant
  remédiation. MEDIUM : (M1, **recyclé**, né du LOW L5 de la P1) l'AC-10 renommée `avertissements_methode_du_taux` sur
  une prémisse fausse — 86-3 appelle `vat_activities::avertissements_taux_net` et nomme la sienne
  `avertissements_taux_net_des_lignes` → nom d'origine rétabli, publique, C-1-15 ; (M2, **recyclé**, né du M3 de la P1)
  libellé proposé localisé dans une « locale de la société » vague et sans retrait des marques d'isolation de Fluent
  (`U+2068`, `U+2069`), qui seraient stockées → langue comptable et retrait, comme `bank_accounts.rs:1194-1207`, test et
  mutation ; (M3, fiche d'origine, vu par l'axe C-1-11) `ActivityRequired` et `ActivityNotSwiss` contradictoires pour un
  code d'une autre juridiction que `CH` → règle limitée aux codes suisses, C-1-16. LOW remédiés : `analyser` rend la
  variante du refus différé (le champ `activityId` ne suffit pas à reconnaître `ActivityRequired`) ; tests e2e de la
  tolérance précisés (montage en SQL, méthodes sans `effective`, code employé → `409`, code `DE`) ; `est_association`
  passée en `pub(crate)` ; citations du test P6 (`:166-182`, `:268-272`, sites de 72/73/107) ; registre : valeur d'un
  tableau rendue `"3, 12"` (reprise 86-6) ; `list_by_company` générique en `Executor` (reprise 86-3) ; formes JSON
  complétées (réponse `201 { codes, updatedCodes }` de la confirmation, C-1-14 ; `expectedRate` en chaîne décimale en
  pour-cent ; `GET /{id}` ; valeurs de `includeInactive`) (reprise 86-2) ; contexte « Taille et splitting ». Arbitrage
  C-0-15 appliqué à la dérogation (motif et deux contreparties ; le MEDIUM M6 de la P1 est clos par lui) ; **constat
  écrit** : deux défauts recyclés vus, la contrepartie (2) de C-0-15 est remplie — découpage à décider par
  l'orchestrateur. Statut laissé à `drafted` : MEDIUM rendus, passe suivante requise.
- 2026-12-10 — **Découpage (C-0-16)** : la contrepartie (2) de C-0-15 étant remplie (deux défauts recyclés vus en P2),
  l'orchestrateur a décidé le découpage ; contenu réparti entre `86-1a-activites-taux-nets-domaine.md` (anciens AC-1 à
  AC-10, AC-13 à AC-16, AC-25 ; C-1-1, C-1-3, C-1-6, C-1-10, C-1-15, Q-1-1, Q-1-2) et
  `86-1b-activites-taux-nets-routes.md` (anciens AC-11, AC-12, AC-17 à AC-25 ; C-1-2 à C-1-14, C-1-16, Q-1-3 ; C-1-3,
  C-1-6, C-1-10 en commun), avec deux choix de découpage neufs (C-1-17 : anciens AC-11 et AC-12 en 86-1b ; C-1-18 :
  valeurs d'attente de `VatCodeFields` en 86-1a). Statut `split`.
