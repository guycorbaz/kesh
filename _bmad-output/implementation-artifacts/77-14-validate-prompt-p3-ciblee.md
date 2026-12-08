# Prompt de la passe ciblée P3 — fiche 77-14

Passe **ciblée**, **une seule lentille**, **contexte frais**, modèle **Haiku** (la P2 était Sonnet ; une première passe n'est jamais
ciblée, celle-ci est la troisième). Elle porte **sur le seul commit de la remédiation de la P2** : `git diff HEAD~1 HEAD` dans le
worktree `/home/gcorbaz/devel/kesh-77-14` (branche `story/77-14-isolation-tracabilite`), un seul fichier de fiche
(`_bmad-output/implementation-artifacts/77-14-isolation-tracabilite.md`) et `sprint-status.yaml`. Le rapport P2 est
`/home/gcorbaz/devel/kesh-gate-logs/e77/77-14-validation-P2.md`.

## Lentille unique : les phrases neuves du commit sont-elles vraies au code ?

Pour chaque ligne ajoutée du diff, relis au code la prémisse qu'elle affirme et dis si elle est vraie :

1. M1 : « N° d'entité » = numéro interne de la pièce (`invoices.rs` l. 886-888, `journal_entries.rs` l. 910-911,
   `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte` l. 365-368 et 656) ; l'affirmation que ce lien *Historique* est le seul
   lien de `frontend/src` vers `/audit-log?entityType=` (`grep -rnF "audit-log?" frontend/src`) ; que les rôles qui le voient sont
   `Admin` et `Comptable` ; que la colonne *N°* de `audit-log/+page.svelte` affiche `entityId` (l. 387).
2. L1 : `letterings.rs` l. 2024-2031 et `kesh-core/src/invoice_format.rs` l. 326-335.
3. L2 et L3 : `docs/manual/fr/chapitres/administration/securite.tex` l. 71 et 82 (intitulé de la puce, énumération des gestes avec marque).
4. L5 : `crates/kesh-api/src/audit_labels.rs` l. 173-174 et 183-184 ; `crates/kesh-i18n/locales/fr-CH/messages.ftl` l. 4029-4033 ;
   `routes/mcp_envois.rs` l. 247-255 (qui écrit les envois validés ou refusés) ; `services/serveur_mcp.rs` l. 274-298.
5. L4 : la note ajoutée sous « Règles visibles à écrire » cite exactement le guide (`docs/manual/guide-de-redaction.md` § 6 et point
   du « deux règles proches ») ; le guide est-il bien muet sur la place du marqueur d'une règle scindée ? Les remplacements de jargon
   (R003, R028, R030, R038) gardent-ils le sens vrai de la règle ?
6. L6 et L7 : la phrase de `bienvenue-dans-kesh.tex` l. 35 (fin de la liste négative) permet-elle la place annoncée ; l'exception de
   l'AC 3 est-elle cohérente avec ses lignes P1 et P7 ?
7. Propagation : grep du symptôme (`numéro de la pièce`, `numéro de l'entrée`, « N° ») sur toute la fiche ; chaque occurrence restante
   est-elle correcte ? Les totaux (59 lignes, 41 marqueurs, 16, 24/25) sont-ils inchangés et exacts ?

## Interdits

Aucune écriture hors `/home/gcorbaz/devel/kesh-gate-logs/e77/` ; ni `cargo`, `npm`, `make`, `docker`, `scripts/prepare-release.sh` ou tout
script qui écrit, ni sous-agent, ni écriture sur GitHub. Un CRITICAL ou HIGH affirmant une absence se vérifie par `grep -nF`.

## Rapport

Écris `/home/gcorbaz/devel/kesh-gate-logs/e77/77-14-validation-P3.md` : findings par sévérité, avec fichier et ligne ; **axes exercés et
non exercés** (obligatoire : un « 0 finding » sans cette liste ne compte pas) ; verdict : la boucle se clôt-elle ?
