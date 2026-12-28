# Story 86-5a — Formulaire, XML et dépôt TDFN, côté serveur

Status: split

Fiche découpée le 2026-12-10 par l'arbitrage **C-0-18** du registre (`epic-86-choix-autonomes.md`), après la
validation P2 ciblée, qui a rendu un défaut recyclé (C-0-15). Son contenu est repris, sans perte, par :

- **86-5a1** — `86-5a1-formulaire-xml-tdfn-serveur.md` : calcul du formulaire TDFN, concordance de période, XML
  `simpleTaxRateMethod`, instantané et sa conversion (le XML d'un brouillon se tire de l'instantané) ; 30 AC.
- **86-5a2** — `86-5a2-depot-tdfn-serveur.md` : dépôts, brouillon périmé, rectificatif, concordance annuelle, gel du
  taux net (`VAT_NET_RATE_FROZEN`) ; 15 AC ; dépend de 86-5a1. *(Annoté le 2026-12-17 : le gel du taux net est devenu
  l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`, jamais un refus — décision du décideur TVA sur les périodes
  déposées ; voir 86-5a2.)*

Chaque fiche porte une table de correspondance « ancien AC → nouvel AC » ; les choix `C-5a-n` et les questions
`Q-5a-n` gardent leur numéro. La fiche des taux forfaitaires (86-6) est sortie de l'epic par le même arbitrage
(ex-86-6, epic de suite). Le texte complet de cette fiche avant découpage est dans l'historique git (commit qui
précède le découpage).

## Change Log

- 2026-12-10 — Fiche créée (`bmad-create-story`, mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, contexte frais). Décompte avant remédiation : **0 CRITICAL, 0 HIGH,
  9 MEDIUM, 11 LOW**, tous de la fiche d'origine (aucune passe antérieure, donc aucun recyclage). MEDIUM : (M1)
  dérogation à la règle de splitting non tenable au sens du `CLAUDE.md` → section réécrite, **signal de splitting**
  déclaré, découpage 86-5a-i / 86-5a-ii proposé ; (M2) garde `409` de l'export (C-5a-11, AC-G4) contraire à la D-1 (a)
  de 86-5b et à la conception → garde retirée, export servi dans la mise en page effective jusqu'à 86-5b, test de
  robustesse ; (M3) taux net absent : `LigneParActivite.rate` non facultatif, comptage ambigu → `rate`, `ownRate`,
  `tax` facultatifs, ligne comptée au 200 et à l'activité, instantané à taux obligatoire (AC-B5, AC-D1, point 3) ; (M4)
  boucle du calcul (`vat_form.rs:1022-1043`) absente de l'inventaire : une contribution d'activité serait allée à
  `supplies_per_rate`, et le cumul `effet_sur_les_totaux` rendrait `inputTax = −415` → routage écrit, `supplies_per_rate`
  vide en TDFN, M14, M16 ; (M5) brouillon périmé (`depots_tva.rs:452`, `EcartParTaux.category: String`) non traité, la
  ligne `:472` étant rangée sous AC-D6 → AC-D7, M15 ; (M6) libellé `VAT_NET_RATE_FROZEN` à l'écran des activités attendu
  par la D-3 de 86-2 → AC-G7, D-11, une capture ; (M7) AC-E3 (b) : période TDFN trimestrielle non constructible par
  l'API (`vat_settings.rs:217-218`) → test unitaire ; (M8) 415 TDFN porté par la ligne de base, perdu en silence si
  l'année repasse en effective → Q-5a-8, limite au manuel et aux notes, signalé à 86-8 ; (M9) formes attendues par 86-5b
  (D-1 b, d, e) → `box`, `label`, champs de la concordance annuelle, C-5a-26, Q-5a-7 (avertissements des parts hors
  formulaire). LOW remédiés : `valeur` d'une constante tableau au registre (C-5a-25) ; signature de `vers_vat_return`
  et `AppError::Internal` (AC-E1) ; construction de `CodeDuFormulaire` par `vat_lines::code_du_formulaire` (AC-G2, T7) ;
  décomptes d'AC-B7 et AC-B8 recomptés ; AC-G3 (`vat_form_tests.rs:268` inchangé, `:772` en taux forfaitaire) ;
  `method` déjà dans la réponse ; lignes 2458-2466 et 2877 de `docs/api-external.md` ; correction sans chiffre ;
  réemploi de `contributions_de_vente` (DRY) ; chemin de `i18n-keys.test.ts` ; écart avec 86-7 D-6 recontrôlé (sans
  effet fonctionnel, signalé). Symptômes grepés par la valeur dans la fiche (`409`, `garde`, `rate: Decimal`, `23`,
  `20`, `angle mort`, `Dérogation`). Statut laissé `drafted` (des MEDIUM ont été rendus).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée, contexte frais). Décompte avant remédiation : **0
  CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**. MEDIUM : (M1, **recyclé** — né de la remédiation P1 du MEDIUM « taux net absent »)
  l'instantané à `rate`, `ownRate`, `tax` obligatoires rendait `AppError::Internal` (`500`) sur la concordance annuelle
  (`concordance_annuelle.rs:111`, `:168`, `:190`, qui tire l'instantané du grand livre sans filtrer les avertissements
  bloquants) pour une année TDFN dont une activité n'a pas de taux net → champs facultatifs (AC-D1, AC-D3, AC-C5), C-5a-27,
  test e2e, M17 ; (M2, **de la remédiation P1**, texte provisoire en attente d'arbitrage) la section de splitting
  déclarait un signal sans les deux contreparties de C-0-15 et sa coupe plaçait AC-D1/AC-D2 dans le second temps alors que
  le XML d'un brouillon se tire de l'instantané → section réécrite (dérogation C-0-15, deux temps ordonnés, AC-D1/AC-D2
  au temps 1, découpage rétabli sur défaut recyclé). LOW remédiés : recompte d'AC-B7 faux (20 → **12** constructions
  littérales d'`EntreeFormulaire`, neuf en tests, trois signatures écartées — recompté par `grep -rnE`) ; renvois précisés
  (86-1a/86-1b, 86-4a, ex-86-7 et ex-86-8, C-0-16 et C-0-17) ; migrations d'autres epics (reprise de 86-1 P1) ; ce que la
  TDFN compte pour une base d'acquisition (Q-4-5), diminution d'exportation (reste codée, réduit le 220), diminution non
  codée (jamais lue, reprise par le recodage) — reprises de 86-4 P1 et P2 ; exemple de repli du libellé de
  `VAT_NET_RATE_FROZEN` (retiré par 86-2, sinon ici). Vérifié sans rien à remédier : chaque ligne citée par P1 relue au
  code (`vat_form.rs:398-412`, `:1022-1043`, `:726`, `:189-197`, `:542`, `:1453` ; `vat_xml.rs:594`, `:718` ;
  `depots_tva.rs:452-488`, `:211-222`, `:1090-1102` ; `vat_settings.rs:217-218`, `:344` ; `concordance_annuelle.rs:720-735`),
  garde de l'export retirée (cohérente avec 86-5b D-1 (a)), exemple chiffré (200 = 13 500, 299 = 12 000, 500 = 886.00),
  Q-5a-7 (écart avec 86-5b C-5b-9 signalé). Symptômes grepés par la valeur dans la fiche : `rate`/`ownRate`/`tax`
  obligatoires, `obligatoire`, `20`/`17`, `86-1`, `86-4`, `86-7`, `86-8`, `signal de splitting`. Statut laissé `drafted`
  (des MEDIUM ont été rendus).
- 2026-12-10 — **Découpage (C-0-18)**. Contenu réparti entre 86-5a1 (ex-AC-A1, AC-B1 à AC-B12, AC-C1 à AC-C4,
  AC-D1 partie pure, AC-D2, AC-E1 à AC-E4, AC-G1 à AC-G4, AC-G5, AC-G6 et AC-H1 en partie) et 86-5a2 (ex-AC-C5, tests
  e2e d'AC-D1, AC-D3 à AC-D7, AC-F1 à AC-F4, AC-G7, AC-G5, AC-G6 et AC-H1 en partie) ; promesses « en 86-6 » retirées
  dans les deux (ex-86-6, epic de suite ; le formulaire garde `method_not_served` pour `flat_rate`) ; C-0-19 appliqué
  (parts au seul `/shares`). Statut `split`.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). Renvoi vers
  86-5a2 annoté (le refus `VAT_NET_RATE_FROZEN` devenu l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`). Statut
  `split` gardé (fiche découpée, sans contenu propre).
