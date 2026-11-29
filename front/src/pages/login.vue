<template>
  <q-layout class="login-layout">
    <q-page-container>
      <q-page class="login-page">
        <!-- Fondo rosa suave con formas decorativas -->
        <div class="blob blob--1"></div>
        <div class="blob blob--2"></div>
        <div class="blob blob--3"></div>

        <div class="login-wrap">
          <q-card flat class="login-card">
            <q-card-section class="text-center q-pt-lg q-pb-sm">
              <img src="/logo.jpg" alt="Farmacia DúoFarma" class="login-logo" />
              <div class="text-h6 text-weight-bold text-secondary q-mt-sm">Farmacia DúoFarma</div>
              <div class="text-caption text-grey-7">Tu salud en nuestras manos</div>
            </q-card-section>

            <q-separator inset class="q-my-sm" />

            <!-- Cambio de contraseña obligatorio (usuario nuevo o contraseña restablecida) -->
            <q-card-section v-if="cambiarPassword" class="q-pt-sm">
              <div class="row items-center q-mb-xs">
                <q-icon name="lock_reset" color="warning" size="22px" class="q-mr-sm" />
                <span class="text-subtitle1 text-weight-bold">Cambia tu contraseña</span>
              </div>
              <q-banner rounded dense class="bg-orange-1 text-orange-9 q-mb-md">
                Hola {{ auth.user?.nombre }}. Por seguridad debes crear una contraseña nueva antes
                de continuar.
              </q-banner>
              <CambiarPassword
                :actual-conocida="password || null"
                texto-boton="Guardar y entrar"
                @cambiada="entrar"
              />
              <q-btn
                flat
                no-caps
                color="grey-7"
                label="Usar otra cuenta"
                class="full-width q-mt-sm"
                @click="otraCuenta"
              />
            </q-card-section>

            <q-card-section v-else class="q-pt-sm">
              <div class="text-subtitle1 text-weight-bold">Iniciar sesión</div>
              <div class="text-body2 text-grey-7 q-mb-md">Ingresa con tu usuario y contraseña.</div>

              <q-form @submit.prevent="ingresar">
                <q-input
                  v-model="usuario"
                  outlined
                  dense
                  label="Usuario o email"
                  autocomplete="username"
                  autofocus
                  :rules="[(v) => !!v || 'Ingrese su usuario']"
                >
                  <template #prepend><q-icon name="person" color="primary" /></template>
                </q-input>

                <q-input
                  v-model="password"
                  outlined
                  dense
                  label="Contraseña"
                  autocomplete="current-password"
                  :type="verPassword ? 'text' : 'password'"
                  :rules="[(v) => !!v || 'Ingrese su contraseña']"
                >
                  <template #prepend><q-icon name="lock" color="primary" /></template>
                  <template #append>
                    <q-icon
                      :name="verPassword ? 'visibility' : 'visibility_off'"
                      class="cursor-pointer"
                      @click="verPassword = !verPassword"
                    />
                  </template>
                </q-input>

                <q-btn
                  type="submit"
                  color="primary"
                  label="Ingresar"
                  icon-right="login"
                  class="full-width btn-login q-mt-sm"
                  no-caps
                  unelevated
                  :loading="cargando"
                />
              </q-form>
            </q-card-section>

            <q-card-section class="text-center q-pt-none">
              <div class="text-caption text-grey-6">© {{ anio }} Farmacia DúoFarma</div>
            </q-card-section>
          </q-card>
        </div>
      </q-page>
    </q-page-container>
  </q-layout>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useRouter } from 'vue-router';
import { useQuasar } from 'quasar';
import { useAuthStore } from '@/stores/auth';
import { mensajeError } from '@/boot/axios';
import CambiarPassword from '@/components/CambiarPassword.vue';

const $q = useQuasar();
const router = useRouter();
const auth = useAuthStore();

const usuario = ref('');
const password = ref('');
const verPassword = ref(false);
const cargando = ref(false);
const anio = new Date().getFullYear();

// Se queda fija hasta salir de la página (no vuelve al formulario al guardar)
const cambiarPassword = ref(auth.isLogged && auth.debeCambiarPassword);

async function entrar() {
  $q.notify({
    type: 'positive',
    message: `Bienvenido, ${auth.user?.nombre ?? ''}`,
    position: 'top',
  });
  await router.replace('/');
}

async function ingresar() {
  cargando.value = true;
  try {
    await auth.login(usuario.value.trim(), password.value);
    if (auth.debeCambiarPassword) {
      cambiarPassword.value = true; // primero debe crear su contraseña
      return;
    }
    await entrar();
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    cargando.value = false;
  }
}

async function otraCuenta() {
  await auth.logout().catch(() => undefined);
  password.value = '';
  cambiarPassword.value = false;
}
</script>

<style scoped>
.login-layout {
  background: linear-gradient(135deg, #fdf3f7 0%, #f9e1ea 50%, #f6d3e0 100%);
}

.login-page {
  position: relative;
  min-height: 100vh;
  overflow: hidden;
}

/* Formas suaves de fondo */
.blob {
  position: absolute;
  border-radius: 50%;
  filter: blur(2px);
  pointer-events: none;
}
.blob--1 {
  width: 420px;
  height: 420px;
  top: -140px;
  left: -120px;
  background: radial-gradient(circle, rgba(233, 138, 171, 0.35), rgba(233, 138, 171, 0));
}
.blob--2 {
  width: 520px;
  height: 520px;
  bottom: -200px;
  right: -160px;
  background: radial-gradient(circle, rgba(194, 82, 127, 0.22), rgba(194, 82, 127, 0));
}
.blob--3 {
  width: 240px;
  height: 240px;
  top: 18%;
  right: 12%;
  background: radial-gradient(circle, rgba(255, 255, 255, 0.7), rgba(255, 255, 255, 0));
}

.login-wrap {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 100vh;
  padding: 24px 12px;
}

.login-card {
  width: 100%;
  max-width: 400px;
  border-radius: 20px;
  background: rgba(255, 255, 255, 0.92);
  border: 1px solid rgba(194, 82, 127, 0.12);
  box-shadow: 0 18px 45px rgba(155, 63, 99, 0.16);
}

.login-logo {
  width: 120px;
  height: 120px;
  border-radius: 50%;
  object-fit: cover;
  box-shadow: 0 6px 18px rgba(155, 63, 99, 0.18);
}

.btn-login {
  height: 42px;
  border-radius: 10px;
  font-weight: 600;
}
</style>
