//! Event creation modal and in-chat event card with RSVP buttons.

use egui::{Align, CornerRadius, Frame, Margin, Stroke, vec2};

use crate::app::App;
use crate::bidi::TextEditExt as _;
use crate::i18n::{Locale, gettext};
use crate::model::{Action, ChatId, Content, EventDraft, EventRsvp, Message};
use crate::theme::{self, Icon, Palette};

/// Dialog for creating a native WhatsApp event in `chat`.
pub fn create(app: &mut App, ui: &mut egui::Ui, chat: &ChatId) {
    let palette = app.palette;
    let locale = app.locale;

    ui.horizontal(|ui| {
        theme::icon(ui, Icon::Calendar, 20.0, palette.accent);
        theme::text(
            ui,
            gettext(locale, "Create event"),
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
    ui.add_enabled_ui(!app.event_creating, |ui| {
        theme::text(
            ui,
            gettext(locale, "Event name"),
            theme::medium(13.0),
            palette.secondary,
        );
        let name_hint = gettext(locale, "Team sync, study group...");
        ui.add(
            egui::TextEdit::singleline(&mut app.event_draft.name)
                .id_salt("event-name")
                .bidi_hint_text(ui, &*name_hint, theme::regular(13.5))
                .desired_width(f32::INFINITY)
                .font(theme::regular(13.5)),
        );

        ui.add_space(4.0);
        theme::text(
            ui,
            gettext(locale, "Description (optional)"),
            theme::medium(13.0),
            palette.secondary,
        );
        let desc = app.event_draft.description.get_or_insert_with(String::new);
        let desc_hint = gettext(locale, "Add details");
        ui.add(
            egui::TextEdit::multiline(desc)
                .id_salt("event-description")
                .bidi_hint_text(ui, &*desc_hint, theme::regular(13.5))
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .font(theme::regular(13.5)),
        );

        ui.add_space(4.0);
        theme::text(
            ui,
            gettext(locale, "Location (optional)"),
            theme::medium(13.0),
            palette.secondary,
        );
        let loc = app
            .event_draft
            .location_name
            .get_or_insert_with(String::new);
        let loc_hint = gettext(locale, "Room or address");
        ui.add(
            egui::TextEdit::singleline(loc)
                .id_salt("event-location")
                .bidi_hint_text(ui, &*loc_hint, theme::regular(13.5))
                .desired_width(f32::INFINITY)
                .font(theme::regular(13.5)),
        );

        ui.add_space(4.0);
        theme::text(
            ui,
            gettext(locale, "Starts in"),
            theme::medium(13.0),
            palette.secondary,
        );
        let now = crate::util::now();
        let current_start = app.event_draft.start_time.unwrap_or(now + 3600);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (label, delta) in [
                ("+1 hour", 3600_i64),
                ("+3 hours", 3 * 3600),
                ("+1 day", 24 * 3600),
                ("+3 days", 3 * 24 * 3600),
            ] {
                let target = now + delta;
                let active = (current_start - target).abs() < 120;
                if theme::pill_button(ui, &palette, label, active).clicked() {
                    app.event_draft.start_time = Some(target);
                }
            }
        });
        if app.event_draft.start_time.is_none() {
            app.event_draft.start_time = Some(now + 3600);
        }
        if let Some(start) = app.event_draft.start_time {
            theme::text(
                ui,
                crate::util::chat_stamp(locale, start),
                theme::regular(12.0),
                palette.dim,
            );
        }
    });

    let can_create = !app.event_creating && !app.event_draft.name.trim().is_empty();
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(super::mirror::from_end(ui, Align::Center), |ui| {
            let label = if app.event_creating {
                gettext(locale, "Creating...")
            } else {
                gettext(locale, "Create event")
            };
            if ui
                .add_enabled_ui(can_create, |ui| {
                    theme::pill_button(ui, &palette, label.as_ref(), true)
                })
                .inner
                .clicked()
                && can_create
            {
                let draft = EventDraft {
                    name: app.event_draft.name.trim().to_owned(),
                    description: app
                        .event_draft
                        .description
                        .clone()
                        .filter(|s| !s.trim().is_empty()),
                    start_time: app.event_draft.start_time,
                    end_time: app.event_draft.end_time,
                    location_name: app
                        .event_draft
                        .location_name
                        .clone()
                        .filter(|s| !s.trim().is_empty()),
                    join_link: app
                        .event_draft
                        .join_link
                        .clone()
                        .filter(|s| !s.trim().is_empty()),
                };
                app.actions.push(Action::CreateEvent {
                    chat: chat.clone(),
                    draft,
                });
            }
            if theme::pill_button(ui, &palette, gettext(locale, "Cancel").as_ref(), false).clicked()
            {
                app.actions.push(Action::CloseDialog);
            }
        });
    });
}

/// Renders an event bubble card with its schedule, location, and RSVP buttons.
#[allow(clippy::too_many_arguments)]
pub fn card(
    ui: &mut egui::Ui,
    palette: &Palette,
    locale: Locale,
    message: &Message,
    width: f32,
    connected: bool,
    actions: &mut Vec<Action>,
) {
    let Content::Event {
        name,
        description,
        start_time,
        end_time,
        location_name,
        join_link,
        canceled,
        going,
        maybe,
        not_going,
        my_response,
    } = &message.content
    else {
        return;
    };

    ui.set_max_width(width.max(180.0));
    Frame::new()
        .fill(palette.surface.gamma_multiply(0.55))
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                theme::icon(
                    ui,
                    Icon::Calendar,
                    16.0,
                    if *canceled {
                        palette.danger
                    } else {
                        palette.accent
                    },
                );
                theme::text(ui, name, theme::semibold(14.5), palette.text);
            });
            if *canceled {
                theme::text(
                    ui,
                    gettext(locale, "Canceled"),
                    theme::medium(12.0),
                    palette.danger,
                );
            }
            if let Some(start) = start_time {
                let when = match end_time {
                    Some(end) => format!(
                        "{} - {}",
                        crate::util::chat_stamp(locale, *start),
                        crate::util::chat_stamp(locale, *end)
                    ),
                    None => crate::util::chat_stamp(locale, *start),
                };
                theme::text(ui, when, theme::regular(12.5), palette.secondary);
            }
            if let Some(loc) = location_name {
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::MapPin, 13.0, palette.dim);
                    theme::text(ui, loc, theme::regular(12.5), palette.secondary);
                });
            }
            if let Some(desc) = description {
                ui.add_space(2.0);
                theme::paragraph(ui, desc, theme::regular(12.5), palette.text);
            }
            if let Some(link) = join_link {
                ui.horizontal(|ui| {
                    theme::icon(ui, Icon::Link, 13.0, palette.accent);
                    theme::text(ui, link, theme::regular(12.0), palette.accent);
                });
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                let choices = [
                    (
                        EventRsvp::Going,
                        format!("{} ({going})", gettext(locale, "Going")),
                    ),
                    (
                        EventRsvp::Maybe,
                        format!("{} ({maybe})", gettext(locale, "Maybe")),
                    ),
                    (
                        EventRsvp::NotGoing,
                        format!("{} ({not_going})", gettext(locale, "Can't go")),
                    ),
                ];
                for (rsvp, label) in choices {
                    let selected = *my_response == Some(rsvp);
                    if ui
                        .add_enabled_ui(connected && !canceled, |ui| {
                            theme::pill_button(ui, palette, &label, selected)
                        })
                        .inner
                        .clicked()
                    {
                        actions.push(Action::RespondEvent {
                            chat: message.chat.clone(),
                            message: message.id.clone(),
                            response: rsvp,
                        });
                    }
                }
            });
        });
}
