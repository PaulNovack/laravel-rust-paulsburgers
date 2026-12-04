use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::speech;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/transcribe", speech::transcribe);
    route.post("/speak", speech::speak);
}
