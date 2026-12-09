-- Story tva8-1a (Epic TVA-8, gels de compte) — les deux BORNES DE GEL d'un compte.
--
-- `frozen_full_through` : aucune ligne du compte datée jusqu'à cette date ne se
-- crée, ne se modifie, ne se supprime ni ne se recode (gel complet).
-- `frozen_amounts_through` : jusqu'à cette date, montant, compte, date, création
-- et suppression sont figés ; les attributs restent modifiables (gel des
-- montants). Deux dates plutôt qu'une date et un niveau : on gèle les montants
-- jusqu'au dernier relevé et tout jusqu'à la clôture précédente. NULL = aucun
-- gel. Les bornes ne s'écrivent que par `accounts::freeze` et
-- `accounts::unfreeze` ; le refus des écritures vient avec la story tva8-1b.
--
-- (a) NON BREAKING au sens de P1 (`CLAUDE.md` § Migration breaking policy) :
--     deux colonnes nullables, sans défaut, ajoutées (P3 : aucune opération de
--     la liste) ; un binaire antérieur liste ses colonnes et ignore les neuves,
--     et `check_schema_compat` n'exige d'une sauvegarde que les colonnes NOT
--     NULL sans défaut : une sauvegarde antérieure s'importe, aucun compte gelé.
--     `kesh_version_min_required` reste inchangé.
-- (b) P7 : DDL seul, aucune ligne écrite — rien à trier (ni registre de rejeu
--     ni exemption).
-- (c) LE SQL QUI DÉFAIT CETTE MIGRATION (P1) — perd les gels posés :
--       ALTER TABLE accounts DROP COLUMN frozen_full_through, DROP COLUMN frozen_amounts_through;
--       DELETE FROM _sqlx_migrations WHERE version = 20261210000001;
--     Le retour ordinaire reste la sauvegarde d'avant la mise à jour.
--
-- Une seule instruction ALTER TABLE : atomique sous MariaDB (le DDL n'étant pas
-- transactionnel, deux instructions laisseraient la première posée sur un
-- échec de la seconde).
ALTER TABLE accounts
    ADD COLUMN frozen_full_through DATE NULL
        COMMENT 'Gel complet du compte jusqu''à cette date (incluse), NULL = aucun',
    ADD COLUMN frozen_amounts_through DATE NULL
        COMMENT 'Gel des montants du compte jusqu''à cette date (incluse), NULL = aucun';
