<template>
  <q-form @submit.prevent="guardar">
    <q-input
      v-if="!actualConocida"
      v-model="actual"
      outlined
      dense
      label="Contraseña actual"
      autocomplete="current-password"
      :type="ver ? 'text' : 'password'"
      :rules="[(v) => !!v || 'Requerido']"
    >
      <template #prepend><q-icon name="lock" color="primary" /></template>
    </q-input>

    <q-input
      v-model="nueva"
      outlined
      dense
      label="Nueva contraseña"
      autocomplete="new-password"
      :type="ver ? 'text' : 'password'"
      :rules="[(v) => !!v || 'Requerido', (v) => v.length >= 6 || 'Mínimo 6 caracteres']"
    >
      <template #prepend><q-icon name="lock_reset" color="primary" /></template>
      <template #append>
        <q-icon
          :name="ver ? 'visibility' : 'visibility_off'"
          class="cursor-pointer"
          @click="ver = !ver"
        />
      </template>
    </q-input>

    <q-input
      v-model="repetir"
      outlined
      dense
      label="Repetir nueva contraseña"
      autocomplete="new-password"
      :type="ver ? 'text' : 'password'"
      :rules="[(v) => v === nueva || 'Las contraseñas no coinciden']"
    >
      <template #prepend><q-icon name="lock_reset" color="primary" /></template>
    </q-input>

    <q-btn
      type="submit"
      color="primary"
      :label="textoBoton"
      icon="check_circle"
      class="full-width q-mt-xs"
      no-caps
      unelevated
      :loading="guardando"
    />
  </q-form>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useQuasar } from 'quasar';
import { useAuthStore } from '@/stores/auth';
import { mensajeError } from '@/boot/axios';

const props = withDefaults(
  defineProps<{
    actualConocida?: string | null; // en el login ya se sabe la actual
    textoBoton?: string;
  }>(),
  { actualConocida: null, textoBoton: 'Cambiar contraseña' },
);
const emit = defineEmits<{ cambiada: [] }>();

const $q = useQuasar();
const auth = useAuthStore();

const actual = ref('');
const nueva = ref('');
const repetir = ref('');
const ver = ref(false);
const guardando = ref(false);

async function guardar() {
  guardando.value = true;
  try {
    await auth.cambiarPassword(props.actualConocida ?? actual.value, nueva.value);
    $q.notify({ type: 'positive', message: 'Contraseña actualizada', position: 'top' });
    actual.value = nueva.value = repetir.value = '';
    emit('cambiada');
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    guardando.value = false;
  }
}
</script>
