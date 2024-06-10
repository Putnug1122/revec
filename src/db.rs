use rayon::prelude::*;
use std::{collections::BinaryHeap, sync::Arc, usize};

use axum::Extension;
use tokio::sync::RwLock;

use crate::{
    model::{CacheDB, Collection, SimilarityResult},
    similarity::{get_cache_attr, get_distance_fn, ScoreIndex},
};

#[allow(clippy::module_name_repetitions)]
pub type DbExtension = Extension<Arc<RwLock<CacheDB>>>;

impl Collection {
    pub fn get_similarity(&self, query: &[f32], k: usize) -> Vec<SimilarityResult> {
        let memo_attr = get_cache_attr(self.distance, query);
        let distance_fn = get_distance_fn(self.distance);

        let scores = self
            .embeddings
            .par_iter()
            .enumerate()
            .map(|(index, embedding)| {
                let score = distance_fn(&embedding.vector, query, memo_attr);
                ScoreIndex { score, index }
            })
            .collect::<Vec<_>>();

        let mut heap = BinaryHeap::new();
        for score_index in scores {
            if heap.len() < k || score_index < *heap.peek().unwrap() {
                heap.push(score_index);

                if heap.len() > k {
                    heap.pop();
                }
            }
        }
        heap.into_sorted_vec()
            .into_iter()
            .map(|ScoreIndex { score, index }| SimilarityResult {
                score,
                embedding: self.embeddings[index].clone(),
            })
            .collect()
    }
}
