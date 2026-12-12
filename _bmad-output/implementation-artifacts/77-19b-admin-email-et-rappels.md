# Story 77-19b : Manuel d'administration, « Premier démarrage », e-mail et rappels (#1507)

Status: drafted

*Fiche issue de la scission de la story 77-19 (`77-19-admin-premier-demarrage.md`, `Status: superseded`) : décision de Guy du 2026-12-12 (Q1 de la fiche d'origine, acceptée). Rédigée le 2026-12-12 (Opus 5.5) selon le gabarit des fiches 77-18 et 77-24,
dans le worktree `kesh-77-19`, branche `story/77-19-admin-premier-demarrage` (partie de `origin/main` à `890ac04fe`, v0.26.0). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.**
Aucune compilation, aucun gate, aucune installation jetable pour écrire la fiche : les mesures sont celles de `scripts/langage-clair.py` (lecture seule) et les preuves sont des lectures de code, citées avec leur ligne dans `77-19b-inventaire-regles.md` ;
ce qui n'a pas été relu est dit « à l'étape 0 ». Clé de `sprint-status.yaml` : `77-19b-admin-email-et-rappels`. Sœur : `77-19a-admin-premier-acces.md` (la 77-19b peut précéder).*

## Story

En tant qu'administrateur, je veux régler l'envoi des e-mails (récupération du mot de passe, factures, rappels), l'essayer et lire pourquoi il échoue, afin que les clients reçoivent ce que Kesh dit avoir envoyé.

En tant qu'administrateur, je veux régler les modèles d'e-mail, les niveaux de rappel, la période de grâce et le compte de produit des frais, et savoir ce que Kesh refuse tant que ce compte manque, afin que les rappels ne faussent ni les livres ni les frais.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, et que ce que Kesh refuse, borne ou laisse passer s'écrive au manuel, afin que le chapitre ne promette rien que Kesh ne tient pas.

## Périmètre exact

**Cette fiche ne touche que ses sections du chapitre et ne réécrit pas celles de la 77-19a** (S1 à S3 et S9 à S12 : premier administrateur, démarrage, mot de passe perdu, réseau sans HTTPS, sortie de la démonstration, exercices, rôles) : elles restent telles quelles dans `premier-demarrage.tex` jusqu'à la livraison de la 77-19a. Les deux fiches se rédigent dans le **même fichier**, en commits séparés ; l'ordre de livraison est libre.

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes (à `890ac04fe`) | Sections de cette fiche |
|---|---|---|
| `premier-demarrage.tex` | `l.43-366` (de 552 au total) | **S4, S5, S6, S7, S8, S8b** (six des douze sections du plan) ; sous-sections actuelles : 4 `\subsection` (l. 43, 148, 294, 332) |

**Marqueurs `% R…`** : `R1360` à `R1474`, pris sur le bloc `R1300`-`R1549` de la fiche d'origine ; la 77-19a prend `R1300`-`R1359` et `R1475`-`R1549`. Libre au 2026-12-11 : le plus grand marqueur trouvé dans `docs/manual` et `_bmad-output` de `main` et de toutes les branches distantes est `R1259` ; `R700`-`R899` : 77-24 ; `R900`-`R1112` : 77-18.

**Étiquettes à conserver** (citées ailleurs, vérifié le 2026-12-11) : `sec:recovery-smtp` (`depannage.tex`, `configuration.tex:397`, `prerequis-systeme.tex:201`), `sec:dunning-settings-admin` (`mise-a-jour-de-kesh.tex`) ;
`sec:invoice-email`, `sec:email-test`, `sec:email-templates-admin` (aucun renvoi externe, conservées par prudence). **Aucune étiquette à poser.** Les étiquettes de la 77-19a (`sec:break-glass`, `sec:lan-http-only`, `sec:onboarding-config`) ne sont pas touchées ici.

**Éléments communs aux deux fiches** : la note « chapitres réécrits » (`a-propos-de-ce-manuel.tex:65-75`, une ligne : « Premier démarrage ») et l'annexe « Ce qui a changé, version par version » du manuel utilisateur (`sec:evolutions-par-version`, `utilisateur/annexes.tex:74`, Dc8 : entrées 0.22.0 et 0.23.0)
**vont à celle des deux fiches qui se livre la seconde** ; la première le dit en une phrase à son Change Log. Quand cette fiche est la seconde, elle écrit la note et l'annexe (T4). Les deux entrées de l'annexe décrivent des fonctions de cette fiche (e-mail d'essai, frais de rappel).

**Hors périmètre** : les sections S1 à S3 et S9 à S12 (77-19a) ; toutes les variables `KESH_SMTP_*`, `KESH_FEATURE_FORGOT_PASSWORD`, `KESH_PUBLIC_BASE_URL` et leurs refus au démarrage (*Configuration*, `sec:smtp-variables`, `sec:refus-demarrage`, R932 à R939, R990, R1053 à R1062, 77-18) ;
la lecture des journaux (*Monitoring et logs*, `sec:ou-lire-journal`, R001 et suivants, 77-23) et la clé `smtpConfigured` de `/health` (R016) ; la perte du mot de passe côté dépannage et la procédure du break-glass (77-24 et 77-19a) ;
le journal d'audit et le RBAC par route (`securite.tex`, Epic 96 : **jamais modifié ici**) ; l'écran de rappel des débiteurs, la comptabilisation des frais et la saisie d'un montant, lus par l'utilisateur (manuel utilisateur, chapitres *Rappels*, *Écritures comptables* : **aucun `\ref` vers le manuel utilisateur**, on écrit « manuel utilisateur, chapitre … »).

**Dépendance** : *Configuration* (77-18, livrée : `sec:smtp-variables` porte le tableau des variables, qui sort de ce chapitre) ; aucune dépendance de rédaction vis-à-vis de la 77-19a, hors le renvoi de S4 vers `sec:break-glass` (étiquette posée par la 77-19a ; avant sa livraison, le renvoi vise le titre de la section actuelle, et la seconde livrée le passe en `\ref`).

## Contexte relevé (mesures refaites le 2026-12-12 à `890ac04fe`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure premier-demarrage.tex --lignes 43-366`) :

  | Phrases | Au-dessus du seuil | Plus longue | Paragraphes > 5 phrases | Termes à éviter | Erreurs de structure | Marqueurs | Sous-sections |
  |---|---|---|---|---|---|---|---|
  | 151 | 39 | 77 mots (l. 309) | 3 | 3 (« relance » l. 334, « encaissement » l. 348 et 365) | 18 | 0 | 4 |

  Pour mémoire, le chapitre entier (fiche d'origine) : 339 phrases, 71 au-dessus du seuil, 6 paragraphes, 3 termes, 34 erreurs, 11 sous-sections ; la part de la 77-19a est de 188, 32, 3, 0, 16 et 7.
- **Mentions de version, d'issue et de tiers dans le corps**, périmètre `l.43-366`, recomptées le 2026-12-12 par `grep -noE "v?0\.[0-9]+(\.[0-9]+)?"` (hors adresses `127.0.0.1` et montants `0.00`) et `grep -noE '\\#[0-9]{2,4}|#[0-9]{2,4}'` :
  **9** mentions de version (`0.2`, `0.6` deux fois, `0.7`, `0.22.0`, `0.19.1`, `0.23.0`…), **1** mention d'issue (`\#173`) ; noms de tiers : Gmail, Postfix, Synology Mail Server, « SIX » (QR-IBAN d'exemple de l'e-mail d'essai : à relire à l'étape 0, c'est le nom d'une norme et non un produit). Aucune citation de loi. Tout sort du corps (guide, points 13 et 14 ; décision de la 77-24, F3).
- **Bilan de l'inventaire** : **72 lignes** (64 `D`, 8 `O`), dont **10 règles omises** (`77-19b-inventaire-regles.md`) ; quatre faussetés, inexactitudes ou promesses (F6, F7, F9 et la partie b de F10).
- **Ce que cette partie du chapitre mélange** : six concepts sous des titres techniques. Les lignes 54 à 105 (tableau de variables, exemples de messagerie) répètent *Configuration* ; l'inventaire marque ces lignes « doublon » ou « retire ». La section S6 (e-mail d'essai) est récente et exacte (66-1a, 66-1b) : elle est **gardée**, resserrée.

## Faussetés et promesses trouvées (retirées sans issue)

| # | Texte | Pourquoi | Gravité pour la production |
|---|---|---|---|
| F6 | « après un changement de `KESH_SMTP_*`, redémarrez Kesh » (D55) | **fausse** : `restart` ne relit pas `.env` (R032), il faut `up -d` | moyenne : la nouvelle valeur ne prend pas |
| F7 | Exemples « Gmail (mot de passe d'application) » et « Synology Mail Server (compte dédié) » ; « USER, PASSWORD et FROM obligatoires même sans authentification » (D24) | **promesses non établies**, noms de tiers ; la dernière n'est vraie que pour la récupération activée | moyenne |
| F9 | « frais légalement exigibles si les CGV les prévoient et que le client les a acceptées » (D82) | avis de droit | faible |
| F10 (partie b) | versions (`v0.2`, `v0.6`, `v0.7`, `v0.22.0`, `0.19.1`, `0.23.0`) et un numéro d'issue (`#173`) du corps (D19, D20, D30, D35, D39, D49, D66, D70, D73) | guide, points 13 et 14 ; décision de la 77-24, F3 | aucun |

Les faussetés F1 à F5, F8 (et la partie a de F10, citation de loi comprise) sont à la 77-19a. Ni issue ni ligne de dette : la règle du 2026-12-05 (une promesse fausse du manuel se retire dans la story qui la trouve). **La limite par adresse derrière un proxy** (D35) a son issue, #173, ouverte : le manuel la dit sans numéro.

## Décisions de la fiche (à confirmer par la validation)

- **Dc1 — Plan des sections de cette fiche** : six sections, trois parties chacune (le concept, comment faire, règles et limites) ; une étiquette par section citée par un `\ref`. Marqueurs `% R…` : `R1360`-`R1474`.

  | # | Section | Contenu |
  |---|---|---|
  | S4 | Récupération du mot de passe par e-mail (`R1360`-`R1389`, `sec:recovery-smtp`) | concept (D19) ; **renvoi** à `sec:smtp-variables` pour les variables (D21 à D23 : le tableau sort) ; ce que fait Kesh : même réponse que le compte existe ou non (D25), lien de 30 minutes à usage unique, empreinte seule stockée (D26), une nouvelle demande invalide la précédente (O06), nom ou e-mail, e-mail partagé et compte désactivé exclus (O07), langue de l'installation (O08), sessions révoquées (D27) ; limites : 5 par fenêtre de 15 minutes, 30 minutes de blocage, même compteur pour la demande et la confirmation (D29, O09), **par adresse TCP** derrière un proxy (D35, sans numéro) ; l'option coupée n'offre ni route ni lien (O10) ; **essai de bout en bout** en étapes (D30, D31) ; cas rare (D37) en une phrase ; complémentaire du mot de passe perdu : renvoi à `sec:break-glass` (77-19a) |
  | S5 | Envoyer les factures par e-mail (`R1390`-`R1409`, `sec:invoice-email`) | concept (D39, D40) ; activation en renvoi (D41) ; identité d'expédition (D42) ; ce qui s'envoie et ce qui est refusé (O11) ; quota de 20 partagé avec les rappels (D44, O12) ; trace `invoice.emailed` (D46) ; renvoi autorisé (D47) ; « remis au serveur », pas accusé de réception (D48) ; une phrase de conseil sur l'adresse de l'expéditeur (D43) |
  | S6 | Vérifier l'envoi : l'e-mail d'essai (`R1410`-`R1429`, `sec:email-test`) | section récente et exacte (66-1a, 66-1b) : **gardée**, resserrée ; les sept messages en tableau `keshrefus` (D56) ; cadence, durées, `up -d` et non « redémarrez » (D55, F6) ; ce que l'essai ne fait pas (D51 à D53) ; protections (D57) |
  | S7 | Modèles d'e-mail (`R1430`-`R1444`, `sec:email-templates-admin`) | D58 à D65 ; la cascade en quatre étapes (D64) ; verrou de version et refus des champs vides (D65) |
  | S8 | Rappels : niveaux et période de grâce (`R1445`-`R1459`, `sec:dunning-settings-admin`) | D66 à D72, D81 ; **sans** « depuis la version… » |
  | S8b | Le compte de produit des frais de rappel (`R1460`-`R1474`) | D73 à D80, D82 (sans avis de droit), D83 en renvoi ; **à scinder en deux sections si la validation recycle** (voir Dev Notes) |

- **Dc2 — Aucune citation de loi, aucune version, aucun numéro d'issue, aucun nom de tiers** dans le corps (guide, points 13 et 14 ; F3 de la 77-24 appliquée telle quelle). Les noms de produit de l'interface (« Mot de passe oublié ? », « E-mail d'essai ») sont des libellés, non des tiers.
- **Dc3 — Un chapitre, ses doublons en renvois.** Ce que *Configuration*, *Monitoring et logs*, *Installation* ou le manuel utilisateur écrivent déjà devient un renvoi d'une phrase, jamais une copie : `grep -c` sur la valeur le prouve (AC5). Cette fiche **possède** : la récupération par e-mail, l'envoi et l'essai, les modèles, les réglages des rappels.
- **Dc4 — Les messages cités se lisent mot pour mot au code** : `messages.ftl:4956-4962` (les sept messages de l'essai, déjà exacts au manuel) ; `messages.ftl:4940-4943, 4954, 4963, 4969` (spécimen, trace, remise, société incomplète, infobulle). Espaces compris.
- **Dc5 — Une sauvegarde précède un geste qui écrit** : aucun geste de cette fiche ne vide de données ; la récupération et l'essai ne touchent que le mot de passe ou envoient un message. Le texte ne dit jamais « sans écriture » d'un redémarrage ou d'un `up -d` (rejouent le démarrage, qui peut écrire).
- **Dc6 — Titres sans jargon** : « Récupération de mot de passe par email (SMTP) » devient « Récupérer le mot de passe par e-mail » ; « Envoi de factures par e-mail » devient « Envoyer les factures par e-mail » ; « Rappels débiteurs (réglages) » devient « Régler les rappels » ; « provider », « fail-fast », « relance » (glossaire : « rappel »), « encaissement » (« règlement ») sortent.
- **Dc7 — Marqueurs** : une règle possédée porte `% R1360`…`% R1474` ; une règle de renvoi n'en a pas ; `structure` compte les marqueurs, ils égalent les lignes « garde » possédées de `77-19b-inventaire-regles.md`.
- **Dc8 — Annexe** : voir § *Périmètre exact* (élément commun). La fenêtre des quinze dernières versions (`utilisateur/annexes.tex:74`) va de 0.26.0 à 0.17.8. Mentions de version retirées **dans la fenêtre** : `0.19.1` (montants ambigus : déjà à l'annexe), `0.22.0` (e-mail d'essai : **absente**), `0.23.0` (frais de rappel comptabilisés au règlement et QR-facture du rappel : **absente** ; l'entrée existante de 0.23.0 ne parle que du titre d'un PDF) ;
  `0.2`, `0.6`, `0.7` sont hors fenêtre. **Deux entrées à écrire** (0.22.0 et 0.23.0), une phrase chacune, vérifiées à l'étape 0 contre les notes de version de GitHub (lecture seule), **par celle des deux fiches qui se livre la seconde**.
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

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à `77-19b-inventaire-regles.md` avec fichier et ligne ; le nombre de marqueurs `% R…` de cette fiche égale celui des lignes « garde » possédées (`structure`). Les faussetés F6, F7, F9 et F10 (partie b) n'existent plus dans les sections de la fiche :
  `sed 's/\\_/_/g' f | grep -niE "Gmail|Postfix|Synology Mail|légalement|redémarrez"`
  (**sonde positive** : rejouée sur le chapitre d'avant, ce motif trouve aujourd'hui les lignes 80, 81, 83, 85, 87, 98, 133, 253 et 361 (relevé du 2026-12-12) ; consigner le résultat au Dev Agent Record) ne rend que des usages justifiés par écrit.
- **AC2 — Aucune version, aucun numéro d'issue, aucun nom de tiers** dans ces sections. `grep -nE "v?[0-9]+\.[0-9]+(\.[0-9]+)?|\\\\#[0-9]{2,4}|#[0-9]{2,4}"` : seulement des adresses d'exemple, des montants (`0.00`, `1'250`) et des chiffres d'un message cité.
- **AC3 — Les trois parties, le langage clair.** `mesure` (`--lignes` de chaque section réécrite) : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter (« relance », « encaissement » deviennent « rappel », « règlement ») ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph` ; mesures avant (tableau ci-dessus) et après au Dev Agent Record.
- **AC4 — Les étiquettes.** `sec:recovery-smtp`, `sec:dunning-settings-admin`, `sec:invoice-email`, `sec:email-test`, `sec:email-templates-admin` résolvent ; tout `\ref` des sections de cette fiche vise une étiquette qui existe ; **aucun `\ref` ne vise le manuel utilisateur**.
- **AC5 — Pas de doublon.** Chaque règle possédée ailleurs (R032, R932 à R939, R990, R1053 à R1062, R001, R016 : **le numéro ne suffit pas, il se cite avec son fichier**) est un renvoi. `grep -c` sur les deux chapitres : `KESH_SMTP_HOST` : 1 au plus (dans l'étape d'essai ; relevé de départ : 3 lignes), `smtp.gmail.com` : 0 (relevé de départ : 1), tableau de variables SMTP : 0.
- **AC6 — Toute règle visible s'écrit.** Chaque refus, borne et effet de l'inventaire classé « garde » ou « omise » figure aux sections : la récupération (O06 à O10), l'envoi (O11, O12), les modèles (D65), les rappels (D69, D72, D75 à D80). Les règles marquées « à relire » (D34, D47, D60, D68, D69, D70, D74, D76, D77, D80) sont **relevées à l'étape 0** ; une règle non prouvée **se retire**.
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (Dc4), espaces et accents compris ; chaque commande des sections a servi à l'étape 0 sur l'installation jetable, ou est écrite « non éprouvée » dans la fiche, pas dans le manuel.
- **AC8 — Les gardes.** `textes_coherents` vert (G19 URL au tag, G26 noms de tiers : aucun nouveau, G29 liste des chapitres inchangée, G18, G25) ; `configuration_transmise` vert (G14, G15 : services et volumes cités existent).
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt (copie de travail), sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF du manuel d'administration compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus « Gmail », « Postfix », « redémarrez Kesh » après un changement de `KESH_SMTP_*` ; les sept messages de l'essai y sont mot pour mot.
- **AC11 — La note et l'annexe, si cette fiche est la seconde livrée.** La note « chapitres réécrits » liste « Premier démarrage » ; l'annexe du manuel utilisateur a une entrée 0.22.0 et une entrée 0.23.0 (Dc8), chacune d'une phrase. Si la 77-19a est la seconde, ce critère est à elle et se lit ici comme « sans objet ».
- **AC12 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** : relire au code, avant d'écrire, **les règles « à relire »** de l'inventaire (D34 horloge et fenêtre du lien, D47 écrasement de la date de renvoi, D60 calcul de `totalDue`, D68 niveaux suivants comptés depuis l'envoi réel, D69 champ vidé et valeur ancienne, D70 saisie d'un montant, D74 condition « ≠ compte de créance », D76 et D77 grâce et archivage du compte, D80 cas après coup) ;
  **les chemins de menu** de D42, D49, D58, D66, D73 contre les captures de l'interface ; relever D29 (libellés d'audit) ; **relire les `messages.ftl` des quatre langues** pour D56 ; relever l'affichage du rappel sur les CGV (D82, `messages.ftl:3054-3070`) ; fixer la fenêtre de l'annexe (Dc8) si cette fiche est la seconde livrée ; lire `git diff` des branches `story/102-*`, `epic/101-*` contre `premier-demarrage.tex` ;
  **épreuves sur une installation jetable** (jamais sur la base du NAS) : la récupération par e-mail bout en bout avec un relais jetable, l'essai d'envoi avec un relais jetable (chacun des sept refus qui se provoque), `up -d` après un changement de `KESH_SMTP_*`.
- [ ] T0 — Recompter l'inventaire par script (lignes `D` et `O`, omises) et le consigner au Dev Agent Record : attendu 72 lignes (64 `D`, 8 `O`), 10 règles omises.
- [ ] T1 — Réécrire S4 à S6 (`R1360`-`R1429`) : `\keshdebuttroisparties` en tête et `\keshfintroisparties` en queue de chaque section (le cadre du chapitre est posé par la première des deux fiches livrée, l'autre n'y touche pas) ; mesurer ; commit.
- [ ] T2 — S7, S8, S8b (`R1430`-`R1474`) ; commit.
- [ ] T3 — L'inventaire final (marqueurs, décomptes recomptés) ; commit.
- [ ] T4 — **Si cette fiche est la seconde livrée** : la note « chapitres réécrits » et l'annexe (deux entrées, vérifiées contre les notes de version de GitHub, lecture seule) ; sinon, le dire en une phrase au Change Log ; commit.
- [ ] T5 — **Manuel** : relever dans les autres chapitres les règles que cette fiche possède désormais (`configuration.tex:397`, `prerequis-systeme.tex:201`) et leurs mentions de version ou d'issue, pour les fiches des 77-20, 77-21, 77-22 et 77-25 ; aucune modification de leur texte ; commit.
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
- **Q2 — Retirer les exemples de messagerie nommés (Gmail, Postfix local, Synology Mail Server) et le conseil de délivrabilité par domaine ?** *Retenue le 2026-12-12* : **les retirer** (F7) ; aucun fichier du dépôt ne les établit, et *Configuration* porte déjà le tableau des variables. Garder un exemple générique avec des valeurs d'exemple et une phrase sur le port 587 et STARTTLS (R1061).
- **Q3 (partie b) — Retirer l'avis de droit sur les frais de rappel (CGV) ?** *Retenue le 2026-12-12* : **le retirer** (F9) ; le code ne l'établit pas, le manuel d'administration dit ce que Kesh fait. (Le tableau d'outils de certificat est à la 77-19a.)
- Ces deux réponses appliquent des règles déjà en vigueur : pas de produit nommé, le manuel ne décrit que ce que Kesh fait. Q4 (forme de l'arrêt) et Q5 (`KESH_PRODUCTION_RESET`) sont à la 77-19a.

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
