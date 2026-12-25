# daily-couple-question

Every calendar date has its own open question for a couple. This container serves it over MCP, so an assistant can bring it up in the evening and, if you like, tell you how many days you have been together.

You and your partner can each run your own copy: the same date gives the same question, with nothing to sync.

> Where you see `<namespace>`, put the name of our Docker Hub account.

## Quick start

```sh
docker run -i --rm -e TZ=America/New_York <namespace>/daily-couple-question
```

Set `TZ` to where you live. Without it the container goes by UTC and may move on to the next question before or after your midnight. Couples in two time zones should choose one `TZ` and both use it.

## Connect an MCP client

```json
{
  "mcpServers": {
    "daily-couple-question": {
      "command": "docker",
      "args": [
        "run", "-i", "--rm",
        "-e", "TZ=America/New_York",
        "<namespace>/daily-couple-question"
      ]
    }
  }
}
```

The client opens the container and speaks to it through stdin, which is what `-i` is for.

## Tool: todays_question

Call it with nothing to get today's question. Two arguments change that:

- `date` asks for another day, written `YYYY-MM-DD`.
- `startDate` is the day you got together; the answer then includes the number of days since.

For `{ "date": "2026-12-25", "startDate": "2024-02-14" }` the reply reads:

```text
Question for 2026-12-25: What is a fear you have outgrown, and how did it leave?
Days together: 1045
```

## Tags

`0.1.0` is fixed and `latest` follows the newest release. A release that changes the deck also changes which question falls on which day, so both partners should use the same tag.

Both tags are amd64 images; if one of you has an arm64 device, for example a Mac with an M-series chip, Docker needs emulation and the option `--platform linux/amd64` there.

## License

MIT. The code is at https://github.com/duskfortwo/daily-couple-question and our app for couples, Dusk, is at https://duskfortwo.com/
