<script setup lang="ts">
import { X } from "lucide-vue-next";

defineProps<{
  show: boolean;
  title: string;
  subtitle?: string;
  maxWidth?: "md" | "lg" | "xl" | "2xl" | "4xl" | "5xl";
}>();

const emit = defineEmits<{
  close: [];
}>();

const widthClass = {
  md: "max-w-md",
  lg: "max-w-lg",
  xl: "max-w-xl",
  "2xl": "max-w-2xl",
  "4xl": "max-w-4xl",
  "5xl": "max-w-5xl",
};
</script>

<template>
  <Teleport to="body">
    <div
      v-if="show"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-[1px]"
      @mousedown.self="emit('close')"
    >
      <div
        class="flex max-h-[90vh] w-full flex-col overflow-hidden rounded-xl bg-white shadow-2xl ring-1 ring-slate-200"
        :class="widthClass[maxWidth ?? 'lg']"
      >
        <div class="flex items-start justify-between border-b border-slate-200 px-6 py-4">
          <div>
            <h3 class="text-base font-semibold text-slate-900">{{ title }}</h3>
            <p v-if="subtitle" class="mt-0.5 text-xs text-slate-500">{{ subtitle }}</p>
          </div>
          <button
            type="button"
            class="rounded-lg p-1 text-slate-400 hover:bg-slate-100 hover:text-slate-600"
            @click="emit('close')"
          >
            <X class="h-5 w-5" />
          </button>
        </div>
        <div class="overflow-y-auto px-6 py-4">
          <slot />
        </div>
        <div
          v-if="$slots.footer"
          class="flex items-center justify-end gap-3 border-t border-slate-200 bg-slate-50 px-6 py-3"
        >
          <slot name="footer" />
        </div>
      </div>
    </div>
  </Teleport>
</template>
