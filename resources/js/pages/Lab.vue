<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { ref, watch } from 'vue';

import ActivityFeed from '@/components/ActivityFeed.vue';
import BackgroundTaskDemo from '@/components/BackgroundTaskDemo.vue';
import ConcurrencyDemo from '@/components/ConcurrencyDemo.vue';
import ConnectionStatus from '@/components/ConnectionStatus.vue';
import ReportsDemo from '@/components/ReportsDemo.vue';
import type { Report } from '@/types/report';

defineProps<{
    reports: Report[];
    queuedJobs: number;
}>();

const page = usePage();
const toast = ref<string>();

watch(
    () => page.flash.toast,
    (value) => {
        if (typeof value !== 'string') return;

        toast.value = value;
        setTimeout(() => (toast.value = undefined), 3000);
    },
);
</script>

<template>
    <Head title="Laboratorio de concurrencia" />

    <div class="min-h-screen bg-zinc-50 text-zinc-900">
        <main class="mx-auto flex max-w-6xl flex-col gap-8 px-6 py-10">
            <header class="flex flex-wrap items-end gap-4">
                <div class="flex flex-col gap-1">
                    <h1 class="text-3xl font-semibold tracking-tight">Laboratorio de concurrencia</h1>
                    <p class="text-sm text-zinc-600">
                        Cuatro demos de Laravel for Rust: concurrencia, background, colas y tiempo real. Abre la página
                        en dos pestañas para ver el realtime.
                    </p>
                </div>
                <ConnectionStatus class="ml-auto" />
            </header>

            <div class="grid gap-6 lg:grid-cols-2">
                <ConcurrencyDemo />
                <BackgroundTaskDemo />
                <ReportsDemo :reports="reports" :queued-jobs="queuedJobs" />
                <ActivityFeed />
            </div>
        </main>

        <div
            v-if="toast"
            role="status"
            class="fixed right-6 bottom-6 rounded-lg bg-zinc-900 px-4 py-3 text-sm text-white shadow-lg"
        >
            {{ toast }}
        </div>
    </div>
</template>
