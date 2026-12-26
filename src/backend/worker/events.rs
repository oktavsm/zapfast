//! Native WhatsApp events via `whatsapp_rust::Client::events()`.
//!
//! Handles classifying `event_message` into `Content::Event`, persisting event
//! definitions and secrets, decrypting incoming `EncEventResponseMessage` RSVPs,
//! creating new events, and sending Going / Maybe / Not going responses.

use super::*;
use crate::model::{EventDraft, EventRsvp};
use whatsapp_rust::features::{EventCreationParams, EventResponseType};
use whatsapp_rust::wacore::event::decrypt_event_response_with_secret;

fn to_proto_rsvp(response: EventRsvp) -> EventResponseType {
    match response {
        EventRsvp::Going => EventResponseType::Going,
        EventRsvp::Maybe => EventResponseType::Maybe,
        EventRsvp::NotGoing => EventResponseType::NotGoing,
    }
}

fn from_proto_rsvp(response: EventResponseType) -> Option<EventRsvp> {
    match response {
        EventResponseType::Going => Some(EventRsvp::Going),
        EventResponseType::Maybe => Some(EventRsvp::Maybe),
        EventResponseType::NotGoing => Some(EventRsvp::NotGoing),
        _ => None,
    }
}

/// Converts a protobuf `EventMessage` into our archived `Content::Event`.
pub(super) fn classify(event: &wa::message::EventMessage) -> Content {
    Content::Event {
        name: non_empty(&event.name).unwrap_or_else(|| "Event".to_owned()),
        description: non_empty(&event.description),
        start_time: event.start_time,
        end_time: event.end_time,
        location_name: event
            .location
            .as_option()
            .and_then(|loc| non_empty(&loc.name)),
        join_link: non_empty(&event.join_link),
        canceled: event.is_canceled.unwrap_or(false),
        going: 0,
        maybe: 0,
        not_going: 0,
        my_response: None,
    }
}

fn event_secret(message: &wa::Message) -> Option<&[u8]> {
    let base = message.base_message();
    message
        .message_context_info
        .as_option()
        .or(base.message_context_info.as_option())
        .and_then(|ctx| ctx.message_secret.as_deref())
        .filter(|secret| secret.len() == 32)
}

impl Worker {
    /// Stores the event metadata and RSVP decryption secret when an event
    /// message is archived.
    pub(super) fn remember_event(
        &self,
        chat: &str,
        id: &str,
        creator: &str,
        message: &wa::Message,
    ) {
        let base = message.base_message();
        let Some(event) = base.event_message.as_option() else {
            return;
        };
        let secret = event_secret(message);
        let location_name = event
            .location
            .as_option()
            .and_then(|loc| non_empty(&loc.name));
        let _ = self.archive.put_event(
            chat,
            id,
            creator,
            secret,
            &non_empty(&event.name).unwrap_or_else(|| "Event".to_owned()),
            non_empty(&event.description).as_deref(),
            event.start_time,
            event.end_time,
            location_name.as_deref(),
            non_empty(&event.join_link).as_deref(),
            event.is_canceled.unwrap_or(false),
        );
    }

    /// Recomputes RSVP totals onto the archived `Content::Event` row and emits it.
    pub(super) fn refresh_event_counts(&mut self, chat: &str, event_id: &str) {
        let Ok(Some(mut row)) = self.archive.message(chat, event_id) else {
            return;
        };
        let Content::Event {
            going,
            maybe,
            not_going,
            my_response,
            ..
        } = &mut row.content
        else {
            return;
        };
        let Ok(counts) = self.archive.event_counts(chat, event_id, &self.me()) else {
            return;
        };
        *going = counts.going;
        *maybe = counts.maybe;
        *not_going = counts.not_going;
        *my_response = counts.my_response;
        let _ = self
            .archive
            .set_content(chat, event_id, &row.content, row.edited);
        self.emit_message(chat, event_id);
    }

    /// Decrypts and records an incoming `EncEventResponseMessage` RSVP.
    pub(super) fn ingest_event_response(
        &mut self,
        chat: &str,
        sender: &str,
        from_me: bool,
        base: &wa::Message,
        fallback_ms: i64,
    ) {
        let Some(enc) = base.enc_event_response_message.as_option() else {
            return;
        };
        let Some(key) = enc.event_creation_message_key.as_option() else {
            return;
        };
        let Some(event_id) = key.id.as_deref().filter(|id| !id.is_empty()) else {
            return;
        };
        let (Some(payload), Some(iv)) = (enc.enc_payload.as_deref(), enc.enc_iv.as_deref()) else {
            return;
        };
        let Ok(Some(stored)) = self.archive.event(chat, event_id) else {
            return;
        };
        let Some(secret) = stored.secret.as_deref().filter(|s| s.len() == 32) else {
            return;
        };
        let responder = if from_me {
            self.me()
        } else {
            sender.to_owned()
        };
        let decrypted = decrypt_event_response_with_secret(
            payload,
            iv,
            secret,
            event_id,
            &stored.creator,
            &responder,
        )
        .or_else(|_| {
            // Try paired LID form when the creator used a LID.
            let alt_responder = responder
                .split_once('@')
                .and_then(|(user, _)| {
                    self.lid_to_pn
                        .iter()
                        .find_map(|(lid, pn)| (pn == user).then(|| format!("{lid}@lid")))
                })
                .unwrap_or_else(|| responder.clone());
            decrypt_event_response_with_secret(
                payload,
                iv,
                secret,
                event_id,
                &stored.creator,
                &alt_responder,
            )
        });
        let Ok(response_msg) = decrypted else {
            log::debug!("could not decrypt event RSVP for {event_id}");
            return;
        };
        let Some(rsvp) = response_msg.response.and_then(from_proto_rsvp) else {
            return;
        };
        let timestamp_ms = response_msg.timestamp_ms.unwrap_or(fallback_ms);
        if self
            .archive
            .put_event_response(chat, event_id, &responder, rsvp, timestamp_ms)
            .unwrap_or(false)
        {
            self.refresh_event_counts(chat, event_id);
        }
    }

    /// Creates and sends a native WhatsApp event in `chat`.
    pub(super) fn create_event(&mut self, chat: ChatId, draft: EventDraft) {
        let (Some(client), Some(jid)) = (self.connected_client(), Self::jid_of(&chat)) else {
            self.emit(Event::EventCreated {
                chat,
                error: Some(
                    crate::i18n::gettext(self.locale, "Not connected to WhatsApp").into_owned(),
                ),
            });
            return;
        };
        let name = draft.name.trim().to_owned();
        if name.is_empty() {
            self.emit(Event::EventCreated {
                chat,
                error: Some(
                    crate::i18n::gettext(self.locale, "Event name is required").into_owned(),
                ),
            });
            return;
        }
        let location = draft
            .location_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|loc_name| {
                let mut location = wa::message::LocationMessage::default();
                location.name = Some(loc_name.to_owned());
                location
            });
        let params = EventCreationParams::builder()
            .name(name.clone())
            .maybe_description(draft.description.clone().filter(|s| !s.trim().is_empty()))
            .maybe_start_time(draft.start_time)
            .maybe_end_time(draft.end_time)
            .maybe_location(location)
            .maybe_join_link(draft.join_link.clone().filter(|s| !s.trim().is_empty()))
            .build();
        let commands = self.commands.clone();
        let session = self.account_session;
        let me = self.me();
        tokio::spawn(async move {
            let outcome = client
                .events()
                .create(jid, params)
                .await
                .map(|created| {
                    let id = created
                        .event_ref()
                        .map(|r| r.message().id().as_str().to_owned())
                        .unwrap_or_default();
                    let secret = created
                        .event_ref()
                        .map(|r| r.secret().as_bytes().to_vec())
                        .unwrap_or_default();
                    (id, secret, me)
                })
                .map_err(|e| e.to_string());
            let _ = commands.send(Command::EventCreated {
                session,
                chat,
                draft,
                outcome,
            });
        });
    }

    pub(super) fn event_created(
        &mut self,
        chat: ChatId,
        draft: EventDraft,
        outcome: Result<(String, Vec<u8>, String), String>,
    ) {
        let (id, secret, creator) = match outcome {
            Ok(data) => data,
            Err(error) => {
                self.emit(Event::EventCreated {
                    chat,
                    error: Some(error),
                });
                return;
            }
        };
        let description = draft.description.filter(|s| !s.trim().is_empty());
        let location_name = draft.location_name.filter(|s| !s.trim().is_empty());
        let join_link = draft.join_link.filter(|s| !s.trim().is_empty());
        let _ = self.archive.put_event(
            &chat,
            &id,
            &creator,
            Some(&secret),
            draft.name.trim(),
            description.as_deref(),
            draft.start_time,
            draft.end_time,
            location_name.as_deref(),
            join_link.as_deref(),
            false,
        );
        let row = Message {
            id: id.clone(),
            chat: chat.clone(),
            sender: creator,
            sender_name: None,
            from_me: true,
            timestamp: crate::util::now(),
            content: Content::Event {
                name: draft.name.trim().to_owned(),
                description,
                start_time: draft.start_time,
                end_time: draft.end_time,
                location_name,
                join_link,
                canceled: false,
                going: 0,
                maybe: 0,
                not_going: 0,
                my_response: None,
            },
            status: Delivery::Sent,
            delivered_at: None,
            read_at: None,
            quoted: None,
            reactions: Vec::new(),
            history_order: None,
            edited: false,
            mentions: Vec::new(),
            forwarded: false,
            thumbnail: None,
        };
        self.store_message(row, None, None);
        self.emit(Event::EventCreated { chat, error: None });
    }

    /// Sends an RSVP (`Going` / `Maybe` / `NotGoing`) to a group or 1:1 event.
    pub(super) fn respond_event(&mut self, chat: ChatId, event_id: String, response: EventRsvp) {
        let (Some(client), Some(chat_jid)) = (self.connected_client(), Self::jid_of(&chat)) else {
            return;
        };
        let Ok(Some(stored)) = self.archive.event(&chat, &event_id) else {
            return;
        };
        let (Some(secret), Some(creator_jid)) = (
            stored.secret.filter(|s| s.len() == 32),
            Self::jid_of(&stored.creator),
        ) else {
            return;
        };
        let me = self.me();
        let commands = self.commands.clone();
        let session = self.account_session;
        tokio::spawn(async move {
            let error = client
                .events()
                .respond_raw(
                    chat_jid,
                    &event_id,
                    &creator_jid,
                    &secret,
                    to_proto_rsvp(response),
                    None,
                )
                .await
                .err()
                .map(|e| e.to_string());
            let _ = commands.send(Command::EventResponded {
                session,
                chat,
                event_id,
                sender: me,
                response,
                error,
            });
        });
    }

    pub(super) fn event_responded(
        &mut self,
        chat: ChatId,
        event_id: String,
        sender: String,
        response: EventRsvp,
        error: Option<String>,
    ) {
        if let Some(error) = error {
            self.emit(Event::Error(error));
            return;
        }
        let now_ms = crate::util::now() * 1000;
        let _ = self
            .archive
            .put_event_response(&chat, &event_id, &sender, response, now_ms);
        self.refresh_event_counts(&chat, &event_id);
    }
}
