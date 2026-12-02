<template>
  <!-- Campana del encabezado: lotes con stock que vencen en los próximos DIAS días -->
  <q-btn v-if="auth.can('Ver Vencimientos')" flat round dense color="primary" icon="notifications">
    <q-badge v-if="lotes.length" floating rounded color="negative">
      {{ lotes.length > 99 ? '99+' : lotes.length }}
    </q-badge>
    <q-tooltip>Por vencer en {{ DIAS }} días</q-tooltip>

    <q-menu anchor="bottom right" self="top right" :offset="[0, 6]" @before-show="cargar">
      <q-card style="width: 340px; max-width: 92vw">
        <div class="row items-center q-px-sm q-py-xs bg-primary text-white">
          <q-icon name="hourglass_bottom" class="q-mr-xs" />
          <span class="text-weight-bold">Por vencer en {{ DIAS }} días</span>
          <q-space />
          <q-spinner v-if="cargando" size="16px" />
          <span v-else class="text-caption">{{ lotes.length }} lotes</span>
        </div>

        <q-list dense separator class="lista">
          <q-item v-for="l in lotes" :key="l.detalle_id" class="q-px-sm">
            <q-item-section avatar style="min-width: 0; padding-right: 8px">
              <ProductoFoto :imagen="l.imagen" size="32px" />
            </q-item-section>
            <q-item-section>
              <q-item-label lines="1" class="text-weight-medium">{{ l.producto }}</q-item-label>
              <q-item-label caption>
                {{ l.stock }} {{ l.unidad.toLowerCase() }}
                <template v-if="l.lote"> · Lote {{ l.lote }}</template>
                · {{ fecha(l.fecha_vencimiento) }}
              </q-item-label>
            </q-item-section>
            <q-item-section side>
              <q-badge :color="colorDias(l.dias)" :label="textoDias(l.dias)" />
            </q-item-section>
          </q-item>
          <div v-if="!lotes.length && !cargando" class="text-center text-grey-6 q-pa-md">
            <q-icon name="check_circle" color="positive" size="28px" /><br />
            Nada vence en los próximos {{ DIAS }} días
          </div>
        </q-list>

        <q-separator />
        <q-btn
          flat
          no-caps
          dense
          color="primary"
          label="Ver todos los por vencer"
          icon-right="chevron_right"
          class="full-width"
          :to="{ path: '/vencimientos/por-vencer', query: sucursal.query.value }"
          v-close-popup
        />
      </q-card>
    </q-menu>
  </q-btn>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { api } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import { fecha } from '@/utils/productos';
import type { LoteVencimiento } from '@/types/producto';
import ProductoFoto from '@/components/ProductoFoto.vue';
import { useSucursal } from '@/utils/sucursal';

const DIAS = 60;
const CADA_MS = 5 * 60 * 1000; // se refresca cada 5 minutos

const auth = useAuthStore();
// Lo por vencer de la sucursal en la que se está trabajando
const sucursal = useSucursal();
watch(sucursal.id, () => void cargar());
const lotes = ref<LoteVencimiento[]>([]);
const cargando = ref(false);
let timer: ReturnType<typeof setInterval> | undefined;

async function cargar() {
  if (!auth.can('Ver Vencimientos')) return;
  cargando.value = true;
  try {
    const { data } = await api.get<LoteVencimiento[]>('/vencimientos', {
      params: { ...sucursal.params.value, tipo: 'por_vencer', dias: DIAS },
    });
    lotes.value = [...data].sort((a, b) => a.dias - b.dias);
  } catch {
    // La campana no debe molestar con errores: se reintenta en el próximo ciclo
  } finally {
    cargando.value = false;
  }
}

function textoDias(d: number) {
  if (d <= 0) return 'Hoy';
  return d === 1 ? '1 día' : `${d} días`;
}

function colorDias(d: number) {
  if (d <= 15) return 'negative';
  if (d <= 30) return 'orange-8';
  return 'amber-8';
}

onMounted(() => {
  void cargar();
  timer = setInterval(() => void cargar(), CADA_MS);
});
onBeforeUnmount(() => clearInterval(timer));
</script>

<style scoped>
.lista {
  max-height: 360px;
  overflow: auto;
}
</style>
