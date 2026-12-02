<template>
  <q-page class="q-pa-sm">
    <div class="row items-center q-gutter-xs q-mb-xs">
      <div class="text-subtitle1 text-weight-bold q-mr-sm">
        Sucursales <span class="text-caption text-grey-7">({{ sucursales.length }})</span>
      </div>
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
      <q-space />
      <q-btn
        v-if="auth.can('Eliminar Sucursales')"
        flat
        dense
        no-caps
        size="sm"
        color="secondary"
        :icon="verEliminadas ? 'store' : 'delete_sweep'"
        :label="verEliminadas ? 'Ver activas' : 'Eliminadas'"
        @click="alternar"
      />
      <q-btn flat round dense size="sm" color="grey-7" icon="refresh" @click="cargar" />
      <q-btn
        v-if="auth.can('Crear Sucursales') && !verEliminadas"
        unelevated
        dense
        no-caps
        size="sm"
        color="primary"
        icon="add"
        label="Nueva"
        class="q-px-sm"
        @click="abrir(null)"
      />
    </div>

    <q-table
      :rows="sucursales"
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
      no-data-label="No hay sucursales"
    >
      <template #body-cell-acciones="props">
        <q-td :props="props">
          <BtnOpciones :acciones="accionesDe(props.row)" />
        </q-td>
      </template>
      <template #body-cell-nombre="props">
        <q-td :props="props">
          <div class="row items-center no-wrap">
            <q-icon
              name="store"
              size="18px"
              class="q-mr-sm"
              :style="{ color: props.row.color || colorAutomatico(props.row.id) }"
            />
            <span class="text-weight-bold">{{ props.row.nombre }}</span>
            <q-badge v-if="props.row.id === auth.user?.sucursal_id" color="accent" class="q-ml-xs"
              >Tu sucursal</q-badge
            >
          </div>
        </q-td>
      </template>
      <template #body-cell-activo="props">
        <q-td :props="props">
          <span class="estado" :class="props.row.activo ? 'estado--ok' : 'estado--no'">
            {{ props.row.activo ? 'Activa' : 'Inactiva' }}
          </span>
        </q-td>
      </template>
    </q-table>

    <q-dialog v-model="dialogo" persistent>
      <q-card style="width: min(96vw, 460px)">
        <q-card-section class="row items-center q-py-xs bg-primary text-white">
          <q-icon name="store" size="18px" class="q-mr-sm" />
          <span class="text-subtitle2 text-weight-bold">{{
            form.id ? 'Editar sucursal' : 'Nueva sucursal'
          }}</span>
          <q-space />
          <q-btn icon="close" flat round dense size="sm" @click="dialogo = false" />
        </q-card-section>
        <q-card-section class="q-pa-sm">
          <q-form class="row q-col-gutter-xs" @submit.prevent="guardar">
            <div class="col-12">
              <q-input
                v-model="form.nombre"
                label="Nombre *"
                dense
                outlined
                autofocus
                hide-bottom-space
                :rules="[(v) => !!v?.trim() || 'Requerido']"
              />
            </div>
            <div class="col-12">
              <q-input v-model="form.direccion" label="Dirección" dense outlined />
            </div>
            <div class="col-6">
              <q-input v-model="form.telefono" label="Teléfono" dense outlined />
            </div>
            <!-- Color: se ve en el menú, el encabezado y al vender -->
            <div class="col-12 q-mt-xs">
              <div class="text-caption text-grey-7 q-mb-xs">
                Color (para saber en qué sucursal se está trabajando)
              </div>
              <div class="row items-center q-gutter-xs">
                <button
                  v-for="c in COLORES"
                  :key="c"
                  type="button"
                  class="muestra"
                  :class="{ 'muestra--elegida': form.color.toUpperCase() === c }"
                  :style="{ background: c }"
                  :aria-label="`Color ${c}`"
                  @click="form.color = c"
                />
                <q-btn round dense flat size="sm" icon="palette" color="grey-8">
                  <q-tooltip>Otro color</q-tooltip>
                  <q-popup-proxy>
                    <q-color v-model="form.color" format-model="hex" no-header-tabs />
                  </q-popup-proxy>
                </q-btn>
              </div>
              <div
                class="vista-color row items-center no-wrap q-mt-sm"
                :style="{ background: form.color || '#757575' }"
              >
                <q-icon name="store" size="18px" class="q-mr-sm" />
                <span class="text-weight-bold ellipsis">
                  {{ form.nombre.trim().toUpperCase() || 'NOMBRE DE LA SUCURSAL' }}
                </span>
              </div>
            </div>
            <div class="col-12 row items-center q-mt-xs">
              <q-toggle v-model="form.activo" label="Activa" dense size="sm" />
              <q-space />
              <q-btn flat dense no-caps color="grey-7" label="Cancelar" @click="dialogo = false" />
              <q-btn
                type="submit"
                unelevated
                dense
                no-caps
                color="primary"
                icon="save"
                label="Guardar"
                class="q-px-sm q-ml-sm"
                :loading="guardando"
              />
            </div>
          </q-form>
        </q-card-section>
      </q-card>
    </q-dialog>
  </q-page>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { useQuasar, type QTableColumn } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import type { Sucursal } from '@/types/sucursal';
import BtnOpciones, { type Accion } from '@/components/BtnOpciones.vue';
import { COLORES, colorAutomatico } from '@/utils/sucursal';

const $q = useQuasar();
const auth = useAuthStore();

const sucursales = ref<Sucursal[]>([]);
const filtro = ref<string | null>('');
const verEliminadas = ref(false);
const cargando = ref(false);
const dialogo = ref(false);
const guardando = ref(false);

const vacio = () => ({
  id: null as number | null,
  nombre: '',
  direccion: '',
  telefono: '',
  color: '',
  activo: true,
});
const form = ref(vacio());

const columnas: QTableColumn<Sucursal>[] = [
  { name: 'acciones', label: '', field: 'id', align: 'left' },
  { name: 'nombre', label: 'Sucursal', field: 'nombre', align: 'left', sortable: true },
  { name: 'direccion', label: 'Dirección', field: 'direccion', align: 'left' },
  { name: 'telefono', label: 'Teléfono', field: 'telefono', align: 'left' },
  { name: 'usuarios', label: 'Usuarios', field: 'usuarios', align: 'right', sortable: true },
  { name: 'activo', label: 'Estado', field: 'activo', align: 'center' },
];

function accionesDe(s: Sucursal): Accion[] {
  if (verEliminadas.value) {
    return auth.can('Eliminar Sucursales')
      ? [{ label: 'Restaurar', icon: 'restore', color: 'positive', fn: () => restaurar(s) }]
      : [];
  }
  const acciones: Accion[] = [];
  if (auth.can('Editar Sucursales'))
    acciones.push({ label: 'Editar', icon: 'edit', fn: () => abrir(s) });
  if (auth.can('Eliminar Sucursales'))
    acciones.push({ label: 'Eliminar', icon: 'delete', color: 'negative', fn: () => eliminar(s) });
  return acciones;
}

function avisar(tipo: 'positive' | 'negative', message: string) {
  $q.notify({ type: tipo, message, position: 'top', timeout: 1800 });
}

async function cargar() {
  cargando.value = true;
  try {
    sucursales.value = (
      await api.get<Sucursal[]>('/sucursales', { params: { eliminadas: verEliminadas.value } })
    ).data;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargando.value = false;
  }
}

function alternar() {
  verEliminadas.value = !verEliminadas.value;
  void cargar();
}

function abrir(s: Sucursal | null) {
  form.value = s
    ? {
        id: s.id,
        nombre: s.nombre,
        direccion: s.direccion ?? '',
        telefono: s.telefono ?? '',
        color: s.color || colorAutomatico(s.id),
        activo: s.activo,
      }
    : // Nueva: un color que todavía no use otra sucursal
      {
        ...vacio(),
        color:
          COLORES.find((c) => !sucursales.value.some((s) => s.color?.toUpperCase() === c)) ??
          COLORES[0]!,
      };
  dialogo.value = true;
}

async function guardar() {
  guardando.value = true;
  const { id, ...datos } = form.value;
  try {
    if (id) await api.put(`/sucursales/${id}`, datos);
    else await api.post('/sucursales', datos);
    dialogo.value = false;
    avisar('positive', id ? 'Sucursal actualizada' : 'Sucursal creada');
    await cargar();
    // El menú y el encabezado toman el nombre y color nuevos
    await auth.cargarUsuario().catch(() => undefined);
  } catch (error) {
    avisar('negative', mensajeError(error, 'Error al guardar'));
  } finally {
    guardando.value = false;
  }
}

function eliminar(s: Sucursal) {
  $q.dialog({
    title: 'Eliminar sucursal',
    message: `¿Eliminar <b>${s.nombre}</b>? Sus ventas se conservan.`,
    html: true,
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Eliminar', color: 'negative', unelevated: true },
  }).onOk(() => {
    api
      .delete(`/sucursales/${s.id}`)
      .then(() => {
        avisar('positive', 'Sucursal eliminada');
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

function restaurar(s: Sucursal) {
  api
    .put(`/sucursales/${s.id}/restore`)
    .then(() => {
      avisar('positive', 'Sucursal restaurada');
      return cargar();
    })
    .catch((error) => avisar('negative', mensajeError(error)));
}

onMounted(cargar);
</script>

<style scoped>
.buscador {
  width: 220px;
}
.buscador :deep(.q-field__control),
.buscador :deep(.q-field__marginal) {
  height: 32px;
  min-height: 32px;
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
.muestra {
  width: 26px;
  height: 26px;
  border-radius: 50%;
  border: 2px solid #ffffff;
  box-shadow: 0 0 0 1px #cfcfcf;
  cursor: pointer;
  padding: 0;
}
.muestra--elegida {
  box-shadow: 0 0 0 3px #424242;
}
.vista-color {
  padding: 6px 10px;
  border-radius: 8px;
  color: #ffffff;
  font-size: 13px;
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
  background: #eeeeee;
  color: #757575;
}
</style>
