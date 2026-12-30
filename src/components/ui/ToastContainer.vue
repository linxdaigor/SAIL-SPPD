<script setup lang="ts">
import { CheckCircle2, AlertTriangle, XCircle, Info, X } from "lucide-vue-next";
import { useToast } from "@/composables/useToast";

const { toasts, remove } = useToast();

const iconMap = {
  success: CheckCircle2,
  error: XCircle,
  warning: AlertTriangle,
  info: Info,
};

const styleMap = {
  success: "border-emerald-200 bg-emerald-50 text-emerald-900",
  error: "border-rose-200 bg-rose-50 text-rose-900",
  warning: "border-amber-200 bg-amber-50 text-amber-900",
  info: "border-sky-200 bg-sky-50 text-sky-900",
};
</script>

<template>
  <div class="pointer-events-none fixed bottom-4 right-4 z-[100] flex w-96 max-w-[calc(100vw-2rem)] flex-col gap-2">
    <div
      v-for="t in toasts"
      :key="t.id"
      class="pointer-events-auto flex items-start gap-3 rounded-xl border p-3.5 shadow-lg"
      :class="styleMap[t.type]"
    >
      <component :is="iconMap[t.type]" class="mt-0.5 h-5 w-5 shrink-0" />
      <div class="min-w-0 flex-1 text-sm">
        <p class="font-semibold">{{ t.title }}</p>
        <p v-if="t.message" class="mt-0.5 text-xs opacity-90 break-words">
          {{ t.message }}
        </p>
      </div>
      <button
        type="button"
        class="rounded p-0.5 opacity-60 hover:opacity-100"
        @click="remove(t.id)"
      >
        <X class="h-4 w-4" />
      </button>
    </div>
  </div>
</template>
