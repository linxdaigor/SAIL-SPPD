<script setup lang="ts">
import { computed, reactive, ref } from "vue";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  FileSpreadsheet,
  Upload,
  Download,
  CheckCircle2,
  AlertTriangle,
  XCircle,
} from "lucide-vue-next";
import maskotMerayakan from "@/assets/brand/maskot-merayakan.png";
import AppLayout from "@/layouts/AppLayout.vue";
import { api, extractErrorMessage } from "@/services/api";
import { useToast } from "@/composables/useToast";
import type {
  ExcelSheetPreview,
  ExcelWorkbookInfo,
  ImportCommitResult,
  ImportPreviewResult,
} from "@/types";

const toast = useToast();

const mode = ref<"bpk_lampiran" | "employees" | "trips">("bpk_lampiran");
const filePath = ref("");
const workbookInfo = ref<ExcelWorkbookInfo | null>(null);
const selectedSheet = ref("");
const sheetPreview = ref<ExcelSheetPreview | null>(null);
const mapping = reactive<Record<string, string | null>>({});
const resolutions = reactive<Record<string, number>>({});

const importPreview = ref<ImportPreviewResult | null>(null);
const commitResult = ref<ImportCommitResult | null>(null);
const busy = ref(false);

const employeeFields = [
  { key: "name", label: "Nama Pegawai", required: true, hints: ["nama", "name", "pegawai"] },
  { key: "nip", label: "NIP", required: false, hints: ["nip"] },
  { key: "position", label: "Jabatan", required: false, hints: ["jabatan", "position"] },
  { key: "rank", label: "Pangkat", required: false, hints: ["pangkat", "rank"] },
  { key: "grade", label: "Golongan", required: false, hints: ["golongan", "gol", "grade"] },
  { key: "department", label: "Bidang", required: false, hints: ["bidang", "unit", "department"] },
  { key: "isActive", label: "Status Aktif", required: false, hints: ["status", "aktif"] },
];

const tripFields = [
  { key: "assignmentNumber", label: "Nomor Surat Tugas", required: true, hints: ["nomor", "no surat", "no. surat", "surat tugas"] },
  { key: "assignmentDate", label: "Tanggal Surat Tugas", required: true, hints: ["tanggal surat", "tgl surat"] },
  { key: "tripType", label: "Jenis Perjalanan", required: true, hints: ["jenis", "kategori", "type"] },
  { key: "destination", label: "Tujuan", required: true, hints: ["tujuan", "kota", "destination"] },
  { key: "purpose", label: "Maksud / Keperluan", required: true, hints: ["keperluan", "maksud", "uraian", "purpose"] },
  { key: "departureDate", label: "Tanggal Berangkat", required: true, hints: ["berangkat", "mulai", "departure"] },
  { key: "returnDate", label: "Tanggal Kembali", required: true, hints: ["kembali", "selesai", "pulang", "return"] },
  { key: "participantNip", label: "NIP Peserta", required: false, hints: ["nip peserta", "nip"] },
  { key: "participantName", label: "Nama Peserta", required: true, hints: ["nama peserta", "peserta", "nama pegawai", "nama"] },
  { key: "notes", label: "Catatan", required: false, hints: ["catatan", "keterangan", "notes"] },
];

const activeFields = computed(() =>
  mode.value === "employees" ? employeeFields : tripFields
);

function resetStateForMode() {
  importPreview.value = null;
  commitResult.value = null;
  Object.keys(mapping).forEach((k) => delete mapping[k]);
  Object.keys(resolutions).forEach((k) => delete resolutions[k]);
  if (mode.value === "bpk_lampiran") {
    sheetPreview.value = null;
    if (filePath.value) {
      runValidationPreview();
    }
  } else if (sheetPreview.value) {
    autoMapHeaders(sheetPreview.value.headers);
  }
}

function autoMapHeaders(headers: string[]) {
  for (const field of activeFields.value) {
    const exact = headers.find(
      (h) => h.trim().toLowerCase() === field.label.toLowerCase()
    );
    if (exact) {
      mapping[field.key] = exact;
      continue;
    }
    const fuzzy = headers.find((h) => {
      const hl = h.toLowerCase();
      return field.hints.some((hint) => hl.includes(hint));
    });
    mapping[field.key] = fuzzy ?? null;
  }
}

async function downloadTemplate() {
  const defaultName =
    mode.value === "bpk_lampiran"
      ? "rekap_perjalanan_dinas_lampiran_8a_8b.xlsx"
      : mode.value === "employees"
        ? "template_impor_pegawai.xlsx"
        : "template_impor_surat_tugas.xlsx";
  const dest = await save({
    title: "Simpan Template Excel Standar",
    defaultPath: defaultName,
    filters: [{ name: "Excel Workbook", extensions: ["xlsx"] }],
  });
  if (!dest) return;
  try {
    const saved = await api.generateImportTemplate(mode.value, dest);
    toast.success("Template dibuat", `Disimpan ke ${saved}`);
  } catch (err) {
    toast.error("Gagal membuat template", extractErrorMessage(err));
  }
}

async function pickExcelFile() {
  const selected = await open({
    title: "Pilih File Excel",
    multiple: false,
    filters: [{ name: "Excel Files", extensions: ["xlsx", "xls", "ods"] }],
  });
  if (!selected || typeof selected !== "string") return;

  busy.value = true;
  importPreview.value = null;
  commitResult.value = null;
  try {
    filePath.value = selected;
    workbookInfo.value = await api.inspectExcel(selected);
    selectedSheet.value = workbookInfo.value.sheetNames[0];
    if (mode.value === "bpk_lampiran") {
      sheetPreview.value = null;
      await runValidationPreview();
    } else {
      await loadSheetPreview();
    }
  } catch (err) {
    toast.error("Gagal membaca Excel", extractErrorMessage(err));
  } finally {
    busy.value = false;
  }
}

async function loadSheetPreview() {
  if (!filePath.value || !selectedSheet.value) return;
  if (mode.value === "bpk_lampiran") {
    await runValidationPreview();
    return;
  }
  busy.value = true;
  importPreview.value = null;
  commitResult.value = null;
  try {
    sheetPreview.value = await api.previewExcelSheet(
      filePath.value,
      selectedSheet.value
    );
    autoMapHeaders(sheetPreview.value.headers);
  } catch (err) {
    toast.error("Gagal membaca sheet", extractErrorMessage(err));
  } finally {
    busy.value = false;
  }
}

async function runValidationPreview() {
  if (!filePath.value || (mode.value !== "bpk_lampiran" && !selectedSheet.value)) return;
  busy.value = true;
  commitResult.value = null;
  try {
    importPreview.value = await api.previewImport(filePath.value, {
      mode: mode.value,
      sheetName: selectedSheet.value || "LAMPIRAN 8a",
      mapping: { ...mapping },
      resolutions: { ...resolutions },
    });
  } catch (err) {
    toast.error("Validasi gagal", extractErrorMessage(err));
  } finally {
    busy.value = false;
  }
}

async function runCommitImport() {
  if (!filePath.value || (mode.value !== "bpk_lampiran" && !selectedSheet.value)) return;
  busy.value = true;
  try {
    const res = await api.commitImport(filePath.value, {
      mode: mode.value,
      sheetName: selectedSheet.value || "LAMPIRAN 8a",
      mapping: { ...mapping },
      resolutions: { ...resolutions },
    });
    commitResult.value = res;
    toast.success(
      "Impor berhasil",
      mode.value === "employees"
        ? `${res.importedCount} pegawai berhasil diimpor.`
        : `${res.importedCount} surat tugas (${res.participantLinksCreated} peserta) berhasil diimpor.`
    );
  } catch (err) {
    toast.error("Proses impor dibatalkan", extractErrorMessage(err));
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <AppLayout>
    <div class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-lg font-bold text-slate-900">Impor Data Excel</h2>
          <p class="text-xs text-slate-500">
            Mendukung template Excel standar maupun file Excel lama OPD melalui pemetaan kolom.
          </p>
        </div>

        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-lg border border-slate-300 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
          @click="downloadTemplate"
        >
          <Download class="h-4 w-4 text-brand-700" />
          Unduh Template {{ mode === "bpk_lampiran" ? "Lampiran 8a & 8b" : mode === "employees" ? "Pegawai" : "Surat Tugas" }}
        </button>
      </div>

      <!-- Step 1: Mode & File Selection -->
      <div class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm space-y-4">
        <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
          <div>
            <label class="mb-1.5 block text-xs font-semibold text-slate-700">Jenis Data Impor</label>
            <select
              v-model="mode"
              class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
              @change="resetStateForMode"
            >
              <option value="bpk_lampiran">Rekap Lampiran 8a &amp; 8b (BPK — 2 Sheet)</option>
              <option value="trips">Surat Tugas &amp; Peserta</option>
              <option value="employees">Master Pegawai</option>
            </select>
          </div>

          <div class="md:col-span-2">
            <label class="mb-1.5 block text-xs font-semibold text-slate-700">File Excel (.xlsx / .xls)</label>
            <div class="flex gap-2">
              <input
                :value="filePath"
                type="text"
                readonly
                placeholder="Belum ada file dipilih"
                class="flex-1 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 text-sm text-slate-700"
              />
              <button
                type="button"
                :disabled="busy"
                class="inline-flex items-center gap-2 rounded-lg bg-brand-700 px-4 py-2 text-sm font-semibold text-white hover:bg-brand-800 disabled:opacity-60"
                @click="pickExcelFile"
              >
                <Upload class="h-4 w-4" />
                Pilih File
              </button>
            </div>
          </div>
        </div>

        <div v-if="workbookInfo && mode !== 'bpk_lampiran'" class="flex flex-wrap items-center gap-3 border-t border-slate-100 pt-3">
          <label class="text-xs font-semibold text-slate-700">Pilih Sheet:</label>
          <select
            v-model="selectedSheet"
            class="rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-sm"
            @change="loadSheetPreview"
          >
            <option v-for="s in workbookInfo.sheetNames" :key="s" :value="s">{{ s }}</option>
          </select>
          <span v-if="sheetPreview" class="text-xs text-slate-500">
            Ditemukan {{ sheetPreview.totalRows }} baris data ({{ sheetPreview.headers.length }} kolom)
          </span>
        </div>

        <div v-if="workbookInfo && mode === 'bpk_lampiran'" class="flex flex-wrap items-center justify-between gap-3 border-t border-slate-100 pt-3 text-xs">
          <span class="text-slate-600">
            Sheet ditemukan: <strong>{{ workbookInfo.sheetNames.join(", ") }}</strong>. Sistem otomatis membaca <strong>LAMPIRAN 8a</strong> &amp; <strong>Lampiran 8b</strong> beserta rincian biaya, hotel, tiket, dan pegawai baru.
          </span>
          <button
            type="button"
            :disabled="busy"
            class="inline-flex items-center gap-2 rounded-lg bg-brand-700 px-4 py-2 text-xs font-semibold text-white hover:bg-brand-800 disabled:opacity-60"
            @click="runValidationPreview"
          >
            <FileSpreadsheet class="h-4 w-4" />
            Validasi Ulang Lampiran 8a &amp; 8b
          </button>
        </div>
      </div>

      <!-- Step 2: Column Mapping -->
      <div
        v-if="sheetPreview && mode !== 'bpk_lampiran'"
        class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm space-y-4"
      >
        <div class="flex items-center justify-between">
          <div>
            <h3 class="text-sm font-semibold text-slate-900">Pemetaan Kolom Excel</h3>
            <p class="text-xs text-slate-500">
              Cocokkan field sistem dengan nama kolom pada sheet Excel Anda.
            </p>
          </div>
          <button
            type="button"
            :disabled="busy"
            class="inline-flex items-center gap-2 rounded-lg bg-brand-700 px-4 py-2 text-xs font-semibold text-white hover:bg-brand-800 disabled:opacity-60"
            @click="runValidationPreview"
          >
            <FileSpreadsheet class="h-4 w-4" />
            Validasi & Preview Impor
          </button>
        </div>

        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
          <div
            v-for="field in activeFields"
            :key="field.key"
            class="rounded-lg border border-slate-200 bg-slate-50 p-3"
          >
            <label class="mb-1 block text-xs font-semibold text-slate-700">
              {{ field.label }}
              <span v-if="field.required" class="text-rose-600">*</span>
            </label>
            <select
              v-model="mapping[field.key]"
              class="w-full rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
            >
              <option :value="null">-- Abaikan / Tidak Dipetakan --</option>
              <option v-for="h in sheetPreview.headers" :key="h" :value="h">{{ h }}</option>
            </select>
          </div>
        </div>
      </div>

      <!-- Step 3: Validation Result & Ambiguous Resolution -->
      <div
        v-if="importPreview"
        class="rounded-xl border border-slate-200 bg-white p-5 shadow-sm space-y-4"
      >
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div class="flex flex-wrap items-center gap-4 text-xs">
            <span class="font-semibold text-slate-800">
              Total Baris: {{ importPreview.totalRows }}
            </span>
            <span class="inline-flex items-center gap-1 font-semibold text-emerald-700">
              <CheckCircle2 class="h-4 w-4" /> Valid: {{ importPreview.validCount }}
            </span>
            <span class="inline-flex items-center gap-1 font-semibold text-amber-700">
              <AlertTriangle class="h-4 w-4" /> Ambigu: {{ importPreview.ambiguousCount }}
            </span>
            <span class="inline-flex items-center gap-1 font-semibold text-rose-700">
              <XCircle class="h-4 w-4" /> Error: {{ importPreview.errorCount }}
            </span>
            <span v-if="mode === 'trips' || mode === 'bpk_lampiran'" class="rounded-full bg-brand-50 px-2.5 py-0.5 font-semibold text-brand-700">
              Terkelompok: {{ importPreview.groupedTripCount }} Surat Tugas unik
            </span>
          </div>

          <button
            type="button"
            :disabled="busy || importPreview.errorCount > 0 || importPreview.ambiguousCount > 0"
            class="rounded-lg bg-emerald-700 px-4 py-2 text-xs font-semibold text-white hover:bg-emerald-800 disabled:opacity-50"
            @click="runCommitImport"
          >
            {{ busy ? "Memproses..." : "Konfirmasi & Proses Impor" }}
          </button>
        </div>

        <!-- Ambiguous employee confirmation -->
        <div
          v-if="importPreview.ambiguousMatches.length > 0"
          class="rounded-lg border border-amber-300 bg-amber-50 p-4 space-y-3"
        >
          <p class="text-xs font-semibold text-amber-900">
            Konfirmasi Pegawai Ambigu (beberapa pegawai memiliki nama sama):
          </p>
          <div
            v-for="amb in importPreview.ambiguousMatches"
            :key="amb.rowNumber"
            class="flex flex-wrap items-center justify-between gap-3 rounded bg-white p-2.5 text-xs"
          >
            <span>
              Baris <strong>{{ amb.rowNumber }}</strong> — Nama:
              <strong>{{ amb.inputName }}</strong>
            </span>
            <select
              v-model.number="resolutions[String(amb.rowNumber)]"
              class="rounded border border-slate-300 px-2.5 py-1 text-xs"
              @change="runValidationPreview"
            >
              <option :value="undefined">-- Pilih Pegawai yang Dimaksud --</option>
              <option
                v-for="c in amb.candidates"
                :key="c.employeeId"
                :value="c.employeeId"
              >
                {{ c.name }} ({{ c.nip || "Tanpa NIP" }} · {{ c.departmentName || "-" }})
              </option>
            </select>
          </div>
        </div>

        <!-- Error Table -->
        <div
          v-if="importPreview.errors.length > 0"
          class="rounded-lg border border-rose-200 bg-rose-50 p-4"
        >
          <p class="mb-2 text-xs font-semibold text-rose-900">
            Daftar Kesalahan Validasi (perbaiki file Excel atau pemetaan kolom sebelum impor):
          </p>
          <div class="max-h-56 overflow-y-auto rounded bg-white">
            <table class="w-full text-left text-xs">
              <thead class="bg-rose-100 text-rose-900">
                <tr>
                  <th class="px-3 py-2 font-semibold">Baris Excel</th>
                  <th class="px-3 py-2 font-semibold">Kolom/Field</th>
                  <th class="px-3 py-2 font-semibold">Keterangan</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-rose-100">
                <tr v-for="(err, idx) in importPreview.errors" :key="idx">
                  <td class="px-3 py-1.5 font-semibold">{{ err.rowNumber }}</td>
                  <td class="px-3 py-1.5">{{ err.field }}</td>
                  <td class="px-3 py-1.5 text-rose-800">{{ err.message }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <!-- Preview items -->
        <div class="max-h-64 overflow-y-auto rounded-lg border border-slate-200">
          <table class="w-full text-left text-xs">
            <thead class="bg-slate-50 text-slate-500">
              <tr>
                <th class="px-3 py-2 font-semibold">Baris</th>
                <th class="px-3 py-2 font-semibold">Ringkasan Data</th>
                <th class="px-3 py-2 font-semibold">Status</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-for="item in importPreview.previewItems" :key="item.rowNumber">
                <td class="px-3 py-1.5 font-medium text-slate-500">{{ item.rowNumber }}</td>
                <td class="px-3 py-1.5 text-slate-800">{{ item.summary }}</td>
                <td class="px-3 py-1.5">
                  <span
                    class="rounded-full px-2 py-0.5 text-[11px] font-semibold"
                    :class="{
                      'bg-emerald-50 text-emerald-700': item.status === 'valid',
                      'bg-rose-50 text-rose-700': item.status === 'error',
                      'bg-amber-50 text-amber-700': item.status === 'ambiguous',
                    }"
                  >
                    {{ item.status === 'valid' ? 'Valid' : item.status === 'error' ? 'Error' : 'Ambigu' }}
                  </span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- Success Summary -->
      <div
        v-if="commitResult"
        class="flex items-center gap-4 rounded-xl border border-[#0E9B6B]/30 bg-[#0E9B6B]/10 p-5 text-sm text-emerald-950"
      >
        <img :src="maskotMerayakan" alt="Berhasil" class="h-16 w-16 shrink-0 object-contain" />
        <div>
          <p class="font-bold text-[#0E9B6B]">Impor Selesai dalam Transaksi Database!</p>
          <p class="mt-1 text-xs">
            Berhasil mengimpor <strong>{{ commitResult.importedCount }}</strong>
            {{ commitResult.mode === "employees" ? "data pegawai" : "surat tugas" }}
            <template v-if="commitResult.mode === 'trips'">
              dengan <strong>{{ commitResult.participantLinksCreated }}</strong> relasi peserta.
            </template>
          </p>
        </div>
      </div>
    </div>
  </AppLayout>
</template>
