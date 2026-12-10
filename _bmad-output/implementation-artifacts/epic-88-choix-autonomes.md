# Epic 88 — registre des choix autonomes

Mis à jour **par union** (jamais par écrasement) ; entrées `C-<story>-<k>` ; un numéro en double se renumérote.

## Kickoff

**C-kickoff-1 — Découpage de la partie « gels » en trois stories.**
Contexte : la conception place en 8.1 la colonne, la pose, la levée et le refus, et en 8.2 la fonction unique. Le
refus touche kesh-core, kesh-db (trois dépôts d'écriture), kesh-api (erreurs, lots), le frontend et la doc : plus de
cinq modules. Option retenue : 8.1 scindée en 88-1a (bornes, pose, levée, écran ; la migration) et 88-1b (refus
sur tous les chemins, inventaire) ; 88-2 garde la fonction unique et la cause affichée. Alternatives écartées : une
story 8.1 unique (règle de splitting préventif) ; fusionner 8.1b et 8.2 (même raison). Réversible : oui (découpage).

**C-kickoff-2 — Le geste « attributs de ligne » reste à TVA-2.**
Contexte : la conception le place en 2.2 (« socle du recodage et du gel des montants »), TVA-8.1 en dépendant. Option
retenue : TVA-8 ne l'écrit pas ; il fournit la fonction de décision qu'il appellera, et, d'ici là, le `PUT` d'une
écriture dont ni la date, ni les comptes, ni les montants ne changent reste permis sous gel des montants. Alternative
écartée : écrire le `PATCH` ici (doublon avec TVA-2.2). Réversible : oui.

**C-kickoff-3 — Une seule branche d'epic, stories en branches `story/88-…` dans le même worktree.**
Contexte : les trois stories s'enchaînent (1a → 1b → 2). Option retenue : un worktree, une branche par story partie
de la branche d'epic et fusionnée en `--no-ff`. Réversible : oui.

## 88-1a

**C-1a-1 — Le gel se pose sur tout compte, l'écran ne l'offre que pour un compte imputable.** Contexte : un compte
non imputable ne porte aucune ligne ; refuser côté serveur ajouterait un code et un cas (un compte peut redevenir
imputable). Option retenue : aucune garde d'état au serveur (archivé compris), action d'écran réservée aux comptes
imputables. Réversible : oui.

**C-1a-2 — La borne doit être strictement passée, pour la pose comme pour le recul.** Contexte : la contre-passation
du jour doit rester permise (conception § 7.1) ; même motif que `BOOKS_LOCK_BOUND_NOT_PAST`. Réversible : oui.

**C-1a-3 — La pose et la levée font avancer la `version` du compte**, comme l'archivage et la réactivation (validation
P1). Réversible : oui.

**C-1a-4 — Une restauration qui recule une borne s'écrit à l'audit** (`account.freeze_restored`, par compte, apparié
par numéro), sur le modèle de `books.restored` du verrou de période (validation P1). *Amendé (validation P2) : l'entrée s'écrit
dans `run_backup_and_restore` ; la ligne `SITES` d'`audit_acteur_garde.rs` passe de 2 à 3 sites.* Réversible : oui.

**C-1a-5 — `frozenFullThrough` et `frozenAmountsThrough` absents de la réponse quand ils sont vides** (convention de
l'Epic 37 pour les champs additifs nullables du compte ; validation P1). Réversible : oui.

**C-1a-6 — L'audit de la pose et de la levée porte l'acteur réel** (utilisateur ou clé d'API, `Acteur`), la pose
étant ouverte aux clés `read-write` (validation P1, garde `audit_acteur_garde.rs`).

**C-1a-7 — L'instantané d'audit des comptes ne porte pas les bornes** (inchangé ; les bornes ont leurs propres traces)
(validation P2).

**C-1a-8 — Pas de rejeu sur interblocage pour la pose et la levée** : un seul verrou, sur le compte (validation P2).
*Amendé (validation P3) : rejeu par `retry_app_on_deadlock`, comme `archive_account` — le verrou exclusif en attente
peut fermer un cycle avec un écrivain qui lit plusieurs comptes en `LOCK IN SHARE MODE` ; classement
`SansEcritureAuJournal` inchangé.*

**C-1a-9 — Les deux colonnes de l'export CSV vont en fin de ligne**, après `mirror_account_id` (convention des Stories
37-1 et 47-1) ; le guide passe à « dix-huit colonnes » (validation P2).

**C-1a-10 — Le `FOR UPDATE` de la pose porte sur `id` seul ; la société se contrôle sur la ligne lue** (`NotFound` sinon),
comme l'archivage (validation P2).

**C-1a-11 — 88-1a n'est pas découpée** malgré sa densité (la trace de restauration aurait pu partir en 88-1a2) :
elle reste dans le périmètre de quatre crates et se relit par couche. Réversible : oui.

**C-1a-12 — `dayAfter` se déplace dans `shared/utils/local-date.ts`** (la grille des cours l'importe de là), à côté de
`dayBefore` ; un second `dayAfter` est écarté (validation P4). Réversible : oui.

**C-1a-13 — Le squash du schéma de test est régénéré par `scripts/regen-test-schema.sh` avec le client de la
station** (développement). Contexte : le client `mariadb-dump` 11.8 de la station réécrit les en-têtes conditionnels
(`/*!50503 …*/` → `/*!40101 …*/`, ligne « sandbox mode ») du fichier produit précédemment par un autre client ; le
diff porte donc des lignes sans effet sur le schéma, en plus des deux colonnes. Le client exige aussi `skip-ssl`, donné
par un `my.cnf` hors dépôt (`MYSQL_HOME`). Option retenue : garder la sortie du script telle quelle (le fichier « se
régénère, il ne s'édite jamais ») ; le rejeu est vérifié par le script et par `test_schema_guard.rs`. Alternative
écartée : n'insérer à la main que les deux colonnes (contraire au README du dossier). Réversible : oui (régénération).

**C-1a-14 — Les dialogues de gel sont deux composants de `features/accounts/`** (`AccountFreezeDialog`,
`AccountUnfreezeDialog`) et la logique pure un module `freeze.ts` (marques, droits, bornes des champs, corps envoyés),
sur le patron de `WriteOffDialog` (le dialogue émet `onConfirm`, la page appelle l'API et rend le refus par
`errorMsg`). Contexte : la page du plan comptable compte déjà plus de mille lignes ; les tests Vitest visent les
composants. Alternative écartée : les dialogues dans `+page.svelte`. Réversible : oui.

**C-1a-15 — Les marques de gel s'affichent aussi sur un compte archivé ou non imputable**, et le bouton *Lever le gel…*
sur tout compte qui porte une borne (Administrateur) ; seul *Geler…* est réservé aux comptes imputables (C-1a-1).
Contexte : une borne posée doit pouvoir se voir et se lever quel que soit l'état du compte. Réversible : oui.

**C-1a-16 — Les dates de la pose et de la levée sont jugées sur le jour de Zurich lu à l'ouverture du dialogue**
(`todayInZurich()`), pour les `min`/`max` des champs ; le serveur juge sur sa propre horloge. Réversible : oui.

## 88-1b

**C-1b-1 — Le lettrage système n'est pas refusé par le gel.** Contexte : la contre-passation lettre l'écriture
d'origine avec la sienne (`Origin::Reversal`, `Mode::System`), et un règlement lettre la ligne de créance de la
facture ; la conception permet la contre-passation datée après la borne. Refuser ce lettrage rendrait impossibles la
contre-passation d'une écriture gelée et le règlement d'une facture dont la créance est gelée. Option retenue : le gel
complet refuse le lettrage **manuel** seul. *Précision (validation P2) : l'exemption ne rend permises que
les contre-passations que la création laisse passer — `/reverse` et `/reverse-at-next-fiscal-year-start`, datées
après la borne ; les annulations datées de l'origine (règlement, règlement groupé, paiement fournisseur, facture
fournisseur, dé-rapprochement, Stories 63-1 et 53-6a) tombent sous la borne et sont refusées par la création.* Alternative
écartée : refuser tout lettrage d'une ligne gelée
complètement (lettre de la table § 7.2, « autres attributs refusés »). Réversible : oui. → Question produit Q1.

**C-1b-2 — Un `PUT` identique sur une écriture gelée complètement est refusé, non un no-op.** Contexte : « lecture
seule » ; un `200` laisserait croire qu'une modification a été acceptée. Sous gel des montants, le no-op reste un
no-op. Réversible : oui.

**C-1b-3 — Rang du lettrage manuel** : à la création d'un groupe, rang 4 ter ; à la dissolution, dernier refus, par une
étape ajoutée à `manual_dissolution_step` (que partage `find_group_detail`) (validation P1).

**C-1b-4 — La réaffectation juge le gel complet avant `refuse_if_exposed`** : un refus l'emporte sur un accusé
(validation P1).

**C-1b-5 — Lecture des bornes par une fonction dédiée, scopée par société** ; `validate_lines_accounts_in_tx` n'est
pas étendue (validation P1 : sinon, à la création, le gel complet se jugerait avant le contrôle d'appartenance).

## Issues à ouvrir (demandées à l'orchestrateur, pas d'accès GitHub ici)

- *(88-2)* Écriture en devise sous gel des montants : un `PUT` qui ne change que le libellé peut être refusé si le cours
  ou la provenance sont recalculés (classés `Amounts`). Ajouter un test, et figer cours et provenance à l'identique côté
  serveur si besoin.

- *(88-1b, revue de code P1, M2)* `bank_account_closed_inventory.rs` garde un détecteur d'écritures recopié et plus
  étroit que `kesh_db::sql_lexical` (`INSERT` sans `INTO`, `DELETE alias FROM`, `UPDATE … JOIN`, `TRUNCATE` non vus) :
  le faire passer par l'analyseur commun, comme `journal_frozen_inventory.rs`.

- *(88-1a, revue de code P1, L3)* Le motif de levée n'a aucune longueur maximale : ni `unfreeze` (gel de compte)
  ni `unlock_books` (verrou des livres) ne bornent le motif, que seul `trim()` touche avant l'écriture aux
  `details` d'audit, et l'`Input` du motif n'a pas de `maxlength` ; la réouverture d'exercice, elle, borne le
  sien (`error-fiscal-year-reopen-motif-too-long`). Une issue commune aux deux gestes.

- *(88-1b, validation P1)* Les prédictions de lecture `SettlementCancelBlocker`, `blockers[]` de l'aperçu de
  réévaluation et `manually_letterable` (et sa recopie MCP `lettrable_a_la_main`, et la prévision frontend `letterBlocker`) n'annoncent pas `ACCOUNT_FROZEN` : à traiter par 88-2 ou ici, sinon une
  issue par prédiction (AC-9 bis de 88-1b). 88-2 ne les reprend pas (validation P2 de 88-2) : une issue
  chacune.
- *(88-1b, validation P2)* Les annulations datées de l'origine sous un gel ne sont annoncées refusées par aucune
  lecture (`cancelBlockedBy`, `ReversalDateVerdict`) : à joindre à l'issue `SettlementCancelBlocker`.

**C-1b-6 — 88-1b n'est pas découpée** : cinq crates (le seuil, non au-delà, même décompte que les fiches de TVA-1) ;
la section « Dérogation règle de splitting » de la fiche écrit le risque, deux séries de commits, et le critère de
bascule vers une story 88-1c (lettrage et réaffectation) si la revue de code ne converge pas (validation P2).
Réversible : oui.

**C-1b-7 — La garde de la réaffectation vit chez l'appelant** (`reassign_invoice`), `reassign_lines_in_tx` étant publique
et sans garde propre ; l'inventaire par appelant de l'AC-10 la tient (validation P3).

**C-1b-8 — Sous gel des montants, le journal d'une écriture est un attribut** (modifiable), comme le libellé et les
projets ; il n'est pas dans la liste de la conception (§ 7.1). Alternative écartée : le compter comme un montant.
Réversible : oui. → Question produit Q2.

*Choix du développement (2026-12-04) :*

**C-1b-9 — La lecture des bornes, le constructeur du refus et la décision par écriture vivent dans
`accounts.rs`** (`freeze_bounds_in_tx`, `freeze_refusal`, `entry_frozen_by`, `first_full_freeze_in_tx`), à côté
de la pose et de la levée (88-1a) ; `Lecture` reste dans `journal_entries.rs`, rendue `pub(crate)`. Alternative
écartée : un module `freezes` propre au dépôt. Réversible : oui (déplacement).

**C-1b-10 — Lettrage et réaffectation : `attempted` est la date de la première écriture gelée complètement, dans
l'ordre des lignes du groupe (`id` croissant) ou des écritures qui changeraient.** Déterministe ; le compte nommé
est celui d'`entry_freeze` (le plus petit numéro). Réversible : oui.

**C-1b-11 — Le `failed[]` d'`ACCOUNT_FROZEN` porte exactement les `details` HTTP, sans `projectId`** (à la
différence de `PERIOD_LOCKED`) : un seul constructeur des `details` (`errors::account_frozen_details`) pour la
réponse et les lots. Réversible : oui (additif).

**C-1b-12 — Le texte de la prévision du délettrage est une clé propre et générique (`error-lettering-account-frozen`)**
— la prévision ne porte que le code, le refus du serveur nomme compte et borne. Réversible : oui.

**C-1b-13 — Le libellé du lot (`reconciliation-failed-account-frozen`) ne lit pas `level`** : une création est
refusée aux deux niveaux, le texte « aucune écriture ne peut y être datée » vaut pour les deux. Réversible : oui.

**C-1b-14 — Les sites frontend qui traitent `PERIOD_LOCKED` par son code retombent sur le message du serveur pour
`ACCOUNT_FROZEN`** (déjà traduit, compte et borne en forme suisse), sauf `editRefusalOutcome` (`stay`, prescrit), le
`switch` du formulaire d'écriture (bras explicite), la table des lots et la prévision du délettrage. Liste au Change
Log de la fiche. Réversible : oui.

*Correction de C-1b-14 (revue de code P1, M1) : le repassage en brouillon d'une facture fournisseur ne retombait pas
sur le message du serveur ; il a désormais son message propre (`ACCOUNT_FROZEN`, compte et borne).*

## 88-2

**C-2-1 — Une seule ligne pour les deux gels d'exercice** dans la table (exercice clos, exercice postérieur clos :
même verdict, même levée) ; six causes, trois gestes (validation P1).

**C-2-2 — Pour les écrivains du journal, tout verdict autre que `Allowed` est un refus** : ils n'ont aucun canal
d'accusé ; l'accusé n'existe que pour les gestes d'attributs qui le portent déjà (réaffectation analytique, 36-16a)
(validation P1).

**C-2-3 — Le lettrage manuel ne lit que les gels de compte, et seulement `Refused`** : sa règle de période (au moins une
ligne ouverte) reste la sienne ; appliquer `OtherAttributes` aux gels de période l'aurait durci (validation P1).

**C-2-4 — `modificationBlockedBy` reçoit une quatorzième valeur, `ACCOUNT_FROZEN_FULL`** (avant `PERIOD_LOCKED`) ; le
gel des montants n'est pas un motif de lecture seule (validation P1).

**C-2-5 — La cause d'un gel est structurée `{ code, label, details }`**, pour que l'écran forme la date en forme suisse
(validation P1).

**C-2-6 — `editPermission` sur le seul `GET` détail d'une écriture**, absent de la sortie MCP (inchangée) (validation P1).

**C-2-7 — La réaffectation garde son rang et sa source d'accusé** (l'exposition aux périodes closes) ; le gel complet
s'y ajoute par la fonction (validation P1).

**C-2-8 — La cause d'un refus d'écrivain se choisit au rang** (`writer_refusal` : premier gel au rang dont le verdict
n'est pas `Allowed`) ; l'écran rend le plus strict selon `edit_permission` ; l'écart est écrit et testé (validation P2).

**C-2-9 — Au rang précoce du `PUT`, le geste jugé est `OtherAttributes`** (les lignes d'avant ne sont lues qu'à
l'étape 6-bis ; ne pas avancer cette lecture) (validation P2).

**C-2-10 — Une fonction unique `modification_state` pour l'écran** ; `modification_blocker` en devient l'enveloppe
(validation P2).

**C-2-11 — `VatReturnFiled` / `VAT_RETURN_FILED` sont des noms provisoires** ; TVA-4.1 les aligne sur
`VAT_RETURN_FROZEN` et `VAT_PERIOD_FILED` de la conception (validation P2).

**C-2-12 — `Gel::LaterFiscalYearClosed` porte `fiscal_year_id`**, qu'exige `DbError::LaterFiscalYearClosed` (validation P3).

**C-2-13 — `writer_refusal(&[Gel], Gesture) -> Option<usize>`, un seul appel sur la tranche des deux états du `PUT`**
(« avant » puis « après »), date tentée en parallèle (validation P3).

**C-2-14 — La réaffectation ne construit que des gels de compte** ; `period_exposure_in_tx` reste inchangée et seule source
de l'accusé (validation P3).

**C-2-15 — Le nom de l'exercice clos est `Option`, lu à l'écran seul** : les requêtes d'exercice des écrivains ne changent
pas (des tests de concurrence les reconnaissent à leur texte) (validation P4).

**C-2-16 — La fonction de dépôt des faits sert l'écran seul**, en mode `Conseil` ; les écrivains lisent les bornes à leur
rang, en mode `Verrouillante` (validation P4).

**C-2-17 — Le lettrage manuel juge le geste `OtherAttributes`** (le gel des montants ne le refuse pas) (validation P4).

**C-2-18 — 88-2 n'est pas découpée** : section « Dérogation règle de splitting » de la fiche, deux séries de commits,
détachement possible en 88-2b (validation P4). Réversible : oui.

**C-2-19 — Les phrases de `editPermission` se rendent dans le bloc `canWrite && !editing`** de la fiche d'écriture,
comme C-15-8-14 (jamais pour le rôle Consultation ni en édition) (validation P5).

**C-2-20 — `ACCOUNT_FROZEN_FULL` et les autres causes de `editPermission` ne s'inscrivent pas aux tableaux de refus
d'`api-external.md`** : ce sont des causes d'écran ; l'erreur HTTP reste `ACCOUNT_FROZEN` (validation P5).

**C-2-21 — La phrase d'écran du gel des montants nomme le journal** (« le journal, le libellé et les projets restent
modifiables », C-1b-8), liée à Q2 (validation P6). Réversible : oui.

**C-2-22 — Le champ de la liste des gels actifs s'appelle `freezes`** (et non `gels`) : le contrat de l'API est en
anglais (validation P6, L5 ; à appliquer à la fiche par la passe suivante). Réversible : oui, avant publication.

*(Développement de 88-2, 2026-12-05.)*

**C-2-23 — `ModificationBlocker::AccountFrozenFull` porte le `Gel` lui-même** (et non `{ account_number }`) : son
`code()` et son `label()` sont ceux de `Gel::code()` / `Gel::label()`, écrits une fois dans `kesh-core` (AC-6, DRY).
Alternative : un champ `account_number` et une constante partagée. Réversible : oui (interne au dépôt).

**C-2-24 — Les textes d'écran disent « comptes analytiques », non « projets »** : la fiche (« Seuls le journal, le
libellé et les comptes analytiques restent modifiables »), le formulaire et le manuel suivent la garde G25 de
`textes_coherents.rs` ; la fiche et C-2-21 écrivaient « projets ». Réversible : oui.

**C-2-25 — Noms internes** : la conversion se nomme `refusal_of` (comme la fiche le proposait), la décision d'un
écrivain `refuse_frozen` (gels de chaque état concaténés, un appel à `writer_refusal`), la lecture des faits de l'écran
`screen_freeze_facts` (privée, `Lecture::Conseil`), les faits du rang précoce `fiscal_year_facts`. `Gel::frozen_by()`
rend le `FrozenBy` d'un gel de compte pour le constructeur unique `freeze_refusal`. Réversible : oui.

**C-2-26 — `accounts::first_full_freeze_in_tx` garde son nom et sa signature** ; sa décision passe par
`gels_from_facts` (gels de compte seuls) et `edit_permission(...).other_attributes == Refused` (AC-4) — un seul point
pour le lettrage manuel (création et dissolution) et la réaffectation. `entry_frozen_by` est supprimée. Réversible : oui.

**C-2-27 — L'E2E de 88-1b `account-frozen-refusal.spec.ts` ouvre le formulaire avant de poser le gel** : sous gel
complet, la fiche n'offre plus *Modifier* (AC-6) ; le refus `409 ACCOUNT_FROZEN` vu au formulaire se teste donc avec
un gel posé pendant la saisie. Réversible : oui.

**C-2-28 — Le manuel range le verrou de période en « autres attributs refusés »** dans son tableau : c'est ce que le
formulaire d'écriture fait (aucun canal d'accusé, AC-1 bis) ; l'accusé n'existe que pour le changement de compte
analytique d'une facture, dit en une phrase sous le tableau. Le tableau omet la colonne TVA (aucun geste de TVA n'existe
encore à l'écran) et le décompte déposé (TVA-4). Réversible : oui.

**C-2-29 — Le formulaire fige les champs dès que `editPermission.amounts` n'est pas `allowed`** (en pratique le gel des
montants, seul cas où *Modifier* reste offert) ; un `editPermission` absent (serveur plus ancien) ne fige rien. La
ligne « Aussi : » s'écrit `i18nMsg('…-others', 'Aussi :')` suivi des phrases, sans variable Fluent. Réversible : oui.

**C-2-30 — `modification_state` lit tous les faits de gel (borne des livres, bornes des comptes) avant le motif**,
même quand l'exercice est clos : quelques lectures de plus, à l'écran seulement, sans verrou ; les écrivains ne
changent pas de lectures. Réversible : oui.

## Questions produit

**Q1 (88-1b)** — Sous gel complet, le lettrage automatique d'un règlement ou d'une contre-passation qui touche une
ligne gelée est permis (C-1b-1) ; seul le lettrage manuel est refusé. La table § 7.2 de la conception dit « autres
attributs refusés ». Proposition retenue en attendant : permis, pour que régler une facture ancienne et contre-passer
une écriture gelée restent possibles.

**Q2 (88-1b)** — Sous gel des montants, changer le journal d'une écriture reste permis (C-1b-8) ; l'écriture change
alors de totaux dans le rapport « Journal ». Proposition retenue en attendant : permis (ce n'est ni un montant, ni un
compte, ni une date).

