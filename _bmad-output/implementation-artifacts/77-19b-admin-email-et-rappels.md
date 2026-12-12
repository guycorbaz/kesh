# Story 77-19b : Manuel d'administration, « Premier démarrage », e-mail et rappels (#1507)

Status: drafted

*Fiche issue de la scission de la story 77-19 (`77-19-admin-premier-demarrage.md`, `Status: superseded`) : décision de Guy du 2026-12-12 (Q1 de la fiche d'origine, acceptée). Rédigée le 2026-12-12 (Opus 5.5) selon le gabarit des fiches 77-18 et 77-24,
dans le worktree `kesh-77-19`, branche `story/77-19-admin-premier-demarrage` (partie de `origin/main` à `890ac04fe`, v0.26.0 ; **fusionnée avec `origin/main` à `550077842`, v0.26.1, le 2026-12-12, commit `1d984d9f7`** : `l.43-366` du chapitre inchangées, mesures et relevés refaits sur l'arbre fusionné). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.**
Aucune compilation, aucun gate, aucune installation jetable pour écrire la fiche : les mesures sont celles de `scripts/langage-clair.py` (lecture seule) et les preuves sont des lectures de code, citées avec leur ligne dans `77-19b-inventaire-regles.md` ;
ce qui n'a pas été relu est dit « à l'étape 0 ». Clé de `sprint-status.yaml` : `77-19b-admin-email-et-rappels`. Sœur : `77-19a-admin-premier-acces.md` (la 77-19b peut précéder).*

## Story

En tant qu'administrateur, je veux régler l'envoi des e-mails (récupération du mot de passe, factures, rappels), l'essayer et lire pourquoi il échoue, afin que les clients reçoivent ce que Kesh dit avoir envoyé.

En tant qu'administrateur, je veux régler les modèles d'e-mail, les niveaux de rappel, la période de grâce et le compte de produit des frais, et savoir ce que Kesh refuse tant que ce compte manque, afin que les rappels ne faussent ni les livres ni les frais.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, et que ce que Kesh refuse, borne ou laisse passer s'écrive au manuel, afin que le chapitre ne promette rien que Kesh ne tient pas.

## Périmètre exact

**Cette fiche ne touche que ses sections du chapitre et ne réécrit pas celles de la 77-19a** (S1 à S3 et S9 à S12 : premier administrateur, démarrage, mot de passe perdu, réseau sans HTTPS, sortie de la démonstration, exercices, rôles) : elles restent telles quelles dans `premier-demarrage.tex` jusqu'à la livraison de la 77-19a. Les deux fiches se rédigent dans le **même fichier**, en commits séparés ; l'ordre de livraison est libre.

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes (à `550077842`, identiques à `890ac04fe`) | Sections de cette fiche |
|---|---|---|
| `premier-demarrage.tex` | `l.43-366` (de 552 au total) | **S4, S5, S6, S7, S8, S8b** (six des douze sections du plan) ; sous-sections actuelles : 4 `\subsection` (l. 43, 148, 294, 332) |

**Marqueurs `% R…`** : `R1360` à `R1474`, pris sur le bloc `R1300`-`R1549` de la fiche d'origine ; la 77-19a prend `R1300`-`R1359` et `R1475`-`R1549`. Relevé du 2026-12-12 (`git grep` sur `docs/manual` de `HEAD` et des 187 refs distantes) : le plus grand marqueur de `main` est `R1218` ; `story/98-8-solde-epic-100` réserve `R1260` à `R1262` ; **`R1300`-`R1549` n'est trouvé nulle part** hors des fiches 77-19. `R700`-`R899` : 77-24 ; `R900`-`R1112` : 77-18.

**Étiquettes à conserver** (citées ailleurs, vérifié le 2026-12-11 et le 2026-12-12) : `sec:recovery-smtp` (`depannage.tex`, `configuration.tex:286` et `:397`, `prerequis-systeme.tex:201`), `sec:dunning-settings-admin` (`mise-a-jour-de-kesh.tex`) ;
`sec:invoice-email`, `sec:email-test`, `sec:email-templates-admin` (aucun renvoi externe, conservées par prudence). **Aucune étiquette à poser.** Les étiquettes de la 77-19a (`sec:break-glass`, `sec:lan-http-only`, `sec:onboarding-config`, `sec:sortir-demonstration`, `sec:premier-demarrage`) ne sont pas touchées ici.

**Titres cités textuellement par le manuel utilisateur : ils ne changent pas** (`utilisateur/facturation.tex:663` : « Envoi de factures par e-mail » ; `:669` : « Vérifier la configuration : l'e-mail d'essai »). Un renvoi par titre casse sans erreur de compilation au renommage ; la fiche garde ces deux titres (Dc6).

**Un seul propriétaire par élément, quel que soit l'ordre de livraison** (les deux fiches vont dans la même branche et la même PR ; tableau complet à `77-19a-admin-premier-acces.md`, § *Périmètre exact*) : le cadre du chapitre (`\keshdebuttroisparties`, `\keshfintroisparties`, une fois par chapitre), l'étiquette `sec:premier-demarrage` et la note « chapitres réécrits » sont à la **77-19a** (leurs lignes, l. 1-3 et la fin du chapitre, sont dans son périmètre) ; **l'entrée de l'annexe « Ce qui a changé, version par version »** (`sec:evolutions-par-version`, `utilisateur/annexes.tex:74`) est à **cette fiche** : **une seule entrée, 0.22.0** (e-mail d'essai), et seulement si elle n'y est pas déjà (Dc8) ; D38 est à cette fiche.

**Hors périmètre** : les sections S1 à S3 et S9 à S12 (77-19a) ; toutes les variables `KESH_SMTP_*`, `KESH_FEATURE_FORGOT_PASSWORD`, `KESH_PUBLIC_BASE_URL` et leurs refus au démarrage (*Configuration*, `sec:smtp-variables`, `sec:refus-demarrage`, R932 à R939, R990, R1053 à R1062, 77-18) ;
la lecture des journaux (*Monitoring et logs*, `sec:ou-lire-journal`, R001 et suivants, 77-23) et la clé `smtpConfigured` de `/health` (R016) ; la perte du mot de passe côté dépannage et la procédure du break-glass (77-24 et 77-19a) ;
le journal d'audit et le RBAC par route (`securite.tex`, Epic 96 : **jamais modifié ici**) ; l'écran de rappel des débiteurs, la comptabilisation des frais et la saisie d'un montant, lus par l'utilisateur (manuel utilisateur, chapitres *Rappels*, *Écritures comptables* : **aucun `\ref` vers le manuel utilisateur**, on écrit « manuel utilisateur, chapitre … »).

**Dépendance** : *Configuration* (77-18, livrée : `sec:smtp-variables` porte le tableau des variables, qui sort de ce chapitre) ; le manuel utilisateur (chapitres *Facturation* et *Premiers pas* : ses règles d'envoi, de modèles et de récupération sont déjà marquées, S4, S5, S7 y renvoient) ; aucune dépendance de rédaction vis-à-vis de la 77-19a, hors le renvoi de S4 vers `sec:break-glass` (D38) : **si la 77-19a est livrée avant, S4 écrit `\ref{sec:break-glass}` ; sinon elle écrit le titre actuel de la section, « J'ai oublié mon mot de passe administrateur », et la 77-19a passe ce renvoi en `\ref` dans sa T3** (une ligne de S4, autorisée par écrit dans sa fiche).

## Contexte relevé (mesures refaites le 2026-12-12 sur l'arbre fusionné, `origin/main` à `550077842` ; résultats identiques à ceux de `890ac04fe`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure premier-demarrage.tex --lignes 43-366`) :

  | Phrases | Au-dessus du seuil | Plus longue | Paragraphes > 5 phrases | Termes à éviter | Erreurs de structure | Marqueurs | Sous-sections |
  |---|---|---|---|---|---|---|---|
  | 151 | 39 | 77 mots (l. 309) | 3 | 3 (« relance » l. 334, « encaissement » l. 348 et 365) | 18 | 0 | 4 |

  Pour mémoire, le chapitre entier (fiche d'origine) : 339 phrases, 71 au-dessus du seuil, 6 paragraphes, 3 termes, 34 erreurs, 11 sous-sections ; la part de la 77-19a est de 188, 32, 3, 0, 16 et 7.
- **Mentions de version, d'issue et de tiers dans le corps**, périmètre `l.43-366`, recomptées le 2026-12-12 par `grep -noE "v?0\.[0-9]+(\.[0-9]+)?"` (hors adresses `127.0.0.1` et montants `0.00`) et `grep -noE '\\#[0-9]{2,4}|#[0-9]{2,4}'` :
  **9** mentions de version (recomptées ligne par ligne, périmètre `l.43-366` : `v0.2` l.45, `v0.6` l.48 et l.150, `v0.22.0` l.119 et l.211, `v0.7` l.334, `0.19.1` l.342, `0.23.0` l.348 et l.365 : 1 + 2 + 2 + 1 + 1 + 2), **1** mention d'issue (`\#173`) ; noms de tiers : Gmail, Postfix, Synology Mail Server, « SIX » (le nom d'une **entreprise**, non d'une norme : guide, point 14 ; « QR-IBAN d'exemple de SIX » devient « de la directive de la QR-facture », F16). Aucune citation de loi. Tout sort du corps (guide, points 13 et 14 ; décision de la 77-24, F3). La 77-19a, de son côté, en compte 17 sur son périmètre (hors adresses `127.0.0.1` et montants `0.00`).
- **Bilan de l'inventaire** : **75 lignes** (65 `D`, 10 `O`), dont **10 règles omises** (`77-19b-inventaire-regles.md`) ; sept faussetés, inexactitudes ou promesses (F6, F7, F9, F12 à F16 et la partie b de F10) ; recompté par `grep -c` après la remédiation (Change Log).
- **Ce que cette partie du chapitre mélange** : six concepts sous des titres techniques. Les lignes 54 à 105 (tableau de variables, exemples de messagerie) répètent *Configuration* ; **les lignes 148 à 207 (envoi), 294 à 330 (modèles) et une partie de 332 à 366 (rappels) répètent le manuel utilisateur** (`facturation.tex` : « Envoyer une facture par e-mail », R227 à R243 ; « Les modèles d'e-mail », R244 à R253, R456 à R458, le tableau des onze variables ; R455 `:961`, `:1055`), et les lignes 43 à 146 (récupération) *Premiers pas* (`sec:retrouver-mot-de-passe`, R003, R004) ; l'inventaire marque ces lignes « doublon » ou « retire ». La section S6 (e-mail d'essai) est récente et exacte (66-1a, 66-1b) : elle est **gardée**, resserrée.

## Faussetés et promesses trouvées (retirées sans issue)

| # | Texte | Pourquoi | Gravité pour la production |
|---|---|---|---|
| F6 | « après un changement de `KESH_SMTP_*`, redémarrez Kesh » (D55) | **fausse** : `restart` ne relit pas `.env` (R032), il faut `up -d` | moyenne : la nouvelle valeur ne prend pas |
| F7 | Exemples « Gmail (mot de passe d'application) » et « Synology Mail Server (compte dédié) » ; « USER, PASSWORD et FROM obligatoires même sans authentification » (D24) | **promesses non établies**, noms de tiers ; la dernière n'est vraie que pour la récupération activée | moyenne |
| F9 | « frais légalement exigibles si les CGV les prévoient et que le client les a acceptées » (D82) | avis de droit | faible |
| F10 (partie b) | versions (`v0.2`, `v0.6`, `v0.7`, `v0.22.0`, `0.19.1`) et un numéro d'issue (`#173`) du corps (D19, D20, D30, D35, D39, D49, D66, D70) | guide, points 13 et 14 ; décision de la 77-24, F3 | aucun |
| F12 | « Depuis la version 0.23.0, les frais de rappel sont comptabilisés à l'encaissement » (`premier-demarrage.tex:348`, `:365` ; D73, D83) | **fausse** : la fonction date de la **0.24.0** (`CHANGELOG.md`, `## [0.24.0] — 2026-12-05`, « Frais de rappel comptabilisés à l'encaissement » ; `mise-a-jour-de-kesh.tex` : « La 0.24.0 porte une migration … ») ; l'annexe porte déjà « Version 0.24.0 » | moyenne : l'écrire à l'annexe sous 0.23.0 y aurait introduit la même erreur |
| F13 | « chaque demande tracée dans le journal d'audit » (D29) | **fausse en partie** : seule une demande qui désigne un compte est tracée (`auth.rs`, `process_forgot_password_match`, appelé si un compte correspond) | faible |
| F14 | « fuseau non-UTC » raccourcit ou allonge le lien (D34) | **faux** : `pool.rs:43` force `time_zone = '+00:00'`, la comparaison est en SQL (`password_reset_tokens.rs:76`) ; cas rare retiré | faible |
| F15 | « la demande reste tracée » si le serveur s'arrête pendant l'envoi (D37) | **non garanti** : l'audit est écrit dans la même tâche détachée que l'envoi | faible |
| F16 | « QR-IBAN d'exemple de SIX » (D50) | « SIX » est le nom d'une entreprise (guide, point 14) : « de la directive de la QR-facture » | faible |

Les faussetés F2, F3, F5, F8, F11 (et la partie a de F10, citation de loi comprise) sont à la 77-19a ; F1 et F4 en sont retirées (voir son inventaire). Ni issue ni ligne de dette : la règle du 2026-12-05 (une promesse fausse du manuel se retire dans la story qui la trouve). **La limite par adresse derrière un proxy** (D35) a son issue, #173, ouverte : le manuel la dit sans numéro.

## Décisions de la fiche (à confirmer par la validation)

- **Dc1 — Plan des sections de cette fiche** : six sections, trois parties chacune (le concept, comment faire, règles et limites) ; une étiquette par section citée par un `\ref`. Marqueurs `% R…` : `R1360`-`R1474`.

  | # | Section | Contenu |
  |---|---|---|
  | S4 | Récupération du mot de passe par e-mail (`R1360`-`R1389`, `sec:recovery-smtp`) | concept : désactivée par défaut, sans elle la route n'existe pas (D19, O10) ; **renvoi** à `sec:smtp-variables` pour les variables (D21 à D23 : le tableau sort) ; **renvoi au manuel utilisateur, chapitre *Premiers pas* (`sec:retrouver-mot-de-passe`, R003, R004)** pour le geste de l'utilisateur, le même message que le compte existe ou non, le lien de 30 minutes à usage unique, le minimum de 12 caractères, le dossier des indésirables (D25, D28, O07 pour « nom ou e-mail », O09 pour le minimum) ; **renvoi à R1011 et R1012** (`configuration.tex:285-286`) pour 5 demandes en 15 minutes, 30 minutes de blocage et la limite derrière un proxy (D29, D35) ; **en propre, ce que l'administrateur seul voit** : empreinte seule stockée (D26), une nouvelle demande invalide la précédente (O06), e-mail partagé par plusieurs comptes actifs et compte désactivé exclus (O07), langue de l'installation (O08), sessions révoquées (D27), même compteur pour la demande et la confirmation, compte désactivé entre-temps (O09), blocage qui dure autant que le lien (D36), une demande qui désigne un compte est tracée au journal d'audit (D29, F13), erreurs d'envoi au journal de Kesh (D32), route absente quand l'option est coupée (O10) ; **essai de bout en bout** en étapes (D30, D31) ; cas rare (D37) en une phrase sans promettre la trace (F15) ; complémentaire du mot de passe perdu : renvoi à `sec:break-glass` (D38, 77-19a) |
  | S5 | Envoyer les factures par e-mail (`R1390`-`R1409`, `sec:invoice-email`, **titre inchangé**) | **section réduite** : le geste, le destinataire verrouillé, les refus, le PDF figé, « Envoyée le », le renvoi, « remis au serveur », le délai de 45 secondes, l'adresse de réponse sont **écrits et marqués au manuel utilisateur** (`facturation.tex`, `sec:envoi-email`, R227 à R243) : renvoi (D39, D40, D41, D47, D48, O11, `Reply-To` de D42) ; **en propre, ce que l'administrateur seul fait ou voit** : l'identité d'expédition `From` (D42), les chiffres du quota de 20 envois partagé avec les rappels (D44, O12), la trace `invoice.emailed` (D46) ; activation en renvoi (D41) ; le conseil de délivrabilité est retiré (D43) |
  | S6 | Vérifier la configuration : l'e-mail d'essai (`R1410`-`R1429`, `sec:email-test`, **titre inchangé**) | section récente et exacte (66-1a, 66-1b) : **gardée**, resserrée ; les sept messages en tableau `keshrefus` (D56) **et les quatre états hors échec** : échec temporaire, résultat inconnu, essai trop rapproché, essai non traité (O20) ; cadence, durées, `up -d` et non « redémarrez » (D55, F6), cadence par Administrateur, compteurs en mémoire (O21) ; ce que l'essai ne fait pas (D51 à D53) ; protections (D57) |
  | S7 | Modèles d'e-mail (`R1430`-`R1444`, `sec:email-templates-admin`) | **section réduite** : le chemin, les langues, le tableau des onze variables, la restauration du défaut, les refus sont **écrits et marqués au manuel utilisateur** (`facturation.tex`, « Les modèles d'e-mail », R244 à R253, R456 à R458) : renvoi (D58 à D60, D62, D63, D71) ; **en propre** : un modèle personnalisé qui écrit `{reminderFee}` montre `0.00` sans frais (D61), la cascade en quatre étapes (D64), le verrou de version, le niveau négatif refusé, `invoice_send` au niveau 0 (D65) |
  | S8 | Rappels : niveaux et période de grâce (`R1445`-`R1459`, `sec:dunning-settings-admin`) | D66 à D72, D81 ; **sans** « depuis la version… » ; « trois niveaux sans frais, frais après désignation du compte » : renvoi (`facturation.tex:961`, R455) ; **les recoupements avec `facturation.tex` (rappels, `sec:relances-user`, `sec:frais-de-rappel`) se relèvent à l'étape 0** |
  | S8b | Le compte de produit des frais de rappel (`R1460`-`R1474`) | D74 à D80, D82 (sans avis de droit : l'écran affiche le rappel de la base contractuelle, établi) ; D73 et D83 en renvoi (`facturation.tex:1055`, `sec:frais-de-rappel`) ; **à scinder en deux sections si la validation recycle** (voir Dev Notes) |

- **Dc2 — Aucune citation de loi, aucune version, aucun numéro d'issue, aucun nom de tiers** dans le corps (guide, points 13 et 14 ; F3 de la 77-24 appliquée telle quelle). Les noms de produit de l'interface (« Mot de passe oublié ? », « E-mail d'essai ») sont des libellés, non des tiers.
- **Dc3 — Un chapitre, ses doublons en renvois.** Ce que *Configuration*, *Monitoring et logs*, *Installation* ou le manuel utilisateur écrivent déjà devient un renvoi d'une phrase, jamais une copie : `grep -c` sur la valeur le prouve (AC5). Cette fiche **possède** ce que l'administrateur seul voit ou règle : l'essai d'envoi, les réglages des rappels, l'identité d'expédition, les chiffres du quota, la cascade des modèles. **Elle ne possède plus** l'envoi, les modèles et le geste de récupération, déjà marqués au manuel utilisateur : `facturation.tex` (`sec:envoi-email` `:633`, R227 à R243 ; « Les modèles d'e-mail » `:673`, R244 à R253 et R456 à R458 ; R455 `:961` ; `:1055`), `premiers-pas.tex` (`sec:retrouver-mot-de-passe`, `:47`, R003, R004) et `configuration.tex` (R1011 à R1013 `:285-287`, R1056, R1058 à R1060). Ces règles sont des « renvoi » à l'inventaire, sans marqueur propre, par renvoi textuel (aucun `\ref` vers le manuel utilisateur, AC4). Le total de marqueurs tombe de 62 à 54.
- **Dc4 — Les messages cités se lisent mot pour mot au code, par clé** (les numéros de ligne de `messages.ftl` bougent à chaque release) : **sept échecs** (`settings-email-test-kind-unreachable`, `-timeout`, `-tls`, `-auth-rejected`, `-server-rejected`, `-send-rejected`, `-other`) ; **quatre états hors échec** (`-temporary`, `-outcome-unknown`, `-rate-limited`, `-error-generic`, O20) ; spécimen, trace, remise (`-delivered-note`), société incomplète (`-company-incomplete`), infobulle (`tooltip-smtp-not-configured`), rappel des CGV (`dunning-cgv-hint`). Espaces compris.
- **Dc5 — Une sauvegarde précède un geste qui écrit** : aucun geste de cette fiche ne vide de données ; la récupération et l'essai ne touchent que le mot de passe ou envoient un message. Le texte ne dit jamais « sans écriture » d'un redémarrage ou d'un `up -d` (rejouent le démarrage, qui peut écrire).
- **Dc6 — Titres sans jargon, sauf deux qui ne changent pas** : « Envoi de factures par e-mail » et « Vérifier la configuration : l'e-mail d'essai » sont cités **textuellement** par `utilisateur/facturation.tex:663` et `:669` ; les renommer casserait ces renvois sans erreur de compilation (validation P1, M1). Les autres : « Récupération de mot de passe par email (SMTP) » devient « Récupérer le mot de passe par e-mail » ; « Rappels débiteurs (réglages) » devient « Régler les rappels » ; « provider », « fail-fast », « relance » (glossaire : « rappel »), « encaissement » (« règlement ») sortent.
- **Dc7 — Marqueurs** : une règle possédée porte `% R1360`…`% R1474` ; une règle de renvoi n'en a pas ; **54 marqueurs**, listés à la « Table des marqueurs » de `77-19b-inventaire-regles.md` ; la comparaison se fait **en ensembles** (marqueurs du chapitre contre ceux de la table), non en nombres.
- **Dc8 — Annexe** : voir § *Périmètre exact*. **Une seule entrée à écrire : 0.22.0** (e-mail d'essai), **seulement si elle manque** (relevé du 2026-12-12 : aucune entrée 0.22.0 ; l'entrée « Version 0.23.0 » existante ne parle que du titre d'un PDF). **Pas d'entrée 0.23.0** : « depuis la version 0.23.0 » des frais de rappel était faux, la fonction date de la **0.24.0**, déjà à l'annexe (F12) ; le dire à D79 (R1466) n'appelle rien non plus. Fenêtre des quinze dernières versions après la v0.26.1 : **0.26.1 à 0.18.0** ; relue au moment de T4. Mentions retirées dans la fenêtre : `0.19.1`, `0.22.0` ; `0.2`, `0.6`, `0.7` hors fenêtre. L'entrée 0.22.0 se vérifie contre `CHANGELOG.md` et les notes de version de GitHub (lecture seule).
- **Questions Q2 et Q3 (partie CGV) retenues le 2026-12-12** : voir § *Questions*.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-19a** (sœur) | même fichier `premier-demarrage.tex` ; S4 renvoie à `sec:break-glass` (D38) ; note « chapitres réécrits » et annexe communes | chaque fiche ne touche que ses lignes ; **commits séparés, rebase de la seconde sur la première** |
| **77-18** (A5, livrée) | `configuration.tex:397-440` (`sec:smtp-variables`, R932 à R939, R1053 à R1062), `:155-181` (refus), `configuration.tex:397` renvoie à `sec:recovery-smtp` | renvois ; le tableau de variables de S4 sort ; R1058 à R1060 (durée d'un lot) en renvoi pour O12 ; **R1058** (l'e-mail peut être parti malgré l'échec annoncé) se concilie avec D48 |
| **77-23** (A11, livrée) | `monitoring-et-logs.tex:8-30` (`sec:ou-lire-journal`, R001 et suivants), R016 (clé `smtpConfigured` de `/health`) | renvois ; aucune commande de lecture de journal recopiée |
| **77-21** (A8, à venir) | `mise-a-jour-de-kesh.tex` renvoie à `sec:dunning-settings-admin` | étiquette conservée ; rien à lui transmettre |
| **77-24** (A13, livrée) | `depannage.tex` renvoie à `sec:recovery-smtp` | étiquette conservée |
| **77-17** (A3, livrée) | `prerequis-systeme.tex:201` renvoie à `sec:recovery-smtp` ; `installation.tex:207`, `:238` (R032, `up -d`) | étiquette conservée ; renvoi pour `up -d` |
| **Manuel utilisateur** | écran de rappel des débiteurs (« Rappeler les débiteurs »), « Les frais de rappel dans les livres », saisie d'un montant (`ecritures-comptables.tex`) | renvois textuels, sans `\ref` ; titres à vérifier à l'étape 0 |
| **#173** (ouverte) | limitation par adresse derrière un proxy (D35) | décrite sans numéro |
| **Epic 102 / Epic 101** | branches `story/102-*` : conflit de texte possible sur `premier-demarrage.tex` si une de leurs fiches l'a touché | à l'étape 0, `git diff main..<branche> -- docs/manual/fr/chapitres/administration/premier-demarrage.tex` pour chaque branche distante qui le porte (lecture seule) |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à `77-19b-inventaire-regles.md` avec fichier et ligne ; les marqueurs `% R…` de cette fiche sont **exactement ceux de la « Table des marqueurs »** (comparaison d'ensembles, `grep -o '% R[0-9]*'` du chapitre contre la table ; 54). Les faussetés F6, F7, F9, F10 (partie b) et F12 à F16 n'existent plus dans les sections de la fiche :
  `sed 's/\\_/_/g' f | grep -niE "Gmail|Postfix|Synology Mail|légalement|redémarrez"`
  (**sonde positive** : rejouée sur le chapitre d'avant, ce motif trouve aujourd'hui les lignes 80, 81, 83, 85, 87, 98, 133, 253 et 361 (relevé du 2026-12-12) ; consigner le résultat au Dev Agent Record) ne rend que des usages justifiés par écrit.
- **AC2 — Aucune version, aucun numéro d'issue, aucun nom de tiers** dans ces sections. `grep -nE "v?[0-9]+\.[0-9]+(\.[0-9]+)?|\\\\#[0-9]{2,4}|#[0-9]{2,4}"` : seulement des adresses d'exemple, des montants (`0.00`, `1'250`) et des chiffres d'un message cité.
- **AC3 — Les trois parties, le langage clair.** `mesure` (`--lignes` de chaque section réécrite) : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter (« relance », « encaissement » deviennent « rappel », « règlement ») ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph` ; mesures avant (tableau ci-dessus) et après au Dev Agent Record.
- **AC4 — Les étiquettes.** `sec:recovery-smtp`, `sec:dunning-settings-admin`, `sec:invoice-email`, `sec:email-test`, `sec:email-templates-admin` résolvent ; tout `\ref` des sections de cette fiche vise une étiquette qui existe ; **aucun `\ref` ne vise le manuel utilisateur**.
- **AC5 — Pas de doublon.** Chaque règle possédée ailleurs (R032, R932 à R939, R990, R1053 à R1062, R001, R014 : **le numéro ne suffit pas, il se cite avec son fichier**) est un renvoi. `grep -c` sur les deux chapitres : `KESH_SMTP_HOST` : mesuré **hors des messages de l'essai cités mot pour mot** (D56 : « injoignable » et « délai dépassé » le contiennent) : 0 ; relevé de départ : 8 lignes dans `l.43-366`, `sed 's/\\_/_/g'` avant `grep` (sinon 0, aveugle à `\_`) ; valeurs de R1011 à R1013 (`5`, `15`, `30`, `12`) et de R455 : 0 ; `{feeNotice}` et « Restaurer le défaut » : 0 valeur recopiée ; `smtpConfigured` : R014, non R016 ; R032 à `installation.tex:239`, `smtp.gmail.com` : 0 (relevé de départ : 1), tableau de variables SMTP : 0.
- **AC6 — Toute règle visible s'écrit.** Chaque refus, borne et effet de l'inventaire classé « garde » ou « omise » figure aux sections : la récupération (O06 à O10), l'envoi (O11, O12), les modèles (D65), les rappels (D69, D72, D75 à D80). Les règles marquées « à relire » (D34, D47, D60, D68, D69, D70, D74, D76, D77, D80) sont **relevées à l'étape 0** ; une règle non prouvée **se retire**.
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (Dc4), espaces et accents compris ; chaque commande des sections a servi à l'étape 0 sur l'installation jetable, ou est écrite « non éprouvée » dans la fiche, pas dans le manuel.
- **AC8 — Les gardes.** `textes_coherents` vert (G19 URL au tag, G26 noms de tiers : aucun nouveau, G29 liste des chapitres inchangée, G18, G25) ; `configuration_transmise` vert (G14, G15 : services et volumes cités existent).
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt (copie de travail), sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF du manuel d'administration compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus « Gmail », « Postfix », « redémarrez Kesh » après un changement de `KESH_SMTP_*` ; les sept messages de l'essai y sont mot pour mot.
- **AC11 — L'annexe.** L'annexe du manuel utilisateur a **une entrée 0.22.0** (Dc8), d'une phrase, si elle manque ; **pas d'entrée 0.23.0**. Cette fiche écrit l'annexe quel que soit l'ordre de livraison ; la note « chapitres réécrits » est à la 77-19a.
- **AC12 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** : relire au code, avant d'écrire, **les règles « à relire »** de l'inventaire (D47 écrasement de la date de renvoi, D60 calcul de `totalDue`, D68 niveaux suivants comptés depuis l'envoi réel, D69 champ vidé et valeur ancienne, D70 saisie d'un montant, D74 condition « ≠ compte de créance », D76 et D77 grâce et archivage du compte, D80 cas après coup) ;
  **les chemins de menu** de D42, D49, D58, D66, D73 contre les captures de l'interface ; relever D29 et D46 (libellés d'audit) ; relever D54 (« chaque coordonnée occupe une ligne entière ») et D56 (certificat auto-signé : `mail/smtp.rs:55`, `starttls_relay`, racines de `Cargo.toml`) ; relever D63 ; **toutes les lignes `grep -n "étape 0"` de l'inventaire** ; **relire les `messages.ftl` des quatre langues** pour D56 ; (le rappel des CGV est établi : `dunning-cgv-hint`, `settings/dunning/+page.svelte:436-438`) ; fixer la fenêtre de l'annexe (Dc8) ; lire `git diff` des branches `story/102-*`, `epic/101-*` contre `premier-demarrage.tex` ;
  **épreuves sur une installation jetable** (jamais sur la base du NAS) : la récupération par e-mail bout en bout avec un relais jetable, l'essai d'envoi avec un relais jetable (chacun des sept refus qui se provoque), `up -d` après un changement de `KESH_SMTP_*`.
- [ ] T0 — Recompter l'inventaire par script (lignes `D` et `O`, omises) et le consigner au Dev Agent Record : attendu **75 lignes (65 `D`, 10 `O`), 10 règles omises** ; somme avec la 77-19a (72) : 147 ; marqueurs : 54.
- [ ] T1 — Réécrire S4 à S6 (`R1360`-`R1429`) : **sans** `\keshdebuttroisparties` ni `\keshfintroisparties` (le cadre du chapitre, une fois, est à la 77-19a) ; chaque section garde ses trois parties (concept, comment faire, ce qu'on voit) ; mesurer ; commit.
- [ ] T2 — S7, S8, S8b (`R1430`-`R1474`) ; commit.
- [ ] T3 — L'inventaire final (marqueurs, décomptes recomptés) ; commit.
- [ ] T4 — L'annexe : **une entrée 0.22.0** si elle manque (vérifiée contre `CHANGELOG.md` et les notes de GitHub, lecture seule) ; fenêtre relue ; commit. La note « chapitres réécrits » n'est pas à cette fiche.
- [ ] T5 — **Manuel** : relever dans les autres chapitres les règles que cette fiche possède désormais (`configuration.tex:397`, `prerequis-systeme.tex:201`) et leurs mentions de version ou d'issue, pour les fiches des 77-20, 77-21, 77-22 et 77-25 ; aucune modification de leur texte, **sauf deux phrases de `configuration.tex`** (`:571` et `:640`, « puis redémarrez Kesh » après un changement de variable : contredit R032, qui dit `up -d`), corrigées d'une ligne chacune par cette fiche parce qu'elles disent la même fausseté que F6 (F6 est à D55) ; commit. Sonde AC1 rejouée sur tout `docs/manual/fr` (`redémarr`), trouve aussi `depannage.tex:131` (redémarrer pour lever un blocage : exact) et `premier-demarrage.tex:253` (S6, D55).
- [ ] T6 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC10). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, passage par la place de la station et `scripts/mem-guard.sh` : entre deux étapes `cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise)'` ; `make -C docs/manual admin user` sur une copie de travail ; au dernier commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Le story file n'écrit que ce qui a tourné.
Revue : `bmad-code-review`, règle d'itération (contexte frais, modèles alternés, axes déclarés), prompt citant `docs/manual/guide-de-redaction.md` et le manuel d'administration **PDF compris**, aplati avant de greper. Prompt de la validation P1 : à écrire à côté de la fiche (`77-19b-validate-prompt-p1.md`).

## Angles morts assumés

- **Les formes exactes des messages du serveur d'envoi** : le « Détail technique » est la réponse du serveur, non traduite ; Kesh n'en maîtrise pas le texte.
- **La délivrabilité** (SPF, DKIM, rebonds) : Kesh remet au serveur d'envoi et s'arrête là ; une phrase de conseil, aucune promesse.
- **Les cas rares qui ne faussent ni comptes ni données** (CLAUDE.md, 2026-12-04) : l'arrêt du serveur pendant l'envoi d'un lien (D37), le décalage d'horloge (D34, si non prouvé), les cas après coup de D80 : une phrase au plus, pas de recette.
- **La limite par adresse derrière un proxy** (D35, #173) : décrite sans numéro, jusqu'à sa correction.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : les sections « e-mail et rappels » du chapitre « Premier démarrage » sont réécrites en langage clair (récupération du mot de passe par e-mail, envoi des factures, e-mail d'essai, modèles, niveaux de rappel, compte de produit des frais).
- Après un changement des réglages d'envoi, le manuel dit d'appliquer par `docker compose up -d` : un simple redémarrage ne relit pas le fichier `.env`.
- Les promesses sans appui sont retirées : exemples nommés de messagerie, avis de droit sur les frais de rappel.
- Les règles que Kesh applique et que le chapitre ne disait pas sont écrites : lien de récupération remplacé par le suivant, quota partagé entre factures et rappels, refus d'un niveau à frais sans compte de produit.

## Questions pour le Project Lead

- **Q1 — Scinder la story ? Décidée le 2026-12-12 par Guy : acceptée.** Cette fiche est la 77-19b ; la 77-19a prend les sections S1 à S3 et S9 à S12. Les deux se rédigent dans le même fichier `.tex`, en commits séparés ; la 77-19b peut précéder.
- **Q2 — Retirer les exemples de messagerie nommés (Gmail, Postfix local, Synology Mail Server) et le conseil de délivrabilité par domaine ?** *Retenue le 2026-12-12 par l'orchestrateur, en application de règles en vigueur* (guide, point 14 : pas de produit nommé ; point 15 : une règle s'écrit une fois) : **les retirer** (F7) ; aucun exemple générique recopié, un renvoi aux étapes de `sec:smtp-variables` (`configuration.tex:399-405`) et à R1061 (port 587).
- **Q3 (partie b) — Retirer l'avis de droit sur les frais de rappel (CGV) ?** *Retenue le 2026-12-12 par l'orchestrateur, en application de la règle « le manuel ne décrit que ce que Kesh fait »* : **le retirer** (F9) ; le code ne l'établit pas, le manuel d'administration dit ce que Kesh fait. (Le tableau d'outils de certificat est à la 77-19a.)
- Ces deux réponses appliquent des règles déjà en vigueur : pas de produit nommé, le manuel ne décrit que ce que Kesh fait. Aucune ne décide à la place de Guy.
- **Q6 — Garder S5 (envoi) et S7 (modèles) comme sections réduites, ou les fondre dans S6 ?** Une fois les renvois au manuel utilisateur posés, S5 ne porte plus que l'identité d'expédition, le quota et la trace ; S7 que la cascade, `{reminderFee}` et le verrou de version. *Recommandation* : les **garder réduites**, parce que leurs étiquettes sont citées ailleurs et qu'un administrateur les cherche par ce titre ; à trancher par Guy, sans effet sur le reste de la fiche. Q4 (forme de l'arrêt) et Q5 (`KESH_PRODUCTION_RESET`) sont à la 77-19a.

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `premier-demarrage.tex` (six sections) ; `77-19b-inventaire-regles.md` ; et, si cette fiche est la seconde livrée, `a-propos-de-ce-manuel.tex` (une ligne) et `utilisateur/annexes.tex` (deux entrées).
Six sections pour une fiche, contre douze avant la scission : la règle de splitting préventif est tenue. **S8b** (compte de produit des frais) est la plus dense (D73 à D83, cinq règles à relire) : c'est la première candidate à une section à part. Si la validation recycle ses défauts (N+1 de sévérité égale), le signaler au Project Lead sans attendre, proposer la variante simple (CLAUDE.md, § *Les cas rares s'écrivent*), et scinder S8b en deux sections avant toute autre passe.

### Ce qui doit rester vrai

- Les étiquettes de § *Périmètre exact* ; `docs/manual/chapitres.txt` et les `\input` de `admin-manual.tex` inchangés (G29).
- Aucun numéro d'issue, aucune mention de version, aucun nom de tiers dans le corps.
- `securite.tex` n'est pas modifié ; aucun autre fichier que `premier-demarrage.tex` (ses lignes) et, si cette fiche est la seconde, la note et l'annexe n'est modifié (T5 : relevé seulement) ; **les sections de la 77-19a ne sont pas réécrites ici**.
- **Aucune commande n'est lancée sur la base du NAS** (`~/kesh/` en lecture seule) ; les épreuves de l'étape 0 se jouent sur une installation jetable, avec un relais d'e-mail jetable.
- **Le texte ne dit jamais « sans écriture »** d'un redémarrage ou d'un `up -d`.

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, `77-18-admin-configuration.md` et `77-24-admin-depannage-maintenance.md` (fiches modèles) et leurs inventaires, `77-19-admin-premier-demarrage.md` (fiche d'origine, `superseded`),
`crates/kesh-api/src/{main.rs,config.rs,routes/auth.rs,routes/invoice_email.rs,routes/email_test.rs,routes/email_templates.rs,routes/dunning_levels.rs,routes/company_dunning_settings.rs,lib.rs}`,
`crates/kesh-db/src/repositories/{company_dunning_settings.rs,dunning_eligibility.rs,email_templates.rs}`, `crates/kesh-db/src/entities/email_template.rs`, `crates/kesh-i18n/locales/*/messages.ftl`.

## Dev Agent Record

À remplir au développement (mesures après, relevé de l'étape 0, sonde positive de l'AC1, garde de texte).

## Change Log

- 2026-12-12 : fiche issue de la scission de la 77-19 (décision de Guy, Q1 acceptée), rédigée (Opus 5.5). Périmètre : S4 à S8b (`l.43-366` du chapitre), marqueurs `R1360`-`R1474`. Inventaire `77-19b-inventaire-regles.md` : **72 lignes** (64 `D`, 8 `O`), dont **10 règles omises**
  (recompté par `grep -c`, périmètre : le fichier, de l'en-tête au tableau des faussetés ; la 77-19a en porte 68, soit 140 au total comme l'inventaire d'origine). Quatre faussetés ou promesses retirées. Réponses Q2 et Q3 (partie CGV) retenues le 2026-12-12 ; Q4, Q5 et le tableau d'outils de certificat sont à la 77-19a. Validation non commencée.
- 2026-12-12 : remédiation après la **validation P1** (Opus 5.5 ; 0 CRITICAL, 2 HIGH, 11 MEDIUM, 15 LOW), en un lot, par Sonnet 5.5 : fusion de `origin/main` (v0.26.1, `1d984d9f7`), mesures refaites (`l.43-366` inchangées) ; la section S4, S5, S7 et une part de S8 passent en renvoi aux règles déjà marquées du manuel utilisateur et de *Configuration* (H2, M2) ; propriétaires uniques, cadre et note à la 77-19a, annexe à cette fiche, D38 ici, renvoi `sec:break-glass` (M6) ; annexe réduite à l'entrée 0.22.0, « 0.23.0 » étant fausse (F12) ; titres cités par `facturation.tex` conservés (M1) ; D34 retirée (fuseau faux, F14), D29 et D37 corrigées (F13, F15), « SIX » (F16) ; sept messages plus quatre états (O20, O21, M4) ; `configuration.tex:571` et `:640` ajoutés à T5 ; citations de `messages.ftl` par clé. Inventaire recompté par `grep -c` : **75 lignes** (65 `D`, 10 `O`), 10 règles omises, somme avec la 77-19a 147 ; 54 marqueurs. **Faux positif : L2** (« 10 mentions de version » : 9, ligne par ligne `l.45, 48, 150, 119, 211, 334, 342, 348, 365`) ; **L1 en partie périmé** (numéros de `messages.ftl` décalés par la fusion : citations par clé). Tendance 0/2/11/15 → à confirmer par la passe 2 (modèle différent : Sonnet ou Haiku ciblée interdite en première passe suivante).
