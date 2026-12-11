# Prompt de la passe de validation P1 — fiche 77-23 (Monitoring et logs, Conformité légale suisse)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais** : première passe, jamais ciblée, jamais Haiku. Rien n'a encore été remédié : **tout se cherche**.

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-23-admin-monitoring-conformite.md` et son inventaire `77-23-inventaire-regles.md` (branche
`story/77-23-admin-monitoring-conformite`, partie de l'epic à `8d4f2b5d6`, `main` v0.25.1). Elle prépare la réécriture en langage clair des chapitres *Monitoring et logs* et *Conformité légale
suisse* du manuel d'administration (`docs/manual/fr/chapitres/administration/monitoring-et-logs.tex` et `conformite-legale-suisse.tex`). **Rien ne se réécrit** : tu juges la fiche, tu ne touches à
aucun fichier de production ni à aucun chapitre.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Documentation à synchroniser*), `docs/manual/guide-de-redaction.md`, le fichier
d'epic `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-23), les fiches modèles `77-17-admin-prerequis-installation.md` et `77-13-analytique-exports.md`, puis la fiche à valider, son
inventaire et les deux chapitres actuels.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Inventaire contre le code.** Reprends chaque ligne M01-M43, C01-C36 et F01-F33 : ouvre le fichier et la ligne cités, juge la classe (vraie, fausse, périmée, promesse non tenue, doublon) et le sort. Une preuve qui ne
   dit pas ce qu'on lui fait dire est un finding. Recompte : 43 + 36 + 33 = 112 ; la ventilation par classe de la fiche (monitoring 32/3/2/2/2/2 ; conformité 18/3/1/1/13 ; Facturation 32/1).
2. **Règles omises.** Cherche au code les règles visibles que ni le texte actuel ni l'inventaire n'écrivent : `/health` (champs, statuts), niveaux et cibles de journal, noms de fichier de journal, bornes des réglages de la
   page *Facturation* (plafond du montant minimum, plafond du règlement groupé, rôles), refus et messages, audit des réglages. Contrôle `routes/health.rs`, `logging.rs`, `config.rs` (journalisation), `mcp/{reseau,transport}.rs`,
   `routes/company_invoice_settings.rs`, `kesh-db/src/repositories/{company_invoice_settings,invoices}.rs`, `kesh-api/src/errors.rs`.
3. **Promesses.** Rejoue P1 à P9 sur les deux chapitres (`tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>'`) ; cherche toute autre promesse, « garanti », « conforme », « obligatoire », « recommandé », « pas encore », version, numéro
   d'issue ou d'epic, jargon, nom de tiers. Les neuf sont-elles vraiment des promesses non tenues, ou la fiche en retire-t-elle une vraie ?
4. **Ce que Kesh fait réellement (conformité).** Pour chaque ligne « vraie » des sections C2, C3 et C4, la règle est-elle établie par le code ? Pour chaque ligne « retire », le retrait est-il juste (jamais retirer une règle visible
   vraie : une borne, un refus) ? **Aucune garantie de conformité, aucun avis juridique** : la fiche en laisse-t-elle un ? La fiche oublie-t-elle une chose que Kesh fait pour la conservation (sauvegardes, export) ?
5. **Citations de loi.** La décision F3 (aucune citation) est-elle justifiée ? Contrôle, par une lecture web de `fedlex.admin.ch` **sans rien y envoyer**, l'un des articles cités (957a, 958f CO) ; si le texte se lit, juge
   l'écart avec la correspondance du chapitre actuel ; si la page reste vide, dis-le. Ne rends un finding que sur ce que tu as lu.
6. **Plan.** Quatre et huit sections, gabarit en trois parties, un concept par section (C5 mêle-t-elle plus d'un concept ? M3 et M4 sont-elles bien séparées ?), étiquettes, ce qui déménage, les renvois (un `\ref` vise-t-il une
   étiquette qui existe ? une étiquette citée existe-t-elle ailleurs ?). Marqueurs : plages R001 / R201 cohérentes avec l'inventaire.
7. **Recoupements.** Le tableau de la fiche est-il complet et juste ? Relis `securite.tex`, `le-serveur-mcp.tex`, `configuration.tex:300-310`, `sauvegarde-et-restauration.tex`, `maintenance.tex`, `depannage.tex`,
   `a-propos-de-ce-manuel.tex`, `presentation-de-kesh.tex`, `administration/annexes.tex`, et les chapitres utilisateur réécrits : y a-t-il un doublon ou une contradiction oubliés ? **La fiche ne modifie pas `securite.tex`
   (Epic 96)** : vérifie qu'aucune tâche ne l'y oblige. Lis `sprint-status.yaml` et les fichiers d'epic de `main` pour les Epics 81 à 88 et 94 à 98 : un recoupement manque-t-il ?
8. **Gardes.** `crates/kesh-api/tests/textes_coherents.rs` (G2, G4/G5/G20, G19, G25, G26, G29), `tests/audit_route_registry.rs` (`le_manuel_dit_le_compte_du_registre`), `tests/configuration_transmise*` (G14 à G16, borne Synology),
   et tout lecteur du manuel d'administration assemblé : le plan et les règles respectent-ils chacune ? Une garde omise est un finding. Ne lance **pas** `cargo` : lis les gardes.
9. **Issues.** `gh issue list --state all --search "<mots>"` (lecture seule : monitoring, journal, health, conformité, rappel, TVA, plafond) : une issue ouverte couvre-t-elle une règle de la fiche ? Une promesse retirée a-t-elle une
   issue qui l'attendait ?
10. **Manuel, PDF compris.** Compare le manuel (`docs/manual/fr/`) au code et à la fiche, **PDF compris** : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '` aplati **avant** de greper. Cherche les autres
    chapitres qui disent autre chose que la fiche sur `/health`, le healthcheck, le journal, la rétention, la TVA ou les comptes désignés.
11. **AC, tâches, décomptes.** Chaque AC est-il vérifiable par une commande ? Recompte tout décompte de la fiche (112, 43/36/33, dix-huit mentions de version, neuf promesses, douze sections) depuis la source, avec son périmètre.
12. **Questions.** Q1 à Q4 : la réponse par défaut est-elle sûre ? Une décision que la fiche prend seule revient-elle au Project Lead ?

## Interdits

Aucun `.tex`, aucun code, aucun PDF, aucun catalogue modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit ; **aucune** écriture sur GitHub (`gh issue create`,
`comment`, `close`, `edit`) ; pas de sous-agent ; aucun fichier écrit hors de ce rapport. Lecture seule : `grep`, `git log/diff/show`, `gh ... list/view`, `python3 -I scripts/langage-clair.py`, lecture web de `fedlex.admin.ch`.

## Rendu

Trie les findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec : fichier et ligne de la fiche, preuve citée (extrait du code), correction proposée. Termine par le **compte C/H/M/L** et la **liste des axes exercés et non
exercés** (un « 0 finding » sans cette liste ne compte pas comme passe). Tu relis tes propres « 0 » : un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu.
