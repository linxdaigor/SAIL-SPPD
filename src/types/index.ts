export interface UserInfo {
  id: number;
  username: string;
  fullName: string;
  role: string;
  isActive: boolean;
}

export interface OpdSettings {
  opdName: string;
  opdShortName: string;
  address: string;
  city: string;
  phone: string;
  email: string;
  logoPath: string | null;
  logoDataUrl: string | null;
  signerName: string;
  signerNip: string;
  signerTitle: string;
  lraLuarDaerah: number;
  lraDalamDaerah: number;
  updatedAt: string;
}

export interface AppPathsInfo {
  baseDir: string;
  dbPath: string;
  backupsDir: string;
  exportsDir: string;
}

export interface ActivityLogItem {
  id: number;
  userId: number | null;
  username: string | null;
  action: string;
  entityType: string;
  entityId: number | null;
  description: string;
  createdAt: string;
}

export interface Department {
  id: number;
  name: string;
  description: string;
  isActive: boolean;
  employeeCount: number;
  createdAt: string;
  updatedAt: string;
}

export interface DepartmentInput {
  name: string;
  description: string;
  isActive: boolean;
}

export interface Employee {
  id: number;
  nip: string | null;
  name: string;
  nameNoTitle: string;
  position: string;
  rank: string;
  grade: string;
  departmentId: number | null;
  departmentName: string | null;
  isActive: boolean;
  tripCount: number;
  dalamDaerahCount: number;
  luarDaerahCount: number;
  totalDays: number;
  createdAt: string;
  updatedAt: string;
}

export interface EmployeeInput {
  nip: string | null;
  name: string;
  nameNoTitle: string;
  position: string;
  rank: string;
  grade: string;
  departmentId: number | null;
  isActive: boolean;
}

export interface EmployeeTripHistoryItem {
  tripId: number;
  assignmentNumber: string;
  assignmentDate: string;
  tripType: "dalam_daerah" | "luar_daerah";
  destination: string;
  purpose: string;
  departureDate: string;
  returnDate: string;
  durationDays: number;
}

export interface TripParticipantDetailInput {
  employeeId: number;
  sppdNumber: string;
  sppdDate: string;
  tbkNumber: string;
  tbkDate: string;
  dailyAllowancePerDay: number;
  dailyAllowance: number;
  ticketTransportCost: number;
  taxiCost: number;
  lodgingCost: number;
  representationCost: number;
  vehicleRentalCost: number;
  otherCost: number;
  hotelName: string;
  hotelBillNumber: string;
  hotelRoomNumber: string;
  hotelCheckinDate: string;
  hotelCheckoutDate: string;
  depCarrier: string;
  depTicketNumber: string;
  depFlightNumber: string;
  depTime: string;
  depSeatNumber: string;
  depDate: string;
  depOrigin: string;
  depDestination: string;
  depPrice: number;
  retCarrier: string;
  retTicketNumber: string;
  retFlightNumber: string;
  retTime: string;
  retSeatNumber: string;
  retDate: string;
  retOrigin: string;
  retDestination: string;
  retPrice: number;
}

export interface TripParticipantInfo extends TripParticipantDetailInput {
  nip: string | null;
  name: string;
  nameNoTitle: string;
  position: string;
  grade: string;
  departmentName: string | null;
  isActive: boolean;
  totalPaid: number;
}

export interface OfficialTrip {
  id: number;
  assignmentNumber: string;
  assignmentDate: string;
  tripType: "dalam_daerah" | "luar_daerah";
  destination: string;
  destinationInstitution: string;
  purpose: string;
  departureDate: string;
  returnDate: string;
  durationDays: number;
  notes: string;
  participantCount: number;
  participantNames: string[];
  totalCost: number;
  deletedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface OfficialTripDetail {
  id: number;
  assignmentNumber: string;
  assignmentDate: string;
  tripType: "dalam_daerah" | "luar_daerah";
  destination: string;
  destinationInstitution: string;
  purpose: string;
  departureDate: string;
  returnDate: string;
  durationDays: number;
  notes: string;
  participants: TripParticipantInfo[];
  deletedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface TripInput {
  assignmentNumber: string;
  assignmentDate: string;
  tripType: "dalam_daerah" | "luar_daerah";
  destination: string;
  destinationInstitution: string;
  purpose: string;
  departureDate: string;
  returnDate: string;
  notes: string;
  participantIds: number[];
  participantDetails: TripParticipantDetailInput[];
}

export interface TripOverlapWarning {
  employeeId: number;
  employeeName: string;
  conflictingTripId: number;
  conflictingAssignmentNumber: string;
  conflictingDestination: string;
  conflictingDepartureDate: string;
  conflictingReturnDate: string;
}

export interface SaveTripResult {
  trip: OfficialTripDetail;
  overlapWarnings: TripOverlapWarning[];
}

export interface MonthlyTripStat {
  month: number;
  label: string;
  totalTrips: number;
  dalamDaerah: number;
  luarDaerah: number;
  totalParticipations: number;
}

export interface TopEmployeeStat {
  employeeId: number;
  nip: string | null;
  name: string;
  position: string;
  departmentName: string | null;
  tripCount: number;
  dalamDaerahCount: number;
  luarDaerahCount: number;
  totalDays: number;
}

export interface DepartmentStat {
  departmentId: number | null;
  departmentName: string;
  activeEmployees: number;
  participations: number;
  dalamDaerahCount: number;
  luarDaerahCount: number;
  totalDays: number;
}

export interface EmployeeTripRecapStat {
  employeeId: number;
  nip: string | null;
  name: string;
  position: string;
  departmentName: string | null;
  isActive: boolean;
  dalamDaerahCount: number;
  luarDaerahCount: number;
  totalTrips: number;
}

export interface RecentTripItem {
  id: number;
  assignmentNumber: string;
  assignmentDate: string;
  tripType: string;
  destination: string;
  departureDate: string;
  returnDate: string;
  durationDays: number;
  participantCount: number;
}

export interface DashboardSummary {
  year: number;
  employeeId: number | null;
  activeEmployees: number;
  totalTrips: number;
  totalParticipations: number;
  totalEmployeeDays: number;
  currentYearTrips: number;
  typeBreakdown: {
    dalamDaerah: number;
    luarDaerah: number;
  };
  monthlyStats: MonthlyTripStat[];
  topEmployees: TopEmployeeStat[];
  employeeRecap: EmployeeTripRecapStat[];
  departmentStats: DepartmentStat[];
  recentTrips: RecentTripItem[];
}

export interface ReportFilter {
  reportType: string;
  year?: number | null;
  tripType?: string | null;
  employeeId?: number | null;
  departmentId?: number | null;
  startDate?: string | null;
  endDate?: string | null;
}

export interface ReportTableData {
  title: string;
  periodLabel: string;
  columns: string[];
  rows: string[][];
  totalRows: number;
  dalamDaerahTotal: number;
  luarDaerahTotal: number;
  totalTripsSummary: number;
}

export interface BpkLampiran8aRow {
  no: number;
  nameNoTitle: string;
  nip: string;
  position: string;
  grade: string;
  purpose: string;
  departmentName: string;
  sppdNumber: string;
  sppdDate: string;
  destination: string;
  destinationInstitution: string;
  departureDate: string;
  returnDate: string;
  durationDays: number;
  tbkNumber: string;
  tbkDate: string;
  totalPaid: number;
  dailyAllowance: number;
  ticketTransportCost: number;
  taxiCost: number;
  lodgingCost: number;
  representationCost: number;
  vehicleRentalCost: number;
  hotelName: string;
  hotelBillNumber: string;
  hotelRoomNumber: string;
  hotelCheckinDate: string;
  hotelCheckoutDate: string;
  depCarrier: string;
  depTicketNumber: string;
  depFlightNumber: string;
  depTime: string;
  depSeatNumber: string;
  depDate: string;
  depOrigin: string;
  depDestination: string;
  depPrice: number;
  retCarrier: string;
  retTicketNumber: string;
  retFlightNumber: string;
  retTime: string;
  retSeatNumber: string;
  retDate: string;
  retOrigin: string;
  retDestination: string;
  retPrice: number;
}

export interface BpkLampiran8bRow {
  no: number;
  nameNoTitle: string;
  nip: string;
  position: string;
  grade: string;
  purpose: string;
  sppdNumber: string;
  sppdDate: string;
  destination: string;
  departureDate: string;
  returnDate: string;
  durationDays: number;
  tbkNumber: string;
  tbkDate: string;
  totalPaid: number;
  dailyAllowancePerDay: number;
  dailyAllowance: number;
  ticketTransportCost: number;
  otherCost: number;
}

export interface BpkLampiranReportData {
  yearLabel: string;
  opdName: string;
  periodLabel: string;
  luarDaerahRows: BpkLampiran8aRow[];
  luarDaerahTotal: number;
  lraLuarDaerah: number;
  selisihLuarDaerah: number;
  dalamDaerahRows: BpkLampiran8bRow[];
  dalamDaerahTotal: number;
  lraDalamDaerah: number;
  selisihDalamDaerah: number;
}

export interface ExportResult {
  filePath: string;
  extraPaths: string[];
  format: string;
  rowCount: number;
}

export interface ExcelWorkbookInfo {
  filePath: string;
  sheetNames: string[];
}

export interface ExcelSheetPreview {
  sheetName: string;
  headers: string[];
  sampleRows: string[][];
  totalRows: number;
}

export interface ImportRowError {
  rowNumber: number;
  field: string;
  message: string;
}

export interface AmbiguousCandidate {
  employeeId: number;
  name: string;
  nip: string | null;
  position: string;
  departmentName: string | null;
}

export interface AmbiguousEmployeeMatch {
  rowNumber: number;
  inputName: string;
  candidates: AmbiguousCandidate[];
}

export interface ImportPreviewItem {
  rowNumber: number;
  summary: string;
  status: "valid" | "error" | "ambiguous";
}

export interface ImportPreviewResult {
  mode: string;
  totalRows: number;
  validCount: number;
  errorCount: number;
  ambiguousCount: number;
  previewItems: ImportPreviewItem[];
  errors: ImportRowError[];
  ambiguousMatches: AmbiguousEmployeeMatch[];
  groupedTripCount: number;
}

export interface ImportCommitResult {
  mode: string;
  importedCount: number;
  participantLinksCreated: number;
  errorReportPath: string | null;
}

export interface BackupInfo {
  filePath: string;
  fileName: string;
  sizeBytes: number;
  createdAt: string;
}

export interface BackupValidationResult {
  valid: boolean;
  filePath: string;
  sizeBytes: number;
  employeeCount: number;
  departmentCount: number;
  tripCount: number;
  message: string;
}

export interface RestoreResult {
  restoredFrom: string;
  safetyBackupPath: string;
  employeeCount: number;
  tripCount: number;
}

export interface TripEvidenceItem {
  id: number;
  officialTripId: number | null;
  assignmentNumber: string | null;
  destination: string | null;
  departureDate: string | null;
  returnDate: string | null;
  title: string;
  originalFileName: string;
  fileSizeBytes: number;
  notes: string;
  uploadedByName: string | null;
  createdAt: string;
}

export interface UploadEvidenceInput {
  officialTripId: number | null;
  title: string;
  sourcePath: string;
  notes: string;
}

export interface EvidencePdfPayload {
  id: number;
  title: string;
  originalFileName: string;
  fileSizeBytes: number;
  dataBase64: string;
}

export interface PdfFileInspection {
  fileName: string;
  fileSizeBytes: number;
}
