<script setup lang="ts">
import { onMounted, reactive, ref } from "vue";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  Building2,
  DatabaseBackup,
  Shield,
  History,
  Upload,
  Trash2,
  HardDriveDownload,
  RotateCcw,
  CheckCircle2,
  AlertTriangle,
} from "lucide-vue-next";
import appIcon from "@/assets/brand/app-icon.png";
import AppLayout from "@/layouts/AppLayout.vue";
import { api, extractErrorMessage } from "@/services/api";
import { useAuth } from "@/composables/useAuth";
import { useToast } from "@/composables/useToast";
import { formatDateTimeDDMMYYYY } from "@/utils/date";
import type {
  ActivityLogItem,
  AppPathsInfo,
  BackupInfo,
  BackupValidationResult,
} from "@/types";

const toast = useToast();
const { currentUser, opdSettings, refreshOpdSettings } = useAuth();

const activeTab = ref<"opd" | "backup" | "account" | "logs">("opd");

// OPD Form
const opdForm = reactive({
  opdName: "",
  opdShortName: "",
  address: "",
  city: "",
  phone: "",
  email: "",
  signerName: "",
  signerNip: "",
  signerTitle: "",
  lraLuarDaerah: 0,
  lraDalamDaerah: 0,
});
const savingOpd = ref(false);

// Account & Password
const profileForm = reactive({
  username: "",
  fullName: "",
});
const pwdForm = reactive({
  currentPassword: "",
  newPassword: "",
  confirmPassword: "",
});
const savingAccount = ref(false);

// Backup & Restore
const backups = ref<BackupInfo[]>([]);
const pathsInfo = ref<AppPathsInfo | null>(null);
const selectedRestorePath = ref("");
const validation = ref<BackupValidationResult | null>(null);
const busyBackup = ref(false);

// Activity Logs
const logs = ref<ActivityLogItem[]>([]);

function syncFormsFromState() {
  if (opdSettings.value) {
    opdForm.opdName = opdSettings.value.opdName;
    opdForm.opdShortName = opdSettings.value.opdShortName;
    opdForm.address = opdSettings.value.address;
    opdForm.city = opdSettings.value.city;
    opdForm.phone = opdSettings.value.phone;
    opdForm.email = opdSettings.value.email;
    opdForm.signerName = opdSettings.value.signerName;
    opdForm.signerNip = opdSettings.value.signerNip;
    opdForm.signerTitle = opdSettings.value.signerTitle;
    opdForm.lraLuarDaerah = opdSettings.value.lraLuarDaerah ?? 0;
    opdForm.lraDalamDaerah = opdSettings.value.lraDalamDaerah ?? 0;
  }
  if (currentUser.value) {
    profileForm.username = currentUser.value.username;
    profileForm.fullName = currentUser.value.fullName;
  }
}

async function loadAll() {
  try {
    await refreshOpdSettings();
    syncFormsFromState();
    const [bkList, pInfo, actLogs] = await Promise.all([
      api.listBackups(),
      api.getAppPathsInfo(),
      api.listActivityLogs(50),
    ]);
    backups.value = bkList;
    pathsInfo.value = pInfo;
    logs.value = actLogs;
  } catch (err) {
    toast.error("Gagal memuat pengaturan", extractErrorMessage(err));
  }
}

async function saveOpd() {
  if (!opdForm.opdName.trim()) {
    toast.warning("Validasi", "Nama OPD wajib diisi.");
    return;
  }
  savingOpd.value = true;
  try {
    await api.updateOpdSettings({ ...opdForm });
    await refreshOpdSettings();
    toast.success("Tersimpan", "Identitas OPD dan penandatangan diperbarui.");
  } catch (err) {
    toast.error("Gagal menyimpan OPD", extractErrorMessage(err));
  } finally {
    savingOpd.value = false;
  }
}

async function pickLogo() {
  const file = await open({
    title: "Pilih Logo OPD (PNG / JPG)",
    multiple: false,
    filters: [{ name: "Gambar", extensions: ["png", "jpg", "jpeg"] }],
  });
  if (!file || typeof file !== "string") return;
  try {
    await api.uploadOpdLogo(file);
    await refreshOpdSettings();
    toast.success("Logo diperbarui", "Logo OPD siap digunakan pada laporan PDF.");
  } catch (err) {
    toast.error("Gagal unggah logo", extractErrorMessage(err));
  }
}

async function removeLogo() {
  try {
    await api.removeOpdLogo();
    await refreshOpdSettings();
    toast.info("Logo dihapus", "Logo OPD telah dihapus.");
  } catch (err) {
    toast.error("Gagal menghapus logo", extractErrorMessage(err));
  }
}

async function saveProfile() {
  savingAccount.value = true;
  try {
    const updated = await api.updateProfile(profileForm.username, profileForm.fullName);
    if (currentUser.value) {
      currentUser.value.username = updated.username;
      currentUser.value.fullName = updated.fullName;
    }
    toast.success("Profil diperbarui", "Data operator berhasil disimpan.");
  } catch (err) {
    toast.error("Gagal menyimpan profil", extractErrorMessage(err));
  } finally {
    savingAccount.value = false;
  }
}

async function savePassword() {
  if (pwdForm.newPassword !== pwdForm.confirmPassword) {
    toast.warning("Validasi", "Konfirmasi password baru tidak cocok.");
    return;
  }
  savingAccount.value = true;
  try {
    await api.changePassword(pwdForm.currentPassword, pwdForm.newPassword);
    pwdForm.currentPassword = "";
    pwdForm.newPassword = "";
    pwdForm.confirmPassword = "";
    toast.success("Password diubah", "Password operator berhasil diperbarui.");
  } catch (err) {
    toast.error("Gagal mengubah password", extractErrorMessage(err));
  } finally {
    savingAccount.value = false;
  }
}

async function createQuickBackup() {
  busyBackup.value = true;
  try {
    const bk = await api.createBackup();
    toast.success("Backup berhasil", `Disimpan ke ${bk.filePath}`);
    await loadAll();
  } catch (err) {
    toast.error("Gagal membuat backup", extractErrorMessage(err));
  } finally {
    busyBackup.value = false;
  }
}

async function createCustomBackup() {
  const dest = await save({
    title: "Simpan File Backup SQLite",
    defaultPath: `sail_sppd_backup_${new Date().toISOString().slice(0, 10)}.sqlite`,
    filters: [{ name: "SQLite Backup", extensions: ["sqlite", "db"] }],
  });
  if (!dest) return;
  busyBackup.value = true;
  try {
    const bk = await api.createBackup(dest);
    toast.success("Backup eksternal berhasil", `Disimpan ke ${bk.filePath}`);
    await loadAll();
  } catch (err) {
    toast.error("Gagal membuat backup", extractErrorMessage(err));
  } finally {
    busyBackup.value = false;
  }
}

async function pickRestoreFile() {
  const file = await open({
    title: "Pilih File Backup SQLite untuk Restore",
    multiple: false,
    filters: [{ name: "SQLite Database", extensions: ["sqlite", "db", "bak"] }],
  });
  if (!file || typeof file !== "string") return;
  await validateFile(file);
}

async function validateFile(path: string) {
  selectedRestorePath.value = path;
  busyBackup.value = true;
  try {
    validation.value = await api.validateBackup(path);
  } catch (err) {
    validation.value = null;
    toast.error("Validasi backup gagal", extractErrorMessage(err));
  } finally {
    busyBackup.value = false;
  }
}

async function executeRestore() {
  if (!selectedRestorePath.value || !validation.value?.valid) return;
  if (
    !confirm(
      "PERINGATAN: Seluruh data saat ini akan digantikan dengan data dari file backup terpilih. Sistem akan membuat backup pengaman sebelum restore. Lanjutkan?"
    )
  ) {
    return;
  }
  busyBackup.value = true;
  try {
    const res = await api.restoreBackup(selectedRestorePath.value);
    toast.success(
      "Restore berhasil",
      `Database dipulihkan (${res.employeeCount} pegawai, ${res.tripCount} surat tugas). Backup pengaman: ${res.safetyBackupPath}`
    );
    validation.value = null;
    selectedRestorePath.value = "";
    await loadAll();
  } catch (err) {
    toast.error("Restore gagal", extractErrorMessage(err));
  } finally {
    busyBackup.value = false;
  }
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

onMounted(loadAll);
</script>

<template>
  <AppLayout>
    <div class="space-y-5">
      <!-- Tabs -->
      <div class="flex flex-wrap gap-2 border-b border-slate-200 pb-3">
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-semibold"
          :class="
            activeTab === 'opd'
              ? 'bg-brand-700 text-white'
              : 'bg-white text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50'
          "
          @click="activeTab = 'opd'"
        >
          <Building2 class="h-4 w-4" />
          Identitas OPD & Penandatangan
        </button>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-semibold"
          :class="
            activeTab === 'backup'
              ? 'bg-brand-700 text-white'
              : 'bg-white text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50'
          "
          @click="activeTab = 'backup'"
        >
          <DatabaseBackup class="h-4 w-4" />
          Backup & Restore Database
        </button>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-semibold"
          :class="
            activeTab === 'account'
              ? 'bg-brand-700 text-white'
              : 'bg-white text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50'
          "
          @click="activeTab = 'account'"
        >
          <Shield class="h-4 w-4" />
          Akun Operator
        </button>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-semibold"
          :class="
            activeTab === 'logs'
              ? 'bg-brand-700 text-white'
              : 'bg-white text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50'
          "
          @click="activeTab = 'logs'; loadAll()"
        >
          <History class="h-4 w-4" />
          Log Aktivitas
        </button>
      </div>

      <!-- Tab 1: OPD Settings -->
      <div
        v-if="activeTab === 'opd'"
        class="grid grid-cols-1 gap-6 lg:grid-cols-3"
      >
        <div class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm lg:col-span-2 space-y-4">
          <h3 class="text-sm font-bold text-slate-900">Identitas OPD & Pejabat Penandatangan</h3>
          <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <div class="sm:col-span-2">
              <label class="mb-1 block text-xs font-semibold text-slate-700">Nama OPD *</label>
              <input
                v-model="opdForm.opdName"
                type="text"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">Singkatan OPD</label>
              <input
                v-model="opdForm.opdShortName"
                type="text"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">Kota/Tempat TTD</label>
              <input
                v-model="opdForm.city"
                type="text"
                placeholder="Untuk tempat penandatanganan PDF"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
            <div class="sm:col-span-2">
              <label class="mb-1 block text-xs font-semibold text-slate-700">Alamat</label>
              <input
                v-model="opdForm.address"
                type="text"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">Telepon</label>
              <input
                v-model="opdForm.phone"
                type="text"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">Email</label>
              <input
                v-model="opdForm.email"
                type="email"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>

            <div class="sm:col-span-2 border-t border-slate-100 pt-3">
              <p class="text-xs font-bold uppercase tracking-wide text-slate-500">
                Pejabat Penandatangan Laporan PDF
              </p>
            </div>
            <div class="sm:col-span-2">
              <label class="mb-1 block text-xs font-semibold text-slate-700">Jabatan Penandatangan</label>
              <input
                v-model="opdForm.signerTitle"
                type="text"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">Nama Pejabat</label>
              <input
                v-model="opdForm.signerName"
                type="text"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">NIP Pejabat</label>
              <input
                v-model="opdForm.signerNip"
                type="text"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>

            <div class="sm:col-span-2 border-t border-slate-100 pt-3">
              <p class="text-xs font-bold uppercase tracking-wide text-slate-500">
                Realisasi LRA (Pembanding Lampiran 8a &amp; 8b)
              </p>
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">
                Realisasi Perjadin Luar Daerah sesuai LRA (Rp)
              </label>
              <input
                v-model.number="opdForm.lraLuarDaerah"
                type="number"
                min="0"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">
                Realisasi Perjadin Dalam Daerah sesuai LRA (Rp)
              </label>
              <input
                v-model.number="opdForm.lraDalamDaerah"
                type="number"
                min="0"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
          </div>

          <div class="flex justify-end pt-2">
            <button
              type="button"
              :disabled="savingOpd"
              class="rounded-lg bg-brand-700 px-5 py-2 text-sm font-semibold text-white hover:bg-brand-800 disabled:opacity-60"
              @click="saveOpd"
            >
              {{ savingOpd ? "Menyimpan..." : "Simpan Pengaturan OPD" }}
            </button>
          </div>
        </div>

        <div class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm space-y-4">
          <h3 class="text-sm font-bold text-slate-900">Logo OPD</h3>
          <p class="text-xs text-slate-500">
            Logo akan ditampilkan pada sidebar aplikasi dan kop laporan PDF.
          </p>
          <div class="flex h-40 items-center justify-center rounded-xl border-2 border-dashed border-[#C9A227]/40 bg-[#FFF6E0]/50 p-4">
            <img
              :src="opdSettings?.logoDataUrl || appIcon"
              alt="Logo OPD"
              class="max-h-32 object-contain"
            />
          </div>
          <p v-if="!opdSettings?.logoDataUrl" class="text-[11px] text-slate-500 text-center">
            Menggunakan ikon default SAIL-SPPD. Unggah logo OPD resmi untuk kop laporan PDF.
          </p>
          <div class="flex gap-2">
            <button
              type="button"
              class="inline-flex flex-1 items-center justify-center gap-1.5 rounded-lg bg-brand-700 px-3 py-2 text-xs font-semibold text-white hover:bg-brand-800"
              @click="pickLogo"
            >
              <Upload class="h-4 w-4" />
              Unggah Logo
            </button>
            <button
              v-if="opdSettings?.logoPath"
              type="button"
              class="inline-flex items-center justify-center rounded-lg border border-rose-200 px-3 py-2 text-xs font-semibold text-rose-700 hover:bg-rose-50"
              @click="removeLogo"
            >
              <Trash2 class="h-4 w-4" />
            </button>
          </div>
        </div>
      </div>

      <!-- Tab 2: Backup & Restore -->
      <div v-if="activeTab === 'backup'" class="space-y-6">
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
          <div class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm space-y-4">
            <h3 class="text-sm font-bold text-slate-900">Buat Backup Database</h3>
            <p class="text-xs text-slate-500">
              Backup menggunakan mekanisme SQLite Online Backup sehingga aman dijalankan saat aplikasi sedang beroperasi.
            </p>
            <div v-if="pathsInfo" class="rounded-lg bg-slate-50 p-3 text-[11px] text-slate-600 space-y-1">
              <p><strong>Database Aktif:</strong> {{ pathsInfo.dbPath }}</p>
              <p><strong>Folder Backup:</strong> {{ pathsInfo.backupsDir }}</p>
            </div>
            <div class="flex flex-wrap gap-2">
              <button
                type="button"
                :disabled="busyBackup"
                class="inline-flex items-center gap-2 rounded-lg bg-brand-700 px-4 py-2 text-xs font-semibold text-white hover:bg-brand-800 disabled:opacity-60"
                @click="createQuickBackup"
              >
                <HardDriveDownload class="h-4 w-4" />
                Backup Cepat ke Folder Aplikasi
              </button>
              <button
                type="button"
                :disabled="busyBackup"
                class="inline-flex items-center gap-2 rounded-lg border border-slate-300 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50 disabled:opacity-60"
                @click="createCustomBackup"
              >
                Simpan ke Folder Eksternal...
              </button>
            </div>
          </div>

          <div class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm space-y-4">
            <h3 class="text-sm font-bold text-slate-900">Restore Database dari File Backup</h3>
            <p class="text-xs text-slate-500">
              File backup akan divalidasi terlebih dahulu. Sistem otomatis membuat backup pengaman sebelum menimpa database aktif.
            </p>
            <div class="flex gap-2">
              <input
                :value="selectedRestorePath"
                type="text"
                readonly
                placeholder="Pilih file .sqlite / .db untuk divalidasi"
                class="flex-1 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 text-xs"
              />
              <button
                type="button"
                class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
                @click="pickRestoreFile"
              >
                Pilih File...
              </button>
            </div>

            <div
              v-if="validation"
              class="rounded-lg border p-3 text-xs"
              :class="
                validation.valid
                  ? 'border-emerald-200 bg-emerald-50 text-emerald-900'
                  : 'border-rose-200 bg-rose-50 text-rose-900'
              "
            >
              <div class="flex items-center gap-2 font-semibold">
                <CheckCircle2 v-if="validation.valid" class="h-4 w-4 text-emerald-600" />
                <AlertTriangle v-else class="h-4 w-4 text-rose-600" />
                {{ validation.message }}
              </div>
              <p v-if="validation.valid" class="mt-1 text-[11px]">
                Isi backup: {{ validation.departmentCount }} bidang ·
                {{ validation.employeeCount }} pegawai ·
                {{ validation.tripCount }} surat tugas aktif ({{ formatBytes(validation.sizeBytes) }}).
              </p>
              <button
                v-if="validation.valid"
                type="button"
                :disabled="busyBackup"
                class="mt-3 inline-flex items-center gap-1.5 rounded-lg bg-rose-700 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-rose-800"
                @click="executeRestore"
              >
                <RotateCcw class="h-3.5 w-3.5" />
                Restore Sekarang (Timpa Data Aktif)
              </button>
            </div>
          </div>
        </div>

        <!-- Existing local backups list -->
        <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
          <div class="border-b border-slate-200 px-5 py-3.5">
            <h3 class="text-sm font-semibold text-slate-900">Riwayat File Backup di Folder Aplikasi</h3>
          </div>
          <table class="w-full text-left text-xs">
            <thead class="bg-slate-50 text-slate-500">
              <tr>
                <th class="px-4 py-2.5 font-semibold">Nama File</th>
                <th class="px-4 py-2.5 font-semibold">Waktu</th>
                <th class="px-4 py-2.5 text-right font-semibold">Ukuran</th>
                <th class="px-4 py-2.5 text-right font-semibold">Aksi</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-if="backups.length === 0">
                <td colspan="4" class="px-4 py-6 text-center text-slate-400">
                  Belum ada file backup lokal.
                </td>
              </tr>
              <tr v-for="b in backups" :key="b.filePath">
                <td class="px-4 py-2.5 font-semibold text-slate-800">{{ b.fileName }}</td>
                <td class="px-4 py-2.5 text-slate-600">{{ formatDateTimeDDMMYYYY(b.createdAt) }}</td>
                <td class="px-4 py-2.5 text-right text-slate-600">{{ formatBytes(b.sizeBytes) }}</td>
                <td class="px-4 py-2.5 text-right">
                  <button
                    type="button"
                    class="rounded border border-slate-300 px-2.5 py-1 font-semibold text-slate-700 hover:bg-slate-50"
                    @click="validateFile(b.filePath)"
                  >
                    Validasi & Pilih Restore
                  </button>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- Tab 3: Account -->
      <div
        v-if="activeTab === 'account'"
        class="grid grid-cols-1 gap-6 lg:grid-cols-2"
      >
        <div class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm space-y-4">
          <h3 class="text-sm font-bold text-slate-900">Profil Operator</h3>
          <div>
            <label class="mb-1 block text-xs font-semibold text-slate-700">Username</label>
            <input
              v-model="profileForm.username"
              type="text"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
          <div>
            <label class="mb-1 block text-xs font-semibold text-slate-700">Nama Lengkap</label>
            <input
              v-model="profileForm.fullName"
              type="text"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
          <button
            type="button"
            :disabled="savingAccount"
            class="rounded-lg bg-brand-700 px-4 py-2 text-xs font-semibold text-white hover:bg-brand-800"
            @click="saveProfile"
          >
            Simpan Profil
          </button>
        </div>

        <div class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm space-y-4">
          <h3 class="text-sm font-bold text-slate-900">Ubah Password</h3>
          <div>
            <label class="mb-1 block text-xs font-semibold text-slate-700">Password Saat Ini</label>
            <input
              v-model="pwdForm.currentPassword"
              type="password"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
          <div>
            <label class="mb-1 block text-xs font-semibold text-slate-700">Password Baru</label>
            <input
              v-model="pwdForm.newPassword"
              type="password"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
          <div>
            <label class="mb-1 block text-xs font-semibold text-slate-700">Konfirmasi Password Baru</label>
            <input
              v-model="pwdForm.confirmPassword"
              type="password"
              class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
          <button
            type="button"
            :disabled="savingAccount"
            class="rounded-lg bg-brand-700 px-4 py-2 text-xs font-semibold text-white hover:bg-brand-800"
            @click="savePassword"
          >
            Perbarui Password
          </button>
        </div>
      </div>

      <!-- Tab 4: Activity Logs -->
      <div
        v-if="activeTab === 'logs'"
        class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm"
      >
        <div class="border-b border-slate-200 px-5 py-3.5">
          <h3 class="text-sm font-semibold text-slate-900">Log Aktivitas Operator (50 Terakhir)</h3>
        </div>
        <div class="overflow-x-auto">
          <table class="w-full text-left text-xs">
            <thead class="bg-slate-50 text-slate-500">
              <tr>
                <th class="px-4 py-2.5 font-semibold">Waktu</th>
                <th class="px-4 py-2.5 font-semibold">Operator</th>
                <th class="px-4 py-2.5 font-semibold">Aksi</th>
                <th class="px-4 py-2.5 font-semibold">Keterangan</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-if="logs.length === 0">
                <td colspan="4" class="px-4 py-6 text-center text-slate-400">
                  Belum ada catatan aktivitas.
                </td>
              </tr>
              <tr v-for="l in logs" :key="l.id">
                <td class="px-4 py-2.5 whitespace-nowrap text-slate-500">{{ formatDateTimeDDMMYYYY(l.createdAt) }}</td>
                <td class="px-4 py-2.5 font-medium text-slate-800">{{ l.username || "-" }}</td>
                <td class="px-4 py-2.5 font-mono text-[11px] text-brand-700">{{ l.action }}</td>
                <td class="px-4 py-2.5 text-slate-700">{{ l.description }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </AppLayout>
</template>
