import { questions, type Question } from "./questions.js";

export { questions };
export type { Question, Theme } from "./questions.js";

/**
 * A calendar date: either a "YYYY-MM-DD" string, or a Date, which is read as
 * the calendar day it shows in the local time zone of the running process.
 */
export type CalendarDate = string | Date;

export interface QuestionOptions {
  /** Gives a couple their own order of the deck. Both partners must use the same seed. */
  seed?: string;
}

const DEFAULT_SEED = "dusk";
const MS_PER_DAY = 86_400_000;

/** Whole days since 1970-01-01 for a calendar date. UTC is only used as a calendar without DST. */
function dayNumber(date: CalendarDate): number {
  if (date instanceof Date) {
    const year = date.getFullYear(); // NaN for an invalid Date
    if (!(year >= 0 && year <= 9999)) throw new RangeError("Expected a valid Date in the years 0 to 9999");
    // Not Date.UTC(), which reads the years 0-99 as 1900-1999.
    return new Date(0).setUTCFullYear(year, date.getMonth(), date.getDate()) / MS_PER_DAY;
  }
  const ms = /^\d{4}-\d{2}-\d{2}$/.test(date) ? Date.parse(`${date}T00:00:00Z`) : NaN;
  // The round trip rejects days that do not exist, such as 2026-02-30.
  if (Number.isNaN(ms) || new Date(ms).toISOString().slice(0, 10) !== date) {
    throw new RangeError(`Expected a real calendar date as YYYY-MM-DD, got "${date}"`);
  }
  return ms / MS_PER_DAY;
}

/** Formats a calendar date as "YYYY-MM-DD". Throws a RangeError if it is not a real date. */
export function toDateString(date: CalendarDate): string {
  return new Date(dayNumber(date) * MS_PER_DAY).toISOString().slice(0, 10);
}

/** Fisher-Yates shuffle driven by a small seeded generator (FNV-1a hash into mulberry32). */
function shuffledDeck(seed: string): Question[] {
  let state = 2166136261;
  for (let i = 0; i < seed.length; i++) state = Math.imul(state ^ seed.charCodeAt(i), 16777619);
  const random = () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  const deck = [...questions];
  for (let i = deck.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [deck[i], deck[j]] = [deck[j], deck[i]];
  }
  return deck;
}

/**
 * The question for a calendar date. The same date (and seed) always gives the
 * same question, and no question repeats within any run of `questions.length` days.
 */
export function questionForDate(date: CalendarDate, opts: QuestionOptions = {}): Question {
  const deck = shuffledDeck(opts.seed ?? DEFAULT_SEED);
  const size = deck.length;
  return deck[((dayNumber(date) % size) + size) % size];
}

/**
 * Calendar days from `startDate` to `today`: 0 on the start date itself, 1 the day after.
 * Throws a RangeError if `startDate` is later than `today`.
 */
export function daysTogether(startDate: CalendarDate, today: CalendarDate = new Date()): number {
  const days = dayNumber(today) - dayNumber(startDate);
  if (days < 0) {
    throw new RangeError(`Start date ${toDateString(startDate)} is after ${toDateString(today)}`);
  }
  return days;
}
