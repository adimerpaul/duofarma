import { defineStore, acceptHMRUpdate } from 'pinia';
import { computed, ref } from 'vue';
import { api } from '@/boot/axios';
import type { UsuarioSesion } from '@/types/usuario';

const TOKEN_KEY = 'tokenDuofarma';
const USER_KEY = 'userDuofarma';

function usuarioGuardado(): UsuarioSesion | null {
  try {
    const user = JSON.parse(localStorage.getItem(USER_KEY) ?? 'null') as UsuarioSesion | null;
    return user && Array.isArray(user.permisos) ? user : null;
  } catch {
    return null;
  }
}

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string | null>(localStorage.getItem(TOKEN_KEY));
  const user = ref<UsuarioSesion | null>(usuarioGuardado());

  const isLogged = computed(() => !!token.value && !!user.value);
  const debeCambiarPassword = computed(() => !!user.value?.debe_cambiar_password);

  // ¿Puede hacer esto? (sin roles: solo según sus permisos)
  function can(permiso: string | null | undefined): boolean {
    if (!permiso) return true;
    return (user.value?.permisos ?? []).includes(permiso);
  }

  function guardarUsuario(datos: UsuarioSesion) {
    user.value = datos;
    localStorage.setItem(USER_KEY, JSON.stringify(datos));
  }

  async function login(usuario: string, password: string) {
    const { data } = await api.post<{ token: string; user: UsuarioSesion }>('/login', {
      usuario,
      password,
      dispositivo: 'web',
    });
    token.value = data.token;
    localStorage.setItem(TOKEN_KEY, data.token);
    guardarUsuario(data.user);
  }

  // Refresca los datos y permisos desde /me
  async function cargarUsuario() {
    const { data } = await api.get<UsuarioSesion>('/me');
    guardarUsuario(data);
  }

  async function cambiarPassword(actual: string, nueva: string) {
    await api.put('/me/password', { actual, nueva });
    if (user.value) guardarUsuario({ ...user.value, debe_cambiar_password: false });
  }

  async function logout() {
    try {
      await api.post('/logout');
    } finally {
      limpiar();
    }
  }

  function limpiar() {
    token.value = null;
    user.value = null;
    localStorage.removeItem(TOKEN_KEY);
    localStorage.removeItem(USER_KEY);
  }

  return {
    token,
    user,
    isLogged,
    debeCambiarPassword,
    can,
    guardarUsuario,
    login,
    cargarUsuario,
    cambiarPassword,
    logout,
    limpiar,
  };
});

if (import.meta.hot) {
  import.meta.hot.accept(acceptHMRUpdate(useAuthStore, import.meta.hot));
}
