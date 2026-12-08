# Story 77-2 : chapitres « Bienvenue » et « Conseils d'utilisation au quotidien » en langage clair (#1507)

Status: done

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
| P9 | Exemple de convention : \keshkey{Ctrl+S} « combinaison de touches » (U1) ; chemin **« Paramètres → Utilisateurs »** | Aucun écran n'écoute `kesh:save` (le layout, l. 55, ne fait que le lancer) ; Ctrl+S ne marche que parce que `JournalEntryForm.svelte` gère lui-même la touche (gestionnaire l. 932 ; test de touche l. 907-909) : l'exemple laisse croire à un raccourci général. **« Utilisateurs » n'est pas sous « Paramètres »** : il est sous *Administration* (`(app)/+layout.svelte` l. 190, `adminOnly`) | exemples remplacés : une touche neutre (\keshkey{Échap}) et le chemin *Administration* → *Utilisateurs*. E0 : relire le menu, la réorganisation du menu (Epic 91) peut l'avoir changé |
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
| A8 | conseils de saisie : libellés clairs, numéro de facture dans la référence du paiement, balance mensuelle, plan comptable simple | le numéro compare : `matching.rs` `reference_score` l. 231 et suivantes (facture client : inclusion, demi-score au préfixe de 4 caractères au moins) et l. 86-100 (égalité l. 96) et 108-125 (facture fournisseur : égalité entière, six caractères alphanumériques au moins). Les trois autres sont des conseils, écrits comme tels |
| A9 | la routine renvoie à des écrans réels : import, rapprochement, rappels, rapports, export global, préparation de clôture, nouvel exercice | menu : `(app)/+layout.svelte` l. 160-200 ; `messages.ftl` l. 128 (*Rappels*), l. 1135 (*Nouvel exercice*), l. 2483 (*Export global*) ; `sec:preparer-cloture` ; E0 : chaque nom d'écran contre le catalogue fr-CH |
| A10 | la clôture verrouille l'exercice ; seul un administrateur le rouvre, avec un motif | `exercices-comptables.tex` l. 70 et 81 ; `messages.ftl` l. 1145 |
| A11 | essai de restauration d'une sauvegarde avec l'administrateur | **une règle visible (R008)** : *Administration* → *Restaurer / Importer* remplace toute l'installation (`docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex` l. 807) ; le manuel d'administration exige un essai sur un environnement de test isolé (l. 126-128, `sec:test-restauration`). Renvoi par le **titre** du chapitre *Sauvegarde et restauration* du manuel d'administration, jamais par `\ref` (deux documents séparés) |

## Décisions de la fiche

- **D1 — Une promesse sans preuve se retire.** Elle ne s'adoucit pas en « jusqu'à » ni en « en principe ». Les treize lignes du
  premier tableau en sont l'inventaire clos ; le développeur le complète si l'étape 0 en trouve d'autres, et chaque
  ajout va au Dev Agent Record.
- **D2 — « Ce que Kesh ne fait pas » est dit.** La partie (c) de la section *Ce que fait Kesh* dit en puces ce que Kesh
  ne fait pas. Chaque règle de la section « Règles visibles à écrire » s'écrit **à un seul endroit**, sous un seul
  marqueur (`% R001` à `% R008`) ; partout ailleurs, un `\ref` sans marqueur. Huit marqueurs distincts, R001 à R008,
  chacun une seule fois dans l'un des deux chapitres ; `structure` les compte chapitre par chapitre : six pour
  *Bienvenue* (R001 à R006), deux pour *Conseils* (R007 et R008).
- **D3 — Le chapitre « Bienvenue » a quatre sections**, un concept chacune, trois parties chacune :
  1. *Ce que fait Kesh* (concept ; mise en œuvre : renvoi à *Premiers pas* ; règles : D2) ;
  2. *Pour qui est ce manuel* (qui lit, sans « fiduciaires » : P3) ;
  3. *Votre responsabilité* (`sec:responsabilite-utilisateur`, texte de A7) ;
  4. *Lire ce manuel* : les conventions (italique, flèche, touches, trois encadrés) **et la note des chapitres
     réécrits** (D5). Le terme du glossaire est *Réconciliation bancaire*. Pour la partie (c) d'une section sans
  règle propre (*Pour qui est ce manuel*, *Lire ce manuel*), le guide (point 15) admet la phrase unique : « Rien à
  faire : Kesh l'applique seul. » *Pour qui* garde la demi-phrase honnête de P10.
  **L'encadré actuel** (`bienvenue-dans-kesh.tex` l. 25-27, « Ce manuel décrit Kesh version \keshVersion… peuvent
  varier légèrement… \keshWebsite ») fond avec la note D5 : on garde au plus « Ce manuel accompagne Kesh
  \keshVersion » (la macro n'est pas une mention de version au sens du point 13 du guide), sans « varier
  légèrement » ; le lien est `https://github.com/guycorbaz/kesh/releases`, écrit en clair (aucune macro n'existe pour lui), non `\keshWebsite` (le dépôt). U1 l. 6 : « logiciel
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
règle s'écrit une fois, sous un seul marqueur `% R001` à `% R008` (format que compte `scripts/langage-clair.py`, même format que la 77-17) ; ailleurs, un `\ref`, sans marqueur. *Bienvenue* porte R001 à R006 ; *Conseils*, R007 et R008.

| n° | Règle | Preuve | Écrite en |
|---|---|---|---|
| R001 | La conformité légale relève de l'utilisateur | `CLAUDE.md` § Priorités des défauts (A7) | *Votre responsabilité* |
| R002 | Une installation porte une société | `users.company_id` (migration `20260419000002`), `companies.rs` l. 43 | *Ce que fait Kesh* (c) |
| R003 | Kesh propose une facture ou une règle d'affectation, l'utilisateur accepte dans *Réconciliation* | `messages.ftl` l. 1705 et 1716, `matching.rs` l. 13-16 | *Ce que fait Kesh* (c) |
| R004 | Kesh n'envoie de lui-même ni e-mail ni rappel ; il signale certains états par un bandeau | `(app)/+layout.svelte` l. 392-400, `invoice_email.rs`, `tokio::spawn` | *Ce que fait Kesh* (c) |
| R005 | La clôture verrouille l'exercice sans générer de rapport ; elle est permise au Comptable et à l'Administrateur, la réouverture à l'administrateur seul, avec un motif | `exercices-comptables.tex` l. 67-81, `fiscal_years.rs` l. 505 | *Ce que fait Kesh* (c) |
| R006 | Kesh garde les données ; la conservation légale sur dix ans reste à l'utilisateur | `exports-de-souverainete.tex` l. 23, CO 958f | *Ce que fait Kesh* (c) |
| R007 | Pour une facture client, le numéro de la facture dans la référence du paiement aide la réconciliation ; pour une facture fournisseur, il faut la référence complète, six caractères alphanumériques au moins, sans préfixe | client : `matching.rs` `reference_score` l. 231 et suivantes (inclusion, demi-score au préfixe de 4 caractères au moins) ; fournisseur : l. 86-100 (égalité l. 96) et 108-125 (égalité entière, minimum six) | *Bien saisir* |
| R008 | L'essai de restauration se fait sur une installation de test, jamais sur celle qui tient les livres : la restauration remplace toute l'installation | `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex` l. 807, `sec:test-restauration` l. 126-128 | *La fin d'exercice* |

Ailleurs que dans sa colonne « Écrite en » (par exemple *La fin d'exercice* pour R001, R005 et R006), une règle n'est
qu'un `\ref`, sans marqueur.

Une règle propre à un autre chapitre se renvoie par `\ref`, elle ne se recopie pas (guide, point 15).
**Les cas rares s'écrivent** (`CLAUDE.md`) : aucun cas limite de ces règles ne se code ici ; il n'y a pas de code.

## Acceptance Criteria

1. Les deux chapitres suivent le guide : trois parties par section (`structure` rend 0), `\keshdebuttroisparties` et
   `\keshfintroisparties`, aucune phrase de plus de 25 mots, aucune étape de plus de 20, aucun paragraphe de plus de
   cinq phrases, glossaire sans écart (`glossaire`). Avant, au journal, pour chaque sous-commande `mesure`, `structure` et `glossaire` : `python3 -I scripts/langage-clair.py <sous-commande>
   docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex --lignes 1-28` (avec `--detail` pour `mesure` ; `--lignes 1-45` pour
   *Conseils*) ; état mesuré à la validation : *Bienvenue* 2 phrases de plus de 25 mots, 1 terme à éviter, 4 erreurs de
   structure ; *Conseils* 0 phrase longue, 6 erreurs de structure. Après : les trois mêmes sous-commandes avec `--label sec:bienvenue`
   et `--label sec:conseils-quotidien` (le script ne les connaît pas encore : la fiche les pose). Huit marqueurs distincts, R001 à R008,
   chacun une seule fois dans l'un des deux chapitres ; `structure` les compte chapitre par chapitre (six, puis deux).
   `structure` ne compte que les marqueurs **distincts** (`langage-clair.py` l. 411) : l'unicité se prouve en plus par
   `cd docs/manual/fr/chapitres/utilisateur && cat bienvenue-dans-kesh.tex conseils-d-utilisation-au-quotidien.tex | grep -o '% R00[1-8]' | sort | uniq -c`,
   dont la sortie compte huit lignes, chacune au compte 1 ; sortie citée au Dev Agent Record.
2. **Aucune des treize promesses P1 à P13 ne subsiste** : chacune a son grep négatif, sur la phrase ancienne mot pour
   mot, sur les deux fichiers : `tous les rapports légaux` ; `réconcilier automatiquement` ; `propositions auto` ;
   `fiduciaire` ; `Vérifier les notifications` ; `définitifs` ; `Archivage légal` ; `min)` et `jours)` ;
   `contrôle et rappelle` ; `Paramètres} → \emph{Utilisateurs` ; `Ctrl+S` ; `est nécessaire` ; `rapports d'analyse` ;
   `Pointage`. Chaque grep ne rend rien. Le Dev Agent Record porte l'avant et l'après de chacune.
3. Chaque affirmation conservée (A1 à A11) a sa preuve au Dev Agent Record, au fichier et à la ligne lus à l'étape 0.
4. La partie (c) de la section *Ce que fait Kesh* dit ce que Kesh ne fait pas (D2), une puce par règle R002 à R006, chacune
   prouvée. R001 s'écrit à *Votre responsabilité*, R007 à *Bien saisir*, R008 à *La fin d'exercice* (l'essai de
   restauration se fait sur une installation de test). Le décompte des marqueurs est celui de D2 : un seul endroit par règle.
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

- [x] **Tâche 0 — Relevé** (AC 2, 3, 5) : relire P1 à P10 et A1 à A11 au code de la tête de branche ; lire les lignes E0 ;
      mesurer les deux chapitres (avant) ; grep des versions et des tiers (D6, D7) ; état de la 77-1c (D8) ;
      le menu après l'Epic 91, s'il est entré.
- [x] **Tâche 1 — « Bienvenue »** (AC 1, 2, 4, 5) : quatre sections (D3), `sec:bienvenue`.
- [x] **Tâche 2 — « Conseils »** (AC 1, 2, 5) : trois sections (D4), `sec:conseils-quotidien`.
- [x] **Tâche 3 — Note « chapitres réécrits »** (AC 6) : D5.
- [x] **Tâche 4 — Mesure et gate** (AC 1, 8) : `mesure` après, glossaire, structure, `textes_coherents`, `make user`.
- [x] **Tâche « manuel »** (AC 7) : la liste de règles ci-dessus, vérifiée au texte aplati du PDF.
- [x] **Tâche 5 — Écarts** : lister au Dev Agent Record les écarts hors périmètre des Dev Notes ; l'orchestrateur les
      ouvre en issues (après recherche des doublons), le développeur n'en ouvre aucune.

## Dev Notes

- **Prompts** : citent `docs/manual/guide-de-redaction.md` et le manuel (`docs/manual/`, PDF compris).
- **Les écarts relevés hors périmètre** (à ouvrir en issue, ne pas corriger ici) :
  - `annexes.tex` l. 102-103 (*Raccourcis clavier*) : « Ctrl+S sauvegarde / soumet le formulaire en cours » : il n'agit
    que parce que `JournalEntryForm.svelte` gère lui-même la touche (gestionnaire `<svelte:window onkeydown>` l. 932 ; test de touche l. 907-909), aucun écran n'écoute `kesh:save` ; « Ctrl+N ouvre le formulaire de création adapté au contexte » :
    `(app)/+layout.svelte` l. 58-61 ne mène qu'à `/journal-entries` (story 77-25) ;
  - `isolation-des-donnees-par-societe.tex` : « Un sélecteur multi-dossiers est envisagé pour une version ultérieure » :
    une promesse de plus, à voir à la 77-14 ;
  - **issues à ouvrir par l'orchestrateur, après recherche des doublons** (la fiche n'en ouvre aucune) :
    `messages.ftl` l. 3150 (`reminders-pause-body`, « Les rappels automatiques de cette facture… », alors qu'aucun
    rappel ne part seul) ; le titre « Réconciliation automatique » (`reconciliation-bancaire.tex` l. 6) et le
    sous-titre de l'écran (`messages.ftl` l. 1705) ;
    `tracabilite-journal-d-audit.tex` l. 36 (« Un centre de notifications (rappels d'échéance, transactions à
    rapprocher) est prévu mais pas encore disponible », PDF compris : une promesse de plus, voisine de P4 ; à la 77-18 si
    ce chapitre y est) ; la brochure, « fiduciaire gérant plusieurs dossiers clients »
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
- 2026-12-05 : Validation P1 (Opus) 0/1/7/9, remédiée : H1 (essai de restauration, R008), M1 à M7 (bandeaux, P11 à P13,
  « directive suisse », glossaire, encadré de version, greps mot pour mot, tableau R001 à R008), L1 à L9 (L9 : variante
  simple, la 77-2 répond à la Q4 de la 77-17).
- 2026-12-05 : Validation P2 (Sonnet) 0/0/3/6 ; M1/M2 nés de P1 : variante simple (une règle, un endroit).
- 2026-12-05 : développement (Opus 5.5) : deux chapitres réécrits, treize promesses retirées, R001 à R008, note des chapitres réécrits ; statut `review`.
- 2026-12-08 : reprise après la fusion de `main` (v0.25.0, v0.25.1, #1956, Opus 5.5). Les deux chapitres relus contre le
  code fusionné et la brochure : une phrase ajoutée à « Ce que Kesh ne fait pas » (sans marqueur R) : « La TVA suisse n'est
  pas encore complète dans Kesh : une entreprise assujettie à la TVA ne peut pas encore y tenir ses livres », reprise de
  `marketing-brochure.tex` l. 90-91 et de `website/index.html` l. 184 (sans elle, la liste des rapports, décompte de TVA
  compris, promettait davantage que la brochure). Lignes de code relues, inchangées par `main` : `(app)/+layout.svelte`
  l. 392-400 (bandeaux) et l. 99-200 (menus) ; `fiscal_years.rs` l. 8-13 (clôture Comptable+, réouverture Admin) ;
  `matching.rs` l. 73-100 (score de référence) ; `crates/kesh-reconciliation/` sans autre changement que `Cargo.toml` ;
  `messages.ftl` fr-CH l. 124-135, 1145-1170, 2499-2501, 2753, 2775, 3628-3633 (noms d'écrans et de boutons) ;
  aucune nouvelle tâche planifiée (`tokio::spawn` : `auto_backup.rs` seul). Les lots de paiement de la v0.25.0 ne
  touchent aucune phrase des deux chapitres. Note des chapitres réécrits (`bienvenue-dans-kesh.tex`) : Bienvenue,
  Facturation, Conseils, seuls chapitres portant `\keshdebuttroisparties` : exacte.

## Dev Agent Record

Développement le 2026-12-05 (Opus 5.5), `bmad-dev-story`, worktree `kesh-77-2`, branche à `335181a2e` au départ
(`git pull --ff-only` : déjà à jour). Journaux : `kesh-gate-logs/e77/77-2/` (`mesure-avant.txt`, `mesure-apres.txt`,
`greps-negatifs-avant.txt`, `greps-negatifs-apres.txt`, `pdf-regles.txt`, `make-user.log`, `make-admin.log`,
`gate-*.log`).

#### Étape 0 — relevé au code de la tête de branche

- **D8** : la 77-1c est `drafted` (`sprint-status.yaml` l. 1484), hors de la branche : `langage-clair.py` joué à la
  main, sorties au journal ; aucune liste fermée de CI touchée.
- **D6** : `grep -nE '0\.[0-9]+\.[0-9]+|v0\.'` sur les deux fichiers, avant comme après : vide (code 1). L'annexe
  `sec:evolutions-par-version` n'est pas touchée.
- **D7** : aucun nom de tiers écrit. Le menu porte trois entrées au nom de prestataires (`+layout.svelte` l. 157-159) :
  le chapitre ne les nomme pas. Le lien des versions s'écrit en clair (`\keshpath`), pas `\keshWebsite`.
- **Menu (P9, AC 5)** : `frontend/src/routes/(app)/+layout.svelte` l. 99-230 ; *Utilisateurs* est sous
  *Administration*, `adminOnly` (l. 190) ; l'Epic 91 n'a pas changé ce menu à la tête de branche. Libellés lus au
  catalogue fr-CH : *Accueil* l. 121, *Factures* l. 124 (le fallback du layout dit « Facturer », le catalogue fait
  foi), *Échéancier* l. 127, *Rappels* l. 128, *Quotidien*/*Mensuel*/*Administration* l. 131-133, *Exercices
  comptables* l. 135, *Nouvel exercice* l. 1135, *Clôturer* l. 1143, *Préparer la clôture* l. 1160, *Export global*
  l. 2483, *Sauvegarde complète* l. 2485, *Lancer l'export* l. 2759, *Restaurer / Importer* l. 2737 (bouton
  « Importer et remplacer l'installation » l. 2741), *Importer des relevés* l. 3609, *Écritures* l. 3611,
  *Réconciliation* l. 3612, *Rapports* l. 3614, *Utilisateurs* l. 3615, *Comptable*/*Consultation* l. 4914-4915.
- **Ctrl+S (P9)** : `+layout.svelte` l. 53-56 ne fait que lancer `kesh:save` ; l'exemple devient \keshkey{Échap}.
- **Encadrés** : `kesh-style.sty` définit Note, Astuce, Attention et Danger (l. 267-345) ; le manuel utilisateur
  n'emploie pas `keshdanger` (seul le manuel d'administration, `depannage.tex` l. 98, `installation.tex` l. 76) :
  la convention garde « trois encadrés ».

| # | Preuve relue (fichier, ligne) | Avant | Après (grep négatif, deux fichiers) |
|---|---|---|---|
| P1 | rapports listés : `rapports-comptables.tex` (sous-sections l. 40-482) | U1 l. 6 | `tous les rapports légaux` : vide |
| P2 | `messages.ftl` l. 1705, 1716 ; `matching.rs` l. 13-16 ; acceptation : `POST /api/v1/reconciliation/accept` (`lib.rs` l. 1111), bouton *Accepter* (`messages.ftl` l. 1789) ; aucun `auto_accept` au code | U1 l. 6 | `réconcilier automatiquement` : vide |
| P3 | `users.company_id` (migration `20260419000002` l. 7) ; une société ne se crée qu'à l'amorçage (`auth/bootstrap.rs` l. 602-1031, aucune route) ; `isolation-des-donnees-par-societe.tex` l. 4-17 | U1 l. 10 | `fiduciaire` : vide |
| P4 | bandeaux `+layout.svelte` l. 392-400 ; `BackupScheduleBanner` réservé à l'administrateur (son en-tête, l. 1-10) | U24 l. 8 | `Vérifier les notifications` : vide |
| P5 | `exercices-comptables.tex` l. 67-72 (verrou, rapports consultables) ; `fiscal_years.rs` l. 506-516 | U24 l. 29 | `définitifs` : vide |
| P6 | `exports-de-souverainete.tex` l. 23 (art. 958f CO) ; `comptes-bancaires.tex` l. 106 | U24 l. 31 | `Archivage légal` : vide |
| P7 | aucune source | U24 l. 6, 12, 20, 27 | `min)` et `jours)` : vides |
| P8 | `tokio::spawn` hors tests : `arret.rs`, `main.rs` (serveur), `provider_download.rs` l. 770 (tâche d'import lancée par l'utilisateur), `auto_backup.rs` l. 833 ; aucun envoi | U1 l. 14 | `contrôle et rappelle` : vide |
| P9 | voir ci-dessus | U1 l. 20-21 | `Paramètres} → \emph{Utilisateurs` : vide ; `Ctrl+S` : vide |
| P10 | `annexes.tex` l. 4 (`sec:glossaire-comptable`) | U1 l. 10 | `est nécessaire` : vide |
| P11 | `messages.ftl` : `grep -ic "rapports d'analyse\|rapport d'analyse"` = 0 | U24 l. 23 | `rapports d'analyse` : vide |
| P12 | comme P2 | U24 l. 15 | `propositions auto` : vide |
| P13 | `messages.ftl` : `grep -ic pointage` = 0 ; absent du glossaire | U24 l. 22 | `Pointage` : vide |

Aucune promesse de plus trouvée à l'étape 0 (D1).

| # | Preuve relue |
|---|---|
| A1 | `crates/kesh-core/src/accounting/balance.rs` l. 219 (`EntryUnbalanced`), `errors.rs` l. 64-66 |
| A2 | `crates/kesh-qrbill/src/lib.rs` l. 1 (« Swiss QR Bill SIX 2.2 ») ; texte : « QR-facture conforme à la directive suisse » |
| A3 | `crates/kesh-import/src/lib.rs` l. 32-33 (`camt053`, `csv`) |
| A4 | `messages.ftl` l. 1511 ; `import-bancaire.tex` l. 255 (`sec:releve-manuel`) |
| A5 | rôles nommés seulement dans R005 : clôture dans `comptable_routes` (`lib.rs` l. 969 ; commentaire l. 549-551), réouverture admin (`lib.rs` l. 553, `fiscal_years.rs` l. 11) |
| A6 | voir P3 |
| A7 | `CLAUDE.md` § Priorités des défauts ; texte gardé en substance (R001) |
| A8 | client : `matching.rs` `reference_score` l. 231-255 (inclusion → 1.0, préfixe commun ≥ 4 → 0.5, l. 252) ; fournisseur : l. 86-100 (égalité l. 96), l. 110 (minimum six), l. 108-125 (normalisation : blancs retirés, majuscules) |
| A9 | menu et libellés ci-dessus ; `sec:preparer-cloture` (`exercices-comptables.tex` l. 24) |
| A10 | `exercices-comptables.tex` l. 70, 81 ; `messages.ftl` l. 1145 |
| A11 | `administration/sauvegarde-et-restauration.tex` l. 126-128 (`sec:test-restauration`), l. 807 ; renvoi par le titre *Sauvegarde et restauration* |

#### Règles écrites (une fois chacune)

R001 *Votre responsabilité* ; R002 à R006 *Ce que fait Kesh* (c) ; R007 *Bien saisir* ; R008 *La fin d'exercice*.
Preuves : celles du tableau de la fiche, relues ci-dessus (R004 : les envois d'e-mail ne partent que de routes,
`invoice_email.rs` l. 631, 904, 1483, `email_test.rs` l. 287, `auth.rs` l. 1203).

```
$ cd docs/manual/fr/chapitres/utilisateur && cat bienvenue-dans-kesh.tex conseils-d-utilisation-au-quotidien.tex | grep -o '% R00[1-8]' | sort | uniq -c
      1 % R001
      1 % R002
      1 % R003
      1 % R004
      1 % R005
      1 % R006
      1 % R007
      1 % R008
```

#### Mesures (`python3 -I scripts/langage-clair.py`)

| Chapitre | Avant (`--lignes`) | Après (`--label`) |
|---|---|---|
| *Bienvenue* | 15 phrases, 2 au-dessus de 25 mots (54 et 42), 1 terme à éviter (« QR Bill »), 4 erreurs de structure, 0 marqueur | 52 phrases, 0 au-dessus du seuil (plus longue 25), 0 terme à éviter, 4 sous-sections, 0 erreur, **6 marqueurs** |
| *Conseils* | 20 phrases, 0 au-dessus du seuil, 0 terme à éviter, 6 erreurs de structure (4 `\paragraph`, 2 sans partie), 0 marqueur | 46 phrases, 0 au-dessus du seuil (plus longue 25), 0 terme à éviter, 3 sous-sections, 0 erreur, **2 marqueurs** |

Aucun paragraphe de plus de cinq phrases, avant ni après.

#### Note « chapitres réécrits » (D5) et PDF

Posée dans *Lire ce manuel*, texte de F11 mot pour mot, trois chapitres. `make user` et `make admin` verts (code 0,
3 passes stables) ; `grep -n 'undefined\|Undefined\|multiply' fr/user-manual.log` : vide. Texte aplati du PDF
(`pdftotext … | tr '\n' ' ' | tr -s ' '`) : « Déjà réécrits : • Bienvenue dans Kesh (§1) ; • Facturation (§11) ;
• Conseils d'utilisation au quotidien (§24). Les autres chapitres gardent leur rédaction ancienne. Ce manuel
accompagne Kesh 0.24.1. » Chacune des huit règles s'y trouve une fois (`pdf-regles.txt`) ; `??` : 0. PDF remis à
l'état de la branche (`git checkout -- '*.pdf'`) avant chaque commit.

#### Gate

Gate ciblé vert, gate complet à l'orchestrateur. Ont tourné, `CARGO_BUILD_JOBS=2`, sous `mem-guard.sh` :

- `cargo fmt --all -- --check` : vert (`gate-fmt.log`) ;
- `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'`, premier passage : 43/44, **G18
  `une_installation_une_societe` rouge** sur « plusieurs sociétés » (R002, motif `plusieurs (?:sociétés|companies)`
  de `MULTI_SOCIETE`, `textes_coherents.rs` l. 1545) ; R002 reformulée (« Chaque société demande sa propre
  installation »), commit `1d5cdf9c7` ; second passage : **44/44 verts** (`gate-textes-coherents-2.log`) ;
- `cargo clippy --workspace --all-targets -- -D warnings` : vert (`gate-clippy.log`) ;
- `make user` (deux fois, la seconde après la reformulation) et `make admin` : verts, aucune référence indéfinie.

Pas d'E2E (décision de Guy pour les stories de documentation de l'Epic 77). Recette visuelle : sans objet, aucun
contrôle visible ne change. `git status --porcelain` ne nomme aucun `.pdf` avant chaque commit. Mesures, `uniq -c` et
greps négatifs rejoués après la reformulation : inchangés.

#### Écarts à la fiche

- Étiquette de plus, `sec:ce-que-fait-kesh`, sur la première section de *Bienvenue* : les renvois de *Conseils*
  vers R004, R005 et R006 en ont besoin.
- *Conseils* : la balance mensuelle (A8) passe de *Bien saisir* à la routine du mois, pour qu'elle ne s'écrive
  qu'une fois. Une étape de plus à la fin d'exercice : la *Sauvegarde complète* avant la clôture
  (`exercices-comptables.tex` l. 76, encadré « Effectuez d'abord une sauvegarde complète »).
- R005 tient dans une puce avec deux rôles (clôture : Comptable et Administrateur ; réouverture : Administrateur),
  en phrases séparées : le guide (point 15) veut une puce par rôle, la fiche un seul marqueur R005. Le marqueur
  unique l'a emporté ; à trancher en revue.
- *Premiers pas* se renvoie par son titre : le chapitre n'a pas d'étiquette, et les autres chapitres sont hors
  périmètre.

#### Issues à ouvrir par l'orchestrateur (après recherche des doublons)

Celles des Dev Notes, inchangées, plus : « QR Bill » subsiste une fois dans le PDF du manuel utilisateur (titre d'une sous-section de la FAQ ; relevé de la revue P1), hors de
ces deux chapitres (terme à éviter du glossaire ; au source, `grep -c 'QR Bill'` : `annexes.tex` 2 lignes, dont la colonne des termes à éviter, et `faq-et-depannage-utilisateur.tex` 1 ligne ; la correspondance avec les trois occurrences du PDF n'est pas établie) ; plusieurs chapitres n'ont pas d'étiquette de `\section`
(*Premiers pas*, *Tableau de bord*, *Écritures comptables*, *Exercices comptables*, *Rapports comptables*).

#### File List

- `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` (réécrit)
- `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex` (réécrit)
- `_bmad-output/implementation-artifacts/77-2-bienvenue-conseils.md`, `sprint-status.yaml` (statut `review`)

### Validation — synthèse (2026-12-05)

Tendance (CRITICAL/HIGH/MEDIUM/LOW) : P1 Opus 0/1/7/9 → P2 Sonnet 0/0/3/6 (M1/M2 nés de P1 : variante simple, une règle à un seul endroit) → P3 ciblée Haiku 0/0/1/1 (`283ace5ae`) → P4 ciblée Sonnet 0/0/0/1 (`171ab6115`). Le LOW de P4, texte seul (chemin de la commande d'unicité, « huit lignes »), est corrigé par l'orchestrateur et vérifié par grep, sans passe de plus. Rapports : `kesh-gate-logs/e77/77-2/`.

### Revue de code — P1 (Sonnet, 2026-12-05)

0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, corrigés en un lot par l'orchestrateur : R005 en deux puces (rôles séparés, le guide l'emporte ; la puce de réouverture n'est qu'un renvoi, sans marqueur) ; *Préparer la clôture* et *Clôturer* décrits comme icônes, *Clôturer* grisée tant qu'un exercice plus ancien est ouvert ; R007 : « espaces et majuscules » réservé à la facture fournisseur ; décompte « QR Bill » corrigé (une occurrence). Passe ciblée sur ce lot à suivre.

### Clôture (2026-12-05)

Gate complet sur idefix, run `20261205-073129-story_77-2-bienvenue-conseils-gate-ci`, tête `9cd0fcd81` : gate-ci **7430 passés, 0 échec**. Pas d'E2E (décision de Guy pour les stories de documentation de l'Epic 77). Revue close : P1 Sonnet 0/0/0/4 corrigés, passe ciblée Haiku 0/0/0/1 sans correctif. Issues ouvertes pour les écarts hors périmètre : #1914 à #1921.
