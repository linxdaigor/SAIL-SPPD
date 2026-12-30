<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import {
  Users,
  FileText,
  UserCheck,
  CalendarRange,
} from "lucide-vue-next";
import maskotMengarsipkan from "@/assets/brand/maskot-mengarsipkan.png";
import AppLayout from "@/layouts/AppLayout.vue";
import StatCard from "@/components/ui/StatCard.vue";
import StatusBadge from "@/components/ui/StatusBadge.vue";
import MonthlyTripsChart from "@/components/charts/MonthlyTripsChart.vue";
import TripTypeDoughnutChart from "@/components/charts/TripTypeDoughnutChart.vue";
import { api, extractErrorMessage } from "@/services/api";
import { useToast } from "@/composables/useToast";
import { formatDateDDMMYYYY } from "@/utils/date";
import type { DashboardSummary, Employee } from "@/types";

const router = useRouter();
const toast = useToast();

const currentYear = new Date().getFullYear();
const selectedYear = ref(currentYear);
const selectedEmployeeId = ref<number | null>(null);
const yearOptions = Array.from({ length: 6 }, (_, i) => currentYear - 4 + i).reverse();

const loading = ref(false);
const summary = ref<DashboardSummary | null>(null);
const employees = ref<Employee[]>([]);

const selectedEmployeeName = computed(() => {
  if (!selectedEmployeeId.value) return null;
  return employees.value.find((e) => e.id === selectedEmployeeId.value)?.name ?? null;
});

async function loadEmployeesList() {
  try {
    employees.value = await api.listEmployees({ activeOnly: false });
  } catch {
    // handled on dashboard load
  }
}

async function loadDashboard() {
  loading.value = true;
  try {
    summary.value = await api.getDashboardSummary(
      selectedYear.value,
      selectedEmployeeId.value
    );
  } catch (err) {
    toast.error("Gagal memuat dashboard", extractErrorMessage(err));
  } finally {
    loading.value = false;
  }
}

onMounted(async () => {
  await loadEmployeesList();
  await loadDashboard();
});
</script>

<template>
  <AppLayout>
    <div class="space-y-6">
      <!-- Brand Hero & Filter Bar -->
      <div class="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-[#C9A227]/35 bg-gradient-to-r from-[#FFF6E0] via-white to-[#FFF6E0]/60 px-5 py-4 shadow-sm">
        <div class="flex items-center gap-4">
          <img
            :src="maskotMengarsipkan"
            alt="Maskot SAIL-SPPD"
            class="hidden h-16 w-16 shrink-0 object-contain sm:block"
          />
          <div>
            <h2 class="text-lg font-bold text-[#7A0C1E]">
              Ringkasan Perjalanan Dinas
              <span v-if="selectedEmployeeName" class="text-slate-700">
                — {{ selectedEmployeeName }}
              </span>
            </h2>
            <p class="text-xs text-slate-600">
              Pantau surat tugas dalam daerah dan luar daerah secara real-time (surat tugas yang dihapus tidak dihitung).
            </p>
          </div>
        </div>

        <div class="flex flex-wrap items-center gap-3">
          <div class="flex items-center gap-2">
            <label class="text-xs font-semibold text-slate-700">Filter Pegawai:</label>
            <select
              v-model="selectedEmployeeId"
              class="max-w-[220px] rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-sm font-medium text-slate-800 focus:border-[#7A0C1E] focus:outline-none"
              @change="loadDashboard"
            >
              <option :value="null">Semua Pegawai</option>
              <option v-for="emp in employees" :key="emp.id" :value="emp.id">
                {{ emp.name }}{{ emp.isActive ? "" : " (Nonaktif)" }}
              </option>
            </select>
          </div>

          <div class="flex items-center gap-2">
            <label class="text-xs font-semibold text-slate-700">Tahun:</label>
            <select
              v-model.number="selectedYear"
              class="rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-sm font-medium text-slate-800 focus:border-[#7A0C1E] focus:outline-none"
              @change="loadDashboard"
            >
              <option v-for="y in yearOptions" :key="y" :value="y">{{ y }}</option>
            </select>
          </div>
        </div>
      </div>

      <div v-if="loading && !summary" class="py-12 text-center text-sm text-slate-500">
        Memuat ringkasan data...
      </div>

      <template v-else-if="summary">
        <!-- 4 KPI Cards (Hari Perjalanan Pegawai dihapus sesuai permintaan) -->
        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <StatCard
            label="Pegawai Aktif"
            :value="summary.activeEmployees"
            hint="Siap ditugaskan"
            :icon="Users"
            tone="blue"
          />
          <StatCard
            :label="selectedEmployeeName ? 'Total Perjalanan Pegawai' : 'Total Surat Tugas'"
            :value="summary.totalTrips"
            :hint="selectedEmployeeName ? 'Seluruh tahun (aktif)' : 'Seluruh surat tugas aktif'"
            :icon="FileText"
            tone="indigo"
          />
          <StatCard
            :label="`Dalam Daerah (${summary.year})`"
            :value="summary.typeBreakdown.dalamDaerah"
            :hint="`Tahun ${summary.year}`"
            :icon="UserCheck"
            tone="emerald"
          />
          <StatCard
            :label="`Luar Daerah (${summary.year})`"
            :value="summary.typeBreakdown.luarDaerah"
            :hint="`Total ST ${summary.year}: ${summary.currentYearTrips}`"
            :icon="CalendarRange"
            tone="amber"
          />
        </div>

        <!-- Charts Row -->
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-3">
          <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm lg:col-span-2">
            <div class="mb-4 flex items-center justify-between">
              <h3 class="text-sm font-semibold text-slate-900">
                Grafik Perjalanan Dinas per Bulan ({{ summary.year }})
              </h3>
              <span class="text-xs text-slate-500">Dalam Daerah vs Luar Daerah</span>
            </div>
            <MonthlyTripsChart :stats="summary.monthlyStats" />
          </div>

          <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm">
            <div class="mb-4">
              <h3 class="text-sm font-semibold text-slate-900">
                Perbandingan Jenis Perjalanan ({{ summary.year }})
              </h3>
              <p class="text-xs text-slate-500">
                Total: {{ summary.typeBreakdown.dalamDaerah + summary.typeBreakdown.luarDaerah }} surat tugas
              </p>
            </div>
            <TripTypeDoughnutChart
              :dalam-daerah="summary.typeBreakdown.dalamDaerah"
              :luar-daerah="summary.typeBreakdown.luarDaerah"
            />
            <div class="mt-4 grid grid-cols-2 gap-2 border-t border-slate-100 pt-3 text-center text-xs">
              <div>
                <p class="text-slate-500">Dalam Daerah</p>
                <p class="text-base font-bold text-[#0E9B6B]">
                  {{ summary.typeBreakdown.dalamDaerah }}
                </p>
              </div>
              <div>
                <p class="text-slate-500">Luar Daerah</p>
                <p class="text-base font-bold text-[#B3122E]">
                  {{ summary.typeBreakdown.luarDaerah }}
                </p>
              </div>
            </div>
          </div>
        </div>

        <!-- Rekap Perjalanan Dinas per Pegawai (Dalam & Luar Daerah) -->
        <div class="rounded-xl border border-slate-200 bg-white shadow-sm">
          <div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 px-5 py-3.5">
            <div>
              <h3 class="text-sm font-semibold text-slate-900">
                Rekap Total Perjalanan Dinas per Pegawai ({{ summary.year }})
              </h3>
              <p class="text-xs text-slate-500">
                Menampilkan rincian jumlah perjalanan Dalam Daerah, Luar Daerah, dan Total per pegawai.
              </p>
            </div>
            <button
              type="button"
              class="text-xs font-semibold text-[#7A0C1E] hover:underline"
              @click="router.push('/reports')"
            >
              Cetak / Ekspor Laporan →
            </button>
          </div>
          <div class="max-h-80 overflow-y-auto overflow-x-auto">
            <table class="w-full text-left text-xs">
              <thead class="sticky top-0 bg-slate-50 text-slate-500">
                <tr>
                  <th class="px-4 py-2.5 font-semibold">#</th>
                  <th class="px-4 py-2.5 font-semibold">Pegawai</th>
                  <th class="px-4 py-2.5 font-semibold">Bidang</th>
                  <th class="px-4 py-2.5 text-right font-semibold">Dalam Daerah</th>
                  <th class="px-4 py-2.5 text-right font-semibold">Luar Daerah</th>
                  <th class="px-4 py-2.5 text-right font-semibold">Total Perjalanan</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-100">
                <tr v-if="summary.employeeRecap.length === 0">
                  <td colspan="6" class="px-4 py-6 text-center text-slate-400">
                    Belum ada data pegawai.
                  </td>
                </tr>
                <tr
                  v-for="(emp, idx) in summary.employeeRecap"
                  :key="emp.employeeId"
                  class="hover:bg-[#FFF6E0]/40"
                >
                  <td class="px-4 py-2.5 font-medium text-slate-500">{{ idx + 1 }}</td>
                  <td class="px-4 py-2.5">
                    <p class="font-semibold text-slate-800">
                      {{ emp.name }}
                      <span v-if="!emp.isActive" class="ml-1 text-[10px] text-slate-400">(Nonaktif)</span>
                    </p>
                    <p class="text-[11px] text-slate-400">
                      {{ emp.nip || "Tanpa NIP" }} · {{ emp.position || "-" }}
                    </p>
                  </td>
                  <td class="px-4 py-2.5 text-slate-600">{{ emp.departmentName || "-" }}</td>
                  <td class="px-4 py-2.5 text-right">
                    <span class="rounded-full bg-[#0E9B6B]/10 px-2.5 py-0.5 font-semibold text-[#0E9B6B]">
                      {{ emp.dalamDaerahCount }} kali
                    </span>
                  </td>
                  <td class="px-4 py-2.5 text-right">
                    <span class="rounded-full bg-[#7A0C1E]/10 px-2.5 py-0.5 font-semibold text-[#7A0C1E]">
                      {{ emp.luarDaerahCount }} kali
                    </span>
                  </td>
                  <td class="px-4 py-2.5 text-right font-bold text-slate-900">
                    {{ emp.totalTrips }} kali
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <!-- Top Employees & Department Stats -->
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
          <div class="rounded-xl border border-slate-200 bg-white shadow-sm">
            <div class="border-b border-slate-200 px-5 py-3.5">
              <h3 class="text-sm font-semibold text-slate-900">
                10 Pegawai Surat Tugas Terbanyak ({{ summary.year }})
              </h3>
            </div>
            <div class="overflow-x-auto">
              <table class="w-full text-left text-xs">
                <thead class="bg-slate-50 text-slate-500">
                  <tr>
                    <th class="px-4 py-2.5 font-semibold">#</th>
                    <th class="px-4 py-2.5 font-semibold">Pegawai</th>
                    <th class="px-4 py-2.5 text-right font-semibold">Dalam</th>
                    <th class="px-4 py-2.5 text-right font-semibold">Luar</th>
                    <th class="px-4 py-2.5 text-right font-semibold">Total ST</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-slate-100">
                  <tr v-if="summary.topEmployees.length === 0">
                    <td colspan="5" class="px-4 py-6 text-center text-slate-400">
                      Belum ada data perjalanan pada tahun {{ summary.year }}.
                    </td>
                  </tr>
                  <tr
                    v-for="(emp, idx) in summary.topEmployees"
                    :key="emp.employeeId"
                    class="hover:bg-slate-50"
                  >
                    <td class="px-4 py-2.5 font-medium text-slate-500">{{ idx + 1 }}</td>
                    <td class="px-4 py-2.5">
                      <p class="font-semibold text-slate-800">{{ emp.name }}</p>
                      <p class="text-[11px] text-slate-400">{{ emp.departmentName || "-" }}</p>
                    </td>
                    <td class="px-4 py-2.5 text-right font-semibold text-[#0E9B6B]">
                      {{ emp.dalamDaerahCount }}
                    </td>
                    <td class="px-4 py-2.5 text-right font-semibold text-[#B3122E]">
                      {{ emp.luarDaerahCount }}
                    </td>
                    <td class="px-4 py-2.5 text-right font-bold text-[#7A0C1E]">
                      {{ emp.tripCount }}
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
          </div>

          <div class="rounded-xl border border-slate-200 bg-white shadow-sm">
            <div class="border-b border-slate-200 px-5 py-3.5">
              <h3 class="text-sm font-semibold text-slate-900">
                Statistik Berdasarkan Bidang ({{ summary.year }})
              </h3>
            </div>
            <div class="overflow-x-auto">
              <table class="w-full text-left text-xs">
                <thead class="bg-slate-50 text-slate-500">
                  <tr>
                    <th class="px-4 py-2.5 font-semibold">Nama Bidang</th>
                    <th class="px-4 py-2.5 text-right font-semibold">Pegawai Aktif</th>
                    <th class="px-4 py-2.5 text-right font-semibold">Dalam</th>
                    <th class="px-4 py-2.5 text-right font-semibold">Luar</th>
                    <th class="px-4 py-2.5 text-right font-semibold">Total</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-slate-100">
                  <tr v-if="summary.departmentStats.length === 0">
                    <td colspan="5" class="px-4 py-6 text-center text-slate-400">
                      Belum ada data bidang.
                    </td>
                  </tr>
                  <tr
                    v-for="dept in summary.departmentStats"
                    :key="dept.departmentName"
                    class="hover:bg-slate-50"
                  >
                    <td class="px-4 py-2.5 font-semibold text-slate-800">
                      {{ dept.departmentName }}
                    </td>
                    <td class="px-4 py-2.5 text-right text-slate-600">
                      {{ dept.activeEmployees }}
                    </td>
                    <td class="px-4 py-2.5 text-right font-semibold text-[#0E9B6B]">
                      {{ dept.dalamDaerahCount }}
                    </td>
                    <td class="px-4 py-2.5 text-right font-semibold text-[#B3122E]">
                      {{ dept.luarDaerahCount }}
                    </td>
                    <td class="px-4 py-2.5 text-right font-bold text-[#7A0C1E]">
                      {{ dept.participations }}
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
          </div>
        </div>

        <!-- Recent Trips -->
        <div class="rounded-xl border border-slate-200 bg-white shadow-sm">
          <div class="flex items-center justify-between border-b border-slate-200 px-5 py-3.5">
            <h3 class="text-sm font-semibold text-slate-900">Surat Tugas Terbaru</h3>
            <button
              type="button"
              class="text-xs font-semibold text-[#7A0C1E] hover:underline"
              @click="router.push('/trips')"
            >
              Lihat Semua Surat Tugas →
            </button>
          </div>
          <div class="overflow-x-auto">
            <table class="w-full text-left text-xs">
              <thead class="bg-slate-50 text-slate-500">
                <tr>
                  <th class="px-4 py-2.5 font-semibold">Nomor Surat Tugas</th>
                  <th class="px-4 py-2.5 font-semibold">Jenis</th>
                  <th class="px-4 py-2.5 font-semibold">Tujuan</th>
                  <th class="px-4 py-2.5 font-semibold">Tanggal Berangkat</th>
                  <th class="px-4 py-2.5 font-semibold">Tanggal Kembali</th>
                  <th class="px-4 py-2.5 text-right font-semibold">Peserta</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-100">
                <tr v-if="summary.recentTrips.length === 0">
                  <td colspan="6" class="px-4 py-6 text-center text-slate-400">
                    Belum ada surat tugas yang dicatat.
                  </td>
                </tr>
                <tr
                  v-for="t in summary.recentTrips"
                  :key="t.id"
                  class="hover:bg-slate-50"
                >
                  <td class="px-4 py-2.5 font-semibold text-slate-900">
                    {{ t.assignmentNumber }}
                  </td>
                  <td class="px-4 py-2.5">
                    <StatusBadge
                      :variant="t.tripType === 'luar_daerah' ? 'luar_daerah' : 'dalam_daerah'"
                    />
                  </td>
                  <td class="px-4 py-2.5 text-slate-700">{{ t.destination }}</td>
                  <td class="px-4 py-2.5 text-slate-600">{{ formatDateDDMMYYYY(t.departureDate) }}</td>
                  <td class="px-4 py-2.5 text-slate-600">{{ formatDateDDMMYYYY(t.returnDate) }}</td>
                  <td class="px-4 py-2.5 text-right font-semibold text-slate-800">
                    {{ t.participantCount }} org
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </template>
    </div>
  </AppLayout>
</template>
