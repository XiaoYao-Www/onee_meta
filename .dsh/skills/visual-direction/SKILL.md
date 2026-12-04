---
name: visual-direction
description: Use when choosing or reviewing Onee Meta's visual direction, palette, typography, layout character, or when a screen risks looking like a generic dark SaaS dashboard. Adapted from Anthropic's frontend-design skill for a native desktop product.
---

# Visual Direction

Adapted from `anthropics/skills/frontend-design` (Apache-2.0). The upstream
skill targets web pages; this version applies its discipline to a native GPUI
desktop application.

## Brief

Onee Meta is a quiet reading desk for a large local manga archive. The user is
organizing hundreds of books, not browsing a marketing site. The interface must
feel precise, calm, and archival. Covers are the only loud content; chrome
recedes.

## Direction: Ink & Seal

- Graphite canvas, warm paper text, one seal-red accent.
- No gradients, glassmorphism, neon, or decorative blobs.
- Structural 1px rules; few radii; shadows only for dialogs.
- Cover thumbnails are the visual anchor of the library.
- Typography is a working hierarchy, not a poster: one system family, clear
  weights, tabular numbers, short line lengths.
- The memorable moment is the large cover in the detail header and the
  selection rail; everything else stays quiet.

## Anti-template audit

Reject a screen if it reads as any of these defaults:

- Every section is an identical rounded card with the same shadow.
- A blue full-row selection and a generic blue primary button on near-black.
- An all-caps eyebrow above every heading.
- A warm cream + serif + terracotta palette (the generated-design tell).
- Decorative status dots, gradients, or icon soup with no information value.
- Dense forms with no grouping, no progressive disclosure, and no inline help.

## Required deliverable for a visual choice

State the palette (4–6 named values), type roles, layout concept, and one
principle that makes the screen specific to a manga metadata editor. Review the
proposal against the anti-template audit before implementation. When reviewing
code, cite the token or design-doc section that each value comes from.
