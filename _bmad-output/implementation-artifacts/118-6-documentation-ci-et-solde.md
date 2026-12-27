# Story 118-6 : documentation, CI et solde de l'epic (deux lots)

Status: in-progress (lot A livré, lot B en attente de la TVA)

*Epic 118, story 118-6, la dernière ; v0.31.0. **Ni migration, ni changement de l'API, ni règle métier.** Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`. Chaque issue a été relue au code. Rien n'a été compilé ni rejoué ; seule la mesure de l'annexe a lu les PDF publiés.*

## Story

En tant que mainteneur de Kesh,
je veux solder sept issues de documentation, de CI et de trace, puis la dette de l'epic,
afin que les textes disent vrai et que les contrôles voient ce qu'ils doivent voir.

## Deux lots

| Lot | Contenu | Quand |
|---|---|---|
| **A** | #2234, #2064, #2221, #1943, #1822, #1447 | tout de suite |
| **B** | #2006 et le solde de l'epic (quatre issues au plus) | le solde : après la clôture des autres stories ; #2006 : après l'entrée de la TVA dans `main` |

Chaque lot a sa branche, sa revue et son gate. La story se clôt avec le lot B. Le lot B attend la TVA tant que la coupure le permet. Sinon, il part de l'epic avec le seul solde, et #2006 sort vers un epic ultérieur.

## Le tri : treize issues relues

**Sept retenues**. Aucune n'est déjà corrigée : aucun commit ni aucune PR ne les traite.

- **Cinq sûres** : #2006, #2234, #2064, #1943, #2221.
- **Deux conditionnelles qui tiennent** : #1822, #1447.

**Six sorties** :

| Issue | Constat | Suite proposée |
|---|---|---|
| **#2220** | Vraie (`kesh-report/src/pdf.rs:1885`), mais prise seule elle ferait pire. **Tous** les rapports PDF sont en français par choix : `load_pdf_context` (`routes/reports.rs:1053-1070`) prend `PdfContext::fr_ch_default`, et les titres sont en dur (`:995`, `:1650`, `:1861`). Seul le formulaire de TVA suit la langue. Traduire cette ligne mettrait une phrase allemande dans un PDF français | Reste ouverte, à traiter avec la langue de tous les rapports PDF. Elle n'attend pas la TVA |
| **#2164** | Vraie. Le motif de l'issue rend 106 lignes dans 13 chapitres, « avant la version » comprise. **Aucun** de ces chapitres n'est encore réécrit par l'Epic 77, et la TVA en modifie plusieurs | À l'Epic 77 : chaque chapitre réécrit perd ses mentions |
| **#1498** | Vraie. La seule désignation de plus de 44 caractères est sur F1, qui est figée (`recette-montee.sh:714`, `:795`). L'issue demande d'ajouter le cas **avec** la 49-4b | À l'Epic 62, avec la 49-4b (en attente) |
| **#1744** | **Sa condition ne tient pas.** La colonne « Justificatifs » ne s'affiche que si une écriture montrée en porte un (`GeneralLedgerView.svelte:257`). La seule capture du grand livre, `rd-grand-livre-usd.png`, montre une écriture sans justificatif. Elle est ancienne pour d'autres raisons (v0.17.8) | Peut se fermer, preuve ci-contre. Les captures vieillies relèvent de l'Epic 77 |
| **#731** | Vraie : aucun contrôle ne voit un listing coupé par un saut de page. L'issue demande ce contrôle ; corriger à la main les cinq coupes d'aujourd'hui ne la fermerait pas | À l'epic de nettoyage suivant ; la mesure et les cinq listings sont en annexe. Son milestone ne change pas |
| **#1670** | Sa prémisse est tombée : trois gardes lisent le `CLAUDE.md` | **Refusée par le Project Lead le 2026-12-26** : une modification du seul `CLAUDE.md` joue la CI. L'orchestrateur la ferme |

**Aucune des sept ne révèle un défaut de comportement.**

## Les sept issues

### Lot A

| Issue | Constat au code | Geste | Contrôle |
|---|---|---|---|
| **#2234** | Vraie : `kesh-style.sty:583`, la ligne « Version … » n'a pas de couleur ; les lignes voisines ont `\color{white}`. `\keshcover` ne sert qu'aux deux manuels : ni la brochure ni la fiche technique ne sont touchées | Ajouter `\color{white}` | Page 1 des deux PDF, compilés hors du dépôt, regardée en image |
| **#2064** | Vraie : `bootstrap.rs:302-307`. Le message propose « Pour annuler : Ctrl-C + retirer la var de .env + redémarrer ». Le remplacement suit aussitôt, et un `restart` ne relit pas `.env` | Texte D1. Le manuel cite le message mot pour mot (`premier-demarrage.tex:342`) et le corrige au `:346` : les deux passages suivent | `grep` de « Pour annuler : Ctrl-C » dans `crates/`, `docs/` et `website/` : rien (les archives de `_bmad-output/` gardent la leur). La citation du manuel égale le message |
| **#2221** | Vraie. Une PR qui ne porte que `_bmad-output/` saute les tests. Or `aucun_chemin_de_station_…` (`textes_coherents.rs:4139`) y lit tout, et `g26_…` (`:4514`) y lit `planning-artifacts/`. Le défaut ne se voit qu'à la PR suivante | D2 : le filtre rend `code=true` dans ces deux cas, et sur toute erreur | Six cas de plus dans `scripts/tests/ci-seuls-artefacts.test.sh`, et deux factices à corriger |
| **#1943** | Vraie. `manuels_fr` et `G25_DOCUMENTS` ne lisent aucun texte anglais ; `textes_coherents.rs:1877` le déclare angle mort. `make fr` ne construit aucun PDF anglais, et aucun n'est suivi par git, contre le point 4-ter du `CLAUDE.md` | D4 | Mutations M3 et M4 |
| **#1822** | Vraie : `types.rs:444`. Le repli dit « not included », les quatre catalogues disent « compris ». Jamais servi | D5 : aligner sur `en-CH` : « Reminder fees are included in the payment slip. » | Les jeux de référence **ne changent pas** (`git diff` vide sous `tests/fixtures/`) |
| **#1447** | Vraie. `docs/testing.md` écrit que la version de départ refuse une archive de la version neuve à migration. Ce n'est pas constaté, et ce n'est pas toujours vrai | D6 : cinq phrases corrigées | Relecture. L'issue se ferme à la première release à migration, une fois la réponse notée |

### Lot B

**#2006** — *vraie.* Sept handlers tiennent `let _enter = span.enter();` à travers des `.await` : `routes/reports.rs:457, 546, 686, 942, 999` ; `routes/vat_periods.rs:146, 256`. La branche de la TVA garde les sept et décale les deux derniers (`:150`, `:273`). Une issue ne se traite pas en deux fois, et la règle clippy n'entre qu'avec le dernier site : tout attend.

1. Passer chaque corps dans un futur instrumenté, comme `routes/exports.rs` (`.instrument(span.clone())`). Mêmes champs, mêmes réponses.
2. Corriger le commentaire d'`exports.rs:80` : le garde **est** `Send`, d'où le silence du compilateur.
3. `clippy.toml` neuf, clé `await-holding-invalid-types` : `tracing::span::Entered` et `tracing::span::EnteredSpan`. À l'étape 0, contrôler que les crates sans `tracing` ne préviennent pas (`allow-invalid = true` au besoin).

**Ne pas promettre** qu'un téléchargement échouait de ce fait : observé une fois, non prouvé. L'issue garde sa priorité actuelle.

**Solde** — voir plus bas.

## Décisions

- **D1 — Le message dit ce qui se passe et quoi faire ensuite.** « ⚠️ Recovery break-glass déclenché pour user '{}' — son mot de passe est remplacé par celui de KESH_ADMIN_PASSWORD, même s'il a été changé dans Kesh. Retirez ensuite KESH_ADMIN_USERNAME et KESH_ADMIN_PASSWORD de .env, puis lancez « docker compose up -d kesh-api ». » Il ne propose plus d'annuler. Au manuel, la puce `:346` se réduit à une règle : le message précède de peu le remplacement et ne laisse pas le temps d'annuler.
- **D2 — Le filtre échoue vers la CI complète, dans deux cas de plus** (accord du Project Lead, 2026-12-26). (a) Un fichier de `_bmad-output/` porte le motif que cherche la garde : le chemin de la station d'un contributeur (motif assemblé, jamais écrit en clair). On lit l'arbre de la tête : `git grep -qF -e <motif> <tête> -- _bmad-output/`. (b) Le diff nomme un fichier de `_bmad-output/planning-artifacts/` : G26 le contrôle par empreintes, qu'on ne recopie pas en shell. **Élargi à la revue de code P1 (M1, 2026-12-27)** : le filtre n'exempte plus que `_bmad-output/implementation-artifacts/`, seul dossier que G26 ne lit pas ; tout autre fichier de `_bmad-output/` joue la CI complète. C'est l'esprit de cette décision : ce qu'une garde lit ne se saute pas.
  - **Échec fermé** : `git grep` rend 0 (trouvé), 1 (absent), ou plus (erreur). **Seul le code 1 laisse `code=false`.** Un simple `if git grep` prendrait une erreur pour une absence.
  - Ni job neuf, ni compilation : la garde Rust rend le verdict.
  - Coût du (b) : une PR qui ne touche que des fichiers d'epic joue la CI complète. Depuis le 2026-11-20, deux commits de `main` sur cinq d'artefacts seuls auraient été dans ce cas.
  - **Deux tests existants à corriger** : les cas « sans NUL final » emploient un `git` factice qui rend 0 à toute commande. Ce 0 se lirait « chemin trouvé », et ils ne prouveraient plus rien. Ces factices rendent 1 à `grep` ; celui du cas d'échec rend 2 au seul `grep`.
  - **Textes qui suivent, même commit** : `CLAUDE.md` (§ *CI et commits de documentation*), `docs/ci.md:9` et `:18`, `docs/guide-developpeur.md:122`, l'en-tête du script (`:3-11`), le commentaire de `ci.yml:23`.
- **D4 — Les gardes lisent l'anglais, et les PDF anglais rejoignent le dépôt.**
  - **G25** : ajouter `en/marketing-brochure.tex`, `en/datasheet.tex` et les cinq pages de `website/en/`, par le motif anglais du catalogue. Ajouter aussi `fr/datasheet.tex` et les cinq pages françaises du site, que G25 ne lit pas non plus. Le titre « Projet » ou « Project » du pied de page est exempté, une fois par page.
  - **G18** : lire les mêmes textes, anglais et français. Ajouter les formes « multi-company » et « another, other, second, several, multiple, two compan… » ; aucune n'y figure aujourd'hui. Le commentaire `:1877` est réécrit.
  - **PDF** : la règle existe (`CLAUDE.md`, point 4-ter, décisions de Guy des 2026-12-01 et 2026-12-06 : les PDF, anglais compris, « restent aussi dans le dépôt »). Elle n'est pas appliquée. Les deux PDF anglais se commitent **à la release**, comme les français, jamais dans la branche de la story. `docs/manual/README.md` dit `make fr brochure-en datasheet-en` ; l'orchestrateur aligne le point 4-bis du `CLAUDE.md`. #1943 se ferme à cette release.
- **D5 — Les références gelées restent gelées.** L'issue demandait de régénérer S5. Trois scénarios portent l'ancienne phrase : S5 (`rendu_avant_apres.rs`), P04 et P07 (`rendu_une_page.rs`). Le commentaire de `types.rs:439-443`, qui justifie l'ancienne phrase, est réécrit. Leurs tests passeront l'ancienne phrase dans leurs libellés, comme `i18n_avoir` le fait déjà. Le test `reminder_lines_show_only_what_is_not_zero` (`pdf.rs:4612`) prend la phrase neuve.
- **D6 — #1447 : cinq phrases de `docs/testing.md`, sans liste des réponses.** Texte final, à reprendre tel quel. Le reste de la section, étapes 1 à 5 comprises, ne change pas.
  1. `:816`, dans la liste de ce que la recette ne prouve pas :
     > la **réponse** de la version d'avant à une sauvegarde écrite par la neuve (elle se note à la main, § *Le sens inverse d'une sauvegarde*, #1447) ;
  2. `:824`, deuxième phrase :
     > Le manuel promet aussi l'inverse : la sauvegarde que Kesh écrit dans `backup/pre-upgrade/` avant une migration se restaure dans la version de départ. Quand la release ne porte ni migration ni nouveau format de sauvegarde, une `.keshbackup` de la version neuve s'y restaure aussi.
  3. `:824`, début de la phrase suivante, dont la fin ne change pas :
     > Quand une release change la bibliothèque d'archives (`zip`) ou le format de sauvegarde, ou porte une migration, on le joue à la main, […]
  4. `:832`, première phrase, la suite du paragraphe ne change pas :
     > **Release à migration** : l'archive de l'étape 4 porte le schéma neuf ; la version de départ peut la refuser, et ce refus est normal. L'étape 5 importe d'abord l'archive de `backup/pre-upgrade/` ; on y importe ensuite celle de l'étape 4, et l'on note la réponse.
  5. `:834` :
     > Le script de la Story 113-4 (`kesh-gate-logs/s113-4/sens-inverse.sh`, hors dépôt) l'enchaîne. Un refus de l'archive que le manuel promet de restaurer est un P1 : la phrase du manuel serait une promesse fausse.

  Relu contre le manuel : `sauvegarde-et-restauration.tex:811` et `:961`, `mise-a-jour-de-kesh.tex:212` et `:497`. **Dernier essai** : si la passe suivante y trouve un défaut au-dessus de LOW, #1447 sort de la story.

## Solde de l'epic

**Plafond : quatre issues** (décision du Project Lead, 2026-12-26). Le solde ne prend que la dette **née des stories de l'epic**. Il se fige à l'ouverture du lot B, après les revues de code. Candidats relus un par un au code des branches, le 2026-12-26 :

**Un retenu** : le **ton provisoire des avis d'issue inconnue** (118-1, 118-3, 118-7). Il est `erreur`, faute de `attention`, qui arrive avec la TVA. Les trois se décident ensemble. Si le lot B part sans la TVA, ce point s'ouvre en issue.

**Un renvoyé en issue** : trois écritures de la même condition, `!isApiError(err) || isUnknownOutcome(err)` (page des rappels, `AutoBackupSection.svelte`, `mcp-sends-format.ts`). Avec le ton des avis, le lot dépasserait cinq modules.

**Quatre écartés** :

- L'avis de la 118-1 reste quand un lot refuse sa facture pour délai (118-8) : ce refus ne dit pas quel envoi a abouti. Garder l'avis est prudent ; le compte-rendu dit le refus.
- La fenêtre d'envoi de la facture n'a pas le défilement de la 118-2 (118-7) : écart déclaré, elle fait 590 px de haut.
- `tx::begin(&state)` échappe à l'inventaire de `services_motif.rs` (118-5) : limite déclarée, aucun site n'y échappe.
- Aucune garde contre un nouveau `begin tx` écrit à la main (118-5) : retirée à la validation de la 118-5.

Les 118-7 et 118-8 ne sont pas closes : leurs revues peuvent en ajouter.

**Signalés, mais antérieurs à l'epic : pas dans le solde.** Chacun a son issue, ouverte ou à ouvrir (§ *Gestes de l'orchestrateur*), le niveau de rappel compris, dont le défaut est confirmé (reproduit le 2026-12-26, fiche 118-8) :

- Renouvellement de session sans délai (`doRefresh`) : #2288, ouverte.
- La fenêtre du rappel manuel n'est pas bornée en hauteur. *(118-2.)* À ouvrir.
- Les champs du rappel manuel restent modifiables pendant l'enregistrement. *(118-2.)* À ouvrir.
- Le compte-rendu d'un lot de rappels nomme les factures par leur identifiant interne. *(118-8.)* À ouvrir.
- Un niveau de rappel créé par l'API avant le semis bloque la liste. *(118-8.)* Reproduit le 2026-12-26 ; issue à ouvrir.

## Critères d'acceptation

1. **AC1** — La couverture des deux manuels montre la version et la date en blanc.
2. **AC2** — Le message de D1 est au code et au manuel, à l'identique. « Pour annuler » n'y figure plus.
3. **AC3** — Une PR d'artefacts seuls joue la CI complète si elle touche autre chose que `implementation-artifacts/`, si la tête porte un chemin de station sous `_bmad-output/`, ou si le contrôle échoue. Les textes nommés en D2 le disent. Une PR d'`implementation-artifacts/` seuls et propres la saute toujours.
4. **AC4** — *(retiré avec #731.)*
5. **AC5** — G25 et G18 lisent les documents de D4 et rougissent sur une faute semée. `make fr brochure-en datasheet-en` est écrit au `README.md` des manuels.
6. **AC6** — Le repli anglais dit la même chose qu'`en-CH`. Aucun fichier de référence n'a changé.
7. **AC7** — Les cinq phrases de D6 sont à `docs/testing.md`, mot pour mot. Aucune n'y promet un refus, ni ne le déclare P1 hors de ce que le manuel promet.
8. **AC8** *(lot B)* — Plus aucun `span.enter()` ni `.entered()` tenu à travers un `.await` ; clippy le refuse. Les champs `report_type`, `format`, `byte_size` et `duration_ms` sont toujours à la trace.
9. **AC9** *(lot B)* — Le solde compte quatre issues au plus ; ce qui reste est nommé à la clôture.

## Tâches

**Lot A** (branche `story/118-6a-documentation-ci`)

- [x] **T0** — Relire chaque prémisse à la tête de l'epic.
- [x] **T1** — #2234, #2064 (code, manuel).
- [x] **T2** — #2221 : factices corrigés, tests rouges, filtre, textes de D2.
- [x] **T4** — #1943 : gardes, `docs/manual/README.md`. PDF anglais et point 4-bis : à la release, par l'orchestrateur.
- [x] **T5** — #1822, #1447.
- [ ] **T6** — Gate complet ; E2E complet au dernier commit de code.

**Lot B** (branche `story/118-6b-trace-et-solde` ; départ : § *Deux lots*)

- [ ] **T7** — Figer le solde avec l'orchestrateur.
- [ ] **T8** — #2006, si la TVA est dans `main` : test rouge, sept handlers, commentaire, `clippy.toml`.
- [ ] **T9** — Solde. Gate complet et E2E complet, contrôle de propagation (`grep`).

## Tests et mutations

| Test | Mutation qui le rougit |
|---|---|
| Filtre : chemin de station dans `implementation-artifacts/` → `code=true` ; le même déjà à la base → `code=true` ; artefact propre → `code=false` | M1 : contrôle retiré |
| Filtre : fichier d'epic seul → `code=true` ; `planning-artifacts-bis/` seul → `code=false` | M2 : dossier remis dans l'exemption |
| Filtre : `git grep` factice en échec (code 2) → `code=true` | M5 : écrit en `if git grep …` |
| Filtre : « sortie sans NUL final : incomplète », factice corrigé (le second cas sans NUL garde, lui, la lecture du dernier nom) | M7 : garde du NUL retirée |
| G25 lit l'anglais | M3 : « analytical project » semé dans `en/datasheet.tex` |
| G18 lit l'anglais | M4 : « another company », puis « multi-company », semés dans `website/en/index.html` |
| *(B)* Après un premier `poll` rendu `Pending`, `Span::current()` est vide ; les quatre champs sont enregistrés | M6 : `span.enter()` remis dans un handler (clippy rougit aussi) |

Le test de #2006 exige un souscripteur installé et une sonde positive, sans quoi il passe à vide. `common/capture_trace.rs` ne capte que les évènements : il faut y ajouter `on_record`, ou une couche propre au test.

## Manuel

Une seule règle change, dans `premier-demarrage.tex` (D1). Contrôle : PDF aplati, « même s'il a été changé dans Kesh ».

## Recette visuelle

Aucun écran de Kesh ne change. Joindre la couverture des deux manuels, avant et après (hors du dépôt).

## Modules, version, notes de version

Lot A : `kesh-api` (un message, une garde), `kesh-qrbill` (un repli), CI, manuels. Lot B : `kesh-api` (#2006), et quatre domaines du frontend pour le ton des avis (rappels, contacts, factures fournisseur, factures). **Deux modules au lot A, cinq au plus au lot B**, dans la borne. Release `c` pour cette story.

*Notes de version* : **Mot de passe de secours** : le message du journal n'invite plus à annuler une opération déjà faite ; il dit quoi retirer de `.env`. **Manuels** : la version se lit sur la couverture.

## Recoupements

- **TVA** : `vat_periods.rs` ↔ #2006 ; `textes_coherents.rs`, `docs/testing.md` et les deux documents anglais ↔ lot A (on garde les deux côtés).
- **Rien** avec les autres stories de l'epic dans le lot A.

## Angles morts assumés

- Un nom d'entreprise tiers dans `implementation-artifacts/` n'est vu par aucune garde : G26 exclut ce dossier.
- G18 cherche des formes connues : une promesse tournée autrement lui échappe.
- Clippy ne voit qu'un garde **nommé par son type** : un garde caché dans une structure lui échappe.

## Réponses du Project Lead (2026-12-26)

- **Q1 (#1670)** — Une modification du seul `CLAUDE.md` ne saute **pas** la CI. Rien ne change pour ce cas ; l'orchestrateur ferme l'issue sur cette décision.
- **Q2 (#1943)** — Retirée : la règle 4-ter du `CLAUDE.md` y répondait déjà (D4).
- **Q3 (#2221)** — Oui : les tests tournent aussi quand une PR ne touche que des fichiers d'epic. La phrase du `CLAUDE.md` change dans cette story (D2).
- **Q4** — Plafond du solde : quatre issues.

Aucune question ouverte.

## Gestes de l'orchestrateur

- **Tout de suite** :
  - poser le milestone v0.31.0 sur les sept issues retenues : #2006, #2234, #2064, #1943, #2221, #1822, #1447 ;
  - fermer #1670 (décision du 2026-12-26) et #1744 (preuve au tri) ;
  - ouvrir cinq issues : le niveau de rappel créé par l'API avant le semis des trois niveaux ; la condition écrite trois fois ; la fenêtre du rappel manuel non bornée ; ses champs modifiables pendant l'enregistrement ; l'identifiant interne au compte-rendu du lot.
- **À l'ouverture du lot B** : figer le solde.
- **Si le lot B part sans la TVA** : #2006 reste ouverte et passe à « Plus tard » ; le ton des avis s'ouvre en issue.
- **À la release** : commiter les deux PDF anglais, aligner le point 4-bis du `CLAUDE.md`, fermer #1943.
- **À la première release à migration après la fusion, la v0.31.0 elle-même (les loyers en portent une ; l'epic 118, aucune)** : ajouter l'étape de D6 au script hors dépôt, noter la réponse, fermer #1447.

## Annexe — #731, pour l'epic de nettoyage suivant

Cinq listings sur 120 sont coupés dans les PDF de la v0.29.0, sous `docs/manual/fr/chapitres/administration/` : `installation.tex:329`, `sauvegarde-et-restauration.tex:47`, `maintenance.tex:18` et `:105`, `mise-a-jour-de-kesh.tex:796`. Un `\needspace` posé juste avant la phrase d'annonce laisserait, dans trois cas, un titre seul en bas de page. Piste non essayée : rendre tout listing insécable dans `kesh-style.sty`.

La mesure cherche chaque bloc entier sur une page. Elle se lance à la racine de l'arbre dont les PDF viennent d'être compilés :

```python
import glob, re, subprocess
n = lambda s: re.sub(r"[^a-z0-9]", "", s.lower())
for m, d in ("user-manual", "utilisateur"), ("admin-manual", "administration"):
    t = subprocess.run(["pdftotext", "-layout", f"docs/manual/fr/{m}.pdf", "-"],
                       capture_output=True, text=True).stdout
    pages, total = [n(p) for p in t.split("\f")], 0
    for f in sorted(glob.glob(f"docs/manual/fr/chapitres/{d}/*.tex")):
        s = open(f).read()
        for b in re.finditer(r"\\begin\{lstlisting\}(\[[^\]]*\])?\n(.*?)\\end\{lstlisting\}", s, re.S):
            total += 1
            if not any(n(b[2]) in p for p in pages):
                print(f"{f}:{s[:b.start()].count(chr(10)) + 1}", b[2].count("\n"), "lignes")
    print(m, total, "listings")
```

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Treize issues relues au code : huit retenues, cinq sorties. Deux lots proposés. Validation à lancer.
- **2026-12-26 — Passe 1 (Sonnet 5.6, complète, sur `73fa6de25`) : 0/1/5/6, remédiée en un lot.** Rapport hors dépôt, `kesh-gate-logs/e118/`. Chaque prémisse relue ; aucun finding réfuté.
  - **H1, L1, L5** : cinq listings coupés, non quatre ; mesure du bloc entier, refaite et écrite en D3. Script, test et `make` retirés, variante simple de l'orchestrateur. #731 passe des sûres aux issues traitées en partie.
  - **M1, M2** : D6, déclencheur et réponses réelles. Précision sur le rapport : une table ajoutée ou retirée rend `INVALID_BACKUP_STRUCTURE`, contrôlé avant le 409.
  - **M3** : Q2 retirée. **M4** : trois gardes, objet exact. **M5** : échec fermé, sixième cas, mutation M5.
  - **L2** : périmètre du `grep`. **L3** : six candidats au solde relus, deux retenus. **L4** : fiche technique et site français ajoutés à G25, formes anglaises à G18. **L6** : départ du lot B.
  - Décomptes : huit retenues, dont cinq sûres (six avant), deux conditionnelles, une en partie. Mutations : six, comme avant.
- **2026-12-26** — Réponses du Project Lead portées.
- **2026-12-26 — Passe 2 (Opus 5.6, complète, sur `9306d30a2`) : 0/0/4/7, remédiée en simplifiant.** Tendance : 0/1/5/6 → 0/0/4/7. Rapport hors dépôt. Aucun finding réfuté. Deux MEDIUM étaient nés des correctifs de la passe 1.
  - **M4, L4** : #731 sort de la story (D3, AC4 et T3 retirés) ; mesure et listings en annexe.
  - **M2, L3** : la table des réponses est retirée ; quatre phrases modestes à la place (D6).
  - **M1** : factices corrigés, mutation M7. **L1** : tous les textes nommés.
  - **M3** : un seul candidat au solde ; l'autre va en issue.
  - **L2** : formes neuves semées, site français lu par G18. **L5** : commentaire de `types.rs`. **L6** : 118-7 non close. **L7** : liste des gestes ; #2006 garde sa priorité.
  - Décomptes : 13 = 7 retenues (cinq sûres, deux conditionnelles) + 6 sorties ; mutations : 6 → 7.
- **2026-12-26 — Passe 3 (Sonnet 5.6, ciblée, sur `7caa86aae`) : 0/0/1/4, remédiée en un lot.** Tendance : 0/1/5/6 → 0/0/4/7 → 0/0/1/4. Aucun finding réfuté.
- **2026-12-26 — Passe 4 (Haiku, ciblée, sur `e9c32ca8b`) : 0/0/0/3. Validation terminée.** Tendance : 0/1/5/6 → 0/0/4/7 → 0/0/1/4 → 0/0/0/3. L-A (ordre des deux imports) et L-C (issue du niveau de rappel) corrigés. L-B écarté : la v0.31.0 porte la migration des loyers (`20261224000002_leases.sql`), #1447 peut donc s'y fermer.
  - **M1** : cinquième phrase (promesse du manuel, `:824`) ; D6 donne les cinq textes finaux. Ajout au remède : « ni nouveau format », car une version refuse un format plus récent que le sien.
  - **L1** : milestones, et sort du lot B sans la TVA. **L2** : M7 ne vise que le premier cas. **L3** : état au fichier d'epic. **L4** : chaque point signalé a son issue.
  - Aucun décompte ne change : 7 retenues, 6 sorties, 7 mutations. Passe 4, ciblée, à lancer.
- **2026-12-27 — Lot A livré, lot B en attente** (Opus 5.6). Lot A au stade `review` ; la fiche reste ouverte pour #2006 (après la TVA) et le solde.

### Dev Agent Record, lot A (2026-12-27, Opus 5.6)

**Étape 0**, à `1a884ab36`. Les prémisses des six issues du lot A tiennent.

**Fait.**

- **#2221** : le filtre joue la CI complète pour un fichier de `planning-artifacts/`, pour un chemin de station dans l'arbre de la tête et pour une recherche en échec. Factices corrigés. Textes de D2 au même commit.
- **#2064** : message de D1, au code et au manuel ; la puce du manuel se réduit à une règle.
- **#2234** : version et date en blanc sur les deux couvertures.
- **#1943** : G25 et G18 lisent la fiche technique et le site en français, et les sept textes anglais, par deux listes communes. `docs/manual/README.md` : `make fr brochure-en datasheet-en`, à l'étape de release aussi.
- **#1822** : repli anglais aligné sur `en-CH`. Aucun fichier de référence ne change.
- **#1447** : les cinq phrases de D6.

**Écarts à la fiche.**

1. Branche `story/118-6a-documentation-ci`, non `…-documentation-et-ci`.
2. **D5** : passer l'ancienne phrase dans les libellés des tests ne suffisait pas. L'outil commun qui classe les écarts (`crates/kesh-qrbill/src/fixtures.rs`, réservé aux tests) reconnaissait la mention par le repli : il admet maintenant les deux phrases et fournit les libellés des références, au lieu d'une copie par fichier de test.
3. Les pages du site se lisent sans le retrait des commentaires LaTeX : `%` y est du texte, et le reste de la ligne aurait échappé aux gardes.
4. Le plancher « lu à vide » de G25 passe de 100 à 50 lignes : la fiche technique anglaise en a 102.

**Mutations** : M1 à M5 et M7, toutes rouges (M4 en deux formes), plus une faute semée après « 100 % » dans `website/index.html`, rouge. M6 est au lot B. Rouge avant le code : quatre cas du filtre ; le test de `pdf.rs` pour #1822.

**Ce qui a tourné.** `kesh-qrbill` 237/237 (8 ignorés), `kesh-api` : tests de `bootstrap` 20/20 et `textes_coherents` 81/81 ; `cargo fmt --check` et clippy de tout l'espace de travail sans avertissement. Message de D1 et phrases de D6 comparés par script à la fiche, au code et au manuel : identiques. `ci-seuls-artefacts.test.sh`, aucune assertion en échec. `make fr` hors du dépôt, avant et après ; PDF d'administration aplati : « même s'il a été changé dans Kesh » y est.

**Ce qui n'a pas tourné.** Ni le gate complet, ni l'E2E complet (T6). Aucun PDF commité. #1447 et #1943 ne se ferment pas à la fusion (§ *Gestes de l'orchestrateur*).

**Captures** (hors du dépôt, `kesh-gate-logs/s118-6/`) : couverture des deux manuels, avant et après.

**Fichiers.** `scripts/ci-seuls-artefacts.sh`, `scripts/tests/ci-seuls-artefacts.test.sh`, `.github/workflows/ci.yml` (commentaire), `CLAUDE.md` (une phrase), `docs/ci.md`, `docs/guide-developpeur.md`, `docs/testing.md`, `docs/manual/README.md`, `docs/manual/shared/kesh-style.sty`, `docs/manual/fr/chapitres/administration/premier-demarrage.tex`, `crates/kesh-api/src/auth/bootstrap.rs`, `crates/kesh-api/tests/textes_coherents.rs`, `crates/kesh-qrbill/src/{types,pdf,fixtures}.rs`, `crates/kesh-qrbill/tests/{rendu_avant_apres,rendu_une_page}.rs`.

### Revue de code du lot A, passe 1 (2026-12-27)

Sonnet 5.6, complète, sur `1a884ab36..abd398162` : 0/0/2/5. Rapport hors dépôt, `kesh-gate-logs/e118/`. Remédiée en un lot (Opus 5.6) ; passe ciblée à venir.

- **M1** : le filtre n'exempte plus que `_bmad-output/implementation-artifacts/` (D2 élargie, AC3). Trois cas de test le tiennent ; le cas `planning-artifacts-bis/`, qui figeait l'ancien comportement, est retiré. **La phrase du `CLAUDE.md` n'est pas retouchée** : elle dit encore « hors `planning-artifacts/` », et sa mise à jour attend l'accord de Guy.
- **M2** : `docs/ci.md` dit d'abord quand le filtre saute les jobs, puis ce que cela impose aux quatre jobs.
- **L1** : le chemin de station figure aux deux textes. **L4** : les deux fiches techniques sont à la liste des PDF joints. **L5** : commentaire de `ci.yml` replié.
- **L2** : `le_site_et_les_textes_anglais_sont_tous_lus` compare les deux listes aux dossiers, au premier niveau (un sous-dossier n'est pas lu) ; `website/404.html` entre à la première. Les planchers « lu à vide » de G18 et de G25 passent de 50 lignes à 1000 octets, cette page étant courte.
- **L3** : G18 lit les pages du site sans leurs balises de mise en forme ni leurs espaces insécables. **Angles morts** : les attributs des balises retirées, les balises absentes de la liste, les autres entités HTML.

**A tourné** : `ci-seuls-artefacts.test.sh`, aucune assertion en échec ; `kesh-api` : `textes_coherents` 82/82, `mcp_matrice_manuel` 2/2, `configuration_transmise` 35/35, `audit_route_registry` 14/14 ; `kesh-db --lib le_manuel` 1/1 ; `cargo fmt --check`. Ni clippy, ni gate complet, ni E2E.

### Revue de code du lot A, passe 2 (2026-12-27)

Opus 5.6, ciblée, sur `abd398162..619af5f1e` : 0/0/0/3. Tendance : 0/0/2/5 (Sonnet) → 0/0/0/3 (Opus). **Revue terminée** ; gate complet en file.

- **L1, L2** : texte seul, au doc-comment et ci-dessus (angles morts de G18 ; listes contrôlées au premier niveau).
- **L3** : la phrase du `CLAUDE.md` reste en attente de l'accord de Guy, demandé par l'orchestrateur. D'ici là, elle dit sauté un fichier de `_bmad-output/` hors des deux dossiers connus, alors qu'il joue la CI complète ; il n'en existe aucun.

**A tourné** : `cargo fmt --check` et clippy de `kesh-api` (toutes cibles), sans avertissement.
