<script setup lang="ts">
import { useForm, usePage } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import DemoCard from '@/components/DemoCard.vue';

interface ConcurrencyRun {
    limit: number;
    total_ms: number;
    sequential_ms: number;
    calls: { service: string; start_ms: number; end_ms: number }[];
}

const form = useForm({ limit: 6 });
const page = usePage();
const run = ref<ConcurrencyRun>();

watch(
    () => page.flash.concurrencyRun,
    (value) => {
        if (value) run.value = value as ConcurrencyRun;
    },
);

const scale = computed(() => run.value?.sequential_ms ?? 1);
const speedup = computed(() => (run.value ? (run.value.sequential_ms / run.value.total_ms).toFixed(1) : null));

function submit() {
    form.post('/concurrency-runs', { preserveScroll: true });
}
</script>

<template>
    <DemoCard
        :step="1"
        title="Concurrencia dentro de un request"
        concept="task::map"
        benefit="El handler consulta 6 servicios lentos. En secuencia, el usuario espera la suma de todos; en paralelo, solo al más lento. El límite controla cuántos corren a la vez (útil con APIs que limitan peticiones)."
    >
        <form class="flex flex-wrap items-center gap-4" @submit.prevent="submit">
            <label class="flex items-center gap-3 text-sm text-zinc-700">
                Concurrencia
                <input v-model.number="form.limit" type="range" min="1" max="6" class="accent-orange-600" />
                <span class="w-24 font-mono text-zinc-900">
                    {{ form.limit }} {{ form.limit === 1 ? '(secuencial)' : 'a la vez' }}
                </span>
            </label>
            <button
                type="submit"
                :disabled="form.processing"
                class="ml-auto rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700 disabled:opacity-50"
            >
                {{ form.processing ? 'Esperando respuesta…' : 'Ejecutar' }}
            </button>
        </form>

        <div v-if="run" class="flex flex-col gap-3">
            <div class="flex flex-col gap-1.5">
                <div v-for="call in run.calls" :key="call.service" class="flex items-center gap-3 text-xs">
                    <span class="w-28 shrink-0 text-zinc-500">{{ call.service }}</span>
                    <div class="relative h-4 grow rounded bg-zinc-100">
                        <div
                            class="absolute inset-y-0 rounded bg-orange-500"
                            :style="{
                                left: `${(call.start_ms / scale) * 100}%`,
                                width: `${((call.end_ms - call.start_ms) / scale) * 100}%`,
                            }"
                        />
                    </div>
                </div>
            </div>
            <p class="text-sm text-zinc-700">
                Respondió en <strong class="font-mono">{{ run.total_ms }} ms</strong> contra
                <span class="font-mono">{{ run.sequential_ms }} ms</span> en secuencia
                <span class="font-semibold text-orange-700">({{ speedup }}× más rápido)</span>.
            </p>
        </div>
        <p v-else class="text-sm text-zinc-400">Prueba con 1 y luego con 6 para comparar la línea de tiempo.</p>
    </DemoCard>
</template>
