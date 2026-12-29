#!/usr/bin/env bash
# recette-montee.test.sh — éprouve `scripts/recette-montee.sh` avec `docker`, `curl`,
# `mutool` et un binaire FACTICES, sur un mini-dépôt sous `mktemp -d` (Story 33-10, AC-5,
# AC-7 ; Story 49-1d, scénarios S1 à S14).
#
# L'environnement du script étant fermé, les factices ne reçoivent rien de lui : ils
# lisent leur réglage (`conf`) et écrivent leurs journaux dans leur propre dossier.
#
# Lancé par `crates/kesh-db/tests/recette_montee_script.rs` (gate et CI) ; lançable seul.
#
# Usage : recette-montee.test.sh [1|2|3]. Sans argument, tout est joué. Les trois parties
# (#2152) tiennent chacune dans l'enveloppe de 600 s du test Rust et se lancent ensemble :
# chaque copie a son dossier et réserve ses ports.

set -euo pipefail

PARTIE=${1:-toutes}
case "$PARTIE" in toutes | 1 | 2 | 3) ;; *) echo "recette-montee.test.sh : partie inconnue : $PARTIE (1, 2 ou 3)" >&2; exit 2 ;; esac
# Vrai si la partie $1 se joue. Un numéro que personne ne lancerait arrête le test.
partie() {
  case "$1" in 1 | 2 | 3) ;; *) echo "recette-montee.test.sh : bloc d'une partie inconnue : $1" >&2; exit 2 ;; esac
  [ "$PARTIE" = toutes ] || [ "$PARTIE" = "$1" ]
}

SCRIPTS_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SCRIPT_SRC="$SCRIPTS_DIR/recette-montee.sh"
FIXTURES_SRC="$SCRIPTS_DIR/fixtures/recette"
COMPOSE="$SCRIPTS_DIR/../docker-compose.dev.yml"

# Sous /tmp : la racine jetable doit y être.
WORK=$(mktemp -d /tmp/recette-montee-test.XXXXXX)

ECHECS=0
# Un arrêt avant le résumé (une commande en échec sous `set -e`) est compté comme UN échec,
# avec la dernière ligne de la sortie du script éprouvé : le test n'est jamais muet (#1547).
RESUME_ECRIT=0
fin_du_test() {
  local rc=$?
  trap - EXIT
  if [ "$RESUME_ECRIT" != 1 ]; then
    ECHECS=$((ECHECS + 1))
    echo "    ✗ arrêt avant le résumé (code $rc), dernière ligne de la sortie : $(tail -1 "${FX:-/dev/null}/sortie" 2>/dev/null || true)"
    echo "❌ $ECHECS assertion(s) en échec"
    rc=1
  fi
  rm -rf "$WORK"
  exit "$rc"
}
trap fin_du_test EXIT
fail() { echo "    ✗ $*"; ECHECS=$((ECHECS + 1)); }
ok()   { echo "    ✓ $*"; }

# --- Le mini-dépôt et ce qui l'entoure --------------------------------------------
DEPOT="$WORK/depot"
mkdir -p "$DEPOT/scripts/fixtures/recette" "$DEPOT/target/debug" "$DEPOT/frontend/build" \
  "$WORK/kesh-gate-logs" "$WORK/dehors" "$WORK/fx" "$WORK/jetable"
cp "$SCRIPT_SRC" "$DEPOT/scripts/recette-montee.sh"
cp "$FIXTURES_SRC"/*.xml "$DEPOT/scripts/fixtures/recette/"
echo ':' > "$WORK/dehors/binaire"
echo ':' > "$WORK/dehors/apres.sh"
echo 'true' > "$WORK/kesh-gate-logs/verifs.sh"
ln -s "$WORK/dehors/binaire" "$DEPOT/target/debug/lien"
FX="$WORK/fx"

# Ce que partagent les factices (Story 49-1d) : le corps d'un PDF factice, qui porte le chemin et
# le numéro de sa pièce — le `curl` factice le sert, le `docker` factice en rend l'empreinte comme
# `pdf_sha256`, le `mutool` factice en tire texte et trame.
cat > "$FX/commun.sh" <<'FACTICE'
corps_pdf() { printf '%%PDF-1.7 factice %s numero %s\n' "$1" "$2"; }
# Le binaire factice en cours est-il celui de l'import (dossier des documents neuf) ?
binaire_import() { [ -f "$FX/up-binaire" ] && case "$(tail -1 "$FX/binaire-docs.log" 2>/dev/null)" in */documents-import) true ;; *) false ;; esac; }
FACTICE

# Le docker factice : journal, état de la base dans `$FX/migre`.
cat > "$FX/docker" <<'FACTICE'
#!/usr/bin/env bash
FX="$(dirname "$0")"
. "$FX/conf"
. "$FX/commun.sh"
printf 'ARGV %s\n' "$*" >> "$FX/docker.log"
# Le témoin de la relance : l'environnement que reçoit réellement `docker`.
env >> "$FX/docker-env.txt"
tout=" $* "
migre=$(cat "$FX/migre" 2>/dev/null || echo non)
case "${1:-}" in
  ps) cat "$FX/ps.txt" 2>/dev/null; exit 0 ;;
  context)
    [ "${CONTEXTE_ECHEC:-non}" != oui ] || exit 1
    echo "${CONTEXTE_HOTE:-unix:///var/run/docker.sock}"; exit 0 ;;
  image) [ "${IMAGE_ABSENTE:-non}" != oui ] || exit 1; exit 0 ;;
  pull) [ "${PULL_ECHEC:-non}" != oui ] || exit 1; exit 0 ;;
  inspect)
    if [ "${INSPECT_AUTRE:-non}" = oui ]; then echo un-autre-jeton; else cat "$FX/jeton"; fi
    exit 0 ;;
  # La copie du dossier des documents de l'image : un fichier par facture figée, nommé comme
  # `pdf_storage_path` le rend ci-dessous.
  cp)
    for n in 1 5 7 8; do printf 'piece %s\n' "$n" > "$3/$(printf '%064d' "$n").pdf"; done
    exit 0 ;;
  stop)
    echo "stop $2" >> "$FX/ordre.log"
    case "$2" in *-image-*) [ "${IMAGE_SOURDE:-non}" = oui ] || rm -f "$FX/up-image" ;; esac
    exit 0 ;;
  run)
    for a in "$@"; do case "$a" in kesh.recette=*) printf '%s\n' "${a#kesh.recette=}" > "$FX/jeton" ;; esac; done
    case "$tout" in
      *" mariadb:10.11 "*) echo idfactice; exit 0 ;;
    esac
    if [ "$migre" = oui ] && [ "${IMAGE_DEMARRE_SUR_MIGRE:-non}" != oui ]; then
      echo "${MESSAGE_REFUS:-Error: migration 20261013000001 was previously applied but is missing in the resolved migrations}"
      exit "${CODE_REFUS:-1}"
    fi
    # Comme le vrai client attaché : il relaie SIGTERM au conteneur au lieu de sortir, et
    # `kesh-api`, PID 1 sans gestionnaire, l'ignore (revue P2, M1). Seul SIGKILL l'arrête.
    trap '' TERM
    echo $$ > "$FX/up-image"
    echo $$ > "$FX/pid-run-image"
    # L1 de la revue P2 : le client ne doit pas tenir la sortie d'origine du script.
    [ ! -e "/proc/$$/fd/3" ] || echo "run $$" >> "$FX/fd3"
    while [ -f "$FX/up-image" ]; do sleep 0.05; done
    exit 0 ;;
  exec)
    case "$tout" in
      *mariadb-dump*) echo "-- dump factice"; exit 0 ;;
    esac
    sql=""; prec=""
    for a in "$@"; do [ "$prec" = "-e" ] && [ "${a#MYSQL_PWD}" = "$a" ] && sql=$a; prec=$a; done
    # Sans `-e` : la restauration du dump (phase 4), qui ramène la base d'avant.
    if [ -z "$sql" ]; then cat >/dev/null; echo non > "$FX/migre"; : > "$FX/restaure"; exit 0; fi
    # La seconde base, celle de la phase 5, n'a pas d'état distinct ici.
    case "$sql" in
      "SELECT 1") echo 1 ;;
      "SELECT COUNT(*) FROM _sqlx_migrations")
        if [ "$migre" = oui ]; then echo $((88 + ${N_REEL:-1})); else echo 88; fi ;;
      "SELECT COUNT(*) FROM bank_transactions")
        if [ -f "$FX/releve-saisi" ]; then echo 3; else echo 2; fi ;;
      *"FROM bank_transactions WHERE amount > 0"*) echo 3 ;;
      "SELECT COUNT(*) FROM invoice_settlements") echo 3 ;;
      *"FROM invoice_settlements WHERE journal_entry_line_id IS NOT NULL"*) echo 2 ;;
      "SELECT COUNT(*) FROM vat_returns WHERE status = 'filed'") echo "${NB_DECOMPTES:-1}" ;;
      "SELECT COUNT(*) FROM vat_return_settlement_cancellations") echo "${NB_ANNULATIONS_TVA:-1}" ;;
      "SELECT MIN(id) FROM journal_entries") echo "${ECRITURE_PIECE:-1}" ;;
      "SELECT COUNT(*) FROM journal_entry_documents WHERE journal_entry_id IS NOT NULL") echo "${NB_PIECES:-1}" ;;
      "SELECT COUNT(*) FROM credit_notes") echo "${NB_AVOIRS:-1}" ;;
      # Revue P1 (B3) : « un seul principal » et « lié au 1020 » se règlent séparément.
      *"FROM bank_accounts WHERE is_primary"*"journal_account_id ="*) echo "${LIEN_1020:-1}" ;;
      *"FROM bank_accounts WHERE is_primary"*) echo "${PRINCIPAL:-1}" ;;
      *"default_rounding_account_id IS NOT NULL"*)
        if [ "${ARRONDI_COMPTE:-oui}" = null ]; then echo 0; else echo 1; fi ;;
      *"SUM(total_amount) FROM invoices"*) echo 20.00 ;;
      *"FROM fiscal_years WHERE start_date"*) echo 1 ;;
      *"CONCAT(id,':',status)"*"FROM supplier_invoices"*)
        echo "${STATUTS_FOURNISSEUR:-1:open,2:paid,3:cancelled,4:draft}" ;;
      *"GROUP_CONCAT(status"*"FROM invoices"*)
        echo "${STATUTS_CLIENTS:-validated,validated,draft,validated,validated,validated,cancelled,validated}" ;;
      *"GROUP_CONCAT(id ORDER BY id) FROM invoices WHERE pdf_sha256 IS NOT NULL"*) echo "1,5,7,8" ;;
      *"COUNT(DISTINCT vat_rate)"*) echo "3:3:1" ;;
      *"rounding_amount <> 0"*) echo 1 ;;
      *"invoice_id = 1 AND CHAR_LENGTH(description) > 44") echo 1 ;;
      "SELECT COUNT(*) FROM invoice_lines WHERE invoice_id <> "*) echo 7 ;;
      "SELECT (SELECT COUNT(*) FROM invoice_lines"*) echo 0 ;;
      *"SELECT pdf_storage_path FROM invoices WHERE id = "*) printf '%064d.pdf\n' "${sql##* }" ;;
      *"SELECT pdf_sha256 FROM invoices WHERE id = "*)
        # Le corps tel que le `curl` factice l'écrit : sans saut de ligne final. Revue P1 (B3) : avec
        # PDF_FIGE_ALTERE, l'empreinte suit le corps altéré (seuls les octets diffèrent de la phase 1) ;
        # avec PDF_SHA_ALTERE, l'empreinte en base diffère (seule la comparaison au SHA-256 rougit).
        n=${sql##* }; c=$(corps_pdf "/api/v1/invoices/$n/pdf" "FAC-$n")
        if [ "$migre" = oui ] && [ "$n" = 1 ] && ! binaire_import; then
          [ "${PDF_FIGE_ALTERE:-non}" != oui ] || c="$c altéré"
          [ "${PDF_SHA_ALTERE:-non}" != oui ] || c="$c autre empreinte"
        fi
        # Revue P2 (E-P2-4) : après le regel de F8, une empreinte en base qui n'est pas celle du PDF servi.
        if [ "$n" = 8 ] && [ -f "$FX/regel-fait" ] && [ "${REGEL_SHA_ALTERE:-non}" = oui ]; then c="$c autre empreinte"; fi
        printf '%s' "$c" | sha256sum | cut -d' ' -f1 ;;
      "SET SESSION group_concat_max_len"*) printf '%s\n' '`id`,`x`' ;;
      *"FROM _sqlx_migrations"*) echo "migrations-$migre" ;;
      # Epic 104 (#397) : l'existence d'une table de l'empreinte. TABLE_ABSENTE_AVANT : absente de la base
      # d'avant (et du retour), née de la montée ; TABLE_TOUJOURS_ABSENTE : jamais créée ;
      # TABLE_DISPARUE : présente avant, absente après la montée.
      *"FROM information_schema.TABLES WHERE"*)
        t=${sql##*TABLE_NAME = \'}; t=${t%\'}
        if [ "${TABLE_TOUJOURS_ABSENTE:-}" = "$t" ]; then echo 0
        elif [ "$migre" != oui ] && [ "${TABLE_ABSENTE_AVANT:-}" = "$t" ]; then echo 0
        elif [ "$migre" = oui ] && [ "${TABLE_DISPARUE:-}" = "$t" ]; then echo 0
        else echo 1; fi ;;
      "SELECT * FROM "*)
        t=${sql#SELECT \* FROM }; t=${t%% *}
        # Revue P2 (B-P2-1) : une table vide, avant comme après — cohérent avec sa projection, vide aussi.
        # ECART_RETOUR : une valeur qui diffère sur la base restaurée de la phase 4 (E-P2-2) ; ECART_IMPORT : une
        # valeur d'avant changée sous le seul binaire de l'import (phase 5, E-P2-1).
        if [ "${TABLE_VIDE:-}" = "$t" ]; then :
        elif [ "$migre" != oui ] && [ -f "$FX/restaure" ] && [ "${ECART_RETOUR:-}" = "$t" ]; then echo "$t modifiée au retour"
        elif [ "$migre" = oui ] && binaire_import && [ "${ECART_IMPORT:-}" = "$t" ]; then echo "$t ancienne modifiée à l'import"
        elif [ "$migre" = oui ] && [ "${ECART_ANCIEN:-}" = "$t" ]; then echo "$t ancienne modifiée"
        elif [ "$migre" = oui ] && [ "${ECART:-}" = "$t" ]; then echo "$t modifiée"; else echo "$t"; fi ;;
      # La projection de D2 : les colonnes d'avant seules — une colonne ajoutée n'y paraît pas.
      'SELECT `id`,`x` FROM '*)
        t=${sql#SELECT \`id\`,\`x\` FROM }; t=${t%% *}
        if [ "${TABLE_VIDE:-}" = "$t" ]; then :
        elif [ "$migre" = oui ] && binaire_import && [ "${ECART_IMPORT:-}" = "$t" ]; then echo "$t ancienne modifiée à l'import"
        elif [ "$migre" = oui ] && [ "${ECART_ANCIEN:-}" = "$t" ]; then echo "$t ancienne modifiée"; else echo "$t"; fi ;;
      *) echo factice ;;
    esac
    exit 0 ;;
esac
echo "docker factice : sous-commande imprévue : $*" >&2
exit 97
FACTICE

# Le curl factice : répond selon le chemin ; `/health` seulement si un serveur vit.
cat > "$FX/curl" <<'FACTICE'
#!/usr/bin/env bash
FX="$(dirname "$0")"
. "$FX/conf"
. "$FX/commun.sh"
printf 'ARGV %s\n' "$*" >> "$FX/curl.log"
url="" sortie="" ecrit="" vers_fichier=0 fail=0 stdin=0 methode=GET
prec=""
for a in "$@"; do
  case "$prec" in
    -o) sortie=$a ;;
    -w) ecrit=$a ;;
    -X) methode=$a ;;
  esac
  case "$a" in
    http://*) url=$a ;;
    -f) fail=1 ;;
    @-) stdin=1 ;;
  esac
  prec=$a
done
[ "$stdin" = 0 ] || cat >/dev/null
chemin=${url#http://*/}
chemin=${chemin%%\?*}
migre=$(cat "$FX/migre" 2>/dev/null || echo non)
reponse='{"id":1,"version":1,"status":"x","remainingAmount":"1.00"}'
code=200
# Story 49-1d : les pièces, leurs PDF, l'avoir, le groupe. Story 83-6 (AC-5, 2026-12-08) : l'ancien
# rapport par taux (`/reports/vat`) n'est plus servi ni sondé ; la sonde du décompte
# (`/vat-periods/{année}`) l'est, après la montée.
case "$methode /$chemin" in
  "POST /api/v1/invoices")
    n=$(( $(cat "$FX/compteur-factures" 2>/dev/null || echo 0) + 1 )); echo "$n" > "$FX/compteur-factures"
    reponse="{\"id\":$n,\"version\":1}" ;;
  "GET /api/v1/invoices/"[0-9]*/pdf | "GET /api/v1/credit-notes/"[0-9]*/pdf)
    # Qui sert : l'image précédente ou le binaire neuf (S6 ne compte que ceux de l'image).
    if [ -f "$FX/up-binaire" ]; then qui=binaire; else qui=image; fi
    echo "GET $qui /$chemin" >> "$FX/ordre.log"
    n=${chemin%/pdf}; n=${n##*/}
    case "$chemin" in */credit-notes/*) num=AV-$n ;; *) num=FAC-$n ;; esac
    reponse=$(corps_pdf "/$chemin" "$num")
    if [ "${PDF_PAS_PDF:-non}" = oui ]; then reponse='{"error":{"code":"PAS_UN_PDF"}}'
    # Revue P3 : après le regel, F8 sert un 200 qui n'est pas un PDF (S8d).
    elif [ "${REGEL_PAS_PDF:-non}" = oui ] && [ "$num" = FAC-8 ] && [ -f "$FX/regel-fait" ]; then reponse='{"error":{"code":"PAS_UN_PDF"}}'
    elif [ "$n" = 8 ] && [ "$num" = FAC-8 ] && [ -f "$FX/up-binaire" ] && ! binaire_import && [ ! -f "$FX/regel-fait" ]; then
      code=410; reponse="{\"error\":{\"code\":\"${CODE_410:-INVOICE_PDF_GONE}\"}}"
    elif [ "${PAIRES_EN_MOINS:-0}" = 1 ] && [ "$num" = AV-1 ] && [ -f "$FX/up-binaire" ]; then
      code=500; reponse='{"error":{"code":"INTERNAL_ERROR"}}'
    elif [ "${PDF_FIGE_ALTERE:-non}" = oui ] && [ -f "$FX/up-binaire" ] && ! binaire_import && [ "$num" = FAC-1 ]; then
      reponse="$reponse altéré"
    elif [ "${PDF_IMPORT_ALTERE:-non}" = oui ] && binaire_import && [ "$num" = FAC-5 ]; then
      reponse="$reponse altéré"
    fi ;;
  "POST /api/v1/invoices/"[0-9]*/pdf/refreeze)
    if [ "${REGEL_ECHEC:-non}" = oui ]; then code=409; reponse='{"error":{"code":"INVOICE_PDF_PRESENT"}}'
    else : > "$FX/regel-fait"; reponse='{"id":8,"version":2}'; fi ;;
  "GET /api/v1/invoices/"[0-9]*)
    n=${chemin##*/}
    # Une clé à valeur nulle (`paidAt`) et un tableau vide (`vatBreakdown`), comme sur une vraie facture impayée.
    reponse="{\"id\":$n,\"version\":1,\"status\":\"x\",\"remainingAmount\":\"1.00\",\"totalTtc\":\"10.00\",\"invoiceNumber\":\"FAC-$n\",\"paidAt\":null,\"vatBreakdown\":[],\"lines\":[{\"description\":\"Conseil\",\"quantity\":\"1\"}]}"
    if [ "$migre" = oui ]; then
      [ "${ECART:-}" != api ] || reponse=$(printf '%s' "$reponse" | jq -c '.lines[0].lineType = "priced"')
      [ "${ECART_ANCIEN:-}" != api ] || reponse=$(printf '%s' "$reponse" | jq -c '.status = "y"')
      [ "${ECART_TYPE:-}" != api ] || reponse=$(printf '%s' "$reponse" | jq -c '.lines = "scalaire"')
      # Revue P1 (B1) : les autres garde-fous de la projection de `api`.
      [ "${ECART_LONGUEUR:-}" != api ] || reponse=$(printf '%s' "$reponse" | jq -c '.lines += [{"description":"Ajoutee"}]')
      [ "${ECART_CLE:-}" != api ] || reponse=$(printf '%s' "$reponse" | jq -c 'del(.paidAt)')
      [ "${ECART_VIDE:-}" != api ] || reponse=$(printf '%s' "$reponse" | jq -c '.vatBreakdown = null')
      # Revue P3 (E-P3-3) : une valeur d'avant de `api` changée sous le seul binaire de l'import.
      if [ "${ECART_IMPORT:-}" = api ] && binaire_import; then reponse=$(printf '%s' "$reponse" | jq -c '.status = "importé"'); fi
      # Revue P1 (B1) : un document de plus dans `api` (deux objets dans la même réponse) — porté ici
      # par la Story 83-6 (C-6-5), la réponse qui le portait (`/reports/vat`) n'existant plus.
      [ "${ECART_NB:-}" != api ] || reponse="$reponse$reponse"
    fi ;;
  "GET /api/v1/credit-notes/"[0-9]*)
    n=${chemin##*/}
    reponse="{\"id\":$n,\"creditNoteNumber\":\"AV-$n\",\"lines\":[{\"description\":\"Conseil\"}]}" ;;
  "POST /api/v1/bank-imports/manual") : > "$FX/releve-saisi"; reponse='{"id":2}' ;;
  "POST /api/v1/reconciliation/accept") reponse='{"accepted":[{"id":1}],"failed":[]}' ;;
  "GET /api/v1/vat-codes") reponse='[{"id":7,"code":"EXPORT"},{"id":8,"code":"TVA"}]' ;;
  "GET /api/v1/vat-returns/"[0-9]*/settlement) reponse='{"version":2,"state":"proposed","proposal":{"fingerprint":"f"}}' ;;
  "GET /api/v1/vat-periods/"[0-9]*)
    # Story 83-6 (AC-5) : la sonde du décompte. `SONDE_TVA` : 200 (défaut), 409, 500, html, autre409.
    annee=${chemin##*/}
    case "${SONDE_TVA:-200}" in
      200) reponse="{\"year\":$annee,\"periods\":[]}" ;;
      409) code=409; reponse='{"error":{"code":"VAT_FORM_UNAVAILABLE","reason":"YEAR_NOT_CONFIGURED"}}' ;;
      autre409) code=409; reponse='{"error":{"code":"CONFLICT"}}' ;;
      500) code=500; reponse='{"error":{"code":"INTERNAL_ERROR"}}' ;;
      html) reponse='<!doctype html><title>Kesh</title>' ;;
    esac ;;
esac
# Un refus de l'API sur un chemin choisi : `--fail-with-body` rend alors 22.
if [ -n "${API_ECHEC:-}" ]; then
  case "/$chemin" in
    *"$API_ECHEC"*) printf '{"error":{"code":"REFUS_FACTICE"}}'; exit 22 ;;
  esac
fi
# Une réponse sans identifiant, sur un chemin choisi.
if [ -n "${API_SANS_ID:-}" ]; then
  case "/$chemin" in *"$API_SANS_ID"*) printf '{}'; exit 0 ;; esac
fi
# Une erreur que le binaire écrit APRÈS le démarrage, pendant l'empreinte.
if [ "${ERREUR_TARDIVE:-non}" = oui ] && [ -f "$FX/up-binaire" ] && [ "/$chemin" = /api/v1/auth/login ]; then
  : > "$FX/erreur-tardive"
  sleep 0.3
fi
case "/$chemin" in
  /health)
    if { [ -f "$FX/up-image" ] || [ -f "$FX/up-binaire" ]; }; then reponse=ok
    else exit 7; fi ;;
  /api/v1/auth/login) reponse='{"accessToken":"jeton-factice"}' ;;
  /api/v1/accounts)
    reponse='[{"id":1,"number":"1000","accountType":"Asset","active":true,"postable":true},{"id":2,"number":"1100","accountType":"Asset","active":true,"postable":true},{"id":3,"number":"2000","accountType":"Liability","active":true,"postable":true},{"id":4,"number":"6000","accountType":"Expense","active":true,"postable":true},{"id":5,"number":"3000","accountType":"Revenue","active":true,"postable":true}]' ;;
  /api/v1/bank-accounts) reponse='[]' ;;
  /api/v1/bank-imports/preview) reponse='{"previewFingerprint":"f"}' ;;
  /api/v1/company/invoice-settings) reponse='{}' ;;
  /api/v1/admin/full-export) reponse='KESHBACKUP-FACTICE' ;;
esac
case "$*" in
  *"-X POST"*"/api/v1/bank-accounts"*) reponse='{"account":{"id":5},"openingEntry":null}' ;;
  *"-X POST"*"/api/v1/accounts"*) reponse='{"id":9}' ;;
esac
[ "/$chemin" != /api/v1/admin/full-import ] || code=${CODE_IMPORT:-200}
if [ -n "$sortie" ]; then printf '%s' "$reponse" > "$sortie"; else printf '%s' "$reponse"; fi
[ -z "$ecrit" ] || printf '%s' "$code"
# Comme `--fail-with-body` et `-f` : un statut d'erreur rend 22 (le corps reste écrit).
if [ "$code" -ge 400 ] && { [ "$fail" = 1 ] || [[ " $* " == *" --fail-with-body "* ]]; }; then exit 22; fi
exit 0
FACTICE

# Le mutool factice (Story 49-1d, D9) : consigne chaque appel ; le texte d'un PDF factice est son
# corps (qui porte le numéro de la pièce) ; sa trame aussi, sauf réglage.
cat > "$FX/mutool" <<'FACTICE'
#!/usr/bin/env bash
FX="$(dirname "$0")"
. "$FX/conf"
printf 'ARGV %s\n' "$*" >> "$FX/mutool.log"
fmt="" f="" page=""
prec=""
for a in "$@"; do
  [ "$prec" != -F ] || fmt=$a
  # Revue P3 (E-P3-1) : le numéro de page, qui suit le fichier.
  case "$prec" in *.pdf) page=$a ;; esac
  case "$a" in *.pdf) f=$a ;; esac
  prec=$a
done
case "${1:-}" in
  -v) echo "mutool version factice" >&2; exit 0 ;;
  # Revue P2 (E-P2-3) : PAGES_RENDU ne vaut que pour les rendus du binaire neuf (`apres-*`).
  info)
    [ -r "$f" ] || exit 1
    case "$f" in */apres-*) echo "Pages: ${PAGES_RENDU:-${PAGES:-1}}" ;; *) echo "Pages: ${PAGES:-1}" ;; esac
    exit 0 ;;
  draw)
    [ -r "$f" ] || exit 1
    # Revue P1 (B5) : une erreur signalée sur la sortie d'erreur, code 0 quand même.
    [ "${MUTOOL_ERREUR:-non}" != oui ] || echo "format error: factice, objet illisible" >&2
    # Revue P2 (E-P2-7) : l'avis attendu de la station, et un avertissement de réparation.
    echo "warning: ICC support is not available" >&2
    [ "${MUTOOL_AVERTISSEMENT:-non}" != oui ] || echo "warning: repairing PDF document" >&2
    case "$fmt" in
      txt)
        # Story 120-6b (S23c) : les mêmes mots dans un autre ordre, au seul rendu du binaire neuf.
        reordonne=non
        case "$f" in */apres-*) reordonne=${TEXTE_REORDONNE:-non} ;; esac
        if [ "${RENDU_VIDE:-non}" = oui ]; then echo "texte sans numero"
        elif [ "$reordonne" = oui ]; then { cat "$f"; echo; } | tr -s '[:space:]' '\n' | tac
        else cat "$f"; fi
        # Revue P2 (E-P2-3) : un texte rendu qui diffère, numéro gardé.
        case "$f" in */apres-*) [ "${TEXTE_ECART:-non}" != oui ] || printf '\nligne de plus\n' ;; esac ;;
      pnm)
        # Une trame vide, code 0 : deux empreintes de rien seraient égales (S6c).
        [ "${TRAME_VIDE:-non}" != oui ] || exit 0
        printf 'P6 trame page %s ' "$page"; cat "$f"
        # Une autre trame pour F4 rendue par le binaire neuf : le texte, lui, reste égal.
        if [ "${RENDU_ECART:-non}" = oui ] && /usr/bin/grep -q 'invoices/4/' "$f"; then
          case "$f" in */apres-*) echo "pixel different" ;; esac
        fi
        # Revue P3 (E-P3-1) : la seule page 2 de F4 diffère au rendu.
        if [ "${RENDU_ECART_P2:-non}" = oui ] && [ "$page" = 2 ] && /usr/bin/grep -q 'invoices/4/' "$f"; then
          case "$f" in */apres-*) echo "pixel different en page 2" ;; esac
        fi
        # Story 120-6b (S23a) : F4 diffère en tête de trame ; le bulletin (les 9 229 320 derniers
        # octets) est le même des deux côtés.
        if [ "${RENDU_ECART_HAUT:-non}" = oui ] && /usr/bin/grep -q 'invoices/4/' "$f"; then
          case "$f" in */apres-*) echo "pixel different en haut" ;; esac
          head -c 9229320 /dev/zero
        fi
        # S23d : F4 diffère par le seul premier octet du bulletin, suivi de zéros égaux : une
        # hauteur comparée trop petite, même d'un octet, ne le verrait pas.
        if [ "${RENDU_ECART_BULLETIN:-non}" = oui ] && /usr/bin/grep -q 'invoices/4/' "$f"; then
          case "$f" in */apres-*) printf 'X' ;; *) printf 'O' ;; esac
          head -c 9229319 /dev/zero
        fi ;;
      *) exit 2 ;;
    esac
    exit 0 ;;
esac
exit 2
FACTICE

# Le binaire factice : consigne ce qu'il reçoit, « migre », puis sert jusqu'au signal.
cat > "$DEPOT/target/debug/kesh-api" <<FACTICE
#!/usr/bin/env bash
FX="$FX"
. "\$FX/conf"
env > "\$FX/binaire-env.txt"
pwd > "\$FX/binaire-pwd.txt"
[ ! -e "/proc/\$\$/fd/3" ] || echo "binaire \$\$" >> "\$FX/fd3"
echo "\$KESH_ADMIN_BACKUP_DIR" > "\$FX/binaire-backup.txt"
# Story 49-1d (D6) : le dossier des documents de chaque lancement, dans l'ordre.
echo "\$KESH_DOCUMENTS_DIR" >> "\$FX/binaire-docs.log"
echo oui > "\$FX/migre"
# Comme le vrai binaire, sur toute base peuplée : l'avis du compte réinitialisé, au niveau ERROR.
echo "2026-01-01T00:00:00Z ERROR kesh_api::auth::bootstrap: Recovery effectué"
[ "\${ERREUR_JOURNAL:-non}" != oui ] || echo "2026-01-01T00:00:00Z ERROR kesh_api: autre chose"
# H1 de la revue P1 : une erreur en tête d'un journal bien plus long que le tampon d'un tube
# (64 Kio) : ce qui écrit encore y bloque forcément, et prend donc SIGPIPE à coup sûr.
if [ "\${JOURNAL_LONG:-non}" = oui ]; then
  echo "2026-01-01T00:00:00Z ERROR kesh_api: en tête d'un long journal"
  for _ in \$(seq 1 8000); do echo "2026-01-01T00:00:00Z  INFO kesh_api: remplissage du journal, ligne sans intérêt"; done
fi
case "\$DATABASE_URL" in
  *":\${PORT_IMPORT:-0}/"*) [ "\${ERREUR_IMPORT:-non}" != oui ] || echo "2026-01-01T00:00:00Z ERROR kesh_api: pendant l'import" ;;
esac
if [ "\${PRE_UPGRADE:-oui}" = oui ] && [ "\${N_REEL:-1}" -gt 0 ]; then
  mkdir -p "\$KESH_ADMIN_BACKUP_DIR/pre-upgrade"
  echo factice > "\$KESH_ADMIN_BACKUP_DIR/pre-upgrade/x.keshbackup"
fi
echo \$\$ > "\$FX/up-binaire"
trap 'rm -f "\$FX/up-binaire"; exit 0' TERM
while :; do
  if [ -f "\$FX/erreur-tardive" ]; then
    rm -f "\$FX/erreur-tardive"
    echo "2026-01-01T00:00:00Z ERROR kesh_api: pendant une requête de l'empreinte"
  fi
  sleep 0.05
done
FACTICE
chmod +x "$FX/docker" "$FX/curl" "$FX/mutool" "$DEPOT/target/debug/kesh-api"

# Deux ports libres, trouvés au moment du test, sous la plage éphémère du système : les
# connexions à la base des autres tests y prendraient sinon le port entre deux contrôles.
#
# Chaque port est RÉSERVÉ (Story 101-8, #1499) par un verrou `flock` exclusif non bloquant, pris
# dans le shell principal : deux copies du test lancées ensemble (campagne de mutations, lancement
# hors verrou) ne prennent jamais le même port. D'où l'appel DIRECT (jamais `$(port_libre …)` : le
# descripteur ouvert dans une substitution se fermerait avec le sous-shell, et le verrou avec lui) ;
# le résultat est dans `PORT_RESERVE`. Les descripteurs restent ouverts jusqu'à la fin du processus
# (`VERROUS_PORTS`). Largeur 2 (pour `PB`, dont `PB + 1` est écouté par le crochet) : seul `p` se
# verrouille ; `p + 1` ne se contrôle qu'à `ss`, car les candidats avancent de 2 depuis des départs
# pairs : `p + 1` est toujours impair, aucune copie ne le prend jamais pour candidat, un verrou n'y
# aurait pas de vis-à-vis. Les fichiers de verrou ne se retirent pas (retirer un fichier dont le
# verrou vient d'être relâché rouvre la course). Un verrou peut survivre quelques secondes à la fin
# d'une copie (les écoutes de fond héritent du descripteur) : la copie suivante saute au port
# d'après, sans effet sur le verdict. Dossier : `KESH_RECETTE_TEST_VERROUS` (relue à chaque appel ;
# ne sert qu'au TP-1, en affectation préfixée), sinon `/tmp/kesh-recette-montee-test-<uid>`.
ports_a_l_ecoute() { ss -ltn | awk '{print $4}' | sed 's/.*://'; }
VERROUS_PORTS=()
PORT_RESERVE=
command -v flock >/dev/null 2>&1 || { echo "recette-montee.test.sh : flock (util-linux) manquant" >&2; exit 2; }
port_libre() {
  local p=$1 largeur=${2:-1} dossier fd pris essais=0
  dossier=${KESH_RECETTE_TEST_VERROUS:-/tmp/kesh-recette-montee-test-$(id -u)}
  { mkdir -p "$dossier" && chmod 700 "$dossier"; } || { echo "port_libre : dossier des verrous $dossier impossible" >&2; exit 2; }
  while [ "$essais" -lt 50 ]; do
    essais=$((essais + 1))
    pris=$(ports_a_l_ecoute)
    if ! /usr/bin/grep -qx "$p" <<<"$pris" \
      && { [ "$largeur" -lt 2 ] || ! /usr/bin/grep -qx "$((p + 1))" <<<"$pris"; }; then
      exec {fd}>>"$dossier/port-$p.lock" || { echo "port_libre : ouverture de $dossier/port-$p.lock impossible" >&2; exit 2; }
      if flock -n "$fd"; then
        VERROUS_PORTS+=("$fd")
        PORT_RESERVE=$p
        return 0
      fi
      exec {fd}>&-
    fi
    p=$((p + 2))
  done
  echo "port_libre : aucun port réservable en 50 essais depuis $1" >&2
  exit 2
}
port_libre 23310; PA=$PORT_RESERVE
port_libre 23410 2; PB=$PORT_RESERVE
echo "ports réservés : PA=$PA PB=$PB (début $(date +%T.%N))"

# TP-1 (Story 101-8, AC-3) : la réservation des ports, sans processus de fond. Chaque cas a son
# dossier de verrous et ses ports, hors de 23310 / 23410 : deux copies jouent ces cas ensemble.
echo "  ports (101-8)"
verrou_rc() { local rc=0; flock -n -E 10 "$1" true || rc=$?; echo "$rc"; }
d="$WORK/verrous-tp1-a"
KESH_RECETTE_TEST_VERROUS="$d" port_libre 24100; p1=$PORT_RESERVE
rc=$(verrou_rc "$d/port-$p1.lock")
[ "$rc" = 10 ] && ok "port rendu tenu par le shell principal" || fail "port rendu non tenu (flock : $rc, attendu 10)"
KESH_RECETTE_TEST_VERROUS="$d" port_libre 24100; p2=$PORT_RESERVE
{ [ "$p2" != "$p1" ] && [ "$p2" -gt "$p1" ]; } && ok "port tenu sauté" || fail "second appel : $p2 après $p1"
rc=$(verrou_rc "$d/port-$((p1 + 100)).lock")
[ "$rc" = 0 ] && ok "témoin : port jamais réservé, verrou libre" || fail "témoin : flock rend $rc, attendu 0"
d1="$WORK/verrous-tp1-b1"; d2="$WORK/verrous-tp1-b2"
KESH_RECETTE_TEST_VERROUS="$d1" port_libre 24200; q1=$PORT_RESERVE
KESH_RECETTE_TEST_VERROUS="$d2" port_libre 24200; q2=$PORT_RESERVE
KESH_RECETTE_TEST_VERROUS="$d1" port_libre 24200; q3=$PORT_RESERVE
{ [ "$q1" = "$q2" ] && [ "$q3" != "$q1" ]; } && ok "dossier des verrous lu à chaque appel" || fail "dossiers : $q1 $q2 $q3"
# (v) `p + 1` écouté : le candidat est sauté ; rien n'écoute : il est pris.
d="$WORK/verrous-tp1-c"; e=24300
r=$( ports_a_l_ecoute() { echo $((e + 1)); }; KESH_RECETTE_TEST_VERROUS="$d" port_libre "$e" 2; echo "$PORT_RESERVE" )
[ "$r" -gt "$e" ] && ok "écouteur sur p + 1 : candidat sauté" || fail "écouteur sur p + 1 : rendu $r"
d="$WORK/verrous-tp1-d"
r=$( ports_a_l_ecoute() { :; }; KESH_RECETTE_TEST_VERROUS="$d" port_libre "$e" 2; echo "$PORT_RESERVE" )
[ "$r" = "$e" ] && ok "témoin : rien n'écoute, p pris" || fail "témoin : rendu $r, attendu $e"
unset d d1 d2 e p1 p2 q1 q2 q3 r rc

# Remet les factices à neuf. Arguments : lignes de `conf`.
preparer() {
  : > "$FX/docker.log"; : > "$FX/curl.log"; : > "$FX/docker-env.txt"; : > "$FX/mutool.log"; : > "$FX/ordre.log"
  rm -f "$FX/migre" "$FX/up-image" "$FX/up-binaire" "$FX/ps.txt" "$FX/binaire-env.txt" "$FX/binaire-pwd.txt" "$FX/jeton" "$FX/erreur-tardive" \
    "$FX/pid-run-image" "$FX/fd3" "$FX/compteur-factures" "$FX/releve-saisi" "$FX/regel-fait" "$FX/binaire-docs.log" "$FX/restaure"
  printf '%s\n' "$@" > "$FX/conf"
}

BASE_ARGS=(--image gcorbaz/kesh:0.17.4 --binaire target/debug/kesh-api --static frontend/build
  --port-api "$PA" --port-base "$PB" --migrations-attendues 1 --diff-attendu migrations)

# Lance le script du mini-dépôt, racine jetable sous $WORK. Sortie dans `$FX/sortie`.
RC=0
# `KESH_MUTOOL` est posé à CHAQUE lancement (D9) : le `mutool` de l'hôte n'est jamais atteint.
lancer() {
  RC=0
  KESH_DOCKER="$FX/docker" KESH_CURL="$FX/curl" KESH_MUTOOL="$FX/mutool" RECETTE_RACINE_JETABLE="$WORK/jetable" \
    bash "$DEPOT/scripts/recette-montee.sh" "$@" > "$FX/sortie" 2>&1 || RC=$?
}
sortie_dit() { /usr/bin/grep -qF -- "$1" "$FX/sortie"; }
# Le dossier que le script nomme à sa dernière ligne (« dossier <chemin> »), vide s'il a refusé
# avant de l'écrire. Elle ne fait que lire, sans tube sous `set -e` : `fail` appelé ici
# tournerait en sous-shell, il reste chez l'appelant.
dossier_de_la_sortie() {
  local l
  l=$(/usr/bin/grep -oE 'dossier .*$' "$FX/sortie" || true)
  l=$(tail -1 <<<"$l")
  echo "${l#dossier }"
}

# Refus attendu, ZÉRO appel docker et curl.
refuse() {
  local titre=$1; shift
  preparer "N=1"
  lancer "$@"
  if [ "$RC" -eq 0 ]; then fail "$titre : accepté"
  elif [ -s "$FX/docker.log" ] || [ -s "$FX/curl.log" ]; then fail "$titre : des appels ($(wc -l < "$FX/docker.log") docker)"
  else ok "$titre (code $RC)"; fi
}

# Remplace la valeur d'une option de BASE_ARGS.
avec() {
  local opt=$1 val=$2 i
  AV=("${BASE_ARGS[@]}")
  for i in "${!AV[@]}"; do
    if [ "${AV[$i]}" = "$opt" ]; then AV[$((i + 1))]=$val; fi
  done
}

# === Partie 1 : refus, chemin nominal, conteneurs, écart d'empreinte ==================
if partie 1; then
# --- AC-5 : les refus --------------------------------------------------------------
echo "  options inconnues"
for opt in --base --host --database-url --journal --env-file; do
  refuse "$opt" "${BASE_ARGS[@]}" "$opt" valeur
done

echo "  images"
for img in gcorbaz/kesh:latest gcorbaz/kesh autre/kesh:0.17.4 gcorbaz/kesh:0.17 mariadb:10.11 "gcorbaz/kesh:0.17.4;x"; do
  avec --image "$img"; refuse "image $img" "${AV[@]}"
done

echo "  entrées hors de leur place"
avec --binaire "$WORK/dehors/binaire"; refuse "--binaire, chemin direct" "${AV[@]}"
avec --binaire "target/../../dehors/binaire"; refuse "--binaire, par .." "${AV[@]}"
avec --binaire "target/debug/lien"; refuse "--binaire, lien symbolique" "${AV[@]}"
avec --static "$WORK/dehors"; refuse "--static hors du dépôt" "${AV[@]}"
refuse "--apres hors de sa place" "${BASE_ARGS[@]}" --apres "$WORK/dehors/apres.sh"
refuse "--apres dans le dépôt" "${BASE_ARGS[@]}" --apres "scripts/recette-montee.sh"

echo "  ports"
avec --port-api 80; refuse "port-api sous 1024" "${AV[@]}"
avec --port-api 70000; refuse "port-api trop grand" "${AV[@]}"
avec --port-base abc; refuse "port-base non entier" "${AV[@]}"
avec --port-base 65535; refuse "--import et --port-base 65535" "${AV[@]}" --import
avec --port-api 08080; refuse "port-api à zéro de tête" "${AV[@]}"
avec --port-base "$PA"; refuse "port-api égal à port-base" "${AV[@]}"
avec --port-base "$((PA - 1))"; refuse "--port-base + 1 égal à port-api, avec --import" "${AV[@]}" --import
avec --migrations-attendues 08; refuse "--migrations-attendues à zéro de tête" "${AV[@]}"

echo "  entrées de la mauvaise nature"
echo ':' > "$DEPOT/target/debug/non-executable"
avec --binaire target/debug/non-executable; refuse "--binaire non exécutable" "${AV[@]}"
avec --static target/debug/kesh-api; refuse "--static qui est un fichier" "${AV[@]}"

# Un port réellement pris : le système le choisit, si bien qu'aucune connexion en cours
# ne l'occupe déjà. Rend le port dans PRIS, le processus dans ECOUTE.
ecouter() {
  local f="$FX/port-ecoute"
  : > "$f"
  python3 -c 'import socket,sys,time
s=socket.socket(); s.bind(("127.0.0.1",0)); s.listen(1)
open(sys.argv[1],"w").write(str(s.getsockname()[1])); time.sleep(60)' "$f" </dev/null >/dev/null 2>&1 &
  ECOUTE=$!
  for _ in $(seq 1 100); do [ -s "$f" ] && break; sleep 0.05; done
  PRIS=$(cat "$f")
  [ -n "$PRIS" ] || { echo "montage : aucun port d'écoute" >&2; exit 2; }
  /usr/bin/grep -qx "$PRIS" <<<"$(ports_a_l_ecoute)" \
    || { echo "montage : le port $PRIS n'écoute pas" >&2; exit 2; }
}
ecouter
avec --port-api "$PRIS"; refuse "port-api pris" "${AV[@]}"
avec --port-base "$PRIS"; refuse "port-base pris" "${AV[@]}"
avec --port-base "$((PRIS - 1))"; refuse "--port-base + 1 pris, avec --import" "${AV[@]}" --import
kill "$ECOUTE" 2>/dev/null; wait "$ECOUTE" 2>/dev/null || true

echo "  un refus avant « dossier » n'arrête pas le test avant son résumé (#1547)"
preparer "N=1"
lancer "${BASE_ARGS[@]}" --option-inconnue
D=$(dossier_de_la_sortie)
[ "$RC" -eq 2 ] && [ -z "$D" ] && ok "option inconnue : refus (code 2), aucun dossier, le test continue" || fail "option inconnue : code $RC, dossier « $D »"

echo "  dossier jetable"
RC2=0
preparer "N=1"
KESH_DOCKER="$FX/docker" KESH_CURL="$FX/curl" KESH_MUTOOL="$FX/mutool" RECETTE_RACINE_JETABLE=/var \
  bash "$DEPOT/scripts/recette-montee.sh" "${BASE_ARGS[@]}" > "$FX/sortie" 2>&1 || RC2=$?
if [ "$RC2" -ne 0 ] && [ ! -s "$FX/docker.log" ]; then ok "hors de /tmp refusée (code $RC2)"; else fail "hors de /tmp"; fi

mkdir -p "$WORK/env-parent/enfant"; touch "$WORK/env-parent/.env"
preparer "N=1"
RC2=0
KESH_DOCKER="$FX/docker" KESH_CURL="$FX/curl" KESH_MUTOOL="$FX/mutool" RECETTE_RACINE_JETABLE="$WORK/env-parent/enfant" \
  bash "$DEPOT/scripts/recette-montee.sh" "${BASE_ARGS[@]}" > "$FX/sortie" 2>&1 || RC2=$?
if [ "$RC2" -eq 3 ] && [ ! -s "$FX/docker.log" ]; then ok ".env dans un parent de la racine jetable"; else fail ".env parent : code $RC2"; fi

echo "  conteneur d'un run précédent : aucun autre appel que la liste"
preparer "N=1"
echo kesh-recette-db-123 > "$FX/ps.txt"
lancer "${BASE_ARGS[@]}"
if [ "$RC" -eq 4 ] && sortie_dit 'docker stop <nom>' && sortie_dit kesh-recette-db-123 \
  && ! /usr/bin/grep -qE 'ARGV (run|stop|pull) ' "$FX/docker.log" && /usr/bin/grep -q 'ARGV ps ' "$FX/docker.log" && [ ! -s "$FX/curl.log" ]; then
  ok "refusé, nom et geste dits"
else fail "code $RC : $(cat "$FX/sortie" | tail -2)"; fi

echo "  le démon : tout démon non local est refusé, avant toute autre commande"
for hote in ssh://guy@ailleurs tcp://10.0.0.1:2375 fd://; do
  preparer "N_REEL=1" "CONTEXTE_HOTE=$hote"
  lancer "${BASE_ARGS[@]}"
  if [ "$RC" -eq 5 ] && ! /usr/bin/grep -qvE 'ARGV context ' "$FX/docker.log" && [ -s "$FX/docker.log" ] \
    && ! sortie_dit "$hote"; then ok "$hote refusé, sans le nommer ni rien lancer"
  else fail "$hote : code $RC, $(wc -l < "$FX/docker.log") appels"; fi
done
preparer "N_REEL=1" "CONTEXTE_ECHEC=oui"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 5 ] && ok "contexte illisible : refusé" || fail "contexte illisible : code $RC"

echo "  les images : tirées d'avance, seulement si elles manquent"
preparer "N_REEL=1" "IMAGE_ABSENTE=oui"
lancer "${BASE_ARGS[@]}"
if [ "$RC" -eq 0 ] && /usr/bin/grep -q 'ARGV pull gcorbaz/kesh:0.17.4' "$FX/docker.log" && /usr/bin/grep -q 'ARGV pull mariadb:10.11' "$FX/docker.log"; then ok "tirées quand elles manquent"; else fail "tirage : code $RC"; fi
preparer "N_REEL=1" "IMAGE_ABSENTE=oui" "PULL_ECHEC=oui"
lancer "${BASE_ARGS[@]}"
if [ "$RC" -eq 5 ] && ! /usr/bin/grep -q 'ARGV run ' "$FX/docker.log"; then ok "tirage en échec : refusé, rien lancé"; else fail "tirage en échec : code $RC"; fi

# --- AC-5 : le chemin nominal, l'environnement et les conteneurs ----------------------
APPELANT="$WORK/parent-appelant/appelant"
mkdir -p "$APPELANT"
echo 'KESH_ADMIN_BACKUP_DIR=/inexistant/sonde' | tee "$APPELANT/.env" "$WORK/parent-appelant/.env" "$DEPOT/.env" >/dev/null
preparer "N_REEL=1"
RC=0
# Une fonction exportée au nom d'un outil : elle ne doit pas traverser la relance.
sonde_fonction() { echo sonde; }
(cd "$APPELANT" && export -f sonde_fonction && DATABASE_URL=mysql://sonde:sonde@sonde.invalid/sonde KESH_ADMIN_BACKUP_DIR=/inexistant/sonde \
  KESH_SMTP_PASSWORD=sonde-smtp KESH_RECETTE_RELANCE=1 DOCKER_HOST=tcp://sonde.invalid:2375 DOCKER_CONTEXT=sonde DOCKER_CONFIG=/inexistant/sonde \
  KESH_AUTRE=sonde-autre HOME="$WORK/home-sonde" KESH_DOCKER="$FX/docker" KESH_CURL="$FX/curl" KESH_MUTOOL="$FX/mutool" RECETTE_RACINE_JETABLE="$WORK/jetable" \
  bash "$DEPOT/scripts/recette-montee.sh" "${BASE_ARGS[@]}" --import --diff-attendu migrations) > "$FX/sortie" 2>&1 || RC=$?
echo "  la relance : ce que reçoit réellement docker"
noms=$(cut -d= -f1 "$FX/docker-env.txt" | /usr/bin/grep -E '^[A-Za-z_][A-Za-z0-9_]*$' | /usr/bin/grep -vxE 'PWD|SHLVL|_|OLDPWD' | LC_ALL=C sort -u | tr '\n' ' ')
[ "$noms" = "HOME KESH_CURL KESH_DOCKER KESH_MUTOOL PATH RECETTE_RACINE_JETABLE " ] && ok "liste exacte, sonde positive comprise" || fail "docker reçoit : $noms"
/usr/bin/grep -qE 'sonde|BASH_FUNC|KESH_RECETTE_RELANCE|KESH_AUTRE' "$FX/docker-env.txt" && fail "une sonde atteint docker" || ok "ni variable sonde (KESH_AUTRE comprise), ni fonction exportée"
# S13 (D9) : `KESH_MUTOOL` traverse la relance — le `mutool` factice est appelé, quel que soit l'hôte.
[ -s "$FX/mutool.log" ] && ok "KESH_MUTOOL traverse : le mutool factice est appelé ($(wc -l < "$FX/mutool.log") appels)" || fail "mutool factice jamais appelé"
/usr/bin/grep -qx 'HOME=/nonexistent' "$FX/docker-env.txt" && ok "HOME neutralisé" || fail "HOME : $(/usr/bin/grep -m1 '^HOME=' "$FX/docker-env.txt")"
/usr/bin/grep -qx 'PATH=/usr/bin:/bin' "$FX/docker-env.txt" && ok "PATH fermé" || fail "PATH"
echo "  les processus de fond ne tiennent pas la sortie d'origine (revue P2, L1)"
[ -s "$FX/binaire-env.txt" ] && /usr/bin/grep -q 'ARGV run .*gcorbaz/kesh:' "$FX/docker.log" \
  && ok "image et binaire lancés (sonde)" || fail "image ou binaire non lancé"
[ ! -s "$FX/fd3" ] && ok "ni le client docker ni le binaire n'héritent du descripteur 3" || fail "descripteur 3 hérité : $(tr '\n' ' ' < "$FX/fd3")"
echo "  chaque appel curl est borné dans le temps (revue P2, L7)"
nb_curl=$(/usr/bin/grep -c '^ARGV ' "$FX/curl.log" || true)
sans_borne=$(/usr/bin/grep '^ARGV ' "$FX/curl.log" | /usr/bin/grep -vc -- '--max-time' || true)
[ "$nb_curl" -gt 10 ] && [ "$sans_borne" -eq 0 ] && ok "$nb_curl appels, tous à --max-time" || fail "$sans_borne appel(s) sur $nb_curl sans --max-time"
# #960 point 10 : la VALEUR, non la seule présence. L'export et l'import du .keshbackup portent 600 s.
for chemin in full-export full-import; do
  l=$(/usr/bin/grep -E "^ARGV .*/api/v1/admin/$chemin( |$)" "$FX/curl.log" | head -1 || true)
  case "$l" in
    *" --max-time 600 "*) ok "$chemin : --max-time 600" ;;
    "") fail "$chemin : aucun appel curl" ;;
    *) fail "$chemin : délai autre que 600 s : $l" ;;
  esac
done
echo "  chemin nominal, six phases"
[ "$RC" -eq 0 ] && ok "code 0" || { fail "code $RC"; tail -5 "$FX/sortie"; }
for p in "phase 1" "phase 2" "phase 3" "phase 4" "phase 5" "phase 6"; do sortie_dit "▶ $p" && ok "$p jouée" || fail "$p"; done
ordre=$(/usr/bin/grep -oE '▶ phase [1-6]' "$FX/sortie" | tr -d '▶ phase' | tr -d '\n')
[ "$ordre" = 123456 ] && ok "dans l'ordre" || fail "ordre : $ordre"
sortie_dit "5 paires de rendus" && ok "5 paires de rendus, avec --import (S14)" || fail "décompte des paires : $(tail -2 "$FX/sortie" | head -1)"
# S17 (revue P3, E-P3-2) : la ligne finale dit ce qui a été joué ; ici, l'import sans crochet.
sortie_dit "vert ; phase 3 : jouée ; import : joué ; crochet : NON JOUÉ ; --diff-attendu : migrations" \
  && ok "S17 verdict : import joué, crochet non joué" || fail "S17 verdict : $(/usr/bin/grep -F 'vert ;' "$FX/sortie")"
echo "  les documents (Story 49-1d)"
# S9 (D3) : `docker cp` du conteneur de l'image de ce run, vers `$D/documents` — aucun montage.
/usr/bin/grep -qE "^ARGV cp kesh-recette-image-[0-9]+:/tmp/documents/\. .*/documents/$" "$FX/docker.log" \
  && ok "documents copiés par docker cp, du conteneur de l'image" || fail "docker cp : $(/usr/bin/grep '^ARGV cp' "$FX/docker.log")"
# S12 (D6) : le binaire de l'import reçoit un dossier des documents neuf.
docs=$(tr '\n' ' ' < "$FX/binaire-docs.log")
case "$docs" in */documents\ */documents-import\ ) ok "montée sur \$D/documents, import sur \$D/documents-import" ;; *) fail "dossiers des documents : $docs" ;; esac
# S6 (D5, V3-9) : les rendus de la phase 4 précèdent l'arrêt du conteneur du retour.
ordre_rendus=$(awk '/^stop kesh-recette-image-/ {n++; print "stop" n} /^GET image / {print "image" n+0}' "$FX/ordre.log" | tr '\n' ' ')
# Arrêts de l'image : 1 = fin de la phase 1, 2 = fin de la phase 4 (le refus de la phase 3 sort seul).
# Seuls comptent les PDF servis par l'image : ceux du binaire neuf (phases 2 et 5) sont à part.
[ "$(awk '/^stop kesh-recette-image-/ {n++} /^GET image / && n == 1' "$FX/ordre.log" | /usr/bin/grep -c .)" -eq 4 ] \
  && ok "quatre rendus de l'image entre l'arrêt de la phase 1 et celui du retour" || fail "ordre des rendus de la phase 4 : $ordre_rendus"
[ "$(awk '/^stop kesh-recette-image-/ {n++} /^GET image / && n >= 2' "$FX/ordre.log" | /usr/bin/grep -c . || true)" -eq 0 ] \
  && ok "aucun rendu de l'image après l'arrêt du conteneur du retour" || fail "un rendu après l'arrêt du retour : $ordre_rendus"

echo "  environnement fermé du binaire"
D=$(dossier_de_la_sortie)
case "$D" in "$WORK/jetable/"*) ok "dossier sous la racine jetable" ;; *) fail "dossier : $D" ;; esac
noms=$(cut -d= -f1 "$FX/binaire-env.txt" | /usr/bin/grep -vxE 'PWD|SHLVL|_|OLDPWD' | LC_ALL=C sort | tr '\n' ' ')
attendu="DATABASE_URL HOME KESH_ADMIN_BACKUP_DIR KESH_ADMIN_PASSWORD KESH_ADMIN_USERNAME KESH_COOKIE_SECURE KESH_DOCUMENTS_DIR KESH_HOST KESH_INBOX_DIR KESH_JWT_SECRET KESH_LOCALES_DIR KESH_PORT KESH_SMTP_FROM KESH_SMTP_HOST KESH_SMTP_PASSWORD KESH_SMTP_USER KESH_STATIC_DIR PATH "
[ "$noms" = "$attendu" ] && ok "liste exacte" || fail "liste : $noms"
/usr/bin/grep -qE 'sonde|KESH_RECETTE_RELANCE' "$FX/binaire-env.txt" && fail "une sonde a traversé" || ok "aucune sonde"
[ "$(cat "$FX/binaire-pwd.txt")" = "$D/cwd" ] && ok "pwd = \$D/cwd" || fail "pwd : $(cat "$FX/binaire-pwd.txt")"
for v in KESH_ADMIN_BACKUP_DIR KESH_DOCUMENTS_DIR KESH_INBOX_DIR HOME; do
  val=$(/usr/bin/grep "^$v=" "$FX/binaire-env.txt" | cut -d= -f2-)
  case "$val" in "$D"/*) ok "$v sous \$D" ;; *) fail "$v : $val" ;; esac
done
/usr/bin/grep -qE "^DATABASE_URL=mysql://kesh:[^@]*@127\.0\.0\.1:$((PB + 1))/kesh_recette$" "$FX/binaire-env.txt" \
  && ok "DATABASE_URL de sa base jetable" || fail "$(/usr/bin/grep DATABASE_URL "$FX/binaire-env.txt")"
[ -f "$D/backup/pre-upgrade/x.keshbackup" ] && ok "pre-upgrade sous \$D/backup" || fail "pre-upgrade"

echo "  conteneurs"
run_base=$(/usr/bin/grep -m1 'ARGV run .*mariadb:10.11' "$FX/docker.log" || true)
for m in "--rm" "--label kesh.recette=" "--tmpfs /var/lib/mysql" "-p 127.0.0.1:$PB:3306" "--memory=2g"; do
  case "$run_base" in *"$m"*) ok "base : $m" ;; *) fail "base sans $m" ;; esac
done
run_image=$(/usr/bin/grep -m1 'ARGV run .*gcorbaz/kesh:' "$FX/docker.log" || true)
case "$run_image" in *"--network host"*) ok "image : --network host" ;; *) fail "image : réseau" ;; esac
case "$run_image" in *"--label kesh.recette="*) ok "image : son label" ;; *) fail "image sans label" ;; esac
for m in "PATH=" "HOME=" "KESH_STATIC_DIR="; do
  case "$run_image" in *"-e $m"*) fail "image reçoit $m" ;; *) ok "image sans $m" ;; esac
done
/usr/bin/grep -E 'ARGV run ' "$FX/docker.log" > "$FX/runs"
if /usr/bin/grep -qE -- '--env-file|(^| )-v( |$)|--volume|--mount' "$FX/runs"; then fail "montage ou env-file"; else ok "aucun montage, aucun --env-file"; fi
if /usr/bin/grep -E 'ARGV run ' "$FX/docker.log" | tr ' ' '\n' | awk 'p {if ($0 !~ /=/) bad=1; p=0} $0=="-e" {p=1} END {exit bad}'; then ok "tout -e porte son ="; else fail "-e sans ="; fi
if /usr/bin/grep -rq kesh-mariadb-dev "$FX/docker.log" "$SCRIPT_SRC"; then fail "kesh-mariadb-dev apparaît"; else ok "kesh-mariadb-dev n'apparaît jamais"; fi
/usr/bin/grep -q 'ARGV stop kesh-recette-db-' "$FX/docker.log" && ok "base arrêtée par son nom" || fail "base non arrêtée"
/usr/bin/grep -qE 'image: mariadb:10\.11$' "$COMPOSE" && /usr/bin/grep -q 'mariadb:10\.11 ' "$SCRIPT_SRC" \
  && ok "mariadb:10.11 égale docker-compose.dev.yml" || fail "image de base différente du compose"

echo "  préfixe des conteneurs"
preparer "N_REEL=1"
lancer "${BASE_ARGS[@]}" --prefixe kesh-e3310
if [ "$RC" -eq 0 ] && /usr/bin/grep -q -- '--name kesh-e3310-db-' "$FX/docker.log" && /usr/bin/grep -q -- '--name kesh-e3310-image-' "$FX/docker.log"; then ok "kesh-e3310-*"; else fail "préfixe : code $RC"; fi
refuse "préfixe hors du motif" "${BASE_ARGS[@]}" --prefixe "mariadb"
refuse "préfixe à injection" "${BASE_ARGS[@]}" --prefixe "kesh-a;b"

echo "  jeton du conteneur"
preparer "N_REEL=1" "INSPECT_AUTRE=oui"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 5 ] && ok "un autre jeton fait refuser" || fail "code $RC"
if /usr/bin/grep -q 'ARGV run .*gcorbaz/kesh:' "$FX/docker.log"; then fail "image lancée malgré tout"; else ok "image non lancée"; fi
if /usr/bin/grep -q 'ARGV stop ' "$FX/docker.log"; then fail "un conteneur qui n'est pas le nôtre arrêté"; else ok "un conteneur étranger n'est pas arrêté"; fi

echo "  le peuplement : un refus de l'API, un état inattendu"
for chemin in /validate /settlements /pay /cancel /invoice-settings; do
  preparer "N_REEL=1" "API_ECHEC=$chemin"
  lancer "${BASE_ARGS[@]}"
  [ "$RC" -eq 11 ] && ok "refus sur $chemin : phase 1 en échec" || fail "$chemin : code $RC"
done
preparer "N_REEL=1" "STATUTS_FOURNISSEUR=1:draft,2:draft,3:draft,4:draft"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 11 ] && sortie_dit "statuts" && ok "statuts fournisseur inattendus : échec" || fail "statuts fournisseur : code $RC"
preparer "N_REEL=1" "STATUTS_CLIENTS=draft,draft,draft"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 11 ] && sortie_dit "statuts" && ok "statuts clients inattendus : échec" || fail "statuts clients : code $RC"
/usr/bin/grep -q 'ARGV stop kesh-recette-db-' "$FX/docker.log" && ok "phase en échec : base arrêtée" || fail "phase en échec : base non arrêtée"

echo "  la dernière ligne nomme le dossier, même quand une réponse n'a pas d'identifiant"
preparer "N_REEL=1" "API_SANS_ID=/supplier-invoices"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 11 ] && [ "$(tail -1 "$FX/sortie" | cut -d' ' -f1-4)" = "recette-montee : code 11," ] && ok "dernière ligne écrite" || fail "code $RC, dernière ligne : $(tail -1 "$FX/sortie")"

echo "  un client docker sourd ne fige pas la sortie"
# Sourd à `docker stop` ET à SIGTERM, comme le vrai client attaché (revue P2, M1).
preparer "N_REEL=1" "IMAGE_SOURDE=oui" "STATUTS_CLIENTS=draft,draft,draft"
RC=0
KESH_DOCKER="$FX/docker" KESH_CURL="$FX/curl" KESH_MUTOOL="$FX/mutool" RECETTE_RACINE_JETABLE="$WORK/jetable" \
  timeout -k 10 90 bash "$DEPOT/scripts/recette-montee.sh" "${BASE_ARGS[@]}" > "$FX/sortie" 2>&1 || RC=$?
[ "$RC" -eq 11 ] && /usr/bin/grep -q 'ARGV stop kesh-recette-db-' "$FX/docker.log" && ok "sortie bornée, base arrêtée" || fail "code $RC (124 ou 137 : figé)"
PID_SOURD=$(cat "$FX/pid-run-image" 2>/dev/null || true)
if [ -z "$PID_SOURD" ]; then fail "client sourd jamais lancé"
elif kill -0 "$PID_SOURD" 2>/dev/null; then fail "le client sourd vit encore après la sortie"
else ok "le client sourd ne survit pas au script"; fi
sortie_dit "client docker de l'image tué" && sortie_dit "docker stop kesh-recette-image-" \
  && ok "le client tué est dit, et le conteneur nommé" || fail "rien ne dit le client tué"
[ "$(tail -1 "$FX/sortie" | cut -d' ' -f1-4)" = "recette-montee : code 11," ] && ok "dernière ligne écrite" || fail "dernière ligne : $(tail -1 "$FX/sortie")"
rm -f "$FX/up-image"

echo "  docker est un outil comme les autres (revue P2, L3)"
preparer "N=1"
RC=0
KESH_DOCKER="$WORK/dehors/docker-absent" KESH_CURL="$FX/curl" KESH_MUTOOL="$FX/mutool" RECETTE_RACINE_JETABLE="$WORK/jetable" \
  bash "$DEPOT/scripts/recette-montee.sh" "${BASE_ARGS[@]}" > "$FX/sortie" 2>&1 || RC=$?
[ "$RC" -eq 5 ] && sortie_dit "outil manquant : $WORK/dehors/docker-absent" && [ ! -s "$FX/curl.log" ] \
  && ok "docker introuvable : outil manquant, code 5" || fail "docker introuvable : code $RC, $(tail -1 "$FX/sortie")"

echo "  la relance ne boucle pas (revue P2, L4)"
# Un environnement que la relance ne ferme jamais, comme un bash qui exporterait de lui-même
# une variable hors de la liste : ici, une variable exigée que la relance ne pose pas.
mkdir -p "$WORK/depot-boucle/scripts"
# shellcheck disable=SC2016
/usr/bin/sed 's#^  \[ "${PATH:-}" = "$PATH_FERME" \] || return 1$#  [ -n "${JAMAIS_POSEE:-}" ] || return 1#' \
  "$SCRIPT_SRC" > "$WORK/depot-boucle/scripts/recette-montee.sh"
if /usr/bin/grep -qF '[ -n "${JAMAIS_POSEE:-}" ] || return 1' "$WORK/depot-boucle/scripts/recette-montee.sh"; then
  RC=0
  KESH_MUTOOL="$FX/mutool" timeout -k 2 20 bash "$WORK/depot-boucle/scripts/recette-montee.sh" "${BASE_ARGS[@]}" > "$FX/sortie" 2>&1 || RC=$?
  [ "$RC" -eq 5 ] && sortie_dit "environnement non fermable" && ok "une seule relance, puis refus (code 5)" \
    || fail "relance sans fin ou refus muet : code $RC (124 : boucle)"
else fail "montage : PATH_FERME introuvable dans le script"; fi

# --- AC-5 : l'enchaînement --------------------------------------------------------
echo "  écart d'empreinte"
preparer "N_REEL=1" "ECART=invoices"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 12 ] && sortie_dit invoices && ok "hors de --diff-attendu : échec" || fail "code $RC"
preparer "N_REEL=1" "ECART=invoices"
avec --diff-attendu migrations,invoices; lancer "${AV[@]}"
[ "$RC" -eq 0 ] && ok "dans --diff-attendu : passe" || fail "code $RC"
preparer "N_REEL=1" "ECART=invoices"
avec --diff-attendu migrations,invoice; lancer "${AV[@]}"
[ "$RC" -eq 12 ] && ok "un nom proche ne couvre pas" || fail "code $RC"

fi # partie 1

# --- Story 49-1d : S1 à S14 ---------------------------------------------------------
# Un scénario : réglages du factice, code attendu, texte que la sortie doit porter (vide : aucun),
# puis `--` et les options du script.
scenario() { # $1 = titre, $2 = code attendu, $3 = texte attendu, reste = conf… -- options…
  local titre=$1 attendu=$2 texte=$3 conf=()
  shift 3
  while [ "$#" -gt 0 ] && [ "$1" != -- ]; do conf+=("$1"); shift; done
  shift
  preparer "N_REEL=1" "${conf[@]}"
  lancer "$@"
  if [ "$RC" -eq "$attendu" ] && { [ -z "$texte" ] || sortie_dit "$texte"; }; then ok "$titre (code $RC)"
  else fail "$titre : code $RC au lieu de $attendu ; $(/usr/bin/grep -m1 'ÉCHEC\|refus' "$FX/sortie" || tail -1 "$FX/sortie")"; fi
}
RELEASE=(--diff-attendu 'migrations,invoice_lines,credit_note_lines,api')

# === Partie 1, suite (la plus courte des trois) : la pièce jointe du peuplement =======
if partie 1; then
echo "  S22 : la pièce jointe à une écriture (Epic 41, #235)"
scenario "S22a jonction refusée par l'API" 11 "pièce jointe : refus de l'API" API_ECHEC=/documents -- "${BASE_ARGS[@]}"
scenario "S22b jonction sans pièce en base" 11 "pièce jointe : une pièce attendue en base" NB_PIECES=0 -- "${BASE_ARGS[@]}"
scenario "S22c aucune écriture" 11 "aucune écriture à laquelle la joindre" ECRITURE_PIECE=NULL -- "${BASE_ARGS[@]}"
scenario "S22d image sans la table : rien n'est joint" 0 "table journal_entry_documents absente avant la montée" TABLE_ABSENTE_AVANT=journal_entry_documents API_ECHEC=/documents -- "${BASE_ARGS[@]}"
fi # partie 1, suite

# === Partie 2 : les données, avant et après ===========================================
if partie 2; then
echo "  S1 à S4 : --diff-attendu n'admet qu'un ajout (D2)"
scenario "S1 colonne ajoutée à invoice_lines, nommée" 0 "" ECART=invoice_lines -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
[ -s "$FX/mutool.log" ] && ok "S1 : le mutool factice est appelé" || fail "S1 : mutool factice jamais appelé"
scenario "S2 valeur d'avant changée dans invoice_lines, nommée" 12 invoice_lines ECART_ANCIEN=invoice_lines -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S3a clé d'avant changée dans api, nommée" 12 "api (valeurs d'avant changées" ECART_ANCIEN=api -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S3b clé ajoutée à api, nommée" 0 "" ECART=api -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S3c objet devenu scalaire dans api, nommée" 12 "api (valeurs d'avant changées" ECART_TYPE=api -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S3d tableau vide devenu null dans api, nommée" 12 "api (valeurs d'avant changées" ECART_VIDE=api -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S3e élément ajouté à un tableau de api, nommée" 12 "api (valeurs d'avant changées" ECART_LONGUEUR=api -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S3f clé nulle disparue de api, nommée" 12 "api (valeurs d'avant changées" ECART_CLE=api -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S3g document de plus dans api, nommée" 12 "api (valeurs d'avant changées" ECART_NB=api -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S3h table vide avant et après" 11 "table credit_note_lines vide à l'empreinte d'avant" TABLE_VIDE=credit_note_lines -- "${BASE_ARGS[@]}" "${RELEASE[@]}"
scenario "S4 credit_note_lines changée, non nommée" 12 credit_note_lines ECART_ANCIEN=credit_note_lines -- "${BASE_ARGS[@]}"
echo "  S5, S8 : PDF archivés et regel (D4 a)"
scenario "S5 PDF figé servi autrement (empreinte en base concordante)" 12 "PDF archivé de F1 : octets différents" PDF_FIGE_ALTERE=oui -- "${BASE_ARGS[@]}"
scenario "S5b PDF figé aux octets de la phase 1, empreinte en base différente" 12 "PDF archivé de F1 : SHA-256 différent" PDF_SHA_ALTERE=oui -- "${BASE_ARGS[@]}"
scenario "S8 regel refusé" 12 "regel de F8" REGEL_ECHEC=oui -- "${BASE_ARGS[@]}"
scenario "S8b 410 d'une autre cause que le fichier manquant" 12 "au lieu d'INVOICE_PDF_GONE" CODE_410=AUTRE_CHOSE -- "${BASE_ARGS[@]}"
scenario "S8c PDF du regel à une autre empreinte que pdf_sha256" 12 "SHA-256 différent du nouveau pdf_sha256" REGEL_SHA_ALTERE=oui -- "${BASE_ARGS[@]}"
scenario "S8d le regel sert un 200 qui n'est pas un PDF" 12 "PDF de F8 : HTTP 200" REGEL_PAS_PDF=oui -- "${BASE_ARGS[@]}"
echo "  S15, S16 : le retour et l'import comparent les données (revue P2, E-P2-1, E-P2-2)"
scenario "S15 valeur différente sur la base restaurée du retour" 14 "empreinte retour différente" ECART_RETOUR=invoice_lines -- "${BASE_ARGS[@]}"
scenario "S16a import refusé" 15 "import : HTTP 500" CODE_IMPORT=500 -- "${BASE_ARGS[@]}" --import
scenario "S16b valeur d'avant changée par l'import, nommée" 15 "invoice_lines (valeurs d'avant changées" ECART_IMPORT=invoice_lines -- "${BASE_ARGS[@]}" "${RELEASE[@]}" --import
scenario "S16c valeur d'avant changée par l'import, non nommée" 15 "écart hors de --diff-attendu (avant → import)" ECART_IMPORT=invoice_lines -- "${BASE_ARGS[@]}" --import
# Le crochet rejoué après l'import (E-P2-6) : un crochet qui n'échoue qu'en phase 5.
echo '[ "$PHASE_APRES" != 5 ] || exit 1' > "$WORK/kesh-gate-logs/verifs-phase5.sh"
scenario "S16d crochet en échec après l'import seulement" 15 "crochet --apres en échec" -- "${BASE_ARGS[@]}" --import --apres "$WORK/kesh-gate-logs/verifs-phase5.sh"
# Revue P3 (B-P3-2) : le crochet en échec en phase 2 seulement — l'appel de phase 2 a son scénario propre.
echo '[ "$PHASE_APRES" != 2 ] || exit 1' > "$WORK/kesh-gate-logs/verifs-phase2.sh"
scenario "S16f crochet en échec en phase 2 seulement" 12 "crochet --apres en échec" -- "${BASE_ARGS[@]}" --import --apres "$WORK/kesh-gate-logs/verifs-phase2.sh"
scenario "S16e valeur d'avant de api changée par l'import, nommée" 15 "api (valeurs d'avant changées" ECART_IMPORT=api -- "${BASE_ARGS[@]}" "${RELEASE[@]}" --import
echo "  S21 : le décompte de TVA du peuplement (release 0.28.0)"
scenario "S21a décompte non déposé" 11 "décompte de TVA : un dépôt attendu" NB_DECOMPTES=0 -- "${BASE_ARGS[@]}"
scenario "S21b comptabilisation jamais annulée" 11 "décompte de TVA : une comptabilisation annulée attendue" NB_ANNULATIONS_TVA=0 -- "${BASE_ARGS[@]}"
scenario "S21c dépôt refusé par l'API" 11 "brouillon du décompte : refus de l'API" API_ECHEC=/vat-returns -- "${BASE_ARGS[@]}"
scenario "S21d image sans la table : aucun décompte peuplé" 0 "table vat_returns absente avant la montée" TABLE_ABSENTE_AVANT=vat_returns API_ECHEC=/vat-returns -- "${BASE_ARGS[@]}"
echo "  S20 : une table de l'empreinte absente de la base d'avant (Epic 104, #397)"
scenario "S20a table absente avant, née de la montée, retour et import compris" 0 "table vat_returns absente avant la montée" TABLE_ABSENTE_AVANT=vat_returns -- "${BASE_ARGS[@]}" --import
scenario "S20b table absente avant et jamais créée" 12 "table vat_returns absente avant et toujours absente" TABLE_TOUJOURS_ABSENTE=vat_returns -- "${BASE_ARGS[@]}"
scenario "S20c table présente avant, disparue après la montée" 12 "écart hors de --diff-attendu (avant → apres) : vat_returns" TABLE_DISPARUE=vat_returns -- "${BASE_ARGS[@]}"
scenario "S20d table présente avant, disparue après, nommée" 12 "vat_returns (valeurs d'avant changées" TABLE_DISPARUE=vat_returns -- "${BASE_ARGS[@]}" --diff-attendu migrations,vat_returns
echo "  S17 : la ligne finale dit ce qui a été joué (revue P3, E-P3-2)"
echo 'true' > "$WORK/kesh-gate-logs/verifs-vert.sh"
scenario "S17a import et crochet joués" 0 "vert ; phase 3 : jouée ; import : joué ; crochet : joué en phases 2 et 5" -- "${BASE_ARGS[@]}" --import --apres "$WORK/kesh-gate-logs/verifs-vert.sh"
D=$(dossier_de_la_sortie)
/usr/bin/grep -qx "vert ; phase 3 : jouée ; import : joué ; crochet : joué en phases 2 et 5 ; --diff-attendu : migrations" "$D/journal/verdict" \
  && ok "S17a : \$L/verdict écrit" || fail "S17a : verdict « $(cat "$D/journal/verdict" 2>/dev/null) »"
# S18 (passe ciblée de la revue P3, LOW-3) : `identite.txt` porte l'empreinte du binaire joué.
# Il relit le `$D` de S17a et le dit s'il manque (#1556) : il ne lit jamais un chemin vide.
EMPREINTE=$(sha256sum < "$DEPOT/target/debug/kesh-api" | cut -d' ' -f1)
if [ -z "$D" ] || [ ! -d "$D/journal" ]; then
  fail "S18 : S17a n'a pas posé son dossier"
else
  /usr/bin/grep -q "^$EMPREINTE  " "$D/journal/identite.txt" \
    && ok "S18 identite.txt : empreinte du binaire relevée" || fail "S18 identite.txt : « $(cat "$D/journal/identite.txt" 2>/dev/null) »"
fi
scenario "S17b ni import ni crochet : dit NON JOUÉ" 0 "vert ; phase 3 : jouée ; import : NON JOUÉ ; crochet : NON JOUÉ" -- "${BASE_ARGS[@]}"
fi # partie 2

# === Partie 3 : rendus, peuplement, import, journal, migrations, crochet ==============
if partie 3; then
echo "  S6, S7, S14 : rendus (D4 b, D5)"
scenario "S6 trame différente, texte égal" 16 "F4 : page 1, trame différente" RENDU_ECART=oui -- "${BASE_ARGS[@]}"
scenario "S6c trame vide des deux côtés" 16 "trame vide" TRAME_VIDE=oui -- "${BASE_ARGS[@]}"
scenario "S6d mutool signale une erreur et rend 0" 16 "mutool a signalé une erreur" MUTOOL_ERREUR=oui -- "${BASE_ARGS[@]}"
scenario "S6e mutool signale une réparation (avertissement autre que l'ICC)" 16 "mutool a signalé une erreur" MUTOOL_AVERTISSEMENT=oui -- "${BASE_ARGS[@]}"
scenario "S6f texte rendu différent, numéro gardé" 16 "texte rendu différent" TEXTE_ECART=oui -- "${BASE_ARGS[@]}"
scenario "S6g une page de plus au rendu" 16 "page(s) en référence" PAGES_RENDU=2 -- "${BASE_ARGS[@]}"
scenario "S6h deux pages, la page 2 diffère au rendu" 16 "F4 : page 2, trame différente" PAGES=2 RENDU_ECART_P2=oui -- "${BASE_ARGS[@]}"
echo "  S23 : --rendus-changes déclare un changement de dessin (Story 120-6b, #1423) ; témoins sans l'option : S6, S17a"
scenario "S23a haut de la page de F4 différent, bulletin égal" 0 "rendus : CHANGEMENT DÉCLARÉ (F4 p. 1)" RENDU_ECART_HAUT=oui -- "${BASE_ARGS[@]}" --rendus-changes
scenario "S23b texte différent malgré l'option" 16 "texte rendu différent" TEXTE_ECART=oui -- "${BASE_ARGS[@]}" --rendus-changes
scenario "S23c mêmes mots, autre ordre, avec l'option" 0 "" TEXTE_REORDONNE=oui -- "${BASE_ARGS[@]}" --rendus-changes
scenario "S23c mêmes mots, autre ordre, sans l'option" 16 "texte rendu différent" TEXTE_REORDONNE=oui -- "${BASE_ARGS[@]}"
scenario "S23d bulletin de F4 différent malgré l'option" 16 "bulletin de versement différent" RENDU_ECART_BULLETIN=oui -- "${BASE_ARGS[@]}" --rendus-changes
scenario "S23e aucun écart, avec l'option" 0 "rendus : CHANGEMENT DÉCLARÉ (aucune page)" -- "${BASE_ARGS[@]}" --rendus-changes
scenario "S7a texte sans le numéro de la pièce" 16 "0 paire(s)" RENDU_VIDE=oui -- "${BASE_ARGS[@]}"
scenario "S7a' zéro page" 16 "0 paire(s)" PAGES=0 -- "${BASE_ARGS[@]}"
scenario "S7b un 200 qui n'est pas un PDF" 11 "pas un PDF" PDF_PAS_PDF=oui -- "${BASE_ARGS[@]}"
scenario "S14 sans --import : 5 paires" 0 "5 paires de rendus" -- "${BASE_ARGS[@]}"
scenario "S14 une paire en moins" 16 "4 paire(s)" PAIRES_EN_MOINS=1 -- "${BASE_ARGS[@]}"
echo "  S10 : préconditions et contrôles du peuplement (AC1, AC8)"
scenario "S10 statuts clients" 11 "statuts clients" STATUTS_CLIENTS=validated,validated,draft,validated,validated,validated,validated,validated -- "${BASE_ARGS[@]}"
scenario "S10 aucun avoir" 11 "avoir absent" NB_AVOIRS=0 -- "${BASE_ARGS[@]}"
scenario "S10 aucun compte principal" 11 "compte bancaire principal" PRINCIPAL=0 -- "${BASE_ARGS[@]}"
scenario "S10 compte principal non lié au 1020" 11 "compte bancaire principal" LIEN_1020=0 -- "${BASE_ARGS[@]}"
scenario "S10 aucun compte d'arrondi" 11 "différences d'arrondi" ARRONDI_COMPTE=null -- "${BASE_ARGS[@]}"
echo "  S19 : sonde du décompte de la TVA après la montée (Story 83-6, AC-5)"
scenario "S19a sonde en 409 VAT_FORM_UNAVAILABLE : passe" 0 "" SONDE_TVA=409 -- "${BASE_ARGS[@]}"
scenario "S19b sonde en 500 : échec" 12 "sonde du décompte : HTTP 500" SONDE_TVA=500 -- "${BASE_ARGS[@]}"
scenario "S19c sonde en 200 avec une page HTML (repli du routeur) : échec" 12 "sonde du décompte : HTTP 200 sans la liste" SONDE_TVA=html -- "${BASE_ARGS[@]}"
scenario "S19d sonde en 409 d'un autre code : échec" 12 "d'un autre code que VAT_FORM_UNAVAILABLE" SONDE_TVA=autre409 -- "${BASE_ARGS[@]}"
echo "  S11 : mutool exigé (D9)"
preparer "N_REEL=1"
RC=0
KESH_DOCKER="$FX/docker" KESH_CURL="$FX/curl" KESH_MUTOOL="$WORK/dehors/mutool-absent" RECETTE_RACINE_JETABLE="$WORK/jetable" \
  bash "$DEPOT/scripts/recette-montee.sh" "${BASE_ARGS[@]}" > "$FX/sortie" 2>&1 || RC=$?
[ "$RC" -eq 5 ] && sortie_dit "outil manquant : $WORK/dehors/mutool-absent" && [ ! -s "$FX/docker.log" ] \
  && ok "S11 mutool introuvable : code 5, zéro appel docker" || fail "S11 : code $RC, $(wc -l < "$FX/docker.log") appels docker"
echo "  S12 : import dans un dossier des documents neuf (D6)"
scenario "S12 PDF figé de l'archive servi autrement" 15 "PDF archivé de F5" PDF_IMPORT_ALTERE=oui -- "${BASE_ARGS[@]}" --import

echo "  journal du binaire"
preparer "N_REEL=1" "ERREUR_JOURNAL=oui"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 12 ] && sortie_dit "erreur au journal" && ok "une erreur au journal : échec" || fail "code $RC"
preparer "N_REEL=1" "JOURNAL_LONG=oui"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 12 ] && sortie_dit "erreur au journal" && ok "une erreur en tête d'un long journal : échec" || fail "journal long, muet : code $RC"
preparer "N_REEL=1" "ERREUR_TARDIVE=oui"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 12 ] && sortie_dit "erreur au journal" && ok "une erreur écrite pendant l'empreinte : échec" || fail "erreur tardive : code $RC"
preparer "N_REEL=1" "ERREUR_IMPORT=oui" "PORT_IMPORT=$((PB + 1))"
lancer "${BASE_ARGS[@]}" --import
[ "$RC" -eq 15 ] && sortie_dit "erreur au journal" && ok "une erreur au journal de l'import : échec" || fail "journal de l'import : code $RC"

echo "  migrations"
preparer "N_REEL=2"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 12 ] && ok "un écart au nombre attendu : échec" || fail "code $RC"
preparer "N_REEL=1" "PRE_UPGRADE=non"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 12 ] && sortie_dit pre-upgrade && ok "aucun fichier pre-upgrade : échec" || fail "code $RC"

echo "  refus de l'image"
preparer "N_REEL=1" "IMAGE_DEMARRE_SUR_MIGRE=oui"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 13 ] && sortie_dit "démarre" && ok "une image qui démarre : échec" || fail "code $RC"
preparer "N_REEL=1" "MESSAGE_REFUS=autre-erreur"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 13 ] && ok "journal sans « previously applied » : échec" || fail "code $RC"
preparer "N_REEL=1" "CODE_REFUS=0"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 13 ] && ok "image qui sort en 0 : échec" || fail "code $RC"
# Sur une migration breaking, le refus vient de `check_downgrade_protection`, avant sqlx.
preparer "N_REEL=1" "MESSAGE_REFUS='FATAL : La base a été migrée par Kesh v0.18.0, le binaire courant v0.17.4 ne peut pas la downgrader sans risque.'"
lancer "${BASE_ARGS[@]}"
[ "$RC" -eq 0 ] && ok "le refus d'une migration breaking est reconnu" || fail "refus breaking : code $RC, $(tail -2 "$FX/sortie" | head -1)"

echo "  N = 0"
preparer "N_REEL=0"
avec --migrations-attendues 0; lancer "${AV[@]}"
[ "$RC" -eq 0 ] && sortie_dit "sautée" && ok "phase 3 sautée, et dit" || { fail "code $RC"; tail -3 "$FX/sortie"; }
# S17c (passe ciblée de la revue P3, LOW-1) : le verdict le dit aussi.
sortie_dit "vert ; phase 3 : SAUTÉE (aucune migration) ;" && ok "S17c verdict : phase 3 SAUTÉE" || fail "S17c verdict : $(/usr/bin/grep -F 'vert ;' "$FX/sortie")"
/usr/bin/grep -q 'kesh_recette' "$FX/binaire-env.txt" && ok "binaire lancé" || fail "binaire"

echo "  crochet --apres"
echo 'SQL "SELECT 1" > /dev/null && api GET /api/v1/accounts > /dev/null && echo "L=$L" && exit 1' > "$WORK/kesh-gate-logs/verifs.sh"
preparer "N_REEL=1"
lancer "${BASE_ARGS[@]}" --apres "$WORK/kesh-gate-logs/verifs.sh"
[ "$RC" -eq 12 ] && ok "un crochet en échec fait échouer la phase" || fail "code $RC"
echo 'SQL "SELECT 1" > /dev/null && api GET /api/v1/accounts > /dev/null && [ -d "$L" ]' > "$WORK/kesh-gate-logs/verifs.sh"
preparer "N_REEL=1"
lancer "${BASE_ARGS[@]}" --apres "$WORK/kesh-gate-logs/verifs.sh"
[ "$RC" -eq 0 ] && ok "le crochet dispose de SQL, api, L" || fail "code $RC"
# M3 : une vérification qui échoue en tête, la dernière ligne réussissant.
printf '%s\n' 'false' 'true' > "$WORK/kesh-gate-logs/verifs.sh"
preparer "N_REEL=1"
lancer "${BASE_ARGS[@]}" --apres "$WORK/kesh-gate-logs/verifs.sh"
[ "$RC" -eq 12 ] && ok "le premier statut non nul fait échouer le crochet" || fail "crochet, première ligne en échec : code $RC"
# L12 : il tourne dans le dossier jetable, sans la sonde de l'appelant.
printf '%s\n' 'pwd > "$L/crochet-pwd.txt"' 'echo "$HOME" > "$L/crochet-home.txt"' 'env > "$L/crochet-env.txt"' > "$WORK/kesh-gate-logs/verifs.sh"
preparer "N_REEL=1"
RC=0
DOCKER_HOST=tcp://sonde.invalid:2375 KESH_DOCKER="$FX/docker" KESH_CURL="$FX/curl" KESH_MUTOOL="$FX/mutool" RECETTE_RACINE_JETABLE="$WORK/jetable" \
  bash "$DEPOT/scripts/recette-montee.sh" "${BASE_ARGS[@]}" --apres "$WORK/kesh-gate-logs/verifs.sh" > "$FX/sortie" 2>&1 || RC=$?
D=$(dossier_de_la_sortie)
[ "$RC" -eq 0 ] && [ "$(cat "$D/journal/crochet-pwd.txt")" = "$D/cwd" ] && [ "$(cat "$D/journal/crochet-home.txt")" = "$D/home" ] \
  && ok "le crochet tourne dans \$D/cwd, HOME sous \$D" || fail "crochet : code $RC"
/usr/bin/grep -q sonde "$D/journal/crochet-env.txt" && fail "une sonde atteint le crochet" || ok "aucune sonde au crochet"

echo "  le port de la seconde base, resté à l'écoute, est signalé (revue P2, L6)"
# Le crochet laisse un processus écouter sur `--port-base + 1`, le port de la phase 5 : le
# docker factice n'y lance rien, si bien que seul ce processus peut s'y trouver à la fin.
# shellcheck disable=SC2016
# Le crochet est rejoué après l'import (revue P2, E-P2-6) : l'écoute ne se lance qu'en phase 2.
printf '%s\n' '[ "$PHASE_APRES" = 2 ] || return 0' 'python3 -c "import socket,sys,time
s=socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind((\"127.0.0.1\", int(sys.argv[1]))); s.listen(1); time.sleep(30)" "$((PORT_BASE + 1))" </dev/null >/dev/null 2>&1 3>&- &' \
  'echo $! > "$L/ecoute.pid"' 'for _ in $(seq 1 100); do o=$(ss -ltn); /usr/bin/grep -q ":$((PORT_BASE + 1)) " <<<"$o" && break; sleep 0.05; done' \
  > "$WORK/kesh-gate-logs/verifs.sh"
preparer "N_REEL=1"
lancer "${BASE_ARGS[@]}" --import --apres "$WORK/kesh-gate-logs/verifs.sh"
D=$(dossier_de_la_sortie)
PID_ECOUTE=$(cat "$D/journal/ecoute.pid" 2>/dev/null || true)
[ -n "$PID_ECOUTE" ] && kill -0 "$PID_ECOUTE" 2>/dev/null && ok "écoute du crochet vivante à la sortie (sonde)" || fail "montage : l'écoute du crochet est morte"
[ "$RC" -eq 0 ] && sortie_dit "un port de la recette écoute encore" \
  && /usr/bin/grep -q ":$((PB + 1))\b" "$D/journal/ss-final.txt" \
  && ok "port de la seconde base signalé" || fail "port de la seconde base muet : code $RC"
[ -z "$PID_ECOUTE" ] || { kill "$PID_ECOUTE" 2>/dev/null; true; }

# --- AC-7 -------------------------------------------------------------------------
echo "  AC-7 : aucun chemin de la station, aucune donnée réelle"
MOTIF='/home/|\$\{?HOME\}?/|~/|/volume1|gvfs|kesh-test|192\.168\.|\.local\b|\bnas\b'
SONDE=$(mktemp "$WORK/sonde.XXXXXX"); echo 'x=/volume1/y' > "$SONDE"
/usr/bin/grep -qiE "$MOTIF" "$SONDE" && ok "le motif reconnaît sa sonde" || fail "motif muet"
if /usr/bin/grep -rniE "$MOTIF" "$SCRIPT_SRC" "$FIXTURES_SRC"; then fail "chemin de la station"; else ok "aucun"; fi
if /usr/bin/grep -rn gcorbaz "$SCRIPT_SRC" "$FIXTURES_SRC" | /usr/bin/grep -v 'gcorbaz/kesh:'; then fail "gcorbaz hors de l'image"; else ok "gcorbaz seulement dans gcorbaz/kesh:"; fi
/usr/bin/grep -q 'CH4431999123000889012' "$FIXTURES_SRC/releve-A.xml" && ok "IBAN d'exemple" || fail "IBAN du relevé"
fi # partie 3

echo
echo "fin $(date +%T.%N)"
RESUME_ECRIT=1
if [ "$ECHECS" -gt 0 ]; then
  echo "❌ $ECHECS assertion(s) en échec"
  exit 1
fi
echo "✅ aucune assertion en échec"
