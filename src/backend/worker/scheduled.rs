//! Native WhatsApp scheduled messages via `whatsapp_rust::Client::scheduled()`.
//!
//! Covers receiving conditional-reveal envelopes silently, opening them when
//! WhatsApp delivers the reveal key, probing the account's AB rollout flags,
//! preparing/publishing new scheduled messages, and cancelling pending ones.

use super::*;
use crate::model::{ScheduledMessageEntry, ScheduledSupport};
use whatsapp_rust::features::{ScheduledAcknowledgement, ScheduledRevealKey};
use whatsapp_rust::wacore::iq::abprops::{AbDefault, AbProp, web};
use whatsapp_rust::wacore::scheduled::ScheduledMessage;

const DEFAULT_MIN_SECS: u64 = 10 * 60;
const DEFAULT_MAX_SECS: u64 = 14 * 24 * 3600;

impl Worker {
    /// Checks the server's AB rollout flags for scheduled message sending on
    /// this companion session and reports them to the UI.
    pub(super) fn check_scheduled_support(&self) {
        let Some(client) = self.connected_client() else {
            return;
        };
        let events = self.events.clone();
        let waker = self.waker.clone();
        tokio::spawn(async move {
            let text = client
                .ab_prop_enabled(web::SCHEDULED_MESSAGES_SENDER_ENABLED)
                .await
                == Some(true);
            let media = client
                .ab_prop_enabled(web::SCHEDULED_MESSAGES_PHOTO_VIDEO_SENDER_ENABLED)
                .await
                == Some(true);
            let _ = events.send(Event::ScheduledSupport(ScheduledSupport {
                text,
                media,
                min_secs: DEFAULT_MIN_SECS,
                max_secs: DEFAULT_MAX_SECS,
            }));
            waker.wake();
        });
    }

    /// Emits the pending scheduled messages stored for `chat`.
    pub(super) fn emit_scheduled(&self, chat: &str) {
        let entries = self.archive.scheduled_for_chat(chat).unwrap_or_default();
        self.emit(Event::ScheduledList {
            chat: chat.to_owned(),
            entries,
        });
    }

    /// Files an incoming `ConditionalRevealMessage` (`SCHEDULED_MESSAGE`)
    /// silently in the archive so it never shows up as "Unsupported: message".
    /// If its reveal key already arrived out of order, opens it immediately.
    pub(super) fn ingest_scheduled_envelope(
        &mut self,
        chat: &str,
        info: &MessageInfo,
        sender: &str,
        from_me: bool,
        message: &wa::Message,
    ) -> bool {
        let Some(envelope) = ScheduledMessage::from_message(message) else {
            return false;
        };
        let rkid = envelope.reveal_key_id().to_owned();
        let meta = info
            .meta_info
            .as_deref()
            .and_then(|meta| meta.scheduled.as_deref());
        let scheduled_at = meta
            .map(|m| m.scheduled_at as i64)
            .unwrap_or_else(|| info.timestamp.as_secs());
        let key_bytes = meta
            .and_then(|m| m.reveal_key.as_ref())
            .map(|k| k.as_bytes().to_vec());
        let raw = message.encode_to_vec();
        // If a reveal key already arrived before the envelope, reuse it.
        let existing_key = self
            .archive
            .scheduled_by_rkid(&rkid)
            .ok()
            .and_then(|rows| rows.into_iter().find_map(|row| row.reveal_key))
            .or(key_bytes);

        let _ = self.archive.put_scheduled(
            chat,
            &info.id,
            &rkid,
            existing_key.as_deref(),
            scheduled_at,
            from_me,
            sender,
            Some(&raw),
            None,
            "pending",
        );

        // If this is someone else's message and the reveal key is already on
        // disk, decrypt and file it now.
        if !from_me
            && let Some(key_raw) = existing_key.as_deref()
            && let Ok(key_arr) = <[u8; 32]>::try_from(key_raw)
        {
            let key = ScheduledRevealKey::from_bytes(key_arr);
            if let Ok(inner) = envelope.open(&key) {
                let mut revealed_info = info.clone();
                revealed_info.timestamp = info.timestamp;
                let _ = self.archive.delete_scheduled(chat, &info.id);
                self.ingest(&Arc::new(inner), &revealed_info);
                self.emit_scheduled(chat);
                return true;
            }
        }
        self.emit_scheduled(chat);
        true
    }

    /// Handles `Event::ScheduledMessageRevealed`: persists the key and tries
    /// to open any matching waiting envelope.
    pub(super) fn on_scheduled_revealed(
        &mut self,
        revealed: &whatsapp_rust::wacore::types::events::ScheduledMessageRevealed,
    ) {
        let rkid = revealed.reveal_key_id.as_str();
        let scheduled_at = revealed.scheduled_at.map(|t| t as i64);
        let key_bytes = revealed.reveal_key.as_bytes();
        let _ = self
            .archive
            .set_scheduled_key(rkid, key_bytes, scheduled_at);

        let Ok(rows) = self.archive.scheduled_by_rkid(rkid) else {
            return;
        };
        for row in rows {
            let Some(raw) = row.raw.as_deref() else {
                continue;
            };
            let Ok(outer) = wa::Message::decode_from_slice(raw) else {
                continue;
            };
            let Some(envelope) = ScheduledMessage::from_message(&outer) else {
                continue;
            };
            let Ok(inner) = envelope.open(&revealed.reveal_key) else {
                continue;
            };
            let _ = self
                .archive
                .delete_scheduled(&row.entry.chat, &row.entry.id);
            let mut info = MessageInfo {
                id: row.entry.id.clone().into(),
                timestamp: whatsapp_rust::wacore::time::Timestamp::from_secs(
                    scheduled_at.unwrap_or(row.entry.scheduled_at),
                )
                .unwrap_or(whatsapp_rust::wacore::time::Timestamp::UNIX_EPOCH),
                ..Default::default()
            };
            if let Some(chat_jid) = Self::jid_of(&row.entry.chat) {
                info.source.chat = chat_jid;
            }
            if let Some(sender_jid) = Self::jid_of(&row.entry.sender) {
                info.source.sender = sender_jid;
            }
            info.source.is_from_me = row.entry.from_me;
            self.ingest(&Arc::new(inner), &info);
            self.emit_scheduled(&row.entry.chat);
        }
    }

    /// Handles `Event::ScheduledMessagePosted`: reveals our own message once
    /// WhatsApp confirms it was posted, or drops it if posting failed.
    pub(super) fn on_scheduled_posted(
        &mut self,
        posted: &whatsapp_rust::wacore::types::events::ScheduledMessagePosted,
    ) {
        let rkid = posted.reveal_key_id.as_str();
        let Ok(rows) = self.archive.scheduled_by_rkid(rkid) else {
            return;
        };
        for row in rows {
            if !posted.was_posted() {
                let _ = self
                    .archive
                    .delete_scheduled(&row.entry.chat, &row.entry.id);
                self.emit_scheduled(&row.entry.chat);
                continue;
            }
            if let (Some(raw), Some(key_raw)) = (row.raw.as_deref(), row.reveal_key.as_deref())
                && let Ok(outer) = wa::Message::decode_from_slice(raw)
                && let Some(envelope) = ScheduledMessage::from_message(&outer)
                && let Ok(key_arr) = <[u8; 32]>::try_from(key_raw)
                && let Ok(inner) = envelope.open(&ScheduledRevealKey::from_bytes(key_arr))
            {
                let _ = self
                    .archive
                    .delete_scheduled(&row.entry.chat, &row.entry.id);
                let mut info = MessageInfo {
                    id: row.entry.id.clone().into(),
                    timestamp: whatsapp_rust::wacore::time::Timestamp::from_secs(
                        row.entry.scheduled_at,
                    )
                    .unwrap_or(whatsapp_rust::wacore::time::Timestamp::UNIX_EPOCH),
                    ..Default::default()
                };
                if let Some(chat_jid) = Self::jid_of(&row.entry.chat) {
                    info.source.chat = chat_jid;
                }
                if let Some(sender_jid) = Self::jid_of(&row.entry.sender) {
                    info.source.sender = sender_jid;
                }
                info.source.is_from_me = true;
                self.ingest(&Arc::new(inner), &info);
            } else {
                let _ = self
                    .archive
                    .delete_scheduled(&row.entry.chat, &row.entry.id);
            }
            self.emit_scheduled(&row.entry.chat);
        }
    }

    /// Handles `ProtocolMessage::Type::MESSAGE_UNSCHEDULE`.
    pub(super) fn on_message_unscheduled(&mut self, chat: &str, target_id: &str) {
        let _ = self.archive.delete_scheduled(chat, target_id);
        self.emit_scheduled(chat);
    }

    /// Prepares, stores recovery data, and publishes a scheduled text message.
    pub(super) fn schedule_text(&mut self, chat: ChatId, text: String, send_at: u64) {
        let (Some(client), Some(jid)) = (self.connected_client(), Self::jid_of(&chat)) else {
            self.emit(Event::ScheduledResult {
                chat,
                error: Some(
                    crate::i18n::gettext(self.locale, "Not connected to WhatsApp").into_owned(),
                ),
            });
            return;
        };
        let message = outgoing_text(text.clone(), None, &[]);
        let sender = self.me();
        let preview = text.trim().chars().take(120).collect::<String>();
        let commands = self.commands.clone();
        let session = self.account_session;
        tokio::spawn(async move {
            let mut prepared = match client.scheduled().prepare(jid, message, send_at) {
                Ok(prepared) => prepared,
                Err(error) => {
                    let _ = commands.send(Command::ScheduledPublished {
                        session,
                        chat,
                        id: String::new(),
                        error: Some(error.to_string()),
                    });
                    return;
                }
            };
            let rkid = prepared.reveal_key_id().to_owned();
            let key_bytes = prepared.reveal_key().as_bytes().to_vec();
            let raw = prepared.envelope().encode_to_vec();
            let msg_id = match prepared.message_ref() {
                Ok(reference) => reference.id().as_str().to_owned(),
                Err(error) => {
                    let _ = commands.send(Command::ScheduledPublished {
                        session,
                        chat,
                        id: String::new(),
                        error: Some(error.to_string()),
                    });
                    return;
                }
            };
            // Persist recovery data in SQLite before publishing to WhatsApp.
            let (saved_tx, saved_rx) = tokio::sync::oneshot::channel();
            if commands
                .send(Command::ScheduledPrepared {
                    session,
                    chat: chat.clone(),
                    id: msg_id.clone(),
                    reveal_key_id: rkid,
                    reveal_key: key_bytes,
                    scheduled_at: send_at as i64,
                    sender,
                    raw,
                    body_preview: preview,
                    saved: saved_tx,
                })
                .is_err()
            {
                return;
            }
            match saved_rx.await {
                Ok(Ok(())) => {}
                Ok(Err(error)) => {
                    let _ = commands.send(Command::ScheduledPublished {
                        session,
                        chat,
                        id: msg_id,
                        error: Some(error),
                    });
                    return;
                }
                Err(_) => return,
            }
            let error = match prepared.publish().await {
                Ok(result) => match result.acknowledgement {
                    ScheduledAcknowledgement::Accepted => None,
                    ScheduledAcknowledgement::Rejected { code } => Some(format!(
                        "WhatsApp rejected the scheduled message (code {code})"
                    )),
                    _ => None,
                },
                Err(error) => Some(error.to_string()),
            };
            let _ = commands.send(Command::ScheduledPublished {
                session,
                chat,
                id: msg_id,
                error,
            });
        });
    }

    pub(super) fn scheduled_published(&mut self, chat: ChatId, id: String, error: Option<String>) {
        if error.is_some() && !id.is_empty() {
            let _ = self.archive.delete_scheduled(&chat, &id);
        }
        self.emit_scheduled(&chat);
        self.emit(Event::ScheduledResult { chat, error });
    }

    /// Cancels an already-scheduled message via `ProtocolMessage::MESSAGE_UNSCHEDULE`.
    pub(super) fn unschedule_message(&mut self, chat: ChatId, id: String, reveal_key_id: String) {
        let (Some(client), Some(jid)) = (self.connected_client(), Self::jid_of(&chat)) else {
            self.emit(Event::ScheduledResult {
                chat,
                error: Some(
                    crate::i18n::gettext(self.locale, "Not connected to WhatsApp").into_owned(),
                ),
            });
            return;
        };
        let commands = self.commands.clone();
        let session = self.account_session;
        tokio::spawn(async move {
            let error = (|| async {
                let msg_id = whatsapp_rust::MessageId::new(&id).map_err(|e| e.to_string())?;
                let target = whatsapp_rust::MessageRef::new(&jid, msg_id, None, true)
                    .map_err(|e| e.to_string())?;
                let result = client
                    .scheduled()
                    .unschedule(&target, &reveal_key_id)
                    .await
                    .map_err(|e| e.to_string())?;
                match result.acknowledgement {
                    ScheduledAcknowledgement::Rejected { code } => {
                        Err(format!("WhatsApp rejected unschedule (code {code})"))
                    }
                    _ => Ok(()),
                }
            })()
            .await
            .err();
            let _ = commands.send(Command::Unscheduled {
                session,
                chat,
                id,
                error,
            });
        });
    }

    pub(super) fn finish_unschedule(&mut self, chat: ChatId, id: String, error: Option<String>) {
        if error.is_none() {
            let _ = self.archive.delete_scheduled(&chat, &id);
        }
        self.emit_scheduled(&chat);
        self.emit(Event::ScheduledResult { chat, error });
    }
}

#[allow(dead_code)]
fn _keep_types(_: ScheduledMessageEntry, _: AbProp) -> AbDefault {
    AbDefault::Bool(false)
}
