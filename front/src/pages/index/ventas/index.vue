<template>
  <q-page class="q-pa-sm">
    <div class="row items-center q-col-gutter-xs q-mb-xs">
      <div class="col-auto row items-center q-mr-sm">
        <q-icon name="point_of_sale" color="primary" size="22px" class="q-mr-xs" />
        <span class="text-subtitle1 text-weight-bold">Ventas</span>
      </div>
      <!-- Sucursal: por defecto la del usuario; "Todas" para ver el total -->
      <div class="col-auto">
        <q-select
          v-model="sucursalId"
          :options="opcionesSucursal"
          option-value="id"
          option-label="nombre"
          emit-value
          map-options
          dense
          outlined
          bg-color="white"
          class="campo-sucursal"
        >
          <template #prepend><q-icon name="store" size="18px" color="primary" /></template>
        </q-select>
      </div>
      <div class="col-auto">
        <q-input v-model="desde" type="date" dense outlined bg-color="white" class="campo-fecha">
          <template #prepend><span class="text-caption text-grey-7">Desde</span></template>
        </q-input>
      </div>
      <div class="col-auto">
        <q-input v-model="hasta" type="date" dense outlined bg-color="white" class="campo-fecha">
          <template #prepend><span class="text-caption text-grey-7">Hasta</span></template>
        </q-input>
      </div>
      <div class="col-auto">
        <q-input
          v-model="filtro"
          placeholder="Buscar…"
          dense
          outlined
          clearable
          bg-color="white"
          style="width: 160px"
        >
          <template #prepend><q-icon name="search" size="18px" /></template>
        </q-input>
      </div>
      <div class="col-auto">
        <q-btn-toggle
          v-model="tipoFiltro"
          no-caps
          unelevated
          dense
          toggle-color="primary"
          color="white"
          text-color="grey-8"
          size="sm"
          class="tipo-toggle"
          :options="[
            { label: `Todo (${ventas.length})`, value: 'TODO' },
            { label: 'Ventas', value: 'VENTA' },
            { label: 'Ingresos', value: 'INGRESO' },
            { label: 'Egresos', value: 'EGRESO' },
          ]"
        />
      </div>
      <q-space />
      <div class="col-auto row items-center q-gutter-xs">
        <q-btn flat round dense size="sm" color="grey-7" icon="refresh" @click="cargar">
          <q-tooltip>Actualizar</q-tooltip>
        </q-btn>
        <q-btn
          unelevated
          dense
          no-caps
          size="sm"
          color="green-8"
          icon="description"
          label="Excel"
          class="q-px-sm"
          :disable="!ventas.length"
          :loading="exportando"
          @click="exportarExcel"
        >
          <q-tooltip>Exportar a Excel lo que se ve (fechas y filtro)</q-tooltip>
        </q-btn>
        <q-btn
          v-if="auth.can('Registrar Ingresos')"
          outline
          dense
          no-caps
          size="sm"
          color="positive"
          icon="south_west"
          label="Ingreso"
          class="q-px-sm"
          @click="abrirMovimiento('INGRESO')"
        />
        <q-btn
          v-if="auth.can('Registrar Egresos')"
          outline
          dense
          no-caps
          size="sm"
          color="negative"
          icon="north_east"
          label="Egreso"
          class="q-px-sm"
          @click="abrirMovimiento('EGRESO')"
        />
        <q-btn
          v-if="auth.can('Crear Ventas')"
          unelevated
          dense
          no-caps
          size="sm"
          color="primary"
          label="Nueva venta"
          icon="point_of_sale"
          class="q-px-sm"
          to="/ventas/nueva"
        />
      </div>
    </div>

    <!-- Resumen: ventas + ingresos − egresos = saldo -->
    <div class="resumenes q-mb-xs">
      <div class="resumen">
        <span class="resumen__label">
          <q-icon name="point_of_sale" color="green-8" /> Ventas ({{ cuenta('VENTA') }})
        </span>
        <b class="text-green-8">{{ bs(suma('VENTA')) }}</b>
      </div>
      <div class="resumen">
        <span class="resumen__label">
          <q-icon name="south_west" color="blue-8" /> Ingresos ({{ cuenta('INGRESO') }})
        </span>
        <b class="text-blue-8">{{ bs(suma('INGRESO')) }}</b>
      </div>
      <div class="resumen">
        <span class="resumen__label">
          <q-icon name="north_east" color="negative" /> Egresos ({{ cuenta('EGRESO') }})
        </span>
        <b class="text-negative">− {{ bs(suma('EGRESO')) }}</b>
      </div>
      <div class="resumen resumen--saldo">
        <span class="resumen__label">
          <q-icon name="account_balance_wallet" color="primary" /> Saldo en caja
        </span>
        <b class="text-primary">{{ bs(neto('total')) }}</b>
        <span class="text-caption text-grey-7">
          Efectivo {{ bs(neto('monto_efectivo')) }} · QR {{ bs(neto('monto_qr')) }}
        </span>
      </div>
    </div>

    <q-table
      :rows="filas"
      :columns="columnas"
      row-key="id"
      flat
      bordered
      dense
      class="tabla tabla--fija"
      table-header-class="tabla-header"
      :rows-per-page-options="[0]"
      hide-bottom
      virtual-scroll
      :virtual-scroll-item-size="30"
      :filter="filtro ?? ''"
      :loading="cargando"
      no-data-label="No hay movimientos en estas fechas"
    >
      <template #body-cell-acciones="props">
        <q-td :props="props">
          <BtnOpciones :acciones="accionesDe(props.row)" />
        </q-td>
      </template>
      <template #body-cell-tipo="props">
        <q-td :props="props">
          <q-badge rounded :color="TIPOS[props.row.tipo as TipoMovimiento].color">
            <q-icon
              :name="TIPOS[props.row.tipo as TipoMovimiento].icon"
              size="12px"
              class="q-mr-xs"
            />
            {{ TIPOS[props.row.tipo as TipoMovimiento].label }}
          </q-badge>
        </q-td>
      </template>
      <template #body-cell-cliente="props">
        <q-td :props="props">
          <div v-if="props.row.tipo === 'VENTA'">{{ props.row.cliente }}</div>
          <div v-else style="line-height: 1.15">
            <div class="text-weight-medium">{{ props.row.concepto }}</div>
            <div v-if="props.row.cliente !== 'S/N'" class="text-caption text-grey-7">
              {{ props.row.tipo === 'INGRESO' ? 'De' : 'A' }}: {{ props.row.cliente }}
            </div>
          </div>
        </q-td>
      </template>
      <template #body-cell-total="props">
        <q-td
          :props="props"
          class="text-weight-bold"
          :class="props.row.tipo === 'EGRESO' ? 'text-negative' : ''"
        >
          {{ props.row.tipo === 'EGRESO' ? '− ' : '' }}{{ bs(props.row.total) }}
        </q-td>
      </template>
      <template #body-cell-tipo_pago="props">
        <q-td :props="props">
          <q-badge rounded outline :color="colorPago[props.row.tipo_pago as TipoPago]">
            {{ props.row.tipo_pago }}
          </q-badge>
        </q-td>
      </template>
      <template #body-cell-estado="props">
        <q-td :props="props">
          <q-badge
            rounded
            class="text-weight-bold"
            :color="props.row.estado === 'ACTIVO' ? 'green-1' : 'red-1'"
            :text-color="props.row.estado === 'ACTIVO' ? 'positive' : 'negative'"
          >
            {{ props.row.estado === 'ACTIVO' ? 'Activo' : 'Anulado' }}
          </q-badge>
        </q-td>
      </template>
    </q-table>

    <!-- El ingreso/egreso queda en la sucursal elegida (con "Todas", en la del menú) -->
    <MovimientoDialog
      v-model="dialogoMovimiento"
      :tipo="tipoMovimiento"
      :sucursal-id="sucursalId || sucursal.id.value"
      @guardado="cargar"
    />

    <!-- Detalle -->
    <q-dialog v-model="dialogo" :maximized="$q.screen.lt.sm">
      <q-card class="dialogo-card">
        <q-card-section class="row items-center q-py-sm bg-primary text-white">
          <q-icon name="receipt_long" size="20px" class="q-mr-sm" />
          <span class="text-subtitle1 text-weight-bold">Venta #{{ actual?.id }}</span>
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
            label="Imprimir recibo"
            :disable="cargandoDetalle"
            @click="actual && imprimirVenta(actual, detalles)"
          />
          <q-btn icon="close" flat round dense v-close-popup />
        </q-card-section>
        <q-card-section v-if="actual">
          <div class="row q-col-gutter-sm q-mb-md">
            <div class="col-6 col-sm-3">
              <div class="text-caption text-grey-7">Fecha</div>
              <div>{{ fechaHora(actual.created_at) }}</div>
            </div>
            <div class="col-6 col-sm-3">
              <div class="text-caption text-grey-7">Cliente</div>
              <div>{{ actual.cliente }}</div>
              <div v-if="actual.cliente_ci_nit" class="text-caption text-grey-7">
                CI/NIT {{ actual.cliente_ci_nit }}
              </div>
            </div>
            <div class="col-6 col-sm-3">
              <div class="text-caption text-grey-7">Pago</div>
              <div>
                {{ actual.tipo_pago }}
                <span v-if="actual.tipo_pago === 'MIXTO'" class="text-caption text-grey-7">
                  (Efectivo {{ bs(actual.monto_efectivo) }} · QR {{ bs(actual.monto_qr) }})
                </span>
              </div>
            </div>
            <div class="col-6 col-sm-3">
              <div class="text-caption text-grey-7">Vendió</div>
              <div>{{ actual.usuario }}</div>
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
                <div class="row items-center no-wrap q-gutter-sm">
                  <ProductoFoto :imagen="props.row.imagen" size="34px" />
                  <div style="white-space: normal; line-height: 1.2">
                    <div>{{ props.row.producto }}</div>
                    <div class="text-caption text-grey-7">{{ props.row.unidad }}</div>
                  </div>
                </div>
              </q-td>
            </template>
          </q-table>
          <div class="text-right text-h6 q-mt-sm">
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
import { bs, fecha, hoyISO } from '@/utils/productos';
import { fechaHora } from '@/utils/formato';
import type { DetalleVenta, TipoMovimiento, TipoPago, Venta } from '@/types/venta';
import { sucursalesDelUsuario, useSucursal } from '@/utils/sucursal';
import MovimientoDialog from '@/components/MovimientoDialog.vue';
import { exportarVentas } from '@/utils/excel';
import ProductoFoto from '@/components/ProductoFoto.vue';
import BtnOpciones, { type Accion } from '@/components/BtnOpciones.vue';
import { imprimirVenta } from '@/utils/ticket';
import { useRouter } from 'vue-router';

const $q = useQuasar();
const auth = useAuthStore();

// Sucursal: la del menú (o la del usuario); 0 = todas (solo con "Todas las Sucursales")
const sucursal = useSucursal();
const sucursalId = ref<number>(sucursal.id.value);
watch(sucursal.id, (id) => (sucursalId.value = id)); // otra sucursal desde el menú
const opcionesSucursal = computed(() => {
  const lista = sucursalesDelUsuario();
  return auth.can('Todas las Sucursales') ? [{ id: 0, nombre: 'Todas' }, ...lista] : lista;
});
const nombreSucursalFiltro = computed(
  () => opcionesSucursal.value.find((s) => s.id === sucursalId.value)?.nombre ?? 'Todas',
);
const router = useRouter();

const desde = ref(hoyISO());
const hasta = ref(hoyISO());
const filtro = ref<string | null>('');
const ventas = ref<Venta[]>([]);
const cargando = ref(false);

const dialogo = ref(false);
const actual = ref<Venta | null>(null);
const detalles = ref<DetalleVenta[]>([]);
const cargandoDetalle = ref(false);

const colorPago: Record<TipoPago, string> = {
  EFECTIVO: 'positive',
  QR: 'info',
  MIXTO: 'purple',
};

const TIPOS: Record<TipoMovimiento, { label: string; color: string; icon: string }> = {
  VENTA: { label: 'Venta', color: 'green-8', icon: 'point_of_sale' },
  INGRESO: { label: 'Ingreso', color: 'blue-8', icon: 'south_west' },
  EGRESO: { label: 'Egreso', color: 'negative', icon: 'north_east' },
};

// Filtro por tipo (los totales de arriba siempre cuentan todo lo activo)
const tipoFiltro = ref<'TODO' | TipoMovimiento>('TODO');
const filas = computed(() =>
  tipoFiltro.value === 'TODO'
    ? ventas.value
    : ventas.value.filter((v) => v.tipo === tipoFiltro.value),
);

const activas = computed(() => ventas.value.filter((v) => v.estado === 'ACTIVO'));
const deTipo = (tipo: TipoMovimiento) => activas.value.filter((v) => v.tipo === tipo);
const cuenta = (tipo: TipoMovimiento) => deTipo(tipo).length;
const suma = (tipo: TipoMovimiento, campo: 'total' | 'monto_efectivo' | 'monto_qr' = 'total') =>
  deTipo(tipo).reduce((s, v) => s + v[campo], 0);
// Ventas + ingresos − egresos
const neto = (campo: 'total' | 'monto_efectivo' | 'monto_qr') =>
  suma('VENTA', campo) + suma('INGRESO', campo) - suma('EGRESO', campo);

// Ingreso / egreso
const dialogoMovimiento = ref(false);
const tipoMovimiento = ref<'INGRESO' | 'EGRESO'>('INGRESO');
function abrirMovimiento(tipo: 'INGRESO' | 'EGRESO') {
  tipoMovimiento.value = tipo;
  dialogoMovimiento.value = true;
}

// Excel de lo que se ve (rango de fechas + filtro por tipo)
const exportando = ref(false);
async function exportarExcel() {
  exportando.value = true;
  try {
    await exportarVentas(filas.value, {
      desde: desde.value,
      hasta: hasta.value,
      usuario: auth.user?.nombre ?? '',
      sucursal: nombreSucursalFiltro.value,
    });
  } catch (error) {
    avisar('negative', mensajeError(error, 'No se pudo generar el Excel'));
  } finally {
    exportando.value = false;
  }
}

const columnas: QTableColumn<Venta>[] = [
  { name: 'acciones', label: '', field: 'id', align: 'left' },
  { name: 'id', label: 'N°', field: 'id', align: 'left', sortable: true },
  { name: 'tipo', label: 'Tipo', field: 'tipo', align: 'left', sortable: true },
  {
    name: 'fecha',
    label: 'Fecha',
    field: 'created_at',
    format: (v: string) => fechaHora(v),
    align: 'left',
    sortable: true,
  },
  {
    name: 'cliente',
    label: 'Cliente / Concepto',
    field: (v) => `${v.cliente} ${v.concepto ?? ''}`,
    align: 'left',
    sortable: true,
  },
  {
    name: 'items',
    label: 'Productos',
    field: 'items',
    format: (n: number, v: Venta) => (v.tipo === 'VENTA' ? String(n) : '—'),
    align: 'right',
  },
  { name: 'tipo_pago', label: 'Pago', field: 'tipo_pago', align: 'left', sortable: true },
  {
    name: 'efectivo',
    label: 'Efectivo',
    field: 'monto_efectivo',
    format: (v: number) => bs(v),
    align: 'right',
  },
  { name: 'qr', label: 'QR', field: 'monto_qr', format: (v: number) => bs(v), align: 'right' },
  {
    name: 'total',
    label: 'Total',
    field: 'total',
    format: (v: number) => bs(v),
    align: 'right',
    sortable: true,
    classes: 'text-weight-bold',
  },
  { name: 'usuario', label: 'Usuario', field: 'usuario', align: 'left' },
  {
    name: 'sucursal',
    label: 'Sucursal',
    field: 'sucursal',
    format: (v: string | null) => v ?? 'Sin sucursal',
    align: 'left',
    sortable: true,
  },
  { name: 'estado', label: 'Estado', field: 'estado', align: 'left' },
];

const columnasDetalle: QTableColumn<DetalleVenta>[] = [
  { name: 'producto', label: 'Producto', field: 'producto', align: 'left' },
  {
    name: 'lote',
    label: 'Lote',
    field: (d) => (d.detalle_compra_id === null ? 'Sin stock' : (d.lote ?? '—')),
    align: 'left',
  },
  {
    name: 'vence',
    label: 'Vence',
    field: 'fecha_vencimiento',
    format: (v: string | null) => fecha(v),
    align: 'left',
  },
  { name: 'cantidad', label: 'Cant.', field: 'cantidad', align: 'right' },
  {
    name: 'pv',
    label: 'Precio',
    field: 'precio_venta',
    format: (v: number) => bs(v),
    align: 'right',
  },
  {
    name: 'subtotal',
    label: 'Subtotal',
    field: 'subtotal',
    format: (v: number) => bs(v),
    align: 'right',
    classes: 'text-weight-bold',
  },
];

// Opciones de cada venta (botón a la izquierda)
function accionesDe(v: Venta): Accion[] {
  // Ingresos y egresos no tienen productos: solo se pueden anular
  if (v.tipo !== 'VENTA') {
    return auth.can('Anular Ventas') && v.estado === 'ACTIVO'
      ? [
          {
            label: v.tipo === 'INGRESO' ? 'Anular ingreso' : 'Anular egreso',
            icon: 'block',
            color: 'negative',
            fn: () => anular(v),
          },
        ]
      : [];
  }
  const acciones: Accion[] = [
    { label: 'Ver detalle', icon: 'visibility', fn: () => void ver(v) },
    { label: 'Imprimir recibo', icon: 'print', color: 'primary', fn: () => void imprimir(v) },
  ];
  // Una venta no se edita: se anula y se hace otra con los mismos datos
  if (auth.can('Anular Ventas') && auth.can('Crear Ventas') && v.estado === 'ACTIVO') {
    acciones.push({
      label: 'Corregir (anular y rehacer)',
      icon: 'edit_note',
      color: 'warning',
      fn: () => rehacer(v),
    });
  }
  if (auth.can('Anular Ventas') && v.estado === 'ACTIVO') {
    acciones.push({ label: 'Anular venta', icon: 'block', color: 'negative', fn: () => anular(v) });
  }
  return acciones;
}

async function imprimir(v: Venta) {
  try {
    const { data } = await api.get<{ venta: Venta; detalles: DetalleVenta[] }>(`/ventas/${v.id}`);
    imprimirVenta(data.venta, data.detalles);
  } catch (error) {
    avisar('negative', mensajeError(error));
  }
}

// Las ventas no se modifican: se anula esta y se abre una nueva con lo mismo cargado
function rehacer(v: Venta) {
  $q.dialog({
    title: 'Corregir venta',
    message: `Las ventas no se modifican. La venta <b>#${v.id}</b> por <b>${bs(v.total)}</b> se <b>anulará</b> (los productos vuelven al stock) y se abrirá una <b>venta nueva</b> con los mismos productos, precios y cliente para que la corrijas y cobres de nuevo.<br><br><span style="color:#c62828">Si no llegas a cobrar la nueva, la original igual queda anulada.</span>`,
    html: true,
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Anular y rehacer', color: 'warning', unelevated: true },
  }).onOk(() => {
    api
      .put(`/ventas/${v.id}/anular`)
      // La corrección se vende en la misma sucursal que la venta original
      .then(() =>
        router.push({
          path: '/ventas/nueva',
          query: {
            rehacer: String(v.id),
            sucursal: String(v.sucursal_id ?? sucursal.id.value),
          },
        }),
      )
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

function avisar(tipo: 'positive' | 'negative', message: string) {
  $q.notify({ type: tipo, message, position: 'top' });
}

async function cargar() {
  cargando.value = true;
  try {
    ventas.value = (
      await api.get<Venta[]>('/ventas', {
        params: {
          desde: desde.value,
          hasta: hasta.value,
          sucursal_id: sucursalId.value || undefined,
        },
      })
    ).data;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargando.value = false;
  }
}

watch([desde, hasta, sucursalId], () => {
  if (desde.value && hasta.value) void cargar();
});

async function ver(v: Venta) {
  actual.value = v;
  detalles.value = [];
  dialogo.value = true;
  cargandoDetalle.value = true;
  try {
    const { data } = await api.get<{ venta: Venta; detalles: DetalleVenta[] }>(`/ventas/${v.id}`);
    actual.value = data.venta;
    detalles.value = data.detalles;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargandoDetalle.value = false;
  }
}

function anular(v: Venta) {
  const nombre = TIPOS[v.tipo].label.toLowerCase();
  const mensaje =
    v.tipo === 'VENTA'
      ? `¿Anular la venta <b>#${v.id}</b> por <b>${bs(v.total)}</b>? Los productos vuelven al stock.`
      : `¿Anular el ${nombre} <b>#${v.id}</b> "${v.concepto ?? ''}" por <b>${bs(v.total)}</b>?`;
  $q.dialog({
    title: `Anular ${nombre}`,
    message: mensaje,
    html: true,
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Anular', color: 'negative', unelevated: true },
  }).onOk(() => {
    api
      .put<{ message: string }>(`/ventas/${v.id}/anular`)
      .then((r) => {
        avisar('positive', r.data.message);
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

onMounted(() => {
  void cargar();
});
</script>

<style scoped>
.tabla {
  border-radius: 12px;
  border-color: var(--rosa-100);
}
.tabla :deep(.tabla-header) {
  background: var(--rosa-50);
  color: #7d3150;
  text-transform: uppercase;
}
.tabla :deep(th),
.tabla :deep(td) {
  font-size: 12px;
  padding: 2px 6px;
  height: 28px;
  white-space: nowrap;
}
.tabla :deep(.q-badge) {
  font-size: 10.5px;
  padding: 1px 6px;
}
/* La tabla no alarga la página: altura de la pantalla, scroll adentro */
.tabla--fija {
  height: calc(100vh - 150px);
  min-height: 300px;
}
.tabla--fija :deep(thead tr th) {
  position: sticky;
  top: 0;
  z-index: 1;
}
.resumenes {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 4px;
}
.resumen {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 2px 8px;
  border: 1px solid var(--rosa-100);
  border-radius: 8px;
  background: #fff;
  padding: 4px 10px;
  font-size: 15px;
}
.resumen__label {
  font-size: 12px;
  color: #757575;
}
.resumen--saldo {
  background: var(--rosa-50);
  border-color: var(--rosa-200);
}
.tipo-toggle {
  border: 1px solid var(--rosa-100);
}
.campo-fecha {
  width: 175px;
}
.campo-sucursal {
  min-width: 170px;
}
.dialogo-card {
  width: min(96vw, 960px);
  max-width: 960px;
}
</style>
