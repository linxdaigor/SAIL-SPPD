<script setup lang="ts">
import { ref } from "vue";
import { useRouter } from "vue-router";
import { Lock, User } from "lucide-vue-next";
import appIcon from "@/assets/brand/app-icon.png";
import maskotMengarsipkan from "@/assets/brand/maskot-mengarsipkan.png";
import { useAuth } from "@/composables/useAuth";
import { useToast } from "@/composables/useToast";
import { extractErrorMessage } from "@/services/api";

const router = useRouter();
const { login, opdSettings } = useAuth();
const toast = useToast();

const username = ref("admin");
const password = ref("");
const loading = ref(false);
const errorMsg = ref("");

async function handleSubmit() {
  errorMsg.value = "";
  if (!username.value.trim() || !password.value) {
    errorMsg.value = "Username dan password wajib diisi.";
    return;
  }
  loading.value = true;
  try {
    await login(username.value.trim(), password.value);
    toast.success("Berhasil masuk", "Selamat datang di SAIL-SPPD BKAD.");
    await router.push("/");
  } catch (err) {
    errorMsg.value = extractErrorMessage(err);
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center bg-gradient-to-br from-[#4c0713] via-[#7A0C1E] to-[#2e030a] p-6">
    <div class="grid w-full max-w-4xl overflow-hidden rounded-2xl bg-white shadow-2xl ring-1 ring-[#E8C766]/40 md:grid-cols-5">
      <!-- Brand / Mascot Panel -->
      <div class="hidden flex-col justify-between bg-gradient-to-b from-[#FFF6E0] to-[#f8ebd0] p-7 text-slate-900 md:col-span-2 md:flex border-r border-[#C9A227]/30">
        <div class="flex items-center gap-3">
          <img :src="appIcon" alt="Logo SAIL-SPPD" class="h-12 w-12 rounded-xl shadow-sm" />
          <div>
            <p class="text-base font-extrabold tracking-wide text-[#7A0C1E]">SAIL-SPPD</p>
            <p class="text-[11px] font-medium text-slate-600">
              Sistem Arsip &amp; Informasi Laporan SPPD
            </p>
          </div>
        </div>

        <div class="my-4 flex justify-center">
          <img
            :src="maskotMengarsipkan"
            alt="Maskot SAIL-SPPD"
            class="h-56 w-auto object-contain drop-shadow-md"
          />
        </div>

        <div class="rounded-xl border border-[#C9A227]/40 bg-white/80 p-3.5 text-center">
          <p class="text-xs font-semibold italic text-[#7A0C1E]">
            “Arsip rapi, perjalanan dinas tertib, laporan pun jernih.”
          </p>
          <p class="mt-1 text-[10px] font-medium uppercase tracking-wider text-slate-500">
            {{ opdSettings?.opdName || "BKAD Kota Tanjungpinang" }}
          </p>
        </div>
      </div>

      <!-- Login Form -->
      <div class="p-8 md:col-span-3 flex flex-col justify-center">
        <div class="flex flex-col items-center text-center md:items-start md:text-left">
          <img
            :src="opdSettings?.logoDataUrl || appIcon"
            alt="Logo OPD"
            class="mb-3 h-12 w-12 rounded-xl object-contain md:hidden"
          />
          <h1 class="text-xl font-bold text-slate-900">Masuk Operator</h1>
          <p class="mt-1 text-xs text-slate-500">
            {{ opdSettings?.opdName || "Badan Keuangan dan Aset Daerah (BKAD)" }}
          </p>
        </div>

        <form class="mt-6 space-y-4" @submit.prevent="handleSubmit">
          <div
            v-if="errorMsg"
            class="rounded-lg border border-rose-200 bg-rose-50 px-3.5 py-2.5 text-xs font-medium text-rose-700"
          >
            {{ errorMsg }}
          </div>

          <div>
            <label class="mb-1.5 block text-xs font-semibold text-slate-700">Username Operator</label>
            <div class="relative">
              <User class="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-slate-400" />
              <input
                v-model="username"
                type="text"
                autocomplete="username"
                class="w-full rounded-lg border border-slate-300 py-2 pl-9 pr-3 text-sm focus:border-[#7A0C1E] focus:outline-none focus:ring-2 focus:ring-[#7A0C1E]/15"
                placeholder="admin"
              />
            </div>
          </div>

          <div>
            <label class="mb-1.5 block text-xs font-semibold text-slate-700">Password</label>
            <div class="relative">
              <Lock class="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-slate-400" />
              <input
                v-model="password"
                type="password"
                autocomplete="current-password"
                class="w-full rounded-lg border border-slate-300 py-2 pl-9 pr-3 text-sm focus:border-[#7A0C1E] focus:outline-none focus:ring-2 focus:ring-[#7A0C1E]/15"
                placeholder="Masukkan password"
              />
            </div>
          </div>

          <button
            type="submit"
            :disabled="loading"
            class="w-full rounded-lg bg-[#7A0C1E] px-4 py-2.5 text-sm font-semibold text-white shadow-sm hover:bg-[#B3122E] disabled:opacity-60"
          >
            {{ loading ? "Memverifikasi..." : "Masuk ke Aplikasi" }}
          </button>
        </form>

        <div class="mt-6 rounded-lg border border-[#C9A227]/30 bg-[#FFF6E0]/70 p-3 text-center text-[11px] text-slate-600">
          Login awal default: <span class="font-semibold text-[#7A0C1E]">admin</span> /
          <span class="font-semibold text-[#7A0C1E]">admin123</span>. Segera ubah password di menu Pengaturan.
        </div>
      </div>
    </div>
  </div>
</template>
