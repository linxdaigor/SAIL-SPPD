/**
 * Format an ISO date (YYYY-MM-DD or YYYY-MM-DDTHH:MM:SS) to DD-MM-YYYY.
 */
export function formatDateDDMMYYYY(
  value?: string | null,
  emptyText = "-"
): string {
  const raw = (value ?? "").trim();
  if (!raw || raw.toLowerCase() === "null") return emptyText;

  // Handle YYYY-MM-DD (optionally followed by T... or space...)
  const isoMatch = raw.match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (isoMatch) {
    return `${isoMatch[3]}-${isoMatch[2]}-${isoMatch[1]}`;
  }

  // Handle DD/MM/YYYY or DD-MM-YYYY
  const dmyMatch = raw.match(/^(\d{2})[/-](\d{2})[/-](\d{4})$/);
  if (dmyMatch) {
    return `${dmyMatch[1]}-${dmyMatch[2]}-${dmyMatch[3]}`;
  }

  // Handle DD/MM/YY
  const dmyShortMatch = raw.match(/^(\d{2})[/-](\d{2})[/-](\d{2})$/);
  if (dmyShortMatch) {
    return `${dmyShortMatch[1]}-${dmyShortMatch[2]}-20${dmyShortMatch[3]}`;
  }

  return raw;
}

/**
 * Format an ISO datetime string to "DD-MM-YYYY HH:MM".
 */
export function formatDateTimeDDMMYYYY(
  value?: string | null,
  emptyText = "-"
): string {
  const raw = (value ?? "").trim();
  if (!raw) return emptyText;

  const dtMatch = raw.match(/^(\d{4})-(\d{2})-(\d{2})[T ](\d{2}):(\d{2})/);
  if (dtMatch) {
    return `${dtMatch[3]}-${dtMatch[2]}-${dtMatch[1]} ${dtMatch[4]}:${dtMatch[5]}`;
  }

  return formatDateDDMMYYYY(raw, emptyText);
}

/**
 * Parse DD-MM-YYYY (or DD/MM/YYYY or YYYY-MM-DD) into ISO YYYY-MM-DD.
 * Returns null if invalid or empty.
 */
export function parseDDMMYYYYToISO(input: string): string | null {
  const raw = input.trim();
  if (!raw) return "";

  const dmy = raw.match(/^(\d{1,2})[/-](\d{1,2})[/-](\d{4})$/);
  if (dmy) {
    const day = Number(dmy[1]);
    const month = Number(dmy[2]);
    const year = Number(dmy[3]);
    const d = new Date(year, month - 1, day);
    if (
      d.getFullYear() === year &&
      d.getMonth() === month - 1 &&
      d.getDate() === day
    ) {
      return `${String(year).padStart(4, "0")}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
    }
    return null;
  }

  const iso = raw.match(/^(\d{4})-(\d{2})-(\d{2})$/);
  if (iso) {
    const year = Number(iso[1]);
    const month = Number(iso[2]);
    const day = Number(iso[3]);
    const d = new Date(year, month - 1, day);
    if (
      d.getFullYear() === year &&
      d.getMonth() === month - 1 &&
      d.getDate() === day
    ) {
      return raw;
    }
    return null;
  }

  return null;
}

/**
 * Trip year filter options starting from 2026 up to current year.
 */
export function getTripYearOptions(now: Date = new Date()): number[] {
  const startYear = 2026;
  const maxYear = Math.max(startYear, now.getFullYear());
  const years: number[] = [];
  for (let y = maxYear; y >= startYear; y--) {
    years.push(y);
  }
  return years;
}
