//! Dialog for scheduling native WhatsApp messages and managing pending ones.

use egui::{Align, CornerRadius, Frame, Margin, Stroke, vec2};

use crate::app::App;
use crate::bidi::{ResponseExt as _, TextEditExt as _};
use crate::i18n::gettext;
use crate::model::{Action, ChatId};
use crate::theme::{self, Icon};

/// Modal dialog for picking a send time and listing pending scheduled messages.
pub fn dialog(app: &mut App, ui: &mut egui::Ui, chat: &ChatId) {
    let palette = app.palette;
    let locale = app.locale;

    ui.horizontal(|ui| {
        theme::icon(ui, Icon::Clock, 20.0, palette.accent);
        theme::text(
            ui,
            gettext(locale, "Schedule message"),
            theme::bold(18.0),
            palette.text,
        );
        ui.with_layout(super::mirror::from_end(ui, Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::X,
                16.0,
                palette.secondary,
                palette.text,
                gettext(locale, "Close").as_ref(),
            )
            .clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });

    ui.add_space(6.0);

    // Server rollout status badge.
    let (status_text, status_color) = match app.scheduled_support {
        Some(support) if support.text => (
            gettext(locale, "Native scheduling is enabled for this account"),
            palette.accent,
        ),
        Some(_) => (
            gettext(
                locale,
                "WhatsApp has not enabled native scheduled sending for this linked device yet",
            ),
            palette.danger,
        ),
        None => (
            gettext(locale, "Checking server scheduling availability..."),
            palette.secondary,
        ),
    };
    theme::paragraph(ui, status_text.as_ref(), theme::regular(12.5), status_color);

    ui.add_space(4.0);
    theme::text(
        ui,
        gettext(locale, "Message"),
        theme::medium(13.0),
        palette.secondary,
    );
    let hint = gettext(locale, "Write the message to schedule");
    ui.add(
        egui::TextEdit::multiline(&mut app.schedule_text)
            .id_salt("schedule-message-text")
            .bidi_hint_text(ui, &*hint, theme::regular(13.5))
            .desired_rows(3)
            .desired_width(f32::INFINITY)
            .font(theme::regular(13.5)),
    );

    ui.add_space(6.0);
    theme::text(
        ui,
        gettext(locale, "Send after"),
        theme::medium(13.0),
        palette.secondary,
    );

    let now = crate::util::now().max(0) as u64;
    let presets: [(&str, u64); 4] = [
        ("+15 min", 15 * 60),
        ("+1 hour", 60 * 60),
        ("+3 hours", 3 * 60 * 60),
        ("+1 day", 24 * 60 * 60),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (label, delta) in presets {
            let selected = app.schedule_offset_secs == delta;
            if theme::pill_button(ui, &palette, label, selected).clicked() {
                app.schedule_offset_secs = delta;
            }
        }
    });

    let target_ts = (now + app.schedule_offset_secs) as i64;
    let stamp = crate::util::chat_stamp(locale, target_ts);
    theme::text(
        ui,
        format!("{}: {stamp}", gettext(locale, "Scheduled for")),
        theme::regular(12.5),
        palette.secondary,
    );

    if let Some(error) = app.schedule_error.as_deref() {
        ui.add_space(4.0);
        theme::paragraph(ui, error, theme::regular(12.5), palette.danger);
    }

    let pending = app
        .scheduled_messages
        .get(chat)
        .cloned()
        .unwrap_or_default();
    if !pending.is_empty() {
        ui.add_space(8.0);
        theme::text(
            ui,
            gettext(locale, "Pending in this chat"),
            theme::medium(13.0),
            palette.secondary,
        );
        egui::ScrollArea::vertical()
            .id_salt("scheduled-pending-list")
            .max_height(150.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for entry in pending {
                    Frame::new()
                        .fill(palette.surface)
                        .stroke(Stroke::new(1.0, palette.outline))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    let label = entry
                                        .body_preview
                                        .as_deref()
                                        .filter(|s| !s.is_empty())
                                        .unwrap_or("Scheduled message");
                                    theme::text(ui, label, theme::medium(13.0), palette.text);
                                    theme::text(
                                        ui,
                                        crate::util::chat_stamp(locale, entry.scheduled_at),
                                        theme::regular(11.5),
                                        palette.dim,
                                    );
                                });
                                ui.with_layout(super::mirror::from_end(ui, Align::Center), |ui| {
                                    if entry.from_me
                                        && theme::icon_button(
                                            ui,
                                            Icon::Trash,
                                            14.0,
                                            palette.secondary,
                                            palette.danger,
                                            gettext(locale, "Cancel scheduled message").as_ref(),
                                        )
                                        .bidi_hover_text(
                                            gettext(locale, "Cancel scheduled message").as_ref(),
                                        )
                                        .clicked()
                                    {
                                        app.actions.push(Action::UnscheduleMessage {
                                            chat: entry.chat.clone(),
                                            id: entry.id.clone(),
                                            reveal_key_id: entry.reveal_key_id.clone(),
                                        });
                                    }
                                });
                            });
                        });
                    ui.add_space(4.0);
                }
            });
    }

    let can_send = !app.schedule_text.trim().is_empty() && !app.schedule_busy;
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(super::mirror::from_end(ui, Align::Center), |ui| {
            let label = if app.schedule_busy {
                gettext(locale, "Scheduling...")
            } else {
                gettext(locale, "Schedule")
            };
            if ui
                .add_enabled_ui(can_send, |ui| {
                    theme::pill_button(ui, &palette, label.as_ref(), true)
                })
                .inner
                .clicked()
                && can_send
            {
                app.actions.push(Action::ScheduleText {
                    chat: chat.clone(),
                    text: app.schedule_text.trim().to_owned(),
                    send_at: now + app.schedule_offset_secs,
                });
            }
            if theme::pill_button(ui, &palette, gettext(locale, "Cancel").as_ref(), false).clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
}
