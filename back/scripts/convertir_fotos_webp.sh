#!/usr/bin/env bash
# Convierte a WebP (máx. 600x600, calidad 80) las fotos de productos que estén en jpg/png/gif,
# actualiza productos.imagen y borra el archivo original. Uso: bash scripts/convertir_fotos_webp.sh
# Requiere ImageMagick (magick) y el cliente mysql.
set -u
cd "$(dirname "$0")/.."
DIR="${UPLOADS_DIR:-uploads}/productos"
P="${DB_PASSWORD:-$(grep '^DB_PASSWORD=' .env | cut -d= -f2-)}"
MYSQL="mysql -uroot -p$P -h127.0.0.1 --default-character-set=utf8mb4 -N duofarma"
LISTA=$(mktemp); SQL=$(mktemp)

# 1) Convertir en paralelo (cada línea de LISTA: nombre original)
find "$DIR" -maxdepth 1 -type f \( -iname '*.jpg' -o -iname '*.jpeg' -o -iname '*.png' -o -iname '*.gif' \) -printf '%f\n' > "$LISTA"
echo "Convirtiendo $(wc -l < "$LISTA") fotos..."
tr '\n' '\0' < "$LISTA" | xargs -0 -P 8 -I{} sh -c '
  f="$1"; d="$2"; s="${f%.*}"
  magick "$d/$f[0]" -auto-orient -resize "600x600>" -strip -quality 80 -define webp:method=6 "$d/$s.webp" 2>/dev/null \
    || { rm -f "$d/$s.webp"; echo "FALLO: $f" >&2; }
' _ {} "$DIR"

# 2) Actualizar la base solo para las que se convirtieron bien
echo "START TRANSACTION;" > "$SQL"
while IFS= read -r f; do
  s="${f%.*}"
  [ -s "$DIR/$s.webp" ] || continue
  o=${f//\\/\\\\}; o=${o//\'/\'\'}
  n=${s//\\/\\\\}; n=${n//\'/\'\'}
  echo "UPDATE productos SET imagen = '$n.webp' WHERE imagen = '$o';" >> "$SQL"
done < "$LISTA"
echo "COMMIT;" >> "$SQL"
$MYSQL < "$SQL" 2>/dev/null || { echo "Error al actualizar la base; no se borró nada." >&2; exit 1; }

# 3) Borrar originales ya convertidos
borradas=0
while IFS= read -r f; do
  s="${f%.*}"
  if [ -s "$DIR/$s.webp" ]; then rm -f "$DIR/$f"; borradas=$((borradas+1)); fi
done < "$LISTA"
rm -f "$LISTA" "$SQL"
echo "Listo: $borradas fotos pasadas a WebP."
