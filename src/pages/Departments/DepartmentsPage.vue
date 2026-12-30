<script setup lang="ts">
import { onMounted, reactive, ref } from "vue";
import { Plus, Search, Pencil, Power } from "lucide-vue-next";
import AppLayout from "@/layouts/AppLayout.vue";
import AppModal from "@/components/ui/AppModal.vue";
import StatusBadge from "@/components/ui/StatusBadge.vue";
import { api, extractErrorMessage } from "@/services/api";
import { useToast } from "@/composables/useToast";
import type { Department } from "@/types";

const toast = useToast();

const loading = ref(false);
const departments = ref<Department[]>([]);
const search = ref("");
const activeOnly = ref(false);

const showModal = ref(false);
const saving = ref(false);
const editingId = ref<number | null>(null);
const form = reactive({
  name: "",
  description: "",
  isActive: true,
});

async function loadData() {
  loading.value = true;
  try {
    departments.value = await api.listDepartments({
      search: search.value,
      activeOnly: activeOnly.value,
    });
  } catch (err) {
    toast.error("Gagal memuat bidang", extractErrorMessage(err));
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editingId.value = null;
  form.name = "";
  form.description = "";
  form.isActive = true;
  showModal.value = true;
}

function openEdit(dept: Department) {
  editingId.value = dept.id;
  form.name = dept.name;
  form.description = dept.description;
  form.isActive = dept.isActive;
  showModal.value = true;
}

async function handleSave() {
  if (!form.name.trim()) {
    toast.warning("Validasi", "Nama bidang wajib diisi.");
    return;
  }
  saving.value = true;
  try {
    if (editingId.value === null) {
      await api.createDepartment({ ...form });
      toast.success("Berhasil", "Bidang baru berhasil ditambahkan.");
    } else {
      await api.updateDepartment(editingId.value, { ...form });
      toast.success("Berhasil", "Data bidang berhasil diperbarui.");
    }
    showModal.value = false;
    await loadData();
  } catch (err) {
    toast.error("Gagal menyimpan bidang", extractErrorMessage(err));
  } finally {
    saving.value = false;
  }
}

async function handleToggle(dept: Department) {
  try {
    await api.toggleDepartmentStatus(dept.id, !dept.isActive);
    toast.success(
      "Status diperbarui",
      `Bidang '${dept.name}' kini ${!dept.isActive ? "Aktif" : "Nonaktif"}.`
    );
    await loadData();
  } catch (err) {
    toast.error("Gagal mengubah status", extractErrorMessage(err));
  }
}

onMounted(loadData);
</script>

<template>
  <AppLayout>
    <div class="space-y-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-lg font-bold text-slate-900">Master Data Bidang</h2>
          <p class="text-xs text-slate-500">Kelola unit bidang/subbagian pada OPD.</p>
        </div>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-lg bg-brand-700 px-4 py-2 text-sm font-semibold text-white shadow-sm hover:bg-brand-800"
          @click="openCreate"
        >
          <Plus class="h-4 w-4" />
          Tambah Bidang
        </button>
      </div>

      <!-- Filters -->
      <div class="flex flex-wrap items-center gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm">
        <div class="relative flex-1 min-w-[220px]">
          <Search class="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-slate-400" />
          <input
            v-model="search"
            type="text"
            placeholder="Cari nama atau deskripsi bidang..."
            class="w-full rounded-lg border border-slate-300 py-2 pl-9 pr-3 text-sm focus:border-brand-600 focus:outline-none"
            @input="loadData"
          />
        </div>
        <label class="inline-flex items-center gap-2 text-sm text-slate-700">
          <input
            v-model="activeOnly"
            type="checkbox"
            class="h-4 w-4 rounded border-slate-300 text-brand-600"
            @change="loadData"
          />
          Hanya bidang aktif
        </label>
      </div>

      <!-- Table -->
      <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-slate-50 text-xs uppercase text-slate-500">
            <tr>
              <th class="px-5 py-3 font-semibold">Nama Bidang</th>
              <th class="px-5 py-3 font-semibold">Deskripsi</th>
              <th class="px-5 py-3 text-right font-semibold">Jumlah Pegawai</th>
              <th class="px-5 py-3 font-semibold">Status</th>
              <th class="px-5 py-3 text-right font-semibold">Aksi</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr v-if="loading && departments.length === 0">
              <td colspan="5" class="px-5 py-8 text-center text-slate-400">Memuat data...</td>
            </tr>
            <tr v-else-if="departments.length === 0">
              <td colspan="5" class="px-5 py-8 text-center text-slate-400">
                Belum ada data bidang. Klik "Tambah Bidang" untuk memulai.
              </td>
            </tr>
            <tr v-for="d in departments" :key="d.id" class="hover:bg-slate-50">
              <td class="px-5 py-3 font-semibold text-slate-900">{{ d.name }}</td>
              <td class="px-5 py-3 text-slate-600">{{ d.description || "-" }}</td>
              <td class="px-5 py-3 text-right font-medium text-slate-700">
                {{ d.employeeCount }}
              </td>
              <td class="px-5 py-3">
                <StatusBadge :variant="d.isActive ? 'active' : 'inactive'" />
              </td>
              <td class="px-5 py-3 text-right">
                <div class="inline-flex items-center gap-1.5">
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 text-slate-600 hover:bg-slate-100"
                    title="Ubah Bidang"
                    @click="openEdit(d)"
                  >
                    <Pencil class="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 hover:bg-slate-100"
                    :class="d.isActive ? 'text-amber-600' : 'text-emerald-600'"
                    :title="d.isActive ? 'Nonaktifkan' : 'Aktifkan'"
                    @click="handleToggle(d)"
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

    <!-- Modal Form -->
    <AppModal
      :show="showModal"
      :title="editingId === null ? 'Tambah Bidang Baru' : 'Ubah Data Bidang'"
      @close="showModal = false"
    >
      <div class="space-y-4">
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Nama Bidang *</label>
          <input
            v-model="form.name"
            type="text"
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-600 focus:outline-none"
            placeholder="Contoh: Bidang Anggaran"
          />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-700">Deskripsi</label>
          <textarea
            v-model="form.description"
            rows="3"
            class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-600 focus:outline-none"
            placeholder="Keterangan singkat tugas bidang"
          />
        </div>
        <label class="inline-flex items-center gap-2 text-sm text-slate-700">
          <input v-model="form.isActive" type="checkbox" class="h-4 w-4 rounded border-slate-300" />
          Bidang berstatus Aktif
        </label>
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
          class="rounded-lg bg-brand-700 px-4 py-2 text-sm font-semibold text-white hover:bg-brand-800 disabled:opacity-60"
          @click="handleSave"
        >
          {{ saving ? "Menyimpan..." : "Simpan" }}
        </button>
      </template>
    </AppModal>
  </AppLayout>
</template>
