use actix_web::{web, App, HttpServer, HttpResponse, Responder, post, get};
use serde::Serialize;
use uuid::Uuid;
use std::synx::Mutex;
use std::collections::HashMap;

// shared state for job statuses and results
type JobMap = Mutex<HashMap<Uuid, JobResult>>;




fn main() {
    println!("Hello, world!");
}
