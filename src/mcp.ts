#!/usr/bin/env node
import { createRequire } from "node:module";
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";
import { daysTogether, questionForDate, toDateString } from "./index.js";

const { version } = createRequire(import.meta.url)("../package.json") as { version: string };

const server = new McpServer({ name: "daily-couple-question", version });

server.registerTool(
  "todays_question",
  {
    title: "Today's question for two",
    description:
      "Returns one calm, open question for a couple to talk about in the evening. The question depends only on the " +
      "calendar date, so both partners get the same one. With startDate it also returns how many days they have been together.",
    inputSchema: {
      date: z
        .string()
        .optional()
        .describe("Calendar date as YYYY-MM-DD. Defaults to today in the time zone of the machine running this server."),
      startDate: z.string().optional().describe("The day the couple got together, as YYYY-MM-DD. Must not be after date."),
    },
    outputSchema: {
      date: z.string(),
      id: z.string(),
      theme: z.string(),
      question: z.string(),
      daysTogether: z.number().int().optional().describe("Days since startDate; 0 on the start date itself."),
    },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  async ({ date, startDate }) => {
    const day = toDateString(date ?? new Date());
    const { id, theme, text } = questionForDate(day);
    const days = startDate === undefined ? undefined : daysTogether(startDate, day);
    const lines = [`Question for ${day}: ${text}`];
    if (days !== undefined) lines.push(`Days together: ${days}`);
    return {
      content: [{ type: "text", text: lines.join("\n") }],
      structuredContent: { date: day, id, theme, question: text, ...(days !== undefined && { daysTogether: days }) },
    };
  },
);

await server.connect(new StdioServerTransport());
