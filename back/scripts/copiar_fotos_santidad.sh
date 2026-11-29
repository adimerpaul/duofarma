#!/usr/bin/env bash
# Copia a uploads/productos las fotos que usan los productos importados de santidad
# y deja imagen = NULL en los que no tienen archivo. Uso: bash scripts/copiar_fotos_santidad.sh
set -u
ORIGEN="${ORIGEN:-/c/proyectos/santidad/back/public/images}"
DESTINO="${UPLOADS_DIR:-uploads}/productos"
MYSQL="mysql -uroot -p${DB_PASSWORD:-root1234} -h127.0.0.1 --default-character-set=utf8mb4 -N duofarma"
mkdir -p "$DESTINO"
copiadas=0; faltan=0
faltantes=$(mktemp)
while IFS=$'\t' read -r id imagen; do
  imagen="${imagen%$'\r'}"   # mysql en Windows termina las líneas con \r\n
  if [ -f "$ORIGEN/$imagen" ]; then
    [ -f "$DESTINO/$imagen" ] || cp "$ORIGEN/$imagen" "$DESTINO/$imagen"
    copiadas=$((copiadas+1))
  else
    echo "$id" >> "$faltantes"; faltan=$((faltan+1))
  fi
done < <($MYSQL -e "SELECT id, imagen FROM productos WHERE imagen IS NOT NULL" 2>/dev/null)
# Seguridad: si no se encontró ninguna foto, algo está mal (ORIGEN) y no se toca la base
if [ "$copiadas" -eq 0 ]; then
  echo "No se encontró ninguna foto en $ORIGEN; no se modificó la base." >&2
  rm -f "$faltantes"; exit 1
fi
if [ -s "$faltantes" ]; then
  $MYSQL -e "UPDATE productos SET imagen = NULL WHERE id IN ($(paste -sd, "$faltantes"))" 2>/dev/null
fi
rm -f "$faltantes"
echo "Fotos copiadas: $copiadas, sin archivo (quedan sin foto): $faltan"
