# Neumorphic theme: capability notes and the degraded pack

Status: design note for `samples/addons/neumorphic-dev/`. The pack is a **degraded**
neumorphic theme, not a full one. This note records what the add-on theme schema can express,
what neumorphism needs and the schema cannot do, the smallest Rust extension that would close
the gap, and the palette/contrast/DPI rules of the shipped pack.

## 1. Verdict

The theme mechanism has no shadow, elevation, inset or border-colour token. Neumorphism's two
defining devices — a light and a dark soft shadow in opposite directions (raised) and the same
two shadows turned inward (inset) — cannot be expressed. A data-only add-on can match the
**palette** (one hue family, shallow tonal steps, low-contrast edges) and the **corner
softness**, but not the depth. The shipped pack says so in its manifest and in this note; it must
not be described as a full neumorphic theme.

## 2. What the add-on theme schema can express

An add-on only supplies a `[[theme]]` table. The app derives its design tokens from it; it is
not a stylesheet.

| Axis | What is selectable | Limits |
|---|---|---|
| Colours | 26 Catppuccin-named palette slots (`rosewater` … `crust`), `#rrggbb` or `#rrggbbaa` | About 60 UI tokens are derived from them with fixed offsets (`crates/csm-ui/src/theme.rs:370-453`); a token cannot be set on its own |
| Terminal | 20 colours: ANSI 0–15, `foreground`, `background`, `cursor`, `selection` | The only part that maps 1:1; no bold/bright flag semantics beyond ANSI 16 |
| Corners | `corners = "rounded" \| "square" \| "soft"` | Three presets: 1x, 0x, 1.5x of the built-in radii (`crates/csm-core/src/addons/theme.rs:112-134`) |
| Borders | `borders = "flat" \| "bevel"` | One hairline, or the classic 2-px hard 3D edge; no width, colour or soft edge (`crates/csm-core/src/addons/theme.rs:136-155`) |
| Title bar | `background`, `text`, `inactive_background`, `inactive_text` | The only component with four explicit colours (`crates/csm-core/src/addons/theme.rs:171-177`) |
| Fonts | `ui_font`: `default` / `mono` / a `.ttf`/`.otf` in the add-on folder; `ui_font_scale` 0.5–2.0; `terminal_font` | One UI family for the whole app (three weights stay Figtree's), no per-role family, weight, line height or letter spacing |
| Spacing | — | `space`/`size` are compile-time constants (`crates/csm-ui/src/theme.rs:726-997`); not theme-addressable |
| Shadows / glow | — | `shadow` and `scrim` are fixed per base theme (`crates/csm-ui/src/theme.rs:205-206, 276-277, 420-421`); window/popup shadows are fixed offsets/blur (`:1188-1189`) and are switched off under `bevel` (`:1212-1223`) |
| Transparency | Per-slot alpha in the hex colour | Token alpha is the base token's alpha scaled by the slot's alpha (`shift`, `crates/csm-ui/src/theme.rs:469-479`); no per-token alpha control; UI opacities are constants |
| Icons | — | Built-in SVGs tinted from tokens (`crates/csm-ui/src/icons.rs:26-45`); no icon set or per-icon colour |
| Gradients / images | — | Solid `Color32` fills only; no background image, gradient or texture |
| Per-state colours | Indirect only | Hover = `surface1`; selected row = `surface0` + offset; pressed has no token of its own (`bevel` sinks by 1 px, flat buttons keep their fill); disabled = alpha. No separate idle/hover/pressed/selected tokens |
| Status colours | 5 accent slots + `overlay1` | `working`→`blue`, `approval`→`peach`, `question`→`yellow`, `done`→`green`, `error`→`red`; `idle`/`asleep`/`starting` all → `overlay1` (`crates/csm-ui/src/theme.rs:407-414`). “Exited” is Idle with another word (`crates/csm-ui/src/model.rs:272-274`) |
| Validation | Parse + WCAG warnings | `text` on `base`/`mantle`/`crust`/`surface0`, `subtext1` on `base`, `overlay2` on `base`, terminal fg/bg (`crates/csm-core/src/addons/theme.rs:446-463`) |

Source references: `docs/addons.md:170-279`, `crates/csm-core/src/addons/theme.rs`,
`crates/csm-ui/src/theme.rs`.

## 3. Neumorphism's needs vs. the schema

| Neumorphic device | Needed | Supported | Consequence |
|---|---|---|---|
| Raised surface | Two soft shadows (light from top-left, dark from bottom-right) around the same-colour face | **No** | Raised buttons/cards are flat fills with a 1-px hairline |
| Inset surface | The same two shadows inside the edge | **No** | Inputs cannot look pressed-in; `field` is derived *lighter* than `base` |
| Soft edge | Blurred, very low-contrast boundary; no visible line | **No** | `flat` is a 1-px hairline; `bevel` is the opposite (hard 2-px 3D) |
| Elevation levels | Several shadow depths (card, popup, dialog) | **No** | One window shadow, one popup shadow; both fixed |
| Same-hue face | One background colour for window, sidebar, cards | **Partly** | `base`/`mantle`/`crust`/`surface0…2` give steps, but offsets are fixed and shared |
| State via depth | Press sinks, hover lifts | **No** | State is fill colour and 1-px border only |
| Muted dual-tone status | Distinct status colours that also differ in luminance/shape | **Partly** | 5 statuses have their own accent; idle/asleep/starting share one colour but keep distinct glyph shapes (`crates/csm-ui/src/icons.rs:108-149`) |
| Background texture / gradient | Subtle gradient or noise on the face | **No** | Solid fill only |
| Large radii | 12–20 px+ corners | **Partly** | `soft` gives 1.5x: 6→9, 8→12, 10→15 px |

Everything in the “No” rows is a schema/rendering gap, not a palette problem. A near-colour
1-px outline is not a soft shadow; the pack does not pretend otherwise.

## 4. Minimum extension (not implemented; needs approval)

Real neumorphism needs new tokens **and** new painting. The smallest credible change:

1. `crates/csm-core/src/addons/theme.rs`: add an optional `[theme.style.shadow]` table:
   `color_dark`, `color_light` (`#rrggbbaa`), `distance` (0–12 px), `blur` (0–32 px), and an
   `inset` switch for fields. Validate ranges like `corners`/`ui_font_scale`; unknown keys are
   problems, not failures. This is schema only and stays data.
2. `crates/csm-ui/src/theme.rs`: carry the values in `StyleTokens`; stop deriving shadow colours
   from the base theme. Existing `Visuals::window_shadow`/`popup_shadow` can use them, but that
   alone is still a drop shadow, not neumorphism.
3. `crates/csm-ui/src/widgets.rs` (the real work): a `paint_soft_shadow(painter, rect, radius,
   raised|inset, tokens)` helper. egui has no arbitrary-rect blur, so this needs either layered
   translucent rounded rects with a falloff (cheap, may band) or a small mesh/blur pass. Call it
   from `card_frame`/`Panel`, `button`, `paint_icon_button`, `pop_frame`, menu rows, and the
   selected row.
4. `crates/csm-ui/src/screens/{board,sidebar,panes,settings}.rs`: fields and terminal frames are
   drawn by egui widgets or plain rects; those paths need inset or raised shadows too.
5. Tests: golden screenshots, the token/contrast tests, and a performance check with many panes
   (each shadow is extra translucent geometry per frame).

Risks: frame cost with many panes; banding at fractional DPI; a large screenshot-golden churn;
interaction with `bevel`; the “screens never write a colour or size” source test. Until this is
approved, the pack stays data-only and degraded.

## 5. The shipped pack

Folder: `samples/addons/neumorphic-dev/` — `addon.toml` only (no fonts, no code).
Add-on id `neumorphic-dev`; themes `neumorphic-dev.neumorphic-light` (base `light`, primary) and
`neumorphic-dev.neumorphic-dark` (base `dark`, secondary). Both use
`corners = "soft"`, `borders = "flat"`, Figtree (default), 26 palette slots and 20 terminal
colours.

### Light palette (`neumorphic-light`)

| Role | Slot | Hex |
|---|---|---|
| Face (window body, cards) | `base` | `#e0e5ec` |
| Sidebar, title bar | `mantle` | `#dce1e9` |
| Deepest step (code) | `crust` | `#d3dae3` |
| Hairline, selected row | `surface0` | `#ccd4e0` |
| Hover fill | `surface1` | `#c0c9d6` |
| Strong hairline | `surface2` | `#b2bccb` |
| Body text | `text` | `#2f3542` |
| Secondary text | `subtext1` / `subtext0` | `#3c4350` / `#4a5160` |
| Muted / faint | `overlay2` / `overlay0` | `#5c6472` / `#8b93a1` |
| Status idle/asleep/starting | `overlay1` | `#6f7887` |
| Primary, working | `blue` | `#3b6ea5` |
| Done | `green` | `#4a8f5c` |
| Approval | `peach` | `#c2611c` |
| Question | `yellow` | `#b3862a` |
| Error | `red` | `#b3261e` |
| Cursor | `rosewater` | `#4f5d75` |
| Accents | `mauve`, `lavender`, `teal`, `sky`, `sapphire`, `pink`, `maroon`, `flamingo` | `#6b5b95`, `#5a6fa8`, `#1f7a70`, `#2f7f9e`, `#2f6f9e`, `#9c4d80`, `#8c2f39`, `#a25460` |

Derived surfaces: `field`/`pop` `#f0f3f6`, `row_hover` `#cdd4df`, `row_sel` `#d3dbe7`,
`hover` `#d0d9e4`, `muted` text `#4c5464`. Terminal: fg `#2b303b`, bg `#f2f5f9`, cursor `#3b6ea5`, selection `#c9d3e2`;
ANSI black `#343a46`, red `#b3261e`, green `#2f7d4f`, yellow `#8a6a00`, blue `#3b6ea5`,
magenta `#6b5b95`, cyan `#1f7a70`, white `#8a93a1`, brights `#5c6472`, `#93201a`, `#276b44`,
`#756000`, `#335f8f`, `#5a4d82`, `#1a6a62`, `#6f7887`.

### Dark palette (`neumorphic-dark`)

| Role | Slot | Hex |
|---|---|---|
| Face | `base` | `#2b303a` |
| Sidebar, title bar | `mantle` | `#292e37` |
| Deepest step | `crust` | `#232830` |
| Hairline, selected row | `surface0` | `#3a414d` |
| Hover fill | `surface1` | `#454d5a` |
| Strong hairline | `surface2` | `#525b69` |
| Body text | `text` | `#d9dee6` |
| Secondary | `subtext1` / `subtext0` | `#c3cad4` / `#aeb6c2` |
| Muted / faint | `overlay2` / `overlay0` | `#98a1ae` / `#6f7886` |
| Status idle/asleep/starting | `overlay1` | `#8a93a1` |
| Primary, working | `blue` | `#8fb4e0` |
| Done | `green` | `#8fc59a` |
| Approval | `peach` | `#dda05a` |
| Question | `yellow` | `#cfb45e` |
| Error | `red` | `#e07a78` |
| Cursor | `rosewater` | `#c9a0ae` |
| Accents | `mauve`, `lavender`, `teal`, `sky`, `sapphire`, `pink`, `maroon`, `flamingo` | `#b49ad6`, `#a9aede`, `#7fc4bd`, `#8bc4dc`, `#82b4d8`, `#cf8fc0`, `#d08a8f`, `#d18b9c` |

Derived: `field` `#303540`, `pop` `#303542`, `row_hover` `#313646`, `row_sel` `#3a414d`,
`hover` `#454d5a`. Terminal: fg `#d9dee6`, bg `#262b33`, cursor `#c9a0ae`, selection `#414957`;
ANSI black `#3a414d`, red `#e07a78`, green `#8fc59a`, yellow `#cfb45e`, blue `#8fb4e0`,
magenta `#b49ad6`, cyan `#7fc4bd`, white `#c3cad4`, brights `#5a6371`, `#f0928f`, `#a6d6b0`,
`#ddc77a`, `#a6c6ea`, `#c6b0e2`, `#96d4cd`, `#e6eaf0`.

### Layering rules in the degraded pack

| Layer | Token | How it reads |
|---|---|---|
| Window body, panes, cards | `bg` (`base`) | The face; cards get a 1-px `surface0` hairline |
| Sidebar, title bar | `mantle` | One shallow step down from the face |
| Board column | `mantle` (`crates/csm-ui/src/screens/board.rs:340`) | A recessed-looking band, but only by tone |
| Board card | `bg` + `surface0`/`surface2` stroke (`board.rs:418-423`) | Raised-looking card, but only by tone and hairline |
| Menu / dialog | `pop` + fixed window shadow | A conventional drop shadow, not a neumorphic one |
| Input / field | `field` (lighter than `base`) + `surface0` hairline | **Inverted** vs. neumorphism (a light well instead of an inset) |
| Row hover / selected | `hover` (`surface1`) / `row_sel` | Flat tonal change, no lift |
| Primary button | `blue`, text `on_accent` | Flat accent fill; pressed also `blue` (no sink) |
| Status | see paragraph below | Colour + distinct glyph |

Status: working `#3b6ea5`, approval `#8d4c11`, question `#7d5d0d`, done `#396c50`,
error `#b3261e`, idle/asleep/starting `#6f7887` (light); working `#8fb4e0`, approval `#dda05a`,
question `#cfb45e`, done `#8fc59a`, error `#e07a78`, idle `#8a93a1` (dark). Approval and
question are close in hue, so the app's shield/`?`/check/cross/ring/crescent/segments glyphs are
what actually separates them (`crates/csm-ui/src/icons.rs:108-149`). Idle, asleep and starting
share one colour and are likewise separated by shape only.

Button states (flat, no shadows):

| State | Secondary text button | Primary | Icon / toggle |
|---|---|---|---|
| Default | `field` fill, `surface0` hairline, `fg` | `blue` fill, `on_accent` text | transparent, `muted` glyph |
| Hover | `field` fill, `surface2` hairline | `blue` (unchanged) | `row_sel` fill, `fg` glyph |
| Pressed | same as default — flat has no pressed fill | `blue` (unchanged) | same as hover |
| Selected / on | — | — | `blue` at 14% tint, `blue` glyph |
| Focus | blue ring | blue ring | blue ring |

The only pressed treatment is `bevel`'s 1-px sink (`crates/csm-ui/src/widgets.rs:289-309`), which
this pack deliberately does not use.

What the pack does **not** achieve: outer/inset soft shadows, real pressed-in fields, raised
buttons, blur/glow, a borderless soft edge, per-state custom colours, a gradient/textured face,
or separately coloured idle/asleep/starting/exited. It is “neumorphic palette + soft corners”,
nothing more.

## 6. Contrast

Checked against WCAG 2 relative luminance. The first block is exactly what the app's parser
warns about (`crates/csm-core/src/addons/theme.rs:446-463`); the rest are UI pairs the sample
themes keep in `crates/csm-ui/src/theme.rs` tests.

| Pair | Light | Dark | Need |
|---|---|---|---|
| `text` on `base` | 9.71:1 | 9.80:1 | 4.5 |
| `text` on `mantle` | 9.36:1 | 10.09:1 | 4.5 |
| `text` on `crust` | 8.72:1 | 10.96:1 | 4.5 |
| `text` on `surface0` | 8.23:1 | 7.61:1 | 4.5 |
| `subtext1` on `base` | 7.86:1 | 8.02:1 | 4.5 |
| `overlay2` on `base` | 4.71:1 | 5.07:1 | 3.0 |
| terminal fg on bg | 12.09:1 | 10.53:1 | 4.5 |
| `fg` on `field` / `pop` | 11.03 / 11.03 | 9.09 / 9.07 | 4.5 |
| `muted` on `mantle` | 5.79:1 | 5.22:1 | 3.0 |
| working on `mantle` | 4.04:1 | 6.34:1 | 3.0 |
| approval on `mantle` | 5.04:1 | 6.01:1 | 3.0 |
| question on `mantle` | 4.64:1 | 6.72:1 | 3.0 |
| done on `mantle` | 4.66:1 | 6.90:1 | 3.0 |
| error on `mantle` | 4.98:1 | 4.69:1 | 3.0 |
| idle on `mantle` | 3.39:1 | 4.39:1 | 3.0 |
| primary text (`on_accent`) on `blue` | 5.01:1 | 6.89:1 | 4.5 |

No pair depends on hue alone for text: each status has its own glyph and a distinct hue/luminance
combination, and body/secondary text is neutral. The hairline `surface0`/`surface2` is decoration, not text; it
is deliberately low contrast (that is the one neumorphic trait the schema can give).

## 7. DPI notes

- Radii and hairlines are in points. `soft` turns 6/8/10 into 9/12/15; at 125–200% they scale
  with the UI, so the look stays proportional. The 1-px hairline becomes 1–2 physical pixels
  and can shimmer at fractional scale; egui's subpixel text binning is off for this UI
  (`crates/csm-ui/src/theme.rs:1175`), so do not rely on sub-pixel edges.
- With no shadow, there is no shadow distance/blur to scale. If the extension ships, express
  distance/blur in points and snap to whole physical pixels to avoid banding at 125%/150%.
- The face steps (`base` → `surface0`) are colour-only, so they survive scaling; on low-quality
  panels at 100% the hairline may disappear. Prefer `surface2` for critical boundaries.
- Icons are SVG and scale cleanly; fonts are Figtree (and Noto Sans SC for CJK) at the user's
  UI scale, so no palette-specific font hinting is needed.
- The terminal keeps the user's font size; terminal colours are independent of the UI scale.

## 8. Verification

- `cargo test -p csm-core --test sample_packs` passes with a new test for this pack; it covers
  manifest parsing, ids, full palettes, `corners`/`borders`, and the parser's contrast warnings.
  The full `cargo test -p csm-core` suite also passes (663 passed, 1 ignored).
- An equivalent script reproduced the token derivation and the UI-level contrast pairs above
  (statuses on `mantle`, `on_accent` on `blue`, `fg` on `field`/`pop`). All pass.
- Not verified: GUI rendering, screenshots and live theme switching — no display and no GUI
  system libraries in this environment; `cargo test --workspace` and the `csm-ui` tests were not
  built.
