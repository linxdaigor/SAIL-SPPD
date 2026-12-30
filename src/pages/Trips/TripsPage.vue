<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from "vue";
import {
  Plus,
  Search,
  Pencil,
  Trash2,
  Eye,
  RotateCcw,
  AlertTriangle,
  Copy,
  ReceiptText,
} from "lucide-vue-next";
import maskotMemeriksa from "@/assets/brand/maskot-memeriksa.png";
import AppLayout from "@/layouts/AppLayout.vue";
import AppModal from "@/components/ui/AppModal.vue";
import DateInput from "@/components/ui/DateInput.vue";
import StatusBadge from "@/components/ui/StatusBadge.vue";
import { api, extractErrorMessage } from "@/services/api";
import { useToast } from "@/composables/useToast";
import { formatDateDDMMYYYY, getTripYearOptions } from "@/utils/date";
import type {
  Department,
  Employee,
  OfficialTrip,
  OfficialTripDetail,
  TripOverlapWarning,
  TripParticipantDetailInput,
} from "@/types";

const toast = useToast();

const loading = ref(false);
const trips = ref<OfficialTrip[]>([]);
const employees = ref<Employee[]>([]);
const departments = ref<Department[]>([]);

const filters = reactive({
  search: "",
  tripType: "all",
  departmentId: null as number | null,
  employeeId: null as number | null,
  year: null as number | null,
  startDate: "",
  endDate: "",
  includeDeleted: false,
});

const yearOptions = getTripYearOptions();

// Form Modal
const showFormModal = ref(false);
const saving = ref(false);
const editingId = ref<number | null>(null);
const participantSearch = ref("");
const overlapWarnings = ref<TripOverlapWarning[]>([]);
const existingParticipantIdsOnEdit = ref<Set<number>>(new Set());
const activeParticipantId = ref<number | null>(null);

const today = new Date().toISOString().slice(0, 10);
const form = reactive({
  assignmentNumber: "",
  assignmentDate: today,
  tripType: "dalam_daerah" as "dalam_daerah" | "luar_daerah",
  destination: "",
  destinationInstitution: "",
  purpose: "",
  departureDate: today,
  returnDate: today,
  notes: "",
  participantIds: [] as number[],
});

const participantDetailsMap = reactive<Record<number, TripParticipantDetailInput>>({});

function createEmptyDetail(employeeId: number): TripParticipantDetailInput {
  return {
    employeeId,
    sppdNumber: "",
    sppdDate: form.assignmentDate || today,
    tbkNumber: "",
    tbkDate: "",
    dailyAllowancePerDay: 0,
    dailyAllowance: 0,
    ticketTransportCost: 0,
    taxiCost: 0,
    lodgingCost: 0,
    representationCost: 0,
    vehicleRentalCost: 0,
    otherCost: 0,
    hotelName: "",
    hotelBillNumber: "",
    hotelRoomNumber: "",
    hotelCheckinDate: "",
    hotelCheckoutDate: "",
    depCarrier: "",
    depTicketNumber: "",
    depFlightNumber: "",
    depTime: "",
    depSeatNumber: "",
    depDate: form.departureDate || "",
    depOrigin: "",
    depDestination: form.destination || "",
    depPrice: 0,
    retCarrier: "",
    retTicketNumber: "",
    retFlightNumber: "",
    retTime: "",
    retSeatNumber: "",
    retDate: form.returnDate || "",
    retOrigin: form.destination || "",
    retDestination: "",
    retPrice: 0,
  };
}

function ensureDetail(employeeId: number): TripParticipantDetailInput {
  if (!participantDetailsMap[employeeId]) {
    participantDetailsMap[employeeId] = createEmptyDetail(employeeId);
  }
  return participantDetailsMap[employeeId];
}

// Detail Modal
const showDetailModal = ref(false);
const detailTrip = ref<OfficialTripDetail | null>(null);

const computedDurationDays = computed(() => {
  if (!form.departureDate || !form.returnDate) return null;
  const d1 = new Date(form.departureDate + "T00:00:00");
  const d2 = new Date(form.returnDate + "T00:00:00");
  if (isNaN(d1.getTime()) || isNaN(d2.getTime()) || d2 < d1) return null;
  return Math.round((d2.getTime() - d1.getTime()) / (1000 * 60 * 60 * 24)) + 1;
});

const selectedFilterEmployee = computed(() => {
  if (!filters.employeeId) return null;
  return employees.value.find((e) => e.id === filters.employeeId) ?? null;
});

const filteredTripSummary = computed(() => {
  const activeTrips = trips.value.filter((t) => !t.deletedAt);
  const dalamDaerah = activeTrips.filter((t) => t.tripType === "dalam_daerah").length;
  const luarDaerah = activeTrips.filter((t) => t.tripType === "luar_daerah").length;
  return {
    total: activeTrips.length,
    dalamDaerah,
    luarDaerah,
  };
});

const selectableEmployees = computed(() => {
  const q = participantSearch.value.trim().toLowerCase();
  return employees.value.filter((emp) => {
    const canChoose =
      emp.isActive ||
      (editingId.value !== null && existingParticipantIdsOnEdit.value.has(emp.id));
    if (!canChoose) return false;
    if (!q) return true;
    return (
      emp.name.toLowerCase().includes(q) ||
      (emp.nip ?? "").toLowerCase().includes(q) ||
      emp.position.toLowerCase().includes(q)
    );
  });
});

const selectedParticipantObjects = computed(() => {
  return form.participantIds
    .map((id) => employees.value.find((e) => e.id === id))
    .filter((e): e is Employee => Boolean(e));
});

const activeParticipantDetail = computed(() => {
  if (activeParticipantId.value === null) return null;
  if (!form.participantIds.includes(activeParticipantId.value)) return null;
  return ensureDetail(activeParticipantId.value);
});

const activeParticipantEmployee = computed(() => {
  if (activeParticipantId.value === null) return null;
  return employees.value.find((e) => e.id === activeParticipantId.value) ?? null;
});

function computeParticipantTotal(d: TripParticipantDetailInput): number {
  const days = computedDurationDays.value ?? 1;
  if (form.tripType === "dalam_daerah") {
    const daily = d.dailyAllowancePerDay > 0 ? d.dailyAllowancePerDay * days : d.dailyAllowance;
    return daily + (d.ticketTransportCost || 0) + (d.otherCost || 0);
  }
  return (
    (d.dailyAllowance || 0) +
    (d.ticketTransportCost || 0) +
    (d.taxiCost || 0) +
    (d.lodgingCost || 0) +
    (d.representationCost || 0) +
    (d.vehicleRentalCost || 0)
  );
}

function formatRp(val: number): string {
  return "Rp " + (val || 0).toLocaleString("id-ID");
}

function syncDalamDaerahDaily(d: TripParticipantDetailInput) {
  const days = computedDurationDays.value ?? 1;
  d.dailyAllowance = (d.dailyAllowancePerDay || 0) * days;
}

function copyTicketSumToTransport(d: TripParticipantDetailInput) {
  d.ticketTransportCost = (d.depPrice || 0) + (d.retPrice || 0);
}

function copyActiveToAllParticipants() {
  const src = activeParticipantDetail.value;
  if (!src) return;
  for (const eid of form.participantIds) {
    if (eid === src.employeeId) continue;
    const target = ensureDetail(eid);
    target.sppdDate = src.sppdDate;
    target.tbkDate = src.tbkDate;
    target.dailyAllowancePerDay = src.dailyAllowancePerDay;
    target.dailyAllowance = src.dailyAllowance;
    target.ticketTransportCost = src.ticketTransportCost;
    target.taxiCost = src.taxiCost;
    target.lodgingCost = src.lodgingCost;
    target.representationCost = src.representationCost;
    target.vehicleRentalCost = src.vehicleRentalCost;
    target.otherCost = src.otherCost;
    target.hotelName = src.hotelName;
    target.hotelCheckinDate = src.hotelCheckinDate;
    target.hotelCheckoutDate = src.hotelCheckoutDate;
    target.depCarrier = src.depCarrier;
    target.depFlightNumber = src.depFlightNumber;
    target.depTime = src.depTime;
    target.depDate = src.depDate;
    target.depOrigin = src.depOrigin;
    target.depDestination = src.depDestination;
    target.depPrice = src.depPrice;
    target.retCarrier = src.retCarrier;
    target.retFlightNumber = src.retFlightNumber;
    target.retTime = src.retTime;
    target.retDate = src.retDate;
    target.retOrigin = src.retOrigin;
    target.retDestination = src.retDestination;
    target.retPrice = src.retPrice;
  }
  toast.success("Disalin", "Rincian biaya & transportasi disalin ke peserta lain.");
}

async function loadAll() {
  loading.value = true;
  try {
    const [tripList, empList, deptList] = await Promise.all([
      api.listTrips({
        search: filters.search,
        tripType: filters.tripType,
        departmentId: filters.departmentId,
        employeeId: filters.employeeId,
        year: filters.year,
        startDate: filters.startDate || null,
        endDate: filters.endDate || null,
        includeDeleted: filters.includeDeleted,
      }),
      api.listEmployees({ activeOnly: false }),
      api.listDepartments({ activeOnly: false }),
    ]);
    trips.value = tripList;
    employees.value = empList;
    departments.value = deptList;
  } catch (err) {
    toast.error("Gagal memuat surat tugas", extractErrorMessage(err));
  } finally {
    loading.value = false;
  }
}

async function runOverlapCheck() {
  if (
    !showFormModal.value ||
    !form.departureDate ||
    !form.returnDate ||
    form.participantIds.length === 0 ||
    computedDurationDays.value === null
  ) {
    overlapWarnings.value = [];
    return;
  }
  try {
    overlapWarnings.value = await api.checkTripOverlaps({
      excludeTripId: editingId.value,
      departureDate: form.departureDate,
      returnDate: form.returnDate,
      participantIds: form.participantIds,
    });
  } catch {
    overlapWarnings.value = [];
  }
}

watch(
  () => [form.departureDate, form.returnDate, form.participantIds.slice()],
  () => {
    runOverlapCheck();
  }
);

function clearDetailsMap() {
  Object.keys(participantDetailsMap).forEach((k) => {
    delete participantDetailsMap[Number(k)];
  });
}

function openCreate() {
  editingId.value = null;
  existingParticipantIdsOnEdit.value = new Set();
  participantSearch.value = "";
  overlapWarnings.value = [];
  activeParticipantId.value = null;
  clearDetailsMap();
  form.assignmentNumber = "";
  form.assignmentDate = today;
  form.tripType = "dalam_daerah";
  form.destination = "";
  form.destinationInstitution = "";
  form.purpose = "";
  form.departureDate = today;
  form.returnDate = today;
  form.notes = "";
  form.participantIds = [];
  showFormModal.value = true;
}

async function openEdit(tripId: number) {
  try {
    const detail = await api.getTripDetail(tripId);
    editingId.value = detail.id;
    existingParticipantIdsOnEdit.value = new Set(
      detail.participants.map((p) => p.employeeId)
    );
    participantSearch.value = "";
    clearDetailsMap();
    form.assignmentNumber = detail.assignmentNumber;
    form.assignmentDate = detail.assignmentDate;
    form.tripType = detail.tripType;
    form.destination = detail.destination;
    form.destinationInstitution = detail.destinationInstitution || "";
    form.purpose = detail.purpose;
    form.departureDate = detail.departureDate;
    form.returnDate = detail.returnDate;
    form.notes = detail.notes;
    form.participantIds = detail.participants.map((p) => p.employeeId);
    for (const p of detail.participants) {
      participantDetailsMap[p.employeeId] = {
        employeeId: p.employeeId,
        sppdNumber: p.sppdNumber || "",
        sppdDate: p.sppdDate || "",
        tbkNumber: p.tbkNumber || "",
        tbkDate: p.tbkDate || "",
        dailyAllowancePerDay: p.dailyAllowancePerDay || 0,
        dailyAllowance: p.dailyAllowance || 0,
        ticketTransportCost: p.ticketTransportCost || 0,
        taxiCost: p.taxiCost || 0,
        lodgingCost: p.lodgingCost || 0,
        representationCost: p.representationCost || 0,
        vehicleRentalCost: p.vehicleRentalCost || 0,
        otherCost: p.otherCost || 0,
        hotelName: p.hotelName || "",
        hotelBillNumber: p.hotelBillNumber || "",
        hotelRoomNumber: p.hotelRoomNumber || "",
        hotelCheckinDate: p.hotelCheckinDate || "",
        hotelCheckoutDate: p.hotelCheckoutDate || "",
        depCarrier: p.depCarrier || "",
        depTicketNumber: p.depTicketNumber || "",
        depFlightNumber: p.depFlightNumber || "",
        depTime: p.depTime || "",
        depSeatNumber: p.depSeatNumber || "",
        depDate: p.depDate || "",
        depOrigin: p.depOrigin || "",
        depDestination: p.depDestination || "",
        depPrice: p.depPrice || 0,
        retCarrier: p.retCarrier || "",
        retTicketNumber: p.retTicketNumber || "",
        retFlightNumber: p.retFlightNumber || "",
        retTime: p.retTime || "",
        retSeatNumber: p.retSeatNumber || "",
        retDate: p.retDate || "",
        retOrigin: p.retOrigin || "",
        retDestination: p.retDestination || "",
        retPrice: p.retPrice || 0,
      };
    }
    activeParticipantId.value = form.participantIds[0] ?? null;
    showFormModal.value = true;
    await runOverlapCheck();
  } catch (err) {
    toast.error("Gagal memuat detail surat tugas", extractErrorMessage(err));
  }
}

async function openDetail(tripId: number) {
  try {
    detailTrip.value = await api.getTripDetail(tripId);
    showDetailModal.value = true;
  } catch (err) {
    toast.error("Gagal memuat detail", extractErrorMessage(err));
  }
}

function toggleParticipant(id: number) {
  const idx = form.participantIds.indexOf(id);
  if (idx >= 0) {
    form.participantIds.splice(idx, 1);
    if (activeParticipantId.value === id) {
      activeParticipantId.value = form.participantIds[0] ?? null;
    }
  } else {
    form.participantIds.push(id);
    ensureDetail(id);
    activeParticipantId.value = id;
  }
}

async function handleSave() {
  if (!form.assignmentNumber.trim() || !form.destination.trim() || !form.purpose.trim()) {
    toast.warning("Validasi", "Nomor surat tugas, tujuan, dan keperluan wajib diisi.");
    return;
  }
  if (computedDurationDays.value === null) {
    toast.warning(
      "Validasi Tanggal",
      "Tanggal kembali tidak boleh lebih awal daripada tanggal berangkat."
    );
    return;
  }
  if (form.participantIds.length === 0) {
    toast.warning("Validasi Peserta", "Pilih minimal satu pegawai peserta.");
    return;
  }
  if (overlapWarnings.value.length > 0) {
    const names = [...new Set(overlapWarnings.value.map((w) => w.employeeName))].join(", ");
    toast.error(
      "Jadwal Tumpang Tindih Ditolak",
      `Tidak dapat menyimpan karena ${names} sudah memiliki surat tugas di tanggal tersebut.`
    );
    return;
  }

  saving.value = true;
  try {
    const participantDetails = form.participantIds.map((id) => ({
      ...ensureDetail(id),
      employeeId: id,
    }));

    const payload = {
      assignmentNumber: form.assignmentNumber.trim(),
      assignmentDate: form.assignmentDate,
      tripType: form.tripType,
      destination: form.destination.trim(),
      destinationInstitution: form.destinationInstitution.trim(),
      purpose: form.purpose.trim(),
      departureDate: form.departureDate,
      returnDate: form.returnDate,
      notes: form.notes.trim(),
      participantIds: [...form.participantIds],
      participantDetails,
    };

    const res =
      editingId.value === null
        ? await api.createTrip(payload)
        : await api.updateTrip(editingId.value, payload);

    showFormModal.value = false;
    if (res.overlapWarnings.length > 0) {
      toast.warning(
        "Surat tugas tersimpan dengan catatan tumpang tindih",
        `${res.overlapWarnings.length} jadwal peserta bertumpang tindih dengan perjalanan lain.`
      );
    } else {
      toast.success(
        "Berhasil",
        editingId.value === null
          ? "Surat tugas berhasil dicatat."
          : "Surat tugas berhasil diperbarui."
      );
    }
    await loadAll();
  } catch (err) {
    toast.error("Gagal menyimpan surat tugas", extractErrorMessage(err));
  } finally {
    saving.value = false;
  }
}

async function handleDelete(trip: OfficialTrip) {
  if (!confirm(`Hapus surat tugas '${trip.assignmentNumber}'? (Soft delete — tidak masuk statistik)`)) {
    return;
  }
  try {
    await api.softDeleteTrip(trip.id);
    toast.success("Dihapus", `Surat tugas '${trip.assignmentNumber}' dipindahkan ke arsip hapus.`);
    await loadAll();
  } catch (err) {
    toast.error("Gagal menghapus", extractErrorMessage(err));
  }
}

async function handleRestore(trip: OfficialTrip) {
  try {
    await api.restoreDeletedTrip(trip.id);
    toast.success("Dipulihkan", `Surat tugas '${trip.assignmentNumber}' diaktifkan kembali.`);
    await loadAll();
  } catch (err) {
    toast.error("Gagal memulihkan", extractErrorMessage(err));
  }
}

onMounted(loadAll);
</script>

<template>
  <AppLayout>
    <div class="space-y-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-lg font-bold text-slate-900">Data Surat Tugas / SPPD &amp; Biaya Perjalanan</h2>
          <p class="text-xs text-slate-500">
            Catat surat tugas, SPPD, TBK/kwitansi, rincian biaya, akomodasi, serta transportasi sesuai format Lampiran 8a &amp; 8b.
          </p>
        </div>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-lg bg-brand-700 px-4 py-2 text-sm font-semibold text-white shadow-sm hover:bg-brand-600"
          @click="openCreate"
        >
          <Plus class="h-4 w-4" />
          Catat Surat Tugas
        </button>
      </div>

      <!-- Filter Panel -->
      <div class="grid grid-cols-1 gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm md:grid-cols-6">
        <div class="relative md:col-span-2">
          <Search class="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-slate-400" />
          <input
            v-model="filters.search"
            type="text"
            placeholder="Cari no. surat, tujuan, instansi, peserta..."
            class="w-full rounded-lg border border-slate-300 py-2 pl-9 pr-3 text-sm focus:border-brand-700 focus:outline-none"
            @input="loadAll"
          />
        </div>
        <select
          v-model="filters.employeeId"
          class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
          @change="loadAll"
        >
          <option :value="null">Semua Pegawai</option>
          <option v-for="e in employees" :key="e.id" :value="e.id">
            {{ e.name }}{{ e.isActive ? "" : " (Nonaktif)" }}
          </option>
        </select>
        <select
          v-model="filters.tripType"
          class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
          @change="loadAll"
        >
          <option value="all">Semua Jenis</option>
          <option value="dalam_daerah">Dalam Daerah</option>
          <option value="luar_daerah">Luar Daerah</option>
        </select>
        <select
          v-model="filters.departmentId"
          class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
          @change="loadAll"
        >
          <option :value="null">Semua Bidang</option>
          <option v-for="d in departments" :key="d.id" :value="d.id">{{ d.name }}</option>
        </select>
        <select
          v-model="filters.year"
          class="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm"
          @change="loadAll"
        >
          <option :value="null">Semua Tahun</option>
          <option v-for="y in yearOptions" :key="y" :value="y">{{ y }}</option>
        </select>
        <div class="md:col-span-6 flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-2">
          <label class="inline-flex items-center gap-2 text-xs font-medium text-slate-700">
            <input
              v-model="filters.includeDeleted"
              type="checkbox"
              class="h-4 w-4 rounded border-slate-300 text-brand-700"
              @change="loadAll"
            />
            Tampilkan yang dihapus
          </label>
          <div class="flex flex-wrap items-center gap-3 text-xs">
            <span class="font-semibold text-slate-700">
              {{ selectedFilterEmployee ? `Rekap ${selectedFilterEmployee.name}:` : "Ringkasan Filter:" }}
            </span>
            <span class="rounded-full bg-[#0E9B6B]/10 px-2.5 py-0.5 font-semibold text-[#0E9B6B]">
              Dalam Daerah: {{ filteredTripSummary.dalamDaerah }} kali
            </span>
            <span class="rounded-full bg-[#7A0C1E]/10 px-2.5 py-0.5 font-semibold text-[#7A0C1E]">
              Luar Daerah: {{ filteredTripSummary.luarDaerah }} kali
            </span>
            <span class="rounded-full bg-[#FFF6E0] px-2.5 py-0.5 font-bold text-[#7A0C1E] ring-1 ring-[#C9A227]/40">
              Total: {{ filteredTripSummary.total }} perjalanan
            </span>
          </div>
        </div>
      </div>

      <!-- Table -->
      <div class="overflow-x-auto rounded-xl border border-slate-200 bg-white shadow-sm">
        <table class="w-full text-left text-xs">
          <thead class="bg-slate-50 uppercase text-slate-500">
            <tr>
              <th class="px-4 py-3 font-semibold">No. Surat Tugas</th>
              <th class="px-4 py-3 font-semibold">Jenis</th>
              <th class="px-4 py-3 font-semibold">Tujuan &amp; Instansi</th>
              <th class="px-4 py-3 font-semibold">Jadwal</th>
              <th class="px-4 py-3 text-right font-semibold">Total Biaya</th>
              <th class="px-4 py-3 font-semibold">Peserta</th>
              <th class="px-4 py-3 text-right font-semibold">Aksi</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr v-if="loading && trips.length === 0">
              <td colspan="7" class="px-4 py-8 text-center text-slate-400">Memuat data...</td>
            </tr>
            <tr v-else-if="trips.length === 0">
              <td colspan="7" class="px-4 py-8 text-center text-slate-400">
                <div class="flex flex-col items-center gap-2">
                  <img :src="maskotMemeriksa" alt="Kosong" class="h-24 w-auto object-contain opacity-90" />
                  <span>Belum ada surat tugas untuk filter yang dipilih.</span>
                </div>
              </td>
            </tr>
            <tr
              v-for="t in trips"
              :key="t.id"
              class="hover:bg-slate-50"
              :class="t.deletedAt ? 'bg-rose-50/40 opacity-75' : ''"
            >
              <td class="px-4 py-3">
                <p class="font-semibold text-slate-900">{{ t.assignmentNumber }}</p>
                <p class="text-[11px] text-slate-500">Tgl Surat: {{ formatDateDDMMYYYY(t.assignmentDate) }}</p>
                <StatusBadge v-if="t.deletedAt" variant="deleted" class="mt-1" />
              </td>
              <td class="px-4 py-3">
                <StatusBadge
                  :variant="t.tripType === 'luar_daerah' ? 'luar_daerah' : 'dalam_daerah'"
                />
              </td>
              <td class="max-w-xs px-4 py-3">
                <p class="font-semibold text-slate-800">
                  {{ t.destination }}
                  <span v-if="t.destinationInstitution" class="font-normal text-slate-500">
                    — {{ t.destinationInstitution }}
                  </span>
                </p>
                <p class="truncate text-slate-500" :title="t.purpose">{{ t.purpose }}</p>
              </td>
              <td class="px-4 py-3 text-slate-700 whitespace-nowrap">
                <p>{{ formatDateDDMMYYYY(t.departureDate) }} s.d. {{ formatDateDDMMYYYY(t.returnDate) }}</p>
                <p class="text-[11px] text-slate-500">{{ t.durationDays }} hari</p>
              </td>
              <td class="px-4 py-3 text-right font-semibold text-slate-800 whitespace-nowrap">
                {{ formatRp(t.totalCost) }}
              </td>
              <td class="max-w-xs px-4 py-3">
                <p class="font-medium text-slate-800">{{ t.participantCount }} pegawai</p>
                <p class="truncate text-[11px] text-slate-500" :title="t.participantNames.join(', ')">
                  {{ t.participantNames.join(", ") }}
                </p>
              </td>
              <td class="px-4 py-3 text-right whitespace-nowrap">
                <div class="inline-flex items-center gap-1">
                  <button
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 text-slate-600 hover:bg-slate-100"
                    title="Lihat Detail"
                    @click="openDetail(t.id)"
                  >
                    <Eye class="h-4 w-4" />
                  </button>
                  <template v-if="!t.deletedAt">
                    <button
                      type="button"
                      class="rounded-lg border border-slate-200 p-1.5 text-slate-600 hover:bg-slate-100"
                      title="Ubah Surat Tugas & Rincian Biaya"
                      @click="openEdit(t.id)"
                    >
                      <Pencil class="h-4 w-4" />
                    </button>
                    <button
                      type="button"
                      class="rounded-lg border border-slate-200 p-1.5 text-rose-600 hover:bg-rose-50"
                      title="Hapus (Soft Delete)"
                      @click="handleDelete(t)"
                    >
                      <Trash2 class="h-4 w-4" />
                    </button>
                  </template>
                  <button
                    v-else
                    type="button"
                    class="rounded-lg border border-slate-200 p-1.5 text-[#0E9B6B] hover:bg-emerald-50"
                    title="Pulihkan Surat Tugas"
                    @click="handleRestore(t)"
                  >
                    <RotateCcw class="h-4 w-4" />
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- Create / Edit Modal -->
    <AppModal
      :show="showFormModal"
      :title="editingId === null ? 'Catat Surat Tugas & Rincian Lampiran 8a/8b' : 'Ubah Surat Tugas & Rincian Biaya'"
      max-width="4xl"
      @close="showFormModal = false"
    >
      <div class="space-y-6">
        <!-- Top section: Trip metadata & participant picker -->
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
          <!-- Left column: Trip metadata -->
          <div class="space-y-3">
            <div class="grid grid-cols-2 gap-3">
              <div>
                <label class="mb-1 block text-xs font-semibold text-slate-700">
                  Nomor Surat Tugas *
                </label>
                <input
                  v-model="form.assignmentNumber"
                  type="text"
                  placeholder="900/1/4.4.03/2026"
                  class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
                />
              </div>
              <div>
                <label class="mb-1 block text-xs font-semibold text-slate-700">
                  Tanggal Surat Tugas *
                </label>
                <DateInput
                  v-model="form.assignmentDate"
                  input-class="w-full rounded-lg border border-slate-300 bg-white py-2 pl-3 pr-8 text-sm focus:border-brand-700 focus:outline-none"
                />
              </div>
            </div>

            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">Jenis Perjalanan *</label>
              <div class="grid grid-cols-2 gap-2">
                <label
                  class="flex cursor-pointer items-center gap-2 rounded-lg border px-3 py-2 text-xs"
                  :class="
                    form.tripType === 'dalam_daerah'
                      ? 'border-[#0E9B6B] bg-[#0E9B6B]/10 font-semibold text-[#0E9B6B]'
                      : 'border-slate-300 text-slate-700'
                  "
                >
                  <input v-model="form.tripType" type="radio" value="dalam_daerah" />
                  Dalam Daerah (Lampiran 8b)
                </label>
                <label
                  class="flex cursor-pointer items-center gap-2 rounded-lg border px-3 py-2 text-xs"
                  :class="
                    form.tripType === 'luar_daerah'
                      ? 'border-[#7A0C1E] bg-[#7A0C1E]/10 font-semibold text-[#7A0C1E]'
                      : 'border-slate-300 text-slate-700'
                  "
                >
                  <input v-model="form.tripType" type="radio" value="luar_daerah" />
                  Luar Daerah (Lampiran 8a)
                </label>
              </div>
            </div>

            <div class="grid grid-cols-2 gap-3">
              <div>
                <label class="mb-1 block text-xs font-semibold text-slate-700">
                  Daerah / Tempat Tujuan *
                </label>
                <input
                  v-model="form.destination"
                  type="text"
                  placeholder="Contoh: Jakarta / Batam"
                  class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
                />
              </div>
              <div>
                <label class="mb-1 block text-xs font-semibold text-slate-700">
                  Instansi Tujuan
                </label>
                <input
                  v-model="form.destinationInstitution"
                  type="text"
                  placeholder="Contoh: Kementerian Dalam Negeri"
                  class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
                />
              </div>
            </div>

            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-700">
                Dalam Rangka / Keperluan *
              </label>
              <textarea
                v-model="form.purpose"
                rows="2"
                placeholder="Uraian kegiatan perjalanan dinas"
                class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-brand-700 focus:outline-none"
              />
            </div>

            <div class="grid grid-cols-2 gap-3">
              <div>
                <label class="mb-1 block text-xs font-semibold text-slate-700">
                  Tanggal Berangkat *
                </label>
                <DateInput
                  v-model="form.departureDate"
                  input-class="w-full rounded-lg border border-slate-300 bg-white py-2 pl-3 pr-8 text-sm focus:border-brand-700 focus:outline-none"
                />
              </div>
              <div>
                <label class="mb-1 block text-xs font-semibold text-slate-700">
                  Tanggal Kembali *
                </label>
                <DateInput
                  v-model="form.returnDate"
                  input-class="w-full rounded-lg border border-slate-300 bg-white py-2 pl-3 pr-8 text-sm focus:border-brand-700 focus:outline-none"
                />
              </div>
            </div>

            <div class="flex items-center justify-between rounded-lg bg-slate-50 px-3 py-2 text-xs text-slate-600">
              <span>
                Lama Hari:
                <strong v-if="computedDurationDays !== null" class="text-slate-900">
                  {{ computedDurationDays }} hari
                </strong>
                <span v-else class="font-semibold text-rose-600">Rentang tanggal tidak valid</span>
              </span>
              <input
                v-model="form.notes"
                type="text"
                placeholder="Catatan (opsional)"
                class="w-48 rounded border border-slate-300 bg-white px-2 py-1 text-xs"
              />
            </div>
          </div>

          <!-- Right column: Participants picker -->
          <div class="flex flex-col space-y-3">
            <div class="flex items-center justify-between">
              <label class="text-xs font-semibold text-slate-700">
                Pegawai Peserta ({{ form.participantIds.length }} dipilih) *
              </label>
            </div>
            <input
              v-model="participantSearch"
              type="text"
              placeholder="Filter nama / NIP pegawai..."
              class="w-full rounded-lg border border-slate-300 px-3 py-1.5 text-sm focus:border-brand-700 focus:outline-none"
            />

            <div class="h-56 overflow-y-auto rounded-lg border border-slate-200 divide-y divide-slate-100">
              <div v-if="selectableEmployees.length === 0" class="p-4 text-center text-xs text-slate-400">
                Tidak ada pegawai aktif yang cocok.
              </div>
              <label
                v-for="emp in selectableEmployees"
                :key="emp.id"
                class="flex cursor-pointer items-start gap-2.5 px-3 py-2 text-xs hover:bg-slate-50"
              >
                <input
                  type="checkbox"
                  :checked="form.participantIds.includes(emp.id)"
                  class="mt-0.5 h-4 w-4 rounded border-slate-300 text-brand-700"
                  @change="toggleParticipant(emp.id)"
                />
                <div class="min-w-0 flex-1">
                  <p class="font-semibold text-slate-800">
                    {{ emp.name }}
                    <span v-if="!emp.isActive" class="ml-1 text-[10px] text-amber-700">(Nonaktif)</span>
                  </p>
                  <p class="text-[11px] text-slate-500">
                    {{ emp.nip || "Tanpa NIP" }} · {{ emp.departmentName || "Tanpa Bidang" }}
                  </p>
                </div>
              </label>
            </div>

            <!-- Overlap rejection box -->
            <div
              v-if="overlapWarnings.length > 0"
              class="rounded-lg border border-rose-300 bg-rose-50 p-3 text-xs text-rose-900"
            >
              <div class="flex items-center gap-2 font-semibold text-rose-800">
                <AlertTriangle class="h-4 w-4 shrink-0 text-rose-600" />
                Jadwal Tumpang Tindih Ditolak (Tidak Dapat Disimpan)
              </div>
              <ul class="mt-1.5 list-disc space-y-1 pl-5 text-[11px]">
                <li
                  v-for="w in overlapWarnings"
                  :key="`${w.employeeId}-${w.conflictingTripId}`"
                >
                  <span class="font-semibold">{{ w.employeeName }}</span> sudah terjadwal pada ST
                  <span class="font-semibold">{{ w.conflictingAssignmentNumber }}</span> ({{
                    w.conflictingDestination
                  }}, {{ formatDateDDMMYYYY(w.conflictingDepartureDate) }} s.d. {{ formatDateDDMMYYYY(w.conflictingReturnDate) }}).
                </li>
              </ul>
            </div>
          </div>
        </div>

        <!-- Bottom section: Per-Participant SPPD, TBK, Costs, Accommodation, Transport -->
        <div
          v-if="selectedParticipantObjects.length > 0"
          class="rounded-xl border border-[#C9A227]/40 bg-[#FFF6E0]/35 p-4 space-y-4"
        >
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2">
              <ReceiptText class="h-4 w-4 text-[#7A0C1E]" />
              <h4 class="text-xs font-bold uppercase tracking-wide text-[#7A0C1E]">
                Rincian SPPD, Kwitansi &amp; Biaya per Peserta
                ({{ form.tripType === "luar_daerah" ? "Lampiran 8a" : "Lampiran 8b" }})
              </h4>
            </div>
            <button
              v-if="selectedParticipantObjects.length > 1 && activeParticipantDetail"
              type="button"
              class="inline-flex items-center gap-1.5 rounded-lg border border-[#7A0C1E]/30 bg-white px-3 py-1 text-[11px] font-semibold text-[#7A0C1E] hover:bg-[#FFF6E0]"
              @click="copyActiveToAllParticipants"
            >
              <Copy class="h-3.5 w-3.5" />
              Salin Rincian Ini ke Peserta Lain
            </button>
          </div>

          <!-- Participant Tabs -->
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="emp in selectedParticipantObjects"
              :key="emp.id"
              type="button"
              class="rounded-lg px-3 py-1.5 text-xs font-semibold transition-colors"
              :class="
                activeParticipantId === emp.id
                  ? 'bg-[#7A0C1E] text-white shadow-sm'
                  : 'bg-white text-slate-700 ring-1 ring-slate-200 hover:bg-slate-50'
              "
              @click="activeParticipantId = emp.id"
            >
              {{ emp.name }}
              <span class="ml-1 opacity-80">
                ({{ formatRp(computeParticipantTotal(ensureDetail(emp.id))) }})
              </span>
            </button>
          </div>

          <!-- Active Participant Detail Editor -->
          <div
            v-if="activeParticipantDetail && activeParticipantEmployee"
            class="rounded-lg border border-slate-200 bg-white p-4 space-y-4 text-xs"
          >
            <div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-2">
              <div>
                <p class="font-bold text-slate-900">{{ activeParticipantEmployee.name }}</p>
                <p class="text-[11px] text-slate-500">
                  Tanpa Gelar: <strong>{{ activeParticipantEmployee.nameNoTitle || activeParticipantEmployee.name }}</strong>
                  · Gol: {{ activeParticipantEmployee.grade || "-" }}
                </p>
              </div>
              <div class="rounded-lg bg-[#FFF6E0] px-3 py-1.5 text-right">
                <p class="text-[10px] font-semibold uppercase text-slate-500">Jumlah Dibayarkan</p>
                <p class="text-sm font-bold text-[#7A0C1E]">
                  {{ formatRp(computeParticipantTotal(activeParticipantDetail)) }}
                </p>
              </div>
            </div>

            <!-- SPPD & Kwitansi -->
            <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
              <div>
                <label class="mb-1 block font-semibold text-slate-700">No. SPPD</label>
                <input
                  v-model="activeParticipantDetail.sppdNumber"
                  type="text"
                  :placeholder="form.assignmentNumber || 'Kosong = ikut No. ST'"
                  class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                />
              </div>
              <div>
                <label class="mb-1 block font-semibold text-slate-700">Tanggal SPPD</label>
                <DateInput
                  v-model="activeParticipantDetail.sppdDate"
                  input-class="w-full rounded border border-slate-300 bg-white py-1.5 pl-2.5 pr-7 text-xs"
                />
              </div>
              <div>
                <label class="mb-1 block font-semibold text-slate-700">No. TBK / Kwitansi</label>
                <input
                  v-model="activeParticipantDetail.tbkNumber"
                  type="text"
                  placeholder="00008"
                  class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                />
              </div>
              <div>
                <label class="mb-1 block font-semibold text-slate-700">Tanggal Bukti</label>
                <DateInput
                  v-model="activeParticipantDetail.tbkDate"
                  input-class="w-full rounded border border-slate-300 bg-white py-1.5 pl-2.5 pr-7 text-xs"
                />
              </div>
            </div>

            <!-- Biaya Dalam Daerah (Lampiran 8b) -->
            <div v-if="form.tripType === 'dalam_daerah'" class="space-y-3 border-t border-slate-100 pt-3">
              <p class="font-bold uppercase tracking-wide text-[#0E9B6B]">
                Rincian Biaya Dalam Daerah (Lampiran 8b)
              </p>
              <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
                <div>
                  <label class="mb-1 block font-semibold text-slate-700">Uang Harian / Hari (Rp)</label>
                  <input
                    v-model.number="activeParticipantDetail.dailyAllowancePerDay"
                    type="number"
                    min="0"
                    class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    @input="syncDalamDaerahDaily(activeParticipantDetail)"
                  />
                </div>
                <div>
                  <label class="mb-1 block font-semibold text-slate-700">
                    Total Uang Harian ({{ computedDurationDays ?? 1 }} hari)
                  </label>
                  <input
                    v-model.number="activeParticipantDetail.dailyAllowance"
                    type="number"
                    min="0"
                    class="w-full rounded border border-slate-300 bg-slate-50 px-2.5 py-1.5"
                  />
                </div>
                <div>
                  <label class="mb-1 block font-semibold text-slate-700">Bantuan Transport (Rp)</label>
                  <input
                    v-model.number="activeParticipantDetail.ticketTransportCost"
                    type="number"
                    min="0"
                    class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                  />
                </div>
                <div>
                  <label class="mb-1 block font-semibold text-slate-700">Biaya Lain / Kontribusi (Rp)</label>
                  <input
                    v-model.number="activeParticipantDetail.otherCost"
                    type="number"
                    min="0"
                    class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                  />
                </div>
              </div>
            </div>

            <!-- Biaya, Akomodasi & Transportasi Luar Daerah (Lampiran 8a) -->
            <template v-else>
              <div class="space-y-3 border-t border-slate-100 pt-3">
                <p class="font-bold uppercase tracking-wide text-[#7A0C1E]">
                  Rincian Biaya Luar Daerah (Lampiran 8a)
                </p>
                <div class="grid grid-cols-2 gap-3 sm:grid-cols-3">
                  <div>
                    <label class="mb-1 block font-semibold text-slate-700">Uang Harian (Rp)</label>
                    <input
                      v-model.number="activeParticipantDetail.dailyAllowance"
                      type="number"
                      min="0"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                  <div>
                    <div class="mb-1 flex items-center justify-between">
                      <label class="font-semibold text-slate-700">Transport Pswt/Kapal/Bus</label>
                      <button
                        type="button"
                        class="text-[10px] font-semibold text-[#7A0C1E] hover:underline"
                        @click="copyTicketSumToTransport(activeParticipantDetail)"
                      >
                        = Pergi+Pulang
                      </button>
                    </div>
                    <input
                      v-model.number="activeParticipantDetail.ticketTransportCost"
                      type="number"
                      min="0"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                  <div>
                    <label class="mb-1 block font-semibold text-slate-700">Taksi Bandara/Pelabuhan</label>
                    <input
                      v-model.number="activeParticipantDetail.taxiCost"
                      type="number"
                      min="0"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                  <div>
                    <label class="mb-1 block font-semibold text-slate-700">Biaya Penginapan (Rp)</label>
                    <input
                      v-model.number="activeParticipantDetail.lodgingCost"
                      type="number"
                      min="0"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                  <div>
                    <label class="mb-1 block font-semibold text-slate-700">Uang Representasi (Rp)</label>
                    <input
                      v-model.number="activeParticipantDetail.representationCost"
                      type="number"
                      min="0"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                  <div>
                    <label class="mb-1 block font-semibold text-slate-700">Sewa Kendaraan (Rp)</label>
                    <input
                      v-model.number="activeParticipantDetail.vehicleRentalCost"
                      type="number"
                      min="0"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                </div>
              </div>

              <!-- Akomodasi / Penginapan -->
              <div class="space-y-2 border-t border-slate-100 pt-3">
                <p class="font-bold uppercase tracking-wide text-slate-600">Data Akomodasi / Penginapan</p>
                <div class="grid grid-cols-2 gap-3 sm:grid-cols-5">
                  <div class="sm:col-span-2">
                    <label class="mb-1 block font-semibold text-slate-700">Nama Penginapan / Hotel</label>
                    <input
                      v-model="activeParticipantDetail.hotelName"
                      type="text"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                  <div>
                    <label class="mb-1 block font-semibold text-slate-700">No. Bill / Folio</label>
                    <input
                      v-model="activeParticipantDetail.hotelBillNumber"
                      type="text"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                  <div>
                    <label class="mb-1 block font-semibold text-slate-700">No. Kamar</label>
                    <input
                      v-model="activeParticipantDetail.hotelRoomNumber"
                      type="text"
                      class="w-full rounded border border-slate-300 px-2.5 py-1.5"
                    />
                  </div>
                  <div class="grid grid-cols-2 gap-1.5">
                    <div>
                      <label class="mb-1 block font-semibold text-slate-700">Check In</label>
                      <DateInput
                        v-model="activeParticipantDetail.hotelCheckinDate"
                        input-class="w-full rounded border border-slate-300 bg-white py-1.5 pl-1.5 pr-7 text-xs"
                      />
                    </div>
                    <div>
                      <label class="mb-1 block font-semibold text-slate-700">Check Out</label>
                      <DateInput
                        v-model="activeParticipantDetail.hotelCheckoutDate"
                        input-class="w-full rounded border border-slate-300 bg-white py-1.5 pl-1.5 pr-7 text-xs"
                      />
                    </div>
                  </div>
                </div>
              </div>

              <!-- Transportasi Berangkat & Kembali -->
              <div class="grid grid-cols-1 gap-4 border-t border-slate-100 pt-3 md:grid-cols-2">
                <div class="space-y-2 rounded-lg bg-slate-50 p-3">
                  <p class="font-bold uppercase tracking-wide text-slate-700">Transportasi Berangkat</p>
                  <div class="grid grid-cols-3 gap-2">
                    <div class="col-span-2">
                      <label class="mb-0.5 block text-[11px] font-semibold">Maskapai/Kapal/Bus</label>
                      <input v-model="activeParticipantDetail.depCarrier" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">No. Tiket</label>
                      <input v-model="activeParticipantDetail.depTicketNumber" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">No. Flight</label>
                      <input v-model="activeParticipantDetail.depFlightNumber" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">Jam</label>
                      <input v-model="activeParticipantDetail.depTime" type="text" placeholder="11.45" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">No. Kursi</label>
                      <input v-model="activeParticipantDetail.depSeatNumber" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">Tanggal</label>
                      <DateInput
                        v-model="activeParticipantDetail.depDate"
                        input-class="w-full rounded border border-slate-300 bg-white py-1 pl-1.5 pr-7 text-xs"
                      />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">Asal</label>
                      <input v-model="activeParticipantDetail.depOrigin" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">Tujuan</label>
                      <input v-model="activeParticipantDetail.depDestination" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div class="col-span-3">
                      <label class="mb-0.5 block text-[11px] font-semibold">Harga Tiket Berangkat (Rp)</label>
                      <input v-model.number="activeParticipantDetail.depPrice" type="number" min="0" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                  </div>
                </div>

                <div class="space-y-2 rounded-lg bg-slate-50 p-3">
                  <p class="font-bold uppercase tracking-wide text-slate-700">Transportasi Kembali</p>
                  <div class="grid grid-cols-3 gap-2">
                    <div class="col-span-2">
                      <label class="mb-0.5 block text-[11px] font-semibold">Maskapai/Kapal/Bus</label>
                      <input v-model="activeParticipantDetail.retCarrier" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">No. Tiket</label>
                      <input v-model="activeParticipantDetail.retTicketNumber" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">No. Flight</label>
                      <input v-model="activeParticipantDetail.retFlightNumber" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">Jam</label>
                      <input v-model="activeParticipantDetail.retTime" type="text" placeholder="09.20" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">No. Kursi</label>
                      <input v-model="activeParticipantDetail.retSeatNumber" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">Tanggal</label>
                      <DateInput
                        v-model="activeParticipantDetail.retDate"
                        input-class="w-full rounded border border-slate-300 bg-white py-1 pl-1.5 pr-7 text-xs"
                      />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">Asal</label>
                      <input v-model="activeParticipantDetail.retOrigin" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div>
                      <label class="mb-0.5 block text-[11px] font-semibold">Tujuan</label>
                      <input v-model="activeParticipantDetail.retDestination" type="text" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                    <div class="col-span-3">
                      <label class="mb-0.5 block text-[11px] font-semibold">Harga Tiket Kembali (Rp)</label>
                      <input v-model.number="activeParticipantDetail.retPrice" type="number" min="0" class="w-full rounded border border-slate-300 bg-white px-2 py-1" />
                    </div>
                  </div>
                </div>
              </div>
            </template>
          </div>
        </div>
      </div>

      <template #footer>
        <button
          type="button"
          class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
          @click="showFormModal = false"
        >
          Batal
        </button>
        <button
          type="button"
          :disabled="saving"
          class="rounded-lg bg-brand-700 px-4 py-2 text-sm font-semibold text-white hover:bg-brand-600 disabled:opacity-60"
          @click="handleSave"
        >
          {{ saving ? "Menyimpan..." : "Simpan Surat Tugas" }}
        </button>
      </template>
    </AppModal>

    <!-- Detail Modal -->
    <AppModal
      :show="showDetailModal"
      :title="`Detail Surat Tugas: ${detailTrip?.assignmentNumber ?? ''}`"
      max-width="4xl"
      @close="showDetailModal = false"
    >
      <div v-if="detailTrip" class="space-y-4 text-sm">
        <div class="grid grid-cols-2 gap-3 rounded-lg bg-slate-50 p-4 text-xs sm:grid-cols-3">
          <div>
            <p class="text-slate-500">Nomor Surat Tugas</p>
            <p class="font-semibold text-slate-900">{{ detailTrip.assignmentNumber }}</p>
          </div>
          <div>
            <p class="text-slate-500">Tanggal Surat</p>
            <p class="font-semibold text-slate-900">{{ formatDateDDMMYYYY(detailTrip.assignmentDate) }}</p>
          </div>
          <div>
            <p class="text-slate-500">Jenis Perjalanan</p>
            <StatusBadge :variant="detailTrip.tripType" class="mt-0.5" />
          </div>
          <div>
            <p class="text-slate-500">Tujuan</p>
            <p class="font-semibold text-slate-900">{{ detailTrip.destination }}</p>
          </div>
          <div>
            <p class="text-slate-500">Instansi Tujuan</p>
            <p class="font-semibold text-slate-900">{{ detailTrip.destinationInstitution || "-" }}</p>
          </div>
          <div>
            <p class="text-slate-500">Durasi</p>
            <p class="font-semibold text-slate-900">
              {{ formatDateDDMMYYYY(detailTrip.departureDate) }} s.d. {{ formatDateDDMMYYYY(detailTrip.returnDate) }} ({{ detailTrip.durationDays }} hari)
            </p>
          </div>
          <div class="col-span-2 sm:col-span-3">
            <p class="text-slate-500">Keperluan</p>
            <p class="text-slate-800">{{ detailTrip.purpose }}</p>
          </div>
        </div>

        <div>
          <h4 class="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
            Daftar Pegawai Peserta &amp; Rincian Biaya ({{ detailTrip.participants.length }})
          </h4>
          <div class="overflow-x-auto rounded-lg border border-slate-200">
            <table class="w-full text-left text-xs">
              <thead class="bg-slate-50 text-slate-500">
                <tr>
                  <th class="px-3 py-2 font-semibold">Nama</th>
                  <th class="px-3 py-2 font-semibold">No. SPPD</th>
                  <th class="px-3 py-2 font-semibold">No. TBK</th>
                  <th class="px-3 py-2 text-right font-semibold">Uang Harian</th>
                  <th class="px-3 py-2 text-right font-semibold">Transport</th>
                  <th class="px-3 py-2 text-right font-semibold">Penginapan</th>
                  <th class="px-3 py-2 text-right font-semibold">Jumlah Dibayar</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-100">
                <tr v-for="p in detailTrip.participants" :key="p.employeeId">
                  <td class="px-3 py-2">
                    <p class="font-semibold text-slate-900">{{ p.name }}</p>
                    <p class="text-[11px] text-slate-500">{{ p.nip || "-" }}</p>
                  </td>
                  <td class="px-3 py-2 text-slate-700">{{ p.sppdNumber || detailTrip.assignmentNumber }}</td>
                  <td class="px-3 py-2 text-slate-700">{{ p.tbkNumber || "-" }}</td>
                  <td class="px-3 py-2 text-right text-slate-700">{{ formatRp(p.dailyAllowance) }}</td>
                  <td class="px-3 py-2 text-right text-slate-700">
                    {{ formatRp(p.ticketTransportCost + p.taxiCost) }}
                  </td>
                  <td class="px-3 py-2 text-right text-slate-700">{{ formatRp(p.lodgingCost) }}</td>
                  <td class="px-3 py-2 text-right font-bold text-[#7A0C1E]">{{ formatRp(p.totalPaid) }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    </AppModal>
  </AppLayout>
</template>
