<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { Plus, Search, Pencil, Power, History } from "lucide-vue-next";
import maskotMemeriksa from "@/assets/brand/maskot-memeriksa.png";
import AppLayout from "@/layouts/AppLayout.vue";
import AppModal from "@/components/ui/AppModal.vue";
import StatusBadge from "@/components/ui/StatusBadge.vue";
import { api, extractErrorMessage } from "@/services/api";
import { useToast } from "@/composables/useToast";
import { formatDateDDMMYYYY } from "@/utils/date";
import type { Department, Employee, EmployeeTripHistoryItem } from "@/types";

const toast = useToast();

const loading = ref(false);
const employees = ref<Employee[]>([]);
const departments = ref<Department[]>([]);

const search = ref("");
const filterDeptId = ref<number | null>(null);
const activeOnly = ref(false);

const showModal = ref(false);
const saving = ref(false);
const editingId = ref<number | null>(null);
const form = reactive({
  nip: "",
  name: "",
  nameNoTitle: "",
  position: "",
  rank: "",
  grade: "",
  departmentId: null as number | null,
  isActive: true,
});

const showHistoryModal = ref(false);
const historyEmployee = ref<Employee | null>(null);
const historyLoading = ref(false);
const historyItems = ref<EmployeeTripHistoryItem[]>([]);

const historySummary = computed(() => {
  const dd = historyItems.value.filter((i) => i.tripType === "dalam_daerah").length;
  const ld = historyItems.value.filter((i) => i.tripType === "luar_daerah").length;
  return { total: historyItems.value.length, dd, ld };
});

async function loadData() {
  loading.value = true;
  try {
    const [emps, depts] = await Promise.all([
      api.listEmployees({
        search: search.value,
        departmentId: filterDeptId.value,
        activeOnly: activeOnly.value,
      }),
      api.listDepartments({ activeOnly: false }),
    ]);
    employees.value = emps;
    departments.value = depts;
  } catch (err) {
    toast.error("Gagal memuat pegawai", extractErrorMessage(err));
  } finally {
    loading.value = false;
  }
}

function stripTitles(fullName: string): string {
  // Strip common academic/honorific prefixes & comma-separated suffixes
  let s = fullName.split(",")[0].trim();
  s = s.replace(/^(H\.|Hj\.|Dr\.|Drs\.|Dra\.|Ir\.|Prof\.)\s+/gi, "").trim();
  return s.toUpperCase();
}

function openCreate() {
  editingId.value = null;
  form.nip = "";
  form.name = "";
  form.nameNoTitle = "";
  form.position = "";
  form.rank = "";
  form.grade = "";
  form.departmentId = null;
  form.isActive = true;
  showModal.value = true;
}

function openEdit(emp: Employee) {
  editingId.value = emp.id;
  form.nip = emp.nip ?? "";
  form.name = emp.name;
  form.nameNoTitle = emp.nameNoTitle || stripTitles(emp.name);
  form.position = emp.position;
  form.rank = emp.rank;
  form.grade = emp.grade;
  form.departmentId = emp.departmentId;
  form.isActive = emp.isActive;
  showModal.value = true;
}

async function handleSave() {
  if (!form.name.trim()) {
    toast.warning("Validasi", "Nama pegawai wajib diisi.");
    return;
  }
  saving.value = true;
  try {
    const payload = {
      nip: form.nip.trim() || null,
      name: form.name.trim(),
      nameNoTitle: form.nameNoTitle.trim() || stripTitles(form.name),
      position: form.position.trim(),
      rank: form.rank.trim(),
      grade: form.grade.trim(),
      departmentId: form.departmentId,
      isActive: form.isActive,
    };
    if (editingId.value === null) {
      await api.createEmployee(payload);
      toast.success("Berhasil", "Pegawai baru berhasil ditambahkan.");
    } else {
      await api.updateEmployee(editingId.value, payload);
      toast.success("Berhasil", "Data pegawai berhasil diperbarui.");
    }
    showModal.value = false;
    await loadData();
  } catch (err) {
    toast.error("Gagal menyimpan pegawai", extractErrorMessage(err));
  } finally {
    saving.value = false;
  }
}

async function handleToggle(emp: Employee) {
  try {
    await api.toggleEmployeeStatus(emp.id, !emp.isActive);
    toast.success(
      "Status diperbarui",
      `Pegawai '${emp.name}' kini ${!emp.isActive ? "Aktif" : "Nonaktif"}.`
    );
    await loadData();
  } catch (err) {
    toast.error("Gagal mengubah status", extractErrorMessage(err));
  }
}

async function openHistory(emp: Employee) {
  historyEmployee.value = emp;
  showHistoryModal.value = true;
  historyLoading.value = true;
  try {
    historyItems.value = await api.getEmployeeTripHistory(emp.id);
  } catch (err) {
    toast.error("Gagal memuat riwayat", extractErrorMessage(err));
  } finally {
    historyLoading.value = false;
  }
}

onMounted(loadData);
</script>

<template>
  <AppLayout>
    <div class="space-y-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-lg font-bold text-slate-900">Master Data Pegawai</h2>
          <p class="text-xs text-slate-500">
            Menampilkan rekap perjalanan Dinas Dalam Daerah, Dinas Luar Daerah, dan total surat tugas per pegawai.
          </p>
        </div>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-lg bg-brand-700 px-4 py-2 text-sm font-semibold text-white shadow-sm hover:bg-brand-600"
          @click="openCreate"
        >
          <Plus class="h-4 w-4" />
          Tambah Pegawai
        </button>
      </div>

      <!-- Filters -->
      <div class="flex flex-wrap items-center gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm">
        <div class="relative flex-1 min-w-[220px]">
          <Search class="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-slate-400" />
          <input
            v-model="search"
            type="text"
            placeholder="Cari nama, NIP, atau jabatan..."
            class="w-full rounded-lg border border-slate-300 py-2 pl-9 pr-3 text-sm focus:border-brand-700 focus:outline-none"
            @input="loadData"
          />
        </div>
        <select
          v-model="filterDeptId"
          class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-700 focus:border-brand-700 focus:outline-none"
          @change="loadData"
        >
          <option :value="null">Semua Bidang</option>
          <option v-for="d in departments" :key="d.id" :value="d.id">{{ d.name }}</option>
        </select>
        <label class="inline-flex items-center gap-2 text-sm text-slate-700">
          <input
            v-model="activeOnly"
            type="checkbox"
            class="h-4 w-4 rounded border-slate-300 text-brand-700"
            @change="loadData"
          />
          Hanya pegawai aktif
        </label>
      </div>

      <!-- Table -->
      <div class="overflow-x-auto rounded-xl border border-slate-200 bg-white shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-slate-50 text-xs uppercase text-slate-500">
            <tr>
              <th class="px-4 py-3 font-semibold">Nama & NIP</th>
              <th class="px-4 py-3 font-semibold">Jabatan</th>
              <th class="px-4 py-3 font-semibold">Pangkat / Gol</th>
              <th class="px-4 py-3 font-semibold">Bidang</th>
              <th class="px-4 py-3 text-right font-semibold">Dalam Daerah</th>
              <th class="px-4 py-3 text-right font-semibold">Luar Daerah</th>
              <th class="px-4 py-3 text-right font-semibold">Total ST</th>
              <th class="px-4 py-3 font-semibold">Status</th>
              <th class="px-4 py-3 text-right font-semibold">Aksi</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr v-if="loading && employees.length === 0">
              <td colspan="9" class="px-4 py-8 text-center text-slate-400">Memuat data...</td>
            </tr>
            <tr v-else-if="employees.length === 0">
              <td colspan="9" class="px-4 py-8 text-center text-slate-400">
                <div class="flex flex-col items-center gap-2">
                  <img :src="maskotMemeriksa" alt="Kosong" class="h-24 w-auto object-contain opacity-90" />
                  <span>Belum ada data pegawai.</span>
                </div>
              </td>
            </tr>
            <tr v-for="emp in employees" :key="emp.id" class="hover:bg-slate-50">
              <td class="px-4 py-3">
                <p class="font-semibold text-slate-900">{{ emp.name }}</p>
                <p class="text-xs text-slate-500">{{ emp.nip || "Tanpa NIP" }}</p>
              </td>
              <td class="px-4 py-3 text-slate-700">{{ emp.position || "-" }}</td>
              <td class="px-4 py-3 text-slate-600">
                {{ [emp.rank, emp.grade].filter(Boolean).join(" / ") || "-" }}
              </td>
              <td class="px-4 py-3 text-slate-600">{{ emp.departmentName || "-" }}</td>
              <td class="px-4 py-3 text-right font-semibold text-[#0E9B6B]">
                {{ emp.dalamDaerahCount }} kali
              </td>
              <td class="px-4 py-3 text-right font-semibold text-[#B3122E]">
                {{ emp.luarDaerahCount }} kali
              </td>
              <td class="px-4 py-3 text-right font-bold text-[#7A0C1E]">
                {{ emp.tripCount }} kali
              </td>
              <td class="px-4 py-3">
                <StatusBadge :variant="emp.isActive ? 'active' : 'inactive'" />
              </td>
              <td class="px-4 py-3 text-right">
                <div class="inline-flex items-center gap-1.5">
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 text-brand-700 hover:bg-brand-50"
                    title="Riwayat Perjalanan"
                    @click="openHistory(emp)"
                  >
                    <History class="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 text-slate-600 hover:bg-slate-100"
                    title="Ubah Pegawai"
                    @click="openEdit(emp)"
                  >
                    <Pencil class="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 hover:bg-slate-100"
                    :class="emp.isActive ? 'text-amber-600' : 'text-[#0E9B6B]'"
                    :title="emp.isActive ? 'Nonaktifkan' : 'Aktifkan'"
                    @click="handleToggle(emp)"
                  >
                    <Power class="h-4 w-4" />
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- Form Modal -->
    <AppModal
      :show="showModal"
      :title="editingId === null ? 'Tambah Pegawai Baru' : 'Ubah Data Pegawai'"
      max-width="xl"
      @close="showModal = false"
    >
      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <div class="sm:col-span-2">
          <label class="mb-1 block text-xs font-semibold text-slate-700">Nama Lengkap (Dengan Gelar) *</label>
          <input
            v-model="form.name"
            type="text"
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            placeholder="Contoh: H. Djasman, S.Sos"
          />
        </div>
        <div class="sm:col-span-2">
          <div class="mb-1 flex items-center justify-between">
            <label class="block text-xs font-semibold text-slate-700">
              Nama Lengkap Tanpa Gelar (Untuk Lampiran 8a/8b)
            </label>
            <button
              type="button"
              class="text-[11px] font-semibold text-[#7A0C1E] hover:underline"
              @click="form.nameNoTitle = stripTitles(form.name)"
            >
              Isi Otomatis Tanpa Gelar
            </button>
          </div>
          <input
            v-model="form.nameNoTitle"
            type="text"
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            placeholder="Contoh: DJASMAN"
          />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">NIP (Opsional)</label>
          <input
            v-model="form.nip"
            type="text"
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            placeholder="18 digit NIP jika ada"
          />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Bidang</label>
          <select
            v-model="form.departmentId"
            class="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
          >
            <option :value="null">-- Pilih Bidang --</option>
            <option v-for="d in departments" :key="d.id" :value="d.id">
              {{ d.name }}{{ d.isActive ? "" : " (Nonaktif)" }}
            </option>
          </select>
        </div>
        <div class="sm:col-span-2">
          <label class="mb-1 block text-xs font-semibold text-slate-700">Jabatan</label>
          <input
            v-model="form.position"
            type="text"
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            placeholder="Contoh: Analis Keuangan Pusat dan Daerah"
          />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Pangkat</label>
          <input
            v-model="form.rank"
            type="text"
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            placeholder="Contoh: Penata"
          />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Golongan</label>
          <input
            v-model="form.grade"
            type="text"
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
            placeholder="Contoh: III/c"
          />
        </div>
        <div class="sm:col-span-2">
          <label class="inline-flex items-center gap-2 text-sm text-slate-700">
            <input v-model="form.isActive" type="checkbox" class="h-4 w-4 rounded border-slate-300" />
            Pegawai berstatus Aktif
          </label>
        </div>
      </div>
      <template #footer>
        <button
          type="button"
          class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
          @click="showModal = false"
        >
          Batal
        </button>
        <button
          type="button"
          :disabled="saving"
          class="rounded-lg bg-brand-700 px-4 py-2 text-sm font-semibold text-white hover:bg-brand-600 disabled:opacity-60"
          @click="handleSave"
        >
          {{ saving ? "Menyimpan..." : "Simpan" }}
        </button>
      </template>
    </AppModal>

    <!-- Employee Trip History Modal -->
    <AppModal
      :show="showHistoryModal"
      :title="`Riwayat Perjalanan: ${historyEmployee?.name ?? ''}`"
      :subtitle="`Total ${historySummary.total} surat tugas · Dalam Daerah: ${historySummary.dd} kali · Luar Daerah: ${historySummary.ld} kali`"
      max-width="4xl"
      @close="showHistoryModal = false"
    >
      <div v-if="historyLoading" class="py-8 text-center text-sm text-slate-500">
        Memuat riwayat perjalanan...
      </div>
      <div v-else-if="historyItems.length === 0" class="flex flex-col items-center gap-2 py-8 text-center text-sm text-slate-400">
        <img :src="maskotMemeriksa" alt="Belum ada data" class="h-24 w-auto object-contain" />
        <span>Pegawai ini belum mengikuti surat tugas aktif mana pun.</span>
      </div>
      <div v-else class="space-y-4">
        <div class="grid grid-cols-3 gap-3 text-center text-xs">
          <div class="rounded-lg border border-slate-200 bg-slate-50 p-2.5">
            <p class="text-slate-500">Total Perjalanan Dinas</p>
            <p class="mt-0.5 text-lg font-bold text-[#7A0C1E]">{{ historySummary.total }} kali</p>
          </div>
          <div class="rounded-lg border border-[#0E9B6B]/25 bg-[#0E9B6B]/5 p-2.5">
            <p class="text-slate-500">Dinas Dalam Daerah</p>
            <p class="mt-0.5 text-lg font-bold text-[#0E9B6B]">{{ historySummary.dd }} kali</p>
          </div>
          <div class="rounded-lg border border-[#7A0C1E]/25 bg-[#7A0C1E]/5 p-2.5">
            <p class="text-slate-500">Dinas Luar Daerah</p>
            <p class="mt-0.5 text-lg font-bold text-[#B3122E]">{{ historySummary.ld }} kali</p>
          </div>
        </div>

        <div class="overflow-x-auto">
          <table class="w-full text-left text-xs">
            <thead class="bg-slate-50 text-slate-500">
              <tr>
                <th class="px-3 py-2 font-semibold">No. Surat Tugas</th>
                <th class="px-3 py-2 font-semibold">Jenis</th>
                <th class="px-3 py-2 font-semibold">Tujuan</th>
                <th class="px-3 py-2 font-semibold">Keperluan</th>
                <th class="px-3 py-2 font-semibold">Tanggal</th>
                <th class="px-3 py-2 text-right font-semibold">Hari</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr v-for="item in historyItems" :key="item.tripId">
                <td class="px-3 py-2 font-semibold text-slate-900">{{ item.assignmentNumber }}</td>
                <td class="px-3 py-2">
                  <StatusBadge :variant="item.tripType" />
                </td>
                <td class="px-3 py-2 text-slate-700">{{ item.destination }}</td>
                <td class="px-3 py-2 text-slate-600">{{ item.purpose }}</td>
                <td class="px-3 py-2 text-slate-600">
                  {{ formatDateDDMMYYYY(item.departureDate) }} s.d. {{ formatDateDDMMYYYY(item.returnDate) }}
                </td>
                <td class="px-3 py-2 text-right font-semibold text-slate-800">
                  {{ item.durationDays }} hari
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </AppModal>
  </AppLayout>
</template>
