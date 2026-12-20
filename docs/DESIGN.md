# Deckframe design, revision 1

2026-12-18. Source preview for speakers, writers and coding assistants. This document describes the contract under test.

## 1. Context
A speaker needs to explain how two inputs lead to one decision. Building the diagram three times lets deadlines and labels drift. The public fixture uses fictional construction dates. The engine knows nothing about scheduling or project systems.

## 2. Core constraint
Every reveal must leave the preceding diagram stationary. Compute layout once for the complete slide and attach a nonnegative step to each mark. Filtering those marks is the only operation a renderer needs to reconstruct a build.

## 3. Review findings and revisions
On 2026-12-18, a package that passed OpenXmlValidator and rendered in LibreOffice still produced a repair prompt in PowerPoint for Mac. A distinct theme part for the notes master resolved it. Acceptance now checks both relationship targets. A browser test also exposed a second active slide when loading a deep link. The player starts on the existing cover before applying a fragment. Chromium and WebKit exercised that link, reverse navigation, and stripping notes. The overflow fixture in tests/compiler.rs checks failure before output.

## 4. Architecture
```text
JSON or Markdown   ->  typed deck  ->  validated scene per slide
                                       |-- SVG groups + HTML player
                                       |-- DrawingML objects + slide notes
                                       +-- PDF pages + searchable text
```
The player owns time. The compiler owns positions, colors, wrapping and page membership. No format reads another format's output.

## 5. Subsystems
The schema describes syntax. Semantic checks reject unknown fields, malformed paths and text that fails the layout budget before writing artifacts. Asset paths are relative to the source directory. A brand file is a second, optional input shared with sibling tools. The scene derives one palette from its four colors, so no renderer knows whether a theme or a brand chose the colors. When the brand's ink on its paper reaches 4.5:1, every derived text color reaches 4.5:1 on its ground. When it does not, the deck builds with a warning and its text may be unreadable. See [rendering](design/rendering.md) for geometry and export semantics.

## 6. Repository boundary
One Rust package owns the command, source grammar, example and local renderers. It links no office automation or model SDK. Consumers use files and the JSON CLI result. Browser and office viewers are downstream readers.

## 7. Build roadmap
M0 starts with a single source file and ends with a usable HTML presentation, PDF and editable PowerPoint. Its proof is `hack/acceptance/m0.sh`. M1 covers interactive playback in desktop PowerPoint and needs a human viewer. See [phases](PHASES.md).

## 8. Risks and mitigations
PowerPoint font substitution may change line endings. Use explicit rows and an Arial-compatible measurement face. Reject unsupported glyphs rather than emitting invisible content. Embedded notes travel with a file and may be sensitive. Links to remote media and raw HTML are out of scope.

## 9. Verification
`hack/ci.sh` runs source tests and dispatches automated proof. The end-to-end fixture exercises branches, repeated steps, a local image and labels. A separate viewer check remains explicit. See [setup review](setup-review.md) for observations.

## 10. Prerequisites and decisions
A Rust toolchain and dependency access are build prerequisites. The compiled tool must run offline. Source changes are authoritative. Importing arbitrary office files, round trips and general-purpose drawing editors are out of scope.
