# Story 77-10b : Manuel utilisateur, comptes PayPal, Stripe et Wise en langage clair (#1507)

Status: drafted

> **En attente de l'Epic 82** (contributeur) : ni validation suivante ni développement avant son entrée dans `main` ou dans la branche de release.

*Fiche issue de la scission de la 77-10, **décidée par Guy le 2026-12-09** (Q1 à Q5, réponses par défaut retenues). Rédigée le 2026-12-09 (Sonnet 5.5) dans le worktree `kesh-77-10`, branche `story/77-10-import-bancaire` (partie de `release/2026-12-11` à `1dda98627`).
Epic 77, grand epic par dérogation (porteur : #1507). **Aucune migration, aucun code de production, aucun changement d'API.** Aucune compilation ni aucun gate lancé : les preuves sont des lectures de code, citées dans `77-10b-inventaire-regles.md`.
**Dépend de la 77-10a** (`77-10a-import-bancaire.md`) : la tâche T5 de la 77-10a crée le chapitre `comptes-prestataires.tex` en y déménageant telles quelles les trois sections ; cette story le réécrit.*

## Story

En tant qu'utilisateur qui tient un compte PayPal, Stripe ou Wise, je veux que le manuel dise comment créer ces comptes, quels fichiers Kesh lit, quoi télécharger et comment rapprocher les transactions, afin de ne jamais écrire deux fois la même écriture.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, afin que le manuel ne promette rien que Kesh ne tient pas.

## Périmètre exact

Le chapitre **entier** `docs/manual/fr/chapitres/utilisateur/comptes-prestataires.tex` (créé par la 77-10a ; section « Comptes PayPal, Stripe et Wise », étiquette `sec:comptes-prestataires`), à ses lignes d'origine dans `import-bancaire.tex` : Wise 421-502, PayPal 544-603, Stripe 604-672.
**Étiquettes à conserver** : `sec:comptes-paypal` (4 chapitres citent : annexes, exercices-comptables, reconciliation-bancaire, comptabilite-multi-devises), `sec:comptes-wise` (2), `sec:compte-stripe` (2) ; sans renvoi extérieur, gardées : `sec:wise-export`, `sec:paypal-telecharger`, `sec:stripe-telecharger`.
`docs/manual/chapitres.txt`, les `\input` de `user-manual.tex` et la garde G29 sont **posés par la 77-10a (T0)** ; cette story ne les change que si le plan ajoute ou retire un chapitre (non prévu). Plus : annexe de l'utilisateur (mentions retirées dans la fenêtre), **une ligne** dans la note « chapitres réécrits », `77-10b-inventaire-regles.md`.
**Hors périmètre** : le rapprochement générique, les règles d'affectation, *Déjà comptabilisée* (77-11) ; la création d'un compte bancaire (77-8) ; le compte de conversion et le cours mensuel (77-7) ; les clés et identifiants des téléchargements (manuel d'administration) ; l'import de fichiers (77-10a).

## Contexte relevé (à `1dda98627`)

- **Mesure avant** (`scripts/langage-clair.py mesure|glossaire|structure … --lignes 421-502` et `544-673` sur `import-bancaire.tex`) : **267 phrases** (102 + 165), **129 au-dessus du seuil** (49 + 80), plus longue 102 mots (ligne 444), 3 paragraphes de plus de cinq phrases, **3 termes à éviter** (« encaissement », lignes 580, 588, 596) ; sections sans partie (3 `\subsection`), 22 `\paragraph`.
- **Mentions de version** : 3 (« depuis la version 0.24.0 », lignes 592, 656, 660) ; aucune issue. Elles sortent du corps ; entrée d'annexe selon la fenêtre.
- **Bilan de l'inventaire** (`77-10b-inventaire-regles.md`, recompté par script) : **64 lignes** (PayPal 31, Stripe 15, Wise 18) ; **61 vraies, 2 omises**, **1 doublon** (R225, règles d'affectation, avec un exemple faux) ; sorts : garde 59, renvoi 2, retire 1 ; **20 lignes** dont la ligne de code reste « à relever ».
- Paragraphes à 19-28 phrases : « Annuler » PayPal (R226), « Annuler » Stripe (R314), « Écrite une seule fois » Wise (R411) ; phrase de 180 mots : compte de versement Stripe (R303).

## Promesses, affirmations fausses et douteuses

P2 (« pas encore », Wise) et P3 (`FEE-TRANSFER`, #1665) appartiennent à la **77-10a** (T0) : ni retrait ni note de version ici. **Même exemple faux hors du manuel** : l'aide de l'écran (`messages.ftl` des quatre langues, clé `reconciliation-rules-help-provider-type`, et `frontend/src/lib/features/reconciliation/rules/RuleFormModal.svelte:256`) porte `FEE-TRANSFER` ; hors périmètre de cette story (code), signalé à Guy. **#1665 en `refs` seulement** : jamais fermée par ces PR.

| # | Texte actuel | Pourquoi | Sort |
|---|---|---|---|
| P1 | « Aucune limite de durée (un début plus de trente ans en arrière est refusé) » (Stripe, R307) | **imprécise** : durée libre, plancher de trente ans sur le début (`api/stripe/mod.rs:85-91`) | précisée |
| P4 | « la première heure du jour le plus ancien admis n'est pas lue » (R216) | détail interne (marge d'une heure du plancher, `api/provider_download.rs:154-158`) | retiré |
| P5 | « sans le signaler » (deux entrées de même nom, R416), limite du contrôle des frais (R417) | cas rares sans effet sur les comptes | angles morts |

## Décisions de la fiche (à confirmer par la validation)

- **F1 — Plan** : gabarit en trois parties, un concept par section, aucune version ni issue, aucun `\subsubsection` ni `\paragraph`. Quinze sections.

  | # | Section | Contenu |
  |---|---|---|
  | P1-P4 | PayPal | créer les comptes ; exporter et importer le relevé ; télécharger depuis PayPal ; rapprocher (propositions, écarts, « à examiner » en tableau, « déjà comptabilisée » et annulation en liste de règles, limites) |
  | S1-S4 | Stripe | créer les comptes (compte de versement en cinq règles) ; exporter et importer le rapport ; télécharger depuis Stripe ; rapprocher (schéma comptable, propositions, écarts, annulation, limites) |
  | W1-W3 | Wise | créer les comptes ; exporter (option des frais séparés) et importer ; rapprocher (propositions, cours mensuel, motifs « à examiner » en tableau, « écrite une seule fois » en six règles, limites) |
  | | | `\keshfintroisparties` après W3 |

- **F2 — Les tableaux** : motifs « à examiner » et écarts de chaque prestataire (`keshrefus`, guide, point 15, « motif, cause, remède ») ; la liste vient de `messages.ftl` (`wise-review-*`, `provider-review-*`, `paypal-*`, `stripe-*`) à l'étape 0, jamais d'un nombre recopié.
- **F3 — Noms de services** : PayPal, Stripe et Wise sont des **libellés d'écran** (menu *Mensuel*, cases *Compte PayPal*…), jamais une recommandation (Q3 de la 77-10a, tranchée). La garde G26 ne les refuse pas (aucune empreinte de ces noms) ; la phrase au guide qui l'admet reste à décider par Guy.
- **F4 — Renvois** : le motif des refus d'annulation et *Déjà comptabilisée* (77-11), les règles d'affectation (R225), le compte de conversion et le cours mensuel (77-7, R403, R408), la création d'un compte (77-8), le téléchargement configuré par l'administrateur (manuel d'administration). Aucun `\ref` vers un autre manuel.
- **F5 — Cas rares** (CLAUDE.md, 2026-12-04) : R416 et R417 sont des angles morts ; la fermeture de la fenêtre et le suivi perdu d'un téléchargement (R220, six phrases) se réduisent à trois phrases.
- **F6 — Marqueurs** `% R###` : R201-R231, R301-R315, R401-R418 ; un renvoi n'en a pas ; `structure` les compte.
- **F7 — Captures** : aucune capture n'existe aujourd'hui dans ces sections. Une capture par page (revue PayPal, Stripe, Wise), dans la partie (b), base de démonstration, thème clair, données inventées ; **à décider en T0** si on les prend (le guide les autorise, ne les impose pas).

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-10a** | crée le chapitre, y déménage le texte, pose `chapitres.txt` et `\input` | dépendance : à fusionner avant |
| **77-11** | *Déjà comptabilisée* (`sec:deja-comptabilisee`), règles d'affectation, annulation d'un rapprochement ; la 77-11 cite `sec:comptes-paypal`, `sec:compte-stripe`, `sec:comptes-wise` | renvois ; la 77-10b possède ce qui est propre aux pages |
| **77-8** | création d'un compte PayPal, Stripe ou Wise (R201-R207, R302, R402) | renvoi ; les cases ne sont décrites que dans leur effet |
| **77-7** | compte de conversion, cours mensuel, écritures en devise (R403, R408) ; `comptabilite-multi-devises.tex:78` (exception du lien, corrigée par la 77-10a) | renvois |
| **Epic 82** (contributeur) | `provider_accept.rs`, `routes/stripe.rs`, page de revue réécrite (96-2:150) ; porte R222-R226, R310-R314, R407-R413, R227, R315 | la 77-10b se valide et se développe **après l'entrée de l'Epic 82 dans `main`**, ou sur la branche de release qui le porte ; T0 relève l'inventaire sur cette tête |
| Issues | **#1665** (exemple `FEE-TRANSFER`, P3) ; **#1888** (menu PayPal, Wise, Stripe sans compte : R202) ; **96-2** (Epic 96, versement de prestataire écrit deux fois, v0.27.0 : R226, R314) | citées au Dev Agent Record |
| Chapitres qui citent les étiquettes | `annexes.tex`, `exercices-comptables.tex`, `reconciliation-bancaire.tex`, `comptabilite-multi-devises.tex` | étiquettes gardées |

## Critères d'acceptation

- **AC1 — Aucune règle sans preuve.** Chaque règle possédée est à l'inventaire avec fichier et ligne ; **zéro ligne « à relever »** à la fin de l'étape 0 ; les marqueurs égalent les lignes « garde ».
- **AC2 — Pas de promesse.** `grep -niE "pas encore|aucune limite de durée|FEE-TRANSFER|cette version|première heure"` sur le chapitre : usages justifiés seulement.
- **AC3 — Trois parties, langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter (« encaissement ») ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph`.
- **AC4 — Aucune version, aucune issue** dans le corps : `grep -nE 'version~?[0-9]|\\#[0-9]{3,}'` sur le chapitre, vide ; entrée d'annexe pour les mentions retirées dans la fenêtre.
- **AC5 — Toute règle visible s'écrit** : refus (devise sans compte, fichier refusé en entier, option des frais, versement sans compte), bornes (trois ans, trente jours, trente ans, six essais, 500 par lot, 64 entrées d'un zip, cinq jours de rattachement), droits (Comptable et Administrateur), comptes refusés à l'import, à la saisie et à la réconciliation générique.
- **AC6 — Le manuel, PDF compris.** Le PDF régénéré hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus « pas encore » ni l'exemple `FEE-TRANSFER` ; les quatre chapitres qui citent les étiquettes ne disent rien de contraire (`grep` du symptôme).
- **AC7 — Étiquettes.** Les trois étiquettes citées de l'extérieur et les trois autres résolvent ; aucun `\ref` vers un autre manuel.
- **AC8 — Gardes.** `textes_coherents` vert : G2, G4/G5/G20, G19, G25, G26, G29 (le chapitre est dans `chapitres.txt`, cité par un seul `\input`, un seul `\section`).
- **AC9 — Compilation.** `make -C docs/manual user` compile hors dépôt, `grep -c 'undefined' user-manual.log` égal à 0, sans `Overfull \hbox` nouveau ; aucun PDF commité.
- **AC10 — La note** « chapitres réécrits » liste le chapitre. **AC11 — Pas d'E2E** : documentation seule.

## Tâches

- [ ] **T0 — Étape 0** : vérifier que la 77-10a est fusionnée dans la branche (chapitre neuf, étiquettes, encadré « À revoir ») ; relever les lignes « à relever » (`provider_accept.rs`, `wise.rs`, `paypal.rs`, `stripe.rs`, `bank_accounts.rs`, `paypal_downloads.rs`, `stripe_downloads.rs`) ; lister au catalogue les motifs et écarts ; fixer la fenêtre de l'annexe ; décider les captures (F7) ; lire les Epics 82 et 94 à 98 (`sprint-status.yaml`, fichiers d'epic) et relever l'inventaire sur la tête qui porte l'Epic 82.
- [ ] **T1 — PayPal** (quatre sections), mesure, commit.
- [ ] **T2 — Stripe** (quatre sections), commit.
- [ ] **T3 — Wise** (trois sections), `\keshfintroisparties` après W3, **retrait de l'encadré « À revoir »**, commit.
- [ ] **T4 — Annexe, note, inventaire final** (marqueurs et décomptes recomptés), commit.
- [ ] **T5 — Manuel** : lire le relevé des redites dressé par la 77-10a (T6) pour `annexes.tex`, `exercices-comptables.tex`, `reconciliation-bancaire.tex` et `comptabilite-multi-devises.tex` ; réécrire ce que ce relevé désigne comme possédé par ce chapitre ; ne pas refaire le relevé ; aucune modification du texte de ces chapitres.
- [ ] **T6 — Captures** (si décidées), gardes ciblées, compilation hors dépôt, mesure après, PDF aplati (AC6) ; poussée à chaque étape.

## Gates

Documentation seule : entre deux étapes `cargo nextest run -E 'binary(textes_coherents)'` par la place de la station et `scripts/mem-guard.sh` ; `make -C docs/manual user` sur une copie de travail ; au dernier commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Revue : `bmad-code-review`, règle d'itération, prompt citant le guide et le manuel utilisateur **PDF compris**. Prompt de la validation P1 : `77-10b-validate-prompt-p1.md`.

## Mutations (vérification que les gardes mordent)

Documentation seule, aucun code : les « mutations » sont des essais sur une copie de travail, rejoués puis restaurés (la copie, jamais le dépôt) : M1 retirer une étiquette citée (`sec:comptes-wise`) → G29 ou la compilation rougit ; M2 ajouter « depuis la version 0.24.0 » au corps → le `grep` d'AC4 le trouve ; M3 écrire « encaissement » → `glossaire` rougit ; M4 laisser un `\paragraph` → `structure` rougit ; M5 retirer le chapitre de `chapitres.txt` → G29 rougit ; M6 ajouter un nom de banque connu → G26 (selon ses empreintes). Après chaque essai, toucher le fichier restauré (cargo garde sinon le binaire muté).

## Angles morts assumés

Deux entrées de même nom dans un zip Wise, dont une seule est lue (R416) ; relevé Wise sans l'option des frais mais qui paraît complet (R417) ; écriture passée à la main et non rattachée, que Kesh ne voit pas ; petit écart de change laissé au compte de transit Stripe.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel utilisateur : les comptes PayPal, Stripe et Wise forment un chapitre à part, réécrit en langage clair, section par section.
- La durée d'un téléchargement Stripe est décrite exactement.

## Questions pour Guy

Aucune nouvelle. Le défaut de la Q3 de la 77-10a (noms de services comme libellés d'écran) vaut ici ; la phrase correspondante au guide de rédaction reste à décider par Guy.

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `comptes-prestataires.tex`, la note de `a-propos-de-ce-manuel.tex`, `utilisateur/annexes.tex`, `77-10b-inventaire-regles.md`. **Quinze sections pour un chapitre** : si la validation recycle ses défauts, scinder par prestataire.

### Ce qui doit rester vrai

Les six étiquettes ; `chapitres.txt` et `user-manual.tex` tels que la 77-10a les a posés ; aucune version ni issue dans le corps ; aucune donnée réelle (IBAN fictifs, « Acme SA »).

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, `77-10a-import-bancaire.md`, `crates/kesh-api/src/routes/{wise,wise_imports,paypal,paypal_imports,paypal_downloads,stripe,stripe_imports,stripe_downloads,provider_accept,provider_imports,bank_accounts}.rs`,
`crates/kesh-api/src/{provider_download.rs,paypal_api/,stripe/}`, `crates/kesh-import/src/{paypal,stripe,wise,paypal_api}.rs`, `crates/kesh-reconciliation/src/{wise,provider_review}.rs`, `crates/kesh-i18n/locales/fr-CH/messages.ftl`.

## Change Log

- 2026-12-09 : fiche rédigée (Sonnet 5.5) par scission de la 77-10 décidée par Guy ; inventaire de 62 lignes repris de l'inventaire de la 77-10 (déjà remédié par les validations P1 et P2 de la 77-10 : #1665, 41 lignes « à relever » dont 33 ici). **Ce qui diffère de la 77-10** : la 77-10b ne crée ni le chapitre ni G29 (la 77-10a s'en charge) ; AC, tâches et mutations propres. Validation non commencée ; P1 (Opus) : `77-10b-validate-prompt-p1.md`.
- 2026-12-09 : passe ciblée (Sonnet) sur 903139faa, 0/0/2/5, remédiée en un lot. M1 : P3 (`FEE-TRANSFER`) est déjà retiré par la 77-10a (T0) ; reste ici P1, P2, P4, P5 et le retrait de l'encadré « À revoir » (T3). L3 : une seule branche `story/77-10-import-bancaire` pour les deux fiches. L5 : le relevé des redites est dressé par la 77-10a (T6), la 77-10b réécrit.
- 2026-12-09 : validation P1 (Opus) 0/1/1/4, remédiée en un lot, prémisses relues. H1 : l'Epic 82 réécrit `provider_accept.rs`, `routes/stripe.rs` et la page de revue : ligne Recoupements, T0 lit les Epics 82 et 94 à 98, **fiche mise en attente de l'Epic 82** (drafted). M1 : #1665 en refs seulement ; l'aide de l'écran porte le même exemple faux (noté, signalé à Guy). L1 : six motifs PayPal (R224), huit Stripe (R313), onze Wise (R409, sans nombre dans le chapitre). L2 : AC4, AC9 et mutation M2 par `grep` précis. L3 : P2 et P3 retirés de la table (propriété 77-10a). L4 : refus « début après la fin » (R230) et `DateOrderConflict` (R231) ajoutés ; R225 garde la valeur du filtre PayPal des deux côtés du renvoi ; 14 lignes relevées reportées. **Pas de passe suivante** tant que l'Epic 82 n'est pas entré.
