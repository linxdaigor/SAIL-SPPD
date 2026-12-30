<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from "vue";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  FileUp,
  FileText,
  Eye,
  Download,
  Trash2,
  Search,
  Upload,
} from "lucide-vue-next";
import maskotMengarsipkan from "@/assets/brand/maskot-mengarsipkan.png";
import AppLayout from "@/layouts/AppLayout.vue";
import AppModal from "@/components/ui/AppModal.vue";
import { api, extractErrorMessage } from "@/services/api";
import { useToast } from "@/composables/useToast";
import { formatDateDDMMYYYY, formatDateTimeDDMMYYYY } from "@/utils/date";
import type { OfficialTrip, TripEvidenceItem } from "@/types";

const toast = useToast();

const MAX_BYTES = 10 * 1024 * 1024; // 10 MB

const loading = ref(false);
const uploading = ref(false);
const evidences = ref<TripEvidenceItem[]>([]);
const trips = ref<OfficialTrip[]>([]);

const filters = reactive({
  search: "",
  tripId: null as number | null,
});

const uploadForm = reactive({
  officialTripId: null as number | null,
  title: "",
  sourcePath: "",
  fileName: "",
  fileSizeBytes: 0,
  notes: "",
});

const showPreviewModal = ref(false);
const previewTitle = ref("");
const previewFileName = ref("");
const previewBlobUrl = ref<string | null>(null);
const loadingPreview = ref(false);

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function revokePreviewUrl() {
  if (previewBlobUrl.value) {
    URL.revokeObjectURL(previewBlobUrl.value);
    previewBlobUrl.value = null;
  }
}

async function loadData() {
  loading.value = true;
  try {
    const [evList, tripList] = await Promise.all([
      api.listEvidences({
        search: filters.search,
        tripId: filters.tripId,
      }),
      api.listTrips({ includeDeleted: false }),
    ]);
    evidences.value = evList;
    trips.value = tripList;
  } catch (err) {
    toast.error("Gagal memuat data evidence", extractErrorMessage(err));
  } finally {
    loading.value = false;
  }
}

async function pickPdfFile() {
  const selected = await open({
    title: "Pilih File Evidence PDF (Maksimal 10 MB)",
    multiple: false,
    filters: [{ name: "Dokumen PDF", extensions: ["pdf"] }],
  });
  if (!selected || typeof selected !== "string") return;

  try {
    const info = await api.inspectEvidencePdf(selected);
    uploadForm.sourcePath = selected;
    uploadForm.fileName = info.fileName;
    uploadForm.fileSizeBytes = info.fileSizeBytes;
    if (!uploadForm.title.trim()) {
      uploadForm.title = info.fileName.replace(/\.pdf$/i, "");
    }
  } catch (err) {
    uploadForm.sourcePath = "";
    uploadForm.fileName = "";
    uploadForm.fileSizeBytes = 0;
    toast.error("File PDF Tidak Valid", extractErrorMessage(err));
  }
}

async function handleUpload() {
  if (!uploadForm.sourcePath) {
    toast.warning("Validasi", "Pilih file PDF terlebih dahulu.");
    return;
  }
  if (uploadForm.fileSizeBytes > MAX_BYTES) {
    toast.error("Ukuran Terlalu Besar", "Ukuran file PDF maksimal 10 MB.");
    return;
  }

  uploading.value = true;
  try {
    await api.uploadEvidence({
      officialTripId: uploadForm.officialTripId,
      title: uploadForm.title.trim() || uploadForm.fileName.replace(/\.pdf$/i, ""),
      sourcePath: uploadForm.sourcePath,
      notes: uploadForm.notes.trim(),
    });
    toast.success("Evidence diunggah", "Bukti laporan PDF berhasil disimpan ke arsip aplikasi.");
    uploadForm.officialTripId = null;
    uploadForm.title = "";
    uploadForm.sourcePath = "";
    uploadForm.fileName = "";
    uploadForm.fileSizeBytes = 0;
    uploadForm.notes = "";
    await loadData();
  } catch (err) {
    toast.error("Gagal mengunggah PDF", extractErrorMessage(err));
  } finally {
    uploading.value = false;
  }
}

async function openPdfPreview(item: TripEvidenceItem) {
  loadingPreview.value = true;
  previewTitle.value = item.title;
  previewFileName.value = item.originalFileName;
  revokePreviewUrl();
  showPreviewModal.value = true;
  try {
    const payload = await api.getEvidencePdfData(item.id);
    const binStr = atob(payload.dataBase64);
    const bytes = new Uint8Array(binStr.length);
    for (let i = 0; i < binStr.length; i++) {
      bytes[i] = binStr.charCodeAt(i);
    }
    const blob = new Blob([bytes], { type: "application/pdf" });
    previewBlobUrl.value = URL.createObjectURL(blob);
  } catch (err) {
    showPreviewModal.value = false;
    toast.error("Gagal membuka PDF", extractErrorMessage(err));
  } finally {
    loadingPreview.value = false;
  }
}

function closePreviewModal() {
  showPreviewModal.value = false;
  revokePreviewUrl();
}

async function handleSaveCopy(item: TripEvidenceItem) {
  const dest = await save({
    title: "Simpan Salinan Bukti Laporan PDF",
    defaultPath: item.originalFileName || "evidence.pdf",
    filters: [{ name: "Dokumen PDF", extensions: ["pdf"] }],
  });
  if (!dest) return;
  try {
    await api.exportEvidenceCopy(item.id, dest);
    toast.success("Disimpan", `Salinan PDF disimpan ke ${dest}`);
  } catch (err) {
    toast.error("Gagal menyimpan salinan", extractErrorMessage(err));
  }
}

async function handleDelete(item: TripEvidenceItem) {
  if (!confirm(`Hapus bukti laporan PDF '${item.title}'?`)) return;
  try {
    await api.deleteEvidence(item.id);
    toast.success("Dihapus", `Bukti laporan '${item.title}' telah dihapus.`);
    await loadData();
  } catch (err) {
    toast.error("Gagal menghapus", extractErrorMessage(err));
  }
}

onBeforeUnmount(revokePreviewUrl);
onMounted(loadData);
</script>

<template>
  <AppLayout>
    <div class="space-y-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-lg font-bold text-slate-900">Upload Evidence Bukti Laporan Perjalanan Dinas</h2>
          <p class="text-xs text-slate-500">
            Unggah dan arsipkan bukti laporan perjalanan dinas dalam format <strong>PDF (maksimal 10 MB)</strong> secara offline.
          </p>
        </div>
      </div>

      <!-- Upload Card -->
      <div class="rounded-xl border border-[#C9A227]/35 bg-white p-5 shadow-sm space-y-4">
        <div class="flex items-center gap-2.5 border-b border-slate-100 pb-3">
          <FileUp class="h-4 w-4 text-[#7A0C1E]" />
          <h3 class="text-sm font-bold text-slate-900">Unggah Dokumen Evidence PDF Baru</h3>
        </div>

        <div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-4">
          <div class="lg:col-span-2">
            <label class="mb-1 block text-xs font-semibold text-slate-700">
              File Bukti Laporan (PDF, maks 10 MB) *
            </label>
            <div class="flex gap-2">
              <input
                :value="uploadForm.fileName ? `${uploadForm.fileName} (${formatSize(uploadForm.fileSizeBytes)})` : ''"
                type="text"
                readonly
                placeholder="Belum ada file PDF dipilih"
                class="flex-1 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 text-sm text-slate-700"
              />
              <button
                type="button"
                class="inline-flex items-center gap-1.5 rounded-lg bg-[#7A0C1E] px-4 py-2 text-xs font-semibold text-white hover:bg-[#B3122E]"
                @click="pickPdfFile"
              >
                <Upload class="h-4 w-4" />
                Pilih PDF
              </button>
            </div>
          </div>

          <div>
            <label class="mb-1 block text-xs font-semibold text-slate-700">
              Judul Bukti Laporan *
            </label>
            <input
              v-model="uploadForm.title"
              type="text"
              placeholder="Contoh: Laporan Hasil Perjadin Kemendagri"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            />
          </div>

          <div>
            <label class="mb-1 block text-xs font-semibold text-slate-700">
              Tautkan ke Surat Tugas (Opsional)
            </label>
            <select
              v-model="uploadForm.officialTripId"
              class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            >
              <option :value="null">-- Tanpa Tautan ST (Dokumen Umum) --</option>
              <option v-for="t in trips" :key="t.id" :value="t.id">
                {{ t.assignmentNumber }} — {{ t.destination }} ({{ formatDateDDMMYYYY(t.departureDate) }})
              </option>
            </select>
          </div>

          <div class="md:col-span-2 lg:col-span-3">
            <label class="mb-1 block text-xs font-semibold text-slate-700">Catatan / Keterangan</label>
            <input
              v-model="uploadForm.notes"
              type="text"
              placeholder="Keterangan singkat isi dokumen bukti laporan"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            />
          </div>

          <div class="flex items-end">
            <button
              type="button"
              :disabled="uploading || !uploadForm.sourcePath"
              class="inline-flex w-full items-center justify-center gap-2 rounded-lg bg-[#0E9B6B] px-4 py-2 text-sm font-semibold text-white hover:bg-[#0b7e57] disabled:opacity-50"
              @click="handleUpload"
            >
              <FileUp class="h-4 w-4" />
              {{ uploading ? "Mengunggah..." : "Simpan Evidence PDF" }}
            </button>
          </div>
        </div>
      </div>

      <!-- Filter Bar -->
      <div class="grid grid-cols-1 gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm md:grid-cols-3">
        <div class="relative md:col-span-2">
          <Search class="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-slate-400" />
          <input
            v-model="filters.search"
            type="text"
            placeholder="Cari judul dokumen, nama file, nomor ST, atau tujuan..."
            class="w-full rounded-lg border border-slate-300 py-2 pl-9 pr-3 text-sm focus:border-brand-700 focus:outline-none"
            @input="loadData"
          />
        </div>
        <select
          v-model="filters.tripId"
          class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
          @change="loadData"
        >
          <option :value="null">Semua Surat Tugas</option>
          <option v-for="t in trips" :key="t.id" :value="t.id">
            {{ t.assignmentNumber }} — {{ t.destination }}
          </option>
        </select>
      </div>

      <!-- Evidences Table -->
      <div class="overflow-x-auto rounded-xl border border-slate-200 bg-white shadow-sm">
        <table class="w-full text-left text-xs">
          <thead class="bg-slate-50 uppercase text-slate-500">
            <tr>
              <th class="px-4 py-3 font-semibold">Judul &amp; Nama File</th>
              <th class="px-4 py-3 font-semibold">Surat Tugas Terkait</th>
              <th class="px-4 py-3 font-semibold">Catatan</th>
              <th class="px-4 py-3 text-right font-semibold">Ukuran</th>
              <th class="px-4 py-3 font-semibold">Tanggal Unggah</th>
              <th class="px-4 py-3 text-right font-semibold">Aksi</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr v-if="loading && evidences.length === 0">
              <td colspan="6" class="px-4 py-8 text-center text-slate-400">Memuat arsip evidence...</td>
            </tr>
            <tr v-else-if="evidences.length === 0">
              <td colspan="6" class="px-4 py-8 text-center text-slate-400">
                <div class="flex flex-col items-center gap-2">
                  <img :src="maskotMengarsipkan" alt="Kosong" class="h-24 w-auto object-contain opacity-90" />
                  <span>Belum ada dokumen evidence PDF yang diunggah.</span>
                </div>
              </td>
            </tr>
            <tr v-for="ev in evidences" :key="ev.id" class="hover:bg-slate-50">
              <td class="px-4 py-3">
                <div class="flex items-start gap-2.5">
                  <FileText class="mt-0.5 h-4 w-4 shrink-0 text-[#7A0C1E]" />
                  <div>
                    <p class="font-semibold text-slate-900">{{ ev.title }}</p>
                    <p class="text-[11px] text-slate-500">{{ ev.originalFileName }}</p>
                  </div>
                </div>
              </td>
              <td class="px-4 py-3">
                <template v-if="ev.assignmentNumber">
                  <p class="font-semibold text-slate-800">{{ ev.assignmentNumber }}</p>
                  <p class="text-[11px] text-slate-500">
                    {{ ev.destination }} · {{ formatDateDDMMYYYY(ev.departureDate) }} s.d. {{ formatDateDDMMYYYY(ev.returnDate) }}
                  </p>
                </template>
                <span v-else class="text-slate-400">Dokumen Umum</span>
              </td>
              <td class="max-w-xs px-4 py-3 text-slate-600">{{ ev.notes || "-" }}</td>
              <td class="px-4 py-3 text-right font-medium text-slate-700 whitespace-nowrap">
                {{ formatSize(ev.fileSizeBytes) }}
              </td>
              <td class="px-4 py-3 text-slate-600 whitespace-nowrap">
                {{ formatDateTimeDDMMYYYY(ev.createdAt) }}
              </td>
              <td class="px-4 py-3 text-right whitespace-nowrap">
                <div class="inline-flex items-center gap-1">
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 text-[#7A0C1E] hover:bg-[#FFF6E0]"
                    title="Lihat Dokumen PDF"
                    @click="openPdfPreview(ev)"
                  >
                    <Eye class="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 text-[#0E9B6B] hover:bg-emerald-50"
                    title="Simpan Salinan PDF"
                    @click="handleSaveCopy(ev)"
                  >
                    <Download class="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 text-rose-600 hover:bg-rose-50"
                    title="Hapus Evidence"
                    @click="handleDelete(ev)"
                  >
                    <Trash2 class="h-4 w-4" />
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- PDF Preview Modal -->
    <AppModal
      :show="showPreviewModal"
      :title="`Pratinjau Evidence PDF: ${previewTitle}`"
      :subtitle="previewFileName"
      max-width="5xl"
      @close="closePreviewModal"
    >
      <div v-if="loadingPreview" class="py-16 text-center text-sm text-slate-500">
        Memuat dokumen PDF...
      </div>
      <div v-else-if="previewBlobUrl" class="h-[72vh] w-full overflow-hidden rounded-lg border border-slate-200">
        <iframe
          :src="previewBlobUrl"
          class="h-full w-full"
          title="Pratinjau Bukti PDF"
        />
      </div>
    </AppModal>
  </AppLayout>
</template>
