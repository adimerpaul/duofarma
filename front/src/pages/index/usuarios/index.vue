<template>
  <q-page class="q-pa-md">
    <!-- Encabezado -->
    <div class="row items-end q-col-gutter-sm q-mb-md">
      <div class="col-12 col-sm">
        <div class="text-h5 text-weight-bold">Usuarios</div>
        <div class="text-body2 text-grey-7">
          {{
            verEliminados
              ? 'Usuarios eliminados, se pueden restaurar'
              : 'Cuentas con acceso al sistema'
          }}
        </div>
      </div>
      <div class="col-12 col-sm-auto row items-center q-gutter-sm">
        <q-input
          v-model="filtro"
          placeholder="Buscar…"
          dense
          outlined
          rounded
          clearable
          bg-color="white"
          style="width: 210px"
        >
          <template #prepend><q-icon name="search" /></template>
        </q-input>
        <q-btn
          v-if="auth.can('Eliminar Usuarios')"
          :outline="!verEliminados"
          :unelevated="verEliminados"
          rounded
          no-caps
          color="secondary"
          :icon="verEliminados ? 'group' : 'delete_sweep'"
          :label="verEliminados ? 'Ver activos' : 'Eliminados'"
          @click="alternarEliminados"
        />
        <q-btn outline round dense color="grey-7" icon="refresh" @click="cargar">
          <q-tooltip>Actualizar</q-tooltip>
        </q-btn>
        <q-btn
          v-if="auth.can('Crear Usuarios') && !verEliminados"
          rounded
          unelevated
          no-caps
          color="primary"
          label="Nuevo usuario"
          icon="person_add"
          @click="abrirNuevo"
        />
      </div>
    </div>

    <!-- Tabla de usuarios activos -->
    <q-table
      v-if="!verEliminados"
      :rows="usuarios"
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
      no-data-label="No hay usuarios"
      no-results-label="Sin resultados para la búsqueda"
    >
      <template #body-cell-usuario="props">
        <q-td :props="props">
          <div class="row items-center no-wrap q-gutter-xs">
            <UsuarioAvatar :nombre="props.row.nombre" :avatar="props.row.avatar" size="28px" />
            <div style="line-height: 1.15">
              <div class="text-weight-medium">
                {{ props.row.nombre }}
                <q-badge v-if="props.row.id === auth.user?.id" color="accent" class="q-ml-xs"
                  >Tú</q-badge
                >
              </div>
              <div class="text-caption text-grey-7">@{{ props.row.username }}</div>
            </div>
          </div>
        </q-td>
      </template>

      <template #body-cell-contacto="props">
        <q-td :props="props">
          <div style="line-height: 1.15">
            <div v-if="props.row.ci">CI {{ props.row.ci }}</div>
            <div class="text-caption text-grey-7">
              {{ [props.row.celular, props.row.email].filter(Boolean).join(' · ') }}
            </div>
            <span v-if="!props.row.ci && !props.row.celular && !props.row.email" class="text-grey-5"
              >—</span
            >
          </div>
        </q-td>
      </template>

      <template #body-cell-estado="props">
        <q-td :props="props">
          <q-badge
            v-if="props.row.bloqueado"
            rounded
            color="red-1"
            text-color="negative"
            class="text-weight-bold"
          >
            <q-icon name="block" size="12px" class="q-mr-xs" />Bloqueado
          </q-badge>
          <q-badge v-else rounded color="green-1" text-color="positive" class="text-weight-bold"
            >Activo</q-badge
          >
          <q-icon
            v-if="props.row.debe_cambiar_password"
            name="lock_reset"
            color="warning"
            size="18px"
            class="q-ml-xs"
          >
            <q-tooltip>Debe cambiar su contraseña al entrar</q-tooltip>
          </q-icon>
        </q-td>
      </template>

      <template #body-cell-permisos="props">
        <q-td :props="props">
          <q-badge
            rounded
            :color="
              props.row.todos_los_permisos
                ? 'secondary'
                : props.row.permisos_count
                  ? 'pink-1'
                  : 'grey-3'
            "
            :text-color="
              props.row.todos_los_permisos
                ? 'white'
                : props.row.permisos_count
                  ? 'primary'
                  : 'grey-7'
            "
            :class="{ 'cursor-pointer': puedeGestionar(props.row) }"
            @click="puedeGestionar(props.row) && abrirPermisos(props.row)"
          >
            {{
              props.row.todos_los_permisos
                ? 'Todos los permisos'
                : props.row.permisos_count
                  ? `${props.row.permisos_count} permisos`
                  : 'Sin permisos'
            }}
            <q-tooltip v-if="puedeGestionar(props.row)">Administrar permisos</q-tooltip>
          </q-badge>
        </q-td>
      </template>

      <template #body-cell-acciones="props">
        <q-td :props="props">
          <BtnOpciones :acciones="accionesDe(props.row)" />
        </q-td>
      </template>
    </q-table>

    <!-- Tabla de eliminados -->
    <q-table
      v-else
      :rows="eliminados"
      :columns="columnasEliminados"
      row-key="id"
      flat
      bordered
      dense
      class="tabla"
      table-header-class="tabla-header"
      :rows-per-page-options="[0]"
      :filter="filtro ?? ''"
      :loading="cargando"
      no-data-label="No hay usuarios eliminados"
    >
      <template #body-cell-usuario="props">
        <q-td :props="props">
          <div class="row items-center no-wrap q-gutter-sm">
            <UsuarioAvatar :nombre="props.row.nombre" :avatar="props.row.avatar" size="32px" />
            <div style="line-height: 1.2">
              <div>{{ props.row.nombre }}</div>
              <div class="text-caption text-grey-7">@{{ props.row.username }}</div>
            </div>
          </div>
        </q-td>
      </template>
      <template #body-cell-acciones="props">
        <q-td :props="props">
          <q-btn
            dense
            rounded
            unelevated
            no-caps
            size="11px"
            color="positive"
            icon="restore"
            label="Restaurar"
            @click="restaurar(props.row)"
          />
        </q-td>
      </template>
    </q-table>

    <!-- Diálogo: crear / editar usuario -->
    <q-dialog v-model="dialogo" persistent :maximized="$q.screen.lt.sm">
      <q-card class="dialogo-card">
        <q-card-section class="row items-center q-py-sm bg-primary text-white">
          <q-icon :name="form.id ? 'edit' : 'person_add'" size="20px" class="q-mr-sm" />
          <span class="text-subtitle1 text-weight-bold">{{
            form.id ? 'Editar usuario' : 'Nuevo usuario'
          }}</span>
          <q-space />
          <q-btn icon="close" flat round dense @click="dialogo = false" />
        </q-card-section>

        <q-card-section class="dialogo-body">
          <q-form @submit.prevent="guardar">
            <div class="row q-col-gutter-md items-start">
              <!-- Foto -->
              <div class="col-12 col-sm-auto column items-center">
                <div class="foto" @click="inputFoto?.click()">
                  <UsuarioAvatar
                    :nombre="form.nombre"
                    :avatar="quitarFoto ? null : form.avatar"
                    :preview="fotoPreview"
                    size="96px"
                  />
                  <div class="foto__overlay">
                    <q-icon name="photo_camera" size="26px" color="white" />
                  </div>
                </div>
                <input
                  ref="inputFoto"
                  type="file"
                  accept="image/*"
                  class="hidden"
                  @change="elegirFoto"
                />
                <div class="text-caption text-grey-6 q-mt-xs">Foto</div>
                <q-btn
                  v-if="fotoPreview || (form.avatar && !quitarFoto)"
                  flat
                  dense
                  no-caps
                  size="sm"
                  color="negative"
                  icon="delete"
                  label="Quitar"
                  @click="borrarFoto"
                />
              </div>

              <!-- Datos -->
              <div class="col">
                <div class="row q-col-gutter-sm">
                  <div class="col-12">
                    <q-input
                      v-model="form.nombre"
                      label="Nombre completo *"
                      dense
                      outlined
                      :rules="[(v) => !!v?.trim() || 'Requerido']"
                    />
                  </div>
                  <div class="col-12 col-sm-6">
                    <q-input
                      v-model="form.username"
                      label="Nombre de usuario *"
                      dense
                      outlined
                      autocomplete="off"
                      :rules="[
                        (v) => (v?.trim().length ?? 0) >= 3 || 'Mínimo 3 caracteres',
                        (v) => !/\s/.test(v ?? '') || 'Sin espacios',
                      ]"
                    />
                  </div>
                  <div class="col-12 col-sm-6">
                    <q-input v-model="form.ci" label="Cédula de identidad" dense outlined />
                  </div>
                  <div class="col-12 col-sm-6">
                    <q-select
                      v-model="form.sucursal_id"
                      :options="sucursalesActivas"
                      option-value="id"
                      option-label="nombre"
                      emit-value
                      map-options
                      label="Sucursal *"
                      dense
                      outlined
                      :rules="[(v) => !!v || 'Elige la sucursal']"
                    >
                      <template #prepend><q-icon name="store" size="18px" /></template>
                    </q-select>
                  </div>
                  <div class="col-12 col-sm-6">
                    <q-input
                      v-model="form.email"
                      label="Email"
                      type="email"
                      dense
                      outlined
                      :rules="[(v) => !v || v.includes('@') || 'Email inválido']"
                    />
                  </div>
                  <div class="col-12 col-sm-6">
                    <q-input v-model="form.celular" label="Celular" dense outlined />
                  </div>
                  <div v-if="!form.id" class="col-12 col-sm-6">
                    <q-input
                      v-model="form.password"
                      label="Contraseña"
                      dense
                      outlined
                      autocomplete="new-password"
                      hint="Vacío = 123456. La cambiará al entrar."
                      :rules="[(v) => !v || v.length >= 6 || 'Mínimo 6 caracteres']"
                    />
                  </div>
                </div>
              </div>
            </div>

            <!-- Permisos -->
            <template v-if="auth.can('Gestionar Permisos')">
              <q-separator class="q-my-md" />
              <q-banner v-if="esYo" rounded dense class="bg-pink-1 text-secondary">
                <template #avatar><q-icon name="info" color="secondary" /></template>
                Tus propios permisos solo los puede cambiar otro usuario con "Gestionar Permisos".
              </q-banner>
              <PermisosSelector
                v-else
                v-model="form.permisos"
                :permisos="catalogo"
                :loading="cargandoPermisos"
              />
            </template>

            <div class="row justify-end q-gutter-sm q-mt-md">
              <q-btn flat no-caps color="grey-7" label="Cancelar" @click="dialogo = false" />
              <q-btn
                type="submit"
                unelevated
                no-caps
                color="primary"
                icon="save"
                :label="form.id ? 'Guardar cambios' : 'Crear usuario'"
                :loading="guardando"
              />
            </div>
          </q-form>
        </q-card-section>
      </q-card>
    </q-dialog>

    <!-- Diálogo: solo permisos -->
    <q-dialog v-model="dialogoPermisos" persistent :maximized="$q.screen.lt.sm">
      <q-card class="dialogo-card">
        <q-card-section class="row items-center q-py-sm bg-primary text-white">
          <q-icon name="admin_panel_settings" size="20px" class="q-mr-sm" />
          <div class="column">
            <span class="text-subtitle1 text-weight-bold">Permisos</span>
            <span class="text-caption">{{ form.nombre }} (@{{ form.username }})</span>
          </div>
          <q-space />
          <q-btn icon="close" flat round dense @click="dialogoPermisos = false" />
        </q-card-section>
        <q-card-section class="dialogo-body">
          <div class="text-caption text-grey-7 q-mb-sm">
            Pasa el cursor sobre un permiso para ver qué habilita.
          </div>
          <PermisosSelector
            v-model="form.permisos"
            :permisos="catalogo"
            :loading="cargandoPermisos"
            max-height="52vh"
          />
          <div class="row justify-end q-gutter-sm q-mt-md">
            <q-btn flat no-caps color="grey-7" label="Cancelar" @click="dialogoPermisos = false" />
            <q-btn
              unelevated
              no-caps
              color="primary"
              icon="save"
              label="Guardar permisos"
              :loading="guardando"
              @click="guardarPermisos"
            />
          </div>
        </q-card-section>
      </q-card>
    </q-dialog>
  </q-page>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useQuasar, type QTableColumn } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import { fechaHora } from '@/utils/formato';
import type { Permiso, Usuario, UsuarioFila } from '@/types/usuario';
import type { Sucursal } from '@/types/sucursal';
import UsuarioAvatar from '@/components/UsuarioAvatar.vue';
import PermisosSelector from '@/components/PermisosSelector.vue';
import BtnOpciones, { type Accion } from '@/components/BtnOpciones.vue';

interface Formulario {
  id: number | null;
  nombre: string;
  username: string;
  email: string;
  celular: string;
  ci: string;
  sucursal_id: number | null;
  password: string;
  avatar: string | null;
  permisos: number[];
}

const $q = useQuasar();
const auth = useAuthStore();

// Sucursales (para elegir la del usuario y mostrar su nombre en la tabla)
const sucursales = ref<Sucursal[]>([]);
const sucursalesActivas = computed(() => sucursales.value.filter((s) => s.activo));
const nombreSucursal = (id: number | null) =>
  sucursales.value.find((s) => s.id === id)?.nombre ?? '—';

const usuarios = ref<UsuarioFila[]>([]);
const eliminados = ref<Usuario[]>([]);
const verEliminados = ref(false);
const filtro = ref<string | null>('');
const cargando = ref(false);

const dialogo = ref(false);
const dialogoPermisos = ref(false);
const guardando = ref(false);
const form = ref<Formulario>(formularioVacio());

const catalogo = ref<Permiso[]>([]);
const cargandoPermisos = ref(false);

const inputFoto = ref<HTMLInputElement | null>(null);
const fotoArchivo = ref<File | null>(null);
const fotoPreview = ref<string | null>(null);
const quitarFoto = ref(false);

const columnas: QTableColumn<UsuarioFila>[] = [
  { name: 'acciones', label: '', field: 'id', align: 'center' },
  {
    name: 'usuario',
    label: 'Usuario',
    field: (r) => `${r.nombre} ${r.username}`,
    align: 'left',
    sortable: true,
  },
  {
    name: 'contacto',
    label: 'Contacto',
    field: (r) => [r.ci, r.celular, r.email].filter(Boolean).join(' '),
    align: 'left',
  },
  {
    name: 'estado',
    label: 'Estado',
    field: (r) => (r.bloqueado ? 'Bloqueado' : 'Activo'),
    align: 'left',
    sortable: true,
  },
  {
    name: 'sucursal',
    label: 'Sucursal',
    field: (r) => nombreSucursal(r.sucursal_id),
    align: 'left',
    sortable: true,
  },
  { name: 'permisos', label: 'Permisos', field: 'permisos_count', align: 'left' },
];

const columnasEliminados: QTableColumn<Usuario>[] = [
  { name: 'acciones', label: '', field: 'id', align: 'center' },
  { name: 'usuario', label: 'Usuario', field: (r) => `${r.nombre} ${r.username}`, align: 'left' },
  { name: 'ci', label: 'CI', field: 'ci', align: 'left' },
  {
    name: 'eliminado',
    label: 'Eliminado el',
    field: 'deleted_at',
    format: (v: string) => fechaHora(v),
    align: 'left',
  },
];

// ¿El formulario abierto es el del usuario logueado?
const esYo = computed(() => form.value.id !== null && form.value.id === auth.user?.id);

function formularioVacio(): Formulario {
  return {
    id: null,
    nombre: '',
    username: '',
    email: '',
    celular: '',
    ci: '',
    // Por defecto, la sucursal de quien lo crea
    sucursal_id: auth.user?.sucursal_id ?? sucursalesActivas.value[0]?.id ?? null,
    password: '',
    avatar: null,
    permisos: [],
  };
}

async function cargarSucursales() {
  try {
    sucursales.value = (await api.get<Sucursal[]>('/sucursales')).data;
  } catch (error) {
    avisar('negative', mensajeError(error, 'No se pudieron cargar las sucursales'));
  }
}

// Sin roles: cualquiera con "Gestionar Permisos" administra los permisos
// de los demás (los propios no, para no quitarse acceso por error)
function puedeGestionar(u: Usuario) {
  return auth.can('Gestionar Permisos') && u.id !== auth.user?.id;
}

function accionesDe(u: UsuarioFila): Accion[] {
  const yo = u.id === auth.user?.id;
  const acciones: Accion[] = [];
  if (auth.can('Editar Usuarios'))
    acciones.push({ label: 'Editar', icon: 'edit', fn: () => abrirEditar(u) });
  if (puedeGestionar(u))
    acciones.push({
      label: 'Permisos',
      icon: 'admin_panel_settings',
      color: 'primary',
      fn: () => abrirPermisos(u),
    });
  if (auth.can('Editar Usuarios') && !yo) {
    acciones.push({
      label: 'Restablecer contraseña',
      icon: 'lock_reset',
      fn: () => restablecer(u),
    });
    acciones.push(
      u.bloqueado
        ? {
            label: 'Desbloquear',
            icon: 'lock_open',
            color: 'positive',
            fn: () => alternarBloqueo(u),
          }
        : { label: 'Bloquear', icon: 'block', color: 'warning', fn: () => alternarBloqueo(u) },
    );
  }
  if (auth.can('Eliminar Usuarios') && !yo)
    acciones.push({ label: 'Eliminar', icon: 'delete', color: 'negative', fn: () => eliminar(u) });
  return acciones;
}

function avisar(tipo: 'positive' | 'negative', message: string) {
  $q.notify({ type: tipo, message, position: 'top' });
}

function confirmar(titulo: string, mensaje: string, ok = 'Confirmar', color = 'primary') {
  return $q.dialog({
    title: titulo,
    message: mensaje,
    html: true,
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: ok, color, unelevated: true },
  });
}

// ── Carga ───────────────────────────────────────────────
async function cargar() {
  cargando.value = true;
  try {
    if (verEliminados.value) {
      eliminados.value = (await api.get<Usuario[]>('/usuarios/eliminados')).data;
    } else {
      usuarios.value = (await api.get<UsuarioFila[]>('/usuarios')).data;
    }
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargando.value = false;
  }
}

function alternarEliminados() {
  verEliminados.value = !verEliminados.value;
  void cargar();
}

async function cargarPermisos(usuarioId: number | null) {
  if (!auth.can('Gestionar Permisos')) return;
  cargandoPermisos.value = true;
  try {
    const [todos, asignados] = await Promise.all([
      catalogo.value.length
        ? Promise.resolve(catalogo.value)
        : api.get<Permiso[]>('/permisos').then((r) => r.data),
      usuarioId
        ? api.get<number[]>(`/usuarios/${usuarioId}/permisos`).then((r) => r.data)
        : Promise.resolve([]),
    ]);
    catalogo.value = todos;
    form.value.permisos = asignados;
  } catch (error) {
    avisar('negative', mensajeError(error, 'Error al cargar los permisos'));
  } finally {
    cargandoPermisos.value = false;
  }
}

// ── Diálogos ────────────────────────────────────────────
function limpiarFoto() {
  if (fotoPreview.value) URL.revokeObjectURL(fotoPreview.value);
  fotoArchivo.value = null;
  fotoPreview.value = null;
  quitarFoto.value = false;
  if (inputFoto.value) inputFoto.value.value = '';
}

function desdeUsuario(u: Usuario): Formulario {
  return {
    id: u.id,
    nombre: u.nombre,
    username: u.username,
    email: u.email ?? '',
    celular: u.celular ?? '',
    ci: u.ci ?? '',
    sucursal_id: u.sucursal_id,
    password: '',
    avatar: u.avatar,
    permisos: [],
  };
}

function abrirNuevo() {
  limpiarFoto();
  form.value = formularioVacio();
  dialogo.value = true;
  void cargarPermisos(null);
}

function abrirEditar(u: Usuario) {
  limpiarFoto();
  form.value = desdeUsuario(u);
  dialogo.value = true;
  if (u.id !== auth.user?.id) void cargarPermisos(u.id);
}

function abrirPermisos(u: Usuario) {
  form.value = desdeUsuario(u);
  dialogoPermisos.value = true;
  void cargarPermisos(u.id);
}

function elegirFoto(e: Event) {
  const archivo = (e.target as HTMLInputElement).files?.[0];
  if (!archivo) return;
  if (!archivo.type.startsWith('image/')) return avisar('negative', 'Elige una imagen');
  if (archivo.size > 10 * 1024 * 1024)
    return avisar('negative', 'La imagen no debe pasar de 10 MB');
  limpiarFoto();
  fotoArchivo.value = archivo;
  fotoPreview.value = URL.createObjectURL(archivo);
}

function borrarFoto() {
  const habiaGuardada = !!form.value.avatar;
  limpiarFoto();
  quitarFoto.value = habiaGuardada;
}

// ── Guardar ─────────────────────────────────────────────
async function guardar() {
  guardando.value = true;
  const f = form.value;
  try {
    const datos = {
      nombre: f.nombre,
      username: f.username,
      email: f.email,
      celular: f.celular,
      ci: f.ci,
      sucursal_id: f.sucursal_id,
      password: f.id ? undefined : f.password,
      // Solo se envían si puede gestionarlos (si no, el back no los toca)
      permisos: auth.can('Gestionar Permisos') && !esYo.value ? f.permisos : undefined,
    };

    let id = f.id;
    if (id) {
      await api.put(`/usuarios/${id}`, datos);
    } else {
      id = (await api.post<{ id: number }>('/usuarios', datos)).data.id;
    }

    if (fotoArchivo.value) {
      const fd = new FormData();
      fd.append('avatar', fotoArchivo.value);
      await api.post(`/usuarios/${id}/avatar`, fd);
    } else if (quitarFoto.value) {
      await api.delete(`/usuarios/${id}/avatar`);
    }

    dialogo.value = false;
    avisar('positive', f.id ? 'Usuario actualizado' : 'Usuario creado');
    if (id === auth.user?.id) await auth.cargarUsuario();
    await cargar();
  } catch (error) {
    avisar('negative', mensajeError(error, 'Error al guardar'));
  } finally {
    guardando.value = false;
  }
}

async function guardarPermisos() {
  guardando.value = true;
  try {
    await api.put(`/usuarios/${form.value.id}/permisos`, { permisos: form.value.permisos });
    dialogoPermisos.value = false;
    avisar('positive', 'Permisos actualizados');
    await cargar();
  } catch (error) {
    avisar('negative', mensajeError(error, 'Error al guardar los permisos'));
  } finally {
    guardando.value = false;
  }
}

// ── Acciones ────────────────────────────────────────────
function restablecer(u: Usuario) {
  confirmar(
    'Restablecer contraseña',
    `La contraseña de <b>${u.username}</b> será <b>123456</b> y deberá cambiarla al entrar. Se cerrarán sus sesiones abiertas.`,
    'Restablecer',
  ).onOk(() => {
    api
      .put<{ message: string }>(`/usuarios/${u.id}/reset-password`)
      .then((r) => {
        avisar('positive', r.data.message);
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

function alternarBloqueo(u: Usuario) {
  const bloquear = !u.bloqueado;
  confirmar(
    bloquear ? 'Bloquear usuario' : 'Desbloquear usuario',
    bloquear
      ? `<b>${u.username}</b> no podrá entrar al sistema y se cerrarán sus sesiones abiertas.`
      : `<b>${u.username}</b> podrá volver a entrar al sistema.`,
    bloquear ? 'Bloquear' : 'Desbloquear',
    bloquear ? 'warning' : 'positive',
  ).onOk(() => {
    api
      .put<{ message: string }>(`/usuarios/${u.id}/bloqueo`)
      .then((r) => {
        avisar('positive', r.data.message);
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

function eliminar(u: Usuario) {
  confirmar(
    'Eliminar usuario',
    `¿Eliminar a <b>${u.nombre}</b>? Se cerrarán sus sesiones. Podrás restaurarlo desde "Eliminados".`,
    'Eliminar',
    'negative',
  ).onOk(() => {
    api
      .delete(`/usuarios/${u.id}`)
      .then(() => {
        avisar('positive', 'Usuario eliminado');
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

function restaurar(u: Usuario) {
  confirmar('Restaurar usuario', `¿Restaurar a <b>${u.nombre}</b>?`, 'Restaurar', 'positive').onOk(
    () => {
      api
        .put(`/usuarios/${u.id}/restore`)
        .then(() => {
          avisar('positive', 'Usuario restaurado');
          return cargar();
        })
        .catch((error) => avisar('negative', mensajeError(error)));
    },
  );
}

onMounted(() => {
  void cargar();
  void cargarSucursales();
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
/* Compacta: celdas bajas, letra chica y la última columna se lleva el espacio
   sobrante para que los datos queden juntos a la izquierda */
.tabla :deep(th) {
  height: 30px;
  padding: 4px 10px;
  font-size: 11px;
  font-weight: 700;
}
.tabla :deep(td) {
  height: 38px;
  padding: 3px 10px;
  font-size: 12.5px;
  white-space: nowrap;
}
.tabla :deep(th:last-child),
.tabla :deep(td:last-child) {
  width: 100%;
}
.tabla :deep(td:first-child),
.tabla :deep(th:first-child) {
  padding-left: 6px;
  padding-right: 0;
}
.dialogo-card {
  width: min(96vw, 760px);
  max-width: 760px;
}
.dialogo-body {
  overflow-y: auto;
  max-height: calc(90vh - 56px);
}
.foto {
  position: relative;
  border-radius: 50%;
  cursor: pointer;
  overflow: hidden;
}
.foto__overlay {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  background: rgba(125, 49, 80, 0.45);
  opacity: 0;
  transition: opacity 0.18s;
}
.foto:hover .foto__overlay {
  opacity: 1;
}
@media (max-width: 599px) {
  .dialogo-card {
    width: 100%;
    max-width: none;
  }
  .dialogo-body {
    max-height: calc(100vh - 56px);
  }
}
</style>
