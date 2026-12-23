// Copyright (c) 2026
// Author: prjctimg <prjctimg@outlook.com>
// EQ, theme, crossfade and progress/footer presets
//
//
// This is free software released under the GPL-3.0 license.

use crate::progress::{ProgressStyle, render_progress_styled};
use crate::ui::*;

/// The crossfade durations the picker offers, in seconds.
pub(crate) const CROSSFADE_DURATIONS: [u8; 5] = [3, 5, 10, 15, 30];

impl Pickers {
    /// The heading above a preset preview: the selected preset's name, set off
    /// by its accent colour rather than by a rule of dashes.
    fn preset_heading(app: &App, name: &str) -> Line<'static> {
        Line::from(Span::styled(
            format!(" {name} "),
            Style::default()
                .fg(app.theme.accent)
                .add_modifier(Modifier::BOLD),
        ))
    }

    pub(crate) fn render_equalizer(f: &mut ratatui::Frame, area: Rect, app: &mut App) {
        let mut presets: Vec<(String, String, EqPreset)> = vec![
            (
                "Flat".into(),
                "Neutral, uncoloured response".into(),
                EqPreset::Flat,
            ),
            (
                "Normal".into(),
                "Balanced all-rounder".into(),
                EqPreset::Normal,
            ),
            (
                "Pop".into(),
                "Vocal-forward with a lively top end".into(),
                EqPreset::Pop,
            ),
            (
                "Rock".into(),
                "Aggressive mids for punch and drive".into(),
                EqPreset::Rock,
            ),
            (
                "Jazz".into(),
                "Smooth mids and sparkly highs".into(),
                EqPreset::Jazz,
            ),
            (
                "Classical".into(),
                "Wide, airy and natural".into(),
                EqPreset::Classical,
            ),
            (
                "Bass".into(),
                "Deep low-end emphasis".into(),
                EqPreset::Bass,
            ),
            (
                "Vocal".into(),
                "Brings voices to the front".into(),
                EqPreset::Vocal,
            ),
            (
                "Electronic".into(),
                "Tight, modern club sound".into(),
                EqPreset::Electronic,
            ),
            (
                "Hip-Hop".into(),
                "Heavy bass and crisp highs".into(),
                EqPreset::HipHop,
            ),
            ("Latin".into(), "Warm and rhythmic".into(), EqPreset::Latin),
            (
                "Acoustic".into(),
                "Clean and intimate".into(),
                EqPreset::Acoustic,
            ),
            (
                "Podcast".into(),
                "Speech clarity over music".into(),
                EqPreset::Podcast,
            ),
            (
                "Dance".into(),
                "Pumping lows for the floor".into(),
                EqPreset::Dance,
            ),
            (
                "Headphones".into(),
                "Close-up stereo imaging".into(),
                EqPreset::Headphones,
            ),
            (
                "Speaker".into(),
                "Room-filling broad response".into(),
                EqPreset::Speaker,
            ),
        ];
        for (name, gains) in &app.custom_eq_presets {
            presets.push((
                name.clone(),
                "Custom user preset".into(),
                EqPreset::Custom(*gains),
            ));
        }
        let mixer_idx = presets.len();
        presets.push((
            "Custom Mixer...".into(),
            "Create or edit bands with analog faders".into(),
            EqPreset::Flat,
        ));

        let total_len = presets.len();
        let sel = app
            .pickers
            .top()
            .map_or(0, |o| o.selected.min(total_len.saturating_sub(1)));

        let block = Self::picker_panel(app, " Equalizer ");
        let inner = block.inner(area);
        f.render_widget(block, area);

        // One blank row above the preview. Without it the preset list's last row and
        // the preview's heading abut, and the preview reads as a continuation of
        // the list rather than as a separate panel describing the highlighted
        // row — which is what it is, and what it is for.
        const PREVIEW_GAP: u16 = 1;
        let preview_height: u16 = 5;
        let list_h = inner.height.saturating_sub(preview_height + PREVIEW_GAP);
        let list_area = Rect {
            x: inner.x,
            y: inner.y,
            width: inner.width,
            height: list_h,
        };
        let preview_area = Rect {
            x: inner.x,
            y: inner.y + list_h + PREVIEW_GAP,
            width: inner.width,
            height: inner.height.saturating_sub(list_h + PREVIEW_GAP),
        };

        let visible = list_h as usize;
        let total = presets.len();
        let (scroll_start, scroll_end) = if let Some(top) = app.pickers.top_mut() {
            let (s, e) = step_viewport(top.viewport_offset, sel, visible, total);
            top.viewport_offset = s;
            (s, e)
        } else {
            (0, total)
        };

        let mut list_items: Vec<ListItem> = Vec::new();
        for (i, (name, _desc, _eq)) in presets
            .iter()
            .enumerate()
            .skip(scroll_start)
            .take(scroll_end - scroll_start)
        {
            let is_sel = i == sel;
            let prefix = "   ";
            let is_active = if i == mixer_idx {
                false
            } else {
                match (&app.state.audio.eq_preset, _eq) {
                    (EqPreset::Custom(a), EqPreset::Custom(b)) => a == b,
                    (cur, p) => cur.label() == p.label() && !matches!(p, EqPreset::Custom(_)),
                }
            };
            let style = if is_sel {
                Style::default()
                    .fg(app.theme.selection_fg_readable())
                    .bg(app.theme.selection_bg)
            } else if is_active {
                Style::default().fg(app.theme.success)
            } else {
                Style::default()
            };
            let spans = vec![Span::styled(format!("{prefix}{}", name), Style::default())];
            list_items.push(ListItem::new(Line::from(spans)).style(style));
        }

        let list = List::new(list_items);
        f.render_widget(list, list_area);

        if preview_area.height >= 4 {
            let selected_preset = presets.get(sel);
            let selected_name = selected_preset.map(|p| p.0.as_str()).unwrap_or("");
            let selected_desc = selected_preset.map(|p| p.1.as_str()).unwrap_or("");
            let rule = Self::preset_heading(app, selected_name);
            f.render_widget(
                Paragraph::new(rule),
                Rect {
                    x: preview_area.x,
                    y: preview_area.y,
                    width: preview_area.width,
                    height: 1,
                },
            );

            let selected_eq = selected_preset.map(|p| p.2);

            let mut preview_spans = Vec::new();
            if sel == mixer_idx {
                preview_spans.extend(Self::eq_preset_preview(
                    EqPreset::Custom(app.eq_mixer_gains),
                    app,
                ));
            } else if let Some(eq) = selected_eq {
                preview_spans.extend(Self::eq_preset_preview(eq, app));
            }
            f.render_widget(
                Paragraph::new(Line::from(preview_spans)),
                Rect {
                    x: preview_area.x,
                    y: preview_area.y + 1,
                    width: preview_area.width,
                    height: 1,
                },
            );

            // Render description below visualization
            if !selected_desc.is_empty() {
                f.render_widget(
                    Paragraph::new(Line::from(vec![Span::styled(
                        format!("  {selected_desc}"),
                        Style::default().fg(app.theme.fg_dim),
                    )])),
                    Rect {
                        x: preview_area.x,
                        y: preview_area.y + 2,
                        width: preview_area.width,
                        height: 1,
                    },
                );
            }
        }
    }

    pub(crate) fn eq_preset_preview(eq: EqPreset, app: &App) -> Vec<Span<'static>> {
        const BLOCKS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let chars: &[char; 8] = &BLOCKS;
        let mut spans = vec![Span::raw("  ")];
        for g in eq.to_gains() {
            let norm = (((g.clamp(-4.0, 4.0) + 4.0) / 8.0) * 7.0).round() as usize;
            let color = if g > 0.75 {
                app.theme.success
            } else if g < -0.75 {
                app.theme.warning
            } else {
                app.theme.fg_dim
            };
            spans.push(Span::styled(
                chars[norm.min(7)].to_string(),
                Style::default().fg(color),
            ));
        }
        spans
    }

    pub(crate) fn render_theme(f: &mut ratatui::Frame, area: Rect, app: &mut App) {
        let query = app.pickers.top().map_or(String::new(), |o| o.query.clone());
        // The panel is built before the theme list is borrowed: it records the
        // hint it rendered, and so takes the app mutably, which cannot overlap
        // a borrow of `app.themes`.
        let block = Self::picker_panel(app, " Theme ");
        let inner = block.inner(area);
        let filtered: Vec<_> = app
            .themes
            .iter()
            .enumerate()
            .filter(|(_, entry)| fuzzy_match(&query, &entry.name))
            .collect();

        let total = filtered.len();
        let sel = app
            .pickers
            .top()
            .map_or(0, |o| o.selected.min(total.saturating_sub(1)));

        f.render_widget(block, area);

        let cursor_style = cursor_span_style(app);
        let search_line = Line::from(vec![
            Span::styled(" > ", Style::default().fg(app.theme.fg_dim)),
            Span::styled(query.as_str(), Style::default().fg(app.theme.fg)),
            Span::styled(" ", cursor_style.unwrap_or_default()),
        ]);

        // Each theme row is padded with a blank line so the swatch runs don't
        // visually merge into one continuous color band; the math must count
        // rows at 2 cells each (the search line stays 1 high).
        let item_h: u16 = 2;
        let visible = (inner.height.saturating_sub(1) / item_h) as usize;
        let (scroll_start, scroll_end) = if total > 0 {
            if let Some(top) = app.pickers.top_mut() {
                let (s, e) = step_viewport(top.viewport_offset, sel, visible, total);
                top.viewport_offset = s;
                (s, e)
            } else {
                (0, total)
            }
        } else {
            (0, 0)
        };

        let mut list_items: Vec<ListItem> = vec![ListItem::new(search_line)];
        let row_w = inner.width as usize;
        for (visible_idx, &(i, entry)) in filtered[scroll_start..scroll_end].iter().enumerate() {
            let is_active = i == app.theme_index;
            let prefix = if i == sel { " > " } else { "   " };
            let check = if is_active { " \u{2713}" } else { "" };
            let light_badge = if entry.light { " \u{2600}" } else { "" };
            let name_part = format!("{}{}{}", prefix, entry.name, light_badge);

            let colors = [
                entry.theme.bg,
                entry.theme.fg,
                entry.theme.accent,
                entry.theme.secondary_accent,
                entry.theme.tertiary_accent,
                entry.theme.border,
            ];
            let swatch_run_w = colors.len() * 2 + colors.len() + 1;
            let left_w = name_part.chars().count() + check.chars().count() + 1;
            let pad = row_w.saturating_sub(left_w + swatch_run_w + 2);

            let name_style = if i == sel {
                Style::default()
                    .fg(app.theme.selection_fg_readable())
                    .bg(app.theme.selection_bg)
            } else {
                Style::default()
            };
            let mut spans: Vec<Span> = vec![Span::styled(
                format!("{name_part}{:pad$}", "", pad = pad),
                name_style,
            )];
            for c in colors {
                spans.push(Span::styled("  ", Style::default().fg(c).bg(c)));
                spans.push(Span::raw(" "));
            }
            spans.push(Span::styled(check, Style::default()));
            let style = if i == sel {
                Style::default()
            } else if is_active {
                Style::default()
                    .fg(app.theme.accent)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            list_items.push(ListItem::new(vec![Line::from(spans), Line::from("")]).style(style));
            let row_rect = Rect {
                x: inner.x,
                y: inner.y + 1 + (visible_idx as u16) * item_h,
                width: inner.width,
                height: item_h,
            };
            app.mouse_map.register(row_rect, MouseZone::PickerItem(i));
        }

        let list = List::new(list_items);
        f.render_widget(list, inner);
    }

    pub(crate) fn render_crossfade(f: &mut ratatui::Frame, area: Rect, app: &mut App) {
        let block = Self::picker_panel(app, " Crossfade Options ");
        let inner = block.inner(area);
        f.render_widget(block, area);

        let dur = app
            .state
            .crossfade
            .as_ref()
            .map(|c| c.duration_secs)
            .unwrap_or(0);

        let mut rows: Vec<String> = Vec::new();
        rows.push(" Duration ".to_string());
        for d in CROSSFADE_DURATIONS {
            let cur = if d == dur { "   (current)" } else { "" };
            rows.push(format!("   {d}s{cur}"));
        }

        let sel = app
            .pickers
            .top()
            .map_or(0, |o| o.selected.min(rows.len() - 1));
        let mut lines = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let is_header = i == 0;
            let is_sel = i == sel;
            let line = if is_header {
                Line::from(Span::styled(
                    row.clone(),
                    Style::default()
                        .fg(app.theme.accent)
                        .add_modifier(Modifier::BOLD),
                ))
            } else {
                let prefix = "   ";
                let style = if is_sel {
                    Style::default()
                        .fg(app.theme.selection_fg_readable())
                        .bg(app.theme.selection_bg)
                } else {
                    Style::default()
                };
                Line::from(Span::styled(format!("{prefix}{row}"), style))
            };
            lines.push(line);
        }

        lines.push(Line::from(""));
        if sel >= 1 && sel < 1 + CROSSFADE_DURATIONS.len() {
            lines.push(Line::from(Span::styled(
                " Select a crossfade duration. 3s is subtle, 30s is ambient.",
                Style::default().fg(app.theme.fg_dim),
            )));
        } else {
            lines.push(Line::from(Span::styled(
                " Choose a crossfade duration.",
                Style::default().fg(app.theme.fg_dim),
            )));
        }

        let para = Paragraph::new(lines);
        f.render_widget(para, inner);
    }

    pub(crate) fn render_progress_style(f: &mut ratatui::Frame, area: Rect, app: &mut App) {
        let block = Self::picker_panel(app, " Progress Style ");
        let inner = block.inner(area);
        f.render_widget(block, area);

        let current = app.progress_style;
        let styles = ProgressStyle::all();

        let sel = app
            .pickers
            .top()
            .map_or(0, |o| o.selected.min(styles.len() - 1));

        let preview_height: u16 = 4;
        let list_h = inner.height.saturating_sub(preview_height);
        let list_area = Rect {
            x: inner.x,
            y: inner.y,
            width: inner.width,
            height: list_h,
        };
        let preview_area = Rect {
            x: inner.x,
            y: inner.y + list_h,
            width: inner.width,
            height: inner.height.saturating_sub(list_h),
        };

        let visible = list_h as usize;
        let total = styles.len();
        let (scroll_start, scroll_end) = if let Some(top) = app.pickers.top_mut() {
            let (s, e) = step_viewport(top.viewport_offset, sel, visible, total);
            top.viewport_offset = s;
            (s, e)
        } else {
            (0, total)
        };

        let mut lines = Vec::new();
        for (i, style) in styles
            .iter()
            .enumerate()
            .skip(scroll_start)
            .take(scroll_end - scroll_start)
        {
            let is_sel = i == sel;
            let is_cur = *style == current;
            let prefix = if is_sel { " > " } else { "   " };
            let cur = if is_cur { "   (current)" } else { "" };
            let line_style = if is_sel {
                Style::default()
                    .fg(app.theme.selection_fg_readable())
                    .bg(app.theme.selection_bg)
            } else if is_cur {
                Style::default().fg(app.theme.accent)
            } else {
                Style::default()
            };
            lines.push(Line::from(Span::styled(
                format!("{prefix}{}{cur}", style.name()),
                line_style,
            )));
        }

        let list = List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>());
        f.render_widget(list, list_area);

        if preview_area.height >= 3 {
            let selected_name = styles.get(sel).map(|s| s.name()).unwrap_or("");
            let rule = Self::preset_heading(app, selected_name);
            f.render_widget(
                Paragraph::new(rule),
                Rect {
                    x: preview_area.x,
                    y: preview_area.y,
                    width: preview_area.width,
                    height: 1,
                },
            );

            let sel_style = styles.get(sel).copied().unwrap_or(current);
            let preview_w = preview_area.width.saturating_sub(2) as usize;
            let spans = render_progress_styled(
                0.6,
                preview_w,
                sel_style,
                app.theme.accent,
                app.theme.secondary_accent,
                app.theme.tertiary_accent,
            );
            f.render_widget(
                Paragraph::new(Line::from(spans)),
                Rect {
                    x: preview_area.x,
                    y: preview_area.y + 1,
                    width: preview_area.width,
                    height: 1,
                },
            );

            let preview_label = Line::from(Span::styled(
                format!("  60% filled, {} chars wide", preview_w),
                Style::default().fg(app.theme.fg_dim),
            ));
            f.render_widget(
                Paragraph::new(preview_label),
                Rect {
                    x: preview_area.x,
                    y: preview_area.y + 2,
                    width: preview_area.width,
                    height: 1,
                },
            );
        }
    }

    pub(crate) fn render_footer_preset(f: &mut ratatui::Frame, area: Rect, app: &mut App) {
        let block = Self::picker_panel(app, " Footer Preset ");
        let inner = block.inner(area);
        f.render_widget(block, area);

        let current = app.footer_preset;
        let presets = &app.footer_presets;

        let sel = app
            .pickers
            .top()
            .map_or(0, |o| o.selected.min(presets.len().saturating_sub(1)));

        let preview_height: u16 = 4;
        let list_h = inner.height.saturating_sub(preview_height);
        let list_area = Rect {
            x: inner.x,
            y: inner.y,
            width: inner.width,
            height: list_h,
        };
        let preview_area = Rect {
            x: inner.x,
            y: inner.y + list_h,
            width: inner.width,
            height: inner.height.saturating_sub(list_h),
        };

        let visible = list_h as usize;
        let total = presets.len();
        let (scroll_start, scroll_end) = if let Some(top) = app.pickers.top_mut() {
            let (s, e) = step_viewport(top.viewport_offset, sel, visible, total);
            top.viewport_offset = s;
            (s, e)
        } else {
            (0, total)
        };

        let mut lines = Vec::new();
        for (i, preset) in presets
            .iter()
            .enumerate()
            .skip(scroll_start)
            .take(scroll_end.saturating_sub(scroll_start))
        {
            let is_sel = i == sel;
            let is_cur = i == current;
            let prefix = if is_sel { " > " } else { "   " };
            let cur = if is_cur { "   (current)" } else { "" };
            let line_style = if is_sel {
                Style::default()
                    .fg(app.theme.selection_fg_readable())
                    .bg(app.theme.selection_bg)
            } else if is_cur {
                Style::default().fg(app.theme.accent)
            } else {
                Style::default()
            };
            lines.push(Line::from(Span::styled(
                format!("{prefix}{}{cur}", preset.name),
                line_style,
            )));
        }

        let list = List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>());
        f.render_widget(list, list_area);

        if preview_area.height >= 3 {
            let layout = presets
                .get(sel)
                .map(|p| {
                    let mut n = p.left.len() + p.right.len();
                    if n == 0 {
                        n = 1;
                    }
                    format!(
                        "left {} \u{2022} right {} \u{2022} {} module{}",
                        p.left.len(),
                        p.right.len(),
                        n,
                        if n == 1 { "" } else { "s" }
                    )
                })
                .unwrap_or_default();
            let rule = Line::from(Span::styled(
                format!(" {layout} "),
                Style::default().fg(app.theme.fg_dim),
            ));
            f.render_widget(
                Paragraph::new(rule),
                Rect {
                    x: preview_area.x,
                    y: preview_area.y,
                    width: preview_area.width,
                    height: 1,
                },
            );

            // Live preview of the selected preset rendered as brand-badge
            // style per-module swatches, so the user sees the real layout.
            let preview_label = Line::from(Span::styled(
                "  dragging the selection previews the footer layout",
                Style::default().fg(app.theme.fg_dim),
            ));
            f.render_widget(
                Paragraph::new(preview_label),
                Rect {
                    x: preview_area.x,
                    y: preview_area.y + 1,
                    width: preview_area.width,
                    height: 1,
                },
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Audio output device
// ---------------------------------------------------------------------------

/// Label for the entry that hands routing back to the platform.
pub(crate) const DEFAULT_DEVICE_LABEL: &str = "System default";

impl Pickers {
    /// Pick the OS audio output device. The first row is always "System
    /// default", which clears the saved device so the mixer opens the platform
    /// sink — the state a fresh install should be in, and the one that keeps
    /// working when a saved device is unplugged.
    pub(crate) fn render_audio_device(f: &mut ratatui::Frame, area: Rect, app: &mut App) {
        let block = Self::picker_panel(app, " Audio Output ");
        let inner = block.inner(area);
        f.render_widget(block, area);

        // Row 0 is the default; the rest are the daemon's list, which is empty
        // until the fetch lands.
        let mut rows: Vec<String> = vec![DEFAULT_DEVICE_LABEL.to_string()];
        rows.extend(app.audio_devices.iter().cloned());

        let current = app.state.audio.audio_device.clone();
        let sel = app
            .pickers
            .top()
            .map_or(0, |o| o.selected.min(rows.len().saturating_sub(1)));

        let visible = inner.height as usize;
        let total = rows.len();
        let (scroll_start, scroll_end) = if let Some(top) = app.pickers.top_mut() {
            let (s, e) = step_viewport(top.viewport_offset, sel, visible, total);
            top.viewport_offset = s;
            (s, e)
        } else {
            (0, total)
        };

        let mut lines = Vec::new();
        for (i, name) in rows
            .iter()
            .enumerate()
            .skip(scroll_start)
            .take(scroll_end.saturating_sub(scroll_start))
        {
            let is_sel = i == sel;
            // The saved device is `None` for the default row, so compare the
            // row's meaning rather than the raw strings.
            let is_cur = match &current {
                None => i == 0,
                Some(cur) => rows.get(i) == Some(cur),
            };
            let prefix = "   ";
            let marker = if is_cur { "  (current)" } else { "" };
            let style = if is_sel {
                Style::default()
                    .fg(app.theme.selection_fg_readable())
                    .bg(app.theme.selection_bg)
            } else {
                Style::default().fg(app.theme.fg)
            };
            lines.push(Line::from(Span::styled(
                format!("{prefix}{name}{marker}"),
                style,
            )));
        }
        if rows.len() == 1 {
            lines.push(Line::from(Span::styled(
                " no output devices reported by this backend",
                Style::default().fg(app.theme.fg_dim),
            )));
        }
        f.render_widget(Paragraph::new(lines), inner);
    }

    pub(crate) fn render_equalizer_mixer(f: &mut ratatui::Frame, area: Rect, app: &mut App) {
        let block = Self::picker_panel(app, " EQ Mixer  ←/→ band  ↑/↓ gain  Enter:apply  s:save ");
        let inner = block.inner(area);
        f.render_widget(block, area);
        if inner.height < 8 || inner.width < 40 {
            return;
        }
        let bands = crate::shared::global::EQ_FREQUENCIES;
        let gains = app.eq_mixer_gains;
        let sel = app.eq_mixer_band.min(14);
        let label_h = 1u16;
        let info_h = 1u16;
        let meter_h = inner.height.saturating_sub(label_h + info_h + 1);
        let top = inner.y;
        let meter_top = top;
        let meter_bottom = top + meter_h.saturating_sub(1);
        let mid = meter_top + meter_h / 2;
        let col_w = (inner.width / 15).max(2);
        for i in 0..15 {
            let x = inner.x + (i as u16 * col_w);
            if x >= inner.x + inner.width {
                break;
            }
            let gain = gains[i].clamp(-12.0, 12.0);
            let is_sel = i == sel;
            let color = if gain > 0.5 {
                app.theme.success
            } else if gain < -0.5 {
                app.theme.warning
            } else {
                app.theme.fg_dim
            };
            let style = if is_sel {
                Style::default().fg(color).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(color)
            };
            for row in meter_top..=meter_bottom {
                let y_norm = if meter_h <= 1 {
                    0.0
                } else {
                    ((mid as i16 - row as i16) as f32) / (meter_h as f32 / 2.0) * 12.0
                };
                let ch = if row == mid {
                    if is_sel { '━' } else { '─' }
                } else if gain >= 0.0 {
                    if y_norm > 0.0 && y_norm <= gain {
                        '█'
                    } else {
                        ' '
                    }
                } else if y_norm < 0.0 && y_norm >= gain {
                    '█'
                } else {
                    ' '
                };
                let cell_style = if row == mid && !is_sel {
                    Style::default().fg(app.theme.border)
                } else {
                    style
                };
                let span = Span::styled(ch.to_string(), cell_style);
                f.render_widget(
                    Paragraph::new(Line::from(span)),
                    Rect {
                        x,
                        y: row,
                        width: 1,
                        height: 1,
                    },
                );
            }
            let freq = bands[i];
            let lab = if freq >= 1000.0 {
                format!("{}k", (freq / 1000.0) as u32)
            } else {
                format!("{}", freq as u32)
            };
            let lab = if lab.len() > col_w as usize {
                &lab[..col_w as usize]
            } else {
                &lab
            };
            let lab_style = if is_sel {
                Style::default()
                    .fg(app.theme.accent)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(app.theme.fg_dim)
            };
            f.render_widget(
                Paragraph::new(Line::from(Span::styled(lab.to_string(), lab_style))),
                Rect {
                    x,
                    y: meter_bottom + 1,
                    width: col_w,
                    height: 1,
                },
            );
        }
        let g = gains[sel];
        let info = format!(
            " band {}Hz  {:+.1} dB  (Enter apply, s save preset, Esc back)",
            bands[sel] as u32, g
        );
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                info,
                Style::default().fg(app.theme.fg_dim),
            ))),
            Rect {
                x: inner.x,
                y: inner.y + inner.height.saturating_sub(1),
                width: inner.width,
                height: 1,
            },
        );
    }
}
