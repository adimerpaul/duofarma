<template>
  <q-page class="q-pa-sm">
    <div class="row items-center q-gutter-xs q-mb-xs">
      <div class="text-subtitle1 text-weight-bold q-mr-sm">
        Proveedores <span class="text-caption text-grey-7">({{ proveedores.length }})</span>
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
        v-if="auth.can('Eliminar Proveedores')"
        flat
        dense
        no-caps
        size="sm"
        color="secondary"
        :icon="verEliminados ? 'local_shipping' : 'delete_sweep'"
        :label="verEliminados ? 'Ver activos' : 'Eliminados'"
        @click="alternar"
      />
      <q-btn flat round dense size="sm" color="grey-7" icon="refresh" @click="cargar" />
      <q-btn
        v-if="auth.can('Crear Proveedores') && !verEliminados"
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
      :rows="proveedores"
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
      no-data-label="No hay proveedores"
    >
      <template #body-cell-nombre="props">
        <q-td :props="props">
          <div class="text-weight-bold">
            {{ props.row.nombre }}
            <q-badge v-if="!props.row.activo" color="grey-5" class="q-ml-xs">INACTIVO</q-badge>
          </div>
          <div class="datos">
            <template v-if="props.row.nit">NIT {{ props.row.nit }}</template>
            <template v-if="props.row.contacto"> · {{ props.row.contacto }}</template>
          </div>
        </q-td>
      </template>
      <template #body-cell-acciones="props">
        <q-td :props="props" class="acciones">
          <BtnOpciones :acciones="accionesDe(props.row)" />
        </q-td>
      </template>
    </q-table>

    <q-dialog v-model="dialogo" persistent>
      <q-card style="width: min(96vw, 520px)">
        <q-card-section class="row items-center q-py-xs bg-primary text-white">
          <q-icon name="local_shipping" size="18px" class="q-mr-sm" />
          <span class="text-subtitle2 text-weight-bold">{{
            form.id ? 'Editar proveedor' : 'Nuevo proveedor'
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
            <div class="col-6"><q-input v-model="form.nit" label="NIT" dense outlined /></div>
            <div class="col-6">
              <q-input v-model="form.telefono" label="Teléfono" dense outlined />
            </div>
            <div class="col-6">
              <q-input v-model="form.contacto" label="Contacto / vendedor" dense outlined />
            </div>
            <div class="col-6">
              <q-input v-model="form.email" label="Email" type="email" dense outlined />
            </div>
            <div class="col-12">
              <q-input v-model="form.direccion" label="Dirección" dense outlined />
            </div>
            <div class="col-12 row items-center q-mt-xs">
              <q-toggle v-model="form.activo" label="Activo" dense size="sm" />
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
import { bs } from '@/utils/productos';
import type { Proveedor } from '@/types/producto';
import BtnOpciones, { type Accion } from '@/components/BtnOpciones.vue';

const $q = useQuasar();
const auth = useAuthStore();

const proveedores = ref<Proveedor[]>([]);
const filtro = ref<string | null>('');
const verEliminados = ref(false);
const cargando = ref(false);
const dialogo = ref(false);
const guardando = ref(false);

const vacio = () => ({
  id: null as number | null,
  nombre: '',
  nit: '',
  telefono: '',
  email: '',
  direccion: '',
  contacto: '',
  activo: true,
});
const form = ref(vacio());

const columnas: QTableColumn<Proveedor>[] = [
  { name: 'acciones', label: '', field: 'id', align: 'left' },
  {
    name: 'nombre',
    label: 'Proveedor',
    field: (r) => `${r.nombre} ${r.nit ?? ''} ${r.contacto ?? ''}`,
    align: 'left',
    sortable: true,
  },
  { name: 'telefono', label: 'Teléfono', field: 'telefono', align: 'left' },
  { name: 'email', label: 'Email', field: 'email', align: 'left' },
  { name: 'direccion', label: 'Dirección', field: 'direccion', align: 'left' },
  { name: 'compras', label: 'Compras', field: 'compras', align: 'right', sortable: true },
  {
    name: 'total',
    label: 'Total comprado',
    field: 'total_comprado',
    format: (v: number) => bs(v),
    align: 'right',
    sortable: true,
  },
];

// Solo las acciones que el usuario tiene permitidas
function accionesDe(p: Proveedor): Accion[] {
  if (verEliminados.value) {
    return auth.can('Eliminar Proveedores')
      ? [{ label: 'Restaurar', icon: 'restore', color: 'positive', fn: () => restaurar(p) }]
      : [];
  }
  const acciones: Accion[] = [];
  if (auth.can('Editar Proveedores'))
    acciones.push({ label: 'Editar', icon: 'edit', fn: () => abrir(p) });
  if (auth.can('Eliminar Proveedores'))
    acciones.push({ label: 'Eliminar', icon: 'delete', color: 'negative', fn: () => eliminar(p) });
  return acciones;
}

function avisar(tipo: 'positive' | 'negative', message: string) {
  $q.notify({ type: tipo, message, position: 'top', timeout: 1500 });
}

async function cargar() {
  cargando.value = true;
  try {
    proveedores.value = (
      await api.get<Proveedor[]>('/proveedores', { params: { eliminados: verEliminados.value } })
    ).data;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargando.value = false;
  }
}

function alternar() {
  verEliminados.value = !verEliminados.value;
  void cargar();
}

function abrir(p: Proveedor | null) {
  form.value = p
    ? {
        id: p.id,
        nombre: p.nombre,
        nit: p.nit ?? '',
        telefono: p.telefono ?? '',
        email: p.email ?? '',
        direccion: p.direccion ?? '',
        contacto: p.contacto ?? '',
        activo: p.activo,
      }
    : vacio();
  dialogo.value = true;
}

async function guardar() {
  guardando.value = true;
  const { id, ...datos } = form.value;
  try {
    if (id) await api.put(`/proveedores/${id}`, datos);
    else await api.post('/proveedores', datos);
    dialogo.value = false;
    avisar('positive', id ? 'Proveedor actualizado' : 'Proveedor creado');
    await cargar();
  } catch (error) {
    avisar('negative', mensajeError(error, 'Error al guardar'));
  } finally {
    guardando.value = false;
  }
}

function eliminar(p: Proveedor) {
  $q.dialog({
    title: 'Eliminar proveedor',
    message: `¿Eliminar a <b>${p.nombre}</b>? Sus compras se conservan.`,
    html: true,
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Eliminar', color: 'negative', unelevated: true },
  }).onOk(() => {
    api
      .delete(`/proveedores/${p.id}`)
      .then(() => {
        avisar('positive', 'Proveedor eliminado');
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

function restaurar(p: Proveedor) {
  api
    .put(`/proveedores/${p.id}/restore`)
    .then(() => {
      avisar('positive', 'Proveedor restaurado');
      return cargar();
    })
    .catch((error) => avisar('negative', mensajeError(error)));
}

onMounted(cargar);
</script>

<style scoped>
.buscador {
  width: 240px;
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
