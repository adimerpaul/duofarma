<template>
  <q-page class="q-pa-sm">
    <div class="row items-center q-mb-xs">
      <q-btn
        flat
        round
        dense
        size="sm"
        icon="arrow_back"
        color="grey-7"
        :to="{ path: '/compras', query: sucursal.query.value }"
      />
      <div class="text-subtitle1 text-weight-bold q-ml-xs">
        Nueva compra ·
        <span class="text-weight-bold" :style="{ color: sucursal.color.value }">{{
          sucursal.nombre.value
        }}</span>
      </div>
      <span class="text-caption text-grey-7 q-ml-sm">
        Clic en un producto para agregarlo · cada renglón es un lote que suma stock
      </span>
    </div>

    <div class="row q-col-gutter-sm">
      <!-- IZQUIERDA: productos -->
      <div class="col-12 col-md-5">
        <q-card flat bordered class="tarjeta column panel">
          <div class="q-pa-xs">
            <q-input
              ref="inputBuscar"
              v-model="buscar"
              placeholder="Buscar producto (nombre, genérico, marca o código)…"
              dense
              outlined
              clearable
              autofocus
              debounce="250"
              class="buscador"
              @keyup.enter="agregarPrimero"
            >
              <template #prepend><q-icon name="search" size="18px" /></template>
              <template #append>
                <q-spinner v-if="buscando" size="16px" color="primary" />
              </template>
            </q-input>
          </div>
          <q-separator />
          <q-scroll-area
            class="col sin-scroll-x"
            :content-style="{ width: '100%' }"
            :content-active-style="{ width: '100%' }"
          >
            <q-list dense separator>
              <q-item
                v-for="p in resultados"
                :key="p.id"
                clickable
                dense
                class="item-producto"
                :class="{ 'item-producto--en': enCarrito.has(p.id) }"
                @click="agregar(p)"
              >
                <q-item-section avatar class="q-pr-sm" style="min-width: 0">
                  <!-- Clic en la foto: la abre en grande (no agrega el producto) -->
                  <ProductoFoto
                    :imagen="p.imagen"
                    size="30px"
                    :class="{ 'foto-ampliable': p.imagen }"
                    @click="(e: MouseEvent) => verFoto(e, p)"
                  />
                </q-item-section>
                <q-item-section style="min-width: 0">
                  <div class="nombre ellipsis" :title="p.nombre">{{ p.nombre }}</div>
                  <div class="datos ellipsis">
                    <span class="unidad">{{ p.unidad }}</span>
                    <template v-if="p.nombre_comun"> · {{ p.nombre_comun }}</template>
                    <template v-if="p.marca"> · {{ p.marca }}</template>
                  </div>
                </q-item-section>
                <q-item-section side class="text-right precios-item">
                  <div>
                    <span class="text-grey-7">C</span> {{ p.precio_compra.toFixed(2) }}
                    <span class="text-grey-7 q-ml-xs">V</span>
                    <b class="text-primary">{{ p.precio_venta.toFixed(2) }}</b>
                  </div>
                  <div>
                    <span class="stock" :class="p.stock > 0 ? 'stock--si' : 'stock--no'"
                      >Stock {{ p.stock }}</span
                    >
                  </div>
                </q-item-section>
              </q-item>
              <q-item v-if="!resultados.length && !buscando">
                <q-item-section class="text-grey-6 text-center q-pa-md">
                  Sin resultados
                </q-item-section>
              </q-item>
            </q-list>
          </q-scroll-area>
        </q-card>
      </div>

      <!-- DERECHA: detalle + datos básicos abajo -->
      <div class="col-12 col-md-7">
        <q-form class="column panel" @submit.prevent="guardar">
          <q-card flat bordered class="tarjeta col column">
            <q-scroll-area
              class="col sin-scroll-x"
              :content-style="{ width: '100%' }"
              :content-active-style="{ width: '100%' }"
            >
              <!-- Enter en una casilla pasa a la siguiente (no guarda la compra) -->
              <q-markup-table
                flat
                dense
                separator="horizontal"
                class="detalle"
                @keydown.enter="siguienteCasilla"
              >
                <thead>
                  <tr>
                    <th class="text-left">Producto</th>
                    <th style="width: 64px">Cant.</th>
                    <th style="width: 88px">P. compra</th>
                    <th style="width: 88px">P. venta</th>
                    <th style="width: 70px" class="text-right">Gan. / %</th>
                    <th style="width: 84px" class="text-right">
                      Subtotal
                      <q-tooltip
                        >Puedes escribir el subtotal: el precio de compra se calcula solo</q-tooltip
                      >
                    </th>
                    <th style="width: 26px"></th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-if="!items.length">
                    <td colspan="7" class="text-center text-grey-6 q-pa-lg">
                      <q-icon name="add_shopping_cart" size="28px" color="pink-3" /><br />
                      Agrega productos desde la lista de la izquierda
                    </td>
                  </tr>
                  <template v-for="(it, i) in items" :key="it.uid">
                    <tr class="fila-principal">
                      <td class="celda-nombre">
                        <div class="nombre ellipsis" :title="it.nombre">
                          <span class="text-grey-6">{{ i + 1 }}.</span> {{ it.nombre }}
                        </div>
                        <div class="datos">{{ it.unidad }} · stock actual {{ it.stock }}</div>
                      </td>
                      <td>
                        <input
                          v-model.number="it.cantidad"
                          type="number"
                          min="1"
                          step="1"
                          class="celda-input"
                          :class="{ error: !(Number.isInteger(it.cantidad) && it.cantidad > 0) }"
                        />
                      </td>
                      <td>
                        <input
                          v-model.number="it.precio_compra"
                          type="number"
                          min="0"
                          step="0.01"
                          class="celda-input"
                          :class="{ error: !(it.precio_compra >= 0) }"
                        />
                      </td>
                      <td>
                        <input
                          v-model.number="it.precio_venta"
                          type="number"
                          min="0"
                          step="0.01"
                          class="celda-input"
                          :class="{ error: !(it.precio_venta >= 0) }"
                        />
                      </td>
                      <td class="text-right" :class="colorGanancia(it)">
                        <div class="text-weight-bold">
                          {{ gananciaDe(it.precio_compra, it.precio_venta).toFixed(2) }}
                        </div>
                        <div class="datos" :class="colorGanancia(it)">
                          {{ porcentajeDe(it.precio_compra, it.precio_venta) }}
                        </div>
                      </td>
                      <td>
                        <!-- Se puede escribir el subtotal: calcula el precio de compra -->
                        <input
                          :value="subtotal(it).toFixed(2)"
                          type="number"
                          min="0"
                          step="0.01"
                          class="celda-input celda-subtotal"
                          title="Escribe el subtotal y se calcula el precio de compra (subtotal ÷ cantidad)"
                          @focus="($event.target as HTMLInputElement).select()"
                          @change="fijarSubtotal(it, $event)"
                        />
                      </td>
                      <td>
                        <q-btn
                          flat
                          round
                          dense
                          size="xs"
                          icon="close"
                          color="negative"
                          @click="items.splice(i, 1)"
                        />
                      </td>
                    </tr>
                    <tr class="fila-lote">
                      <td colspan="7">
                        <div class="row items-center no-wrap q-gutter-x-sm">
                          <span class="datos">Lote</span>
                          <input v-model="it.lote" class="celda-input lote" placeholder="—" />
                          <span class="datos">Vence</span>
                          <input
                            v-model="it.fecha_vencimiento"
                            type="date"
                            class="celda-input fecha"
                          />
                        </div>
                      </td>
                    </tr>
                  </template>
                </tbody>
              </q-markup-table>
            </q-scroll-area>
          </q-card>

          <!-- Datos básicos -->
          <q-card flat bordered class="tarjeta q-mt-xs">
            <q-card-section class="q-pa-xs">
              <div class="row q-col-gutter-xs">
                <div class="col-12 col-sm-5">
                  <q-select
                    v-model="cabecera.proveedor_id"
                    :options="opcionesProveedor"
                    option-value="id"
                    option-label="nombre"
                    emit-value
                    map-options
                    label="Proveedor"
                    dense
                    outlined
                    clearable
                    use-input
                    input-debounce="0"
                    @filter="filtrarProveedores"
                  >
                    <template #after>
                      <q-btn
                        v-if="auth.can('Crear Proveedores')"
                        flat
                        round
                        dense
                        size="sm"
                        icon="add"
                        color="primary"
                        @click="nuevoProveedor"
                      >
                        <q-tooltip>Nuevo proveedor</q-tooltip>
                      </q-btn>
                    </template>
                    <template #option="scope">
                      <q-item v-bind="scope.itemProps" dense>
                        <q-item-section>
                          <q-item-label>{{ scope.opt.nombre }}</q-item-label>
                          <q-item-label v-if="scope.opt.nit" caption
                            >NIT {{ scope.opt.nit }}</q-item-label
                          >
                        </q-item-section>
                      </q-item>
                    </template>
                  </q-select>
                </div>
                <div class="col-6 col-sm-3">
                  <q-input
                    v-model="cabecera.fecha"
                    type="date"
                    label="Fecha *"
                    dense
                    outlined
                    stack-label
                  />
                </div>
                <div class="col-6 col-sm-4">
                  <q-input v-model="cabecera.nro_factura" label="N° factura" dense outlined />
                </div>
                <div class="col-12">
                  <q-input v-model="cabecera.observacion" label="Observación" dense outlined />
                </div>
              </div>
            </q-card-section>
            <q-separator />
            <q-card-section class="row items-center q-pa-xs totales">
              <div class="column q-mr-md">
                <span class="datos">{{ items.length }} productos · {{ unidadesTotal }} u.</span>
                <span class="datos text-positive">
                  Ganancia esperada: <b>{{ bs(gananciaTotal) }}</b>
                </span>
              </div>
              <q-space />
              <div class="text-subtitle1 q-mr-sm">
                Total <b class="text-primary">{{ bs(total) }}</b>
              </div>
              <q-checkbox
                v-model="imprimirAlGuardar"
                dense
                size="sm"
                label="Imprimir"
                class="q-mr-sm"
              />
              <q-btn
                type="submit"
                unelevated
                dense
                no-caps
                color="primary"
                icon="save"
                label="Registrar compra"
                class="q-px-sm"
                :loading="guardando"
                :disable="!items.length"
              />
            </q-card-section>
          </q-card>
        </q-form>
      </div>
    </div>

    <!-- Foto del producto en grande -->
    <q-dialog v-model="fotoAbierta">
      <q-card v-if="fotoProducto" class="foto-grande">
        <q-card-section class="row items-center no-wrap q-py-xs q-px-sm">
          <div class="text-weight-bold ellipsis">{{ fotoProducto.nombre }}</div>
          <q-space />
          <q-btn icon="close" flat round dense v-close-popup />
        </q-card-section>
        <img :src="imagenProductoUrl(fotoProducto.imagen)!" :alt="fotoProducto.nombre" />
      </q-card>
    </q-dialog>
  </q-page>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { useQuasar } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import { bs, gananciaDe, hoyISO, imagenProductoUrl, porcentajeDe } from '@/utils/productos';
import { imprimirCompra } from '@/utils/ticket';
import type { Compra, DetalleCompra, Paginado, Producto, Proveedor } from '@/types/producto';
import ProductoFoto from '@/components/ProductoFoto.vue';
import { useSucursal } from '@/utils/sucursal';

interface Item {
  uid: number; // clave del renglón: un mismo producto puede ir en varios renglones (lotes)
  producto_id: number;
  nombre: string;
  unidad: string;
  stock: number;
  cantidad: number;
  precio_compra: number;
  precio_venta: number;
  lote: string;
  fecha_vencimiento: string;
}

const $q = useQuasar();

// Foto del producto en grande (solo si tiene foto; si no, el clic agrega el producto)
const fotoAbierta = ref(false);
const fotoProducto = ref<Producto | null>(null);
function verFoto(e: MouseEvent, p: Producto) {
  if (!p.imagen) return;
  e.stopPropagation();
  fotoProducto.value = p;
  fotoAbierta.value = true;
}
const router = useRouter();
const route = useRoute();
const auth = useAuthStore();
// La mercadería entra al stock de esta sucursal (la del menú o la del usuario)
const sucursal = useSucursal();

const cabecera = ref({
  proveedor_id: null as number | null,
  fecha: hoyISO(),
  nro_factura: '',
  observacion: '',
});
const items = ref<Item[]>([]);
const guardando = ref(false);
const imprimirAlGuardar = ref(localStorage.getItem('imprimirCompraDuofarma') !== '0');
watch(imprimirAlGuardar, (v) => localStorage.setItem('imprimirCompraDuofarma', v ? '1' : '0'));

// ── Productos (izquierda) ──
const buscar = ref<string | null>('');
const resultados = ref<Producto[]>([]);
const buscando = ref(false);
const inputBuscar = ref<{ focus: () => void } | null>(null);
let pedido = 0;

async function buscarProductos() {
  const n = ++pedido;
  buscando.value = true;
  try {
    const { data } = await api.get<Paginado<Producto>>('/productos', {
      params: {
        buscar: buscar.value ?? '',
        activos: true,
        por_pagina: 50,
        ...sucursal.params.value,
      },
    });
    if (n === pedido) resultados.value = data.data;
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    if (n === pedido) buscando.value = false;
  }
}
watch([buscar, sucursal.id], buscarProductos);

const enCarrito = computed(() => new Set(items.value.map((it) => it.producto_id)));

// Cada clic agrega un renglón nuevo: así un mismo producto puede entrar con
// varios lotes / fechas de vencimiento en la misma compra.
let siguienteUid = 1;
function agregar(p: Producto) {
  items.value.push({
    uid: siguienteUid++,
    producto_id: p.id,
    nombre: p.nombre,
    unidad: p.unidad,
    stock: p.stock,
    cantidad: 1,
    precio_compra: p.precio_compra,
    precio_venta: p.precio_venta,
    lote: '',
    fecha_vencimiento: '',
  });
}

function agregarPrimero() {
  const primero = resultados.value[0];
  if (primero) {
    agregar(primero);
    buscar.value = '';
    inputBuscar.value?.focus();
  }
}

// ── Totales ──
const subtotal = (it: Item) => (Number(it.cantidad) || 0) * (Number(it.precio_compra) || 0);
const centavos = (v: number) => Math.round(v * 100) / 100;

// Enter dentro de la tabla: como en Excel, pasa a la siguiente casilla.
// Sin esto, Enter en cualquier casilla enviaba el formulario y guardaba la compra.
function siguienteCasilla(e: KeyboardEvent) {
  const actual = e.target as HTMLElement;
  if (actual.tagName !== 'INPUT') return;
  e.preventDefault();
  const tabla = e.currentTarget as HTMLElement;
  const casillas = Array.from(tabla.querySelectorAll<HTMLInputElement>('input:not([disabled])'));
  const siguiente = casillas[casillas.indexOf(actual as HTMLInputElement) + 1];
  if (siguiente) {
    siguiente.focus(); // el blur de la actual dispara su @change (ej. el subtotal)
    siguiente.select();
  } else {
    actual.blur();
  }
}

// Al escribir el subtotal se calcula el precio de compra = subtotal ÷ cantidad.
// El precio se guarda con 2 decimales, así que el subtotal puede variar unos centavos.
function fijarSubtotal(it: Item, e: Event) {
  const input = e.target as HTMLInputElement;
  const escrito = Number(input.value);
  const cantidad = Number(it.cantidad) || 0;
  if (!Number.isFinite(escrito) || escrito < 0) {
    input.value = subtotal(it).toFixed(2);
    return;
  }
  if (!(cantidad > 0)) {
    $q.notify({ type: 'warning', message: 'Primero pon la cantidad', position: 'top' });
    input.value = subtotal(it).toFixed(2);
    return;
  }
  it.precio_compra = centavos(escrito / cantidad);
  const real = centavos(subtotal(it));
  input.value = real.toFixed(2);
  if (Math.abs(real - escrito) >= 0.005) {
    $q.notify({
      type: 'info',
      position: 'top',
      message: `Precio de compra ${it.precio_compra.toFixed(2)} × ${cantidad} = ${real.toFixed(2)} (por redondeo, ${(real - escrito).toFixed(2)} de diferencia)`,
    });
  }
}
const total = computed(() => items.value.reduce((s, it) => s + subtotal(it), 0));
const unidadesTotal = computed(() =>
  items.value.reduce((s, it) => s + (Number(it.cantidad) || 0), 0),
);
const gananciaTotal = computed(() =>
  items.value.reduce(
    (s, it) => s + (Number(it.cantidad) || 0) * gananciaDe(it.precio_compra, it.precio_venta),
    0,
  ),
);
const colorGanancia = (it: Item) => {
  const g = gananciaDe(it.precio_compra, it.precio_venta);
  return g > 0 ? 'text-positive' : g < 0 ? 'text-negative' : 'text-grey-6';
};

// ── Proveedores ──
const proveedores = ref<Proveedor[]>([]);
const opcionesProveedor = ref<Proveedor[]>([]);

async function cargarProveedores() {
  try {
    proveedores.value = (await api.get<Proveedor[]>('/proveedores')).data.filter((p) => p.activo);
    opcionesProveedor.value = proveedores.value;
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  }
}

function filtrarProveedores(texto: string, actualizar: (fn: () => void) => void) {
  actualizar(() => {
    const t = texto.toUpperCase();
    opcionesProveedor.value = proveedores.value.filter(
      (p) => p.nombre.includes(t) || (p.nit ?? '').includes(t),
    );
  });
}

function nuevoProveedor() {
  $q.dialog({
    title: 'Nuevo proveedor',
    message: 'Nombre o razón social',
    prompt: { model: '', type: 'text', isValid: (v: string) => !!v.trim() },
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Crear', color: 'primary', unelevated: true },
  }).onOk((nombre: string) => {
    api
      .post<{ id: number }>('/proveedores', { nombre, activo: true })
      .then(async ({ data }) => {
        await cargarProveedores();
        cabecera.value.proveedor_id = data.id;
      })
      .catch((error) =>
        $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' }),
      );
  });
}

// ── Guardar ──
function valido(): string | null {
  if (!cabecera.value.fecha) return 'La fecha es requerida';
  for (const it of items.value) {
    if (!(Number.isInteger(it.cantidad) && it.cantidad > 0))
      return `Cantidad inválida en ${it.nombre}`;
    if (!(it.precio_compra >= 0) || !(it.precio_venta >= 0))
      return `Precio inválido en ${it.nombre}`;
  }
  return null;
}

async function guardar() {
  if (!items.value.length) return;
  const error = valido();
  if (error) {
    $q.notify({ type: 'warning', message: error, position: 'top' });
    return;
  }
  guardando.value = true;
  try {
    const { data } = await api.post<{ id: number }>('/compras', {
      ...cabecera.value,
      sucursal_id: sucursal.id.value || null,
      detalles: items.value.map((it) => ({
        producto_id: it.producto_id,
        cantidad: Number(it.cantidad),
        precio_compra: Number(it.precio_compra) || 0,
        precio_venta: Number(it.precio_venta) || 0,
        lote: it.lote,
        fecha_vencimiento: it.fecha_vencimiento || null,
      })),
    });
    $q.notify({ type: 'positive', message: `Compra #${data.id} registrada`, position: 'top' });
    if (imprimirAlGuardar.value) {
      const r = await api.get<{ compra: Compra; detalles: DetalleCompra[] }>(`/compras/${data.id}`);
      imprimirCompra(r.data.compra, r.data.detalles);
    }
    await router.push({ path: '/compras', query: sucursal.query.value });
  } catch (error) {
    $q.notify({
      type: 'negative',
      message: mensajeError(error, 'Error al guardar'),
      position: 'top',
    });
  } finally {
    guardando.value = false;
  }
}

// Viene de Productos → "Agregar compra": ese producto entra ya en la compra
async function agregarDesdeQuery() {
  const id = Number(route.query.producto);
  if (!(id > 0)) return;
  try {
    const { data } = await api.get<{ producto: Producto }>(`/productos/${id}`, {
      params: sucursal.params.value,
    });
    agregar(data.producto);
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error, 'No se pudo cargar el producto') });
  }
  // al recargar no se vuelve a agregar (sigue en la misma sucursal)
  void router.replace({ path: '/compras/nueva', query: sucursal.query.value });
}

onMounted(() => {
  void buscarProductos();
  void cargarProveedores();
  void agregarDesdeQuery();
});
</script>

<style scoped>
.foto-ampliable {
  cursor: zoom-in;
}
.foto-ampliable:hover {
  border-color: var(--q-primary);
}
.foto-grande {
  width: 520px;
  max-width: 92vw;
}
.foto-grande img {
  display: block;
  width: 100%;
  max-height: 75vh;
  object-fit: contain;
  background: #fff;
}
.panel {
  height: calc(100vh - 54px - 52px);
  min-height: 420px;
}
.tarjeta {
  border-radius: 8px;
  border-color: var(--rosa-100);
}
.buscador :deep(.q-field__control),
.buscador :deep(.q-field__marginal) {
  height: 32px;
  min-height: 32px;
}
.item-producto {
  min-height: 38px;
  padding: 2px 8px;
}
.item-producto--en {
  background: var(--rosa-50);
  box-shadow: inset 3px 0 0 var(--q-primary);
}
.nombre {
  font-weight: 600;
  font-size: 12.5px;
  line-height: 1.2;
}
.datos {
  font-size: 10.5px;
  color: #8a6b79;
  line-height: 1.2;
}
.unidad {
  font-weight: 600;
  color: #7d3150;
}
.precios-item {
  font-size: 11.5px;
  line-height: 1.3;
  padding-left: 6px;
}
.stock {
  padding: 0 6px;
  border-radius: 99px;
  font-size: 10.5px;
  font-weight: 700;
}
.stock--si {
  background: #e8f5e9;
  color: #2e7d32;
}
.stock--no {
  background: #eeeeee;
  color: #9e9e9e;
}
.detalle {
  table-layout: fixed;
  width: 100%;
}
.detalle thead th {
  position: sticky;
  top: 0;
  z-index: 1;
  background: var(--rosa-50);
  color: #7d3150;
  text-transform: uppercase;
  font-size: 10.5px;
  font-weight: 700;
  padding: 4px 6px;
}
.detalle td {
  padding: 2px 6px !important;
  height: auto !important;
  font-size: 12px;
  vertical-align: middle;
}
.celda-nombre {
  overflow: hidden;
}
.fila-principal td {
  border-bottom: 0 !important;
  padding-top: 4px !important;
}
.fila-lote td {
  padding-top: 0 !important;
  padding-bottom: 4px !important;
}
.sin-scroll-x :deep(.q-scrollarea__bar--h),
.sin-scroll-x :deep(.q-scrollarea__thumb--h) {
  display: none;
}
/* sin flechitas en los number: más espacio para el precio */
.celda-input::-webkit-outer-spin-button,
.celda-input::-webkit-inner-spin-button {
  -webkit-appearance: none;
  margin: 0;
}
.celda-input[type='number'] {
  -moz-appearance: textfield;
}
.celda-input {
  width: 100%;
  height: 24px;
  padding: 0 4px;
  border: 1px solid #e2c9d4;
  border-radius: 4px;
  font-size: 12px;
  text-align: right;
  background: #fff;
  outline: none;
}
.celda-input:focus {
  border-color: var(--q-primary);
  box-shadow: 0 0 0 2px rgba(194, 82, 127, 0.15);
}
/* Subtotal editable: en negrita, como el total de la fila */
.celda-subtotal {
  font-weight: 700;
  background: #fdf7fa;
}
.celda-input.error {
  border-color: var(--q-negative);
}
.celda-input.lote {
  width: 110px;
  text-align: left;
}
.celda-input.fecha {
  width: 130px;
  text-align: left;
}
.totales {
  background: var(--rosa-50);
}
@media (max-width: 1023px) {
  .panel {
    height: auto;
  }
  .panel :deep(.q-scrollarea) {
    height: 340px;
  }
}
</style>
