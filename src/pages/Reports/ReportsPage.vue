<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { save } from "@tauri-apps/plugin-dialog";
import { FileSpreadsheet, FileText, FileDown, RefreshCw } from "lucide-vue-next";
import maskotMemeriksa from "@/assets/brand/maskot-memeriksa.png";
import AppLayout from "@/layouts/AppLayout.vue";
import DateInput from "@/components/ui/DateInput.vue";
import { api, extractErrorMessage } from "@/services/api";
import { useToast } from "@/composables/useToast";
import { formatDateDDMMYYYY } from "@/utils/date";
import type {
  BpkLampiranReportData,
  Department,
  Employee,
  ReportTableData,
} from "@/types";

const toast = useToast();

const reportTypes = [
  { value: "rekap_bpk", label: "Template Rekap Belanja Perjadin (Lampiran 8a & 8b — 2 Sheet/2 PDF)" },
  { value: "destination_recap", label: "Rekap Tujuan Perjalanan Dinas (Jumlah Kunjungan)" },
  { value: "destination_employee_detail", label: "Rekap Detail per Bulan, Tujuan & Nama Pegawai" },
  { value: "employee_history", label: "Riwayat Perjalanan per Pegawai" },
  { value: "employee_trip_count", label: "Rekap Perjalanan per Pegawai (Dalam & Luar Daerah)" },
  { value: "all_trips", label: "Seluruh Surat Tugas" },
  { value: "dalam_daerah", label: "Perjalanan Dalam Daerah" },
  { value: "luar_daerah", label: "Perjalanan Luar Daerah" },
  { value: "department_recap", label: "Rekap per Bidang" },
  { value: "monthly_recap", label: "Rekap Bulanan" },
  { value: "yearly_recap", label: "Rekap Tahunan" },
  { value: "employee_total_days", label: "Total Hari Perjalanan per Pegawai" },
];

const currentYear = new Date().getFullYear();
const yearOptions = Array.from({ length: 6 }, (_, i) => currentYear - 4 + i).reverse();

const filter = reactive({
  reportType: "rekap_bpk",
  year: currentYear as number | null,
  tripType: "all",
  departmentId: null as number | null,
  employeeId: null as number | null,
  startDate: "",
  endDate: "",
});

const departments = ref<Department[]>([]);
const employees = ref<Employee[]>([]);
const loading = ref(false);
const exporting = ref(false);
const preview = ref<ReportTableData | null>(null);
const bpkPreview = ref<BpkLampiranReportData | null>(null);
const bpkTab = ref<"8a" | "8b">("8a");
const lastExportPaths = ref<string[]>([]);

const isBpkMode = computed(() => filter.reportType === "rekap_bpk");

const selectedEmployeeName = computed(() => {
  if (!filter.employeeId) return null;
  return employees.value.find((e) => e.id === filter.employeeId)?.name ?? null;
});

function formatRp(val: number): string {
  return "Rp " + (val || 0).toLocaleString("id-ID");
}

function orNull(s: string): string {
  const t = (s || "").trim();
  return t ? t : "null";
}

function formatShortDate(iso: string): string {
  return formatDateDDMMYYYY(iso, "null");
}

async function loadMasterOptions() {
  try {
    const [d, e] = await Promise.all([
      api.listDepartments({ activeOnly: false }),
      api.listEmployees({ activeOnly: false }),
    ]);
    departments.value = d;
    employees.value = e;
  } catch (err) {
    toast.error("Gagal memuat filter", extractErrorMessage(err));
  }
}

async function generatePreview() {
  loading.value = true;
  lastExportPaths.value = [];
  const payload = {
    reportType: filter.reportType,
    year: filter.year,
    tripType: filter.tripType === "all" ? null : filter.tripType,
    departmentId: filter.departmentId,
    employeeId: filter.employeeId,
    startDate: filter.startDate || null,
    endDate: filter.endDate || null,
  };
  try {
    if (isBpkMode.value) {
      bpkPreview.value = await api.previewBpkReport(payload);
      preview.value = null;
    } else {
      preview.value = await api.previewReport(payload);
      bpkPreview.value = null;
    }
  } catch (err) {
    toast.error("Gagal memuat laporan", extractErrorMessage(err));
  } finally {
    loading.value = false;
  }
}

async function handleExport(format: "xlsx" | "pdf" | "csv") {
  const extLabel = format.toUpperCase();
  const defaultName = isBpkMode.value
    ? format === "xlsx"
      ? `rekap_perjalanan_dinas_lampiran_8a_8b.xlsx`
      : `rekap_perjalanan_dinas.pdf`
    : `laporan_${filter.reportType}.${format}`;

  const destPath = await save({
    title:
      isBpkMode.value && format === "pdf"
        ? "Pilih Nama Dasar untuk 2 File PDF (Lampiran 8a & 8b)"
        : `Simpan Laporan (${extLabel})`,
    defaultPath: defaultName,
    filters: [{ name: `${extLabel} File`, extensions: [format] }],
  });
  if (!destPath) return;

  exporting.value = true;
  lastExportPaths.value = [];
  try {
    const res = await api.exportReport(
      {
        reportType: filter.reportType,
        year: filter.year,
        tripType: filter.tripType === "all" ? null : filter.tripType,
        departmentId: filter.departmentId,
        employeeId: filter.employeeId,
        startDate: filter.startDate || null,
        endDate: filter.endDate || null,
      },
      format,
      destPath
    );
    if (res.extraPaths && res.extraPaths.length > 0) {
      lastExportPaths.value = res.extraPaths;
      toast.success(
        "Ekspor 2 File PDF Berhasil",
        res.extraPaths.join(" | ")
      );
    } else {
      lastExportPaths.value = [res.filePath];
      toast.success(
        `Ekspor ${extLabel} berhasil`,
        `${res.rowCount} baris disimpan ke ${res.filePath}`
      );
    }
  } catch (err) {
    toast.error(`Gagal ekspor ${extLabel}`, extractErrorMessage(err));
  } finally {
    exporting.value = false;
  }
}

onMounted(async () => {
  await loadMasterOptions();
  await generatePreview();
});
</script>

<template>
  <AppLayout>
    <div class="space-y-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-lg font-bold text-slate-900">Laporan &amp; Ekspor Data</h2>
          <p class="text-xs text-slate-500">
            Template Lampiran 8a &amp; 8b otomatis diekspor menjadi <strong>2 sheet di Excel</strong> atau <strong>2 file di PDF</strong>.
          </p>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <button
            type="button"
            :disabled="exporting"
            class="inline-flex items-center gap-1.5 rounded-lg bg-[#0E9B6B] px-3.5 py-2 text-xs font-semibold text-white hover:bg-[#0b7e57] disabled:opacity-60"
            @click="handleExport('xlsx')"
          >
            <FileSpreadsheet class="h-4 w-4" />
            {{ isBpkMode ? "Ekspor XLSX (2 Sheet)" : "Ekspor XLSX" }}
          </button>
          <button
            type="button"
            :disabled="exporting"
            class="inline-flex items-center gap-1.5 rounded-lg bg-[#7A0C1E] px-3.5 py-2 text-xs font-semibold text-white hover:bg-[#B3122E] disabled:opacity-60"
            @click="handleExport('pdf')"
          >
            <FileText class="h-4 w-4" />
            {{ isBpkMode ? "Ekspor PDF (2 File)" : "Ekspor PDF" }}
          </button>
          <button
            v-if="!isBpkMode"
            type="button"
            :disabled="exporting"
            class="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50 disabled:opacity-60"
            @click="handleExport('csv')"
          >
            <FileDown class="h-4 w-4" />
            Ekspor CSV
          </button>
        </div>
      </div>

      <!-- Info Banner after export -->
      <div
        v-if="lastExportPaths.length > 0"
        class="rounded-xl border border-[#0E9B6B]/30 bg-[#0E9B6B]/10 p-3.5 text-xs text-emerald-950"
      >
        <p class="font-bold text-[#0E9B6B]">File Laporan Berhasil Dibuat:</p>
        <ul class="mt-1 list-disc pl-5">
          <li v-for="p in lastExportPaths" :key="p" class="font-mono text-[11px]">{{ p }}</li>
        </ul>
      </div>

      <!-- Filter Panel -->
      <div class="grid grid-cols-1 gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm md:grid-cols-4">
        <div class="md:col-span-2">
          <label class="mb-1 block text-xs font-semibold text-slate-700">Jenis Laporan</label>
          <select
            v-model="filter.reportType"
            class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium"
            @change="generatePreview"
          >
            <option v-for="rt in reportTypes" :key="rt.value" :value="rt.value">
              {{ rt.label }}
            </option>
          </select>
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Tahun</label>
          <select
            v-model="filter.year"
            class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
            @change="generatePreview"
          >
            <option :value="null">Semua Tahun</option>
            <option v-for="y in yearOptions" :key="y" :value="y">{{ y }}</option>
          </select>
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Jenis Perjalanan</label>
          <select
            v-model="filter.tripType"
            :disabled="isBpkMode"
            class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm disabled:bg-slate-100"
            @change="generatePreview"
          >
            <option value="all">Semua Jenis (8a &amp; 8b)</option>
            <option value="dalam_daerah">Dalam Daerah</option>
            <option value="luar_daerah">Luar Daerah</option>
          </select>
        </div>

        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Bidang</label>
          <select
            v-model="filter.departmentId"
            class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
            @change="generatePreview"
          >
            <option :value="null">Semua Bidang</option>
            <option v-for="d in departments" :key="d.id" :value="d.id">{{ d.name }}</option>
          </select>
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Pegawai</label>
          <select
            v-model="filter.employeeId"
            class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
            @change="generatePreview"
          >
            <option :value="null">Semua Pegawai</option>
            <option v-for="e in employees" :key="e.id" :value="e.id">
              {{ e.name }}{{ e.isActive ? "" : " (Nonaktif)" }}
            </option>
          </select>
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Dari Tanggal</label>
          <DateInput
            v-model="filter.startDate"
            @change="generatePreview"
          />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Sampai Tanggal</label>
          <div class="flex gap-2">
            <div class="flex-1">
              <DateInput
                v-model="filter.endDate"
                @change="generatePreview"
              />
            </div>
            <button
              type="button"
              title="Muat Ulang"
              class="rounded-lg border border-slate-300 px-2.5 text-slate-600 hover:bg-slate-50"
              @click="generatePreview"
            >
              <RefreshCw class="h-4 w-4" />
            </button>
          </div>
        </div>
      </div>

      <!-- BPK Lampiran 8a & 8b Preview -->
      <div
        v-if="isBpkMode && bpkPreview"
        class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm"
      >
        <div class="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-[#FFF6E0]/60 px-5 py-3.5">
          <div class="flex items-center gap-3">
            <img :src="maskotMemeriksa" alt="Pemeriksa" class="h-10 w-10 object-contain" />
            <div>
              <h3 class="text-sm font-bold text-[#7A0C1E]">
                Template Rekap Belanja Perjalanan Dinas (Lampiran 8a &amp; 8b)
                <span v-if="selectedEmployeeName" class="text-slate-700">— {{ selectedEmployeeName }}</span>
              </h3>
              <p class="text-xs text-slate-600">
                {{ bpkPreview.opdName }} · Periode: {{ bpkPreview.periodLabel }}
              </p>
            </div>
          </div>

          <div class="flex items-center gap-2">
            <button
              type="button"
              class="rounded-lg px-3 py-1.5 text-xs font-semibold transition-colors"
              :class="
                bpkTab === '8a'
                  ? 'bg-[#7A0C1E] text-white'
                  : 'bg-white text-slate-700 ring-1 ring-slate-300 hover:bg-slate-50'
              "
              @click="bpkTab = '8a'"
            >
              Lampiran 8a — Luar Daerah ({{ bpkPreview.luarDaerahRows.length }})
            </button>
            <button
              type="button"
              class="rounded-lg px-3 py-1.5 text-xs font-semibold transition-colors"
              :class="
                bpkTab === '8b'
                  ? 'bg-[#0E9B6B] text-white'
                  : 'bg-white text-slate-700 ring-1 ring-slate-300 hover:bg-slate-50'
              "
              @click="bpkTab = '8b'"
            >
              Lampiran 8b — Dalam Daerah ({{ bpkPreview.dalamDaerahRows.length }})
            </button>
          </div>
        </div>

        <!-- Tab 8a -->
        <div v-if="bpkTab === '8a'">
          <div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 bg-slate-50 px-5 py-2.5 text-xs">
            <span>Total Rekap Luar Daerah: <strong class="text-[#7A0C1E]">{{ formatRp(bpkPreview.luarDaerahTotal) }}</strong></span>
            <span>Realisasi LRA: <strong>{{ formatRp(bpkPreview.lraLuarDaerah) }}</strong></span>
            <span>Selisih: <strong class="text-slate-900">{{ formatRp(bpkPreview.selisihLuarDaerah) }}</strong></span>
          </div>
          <div class="overflow-x-auto">
            <table class="w-full text-left text-[11px] whitespace-nowrap">
              <thead class="bg-[#DCE6F2] text-slate-800">
                <tr>
                  <th class="border border-slate-300 px-2 py-2">No</th>
                  <th class="border border-slate-300 px-2 py-2">Nama Lengkap Tanpa Gelar</th>
                  <th class="border border-slate-300 px-2 py-2">NIP</th>
                  <th class="border border-slate-300 px-2 py-2">Jabatan</th>
                  <th class="border border-slate-300 px-2 py-2">Gol</th>
                  <th class="border border-slate-300 px-2 py-2">Dalam Rangka</th>
                  <th class="border border-slate-300 px-2 py-2">Bidang/Unit</th>
                  <th class="border border-slate-300 px-2 py-2">No. SPPD</th>
                  <th class="border border-slate-300 px-2 py-2">Tgl SPPD</th>
                  <th class="border border-slate-300 px-2 py-2">Daerah Tujuan</th>
                  <th class="border border-slate-300 px-2 py-2">Instansi Tujuan</th>
                  <th class="border border-slate-300 px-2 py-2">Brgkt</th>
                  <th class="border border-slate-300 px-2 py-2">Kmbli</th>
                  <th class="border border-slate-300 px-2 py-2">Hari</th>
                  <th class="border border-slate-300 px-2 py-2">No. TBK</th>
                  <th class="border border-slate-300 px-2 py-2">Tgl Bukti</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Jumlah Dibayarkan</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Uang Harian</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Transport Pswt/Kpl</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Taksi</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Penginapan</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Representasi</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Sewa Kend.</th>
                  <th class="border border-slate-300 px-2 py-2">Hotel</th>
                  <th class="border border-slate-300 px-2 py-2">Bill/Folio</th>
                  <th class="border border-slate-300 px-2 py-2">Kamar</th>
                  <th class="border border-slate-300 px-2 py-2">Check In</th>
                  <th class="border border-slate-300 px-2 py-2">Check Out</th>
                  <th class="border border-slate-300 px-2 py-2">Maskapai Brgkt</th>
                  <th class="border border-slate-300 px-2 py-2">Tiket Brgkt</th>
                  <th class="border border-slate-300 px-2 py-2">Flight Brgkt</th>
                  <th class="border border-slate-300 px-2 py-2">Harga Brgkt</th>
                  <th class="border border-slate-300 px-2 py-2">Maskapai Kmbli</th>
                  <th class="border border-slate-300 px-2 py-2">Tiket Kmbli</th>
                  <th class="border border-slate-300 px-2 py-2">Flight Kmbli</th>
                  <th class="border border-slate-300 px-2 py-2">Harga Kmbli</th>
                </tr>
              </thead>
              <tbody>
                <tr v-if="bpkPreview.luarDaerahRows.length === 0">
                  <td colspan="36" class="px-4 py-8 text-center text-slate-400">
                    Tidak ada perjalanan dinas luar daerah pada filter ini.
                  </td>
                </tr>
                <tr v-for="r in bpkPreview.luarDaerahRows" :key="r.no" class="hover:bg-slate-50">
                  <td class="border border-slate-200 px-2 py-1.5">{{ r.no }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 font-semibold">{{ orNull(r.nameNoTitle) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.nip) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.position) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.grade) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 max-w-xs truncate" :title="r.purpose">{{ orNull(r.purpose) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.departmentName) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.sppdNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.sppdDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.destination) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.destinationInstitution) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.departureDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.returnDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-center">{{ r.durationDays }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.tbkNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.tbkDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right font-bold text-[#7A0C1E]">{{ formatRp(r.totalPaid) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.dailyAllowance) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.ticketTransportCost) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.taxiCost) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.lodgingCost) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.representationCost) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.vehicleRentalCost) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.hotelName) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.hotelBillNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.hotelRoomNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.hotelCheckinDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.hotelCheckoutDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.depCarrier) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.depTicketNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.depFlightNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.depPrice) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.retCarrier) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.retTicketNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.retFlightNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.retPrice) }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <!-- Tab 8b -->
        <div v-else>
          <div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 bg-slate-50 px-5 py-2.5 text-xs">
            <span>Total Rekap Dalam Daerah: <strong class="text-[#0E9B6B]">{{ formatRp(bpkPreview.dalamDaerahTotal) }}</strong></span>
            <span>Realisasi LRA: <strong>{{ formatRp(bpkPreview.lraDalamDaerah) }}</strong></span>
            <span>Selisih: <strong class="text-slate-900">{{ formatRp(bpkPreview.selisihDalamDaerah) }}</strong></span>
          </div>
          <div class="overflow-x-auto">
            <table class="w-full text-left text-[11px] whitespace-nowrap">
              <thead class="bg-[#DCE6F2] text-slate-800">
                <tr>
                  <th class="border border-slate-300 px-2 py-2">No</th>
                  <th class="border border-slate-300 px-2 py-2">Nama Lengkap Tanpa Gelar</th>
                  <th class="border border-slate-300 px-2 py-2">NIP</th>
                  <th class="border border-slate-300 px-2 py-2">Jabatan</th>
                  <th class="border border-slate-300 px-2 py-2">Gol</th>
                  <th class="border border-slate-300 px-2 py-2">Keperluan / Dalam Rangka</th>
                  <th class="border border-slate-300 px-2 py-2">No. SPPD</th>
                  <th class="border border-slate-300 px-2 py-2">Tgl SPPD</th>
                  <th class="border border-slate-300 px-2 py-2">Tempat Tujuan</th>
                  <th class="border border-slate-300 px-2 py-2">Berangkat</th>
                  <th class="border border-slate-300 px-2 py-2">Kembali</th>
                  <th class="border border-slate-300 px-2 py-2">Hari</th>
                  <th class="border border-slate-300 px-2 py-2">No. TBK</th>
                  <th class="border border-slate-300 px-2 py-2">Tgl Bukti</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Jumlah Dibayarkan</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">UH Per Hari</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">UH Total</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Bantuan Transport</th>
                  <th class="border border-slate-300 px-2 py-2 text-right">Biaya Lain</th>
                </tr>
              </thead>
              <tbody>
                <tr v-if="bpkPreview.dalamDaerahRows.length === 0">
                  <td colspan="19" class="px-4 py-8 text-center text-slate-400">
                    NIHIL — Tidak ada perjalanan dinas dalam daerah pada filter ini.
                  </td>
                </tr>
                <tr v-for="r in bpkPreview.dalamDaerahRows" :key="r.no" class="hover:bg-slate-50">
                  <td class="border border-slate-200 px-2 py-1.5">{{ r.no }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 font-semibold">{{ orNull(r.nameNoTitle) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.nip) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.position) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.grade) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 max-w-xs truncate" :title="r.purpose">{{ orNull(r.purpose) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.sppdNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.sppdDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.destination) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.departureDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.returnDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-center">{{ r.durationDays }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ orNull(r.tbkNumber) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5">{{ formatShortDate(r.tbkDate) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right font-bold text-[#0E9B6B]">{{ formatRp(r.totalPaid) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.dailyAllowancePerDay) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.dailyAllowance) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.ticketTransportCost) }}</td>
                  <td class="border border-slate-200 px-2 py-1.5 text-right">{{ formatRp(r.otherCost) }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>

      <!-- Standard Reports Preview Table -->
      <div v-else class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
        <div class="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-[#FFF6E0]/50 px-5 py-3.5">
          <div class="flex items-center gap-3">
            <img :src="maskotMemeriksa" alt="Pemeriksa Laporan" class="h-10 w-10 object-contain" />
            <div>
              <h3 class="text-sm font-semibold text-[#7A0C1E]">
                {{ preview?.title ?? "Pratinjau Laporan" }}
                <span v-if="selectedEmployeeName" class="text-slate-700">
                  — {{ selectedEmployeeName }}
                </span>
              </h3>
              <p class="text-xs text-slate-600">
                Periode: {{ preview?.periodLabel ?? "-" }} · {{ preview?.totalRows ?? 0 }} baris data
              </p>
            </div>
          </div>
          <div v-if="preview" class="flex flex-wrap items-center gap-2 text-xs">
            <span class="rounded-full bg-[#0E9B6B]/10 px-3 py-1 font-semibold text-[#0E9B6B]">
              Dalam Daerah: {{ preview.dalamDaerahTotal }} kali
            </span>
            <span class="rounded-full bg-[#7A0C1E]/10 px-3 py-1 font-semibold text-[#7A0C1E]">
              Luar Daerah: {{ preview.luarDaerahTotal }} kali
            </span>
            <span class="rounded-full bg-white px-3 py-1 font-bold text-[#7A0C1E] ring-1 ring-[#C9A227]/50">
              Total Perjalanan: {{ preview.totalTripsSummary }} kali
            </span>
          </div>
        </div>
        <div class="overflow-x-auto">
          <table class="w-full text-left text-xs">
            <thead v-if="preview" class="bg-slate-50 uppercase text-slate-500">
              <tr>
                <th v-for="col in preview.columns" :key="col" class="px-4 py-2.5 font-semibold">
                  {{ col }}
                </th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-if="loading">
                <td :colspan="preview?.columns.length || 5" class="px-4 py-8 text-center text-slate-400">
                  Menyiapkan pratinjau laporan...
                </td>
              </tr>
              <tr v-else-if="!preview || preview.rows.length === 0">
                <td :colspan="preview?.columns.length || 5" class="px-4 py-8 text-center text-slate-400">
                  Tidak ada data yang cocok dengan filter laporan.
                </td>
              </tr>
              <tr v-for="(row, rIdx) in preview?.rows" :key="rIdx" class="hover:bg-slate-50">
                <td v-for="(cell, cIdx) in row" :key="cIdx" class="px-4 py-2.5 text-slate-700">
                  {{ cell || "-" }}
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </AppLayout>
</template>
