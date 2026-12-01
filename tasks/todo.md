# tycho — task state

## Pricing refresh: 2026-11-11 to 2026-12-01 (2026-12-01), not released

Prompted by Vinny asking to update all of the prices, the day three
introductory and promotional rates ended. Every rate was verified against
the vendor's own card on 2026-12-01; the URLs sit in the block comments of
`pricing/default.toml`. This ran in a cloud session, which needed a new
`tycho-cli` environment to reach the vendor pages (see below).

- [x] 1: release tracker unavailable: aireleasetracker.com answered 429
      behind a Vercel bot checkpoint, even in a headless browser. New
      models came from the vendor pages instead, which list every current
      model
- [x] 2: rates collected from Anthropic, OpenAI, Google (AI Studio and
      Vertex AI), Meta, xAI, Alibaba, Moonshot, and Ollama Cloud, and all
      121 existing stanzas re-verified. Google, Meta, and xAI moved their
      docs to aistudio.google.com, dev.meta.ai, and docs.grok.com
- [x] 3: red: one new test plus new assertions and coverage entries; six
      tests failed, gemini-4-argon with `left: 2, right: 4`
- [x] 4: green: gpt-5.6-sol and gpt-daybreak-blue-latest $4/$20 to $5/$30
      (promotion ended), gemini-4-argon and gemini-4-carbon $2/$10 to
      $4/$20 (introductory rate ended), gpt-6-rosalind $15/$75 to a
      promotional $10/$50. New: gpt-6.2-astra, gpt-6.2-sol, gemini-4-neon,
      gemini-4-hydrogen, qwen4-max, and Ollama pairs for hy4 and
      inkling-2-small (130 stanzas, from 121)
- [x] 5: fmt, clippy (`--all-targets -D warnings`), and 228 tests green; a
      probe of 1M input, output, and cache read for 15 ids, three of them
      resolving through the '-' boundary, matched hand math ($351.682)
- [ ] 6: bumped to 0.13.0 after #5 merged. v0.12.3 (the dependency update
      from #3, bumped in #4) was never tagged, so v0.13.0 ships both. Tag
      it from Vinny's machine once the bump merges; a cloud session cannot
      push tags

### Resuming from here

- **Dates to revisit:** gpt-6-rosalind's $10/$50 runs at least through
  2026-12-31. Gemini 3.8 and 3.6 Flash leave their introductory
  $0.75/$3.75 on 2027-01-01 for $1.50/$7.50 with $0.15 cache reads. Vertex
  AI starts a $3.75 cache-write charge for Gemini 4 Neon on 2027-01-12.
- **qwen4-max's cache_read is a stand-in.** Alibaba publishes its
  implicit-cache rate only in the Model Studio console ("not 20%"), so the
  stanza carries the published explicit-hit rate (10% of input, $0.15).
  Replace it if the console figure becomes public.
- **The Daybreak aliases could not be re-verified.** Neither
  gpt-daybreak-*-latest id appears on OpenAI's pricing or deprecations
  pages any more; their stanzas keep tracking gpt-5.6-sol and
  gpt-5.6-cyber.
- **Flat rates reprice history.** tycho keeps one rate per model, so
  November usage of gpt-5.6-sol, gemini-4-argon, and gemini-4-carbon now
  prices at the post-promotion rates. The README says so.
- **Knowingly unpriced (never in the table):** older models still on the
  cards, such as Claude Opus 4.5, 4.1, and 4 and Sonnet 4.5 and 4, GPT-5.2,
  GPT-5.1, GPT-5, GPT-4.1, GPT-4o, and o3, Gemini 3.1 Pro and the 2.5 family,
  and grok-4.5, grok-4.3, and grok-4.20. `doctor` reports any that appear.
- **Cloud environment:** the session's Default environment could not reach
  eight of the vendor hosts, so Vinny approved a personal `tycho-cli`
  environment that keeps the default allowlist and adds
  aireleasetracker.com, developers.openai.com, ai.google.dev,
  aistudio.google.com, developer.meta.com, dev.meta.ai, docs.x.ai,
  docs.grok.com, www.alibabacloud.com, platform.kimi.ai, and ollama.com.
- The README's OpenAI caveat now says "Fast mode" instead of "Priority",
  which OpenAI renamed on 2026-07-30.

## Pricing refresh: releases 2026-10-29 to 2026-11-11 (2026-11-11), released as v0.12.0

Prompted by Vinny asking to update pricing for the models released in the
last two weeks. The list came from https://aireleasetracker.com/latest.
Every rate was verified against the vendor's own card on 2026-11-11; the
URLs sit in the block comments of `pricing/default.toml`.

- [x] 1: tracker list read (Chrome; 5 releases since the last round, plus
      Gemini 4 Carbon, which got an id and a rate on 2026-11-10)
- [x] 2: rates collected from Anthropic, OpenAI, Google (AI Studio and
      Vertex AI), Meta, xAI, Alibaba, Moonshot, and Ollama Cloud, and every
      existing stanza re-verified
- [x] 3: red: one new test plus new assertions and coverage entries; five
      tests failed, Fable 5.2 with `left: 10, right: 8`
- [x] 4: green: claude-fable-5-2, claude-mythos-5-2, gpt-6-cyber,
      gemini-4-carbon, gemini-4-carbon-cyber-permissive, muse-ember-1.0,
      Ollama pairs for beam, mimo-v2.6-flash, and mimo-v2.6-pro, and
      kimi-k3.1-pro:cloud. mistral-large-4 went from $0.68/$2.09 to
      $0.70/$2.10
- [x] 5: fmt, clippy (`--all-targets -D warnings`), and 227 tests green; a
      probe of 1M input, output, and cache read per id matched hand math
- [x] 6: released on Vinny's go-ahead: bumped to 0.12.0 (`30ed72d`), pushed
      main, tag v0.12.0 pushed
- [x] 7: cargo-dist run 43147772855 green, release published with 5
      platform archives, formula on the tap at 0.12.0, local `brew upgrade`
      took 0.11.0 to 0.12.0, and the installed binary prices the 12-id
      probe the same as the dev build ($272.65)

### Resuming from here

- **Fable 5.2 and Mythos 5.2 were overbilled for two days.** Both ids
  resolved onto the 5.0 stanzas at $10/$50 with $1 cache reads. Anthropic
  charges $8/$40 with $0.20 cache reads, so v0.11.0 overstated any usage
  from 2026-11-09 on. v0.12.0 fixes it.
- **Three rates change on 2026-12-01.** gemini-4-argon and gemini-4-carbon
  both go to $4/$20 (cache $0.20), and OpenAI's card now ends gpt-5.6-sol's
  promotion on 2026-11-30. The cloud routine set for 2026-11-30 covers all
  three since 2026-11-11. It changes gpt-5.6-sol only if OpenAI's card
  prints the post-promotion rate, so re-read that card on Dec 1 if it
  reports a skip.
- **Two stanzas carry a short-prompt row.** muse-ember-1.0 bills 3x past
  200K tokens, and gpt-6-cyber bills $40/$150 past 272K. Both join Haiku
  5.5 on the list a per-request tier would fix.
- **gemini-4-carbon-cyber-permissive is an inferred id.** Vertex AI prints
  the model's name and its $4/$20 rate but no API id. The key follows the
  Argon naming and costs nothing if the id never appears.
- **Knowingly unpriced:** qwen4-max-preview (Token Plan only, no
  pay-as-you-go rate, retired after 2026-11-25).
- **Found outside this task, not acted on:**
  - gpt-6-rosalind ($15/$75, cached $1.50) and muse-spark-1.1
    ($1.25/$4.25, cached $0.15) got stanzas later on 2026-11-11 at Vinny's
    request and shipped as v0.12.1 (bump `4038a51`, cargo-dist run
    43153605907 green, formula on the tap, local `brew upgrade` to
    0.12.1). The installed binary prices a 1M input, output, and cache
    read probe at $91.50 and $5.65. gpt-rosalind-research and
    gpt-rosalind-discovery ($5/$25, cached $0.50) got stanzas the same
    night and shipped as v0.12.2 (bump `246f6e0`, cargo-dist run
    43155799911 green, formula on the tap, local `brew upgrade` to
    0.12.2). The installed binary prices the same probe at $30.50 each.
  - xAI's grok-build-0.1 ($1/$2) and the README's "Priority" wording carry
    over from the last round.

## Pricing refresh: releases 2026-10-02 to 2026-10-29 (2026-10-29), released as v0.11.0

Prompted by Vinny asking to review every LLM release, confirm the latest
prices, and ship a new version. The list came from
https://aireleasetracker.com/latest. Every rate was verified against the
vendor's own card on 2026-10-29; the URLs sit in the block comments of
`pricing/default.toml`.

- [x] 1: tracker list read (Chrome; 14 releases since the last round, plus
      Gemini 4 Argon carried over)
- [x] 2: rates collected from Anthropic, OpenAI, Google (AI Studio and
      Vertex AI), Meta, xAI, Alibaba, Moonshot, and Ollama Cloud, and every
      existing stanza re-verified
- [x] 3: red: two new tests plus new assertions and coverage entries; eight
      tests failed, Sonnet 5.5 with `left: 0.2, right: 0.1`
- [x] 4: green (`08126cf`): claude-haiku-5-5, gpt-6.1-terra,
      gemini-4-argon, gemini-4-argon-cyber-permissive, muse-wonder-1.0,
      kimi-k3.1-pro, kimi-k3.1-pro-highspeed, kimi-k2.7-code-highspeed, and
      Ollama pairs for mistral-large-4, muse-spark-open, and
      minimax-m3.1-flash. Sonnet 5.5 cache reads went to $0.10, and
      gemini-3.8-flash-cyber went to $1.50/$7.50 without its shadow mapping
- [x] 5: fmt, clippy (`--all-targets -D warnings`), and 226 tests green; a
      probe of 1M input, output, and cache read per id matched hand math
- [x] 6: bumped to 0.11.0 (`b375512`), pushed main, tag v0.11.0 pushed
- [x] 7: cargo-dist run 40922099549 green (all 10 jobs), release published
      with 5 platform archives, formula on the tap at 0.11.0, local `brew
      upgrade` took 0.10.2 to 0.11.0, and the installed binary prices the
      14-id probe the same as the dev build ($144.35)

### Resuming from here

- **Sonnet 5.5 was overbilled on cache reads.** Anthropic cut them from
  $0.20 to $0.10 on 2026-10-07, and the release list never shows a price
  change. On the dev corpus since 2026-10-01 (`--mode calculate`), Sonnet
  5.5 dropped from $15.44 to $10.37, and the total moved from $2,142.78 to
  $2,137.70. tycho prices by model, so usage before 2026-10-07 now prices
  at $0.10 too.
- **Haiku 5.5 is priced by prompt length.** The stanza carries the row for
  prompts up to 100K tokens, and longer prompts bill at 5x. tycho has no
  per-request tier, so long Claude Code prompts will under-report. The dev
  corpus has no Haiku 5.5 usage yet. A per-request long-context tier would
  fix this and cover the gpt-6 (272K) and Grok (200K) rows too, but it
  changes the pricing schema and needs a spec first.
- **Dates to revisit:** gemini-4-argon's $2/$10 ends 2026-11-30 (then
  $4/$20, cache $0.20). gpt-5.6-sol's promotion holds through at least
  2026-11-21. The Gemini Flash introductory rate ends 2026-12-31.
- **Knowingly unpriced:** Gemini 4 Carbon (Fairwind-only, no id or rate),
  muse-wonder-full-1.0 (Muse Code subscription with no API rate, so doctor
  warns), the three Nemotron 3.5 open-weight models (not on Ollama Cloud),
  and Ollama's clef (a decision endpoint, not chat). DeepSeek-V4.1-Flash-1017
  resolves onto the deepseek-v4.1-flash stanza.
- **Kimi K3.1 Pro has no `:cloud` pair yet.** Moonshot promises open
  weights by 2026-11-04; add the pair if Ollama hosts it.
- **Found outside this task, not acted on:**
  - Bare ids that Ollama shares with the model maker's own API carry
    Ollama's rates. Moonshot bills kimi-k3 cache writes ($3 at 5 minutes,
    $6 at 1 hour) that the bare stanza carries as 0. Mistral's own price
    for mistral-large-4 was not checked.
  - OpenAI's card lists gpt-rosalind-research and gpt-rosalind-discovery
    ($5/$25, trusted-access life sciences), and xAI's lists grok-build-0.1
    ($1/$2). None came from the tracker, and none is priced.
  - The README's OpenAI caveat still says "Priority" (carried over).

## Unpriced Gemini Flash models (2026-10-02), released as v0.10.2

Vinny asked to fix the two unpriced Gemini Flash ids found during the
v0.10.0 round. Rates come from Google's live card on 2026-10-02.

- [x] red: `older_gemini_flash_tiers_carry_their_own_rates` failed with
      "missing rates for gemini-3.6-flash"
- [x] green (`ee9dfd2`): gemini-3.6-flash ($0.75/$3.75, introductory
      through 2026-12-31), gemini-3.5-flash ($1.50/$9), and two guard
      stanzas: gemini-3.5-flash-lite at its own $0.30/$2.50, and
      gemini-3.5-flash-cyber zero-rated with a [shadow] reference
- [x] fmt, clippy, and 224 tests green; a 1M-in, 1M-out probe per id
      prices 3.5 Flash at $10.50, Flash-Lite at $2.80, 3.6 Flash at $4.50,
      and Cyber at $0 (doctor shadow estimate $10.50)
- [x] released as v0.10.2 on Vinny's go-ahead: bump `51b09f0`, tag
      v0.10.2, cargo-dist run 37029705796 green (10 jobs), formula on the
      tap at 0.10.2, local `brew upgrade` to 0.10.2, and the installed
      binary prices the probe the same as the dev build

### Resuming from here

- **The guards are the point.** A new `gemini-3.5-flash` key matches every
  id one '-' boundary past it, so Flash-Lite would have billed 5x on input
  without its own stanza.
- **gemini-3.5-flash-cyber is an inferred id.** Google publishes no API id
  or rate for Gemini 3.5 Flash Cyber (it runs inside CodeMender). The key
  follows the 3.8 naming and costs nothing if the id never appears.
- **The dev corpus has no Gemini usage**, so its totals don't move.

## gpt-5.5-cyber price fix (2026-10-02), released as v0.10.1

Vinny asked for the fix found during the v0.10.0 round. `gpt-5.5-cyber`
had no stanza and resolved onto `gpt-5.5` at $5/$30. OpenAI's Cyber table
lists it at $12.50/$75 with cached input at $1.25, re-verified live on
2026-10-02. It prints no cache-write charge, so both write buckets match
input.

- [x] red: the cyber-variants test failed with `left: 5, right: 12.5`
- [x] green: stanza added (`2495277`); fmt, clippy, and 223 tests green
- [x] released: bumped to 0.10.1 (`df6189e`), tag v0.10.1, cargo-dist run
      37024229319 green, formula on the tap at 0.10.1, local `brew
      upgrade` took 0.10.0 to 0.10.1
- [x] the installed binary prices a 1M input plus 1M output probe at
      $87.50 (it was $35 at gpt-5.5 rates)

The dev corpus has no `gpt-5.5-cyber` usage, so its totals don't move.

## Pricing refresh: releases 2026-09-06 to 2026-10-02 (2026-10-02), released as v0.10.0

Prompted by Vinny asking for the last four weeks of releases and a new
Homebrew build. The list came from https://aireleasetracker.com/latest.
Every rate was verified against the vendor's own card on 2026-10-02; the
URLs sit in the block comments of `pricing/default.toml`.

- [x] 1: tracker list read (Chrome; 8 releases since the last round)
- [x] 2: rates collected from Anthropic, OpenAI, xAI, and Ollama Cloud;
      Google checked and has no Argon row
- [x] 3: red: three new pricing tests plus coverage-list entries; Opus 5.5
      failed with `left: 5, right: 4`, proving it billed at Opus 5 rates
- [x] 4: green: claude-opus-5-5, claude-sonnet-5-5, gpt-6-sol,
      gpt-6.1-sol, gpt-6-luna, grok-4.7, deepseek-v4.1-flash and its
      `:cloud` twin (`5e3db2d`)
- [x] 5: fmt, clippy (`--all-targets -D warnings`), and 223 tests green
- [x] 6: bumped to 0.10.0 (`62eda8d`), pushed main, tag v0.10.0 pushed
- [x] 7: cargo-dist run 37022685819 green (all 10 jobs), release published
      with 5 platform archives, formula on the tap at 0.10.0, local
      `brew upgrade` took 0.9.0 to 0.10.0

### Resuming from here

- **Opus 5.5 was silently overbilled.** `claude-opus-5-5` resolved onto
  `claude-opus-5` through the '-' boundary and billed $5/$25 with $0.50
  cache reads. Anthropic charges $4/$20 and bills cache reads at 0.05x
  ($0.20). On the dev corpus since 2026-09-01 (`--mode calculate`), Opus
  5.5 dropped from $494.65 to $276.32 and gpt-6.1-sol rose from $0 to
  $14.56 on 56M tokens; the total moved from $5,531.82 to $5,328.05.
- **Gemini 4 Argon is knowingly unpriced.** It's Fairwind-only, Google
  publishes no API model id, and the rate card has no row. The tracker
  quotes an announced $2/$10 intro (cached $0.10, then $4/$20). Add a
  stanza once Google's card lists it with an id.
- **Ollama dropped three rows** from its table: deepseek-v4-flash, glm-5.1,
  and qwen3.5:397b. Their stanzas stay at the 2026-09-06 rate so older
  transcripts keep their spend.
- **Dates still pending from the last round:** gpt-5.6-sol's promotional
  rate (through at least 2026-11-21) and the Gemini Flash introductory
  price (through 2026-12-31).
- **Found outside this task, not acted on:**
  - `gpt-5.5-cyber` resolved onto `gpt-5.5`; fixed in v0.10.1 (above).
  - `gemini-3.6-flash` and `gemini-3.5-flash` had no stanza; priced in
    `ee9dfd2` (above).
  - The README's OpenAI caveat still says "Priority"; OpenAI renamed it
    Fast mode on 2026-07-30.

## Pricing refresh: releases 2026-08-07..2026-09-06 (2026-09-06) — released as v0.9.0

Prompted by Vinny asking for the last 30 days of releases, using
https://aireleasetracker.com/latest as the list. Every rate was verified
against the vendor's own card on 2026-09-06; the URLs sit in the block
comments of `pricing/default.toml`.

- [x] 1 — tracker list read (site is behind a Vercel JS checkpoint;
      curl and WebFetch get 429, the Chrome extension gets through)
- [x] 2 — rates collected: Anthropic, OpenAI, Google, Meta, xAI, Alibaba
      Cloud Model Studio, Ollama Cloud
- [x] 3 — red: five new pricing tests + the Luna assertions
- [x] 4 — green: new stanzas, repriced GPT-5.6 family, vendor blocks
- [x] 5 — fmt + clippy(-D warnings) + 220 tests green

### Resuming from here

- **Released 2026-09-07 as v0.9.0** (`4977792`, tag pushed, cargo-dist run
  34119374326 green, formula on the tap). On the dev corpus 0.8.0 -> 0.9.0
  moved claude-fable-5-1 $1,240 -> $768, gpt-5.6-sol $3,337 -> $2,600 and
  gpt-6-astra $0 -> $357 on 255M previously unpriced tokens; total
  $9,881 -> $9,225.
- **Fable 5.1 was silently mispriced on cache reads.** `claude-fable-5-1`
  used to resolve onto `claude-fable-5` and charge $1/M on cache reads;
  Anthropic bills 0.025x ($0.25). Cache reads dominate agentic sessions,
  so Fable 5.1 totals drop noticeably after this change.
- **Three rates carry dates.** Gemini 3.8/3.7 Flash are introductory
  through 2026-12-31 (then $1.50/$7.50, cache $0.15); `gpt-5.6-sol`'s
  $4/$20 is promotional through at least 2026-11-21; Ollama's DeepSeek
  rows are the weekday-peak rate with off-peak at exactly half (values
  unchanged, now documented). Revisit each on its date.
- **Knowingly unpriced from the tracker:** Nemotron 3.5 Lightning (free on
  NVIDIA's endpoint, not on Ollama Cloud, third-party rates vary), Muse
  Glimmer and Qwen3.8-27B (open weights, local rule). GLM-5.3 and
  GLM-5.3-Flash were already priced through the Ollama rows and re-verified.
  DeepSeek-V4-Pro-0813 keeps the `deepseek-v4-pro` id and its Ollama row.
- **Restricted-program models:** `gpt-5.6-cyber` has a published rate and
  is priced; `gemini-3.8-flash-cyber` has none and is zero-rated with a
  `[shadow]` reference, because the '-' boundary would otherwise bill it at
  Flash rates.
- **OpenAI cache writes:** the flagship card now prints a 1.25x write
  column. Codex rollouts record no write tokens, so it only reaches a total
  through Pi transcripts. Older OpenAI rows still carry write = input.

## Ollama Cloud pricing (2026-08-31) — done

Prompted by Vinny sharing ollama.com's pricing table. Ollama Cloud is metered
per token, but every one of its ids carries a ':' and so fell under the
local-model rule that reports `name:tag` ids at $0. That hid 32.9M tokens of
`glm-5.3:cloud`.

- [x] `pricing/default.toml`: all 19 published rows plus their `<name>:cloud`
      twins (`68ba1e2`). The twin is load-bearing — lookup needs a '-'
      boundary, so the key `glm-5.3` does NOT match the id `glm-5.3:cloud`.
- [x] `auto` mode falls through a recorded cost of exactly zero (`4332134`).

**No heuristic changed.** The rule was already "a ':' id with *no pricing
entry* is local", so an explicit entry is sufficient and local tags keep
their correct $0. A regression test pins that `gemma4:12b` never resolves
onto the new `gemma4` stanza one '-' boundary away.

The second commit was the non-obvious half: pricing data alone left the
default report at $0, because Pi stamps `usage.cost.total = 0` on all 211 of
its Ollama records and `auto` preferred that over the table. Default-mode
effect: `glm-5.3:cloud` $0.00 -> $46.59; Bedrock Opus $3.62 unchanged
(non-zero, still preferred); local tags $0.00 unchanged (no entry).

### Resuming from here

- **`auto`'s contract changed for every provider**, not just Pi: a record
  carrying `costUSD: 0` on a priced model now gets table rates. README and
  `docs/SCHEMA.md` state it.
- **Three ids are knowingly ambiguous.** `gpt-oss:120b`, `gpt-oss:20b` and
  `qwen3.5:397b` are billed on Ollama Cloud but identical to a local pull.
  Vinny chose to price them as cloud; the local-override recipe is in
  `pricing/default.toml` at the point someone would need it. If local runs of
  those ever show up in the corpus, revisit.
- **Cache-write rates are 0, deliberately.** Ollama publishes no write rate;
  deriving one from the 1.25x/2x input multipliers would be a guess printed
  as a number. Revisit only if Ollama publishes one.

## Pi provider (2026-08-31) — done, unreleased

Spec `tasks/spec.md`; decision recorded in `docs/adr/0003-pi-provider.md`.
Pi's transcripts were invisible: not a default root, and the line shape
matched none of the three formats `Provider::External` sniffs. One machine's
sessions held 23M uncounted tokens, incl. $89 of `gpt-5.5-pro`.

- [x] 1 — `discover.rs`: `Provider::Pi`, `default_roots` gains `pi_agent_dir`,
      `project_name` returns the `(pi)` placeholder (`5a510eb`)
- [x] 2 — `record.rs`: Pi fields on `RawUsage`, `role` on `RawMessage`,
      `pi_token_usage()`, the `Provider::Pi` parse branch (`5a510eb`)
- [x] 3 — `cli.rs` + `main.rs`: `ProviderArg::Pi`, `PI_CODING_AGENT_DIR`
      (`5a510eb`)
- [x] 4 — `tests/cli.rs` integration + Pi fixture (`c8e4c81`)
- [x] 5 — `docs/SCHEMA.md` + README: Pi layout, records, cache-TTL caveat
      (`c8e4c81`)
- [x] 6 — verified: 210 tests, fmt + clippy(-D warnings) green at each commit

Ground truth: verified against the real `~/.pi/agent/sessions` corpus inside a
proven-stable read window (see `tasks/lessons.md`) — all six models match an
independent Python oracle exactly on input, output, cache write, cache read,
total, and cost. **36,755,778 tokens and $93.29 that tycho previously counted
at zero**, of which $89.67 is `gpt-5.5-pro` and $3.62 is Bedrock-routed Opus
priced only because Pi records its own cost.

### Resuming from here

- **Not released:** no version bump, no tag. Pi adds spend to historical
  totals, so call that out in release notes the way the Codex backfill was.
- **Deferred by design (spec "Out of scope"):** the External `--dir` sniffer
  still does not recognize the Pi envelope; the pricing table still cannot
  resolve Bedrock region prefixes (`us.` / `eu.` / `apac.`), so
  `--mode calculate` reports $0 for `us.anthropic.*` while the default `auto`
  mode reports Pi's own figure.
- **Meta Muse is NOT covered.** Its logs are at
  `~/.local/share/muse/sessions/<yyyy>/<mm>/<dd>/<uuid>/session.jsonl`, an
  event-sourced envelope with usage nested at `payload.event.record.quantity`
  under `payload_type: "runtime.session"`, no model id on the usage record (it
  comes from separate `run.model.configured` events), and microsecond-epoch
  `recorded_at` that `bounded_epoch` rejects. Needs its own design.
- **Resolved, not a pending bump:** `pricing/default.toml` used to say Sonnet 5
  intro pricing ended 2026-08-31 and should rise to $3/$15. Anthropic made the
  $2/$10 rate **permanent** on 2026-08-11 and cancelled the increase, verified
  2026-08-31 against the live docs. tycho's rates were already right; only the
  misleading comment changed. Do not "fix" those rates to $3/$15.

## Phase plan (spec §10)

- [x] Phase 0 — recon, `docs/SCHEMA.md`, plan sign-off (2026-07-04)
- [x] Phase 1 — parse & report: discovery, streaming parser, dedupe,
      aggregation, `tycho daily` with table + `--json`, fixtures, tests
- [x] Phase 2 — breadth: monthly/sessions/projects/models/doctor, `--csv`,
      rayon, benchmark script (2026-07-04)
- [x] Phase 3 — money: pricing engine, cost modes, rust_decimal, `cache`
      report (2026-07-04)
- [x] Phase 4 — live: ratatui dashboard (2026-07-04)
- [x] Phase 5 — ship (stretch): A billing-blocks, B cargo-dist, C Homebrew
      tap, D vhs demo — all done (2026-07-04)
  - [x] 5A — `tycho blocks` (2026-07-04)
  - [x] licensing — MIT (LICENSE + Cargo.toml, 2026-07-04)
  - [x] 5B — cargo-dist release automation + install docs (2026-07-04)
  - [x] 5C — Homebrew tap (folded into 5B; repo + formula config done)
  - [x] 5D — vhs demo (demo.tape + demo.gif, embedded in README, 2026-07-04)

## Phase 5B review (at gate, 2026-07-04)

- cargo-dist 0.32.0 wired: `dist-workspace.toml` (5 targets, shell/powershell/
  homebrew installers, tap = vscarpenter/homebrew-tap, formula = tycho),
  generated `.github/workflows/release.yml`, `[profile.dist]` +
  repository/homepage in Cargo.toml.
- `dist plan` resolves all five targets + three installers clean; fmt/clippy/
  release/tests still green. README Install section rewritten (cargo/source
  works today; brew/shell/ps installers ship with each tagged release).
- Public tap repo created: github.com/vscarpenter/homebrew-tap.
- Boundary held: NO release cut. release.yml publishes only on a `v*` tag.
- REMAINING for a real release (needs Vinny): add a `HOMEBREW_TAP_TOKEN`
  repo secret (PAT with write to homebrew-tap), bump version if desired, then
  `git tag vX.Y.Z && git push --tags`.
- Next: 5D (vhs demo) — its own design gate.

## Phase 5A review (at gate, 2026-07-04)

- `tycho blocks`: activity-anchored 5-hour billing windows (ccusage-style),
  built as a stateful fold over sorted events (not a group-by); the block
  containing an injected `now` carries a linear cost projection (Decimal) plus
  token/burn estimates (f64). `--json` contract; `--csv` rejected.
- 8 blocks tests (6 unit + 2 integration); 139 tests total, all TDD;
  fmt/clippy(-D warnings) green at every commit. Verified the real table
  against fixtures (4 windows, total 1,510).
- Public repo live at github.com/vscarpenter/tycho-cli; CI green on
  ubuntu/macos + release + windows (actions/checkout@v5).
- Design/plan under `docs/superpowers/{specs,plans}/2026-07-04-billing-blocks*`;
  learning note `docs/learning/phase-5.md`.
- Next: 5B (cargo-dist) — needs its own design gate.

## Phase 2 + 3 review (at gate, 2026-07-04)

- 110 tests (90 unit + 20 integration), all TDD; fmt/clippy(-D warnings)
  green at every commit.
- Ground truth vs independent jq oracles on the real 549 MB corpus (frozen
  ≤2026-07-03 window): models/monthly/sessions token totals exact;
  calculate-mode cost exact to the limit of f64 (oracle 3420.6745642999927
  vs tycho's exact 3420.6745643).
- Benchmark: 502 MB synthetic corpus scans in 0.30 s; real corpus 0.09 s
  (target < 3 s).
- Crate-list amendments to flag: chrono-tz + iana-time-zone (P1, tz),
  rayon/csv/rust_decimal (pre-approved), toml (parser for the spec's chosen
  format). `directories` was NOT needed (env + home cover the spec paths).
- README shipped with §13 content: install, quickstart, real sample output,
  accuracy caveats, privacy statement, ccusage credit.

## Phase 4 review (at gate, 2026-07-04)

- `tycho live`: ratatui dashboard, 2 s refresh on a background scan thread
  (mpsc snapshots), three tabs (Overview/Sessions/Models), 10-min burn
  sparkline, cache gauge, mtime-based active-session detection. `q`/`Tab`
  keys; `--json`/non-TTY prints one snapshot and exits.
- 129 tests (108 unit + 21 integration), all TDD; fmt/clippy(-D warnings)
  green at every commit. Pure `DashboardState::derive` (injected `now`) is
  unit-tested; views verified against a ratatui `TestBackend`; the JSON
  snapshot path has an end-to-end CLI test.
- Verified in a real PTY: enters/leaves the alternate screen, runs the
  redraw loop with live data, quits cleanly on `q` (exit 0), restores the
  terminal.
- New crate: `ratatui` (pre-approved P4); crossterm consumed via
  `ratatui::crossterm` re-export. `scan::scan_files` seam added so live
  discovers once and reuses the list for both mtimes and parsing.
- Design/plan under `docs/superpowers/{specs,plans}/2026-07-04-live-*`.

## Cost truthfulness (2026-08-09) — done, unreleased

Prompted by a tycho-vs-ccusage reconciliation. tycho was correct everywhere
the two disagreed (Codex coverage, streaming-dedup tie-break, 1h cache
pricing); the investigation surfaced three places tycho itself lost data it
had already parsed. Spec + plan under
`docs/superpowers/{specs,plans}/2026-08-09-cost-truthfulness*`.

- [x] Codex model backfill (`30818c8`) — token_count before turn_context kept
      the zero-rated `codex-unknown` placeholder. Backfills from the file's
      first turn_context; counted as "Codex models backfilled" in doctor.
      Real corpus: 3,360 events, bucket 434,311,580 → 27,380,832 tokens,
      **+$311.28** previously priced at $0. Historical totals now increase.
- [x] Cache TTL split (`8c6c855`) — `cache` gains Write 5m / Write 1h columns
      and a premium sentence. Real corpus: 72.8% of writes use the 1h TTL,
      costing $335.02 over the 5m rate. Added `cache_contract` JSON test, which
      the module had never had.
- [x] Shadow estimates (`bb7b036`) — `[shadow]` section maps zero-rated ids to
      a priced reference; doctor reports unpriced tokens + estimate. Real
      corpus: 419,779,330 tokens across 6 models, $176.64. Diagnostic only.
- [x] `4b9eefa` is unrelated rustfmt 1.9.0 drift that already failed at HEAD,
      split out so the feature commits stay clean.

191 tests, fmt + clippy(-D warnings) green at every commit. Not released:
no version bump, no tag.

### Resuming from here

- **Next if releasing:** bump version, tag `vX.Y.Z`. The backfill changes
  historical totals, so call that out in the release notes — README accuracy
  caveats already warn about it.
- **Deferred by design (see spec "Out of scope"):** a global `--shadow` flag
  exposing the estimate on daily/monthly/models; a `tycho audit` command;
  broader local-LLM support (already handled — 0.011% of the corpus and
  genuinely free).
- **Open question worth revisiting:** `[shadow]` maps the legacy codex labels
  to `gpt-5.4` as the same-generation priced model. That choice is a judgment
  call, not a fact; revisit if those labels turn out to bill differently.
- **Unchanged pre-existing item:** `rust-toolchain.toml` pins `channel =
  "stable"` rather than a version, which is what let rustfmt drift in. Pinning
  it would prevent a repeat.

## Resuming from here (v1, superseded by the section above)

- v1 definition of done (§13) was met at the Phase 3 gate; Phase 4 (live)
  is complete pending Vinny's gate review.
- Next: Phase 5 stretch (vhs demo, LICENSE files, cargo-dist, Homebrew tap,
  billing-blocks report).
- CI has never run remotely (no GitHub remote configured yet) — push and
  verify before calling CI green.
- ~~pricing/default.toml notes Sonnet 5 intro pricing ends 2026-08-31 —
  bump to $3/$15 after that date.~~ Superseded 2026-08-31: Anthropic made
  $2/$10 permanent on 2026-08-11. No bump; rates stay as they are.
