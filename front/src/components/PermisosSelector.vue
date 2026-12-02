<template>
  <div>
    <div class="row items-center q-mb-xs">
      <q-icon name="admin_panel_settings" size="18px" color="primary" class="q-mr-xs" />
      <span class="text-subtitle2 text-weight-bold">Permisos</span>
      <q-space />
      <!-- Perfiles rápidos: marcan los permisos típicos de cada uno -->
      <q-btn
        v-for="p in PERFILES"
        :key="p.nombre"
        dense
        no-caps
        unelevated
        size="sm"
        :icon="p.icon"
        :label="p.nombre"
        :color="perfilActual === p.nombre ? 'primary' : 'grey-3'"
        :text-color="perfilActual === p.nombre ? 'white' : 'grey-9'"
        class="q-mr-xs q-px-sm"
        @click="aplicarPerfil(p)"
      >
        <q-tooltip max-width="260px">{{ p.ayuda }}</q-tooltip>
      </q-btn>
      <q-badge color="primary" outline>{{ modelValue.length }} activos</q-badge>
      <q-btn dense flat round size="sm" icon="done_all" class="q-ml-xs" @click="marcar(true)">
        <q-tooltip>Activar todos los visibles</q-tooltip>
      </q-btn>
      <q-btn dense flat round size="sm" icon="remove_done" @click="marcar(false)">
        <q-tooltip>Desactivar todos los visibles</q-tooltip>
      </q-btn>
    </div>

    <q-input
      v-model="filtro"
      dense
      outlined
      clearable
      placeholder="Filtrar permisos…"
      class="q-mb-xs"
    >
      <template #prepend><q-icon name="search" /></template>
    </q-input>

    <div v-if="loading" class="text-center q-pa-md">
      <q-spinner-dots color="primary" size="28px" />
    </div>

    <div v-else class="perm-grupos" :style="{ maxHeight }">
      <div v-if="!grupos.length" class="text-center text-grey-6 q-pa-md">
        Sin permisos que coincidan con el filtro
      </div>
      <div v-for="grupo in grupos" :key="grupo.modulo" class="perm-grupo">
        <div class="perm-grupo__titulo">
          <q-icon :name="icono(grupo.modulo)" size="16px" />
          {{ grupo.modulo }}
          <q-badge rounded color="grey-3" text-color="grey-8" class="q-ml-xs">
            {{ grupo.permisos.filter((p) => seleccionados.has(p.id)).length }}/{{
              grupo.permisos.length
            }}
          </q-badge>
        </div>
        <div class="perm-grid">
          <label
            v-for="p in grupo.permisos"
            :key="p.id"
            class="perm-item"
            :class="{ 'perm-item--on': seleccionados.has(p.id) }"
          >
            <q-checkbox
              :model-value="seleccionados.has(p.id)"
              dense
              size="sm"
              color="primary"
              @update:model-value="alternar(p.id)"
            />
            <span class="perm-item__label">{{ p.nombre }}</span>
            <q-icon name="help_outline" size="13px" class="perm-item__ayuda" />
            <q-tooltip anchor="top middle" self="bottom middle" :offset="[0, 6]" max-width="280px">
              <div class="text-weight-bold q-mb-xs">{{ p.nombre }}</div>
              <div>{{ p.descripcion || 'Sin descripción.' }}</div>
            </q-tooltip>
          </label>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import type { Permiso } from '@/types/usuario';

const props = withDefaults(
  defineProps<{
    permisos: Permiso[]; // catálogo
    modelValue: number[]; // ids seleccionados
    loading?: boolean;
    maxHeight?: string;
  }>(),
  { loading: false, maxHeight: '300px' },
);
const emit = defineEmits<{ 'update:modelValue': [ids: number[]] }>();

const filtro = ref<string | null>('');

const ICONOS: Record<string, string> = {
  Usuarios: 'manage_accounts',
  Clientes: 'groups',
  Productos: 'medication',
  Proveedores: 'local_shipping',
  Compras: 'shopping_cart',
  Ventas: 'point_of_sale',
  Caja: 'lock_clock',
  Reportes: 'summarize',
  Sucursales: 'store',
};
const icono = (modulo: string) => ICONOS[modulo] ?? 'apps';

const seleccionados = computed(() => new Set(props.modelValue));

const sinAcentos = (t: string | null | undefined) =>
  (t ?? '').toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '');

const visibles = computed(() => {
  const q = sinAcentos(filtro.value);
  if (!q) return props.permisos;
  return props.permisos.filter((p) =>
    [p.nombre, p.modulo, p.descripcion].some((t) => sinAcentos(t).includes(q)),
  );
});

const grupos = computed(() => {
  const mapa = new Map<string, Permiso[]>();
  for (const p of visibles.value) {
    mapa.set(p.modulo, [...(mapa.get(p.modulo) ?? []), p]);
  }
  return [...mapa.entries()].map(([modulo, permisos]) => ({ modulo, permisos }));
});

function alternar(id: number) {
  const nuevos = new Set(seleccionados.value);
  if (nuevos.has(id)) nuevos.delete(id);
  else nuevos.add(id);
  emit('update:modelValue', [...nuevos]);
}

// ── Perfiles: Admin (todo) y Vendedor (vender en su sucursal) ──
interface Perfil {
  nombre: string;
  icon: string;
  ayuda: string;
  permisos: string[] | 'todos';
}
const PERFILES: Perfil[] = [
  {
    nombre: 'Admin',
    icon: 'admin_panel_settings',
    ayuda: 'Todos los permisos: dashboard, todas las sucursales, ganancias, usuarios…',
    permisos: 'todos',
  },
  {
    nombre: 'Vendedor',
    icon: 'point_of_sale',
    ayuda:
      'Vender en su sucursal: nueva venta, ver ventas, clientes, productos, ingresos/egresos y vencimientos. Sin dashboard ni ganancias.',
    permisos: [
      'Crear Ventas',
      'Ver Ventas',
      'Registrar Ingresos',
      'Registrar Egresos',
      'Ver Productos',
      'Ver Clientes',
      'Crear Clientes',
      'Ver Vencimientos',
    ],
  },
];

const idsDe = (p: Perfil) =>
  p.permisos === 'todos'
    ? props.permisos.map((x) => x.id)
    : props.permisos.filter((x) => (p.permisos as string[]).includes(x.nombre)).map((x) => x.id);

// Perfil que coincide exactamente con lo marcado (para resaltarlo)
const perfilActual = computed(() => {
  const actual = [...seleccionados.value].sort().join();
  return PERFILES.find((p) => idsDe(p).sort().join() === actual)?.nombre ?? null;
});

function aplicarPerfil(p: Perfil) {
  emit('update:modelValue', idsDe(p));
}

// Solo sobre lo visible con el filtro actual
function marcar(valor: boolean) {
  const nuevos = new Set(seleccionados.value);
  for (const p of visibles.value) {
    if (valor) nuevos.add(p.id);
    else nuevos.delete(p.id);
  }
  emit('update:modelValue', [...nuevos]);
}
</script>

<style scoped>
.perm-grupos {
  overflow-y: auto;
  background: var(--rosa-50);
  border-radius: 8px;
  padding: 8px;
}
.perm-grupo + .perm-grupo {
  margin-top: 10px;
}
.perm-grupo__titulo {
  display: flex;
  align-items: center;
  gap: 5px;
  margin: 0 2px 5px;
  color: #7d3150;
  font-size: 12px;
  font-weight: 700;
  text-transform: uppercase;
}
.perm-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
  gap: 4px;
}
.perm-item {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 3px 8px;
  border-radius: 6px;
  border: 1px solid #eedde5;
  background: #fff;
  cursor: pointer;
  user-select: none;
  transition: background 0.12s;
}
.perm-item:hover {
  background: #fbeef3;
}
.perm-item--on {
  border-color: #e3a5bf;
  background: var(--rosa-100);
}
.perm-item__label {
  font-size: 12px;
  line-height: 1.2;
}
.perm-item__ayuda {
  margin-left: auto;
  color: #b9a3ae;
  flex-shrink: 0;
}
@media (max-width: 599px) {
  .perm-grid {
    grid-template-columns: 1fr;
  }
}
</style>
