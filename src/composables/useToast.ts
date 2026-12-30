import { ref } from "vue";

export interface ToastItem {
  id: number;
  type: "success" | "error" | "warning" | "info";
  title: string;
  message?: string;
}

const toasts = ref<ToastItem[]>([]);
let nextId = 1;

export function useToast() {
  const push = (
    type: ToastItem["type"],
    title: string,
    message?: string,
    durationMs = 4500
  ) => {
    const id = nextId++;
    toasts.value.push({ id, type, title, message });
    if (durationMs > 0) {
      setTimeout(() => remove(id), durationMs);
    }
  };

  const remove = (id: number) => {
    toasts.value = toasts.value.filter((t) => t.id !== id);
  };

  return {
    toasts,
    remove,
    success: (title: string, message?: string) => push("success", title, message),
    error: (title: string, message?: string) => push("error", title, message, 6500),
    warning: (title: string, message?: string) => push("warning", title, message, 5500),
    info: (title: string, message?: string) => push("info", title, message),
  };
}
