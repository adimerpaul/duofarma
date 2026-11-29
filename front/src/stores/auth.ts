import { defineStore, acceptHMRUpdate } from 'pinia';
import { computed, ref } from 'vue';
import { api } from '@/boot/axios';

export interface Usuario {
  id: number;
  nombre: string;
  username: string;
  email: string | null;
  rol: 'ADMIN' | 'VENDEDOR';
  created_at: string;
}

const TOKEN_KEY = 'tokenDuofarma';
const USER_KEY = 'userDuofarma';

function usuarioGuardado(): Usuario | null {
  try {
    return JSON.parse(localStorage.getItem(USER_KEY) ?? 'null') as Usuario | null;
  } catch {
    return null;
  }
}

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string | null>(localStorage.getItem(TOKEN_KEY));
  const user = ref<Usuario | null>(usuarioGuardado());

  const isLogged = computed(() => !!token.value);
  const isAdmin = computed(() => user.value?.rol === 'ADMIN');

  async function login(usuario: string, password: string) {
    const { data } = await api.post<{ token: string; user: Usuario }>('/login', {
      usuario,
      password,
      dispositivo: 'web',
    });
    token.value = data.token;
    user.value = data.user;
    localStorage.setItem(TOKEN_KEY, data.token);
    localStorage.setItem(USER_KEY, JSON.stringify(data.user));
  }

  // Refresca los datos del usuario desde /me
  async function cargarUsuario() {
    const { data } = await api.get<Usuario>('/me');
    user.value = data;
    localStorage.setItem(USER_KEY, JSON.stringify(data));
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

  return { token, user, isLogged, isAdmin, login, cargarUsuario, logout, limpiar };
});

if (import.meta.hot) {
  import.meta.hot.accept(acceptHMRUpdate(useAuthStore, import.meta.hot));
}
