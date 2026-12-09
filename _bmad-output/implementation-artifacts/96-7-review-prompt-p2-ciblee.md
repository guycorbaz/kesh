# Prompt — revue de code P2 ciblée de la story 96-7 (une lentille, le seul commit de remédiation)

Passe **ciblée**, **Sonnet**, contexte frais, en français, une seule lentille : **les corrections de la revue P1 (0/0/0/5) de la story 96-7** (#1982, P1, sécurité : l'export de souveraineté est réservé au Comptable et à l'Administrateur, refusé à toute clé d'API).

## À lire

Worktree `kesh-96-7`, branche `story/96-7-export-droits`. **Seul le dernier commit** : `git show HEAD` (ne relis pas le reste). Fiche `96-7-export-droits.md` (Change Log, entrée « Revue de code P1 »). Règles : `CLAUDE.md`.

## Axes, chacun à déclarer exercé ou non exercé

1. L1 : `exports-de-souverainete.tex` dit « L'export se télécharge dans l'interface web » ; aucune autre phrase du chapitre ne dit le contraire.
2. L2 : la sauvegarde complète n'est plus proposée comme remplacement d'un script à clé (notes de version de la fiche, `docs/api-external.md` encadré ⚠️) ; « la liste des documents fournisseurs importés » ; `grep -nF "sauvegarde complète"` sur ces deux sites.
3. L3 : le test d'inventaire `seuls_deux_fichiers_lisent_le_journal_en_production` (`exports_global_e2e.rs`) : les commentaires sont retirés **avant** la recherche de `#[cfg(test)]` ; l'assertion de l'appelant unique de `build_global_export` est juste (la liste attendue est `routes/exports.rs`) ; le test peut-il encore rougir (une copie du détecteur contre un fichier fictif d'un lecteur du journal) ? Les angles morts écrits dans la fiche sont-ils vrais ?
4. L4 : les deux commentaires corrigés (`routes/exports.rs`, `exports_global_e2e.rs`) disent vrai ; `grep -nF "Consultation 200"` sur tout le dépôt.
5. L5 : § 10 de `docs/api-external.md` (ligne `API_KEY_OPERATION_FORBIDDEN`).
6. **Manuel** (`docs/manual/fr/`, `.tex` seulement, aucun PDF commité ; les PDF publiés se lisent aplatis, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code : la phrase neuve de `administration/premier-demarrage.tex` (« Un changement de rôle prend effet au renouvellement de la session… 15 minutes par défaut… `KESH_JWT_EXPIRY_MINUTES`, de 1 à 1440 ; une clé API suit le rôle de son créateur dès la requête suivante ») : vraie au code (`crates/kesh-api/src/config.rs`, `middleware/auth.rs`, `routes/auth.rs` renouvellement, `auth/api_key.rs`) ? Phrases de 25 mots au plus.
7. Le commit ne touche que ce qui est dit (pas de dérive).

## Interdits

Lecture seule ; seul fichier écrit : `kesh-gate-logs/s96-7/revue-P2.md`. Aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `mariadb`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris ; aucune redirection hors de ce rapport. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Sévérités et réponse

CRITICAL, HIGH, MEDIUM, LOW ; un cas rare sans effet sur les comptes ni les données est au plus LOW. Réponse en moins de 20 lignes : décompte C/H/M/L, findings avec preuve et correctif, **axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
