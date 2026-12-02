mod data;
mod routes;
mod templates;

use axum::{Router, response::Redirect, routing::get};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

fn build_app() -> Router {
    Router::new()
        .route("/", get(routes::home))
        .route("/projects/{slug}", get(routes::project_detail))
        .route("/tech-stack", get(routes::tech_stack))
        .route("/index.html", get(|| async { Redirect::permanent("/") }))
        .route(
            "/han12.html",
            get(|| async { Redirect::permanent("/projects/han12") }),
        )
        .route(
            "/omada.html",
            get(|| async { Redirect::permanent("/projects/omada") }),
        )
        .route(
            "/tech-stack.html",
            get(|| async { Redirect::permanent("/tech-stack") }),
        )
        .nest_service("/static", ServeDir::new("static"))
}

#[tokio::main]
async fn main() {
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{host}:{port}");

    let listener = TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|err| panic!("failed to bind {addr}: {err}"));

    println!("Listening on http://{addr}");
    axum::serve(listener, build_app())
        .await
        .expect("server exited with error");
}

#[cfg(test)]
mod tests {
    use askama::Template;

    use crate::{
        data::{
            CERTIFICATIONS, DETAIL_NAV, EDUCATION, EXPERIENCES, HOME_NAV, PROJECTS, STATS,
            TECH_CATEGORIES, TECH_MARQUEE_ROWS, TECH_STACK_NAV, find_project_detail,
        },
        templates::{IndexTemplate, ProjectDetailTemplate, TechStackTemplate},
    };

    #[test]
    fn renders_home_template_with_all_sections() {
        let html = IndexTemplate {
            nav: &HOME_NAV,
            stats: STATS,
            experiences: EXPERIENCES,
            projects: PROJECTS,
            tech_marquee_rows: TECH_MARQUEE_ROWS,
            certifications: CERTIFICATIONS,
            education: &EDUCATION,
        }
        .render()
        .expect("index template should render");

        assert!(html.contains("Eugene Gonzales"));
        assert!(html.contains("/static/styles.css?v=17"));
        assert!(html.contains("/static/script.js?v=6"));
        assert!(html.contains("/projects/han12"));
        assert!(html.contains("/projects/omada"));
        assert!(html.contains("/tech-stack"));
        assert!(html.contains("Computer Systems Servicing"));
    }

    #[test]
    fn renders_known_project_details_and_rejects_unknown_slug() {
        for (slug, expected_title, expected_slides) in [
            ("han12", "Han12 Study Hub", "1 of 6"),
            ("omada", "Omada Network Setup", "1 of 4"),
        ] {
            let project = find_project_detail(slug).expect("known slug must exist");
            let html = ProjectDetailTemplate {
                nav: &DETAIL_NAV,
                project,
            }
            .render()
            .expect("project detail template should render");

            assert!(html.contains(expected_title));
            assert!(html.contains(expected_slides));
            assert!(html.contains("/static/script.js?v=6"));
        }

        assert!(find_project_detail("unknown").is_none());
    }

    #[test]
    fn renders_tech_stack_template_without_script_tag() {
        let html = TechStackTemplate {
            nav: &TECH_STACK_NAV,
            categories: TECH_CATEGORIES,
        }
        .render()
        .expect("tech stack template should render");

        assert!(html.contains("Full Tech Stack"));
        assert!(
            html.contains("Frontend &#38; Web"),
            "unexpected HTML: {html}"
        );
        assert!(html.contains("IT Support &#38; Networking"));
        assert!(!html.contains("/static/script.js"));
    }

    async fn get_response(path: &str) -> axum::response::Response {
        use axum::{body::Body, http::Request};
        use tower::ServiceExt;

        let request = Request::builder()
            .uri(path)
            .body(Body::empty())
            .expect("request builder should succeed");

        super::build_app()
            .oneshot(request)
            .await
            .expect("router should be infallible")
    }

    #[tokio::test]
    async fn serves_pages_redirects_static_files_and_404() {
        use axum::http::{StatusCode, header};

        for path in [
            "/",
            "/projects/han12",
            "/projects/omada",
            "/tech-stack",
            "/static/styles.css",
            "/static/script.js",
            "/static/assets/Eugene-Gonzales-Resume.pdf",
        ] {
            let response = get_response(path).await;
            assert_eq!(
                response.status(),
                StatusCode::OK,
                "unexpected status for {path}"
            );
        }

        let not_found = get_response("/projects/unknown").await;
        assert_eq!(not_found.status(), StatusCode::NOT_FOUND);

        for (legacy, target) in [
            ("/index.html", "/"),
            ("/han12.html", "/projects/han12"),
            ("/omada.html", "/projects/omada"),
            ("/tech-stack.html", "/tech-stack"),
        ] {
            let redirect = get_response(legacy).await;
            assert_eq!(redirect.status(), StatusCode::PERMANENT_REDIRECT);
            assert_eq!(
                redirect
                    .headers()
                    .get(header::LOCATION)
                    .and_then(|v| v.to_str().ok()),
                Some(target),
            );
        }
    }
}
