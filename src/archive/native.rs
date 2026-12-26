//! Archive tables for HD dual-upload media, native scheduled messages,
//! group events and RSVPs, and status viewers.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, params};

use super::{Archive, Result};
use crate::model::{EventRsvp, ScheduledMessageEntry, StatusViewer};

pub(super) const NATIVE_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS hd_media (
    chat TEXT NOT NULL,
    parent TEXT NOT NULL,
    sender TEXT NOT NULL,
    raw BLOB NOT NULL,
    PRIMARY KEY (chat, parent, sender)
);
CREATE TRIGGER IF NOT EXISTS delete_hd_media AFTER DELETE ON messages BEGIN
    DELETE FROM hd_media WHERE chat = OLD.chat AND parent = OLD.id;
END;

CREATE TABLE IF NOT EXISTS scheduled_messages (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    reveal_key_id TEXT NOT NULL,
    reveal_key BLOB,
    scheduled_at INTEGER NOT NULL,
    from_me INTEGER NOT NULL,
    sender TEXT NOT NULL,
    raw BLOB,
    body_preview TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    PRIMARY KEY (chat, id)
);
CREATE INDEX IF NOT EXISTS scheduled_by_rkid ON scheduled_messages (reveal_key_id);

CREATE TABLE IF NOT EXISTS events (
    chat TEXT NOT NULL,
    id TEXT NOT NULL,
    creator TEXT NOT NULL,
    secret BLOB,
    name TEXT NOT NULL,
    description TEXT,
    start_time INTEGER,
    end_time INTEGER,
    location_name TEXT,
    join_link TEXT,
    canceled INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (chat, id)
);
CREATE TRIGGER IF NOT EXISTS delete_events AFTER DELETE ON messages BEGIN
    DELETE FROM events WHERE chat = OLD.chat AND id = OLD.id;
END;

CREATE TABLE IF NOT EXISTS event_responses (
    chat TEXT NOT NULL,
    event_id TEXT NOT NULL,
    sender TEXT NOT NULL,
    response TEXT NOT NULL,
    timestamp_ms INTEGER NOT NULL,
    PRIMARY KEY (chat, event_id, sender)
);
CREATE TRIGGER IF NOT EXISTS delete_event_responses AFTER DELETE ON messages BEGIN
    DELETE FROM event_responses WHERE chat = OLD.chat AND event_id = OLD.id;
END;

CREATE TABLE IF NOT EXISTS status_views (
    status_id TEXT NOT NULL,
    viewer TEXT NOT NULL,
    timestamp INTEGER NOT NULL,
    PRIMARY KEY (status_id, viewer)
);
";

pub(super) fn init(connection: &Connection) -> Result<()> {
    connection.execute_batch(NATIVE_SCHEMA)
}

pub(super) fn clear(connection: &Connection) -> Result<()> {
    connection.execute_batch(
        "DELETE FROM hd_media; DELETE FROM scheduled_messages; DELETE FROM event_responses; DELETE FROM events; DELETE FROM status_views;",
    )
}

/// Stored metadata for a conditional-reveal scheduled message envelope.
#[derive(Clone, Debug)]
pub struct StoredScheduled {
    pub entry: ScheduledMessageEntry,
    pub reveal_key: Option<Vec<u8>>,
    pub raw: Option<Vec<u8>>,
}

/// Stored event definition needed to verify and decrypt incoming RSVPs.
#[derive(Clone, Debug)]
pub struct StoredEvent {
    pub creator: String,
    pub secret: Option<Vec<u8>>,
    pub name: String,
    pub description: Option<String>,
    pub start_time: Option<i64>,
    pub end_time: Option<i64>,
    pub location_name: Option<String>,
    pub join_link: Option<String>,
    pub canceled: bool,
}

/// Aggregated RSVP totals for one event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventCounts {
    pub going: usize,
    pub maybe: usize,
    pub not_going: usize,
    pub my_response: Option<EventRsvp>,
}

fn rsvp_to_str(response: EventRsvp) -> &'static str {
    match response {
        EventRsvp::Going => "going",
        EventRsvp::Maybe => "maybe",
        EventRsvp::NotGoing => "not_going",
    }
}

fn rsvp_from_str(value: &str) -> Option<EventRsvp> {
    match value {
        "going" => Some(EventRsvp::Going),
        "maybe" => Some(EventRsvp::Maybe),
        "not_going" => Some(EventRsvp::NotGoing),
        _ => None,
    }
}

impl Archive {
    // ── HD dual-upload media ────────────────────────────────────────────────

    /// Stores the high-definition child protobuf paired with `parent`.
    pub fn put_hd_media(&self, chat: &str, parent: &str, sender: &str, raw: &[u8]) -> Result<()> {
        self.connection.execute(
            "INSERT INTO hd_media (chat, parent, sender, raw)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(chat, parent, sender) DO UPDATE SET raw = excluded.raw",
            params![chat, parent, sender, raw],
        )?;
        Ok(())
    }

    /// Reads the stored HD child protobuf for `parent`, if one arrived.
    pub fn hd_media(&self, chat: &str, parent: &str) -> Result<Option<Vec<u8>>> {
        self.connection
            .query_row(
                "SELECT raw FROM hd_media WHERE chat = ?1 AND parent = ?2 LIMIT 1",
                params![chat, parent],
                |row| row.get(0),
            )
            .optional()
    }

    /// Lists message ids in `chat` that have an HD child copy available.
    pub fn hd_media_ids(&self, chat: &str) -> Result<HashSet<String>> {
        let mut statement = self
            .connection
            .prepare("SELECT DISTINCT parent FROM hd_media WHERE chat = ?1")?;
        let rows = statement.query_map(params![chat], |row| row.get::<_, String>(0))?;
        rows.collect()
    }

    // ── Scheduled messages ──────────────────────────────────────────────────

    /// Inserts or updates a pending scheduled message envelope and/or key.
    #[allow(clippy::too_many_arguments)]
    pub fn put_scheduled(
        &self,
        chat: &str,
        id: &str,
        reveal_key_id: &str,
        reveal_key: Option<&[u8]>,
        scheduled_at: i64,
        from_me: bool,
        sender: &str,
        raw: Option<&[u8]>,
        body_preview: Option<&str>,
        status: &str,
    ) -> Result<()> {
        self.connection.execute(
            "INSERT INTO scheduled_messages
                (chat, id, reveal_key_id, reveal_key, scheduled_at, from_me, sender, raw, body_preview, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(chat, id) DO UPDATE SET
                reveal_key_id = excluded.reveal_key_id,
                reveal_key = COALESCE(excluded.reveal_key, scheduled_messages.reveal_key),
                scheduled_at = CASE WHEN excluded.scheduled_at > 0 THEN excluded.scheduled_at ELSE scheduled_messages.scheduled_at END,
                raw = COALESCE(excluded.raw, scheduled_messages.raw),
                body_preview = COALESCE(excluded.body_preview, scheduled_messages.body_preview),
                status = excluded.status",
            params![
                chat,
                id,
                reveal_key_id,
                reveal_key,
                scheduled_at,
                i64::from(from_me),
                sender,
                raw,
                body_preview,
                status,
            ],
        )?;
        Ok(())
    }

    /// Pending scheduled messages for `chat`, soonest first.
    pub fn scheduled_for_chat(&self, chat: &str) -> Result<Vec<ScheduledMessageEntry>> {
        let mut statement = self.connection.prepare(
            "SELECT chat, id, reveal_key_id, scheduled_at, from_me, sender, body_preview, status
             FROM scheduled_messages
             WHERE chat = ?1 AND status = 'pending'
             ORDER BY scheduled_at ASC, id ASC",
        )?;
        let rows = statement.query_map(params![chat], |row| {
            Ok(ScheduledMessageEntry {
                chat: row.get(0)?,
                id: row.get(1)?,
                reveal_key_id: row.get(2)?,
                scheduled_at: row.get(3)?,
                from_me: row.get::<_, i64>(4)? != 0,
                sender: row.get(5)?,
                body_preview: row.get(6)?,
                status: row.get(7)?,
            })
        })?;
        rows.collect()
    }

    /// Finds any stored scheduled message matching `reveal_key_id`.
    pub fn scheduled_by_rkid(&self, reveal_key_id: &str) -> Result<Vec<StoredScheduled>> {
        let mut statement = self.connection.prepare(
            "SELECT chat, id, reveal_key_id, scheduled_at, from_me, sender, body_preview, status, reveal_key, raw
             FROM scheduled_messages
             WHERE reveal_key_id = ?1",
        )?;
        let rows = statement.query_map(params![reveal_key_id], |row| {
            Ok(StoredScheduled {
                entry: ScheduledMessageEntry {
                    chat: row.get(0)?,
                    id: row.get(1)?,
                    reveal_key_id: row.get(2)?,
                    scheduled_at: row.get(3)?,
                    from_me: row.get::<_, i64>(4)? != 0,
                    sender: row.get(5)?,
                    body_preview: row.get(6)?,
                    status: row.get(7)?,
                },
                reveal_key: row.get(8)?,
                raw: row.get(9)?,
            })
        })?;
        rows.collect()
    }

    /// Stores a reveal key delivered out-of-order for `reveal_key_id`.
    pub fn set_scheduled_key(
        &self,
        reveal_key_id: &str,
        reveal_key: &[u8],
        scheduled_at: Option<i64>,
    ) -> Result<usize> {
        if let Some(at) = scheduled_at {
            self.connection.execute(
                "UPDATE scheduled_messages
                 SET reveal_key = ?2,
                     scheduled_at = CASE WHEN ?3 > 0 THEN ?3 ELSE scheduled_at END
                 WHERE reveal_key_id = ?1",
                params![reveal_key_id, reveal_key, at],
            )
        } else {
            self.connection.execute(
                "UPDATE scheduled_messages SET reveal_key = ?2 WHERE reveal_key_id = ?1",
                params![reveal_key_id, reveal_key],
            )
        }
    }

    /// Removes a scheduled message envelope (after reveal or cancellation).
    pub fn delete_scheduled(&self, chat: &str, id: &str) -> Result<()> {
        self.connection.execute(
            "DELETE FROM scheduled_messages WHERE chat = ?1 AND id = ?2",
            params![chat, id],
        )?;
        Ok(())
    }

    // ── Events & RSVPs ──────────────────────────────────────────────────────

    /// Saves or refreshes an event definition and its RSVP decryption secret.
    #[allow(clippy::too_many_arguments)]
    pub fn put_event(
        &self,
        chat: &str,
        id: &str,
        creator: &str,
        secret: Option<&[u8]>,
        name: &str,
        description: Option<&str>,
        start_time: Option<i64>,
        end_time: Option<i64>,
        location_name: Option<&str>,
        join_link: Option<&str>,
        canceled: bool,
    ) -> Result<()> {
        self.connection.execute(
            "INSERT INTO events
                (chat, id, creator, secret, name, description, start_time, end_time, location_name, join_link, canceled)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(chat, id) DO UPDATE SET
                creator = excluded.creator,
                secret = COALESCE(excluded.secret, events.secret),
                name = excluded.name,
                description = excluded.description,
                start_time = excluded.start_time,
                end_time = excluded.end_time,
                location_name = excluded.location_name,
                join_link = excluded.join_link,
                canceled = excluded.canceled",
            params![
                chat,
                id,
                creator,
                secret,
                name,
                description,
                start_time,
                end_time,
                location_name,
                join_link,
                i64::from(canceled),
            ],
        )?;
        Ok(())
    }

    /// Reads an event definition and its secret, if archived.
    pub fn event(&self, chat: &str, id: &str) -> Result<Option<StoredEvent>> {
        self.connection
            .query_row(
                "SELECT creator, secret, name, description, start_time, end_time, location_name, join_link, canceled
                 FROM events WHERE chat = ?1 AND id = ?2",
                params![chat, id],
                |row| {
                    Ok(StoredEvent {
                        creator: row.get(0)?,
                        secret: row.get(1)?,
                        name: row.get(2)?,
                        description: row.get(3)?,
                        start_time: row.get(4)?,
                        end_time: row.get(5)?,
                        location_name: row.get(6)?,
                        join_link: row.get(7)?,
                        canceled: row.get::<_, i64>(8)? != 0,
                    })
                },
            )
            .optional()
    }

    /// Records a newer RSVP from `sender` for an event.
    pub fn put_event_response(
        &self,
        chat: &str,
        event_id: &str,
        sender: &str,
        response: EventRsvp,
        timestamp_ms: i64,
    ) -> Result<bool> {
        let changed = self.connection.execute(
            "INSERT INTO event_responses (chat, event_id, sender, response, timestamp_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(chat, event_id, sender) DO UPDATE SET
                response = excluded.response,
                timestamp_ms = excluded.timestamp_ms
             WHERE excluded.timestamp_ms >= event_responses.timestamp_ms",
            params![chat, event_id, sender, rsvp_to_str(response), timestamp_ms],
        )?;
        Ok(changed > 0)
    }

    /// Computes RSVP counts and the local user's own choice for an event.
    pub fn event_counts(&self, chat: &str, event_id: &str, me: &str) -> Result<EventCounts> {
        let mut statement = self.connection.prepare(
            "SELECT sender, response FROM event_responses WHERE chat = ?1 AND event_id = ?2",
        )?;
        let rows = statement.query_map(params![chat, event_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut counts = EventCounts::default();
        for row in rows {
            let (sender, raw) = row?;
            let Some(choice) = rsvp_from_str(&raw) else {
                continue;
            };
            match choice {
                EventRsvp::Going => counts.going += 1,
                EventRsvp::Maybe => counts.maybe += 1,
                EventRsvp::NotGoing => counts.not_going += 1,
            }
            if !me.is_empty() && sender == me {
                counts.my_response = Some(choice);
            }
        }
        Ok(counts)
    }

    // ── Status viewers ──────────────────────────────────────────────────────

    /// Records that `viewer` opened one of our statuses.
    pub fn record_status_view(&self, status_id: &str, viewer: &str, timestamp: i64) -> Result<()> {
        self.connection.execute(
            "INSERT INTO status_views (status_id, viewer, timestamp)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(status_id, viewer) DO UPDATE SET
                timestamp = MIN(status_views.timestamp, excluded.timestamp)",
            params![status_id, viewer, timestamp],
        )?;
        Ok(())
    }

    /// Lists viewers of `status_id`, most recent first.
    pub fn status_viewers(&self, status_id: &str) -> Result<Vec<StatusViewer>> {
        let mut statement = self.connection.prepare(
            "SELECT status_views.viewer, COALESCE(contacts.full_name, contacts.push_name), status_views.timestamp
             FROM status_views
             LEFT JOIN contacts ON contacts.id = status_views.viewer
             WHERE status_views.status_id = ?1
             ORDER BY status_views.timestamp DESC",
        )?;
        let rows = statement.query_map(params![status_id], |row| {
            Ok(StatusViewer {
                viewer: row.get(0)?,
                name: row.get(1)?,
                timestamp: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    /// Returns viewer counts keyed by status id for every live status.
    pub fn status_viewer_counts(&self) -> Result<HashMap<String, usize>> {
        let mut statement = self
            .connection
            .prepare("SELECT status_id, COUNT(*) FROM status_views GROUP BY status_id")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as usize))
        })?;
        rows.collect()
    }

    /// Removes viewer rows belonging to expired or deleted statuses.
    pub fn prune_status_views(&self) -> Result<()> {
        self.connection.execute(
            "DELETE FROM status_views WHERE status_id NOT IN (SELECT id FROM statuses)",
            [],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Content, Delivery, Message, StatusUpdate};

    fn sample_message(chat: &str, id: &str) -> Message {
        Message {
            id: id.into(),
            chat: chat.into(),
            sender: "alice@s.whatsapp.net".into(),
            sender_name: Some("Alice".into()),
            from_me: false,
            timestamp: 1_700_000_000,
            content: Content::text("hello"),
            status: Delivery::None,
            delivered_at: None,
            read_at: None,
            quoted: None,
            reactions: Vec::new(),
            history_order: None,
            edited: false,
            mentions: Vec::new(),
            forwarded: false,
            thumbnail: None,
        }
    }

    #[test]
    fn hd_media_round_trips_and_clears_with_parent() {
        let archive = Archive::in_memory().unwrap();
        archive.ensure_chat("c@s.whatsapp.net", "Chat").unwrap();
        archive
            .insert_message(&sample_message("c@s.whatsapp.net", "m1"), None)
            .unwrap();
        archive
            .put_hd_media("c@s.whatsapp.net", "m1", "alice@s.whatsapp.net", b"hd-raw")
            .unwrap();
        assert_eq!(
            archive
                .hd_media("c@s.whatsapp.net", "m1")
                .unwrap()
                .as_deref(),
            Some(b"hd-raw".as_slice())
        );
        assert!(
            archive
                .hd_media_ids("c@s.whatsapp.net")
                .unwrap()
                .contains("m1")
        );
        archive.clear().unwrap();
        assert!(
            archive
                .hd_media("c@s.whatsapp.net", "m1")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn scheduled_round_trips_and_updates_key() {
        let archive = Archive::in_memory().unwrap();
        archive
            .put_scheduled(
                "c@s.whatsapp.net",
                "s1",
                "rk-1",
                None,
                1_700_001_000,
                true,
                "me@s.whatsapp.net",
                Some(b"env"),
                Some("Later note"),
                "pending",
            )
            .unwrap();
        let list = archive.scheduled_for_chat("c@s.whatsapp.net").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].body_preview.as_deref(), Some("Later note"));
        assert_eq!(
            archive
                .set_scheduled_key("rk-1", &[7u8; 32], Some(1_700_002_000))
                .unwrap(),
            1
        );
        let found = archive.scheduled_by_rkid("rk-1").unwrap();
        assert_eq!(found[0].reveal_key.as_deref(), Some([7u8; 32].as_slice()));
        assert_eq!(found[0].entry.scheduled_at, 1_700_002_000);
        archive.delete_scheduled("c@s.whatsapp.net", "s1").unwrap();
        assert!(
            archive
                .scheduled_for_chat("c@s.whatsapp.net")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn event_rsvp_counts_track_latest_choice_per_sender() {
        let archive = Archive::in_memory().unwrap();
        archive.ensure_chat("g@g.us", "Group").unwrap();
        archive
            .insert_message(&sample_message("g@g.us", "ev1"), None)
            .unwrap();
        archive
            .put_event(
                "g@g.us",
                "ev1",
                "alice@s.whatsapp.net",
                Some(&[1u8; 32]),
                "Standup",
                None,
                Some(1_700_000_000),
                None,
                Some("Room G1.1"),
                None,
                false,
            )
            .unwrap();
        assert!(
            archive
                .put_event_response("g@g.us", "ev1", "me@s.whatsapp.net", EventRsvp::Going, 100)
                .unwrap()
        );
        assert!(
            archive
                .put_event_response("g@g.us", "ev1", "me@s.whatsapp.net", EventRsvp::Maybe, 200)
                .unwrap()
        );
        // Older response must not overwrite newer choice.
        assert!(
            !archive
                .put_event_response(
                    "g@g.us",
                    "ev1",
                    "me@s.whatsapp.net",
                    EventRsvp::NotGoing,
                    150
                )
                .unwrap()
        );
        let counts = archive
            .event_counts("g@g.us", "ev1", "me@s.whatsapp.net")
            .unwrap();
        assert_eq!(counts.going, 0);
        assert_eq!(counts.maybe, 1);
        assert_eq!(counts.not_going, 0);
        assert_eq!(counts.my_response, Some(EventRsvp::Maybe));
    }

    #[test]
    fn status_views_record_count_and_prune() {
        let archive = Archive::in_memory().unwrap();
        archive
            .put_status(&StatusUpdate {
                id: "st1".into(),
                sender: "me@s.whatsapp.net".into(),
                sender_name: None,
                timestamp: 100,
                from_me: true,
                content: Content::text("hi"),
                background: None,
                viewed: true,
                download_failed: false,
            })
            .unwrap();
        archive
            .record_status_view("st1", "bob@s.whatsapp.net", 120)
            .unwrap();
        archive
            .record_status_view("st1", "bob@s.whatsapp.net", 150)
            .unwrap();
        assert_eq!(archive.status_viewer_counts().unwrap().get("st1"), Some(&1));
        let viewers = archive.status_viewers("st1").unwrap();
        assert_eq!(viewers.len(), 1);
        assert_eq!(viewers[0].timestamp, 120);
        archive.prune_statuses(200).unwrap();
        assert!(archive.status_viewers("st1").unwrap().is_empty());
    }
}
