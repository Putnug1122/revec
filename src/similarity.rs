use crate::model::Distance;

use std::cmp::Ordering;

pub fn get_cache_attr(metric: Distance, vec: &[f32]) -> f32 {
    match metric {
        Distance::DotProduct | Distance::Euclidean => 0.0,
        Distance::Cosine => vec.iter().map(|&x| x.powi(2)).sum::<f32>().sqrt(),
    }
}
