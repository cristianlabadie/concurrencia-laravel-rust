<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';

import DemoCard from '@/components/DemoCard.vue';
import type { Report, ReportStatus } from '@/types/report';

defineProps<{
    reports: Report[];
    queuedJobs: number;
}>();

const form = useForm({ count: 5 });

const statusLabels: Record<ReportStatus, string> = {
    queued: 'En cola',
    running: 'Procesando',
    completed: 'Listo',
};

const statusClasses: Record<ReportStatus, string> = {
    queued: 'bg-zinc-100 text-zinc-600',
    running: 'bg-amber-100 text-amber-800',
    completed: 'bg-emerald-100 text-emerald-800',
};

function seconds(report: Report) {
    if (!report.started_at || !report.finished_at) return null;

    return ((Date.parse(report.finished_at) - Date.parse(report.started_at)) / 1000).toFixed(1);
}

function submit() {
    form.post('/reports', { preserveScroll: true });
}
</script>

<template>
    <DemoCard
        :step="3"
        title="Jobs en cola con progreso en vivo"
        concept="queue + live props"
        benefit="Cada reporte es un job que procesa un worker con --concurrency=3: tres corren a la vez y el resto espera. Cada avance emite un evento por WebSocket y la prop de Inertia se recarga sola, sin polling."
    >
        <form class="flex flex-wrap items-center gap-4" @submit.prevent="submit">
            <label class="flex items-center gap-3 text-sm text-zinc-700">
                Encolar
                <select v-model.number="form.count" class="rounded-lg border border-zinc-300 px-2 py-1.5 text-sm">
                    <option v-for="count in [1, 3, 5, 10]" :key="count" :value="count">{{ count }}</option>
                </select>
                reportes
            </label>
            <span class="text-sm text-zinc-500">
                Filas en tabla <code class="font-mono">jobs</code>:
                <strong class="font-mono text-zinc-900">{{ queuedJobs }}</strong>
            </span>
            <button
                type="submit"
                :disabled="form.processing"
                class="ml-auto rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700 disabled:opacity-50"
            >
                Encolar
            </button>
        </form>

        <ul v-if="reports.length" class="flex flex-col gap-2">
            <li v-for="report in reports" :key="report.id" class="flex items-center gap-3 text-sm">
                <span class="w-44 shrink-0 truncate font-mono text-xs text-zinc-500"
                    >#{{ report.id }} {{ report.name }}</span
                >
                <div class="h-2 grow overflow-hidden rounded-full bg-zinc-100">
                    <div
                        class="h-full rounded-full transition-all duration-300"
                        :class="report.status === 'completed' ? 'bg-emerald-500' : 'bg-orange-500'"
                        :style="{ width: `${report.progress}%` }"
                    />
                </div>
                <span class="w-10 text-right font-mono text-xs text-zinc-600">{{ report.progress }}%</span>
                <span class="w-24 rounded-full px-2 py-0.5 text-center text-xs" :class="statusClasses[report.status]">
                    {{ statusLabels[report.status] }}
                </span>
                <span class="w-12 text-right font-mono text-xs text-zinc-400">
                    {{ seconds(report) ? `${seconds(report)} s` : '' }}
                </span>
            </li>
        </ul>
        <p v-else class="text-sm text-zinc-400">Aún no hay reportes. Encola 5 y abre esta página en otra pestaña.</p>
    </DemoCard>
</template>
