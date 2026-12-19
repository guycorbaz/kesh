# Prompt de la revue de code P2 — story 77-3 (Premiers pas, Onboarding)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais**. La P1 (Opus, tête `296a6454c`) a rendu 0/0/6/8 ; sa
remédiation est sur la branche `story/77-3-premiers-pas-onboarding`. La story ne change que des `.tex` et une garde de texte
(G18-bis de `crates/kesh-api/tests/textes_coherents.rs`) : aucun code de production, aucune migration, aucun E2E.

## Mission

Relis, comme un relecteur adversarial, le diff de la branche contre `4110a6b2e` :
`git diff 4110a6b2e HEAD -- docs/manual crates`. Les constats de la P1 ne sont pas des preuves : rouvre le code.

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Qualité du code*, § *Documentation à
synchroniser*), `docs/manual/guide-de-redaction.md`, la fiche `77-3-premiers-pas-onboarding.md` (AC, P1 à P13, R001 à R019, D1 à
D9, Dev Agent Record), puis `bienvenue-dans-kesh.tex` et `facturation.tex` comme modèles.

## Axes (tous obligatoires)

1. **Ancien et nouveau texte, phrase par phrase.** Lis l'ancien texte :
   `git show 4110a6b2e:docs/manual/fr/chapitres/utilisateur/premiers-pas.tex` et `…/onboarding.tex`. Range toi-même chaque règle :
   gardée, renvoyée ou retirée, **avant** de lire l'inventaire du Dev Agent Record, puis compare. Une règle que l'utilisateur
   rencontre et qui a disparu est un finding. Ouvre le chapitre visé par chaque renvoi : il doit porter la règle. Contrôle les
   numéros de ligne et le décompte de l'inventaire.
2. **Règle par règle contre le code**, R001 à R019, et surtout les phrases neuves de la remédiation : comptes obligatoires et
   facultatifs (`company_invoice_settings.rs`, `onboarding.rs`) ; plan créé au choix de la langue comptable ; dates et nom du
   premier exercice (`premier-exercice.ts`, `exercice.rs`) ; liste des comptes liés (`bank-accounts/format.ts`) ; bulle d'un
   compte miroir et du premier exercice (`account_summary.rs`, `opening.rs`) ; endroits où paraît la « i » ; limite par adresse
   IP des envois de mot de passe (`auth.rs`) ; page absente du menu (`sidebar-accordion.ts`) ; bannière de configuration
   incomplète (`onboarding-screens.ts`) ; modifications non enregistrées de *Facturation*.
3. **Simplicité.** Le but est un texte simple et complet. La remédiation a-t-elle alourdi une section, introduit un mot de métier,
   répété une règle ou développé un cas rare ? « La personne qui a installé Kesh » est-elle employée partout et seule ?
4. **Promesses.** Aucun fichier du diff ne promet ce que Kesh ne fait pas (« prévu », « à venir », « ultérieure », « encore »,
   « bientôt »). Ctrl+N porte sa réserve sur le navigateur ; Ctrl+S ne dit que ce qu'il fait. Relance les greps négatifs de
   l'AC 3 sur le texte aplati ; aucun numéro d'issue, d'epic ni de version dans les deux chapitres.
5. **Manuel, PDF compris.** Compile une **copie** de `docs/manual` dans un dossier neuf sous ton répertoire temporaire
   (`make user`, `make admin`), aplatis le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"` ; attention aux
   ligatures), vérifie que chaque règle y est, qu'aucune référence n'est indéfinie, et regarde les pages des deux chapitres.
6. **Guide de rédaction.** `python3 -I scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`), `--label sec:premiers-pas` et
   `--label sec:onboarding` ; voix active, impératif, une idée par phrase, libellés exacts du catalogue fr-CH, points 13 à 15.
7. **Garde G18-bis.** Les motifs interdits attrapent-ils l'infinitif et l'impératif sans faux positif ? Lis le journal des
   mutations (`kesh-gate-logs/e77/77-3/mutation-G18bis.log`).
8. **Périmètre, propagation et chiffres.** Aucun PDF ni CHANGELOG dans le diff. Greppe les symptômes corrigés dans le dépôt
   (« exploitant », « Retrouver son mot de passe », « formulaire en cours », « centre de notifications »). Recompte chaque
   chiffre du Dev Agent Record et du Change Log, avec son périmètre.

## Interdits

- Aucune écriture dans le dépôt : ni `git commit`, `add`, `merge`, `checkout`, `stash`, ni `sed -i`, ni redirection vers un fichier
  du dépôt, ni `cargo`, `npm`, `docker`, ni `scripts/prepare-release.sh` ou autre script mutant. `make` sur la copie seulement.
- Aucune écriture sur GitHub. Aucun sous-agent. Aucune installation.

## Livrable

Un rapport `kesh-gate-logs/e77/77-3/revue-P2.md` : décompte **C / H / M / L** ; pour chaque finding, sa sévérité, son fichier et sa
ligne, l'extrait qui le prouve, le correctif proposé, et s'il est **d'origine** ou **né de la remédiation de la P1**. Puis la liste
des axes **exercés** et **non exercés** : un « 0 finding » sans cette liste ne compte pas comme passe. Un finding CRITICAL ou HIGH qui
affirme une absence se vérifie par `grep -nF` avant d'être rapporté.
