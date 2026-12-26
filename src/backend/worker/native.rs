//! Worker helpers for view-once text/voice sends and HD dual-upload downloads.

use super::*;

impl Worker {
    /// Experimental: sends a text message carrying `ExtendedTextMessage.view_once = true`.
    /// Note: `whatsapp-rust`'s `is_view_once()` already recognises this inline flag
    /// and emits `<meta view_once="true"/>` on the wire.
    pub(super) fn send_view_once_text(
        &mut self,
        chat: ChatId,
        text: String,
        quoting: Option<crate::model::ReplyTarget>,
        mentions: Vec<String>,
    ) {
        let (context, shown) = match self.quote_target(&chat, quoting.as_ref()) {
            Ok(Some((context, shown))) => (Some(context), Some(shown)),
            Ok(None) => (None, None),
            Err(reason) => {
                self.refuse(chat, quoting, Unsent::Text(text), reason);
                return;
            }
        };
        let (Some(client), Some(jid)) = (self.connected_client(), Self::jid_of(&chat)) else {
            self.refuse(chat, quoting, Unsent::Text(text), Refusal::Offline);
            return;
        };
        let mut mentions = mentions;
        if self.wants_mention_all(&chat, &text) {
            crate::mentions::push_everyone_id(&mut mentions);
        }
        let mut ext = wa::message::ExtendedTextMessage::default();
        ext.text = Some(text.clone());
        ext.view_once = Some(true);
        if let Some(mut ctx) = context {
            if !mentions.is_empty() {
                ctx.mentioned_jid = mentions.clone();
            }
            ext.context_info = MessageField::some(ctx);
        } else if !mentions.is_empty() {
            let mut ctx = wa::ContextInfo::default();
            ctx.mentioned_jid = mentions.clone();
            ext.context_info = MessageField::some(ctx);
        }
        let mut message = wa::Message::default();
        message.extended_text_message = MessageField::some(ext);
        let expiration = self.apply_ephemeral(&chat, &mut message);
        let mentions = self.mentions_of(&mentions);
        let id = client.generate_message_id().into_string();
        let row = Message {
            id: id.clone(),
            chat: chat.clone(),
            sender: self.me(),
            sender_name: None,
            from_me: true,
            timestamp: crate::util::now(),
            content: Content::text(text),
            status: Delivery::Pending,
            delivered_at: None,
            read_at: None,
            quoted: shown,
            reactions: Vec::new(),
            history_order: None,
            edited: false,
            mentions,
            forwarded: false,
            thumbnail: None,
        };
        self.store_message(row, Some(message.encode_to_vec()), None);
        tokio::spawn(send_outgoing(
            client,
            self.commands.clone(),
            chat,
            jid,
            id,
            message,
            expiration,
            None,
        ));
    }

    /// Sends a voice note (PTT) marked view-once and wrapped in
    /// `view_once_message_v2_extension` matching WhatsApp's wire format.
    pub(super) fn send_view_once_voice(
        &mut self,
        chat: ChatId,
        samples: Vec<f32>,
        quoting: Option<crate::model::ReplyTarget>,
    ) {
        let (context, shown) = match self.quote_target(&chat, quoting.as_ref()) {
            Ok(Some((context, shown))) => (Some(Box::new(context)), Some(shown)),
            Ok(None) => (None, None),
            Err(reason) => {
                self.refuse(chat, quoting, Unsent::Voice(samples), reason);
                return;
            }
        };
        let Some(client) = self.connected_client() else {
            self.refuse(chat, quoting, Unsent::Voice(samples), Refusal::Offline);
            return;
        };
        let commands = self.commands.clone();
        let dir = self.dirs.media_cache_dir();
        let me = self.me();
        let locale = self.locale;

        tokio::spawn(async move {
            let outcome = async {
                let (bytes, seconds, waveform) = tokio::task::spawn_blocking(move || {
                    let mut samples = samples;
                    crate::voice::normalize(&mut samples);
                    let seconds = (samples.len() as f64 / f64::from(crate::voice::RATE))
                        .round()
                        .max(1.0) as u32;
                    let waveform = crate::voice::waveform(&samples);
                    crate::voice::encode(&samples).map(|bytes| (bytes, seconds, waveform))
                })
                .await
                .map_err(|error| error.to_string())??;
                let mut prepared =
                    prepare_voice(&client, bytes, seconds, waveform, context).await?;
                if let Some(audio) = prepared.message.audio_message.as_option_mut() {
                    audio.view_once = Some(true);
                }
                let inner = std::mem::take(&mut prepared.message);
                let mut wrapper = wa::message::FutureProofMessage::default();
                wrapper.message = MessageField::some(inner);
                prepared.message.view_once_message_v2_extension = MessageField::some(wrapper);
                file_outbound(&client, &chat, &me, &dir, prepared, None, Vec::new()).await
            }
            .await;
            match outcome {
                Ok((mut row, raw)) => {
                    row.quoted = shown;
                    let _ = commands.send(Command::Outbound {
                        chat,
                        row: Box::new(row),
                        raw,
                        turn: None,
                    });
                }
                Err(error) => {
                    let _ = commands.send(Command::Sent {
                        chat,
                        id: String::new(),
                        error: Some(
                            crate::i18n::gettext(
                                locale,
                                "Could not send the voice message: {error}",
                            )
                            .replace("{error}", &failure_text(locale, &error.to_string())),
                        ),
                    });
                }
            }
        });
    }

    /// Emits message ids in `chat` that have a paired HD child copy available.
    pub(super) fn emit_hd_media_ids(&self, chat: &str) {
        let ids = self.archive.hd_media_ids(chat).unwrap_or_default();
        self.emit(Event::HdMediaIds {
            chat: chat.to_owned(),
            ids,
        });
    }

    /// Downloads the paired HD dual-upload child for `message` and replaces the
    /// message's cached media path with the HD file.
    pub(super) fn download_hd_media(&mut self, chat: ChatId, message_id: String) {
        let Some(client) = self.connected_client() else {
            self.emit(Event::Error(
                crate::i18n::gettext(self.locale, "Not connected to WhatsApp").into_owned(),
            ));
            return;
        };
        let Ok(Some(raw)) = self.archive.hd_media(&chat, &message_id) else {
            return;
        };
        let Ok(child) = wa::Message::decode_from_slice(&raw) else {
            return;
        };
        let dir = self.dirs.media_cache_dir();
        let commands = self.commands.clone();
        let session = self.account_session;
        tokio::spawn(async move {
            let outcome: Result<(PathBuf, Option<u32>, Option<u32>, u64), String> = async {
                if let Some(image) = child.image_message.as_option() {
                    let mime = image.mimetype.as_deref().unwrap_or("image/jpeg");
                    let path = media_path(&dir, &chat, &format!("{message_id}-hd"), mime, None);
                    let saved = download_attachment(&client, image, &dir, &path, u64::MAX).await?;
                    let size = std::fs::metadata(&saved).map(|m| m.len()).unwrap_or(0);
                    Ok((saved, image.width, image.height, size))
                } else if let Some(video) = child.video_message.as_option() {
                    let mime = video.mimetype.as_deref().unwrap_or("video/mp4");
                    let path = media_path(&dir, &chat, &format!("{message_id}-hd"), mime, None);
                    let saved = download_attachment(&client, video, &dir, &path, u64::MAX).await?;
                    let size = std::fs::metadata(&saved).map(|m| m.len()).unwrap_or(0);
                    Ok((saved, video.width, video.height, size))
                } else {
                    Err("HD copy has no supported media".to_owned())
                }
            }
            .await;
            let _ = commands.send(Command::HdMediaDownloaded {
                session,
                chat,
                message: message_id,
                outcome,
            });
        });
    }

    pub(super) fn hd_media_downloaded(
        &mut self,
        chat: ChatId,
        message_id: String,
        outcome: Result<(PathBuf, Option<u32>, Option<u32>, u64), String>,
    ) {
        let (path, width, height, size) = match outcome {
            Ok(data) => data,
            Err(error) => {
                self.emit(Event::Error(error));
                return;
            }
        };
        let Ok(Some(mut row)) = self.archive.message(&chat, &message_id) else {
            return;
        };
        match &mut row.content {
            Content::Image { media, .. } | Content::Video { media, .. } => {
                media.path = Some(path);
                if width.is_some() {
                    media.width = width;
                }
                if height.is_some() {
                    media.height = height;
                }
                if size > 0 {
                    media.size = size;
                }
                let _ = self
                    .archive
                    .set_content(&chat, &message_id, &row.content, row.edited);
                self.emit_message(&chat, &message_id);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Pending;

    #[test]
    fn view_once_media_accepts_photos_and_mp4_only() {
        for ext in ["jpg", "jpeg", "png", "webp", "mp4"] {
            assert!(Pending::is_view_once_media_file(Path::new(&format!(
                "sample.{ext}"
            ))));
        }
        for ext in ["pdf", "gif", "mov", "txt"] {
            assert!(!Pending::is_view_once_media_file(Path::new(&format!(
                "sample.{ext}"
            ))));
        }
    }

    #[test]
    fn hd_copy_child_extracts_parent_and_image_payload() {
        use wa::message_association::AssociationType;
        let mut inner_img = wa::message::ImageMessage::default();
        inner_img.width = Some(4032);
        inner_img.height = Some(3024);
        let mut child_msg = wa::Message::default();
        child_msg.image_message = MessageField::some(inner_img);

        let mut wrapper = wa::message::FutureProofMessage::default();
        wrapper.message = MessageField::some(child_msg);

        let mut assoc = wa::MessageAssociation::default();
        assoc.association_type = Some(AssociationType::HD_IMAGE_DUAL_UPLOAD);
        let mut parent_key = wa::MessageKey::default();
        parent_key.id = Some("PARENT-1".into());
        assoc.parent_message_key = MessageField::some(parent_key);

        let mut ctx = wa::MessageContextInfo::default();
        ctx.message_association = MessageField::some(assoc);

        let mut outer = wa::Message::default();
        outer.associated_child_message = MessageField::some(wrapper);
        outer.message_context_info = MessageField::some(ctx);

        let (parent, raw) = hd_copy_child(&outer).expect("HD child extracted");
        assert_eq!(parent, "PARENT-1");
        let decoded = wa::Message::decode_from_slice(&raw).unwrap();
        assert_eq!(decoded.image_message.as_option().unwrap().width, Some(4032));
    }

    #[test]
    fn scheduled_envelope_is_hidden_until_revealed() {
        let (mut worker, _, _, _) = receipt_tests::worker();
        let inner = wa::Message::text("Surprise later");
        let sealed =
            whatsapp_rust::wacore::scheduled::seal(inner, "rk-test".into(), &mut rand::rng())
                .unwrap();
        let mut info = MessageInfo {
            id: "sched-1".into(),
            timestamp: whatsapp_rust::wacore::time::Timestamp::from_secs(1_700_000_000).unwrap(),
            ..Default::default()
        };
        info.source.chat = "bob@s.whatsapp.net".parse().unwrap();
        info.source.sender = "bob@s.whatsapp.net".parse().unwrap();
        info.source.is_from_me = false;

        worker.ingest(&Arc::new(sealed.message), &info);
        // Envelope must never show up as an "Unsupported: message" bubble.
        assert!(
            worker
                .archive
                .message("bob@s.whatsapp.net", "sched-1")
                .unwrap()
                .is_none()
        );
        assert_eq!(
            worker
                .archive
                .scheduled_for_chat("bob@s.whatsapp.net")
                .unwrap()
                .len(),
            1
        );

        let revealed = whatsapp_rust::wacore::types::events::ScheduledMessageRevealed::builder()
            .reveal_key_id("rk-test".into())
            .reveal_key(sealed.reveal_key)
            .scheduled_at(1_700_000_600)
            .build();
        worker.on_scheduled_revealed(&revealed);
        let msg = worker
            .archive
            .message("bob@s.whatsapp.net", "sched-1")
            .unwrap()
            .expect("revealed message must appear in chat");
        assert!(matches!(msg.content, Content::Text { text, .. } if text == "Surprise later"));
        assert!(
            worker
                .archive
                .scheduled_for_chat("bob@s.whatsapp.net")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn event_message_classifies_to_content_event() {
        let mut ev = wa::message::EventMessage::default();
        ev.name = Some("Lab Demo".into());
        ev.start_time = Some(1_700_003_600);
        let mut msg = wa::Message::default();
        msg.event_message = MessageField::some(ev);
        match classify(&msg) {
            Some(Content::Event {
                name, start_time, ..
            }) => {
                assert_eq!(name, "Lab Demo");
                assert_eq!(start_time, Some(1_700_003_600));
            }
            other => panic!("expected Content::Event, got {other:?}"),
        }
    }
}
