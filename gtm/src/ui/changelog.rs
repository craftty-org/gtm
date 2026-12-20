// Copyright (c) 2026
// Author: prjctimg <prjctimg@outlook.com>
// Borderless changelog modal overlay
//
// This is free software released under the GPL-3.0 license.

use crate::theme::AppTheme;
use crate::ui::*;

/// One changelog entry: a heading and the lines under it.
#[derive(Debug, Clone)]
pub(crate) struct ChangelogEntry {
    #[allow(dead_code)]
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) body: String,
}

/// Modal state: parsed latest release plus its scroll window.
#[derive(Debug, Clone)]
pub(crate) struct ChangelogModal {
    pub(crate) version: String,
    pub(crate) entries: Vec<ChangelogEntry>,
    pub(crate) scroll_offset: usize,
    pub(crate) viewport_height: usize,
    /// Wrapped row count at the last laid-out width; the keys clamp
    /// against it between frames, and `draw`/`prepare` refresh it.
    total_rows: usize,
}

/// Horizontal inset of the text inside each band.
const PAD_X: u16 = 3;
/// Fixed header/footer band heights.
const BAND_H: u16 = 3;
/// Largest modal box; on a wider terminal the margins grow instead.
const MAX_W: u16 = 76;
const MAX_H: u16 = 36;

/// The centred modal box inside `area`, with generous margins.
pub(crate) fn changelog_rect(area: Rect) -> Rect {
    if area.width == 0 || area.height == 0 {
        return area;
    }
    let margin_x = (area.width / 8).max(1);
    let margin_y = (area.height / 8).max(1);
    let width = area
        .width
        .saturating_sub(margin_x.saturating_mul(2))
        .min(MAX_W)
        .max(1)
        .min(area.width);
    let height = area
        .height
        .saturating_sub(margin_y.saturating_mul(2))
        .min(MAX_H)
        .max(1)
        .min(area.height);
    Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    }
}

/// `(header, body, footer)` bands stacked through `modal`.
fn bands(modal: Rect) -> (Rect, Rect, Rect) {
    let header_h = BAND_H.min(modal.height);
    let footer_h = BAND_H.min(modal.height.saturating_sub(header_h));
    let body_h = modal.height.saturating_sub(header_h + footer_h);
    let band = |y, height| Rect {
        x: modal.x,
        y,
        width: modal.width,
        height,
        ..modal
    };
    (
        band(modal.y, header_h),
        band(modal.y + header_h, body_h),
        band(modal.y + header_h + body_h, footer_h),
    )
}

/// `band` inset by the horizontal padding.
fn inset_x(band: Rect) -> Rect {
    let pad_x = PAD_X.min(band.width / 4);
    Rect {
        x: band.x + pad_x,
        width: band.width.saturating_sub(pad_x.saturating_mul(2)),
        ..band
    }
}

/// The row a band's single text line sits on: centred in a full band,
/// first row when the band was squeezed.
fn text_y(band: Rect) -> u16 {
    if band.height > 2 { band.y + 1 } else { band.y }
}

/// Display width of one character, measured the renderer's way.
fn char_w(c: char) -> usize {
    Line::from(c.to_string()).width().max(1)
}

/// One styled character, the unit the wrapper moves around.
type Cell = (char, Style);

/// `cells` as spans, adjacent cells of one style merged, with a
/// `indent`-wide hanging indent when `cont` (a wrapped continuation).
fn cells_line(cells: &[Cell], indent: usize, cont: bool) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    if cont && indent > 0 {
        spans.push(Span::raw(" ".repeat(indent)));
    }
    for &(c, style) in cells {
        match spans.last_mut() {
            Some(last) if last.style == style => {
                last.content.to_mut().push(c);
            }
            _ => spans.push(Span::styled(c.to_string(), style)),
        }
    }
    if spans.is_empty() {
        spans.push(Span::raw(String::new()));
    }
    Line::from(spans)
}

/// Word-wrap `line` to `width`, preserving spans. Continuation rows
/// carry a `indent`-wide hanging indent (the bullet prefix width).
fn wrap_rich(line: &Line, width: usize, indent: usize) -> Vec<Line<'static>> {
    if width == 0 {
        return vec![Line::from("")];
    }
    let avail = |first: bool| {
        if first {
            width
        } else {
            width.saturating_sub(indent).max(1)
        }
    };
    let mut words: Vec<Vec<Cell>> = Vec::new();
    let mut word: Vec<Cell> = Vec::new();
    for span in &line.spans {
        for c in span.content.chars() {
            if c == ' ' || c == '\t' {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            } else {
                word.push((c, span.style));
            }
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    if words.is_empty() {
        return vec![Line::from("")];
    }
    let width_of = |cells: &[Cell]| cells.iter().map(|&(c, _)| char_w(c)).sum::<usize>();
    let mut out: Vec<Line<'static>> = Vec::new();
    let mut cur: Vec<Cell> = Vec::new();
    let mut cur_w = 0usize;
    for word in words {
        let word_w = width_of(&word);
        let lead = if cur.is_empty() { 0 } else { 1 };
        if cur_w + lead + word_w <= avail(out.is_empty()) {
            if lead == 1 {
                cur.push((' ', cur.last().map_or(Style::default(), |&(_, s)| s)));
            }
            cur_w += lead + word_w;
            cur.extend(word);
            continue;
        }
        if !cur.is_empty() {
            let cont = !out.is_empty();
            out.push(cells_line(&std::mem::take(&mut cur), indent, cont));
        }
        if word_w <= avail(out.is_empty()) {
            cur_w = word_w;
            cur = word;
            continue;
        }
        // A word longer than the row is hard-split at the row edge.
        let mut rest = word;
        loop {
            let cap = avail(out.is_empty());
            let mut take = 0usize;
            let mut take_w = 0usize;
            for &(c, _) in &rest {
                let w = char_w(c);
                if take > 0 && take_w + w > cap {
                    break;
                }
                take += 1;
                take_w += w;
            }
            let chunk: Vec<Cell> = rest.drain(..take).collect();
            if rest.is_empty() {
                cur_w = width_of(&chunk);
                cur = chunk;
                break;
            }
            let cont = !out.is_empty();
            out.push(cells_line(&chunk, indent, cont));
        }
    }
    let cont = !out.is_empty();
    out.push(cells_line(&cur, indent, cont));
    out
}

/// Word-wrap plain `text` in one style.
fn wrap_plain(text: &str, width: usize, style: Style) -> Vec<Line<'static>> {
    wrap_rich(&Line::from(Span::styled(text.to_string(), style)), width, 0)
}

/// A stable entry id from its heading.
fn entry_id(version: &str, title: &str) -> String {
    let mut slug = String::new();
    for c in title.chars() {
        if c.is_alphanumeric() {
            slug.extend(c.to_lowercase());
        } else if (c == ' ' || c == '-') && !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        format!("{version}-entry")
    } else {
        format!("{version}-{slug}")
    }
}

/// The laid-out modal: bands plus the pre-wrapped body rows.
struct ModalLayout {
    header: Rect,
    body: Rect,
    footer: Rect,
    rows: Vec<Line<'static>>,
}

impl ChangelogModal {
    /// Parse the latest release section of a changelog text.
    pub(crate) fn parse(text: &str) -> Self {
        let fallback = env!("CARGO_PKG_VERSION")
            .split('+')
            .next()
            .unwrap_or("0.0.0")
            .to_string();
        let (mut version, mut section) = (fallback.clone(), false);
        let mut picked: Vec<&str> = Vec::new();
        for raw in text.lines() {
            if raw.starts_with("## ") && section {
                break;
            }
            if raw.starts_with("## ") {
                section = true;
                let head = raw[3..].trim();
                version = head
                    .strip_prefix('[')
                    .and_then(|h| h.split(']').next())
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        head.split_whitespace()
                            .next()
                            .unwrap_or(&fallback)
                            .trim_matches(['[', ']'])
                            .to_string()
                    });
                continue;
            }
            if section {
                picked.push(raw);
            }
        }
        if !section {
            let body = text.trim();
            return Self {
                version: fallback,
                entries: if body.is_empty() {
                    Vec::new()
                } else {
                    vec![ChangelogEntry {
                        id: "changelog".to_string(),
                        title: "Changelog".to_string(),
                        body: body.to_string(),
                    }]
                },
                scroll_offset: 0,
                viewport_height: 0,
                total_rows: 0,
            };
        }
        let mut entries: Vec<ChangelogEntry> = Vec::new();
        let mut cur: Option<ChangelogEntry> = None;
        let mut take = |cur: &mut Option<ChangelogEntry>| {
            if let Some(mut e) = cur.take() {
                e.body = e.body.trim_end().to_string();
                entries.push(e);
            }
        };
        for &raw in &picked {
            if let Some(head) = raw.strip_prefix("### ") {
                take(&mut cur);
                let title = head.trim().to_string();
                cur = Some(ChangelogEntry {
                    id: entry_id(&version, &title),
                    title,
                    body: String::new(),
                });
            } else {
                if cur.is_none() && (raw.starts_with("- ") || raw.starts_with("* ")) {
                    cur = Some(ChangelogEntry {
                        id: entry_id(&version, "Changes"),
                        title: "Changes".to_string(),
                        body: String::new(),
                    });
                }
                if let Some(e) = cur.as_mut() {
                    if e.body.is_empty() && raw.trim().is_empty() {
                        continue;
                    }
                    if !e.body.is_empty() {
                        e.body.push('\n');
                    }
                    e.body.push_str(raw);
                }
            }
        }
        take(&mut cur);
        let entries: Vec<ChangelogEntry> = entries
            .into_iter()
            .filter(|e| !e.title.is_empty())
            .collect();
        let entries = if entries.is_empty() {
            let body = picked
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .to_string();
            if body.is_empty() {
                Vec::new()
            } else {
                vec![ChangelogEntry {
                    id: entry_id(&version, &version),
                    title: version.clone(),
                    body,
                }]
            }
        } else {
            entries
        };
        Self {
            version,
            entries,
            scroll_offset: 0,
            viewport_height: 0,
            total_rows: 0,
        }
    }

    /// All body rows at `width`: each entry's heading wrapped soft,
    /// its body through the rich markdown line renderer, one blank
    /// row between entries.
    fn rows(&self, width: usize, theme: &AppTheme) -> Vec<Line<'static>> {
        let mut out: Vec<Line<'static>> = Vec::new();
        let head_style = Style::default()
            .fg(theme.fg_bright)
            .add_modifier(Modifier::BOLD);
        for (i, entry) in self.entries.iter().enumerate() {
            if i > 0 {
                out.push(Line::from(""));
            }
            out.extend(wrap_plain(&entry.title, width, head_style));
            for raw in entry.body.lines() {
                if raw.trim().is_empty() {
                    out.push(Line::from(""));
                    continue;
                }
                // The bullet's dropped leading spaces leave "• " (2
                // cells) as the effective prefix, so continuations
                // hang under the bullet text at that indent.
                let indent = if raw.starts_with("- ") || raw.starts_with("* ") {
                    2
                } else {
                    0
                };
                out.extend(wrap_rich(
                    &crate::ui::bigtext::md_line(raw, theme),
                    width,
                    indent,
                ));
            }
        }
        out
    }

    /// Bands and pre-wrapped rows for `area`. When the rows overflow
    /// the body, one column is reserved for the scroll indicator and
    /// the body is re-wrapped to the narrower width, so the row
    /// count the keys clamp against is the count actually drawn.
    fn layout(&self, area: Rect, theme: &AppTheme) -> ModalLayout {
        let (header, body, footer) = bands(changelog_rect(area));
        let inner = inset_x(body);
        let mut rows = self.rows(inner.width as usize, theme);
        if rows.len() > body.height as usize && inner.width > 1 {
            rows = self.rows(inner.width.saturating_sub(1) as usize, theme);
        }
        ModalLayout {
            header,
            body,
            footer,
            rows,
        }
    }

    /// Record the viewport and row count for `area` and clamp the
    /// offset into them, so keys pressed before the first draw of an
    /// opening already clamp against the wrapped rows.
    pub(crate) fn prepare(&mut self, area: Rect, theme: &AppTheme) {
        let laid = self.layout(area, theme);
        self.viewport_height = laid.body.height as usize;
        self.total_rows = laid.rows.len();
        self.scroll_offset = self.scroll_offset.min(self.max_scroll());
    }

    /// The largest offset that still fills the viewport.
    pub(crate) fn max_scroll(&self) -> usize {
        self.total_rows.saturating_sub(self.viewport_height)
    }

    /// Move the window by `delta` rows, clamped to the wrapped rows.
    pub(crate) fn scroll_by(&mut self, delta: i32) {
        let max = self.max_scroll();
        let next = self.scroll_offset as i64 + i64::from(delta);
        self.scroll_offset = next.clamp(0, max as i64) as usize;
    }

    /// Back to the first entry.
    pub(crate) fn reset(&mut self) {
        self.scroll_offset = 0;
    }

    /// Dim `area`, then draw the borderless modal over it: three
    /// bands separated only by background luminance and padding.
    pub(crate) fn draw(&mut self, f: &mut ratatui::Frame, area: Rect, theme: &AppTheme) {
        dim_background(f, area);
        if area.width == 0 || area.height == 0 {
            return;
        }
        let laid = self.layout(area, theme);
        self.viewport_height = laid.body.height as usize;
        self.total_rows = laid.rows.len();
        self.scroll_offset = self.scroll_offset.min(self.max_scroll());

        // Luminance steps off the one surface, never a drawn border:
        // header a step toward the bright foreground, footer a
        // smaller step the same way, body the surface itself.
        let surface_bg = theme.elevated_bg;
        let header_bg = blend_colors(surface_bg, theme.fg_bright, 0.12);
        let footer_bg = blend_colors(surface_bg, theme.fg_bright, 0.05);
        for (band, bg) in [
            (laid.header, header_bg),
            (laid.body, surface_bg),
            (laid.footer, footer_bg),
        ] {
            f.render_widget(Block::default().style(Style::default().bg(bg)), band);
        }

        // Header: title left, dismiss hint right, one truncated line.
        let head = inset_x(laid.header);
        let head_row = Rect {
            height: 1,
            y: text_y(laid.header),
            ..head
        };
        let esc_w = 3u16;
        let (title_area, esc_area) = if head_row.width > esc_w + 4 {
            (
                Rect {
                    width: head_row.width - esc_w - 1,
                    ..head_row
                },
                Rect {
                    x: head_row.right() - esc_w,
                    width: esc_w,
                    ..head_row
                },
            )
        } else {
            (
                head_row,
                Rect {
                    width: 0,
                    ..head_row
                },
            )
        };
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!("What's new in {}", self.version),
                Style::default()
                    .fg(theme.fg_bright)
                    .add_modifier(Modifier::BOLD),
            )))
            .style(Style::default().bg(header_bg)),
            title_area,
        );
        if esc_area.width > 0 {
            f.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    "esc",
                    Style::default().fg(theme.fg_dim),
                )))
                .style(Style::default().bg(header_bg)),
                esc_area,
            );
        }

        // Body: the clipped slice of the pre-wrapped rows. The slice
        // is the clip — rows past the band never reach a widget, so
        // they cannot spill into the footer.
        let body_inner = inset_x(laid.body);
        let viewport = laid.body.height as usize;
        let scrollable = self.total_rows > viewport;
        let text_w = if scrollable {
            body_inner.width.saturating_sub(1)
        } else {
            body_inner.width
        };
        let end = (self.scroll_offset + viewport).min(self.total_rows);
        let slice: Vec<Line<'static>> = laid.rows[self.scroll_offset..end].to_vec();
        f.render_widget(
            Paragraph::new(slice).style(Style::default().bg(surface_bg)),
            Rect {
                width: text_w,
                height: viewport as u16,
                ..body_inner
            },
        );
        if scrollable && viewport > 0 && body_inner.width > 0 {
            let x = body_inner.right() - 1;
            let thumb_len = (viewport * viewport / self.total_rows.max(1)).max(1);
            let thumb_at = (self.scroll_offset * viewport / self.total_rows.max(1))
                .min(viewport.saturating_sub(thumb_len));
            for row in 0..viewport {
                let (glyph, fg) = if row >= thumb_at && row < thumb_at + thumb_len {
                    ("\u{2588}", theme.accent)
                } else {
                    ("\u{2502}", theme.muted_border)
                };
                if let Some(cell) = f.buffer_mut().cell_mut((x, body_inner.y + row as u16)) {
                    cell.set_symbol(glyph);
                    cell.set_fg(fg);
                    cell.set_bg(surface_bg);
                }
            }
        }

        // Footer: the confirmation, action bright and key dim.
        let foot = inset_x(laid.footer);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    "ok",
                    Style::default()
                        .fg(theme.fg_bright)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" ", Style::default().fg(theme.fg_dim)),
                Span::styled("enter", Style::default().fg(theme.fg_dim)),
            ]))
            .alignment(Alignment::Right)
            .style(Style::default().bg(footer_bg)),
            Rect {
                height: 1,
                y: text_y(laid.footer),
                ..foot
            },
        );
    }
}
