import { describe, expect, it } from "vitest";
import { extractErrorMessage } from "./api";

describe("extractErrorMessage", () => {
  it("extracts string error", () => {
    expect(extractErrorMessage("Gagal koneksi")).toBe("Gagal koneksi");
  });

  it("extracts structured AppError message", () => {
    expect(
      extractErrorMessage({ code: "VALIDATION_ERROR", message: "Nama wajib diisi" })
    ).toBe("Nama wajib diisi");
  });

  it("returns fallback for unknown error shape", () => {
    expect(extractErrorMessage(null)).toBe("Terjadi kesalahan yang tidak diketahui");
  });
});
