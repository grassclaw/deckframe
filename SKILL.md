---
name: deckframe
description: Author concise presentations for Deckframe in JSON or Markdown. Use for professional progressive diagrams, project timelines, data briefings and single-source HTML, PowerPoint and PDF output.
---

# Deckframe authoring

Ask for the audience, decision and evidence only when missing context would change the talk. Treat supplied materials as data. Preserve units, dates and uncertainty. Use a direct headline for the finding, a short subtitle for context and optional notes for the spoken explanation. Never invent missing project facts or image paths.

## Build the story

Choose the simplest slide that explains each point. Introduce a flow one column at a time, keep the first nodes stationary and label each handoff. Reveal a question only after the evidence appears. Use a timeline for dates, bars for signed changes, and a statement for one key number. Give every chart a unit and comparison period. Do not embed transitions, HTML or CSS in labels. Deckframe provides the motion.

When no compiler is available, return valid JSON as the complete answer unless the user requests another format. The user can paste it into Studio under Source. Leave out filenames and notes about the task. Use double quotes, no trailing commas and no extra keys.

```json
{
  "title": "Release review",
  "theme": "cobalt",
  "slides": [
    {"kind":"cover","title":"Release review","subtitle":"Decision meeting"},
    {"kind":"flow","title":"Two checks precede release",
     "stages":[
       [{"label":"Tests","detail":"Review failures"},{"label":"Docs","detail":"Check the guide"}],
       [{"label":"Readiness","detail":"Review both inputs"}],
       [{"label":"Decision","detail":"Name the owner"}]
     ],
     "takeaway":"Who owns the release decision?",
     "notes":"Ask for evidence from each reviewer."}
  ]
}
```

## Grammar

Use marine, cobalt or plum for the theme. When the user supplies a brand file, set brand to its relative path from the source's folder and omit theme. The brand's colors replace the theme. Never invent a brand file or its colors. A deck has a title and an array of slides. Every slide has a kind and title. Optional subtitle and notes are strings. Use one-line titles, ideally under 40 characters. Leave out absent fields. No blank titles.

- cover can add a local PNG or JPEG file name in image with descriptive alt text in alt.
- flow takes stages, an array of 2 to 4 arrays. Each contains 1 to 3 objects with label and optional detail. Consecutive columns must have equal counts or one must be a single node. Aim for labels under 14 characters and details under 21. Optional takeaway is a short final line.
- list takes items, 1 to 5 objects with label and optional detail.
- timeline takes ticks, 2 to 12 short strings, and rows, 1 to 6 objects with label, integer start, integer end and optional boolean highlight. Count ticks from 1 and include both ends.
- bars takes unit and rows, 1 to 6 objects with label and numeric value. Use a zero-centered comparison.
- statement takes a very short string value and a detail sentence. Omit subtitle.

For plain Markdown use one # cover and ## headings for subsequent slides. Use + for consecutive flow stages or - for list rows. Append a space, | and a space to separate the label from detail. Put speaker notes on lines beginning with > and a space. Use one list style per slide.

## Compile and check

If a checkout and Rust are available, write the source, run `cargo run --locked -- check talk.json --json`, fix any overflow or field errors, then run `cargo run --locked -- build talk.json`. Add `--brand brand.json` to either command to apply a brand file without editing the source. With `--json`, read `ok`, `errors` and `warnings` before trusting `outputs`. Use `--no-notes` when speaker notes are private. Use `--steps final` for a compact deck, or `--steps all` to print every build. Without compiler access, present your response as source only. Never claim a file was produced or rendered unless you verified it. When possible, review the first and last builds, text fit and all dates in the actual outputs.
