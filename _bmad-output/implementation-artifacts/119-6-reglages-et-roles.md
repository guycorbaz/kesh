# Story 119-6 : réglages, rôles et bandeau (lot de 7 bugs simples)

Status: done

*Fiche rédigée le 2026-12-27 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `51c57eb72` (branche `epic/119-bugs-simples`, code identique à `main` `d739ad788`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-119-bugs-simples.md`, § *119-6*. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.30.0 (provisoire). Frontend et catalogues seulement : ni Rust, ni migration, ni changement d'API, ni code de TVA.*

## Story

En tant qu'utilisateur de Kesh, quel que soit mon rôle,
je veux que l'écran dise ce que le geste fera vraiment et ne m'offre pas ce qui me sera refusé,
afin de ne pas agir sur un texte faux.

## Comment lire cette fiche

- **Une section par issue, indépendante**, sauf § 1 et § 2 (même page).
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.

Chemins : `R` = `frontend/src/routes/(app)` ; `F` = `frontend/src/lib/features`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #2091 | P3 | `R/settings/email-templates/+page.svelte`, quatre catalogues |
| 2 | #2096 | P3 | même page, quatre catalogues |
| 3 | #2135 | P3 | `R/accounts/groups/+page.svelte`, quatre catalogues |
| 4 | #1931 | P3 | `R/accounts/+page.svelte`, quatre catalogues |
| 5 | #2177 | P3 | `F/bank-import/BankProfileForm.svelte`, `BankProfileList.svelte`, `R/bank-import/profiles/[id]/+page.svelte`, quatre catalogues |
| 6 | #2181 | P3 | `F/fiscal-years/FiscalYearChecks.svelte`, `R/settings/fiscal-years/+page.svelte` |
| 7 | #940 | P3 | `frontend/src/lib/shared/components/DegradedBanner.svelte`, quatre catalogues |

Cinq modules : modèles d'e-mail, plan comptable, profils d'import, exercices, bandeau partagé.

## § 1 — #2091 : les niveaux qui héritent du Générique gardent l'ancien texte

**Défaut.** `reloadCurrent` ne relit que la combinaison active. Après avoir enregistré ou restauré le *Générique* des rappels, les niveaux qui le reprennent montrent l'ancien texte jusqu'au rechargement de la page.

**Correctif.** Une fonction `reloadInherited(lang)`, appelée quand la combinaison envoyée est un rappel de **niveau 0**, après chacun des trois gestes : enregistrement, restauration, relecture après un 409. Elle relit `listEmailTemplates()` et, pour chaque rappel de niveau 1 ou plus de cette langue **dont la réponse porte `version === null`** :

- elle remplace `templatesMap[key]` ;
- elle remplace le brouillon **seulement s'il n'est pas modifié** : égal, au moment de la réponse, au texte de l'ancienne valeur de `templatesMap`. Un brouillon en cours reste intact.

Échec : le geste, lui, a réussi. Un `notifyError` le dit : « Les niveaux qui reprennent le Générique n'ont pas pu être relus : rechargez la page. » Clé neuve.

**Test rouge** (`email-templates-page.test.ts`). Générique enregistré → *Rappel 1*, qui hérite, montre le nouveau texte. Restauré → de même. Brouillon du *Rappel 2* modifié → gardé. Niveau personnalisé (`version` non nulle) → inchangé. Relecture en échec → l'avis, et l'enregistrement reste dit réussi. Contre-preuve : enregistrer le *Rappel 1* ne relit pas la liste.

**Manuel.** `premier-demarrage.tex` (administration), R1551 : la « Limite connue » est retirée, le correctif la supprime (trouvé à la revue de fusion avec la 119-1, 2026-12-27).

## § 2 — #2096 : restaurer un niveau de rappel annonce « le modèle par défaut »

**Défaut.** `email-templates-restore-confirm-body` et `email-templates-restored` disent que le texte est « remplacé par le modèle par défaut ». Pour un rappel de niveau 1 ou plus, c'est le Générique qui revient s'il est personnalisé.

**Correctif.** Trois clés propres à ces niveaux (confirmation, message d'après, titre), quatre catalogues ; les deux clés actuelles restent pour l'envoi de facture et le *Générique* :

- confirmation : « Votre texte personnalisé pour ce niveau et cette langue sera supprimé. Le niveau reprendra le Générique de cette langue s'il est personnalisé, sinon le modèle fourni. Cette action est irréversible. »
- après : « Texte du niveau supprimé ».

Le titre du dialogue, pour ces niveaux : « Supprimer le texte de ce niveau ? » Le bouton *Restaurer le défaut* garde son nom, que le manuel cite.

**Test rouge.** Niveau 1 : les textes neufs ; niveau 0 et envoi de facture : les textes d'aujourd'hui.

**Manuel.** `facturation.tex:880` (R456) dit déjà la règle : inchangé.

## § 3 — #2135 : l'aperçu des groupes tait que les comptes bancaires n'ont pas été lus

**Défaut.** `R/accounts/groups/+page.svelte:89` : `listBankAccounts(true, true).catch(() => [])`. La lecture en échec passe pour « aucun compte bancaire » ; l'aperçu n'annonce plus un refus que le serveur opposera.

**Correctif.** Un état `banksFailed`. Dans la section `account-groups-preview`, un avis `role="alert"` : « Les comptes bancaires n'ont pas pu être lus : l'aperçu ne signale pas ceux qui ne peuvent pas devenir des groupes. » Bouton *Réessayer* (clé existante), qui ne relit que cette liste : ni le plan, ni la sélection, ni les choix ne bougent. Une réponse dépassée par *Recharger le plan* est ignorée (`loadSeq`). **La confirmation reste possible** : le serveur refuse (`ACCOUNT_PARENT_BANK_LINKED`). Récrire le commentaire.

**Test rouge** (`groups-page.test.ts`). Lecture en échec → le plan et l'avis, bouton de confirmation non bloqué par lui ; *Réessayer* réussi → l'avis disparaît, l'erreur du compte lié paraît, la sélection est gardée, `fetchAccounts` n'est pas rappelé. Une liste vide reçue : pas d'avis.

**Manuel.** `plan-comptable.tex`, après la phrase « La page le signale par une erreur… » (vers `:207`) : « Si Kesh n'a pas pu lire les comptes bancaires, l'aperçu le dit ; la confirmation les contrôle quand même. »

## § 4 — #1931 : le lien « paramètres de facturation » pour un compte réglé ailleurs

**Défaut.** `R/accounts/+page.svelte:1278` : lien fixe vers `/settings/invoicing`. Le compte de produit des frais de rappel (`dunningFeeIncome`) se règle dans *Rappels débiteurs*.

**Correctif.** Deux liens possibles : `/settings/dunning` (« Modifier les réglages des rappels », clé neuve) si la liste contient `dunningFeeIncome` ; le lien actuel si elle contient un autre code, ou si elle est vide. Les deux s'affichent quand les deux cas se présentent. Toujours à l'Administrateur seul.

**Test rouge** (`accounts-page.test.ts`). `['dunningFeeIncome']` → le seul lien des rappels ; `['receivable']` → le seul lien actuel ; les deux codes → les deux liens ; Comptable → aucun.

**Manuel.** `plan-comptable.tex:324` : la parenthèse « un administrateur voit un lien pour y aller, qui mène à l'écran *Facturation* --- y compris… » devient « un administrateur voit le lien vers l'écran du réglage : *Facturation*, ou *Rappels débiteurs* ».

## § 5 — #2177 : la Consultation édite un profil d'import que Kesh refusera

**Défaut.** `BankProfileForm.svelte` ne connaît pas le rôle. La Consultation remplit le formulaire, clique *Mettre à jour*, et reçoit un 403.

**Correctif.** Une prop `readonly` (faux par défaut) :

- un `<fieldset disabled={readonly}>` sans bordure autour des champs ; *Mettre à jour* n'est pas rendu ; `handleSubmit` sort aussitôt si `readonly` ;
- la page `[id]` la calcule comme la liste (`Admin` ou `Comptable` écrivent). Titre et `<title>` : « Profil bancaire » ;
- `BankProfileList` a déjà `canWrite` : le lien *Éditer* devient *Voir* s'il est faux. Reprendre une clé existante si une porte ce mot seul dans les quatre langues, sinon une clé neuve.

La page de création renvoie déjà la Consultation à la liste : inchangée.

**Test rouge.** `profile-page.test.ts` : Consultation → champs inactifs, valeurs lisibles, pas de bouton, titre neuf ; Comptable et Administrateur → comme aujourd'hui. `profiles-page-role.test.ts` : *Voir* contre *Éditer*. Relancer `formulaires-inventory.test.ts`, qui compte les formulaires.

**Manuel.** `import-bancaire.tex:233` (R1752) : « Le rôle *Consultation* lit la liste et chaque profil, sans pouvoir le modifier. Il ne voit ni *Nouveau profil*, ni *Mettre à jour*, ni *Supprimer* ; … »

## § 6 — #2181 : « Préparer la clôture » offre à la Consultation des liens sans issue

**Défaut.** `FiscalYearChecks.svelte:229-250` : quatre liens de rapprochement (PayPal, Wise, Stripe, réconciliation bancaire) offerts à tous, alors que toutes ces lectures sont réservées au Comptable. **Un cinquième, que l'issue ne nomme pas** : *Ouvrir les documents à traiter* (`:287`), dont la page renvoie la Consultation à une autre liste (`supplier-invoices/import/+page.ts:15`).

**Correctif.** Une prop `canAct`, fausse par défaut, que la page branche sur `canMutate`, comme `canRevalue`. Les cinq liens ne sont rendus que si elle est vraie. Les textes, nombres et noms de comptes restent. Les autres liens (comptes bancaires, factures, écritures, grand livre) restent : la Consultation lit ces écrans.

**Test rouge** (`FiscalYearChecks.test.ts`). `canAct` faux → aucun des cinq liens, chaque texte présent, les autres liens présents ; vrai → les cinq. Les montages existants qui attendent un de ces liens reçoivent `canAct: true`.

**Manuel.** `exercices-comptables.tex`, § *Préparer la clôture*, fin du premier paragraphe : « Le rôle *Consultation* n'y voit pas les liens vers le rapprochement ni vers les documents à traiter, réservés au Comptable et à l'Administrateur. »

## § 7 — #940 : le bandeau accuse la base de données pour une coupure du réseau

**Défaut.** `DegradedBanner.svelte:14` et `db-unavailable-banner` : « Base de données temporairement indisponible ». Le bandeau paraît aussi quand le serveur est injoignable ou trop lent (`api-health.svelte.ts`, en-tête).

**Correctif.** Un texte qui ne nomme pas la cause, même clé, quatre catalogues et repli : « Kesh ne répond pas normalement. Vérifiez votre connexion et l'état de votre dernière opération avant de recommencer. » Ni `api-client.ts` (TVA) ni `api-health.svelte.ts` ne changent.

**Test rouge.** `DegradedBanner.test.ts:27-28` attend le texte neuf, et l'absence de « Base de données ». À adapter : `frontend/tests/e2e/db-resilience.spec.ts:61`.

**Manuel.** `conseils-d-utilisation-au-quotidien.tex:122` (R1974) : « Quand Kesh ne répond pas normalement (réseau, serveur ou base), un bandeau le dit. » `facturation.tex:121` (R1821) : « Un bandeau « Kesh ne répond pas normalement » peut s'afficher à côté de l'avis : l'avis fait foi. »

## Recoupements

Relus le 2026-12-27 par `git diff --name-only origin/main...<branche>`.

| Branche | Fichier commun | Suite |
|---|---|---|
| **118-8** (rappels) | aucun fichier de production. Elle change les réglages, niveaux et dialogues des rappels, **ni les modèles d'e-mail, ni leur page** | `facturation.tex` et catalogues : autres blocs |
| TVA (`8e056edc9`), Epic 80 | `plan-comptable.tex` | § 3 et § 4 : deux phrases ; le second arrivé adapte |
| Epic 41 (`08ae2848f`) | `R/settings/fiscal-years/+page.svelte` | § 6 : il ajoute l'avis des pièces à rattacher au dialogue de clôture, nous une prop au panneau ; le second arrivé résout |
| **Epic 115** (contributeur, en cours) | aucun fichier annoncé ici | **le second arrivé adapte** ; à recontrôler à la clôture |
| toutes | quatre catalogues, `i18n-keys.test.ts`, `notice-inventory.test.ts` | chacun son bloc ; compteurs recomptés |

## Tâches

- [x] 0. Rejouer les prémisses et les lignes citées.
- [x] 1 à 7. Une par section : test rouge, correctif, manuel, commit.
- [x] 8. Greper chaque symptôme : autre lecture `.catch(() => [])` qui fait taire un avis ; autre texte « Base de données … indisponible » à l'écran ; autre lien offert à un rôle que la page visée renvoie. Un site hors des fichiers ci-dessus se relève, il ne s'ajoute pas.
- [x] 9. Compteurs i18n et inventaires recomptés depuis la source.
- [x] 10. Recette visuelle, base de démonstration, captures hors du dépôt : dialogue de restauration d'un niveau (§ 2), avis de l'aperçu (§ 3), les deux liens (§ 4), profil en lecture et liste (§ 5), panneau de clôture en Consultation (§ 6), bandeau (§ 7).
- [x] 11. Gate frontend et E2E complets à la clôture, et `cargo nextest` des catalogues (`kesh-i18n`) ; `textes_coherents` lancé, non modifié.

## Notes de version (à reprendre au CHANGELOG)

- Modèles d'e-mail : enregistrer ou restaurer le *Générique* met à jour à l'écran les niveaux qui le reprennent.
- Modèles d'e-mail : restaurer un niveau de rappel dit ce qui le remplacera.
- Modèles d'e-mail : changer d'onglet pendant un enregistrement ou une restauration ne remplace plus un texte en cours de saisie sur un autre onglet.
- Groupes de comptes : l'aperçu dit quand les comptes bancaires n'ont pas pu être lus.
- Archivage d'un compte : le lien mène au réglage qui désigne le compte, rappels compris.
- Consultation : un profil d'import s'ouvre en lecture ; *Préparer la clôture* n'offre plus de lien vers un écran réservé.
- Le bandeau d'indisponibilité ne met plus en cause la base de données quand c'est le réseau.

## Angles morts assumés

- § 1 : un autre onglet du navigateur ne se met pas à jour ; un brouillon modifié garde son texte, tiré de l'ancien Générique.
- Modèles d'e-mail, geste poursuivi pendant un envoi (tous antérieurs à la story, aucune donnée fausse) :
  - restauration fermée par Échap : sa réponse ferme le dialogue ouvert entre-temps pour un autre niveau, sans que rien n'ait été envoyé pour celui-ci. Si elle échoue, l'erreur n'est vue nulle part, ou paraît dans ce second dialogue ; le badge reste « Personnalisé » ;
  - enregistrement refusé pour une variable inconnue après un changement d'onglet : la liste « Variables inconnues » s'affiche sous un autre brouillon ;
  - saisie poursuivie sur l'onglet envoyé : ce qui est tapé pendant l'aller-retour est remplacé à la réponse.
- § 3 : après *Réessayer*, le focus rendu à l'aperçu y ramène aussi la page de qui a défilé pendant la lecture ; et aucun test ne tient la règle « ne pas reprendre le focus à qui l'a porté ailleurs ».
- § 7 : le bandeau s'affiche toujours au premier échec réseau, sans attendre le sondage de `/health` ; l'issue le suggérait aussi, mais `api-client.ts` appartient à la TVA. Le texte neuf reste vrai dans ce cas.
- § 5 et § 6 : un rôle changé pendant que la page est ouverte ne se voit qu'au rechargement ; le serveur refuse.

## Questions au Project Lead

Aucune.

## Change Log

- 2026-12-27 : fiche rédigée. Écarts avec le fichier d'epic : § 6 retire aussi un cinquième lien, vers les documents à traiter ; § 5 change aussi le libellé *Éditer* de la liste.
- 2026-12-27 : validation P1 (Sonnet), 0/0/0/2 : textes corrigés (§ 2, *Recoupements*). **Validation terminée.**
- 2026-12-27 : développement (Opus 5.6), les sept issues faites, aucune sortie. Écarts et précisions :
  - § 1 : la relecture ignore aussi un niveau enregistré pendant qu'elle court, et une réponse dépassée dans la même langue. Le compte des relectures était d'abord commun aux langues : un geste en allemand faisait perdre la relecture du français. Trouvé par une mutation qui survivait, corrigé, deux cas de test.
  - § 3 : le bouton *Réessayer* est sous le texte, non à côté : la capture montrait un texte réduit à deux mots par ligne.
  - § 5 : clé neuve pour *Voir* ; la clé existante de ce mot appartient à un autre domaine.
- 2026-12-27 : revue de code P1 (Sonnet), 0/0/0/4 ; lot de remédiation (Opus 5.6) :
  - **perte de brouillon**, relevée au développement et confirmée par la revue : après un conflit 409 ou une restauration, la relecture vise la combinaison envoyée (`reloadSent`), non celle qui est affichée. Changer d'onglet pendant l'envoi, ou fermer la restauration par Échap, ne remplace plus un brouillon ;
  - L1 : la phrase en double du manuel retirée ;
  - L2 : les champs d'un profil en lecture prennent l'aspect inactif des autres écrans ; le manuel dit qu'ils sont grisés ;
  - L3 : une relecture dépassée qui échoue ne dit plus rien ;
  - L4 : après *Réessayer*, le focus va au titre de l'aperçu (réussite) ou au bouton (nouvel échec), et l'avis recréé est réannoncé. Le focus n'est pas repris à qui l'a déjà porté ailleurs.
- 2026-12-27 : revue de code P2 ciblée (Opus), 0/0/0/5 : L5 corrigé (commentaires et note de version), L1 à L4 aux angles morts ; aucun code. **Revue terminée** : 0/0/0/4 (Sonnet), 0/0/0/5 (Opus). Gate complet en file, commun avec la 119-1.
- 2026-12-27 — clôture : gate complet et E2E complet verts sur `348b1294c` (119-1 et 119-6 réunies) : `gate-ci.sh` 9 983 tests passés, 0 échec ; E2E 887 passés, 28 ignorés, 7 échecs, tous de la KF-029 (`mode-expert`:26 et :41, `onboarding`:57, :77 et :150, `onboarding-path-b`:65 et :92). **Story close.**

## Dev Agent Record

Modèle : Opus 5.6. Un commit par issue sur `story/119-6-reglages-et-roles`, depuis `d87fd77ba`, plus une retouche pour #2091 et une pour #2135.

**Rouge.** Tests posés sur le code de départ : 16 échecs sur 259 tests, dans 8 des 9 fichiers. Quinze pour la raison attendue ; le seizième, « une liste vide reçue : pas d'avis », n'était que la suite d'un échec voisin (contre-preuve, verte par nature, tenue par une mutation). La retouche de #2091 a aussi son rouge (cas de l'allemand).

**Vert**, sur le code final : `npm run check` (0 erreur), `lint-i18n-ownership`, `test:unit` (613 fichiers, 11055 tests), `build`. Sur les catalogues et le manuel, inchangés depuis : `cargo nextest` de `kesh-i18n` (45) et de `textes_coherents` (81) ; manuels d'administration et d'utilisation construits hors du dépôt, les six phrases neuves relues dans le PDF aplati.

**E2E ciblé**, base jetable : 40 tests verts (`db-resilience`, `email-templates`, `accounts-groups`, `accounts`, `fiscal-years`, `consultation-regles…` et une spec des réglages de facturation prise par le même filtre).

**Mutations** : 33 jouées. À la première passe, 29 tuées sur 31 ; les deux survivantes (réponses dépassées, § 1 et § 3) ont reçu leurs tests, et ces deux-là plus deux neuves sont tuées.

**Captures** avant et après, hors du dépôt, données inventées (`kesh-gate-logs/e119/119-6/captures/`). Pour le panneau de clôture, deux contrôles de la réponse du serveur sont remplacés, afin de montrer les cinq liens. Au rejeu répété, la capture des modèles a rougi une fois sur dix, à la page de connexion : « 500 Internal Error » au lieu du formulaire. La trace montre `net::ERR_NETWORK_CHANGED` au chargement des fichiers : le réseau de la station a changé pendant la lecture, sans rapport avec le lot. C'est le symptôme de la KF-053, dont `docs/testing.md` ne donne pas la cause ; la trace en propose une. Un premier rouge de la même capture, un passage plus tôt, n'a pas gardé sa trace.

**Tâche 8.** Aucun autre texte n'accuse la base à l'écran ; aucun autre lien n'est offert à un rôle que la page visée renvoie. Relevé, non traité : `R/settings/invoicing/+page.svelte` lit les comptes bancaires avec `.catch(() => [])` ; choix écrit dans le code, les menus sont alors non filtrés et rien ne le dit.

**Relevé au développement, corrigé à la remédiation de la P1** : `reloadCurrent()` relisait la combinaison affichée au moment de la réponse, non celle qui avait été envoyée.

**Recoupement** (`git merge-tree`) : avec les Epics 80, 116 et 118 et leurs stories récentes, conflits seulement sur `i18n-keys.test.ts` (compteur) et `sprint-status.yaml`.

**Remédiation de la P1.** Rouge : 4 échecs sur 102 tests, ceux des quatre comportements corrigés (deux pour le brouillon, un pour L3, un pour L4 ; ce dernier s'arrête à sa première assertion, le retour du focus n'a donc pas été vu rouge à part). Vert : les 102 tests des quatre fichiers ou groupes ciblés, `check`, `lint-i18n-ownership`, `build` ; `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry` (132) et `le_manuel` de `kesh-db` (1) ; captures « après » reprises. N'ont pas été rejoués : `test:unit` entier, l'E2E ciblé, les mutations, la construction du manuel.

**N'a pas tourné** : l'E2E complet, le gate Rust complet, `clippy` et `fmt` (aucun fichier Rust touché).
