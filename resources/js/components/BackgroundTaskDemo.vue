<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';

import DemoCard from '@/components/DemoCard.vue';

const processing = ref(false);
const responseMs = ref<number>();

function submit() {
    const started = performance.now();

    router.post(
        '/background-tasks',
        {},
        {
            preserveScroll: true,
            onStart: () => (processing.value = true),
            onFinish: () => {
                processing.value = false;
                responseMs.value = Math.round(performance.now() - started);
            },
        },
    );
}
</script>

<template>
    <DemoCard
        :step="2"
        title="Trabajo en segundo plano"
        concept="task::background"
        benefit="El handler responde de inmediato y sigue trabajando 3 s después de enviar la respuesta. Ideal para tareas que el usuario no necesita esperar (webhooks, métricas). Sin reintentos: si importa, usa una cola."
    >
        <div class="flex flex-wrap items-center gap-4">
            <p class="text-sm text-zinc-700">
                <template v-if="responseMs !== undefined">
                    Respuesta en <strong class="font-mono">{{ responseMs }} ms</strong>; mira el feed para ver cuándo
                    termina.
                </template>
                <span v-else class="text-zinc-400">Lanza la tarea y observa el feed de actividad.</span>
            </p>
            <button
                type="button"
                :disabled="processing"
                class="ml-auto rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700 disabled:opacity-50"
                @click="submit"
            >
                Lanzar tarea
            </button>
        </div>
    </DemoCard>
</template>
