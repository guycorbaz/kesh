# Story 110-10 : solde de la dette de l'Epic 110 (deux sujets sans risque)

Status: ready-for-dev

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/110-10-solde-dette-epic` (partie de `origin/epic/110-corrections-0271`, tête `619500720`). Étape 0 faite : les neuf fiches `110-*.md`, les rapports `fusion-*.md`, `110-*-revue-fusion.md` et `110-*-revue-p*.md` de `kesh-gate-logs/e110/`, et `decisions-a-reporter.md` (section « Solde 110-10 » et ligne « LOW cosmétique ») relus ; chaque point cherché au code de la branche, aux manuels (sources `.tex`) et au guide de l'API. Rien n'a été compilé ni exécuté pour cette fiche. **Aucun changement de règle métier, de migration ni de contrat de l'API.** Le plafond de l'epic est **deux issues** (`epic-110-corrections-0271.md`, ligne 110-10) : la story retient **deux sujets** (§ *Sujets retenus*) ; ce qui dépasse est nommé au § *Écarté et nommé*.*

## Story

En tant que mainteneur de Kesh,
je veux que la phrase de la pastille « Montant identique » écrive sa devise comme la colonne voisine, que l'annexe « Ce qui a changé » dise ce que la trace par écriture ne rattrape pas, et que le test de volume de l'export de souveraineté monte enfin son jeu de données,
afin que l'écran ne dise pas deux formes d'un même montant, qu'un lecteur du manuel sache pourquoi l'*Historique* d'une ancienne réimputation reste muet, et que la durée de l'instantané de l'export (#465) puisse se mesurer sur mille écritures.

## Ce qui reste des issues de la 101-7 : rien à coder

La 101-7 (solde de l'Epic 101, #1989 et #1966) est reprise **en entier** par la 110-9 (`done`, tête `bd08d8a5d`). Lu au code de la branche :

- **#1989** : `frontend/tests/e2e/helpers/toasts.ts` existe (`aucunToast`, `aucunElement`) ; quinze sites convertis (fiche 110-9, § 1, AC1, AC2 tenus).
- **#1966** : `grep -rn "ubuntu-24.04" .github/workflows docs` vide ; `release.yml` et `codeql.yml` sur `ubuntu-26.04` ; AC3 et AC4 tenues par l'essai du 2026-12-19 (runs 50490966403, 50490966425, 50491004263).

Les deux issues restent **ouvertes** jusqu'à la release (`gh issue view 1989 --json state` : `OPEN`, milestone `v0.28.0`) : elles se ferment par le corps de la PR de release, non par un commit (§ *Issue Tracking Rule*). **Aucune tâche de code ici.** Reste de la 101-7 : la dette des Epics 94 et 96 (stories de solde retirées, ligne `101-7-solde-dette-epic` de `sprint-status.yaml`) n'est pas celle de l'Epic 110 : voir la question Q1.

## Sujets retenus

### Sujet A : trois textes qui disent moins que le code (sans risque, un module de production)

| # | Point | État au code (`619500720`) | Décision |
|---|---|---|---|
| A1 | Pastille bleue (110-4) : la phrase écrit le montant sans devise | `SameAmountReceivedLine.svelte:46` passe `amount: formatSwissAmount(new Big(view.amount))` : « 1’000.00 » ; la colonne de la même ligne écrit `{p.transaction.amount} {p.transaction.currency}` (`ProviderReviewPage.svelte:674`) : « -1000.00 CHF ». La vue `SameAmountReceivedView` (`provider_accept.rs:629-646`) ne porte pas de devise. | **Retenu.** La devise est celle de la proposition **par construction du critère** (la réception est « de même devise », fiche 110-4, § 4 (b), `reconciliation_link.rs` en-tête 507-521) : le composant la reçoit de la ligne, **sans champ neuf à l'API**. |
| A2 | `comptabilite-analytique.tex`, dernière puce (110-3) | l. 209 : « Si l'*Historique* d'une écriture modifiée ne montre pas ce changement, l'entrée de la facture liste les écritures touchées. » Vraie, mais elle vise sans le dire les réimputations d'**avant** la 110-3 (une seule trace globale, pas de rattrapage : décision D7 de la 78-2). | **Retenu, à l'annexe seulement** (décision de l'orchestrateur du 2026-12-20, suite à la revue de fusion 110-3, LOW 2) : le corps du chapitre décrit la dernière version et **ne bouge pas** ; l'annexe `annexes.tex`, § « Ce qui a changé » (`\paragraph{Version 0.27.1.}`, l. 84), dit le rattrapage absent. |
| A3 | Clé `audit_entries_already_present` (110-1) au manuel utilisateur, absente de `docs/api-external.md` | Le manuel la donne (`tracabilite-journal-d-audit.tex:31`). Au guide de l'API : `grep -n "audit_entries_already_present\|full_import" docs/api-external.md` **vide**. Le journal d'audit est **fermé à toute clé** (`api-external.md:88`, `403 API_KEY_MANAGEMENT_FORBIDDEN` sur `/audit-log`, `/audit-log/vocabulary`, `/audit-log/export.csv`) et la restauration relève de l'administration, fermée aux clés. | **Écarté : aucune ligne à ajouter.** Le guide de l'API ne décrit que ce qu'un client d'API atteint ; le détail d'une trace qu'aucune clé ne lit n'y a pas sa place (revue de fusion 110-1, L1 : « aucune action requise »). Preuve à rejouer par le dev (T1 ci-dessous). |

### Sujet B : le test de volume de l'export de souveraineté monte son jeu de données (test seul)

`crates/kesh-api/tests/exports_global_e2e.rs`, `export_global_zip_large_dataset_perf` (l. 1490, `#[ignore]`, AC #29(g) : mille écritures, moins de dix secondes, moins de 5 Mo). Lancé à la main par la 110-5 (`--run-ignored only`), il **échoue au montage**, avant tout appel de l'export : la boucle de la l. 1513 poste mille écritures de **même libellé** `"Perf test entry"`, mêmes lignes (10.00, mêmes comptes), à des dates qui reviennent tous les 365 jours (`i % 365`) ; la règle anti-doublon de la création d'écriture (`find_duplicate_in_tx`, `journal_entries.rs:1160-1215` : même date, même journal, **même libellé exact**, mêmes lignes) refuse la seconde écriture d'un même jour (`JournalEntryProbableDuplicate`). C'est un défaut **du test**, antérieur à la 110-5 et sans rapport avec l'export. Conséquence : la durée de l'instantané (110-5) n'a **jamais été mesurée** sur un grand volume (fiche 110-5, Completion Notes, « Mesure … non obtenue »). P3 (test défaillant).

**Correctif** : un libellé distinct par écriture (`format!("Perf test entry {i}")`), la clé d'égalité du libellé suffisant à lever le doublon sans toucher à la règle ni aux montants. **Aucune** modification de production.

## Écarté et nommé (au-delà du plafond de deux ; à ouvrir en issues par l'orchestrateur, après recherche `--state all`)

1. **La fenêtre « Réévaluer les devises » n'est pas mesurée à un solde à sept chiffres** (`routes/(app)/settings/fiscal-years/+page.svelte:849-851`, `fiscal-year-revaluation-dialog` ; fiche 110-8, § *Écarts laissés*, qui dit « à ouvrir en issue si elle déborde »). Le registre `charte-interface-ecarts.md:197` cite #1963 pour les deux fenêtres, mais #1963 ne vise que « Préparer la clôture » ; aucune issue n'existe (`gh issue list --state all --search "Réévaluer"` : vide). **Demande une mesure dans un vrai navigateur avant d'être un défaut** : issue de vérification, P3. La colonne « Écriture prévue » coupée à droite (capture « après » de la 110-8) y va aussi.
2. **Les quatre suites de la 110-4** (fiche 110-4, § *Suites proposées* : jaune, orange, rouge, et le reste de la gradation de Guy) : déjà prévues « à ouvrir par l'orchestrateur », hors dette.
3. **Les noms accessibles des champs de la société** (nom, IDE, e-mail, téléphone, site : intitulé en `<dt>`, non relié au champ ; fiche 110-7, angle mort assumé) : la charte (FO1) le traite écran par écran ; une issue **si Guy la veut**.
4. **Un contrôle d'absence d'un message durable posé avant son événement** (fiche 110-9, § *Angles morts assumés*) : autre classe que #1989, non inventoriée, déclarée angle mort par décision de Guy du 2026-12-19. Rien à faire.
5. **Rouge intermittent `toast-erreur-persistante.spec.ts:118` (l. 138)** : c'est **#2006**, qui a sa propre issue (exclu).
6. **« v0.27.1 » à remplacer par « 0.28.0 »** (`api-external.md` lignes 904, 1054, 1261, 1628, 1646 et autres fiches) : se fait à l'**intégration de la release**, non ici (décision de Guy du 19.12, exclu).
7. **#2191** : exclue (sa propre issue).
8. **Déjà soldés, relus au code** : le doublon des marqueurs `% R1749`, `% R1750` (revue de fusion 110-7, LOW 1) : `grep -rnoE "% R17(49|5[01])" docs/manual/fr` rend trois lignes, une par numéro (R1749 et R1750 en `carnet-d-adresses.tex:107` et `:154`, R1751 en `comptes-bancaires.tex:4`) ; le renvoi « manuel d'administration, *Sauvegarde et restauration* » (LOW 2) : le chapitre porte ce titre (`sauvegarde-et-restauration.tex:2`, `\section{Sauvegarde et restauration}`).

## Critères d'acceptation

1. **AC1 (A1)** : la phrase de la pastille écrit le montant **suivi de sa devise**, au format de la colonne (« 1’000.00 CHF ») ; le composant reçoit la devise de la ligne (`p.transaction.currency`) ; aucune clé de catalogue, aucune réponse d'API ne change.
2. **AC2 (A2)** : l'annexe « Ce qui a changé » dit, à l'entrée de la version qui porte la trace par écriture, qu'une réimputation faite **avant** cette version n'a que l'entrée de la facture (qui liste les écritures touchées), l'*Historique* des écritures ne la montrant pas, et que Kesh ne la rattrape pas. Le corps de `comptabilite-analytique.tex` n'est **pas** modifié.
3. **AC3 (A3)** : le guide de l'API ne change pas ; la preuve de l'écart assumé est dans le Dev Agent Record.
4. **AC4 (B)** : `export_global_zip_large_dataset_perf` **monte** (aucun `JournalEntryProbableDuplicate`), et son verdict est celui de l'export : durée et taille **mesurées** et consignées au Dev Agent Record (journal dans `kesh-gate-logs/e110/110-10/`). Si le test **rougit sur ses seuils** (dix secondes, 5 Mo), c'est une **découverte** sur l'export de la 110-5 : le dev ne change pas les seuils, il rend la main à l'orchestrateur avec la mesure (question Q2).
5. **AC5** : aucune autre ligne de production, aucune migration, aucun changement de contrat ; les gardes de cohérence du manuel et du frontend verts.

## Tâches

- [ ] **T0. Étape 0** : `git merge origin/epic/110-corrections-0271` ; relire `SameAmountReceivedLine.svelte`, `ProviderReviewPage.svelte:674-690`, `annexes.tex:74-97`, `exports_global_e2e.rs:1475-1555` ; recompter les greps de la fiche.
- [ ] **T1. Preuve de A3 (rien à écrire)** : `grep -n "audit_entries_already_present\|full_import" docs/api-external.md` vide ; `grep -n "403 API_KEY_MANAGEMENT_FORBIDDEN" docs/api-external.md` rend la ligne 88 ; consigner les deux sorties au Dev Agent Record.
- [ ] **T2. A1, la devise de la pastille** (AC1) : `frontend/src/lib/features/provider/SameAmountReceivedLine.svelte` : prop `currency: string`, argument `amount` = `` `${formatSwissAmount(new Big(view.amount))} ${currency}` `` ; la documentation de tête du composant le dit ; `ProviderReviewPage.svelte:684` : `<SameAmountReceivedLine view={sameAmount} currency={p.transaction.currency} {testId} />`. Relire d'abord que `p.transaction.currency` est bien la devise du critère (§ 4 (b) de la fiche 110-4) pour les trois prestataires ; si l'un d'eux la lit ailleurs, nommer la source au Dev Agent Record.
- [ ] **T3. Test de A1** : `SameAmountReceivedLine.test.ts` : le montage passe `currency: 'CHF'`, l'attendu `toContain('1’234.50 CHF')` ; un cas en `EUR` ; **mutation** : retirer la devise du composant, le test doit rougir (rapport consigné). Une garde de propagation : `grep -rn "SameAmountReceivedLine" frontend/src | grep -v "\.test\."` ne rend que le composant et son unique appelant.
- [ ] **T4. A2, l'annexe** (AC2) : `docs/manual/fr/chapitres/utilisateur/annexes.tex`, `\paragraph{Version 0.27.1.}` : une phrase qui renvoie à `\S\ref{sec:reimputation-analytique}` (étiquette définie en `comptabilite-analytique.tex:166`, relue à la revue de fusion 110-3). Texte proposé : « Le changement de compte analytique d'une facture inscrit désormais une entrée par écriture modifiée, visible dans son \emph{Historique} (\S\ref{sec:reimputation-analytique}). Un changement fait avant cette version n'a que l'entrée de la facture, qui liste les écritures touchées ; Kesh ne l'a pas rattrapé. » Phrase écrite **une seule fois** (règle « manuel sans répétitions ») : le corps ne répète pas. Vérifier qu'aucune phrase voisine de l'annexe ne dit déjà la même chose (`grep -n "réimput" annexes.tex`, vide à la rédaction de la fiche).
- [ ] **T5. B, le test de volume** (AC4) : `exports_global_e2e.rs`, boucle de la l. 1513 : libellé `format!("Perf test entry {i}")` (le type attendu par `post_entry` est `&str` : emprunter la chaîne) ; relire que `entry_ids` n'est lu nulle part (variable morte ?) ; **lancer** le test à la main (`--run-ignored only`, sous `scripts/mem-guard.sh`, verrou de gate) **avant** la correction (rouge au montage, journal), puis **après** (monte ; durée et taille de l'export). **Mutation** : remettre un libellé fixe, le test doit rougir au montage.
- [ ] **T6. Manuel** (règle « toute règle visible s'écrit au manuel » ; `docs/manual/guide-de-redaction.md` § 6, § 10, § 12, § 15 pour les marqueurs) : voir § *Manuel* ci-dessous.
- [ ] **T7. Contrôles** : `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` ; `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit` (le test de la pastille) ; E2E ciblé `frontend/tests/e2e/provider-same-amount.spec.ts` (aucune assertion de texte de montant au 2026-12-20 : `grep -n "toContainText\|toHaveText" ` vide) ; `scripts/test-fast.sh` ; manuel : `make fr` dans `docs/manual/` sans `undefined reference`, **PDF non commités** (règle des branches `story/…`). Gate complet au push (`gate-ci.sh`).
- [ ] **T8. Recette visuelle** (règle : un contrôle visible modifié) : capture de la ligne à pastille bleue sur une base de démonstration, devise visible, jointe au Dev Agent Record et au prompt de la revue, hors dépôt (`kesh-gate-logs/e110/110-10/recette/`), thème clair.

## Manuel

Règles visibles touchées, **chacune écrite une fois** et vérifiée contre le code **et le PDF aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) avant de greper :

1. **Ce que la ligne « Montant identique » donne** (A1) : `comptes-prestataires.tex:224`, « Elle donne le montant, la date, le compte et le numéro de l'écriture » devient « le montant et sa devise, la date, … ». Une seule phrase ; le reste de la sous-section (`sec:montant-identique`) ne change pas.
2. **Ce que le journal ne montre pas d'une réimputation ancienne** (A2) : à l'annexe seulement (T4). Le corps de `comptabilite-analytique.tex` (l. 208-209) reste tel quel : sa dernière puce est vraie ; l'annexe porte l'historique.
3. **Aucune règle neuve** pour A3 et B (aucun comportement visible : un test, et un détail d'audit que ni le guide de l'API ni une clé n'atteignent ; le manuel utilisateur dit déjà la clé `audit_entries_already_present`).

La passe de revue vérifie que **chacune** y figure, et pas seulement que le manuel ne contredit pas le code.

## Gate adapté aux fichiers touchés

Gate ciblé en cours de boucle (`cargo fmt`, `clippy`, `cargo nextest run -E 'binary(exports_global_e2e)'` pour B, Vitest du composant). **Modules de production : un** (frontend `features/provider`) ; le test de l'export touche un crate de test seulement. Gate complet et E2E complet au dernier commit de code, avant le push, selon la règle de `CLAUDE.md` ; le story file n'affirme que ce qui a tourné.

## Notes de version (pour le CHANGELOG, assemblé à la release)

- **Interface** : la phrase de la pastille *Montant identique* des revues de prestataires écrit la devise du montant, comme la colonne.
- **Manuel utilisateur** : la phrase de la ligne le dit ; l'annexe précise que les changements de compte analytique faits avant la trace par écriture n'ont que l'entrée de la facture.
- Aucun changement de contrat de l'API, aucune migration. Outillage interne (non à écrire au CHANGELOG) : le test de volume de l'export se monte.

## Angles morts assumés (les cas rares s'écrivent)

- La pastille dit la devise de la **proposition**, non celle de la réception, par construction identiques (critère « même devise ») ; si un jour le critère admettait deux devises, la vue devrait porter la sienne.
- L'annexe ne dit pas combien d'écritures anciennes sont concernées : Kesh ne le sait pas, et le cas se lit sur la facture.

## Questions pour Guy

- **Q1. Dette des Epics 94 et 96.** La ligne `101-7-solde-dette-epic` de `sprint-status.yaml` dit qu'elle « reçoit la dette des Epics 94 et 96 » (stories de solde retirées le 2026-12-09), plafonnée à quatre issues. Cette fiche ne traite que la dette de l'**Epic 110**, plafonnée à deux. Je n'ai pas relevé la dette des Epics 94 et 96 : la 101-7, `backlog`, reste-t-elle à instruire (par qui, dans quel epic) ? Je recommande de la laisser à sa propre fiche, hors de cette release.
- **Q2. Si le test de volume rougit sur ses seuils** (AC4) : accepter que le dev rende la main sans toucher aux seuils (dix secondes, 5 Mo), et qu'une issue sur l'export soit ouverte avec la mesure ? Recommandation : oui ; les seuils sont ceux de l'AC #29(g) de la story d'origine, non ceux de l'instantané.

## Décisions de l'orchestrateur (à confirmer par Guy)

- **D1.** A3 est **écarté** plutôt que documenté : le guide de l'API reste celui d'un client d'API.
- **D2.** A1 passe la devise **du composant appelant**, non un champ neuf de la vue : l'API ne change pas, conformément à l'exclusion de la story.
- **D3.** Les sujets A (trois textes, un module) et B (un test) comptent pour **deux issues** : deux commits, deux lignes de notes, aucune règle métier.

## Change Log

- 2026-12-20 — Fiche rédigée (Sonnet 5.5). Sources lues : fiches 110-1 à 110-9, `fusion-110-1/3/4/8/9.md`, `110-5-revue-fusion.md`, `110-7-revue-fusion.md`, `decisions-a-reporter.md`. Trois points connus vérifiés au code : A1 vrai (devise absente), A2 vrai (puce visant les réimputations d'avant la 110-3), A3 **écarté** (journal fermé aux clés, `api-external.md:88`). Trouvés en plus : le test de volume de l'export (B), non joué depuis la 110-5. Soldés relus : marqueurs `R1749`/`R1750`, renvoi « Sauvegarde et restauration ». Validation à faire après.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
