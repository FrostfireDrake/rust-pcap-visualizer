use actix_web::{web, App, HttpServer, HttpResponse, Responder, post, get};
use serde::Serialize;
use uuid::Uuid;
use std::sync::Mutex;
use std::collections::HashMap;

// shared state for job statuses and results
type JobMap = Mutex<HashMap<Uuid, JobResult>>;

#[derive(Serialize, Clone)]
struct Node { 
    id: String, 
    node_type: String 
}

#[derive(Serialize, Clone)]
struct Edge { 
    from: String, 
    to: String, 
    protocol: String, 
    bytes: u64, 
    packets: u64 
}

#[derive(Clone)]
struct JobResult { 
    nodes: Vec<Node>, 
    edges: Vec<Edge>, 
    completed: bool
}

struct AppState { 
    jobs: JobMap 
}

#[get("/")]
async fn health() -> impl Responder { HttpResponse::Ok().body("OK") }

#[post("/upload-pcap")]
async fn upload_pcap(
    data: web::Data<AppState>, 
    mut payload: web::Payload) 
    -> impl Responder {
    // TODO: Save incoming file to temp and spawn PCAP parsing task
    let job_id = Uuid::new_v4();
    let initial = JobResult { nodes: Vec::new(), edges: Vec::new(), completed: false };
    data.jobs.lock().unwrap().insert(job_id, initial);

    // TODO: save payload to file and spawn task to parse it

    HttpResponse::Accepted().json(serde_json::json!({ "job_id": job_id }))
}

#[get("/network-json/{job_id}")]
async fn get_network_json(data: web::Data<AppState>, path: web::Path<Uuid>) -> impl Responder {
    let job_id = path.into_inner();
    let jobs = data.jobs.lock().unwrap();
    if let Some(job) = jobs.get(&job_id) {
        if job.completed {
            HttpResponse::Ok().json(serde_json::json!({ "nodes": job.nodes, "edges": job.edges }))
        } else {
            HttpResponse::Accepted().body("Processing")
        }
    } else {
        HttpResponse::NotFound().body("Job ID not found")
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let state = web::Data::new(AppState { jobs: Mutex::new(HashMap::new()) });
    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .service(health)
            .service(upload_pcap)
            .service(get_network_json)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
