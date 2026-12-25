// Records the deck, schedules and day counts from the built npm library, for tests/daily.rs.
// From the repo root: npm run build && node rust/tests/fixtures/generate.mjs
import { writeFileSync } from "node:fs";
import { daysTogether, questionForDate, questions } from "../../../dist/index.js";

const save = (name, rows) =>
  writeFileSync(new URL(name, import.meta.url), rows.map((r) => r.join("\t") + "\n").join(""));

const DAY = 86400000;
const plusDays = (date, n) => new Date(Date.parse(date + "T00:00:00Z") + n * DAY).toISOString().slice(0, 10);

save("questions.tsv", questions.map((q) => [q.id, q.theme, q.text]));

const schedule = [];
const add = (date, seed) => schedule.push([date, seed, questionForDate(date, { seed }).id]);
// Consecutive days, across the start of the deck, a leap day and 1970.
for (const start of ["2026-12-01", "2028-01-15", "1969-10-01"]) {
  for (let i = 0; i <= questions.length; i++) add(plusDays(start, i), "dusk");
}
const dates = ["0000-01-01", "0000-02-29", "0050-01-01", "1900-03-01", "2000-02-29", "2026-12-25", "2100-02-28", "9999-12-31"];
for (const seed of ["", "a", "ana+sam", "Zoë & José", "日本語", "🌙💛"]) for (const date of dates) add(date, seed);
save("schedule.tsv", schedule);

const spans = [];
for (const start of dates) for (const today of dates) if (start <= today) spans.push([start, today, daysTogether(start, today)]);
for (let i = 0; i < 40; i++) {
  const start = plusDays("1995-01-01", i * 397);
  const today = plusDays(start, i * i * 7);
  spans.push([start, today, daysTogether(start, today)]);
}
save("days.tsv", spans);
