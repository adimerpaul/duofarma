<template>
  <q-layout view="lHh Lpr lFf">
    <!-- HEADER -->
    <q-header class="app-header">
      <q-toolbar>
        <q-btn
          flat
          dense
          color="primary"
          :icon="drawer ? 'keyboard_double_arrow_left' : 'keyboard_double_arrow_right'"
          aria-label="Menú"
          @click="drawer = !drawer"
        />
        <div class="text-subtitle1 text-weight-medium q-ml-sm">Farmacia DúoFarma</div>

        <q-space />

        <q-btn-dropdown flat no-caps dropdown-icon="expand_more">
          <template #label>
            <div class="header-user row items-center no-wrap">
              <q-avatar size="28px" color="primary" text-color="white">{{ iniciales }}</q-avatar>
              <div class="text-left q-ml-sm" style="line-height: 1.1">
                <div class="ellipsis" style="max-width: 140px">{{ auth.user?.nombre }}</div>
                <div class="text-caption text-grey-7">{{ rol }}</div>
              </div>
            </div>
          </template>

          <q-list style="min-width: 180px">
            <q-item clickable v-close-popup @click="salir">
              <q-item-section avatar><q-icon name="logout" /></q-item-section>
              <q-item-section>Salir</q-item-section>
            </q-item>
          </q-list>
        </q-btn-dropdown>
      </q-toolbar>
    </q-header>

    <!-- MENÚ LATERAL -->
    <q-drawer v-model="drawer" show-if-above :width="236" :breakpoint="700" class="app-drawer">
      <q-scroll-area class="fit">
        <div class="drawer-shell">
          <div class="drawer-brand">
            <img src="/logo.jpg" alt="" class="drawer-brand__logo" />
            <div>
              <div class="drawer-brand__title">DúoFarma</div>
              <div class="drawer-brand__caption">Sistema de farmacia</div>
            </div>
          </div>

          <div class="drawer-eyebrow">Módulos</div>

          <q-list dense>
            <q-item
              v-for="link in linksVisibles"
              :key="link.to"
              :to="link.to"
              exact
              clickable
              dense
              class="drawer-link"
              active-class="drawer-link--active"
            >
              <q-item-section avatar class="drawer-link__icon">
                <q-icon :name="link.icon" size="18px" />
              </q-item-section>
              <q-item-section>{{ link.titulo }}</q-item-section>
            </q-item>
          </q-list>

          <q-item clickable dense class="drawer-logout" @click="salir">
            <q-item-section avatar class="drawer-link__icon"><q-icon name="logout" size="18px" /></q-item-section>
            <q-item-section>Salir</q-item-section>
          </q-item>

          <div class="drawer-footer">DúoFarma v{{ version }}</div>
        </div>
      </q-scroll-area>
    </q-drawer>

    <q-page-container class="page-bg">
      <router-view />
    </q-page-container>
  </q-layout>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { useQuasar } from 'quasar';
import { useAuthStore } from '@/stores/auth';

interface Link {
  titulo: string;
  icon: string;
  to: string;
  soloAdmin?: boolean;
}

const $q = useQuasar();
const router = useRouter();
const auth = useAuthStore();

const drawer = ref(false);
const version = import.meta.env.VITE_VERSION;

// Aquí se irán agregando los módulos (productos, ventas, compras...)
const links: Link[] = [{ titulo: 'Inicio', icon: 'dashboard', to: '/' }];

const linksVisibles = computed(() => links.filter((l) => !l.soloAdmin || auth.isAdmin));

const rol = computed(() => (auth.user?.rol === 'ADMIN' ? 'Administrador' : 'Vendedor'));

const iniciales = computed(() =>
  (auth.user?.nombre ?? '')
    .split(' ')
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0])
    .join('')
    .toUpperCase(),
);

// Valida que el token siga vigente (si no, el interceptor manda al login)
onMounted(() => {
  auth.cargarUsuario().catch(() => undefined);
});

function salir() {
  $q.dialog({
    title: 'Cerrar sesión',
    message: '¿Desea salir del sistema?',
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Salir', color: 'primary', unelevated: true },
  }).onOk(() => {
    void auth.logout().finally(() => router.push('/login'));
  });
}
</script>

<style>
.app-header {
  background: #ffffff;
  color: var(--rosa-texto);
  border-bottom: 1px solid var(--rosa-100);
}
.app-header .q-toolbar {
  min-height: 54px;
}
.header-user {
  background: var(--rosa-50);
  border-radius: 99px;
  padding: 3px 12px 3px 4px;
}

.app-drawer,
.app-drawer .q-drawer__content {
  background: linear-gradient(180deg, #b44a74 0%, #9b3f63 55%, #7d3150 100%) !important;
  color: #ffffff;
}
.drawer-shell {
  min-height: 100%;
  padding: 8px;
}
.drawer-brand {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px;
  margin-bottom: 8px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.1);
  border: 1px solid rgba(255, 255, 255, 0.14);
}
.drawer-brand__logo {
  width: 38px;
  height: 38px;
  border-radius: 50%;
  object-fit: cover;
  background: #fff;
}
.drawer-brand__title {
  font-size: 14px;
  font-weight: 700;
}
.drawer-brand__caption {
  font-size: 11px;
  color: rgba(255, 255, 255, 0.75);
}
.drawer-eyebrow {
  padding: 4px 8px;
  font-size: 10px;
  font-weight: 800;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: rgba(255, 255, 255, 0.65);
}
.drawer-link {
  margin: 1px 0;
  border-radius: 8px;
  color: rgba(255, 255, 255, 0.88);
  font-size: 13px;
}
.drawer-link__icon {
  min-width: 30px;
}
.drawer-link--active {
  background: rgba(255, 255, 255, 0.2);
  color: #ffffff !important;
  box-shadow: inset 3px 0 0 #f9e1ea;
  font-weight: 600;
}
.drawer-logout {
  margin-top: 10px;
  border-radius: 8px;
  color: #ffe3ec;
  background: rgba(255, 255, 255, 0.08);
  border: 1px solid rgba(255, 255, 255, 0.12);
  font-size: 13px;
}
.drawer-footer {
  padding: 10px 8px 4px;
  font-size: 10px;
  color: rgba(255, 255, 255, 0.6);
}

.page-bg {
  background: var(--rosa-50);
}
</style>
