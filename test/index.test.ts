import { afterEach, describe, expect, it } from "vitest";
import { daysTogether, questionForDate, questions, toDateString } from "../src/index.js";

const originalTZ = process.env.TZ;
afterEach(() => {
  if (originalTZ === undefined) delete process.env.TZ;
  else process.env.TZ = originalTZ;
});

/** "YYYY-MM-DD" for n days after the given date. */
function plusDays(date: string, n: number): string {
  return new Date(Date.parse(`${date}T00:00:00Z`) + n * 86_400_000).toISOString().slice(0, 10);
}

describe("deck", () => {
  it("has at least 150 questions with unique ids and unique texts", () => {
    expect(questions.length).toBeGreaterThanOrEqual(150);
    expect(new Set(questions.map((q) => q.id)).size).toBe(questions.length);
    const normalized = questions.map((q) => q.text.toLowerCase().replace(/[^a-z0-9]+/g, " ").trim());
    expect(new Set(normalized).size).toBe(questions.length);
  });

  it("contains only open questions, no game formats", () => {
    for (const { text } of questions) {
      expect(text).toMatch(/\?$/);
      expect(text).not.toMatch(/would you rather|guess/i);
      expect(text).not.toMatch(/^(do|does|did|is|are|was|were|have|has|can|could|will|would|should)\b/i);
    }
  });
});

describe("questionForDate", () => {
  it("gives the same question for the same date", () => {
    expect(questionForDate("2026-12-25")).toEqual(questionForDate("2026-12-25"));
  });

  it("keeps the published schedule stable", () => {
    expect(questionForDate("2026-12-25").id).toBe("tender-04");
  });

  it.each(["2026-01-01", "2027-08-19", "1969-10-01"])("does not repeat within a full deck from %s", (start) => {
    const ids = questions.map((_, i) => questionForDate(plusDays(start, i)).id);
    expect(new Set(ids).size).toBe(questions.length);
    expect(questionForDate(plusDays(start, questions.length)).id).toBe(ids[0]);
  });

  it("gives a different order for a different seed, still without repeats", () => {
    const days = questions.map((_, i) => plusDays("2026-01-01", i));
    const ours = days.map((d) => questionForDate(d, { seed: "ana+sam" }).id);
    expect(new Set(ours).size).toBe(questions.length);
    expect(ours).not.toEqual(days.map((d) => questionForDate(d).id));
  });

  it.each(["Pacific/Kiritimati", "Asia/Kolkata", "UTC", "America/New_York", "Pacific/Pago_Pago"])(
    "treats a Date as its local calendar day in %s",
    (tz) => {
      process.env.TZ = tz;
      const expected = questionForDate("2026-03-08");
      expect(questionForDate(new Date(2026, 2, 8, 0, 0, 1))).toEqual(expected);
      expect(questionForDate(new Date(2026, 2, 8, 23, 59, 59))).toEqual(expected);
    },
  );

  it("reads one instant as different calendar days in different zones", () => {
    const instant = new Date("2026-06-01T03:00:00Z");
    process.env.TZ = "America/New_York";
    expect(toDateString(instant)).toBe("2026-05-31");
    process.env.TZ = "Asia/Tokyo";
    expect(toDateString(instant)).toBe("2026-06-01");
  });

  it.each(["2026-02-30", "2026-02-29", "2100-02-29", "2026-13-01", "2026-1-5", "2026-12-25T10:00:00Z", "today", ""])("rejects %j", (bad) => {
    expect(() => questionForDate(bad)).toThrow(RangeError);
  });

  it("rejects an invalid Date", () => {
    expect(() => questionForDate(new Date(NaN))).toThrow(RangeError);
  });

  it("reads early years as written and rejects a Date outside the years 0 to 9999", () => {
    const early = new Date(2026, 0, 1);
    early.setFullYear(50);
    expect(toDateString(early)).toBe("0050-01-01");
    expect(() => toDateString(new Date(12026, 0, 1))).toThrow(RangeError);
    expect(() => toDateString(new Date(-5, 0, 1))).toThrow(RangeError);
  });
});

describe("daysTogether", () => {
  it("counts calendar days, starting at 0", () => {
    expect(daysTogether("2026-12-25", "2026-12-25")).toBe(0);
    expect(daysTogether("2026-12-24", "2026-12-25")).toBe(1);
    expect(daysTogether("2024-02-28", "2024-03-01")).toBe(2);
    expect(daysTogether("2025-12-25", "2026-12-25")).toBe(365);
  });

  it("is not thrown off by clock changes", () => {
    process.env.TZ = "America/New_York";
    expect(daysTogether(new Date(2026, 2, 7, 23, 30), new Date(2026, 2, 9, 0, 15))).toBe(2);
    expect(daysTogether(new Date(2026, 9, 31, 0, 15), new Date(2026, 10, 2, 23, 30))).toBe(2);
  });

  it("rejects a start date in the future", () => {
    expect(() => daysTogether("2026-12-26", "2026-12-25")).toThrow(RangeError);
  });
});
