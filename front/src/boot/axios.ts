import { defineBoot } from '#q-app/wrappers';
import axios, { type AxiosInstance } from 'axios';
import { useAuthStore } from '@/stores/auth';

declare module 'vue' {
  interface ComponentCustomProperties {
    $api: AxiosInstance;
  }
}

// Cliente de la API en Rust
const api = axios.create({ baseURL: import.meta.env.VITE_API_BACK });

export default defineBoot(({ app, router }) => {
  const auth = useAuthStore();

  // Agrega el token a cada petición
  api.interceptors.request.use((config) => {
    if (auth.token) config.headers.Authorization = `Bearer ${auth.token}`;
    return config;
  });

  // Si el token expiró o fue revocado, vuelve al login
  api.interceptors.response.use(
    (res) => res,
    async (error) => {
      if (axios.isAxiosError(error) && error.response?.status === 401 && auth.token) {
        auth.limpiar();
        await router.push('/login');
      }
      return Promise.reject(error instanceof Error ? error : new Error(String(error)));
    },
  );

  app.config.globalProperties.$api = api;
});

// Mensaje de error que devuelve la API: {"message": "..."}
export function mensajeError(error: unknown, porDefecto = 'Error de conexión con el servidor'): string {
  if (axios.isAxiosError<{ message?: string }>(error)) {
    return error.response?.data?.message ?? porDefecto;
  }
  return porDefecto;
}

export { api };
