# daily-couple-question

One open question an evening, for two people. The question is picked from the calendar date alone, so you and your
partner see the same one without any account, server or syncing. The deck holds 180 original questions about the day
behind you, shared memories, home, rest, family and what comes next. A small helper also counts your days together.

Import it in your own TypeScript or JavaScript, or run it as an MCP server so an assistant can ask the question for you.
Everything happens on your machine: nothing is sent anywhere or saved.

## Install

```sh
npm install daily-couple-question
```

Needs Node 18 or newer. The package is ESM only.

## In code

```ts
import { questionForDate, daysTogether, questions } from "daily-couple-question";

questionForDate("2026-12-25");
// {
//   id: "tender-04",
//   theme: "tender",
//   text: "What is a fear you have outgrown, and how did it leave?"
// }

questionForDate(new Date()); // tonight's question
questionForDate("2026-12-25", { seed: "ana+sam" }); // your own order of the deck

daysTogether("2024-02-14", "2026-12-25"); // 1045
questions.length; // 180
```

### How the date is read

- A string must be a real date written as `YYYY-MM-DD`; anything else throws a `RangeError`.
- A `Date` counts as the day it shows in the local time zone of the running process. If the two of you live in different
  time zones, agree on one date and pass it as a string.
- No question comes back until all 180 have been used; then the same order starts again.
- `daysTogether` is 0 on the start date and 1 the day after. A start date later than `today` throws a `RangeError`.
  `today` is optional and defaults to the current local day.
- A release that adds or removes questions changes the schedule, so both partners should run the same version.

## As an MCP server

```json
{
  "mcpServers": {
    "daily-couple-question": {
      "command": "npx",
      "args": ["-y", "daily-couple-question"]
    }
  }
}
```

The server has a single tool, `todays_question`. Both arguments are optional: `date` (the server machine's local day if
left out) and `startDate` (adds the days-together count).

Input:

```json
{ "date": "2026-12-25", "startDate": "2024-02-14" }
```

Text output:

```text
Question for 2026-12-25: What is a fear you have outgrown, and how did it leave?
Days together: 1045
```

The same values are returned as structured content: `date`, `id`, `theme`, `question` and `daysTogether`.

## Use with pi

If you work in the [pi](https://pi.dev) agent, add the package there:

```sh
pi install npm:daily-couple-question
```

This registers `todays_question` inside pi. Ask for tonight's question, and mention the day you got together if you want
the count as well. The day comes from the clock of the machine pi runs on, unless you name a date.

## License

MIT

Dusk, an app for couples at https://duskfortwo.com/, is made by the same people who wrote this package.
