# Story 77-10a : Manuel utilisateur, « Import bancaire » en langage clair : importer, profils, doublons, saisie (#1507)

Status: done

*Fiche issue de la scission de la 77-10, **décidée par Guy le 2026-12-09** (Q1 à Q5, réponses par défaut retenues) : la 77-10a porte l'import de fichiers, la 77-10b (`77-10b-prestataires-paiement.md`) les comptes PayPal, Stripe et Wise. Rédigée le 2026-12-09 (Sonnet 5.5), selon le gabarit des fiches 77-17 et 77-23, dans le worktree `kesh-77-10`, branche `story/77-10a-import-bancaire` (partie de
`release/2026-12-11` à `1dda98627`). Epic 77, grand epic par dérogation (porteur : #1507). **Aucune migration, aucun code de production, aucun changement d'API.** Aucune
compilation ni aucun gate lancé pour écrire la fiche : les mesures sont celles de `scripts/langage-clair.py` (lecture seule), les preuves sont des lectures de code citées
dans `77-10a-inventaire-regles.md`. Clé de `sprint-status.yaml` : `77-10a-import-bancaire`.*

## Story

En tant qu'utilisateur qui reçoit ses relevés de banque, je veux savoir comment les importer, lire l'aperçu, éviter les doublons, corriger une erreur d'import et saisir à
la main un relevé sans fichier, afin que mes transactions arrivent à la réconciliation sans surprise.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, afin que le manuel ne promette rien que Kesh ne tient pas.

## Périmètre exact

Les lignes **1-420 et 504-542** de `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex` (U14 de l'epic) : importer un fichier (CAMT.053, CSV), profils CSV, doublons, suppression, rejet partiel, saisie à la main, sections **B1 à B10**.
Les **lignes 421-502 (Wise) et 544-672 (PayPal, Stripe)** ne se réécrivent pas ici : la tâche **T0** les **déménage telles quelles (aux deux retouches de T0 près)** dans un chapitre neuf, `comptes-prestataires.tex` (section « Comptes PayPal, Stripe et Wise »,
étiquette `sec:comptes-prestataires`), avec toutes leurs étiquettes (`sec:comptes-paypal`, `sec:compte-stripe`, `sec:comptes-wise`, `sec:wise-export`, `sec:paypal-telecharger`, `sec:stripe-telecharger`), une ligne `utilisateur/comptes-prestataires`
dans `docs/manual/chapitres.txt` (juste après `utilisateur/import-bancaire`) et son `\input` dans `docs/manual/fr/user-manual.tex` (garde G29). **La 77-10b réécrit ce chapitre.** Motif : aucune étiquette citée de l'extérieur ne casse entre les deux fusions.
Le chapitre déménagé garde son texte ancien, sous un encadré « À revoir » (T0) ; il compile seul.

**Étiquettes à conserver dans `import-bancaire.tex`** (citées ailleurs, vérifié le 2026-12-09) : `sec:import-bancaire` (4 chapitres), `sec:releve-manuel` (5), `sec:supprimer-import` (2), `sec:import-dans-kesh` (1, plan-comptable : tombe sur B1),
`sec:import-csv` (1, comptes-bancaires : tombe sur B6), `sec:doublons-kesh` (1, faq-et-depannage : B3) ; sans renvoi extérieur, gardée : `sec:import-csv-profil`. Les trois étiquettes `sec:comptes-paypal` (4), `sec:comptes-wise` (2), `sec:compte-stripe` (2) passent au chapitre neuf.

Plus : l'annexe « Ce qui a changé, version par version » (`utilisateur/annexes.tex`, mentions retirées dans la fenêtre des quinze dernières versions) ; **une ligne** dans la note « chapitres réécrits » ; `77-10a-inventaire-regles.md`.

**Hors périmètre** : le rapprochement, les règles d'affectation, le motif des refus d'annulation (77-11) ; la tuile du tableau de bord (77-4) ; l'archivage et la clôture d'un compte (77-8) ; le multi-devises (77-7) ; les prestataires (77-10b).

## Contexte relevé (à `1dda98627`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure docs/manual/fr/chapitres/utilisateur/import-bancaire.tex --lignes 1-420` puis `--lignes 504-542`) : 250 phrases (216 + 34), **83 au-dessus du seuil** (70 + 13), plus longue 59 mots (ligne 280),
  5 paragraphes de plus de cinq phrases (4 + 1) ; 3 termes à éviter (« relance », ligne 238 ; « encaissement », lignes 159 et 161) ; erreurs de structure : sous-sections sans partie, `\subsubsection`, `\paragraph` (compte exact à la mesure avant de T2). Les lignes des prestataires (421-502, 544-672 : 267 phrases, 129 au-dessus du seuil, plus longue 102 mots, 3 « encaissement ») passent à la 77-10b.
- **Mentions de version et d'issue dans le corps** (recomptées le 2026-12-09, `grep -noE`) : **13 versions** (0.17.4 ×4, 0.17.5 ×3, 0.17.2, 0.12.1, 0.13.2, 0.19.0 ; les trois 0.24.0 des lignes 592, 656 et 660 passent à la 77-10b) et **4 issues**
  (#710, #233, #922, #915). Tout sort du corps (guide, point 13). Les versions de l'annexe se lisent à l'étape 0.
- **Bilan de l'inventaire** (`77-10a-inventaire-regles.md`, recompté par script) : **112 lignes** (R001-R112), toutes de cette story ; les 62 règles des prestataires sont dans `77-10b-inventaire-regles.md`. Voir le fichier pour la ventilation par classe.
- **Captures** : trois, `import-camt.png`, `import-csv.png`, `import-doublons.png`, toutes en tête de sous-section (hors partie « mise en œuvre ») et marquées `TODO capture`.

## Promesses, affirmations douteuses et omissions trouvées

Une promesse fausse se retire dans la story qui la trouve, sans issue (CLAUDE.md, décision de Guy du 2026-12-05).

| # | Texte actuel | Pourquoi | Sort |
|---|---|---|---|
| P1 | « L'import bancaire est l'étape clé pour **automatiser** votre comptabilité » (R001) | **promesse non tenue** : l'import ne crée aucune écriture ; elle naît du rapprochement | retiré |
| P2 | « Les autres relevés en devise sont prévus pour une version ultérieure (#233) » (R112) | **promesse** : la documentation ne dit que ce que Kesh fait ; #233 est ouverte | retiré ; « Kesh importe en francs suisses seulement » |
| P3 | « La plupart des banques suisses le proposent, pas toutes : certaines ne proposent que le CSV ou le MT940 » (R005) | affirmation sur des tiers, aucun code | retirée |
| P4 (77-10b) | « Aucune limite de durée (un début plus de trente ans en arrière est refusé) » (Stripe, R307) | **imprécise** : la durée est libre, mais le début a un plancher à trente ans, qui sert à refuser une date absurde (`api/stripe/mod.rs:85-91`) | précisée : « la durée est libre ; le début ne peut pas précéder de trente ans » |
| P5 | « Ce profil importe le fichier d'UBS **tel quel** » (R068) | nom de banque (guide, point 14) ; la preuve est un test local sur un fichier réel, hors CI, jamais rejoué dans le dépôt (`imp/../tests/ubs_fichier_reel.rs`) | Q2 |
| P6 | « Conseil : importez au moins une fois par semaine » (R111) ; « selon le navigateur, il recalcule ou l'envoi échoue » (R077) ; « la date de comptabilisation est celle que porte l'écriture » (R070) | conseil ou fait de tiers sans code | retirés ou réduits |
| P7 (77-10a T0 ; 77-10b P2) | « L'écran d'annulation ne le dit pas encore » (Wise, R412) | « pas encore » promet un correctif | retiré |
| P8 | « dans cette version » (R059, ligne 161 ; R073, ligne 208 ; trois fois dans le PDF) | mention de version déguisée : le corps décrit la dernière version | retiré |
| P9 (77-10a T0 ; 77-10b P3) | l'exemple `FEE-TRANSFER` du filtre « Type chez le prestataire » (R225, ligne 590) | **faux** : une ligne `FEE-` est toujours un frais, jamais une règle (`kesh-reconciliation/src/wise.rs:50`, `provider_review.rs:231-232`) ; issue ouverte #1665 | retiré dans cette story ; la PR citera #1665 |

**Règles du code absentes du chapitre** (16, R023-R030, R046, R050, R054, R065-R067, R083, R107 ; la fiche les écrit en partie (c)) : droits (Comptable et Administrateur importent ; Consultation
lit) ; taille maximale 10 Mio (`KESH_BANK_IMPORT_MAX_MB`) ; format reconnu par l'extension (`.xml`, `.csv`, `.txt`) ; un CAMT.053 se choisit par l'IBAN du compte, un compte sans IBAN le
refuse, les autres relevés du fichier sont ignorés ; versions 001.04 et 001.08 ; écart de clôture toléré : un centime ; compte clos, archivé ou prestataire refusé ; cent lignes invalides
affichées au plus ; nom de profil unique par société ; séparateurs distincts ; indices de colonnes distincts ; formats de montant (apostrophe, espaces, ordre des séparateurs) ; années de 1000
à 9999 ; droits sur les profils ; numéro de relevé de 255 caractères, soldes de treize chiffres sans séparateur de milliers ; fichier « déjà importé » reconnu par son contenu et non son nom.

## Décisions de la fiche (à confirmer par la validation)

- **F1 — Plan.** Gabarit en trois parties (`\keshdebuttroisparties`, `\keshconcept`, `\keshmiseenoeuvre`, `\keshregles`, `\keshfintroisparties`), un concept par section, aucune citation de version
  ni d'issue, aucun `\subsubsection` ni `\paragraph`.

  | # | Section | Contenu |
  |---|---|---|
  | B1 | Importer un relevé bancaire | formats (CAMT.053, CSV, saisie), MT940 non lu, étapes, extension, 10 Mio, IBAN et versions, comptes refusés, droits, un enregistrement à la fois par compte (5 s), *Imports précédents* |
  | B2 | Lire l'aperçu et confirmer les avertissements | **tableau** « avertissement, cause, ce qu'il faut faire » (fichier déjà importé, lignes invalides, encodage, solde incohérent à un centime, devise bloquante, relevé XML refusé ; les lignes invalides renvoient à B9) |
  | B3 | Les doublons | empreinte, ignorer ou importer quand même, fichier déjà importé par son contenu, relevé non relisible refusé, ligne qui ressemble, référence vide |
  | B4 | Un exemple de profil pour un CSV à préambule | tableau de réglages et « pourquoi 9 et non 10 » ; sans nom de banque (Q2) |
  | B5 | Supprimer un import | où, qui, quand, ce qui part, ce qui reste, compte clos ; refus d'annulation par renvoi (77-11) |
  | B6 | Créer un profil bancaire | champs, bornes, nom unique, expression invalide, droits |
  | B7 | Régler le sens des montants et les lignes ignorées | sens des débits, trois refus, ligne à ignorer, formats de montant, années |
  | B8 | Importer un CSV avec un profil | étapes, auto-détection, recalcul, profil ou compte modifié ailleurs, colonne Devise, CHF supposé |
  | B9 | Les lignes invalides | rejet partiel, cent erreurs affichées, jamais partiel pour signe, devises |
  | B10 | Saisir un relevé à la main | étapes, soldes (les deux ou aucun), vérifier, équilibre exact, avertissements, corriger, passage au CAMT, limites (**compte en devise refusé, sauf un compte PayPal, Stripe ou Wise**) ; **un compte de prestataire n'est pas proposé à la saisie** (renvoi : son relevé s'importe par sa page, `bank_statements_manual.rs:471`) ; **réponse perdue : une règle** (Q4) |

- **F2 — Les refus voisins vont dans un tableau** (`keshrefus`, guide, point 15) : B2 (avertissements), B7 (trois refus de signe), B10 (avertissements de la vérification), et les motifs « à examiner » de
  PayPal, Stripe et Wise (douze motifs Wise, sept PayPal et Stripe). Les paragraphes de 20 à 28 phrases (« Écrite une seule fois », « Annuler ») deviennent des listes de cinq ou six règles.
- **F3 — Cas rares** (CLAUDE.md, décision du 2026-12-04) : la **réponse perdue** de la saisie (dix puces, 45 lignes) devient une règle (« ouvrez la liste des relevés avant de recommencer ») ; le détail
  des 14 s et 30 s sort (R092) ; l'identifiant de plus de 255 caractères (R105), est un angle mort (section ci-dessous).
- **F4 — Noms de services et de banques** (guide, point 14) : le nom d'une banque sort (R068). PayPal, Stripe et Wise **nomment des écrans et des cases** (*Mensuel* → *PayPal*, case *Compte Wise*) :
  ils s'écrivent comme libellés d'écran, jamais comme recommandation. La garde G26 ne tranche pas : aucune empreinte de ces noms, et « ubs » est sous la longueur minimale ; **Q3** revient au guide et à Guy.
- **F5 — Renvois, jamais de doublon** : le motif des refus d'annulation, le message du compte non lié, la tuile du tableau de bord, l'archivage d'un compte, les règles d'affectation, le compte de
  conversion (R013, R036, R039, R040, R085, R225ᵇ, R403ᵇ). Aucun `\ref` vers un chapitre d'un autre manuel.
- **F6 — Marqueurs** : une règle possédée porte `% R###` (plage de l'inventaire : R001-R199) ; un renvoi n'en a pas. `structure` compte les marqueurs ; ils égalent les
  lignes « garde » de l'inventaire.
- **F7 — Captures** : trois captures à reprendre, chacune dans la partie (b) de sa section, une par tâche : `import-camt.png` (aperçu d'un CAMT.053, section B1), `import-csv.png` (le formulaire de profil,
  section B6), `import-doublons.png` (l'avertissement, section B3). Base de démonstration, thème clair, données inventées. Aucune capture d'un relevé réel.

## Scission décidée

Guy a retenu la scission le 2026-12-09 (Q1). La 77-10a porte B1 à B10 (112 règles) et **déménage verbatim** les prestataires dans un chapitre neuf ; la 77-10b réécrit ce chapitre (62 règles). **La 77-10b dépend de la 77-10a** (le chapitre neuf et ses étiquettes).
`\keshfintroisparties` se place après B10 dans `import-bancaire.tex` ; le chapitre déménagé n'est pas encore en trois parties.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-11** (Réconciliation, Lettrage) | le refus d'annulation d'un rapprochement et ses remèdes (R036, R041) ; *Déjà comptabilisée* (`sec:deja-comptabilisee`, « depuis la 0.24.0 », citée ici trois fois) ; règles d'affectation (R225ᵇ) ; le message du compte non lié (R013) | renvois textuels ; la 77-11 possède ; la 77-10b possède ce qui est propre aux pages PayPal, Stripe et Wise |
| **77-8** (Comptes bancaires) | archivage d'un compte à transactions, clôture, création d'un compte PayPal, Stripe ou Wise (R040, R201-R207ᵇ, R302ᵇ, R402ᵇ) | renvoi ; les cases du formulaire de compte sont décrites ici seulement dans leur effet sur l'import |
| **77-4** (Tableau de bord) | tuile *Relevé du…*, solde de clôture (R003, R039, R085) | renvoi |
| **77-7** (Exercices, multi-devises) | compte de conversion, cours mensuel retenu, écritures en devise (R403ᵇ, R408ᵇ) | renvoi |
| **77-14** (Traçabilité) | libellés d'audit `bank_import.deleted`, `bank_import.entered_manually` (R038, R097) | relever les libellés au catalogue ; renvoi |
| `plan-comptable.tex:47` et `comptes-bancaires.tex:89` | `sec:import-dans-kesh` (« l'import exige… », lien compte-plan comptable) tombe sur **B1** (étapes d'import) ; `sec:import-csv` (profil d'import d'un compte de carte) tombe sur **B6** (créer un profil) | étiquettes déplacées sur ces sections ; vérifier au PDF que le renvoi dit toujours la bonne chose |
| `conseils-d-utilisation-au-quotidien.tex:24` | « Importez les relevés… » : renvoi à `sec:import-bancaire` ; redit la règle de fréquence que Q5 retire | vérifier avec Q5 ; renvoi à la 77-2 |
| **77-7** (Multi-devises) | `comptabilite-multi-devises.tex:78` limite à PayPal l'exception de lien d'un compte en devise, alors que `bank_accounts.rs:505-512` l'étend à tout prestataire (promesse fausse : corrigée dans cette story, T6) | la 77-7 est informée ; la phrase se corrige ici |
| Issues ouvertes | **#1665** (exemple `FEE-TRANSFER` faux : retiré ici du manuel ; la PR la cite en `refs` seulement et ne la ferme pas, car le même exemple reste dans l'aide de l'écran, `messages.ftl` des quatre langues et `RuleFormModal.svelte:256`) ; **#837** (période déjà saisie à la main non signalée par l'import : R098) ; **#1367** (réponse perdue suivie d'un second clic : Q4) ; **#1888** (entrées PayPal, Wise, Stripe du menu même sans compte : R202ᵇ) ; **96-2** (Epic 96, versement de prestataire écrit deux fois, sorti vers la v0.27.0 : R226ᵇ, R314ᵇ) | citées au Dev Agent Record ; aucune ne se ferme ici sauf #1665 par la PR |
| Chapitres qui citent le chapitre | 9 étiquettes citées de l'extérieur (liste du périmètre) ; `comptes-bancaires.tex:83-89` et `faq-et-depannage-utilisateur.tex:27-32` répètent la saisie manuelle et le relevé non relu | les étiquettes se gardent ; les deux répétitions sont relevées pour les fiches 77-8 et 77-15 |
| **Epic 96 / Epic 98** (écrans) | les chemins de menu *Importer des relevés* et *Profils bancaires*, les libellés de la page | à l'étape 0, relire `sprint-status.yaml` ; si un libellé change, le catalogue fr-CH fait foi |

## Critères d'acceptation

- **AC1 — Aucune règle sans preuve.** Chaque règle possédée figure à l'inventaire avec son fichier et sa ligne ; **zéro ligne « à relever »** à la fin de l'étape 0 ; le nombre de marqueurs égale celui des lignes « garde ».
- **AC2 — Les promesses n'existent plus.** P1 à P9 : `grep -niE "automatiser|prévus? pour une version|la plupart des banques|aucune limite de durée|tel quel|au moins une fois par semaine|pas encore|cette version|FEE-TRANSFER"` sur `import-bancaire.tex` **et** `comptes-prestataires.tex` (ce dernier : `FEE-TRANSFER|pas encore` seulement) : sur le chapitre
  ne rend que des usages justifiés au Dev Agent Record (les « pas encore » d'état : `import-bancaire.tex:313` et, dans le bloc PayPal déménagé, « n'y est pas encore »).
- **AC3 — Trois parties, langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter (« relance »,
  « encaissement ») ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph`. Mesures avant et après au Dev Agent Record.
- **AC4 — Aucune version, aucune issue.** `grep -nE "[0-9]+\.[0-9]+\.[0-9]+|#[0-9]{2,4}|\\\\#|version~"` : seulement des exemples (dates, soldes, noms de colonnes). Une entrée d'annexe pour chaque mention retirée dans la fenêtre.
- **AC5 — Toute règle visible s'écrit.** Les 16 règles omises sont en partie (c) ; chaque refus (devise, signe, ligne à ignorer, IBAN, taille, compte clos, rapprochement), chaque borne (100, 200 octets, 50, 0 à 20,
  500 lignes, 255, treize chiffres, un centime, 10 Mio, cent erreurs, cinq secondes) et chaque droit est dans un tableau ou une liste.
- **AC6 — Le manuel, PDF compris.** Le PDF régénéré (`make fr`, hors dépôt) est lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : plus de « automatiser », plus de « prévus pour une version ultérieure », aucune
  contradiction avec le code sur les règles B1 à B10 ; les cinq chapitres qui citent le chapitre ne disent rien de contraire (`grep` du symptôme sur `docs/manual/fr`).
- **AC7 — Étiquettes.** Les neuf étiquettes citées de l'extérieur résolvent ; aucune étiquette du manuel ne casse ; aucun `\ref` vers un autre manuel.
- **AC8 — Gardes.** `textes_coherents` vert : G2, G4/G5/G20 (comptes cités), G19 (URL), G25, **G26** (noms de tiers, voir Q3), G29 (liste fermée : aucun chapitre ajouté ou retiré sans mise à jour de `chapitres.txt` et du maître).
- **AC9 — Captures.** Trois captures reprises (F7), de la base de démonstration, légendes d'une phrase, dans la partie (b).
- **AC10 — Compilation.** `make -C docs/manual user` compile hors du dépôt (copie de travail), sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité** dans la branche de story.
- **AC11 — La note.** La note « chapitres réécrits » liste le chapitre.
- **AC12 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; les gardes de texte et la compilation seulement.

## Tâches

- [x] **T0 — Déplacement (première tâche, avant toute réécriture)** : créer `comptes-prestataires.tex` (`\section{Comptes PayPal, Stripe et Wise}\label{sec:comptes-prestataires}`) **par ancres, jamais par numéros de ligne** : de `\subsection{Comptes Wise}` jusqu'à la ligne qui précède `\subsection{Détection des doublons}`, puis de `\subsection{Comptes PayPal}` jusqu'à la fin du fichier ; retirer ces blocs d'`import-bancaire.tex` ; poser la ligne de `chapitres.txt` et l'`\input` de `user-manual.tex` ; vérifier que les neuf étiquettes citées résolvent et que G29 passe. **Seules retouches permises au texte déménagé** : retirer l'exemple `FEE-TRANSFER` (ligne 590 d'origine, P9, #1665) et la ligne « pas encore » de Wise ; poser en tête du chapitre neuf un encadré « À revoir » jusqu'à la 77-10b. Commit.
- [x] **T1 — Étape 0** : relever les 8 lignes « à relever » de l'inventaire (surtout `provider_accept.rs`, `wise.rs`, `paypal.rs`, `stripe.rs`, `bank_accounts.rs`) ; relire `sprint-status.yaml` et les fichiers d'epic de `main`
  (Epics 94 à 98 : libellés d'écran) ; relever au catalogue fr-CH les libellés d'audit et les messages cités ; fixer la fenêtre de l'annexe ; relire G26 (`textes_coherents.rs`) pour confirmer ce qu'elle refuse.
- [x] **T2 — B1 à B3**, une section à la fois ; B3 reprend `sec:doublons-kesh` et l'ancienne sous-section « Détection des doublons » (lignes 504-531) est supprimée du fichier ; mesure et commit après chacune ; `\keshdebuttroisparties` en tête.
- [x] **T3 — B4 à B6**, commit.
- [x] **T4 — B7 à B10**, commit.
- [x] **T5 — Annexe et note** : entrées de l'annexe pour les mentions retirées, ligne de la note « chapitres réécrits », inventaire final (marqueurs et décomptes recomptés), commit. *(`\keshfintroisparties` se place après B10 ; B3 a repris `sec:doublons-kesh` à la tâche T2.)*
- [x] **T6 — Manuel** : **corriger** dans `comptabilite-multi-devises.tex:78` la phrase qui limite à PayPal l'exception du lien d'un compte en devise à un compte bancaire (« PayPal, Stripe ou Wise » ; étiquettes inchangées : `bank_accounts.rs:505-512`) ; puis relever dans les autres chapitres les règles redites que ce chapitre possède désormais (`comptes-bancaires.tex`, `faq-et-depannage-utilisateur.tex`, `tableau-de-bord.tex`,
  `exercices-comptables.tex`, `reconciliation-bancaire.tex`) pour les fiches 77-4, 77-8, 77-11 et 77-15 ; aucune modification de leur texte ; **relevé confié à la 77-10a seule**, la 77-10b réécrit ce que le relevé lui désigne ; commit.
- [x] **T7 — Captures** (F7), gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC6) ; poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, par la place de la station et `scripts/mem-guard.sh` : entre deux étapes `cargo nextest run -E 'binary(textes_coherents)'` ; `make -C docs/manual user` sur une copie de travail ; au dernier
commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Le story file n'écrit que ce qui a tourné. Revue : `bmad-code-review`, règle d'itération (contexte frais, modèles alternés, axes
déclarés), prompt citant `docs/manual/guide-de-redaction.md` et le manuel utilisateur **PDF compris**, aplati avant de greper. Prompt de la validation P1 : `77-10a-validate-prompt-p1.md`.

## Angles morts assumés

Cas rares qui ne faussent ni les comptes ni les données (CLAUDE.md, décision du 2026-12-04) : un identifiant de plus de 255 caractères tronqué sur une base sans mode strict (R105) ; une ligne d'espaces comptée comme ligne à ignorer, à vérifier au test (R052) ;
une écriture passée à la main et non rattachée, que Kesh ne voit pas.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel utilisateur : le chapitre « Import bancaire » est réécrit en langage clair, section par section.
- Le chapitre ne promet plus d'« automatiser la comptabilité » ni de relevés en devise « pour une version ultérieure » ; il ne nomme plus de banque.
- Il dit ce que le code fait et que le chapitre taisait : formats et versions lus, taille maximale, droits, choix du relevé par l'IBAN, tolérance d'un centime, bornes d'un profil et d'un relevé saisi.

## Questions pour Guy : tranchées le 2026-12-09

Guy a retenu toutes les réponses par défaut le 2026-12-09.

- **Q1 — Scinder le chapitre** : **oui** ; 77-10a (importer, profils, doublons, suppression, saisie) et 77-10b (PayPal, Stripe, Wise, chapitre neuf).
- **Q2 — L'exemple « profil UBS »** : section B4 « Un exemple de profil pour un CSV à préambule », sans nom de banque ni « tel quel ».
- **Q3 — PayPal, Stripe, Wise** : restent comme libellés d'écran, jamais en recommandation (relève de la 77-10b ; la phrase au guide reste à décider). *Annotation du 2026-12-10 : « la phrase au guide » vise le guide de style, non le manuel ; la décision de Guy ne demande aucune phrase au manuel du chapitre 77-10a, qui cite PayPal, Stripe et Wise seulement comme libellés d'écran et ne les recommande nulle part (`import-bancaire.tex:50, 380, 403`). Il n'y a donc rien à appliquer dans ce chapitre ; la question du guide relève de la 77-10b.*
- **Q4 — Cas rares de la saisie** : la procédure « si la réponse se perd » devient une règle.
- **Q5 — Conseil de fréquence** : retiré.

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `import-bancaire.tex`, `comptes-prestataires.tex` (neuf, déménagement), `chapitres.txt`, `user-manual.tex`, la note de `a-propos-de-ce-manuel.tex` (une ligne), `utilisateur/annexes.tex` (entrées de l'annexe), `77-10a-inventaire-regles.md`, trois captures hors dépôt
(`kesh-gate-logs/`). Dix sections pour un chapitre : la scission est décidée.

### Ce qui doit rester vrai

- Les neuf étiquettes citées de l'extérieur ; `docs/manual/chapitres.txt` et les `\input` de `user-manual.tex` inchangés tant que Q1 n'a pas retenu un chapitre neuf (G29).
- Aucun numéro d'issue, aucune mention de version dans le corps ; aucun nom de banque.
- Aucune donnée réelle : ni IBAN, ni solde, ni ligne d'un relevé réel ; exemples inventés seulement (IBAN fictifs, « Acme SA »).

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, `utilisateur/facturation.tex` (modèle), `77-23-admin-monitoring-conformite.md` et `77-17-admin-prerequis-installation.md` (fiches modèles),
`crates/kesh-api/src/routes/{bank_imports,bank_profiles,bank_statements_manual,bank_import_fingerprint,wise_imports,wise,paypal,stripe,provider_accept}.rs`, `crates/kesh-import/src/{csv,camt053,paypal,stripe,wise}`,
`crates/kesh-core/src/bank_imports.rs`, `crates/kesh-reconciliation/src/{wise,provider_review}.rs`, `crates/kesh-core/src/bank_imports/manual.rs`, `frontend/src/lib/features/bank-import/`, `crates/kesh-i18n/locales/fr-CH/messages.ftl`.

## Dev Agent Record

Développement du 2026-12-09 (Opus 5.5, `bmad-dev-story`), branche `story/77-10-import-bancaire`. Journaux, script et sources des captures : `kesh-gate-logs/s77-10a/`.

### Étape 0

- Fusion de `origin/main` (`8e3f5acb4`) : conflits dans `CHANGELOG.md`, `CLAUDE.md`, `kesh-style.sty` (résolus par la résolution mémorisée, identiques à `origin/main`) et trois PDF (`admin-manual.pdf`, `marketing-brochure.pdf`, `user-manual.pdf`, repris de `origin/main` : aucun PDF ne se commite dans la branche). Aucun conflit dans un `.tex` ni dans du code.
- Relecture contre l'arbre fusionné : `git diff HEAD^1 HEAD` est vide sur `bank_imports.rs`, `bank_statements_manual.rs`, `crates/kesh-import`, `crates/kesh-core/src/bank_imports*`, `frontend/src/lib/features/bank-import`, `messages.ftl`, `lib.rs`, `+layout.svelte`, `bank_profiles.rs`, les dépôts `bank_imports` et `bank_accounts`, `bank_accounts.rs`, `config.rs` : aucune ligne citée n'a bougé. Les libellés d'écran de la fiche valent donc encore (`Quotidien` → `Importer des relevés`, `Administration` → `Profils bancaires`).
- Les 8 lignes « à relever », lues :
  - R042 : `reconciliation.rs:1646, 1668` (« absente, supprimée » : `BANK_TRANSACTION_NOT_FOUND`, rendu dans `failed[]`).
  - R052 : `parser.rs:213-217`, doc du module (lignes 15-22) : seule la ligne vide (aucun caractère) est sautée ; le chapitre n'affirme que cela, la ligne d'espaces reste un angle mort (non écrite).
  - R074 : `BankImportUpload.svelte:223` (`resetConfirmations()` dans `runPreview`) et `:166-172`.
  - R076 : `BankImportUpload.svelte:136-148` (`loadProfiles` remet `bankProfileId` à `null` si le profil a disparu).
  - R078 : `BankImportUpload.svelte:194-208` (`reset()` ne touche pas `bankProfileId`).
  - R095 : `manual-statement.ts:256-258` (`canVerify` : compte, `periodFrom` et `periodTo` valides).
  - R103 : `bank_imports.rs:2147-2149` (`new_txs.is_empty()` rend `Ok`, relevé sans ligne non refusé) et `:1150-1171` (« déjà importé » d'abord).
  - R105 : retiré du corps, angle mort déclaré (fiche).
- `sprint-status.yaml` : les Epics 94 à 98 ne changent aucun libellé de l'écran d'import (aucune ligne de `messages.ftl` ni de `+layout.svelte` modifiée).

### Questions de Guy (2026-12-09)

Appliquées comme tranchées : scission 77-10a/77-10b ; B4 sans nom de banque ; PayPal, Stripe et Wise ne figurent que comme libellés d'écran ou noms de pages dans le texte de la 77-10a ; « si la réponse se perd » réduite à une règle ; conseil de fréquence retiré.

### Ce qui a tourné

- `python3 -I scripts/langage-clair.py mesure|glossaire|structure docs/manual/fr/chapitres/utilisateur/import-bancaire.tex --label sec:import-bancaire`. **Avant** (lignes 1-420 et 504-542) : 250 phrases, 83 au-dessus du seuil, plus longue 59 mots, 5 paragraphes de plus de cinq phrases, 3 termes à éviter, erreurs de structure. **Après** : 362 phrases, **0** au-dessus du seuil, plus longue 25 mots, **0** paragraphe de plus de cinq phrases, **0** terme à éviter, 10 sous-sections, 0 erreur de structure, **99 marqueurs** égaux aux 99 lignes « garde » de l'inventaire (recompté par script : ensembles identiques).
- `cargo nextest run --no-fail-fast -E 'binary(textes_coherents)'` : 49 sur 49 verts, sur le texte final (un premier passage rouge sur G4, « 9999 », corrigé : « années à quatre chiffres, sans zéro en tête »). Gate ciblé seulement ; ni gate complet ni E2E (AC12).
- `make user` sur une copie de travail hors dépôt (3 passes, stable) : 0 `undefined reference` ; 37 `Overfull \hbox` de paragraphe contre 40 sur `origin/main` (aucun nouveau, trois de moins). Aucun PDF commité.
- PDF aplati (`pdftotext … | tr '\n' ' ' | tr -s ' '`) : dans le chapitre, plus de « automatiser », « version ultérieure », « UBS », « tel quel », « cette version », aucun numéro de version ni d'issue. Les mêmes mots subsistent dans d'autres chapitres (rédaction ancienne : fiches de leurs chapitres) ou dans `comptes-prestataires.tex` (déménagé, 77-10b).
- AC2 : `grep -niE "automatiser|prévus? pour une version|la plupart des banques|aucune limite de durée|tel quel|au moins une fois par semaine|pas encore|cette version|FEE-TRANSFER"` : vide sur `import-bancaire.tex`. Sur `comptes-prestataires.tex`, `FEE-TRANSFER|pas encore` : quatre « pas encore », tous d'état (lignes 55, 140 et 208 : « une écriture passée à la main et pas encore rattachée » ; ligne 118 : « une transaction plus récente n'y est pas encore »). `FEE-TRANSFER` et la phrase « L'écran d'annulation ne le dit pas encore » sont retirés.
- AC4 : `grep -nE "[0-9]+\.[0-9]+\.[0-9]+|#[0-9]{2,4}|\\\\#|version~"` : vide sur `import-bancaire.tex`.

### Ce qui a été fait

- **T0** : `comptes-prestataires.tex` (`\section{Comptes PayPal, Stripe et Wise}`, `sec:comptes-prestataires`), déménagé par ancres, avec les six étiquettes ; ligne dans `chapitres.txt`, `\input` dans `user-manual.tex` ; encadré « À revoir » (`keshwarning` titré). Seules retouches : l'exemple `FEE-TRANSFER` (#1665) et la phrase « pas encore » de Wise. Les neuf étiquettes citées de l'extérieur résolvent (compilation sans `undefined`).
- **T2 à T4** : B1 à B10 en trois parties, un concept par section, gabarit de `facturation.tex`. Étiquettes gardées : `sec:import-bancaire`, `sec:import-dans-kesh` (B1), `sec:doublons-kesh` (B3), `sec:supprimer-import` (B5), `sec:import-csv` (B6), `sec:import-csv-profil` (B8), `sec:releve-manuel` (B10) ; neuves : `sec:apercu-avertissements` (B2), `sec:profil-exemple` (B4), `sec:sens-montants` (B7), `sec:lignes-invalides` (B9). Les trois tableaux de refus et d'avertissements (B2, B7, B9, B10) emploient `keshrefus`, les intitulés de B10 redéfinis localement (« Avertissement », « Cause »).
- **T5** : annexe (entrée de la 0.19.0 : seule mention retirée dans la fenêtre des quinze dernières versions, 0.17.8 à 0.26.0 ; les 0.17.2, 0.17.4, 0.17.5, 0.13.2 et 0.12.1 sont sorties de la fenêtre), ligne « Import bancaire » dans la note de `bienvenue-dans-kesh.tex` (`sec:bienvenue`).
- **T6** : `comptabilite-multi-devises.tex` : « sauf au compte bancaire d'un compte PayPal, Stripe ou Wise ». Redites relevées, texte non modifié : `comptes-bancaires.tex:83-89` (saisie mensuelle et CSV d'un compte de carte : 77-8), `faq-et-depannage-utilisateur.tex:27-32` (relevé non relu et saisie : 77-15), `tableau-de-bord.tex:160-161` (relevé repris, solde de clôture : 77-4), `exercices-comptables.tex:47` (relevés de fin d'exercice : 77-7), `conseils-d-utilisation-au-quotidien.tex:24` (« Importez les relevés… » : renvoi sans règle de fréquence, rien à changer). `reconciliation-bancaire.tex` ne redit aucune règle de ce chapitre.
- **T7** : trois captures reprises, base jetable `kesh_77_10a` (créée puis supprimée par le script), thème clair, données inventées (IBAN d'exemple, « Banque Exemple », « Acme SA »), `docs/manual/fr/screenshots/import-camt.png` (aperçu d'un CAMT.053, B1), `import-doublons.png` (transactions qui chevauchent un import précédent, B3), `import-csv.png` (début du formulaire de profil, B6).

### Clôture (2026-12-10)

Revue de code close : P1 (Opus) 0/0/2/18, P2 (Sonnet) 0/0/0/4, P3 ciblée (Haiku) 0/0/0/3, LOW corrigés. Gate de la story (texte seul) : `binary(textes_coherents)` 49 sur 49 verts ; `langage-clair.py` mesure, structure, glossaire sur `sec:import-bancaire` : 0 phrase au-dessus du seuil, 0 erreur de structure, 99 marqueurs, 0 terme à éviter (le chapitre déménagé `comptes-prestataires.tex`, repris verbatim, garde ses écarts : réécrit par la 77-10b) ; `make -C docs/manual user admin` sans référence indéfinie, PDF non commités. `git diff --stat origin/main...HEAD` : seulement `docs/manual/**` (`.tex`, `chapitres.txt`, trois PNG de captures sous `docs/manual/fr/screenshots/`) et `_bmad-output/` ; aucun fichier de code.

### Écarts à la fiche

- **Captures dans le dépôt** : les trois PNG sont aussi copiés dans `docs/manual/fr/screenshots/` (le manuel ne les trouve que là, comme pour la 77-13) ; les sources et le script restent dans `kesh-gate-logs/s77-10a/`.
- `import-csv.png` est partielle (nom, format de date, séparateurs, encodage) : le reste du formulaire montre à l'écran « comme UBS » et « Relevé CSV d'UBS : 9 » (`messages.ftl:1700, 1703, 1707`), un nom de banque que le manuel ne porte pas. À signaler à Guy : ces libellés d'écran relèvent du code, non de cette story.
- **R068** : marqueur posé sur la phrase qui introduit le tableau de réglages de B4.
- **R085** : renvoi (aucun marqueur, comme l'inventaire) ; **R091** : une règle ; **R092**, **R001**, **R005**, **R007**, **R111** : retirés ; **R105** : angle mort.
- Sections de B3 : les trois limites de R104 forment deux puces.
- B9 : les refus « plusieurs devises » et « devise autre que le franc suisse » portent « — » en « Que faire » (aucun remède dans le catalogue ni le chapitre : on n'en invente pas).
- B2 : le refus « XML mal formé » est rangé au tableau des avertissements, bien que ce soit un refus à l'aperçu.

### Issues liées (aucune fermée ici)

#1665 (exemple `FEE-TRANSFER`, retiré du manuel ; la PR la cite en `refs`) ; #837 (période déjà saisie à la main non signalée : R098, écrit au manuel) ; #1367 (réponse perdue puis second clic : R091) ; #1888 (entrées de menu des prestataires : 77-10b) ; 96-2 (versement écrit deux fois, v0.27.0 : 77-10b).

### Fichiers touchés

`docs/manual/fr/chapitres/utilisateur/{import-bancaire,comptes-prestataires,annexes,bienvenue-dans-kesh,comptabilite-multi-devises}.tex`, `docs/manual/fr/user-manual.tex`, `docs/manual/chapitres.txt`, `docs/manual/fr/screenshots/import-{camt,csv,doublons}.png`, cette fiche, `77-10a-inventaire-regles.md`, `sprint-status.yaml`.

## Change Log

- 2026-12-09 : fiche rédigée (Sonnet 5.5), inventaire de 174 lignes (112 + 29 + 15 + 18), 2 promesses non tenues, 5 affirmations douteuses, 16 règles omises, 8 lignes à relever à l'étape 0. Scission proposée (Q1). *(Annotation du 2026-12-09, P3 : 8 lignes de règles ; le 42 comptait la ligne de légende de l'inventaire.)*
  Validation non commencée ; la validation P1 (Opus, complète) est décrite dans `77-10a-validate-prompt-p1.md`.
- 2026-12-09 : validation P1 (Opus) 0/0/4/9, recomptes justes, remédiée en un lot (Sonnet 5.5), chaque prémisse relue au code. MEDIUM : M1 (R099 : l'exception de devise vaut pour tout prestataire, Wise compris, `bank_accounts.rs:505-512, 1069-1080, 1426`), M2 (R225 : exemple `FEE-TRANSFER` faux, P9, #1665), M3 (T4 et T7 : place de `\keshfintroisparties` et de « Détection des doublons »), M4 (P8 « dans cette version », regex d'AC2). LOW : G26 ne tranche pas Q3 (L1), place de `sec:import-dans-kesh` et `sec:import-csv` (L2), en-têtes de l'inventaire et renvois Q (L3), recoupements et issues (L4), scission = choix de taille (L5), B2 renvoie à B9 (L6), P4 précisée (L7), crate `kesh-reconciliation` (L8), R024 borne aussi PayPal, Stripe, Wise (L9). Treize lignes « à relever » relevées (R038, R097, R047, R209, R213, R216, R220, R223, R411, R416 et trois gardes de compte) : 42 restent. Passe P2 complète (Sonnet) : `77-10a-validate-prompt-p2.md`.
- 2026-12-09 : validation P2 (Sonnet) 0/0/1/7, remédiée en un lot (Sonnet 5.5), prémisses relues. MEDIUM M1 : `comptabilite-multi-devises.tex:78` limite à PayPal l'exception de lien d'un compte en devise (faux : tout prestataire, `bank_accounts.rs:505-512`) ; corrigée en T8, recoupement ajouté. LOW : L1 8 lignes « à relever » (décomptes alignés) ; L2 R409 sans nombre, motifs relevés à l'étape 0 dans `messages.ftl` (`wise-review-*`, `provider-review-*`) ; L3 B3 reprend `sec:doublons-kesh`, T4 ne déplace rien ; L4 P8 : « dans cette version » deux fois dans le PDF ; L5 R052 : le chapitre n'affirme que la ligne vide tant qu'aucun test ne prouve espaces et points-virgules ; L6 R068 « garde, B4 (sans nom de banque) » ; L7 B10 garde le renvoi (un compte de prestataire n'est pas proposé à la saisie, `bank_statements_manual.rs:471`). Passe ciblée P3 (Haiku) : `77-10a-validate-prompt-p3-ciblee.md`. *(Annotation du 2026-12-09, P3 : « dans cette version » figure trois fois dans le PDF aplati, dont deux dans ce chapitre ; la phrase de `comptabilite-multi-devises.tex:78` reste à corriger en T8, au développement.)*

- 2026-12-09 : **validation P3 ciblée** (Haiku, commit `30a3c4d05`) : 0/0/1/2. Le MEDIUM est reclassé **faux positif** : `import-bancaire.tex:403` (« PayPal ou Stripe ») est une ligne du chapitre que cette story réécrit, et la fiche la corrige déjà (R099, B10). Les deux LOW de texte sont corrigés par l'orchestrateur, par annotations datées. **Validation terminée** (0/0/4/9 Opus, 0/0/1/7 Sonnet, 0/0/0/2 Haiku après reclassement). Q1 à Q5 restent à Guy.
- 2026-12-09 : **scission décidée par Guy** (Q1 à Q5 tranchées, défauts retenus). La fiche devient 77-10a (B1 à B10, 112 règles), `Status: ready-for-dev` ; les prestataires (62 règles) passent à `77-10b-prestataires-paiement.md`. **Ce qui change de sens** : (1) la 77-10a déménage verbatim les prestataires dans un chapitre neuf (tâche T5, G29, `chapitres.txt`, `user-manual.tex`) au lieu de les réécrire ; (2) les mesures et décomptes de la 77-10a portent sur les lignes 1-420 et 504-542 seulement (13 versions, 83 phrases au-dessus du seuil) ; (3) les validations P1 à P3 se lisaient sur la fiche entière : leurs remèdes restent vrais, leurs prompts sont `77-10a-validate-prompt-*.md`.
- 2026-12-09 : passe ciblée (Sonnet) sur 903139faa, 0/0/2/5, remédiée en un lot, prémisses relues. M1 : le déménagement emportait la promesse `FEE-TRANSFER` (#1665) et « pas encore » sans propriétaire : la tâche de déplacement (T0) les retire et pose un encadré « À revoir », AC2 contrôle aussi `comptes-prestataires.tex`. M2 : déplacement par ancres, premier. L1 : `chapitres.txt` et `user-manual.tex` posés par T0. L2 : restes d'avant la scission retirés (F1, F6, angles morts), tâches renumérotées T0 à T7 (les numéros des lignes ci-dessus restent ceux d'alors). L3 : une seule branche `story/77-10-import-bancaire` pour 77-10a et 77-10b. L5 : le relevé des redites est confié à la 77-10a (T6). Prochaine : passe ciblée Haiku, `77-10a-validate-prompt-p4-ciblee.md`.
- 2026-12-09 : **passe ciblée P4** (Haiku, commit `9f2715c1f`) : 0/0/0/3, tous de texte, corrigés par l'orchestrateur et contrôlés par `grep` : renvois de P7 et P9 à la T0 de la 77-10a ; les identifiants R2xx à R4xx cités ici portent la marque ᵇ (inventaire de la 77-10b) ; AC2 dit où se justifient les « pas encore » d'état. **Validation terminée** pour la 77-10a.
- 2026-12-09 : relevé de la validation P1 de la 77-10b (M1) reporté ici : #1665 en `refs` seulement, jamais fermée par la PR du manuel (l'aide de l'écran porte le même exemple).
- 2026-12-09 : **développement** (Opus 5.5, `bmad-dev-story`), `Status: review`. Étape 0 : `origin/main` fusionné, aucune ligne citée n'a bougé, 8 lignes « à relever » lues. Questions de Guy du 2026-12-09 appliquées : scission 77-10a/77-10b, B4 sans nom de banque, PayPal, Stripe et Wise gardés comme libellés d'écran (la phrase du guide reste à décider, Q3 ; annotation du 2026-12-10 : la phrase « une phrase du guide l'admet » était fausse), « si la réponse se perd » réduite à une règle, conseil de fréquence retiré. B1 à B10 écrites, 99 marqueurs, prestataires déménagés, trois captures, annexe et note, gate ciblé `binary(textes_coherents)` vert. Revue de code à lancer (règle d'itération, modèle différent d'Opus).
- 2026-12-10 : **remédiation de la revue de code P1** (Opus 0/0/2/18 ; remédiée par Sonnet 5.5), prémisses relues au texte et au code. M1 corrigé : FAQ (`\ref{sec:releve-manuel}`), `mise-a-jour-de-kesh.tex` 408, 630, 666 (renvoi seul, titres actuels) ; grep des anciens titres sur `docs/manual/fr`, `website`, `README.md` : plus aucun. M2 corrigé (`BankImportUpload.svelte:136-148` lu). L1 à L15 corrigés (inventaire, renvoi à la tuile, `\ref` des prestataires, annexe 0.19.0 sans PayPal, Stripe ni Wise, arrivés en 0.20.0 selon `CHANGELOG.md:338-355`, règles de B3 et B10 rendues, auto-détection, premier relevé, doublon de règle de devise renvoyé à B9, style). L16 corrigé au Dev Agent Record (la phrase du guide n'existe pas, Q3 reste à décider). L17 : la fiche (Dev Agent Record, ligne « Développement du 2026-12-09 ») dit Opus 5.5 pour le développement, et non Sonnet ; la P1 ayant tourné sur Opus, la P2 doit être Sonnet ; aucune entrée passée réécrite. L18 : « comme UBS » à l'écran, hors périmètre, question posée à Guy. Contrôles : `langage-clair.py` mesure, structure et glossaire, `binary(textes_coherents)`, `make user admin`, PDF aplati relu (voir le compte rendu de l'orchestrateur).
- 2026-12-10 : **revue de code P2** (Sonnet 5.5) 0/0/0/4, LOW corrigés en un lot. L-a : les deux puces R010 disent qu'elles valent avec *Auto-détection* (`import-bancaire.tex:310-311`). L-b : « Aucune tolérance, aucune confirmation possible » (R093, `:391` [annotation 2026-12-10 : lire `:393`]). L-c : la puce R102 porte la règle perdue, « même avec un caractère spécial », avec renvoi à la puce suivante pour l'exception ; une première rédaction à 28 mots a été scindée sous le seuil. L-d : `make user` et `make -B admin` rejoués, PDF aplatis relus (sommaire 14.1 à 14.10, FAQ, manuel d'administration : plus aucun ancien titre ; phrases touchées présentes), aucune référence indéfinie aux `.log` ; PDF restaurés, non commités. `langage-clair.py` mesure (0 phrase au-dessus du seuil, plus longue 25), structure (0 erreur, 99 marqueurs) et glossaire (0 terme à éviter) verts. Q3 : voir l'annotation du 2026-12-10 à la question, aucune phrase au manuel. Non relancé : `textes_coherents`, gate complet, E2E.
- 2026-12-10 : **passe P3 ciblée** (Haiku 5.5, lentille « exactitude des phrases nouvelles », commit `a65ce0c94`) 0/0/0/3 : trois LOW de texte corrigés par l'orchestrateur sans passe de plus (règle des LOW de texte) — inventaire R010 (refus sans profil, profil retenu parmi plusieurs) et R102 (doublon reconnu après reprise), référence `:391` → `:393` annotée. Vérification : `grep -nF` sur les deux lignes d'inventaire et sur l'annotation. **Boucle de revue close** : tendance P1 Opus 0/0/2/18 → P2 Sonnet 0/0/0/4 → P3 ciblée Haiku 0/0/0/3.
- 2026-12-10 : **clôture** de la 77-10a : revue de code close (P1 Opus 0/0/2/18, P2 Sonnet 0/0/0/4, P3 ciblée Haiku 0/0/0/3, LOW corrigés), gate de la story vert (voir « Clôture » au Dev Agent Record), statut `done`, PR ouverte vers `main`. La 77-10b reste `drafted`.
