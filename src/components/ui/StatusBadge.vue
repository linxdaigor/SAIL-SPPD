<script setup lang="ts">
defineProps<{
  variant: "active" | "inactive" | "dalam_daerah" | "luar_daerah" | "deleted" | "info";
  label?: string;
}>();

const styles: Record<string, string> = {
  active: "bg-[#0E9B6B]/10 text-[#0E9B6B] ring-[#0E9B6B]/25",
  inactive: "bg-slate-100 text-slate-600 ring-slate-200",
  dalam_daerah: "bg-[#0E9B6B]/10 text-[#0E9B6B] ring-[#0E9B6B]/25",
  luar_daerah: "bg-[#7A0C1E]/10 text-[#7A0C1E] ring-[#7A0C1E]/25",
  deleted: "bg-rose-50 text-rose-700 ring-rose-200",
  info: "bg-[#FFF6E0] text-[#7A0C1E] ring-[#C9A227]/40",
};

const defaultLabels: Record<string, string> = {
  active: "Aktif",
  inactive: "Nonaktif",
  dalam_daerah: "Dalam Daerah",
  luar_daerah: "Luar Daerah",
  deleted: "Dihapus",
  info: "Info",
};
</script>

<template>
  <span
    class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium ring-1 ring-inset"
    :class="styles[variant]"
  >
    {{ label ?? defaultLabels[variant] }}
  </span>
</template>
