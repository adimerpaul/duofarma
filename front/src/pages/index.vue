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

        <!-- Sucursal en la que se está trabajando (la de la URL o la del usuario) -->
        <!-- Con varias sucursales es un selector: cambia de sucursal sin salir de la página -->
        <div
          class="header-sucursal row items-center no-wrap q-ml-sm"
          :class="{ 'cursor-pointer': variasSucursales }"
          :style="{ background: sucursal.color.value }"
        >
          <q-icon name="store" size="18px" class="q-mr-xs" />
          <span class="ellipsis">{{ sucursal.nombre.value }}</span>
          <q-icon v-if="variasSucursales" name="expand_more" size="16px" class="q-ml-xs" />
          <q-tooltip v-if="!variasSucursales">
            Sucursal en la que estás trabajando: inventario, compras y ventas son de esta sucursal
          </q-tooltip>
          <q-menu v-if="variasSucursales" anchor="bottom left" self="top left" :offset="[0, 4]">
            <q-list dense style="min-width: 200px">
              <q-item-label header class="q-py-xs text-caption">Cambiar de sucursal</q-item-label>
              <q-item
                v-for="s in sucursalesDelUsuario()"
                :key="s.id"
                v-close-popup
                clickable
                :active="s.id === sucursal.id.value"
                active-class="text-weight-bold"
                @click="cambiarSucursal(s.id)"
              >
                <q-item-section avatar style="min-width: 0">
                  <span class="punto-sucursal" :style="{ background: colorSucursal(s.id) }" />
                </q-item-section>
                <q-item-section>{{ s.nombre }}</q-item-section>
                <q-item-section v-if="s.id === sucursal.id.value" side>
                  <q-icon name="check" size="16px" color="primary" />
                </q-item-section>
              </q-item>
            </q-list>
          </q-menu>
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

          <template v-for="seccion in seccionesVisibles" :key="seccion.clave">
            <!-- Sucursal: plegable. La actual va arriba y abierta; las demás cerradas -->
            <q-expansion-item
              v-if="seccion.sucursalId"
              :model-value="abierta === seccion.sucursalId"
              dense
              class="drawer-sucursal"
              :class="{ 'drawer-sucursal--actual': seccion.sucursalId === sucursal.id.value }"
              :style="{ '--color-sucursal': colorSucursal(seccion.sucursalId) }"
              header-class="drawer-sucursal__header"
              expand-icon-class="text-white"
              @update:model-value="(v: boolean) => (abierta = v ? seccion.sucursalId! : 0)"
            >
              <template #header>
                <q-item-section avatar class="drawer-link__icon">
                  <q-icon name="store" size="18px" />
                </q-item-section>
                <q-item-section>
                  <div class="ellipsis">{{ seccion.titulo }}</div>
                  <div
                    v-if="seccion.sucursalId === sucursal.id.value"
                    class="drawer-sucursal__aqui"
                  >
                    Estás aquí
                  </div>
                </q-item-section>
              </template>
              <!-- Enlaces de una sucursal: llevan ?sucursal=id y se marcan solo en esa sucursal -->
              <q-list dense class="drawer-sucursal__links">
                <q-item
                  v-for="link in seccion.links"
                  :key="link.to"
                  clickable
                  dense
                  class="drawer-link"
                  :class="{
                    'drawer-link--active': enlaceSucursalActivo(link.to, seccion.sucursalId),
                  }"
                  @click="irASucursal(link.to, seccion.sucursalId)"
                >
                  <q-item-section avatar class="drawer-link__icon">
                    <q-icon :name="link.icon" size="18px" />
                  </q-item-section>
                  <q-item-section>{{ link.titulo }}</q-item-section>
                </q-item>
              </q-list>
            </q-expansion-item>
            <template v-else>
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
import { computed, onMounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { useQuasar } from 'quasar';
import { useAuthStore } from '@/stores/auth';
import { menu, type MenuLink } from '@/utils/permisos';
import { colorSucursal, sucursalesDelUsuario, useSucursal } from '@/utils/sucursal';
import UsuarioAvatar from '@/components/UsuarioAvatar.vue';
import CampanaVencimientos from '@/components/CampanaVencimientos.vue';

const $q = useQuasar();
const route = useRoute();
const router = useRouter();
const auth = useAuthStore();
const sucursal = useSucursal();

const drawer = ref(false);
const version = import.meta.env.VITE_VERSION;

interface SeccionVisible {
  clave: string;
  titulo: string;
  links: MenuLink[];
  sucursalId?: number; // sección de una sucursal
}

// Solo las secciones/enlaces que el usuario tiene permiso de ver. La sección
// "por sucursal" se repite una vez por cada sucursal en la que trabaja.
const seccionesVisibles = computed<SeccionVisible[]>(() =>
  menu
    .flatMap((s): SeccionVisible[] => {
      const links = s.links.filter((l) => auth.can(l.permiso));
      if (!s.porSucursal) return [{ clave: s.titulo, titulo: s.titulo, links }];
      // La sucursal en la que se está trabajando va primero
      const actual = sucursal.id.value;
      return [...sucursalesDelUsuario()]
        .sort((a, b) => Number(b.id === actual) - Number(a.id === actual))
        .map((suc) => ({
          clave: `sucursal-${suc.id}`,
          titulo: suc.nombre,
          links,
          sucursalId: suc.id,
        }));
    })
    .filter((s) => s.links.length > 0),
);

// Sucursal desplegada en el menú: la actual (al cambiar de sucursal se despliega
// la nueva y se pliegan las otras)
const abierta = ref<number>(sucursal.id.value);
watch(sucursal.id, (id) => (abierta.value = id));

// Marcado si es esa página y esa sucursal ("/ventas" no se marca en "/ventas/nueva")
function enlaceSucursalActivo(to: string, sucursalId: number) {
  const pagina = route.path === to || (!tieneSubEnlace(to) && route.path.startsWith(to + '/'));
  return pagina && sucursal.id.value === sucursalId;
}

function irASucursal(to: string, sucursalId: number) {
  void router.push({ path: to, query: { sucursal: String(sucursalId) } });
}

// Selector del encabezado: misma página, otra sucursal
const variasSucursales = computed(() => sucursalesDelUsuario().length > 1);
function cambiarSucursal(id: number) {
  void router.push({ path: route.path, query: { ...route.query, sucursal: String(id) } });
}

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
.punto-sucursal {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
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
/* Sucursal plegable con su color */
.drawer-sucursal {
  margin-top: 6px;
  border-radius: 8px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, 0.18);
  background: rgba(0, 0, 0, 0.08);
}
.drawer-sucursal__header {
  min-height: 34px;
  padding: 2px 6px 2px 8px;
  color: #ffffff;
  font-size: 12px;
  font-weight: 700;
  background: rgba(255, 255, 255, 0.08);
  border-left: 5px solid var(--color-sucursal);
}
.drawer-sucursal--actual {
  border-color: #ffffff;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.25);
}
.drawer-sucursal--actual .drawer-sucursal__header {
  background: var(--color-sucursal);
  border-left-color: #ffffff;
}
.drawer-sucursal__aqui {
  font-size: 9.5px;
  font-weight: 600;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  opacity: 0.85;
}
.drawer-sucursal__links {
  padding: 2px 4px 4px;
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
