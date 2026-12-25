import { expect, it } from "vitest";
import extension from "../src/pi.js";

const tools: any[] = [];
extension({ registerTool: (tool) => tools.push(tool) });
const [tool] = tools;

it("registers todays_question", () => {
  expect(tools.map((t) => t.name)).toEqual(["todays_question"]);
  expect(Object.keys(tool.parameters.properties)).toEqual(["date", "startDate"]);
});

it("returns the question of the date with the days together", async () => {
  const { content, structuredContent } = await tool.execute("1", { date: "2026-12-25", startDate: "2024-02-14" });
  expect(content[0].text).toBe(
    "Question for 2026-12-25: What is a fear you have outgrown, and how did it leave?\nDays together: 1045",
  );
  expect(structuredContent).toMatchObject({ date: "2026-12-25", id: "tender-04", daysTogether: 1045 });
});

it("leaves the counter out without a start date and rejects a bad date", async () => {
  expect((await tool.execute("1", {})).structuredContent).not.toHaveProperty("daysTogether");
  await expect(tool.execute("1", { date: "2026-02-30" })).rejects.toThrow(RangeError);
});
