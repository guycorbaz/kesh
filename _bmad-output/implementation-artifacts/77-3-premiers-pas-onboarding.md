# Story 77-3 : chapitres « Premiers pas » et « Onboarding » en langage clair (#1507)

Status: done

*Fiche rédigée le 2026-12-05 (Opus 5.5), selon `bmad-create-story`, sur la branche `story/77-3-premiers-pas-onboarding`
partie de `epic/77-documentation-langage-clair` à `b1323705a` (77-2 incluse), puis fusionnée avec cette branche à `4110a6b2e`
(qui porte `main` v0.25.1). **Aucune migration, aucun code de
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
| `docs/manual/fr/chapitres/utilisateur/annexes.tex`, annexe `sec:evolutions-par-version` | reçoit les mentions 0.18.0 (paragraphe neuf) et 0.19.1 (une phrase au paragraphe existant) qui quittent le corps (P4) |
| `docs/manual/fr/chapitres/utilisateur/annexes.tex`, puce « Sélecteur de langue dans l'interface » (l. 144, *Fonctionnalités non encore disponibles*) | la puce se retire (P2) |
| `docs/manual/fr/chapitres/utilisateur/annexes.tex`, sous-section *Raccourcis clavier* | dans la note, la phrase qui promet Ctrl+K, l'export rapide et l'aide contextuelle se retire, la phrase sur *Échap* reste (P11) ; la ligne Ctrl+N se corrige et renvoie à *Onboarding*, section *Choisir son point de départ*, par `\ref` (P12) |
| `docs/manual/fr/chapitres/utilisateur/gestion-de-votre-compte.tex` l. 10-17 (note « prévus pour une version ultérieure », P13) et l. 21 ; `tracabilite-journal-d-audit.tex` l. 136 | la note se retire (P13) ; le renvoi en texte de l. 21 et celui de `tracabilite-journal-d-audit.tex` (« Premiers pas → Récupération de mot de passe », « Chemin A ») deviennent un `\ref` vers une étiquette neuve de la section visée (M7) |

**Hors périmètre.** Les autres chapitres, sauf les passages ci-dessus ; `chapitres.txt` et les fichiers maîtres (aucun chapitre ne s'ajoute) ;
`CLAUDE.md` ; la brochure et le site ; les traductions. Étiquettes existantes conservées, dont `sec:premier-exercice`
(lue par `ecritures-comptables.tex` l. 252). **Étiquettes neuves** : `sec:premiers-pas` et `sec:onboarding` sur les
`\section` (le script `--label` en a besoin ; issue #1920), et une étiquette sur chaque section ou sous-section que les deux renvois
de M7 et le renvoi de Ctrl+N (P12) visent. **Ajoutés par la revue P1** : l'étiquette `sec:corriger-adresse-nom` dans
`facturation.tex` (L3) ; la ligne Ctrl+S et deux promesses de `annexes.tex`, deux promesses de `tracabilite-journal-d-audit.tex` (L8).

## Promesses et affirmations fausses relevées

Preuve au code lue pour la fiche ; le développeur la relit à la tête de branche et écrit au Dev Agent Record le fichier
et la ligne lus. **Chaque promesse se retire, elle ne s'adoucit pas.** Les greps négatifs, un par promesse retirée ou corrigée,
sont au relevé de l'AC 3.

| # | Affirmation actuelle | Constat (preuve) | Sort |
|---|---|---|---|
| P1 | « un champ de recherche (à venir) » (U2 l. 82) | Le champ existe mais est en lecture seule ; à sa première prise de focus (non au clic, une seule fois par chargement de la page), une bulle dit « Recherche bientôt disponible » (`(app)/+layout.svelte` l. 44-50 et 325-335 : `readonly`, `onfocus={handleSearchFocus}` ; `messages.ftl` l. 196) | **retirée** : R006 dit qu'il ne cherche rien |
| P2 | « Un sélecteur permettant de changer la langue de l'interface depuis un menu est prévu pour une version ultérieure » (U2 l. 140-141) ; « Sélecteur de langue dans l'interface (… le sélecteur est prévu pour une version ultérieure) » (`annexes.tex` l. 144) | Le menu utilisateur montre quatre langues **grisées** (`+layout.svelte` l. 352-357, commentaire « non fonctionnel ») | **retirée** des deux fichiers : R007 dit que seul l'administrateur règle la langue |
| P3 | « aucun écran de changement de mot de passe en session n'existe **encore** » (U2 l. 12 et 51) | Vrai : aucune route du frontend n'appelle `PUT /auth/password` (`lib.rs` l. 1422, route d'API seulement). « Encore » promet | **corrigée** : « Kesh n'a pas d'écran pour changer son mot de passe », sans « encore » (R003) |
| P4 | Mentions de version : « Depuis la version 0.11.0 », « Avant la version 0.11.0 », « depuis la version 0.17.4 », « 0.19.1 », « 0.18.0 » (U2 l. 147 et 156 ; U3 l. 32, 37 et 39) | Point 13 du guide : l'historique va à l'annexe | **retirées** du corps. Les quinze dernières versions vont de v0.25.1 à v0.17.7 (`git tag --sort=-v:refname | head -15`) : 0.18.0 (U3 l. 37 et 39) et 0.19.1 (U3 l. 32, contrôles du nom et de l'adresse) restent dans la fenêtre et passent à `sec:evolutions-par-version`, qui porte déjà un paragraphe *Version 0.19.1* (`annexes.tex` l. 97, sur les montants ambigus : y ajouter une phrase) et aucun pour 0.18.0 (à créer après celui de 0.19.1, l'annexe allant de la plus récente à la plus ancienne) ; 0.11.0 et 0.17.4 sont hors borne et se retirent sans report |
| P5 | Numéros d'issue « (\#710) », « (\#859) », « (\#1187) » (U2 l. 137 et 150 ; U3 l. 32, 39 et 44) | Jargon de développeur ; hors manuel | **retirés** |
| P6 | « des contrôles automatiques empêchent qu'un écran retombe silencieusement sur le français » ; « des contrôles systématiques ont écarté les confusions de sens » (U2 l. 148-152) | Aucune preuve citable au code pour l'utilisateur ; assurance sans objet pour le lecteur | **retirées** ; reste le fait vérifié (R008, avec la page de connexion toujours en français) |
| P7 | « le mode guidé pas-à-pas est recommandé » (U3 l. 58) | **Prouvé** : aucun chemin de code ne fait dépendre une confirmation du mode. Le mode change trois choses : la densité de l'affichage (`app.css` l. 65-80, `[data-mode]`), les indications de la page d'accueil (`(app)/+page.svelte` l. 32, `RecentEntriesCard.svelte` l. 45), et, en Expert seulement, Ctrl+N vers la page des écritures et son rappel en pied de page (`+layout.svelte` l. 58-61 et 497-499), une fois l'assistant passé (`stepCompleted >= 3`). Le texte `onboarding-mode-guided-desc` (`messages.ftl` l. 97), affiché à l'écran 1, promet des « confirmations avant actions » que Kesh ne fait pas : défaut du catalogue, à ouvrir en issue | **retirée** ; R009 dit ce que change le mode et qu'il ne demande pas plus de confirmations |
| P8 | « Kesh désactive le serveur MCP » à la réinitialisation (U3 l. 21) | **Prouvé, vraie** : la réinitialisation vide `mcp_server_settings` (`kesh-db/src/backup.rs` l. 250-260) ; sans ligne, les réglages par défaut s'appliquent et le serveur est désactivé (`McpServerSettings::defaults`, `mcp_server_settings.rs` l. 59-70) ; les clés MCP restent (`RESET_PRESERVED_TABLES`, l. 266-274) | **gardée**, écrite à R012 |
| P9 | « Rare : deux onglets qui renouvellent leur accès à la même seconde peuvent ramener l'un d'eux à la connexion » (U2 l. 30) | Cas rare qui ne fausse ni comptes ni données (`CLAUDE.md`, *Les cas rares s'écrivent*) | **gardée en une phrase** ou retirée, au choix du développeur ; aucun détail |
| P10 | « un client de l'API qui finalise sans donner de dates obtient l'année civile » (U3 l. 37) | Détail d'API, hors manuel utilisateur | **retirée** |
| P11 | « La recherche globale (Ctrl+K), l'export rapide et l'aide contextuelle sont prévus pour une version ultérieure » (`annexes.tex`, note de *Raccourcis clavier*) | **Prouvé** : aucun raccourci Ctrl+K ni export rapide au code (`(app)/+layout.svelte` l. 52-62 : seuls Ctrl+S et Ctrl+N ; `ctrlKey` ailleurs ne couvre que Ctrl+S du formulaire d'écriture et Ctrl+N de la liste des écritures). La story touche déjà `annexes.tex` | **retirée** de la note de l'annexe, dans cette story ; la phrase vraie « Échap ferme les boîtes de dialogue qui le prennent en charge » reste (décision du 2026-12-05 : une promesse fausse se retire dans la story qui la trouve, sans issue) |
| P12 | « Ctrl+N (en *mode expert*, après l'onboarding : ouvre le formulaire de création adapté au contexte) » (`annexes.tex`, tableau *Raccourcis clavier*) | **Prouvé, inexact** : en Expert, une fois l'assistant passé (`stepCompleted >= 3`), Ctrl+N ouvre la **page des écritures** (`(app)/+layout.svelte` l. 57-61) ; sur cette page, Ctrl+N ouvre la saisie d'une écriture **quel que soit le mode** (`journal-entries/+page.svelte` l. 366-371, `mode === 'list'`, état local de la page, non le mode Guidé/Expert) | **corrigée** dans le tableau, sans « adapté au contexte » ; R009 la dit, l'annexe renvoie à *Onboarding*, section *Choisir son point de départ* (R009), par `\ref` |
| P13 | « Une page de profil personnel, un écran de changement de mot de passe en session et la liste des sessions actives ne sont pas encore exposés dans l'interface : ils sont prévus pour une version ultérieure » (`gestion-de-votre-compte.tex` l. 10-17) | **Prouvé** : ces écrans n'existent pas (aucune route du frontend `(app)/` ne les porte ; `lib.rs` n'expose que `PUT /api/v1/profile/mode`, l. 589). La story touche déjà ce fichier (l. 21) | **retirée**, dans cette story : la note devient « Kesh n'a ni page de profil personnel ni liste des sessions » et renvoie à *Premiers pas* par `\ref` pour le mot de passe (R003) |

Omissions (le manuel se tait sur une règle visible) : l'écran de **choix du mode Guidé/Expert** (écran 1 de l'assistant,
`onboarding/+page.svelte` l. 618) précède le choix du parcours ; le lien **Restaurer une sauvegarde** (l. 901-912,
`messages.ftl` l. 106-108) ; les **fichiers du dossier des documents** que la réinitialisation ne supprime pas
(`kesh-seed/src/lib.rs` l. 523-525) ; la **portée de la déconnexion** (seule la session en cours se ferme,
`auth.rs` l. 354-371). Elles entrent par R009, R010, R011, R012 et R017. Une dernière omission, la **TVA** : *Bienvenue* dit que la TVA suisse n'est pas encore complète et qu'une entreprise assujettie ne peut pas encore y tenir ses livres (`bienvenue-dans-kesh.tex`, *Ce que Kesh ne fait pas*, sans marqueur R) ; ni *Onboarding* ni la démonstration ne doivent promettre davantage (D9). Ordre réel des écrans : langue des
documents (0), mode (1), parcours (2), type d'organisation (3), langue comptable (4), coordonnées (5), compte bancaire
et premier exercice (6), mise en place, « Configuration terminée ».

## Affirmations conservées, à relire au code (E0)

A1 durée d'inactivité 60 minutes par défaut, réglée dans *Administration → Paramètres*, section *Session*
(`session_settings.rs` l. 7) ; A2 mot de passe de **12 caractères au moins, jamais moins** : le serveur règle son minimum de 8 à 128 par `KESH_PASSWORD_MIN_LENGTH` (`config.rs` l. 858-866), mais trois écrans gardent 12 en dur (`SetupForm.svelte` l. 39, `ResetPasswordForm.svelte` l. 29, `(app)/users/+page.svelte` l. 17 ; le manuel d'administration le dit, `mise-a-jour-de-kesh.tex` l. 694) : sous 12 les écrans refusent, au-dessus du minimum de l'administrateur le serveur refuse ; A3 lien de
réinitialisation valable 30 minutes (`messages.ftl` l. 2883, clé `auth-recovery-success-generic`), à usage unique (**E0** : `password_reset_tokens`) ;
A4 cinq demandes en 15 minutes, puis 30 minutes d'attente (`lib.rs` l. 238-244, `build_recovery_rate_limiter` ; `rate_limit.rs` l. 66-67 n'est qu'un commentaire) ; A5 jeton d'accès de 15 minutes par défaut, réglable de 1 à 1440 par
`KESH_JWT_EXPIRY_MINUTES` (`config.rs` l. 739-745) ; A6 le menu a trois groupes, un seul déplié à la fois (**E0** : `+layout.svelte`) ;
A7 le menu utilisateur affiche le rôle (*Admin*, *Comptable*, *Consultation*, `messages.ftl` l. 4964-4966, clés `layout-role-*`) et, pour
l'administrateur seul, la bascule de mode (`lib.rs` l. 589, route `PUT /api/v1/profile/mode`) ; A8 la bulle d'information d'un compte :
relire chaque affirmation au code (**E0**), puis l'écrire à R019 ; A9 démonstration : société fictive, plan PME, exercice, taux de TVA,
réglages de facturation, aucun contact ni écriture (**E0** : `kesh-seed/src/lib.rs` l. 390 et 412-426, qui désigne les comptes de TVA de la
démonstration ; le texte actuel (U3) dit qu'une facture avec TVA « s'y valide sans réglage préalable » : à relire, et à écrire
sans laisser croire que la TVA suisse est complète, D9) ; A10 IBAN jamais affiché au récapitulatif ;
A11 `KESH_PRODUCTION_RESET` (`routes/onboarding.rs` l. 324 ; bouton réservé à l'administrateur, `DemoBanner.svelte` l. 17 et 49) ; A12 nom de 70 caractères au plus et refus des caractères
que la QR-facture n'admet pas (**E0** : `onboarding.rs`).

## Décisions de la fiche

- **D1 — Les deux chapitres se font ensemble** : l'epic les réunit (U2, U3) et ils se renvoient l'un à l'autre.
- **D2 — Sections, un concept chacune, trois parties chacune** (`\keshdebuttroisparties` … `\keshfintroisparties`) :
  - *Premiers pas* : *Se connecter* (y compris « Création de votre compte » et la capture `setup-admin.png` : le
    premier utilisateur se crée au premier démarrage, avec un renvoi au manuel d'administration, *Premier
    démarrage* ; se déconnecter tient en une étape ; la portée de la déconnexion et le blocage après des échecs de connexion en R017) ; *Changer ou retrouver son mot de passe* ; *L'écran de
    Kesh* (menu, barre supérieure) ; *Revenir à la page d'origine* (bouton *Retour*, R018) ; *La bulle d'information d'un compte* (R019) ; *La langue* (D3 : les deux sections qui précèdent ne sont pas de ce chapitre).
  - *Onboarding* : *Choisir son point de départ* (langue des documents, mode, parcours, restauration) ;
    *Explorer avec la démonstration* ; *Configurer pour la production* (les six écrans, la mise en place, la reprise).
- **D3 — La bulle d'information et le bouton *Retour*** n'appartiennent pas à ce chapitre (ils décrivent les rapports et
  les écritures). Ils **restent ici**, parce que les déplacer toucherait d'autres chapitres : la bulle n'est décrite
  nulle part ailleurs, *Retour* l'est en partie. Ils gardent **toutes** leurs règles, sous marqueurs (R018 pour
  *Retour*, R019 pour la bulle), dans deux sections distinctes ; l'issue de déplacement demeure.
- **D4 — Les écrans se décrivent par leur nom exact au catalogue fr-CH**, en italique ; un bouton-icône se décrit comme
  une icône (la « i » de la bulle, l'icône *Grand livre*). Les chemins : *Administration → Paramètres* (vrais au menu).
- **D8 — Sort des passages d'*Onboarding* qui n'ont pas de règle** (le rédacteur ne devine pas ; il vérifie d'abord que le
  chapitre visé le dit bien, sinon la règle reste ici) :

  | Passage actuel | Sort |
  |---|---|
  | finalisation quand les réglages de facturation sont déjà enregistrés : ne complète que les comptes débiteurs et de produit, règles changées par le multi-devises | règle dite à R016 (ne remplace pas un choix déjà fait) ; le détail multi-devises, `\ref` vers *Facturation* |
  | page *Facturation* : icône *Grand livre*, dialogue des modifications non enregistrées | gardé ici en deux puces : *Facturation* ne le dit pas (revue P1, L7) |
  | premier exercice : dates proposées, nom « Exercice 2026/2027 », boutons désactivés | gardé ici : *Exercices* ne le dit pas (revue P1, M3) |
  | description du compte bancaire : 60 caractères au plus, refus avec le code Unicode | `\ref` vers *Comptes bancaires* ; R015 garde le facultatif et le compte lié |
- **D9 — La TVA** : depuis la v0.25.1, *Bienvenue* dit que la TVA suisse n'est pas encore complète et qu'une entreprise
  assujettie ne peut pas encore y tenir ses livres. *Premiers pas* et *Onboarding* ne contredisent pas cette phrase : la
  démonstration et la mise en place décrivent les réglages de TVA que Kesh crée, sans dire que l'assujetti tient ses
  livres dans Kesh ; R016 renvoie à `sec:ce-que-fait-kesh`, section *Ce que fait Kesh*, dont la liste *Ce que Kesh ne fait pas* porte la phrase (`\ref`, sans marqueur R, la règle étant écrite une fois à
  *Bienvenue*).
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
| R003 | Kesh n'a pas d'écran pour changer son mot de passe : on le fait réinitialiser par l'administrateur, ou on passe par *Mot de passe oublié ?* si la personne qui a installé Kesh a activé la récupération par e-mail et si l'administrateur a saisi votre adresse, que le mot de passe soit oublié ou non ; un mot de passe compte 12 caractères au moins, et davantage si la personne qui a installé Kesh a fixé un minimum plus élevé | P3, A2 ; `users` (réinitialisation) | *Changer ou retrouver son mot de passe* |
| R004 | Le lien reçu vaut 30 minutes et sert une fois ; après cinq demandes en 15 minutes, il faut attendre 30 minutes, les envois de nouveau mot de passe et ceux de la même adresse IP comptant aussi ; Kesh répond de même que le compte existe ou non | A3, A4 ; `messages.ftl` l. 2883 ; `password_reset_tokens.rs` l. 5-9 et 25 | *Changer ou retrouver son mot de passe* |
| R005 | Après une réinitialisation, vos autres sessions s'arrêtent à leur prochaine activité, au plus tard 15 minutes plus tard par défaut (durée réglable par la personne qui a installé Kesh) | A5 | *Changer ou retrouver son mot de passe* |
| R006 | Le champ de recherche de la barre supérieure ne fait rien : il ne cherche pas, et un clic dessus n'ouvre aucune recherche (la bulle « Recherche bientôt disponible » est un défaut, à ouvrir en issue : L5) | P1 ; `+layout.svelte` l. 44-50 | *L'écran de Kesh* |
| R007 | La langue de l'interface est celle de l'installation, réglée hors de l'application par la personne qui a installé Kesh ; le menu utilisateur affiche les quatre langues grisées ; l'écran de langue de l'assistant règle celle des documents ; le PDF d'un avoir et le courriel de réinitialisation suivent la langue de l'installation, fixée par `KESH_LANG` | P2 ; `credit_notes.rs` l. 374-375 (`build_i18n(&state.i18n, state.config.locale)`) ; `+layout.svelte` l. 352-357 ; texte actuel du chapitre | *La langue* |
| R008 | Les traductions allemande, italienne et anglaise n'ont pas été relues par des locuteurs natifs ; certains refus du serveur restent en français ; la page de connexion est toujours en français | textes en dur de `login/+page.svelte` l. 82, 168, 203 et 217 ; texte actuel du chapitre (vrai, prouvé) | *La langue* |
| R009 | Le mode (*Guidé* ou *Expert*) est un réglage de l'installation : celui qui mène l'assistant, l'administrateur créé au premier démarrage, le choisit et le change ensuite au menu utilisateur ; il change la densité de l'affichage, les indications de la page d'accueil et, en Expert, le raccourci Ctrl+N (page des écritures, où Ctrl+N ouvre la saisie quel que soit le mode) ; il ne demande pas plus de confirmations et n'ouvre aucun droit | P7 ; `lib.rs` l. 586-589, 1267 et 1436-1477 (routes de l'assistant ouvertes à tout rôle authentifié) ; `(app)/+layout.svelte` l. 57-61 et `journal-entries/+page.svelte` l. 366-371 (P12) | *Choisir son point de départ* |
| R010 | *Restaurer une sauvegarde* n'apparaît qu'à l'administrateur, jusqu'au choix du parcours (il reste affiché à l'écran du parcours) ; la restauration remplace toute l'installation (le détail est au manuel d'administration, *Sauvegarde et restauration*) | `onboarding/+page.svelte` l. 76-81 ; **E0** `administration/sauvegarde-et-restauration.tex` l. 972 | *Choisir son point de départ* |
| R011 | **La réinitialisation pour la production** (bannière de démonstration) n'agit que si la personne qui a installé Kesh a posé `KESH_PRODUCTION_RESET` (hors de l'application) ; le bouton n'apparaît qu'à l'administrateur ; sans cette variable, le refus affiche « Seul un administrateur peut réinitialiser cette instance », même à un administrateur ; une installation configurée pour la production ne se réinitialise jamais ; le dialogue dit « Toutes les données de démonstration seront supprimées » alors que tout ce que vous avez saisi part aussi (voir le manuel d'administration, *Premier démarrage*, « Sortir de la démonstration ») | `routes/onboarding.rs` l. 299-324 ; `DemoBanner.svelte` l. 17 et 49 ; `messages.ftl` l. 114 et 118 ; `premier-demarrage.tex` l. 466 | *Explorer avec la démonstration* |
| R012 | La réinitialisation vide **toutes** les données de la société, y compris ce que vous avez saisi ; elle garde les utilisateurs et les clés, ainsi que la durée de session et la sauvegarde automatique ; le serveur MCP est désactivé (ses clés restent) ; le journal d'audit est effacé, sauf l'entrée *Installation réinitialisée* (`\ref` vers *Traçabilité (journal d'audit)*, `sec:tracabilite`) ; **elle ne supprime ni les documents ni les sauvegardes déjà écrits sur le disque** ; c'est un geste sans retour, à ne jamais lancer sur les livres réels | `kesh-seed/src/lib.rs` l. 496-529 ; `backup.rs` l. 34-39, 84, 250-260, 266-279 ; `tracabilite-journal-d-audit.tex` l. 134-143 | *Explorer avec la démonstration* |
| R013 | Une fois un écran de l'assistant validé, on n'y revient pas : l'assistant n'a pas de retour en arrière. Ce que ses écrans règlent ne se modifie plus ensuite : le type d'organisation, la langue des documents, la langue comptable et le numéro IDE (même laissé vide) ; les dates du premier exercice non plus, une fois l'exercice créé à la fin de la mise en place (seul son nom change) ; jusque-là, saisies à l'écran du compte bancaire, elles ne partent qu'à la finalisation (R016 les garde modifiables après un échec) ; la fin doit suivre le début, sans borne de durée ; le premier jour date l'écriture d'ouverture | `lock_state_at_step` (`routes/onboarding.rs` l. 1515-1527 : refuse une étape déjà franchie) ; écriture unique de chaque champ : `org_type` l. 397 (étape 3), `accounting_language` l. 452 (étape 4), `instance_language` l. 1722 (étape 0), `ide_number` l. 1783 (étape 5) ; les autres routes de `companies.rs` recopient ces champs (l. 170-172, 308-310, 390-392, 565-567) ; *Paramètres* ne fait que les afficher (`settings/+page.svelte`) ; `messages.ftl` l. 3713-3715 (`onboarding-fiscal-year-immutable`, `-end-not-after-start`, `-invalid-date`) ; **E0** `exercices-comptables.tex` l. 143 | *Configurer pour la production* (la langue des documents est dite à R007) |
| R014 | Le prénom et le nom comptent 70 caractères au plus chacun, et un prénom ou un nom fait de caractères invisibles est refusé en nommant le champ ; le code du pays, le nom complet (70 caractères au plus), les caractères admis de la QR-facture et le NPA sont déjà écrits à *Facturation* (R103 à R105) : un `\ref` seulement, sans les récrire ; l'IDE est facultatif mais refusé s'il est mal formé, et laissé vide il ne s'ajoute plus (R013) ; une raison sociale est exigée, ou bien un prénom et un nom pour une personne ; le NPA et la localité sont obligatoires ; chaque refus s'affiche avec son motif ; renvoi par `\ref` à *Facturation* (`sec:coordonnees-emetteur`) | A12 ; `onboarding.rs` l. 529-530 (caractères invisibles), 535-541 (70 par partie), 553-555 (nom et adresse), 557-560 (IDE) ; `helpers.rs` l. 22 ; `onboarding/+page.svelte` (`submitCoordinates`, messages `onboarding-name-required` et `onboarding-address-npa-city-required`) | *Configurer pour la production* |
| R015 | Le compte bancaire est facultatif ; sans compte comptable lié il ne se réconcilie pas ; le compte 1020 est proposé s'il existe ; description et compte lié se changent ensuite dans *Administration → Comptes bancaires* | `messages.ftl` l. 3705 (`onboarding-bank-editable-later`) ; texte actuel du chapitre | *Configurer pour la production* |
| R016 | La mise en place désigne les comptes de facturation par défaut sans remplacer un choix déjà fait ; elle refuse de terminer si le compte débiteurs ou le compte de produit ne peut être désigné, et laisse vide un compte facultatif inutilisable ; elle ne règle ni les comptes de change ni les comptes de TVA : un assujetti les désigne dans *Administration → Facturation* avant sa première facture avec TVA, faute de quoi la validation est refusée, sans que cette phrase promette la TVA complète : un `\ref` vers la section *Ce que fait Kesh* (`sec:ce-que-fait-kesh`), dont la liste *Ce que Kesh ne fait pas* porte la phrase de TVA (D9) la précède ; si elle échoue, le motif reste affiché (parfois en français quelle que soit la langue) avec *Réessayer*, et les dates du premier exercice restent modifiables ; si elle s'interrompt, *Terminer la configuration* la reprend avec les dates choisies (gardées pour l'onglet seulement) | `onboarding-done-todo-vat` (`messages.ftl` l. 3731) ; texte actuel du chapitre | *Configurer pour la production* |
| R017 | Se déconnecter ferme la session en cours ; les sessions ouvertes sur d'autres appareils restent ouvertes. Après cinq échecs de connexion en 15 minutes, l'adresse IP est bloquée 30 minutes, et l'écran dit seulement « Trop de tentatives de connexion. Réessayez dans quelques minutes. » ; le blocage touche aussi les collègues de la même adresse ; la personne qui a installé Kesh règle ces trois valeurs, hors de l'application (*Configuration*, manuel d'administration) | `auth.rs` l. 354-371 (déconnexion) et 244, 283, 293 (blocage) ; `config.rs` l. 792-853 (`KESH_RATE_LIMIT_*`, défauts 15, 5 et 30) ; `login/+page.svelte` l. 85 ; manuel d'administration `configuration.tex` l. 77-79 | *Se connecter* |
| R018 | Le bouton *Retour* du navigateur ramène à la page d'origine avec ses filtres (ceux de l'adresse) et sa hauteur de défilement ; il ne rend ni un dialogue ouvert, ni un filtre absent de l'adresse (sauf les bascules du plan comptable et des comptes bancaires, que le rechargement rétablit) ; la hauteur est bornée, perdue après un rechargement ; un geste de l'utilisateur pendant le rechargement l'emporte ; au grand livre, la ligne surlignée prime ; le compte d'une ligne de pièce ouvre le grand livre de ce compte | texte actuel du chapitre (**E0** : relire au code) | *Revenir à la page d'origine* |
| R019 | La bulle d'information (icône « i ») donne le nom du compte, son solde d'ouverture et son solde à la date du contexte, les cinq derniers mouvements et le lien vers le grand livre ; elle se ferme par *Échap* ; depuis une saisie, ses liens s'ouvrent dans un nouvel onglet ; l'ouvrir n'écrit rien au journal d'audit | texte actuel du chapitre (**E0** : A8, relire au code) | *La bulle d'information d'un compte* |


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
3. **Aucune des onze promesses retirées ou corrigées (P1 à P7, P10 à P13) ne subsiste.** P8 (vraie) et P9 (cas rare) sont gardées et n'ont
   pas de grep négatif. Méthode unique : le fichier s'aplatit avant le grep (les phrases se coupent sur deux lignes),
   `tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>' | wc -l` (`-oE` pour P4 et P5) ; le chiffre « avant » est celui de la tête `7075a6c7d`,
   **chaque motif y rend au moins une occurrence** ; « après » doit rendre 0. L'avant et l'après vont au Dev Agent Record.

   | Promesse | Fichier (`docs/manual/fr/chapitres/utilisateur/`) | Motif | Avant |
   |---|---|---|---|
   | P1 | `premiers-pas.tex` | `(à venir)` | 1 |
   | P2 | `premiers-pas.tex` | `prévu pour une version ultérieure` | 1 |
   | P2 | `annexes.tex` | `sélecteur est prévu` ; `Sélecteur de langue dans l'interface` | 1 ; 1 |
   | P3 | `premiers-pas.tex` | `n'existe encore` | 2 |
   | P4 | `premiers-pas.tex` ; `onboarding.tex` | `\b0\.[0-9]{1,2}\.[0-9]{1,2}\b` | 2 ; 4 |
   | P5 | `premiers-pas.tex` ; `onboarding.tex` | `\#[0-9]` | 2 ; 3 |
   | P6 | `premiers-pas.tex` | `contrôles automatiques` ; `contrôles systématiques` | 1 ; 1 |
   | P7 | `onboarding.tex` | `pas-à-pas` | 1 |
   | P10 | `onboarding.tex` | `client de l'API` | 1 |
   | P11 | `annexes.tex` | `prévus pour une version ultérieure` | 1 |
   | P12 | `annexes.tex` | `adapté au contexte` | 1 |
   | P13 | `gestion-de-votre-compte.tex` | `prévus pour une version ultérieure` ; `pas encore exposés` | 1 ; 1 |

   Les mentions 0.18.0 et 0.19.1 retirées du corps sont à l'annexe
   `sec:evolutions-par-version` (fenêtre v0.25.1 à v0.17.7 ; paragraphe 0.18.0 neuf, phrase de plus au paragraphe 0.19.1 existant) ;
   0.11.0 et 0.17.4, hors des quinze dernières versions, se retirent sans report.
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

- [x] **Tâche 0 — Relevé** (AC 3, 4, 5) : relire P1 à P13, A1 à A12 et chaque **E0** au code de la tête de branche ;
      mesurer les deux chapitres (avant) ; état de la 77-1c (si `done`, ajouter les chapitres à sa liste fermée).
- [x] **Tâche 1 — *Premiers pas*** (AC 1, 2, 3, 5) : six sections (D2), `sec:premiers-pas`, R001-R008 et R017-R019 ; retrait de la capture multi-devises (D5).
- [x] **Tâche 2 — *Onboarding*** (AC 1, 2, 3, 5) : trois sections (D2), `sec:onboarding`, `sec:premier-exercice`
      conservée, R009-R016, sort des passages selon D8.
- [x] **Tâche 3 — Note « chapitres réécrits » et renvois** (AC 6) : deux `\item` (la note compte aujourd'hui *Bienvenue*, *Facturation* et *Conseils* : les deux nouveaux se rangent dans l'ordre du manuel) ; les deux renvois de M7 ; mentions 0.18.0 et 0.19.1 à l'annexe ; note et ligne Ctrl+N de *Raccourcis clavier* (P11, P12) ; puce du sélecteur de langue de l'annexe (P2) ; note de *Gestion de votre compte* (P13).
- [x] **Tâche 4 — Mesure et gate** (AC 1, 8) : `mesure`, `structure`, `glossaire` après ; `textes_coherents` ;
      `make user` et `make admin`.
- [x] **Tâche « manuel »** (AC 7) : règles vérifiées au texte aplati du PDF.
- [x] **Tâche 5 — Écarts** (AC 4) : lister au Dev Agent Record ce qui sort du périmètre.

## Dev Notes

- **Prompts** : citent `docs/manual/guide-de-redaction.md`, `CLAUDE.md` (§ *Les cas rares s'écrivent*) et le manuel, PDF compris.
- **Issues à ouvrir par l'orchestrateur après recherche des doublons** (le développeur n'en ouvre aucune) :
  - **P7** : le texte `onboarding-mode-guided-desc` (`messages.ftl` l. 97) promet des « confirmations avant actions » que le mode Guidé ne fait pas ;
  - **L5** : la bulle « Recherche bientôt disponible » du champ de recherche (`+layout.svelte` l. 44-50), promesse de l'application elle-même ;
  - **M6** : la capture `md-reglage-multi-devises.png` est mal placée ; elle va dans `comptabilite-multi-devises.tex` ;
  - **P13** (note de *Gestion de votre compte*) : *Gestion de votre compte* (`gestion-de-votre-compte.tex` l. 10-17) répète R003 et promet « prévus pour une version ultérieure » : **pas d'issue**, c'est une promesse fausse de la documentation, retirée par cette story (P13) ;
  - **D3** : la bulle d'information et le bouton *Retour* relèvent de *Rapports comptables* et *Écritures comptables* ; à déplacer.
- **Fichiers** : les deux `.tex` ci-dessus, `bienvenue-dans-kesh.tex`, `annexes.tex`, `gestion-de-votre-compte.tex`, `tracabilite-journal-d-audit.tex` ; aucun test Rust à modifier sauf
  si une garde de `textes_coherents.rs` lit une phrase déplacée (`grep -n` de la phrase avant de la déplacer).
- **Références** : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-3, U2 et U3) ;
  fiche 77-2 (modèle) ; fiche 77-1a (guide, gabarit, glossaire).

## Dev Agent Record

### Agent et tête

Opus 5.5, 2026-12-08. Branche `story/77-3-premiers-pas-onboarding`, partie de `b93290993` ; commits : P4 remédiée et story
`in-progress` (`55f1c70ca`), *Premiers pas*, *Onboarding* avec note, annexes et renvois, Ctrl+N et intertitre, garde G18-bis
et ce Dev Agent Record (la tête exacte est celle du rapport de l'agent). Aucune migration, aucun code de production : seuls
des `.tex` changent, plus une garde de texte (`textes_coherents.rs`, G18-bis).

### Mesure (`scripts/langage-clair.py`, texte avant : tête `7075a6c7d` ; après : `--label`)

| | Avant | Après |
|---|---|---|
| *Premiers pas*, phrases ; au-dessus de 25 mots ; plus longue ; paragraphes > 5 phrases | 81 ; 26 ; 101 ; 5 | 138 ; 0 ; 24 ; 0 |
| *Onboarding*, phrases ; au-dessus de 25 mots ; plus longue ; paragraphes > 5 phrases | 66 ; 30 ; 140 ; 3 | 151 ; 0 ; 24 ; 0 |
| `structure`, erreurs ; sous-sections ; marqueurs (*Premiers pas*) | 12 ; 6 ; 0 | 0 ; 6 ; 11 |
| `structure`, erreurs ; sous-sections ; marqueurs (*Onboarding*) | 5 ; 2 ; 0 | 0 ; 3 ; 8 |
| `glossaire`, termes à éviter (*Premiers pas*, *Onboarding*) | 0 ; 1 (« relance ») | 0 ; 0 |
| Lignes des fichiers | 161 ; 60 | 192 ; 175 |

« Après » : tête `51546f0fe`, après la revue P1 (à la livraison, `296a6454c` : 121 et 118 phrases, 178 et 148 lignes). Journaux :
`kesh-gate-logs/e77/77-3/mesures-avant.txt`, `mesures-apres.txt` (livraison) et `mesures-revue-P1.txt`.

### Marqueurs (AC 2)

`cat premiers-pas.tex onboarding.tex | grep -o '% R0[01][0-9]' | sort | uniq -c` : dix-neuf lignes, toutes au compte 1
(R001 à R019). Onze dans *Premiers pas* (R001-R008, R017-R019), huit dans *Onboarding* (R009-R016).

### Greps négatifs de l'AC 3 (texte aplati ; avant = tête `7075a6c7d`, après = tête de branche)

Avant : P1 1 ; P2 1, 1, 1 ; P3 2 ; P4 2 et 4 ; P5 2 et 3 ; P6 1 et 1 ; P7 1 ; P10 1 ; P11 1 ; P12 1 ; P13 1 et 1. Après : **0 à
chaque ligne** (dix-sept motifs ; relevé dans `greps-negatifs-avant.txt`). Mentions 0.18.0 et 0.19.1 reportées à
`annexes.tex` (`sec:evolutions-par-version`) ; 0.11.0 et 0.17.4 retirées sans report. Plus de « Chemin A » ni de
« Récupération de mot de passe » en texte dans `gestion-de-votre-compte.tex` (l. 14, titre de la section) ni dans
`tracabilite-journal-d-audit.tex` : `\ref{sec:retrouver-mot-de-passe}` et `\ref{sec:explorer-demonstration}`.

### Compilation (AC 6, 8)

`make user` et `make admin` sur une copie de `docs/manual` (scratchpad de la session, dossier neuf) : les deux PDF
générés (3 passes, stables), 0 `undefined` aux deux journaux. Pages des deux chapitres relues en texte aplati et en
image (montage des pages 10 à 19 du PDF) : mise en page conforme. Les captures `setup-admin.png`, `onboarding-welcome.png`
et `onboarding-production.png` restent des cadres (fichiers absents du dépôt, comme avant). Aucun PDF commité.

### Gardes (AC 8)

`cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` : un premier essai a **échoué** (G18-bis,
`le_manuel_utilisateur_dit_comment_on_entre`) : la garde exigeait deux phrases de l'ancien chapitre (« Saisir votre
identifiant (nom d'utilisateur) et votre mot de passe », « L'administrateur de l'installation crée votre compte »).
Défaut de la fiche : la P4 avait écrit « pas de garde de `textes_coherents.rs` sur ces phrases ». Corrigé par la garde, qui
exige maintenant « Saisissez votre nom d'utilisateur et votre mot de passe » et « L'administrateur crée votre compte ».
Second essai (`--no-fail-fast`) : 44 tests, 44 verts (`gate-textes-2.log`). `cargo fmt --all -- --check` vert. **Gate
complet Rust, clippy, nextest du workspace et E2E : non lancés** (la story ne change aucun code de production ; gate
complet à l'orchestrateur avant la fusion, selon la voie de l'epic).

### Preuves au code (AC 4) et E0 tranchés

Relues à la tête de branche (fichier, ligne) :
- A1, R001 : `session_settings.rs` l. 7 ; `session-idle.svelte.ts` (doc de tête : événements comptés, `scroll` non écouté,
  avertissement une minute avant, moitié de N si N = 1).
- A3, R004 : `password_reset_tokens.rs` l. 5-9 et 25 (usage unique par `used_at IS NULL`, `expires_at = now + 30 min`) ;
  `messages.ftl` l. 2883 ; A4 : `lib.rs` l. 238-244 (`build_recovery_rate_limiter` : 5, 15 min, 30 min). **E0 tranché : prouvé.**
- A6 : `(app)/+layout.svelte` l. 248-293 et `sidebar-accordion.ts` l. 1-13 (un groupe déplié, `quotidien` par défaut,
  choix mémorisé) ; trois groupes `quotidien`, `mensuel`, `administration` (l. 101, 139, 163). **E0 tranché : prouvé.**
- A7 : menu utilisateur, rôle et bascule du mode pour l'administrateur (`+layout.svelte` l. 350-372).
- R006 : champ en lecture seule, `onfocus` (l. 44-50, 325-335). R007 : quatre langues grisées (l. 352-357).
- A8, R019 : `AccountInfo.svelte` (en-tête : cinq derniers mouvements, `newTab`, Échap, second clic, clic à côté) ;
  `account_summary.rs` l. 1-25 (exercice en cours à la date, ouverture, solde à la date) ; `routes/reports.rs` l. 372-376 et
  `services/mod.rs` l. 295-303 (« ne trace pas »). **E0 tranché : prouvé** ; « compte miroir » : aucune trace dans ce code,
  **retiré**.
- R018 : `return-scroll.svelte.ts` (doc de tête : filtres de l'adresse, `sessionStorage`, plafond de 50 entrées, geste de
  l'utilisateur, ligne surlignée prioritaire, position perdue au rechargement, plan comptable et comptes bancaires).
  **E0 tranché : prouvé.**
- A9 : `kesh-seed/src/lib.rs` l. 390 et 412-426 (la démonstration désigne les trois comptes de TVA). Le texte dit seulement
  « dont les comptes de TVA » et ne promet pas la validation sans réglage (D9). **E0 tranché : corrigé.**
- A10, A12, R014 : `onboarding.rs` l. 526-562 (caractères invisibles, 70 par partie, nom et adresse selon la QR-facture,
  IDE). R013 : `lock_state_at_step` l. 1515-1527 et `changes.org_type` l. 397.
- R010 : `sauvegarde-et-restauration.tex` l. 972 (le lien n'apparaît qu'à l'administrateur, disparaît au choix du parcours).
  **E0 tranché : prouvé.** R013 (dates figées) : `exercices-comptables.tex` l. 143 : prouvé.
- R011, R012 : `onboarding.rs` l. 292-345 (gardes de `reset_demo`, `KESH_PRODUCTION_RESET`), `kesh-seed/src/lib.rs`
  l. 515-529 (les fichiers de `KESH_DOCUMENTS_DIR` et les sauvegardes restent sur le disque), `messages.ftl` l. 114 et 118.
- Non relus par moi, repris de la validation P4 : `config.rs` l. 792-853, `auth.rs` l. 244, 283, 293 et 354-371,
  `login/+page.svelte` l. 85, `backup.rs` l. 34-39 et 250-280, `credit_notes.rs` l. 374-375.

### Remédiation de la revue P1 (Opus, tête `296a6454c`, 0/0/6/8)

Chaque prémisse a été relue au code ; aucun point n'est faux, aucun n'est écarté. PP = `premiers-pas.tex`, ON = `onboarding.tex`
(lignes à la tête `51546f0fe`).

| Point | Ligne lue | Correction |
|---|---|---|
| M1 | `company_invoice_settings.rs` l. 1703 (« Obligatoire → refus ; facultatif → réglage laissé vide ») ; `finalize_refusal_message` et `finalize_refusal_phrase` (`onboarding.rs`) ; lien de `OnboardingFinalizeScreen.svelte` | ON l. 160-163 et 170 : deux comptes obligatoires, cinq facultatifs, quand un compte est inutilisable, corriger puis *Réessayer* |
| M2 | `accounting_language_in_tx` (`onboarding.rs` : `load_chart(company.org_type)` puis création du plan à l'étape 4) ; `identite_societe` (`rapports.rs` l. 1101) | ON l. 89, 108 et 109 : effet du type d'organisation et de la langue comptable, plan créé dès ce choix |
| M3 | `setFyStart`, `fyEndTouched` (`onboarding/+page.svelte` l. 321-340) ; `defaultFiscalYearStart`, `defaultFiscalYearEnd` (`premier-exercice.ts` l. 35-53) ; `nom_par_defaut` (`exercice.rs` l. 33-38) | ON l. 117-119, intertitre *Le premier exercice* |
| M4 | `BalanceSheetView.svelte` l. 168 et 212 (la « i » et `MirrorOfNote` sur la même ligne) ; `account_summary.rs` l. 14-22 (mêmes aides que le grand livre) ; `opening.rs` l. 8-12 (ouverture : écritures **avant** le début) | PP l. 164 et 165. Le motif « aucune trace dans ce code » de l'écart 3 était faux |
| M5 | `forgot_password` et `reset_password` (`auth.rs`) : rien n'exige un oubli | PP l. 51 et 55 ; la section s'intitule *Changer ou retrouver son mot de passe*, étiquette inchangée |
| M6 | premier emploi sans définition | « la personne qui a installé Kesh » partout dans les deux chapitres, « souvent l'administrateur » au premier emploi (PP l. 42) ; même mot dans `tracabilite-journal-d-audit.tex` et `gestion-de-votre-compte.tex`. Pas d'entrée au glossaire : plus aucun mot de métier à définir |
| L1 | `login/+page.svelte` l. 168 | PP l. 22 : *Identifiant* (nom d'utilisateur) |
| L2 | `textes_coherents.rs`, G18-bis | motifs `sais(?:ir\|issez)` et `pass(?:ez\|er)` ; phrase exigée alignée sur L1 ; mutations ci-dessous |
| L3 | `facturation.tex`, *Corriger l'adresse et le nom* (R102 à R115) sans étiquette | étiquette `sec:corriger-adresse-nom` posée ; ON l. 139 et 140 |
| L4 | `config.rs` l. 1164 (`KESH_FEATURE_FORGOT_PASSWORD`) | PP l. 68 : qui active le lien, et de quoi dépend l'envoi |
| L5 | `enforce_recovery_rate_limit` (`auth.rs` l. 992-1000), appelée avec l'adresse IP par les deux routes | PP, tableau des refus : envois comptés ensemble, collègues compris |
| L6 | `grep '<AccountInfo'` et `'<LedgerIconLink'` ; commentaire C-744-11 de `LedgerIconLink.svelte` | PP l. 141-147 et 161 |
| L7 | `settings/invoicing/+page.svelte` l. 284 (`guardUnsavedChanges`), l. 683, 702 et 721 (icônes) ; `messages.ftl` l. 4820-4822 | ON l. 166 et 167 |
| L8 | aucun écouteur de `kesh:save` ; `JournalEntryForm.svelte` l. 916-926 | `annexes.tex` : Ctrl+S enregistre l'écriture, ailleurs sans effet ; « n'existe pas encore » retiré de `tracabilite-journal-d-audit.tex`. Trouvées dans les mêmes fichiers et retirées : « prévu dans une version ultérieure » (signature), « migration prévue » (PDF/A), « centre de notifications […] prévu » |
| Ctrl+N | `(app)/+layout.svelte` l. 58-61 : Kesh pose `preventDefault`, sans garantie qu'un navigateur le lui laisse | ON l. 31 et `annexes.tex` : selon le navigateur, une nouvelle fenêtre s'ouvre. Non essayé dans un vrai navigateur |

**Mise en page** : le titre *Onboarding*, seul en bas d'une page, et l'intertitre *Le premier exercice* sont gardés avec leur texte
par `\Needspace`.

**Mutations de G18-bis** (`mutation-G18bis.log`), posées tour à tour dans `gestion-de-votre-compte.tex` puis défaites (`git checkout`,
`touch`) : « Saisissez votre adresse e-mail et votre mot de passe. » : rouge, 1 écart ; « Vous pouvez aussi passer par votre compte une
fois connecté. » : rouge, 1 écart ; fichier restauré : vert.

### Inventaire de l'ancien texte, phrase par phrase (`4110a6b2e`)

**Gardée** : la règle est dans le chapitre, à la ligne dite. **Renvoyée** : le chapitre visé la porte, ligne lue. **Retirée** : motif.
Décompte des lignes des deux tableaux : 84 (43 et 41), dont 65 gardées, 3 renvoyées et 16 retirées.

#### *Premiers pas*

| Règle de l'ancien texte | Sort |
|---|---|
| L'administrateur crée le compte et transmet nom et mot de passe initial | gardée, PP l. 10 et 51 |
| Mot de passe de 12 caractères au moins | gardée, PP l. 69 |
| Changer son mot de passe : *Mot de passe oublié*, ou l'administrateur ; aucun écran | gardée, PP l. 51 et 68 |
| Premier utilisateur : création du compte administrateur | gardée, PP l. 10 et 14 ; détail au manuel d'administration, *Premier démarrage* |
| Connexion en trois étapes | gardée, PP l. 21-23 |
| Session : 60 minutes par défaut, réglage, message, saisie perdue dans tous les onglets | gardée, PP l. 36 |
| Avertissement une minute avant (30 secondes), *Rester connecté* | gardée, PP l. 37 |
| Activité : frappe, souris, molette, toucher, retour sur l'onglet, tous les onglets | gardée, PP l. 38 |
| Dictée, collage, glisser-déposer ; barre de défilement comptée à son début seulement | retirée : couvert par « toute activité dans Kesh » ; cas rare, l'avertissement prévient |
| Aperçu PDF, autre programme, autre onglet : ne comptent pas | gardée, PP l. 39 |
| Entrée et sortie du pointeur sur l'aperçu ; mises à jour que Kesh fait seul | retirée : mécanique sans geste à faire |
| Message de fermeture toujours en français | gardée, PP l. 189 (page de connexion) |
| Recharger ou ouvrir un onglet ne déconnecte pas | gardée, PP l. 40 |
| Deux onglets à la même seconde | retirée : cas rare sans effet sur les données (P9) |
| Cinq étapes de la récupération ; nom d'utilisateur ou adresse | gardée, PP l. 58-62 |
| Lien affiché seulement si la récupération est active ; adresse saisie | gardée, PP l. 68 |
| Même message que le compte existe ou non | gardée, PP l. 70 |
| Lien de 30 minutes, à usage unique, *Refaire une demande* ; cinq demandes en 15 minutes | gardée, PP l. 74-77 |
| Les autres sessions s'arrêtent, 15 minutes au plus par défaut | gardée, PP l. 80 |
| E-mail absent : indésirables, puis l'administrateur | gardée, PP l. 71 ; causes techniques (pas d'adresse) en l. 68 |
| Déconnexion : menu utilisateur, cette session seulement | gardée, PP l. 29, 30 et 41 |
| Ordinateur partagé : se déconnecter | gardée, PP l. 43 |
| Cookies *HttpOnly Secure* | retirée : détail technique, sans geste |
| Trois groupes, un seul déplié, second clic, groupe de la page | gardée, PP l. 88, 100 et 101 |
| Page absente du menu : dernier choix, *Quotidien* par défaut, mémorisé | gardée, PP l. 102 |
| Ctrl+F ne déplie pas un groupe | retirée : comportement du navigateur, non une règle de Kesh |
| Logo, nom de la comptabilité, survol, titre de l'onglet, effet d'une correction | gardée, PP l. 103 et 104 |
| Champ de recherche | gardée et corrigée, PP l. 107 (P1) |
| Menu utilisateur : rôle, déconnexion, bascule du mode pour l'administrateur | gardée, PP l. 105 et 106 |
| Le compte d'une ligne ouvre le grand livre, lignes surlignées, sauf brouillon | gardée, PP l. 121 et 128 |
| *Retour* et *Suivant* : filtres de l'adresse, hauteur | gardée, PP l. 115 |
| Ce que *Retour* ne rend pas ; bascules | gardée, PP l. 129 |
| Hauteur bornée, page lente, geste de l'utilisateur, ligne surlignée, rechargement | gardée, PP l. 130 et 131 |
| Où se trouve la « i » ; survol général à côté d'un champ | gardée, PP l. 141-147 et 161 |
| Contenu de la bulle, date du contexte (période, filtre, saisie, écriture, jour) | gardée, PP l. 160 et 162 |
| Exercice en cours à cette date ; côté naturel, comme au grand livre ; écart avec un rapport partiel | gardée, PP l. 163 |
| Compte miroir : zéro ; premier exercice : ouverture nulle | gardée, PP l. 165 et 164 |
| Fermeture : Échap, second clic, clic à côté ; nouvel onglet depuis une saisie ; pas d'audit | gardée, PP l. 166-168 |
| Ordre de *Tab* et *Maj+Tab*, place de la « i », champ cliqué qui garde la main | retirée : comportement attendu du clavier |
| Quatre langues ; langue de l'installation par `KESH_LANG`, français par défaut ; non réglable à l'écran | gardée, PP l. 176, 180 et 185 |
| Langue des documents, contact sans langue ; avoir et e-mail de réinitialisation | gardée, PP l. 186 et 187 |
| Sélecteur prévu ; contrôles automatiques ; avant la 0.11.0 | retirée : promesses et historique (P2, P4, P6) |
| Traductions non relues ; signaler ; refus du serveur en français | gardée, PP l. 188 et 189 |

#### *Onboarding*

| Règle de l'ancien texte | Sort |
|---|---|
| Assistant à la première connexion, deux parcours | gardée, ON l. 11 |
| Démonstration : société, plan, exercice, taux, réglages de facturation et comptes de TVA ; rien d'autre ; libre | gardée, ON l. 42-51 |
| Une facture avec TVA « s'y valide sans réglage préalable » | retirée : conséquence des comptes désignés, déjà dits, sans promettre la TVA (D9) |
| Une société ; réinitialisation, variable, refus même à l'administrateur | gardée, ON l. 73-76 |
| Vide tout ; garde utilisateurs et clés ; désactive le serveur MCP | gardée, ON l. 77 et 78 |
| Type d'organisation : détermine le plan, définitif | gardée, ON l. 108 et 110 |
| Langue comptable : comptes et rapports, indépendante de l'interface | gardée, ON l. 109 |
| Raison sociale, ou nom d'une personne | gardée, ON l. 136 |
| Pays en code de deux lettres, CH par défaut | gardée, ON l. 139 |
| Pays inconnu refusé ; longueurs ; caractères de la QR-facture | renvoyée à `sec:corriger-adresse-nom` : `facturation.tex` l. 359, 366-372 et 378-381, lues |
| Adresse corrigée ensuite dans les paramètres | gardée, ON l. 140 |
| IDE facultatif, à renseigner | gardée, ON l. 138 |
| Refus affiché avec son motif, parfois en français | gardée, ON l. 140 et PP l. 189 |
| Prénom ou nom fait de caractères invisibles : message et remède | gardée, ON l. 137 |
| Message différent quand un seul des deux champs est rempli | retirée : le message de l'écran se suffit |
| Dates proposées, fin recalculée, nom de l'exercice | gardée, ON l. 117-119 |
| Aucune borne de durée ; deux boutons qui créent l'exercice ; refus des dates ; boutons inactifs | gardée, ON l. 122-130 |
| Forme JJ.MM.AAAA ; période rappelée sous les champs | retirée : visible à l'écran, et la forme du champ est celle du navigateur |
| Dates définitives ; le premier jour date l'écriture d'ouverture | gardée, ON l. 120 et 121 |
| Compte bancaire : champs, facultatif, 1020, liste des comptes liés, sans lien pas de réconciliation, modifiable | gardée, ON l. 147-152 |
| Description : caractères refusés, code Unicode et position | renvoyée à `sec:comptes-bancaires` : `comptes-bancaires.tex` l. 8, lue ; les 60 caractères restent ici, ON l. 151 |
| Position comptée dans l'assistant depuis le premier caractère non blanc | retirée : cas rare sans effet |
| Plan créé dès la langue comptable | gardée, ON l. 89 |
| Client de l'API sans dates | retirée : hors du manuel utilisateur (P10) |
| Comptes désignés, choix non remplacé, réglages déjà enregistrés, obligatoires et facultatifs, inutilisables | gardée, ON l. 159-163 |
| Un *Enregistrer* sans rien changer ne compte pas | gardée par « modifié et enregistré », ON l. 163 |
| Multi-devises activé avant la fin : compte en devise jamais désigné | gardée, ON l. 162 |
| Multi-devises : compte de gains ou de pertes refusé comme compte de produit | renvoyée à `sec:multi-devises` et à sa sous-section des comptes : `comptabilite-multi-devises.tex` l. 29, lue (renvoi en ON l. 164) ; le message du refus nomme le compte, ON l. 170 |
| Exercice en francs suisses ; comptes de change non réglés | gardée, ON l. 164 |
| Écrans de fin, ne pas fermer la page, récapitulatif sans IBAN, ce qui reste à faire, *Commencer* | gardée, ON l. 99, 100 et 168 |
| Récapitulatif illisible ; assistant rechargé une fois terminé | retirée : cas rares sans effet |
| Échec : motif, lien, *Réessayer*, dates modifiables | gardée, ON l. 169 et 170 |
| Touche Entrée dans un champ de date | retirée : comportement attendu du clavier |
| Interruption : bannière, *Terminer la configuration*, dates gardées pour l'onglet | gardée, ON l. 171 et 172 |
| Démonstration : message de chargement | gardée, ON l. 59 |
| Comptes de TVA à désigner, message du refus | gardée, ON l. 165 |
| Icône du grand livre ; modifications non enregistrées ; déconnexion | gardée, ON l. 166 et 167 |
| Remis à sa valeur, un réglage ne retient plus rien | retirée : rien n'est alors à enregistrer |
| Comptes bancaires et plan modifiables ensuite | gardée, ON l. 108, 147 et 152 |
| Mode : réglé par l'administrateur, pour tous ; ce qu'il change ; ni confirmation ni droit | gardée, ON l. 28-32 |
| Mode guidé « recommandé » | retirée : promesse (P7) |

### Contrôles après la revue P1 (tête `51546f0fe`)

- Dix-neuf marqueurs, chacun une fois (onze et huit). Les dix-sept greps négatifs de l'AC 3 rendent toujours 0, ainsi que les huit
  ajoutés par la revue (promesses de `annexes.tex` et de `tracabilite-journal-d-audit.tex`, « exploitant ») : `greps-negatifs-revue-P1.txt`.
- `make user` et `make admin` sur une copie neuve : verts, 0 `undefined` aux journaux. Pages 13 à 20 du manuel utilisateur relues en image.
- `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` : 44 tests, 44 verts (`gate-textes-revue-P1.log`). `cargo fmt --all -- --check`
  vert. Gate complet non lancé.

### Écarts à la fiche

*Les points 1 à 3 décrivent la livraison (`296a6454c`) ; la revue P1 a remplacé « l'exploitant » par « la personne qui a installé
Kesh » (M6) et rétabli la plupart des détails du point 3 : l'inventaire ci-dessus fait foi.*

1. **R007, qui règle la langue.** La fiche écrit « l'administrateur seul ». Le texte écrit « l'exploitant » (`KESH_LANG`,
   hors de l'application), en cohérence avec L4 de la validation P4 (une variable d'environnement n'est pas un réglage
   de l'administrateur de l'application). À confirmer en revue.
2. **R003, R005, R011, R017** disent « l'exploitant » pour ce qui se règle hors de l'application (minimum de mot de passe,
   durée du jeton, `KESH_PRODUCTION_RESET`, blocage de la connexion), conformément à L4.
3. **Détails de l'ancien texte retirés** (cas rares sans effet sur les comptes, D6, ou sans règle) : recherche dans la page
   (Ctrl+F) et groupe replié, ordre de *Tab* dans la bulle, « compte miroir », solde d'ouverture nul du premier exercice,
   nom « Exercice 2026/2027 » et récapitulatif des dates proposées, icône *Grand livre* et dialogue des modifications non
   enregistrées de *Facturation* (D8), description du compte bancaire de 60 caractères (renvoi à *Comptes bancaires*).
4. **P9** : cas rare des deux onglets, **retiré**.
5. **Garde G18-bis** modifiée (test Rust de texte) : la fiche ne prévoyait pas de toucher `textes_coherents.rs` et la P4 en
   affirmait l'absence de garde ; le premier gate l'a démentie.
6. **Captures** : `onboarding-production.png` suit la liste d'étapes, non l'étape 3 (la liste reste d'un seul tenant) ;
   `md-reglage-multi-devises.png` retirée du chapitre (D5).

### Défauts de Kesh trouvés en chemin (à signaler, sans issue ouverte par le développeur)

- `messages.ftl` fr-CH l. 97 (`onboarding-mode-guided-desc`) : « confirmations avant actions » promet ce que le mode Guidé
  ne fait pas (P7) ; le manuel le dit désormais en toutes lettres.
- `(app)/+layout.svelte` l. 44-50 et `messages.ftl` l. 196 : bulle « Recherche bientôt disponible » sur un champ en lecture
  seule (L5).
- `demo-reset-forbidden` (« Seul un administrateur peut réinitialiser cette instance ») s'affiche aussi à un administrateur
  quand `KESH_PRODUCTION_RESET` manque (message trompeur ; déjà connu du manuel d'administration).
- Le dialogue de réinitialisation (`demo-reset-confirm-body`) ne parle que des données de démonstration alors que tout ce
  que vous avez saisi part aussi (R012).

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
- 2026-12-08 : mise à jour après la fusion de `epic/77-documentation-langage-clair` à `4110a6b2e` (main v0.25.1), sans conflit
  (Opus 5.5). Prémisses relues : numéros de ligne de `lib.rs` (+12 à partir de l. 593 : 1255, 1410 et 1424-1465 deviennent
  1267, 1422 et 1436-1477 ; l. 238-244 et 586-589 inchangées), de `messages.ftl` fr-CH (+16 à +51 : 2867, 3684, 3692-3694,
  3710 et 4913-4915 deviennent 2883, 3705, 3713-3715, 3731 et 4964-4966 ; l. 97, 106-108, 114, 118 et 196 inchangées),
  de `credit_notes.rs` (l. 358-364 devient 374-375), de `tracabilite-journal-d-audit.tex` (l. 130-134, 132 : 134-143, 136) et de
  `premier-demarrage.tex` (l. 462 : 466) ; `(app)/+layout.svelte`, `login`, `onboarding`, `kesh-seed`, `backup.rs`, `config.rs` et
  `auth.rs`, absents du diff depuis `b1323705a`, inchangés. Fenêtre des quinze dernières versions : v0.25.1 à v0.17.7 (non plus
  v0.24.1 à v0.17.5). P1 corrigée (le toast vient au focus, non au clic). P11 et P12 ajoutées (annexe *Raccourcis clavier* :
  promesse Ctrl+K retirée, Ctrl+N corrigé). D9 ajoutée (TVA incomplète de *Bienvenue*) ; M7 : plus d'issue, la 77-4 retire la
  promesse. Les règles de la v0.25.0 (lots de paiement, champ de compte, frais de rappel) et de la v0.25.1 ne touchent aucune
  règle R001 à R019. Passe de validation P2 (Sonnet) à lancer : `77-3-validate-prompt-p2.md`.
- 2026-12-08 : validation P2 (Sonnet, tête `017acdfba`) 0/0/3/6, défauts d'origine, aucun recyclage (variante simple sans objet).
  Remédiée en un lot : M1 (A2 et R003 : 12 caractères au moins, davantage si l'administrateur l'exige, les trois écrans à
  12 en dur cités ; ligne 694 du manuel d'administration) ; M2 (la puce du sélecteur de langue de `annexes.tex` l. 144 entre
  dans P2, la note de `gestion-de-votre-compte.tex` l. 10-15 devient P13, tous deux retirés dans cette story et au
  périmètre, treize promesses) ; M3 (R014 : prénom et nom, caractères invisibles, adresse, IDE) ; L1 (R018, plan comptable),
  L2 (0.18.0 après 0.19.1), L3 (références), L4 (R010), L5 (deux sections au lieu d'une : six pour *Premiers pas*), L6 (R016,
  échec de la mise en place). Règles : toujours dix-neuf marqueurs, onze et huit. Passe P3 (Opus) à lancer :
  `77-3-validate-prompt-p3.md`.
- 2026-12-08 : validation P3 (Opus, tête `7075a6c7d`) 0/0/3/6 ; M3 (grep négatif de P2 devenu muet sur `premiers-pas.tex`) et L2
  (AC 3 « sur les deux fichiers ») naissent de la remédiation de la P2, les autres sont d'origine. Remédiée en un lot : M1
  (R013 : l'assistant n'a pas de retour en arrière ; type d'organisation, langue des documents, langue comptable et IDE, même
  laissé vide, ne se modifient plus ; chaque champ lu à sa route unique, `onboarding.rs` l. 397, 452, 1722 et 1783, sous
  `lock_state_at_step`) ; M2 (R017 : blocage après cinq échecs en 15 minutes pour 30 minutes, valeurs par défaut de `config.rs`,
  réglables par l'administrateur ; jointe à R017, aucun décompte ne change) ; M3, L2 et L3 (une seule méthode pour tous les
  greps négatifs, texte aplati ; relevé de l'AC 3 en tableau, chaque motif lu à une occurrence ou plus ; la colonne « Grep
  négatif » de la table des promesses retirée ; P8 et P9 gardées sans grep, onze promesses retirées ou corrigées) ; L1 et L4
  (Ctrl+N renvoie à *Onboarding*, la phrase sur *Échap* reste) ; L5 (R014 : raison sociale ou prénom et nom, NPA et localité,
  `\ref` vers `sec:coordonnees-emetteur`) ; L6 (tous les numéros de ligne relus ; périmés corrigés, dont A9, l'omission du dossier
  des documents, `McpServerSettings::defaults`, R010 l. 972 ; les « texte actuel U2/U3 l. N » deviennent « texte actuel du
  chapitre »). Règles : toujours dix-neuf marqueurs, onze et huit. Passe P4 (Sonnet) à lancer : `77-3-validate-prompt-p4.md`.
- 2026-12-08 : validation P4 (Sonnet, tête `b93290993`) 0/0/0/5, aucun recyclage ; validation terminée. Cinq LOW de texte corrigés en un lot : L1 (R013 : dates figées une fois l'exercice créé, saisies avant à l'écran du compte bancaire), L2 (intitulés *Traçabilité (journal d'audit)* et *Ce que fait Kesh*), L3 (R014 : code du pays, nom complet, caractères QR et NPA renvoyés à *Facturation*), L4 (« l'exploitant » pour R011 et R017), L5 (identifiant M7 du périmètre seul, la note de *Gestion de votre compte* devient P13). Développement lancé (Opus 5.5).
- 2026-12-08 : développement (Opus 5.5) : *Premiers pas* (six sections, R001-R008 et R017-R019) et *Onboarding* (trois sections, R009-R016) réécrits ; note de *Bienvenue* (deux `\item`), annexe (0.18.0 et 0.19.1, puce du sélecteur, Ctrl+N, note de *Raccourcis clavier*), note de *Gestion de votre compte* et deux renvois en `\ref` ; garde G18-bis adaptée aux phrases neuves. Mesures, greps négatifs, compilation et gate ciblé `textes_coherents` (44/44) au Dev Agent Record. Statut `review`. Revue P1 (Opus) à lancer : `77-3-review-prompt-p1.md`.
- 2026-12-08 : revue P1 (Opus, tête `296a6454c`) 0/0/6/8, tous d'origine. Remédiée en un lot (Opus 5.5), aucun point écarté : M1 (comptes obligatoires et facultatifs, remède avant *Réessayer*), M2 (effet du type d'organisation et de la langue comptable), M3 (dates proposées et nom du premier exercice), M4 (bulle : compte miroir et premier exercice), M5 (changer son mot de passe sans l'avoir oublié), M6 (« la personne qui a installé Kesh » au lieu de « l'exploitant »), L1 à L8, réserve sur Ctrl+N. Ancien texte rangé règle par règle au Dev Agent Record. G18-bis élargie à l'impératif et à l'infinitif, deux mutations vues rouges. Gate ciblé `textes_coherents` 44/44 ; gate complet à l'orchestrateur. Passe P2 (Sonnet, complète) à lancer : `77-3-review-prompt-p2.md`.
- 2026-12-08 : revue P2 (Sonnet, tête `1546bc0d8`) 0/0/0/3, boucle terminée. LOW de texte corrigés par l'orchestrateur, vérifiés par `grep` : L1, la promesse d'une signature électronique retirée du manuel d'administration (`securite.tex`, `conformite-legale-suisse.tex`) ; L2, la liste de l'annexe s'intitule « Ce que Kesh ne fait pas » ; L3, phrase ambiguë du mot de passe initial. Gate complet Rust et frontend à jouer ; pas d'E2E : seuls des textes et un test Rust changent.
- 2026-12-08 : gate vert sur `c8d7a0440`, story terminée (`done`). Station (run `20261208-134706`) : `gate-ci` 7479 passés, 0 échoué, 24 ignorés ; frontend, Vitest 7022 verts. Pas d'E2E complet : seuls des textes du manuel et un test Rust changent.
