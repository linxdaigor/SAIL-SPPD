import { ref } from "vue";
import { api } from "@/services/api";
import type { OpdSettings, UserInfo } from "@/types";

const currentUser = ref<UserInfo | null>(null);
const opdSettings = ref<OpdSettings | null>(null);
const initialized = ref(false);

export function useAuth() {
  const initSession = async () => {
    if (initialized.value) return;
    try {
      const [user, opd] = await Promise.all([
        api.getCurrentUser(),
        api.getOpdSettings(),
      ]);
      currentUser.value = user;
      opdSettings.value = opd;
    } finally {
      initialized.value = true;
    }
  };

  const refreshOpdSettings = async () => {
    opdSettings.value = await api.getOpdSettings();
  };

  const login = async (username: string, password: string) => {
    const user = await api.login(username, password);
    currentUser.value = user;
    opdSettings.value = await api.getOpdSettings();
    return user;
  };

  const logout = async () => {
    await api.logout();
    currentUser.value = null;
  };

  return {
    currentUser,
    opdSettings,
    initialized,
    initSession,
    refreshOpdSettings,
    login,
    logout,
  };
}
