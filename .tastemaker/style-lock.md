# Style lock – Brighton Journey (YA Milestone Tracker)

Reuse these tokens for every new screen. Change them only on an explicit
direction change, and record the change in `decisions.log`.

## Direction
- **Thesis:** a quiet, pastoral companion for a weekly habit. Calm green on
  warm paper. Serif for headings and Scripture, sans-serif for the interface.
- **Surface:** app shell, phone-first (max width 440px). No marketing hero.
- **Mood:** calm / trustworthy. Low variance, low motion, medium density.
- **Principle:** never compare members. No ranks, no averages per person.

## Color contract
| Token | Hex | Use |
|---|---|---|
| ink | #1f2a24 | body text |
| paper | #fbfaf6 | page |
| surface | #ffffff | cards, inputs |
| sunk | #f4f2ec | pressed / hover rows, dev bar |
| green | #2f5d50 | primary action, active tab, stage reached |
| green-soft | #e8f0ec | success chips, reflections, flash |
| muted | #5f645e | secondary text |
| line | #e4e0d6 | borders, empty stage cells |
| amber / amber-soft | #7a5c14 / #f6efdc | waiting, "let's chat", "being finalised" |
| danger | #8a3b2a | Delete |

Text-safe pairings in use: ink on paper and surface; muted on paper and
surface; green on paper, surface and green-soft; #fff on green; amber on
amber-soft; danger on surface.

## Type
- Headings and verses: Georgia (system serif), weight 600,
  letter-spacing -0.02em.
- Interface: system sans-serif, 16px base, line-height 1.5.
- Numbers: `tabular-nums`. Body copy: max 65ch.

## Density & spacing
- Scale: 4 / 8 / 12 / 16 / 24 / 32 (`--s1`..`--s6`). Card padding is 16px;
  gaps between cards are 12px.
- Radii: 8px (controls) and 12px (cards).
- Tap targets: at least 44px for buttons and inputs, 36px for small actions,
  48px for pick rows.

## Motion
- `--ease-out: cubic-bezier(0.23, 1, 0.32, 1)`. Never `ease-in`, never
  `transition: all`.
- Press: `scale(0.97)` for buttons, `scale(0.985)` for rows and cards, 160ms.
- First-paint list stagger: 260ms, 40ms apart, capped at 150ms.
- Progress bar: `transform: scaleX` only.
- Hover only under `(hover:hover) and (pointer:fine)`.
- `prefers-reduced-motion`: no movement.

## Assets
- Icons: Lucide via Iconify (ISC licence, no attribution needed), stored in
  `crates/web/templates/icons/`. One set only, drawn in `currentColor`.
- No photography and no illustrations in the app shell.

## Copy
- No em dashes in shown copy.
- Growth language ("room to grow together", never "lacking").
- Use "stage", not "tier".
