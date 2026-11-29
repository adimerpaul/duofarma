<template>
  <q-page class="q-pa-sm">
    <div class="row items-center q-gutter-xs q-mb-xs">
      <div class="text-subtitle1 text-weight-bold q-mr-sm">
        Clientes <span class="text-caption text-grey-7">({{ clientes.length }})</span>
      </div>
      <q-input
        v-model="buscar"
        placeholder="Buscar por nombre o CI/NIT…"
        dense
        outlined
        clearable
        debounce="300"
        bg-color="white"
        class="buscador"
      >
        <template #prepend><q-icon name="search" size="18px" /></template>
      </q-input>
      <q-space />
      <q-btn
        v-if="auth.can('Eliminar Clientes')"
        flat
        dense
        no-caps
        size="sm"
        color="secondary"
        :icon="verEliminados ? 'groups' : 'delete_sweep'"
        :label="verEliminados ? 'Ver activos' : 'Eliminados'"
        @click="alternar"
      />
      <q-btn flat round dense size="sm" color="grey-7" icon="refresh" @click="cargar" />
      <q-btn
        v-if="auth.can('Crear Clientes') && !verEliminados"
        unelevated
        dense
        no-caps
        size="sm"
        color="primary"
        icon="add"
        label="Nuevo"
        class="q-px-sm"
        @click="abrir(null)"
      />
    </div>

    <q-table
      :rows="clientes"
      :columns="columnas"
      row-key="id"
      flat
      bordered
      dense
      class="tabla"
      table-header-class="tabla-header"
      :rows-per-page-options="[0]"
      :loading="cargando"
      no-data-label="No hay clientes"
    >
      <template #body-cell-nombre="props">
        <q-td :props="props">
          <div class="text-weight-bold">{{ props.row.nombre }}</div>
          <div v-if="props.row.ci_nit" class="datos">CI/NIT {{ props.row.ci_nit }}</div>
        </q-td>
      </template>
      <template #body-cell-acciones="props">
        <q-td :props="props" class="acciones">
          <BtnOpciones :acciones="accionesDe(props.row)" />
        </q-td>
      </template>
    </q-table>
    <div v-if="clientes.length >= LIMITE" class="text-caption text-grey-7 q-mt-xs">
      Se muestran los primeros {{ LIMITE }}. Usa el buscador para encontrar a otros.
    </div>

    <q-dialog v-model="dialogo" persistent>
      <q-card style="width: min(96vw, 520px)">
        <q-card-section class="row items-center q-py-xs bg-primary text-white">
          <q-icon name="person" size="18px" class="q-mr-sm" />
          <span class="text-subtitle2 text-weight-bold">{{
            form.id ? 'Editar cliente' : 'Nuevo cliente'
          }}</span>
          <q-space />
          <q-btn icon="close" flat round dense size="sm" @click="dialogo = false" />
        </q-card-section>
        <q-card-section class="q-pa-sm">
          <q-form class="row q-col-gutter-xs" @submit.prevent="guardar">
            <div class="col-12">
              <q-input
                v-model="form.nombre"
                label="Nombre / razón social *"
                dense
                outlined
                autofocus
                hide-bottom-space
                :rules="[(v) => !!v?.trim() || 'Requerido']"
              />
            </div>
            <div class="col-6">
              <q-input v-model="form.ci_nit" label="CI / NIT" dense outlined />
            </div>
            <div class="col-6">
              <q-input v-model="form.telefono" label="Teléfono" dense outlined />
            </div>
            <div class="col-12">
              <q-input v-model="form.email" label="Email" type="email" dense outlined />
            </div>
            <div class="col-12">
              <q-input v-model="form.direccion" label="Dirección" dense outlined />
            </div>
            <div class="col-12 row justify-end q-mt-xs">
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
import { onMounted, ref, watch } from 'vue';
import { useQuasar, type QTableColumn } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import { bs } from '@/utils/productos';
import type { Cliente } from '@/types/cliente';
import BtnOpciones, { type Accion } from '@/components/BtnOpciones.vue';

const LIMITE = 200;

const $q = useQuasar();
const auth = useAuthStore();

const clientes = ref<Cliente[]>([]);
const buscar = ref<string | null>('');
const verEliminados = ref(false);
const cargando = ref(false);
const dialogo = ref(false);
const guardando = ref(false);

const vacio = () => ({
  id: null as number | null,
  nombre: '',
  ci_nit: '',
  telefono: '',
  email: '',
  direccion: '',
});
const form = ref(vacio());

// Opciones de cada fila según permisos (el cliente S/N no se edita ni se elimina)
function accionesDe(c: Cliente): Accion[] {
  if (verEliminados.value) {
    return auth.can('Eliminar Clientes')
      ? [{ label: 'Restaurar', icon: 'restore', color: 'positive', fn: () => restaurar(c) }]
      : [];
  }
  if (c.ci_nit === '0') return [];
  const acciones: Accion[] = [];
  if (auth.can('Editar Clientes'))
    acciones.push({ label: 'Editar', icon: 'edit', color: 'primary', fn: () => abrir(c) });
  if (auth.can('Eliminar Clientes'))
    acciones.push({ label: 'Eliminar', icon: 'delete', color: 'negative', fn: () => eliminar(c) });
  return acciones;
}

const columnas: QTableColumn<Cliente>[] = [
  { name: 'acciones', label: '', field: 'id', align: 'left' },
  { name: 'nombre', label: 'Cliente', field: 'nombre', align: 'left', sortable: true },
  { name: 'telefono', label: 'Teléfono', field: 'telefono', align: 'left' },
  { name: 'email', label: 'Email', field: 'email', align: 'left' },
  { name: 'direccion', label: 'Dirección', field: 'direccion', align: 'left' },
  { name: 'ventas', label: 'Ventas', field: 'ventas', align: 'right', sortable: true },
  {
    name: 'total',
    label: 'Total comprado',
    field: 'total_vendido',
    format: (v: number) => bs(v),
    align: 'right',
    sortable: true,
  },
];

function avisar(tipo: 'positive' | 'negative', message: string) {
  $q.notify({ type: tipo, message, position: 'top', timeout: 1500 });
}

async function cargar() {
  cargando.value = true;
  try {
    clientes.value = (
      await api.get<Cliente[]>('/clientes', {
        params: { buscar: buscar.value ?? '', eliminados: verEliminados.value, limite: LIMITE },
      })
    ).data;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargando.value = false;
  }
}

watch(buscar, () => void cargar());

function alternar() {
  verEliminados.value = !verEliminados.value;
  void cargar();
}

function abrir(c: Cliente | null) {
  form.value = c
    ? {
        id: c.id,
        nombre: c.nombre,
        ci_nit: c.ci_nit ?? '',
        telefono: c.telefono ?? '',
        email: c.email ?? '',
        direccion: c.direccion ?? '',
      }
    : vacio();
  dialogo.value = true;
}

async function guardar() {
  guardando.value = true;
  const { id, ...datos } = form.value;
  try {
    if (id) await api.put(`/clientes/${id}`, datos);
    else await api.post('/clientes', datos);
    dialogo.value = false;
    avisar('positive', id ? 'Cliente actualizado' : 'Cliente creado');
    await cargar();
  } catch (error) {
    avisar('negative', mensajeError(error, 'Error al guardar'));
  } finally {
    guardando.value = false;
  }
}

function eliminar(c: Cliente) {
  $q.dialog({
    title: 'Eliminar cliente',
    message: `¿Eliminar a <b>${c.nombre}</b>? Sus ventas se conservan.`,
    html: true,
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Eliminar', color: 'negative', unelevated: true },
  }).onOk(() => {
    api
      .delete(`/clientes/${c.id}`)
      .then(() => {
        avisar('positive', 'Cliente eliminado');
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

function restaurar(c: Cliente) {
  api
    .put(`/clientes/${c.id}/restore`)
    .then(() => {
      avisar('positive', 'Cliente restaurado');
      return cargar();
    })
    .catch((error) => avisar('negative', mensajeError(error)));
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
}
.acciones {
  white-space: nowrap;
  width: 1%;
}
</style>
