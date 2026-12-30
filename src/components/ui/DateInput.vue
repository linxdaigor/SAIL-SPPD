<script setup lang="ts">
import { ref, watch } from "vue";
import { Calendar } from "lucide-vue-next";
import { formatDateDDMMYYYY, parseDDMMYYYYToISO } from "@/utils/date";

const props = withDefaults(
  defineProps<{
    modelValue: string;
    placeholder?: string;
    inputClass?: string;
  }>(),
  {
    placeholder: "DD-MM-YYYY",
    inputClass:
      "w-full rounded-lg border border-slate-300 bg-white py-2 pl-3 pr-8 text-sm focus:border-brand-700 focus:outline-none",
  }
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
  (e: "change", value: string): void;
}>();

const displayText = ref(formatDateDDMMYYYY(props.modelValue, ""));

watch(
  () => props.modelValue,
  (val) => {
    const formatted = formatDateDDMMYYYY(val, "");
    if (displayText.value !== formatted) {
      displayText.value = formatted;
    }
  }
);

function handleTextInput(e: Event) {
  const raw = (e.target as HTMLInputElement).value;
  displayText.value = raw;
  if (!raw.trim()) {
    emit("update:modelValue", "");
    emit("change", "");
    return;
  }
  const iso = parseDDMMYYYYToISO(raw);
  if (iso !== null && iso !== "") {
    emit("update:modelValue", iso);
    emit("change", iso);
  }
}

function handleTextBlur() {
  if (!displayText.value.trim()) {
    emit("update:modelValue", "");
    return;
  }
  const iso = parseDDMMYYYYToISO(displayText.value);
  if (iso !== null && iso !== "") {
    displayText.value = formatDateDDMMYYYY(iso, "");
    if (iso !== props.modelValue) {
      emit("update:modelValue", iso);
      emit("change", iso);
    }
  } else {
    // Revert invalid input back to valid modelValue
    displayText.value = formatDateDDMMYYYY(props.modelValue, "");
  }
}

function handleNativePickerChange(e: Event) {
  const iso = (e.target as HTMLInputElement).value;
  displayText.value = formatDateDDMMYYYY(iso, "");
  emit("update:modelValue", iso);
  emit("change", iso);
}
</script>

<template>
  <div class="relative flex items-center">
    <input
      :value="displayText"
      type="text"
      inputmode="numeric"
      maxlength="10"
      :placeholder="placeholder"
      :class="inputClass"
      @input="handleTextInput"
      @blur="handleTextBlur"
    />
    <div
      class="absolute right-1.5 flex h-6 w-6 items-center justify-center rounded text-slate-400 hover:bg-slate-100 hover:text-slate-600"
      title="Pilih dari kalender"
    >
      <Calendar class="pointer-events-none h-3.5 w-3.5" />
      <input
        :value="modelValue"
        type="date"
        tabindex="-1"
        class="absolute inset-0 h-full w-full cursor-pointer opacity-0"
        @change="handleNativePickerChange"
      />
    </div>
  </div>
</template>
