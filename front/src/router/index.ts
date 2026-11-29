import { defineRouter } from '#q-app';
import { routes, handleHotUpdate } from 'vue-router/auto-routes';
import {
  createMemoryHistory,
  createRouter,
  createWebHashHistory,
  createWebHistory,
} from 'vue-router';
import { Notify } from 'quasar';
import { useAuthStore } from '@/stores/auth';
import { permisoParaRuta } from '@/utils/permisos';

/*
 * If not building with SSR mode, you can
 * directly export the Router instantiation;
 *
 * The function below can be async too; either use
 * async/await or return a Promise which resolves
 * with the Router instance.
 */

export default defineRouter((/* { store, ssrContext } */) => {
  const createHistory = import.meta.env.QUASAR_SERVER
    ? createMemoryHistory
    : import.meta.env.QUASAR_VUE_ROUTER_MODE === 'history'
      ? createWebHistory
      : createWebHashHistory;

  const Router = createRouter({
    scrollBehavior: () => ({ left: 0, top: 0 }),
    routes,

    // Leave this as is and make changes in quasar.conf.js instead!
    // quasar.conf.js -> build -> vueRouterMode
    // quasar.conf.js -> build -> publicPath
    history: createHistory(import.meta.env.QUASAR_VUE_ROUTER_BASE),
  });

  Router.beforeEach((to) => {
    const auth = useAuthStore();

    // El login muestra el cambio de contraseña si es obligatorio
    if (to.path === '/login') return auth.isLogged && !auth.debeCambiarPassword ? '/' : true;

    // Sin sesión, o con contraseña pendiente de cambiar -> al login
    if (!auth.isLogged || auth.debeCambiarPassword) return '/login';

    // Sin el permiso de la ruta -> al inicio
    const permiso = permisoParaRuta(to.path);
    if (!auth.can(permiso)) {
      Notify.create({
        type: 'negative',
        message: 'No tienes permiso para entrar ahí',
        position: 'top',
      });
      return '/';
    }
    return true;
  });

  // enable HMR for it
  if (import.meta.hot) {
    handleHotUpdate(Router);
  }

  return Router;
});
