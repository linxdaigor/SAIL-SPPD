<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { ArcElement, Chart, DoughnutController, Legend, Tooltip } from "chart.js";

Chart.register(DoughnutController, ArcElement, Tooltip, Legend);

const props = defineProps<{
  dalamDaerah: number;
  luarDaerah: number;
}>();

const canvasRef = ref<HTMLCanvasElement | null>(null);
let chart: Chart | null = null;

function renderChart() {
  if (!canvasRef.value) return;
  if (chart) {
    chart.destroy();
    chart = null;
  }
  const hasData = props.dalamDaerah + props.luarDaerah > 0;
  chart = new Chart(canvasRef.value, {
    type: "doughnut",
    data: {
      labels: hasData ? ["Dalam Daerah", "Luar Daerah"] : ["Belum Ada Data"],
      datasets: [
        {
          data: hasData ? [props.dalamDaerah, props.luarDaerah] : [1],
          backgroundColor: hasData ? ["#0E9B6B", "#B3122E"] : ["#e2e8f0"],
          borderWidth: 0,
        },
      ],
    },
    options: {
      responsive: true,
      maintainAspectRatio: false,
      cutout: "65%",
      plugins: {
        legend: { position: "bottom" },
      },
    },
  });
}

onMounted(renderChart);
watch(() => [props.dalamDaerah, props.luarDaerah], renderChart);
onBeforeUnmount(() => {
  chart?.destroy();
});
</script>

<template>
  <div class="h-60 w-full">
    <canvas ref="canvasRef" />
  </div>
</template>
