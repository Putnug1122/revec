use rayon::{collections, prelude::*};
use std::{
    collections::{BinaryHeap, HashMap},
    sync::Arc,
    usize,
};

use axum::Extension;
use tokio::sync::{mpsc::error, RwLock};

use crate::{
    model::{CacheDB, Collection, Distance, Embedding, Error, SimilarityResult},
    similarity::{get_cache_attr, get_distance_fn, normalize, ScoreIndex},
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

impl CacheDB {
    pub fn new() -> Self {
        Self {
            collections: HashMap::new(),
        }
    }

    pub fn extension(self) -> DbExtension {
        Extension(Arc::new(RwLock::new(self)))
    }

    pub fn create_collection(
        &mut self,
        name: String,
        dimension: usize,
        distance: Distance,
    ) -> Result<Collection, Error> {
        if self.collections.contains_key(&name) {
            return Err(Error::UniqueViolation);
        }

        let collection = Collection {
            dimension,
            distance,
            embeddings: Vec::new(),
        };

        self.collections.insert(name, collection.clone());

        Ok(collection)
    }

    pub fn delete_collection(&mut self, name: &str) -> Result<(), Error> {
        if !self.collections.contains_key(name) {
            return Err(Error::NotFound);
        }

        self.collections.remove(name);

        Ok(())
    }

    pub fn insert_into_collection(
        &mut self,
        collection_name: &str,
        mut embedding: Embedding,
    ) -> Result<(), Error> {
        let collection = self
            .collections
            .get_mut(collection_name)
            .ok_or(Error::NotFound)?;

        if collection.embeddings.iter().any(|e| e.id == embedding.id) {
            return Err(Error::UniqueViolation);
        }

        if embedding.vector.len() != collection.dimension {
            return Err(Error::DimensionMismatch);
        }

        if collection.distance == Distance::Cosine {
            embedding.vector = normalize(&embedding.vector);
        }

        collection.embeddings.push(embedding);

        Ok(())
    }

    pub fn update_collection(
        &mut self,
        collection_name: &str,
        new_embeddings: Vec<Embedding>,
    ) -> Result<(), Error> {
        let collection = self
            .collections
            .get_mut(collection_name)
            .ok_or(Error::NotFound)?;

        for mut embedding in new_embeddings {
            if collection.embeddings.iter().any(|e| e.id == embedding.id) {
                return Err(Error::UniqueViolation);
            }

            if embedding.vector.len() != collection.dimension {
                return Err(Error::DimensionMismatch);
            }

            if collection.distance == Distance::Cosine {
                embedding.vector = normalize(&embedding.vector);
            }

            collection.embeddings.push(embedding);
        }

        Ok(())
    }

    pub fn get_collection(&self, name: &str) -> Option<&Collection> {
        self.collections.get(name)
    }

    pub fn get_embeddings(&self, name: &str) -> Option<Vec<Embedding>> {
        self.collections
            .get(name)
            .map(|collection| collection.embeddings.clone())
    }
}
