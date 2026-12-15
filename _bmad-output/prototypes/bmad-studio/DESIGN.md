---
name: BMAStudio
description: Fullscreen Rust cockpit for the BMad Method — agents around a round table, skills as first-class catalog, filesystem is the database.
colors:
  # Dark-first (default). Light theme exists but is secondary; dark is the product.
  bg-dark: '#0F1115'
  bg-soft-dark: '#14171D'
  panel-dark: '#1A1E26'
  panel-2-dark: '#20242E'
  line-dark: '#2A2F3B'
  text-dark: '#E8EBF0'
  muted-dark: '#9AA3B2'
  faint-dark: '#5F6878'
  bg-light: '#F6F5F2'
  bg-soft-light: '#EFEDE9'
  panel-light: '#FFFFFF'
  line-light: '#E4E1DB'
  text-light: '#23272E'
  muted-light: '#6B7280'
  faint-light: '#A3ABAF5'
  accent: '#5AA2FF'          # cool blue — the single brand accent (dark)
  accent-deep: '#3D7FE8'     # gradient start, primary buttons
  accent-glow: '#6ED4F5'     # gradient end / highlights
  accent-soft: 'rgba(90,162,255,.13)'
  green: '#7ECF8E'           # status: done / available
  blue-story: '#6DB3F2'      # status: in progress
  purple: '#B98CF0'          # epic accent (story cards)
  yellow-risk: '#E5C07B'     # status: at risk
  red: '#E07A7A'             # destructive only
typography:
  fontFamily: "'Inter','SF Pro Display',-apple-system,'Segoe UI',Roboto,sans-serif"
  display:   { fontSize: '1.35rem', fontWeight: '700' }        # view titles, once per screen
  agent-name:{ fontSize: '.96rem',  fontWeight: '800', lineHeight: '1.25' }
  card-title:{ fontSize: '1rem',    fontWeight: '700' }        # compact hero tier
  body:      { fontSize: '.84rem',  lineHeight: '1.5' }
  caption:   { fontSize: '.74rem',  color: '{colors.muted}' }
  micro:     { fontSize: '.62-.68rem', letterSpacing: '.08-.22em', textTransform: uppercase, color: faint }
rounded:
  sm: '8px'      # mini buttons, inputs
  md: '11-13px'  # compact cards (hero tier), tiles
  lg: '14px'     # standard cards, palette rows
  xl: '20px'     # face-pop modals only — popups are the roundest things on screen
  pill: '9999px' # status badges, chips, tabs
spacing:
  sidebar-width: '264px'          # content min 235 + padding
  topbar-height: '~57px'
  gutter: '28-34px'               # main content horizontal breathing room
  card-pad-comfortable: '22px'
  card-pad-compact: '11-15px'     # hero pair tier (validated by user)
  tile-gap-band: '13px'
motion:                           # BMAStudio extension to the spec — signature timings
  face-pop-open:   '{ duration: .58s, curve: cubic-bezier(.22,1.45,.36,1), overshoot: scale(1.075) rotateY(4deg), settle-steps: [".982 @72%", "1.012 @88%"] }'
  slide:            '{ duration: .3s, curve: cubic-bezier(.4,0,.2,1) }'   # sidebar, epics dock, table shift
  hover-lift:       '{ transition: .15-.2s ease; translateY(-2..-3px) + accent border }'
components:
  button-primary:
    background: 'linear-gradient(135deg,{colors.accent-deep},{colors.accent})'
    foreground: '#F4FAFF'
    radius: '{rounded.sm}'
    shadow: '0 6px 18px rgba(74,140,240,.35)'
  agent-tile-round:
    width: '164px'
    padding: '7px 9px 8px'
    radius: '{rounded.md}'
    background: '{colors.panel-dark}'
    border: '1px solid {colors.line-dark}; hover → accent'
  status-presence-dot:
    work:   '{ colors.accent, glow 8px, pulse 1.6s }'
    free: '{colors.green}'
    away: '{colors.faint-dark}'
  epic-dock-tab:
    orientation: vertical (writing-mode)
    radius-left-only: '10px 0 0 10px'
    label-color-hover-open: '{colors.accent}'
  chat-bubble-me:   'linear-gradient(135deg,rgba(61,127,232,.28),rgba(90,162,255,.12)); border rgba(90,162,255,.4)'
  chat-bubble-ai:   '{colors.panel-2-dark}, border {colors.line-dark}'
---

## Brand & Style

BMAStudio is a **mission-control cockpit**, not a dashboard widget. It runs fullscreen, dark-first, and its premise is the BMad round table made literal: *you are at the center of the screen, the agents sit around you, and skills are what they carry.* The aesthetic posture is cool-blue aerospace instrument panels meets warm human team — generous negative space inside cards, dense information between them. Every surface answers one of two questions instantly: **who/what is working right now**, and **what should I do next**.

One accent, cool blue (`{colors.accent}`), means *live / actionable*. The amber that opened the exploration was rejected in favor of this steel-blue; status colors exist only for data (sprint states), never as brand decoration. Agent identity colors are data too — each agent owns its hue and it persists everywhere (tiles, drawer, chat header).

## Colors

- **Ink blues** (`bg → panel → line`) stack four near-black steps so elevation reads without shadows-heavy styling; panels always sit one step lighter than the surface behind them.
- **Accent blue family**: `accent-deep → accent-glow` gradients are reserved for *primary action* and progress fills. Flat `accent` tints (`accent-soft`) mark selected/active states (nav item, chip on, hovered tab).
- **Statuses** map to the four-color BMAD-GUI convention: green done, blue in-progress, grey todo, amber risk. Presence dots reuse them (pulsing accent = an agent is actually working).
- Light theme exists as a test dial only; it inherits structure and swaps ink + accents. Dark remains the shipped default — **do not** design new features that break dark first.

## Typography

Inter family throughout, one ramp with three density tiers validated on real screens: comfortable (.84 body), compact hero pair (titles .9–1rem), micro labels for all-caps section headers (`.62-.7`). Rules: agent names are the largest text inside any card — they outrank everything else in their tile; uppercase letterspaced micro-labels never exceed `.72rem`; description text never drops below ~.7rem at fullscreen distance.

## Layout & Spacing

Fixed grid shell: `sidebar 264px + fluid main`, both full-height, no window chrome — the OS frame is the only one. The sidebar **slides away** (300ms slide curve) via toggle or Ctrl+B and state persists; all content recenters smoothly when it does. Content padding stays airy (`{spacing.gutter}`); density is earned *inside* cards through tiered padding, never by shrinking global type.

Round-table mode: the circle lives in a flex zone that vertically centers it within ≥58vh of available space (never hard vh positions — recomputes on resize). Max circle width 940px keeps card spacing humane up to ~12 agents; beyond that, fall back to rows.

## Elevation & Depth

Shadow is a spotlight for *popups only* (`0 50px 100px rgba(0,0,0,.5)` + faint accent glow). Inside the app flatness rules: depth = background step changes and 1px hairline borders. Hover elevation (translateY -2/-3px + border color change) signals *interactive* — reserved for clickable cards.

## Shapes

Everything lives between `{rounded.md}` (working tiles/cards) and pills (labels, badges). The single exception that carries meaning: **{rounded.xl} is the face-pop modal radius** — a 20px corner says "this thing came toward you," it appears nowhere else in the shell.

## Components

- **Next-action hero**: compact card pair; state-machine recommendation with Play/Copy primary actions plus one row of contextual secondary pills ("Autres actions"). Accent edge-left + soft radial glow behind top-right corner — the only permitted decoration on a working card.
- **Agent tiles / round cards**: avatar + presence dot + name (largest text) + status pill + current task line; hover reveals Parler / Skill-habituel buttons (never persistent, never destructive).
- **Face-pop modal** (agent profile & chat): centered, {rounded.xl}, opens with the signature animation (`{motion.face-pop-open}`); closes in 200ms ease-out reverse — no elastic exit. Chat renders agent-proposed options as clickable cards (title + description), never plain text to retype.
- **Epics dock**: fixed right-edge panel hidden behind a vertical tab; hover opens with `{motion.slide}`, table shifts -185px, mouse-leave closes and recenters. Touch builds must add tap-to-pin (hover is desktop-only).
- **Command palette** (Ctrl+K): fuzzy match tolerant of typos ("brainstrom" → brainstorming), grouped results Skills/Agents, ↑↓ + Enter copies the command; phases ribbon feeds it pre-filtered queries.

## Do's and Don'ts

- ✅ Cool blue for anything live or actionable — status colors only inside data displays.
- ✅ Agent name always wins the typographic hierarchy of its card.
- ✅ New features get a home before they get pixels: sidebar nav → view, palette → command. Leave room (Documents, Sessions will grow).
- ❌ No new accent color, no amber, no gradient except primary actions and progress fills.
- ❌ No destructive action on bare click — round-table cards open the profile; invocation always has an explicit button.
- ❌ No elastic exit animations, no shadow inside the shell, no hover-reveal for critical actions (discoverability dies).