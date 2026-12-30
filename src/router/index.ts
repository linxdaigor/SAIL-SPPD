import { createRouter, createWebHashHistory } from "vue-router";
import { useAuth } from "@/composables/useAuth";
import LoginPage from "@/pages/Auth/LoginPage.vue";
import DashboardPage from "@/pages/Dashboard/DashboardPage.vue";
import TripsPage from "@/pages/Trips/TripsPage.vue";
import EmployeesPage from "@/pages/Employees/EmployeesPage.vue";
import DepartmentsPage from "@/pages/Departments/DepartmentsPage.vue";
import ReportsPage from "@/pages/Reports/ReportsPage.vue";
import ImportsPage from "@/pages/Imports/ImportsPage.vue";
import EvidencePage from "@/pages/Evidence/EvidencePage.vue";
import SettingsPage from "@/pages/Settings/SettingsPage.vue";

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/login", name: "login", component: LoginPage, meta: { public: true } },
    { path: "/", name: "dashboard", component: DashboardPage },
    { path: "/trips", name: "trips", component: TripsPage },
    { path: "/employees", name: "employees", component: EmployeesPage },
    { path: "/departments", name: "departments", component: DepartmentsPage },
    { path: "/reports", name: "reports", component: ReportsPage },
    { path: "/imports", name: "imports", component: ImportsPage },
    { path: "/evidences", name: "evidences", component: EvidencePage },
    { path: "/settings", name: "settings", component: SettingsPage },
  ],
});

router.beforeEach(async (to) => {
  const { currentUser, initSession } = useAuth();
  await initSession();

  if (!to.meta.public && !currentUser.value) {
    return "/login";
  }
  if (to.path === "/login" && currentUser.value) {
    return "/";
  }
  return true;
});

export default router;
