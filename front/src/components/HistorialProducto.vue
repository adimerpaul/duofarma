<template>
  <!-- Historial de un producto: cuándo se compró y cuándo se vendió -->
  <q-dialog :model-value="modelValue" :maximized="$q.screen.lt.sm" @update:model-value="cerrar">
    <q-card class="dialogo-card column no-wrap">
      <q-card-section class="row items-center no-wrap q-py-xs bg-primary text-white">
        <ProductoFoto
          :imagen="datos?.producto.imagen ?? producto?.imagen"
          size="32px"
          class="q-mr-sm"
        />
        <div class="column" style="min-width: 0">
          <span class="text-subtitle2 text-weight-bold ellipsis">
            {{ datos?.producto.nombre ?? producto?.nombre }}
          </span>
          <span class="text-caption">
            Historial · Stock actual
            <b>{{ datos?.producto.stock ?? producto?.stock ?? 0 }}</b>
            {{ (datos?.producto.unidad ?? producto?.unidad ?? '').toLowerCase() }}
          </span>
        </div>
        <q-space />
        <q-btn icon="close" flat round dense size="sm" @click="cerrar(false)" />
      </q-card-section>

      <q-tabs
        v-model="tab"
        dense
        no-caps
        align="left"
        active-color="primary"
        indicator-color="primary"
        class="text-grey-8 bg-white"
      >
        <q-tab name="compras" icon="shopping_cart">
          <template #default>
            <span class="q-ml-xs">Compras</span>
            <q-badge v-if="datos?.compras" color="primary" class="q-ml-xs">{{
              datos.compras.length
            }}</q-badge>
          </template>
        </q-tab>
        <q-tab name="ventas" icon="point_of_sale">
          <template #default>
            <span class="q-ml-xs">Ventas</span>
            <q-badge v-if="datos?.ventas" color="positive" class="q-ml-xs">{{
              datos.ventas.length
            }}</q-badge>
          </template>
        </q-tab>
      </q-tabs>
      <q-separator />

      <q-card-section class="col q-pa-sm scroll">
        <div v-if="cargando" class="row justify-center q-pa-lg">
          <q-spinner size="32px" color="primary" />
        </div>

        <q-tab-panels v-else-if="datos" v-model="tab" animated keep-alive>
          <!-- COMPRAS -->
          <q-tab-panel name="compras" class="q-pa-none">
            <q-banner v-if="!datos.compras" dense rounded class="bg-grey-2 text-grey-8">
              No tienes permiso para ver compras ("Ver Compras").
            </q-banner>
            <template v-else>
              <div class="resumen row q-mb-xs">
                <div class="col">
                  <span class="text-grey-7">Comprado:</span> <b>{{ totalComprado }}</b> u.
                </div>
                <div class="col">
                  <span class="text-grey-7">Invertido:</span> <b>{{ bs(totalInvertido) }}</b>
                </div>
                <div class="col">
                  <span class="text-grey-7">Última compra:&nbsp;</span>
                  <b>{{ datos.compras[0] ? fecha(datos.compras[0].fecha) : '—' }}</b>
                </div>
              </div>
              <q-table
                :rows="datos.compras"
                :columns="columnasCompras"
                row-key="detalle_id"
                flat
                bordered
                dense
                class="tabla"
                table-header-class="tabla-header"
                :rows-per-page-options="[0]"
                hide-bottom
                no-data-label="Este producto todavía no se compró"
                :row-class="(r: CompraDeProducto) => (r.estado === 'ANULADO' ? 'anulada' : '')"
              >
                <template #body-cell-compra="props">
                  <q-td :props="props">
                    <div class="text-weight-bold">
                      #{{ props.row.compra_id }}
                      <q-badge
                        v-if="props.row.estado === 'ANULADO'"
                        color="negative"
                        class="q-ml-xs"
                        >ANULADA</q-badge
                      >
                    </div>
                    <div class="datos">{{ fechaHora(props.row.created_at) }}</div>
                  </q-td>
                </template>
                <template #body-cell-proveedor="props">
                  <q-td :props="props">
                    <div class="ellipsis">{{ props.row.proveedor || 'Sin proveedor' }}</div>
                    <div class="datos">
                      <template v-if="props.row.nro_factura"
                        >Fact. {{ props.row.nro_factura }} ·
                      </template>
                      {{ props.row.usuario }}
                      <template v-if="props.row.sucursal"> · {{ props.row.sucursal }}</template>
                    </div>
                  </q-td>
                </template>
                <template #body-cell-lote="props">
                  <q-td :props="props">
                    <div>{{ props.row.lote || '—' }}</div>
                    <div v-if="props.row.fecha_vencimiento" class="datos">
                      Vence {{ fecha(props.row.fecha_vencimiento) }}
                    </div>
                  </q-td>
                </template>
              </q-table>
            </template>
          </q-tab-panel>

          <!-- VENTAS -->
          <q-tab-panel name="ventas" class="q-pa-none">
            <q-banner v-if="!datos.ventas" dense rounded class="bg-grey-2 text-grey-8">
              No tienes permiso para ver ventas ("Ver Ventas").
            </q-banner>
            <template v-else>
              <div class="resumen row q-mb-xs">
                <div class="col">
                  <span class="text-grey-7">Vendido:</span> <b>{{ totalVendido }}</b> u.
                </div>
                <div class="col">
                  <span class="text-grey-7">Ingresó:</span> <b>{{ bs(totalVentas) }}</b>
                </div>
                <div class="col">
                  <span class="text-grey-7">Ganancia:&nbsp;</span>
                  <b :class="gananciaVentas >= 0 ? 'text-positive' : 'text-negative'">{{
                    bs(gananciaVentas)
                  }}</b>
                </div>
                <div class="col">
                  <span class="text-grey-7">Última venta:&nbsp;</span>
                  <b>{{ datos.ventas[0] ? fecha(datos.ventas[0].fecha) : '—' }}</b>
                </div>
              </div>
              <q-table
                :rows="datos.ventas"
                :columns="columnasVentas"
                row-key="venta_id"
                flat
                bordered
                dense
                class="tabla"
                table-header-class="tabla-header"
                :rows-per-page-options="[0]"
                hide-bottom
                no-data-label="Este producto todavía no se vendió"
                :row-class="(r: VentaDeProducto) => (r.estado === 'ANULADO' ? 'anulada' : '')"
              >
                <template #body-cell-venta="props">
                  <q-td :props="props">
                    <div class="text-weight-bold">
                      #{{ props.row.venta_id }}
                      <q-badge
                        v-if="props.row.estado === 'ANULADO'"
                        color="negative"
                        class="q-ml-xs"
                        >ANULADA</q-badge
                      >
                    </div>
                    <div class="datos">{{ fechaHora(props.row.created_at) }}</div>
                  </q-td>
                </template>
                <template #body-cell-cliente="props">
                  <q-td :props="props">
                    <div class="ellipsis">{{ props.row.cliente }}</div>
                    <div class="datos">
                      {{ props.row.usuario }}
                      <template v-if="props.row.sucursal"> · {{ props.row.sucursal }}</template>
                    </div>
                  </q-td>
                </template>
              </q-table>
            </template>
          </q-tab-panel>
        </q-tab-panels>
      </q-card-section>
    </q-card>
  </q-dialog>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useQuasar, type QTableColumn } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { bs, fecha } from '@/utils/productos';
import { fechaHora } from '@/utils/formato';
import type {
  CompraDeProducto,
  HistorialProducto,
  Producto,
  VentaDeProducto,
} from '@/types/producto';
import ProductoFoto from '@/components/ProductoFoto.vue';

const props = defineProps<{
  modelValue: boolean;
  producto: Producto | null;
  tabInicial?: 'compras' | 'ventas';
}>();
const emit = defineEmits<{ 'update:modelValue': [valor: boolean] }>();

const $q = useQuasar();
const tab = ref<'compras' | 'ventas'>('compras');
const datos = ref<HistorialProducto | null>(null);
const cargando = ref(false);

function cerrar(valor: boolean) {
  emit('update:modelValue', valor);
}

async function cargar(id: number) {
  datos.value = null;
  cargando.value = true;
  try {
    datos.value = (await api.get<HistorialProducto>(`/productos/${id}/historial`)).data;
    // Si no puede ver compras, abre directo en ventas
    if (!datos.value.compras && datos.value.ventas) tab.value = 'ventas';
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    cargando.value = false;
  }
}

watch(
  () => [props.modelValue, props.producto?.id] as const,
  ([abierto, id]) => {
    if (abierto && id) {
      tab.value = props.tabInicial ?? 'compras';
      void cargar(id);
    }
  },
  { immediate: true },
);

// ── Resúmenes (sin contar lo anulado) ──
const comprasActivas = computed(() =>
  (datos.value?.compras ?? []).filter((c) => c.estado === 'ACTIVO'),
);
const ventasActivas = computed(() =>
  (datos.value?.ventas ?? []).filter((v) => v.estado === 'ACTIVO'),
);
const totalComprado = computed(() => comprasActivas.value.reduce((s, c) => s + c.cantidad, 0));
const totalInvertido = computed(() => comprasActivas.value.reduce((s, c) => s + c.subtotal, 0));
const totalVendido = computed(() => ventasActivas.value.reduce((s, v) => s + v.cantidad, 0));
const totalVentas = computed(() => ventasActivas.value.reduce((s, v) => s + v.subtotal, 0));
const gananciaVentas = computed(() =>
  ventasActivas.value.reduce((s, v) => s + v.subtotal - v.costo, 0),
);

const n2 = (v: number) => v.toFixed(2);

const columnasCompras: QTableColumn<CompraDeProducto>[] = [
  { name: 'compra', label: 'Compra', field: 'compra_id', align: 'left', sortable: true },
  {
    name: 'fecha',
    label: 'Fecha',
    field: 'fecha',
    format: (v: string) => fecha(v),
    align: 'left',
    sortable: true,
  },
  { name: 'proveedor', label: 'Proveedor', field: 'proveedor', align: 'left' },
  {
    name: 'cantidad',
    label: 'Cant.',
    field: 'cantidad',
    align: 'right',
    classes: 'text-weight-bold',
  },
  { name: 'vendida', label: 'Vendido', field: 'cantidad_vendida', align: 'right' },
  { name: 'pc', label: 'P. compra', field: 'precio_compra', format: n2, align: 'right' },
  { name: 'pv', label: 'P. venta', field: 'precio_venta', format: n2, align: 'right' },
  {
    name: 'subtotal',
    label: 'Subtotal',
    field: 'subtotal',
    format: n2,
    align: 'right',
    classes: 'text-weight-bold',
  },
  { name: 'lote', label: 'Lote', field: 'lote', align: 'left' },
];

const columnasVentas: QTableColumn<VentaDeProducto>[] = [
  { name: 'venta', label: 'Venta', field: 'venta_id', align: 'left', sortable: true },
  {
    name: 'fecha',
    label: 'Fecha',
    field: 'fecha',
    format: (v: string) => fecha(v),
    align: 'left',
    sortable: true,
  },
  { name: 'cliente', label: 'Cliente', field: 'cliente', align: 'left' },
  {
    name: 'cantidad',
    label: 'Cant.',
    field: 'cantidad',
    align: 'right',
    classes: 'text-weight-bold',
  },
  { name: 'pv', label: 'P. venta', field: 'precio_venta', format: n2, align: 'right' },
  {
    name: 'subtotal',
    label: 'Total',
    field: 'subtotal',
    format: n2,
    align: 'right',
    classes: 'text-weight-bold',
  },
  {
    name: 'ganancia',
    label: 'Ganancia',
    field: (r) => r.subtotal - r.costo,
    format: n2,
    align: 'right',
    classes: 'text-positive',
  },
];
</script>

<style scoped>
.dialogo-card {
  width: min(96vw, 920px);
  max-width: 920px;
  height: min(86vh, 640px);
}
.resumen {
  background: var(--rosa-50);
  border-radius: 8px;
  padding: 4px 10px;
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
  position: sticky;
  top: 0;
  z-index: 1;
}
.tabla :deep(tbody td) {
  padding: 2px 8px;
  height: auto;
  font-size: 12.5px;
}
.tabla :deep(tr.anulada td) {
  color: #9e9e9e;
  text-decoration: line-through;
}
.datos {
  font-size: 11px;
  color: #8a6b79;
  line-height: 1.2;
}
@media (max-width: 599px) {
  .dialogo-card {
    width: 100%;
    max-width: none;
    height: 100%;
  }
}
</style>
