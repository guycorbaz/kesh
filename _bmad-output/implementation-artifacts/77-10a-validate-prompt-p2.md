# Prompt de la passe de validation P2 — fiche 77-10 (Import bancaire)

Passe **complète** (non ciblée), **modèle Sonnet** (la P1 était Opus), **contexte frais**. La P1 a rendu 0/0/4/9 ; ses remèdes sont dans le Change Log de la fiche. Ne relis pas la P1 comme acquise : **tout se cherche**,
y compris ce que la remédiation vient d'écrire (la sévérité se déplace vers le dernier patch).

## Mission

Valide, comme un relecteur adversarial, `_bmad-output/implementation-artifacts/77-10a-import-bancaire.md` et `77-10a-inventaire-regles.md` (branche `story/77-10a-import-bancaire`, partie de `release/2026-12-11`). Elles préparent la
réécriture en langage clair du chapitre *Import bancaire* (`docs/manual/fr/chapitres/utilisateur/import-bancaire.tex`). **Rien ne se réécrit** : aucun fichier de production, aucun chapitre, aucun PDF.

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*), `docs/manual/guide-de-redaction.md`, la fiche, son inventaire, le chapitre actuel.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Remèdes de la P1.** Relis chacun au code : R099 (exception de devise de tout prestataire : `crates/kesh-api/src/routes/bank_accounts.rs:505-512, 1069-1080, 1426`) ; R225 et P9 (`FEE-TRANSFER` faux : `crates/kesh-reconciliation/src/wise.rs:50`,
   `provider_review.rs:231-232`) ; P8 (« dans cette version » : compte-le dans le chapitre ET dans le PDF aplati) ; P4 (`crates/kesh-api/src/stripe/mod.rs:85-91`) ; R024 (`crates/kesh-api/src/lib.rs:1014-1053`) ; les treize lignes
   relevées (R038, R097, R047, R209, R213, R216, R220, R223, R411, R416, R204-R207, R302, R402). Une preuve qui ne dit pas ce qu'on lui fait dire est un finding.
2. **Rejeu de R100 et R052 au code.** R100 : l'empreinte d'un doublon (`crates/kesh-core/src/bank_imports.rs:346-384`) — date, montant, premier identifiant non vide, compte ; le libellé est-il vraiment exclu ? la fenêtre de recherche
   (`kesh-db/src/repositories/bank_transactions.rs`, `find_in_dedup_window`) ? R052 : « une ligne vide est sautée, une ligne d'espaces ou de points-virgules compte » (`crates/kesh-import/src/csv/parser.rs:213-275`, crate `csv`) : cherche un
   test qui le prouve ou dis qu'aucun ne le fait.
3. **Les 42 lignes « (à relever) » restantes** : relève la ligne ou conclus qu'elle est fausse ; recompte (`grep -c "(à relever)"`) et le total 174 = 112 + 29 + 15 + 18.
4. **Règles omises et promesses.** Cherche au code les règles visibles que ni le chapitre ni l'inventaire n'écrivent (import, profils, saisie, PayPal, Stripe, Wise, catalogue `messages.ftl`, écran `frontend/src/routes/(app)/bank-import/`) ; rejoue P1 à P9
   sur le chapitre et sur le PDF aplati (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`, **avant** de greper).
5. **Plan.** Vingt et une sections, un concept chacune ; placement des étiquettes (`sec:import-dans-kesh` → B1, `sec:import-csv` → B6) ; tâches T4 et T7 (place de `\keshfintroisparties`, ordre des sections après scission) : le chapitre de la 77-10a reste-t-il
   d'un seul tenant et compilable ? Q1 à Q5 : réponses par défaut sûres ? un cas rare codé au lieu d'écrit ?
6. **Gardes.** Lis `crates/kesh-api/tests/textes_coherents.rs` : **G2, G4/G5/G20, G19, G25, G29** (et G26) ; le plan, les captures, les renvois et les étiquettes les respectent-ils ? Ne lance pas `cargo`.
7. **Recoupements.** Tableau complet et juste (chapitres cités, #1665, #837, #1367, #1888, 96-2) ? Relis `comptes-bancaires.tex`, `tableau-de-bord.tex`, `reconciliation-bancaire.tex`, `faq-et-depannage-utilisateur.tex`, `plan-comptable.tex`, `annexes.tex`.
8. **Décomptes et AC.** Recompte depuis la source (14 versions, 4 issues, 212 phrases, 49 erreurs de structure, 21 sections, neuf étiquettes citées de l'extérieur) ; chaque AC se vérifie-t-il par une commande ?

## Interdits

Aucun `.tex`, code, PDF ou catalogue modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit (`scripts/langage-clair.py` en lecture seule est permis) ; aucune écriture sur GitHub
(`gh issue create`, `comment`, `close`, `edit`, `label`) ; pas de sous-agent ; aucun `git push`, `git merge` ; rien lu dans `~/kesh/` ; aucune donnée réelle dans ton rapport ; aucun fichier écrit hors de ce rapport. Lecture seule : `grep`, `git log/diff/show`, `gh ... list/view`, `pdftotext`.

## Rendu

Findings triés par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec fichier et ligne de la fiche, preuve citée, correction proposée. Termine par le **compte C/H/M/L** et la **liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe).
Un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu.
