# Prompt de la revue de code P1 — story 77-10a (Import bancaire, manuel utilisateur)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais** : la première passe d'une revue n'est jamais ciblée ni
confiée à Haiku ; le développement a été fait par Sonnet. Branche `story/77-10-import-bancaire` (porte aussi la fiche 77-10b,
**non développée**, qui attend l'Epic 82 : hors revue). Aucun code de production, aucune migration, aucun E2E.

## Mission

Relis, en relecteur adversarial, le diff de la branche contre `origin/main`
(`git diff origin/main...HEAD -- docs crates website frontend`), c'est-à-dire :

- `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex` (réécrit, B1 à B10) ;
- `comptes-prestataires.tex` (neuf : les prestataires déménagés, sous un encadré « À revoir », presque sans retouche) ;
- les lignes voisines : `annexes.tex`, `bienvenue-dans-kesh.tex` (note des chapitres réécrits), `comptabilite-multi-devises.tex`,
  `docs/manual/chapitres.txt`, `docs/manual/fr/user-manual.tex` ;
- les trois captures `docs/manual/fr/screenshots/import-{camt,csv,doublons}.png` (regarde-les en image).

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*,
« Une promesse fausse dans la documentation », « Toute règle visible s'écrit au manuel »), `docs/manual/guide-de-redaction.md`,
la fiche `77-10a-import-bancaire.md` (AC, décisions, Change Log : Q1 à Q5 tranchées par Guy le 2026-12-09, Dev Agent Record)
et `77-10a-inventaire-regles.md`.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **Règle par règle contre la source.** Pour chaque ligne possédée de l'inventaire, ouvre sa preuve (`crates/kesh-import/`,
   les routes d'import de `crates/kesh-api`, `crates/kesh-reconciliation/`, la page d'import du frontend, les catalogues
   `crates/kesh-i18n/locales/fr-CH/messages.ftl`) et dis, ligne lue, si la phrase est vraie, complète et sans excès : formats
   acceptés, bornes (taille, nombre de lignes, fichiers par import), détection des doublons, refus et leurs messages exacts,
   devises, profils CSV, ce qui est comptabilisé ou non, qui peut importer.
2. **Le refus et son remède.** Le tableau des refus (B9) : chaque message est-il recopié mot pour mot, et chaque « Que faire »
   vrai ? Les deux lignes laissées « — » faute de remède vérifié : est-ce acceptable, ou un remède se lit-il au code ?
3. **Règles perdues.** Compare l'ancien texte (`git show origin/main:docs/manual/fr/chapitres/utilisateur/import-bancaire.tex`)
   au nouveau : toute règle visible absente sans ligne « renvoi », « déménagée » ou « ✘ » à l'inventaire est un finding. Le
   déménagement vers `comptes-prestataires.tex` n'a-t-il rien perdu ni altéré (diff mot à mot des passages déplacés) ?
4. **Décisions de Guy.** Q2 (exemple de profil CSV sans nom de banque), Q3 (PayPal, Stripe, Wise comme libellés d'écran, une
   phrase l'admet), Q4 (procédure « si la réponse se perd » réduite à une règle), Q5 (conseil hebdomadaire retiré) : chacune
   est-elle appliquée, et nulle part contredite ? Aucun nom de banque ni de logiciel concurrent dans le texte du manuel. Les
   captures montrent des libellés d'écran qui nomment une banque (« comme UBS ») : c'est un fait de l'écran, à juger — finding
   sur le manuel, ou seulement à signaler comme issue de l'écran ?
5. **Données.** Les captures et les exemples ne montrent que des données inventées : aucun IBAN, montant, nom ou ligne de relevé
   qui pourrait être réel. Un IBAN d'exemple doit être un IBAN de démonstration notoire ou visiblement fictif.
6. **Manuel, PDF compris.** Compile une COPIE de `docs/manual` sous ton répertoire temporaire (`make user` dans la copie),
   aplatis le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), cherche les références indéfinies et les débordements,
   et vérifie que les deux chapitres et les renvois entre eux se lisent dans le PDF.
7. **Guide de rédaction.** `python3 -I scripts/langage-clair.py mesure|structure|glossaire <fichier> --lignes 1-9999` sur
   `import-bancaire.tex` ; voix active, impératif, concision, règle écrite une seule fois, ni version ni issue dans le corps,
   marqueurs uniques (99 marqueurs contre 99 lignes « garde » : recompte).
8. **Périmètre.** Aucun fichier de code, aucun PDF au diff ; rien de la 77-10b développé ; les captures sont-elles au bon
   dossier et appelées par le `.tex` ? Greppe sur le dépôt les étiquettes retirées ou renommées.
9. **Chiffres du Dev Agent Record** et de l'inventaire : recompte-les depuis la source.

## Interdits

- Aucune commande qui écrit dans le dépôt : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, de `sed -i`, de
  redirection vers un fichier du dépôt ; pas de `cargo`, `npm`, `docker` ; pas de `scripts/prepare-release.sh` ni d'autre
  script mutant. `make` seulement sur la copie. `scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`) est permis.
- Aucune écriture sur GitHub, aucun sous-agent, rien vers l'installation de production.

## Livrable

Un rapport écrit dans `/home/gcorbaz/devel/kesh-gate-logs/e77/77-10a/revue-P1.md` (seule écriture permise hors du répertoire
temporaire) : décompte **C / H / M / L** ; chaque finding avec sévérité, fichier, ligne, preuve citée et correctif proposé ;
puis la liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas. Un finding CRITICAL ou
HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté.
