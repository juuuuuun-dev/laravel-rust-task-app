use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{auth, tasks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::session::create);
        route.post("/login", auth::session::store);
        route.get("/register", auth::registration::create);
        route.post("/register", auth::registration::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::session::destroy);
        resource!(tasks);
    });

    route.fallback(async || laravel::abort(404));
}
