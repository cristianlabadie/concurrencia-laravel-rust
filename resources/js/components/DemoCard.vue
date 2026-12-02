<script setup lang="ts">
defineProps<{
    step: number;
    title: string;
    concept: string;
    benefit: string;
}>();
</script>

<template>
    <section class="flex flex-col gap-5 rounded-2xl border border-zinc-200 bg-white p-6 shadow-sm">
        <header class="flex flex-col gap-2">
            <div class="flex items-center gap-3">
                <span
                    class="flex size-7 shrink-0 items-center justify-center rounded-full bg-zinc-900 text-xs font-semibold text-white"
                >
                    {{ step }}
                </span>
                <h2 class="text-lg font-semibold text-zinc-900">{{ title }}</h2>
                <code class="ml-auto rounded-md bg-orange-50 px-2 py-0.5 text-xs font-medium text-orange-700">
                    {{ concept }}
                </code>
            </div>
            <p class="text-sm leading-relaxed text-zinc-600">{{ benefit }}</p>
        </header>

        <slot />
    </section>
</template>
