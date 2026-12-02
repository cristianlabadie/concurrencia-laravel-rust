<script setup lang="ts">
import { useEchoPublic } from '@laravel/echo-vue';
import { ref } from 'vue';

import DemoCard from '@/components/DemoCard.vue';

interface Activity {
    message: string;
    at: string;
}

const entries = ref<Activity[]>([]);

useEchoPublic<Activity>('activity', 'activity', (activity) => {
    entries.value = [activity, ...entries.value].slice(0, 15);
});

function time(at: string) {
    return new Date(at).toLocaleTimeString();
}
</script>

<template>
    <DemoCard
        :step="4"
        title="Feed en tiempo real"
        concept="Reverb + Echo"
        benefit="El servidor empuja mensajes por WebSocket a todas las pestañas abiertas en el canal público activity. Los envían el handler, la tarea en background y un listener del evento ReportUpdated."
    >
        <ol v-if="entries.length" class="flex flex-col gap-1.5 font-mono text-xs">
            <li v-for="(entry, index) in entries" :key="`${entry.at}-${index}`" class="flex gap-3">
                <span class="shrink-0 text-zinc-400">{{ time(entry.at) }}</span>
                <span class="text-zinc-800">{{ entry.message }}</span>
            </li>
        </ol>
        <p v-else class="text-sm text-zinc-400">Esperando eventos…</p>
    </DemoCard>
</template>
