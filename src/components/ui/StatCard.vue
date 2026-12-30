<script setup lang="ts">
import type { Component } from "vue";

defineProps<{
  label: string;
  value: string | number;
  hint?: string;
  icon: Component;
  tone?: "blue" | "emerald" | "indigo" | "amber" | "slate";
}>();

const toneMap = {
  blue: "bg-[#7A0C1E]/10 text-[#7A0C1E] ring-[#7A0C1E]/20",
  emerald: "bg-[#0E9B6B]/10 text-[#0E9B6B] ring-[#0E9B6B]/20",
  indigo: "bg-[#B3122E]/10 text-[#B3122E] ring-[#B3122E]/20",
  amber: "bg-[#FFF6E0] text-[#9A7409] ring-[#C9A227]/35",
  slate: "bg-slate-100 text-slate-700 ring-slate-200",
};
</script>

<template>
  <div class="rounded-xl border border-slate-200 bg-white p-4 shadow-sm">
    <div class="flex items-start justify-between gap-3">
      <div>
        <p class="text-xs font-medium uppercase tracking-wide text-slate-500">
          {{ label }}
        </p>
        <p class="mt-1.5 text-2xl font-bold tracking-tight text-slate-900">
          {{ value }}
        </p>
        <p v-if="hint" class="mt-1 text-xs text-slate-500">{{ hint }}</p>
      </div>
      <div
        class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg ring-1"
        :class="toneMap[tone ?? 'blue']"
      >
        <component :is="icon" class="h-5 w-5" />
      </div>
    </div>
  </div>
</template>
