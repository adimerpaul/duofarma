<template>
  <q-page class="q-pa-sm">
    <div class="row items-center q-gutter-xs q-mb-xs">
      <q-icon
        :name="vencidos ? 'event_busy' : 'hourglass_bottom'"
        :color="vencidos ? 'negative' : 'warning'"
        size="22px"
      />
      <div class="text-subtitle1 text-weight-bold q-mr-sm">
        {{ vencidos ? 'Productos vencidos' : 'Productos por vencer' }} ·
        <span class="text-weight-bold" :style="{ color: sucursal.color.value }">{{
          sucursal.nombre.value
        }}</span>
      </div>
      <q-btn-toggle
        v-if="!vencidos"
        v-model="dias"
        dense
        no-caps
        unelevated
        size="sm"
        toggle-color="warning"
        color="white"
        text-color="grey-8"
        :options="[
          { label: '30 días', value: 30 },
          { label: '60 días', value: 60 },
          { label: '90 días', value: 90 },
          { label: '180 días', value: 180 },
        ]"
      />
      <q-input
        v-model="filtro"
        placeholder="Buscar producto, lote o proveedor…"
        dense
        outlined
        clearable
        bg-color="white"
        class="buscador"
      >
        <template #prepend><q-icon name="search" size="18px" /></template>
      </q-input>
      <q-space />
      <div class="resumen">
        <span class="text-grey-7">{{ lotes.length }} lotes · {{ unidades }} u. ·</span>
        <b :class="vencidos ? 'text-negative' : 'text-warning'" class="q-ml-xs">
          {{ bs(valor) }}
        </b>
        <span class="text-grey-7"> al costo</span>
      </div>
      <q-btn flat round dense size="sm" color="grey-7" icon="refresh" @click="cargar">
        <q-tooltip>Actualizar</q-tooltip>
      </q-btn>
    </div>

    <q-table
      :rows="lotes"
      :columns="columnas"
      row-key="detalle_id"
      flat
      bordered
      dense
      class="tabla"
      table-header-class="tabla-header"
      :rows-per-page-options="[0]"
      :filter="filtro ?? ''"
      :loading="cargando"
      :no-data-label="
        vencidos
          ? 'No hay productos vencidos con stock'
          : 'No hay productos por vencer en ese plazo'
      "
    >
      <template #body-cell-producto="props">
        <q-td :props="props" class="celda-producto">
          <div class="row items-center no-wrap">
            <ProductoFoto :imagen="props.row.imagen" size="30px" class="q-mr-sm" />
            <div class="col" style="min-width: 0">
              <div class="nombre ellipsis" :title="props.row.producto">
                {{ props.row.producto }}
              </div>
              <div class="datos ellipsis">
                <span class="unidad">{{ props.row.unidad }}</span>
                · Lote {{ props.row.lote || '—' }}
              </div>
            </div>
          </div>
        </q-td>
      </template>
      <template #body-cell-dias="props">
        <q-td :props="props">
          <span class="dias" :class="claseDias(props.row.dias)">{{
            textoDias(props.row.dias)
          }}</span>
        </q-td>
      </template>
      <template #body-cell-compra="props">
        <q-td :props="props">
          <div>#{{ props.row.compra_id }} · {{ fecha(props.row.fecha_compra) }}</div>
          <div class="datos ellipsis">{{ props.row.proveedor || 'Sin proveedor' }}</div>
        </q-td>
      </template>
    </q-table>
  </q-page>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useQuasar, type QTableColumn } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { bs, fecha } from '@/utils/productos';
import type { LoteVencimiento } from '@/types/producto';
import ProductoFoto from '@/components/ProductoFoto.vue';
import { useSucursal } from '@/utils/sucursal';

const props = defineProps<{ vencidos: boolean }>();

const $q = useQuasar();
const sucursal = useSucursal();
watch(sucursal.id, () => void cargar()); // otra sucursal desde el menú
const lotes = ref<LoteVencimiento[]>([]);
const cargando = ref(false);
const filtro = ref<string | null>('');
const dias = ref(Number(localStorage.getItem('diasPorVencerDuofarma')) || 90);
watch(dias, (v) => {
  localStorage.setItem('diasPorVencerDuofarma', String(v));
  void cargar();
});

const unidades = computed(() => lotes.value.reduce((s, l) => s + l.stock, 0));
const valor = computed(() => lotes.value.reduce((s, l) => s + l.valor, 0));

const columnas: QTableColumn<LoteVencimiento>[] = [
  {
    name: 'producto',
    label: 'Producto',
    field: (r) => `${r.producto} ${r.lote ?? ''} ${r.proveedor ?? ''}`,
    align: 'left',
    sortable: true,
  },
  {
    name: 'vence',
    label: 'Vence',
    field: 'fecha_vencimiento',
    format: (v: string) => fecha(v),
    align: 'left',
    sortable: true,
  },
  {
    name: 'dias',
    label: props.vencidos ? 'Vencido' : 'Faltan',
    field: 'dias',
    align: 'center',
    sortable: true,
  },
  {
    name: 'stock',
    label: 'Stock',
    field: 'stock',
    align: 'right',
    sortable: true,
    classes: 'text-weight-bold',
  },
  {
    name: 'precio_compra',
    label: 'P. compra',
    field: 'precio_compra',
    format: (v: number) => v.toFixed(2),
    align: 'right',
  },
  {
    name: 'valor',
    label: 'Valor',
    field: 'valor',
    format: (v: number) => v.toFixed(2),
    align: 'right',
    sortable: true,
    classes: 'text-weight-bold',
  },
  { name: 'compra', label: 'Compra', field: 'compra_id', align: 'left', sortable: true },
];

function textoDias(d: number): string {
  if (d < 0) return `hace ${-d} ${-d === 1 ? 'día' : 'días'}`;
  if (d === 0) return 'vence hoy';
  return `${d} ${d === 1 ? 'día' : 'días'}`;
}

function claseDias(d: number): string {
  if (d < 0) return 'dias--vencido';
  if (d <= 30) return 'dias--rojo';
  if (d <= 90) return 'dias--naranja';
  return 'dias--amarillo';
}

async function cargar() {
  cargando.value = true;
  try {
    lotes.value = (
      await api.get<LoteVencimiento[]>('/vencimientos', {
        params: {
          ...sucursal.params.value,
          ...(props.vencidos ? { tipo: 'vencidos' } : { tipo: 'por_vencer', dias: dias.value }),
        },
      })
    ).data;
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    cargando.value = false;
  }
}

onMounted(cargar);
</script>

<style scoped>
.buscador {
  width: 260px;
}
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
.celda-producto {
  max-width: 0;
  width: 100%;
}
.nombre {
  font-weight: 600;
  line-height: 1.2;
}
.datos {
  font-size: 11px;
  color: #8a6b79;
  line-height: 1.2;
}
.unidad {
  font-weight: 600;
  color: #7d3150;
}
.dias {
  display: inline-block;
  padding: 1px 8px;
  border-radius: 99px;
  font-size: 11px;
  font-weight: 700;
  white-space: nowrap;
}
.dias--vencido {
  background: #c62828;
  color: #fff;
}
.dias--rojo {
  background: #ffebee;
  color: #c62828;
}
.dias--naranja {
  background: #fff3e0;
  color: #e65100;
}
.dias--amarillo {
  background: #fffde7;
  color: #9e7c00;
}
</style>
