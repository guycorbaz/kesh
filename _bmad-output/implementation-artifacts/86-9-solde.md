# Story 86-9 : Solde de l'Epic 86

Status: done

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception). Fiche écrite le 2026-12-10 en mode non interactif,
sur `epic/tva-6-tdfn` (tête `f119fb46b`, phase de préparation : aucune story de l'epic n'est développée). Le contenu
« dette » de cette story **ne peut pas être connu aujourd'hui** : il naît des revues de code des dix autres stories.
La fiche fixe donc **comment le choisir** à la fin du développement (§ A), avec un critère d'ordre et un plafond, et
prescrit tout ce qui, lui, est connu dès maintenant : relectures d'un tenant, notes de version, registre des
constantes de droit, issues de limite, fiches sorties, compteurs, gates de fin d'epic. Les choix sont écrits sous
« Choix autonomes et questions produit » (C-9-k, Q-9-k), à reporter au registre par l'orchestrateur. Story de solde :
elle ne se découpe pas (C-0-18 : un signal de découpage se déclare, aucune story ne sort plus).*

## Story

En tant que **mainteneur de Kesh**,
je veux **solder la dette que les stories de l'Epic 86 ont laissée dans leur périmètre, dans la limite de trois
issues choisies par une règle écrite, relire d'un tenant le manuel et le contrat de l'API de l'epic, vérifier que
chaque constante de droit non confirmée est nommée, sourcée et testée, et remettre à leurs epics les fiches sorties
avec ce qui les vise**,
afin que **l'epic entre dans `main` sans dette connue non tracée, avec une seule voix dans sa documentation, des
limites écrites et suivies, et ses notes de version prêtes pour la release**.

## Contexte

- ⛔ **Condition bloquante de la fin d'epic** (décision du coordinateur, 2026-12-24, après la clôture de 86-5b) :
  l'Epic 86 ne passe pas à `ready-for-release` tant qu'un message de Kesh **ou une phrase du manuel** peut conseiller
  de **retirer le code TVA d'une vente** (étendue au manuel par la revue d'intégration de 86-5b, `done/integ-5b.md`,
  MEDIUM-1 : `rapports-comptables.tex:597` le conseille sans distinction, et nomme « impôt préalable » la ligne recopiée
  d'une vente contre-passée, qui est une TVA due). Elle se lève par le premier point du temps 2 (Change Log, « Reste au
  temps 2 »). **Levée le 2026-12-25** : revue d'intégration de la fusion `14ddf7634` (`done/integ-9.md`) — aucun message
  (4 locales, replis, API, `docs/api-external.md`) ni phrase des manuels ne conseille de retirer le code d'une vente, ni
  « Aucune » ou un recodage pour une ligne dont dépend un montant déclaré ; dernier site précisé en `eadd0daaa`
  (« achat ordinaire »), passe ciblée sans finding.
- **Ligne du fichier d'epic** (`_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`, tableau des
  stories et § « Story de solde — plafond ») : « dette des stories de l'epic (plafond ci-dessous) ; manuel et
  `docs/api-external.md` relus d'un tenant ; notes de version assemblées ». **Plafond : 3 issues** de dette (LOW de
  revue hors périmètre, constats tracés pendant l'epic) ; le reste s'ouvre en issue (« on trace toujours ») ; les
  issues de limite ne comptent pas dans le plafond.
- **Le CHANGELOG ne s'écrit pas en cours d'epic** (`CLAUDE.md` § *Travailler à plusieurs développeurs*, fichiers
  communs) : les notes de version s'assemblent dans le fichier d'epic, § « Notes de version ». Aucun PDF de manuel
  n'est commité (régénérés à la release) ; le PDF se **contrôle** néanmoins, aplati, sur une génération locale non
  commitée (AC-10).
- **Aucune migration** dans cette story. Aucune route neuve, aucun changement de contrat de l'API, **sauf** si une
  issue retenue en demande un — ce qui l'exclut du choix (§ A, critère d'exclusion E2).
- **État de l'epic** (registre `epic-86-choix-autonomes.md`, C-0-16 à C-0-27) : dix stories avant celle-ci — 86-1a,
  86-1b, 86-2, 86-3, 86-3b (activité des exportations, ajoutée le 2026-12-17 par la décision Q-3-8 du décideur TVA),
  86-4a, 86-4b, 86-5a1, 86-5a2, 86-5b ; trois fiches **sorties** au statut `moved` : ex-86-6 (taux
  forfaitaires → epic de suite, C-0-18), ex-86-7 (écriture de décompte TDFN → epic « Comptabiliser et payer »,
  C-0-16), ex-86-8 (transitions de méthode → Epic 87, C-0-17). À la sortie de l'epic, le taux forfaitaire reste
  **non servi** au formulaire (`method_not_served`).
- **Points connus à la rédaction, qui visent cette story** (reprises croisées de la préparation) :
  1. **Manuel d'administration : phrases sur la TDFN périmées par l'epic** (reprise de 86-5a P1 ; AC-11). Relevé du
     2026-12-17, après la reprise de l'Epic 85 : la phrase « La méthode effective (taux réels) est seule supportée » de
     `conformite-legale-suisse.tex:57` **n'existe plus** (réécrite par les Epics 83 à 85) ; la phrase qui tient sa
     place est celle de l'étiquette `% R235` (`conformite-legale-suisse.tex:134`, « Il ne gère ni le taux de la dette
     fiscale nette, ni les taux forfaitaires, ni les contre-prestations reçues »), prescrite à **86-5a2 AC-15** (qui la
     cite encore à `:57`). **Deux autres phrases du manuel d'administration disent la même chose et ne sont prescrites
     par aucune fiche de l'epic** : `presentation-de-kesh.tex:42` (`% R060`, « une entreprise assujettie qui décompte
     selon les taux de la dette fiscale nette… ne peut pas encore tenir ses livres dans Kesh ») et
     `mise-a-jour-de-kesh.tex:86` (« ceux d'une année au taux de la dette fiscale nette… gardent l'écriture d'avant, sans
     code », que 86-4a rend fausse pour la TDFN). 86-9 les relève, les vérifie et les corrige sinon (AC-11).
  2. **Écran des codes TVA : formulaire en panneau** (règle d'interface du 10.12, C-0-22) — le dialogue `VatCodeDialog`
     de l'Epic 81 (onze champs avec *Activité*) est laissé tel quel par 86-2 (C-2-18, Q-2-6) ; candidat au plafond ou
     issue (reprise de 86-2 P2 ; § A).
  3. **Format des taux hors de l'epic** (C-0-21, C-0-24, amendés par C-0-27). **État relu le 2026-12-17, après la
     reprise de l'Epic 85** : `format_rate` (`kesh-report/src/pdf.rs`) **n'existe plus** (`grep -rn 'format_rate\b'
     crates` est vide) ; le PDF du formulaire écrit ses taux par `taux_du_pdf` (`pdf/vat_form.rs:697`) = `format!("{}
     %", kesh_core::accounting::vat::taux_court(taux, locale))` (« 8,1 % » en fr, « 8.1 % » ailleurs) ; `formatVatRate`
     (`products/product-helpers.ts`) n'existe plus (`product-helpers.ts:7` : « un taux de TVA ne s'écrit pas ici »,
     85-4b AC-18) ; `formatSwissRate(rate, locale)` est présent (`frontend/src/lib/shared/utils/amount-format.ts:76`) et
     rend **le nombre seul** (« 8,1 » en fr, « 8.1 » ailleurs : « le « % » est l'affaire de l'appelant »), le « % » étant
     écrit par le gabarit de chaque locale (`{ $rate } %` en fr-CH et de-CH, `{ $rate }%` en it-CH et en-CH, par exemple
     `vat-codes-select-option-foreign`, `messages.ftl` fr-CH `:5261`) ; côté serveur, **trois** fonctions, chacune à sa
     place : `kesh_core::accounting::vat_lines::format_vat_rate(rate, LangueTaux)` (`vat_lines_documents.rs:239`, nombre
     **et** « % » : « 8,1 % » fr, « 8.1 % » de, « 8.1% » it et en — les messages des refus et des avertissements),
     `kesh_core::accounting::vat::taux_court` (`vat.rs:26`, nombre seul : PDF du formulaire, `taux_du_pdf`,
     et messages des constats du contrôle XML, `services/vat_xml.rs:504`, dans la locale de l'installation lue par
     `errors.rs:97` — la liste `rates` y reçoit « {x} % » dans toutes les locales, `vat_xml.rs:511`) et la
     conversion `langue_taux` (`kesh-api/src/helpers.rs:141`). Restent à vérifier au solde (AC-6) : un taux écrit **hors**
     de ces formateurs, et un catalogue existant dont l'espace avant « % » est insécable (U+00A0) — l'espace ordinaire de
     fr-CH est la forme voulue (C-0-27), contrairement à ce que 86-3 P6 relevait sous C-0-24. Points E86-17, E86-24,
     E86-26, E86-27 et E86-28 de `a-reprendre-epic-85.md` : intégrés par l'Epic 85 (C-0-14, C-0-15 de son registre), plus à
     transmettre.
  4. **Issue de limite du taux annuel** (art. 81 al. 2 OTVA, C-0-7), ouverte par 86-1b (tâche 9) — vérifiée ouverte
     et citée (AC-13).
  5. **Écarts laissés à la charte d'interface** (§ 14 de la charte ; aucune issue ouverte par leurs stories, Q12 de la
     charte), à porter à la liste de l'AC-1 dès T0 : **86-2** (C-2-17 à C-2-21) — FO6 (`Input type="date"` faute de
     `DateInput`), ME2 (durée de l'avis : `notifyError` posé, l'écart restant est la durée), TA5 (`EmptyState` sans
     action), ME5 (`ConfirmDialog` absent de la branche : les confirmations de suppression et de désactivation se font
     sur `Dialog`), TE5 ; **86-3** (C-3-27) — FO8 (`Select` existant, `SelectField` à
     créer), ME4 (avertissements annuels en lignes de texte, `Notice` à créer) ; **86-5b** (section « Écarts laissés à
     la charte d'interface ») — TA1 (tableaux faits main de `VatFormFigures`, `VatReturnDelta`,
     `VatAnnualReconciliation`), ME4 (`VatFormWarnings`, bloc des parts), ME5 (dialogues du dépôt sans
     `ConfirmDialog`). Ce sont des écarts de forme P3 ou P4 (`enhancement`, composants des Epics 98 à 100), attendus
     du kickoff de l'epic d'écran du domaine : exclus du plafond par E1 ou E4 (composants d'un autre epic) et
     `à ouvrir`, jamais retenus d'office. Chaque entrée de l'inventaire est relue contre la fiche et le code de sa
     story à T0 (la liste de la fiche peut avoir changé au développement).
- **Issues peu coûteuses des modules touchés** : aucune liste reçue du mainteneur au kickoff (fichier d'epic,
  § « Issues peu coûteuses ») ; si elle arrive avant T0, l'AC-5 s'applique ; sinon aucune n'est prise (C-9-7).

## Acceptance Criteria

### A. La dette des stories de l'epic — choix des trois issues

1. **Liste source, une seule.** La dette proposée par les revues de code et les constats de développement des dix
   stories est tenue par l'orchestrateur, pendant le développement, dans
   `kesh-gate-logs/epic-tva/epic-86/issues-a-ouvrir.md` (hors dépôt ; patron : la liste de l'Epic 84,
   `kesh-gate-logs/epic-tva/epic-84/issues-a-ouvrir.md`) : une entrée numérotée par point, avec son **origine**
   (story, passe, finding : « 86-3 revue P2 L4 »), son **label** proposé (`bug`, `technical-debt`, `documentation`,
   `enhancement`), sa **priorité** (P1 à P4, § *Priorités des défauts*), les **fichiers** qu'elle touche, et son
   état (`à ouvrir`, `[RETENUE PAR 86-9]`, `[RETIRÉE : motif]`). Les points 2 et 3 du Contexte y sont portés dès T0
   s'ils n'y sont pas. **Le fichier a été créé par l'orchestrateur le 2026-12-10, après la validation P1** (quatre entrées,
   avec origine, label, priorité, fichiers et état au relevé de la P3) : il complète ces champs au besoin et y verse, au fil des stories, les
   LOW hors périmètre des revues de code et les constats de développement — sans quoi l'AC-4 n'aurait rien à trier. Le
   label suit la règle du 2026-11-14 : `bug` seulement pour un comportement faux visible.
   **Hors de cette liste** : les LOW de revue **dans le périmètre** d'une story, corrigés dans la story même (règle
   « un LOW qui touche la production peut se corriger dans la story », passe ciblée) — ils n'arrivent pas ici.
   *(Ajout du 2026-12-23, revue d'intégration de 86-4b, MEDIUM-1 :)* **Seconde source, relevée à T0** : toute entrée de
   `kesh-gate-logs/epic-tva/epic-86/reprises-croisees.md` dont le destinataire est 86-9, jugé puce par puce et non par
   la forme du titre : une puce « Pour 86-9 … » ou « 86-9 : … », une puce sans destinataire écrit placée sous un titre
   qui vise 86-9 (« Pour 86-9 (solde) … », « … — pour 86-9 »), et le choix provisoire C-5a2-10 ; une puce qui nomme un
   autre destinataire (« Pour 86-5b », reprise vers le registre) n'en est pas, même sous un tel titre. Le relevé se
   fait sur le texte entier, chaque ligne lue ; `grep -n '86-9'` n'en est que le point de départ. Seules les entrées qui
   ne changent que le **texte d'une fiche ou des notes de version** de l'epic se corrigent dans 86-9 sans passer par la
   liste ; **tout correctif de code ou de test** entre à la liste de l'AC-1 avec son origine, son label et sa priorité,
   puis suit les AC-2 à AC-4 (plafond compris). Le Change Log de la story cite chaque entrée relevée et ce qu'elle en
   fait.
2. **Critères d'exclusion** (une entrée qui en satisfait un n'est pas retenue, et reste `à ouvrir`) :
   - **E1** — elle touche un module **hors de l'epic** (fichier absent du tableau « Fichiers communs » du fichier
     d'epic) ou appartient à un autre epic (formateurs de l'Epic 85, fiches sorties) ; **ou** elle porte sur une
     clé, une fonction ou un texte que l'epic n'a pas écrit, même dans un fichier commun (un catalogue i18n est
     commun à tous les epics : une clé antérieure à l'epic reste à son propriétaire) ;
   - **E2** — elle exige une **migration**, une **route neuve** ou un **changement de contrat de l'API** (un ajout de
     champ de `details` ou de notice reste admis, comme 84-7) ;
   - **E3** — c'est une **limite de la conception** (taux annuel, collectivités et fondations, stocks, reçu) : elle
     relève des issues de limite (§ D), jamais du plafond ;
   - **E4** — son coût dépasse **un temps** de développement de cette story (au jugé de l'orchestrateur, écrit :
     plus de deux modules métier, ou une refonte d'écran existant hors de l'epic) ;
   - **E5** — elle est déjà ouverte sur GitHub par quelqu'un d'autre, ou recoupe une issue existante (la recouper
     dans le commentaire, ne pas la doubler).
3. **Critère d'ordre** parmi les entrées restantes, appliqué dans cet ordre jusqu'à départager :
   1. la **priorité** : P1 avant P2, P2 avant P3, P3 avant P4 ;
   2. le **label** : `bug` (comportement faux visible) avant `technical-debt`, puis `documentation`, puis
      `enhancement` ;
   3. l'**effet sur les livres ou la déclaration** : ce qui peut faire déclarer un montant faux (formulaire, XML,
      dépôt, écriture codée) avant ce qui ne touche que l'écran ou les tests ;
   4. la **proximité** : une entrée dont les fichiers sont déjà touchés par 86-9 (manuel, `docs/api-external.md`) ou
      par une autre entrée retenue avant une entrée qui ouvre un module de plus ;
   5. l'**ancienneté** : la première tracée (numéro le plus bas de la liste).

   **Un P1 ne passe pas d'un epic à l'autre sans être nommé** (`CLAUDE.md` § *Priorités des défauts*, engagement 2) :
   un P1 trouvé pendant le développement se corrige dans la story qui le porte, non au solde ; si un P1 arrive
   pourtant à la liste, il est retenu **avant** toute autre entrée, hors plafond s'il le faut, et une exclusion E2, E4
   ou E5 d'un P1 s'écrit au Change Log et au rapport de fin de story avec sa raison (pour décision du mainteneur).
4. **Retenue et trace.** L'orchestrateur applique les AC-2 et AC-3, marque **au plus trois** entrées
   `[RETENUE PAR 86-9]` (moins s'il n'y en a pas trois qui passent les exclusions : le plafond n'est pas un objectif),
   et écrit au Change Log de cette fiche, **avant** T2 : la liste complète triée, l'exclusion ou le rang de chaque
   entrée, et les trois retenues. Pour chaque retenue, il ajoute à cette fiche (section « D. Dette retenue », complétée
   à T1) un critère d'acceptation propre — le défaut, le test qui rougit sans le correctif (écrit avant le code), la
   mutation qui le prouve —, puis une **passe de validation ciblée** de cette section seule, avant tout code (règle de
   clôture de la § *Review Iteration Rule* : une passe qui ne rend aucun finding au-dessus de LOW). Toutes les autres entrées restent `à ouvrir` : le
   mainteneur, ou l'orchestrateur qui a l'accès, les ouvre en issue (« on trace toujours ») ; leur liste avec titre,
   label et priorité est jointe au rapport de fin de story et à la PR de l'epic.
5. **Issues peu coûteuses** (si le mainteneur a donné une liste avant T0) : une ou deux P3 ou P4 des écrans de TVA
   (réglages, codes), du formulaire d'écriture ou de la crate `kesh-vat`, choisies par les mêmes exclusions (E1, E2,
   E4) et le même ordre ; elles **ne comptent pas** dans le plafond de 3 (fichier d'epic) et se déclarent, comme
   les retenues de l'AC-4, au Change Log de cette fiche, avant T2. Elles se ferment par `closes #N` **dans la PR de l'epic**, jamais
   dans un commit (`refs #N`).
6. **Points de format hors de l'epic (point 3 du Contexte), tranchés à T0 sans entrer au plafond.** Les trois
   formateurs sont ceux du point 3 du Contexte, **relus à T0** (leur emplacement et leur forme se citent au Change
   Log) : à l'écran `formatSwissRate` (nombre seul, `amount-format.ts`), au serveur `format_vat_rate` (nombre et « % »,
   messages) et `taux_court` (nombre seul : PDF du formulaire, messages des constats du contrôle XML). (a) **Recherche close des taux écrits hors d'eux**
   (« chercher large », § *Inventorier les sites non résolus*) : frontend — un taux converti ou concaténé à la main
   (`.toFixed(`, `.replace('.', ',')`, `Intl.NumberFormat` ou gabarit de chaîne sur un taux, sans `formatSwissRate`) dans
   les fichiers de TVA (`frontend/src/lib/features/{vat-*,invoices,invoicing,credit-notes,supplier-invoices,products,journal-entries}`,
   routes de TVA) **et tout fichier du frontend que l'epic a touché** (`git diff --name-only <base-86>..HEAD -- frontend/src`,
   `<base-86>` = `4e93e7a1a` : avoirs de 86-4b, saisie de 86-3 compris ; chaque occurrence classée au Change Log) ;
   serveur — un `Decimal` de taux écrit en `format!`/`to_string` dans un message ou un PDF sans `format_vat_rate` ni
   `taux_court` (`crates/kesh-api/src`, `crates/kesh-report/src`, `crates/kesh-core/src`) ; catalogues — **l'espace insécable (U+00A0) avant
   « % »** dans `crates/kesh-i18n/locales/*/messages.ftl` (`grep -nP '\x{00A0}%'`, en locale UTF-8) et dans le frontend, et un gabarit
   de taux dont la forme ne suit pas C-0-27 (fr-CH et de-CH `{ $rate } %`, it-CH et en-CH `{ $rate }%`, espace
   ordinaire). **Un « % » écrit dans le gabarit après `{ $rate }` est la forme voulue**, non un défaut (le formateur
   écran ne rend pas le « % »). `format_rate` (ex-`pdf.rs:2031`) a disparu : le relever absent (`grep`), sans autre
   suite ; si une fonction nommée `format_rate` ou un appel `"{:.2} %"` sur un taux réapparaît, c'est un défaut de la
   story qui l'a posé. (b) Chaque site trouvé **hors des fichiers et des clés de l'Epic 86** entre à la liste de l'AC-1
   avec la mention de l'epic propriétaire (« Epic 81 », « Epic 82 », « Epic 83 » ou « Epic 85 » : exclusion E1) ;
   l'orchestrateur de cet epic en est informé par la liste, non par `a-reprendre-epic-85.md` (l'Epic 85 est fusionné
   dans la branche, ses points E86-n sont intégrés). Le PDF du formulaire écrit « 8.1 % » (espace) en it et en en
   (`taux_du_pdf`, `vat_form.rs:697`), et la liste `rates` des messages du contrôle XML de même (`services/vat_xml.rs:511`),
   quand `format_vat_rate` écrit « 8.1% » : l'écart est celui de la release des Epics 81 à 83 (PDF de 83-3b, que
   86-5b reprend ; contrôle XML de 83-5b) ; il se relève ici et, s'il subsiste à la fin de l'epic, entre à la liste (P4, `documentation` ou
   `bug` selon l'effet). (c) Un site trouvé **dans** une clé ou un fichier de l'Epic 86 est un défaut de la story qui
   l'a posé : corrigé ici **là où il est** (la clé, et l'appelant qui lui passe un taux non formaté), les quatre
   locales, un test, hors plafond, ligne au Change Log.

### B. Relectures d'un tenant

7. **Manuel FR relu d'un tenant contre le code de l'epic** (`.tex` seulement) : *(ajout du 2026-12-23, revue d'intégration de 86-4b, LOW-5 : la recherche des phrases « à venir » sur la TDFN couvre aussi `docs/manual/fr/datasheet.tex:92`, `docs/manual/fr/marketing-brochure.tex:318` et `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex:30` (cette dernière déjà dans le chapitre ; les deux premières hors de `chapitres/`))* chapitre TVA de
   `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` — § `sec:parametres-tva` (méthode de l'année,
   activités et taux nets : écran *Paramètres → TVA → Activités*, 86-2), § `sec:decompte-tva` et ses sous-sections
   (formulaire TDFN par activité, détail, PDF, CSV, avertissements, XML `simpleTaxRateMethod`, dépôt, rectificatif,
   concordance annuelle : 86-5a1, 86-5a2, 86-5b ; l'avertissement du taux net changé après un dépôt — jamais un refus — se relit là où l'écran des activités le dit, `sec:parametres-tva`, 86-2, et au décompte déposé qu'il ne recalcule pas, 86-5a2), § `sec:codes-tva` et le sélecteur
   (`sec:selecteur-code-tva` : codes d'activité, codes proposés et confirmés, 86-1b, 86-2) ; dans
   `ecritures-comptables.tex`, la saisie en TDFN (§ `sec:code-tva-lignes`, assistant, ligne d'activité TVA comprise,
   parts des activités, avertissements, recodage `sec:recodage-tva` : 86-3 ; champ « Activité » d'une ligne
   d'exportation, ligne « non ventilées par activité » des parts : 86-3b) ; dans `facturation.tex` (`sec:code-tva-ligne`) et
   `factures-fournisseurs-et-paiements.tex` (`sec:code-tva-facture-fournisseur`), qui disent aujourd'hui qu'une année en
   TDFN garde « l'écriture d'avant » (Epic 85), les documents en TDFN (taux légal affiché, avis de la méthode, avoirs,
   soldes, facture fournisseur sans impôt préalable : 86-4a, 86-4b) ; dans l'administration, `securite.tex` (rôles et
   routes `vat-activities`, compte des routes), `sauvegarde-et-restauration.tex` (tables neuves au `.keshbackup`,
   86-1a ; colonne `journal_entry_lines.vat_activity_id`, 86-3b ; deux migrations à sauvegarder avant la mise à jour) ; dans `utilisateur/tracabilite-journal-d-audit.tex` (actions d'audit `vat_activity.*`,
   `vat_net_rate.*`). **Cette liste n'est qu'un point de départ : l'inventaire est clos par une recherche**, jouée
   à T0 et au dernier commit —
   `grep -rnEi 'TDFN|dette fiscale nette|taux forfaitaire|taux net|activité' docs/manual/fr/chapitres --include=*.tex`
   (puis, pour les taux, `grep -rnE '[0-9]\.[0-9]+~?\\?%' docs/manual/fr/chapitres`) — dont **chaque occurrence** est
   lue et classée au Change Log (*juste*, *corrigée*, *hors epic*) : le relevé du 2026-12-10 trouvait déjà des
   phrases de la TDFN hors des chapitres nommés (au relevé du 2026-12-17 : `plan-comptable.tex:434`,
   `rapports-comptables.tex:646` et `:558`, `presentation-de-kesh.tex:42`, `mise-a-jour-de-kesh.tex:86`,
   `conformite-legale-suisse.tex:134`, `bienvenue-dans-kesh.tex:30` — « Restent à venir » : la TDFN, et les factures et
   avoirs codés que l'Epic 85 a livrés —, `comptes-prestataires.tex:231`, `annexes.tex:179` du manuel utilisateur), qu'une liste de fichiers
   aurait laissées ; les numéros de ligne se périment à chaque story, la recherche fait foi. Une seule voix : noms d'écrans et de boutons lus dans le catalogue fr-CH, codes de refus et d'avertissement lus
   dans `errors.rs`, les modules de `kesh-core` qui les déclarent (`vat_lines.rs`, `vat_form.rs`, `vat_settings.rs`…) et les listes de codes du frontend, aucune phrase d'une story contredite par une autre, renvois
   `\S\ref` résolus. **Les taux s'écrivent « 8,1 % »** dans le texte neuf de l'epic — au `.tex`, `8,1~\%`, virgule et
   espace liante de LaTeX, forme du manuel existant (`ecritures-comptables.tex:53`, `:129`, `rapports-comptables.tex:779`)
   et celle qu'a gardée le commit qui applique la décision du mainteneur (`a7f177a2f`, `release/tva-81-83`) ; la règle
   « espace ordinaire, sans insécable » de C-0-27 vise la chaîne que rend le formateur (écran, PDF, messages), non le
   source LaTeX (C-9-12) ; un taux à point dans un texte de l'epic est corrigé, un taux à point dans un texte antérieur
   à l'epic entre à la liste de l'AC-1 (exclusion E1, P4). Chaque écart corrigé est listé au Change Log (fichier,
   phrase avant/après en une ligne).
8. **Limites écrites, chacune une fois et au même endroit** — une sous-section ou un paragraphe « Ce que Kesh ne fait
   pas en TDFN » du chapitre TVA (là où 86-2 et 86-5b l'ont posé ; à défaut, à la fin de `sec:parametres-tva`), qui
   dit, chacune en une ou deux phrases, et sans renvoi à un numéro de story :
   - **le taux net est annuel** : un changement de taux décidé par l'AFC en cours de période (art. 81 al. 2 OTVA)
     n'est pas modélisé — avec le **numéro de l'issue de limite** (AC-13) ;
   - **le taux forfaitaire n'est pas servi** : une année réglée au taux forfaitaire se saisit, mais son formulaire,
     son XML et son dépôt restent refusés (`method_not_served`) ; il viendra d'une version ultérieure (ex-86-6) — avec le
     numéro de l'issue (AC-14 bis) ;
   - **collectivités publiques et fondations** : la loi leur ouvre le taux forfaitaire ; Kesh ne le propose qu'aux
     associations (`org_type`) — avec le numéro de l'issue si elle est ouverte (AC-14), sinon sans numéro ;
   - **changement de méthode** : Kesh ne propose pas encore les écritures de transition (reprise de l'impôt
     préalable, dégrèvement ultérieur, art. 79 et 81 OTVA) — elles se passent à la main (numéro de l'issue, AC-14 bis) ; les **stocks** au
     changement de méthode restent à confirmer (`droit-tva.md` § 11.7) ; **débiteurs et créanciers** : la note de
     droit dit qu'ils se corrigent dans les deux sens (`droit-tva.md` § 4.2, art. 79 al. 4 et art. 81 OTVA) ; que
     rien ne soit à corriger en contre-prestations convenues n'est qu'une **lecture déduite** (C-0-10, « écrit comme
     tel au manuel ») : le manuel la présente comme telle (« selon notre lecture, à confirmer »), jamais comme un
     fait, et sans conseil de ne pas corriger ;
   - **l'écriture de décompte** (impôt TDFN dû au décompte) ne se passe pas encore depuis le décompte déposé :
     elle se saisit à la main (ex-86-7, epic « Comptabiliser et payer », #397) ;
   - **exportations facturées non ventilées** : une facture, un avoir ou un solde écrit ses exportations (chiffre 220)
     sans activité ; elles se rattachent après coup par *Attributs de ligne* (86-3b), un champ « activité » sur les
     lignes de document étant à venir — avec le numéro de l'issue (AC-14 bis (c)) ;
   - **TDFN et contre-prestations reçues** : formulaire non servi (`consideration_not_served`) jusqu'à la prise en
     charge du reçu (C-0-11) ;
   - **les limites de la TDFN posées par les stories du formulaire et du dépôt** (notes de 86-5a1, 86-5a2, 86-5b) :
     pas de fichier XML pour une année antérieure à 2025 ; une correction saisie en TDFN ne se compte plus si l'année
     repasse en méthode effective ; le numéro des lignes « anciens taux (jusqu'au 31.12.2023) » du formulaire TDFN
     n'est pas établi (Kesh compte ces prestations au chiffre 323). *(Annoté le 2026-12-17 : le sens du 415 en TDFN et
     les numéros des chiffres du formulaire depuis 2025 sont établis par la recherche du 17.12 — 86-5a1 Q-5a-1,
     Q-5a-2 ; registre — et sortent de cette liste ; l'impôt sur les acquisitions au taux légal, sans déduction, est
     une décision du décideur TVA (86-5a1 Q-5a-4 ; registre, entrée du 2026-12-17), établie aussi par la recherche :
     ce n'est plus une limite « à confirmer ».)*
   **Chacune une seule fois** : ces dernières limites s'écrivent au moment du geste qu'elles bornent (formulaire,
   fichier XML, dépôt : `rapports-comptables.tex`, paragraphe « Limites », `:646` au relevé du 2026-12-17, par 86-5a2 AC-15) ; le paragraphe des limites les
   reprend en **une ligne chacune avec un renvoi `\S\ref`** vers ce passage, sans les recopier en d'autres mots ; le
   relevé de ce qui est dit où se fait à T5 et se déclare au Change Log. Même règle pour les **exportations facturées
   non ventilées** : la limite est écrite au geste par 86-3b (AC-12, `ecritures-comptables.tex`, § `sec:code-tva-lignes`,
   paragraphe TDFN) ; le paragraphe des limites la reprend en une ligne, avec son renvoi `\S\ref` et le numéro de
   l'issue, sans la recopier en d'autres mots.
   Le manuel d'administration (`conformite-legale-suisse.tex`) renvoie à ce paragraphe au lieu de le recopier (AC-11).
9. **Les phrases « à confirmer »** du manuel (seuils, périodicités, 235 des diminutions ; les chiffres du formulaire
   depuis 2025, le 415 en TDFN et le 399 sont **établis** par la recherche du 17.12, et l'impôt sur les acquisitions au
   taux légal, sans déduction, est **décidé** par le décideur TVA (Q-5a-4) : une phrase du manuel qui les dirait encore
   « à confirmer » est un écart du cas (iii)) se relèvent par `grep -rni 'à confirmer'
   docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (sans la casse : « À confirmer avec votre
   fiduciaire », `:905` au relevé du 2026-12-17, échappe à la forme sensible à la casse) (et les chapitres de l'AC-7) et se classent, au Change
   Log, **chacune** dans l'un de ces trois cas, jamais « une à une » sans table : (i) une constante **à confirmer** de
   l'un des **deux** registres — `kesh_vat::droit::CONSTANTES_A_CONFIRMER` (AC-15) ou celui de `kesh-core`
   (`vat_settings.rs`, qui garde `PERIODICITES_TAUX_FORFAITAIRE`, `SEUIL_DECOMPTE_ANNUEL`, `SEUIL_LIBERATION`) :
   même valeur, même mot (« à confirmer ») ; (ii) un point de `droit-tva.md` § 11 **sans constante** (numéro des
   lignes « anciens taux » du formulaire TDFN : § 11.5, non établi par la recherche du 17.12 ; stocks : § 11.7 ; durée
   avant la TDFN : § 11.2), nommé comme tel ; (iii) une phrase sans l'un ni
   l'autre : écart, corrigé. Aucune valeur écrite dans le manuel qui ne soit dans une constante ou dans un catalogue
   que la doc du registre nomme (« valeurs aussi écrites en toutes lettres »). Ligne au Change Log par écart.
10. **PDF contrôlé, aplati, non commité** : `scripts/mem-guard.sh make -C docs/manual fr` (ou `latexmk -xelatex` sous le
    même plafond : un `lualatex` emballé a déjà emporté des sessions, `CLAUDE.md` § *Plafonds mémoire*) sur le worktree,
    puis pour chaque phrase vérifiée des AC-7 à AC-9 et AC-11 :
    `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' ' | grep -F '<phrase>'` (et `admin-manual.pdf`
    pour l'AC-11) ; la compilation doit être sans erreur et sans renvoi non résolu (`??` absent du texte aplati) ; les
    PDF régénérés sont **remis à leur état commité** avant le commit (`git checkout -- docs/manual/fr/user-manual.pdf
    docs/manual/fr/admin-manual.pdf docs/manual/fr/marketing-brochure.pdf`), et les fichiers intermédiaires de LaTeX
    ne sont pas ajoutés (`git status --porcelain` relu avant le commit), conformément à la règle des fichiers communs.
    **Aucune figure neuve** n'est ajoutée au manuel par cette story (C-9-9). Résultat (phrases trouvées, nombre de `??` : 0) au Change Log.
11. **Phrases du manuel d'administration sur la TDFN** (relevé du 2026-12-17 ; **elles se retrouvent par leur
    étiquette de fin de ligne `% R<n>` **dans leur fichier** — une étiquette n'est pas unique dans le manuel, `% R060`
    marque aussi des lignes d'`installation.tex`, d'`import-bancaire.tex` et de `facturation.tex` — et par recherche,
    les numéros de ligne se périment**) : (a)
    `conformite-legale-suisse.tex`, étiquette `% R235` (`:134`) : « Il ne gère ni le taux de la dette fiscale nette,
    ni les taux forfaitaires, ni les contre-prestations reçues » — la phrase « La méthode effective (taux réels) est
    seule supportée », que 86-5a2 AC-15 cite à `:57`, n'existe plus ; si 86-5a2 AC-15 a récrit R235, la vérifier (TDFN
    servie, taux forfaitaire et contre-prestations reçues non servis, renvoi au paragraphe des limites de l'AC-8) ;
    sinon la récrire ici dans ce sens ; (b) `presentation-de-kesh.tex`, `% R060` (`:42`) : « Une entreprise
    assujettie qui décompte selon les taux de la dette fiscale nette, les taux forfaitaires ou les contre-prestations
    reçues ne peut pas encore tenir ses livres » — vraie pour les deux derniers, **fausse pour la TDFN** une fois 86-4a
    et 86-5a2 livrées : à récrire ici (la TDFN se tient dans Kesh, avec ses limites, renvoi au paragraphe de
    l'AC-8) ; (c) `mise-a-jour-de-kesh.tex`, § « Ce qu'il faut faire » (`:86`) : « ceux d'une année au taux de la dette
    fiscale nette, au taux forfaitaire ou aux contre-prestations reçues gardent l'écriture d'avant, sans code » —
    fausse pour la TDFN (86-4a écrit ces documents contre le code d'activité) ; et le paragraphe « Les documents codés,
    pour les intégrations » (`:90`, points (1) à (11), changements de contrat de l'Epic 85) : relu contre 86-4a
    (point (10), `null` au lieu de `SANSIP` en TDFN : reste vrai tant que `offert_a_la_methode` ne change pas), la
    **liste des changements de contrat de l'Epic 86** s'y ajoute ou y renvoie. La phrase de `conformite-legale-suisse.tex`
    sur la concordance (`% R234`, `:133`) a changé depuis la rédaction : « Le décompte n'est pas rapproché du solde du
    compte de TVA due » **n'existe plus** (l'Epic 84 l'a récrite : concordance, dépôt, concordance annuelle) ; la relire
    contre 86-5a1 et 86-5a2 (la concordance et le dépôt servent la TDFN) et la compléter si elle ne les couvre pas ; si
    un écart sort du périmètre de l'Epic 86, il entre à la liste de l'AC-1 (documentation, P3). Ligne avant/après au
    Change Log, par phrase.
12. **`docs/api-external.md` relu d'un tenant** contre `crates/kesh-api/src/lib.rs` (routes et rôles), `errors.rs`
    (codes, `details`, `params`) et les sérialisations : la section des activités et taux nets (86-1b : `GET|POST
    /vat-activities`, `GET|PUT|DELETE /vat-activities/{id}`, `…/net-rates`, `…/net-rates/{year}`, la proposition et la
    confirmation `POST …/{id}/codes`, réponse `201 { codes, updatedCodes }`), `GET /vat-activities/shares?year=`
    (86-3, seule source des parts, C-0-19 ; `years[]` avec `unallocatedExemptTurnover` et
    `notificationProcedureTurnover`, décisions Q-3-8 et Q-3-9), `activityId` sur `vat-codes` ; `activityId` dans `vat`
    d'une ligne d'écriture (saisie, réponse, `PATCH …/line-attributes`), refus `VAT_LINE_ACTIVITY_NOT_ALLOWED` et
    `VAT_ACTIVITY_IN_USE` étendu aux lignes (86-3b) ; les avertissements de saisie
    (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`, et les deux avertissements des parts de 86-3 AC-11 : `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, dépassement régulier, et `VAT_NET_RATE_LAPSED`, caducité, trois années civiles closes de suite ; forme de `…/shares` : `years[]`, `activities[].shares[]`, `warnings[]`) ; les documents en TDFN (86-4a ; lignes existantes
    sur la TDFN, au relevé du 2026-12-17 : `:536`, `:544`, `:622`, `:648`, `:909` (raisons `net_tax_rate` et `flat_rate`
    de `VAT_DOCUMENT_NOT_CODED`, que 86-4a retire en convenu), `:922`, `:1031`-`:1040`, `:1077`, `:1421`,
    `:2161`, `:2237`, `:2778`, `:3044`, `:3552`, `:3576` — dont plusieurs disent qu'une année en TDFN est « non
    servie » en documents codés (Epic 85) et que 86-4a rend fausses : AC-23 de 86-4a les récrit, la relecture le
    constate) ; le formulaire, la concordance, le XML et les
    dépôts servis en TDFN (86-5a1, 86-5a2 : `suppliesPerActivity`, `method_not_served` restant pour `flat_rate`,
    l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` au `PUT …/net-rates/{year}`, jamais un refus — le
    `409 VAT_NET_RATE_FROZEN` prévu jusqu'au 2026-12-17 n'existe pas et ne doit apparaître nulle part, décision du
    décideur TVA sur les périodes déposées). **Les codes et les routes se relèvent par un inventaire clos, non par une liste
    écrite ici** (une énumération omet la forme imprévue : le relevé du 2026-12-10 des fiches nomme déjà
    `VAT_ACTIVITY_NOT_FOUND`, `VAT_ACTIVITY_DUPLICATE`, `VAT_CODE_IN_USE` étendu au changement d'activité,
    `VAT_CODE_REQUIRED`, `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, les raisons `sale_method_differs` et
    `expense_nature_account` de `VAT_DOCUMENT_NOT_CODED`, que la liste d'origine omettait) : (a) tout code ou motif
    ajouté entre la base de l'epic et la tête **dans le code de production** — `git diff <base-86>..HEAD -- crates/kesh-api/src
    crates/kesh-core/src crates/kesh-vat/src` (`<base-86>` = `4e93e7a1a`, la fusion qui a repris l'Epic 85 : depuis
    `75f6a73c5`, l'inventaire noierait les codes de l'Epic 85, déjà au guide par sa propre relecture), lignes `+` hors `mod tests` et fichiers `*tests*.rs`, portant une chaîne
    `"[A-Z][A-Z0-9_]+"` (codes de refus et d'avertissement : ils ne vivent pas tous dans `errors.rs`, les
    avertissements de saisie sont déclarés dans `kesh-core`, `vat_lines.rs`, `vat_form.rs`, `vat_settings.rs`…) ou une chaîne `"[a-z]+(_[a-z]+)+"` (motifs et
    raisons des `details` : `method_not_served` vit dans `kesh-core/src/accounting/vat_form.rs` et les services, non
    dans `errors.rs`) — est cherché dans `docs/api-external.md` (`grep -nF`), avec son statut HTTP, son
    `details`/`params` et sa condition ; les chaînes relevées qui ne sont ni un code ni un motif de l'API (clés de
    catalogue, noms de colonne) se classent « hors contrat » au Change Log, une ligne chacune ; (a bis) **un code
    existant dont la condition change** (`VAT_CODE_IN_USE` étendu au changement d'activité, `VAT_CODE_REQUIRED` étendu
    aux années en TDFN, `400 VALIDATION_ERROR` qui nomme `activityId` sur `vat-codes`) n'a pas de ligne `+` portant
    son nom : il se relève par les mentions « ⚠️ » des notes de version des dix fiches (AC-18) et par les sites
    `+` qui le **lèvent** (`grep -nE 'VatCodeInUse|ActivityRequired|VAT_CODE_REQUIRED|VAT_CODE_IN_USE|activityId'` sur le même diff : les noms
    de variante `VatCodeRequired` et autres sont posés par le développement, la recherche se tient donc aussi sur les
    chaînes de code ; le tri `hors mod tests` se fait à la main sur le résultat, un diff ne le sait pas), et sa
    condition neuve est écrite au guide ; (b) toute route ajoutée à `crates/kesh-api/src/lib.rs`
    (même diff) a sa ligne dans le guide, avec son rôle, **et** son sort pour une clé d'API (mutations fermées,
    `API_KEY_ADMIN_FORBIDDEN` ou `API_KEY_OPERATION_FORBIDDEN`, lectures ouvertes), recoupé à la liste des opérations
    réservées à l'interface web (`:82`) et aux encadrés des clés (`:86-98`) ; (c) tout champ de réponse neuf des
    sérialisations de l'epic est décrit. Un code, une route ou un champ sans trace au guide est un écart, corrigé ici
    (le guide, jamais le code pour coller au guide). Chaque changement de contrat (`b`) porte la mention « depuis la
    release de l'Epic 86 » (forme des encadrés existants, `:94`) ; les chaînes décimales restent à point (`"7.80"`,
    C-0-21) ; les taux affichés dans les exemples de messages sont à virgule. Écarts listés au Change Log. Il n'existe
    **pas** de description OpenAPI (`:3020`, « Pas de spécification OpenAPI ») : rien à y suivre.

### C. Limites, constantes, fiches sorties, notes de version

13. **Issue de limite du taux annuel vérifiée ouverte** : « TVA TDFN : le taux net est annuel ; un changement de taux
    décidé par l'AFC en cours de période (art. 81 al. 2 OTVA) n'est pas modélisé » (`enhancement`, P3, ouverte par
    86-1b tâche 9). Vérification par le mainteneur ou l'orchestrateur qui a l'accès (`gh issue view <N> --json state`
    : `OPEN`) ; son numéro est cité au manuel (AC-8) et à `docs/api-external.md` ; si elle n'a pas été ouverte, elle
    l'est maintenant (gabarit `feature_request.yml`), jamais par l'agent de développement s'il n'a pas l'accès. Elle
    ne compte pas au plafond (E3) et **reste ouverte** après l'epic.
14. **Issue de limite des collectivités publiques et des fondations** : prévue à l'ouverture par ex-86-6 (C-6-7),
    sortie de l'epic. Le manuel de l'Epic 86 la nomme comme limite (AC-8) : elle est donc ouverte maintenant si elle
    ne l'est pas (`enhancement`, P3 ; titre de la fiche ex-86-6, « Taux forfaitaires : collectivités publiques et
    fondations non modélisées »), et la fiche ex-86-6 reçoit son numéro (AC-17), pour ne pas la doubler (Q-9-2).
14 bis. **Issues des autres limites écrites au manuel** (« on trace toujours » : un point qu'on décide de ne pas
    traiter s'ouvre en issue, `CLAUDE.md` § *Priorités des défauts* ; Q-9-4) : à l'AC-8, trois limites n'ont ni issue
    ni epic receveur déclaré au dépôt — (a) **le taux forfaitaire n'est pas servi** (formulaire, XML, dépôt, ex-86-6 :
    `enhancement`, P3, titre « Taux forfaitaires : formulaire, fichier XML et dépôt non servis ») ; (b) **les
    écritures de transition de méthode et les stocks** (ex-86-8, proposée à l'Epic 87 : `enhancement`, P3, titre
    « TVA : écritures de transition de méthode (impôt préalable, dégrèvement, stocks) non proposées ») ; (c) **le champ
    « activité » sur les lignes d'exportation des documents** (limite de 86-3b, décision Q-3-8 ; `enhancement`, P3 ;
    déjà à la liste de l'AC-1, entrée « Activité TDFN sur les lignes d'exportation des documents ») ; elles
    s'ouvrent maintenant si elles n'existent pas (même condition d'accès qu'à l'AC-13 ; les chercher d'abord, pas de
    doublon), leur numéro va au manuel (AC-8), aux notes de version (AC-18) et à la fiche sortie concernée (AC-17).
    **L'écriture de décompte** (ex-86-7) est tenue par l'epic « Comptabiliser et payer » et son issue (#397, lue au
    fichier d'epic) : aucune issue neuve, son numéro est cité. Aucune de ces issues ne compte au plafond (E3).
15. **Registre `CONSTANTES_A_CONFIRMER` de `kesh_vat::droit` relu** (`crates/kesh-vat/src/droit.rs`) : chaque entrée
    est une `pub const` du module dont le bloc de doc contigu dit **« à confirmer »**, nomme sa **source** (article de
    loi ou d'ordonnance, Info TVA, eCH-0217) et l'**état lu** (`droit-tva.md`, date), et a un **test de valeur** ; la
    `valeur` du registre égale la constante (forme `"a, b"` pour un tableau). Liste attendue à la sortie de l'epic
    (à recontrôler à T0, une ligne au Change Log par constante, test qui la garde cité) :
    | Constante | Story | Valeur attendue |
    |---|---|---|
    | `SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES` | 86-1a | 502400000 |
    | `SEUIL_TDFN_IMPOT_CENTIMES` | 86-1a | 10800000 |
    | `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` | 86-1a | 3 |
    | `DIMINUTIONS_SIMPLE_AU_235` | 86-5a1 | true |

    (Recompté le 2026-12-10 depuis les fiches : cinq constantes à 86-1a AC-6 — `SEUIL_PART_ACTIVITE_PCT`,
    `PERIODES_AVANT_CADUCITE`, `SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES`, `SEUIL_TDFN_IMPOT_CENTIMES`,
    `PERIODES_MIN_EFFECTIVE_AVANT_TDFN` — plus trois à 86-5a1 AC-1 : **huit** ; périmètre : le registre de
    `kesh_vat::droit` seul.) *(Annoté le 2026-12-17, alignement sur la décision Q-3-1 du décideur TVA :
    `SEUIL_PART_ACTIVITE_PCT` (10) et `PERIODES_AVANT_CADUCITE` (3), art. 86 OTVA, droit en vigueur dès le 1.1.2025,
    sont **confirmées** et sortent du tableau — 86-1a les retire du registre dans son temps 2 ; reste **six** : trois à
    86-1a, trois à 86-5a1.)* *(Annoté le 2026-12-17, recherche du 17.12 sur le formulaire : `CHIFFRES_FORMULAIRE_SIMPLE`
    (quinze chiffres, 205 compris) et `CHIFFRE_PAR_ACTIVITE` (**323**, non plus 322) sont **confirmées** (86-5a1 AC-1)
    et sortent du tableau ; reste **quatre** : trois à 86-1a, une à 86-5a1.)*

    Les constantes **confirmées** (`PERIODES_MIN_TDFN_AVANT_EFFECTIVE`, `PERIODES_MIN_TAUX_FORFAITAIRE`, et, depuis la
    décision Q-3-1, `SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE` — art. 86 OTVA, Info TVA 12 — et, depuis la
    recherche du 17.12, `CHIFFRES_FORMULAIRE_SIMPLE` et `CHIFFRE_PAR_ACTIVITE` — formulaire TDFN en ligne de l'AFC,
    eCH-0217 v2.0.0) n'y figurent pas et leur doc dit « Confirmée ». Toute constante ajoutée par une story de l'epic et absente de ce tableau est
    relevée (Change Log) et vérifiée de même ; toute constante du tableau absente du code est un écart de la story qui
    devait la poser (arrêt, l'orchestrateur décide). En plus : (a) aucune valeur de droit de la TDFN en second
    littéral en code de production (`grep -rnE '\b(5_?024_?000|108_?000|502_?400_?000|10_?800_?000)\b' crates/
    --include=*.rs` : seuls `droit.rs` et les tests ; même recherche sur `323` pris comme nombre
    entier seul (`grep -rnE '(^|[^0-9.])323([^0-9.]|$)' crates/kesh-core crates/kesh-api/src --include=*.rs` ; les
    identifiants d'entreprise de test du type `CHE-109.322.551` n'en sont pas) : aucun site hors de la constante et
    des tests ; *(annoté le 2026-12-17 : la recherche portait sur `322`, valeur d'avant la recherche du 17.12)*) ; (b) le registre de `kesh-core`
    (`vat_settings.rs`) ne porte plus les noms passés et renvoie à `kesh_vat::droit` (86-1a AC-7) ; (c) si le
    mainteneur a confirmé une valeur depuis la conception (`droit-tva.md` § 11), la constante ne change pas dans
    cette story : le point entre à la liste de l'AC-1 (Q-9-3) ; (d) **le second registre** : `CONSTANTES_A_CONFIRMER`
    de `kesh-core` (`vat_settings.rs`) garde, après 86-1a AC-7, `PERIODICITES_TAUX_FORFAITAIRE`,
    `SEUIL_DECOMPTE_ANNUEL` et `SEUIL_LIBERATION` (et eux seuls, par ses tests de valeur et de balayage, restés
    verts) : leur doc dit « à confirmer », nomme source et état lu, et les phrases du manuel qui les citent
    (périodicités du taux forfaitaire, seuils du décompte annuel et de la libération) y renvoient (AC-9, cas (i)).
16. **Fiches sorties : statut et en-tête.** `86-6-taux-forfaitaires.md`, `86-7-ecriture-decompte-tdfn.md`,
    `86-8-transitions-methode.md` portent `Status: moved` et l'encadré de sortie (epic receveur, registre C-0-16,
    C-0-17, C-0-18) ; `sprint-status.yaml` les porte à `moved` (ou au statut équivalent que le registre emploie) et
    non à `backlog` ; aucune fiche de l'Epic 86 ne les cite autrement que « ex-86-6 (epic de suite) », « ex-86-7
    (epic “Comptabiliser et payer”) », « ex-86-8 (transitions, Epic 87) » (`grep -nP '(?<!ex-)\b86-(6|7|8)\b'` — la forme « ex-86-6 » est la bonne et ne se relève pas — sur
    `_bmad-output/implementation-artifacts/86-*.md` (hors `86-*-validation-prompt-*.md`) et le fichier d'epic, hors
    des trois fiches elles-mêmes, des Change Logs datés et des noms de fichier : chaque occurrence restante est
    corrigée ou justifiée au Change Log ; un relevé sans l'exclusion rend plus de cent occurrences presque toutes
    justes, et ne contrôle rien).
17. **Fiches sorties : reprises transmises.** Chaque fiche sortie reçoit, avant son « Dev Agent Record », une section
    **« Reprises transmises par l'Epic 86 »** qui liste, une ligne chacune avec son origine, les points des reprises
    croisées et du registre qui la visent — liste relevée à la rédaction, à compléter à T0 depuis
    `kesh-gate-logs/epic-tva/epic-86/reprises-croisees.md` et les Change Logs des fiches (tout point « ex-86-6 »,
    « ex-86-7 », « ex-86-8 » ou « 86-6 », « 86-7 », « 86-8 ») :
    - **ex-86-6** : la section des activités ne reçoit que `years` — lui ajouter `rules.flatRateAllowed` (86-2 P1) ;
      son AC-16 (équivalences `flat_rate` réservées aux associations) est tenue par 86-1b (C-1-13) et se réduit à ses
      tests (86-1 P1) ; la clé de colonne `vat-form-column-flat-rate` est posée par 86-5b, ses AC-20 et AC-21
      renvoient à `vatFormRateColumnLabels` et aux aides E2E `creerActiviteAvecTaux` / `reglerAnneeSimple` (paramètre
      `method`) (86-5b P1) ; la garde 409 de l'export a été retirée par 86-5a1 (86-5a P1), son AC-9 est à relire ;
      les avertissements de dépassement régulier et de caducité (trois années civiles closes de suite, décision Q-3-1)
      ne valent pas pour le taux forfaitaire (C-0-13) ; un seul
      formateur de taux (C-0-27, qui amende C-0-24) ; règle d'interface du 10.12 (C-0-22) ; numéro de l'issue des collectivités (AC-14)
      et de celle du taux forfaitaire non servi (AC-14 bis) ; ramener `PERIODICITES_TAUX_FORFAITAIRE` (`kesh-core`) et
      `PERIOD_MONTHS_FLAT_TAX_RATE` (`kesh-vat`, `checks.rs:65`) à une seule constante de `kesh_vat::droit` (86-1a,
      C-1-1) ; réemployer sans reprise ce que 86-5a1, 86-5a2 et 86-5b écrivent générique pour `flat_rate` (leurs
      D-5 : `variante_simple`, `isSimpleVatMethod`, `vatFormRateColumnLabels`, avertissement du taux net changé après un dépôt, doc de
      `MethodNotServed`) ; validation P2 non faite ;
    - **ex-86-7** : `vat_return_lines.amount` vaut 0 sur les lignes d'activité (86-5a P1) ; l'instantané TDFN est
      celui de 86-5a1 ; la garde « écriture de décompte non codable » revient d'abord à tva4b-1 (C-0-12) ; aucune
      passe de validation faite ;
    - **ex-86-8** : lister au dialogue des transitions les lignes dont le sens change avec la méthode (415 porté par
      une ligne de base en TDFN) (86-5a P1 ; 86-5a1 D-7) ; la route `GET /api/v1/vat-settings/years/{year}/transitions`
      se crée avec elle (fichier d'epic, § Routes) ; C-0-10, Q-0-3 ; stocks (`droit-tva.md` § 11.7) ; règle
      d'interface du 10.12 (C-0-22) pour son dialogue ; numéro de l'issue des transitions et des stocks (AC-14 bis) ;
      aucune passe de validation faite.
    Les renvois « 86-1 », « 86-4 », « 86-5a » de ces fiches ne sont **pas** réécrits (leur encadré de sortie donne la
    correspondance). **Remise** : pour chaque epic receveur, l'orchestrateur dépose une note hors dépôt, ou complète
    celle qui existe, avec le chemin de la fiche sur `epic/tva-6-tdfn`, son commit, et la liste ci-dessus — trois
    notes : `kesh-gate-logs/epic-tva/a-reprendre-tva4b.md` (ex-86-7, epic « Comptabiliser et payer »),
    `kesh-gate-logs/epic-tva/a-reprendre-epic-87.md` (ex-86-8, **et** le point de 87-1a C-1a-16 : en faisant passer
    `Received` à « servi », tenir compte de `RaisonNonServi::Received { tdfn }`, seule la forme
    `tdfn: false` devenant servie) et `kesh-gate-logs/epic-tva/a-reprendre-taux-forfaitaires.md` (ex-86-6,
    epic de suite sans clé encore) ; la remise est citée au Change Log. **L'Epic 85 est fusionné dans la branche** (`4e93e7a1a`) : plus de transmission à son orchestrateur. Les points
    « à transmettre à l'Epic 85 » des reprises croisées (85-1, 85-4a, 85-5) et les points E86-12 à E86-28 de
    `a-reprendre-epic-85.md` ont été intégrés par ses passes de reprise (C-0-13 à C-0-15 de son registre). 86-9 **vérifie
    au code**, à T0, ceux que les fiches de l'epic supposent livrés — le prédicat unique `service_documents_codes`
    (`vat_lines_documents.rs:203`) et l'accesseur `est_assujetti_en_methode_effective` (`:183`), `format_vat_rate`
    (`:239`) et `langue_taux` (`kesh-api/src/helpers.rs:141`) — et cite la ligne lue ; les points qui restent à
    **86-4a** (variante `ServiParTdfn` et retrait de `NetTaxRate`/`FlatRate` de `RaisonNonServi`, raisons
    `sale_method_differs` et `expense_nature_account`, « étape 0 » de la décision de codage des diminutions,
    `crates/kesh-db/src/repositories/diminutions_tva.rs:148`, `:164`, équivalence au rang « article ») sont lus **absents
    du code de l'Epic 85** à T0 et vérifiés **présents** à T11 ; un point ni intégré ni porté par une fiche de l'epic
    (aucun au relevé du 2026-12-17) est un écart, qui entre à la liste de l'AC-1.
18. **Notes de version de l'epic assemblées** dans le fichier d'epic, § « Notes de version » (le texte provisoire a
    été corrigé par l'orchestrateur après la validation P1, commit `a3ee8f672` : « servis en TDFN, le taux forfaitaire
    restant non servi » ; l'assemblage le remplace par les notes complètes), depuis les sections « Notes de version » des dix fiches et de celle-ci — repérées **par leur titre**
    (`grep -n '^#\+ Notes de version'` sur chaque fiche, au dernier état : les numéros de ligne relevés le 2026-12-10
    se périment, 86-1a `:488`, 86-1b `:498`, 86-2 `:680`, 86-3 `:884`, 86-3b `:322` (relevé du 2026-12-17, après `7e26e110c` ; `:320` avant), 86-4a `:812`, 86-4b `:385`, 86-5a1 `:881`, 86-5a2
    `:510`, 86-5b `:1005`) —, **sans** celles des fiches sorties (elles partent avec leurs epics), dédoublonnées,
    en une seule voix, rangées *Ajouté / Modifié / Corrigé / Sécurité*, avec un paragraphe *Limites* qui reprend l'AC-8
    en une ligne par limite (numéros d'issue compris). **En tête**, deux avertissements :
    - ⚠️ **Sauvegarde complète avant la mise à jour** : la release porte deux migrations de cet epic
      (`20261218000001_vat_activities` et `20261218000002_journal_line_vat_activity`, DDL seul, non breaking,
      `kesh_version_min_required` inchangé par elles ; les
      migrations des autres epics de la même release s'ajoutent à l'assemblage de la release) ; Kesh écrit sa
      sauvegarde `backup/pre-upgrade/` avant de migrer, et le retour à la version précédente passe par la sauvegarde
      d'avant la mise à jour (base, `.keshbackup` et dossier des documents) ;
    - ⚠️ **Changements de contrat de l'API** — la liste se **recompte** depuis les mentions « ⚠️ Changé (contrat de
      l'API) » et « ⚠️ » des notes des dix fiches, non depuis cette énumération, qui en donne le contenu au relevé du
      2026-12-10 : formulaire, concordance, XML et dépôts servis en TDFN (`200` au lieu de `409 VAT_FORM_UNAVAILABLE`
      `method_not_served`, qui reste rendu pour le taux forfaitaire) ; factures, avoirs, soldes et factures
      fournisseur d'une année en TDFN ou au taux forfaitaire (contre-prestations convenues) écrits TVA comprise, sans
      ligne de TVA, et `400 VAT_CODE_REQUIRED` (créé par l'Epic 85 pour la méthode effective, **étendu** aux ventes d'une année en TDFN)
      à la validation d'une ligne de vente chiffrée sans code (86-4a), les raisons `sale_method_differs` et
      `expense_nature_account` **neuves** de `VAT_DOCUMENT_NOT_CODED` et le **retrait** de ses raisons `net_tax_rate` et
      `flat_rate` en convenu, que le contrat de l'Epic 85 documente (86-4a AC-23) ; `POST` et
      `PUT /vat-codes` qui refusent une vente imposable valide en TDFN ou au taux forfaitaire sans activité
      (`400 VALIDATION_ERROR`, champ `activityId`) et `VAT_CODE_IN_USE` étendu au changement d'activité (86-1b) ;
      l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` (86-5a2, ajout : un taux net changé après un dépôt
      s'écrit, aucun refus) ; en méthode effective, une ligne d'un code d'activité qui porte un
      avertissement bloquant (86-5a1) ; la colonne `Activité` ajoutée en dernière position du CSV des lignes comptées
      (86-5b) ; et, **si 86-5b le change encore**, l'affichage des taux au PDF et à l'écran du formulaire : au relevé du 2026-12-17
      le PDF écrit déjà « 8,1 % » (`taux_du_pdf`, `vat_form.rs:697`, release des Epics 81 à 83) — ce
      changement n'est alors pas de l'Epic 86 et sort de la liste. Le tableau « Contrat de l'API » du **fichier d'epic** (complété par l'orchestrateur après la
      validation P1, commit `a3ee8f672` : refus de `vat-codes` sans activité, `VAT_CODE_REQUIRED`, ligne d'activité
      en effective, colonne CSV ; la ligne « Refus neufs limités aux routes et champs neufs » devenue « Refus neufs des
      routes neuves ») est relu contre cette liste et la liste recomptée ; tout écart restant se corrige. Le commit `891e7323d` y a déjà
      porté `VAT_CODE_IN_USE` étendu au changement d'activité et corrigé la phrase sur la « description OpenAPI »
      (« Kesh n'a pas de description OpenAPI ») : la relecture le **constate** au lieu de le refaire.
    Le `CHANGELOG.md` n'est **pas** écrit. Les notes de cette fiche s'y fondent (section « Notes de version »
    ci-dessous).

### D. Dette retenue (complétée à T1)

19. *(Section vide à la rédaction.)* Une sous-section par issue retenue à l'AC-4 (au plus trois), chacune avec :
    l'entrée de la liste et son origine ; le défaut (au code, ligne citée) ; le critère d'acceptation ; le test écrit
    avant le code, qui rougit sans le correctif ; la mutation qui le prouve ; i18n (quatre locales), manuel, captures
    (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/epic-tva/epic-86/e869/`) et E2E si l'entrée
    touche un contrôle visible ; la ligne de notes de version. Section validée par une passe ciblée avant T2 (AC-4).

    *(Complétée le 2026-12-24, temps 1, sur la décision de l'orchestrateur du même jour — relevé
    `kesh-gate-logs/epic-tva/epic-86/releve-86-9.md`, § « Décision de l'orchestrateur ». La passe de validation ciblée
    de cette section n'a pas été jouée avant le code : le coordinateur a lancé le temps 1 sur la décision ; elle reste
    à jouer, sur cette section et sur le code du temps 1, avant le temps 2.)* *(Révisée le 2026-12-24 après la revue
    de code P1 du temps 1, M3, décision de l'orchestrateur — `releve-86-9.md`, § « Révision de la décision (AC-4) » :
    retenues **R-10, R-16a, R-12 avec R-20** ; R-9a sans objet. La revue P1 tient lieu, après coup, de la validation
    ciblée de cette section.)*

    **D-1 — R-10 : une vente au chiffre fixe 235 (ou à l'option, ou sans chiffre), valide en TDFN et sans activité,
    avertie dès la saisie.** Origine : revue d'intégration de 86-5a1, LOW-5 (`done/integ-5a1.md`) ; `bug` (comportement
    visible : formulaire bloqué sans alerte plus tôt), P3. Défaut, lignes lues au code : `valider_code` ne refuse une
    vente sans activité valide en TDFN que sans chiffre (`ActivityRequired`, `vat_codes.rs:320-326`) ; le formulaire
    en méthode simple déclare non servie une vente sans activité sans chiffre, à l'option ou aux diminutions
    (`vat_form.rs`, `contributions_de_ligne_simple`, bras `(None, None | Some(CHIFFRE_OPTION) |
    Some(CHIFFRE_DIMINUTIONS))` avant le correctif), bloquant (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`) ; la saisie
    (`kesh-db/src/repositories/vat_lines.rs`, `controler_tva_in_tx`) n'en disait rien. Critère : en TDFN ou au taux
    forfaitaire, une ligne `base` d'un code suisse que le formulaire ne comptera pas porte l'avertissement
    `VAT_LINE_NOT_SERVED_BY_METHOD` (`{ code, line, group, year }`) partout où une ligne codée se saisit ou se
    recode (relevé au Change Log, entrée de la remédiation P1) : la fonction de dépôt `controler_tva_in_tx` (saisie,
    *Attributs de ligne*, et tout ce qui écrit par `journal_entries::create_in_tx`), l'aperçu de l'assistant de TVA
    et les contrôles à blanc du recodage et de l'appariement ; retenu à l'audit (`vatWarnings`) ; **aucun refus** (une
    route existante qui refuserait changerait son contrat, E2) ; la création du code reste admise ; un seul
    prédicat pour la saisie et le formulaire (`vat_form::vente_non_servie_en_methode_simple`). Tests écrits avant le
    code : `kesh-core` `s86_9_*` (quatre ; trois rouges sur les bouchons, journal `e869/t1-core-rouge-garde.log`),
    `kesh-db` `forme_json_de_la_ligne_non_servie`, e2e
    `journal_line_vat_activity_e2e::une_vente_au_235_sans_activite_est_avertie_des_la_saisie_en_tdfn` (formulaire du
    semestre lu : il nomme `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`) ; après la revue P1 (M1),
    `journal_entries_vat_assistant_e2e::tdfn_un_code_au_235_sans_activite_est_averti_a_l_apercu` et
    `vat_recoding_e2e::apercu_tdfn_d_un_code_au_235_sans_activite_averti`. Mutations :
    retrait de l'appel dans `controler_tva_in_tx` (e2e rouge) ; prédicat sans `CHIFFRE_DIMINUTIONS` (core et e2e
    rouges, et le formulaire ne refuse plus le 235) ; retrait de l'appel à l'assistant (mutation D), aux contrôles à
    blanc du recodage (E). **Portée, bornée aux ventes** (revue P1, L2 ; C-9-18) : le prédicat ne voit que les
    ventes sans activité ; une correction autre que 415 cochée TDFN, et la contre-passation en année TDFN d'une ligne
    d'une année effective, restent bloquées au formulaire sans avertissement de saisie (entrée `à ouvrir`). **Temps 2** (fichiers de 86-5b : catalogues, `sitesTotal`,
    `docs/api-external.md`) : texte de l'avertissement dans les quatre locales et dans `VAT_ENTRY_WARNING_LABELS`
    (`vat-entry-warnings.ts`), ligne du guide d'API, phrase du manuel (`ecritures-comptables.tex`, paragraphe TDFN de
    `sec:code-tva-lignes`), capture et E2E ; d'ici là, l'écran affiche le code brut (comportement documenté d'un code
    inconnu, `vat-entry-warnings.ts:10`). Notes de version : ligne ci-dessous.

    **D-2 — R-16a : l'avertissement « taux net changé après un dépôt » se juge contre le taux déposé.** Origine : revue
    de code P1 de 86-5a2, T1-L5 (`86-5a2-review-p1t1.md`) ; `bug`, P3 (rang 2 de l'AC-3). Défaut, au code :
    `avertissement_apres_depot` (`kesh-api/src/routes/vat_activities.rs`) rendait l'avertissement dès que le taux
    changeait par rapport à la **valeur précédente** et qu'un décompte déposé comptait l'activité
    (`decompte_qui_compte_l_activite`, sans lire le taux déposé) : recréer le taux déposé après une suppression, ou
    revenir de 6,5 à 6,2 quand 6,2 a été déposé, avertissait. Critère : l'avertissement ne vise que le premier décompte
    déposé dont la ligne de l'activité porte un autre taux — `(méthode de l'instantané, taux de la ligne)` — que le
    nouveau (`kesh_core::accounting::vat_returns::decompte_depose_a_un_autre_taux`, ordre et filtre par activité partagés
    avec `decompte_qui_compte_l_activite`) ; le reste (aucun refus, décompte non recalculé, `204` du `DELETE`) ne change
    pas ; C-5a2-10 (quels décomptes comptent) n'est pas touché. Tests : `kesh-core`
    `le_decompte_depose_a_un_autre_taux` (taux déposé réécrit, recréé ; autre taux, autre méthode, suppression ; deux
    décomptes à deux taux ; ligne déposée sans taux) ; e2e : la dernière assertion de
    `vat_returns_tdfn_e2e::un_taux_net_change_apres_un_depot_avertit_sans_refuser` (recréation du taux déposé : plus
    d'avertissement). Mutation F : la route revenue à `decompte_qui_compte_l_activite` — rouge. Aucun contrôle visible
    neuf (un avertissement de moins). Notes de version : ligne ci-dessous.

    **R-9a — sans objet** (révision du 2026-12-24) : la borne « année servie » du correctif M1 est prouvée par
    `t7_quater` (`vat_write_off_e2e.rs:796-825`). Le test `t7_quinquies_annee_du_solde_en_tdfn_garde_sale_method_differs`,
    écrit au temps 1, reste comme témoin de l'avertissement `sale_method_differs` (que `t7_ter` ne lit pas), **hors
    plafond** ; ses mutants équivalents (`annee_servie` étendu à `ServiParTdfn`, seul ou avec `retire = repli_est_code` :
    en TDFN, `coder_le_repli` se replie déjà, ligne de TVA refusée au rang 5) sont déclarés ; la mutation qui le rougit
    retire l'avertissement à l'étape 0 (`diminutions_tva::etape_0`, `FormeDifferente`).

    **D-3 — R-12 avec R-20 : invariance de l'exportation rattachée.** Origine : revue d'intégration de 86-3b, LOW-1, et
    de 86-5a2, LOW-3 ; `technical-debt`, P3. Défaut : rien ne fixe que l'activité posée sur une ligne d'exportation
    (86-3b) laisse inchangés le formulaire, la concordance de la période, le fichier XML et le delta d'un rectificatif.
    Critère : `vat_returns_tdfn_e2e::une_exportation_rattachee_ne_change_ni_le_formulaire_ni_le_xml_ni_le_delta` —
    trois réponses identiques sans, avec puis sans l'activité ; 200 = 1300.00, 220 = 300.00, activité : base 1000.00,
    impôt 62.00 ; rectificatif de la période déposée avec l'activité, rouverte, l'activité retirée : tout delta nul
    (chiffres, 323, activités, et les totaux `taxDue`, `inputTax`, `payable`, revue P1 L4).
    Écrit hors de `vat_form_tdfn_e2e.rs` et de `vat_form_fixture.rs` (fichiers de 86-5b). Mutation : le
    formulaire qui lit l'activité de la ligne d'exportation (`BOX_UNRESOLVED` si elle est posée) — test rouge. Aucun contrôle visible. Notes de version : aucune.

### E. Compteurs et transverses

20. **Compteurs recomptés depuis la source** (jamais incrémentés), après la reprise des têtes des Epics 84 et 85
    (C-0-1) et toute fusion :
    - `ls crates/kesh-db/migrations/*.sql | wc -l` égale les **deux** sites du total de
      `docs/migrations-idempotence-audit.md` (`## Table d'audit (N migrations)` et la ligne `Total`) et
      `grep -c '^| .20' docs/migrations-idempotence-audit.md` (le `.` est le
      guillemet inverse d'ouverture de la colonne du nom de fichier) ; la somme des trois compteurs de partition (`yes`,
      `tracked-by-sqlx`, `no`) égale le total ; les lignes de `20261218000001_vat_activities.sql` et de
      `20261218000002_journal_line_vat_activity.sql` (86-3b) sont **dans** le tableau, à leur place chronologique, après les migrations des Epics 84, 85, 87, 88 présentes dans la branche (au relevé du 2026-12-17 : la dernière est
      `20261217000001_invoice_reverse_charge`, de l'Epic 85, après `20261214000001_vat_documents`) ;
    - les migrations de l'epic (86-1a, 86-3b) sont les dernières de la branche ou leur ordre a été tranché à
      l'intégration (C-0-2 : renommées avant toute application persistante si un autre epic a pris une date
      postérieure, P8) ;
    - le squash `crates/kesh-db/test-schema/0001_schema_squash.sql` contient `vat_activities`, `vat_net_rates`,
      `vat_codes.activity_id` et `journal_entry_lines.vat_activity_id` (86-3b), et la garde `test_schema_guard.rs` est verte (gate) ;
    - `crates/kesh-db/migrations.sha384` est à jour (garde de son test verte) ; les tables neuves sont à l'inventaire
      du `.keshbackup` (test d'inventaire de la sauvegarde vert, liste close des absences admises inchangée) et à la liste
      de `migrations_fresh_install.rs` ; `published_migrations_keep_their_checksums` est vert (P8 : aucune migration
      publiée n'a été modifiée) ;
    - `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` est celui que la garde recompte (5173 au relevé du
      2026-12-10, **5340 au relevé du 2026-12-17**, après l'Epic 85 et avant l'Epic 86 : valeurs de départ, jamais recopiées) ; la garde de parité des catalogues est verte ;
    - P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relu, chaque site résolu par version ou
      gardé (aucun site neuf depuis 86-1a et 86-3b sans garde) ; P7 : les deux migrations de l'epic (DDL seul, 86-1a et 86-3b) ne sont pas au registre
      `POST_RESTORE_BACKFILLS` et `every_data_backfill_migration_is_triaged` est vert.
    Chiffres et commandes au Change Log, avec leur périmètre.
21. **Aucune issue fermée par un commit** (deux bases : `<base-86>` = `4e93e7a1a`, la fusion qui a repris l'Epic 85,
    pour les AC-12, AC-21 et AC-22 — le travail de développement de l'Epic 86 ; `<base-prep>` = `75f6a73c5`, tête de
    `epic/tva-4-depots` d'où la branche est partie, jusqu'à `4e93e7a1a^1`, pour la préparation de l'epic : fiches,
    registres. Les commits de l'Epic 85 qui entrent par `4e93e7a1a^2` relèvent du contrôle de l'Epic 85) :
    `git log <base-86>..HEAD --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'` et
    `git log <base-prep>..4e93e7a1a^1 --format=%B | grep -niE '…'` (même motif) vides (seuls des `refs #N`) ; les
    `closes #N` éventuels (AC-5, issues retenues si elles existaient déjà sur GitHub) ne s'écrivent que dans la PR de
    l'epic.
22. **Aucun nom propre dans les fichiers versionnés de l'epic** : ni nom de personne ou d'entreprise, ni nom de
    logiciel concurrent, ni chemin absolu d'un poste de travail, ni nom d'IA ou de modèle, ni ligne
    `Co-Authored-By`. La liste de ces termes **ne s'écrit pas dans un fichier versionné** (elle se désignerait
    elle-même) : l'orchestrateur la tient hors dépôt (`kesh-gate-logs/epic-tva/epic-86/termes-interdits.txt`, un terme
    par ligne, chemins de poste et mentions d'attribution compris) et la commande se joue ainsi :
    `git diff <base-86>..HEAD | grep -E '^\+' | grep -nEf <fichier des termes>`, vide, puis
    `git log <base-86>..HEAD --format=%B | grep -nEf <fichier des termes>`, vide, et les mêmes deux commandes sur la
    préparation (`git diff <base-prep> 4e93e7a1a^1`, `git log <base-prep>..4e93e7a1a^1`) ; commande (sans le contenu du fichier) et
    résultat au Change Log. **Un message de commit déjà dans la branche ne se réécrit pas** (ni amend ni rebase) : une
    occurrence trouvée par le `git log` se déclare au Change Log par son SHA, et le terme est retiré du **message de
    squash de la PR de l'epic** (seul message qui entre dans `main`), relu avant la fusion ; ce `git log` n'est donc pas
    « vide » mais « vide hors des SHA déclarés ». Au relevé du 2026-12-17, `ea891a796` (validation PP4 de cette fiche)
    porte une ligne d'attribution.

## Tasks / Subtasks

- [x] **T0 — Étape 0** : lire au code les dépendances (§ Dépendances, D-1 à D-6), lignes citées au Change Log ;
  arrêt et « À reprendre de 86-x » si l'une manque ; trancher les points de format (AC-6) ; porter à la liste les
  points 2 et 3 du Contexte (AC-1) ; liste du mainteneur reçue ou non (AC-5).
- [x] **T1 — Choix des issues (AC-1 à AC-5)** par l'orchestrateur : liste triée, exclusions, rangs, au plus trois
  retenues, écrit au Change Log ; section D complétée (AC-19) ; **passe de validation ciblée** de la section D ;
  aucun code avant.
- [x] **T2 — Tests d'abord** pour chaque issue retenue (AC-19), mutations rouges puis rétablies.
- [x] **T3 — Correctifs** des issues retenues ; i18n, manuel, captures, E2E selon AC-19.
- [x] **T4 — Constantes de droit (AC-15)** : registre relu, tableau confirmé ligne à ligne, `grep` des seconds
  littéraux.
- [x] **T5 — Manuel (AC-7 à AC-11)** : relecture d'un tenant, paragraphe des limites, phrases « à confirmer »,
  les phrases du manuel d'administration de l'AC-11 (R235, R234, R060, `mise-a-jour-de-kesh.tex:86`) ; PDF généré, aplati, contrôlé, puis remis à son état commité.
- [x] **T6 — `docs/api-external.md` (AC-12)**.
- [ ] **T7 — Issues de limite (AC-13, AC-14, AC-14 bis)** : vérification ou ouverture par qui a l'accès ; numéros
  reportés au manuel, à `docs/api-external.md`, aux notes de version et aux fiches sorties concernées.
- [ ] **T8 — Fiches sorties (AC-16, AC-17)** : statut, renvois, section « Reprises transmises », notes de remise
  (trois notes hors dépôt, plus le complément de celle de l'Epic 85).
- [x] **T9 — Notes de version (AC-18)** dans le fichier d'epic.
- [x] **T10 — Compteurs et transverses (AC-20 à AC-22)**.
- [ ] **T11 — Gates de story** au dernier commit de code (§ Gates) ; puis **T12 — gates de fin d'epic**.

*(2026-12-25)* Restent ouvertes, avec leur raison au Change Log (« Clôture du temps 2 ») : T7, T8 (notes de remise à
déposer) et T11/T12.

## Tests prescrits

Les tests de la dette retenue sont écrits à T1 (section D). Ceux que la story exige dès maintenant sont des
**gardes existantes** dont l'état vert se constate au gate, et que la relecture ne doit pas affaiblir :

| Garde | Fichier | Ce qu'elle tient |
|---|---|---|
| registre des constantes de droit (valeurs, noms `pub const {nom}:`, balayage « à confirmer ») | `crates/kesh-vat/src/droit.rs` (`mod tests`, 86-1a, 86-5a1) | AC-15 |
| registre de `kesh-core` et égalité des valeurs dérivées | `crates/kesh-core/src/accounting/vat_settings_tests.rs` | AC-15 (b) |
| `test_schema_guard` | `crates/kesh-db/tests/test_schema_guard.rs` | AC-20 (squash) |
| triage des backfills, fenêtre d'import | `crates/kesh-db/src/post_restore.rs` (tests) | AC-20 (P7) |
| parité des catalogues, `sitesTotal` | `frontend/src/lib/shared/i18n-keys.test.ts` | AC-6 (c), AC-20 |
| textes cohérents (dont G19, URL de version) | `crates/kesh-api/tests/textes_coherents.rs` | AC-7, AC-12 (aucune régression des gardes de texte) |

Si la relecture du manuel ou de l'API corrige un texte qu'une garde de texte lit, la garde reste verte **sans**
affaiblissement de son assertion ; un changement d'assertion se motive au Change Log.

## Gates

**De la story** (au dernier commit de code, `CLAUDE.md` § *Test Locally First*) : `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, **nextest complète** (base remise à zéro avant), gate
frontend (`npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`), E2E partiel des specs
touchées par la dette retenue (aucune si aucune issue retenue ne touche l'écran). Une story qui ne touche que la
documentation, au cas où aucune issue ne serait retenue, garde ce gate parce qu'elle précède la fin d'epic.

**De fin d'epic** (après cette story, sur la tête de la branche de l'epic, avant la PR) — prescrits ici, joués à T12 :
1. **`scripts/gate-ci.sh <base>`** (la base que le script demande, `docs/ci.md`, non `<base-86>`) : la commande de la CI en environnement fermé (`cargo test` un processus par
   binaire, `-j1 --test-threads=1`), chiffres déclarés tels qu'ils ont tourné ;
2. **E2E complet** (`npm run test:e2e`, montage de `CLAUDE.md`), jugé fichier par fichier contre la liste des échecs
   attendus de `docs/testing.md` § « Les échecs attendus » ;
3. **Recette de montée depuis la dernière image publiée** (`scripts/recette-montee.sh --image <dernière image publiée>
   …`, `docs/testing.md`) : les migrations de l'epic s'appliquent ; la sauvegarde `backup/pre-upgrade/` est écrite
   **avant** la migration ; les écarts d'empreinte **propres à l'epic** se limitent aux tables neuves
   (`vat_activities`, `vat_net_rates`), à `vat_codes` (colonne `activity_id`, toutes à `NULL`), à `journal_entry_lines` (colonne `vat_activity_id`, toutes à `NULL`, 86-3b) et à
   `_sqlx_migrations` ; **les autres écarts sont ceux des migrations de la branche que l'image de départ ne porte
   pas** — au relevé du 2026-12-17, la dernière image publiée (v0.26.1, correctif sans migration, tag `v0.26.1` ; à relire
   à T12 : `git tag --sort=-v:refname | head -1`) ne porte aucune des **huit** migrations de la branche déjà
   présentes avant celle de l'epic — `20261203000001`, `20261203000003`, `20261204000001`, `20261205000002`,
   `20261210000001_account_freezes`, `20261211000001` (Epics 81 à 84 et 88) et `20261214000001_vat_documents`,
   `20261217000001_invoice_reverse_charge` (Epic 85) —, recomptées par
   `git diff --name-status <dernier tag>..HEAD -- crates/kesh-db/migrations` : le journal liste les migrations appliquées, et chaque
   écart d'empreinte est rattaché à l'une d'elles, aucun n'est « inexpliqué » ; `kesh_version_min_required`
   inchangé **par les migrations de l'epic** (la valeur lue après la montée égale celle que fixent, le cas échéant,
   les migrations antérieures de la branche) ; le binaire précédent refuse de démarrer sur la base migrée (migration inconnue, § *Migration breaking
   policy*) ; retour par le dump et import du `.keshbackup` de la version précédente à empreintes identiques ; un
   `.keshbackup` de la version de l'epic portant des activités et des taux nets se réimporte dans une installation
   neuve de la même version à empreintes identiques. Journal sous `kesh-gate-logs/epic-tva/epic-86/` ;
4. **revue du code d'intégration** des fusions (Epics 84, 85 repris par la branche) avant la PR (`CLAUDE.md`
   § *Fusions et fichiers communs*), interactions sans conflit de texte comprises.

**Revue** : la story passe la boucle de la § *Review Iteration Rule* (revue de code, puis passe ciblée sur la dernière
remédiation tant que celle-ci touche du code ; une passe qui ne rend aucun finding au-dessus de LOW clôt). Son prompt
**nomme le manuel** (`.tex` *et* PDF aplati, AC-10) et l'inventaire de l'AC-7, `docs/api-external.md` et l'inventaire
de l'AC-12 parmi ses axes, et exige la liste des axes exercés et non exercés ; il interdit les commandes qui écrivent.

Aucun de ces gates ne se déclare vert sans avoir tourné ; un gate non joué s'écrit « non joué » avec sa raison.

## Dev Notes

### Relevé de la reprise de l'Epic 85 (2026-12-17, `epic/tva-6-tdfn`, fusion `4e93e7a1a`) — remplace les chiffres ci-dessous

Migrations : **109** fichiers, dernière `20261217000001_invoice_reverse_charge.sql` ; `docs/migrations-idempotence-audit.md` :
« Table d'audit (109 migrations) », 109 lignes de tableau. `sitesTotal: 5340` (`i18n-keys.test.ts:1718`). Dernier tag
publié `v0.26.1` (sans migration). `kesh-vat` : `amount.rs`, `checks.rs`, `date.rs`, `lib.rs`, `model.rs`, `tax.rs`,
`uid.rs`, `xml.rs` (pas de `droit.rs` : 86-1a). Manuel : `sec:parametres-tva` `rapports-comptables.tex:495`,
`sec:decompte-tva` `:522`, `sec:depot-tva` `:602`, `sec:codes-tva` `:730`, `sec:selecteur-code-tva` `:810` ;
`ecritures-comptables.tex` `sec:code-tva-lignes` `:111`, `sec:recodage-tva` `:502` ; `facturation.tex`
`sec:code-tva-ligne` `:218` ; `factures-fournisseurs-et-paiements.tex` `sec:code-tva-facture-fournisseur` `:171`.
`docs/api-external.md` : 3702 lignes, « Pas de spécification OpenAPI » à `:3470`, encadrés des opérations fermées aux
clés `:80` à `:102`. Les numéros de ligne cités ailleurs dans cette fiche valent à leur date.

### État lu à la rédaction (2026-12-10, `epic/tva-6-tdfn`, tête `f119fb46b` ; aucun code de l'epic écrit) — historique

- Migrations : 107 fichiers, dernière `20261211000001_vat_returns.sql` ; `docs/migrations-idempotence-audit.md` :
  « Table d'audit (107 migrations) », ligne `Total` à 107. La migration de l'epic (`20261218000001`) et celles des
  Epics 85 (`20261214000001`), « Comptabiliser et payer » (`20261215000001`) et 87 (`20261216000001`) n'y sont pas
  encore.
- `sitesTotal: 5173` (`frontend/src/lib/shared/i18n-keys.test.ts:1666`).
- Manuel : chapitre TVA dans `rapports-comptables.tex` (`sec:parametres-tva` `:494`, `sec:decompte-tva` `:521`,
  `sec:depot-tva` `:597`, `sec:codes-tva` `:701`, `sec:selecteur-code-tva` `:775`) ; saisie dans
  `ecritures-comptables.tex` (`sec:code-tva-lignes` `:111`, `sec:recodage-tva` `:494`) ; administration :
  phrases du manuel d'administration périmées (voir AC-11).
- `docs/api-external.md` : mentions existantes de la TDFN (Epics 81 à 83) aux lignes `:534`, `:542`, `:619`, `:645`,
  `:1162` ; aucune section des activités (posée par 86-1b).
- `crates/kesh-vat/src/droit.rs` : absent (posé par 86-1a) ; constantes de la TDFN encore dans
  `crates/kesh-core/src/accounting/vat_settings.rs:203-305`.
- `sprint-status.yaml` : `86-9-solde: backlog` (`:1675`).
- Fiches sorties : `86-6` `Status: moved` (P1 faite, P2 non faite), `86-7` et `86-8` `Status: moved` (aucune passe) ;
  aucune n'a de section « Reprises transmises ».

### Ce qui doit être préservé

- Le contrat de l'API tel que les stories l'ont livré : la relecture corrige la **documentation**, jamais le code
  pour coller à la documentation sans le dire ; un écart où c'est le code qui est faux entre à la liste de l'AC-1
  (bug, avec sa priorité) ou, s'il est dans le périmètre d'une story et trivial, se corrige ici hors plafond avec
  test (ligne au Change Log, passe ciblée).
- Les valeurs des constantes de droit (aucune modifiée par cette story, Q-9-3).
- Les PDF des manuels commités (non régénérés dans la branche).
- Les fiches sorties : seuls leur statut, une section ajoutée et la correction de renvois cassés ; ni leurs AC ni
  leurs choix.

### Pas de dérogation à la règle de splitting

Modules touchés hors dette retenue : documentation (`docs/manual/fr/`, `docs/api-external.md`), artefacts
(`_bmad-output/`). Avec la dette retenue, au plus trois issues filtrées par E1 et E4 (modules de l'epic, deux modules
métier au plus chacune) : le total reste sous cinq modules dans le cas attendu. Si l'AC-4 retenait un ensemble qui
porte la story au-delà, le signal se déclare (C-0-18) et la section D se développe dans un second temps avec sa
propre revue de code complète.

### Project Structure Notes

- Aucune migration, aucun fichier sous `crates/kesh-db/migrations/` ; aucun PDF commité ; aucun `CHANGELOG.md`.
- Fichiers hors dépôt : `kesh-gate-logs/epic-tva/epic-86/issues-a-ouvrir.md` (liste, orchestrateur),
  `kesh-gate-logs/epic-tva/a-reprendre-<epic>.md` (remises), `kesh-gate-logs/epic-tva/epic-86/e869/` (captures et
  journaux).

### References

- Conception : § 0 (signaler, jamais bloquer), § 1.4, § 2.3, § 12 « TVA-6 » ; `droit-tva.md` § 11 (points à
  confirmer), § 11.5, § 11.7.
- Registre : C-0-1, C-0-2, C-0-6, C-0-7, C-0-10, C-0-11, C-0-13, C-0-16 à C-0-27 ; C-1-13, C-2-18, Q-2-6, C-6-7.
- `CLAUDE.md` : § *Priorités des défauts* (story de solde, « on trace toujours », étiquette `bug`), § *Issue Tracking
  Rule* (mots-clés de fermeture), § *Review Iteration Rule* (le prompt nomme le manuel ; PDF aplati ; recompte),
  § *Migration breaking policy* (P5 à P8), § *Test Locally First*, § *Travailler à plusieurs développeurs* (fichiers
  communs, revue du code d'intégration).
- Modèle : `84-7-solde.md` (Epic 84).

## Dépendances (à recontrôler à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 86-1a à 86-5b (86-3b comprise) | Les dix stories `done`, fusionnées dans `epic/tva-6-tdfn` ; chacune a écrit ses « Notes de version » et son manuel (`.tex`) ; les LOW hors périmètre de leurs revues sont dans la liste de l'AC-1. Si l'une manque : arrêt, l'orchestrateur décide. |
| **D-2** | 86-1a | `kesh_vat::droit` et `CONSTANTES_A_CONFIRMER` (AC-6 de 86-1a), lecture par `kesh-core` sans second littéral (AC-7 de 86-1a) ; migration, squash, `sha384`, ligne d'audit. |
| **D-3** | 86-1b | Issue de limite du taux annuel ouverte (tâche 9) et son numéro ; section des activités de `docs/api-external.md`. |
| **D-4** | 86-5a1, 86-5a2 | Constante `DIMINUTIONS_SIMPLE_AU_235` au registre ; `CHIFFRES_FORMULAIRE_SIMPLE` et `CHIFFRE_PAR_ACTIVITE` (323) confirmées, hors du registre (recherche du 17.12, 86-5a1 AC-1) ; 86-5a2 AC-15 (phrase R235 du manuel d'administration, citée à `:57` par la fiche, `:134` au relevé du 2026-12-17) faite ou non (AC-11 s'adapte). |
| **D-5** | Epic 85 ; release des Epics 81 à 83 | **Présents dans la branche depuis la reprise `4e93e7a1a`** (relevé du 2026-12-17, à relire à T0) : `kesh_core::accounting::vat_lines::format_vat_rate` (`vat_lines_documents.rs:239`, 85-4a), `kesh_core::accounting::vat::taux_court` (`vat.rs:26`) et `formatSwissRate` (`frontend/src/lib/shared/utils/amount-format.ts:76`, posée par `a7f177a2f`). `format_rate` et `formatVatRate` n'existent plus (AC-6). Une absence à T0 est un arrêt (l'orchestrateur décide), non plus un cas à contourner. |
| **D-6** | Epics 84, 85 (têtes reprises, C-0-1) | Migrations des autres epics présentes ou non : les compteurs de l'AC-20 se recomptent sur l'état réel de la branche (au relevé du 2026-12-17 : 109 migrations, dernière `20261217000001_invoice_reverse_charge`, Epic 85 compris ; Epics 84 (reste), 87, 88 (reste) et « Comptabiliser et payer » non repris). |

## Notes de version

- **Documentation** — Le manuel dit en un seul endroit ce que Kesh ne fait pas encore en TDFN (taux net annuel,
  taux forfaitaire non servi, collectivités publiques et fondations, écritures de transition et stocks, écriture de
  décompte, contre-prestations reçues, activité des exportations facturées à rattacher à la main), avec les issues qui les suivent.
- **TDFN et taux forfaitaire : une ligne que le décompte ne comptera pas est signalée dès la saisie** (D-1, R-10) — une
  vente sans activité au chiffre 235, à l'option 205 ou sans chiffre, dans une année en TDFN ou au taux forfaitaire,
  reçoit l'avertissement `VAT_LINE_NOT_SERVED_BY_METHOD` à l'enregistrement de l'écriture, aux *Attributs de ligne*, à
  l'aperçu de l'assistant de TVA et à l'aperçu du recodage ; l'écriture s'enregistre (aucun refus) ; le formulaire de la
  période continue de la bloquer. **API** (ajout) : un code d'avertissement neuf dans `warnings` des `POST`,
  `PUT /journal-entries`, `PATCH …/line-attributes`, `POST /journal-entries/vat-assistant`, de l'acceptation d'une
  transaction en réconciliation et des acceptations des prestataires (même fonction de saisie), et dans `check` de
  `GET /vat-recoding/lines` et de l'aperçu des paires.
- **TDFN et taux forfaitaire : la ligne que le décompte ne compte pas dit pourquoi, et quoi faire** (temps 2, premier
  point, C-9-19 et C-9-20 provisoires) — le message dit la raison, puis le geste que Kesh permet sur l'écriture : une
  écriture saisie se modifie, une facture repasse en brouillon, se corrige et se revalide. Quand aucun geste n'existe
  (contre-passation, facture réglée ou envoyée, exercice clos…), la période n'est plus enfermée : elle se dépose sur une
  **confirmation**, après la liste des lignes, tracée à l'audit et gardée avec le décompte. **Kesh ne conseille plus de
  retirer le code TVA d'une vente**, ni « Aucune » pour une vente au rapprochement.
  **API** (ajout) : `reason`, `variant`, `origin`, `remedy`, `entryId`, `entryNumber`, `amount` et `confirmationRequired`
  sur `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` ; `method`, `reason` et `variant` sur `VAT_LINE_NOT_SERVED_BY_METHOD` ;
  `acknowledgeLinesNotCounted` au dépôt et `409 VAT_RETURN_LINES_NOT_COUNTED` ; `turnoverGap` par ligne et ses deux
  totaux, `obstacles` (ce qui empêche de corriger), `linesNotCounted` dans l'instantané déposé ; l'export XML d'une
  période qui contient de telles lignes rend le même `409` sans la même confirmation.
- **Taux net changé après un dépôt** (D-2, R-16a) — l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` se juge
  contre le taux **déposé** : revenir au taux d'un décompte déposé, ou le recréer après une suppression, n'avertit plus.
- **L'option en TDFN ou au taux forfaitaire est refusée aussi en contre-prestations reçues** — une facture dont une ligne
  porte un code de vente à option (chiffre 205) n'y est plus validée ; auparavant, le refus ne valait qu'en
  contre-prestations convenues. Le manuel dit la base légale (art. 77 al. 3 et 97 al. 3 OTVA) et la limite du refus.
  ⚠️ **Changement de contrat de l'API** : `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `reason: "option_not_allowed"`, à la
  validation d'une facture d'une telle année.
- **Documentation** — fiche technique, brochure et chapitre d'accueil du manuel : la TDFN, les factures codées, le dépôt
  et la concordance annuelle ne sont plus annoncés « à venir » (R-18).

## Choix autonomes et questions produit

### Choix

- **C-9-1** — Le contenu « dette » se choisit **à la fin du développement** par une règle écrite (exclusions E1 à E5,
  ordre en cinq clés), appliquée et tracée par l'orchestrateur avant tout code, et validée par une passe ciblée de la
  section D. Motif : la fiche ne peut pas connaître la dette d'aujourd'hui ; une règle écrite rend le choix
  contestable. Alternative : laisser le choix libre à l'orchestrateur (non vérifiable). Réversible.
- **C-9-2** — Liste source unique hors dépôt (`issues-a-ouvrir.md`, patron de l'Epic 84), et non dans le dépôt :
  `CLAUDE.md` § *Issue Tracking Rule* interdit une liste de défauts versionnée en parallèle de GitHub ; la liste est
  une file d'attente de création, non un suivi. Alternative : ouvrir chaque point au fil de l'eau (pas d'accès GitHub
  pendant le développement en autonomie).
- **C-9-3** — Le plafond n'est pas un objectif : moins de trois retenues si moins de trois passent les exclusions.
- **C-9-4** — Les limites de l'epic s'écrivent **en un seul paragraphe** du chapitre TVA, que le manuel
  d'administration cite (AC-8, AC-11), plutôt que dispersées dans les fiches qui les ont posées. Motif : une seule
  voix ; les sorties de 86-6, 86-7 et 86-8 ont laissé les limites qu'elles devaient écrire sans propriétaire.
- **C-9-5** — Les PDF se génèrent pour le contrôle et ne se commitent pas (règle des fichiers communs) : contrôle
  aplati, puis remise à l'état commité.
- **C-9-6** — Les points de format hors de l'epic (formateurs de l'Epic 85, catalogues antérieurs ; `format_rate` n'existe plus au relevé du 2026-12-17) sont transmis ou
  listés (E1) et ne consomment pas le plafond ; un défaut de format dans une clé de l'Epic 86 se corrige ici, hors
  plafond (défaut de l'epic lui-même).
- **C-9-7** — Sans liste du mainteneur avant T0, aucune issue « peu coûteuse » n'est prise ; elles ne comptent pas
  dans le plafond si elles arrivent (fichier d'epic).
- **C-9-8** — La remise des fiches sorties passe par une section dans la fiche (versionnée sur la branche) et une note
  hors dépôt pour l'orchestrateur receveur, sans écrire dans les branches des autres epics (on ne touche pas aux
  branches d'un autre).
- **C-9-9** — **Aucune figure neuve au manuel** dans cette story : les captures de la dette retenue vont aux journaux
  (`kesh-gate-logs/`), comme celles des stories de l'epic (C-2-11 de 86-2, qui réservait la possibilité d'une
  figure « à 86-9 si le mainteneur la veut » ; 86-3 de même). Alternative : une figure PNG de l'écran des activités
  ou du formulaire TDFN sous `docs/manual/fr/screenshots/` — non prise sans demande du mainteneur. Réversible : oui.
- **C-9-10** — **Les inventaires se font par recherche close, non par liste** (AC-7 : phrases de la TDFN du manuel ;
  AC-12 : codes, routes et champs du guide d'API ; AC-9 : phrases « à confirmer ») : motif, `CLAUDE.md` § *Inventorier
  les sites non résolus* — une énumération de formes laisse passer la forme imprévue (`plan-comptable.tex:434`,
  `VAT_ACTIVITY_NOT_FOUND`). Alternative : les listes nommées de la fiche d'origine (ouvertes). Réversible : oui.
- **C-9-11** — **Un P1 de dette n'attend pas le solde** (AC-3) : engagement 2 de la § *Priorités des défauts* ; il se
  corrige dans la story qui le porte, ou, arrivé ici, passe avant les autres entrées, et son exclusion se nomme.
  Alternative : le laisser au même ordre que les autres (la règle d'ordre le placerait déjà en tête, mais sans
  l'obligation de nommer l'exclusion). Réversible : oui.
- **C-9-12** — **Au manuel, le taux s'écrit `8,1~\%`** (virgule, espace liante de LaTeX) : C-0-27 fixe la chaîne
  que rend le formateur (« espace ordinaire, pas d'insécable » à l'écran, au PDF et dans les messages, où une
  insécable posait des problèmes d'encodage, point 27 de `a-reprendre-epic-85.md`) ; le source LaTeX n'est pas rendu par ce formateur, et le
  commit qui applique la décision du mainteneur (`a7f177a2f`) a gardé `8,1~\%` au manuel. Motif : ne pas récrire
  les taux existants du manuel ni laisser un « % » seul en début de ligne. Alternative : espace ordinaire au `.tex`
  (`8,1 \%`, coupure de ligne possible avant « % »), non prise sans décision du mainteneur. Réversible : oui.
- **C-9-13** (temps 1, D-1) — **R-10 : avertir à la saisie, non à la création du code.** Contexte : « avertir plus tôt,
  jamais refuser » (décision de l'orchestrateur). Option retenue : un avertissement de saisie neuf,
  `VAT_LINE_NOT_SERVED_BY_METHOD`, levé par la fonction de dépôt commune à la saisie et au geste *Attributs de ligne*
  (`controler_tva_in_tx`), sur le prédicat que le formulaire emploie désormais lui aussi. Alternatives : (a) un refus
  à la création du code ou à la saisie — changement de contrat d'une route existante (E2), écarté ; (b) un
  avertissement à la création du code — la réponse de `POST /vat-codes` ne porte pas de `warnings`, et l'écran qui
  l'afficherait est le dialogue de l'Epic 81 (E1). *(Corrigé après la revue P1, L1 : la version du temps 1 disait que
  les lignes des documents ne passent pas par cette fonction ; elles y passent — `journal_entries::create_in_tx` →
  `vat_lines::controler_lignes` → `controler_tva_in_tx`. La facture relaie tous ses avertissements, l'avoir et le
  solde seulement ceux du taux net (`est_de_taux_net`) ; la ligne n'y est pas produisible aujourd'hui :
  `code_de_vente_admis` exclut le 235, 86-4c refuse la vente imposable sans activité et l'option, et les diminutions
  des documents réemploient les bases de la vente ou s'écrivent sans code.)* Périmètre : TDFN **et** taux forfaitaire (`impot_au_decompte`), comme
  les avertissements de taux net ; codes suisses seuls ; lignes `base` seules (une ligne de TVA est déjà refusée au
  rang 5). Réversible : oui (un avertissement se retire sans migration).
- **C-9-14** (temps 1, D-1) — **Le texte de l'avertissement, le guide d'API et le manuel au temps 2.** Les catalogues
  des quatre locales, `sitesTotal` (`i18n-keys.test.ts`) et `docs/api-external.md` sont modifiés par 86-5b, encore en
  revue (consigne du coordinateur : aucun fichier de 86-5b au temps 1) ; l'entrée de `VAT_ENTRY_WARNING_LABELS` exige sa
  clé de catalogue (garde i18n). Le serveur du temps 1 rend le code ; l'écran l'affiche brut jusqu'au temps 2. La phrase
  du manuel (`ecritures-comptables.tex`) attend le texte de l'écran, qu'elle cite. Réversible : oui.
- **C-9-15** (temps 1, D-3) — **Le test d'invariance va dans `vat_returns_tdfn_e2e.rs`** (dépôts TDFN, 86-5a2), qui a
  déjà le montage `common::tdfn`, le dépôt, la réouverture et le rectificatif : aucun binaire de test neuf ; hors des
  fichiers de 86-5b (consigne). Le geste est *Attributs de ligne* (les identifiants de lignes ne changent pas, la
  concordance se compare à l'octet). Réversible : oui.
- **C-9-17** (remédiation P1, M1) — **les aperçus avertissent comme la saisie** : l'assistant de TVA
  (`routes/journal_entries.rs`) et les contrôles à blanc du recodage et de l'appariement (`vat_recoding.rs`,
  `CodesLus::avec_lignes_non_servies`) appellent la même fonction pure que `controler_tva_in_tx`. La table des codes à
  activité y devient un ensemble (`&HashSet<i64>` : seule l'appartenance est lue). L'appariement ne pose que des paires
  avec une ligne de TVA, refusée en TDFN au rang 5 (un refus ne rend aucun avertissement) : l'avertissement y est câblé par cohérence, inatteignable aujourd'hui,
  sans test propre. Réversible : oui.
- **C-9-18** (remédiation P1, L2) — **le texte suit le code, borné aux ventes.** Étendre le prédicat aux corrections
  (seule la 415 compte en méthode simple) et à la contre-passation (qui saute le contrôle à dessein, C-4-10) sort de
  R-10 (une vente au 235) et toucherait la règle de la contre-passation : entrée `à ouvrir`. Réversible : oui.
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
- **C-9-20** (temps 2, revue P1 du point bloquant : H1, M1) — **Le geste suit l'écriture, et une ligne sans geste se
  confirme au dépôt. PROVISOIRE, à confirmer par le décideur TVA.** Remplace la colonne « Geste proposé » de C-9-19, dont
  plusieurs gestes étaient refusés avec les codes du jeu suisse (`line-attributes` refuse une écriture dont une autre ligne
  garde un code que la méthode n'admet pas). Geste servi dans `remedy` : `edit_entry`, `unvalidate_invoice`,
  `unvalidate_supplier_invoice`, `none`. Les trois premiers gardent le refus ; **seul `none` se confirme**
  (`acknowledgeLinesNotCounted`, audit, décompte déposé). Le serveur ne sert un « repasser en brouillon » que si la
  facture le permet (ni réglée, ni créditée, ni rappelée, ni envoyée, ni rapprochée, ni dans un ordre de paiement
  ouvert) : c'est pourquoi une facture qui le permet n'est pas confirmable. Le verrou de période, le gel et le lettrage,
  qui se lèvent, ne changent pas le geste. Aucun geste neuf à `line-attributes`. **Limites** : la comparaison du brouillon
  périmé ne porte pas sur les avertissements, le dépôt lit ceux de l'instantané ; le fichier XML d'un brouillon se
  télécharge avant la confirmation, que seul le dépôt exige. Réversible : oui.
  *(Annoté le 2026-12-25, revue Pt2p2, décisions provisoires de l'orchestrateur.)* (a) Une correction de l'impôt
  préalable non comptée est **toujours** `none`, sans chiffre conseillé : la ligne `correction_not_counted` de la table
  C-9-19 (« un code de correction au 415 ») ne vaut plus ; celle du passage à la méthode simple se déclare dans la
  dernière période en méthode effective (art. 79 al. 3 OTVA). (b) `obstacles` nomme ce qui empêche ou retient la
  correction, verrou et gel compris ; l'écran ne donne le chemin que pour une facture client retenue par son seul
  règlement, ce que deux tests mènent jusqu'au dépôt. (c) `turnoverGap` et ses deux sommes chiffrent le chiffre
  d'affaires omis, sans compensation. (d) Le fichier XML d'une **période** exige la même confirmation que le dépôt ;
  celui d'un **brouillon** reste libre (limite gardée).
- **C-9-16** (temps 1, R-18) — **Propagation du symptôme « TDFN à venir »** hors des trois phrases nommées : couverture de
  la brochure (`marketing-brochure.tex:90-91`) et jumelles anglaises (`docs/manual/en/datasheet.tex`,
  `marketing-brochure.tex`), corrigées ici. Laissés : `website/index.html:185` (même phrase ; le site se publie dès la
  fusion dans `main`, avant l'image : à corriger à la release), `presentation-de-kesh.tex:42` (AC-11, temps 2),
  `annexes.tex:185` et les autres occurrences du manuel (inventaire de l'AC-7, temps 2). Réversible : oui.

### Questions produit

- **Q-9-1** — L'écran des codes TVA en panneau (règle du 10.12) doit-il être pris par le solde ? *Tranchée par la
  règle* : il entre à la liste et suit l'ordre de l'AC-3 ; c'est une refonte d'un écran de l'Epic 81 (onze champs avec *Activité*),
  probablement exclue par E4 et alors ouverte en issue (`enhancement`, P3). Suivi : à l'AC-4.
- **Q-9-2** — L'issue des collectivités publiques et des fondations, prévue par ex-86-6, s'ouvre-t-elle dès l'Epic 86 ?
  *Tranchée* : oui, puisque le manuel de l'Epic 86 nomme la limite (« on trace toujours ») ; ex-86-6 reçoit son
  numéro et ne la rouvre pas.
- **Q-9-3** — Si le mainteneur confirme une constante de droit avant le solde, la story la met-elle à jour ?
  *Tranchée* : non — une valeur de droit change par une story qui en mesure l'effet (formulaire, avertissements,
  manuel) ; le solde l'inscrit à la liste. Suivi : selon la réponse du mainteneur.
- **Q-9-4** — Les limites écrites au manuel sans issue ni epic receveur déclaré (taux forfaitaire non servi, transitions
  de méthode et stocks, activité des lignes d'exportation des documents, 86-3b) appellent-elles une issue maintenant ? *Tranchée* : oui (AC-14 bis) — « on trace toujours »
  vaut pour un point qu'on décide de ne pas traiter, et une fiche `moved` n'est pas un suivi qui se retrouve à la
  recherche des issues ; la version d'origine de cette fiche répondait « non » pour les stocks, au motif que la fiche
  ex-86-8 les porte, et laissait aussi sans issue le taux forfaitaire (*validation P1*). Les limites tenues par un epic
  existant et son issue (écriture de décompte, #397) n'en reçoivent pas de neuve.

## Dev Agent Record

### Agent Model Used

### Debug Log References

Journaux du temps 1 (hors dépôt) : `kesh-gate-logs/epic-tva/epic-86/e869/` — `t1-core-rouge-garde`, `t1-cible`, `mut-A`,
`mut-B`, `mut-C`, `clippy`, `clippy2`, `t1-final`, `t1-final-cible`.

### Completion Notes List

**Temps 1 (2026-12-24)** — gates réellement joués :
- rouge d'abord : trois des quatre tests `s86_9_*` rouges sur les bouchons (le quatrième, négatif, y passe) ; les tests
  e2e n'ont pas été vus rouges avant le code, mais sous mutation ;
- mutations A, B, C (109 tests chacune) : 2, 4 et 1 rouges, chacun attendu ; mutants équivalents déclarés en D-2 ;
- `cargo fmt --check` et `clippy --workspace --all-targets -D warnings` verts ;
- nextest **complète** (dépôt `kesh-db` touché) : 10119 exécutés, 10118 passés, **1 échec**, 40 ignorés —
  `journal_entries_vat_e2e::en_tdfn_la_ligne_de_tva_est_refusee`, dû à la story : son montage pose par SQL une vente
  valide en TDFN sans activité et attendait l'absence de tout avertissement ; l'assertion attend désormais exactement
  `VAT_LINE_NOT_SERVED_BY_METHOD` (toujours aucun `VAT_AMOUNT_DEVIATION`) ;
- après ce correctif de test, clippy vert et nextest **ciblée** des cinq binaires de test touchés ou concernés
  (`textes_coherents` compris) : 125 tests run: 125 passed. La complète n'a pas été rejouée (aucun code de production
  changé depuis).
- Non joués : gate frontend et E2E (aucun fichier du frontend changé), PDF des manuels (temps 2).

**Remédiation de la revue P1 (2026-12-24)** — gates réellement joués, au commit de code `98a571658` : fmt et clippy
(workspace) verts ; nextest **complète** : 10124 tests run: 10124 passed (12 slow), 40 skipped (`textes_coherents` compris). Mutations, chacune rouge sur le
seul test visé : D (assistant), E (aperçu du recodage), F (taux déposé) ; sans l'appel de `controler_tva_in_tx`, les
deux tests du rapprochement et de PayPal rougissent. Ces tests ont été vus rouges par mutation, non avant le code. Non
joués : front et E2E (aucun fichier du frontend changé).

### File List

Temps 1 : `crates/kesh-core/src/accounting/vat_form.rs`, `vat_lines.rs`, `vat_lines_tests.rs` ;
`crates/kesh-db/src/repositories/vat_lines.rs` ; `crates/kesh-api/tests/journal_entries_vat_e2e.rs`,
`journal_line_vat_activity_e2e.rs`, `vat_returns_tdfn_e2e.rs`, `vat_write_off_e2e.rs` ; `docs/manual/fr/datasheet.tex`,
`marketing-brochure.tex`, `chapitres/utilisateur/bienvenue-dans-kesh.tex` ; `docs/manual/en/datasheet.tex`,
`marketing-brochure.tex` ; fiches 86-1b, 86-3b, 86-9 et fichier d'epic.

Remédiation P1, en plus : `crates/kesh-core/src/accounting/vat_returns.rs`, `vat_returns_tests.rs` ;
`crates/kesh-db/src/repositories/vat_recoding.rs` ; `crates/kesh-api/src/routes/journal_entries.rs`,
`vat_activities.rs` ; `crates/kesh-api/tests/contrepartie_tva_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`,
`vat_recoding_e2e.rs`.

Temps 2, reste : `crates/kesh-core/src/accounting/vat_settlement.rs` (commentaires) ; `docs/api-external.md` ; manuel
français, `chapitres/utilisateur/` (`rapports-comptables.tex`, `factures-fournisseurs-et-paiements.tex`, `annexes.tex`)
et `chapitres/administration/` (`presentation-de-kesh.tex`, `conformite-legale-suisse.tex`, `mise-a-jour-de-kesh.tex`,
`securite.tex`, `sauvegarde-et-restauration.tex`) ; `frontend/tests/e2e/vat-lines-not-counted.spec.ts` (neuf),
`helpers/vat-form-fixtures.ts` ; fiches 86-6, 86-7, 86-8, 86-9 et fichier d'epic.

Temps 2, remédiation Pt2p2 : `crates/kesh-api/src/errors.rs` ; `crates/kesh-api/src/routes/vat_periods.rs` ;
`crates/kesh-api/src/routes/vat_returns.rs` ; `crates/kesh-api/src/services/depots_tva.rs` ;
`crates/kesh-api/src/services/rapports.rs` ; `crates/kesh-api/src/services/vat_xml.rs` ;
`crates/kesh-api/tests/lignes_non_servies_e2e.rs` ; `crates/kesh-api/tests/services_motif.rs` ;
`crates/kesh-core/src/accounting/vat_annual.rs` ; `crates/kesh-core/src/accounting/vat_form.rs` ;
`crates/kesh-core/src/accounting/vat_form_simple_tests.rs` ; `crates/kesh-core/src/accounting/vat_returns.rs` ;
`crates/kesh-core/src/accounting/vat_returns_tests.rs` ; `crates/kesh-db/src/repositories/journal_entries.rs` ;
`crates/kesh-i18n/locales/de-CH/messages.ftl` ; `crates/kesh-i18n/locales/en-CH/messages.ftl` ;
`crates/kesh-i18n/locales/fr-CH/messages.ftl` ; `crates/kesh-i18n/locales/it-CH/messages.ftl` ;
`crates/kesh-report/src/lib.rs` ; `crates/kesh-report/src/pdf.rs` ; `crates/kesh-report/src/pdf/vat_form.rs` ;
`crates/kesh-report/src/pdf/vat_form/tests.rs` ; `docs/api-external.md` ;
`docs/manual/fr/chapitres/utilisateur/comptes-prestataires.tex` ;
`docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` ;
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` ;
`frontend/src/lib/features/reconciliation/failed-proposal-label.ts` ;
`frontend/src/lib/features/vat-form/VatFormWarningDetail.svelte` ;
`frontend/src/lib/features/vat-form/VatFormWarnings.tdfn.test.ts` ;
`frontend/src/lib/features/vat-form/VatFormXmlExport.svelte` ;
`frontend/src/lib/features/vat-form/VatFormXmlExport.test.ts` ;
`frontend/src/lib/features/vat-form/impot-prealable-tdfn.test.ts` ;
`frontend/src/lib/features/vat-form/line-not-served.test.ts` ; `frontend/src/lib/features/vat-form/line-not-served.ts`
; `frontend/src/lib/features/vat-form/vat-form.types.ts` ; `frontend/src/lib/features/vat-form/vat-xml.api.test.ts` ;
`frontend/src/lib/features/vat-form/vat-xml.api.ts` ;
`frontend/src/lib/features/vat-returns/VatReturnFileDialog.svelte` ;
`frontend/src/lib/features/vat-returns/VatReturnFileDialog.test.ts` ;
`frontend/src/lib/features/vat-returns/VatReturnFiledView.svelte` ;
`frontend/src/lib/features/vat-returns/VatReturnLinesNotCounted.svelte` ;
`frontend/src/lib/features/vat-returns/vat-returns.types.ts` ; `frontend/src/lib/shared/i18n-keys.test.ts` ;
`frontend/tests/e2e/vat-lines-not-counted.spec.ts` ; cette fiche et le fichier d'epic.

Temps 2, remédiations Pt2p3 à Pt2p5, en plus de la liste précédente :
`crates/kesh-core/src/accounting/vat_concordance.rs` ; `frontend/src/lib/features/provider/vat-proposal.ts` ;
`frontend/src/lib/features/reconciliation/failed-proposal-label.test.ts` ;
`frontend/src/lib/features/vat-form/vat-concordance-labels.ts` ; `frontend/tests/e2e/vat-form-net-tax-rate.spec.ts`.

Clôture du temps 2 (LOW de la Pt2p6, date du jour) : `crates/kesh-api/tests/lignes_non_servies_e2e.rs` ;
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` ; `frontend/tests/e2e/vat-tdfn-saisie.spec.ts` ; cette
fiche et sa ligne de `sprint-status.yaml`.

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** — passe complète. Décompte avant remédiation : 0 CRITICAL, 0 HIGH, 10 MEDIUM, 15 LOW.
  Origine : la fiche d'origine (aucun recyclage, première passe). MEDIUM : (M1) `format_rate` (`pdf.rs:2031`) décrit
  comme celui des factures alors qu'il sert le PDF du rapport TVA (retiré par 83-6) et celui du formulaire (basculé
  par 86-5b AC-26), avec risque de fonction sans appelant (`dead_code`) — reprise de 86-5b P4 non appliquée ; (M2) AC-9
  « une à une » inatteignable (399, 415, acquisitions n'ont pas de constante) et le second registre de `kesh-core`
  (`PERIODICITES_TAUX_FORFAITAIRE`, `SEUIL_DECOMPTE_ANNUEL`, `SEUIL_LIBERATION`) ignoré ; (M3) liste des limites de
  l'AC-8 incomplète au regard des notes de 86-5a1, 86-5a2 et 86-5b, et risque de doublon avec 86-5a2 AC-15 (`:641`) ;
  (M4) « débiteurs et créanciers n'ont rien à corriger » écrit comme un fait au manuel alors que `droit-tva.md` § 4.2
  dit qu'ils se corrigent dans les deux sens (C-0-10 : lecture déduite) ; (M5) liste des changements de contrat de
  l'AC-18 incomplète (refus de `vat-codes` sans activité, `VAT_CODE_REQUIRED`, colonne CSV, ligne d'activité en
  effective) et documents « en TDFN » sans le taux forfaitaire ; le tableau du fichier d'epic faux sur les refus neufs ;
  (M6) AC-12 : liste de codes ouverte (omet `VAT_ACTIVITY_NOT_FOUND` et d'autres), sort des routes pour une clé d'API
  non contrôlé, « description OpenAPI » inexistante (`api-external.md:3020`) ; (M7) AC-7 : liste de fichiers au lieu
  d'un inventaire clos (`plan-comptable.tex:434`, `rapports-comptables.tex:641` hors liste), `tracabilite-journal-d-audit`
  rangé à tort à l'administration ; (M8) gate de montée : écarts d'empreinte « limités aux tables neuves » faux, la
  dernière image publiée (v0.26.0) ne portant pas les six migrations des Epics 81 à 84 ; (M9) règle d'ordre sans traitement
  des P1 (engagement 2) ; (M10) limites écrites au manuel sans issue (taux forfaitaire non servi, transitions,
  stocks) contre « on trace toujours », Q-9-4 répondait « non ». LOW : numéros de ligne des notes de version périmés ;
  « au kickoff… de cette story » (AC-5) ; E1 ambigu pour une clé de catalogue antérieure et mention « Epic 85 » (AC-6) ;
  AC-6(c) « catalogue seulement » insuffisant (l'appelant passe le taux) ; AC-16 `grep` qui relève les formes justes
  « ex-86-x » ; AC-17 : trois notes de remise sans nom, transmissions manquantes (constante unique de périodicité,
  D-5 des fiches du formulaire, point 87-1a C-1a-16), « point 17 » seul ; AC-20 `grep -c` à guillemet inverse
  échappé (relevé nul), garde `322` bruyante (identifiants `CHE-109.322.551`), inventaire du `.keshbackup` et gardes
  de migration non nommés ; AC-21 et AC-22 sans `<base>` ni commande ; AC-10 `make fr` hors plafond mémoire et
  `git checkout` à joker ; la fiche fait silence sur les figures que C-2-11 et 86-3 lui laissaient (C-9-9) ; boucle de
  revue de la story non prescrite ; fichier `issues-a-ouvrir.md` inexistant (AC-1) et clôture de l'AC-4 énoncée « aucun
  MEDIUM restant ». Remédié : Contexte (point 3), AC-1, AC-3 (+ P1), AC-4 à AC-6, AC-7 à AC-10, AC-12, AC-14 bis (neuf),
  AC-15 (d, 322), AC-16 à AC-18, AC-20 à AC-22, tâches T7 et T8, § Gates (recette de montée, revue), C-9-9 à C-9-11
  (neufs), Q-9-4 (réponse changée). Valeurs greppées après patch : `format_rate`, « une à une », « 86-6 », « Epic 85 »,
  `:488`, `\b322\b`, « TDFN et en taux forfaitaire ». Statut : reste `drafted` (la passe a rendu dix MEDIUM ; une passe
  ciblée sur la remédiation — AC-6, AC-7 à AC-9, AC-12, AC-14 bis, AC-18, gate de montée, Q-9-4 — suit).
- 2026-12-10 — **Validation P1, complément** (registre C-0-27, reçu après le commit de la passe) : le formateur de taux
  à l'écran est `formatSwissRate`, au serveur `format_vat_rate`, **espace ordinaire**, pas d'insécable ; Contexte point 3,
  AC-6 (la recherche vise désormais le « % » écrit dans une clé et l'insécable, non l'espace ordinaire) et AC-7 (taux du
  manuel) réécrits en conséquence ; renvoi du registre étendu à C-0-27. Aucun décompte ajouté (reprise de décision).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée (remédiation de la P1 et son complément C-0-27,
  commits `41d5ea757` et `802400605`). Décompte avant remédiation : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW. Les trois
  MEDIUM viennent de la remédiation de la P1 (recyclage) : (M1) AC-7 prescrivait au manuel « espace ordinaire avant
  `\%`, sans insécable », contre le manuel existant (`8,1~\%`, `ecritures-comptables.tex:53`, `:129`,
  `rapports-comptables.tex:779`) et contre le commit qui applique la décision du mainteneur (`a7f177a2f`, qui garde
  `8,1~\%`) — remédié : `8,1~\%` au `.tex`, C-0-27 visant la chaîne du formateur (C-9-12, neuf) ; (M2) AC-12 :
  l'inventaire « clos » ne lisait que `errors.rs`, alors que les avertissements et les motifs (`method_not_served`,
  `kesh-core/src/accounting/vat_form.rs`) vivent dans `kesh-core`, et qu'un code existant dont la condition change
  (`VAT_CODE_IN_USE`, `VAT_CODE_REQUIRED`, `VALIDATION_ERROR` sur `activityId`) n'a aucune ligne `+` à son nom —
  remédié : diff des trois crates de production, codes et motifs, plus (a bis) pour les conditions étendues ; (M3)
  D-5 nommait encore les formateurs de 85-4a et 85-4b « (C-0-24) », et `formatSwissRate` n'est pas dans la base de la
  branche (`amount-format.ts` absent de `75f6a73c5`, posé sur `release/tva-81-83` par `a7f177a2f`) — remédié : D-5 et
  AC-6. LOW (remédiés) : AC-1 (`issues-a-ouvrir.md` créé depuis, sans les champs prescrits) ; Contexte point 3 et AC-6
  (points « 17, 24 et 26 » de `a-reprendre-epic-85.md` : le 17 est sans objet, le 28 annote) ; AC-17 (liste de points
  « 12 à 15, 17, 20 à 26 » qui omettait 16, 18, 19, 27, 28 ; numérotation non unique du fichier) ; AC-18 (le fichier
  d'epic corrigé depuis par `a3ee8f672`, il lui manque `VAT_CODE_IN_USE` étendu, et sa phrase sur une description
  OpenAPI inexistante) ; AC-9 (`grep` sensible à la casse, « À confirmer » `:853`) ; gate de montée (les six
  migrations comprennent celle de l'Epic 88, `20261210000001_account_freezes`) ; renvois au registre « C-0-24 »
  (Contexte, AC-17) ; AC-7 (avertissements lus dans `errors.rs` seul). Reprise croisée « Depuis 86-9 P1 » appliquée
  (fichiers créés, fichier d'epic complété) ; « C-2-19 caduque » (`reprises-croisees.md:188`) sans objet ici. Valeurs
  greppées après patch : `17, 24`, `C-0-24`, `insécable`, `Epics 81 à 84`, `OpenAPI`, `errors.rs`, `n'existe pas`,
  `Refus neufs`. Statut : reste `drafted` (la passe a rendu trois MEDIUM ; une passe ciblée sur cette remédiation —
  AC-6, AC-7, AC-12, AC-17, AC-18, D-5, C-9-12 — suit).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** — passe ciblée (remédiation de la P2, commit `435dde2af`). Décompte
  avant remédiation : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW. Remédiations de la P2 lues au code et jugées justes : `8,1~\%`
  au manuel (`ecritures-comptables.tex:53`, `:129`, `rapports-comptables.tex:779`, accord des fiches 86-2, 86-3, 86-4b,
  86-5b), C-9-12 (cohérent avec C-0-28 du registre), `formatSwissRate` absent de la base (`amount-format.ts` non
  versionné à `75f6a73c5`, présent à `a7f177a2f` sur `release/tva-81-83`), D-5, inventaire AC-12 (`"VAT_` : 13, 9 et 5
  occurrences dans `vat_lines.rs`, `vat_form.rs`, `vat_settings.rs` ; `method_not_served` `vat_form.rs:356`), les six
  migrations de `v0.26.0..HEAD` (dont `20261210000001_account_freezes`), `kesh-vat` présent. LOW (remédiés) : (L1) les
  points de `a-reprendre-epic-85.md` sont numérotés `E86-n`, numéros uniques, depuis la remédiation de la P2 (« points
  24, 26 et 28 », « numérotation non unique », « 12 à 28 ») — Contexte point 3, AC-6, AC-17 ; (L2) AC-18 : le fichier
  d'epic porte déjà `VAT_CODE_IN_USE` étendu et la phrase OpenAPI corrigée (`891e7323d`) — la relecture le constate ;
  (L3) AC-1 : le fichier `issues-a-ouvrir.md` compte quatre entrées avec champs, non « trois d'une ligne » ; (L4)
  AC-12 (a bis) : le nom de variante `VatCodeRequired` est une conjecture (aucune fiche ni aucun code ne le pose) —
  recherche aussi par les chaînes de code et `activityId`, tri `hors mod tests` à la main. Les quatre viennent de la
  remédiation de la P2 ou de l'état des fichiers voisins après elle (aucun de la fiche d'origine). Reprises croisées
  relues : rien de neuf pour 86-9. Valeurs greppées après patch : `points 24`, `le 17 `, `VatCodeRequired`, `trois
  entrées`, `non unique` (restes : entrées d'historique du Change Log, laissées). Signal de découpage : aucun.
  Statut : `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-17 — **Validation PP4 (reprise de l'Epic 85)** — passe de reprise, modèle B, après la fusion `4e93e7a1a`
  (Epic 85, tête `8a8c82df6`). Décompte avant remédiation : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 8 LOW. Hors plafond de passes
  (décision du coordinateur). MEDIUM : (M1) Contexte point 3, AC-6, D-5, C-9-6, AC-18 : `format_rate` (`pdf.rs:2031`),
  `render_vat_report_pdf`, `formatVatRate` (`product-helpers.ts:43`) n'existent plus, `formatSwissRate`
  (`amount-format.ts:76`) est présent et rend le nombre seul (le « % » est dans le gabarit), le PDF du formulaire écrit
  déjà « 8,1 % » (`vat_form.rs:697`, `taux_court` `vat.rs:26`), `format_vat_rate` vit dans `vat_lines_documents.rs:239` —
  la recherche de l'AC-6 (un « % » dans une clé) aurait signalé tous les gabarits légitimes ; récrits ; (M2) AC-12,
  AC-21, AC-22 : `<base>` = `75f6a73c5` fait entrer les commits et le diff de l'Epic 85 dans les inventaires et les
  contrôles de l'Epic 86 ; deux bases `<base-86>` = `4e93e7a1a` et `<base-prep>` ; (M3) AC-11 et Contexte point 1 : la
  phrase de `conformite-legale-suisse.tex:57` n'existe plus (R235, `:134`), la phrase sur le décompte « non rapproché »
  non plus (R234, `:133`), et deux phrases du manuel d'administration que l'epic rend fausses ne sont à aucune fiche
  (`presentation-de-kesh.tex:42` R060, `mise-a-jour-de-kesh.tex:86` et `:90`) ; (M4) gate de montée : dernière image
  publiée v0.26.1 (non v0.26.0), **huit** migrations de la branche absentes de l'image (deux de l'Epic 85), non six ;
  (M5) AC-12 : relevé des lignes du guide périmé, phrases de l'Epic 85 qui disent la TDFN « non servie » au guide
  (`:922`, `:1031` à `:1040`, `:1077`, `:1421`…) à relire contre 86-4a AC-23 ; (M6) AC-17 : transmission à l'orchestrateur
  de l'Epic 85 sans objet (fusionné) ; remplacée par la vérification au code des points E86-n (lignes citées) ; le fichier
  d'epic (Dépendances, Contrat de l'API, en-tête, migration) lu contre le contrat et les notes de l'Epic 85 et corrigé.
  LOW : AC-20 (109 migrations, `sitesTotal` 5340, dernière migration `20261217000001`) ; AC-9 (`:853` → `:905`) ;
  AC-8 (`:641` → `:646`) ; AC-7 (relevés, étiquettes `sec:code-tva-ligne` et `sec:code-tva-facture-fournisseur`) ;
  AC-18 (changement d'affichage des taux au PDF déjà fait par les Epics 81 à 83 ; `VAT_CODE_REQUIRED` créé par l'Epic 85,
  étendu ici ; retrait des raisons `net_tax_rate` et `flat_rate`) ; gate-ci `<base>` ; Dev Notes (relevé daté ajouté,
  l'ancien gardé comme historique) ; AC-6 (écart « 8.1 % » du PDF en it et en en, à relever). Remédié : Statut, Contexte
  (points 1 et 3), AC-6, AC-7, AC-8, AC-9, AC-11, AC-12, AC-17, AC-18, AC-20 à AC-22, Gates (3, 1), Dev Notes (relevé),
  D-5, D-6, C-9-6 ; fichier d'epic (en-tête, migration, dépendances, deux lignes du contrat). Valeurs greppées après
  patch : `format_rate`, `formatVatRate`, `:57`, `:641`, `:853`, `5173`, `107`, `v0.26.0`, `six migrations`, `<base>` (restes :
  entrées d'historique du Change Log, laissées). Reprises croisées relues : le point « C-2-19 caduque » reste vrai.
  Statut : `drafted` (la fiche a changé hors Change Log ; une passe ciblée sur AC-6, AC-11, AC-12, AC-17, AC-21, AC-22 suit).
- 2026-12-17 — **Validation P5 (passe ciblée, modèle A)** — une lentille, braquée sur la remédiation `ea891a796`
  (fiche et fichier d'epic), relue contre le code de la tête `02a7af7fd` (Epic 85 compris). Décompte : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 5 LOW, tous remédiés. MEDIUM : (M1) AC-6 (a) : la recherche close des taux écrits à la main au
  frontend se bornait à `features/{vat-*,invoices,supplier-invoices,products}` et laissait hors d'elle les avoirs
  (`credit-notes`, 86-4b), la saisie (`journal-entries`, 86-3) et `invoicing` — une recherche « close » sur une liste de
  dossiers omet les écrans de l'epic ; élargie aux dossiers manquants et à tout fichier du frontend touché depuis
  `<base-86>`, et au serveur à `crates/kesh-core/src` ; (M2) AC-22 : le commit de la remédiation `ea891a796` porte
  lui-même une ligne d'attribution (`git log 4e93e7a1a..HEAD --format=%B`), si bien que le `git log` de l'AC-22 ne peut
  plus être « vide » et que l'historique ne se réécrit pas (amend et rebase interdits) ; l'AC-22 dit désormais que
  l'occurrence se déclare par SHA et se retire du message de squash de la PR de l'epic. LOW : (L1) Contexte point 3 :
  `taux_court` « XML, `errors.rs:96` » — `errors.rs:96` est un commentaire ; l'usage est `services/vat_xml.rs:504`
  (messages des constats du contrôle XML, locale lue par `errors.rs:97`) ; (L2) AC-6 : l'écart « 8.1 % » en it et en
  en existe aussi dans la liste `rates` de ces messages (`vat_xml.rs:511`, 83-5b), non au seul PDF ; (L3) AC-7 : le
  relevé citait `comptabilite-multi-devises.tex:24`, sans phrase de la TDFN (la recherche n'y trouve que « inactivité »
  `:39`), et omettait `bienvenue-dans-kesh.tex:30` (« Restent à venir » : la TDFN, et les documents codés déjà livrés
  par l'Epic 85), `comptes-prestataires.tex:231`, `annexes.tex:179` ; (L4) AC-11 : le paragraphe de
  `mise-a-jour-de-kesh.tex:90` s'intitule « pour les intégrations », non « pour les intégrateurs », et une étiquette
  `% R<n>` n'est unique que dans son fichier (`% R060` aussi à `installation.tex:507`, `import-bancaire.tex:279`,
  `facturation.tex:359`) ; (L5) AC-12 : le relevé des lignes du guide omettait `:909` (raisons `net_tax_rate` et
  `flat_rate` de `VAT_DOCUMENT_NOT_CODED`, que 86-4a retire). Justes au code : `taux_du_pdf` `vat_form.rs:697`,
  `taux_court` `vat.rs:26`, `format_vat_rate` `vat_lines_documents.rs:239` (réexporté par `vat_lines.rs:44`),
  `formatSwissRate` `amount-format.ts:76`, `product-helpers.ts:7`, gabarits `vat-codes-select-option-foreign` des quatre
  locales, `langue_taux` `helpers.rs:141`, `service_documents_codes` `:203`, accesseur `:183`, `RaisonNonServi::code`,
  `offert_a_la_methode` `:67`, `diminutions_tva.rs:148`, `:164`, R235 `:134`, R234 `:133`, R060 `:42`,
  `mise-a-jour-de-kesh.tex:86`, point (10) de `:90`, étiquettes de sections (Dev Notes), `:905`, `:646`, 109 migrations
  (fichiers et tableau d'audit), `sitesTotal: 5340` (`:1718`), tags `v0.26.1`/`v0.26.0`, huit migrations absentes de
  `v0.26.1` (`git diff --name-status`), premier parent de `4e93e7a1a` = `f769e472a`. Fichier d'epic : en-tête, migration,
  deux lignes du contrat et dépendance envers l'Epic 85 justes au code (aucun nom partagé changé). Valeurs greppées après
  patch : `errors.rs:96`, `intégrateurs`, `comptabilite-multi-devises.tex:24`, `{vat-*,invoices,supplier` (aucun reste
  dans les fiches de l'epic ni dans le fichier d'epic). Statut : `drafted` (deux MEDIUM : une passe de plus suit).
- 2026-12-17 — **Validation P6 (passe ciblée, modèle B)** — une lentille, braquée sur la remédiation `b4dca05a2` (fiche seule), relue contre le code de la tête. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW, remédié. LOW : (L1) AC-6 (a) renvoyait à « AC-21 » pour les avoirs et la saisie, or l'AC-21 est « aucune issue fermée par un commit » ; renvoi remplacé par la définition `<base-86>` = `4e93e7a1a` (valeur définie à l'AC-12 et à l'AC-21). Justes au code, lignes lues : `vat_xml.rs:504` et `:511`, `errors.rs:97`, `vat.rs:26`, dossiers de `frontend/src/lib/features` (`credit-notes`, `journal-entries`, `invoicing` présents), `bienvenue-dans-kesh.tex:30` (TDFN et factures codées), `comptes-prestataires.tex:231`, `annexes.tex:179`, `% R060` multiple (`installation.tex:507`, `import-bancaire.tex:279`, `facturation.tex:359`), `mise-a-jour-de-kesh.tex:90` « intégrations », `api-external.md:909`, `ea891a796` seul commit de `4e93e7a1a..HEAD` portant l'attribution. Valeur greppée après patch : `AC-21 : avoirs` (aucun reste). Statut : `ready-for-dev`.
- 2026-12-17 — **Alignement sur la décision Q-3-1** (décision du décideur TVA, registre, entrée datée du 2026-12-17,
  point 6 ; 86-3 telle qu'intégrée, `8629d0cb8`). `SEUIL_PART_ACTIVITE_PCT` et `PERIODES_AVANT_CADUCITE` (art. 86 OTVA,
  droit en vigueur dès le 1.1.2025) sont confirmées : retirées du tableau des constantes à confirmer de l'AC-15 (reste
  six : trois à 86-1a, trois à 86-5a1), ajoutées à la liste des constantes confirmées ; le recompte daté du 2026-12-10
  (« huit ») est gardé et annoté, non réécrit. Section des fiches sorties (ex-86-6) : « les avertissements des 10 % et
  de la caducité » → dépassement régulier et caducité, trois années civiles closes de suite. Valeurs grepées dans la
  fiche : « 10 % », « au-delà », « second taux », « deux taux », « 50 % », « sharePct », « total », « à confirmer »,
  « vous avez le droit », `SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE`, « huit » — restent : les « à confirmer »
  des autres constantes et des phrases du manuel (AC-9, AC-15, justes), « huit » des migrations (sans rapport), le
  recompte daté annoté, les entrées passées du Change Log. Statut `drafted` (une passe ciblée suivra).
- 2026-12-17 — **Validation P7 (passe ciblée, modèle B)** — une lentille, braquée sur la remédiation `ae821239d` (la fiche
  seule ; 86-3 close à la P13 `df4f45d4b` fait foi). Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, remédiés. Justes :
  tableau de l'AC-15 (six lignes : trois à 86-1a, trois à 86-5a1, recompte du 2026-12-10 annoté non réécrit), liste des
  constantes confirmées, « dépassement régulier et caducité, trois années civiles closes de suite », fichier d'epic
  `:123-125` et 86-3 (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, `VAT_NET_RATE_LAPSED`, constantes l. 86). LOW : (L1) « neuf
  champs » du dialogue des codes (Contexte point 2, Q-9-1) → onze avec *Activité* (86-2 table de C-2-17, P11) ; (L2) les
  « Écarts laissés » de charte de 86-2, 86-3 (C-3-27) et 86-5b n'étaient portés à la liste de l'AC-1 par aucun point :
  Contexte point 5 ajouté (86-5b le demandait en toutes lettres) ; (L3) l'AC-12 ne nommait pas les deux avertissements
  des parts ni la forme de `…/shares` : ajoutés. Valeurs greppées après patch : « neuf champs » (restent les entrées
  passées du Change Log), `10 %`, `SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE`, « huit ». Statut : `ready-for-dev`.
- 2026-12-17 — **Correction LOW (validation P13 de 86-2)** — Contexte point 5 : les écarts « provisoires » ME5 (désactivation
  sans confirmation), VO2 (avis) de 86-2 et VO7 de 86-3 n'existent plus (décisions du mainteneur sur Q-2-9 et Q-3-7) ; porté
  à leur place l'écart neuf de 86-2 : `ConfirmDialog` absent, confirmations sur `Dialog`. Aucun autre site. Statut inchangé.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17 ; fichier
  d'epic). `409 VAT_NET_RATE_FROZEN` n'existe plus : 86-5a2 rend l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`
  (taux net changé après un dépôt, jamais refusé). Récrits : la relecture du manuel (sous-sections du décompte), la
  relecture de `docs/api-external.md` (le refus ne doit apparaître nulle part), la liste du réemploi par ex-86-6
  (« garde du taux net » → avertissement) et la liste des changements de contrat
  des notes de version (l'avertissement est un ajout, non un changement ⚠️). Les refus existants des Epics 84 et 88
  ne sont ni cités ni touchés par cette fiche. Valeur grepée : `VAT_NET_RATE_FROZEN` (ne restent que la mention du refus
  abandonné et les entrées passées). Statut `drafted`.
- 2026-12-17 — **Validation P8 (passe ciblée, modèle B)** sur la remédiation `8a376b085` (périodes déposées). Axes exercés :
  exactitude de chaque changement contre le fichier d'epic (lignes 66, 115, 119, 182, 205, 273-277) et 86-5a2 (AC-8 à
  AC-14, M7, `…/net-rates/{year}`, `DELETE` `204`) ; valeur greppée dans la fiche (`FROZEN`, `gel`, `refus`, `409`,
  `net-rates`, `CHANGED_AFTER_FILING`) ; réemploi par ex-86-6 (`86-6-taux-forfaitaires.md:239` confirme l'avertissement
  sur `flat_rate`) ; classement « ajout » du contrat. Non exercés : code (aucune compilation), fiches voisines.
  Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW. LOW corrigé : la relecture du manuel plaçait l'avertissement sous les
  seules sous-sections du décompte alors que l'écran des activités (86-2, `sec:parametres-tva`) le dit ; les deux sites
  sont nommés. Aucune valeur périmée ailleurs dans la fiche. Statut `ready-for-dev`.
- 2026-12-17 — **Décisions du décideur TVA sur Q-3-8, Q-3-9, Q-3-10** (86-3, 86-3b, registre). Une story neuve dans
  l'epic, **86-3b** (champ « activité » facultatif d'une ligne d'exportation, seconde migration
  `20261218000002_journal_line_vat_activity`) : Contexte (« dix stories avant celle-ci », 86-3b nommée) ; AC du manuel
  (le champ et la ligne « non ventilées » au paragraphe de la saisie en TDFN ; la colonne neuve à la sauvegarde) ; AC de
  `docs/api-external.md` (champs `unallocatedExemptTurnover` et `notificationProcedureTurnover` de `…/shares`,
  `activityId` de `vat` d'une ligne, `VAT_LINE_ACTIVITY_NOT_ALLOWED`, `VAT_ACTIVITY_IN_USE` étendu). Valeurs grepées :
  `neuf` (sept sites « neuf stories / fiches » passés à « dix », P7 au pluriel ; « la migration de l'epic » passée aux deux migrations — notes de version, ordre, squash, recette de montée ; restent les entrées passées et le sens « nouveau »), `86-3b`, `une seule migration` (aucune dans la fiche),
  `exemptTurnover`. Statut : **`drafted`** (une passe ciblée suivra).
- 2026-12-17 — Renommage : la méthode TDFN, non « au taux net » (A1). Sites renommés : `ServiParTdfn`, `RaisonNonServi::Received { tdfn }`, `tdfn: false`, prose « en TDFN » (deux). Statut `drafted` inchangé. Registre : entrée « Vocabulaire : la méthode TDFN, jamais « au taux net » pour un document » (table des noms).
- 2026-12-17 — **Validation P9 (passe ciblée, modèle B)** sur la remédiation `dadc5e18a` (décisions Q-3-8 à Q-3-10) et
  `08af8f06b` (renommage A1). Justes, ligne lue au diff : « dix stories » (sept sites), 86-3b au Contexte, aux AC du manuel
  et de `docs/api-external.md`, deux migrations aux notes de version, au squash, à la recette de montée et à P6/P7 ;
  `ServiParTdfn`, `Received { tdfn }`, « en TDFN » ; « taux net » gardé pour le taux ; aucun reste de `au_taux_net`,
  `AuTauxNet`, `net_rate`, « neuf stories », « une seule migration ». Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW.
  MEDIUM remédié : l'issue proposée du champ activité des lignes de document (liste hors dépôt, 86-3b) n'était portée par
  aucun AC — AC-8 (limite « exportations facturées non ventilées »), AC-14 bis (c), notes de version (Documentation), Q-9-4.
  LOW remédiés : (L1) AC-20, la ligne d'audit de `20261218000002` manquait au contrôle du tableau ; (L2) le relevé des
  titres « Notes de version » ne nommait pas 86-3b (`:320`). Valeurs greppées après patch : `deux limites`, `20261218000001`,
  `neuf`, `AuTauxNet`, `au_taux_net`, `dix`. Statut : **`drafted`** (la passe a rendu un MEDIUM : une passe de plus suivra).
- 2026-12-17 — **Validation P10 (passe ciblée, modèle A)** sur la remédiation `42789ea0d` (P9). Justes, ligne lue :
  limite « exportations facturées non ventilées » (AC-8) conforme à 86-3b C-3b-4 et AC-12 (« une facture écrit ses
  exportations non ventilées, à rattacher par *Attributs de ligne* ») et à l'entrée « Activité TDFN sur les lignes
  d'exportation des documents » de la liste de l'AC-1 (facture, avoir, solde) ; AC-14 bis (c) et « trois limites » ;
  ligne d'audit de `20261218000002_journal_line_vat_activity` (nom conforme au fichier d'epic) ; notes de version et
  Q-9-4. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, remédiés. (L1) AC-18 : titre « Notes de version » de 86-3b à
  `:322` depuis `7e26e110c` (validation P1 de 86-3b), non `:320`. (L2) AC-8 : la limite neuve est aussi écrite au
  geste par 86-3b (AC-12, `sec:code-tva-lignes`), mais la règle « chacune une seule fois » ne visait que les limites du
  formulaire et du dépôt — étendue à elle (une ligne, renvoi `\S\ref`, numéro de l'issue). Valeurs greppées :
  `:320`, `20261218000002`, `trois limites`, `deux limites`, `sec:code-tva-lignes`. Statut : **`ready-for-dev`**.
- 2026-12-17 — **Formulaire TDFN établi par la recherche du 17.12** (registre, entrée du même jour ; 86-5a1, même
  jour). Appliqué : AC-15 — `CHIFFRES_FORMULAIRE_SIMPLE` et `CHIFFRE_PAR_ACTIVITE` sortent du tableau du registre
  (confirmées ; `CHIFFRE_PAR_ACTIVITE` vaut 323), reste quatre constantes ; garde (a) du second littéral portée de
  `322` à `323` ; D-4 ; point 8 (limites : sens du 415 et numéros des chiffres établis, reste le numéro des lignes
  « anciens taux ») ; point 9 (415, 399 et chiffres du formulaire sortent des « à confirmer » ; cas (ii) récrit). Valeurs
  grepées dans la fiche : `322` (restent la garde annotée et les entrées passées du Change Log), `CHIFFRE_PAR_ACTIVITE`,
  `CHIFFRES_FORMULAIRE_SIMPLE`, `399`, `415`, `332`, `333`, `470`, `471` (aucun), `six` (relevé annoté gardé).
  Statut `drafted` (le corps change).
- 2026-12-17 — **Validation P11 (passe ciblée, modèle B)**, lentille unique : la remédiation `a1c81e4b2` sur cette
  fiche. Décompte : **1 MEDIUM, 0 LOW, 0 au-dessus** après remède. Vérifié juste, ligne lue : 323 (recherche § 1,
  `:47` et `:151` ; 86-5a1 AC-1) ; quinze chiffres dont 205 (le tableau de 86-5a1 AC-1 en compte quinze, vingt avec
  323, 379, 383, 399, 479, comme le spécimen) ; reste **quatre** constantes au registre (trois de 86-1a, `DIMINUTIONS_SIMPLE_AU_235`),
  seule « à confirmer » de 86-5a1 (AC-1) ; D-4 ; garde du second littéral portée à `323` ; cas (ii) du point 9
  (numéro des lignes « anciens taux », § 11.5) ; reprise ex-86-8 (415 d'une ligne de base, 86-5a1 D-7) toujours
  juste. Totaux TDFN (`taxDue` 399 sans le 415, `inputTax` 479 = −415, `payable = taxDue − inputTax`, 500 inchangé) :
  la fiche ne les cite nulle part, rien à aligner. **MEDIUM P11-1** — Q-5a-4 (acquisitions au taux légal, sans
  déduction) est une décision du décideur TVA (registre 566f7b0f7) et la recherche l'établit (§ 2), or le point 8
  gardait « l'impôt sur les acquisitions est à confirmer (AC-9) » parmi les limites et le point 9 le gardait dans les
  phrases « à confirmer » : le contrôle du manuel aurait rangé une phrase juste en « à confirmer ». Remède : retiré
  des deux endroits, annotation datée au point 8, point 9 dit « décidé ». Valeurs greppées : `acquisitions`, `Q-5a-4`,
  `322`, `323`, `399`, `415`, `quatre`, `six`, `trois limites` (le corps ne garde aucune autre occurrence ; les entrées
  passées du Change Log sont des relevés datés, non touchées). Copies périmées **hors de cette fiche**, à reprendre
  par leur propre passe : 86-5a1 Q-5a-4, AC-28 et notes de version (`« à confirmer »`), 86-5a2 notes de version/manuel,
  86-4a Q-4-5. Axes non exercés : le texte du manuel (non écrit), le code de `kesh-vat` hors fiches. Statut :
  `drafted` (un MEDIUM rendu, remédié sans toucher la production ; une passe de plus suit).
- 2026-12-17 — **Validation P12 (passe ciblée, modèle A)**, lentille unique : la remédiation `b8c201883` (P11-1).
  Décompte : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW**. Vérifié juste, ligne lue : la décision du décideur TVA sur
  Q-5a-4 (registre, section « Décision du décideur TVA sur Q-5a-4 (2026-12-17) », `566f7b0f7` : taux légal, sans
  déduction, art. 45 et 37 LTVA) ; la recherche du 17.12 l'établit (§ 2, « Impôt sur les acquisitions (383, anciens
  taux 382 ?) — établi », base nette et « sans déduction ») ; le fichier d'epic (86-5a1 : « acquisitions 383 ») ne
  dit rien de contraire. Point 8 : il reste trois limites de la TDFN posées par les stories (XML avant 2025,
  correction en TDFN, numéro des lignes « anciens taux ») ; aucun compte de ces limites ailleurs dans le corps (la
  mention « trois limites » de l'AC-14 bis porte sur d'autres limites, sans rapport). Point 9 : le cas (ii) ne cite
  plus que § 11.5, § 11.7, § 11.2, cohérent. Valeurs greppées dans la fiche : `acquisition` (corps : les deux sites
  remédiés seulement), `Q-5a-4`, `AC-9`, `Q-4-5`, `AC-28`, `à confirmer`, `trois limites`, `§ 11.` : aucune copie
  périmée dans le corps. Copies hors de cette fiche, toujours périmées et déjà signalées par P11 : 86-5a1 Q-5a-4
  (`:1039`, « à confirmer »), `:643`, `:1112` ; 86-5a2 notes de version/manuel ; 86-4a Q-4-5. Axes non exercés : le
  texte du manuel (non écrit), le code de `kesh-vat`. Statut : **`ready-for-dev`** (rien au-dessus de LOW).
- 2026-12-24 — **Développement, temps 1** (statut `in-progress` ; 86-5b encore en revue sur sa branche : aucun de ses
  fichiers touché, contrôlé par la comparaison des deux listes de fichiers). **AC-1 à AC-4** : relevé, classement et
  rangs de chaque entrée au fichier `releve-86-9.md` (hors dépôt), décision de l'orchestrateur du même jour ; retenues
  R-10, R-9a, R-12 avec R-20 (section D). Lignes lues au code : D-1 à D-3 de cette section.
  - **R-10** (D-1) : avertissement `VAT_LINE_NOT_SERVED_BY_METHOD` à la saisie et aux *Attributs de ligne*, jamais un
    refus ; prédicat unique avec le formulaire. Texte des quatre locales, écran, guide d'API et manuel au temps 2 (C-9-14).
  - **R-9a** (D-2) : T7 quinquies, avec ses mutants équivalents déclarés. **R-12, R-20** (D-3) : test d'invariance.
  - **R-5** : la reprise C-2-19 est caduque (`reprises-croisees.md:188` ; registre, C-0-27) : rien à corriger.
  - **R-8c** : C-0-30 révisé (messages : « % » au gabarit, espace dans les quatre langues) et C-0-27 (forme de
    `format_vat_rate`) ont des portées différentes, sans contradiction ; le message suit C-0-30 (`messages.ftl`
    `error-vat-net-rate-technical-mismatch` : fr-CH `:5312`, de-CH `:5224`, it-CH `:5225`, en-CH `:5230`). Fiche 86-1b
    alignée.
  - **R-14** : `404 VAT_ACTIVITY_NOT_FOUND` ajouté aux notes de version de 86-3b et au tableau du contrat du fichier
    d'epic, avec l'avertissement neuf de R-10 (`errors.rs:2412`).
  - **R-18** : `datasheet.tex:92`, `marketing-brochure.tex:318`, `bienvenue-dans-kesh.tex:29-30`, et la propagation de
    C-9-16. Avant : « Restent à venir » la TDFN, les documents codés, le dépôt et la concordance annuelle ; après : le
    taux forfaitaire, les contre-prestations reçues, et l'écriture du décompte en TDFN, à la main (`vat_settlement.rs`,
    `cible` ; `rapports-comptables.tex:786`). PDF non générés (AC-10, temps 2).
  - **Écarts des sources** (`issues-a-ouvrir.md`, hors dépôt) : écran des codes TVA à P3 ; entrée `format_rate` retirée ;
    « Q-3-1 » complétée ; limite du taux annuel, une seule issue ; constantes de `kesh-core` accordées à l'AC-15 (d) ;
    `:1182` → `:1185` ; écarts de charte du Contexte point 5 versés après relecture au code (FO6 de 86-2 levé :
    `DateInput` employé ; TA9/BO5 de 86-2 ajouté).
  - Nommé pour décision, hors plafond : l'entrée P2 « correction d'un impôt préalable d'une année effective constatée en
    année TDFN » (exclue par E1 et E4, en attente de Q-5b-P5a).
  - **Reste au temps 2**, dans cet ordre (après la fusion de l'epic dans la branche, 86-5b comprise, `a683a2a0d`) :
    **(0) PREMIER POINT — renvoi des MEDIUM M1 et M2 de la P8 de 86-5b, et de ses LOW** (L1 : manuel l. 816, qui dit que
    le panneau et le rectificatif « disent la même chose » ; L2 : « seulement l'écart » sur une version initiale
    remplacée ; `86-5b-review-p8.md` ; table des raisons : C-9-19, qui prime ; détail :
    `reprises-croisees.md`, section « Pour 86-9, temps 2, PREMIER POINT ») : relever au code les cas qui produisent
    `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` (au moins : vente imposable sans activité, vente au 235 ou au 205, impôt
    préalable d'un achat contre-passé, ligne de TVA d'une vente) ; faire servir la raison par le serveur, dans un champ
    fermé de `details` ;
    un message par raison avec le seul geste juste — pour une vente, donner l'activité ou un code compté, jamais retirer
    le code ; pour un impôt préalable d'une année effective, retirer le code, avec les deux phrases sur l'AFC ; le même
    jeu de raisons et de textes pour `VAT_LINE_NOT_SERVED_BY_METHOD` (R-10) ; un test par raison, du serveur à l'écran,
    et un test qu'aucune vente ne se voit proposer de retirer le code ; l'ajout de contrat à `docs/api-external.md` et
    aux notes de version. *(Étendu par la revue d'intégration de 86-5b, `done/integ-5b.md` :)* le manuel
    `rapports-comptables.tex:597` (MEDIUM-1, condition bloquante) ; cas à relever en plus (LOW-4) : code d'activité en
    méthode effective, correction d'un autre chiffre que le 415, code d'activité non valide pour la méthode, et l'année
    dont la méthode a changé après la saisie (refusé seulement si l'année a un dépôt, `vat_settings.rs:785`) ; chemins
    d'arrivée : la contre-passation (`vat_lines.rs:627`), le changement de méthode, la vente sans activité saisie au
    journal ; `docs/api-external.md:3249-3253` (86-5a1), qui omet la vente au 205 ou au 235 sans activité (LOW-5).
    **R-10 ne voit ni les lignes de TVA ni les contre-passations** (`controle_tva_requis` exclut la contre-passation,
    C-4-10 ; une ligne de TVA est refusée en TDFN au rang 5 de la saisie) : son jeu de raisons sera un **sous-ensemble**
    de celui du formulaire. Il lève la condition bloquante du Contexte. **(1) M2 de la revue P1 — le code brut à l'écran** : entrée de
    `VAT_ENTRY_WARNING_LABELS`, quatre locales (le texte dit que le formulaire de la période sera bloqué et quoi faire),
    `sitesTotal`, Vitest, E2E, capture, aux sites du formulaire d'écriture, de la page de l'écriture, des acceptations
    et du recodage ; **(2)** `docs/api-external.md` : le code neuf et ses sites (revue P1, L3), et R-16a ; le manuel
    (`ecritures-comptables.tex`) ; **(3)** à la fusion avec 86-5b, le conflit de fin de fichier de
    `vat_returns_tdfn_e2e.rs` (test R-12 du temps 1 et ajout de `c307705e6`) se résout en gardant les deux tests ;
    **(4)** R-1, R-13a, R-21a, AC-6 à AC-22, gates de fin.
- 2026-12-24 — **Revue de code P1 du temps 1, remédiation** (passe complète, modèle B ; `86-9-review-p1.md`, hors dépôt).
  Décompte de la passe : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW. Statut inchangé, `in-progress` ; une passe ciblée suit.
  - **M1** — l'aperçu de l'assistant et les contrôles à blanc du recodage et de l'appariement avertissent (C-9-17).
    **Relevé des sites où une ligne codée se saisit ou se recode** (`grep` de `controler_tva_in_tx`,
    `controler_lignes` et `journal_entries::create_in_tx`), et leur test :
    | Site | Chemin | Test de `VAT_LINE_NOT_SERVED_BY_METHOD` |
    |---|---|---|
    | Écriture manuelle, `POST` (interface ou clé d'API) | `controler_tva_in_tx` | `une_vente_au_235_sans_activite_est_avertie_des_la_saisie_en_tdfn`, `en_tdfn_la_ligne_de_tva_est_refusee` |
    | Écriture manuelle, `PUT` | même fonction (`journal_entries.rs`, modification) | aucun test propre |
    | *Attributs de ligne* | même fonction (`line_attributes.rs`) | `une_vente_au_235_…` |
    | Assistant de TVA (aperçu) | `routes/journal_entries.rs` | `tdfn_un_code_au_235_sans_activite_est_averti_a_l_apercu` |
    | Recodage, aperçu | `vat_recoding.rs` | `apercu_tdfn_d_un_code_au_235_sans_activite_averti` |
    | Recodage et appariement, application | *Attributs de ligne* (`apply_in_tx`) | aucun test propre |
    | Appariement, aperçu | `vat_recoding.rs` | aucun : inatteignable en TDFN (C-9-17) |
    | Rapprochement bancaire (relevé saisi ou importé) | `create_in_tx` | `banque_tdfn_code_au_235_sans_activite_averti` |
    | Prestataires : PayPal, Stripe | `create_in_tx` (`provider_accept.rs`) | `paypal_tdfn_code_au_235_sans_activite_averti` |
    | Prestataires : carte Wise groupée | `create_in_tx` (`wise.rs`) | aucun test propre |
    | Facture client, avoir, solde | `create_in_tx` | aucun : ligne non produisible (C-9-13, correction L1) |
    | Facture fournisseur | `create_in_tx` | aucun : codes d'achat, hors du prédicat |
    | Contre-passation | aucun contrôle (C-4-10) | hors du prédicat (C-9-18) |
  - **M2** — reporté au temps 2 (catalogues), en tête après le renvoi de la P8 de 86-5b.
  - **M3** — la section D est révisée : **R-10, R-16a, R-12 avec R-20** ; R-9a sans objet, son test gardé hors plafond.
    R-16a est implémentée (D-2). ⚠️ **Test existant modifié**, dans un fichier que 86-5b a aussi touché
    (`c307705e6`, ajout en fin de fichier), avec l'accord du coordinateur : la dernière assertion de
    `vat_returns_tdfn_e2e::un_taux_net_change_apres_un_depot_avertit_sans_refuser` exigeait un avertissement à la
    recréation du taux déposé (6,2 %), c'est-à-dire le défaut même ; elle exige désormais qu'il n'y en ait pas.
    **Liste triée (AC-3, AC-4)**, `I` = `issues-a-ouvrir.md`, `R` = `reprises-croisees.md` :
    1. R-10 (P3, bug) **retenue** ; 2. R-16a (P3, bug) **retenue** ; 3. R-12 avec R-20 (P3, dette) **retenue** ;
    4. R-9a (P3, dette) sans objet ; 5. I-18, parts non relues après un taux net (P4, bug) ; 6. R-19, date de l'avis
    d'avoir (P4, bug) ; 7. I-7, « Q-3-1 » ambigu (P4, dette) ; 8. R-9b, doc-comment orphelin (P4, documentation ; E1 à
    la lettre) ; 9. R-11, `hors_comptes_de_tva` à l'instantané (P4, dette) ; 10. R-17, type séparé pour
    `ChangeApresDepot` (P4, dette) ; 11-12. R-8b, R-8a, panneau du taux net (P4, amélioration) — les rangs 5 à 12
    restent `à ouvrir`.
    **Exclues** : E1 — I-2 (et R-3a ; E4 aussi), I-5, I-10, I-11, I-15, I-16, I-17, I-19 (P2 ; E4 aussi, et Q-5b-P5a
    ouverte), R-22 ; E2 — I-6 (E3 aussi), I-14 (et R-13b), R-16b, R-21b ; E3 — I-1 et I-8 (une seule issue), I-4.
    **Conditionnelle** : R-15 (attend C-5a2-10). **Sans objet, soldées ou caduques** : I-3, R-2, R-3b, R-4, R-6, R-7a,
    R-7b, I-9. **Signaux, non issues** : I-12, I-13. **Texte, hors liste** : R-1, R-5, R-8c, R-13a, R-14, R-18, R-21a.
  - **L1** C-9-13 corrigé. **L2** texte borné aux ventes (C-9-18), entrée `à ouvrir`. **L3** sites énumérés aux notes de
    version et au fichier d'epic ; guide d'API au temps 2. **L4** l'e2e de R-10 lit le formulaire, le delta de R-12 lit
    ses totaux, le commentaire du test `kesh-core` est ramené à ce qu'il lit. **L5** fiche 86-1b.
  - Portés en texte, sur message du coordinateur : la condition bloquante de la fin d'epic (Contexte) et le premier
    point du temps 2 (renvoi de la P8 et de la revue d'intégration de 86-5b).
- 2026-12-24 — **Revue de code P2 du temps 1** (passe ciblée sur la remédiation P1 ; `86-9-review-p2.md`, hors dépôt) :
  0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW ; boucle du temps 1 terminée, temps 1 fusionné dans l'epic par l'orchestrateur.
  L3 corrigé ici (LOW de la P8 de 86-5b et liste « au moins » au premier point du temps 2). Au temps 2, avec le code :
  L1 (l'assertion « taux déposé, écrit autrement » de `le_decompte_depose_a_un_autre_taux` ne teste rien ; test à voir
  rouge sous la mutation de R-16a) et L2 (doc-comment de `ChangeApresDepot`, `vat_activities.rs:176-181`). Table des
  raisons écrite (C-9-19), provisoire. Texte seul, aucun code.
- 2026-12-24 — **Développement, temps 2 — premier point (la condition bloquante)**, sur la tête fusionnée `053cd1ccc`
  (reprise de la v0.29.0 et son correctif). Table C-9-19 validée par l'orchestrateur et le coordinateur, deux
  corrections comprises (`sale_tax_line` : la vente se repasse au brut ; acquisition : seule sa ligne de TVA perd son
  code).
  - **Les deux nuances, vérifiées au code avant l'écriture** : (1) `activity_code_in_effective` — en méthode effective,
    la base d'une vente se compte comme base hors taxe et l'impôt se lit de base × taux (`vat_form.rs`,
    `contributions_de_ligne`, bras `Sale`, `l.credit - l.debit` au chiffre par taux) ; une vente saisie TVA comprise au
    seul code d'activité, à qui l'on ne changerait que le code, se déclarerait sur sa base TVA comprise : le message dit
    donc « la base hors taxe au code de vente, avec sa ligne de TVA ». (2) `input_tax_line` — une ligne d'impôt préalable
    saisie dans une année en méthode simple est refusée au rang 5 ; elle n'arrive au formulaire que par une
    contre-passation (`est_contre_passation`) ou un changement de méthode de l'année après la saisie. Les deux phrases
    sur l'AFC ne valent que pour la contre-passation (`origin = reversal`) ; le texte `entry` dit seulement que
    l'impôt préalable ne se déduit pas dans cette méthode, et que la base garde son code.
  - **Code** : `kesh-core` `vat_form.rs` — `RaisonLigneNonServie`, `VarianteVenteNonServie`, `OrigineLigneNonServie`,
    `DetailNonServi`, `variante_de_vente_non_servie` (le prédicat de R-10 s'y réduit) ; les cinq sites de
    `ligne_non_servie` portent leur raison ; une ligne non `base` se classe par le genre de son code (vente ou hors champ
    → `sale_tax_line`, achat ou acquisition → `input_tax_line`, correction → `correction_not_counted`). L'instantané
    (`AvertissementInstantane`, `vat_returns.rs`, `vat_annual.rs`) garde les trois champs, additifs. `vat_lines.rs` :
    `AvertissementTva` porte `variante` et `methode_de_l_annee` (R-10) ; `kesh-db` `vat_lines.rs` les sert (`method`,
    `reason`, `variant`).
  - **Écran** : `frontend/src/lib/features/vat-form/line-not-served.ts`, seule source des textes, appelée par
    `VatFormWarningDetail.svelte` et par `vat-entry-warnings.ts` (R-10, « Ligne { $line } : { $detail } »). Huit textes
    par raison et origine, un texte général qui renvoie au manuel, quatre locales.
  - **Manuel** : `rapports-comptables.tex` (l. 597, la ligne non comptée par raison ; l. 816, L1 de la P8 de 86-5b) ;
    `ecritures-comptables.tex` (avertissement de saisie de R-10 ; l. 512, « aucune ligne de TVA n'est admise : retirez
    son code » récrit : une vente ne perd jamais son code). Écran : L2 de la P8 de 86-5b
    (`VatReturnSettlementPanel.svelte`, « seulement l'écart » réservé à `deltaOnly || !readOnly`).
  - **Contrat** : `docs/api-external.md` — les champs de raison, `VAT_LINE_NOT_SERVED_BY_METHOD` (liste et tableau),
    la ligne du formulaire TDFN (205 et 235 sans activité, LOW-5 de `integ-5b`), le recodage, R-16a (taux déposé).
  - LOW de la P2 : L1 (`le_decompte_depose_a_un_autre_taux`, `dec!(6.20)` contre `6.2`), L2 (doc-comment de
    `ChangeApresDepot`). La mutation G (retrait de `normalize` dans `taux_net_change`) laisse les tests verts : mutant
    **équivalent**, l'égalité de `Decimal` ignore l'échelle ; l'appel, sans effet, est retiré, et le test fixe le
    comportement.
  - **Gates réellement joués** (journaux `e869/t2-*`, `mut-G` à `mut-I`, `t2b-*`) : nextest **ciblée** 2071 exécutés,
    2071 passés, 1 ignoré ; mutations H (origine toujours `entry`) et I (impôt préalable rendu `sale_tax_line`) : deux
    tests rouges chacune (`s86_9_chaque_cas_porte_sa_raison`, `s86_9_la_raison_au_json_fermee_et_omise_ailleurs`). Au
    premier passage du front, cinq tests rouges : `sitesTotal` (5955 → **5963**), candidates (267 → **268**), leur
    ventilation, la table des préfixes, et une attente fausse du test neuf (la contre-passation d'un achat ne nomme pas
    la méthode). Après correction : fmt et clippy (workspace) verts, nextest ciblée (`kesh-core`, `vat_returns_e2e`,
    `vat_returns_tdfn_e2e`, `textes_coherents`) 1341 / 1341, front complet vert (Vitest 11271 / 11271, 636 fichiers ;
    `check`, `lint-i18n-ownership`, `build`). **Non joués** : nextest complète, E2E, captures, PDF.
- 2026-12-24 — **Temps 2, l'option en contre-prestations reçues, et ses références légales** (deux points ajoutés par
  l'orchestrateur). Défaut établi par un test rouge avant le correctif (`e869/opt-rouge.log`) : dans une année TDFN ou
  aux taux forfaitaires réglée en contre-prestations **reçues**, une facture au code `OPTION` se validait (200), avec
  8.1 % de TVA séparée. Cause : `option_en_tdfn` ne regardait que les refus de l'année en convenu
  (`vat_lines_documents.rs`) ; il reconnaît aussi `RaisonNonServi::Received { tdfn: true }`. Le défaut appartient au
  prédicat de 86-4c, non à la jonction de l'Epic 87. **Limite gardée** : `vat_sans_activite_en_tdfn` ne change pas, une
  vente taxée sans activité se valide encore sans écriture de TVA en contre-prestations reçues.
  - Références : art. 77 al. 3 OTVA (TDFN) et art. 97 al. 3 OTVA (taux forfaitaires), dans le code, le guide d'API, les
    manuels et le fichier d'epic ; annotation datée aux fiches 86-3, 86-4b, 86-4c, dont le texte n'est pas réécrit. Le
    message dit « Kesh n'admet pas l'option », le manuel nomme la portée (ch. 25-26 et 28).
  - **Gate joué** (`e869/opt-vert.log`) : nextest ciblée 1185 / 1185 (`kesh-api` lib, `documents_tdfn_e2e`,
    `textes_coherents`, `kesh-db` `vat_codes`, tests de l'option). fmt, clippy et front : au commit suivant.
  - ⚠️ **Référence fausse dans le message du commit `5d33dd439`** : il porte « refs #1609 », issue sans rapport avec la
    story (le PDF d'une facture produit hors de Kesh), numéro écrit sans être vérifié. Le commit ne se réécrit pas (ni
    amend ni rebase) ; à ne pas reprendre dans le message de fusion ni dans la PR, et à savoir avant tout push, qui
    ferait paraître le commit sur cette issue.
- 2026-12-24 — **Temps 2, remédiation de la revue P1 du point bloquant** (`86-9-review-pt2p1.md`, 0/1/2/3 ; choix
  provisoire C-9-20). Les gestes conseillés par C-9-19 étaient refusés avec les codes du jeu suisse ; les tests ne le
  voyaient pas, leurs codes de fixture valant pour les trois méthodes.
  - **H1, M1** : le serveur juge l'écriture (`journal_entries::remedes_des_lignes_non_servies`) et sert `remedy` ; les
    textes disent la raison puis le geste ; sans geste, `409 VAT_RETURN_LINES_NOT_COUNTED` au dépôt, levé par
    `acknowledgeLinesNotCounted`, tracé à l'audit, gardé dans l'instantané, servi par `linesNotCounted` et montré sur la
    version déposée. Étape neuve du dialogue de dépôt.
  - **M2** : « Aucune » n'est plus conseillée pour une vente (réconciliation et prestataires, quatre langues), y compris
    pour un compte de contrepartie en devise ; un test inventorie les messages qui la nomment sans réserve.
  - **L1 à L3** : les six raisons sont assertées par HTTP ; les quatre catalogues sont lus par le test ; la variante se dit.
  - **Preuve** (`lignes_non_servies_e2e.rs`, 14 tests, codes du jeu suisse) : chaque geste, le formulaire aux montants
    chiffrés à la main, le dépôt — `IPM` (62.00), `APSETRM` (70.10), `TVA` et `OPTION` (129.02), `DIMCP` (55.30),
    `REDDED` → `COR` (92.00), code d'activité du forfait (129.02), vente d'activité en effective (81.00), facture client
    (129.02), facture fournisseur (62.00) ; contre-passation, facture envoyée et exercice clos confirmés au dépôt ; un
    décompte sans ligne non comptée ne trace rien. Le test de 86-5b
    `une_contre_passation_d_annee_effective_dans_une_annee_tdfn` (sortie par `line-attributes`) est remplacé.
- 2026-12-24 — **Temps 2, reste** (textes, limites, contrôles ; commité à part, avant la remédiation de la Pt2p2).
  - **Gates du commit `f1fbc4cd0`**, que cette fiche ne déclarait pas (L3 de la Pt2p2), tous joués sur l'arbre de ce
    commit, journaux `e869/` : `bc-fmt` et clippy workspace (`b-clippy3`, code 0) ; nextest **complète** `b-complet`,
    10251 passés sur 10251, 41 ignorés ; front `bd-front`, Vitest 11280 / 11280 (636 fichiers), `check`,
    `lint-i18n-ownership`, `build` ; E2E partielle `bd-e2e`, 4 / 4. `bc-clippy.log` est vide et ne vaut rien ; `b-vt.log`
    est rouge, d'avant la correction que `bd-front` a jugée.
  - **AC-6** : les quatre catalogues n'ont ni U+00A0 devant « % », ni « } » collé à « % » ; `format_rate` est absent du
    dépôt ; les `.toFixed` restants écrivent des valeurs d'API ou des montants, aucun taux affiché. La forme « 3 % » de
    86-1b était déjà annotée (C-0-30).
  - **AC-7, AC-8, AC-13 à AC-14 bis — corrections du manuel, avant / après** :
    | Site | Avant | Après |
    |---|---|---|
    | `rapports-comptables.tex`, *Paramètres TVA* | une limite isolée, « (issue à venir) » | paragraphe *Ce que Kesh ne fait pas en TDFN*, huit limites réunies |
    | même fichier, *Limites* du formulaire TDFN | trois limites répétées | renvoi au paragraphe unique |
    | même fichier, concordance en TDFN | « avant l'écriture de décompte » | l'impôt ne passe par aucun compte de TVA |
    | `factures-fournisseurs-et-paiements.tex` | acquisition « à confirmer avec votre fiduciaire » | calculée par le décompte, au taux légal, sans déduction |
    | `annexes.tex` (deux sites) | TDFN à venir | TDFN servie ; restent le forfait et les contre-prestations reçues |
    | administration : `presentation-de-kesh`, `conformite-legale-suisse` | TDFN non servie, limites tues | TDFN servie, renvoi à ses limites |
    | `mise-a-jour-de-kesh` | années TDFN sans code | la version qui sert la TDFN change ce point |
    | `securite` (deux sites) | sans activités ni taux nets, sans confirmation | routes et confirmation au dépôt nommées |
    | `sauvegarde-et-restauration` | tables de l'epic non nommées | nommées |
  - **AC-9** — « à confirmer » du manuel : cinq sites de l'epic, tous gardés parce que la décision manque
    (`rapports-comptables.tex` 504 périodicités du forfait, 514 période minimale en effective, 518 seuils, 538
    déduction C-0-10 et stocks ; `facturation.tex` 457, Q-5b-P5a) ; un levé (factures fournisseur) ; les autres sont de
    l'Epic 81, de l'Epic 85 ou hors TVA.
  - **AC-10** — PDF français générés pour contrôle (`e869/pdf1.log`), non commités : 0 « ?? » dans les trois manuels, dix
    phrases modifiées cherchées et présentes.
  - **AC-11, AC-12** — guide d'API : les phrases sur le taux net changé après un dépôt remises dans l'ordre, l'écriture
    des taux de la concordance et du delta précisée (R-21a) ; inventaire des 98 codes et 99 motifs des lignes ajoutées :
    aucun code servi n'y manque, `VAT_NET_RATE_FROZEN` n'existe nulle part.
  - **AC-15** — quatre constantes accordées au registre (5 024 000 et 108 000 francs, 3, vrai), un seul littéral de
    production chacune. **AC-16, AC-17** — 86-6, 86-7, 86-8 au statut `moved`, section des reprises ajoutée à chacune ;
    les textes à déposer dans les epics d'accueil sont hors dépôt (`remises-fiches-sorties.md`).
  - ⚠️ **À décider par l'orchestrateur** : l'epic qui comptabilise et paie le décompte est publié (v0.29.0) sans la
    TDFN (`409 VAT_SETTLEMENT_METHOD_NOT_SERVED`) ; plus aucun epic ne porte l'ex-86-7. Issue rédigée, à ouvrir.
  - **AC-18** — notes de version de l'epic assemblées au fichier d'epic depuis les douze fiches ; aucun numéro d'issue
    n'y est inventé. **AC-20** — 114 migrations = 114 lignes du tableau = les deux totaux ; 14 + 100 + 0 ; `sitesTotal`
    5980. **AC-21, AC-22** — aucun mot-clé de fermeture ; 304 commits propres à l'epic, une ligne d'attribution, déjà
    déclarée (`ea891a796`) ; la référence fausse de `5d33dd439` reste (voir plus haut).
  - **E2E** neuve `vat-lines-not-counted.spec.ts` (`e869/bf-e2e`, 1 / 1, contrôle d'accessibilité compris) et cinq
    captures (`e869/captures/`). Un premier passage (`be-e2e`) était rouge : `reglerAnneeSimple` n'envoyait pas la
    `version` d'une année déjà réglée ; l'aide la lit désormais.
  - **Gates de ce commit** : fmt (`bg-fmt`), nextest ciblée `textes_coherents` (`bg-textes`, verte), l'E2E ci-dessus. Le seul
    Rust touché est en commentaires de documentation ; la complète se rejoue au commit suivant.
- 2026-12-25 — **Temps 2, remédiation de la passe ciblée Pt2p2** (`86-9-review-pt2p2.md`, 0/0/3/4 ; décisions
  provisoires de l'orchestrateur, annotées à C-9-20).
  - **M1** — plus aucun chiffre conseillé pour une correction de l'impôt préalable non comptée : `remedy` toujours
    `none`, texte en trois phrases (Kesh ne la compte pas ; celle du passage à la méthode simple se déclare dans la
    dernière période en méthode effective, art. 79 al. 3 OTVA ; sinon, la faire vérifier). Test et texte « code au
    chiffre 415 » (92.00) retirés ; remplacés par une confirmation sans chiffre (62.00). Une garde lit les quatre
    catalogues : aucune clé `vat-form-line-not-served-*` ne nomme un chiffre 4xx.
  - **M2** — `comptes-prestataires.tex` : « Aucune » ne convient qu'à une opération sans TVA ou à un achat dont
    l'impôt préalable ne se déduit pas ; pour une vente, régler le taux ou le compte. Inventaire de tous les sites
    (manuel, guide d'API, quatre catalogues, front) ci-dessous.
  - **M3** — `turnoverGap` par ligne de vente, deux sommes sans compensation (`turnoverTooLow`, `turnoverNotReduced`),
    au dialogue et à sa case à cocher, au PDF, à l'instantané, à l'audit ; `obstacles` (quatorze codes) nomme ce qui
    empêche ou retient la correction. Le chemin n'est donné que pour une facture client retenue par son seul règlement.
  - **L1** — le PDF imprime les lignes non comptées et leurs totaux ; `GET /vat-periods/{year}/{period}/xml` rend `409
    VAT_RETURN_LINES_NOT_COUNTED`, levé par `acknowledgeLinesNotCounted=true`, tracé dans `report.exported` par la même
    fonction que le dépôt. **L4** — `api-external.md` : l'option est refusée en convenu comme en reçu, l'activité
    manquante en convenu seulement, partout dans les mêmes termes.
  - **L2, limite déclarée** — un brouillon créé quand rien ne se corrigeait se confirme encore si un geste devient
    possible ensuite : le dépôt lit les avertissements de l'instantané. Le XML d'un brouillon reste libre.
  - **Montants des tests par HTTP** (`lignes_non_servies_e2e.rs`, chiffre 500 attendu à la main) : correction
    confirmée 62.00 ; facture réglée, règlement annulé 129.02 ; facture rapprochée, rapprochement annulé 129.02 ;
    période verrouillée nommée à côté du geste, puis levée 129.02.
  - **« Aucune » et ses équivalents, verdict par site** :
    | Site | Verdict |
    |---|---|
    | `comptes-prestataires.tex`, *Les refus* (taux, compte) | **corrigé** : plus conseillée ; vente = régler le taux ou le compte |
    | même fichier, *Les limites* | **complété** : une vente laissée sans code ne compte pas au chiffre d'affaires |
    | même fichier, *D'où vient le code*, *L'impôt préalable d'un achat* | décrit le champ, ou un achat : gardé |
    | `reconciliation-bancaire.tex`, *Le code TVA d'une règle* | décrit le champ, renvoie au précédent : gardé |
    | `ecritures-comptables.tex`, ligne de base sur un compte de TVA | un compte de TVA ne porte pas de base : gardé |
    | même fichier, code proposé, assistant, recodage | décrit le champ ; au recodage, retire la ligne de l'envoi : gardé |
    | `plan-comptable.tex` (défauts des comptes), `rapports-comptables.tex` (équivalence, sélecteur) | réglage d'un défaut, non d'une ligne : gardé |
    | autres « Aucune » du manuel (listes vides, messages) | sans rapport avec un code TVA |
    | `api-external.md`, `vatCodeId: null` et `VAT_CODE_KIND_NOT_AUTOMATED` | décrit le contrat, ne conseille rien : gardé |
    | catalogues, `…-vat-kind-not-automated[-generic]`, `…-vat-tax-line-without-base` | **corrigé** : recoder ensuite, l'écriture sans code ne compte pas au décompte |
    | catalogues, `…-vat-code-not-registered` | **corrigé** : société assujettie = régler l'inscription et l'année ; « Aucune » sinon |
    | catalogues, taux et comptes manquants, code inconnu, inactif, codes mêlés, non valide pour la méthode | déjà borné à une opération sans TVA : gardé |
    | catalogues, `…-base-line-on-vat-account`, `…-sale-code-on-expense-debit`, impôt préalable, achats | compte de TVA, charge ou achat, jamais une vente : gardé |
    | `vat-form-line-not-served-gesture-edit-input-tax` (« ou sans code ») | charge d'un achat en méthode simple, aucun montant déclaré : gardé |
    | front | replis français, identiques au catalogue |
  - **Gates de ce commit** : journaux `e869/`. fmt et clippy workspace verts (`bj-fmt`, `bj-clippy`) ; nextest **complète**
    `bj-complet`, 10257 passés sur 10257, 41 ignorés ; E2E partielle `bj-e2e`, 2 / 2. Au front de ce passage
    (`bj-front`), `lint-i18n-ownership` était rouge : l'export XML empruntait une clé de titre à l'écran du dépôt. Clé
    propre ajoutée (quatre langues), puis rejoués sur l'arbre commité : `bk-cible` (`kesh-i18n`, `textes_coherents`,
    `lignes_non_servies_e2e`) 139 / 139, front complet `bk-front` (Vitest 11288 / 11288, 636 fichiers, `check`,
    `lint-i18n-ownership`, `build`), E2E `bk-e2e` 1 / 1. La complète et clippy n'ont pas été rejoués après cet ajout, qui
    ne touche aucun fichier Rust. Un premier ciblé (`bi-cible`) avait quatre rouges, dus à la lecture de l'apostrophe
    et du tiret dans le texte extrait du PDF par les tests. Captures `e869/captures/` : `04-depot-…`, `07-xml-…`,
    `06-pdf-de-la-periode.pdf`. Manuel utilisateur régénéré pour contrôle (`bk-pdf`), 0 « ?? », non commité.
  - **Écart aux consignes** : du code, des catalogues et des textes de ce lot ont été édités par des scripts de
    remplacement exact et par `sed -i`, non par l'outil d'édition ; relus au diff.
- 2026-12-25 — **Temps 2, remédiation de la passe ciblée Pt2p3** (`86-9-review-pt2p3.md`, 0/0/1/7). Édité par l'outil
  d'édition.
  - **M1** — un conseil retiré : pour une acquisition, une correction ou une ligne de TVA sans base, le refus d'une
    acceptation ne dit plus « Aucune », puis recoder (aucun test ne mène ce geste au bon montant) ; il dit seulement
    qu'une écriture sans code ne compte pas au décompte. Quatre catalogues et trois replis. Le verdict « corrigé :
    recoder ensuite » de l'entrée précédente, pour ces trois clés, ne vaut plus. Le test d'inventaire de « Aucune »
    les exige désormais sans elle.
  - **L1** — la concordance ne dit plus « avertissement bloquant » d'une ligne qui se confirme (quatre catalogues, repli,
    guide d'API, manuel, doc-comment de `MotifNonCompte`) ; l'E2E le contrôle (capture `08-concordance-…`).
  - **L2** — en méthode effective, les deux totaux disent des ventes TVA comprise (`…-total-too-low-gross`,
    `…-total-not-reduced-gross`), à l'écran comme au PDF.
  - **L3** — le chemin d'une facture réglée n'est servi que pour un seul règlement unitaire qui ne règle qu'elle ; sinon
    l'empêchement neuf `invoice_settled_jointly` (plusieurs règlements, ou règlement groupé) et la seule vérification.
    Test par HTTP neuf : facture réglée en deux fois, 500.00 puis 581.00 ; 62.00 dus ; omission 1'081.00.
  - **L4** — « Kesh refusera » devient « Kesh peut refuser » (un gel des seuls montants admet un recodage), dit après
    l'empêchement. **L5** — `provider-vat-account-missing-recoverable` borne « Aucune » à un achat dont l'impôt préalable
    ne se déduit pas (quatre catalogues, repli).
  - **L6, non corrigé** — la facture fournisseur annulée : son écriture d'achat est contre-passée, d'où `entry_fixed`,
    qui dit vrai ; achat et annulation se compensent. « Repasser en brouillon » les supprime tous deux, mais conseiller de
    revalider une facture annulée serait faux, et aucun test ne prouve un autre geste. Laissé à l'orchestrateur.
  - **L7, hors du lot** — le chevauchement des en-têtes de la section II du PDF vient de `dessiner_section_impot`, que ce
    lot ne touche pas.
  - **Gates de ce commit** : `bl-fmt` et `bl-clippy` (workspace) verts ; nextest complète `bl-complet` 10258/10258, 41
    ignorés ; E2E partiel `bl-e2e` 2/2 (`vat-lines-not-counted`, `vat-form-net-tax-rate`). Front `bl-front` : trois tests
    Vitest rouges, qui attendaient les anciens textes (M1, L2) ; assertions et montages corrigés, sans toucher la
    production, puis front complet rejoué, `bm-front` : `check`, `lint-i18n-ownership`, `build` verts, Vitest 11289/11289
    (636 fichiers). PDF du manuel non reconstruit pour ce lot ; E2E complet non lancé.
- **Revue Pt2p4, ciblée sur la remédiation de la Pt2p3 (2026-12-25)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW ; tous
  traités, avec l'en-tête du PDF laissé hors du lot à la Pt2p3.
  - **M1** — `comptes-prestataires.tex`, *Les limites* : l'acquisition et la correction ne sont plus dites « à coder
    ensuite par le recodage » ; le texte dit qu'une écriture sans code ne compte pas au décompte. « recodage »,
    « recodez », « se codent ensuite » relus dans `docs/manual/` et `api-external.md` : aucun autre site du symptôme.
  - **Règlement groupé** — test HTTP d'un rapprochement de deux factures : `invoice_settled_jointly` sur les quatre
    lignes, 62.00 dus, 2'162.00 omis. Un tel règlement remplit à la fois les deux conditions du SQL (ligne propre,
    écriture qui règle une autre facture) : retirer les deux rougirait le test, en retirer une seule, non.
  - **Totaux en méthode effective** — test HTTP d'une vente au code d'activité dans un exercice clos : refus, trace et
    PDF chiffrent 1'000.00, le PDF dit les ventes TVA comprise, à la ligne comme au total.
  - **Facture fournisseur annulée** — l'achat et sa contre-passation, de même date, portent l'empêchement neuf
    `supplier_invoice_cancelled` ; le message dit qu'ils se compensent et qu'il n'y a rien à corriger, sans vérification
    demandée ni montant. Une contre-passation d'une autre date garde l'ancien message. Le dépôt demande toujours de
    confirmer ces lignes. Tests HTTP et Vitest. Ceci remplace le « non corrigé » de L6 à la Pt2p3.
  - **En-têtes de la section II du PDF** — chacun passe à la ligne dans sa colonne (`en_tete_de_colonnes`) ; test de
    non-chevauchement aux libellés français et allemands ; captures avant et après.
  - **Rédaction** — l'espace de `const li = screen` ; « 500 de 62.00 » corrigé à l'entrée Pt2p3.
  - **Gates de ce commit** : `bn-fmt` et `bn-clippy` (workspace) verts ; nextest complète `bn-complet` 10262/10262, 41
    ignorés ; front complet `bn-front` vert, Vitest 11290/11290 (636 fichiers). E2E partiel `bn-e2e` : 1 rouge sur 2,
    `vat-form-net-tax-rate` cherchait « TVA comprise » d'un seul bloc dans le PDF ; assertion adaptée au passage à la
    ligne, puis les deux specs rejouées : `bo-e2e` 2/2. PDF du manuel non reconstruit ; E2E complet non lancé.
- **Revue Pt2p5, ciblée sur la remédiation de la Pt2p4 (2026-12-25)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW ; tous
  traités.
  - **M1** — `supplier_invoice_cancelled` n'est servi que si l'achat et sa contre-passation sont encore en miroir : à
    chaque position, même compte, débit et crédit échangés, mêmes code, rôle, activité et base déclarée de TVA, et
    aucune ligne de plus d'un côté. Sinon l'ancien message, qui renvoie à la vérification. Test HTTP : les codes de la
    seule contre-passation retirés par `PATCH …/line-attributes`.
  - **L1** — test HTTP d'une contre-passation d'une autre date (posée par SQL) : `entry_fixed` sans
    `supplier_invoice_cancelled`. L'entrée Pt2p4 disait ce cas testé ; il ne l'était pas.
  - **L2** — la condition « l'écriture règle une autre facture », jamais vraie sans la ligne propre, est retirée. Test
    HTTP d'un groupe d'une seule facture avec un écart (1'081.00 dus, 1'080.00 reçus). Le texte de
    `invoice_settled_jointly` nomme l'écart et les frais de rappel (quatre catalogues, repli, guide d'API, manuel).
  - **Mutation** (`bp-mutation`, puis code restauré, empreinte identique) : miroir, date et ligne propre neutralisés
    ensemble, 4 rouges sur 24 — le recodage d'un seul côté, l'autre date, la facture seule avec écart et le groupe de
    deux factures —, chacun sur l'empêchement attendu.
  - **Gates de ce commit** : `bq-fmt` et `bq-clippy` (workspace) verts ; nextest complète `bq-complet` 10265/10265, 41
    ignorés ; front complet `bq-front` vert, Vitest 11290/11290 (636 fichiers) ; E2E partiel `bq-e2e` 2/2
    (`vat-lines-not-counted`, `vat-form-net-tax-rate`). PDF du manuel non reconstruit ; E2E complet non lancé.
- 2026-12-25 — **Clôture du temps 2.** Statut `review`. Revue Pt2p6, ciblée sur la remédiation de la Pt2p5
  (`86-9-review-pt2p6.md`, hors dépôt) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW ; la boucle est close. Les deux LOW sont
  corrigés, sans toucher au code de production.
  - **Trend des passes** (CRITICAL/HIGH/MEDIUM/LOW) — temps 1 : P1 0/0/3/5, P2 ciblée 0/0/0/3 ; temps 2 : Pt2p1
    0/1/2/3, Pt2p2 0/0/3/4, Pt2p3 0/0/1/7, Pt2p4 0/0/1/5, Pt2p5 0/0/1/2, Pt2p6 0/0/0/2.
  - **L1** — `rapports-comptables.tex` : « par un rapprochement groupé, même d'une seule facture (avec un écart ou des
    frais de rappel) » ; le rapprochement unitaire, qui porte aussi écart et frais, garde son chemin. L'ancienne
    formulation n'est dans aucun autre manuel, et le guide d'API disait déjà « règlement groupé ». Les catalogues et le
    repli gardent « un rapprochement qui porte un écart ou des frais de rappel », vrai là où il s'affiche.
  - **L2** — test HTTP `une_annulation_recodee_vers_un_code_compte_ne_se_compense_plus` : la base de la seule
    contre-passation recodée vers `APSETRM`, que la TDFN compte ; l'impôt sur les acquisitions entre au décompte, et la
    ligne restante porte `entry_fixed` seul. Non vu rouge : il protège un comportement déjà en place depuis la Pt2p5.
  - **Date du jour** — le test 86-3b de `vat-tdfn-saisie.spec.ts` se sautait du 1er au 3 janvier ; il se joue dans
    l'année écoulée, à des dates fixes (10 et 11 juin), sans `skip`. **Liste contrôlée** (lignes ajoutées depuis
    `4e819d9b0`, `grep` de `now(`, `Utc::`, `Local::`, `today`, `Date.now`, `new Date`, `horloge`, sans résultat) :
    `lignes_non_servies_e2e.rs` (horloge réglée au 15.7.2026, dates écrites), `services_motif.rs`,
    `vat_form_simple_tests.rs`, `vat_returns_tests.rs`, `pdf/vat_form/tests.rs` ; Vitest `failed-proposal-label`,
    `VatFormWarnings.tdfn`, `VatFormXmlExport`, `impot-prealable-tdfn`, `line-not-served`, `vat-xml.api`,
    `VatReturnFileDialog`, `i18n-keys` ; E2E `vat-form-net-tax-rate`, `vat-lines-not-counted` (année écoulée, premier
    semestre, clos dès le 1er janvier). Aucune ne dépend du jour où elle tourne ; lecture statique, aucun gate joué
    sous une autre date.
  - **Revue des AC** :
    | AC | État | Preuve |
    |---|---|---|
    | AC-1 à AC-3 | tenu | entrée du temps 1 et liste triée de la remédiation P1 |
    | AC-4 | tenu, avec un écart | trois retenues ; la validation ciblée de la section D a été remplacée, après coup, par la revue P1 |
    | AC-5 | sans objet | aucune trace d'une liste du mainteneur au dossier de l'epic : aucune issue prise (C-9-7) |
    | AC-6, AC-7 | tenu | entrée « Temps 2, reste » |
    | AC-8 | **partiel** | les limites sont au manuel ; leurs numéros d'issue manquent (AC-13 à AC-14 bis) |
    | AC-9 à AC-11 | tenu | même entrée ; R-1 : `conformite-legale-suisse.tex:135` ; PDF de contrôle `e869/pdf1.log` |
    | AC-12 | tenu | même entrée ; R-21a |
    | AC-13, AC-14, AC-14 bis | **non tenu** | issues à vérifier ou à ouvrir par qui a l'accès ; textes prêts, hors dépôt |
    | AC-15 | tenu | même entrée |
    | AC-16 | tenu | trois fiches `moved` ; les occurrences sans « ex- » relues : historique, Change Logs et citations |
    | AC-17 | **partiel** | sections écrites ; notes de remise à déposer et numéros d'issue manquants. Au code : `vat_lines_documents.rs:241` (`ServiParTdfn`), `:260`, `:278`, `:322`, `helpers.rs:141`, `diminutions_tva.rs:100`, `:112`, `:388` ; `RaisonNonServi` n'a plus que `Received` |
    | AC-18 | **partiel** | notes assemblées au fichier d'epic ; numéros d'issue manquants |
    | AC-19 | tenu | D-1 à D-3 : tests et mutations A à I ; écran, manuel, captures et E2E au temps 2 |
    | AC-20 à AC-22 | tenu | recompte ci-dessous |
    | R-1, R-13a, R-21a | tenu | `conformite-legale-suisse.tex:135` ; `rapports-comptables.tex:547` ; guide d'API |
  - **Recompte** — 114 migrations = 114 lignes du tableau = les deux totaux ; `sitesTotal` 6012. Aucun mot-clé de
    fermeture dans les messages de `<base-86>..HEAD` ni de la préparation. Termes interdits : aucun dans les lignes ni
    les messages des commits de cette story depuis `4e819d9b0`, ni dans ce lot. Sur `<base-86>..HEAD` entier, le `grep`
    n'est pas vide : la reprise de `main` y apporte des chemins de poste et des lignes d'attribution qui ne sont pas de
    l'epic ; en premier parent, seul `ea891a796`, déjà déclaré. La référence fausse de `5d33dd439` reste à écarter du
    message de fusion et de la PR.
  - **Gates de ce lot** (`br-*`) : fmt et clippy (workspace) verts ; nextest **ciblée** 102/102
    (`lignes_non_servies_e2e`, `textes_coherents`) ; Vitest **ciblé** 704/704 (51 fichiers) ; E2E partiel 3/3
    (`vat-tdfn-saisie`, `vat-lines-not-counted`) ; PDF des manuels d'utilisation et d'administration : 0 « ?? », la
    phrase neuve présente, PDF remis à leur état commité. La dernière nextest complète et le dernier front complet sont
    ceux de `12d646dd1` (`bq-*`) : aucun code de production n'a changé depuis.
  - **Reste** — T7 et les numéros d'issue ; T8, notes de remise ; T11, la nextest complète et le front complet non rejoués
    sur ce lot de tests ; T12, gates de fin d'epic (gate de CI, E2E complet, montée de version), non joués.
- 2026-12-25 — **Fin d'epic : fusion, revue d'intégration, gates.** Fusion de `story/86-9-solde` (`5c6eaa50c`) dans
  `epic/tva-6-tdfn` : `14ddf7634`, sans conflit. Revue d'intégration (`done/integ-9.md`) 0/0/1/3, rien en production :
  M-1, L-1, L-2 (notes de version) corrigés en `d57c38d6b`, passe ciblée 0/0/0/1 (registre Q-5b-P5a annoté,
  `4c01aa2a5`) ; L-3 en `eadd0daaa` (« Aucune » réservé à un achat ordinaire, 4 locales et un repli), passe ciblée
  0/0/0/0. **Gates de fin d'epic au `14ddf7634`** (`kesh-gate-logs/epic-tva/epic-86/e86epic/fin1/`) : fmt et clippy
  (workspace) verts ; nextest complète **10266/10266**, 41 ignorés ; XSD eCH-0217 **4/4** ; front complet vert (check,
  lint-i18n-ownership, Vitest, build) ; `scripts/gate-ci.sh` **10288 passés, 0 échec, 45 ignorés** ; E2E complet fr_CH
  **897 passés, 7 échecs — les sept de la KF-029 (#97), liste de `docs/testing.md`** — 28 ignorés, sous
  `RUST_LOG=info,sqlx::pool=debug` (consigne #1666 : aucune « pool timed out » au journal du backend, aucun relevé) ;
  `vat-tdfn-saisie.spec.ts` au **2027-01-07** sous libfaketime, sonde d'horloge d'abord : vert. **Textes d'`eadd0daaa`** :
  front complet vert sur ce commit ; la nextest n'y a pas été rejouée (textes seulement) — ils sont couverts par les
  suites de la branche commune `epic/tva-tdfn-et-recu`, qui reprend ce commit et les rejoue toutes. Non joués ici :
  recette de montée de version et suites entières sous date décalée (jonction des Epics 86 et 87). **Restent, sans
  bloquer l'epic** : les numéros des issues de limite (AC-8, AC-13 à AC-14 bis, AC-17, AC-18), à reporter à la jonction
  par le coordinateur. Story `done`.
- 2026-12-25 — **À la jonction des Epics 86 et 87** (branche `epic/tva-tdfn-et-recu`), ce qui ne dépend ni des numéros
  d'issue ni des gates finaux : **AC-8** — le paragraphe des limites renvoie, pour les pièces en attente au passage à la
  TDFN, à `sec:recu-limites` ; aucune autre limite changée, la TDFN en contre-prestations reçues reste non servie
  (`vat_form.rs`, `motif_d_indisponibilite`). **AC-17** — ex-86-8 : l'Epic 87 ne l'a pas prise (son C-0-19), l'encadré, le
  registre et le fichier d'epic le disent ; un point transmis de plus (extinction des pièces en attente, art. 107 OTVA) ;
  les trois notes de remise sont rédigées, à déposer par le coordinateur. **AC-18** — les notes de version des deux
  epics accordées : la TDFN en contre-prestations reçues rend `consideration_not_served`, le taux forfaitaire
  `method_not_served` ; le manuel d'administration n'a qu'une section pour la release commune, trois migrations. **AC-20**
  recompté : 115 migrations = 115 lignes du tableau = les deux totaux (14 `yes`, 101 `tracked-by-sqlx`, 0 `no`) ;
  `sitesTotal` 6312. **Restent** : les numéros des issues de limite (AC-8, AC-13 à AC-14 bis, AC-17, AC-18) et les gates
  finaux de la branche commune.
- 2026-12-26 — **Numéros d'issue reportés** (AC-8, AC-13 à AC-14 bis, AC-17, AC-18) : #2264 (taux net annuel, taux
  forfaitaire non servi, activité des exportations), #2024 (collectivités publiques et fondations, déjà ouverte), #2254
  (changement de méthode), #2258 (écriture du décompte) aux notes de version de l'epic, à `docs/api-external.md` et aux
  fiches sorties. **Écart assumé** : le manuel nomme les limites sans numéro, comme le veut `guide-de-redaction.md` § 13,
  règle plus récente que les AC-8 et AC-13. Les gates finaux de la branche commune ont tourné le même jour.
