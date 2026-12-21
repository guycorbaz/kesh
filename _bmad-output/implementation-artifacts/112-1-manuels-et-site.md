# Story 112-1 : manuels français et site (lot sans risque ; #2164 et #1941 sortent du lot)

Status: drafted

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, pour l'Epic 112 (`epic/112-nettoyage`). Le code et les textes se lisent sur la branche de la 0.28.0 (`kesh-rel0280`, tête `ad81a4500`), le développement part de `main` après l'entrée de la 0.28.0. Étape 0 faite : les onze issues et leurs commentaires relus (`gh api`, lecture seule), chaque prémisse cherchée au code, aux sources `.tex`, aux catalogues et au site. Rien n'a été compilé ni exécuté pour cette fiche : aucune des mutations ci-dessous n'a encore été vue rouge. Lot **sans risque** : aucune migration, aucun changement de règle métier ni de contrat de l'API ; le seul code de production touché est du texte d'écran (quatre catalogues et leurs replis Svelte).*

## Questions pour Guy (ouvertes, avec recommandation)

**Q1. #2164 : le retrait des mentions « depuis la version X » entre-t-il dans cette story ?** Le relevé au 2026-12-20 compte **106 lignes (126 occurrences)** dans 13 fichiers, non « une soixantaine » (voir § 9). Les 13 chapitres touchés sont **tous non réécrits**, et chacun a sa story de l'Epic 77 encore en `backlog` (77-4, 77-5, 77-6, 77-7, 77-8, 77-9, 77-11, 77-12, 77-15, 77-20, 77-22) ou `drafted` (77-10b). Or la **D17 de l'Epic 77** (Project Lead, 2026-12-02) dit que ce retrait se fait « au fil de la réécriture de chaque chapitre, **jamais en un lot sur les chapitres non réécrits** », et le guide de rédaction (§ 13) en fait une règle du chapitre réécrit. Un retrait ici ferait double travail et des conflits de fusion avec ces stories. **Recommandation : #2164 sort de la story** (elle reste ouverte jusqu'au dernier chapitre) ; l'orchestrateur reporte l'inventaire du § 9 dans la fiche de chaque story de l'Epic 77 concernée. **Si Guy préfère retirer tout de suite** : quatre lots par chapitre (§ 9), une passe de revue chacun, et il lève la D17 pour ces 13 chapitres. La fiche est écrite pour la première branche ; ses tâches n'en dépendent pas.

**Q2. #1941 : s'arrête-t-on là ?** Déjà couverte (§ 10), à une demi-phrase près qui relève de `CLAUDE.md` (l'orchestrateur, pas une story). **Recommandation : fermer l'issue avec la preuve du § 10 une fois la phrase de `CLAUDE.md` posée.**

**Q3. #1801 : place et nom du chapitre.** La fiche le met au manuel d'administration, après « Mise à jour de Kesh » (`admin-manual.tex:38`), sous le titre « Migrer depuis un autre logiciel ». **Recommandation : accepter.** Pas de traduction DE/IT/EN : ces manuels n'existent pas encore (`docs/manual/{de,it,en}/` ne portent que des `README.md` et, pour l'anglais, la brochure et la fiche technique).

## Story

En tant que lecteur des manuels français,
je veux que leurs titres, leur glossaire, leurs renvois et leurs encadrés disent vrai et se lisent bien, et que le manuel d'administration explique comment reprendre ses livres d'un autre logiciel avec un agent IA, sans promettre ce que Kesh ne fait pas,
afin de ne trouver ni terme à éviter, ni règle fausse, ni promesse que l'API et le serveur MCP ne tiennent pas.

## Ce qui se lit au code et aux textes (`ad81a4500`)

| Issue | Prio | État | Décision |
|---|---|---|---|
| **#1919** | P4 | `faq-et-depannage-utilisateur.tex:12` : « Mon QR Bill ne s'affiche pas… » ; **un site de plus que l'issue** : `administration/annexes.tex:53` (`\item[QR Bill]`, glossaire de l'administration). Restent légitimes : le champ « à éviter » de `utilisateur/annexes.tex:59`, et les intitulés de liens `annexes.tex:213` (utilisateur) et `:67` (administration), qui reprennent le titre de la page de SIX. | **retenue** (§ 1) |
| **#1920** | P4 | **Treize** chapitres sans `\label` sur leur `\section` (la liste de l'issue est dépassée : *Premiers pas* en a un depuis sa réécriture ; § 2). | **retenue** |
| **#1921** | P3 | `utilisateur/annexes.tex:32` : « Kesh ne les comptabilise pas. » Faux : `facturation.tex:1103` (« Kesh comptabilise les frais de rappel quand le client les paie, jamais à l'envoi »), `premier-demarrage.tex:259`, annexe `utilisateur/annexes.tex:128` (0.24.0). Seul site (`grep` du symptôme sur manuels, site, README, catalogues, guide de l'API). | **retenue** (§ 3) |
| **#1448** | P3 | `mise-a-jour-de-kesh.tex:319` : « migration \emph{dirty} au journal ». Le journal porte `Échec des migrations : <message de sqlx>` (`crates/kesh-api/src/main.rs:238`), et le message de sqlx 0.8.6 est « migration {0} is partially applied; fix and remove row from `_sqlx_migrations` table » (`sqlx-core-0.8.6/src/migrate/error.rs:39`), sans le mot *dirty*. « Dans les quatre langues » : seul le français existe. | **retenue** (§ 4) |
| **#1915** | P3 | Titre `reconciliation-bancaire.tex:6` ; sous-titre de l'écran : `reconciliation-page-subtitle` (fr-CH `messages.ftl:1855` « Propositions automatiques de matching transaction ↔ facture. », de/en/it `:1768`) ; repli Svelte `routes/(app)/reconciliation/+page.svelte:63-64`. **Même défaut ailleurs** : `bank-accounts-tooltip-journal-account` (fr-CH `:2264`, « Permet à la réconciliation automatique de créer les écritures… », et ses trois jumelles ; repli `routes/(app)/bank-accounts/+page.svelte:1740`). Le sous-titre dit déjà « Propositions » : seul « automatiques » induit en erreur. | **retenue** (§ 5) |
| **#1264** | P4 | `reconciliation-group-account-check-retry` (fr-CH `:2059`, en/de/it `:1970`) ; repli et condition à `GroupSettlementModal.svelte:675-692` : la phrase s'affiche quand un compte **est déjà dans le champ et n'a pas été envoyé** (`differenceAccountId !== null && differenceAccountId !== sentAccountId`, `:684`), choisi **ou prérempli**. « Vérifiez le compte choisi » est donc inexact pour un compte prérempli. Deux tests figent le texte : `GroupSettlementModal.test.ts:897, :1054`. | **retenue** (§ 6) |
| **#1862** | P3 | **34** puces `% report …` dans `facturation.tex` : 27 `% report epic 75` et 7 `% report main` (`grep -c "% report"`). Aucune ne porte de marqueur `% R###`. Le plus grand marqueur du manuel est **R1774** (`prerequis-systeme.tex`), non R422 comme dit l'issue : la numérotation a dépassé le bloc du chapitre. | **retenue** (§ 7) |
| **#1839** | P4 | `kesh-style.sty:95` (`keshInfo` `0EA5E9`, **2,77:1** sur blanc) et `:88` (`keshSuccess` `16A34A`, **3,30:1**) servent de `coltitle` à `keshnote` (`:278`) et `keshtip` (`:298`), titre sur fond blanc (`boxed title style … colback=white`). Calculé avec la formule WCAG : `0369A1` donne **5,93:1**, `15803D` **5,02:1** (≥ 4,5:1). | **retenue** (§ 8) |
| **#2164** | P3 | Prémisse vraie, périmètre plus grand que dit (106 lignes) ; conflit avec la D17 de l'Epic 77. | **sortie** (Q1, § 9) |
| **#1941** | P3 | `website/README.md:28` dit déjà de pointer la brochure anglaise sur `kesh-brochure-en-X.Y.Z.pdf` (« refs #1941 », commit `19a1a43ed`) ; le site anglais la pointe déjà (`website/en/index.html:47, :224, :245`). Reste « le point 2 de l'audit de `CLAUDE.md` ». | **écartée** (Q2, § 10) |
| **#1801** | P3 | CR : un chapitre à écrire (§ 11). | **retenue** |

## § 1 — #1919 : « QR Bill » devient « QR-facture »

Le glossaire classe « QR Bill » parmi les termes à éviter (`utilisateur/annexes.tex:59`). Deux sites à corriger : le titre de la sous-section `faq-et-depannage-utilisateur.tex:12` (« Mon QR-facture ne s'affiche pas correctement, que faire ? », puis relire l'accord de la phrase) et l'entrée de glossaire `administration/annexes.tex:53` (`\item[QR-facture]`, définition inchangée). Les deux intitulés de lien vers SIX (`utilisateur/annexes.tex:213`, `administration/annexes.tex:67`) restent : ils citent la page d'un tiers. Contrôle : `grep -rniE "qr[ -]?bill" docs/manual/fr/chapitres | grep -v '\.png'` (le nom de la capture `facture-qrbill.png`, `facturation.tex:552`, n'est pas un texte lu) ne rend plus que ces trois lignes (`utilisateur/annexes.tex:59, :213` et `administration/annexes.tex:67`) ; `docs/manual/fr/*.tex` et les pages françaises du site (`website/*.html`) n'en portent aucune (`website/en/` garde « QR-bill », terme anglais légitime : `index.html:7, :44, :61, :82`). Sonde positive : la même commande, sans l'exclusion `.png`, rend **six** lignes avant le correctif (`utilisateur/annexes.tex:59, :213`, `facturation.tex:552`, `faq-et-depannage-utilisateur.tex:12`, `administration/annexes.tex:53, :67`), cinq avec l'exclusion.

## § 2 — #1920 : une étiquette sur chaque chapitre

Relevé (à rejouer à l'étape 0) : les `\section` de `docs/manual/fr/chapitres/*/*.tex` dont la ligne ne porte pas `\label{sec:…}` : `grep -L` ne suffit pas (le `\label` peut tenir à la ligne suivante) ; la commande est `for f in docs/manual/fr/chapitres/*/*.tex; do awk '/^\\section\{/{s=$0; getline n; if (s !~ /\\label/ && n !~ /\\label/) print FILENAME; exit}' "$f"; done`, qui lit aussi la ligne suivante (elle rend les treize fichiers ci-dessous ; une version qui ne lit que la ligne du `\section` en rend quatorze, `tracabilite-journal-d-audit.tex` compris). À `ad81a4500` : utilisateur : `annexes`, `carnet-d-adresses`, `ecritures-comptables`, `exercices-comptables`, `faq-et-depannage-utilisateur`, `gestion-de-votre-compte`, `plan-comptable`, `rapports-comptables`, `tableau-de-bord` (neuf) ; administration : `annexes`, `conformite-legale-suisse`, `monitoring-et-logs`, `securite` (quatre). `tracabilite-journal-d-audit.tex` a son `\label{sec:tracabilite}` à la ligne suivante : il ne compte pas.

Nom : `sec:` + le nom du fichier sans accent, sauf collision avec un `\label` existant (`grep -rn "label{sec:<nom>}" docs/manual` doit être vide avant). Propositions : `sec:ecritures`, `sec:exercices`, `sec:plan-comptable`, `sec:rapports`, `sec:tableau-de-bord`, `sec:carnet-adresses`, `sec:gestion-compte`, `sec:faq-utilisateur`, `sec:annexes-utilisateur`, `sec:securite`, `sec:monitoring`, `sec:conformite`, `sec:annexes-administration`. Le script de mesure les vise ensuite par `--label` (`scripts/langage-clair.py`, en-tête).

Garde : étendre la garde **G29** (`crates/kesh-api/tests/textes_coherents.rs:4650-4700`, `g29_controler_chapitre`) d'une règle (d) : le premier `\section` d'un chapitre porte un `\label` sur sa ligne ou la suivante ; sonde sur texte fabriqué (avec, sans, sur la ligne suivante). *Recouvrement* : la 112-2 touche le même fichier (#1942, #1943, #2044) ; les deux stories se fusionnent dans l'ordre 112-1 puis 112-2, ou le second arrivé reprend l'autre.

## § 3 — #1921 : le glossaire dit ce que Kesh fait des frais de rappel

`utilisateur/annexes.tex:32` : « Frais qu'un rappel réclame en plus du reste dû. Kesh les comptabilise quand le client les paie (\S\ref{sec:frais-de-rappel}). » (`sec:frais-de-rappel` : `facturation.tex:1099`, et le code : le paiement qui dépasse le reste dû, jusqu'aux frais non réglés, va au compte de produit des frais, `facturation.tex:1103`.) Le terme à éviter « frais de relance » reste. La règle est écrite **une fois** à `facturation.tex:1103` : le glossaire renvoie, il ne la redit pas.

Garde (négative, cheap) : dans `textes_coherents.rs`, un test cherche `ne (les )?comptabilise pas` dans le texte des manuels (`manuels_fr()`), sur la même ligne que « frais de rappel » ou dans l'entrée `keshterme{Frais de rappel}` ; sonde sur texte fabriqué. **Sans** cette garde la phrase fausse reviendrait à la prochaine réécriture : elle avait déjà été retirée du chapitre de la facturation (règles R358 et R359 retirées, `77-1a-inventaire-regles.md`) et restait au glossaire.

## § 4 — #1448 : le journal dit autre chose que « dirty »

`mise-a-jour-de-kesh.tex:319` : remplacer « (migration \emph{dirty} au journal) » par ce que le journal porte : une ligne `Échec des migrations` qui reprend le message de sqlx, `migration <numéro> is partially applied; fix and remove row from `_sqlx_migrations` table`. Le message est en anglais, produit par sqlx : le manuel le cite tel quel dans un `\keshcommand`/listing, une fois, avec une phrase qui dit ce qu'il signifie (la migration est restée inachevée ; **ne retirez pas la ligne avant d'avoir lu la suite du paragraphe**, qui explique pourquoi retirer la ligne ne suffit pas). Le reste du paragraphe ne change pas. Les autres chapitres ne portent pas le mot (`grep -rn "dirty" docs/manual/fr` : une seule ligne, la 319).

## § 5 — #1915 : « propose », non « automatique »

Au code, Kesh **propose** une facture ou une règle par transaction et l'utilisateur **accepte** : `kesh-reconciliation/src/matching.rs`, et `reconciliation-bancaire.tex:6-12` (« Kesh *crée* l'écriture… » à l'acceptation). Règle du `CLAUDE.md` : un appariement automatique propose, il ne crée jamais.

Sites (à rejouer par `grep -rniE "automatique|automatic|automatisch|automatica" crates/kesh-i18n/locales frontend/src docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`, puis trier : ne se corrigent que ceux qui disent que *la réconciliation* agit seule) :

| Site | Texte actuel | Direction |
|---|---|---|
| `reconciliation-bancaire.tex:6` (titre de sous-section) | « Réconciliation automatique » | « Les propositions de réconciliation » (la légende de la capture dit déjà « Propositions de réconciliation ») |
| `reconciliation-page-subtitle`, fr-CH `:1855`, de/en/it `:1768` ; repli `+page.svelte:63-64` ; commentaire `+page.svelte:2` | « Propositions automatiques de matching transaction ↔ facture. » | « Propositions de rapprochement entre transactions et factures : rien n'est écrit tant que vous n'acceptez pas. » (quatre locales ; « matching » n'est pas un mot du glossaire) |
| `bank-accounts-tooltip-journal-account`, fr-CH `:2264`, en `:2175`, it `:2175` (de à relever), repli `bank-accounts/+page.svelte:1740` | « Permet à la réconciliation automatique de créer les écritures vers le bon compte » | « Permet à la réconciliation de proposer les écritures vers le bon compte » (même sens dans les trois autres locales) |

**Hors lot, assumé** : la sous-section « Règles d'affectation automatique » (`reconciliation-bancaire.tex:272`) décrit des règles que l'utilisateur écrit ; les commentaires `# Story 8-4 … automatique` des catalogues ne sont pas montrés à l'écran. Le chapitre « Bienvenue » dit déjà la règle juste (issue).

Les quatre catalogues et les replis se changent ensemble. **Deux gardes distinctes** : la garde **G9** (`textes_coherents.rs:19, :835`) ne porte que sur les **replis Rust** (« les replis Rust égalent la valeur fr-CH de leur clé ») ; elle ne voit pas un repli Svelte. Le repli Svelte est gardé par Vitest, `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` (« croise le relevé avec le catalogue `fr-CH` » : un repli qui diverge d'une clé présente au catalogue y rougit, hors les douze entrées de `TOLEREES`). `loader.rs::parity_between_locales` garde l'égalité des clés entre locales. Étape 0 : vérifier que le relevé de cette garde voit les clés `reconciliation-page-subtitle` (`+page.svelte:63`) et `bank-accounts-tooltip-journal-account` (`bank-accounts/+page.svelte:1740`) ; si l'une lui échappe, la fiche ajoute l'assertion qui la couvre.

**Message it-CH touché** : l'infobulle `bank-accounts-tooltip-journal-account` it-CH (`messages.ftl:2175`) tutoie (« Collega … se ne hai diversi distinti ») ; puisque le message change de toute façon, il est réécrit en entier au « voi » (« Collegate … se ne avete diversi distinti … »). C'est le seul message italien touché ici ; #1783 (sortie du lot de la 112-5, Q10) reste ouverte pour les autres.

**Site voisin à classer à l'étape 0** : `mise-a-jour-de-kesh.tex:677` dit « n'était proposée ni au rapprochement automatique ni par une règle » (contexte historique d'une ancienne version : décrit la reprise des transactions, non une action seule de Kesh) ; il est gardé tel quel ou reformulé (« ni au rapprochement ni par une règle »), et la décision est consignée au Change Log.

## § 6 — #1264 : « vérifiez le compte indiqué »

Texte visé (variante simple : un mot) : fr-CH « Kesh demande un compte pour l’écart : vérifiez le compte indiqué, puis enregistrez de nouveau. » ; de : « … Prüfen Sie das angezeigte Konto … » ; en : « … check the account shown, then save again. » ; it : « … verificate il conto indicato, poi registrate di nuovo. ». Repli `GroupSettlementModal.svelte:689` (apostrophe typographique `’`, comme le catalogue) ; tests `GroupSettlementModal.test.ts:897, :1054` à l'identique. **Recoupement avec la 112-5a** (#2078 touche `GroupSettlementModal.svelte:976`, le même test et les quatre catalogues) : les deux stories se fusionnent dans l'ordre 112-1 puis 112-5a, ou le second arrivé reprend l'autre ; la 112-5a le déclare aussi. « Indiqué » vaut pour le compte choisi comme pour le compte prérempli, sans autre branche (pas de deuxième phrase selon l'origine du compte : cas qui ne fausse ni les comptes ni les données).

## § 7 — #1862 : les 34 puces reportées reçoivent un marqueur

1. **Inventaire clos** : `grep -n "% report" docs/manual/fr/chapitres/utilisateur/facturation.tex` rend 34 lignes (27 `% report epic 75`, 7 `% report main` : `:563` et six autres, relevées à l'étape 0). Chaque ligne est lue dans son contexte ; **le reste du manuel n'en porte aucune** (`grep -rln "% report" docs/manual` : ce seul fichier).
2. **Une règle, un marqueur** : chaque puce prend `% R<n>` à la place de `% report …`, avec `n` à partir du **plus grand marqueur du manuel plus un** (`grep -rhoE "% R[0-9]+" docs/manual/fr | sed 's/% R//' | sort -n | tail -1` : 1774 à `ad81a4500`, donc R1775…). Une puce qui ne porte pas une règle visible (sa phrase continue la précédente) partage le marqueur de sa voisine.
3. **Chaque règle se lit au code** (guide de rédaction, § 6) : pour les 27 puces de l'Epic 75 (réponse perdue à la création d'une facture ou d'un avoir : avis « a peut-être abouti », relecture, `Annuler`, `J'ai vérifié, elle n'existe pas`), le site est dans `frontend/src/lib/components/invoices/InvoiceForm.svelte` et la page de la facture ; pour les 7 de `main` (IBAN étranger et QR-IBAN, délai de 45 s de l'envoi, 60 s du lot : `facturation.tex:563-564, :707, :1001-1002`), dans `crates/kesh-qrbill/src/validation.rs` et `invoice_email.rs`. Une puce que le code dément se corrige (et se dit au Change Log), non se numérote.
4. **Inventaire** : un fichier `_bmad-output/implementation-artifacts/112-1-inventaire-regles.md` (comme les `77-*-inventaire-regles.md`) : marqueur, énoncé court, site du code (fichier:ligne). On n'écrit pas dans `77-1a-inventaire-regles.md` (story close).
5. **La convention** s'écrit une fois, au guide de rédaction (`docs/manual/guide-de-redaction.md`, § 12, nouvelle ligne du tableau et trois phrases) : une puce qui entre par une fusion porte son marqueur `% R###` dès la fusion, tiré du plus grand marqueur du manuel ; la marque `% report` n'existe plus ; l'inventaire de l'epic fusionné la reçoit dans la même PR. La mention « le contrôle en liste fermée de la 77-1c rejettera » de l'issue est sans objet ici : la 77-1c est `drafted`, aucun contrôle n'existe encore (`scripts/langage-clair.py` ne fait que **compter** les marqueurs).

## § 8 — #1839 : titres d'encadrés à 4,5:1

Comme `keshWarningText` (`kesh-style.sty:92-94`, #1782) : deux couleurs de texte neuves, employées par le seul `coltitle`, le cadre et le fond gardant leur teinte : `\definecolor{keshInfoText}{HTML}{0369A1}` (5,93:1, famille bleu ciel) et `\definecolor{keshSuccessText}{HTML}{15803D}` (5,02:1, famille vert) ; `coltitle=keshInfoText` à `:278`, `coltitle=keshSuccessText` à `:298`. **Ne pas changer** `keshInfo` ni `keshSuccess` : la mise en liste (`:255, :257`) et les brochures (`marketing-brochure.tex` fr `:154-175, :436, :460`, en `:153-174, :435, :459`) les emploient ; la brochure est exclue de l'Epic 77 (D4). Contrôle : le calcul du contraste est refait par le développeur (formule WCAG 2.x, luminance relative des deux teintes sur `FFFFFF`) et écrit au Dev Agent Record ; le titre de `keshdanger` (`keshError`, `DC2626`, 4,83:1) est déjà conforme : hors lot. Pas de PDF commité.

## § 9 — #2164 : relevé des mentions de version, par chapitre (si Q1 le retient)

Commande de l'issue, rejouée sans `mise-a-jour-de-kesh.tex` ni les `annexes.tex` : `grep -rniE "depuis la (version|v[0-9])|avant la version" docs/manual/fr/chapitres --include=*.tex`. **106 lignes, 126 occurrences** (`grep -c` et `grep -o | wc -l`), non « une soixantaine » : l'inventaire de l'issue omet quatre chapitres (`carnet-d-adresses` 2, `comptes-prestataires` 3, `faq-et-depannage-utilisateur` 3, `tableau-de-bord` 1) et sous-compte les autres. Lignes par fichier : `factures-fournisseurs-et-paiements` 37 ; `securite` 15 ; `reconciliation-bancaire` 15 ; `ecritures-comptables` 10 ; `exercices-comptables` 7 ; `plan-comptable` 6 ; `rapports-comptables` 4 ; `comptes-prestataires` 3 ; `faq-et-depannage-utilisateur` 3 ; `carnet-d-adresses` 2 ; `sauvegarde-et-restauration` 2 ; `comptes-bancaires` 1 ; `tableau-de-bord` 1 (total 106 ✓). D'autres formes (« dès la 0.x », « jusqu'à la v0.x », « (v0.13.2) ») existent : environ 180 jetons de version au corps de ces fichiers ; à compter par chapitre à la story de réécriture.

**Découpage proposé, si Guy retire quand même tout de suite** : lot A, administration (`securite` 15 + `sauvegarde-et-restauration` 2 = 17) ; lot B, `factures-fournisseurs-et-paiements` (37) ; lot C, `ecritures-comptables`, `exercices-comptables`, `plan-comptable`, `comptes-bancaires`, `tableau-de-bord` (25) ; lot D, `reconciliation-bancaire`, `rapports-comptables`, `carnet-d-adresses`, `comptes-prestataires`, `faq-et-depannage-utilisateur` (27). Chaque mention retirée laisse une phrase complète et vraie ; une information d'usage réelle (« une facture figée avant la version… ») se reformule par ce que l'utilisateur voit (guide § 13) ; l'annexe « Ce qui a changé » garde l'historique ; une règle propre à d'anciennes données garde son marqueur `% R###`. Quatre stories (112-1a à 112-1d) plutôt qu'une : au-delà de **cinq modules** ou de ~25 lignes réécrites par passe, la validation recycle.

## § 10 — #1941 : déjà couverte

Preuve : `website/README.md:28` (« the English site links to `kesh-brochure-en-X.Y.Z.pdf` (`make brochure-en`), attached to the release »), ajoutée avec `refs #1941` par le commit `19a1a43ed` ; `grep -rn "Brochure (French)" website README.md` ne rend rien ; `website/en/index.html:47, :224, :245` pointent `kesh-brochure-en-0.27.0.pdf`. Reste la seconde moitié du correctif de l'issue, « le point 2 de l'audit de release de `CLAUDE.md` » : `CLAUDE.md` n'est modifié par aucune story (D18 de l'Epic 77 vaut pour le principe) ; l'orchestrateur écrit au point 2, après « les URL des manuels et de l'installation portent le tag de la release », « et le lien de la brochure anglaise (`kesh-brochure-en-X.Y.Z.pdf`) ». Aucune tâche pour le développeur.

## § 11 — #1801 : le chapitre « Migrer depuis un autre logiciel »

**Principe.** Le chapitre décrit une **méthode** qu'un administrateur conduit avec un agent IA, et ce que Kesh y apporte réellement : son API REST (pour écrire) et son serveur MCP (pour **contrôler**). Il ne promet ni import, ni garantie de résultat (décision du Project Lead du 2026-11-29 : aucun import générique), ne nomme **aucun** logiciel ni entreprise (guide § 14, garde G26 : aucun nom de l'ancien logiciel, même en exemple) et ne cite aucun chiffre de client.

**Ce que le code autorise, lu (chaque phrase du chapitre s'y appuie ; le développeur rejoue les lectures à l'étape 0).**

| Constat | Source |
|---|---|
| Une clé d'API REST est `read` ou `read-write`, sur toute l'API de la société ; elle se crée à l'écran (Paramètres → Clés API), jamais par l'API ; la permission est le rôle du créateur **croisé** avec la portée ; une clé `read` refuse toute écriture (`403 API_KEY_READ_ONLY`). | `docs/api-external.md:71-76, :3611-3614` ; `securite.tex:95-100` |
| **L'administration est fermée aux clés** : utilisateurs, taux et codes de TVA, réglages de facturation, réouverture d'un exercice, **création de groupes du plan** (`POST /accounts/groups`). Ces gestes se font à l'écran, par un Administrateur ; la création de groupes du plan est ouverte aussi au Comptable à l'écran, mais **refuse toute clé** (`API_KEY_OPERATION_FORBIDDEN`). | `api-external.md:78-83, :94, :3618-3620` ; `securite.tex:101-104` ; `crates/kesh-api/src/lib.rs:692-698` (groupes : « Administrateur et Comptable ; fermée à toute clé d'API ») |
| **Aucune limite de débit par clé.** | `api-external.md:3614` |
| Les écritures : `POST /fiscal-years`, `POST /accounts`, `POST /contacts`, `POST /journal-entries` sont ouvertes aux clés `read-write` (rôle Comptable ou Administrateur du créateur). | `crates/kesh-api/src/lib.rs:692, :755-757, :907, :1137` |
| Les soldes d'ouverture : `POST /opening-balances` n'est admis que si le premier exercice est ouvert **et** la société sans écriture ; ensuite on complète compte par compte par `POST /opening-balances/complete`. | `routes/opening_balances.rs:228-250` (refus `ALREADY_HAS_ENTRIES`, `FIRST_YEAR_CLOSED`) et `:319` (`status_response`, qui dit `can_enter` et `reason`) ; `api-external.md:311-312` |
| Une écriture **identique** à une écriture existante est refusée (`409 JOURNAL_ENTRY_PROBABLE_DUPLICATE`), sauf `confirmNotDuplicate: true` ; une réponse perdue ne se rejoue pas à l'aveugle. | `api-external.md:433-443` |
| Une écriture est refusée hors d'un exercice ouvert, dans une période verrouillée, sur un compte non imputable, ou déséquilibrée. | `api-external.md:3659` (`ACCOUNT_NOT_POSTABLE`) et § « Saisir une écriture » |
| **Le serveur MCP n'écrit rien dans les livres** : ses outils lisent (balance, grand livre, bilan, écritures, plan, exercices) ; seul `proposer_prompt` écrit, une version de prompt à approuver. Une clé MCP n'est pas une clé REST. Sous la politique de validation « requise » (le défaut), chaque réponse d'outil attend la validation d'un Administrateur à l'écran. | `le-serveur-mcp.tex:6-43, :99-105, :139-183` |

**Conséquence pour le plan du chapitre** (celui de l'issue, corrigé) :

1. *Ce que c'est* (concept) : migrer = reprendre le plan, les contacts, les soldes d'ouverture et les écritures de l'exercice courant ; Kesh n'importe rien seul ; l'agent lit l'ancien logiciel avec **ses** accès, écrit dans Kesh par l'**API REST**, et vérifie par le **serveur MCP** ou l'API en lecture.
2. *Comment faire* (étapes, ≤ 20 mots chacune) : (a) installation jetable et sauvegarde complète d'abord (renvoi à `sec:sauvegarde-avant-maj` et `sec:sauvegarde-et-restauration`, sans les recopier) ; (b) créer l'exercice et choisir le plan à l'écran (onboarding), créer les **groupes** du plan à l'écran (Administrateur ou Comptable ; jamais par une clé) ; (c) créer une clé REST `read-write` au rôle Comptable, durée courte, et une clé MCP de lecture ; (d) plan comptable, puis contacts, puis soldes d'ouverture, puis écritures, dans cet ordre ; (e) comparer la balance de Kesh à celle de l'ancien logiciel, compte par compte ; (f) révoquer les clés ; (g) rejouer sur la vraie installation. Une consigne type pour l'agent en listing (`lstlisting`), **sans** donnée réelle ni nom de logiciel, qui dit : lire seulement l'ancien logiciel, ne pas deviner un compte, s'arrêter au premier refus de Kesh, ne jamais rejouer une écriture sans la relire (`GET /journal-entries`).
3. *Règles et limites* (partie c, une puce ou ligne de tableau par règle, chacune `% R###`) : les lignes du tableau ci-dessus ; plus : « Kesh ne garantit pas que la migration soit complète : seule la balance comparée le montre » ; « une pièce justificative ne se joint pas à une écriture par l'API » **à confirmer au code avant d'écrire** : `grep -nE "post\(" crates/kesh-api/src/lib.rs | grep -i document` ne rend que les pièces d'un décompte de TVA et le document source d'une facture fournisseur importée (`lib.rs:824, :1028`) ; si c'est confirmé, le chapitre le dit et renvoie à l'import du dossier de documents ; sinon, il ne dit rien des pièces ; « ne donnez à l'agent que les droits nécessaires » (clé `read` pour tout ce qui lit ; `read-write` seulement pour l'écriture, retirée après).

**Ce que le chapitre ne dit pas** : aucun mot de TVA ou de décompte repris (Kesh les tire des écritures codées, hors périmètre de la méthode) ; aucune promesse de reprise des factures émises, des rappels, des pièces ou de l'historique de l'ancien logiciel. S'il faut les reprendre, le manuel n'en décrit pas la méthode (une phrase le dit).

**Mise en place.** Fichier `docs/manual/fr/chapitres/administration/migrer-depuis-un-autre-logiciel.tex`, `\label{sec:migrer-livres}` sur son `\section`, trois parties (`\keshconcept`, `\keshmiseenoeuvre`, `\keshregles`) ; ligne `administration/migrer-depuis-un-autre-logiciel` à `docs/manual/chapitres.txt` et `\input` à `admin-manual.tex:38` (sinon G29 échoue) ; la note des chapitres déjà réécrits (`a-propos-de-ce-manuel.tex:65-75`) l'ajoute. Écriture au guide (`docs/manual/guide-de-redaction.md`) : phrases ≤ 25 mots, étapes ≤ 20, paragraphes ≤ 5 phrases, impératif, un terme par notion (glossaire), ni numéro de version ni numéro d'issue. Mesure : `python3 -I scripts/langage-clair.py mesure|glossaire|structure docs/manual/fr/chapitres/administration/migrer-depuis-un-autre-logiciel.tex --label sec:migrer-livres` sans écart. Les noms d'écran se lisent au catalogue fr-CH.

## Critères d'acceptation

1. **AC1 (#1919)** : le grep du § 1 ne rend plus que trois lignes autorisées ; l'entrée du glossaire d'administration s'appelle « QR-facture ».
2. **AC2 (#1920)** : les treize chapitres du § 2 portent un `\label{sec:…}` unique ; la garde G29 (d) rougit si un chapitre n'en porte pas (M2) ; la compilation n'a aucun `undefined reference` ni `multiply defined`.
3. **AC3 (#1921)** : l'entrée « Frais de rappel » dit que Kesh comptabilise les frais quand le client les paie et renvoie à `sec:frais-de-rappel` ; la garde négative du § 3 est verte, et rouge sur l'ancienne phrase (M3).
4. **AC4 (#1448)** : `mise-a-jour-de-kesh.tex:319` cite le message réel de sqlx et ne contient plus « dirty » ; `grep -rn "dirty" docs/manual/fr` est vide.
5. **AC5 (#1915)** : aucun titre, sous-titre ou infobulle des sites du § 5 ne dit que Kesh réconcilie « automatiquement » ; quatre catalogues et replis changés ensemble ; la garde Vitest des replis (`i18n-repli-divergent-actif.test.ts`) et `parity_between_locales` verts ; G9 reste verte (elle ne porte que les replis Rust).
6. **AC6 (#1264)** : la phrase dit « le compte indiqué » dans les quatre locales, son repli et ses deux tests.
7. **AC7 (#1862)** : `grep -c "% report" facturation.tex` rend 0 ; les 34 puces portent un marqueur ; l'inventaire `112-1-inventaire-regles.md` les liste avec leur site du code ; la convention est au guide ; aucune puce n'est numérotée sans lecture du code.
8. **AC8 (#1839)** : les titres des encadrés *Note* et *Astuce* sont à ≥ 4,5:1 sur blanc (calcul écrit au Dev Agent Record) ; le PDF compilé hors dépôt les montre ; `keshInfo` et `keshSuccess` inchangés.
9. **AC9 (#1801)** : le chapitre du § 11 existe, mesuré sans écart, chaque règle de la partie (c) porte son marqueur et son site du code dans l'inventaire ; aucun nom de logiciel ni d'entreprise (G26 vert) ; il ne promet ni import, ni reprise de pièces, ni garantie ; G29 vert.
10. **AC10** : aucun PDF commité ; `git diff --stat` ne nomme, hors `docs/` et `_bmad-output/`, que les catalogues, les deux pages Svelte, `GroupSettlementModal` et son test, et `textes_coherents.rs`.

## Tâches (tests d'abord)

- [ ] **0. Étape 0** : rejouer les greps des §§ 1 à 10 (QR Bill, `\label`, « ne les comptabilise pas », « dirty », « automatique », `% report`, contraste) ; ils doivent redonner les tableaux ci-dessus ; sinon corriger la fiche (Change Log).
- [ ] **1. Tests rouges d'abord** : garde G29 (d) des étiquettes (sonde) ; garde négative des frais de rappel (sonde) ; modifier d'abord les deux tests de `GroupSettlementModal.test.ts` (rouges contre l'ancien texte) ; la garde Vitest des replis verte contre les replis Svelte.
- [ ] **2. #1919, #1920, #1921, #1448** : sites des §§ 1 à 4.
- [ ] **3. #1915, #1264** : catalogues (quatre locales), replis Svelte, tests ; recette visuelle (ci-dessous).
- [ ] **4. #1862** : étapes 1 à 5 du § 7.
- [ ] **5. #1839** : § 8, `make user admin` **hors dépôt**, titres relus au PDF.
- [ ] **6. #1801** : § 11 : étape 0 propre (lire chaque source du tableau), puis le chapitre, son inventaire de règles, sa mesure.
- [ ] **7. Manuel (règle « toute règle visible s'écrit au manuel »)** : les règles que cette story **rend visibles ou corrige** : (i) chaque règle de la partie (c) du chapitre de migration (tableau du § 11, une fois) ; (ii) le glossaire et `sec:frais-de-rappel` disent la comptabilisation des frais ; (iii) le journal de l'échec de migration (§ 4) ; (iv) « Kesh propose, vous acceptez » au chapitre de la réconciliation (déjà écrit au § introductif, `reconciliation-bancaire.tex:3` : le titre le disait faux) ; (v) la phrase de la demande de compte pour l'écart dit « indiqué » : aucune règle neuve, le manuel du règlement groupé (`reconciliation-bancaire.tex`, section du règlement groupé) est relu contre le nouveau texte. Une règle s'écrit une fois, ailleurs on renvoie.
- [ ] **8. Propagation (grep du symptôme)** : `QR Bill`, `ne les comptabilise`, `dirty`, `automatique`, `vérifiez le compte choisi`, `% report` sur tout le dépôt (code, tests, doc-comments, fiches, quatre catalogues, replis Svelte, manuels, site, README) ; traiter tout site de la classe dans le même patch.
- [ ] **9. Contrôles et gate** (ci-dessous), Dev Agent Record, File List, Notes de version.

## Mutations (production : le texte d'écran)

- **M1** : remettre « le compte choisi » dans le **seul** repli de `GroupSettlementModal.svelte:689` : le test de `GroupSettlementModal.test.ts:897` rougit.
- **M2** : retirer un `\label` de chapitre (par exemple `sec:ecritures`) : G29 (d) rougit ; le remettre.
- **M3** : remettre « Kesh ne les comptabilise pas. » au glossaire : la garde négative du § 3 rougit.
- **M4** : changer la valeur fr-CH de `reconciliation-page-subtitle` sans son repli (`+page.svelte:63-64`) : la garde Vitest `i18n-repli-divergent-actif.test.ts` rougit (G9, qui ne porte que les replis Rust, ne rougit pas : ce n'est pas elle qui tue M4). Si le relevé ne voit pas la clé, la fiche ajoute l'assertion qui la couvre (étape 0). (Après chaque `cp`/`mv` d'une mutation, toucher le fichier : cargo garde le binaire muté.)

## Contrôles

- **Manuels** : `docs/manual/` copié hors dépôt (`kesh-gate-logs/e112-1/manuel/`, comme `scripts/manuel-identite.sh` : `shared/` et `screenshots/` compris), `make admin user` là, puis, de chaque PDF, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` aplati avant de greper ; **jamais** de PDF commité (`git status --porcelain` sans `.pdf`).
- **Langage clair** (guide de rédaction, cité dans le prompt de développement et de revue, D10) : le script du § 11 sur le chapitre neuf et sur les passages touchés des chapitres réécrits (`facturation`) ; le manuel est lu contre le code **PDF compris** à chaque passe de revue.
- **Tests Rust** : `cargo test -p kesh-api --test textes_coherents --test configuration_transmise --test mcp_matrice_manuel`, `cargo test -p kesh-i18n` ; Vitest `i18n-repli-divergent-actif.test.ts` (garde des replis Svelte).
- **Frontend** : `cd frontend && npm run check && npm run lint-i18n-ownership && npm run test:unit && npm run build`, sous `scripts/mem-guard.sh`.

## Gate adapté aux fichiers touchés

- Entre deux passes : le gate ciblé de la rubrique précédente (+ `cargo fmt --all -- --check` et `clippy` si `textes_coherents.rs` change).
- Clôture : gate complet et E2E complet (le fichier d'epic exige le gate complet de chaque story) ; la base se remet à zéro avant (`CLAUDE.md`, § *Base de gate*). Aucun nouveau `data-testid` : les E2E existants ne contrôlent par aucun libellé traduit les textes changés (`grep -rn "Propositions automatiques\|vérifiez le compte\|Réconciliation automatique" frontend/tests` vide à l'étape 0).
- **Recette visuelle** (contrôles visibles touchés, base de démonstration, thème clair, captures hors dépôt dans `kesh-gate-logs/e112-1/`, jointes au Dev Agent Record et au prompt de revue) : (1) l'écran *Réconciliation* avec son sous-titre, quatre locales ; (2) l'infobulle du champ *Compte comptable lié* de l'écran *Comptes bancaires* ; (3) le dialogue du règlement groupé à l'état « le serveur demande un compte alors qu'un compte est déjà dans le champ » (obtenu en E2E avec la réponse du serveur simulée si la base de démonstration ne le produit pas) ; (4) les encadrés *Note* et *Astuce* du PDF.

## Notes de version (numéros de release, pour le CHANGELOG)

- **Manuel d'administration** : nouveau chapitre « Migrer depuis un autre logiciel » (la méthode avec un agent IA, l'API REST et le serveur MCP, le contrôle par la balance) ; la mise à jour cite le message réel d'une migration inachevée.
- **Manuels** : le glossaire dit que Kesh comptabilise les frais de rappel quand le client les paie ; « QR-facture » partout ; titres des encadrés plus lisibles ; chaque chapitre porte son étiquette.
- **Écrans** : la réconciliation et l'infobulle du compte lié disent que Kesh *propose* ; le règlement groupé dit « le compte indiqué ».
- Pas de migration, aucun changement de contrat de l'API.

## Angles morts assumés (les cas rares s'écrivent)

- Les intitulés de liens vers la page de SIX gardent « QR Bill » (titre d'un tiers).
- Le chapitre de migration ne décrit pas la reprise des factures émises, des rappels, des pièces ni de l'historique : il le dit en une phrase ; aucune méthode n'est éprouvée ici.
- Le message de sqlx est cité en anglais : une montée de sqlx qui le reformulerait rendrait la citation périmée (cas rare, sans effet sur les comptes, écrit ici et non codé).
- La garde de § 3 ne voit pas d'autres tournures (« ne passe pas en comptabilité les frais ») : relue à la revue.

## Hors périmètre

- #2164 (Q1), #1941 (Q2). Les autres manuels (DE, IT, EN) : inexistants. La brochure : exclue de l'Epic 77, mais `keshInfo` et `keshSuccess` y restent.
- Les chapitres de l'Epic 77 non réécrits ne le sont pas ici : seuls les sites nommés se corrigent.

## Change Log

- 2026-12-20 — Fiche rédigée (Sonnet 5.5). Écarts avec les issues, lus aux textes : #1919 compte un site de plus (glossaire d'administration) ; #1920 compte treize chapitres, non cinq ; #1862 : le plus grand marqueur est R1774, non R422 ; #2164 compte **106 lignes**, non « une soixantaine », et heurte la D17 de l'Epic 77 ; #1941 est déjà couverte pour le site ; #1915 ajoute l'infobulle du compte lié ; #1448 : un seul manuel français existe.
- 2026-12-21 — **Passe P1 (Opus 5.5), remédiée** (Sonnet 5.5). Décompte de la fiche inchangé : **11 issues** au lot de la fiche, dont #2164 et #1941 sorties, soit 9 retenues (rien d'ajouté, rien retiré). Corrigés : V1-112-1-1 (contrôle du § 1 : exclusion des noms de capture, sonde à six lignes, intitulé SIX à `:213`, site anglais `website/en/` légitime) ; V1-112-1-2 (G9 ne porte que les replis Rust : AC5, M4 et § 5 réécrits sur la garde Vitest `i18n-repli-divergent-actif.test.ts`, étape 0 sur la visibilité des deux clés) ; V1-112-1-3 (`dirty` à `:319`, commande du § 2 qui lit la ligne suivante) ; V1-112-1-4 (groupes du plan : Administrateur ou Comptable à l'écran, jamais une clé ; site du contrôle `opening_balances.rs:228-250, :319`) ; V1-112-1-5 (recoupement avec la 112-5a, ordre de fusion) ; V1-112-1-6 (`mise-a-jour-de-kesh.tex:677` à classer à l'étape 0 ; message it-CH réécrit au « voi »). Réfutés : aucun. Prémisses relues au code : `grep -rniE "qr[ -]?bill"` (six lignes), `textes_coherents.rs:19, :835`, en-tête de `i18n-repli-divergent-actif.test.ts`, `lib.rs:692-698`, `mise-a-jour-de-kesh.tex:319, :677`, `it-CH/messages.ftl:2175`, commande awk du § 2 rejouée (treize fichiers).
