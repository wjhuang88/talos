#![cfg(feature = "local-storage")]

use std::convert::Infallible;
use talos_core::storage_capability::{VectorSearch, VectorSearchHit};
use talos_exploration::{ExplorationPersistence, ExplorationStore, Source};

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
    let domain: &mut dyn ExplorationPersistence = &mut store;
    domain
        .insert_source_with_chunks(&source, &[])
        .expect("insert");
    let adapter = Index(source.id.clone());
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
