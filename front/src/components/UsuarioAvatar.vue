<template>
  <q-avatar :size="size" class="usuario-avatar" :style="{ background: fondo }" text-color="white">
    <img v-if="url && !fallo" :src="url" alt="" @error="fallo = true" />
    <span v-else :style="{ fontSize: `calc(${size} * 0.4)` }">{{ letras }}</span>
  </q-avatar>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { avatarUrl, colorPorNombre, iniciales } from '@/utils/formato';

const props = withDefaults(
  defineProps<{
    nombre?: string | null | undefined;
    avatar?: string | null | undefined; // archivo guardado en el back
    preview?: string | null | undefined; // imagen local recién elegida
    size?: string;
  }>(),
  { nombre: '', avatar: null, preview: null, size: '34px' },
);

const fallo = ref(false);
const url = computed(() => props.preview ?? avatarUrl(props.avatar));
const letras = computed(() => iniciales(props.nombre) || '?');
const fondo = computed(() => (url.value && !fallo.value ? '#fff' : colorPorNombre(props.nombre)));

watch(url, () => (fallo.value = false));
</script>

<style scoped>
.usuario-avatar {
  border: 2px solid #fff;
  box-shadow: 0 0 0 1px var(--rosa-200);
  font-weight: 600;
}
.usuario-avatar img {
  object-fit: cover;
}
</style>
