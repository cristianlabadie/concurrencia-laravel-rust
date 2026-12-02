<script setup lang="ts">
import { useConnectionStatus } from '@laravel/echo-vue';
import { computed } from 'vue';

const status = useConnectionStatus();

const color = computed(() => {
    switch (status.value) {
        case 'connected':
            return 'bg-emerald-500';
        case 'connecting':
        case 'reconnecting':
            return 'bg-amber-500';
        default:
            return 'bg-red-500';
    }
});
</script>

<template>
    <span class="flex items-center gap-2 rounded-full border border-zinc-200 bg-white px-3 py-1 text-xs text-zinc-600">
        <span class="size-2 rounded-full" :class="color" />
        WebSocket: {{ status }}
    </span>
</template>
