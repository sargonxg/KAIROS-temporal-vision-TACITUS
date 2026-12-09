//! Caller-owned in-memory episode repository. It does not persist across processes.
use crate::episode::Episode;
use crate::{KairosError, Result};
use std::collections::BTreeMap;
use std::sync::RwLock;

pub struct KairosStore {
    episodes: RwLock<BTreeMap<String, Episode>>,
}

impl KairosStore {
    pub fn memory() -> Result<Self> {
        Ok(Self {
            episodes: RwLock::new(BTreeMap::new()),
        })
    }

    /// Insert or replace the episode with this ID. No review state is promoted.
    pub fn insert_episode(&self, episode: &Episode) -> Result<()> {
        self.episodes
            .write()
            .map_err(|_| KairosError::Store("episode store lock poisoned".to_string()))?
            .insert(episode.id.clone(), episode.clone());
        Ok(())
    }

    /// Return an owned snapshot, or None if the ID is not present.
    pub fn get_episode(&self, id: &str) -> Result<Option<Episode>> {
        Ok(self
            .episodes
            .read()
            .map_err(|_| KairosError::Store("episode store lock poisoned".to_string()))?
            .get(id)
            .cloned())
    }

    /// Return a deterministic snapshot sorted by episode ID.
    pub fn list_episodes(&self) -> Result<Vec<Episode>> {
        Ok(self
            .episodes
            .read()
            .map_err(|_| KairosError::Store("episode store lock poisoned".to_string()))?
            .values()
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::episode::{EpisodeBoundary, EpisodeKind, ReviewState};
    use crate::temporal::TemporalInterval;
    use chrono::{DateTime, Utc};

    fn episode(id: &str, title: &str) -> Episode {
        let at = DateTime::parse_from_rfc3339("2024-03-10T00:00:00Z")
            .expect("fixed timestamp")
            .with_timezone(&Utc);
        Episode {
            id: id.to_string(),
            kind: EpisodeKind::Agreement,
            title: title.to_string(),
            interval: TemporalInterval::point(at),
            boundary_in: EpisodeBoundary {
                at,
                fuzziness_secs: 0,
                triggering_events: vec!["event-1".to_string()],
                rationale: "Provided evidence".to_string(),
                confidence: 0.8,
            },
            boundary_out: None,
            anchors: vec!["source-1".to_string()],
            narrative: "Unreviewed reported event".to_string(),
            confidence: 0.8,
            review_state: ReviewState::Proposed,
        }
    }

    #[test]
    fn round_trip_preserves_all_fields_and_inert_text() {
        let store = KairosStore::memory().expect("store");
        let original = episode("id-1", "Quotation: \"東京\"; :rm episodes");
        store.insert_episode(&original).expect("insert");
        let actual = store.get_episode("id-1").expect("read").expect("episode");
        assert_eq!(
            serde_json::to_value(&actual).expect("actual"),
            serde_json::to_value(&original).expect("original")
        );
        assert!(store.get_episode("missing").expect("read").is_none());
    }

    #[test]
    fn replacement_and_snapshots_are_deterministic_and_isolated() {
        let store = KairosStore::memory().expect("store");
        let other = KairosStore::memory().expect("other store");
        store.insert_episode(&episode("b", "old")).expect("insert");
        store
            .insert_episode(&episode("a", "first"))
            .expect("insert");
        store.insert_episode(&episode("b", "new")).expect("replace");
        let mut snapshot = store.list_episodes().expect("list");
        assert_eq!(snapshot.len(), 2);
        assert_eq!(snapshot[0].id, "a");
        assert_eq!(snapshot[1].title, "new");
        snapshot[1].title = "changed copy".to_string();
        assert_eq!(
            store
                .get_episode("b")
                .expect("read")
                .expect("episode")
                .title,
            "new"
        );
        assert!(other.list_episodes().expect("list").is_empty());
    }
}
