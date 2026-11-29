<template>
  <q-page class="dashboard q-pa-sm">
    <div class="hero q-mb-sm">
      <img src="/logo.jpg" alt="" class="hero__logo" />
      <div>
        <div class="text-h6 text-weight-bold">Hola, {{ auth.user?.nombre }}</div>
        <div class="hero__sub">Así van las ventas de DúoFarma</div>
      </div>
      <q-space />
      <q-btn
        v-if="auth.can('Ver Ventas')"
        flat
        round
        dense
        color="white"
        icon="refresh"
        :loading="cargando"
        @click="cargar"
      >
        <q-tooltip>Actualizar</q-tooltip>
      </q-btn>
      <q-btn
        v-if="auth.can('Crear Ventas')"
        unelevated
        no-caps
        color="white"
        text-color="primary"
        icon="point_of_sale"
        label="Nueva venta"
        class="q-ml-sm gt-xs"
        to="/ventas/nueva"
      />
    </div>

    <template v-if="auth.can('Ver Ventas')">
      <!-- Hoy / ayer / semana / mes / año: al tocar uno, los gráficos muestran ese período -->
      <div class="kpi-grid q-mb-sm">
        <q-card
          v-for="p in periodos"
          :key="p.clave"
          flat
          bordered
          class="kpi cursor-pointer"
          :class="{ 'kpi--activo': seleccion === p.clave }"
          @click="seleccionar(p.clave)"
        >
          <div class="row items-center no-wrap">
            <q-avatar
              :icon="p.icon"
              size="38px"
              class="kpi__icon"
              :style="{ background: p.color }"
            />
            <div class="q-ml-sm col">
              <div class="kpi__label">{{ p.titulo }}</div>
              <div class="kpi__monto">Bs {{ monto(p.datos.total) }}</div>
            </div>
          </div>
          <div class="kpi__pie">
            <span>
              <q-icon name="receipt_long" size="13px" /> {{ p.datos.ventas }}
              {{ p.datos.ventas === 1 ? 'venta' : 'ventas' }}
            </span>
            <span v-if="data.ver_ganancias" class="text-positive text-weight-bold">
              <q-icon name="trending_up" size="13px" /> Bs {{ monto(p.datos.ganancia ?? 0) }}
              <span v-if="p.datos.total > 0" class="text-grey-7 text-weight-regular">
                ({{ margen(p.datos) }}%)
              </span>
            </span>
          </div>
        </q-card>
      </div>

      <!-- Período que muestran los gráficos + búsqueda entre fechas -->
      <q-card flat bordered class="rango q-mb-sm">
        <div class="rango__texto">
          <q-icon name="insights" color="primary" size="20px" />
          <div>
            <div class="text-weight-bold">{{ textoRango }}</div>
            <div class="text-caption text-grey-7">
              Bs {{ monto(data.rango.resumen.total) }} · {{ data.rango.resumen.ventas }}
              {{ data.rango.resumen.ventas === 1 ? 'venta' : 'ventas' }}
              <template v-if="data.ver_ganancias">
                ·
                <span class="text-positive text-weight-bold"
                  >ganancia Bs {{ monto(data.rango.resumen.ganancia ?? 0) }}</span
                >
              </template>
            </div>
          </div>
        </div>
        <q-space />
        <div class="row items-center q-gutter-xs no-wrap rango__fechas">
          <span class="text-caption text-grey-7 gt-xs">Entre fechas:</span>
          <q-input v-model="desde" type="date" dense outlined bg-color="white" class="fecha" />
          <span class="text-grey-6">—</span>
          <q-input v-model="hasta" type="date" dense outlined bg-color="white" class="fecha" />
          <q-btn
            unelevated
            dense
            no-caps
            color="primary"
            icon="search"
            label="Ver"
            class="q-px-sm"
            :disable="!desde || !hasta"
            @click="buscarRango"
          />
        </div>
      </q-card>

      <div class="row q-col-gutter-sm q-mb-sm">
        <div class="col-12 col-lg-8">
          <q-card flat bordered class="panel">
            <div class="panel__titulo">
              {{ data.rango.agrupado === 'mes' ? 'Ventas por mes' : 'Ventas por día' }}
              <span>{{ textoRango }}</span>
            </div>
            <apexchart type="area" height="260" :options="opcionesDiario" :series="seriesDiario" />
          </q-card>
        </div>
        <div class="col-12 col-lg-4">
          <q-card flat bordered class="panel">
            <div class="panel__titulo">
              Formas de pago
              <span>{{ textoRango }}</span>
            </div>
            <apexchart
              v-if="data.pagos.efectivo + data.pagos.qr > 0"
              type="donut"
              height="260"
              :options="opcionesPagos"
              :series="[data.pagos.efectivo, data.pagos.qr]"
            />
            <div v-else class="vacio">No hay ventas en este período</div>
          </q-card>
        </div>
      </div>

      <div class="row q-col-gutter-sm">
        <div class="col-12 col-lg-5">
          <q-card flat bordered class="panel">
            <div class="panel__titulo">
              Productos más vendidos
              <span>{{ textoRango }} · por unidades</span>
            </div>
            <q-list dense separator class="top">
              <q-item v-for="(p, i) in data.productos_top" :key="p.producto_id" class="q-px-xs">
                <q-item-section avatar class="top__avatar">
                  <div class="top__rank">{{ i + 1 }}</div>
                  <ProductoFoto :imagen="p.imagen" size="34px" />
                </q-item-section>
                <q-item-section>
                  <q-item-label lines="1" class="text-weight-medium">{{ p.nombre }}</q-item-label>
                  <q-item-label caption>Bs {{ monto(p.total) }} vendidos</q-item-label>
                </q-item-section>
                <q-item-section side>
                  <q-badge color="primary" :label="`${p.cantidad} uds.`" />
                </q-item-section>
              </q-item>
              <div v-if="!data.productos_top.length" class="vacio">
                No hay productos vendidos en este período
              </div>
            </q-list>
          </q-card>
        </div>
        <div class="col-12 col-lg-7">
          <q-card flat bordered class="panel">
            <div class="panel__titulo">
              Ventas por usuario
              <span>{{ textoRango }}</span>
            </div>
            <apexchart
              v-if="data.usuarios.length"
              type="bar"
              :height="Math.max(160, data.usuarios.length * 46 + 60)"
              :options="opcionesUsuarios"
              :series="seriesUsuarios"
            />
            <div v-else class="vacio">No hay ventas en este período</div>
          </q-card>
        </div>
      </div>
    </template>

    <q-card v-else flat bordered class="panel text-center q-pa-lg">
      <q-icon name="dashboard" size="56px" color="primary" />
      <div class="text-h6">Bienvenido a DúoFarma</div>
      <div class="text-grey-7">Selecciona una opción del menú lateral.</div>
    </q-card>
  </q-page>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useQuasar } from 'quasar';
import apexchart from 'vue3-apexcharts';
import type { ApexOptions } from 'apexcharts';
import { api, mensajeError } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import ProductoFoto from '@/components/ProductoFoto.vue';

interface Resumen {
  total: number;
  ventas: number;
  ganancia?: number; // solo con "Ver Ganancias"
}
type Clave = 'hoy' | 'ayer' | 'semana' | 'mes' | 'anio';
interface Dashboard {
  ver_ganancias: boolean;
  periodos: Record<Clave, Resumen>;
  fechas: Record<Clave, [string, string]>; // [desde, hasta] de cada período
  // Lo de abajo es del rango elegido
  rango: { desde: string; hasta: string; agrupado: 'dia' | 'mes'; resumen: Resumen };
  diario: { fecha: string; total: number; ventas: number; ganancia?: number }[];
  pagos: { efectivo: number; qr: number };
  productos_top: {
    producto_id: number;
    nombre: string;
    imagen: string | null;
    cantidad: number;
    total: number;
  }[];
  usuarios: { nombre: string; ventas: number; total: number }[];
}

const $q = useQuasar();
const auth = useAuthStore();
const cargando = ref(false);

const vacio = (): Resumen => ({ total: 0, ventas: 0 });
const sinFechas = (): [string, string] => ['', ''];
const data = ref<Dashboard>({
  ver_ganancias: false,
  periodos: { hoy: vacio(), ayer: vacio(), semana: vacio(), mes: vacio(), anio: vacio() },
  fechas: {
    hoy: sinFechas(),
    ayer: sinFechas(),
    semana: sinFechas(),
    mes: sinFechas(),
    anio: sinFechas(),
  },
  rango: { desde: '', hasta: '', agrupado: 'dia', resumen: vacio() },
  diario: [],
  pagos: { efectivo: 0, qr: 0 },
  productos_top: [],
  usuarios: [],
});

const COLOR = '#c2527f';
const VERDE = '#21a366';

const monto = (v: number) =>
  Number(v || 0).toLocaleString('es-BO', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const margen = (r: Resumen) => (((r.ganancia ?? 0) / r.total) * 100).toFixed(1);

// Período que muestran los gráficos: una tarjeta o un rango propio
const seleccion = ref<Clave | 'rango'>('mes');
const desde = ref('');
const hasta = ref('');

const NOMBRES: Record<Clave, string> = {
  hoy: 'Hoy',
  ayer: 'Ayer',
  semana: 'Esta semana',
  mes: 'Este mes',
  anio: 'Este año',
};
const dmy = (iso: string) => (iso ? iso.split('-').reverse().join('/') : '');
const textoRango = computed(() => {
  const { desde: d, hasta: h } = data.value.rango;
  const fechas = d === h ? dmy(d) : `del ${dmy(d)} al ${dmy(h)}`;
  return seleccion.value === 'rango'
    ? `Entre fechas: ${fechas}`
    : `${NOMBRES[seleccion.value]} (${fechas})`;
});

function seleccionar(clave: Clave) {
  seleccion.value = clave;
  [desde.value, hasta.value] = data.value.fechas[clave];
  void cargar();
}

function buscarRango() {
  if (desde.value > hasta.value) [desde.value, hasta.value] = [hasta.value, desde.value];
  seleccion.value = 'rango';
  void cargar();
}

const periodos = computed(() => [
  {
    clave: 'hoy' as const,
    titulo: 'Hoy',
    icon: 'today',
    color: COLOR,
    datos: data.value.periodos.hoy,
  },
  {
    clave: 'ayer' as const,
    titulo: 'Ayer',
    icon: 'history',
    color: '#9b3f63',
    datos: data.value.periodos.ayer,
  },
  {
    clave: 'semana' as const,
    titulo: 'Esta semana',
    icon: 'date_range',
    color: '#d07a9c',
    datos: data.value.periodos.semana,
  },
  {
    clave: 'mes' as const,
    titulo: 'Este mes',
    icon: 'calendar_month',
    color: '#7d3150',
    datos: data.value.periodos.mes,
  },
  {
    clave: 'anio' as const,
    titulo: 'Este año',
    icon: 'event_note',
    color: '#5e2440',
    datos: data.value.periodos.anio,
  },
]);

const base: ApexOptions = {
  chart: { toolbar: { show: false }, fontFamily: 'Roboto, sans-serif' },
  dataLabels: { enabled: false },
  grid: { borderColor: '#f3e3ea' },
  tooltip: { theme: 'light', y: { formatter: (v: number) => `Bs ${monto(v)}` } },
};

// "2026-11-29" -> "29/11" (por día) o "nov 26" (por mes)
const MESES = ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sep', 'oct', 'nov', 'dic'];
const etiqueta = (f: string) =>
  data.value.rango.agrupado === 'mes'
    ? `${MESES[Number(f.slice(5, 7)) - 1]} ${f.slice(2, 4)}`
    : `${f.slice(8, 10)}/${f.slice(5, 7)}`;

const seriesDiario = computed(() => {
  const s = [{ name: 'Ventas', data: data.value.diario.map((d) => d.total) }];
  if (data.value.ver_ganancias)
    s.push({ name: 'Ganancia', data: data.value.diario.map((d) => d.ganancia ?? 0) });
  return s;
});
const opcionesDiario = computed<ApexOptions>(() => ({
  ...base,
  chart: { ...base.chart, type: 'area' },
  colors: [COLOR, VERDE],
  stroke: { curve: 'smooth', width: 2.5 },
  fill: { type: 'gradient', gradient: { opacityFrom: 0.35, opacityTo: 0.03 } },
  legend: { position: 'top', horizontalAlign: 'right' },
  xaxis: {
    categories: data.value.diario.map((d) => etiqueta(d.fecha)),
    tickAmount: Math.min(12, data.value.diario.length),
    labels: { rotate: 0 },
  },
  yaxis: { labels: { formatter: (v: number) => `Bs ${v.toFixed(0)}` } },
}));

const opcionesPagos = computed<ApexOptions>(() => ({
  ...base,
  labels: ['Efectivo', 'QR'],
  colors: [VERDE, '#2196f3'],
  legend: { position: 'bottom' },
  plotOptions: {
    pie: {
      donut: {
        size: '66%',
        labels: {
          show: true,
          total: {
            show: true,
            label: 'Total',
            formatter: () => `Bs ${monto(data.value.pagos.efectivo + data.value.pagos.qr)}`,
          },
        },
      },
    },
  },
}));

const seriesUsuarios = computed(() => [
  { name: 'Total vendido', data: data.value.usuarios.map((u) => u.total) },
]);
const opcionesUsuarios = computed<ApexOptions>(() => ({
  ...base,
  chart: { ...base.chart, type: 'bar' },
  colors: [COLOR],
  plotOptions: { bar: { borderRadius: 5, horizontal: true, barHeight: '60%' } },
  xaxis: {
    categories: data.value.usuarios.map((u) => `${u.nombre} (${u.ventas})`),
    labels: { formatter: (v: string) => `Bs ${Number(v).toFixed(0)}` },
  },
}));

async function cargar() {
  cargando.value = true;
  try {
    // Sin fechas: el back usa este mes
    const params = desde.value && hasta.value ? { desde: desde.value, hasta: hasta.value } : {};
    data.value = (await api.get<Dashboard>('/dashboard', { params })).data;
    desde.value = data.value.rango.desde;
    hasta.value = data.value.rango.hasta;
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    cargando.value = false;
  }
}

onMounted(() => {
  if (auth.can('Ver Ventas')) void cargar();
});
</script>

<style scoped>
.hero {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  border-radius: 12px;
  color: #fff;
  background: linear-gradient(120deg, #7d3150, #9b3f63 55%, #c2527f);
  box-shadow: 0 6px 18px rgba(125, 49, 80, 0.22);
}
.hero__logo {
  width: 42px;
  height: 42px;
  border-radius: 50%;
  object-fit: cover;
  background: #fff;
}
.hero__sub {
  font-size: 12.5px;
  color: rgba(255, 255, 255, 0.85);
}
.kpi-grid {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 8px;
}
.kpi {
  border-radius: 12px;
  border-color: var(--rosa-100);
  padding: 10px 12px;
  transition:
    box-shadow 0.15s,
    border-color 0.15s,
    transform 0.15s;
}
.kpi:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 14px rgba(125, 49, 80, 0.12);
}
/* Período elegido: es el que muestran los gráficos */
.kpi--activo {
  border-color: #c2527f;
  box-shadow: 0 0 0 2px #c2527f inset;
  background: var(--rosa-50);
}
.rango {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  border-radius: 12px;
  border-color: var(--rosa-100);
  padding: 8px 12px;
}
.rango__texto {
  display: flex;
  align-items: center;
  gap: 8px;
}
.rango .fecha {
  width: 150px;
}
.kpi__icon {
  color: #fff;
}
.kpi__label {
  font-size: 11px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: #8a6b79;
}
.kpi__monto {
  font-size: 20px;
  font-weight: 800;
  color: #4a1d30;
  line-height: 1.2;
}
.kpi__pie {
  display: flex;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px dashed var(--rosa-100);
  font-size: 12px;
  color: #6b4b59;
}
.panel {
  border-radius: 12px;
  border-color: var(--rosa-100);
  padding: 8px 10px;
  height: 100%;
}
.panel__titulo {
  font-weight: 700;
  color: #4a1d30;
}
.panel__titulo span {
  display: block;
  font-size: 11px;
  font-weight: 400;
  color: #8a6b79;
}
.top {
  max-height: 300px;
  overflow: auto;
}
.top__avatar {
  position: relative;
  min-width: 0;
  padding-right: 10px;
}
.top__rank {
  position: absolute;
  top: -3px;
  left: -5px;
  z-index: 1;
  width: 17px;
  height: 17px;
  border-radius: 50%;
  background: #c2527f;
  color: #fff;
  font-size: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
}
.vacio {
  padding: 40px 0;
  text-align: center;
  color: #9e9e9e;
}
@media (max-width: 1200px) {
  .kpi-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}
@media (max-width: 1000px) {
  .kpi-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .rango__fechas {
    flex-wrap: wrap;
  }
}
@media (max-width: 480px) {
  .kpi-grid {
    grid-template-columns: 1fr;
  }
}
</style>
