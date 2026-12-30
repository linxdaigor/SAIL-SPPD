import { invoke } from "@tauri-apps/api/core";
import type {
  ActivityLogItem,
  AppPathsInfo,
  BackupInfo,
  BackupValidationResult,
  BpkLampiranReportData,
  DashboardSummary,
  Department,
  DepartmentInput,
  Employee,
  EmployeeInput,
  EmployeeTripHistoryItem,
  ExcelSheetPreview,
  ExcelWorkbookInfo,
  ExportResult,
  ImportCommitResult,
  ImportPreviewResult,
  OfficialTrip,
  OfficialTripDetail,
  OpdSettings,
  ReportFilter,
  ReportTableData,
  RestoreResult,
  SaveTripResult,
  TripEvidenceItem,
  TripInput,
  TripOverlapWarning,
  UploadEvidenceInput,
  EvidencePdfPayload,
  PdfFileInspection,
  UserInfo,
} from "@/types";

export function extractErrorMessage(err: unknown): string {
  if (typeof err === "string") return err;
  if (err && typeof err === "object") {
    const obj = err as Record<string, unknown>;
    if (typeof obj.message === "string") return obj.message;
  }
  return "Terjadi kesalahan yang tidak diketahui";
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    throw new Error(extractErrorMessage(err));
  }
}

export const api = {
  // Auth & Settings
  login: (username: string, password: string) =>
    call<UserInfo>("login", { input: { username, password } }),
  logout: () => call<void>("logout"),
  getCurrentUser: () => call<UserInfo | null>("get_current_user"),
  changePassword: (currentPassword: string, newPassword: string) =>
    call<void>("change_password", { input: { currentPassword, newPassword } }),
  updateProfile: (username: string, fullName: string) =>
    call<UserInfo>("update_profile", { input: { username, fullName } }),
  getOpdSettings: () => call<OpdSettings>("get_opd_settings"),
  updateOpdSettings: (input: {
    opdName: string;
    opdShortName: string;
    address: string;
    city: string;
    phone: string;
    email: string;
    signerName: string;
    signerNip: string;
    signerTitle: string;
    lraLuarDaerah: number;
    lraDalamDaerah: number;
  }) => call<OpdSettings>("update_opd_settings", { input }),
  uploadOpdLogo: (sourcePath: string) =>
    call<OpdSettings>("upload_opd_logo", { sourcePath }),
  removeOpdLogo: () => call<OpdSettings>("remove_opd_logo"),
  listActivityLogs: (limit = 50) =>
    call<ActivityLogItem[]>("list_activity_logs", { limit }),
  getAppPathsInfo: () => call<AppPathsInfo>("get_app_paths_info"),

  // Departments
  listDepartments: (filter?: { search?: string; activeOnly?: boolean }) =>
    call<Department[]>("list_departments", { filter }),
  createDepartment: (input: DepartmentInput) =>
    call<Department>("create_department", { input }),
  updateDepartment: (id: number, input: DepartmentInput) =>
    call<Department>("update_department", { id, input }),
  toggleDepartmentStatus: (id: number, isActive: boolean) =>
    call<Department>("toggle_department_status", { id, isActive }),

  // Employees
  listEmployees: (filter?: {
    search?: string;
    departmentId?: number | null;
    activeOnly?: boolean;
  }) => call<Employee[]>("list_employees", { filter }),
  getEmployee: (id: number) => call<Employee>("get_employee", { id }),
  createEmployee: (input: EmployeeInput) =>
    call<Employee>("create_employee", { input }),
  updateEmployee: (id: number, input: EmployeeInput) =>
    call<Employee>("update_employee", { id, input }),
  toggleEmployeeStatus: (id: number, isActive: boolean) =>
    call<Employee>("toggle_employee_status", { id, isActive }),
  getEmployeeTripHistory: (employeeId: number) =>
    call<EmployeeTripHistoryItem[]>("get_employee_trip_history", { employeeId }),

  // Official Trips
  listTrips: (filter?: {
    search?: string;
    tripType?: string;
    departmentId?: number | null;
    employeeId?: number | null;
    year?: number | null;
    startDate?: string | null;
    endDate?: string | null;
    includeDeleted?: boolean;
  }) => call<OfficialTrip[]>("list_trips", { filter }),
  getTripDetail: (id: number) => call<OfficialTripDetail>("get_trip_detail", { id }),
  checkTripOverlaps: (input: {
    excludeTripId?: number | null;
    departureDate: string;
    returnDate: string;
    participantIds: number[];
  }) => call<TripOverlapWarning[]>("check_trip_overlaps", { input }),
  createTrip: (input: TripInput) => call<SaveTripResult>("create_trip", { input }),
  updateTrip: (id: number, input: TripInput) =>
    call<SaveTripResult>("update_trip", { id, input }),
  softDeleteTrip: (id: number) => call<void>("soft_delete_trip", { id }),
  restoreDeletedTrip: (id: number) =>
    call<OfficialTripDetail>("restore_deleted_trip", { id }),

  // Dashboard
  getDashboardSummary: (year?: number, employeeId?: number | null) =>
    call<DashboardSummary>("get_dashboard_summary", {
      year,
      employeeId: employeeId ?? null,
    }),

  // Reports & Export
  previewReport: (filter: ReportFilter) =>
    call<ReportTableData>("preview_report", { filter }),
  previewBpkReport: (filter: ReportFilter) =>
    call<BpkLampiranReportData>("preview_bpk_report", { filter }),
  exportReport: (filter: ReportFilter, format: string, destPath: string) =>
    call<ExportResult>("export_report", { filter, format, destPath }),

  // Import Excel
  inspectExcel: (filePath: string) =>
    call<ExcelWorkbookInfo>("inspect_excel", { filePath }),
  previewExcelSheet: (filePath: string, sheetName: string) =>
    call<ExcelSheetPreview>("preview_excel_sheet", { filePath, sheetName }),
  previewImport: (
    filePath: string,
    config: {
      mode: string;
      sheetName: string;
      mapping: Record<string, string | null>;
      resolutions?: Record<string, number>;
    }
  ) => call<ImportPreviewResult>("preview_import", { filePath, config }),
  commitImport: (
    filePath: string,
    config: {
      mode: string;
      sheetName: string;
      mapping: Record<string, string | null>;
      resolutions?: Record<string, number>;
    }
  ) => call<ImportCommitResult>("commit_import", { filePath, config }),
  generateImportTemplate: (mode: string, destPath: string) =>
    call<string>("generate_import_template", { mode, destPath }),

  // Evidence PDF
  inspectEvidencePdf: (sourcePath: string) =>
    call<PdfFileInspection>("inspect_evidence_pdf", { sourcePath }),
  listEvidences: (filter?: { search?: string; tripId?: number | null }) =>
    call<TripEvidenceItem[]>("list_evidences", {
      search: filter?.search ?? null,
      tripId: filter?.tripId ?? null,
    }),
  uploadEvidence: (input: UploadEvidenceInput) =>
    call<TripEvidenceItem>("upload_evidence", { input }),
  getEvidencePdfData: (id: number) =>
    call<EvidencePdfPayload>("get_evidence_pdf_data", { id }),
  exportEvidenceCopy: (id: number, destPath: string) =>
    call<string>("export_evidence_copy", { id, destPath }),
  deleteEvidence: (id: number) => call<void>("delete_evidence", { id }),

  // Backup & Restore
  createBackup: (destPath?: string) =>
    call<BackupInfo>("create_backup", { destPath: destPath ?? null }),
  listBackups: () => call<BackupInfo[]>("list_backups"),
  validateBackup: (filePath: string) =>
    call<BackupValidationResult>("validate_backup", { filePath }),
  restoreBackup: (filePath: string) =>
    call<RestoreResult>("restore_backup", { filePath }),
};
