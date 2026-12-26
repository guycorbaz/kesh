# Epic 86 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; questions `Q-<story>-<k>` ; un numéro
en double se renumérote). Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le
décrit ; les questions produit sont tranchées comme le dirait la conception, et le développement suit cette réponse
en attendant celle du mainteneur.

## Choix

- **C-0-1** (kickoff, 2026-12-10) — Branche `epic/tva-6-tdfn`, partie de la tête de `epic/tva-4-depots`
  (`75f6a73c5`). Préparation seule (fiches et validations) ; au début du développement, la branche reprend la tête de
  l'Epic 84 terminé et celle de l'Epic 85 (`epic/tva-5-documents`), puis chaque fiche recontrôle à son étape 0 les
  lignes de code qu'elle cite. Alternative : partir de `epic/tva-5-documents` (identique à `75f6a73c5` au kickoff,
  sans fiche d'epic). Réversible : oui (rien n'est développé).
- **C-0-2** (kickoff) — **Une seule migration** (`20261218000001_vat_activities.sql` : `vat_activities`,
  `vat_net_rates`, `vat_codes.activity_id`), dans 86-1, comme la conception (§ 9.1, TVA-6.1). Horodatage pris au-delà
  des migrations attendues de l'Epic 85 ; à l'intégration, l'ordre se contrôle et la migration se renomme **avant**
  toute application persistante si l'Epic 85 a pris une date postérieure (P8). Toutes les valeurs d'énumération
  déclarées d'emblée (`method` : `net_tax_rate`, `flat_rate`).
  *(Annoté le 2026-12-17 : une seconde migration, `20261218000002_journal_line_vat_activity.sql`, est portée par 86-3b
  — décision du décideur TVA sur Q-3-8 ; écart déclaré par 86-3b C-3b-2. Voir l'entrée « Décisions du décideur TVA sur
  Q-3-8, Q-3-9, Q-3-10 et les points confirmés ».)*
  *(Annoté le 2026-12-17 : l'écart à « une seule migration » est accepté par l'orchestrateur — deux migrations, 86-1a
  `20261218000001` et 86-3b `20261218000002`. Voir l'entrée « Décision de l'orchestrateur : deux migrations ».)*
- **C-0-3** (kickoff) — **Partage avec l'Epic 85** : l'Epic 85 code les documents ; 86-4 traite la date en TDFN ou en
  taux forfaitaire (facture comptabilisée TVA comprise contre le code d'activité, aucune ligne de TVA ; facture
  fournisseur sans impôt préalable). La fiche d'epic de l'Epic 85 n'existait pas au kickoff : 86-4 écrit ce qu'elle
  attend (section *Dépendances*) et se recontrôle à son étape 0 ; si l'Epic 85 couvre déjà la TDFN, 86-4 se réduit à
  ce qu'il laisse. Alternative : laisser la TDFN des documents à l'Epic 85 (conception 5.2, « TDFN … respectés à la
  date ») — écartée tant que sa fiche ne le dit pas, la conception plaçant aussi les documents en TDFN en 6.2.
- **C-0-4** (kickoff) — **Écriture de décompte en TDFN** (conception 6.3, « contre un compte choisi ») : la
  conception la branchait sur TVA-4.3, que l'Epic 84 a sorti dans un epic à part, accepté par le mainteneur
  (« Comptabiliser et payer »). 86-7 y branche la TDFN et le taux forfaitaire. **Si cet epic n'est pas dans la branche
  quand 86-7 se développe**, la story ne se développe pas seule (elle écrirait une seconde écriture de décompte) :
  l'orchestrateur la déplace dans l'epic « Comptabiliser et payer », dont la fiche couvre alors toutes les méthodes,
  et 86-9 le note. Alternative : écrire ici toute l'écriture de décompte (doublon de l'epic accepté).
- **C-0-5** (kickoff) — **Dix stories**, solde compris : 86-1, 86-2, 86-3, 86-4, 86-5a, 86-5b, 86-6, 86-7, 86-8,
  86-9. Epic de fonctionnalité nouvelle, dit au kickoff (§ *Travailler à plusieurs développeurs*) ; borne de dix de la
  TVA. Découpage serveur puis écran pour les activités (86-1, 86-2) et le formulaire (86-5a, 86-5b) ; 86-3, 86-6 et
  86-8, petites, portent serveur et écran. Aucune fiche ne se découpe davantage sans accord de l'orchestrateur.
  *(Annoté le 2026-12-17 : onze stories depuis l'ajout de 86-3b, demandée par le décideur TVA sur Q-3-8 — même entrée.)*
- **C-0-6** (kickoff) — **Constantes de droit non confirmées dans `kesh-vat`**, module neuf `kesh_vat::droit` avec
  son registre `CONSTANTES_A_CONFIRMER` (nom, valeur, source, état lu), en centimes, centièmes de pour-cent ou
  nombres de périodes (la crate n'a aucune dépendance). Les constantes de la TDFN et du taux forfaitaire déjà écrites
  dans `kesh-core` (`SEUIL_TDFN_CHIFFRE_AFFAIRES`, `SEUIL_TDFN_IMPOT`, `PERIODES_MIN_EFFECTIVE_AVANT_TDFN`,
  `PERIODES_MIN_TDFN_AVANT_EFFECTIVE`, `PERIODES_MIN_TAUX_FORFAITAIRE`, `PERIODICITES_TAUX_FORFAITAIRE`) passent dans
  `kesh_vat::droit` : `kesh-core` les **lit** (conversion, jamais un second littéral), et un test garde l'égalité.
  Les constantes de la méthode effective restent où elles sont (hors périmètre). Le registre `CONSTANTES_A_CONFIRMER`
  de `kesh-core` renvoie aux noms passés dans `kesh-vat` (une seule liste vivante par constante). Motif : consigne
  du kickoff « en un seul endroit » ; aujourd'hui, la périodicité du taux forfaitaire est écrite trois fois et
  différemment (`PERIODICITES_TAUX_FORFAITAIRE` = toutes, `PERIOD_MONTHS_FLAT_TAX_RATE` = trimestre et année,
  avertissement `FLAT_RATE_PERIODICITY_UNCONFIRMED` hors annuel) — 86-6 les ramène à une seule.
- **C-0-7** (kickoff) — **Taux net annuel** (`vat_net_rates.year`, conception § 1.4). Le changement de taux décidé
  par l'AFC en cours de période (art. 81 al. 2 OTVA) n'est pas modélisé : limite écrite au manuel, issue ouverte par
  86-1. Alternative : `valid_from` dans l'année (écartée : hors conception, et le formulaire d'une période devrait
  scinder une activité).
- **C-0-8** (kickoff) — **`vat_net_rates.own_rate`** (booléen, vrai par défaut), colonne ajoutée au schéma de la
  conception : chaque activité codée dans une année porte le taux que l'AFC lui applique pour l'année — son taux
  propre, ou le taux d'une autre activité. Kesh ne déduit **aucun** taux d'une règle de droit qu'il ne connaît pas
  (activité sans taux propre). L'avertissement des 10 % (art. 86 al. 1 OTVA) vise une activité dont le taux n'est
  pas propre et dont la part de l'année passe le seuil ; celui de la caducité (art. 86 al. 4) vise un taux propre
  sous le seuil trois périodes fiscales de suite. Alternative : déduire le taux d'une activité sans taux propre (règle
  non lue dans `droit-tva.md`) ; ou ne pas pouvoir avertir des 10 % (conception § 1.4 l'exige).
  *(Annoté le 2026-12-17 : « dont la part de l'année passe le seuil » est **faux** depuis la décision du décideur TVA sur
  Q-3-1 (entrée datée ci-dessous) — l'avertissement vise trois années civiles closes consécutives au-delà du seuil
  (dépassement régulier), jamais une seule année ; `own_rate` et son rôle restent.)*
- **C-0-9** (kickoff) — **Codes d'activité proposés** à la création d'une activité : `ACT<numéro>` au taux légal
  normal (suffixes `RED`, `HEB`), méthodes de validité {`net_tax_rate`, `flat_rate`}, et les équivalences avec le code
  de vente suisse de même catégorie (vers la méthode de l'activité, et l'inverse vers `effective`), proposées et
  confirmées. Le code court reste modifiable par l'utilisateur ; Kesh ne lit jamais le nom d'un code (genre,
  activité, catégorie). Un code par activité et par catégorie légale affichée : « un par taux net accordé »
  (`codes-tva-final.md`) dans le cas courant d'une seule catégorie. Alternative : codes `TDFN<rang>` (moins stables :
  le rang change si une activité se désactive).
- **C-0-10** (kickoff) — **Débiteurs et créanciers au changement de méthode** (art. 79 al. 4, art. 81 OTVA) : en
  convenu, rien n'est proposé (la créance et la dette ont été déclarées dans leur période, *déduit*, écrit comme tel
  au manuel) ; en reçu, l'Epic 87. 86-8 ne propose que la reprise de l'impôt préalable (effective → TDFN) et le
  dégrèvement ultérieur (TDFN → effective).
- **C-0-11** (kickoff) — Le formulaire d'une année en TDFN **et** en contre-prestations reçues reste non servi
  (`consideration_not_served`) jusqu'à l'Epic 87 ; l'ordre des contrôles de service (méthode, puis mode, puis
  inscription) reste celui de 83-1a, la méthode TDFN cessant seulement d'être un motif.

- **C-0-12** (orchestrateur, après les fiches) — **L'epic « Comptabiliser et payer » existe** : branche
  `epic/tva-4b-comptabiliser`, fichier `epic-tva4b-comptabiliser-payer.md`, fiches tva4b-x en cours d'écriture.
  86-7 s'aligne sur ses noms partagés ; la règle C-0-4 tient (si tva4b n'est pas dans la branche au développement de
  86-7, la story s'y déplace). La garde « écriture de décompte non codable » revient d'abord à tva4b-1 (même risque en
  méthode effective) ; 86-7 ne la pose que si tva4b-1 ne l'a pas fait.
- **C-0-13** (orchestrateur, arbitrage Q-3-5 / Q-6-2) — Les avertissements des 10 % et de la caducité (art. 86 OTVA)
  sont une règle de la **TDFN** : ils ne valent pas pour le taux forfaitaire. 86-3 s'aligne sur 86-6.
  *(Annoté le 2026-12-17 : confirmé par le décideur TVA, décision Q-3-1, point 5.)*
- **C-0-14** (orchestrateur) — **L'Epic 85 a sa fiche d'epic** (`epic-85-documents-codes.md`, fiches 85-1 à 85-8,
  migration `20261214000001`, antérieure à `20261218000001` : l'ordre de C-0-2 tient). 86-4 se recontrôle contre ses
  fiches (validation P1).

- **C-0-15** (orchestrateur, signal de splitting de 86-1 P1, et dérogations de 86-3, 86-4, 86-5a, 86-7, 86-8) —
  **Aucune fiche ne se découpe** : la borne de dix stories, solde compris, fixée au kickoff, l'interdit (un découpage
  porterait l'epic à onze stories ou plus). La dérogation à la règle de splitting est **acceptée** pour ces fiches,
  avec deux contreparties écrites dans chacune : (1) le développement se fait en **deux temps ordonnés**, chacun avec
  son commit et sa revue (la coupe proposée par la fiche : d'abord le domaine, la migration et les dépôts, puis les
  routes et l'écran) ; (2) si une passe de validation ou de revue voit un défaut **recyclé** (né d'une remédiation, ou
  revenu sous une autre forme), le découpage redevient la règle, et l'orchestrateur retire alors une autre story de
  l'epic (86-7, qui peut passer à l'epic « Comptabiliser et payer », C-0-4) pour rester dans la borne. Le motif de la
  dérogation, dans chaque fiche, est ce choix et non un argument sur les modules.

- **C-0-16** (orchestrateur, application de C-0-15 après la validation P2 ciblée de 86-1, deux défauts recyclés) —
  **86-1 se découpe** en 86-1a (droit, règles, migration, dépôts, sauvegarde) et 86-1b (routes, proposition et
  confirmation des codes, audit, `docs/api-external.md`), sur la coupe que la fiche écrivait. Pour tenir la borne de
  dix stories, **86-7 sort de l'epic** vers l'epic « Comptabiliser et payer » (`epic/tva-4b-comptabiliser`, C-0-4,
  C-0-12) : sa fiche reste sur la branche au statut `moved`, à reprendre par cet epic, qui couvre alors toutes les
  méthodes. Stories de l'epic : 86-1a, 86-1b, 86-2, 86-3, 86-4, 86-5a, 86-5b, 86-6, 86-8, 86-9 (dix).

- **C-0-17** (orchestrateur, application de C-0-15 après la validation P2 ciblée de 86-4, trois défauts recyclés) —
  **86-4 se découpe** en 86-4a (serveur : écritures des documents en TDFN, inventaire des chemins, API) et 86-4b
  (écran : avis, formulaires, i18n, manuel, captures, E2E). Pour tenir la borne de dix stories, **86-8 (transitions
  de méthode) sort de l'epic**, proposée à l'**Epic 87**, qui porte déjà la transition convenu ↔ reçu (conception 7.3) :
  toutes les écritures de transition au même endroit ; sa fiche reste sur la branche au statut `moved`. Si l'Epic 87
  ne la prend pas, elle ouvre un epic de suite de la TDFN (proposé au mainteneur). Stories de l'epic : 86-1a, 86-1b,
  86-2, 86-3, 86-4a, 86-4b, 86-5a, 86-5b, 86-6, 86-9 (dix). Alternative écartée : dépasser dix stories (borne du
  kickoff).

- **C-0-18** (orchestrateur, application de C-0-15 après la validation P2 ciblée de 86-5a, un défaut recyclé) —
  **86-5a se découpe** en 86-5a1 (calcul du formulaire TDFN, concordance de période, XML, instantané et sa conversion :
  le XML d'un brouillon se tire de l'instantané) et 86-5a2 (dépôts, brouillon périmé, rectificatif, concordance
  annuelle, gel du taux net `VAT_NET_RATE_FROZEN`). Pour tenir la borne, **86-6 (taux forfaitaires) sort de l'epic**
  vers un epic de suite (« Taux forfaitaires », proposé au mainteneur ; il peut recevoir aussi ex-86-8 si l'Epic 87 ne
  la prend pas) : sa fiche reste sur la branche au statut `moved`. Le taux forfaitaire reste donc non servi au
  formulaire (`method_not_served`) à la sortie de l'Epic 86 ; tout le reste de l'epic l'écrit générique (méthode lue
  du réglage, variante passée en paramètre) pour qu'il s'y branche sans reprise. Motif du choix de 86-6 plutôt qu'une
  autre : elle ne sert que les associations (`org_type`), et elle est la seule story sans laquelle la TDFN reste
  entière. **Fin de la cascade** : la borne est atteinte ; un signal de découpage ultérieur se déclare au Project Lead
  et ne fait plus sortir de story — la fiche concernée sépare alors strictement ses deux temps, chacun avec sa revue
  de code complète.
  *(Annoté le 2026-12-17 : 86-3b n'est pas une sortie ni un découpage ; c'est une story ajoutée par décision du
  décideur TVA sur Q-3-8, qui l'a préférée à un report — entrée « Décisions du décideur TVA sur Q-3-8, Q-3-9, Q-3-10 et
  les points confirmés ».)*
  *(Annoté le 2026-12-17 : le « gel du taux net `VAT_NET_RATE_FROZEN` » de 86-5a2 n'est plus un refus — il devient
  l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`. Voir l'entrée « Décision du décideur TVA : périodes déposées,
  avertir et non refuser ».)*
- **C-0-19** (orchestrateur, écart entre 86-5a Q-5a-7 et 86-5b C-5b-9) — Les avertissements des **parts** (10 %,
  caducité) ont une seule source : la route `GET /api/v1/vat-activities/shares` (86-3). Le formulaire ne les recopie
  pas ; l'écran du formulaire (86-5b) les lit par cette route. `VAT_NET_RATE_MISSING` reste au formulaire (bloquant).
- **C-0-20** (orchestrateur) — Les fiches de 86-1a, 86-1b, 86-4a, 86-4b, nées d'un découpage, reprennent une passe
  **complète** (P1) : ce sont des fiches neuves au sens de la boucle ; leur historique avant découpage reste à leur
  Change Log.

- **C-0-21** (décision du mainteneur, transmise à la reprise du 2026-12-10) — **Taux en français avec la virgule** :
  « 8,1 % » à l'écran, au PDF et au manuel (formatage existant réemployé) ; l'API garde ses chaînes décimales à point.
- **C-0-22** (décision du mainteneur, règle d'interface du 10.12) — Un formulaire de **quatre champs ou plus** s'ouvre
  dans un **panneau de la page**, plus dans une fenêtre ; une **fiche à historique** a sa **page entière** ; une
  **fenêtre de création rapide** reste permise, réduite aux champs indispensables. Appliquée aux fiches d'écran (86-2,
  86-3, 86-4b, 86-5b) par leur prochaine passe.
- **C-0-23** (orchestrateur, reprise) — Choix des fiches reportés ici : **C-1-17** (proposition des codes et règle du
  code d'activité en 86-1b), **C-1-18** (aucune activité effacée entre 86-1a et 86-1b), **C-1-19** (dérogation de
  86-1a au décompte par module métier : deux temps strictement séparés, revue de code complète par temps ; signal
  de découpage déclaré en P2 de 86-1a, sans sortie de story, C-0-18) ; **C-5b-14 à C-5b-17** et **Q-5b-5** (le 399 reste en méthode
  simple, à confirmer § 11.5), **Q-5b-6** ; le **signal de découpage de 86-3** (P2, P3) est tranché par C-0-18 sans
  découpage, et déclaré au Project Lead. Les autres choix restent dans leurs fiches (section « Choix autonomes »).
  *(Annoté le 2026-12-17 : Q-5b-5 est établie et C-5b-14 amendé par la recherche du 17.12 — entrée « Établi par la
  recherche du 17.12 » en fin de registre.)*

- **C-0-24** (orchestrateur, écart entre fiches sur C-0-21) — **Un seul formateur de taux, celui de l'Epic 85** :
  côté écran, `formatVatRate(d, locale)` de 85-4b (C-4b-12 de l'Epic 85 : le « % » et l'espace insécable vivent dans
  la fonction ; les gabarits reçoivent `{ $rate }` déjà formaté, « % » compris) ; côté serveur (PDF, messages), le
  formateur de 85-4a (C-4a-23 de l'Epic 85). Les fiches de l'Epic 86 n'écrivent **ni** `tauxCourt` + « % », **ni** clé
  de catalogue portant le « % », **ni** fonction serveur nouvelle (`decimal_separator`) : elles appellent ces
  formateurs ; l'alignement des gabarits existants du sélecteur est fait par 85-4b (86-2 ne le refait pas). Une part
  d'activité (pourcentage du chiffre d'affaires) s'affiche par le même formateur. Si l'Epic 85 n'est pas dans la
  branche au développement, la fiche concernée le recontrôle à son étape 0.

- **C-0-25** (orchestrateur, écart entre 86-4a C-4a-8 et 86-4b P4) — Un avertissement de taux net relu sur l'écriture
  d'un **solde** porte `line` = la position de la **première ligne de la facture soldée** dont le code est celui du
  groupe (règle de 85-4a AC-6 appliquée à la facture soldée), au lieu de retirer `line` : l'écran nomme toujours une
  ligne, sans second libellé. 86-4a l'écrit à son AC-11 ; 86-4b recopie `line`.
- **C-0-26** (orchestrateur, reprise) — Choix des fiches reportés : C-1b-1 à C-1b-4 (C-1b-2 corrigé :
  `vat_rates::categories_in_tx`), C-2-17, C-2-18, Q-2-6 (C-2-19 retiré au profit de C-0-24), C-4a-1 à C-4a-8 (dont
  C-4a-2 : équivalence de méthode au rang article, règle de l'Epic 85 changée, transmise), C-5b-18 à C-5b-20 (à relire
  contre C-0-24), Q-5a2-1. Les signaux de découpage déclarés pendant la reprise (86-1a P2, 86-1b P1, 86-3 P2-P3,
  86-4a P2, 86-4b P1-P4, 86-5a1 P1-P3, 86-5a2 P2, 86-5b P3) sont tranchés par C-0-18 : aucune sortie, deux temps stricts.
  *(Annoté le 2026-12-17, reprise de l'Epic 85 : « C-2-19 retiré au profit de C-0-24 » n'est plus vrai — C-2-19 est
  rétabli à la validation P7 de 86-2, sur la forme livrée par 85-4b (C-0-27) ; voir la section « Reprise de l'Epic 85
  (2026-12-17) » ci-après. C-4a-2 est amendé : livré par 85-4a.)*

- **C-0-27** (décision du mainteneur du 2026-12-10, reprise par l'Epic 85, `epic-85-documents-codes.md`, commit
  `d496de432`) — **Amende C-0-21 et C-0-24.** Le formateur unique des taux à l'écran est `formatSwissRate(rate, locale)`
  (`frontend/src/lib/shared/utils/amount-format.ts`, déjà dans la release des Epics 81 à 83), et non un `formatVatRate`
  frontend ; au serveur et au PDF, `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) rend les mêmes chaînes
  (pour les messages d'erreur, révisé par C-0-30 : le nombre seul, le « % » au gabarit).
  Forme : sans zéro final, « 8,1 % » en français et « 8.1 % » en allemand (**espace ordinaire**), « 8.1% » en italien
  et en anglais ; **pas d'espace insécable**. Les fiches de l'Epic 86 écrites sous C-0-24 (nom `formatVatRate`, espace
  insécable U+00A0, substitution à l'impression du PDF) se relisent à l'étape 0 du développement contre cette règle :
  seul le nom du formateur et l'espace changent, le principe (un seul formateur, aucun « % » écrit ailleurs) tient.
  *(Annoté le 2026-12-17, reprise de l'Epic 85, coordinateur : au code livré par 85-4b, `formatSwissRate`
  (`amount-format.ts`) rend le **nombre seul** ; le « % » est dans le **gabarit de chaque locale** (`common-vat-rate`,
  « { $rate } % » en fr et de, « { $rate }% » en it et en), et un taux affiché seul passe par `libelleTaux`. Au serveur,
  `format_vat_rate` rend la chaîne avec « % ». Les fiches s'alignent sur ce code ; « aucun « % » écrit ailleurs » se lit
  « hors des gabarits `common-vat-rate*` et de `format_vat_rate` ».)* *(Révisé par C-0-30, 2026-12-21 : le « % » est
  au gabarit avec une espace dans les quatre langues (#2053), et le refus `VAT_NET_RATE_TECHNICAL_MISMATCH` n'emploie
  plus `format_vat_rate`.)*

- **C-0-28** (orchestrateur) — Choix des fiches reportés après la reprise : C-2-20 ; C-4a-9 (amendé par C-0-25) ;
  C-5b-21 (amendé), C-5b-22 (retiré), C-5b-23 (récrit), C-5b-24 (neuf : un gabarit dont le taux peut manquer reçoit le taux déjà composé), Q-5b-7 (amendé) — tous à la règle C-0-27 ; C-9-9 à C-9-12 (C-9-12 : le manuel garde `8,1~\%` en LaTeX, C-0-27 vise
  la chaîne rendue par le formateur), Q-9-4 (« oui » : les limites sans epic receveur s'ouvrent en issue).

- **C-0-29** (coordination, 2026-12-10, point E86-24) — **Renommage seul, sans passe de plus** : le formateur frontend des
  taux est `formatSwissRate(rate, locale)` de la release (`a7f177a2f`, `frontend/src/lib/shared/utils/amount-format.ts`),
  non `formatVatRate`. Les mentions normatives de 86-2, 86-3 et 86-4b sont renommées (hors Change Log, qui garde
  l'historique, et hors des renvois à l'actuel `formatVatRate` de `products/product-helpers.ts:43`, fonction réelle que
  85-4b retire).
- **C-0-30** (coordination, 2026-12-21, reprise de l'Epic 85 repris, `4e099248c`/`778f9197f`) — **Forme du taux dans le
  refus `VAT_NET_RATE_TECHNICAL_MISMATCH`** : celle de 86-1b (`format_vat_rate`, `taux_d_un_message` et
  `locale_des_messages` rétablis par `778f9197f`) est gardée ; le texte affiché est le même que sous la forme de 85-9 M1.
  L'unification de la forme du taux dans les messages d'erreur est renvoyée à une issue P4 (proposée dans
  `issues-a-ouvrir.md`).
  **Révisé le 2026-12-21 (décision du coordinateur)** : la forme s'aligne sur 85-9 — le « % » est au gabarit, précédé
  d'une espace dans les quatre langues (#2053), et le code n'écrit que le nombre (`taux_d_un_message` par `taux_court`,
  séparateur de la langue) ; la forme de 86-1b est abandonnée, l'issue P4 n'est plus proposée. Les gabarits de 86-2
  (`vat-codes-select-option-activity`, `vat-activities-refusal-net-rate-technical-mismatch`) prennent l'espace en
  italien et en anglais. Texte affiché inchangé en français et en allemand ; vérifié par
  `errors::tests::message_du_taux_technique_dans_les_quatre_langues`.

## Questions produit

- **Q-0-1** (kickoff) — Les **codes d'activité** au formulaire et sur la facture : le taux légal affiché vient de la
  catégorie du code (conception § 1.1), non de l'article. Une même activité qui vend à deux taux légaux a deux codes
  (même activité, deux catégories). *Réponse retenue en attendant* : oui, comme ci-dessus (C-0-9).
- **Q-0-2** (kickoff) — Les **diminutions de la contre-prestation en TDFN** (avoir, escompte, perte) : codées avec le
  code d'activité de la vente, au débit (règle du 2026-12-06 : une diminution hérite du code qu'elle diminue) ; elles
  réduisent le chiffre de l'activité. Leur report au chiffre 235 en TDFN depuis 2025 est **à confirmer**
  (`droit-tva.md` § 11.5) : constante nommée de 86-5a. *Réponse retenue en attendant* : comptées au 235 et déduites
  du chiffre de l'activité, comme en méthode effective.
- **Q-0-3** (kickoff) — La **période et le chiffre des corrections de transition** (effective → TDFN : reprise de
  l'impôt préalable sur la valeur résiduelle, art. 79 al. 3 OTVA ; TDFN → effective : dégrèvement ultérieur, art. 81
  al. 4-5) : *réponse retenue en attendant* — reprise datée du dernier jour de la dernière période en effective,
  codée en correction (chiffre 415) ; dégrèvement daté de la première période en effective, codé `DEGR` (410) ;
  constantes nommées de 86-8, à confirmer.

## Reprise de l'Epic 85 (2026-12-17)

Choix et questions créés, amendés, rétablis ou retirés pendant les passes de reprise du 2026-12-17 (branche reprise de
l'Epic 85, tête `4e93e7a1a`, fusion de `8a8c82df6`) et les passes ciblées qui les ont suivies, reportés par le
coordinateur depuis les Change Logs des fiches (rapports sous `kesh-gate-logs/epic-tva/epic-86/done/`). Une ligne
par entrée : fiche, sens, renvoi. Aucune entrée passée n'est réécrite ; celles que la reprise rend fausses sont
annotées à leur place (C-0-26 ci-dessus). Décomptes des passes : `REPRISE-journal.md` et sprint-status.

### Choix

- **C-2-19** (86-2, **rétabli** à la validation P7) — Écriture des taux : nombre par `formatSwissRate`, « % » par le
  gabarit de la locale (espace ordinaire, aucune insécable), taux seul par `libelleTaux` ; remplace son retrait en P4
  au profit de C-0-24 (caduc). Renvoi : 86-2 § C-2-19, C-0-27.
- **C-2-21** (86-2, neuf, P7) — Charte d'interface relue : règles exercées (TE5, TE6, BO1, BO2, BO4, BO7, ME5, FO2, FO4,
  TA1, TA2, TA5, TA7, VO2) et écarts déclarés (confirmation de désactivation : Q-2-9 ; `EmptyState`). Renvoi : 86-2
  § C-2-21.
  *(Annoté le 2026-12-17 : ME5 conforme et VO2 de l'avis sans objet depuis la décision du mainteneur sur Q-2-9 ; écart `ConfirmDialog` (absent de la branche, confirmations sur `Dialog`) — entrée « Décisions du mainteneur sur Q-3-7 et Q-2-9 (charte) ».)*
- **C-3-24** (86-3, **récrit**, P9) — Écriture des taux et des parts sur la forme livrée par 85-4b (nombre + gabarit de
  locale, aucune insécable, inventaire clos des clés à taux), non plus `tauxCourt` + espace insécable. Renvoi : 86-3
  § C-3-24, C-0-27.
- **C-3-27** (86-3, neuf, P9) — Charte d'interface : règles exercées par le panneau des parts (AC8, TA1, TA2, TA6, TA7,
  TA12, FO8, CO2) ; écarts laissés : VO7 (Q-3-7), FO8 (`SelectField` à créer), ME4 (`Notice` à créer). Renvoi : 86-3
  § C-3-27.
  *(Annoté le 2026-12-17 : VO7 conforme depuis la décision du mainteneur sur Q-3-7 — entrée « Décisions du mainteneur sur Q-3-7 et Q-2-9 (charte) ».)*
- **C-3-28** (86-3, neuf, P9) — Les sites qui jettent les avertissements de `controler_tva_in_tx` (pré-passe des
  documents, décision de diminution) lisent aussi les taux nets, sans effet : aucune exclusion ajoutée. Renvoi : 86-3
  § C-3-28.
- **C-3-29** (86-3, neuf, décision Q-3-1) — Liste close de la base des parts : codes d'activité et codes de vente au
  chiffre 220 (exportations, prestations exonérées dont le lieu est en Suisse) ; hors base : 221 (lieu à l'étranger),
  225 (transferts en procédure de déclaration, Q-3-9), 230 (exclues, art. 21 LTVA), 205 (option, interdite en TDFN,
  art. 77 al. 2 OTVA), 235 (diminutions), 280 et 900/910 (non-contre-prestations, art. 18 al. 2 LTVA) ; lue par le genre
  et le chiffre du code, jamais par son nom. Renvoi : 86-3 § C-3-29.
  *(Annoté le 2026-12-17 : 225 entre dans la base — décision du décideur TVA sur Q-3-9 ; 221 et 900/910 confirmés hors
  base.)*
  *(Annoté le 2026-12-19 : le motif « interdite en TDFN, art. 77 al. 2 OTVA » est de nouveau retenu — entrée « Art. 77
  al. 2 OTVA : l'option interdite en TDFN — établi par la recherche », section 86-4c ; il remplace la décision sur
  Q-4c-1 qui l'avait écarté. L'exclusion du 205 de la base reste.)*
- **C-3-30** (86-3, neuf, décision Q-3-1) — Le numérateur d'une activité ne compte que ses lignes de code d'activité :
  une exportation (chiffre 220) grossit le total sans être rattachée à une activité ; un dépassement régulier peut
  échapper à un exportateur, et une caducité pourrait lui être annoncée à tort, d'où la garde de C-3-32 ; limite écrite
  au manuel (AC-16). Question au décideur TVA : Q-3-8. Renvoi : 86-3 § C-3-30.
  *(Annoté le 2026-12-17 : remplacé par la décision Q-3-8 — une exportation rattachée à son activité (champ facultatif
  de la ligne, 86-3b) compte à son numérateur ; non rattachée, elle reste au total, à la ligne « non ventilées » et au
  majorant.)*
- **C-3-31** (86-3, neuf, décision Q-3-1) — Codes d'avertissement gardés (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`,
  `VAT_NET_RATE_LAPSED`), sens resserré à trois années civiles consécutives closes ; réponse de `…/shares` changée
  (`years[]`, `activities[].shares[]`, `firstYear`, `lastYear`, `lapsedFrom` / `rateRequiredFrom`) ; route non encore
  livrée, aucun client n'en dépend. Renvoi : 86-3 § C-3-31.
- **C-3-32** (86-3, neuf, P11, récrit P12 et P13) — Deux gardes de prudence sur la caducité (art. 86 al. 3 et 4 OTVA) :
  (a) la caducité se juge sur la **somme des activités de même taux net** (valeur de l'année `Y`) ; (b) **garde par
  majorant** : la somme de (a), augmentée du chiffre exonéré positif de l'année (borné à 0 par le bas) et du chiffre des
  activités sans taux de l'année `Y` (taux inconnu), doit rester sous le seuil chaque année de la chaîne. Pas de
  `TauxCaduc` sinon ; l'avertissement n'est tu que là où la caducité n'est pas certaine. Le `DepassementRegulier` n'est
  pas gardé de même (Q-3-10). Réversible : oui. Renvoi : 86-3 § C-3-32, règle 6, AC-16.
  *(Annoté le 2026-12-17 : garde gardée (Q-3-10) ; le majorant compte le chiffre exonéré **non ventilé** et le chiffre
  225, chacun borné à 0 par le bas, au lieu de tout le chiffre exonéré.)*
- **C-4a-2** (86-4a, **amendé**) — L'équivalence au rang « article » est livrée par 85-4a elle-même (AC-9) ; le texte
  d'origine est historique. Renvoi : 86-4a § C-4a-2.
- **C-4a-10** (86-4a, neuf) — Pas de `ventiler_tva_comprise` : une variante de l'assembleur de 85-4a ; base = net + TVA
  de la part, tirée de `par_code[]` du pied. Renvoi : 86-4a § C-4a-10, AC-5.
- **C-4a-11** (86-4a, neuf) — SANSIP en TDFN : non proposé (`offert_a_la_methode`), admis s'il est choisi, refus d'une
  TVA saisie sous ce code conservé. Renvoi : 86-4a § C-4a-11, AC-17.
- **C-4a-12** (86-4a, neuf) — Étape 0 de la décision de diminution : fonction pure en tête de `ETAPES`, lisant la forme
  de la vente (`forme_de_la_vente`) ; variantes de `Suite` et `DecisionDiminution` pour le cas (c). Renvoi : 86-4a
  § C-4a-12, C-4a-6.
- **C-4a-13** (86-4a, neuf, P8) — Cas (c) à une date non assujettie : repli sans avertissement ; `sale_method_differs`
  seulement en date effective, `received` en reçu. Renvoi : 86-4a § C-4a-13, AC-13, AC-15.
- **C-4b-9** (86-4b, neuf, PP6, amendé P7) — La case « autoliquidation par le preneur » (85-6b2) ne change pas en année
  au taux net : affichée et cochable, l'avis n'en parle pas ; question au décideur TVA. Renvoi : 86-4b § C-4b-9.
- **C-4b-10** (86-4b, neuf, PP6) — L'aide des natures du dialogue de solde suit la phrase « Aucune ligne de TVA »
  (même booléen). Renvoi : 86-4b § C-4b-10, AC-3.
- **C-5b-21 à C-5b-24** (86-5b, reportés par C-0-28, **amendés** à la validation P9) — `format_rate` n'existe plus ; le
  PDF passe par `taux_du_pdf` (release), second formateur que la story remplace par `format_vat_rate` (langue par
  `langue_taux`) ; C-5b-22 reste retiré. Renvoi : 86-5b § Q-5b-7 (amendement P9), C-5b-21 à C-5b-24.
- **C-9-6** (86-9, **amendé**, PP4) — `format_rate` n'existe plus au relevé du 2026-12-17 ; les points de format hors de
  l'epic restent listés (E1), un défaut de format dans une clé de l'Epic 86 se corrige à 86-9. D-5 et D-6 (dépendances de
  86-9) récrits au même relevé. Renvoi : 86-9 § C-9-6, Change Log PP4.
- **C-9-9 à C-9-12** (86-9) — déjà reportés par C-0-28 ; C-9-12 (`8,1~\%` au manuel) fonde désormais l'AC-30 de 86-5a1
  (P5 de reprise, LOW 7). Renvoi : 86-9 § C-9-12, 86-5a1 AC-30.

### Questions produit

- **Q-1b-1** (86-1b, neuve, P4) — `activityId` absent d'un `PUT /vat-codes/{id}` : valeur enregistrée gardée, `null`
  retire l'activité, un nombre la pose ; au `POST`, absent vaut `null` (règle de l'Epic 85, C-6b1-3, pour
  `reverseCharge`). Confirmée au code en P5. Renvoi : 86-1b § Q-1b-1, AC-3 ; 86-1a AC-11, C-1-18.
- **Q-2-6** (86-2) — Règle d'interface du 10.12 : l'activité n'est pas une fiche à historique ; le dialogue des codes TVA
  reste un dialogue (conversion tracée par une issue, C-2-18). Reportée avec C-0-26, relue à la P7. Renvoi : 86-2 § Q-2-6.
- **Q-2-7** (86-2, neuve, P7) — Le bouton qui ferme le panneau de proposition s'appelle *Annuler* (charte BO1, VO2),
  avant *Créer les codes cochés*. Renvoi : 86-2 § Q-2-7.
- **Q-2-8** (86-2, neuve, P7) — Les libellés en lecture seule d'un code (`VatCodeLabel`) nomment l'activité, par le même
  résolveur que le sélecteur ; deux lecteurs directs restent sans activité. Renvoi : 86-2 § Q-2-8.
- **Q-2-9** (86-2, neuve, P7) — **Au mainteneur** : la confirmation de désactivation d'une activité (geste réversible,
  charte ME5) est gardée parce qu'elle porte l'information que les codes de l'activité restent actifs ; si elle est
  refusée, la phrase devient une notification d'information après le geste (`notifyInfo`). Renvoi : 86-2 § Q-2-9, AC-4,
  C-2-12, Q-2-3.
  *(Annoté le 2026-12-17 : tranchée par le mainteneur — confirmation retenue ; entrée « Décisions du mainteneur sur Q-3-7 et Q-2-9 (charte) ».)*
- **Q-3-1, Q-3-3, Q-3-5** (86-3, **au décideur TVA**, rappelées à la reprise) — Base des 10 % = somme des lignes
  d'activité seules (Q-3-1) ; « trois périodes » = trois années civiles (Q-3-3) ; ni avertissement des 10 % ni caducité
  au taux forfaitaire (Q-3-5, C-0-13). Renvoi : 86-3 § Q-3-1, Q-3-3, Q-3-5.
  *(Annoté le 2026-12-17 : **tranchées** par le décideur TVA — la réponse provisoire de Q-3-1 « activités seules » est
  **fausse** (les exportations et prestations exonérées dont le lieu est en Suisse entrent dans la base) ; Q-3-3
  confirmée ; Q-3-5 : non. Voir l'entrée datée « Décision du décideur TVA sur Q-3-1 ».)*
- **Q-3-7** (86-3, neuve, P9) — **Dérogation VO7 au mainteneur** : le texte de `VAT_NET_RATE_MISSING` nomme
  *Paramètres → TVA → Activités* sans lien (une notification n'en porte pas ; NA4). **Repli** si refusée : « demandez à
  l'administrateur de saisir le taux net de l'activité », sans chemin. Renvoi : 86-3 § Q-3-7, AC-13, AC-14, C-3-27.
  *(Annoté le 2026-12-17 : « sans lien » périmé — voir l'entrée « proposition de l'utilisateur » ci-dessous, qui remplace cette dérogation par un repli de charte provisoire.)*
  *(Annoté le 2026-12-17 : tranchée par le mainteneur — entrée « Décisions du mainteneur sur Q-3-7 et Q-2-9 (charte) ».)*
- **Q-3-8** (86-3, neuve, **au décideur TVA**) — Une exportation entre-t-elle aussi au chiffre de son activité
  (numérateur), et non seulement au total ? *Réponse retenue* : non (C-3-30 ; le modèle ne le permet pas sans colonne
  neuve). Recommandation : confirmer, ou décider qu'un code exonéré puisse porter une activité (epic de suite). Renvoi :
  86-3 § Q-3-8.
  *(Annoté le 2026-12-17 : **tranchée — oui** ; champ facultatif sur la ligne, story 86-3b.)*
- **Q-3-9** (86-3, neuve, **au décideur TVA**) — Les transferts en procédure de déclaration (chiffre 225, art. 38 LTVA)
  entrent-ils dans la base ? *Réponse retenue* : non (C-3-29). Recommandation : les compter (prestations imposables) ;
  le changement tient en un chiffre de la liste close. Renvoi : 86-3 § Q-3-9.
  *(Annoté le 2026-12-17 : **tranchée — oui**, le chiffre 225 entre dans la base.)*
- **Q-3-10** (86-3, neuve, P12, **au décideur TVA**) — L'addition des activités au même taux (art. 86 al. 3 OTVA) doit-elle
  aussi jouer pour le dépassement régulier, et la garde « exportations » par majorant (C-3-32 (b)) est-elle voulue ?
  *Réponse retenue* : les gardes de C-3-32, rien de plus. Recommandation : confirmer ; si une exportation peut être
  rattachée à une activité (Q-3-8), la garde (b) tombe. Renvoi : 86-3 § Q-3-10.
  *(Annoté le 2026-12-17 : **tranchée** — garde gardée, avertissement seulement si la caducité est certaine ; « la garde
  (b) tombe » est périmé, le champ de Q-3-8 étant facultatif.)*
- **Q-4-5** (86-4a, **tranchée** à la reprise, **à confirmer par le décideur TVA**) — Acquisition en TDFN : écrite en
  charge au montant brut, rôle `base` avec son code d'acquisition, sans ligne de TVA ; l'impôt sur les acquisitions se
  calcule au formulaire au **taux légal**, sans déduction d'impôt préalable ; la TVA d'importation (ligne de TVA seule)
  s'écrit en charge non codée, hors formulaire. `droit-tva.md` § 11 à compléter. Renvoi : 86-4a § Q-4-5 ; 86-3 Q-3-2 ;
  86-5a1 Q-5a-4.
- **Q-5a-1, Q-5a-2, Q-5a-4** (86-5a1, **au décideur TVA**, rappelées) — Montant du 415 en TDFN, liste des chiffres et
  numéro du chiffre par activité, impôt sur les acquisitions au taux légal (lié à Q-4-5). Renvoi : 86-5a1 § Q-5a-1,
  Q-5a-2, Q-5a-4 ; 86-5b Q-5b-5 (le 399 reste en méthode simple, à confirmer).
  *(Annoté le 2026-12-17 : Q-5a-4 décidée par le décideur TVA (entrée du même jour) ; Q-5a-1, Q-5a-2 et Q-5b-5
  établies par la recherche du 17.12 — entrée en fin de registre.)*
- **Q-5a-9** (86-5a1, neuve, P5) — L'avertissement `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (85-8a1) se pose en TDFN comme en
  effective, non bloquant, par le contrôle commun (`ALL` passe à treize). Renvoi : 86-5a1 § Q-5a-9, AC-4, AC-10, AC-29.
- **Q-5b-7** (86-5b, **amendée** à la validation P9) — Voir C-5b-21 à C-5b-24 ci-dessus. Renvoi : 86-5b § Q-5b-7.
- **Q-5b-8** (86-5b, neuve, P9) — L'écran *Décompte TVA* n'est pas mis en entier sur la charte (celle-ci attend l'entrée
  de la TVA) ; la story l'applique à ce qu'elle ajoute et déclare les écarts. Renvoi : 86-5b § Q-5b-8, « Écarts laissés
  à la charte d'interface ».

- **Q-3-7 et Q-2-9** (86-3 et 86-2, **proposition de l'utilisateur, en attente du mainteneur**, 2026-12-17) — Repli de charte provisoire,
  réversible, qui remplace les deux dérogations ci-dessus pour le développement. **Q-3-7 (VO7)** : le message du taux net
  manquant dit le problème et aide à le résoudre ; chemin du menu à noms cliquables là où l'écran le permet, chemin en texte
  dans une notification sans lien, phrase « demandez à l'administrateur de saisir le taux net de l'activité » pour le
  non-Administrateur. **Q-2-9 (ME5)** : confirmation pour les seuls gestes irréversibles ; la désactivation d'une activité
  n'a plus de fenêtre, et l'avis qui la suit porte un bouton « Annuler » qui rétablit l'activité (le toast de la branche porte
  une action, `notify.ts:115` ; helper neuf `notifySuccessWithAction`, dans le périmètre de 86-2). Retour arrière écrit
  dans chaque fiche si le mainteneur refuse. Renvoi : 86-3 § Q-3-7, AC-13, AC-14 ; 86-2 § Q-2-9, AC-4, C-2-12, C-2-21, M10.
  *(Annoté le 2026-12-17 : la proposition n'est plus en attente. Q-3-7 retenue avec la restriction « un rôle ne voit pas ce qu'il ne peut faire » ; Q-2-9 refusée — la désactivation garde sa fenêtre de confirmation, l'avis n'a plus de bouton, `notifySuccessWithAction` retiré. Voir l'entrée « Décisions du mainteneur sur Q-3-7 et Q-2-9 (charte) ».)*

## Décision du décideur TVA sur Q-3-1 (option (b) resserrée) — 2026-12-17

- **Décision du décideur TVA sur Q-3-1 (option (b) resserrée)** (2026-12-17 ; droit en vigueur dès le 1.1.2025) —
  intégrée à 86-3 (section de la décision, AC-9 à AC-12, AC-15 à AC-19, Q-3-1, Q-3-3, Q-3-4, Q-3-5, C-3-29 à C-3-31,
  Q-3-8, Q-3-9) et au fichier d'epic (principe 4, avertissements, route, constantes, contrat, notes de version,
  décisions). Six points :
  1. le taux de la dette fiscale nette reste un **réglage manuel** par activité et par année, d'après l'autorisation de
     l'AFC ; Kesh n'ajoute ni ne retire jamais un taux de lui-même, n'applique jamais d'office un second taux ni une
     caducité ;
  2. **un tableau des parts par activité sur trois années civiles**, pour information, sans alerte ; base : chiffre
     d'affaires des prestations imposables, **exportations et prestations exonérées dont le lieu est en Suisse
     comprises**, prestations **exclues** (art. 21 LTVA) **non comprises**, TVA comprise — le contraire de la réponse
     provisoire « activités seules », qui se corrige ;
  3. **un avertissement dans deux cas seulement** : (a) **caducité** — trois années civiles consécutives sous 10 % pour
     une activité qui a un taux propre (art. 86 al. 4 OTVA) : « vous devez l'annoncer à l'AFC » ; (b) **dépassement
     régulier** — trois années consécutives au-dessus de 10 % pour une activité sans taux propre : « vous devez demander
     ce taux dans votre décompte dès le 1.1.N+1 ». Rien quand le seuil n'est franchi qu'une ou deux années ; jamais
     « vous avez le droit » ;
  4. **plus de limite à deux taux, plus de règle des 50 %** (art. 85, 87, 89 OTVA abrogés depuis 2025) : aucune logique
     de « second taux » plafonné ;
  5. Q-3-3 confirmée (années civiles) ; Q-3-5 : non (la règle lue est celle de la TDFN, pas du taux forfaitaire) ;
  6. `SEUIL_PART_ACTIVITE_PCT` et `PERIODES_AVANT_CADUCITE` (`kesh_vat::droit`, 86-1a) restent et ne sont plus « à
     confirmer » (86-1a les retire du registre des constantes à confirmer dans son temps 2).
  **Sources** : LTVA art. 21, 34, 37 al. 2 à 4 ; OTVA art. 77 al. 1 et 2, 84, 86 al. 1 à 4, 88 (état au 1.1.2025,
  fedlex) ; page de l'AFC « Taux de la dette fiscale nette à partir du 1er janvier 2025 » ; Info TVA 12, ch. 1.3.1,
  15.1, 15.3, 15.4, 15.6 (lue en allemand) ; recherche `recherche-q-3-1.md` du dossier de l'epic (hors dépôt).
  **Mise en œuvre retenue par 86-3** : codes d'avertissement gardés, sens resserré (C-3-31) ; base = codes d'activité +
  codes de vente au chiffre 220, liste close des chiffres exclus (C-3-29) ; chaîne de trois années **closes**, l'année
  en cours jamais comptée (C-3-6) ; forme de `…/shares` changée (`years[]`, `activities[].shares[]`, `firstYear`,
  `lastYear`, `lapsedFrom` / `rateRequiredFrom`). Questions neuves au décideur : Q-3-8 (exportation au chiffre de son
  activité ?), Q-3-9 (chiffre 225 dans la base ?). **Entrées passées devenues fausses, annotées sans réécriture** :
  C-0-8 (« part de l'année »), Q-3-1 provisoire (« activités seules »), et dans 86-3 l'ancienne règle « une année
  au-delà du seuil » (Change Log). Aucune entrée du registre ne portait de règle des deux taux ni des 50 % (grep
  `deux taux`, `second taux`, `50 %` avant cette entrée : une seule occurrence, « deux taux légaux » de Q-0-1, sans
  rapport — une activité qui vend à deux taux légaux a deux codes). Fiches à aligner (sans modification par
  cette intégration) : 86-1a, 86-2, 86-5b, 86-6 (moved), 86-7 (moved), 86-9 — liste au rapport de l'intégration.
  *(Annoté le 2026-12-17, validation P11 à P13 de 86-3 : la caducité (point 3 (a)) se juge sur la **somme des activités de
  même taux net** (art. 86 al. 3 OTVA), non sur une activité seule, avec une garde par majorant (exportations et
  activités sans taux ; C-3-32) ; questions neuves au décideur TVA : Q-3-8, Q-3-9, Q-3-10.)*

## Décisions du mainteneur sur Q-3-7 et Q-2-9 (charte) — 2026-12-17

- **Décisions du mainteneur sur Q-3-7 et Q-2-9 (charte)** (2026-12-17) — intégrées à 86-2 et à 86-3.
  - **Q-3-7 (VO7)** : l'avis de l'utilisateur est retenu, avec la restriction **« un rôle ne voit pas ce qu'il ne peut
    faire »**. L'Administrateur voit le chemin *Paramètres → TVA → Activités* à noms de menu **cliquables** là où l'écran
    porte des liens (liste de l'assistant) ; les autres rôles voient « Demandez à l'administrateur de saisir le taux net
    de l'activité », sans lien ; la notification, sans lien, reprend la phrase qui convient au rôle (chemin en texte pour
    l'Administrateur, « Demandez… » pour les autres). 86-3 le disait déjà (AC-13, AC-14, AC-17, C-3-27) : seuls Q-3-7, le
    statut de la règle et le Change Log changent ; fiche `ready-for-dev`.
  - **Q-2-9 (ME5)** : **la confirmation est retenue** pour la désactivation d'une activité — le geste change le calcul des
    décomptes à venir et entre dans le « coûteux » de ME5. 86-2 : fenêtre de confirmation (titre en question, corps qui dit
    que les codes restent actifs et que les décomptes à venir changent, *Annuler* puis *Désactiver*, trois clés neuves en
    quatre locales, Vitest, E2E, M10 récrite) ; avis qui suit = `notifySuccess` (`vat-activities-deactivated`) ; retirés :
    le bouton d'avis *Réactiver*, `vat-activities-deactivated-reactivate`, `vat-activities-undo-refused`, le helper
    `notifySuccessWithAction` et son test (`notify.ts` hors du périmètre de 86-2), l'étape (4 bis) de l'E2E. Aucune autre
    fiche de l'epic n'employait le helper. Fiche `drafted` (une passe suivra).
  - **Annuler / Rétablir** : chantier propre du mainteneur, hors de l'Epic 86.
  **Entrées annotées sans réécriture** : C-2-21, C-3-27, Q-2-9 (P7), Q-3-7 (P9), « Q-3-7 et Q-2-9 (proposition de
  l'utilisateur) ».

## Décision du décideur TVA : périodes déposées, avertir et non refuser — 2026-12-17

- **Décision du décideur TVA : périodes déposées, avertir et non refuser** (2026-12-17 ; plan des périodes déposées
  arrêté par le décideur TVA et transmis au mainteneur le même jour, hors dépôt : `mails/2026-12-17-plan-periodes-deposees.md`
  du dossier des journaux). **Pour un epic de suite, après la release** : `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED` et
  `VAT_RATE_FROZEN` deviendront des avertissements informatifs, non bloquants ; les écarts d'une période déposée seront
  repris au rectificatif, au décompte suivant de la même année (option par défaut) ou à la concordance annuelle. Le
  décompte déposé reste un enregistrement protégé, séparé du grand livre (instantané et lignes gardés à part).
  **Pour l'Epic 86** :
  1. **aucune dépendance neuve** à ces refus ; les refus existants des Epics 84 et 88 restent tels quels jusqu'à l'epic
     de suite — l'Epic 86 ne les retire pas, ne les élargit pas, ne s'appuie sur eux pour aucune garantie neuve ;
  2. **un taux net modifié ou supprimé après un dépôt n'est jamais refusé pour ce motif** : le refus
     `409 VAT_NET_RATE_FROZEN` prévu par 86-5a2 n'est pas posé ; il devient l'avertissement
     **`VAT_NET_RATE_CHANGED_AFTER_FILING`** (nom inscrit aux noms partagés du fichier d'epic) — rendu dans les
     `warnings` du `PUT …/net-rates/{year}` (`params` `{ year, vatReturnId, periodStart, periodEnd }`), retenu à
     l'audit `vat_net_rate.set` et, pour une suppression (réponse `204` inchangée, C-5a2-5), `vat_net_rate.deleted` ;
     lecture simple des décomptes déposés de l'année, sans verrou (C-5a2-6) ; le taux s'écrit, le décompte déposé n'est
     pas recalculé ; à l'écran des activités, l'avis passe par l'étape d'information du panneau du taux (86-2 AC-7,
     86-5a2 AC-14).
  **Classement des sites** (fiches `86-*.md`, `moved` et `split` compris, et fichier d'epic) : (a) refus neuf posé par
  l'epic — `VAT_NET_RATE_FROZEN` seul (86-5a2 et ses renvois dans 86-1a, 86-1b, 86-2, 86-3, 86-5a, 86-5a1, 86-9, ex-86-6,
  ex-86-7, fichier d'epic) : converti, sauf 86-1a, en développement, dont les sites sont relevés pour l'étape 0 ;
  (b) refus existants traversés (`VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN` dans 86-4a, 86-5a1, 86-5a2,
  86-5b, ex-86-6, ex-86-7, ex-86-8, fichier d'epic) : gardés, chacun dit futur avertissement ; (c) garanties neuves
  qui dépendaient d'un refus — la classe 5 de 86-5a2 (« aucun chemin d'écriture d'un taux net n'échappe au gel ») et
  la phrase de ex-86-7 (« le taux net reste figé ») : récrites sans le refus ; l'AC-20 de 86-4a précise que ce qu'elle
  garantit est le passage par `create_in_tx`, non le refus.
  **Fiches touchées** : 86-1b, 86-2, 86-3, 86-4a, 86-5a1, 86-5a2, 86-5b, 86-9 (`drafted`) ; 86-5a (`split`), ex-86-6,
  ex-86-7, ex-86-8 (`moved`) : annotées, statut gardé. **Entrées annotées sans réécriture** : C-0-18 (ci-dessus) ;
  dans 86-5a2, C-5a-14 et C-5a-15 ; dans 86-5a1, C-5a-13.

## Décisions du décideur TVA sur Q-3-8, Q-3-9, Q-3-10 et les points confirmés — 2026-12-17

- **Décisions du décideur TVA sur Q-3-8, Q-3-9, Q-3-10 et les points confirmés** (2026-12-17 ; toutes les
  recommandations des fiches acceptées) :
  1. **Q-3-8 : oui** — une exportation compte à la part de son activité. Un champ « activité » **facultatif** sur les
     lignes d'exportation (vente au chiffre 220, code exonéré sans activité). Tant qu'il n'est pas renseigné, le tableau
     des parts montre une ligne « exportations non ventilées par activité : X CHF », et la garde par majorant les
     compte. Si le champ fait sortir une story de sa taille, une story à part dans l'epic plutôt qu'un report.
  2. **Q-3-9 : oui** — le chiffre 225 entre dans la base des parts.
  3. **Q-3-10** — la garde par majorant est gardée ; l'avertissement ne paraît que si la caducité est certaine.
  4. **Confirmés** — activité nouvelle, hausse de plus de 25 %, passage à la TDFN hors calcul (rappel au manuel) ;
     221 et les non-contre-prestations hors base ; parts TVA comprise.

  **Intégration** :
  - **Story à part 86-3b** (`86-3b-activite-des-exportations.md`, statut `drafted`, **onzième story** ; à inscrire au
    `sprint-status.yaml` par l'orchestrateur) : colonne `journal_entry_lines.vat_activity_id` (seconde migration
    `20261218000002_journal_line_vat_activity.sql`, DDL seul, non breaking), `LineVat.activity_id`, saisie, geste
    « attributs de ligne », audit, sauvegarde (absence admise), emploi d'une activité (`VAT_ACTIVITY_IN_USE` étendu),
    refus `VAT_LINE_ACTIVITY_NOT_ALLOWED`, lecture par `lire_parts`, sélecteur à l'écran. Motif (86-3b C-3b-1) : 86-3
    tient déjà six modules sous dérogation ; le champ en ajoute six autres. **86-1a n'est pas touchée** (C-3b-2 :
    seconde migration plutôt que l'ajout à la sienne, 86-1a étant en revue ; alternative écrite dans 86-3b).
  - **86-3** (`drafted`) : calcul et affichage prêts pour une exportation rattachée — `NatureDeLigne`,
    `chiffre_exonere_non_ventile`, `chiffre_procedure_declaration`, majorant sur le non ventilé et le 225, champs
    `unallocatedExemptTurnover` et `notificationProcedureTurnover` de `years[]`, trois lignes de pied au panneau ; 225
    dans la base ; Q-3-8, Q-3-9, Q-3-10 tranchées ; C-3-4, C-3-29, C-3-30, C-3-32 annotés.
  - **Liste close de la base, recomptée** : **entrent** les lignes `base` des codes d'activité et des codes aux
    chiffres **220** (rattachées ou non) et **225** ; **n'entrent pas** **221**, **230**, **205**, **235**, **280**,
    **900**, **910** — sept chiffres exclus (huit avant la décision Q-3-9).
  - **Fichier d'epic** : taille (onze stories), type de release (deux migrations), principe 4, seconde migration aux
    noms partagés, refus, avertissement `VAT_NET_RATE_LAPSED`, route `…/shares`, tableau des stories (ligne 86-3b),
    ordre de développement, contrat de l'API, fichiers communs, notes de version, décisions.
  - **86-5b** (`drafted`) : D-9 (forme de `years[]`) ; aucun AC ne change. **86-9** (`drafted`) : dix stories avant
    elle, manuel, API, deux migrations (notes de version, ordre, squash, recette de montée). **86-2** : relue, rien à
    changer (la phrase « une activité employée par un code ne se supprime pas » reste juste).
  **Entrées annotées sans réécriture** : C-0-2, C-0-5, C-0-18, C-3-29, C-3-30, C-3-32, Q-3-8, Q-3-9, Q-3-10.

## Vocabulaire : la méthode TDFN, jamais « au taux net » pour un document (décision du coordinateur) — 2026-12-17

Motif (vérification des taux légaux, A1 et A4) : en TDFN, on facture aux **taux légaux** ; le taux net ne sert qu'au
décompte (art. 37 LTVA). Le vocabulaire « vente, facture, année, branche au taux net » désignait la **méthode** et
pouvait faire croire qu'un document porte le taux net. **Décision** : un nom de méthode dit « TDFN » (identifiants
`Tdfn` / `tdfn` / `parTdfn`, prose « en TDFN ») ; « taux net » reste là où il s'agit du taux (`vat_net_rates`,
`valider_taux_net`, réglage par activité, `VAT_NET_RATE_*`, calcul du formulaire `base × taux net`, avertissements
`net-rate-missing` et `net-rate-method-mismatch`, colonne « Taux net » du formulaire). Aucun changement de
comportement ; seul le contrat **à écrire** de 86-4a change de valeur (`saleForm`).

| Ancien nom | Nouveau nom | Où |
|---|---|---|
| `ServiAuTauxNet` | `ServiParTdfn` | 86-3, 86-4a, 86-4b, 86-9, fichier d'epic |
| `assembler_vente_au_taux_net` | `assembler_vente_tdfn` | 86-4a |
| `RaisonNonServi::Received { au_taux_net }` | `RaisonNonServi::Received { tdfn }` | 86-4a, 86-9 |
| `Servi { au_taux_net }` (forme écartée) | `Servi { tdfn }` | 86-4a |
| `ReceivedNetRate` (alternative écartée) | `ReceivedTdfn` | 86-4a |
| `EcritureTva::AuTauxNet` | `EcritureTva::Tdfn` | 86-4a |
| `FormeEcritureAchat::AuTauxNet` | `FormeEcritureAchat::Tdfn` | 86-4a |
| `FormeVente::AuTauxNet` | `FormeVente::Tdfn` | 86-4a |
| `base_au_taux_net_per_line_egale_le_brut`, `base_au_taux_net_per_rate_lit_le_pied` | `base_tdfn_per_line_egale_le_brut`, `base_tdfn_per_rate_lit_le_pied` | 86-4a (tests 2, 3) |
| `saleForm: "net_rate"` (valeur d'API) | `saleForm: "tdfn"` | 86-4a, 86-4b, fichier d'epic (contrat de l'API) |
| `auTauxNet(status)` | `parTdfn(status)` | 86-3, 86-4b |
| `methodeAuTauxNet(method)` | `methodeTdfn(method)` | 86-3, 86-3b, 86-4b |
| `vat-settings/net-rate-method.ts` (et `.test.ts`) | `vat-settings/tdfn-method.ts` (et `.test.ts`) | 86-3, 86-4b |
| `invoices-write-off-help-net-rate`, `invoices-write-off-vat-note-net-rate` | `invoices-write-off-help-tdfn`, `invoices-write-off-vat-note-tdfn` | 86-4b |
| prose « au taux net » (méthode) : « année, vente, facture, branche, date… au taux net » | « … en TDFN » ; « méthode, forme, variante, règle « … » au taux net » → « … TDFN » ; « en année au taux net » → « en année TDFN » | 86-3, 86-3b, 86-4, 86-4a, 86-4b, 86-9, fichier d'epic |
| prose « hors (du) taux net » (méthode) | « hors TDFN » (une fois « hors de la branche TDFN ») | 86-3b, 86-4a, 86-4b, 86-5b |

Ajouts : encadré en tête de 86-4a et 86-4b ; 86-4a test 28 et mutation 28 (le `vat_rate` d'une ligne en TDFN ne
prend jamais le taux net) ; 86-2 test A4 et mutation M11 (le sélecteur montre le taux légal 8,1, jamais le taux net
6,2). Non modifiées : 86-1a (en développement), les Change Logs et les entrées passées de ce registre. Le code de la
branche porte encore les anciens noms dans trois commentaires (`vat_lines_documents.rs:135`, `:159`,
`purchase.rs:240`), que 86-4a récrit en développement.

## Décision de l'orchestrateur : deux migrations (86-1a `20261218000001`, 86-3b `20261218000002`) — 2026-12-17

- L'écart à C-0-2 (« une seule migration ») est **accepté**.
- Motif : modifier la migration de 86-1a, en revue, rouvrirait sa boucle sur du code de production (86-3b C-3b-2).
- 86-1a n'est pas touchée pour cela.
- Le champ « activité » sur les lignes de **document** est renvoyé à un epic de suite, en issue proposée.
- C-0-2 est annotée, sans réécriture.

## Décision du décideur TVA sur Q-5a-4 (2026-12-17)
- **Q-5a-4 (86-5a1) = Q-4-5 (86-4a), décision du décideur TVA** : en TDFN, les acquisitions supportent l'impôt au taux
  légal à la date, déclaré au formulaire, **sans déduction** (charge au brut ; art. 45 et 37 LTVA, Info TVA 12). La
  réponse provisoire de 86-5a1 devient définitive ; les deux fiches renvoient à cette entrée.
- Restent provisoires, en attente de la recherche sur le formulaire officiel et eCH-0217 (`recherche-formulaire-tdfn.md`
  hors dépôt) puis du décideur TVA : Q-5a-1 (le 415 en TDFN), Q-5a-2 / Q-5b-5 (liste des chiffres TDFN, total 399).
  *(Annoté le 2026-12-17 : la recherche est faite ; ce qu'elle établit est à l'entrée suivante.)*

## Établi par la recherche du 17.12 (formulaire TDFN, eCH-0217 v2.0.0) — 2026-12-17

Recherche documentaire du 2026-12-17 (`recherche-formulaire-tdfn.md`, hors dépôt), sources officielles seules :
**S1** — AFC, « Prototype de décompte TVA en ligne – Méthode des taux de la dette fiscale nette » (spécimen du
formulaire du portail, `mwst-form-abr-muster-sss-fr.pdf`, lien « Modèle » de la page AFC *Formulaires TVA* ; lu sur
rendu), et sa version allemande (**S1-de**) ; **S2** — spécimen de la méthode effective
(`mwst-form-abr-muster-effektiv-fr.pdf`) ; **S3** — eCH-0217 « Spécification e-TVA » v2.0.0 (publiée le 2025-09-08) ;
**S4** — XSD `eCH-0217-2-0-0.xsd` (lu directement) ; **S5** — page AFC « Méthode des taux de la dette fiscale nette
2025 ». Le formulaire papier n'existe plus pour les périodes dès 2025 : le formulaire de référence est le formulaire
en ligne, dont S1 est le spécimen. Les entrées provisoires ci-dessus (C-0-23, Q-5a-1 / Q-5a-2 / Q-5a-4 rappelées,
décision sur Q-5a-4) sont annotées, non récrites.

- **Q-5a-2 — Liste des chiffres TDFN** — **établi** (S1, trois pages ; S1-de). Le formulaire porte exactement 200,
  205, 220, 221, 225, 230, 235, 280, 289, 299, **323**, 379, **383**, **399**, **415**, 479, 500, 510, 900, 910. Une
  **seule** ligne 323 (« Prestations » : somme des chiffres d'affaires bruts de toutes les activités, impôt, taux
  moyen) ; le détail par activité se saisit dans l'écran « Calcul » du portail — interne chez Kesh. **Absents**
  (établi) : 332/333 (deuxième taux du formulaire papier, ≤ 2024), 470/471 (imputations des formulaires 1050, 1055,
  1056, supprimées au 1.1.2025, S5), 400, 405, 410, 420 (méthode effective, S2, S3). Appliqué : 86-5a1
  `CHIFFRES_FORMULAIRE_SIMPLE` = chiffres de `figures` (quinze, 205 compris, confirmée, hors du registre),
  `CHIFFRE_PAR_ACTIVITE` = **323** (et non 322 : confirmée, hors du registre ; nom gardé), 323 et 383 portés par leurs
  listes, 379, 399, 479 calculés (C-5a-28) ; 86-5b C-5b-14 amendé (la cellule du chiffre affiche 323) ; 86-9 AC-15
  (registre à quatre constantes ; garde du second littéral portée sur 323).
- **Q-5a-1 — Le 415 en TDFN** — **établi** sur le numéro, la nature et l'effet (S1 ; S3 § 5.3.6, tableaux 9 et 25 ;
  S4) : un **montant d'impôt** (colonne « Impôt CHF »), non une base ; saisi avec un « − » dans le bloc « Crédit
  d'impôt » dont le total est 479 ; 500/510 = 399 − 479 : il **augmente** le montant à payer ; au XML,
  `inputTaxCorrections` ajouté au montant dû. La réponse provisoire (la ligne porte le montant de la correction)
  tient. **Libellé** : celui du formulaire (S1, fait foi pour l'affichage), « Corrections en cas de prise en charge
  dans le cadre de la procédure de déclaration (art. 38) » / « Korrekturen bei Übernahme im Meldeverfahren
  (Art. 38) » — non celui d'eCH-0217 (« corrections concernant des biens immobiliers, art. 82 al. 2 et 93 OTVA »,
  art. 93 abrogé au 1.1.2025 d'après le synoptique OTVA non officiel de l'AFC) ; même champ XML quelle que soit la
  cause. **Probable**, non établi : le montant se saisit positif au portail. **Non trouvé** : un autre chiffre pour les
  corrections d'autre cause en TDFN (Kesh les compte au 415, limite au manuel). Appliqué : 86-5a1 `taxDue` = 399
  (sans le 415), `inputTax` = 479 = −415, `payable = taxDue − inputTax` (AC-7 ; valeur du 500 inchangée) ; 86-5b
  libellés du 415 et du 479 en méthode simple ; 86-5a2 AC-15 (manuel, « à confirmer » retiré).
- **Q-5b-5 — Le total 399** — **établi** (S1, S1-de ; S3 § 6.2.5 et note 8) : « Total de l'impôt dû (ch. 323 à
  383) » existe en TDFN, même numéro qu'en effective ; **non transmis** dans le XML (« non représenté dans XSD ») ; le
  portail recalcule `payableTax` (S3 § 6.2.2). La ligne reste à l'écran et au PDF sous `vat-form-box-399`. Appliqué :
  86-5b Q-5b-5 ; et, conséquence, C-5b-3 amendé — le 479 est imprimé au formulaire TDFN (total du crédit d'impôt) :
  rendu en méthode simple sous « Total du crédit d'impôt ».
- **XML `simpleTaxRateMethod`** — **établi** (S3 § 5.3.6, tableau 15 ; S4) : `suppliesPerTaxRate` jusqu'à **100**
  entrées, une par activité, chacune `activityID` (5 caractères), `taxRate` (`percentType`, 2 décimales au plus),
  `turnover` brut ; `acquisitionTax` (taux légal, montant net) ; `inputTaxCorrections` (415) ; le XSD écrit `activityID`
  (D majuscule) et fait foi contre la spécification (`activityId`) ; aucun 205 (`opted` n'existe que dans
  `effectiveReportingMethodType`) ; identifiants techniques `T0001`–`T0010` (prestations 2024) et `T0011`–`T0020`
  (prestations 2023) pour les années antérieures déclarées dans une période dès le 1.1.2025. **Relu au code** de
  `kesh-vat` (tête `14210789f`) : conforme — `xml.rs:189` (`activityID`), `checks.rs:149-150` et `:326-340` (100
  lignes), `TaxRate` en centièmes (`amount.rs:91-135`), `checks.rs:28-51` (codes techniques égaux au tableau 15),
  `model.rs:218-227` (pas d'`opted`) ; **un écart** : `ActivityId::parse` (`model.rs:252-267`) n'admet que cinq
  chiffres ou `T` et quatre chiffres, plus étroit que le XSD (jeton de cinq caractères) — forme gardée, 86-5a1
  Q-5a-10 (aucun code à lettres attesté). Le XSD n'est pas versionné dans le dépôt (`vat_xml_xsd.rs`, répertoire
  local). Appliqué : 86-5a1 AC-20 (205 jamais écrit), AC-22 (f) 101 activités refusées, (g).
- **Limite non établie** — le numéro des lignes « anciens taux (jusqu'au 31.12.2023) », repliées au spécimen S1
  (322 pour les prestations, 382 pour les acquisitions : **probables**, par analogie avec la méthode effective et les
  extraits de recherche de PDF AFC 2024 devenus introuvables) : jamais posé comme constante ; écrit comme limite
  (86-5a1 notes de version, 86-5a2 AC-15, 86-5b AC-22 (6), 86-9 point 8) : Kesh compte les prestations aux codes
  techniques au chiffre 323 avec les autres activités, l'impôt sur les acquisitions au chiffre de sa date.
- **Hors de la liste appliquée** (relevé pour l'orchestrateur, aucune fiche modifiée pour cela) : la recherche
  établit aussi l'impôt sur les acquisitions en TDFN au **taux légal**, base nette, sans déduction (S3 § 5.3.6 ; OTVA
  art. 91 d'après le synoptique non officiel) — ce que la décision du décideur TVA sur Q-5a-4 a déjà tranché ; et le
  235 figure au formulaire TDFN, sans que le report d'une diminution d'activité y soit établi
  (`DIMINUTIONS_SIMPLE_AU_235` reste « à confirmer », Q-0-2).

## 86-1b, développement du temps 1 (2026-12-17) — choix reportés par l'orchestrateur
Commit de code `5717b39d0` (branche `story/86-1b-activites-taux-nets-routes`) ; détail au Dev Agent Record de la fiche.
- **C-1b-d1** — `equivalenceCandidates` liste aussi l'unique candidat (un seul candidat reste proposé, jamais retenu d'office).
- **C-1b-d2** — un candidat non valide en TDFN n'est pas proposé ; pas d'équivalence `flat_rate` vers un candidat déjà
  valide au forfait.
- **C-1b-d3** — `LABEL_MAX_LEN` (libellé d'activité) vit dans `kesh-core`, seule source.
- **C-1b-d4** — la règle rend sa variante ; `refus_de_regle` est la seule conversion en refus ; `regle_toleree` est pure.
- **C-1b-d5** — `docs/api-external.md` des codes TVA complété dès le temps 1.
- **C-1b-d6** — un `activityId` ≤ 0 est refusé (400).
- **C-1b-d7** — les e2e de la story préparent leurs données par SQL.
- À transmettre à 86-2 : le texte d'écran `vat-codes-frozen-reason` doit mentionner l'activité (le refus
  `VAT_CODE_IN_USE` dit désormais « ni d'activité »).

## C-1-7 confirmée (2026-12-17)
- **C-1-7 (`ActivityRequired`) — confirmée par l'orchestrateur : n'affecte pas la méthode effective** (vérifié au code,
  `crates/kesh-core/src/accounting/vat_codes.rs:446-458`, branche de 86-1b) : la règle ne refuse qu'un code **neuf**
  déclaré valide en TDFN ou au taux forfaitaire sans activité. Un code neuf part de `effective` seule à l'écran
  (`VatCodeDialog.svelte:129`), le jeu suisse s'installe sans `valider_code`, un code existant est toléré au `PUT`
  (C-1-11, C-1-16). L'entrée C-1-7 « à confirmer » se lit désormais ainsi ; aucune réponse provisoire appliquée.

## Q-4-2 (2026-12-18)
- **Q-4-2 (86-4a) — provisoire ; définitive à l'epic des transitions** de méthode (art. 79, 81 et 107 OTVA, qui a
  repris l'ex-86-8 ; ni l'Epic 86 ni l'Epic 87). Règle provisoire gardée telle qu'écrite : l'avoir ou le solde dont la
  vente est d'une autre méthode que sa date contre-passe la vente telle qu'écrite, sans code, avec
  `sale_method_differs`, et se reprend par le recodage. Question au décideur TVA et recherche ciblée : plan de l'epic
  TVA, section des transitions.

## 86-4c — choix et décisions de l'orchestrateur (2026-12-19)

Fiche `86-4c-ligne-taxee-sans-activite.md` (une ligne de vente imposable sans activité en TDFN ; serveur seul).

### Choix (lus dans la fiche)
- **C-4c-1** — Le refus est une variante `RefusDocumentTva::CodeWithoutActivity` dont le code d'API est celui du rang 4
  (`CodeRefusTva::NotValidForMethod.as_str()`, `VAT_CODE_NOT_VALID_FOR_METHOD`) : aucun code neuf, aucun champ sur
  `RefusTva` ni `CodeLu`.
- **C-4c-2** — Refus aux seuls documents (validation d'une facture client) ; le rang 4 générique de `refus_de_ligne`
  (écriture manuelle, assistant, attributs de ligne, recodage) est inchangé.
- **C-4c-3** — Ordre : après la pré-passe des rangs 1 à 7, avant `VAT_CODE_REQUIRED` ; une ligne refusée par un rang 1
  à 7 garde son refus.
- **C-4c-4** — Le message dit « Paramètres → Codes TVA », nom de l'écran d'aujourd'hui (carte et lien de `/settings`) ;
  il suit l'écran si 86-2 range les codes ailleurs avant le développement.
- **C-4c-5** — Le rendu par rôle du refus à l'écran est renvoyé à 86-4b (même fichier d'écran) ; les deux stories
  sortent dans la même release.
- **C-4c-6** — `saleHasActivityCode` inchangé ; l'avoir et le solde lisent `tva_comprise` (champ neuf de
  `FormeVente::Tdfn`).
- **C-4c-7** — Les tests de l'avoir et du solde se montent par `UPDATE vat_codes SET activity_id = NULL` après une
  validation à code d'activité (état d'une vente écrite avant le correctif ou d'un code importé).

### Questions et décisions de l'orchestrateur
- **Q-4c-1** — La vente à option (chiffre 205) en TDFN. *Réponse de la fiche* : non refusée par 86-4c (le remède
  « donnez-lui une activité » n'existe pas pour elle). **Décision de l'orchestrateur** : l'option **n'est pas interdite**
  en TDFN ; son exclusion de la base des parts suffit (C-3-29). Aucune issue à ouvrir pour la retirer de la méthode ;
  86-3 C-3-29 et son AC-9 annotés (la mention « interdite en TDFN » n'est plus le motif retenu ; l'exclusion de la base
  reste). La C-3-29 de ce registre, ci-dessus, se lit avec cette décision.
  *(Annoté le 2026-12-19 : décision **retirée**, remplacée par l'entrée « Art. 77 al. 2 OTVA : l'option interdite en
  TDFN — établi par la recherche », ci-dessous.)*
- **Q-4c-2** — Étendre le refus aux écritures manuelles (rang 4 générique) ? **Décision de l'orchestrateur** : **non**
  dans l'Epic 86 ; 86-3 contrôle la saisie (C-4c-2 confirmé).
- **Q-4c-3** — La proposition et le sélecteur offrent encore, en TDFN ou au taux forfaitaire, un code de vente imposable
  sans activité. **Décision de l'orchestrateur** : le **filtrage** de la proposition (`proposer_code`, toute
  proposition) et du sélecteur (`codeOffertALaMethode`) va dans **86-3** (AC-3b, C-3-33, mutation 20 ; une exportation
  220 et la vente 205 restent offertes). 86-3 repasse `drafted`.
  *(Annoté le 2026-12-19 : depuis l'art. 77 al. 2 OTVA, la vente 205 n'est plus offerte en TDFN (86-3 AC-3b,
  `c5bd3a1b4`) ; l'exportation 220 le reste.)*
- **Chemin et renvoi** : le chemin « Paramètres → Codes TVA » est juste (écran existant) ; le renvoi de l'affichage par
  rôle à **86-4b** est approuvé (86-4b AC-8, M10, cas (f) de l'E2E ; 86-4b repasse `drafted`).

### Art. 77 al. 2 OTVA : l'option interdite en TDFN — établi par la recherche (2026-12-19, décisions du coordinateur)

Remplace la décision sur **Q-4c-1** (« l'option n'est pas interdite »), annotée ci-dessus sans réécriture, ainsi que
C-3-29 et Q-4c-3. Source : recherche Q-3-1 (hors dépôt, dossier de l'epic TVA, § 2.4) — l'art. 77 al. 2 OTVA interdit
d'opter pour l'imposition des prestations exclues sous la méthode des taux de la dette fiscale nette.
- **Refus à la validation** d'une facture (86-4c AC-16) : une ligne au code de vente à option (chiffre lu par
  `CHIFFRE_OPTION`), datée d'une année en TDFN ou au taux forfaitaire (convenu), est refusée — même refus que
  l'activité manquante, `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `reason: "option_not_allowed"`, message qui nomme le code
  et dit le remède (« choisissez un code sans option »), quatre locales. Exportations 220 toujours admises.
- **Jeu suisse, (a) + (b), sans migration** : (a) `OPTION` passe à la seule méthode effective dans `JEU_SUISSE`
  (installations neuves, 86-4c AC-17) ; (b) la réinstallation du jeu retire TDFN et forfait au code à chiffre 205 de
  juridiction `CH` resté dans la forme posée par le jeu (même règle que l'exception des codes retirés), et le dit au
  compte rendu (`codesRestricted`) et à l'audit (`codes_restricted`) (86-4c AC-18) ; le manuel FR dit le geste pour les
  installations existantes (86-4c AC-19).
- **Taux forfaitaire** : l'art. 77 al. 2 OTVA vise la TDFN ; la recherche Q-3-1 ne fonde pas l'extension au taux
  forfaitaire (relevé de la passe P17 de 86-3). L'extension (refus, constante, réinstallation) est une **décision du
  coordinateur**, **réversible**, dont la base légale (art. 97 ss OTVA) **reste à confirmer par le décideur TVA**
  (86-4c C-4c-10, avec le repli écrit si elle ne l'est pas).
- **Champ de l'écran** : le `GET` d'une facture émise rend `saleVatIncluded` (vrai pour `FormeVente::Tdfn {
  tva_comprise: true }`, même présence que `saleForm`, 86-4c AC-20) ; 86-4b s'en sert pour `writeOffNatureHelp`
  (renvoi « AC-z » de la fiche 86-4c, à reporter à 86-4b par l'orchestrateur, avec « AC-y » pour le rendu du refus de
  l'option). Nom inscrit aux noms partagés du fichier d'epic.
- 86-4c reste `drafted` ; signal de découpage déclaré (deux temps, C-4c-11).

## Revue d'intégration de la fusion de 86-3 (2026-12-21, `1eaa5804d`)

- **C-3-40** (LOW-5 de la revue d'intégration ; C-3-38 et C-3-39 sont déjà pris dans la fiche 86-3) — **La règle de
  vente en TDFN a deux définitions, voulues, qui divergent en contre-prestation reçue.** Dans
  `kesh-core/src/accounting/vat_lines_documents.rs` :

  | Story | Fonction | Rôle | Clé de décision |
  |---|---|---|---|
  | 86-3 | `vente_offerte_a_la_methode` | proposition (rangs article, compte, équivalence) et sélecteur (`codeOffertALaMethode`) | `VatMethod::impot_au_decompte()` de la méthode de la date |
  | 86-4c | `vente_sans_activite_en_tdfn`, `option_en_tdfn` | refus à la validation d'une facture | `ServiceDocumentsCodes::ServiParTdfn` |

  Le contenu est le même dans les deux définitions : une vente imposable sans activité, ou une vente à option (chiffre
  `CHIFFRE_OPTION`). Seule la clé change. En TDFN ou au taux forfaitaire **en contre-prestation reçue**, la
  proposition écarte le code, alors que la validation ne refuse rien. **Raison** : les deux règles ne servent pas le
  même objet.
  - La proposition sert **toute** saisie, écritures comprises, et la méthode de la date gouverne le décompte quel que
    soit le mode. Une vente sans activité n'y est comptée par aucun code d'activité, en convenu comme en reçu.
  - Le refus porte sur le codage des **documents**. En reçu, les documents ne sont pas servis :
    `service_documents_codes` rend `NonServi(Received { tdfn })` (86-4a, C-4a-1). Ce cas reste à l'Epic 87, et la
    facture n'y reçoit aucun code à refuser.

  La proposition est donc plus stricte que le refus, sans contradiction : rien n'est refusé qui ait été proposé.
  **Pas un défaut** à la lecture de la revue. Si l'Epic 87 sert les documents en reçu, il devra faire passer le
  refus par la même clé que la proposition, ou par un prédicat commun.
  - **Option retenue** : écrire l'écart ici, sans changer de code.
  - **Alternatives** : un prédicat commun, appelé par les deux et paramétré par la clé (proposé à 86-9 par la revue) ;
    un renvoi croisé dans les commentaires des deux fonctions.
  - **Réversibilité** : totale (aucun comportement changé).

## Références `avant-108-6` recapturées sur la branche (2026-12-21)

- **C-0-31** (décision du coordinateur, point non tranché n° 1 de la reprise de `main` 0.28.0) — **Les références
  `crates/kesh-qrbill/tests/fixtures/avant-108-6/` viennent du rendu de `ced385b3b`**, la tête de `epic/tva-6-tdfn`
  d'avant la reprise de la 0.28.0, et non plus du rendu de `main` d'avant la 108-6. Le test `rendu_numero_long.rs`
  compare le rendu d'une branche avant la 108-6 à son rendu après, les seuls écarts permis étant ceux du numéro long.
  Or les références de `main` portaient un rendu que les epics TVA ont changé partout (« 0.00% » devenu « 0 % »,
  « Total (incl. VAT) » devenu « Total », pied de document complet) : les dix tests rougissaient sans rapport avec la
  108-6.
  - **Voie** : worktree temporaire détaché à `ced385b3b`, `rendu_numero_long.rs` copié tel quel, **sans
    adaptation** (tout ce qu'il emploie existe déjà à `ced385b3b` : `empreinte`, `fixtures::piece_de_test`,
    `largeur_mm`, `build_qrr` inchangé à l'octet ; entre `ced385b3b` et la tête, `pdf.rs` ne diffère que par la
    108-6 et par `format_qrr` devenu public), capture `KESH_REFERENCES=ecrire … -- --ignored capturer`, relecture
    `KESH_REFERENCES=comparer`, puis copie des onze empreintes et de `sources.sha256`. Dix tests verts sur la tête.
  - **Alternatives** : adapter les oracles du test ; capturer dans un dossier neuf. Écartées : le test et ses oracles
    restent ceux de `main`.
  - **Réversibilité** : totale. **À refaire à l'intégration dans `main`** (signalé au mainteneur,
    `issues-a-ouvrir.md`).

## 86-5a1 — choix lus dans la fiche (2026-12-23, développement `b31b387e6..bfcd369cf`, confirmés par les revues de code P1 et P2, boucle close ; corrigés à la revue d'intégration de `7dfd43420`)

- **C-5a1-1** — nom `TauxNetDuFormulaire` (écart 2). Réversible.
- **C-5a1-2** — la table des activités est clée `(numéro, identifiant, taux)` : une activité dont les lignes de la
  période datent de deux années de taux différents donne une ligne par taux, plutôt qu'un taux faux. **Angle mort
  assumé** : aucun appelant ne produit aujourd'hui une période à cheval sur deux années civiles (la concordance
  annuelle est l'année civile, `concordance_annuelle.rs:152`, `vat_annual.rs:100-106`) ; le code est plus général que
  ses appelants, pour le jour où une période fiscale à cheval existera (art. 34 al. 3 LTVA). Réversible.
- **C-5a1-3** — JSON de référence capturé sur le code de la story (écart 7).
- **C-5a1-4** — aucun écart base × taux en méthode simple (écart 3). Alternative : garder la comparaison (bruit,
  la ligne étant déjà un écart). Réversible.
- **C-5a1-5** — `EchecDeConversion` (écart 4). Réversible.
- **C-5a1-6** — taux nets lus par année de la période (écart 5) ; précisé à la revue P1 (T2-L2) :
  `activites_et_taux_nets(conn, company_id, annees)` lit les activités une fois et les taux par année de la plage (une
  requête par année). Aujourd'hui la plage n'a qu'une année (aucune période à cheval produite, angle mort assumé de
  C-5a1-2).
- **C-5a1-7** — un fichier e2e TDFN (écart 6) ; montages réutilisables `tests/common/tdfn.rs` (C-5a-24).
- **C-5a1-8** — `calculer_formulaire_avec(e, diminutions_au_235)` publique (propriété AC-7 sur les deux valeurs du
  drapeau ; réemployable par 86-5a2).
- **C-5a1-9** — un code d'activité qui porte un chiffre fixe (contraire à la règle de 86-1a) : `BOX_UNRESOLVED`
  (invariant), non `LINE_NOT_SERVED_BY_METHOD`.
- **C-5a1-10** — l'ordre des avertissements de taux net d'une ligne au taux d'une autre méthode : `MISMATCH` puis
  `MISSING`.
- **Note pour 86-5a2** : `vat_annual.rs` recopie par `..modele` les `supplies_per_activity` de l'instantané **recalculé
  de l'année** (`concordance_annuelle.rs:861`, `somme_des_instantanes(&c.annee, …)`) dans la somme annuelle, ce qui
  masque tout écart d'activité (état intermédiaire, à reprendre par 86-5a2) ; `calculer_formulaire_avec` (C-5a1-8) et
  `tests/common/tdfn.rs` réemployables.

## 86-3b — choix lus dans la fiche (2026-12-23, développement `b31b387e6..15fbd6118`, revue close à la P6, fusion `b2f2422a7`)

- **C-3b-3** — **Champ dans `LineVat` plutôt que dans `NewJournalEntryLine`** : l'activité d'une exportation est un
  attribut de TVA de la ligne ; elle voyage avec `vat` (saisie, geste, audit, contre-passation) ; `LineVat` compte 37
  constructions, `NewJournalEntryLine` 322 (113 en production). Réversible : oui.
- **C-3b-4** — **Documents non touchés** : une facture d'une année en TDFN écrit ses exportations non ventilées ;
  le rattachement se fait après coup (geste « attributs de ligne »), ou par un champ de ligne de document dans un epic de
  suite. Motif : la décision dit le champ « facultatif » et prévoit l'état non ventilé ; les lignes de document touchent
  l'Epic 85 et 86-4a. Réversible : oui.
- **C-3b-5** — **Refus là où le champ n'a pas de sens** (`VAT_LINE_ACTIVITY_NOT_ALLOWED` : ligne non `base`, code autre
  qu'une vente au chiffre 220, année hors TDFN et taux forfaitaire) : c'est un champ neuf, aucun corps existant ne le porte ; le refuser
  hors de son cas est certain (le champ n'aurait aucun effet) et évite un rattachement muet. Une activité inactive est
  admise. Réversible : oui.
- **C-3b-6** — La raison `code` exige aussi un code **suisse** (juridiction `CH`) : une exportation au sens
  des parts suisses ; un code étranger n'y entre pas (`tva-internationale.md` § 7). Classification par
  `vat_activity_shares::nature_de_la_ligne` (une seule règle, DRY). Réversible.
- **C-3b-7** — Le refus d'appartenance passe par `CodeRefusTva::ActivityNotFound` (variante de `RefusTva`,
  champ `activite`) : il hérite des plombages existants (message par ligne, `details`, placement sous la
  ligne, lots) ; `404`, `details: { line, id }` (`line` en plus de la fiche, pour placer l'erreur ; une clé
  i18n de plus, `error-vat-line-activity-not-found`). Réversible.
- **C-3b-8** — Les tests HTTP de la story réunis dans un fichier neuf, `journal_line_vat_activity_e2e.rs`
  (montage commun `common/tva.rs`), plutôt que répartis dans quatre fichiers aux montages différents ; le
  rattachement d'une exportation facturée y est joué sur une facture validée « sans codes ». Réversible.
- **C-3b-9** — Composant commun `ExportActivitySelect.svelte` (formulaire et dialogue) ; la règle de
  visibilité `activiteDExportationOfferte` dans `vat-lines.ts` ; la constante `CHIFFRE_EXONEREES` dans
  `vat-codes.rules.ts` (module pur). `VAT_ACTIVITY_NOT_FOUND` est placé sous la ligne (`isVatRefusalCode`)
  sans entrer à la liste des refus de ligne (code des activités). Une date passée en méthode effective
  n'efface pas l'activité d'une ligne relue : le serveur refuse `method` (pas de retrait muet).
- **C-3b-10** (passes ciblées P3 et P4) — **`CodesALaDate` reste inchangé** : après un rechargement échoué sous une liste
  affichée, il garde `etat = 'loaded'` avec la liste d'une autre date (`dernierEchec`), comportement voulu par 81-1d et
  lu ailleurs comme tel (`vat-default.ts`, contexte `vatCtx` de l'offre de la ligne de TVA, qui compare `atDate.date`).
  Le signal « activité non admise » se juge donc à son site, sur la seule liste **de la date** (`codes.date ===
  entryDate` au formulaire ; au dialogue, `!codes.dernierEchec && codes.date === initial.entryDate`, car
  « Réessayer », depuis l'état `error`, relit la liste du **jour**, non celle de la date de l'écriture — passe ciblée
  P5, M-1 ; `recharger` et le sélecteur ne changent pas, défaut préexistant tracé en issue). Alternative écartée : changer l'état du chargeur, ce qui toucherait les autres écrans. Réversible : oui.

## 86-5a2 — choix lus dans la fiche (2026-12-23, développement `b2f2422a7..7e77d87fa`, revue de code close à la P2, fusion `025ed5898`)

- **C-5a2-7** — Tous les e2e de la story dans un fichier neuf `crates/kesh-api/tests/vat_returns_tdfn_e2e.rs`, sur le
  montage `common::tdfn` (aides de dépôt `creer_brouillon`, `deposer_brouillon`, `deposer_periode` ajoutées, C-5a-24),
  sur le patron de 86-5a1 (`vat_form_tdfn_e2e.rs`). Alternatives : un `mod` dans chaque fichier e2e de l'Epic 84 et dans
  `vat_activities_e2e.rs`. Réversible : oui.
- **C-5a2-8** — `taux_net_change` (pure, `vat_returns.rs`) est la seule écriture de la règle « le taux change » : la
  route la lit pour ne pas lire les dépôts quand rien ne change, `avertissement_taux_net_apres_depot` la lit aussi.
  Réversible : oui.
- **C-5a2-9** — L'audit d'un écart (`EcartParTaux::pour_audit`) se construit champ par champ (`serde_json::Map`),
  `category` et les champs d'activité posés seulement s'ils existent ; l'ordre des clés d'un écart par taux est celui
  d'avant. Réversible : oui.

- Écart 7 de 86-5a2 : le point 2 de la revue d'intégration de 86-3b (fixture d'une exportation avec activité au
  formulaire TDFN) passe à 86-9.
- **C-5a2-10 — tranché par le décideur TVA le 2026-12-25** (pas d'avertissement si le décompte a été rouvert, ni si seuls les taux propres de la société changent ; code relu le 2026-12-25 : `avertissement_apres_depot`, `kesh-api/src/routes/vat_activities.rs`, ne lit que les instantanés au statut `filed` et compare `(method, rate)` sans `own_rate` — conforme, rien à corriger) — *texte d'origine :* *(numéroté C-5a2-5 à sa première écriture, `854fe4f8d` ; renuméroté le 2026-12-23 à la revue d'intégration de 86-5a2, LOW-1 : C-5a2-5 est déjà le choix de la fiche sur la suppression d'un taux net en 204)* (coordination, 2026-12-23, revue P1 temps 2 de 86-5a2, L2) :
  un décompte **rouvert** ne déclenche pas l'avertissement « taux net changé après un dépôt » ; seul un décompte au
  statut « déposé » le déclenche. Motif : un décompte rouvert sera redéposé, donc recalculé au taux en vigueur ; un
  premier dépôt déjà transmis est repris par le rectificatif ou la concordance (plan des périodes déposées). Autre
  choix : compter aussi les décomptes rouverts déjà déposés une fois (un avertissement de plus, sans effet sur les
  montants). Si le décideur TVA le retient, c'est un correctif d'une condition, à faire dans 86-9. Rien n'est bloqué.

## 86-4b — choix lus dans la fiche (2026-12-23, développement `ae5114481..6ec627875`, fiche `94410f0f5`, revue de code close à la P2, fusion `45d3bb64c`)

- **C-4b-12** — **Clés de l'avis `vat-settings-notice-{sale,purchase,credit-note}`**, et non `vat-settings-method-notice-…`
  (AC-5) : la garde de `vat-settings-labels.test.ts` interdit le préfixe `vat-settings-method-` (famille déplacée à
  `vat-method-` par 81-6) ; le préfixe du dossier reste celui qu'exige `lint-i18n-ownership`. Alternative : lever la
  garde (écartée : elle protège la famille partagée). Réversible : oui.
- **C-4b-13** — **`sale_method_differs` nomme la forme de la vente** par deux variantes de la table close
  (`sale_method_differs/tdfn`, `sale_method_differs/separate_vat`, sur le modèle de `code_unusable/<famille>`) ; la
  phrase de la fiche reste celle d'une forme inconnue. Alternative : une table de libellés de forme (écartée : une table
  de plus à garder par `i18n-keys.test.ts`). Réversible : oui.
- **C-4b-14** — **AC-8 et AC-9 par une fonction pure** `refusDeMethodeALaValidation`
  (`features/invoices/validate-method-refusal.ts`, testée seule, la page n'ayant pas de test qui monte ce dialogue) ; la
  page la branche dans la branche `REFUS_DE_LIGNE_A_LA_VALIDATION` ; le chemin *Paramètres → Codes TVA* est une clé
  de chemin (`invoices-validate-vat-codes-path`), coupée comme celle de `vatWarningSegments`. Alternative : un test de la
  page entière (écartée : montage lourd pour un rendu de texte). Réversible : oui.
- **C-4b-15** — **Aucun identifiant de question dans un texte d'écran** : la note d'acquisition en TDFN dit
  « (traitement au décompte à confirmer) », sans « Q-4-5 » (charte ME6, aucun code technique à l'écran). Alternative :
  le texte de la fiche mot pour mot (écartée : « Q-4-5 » ne dit rien à l'utilisateur). Réversible : oui (texte).
- **C-4b-16** — **« Charge (brut) » : deux clés**, `supplier-invoices-sum-gross-charge` (libellé du pied, avec le
  deux-points de chaque locale) et `supplier-invoices-detail-col-gross-charge` (en-tête de la colonne de la fiche), au
  lieu de la clé unique de la fiche : la ponctuation du deux-points diffère selon la langue. La « TVA facturée
  (informative) » n'est qu'au pied du formulaire (un seul élément, AC-7) ; la colonne *TVA* de la fiche garde son
  libellé. Alternative : une clé et un « : » ajouté dans le code (écartée : typographie fausse en allemand et en
  anglais). Réversible : oui.
- **C-4b-17** — **E2E (f) par réponse substituée** (`page.route` sur `…/invoices/{id}/validate`) : la route des codes
  refuse de créer une vente imposable sans activité valide en TDFN (`ActivityRequired`) et ne tolère l'absence
  d'activité que sur un code qui l'était déjà (`regle_toleree`, `routes/vat_codes.rs:518-540`) ; aucune voie d'API ne
  monte le cas sur une base neuve, et la spec n'a pas d'accès SQL. Le refus lui-même est gardé par
  `documents_tdfn_e2e.rs` ; la spec garde le rendu selon le rôle. Le cas (g) est monté par l'API (code 205 valide en
  TDFN, admis par `valider_code`). Alternative : supprimer le cas (f) de l'E2E (écartée : le rendu selon le rôle et le
  clic sur le lien resteraient sans couverture d'écran). Réversible : oui.
- **C-4b-18** — **Le bandeau `InvoiceWarnings.svelte` lit lui-même le rôle** (`peutAllerAuxActivites`, comme
  `VatAcceptWarnings.svelte`) : les trois pages qui l'emploient (facture, avoir, facture fournisseur) appliquent la
  règle VO7 sans câblage propre ; `texteDAvertissement` route les deux codes de taux net vers `vatWarningText` (texte),
  `segmentsDAvertissement` vers `vatWarningSegments` (noms liés). Alternative : une prop de rôle passée par chaque page
  (écartée : un oubli rendrait « demandez à l'administrateur… » à l'Administrateur, le défaut MEDIUM-2 de 86-3).
  Réversible : oui.
- **C-4b-19** — **Une seule condition pour la phrase et l'aide du solde** (revue de code P1, temps B, MEDIUM-1 ; écart
  à l'AC-3 et à l'AC-10, qui distinguaient `saleHasActivityCode` pour la phrase et `saleVatIncluded` pour l'aide) :
  `saleForm === "tdfn" && saleVatIncluded === true` commande les deux. Motif : pour une vente TDFN taxée sans
  activité, l'aide disait « aucune ligne de TVA » et la phrase de 85-5, juste dessous, « la TVA corrigée reprend le
  code TVA… » — contradiction, et la phrase de 85-5 y est fausse (le serveur n'écrit aucune ligne de TVA corrigée).
  `saleHasActivityCode` reste reçu, sans effet sur le texte. Mutation M13 réinterprétée : la phrase suit la même
  condition que l'aide. Alternative : une troisième phrase neutre (écartée : un texte de plus pour un cas que la
  phrase TDFN décrit juste). Réversible : oui.
- Ajout du coordinateur (revue d'intégration de 86-4b, LOW-1) : C-4b-10 est révisé par C-4b-19 — la phrase et l'aide du
  dialogue de solde suivent une seule condition (`saleForm === "tdfn" && saleVatIncluded === true`).
- Ajout du coordinateur (revue d'intégration de 86-4b, LOW-2 ; B-LOW-2 de la revue P1 temps B) : au dialogue d'avoir,
  l'avis TDFN reste sous la phrase de 85-5 (« codes et taux compris »), comme le prescrivent l'AC-1 et le manuel ; les
  deux textes sont vrais. Changer l'ordre est une décision de texte, à proposer au décideur TVA s'il le souhaite.

## 86-5a2 — choix de validation lus dans la fiche (2026-12-23, revue d'intégration LOW-2)

- **C-5a2-1** (validation P1) — **Dérogation de splitting rétablie**, deux temps ordonnés (T1–T4 : AC-1 à AC-7 ; T5–T9 :
  AC-8 à AC-15), motif C-0-15 ; le décompte par crate (cinq) était faux au regard de la règle par module métier.
  Alternative : découper maintenant (écartée par C-0-18). Réversible : oui.
- **C-5a2-2** (validation P1) — **Présence de `suppliesPerActivity`** : omise en méthode effective, présente (même `[]`)
  dès que la méthode est simple, pour le détail d'un dépôt et la concordance annuelle (la méthode est connue) ;
  omise quand vide dans l'instantané et dans `DeltaDecompte` (`skip_serializing_if`), le client lisant l'absence comme
  `[]` (86-5b la type facultative, AC-15). Motif : JSON effectif identique à l'octet (C-5a-26). Alternative : toujours
  présente (change le JSON effectif). Réversible avant développement.
- **C-5a2-3** (validation P1) — **L'import d'installation n'est pas un chemin gardé** de `vat_net_rates` : il remplace la
  base entière (comme pour les taux légaux de 84-2), l'inventaire de la classe 5 le nomme comme exemption. Alternative :
  refuser l'import — absurde. Réversible : oui.
- **C-5a2-4** (validation P1) — **Delta et somme par activité** : clé `(activity_id, rate normalisé)` ; impôts `Option`
  (`None` si et seulement si le taux l'est) ; `own_rate` absent du delta (`None` à la conversion en instantané) ; tri
  unique `ordonner_par_activite`. Alternative : clé sans taux (perdrait « un élément par taux » d'un taux net changé,
  AC-7). Réversible avant développement.
- **Q-5a2-1** (validation P2) — **La concordance annuelle ne bloque pas sur un avertissement du formulaire** : `blocking`
  reste la liste close de l'Epic 84 ; une activité sans taux net ne se voit à la lecture que par ses champs `null`
  (AC-2), et le refus vient à la création d'un brouillon (XML d'essai, `409 VAT_XML_FORM_NOT_FILEABLE`), comme un
  `BOX_UNRESOLVED` en méthode effective. Tranché comme la conception (« signaler, jamais bloquer », aucune règle neuve
  au dépôt) ; alternative : un code de blocage `net_rate_missing` (change le contrat de 84-5, écarté). Réversible avant
  développement.
- Ajout du coordinateur (revue d'intégration de 86-5a2, LOW-6) : un changement du seul `ownRate` après un dépôt
  n'est suivi nulle part (pas d'avertissement, `own_rate` absent du delta) — choix écrit, à confirmer avec C-5a2-10. **Tranché avec C-5a2-10 le 2026-12-25 : retenu.**
## 86-5b — revue de code P5 (2026-12-24) : entrées provisoires, à confirmer par le décideur TVA

- **Q-5b-P5a (question, provisoire)** — Où se déclare la correction d'un impôt préalable d'une année en méthode
  effective, constatée dans une année TDFN (contre-passation, en année TDFN, d'un achat codé d'une année effective :
  l'impôt préalable déduit alors, par exemple 8.10, n'entre pas au décompte TDFN) ? **Relevés lus** :
  - `droit-tva.md:142-147` (§ 4.2, effets du changement) : effective → TDFN, l'impôt préalable sur les biens et
    prestations est remboursé « à concurrence de leur valeur résiduelle au moment du changement » (art. 79 al. 3
    OTVA) ; « les débiteurs et créanciers sont corrigés dans les deux cas » (art. 79 al. 4 OTVA ; art. 81 OTVA) —
    **aucun chiffre** n'y est donné ;
  - `droit-tva.md:384` (non lu) : les corrections de stocks au changement de méthode (Info TVA 12, ch. 2.2.3 et
    3.2.3 ; art. 93 OTVA) ;
  - `epic-86/recherche-formulaire-tdfn.md:92` : les corrections au changement de méthode « n'ont pas d'autre chiffre au
    formulaire TDFN : leur chiffre de déclaration n'est pas trouvé dans les sources lues (S5 décrit les corrections au
    changement de méthode sans chiffre) » ; le 415 TDFN est intitulé « Corrections en cas de prise en charge dans le
    cadre de la procédure de déclaration (art. 38) » (l. 90).
  **Non établi** : ni le chiffre, ni la période (dernier décompte effectif ou premier TDFN), ni si une contre-passation
  d'un achat relève de l'art. 79 al. 4. Kesh, d'ici là, dit au message de l'avertissement que ce montant « n'entre
  pas au décompte de cette méthode et reste à régler », sans prescrire comment. Issue : `issues-a-ouvrir.md`, entrée P2.
  *(Annoté le 2026-12-25 : ce message est remplacé par celui de C-9-20 (a) — aucun chiffre prescrit ; la correction due
  au passage à la TDFN se déclare dans la dernière période en méthode effective, art. 79 al. 3 OTVA ; sinon, à faire
  vérifier. Issue : `issues-a-ouvrir.md`, issue 2.)*
- **C-5b-P5b (choix ; tranché par le décideur TVA le 2026-12-25 dans sa forme amendée ci-dessous, L2 de la P6)** — L'écriture manuelle d'un décompte en méthode simple (non comptabilisé par Kesh,
  `VAT_SETTLEMENT_METHOD_NOT_SERVED`) se prescrit à l'écran et au manuel : **crédit du compte de décompte** (que le
  paiement rapproché débite, `reconciliation_vat.rs`), **débit d'un compte de produits** ; jamais le compte de TVA
  due, que la concordance d'une méthode simple attend à zéro. Le manuel ne prescrivait aucune contrepartie avant ce
  lot. À confirmer ; renvoi : 86-5b, Change Log, revue P5 (M1).
- **Mise à jour de la passe P6 (2026-12-24), toujours provisoire, à confirmer par le décideur TVA.**
  - **Q-5b-P5a, après la recherche** (`kesh-gate-logs/epic-tva/epic-86/recherche-correction-impot-prealable-changement-methode.md`) :
    - **Établi** : la correction se fait dans la période où l'avoir (la contre-prestation corrigée) est comptabilisé
      ou réglé — art. 41 al. 2 LTVA, « au moment de la comptabilisation ou du règlement effectif de la
      contre-prestation corrigée » (§ 2.1) ; sans effet rétroactif, Tribunal fédéral 9C_503/2023 du 5 mars 2025,
      consid. 2.1 (§ 2.2) ; Info TVA 09, ch. 1.11 (§ 2.3) — donc en année TDFN, **non** par un rectificatif ni une
      concordance de l'année effective, dont le décompte était juste (art. 72 LTVA, art. 129 OTVA ; § 3).
    - **Exception, par déduction** : une facture fausse dès l'origine (doublon, déduction indue) est une erreur de
      l'année effective et se corrige dans cette année (rectificatif ou concordance, ch. 400 ou 405 ; § 3, cas 1).
    - **Non trouvé** : le chiffre du décompte TDFN. Le 415 est le moins mauvais (seul chiffre qui ajoute un impôt sans
      chiffre d'affaires), mais l'AFC n'y range pas ce cas (Info TVA 12, ch. 18.1.4 ; art. 127 al. 1 let. g OTVA ; § 4).
      À demander à l'AFC (§ 7). Texte de Kesh : « se rend dans la période de la correction, non par un rectificatif
      de l'ancienne année ; le chiffre où le déclarer est à demander à l'AFC ».
    - **Le cas inverse** : un avoir émis en TDFN sur une vente d'une année effective va au **chiffre 235** de la
      période nouvelle (Info TVA 12, ch. 18.1.3) ; le ch. 235 ne rend que le taux net, non le taux légal payé ; le
      taux à appliquer n'est pas trouvé (§ 5). **Constat au code** (non corrigé) : Kesh ne le met pas au 235 ; il le
      replie, cas (b) `FormeDifferente` (`kesh-db/src/repositories/diminutions_tva.rs:446-448`, `etape_0` l. 398-403),
      en contre-passant la vente telle qu'écrite, **sans code** (TVA légale au compte de TVA due), avec
      l'avertissement `VAT_DOCUMENT_NOT_CODED`, motif `sale_method_differs` (l. 92-106 ; fr-CH
      `invoices-not-coded-sale-method-differs-separate-vat` : « … l'écriture la contre-passe sans code, et cette
      diminution n'est pas comptée au décompte de sa date »). La concordance TDFN montre alors la ligne sans code sur
      le compte de TVA due ; l'avis du compte désigné en méthode simple (passe P4) nomme ce cas.
  - **C-5b-P5b, amendé (L2 de la P6) — tranché le 2026-12-25** (impôt sur les ventes en diminution des produits, impôt sur les acquisitions au compte de charge de l'achat ; texte et test relus, conformes) : l'impôt des ventes au **débit d'un compte de produits**, l'impôt sur les
    acquisitions au **débit du compte de charge de l'achat**, le tout au **crédit du compte au rôle « Décompte TVA »**
    (celui que le paiement rapproché débite, non le compte désigné dans *Administration → Facturation*) ; jamais le
    compte au rôle « TVA due ». Une seule phrase à l'écran (`vat-returns-simple-manual-entry`, écart d'un
    rectificatif et panneau de comptabilisation) et au manuel. Éprouvé par
    `l_ecriture_manuelle_prescrite_d_un_decompte_tdfn` (`vat_returns_tdfn_e2e.rs`) : TVA due, impôt préalable et
    décompte à zéro, les deux concordances sans écart. La phrase porte toujours la part des acquisitions : l'écran
    du panneau ne connaît pas le formulaire.


## 86-5b — choix C-5b-25 à C-5b-31 lus dans la fiche (2026-12-24, revue d'intégration de `a683a2a0d`, LOW-2)

- **C-5b-25** (recherche du 17.12) — **Le 379 n'est pas rendu** en méthode simple : le formulaire TDFN de l'AFC
  l'imprime (« Total du chiffre d'affaires imposable », comme ch. 299, S1), mais il répète le 299 de la section I, et
  Kesh ne rend pas non plus de 379 en méthode effective. Alternative : une ligne calculée de plus (clé, écran, PDF) ;
  écartée tant que rien ne la lit. Réversible (une ligne).
- **C-5b-26** — Le « % » du PDF reste lié par le mécanisme existant (#2053 : `taux_colle` + `INSECABLE`, rendue en
  espace ordinaire) au lieu de la liaison dans `couper_en_lignes` prescrite par C-5b-23 : même résultat imprimé
  (« 8,1 % », jamais « % » en tête de ligne), mécanisme déjà gardé et testé ; réversible.
- **C-5b-27** — E2E, étape 3 : la réponse de la route des parts est **substituée** (`page.route`), comme
  `vat-tdfn-saisie.spec.ts` (86-3) l'a tranché, plutôt que trois années civiles closes montées par écritures
  (exercices passés que le nettoyage ne retirerait plus) ; le calcul reste gardé par `vat_activity_shares_e2e.rs`.
- **C-5b-28** — Tableau des lignes de la concordance annuelle : les en-têtes « Base … » ne passent **pas** à
  « chiffre d'affaires TVA comprise » en méthode simple (dernière phrase de l'AC-16) : le tableau mêle acquisitions
  (base hors taxe) et activités ; un en-tête unique serait faux pour les unes ou les autres. Le libellé de chaque
  ligne d'activité nomme l'activité et son taux net.
- **C-5b-29** — `VatReturnDelta` reçoit la méthode de l'instantané (prop `method`) pour nommer le 415 et le 479
  comme l'écran (jamais « Total de l'impôt préalable » en TDFN) ; non prescrit, même règle que l'AC-3 (c).
- **C-5b-30** — Clé neuve `vat-form-activity-shares-retry` (« Réessayer »), patron des `<feature>-retry` du
  catalogue (la clé `common-retry` n'existe pas) : 28 clés neuves, non 27.
- **C-5b-31** — Les catalogues des quatre locales sont commités au temps 1 (clés du PDF et de l'écran ensemble :
  les deux temps se séparent par fichier pour la revue) ; `methode_simple(form)` n'est pas écrite (le PDF imprime
  les activités dès que `supplies_per_activity` est `Some`, le titre et les libellés viennent du `match` de
  `libelles_du_pdf`) : aucune seconde correspondance de méthode côté `kesh-report`.

## 86-9 — table des raisons d'une ligne non comptée (2026-12-24, fiche `2ee610a17`, PROVISOIRE, à confirmer par le décideur TVA)

- **C-9-19** (temps 2, premier point ; texte écrit avant le code) — **Table des raisons d'une ligne non comptée, et le
  geste que chaque message propose. PROVISOIRE, à confirmer par le décideur TVA** ; l'orchestrateur la reporte au
  registre. Raison servie dans un champ fermé `details.reason` de `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`. « Méthode
  simple » : TDFN ou taux forfaitaire.
  | Raison | Cas (`vat_form.rs`, lignes de `458142a90`, à relire au départ) | Geste proposé |
  |---|---|---|
  | `sale_without_activity`, variantes `taxable`, `option`, `reduction` | vente sans activité, sans chiffre, au 205 ou au 235, en méthode simple (l. 2023) | donner à la ligne le code de son activité ; jamais retirer le code |
  | `activity_code_not_valid_for_method` | code d'activité non valide pour la méthode de l'année (l. 1978) | donner un code d'activité valide pour cette méthode ; jamais retirer le code |
  | `activity_code_in_effective` | code d'activité en méthode effective (l. 1262) | donner un code de vente de la méthode effective, et vérifier que la vente porte sa ligne de TVA ; jamais retirer le code |
  | `sale_tax_line`, origine `entry` | ligne de TVA d'une vente de l'année, en méthode simple (l. 1970) | repasser la vente au brut, sans ligne de TVA séparée ; jamais retirer le code (la base, hors taxe, se déclarerait seule : 1'000 au lieu de 1'081) |
  | `sale_tax_line`, origine `reversal` | la même ligne, recopiée par une contre-passation | dire que la correction de la TVA due n'est pas reprise au décompte et se demande à l'AFC, sans chiffre ; le retrait du code débloque le dépôt mais n'est pas présenté comme la solution |
  | `input_tax_line` | ligne d'impôt préalable, ou ligne de TVA d'une acquisition, en méthode simple (l. 1970) | retirer le code de cette seule ligne, jamais de la base d'une acquisition (comptée au 38x) ; si elle vient d'une contre-passation, les deux phrases sur l'AFC |
  | `correction_not_counted` | correction d'un autre chiffre que le 415, en méthode simple (l. 2039) | un code de correction au 415 ; à défaut, la correction se demande à l'AFC ; jamais retirer le code |

  **Règle commune** : « retirer le code » n'est jamais proposé pour une ligne dont dépend un montant déclaré (vente,
  acquisition, correction). Test : pour chaque raison où il l'est, le suivre laisse les totaux du formulaire égaux à
  ceux du traitement juste, chiffrés à la main. Le changement de méthode après la saisie est un **chemin d'arrivée**,
  non une raison : il se dit au manuel et dans les textes concernés. L'origine se lit dans
  `LigneCodeeLue.est_contre_passation`, qui ne dit pas la méthode de l'année contre-passée. R-10 n'emploie que
  `sale_without_activity`. **À vérifier au code avant d'écrire** : en effective, une vente saisie TVA comprise au seul code
  d'activité compterait au brut si l'on ne changeait que le code, d'où « vérifier sa ligne de TVA ». Réversible : oui.

## Références légales corrigées — l'option en TDFN et au taux forfaitaire (coordination, 2026-12-24)
Relu au texte officiel (Fedlex, OTVA RS 641.201, version du 1.1.2025 ; copie hors dépôt `epic-tva/otva-641.201-20250101-fr.html`).
Les entrées plus haut qui citent « art. 77 al. 2 OTVA » pour l'interdiction de l'option se lisent **art. 77 al. 3
OTVA** (l'al. 2 dit qui ne peut pas adopter la méthode) ; elles ne sont pas réécrites, cette entrée les corrige.
- **TDFN** : l'option pour l'imposition des prestations exclues est interdite par l'**art. 77 al. 3 OTVA**.
- **Taux forfaitaire : C-4c-10 est tranché par la loi** — l'**art. 97 al. 3 OTVA** l'interdit aussi. La mention « par
  décision du coordinateur, à confirmer par le décideur TVA » tombe ; plus rien à demander au décideur sur ce point.
  `premier_refus_de_fond` (branche `story/80-code-de-vente-refus`) est étendu au forfait.
- **Limite (portée)** : l'interdiction vise l'art. 21 al. 2 LTVA, ch. 1 à 24 et 27 à 31 en TDFN, ch. 1 à 24, 27 et 29 à
  31 au taux forfaitaire ; les ch. 25 et 26 (et 28 au forfait) n'y sont pas. Kesh ne connaît pas le chiffre de l'art. 21
  d'une vente : le refus au chiffre 205 est **gardé**, un peu plus large que la loi pour ces cas ; la limite est écrite
  au manuel (86-9, temps 2) et le message ne dit pas l'option interdite « dans tous les cas ».
- **Raccord** : l'Epic 86 devra se raccorder à `premier_refus_de_fond` (branche `story/80-code-de-vente-refus`, partie de
  v0.29.0, destinée à l'Epic 80) pour le « 3 bis » (option, activité manquante) quand cette branche entrera dans main.
- **Jonction avec `premier_refus_de_fond`** (coordination, 2026-12-24, branche `story/80-code-de-vente-refus`,
  `01c44d0fc`) : à la jonction de l'Epic 86 avec cette fonction, (1) aligner `option_en_tdfn` sur les **deux modes**
  de décompte (contre-prestations convenues et reçues : l'option est interdite en TDFN quel que soit le mode, art. 77
  al. 3 OTVA) ; (2) **trancher l'activité au taux forfaitaire** (le bras `ActiviteManquante` vaut-il au forfait ?) ;
  (3) rattacher la condition d'activité à `vente_imposable` ; (4) passer la vraie valeur de `a_une_activite`
  (`vat_codes.activity_id`) — d'ici là, l'appelant passe `true`, pour que `ActiviteManquante` ne sorte pas en v0.29.0.
- **Activité au taux forfaitaire : tranché** (coordination, 2026-12-24, passe ciblée de la branche
  `story/80-code-de-vente-refus`, MEDIUM-2) : comme l'Epic 86 (`vente_sans_activite_en_tdfn` refuse sur `ServiParTdfn`,
  rendu aussi au forfait convenu), `premier_refus_de_fond` exige l'activité au forfait aussi (`FlatRate => (true, true)`).
  Sans effet tant que l'appelant passe `a_une_activite = true`. Le point (2) de la jonction ci-dessus est clos.
- **C-9-20** (temps 2, point bloquant, après la passe ciblée Pt2p2 ; coordination, 2026-12-24) — **Gestes proposés et
  avertissement confirmé. PROVISOIRE, à confirmer par le décideur TVA.** Critère : la période se dépose et les montants
  sont justes ; un geste n'est proposé que si un e2e prouve qu'il aboutit au bon montant au dépôt, sinon le cas passe à
  `remedy = none`, l'avertissement confirmé (`409 VAT_RETURN_LINES_NOT_COUNTED`, levé par
  `acknowledgeLinesNotCounted: true`, tracé à l'audit, gardé dans l'instantané `linesNotCounted`).
  (1) **Correction d'impôt préalable en TDFN** : aucun chiffre prescrit (ni 415 ni 420). Art. 79 al. 3 OTVA : la
  correction due au passage de l'effective à la TDFN se déclare dans la période qui précède le changement. Le texte dit
  que Kesh ne la compte pas en TDFN, qu'elle se déclare dans la dernière période en méthode effective si elle vient du
  passage, et sinon qu'elle se fait vérifier, au besoin par l'AFC. Cas `none`, sauf écriture datable dans la bonne
  période encore ouverte, prouvée par e2e.
  (2) **Vente non comptée** : l'avertissement chiffre le chiffre d'affaires manquant (« le chiffre d'affaires déclaré
  sera trop bas de X CHF », X et total) au dialogue, au PDF et dans l'instantané ; la confirmation porte ce montant.
  (3) **Facture réglée ou rapprochée, autres gels levables** : pas de geste neuf ; la voie interne (annuler
  rapprochement ou règlement, repasser en brouillon, corriger, revalider) n'est donnée que si un e2e prouve le bon
  montant ; sinon renvoi à la vérification. Le texte nomme ce qui empêche.
  (4) **PDF et XML** : le PDF de la période liste les lignes non comptées et leur total ; l'export XML d'une période qui
  en contient n'est servi qu'avec la même confirmation que le dépôt.
  (5) Après la passe ciblée de ce lot, un MEDIUM sur un conseil retire le conseil ; le cas passe à l'avertissement chiffré.
  **Annotation du 2026-12-25 (remédiation Pt2p2 de 86-9, `745cee436`), toujours provisoire** : (a) une correction de
  l'impôt préalable non comptée est toujours `none`, sans chiffre conseillé ; la ligne `correction_not_counted` de C-9-19
  (« un code de correction au 415 ») ne vaut plus ; celle du passage à la méthode simple se déclare dans la dernière
  période en méthode effective (art. 79 al. 3 OTVA). (b) `obstacles` nomme ce qui empêche ou retient la correction,
  verrou et gel compris ; l'écran ne donne le chemin que pour un cas mené jusqu'au dépôt par un e2e (facture client
  retenue par son seul règlement). (c) `turnoverGap` et ses deux sommes chiffrent le chiffre d'affaires omis, sans
  compensation. (d) Le XML d'une période exige la même confirmation que le dépôt ; celui d'un brouillon reste libre
  (limite déclarée). (e) « Aucune » puis recoder, pour une acquisition, une correction ou une ligne sans base : sans
  e2e qui le prouve jusqu'au bon montant déposé, le texte dit seulement que l'écriture sans code ne compte pas, sans
  le conseiller.
  **Limite tranchée par le coordinateur (2026-12-25, après la Pt2p4 de 86-9, `98156b302`)** : une facture fournisseur
  annulée (achat et contre-passation de même date, empêchement `supplier_invoice_cancelled`, « rien à corriger ») garde
  ses deux lignes **à confirmer** au dépôt : la règle de confirmation ne change pas, le message exact suffit. Limite
  notée en tête des améliorations de `issues-a-ouvrir.md` (P4).
- **Société non assujettie ou non inscrite qui valide une facture avec TVA — tranché par le décideur TVA le
  2026-12-25** : avertissement à confirmer à la validation, pas de refus. Fait hors de l'Epic 86 (issue à ouvrir,
  `issues-a-ouvrir.md`, P2) ; ne touche pas au code de 86-9.
