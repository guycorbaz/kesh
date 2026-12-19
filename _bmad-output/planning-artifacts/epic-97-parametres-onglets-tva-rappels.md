# Epic 97 — Paramètres : les onglets TVA et Rappels

*Créé le 2026-12-06, par sortie de la story 91-1a2 de l'Epic 91 (décision de Guy du 2026-12-06 : « si livré en deux releases, alors deux epics »). Statut : `backlog`. Release visée : **provisoire**, celle qui suit l'entrée de ses dépendances dans `main`. Aucune migration, aucun changement du contrat de l'API.*

> **⚠️ Adresses à revoir (2026-12-06).** `/settings/vat` est la page des réglages TVA par année que crée le contributeur (Epics 81 à 83, avant l'Epic 91) ; il crée aussi `/settings/vat-codes`. La redirection `/settings/vat-rates` → `/settings/vat` est à revoir, et les adresses se soumettent à son agent avant le développement.

## Stories

| Story | Issue | Nombre | Modules (production) |
|---|---|---|---|
| 97-1-onglets-rappels-et-tva (ex-91-1a2) | **#1937** (« Paramètres : onglets TVA et Rappels (suite de #1252) ») | 1 | routes de `(app)` (`settings/vat`, `vat-rates`, `dunning`, `invoicing`, `accounts`), `kesh-i18n` : 2, 4 au plus |

**Total : 1 issue.** Fiche : `_bmad-output/implementation-artifacts/97-1-onglets-rappels-et-tva.md`. Pas de story de solde tant que l'epic ne compte qu'une story ; elle s'ajoute si la validation ou la revue relève de la dette.

## Objet

> **Décisions de Guy du 2026-12-19 (fiche 91-1a1).** La TVA **n'est pas un onglet** (domaine « Exercice et TVA » du menu futur) ; **aucune redirection** `/settings/vat-rates` → `/settings/vat` ; les trois cartes de la TVA restent en bas de Facturation ; **ne reste que l'onglet Rappels** (`/settings/dunning`, sixième onglet), avec le retrait de la seule carte des rappels. Le texte ci-dessous, écrit le 2026-12-06, est caduc là où il dit le contraire.

Les deux derniers onglets du plan de *Paramètres* : **TVA** (`/settings/vat` : taux, et comptes TVA séparés de Facturation) et **Rappels** (`/settings/dunning`), avec la redirection `/settings/vat-rates` → `/settings/vat`, le retrait des deux cartes du bas de l'onglet Facturation, et la réécriture une seule fois des textes « Paramètres → Taux de TVA » et « Rappels débiteurs » (que la 91-1c aura passés en « Paramètres → Facturation » pour l'intervalle) en « Paramètres → TVA » et « Paramètres → Rappels ».

**#1252 est livrée entière par la 91-1a1** (Epic 91) et se ferme avec elle ; #1937 porte la suite.

## Condition

La 97-1 **se valide après l'entrée dans `main`** de :
- l'**Epic 90** (90-3 : page `settings/dunning`) ;
- l'**Epic 89** (89-7 : `settings/vat-rates/`, `vat-rates-page.test.ts`, entrée `ANGLE_MORT_CLE_EN_COLONNE` de `i18n-keys.test.ts`) ;
- le **travail TVA du contributeur** (Epics 81 à 83 : taux et comptes TVA),

**ou sur la branche de release qui les porte** (§ *Planification — Cadence*, « une fiche dont le code change dans un epic qui n'est pas encore dans `main` se valide après son entrée »).

## Dépendances

- **Dépend de** : la 91-1a1 fusionnée (composant `NavTabs`, layout de `/settings/**`, liste des onglets), la 91-1b (droits de lecture par rôle, A3 ; la visibilité des deux onglets suit ses règles), la 91-1c (textes), et la condition ci-dessus.
- **Bloque** : rien.
- **Fichiers communs** : `settings/vat-rates/`, `settings/dunning/`, `settings/invoicing/`, catalogues i18n, manuels ; le contributeur crée ses réglages TVA dans l'onglet TVA (annoncé à son agent le 2026-12-04) : lui soumettre la fiche avant sa rédaction finale.

## Décisions

- **2026-12-06, Guy** : la 91-1a2, conditionnée à d'autres epics, **sort de l'Epic 91 vers l'Epic 97** et devient la 97-1, parce que, livrée dans une autre release que la 91-1a1, elle résoudrait #1252 en deux fois (règle « une issue, une release ») ; #1252 est livrée entière par la 91-1a1, #1937 porte la suite.
