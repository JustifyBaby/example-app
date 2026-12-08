use laravel::prelude::*;

use crate::http::handlers::{blog_post, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/post", blog_post::show);

    route.fallback(async || laravel::abort(404));
}
