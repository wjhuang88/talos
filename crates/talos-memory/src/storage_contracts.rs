//! Domain-owned semantic/procedural memory persistence contract (STORE-002 C).
//!
//! This trait describes the current MemoryStore operations. FTS5, evidence,
//! graph edges, add-only conflict preservation and ranking remain owned by
//! MemoryStore, not by a generic SQL or vector-search provider.

use crate::{
    AssociationResult, EvidenceLink, GraphEdge, GraphNode, MemoryItem, MemoryStore,
    MemoryStoreError, RetentionCandidate, RetentionPolicy, RetrievalResult,
};

/// Domain operations for persisted memories and their provenance.
///
/// A metadata-only storage capability descriptor is not an operational
/// implementation of this trait. The existing SQLite-backed store is the
/// only binding here; no default or caller is changed by this declaration.
pub trait MemoryPersistence {
    /// Preserve add-only semantics: false means an exact duplicate was ignored.
    fn insert(&mut self, item: MemoryItem) -> Result<bool, MemoryStoreError>;

    /// Attach source provenance to an existing memory item.
    fn insert_evidence(&self, link: EvidenceLink) -> Result<(), MemoryStoreError>;

    /// Return existing bounded, scored lexical retrieval results.
    fn retrieve(&self, query: &str, limit: usize)
    -> Result<Vec<RetrievalResult>, MemoryStoreError>;

    /// Look up one memory by its stable domain identifier.
    fn get(&self, id: &str) -> Result<Option<MemoryItem>, MemoryStoreError>;

    /// Count authoritative memory records.
    fn count(&self) -> Result<usize, MemoryStoreError>;

    /// Upsert a domain graph node without treating it as a vector index.
    fn graph_upsert_node(&self, node: &GraphNode) -> Result<(), MemoryStoreError>;

    /// Upsert a domain graph edge preserving its evidence semantics.
    fn graph_upsert_edge(&self, edge: &GraphEdge) -> Result<(), MemoryStoreError>;

    /// Recall associated records within existing graph traversal bounds.
    fn graph_recall(
        &self,
        seed_ids: &[&str],
        max_hops: usize,
        min_edge_weight: f64,
        fanout: usize,
    ) -> Result<Vec<AssociationResult>, MemoryStoreError>;

    /// Select records eligible under the existing retention policy.
    fn retention_candidates(
        &self,
        policy: &RetentionPolicy,
    ) -> Result<Vec<RetentionCandidate>, MemoryStoreError>;
}

impl MemoryPersistence for MemoryStore {
    fn insert(&mut self, item: MemoryItem) -> Result<bool, MemoryStoreError> {
        MemoryStore::insert(self, item)
    }

    fn insert_evidence(&self, link: EvidenceLink) -> Result<(), MemoryStoreError> {
        MemoryStore::insert_evidence(self, link)
    }

    fn retrieve(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<RetrievalResult>, MemoryStoreError> {
        MemoryStore::retrieve(self, query, limit)
    }

    fn get(&self, id: &str) -> Result<Option<MemoryItem>, MemoryStoreError> {
        MemoryStore::get(self, id)
    }

    fn count(&self) -> Result<usize, MemoryStoreError> {
        MemoryStore::count(self)
    }

    fn graph_upsert_node(&self, node: &GraphNode) -> Result<(), MemoryStoreError> {
        MemoryStore::graph_upsert_node(self, node)
    }

    fn graph_upsert_edge(&self, edge: &GraphEdge) -> Result<(), MemoryStoreError> {
        MemoryStore::graph_upsert_edge(self, edge)
    }

    fn graph_recall(
        &self,
        seed_ids: &[&str],
        max_hops: usize,
        min_edge_weight: f64,
        fanout: usize,
    ) -> Result<Vec<AssociationResult>, MemoryStoreError> {
        MemoryStore::graph_recall(self, seed_ids, max_hops, min_edge_weight, fanout)
    }

    fn retention_candidates(
        &self,
        policy: &RetentionPolicy,
    ) -> Result<Vec<RetentionCandidate>, MemoryStoreError> {
        MemoryStore::retention_candidates(self, policy)
    }
}

impl talos_core::storage_capability::LexicalSearch for MemoryStore {
    type Hit = RetrievalResult;
    type Error = MemoryStoreError;

    fn search_text(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<RetrievalResult>, MemoryStoreError> {
        self.retrieve(query, limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexical_search_preserves_access_bookkeeping() {
        use talos_core::storage_capability::LexicalSearch;

        let dir = tempfile::tempdir().expect("directory");
        let path = dir.path().join("memory.db");
        let mut store = MemoryStore::open(&path).expect("memory store");
        let now = chrono::Utc::now();
        store
            .insert(MemoryItem {
                id: "access-test".into(),
                kind: crate::MemoryKind::Semantic,
                key: "bookkeeping".into(),
                content: "bookkeeping sentinel".into(),
                confidence: 0.9,
                created_at: now,
                last_reinforced: now,
                last_accessed: None,
                contradiction_ref: None,
            })
            .expect("insert");
        let hits = LexicalSearch::search_text(&store, "sentinel", 1).expect("search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].item.id, "access-test");
        drop(store);
        let store = MemoryStore::open(&path).expect("reopen");
        assert!(
            store
                .get("access-test")
                .expect("get")
                .expect("item")
                .last_accessed
                .is_some()
        );
    }

    #[test]
    fn existing_in_memory_store_implements_persistence_contract() {
        let store = MemoryStore::open_memory().expect("memory store");
        let contract: &dyn MemoryPersistence = &store;
        assert_eq!(contract.count().expect("count"), 0);
        assert!(contract.get("absent").expect("lookup").is_none());
    }

    #[test]
    fn local_sqlite_trait_delegates_add_only_provenance_fts_and_graph() {
        let mut store = MemoryStore::open_memory().expect("memory store");
        let contract: &mut dyn MemoryPersistence = &mut store;
        let now = chrono::Utc::now();
        let item = MemoryItem {
            id: "d-memory-1".into(),
            kind: crate::MemoryKind::Semantic,
            key: "delegation".into(),
            content: "Delegation preserves provenance and evidence".into(),
            confidence: 0.9,
            created_at: now,
            last_reinforced: now,
            last_accessed: None,
            contradiction_ref: None,
        };
        let mut duplicate = item.clone();
        duplicate.id = "d-memory-2".into();
        assert!(contract.insert(item).expect("insert"));
        assert!(!contract.insert(duplicate).expect("dedup"));
        assert_eq!(contract.count().expect("count"), 1);
        assert!(contract.get("d-memory-2").expect("dedup lookup").is_none());
        contract
            .insert_evidence(EvidenceLink {
                id: "d-evidence".into(),
                memory_id: "d-memory-1".into(),
                source_type: "session".into(),
                source_ref: "d-session".into(),
                created_at: now,
            })
            .expect("evidence");
        let results = contract.retrieve("delegation provenance", 2).expect("fts");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].item.id, "d-memory-1");
        assert_eq!(results[0].evidence[0].source_ref, "d-session");

        for id in ["d-node-a", "d-node-b"] {
            contract
                .graph_upsert_node(&GraphNode {
                    id: id.into(),
                    kind: "entity".into(),
                    label: id.into(),
                    impression_strength: 1.0,
                    weight: 1.0,
                    created_at: now,
                    last_accessed_at: now,
                    access_count: 0,
                })
                .expect("graph node");
        }
        contract
            .graph_upsert_edge(&GraphEdge {
                source_id: "d-node-a".into(),
                target_id: "d-node-b".into(),
                relation_type: "related".into(),
                weight: 0.9,
                created_at: now,
                last_reinforced_at: now,
            })
            .expect("graph edge");
        let related = contract
            .graph_recall(&["d-node-a"], 2, 0.1, 10)
            .expect("graph recall");
        assert_eq!(related.len(), 1);
        assert_eq!(related[0].node.id, "d-node-b");
    }
}
