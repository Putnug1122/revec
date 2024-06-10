use warp::reject::Rejection;

mod db;
mod errors;
mod handlers;
mod model;
mod response;
mod similarity;

type WebResult<T> = std::result::Result<T, Rejection>;
fn main() {
    println!("Hello, world!");
}
