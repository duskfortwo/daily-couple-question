import { z } from "zod";
import { daysTogether, questionForDate, toDateString } from "./index.js";

/** The one part of pi's ExtensionAPI used here; typed locally so the package does not have to depend on pi. */
interface Pi {
  registerTool(tool: object): void;
}

const parameters = z.object({
  date: z
    .string()
    .optional()
    .describe("Calendar date as YYYY-MM-DD. Defaults to today in the time zone of the machine running pi."),
  startDate: z.string().optional().describe("The day the couple got together, as YYYY-MM-DD. Must not be after date."),
});

const output = z.object({
  date: z.string(),
  id: z.string(),
  theme: z.string(),
  question: z.string(),
  daysTogether: z.number().int().optional().describe("Days since startDate; 0 on the start date itself."),
});

/** pi extension: registers todays_question, the same tool the MCP server offers. */
export default function (pi: Pi): void {
  pi.registerTool({
    name: "todays_question",
    label: "Today's question for two",
    description:
      "Returns one calm, open question for a couple to talk about in the evening. The question depends only on the " +
      "calendar date, so both partners get the same one. With startDate it also returns how many days they have been together.",
    parameters: z.toJSONSchema(parameters, { io: "input" }),
    outputSchema: z.toJSONSchema(output),
    annotations: { readOnlyHint: true, openWorldHint: false },
    async execute(_toolCallId: string, params: unknown) {
      const { date, startDate } = parameters.parse(params);
      const day = toDateString(date ?? new Date());
      const { id, theme, text } = questionForDate(day);
      const days = startDate === undefined ? undefined : daysTogether(startDate, day);
      const lines = [`Question for ${day}: ${text}`];
      if (days !== undefined) lines.push(`Days together: ${days}`);
      const result = { date: day, id, theme, question: text, ...(days !== undefined && { daysTogether: days }) };
      return { content: [{ type: "text", text: lines.join("\n") }], structuredContent: result, details: result };
    },
  });
}
