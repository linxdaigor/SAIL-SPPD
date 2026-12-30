<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import {
  BarController,
  BarElement,
  CategoryScale,
  Chart,
  Legend,
  LinearScale,
  Tooltip,
} from "chart.js";
import type { MonthlyTripStat } from "@/types";

Chart.register(BarController, BarElement, CategoryScale, LinearScale, Tooltip, Legend);

const props = defineProps<{
  stats: MonthlyTripStat[];
}>();

const canvasRef = ref<HTMLCanvasElement | null>(null);
let chart: Chart | null = null;

function renderChart() {
  if (!canvasRef.value) return;
  if (chart) {
    chart.destroy();
    chart = null;
  }
  chart = new Chart(canvasRef.value, {
    type: "bar",
    data: {
      labels: props.stats.map((s) => s.label),
      datasets: [
        {
          label: "Dalam Daerah",
          data: props.stats.map((s) => s.dalamDaerah),
          backgroundColor: "#0E9B6B",
          borderRadius: 4,
        },
        {
          label: "Luar Daerah",
          data: props.stats.map((s) => s.luarDaerah),
          backgroundColor: "#B3122E",
          borderRadius: 4,
        },
      ],
    },
    options: {
      responsive: true,
      maintainAspectRatio: false,
      plugins: {
        legend: { position: "top" },
      },
      scales: {
        x: { stacked: true, grid: { display: false } },
        y: {
          stacked: true,
          beginAtZero: true,
          ticks: { precision: 0 },
        },
      },
    },
  });
}

onMounted(renderChart);
watch(() => props.stats, renderChart, { deep: true });
onBeforeUnmount(() => {
  chart?.destroy();
});
</script>

<template>
  <div class="h-72 w-full">
    <canvas ref="canvasRef" />
  </div>
</template>
