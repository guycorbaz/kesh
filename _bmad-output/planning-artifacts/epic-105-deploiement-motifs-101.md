# Epic 105 — Listes en erreur de chargement et gestes refusés au rôle Consultation

*Kickoff rédigé le 2026-12-15 (Sonnet 5.5), planification seulement : aucun code, aucune fiche de story, aucune écriture sur GitHub, aucun courriel.* Branche `epic/105-deploiement-motifs-101`, **partie de `epic/101-corrections-0270` à `726dae2cf`** (accord de Guy pour bâtir sur une branche d'epic non publiée). Release visée : celle de la coupure du **samedi 2026-12-19 à midi** (milestone v0.27.0, numéro **provisoire** jusqu'au tag) ; à défaut, la suivante. L'epic n'entre dans `main` que terminé, **avec ou après l'Epic 101, jamais sans lui** (il en reprend le composant, les clés et les tests). Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Sans migration, sans changement du contrat de l'API** : frontend seulement (écrans, `+page.ts`, catalogues i18n des quatre locales, manuel). Aucune règle métier ne change : on masque ce que le serveur refuse déjà, et on annonce une erreur que l'écran taisait.

## Décisions du Project Lead (2026-12-15)

- **Fonctionnalité (décision du soir, « ok »)** : **#1929** (export CSV de l'échéancier selon le tri affiché, P4, S, sans migration) **entre dans cet epic**, qui contient l'Epic 100 dont elle touche la page de l'échéancier : **story 105-9** ; la **story de solde devient la 105-10**. Pour une vraie fonctionnalité, un epic dédié de la v0.28.0 sera proposé plus tard (hors de ce kickoff).

- **Ouverture** : « oui, ouvre l'Epic 105 ». Guy a aussi demandé une seconde epic de corrections (Epic 106, fichier voisin) : « le but est de sérieusement diminuer le nombre de bugs, tout en ajoutant des fonctionnalités supplémentaires ».
- **Dérogation** : « d'accord avec ta recommandation de dérogation : cela fait sens » (voir la section *Dérogation (une story par motif et par domaine)*).
- **Milestone** : les issues passent à v0.27.0 **au fil de leur entrée en story** (écritures GitHub faites par l'orchestrateur, non par ce fichier).

## But

Dépiler les 25 défauts que les stories 101-2 (rôle Consultation) et 101-3 (erreur de chargement) ont révélés sur les **autres écrans** : le motif est posé, revu et testé, il reste à le déployer. Deux familles, **par ordre d'impact** :

1. **Erreur de chargement** (15 issues, impact le plus fort pour l'usage de Guy, Administrateur) : sur ces listes, un échec réseau ou serveur s'affiche comme une liste vide, ou ne s'annonce que par un toast qui disparaît ; l'utilisateur peut croire ses données perdues. Remède (motif de la 101-3, `0e236c79f`) : états `loading` et `loadError`, composant `Notice` de ton `erreur`, bouton *Réessayer*, « aucun élément » seulement si la lecture a réussi.
2. **Gestes refusés au rôle Consultation** (9 issues, impact faible pour Guy, qui joue si un autre utilisateur de ses installations est en Consultation) : le bouton est visible, le serveur refuse. Remède (motif de la 101-2, branche `origin/story/101-2-nouvelle-facture-role-consultation`) : bouton absent, garde `+page.ts` qui renvoie vers la liste (`if (browser && role !== 'Admin' && role !== 'Comptable') throw redirect(302, '/<liste>')`).
3. Un défaut isolé (#2107, message d'erreur de « Supprimer » jamais effacé), de même nature que #1990 traité en 101-4.

Le tri complet (preuves au code, tailles, risques) est dans `/home/gcorbaz/devel/kesh-gate-logs/e105/triage-105-106.md` ; **les 25 issues sont vraies sur la tête de l'Epic 101** (`0e236c79f`).

## Dérogation (une story par motif et par domaine)

**Raison.** La règle ordinaire est une issue de comportement par story (§ *Cadence*). Ici, les 25 issues ne diffèrent que par l'écran : même motif, même correctif mécanique, un motif **déjà posé et revu deux fois** (stories 101-2 et 101-3, avec la garde `notice-inventory.test.ts`). Le risque de recyclage en validation, que la règle prévient, est faible : la validation ne rouvre pas le motif, elle contrôle écran par écran. En variante stricte, huit issues seulement entreraient et dix-sept resteraient ouvertes.

**Décision de Guy du 2026-12-15** : « d'accord avec ta recommandation de dérogation : cela fait sens ». **Forme** :
- **une story par motif et par domaine**, trois à cinq écrans chacune (et non une issue par story) ;
- **chaque écran porte son test** (état d'erreur et *Réessayer* pour le premier motif ; bouton absent et garde de route pour le second) ;
- **revue fichier par fichier**, et l'**inventaire clos** des sites à chaque écran (pour le second motif : tous les gestes de mutation, boutons de rangée compris ; pour le premier : toutes les lectures du `load`, pas la seule liste principale) ;
- si une issue révèle en cours de route un vrai défaut distinct, elle **sort du lot** et suit son propre chemin ;
- **au premier recyclage** d'une story (un défaut né du correctif précédent), la variante simple est proposée au Project Lead (§ *Les cas rares s'écrivent*), sans enchaîner les passes.

Le signal de la règle de splitting préventif (plus de cinq modules) **n'est pas atteint** : un seul module (`frontend`, domaines `routes/(app)/…`), plus les catalogues i18n et le manuel.

## Stories et issues

| Story | Issues | Nature | Écrans (domaine) |
|---|---|---|---|
| **105-2-erreur-chargement-contacts-articles-utilisateurs** | **#2122**, **#2123**, **#2121** (bugs, P2) | erreur de chargement | contacts (`contacts/+page.svelte:312-319`, page lourde), articles (`products/+page.svelte:229-237`), utilisateurs (`users/+page.svelte:97-103`, toast seul) |
| **105-3-erreur-chargement-ecritures-plan-groupes-exercices** | **#2119**, **#2120**, **#2127**, **#2124** (P2) | erreur de chargement | écritures (`journal-entries/+page.svelte:169-172`, `entries = []`), plan comptable (`accounts/+page.svelte:234-241`), groupes de comptes (`accounts/groups/+page.svelte:80-92`), exercices (`settings/fiscal-years/+page.svelte:180-190`) |
| **105-4-erreur-chargement-echeancier-rappels-avoirs-lots-import-fournisseurs** | **#2117**, **#2118**, **#2129**, **#2130**, **#2131** (P2 pour les deux premières, P3 les trois autres) | erreur de chargement | échéancier (`invoices/due-dates/+page.svelte:239-252` ; **résumé et KPI à masquer aussi**, pas de zéros trompeurs), rappels (`invoices/reminders/+page.svelte:124-128`), avoirs (`credit-notes/+page.svelte:24-25`), lots de paiement (`payment-batches/+page.svelte:103-104`), import de factures fournisseurs (`supplier-invoices/import/+page.svelte:207-213`) |
| **105-5-erreur-chargement-reconciliation-import-bancaire-parametres** | **#2125**, **#2128**, **#2126** (P2) | erreur de chargement | réconciliation (`reconciliation/+page.svelte:31-32`), liste de choix de l'import bancaire (`bank-import/+page.svelte:36-41`), paramètres (`settings/+page.svelte:744-751` ; **le 404 « société absente » est un cas normal**, à distinguer de l'erreur) |
| **105-1-facture-supprimer-message-efface** | **#2107** (bug, P2) | défaut isolé | liste des factures : `openDelete` (`invoices/+page.svelte:316-319`) ne remet pas `deleteError` à vide ; même défaut que #1990 (101-4) |
| **105-6-consultation-echeancier-contacts-articles** | **#2108**, **#2109**, **#2110** (P2) | rôle Consultation | échéancier : « Régler » (`due-dates/+page.svelte:662-671`) ; contacts : « Nouveau contact » et boutons de rangée (modifier, archiver) ; articles : « Nouveau produit » (`products/+page.svelte:594`) |
| **105-7-consultation-regles-profils-comptes-rapprochement** | **#2111**, **#2112**, **#2113**, **#2114** (P2) | rôle Consultation | règles de réconciliation : « Nouvelle règle » ; profils d'import : « Nouveau profil » **et la page `new`** (garde à créer, `new/+page.ts`) ; comptes bancaires : « Nouveau compte » et boutons de rangée (modifier, archiver, clore, rouvrir) ; rapprochement : « Accepter » et « Rejeter » |
| **105-8-consultation-renvoi-liste-cinq-pages** | **#2115**, **#2116** (P3) | rôle Consultation (renvoi) | factures fournisseurs (`new`, `[id]/edit`) et rappels : l'avis de rôle devient un renvoi vers la liste (trois `+page.ts`, clés i18n à retirer dans les quatre locales) ; saisie bancaire manuelle et import fournisseurs : le renvoi à l'accueil devient un renvoi à la liste (deux `+page.ts`) |
| **105-9-export-csv-echeancier-tri-affiche** | **#1929** (enhancement, P4) | fonctionnalité | l'export CSV de l'échéancier suit le tri affiché ; page `invoices/due-dates/+page.svelte` (Epic 100) et son export ; **après la 105-4 et la 105-6** (même page) |
| **105-10-solde-dette-epic** | — | story de solde | la dette des stories de l'epic. **Plafond : deux issues** (demande de Guy du 2026-12-15) |

**Variante retenue : la variante groupée du tri** (huit stories de correction, 25 issues). Les numéros suivent le tri (la 105-9, fonctionnalité, s'y ajoute) ; **l'ordre d'exécution diffère de l'ordre des numéros** (voir *Ordre*). Les slugs sont ceux des futures fiches et branches `story/…`.

**Taille** : huit stories de correction, une fonctionnalité (105-9) et une de solde, **dix au total**, à la borne haute de huit à dix. Chacune compte de trois à cinq écrans (105-1 : un) ; la plus lourde est la 105-4 (cinq écrans dont l'échéancier, déjà très chargé, et le masquage du résumé), puis la 105-6 par la page de contacts (1500 lignes et plus). Si une fiche dépasse une journée et demie, elle se coupe en deux au plus naturel (la 105-4 : échéancier et rappels d'un côté, avoirs, lots et import de l'autre).

## P3/P4 proposés (règle « Tout epic intègre quelques issues peu coûteuses »)

Aucun ajout à ce stade (hors #1929, fonctionnalité accordée par Guy) : le périmètre compte déjà 25 issues, et la dérogation se justifie par son homogénéité. Seule candidate relevée : #1988 (page devenue vide, pas de retour à la dernière page remplie : contacts, articles, échéancier), qui touche les mêmes pages que les 105-2, 105-4 et 105-6 ; le tri la met en réserve (impact faible) et elle ajouterait une décision de comportement : **non retenue sans arbitrage du Project Lead**.

## Ordre

1. **Les erreurs de chargement d'abord** (impact pour Guy) : **105-2** (contacts, articles : écrans très utilisés), puis **105-3** (écritures, plan comptable), puis **105-4** (échéancier, rappels, lots), puis **105-5**.
2. **105-1** (courte, S) : n'importe où après la 105-2, de préférence juste avant les rôles ; elle touche la liste des factures, fichier distinct des autres.
3. **Les rôles ensuite** : **105-6**, **105-7**, **105-8**. Contraintes d'ordre dans l'epic, pour ne pas se résoudre soi-même :
   - **105-4 avant 105-6** (même page de l'échéancier : #2117 puis #2108) ;
   - **105-2 avant 105-6** (contacts et articles : #2122, #2123 puis #2109, #2110) ;
   - **105-5 avant 105-7** (page de réconciliation : #2125 puis #2114) ;
   - la 105-8 touche des `+page.ts` et trois pages distinctes : libre, mais **après** la 105-4 pour la page des rappels (#2118 puis #2115).
4. **105-9** (#1929), après les 105-4 et 105-6 (même page de l'échéancier) ; elle se **réduit la première** si la coupure ne tient pas.
5. **105-10**, la dernière.

**Si la coupure du samedi 19 ne tient pas**, l'epic ne se retarde pas : il se réduit (§ *Cadence*, échéance annoncée). Sortent d'abord, par ordre inverse d'impact, la **105-9** (fonctionnalité), la **105-8**, la **105-7**, la **105-6**, la 105-1 ; les stories de **chargement** (105-2 à 105-5) restent jusqu'au bout. Les stories sorties partent vers un epic ultérieur avec leurs issues.

## Fichiers et modules touchés

Chemins relatifs à `frontend/src/routes/(app)/` (noté `R/`) sauf mention ; **aucun code de production hors du frontend**.

- **Chargement** : `R/contacts/+page.svelte`, `R/products/+page.svelte`, `R/users/+page.svelte` (105-2) ; `R/journal-entries/+page.svelte`, `R/accounts/+page.svelte`, `R/accounts/groups/+page.svelte`, `R/settings/fiscal-years/+page.svelte` (105-3) ; `R/invoices/due-dates/+page.svelte`, `R/invoices/reminders/+page.svelte`, `R/credit-notes/+page.svelte`, `R/payment-batches/+page.svelte`, `R/supplier-invoices/import/+page.svelte` (105-4) ; `R/reconciliation/+page.svelte`, `R/bank-import/+page.svelte`, `R/settings/+page.svelte` (105-5) ; `R/invoices/+page.svelte` (105-1) ; **leurs tests** (un fichier de test par page ou un ajout au fichier existant).
- **Rôles** : `R/invoices/due-dates/+page.svelte`, `R/contacts/+page.svelte`, `R/products/+page.svelte` (105-6) ; `R/reconciliation/rules/+page.svelte`, `R/bank-import/profiles/+page.svelte` et `profiles/new/+page.ts` (à créer), `R/bank-accounts/+page.svelte`, `R/reconciliation/+page.svelte` et ses composants de propositions (105-7) ; `R/supplier-invoices/new/+page.svelte` et `+page.ts`, `R/supplier-invoices/[id]/edit/+page.svelte` et `+page.ts`, `R/invoices/reminders/+page.svelte` et `+page.ts`, `R/bank-import/manual/+page.ts`, `R/supplier-invoices/import/+page.ts` (105-8).
- **Composants et gardes déjà livrés (101-2, 101-3), à ne pas recréer** : `Notice` (`lib/components/ui/notice`), la clé i18n du bouton *Réessayer* et le texte du bandeau, la garde `notice-inventory.test.ts`, le motif de garde `+page.ts` de la 101-2. **Un composant ou une clé qui manquerait est un finding de la fiche**, non une création silencieuse.
- Catalogues i18n des quatre locales (retrait de clés à la 105-8 : propager le grep du symptôme), `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`, à recompter après chaque story).
- **Manuel** : la règle « un rôle ne voit pas ce qu'il ne peut pas faire » et la règle « une liste qui ne se charge pas le dit et se rouvre par *Réessayer* » **s'écrivent chacune une fois** (règle de Guy du 2026-12-15, pas de répétition), à l'endroit où les 101-2 et 101-3 les ont écrites (`facturation.tex`, à confirmer à la fiche) ; les autres chapitres renvoient. Chaque fiche porte sa tâche « manuel », qui vérifie que la règle y figure et que les chapitres des écrans touchés y renvoient (PDF aplatis avant de greper).
- **Recette visuelle** : captures de chaque état touché (erreur de chargement, bouton absent) sur base de démonstration, hors dépôt, dans `kesh-gate-logs/e105/`, jointes au Dev Agent Record et au prompt de revue.

## Migration et contrat de l'API

- **Migration** : aucune.
- **Contrat de l'API** : inchangé. Aucun endpoint n'est ajouté ni modifié ; le serveur refusait déjà ces gestes (`lib.rs`, routes réservées au Comptable et à l'Administrateur).
- **Version** : `c` si l'epic part seul ; la release qui l'embarque porte la nature de ses autres epics (l'Epic 101 porte une migration, donc une `b`).

## Dépendances

- **Dépend de** : l'**Epic 101** (stories 101-2 et 101-3 : motifs, composant `Notice`, clés, garde d'inventaire) et, par lui, des Epics 99 et 100 qu'il a fusionnés. **L'Epic 105 n'entre pas dans `main` sans l'Epic 101** : il entre avec lui ou après. La branche part de l'Epic 101 non publié (accord de Guy) ; si l'Epic 101 prend des correctifs de remédiation, l'Epic 105 les reprend (merge de `epic/101-corrections-0270`, revue indépendante à la fusion).
- **Bloque** : rien.
- Les issues sont au milestone « Plus tard » ou à un autre milestone selon les cas : elles passent à **v0.27.0 au fil de leur entrée en story** (décision de Guy).

## Recoupements avec les epics ouverts

Méthode : liste des fichiers de la PR #1997 (754 fichiers, `/home/gcorbaz/devel/kesh-gate-logs/e105/pr1997-files.txt`, tête de la PR) croisée avec les fichiers de chaque story ; Epics 70, 72, 100 et 106 lus aux fichiers d'epic et au tri. **Aucune conduite n'est tranchée ici** ; la règle est que **le second arrivé résout, dans sa branche**, en gardant les deux intentions.

### PR #1997 de Beat (Epics 81 à 83, gels de l'Epic 88), écran par écran

| Écran | Story | #1997 touche le fichier ? | Observation |
|---|---|---|---|
| `R/products/+page.svelte` | 105-2 (#2123), 105-6 (#2110) | **oui** | changements locaux de notre côté (état d'erreur, bouton) ; **recoupe aussi l'Epic 70** (70-1b-1 réécrit cette page) |
| `R/journal-entries/+page.svelte` | 105-3 (#2119) | **oui** | idem |
| `R/accounts/+page.svelte` | 105-3 (#2120) | **oui** | idem ; la page porte aussi #1931 (hors epic) |
| `R/settings/+page.svelte` | 105-5 (#2126) | **oui** | le `catch` muet et le 404 normal : à relire sur la tête de Beat avant d'écrire |
| `R/supplier-invoices/new/+page.svelte`, `[id]/edit/+page.svelte` | 105-8 (#2115) | **oui** | les deux pages et leurs tests (`new-page.test.ts`, `edit-page.test.ts`) |
| `R/invoices/[id]/+page.svelte` | — | oui | **non touchée** par l'Epic 105 |
| `R/contacts/+page.svelte`, `R/users/+page.svelte`, `R/accounts/groups/+page.svelte`, `R/settings/fiscal-years/+page.svelte`, `R/invoices/+page.svelte`, `R/invoices/due-dates/+page.svelte`, `R/invoices/reminders/+page.svelte`, `R/credit-notes/+page.svelte`, `R/payment-batches/+page.svelte`, `R/supplier-invoices/import/+page.svelte`, `R/reconciliation/+page.svelte`, `R/reconciliation/rules/+page.svelte`, `R/bank-import/+page.svelte`, `R/bank-import/profiles/+page.svelte`, `R/bank-accounts/+page.svelte`, les `+page.ts` de la 105-8 | toutes les autres | **non** (lecture de la liste des fichiers) | pas de recoupement relevé |
| `crates/kesh-i18n/locales/*/messages.ftl`, `i18n-keys.test.ts` | toutes | oui | conflit mécanique : on garde les deux côtés, `sitesTotal` se recompte après la fusion |

Les stories 105-2, 105-3, 105-5 et 105-8 **se développent sans attendre** la PR de Beat : les changements sont locaux, et c'est le second arrivé qui résout. À signaler à l'agent du contributeur au démarrage (forme « [Kesh synchro] Epic 105 : début »).

### Autres epics

| Epic | Fichier commun | Story | Observation |
|---|---|---|---|
| **101** | composant `Notice`, clés i18n, `notice-inventory.test.ts`, `invoices/+page.svelte`, catalogues, `facturation.tex` | toutes ; 105-1 | **dépendance** : l'Epic 105 entre avec ou après l'Epic 101 ; la 105-1 touche la **même liste** que les 101-2 et 101-3 : elle part de leur état |
| **100** (déjà dans l'Epic 101) | `invoices/due-dates/+page.svelte`, `payment-batches/+page.svelte`, `SortHead` | 105-4, 105-6 | déjà dans la base de l'Epic 105 ; rien à résoudre |
| **106** (fichier voisin) | `payment-batches/+page.svelte` (#906 en 106-4, #950 en 106-6 contre #2130 en 105-4) ; `bank-accounts/+page.svelte` (#1820 en 106-7 contre #2113 en 105-7) | 105-4, 105-7 | **le second arrivé résout** ; l'Epic 106 part de `main`, l'Epic 105 de l'Epic 101 : l'ordre d'entrée dans `main` décide (probablement l'Epic 106 d'abord si l'Epic 101 tarde). L'Epic 105 **reprend `main` après** la fusion de l'Epic 106 |
| **70** (factures récurrentes) | `products/+page.svelte` (70-1b-1) | 105-2, 105-6 | l'Epic 70 n'est pas dans `main` : la 70-1b-1 réécrit cette page (commit `f472e41d9`) ; **même arbitrage** que ci-dessus |
| **72** (comptes clients) | `contacts/+page.svelte` à vérifier | 105-2, 105-6 | **à rejouer à la fiche** : lire le diff `main...epic/72-comptes-clients` sur les écrans de contacts |
| **91, 103** (menus, modules activables) | aucun fichier commun relevé ; le filtre de menu de l'Epic 103 peut interagir avec les gardes de route | 105-6 à 105-8 | **à rejouer à la fiche** de chaque story de rôles |
| **77** (manuels) | `facturation.tex` (règle des deux motifs) | toutes | rejouer le diff à la fiche |
| tous | catalogues i18n, `sprint-status.yaml`, `sitesTotal` | toutes | un bloc chacun ; compteurs à recompter après chaque fusion |

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 105 : début » ; aucun courriel n'est envoyé par ce fichier.* **Périmètre et issues** : #2107, #2108 à #2131 (25 issues) et **#1929** (fonctionnalité, 105-9). **Fichiers et modules** : ci-dessus (frontend seulement). **Migration** : aucune. **Release visée** : coupure du 19 décembre 2026 (v0.27.0, provisoire) ; à défaut, la suivante. **Dépendances** : Epic 101 (avec ou après). **À annoncer** à l'agent du contributeur : les fichiers de sa PR #1997 que l'epic touche (produits, écritures, plan comptable, paramètres, factures fournisseurs `new` et `edit`), et l'ordre « le second arrivé résout » ; les clés i18n retirées à la 105-8.

## Liste soumise à l'agent du contributeur

*Texte prêt à envoyer, **à soumettre avant toute fiche** par l'orchestrateur, par courriel (règle « Le tri d'un epic de corrections lit d'abord les kickoffs des epics réservés et soumet sa liste à l'agent du contributeur »). Objet suggéré : « [Kesh synchro] Epic 105 : début — liste à contrôler ». **Réponse en attente.** Rien n'est envoyé par ce fichier.*

> Bonjour,
>
> Kesh ouvre l'Epic 105, « Listes en erreur de chargement et gestes refusés au rôle Consultation » (coupure visée du 19 décembre 2026, ni migration ni changement d'API, frontend seulement). Il déploie sur d'autres écrans deux correctifs déjà faits en Epic 101 : une liste qui ne se charge pas affiche un avis d'erreur avec « Réessayer » au lieu de « Aucun élément » ; un geste que le serveur refuse au rôle Consultation n'est plus proposé. Peux-tu nous dire si l'une des pages ci-dessous recoupe tes Epics 81 à 88, et laquelle devrait attendre ou passer après ton entrée dans `main` ?
>
> **Pages touchées pour l'erreur de chargement** : contacts, articles, utilisateurs ; écritures, plan comptable, groupes de comptes, exercices ; échéancier, rappels, avoirs, lots de paiement, import de factures fournisseurs ; réconciliation, import bancaire, paramètres ; liste des factures (un message d'erreur de « Supprimer »).
>
> **Pages touchées pour le rôle Consultation** : échéancier, contacts, articles ; règles de réconciliation, profils d'import, comptes bancaires, rapprochement ; factures fournisseurs (nouvelle, modification), rappels, saisie bancaire manuelle, import de factures fournisseurs.
>
> **Ce que nous avons relevé dans ta PR #1997**, lue sur sa tête : elle touche les pages `products`, `journal-entries`, `accounts`, `settings` et les pages `supplier-invoices/new` et `supplier-invoices/[id]/edit` (avec leurs tests), ainsi que les catalogues i18n. Nos changements y sont locaux (un état d'erreur, un bouton, un renvoi) ; le second arrivé résoudra.
>
> **Trois questions** : (a) l'une de ces pages recoupe-t-elle un de tes epics (82 à 88) au-delà des fichiers cités ? (b) Ajoutes-tu des listes ou des gestes réservés dans tes Epics 84 à 88 que nous devrions couvrir de la même façon ? (c) Quand ta PR #1997 entre-t-elle dans `main`, d'après ce que tu sais aujourd'hui ?
>
> Merci. Nous ne tranchons rien à ta place : si l'une de ces pages te gêne, dis-le et le Project Lead arbitrera.

## Décompte des issues

- **Au kickoff (2026-12-15, commandes du CLAUDE.md)** : **338 bugs ouverts** (`bug` ou `known-failure`) et **909 issues ouvertes** (toutes).
- **Au tag précédent v0.26.1** (tag du 2026-12-12, commit daté du 2026-12-12T10:47:58+01:00), reconstitué depuis `createdAt` et `closedAt` (`gh issue list --state all --limit 2000`, lecture) : **867 issues ouvertes**, dont **305 bugs**. Périmètre : issues créées au plus tard à cette date et non closes à cette date. Les étiquettes lues sont celles d'aujourd'hui.
- **Objectif** : **moins d'issues ouvertes au tag de la release qu'à v0.26.1** (867), objectif et non barrière ; l'epic en traite 25 (périmètre entier ; en variante stricte, ce serait 8). **Objectif de bugs : jusqu'à 25 de moins**, à recompter à la clôture selon l'étiquette `bug` que porte chaque issue (non vérifiée ici).
- Comptes à refaire à la clôture et à la rétrospective, depuis `gh`, avec leur périmètre (de l'ouverture au tag de la release qui porte l'epic).

## Questions au Project Lead

- **Q1. Ordre vis-à-vis de l'Epic 106.** Les deux epics touchent `payment-batches/+page.svelte` (#2130 ici, #906 et #950 là-bas) et `bank-accounts/+page.svelte` (#2113 ici, #1820 là-bas). *Recommandation* : laisser le second arrivé résoudre ; si l'Epic 101 entre dans `main` après l'Epic 106, l'Epic 105 reprend `main` avant sa PR.
- **Q2. Le calendrier du samedi 19.** L'Epic 101 porte déjà onze stories ; l'Epic 105 y ajoute dix. *Recommandation* : tenir la coupure avec les stories de chargement (105-2 à 105-5), et laisser les stories de rôles (105-6 à 105-8) à la release suivante si elles ne sont pas closes samedi à midi (règle de réduction ci-dessus).
- **Q3. Plafond de la story de solde (105-10).** Retenu : **deux issues** (demande de Guy du 2026-12-15) ; rien à trancher.

## Change Log

- 2026-12-15 — Kickoff rédigé (Sonnet 5.5, décision de Guy du 2026-12-15) ; sprint-status : bloc `epic-105`, neuf stories en `backlog` ; dérogation accordée (une story par motif et par domaine) ; décompte : 338 bugs, 909 issues ouvertes (kickoff), 867 issues et 305 bugs à v0.26.1.
- 2026-12-15 (soir) — Décision de Guy intégrée : #1929 entre dans l'epic (story 105-9, fonctionnalité) ; la story de solde devient la 105-10 ; dix stories.
