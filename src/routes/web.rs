use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::tasks;

use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    resource!(tasks);

    route.fallback(async || laravel::abort(404));
}
