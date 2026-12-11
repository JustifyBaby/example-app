use laravel::auth::Authenticate;
use laravel::auth::RedirectIfAuthenticated;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{blog_post, create_blog_api, index_pg, registrations, sessions, update_blog_api, welcome};
use crate::http::middleware::require_admin;

pub fn routes(route: &mut Router) {
    route.get("/", index_pg::show);
    route.get("/welcome", welcome::show);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("registration"));
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(5).bucket("login"));
    });
    route.post("/logout", sessions::destroy).middleware(Authenticate);
    route
        .get("/post", blog_post::show)
        .middleware((Authenticate, require_admin));
    route
        .post("/post-blog", create_blog_api::store)
        .middleware((Authenticate, require_admin));
    route
        .get("/blogs/{blog}/edit", blog_post::edit)
        .middleware((Authenticate, require_admin));
    route
        .put("/blogs/{blog}", update_blog_api::update)
        .middleware((Authenticate, require_admin));

    route.fallback(async || laravel::abort(404));
}
