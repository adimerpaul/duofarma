<template>
  <q-page class="q-pa-md">
    <div class="text-h5 text-weight-bold">Mi perfil</div>
    <div class="text-body2 text-grey-7 q-mb-md">Tus datos, tu foto y tu contraseña</div>

    <div class="row q-col-gutter-md">
      <!-- Tarjeta del usuario -->
      <div class="col-12 col-md-4">
        <q-card flat bordered class="tarjeta text-center q-pa-md">
          <div class="foto q-mx-auto" @click="inputFoto?.click()">
            <UsuarioAvatar :nombre="auth.user?.nombre" :avatar="auth.user?.avatar" size="120px" />
            <div class="foto__overlay">
              <q-icon name="photo_camera" size="30px" color="white" />
            </div>
            <q-inner-loading :showing="subiendo" color="primary" />
          </div>
          <input ref="inputFoto" type="file" accept="image/*" class="hidden" @change="subirFoto" />
          <div class="text-caption text-grey-6 q-mt-xs">Toca la foto para cambiarla</div>

          <div class="text-h6 text-weight-bold q-mt-sm">{{ auth.user?.nombre }}</div>
          <div class="text-grey-7">@{{ auth.user?.username }}</div>
          <q-separator class="q-my-md" />
          <div class="text-left">
            <div class="text-caption text-weight-bold text-grey-7 q-mb-xs">
              MIS PERMISOS ({{ auth.user?.permisos.length ?? 0 }})
            </div>
            <div v-if="!auth.user?.permisos.length" class="text-body2 text-grey-6">
              Sin permisos asignados.
            </div>
            <div v-else class="row q-gutter-xs">
              <q-chip
                v-for="p in auth.user?.permisos"
                :key="p"
                dense
                square
                color="pink-1"
                text-color="secondary"
                :label="p"
              />
            </div>
          </div>
        </q-card>
      </div>

      <div class="col-12 col-md-8 column q-gutter-y-md">
        <!-- Datos -->
        <q-card flat bordered class="tarjeta">
          <q-card-section>
            <div class="text-subtitle1 text-weight-bold q-mb-sm">
              <q-icon name="badge" color="primary" class="q-mr-xs" />Mis datos
            </div>
            <q-form @submit.prevent="guardarDatos">
              <div class="row q-col-gutter-sm">
                <div class="col-12">
                  <q-input
                    v-model="datos.nombre"
                    label="Nombre completo"
                    dense
                    outlined
                    :rules="[(v) => !!v?.trim() || 'Requerido']"
                  />
                </div>
                <div class="col-12 col-sm-6">
                  <q-input
                    v-model="datos.email"
                    label="Email"
                    type="email"
                    dense
                    outlined
                    :rules="[(v) => !v || v.includes('@') || 'Email inválido']"
                  />
                </div>
                <div class="col-12 col-sm-6">
                  <q-input v-model="datos.celular" label="Celular" dense outlined />
                </div>
                <div class="col-12 col-sm-6">
                  <q-input
                    :model-value="auth.user?.username"
                    label="Usuario"
                    dense
                    outlined
                    readonly
                  />
                </div>
                <div class="col-12 col-sm-6">
                  <q-input
                    :model-value="auth.user?.ci ?? ''"
                    label="Cédula de identidad"
                    dense
                    outlined
                    readonly
                  />
                </div>
              </div>
              <div class="row justify-end">
                <q-btn
                  type="submit"
                  unelevated
                  no-caps
                  color="primary"
                  icon="save"
                  label="Guardar datos"
                  :loading="guardando"
                />
              </div>
            </q-form>
          </q-card-section>
        </q-card>

        <!-- Contraseña -->
        <q-card flat bordered class="tarjeta">
          <q-card-section>
            <div class="text-subtitle1 text-weight-bold">
              <q-icon name="lock" color="primary" class="q-mr-xs" />Cambiar contraseña
            </div>
            <div class="text-caption text-grey-7 q-mb-sm">
              Al cambiarla se cerrarán tus sesiones en otros dispositivos.
            </div>
            <div style="max-width: 420px">
              <CambiarPassword @cambiada="cargarSesiones" />
            </div>
          </q-card-section>
        </q-card>

        <!-- Sesiones -->
        <q-card flat bordered class="tarjeta">
          <q-card-section>
            <div class="text-subtitle1 text-weight-bold q-mb-sm">
              <q-icon name="devices" color="primary" class="q-mr-xs" />Sesiones abiertas
            </div>
            <q-list separator>
              <q-item v-for="s in sesiones" :key="s.id">
                <q-item-section avatar>
                  <q-icon
                    :name="s.id === tokenActual ? 'computer' : 'devices_other'"
                    color="primary"
                  />
                </q-item-section>
                <q-item-section>
                  <q-item-label>
                    {{ s.nombre }}
                    <q-badge v-if="s.id === tokenActual" color="positive" class="q-ml-xs"
                      >Esta sesión</q-badge
                    >
                  </q-item-label>
                  <q-item-label caption>
                    Inició: {{ fechaHora(s.created_at) }} · Último uso:
                    {{ fechaHora(s.last_used_at) || '—' }}
                  </q-item-label>
                </q-item-section>
                <q-item-section v-if="s.id !== tokenActual" side>
                  <q-btn
                    flat
                    dense
                    no-caps
                    color="negative"
                    icon="logout"
                    label="Cerrar"
                    @click="cerrarSesion(s.id)"
                  />
                </q-item-section>
              </q-item>
            </q-list>
          </q-card-section>
        </q-card>
      </div>
    </div>
  </q-page>
</template>

<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue';
import { useQuasar } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import { fechaHora } from '@/utils/formato';
import type { UsuarioSesion } from '@/types/usuario';
import UsuarioAvatar from '@/components/UsuarioAvatar.vue';
import CambiarPassword from '@/components/CambiarPassword.vue';

interface Sesion {
  id: number;
  nombre: string;
  last_used_at: string | null;
  expires_at: string | null; // null = no vence
  created_at: string;
}

const $q = useQuasar();
const auth = useAuthStore();

const datos = reactive({
  nombre: auth.user?.nombre ?? '',
  email: auth.user?.email ?? '',
  celular: auth.user?.celular ?? '',
});
const guardando = ref(false);
const subiendo = ref(false);
const inputFoto = ref<HTMLInputElement | null>(null);
const sesiones = ref<Sesion[]>([]);
const tokenActual = ref<number | null>(null);

function avisar(tipo: 'positive' | 'negative', message: string) {
  $q.notify({ type: tipo, message, position: 'top' });
}

async function guardarDatos() {
  guardando.value = true;
  try {
    const { data } = await api.put<UsuarioSesion>('/me', datos);
    auth.guardarUsuario(data);
    avisar('positive', 'Datos actualizados');
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    guardando.value = false;
  }
}

async function subirFoto(e: Event) {
  const input = e.target as HTMLInputElement;
  const archivo = input.files?.[0];
  input.value = '';
  if (!archivo) return;
  if (archivo.size > 10 * 1024 * 1024)
    return avisar('negative', 'La imagen no debe pasar de 10 MB');

  subiendo.value = true;
  try {
    const fd = new FormData();
    fd.append('avatar', archivo);
    await api.post('/me/avatar', fd);
    await auth.cargarUsuario();
    avisar('positive', 'Foto actualizada');
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    subiendo.value = false;
  }
}

async function cargarSesiones() {
  try {
    const { data } = await api.get<{ token_actual: number; tokens: Sesion[] }>('/tokens');
    tokenActual.value = data.token_actual;
    sesiones.value = data.tokens;
  } catch (error) {
    avisar('negative', mensajeError(error));
  }
}

async function cerrarSesion(id: number) {
  try {
    await api.delete(`/tokens/${id}`);
    avisar('positive', 'Sesión cerrada');
    await cargarSesiones();
  } catch (error) {
    avisar('negative', mensajeError(error));
  }
}

onMounted(cargarSesiones);
</script>

<style scoped>
.tarjeta {
  border-radius: 14px;
  border-color: var(--rosa-100);
}
.foto {
  position: relative;
  width: 120px;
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
</style>
