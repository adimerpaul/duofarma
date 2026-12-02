<template>
  <q-page class="q-pa-sm">
    <div class="row items-center q-gutter-xs q-mb-xs">
      <div class="text-subtitle1 text-weight-bold q-mr-sm">
        Compras ·
        <span class="text-weight-bold" :style="{ color: sucursal.color.value }">{{
          sucursal.nombre.value
        }}</span>
      </div>
      <q-input v-model="desde" type="date" dense outlined bg-color="white" class="campo-fecha" />
      <span class="text-grey-7">a</span>
      <q-input v-model="hasta" type="date" dense outlined bg-color="white" class="campo-fecha" />
      <q-input
        v-model="filtro"
        placeholder="Buscar…"
        dense
        outlined
        clearable
        bg-color="white"
        class="buscador"
      >
        <template #prepend><q-icon name="search" size="18px" /></template>
      </q-input>
      <div class="resumen q-ml-sm">
        <span class="text-grey-7">{{ activas.length }} compras ·</span>
        <b class="text-primary q-ml-xs">{{ bs(totalActivas) }}</b>
      </div>
      <q-space />
      <q-btn-toggle
        v-model="ancho"
        dense
        no-caps
        unelevated
        size="sm"
        toggle-color="secondary"
        color="white"
        text-color="grey-8"
        :options="[
          { label: '80 mm', value: 80 },
          { label: '58 mm', value: 58 },
        ]"
      >
        <q-tooltip>Ancho del papel de la impresora</q-tooltip>
      </q-btn-toggle>
      <q-btn flat round dense size="sm" color="grey-7" icon="refresh" @click="cargar" />
      <q-btn
        v-if="auth.can('Crear Compras')"
        unelevated
        dense
        no-caps
        size="sm"
        color="primary"
        icon="add_shopping_cart"
        label="Nueva compra"
        class="q-px-sm"
        :to="{ path: '/compras/nueva', query: sucursal.query.value }"
      />
    </div>

    <q-table
      :rows="compras"
      :columns="columnas"
      row-key="id"
      flat
      bordered
      dense
      class="tabla"
      table-header-class="tabla-header"
      :rows-per-page-options="[0]"
      :filter="filtro ?? ''"
      :loading="cargando"
      no-data-label="No hay compras en estas fechas"
    >
      <template #body-cell-proveedor="props">
        <q-td :props="props">
          <div class="text-weight-bold ellipsis">{{ props.row.proveedor || 'SIN PROVEEDOR' }}</div>
          <div class="datos">
            <template v-if="props.row.nro_factura">Fact. {{ props.row.nro_factura }} · </template>
            {{ props.row.items }} productos · {{ props.row.usuario }}
          </div>
        </q-td>
      </template>
      <template #body-cell-estado="props">
        <q-td :props="props">
          <span class="estado" :class="props.row.estado === 'ACTIVO' ? 'estado--ok' : 'estado--no'">
            {{ props.row.estado === 'ACTIVO' ? 'Activa' : 'Anulada' }}
          </span>
        </q-td>
      </template>
      <template #body-cell-acciones="props">
        <q-td :props="props" class="acciones">
          <BtnOpciones :acciones="accionesDe(props.row)" />
        </q-td>
      </template>
    </q-table>

    <!-- Detalle -->
    <q-dialog v-model="dialogo" :maximized="$q.screen.lt.sm">
      <q-card class="dialogo-card">
        <q-card-section class="row items-center q-py-xs bg-primary text-white">
          <q-icon name="receipt_long" size="18px" class="q-mr-sm" />
          <span class="text-subtitle2 text-weight-bold">Compra #{{ actual?.id }}</span>
          <q-badge v-if="actual?.estado === 'ANULADO'" color="negative" class="q-ml-sm"
            >ANULADA</q-badge
          >
          <q-space />
          <q-btn
            v-if="actual"
            flat
            dense
            no-caps
            size="sm"
            icon="print"
            label="Imprimir"
            :disable="cargandoDetalle"
            @click="actual && imprimirCompra(actual, detalles, ancho)"
          />
          <q-btn icon="close" flat round dense size="sm" v-close-popup />
        </q-card-section>
        <q-card-section v-if="actual" class="q-pa-sm">
          <div class="cabecera row q-col-gutter-xs q-mb-sm">
            <div class="col-6 col-sm-3"><b>Fecha:</b> {{ fecha(actual.fecha) }}</div>
            <div class="col-6 col-sm-3">
              <b>Proveedor:</b> {{ actual.proveedor || '—' }}
              <span v-if="actual.proveedor_nit" class="text-grey-7">
                (NIT {{ actual.proveedor_nit }})</span
              >
            </div>
            <div class="col-6 col-sm-3"><b>Factura:</b> {{ actual.nro_factura || '—' }}</div>
            <div class="col-6 col-sm-3"><b>Registró:</b> {{ actual.usuario }}</div>
            <div v-if="actual.observacion" class="col-12">
              <b>Obs.:</b> {{ actual.observacion }}
            </div>
          </div>
          <q-table
            :rows="detalles"
            :columns="columnasDetalle"
            row-key="id"
            flat
            bordered
            dense
            class="tabla"
            table-header-class="tabla-header"
            :rows-per-page-options="[0]"
            hide-bottom
            :loading="cargandoDetalle"
          >
            <template #body-cell-producto="props">
              <q-td :props="props">
                <div class="row items-center no-wrap">
                  <ProductoFoto :imagen="props.row.imagen" size="26px" class="q-mr-sm" />
                  <div style="min-width: 0">
                    <div class="text-weight-bold ellipsis">{{ props.row.producto }}</div>
                    <div class="datos">
                      {{ props.row.unidad }}
                      <template v-if="props.row.lote"> · Lote {{ props.row.lote }}</template>
                      <template v-if="props.row.fecha_vencimiento">
                        · Vence {{ fecha(props.row.fecha_vencimiento) }}</template
                      >
                    </div>
                  </div>
                </div>
              </q-td>
            </template>
            <template #body-cell-porcentaje="props">
              <q-td :props="props" class="text-weight-bold text-positive">
                {{ porcentajeDe(props.row.precio_compra, props.row.precio_venta) }}
              </q-td>
            </template>
          </q-table>
          <div class="text-right text-subtitle1 q-mt-xs">
            Total: <b class="text-primary">{{ bs(actual.total) }}</b>
          </div>
        </q-card-section>
      </q-card>
    </q-dialog>
  </q-page>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useQuasar, type QTableColumn } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import { bs, fecha, gananciaDe, hoyISO, porcentajeDe } from '@/utils/productos';
import { anchoGuardado, guardarAncho, imprimirCompra, type AnchoPapel } from '@/utils/ticket';
import type { Compra, DetalleCompra } from '@/types/producto';
import ProductoFoto from '@/components/ProductoFoto.vue';
import BtnOpciones, { type Accion } from '@/components/BtnOpciones.vue';
import { useSucursal } from '@/utils/sucursal';

// Compras de la sucursal elegida en el menú (por defecto la del usuario)
const sucursal = useSucursal();

const $q = useQuasar();
const auth = useAuthStore();

const hace30 = new Date();
hace30.setDate(hace30.getDate() - 30);
const desde = ref(
  `${hace30.getFullYear()}-${String(hace30.getMonth() + 1).padStart(2, '0')}-${String(hace30.getDate()).padStart(2, '0')}`,
);
const hasta = ref(hoyISO());
const filtro = ref<string | null>('');
const compras = ref<Compra[]>([]);
const cargando = ref(false);
const ancho = ref<AnchoPapel>(anchoGuardado());
watch(ancho, (v) => guardarAncho(v));

const dialogo = ref(false);
const actual = ref<Compra | null>(null);
const detalles = ref<DetalleCompra[]>([]);
const cargandoDetalle = ref(false);

const activas = computed(() => compras.value.filter((c) => c.estado === 'ACTIVO'));
const totalActivas = computed(() => activas.value.reduce((s, c) => s + c.total, 0));

const columnas: QTableColumn<Compra>[] = [
  { name: 'acciones', label: '', field: 'id', align: 'left' },
  { name: 'id', label: 'N°', field: 'id', align: 'left', sortable: true },
  {
    name: 'fecha',
    label: 'Fecha',
    field: 'fecha',
    format: (v: string) => fecha(v),
    align: 'left',
    sortable: true,
  },
  {
    name: 'proveedor',
    label: 'Proveedor',
    field: (r) => `${r.proveedor ?? ''} ${r.nro_factura ?? ''} ${r.usuario ?? ''}`,
    align: 'left',
    sortable: true,
  },
  {
    name: 'total',
    label: 'Total',
    field: 'total',
    format: (v: number) => bs(v),
    align: 'right',
    sortable: true,
    classes: 'text-weight-bold',
  },
  { name: 'estado', label: 'Estado', field: 'estado', align: 'center' },
];

// Solo las acciones que el usuario tiene permitidas
function accionesDe(c: Compra): Accion[] {
  const acciones: Accion[] = [
    { label: 'Ver detalle', icon: 'visibility', fn: () => void ver(c) },
    { label: 'Imprimir', icon: 'print', color: 'primary', fn: () => void imprimir(c) },
  ];
  if (auth.can('Anular Compras') && c.estado === 'ACTIVO')
    acciones.push({ label: 'Anular', icon: 'block', color: 'negative', fn: () => anular(c) });
  return acciones;
}

const columnasDetalle: QTableColumn<DetalleCompra>[] = [
  { name: 'producto', label: 'Producto', field: 'producto', align: 'left' },
  { name: 'cantidad', label: 'Cant.', field: 'cantidad', align: 'right' },
  { name: 'vendida', label: 'Vend.', field: 'cantidad_vendida', align: 'right' },
  // Lo que queda del lote: se va restando con cada venta
  {
    name: 'queda',
    label: 'Queda',
    field: (r) => r.cantidad - r.cantidad_vendida,
    align: 'right',
    classes: (r) =>
      'text-weight-bold ' + (r.cantidad - r.cantidad_vendida > 0 ? 'text-positive' : 'text-grey-6'),
  },
  {
    name: 'pc',
    label: 'P. compra',
    field: 'precio_compra',
    format: (v: number) => v.toFixed(2),
    align: 'right',
  },
  {
    name: 'pv',
    label: 'P. venta',
    field: 'precio_venta',
    format: (v: number) => v.toFixed(2),
    align: 'right',
  },
  {
    name: 'ganancia',
    label: 'Gan.',
    field: (r) => gananciaDe(r.precio_compra, r.precio_venta),
    format: (v: number) => v.toFixed(2),
    align: 'right',
  },
  { name: 'porcentaje', label: '%', field: 'precio_venta', align: 'right' },
  {
    name: 'subtotal',
    label: 'Subtotal',
    field: 'subtotal',
    format: (v: number) => v.toFixed(2),
    align: 'right',
    classes: 'text-weight-bold',
  },
];

function avisar(tipo: 'positive' | 'negative', message: string) {
  $q.notify({ type: tipo, message, position: 'top', timeout: 1500 });
}

async function cargar() {
  cargando.value = true;
  try {
    compras.value = (
      await api.get<Compra[]>('/compras', {
        params: { desde: desde.value, hasta: hasta.value, ...sucursal.params.value },
      })
    ).data;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargando.value = false;
  }
}

watch([desde, hasta, sucursal.id], () => {
  if (desde.value && hasta.value) void cargar();
});

async function traer(id: number) {
  const { data } = await api.get<{ compra: Compra; detalles: DetalleCompra[] }>(`/compras/${id}`);
  return data;
}

async function ver(c: Compra) {
  actual.value = c;
  detalles.value = [];
  dialogo.value = true;
  cargandoDetalle.value = true;
  try {
    const data = await traer(c.id);
    actual.value = data.compra;
    detalles.value = data.detalles;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargandoDetalle.value = false;
  }
}

async function imprimir(c: Compra) {
  try {
    const data = await traer(c.id);
    imprimirCompra(data.compra, data.detalles, ancho.value);
  } catch (error) {
    avisar('negative', mensajeError(error));
  }
}

function anular(c: Compra) {
  $q.dialog({
    title: 'Anular compra',
    message: `¿Anular la compra <b>#${c.id}</b> por <b>${bs(c.total)}</b>? Su stock dejará de contar.`,
    html: true,
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Anular', color: 'negative', unelevated: true },
  }).onOk(() => {
    api
      .put(`/compras/${c.id}/anular`)
      .then(() => {
        avisar('positive', 'Compra anulada');
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

onMounted(cargar);
</script>

<style scoped>
.campo-fecha {
  width: 140px;
}
.buscador {
  width: 200px;
}
.campo-fecha :deep(.q-field__control),
.campo-fecha :deep(.q-field__marginal),
.buscador :deep(.q-field__control),
.buscador :deep(.q-field__marginal) {
  height: 32px;
  min-height: 32px;
}
.resumen {
  font-size: 12.5px;
}
.tabla {
  border-radius: 8px;
  border-color: var(--rosa-100);
}
.tabla :deep(.tabla-header) th {
  background: var(--rosa-50);
  color: #7d3150;
  font-size: 11px;
  font-weight: 700;
  text-transform: uppercase;
  padding: 4px 8px;
}
.tabla :deep(tbody td) {
  padding: 2px 8px;
  height: auto;
  font-size: 12.5px;
}
.datos {
  font-size: 11px;
  color: #8a6b79;
  line-height: 1.2;
}
.estado {
  padding: 1px 8px;
  border-radius: 99px;
  font-size: 11px;
  font-weight: 700;
}
.estado--ok {
  background: #e8f5e9;
  color: #2e7d32;
}
.estado--no {
  background: #ffebee;
  color: #c62828;
}
.acciones {
  white-space: nowrap;
  width: 1%;
}
.cabecera {
  font-size: 12.5px;
}
.dialogo-card {
  width: min(96vw, 960px);
  max-width: 960px;
}
</style>
