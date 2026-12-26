//! Label chips, the label menu, and the label manager.
//!
//! Labels sync bidirectionally with WhatsApp Custom Lists and Business Labels
//! via app-state sync (`label_edit` and `label_jid`), while remaining usable
//! offline with a local queue.

use std::borrow::Cow;

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, pos2, vec2};

use crate::app::App;
use crate::bidi::{PainterExt as _, ResponseExt as _, TextEditExt as _};
use crate::i18n::{Locale, gettext, ngettext, pgettext};
use crate::model::{Action, Chat, Dialog, Label};
use crate::theme::{self, Icon, Palette};

use super::focus::{Stop, TabStop};
use super::widgets;

/// Colours offered when a label is made or edited.
pub const PRESET_COLORS: [&str; 10] = [
    "#3b82f6", "#22c55e", "#eab308", "#f97316", "#ef4444", "#ec4899", "#a855f7", "#14b8a6",
    "#64748b", "#0ea5e9",
];

const ROW_HEIGHT: f32 = 34.0;

/// Extra height added to a chat-list row when it displays label pills.
pub const CARD_PILL_ROW_EXTRA: f32 = 20.0;

/// Whether `chat` wears at least one existing label, without allocating.
pub fn has_chat_labels(app: &App, chat: &Chat) -> bool {
    !chat.labels.is_empty()
        && app
            .labels
            .iter()
            .any(|label| app.chat_wears(chat, &label.id))
}

/// Returns the existing labels worn by `chat`, ordered to match the filter bar.
pub fn chat_labels<'a>(app: &'a App, chat: &Chat) -> Vec<&'a Label> {
    if chat.labels.is_empty() {
        return Vec::new();
    }
    app.labels
        .iter()
        .filter(|label| app.chat_wears(chat, &label.id))
        .collect()
}

/// Paints compact coloured mini-pill badges for a chat card's labels,
/// returning how many full label pills were drawn (remaining labels collapse
/// into a `+N` overflow badge).
pub fn paint_card_pills(
    ui: &egui::Ui,
    palette: &Palette,
    labels: &[&Label],
    max_pills: Option<u8>,
    left: f32,
    right: f32,
    top: f32,
) -> usize {
    if labels.is_empty() || right <= left {
        return 0;
    }
    let cap = max_pills.map(|limit| usize::from(limit).max(1));
    const PILL_HEIGHT: f32 = 18.0;
    const PILL_RADIUS: f32 = PILL_HEIGHT / 2.0;
    const PILL_GAP: f32 = 4.5;
    const PAD_LEFT: f32 = 6.0;
    const PAD_RIGHT: f32 = 7.0;
    const DOT_RADIUS: f32 = 2.8;
    const DOT_GAP: f32 = 4.5;
    const OVERFLOW_RESERVE: f32 = 30.0;

    let painter = ui.painter();
    let font = theme::medium(10.5);
    let chrome = PAD_LEFT + DOT_RADIUS * 2.0 + DOT_GAP + PAD_RIGHT;
    let measure_count = cap.map_or(labels.len(), |limit| limit.min(labels.len()));
    let mut natural_lines: Vec<Option<widgets::Line>> = labels[..measure_count]
        .iter()
        .map(|label| {
            Some(widgets::line(
                ui,
                &label.name,
                font.clone(),
                palette.text,
                f32::INFINITY,
                1,
            ))
        })
        .collect();
    let natural_widths: Vec<f32> = natural_lines
        .iter()
        .map(|line| chrome + line.as_ref().map_or(0.0, |line| line.size().x))
        .collect();
    let mut x = left;
    let mut drawn = 0usize;

    for (index, label) in labels[..measure_count].iter().enumerate() {
        let remaining_after = labels.len() - index - 1;
        let available = right - x;
        let capped_here = cap.is_some_and(|limit| drawn + 1 >= limit);
        let remaining_total: f32 = if capped_here {
            0.0
        } else {
            natural_widths[index..].iter().sum::<f32>() + PILL_GAP * remaining_after as f32
        };
        let reserve = if remaining_after > 0 && (capped_here || remaining_total > available) {
            PILL_GAP + OVERFLOW_RESERVE
        } else {
            0.0
        };
        let max_pill_width = (available - reserve).max(0.0);
        let natural_pill_width = natural_widths[index];

        if index > 0 && natural_pill_width > max_pill_width {
            break;
        }

        let max_text_width = (max_pill_width - chrome).max(0.0);
        if index == 0 && max_text_width < 8.0 {
            break;
        }

        let text = if natural_pill_width <= max_pill_width {
            natural_lines[index].take().unwrap_or_else(|| {
                widgets::line(
                    ui,
                    &label.name,
                    font.clone(),
                    palette.text,
                    max_text_width,
                    1,
                )
            })
        } else {
            widgets::line(
                ui,
                &label.name,
                font.clone(),
                palette.text,
                max_text_width,
                1,
            )
        };
        let pill_width = (chrome + text.size().x).min(available).max(chrome);
        let pill_rect = Rect::from_min_size(pos2(x, top), vec2(pill_width, PILL_HEIGHT));
        let color = color_of(palette, &label.color_hex);

        painter.rect_filled(pill_rect, PILL_RADIUS, color.gamma_multiply(0.16));
        painter.rect_stroke(
            pill_rect,
            PILL_RADIUS,
            Stroke::new(1.0, color.gamma_multiply(0.38)),
            egui::StrokeKind::Inside,
        );
        painter.circle_filled(
            pos2(
                pill_rect.left() + PAD_LEFT + DOT_RADIUS,
                pill_rect.center().y,
            ),
            DOT_RADIUS,
            color,
        );
        text.paint(
            ui,
            pos2(
                pill_rect.left() + PAD_LEFT + DOT_RADIUS * 2.0 + DOT_GAP,
                pill_rect.center().y - text.size().y / 2.0,
            ),
            palette.text,
        );

        x += pill_width + PILL_GAP;
        drawn += 1;
    }

    let hidden = labels.len() - drawn;
    if hidden > 0 && right - x >= 22.0 {
        let more = format!("+{hidden}");
        let more_galley = painter.bidi_layout_no_wrap(more, font, palette.secondary);
        let more_width = (more_galley.size().x + 12.0).min(right - x);
        let more_rect = Rect::from_min_size(pos2(x, top), vec2(more_width, PILL_HEIGHT));
        painter.rect_filled(more_rect, PILL_RADIUS, palette.surface);
        painter.rect_stroke(
            more_rect,
            PILL_RADIUS,
            Stroke::new(1.0, palette.outline),
            egui::StrokeKind::Inside,
        );
        painter.galley(
            pos2(
                more_rect.center().x - more_galley.size().x / 2.0,
                more_rect.center().y - more_galley.size().y / 2.0,
            ),
            more_galley,
            palette.secondary,
        );
    }
    drawn
}

/// Stable label-chip id used by interaction tests.
pub fn chip_id(label: &str) -> egui::Id {
    egui::Id::unique(("label-chip", label))
}

/// Stable id for the label chip row, used by interaction tests.
pub fn chip_row_id() -> egui::Id {
    egui::Id::unique("label-chip-row")
}

/// Stable id for the manager's name field.
pub fn name_field_id() -> egui::Id {
    egui::Id::unique("label-name-field")
}

/// Stable id for one row of the manager.
pub fn label_row_id(id: &str) -> egui::Id {
    egui::Id::unique(("label-row", id))
}

/// Stable id for a colour swatch, in the manager and in a row being edited.
pub fn swatch_id(hex: &str) -> egui::Id {
    egui::Id::unique(("label-swatch", hex))
}

/// Stable id for a row's move-up button in the manager.
pub fn move_up_id(id: &str) -> egui::Id {
    egui::Id::unique(("label-move-up", id))
}

/// Stable id for a row's move-down button in the manager.
pub fn move_down_id(id: &str) -> egui::Id {
    egui::Id::unique(("label-move-down", id))
}

/// Stable id for a local row's promote-to-WhatsApp button in the manager.
pub fn promote_id(id: &str) -> egui::Id {
    egui::Id::unique(("label-promote", id))
}

/// Reads a `#rrggbb` colour, falling back to the theme accent.
pub fn color_of(palette: &Palette, hex: &str) -> Color32 {
    let digits = hex.trim_start_matches('#');
    if digits.len() != 6 {
        return palette.accent;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    match (channel(0), channel(2), channel(4)) {
        (Some(red), Some(green), Some(blue)) => Color32::from_rgb(red, green, blue),
        _ => palette.accent,
    }
}

/// The spoken name of a preset colour, for screen readers.
fn color_name(locale: Locale, hex: &str) -> Cow<'static, str> {
    match hex {
        "#3b82f6" => pgettext(locale, "label colour", "Blue"),
        "#22c55e" => pgettext(locale, "label colour", "Green"),
        "#eab308" => pgettext(locale, "label colour", "Yellow"),
        "#f97316" => pgettext(locale, "label colour", "Orange"),
        "#ef4444" => pgettext(locale, "label colour", "Red"),
        "#ec4899" => pgettext(locale, "label colour", "Pink"),
        "#a855f7" => pgettext(locale, "label colour", "Purple"),
        "#14b8a6" => pgettext(locale, "label colour", "Teal"),
        "#64748b" => pgettext(locale, "label colour", "Grey"),
        "#0ea5e9" => pgettext(locale, "label colour", "Sky blue"),
        _ => pgettext(locale, "label colour", "Colour"),
    }
}

/// The label the chip rows show as chosen. Chips read as unchosen in the
/// archive and the locked folder, which the label filter does not reach.
fn active_label(app: &App) -> Option<String> {
    if app.show_archived || app.locked_folder_open() {
        return None;
    }
    app.label_filter.clone()
}

/// A row of label chips under the built-in ones, once there is a label.
///
/// The row has no All chip of its own: a label is one more choice beside the
/// built-in chips, so picking it lets go of them, picking one of them lets go
/// of it, and All above shows every chat again.
pub fn chip_row(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    // The row appears with the labels, not before them.
    if app.labels.is_empty() {
        return;
    }
    ui.add_space(2.0);
    let rtl = app.locale.rtl();
    let row = widgets::chip_scroll_row(ui, "label-chips", rtl, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 6.0);
            label_chips(app, ui, palette, rtl);
            ui.add_space(4.0);
        });
    });
    widgets::chip_scroll_controls(
        ui,
        palette,
        app.locale,
        "label-chips",
        &row,
        super::chats::CHIP_FADE,
    );
    ui.ctx()
        .data_mut(|data| data.insert_temp(chip_row_id(), row.inner_rect));
}

fn label_chips(app: &mut App, ui: &mut egui::Ui, palette: &Palette, rtl: bool) {
    let active = active_label(app);
    let rows: Vec<(String, String, usize, Color32)> = app
        .labels
        .iter()
        .map(|label| {
            (
                label.id.clone(),
                label.name.clone(),
                app.label_unread(&label.id),
                color_of(palette, &label.color_hex),
            )
        })
        .collect();
    let mut pick: Option<Option<String>> = None;
    let mut rows: Vec<_> = rows.into_iter().enumerate().collect();
    // Mirrored, the row is laid out last to first.
    if rtl {
        rows.reverse();
    }
    for (index, (id, name, count, color)) in rows {
        let selected = active.as_deref() == Some(id.as_str());
        let chip =
            widgets::unread_chip(ui, app.locale, palette, Some(color), &name, count, selected)
                .tab_stop(Stop::Label(u8::try_from(index).unwrap_or(u8::MAX)));
        ui.ctx()
            .data_mut(|data| data.insert_temp(chip_id(&id), chip.rect));
        widgets::track_chip_focus("label-chips", &chip);
        if chip.clicked() {
            // A second click on the active chip returns to every chat, the
            // way the other chips behave.
            pick = Some((!selected).then_some(id));
        }
    }
    let locale = app.locale;
    let manage = theme::icon_button(
        ui,
        Icon::Plus,
        15.0,
        palette.secondary,
        palette.text,
        &gettext(locale, "Manage labels"),
    )
    .tab_stop(Stop::ManageLabels);
    widgets::track_chip_focus("label-chips", &manage);
    if manage.clicked() {
        app.actions.push(Action::ShowDialog(Dialog::Labels));
    }
    if let Some(label) = pick {
        app.actions.push(Action::SelectLabel(label));
    }
}

/// The labels a chat wears, as a submenu of the chat's context menu.
pub fn chat_menu(app: &mut App, ui: &mut fastframe_ui::MenuUi<'_>, chat: &Chat) {
    let locale = app.locale;
    let manage = gettext(locale, "Manage labels…");
    super::menu::submenu(ui, Icon::Tag, &gettext(locale, "Labels"), |ui| {
        let labels: Vec<(String, String, bool)> = app
            .labels
            .iter()
            .map(|label| {
                (
                    label.id.clone(),
                    label.name.clone(),
                    app.chat_wears(chat, &label.id),
                )
            })
            .collect();
        for (id, name, worn) in labels {
            let icon = if worn { Some(Icon::Check) } else { None };
            if super::menu::item(ui, icon, &name) {
                app.actions.push(Action::ToggleChatLabel {
                    chat: chat.id.clone(),
                    label: id,
                    assigned: !worn,
                });
            }
        }
        if !app.labels.is_empty() {
            ui.separator();
        }
        if super::menu::item(ui, Some(Icon::Pencil), &manage) {
            app.actions.push(Action::ShowDialog(Dialog::Labels));
        }
    });
}

/// The manager: create, rename, recolour and delete labels.
pub fn manager(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let locale = app.locale;
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(locale, "Labels"),
            theme::bold(18.0),
            palette.text,
        );
        ui.with_layout(super::mirror::from_end(ui, egui::Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                &gettext(locale, "Close"),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
    let subtitle = if app.settings.sync_whatsapp_lists {
        gettext(
            locale,
            "WhatsApp lists sync with your phone. Local labels stay on this computer.",
        )
    } else {
        gettext(
            locale,
            "WhatsApp Lists sync is off in Settings. Labels stay on this computer.",
        )
    };
    theme::paragraph(ui, subtitle, theme::regular(12.5), palette.dim);
    ui.add_space(14.0);

    let full = app.labels.len() >= crate::archive::LABEL_LIMIT;
    if full {
        theme::paragraph(
            ui,
            gettext(locale, "You have {limit} labels, the most ZapFast keeps.")
                .replace("{limit}", &crate::archive::LABEL_LIMIT.to_string()),
            theme::regular(12.5),
            palette.warning,
        );
    } else {
        ui.horizontal(|ui| {
            let hint = gettext(locale, "New label");
            let field = ui
                .add(
                    egui::TextEdit::singleline(&mut app.label_name)
                        .id(name_field_id())
                        .bidi_hint_text(ui, &*hint, theme::regular(14.0))
                        .char_limit(crate::archive::NAME_LIMIT)
                        .desired_width(160.0)
                        .font(theme::regular(14.0)),
                )
                .bidi_hint(&hint);
            if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                create(app);
            }
            swatches(app, ui, palette);
            if !app.label_name.trim().is_empty()
                && theme::soft_button(
                    ui,
                    palette,
                    Some(Icon::Plus),
                    &gettext(locale, "Create"),
                    false,
                )
                .clicked()
            {
                create(app);
            }
        });
        if app.settings.sync_whatsapp_lists {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.checkbox(
                    &mut app.label_create_synced,
                    egui::RichText::new(gettext(locale, "Sync as WhatsApp List"))
                        .font(theme::regular(12.5))
                        .color(palette.secondary),
                );
            });
        }
    }

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);
    let wearing: Vec<(Label, usize)> = app
        .labels
        .iter()
        .map(|label| {
            let count = app
                .chats
                .iter()
                .filter(|chat| app.chat_wears(chat, &label.id))
                .count();
            (label.clone(), count)
        })
        .collect();
    if wearing.is_empty() {
        theme::paragraph(
            ui,
            gettext(
                locale,
                "No labels yet. Create one above, then add chats to it from their right-click menu.",
            ),
            theme::regular(13.0),
            palette.dim,
        );
        return;
    }
    let total = wearing.len();
    let sync_enabled = app.settings.sync_whatsapp_lists;
    let mut save: Option<(String, String, String)> = None;
    let mut reorder: Option<(String, bool)> = None;
    let mut promote: Option<String> = None;
    let mut delete: Option<String> = None;
    for (index, (label, count)) in wearing.into_iter().enumerate() {
        let rect = ui
            .allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover())
            .0;
        ui.ctx()
            .data_mut(|data| data.insert_temp(label_row_id(&label.id), rect));
        let editing = app
            .label_editing
            .as_ref()
            .is_some_and(|(id, _)| id == &label.id);
        if editing {
            let mut draft = app.label_editing.take().expect("editing a label");
            let field = ui.put(
                Rect::from_min_size(rect.left_center() + vec2(0.0, -12.0), vec2(180.0, 24.0)),
                egui::TextEdit::singleline(&mut draft.1)
                    .id(rename_field_id(&label.id))
                    .char_limit(crate::archive::NAME_LIMIT)
                    .font(theme::regular(13.5)),
            );
            let swatch_rect =
                Rect::from_min_size(rect.left_center() + vec2(190.0, -9.0), vec2(18.0, 18.0));
            let swatch = ui.interact(swatch_rect, swatch_id(&label.id), Sense::click());
            swatch.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, gettext(locale, "Next colour"))
            });
            ui.painter().rect_filled(
                swatch_rect,
                CornerRadius::same(4),
                color_of(palette, &label.color_hex),
            );
            let typed = draft.1.trim().to_owned();
            let name = if typed.is_empty() {
                label.name.clone()
            } else {
                typed
            };
            if swatch.clicked() {
                // A new colour keeps the row open, with what is typed so far.
                save = Some((label.id.clone(), name, next_color(&label.color_hex)));
                app.label_editing = Some(draft);
            } else if field.lost_focus() {
                // Enter saves; Escape or a click elsewhere keeps the old name.
                if ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                    save = Some((label.id.clone(), name, label.color_hex.clone()));
                }
            } else {
                app.label_editing = Some(draft);
            }
            continue;
        }
        let swatch_rect =
            Rect::from_min_size(rect.left_center() + vec2(0.0, -7.0), vec2(14.0, 14.0));
        ui.painter().rect_filled(
            swatch_rect,
            CornerRadius::same(4),
            color_of(palette, &label.color_hex),
        );

        let can_promote = !label.synced && sync_enabled;
        let button_step = 24.0;
        let button_count = if can_promote { 5.0 } else { 4.0 };
        let controls_left = rect.right() - button_count * button_step - 4.0;

        let worn =
            ngettext(locale, "{} chat", "{} chats", count as u32).replace("{}", &count.to_string());
        let worn_width = ui
            .painter()
            .bidi_layout_no_wrap(worn.clone(), theme::regular(12.0), palette.dim)
            .size()
            .x;
        let worn_x = controls_left - 8.0 - worn_width;
        let worn_line = widgets::line(ui, &worn, theme::regular(12.0), palette.dim, worn_width, 1);
        worn_line.paint(ui, pos2(worn_x, rect.center().y - 7.0), palette.dim);

        let badge_text = if label.synced {
            gettext(locale, "WhatsApp")
        } else {
            gettext(locale, "Local")
        };
        let (badge_bg, badge_border, badge_fg) = if label.synced {
            (
                palette.accent.gamma_multiply(0.16),
                palette.accent.gamma_multiply(0.35),
                palette.accent,
            )
        } else {
            (palette.surface_active, palette.outline, palette.secondary)
        };
        let badge_galley = ui.painter().bidi_layout_no_wrap(
            badge_text.into_owned(),
            theme::medium(10.5),
            badge_fg,
        );
        let badge_width = badge_galley.size().x + 12.0;
        let badge_height = 17.0;

        let name_left = rect.left() + 24.0;
        let max_name_width = (worn_x - name_left - badge_width - 14.0).max(40.0);
        let name = widgets::line(
            ui,
            &label.name,
            theme::medium(13.5),
            palette.text,
            max_name_width,
            1,
        );
        let name_width = name.size().x.min(max_name_width);
        name.paint(ui, pos2(name_left, rect.center().y - 8.0), palette.text);

        let badge_rect = Rect::from_min_size(
            pos2(
                name_left + name_width + 6.0,
                rect.center().y - badge_height * 0.5,
            ),
            vec2(badge_width, badge_height),
        );
        ui.painter().rect(
            badge_rect,
            CornerRadius::same(9),
            badge_bg,
            Stroke::new(1.0, badge_border),
            egui::StrokeKind::Inside,
        );
        ui.painter().galley(
            pos2(
                badge_rect.left() + 6.0,
                badge_rect.center().y - badge_galley.size().y * 0.5,
            ),
            badge_galley,
            badge_fg,
        );

        let mut cursor_x = rect.right() - 28.0;
        let delete_rect =
            Rect::from_min_size(pos2(cursor_x, rect.center().y - 11.0), vec2(24.0, 22.0));
        cursor_x -= button_step;
        let edit_rect =
            Rect::from_min_size(pos2(cursor_x, rect.center().y - 11.0), vec2(24.0, 22.0));
        cursor_x -= button_step;
        let down_rect =
            Rect::from_min_size(pos2(cursor_x, rect.center().y - 11.0), vec2(24.0, 22.0));
        cursor_x -= button_step;
        let up_rect = Rect::from_min_size(pos2(cursor_x, rect.center().y - 11.0), vec2(24.0, 22.0));

        if can_promote {
            cursor_x -= button_step;
            let promote_rect =
                Rect::from_min_size(pos2(cursor_x, rect.center().y - 11.0), vec2(24.0, 22.0));
            let promote_btn = ui.interact(promote_rect, promote_id(&label.id), Sense::click());
            let tip = gettext(locale, "Sync as WhatsApp List");
            promote_btn
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip.as_ref()));
            ui.ctx()
                .data_mut(|data| data.insert_temp(promote_id(&label.id), promote_rect));
            theme::paint_icon(
                ui,
                Icon::Smartphone,
                promote_rect,
                14.0,
                if promote_btn.hovered() {
                    palette.accent
                } else {
                    palette.secondary
                },
            );
            if promote_btn.clicked() {
                promote = Some(label.id.clone());
            }
            promote_btn.bidi_hover_text(tip.as_ref());
        }

        let can_up = index > 0;
        let up_btn = ui.interact(
            up_rect,
            move_up_id(&label.id),
            if can_up {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let up_tip = gettext(locale, "Move up");
        up_btn
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, can_up, up_tip.as_ref()));
        ui.ctx()
            .data_mut(|data| data.insert_temp(move_up_id(&label.id), up_rect));
        theme::paint_icon(
            ui,
            Icon::ChevronUp,
            up_rect,
            14.0,
            if !can_up {
                palette.dim.gamma_multiply(0.45)
            } else if up_btn.hovered() {
                palette.text
            } else {
                palette.secondary
            },
        );
        if can_up && up_btn.clicked() {
            reorder = Some((label.id.clone(), true));
        }
        if can_up {
            up_btn.bidi_hover_text(up_tip.as_ref());
        }

        let can_down = index + 1 < total;
        let down_btn = ui.interact(
            down_rect,
            move_down_id(&label.id),
            if can_down {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let down_tip = gettext(locale, "Move down");
        down_btn.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, can_down, down_tip.as_ref())
        });
        ui.ctx()
            .data_mut(|data| data.insert_temp(move_down_id(&label.id), down_rect));
        theme::paint_icon(
            ui,
            Icon::ChevronDown,
            down_rect,
            14.0,
            if !can_down {
                palette.dim.gamma_multiply(0.45)
            } else if down_btn.hovered() {
                palette.text
            } else {
                palette.secondary
            },
        );
        if can_down && down_btn.clicked() {
            reorder = Some((label.id.clone(), false));
        }
        if can_down {
            down_btn.bidi_hover_text(down_tip.as_ref());
        }

        let edit = ui.interact(
            edit_rect,
            egui::Id::unique(("label-edit", &label.id)),
            Sense::click(),
        );
        let rename = gettext(locale, "Rename or recolour");
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, rename.as_ref()));
        theme::paint_icon(
            ui,
            Icon::Pencil,
            edit_rect,
            14.0,
            if edit.hovered() {
                palette.text
            } else {
                palette.secondary
            },
        );
        if edit.clicked() {
            app.label_editing = Some((label.id.clone(), label.name.clone()));
            ui.memory_mut(|memory| memory.request_focus(rename_field_id(&label.id)));
        }
        edit.bidi_hover_text(rename.as_ref());
        let trash = ui.interact(
            delete_rect,
            egui::Id::unique(("label-delete", &label.id)),
            Sense::click(),
        );
        let remove = gettext(locale, "Delete this label. Its chats keep their messages.");
        trash.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, remove.as_ref()));
        theme::paint_icon(
            ui,
            Icon::Trash,
            delete_rect,
            14.0,
            if trash.hovered() {
                palette.danger
            } else {
                palette.secondary
            },
        );
        if trash.clicked() {
            delete = Some(label.id.clone());
        }
        trash.bidi_hover_text(remove.as_ref());
    }
    if let Some((id, name, color_hex)) = save {
        app.actions.push(Action::UpdateLabel {
            id,
            name,
            color_hex,
        });
    }
    if let Some((id, up)) = reorder {
        app.actions.push(Action::ReorderLabel { id, up });
    }
    if let Some(id) = promote {
        app.actions.push(Action::PromoteLabelToWhatsApp(id));
    }
    if let Some(id) = delete {
        app.actions.push(Action::DeleteLabel(id));
    }
}

/// Stable id for the field that renames one label.
fn rename_field_id(id: &str) -> egui::Id {
    egui::Id::unique(("label-rename", id))
}

/// Sends the label the create row describes.
fn create(app: &mut App) {
    let name = app.label_name.trim().to_owned();
    if name.is_empty() {
        return;
    }
    let color_hex = app.label_color.clone();
    let sync = app.settings.sync_whatsapp_lists && app.label_create_synced;
    app.actions.push(Action::CreateLabel {
        name,
        color_hex,
        sync,
    });
}

/// The next preset colour after this one, so a click always changes something.
fn next_color(hex: &str) -> String {
    match PRESET_COLORS
        .iter()
        .position(|preset| preset.eq_ignore_ascii_case(hex))
    {
        Some(at) => PRESET_COLORS[(at + 1) % PRESET_COLORS.len()].to_owned(),
        // A colour that is not one of the presets steps onto the first one.
        None => PRESET_COLORS[0].to_owned(),
    }
}

fn swatches(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let locale = app.locale;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
        for hex in PRESET_COLORS {
            let selected = app.label_color.eq_ignore_ascii_case(hex);
            let (rect, response) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::RadioButton,
                    true,
                    selected,
                    color_name(locale, hex),
                )
            });
            theme::reveal_focus(&response);
            ui.ctx()
                .data_mut(|data| data.insert_temp(swatch_id(hex), rect));
            ui.painter()
                .rect_filled(rect, CornerRadius::same(4), color_of(palette, hex));
            if selected || response.has_focus() {
                ui.painter().rect_stroke(
                    rect.expand(1.5),
                    CornerRadius::same(5),
                    Stroke::new(1.5, palette.text),
                    egui::StrokeKind::Outside,
                );
            }
            if response.clicked() {
                app.label_color = hex.to_owned();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::paths::AppDirs;
    use crate::settings::Settings;

    fn label(id: &str, name: &str) -> Label {
        Label {
            id: id.to_owned(),
            name: name.to_owned(),
            color_hex: "#22c55e".to_owned(),
            created_at: 1,
            synced: false,
        }
    }

    /// Draws the label chips once, so their rects are recorded.
    fn draw(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(420.0, 240.0))),
            events,
            ..Default::default()
        };
        let palette = app.palette;
        let mut output = ctx.run_ui(input, |ui| {
            chip_row(app, ui, &palette);
        });
        output.textures_delta.clear();
    }

    fn click(pos: egui::Pos2) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    #[test]
    fn a_label_chip_picks_its_label_and_a_second_click_shows_all() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        app.labels = vec![label("label-1", "Work")];
        let ctx = egui::Context::default();
        app.attach(&ctx);
        draw(&mut app, &ctx, Vec::new());
        let rect = ctx
            .data(|data| data.get_temp::<Rect>(chip_id("label-1")))
            .expect("the label chip is drawn");
        let pos = rect.center();
        draw(&mut app, &ctx, click(pos));
        assert!(
            app.actions
                .contains(&Action::SelectLabel(Some("label-1".into()))),
            "a click picks the label"
        );
        app.actions.clear();
        app.label_filter = Some("label-1".into());
        draw(&mut app, &ctx, Vec::new());
        draw(&mut app, &ctx, click(pos));
        assert!(
            app.actions.contains(&Action::SelectLabel(None)),
            "a second click on the active chip shows every chat"
        );
    }

    #[test]
    fn the_label_row_appears_with_the_first_label() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        let ctx = egui::Context::default();
        app.attach(&ctx);
        draw(&mut app, &ctx, Vec::new());
        let drawn = |ctx: &egui::Context, id| ctx.data(|data| data.get_temp::<Rect>(id)).is_some();
        assert!(
            !drawn(&ctx, chip_row_id()),
            "no label row before there is a label"
        );
        app.labels = vec![label("label-1", "Work")];
        draw(&mut app, &ctx, Vec::new());
        assert!(drawn(&ctx, chip_row_id()), "the row appears with a label");
        assert!(
            drawn(&ctx, chip_id("label-1")),
            "each label gets its own chip"
        );
    }

    #[test]
    fn a_colour_falls_back_when_it_is_not_hex() {
        let palette = Palette::dark();
        assert_eq!(
            color_of(&palette, "#22c55e"),
            Color32::from_rgb(34, 197, 94)
        );
        assert_eq!(color_of(&palette, "22c55e"), Color32::from_rgb(34, 197, 94));
        assert_eq!(color_of(&palette, "green"), palette.accent);
        assert_eq!(color_of(&palette, "#12345"), palette.accent);
    }

    #[test]
    fn a_click_walks_the_preset_colours() {
        assert_eq!(next_color(PRESET_COLORS[0]), PRESET_COLORS[1]);
        assert_eq!(
            next_color(PRESET_COLORS[PRESET_COLORS.len() - 1]),
            PRESET_COLORS[0]
        );
        assert_eq!(next_color("#ffffff"), PRESET_COLORS[0]);
    }

    #[test]
    fn every_preset_colour_has_a_name() {
        for hex in PRESET_COLORS {
            assert_ne!(color_name(Locale::English, hex), "Colour", "{hex}");
        }
    }

    #[test]
    fn labeled_chat_row_expands_for_mini_pills() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        app.labels = vec![
            label("label-1", "ICN"),
            label("label-2", "[Kuliah]"),
            label("label-3", "Kelas"),
        ];
        let mut plain = Chat::new("100@s.whatsapp.net".into(), "Plain".into());
        plain.last_activity = 100;
        let mut tagged = Chat::new("200@s.whatsapp.net".into(), "Tagged".into());
        tagged.last_activity = 200;
        tagged.labels = vec!["label-2".into(), "label-1".into(), "missing-label".into()];
        app.chats = vec![tagged.clone(), plain.clone()];

        let resolved: Vec<&str> = chat_labels(&app, &tagged)
            .into_iter()
            .map(|l| l.name.as_str())
            .collect();
        assert_eq!(resolved, vec!["ICN", "[Kuliah]"]);

        let ctx = egui::Context::default();
        app.attach(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(420.0, 480.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            crate::ui::chats::show(&mut app, ui);
        });
        output.textures_delta.clear();

        let plain_rect = ctx
            .data(|data| data.get_temp::<Rect>(crate::ui::chats::chat_row_id(&plain.id)))
            .expect("plain chat row is drawn");
        let tagged_rect = ctx
            .data(|data| data.get_temp::<Rect>(crate::ui::chats::chat_row_id(&tagged.id)))
            .expect("tagged chat row is drawn");
        assert_eq!(plain_rect.height(), theme::ROW_HEIGHT);
        assert_eq!(
            tagged_rect.height(),
            theme::ROW_HEIGHT + CARD_PILL_ROW_EXTRA
        );

        // Turning off `show_label_pills` hides the pill row and restores the compact row height.
        app.settings.show_label_pills = false;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(420.0, 480.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            crate::ui::chats::show(&mut app, ui);
        });
        output.textures_delta.clear();
        let tagged_hidden_rect = ctx
            .data(|data| data.get_temp::<Rect>(crate::ui::chats::chat_row_id(&tagged.id)))
            .expect("tagged chat row is drawn when pills are disabled");
        assert_eq!(tagged_hidden_rect.height(), theme::ROW_HEIGHT);
    }

    #[test]
    fn max_label_pills_caps_visible_badges_and_keeps_auto_default() {
        let ctx = egui::Context::default();
        let palette = Palette::dark();
        let items = [
            label("l-1", "Work"),
            label("l-2", "VIP"),
            label("l-3", "School"),
            label("l-4", "Family"),
        ];
        let refs: Vec<&Label> = items.iter().collect();

        let mut drawn_auto = 0;
        let mut drawn_one = 0;
        let mut drawn_two = 0;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(480.0, 120.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            drawn_auto = paint_card_pills(ui, &palette, &refs, None, 0.0, 420.0, 0.0);
            drawn_one = paint_card_pills(ui, &palette, &refs, Some(1), 0.0, 420.0, 24.0);
            drawn_two = paint_card_pills(ui, &palette, &refs, Some(2), 0.0, 420.0, 48.0);
        });
        output.textures_delta.clear();

        assert_eq!(drawn_auto, 4);
        assert_eq!(drawn_one, 1);
        assert_eq!(drawn_two, 2);
    }

    #[test]
    fn manager_offers_reorder_and_promote_actions() {
        let directory = tempfile::tempdir().unwrap();
        let (mut app, _events) =
            App::headless(AppDirs::under(directory.path()), Settings::default());
        let mut synced = label("l-wa", "VIP");
        synced.synced = true;
        let local = label("l-local", "Scratch");
        app.labels = vec![synced, local];
        let ctx = egui::Context::default();
        app.attach(&ctx);

        let draw_manager = |app: &mut App, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(520.0, 360.0))),
                events,
                ..Default::default()
            };
            let palette = app.palette;
            let mut output = ctx.run_ui(input, |ui| {
                manager(app, ui, &palette);
            });
            output.textures_delta.clear();
        };

        draw_manager(&mut app, Vec::new());
        let up_rect = ctx
            .data(|data| data.get_temp::<Rect>(move_up_id("l-local")))
            .expect("move up button drawn");
        let promote_rect = ctx
            .data(|data| data.get_temp::<Rect>(promote_id("l-local")))
            .expect("promote button drawn for local label");
        assert!(
            ctx.data(|data| data.get_temp::<Rect>(promote_id("l-wa")))
                .is_none(),
            "synced WhatsApp list does not show promote button"
        );

        draw_manager(&mut app, click(up_rect.center()));
        assert!(app.actions.contains(&Action::ReorderLabel {
            id: "l-local".into(),
            up: true,
        }));

        app.actions.clear();
        draw_manager(&mut app, click(promote_rect.center()));
        assert!(
            app.actions
                .contains(&Action::PromoteLabelToWhatsApp("l-local".into()))
        );
    }
}
