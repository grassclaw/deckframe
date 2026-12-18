---
{
  "repo": "deckframe",
  "schema": "phases/v1",
  "current_phase": "M1",
  "updated": "2026-12-18",
  "phases": [
    {
      "id": "M0",
      "title": "Build a deck from a single source",
      "status": "done",
      "completed": "2026-12-18",
      "depends_on": [],
      "subphases": [
        {
          "id": "M0.1",
          "title": "Build a deck from a single source",
          "status": "done",
          "deliverables": [
            {
              "id": "M0.1-d1",
              "done": true,
              "desc": "Three output formats"
            }
          ],
          "acceptance": [
            {
              "id": "M0.1-a1",
              "met": true,
              "check": "Verify progressive and completed builds with hack/acceptance/m0.sh",
              "method": "e2e"
            }
          ]
        }
      ]
    },
    {
      "id": "M1",
      "title": "PowerPoint handoff",
      "status": "done",
      "completed": "2026-12-18",
      "depends_on": [
        "M0"
      ],
      "subphases": [
        {
          "id": "M1.1",
          "title": "PowerPoint handoff",
          "status": "done",
          "deliverables": [
            {
              "id": "M1.1-d1",
              "done": true,
              "desc": "Desktop playback without repair"
            }
          ],
          "acceptance": [
            {
              "id": "M1.1-a1",
              "met": true,
              "check": "Play the handoff and reverse the last reveal in desktop PowerPoint",
              "method": "viewer"
            }
          ]
        }
      ]
    }
  ]
}
---

# Delivery evidence

M0 covers the local CLI on macOS with Rust 1.99 and Poppler. Run `./hack/ci.sh`. The automated command checks the six-slide fictional fixture, 18 builds, the compact alternative and stripped notes. Run browser verification independently as documented in [contributing](../CONTRIBUTING.md).

M1 is a separate manual observation on 2026-12-18. PowerPoint for Mac 16.118 opened the initial example deck, reported 18 slides with notes and transitions, and advanced from build slide 5 to 6 and back. The completed diagram displayed the closing question. The tested PPTX, before adding the fictional example label to its cover, had SHA-256 `d9f638052f0782103d9e8ef4033b26eea090d195ef840abaecc83a35f97f7831`. No Windows claim follows from this check. Repeat [the viewer procedure](../hack/acceptance/office.md) on changes to the exporter.
