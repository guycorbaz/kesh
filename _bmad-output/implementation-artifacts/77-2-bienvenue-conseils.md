# Story 77-2 : chapitres « Bienvenue » et « Conseils d'utilisation au quotidien » en langage clair (#1507)

Status: drafted

*Fiche rédigée le 2026-12-05 (Sonnet 5.5), selon `bmad-create-story`, sur la branche `story/77-2-bienvenue-conseils`
partie de `epic/77-documentation-langage-clair` à `980820ae2` (v0.24.1 reprise). **Aucune migration, aucun code de
production, aucun changement d'API, aucun E2E** (décision de Guy pour les stories de documentation de l'Epic 77).
Aucune compilation ni aucun gate lancé pour écrire la fiche. Les PDF ne se commitent pas.*

## Motif

Le chapitre « Bienvenue » est la première page que lit un visiteur du manuel. Il contient des promesses que Kesh ne
tient pas. Le Project Lead l'a dit : « Enlève les promesses qui n'existent pas : c'est dangereux. » Cette story
réécrit U1 et U24 selon le guide (`docs/manual/guide-de-redaction.md`), **retire chaque promesse sans preuve**, et
pose la note « chapitres réécrits » en tête du manuel.

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` (28 lignes) | réécrit |
| `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex` (45 lignes) | réécrit |
| `docs/manual/fr/chapitres/utilisateur/annexes.tex`, annexe `sec:evolutions-par-version` | seulement si une mention de version quitte le corps (aucune n'y est, à confirmer) |

**Hors périmètre.** Les autres chapitres (une règle visible fausse y relève de leur story, ou d'une issue) ; `chapitres.txt`
et les fichiers maîtres (aucun chapitre ne s'ajoute, ne se retire, ne se renomme) ; `CLAUDE.md` (D18) ; la brochure et
le site (77-32) ; les traductions (D7). Les étiquettes existantes se conservent, dont `sec:responsabilite-utilisateur`.
Deux étiquettes neuves, pour la mesure : `sec:bienvenue` et `sec:conseils-quotidien` sur les `\section`.

## Relevé des affirmations du chapitre actuel

Chaque ligne a sa preuve au code, ou est marquée **à vérifier à l'étape 0** (E0). Le développeur relit chaque preuve
au code de la tête de branche, puis écrit au Dev Agent Record le fichier et la ligne lus.

### Promesses à retirer ou à corriger

| # | Affirmation actuelle | Constat | Sort |
|---|---|---|---|
| P1 | « générer **tous les rapports légaux nécessaires** » (U1) | Aucun code ne définit « nécessaire » ni « légal ». Kesh produit les rapports listés au chapitre *Rapports comptables* (bilan, compte de résultat, balance, grand livre, balance âgée, journal, décompte de TVA) ; la conformité relève de l'utilisateur (U1, « Votre responsabilité ») | **retirée** ; la phrase nomme les rapports, sans « légal » |
| P2 | « réconcilier **automatiquement** vos paiements » (U1) | Kesh **propose** un rapprochement, l'utilisateur l'accepte : `messages.ftl` l. 1705 (« Propositions automatiques… »), l. 1716 (« Une seule proposition est affichée par transaction »), `crates/kesh-reconciliation/src/matching.rs` l. 15 (score). Règle de `CLAUDE.md` : un appariement propose, il ne crée jamais. E0 : lire l'acceptation (route et écran) | **corrigée** : « Kesh propose une facture ou une règle d'affectation pour chaque transaction du relevé. Vous acceptez la proposition dans l'écran *Réconciliation*. » |
| P3 | « fiduciaires **gérant des dossiers clients** » (U1) | Une installation porte une société ; un utilisateur appartient à une seule société (`isolation-des-donnees-par-societe.tex` l. 9-17, note). Un cabinet tient une instance par client. E0 : confirmer au code (`users.company_id`) | **retirée** des destinataires ; la règle « une société par installation » s'écrit en partie (c) |
| P4 | « Vérifier les **notifications** » (U24) | Kesh n'a pas de centre de notifications, mais **quatre bandeaux** (`(app)/+layout.svelte` l. 392-400) : `DemoBanner`, `IncompleteBanner`, `BackupScheduleBanner` (échec de la sauvegarde automatique ; garde G22), `ExchangeRateNoticesBanner` (cours corrigés par l'AFC). Les e-mails partent tous sur un geste de l'utilisateur (`routes/invoice_email.rs`, réinitialisation du mot de passe). L'accueil montre « n facture(s) à rappeler » (`messages.ftl` l. 178 ; `tableau-de-bord.tex` l. 15) | **retirée** ; remplacée par « Lisez l'accueil et les bandeaux » |
| P5 | « (bilan, P\&L, balance) **définitifs** » générés par la clôture (U24) | La clôture est **un verrou** : elle ne génère rien (`exercices-comptables.tex` l. 67 et 72 ; les rapports restent consultables et exportables). E0 : lire la route de clôture | **retirée** ; la fin d'exercice dit « consultez et exportez les rapports » |
| P6 | « **Archivage légal 10 ans** » (U24) | Kesh garde les données et les pièces (dossier des documents) tant que l'installation existe, mais n'archive rien à la place de l'utilisateur ; la conservation légale relève de lui (U1, « Votre responsabilité » ; `exports-de-souverainete.tex` l. 23). Le journal d'audit se conserve 10 ans (`exercices-comptables.tex` l. 81) : c'est autre chose | **corrigée** : « Kesh garde vos données, mais la conservation légale sur dix ans (sauvegardes, export, supports) reste à vous. » E0 : durée citée (CO art. 958f, `comptes-bancaires.tex` l. 106) |
| P7 | Durées : « 5--10 min », « 30--60 min », « 2--4 h », « 1--2 jours » (U24) | Estimations sans source ni mesure | **retirées** |
| P8 | « Kesh … calcule, contrôle et **rappelle** » (U1) | « Rappelle » laisse croire à une alerte. Kesh n'envoie aucun rappel de lui-même : aucune tâche planifiée hors `auto_backup` et `backup_schedule` (`tokio::spawn`). Les rappels de facture sont un geste de l'utilisateur | **retirée** : « Kesh calcule et contrôle. » |
| P9 | Exemple de convention : \keshkey{Ctrl+S} « combinaison de touches » (U1) ; chemin **« Paramètres → Utilisateurs »** | Aucun écran n'écoute `kesh:save` (le layout, l. 55, ne fait que le lancer) ; Ctrl+S ne marche que parce que `JournalEntryForm.svelte` gère lui-même la touche (l. 907-909) : l'exemple laisse croire à un raccourci général. **« Utilisateurs » n'est pas sous « Paramètres »** : il est sous *Administration* (`(app)/+layout.svelte` l. 190, `adminOnly`) | exemples remplacés : une touche neutre (\keshkey{Échap}) et le chemin *Administration* → *Utilisateurs*. E0 : relire le menu, la réorganisation du menu (Epic 91) peut l'avoir changé |
| P10 | « une familiarité avec les concepts comptables … **est nécessaire** » (U1) | Le glossaire existe (`sec:glossaire-comptable`) | adouci, sans promettre l'inverse : « Les notions de base de la comptabilité aident ; le glossaire (\S\ref{sec:glossaire-comptable}) explique les mots du métier. » |
| P11 | « Génération des **rapports d'analyse** » (U24, l. 23) | Aucun rapport ni écran de ce nom (rien au catalogue fr-CH ; seuls existent les *Comptes analytiques*) | **retirée** |
| P12 | « acceptation des **propositions auto** » (U24, l. 15) | Même défaut que P2 : Kesh propose, l'utilisateur accepte | **corrigée** comme P2 |
| P13 | « **Pointage** du bilan et du compte de résultat » (U24, l. 22) | Aucune fonction de pointage ; le mot n'est pas au glossaire (qui connaît le *Lettrage* et la *Balance des comptes*) | **retirée** |

### Affirmations conservées, avec leur preuve

| # | Affirmation | Preuve |
|---|---|---|
| A1 | comptabilité en partie double ; débit et crédit | `crates/kesh-core` (écritures équilibrées) ; chapitre *Écritures comptables* ; E0 : une référence de ligne |
| A2 | factures avec QR-facture | `crates/kesh-qrbill/src/lib.rs` l. 1 ; texte : « Les factures portent une QR-facture qui suit la directive suisse » (comme `facturation.tex` l. 502 et 549 ; aucun nom de tiers, D7) |
| A3 | import CAMT.053 et CSV | `crates/kesh-import` ; chapitre *Import bancaire* ; E0 : la ligne de chaque format |
| A4 | saisie d'un relevé à la main | `messages.ftl` l. 1511 (« Saisir un relevé à la main ») |
| A5 | rôles : le texte n'en nomme aucun ; les rôles *Comptable*, *Administrateur*, *Consultation* | `(app)/+layout.svelte` (`comptableOnly`, `adminOnly`) ; E0 si le chapitre en cite |
| A6 | une installation porte une société | voir P3 |
| A7 | « Votre responsabilité » : pièces, TVA, conservation, signature des comptes restent à l'utilisateur | règle de `CLAUDE.md` § Priorités des défauts (la conformité relève du comptable ou de l'utilisateur) ; texte **conservé en substance**, phrases raccourcies |
| A8 | conseils de saisie : libellés clairs, numéro de facture dans la référence du paiement, balance mensuelle, plan comptable simple | le numéro compare : `matching.rs` l. 59-82 (la référence contre `invoice_number`, demi-score au préfixe de 4 caractères au moins). Les trois autres sont des conseils, écrits comme tels |
| A9 | la routine renvoie à des écrans réels : import, rapprochement, rappels, rapports, export global, préparation de clôture, nouvel exercice | menu : `(app)/+layout.svelte` l. 160-200 ; `messages.ftl` l. 128 (*Rappels*), l. 1135 (*Nouvel exercice*), l. 2483 (*Export global*) ; `sec:preparer-cloture` ; E0 : chaque nom d'écran contre le catalogue fr-CH |
| A10 | la clôture verrouille l'exercice ; seul un administrateur le rouvre, avec un motif | `exercices-comptables.tex` l. 70 et 81 ; `messages.ftl` l. 1145 |
| A11 | essai de restauration d'une sauvegarde avec l'administrateur | **une règle visible (R8)** : *Administration* → *Restaurer / Importer* remplace toute l'installation (`admin/sauvegarde-et-restauration.tex` l. 807) ; le manuel d'administration exige un essai sur un environnement de test isolé (l. 126-128, `sec:test-restauration`). Renvoi par le **titre** du chapitre *Sauvegarde et restauration* du manuel d'administration, jamais par `\ref` (deux documents séparés) |

## Décisions de la fiche

- **D1 — Une promesse sans preuve se retire.** Elle ne s'adoucit pas en « jusqu'à » ni en « en principe ». Les treize lignes du
  premier tableau en sont l'inventaire clos ; le développeur le complète si l'étape 0 en trouve d'autres, et chaque
  ajout va au Dev Agent Record.
- **D2 (ordre : voir R1 à R8) — « Ce que Kesh ne fait pas » est dit.** La partie (c) de la section *Ce que fait Kesh* dit en puces ce que Kesh ne fait pas,
  chaque puce portant son `% R<n>` : il ne garantit pas la conformité légale (R1, écrite une seule fois, à
  *Votre responsabilité* ; la section renvoie par `\ref`), il propose sans accepter seul (R3), il ne tient qu'une
  société par installation (R2), il n'envoie de lui-même ni e-mail ni rappel mais signale certains états par un
  bandeau en haut de l'écran : échec de sauvegarde, cours corrigés (R4), la clôture ne génère aucun rapport (R5), la
  conservation légale reste à l'utilisateur (R6).
- **D3 — Le chapitre « Bienvenue » a quatre sections**, un concept chacune, trois parties chacune :
  1. *Ce que fait Kesh* (concept ; mise en œuvre : renvoi à *Premiers pas* ; règles : D2) ;
  2. *Pour qui est ce manuel* (qui lit, sans « fiduciaires » : P3) ;
  3. *Votre responsabilité* (`sec:responsabilite-utilisateur`, texte de A7) ;
  4. *Lire ce manuel* : les conventions (italique, flèche, touches, trois encadrés) **et la note des chapitres
     réécrits** (D5). Le terme du glossaire est *Réconciliation bancaire*. Pour les parties (b) et (c) d'une section sans
  matière propre (*Pour qui est ce manuel*, *Lire ce manuel*), le guide (point 15) admet une phrase unique : « Rien à
  faire : ces conventions n'ont pas de règle propre. » *Pour qui* garde la demi-phrase honnête de P10.
  **L'encadré actuel** (`bienvenue-dans-kesh.tex` l. 25-27, « Ce manuel décrit Kesh version \keshVersion… peuvent
  varier légèrement… \keshWebsite ») fond avec la note D5 : on garde au plus « Ce manuel accompagne Kesh
  \keshVersion » (la macro n'est pas une mention de version au sens du point 13 du guide), sans « varier
  légèrement » ; le lien est celui des PDF joints à chaque release, non `\keshWebsite` (le dépôt). U1 l. 6 : « logiciel
  de comptabilité et de gestion » nomme ce que Kesh fait (factures, factures fournisseur et paiements, import
  bancaire, rapports) ; « QR Bill » (l. 6) devient « QR-facture ».
- **D4 — Le chapitre « Conseils » a trois sections** : *La routine régulière* (jour, semaine, mois ; listes de gestes,
  chacun renvoyant à son chapitre) ; *La fin d'exercice* (contrôles, clôture, export, conservation, nouvel exercice,
  essai de restauration) ; *Bien saisir* (A8). Chaque geste cite le nom exact de l'écran. Les périodes (« chaque
  jour », « chaque semaine ») restent des conseils, écrits à l'impératif, non des obligations de Kesh.
- **D5 — La note « chapitres réécrits »** (décision du Project Lead du 2026-12-03, § *Livraison au fil des releases*,
  règle 2). Elle **n'existe pas encore** dans le manuel (`grep -rn 'réécrit' docs/manual/fr` ne rend que l'annexe).
  Elle s'écrit dans la section *Lire ce manuel* du chapitre « Bienvenue », en tête du manuel : un encadré `keshnote`
  qui dit en trois phrases que Kesh réécrit ce manuel chapitre par chapitre, que les chapitres déjà réécrits suivent le
  guide, et que les autres restent dans leur rédaction ancienne ; puis la **liste des chapitres réécrits**, chacun par
  une `\item`, dans l'ordre du manuel, de la forme `\emph{Titre} (\S\ref{sec:…})` (un `\ref` seul n'imprime qu'un
  numéro). Le texte de la note est celui de F11 de la 77-17, mot pour mot : « Ce manuel est réécrit chapitre par
  chapitre en langage clair. Déjà réécrits : … Les autres chapitres gardent leur rédaction ancienne. » À cette story :
  *Facturation*, *Bienvenue dans Kesh*, *Conseils d'utilisation au quotidien*. Chaque story suivante ajoute sa ligne ;
  en cas de conflit, on garde les deux. **La fiche répond à la Q4 de la 77-17** (une note côté utilisateur : oui) ;
  l'orchestrateur reporte à F11/Q4 de la 77-17 et à la fiche de la 77-16 que la note du manuel utilisateur est
  posée par la 77-2, dans la section *Lire ce manuel*, avec ce texte.
- **D6 — Les mentions de version** n'existent pas dans ces deux fichiers (`grep -nE '0\.[0-9]+\.[0-9]+|v0\.' ` à
  confirmer à l'étape 0). Si l'une apparaît, elle quitte le corps et entre à l'annexe `sec:evolutions-par-version`.
- **D7 — Le nom d'un produit ou d'une entreprise tiers** n'apparaît pas (point 14 du guide) ; E0 : `keshWebsite`
  (macro) désigne le dépôt de Kesh, non un tiers. Le renvoi au manuel d'administration se fait par le titre du chapitre,
  jamais par `\ref` (documents séparés).
- **D8 — La liste fermée de la CI** (D16 de l'epic) : si la 77-1c est dans la branche à l'étape 0, le développeur y
  ajoute les deux chapitres. Sinon, il joue `scripts/langage-clair.py` à la main sur chacun et dépose les sorties
  au journal ; la 77-1c (statut `drafted`, hors de la branche à la validation) reprendra les deux chapitres. Le script
  n'utilise que la bibliothèque standard.

## Règles visibles à écrire (partie (c))

Chaque règle se vérifie au code avant d'être écrite ; le Dev Agent Record porte le fichier et la ligne lus. Chaque
règle s'écrit une fois, sous un `% R<n>` (même format que la 77-17). Le chapitre *Bienvenue* porte R1 à R6 ; *Conseils*, R7 et R8.

| n° | Règle | Preuve | Arrive en |
|---|---|---|---|
| R1 | La conformité légale relève de l'utilisateur | `CLAUDE.md` § Priorités des défauts (A7) | *Votre responsabilité* |
| R2 | Une installation porte une société | `users.company_id` (migration `20260419000002`), `companies.rs` l. 43 | *Ce que fait Kesh* (c) |
| R3 | Kesh propose une facture ou une règle d'affectation, l'utilisateur accepte dans *Réconciliation* | `messages.ftl` l. 1705 et 1716, `matching.rs` l. 13-16 | *Ce que fait Kesh* (c) |
| R4 | Kesh n'envoie de lui-même ni e-mail ni rappel ; il signale certains états par un bandeau | `(app)/+layout.svelte` l. 392-400, `invoice_email.rs`, `tokio::spawn` | *Ce que fait Kesh* (c) |
| R5 | La clôture verrouille l'exercice sans générer de rapport ; elle est permise au Comptable et à l'Administrateur, la réouverture à l'administrateur seul, avec un motif | `exercices-comptables.tex` l. 67-81, `fiscal_years.rs` l. 505 | *Ce que fait Kesh* (c) ; *La fin d'exercice* |
| R6 | Kesh garde les données ; la conservation légale sur dix ans reste à l'utilisateur | `exports-de-souverainete.tex` l. 23, CO 958f | *Ce que fait Kesh* (c) ; *La fin d'exercice* |
| R7 | Le numéro de facture dans la référence du paiement aide la réconciliation | `matching.rs` l. 59-82 | *Bien saisir* |
| R8 | L'essai de restauration se fait sur une installation de test, jamais sur celle qui tient les livres : la restauration remplace toute l'installation | `admin/sauvegarde-et-restauration.tex` l. 807, `sec:test-restauration` l. 126-128 | *La fin d'exercice* |

Une règle propre à un autre chapitre se renvoie par `\ref`, elle ne se recopie pas (guide, point 15).
**Les cas rares s'écrivent** (`CLAUDE.md`) : aucun cas limite de ces règles ne se code ici ; il n'y a pas de code.

## Acceptance Criteria

1. Les deux chapitres suivent le guide : trois parties par section (`structure` rend 0), `\keshdebuttroisparties` et
   `\keshfintroisparties`, aucune phrase de plus de 25 mots, aucune étape de plus de 20, aucun paragraphe de plus de
   cinq phrases, glossaire sans écart (`glossaire`). Avant, au journal : `python3 -I scripts/langage-clair.py mesure
   docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex --lignes 1-28 --detail` (et `--lignes 1-45` pour
   *Conseils*) ; état mesuré à la validation : *Bienvenue* 2 phrases de plus de 25 mots, 1 terme à éviter, 4 erreurs de
   structure ; *Conseils* 0 phrase longue, 6 erreurs de structure. Après : `--label sec:bienvenue`,
   `--label sec:conseils-quotidien` ; `structure` rend autant de marqueurs `% R<n>` que de lignes du tableau (huit).
2. **Aucune des treize promesses P1 à P13 ne subsiste** : chacune a son grep négatif, sur la phrase ancienne mot pour
   mot, sur les deux fichiers : `tous les rapports légaux` ; `réconcilier automatiquement` ; `propositions auto` ;
   `fiduciaire` ; `Vérifier les notifications` ; `définitifs` ; `Archivage légal` ; `min)` et `jours)` ;
   `contrôle et rappelle` ; `Paramètres} → \emph{Utilisateurs` ; `Ctrl+S` ; `est nécessaire` ; `rapports d'analyse` ;
   `Pointage`. Chaque grep ne rend rien. Le Dev Agent Record porte l'avant et l'après de chacune.
3. Chaque affirmation conservée (A1 à A11) a sa preuve au Dev Agent Record, au fichier et à la ligne lus à l'étape 0.
4. La partie (c) de la section *Ce que fait Kesh* dit ce que Kesh ne fait pas (D2), une puce par règle, chacune
   prouvée et marquée `% R<n>` ; R1 à R8 figurent chacune une fois au manuel (R8 y compris : l'essai de restauration
   se fait sur une installation de test).
5. Chaque nom d'écran, de bouton et de chemin de menu se lit au catalogue fr-CH, en italique, sous sa forme exacte ;
   le chemin d'exemple de la convention est vrai au menu de la tête de branche (P9).
6. La note « chapitres réécrits » (D5) est en tête du manuel, liste exactement les chapitres réécrits (trois), chacun
   par un `\ref` qui résout ; `make user` ne signale aucune référence indéfinie dans ces deux chapitres.
7. **Tâche « manuel »** : chaque règle visible de la section précédente figure au manuel ; la revue le vérifie, PDF
   compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, aplati avant le grep), et pas seulement l'absence de
   contradiction. Les écarts relevés ailleurs (voir Dev Notes) sont des issues, non des corrections de cette story.
8. Gate : `binary(textes_coherents)` vert (G2, G4-bis, G4-ter, G12, G18, G18-bis, G19, G20, G22, G23, G25, G26, G27 et
   G29 en particulier) ; `make user` et `make admin` verts ; aucun PDF commité (`git status --porcelain` ne nomme aucun
   `.pdf`). Pas d'E2E. Le story file n'affirme que ce qui a tourné.

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC 2, 3, 5) : relire P1 à P10 et A1 à A11 au code de la tête de branche ; lire les lignes E0 ;
      mesurer les deux chapitres (avant) ; grep des versions et des tiers (D6, D7) ; état de la 77-1c (D8) ;
      le menu après l'Epic 91, s'il est entré.
- [ ] **Tâche 1 — « Bienvenue »** (AC 1, 2, 4, 5) : quatre sections (D3), `sec:bienvenue`.
- [ ] **Tâche 2 — « Conseils »** (AC 1, 2, 5) : trois sections (D4), `sec:conseils-quotidien`.
- [ ] **Tâche 3 — Note « chapitres réécrits »** (AC 6) : D5.
- [ ] **Tâche 4 — Mesure et gate** (AC 1, 8) : `mesure` après, glossaire, structure, `textes_coherents`, `make user`.
- [ ] **Tâche « manuel »** (AC 7) : la liste de règles ci-dessus, vérifiée au texte aplati du PDF.
- [ ] **Tâche 5 — Écarts** : lister au Dev Agent Record les écarts hors périmètre des Dev Notes ; l'orchestrateur les
      ouvre en issues (après recherche des doublons), le développeur n'en ouvre aucune.

## Dev Notes

- **Prompts** : citent `docs/manual/guide-de-redaction.md` et le manuel (`docs/manual/`, PDF compris).
- **Les écarts relevés hors périmètre** (à ouvrir en issue, ne pas corriger ici) :
  - `annexes.tex` l. 102-103 (*Raccourcis clavier*) : « Ctrl+S sauvegarde / soumet le formulaire en cours » : il n'agit
    que parce que `JournalEntryForm.svelte` gère lui-même la touche (l. 907-909), aucun écran n'écoute `kesh:save` ; « Ctrl+N ouvre le formulaire de création adapté au contexte » :
    `(app)/+layout.svelte` l. 58-61 ne mène qu'à `/journal-entries` (story 77-25) ;
  - `isolation-des-donnees-par-societe.tex` : « Un sélecteur multi-dossiers est envisagé pour une version ultérieure » :
    une promesse de plus, à voir à la 77-14 ;
  - **issues à ouvrir par l'orchestrateur, après recherche des doublons** (la fiche n'en ouvre aucune) :
    `messages.ftl` l. 3150 (`reminders-pause-body`, « Les rappels automatiques de cette facture… », alors qu'aucun
    rappel ne part seul) ; le titre « Réconciliation automatique » (`reconciliation-bancaire.tex` l. 6) et le
    sous-titre de l'écran (`messages.ftl` l. 1705) ; la brochure, « fiduciaire gérant plusieurs dossiers clients »
    (l. 97) et « Réconciliation automatique avec scoring » (l. 167), relevant de la 77-32 ou d'une issue.
- **Longueur** : le chapitre « Bienvenue » reste court (le visiteur le lit en une minute) ; « Conseils » aussi. Aucun
  plafond de pages (guide, point 15), mais aucune phrase qui ne sert pas le lecteur.
- **Fichiers** : `docs/manual/fr/chapitres/utilisateur/{bienvenue-dans-kesh,conseils-d-utilisation-au-quotidien}.tex`.
  `crates/kesh-api/tests/textes_coherents.rs` ne se touche que si une garde lit une phrase déplacée (aucune n'en lit
  dans ces deux fichiers à `980820ae2`, `grep -n` de la fiche ; à confirmer).
- **Références** : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (D1 à D21, § *Livraison au
  fil des releases*) ; fiche 77-1a (guide, gabarit, glossaire, chapitre pilote).

## Questions pour le Project Lead

Aucune. La décision sur les promesses est prise (« Enlève les promesses qui n'existent pas »).

## Notes de version

Le manuel utilisateur : le chapitre d'accueil et les conseils d'utilisation sont réécrits en langage clair ; les
promesses que Kesh ne tient pas (rapports « légaux », rapprochement « automatique », notifications, archivage) sont
retirées ; une note en tête du manuel liste les chapitres déjà réécrits.

## Change Log

- 2026-12-05 : fiche rédigée (Sonnet 5.5), validation à lancer.
- 2026-12-05 : Validation P1 (Opus) 0/1/7/9, remédiée : H1 (essai de restauration, R8), M1 à M7 (bandeaux, P11 à P13,
  « directive suisse », glossaire, encadré de version, greps mot pour mot, tableau R1 à R8), L1 à L9 (L9 : variante
  simple, la 77-2 répond à la Q4 de la 77-17).

## Dev Agent Record

*(à remplir au développement : avant et après de P1 à P10, preuves de A1 à A11, mesures, grep négatifs.)*
