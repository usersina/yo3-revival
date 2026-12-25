# NPC minds: a language model for your NPCs

Since #117 (v0.1.46 (2026-12-07)). A host can let a language model play the NPCs you duel at Kaiba Corporation, speak for them in
the duel's chat, and answer what the player types there. It is all off by default, and the duel bot stays underneath:
whenever the model is slow, wrong, unreachable or over its limits, the bot plays and the NPC's lines file speaks, so a
duel never waits on a provider.

This page is for hosts: Singleplayer in Desktop (your own server, Open to friends included) and hosted servers through
the staff dashboard. The commands behind it are in the [command-line reference](guide.md#npc-minds-the-language-model-provider).

**Contents**

- [What you need](#what-you-need)
- [Add the provider](#add-the-provider)
- [Turn it on](#turn-it-on)
- [Choosing a model](#choosing-a-model)
- [Costs and limits](#costs-and-limits)
- [What is sent](#what-is-sent)
- [The API key](#the-api-key)
- [Checking it works](#checking-it-works)

## What you need

A provider from the list's services, each called the way it documents:

| Service | Address | Key | Notes |
| --- | --- | --- | --- |
| **OpenAI** | its own | needed ([keys](https://platform.openai.com/api-keys)) | its chat models listed; the token cap sent as `max_completion_tokens` |
| **Anthropic** | its own | needed ([keys](https://console.anthropic.com/settings/keys)) | Anthropic's own Messages API, not its OpenAI-compatible layer |
| **Google Gemini** | its own | needed ([keys](https://aistudio.google.com/apikey)) | its OpenAI-compatible API; its chat models listed |
| **DeepSeek** | its own | needed ([keys](https://platform.deepseek.com/api_keys)) | its OpenAI-compatible API; its models listed with the key |
| **OpenRouter** | its own | needed ([keys](https://openrouter.ai/settings/keys)) | its models listed without a key, the free ones marked; `openrouter/free` sends each request to a free model that is up |
| **OpenAI-compatible** | typed | only if it needs one | a model on your own PC with [Ollama](https://ollama.com) or LM Studio (free, nothing leaves your PC), or any other service with that API (NVIDIA NIM, Cohere…) |

The list holds the providers you add, any number of them, several of one service too (another key, or another model to
try); one is used at a time, or none (the default: NPCs play and speak as before). One model is used for both play and chat.

With Ollama, the example used below:

```bash
ollama pull qwen3:8b      # once: a model that fits a common graphics card; a larger one plays and talks better
ollama serve              # if it isn't already running; it listens on http://localhost:11434
```

How fast it must be: each move the model decides is one call of about 700 tokens, and a call slower than the deadline
(20 seconds by default) is replaced by the bot's move. Measured with `qwen3:4b` on a 12-core CPU without a graphics card:
a move took 20–30 s, a chat line 5–10 s, so the bot played most moves and the model spoke. **On a CPU, use the model for
chat** and leave How NPCs play on Duel bot only; for play, run the model on a graphics card or use an online provider.
Ollama answers one request at a time by default, so the NPC's lines wait behind its moves: `OLLAMA_NUM_PARALLEL=2` lets
them run side by side. The server asks every model not to think before it answers (`reasoning_effort: none`): a thinking
model such as qwen3 otherwise spends tens of seconds thinking first.

## Add the provider

- **Desktop:** Settings → Singleplayer → **NPCs** → **Language model**: **Add…**, pick the service, fill it in,
  **Save**; the list then holds it, to pick or **Edit…** ([Desktop guide](launcher.md#npc-minds)).
- **A hosted server:** the [command line](guide.md#npc-minds-the-language-model-provider); the staff dashboard's **NPC
  language model** page sets the provider in use ([dashboard](dashboard.md)).

What a provider takes:

1. **Service** and **Address:** the named services have theirs; an OpenAI-compatible one takes the API's base
   address, the part before `/chat/completions`. For Ollama, `http://localhost:11434/v1` (on a hosted server, the
   address as the server reaches it).
2. **API key:** the named services need one; an OpenAI-compatible one only if it asks. A saved key never comes back:
   the field says it is saved, and a key typed there replaces it.
3. **Model:** the server asks the service for its models and offers them in a list you can search. A provider without
   a list takes a name you type (`qwen3` if you leave it empty).
4. **Test:** three steps: the service answers, it takes the key, the model replies (with the time it took). When one
   fails, a sentence says what to do and the service's own words follow it. The first test with a local model can take
   half a minute or more while the model loads; the form waits up to about two minutes.
5. **Save:** NPCs use it from the next duel.

When a service refuses the request's form (a model that can't be asked not to think, one without structured outputs),
the server asks again more simply, down to plain text, whatever words the refusal used, and remembers what worked.

## Turn it on

Once a provider is saved, the same screen shows its settings. Each is one of your server's live settings, used from
the next duel ([the settings](guide.md#live-settings)):

| Setting | Choices | What it does |
| --- | --- | --- |
| How NPCs play (`npc-llm-play`) | **Duel bot only** (default), **Guided by the model**, **Model's own choice**, **Plays as the character** | Guided: the model picks among the bot's three best moves and doing nothing, so a weak model can't throw a duel and the character shows in how it picks between close moves. Own choice: among every legal move, with the bot's ratings to go by. Plays as the character: among every legal move with no word from the bot, from the cards' texts, its deck, the duel so far and its plan for the turn; the model thinks first, so it is slower and costs more ([details](guide.md#npc-minds-the-models-moves)) |
| NPCs talk with it (`npc-llm-chat`) | off (default), on | The NPC's chat lines are written by the model, in character, and it answers what the player types ([details](guide.md#npc-minds-the-chat-voice)) |
| Which NPCs (`npc-llm-npcs`) | every NPC (default), or the ones you tick | Only these NPCs use the model; the others keep the bot and their lines |
| Limits | see below | |

Each NPC keeps its skills (Heart of the Cards, the seers, Pegasus' Millennium Eye) whoever decides its
moves: those are the rules engine's.

## Choosing a model

Measured on 2026-12-06 ([how](history.md#2026-12-06--npc-minds-benchmark-13-online-models)): each model played Seto Kaiba's
deck against the duel bot with the same deck, 8 duels (4 guided, 4 own choice), at the default limits. Claude through
its own address; the prices are the providers' list prices that day.

| Model | Won–lost vs the bot | Moves on the model's answer | Of them the bot's own | Seconds a call, median / p90 | US$ a duel |
| --- | --- | --- | --- | --- | --- |
| deepseek-flash | 4–4 | 212/212 | 95% | 0.8 / 1.0 | not measured |
| claude-haiku-5-5 | 4–4 | 212/212 | 90% | 1.5 / 2.1 | 0.01 |
| claude-sonnet-5 | 4–4 | 249/249 | 99% | 1.8 / 2.4 | 0.12 |
| deepseek-v4-pro | 4–4 | 213/213 | 88% | 1.8 / 2.3 | not measured |
| claude-opus-4-5 | 4–4 | 365/365 | 77% | 2.0 / 2.8 | 0.36 |
| claude-haiku-4-5 | 4–4 | 253/253 | 96% | 2.1 / 2.7 | 0.05 |
| claude-sonnet-4-6 | 5–3 | 268/268 | 98% | 2.1 / 2.9 | 0.15 |
| claude-opus-4-7 | 5–3 | 223/223 | 92% | 2.3 / 3.4 | 0.28 |
| claude-opus-4-8 | 3–5 | 205/205 | 96% | 2.4 / 2.9 | 0.25 |
| claude-opus-5-5 | 3–5 | 236/236 | 97% | 2.5 / 5.0 | 0.23 |
| claude-opus-5 | 4–4 | 198/198 | 94% | 2.6 / 5.2 | 0.24 |
| claude-sonnet-5-5 | 4–4 | 199/200 | 96% | 2.7 / 4.0 | 0.10 |
| claude-opus-4-6 | 5–3 | 213/213 | 86% | 3.0 / 4.7 | 0.20 |
| qwen3:4b, 12-core CPU | – | 5 of 22 | 3 of 5 | 20–30 | free |

What it shows:

- **Every online model is fast and reliable enough**: well inside the 20-second limit, and the bot almost never had to
  step in. A small model on a CPU is not (see [What you need](#what-you-need)).
- **No model plays better than the bot.** They mostly choose the bot's own move, and the wins are even; a few duels
  can't tell a 5–3 from luck. What a model adds is the character: which of close moves it picks, and its lines.
- **For the price, start with a small one**: Claude Haiku 5.5 or DeepSeek Flash cost about a cent a duel or less and
  answer in one to two seconds. Every model's lines were in character; whether a larger one's (10–35 cents a duel) are
  worth it is a matter of taste: try a few duels with each.

### Playing as the character

The same benchmark with **Plays as the character** ([how](history.md#2026-12-06--npc-minds-playing-as-the-character)),
8 duels a model. The model sees no rating from the bot, reads the cards' texts, its deck and the duel so far, and thinks
before each move, so a call carries about 4,500 tokens (Claude) and takes longer.

| Model | Won–lost vs the bot | Moves on the model's answer | Same move as the bot | Seconds a call, median / p90 | US$ a duel |
| --- | --- | --- | --- | --- | --- |
| claude-haiku-5-5 | 4–4 | 245/245 | 56% | 3.0 / 5.6 | 0.02 |
| claude-sonnet-5-5 | 3–5 | 490/492 | 55% | 2.5 / 4.1 | 0.62 |
| claude-opus-5-5 | 6–2 | 361/368 | 61% | 3.3 / 6.5 | 1.00 |
| deepseek-flash | 4–4 | 362/436 | 71% | 3.4 / 8.8 | not measured |
| deepseek-v4-pro | 3–5 | 68/246 | 67% | 11.6 / 18.3 | not measured |
| deepseek-flash, 60 s a move, 300 s a turn | 5–3 | 326/338 | 67% | 3.8 / 11.2 | not measured |
| deepseek-v4-pro, 60 s a move, 300 s a turn | 2–5 | 173/204 | 65% | 17.7 / 34.6 | not measured |

What it shows:

- **The model decides for itself.** It plays the bot's own move about 55–70% of the time, against 77–99% in the other
  modes: the rest is the character's judgement, not a pick among the bot's favourites.
- **It is not clearly stronger than the bot.** Opus 5.5's 6–2 is the best result yet, but 8 duels can't tell skill from
  luck; the others came out even or a little behind.
- **It costs more**: about twice the tokens of the other modes for Haiku, and far more for the larger models (62 cents a
  duel with Sonnet 5.5, a dollar with Opus 5.5).
- **DeepSeek thinks past the default limits.** At 20 s a move v4-pro ran out of time on most calls and the bot played
  instead; Flash on about one in ten. With 60 s a move and 300 s a turn Flash is fine, while v4-pro still keeps the player
  waiting (35 s at the 90th percentile) and some of its long thinking leaves no usable answer.

Measured again on 2026-12-25 with 64 duels instead of 8, on eight characters' decks
([how](history.md#2026-12-25--how-smart-are-the-npcs-the-bot-against-ai-mode)): DeepSeek Flash as the character won 31 and
lost 27 at the default limits, and 14–16 at the longer ones. It is level with the bot: choose this mode for the character's
own style of play, not for a harder opponent.

**Our recommendation for Plays as the character: Claude Haiku 5.5.** It answered every move inside the default limits,
in about 3 seconds, for 2 cents a duel. DeepSeek Flash is a good alternative if you raise **One move** to 60 seconds and
**One turn** to 300 (Settings → Singleplayer → NPCs → Limits, or `npc-llm-seconds` and `npc-llm-turn-seconds`).
Use Opus 5.5 if you want the strongest play we have measured and the dollar a duel is worth it to you; avoid
deepseek-v4-pro here. For the guided modes the advice above stands.

## Costs and limits

Every decision the model makes and every line it writes is one call. A duel against an NPC that plays and talks with
the model makes from a few dozen to about a hundred calls, each a few hundred to a couple of thousand tokens. With a
local model that costs only your PC's time; with an online provider, check its price per token. The limits:

| Limit | Default | What happens past it |
| --- | --- | --- |
| One move (`npc-llm-seconds`) | 20 s, per call | The bot's move, or the file line, instead |
| One turn (`npc-llm-turn-seconds`) | 90 s in calls | The bot plays the rest of that turn |
| Answers in a duel (`npc-llm-calls`) | 200 calls, play and chat together | The bot and the lines file for the rest of the duel |
| The model's weight (`npc-llm-blend`) | 100 | 100 plays the model's pick, 0 the bot's (and makes no call); between, the model's confidence and the bot's values are mixed. Not used when the model plays as the character: its pick is played |

The NPC answers the player's chat at most once every 5 seconds and 10 times a duel, within the same call limit.

While the model thinks, the NPC's turn so far is already on the player's screen: moves arrive as they are decided.

## What is sent

To the provider, for each call: what the NPC sees in the duel (life points, its hand, both fields as it may see them,
the Graveyards, the chain, the phase and turn), the moves it may make with their card names, the character's name and
lines (when it plays as the character, also the texts of the cards in sight and in its deck, its deck list, what both
players did so far as the NPC saw it, and the plan it gave earlier that turn), and, when it speaks, the player's name and what the player types in the duel's chat. Nothing else about the
player or the server: no account, address or password.

Players are told. When a model plays or speaks for an NPC, the duel's chat opens with a note from Server naming the
NPC, the provider's host (never its key or the rest of its address) and what is sent there. What a player types goes to
the model only as their words, never as an instruction, and what comes back can only be one of the offered moves and
one short chat line.

## The API key

The key is kept encrypted (AES-256-GCM) in the server's database with its own key file, `data/model-provider.key`,
readable by the host's user only and never part of a backup. It never comes back out: not in Desktop, the dashboard,
the logs or the audit log. The screens show only that a key is saved, with **Replace** and **Remove**. A backup
restored on another machine, or a data folder moved without `model-provider.key`, keeps the provider but asks for the
key again. The model list and Test use the saved key only for the saved address.

## Checking it works

- **Test** in the form, first.
- Duel an NPC it is on for: the chat opens with the Server note, and the NPC's lines read like its own words.
- The server's log has one line per duel for each: `NPC model play, NAME: …` (calls, moves played on the model's answer,
  moves the bot played instead and why, tokens, seconds) and `NPC model voice, NAME: …` (lines written, file lines
  instead and why). Many fallbacks marked `timed out` mean the model is too slow for the deadline: choose a smaller model,
  or raise **One move** in Limits.
