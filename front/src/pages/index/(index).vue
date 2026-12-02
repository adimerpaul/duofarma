<template>
  <q-page class="dashboard q-pa-xs">
    <!-- ENCABEZADO: saludo, período y acciones -->
    <div class="hero q-mb-xs">
      <div class="hero__saludo">
        <div class="hero__titulo ellipsis">Hola, {{ auth.user?.nombre }}</div>
        <div class="hero__sub ellipsis">
          <template v-if="puedeVer">{{ textoRango }} · {{ textoFiltro }}</template>
          <template v-else>Bienvenido a DúoFarma</template>
        </div>
      </div>
      <q-space />
      <div v-if="puedeVer" class="hero__periodos">
        <button
          v-for="p in PERIODOS"
          :key="p.clave"
          type="button"
          class="hero__periodo"
          :class="{ 'hero__periodo--on': seleccion === p.clave }"
          @click="p.clave === 'rango' ? (verRango = !verRango) : seleccionar(p.clave)"
        >
          {{ p.titulo }}
        </button>
      </div>
      <q-btn
        v-if="puedeVer"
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
        dense
        no-caps
        color="white"
        text-color="primary"
        icon="point_of_sale"
        label="Nueva venta"
        class="q-px-sm gt-xs"
        to="/ventas/nueva"
      />
    </div>

    <template v-if="puedeVer">
      <!-- FILTROS: sucursal, vendedor y rango de fechas -->
      <div class="filtros q-mb-xs">
        <q-select
          v-model="sucursalId"
          :options="opcionesSucursal"
          option-value="id"
          option-label="nombre"
          emit-value
          map-options
          dense
          outlined
          options-dense
          bg-color="white"
          class="filtros__select"
          :disable="!data.todas_las_sucursales"
          @update:model-value="cambiarSucursal"
        >
          <template #prepend>
            <span class="punto" :style="{ background: colorDe(sucursalId) }" />
          </template>
          <template #option="scope">
            <q-item v-bind="scope.itemProps">
              <q-item-section avatar style="min-width: 0">
                <span class="punto" :style="{ background: colorDe(scope.opt.id) }" />
              </q-item-section>
              <q-item-section>{{ scope.opt.nombre }}</q-item-section>
            </q-item>
          </template>
          <q-tooltip v-if="!data.todas_las_sucursales">Solo puedes ver tu sucursal</q-tooltip>
        </q-select>
        <q-select
          v-model="usuarioId"
          :options="opcionesVendedor"
          option-value="id"
          option-label="nombre"
          emit-value
          map-options
          dense
          outlined
          options-dense
          bg-color="white"
          class="filtros__select"
          @update:model-value="guardarYCargar"
        >
          <template #prepend><q-icon name="badge" size="18px" color="primary" /></template>
        </q-select>
        <template v-if="verRango || seleccion === 'rango'">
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
        </template>
        <q-space />
        <q-btn
          v-if="sucursalId !== 0 || usuarioId !== 0"
          flat
          dense
          no-caps
          size="sm"
          color="grey-7"
          icon="filter_alt_off"
          label="Quitar filtros"
          @click="quitarFiltros"
        />
      </div>

      <!-- KPIs del período -->
      <div class="kpis q-mb-xs">
        <div v-for="k in kpis" :key="k.titulo" class="kpi">
          <q-avatar :icon="k.icon" size="34px" class="kpi__icon" :style="{ background: k.color }" />
          <div class="kpi__cuerpo">
            <div class="kpi__titulo">{{ k.titulo }}</div>
            <div class="kpi__valor">{{ k.valor }}</div>
            <div class="kpi__pie" :style="{ color: k.color }">
              {{ k.pie }}
              <span
                v-if="k.cambio !== null"
                class="kpi__cambio"
                :class="k.cambio >= 0 ? 'text-positive' : 'text-negative'"
              >
                <q-icon :name="k.cambio >= 0 ? 'arrow_upward' : 'arrow_downward'" size="11px" />
                {{ Math.abs(k.cambio).toFixed(0) }}%
                <q-tooltip>Comparado con el período anterior del mismo largo</q-tooltip>
              </span>
            </div>
          </div>
        </div>
      </div>

      <div class="row q-col-gutter-xs q-mb-xs">
        <!-- Evolución: por hora (un día), por día o por mes -->
        <div class="col-12 col-lg-8">
          <q-card flat bordered class="panel">
            <div class="panel__cabecera">
              <div>
                <div class="panel__titulo">Evolución de ventas</div>
                <div class="panel__sub">{{ subtituloGrafico }}</div>
              </div>
            </div>
            <apexchart
              v-if="data.grafico.length"
              height="250"
              :options="opcionesGrafico"
              :series="seriesGrafico"
            />
          </q-card>
        </div>
        <!-- Formas de pago -->
        <div class="col-12 col-lg-4">
          <q-card flat bordered class="panel">
            <div class="panel__titulo">Formas de pago</div>
            <div class="panel__sub">Distribución del total vendido</div>
            <apexchart
              v-if="data.pagos.efectivo + data.pagos.qr > 0"
              type="donut"
              height="250"
              :options="opcionesPagos"
              :series="[data.pagos.efectivo, data.pagos.qr]"
            />
            <div v-else class="vacio">No hay ventas en este período</div>
            <div v-if="data.pagos.mixto" class="text-caption text-grey-7 text-center">
              {{ data.pagos.mixto }} {{ data.pagos.mixto === 1 ? 'venta' : 'ventas' }} con pago
              mixto (repartidas en efectivo y QR)
            </div>
          </q-card>
        </div>
      </div>

      <div class="row q-col-gutter-xs">
        <!-- Ventas por vendedor (clic: filtra por ese vendedor) -->
        <div class="col-12 col-lg-6">
          <q-card flat bordered class="panel">
            <div class="panel__titulo">Ventas por vendedor</div>
            <div class="panel__sub">Total vendido por cada usuario · clic para filtrar</div>
            <div v-if="data.usuarios.length" class="vendedores">
              <div
                v-for="u in data.usuarios"
                :key="u.usuario_id"
                class="vendedor"
                :class="{ 'vendedor--on': usuarioId === u.usuario_id }"
                @click="filtrarVendedor(u.usuario_id)"
              >
                <div class="vendedor__nombre ellipsis" :title="u.nombre">{{ u.nombre }}</div>
                <div class="vendedor__barra">
                  <div
                    class="vendedor__relleno"
                    :style="{ width: (u.total / maxUsuario) * 100 + '%' }"
                  />
                </div>
                <div class="vendedor__monto">
                  Bs {{ monto(u.total) }}
                  <span>{{ u.ventas }} {{ u.ventas === 1 ? 'venta' : 'ventas' }}</span>
                </div>
              </div>
            </div>
            <div v-else class="vacio">No hay ventas en este período</div>
          </q-card>
        </div>
        <!-- Más vendidos -->
        <div class="col-12 col-lg-6">
          <q-card flat bordered class="panel">
            <div class="panel__titulo">Más vendidos</div>
            <div class="panel__sub">Por unidades · monto vendido y ganancia</div>
            <q-list dense separator class="top">
              <q-item v-for="(p, i) in data.productos_top" :key="p.producto_id" class="q-px-xs">
                <q-item-section avatar class="top__avatar">
                  <div class="top__rank">{{ i + 1 }}</div>
                  <ProductoFoto :imagen="p.imagen" size="30px" />
                </q-item-section>
                <q-item-section>
                  <q-item-label lines="1" class="text-weight-bold top__nombre">
                    {{ p.nombre }}
                  </q-item-label>
                  <q-item-label caption>
                    Bs {{ monto(p.total) }} vendidos
                    <template v-if="data.ver_ganancias">
                      ·
                      <span class="text-positive">Bs {{ monto(p.ganancia) }} de ganancia</span>
                    </template>
                  </q-item-label>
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
      </div>
    </template>

    <q-card v-else flat bordered class="panel text-center q-pa-lg">
      <q-icon name="storefront" size="56px" color="primary" />
      <div class="text-h6">Bienvenido a DúoFarma</div>
      <div class="text-grey-7 q-mb-md">Selecciona una opción del menú lateral.</div>
      <q-btn
        v-if="auth.can('Crear Ventas')"
        unelevated
        no-caps
        color="primary"
        icon="point_of_sale"
        label="Nueva venta"
        to="/ventas/nueva"
      />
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
import { colorSucursal, sucursalesDelUsuario } from '@/utils/sucursal';
import ProductoFoto from '@/components/ProductoFoto.vue';

interface Resumen {
  total: number;
  ventas: number;
  unidades: number;
  ticket_promedio: number;
  ganancia?: number; // solo con "Ver Ganancias"
}
type Clave = 'hoy' | 'ayer' | 'semana' | 'mes' | 'anio';
interface Punto {
  clave: string; // "2026-11-29" (día), "2026-11-01" (mes) o "08" (hora)
  total: number;
  ventas: number;
  ganancia?: number;
  anterior?: number; // por hora: lo del día anterior a esa hora
}
interface Dashboard {
  ver_ganancias: boolean;
  todas_las_sucursales: boolean;
  filtro: { sucursal_id: number | null; usuario_id: number | null };
  vendedores: { id: number; nombre: string }[];
  periodos: Record<Clave, Resumen>;
  fechas: Record<Clave, [string, string]>; // [desde, hasta] de cada período
  // Lo de abajo es del rango elegido
  rango: {
    desde: string;
    hasta: string;
    agrupado: 'hora' | 'dia' | 'mes';
    resumen: Resumen;
    anterior: Resumen; // período anterior del mismo largo
  };
  grafico: Punto[];
  pagos: { efectivo: number; qr: number; mixto: number };
  productos_top: {
    producto_id: number;
    nombre: string;
    imagen: string | null;
    cantidad: number;
    total: number;
    ganancia: number;
  }[];
  usuarios: { usuario_id: number; nombre: string; ventas: number; total: number }[];
}

const $q = useQuasar();
const auth = useAuthStore();
const cargando = ref(false);
const puedeVer = computed(() => auth.can('Ver Dashboard'));

const vacio = (): Resumen => ({ total: 0, ventas: 0, unidades: 0, ticket_promedio: 0 });
const sinFechas = (): [string, string] => ['', ''];
const data = ref<Dashboard>({
  ver_ganancias: false,
  todas_las_sucursales: false,
  filtro: { sucursal_id: null, usuario_id: null },
  vendedores: [],
  periodos: { hoy: vacio(), ayer: vacio(), semana: vacio(), mes: vacio(), anio: vacio() },
  fechas: {
    hoy: sinFechas(),
    ayer: sinFechas(),
    semana: sinFechas(),
    mes: sinFechas(),
    anio: sinFechas(),
  },
  rango: { desde: '', hasta: '', agrupado: 'hora', resumen: vacio(), anterior: vacio() },
  grafico: [],
  pagos: { efectivo: 0, qr: 0, mixto: 0 },
  productos_top: [],
  usuarios: [],
});

const COLOR = '#c2527f';
const VERDE = '#21a366';
const AZUL = '#2196f3';
const NARANJA = '#ef8a1f';
const MORADO = '#8e44ad';

const monto = (v: number) =>
  Number(v || 0).toLocaleString('es-BO', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

// ── Período, sucursal y vendedor (se recuerdan en este navegador) ──
const GUARDADO = 'dashboardDuofarma';
const previo = (() => {
  try {
    return JSON.parse(localStorage.getItem(GUARDADO) ?? '{}') as {
      seleccion?: Clave;
      sucursal?: number;
      usuario?: number;
    };
  } catch {
    return {};
  }
})();

const PERIODOS: { clave: Clave | 'rango'; titulo: string }[] = [
  { clave: 'hoy', titulo: 'Hoy' },
  { clave: 'ayer', titulo: 'Ayer' },
  { clave: 'semana', titulo: 'Semana' },
  { clave: 'mes', titulo: 'Mes' },
  { clave: 'anio', titulo: 'Año' },
  { clave: 'rango', titulo: 'Rango' },
];
const NOMBRES: Record<Clave, string> = {
  hoy: 'Hoy',
  ayer: 'Ayer',
  semana: 'Esta semana',
  mes: 'Este mes',
  anio: 'Este año',
};

const seleccion = ref<Clave | 'rango'>(previo.seleccion ?? 'hoy');
const verRango = ref(false);
const desde = ref('');
const hasta = ref('');
const sucursalId = ref<number>(previo.sucursal ?? 0); // 0 = todas
const usuarioId = ref<number>(previo.usuario ?? 0); // 0 = todos

function guardar() {
  localStorage.setItem(
    GUARDADO,
    JSON.stringify({
      seleccion: seleccion.value === 'rango' ? undefined : seleccion.value,
      sucursal: sucursalId.value,
      usuario: usuarioId.value,
    }),
  );
}
function guardarYCargar() {
  guardar();
  void cargar();
}

const opcionesSucursal = computed(() => [
  ...(data.value.todas_las_sucursales ? [{ id: 0, nombre: 'Todas las sucursales' }] : []),
  ...sucursalesDelUsuario(),
]);
const opcionesVendedor = computed(() => [
  { id: 0, nombre: 'Todos los vendedores' },
  ...data.value.vendedores,
]);
const colorDe = (id: number) => (id ? colorSucursal(id) : '#9e9e9e');

// Otra sucursal: el vendedor elegido puede no ser de ella
function cambiarSucursal() {
  usuarioId.value = 0;
  guardarYCargar();
}
function filtrarVendedor(id: number) {
  usuarioId.value = usuarioId.value === id ? 0 : id;
  guardarYCargar();
}
function quitarFiltros() {
  sucursalId.value = data.value.todas_las_sucursales ? 0 : sucursalId.value;
  usuarioId.value = 0;
  guardarYCargar();
}

function seleccionar(clave: Clave) {
  seleccion.value = clave;
  verRango.value = false;
  [desde.value, hasta.value] = data.value.fechas[clave];
  guardarYCargar();
}
function buscarRango() {
  if (desde.value > hasta.value) [desde.value, hasta.value] = [hasta.value, desde.value];
  seleccion.value = 'rango';
  void cargar();
}

const dmy = (iso: string) => (iso ? iso.split('-').reverse().join('/') : '');
const textoRango = computed(() => {
  const { desde: d, hasta: h } = data.value.rango;
  const fechas = d === h ? dmy(d) : `${dmy(d)} al ${dmy(h)}`;
  return seleccion.value === 'rango' ? fechas : `${NOMBRES[seleccion.value]} · ${fechas}`;
});
const textoFiltro = computed(() => {
  const suc = opcionesSucursal.value.find((s) => s.id === sucursalId.value)?.nombre;
  const ven = data.value.vendedores.find((v) => v.id === usuarioId.value)?.nombre;
  return [suc ?? 'Mi sucursal', ven].filter(Boolean).join(' · ');
});

// ── KPIs ──
const cambio = (actual: number, antes: number) =>
  antes > 0 ? ((actual - antes) / antes) * 100 : null;
const kpis = computed(() => {
  const r = data.value.rango.resumen;
  const a = data.value.rango.anterior;
  const lista = [
    {
      titulo: 'Ventas del período',
      icon: 'payments',
      color: COLOR,
      valor: `Bs ${monto(r.total)}`,
      pie: `${r.ventas} ${r.ventas === 1 ? 'venta' : 'ventas'}`,
      cambio: cambio(r.total, a.total),
    },
  ];
  if (data.value.ver_ganancias)
    lista.push({
      titulo: 'Ganancia estimada',
      icon: 'trending_up',
      color: VERDE,
      valor: `Bs ${monto(r.ganancia ?? 0)}`,
      pie: r.total > 0 ? `${(((r.ganancia ?? 0) / r.total) * 100).toFixed(1)}% del total` : '—',
      cambio: cambio(r.ganancia ?? 0, a.ganancia ?? 0),
    });
  lista.push(
    {
      titulo: 'Productos vendidos',
      icon: 'inventory_2',
      color: NARANJA,
      valor: r.unidades.toLocaleString('es-BO'),
      pie: 'Unidades',
      cambio: cambio(r.unidades, a.unidades),
    },
    {
      titulo: 'Ticket promedio',
      icon: 'receipt_long',
      color: MORADO,
      valor: `Bs ${monto(r.ticket_promedio)}`,
      pie: 'Promedio por venta',
      cambio: cambio(r.ticket_promedio, a.ticket_promedio),
    },
  );
  return lista;
});

// ── Gráfico de evolución ──
const MESES = ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sep', 'oct', 'nov', 'dic'];
const etiqueta = (c: string) => {
  const ag = data.value.rango.agrupado;
  if (ag === 'hora') return `${c}:00`;
  if (ag === 'mes') return `${MESES[Number(c.slice(5, 7)) - 1]} ${c.slice(2, 4)}`;
  return `${c.slice(8, 10)}/${c.slice(5, 7)}`;
};
const subtituloGrafico = computed(() => {
  const ag = data.value.rango.agrupado;
  if (ag === 'hora') return `${textoRango.value} · por hora, comparado con el día anterior`;
  return `${textoRango.value} · por ${ag === 'mes' ? 'mes' : 'día'}: ingresos y cantidad de ventas`;
});

interface Serie {
  name: string;
  type: 'area' | 'column' | 'line';
  data: number[];
}
const seriesGrafico = computed<Serie[]>(() => {
  const g = data.value.grafico;
  const s: Serie[] = [{ name: 'Ingresos', type: 'area', data: g.map((p) => p.total) }];
  if (data.value.rango.agrupado === 'hora')
    s.push({ name: 'Día anterior', type: 'line', data: g.map((p) => p.anterior ?? 0) });
  if (data.value.ver_ganancias)
    s.push({ name: 'Ganancia', type: 'line', data: g.map((p) => p.ganancia ?? 0) });
  s.push({ name: 'Ventas', type: 'column', data: g.map((p) => p.ventas) });
  return s;
});
const COLORES_SERIE: Record<string, string> = {
  Ingresos: COLOR,
  'Día anterior': '#b0a3a9',
  Ganancia: VERDE,
  Ventas: '#e7c6d4',
};
const opcionesGrafico = computed<ApexOptions>(() => {
  const series = seriesGrafico.value;
  const enBs = (v: number) => `Bs ${monto(v)}`;
  return {
    chart: { toolbar: { show: false }, fontFamily: 'Roboto, sans-serif', stacked: false },
    colors: series.map((s) => COLORES_SERIE[s.name]!),
    dataLabels: { enabled: false },
    grid: { borderColor: '#f3e3ea', padding: { left: 4, right: 4 } },
    legend: { position: 'top', horizontalAlign: 'right', fontSize: '11px', offsetY: -4 },
    stroke: {
      curve: 'smooth',
      width: series.map((s) => (s.type === 'column' ? 0 : s.name === 'Ingresos' ? 2.5 : 2)),
      dashArray: series.map((s) => (s.name === 'Día anterior' ? 5 : 0)),
    },
    fill: {
      type: series.map((s) => (s.type === 'area' ? 'gradient' : 'solid')),
      gradient: { opacityFrom: 0.35, opacityTo: 0.02 },
    },
    plotOptions: { bar: { columnWidth: '55%', borderRadius: 3 } },
    xaxis: {
      categories: data.value.grafico.map((p) => etiqueta(p.clave)),
      tickAmount: Math.min(14, data.value.grafico.length),
      labels: { rotate: 0, style: { fontSize: '10px' } },
    },
    // Montos a la izquierda; cantidad de ventas a la derecha
    yaxis: series.map((s, i) =>
      s.name === 'Ventas'
        ? {
            seriesName: 'Ventas',
            opposite: true,
            labels: { formatter: (v: number) => v.toFixed(0), style: { fontSize: '10px' } },
          }
        : {
            seriesName: 'Ingresos',
            show: i === 0,
            labels: { formatter: (v: number) => v.toFixed(0), style: { fontSize: '10px' } },
          },
    ),
    tooltip: {
      shared: true,
      intersect: false,
      y: series.map((s) => ({
        formatter: (v: number) => (s.name === 'Ventas' ? `${v} ventas` : enBs(v)),
      })),
    },
  };
});

// ── Formas de pago ──
const opcionesPagos = computed<ApexOptions>(() => ({
  chart: { fontFamily: 'Roboto, sans-serif' },
  labels: ['Efectivo', 'QR'],
  colors: [VERDE, AZUL],
  dataLabels: { enabled: true, formatter: (v: number) => `${v.toFixed(0)}%` },
  legend: { position: 'bottom', fontSize: '11px' },
  tooltip: { y: { formatter: (v: number) => `Bs ${monto(v)}` } },
  plotOptions: {
    pie: {
      donut: {
        size: '68%',
        labels: {
          show: true,
          value: {
            fontSize: '16px',
            fontWeight: 700,
            formatter: (v: string) => `Bs ${monto(Number(v))}`,
          },
          total: {
            show: true,
            label: 'Total',
            fontSize: '12px',
            formatter: () => `Bs ${monto(data.value.pagos.efectivo + data.value.pagos.qr)}`,
          },
        },
      },
    },
  },
}));

const maxUsuario = computed(() => Math.max(1, ...data.value.usuarios.map((u) => u.total)));

async function cargar() {
  cargando.value = true;
  try {
    const params: Record<string, string | number> = {};
    if (desde.value && hasta.value)
      Object.assign(params, { desde: desde.value, hasta: hasta.value });
    if (sucursalId.value) params.sucursal_id = sucursalId.value;
    if (usuarioId.value) params.usuario_id = usuarioId.value;
    data.value = (await api.get<Dashboard>('/dashboard', { params })).data;
    desde.value = data.value.rango.desde;
    hasta.value = data.value.rango.hasta;
    // El servidor decide la sucursal real (sin "Todas las Sucursales", la propia)
    sucursalId.value = data.value.filtro.sucursal_id ?? 0;
    usuarioId.value = data.value.filtro.usuario_id ?? 0;
  } catch (error) {
    // Un filtro recordado que ya no se puede usar (p. ej. le quitaron la sucursal): se limpia
    if (sucursalId.value || usuarioId.value) {
      sucursalId.value = 0;
      usuarioId.value = 0;
      guardar();
      cargando.value = false;
      return cargar();
    }
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    cargando.value = false;
  }
}

// Primera carga: sin fechas el back responde "hoy" y trae las fechas de cada
// período; si se recordaba otro período, se pide ese.
onMounted(async () => {
  if (!puedeVer.value) return;
  await cargar();
  if (seleccion.value !== 'hoy' && seleccion.value !== 'rango') seleccionar(seleccion.value);
  else if (seleccion.value === 'rango') seleccion.value = 'hoy';
});
</script>

<style scoped>
/* ── Encabezado ── */
.hero {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  padding: 8px 12px;
  border-radius: 10px;
  color: #fff;
  background: linear-gradient(110deg, #4a1d30 0%, #7d3150 35%, #c2527f 100%);
  box-shadow: 0 4px 14px rgba(125, 49, 80, 0.22);
}
.hero__saludo {
  min-width: 0;
}
.hero__titulo {
  font-size: 18px;
  font-weight: 800;
  line-height: 1.15;
}
.hero__sub {
  font-size: 12px;
  color: rgba(255, 255, 255, 0.85);
}
.hero__periodos {
  display: flex;
  background: rgba(255, 255, 255, 0.14);
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 8px;
  padding: 2px;
}
.hero__periodo {
  border: 0;
  background: transparent;
  color: #fff;
  font-weight: 700;
  font-size: 12.5px;
  padding: 4px 9px;
  border-radius: 6px;
  cursor: pointer;
}
.hero__periodo:hover {
  background: rgba(255, 255, 255, 0.15);
}
.hero__periodo--on,
.hero__periodo--on:hover {
  background: #fff;
  color: var(--q-primary);
}

/* ── Filtros ── */
.filtros {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}
.filtros__select {
  width: 220px;
}
.filtros .fecha {
  width: 145px;
}
.punto {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
}

/* ── KPIs ── */
.kpis {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
  gap: 6px;
}
.kpi {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 7px 10px;
  background: #fff;
  border: 1px solid var(--rosa-100);
  border-radius: 10px;
}
.kpi__icon {
  color: #fff;
  flex: none;
}
.kpi__cuerpo {
  min-width: 0;
  line-height: 1.2;
}
.kpi__titulo {
  font-size: 11px;
  color: #8a6b79;
}
.kpi__valor {
  font-size: 19px;
  font-weight: 800;
  color: #3b1626;
}
.kpi__pie {
  font-size: 11px;
  font-weight: 600;
}
.kpi__cambio {
  margin-left: 4px;
  font-weight: 700;
}

/* ── Paneles ── */
.panel {
  border-radius: 10px;
  border-color: var(--rosa-100);
  padding: 6px 10px;
  height: 100%;
}
.panel__cabecera {
  display: flex;
  align-items: flex-start;
}
.panel__titulo {
  font-weight: 700;
  font-size: 13.5px;
  color: #3b1626;
}
.panel__sub {
  font-size: 11px;
  color: #8a6b79;
}

/* Vendedores: barras propias (clic para filtrar) */
.vendedores {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-top: 6px;
  max-height: 290px;
  overflow: auto;
}
.vendedor {
  display: grid;
  grid-template-columns: 150px 1fr 130px;
  align-items: center;
  gap: 8px;
  padding: 3px 6px;
  border-radius: 6px;
  cursor: pointer;
}
.vendedor:hover {
  background: var(--rosa-50);
}
.vendedor--on {
  background: var(--rosa-100);
}
.vendedor__nombre {
  font-size: 11.5px;
  font-weight: 600;
  text-transform: uppercase;
  color: #6b4b59;
}
.vendedor__barra {
  height: 16px;
  border-radius: 4px;
  background: #f7eef2;
  overflow: hidden;
}
.vendedor__relleno {
  height: 100%;
  border-radius: 4px;
  background: linear-gradient(90deg, #c2527f, #e07ba3);
  min-width: 3px;
}
.vendedor__monto {
  font-size: 12px;
  font-weight: 800;
  color: #3b1626;
  text-align: right;
  line-height: 1.1;
}
.vendedor__monto span {
  display: block;
  font-size: 10.5px;
  font-weight: 400;
  color: #8a6b79;
}

/* Más vendidos */
.top {
  max-height: 300px;
  overflow: auto;
}
.top__nombre {
  font-size: 12.5px;
  text-transform: uppercase;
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
  width: 16px;
  height: 16px;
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
@media (max-width: 700px) {
  .filtros__select {
    width: 100%;
  }
  .vendedor {
    grid-template-columns: 100px 1fr 100px;
  }
}
</style>
