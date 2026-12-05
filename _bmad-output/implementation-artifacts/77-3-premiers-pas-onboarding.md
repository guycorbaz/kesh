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
| `docs/manual/fr/chapitres/utilisateur/annexes.tex`, annexe `sec:evolutions-par-version` | reçoit les mentions 0.18.0 et 0.19.1 qui quittent le corps (P4) |
| `docs/manual/fr/chapitres/utilisateur/gestion-de-votre-compte.tex` l. 21 et `tracabilite-journal-d-audit.tex` l. 132 | un remplacement d'une ligne chacun : le renvoi en texte (« Premiers pas → Récupération de mot de passe », « Chemin A ») devient un `\ref` vers une étiquette neuve de la section visée (M7) |

**Hors périmètre.** Les autres chapitres, sauf les deux renvois ci-dessus ; `chapitres.txt` et les fichiers maîtres (aucun chapitre ne s'ajoute) ;
`CLAUDE.md` ; la brochure et le site ; les traductions. Étiquettes existantes conservées, dont `sec:premier-exercice`
(lue par `ecritures-comptables.tex` l. 250). **Étiquettes neuves** : `sec:premiers-pas` et `sec:onboarding` sur les
`\section` (le script `--label` en a besoin ; issue #1920), et une étiquette sur chaque sous-section que les deux renvois
de M7 visent.

## Promesses et affirmations fausses relevées

Preuve au code lue pour la fiche ; le développeur la relit à la tête de branche et écrit au Dev Agent Record le fichier
et la ligne lus. **Chaque promesse se retire, elle ne s'adoucit pas.** Chaque grep négatif porte sur la phrase ancienne
mot pour mot, sur les deux fichiers, et ne rend rien.

| # | Affirmation actuelle | Constat (preuve) | Sort | Grep négatif |
|---|---|---|---|---|
| P1 | « un champ de recherche (à venir) » (U2 l. 82) | Le champ existe mais est en lecture seule ; au clic, une bulle dit « Recherche bientôt disponible » (`(app)/+layout.svelte` l. 44-48 et 325-334 ; `messages.ftl` l. 196) | **retirée** : R006 dit qu'il ne cherche rien | `(à venir)` |
| P2 | « Un sélecteur permettant de changer la langue de l'interface depuis un menu est prévu pour une version ultérieure » (U2 l. 130) | Le menu utilisateur montre quatre langues **grisées** (`+layout.svelte` l. 352-357, commentaire « non fonctionnel ») | **retirée** : R007 dit que seul l'administrateur règle la langue | `prévu pour une version ultérieure` |
| P3 | « aucun écran de changement de mot de passe en session n'existe **encore** » (U2 l. 12, 59) | Vrai : aucune route du frontend n'appelle `PUT /auth/password` (`lib.rs` l. 1410, route d'API seulement). « Encore » promet | **corrigée** : « Kesh n'a pas d'écran pour changer son mot de passe », sans « encore » (R003) | `n'existe encore` |
| P4 | Mentions de version : « Depuis la version 0.11.0 », « Avant la version 0.11.0 », « depuis la version 0.17.4 », « 0.19.1 », « 0.18.0 » (U2 l. 135-149 ; U3 l. 33, 35) | Point 13 du guide : l'historique va à l'annexe | **retirées** du corps. Les quinze dernières versions vont de v0.24.1 à v0.17.5 (`git tag`) : seules 0.18.0 et 0.19.1 passent à `sec:evolutions-par-version` ; 0.11.0 et 0.17.4 sont hors borne et se retirent sans report | `grep -nE '\b0\.[0-9]{1,2}\.[0-9]{1,2}\b'` |
| P5 | Numéros d'issue « (\#710) », « (\#859) », « (\#1187) » (U2 l. 135, 145 ; U3 l. 33, 36, 41, 51) | Jargon de développeur ; hors manuel | **retirés** | `\#[0-9]` |
| P6 | « des contrôles automatiques empêchent qu'un écran retombe silencieusement sur le français » ; « des contrôles systématiques ont écarté les confusions de sens » (U2 l. 138-143) | Aucune preuve citable au code pour l'utilisateur ; assurance sans objet pour le lecteur | **retirées** ; reste le fait vérifié (R008, avec la page de connexion toujours en français) | `contrôles automatiques` ; `contrôles systématiques` |
| P7 | « le mode guidé pas-à-pas est recommandé » (U3 l. 58) | **Prouvé** : aucun chemin de code ne fait dépendre une confirmation du mode. Le mode change trois choses : la densité de l'affichage (`app.css` l. 65-80, `[data-mode]`), les indications de la page d'accueil (`(app)/+page.svelte` l. 32, `RecentEntriesCard.svelte` l. 45), et, en Expert seulement, Ctrl+N vers la page des écritures et son rappel en pied de page (`+layout.svelte` l. 58-61 et 497-499), une fois l'assistant passé (`stepCompleted >= 3`). Le texte `onboarding-mode-guided-desc` (`messages.ftl` l. 97), affiché à l'écran 1, promet des « confirmations avant actions » que Kesh ne fait pas : défaut du catalogue, à ouvrir en issue | **retirée** ; R009 dit ce que change le mode et qu'il ne demande pas plus de confirmations | `pas-à-pas` |
| P8 | « Kesh désactive le serveur MCP » à la réinitialisation (U3 l. 17) | **Prouvé, vraie** : la réinitialisation vide `mcp_server_settings` (`kesh-db/src/backup.rs` l. 250-260) ; sans ligne, les réglages par défaut s'appliquent et le serveur est désactivé (`mcp_server_settings.rs` l. 80-89) ; les clés MCP restent (`RESET_PRESERVED_TABLES`, l. 266-274) | **gardée**, écrite à R012 | `désactive le serveur MCP` |
| P9 | « Rare : deux onglets qui renouvellent leur accès à la même seconde peuvent ramener l'un d'eux à la connexion » (U2 l. 28) | Cas rare qui ne fausse ni comptes ni données (`CLAUDE.md`, *Les cas rares s'écrivent*) | **gardée en une phrase** ou retirée, au choix du développeur ; aucun détail | — |
| P10 | « un client de l'API qui finalise sans donner de dates obtient l'année civile » (U3 l. 33) | Détail d'API, hors manuel utilisateur | **retirée** | `client de l'API` |

Omissions (le manuel se tait sur une règle visible) : l'écran de **choix du mode Guidé/Expert** (écran 1 de l'assistant,
`onboarding/+page.svelte` l. 618) précède le choix du parcours ; le lien **Restaurer une sauvegarde** (l. 901-912,
`messages.ftl` l. 106-108) ; les **fichiers du dossier des documents** que la réinitialisation ne supprime pas
(`kesh-seed/src/lib.rs` l. 526-528) ; la **portée de la déconnexion** (seule la session en cours se ferme,
`auth.rs` l. 354-371). Elles entrent par R009, R010, R011, R012 et R017. Ordre réel des écrans : langue des
documents (0), mode (1), parcours (2), type d'organisation (3), langue comptable (4), coordonnées (5), compte bancaire
et premier exercice (6), mise en place, « Configuration terminée ».

## Affirmations conservées, à relire au code (E0)

A1 durée d'inactivité 60 minutes par défaut, réglée dans *Administration → Paramètres*, section *Session*
(`session_settings.rs` l. 7) ; A2 mot de passe de 12 caractères au moins par défaut, réglable de 8 à 128 par `KESH_PASSWORD_MIN_LENGTH` (`config.rs` l. 858-866 ; le manuel d'administration, `mise-a-jour-de-kesh.tex` l. 672, note que trois écrans gardent 12 en dur) ; A3 lien de
réinitialisation valable 30 minutes (`messages.ftl` l. 2867), à usage unique (**E0** : `password_reset_tokens`) ;
A4 cinq demandes en 15 minutes, puis 30 minutes d'attente (`lib.rs` l. 238-244, `build_recovery_rate_limiter` ; `rate_limit.rs` l. 66-67 n'est qu'un commentaire) ; A5 jeton d'accès de 15 minutes par défaut, réglable de 1 à 1440 par
`KESH_JWT_EXPIRY_MINUTES` (`config.rs` l. 739-745) ; A6 le menu a trois groupes, un seul déplié à la fois (**E0** : `+layout.svelte`) ;
A7 le menu utilisateur affiche le rôle (*Admin*, *Comptable*, *Consultation*, `messages.ftl` l. 4913-4915) et, pour
l'administrateur seul, la bascule de mode (`lib.rs` l. 589) ; A8 la bulle d'information d'un compte (U2 l. 91-117) :
relire chaque affirmation au code (**E0**), puis l'écrire à R019 ; A9 démonstration : société fictive, plan PME, exercice, taux de TVA,
réglages de facturation, aucun contact ni écriture (**E0** : `kesh-seed`) ; A10 IBAN jamais affiché au récapitulatif ;
A11 `KESH_PRODUCTION_RESET` (`routes/onboarding.rs` l. 324 ; bouton réservé à l'administrateur, `DemoBanner.svelte` l. 17 et 49) ; A12 nom de 70 caractères au plus et refus des caractères
que la QR-facture n'admet pas (**E0** : `onboarding.rs`).

## Décisions de la fiche

- **D1 — Les deux chapitres se font ensemble** : l'epic les réunit (U2, U3) et ils se renvoient l'un à l'autre.
- **D2 — Sections, un concept chacune, trois parties chacune** (`\keshdebuttroisparties` … `\keshfintroisparties`) :
  - *Premiers pas* : *Se connecter* (y compris « Création de votre compte » et la capture `setup-admin.png` : le
    premier utilisateur se crée au premier démarrage, avec un renvoi au manuel d'administration, *Premier
    démarrage* ; se déconnecter tient en une étape, la portée en R017) ; *Retrouver son mot de passe* ; *L'écran de
    Kesh* (menu, barre supérieure) ; *Ouvrir un compte depuis une page* (bulle d'information, bouton *Retour* : D3) ;
    *La langue*.
  - *Onboarding* : *Choisir son point de départ* (langue des documents, mode, parcours, restauration) ;
    *Explorer avec la démonstration* ; *Configurer pour la production* (les six écrans, la mise en place, la reprise).
- **D3 — La bulle d'information et le bouton *Retour*** n'appartiennent pas à ce chapitre (ils décrivent les rapports et
  les écritures). Ils **restent ici**, parce que les déplacer toucherait d'autres chapitres : la bulle n'est décrite
  nulle part ailleurs, *Retour* l'est en partie. Ils gardent **toutes** leurs règles, sous marqueurs (R018 pour
  *Retour*, R019 pour la bulle), dans la section *Ouvrir un compte depuis une page* ; l'issue de déplacement demeure.
- **D4 — Les écrans se décrivent par leur nom exact au catalogue fr-CH**, en italique ; un bouton-icône se décrit comme
  une icône (la « i » de la bulle, l'icône *Grand livre*). Les chemins : *Administration → Paramètres* (vrais au menu).
- **D8 — Sort des passages d'*Onboarding* qui n'ont pas de règle** (le rédacteur ne devine pas ; il vérifie d'abord que le
  chapitre visé le dit bien, sinon la règle reste ici) :

  | Passage actuel | Sort |
  |---|---|
  | finalisation quand les réglages de facturation sont déjà enregistrés (U3 l. 198) : ne complète que les comptes débiteurs et de produit, règles changées par le multi-devises | règle dite à R016 (ne remplace pas un choix déjà fait) ; le détail multi-devises, `\ref` vers *Facturation* |
  | page *Facturation* : icône *Grand livre*, dialogue des modifications non enregistrées (U3 l. 212) | retiré d'ici, `\ref` vers *Facturation* |
  | premier exercice : dates proposées, nom « Exercice 2026/2027 », boutons désactivés | garde R013 (dates figées, fin après début) ; le reste, `\ref` vers *Exercices* |
  | description du compte bancaire : 60 caractères au plus, refus avec le code Unicode | `\ref` vers *Comptes bancaires* ; R015 garde le facultatif et le compte lié |
- **D5 — Les captures** : `\keshscreenshot` se conserve là où le fichier existe ; les commentaires `% TODO capture`
  ne changent pas. Une capture se place dans la partie « mise en œuvre ». **Exception** : `md-reglage-multi-devises.png`
  (`premiers-pas.tex` l. 45, au milieu de la récupération du mot de passe, aucun autre fichier ne l'emploie) se retire
  de ce chapitre ; une issue la place dans `comptabilite-multi-devises.tex` (M6).
- **D6 — Les cas rares** (une minute, deux onglets, stockage du navigateur bloqué) s'écrivent en **une phrase** ou se
  retirent ; aucun n'appelle de code (il n'y en a pas).
- **D7 — Renvois** : un autre chapitre se cite par `\ref` ; le manuel d'administration, par son titre
  (*Premier démarrage*, *Sauvegarde et restauration*, *Configuration*), jamais par `\ref`. Aucun nom de produit tiers.

## Règles visibles à écrire (partie (c))

Une règle s'écrit **une fois**, sous un seul marqueur `% R001` à `% R019` (format que compte `scripts/langage-clair.py`) ;
ailleurs, un `\ref`, sans marqueur. Preuve relue par le développeur (fichier et ligne au Dev Agent Record).

| n° | Règle | Preuve | Écrite en |
|---|---|---|---|
| R001 | La session se ferme après une durée d'inactivité réglée par l'administrateur (60 minutes par défaut) ; ce qui n'était pas enregistré est perdu ; un avertissement avec un compte à rebours et le bouton *Rester connecté* précède la fermeture (`WARNING_LEAD_MS`, une minute) | A1 ; `installation_settings.rs` l. 28-32 (bornes 1 à 1440) | *Se connecter* |
| R002 | Un clic, une frappe, la molette, un mouvement de la souris remettent le compteur à zéro ; la lecture d'un PDF dans l'aperçu, non : le bouton *Rester connecté* la garde ouverte | `session-idle.svelte.ts` l. 36-43 (l'événement `scroll` n'est pas écouté) | *Se connecter* |
| R003 | Kesh n'a pas d'écran pour changer son mot de passe : on le fait réinitialiser par l'administrateur, ou on passe par *Mot de passe oublié ?* si l'administrateur a activé la récupération par e-mail et saisi votre adresse ; un nouveau mot de passe compte 12 caractères au moins, sauf si l'administrateur a fixé un autre minimum | P3, A2 ; `users` (réinitialisation) | *Retrouver son mot de passe* |
| R004 | Le lien reçu vaut 30 minutes et sert une fois ; après cinq demandes en 15 minutes, il faut attendre 30 minutes ; Kesh répond de même que le compte existe ou non | A3, A4 ; `messages.ftl` l. 2867 ; `password_reset_tokens.rs` l. 5-9 et 25 | *Retrouver son mot de passe* |
| R005 | Après une réinitialisation, vos autres sessions s'arrêtent à leur prochaine activité, au plus tard 15 minutes plus tard par défaut (durée réglable par l'administrateur) | A5 | *Retrouver son mot de passe* |
| R006 | Le champ de recherche de la barre supérieure ne fait rien : il ne cherche pas, et un clic dessus n'ouvre aucune recherche (la bulle « Recherche bientôt disponible » est un défaut, à ouvrir en issue : L5) | P1 ; `+layout.svelte` l. 44-48 | *L'écran de Kesh* |
| R007 | La langue de l'interface est celle de l'installation, réglée par l'administrateur seul ; le menu utilisateur affiche les quatre langues grisées ; l'écran de langue de l'assistant règle celle des documents ; le PDF d'un avoir et le courriel de réinitialisation suivent la langue de l'installation, que l'exploitant fixe par `KESH_LANG`, hors de l'application | P2 ; `credit_notes.rs` l. 358-364 (`config.locale`) ; `+layout.svelte` l. 352-357 ; texte actuel U2 l. 126-133 | *La langue* |
| R008 | Les traductions allemande, italienne et anglaise n'ont pas été relues par des locuteurs natifs ; certains refus du serveur restent en français ; la page de connexion est toujours en français | textes en dur de `login/+page.svelte` l. 82, 168, 203 et 217 ; texte actuel U2 l. 135-148 (vrai, prouvé) | *La langue* |
| R009 | Le mode (*Guidé* ou *Expert*) est un réglage de l'installation : celui qui mène l'assistant, l'administrateur créé au premier démarrage, le choisit et le change ensuite au menu utilisateur ; il change la densité de l'affichage, les indications de la page d'accueil et, en Expert, le raccourci Ctrl+N (page des écritures) ; il ne demande pas plus de confirmations et n'ouvre aucun droit | P7 ; `lib.rs` l. 586-589, 1255 et 1424-1465 (routes de l'assistant ouvertes à tout rôle authentifié) | *Choisir son point de départ* |
| R010 | *Restaurer une sauvegarde* n'apparaît qu'à l'administrateur, avant le choix du parcours ; la restauration remplace toute l'installation (le détail est au manuel d'administration, *Sauvegarde et restauration*) | `onboarding/+page.svelte` l. 76-81 ; **E0** `administration/sauvegarde-et-restauration.tex` l. 807 | *Choisir son point de départ* |
| R011 | **La réinitialisation pour la production** (bannière de démonstration) n'agit que si l'administrateur de l'installation a posé `KESH_PRODUCTION_RESET` ; le bouton n'apparaît qu'à l'administrateur ; sans cette variable, le refus affiche « Seul un administrateur peut réinitialiser cette instance », même à un administrateur ; une installation configurée pour la production ne se réinitialise jamais ; le dialogue dit « Toutes les données de démonstration seront supprimées » alors que tout ce que vous avez saisi part aussi (voir le manuel d'administration, *Premier démarrage*, « Sortir de la démonstration ») | `routes/onboarding.rs` l. 299-324 ; `DemoBanner.svelte` l. 17 et 49 ; `messages.ftl` l. 114 et 118 ; `premier-demarrage.tex` l. 462 | *Explorer avec la démonstration* |
| R012 | La réinitialisation vide **toutes** les données de la société, y compris ce que vous avez saisi ; elle garde les utilisateurs et les clés, ainsi que la durée de session et la sauvegarde automatique ; le serveur MCP est désactivé (ses clés restent) ; le journal d'audit est effacé, sauf l'entrée *Installation réinitialisée* (`\ref` vers *Traçabilité et journal d'audit*) ; **elle ne supprime ni les documents ni les sauvegardes déjà écrits sur le disque** ; c'est un geste sans retour, à ne jamais lancer sur les livres réels | `kesh-seed/src/lib.rs` l. 496-529 ; `backup.rs` l. 34-39, 84, 250-260, 266-279 ; `tracabilite-journal-d-audit.tex` l. 130-134 | *Explorer avec la démonstration* |
| R013 | Le type d'organisation ne se modifie plus après l'assistant ; les dates du premier exercice non plus (seul son nom change) ; la fin doit suivre le début, sans borne de durée ; le premier jour date l'écriture d'ouverture | `messages.ftl` l. 3692-3694 (les dates) ; pour le type d'organisation, aucune route ne le modifie (`companies.rs` recopie `company.org_type`) ; **E0** `exercices-comptables.tex` l. 143 | *Configurer pour la production* |
| R014 | Le pays s'écrit en code à deux lettres connu (« CH », « DE »…) ; un nom de plus de 70 caractères, ou qui porte un caractère que la QR-facture n'admet pas, est refusé ici avec son motif | A12 ; `onboarding.rs` l. 529-555 (prouvé) | *Configurer pour la production* |
| R015 | Le compte bancaire est facultatif ; sans compte comptable lié il ne se réconcilie pas ; le compte 1020 est proposé s'il existe ; description et compte lié se changent ensuite dans *Administration → Comptes bancaires* | `messages.ftl` l. 3684 ; texte actuel U3 l. 35 | *Configurer pour la production* |
| R016 | La mise en place désigne les comptes de facturation par défaut sans remplacer un choix déjà fait ; elle laisse vide un compte inutilisable ; elle ne règle ni les comptes de change ni les comptes de TVA : un assujetti les désigne dans *Administration → Facturation* avant sa première facture avec TVA, faute de quoi la validation est refusée ; si elle s'interrompt, *Terminer la configuration* la reprend avec les dates choisies (gardées pour l'onglet seulement) | `onboarding-done-todo-vat` (`messages.ftl` l. 3710) ; texte actuel U3 l. 37-51 | *Configurer pour la production* |
| R017 | Se déconnecter ferme la session en cours ; les sessions ouvertes sur d'autres appareils restent ouvertes | `auth.rs` l. 354-371 | *Se connecter* |
| R018 | Le bouton *Retour* du navigateur ramène à la page d'origine avec ses filtres (ceux de l'adresse) et sa hauteur de défilement ; il ne rend ni un dialogue ouvert, ni un filtre absent de l'adresse (sauf les bascules des comptes bancaires) ; la hauteur est bornée, perdue après un rechargement ; un geste de l'utilisateur pendant le rechargement l'emporte ; au grand livre, la ligne surlignée prime ; le compte d'une ligne de pièce ouvre le grand livre de ce compte | texte actuel U2 l. 91-102 (**E0** : relire au code) | *Ouvrir un compte depuis une page* |
| R019 | La bulle d'information (icône « i ») donne le nom du compte, son solde d'ouverture et son solde à la date du contexte, les cinq derniers mouvements et le lien vers le grand livre ; elle se ferme par *Échap* ; depuis une saisie, ses liens s'ouvrent dans un nouvel onglet ; l'ouvrir n'écrit rien au journal d'audit | texte actuel U2 l. 103-125 (**E0** : A8, relire au code) | *Ouvrir un compte depuis une page* |


## Acceptance Criteria

1. Les deux chapitres suivent le guide : trois parties par section (`structure` rend 0 erreur), aucune phrase de plus de
   25 mots, aucune étape de plus de 20, aucun paragraphe de plus de cinq phrases, glossaire sans écart. **Avant**, au
   journal, depuis la racine du worktree, pour chaque sous-commande `mesure`, `structure` et `glossaire` :
   `python3 -I scripts/langage-clair.py <sous-commande> docs/manual/fr/chapitres/utilisateur/premiers-pas.tex --lignes 1-161`
   (`onboarding.tex`, `--lignes 1-60`). État mesuré à la rédaction : *Premiers pas* 81 phrases, 26 au-dessus de 25 mots
   (la plus longue 101), 5 paragraphes de plus de 5 phrases, 12 erreurs de structure, 0 terme à éviter ; *Onboarding*
   66 phrases, 30 au-dessus du seuil (la plus longue 140), 3 paragraphes longs, 5 erreurs de structure, 1 terme à éviter
   (« relance »). **Après** : les trois mêmes sous-commandes avec `--label sec:premiers-pas` et `--label sec:onboarding`.
2. Dix-neuf marqueurs distincts, R001 à R019, chacun une seule fois : `structure` les compte par chapitre (onze et huit :
   R001-R008 et R017-R019 dans *Premiers pas*, R009-R016 dans *Onboarding*), et l'unicité se prouve par
   `cd docs/manual/fr/chapitres/utilisateur && cat premiers-pas.tex onboarding.tex | grep -o '% R0[01][0-9]' | sort | uniq -c`,
   dix-neuf lignes au compte 1 (`structure` ne compte que les marqueurs distincts) ; sortie citée au Dev Agent Record.
3. **Aucune des dix promesses P1 à P10 ne subsiste** : le grep négatif de chaque ligne ne rend rien, sur les deux
   fichiers ; l'avant et l'après au Dev Agent Record. Les mentions 0.18.0 et 0.19.1 retirées du corps sont à l'annexe
   `sec:evolutions-par-version` (ou y figurent déjà) ; 0.11.0 et 0.17.4, hors des quinze dernières versions, se retirent
   sans report ; `grep -nE '\b0\.[0-9]{1,2}\.[0-9]{1,2}\b'` ne rend rien dans le corps des deux chapitres.
4. Chaque affirmation conservée (A1 à A12) et chaque règle (R001 à R019) a sa preuve au Dev Agent Record, au fichier et
   à la ligne lus ; chaque **E0** est tranché (prouvé, corrigé ou retiré).
5. Chaque nom d'écran, de bouton et de chemin de menu se lit au catalogue fr-CH, en italique, sous sa forme exacte ;
   la bulle d'information et le bouton-icône se décrivent comme des icônes.
6. La note « chapitres réécrits » de `bienvenue-dans-kesh.tex` (section *Lire ce manuel*) gagne **deux `\item`**, dans
   l'ordre du manuel, de la forme `\emph{Titre} (\S\ref{sec:…})` ; les `\ref` résolvent, y compris les deux renvois remplacés dans
   `gestion-de-votre-compte.tex` et `tracabilite-journal-d-audit.tex` (plus de « Récupération de mot de passe » ni de
   « Chemin A » en texte) ; `make user` ne signale aucune référence indéfinie. Les `\ref` d'autres chapitres vers `sec:premier-exercice` résolvent toujours.
7. **Tâche « manuel »** : chaque règle visible de la section précédente figure au manuel, PDF compris
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`, aplati avant le grep ; le `sed` rend l'apostrophe droite
   que pdftotext change en `’`) ; la revue vérifie qu'elle y est, pas seulement
   que rien ne la contredit. Les écarts relevés dans d'autres chapitres sont des issues (voir Dev Notes).
8. Gate : `cargo nextest run -E 'binary(textes_coherents)'` vert ; `make user` et `make admin` verts ; aucun PDF
   commité (`git status --porcelain` ne nomme aucun `.pdf`). Pas d'E2E. Le story file n'affirme que ce qui a tourné.

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC 3, 4, 5) : relire P1 à P10, A1 à A12 et chaque **E0** au code de la tête de branche ;
      mesurer les deux chapitres (avant) ; état de la 77-1c (si `done`, ajouter les chapitres à sa liste fermée).
- [ ] **Tâche 1 — *Premiers pas*** (AC 1, 2, 3, 5) : cinq sections (D2), `sec:premiers-pas`, R001-R008 et R017-R019 ; retrait de la capture multi-devises (D5).
- [ ] **Tâche 2 — *Onboarding*** (AC 1, 2, 3, 5) : trois sections (D2), `sec:onboarding`, `sec:premier-exercice`
      conservée, R009-R016, sort des passages selon D8.
- [ ] **Tâche 3 — Note « chapitres réécrits » et renvois** (AC 6) : deux `\item` ; les deux renvois de M7 ; mentions 0.18.0 et 0.19.1 à l'annexe.
- [ ] **Tâche 4 — Mesure et gate** (AC 1, 8) : `mesure`, `structure`, `glossaire` après ; `textes_coherents` ;
      `make user` et `make admin`.
- [ ] **Tâche « manuel »** (AC 7) : règles vérifiées au texte aplati du PDF.
- [ ] **Tâche 5 — Écarts** (AC 4) : lister au Dev Agent Record ce qui sort du périmètre.

## Dev Notes

- **Prompts** : citent `docs/manual/guide-de-redaction.md`, `CLAUDE.md` (§ *Les cas rares s'écrivent*) et le manuel, PDF compris.
- **Issues à ouvrir par l'orchestrateur après recherche des doublons** (le développeur n'en ouvre aucune) :
  - **P7** : le texte `onboarding-mode-guided-desc` (`messages.ftl` l. 97) promet des « confirmations avant actions » que le mode Guidé ne fait pas ;
  - **L5** : la bulle « Recherche bientôt disponible » du champ de recherche (`+layout.svelte` l. 44-48), promesse de l'application elle-même ;
  - **M6** : la capture `md-reglage-multi-devises.png` est mal placée ; elle va dans `comptabilite-multi-devises.tex` ;
  - **M7** : *Gestion de votre compte* (`gestion-de-votre-compte.tex` l. 10-17) répète R003 et promet « prévu pour une version ultérieure » (le PDF rend la phrase deux fois) ;
  - **D3** : la bulle d'information et le bouton *Retour* relèvent de *Rapports comptables* et *Écritures comptables* ; à déplacer.
- **Fichiers** : les deux `.tex` ci-dessus, `bienvenue-dans-kesh.tex`, `annexes.tex`, `gestion-de-votre-compte.tex`, `tracabilite-journal-d-audit.tex` ; aucun test Rust à modifier sauf
  si une garde de `textes_coherents.rs` lit une phrase déplacée (`grep -n` de la phrase avant de la déplacer).
- **Références** : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-3, U2 et U3) ;
  fiche 77-2 (modèle) ; fiche 77-1a (guide, gabarit, glossaire).

## Questions pour le Project Lead

Aucune. La décision sur les promesses est prise. La seule marge est D3 (la bulle d'information et *Retour* restent ici).

## Notes de version

Le manuel utilisateur : les chapitres « Premiers pas » et « Onboarding » sont réécrits en langage clair ; les promesses
sans objet (recherche à venir, sélecteur de langue prévu) sont retirées ; la réinitialisation pour la production
dit ce qu'elle efface et ce qu'elle laisse sur le disque.

## Change Log

- 2026-12-05 : fiche rédigée (Opus 5.5), validation à lancer.
- 2026-12-05 : Validation P1 (Opus) 0/0/10/9, remédiée en un lot (M1-M10, L1-L9) : R012, R009, R005, R011 réécrites ;
  P7 prouvée, P8 prouvée ; bornes de P4 ; capture multi-devises et deux renvois traités ; D2, D3, D8 précisées ;
  règles R017 à R019 ajoutées (dix-neuf marqueurs, onze et huit) ; preuves de L1-L3 corrigées. Passe P2 à lancer.
