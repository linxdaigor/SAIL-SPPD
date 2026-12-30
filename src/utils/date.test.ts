import { describe, expect, it } from "vitest";
import {
  formatDateDDMMYYYY,
  formatDateTimeDDMMYYYY,
  getTripYearOptions,
  parseDDMMYYYYToISO,
} from "./date";

describe("date utils", () => {
  it("formats ISO dates to DD-MM-YYYY", () => {
    expect(formatDateDDMMYYYY("2026-12-30")).toBe("30-12-2026");
    expect(formatDateDDMMYYYY("2026-01-05T14:20:00")).toBe("05-01-2026");
    expect(formatDateDDMMYYYY("")).toBe("-");
    expect(formatDateDDMMYYYY("", "null")).toBe("null");
  });

  it("formats ISO timestamps to DD-MM-YYYY HH:MM", () => {
    expect(formatDateTimeDDMMYYYY("2026-12-30T09:05:12")).toBe("30-12-2026 09:05");
  });

  it("parses DD-MM-YYYY back to ISO YYYY-MM-DD", () => {
    expect(parseDDMMYYYYToISO("30-12-2026")).toBe("2026-12-30");
    expect(parseDDMMYYYYToISO("30/12/2026")).toBe("2026-12-30");
    expect(parseDDMMYYYYToISO("31-02-2026")).toBeNull();
  });

  it("generates trip year options starting from 2026 up to current year", () => {
    expect(getTripYearOptions(new Date(2026, 5, 1))).toEqual([2026]);
    expect(getTripYearOptions(new Date(2028, 0, 15))).toEqual([2028, 2027, 2026]);
  });
});
