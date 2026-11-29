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
        <div class="text-subtitle1 text-weight-medium q-ml-sm gt-xs">Farmacia DúoFarma</div>

        <!-- Sucursal donde trabaja el usuario: todo lo que venda queda en ella -->
        <div class="header-sucursal row items-center no-wrap q-ml-sm">
          <q-icon name="store" size="18px" class="q-mr-xs" />
          <span class="ellipsis">{{ auth.user?.sucursal ?? 'Sin sucursal' }}</span>
          <q-tooltip>Sucursal donde trabajas: tus ventas se registran aquí</q-tooltip>
        </div>

        <q-space />

        <CampanaVencimientos class="q-mr-sm" />

        <q-btn-dropdown flat no-caps dropdown-icon="expand_more">
          <template #label>
            <div class="header-user row items-center no-wrap">
              <UsuarioAvatar :nombre="auth.user?.nombre" :avatar="auth.user?.avatar" size="30px" />
              <div class="text-left q-ml-sm gt-xs" style="line-height: 1.1">
                <div class="ellipsis" style="max-width: 150px">{{ auth.user?.nombre }}</div>
                <div class="text-caption text-grey-7">@{{ auth.user?.username }}</div>
              </div>
            </div>
          </template>

          <q-list style="min-width: 200px">
            <q-item clickable v-close-popup to="/perfil">
              <q-item-section avatar><q-icon name="account_circle" /></q-item-section>
              <q-item-section>Mi perfil</q-item-section>
            </q-item>
            <q-separator />
            <q-item clickable v-close-popup @click="salir">
              <q-item-section avatar><q-icon name="logout" color="negative" /></q-item-section>
              <q-item-section>Salir</q-item-section>
            </q-item>
          </q-list>
        </q-btn-dropdown>
      </q-toolbar>
    </q-header>

    <!-- MENÚ LATERAL -->
    <q-drawer v-model="drawer" show-if-above :width="196" :breakpoint="700" class="app-drawer">
      <q-scroll-area class="fit">
        <div class="drawer-shell">
          <div class="drawer-brand">
            <img src="/logo.jpg" alt="" class="drawer-brand__logo" />
            <div>
              <div class="drawer-brand__title">DúoFarma</div>
              <div class="drawer-brand__caption">Sistema de farmacia</div>
            </div>
          </div>

          <template v-for="seccion in seccionesVisibles" :key="seccion.titulo">
            <div class="drawer-eyebrow">{{ seccion.titulo }}</div>
            <q-list dense>
              <q-item
                v-for="link in seccion.links"
                :key="link.to"
                :to="link.to"
                :exact="link.to === '/' || tieneSubEnlace(link.to)"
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
          </template>

          <q-item clickable dense class="drawer-logout" @click="salir">
            <q-item-section avatar class="drawer-link__icon">
              <q-icon name="logout" size="18px" />
            </q-item-section>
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
import { menu } from '@/utils/permisos';
import UsuarioAvatar from '@/components/UsuarioAvatar.vue';
import CampanaVencimientos from '@/components/CampanaVencimientos.vue';

const $q = useQuasar();
const router = useRouter();
const auth = useAuthStore();

const drawer = ref(false);
const version = import.meta.env.VITE_VERSION;

// Solo las secciones/enlaces que el usuario tiene permiso de ver
const seccionesVisibles = computed(() =>
  menu
    .map((s) => ({ ...s, links: s.links.filter((l) => auth.can(l.permiso)) }))
    .filter((s) => s.links.length > 0),
);

// "/ventas" no debe quedar marcado en "/ventas/nueva" (que tiene su propio enlace)
const tieneSubEnlace = (to: string) =>
  menu.some((s) => s.links.some((l) => l.to.startsWith(to + '/')));

// Refresca datos y permisos (si cambiaron, el menú se actualiza; si el token
// ya no sirve, el interceptor manda al login)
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
  padding: 3px 12px 3px 3px;
}
.header-sucursal {
  max-width: 240px;
  padding: 3px 12px;
  border-radius: 99px;
  background: var(--q-primary);
  color: #fff;
  font-size: 12.5px;
  font-weight: 700;
  letter-spacing: 0.3px;
}

.app-drawer,
.app-drawer .q-drawer__content {
  background: linear-gradient(180deg, #b44a74 0%, #9b3f63 55%, #7d3150 100%) !important;
  color: #ffffff;
}
.drawer-shell {
  min-height: 100%;
  padding: 6px;
}
.drawer-brand {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px;
  margin-bottom: 2px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.1);
  border: 1px solid rgba(255, 255, 255, 0.14);
}
.drawer-brand__logo {
  width: 30px;
  height: 30px;
  border-radius: 50%;
  object-fit: cover;
  background: #fff;
}
.drawer-brand__title {
  font-size: 13px;
  font-weight: 700;
}
.drawer-brand__caption {
  font-size: 10px;
  color: rgba(255, 255, 255, 0.75);
}
.drawer-eyebrow {
  padding: 6px 8px 1px;
  font-size: 9.5px;
  font-weight: 800;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: rgba(255, 255, 255, 0.65);
}
.drawer-link {
  margin: 1px 0;
  min-height: 30px;
  padding: 0 8px;
  border-radius: 8px;
  color: rgba(255, 255, 255, 0.88);
  font-size: 12.5px;
}
.drawer-link__icon {
  min-width: 26px;
  padding-right: 6px;
}
.drawer-link--active {
  background: rgba(255, 255, 255, 0.2);
  color: #ffffff !important;
  box-shadow: inset 3px 0 0 #f9e1ea;
  font-weight: 600;
}
.drawer-logout {
  margin-top: 8px;
  min-height: 30px;
  padding: 0 8px;
  border-radius: 8px;
  color: #ffe3ec;
  background: rgba(255, 255, 255, 0.08);
  border: 1px solid rgba(255, 255, 255, 0.12);
  font-size: 12.5px;
}
.drawer-footer {
  padding: 6px 8px 2px;
  font-size: 10px;
  color: rgba(255, 255, 255, 0.6);
}

.page-bg {
  background: var(--rosa-50);
}
</style>
