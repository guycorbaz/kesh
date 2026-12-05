# Story 77-3 : chapitres « Premiers pas » et « Onboarding » en langage clair (#1507)

Status: drafted

*Fiche rédigée le 2026-12-05 (Opus 5.5), selon `bmad-create-story`, sur la branche `story/77-3-premiers-pas-onboarding`
partie de `epic/77-documentation-langage-clair` à `b1323705a` (77-2 incluse). **Aucune migration, aucun code de
production, aucun changement d'API, aucun E2E.** Aucune compilation ni aucun gate lancé pour écrire la fiche. Les PDF ne
se commitent pas. Modèle : la fiche 77-2.*

## Motif

Ces deux chapitres (U2 et U3 de l'epic) sont ceux qu'un nouvel utilisateur lit en premier. Ils portent des promesses
que Kesh ne tient pas (« champ de recherche (à venir) », « sélecteur de langue prévu »), des mentions de version, des
numéros d'issue et des phrases de plus de cent mots. Consigne de Guy : « Enlève les promesses qui n'existent pas. »
La story les réécrit selon `docs/manual/guide-de-redaction.md`.

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex` (161 lignes) | réécrit |
| `docs/manual/fr/chapitres/utilisateur/onboarding.tex` (60 lignes) | réécrit |
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex`, section *Lire ce manuel* | une `\item` de plus à la note « chapitres réécrits » (par chapitre réécrit : deux) |
| `docs/manual/fr/chapitres/utilisateur/annexes.tex`, annexe `sec:evolutions-par-version` | reçoit les mentions de version qui quittent le corps (P4) |

**Hors périmètre.** Les autres chapitres ; `chapitres.txt` et les fichiers maîtres (aucun chapitre ne s'ajoute) ;
`CLAUDE.md` ; la brochure et le site ; les traductions. Étiquettes existantes conservées, dont `sec:premier-exercice`
(lue par `ecritures-comptables.tex` l. 250). **Deux étiquettes neuves** sur les `\section`, pour la mesure :
`sec:premiers-pas` et `sec:onboarding` (le script `--label` en a besoin ; issue #1920).

## Promesses et affirmations fausses relevées

Preuve au code lue pour la fiche ; le développeur la relit à la tête de branche et écrit au Dev Agent Record le fichier
et la ligne lus. **Chaque promesse se retire, elle ne s'adoucit pas.** Chaque grep négatif porte sur la phrase ancienne
mot pour mot, sur les deux fichiers, et ne rend rien.

| # | Affirmation actuelle | Constat (preuve) | Sort | Grep négatif |
|---|---|---|---|---|
| P1 | « un champ de recherche (à venir) » (U2 l. 82) | Le champ existe mais est en lecture seule ; au clic, une bulle dit « Recherche bientôt disponible » (`(app)/+layout.svelte` l. 44-48 et 325-334 ; `messages.ftl` l. 196) | **retirée** : R006 dit qu'il ne cherche rien | `(à venir)` |
| P2 | « Un sélecteur permettant de changer la langue de l'interface depuis un menu est prévu pour une version ultérieure » (U2 l. 130) | Le menu utilisateur montre quatre langues **grisées** (`+layout.svelte` l. 352-357, commentaire « non fonctionnel ») | **retirée** : R007 dit que seul l'administrateur règle la langue | `prévu pour une version ultérieure` |
| P3 | « aucun écran de changement de mot de passe en session n'existe **encore** » (U2 l. 12, 59) | Vrai : aucune route du frontend n'appelle `PUT /auth/password` (`lib.rs` l. 1410, route d'API seulement). « Encore » promet | **corrigée** : « Kesh n'a pas d'écran pour changer son mot de passe », sans « encore » (R003) | `n'existe encore` |
| P4 | Mentions de version : « Depuis la version 0.11.0 », « Avant la version 0.11.0 », « depuis la version 0.17.4 », « 0.19.1 », « 0.18.0 » (U2 l. 135-149 ; U3 l. 33, 35) | Point 13 du guide : l'historique va à l'annexe | **retirées** du corps, déplacées à `sec:evolutions-par-version` si elles n'y sont pas | `grep -nE '0\.[0-9]+\.[0-9]+'` |
| P5 | Numéros d'issue « (\#710) », « (\#859) », « (\#1187) » (U2 l. 135, 145 ; U3 l. 33, 36, 41, 51) | Jargon de développeur ; hors manuel | **retirés** | `\#[0-9]` |
| P6 | « des contrôles automatiques empêchent qu'un écran retombe silencieusement sur le français » ; « des contrôles systématiques ont écarté les confusions de sens » (U2 l. 138-143) | Aucune preuve citable au code pour l'utilisateur ; assurance sans objet pour le lecteur | **retirées** ; reste le fait vérifié (R008) | `contrôles automatiques` ; `contrôles systématiques` |
| P7 | « le mode guidé pas-à-pas est recommandé » (U3 l. 58) | Le mode Guidé change deux choses : les indications de la page d'accueil (`(app)/+page.svelte` l. 32, `RecentEntriesCard.svelte` l. 45) ; l'Expert ajoute Ctrl+N (`+layout.svelte` l. 58). Aucun « pas-à-pas ». Le catalogue promet « confirmations avant actions » (`messages.ftl` l. 97) : **E0** à lire au code avant de répéter ou de contredire | **retirée** ; R009 dit ce que change le mode | `pas-à-pas` |
| P8 | « Kesh désactive le serveur MCP » à la réinitialisation (U3 l. 17) | **E0** : le doc-comment de `reset_demo` (`kesh-seed/src/lib.rs` l. 496-529) conserve les clés d'API et MCP ; relire ce que devient le serveur MCP avant de garder la phrase | **gardée seulement si prouvée** ; sinon retirée, avec renvoi au manuel d'administration | `désactive le serveur MCP` |
| P9 | « Rare : deux onglets qui renouvellent leur accès à la même seconde peuvent ramener l'un d'eux à la connexion » (U2 l. 28) | Cas rare qui ne fausse ni comptes ni données (`CLAUDE.md`, *Les cas rares s'écrivent*) | **gardée en une phrase** ou retirée, au choix du développeur ; aucun détail | — |
| P10 | « un client de l'API qui finalise sans donner de dates obtient l'année civile » (U3 l. 33) | Détail d'API, hors manuel utilisateur | **retirée** | `client de l'API` |

Omissions (le manuel se tait sur une règle visible) : l'écran de **choix du mode Guidé/Expert** (écran 1 de l'assistant,
`onboarding/+page.svelte` l. 618) précède le choix du parcours ; le lien **Restaurer une sauvegarde** (l. 901-912,
`messages.ftl` l. 106-108) ; les **fichiers du dossier des documents** que la réinitialisation ne supprime pas
(`kesh-seed/src/lib.rs` l. 526-528). Elles entrent par R009, R011 et R012. Ordre réel des écrans : langue des
documents (0), mode (1), parcours (2), type d'organisation (3), langue comptable (4), coordonnées (5), compte bancaire
et premier exercice (6), mise en place, « Configuration terminée ».

## Affirmations conservées, à relire au code (E0)

A1 durée d'inactivité 60 minutes par défaut, réglée dans *Administration → Paramètres*, section *Session*
(`session_settings.rs` l. 7) ; A2 mot de passe de 12 caractères au moins (`messages.ftl` l. 2786) ; A3 lien de
réinitialisation valable 30 minutes (`messages.ftl` l. 2867), à usage unique (**E0** : `password_reset_tokens`) ;
A4 cinq demandes en 15 minutes, puis 30 minutes d'attente (`rate_limit.rs` l. 66-67) ; A5 jeton d'accès de 15 minutes
(**E0** : `auth/jwt.rs`) ; A6 le menu a trois groupes, un seul déplié à la fois (**E0** : `+layout.svelte`) ;
A7 le menu utilisateur affiche le rôle (*Admin*, *Comptable*, *Consultation*, `messages.ftl` l. 4913-4915) et, pour
l'administrateur seul, la bascule de mode (`lib.rs` l. 589) ; A8 la bulle d'information d'un compte (U2 l. 91-117) :
relire chaque affirmation au code (**E0**) ; A9 démonstration : société fictive, plan PME, exercice, taux de TVA,
réglages de facturation, aucun contact ni écriture (**E0** : `kesh-seed`) ; A10 IBAN jamais affiché au récapitulatif ;
A11 `KESH_PRODUCTION_RESET` (`routes/onboarding.rs` l. 324) ; A12 nom de 70 caractères au plus et refus des caractères
que la QR-facture n'admet pas (**E0** : `onboarding.rs`).

## Décisions de la fiche

- **D1 — Les deux chapitres se font ensemble** : l'epic les réunit (U2, U3) et ils se renvoient l'un à l'autre.
- **D2 — Sections, un concept chacune, trois parties chacune** (`\keshdebuttroisparties` … `\keshfintroisparties`) :
  - *Premiers pas* : *Se connecter* ; *Retrouver son mot de passe* ; *L'écran de Kesh* (menu, barre supérieure, liens
    de compte, bulle d'information) ; *La langue*. Se déconnecter tient en une étape de *Se connecter*.
  - *Onboarding* : *Choisir son point de départ* (langue des documents, mode, parcours, restauration) ;
    *Explorer avec la démonstration* ; *Configurer pour la production* (les six écrans, la mise en place, la reprise).
- **D3 — La bulle d'information et le bouton *Retour*** n'appartiennent pas à ce chapitre (ils décrivent les rapports et
  les écritures). Ils **restent ici**, en phrases courtes, parce que les déplacer toucherait d'autres chapitres ; le
  développeur les consigne comme écart (une issue à ouvrir par l'orchestrateur, après recherche des doublons).
- **D4 — Les écrans se décrivent par leur nom exact au catalogue fr-CH**, en italique ; un bouton-icône se décrit comme
  une icône (la « i » de la bulle, l'icône *Grand livre*). Les chemins : *Administration → Paramètres* (vrais au menu).
- **D5 — Les captures** : `\keshscreenshot` se conserve là où le fichier existe ; les commentaires `% TODO capture`
  ne changent pas. Une capture se place dans la partie « mise en œuvre ».
- **D6 — Les cas rares** (une minute, deux onglets, stockage du navigateur bloqué) s'écrivent en **une phrase** ou se
  retirent ; aucun n'appelle de code (il n'y en a pas).
- **D7 — Renvois** : un autre chapitre se cite par `\ref` ; le manuel d'administration, par son titre
  (*Premier démarrage*, *Sauvegarde et restauration*, *Configuration*), jamais par `\ref`. Aucun nom de produit tiers.

## Règles visibles à écrire (partie (c))

Une règle s'écrit **une fois**, sous un seul marqueur `% R001` à `% R016` (format que compte `scripts/langage-clair.py`) ;
ailleurs, un `\ref`, sans marqueur. Preuve relue par le développeur (fichier et ligne au Dev Agent Record).

| n° | Règle | Preuve | Écrite en |
|---|---|---|---|
| R001 | La session se ferme après une durée d'inactivité réglée par l'administrateur (60 minutes par défaut) ; ce qui n'était pas enregistré est perdu ; un avertissement avec un compte à rebours et le bouton *Rester connecté* précède la fermeture | A1 ; composants de session du frontend (**E0**) | *Se connecter* |
| R002 | Un clic, une frappe, un défilement remettent le compteur à zéro ; la lecture d'un PDF dans l'aperçu, non : le bouton *Rester connecté* la garde ouverte | **E0** : gestionnaire d'activité du frontend | *Se connecter* |
| R003 | Kesh n'a pas d'écran pour changer son mot de passe : on le fait réinitialiser par l'administrateur, ou on passe par *Mot de passe oublié ?* si l'administrateur a activé la récupération par e-mail et saisi votre adresse | P3, A2 ; `users` (réinitialisation) | *Retrouver son mot de passe* |
| R004 | Le lien reçu vaut 30 minutes et sert une fois ; après cinq demandes en 15 minutes, il faut attendre 30 minutes ; Kesh répond de même que le compte existe ou non | A3, A4 ; `messages.ftl` l. 2867 | *Retrouver son mot de passe* |
| R005 | Après une réinitialisation, vos autres sessions s'arrêtent à leur prochaine activité, au plus tard dans le quart d'heure | A5 (**E0**) | *Retrouver son mot de passe* |
| R006 | Le champ de recherche de la barre supérieure ne fait rien : il ne cherche pas | P1 | *L'écran de Kesh* |
| R007 | La langue de l'interface est celle de l'installation, réglée par l'administrateur seul ; le menu utilisateur affiche les quatre langues grisées ; l'écran de langue de l'assistant règle celle des documents | P2 ; `+layout.svelte` l. 352-357 ; texte actuel U2 l. 126-133 | *La langue* |
| R008 | Les traductions allemande, italienne et anglaise n'ont pas été relues par des locuteurs natifs ; certains refus du serveur restent en français | texte actuel U2 l. 135-148 (**E0** : l'énoncé est-il encore vrai ?) | *La langue* |
| R009 | Le mode (*Guidé* ou *Expert*) est un réglage de l'installation : l'administrateur le choisit à l'assistant et le change au menu utilisateur ; il change la page d'accueil et le raccourci Ctrl+N, et n'ouvre aucun droit | P7 ; `lib.rs` l. 586-589 | *Choisir son point de départ* |
| R010 | *Restaurer une sauvegarde* n'apparaît qu'à l'administrateur, avant le choix du parcours ; la restauration remplace toute l'installation (le détail est au manuel d'administration, *Sauvegarde et restauration*) | `onboarding/+page.svelte` l. 76-81 ; **E0** `administration/sauvegarde-et-restauration.tex` l. 807 | *Choisir son point de départ* |
| R011 | **La réinitialisation pour la production** (bannière de démonstration) n'agit que si l'administrateur de l'installation a posé `KESH_PRODUCTION_RESET` (voir le manuel d'administration, *Configuration*) ; sans lui elle est refusée, même à un administrateur ; elle n'est jamais permise sur une installation de production passée l'écran 2 | `routes/onboarding.rs` l. 299-324 | *Explorer avec la démonstration* |
| R012 | La réinitialisation vide **toutes** les données de la société, y compris ce que vous avez saisi ; elle garde les utilisateurs et les clés ; **elle ne supprime ni les documents ni les sauvegardes déjà écrits sur le disque** ; c'est un geste sans retour, à ne jamais lancer sur les livres réels | `kesh-seed/src/lib.rs` l. 496-529 | *Explorer avec la démonstration* |
| R013 | Le type d'organisation ne se modifie plus après l'assistant ; les dates du premier exercice non plus (seul son nom change) ; la fin doit suivre le début, sans borne de durée ; le premier jour date l'écriture d'ouverture | `messages.ftl` l. 3692-3694 ; **E0** `exercices-comptables.tex` l. 143 | *Configurer pour la production* |
| R014 | Le pays s'écrit en code à deux lettres connu (« CH », « DE »…) ; un nom de plus de 70 caractères, ou qui porte un caractère que la QR-facture n'admet pas, est refusé ici avec son motif | A12 (**E0**) | *Configurer pour la production* |
| R015 | Le compte bancaire est facultatif ; sans compte comptable lié il ne se réconcilie pas ; le compte 1020 est proposé s'il existe ; description et compte lié se changent ensuite dans *Administration → Comptes bancaires* | `messages.ftl` l. 3684 ; texte actuel U3 l. 35 | *Configurer pour la production* |
| R016 | La mise en place désigne les comptes de facturation par défaut sans remplacer un choix déjà fait ; elle laisse vide un compte inutilisable ; elle ne règle ni les comptes de change ni les comptes de TVA : un assujetti les désigne dans *Administration → Facturation* avant sa première facture avec TVA, faute de quoi la validation est refusée ; si elle s'interrompt, *Terminer la configuration* la reprend avec les dates choisies (gardées pour l'onglet seulement) | `onboarding-done-todo-vat` (`messages.ftl` l. 3710) ; texte actuel U3 l. 37-51 | *Configurer pour la production* |


## Acceptance Criteria

1. Les deux chapitres suivent le guide : trois parties par section (`structure` rend 0 erreur), aucune phrase de plus de
   25 mots, aucune étape de plus de 20, aucun paragraphe de plus de cinq phrases, glossaire sans écart. **Avant**, au
   journal, depuis la racine du worktree, pour chaque sous-commande `mesure`, `structure` et `glossaire` :
   `python3 -I scripts/langage-clair.py <sous-commande> docs/manual/fr/chapitres/utilisateur/premiers-pas.tex --lignes 1-161`
   (`onboarding.tex`, `--lignes 1-60`). État mesuré à la rédaction : *Premiers pas* 81 phrases, 26 au-dessus de 25 mots
   (la plus longue 101), 5 paragraphes de plus de 5 phrases, 12 erreurs de structure, 0 terme à éviter ; *Onboarding*
   66 phrases, 30 au-dessus du seuil (la plus longue 140), 3 paragraphes longs, 5 erreurs de structure, 1 terme à éviter
   (« relance »). **Après** : les trois mêmes sous-commandes avec `--label sec:premiers-pas` et `--label sec:onboarding`.
2. Seize marqueurs distincts, R001 à R016, chacun une seule fois : `structure` les compte par chapitre (huit et huit :
   R001-R008 dans *Premiers pas*, R009-R016 dans *Onboarding*), et l'unicité se prouve par
   `cd docs/manual/fr/chapitres/utilisateur && cat premiers-pas.tex onboarding.tex | grep -o '% R0[01][0-9]' | sort | uniq -c`,
   seize lignes au compte 1 (`structure` ne compte que les marqueurs distincts) ; sortie citée au Dev Agent Record.
3. **Aucune des dix promesses P1 à P10 ne subsiste** : le grep négatif de chaque ligne ne rend rien, sur les deux
   fichiers ; l'avant et l'après au Dev Agent Record. Les mentions de version retirées du corps sont à l'annexe
   `sec:evolutions-par-version` (ou y figurent déjà), et `grep -nE '0\.[0-9]+\.[0-9]+'` ne rend rien dans le corps.
4. Chaque affirmation conservée (A1 à A12) et chaque règle (R001 à R016) a sa preuve au Dev Agent Record, au fichier et
   à la ligne lus ; chaque **E0** est tranché (prouvé, corrigé ou retiré).
5. Chaque nom d'écran, de bouton et de chemin de menu se lit au catalogue fr-CH, en italique, sous sa forme exacte ;
   la bulle d'information et le bouton-icône se décrivent comme des icônes.
6. La note « chapitres réécrits » de `bienvenue-dans-kesh.tex` (section *Lire ce manuel*) gagne **deux `\item`**, dans
   l'ordre du manuel, de la forme `\emph{Titre} (\S\ref{sec:…})` ; les `\ref` résolvent ; `make user` ne signale aucune
   référence indéfinie. Les `\ref` d'autres chapitres vers `sec:premier-exercice` résolvent toujours.
7. **Tâche « manuel »** : chaque règle visible de la section précédente figure au manuel, PDF compris
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, aplati avant le grep) ; la revue vérifie qu'elle y est, pas seulement
   que rien ne la contredit. Les écarts relevés dans d'autres chapitres sont des issues (voir Dev Notes).
8. Gate : `cargo nextest run -E 'binary(textes_coherents)'` vert ; `make user` et `make admin` verts ; aucun PDF
   commité (`git status --porcelain` ne nomme aucun `.pdf`). Pas d'E2E. Le story file n'affirme que ce qui a tourné.

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC 3, 4, 5) : relire P1 à P10, A1 à A12 et chaque **E0** au code de la tête de branche ;
      mesurer les deux chapitres (avant) ; état de la 77-1c (si `done`, ajouter les chapitres à sa liste fermée).
- [ ] **Tâche 1 — *Premiers pas*** (AC 1, 2, 3, 5) : quatre sections (D2), `sec:premiers-pas`, R001-R008.
- [ ] **Tâche 2 — *Onboarding*** (AC 1, 2, 3, 5) : trois sections (D2), `sec:onboarding`, `sec:premier-exercice`
      conservée, R009-R016.
- [ ] **Tâche 3 — Note « chapitres réécrits »** (AC 6) : deux `\item`.
- [ ] **Tâche 4 — Mesure et gate** (AC 1, 8) : `mesure`, `structure`, `glossaire` après ; `textes_coherents` ;
      `make user` et `make admin`.
- [ ] **Tâche « manuel »** (AC 7) : règles vérifiées au texte aplati du PDF.
- [ ] **Tâche 5 — Écarts** (AC 4) : lister au Dev Agent Record ce qui sort du périmètre.

## Dev Notes

- **Prompts** : citent `docs/manual/guide-de-redaction.md`, `CLAUDE.md` (§ *Les cas rares s'écrivent*) et le manuel, PDF compris.
- **Écarts connus, à ouvrir en issues par l'orchestrateur** (après recherche des doublons) : la bulle d'information
  d'un compte et le bouton *Retour* sont décrits ici alors qu'ils relèvent de *Rapports comptables* et *Écritures
  comptables* (D3) ; le titre du catalogue `onboarding-mode-guided-desc` (« confirmations avant actions ») est
  invérifié (P7, E0).
- **Fichiers** : les deux `.tex` ci-dessus, `bienvenue-dans-kesh.tex`, `annexes.tex` ; aucun test Rust à modifier sauf
  si une garde de `textes_coherents.rs` lit une phrase déplacée (`grep -n` de la phrase avant de la déplacer).
- **Références** : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-3, U2 et U3) ;
  fiche 77-2 (modèle) ; fiche 77-1a (guide, gabarit, glossaire).

## Questions pour le Project Lead

Aucune. La décision sur les promesses est prise. La seule marge est D3 (la bulle d'information reste ici).

## Notes de version

Le manuel utilisateur : les chapitres « Premiers pas » et « Onboarding » sont réécrits en langage clair ; les promesses
sans objet (recherche à venir, sélecteur de langue prévu) sont retirées ; la réinitialisation pour la production
dit ce qu'elle efface et ce qu'elle laisse sur le disque.

## Change Log

- 2026-12-05 : fiche rédigée (Opus 5.5), validation à lancer.
