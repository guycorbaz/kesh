# Guide de démarrage — Kesh comptabilité

Ce guide accompagne le premier usage de Kesh pour un indépendant suisse, une PME ou une association. Il complète le manuel d'administration, qui se concentre sur l'installation et la configuration technique.

## 1. Vue d'ensemble

Kesh est un logiciel de comptabilité en partie double pour la Suisse. Il gère :

- **la QR-facture** (spécification SIX 2.2) — factures en PDF avec leur QR code ;
- **les fichiers de paiement** pain.001.001.09 (ISO 20022, variante Swiss Payment Standards) ;
- **l'import des relevés bancaires** — CAMT.053 ou CSV (UTF-8 ou ISO-8859-1/windows-1252) ;
- **un journal d'audit** des actions qui modifient vos données.

L'application est multilingue **FR / DE / IT / EN** et s'héberge chez vous (sur un NAS Synology, par exemple). Ce que Kesh fait et ce qui reste à votre charge en matière de normes : voir la fiche technique et le chapitre « Conformité légale suisse » du manuel d'administration.

## 2. Premier accès

Au premier démarrage de Kesh, l'écran `/setup` affiche un formulaire de création du compte administrateur. Choisissez un nom d'utilisateur et un mot de passe robuste (au moins la longueur réglée, 12 par défaut). Une fois validé, vous êtes connecté automatiquement.

Si vous oubliez votre mot de passe, le manuel d'administration explique la procédure de secours par la variable d'environnement `KESH_ADMIN_PASSWORD` (section « Remettre le mot de passe de l'administrateur par `.env` »).

## 3. Configurer votre organisation (onboarding)

Après la connexion, l'onboarding vous guide, dans cet ordre :

1. **Langue des documents** (français, allemand, italien, anglais) — celle des factures, de leur PDF et de leur e-mail d'envoi, de leurs rappels et des conditions de paiement ; la langue de l'interface est celle de l'installation (`KESH_LANG`) ; le PDF d'un avoir et le courrier de réinitialisation suivent cette dernière.
2. **Mode d'utilisation** — *Guidé* ou *Expert*.
3. **Chemin** — explorer Kesh avec des données de démonstration, ou le configurer pour la production. Les étapes suivantes sont celles du chemin production.
4. **Type d'organisation** (indépendant, association, PME) — il détermine le plan comptable que Kesh met en place.
5. **Langue comptable** — langue des libellés du plan comptable, indépendante de celle de l'interface. C'est à cette étape que Kesh met en place le plan comptable de votre type d'organisation.
6. **Coordonnées de l'organisation** (raison sociale ou prénom et nom, adresse, numéro IDE facultatif).
7. **Premier exercice et compte bancaire principal** — en tête de la dernière page, les dates de début et de fin du premier exercice (proposées : du 1er janvier de l'année en cours à la veille du même jour un an plus tard, modifiables, sans borne de durée) ; puis nom de la banque et IBAN, QR-IBAN facultatif ; le compte bancaire peut être passé (« Configurer plus tard »).

À la finalisation, qui suit la dernière étape, Kesh crée votre premier exercice comptable aux dates choisies, nommé « Exercice AAAA » (ou « Exercice AAAA/AAAA » s'il chevauche deux années). **Ses dates ne se modifient plus ensuite** ; vous le renommez ou créez les exercices suivants depuis **Administration → Exercices comptables**.

À tout moment, vous pouvez quitter l'onboarding et y revenir.

## 3 bis. Lier ses comptes bancaires au plan comptable

**Pourquoi ?**

Pour que la **réconciliation** puisse créer les écritures vers le bon compte comptable, et pour que la **page d'accueil affiche les soldes courants** de vos comptes, chaque compte bancaire doit être lié à un compte du plan comptable (classe 1 typique : Actif).

**Comment ?**

1. Naviguer vers **Administration → Comptes bancaires** (depuis la sidebar).
2. Cliquer sur le bouton « Lier » (ou « Modifier » pour l'édition complète) à droite du compte concerné.
3. Choisir le compte comptable dans le menu déroulant. Typiquement :
   - `1000 Caisse` pour la petite caisse.
   - `1020 Banque` pour un compte courant.
4. Valider.

**Cas multi-comptes courants** (ex. deux banques A et B) :

Si vous avez plusieurs comptes courants distincts, **NE PAS** lier les deux au compte parent `1020 Banque`. Sinon les deux cartes de la page d'accueil afficheraient le même solde, celui des deux comptes ensemble, donc faux pour chacun. Le solde d'un compte bancaire est celui du compte comptable lié seul : les sous-comptes ne sont pas comptés.

À la place :

1. Créer des **sous-comptes auxiliaires** via Administration → Plan comptable :
   - `1020.001 Banque A CHF` (parent : `1020`).
   - `1020.002 Banque B CHF` (parent : `1020`).
2. Lier chaque compte bancaire à son sous-compte respectif.

Le solde affiché en page d'accueil sera alors correct pour chaque compte bancaire séparément.

**À savoir** — le solde affiché inclut toutes les écritures de tous les exercices (« solde depuis création »), non celles du seul exercice courant.

## 4. Saisir des écritures

Menu **Mensuel → Écritures**. Saisie en partie double. L'écriture ne se valide que si le total des débits égale celui des crédits.

## 5. Importer des relevés bancaires

Menu **Quotidien → Importer des relevés**. Glisser-déposer un fichier CAMT.053 ou CSV. Profils CSV réutilisables : **Administration → Profils bancaires**.

## 6. Réconcilier les transactions importées

Menu **Mensuel → Réconciliation**. Modes principaux :

- **Proposition automatique**, avec score de similarité : Kesh propose, vous acceptez ; rien n'est passé sans votre accord.
- **Manuelle** par sélection.
- **Éclatement** d'une transaction agrégée en plusieurs écritures.

Pour que Kesh propose la même imputation à chaque loyer ou salaire : créer des **règles d'affectation** via **Administration → Règles d'affectation**.

## 7. Facturer

Menu **Quotidien → Factures**. Génération du PDF avec QR-facture (spécification SIX 2.2).

## 8. Rapports

Menu **Mensuel → Rapports** : balance, résultat, bilan.

## 9. Export

Menu **Administration → Export global** : ZIP des données comptables, journal d'audit compris, sans les pièces justificatives ni les PDF des factures émises. Cette entrée est réservée au Comptable et à l'Administrateur. L'export est une copie lisible dans un autre logiciel ; il ne remplace pas la conservation légale de vos livres, qui reste à votre charge.
