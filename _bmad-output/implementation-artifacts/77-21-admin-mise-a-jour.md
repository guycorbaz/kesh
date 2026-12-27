# Story 77-21 : chapitre « Mise à jour de Kesh » en langage clair (#1507)

Status: in-progress

*Ouverte le 2026-12-27, branche `docs/77-21-mise-a-jour`, partie de `007283108`. Suspendue le jour même : lecture faite, aucune ligne du
chapitre réécrite, aucun contrôle joué. Marqueurs réservés : R2550 à R2699.*

## Où reprendre

1. **Bornes** : quinze dernières versions = 0.20.0 à 0.29.0 ; fenêtre de six mois au 2026-12-27 = v0.3.1 (2026-06-27) à v0.29.0. Le chapitre actuel commence à la 0.13.0 : rien n'y dit la montée depuis 0.3.1 à 0.11.x. À établir au `CHANGELOG.md`, aux migrations de chaque tag et à `crates/kesh-db/src/version.rs` (non lus).
2. **Étiquettes citées par d'autres chapitres, à garder** : `sec:maj-` 0-17-0, 0-17-4, 0-17-5, 0-17-6, 0-19-0, 0-20-0, 0-23-0, 0-27-0, 0-29-0 ; `sec:mise-a-jour`, `sec:lire-numero-version`, `sec:versions-prises-en-charge`, `sec:reparation-installation`, `sec:mariadb-mdp`, `sec:revenir-version-precedente`.
3. **Piste, non arrêtée** : sections entières de la 0.20.0 à la 0.29.0 ; plus anciennes réduites aux gestes encore utiles (compose, `.env` et mots de passe MariaDB de la 0.13.0, sens des débits et colonne Devise des profils CSV, jetons de session, comptes désignés), chaque retrait à l'inventaire. Lever l'ambiguïté « appliquez d'abord les sections suivantes » : ce sont leurs gestes, non des installations successives (à vérifier au code).
4. **Contrôles** : `structure` refuse `\subsubsection` et `\paragraph`, que portent les sections « Passer à la » (160 erreurs, 364 phrases trop longues, 39 paragraphes trop longs avant réécriture). Dans `textes_coherents.rs`, G25 compte exactement les lignes « <projet> » (4) et « nom de projet » (3) du manuel : ajuster si le chapitre en perd. Message de `pre_upgrade_backup.rs:400` : il cite la section « La sauvegarde avant mise à jour ».
5. **Conflit attendu** avec les trois branches en cours : juste avant `\subsubsection{Passer à la 0.29.0}` ; toucher le moins possible à la 0.29.0 et à la 0.28.0. Restent aussi l'inventaire, la preuve version par version, la note « Déjà réécrits » (`a-propos-de-ce-manuel.tex`), le passage groupé des tests.
