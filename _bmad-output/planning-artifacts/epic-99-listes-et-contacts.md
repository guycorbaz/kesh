# Epic 99 — Listes de factures et fiche de contact

*Kickoff rédigé le 2026-12-09 (Sonnet 5.5), planification seulement : aucun code, aucune écriture sur GitHub.* Branche `epic/99-listes-et-contacts`. Release visée : celle du **18 décembre 2026** (milestone v0.27.0, numéro **provisoire** jusqu'au tag). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Aucune migration. Aucune règle comptable.** Frontend, manuel, et un paramètre facultatif de l'API (99-4).

## But

Quatre défauts et demandes de l'usage quotidien, sur deux écrans que l'on ouvre tous les jours : les contacts (une saisie perdue ; une fiche étroite) et les deux listes de factures (le statut des fournisseurs ne se choisit pas à l'écran ; le paiement des clients ne se filtre pas). Décidés par le Project Lead.

## Stories et issues

| Story | Issue | Nature | Décision | Modules (production) |
|---|---|---|---|---|
| **99-1-contact-conflit-saisie-gardee** | **#1370** (bug, P3) | un 409 de version ferme le formulaire de contact et la saisie est perdue : garder la saisie, relire, montrer les valeurs enregistrées entre-temps (motif de la 34-6 et de la 73-1a) | Project Lead | `features/contacts` et sa page, `kesh-i18n` |
| 99-2-fiche-contact-deux-colonnes | #1985 (enhancement, P3) | fenêtre d'environ 770 px sur deux colonnes ; page dédiée écartée | Guy, 2026-12-08 | `routes/(app)/contacts`, `components/ui/dialog` (largeur), `kesh-i18n` |
| 99-3-factures-fournisseurs-statut-a-l-ecran | #1584 (enhancement, P3) | statut choisi à l'écran par cases à cocher | Guy, 2026-11-25 | `routes/(app)/supplier-invoices` (liste), `features/supplier-invoices`, `kesh-i18n` |
| 99-4-factures-clients-filtre-paiement | #1984 (enhancement, P3) | filtre « Paiement » : toutes, non payées, en retard, payées ; payée en partie = non payée | Guy, 2026-12-08 | `routes/(app)/invoices` (liste), `kesh-api` (paramètre facultatif : le dépôt `kesh-db` porte déjà le filtre, aucun changement), `kesh-i18n` |

Aucune story n'est à plus de cinq modules ; la 99-4 en touche trois (frontend, `kesh-api`, `kesh-i18n`). **Pas de story de solde fixée** (Q1).

## Ordre

1. **99-1**, première (fiche rédigée). 2. **99-2** après la 99-1 : **même fichier** (`contacts/+page.svelte`). 3. **99-3** et **99-4** après la **98-4** (tableau commun : mêmes pages de liste) ; elles ne se touchent pas entre elles (deux pages, deux fichiers), mais partagent les catalogues i18n et `i18n-keys.test.ts` (compteur à recompter). La 99-1 et la 99-2 n'attendent personne. Estimation : trois à quatre jours en deux voies (contacts d'un côté, listes de l'autre).

**Si le 18 décembre ne tient pas**, l'epic se réduit : sortent d'abord la 99-3, puis la 99-4 (elles dépendent de la 98-4), puis la 99-2.

## Fichiers et modules touchés

- `frontend/src/routes/(app)/contacts/+page.svelte` (99-1 puis 99-2), `frontend/src/lib/features/contacts/` (`contact-conflict.ts` neuf), `frontend/src/lib/components/ui/dialog/` (99-2, la largeur) ;
- `frontend/src/routes/(app)/supplier-invoices/+page.svelte` et `features/supplier-invoices/` (99-3) ;
- `frontend/src/routes/(app)/invoices/+page.svelte`, `features/invoices/` (99-4) ; `crates/kesh-api/src/routes/invoices.rs` (route de liste), `crates/kesh-api/src/services/factures.rs` (99-4 ; le dépôt `kesh-db` n'est pas touché : `InvoiceListQuery.payment_status` et `PaymentStatusFilter` existent), `docs/api-external.md` (99-4) ;
- catalogues i18n des quatre langues, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ;
- manuel utilisateur : `carnet-d-adresses.tex` (99-1, 99-2), `factures-fournisseurs-et-paiements.tex` (99-3), `facturation.tex` (99-4) ; recette visuelle (captures hors dépôt, `kesh-gate-logs/e99/`).

## Migration et contrat de l'API

- **Migration : aucune.**
- **Contrat de l'API** : inchangé pour les 99-1 à 99-3 (le filtre des fournisseurs existe déjà par l'adresse, `?status=`). **99-4 : ajout facultatif** d'un paramètre de requête de la liste des factures (même vocabulaire que l'échéancier) : un client qui ne l'envoie pas ne voit rien changer → version `c`, sans ⚠️. Le décrire dans `docs/api-external.md` (il n'existe pas de description OpenAPI).

## Dépendances

- **Dépend de** : la **98-4** (tableau commun, #1974 à #1976) pour les 99-3 et 99-4, qui touchent les mêmes pages ; la 99-1 pour la 99-2.
- **Bloque** : rien.
- Les 99-3 et 99-4 se rédigent et se valident **après l'entrée de la 98-4** dans la branche de release (règle : une fiche dont le code change dans un epic non encore dans `main` attend).

## Recoupements avec les epics ouverts

Méthode : `git diff --name-only origin/main...<branche>` sur les branches des Epics 80, 91, 92, 94, 98, et lecture de leurs fichiers d'epic ; pour les Epics 81 à 88 (TVA), pas de fichier d'epic dans le dépôt : réponse de l'agent du contributeur consignée au kickoff de l'Epic 98 (2026-12-08). **Aucune conduite n'est tranchée ici** : signalé pour l'arbitrage du Project Lead.

| Epic | Fichier commun | Observation |
|---|---|---|
| **98** (98-4, sortie vers la v0.27.0) | `invoices/+page.svelte`, `supplier-invoices/+page.svelte`, `i18n-keys.test.ts`, catalogues, `facturation.tex`, `factures-fournisseurs-et-paiements.tex` | les 99-3 et 99-4 viennent **après** la 98-4 ; une branche `story/98-4-tableau-commun` est en cours |
| **94** (94-3b, sortie vers la v0.27.0) | `contacts/+page.svelte` (boutons *Précédent/Suivant* en dur, filtre *Non*), `supplier-invoices` (aides) | fichier commun avec les 99-1 et 99-2 : le second arrivé résout |
| **91** (91-2) | `features/contacts/ContactPersonsManager.svelte` (dans la fiche de contact), `ContactPicker.svelte` | fichier distinct de la page ; la 99-2 déplace le gestionnaire dans la mise en page à deux colonnes : à coordonner |
| **#1371** (Articles, issue ouverte, même défaut) | `products/+page.svelte` | hors epic, hors story : à tracer ici, aucune issue de plus |
| **92** (rapports) | aucun | rien relevé |
| **94-3** (close) | `supplier-invoice-helpers.ts`, `invoice-helpers.ts` | les 99-3 et 99-4 **appellent** ces aides |
| **80** (baux) | `facturation.tex` (80-1a) ; entrée de menu | la 99-4 touche aussi `facturation.tex` : garder les deux côtés |
| **81 à 88** (TVA, contributeur) | selon sa réponse du 2026-12-08, détail et création des factures et des factures fournisseurs, **pas leurs listes ni les contacts** ; i18n et manuels communs | à **reconfirmer à son agent** avant les 99-3 et 99-4 (PR des Epics 81 à 83 annoncée pour le 10 ou 11 décembre) |
| tous | catalogues i18n, manuels, `sprint-status.yaml`, `sitesTotal` | un bloc chacun ; compteurs à recompter |

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 99 : début » ; aucun courriel n'est envoyé par ce fichier.* **Périmètre et issues** : #1370, #1985, #1584, #1984. **Fichiers** : ci-dessus. **Migration** : aucune. **Release visée** : 18 décembre 2026. **Dépendances** : 98-4. **À annoncer** à l'agent du contributeur : l'ajout facultatif de la 99-4 et les fichiers communs `facturation.tex` et catalogues.

## Décompte des issues

- **Issues ouvertes au tag v0.25.1** (2026-12-07) : **811**, dont **293 bugs** (`bug` ou `known-failure`). Objectif de l'epic : **un bug de moins** (#1370) ; les trois autres issues sont des améliorations. Un objectif, non une barrière.
- Comptes à refaire à la clôture et à la rétrospective, depuis `gh`, avec leur périmètre.

## Questions au Project Lead

- **Q1. Story de solde.** Aucune n'est fixée. *Recommandation : aucune, l'epic ne porte que quatre issues ; la dette éventuelle des stories va à la solde de l'Epic 98 ou de l'Epic 94.*
- **Q2. Ordre des voies.** Les 99-1 et 99-2 (contacts) peuvent partir tout de suite, sans attendre la 98-4. *Recommandation : oui, et les 99-3 et 99-4 attendent l'entrée de la 98-4.*

## Change Log

- 2026-12-09 — Kickoff rédigé (Sonnet 5.5) ; fiche 99-1 `drafted`.
- 2026-12-09 — Q3 retirée (le contact archivé ne passe pas par le 409) ; #1371 aux recoupements.
