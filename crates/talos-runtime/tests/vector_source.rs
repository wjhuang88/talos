#![cfg(feature = "local-storage")]

use std::convert::Infallible;
use talos_core::storage_capability::{LexicalSearch, VectorSearch, VectorSearchHit};
use talos_exploration::{Claim, ExplorationPersistence, ExplorationStore, Source, SourceChunk};

struct Index(String);

impl VectorSearch for Index {
    type Error = Infallible;

    fn nearest(
        &self,
        embedding: &[f32],
        limit: usize,
    ) -> Result<Vec<VectorSearchHit>, Self::Error> {
        assert_eq!(embedding, &[1.0]);
        Ok(std::iter::once(VectorSearchHit {
            record_id: self.0.clone(),
            similarity: 1.0,
        })
        .take(limit)
        .collect())
    }
}

#[test]
fn external_index_hit_resolves_authoritative_source() {
    let mut store = ExplorationStore::open_memory().expect("open");
    let source = Source {
        id: "source-1".into(),
        run_id: None,
        url: Some("https://example.org/source".into()),
        title: "Source".into(),
        authors: None,
        publication_date: None,
        fetched_at: "2026-01-01T00:00:00Z".parse().expect("fixture timestamp"),
        license_notes: None,
        content_hash: "original-hash".into(),
    };
    let chunk = SourceChunk {
        id: "chunk-1".into(),
        source_id: source.id.clone(),
        chunk_ordinal: 0,
        text: "durable citation".into(),
        token_estimate: None,
    };
    // Exercise the same domain transaction boundary a server adapter must honor.
    let repo: &mut dyn ExplorationPersistence = &mut store;
    let duplicate_chunks = [chunk.clone(), chunk.clone()];
    assert!(
        repo.insert_source_with_chunks(&source, &duplicate_chunks)
            .is_err()
    );
    assert!(
        repo.get_source(&source.id)
            .expect("rolled back lookup")
            .is_none()
    );
    assert!(
        repo.search_chunks("citation", 1)
            .expect("rolled back index")
            .is_empty()
    );
    repo.insert_source_with_chunks(&source, std::slice::from_ref(&chunk))
        .expect("insert");
    let lexical = store.search_text("citation", 1).expect("lexical query");
    let [matched] = lexical.as_slice() else {
        panic!("expected one chunk")
    };
    assert_eq!(matched.chunk_id, chunk.id);
    assert_eq!(matched.source_id, source.id);
    let domain: &dyn ExplorationPersistence = &store;
    domain
        .insert_claim(&Claim {
            id: "claim-1".into(),
            run_id: None,
            source_chunk_id: Some(matched.chunk_id.clone()),
            normalized_text: "durable citation".into(),
            confidence: 1.0,
            status: "active".into(),
            freshness: "current".into(),
            created_at: source.fetched_at,
        })
        .expect("claim cites persisted chunk");
    let adapter = Index(matched.source_id.clone());
    let index: &dyn VectorSearch<Error = Infallible> = &adapter;
    let hits = index.nearest(&[1.0], 1).expect("query");
    let [hit] = hits.as_slice() else {
        panic!("expected one candidate")
    };
    let recovered = domain
        .get_source(&hit.record_id)
        .expect("lookup")
        .expect("source");
    assert_eq!(recovered.url, source.url);
    assert_eq!(recovered.content_hash, source.content_hash);
}
