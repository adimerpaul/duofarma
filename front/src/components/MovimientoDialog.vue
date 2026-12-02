<template>
  <!-- Registrar un ingreso o egreso de caja (sin productos) -->
  <q-dialog
    :model-value="modelValue"
    persistent
    @update:model-value="emit('update:modelValue', $event)"
  >
    <q-card class="mov-card">
      <q-card-section
        class="row items-center q-py-sm text-white"
        :class="esIngreso ? 'bg-positive' : 'bg-negative'"
      >
        <q-icon :name="esIngreso ? 'south_west' : 'north_east'" size="20px" class="q-mr-sm" />
        <span class="text-subtitle1 text-weight-bold">
          {{ esIngreso ? 'Registrar ingreso' : 'Registrar egreso' }}
        </span>
        <q-space />
        <q-btn icon="close" flat round dense @click="emit('update:modelValue', false)" />
      </q-card-section>

      <q-card-section>
        <div class="text-caption text-grey-7 q-mb-sm">
          {{
            esIngreso
              ? 'Dinero que entra a caja y no es venta de productos (ej. venta de cartones).'
              : 'Dinero que sale de caja (ej. pago de luz, agua, internet, un servicio).'
          }}
        </div>

        <q-form @submit.prevent="guardar">
          <q-input
            v-model="concepto"
            label="Concepto *"
            dense
            outlined
            autofocus
            :rules="[(v) => !!v?.trim() || 'Escriba el concepto']"
          >
            <template #append>
              <q-btn-dropdown flat dense no-caps size="sm" icon="list" auto-close>
                <q-list dense>
                  <q-item v-for="s in sugerencias" :key="s" clickable @click="concepto = s">
                    <q-item-section>{{ s }}</q-item-section>
                  </q-item>
                </q-list>
              </q-btn-dropdown>
            </template>
          </q-input>

          <q-input
            v-model="persona"
            :label="esIngreso ? 'Recibido de (opcional)' : 'Pagado a (opcional)'"
            dense
            outlined
            class="q-mb-md"
          />

          <q-input
            v-model.number="monto"
            type="number"
            step="0.01"
            min="0"
            label="Monto (Bs) *"
            dense
            outlined
            input-class="text-right text-weight-bold"
            :rules="[(v) => Number(v) > 0 || 'Debe ser mayor a 0']"
          />

          <div class="text-caption text-grey-7 q-mb-xs">Forma de pago</div>
          <q-btn-toggle
            v-model="tipoPago"
            spread
            no-caps
            unelevated
            toggle-color="primary"
            color="grey-2"
            text-color="grey-8"
            :options="[
              { label: 'Efectivo', value: 'EFECTIVO', icon: 'payments' },
              { label: 'QR', value: 'QR', icon: 'qr_code_2' },
              { label: 'Mixto', value: 'MIXTO', icon: 'call_split' },
            ]"
          />

          <div v-if="tipoPago === 'MIXTO'" class="row q-col-gutter-sm q-mt-xs">
            <div class="col-6">
              <q-input
                v-model.number="montoEfectivo"
                type="number"
                step="0.01"
                label="Efectivo"
                dense
                outlined
                @update:model-value="montoQr = redondear(monto - Number($event || 0))"
              />
            </div>
            <div class="col-6">
              <q-input
                v-model.number="montoQr"
                type="number"
                step="0.01"
                label="QR"
                dense
                outlined
              />
            </div>
          </div>

          <div class="row justify-end q-gutter-sm q-mt-md">
            <q-btn
              flat
              no-caps
              color="grey-7"
              label="Cancelar"
              @click="emit('update:modelValue', false)"
            />
            <q-btn
              type="submit"
              unelevated
              no-caps
              icon="save"
              :color="esIngreso ? 'positive' : 'negative'"
              :label="esIngreso ? 'Registrar ingreso' : 'Registrar egreso'"
              :loading="guardando"
            />
          </div>
        </q-form>
      </q-card-section>
    </q-card>
  </q-dialog>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useQuasar } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import type { TipoPago } from '@/types/venta';

const props = defineProps<{
  modelValue: boolean;
  tipo: 'INGRESO' | 'EGRESO';
  sucursalId?: number; // sucursal de la caja (sin ella, la del usuario)
}>();
const emit = defineEmits<{ 'update:modelValue': [abierto: boolean]; guardado: [] }>();

const $q = useQuasar();
const esIngreso = computed(() => props.tipo === 'INGRESO');

const concepto = ref('');
const persona = ref('');
const monto = ref<number>(0);
const tipoPago = ref<TipoPago>('EFECTIVO');
const montoEfectivo = ref<number>(0);
const montoQr = ref<number>(0);
const guardando = ref(false);

const sugerencias = computed(() =>
  esIngreso.value
    ? ['Venta de cartones', 'Venta de bolsas', 'Inyectable / servicio', 'Otro ingreso']
    : [
        'Pago de luz',
        'Pago de agua',
        'Pago de internet',
        'Pago de alquiler',
        'Sueldo',
        'Otro egreso',
      ],
);

const redondear = (v: number) => Math.round(v * 100) / 100;

// Limpia el formulario cada vez que se abre
watch(
  () => props.modelValue,
  (abierto) => {
    if (!abierto) return;
    concepto.value = '';
    persona.value = '';
    monto.value = 0;
    tipoPago.value = 'EFECTIVO';
    montoEfectivo.value = 0;
    montoQr.value = 0;
  },
);

async function guardar() {
  guardando.value = true;
  try {
    const { data } = await api.post<{ message: string }>('/ventas/movimientos', {
      tipo: props.tipo,
      sucursal_id: props.sucursalId || null,
      concepto: concepto.value,
      persona: persona.value,
      monto: redondear(Number(monto.value)),
      tipo_pago: tipoPago.value,
      monto_efectivo: tipoPago.value === 'MIXTO' ? montoEfectivo.value : null,
      monto_qr: tipoPago.value === 'MIXTO' ? montoQr.value : null,
    });
    $q.notify({ type: 'positive', message: data.message, position: 'top' });
    emit('update:modelValue', false);
    emit('guardado');
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    guardando.value = false;
  }
}
</script>

<style scoped>
.mov-card {
  width: min(96vw, 440px);
}
</style>
