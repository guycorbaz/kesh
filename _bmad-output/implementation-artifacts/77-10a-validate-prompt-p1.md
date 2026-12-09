# Prompt de la passe de validation P1 — fiche 77-10 (Import bancaire)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais** : première passe, jamais ciblée, jamais Haiku. Rien n'a encore été remédié : **tout se cherche**.

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-10a-import-bancaire.md` et son inventaire `77-10a-inventaire-regles.md` (branche
`story/77-10a-import-bancaire`, partie de `release/2026-12-11` à `1dda98627`). Elle prépare la réécriture en langage clair du chapitre *Import bancaire* du manuel utilisateur
(`docs/manual/fr/chapitres/utilisateur/import-bancaire.tex`, 672 lignes). **Rien ne se réécrit** : tu juges la fiche, tu ne touches à aucun fichier de production ni à aucun chapitre.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Règle de splitting préventif*, § *Priorités des défauts*, § *Documentation à synchroniser*),
`docs/manual/guide-de-redaction.md`, le fichier d'epic `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-10), les fiches modèles
`77-23-admin-monitoring-conformite.md` et `77-17-admin-prerequis-installation.md` (celles de la branche de release, ou, si elles manquent, celles que l'orchestrateur te désigne, en lecture seule),
puis la fiche à valider, son inventaire et le chapitre actuel.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Inventaire contre le code.** Reprends chaque ligne R001-R112, R201-R229, R301-R315, R401-R418 : ouvre le fichier et la ligne cités, juge la classe (vraie, périmée, promesse non tenue, douteuse, doublon,
   omise) et le sort. Une preuve qui ne dit pas ce qu'on lui fait dire est un finding. **Les 55 lignes « (à relever) »** : relève toi-même la ligne de code ou conclus qu'elle est fausse. Recompte :
   174 = 112 + 29 + 15 + 18 ; 144 vraies, 16 omises, 6 doublons, 5 douteuses, 2 promesses non tenues, 1 nom de banque (un petit script de lecture sur les lignes `| R…` du tableau suffit).
2. **Règles omises.** Cherche au code les règles visibles que ni le chapitre ni l'inventaire n'écrivent : `crates/kesh-import/src/{csv,camt053}` (refus, bornes), `crates/kesh-api/src/routes/{bank_imports,
   bank_profiles,bank_statements_manual,bank_import_fingerprint}.rs`, `crates/kesh-core/src/bank_imports.rs` et `bank_imports/manual.rs`, le catalogue `crates/kesh-i18n/locales/fr-CH/messages.ftl`
   (clés `bank-import-*`, `wise-import-*`, `paypal-*`, `stripe-*`), l'écran `frontend/src/routes/(app)/bank-import/` et `frontend/src/lib/features/bank-import/`. Les 16 omises de la fiche sont-elles
   toutes vraies ? en manque-t-il (taille, droits, extension, relevé en double dans un CAMT, comptes archivés ou clos, audit) ?
3. **Promesses.** Rejoue P1 à P7 de la fiche sur le chapitre (`tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>'`) ; cherche toute autre promesse (« automatiser », « sans risque », « jamais », « garanti »,
   « prévu », « pas encore », « bientôt »), version, numéro d'issue, jargon, nom de tiers. Les deux promesses non tenues (R001, R112) le sont-elles vraiment ? La fiche en retire-t-elle une vraie ? Vérifie
   `gh issue view 233` (lecture seule).
4. **Le chapitre contre le code, phrase par phrase, dans les sections denses.** Reprends au moins : le refus de signe (R058-R060), la garde des lignes à ignorer (R061), la colonne Devise (R063-R064), le
   contrôle d'équilibre exact de la saisie contre la tolérance d'un centime de l'import (R028, R093), la comparaison du solde de départ (R099), la suppression d'un import (R031-R041), l'empreinte des doublons
   (R100), le verrou de cinq secondes (R021). Une règle que le chapitre écrit autrement que le code est un finding, même si l'inventaire la dit « vraie ».
5. **Prestataires (PayPal, Stripe, Wise).** Les 62 lignes du bloc sont lues à moitié : prends-en au hasard dix et relis-les au code (`provider_accept.rs`, `wise.rs`, `paypal.rs`, `stripe.rs`, `paypal_downloads.rs`,
   `stripe_downloads.rs`, `wise_imports.rs`, `crates/kesh-import/src/{paypal,stripe,wise}.rs`). La règle du seuil de cinq jours (Wise, R411), la limite de trente ans (Stripe, R307), la fenêtre de 30 jours et les
   trois ans (PayPal, R216, R218), le plafond de 500 par lot (R223) : prouve-les ou réfute-les.
6. **Plan et splitting.** Vingt et une sections, un concept chacune ? B2 (tableau des avertissements) et B9 (lignes invalides) se recoupent-elles ? L'étiquette `sec:import-dans-kesh` (citée par
   `plan-comptable.tex`) tombe-t-elle sur la bonne section ? Le signal de splitting (Q1) est-il justifié, la recommandation sûre ? Les tâches T1-T4 et T5-T7 se séparent-elles sans cycle ?
7. **Recoupements.** Le tableau de la fiche est-il complet et juste ? Relis `comptes-bancaires.tex`, `tableau-de-bord.tex`, `exercices-comptables.tex`, `reconciliation-bancaire.tex`,
   `faq-et-depannage-utilisateur.tex`, `plan-comptable.tex`, `comptabilite-multi-devises.tex`, `annexes.tex` : un doublon ou une contradiction oubliés ? Une étiquette citée existe-t-elle encore après le plan ?
   Lis `sprint-status.yaml` pour les fiches 77-4, 77-8, 77-11, 77-15 et les Epics 94 à 98 : un recoupement manque-t-il ?
8. **Gardes.** `crates/kesh-api/tests/textes_coherents.rs` (G2, G4/G5/G20, G19, G25, **G26**, G29) : le plan et les règles les respectent-ils ? G26 compare des empreintes : la fiche peut-elle savoir si PayPal, Stripe,
   Wise ou une banque passent (lis le code de la garde, n'écris rien) ? Une garde omise est un finding. Ne lance **pas** `cargo`.
9. **Issues.** `gh issue list --state all --search "<mots>"` (lecture seule : import bancaire, CAMT, CSV, profil, doublon, relevé saisi, Wise, PayPal, Stripe) : une issue ouverte couvre-t-elle une règle de la fiche
   ou une promesse retirée ? #233, #710, #915, #922 : leur état dit-il autre chose que la fiche ?
10. **Manuel, PDF compris.** Compare le manuel utilisateur (`docs/manual/fr/`) au code et à la fiche, **PDF compris** : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '` aplati **avant** de
    greper. Cherche les chapitres qui disent autre chose que la fiche sur l'import, le CAMT, le CSV, la saisie, la suppression, la tuile du solde de clôture, l'archivage d'un compte, la devise d'un relevé.
11. **AC, tâches, décomptes.** Chaque AC est-il vérifiable par une commande ? Recompte tout décompte de la fiche (174, 112/29/15/18, 14 versions, 4 issues, 212 phrases, 49 erreurs de structure, 21 sections, neuf étiquettes
    citées de l'extérieur, trois captures) depuis la source, avec son périmètre. Les trois captures nommées sont-elles les seules ?
12. **Questions.** Q1 à Q5 : la réponse par défaut est-elle sûre ? Une décision que la fiche prend seule revient-elle au Project Lead ? Y a-t-il un cas rare que la fiche code au lieu de l'écrire (CLAUDE.md, 2026-12-04) ?

## Interdits

Aucun `.tex`, aucun code, aucun PDF, aucun catalogue modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit (`scripts/langage-clair.py` en lecture
seule est permis) ; **aucune** écriture sur GitHub (`gh issue create`, `comment`, `close`, `edit`, `label`) ; pas de sous-agent ; aucun `git push`, `git merge`, `git checkout` d'une autre branche ; rien lu dans `~/kesh/` ;
aucune donnée réelle (ni IBAN, ni solde, ni ligne d'un relevé réel) dans ton rapport ; aucun fichier écrit hors de ce rapport. Lecture seule : `grep`, `git log/diff/show`, `gh ... list/view`,
`python3 -I scripts/langage-clair.py`, `pdftotext`.

## Rendu

Trie les findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec : fichier et ligne de la fiche, preuve citée (extrait du code), correction proposée. Termine par le **compte C/H/M/L** et la **liste des axes exercés et
non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe). Tu relis tes propres « 0 » : un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu.
