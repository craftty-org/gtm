# Fonts / Glyph Protocol

This folder ships the font assets referenced by GTM's icon/glyph selection.

- `spotify.ttf` / `spotify.woff2` — Spotify icon/UI font (default)
- `lineto-circular-*.ttf` — Lineto Circular family (Lineto option)

## Glyph Protocol

GTM uses a small glyph-protocol mapping (`gtm/src/glyphs.rs`) that assigns stable
icon names (play/pause/next/prev/queue/etc.) to glyphs for the selected font set.
The default font set is **spotify**; users can switch to **lineto** via config
(`icon_font = "spotify" | "lineto"`) or the command palette action "Cycle Icon Font".

The mapping is the source of truth for icon glyphs used by the app UI.
