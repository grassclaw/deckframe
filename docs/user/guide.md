# From a question to a presentation

## First run

Use the preview bundle's dist/Studio.html or follow [the build instructions](../../README.md). The studio opens on a partly revealed diagram. Pick Replay slide and click in the right part of the player. The first advance adds the valve and the question about the support. The next joins both branches. The crew appears next, followed by the question. The left arrow undoes one step. Choose Present from start for the full deck.

Use the fields to change text. Select Source to edit structure, array lengths and ordering. Paste only JSON or select Markdown. Invalid input holds the last valid preview and blocks exports. Use Save source to retain work. Open file reads a saved source. Add image loads a named PNG or JPEG for this session. For a portable project, keep each referenced image next to the source and share those assets with the author. The three rendered formats embed their images.

## Command line

After `cargo install --path . --locked` try these commands from the repository root.

```sh
deckframe init talk.json
deckframe check talk.json --json
deckframe build talk.json --format html
deckframe build examples/handoff.json -o dist
deckframe build examples/handoff.json -o handout --steps final --no-notes
deckframe build examples/handoff.json -o walkthrough --format pdf --steps all
deckframe build examples/branded/tarnbeck.json
deckframe check talk.json --brand examples/branded/brand.json
deckframe schema
```

Init refuses to replace a file. Check parses and measures without exporting. Build replaces matching outputs after preparing all requested files. The output directory defaults to dist. Format accepts all, html, pptx or pdf. Steps accepts auto, all or final. JSON mode reports the title, logical slide count, full build count and paths, even when the requested target collapses steps. Every JSON result also carries tool, version, command, ok, errors and warnings, with three exceptions. Schema prints only the schema. A command syntax error prints usage text and exits with code 2. Help and version print plain text and exit with code 0. A failure prints the same object with ok set to false and the message in errors. Init lists the file it created in outputs. Source errors return exit code 1. Command syntax errors come from the argument parser. The schema describes the grammar, while check also measures renderable text and validates numeric ranges, links and layout.

## What to write

Use [the complete fixture](../../examples/handoff.json) alongside [the skill](../../SKILL.md). JSON requires title and slides. Theme defaults to marine. Cobalt and plum change color families.

A [brand file](../../examples/branded/brand.json) replaces the theme with your own colors. It follows [the brand schema](../../brand.schema.json): format version 1, a name, and primary, ink and paper as six-digit hex colors, with an optional secondary. Ink must have a lower WCAG 2 relative luminance than paper. Unknown keys are refused at every level except under voice, which takes any name. The mark, fonts and voice in the file are checked against the schema and are for other tools.

Name the file in JSON as brand, or pass `--brand` to check and build. In the source, brand is a relative path read from the source's folder. A blank or absolute path is refused, even when the flag is also given. The path may contain `..` on purpose, so one brand file can serve several projects. The file must be a regular file of at most 1 MB. An error about a brand file can quote the value it refused, so build only sources you trust to name the file. The flag wins over the source, and a brand wins over theme. Markdown has no field for it, so use the flag.

Ink and paper become the grounds and the text. Primary is the accent and secondary marks highlights and positive bars. When ink on paper reaches 4.5:1, Deckframe moves each accent toward ink or paper, and the flow tint toward paper, until all text reads at 4.5:1 on its ground. A brand whose ink and paper are closer than that builds with a warning and text that may be unreadable. See [the branded example](../../examples/branded/tarnbeck.json). A slide takes a title, kind, optional notes, and usually a subtitle.

| Kind | Fields | What advances |
| --- | --- | --- |
| cover | Optional image and alt, or text only | Whole slide |
| flow | stages of label and detail objects, optional takeaway | One column and its incoming links, then the takeaway |
| bars | unit and rows with label and numeric value | One signed bar |
| timeline | ticks and rows with label, start, end and optional highlight | One inclusive span per row |
| statement | value as a short string, detail as a sentence, no subtitle | Whole slide |
| list | items with label and optional detail | One row |

In flow, a single upstream node fans out. A single downstream node joins all preceding inputs. Otherwise matching rows connect in order. To join two rows and then branch into three, use an intermediate single node. In timeline, start and end refer to one-based tick positions. Ticks are equally spaced. Use uniform time increments.

Markdown supports a first-level cover heading, second-level slide headings, caption lines, quoted notes and either plus rows for a flow or hyphen rows for a list. Put a vertical bar with spaces on either side between label and detail. See [start.md](../../examples/start.md).

## Presenter controls

Click or swipe in the player. The left edge goes back. Arrow keys and Page Up or Page Down step through builds. Shift with an arrow skips builds. Home and End jump to the first and last view. O opens the outline, F requests full screen, N shows notes on the same screen, and Escape closes an overlay. A standalone HTML URL ending in #2.3 starts on the third view of slide two. Printing shows completed slides. The player respects reduced motion.

## Recovery

If a caption overflows, shorten it, change the layout or put the explanation in notes. For missing media, check case and local file names. A wider character set can require an unsupported glyph. See [limitations](limitations.md) before relying on specific viewers.
