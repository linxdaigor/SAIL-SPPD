<script setup lang="ts">
import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  LayoutDashboard,
  FileText,
  Users,
  Building2,
  BarChart3,
  FileSpreadsheet,
  FileUp,
  Settings,
  LogOut,
} from "lucide-vue-next";
import appIcon from "@/assets/brand/app-icon.png";
import { useAuth } from "@/composables/useAuth";
import { useToast } from "@/composables/useToast";

const route = useRoute();
const router = useRouter();
const { currentUser, opdSettings, logout } = useAuth();
const toast = useToast();

const navItems = [
  { to: "/", label: "Dashboard", icon: LayoutDashboard },
  { to: "/trips", label: "Surat Tugas", icon: FileText },
  { to: "/employees", label: "Pegawai", icon: Users },
  { to: "/departments", label: "Bidang", icon: Building2 },
  { to: "/reports", label: "Laporan & Ekspor", icon: BarChart3 },
  { to: "/imports", label: "Impor Excel", icon: FileSpreadsheet },
  { to: "/evidences", label: "Upload Evidence", icon: FileUp },
  { to: "/settings", label: "Pengaturan & Backup", icon: Settings },
];

const pageTitle = computed(() => {
  const found = navItems.find((item) => item.to === route.path);
  return found?.label ?? "SAIL-SPPD BKAD";
});

async function handleLogout() {
  await logout();
  toast.info("Keluar", "Sesi operator telah diakhiri.");
  await router.push("/login");
}
</script>

<template>
  <div class="flex h-screen overflow-hidden bg-[#faf8f5]">
    <!-- Sidebar (Deep Crimson + Gold) -->
    <aside class="flex w-64 shrink-0 flex-col bg-gradient-to-b from-[#7A0C1E] via-[#5e0817] to-[#3d040e] text-[#FFF6E0] shadow-xl">
      <div class="flex items-center gap-3 border-b border-[#C9A227]/30 px-5 py-4">
        <div
          class="flex h-11 w-11 shrink-0 items-center justify-center overflow-hidden rounded-xl bg-white/10 ring-1 ring-[#E8C766]/50"
        >
          <img
            :src="opdSettings?.logoDataUrl || appIcon"
            alt="Logo SAIL-SPPD"
            class="h-full w-full object-contain p-0.5"
          />
        </div>
        <div class="min-w-0">
          <p class="truncate text-sm font-bold tracking-wide text-[#FFF6E0]">
            SAIL-SPPD
          </p>
          <p class="truncate text-[11px] font-medium text-[#E8C766]">
            {{ opdSettings?.opdShortName || "BKAD" }} · Offline Desktop
          </p>
        </div>
      </div>

      <nav class="flex-1 space-y-1 overflow-y-auto px-3 py-4">
        <router-link
          v-for="item in navItems"
          :key="item.to"
          :to="item.to"
          class="flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition-all"
          :class="
            route.path === item.to
              ? 'bg-[#B3122E] text-white shadow-sm ring-1 ring-[#E8C766]/60'
              : 'text-[#FFF6E0]/80 hover:bg-white/10 hover:text-white'
          "
        >
          <component
            :is="item.icon"
            class="h-4 w-4 shrink-0"
            :class="route.path === item.to ? 'text-[#E8C766]' : 'text-[#FFF6E0]/70'"
          />
          <span>{{ item.label }}</span>
        </router-link>
      </nav>

      <div class="border-t border-[#C9A227]/30 bg-black/15 p-4">
        <div class="flex items-center justify-between gap-2">
          <div class="min-w-0">
            <p class="truncate text-sm font-semibold text-white">
              {{ currentUser?.fullName }}
            </p>
            <p class="truncate text-xs text-[#E8C766]/90">
              @{{ currentUser?.username }}
            </p>
          </div>
          <button
            type="button"
            title="Keluar"
            class="rounded-lg p-2 text-[#FFF6E0]/70 hover:bg-white/10 hover:text-white"
            @click="handleLogout"
          >
            <LogOut class="h-4 w-4" />
          </button>
        </div>
      </div>
    </aside>

    <!-- Main Content -->
    <div class="flex min-w-0 flex-1 flex-col overflow-hidden">
      <header
        class="flex h-14 shrink-0 items-center justify-between border-b border-[#C9A227]/25 bg-white px-6"
      >
        <div class="flex items-center gap-2.5">
          <span class="h-5 w-1 rounded-full bg-[#7A0C1E]" />
          <h1 class="text-base font-semibold text-slate-900">{{ pageTitle }}</h1>
        </div>
        <div class="flex items-center gap-3 text-xs text-slate-500">
          <span class="rounded-full bg-[#0E9B6B]/10 px-2.5 py-1 font-semibold text-[#0E9B6B] ring-1 ring-[#0E9B6B]/25">
            Mode Lokal SQLite
          </span>
          <span class="hidden sm:inline font-medium text-slate-700">
            {{ opdSettings?.opdName }}
          </span>
        </div>
      </header>

      <main class="flex-1 overflow-y-auto p-6">
        <slot />
      </main>
    </div>
  </div>
</template>
