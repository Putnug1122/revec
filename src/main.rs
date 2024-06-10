use std::sync::{Arc, Mutex};

use handlers::{
    batch_insert_embeddings_hanlder, create_collection_handler, delete_collection_handler,
    get_collection_handler, get_embeddings_handler, get_similarity_handler, health_checker_handler,
    insert_embeddings_handler,
};
use model::{
    BatchInsertEmbeddingStruct, CacheDB, CollectionHandlerStruct, CreateCollectionStruct,
    GetSimilarityStruct, InsertEmbeddingStruct,
};
use warp::{reject::Rejection, Filter};

mod db;
mod errors;
mod handlers;
mod model;
mod response;
mod similarity;

type WebResult<T> = std::result::Result<T, Rejection>;

#[tokio::main]
async fn main() {
    let db = Arc::new(Mutex::new(CacheDB::new()));

    let health_checker_route = warp::path!("healthchecker")
        .and(warp::get())
        .and_then(health_checker_handler);

    let with_db = warp::any().map(move || db.clone());

    let create_collection_route = warp::path!("create_collection")
        .and(warp::post())
        .and(warp::body::json::<CreateCollectionStruct>())
        .and(with_db.clone())
        .and_then(create_collection_handler);

    let insert_embeddings_route = warp::path!("insert_embeddings")
        .and(warp::put())
        .and(warp::body::json::<InsertEmbeddingStruct>())
        .and(with_db.clone())
        .and_then(insert_embeddings_handler);

    let get_collection_route = warp::path!("get_collection")
        .and(warp::get())
        .and(warp::body::json::<CollectionHandlerStruct>())
        .and(with_db.clone())
        .and_then(get_collection_handler);

    let delete_collection_route = warp::path!("delete_collection")
        .and(warp::delete())
        .and(warp::body::json::<CollectionHandlerStruct>())
        .and(with_db.clone())
        .and_then(delete_collection_handler);

    let batch_insert_route = warp::path!("batch_insert")
        .and(warp::put())
        .and(warp::body::json::<BatchInsertEmbeddingStruct>())
        .and(with_db.clone())
        .and_then(batch_insert_embeddings_hanlder);

    let get_similarity_route = warp::path!("get_similarity")
        .and(warp::get())
        .and(warp::body::json::<GetSimilarityStruct>())
        .and(with_db.clone())
        .and_then(get_similarity_handler);

    let get_embeddings_route = warp::path!("get_embeddings")
        .and(warp::get())
        .and(warp::body::json::<CollectionHandlerStruct>())
        .and(with_db.clone())
        .and_then(get_embeddings_handler);

    let routes = health_checker_route
        .or(create_collection_route)
        .or(insert_embeddings_route)
        .or(get_collection_route)
        .or(delete_collection_route)
        .or(batch_insert_route)
        .or(get_similarity_route)
        .or(get_embeddings_route);

    println!("🚀 Server started successfully");
    warp::serve(routes).run(([0, 0, 0, 0], 8000)).await;
}
