use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{auth, settings, tasks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::session::create);
        route.post("/login", auth::session::store);
        route.get("/register", auth::registration::create);
        route.post("/register", auth::registration::store);
        route.get("/two-factor-challenge", auth::two_factor_challenge::create);
        route.post("/two-factor-challenge", auth::two_factor_challenge::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::session::destroy);
        resource!(tasks);

        route.get("/settings/two-factor", settings::two_factor::show);
        route.post("/settings/two-factor", settings::two_factor::store);
        route.delete("/settings/two-factor", settings::two_factor::destroy);
        route.post(
            "/settings/two-factor/confirmation",
            settings::two_factor_confirmation::store,
        );
        route.post(
            "/settings/two-factor/recovery-codes",
            settings::two_factor_recovery_codes::store,
        );
        route.delete(
            "/settings/trusted-devices/{trusted_device}",
            settings::trusted_devices::destroy,
        );
    });

    route.fallback(async || laravel::abort(404));
}
